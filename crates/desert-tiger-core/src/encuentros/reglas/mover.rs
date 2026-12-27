//! Movimiento: huir, salir y pasos, resueltos todos juntos; y lo que se
//! mueve con su portador (contrato 16, 4.5).
use super::super::*;

impl Encuentro {
    pub(in super::super) fn fase_movimiento(
        &mut self,
        antes: &[Ficha],
        intentos: &[Intento],
        golpes: &ResultadoGolpes,
        azar: &mut dyn FuenteAzar,
    ) -> Result<(), ErrorEncuentro> {
        let _perfil = crate::perfil::medir("fase fase_movimiento");
        let (detenidos, cedidos, reservados) = golpes;
        let mut aspirantes = vec![];
        for &i in &self.prioridad {
            if matches!(intentos[i], Intento::Huir)
                && self.fichas[i].puede_actuar()
                && !detenidos.contains(&i)
                && !cedidos.contains(&i)
            {
                self.fichas[i].salio = true;
                self.sucesos.push(Suceso::Huyo { ficha: antes[i].id });
                continue;
            }
            if self.fichas[i].puede_actuar() && !detenidos.contains(&i) && !cedidos.contains(&i) {
                if let Intento::Mover(p) = intentos[i] {
                    aspirantes.push((i, p));
                }
                if matches!(intentos[i], Intento::Salir) {
                    let id = self.fichas[i].id;
                    // Quien llega al borde deja afuera lo que lleva: una
                    // persona o el tesoro (diseño de la evacuación, 3).
                    if let Some(b) = &mut self.botin
                        && !b.fuera
                        && b.portador == Some(id)
                    {
                        b.fuera = true;
                        b.posicion = self.fichas[i].posicion;
                    }
                    for f in &mut self.fichas {
                        if f.transportado_por == Some(id) {
                            f.salio = true;
                            self.evacuados.insert(f.id, id);
                            f.transportado_por = None;
                        }
                    }
                    let quedan = self.fichas.iter().any(|f| {
                        f.aliado
                            && !f.cautivo
                            && f.golpes == 2
                            && !f.salio
                            && f.transportado_por.is_none()
                            && !self.abandonados_confirmados.contains(&f.id)
                    });
                    // El rescatado no carga a nadie: sale aunque queden
                    // caídos, y deja libre la salida.
                    let rescatado = self.rescate && self.objetivo == Some(id);
                    if !quedan || rescatado {
                        self.fichas[i].salio = true;
                    }
                }
            }
        }
        // Las trepadas se chequean ahora: quien llega a esta fase no fue
        // detenido ni consumió su acción en las interacciones. Sus destinos
        // confirmados (subir, aterrizar tras caer, el empuje único) entran
        // como aspirantes más al reparto simultáneo.
        let (
            aspirantes_trepa,
            caidas_forzosas,
            trepas_logradas,
            saltos_logrados,
            nados_logrados,
            ventanas_logradas,
        ) =
            self.resolver_desplazamientos(antes, intentos, golpes, azar, &aspirantes, reservados)?;
        aspirantes.extend(aspirantes_trepa);
        let destinos = repartir_destinos(&aspirantes, reservados, &self.fichas);
        let permitidos = movimientos_permitidos(&destinos, &self.fichas);
        self.anotar_tapados(&aspirantes, &destinos, &permitidos);
        // Un guardia que no sabía del grupo y no pudo pisar la casilla de un
        // intruso choca con él: lo que está pegado se ve.
        for &(i, p) in &aspirantes {
            let g = &self.fichas[i];
            if g.aliado || permitidos.contains(&i) || self.enterado(g.id) {
                continue;
            }
            if let Some(intruso) = self
                .fichas
                .iter()
                .find(|o| o.aliado && o.posicion == p && !o.salio && o.transportado_por.is_none())
            {
                self.sucesos.push(Suceso::Choque {
                    guardia: g.id,
                    intruso: intruso.id,
                });
            }
        }
        // El civil pasa a la casilla que dejó quien entra a la suya, y lo ve.
        for (j, i) in cambios_con_civiles(&permitidos, &destinos, &self.fichas) {
            let desde = self.fichas[j].posicion;
            let hasta = self.fichas[i].posicion;
            self.fichas[j].posicion = hasta;
            self.sucesos.push(Suceso::Paso {
                ficha: self.fichas[j].id,
                desde,
                hasta,
            });
            if self.fichas[i].aliado != self.fichas[j].aliado {
                self.sucesos.push(Suceso::Choque {
                    guardia: self.fichas[j].id,
                    intruso: self.fichas[i].id,
                });
            }
        }
        let permitidas: BTreeSet<usize> = permitidos.iter().copied().collect();
        for i in permitidos {
            let p = destinos[&i];
            let desde = self.fichas[i].posicion;
            self.fichas[i].posicion = p;
            // El tope de fallos cuenta los seguidos: moverse sin fallar en
            // este pulso (caminar, nadar, trepar o saltar bien) lo reinicia.
            // Aterrizar tras una caída no cuenta: ese pulso sumó un fallo.
            if p != desde
                && self.fichas[i].fallos_trepando == antes[i].fallos_trepando
                && self.fichas[i].fallos_saltando == antes[i].fallos_saltando
            {
                self.fichas[i].fallos_trepando = 0;
                self.fichas[i].fallos_saltando = 0;
                self.fichas[i].fallos_forzando = 0;
                self.fichas[i].fallos_derribando = 0;
            }
            if antes[i].aliado
                && let (Some(origen), Some(destino)) = (self.espacio_en(desde), self.espacio_en(p))
                && origen != destino
                && self.conexiones_desde(origen).any(|c| {
                    !c.salida
                        && (c.desde == destino || c.hasta == destino)
                        && self.conexion_abierta(c)
                })
                && self.espacios_descubiertos.insert(destino)
            {
                self.contexto.revision_conocimiento += 1;
                self.descubierta = true;
            }
            self.sucesos.push(Suceso::Paso {
                ficha: antes[i].id,
                desde,
                hasta: p,
            });
        }
        for &(i, desde, hasta) in &trepas_logradas {
            if permitidas.contains(&i) {
                self.sucesos.push(Suceso::Trepa {
                    ficha: antes[i].id,
                    desde,
                    hasta,
                });
            }
        }
        for &(i, desde, hasta) in &saltos_logrados {
            if permitidas.contains(&i) {
                self.sucesos.push(Suceso::Salto {
                    ficha: antes[i].id,
                    desde,
                    hasta,
                });
            }
        }
        for &(i, desde, hasta) in &nados_logrados {
            if permitidas.contains(&i) {
                self.sucesos.push(Suceso::Nado {
                    ficha: antes[i].id,
                    desde,
                    hasta,
                });
            }
        }
        for &(i, desde, hasta) in &ventanas_logradas {
            if permitidas.contains(&i) {
                self.sucesos.push(Suceso::Ventana {
                    ficha: antes[i].id,
                    desde,
                    hasta,
                });
            }
        }
        // Una caída forzosa a la que el reparto le negó el aterrizaje (el
        // ocupante no se fue, o la casilla quedó para otro) no deja a la
        // ficha suspendida en la pared: queda derribada en el destino.
        for &(i, destino) in &caidas_forzosas {
            let f = &mut self.fichas[i];
            if !permitidas.contains(&i)
                && f.posicion == antes[i].posicion
                && f.golpes < 2
                && !f.derribado
            {
                f.posicion = destino;
                f.derribado = true;
                let id = antes[i].id;
                self.sucesos.push(Suceso::Derribado {
                    ficha: id,
                    en: destino,
                });
            }
        }
        self.levantar_derribados();
        Ok(())
    }

