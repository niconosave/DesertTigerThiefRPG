//! Dirección y contabilidad del cierre; la geometría no decide los objetivos.
use super::peligro::MapaPeligro;
use super::*;

/// Pasos caminando hasta la salida que hacen que un enemigo los persiga
/// «de cerca» (diseño de la evacuación, 3).
const DE_CERCA: u8 = 10;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CausaFin {
    SalidaResuelta,
    RetiradaResuelta,
    Captura,
    Derrota,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResultadoFicha {
    Salio,
    Transportado(IdFicha),
    Muerto,
    Capturado(IdFicha),
    /// Permanece en el lugar mundial donde se inició el encuentro.
    Permanece(crate::IdLugar),
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResultadoBien {
    Extraido(IdFicha),
    Permanece(ExtremoRelacion),
}
/// Certificado local: las rutas se calcularon sobre este estado físico exacto.
/// Validarlo compara datos; no ejecuta otra búsqueda ni muta una caché desde una consulta.
#[derive(Clone, Debug, Eq, PartialEq)]
struct EstadoCaptura {
    dimensiones: (u16, u16, u16),
    celdas: Vec<Celda>,
    elementos: Vec<ElementoLocal>,
    fichas: Vec<Ficha>,
    contexto: ContextoLocal,
    capturas: BTreeMap<IdFicha, IdFicha>,
}
impl EstadoCaptura {
    fn nuevo(e: &Encuentro) -> Self {
        Self {
            dimensiones: (e.ancho, e.alto, e.altura),
            celdas: e.celdas.clone(),
            elementos: e.elementos.clone(),
            fichas: e.fichas.clone(),
            contexto: e.contexto.clone(),
            capturas: e.capturas.clone(),
        }
    }
    fn coincide(&self, e: &Encuentro) -> bool {
        self.dimensiones == (e.ancho, e.alto, e.altura)
            && self.celdas == e.celdas
            && self.elementos == e.elementos
            && self.fichas == e.fichas
            && self.contexto == e.contexto
            && self.capturas == e.capturas
    }
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResultadoEncuentro {
    certificado: EstadoCaptura,
    pub causa: CausaFin,
    pub objetivo_cumplido: bool,
    pub fichas: BTreeMap<IdFicha, ResultadoFicha>,
    pub bienes: BTreeMap<IdObjeto, ResultadoBien>,
    /// Todos los defensores huyeron del tablero.
    pub rival_disperso: bool,
}
impl Encuentro {
    pub fn pendientes_evacuacion(&self) -> Vec<IdFicha> {
        self.fichas
            .iter()
            .filter(|f| {
                f.aliado
                    && !f.cautivo
                    && !f.muerto()
                    && !f.salio
                    && f.golpes == 2
                    && f.transportado_por.is_none()
                    && !self.abandonados_confirmados.contains(&f.id)
            })
            .map(|f| f.id)
            .collect()
    }
    /// «De cerca» (diseño de la evacuación, 3): un enemigo que sabe de ellos
    /// y los busca llega a la salida en `DE_CERCA` pasos o menos, caminando.
    pub(super) fn de_cerca(&self) -> bool {
        if !self.en_alerta(false) {
            return false;
        }
        MapaPeligro::calcular(self, true, &BTreeMap::new())
            .llegada_rival_de(self.entrada, |id| self.enterado(id))
            .is_some_and(|t| t <= DE_CERCA)
    }
    /// Al llegar al borde con caídos adentro y enemigos de cerca: los caídos
    /// por los que se pregunta (no los que ya se eligió volver a buscar).
    pub(super) fn pregunta_al_borde(&self) -> Vec<IdFicha> {
        let en_borde = self
            .fichas
            .iter()
            .any(|f| f.aliado && f.puede_actuar() && f.posicion == self.entrada);
        if !en_borde {
            return vec![];
        }
        let pendientes: Vec<IdFicha> = self
            .pendientes_evacuacion()
            .into_iter()
            .filter(|id| !self.vuelven_por.contains(id))
            .collect();
        if pendientes.is_empty() || !self.de_cerca() {
            return vec![];
        }
        pendientes
    }
    /// Si alguien del grupo que sigue adentro y puede actuar llega caminando
    /// hasta alguno de los caídos que esperan ayuda.
    pub(super) fn auxilio_posible(&self) -> bool {
        let caidos: Vec<Posicion> = self
            .direccion
            .decision_evacuacion
            .iter()
            .filter_map(|id| self.ficha(*id).map(|f| f.posicion))
            .collect();
        // Lo que el grupo vino a buscar no vuelve a buscar a nadie.
        let protegido = self.protegido().map(|(p, _)| p);
        self.fichas
            .iter()
            .enumerate()
            .filter(|(_, f)| {
                f.aliado && f.puede_actuar() && Some(f.id) != protegido && !self.cargando(f.id)
            })
            .any(|(i, _)| {
                self.mapa_rutas(i)
                    .keys()
                    .any(|p| caidos.iter().any(|c| self.contacto(*p, *c)))
            })
    }
    /// Respuesta explícita: no ejecuta un pulso, no tira dados ni mueve fichas.
    pub fn responder_evacuacion(&mut self, abandonar: bool) -> Result<(), ErrorEncuentro> {
        if self.direccion.decision_evacuacion.is_empty() || self.resultado.is_some() {
            return Err(ErrorEncuentro::EstadoIncompatible {
                operacion: "responder a la evacuación",
            });
        }
        if abandonar {
            self.abandonados_confirmados
                .extend(self.direccion.decision_evacuacion.iter().copied());
        } else {
            self.vuelven_por
                .extend(self.direccion.decision_evacuacion.iter().copied());
        }
        self.direccion.decision_evacuacion.clear();
        self.reconsiderar(true);
        Ok(())
    }
    fn capturas_posibles(&self) -> BTreeMap<IdFicha, IdFicha> {
        // Sin trepadas en ningún tramo (contrato 17 §6.1.6): las capturas al
        // cerrar usan el grafo caminable, no el de planificación completo.
        let vista = self.perspectiva_real();
        let rutas: Vec<_> = self
            .fichas
            .iter()
            .enumerate()
            .filter(|(_, f)| !f.aliado && f.pelea())
            .map(|(i, f)| (f.id, self.rutas_sin_trepar(&vista, i)))
            .collect();
        let mut capturas = BTreeMap::new();
        for f in self
            .fichas
            .iter()
            .filter(|f| {
                // Solo el incapacitado es capturable: un derribado todavía se
                // levanta y no se lo captura por estar en el piso.
                f.aliado && !f.salio && !f.muerto() && !f.cautivo && f.golpes == 2
            })
        {
            if let Some((_, captor)) = rutas
                .iter()
                .filter_map(|(id, rutas)| {
                    rutas
                        .iter()
                        .filter(|(p, _)| self.contacto(**p, f.posicion))
                        .map(|(_, &(coste, _))| coste)
                        .min()
                        .map(|coste| (coste, *id))
                })
                .min()
            {
                capturas.insert(f.id, captor);
            }
        }
        capturas
    }
    pub(super) fn evaluar_conclusion(&mut self) -> Result<(), ErrorEncuentro> {
        if self.batalla_ganada() && self.fichas.iter().any(|f| f.aliado && f.sigue_en_pie()) {
            // El campo es suyo: nadie queda atrás, ni los caídos.
            for f in self.fichas.iter_mut().filter(|f| f.aliado && !f.muerto()) {
                f.salio = true;
                f.derribado = false;
                f.transportado_por = None;
            }
            self.evacuados.clear();
        }
        // Cayó todo el grupo del jugador, o quiso irse y no tiene por dónde: los
        // que quedan se rinden.
        if let Some(propios) = self.batalla
            && !self.batalla_ganada()
            && (!self.fichas[..propios].iter().any(|f| f.sigue_en_pie())
                || (self.bloqueado && self.retirandose()))
        {
            for f in self.fichas.iter_mut().filter(|f| f.aliado && f.sigue_en_pie()) {
                f.golpes = f.golpes.max(2);
                f.derribado = false;
            }
        }
        // Un derribado cuenta como todavía en pie a estos efectos: se levanta
        // al quedar libre su casilla, así que no termina el encuentro.
        let libres = self.fichas.iter().any(|f| f.aliado && f.sigue_en_pie());
        if libres {
            return Ok(());
        }
        let hay_fuera = self
            .fichas
            .iter()
            .any(|f| f.aliado && f.salio && !f.muerto());
        if hay_fuera {
            let pendientes = self.pendientes_evacuacion();
            if !pendientes.is_empty() {
                self.direccion.decision_evacuacion = pendientes;
                return Ok(());
            }
        }
        if self.a_muerte && !self.batalla_ganada() {
            for f in self.fichas.iter_mut().filter(|f| f.aliado && !f.salio) {
                f.golpes = 3;
            }
        }
        self.capturas = self.capturas_posibles();
        // Sin nadie con nombre vivo que se lo lleve, el capturado se da por
        // muerto (diseño «fichas que valen», §7.2).
        let sin_captor: Vec<_> = self
            .capturas
            .iter()
            .filter(|(_, captor)| {
                self.ficha(**captor)
                    .is_none_or(|c| self.captor_en_el_mundo(c).is_none())
            })
            .map(|(&f, _)| f)
            .collect();
        for id in sin_captor {
            self.capturas.remove(&id);
            if let Some(f) = self.fichas.iter_mut().find(|f| f.id == id) {
                f.golpes = 3;
            }
        }
        let salieron = self
            .fichas
            .iter()
            .any(|f| f.aliado && f.salio && !f.muerto());
        let logro = if self.rescate || self.botin.is_some() {
            self.extraccion_fuera()
        } else {
            self.objetivo_muerto() || self.batalla_ganada()
        };
        let causa = if salieron {
            if logro {
                CausaFin::SalidaResuelta
            } else {
                CausaFin::RetiradaResuelta
            }
        } else if !self.capturas.is_empty() {
            CausaFin::Captura
        } else {
            CausaFin::Derrota
        };
        let fichas = self
            .fichas
            .iter()
            .map(|f| {
                let r = if f.muerto() {
                    ResultadoFicha::Muerto
                } else if f.salio && !f.aliado {
                    // Un defensor que huyó sigue en el Lugar del encuentro.
                    ResultadoFicha::Permanece(self.lugar)
                } else if f.salio {
                    // Si el portador volvió a entrar y no salió, el evacuado salió solo.
                    self.evacuados
                        .get(&f.id)
                        .copied()
                        .filter(|por| self.ficha(*por).is_some_and(|p| p.salio))
                        .map(ResultadoFicha::Transportado)
                        .unwrap_or(ResultadoFicha::Salio)
                } else if let Some(captor) = self.capturas.get(&f.id) {
                    ResultadoFicha::Capturado(*captor)
                } else {
                    ResultadoFicha::Permanece(self.lugar)
                };
                (f.id, r)
            })
            .collect();
        let mut bienes = BTreeMap::new();
        if let Some(b) = &self.botin {
            bienes.insert(
                b.objeto,
                if b.fuera {
                    ResultadoBien::Extraido(b.portador.ok_or("tesoro extraído sin portador")?)
                } else {
                    if b.portador.is_some() {
                        return Err("tesoro todavía en transporte local".into());
                    }
                    ResultadoBien::Permanece(b.ubicacion_inicial)
                },
            );
        }
        let resultado = ResultadoEncuentro {
            certificado: EstadoCaptura::nuevo(self),
            causa,
            objetivo_cumplido: logro,
            fichas,
            bienes,
            rival_disperso: self.rival_disperso,
        };
        self.validar_conclusion(&resultado)?;
        // Desenlace es únicamente la etiqueta resumida de presentación.
        self.desenlace = Some(match causa {
            CausaFin::SalidaResuelta => Desenlace::Exito,
            CausaFin::RetiradaResuelta => Desenlace::Retirada,
            CausaFin::Captura => {
                let captor = self
                    .ficha(*self.capturas.values().next().ok_or("captura vacía")?)
                    .ok_or("captor ausente")?;
                match self.captor_en_el_mundo(captor) {
                    Some(captor) => Desenlace::Captura { captor },
                    None => Desenlace::Derrota,
                }
            }
            CausaFin::Derrota => Desenlace::Derrota,
        });
        self.resultado = Some(resultado);
        Ok(())
    }
    /// Quién captura, para el mundo: el propio captor si es un actor; si es
    /// un genérico, captura en nombre del jefe, o del primer defensor con
    /// nombre (contrato 15, 4.14); siempre alguien vivo.
    pub fn captor_en_el_mundo(&self, captor: &Ficha) -> Option<IdActor> {
        // Un muerto no toma prisioneros: sin nadie con nombre vivo, no hay
        // cautiverio.
        let vivo = |f: &Ficha| (!f.muerto()).then(|| f.actor()).flatten();
        vivo(captor)
            .or(self.gobernante.filter(|&g| {
                captor.de_la_ciudad()
                    && !self
                        .fichas
                        .iter()
                        .any(|f| f.actor() == Some(g) && f.muerto())
            }))
            .or_else(|| {
                self.lider_defensores
                    .and_then(|l| self.ficha(l))
                    .and_then(vivo)
            })
            .or_else(|| {
                self.fichas
                    .iter()
                    .filter(|f| !f.aliado)
                    .find_map(vivo)
            })
    }
    pub fn validar_conclusion(&self, r: &ResultadoEncuentro) -> Result<(), ErrorEncuentro> {
        if r.fichas.len() != self.fichas.len()
            || self.fichas.iter().any(|f| !r.fichas.contains_key(&f.id))
        {
            return Err("conclusión sin contabilidad total de fichas".into());
        }
        if self.fichas.iter().any(|f| f.aliado && f.sigue_en_pie()) {
            return Err("aún hay participantes activos dentro".into());
        }
        if !r.certificado.coincide(self) {
            return Err(
                "conclusión desactualizada: cambió el estado usado para comprobar las capturas"
                    .into(),
            );
        }
        for f in &self.fichas {
            let valido = match r.fichas[&f.id] {
                ResultadoFicha::Muerto => f.muerto(),
                ResultadoFicha::Salio => {
                    f.salio
                        && !f.muerto()
                        && self
                            .evacuados
                            .get(&f.id)
                            .is_none_or(|por| self.ficha(*por).is_none_or(|p| !p.salio))
                }
                ResultadoFicha::Transportado(por) => {
                    f.salio
                        && !f.muerto()
                        && self.evacuados.get(&f.id) == Some(&por)
                        && self.ficha(por).is_some_and(|p| p.salio)
                }
                ResultadoFicha::Capturado(por) => {
                    !f.muerto()
                        && !f.salio
                        && self.capturas.get(&f.id) == Some(&por)
                        && self.ficha(por).is_some_and(|p| !p.aliado && p.pelea())
                }
                ResultadoFicha::Permanece(lugar) => {
                    lugar == self.lugar
                        && !f.muerto()
                        && (!f.salio || !f.aliado)
                        && !self.capturas.contains_key(&f.id)
                }
            };
            if !valido {
                return Err("resultado de ficha incompatible con su estado".into());
            }
        }
        match &self.botin {
            Some(b) if r.bienes.len() == 1 => match r.bienes.get(&b.objeto) {
                Some(ResultadoBien::Extraido(por)) if b.fuera && b.portador == Some(*por) => {}
                Some(ResultadoBien::Permanece(donde))
                    if !b.fuera && b.portador.is_none() && *donde == b.ubicacion_inicial => {}
                _ => return Err("resultado de bien incompatible".into()),
            },
            None if r.bienes.is_empty() => {}
            _ => return Err("conclusión sin contabilidad total de bienes".into()),
        }
        let salieron = self
            .fichas
            .iter()
            .any(|f| f.aliado && f.salio && !f.muerto());
        let logro = if self.rescate || self.botin.is_some() {
            self.extraccion_fuera()
        } else {
            self.objetivo_muerto() || self.batalla_ganada()
        };
        let valida = match r.causa {
            CausaFin::SalidaResuelta => salieron && logro,
            CausaFin::RetiradaResuelta => salieron && !logro,
            CausaFin::Captura => !salieron && !self.capturas.is_empty(),
            CausaFin::Derrota => !salieron && self.capturas.is_empty(),
        };
        if !valida || r.objetivo_cumplido != logro || r.rival_disperso != self.rival_disperso {
            return Err("causa de conclusión incompatible".into());
        }
        if salieron
            && self.fichas.iter().any(|f| {
                f.aliado
                    && !f.cautivo
                    && !f.muerto()
                    && !f.salio
                    && !self.abandonados_confirmados.contains(&f.id)
            })
        {
            return Err("evacuación incompleta sin confirmación".into());
        }
        Ok(())
    }
}
