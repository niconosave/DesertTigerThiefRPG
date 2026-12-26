//! Geometría, ocupación y navegación del escenario local.
use super::*;
use mundo::perspectiva::Perspectiva;
use mundo::terreno::{self, Terreno};
#[cfg(test)]
thread_local! {pub(super) static BUSQUEDAS_PRUEBA: std::cell::Cell<usize> = const {std::cell::Cell::new(0)};}

/// Costo (pulsos) y primer paso hasta cada casilla alcanzable.
pub(crate) type MapaRutas = BTreeMap<Posicion, (u32, Posicion)>;

/// Lo que usa una búsqueda de rutas físicas: si no cambió, sirve la de antes.
/// El grafo cambia con las puertas y con la memoria del grupo; las fichas,
/// con cada paso.
#[derive(Clone)]
pub(crate) struct ClaveRutas {
    grafo: std::sync::Arc<mundo::grafo::GrafoPasos>,
    desde: (Posicion, bool, bool),
    /// Fichas en pie: identidad, posición, bando, si es un civil y cuántos
    /// fallos trepando/saltando lleva (al llegar a cinco, sus rutas pierden
    /// esa acrobacia).
    fichas: Vec<(IdFicha, Posicion, bool, bool, u8, u8)>,
    /// Las sigilosas dependen de la previsión de los guardias, que se hace
    /// una vez por pulso: valen solo en el pulso en que se buscaron.
    sigilo: Option<u64>,
}

impl ClaveRutas {
    fn de(vista: &Perspectiva, desde: usize, sigilo: Option<u64>) -> Self {
        let f = &vista.fichas()[desde];
        Self {
            grafo: std::sync::Arc::clone(vista.grafo()),
            // Llevar el botín cambia las rutas: ninguna arista de nado.
            desde: (f.posicion, f.aliado, vista.es_portador(f.id)),
            fichas: vista
                .fichas()
                .iter()
                .filter(|f| f.puede_actuar())
                .map(|f| {
                    (
                        f.id,
                        f.posicion,
                        f.aliado,
                        f.presente,
                        f.fallos_trepando,
                        f.fallos_saltando,
                    )
                })
                .collect(),
            sigilo,
        }
    }
    fn coincide(&self, otra: &Self) -> bool {
        std::sync::Arc::ptr_eq(&self.grafo, &otra.grafo)
            && self.desde == otra.desde
            && self.fichas == otra.fichas
            && self.sigilo == otra.sigilo
    }
}

impl Encuentro {
    pub fn terreno(&self, p: Posicion) -> Option<Celda> {
        if p.x >= self.ancho || p.y >= self.alto || p.z >= self.altura {
            None
        } else {
            self.celdas
                .get(usize::from(((p.z * self.alto + p.y) * self.ancho) + p.x))
                .copied()
        }
    }