    /// Los cargados siguen a quien los carga, y el botín a su portador.
    pub(in super::super) fn arrastrar_cargados(&mut self) -> Result<(), ErrorEncuentro> {
        let _perfil = crate::perfil::medir("fase arrastrar_cargados");
        for i in 0..self.fichas.len() {
            if let Some(id) = self.fichas[i].transportado_por {
                let j = self
                    .fichas
                    .iter()
                    .position(|f| f.id == id)
                    .ok_or("transportista inexistente")?;
                if self.fichas[j].puede_actuar() || self.fichas[j].salio {
                    self.fichas[i].posicion = self.fichas[j].posicion;
                    self.fichas[i].salio = self.fichas[j].salio;
                } else {
                    self.fichas[i].transportado_por = None;
                }
            }
        }
        if let Some(b) = &mut self.botin
            && !b.fuera
            && let Some(i) = b.portador
        {
            let i = self
                .fichas
                .iter()
                .position(|f| f.id == i)
                .ok_or("portador inexistente")?;
            b.posicion = self.fichas[i].posicion;
            if self.fichas[i].salio {
                b.fuera = true;
            } else if !self.fichas[i].puede_actuar() {
                b.portador = None;
            }
        }
        Ok(())
    }
}

/// Quiénes pueden ir a su destino: está libre, o quien lo ocupa también se
/// mueve. Compañeros que se cruzan o rotan (un ciclo que vuelve al primero,
/// todos del mismo bando) se mueven juntos; entre rivales, no.
pub(in super::super) fn movimientos_permitidos(
    destinos: &BTreeMap<usize, Posicion>,
    fichas: &[Ficha],
) -> Vec<usize> {
    fn disponible(
        i: usize,
        origen: usize,
        d: &BTreeMap<usize, Posicion>,
        f: &[Ficha],
        visitados: &mut BTreeSet<usize>,
    ) -> bool {
        if !visitados.insert(i) {
            return i == origen && visitados.iter().all(|&k| f[k].aliado == f[origen].aliado);
        }
        let Some(p) = d.get(&i) else {
            return false;
        };
        if let Some(j) = f
            .iter()
            .enumerate()
            .find_map(|(j, f)| (j != i && f.puede_actuar() && f.posicion == *p).then_some(j))
        {
            cambio_con_civil(i, j, d, f) || disponible(j, origen, d, f, visitados)
        } else {
            true
        }
    }
    destinos
        .keys()
        .copied()
        .filter(|&i| disponible(i, i, destinos, fichas, &mut BTreeSet::new()))
        .collect()
}

