use super::*;

/// De quién espera órdenes el jugador.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum QuienOrdena {
    Colectivo(IdColectivo),
    /// El que encabeza el grupo en el que va el jugador.
    Grupo(IdActor),
    /// El que lo tiene preso: nadie le da órdenes, solo pasa el tiempo.
    Captor(IdActor),
    /// Nadie: está libre y deja pasar los días.
    Nadie,
}
pub(super) struct EsperaOrdenes {
    pub id: IdEspera,
    pub quien: QuienOrdena,
    /// Dónde estaba el jugador al empezar el último intervalo.
    pub lugar: IdLugar,
    pub intervalo: u64,
    pub cancelar: bool,
    /// En este intervalo se mostró un evento: al terminar, decide el jugador.
    pub hubo_evento: bool,
}
impl Partida {
    pub(super) fn quien_ordena(&self) -> Option<QuienOrdena> {
        let jugador = self.mundo.actor_jugador();
        self.mundo
            .colectivo_de(jugador)
            .map(QuienOrdena::Colectivo)
            .or(self.mundo.lider_de(jugador).map(QuienOrdena::Grupo))
            .or(self.mundo.captor_de(jugador).map(QuienOrdena::Captor))
            .or(Some(QuienOrdena::Nadie))
    }
    /// Está libre, o encabeza la compañía en la que va.
    pub(super) fn decide_solo(&self) -> bool {
        self.quien_ordena() == Some(QuienOrdena::Nadie)
            || compania_del_jugador(&self.mundo).is_some()
    }
}
impl Partida {
    pub(super) fn procesar_espera(
        &mut self,
        i: IntencionFrontend,
    ) -> Result<VistaSesion, ErrorIntencion> {
        match i {
            IntencionFrontend::EsperarOrdenes { campamento } => {
                let VistaSesion::Acampando(camp) = &self.vista else {
                    return Err(ErrorIntencion::FaseIncompatible);
                };
                if camp.id != campamento {
                    return Err(ErrorIntencion::CampamentoNoVigente);
                }
                if !camp.puede_esperar_ordenes || self.acampada.is_none() {
                    return Err(ErrorIntencion::FaseIncompatible);
                }
                let quien = self
                    .quien_ordena()
                    .ok_or(ErrorIntencion::FaseIncompatible)?;
                if self.mundo_visible.causa_indisponibilidad.is_some() {
                    return Err(ErrorIntencion::FaseIncompatible);
                }
                self.ordinal = self
                    .ordinal
                    .checked_add(1)
                    .ok_or(ErrorIntencion::FaseIncompatible)?;
                self.espera = Some(EsperaOrdenes {
                    id: IdEspera(self.ordinal),
                    quien,
                    lugar: self.mundo.ubicacion_grupo(),
                    intervalo: 0,
                    cancelar: false,
                    hubo_evento: false,
                });
                self.eventos.actividades.clear();
                self.publicar_espera();
            }
            IntencionFrontend::AvanzarEspera { espera, intervalo } => {
                if !matches!(self.vista, VistaSesion::EsperandoOrdenes(_)) {
                    return Err(ErrorIntencion::FaseIncompatible);
                }
                let lugar = self.mundo.ubicacion_grupo();
                let e = self
                    .espera
                    .as_mut()
                    .filter(|e| e.id == espera && e.intervalo == intervalo && !e.cancelar)
                    .ok_or(ErrorIntencion::FaseIncompatible)?;
                e.lugar = lugar;
                // En la prisión pasa un mes por vez: pueden ser años.
                let dias = if matches!(e.quien, QuienOrdena::Captor(_)) {
                    30
                } else {
                    1
                };
                e.intervalo = e
                    .intervalo
                    .checked_add(1)
                    .ok_or(ErrorIntencion::FaseIncompatible)?;
                self.inicio = InstanteAccion {
                    fecha: self.mundo.fecha(),
                    fraccion: self.resto,
                };
                let tiempo = desert_tiger_core::TiempoAccion {
                    duracion: Duracion::desde_dias(dias),
                    fraccion: FraccionDia::CERO,
                };
                if let Err(error) = self.concluir_accion(tiempo) {
                    self.fatal(error.codigo(), error.detalle());
                }
            }
            IntencionFrontend::CancelarEspera { espera } => {
                let e = self
                    .espera
                    .as_mut()
                    .filter(|e| e.id == espera)
                    .ok_or(ErrorIntencion::FaseIncompatible)?;
                e.cancelar = true;
                if matches!(self.vista, VistaSesion::EsperandoOrdenes(_)) {
                    self.terminar_cierre()
                        .map_err(|_| ErrorIntencion::FaseIncompatible)?;
                }
            }
            IntencionFrontend::ContinuarCierre { token } => {
                if !matches!(self.vista,VistaSesion::ProcesandoCierre{token:t} if t==token) {
                    return Err(ErrorIntencion::FaseIncompatible);
                }
                if let Err(error) = self.conducir_eventos() {
                    self.fatal(CodigoFatalSesion::EventoNarrativo, error);
                }
            }
            _ => return Err(ErrorIntencion::FaseIncompatible),
        }
        Ok(self.vista())
    }
    /// El jugador lleva a su compañía: se la manda, y el tiempo pasa hasta que
    /// llega o hasta que algo lo corta.
    pub(super) fn viajar_con_compania(
        &mut self,
        destino: IdLugar,
    ) -> Result<VistaSesion, ErrorIntencion> {
        use desert_tiger_core::{Encargo, LoteOperaciones, OperacionMundo};
        let jugador = self.mundo.actor_jugador();
        let quien = self
            .quien_ordena()
            .ok_or(ErrorIntencion::FaseIncompatible)?;
        let id = self
            .ordinal
            .checked_add(1)
            .ok_or(ErrorIntencion::FaseIncompatible)?;
        let acampada = acciones::iniciar_acampada(&self.mundo, jugador)
            .map_err(ErrorIntencion::AcampadaRechazada)?;
        self.mundo
            .aplicar_lote(LoteOperaciones::uno(OperacionMundo::Ordenar {
                de: jugador,
                a: jugador,
                encargo: Encargo::Viajar(destino),
                desde: self.mundo.fecha(),
            }))
            .map_err(|_| ErrorIntencion::FaseIncompatible)?;
        self.ordinal = id;
        self.acampada = Some(acampada);
        self.espera = Some(EsperaOrdenes {
            id: IdEspera(id),
            quien,
            lugar: self.mundo.ubicacion_grupo(),
            intervalo: 0,
            cancelar: false,
            hubo_evento: false,
        });
        self.eventos.actividades.clear();
        self.publicar_espera();
        Ok(self.vista())
    }
    pub fn espera_activa(&self) -> Option<IdEspera> {
        self.espera.as_ref().map(|e| e.id)
    }
    fn publicar_espera(&mut self) {
        let e = self.espera.as_ref().expect("espera vigente");
        self.vista = VistaSesion::EsperandoOrdenes(VistaEsperaOrdenes {
            id: e.id,
            intervalo: e.intervalo,
            libre: self.decide_solo(),
        });
    }
    pub(super) fn reconstruir_campamento(&mut self, id: IdCampamento) -> Result<(), String> {
        if self.acampada.is_none() {
            return Err("campamento sin acampada".into());
        }
        let m = &self.mundo_visible;
        self.vista = VistaSesion::Acampando(VistaCampamento {
            id,
            descanso_cubierto: self
                .acampada
                .as_ref()
                .is_some_and(|a| a.descanso_cubierto()),
            lugar: m.lugar_jugador,
            colectivo: m.colectivo.clone(),
            puede_esperar_ordenes: self.quien_ordena().is_some()
                && m.causa_indisponibilidad.is_none(),
            puede_ordenar: self.puede_ordenar_algo(),
            preso: self.mundo.preso(self.mundo.actor_jugador()),
            libre: self.decide_solo(),
            integrantes: m
                .companeros
                .iter()
                .chain(std::iter::once(&m.jugador))
                .map(|a| IntegranteCampamento {
                    actor: a.id,
                    nombre: a.nombre.clone(),
                })
                .collect(),
        });
        Ok(())
    }
    pub(super) fn terminar_cierre(&mut self) -> Result<(), String> {
        self.cierre = None;
        // Nadie sigue la historia del que murió.
        if self.mundo_visible.causa_indisponibilidad == Some(CausaIndisponibilidad::JugadorMuerto) {
            self.terminar_partida();
            return Ok(());
        }
        if let Some(e) = self.espera.as_ref() {
            let compatible = self.quien_ordena() == Some(e.quien)
                && self.mundo_visible.causa_indisponibilidad.is_none();
            // El colectivo actúa cuando un evento lo mueve o lo usa; el que
            // encabeza, cuando se lleva al grupo a otro lugar.
            let actuo = match e.quien {
                QuienOrdena::Colectivo(c) => self.eventos.actividades.contains(&c),
                QuienOrdena::Captor(_) | QuienOrdena::Nadie => false,
                QuienOrdena::Grupo(_) => self.mundo.ubicacion_grupo() != e.lugar,
            };
            // Lo que se mostró corta la espera: el tiempo no sigue solo detrás
            // de una escena. Si el que manda ya actuó, no hay campamento al
            // que volver.
            if compatible && (e.cancelar || (e.hubo_evento && !actuo)) {
                self.espera = None;
                self.ordinal = self.ordinal.checked_add(1).ok_or("IDs agotados")?;
                self.reconstruir_campamento(IdCampamento(self.ordinal))?;
                return Ok(());
            }
            if compatible && !actuo {
                self.publicar_espera();
                return Ok(());
            }
            self.espera = None;
            self.acampada = None;
        }
        self.vista = VistaSesion::Disponible(self.mundo_visible.clone());
        Ok(())
    }
}