    pub fn voxeles(&self) -> impl Iterator<Item = (Posicion, Celda)> + '_ {
        (0..self.altura).flat_map(move |z| {
            (0..self.alto).flat_map(move |y| {
                (0..self.ancho).filter_map(move |x| {
                    let p = Posicion { x, y, z };
                    self.terreno(p).map(|v| (p, v))
                })
            })
        })
    }

    pub fn validar_geometria(&self) -> Result<(), ErrorGeometria> {
        use ErrorGeometria::*;
        if !(1..=MAX_ANCHO).contains(&self.ancho)
            || !(1..=MAX_PROFUNDIDAD).contains(&self.alto)
            || !(1..=MAX_ALTURA).contains(&self.altura)
            || self.celdas.len()
                != usize::from(self.ancho) * usize::from(self.alto) * usize::from(self.altura)
            || self.fichas.len() > 32
            || self.elementos.len() > 512
            || self.contexto.espacios.len() > 128
            || self.contexto.conexiones.len() > 256
        {
            return Err(VolumenInvalido);
        }
        if !self.suelo(self.entrada) {
            return Err(PerfilNoCabe(self.entrada));
        }
        let mut ids = BTreeSet::new();
        let mut ocupados = BTreeSet::new();
        for f in &self.fichas {
            if !ids.insert(f.id)
                || f.transportado_por
                    .is_some_and(|id| id == f.id || self.ficha(id).is_none())
            {
                return Err(ReferenciaInvalida);
            }
            if f.salio || f.transportado_por.is_some() {
                continue;
            }
            if !terreno::apoyado(self, f.posicion) {
                return Err(PerfilNoCabe(f.posicion));
            }
            if f.puede_actuar() {
                for z in f.posicion.z..=f.posicion.z + 1 {
                    let p = Posicion { z, ..f.posicion };
                    if self.puerta_cerrada_en(p).is_some()
                        || self.obstaculo_en(p).is_some()
                        || !ocupados.insert(p)
                    {
                        return Err(VolumenOcupado(f.id));
                    }
                }
            }
        }
        // El transporte es una relación dirigida: sus cadenas no pueden cerrarse.
        for ficha in &self.fichas {
            let mut vistos = BTreeSet::new();
            let mut actual = Some(ficha.id);
            while let Some(id) = actual {
                if !vistos.insert(id) {
                    return Err(ReferenciaInvalida);
                }
                actual = self.ficha(id).ok_or(ReferenciaInvalida)?.transportado_por;
            }
        }
        let espacios: BTreeSet<_> = self.contexto.espacios.iter().map(|e| e.id).collect();
        let conexiones: BTreeSet<_> = self.contexto.conexiones.iter().map(|c| c.id).collect();
        let elementos: BTreeSet<_> = self.elementos.iter().map(|e| e.id).collect();
        if espacios.len() != self.contexto.espacios.len()
            || conexiones.len() != self.contexto.conexiones.len()
            || elementos.len() != self.elementos.len()
            || self.contexto.espacios.iter().any(|e| {
                self.terreno(e.min).is_none()
                    || self.terreno(e.max).is_none()
                    || e.min.x > e.max.x
                    || e.min.y > e.max.y
                    || e.min.z > e.max.z
            })
            || self.elementos.iter().any(|e| {
                e.alto == 0
                    || e.envolvente().is_none()
                    || (matches!(e.clase, ClaseElemento::PresenciaProbable) == e.definido)
                    || self.terreno(e.posicion).is_none()
                    || e.posicion.z.saturating_add(e.alto) > self.altura
                    || match e.clase {
                        ClaseElemento::PuertaManual { conexion, .. } => {
                            e.alto != 2
                                || !self.suelo(e.posicion)
                                || !self.contexto.conexiones.iter().any(|c| {
                                    c.id == conexion
                                        && c.control == Some(e.id)
                                        && c.recorrido.contains(&e.posicion)
                                })
                        }
                        _ => false,
                    }
            })
            || self.objetivo.is_some_and(|id| !ids.contains(&id))
            || self.botin.as_ref().is_some_and(|b| {
                !b.fuera
                    && b.portador.is_none()
                    && (!self.suelo(b.posicion) || self.obstaculo_en_perfil(b.posicion).is_some())
            })
            || self
                .botin
                .as_ref()
                .and_then(|b| b.portador)
                .is_some_and(|id| !ids.contains(&id))
            || self
                .referencias
                .values()
                .any(|&p| self.terreno(p).is_none())
            || self.contexto.conexiones.iter().any(|c| {
                !espacios.contains(&c.desde)
                    || !espacios.contains(&c.hasta)
                    || c.control.is_some_and(|id| {
                        !self.elementos.iter().any(|e| {
                            e.id == id
                                && matches!(e.clase,
                                ClaseElemento::PuertaManual { conexion, .. } if conexion == c.id)
                        })
                    })
                    || c.recorrido.is_empty()
                    || c.recorrido.iter().any(|&p| !self.suelo(p))
                    || c.recorrido.windows(2).any(|p| {
                        if p[0].z == p[1].z {
                            !self.contacto(p[0], p[1])
                        } else {
                            !self.transicion_vertical(p[0], p[1])
                        }
                    })
            })
        {
            return Err(ReferenciaInvalida);
        }
        self.validar_pasos()
    }

    pub(super) fn suelo(&self, p: Posicion) -> bool {
        terreno::suelo(self, p)
    }

    pub(super) fn puerta_cerrada_en(&self, p: Posicion) -> Option<IdElementoLocal> {
        crate::perfil::contar("puerta_cerrada_en");
        let indice = self.indice_mundo();
        let Some(c) = indice.dims.casilla(p) else {
            return self.puerta_cerrada_en_por_lista(p);
        };
        indice.puertas(c).iter().find_map(|&i| {
            let e = &self.elementos[usize::from(i)];
            matches!(
                e.clase,
                ClaseElemento::PuertaManual {
                    estado: EstadoPuerta::Cerrada,
                    ..
                }
            )
            .then_some(e.id)
        })
    }

    /// Equivalencia del índice (contrato 16, 4.8; temporal, etapa 1): en
    /// todas las casillas, el índice responde lo mismo que las listas.
    pub fn verificar_indice(&self) -> Result<(), String> {
        let indice = self.indice_mundo();
        for (p, _) in self.voxeles() {
            let c = indice.dims.casilla(p).ok_or("casilla fuera del índice")?;
            if self.espacio_en(p) != self.espacio_en_por_lista(p) {
                return Err(format!("espacio_en en {p:?}"));
            }
            if self.obstaculo_en(p) != self.obstaculo_en_por_lista(p) {
                return Err(format!("obstaculo_en en {p:?}"));
            }
            if self.puerta_cerrada_en(p) != self.puerta_cerrada_en_por_lista(p) {
                return Err(format!("puerta_cerrada_en en {p:?}"));
            }
            let por_lista: Vec<(u16, u16)> = self
                .contexto
                .conexiones
                .iter()
                .enumerate()
                .filter_map(|(i, con)| {
                    let k = con.recorrido.iter().position(|q| *q == p)?;
                    Some((i as u16, k as u16))
                })
                .collect();
            if indice.conexiones(c) != por_lista.as_slice() {
                return Err(format!("conexiones en {p:?}"));
            }
        }
        Ok(())
    }

    pub(super) fn puerta_cerrada_en_por_lista(&self, p: Posicion) -> Option<IdElementoLocal> {
        self.elementos.iter().find_map(|e| match e.clase {
            ClaseElemento::PuertaManual {
                estado: EstadoPuerta::Cerrada,
                ..
            } if e.posicion.x == p.x
                && e.posicion.y == p.y
                && p.z >= e.posicion.z
                && p.z < e.posicion.z + e.alto =>
            {
                Some(e.id)
            }
            _ => None,
        })
    }

    pub(super) fn obstaculo_en(&self, p: Posicion) -> Option<IdElementoLocal> {
        crate::perfil::contar("obstaculo_en");
        let indice = self.indice_mundo();
        match indice.dims.casilla(p) {
            Some(c) => indice
                .obstaculo(c)
                .map(|i| self.elementos[usize::from(i)].id),
            None => self.obstaculo_en_por_lista(p),
        }
    }

    pub(super) fn obstaculo_en_por_lista(&self, p: Posicion) -> Option<IdElementoLocal> {
        self.elementos
            .iter()
            .find(|e| {
                matches!(e.clase, ClaseElemento::Obstaculo)
                    && e.posicion.x == p.x
                    && e.posicion.y == p.y
                    && p.z >= e.posicion.z
                    && p.z - e.posicion.z < e.alto
            })
            .map(|e| e.id)
    }

    pub(super) fn obstaculo_en_perfil(&self, p: Posicion) -> Option<IdElementoLocal> {
        terreno::obstaculo_en_perfil(self, p)
    }

    pub(super) fn contacto(&self, a: Posicion, b: Posicion) -> bool {
        terreno::contacto(self, a, b)
    }

    pub fn contacto_hostil(&self) -> bool {
        self.fichas.iter().any(|a| {
            a.pelea()
                && self.fichas.iter().any(|b| {
                    b.pelea() && a.aliado != b.aliado && self.contacto(a.posicion, b.posicion)
                })
        })
    }

    /// Si un arma en `a` llega a `b`: en contacto (también por una escalera)
    /// o en el cubo de golpe de una casilla, que suma un nivel arriba o abajo
    /// (contrato 17, §6.1.3); o a dos casillas en el mismo nivel la lanza
    /// (contrato 18, §5). Desarmado, como la espada.
    pub(super) fn llega(&self, a: Posicion, b: Posicion, arma: Option<Arma>) -> bool {
        self.contacto(a, b)
            || self.a_alcance(a, b)
            || (arma.is_some_and(|a| equipo::alcance(a) >= 2) && terreno::alcance_dos(self, a, b))
    }

    /// El cubo de golpe de la ficha (contrato 17): el mayor alcance entre sus
    /// armas.
    pub(super) fn alcance_golpe(f: &Ficha) -> u8 {
        f.equipo.armas().map(equipo::alcance).max().unwrap_or(1)
    }

    pub(super) fn transicion_vertical(&self, a: Posicion, b: Posicion) -> bool {
        terreno::transicion_vertical(self, a, b)
    }

    /// Si una ficha puede estar en `p` durante el encuentro: suelo firme o
    /// pegada a una pared. La entrada, el botín y la colocación siguen
    /// exigiendo suelo firme en sus propias validaciones.
    pub(super) fn apoyado(&self, p: Posicion) -> bool {
        terreno::apoyado(self, p)
    }

    /// Si el paso de `a` a `b` es una trepada (y no caminar/escalera).
    pub(super) fn es_trepa(&self, a: Posicion, b: Posicion) -> bool {
        terreno::es_trepa(self, a, b)
    }

    /// Si desde `a` se llega a `b` con el cubo de golpe de una casilla.
    pub(super) fn a_alcance(&self, a: Posicion, b: Posicion) -> bool {
        terreno::a_alcance_golpe(self, a, b, 1)
    }

    /// La intención para dar el primer paso de una ruta: trepar si el par
    /// origen/destino es una arista de trepada, caminar en caso contrario.
    /// Un solo lugar clasifica el paso, para rutas de decisión y tácticas.
    pub(super) fn intento_hacia(&self, desde: Posicion, primero: Posicion) -> Intento {
        if self.es_trepa(desde, primero) {
            Intento::Trepar(primero)
        } else if terreno::es_salto(self, desde, primero) {
            Intento::Saltar(primero)
        } else if terreno::es_nado(self, desde, primero) {
            Intento::Nadar(primero)
        } else {
            Intento::Mover(primero)
        }
    }

    /// Primer paso de una ficha concreta. El botín no flota: quien lo lleva
    /// debe buscar una ruta que no incluya agua profunda.
    pub(super) fn intento_hacia_ficha(&self, i: usize, primero: Posicion) -> Intento {
        let intento = self.intento_hacia(self.fichas[i].posicion, primero);
        if matches!(intento, Intento::Nadar(_))
            && self
                .botin
                .as_ref()
                .is_some_and(|b| b.portador == Some(self.fichas[i].id))
        {
            Intento::Esperar
        } else {
            intento
        }
    }

    pub(super) fn vecinos(&self, p: Posicion) -> terreno::Vecinos {
        self.grafo_real()
            .vecinos(p)
            .unwrap_or_else(|| terreno::vecinos(self, p))
    }

    pub fn vecinos_caminables(&self, p: Posicion) -> Vec<Posicion> {
        self.grafo_real()
            .caminables(p)
            .unwrap_or_else(|| terreno::vecinos_caminables(self, p))
            .to_vec()
    }

    /// Casilla donde un actor puede pararse, sin contar a otros actores.
    pub(super) fn transitable(&self, p: Posicion) -> bool {
        self.grafo_real().transitable(p)
    }

    pub fn puede_ocupar(
        &self,
        p: Posicion,
        excluir: Option<IdFicha>,
    ) -> Result<(), ImpedimentoOcupacion> {
        terreno::puede_ocupar(self, &self.fichas, p, excluir)
    }

    pub fn cambiar_puerta(
        &mut self,
        id: IdElementoLocal,
        estado_nuevo: EstadoPuerta,
        por: usize,
    ) -> Result<(), ErrorEncuentro> {
        if por >= self.fichas.len() || !self.fichas[por].puede_actuar() {
            return Err("participante no disponible".into());
        }
        let pos = self
            .elementos
            .iter()
            .find(|e| e.id == id)
            .ok_or("elemento inexistente")?
            .posicion;
        if !self.contacto(self.fichas[por].posicion, pos) {
            return Err("contacto bloqueado".into());
        }
        let elemento = self
            .elementos
            .iter_mut()
            .find(|e| e.id == id)
            .ok_or("elemento inexistente")?;
        if distancia(self.fichas[por].posicion, elemento.posicion) != 1
            || self.fichas[por].posicion.z != elemento.posicion.z
        {
            return Err("elemento fuera de alcance".into());
        }
        let ClaseElemento::PuertaManual { estado, .. } = &mut elemento.clase else {
            return Err("elemento no es puerta".into());
        };
        if *estado == estado_nuevo {
            return Err("sin cambio".into());
        }
        if estado_nuevo == EstadoPuerta::Cerrada
            && self.fichas.iter().any(|f| {
                f.puede_actuar()
                    && f.posicion.x == elemento.posicion.x
                    && f.posicion.y == elemento.posicion.y
                    && f.posicion.z.abs_diff(elemento.posicion.z) < 2
            })
        {
            return Err("vano ocupado".into());
        }
        *estado = estado_nuevo;
        self.contexto.revision_geometria += 1;
        self.sucesos.push(Suceso::PuertaCambiada {
            elemento: id,
            por: self.fichas[por].id,
            estado: estado_nuevo,
        });
        Ok(())
    }

    /// Rutas de la ficha `desde` según lo que conoce. Las físicas salen de
    /// la pizarra si nada de lo que usan cambió; se prestan, no se copian.
    pub(super) fn mapa_rutas(&self, desde: usize) -> std::sync::Arc<MapaRutas> {
        let _perfil = crate::perfil::medir("mapa_rutas");
        let id = self.fichas[desde].id;
        let Some(vista) = self.perspectiva_de(id) else {
            return Default::default();
        };
        // Mientras el grupo va en silencio (infiltrándose, emboscando o
        // saliendo sin que nadie sepa de él), sus rutas evitan lo que
        // vigilarán los guardias: dependen de la previsión del pulso.
        let sigilo = self.sigilo_de(desde);
        let clave = ClaveRutas::de(&vista, desde, sigilo);
        if let Some(r) = self.rutas_guardadas(id, &clave) {
            return r;
        }
        #[cfg(test)]
        BUSQUEDAS_PRUEBA.with(|n| n.set(n.get() + 1));
        let r = std::sync::Arc::new(if sigilo.is_some() {
            self.rutas_sigilosas(&vista, desde)
        } else {
            self.rutas_fisicas(&vista, desde)
        });
        self.derivados
            .pizarra
            .borrow_mut()
            .rutas
            .insert(id, (clave, std::sync::Arc::clone(&r)));
        r
    }

    fn sigilo_de(&self, desde: usize) -> Option<u64> {
        (self.grupo_en_silencio() && self.fichas[desde].aliado).then_some(self.pulso)
    }

    fn rutas_guardadas(
        &self,
        id: IdFicha,
        clave: &ClaveRutas,
    ) -> Option<std::sync::Arc<MapaRutas>> {
        let pizarra = self.derivados.pizarra.borrow();
        let (k, r) = pizarra.rutas.get(&id)?;
        k.coincide(clave).then(|| std::sync::Arc::clone(r))
    }

    /// La casilla más barata que cumple `meta` (sin contar la propia), con
    /// su costo y el primer paso hacia ella; desempata por posición.
    pub(super) fn ruta_hacia(
        &self,
        desde: usize,
        meta: impl Fn(Posicion) -> bool,
    ) -> Option<(u32, Posicion, Posicion)> {
        let origen = self.fichas[desde].posicion;
        let mut hallada = None;
        self.recorrer_rutas(desde, |p, coste, primero| {
            if p != origen && meta(p) {
                hallada = Some((coste, p, primero));
                return true;
            }
            false
        });
        hallada
    }

    /// Recorre las rutas de la ficha `desde` en orden de (costo, posición):
    /// `visitar` recibe cada casilla con su costo y primer paso, y corta la
    /// búsqueda devolviendo verdadero. Si las rutas están en la pizarra (o
    /// son sigilosas) se recorren de ahí; si no, la búsqueda física avanza
    /// solo hasta donde haga falta, sin armar el mapa entero.
    pub(super) fn recorrer_rutas(
        &self,
        desde: usize,
        mut visitar: impl FnMut(Posicion, u32, Posicion) -> bool,
    ) {
        let id = self.fichas[desde].id;
        let Some(vista) = self.perspectiva_de(id) else {
            return;
        };
        let sigilo = self.sigilo_de(desde);
        let guardadas = if sigilo.is_some() {
            Some(self.mapa_rutas(desde))
        } else {
            self.rutas_guardadas(id, &ClaveRutas::de(&vista, desde, sigilo))
        };
        if let Some(rutas) = guardadas {
            let mut orden: Vec<_> = rutas.iter().map(|(p, &(c, q))| (c, *p, q)).collect();
            orden.sort_unstable();
            for (c, p, q) in orden {
                if visitar(p, c, q) {
                    return;
                }
            }
            return;
        }
        let _perfil = crate::perfil::medir("recorrer_rutas");
        self.recorrer_fisicas(&vista, desde, true, |_| Some(0), visitar);
    }

    /// Como `recorrer_rutas`, pero cada casilla cuesta además lo que diga
    /// `extra` (`None`: no se pasa por ahí). Es una búsqueda propia, que no
    /// se guarda; en silencio mandan las rutas sigilosas y `extra` no se
    /// usa (el grupo no tiene a nadie enterado que lo golpee).
    pub(super) fn recorrer_rutas_con(
        &self,
        desde: usize,
        extra: impl Fn(Posicion) -> Option<u32>,
        visitar: impl FnMut(Posicion, u32, Posicion) -> bool,
    ) {
        if self.sigilo_de(desde).is_some() {
            return self.recorrer_rutas(desde, visitar);
        }
        let Some(vista) = self.perspectiva_de(self.fichas[desde].id) else {
            return;
        };
        let _perfil = crate::perfil::medir("rutas_con_peligro");
        self.recorrer_fisicas(&vista, desde, true, extra, visitar);
    }

    /// Como `ruta_hacia`, con el costo `extra` de `recorrer_rutas_con`.
    pub(super) fn ruta_hacia_con(
        &self,
        desde: usize,
        extra: impl Fn(Posicion) -> Option<u32>,
        meta: impl Fn(Posicion) -> bool,
    ) -> Option<(u32, Posicion, Posicion)> {
        let origen = self.fichas[desde].posicion;
        let mut hallada = None;
        self.recorrer_rutas_con(desde, extra, |p, coste, primero| {
            if p != origen && meta(p) {
                hallada = Some((coste, p, primero));
                return true;
            }
            false
        });
        hallada
    }

    /// Rutas físicas sobre el mundo real, con todas las fichas.
    pub(super) fn mapa_rutas_fisicas(&self, desde: usize) -> BTreeMap<Posicion, (u32, Posicion)> {
        self.rutas_fisicas(&self.perspectiva_real(), desde)
    }

    /// Rutas físicas desde la ficha `desde`: costo (pulsos) y primer paso a
    /// cada casilla alcanzable. Búsqueda sobre el grafo de pasos con tablas
    /// por casilla; quién bloquea se decide una vez, antes de buscar.
    pub(super) fn rutas_fisicas(
        &self,
        vista: &Perspectiva,
        desde: usize,
    ) -> BTreeMap<Posicion, (u32, Posicion)> {
        let _perfil = crate::perfil::medir("mapa_rutas_fisicas");
        let mut mapa = BTreeMap::new();
        self.recorrer_fisicas(
            vista,
            desde,
            true,
            |_| Some(0),
            |p, coste, primero| {
                mapa.insert(p, (coste, primero));
                false
            },
        );
        mapa
    }

    /// Como `rutas_fisicas`, pero sin usar ninguna trepada en ningún tramo:
    /// la usan las capturas al cerrar (contrato 17, §6.1.6).
    pub(super) fn rutas_sin_trepar(
        &self,
        vista: &Perspectiva,
        desde: usize,
    ) -> BTreeMap<Posicion, (u32, Posicion)> {
        let mut mapa = BTreeMap::new();
        self.recorrer_fisicas(
            vista,
            desde,
            false,
            |_| Some(0),
            |p, coste, primero| {
                mapa.insert(p, (coste, primero));
                false
            },
        );
        mapa
    }

    /// Recorre las casillas alcanzables en orden de (costo, posición) y
    /// llama a `visitar` con cada una al fijarla; si devuelve verdadero, la
    /// búsqueda para. Una casilla fijada no vuelve a cambiar. Entrar en una
    /// casilla cuesta además lo que diga `extra` (`None`: no se entra).
    fn recorrer_fisicas(
        &self,
        vista: &Perspectiva,
        desde: usize,
        con_trepadas: bool,
        extra: impl Fn(Posicion) -> Option<u32>,
        mut visitar: impl FnMut(Posicion, u32, Posicion) -> bool,
    ) {
        use std::cmp::Reverse;
        use std::collections::BinaryHeap;
        let ficha = &vista.fichas()[desde];
        let origen = ficha.posicion;
        let dims = Terreno::dimensiones(vista);
        // No se pasa por donde hay un rival en pie, ni por donde hay un
        // aliado trabado con un enemigo. Por un civil sí: se cambian de
        // lugar, y cuesta un paso más (diseño de la carga, 4.10).
        let fichas = vista.fichas();
        let civiles = civiles_para(fichas, ficha.id);
        let bloqueadas: BTreeSet<Posicion> = fichas
            .iter()
            .filter(|f| {
                f.id != ficha.id
                    && f.puede_actuar()
                    && !f.presente
                    && (f.aliado != ficha.aliado
                        || fichas.iter().any(|enemigo| {
                            enemigo.puede_actuar()
                                && enemigo.aliado != f.aliado
                                && vista.contacto(f.posicion, enemigo.posicion)
                        }))
            })
            .map(|f| f.posicion)
            .collect();
        let Some(c0) = dims.casilla(origen) else {
            return;
        };
        let total = dims.total();
        let mut costo = vec![u32::MAX; total];
        let mut primero: Vec<Option<Posicion>> = vec![None; total];
        costo[c0.indice()] = 0;
        primero[c0.indice()] = Some(origen);
        let mut cola = BinaryHeap::from([Reverse((0u32, origen))]);
        // Un salto solo se ofrece a destinos que no se alcanzan sin saltar
        // desde este origen (contrato 17 §6.5.4): en campo abierto o con un
        // rodeo caminable, saltar no es un atajo de ruta. Se calcula perezoso,
        // la primera vez que la búsqueda encuentra un salto.
        let mut alcanzables_sin_salto: Option<BTreeSet<Posicion>> = None;
        while let Some(Reverse((coste, a))) = cola.pop() {
            let ia = dims.casilla(a).map_or(usize::MAX, |c| c.indice());
            if costo[ia] != coste {
                continue;
            }
            if let Some(p) = primero[ia]
                && visitar(a, coste, p)
            {
                return;
            }
            for &(b, clase) in vista.pasos(a).iter() {
                if (clase == terreno::ClasePaso::Trepar
                    && (!con_trepadas || ficha.fallos_trepando >= 5))
                    || (matches!(clase, terreno::ClasePaso::Saltar(_))
                        && (!con_trepadas || ficha.fallos_saltando >= 5))
                    // El botín no flota: la ruta del portador no nada.
                    || (clase == terreno::ClasePaso::Nadar && vista.es_portador(ficha.id))
                {
                    continue;
                }
                if matches!(clase, terreno::ClasePaso::Saltar(_)) {
                    // Vía rápida: componentes precalculadas del grafo. Solo si
                    // el origen no está en el grafo (apoyado sin caché) se
                    // busca el alcance caminable a mano, una vez por búsqueda.
                    match (vista.componente(origen), vista.componente(b)) {
                        (Some(co), Some(cd)) => {
                            if co == cd {
                                continue;
                            }
                        }
                        _ => {
                            let alcanzables = alcanzables_sin_salto.get_or_insert_with(|| {
                                let mut vistos: BTreeSet<Posicion> = [origen].into();
                                let mut pila = vec![origen];
                                while let Some(x) = pila.pop() {
                                    for &(bb, c) in vista.pasos(x).iter() {
                                        if !matches!(c, terreno::ClasePaso::Saltar(_))
                                            && !bloqueadas.contains(&bb)
                                            && vistos.insert(bb)
                                        {
                                            pila.push(bb);
                                        }
                                    }
                                }
                                vistos
                            });
                            if alcanzables.contains(&b) {
                                continue;
                            }
                        }
                    }
                }
                if bloqueadas.contains(&b) {
                    continue;
                }
                let Some(ib) = dims.casilla(b).map(|c| c.indice()) else {
                    continue;
                };
                let Some(mas) = extra(b) else {
                    continue;
                };
                let nuevo = coste + clase.costo_ruta() + mas + u32::from(civiles.contains(&b));
                if costo[ib] <= nuevo {
                    continue;
                }
                costo[ib] = nuevo;
                primero[ib] = if a == origen { Some(b) } else { primero[ia] };
                cola.push(Reverse((nuevo, b)));
            }
        }
    }
}