/// Si `i` puede entrar a la casilla del civil `j` cambiándose de lugar con
/// él (diseño de la carga, 4.10): el civil no se mueve este pulso y nadie más
/// va a la casilla que `i` deja, adonde pasa el civil.
fn cambio_con_civil(i: usize, j: usize, d: &BTreeMap<usize, Posicion>, f: &[Ficha]) -> bool {
    f[j].presente
        && !f[i].presente
        && f[j].transportado_por.is_none()
        && !d.contains_key(&j)
        && d.iter().all(|(k, q)| *k == i || *q != f[i].posicion)
}

/// Los civiles que pasan a la casilla que deja quien entra a la suya, con
/// quién se cambian.
pub(in super::super) fn cambios_con_civiles(
    permitidos: &[usize],
    d: &BTreeMap<usize, Posicion>,
    f: &[Ficha],
) -> Vec<(usize, usize)> {
    permitidos
        .iter()
        .filter_map(|&i| {
            let p = d.get(&i)?;
            let j = f
                .iter()
                .position(|o| o.puede_actuar() && o.posicion == *p && o.presente)?;
            cambio_con_civil(i, j, d, f).then_some((j, i))
        })
        .collect()
}

/// Cada casilla para uno solo: el primero en prioridad que la quiere. Si ese
/// no puede moverse (la casilla a la que va no se libera), la toma el
/// siguiente que la quiere y sí puede: un cruce posible no se pierde porque
/// otro de más prioridad quería la misma casilla.
pub(in super::super) fn repartir_destinos(
    aspirantes: &[(usize, Posicion)],
    reservados: &BTreeSet<Posicion>,
    fichas: &[Ficha],
) -> BTreeMap<usize, Posicion> {
    let mut descartados = BTreeSet::new();
    loop {
        let mut tomadas = reservados.clone();
        let mut destinos = BTreeMap::new();
        for &(i, p) in aspirantes {
            if !descartados.contains(&i) && tomadas.insert(p) {
                destinos.insert(i, p);
            }
        }
        let permitidos: BTreeSet<usize> = movimientos_permitidos(&destinos, fichas)
            .into_iter()
            .collect();
        let trabados: Vec<usize> = destinos
            .iter()
            .filter(|&(i, p)| {
                !permitidos.contains(i)
                    && aspirantes
                        .iter()
                        .any(|(j, q)| q == p && j != i && !descartados.contains(j))
            })
            .map(|(i, _)| *i)
            .collect();
        if trabados.is_empty() {
            return destinos;
        }
        descartados.extend(trabados);
    }
}