/// El mundo real: el encuentro con su índice y el estado vivo de las puertas
/// (contrato 16, 4.1.5).
impl Terreno for Encuentro {
    fn dimensiones(&self) -> mundo::Dimensiones {
        self.indice_mundo().dims
    }
    fn celda(&self, p: Posicion) -> Option<Celda> {
        self.terreno(p)
    }
    fn obstaculo_en(&self, p: Posicion) -> Option<IdElementoLocal> {
        Encuentro::obstaculo_en(self, p)
    }
    fn puerta_cerrada_en(&self, p: Posicion) -> Option<IdElementoLocal> {
        Encuentro::puerta_cerrada_en(self, p)
    }
    fn conexiones_en(&self, p: Posicion) -> impl Iterator<Item = (&ConexionLocal, usize)> {
        let indice = self.indice_mundo();
        let en_casilla: &[(u16, u16)] = match indice.dims.casilla(p) {
            Some(c) => indice.conexiones(c),
            None => &[],
        };
        en_casilla
            .iter()
            .map(|&(i, k)| (&self.contexto.conexiones[usize::from(i)], usize::from(k)))
    }
}

/// Las casillas de los civiles en pie, salvo `propia`: se los puede cruzar
/// cambiándose de lugar con ellos (diseño de la carga, 4.10).
pub(super) fn civiles_para(fichas: &[Ficha], propia: IdFicha) -> BTreeSet<Posicion> {
    fichas
        .iter()
        .filter(|f| f.id != propia && f.puede_actuar() && f.presente)
        .map(|f| f.posicion)
        .collect()
}
