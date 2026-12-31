use super::*;
use crate::eventos::coordinador::{Coordinador, Salida};
use crate::fase_npc;
use desert_tiger_core::acciones::SolicitudAccion;
use desert_tiger_core::acciones::intervenciones::{
    self as motor, ClasePunto, ContextoIntervencion, IdIntervencion, ResolucionPunto, SalidaMotor,
};

/// Lo que van haciendo los NPC en su turno.
#[derive(Default)]
pub(super) struct TurnoNpc {
    resumen: ResumenNpc,
}
pub(super) enum Continuacion {
    IniciarRecuperacion(crate::IdObjeto),
    IniciarRescate(IdActor),
    Encuentro,
    IniciarAtaque(IdActor),
    Inicial,
    AntesNpc,
    Motor(IdIntervencion),
    Restaurar(Box<VistaSesion>),
    Cerrar,
    /// Un NPC está por hacer algo: el índice de su conducta y qué.
    NpcPorHacer(usize, SolicitudAccion),
    /// Ya lo hizo.
    NpcHizo(usize),
    DespuesNpc,
    Disponible,
}
impl Partida {
    pub(super) fn contexto_sesion(&self, clase: ClasePunto) -> ContextoIntervencion {
        ContextoIntervencion {
            clase,
            actor: self.mundo.actor_jugador(),
            accion: None,
            objetivo: None,
            lugar: self.mundo.ubicacion_grupo(),
            participantes: std::iter::once(self.mundo.actor_jugador())
                .chain(self.mundo.grupo().integrantes().iter().copied())
                .collect(),
            instante: InstanteAccion {
                fecha: self.mundo.fecha(),
                fraccion: self.resto,
            },
            logrado: None,
        }
    }
    /// Abre un momento de la acción de un NPC. Si ningún evento espera nada
    /// ahí, sigue de largo.
    fn abrir_ajeno(
        &mut self,
        (clase, logrado): (ClasePunto, Option<bool>),
        SolicitudAccion::Viajar { actor, destino }: SolicitudAccion,
        continuar: Continuacion,
    ) -> Result<(), String> {
        let mut ctx = self.contexto_sesion(clase);
        ctx.actor = actor;
        ctx.accion = Some("viajar");
        ctx.objetivo = Some(desert_tiger_core::ExtremoRelacion::Lugar(destino));
        ctx.lugar = self.mundo.ubicacion_actor(actor).ok_or("NPC sin lugar")?;
        ctx.participantes = std::iter::once(actor)
            .chain(self.mundo.grupo_de(actor).integrantes().iter().copied())
            .collect();
        ctx.logrado = logrado;
        self.eventos.ajena = true;
        self.abrir_eventos(ctx, continuar)
    }
    /// Sigue el turno de los NPC desde la conducta con ese número.
    fn seguir_turno_npc(&mut self, desde: usize) -> Result<(), String> {
        for i in desde..self.contenido.politicas().len() {
            let Some(solicitud) = fase_npc::decidir(
                &self.mundo,
                fase_npc::en_orden(self.contenido.politicas())[i],
                self.contenido.claves(),
                &mut self.turno_npc.resumen,
            )
            .map_err(|e| e.0)?
            else {
                continue;
            };
            if Coordinador::escucha(self.contenido.eventos(), ClasePunto::ViajarInicio) {
                return self.abrir_ajeno(
                    (ClasePunto::ViajarInicio, None),
                    solicitud,
                    Continuacion::NpcPorHacer(i, solicitud),
                );
            }
            if self.actuar_npc(i, solicitud)? {
                return Ok(());
            }
        }
        let resumen = std::mem::take(&mut self.turno_npc).resumen;
        self.publicar_turno_npc((!resumen.entradas().is_empty()).then_some(resumen))
            .map_err(FalloCierreAccion::detalle)?;
        self.abrir_eventos(
            self.contexto_sesion(ClasePunto::FaseNpcTerminada),
            Continuacion::DespuesNpc,
        )
    }
    /// El NPC hace lo que decidió. Con `true`, se abrió un evento que sigue el
    /// turno cuando termine.
    fn actuar_npc(&mut self, i: usize, solicitud: SolicitudAccion) -> Result<bool, String> {
        let inicio = InstanteAccion {
            fecha: self.mundo.fecha(),
            fraccion: self.resto,
        };
        let logrado = fase_npc::realizar(
            &mut self.mundo,
            solicitud,
            &self.rumbos,
            inicio,
            self.azar.as_mut(),
            &mut self.turno_npc.resumen,
        )
        .map_err(|e| e.0)?;
        let Some(logrado) = logrado else {
            return Ok(false);
        };
        if !Coordinador::escucha(self.contenido.eventos(), ClasePunto::AccionTerminada) {
            return Ok(false);
        }
        self.abrir_ajeno(
            (ClasePunto::AccionTerminada, Some(logrado)),
            solicitud,
            Continuacion::NpcHizo(i),
        )?;
        Ok(true)
    }
    pub(super) fn abrir_eventos(
        &mut self,
        ctx: ContextoIntervencion,
        continuar: Continuacion,
    ) -> Result<(), String> {
        self.eventos.abrir(ctx)?;
        self.continuacion_evento = Some(continuar);
        self.conducir_eventos()
    }
    pub(super) fn abrir_fechas(
        &mut self,
        inicio: InstanteAccion,
        inclusiva: bool,
        continuar: Continuacion,
    ) -> Result<(), String> {
        self.eventos.abrir_fechas(
            self.contexto_sesion(ClasePunto::Disponible),
            inicio,
            inclusiva,
            self.contenido.eventos(),
        )?;
        self.continuacion_evento = Some(continuar);
        self.conducir_eventos()
    }
    pub(super) fn conducir_eventos(&mut self) -> Result<(), String> {
        let raiz = &self.ejecucion;
        let integrantes_antes = self.mundo.grupo().integrantes().to_vec();
        let ubicacion_directa = self
            .mundo
            .actor(self.mundo.actor_jugador())
            .ok_or("jugador ausente")?
            .ubicacion();
        let activa = matches!(self.continuacion_evento, Some(Continuacion::Motor(_)));
        let local = matches!(self.continuacion_evento, Some(Continuacion::Encuentro));
        let camp = matches!(self.continuacion_evento,Some(Continuacion::Restaurar(ref v)) if matches!(**v,VistaSesion::Acampando(_)));
        let presentacion = self.contenido.presentacion();
        let rumbos = std::cell::RefCell::new(None);
        let salida = self.eventos.conducir(
            &mut self.mundo,
            self.contenido.claves(),
            self.contenido.eventos(),
            self.azar.as_mut(),
            |m, interrumpir| {
                // Un evento puede cambiar los lugares y sus conexiones.
                *rumbos.borrow_mut() = Some(crate::contexto_viaje::construir(m, presentacion)?);
                if activa && !interrumpir && m.grupo().integrantes() != integrantes_antes {
                    return Err("el evento cambia el grupo de un viaje pendiente".into());
                }
                if activa
                    && !interrumpir
                    && (m.lider_de(m.actor_jugador()).is_some() || m.preso(m.actor_jugador()))
                {
                    return Err("el evento retiene al jugador en un viaje pendiente".into());
                }
                if activa
                    && !interrumpir
                    && m.actor(m.actor_jugador())
                        .is_none_or(|a| a.ubicacion() != ubicacion_directa)
                {
                    return Err(
                        "no se cambia pertenencia del Grupo durante un Viajar suspendido".into(),
                    );
                }
                if activa
                    && !interrumpir
                    && let Some(e) = raiz
                {
                    e.validar_continuacion(m).map_err(|e| e.to_string())?;
                }
                if local
                    && (m.grupo().integrantes() != integrantes_antes
                        || m.actor(m.actor_jugador())
                            .is_none_or(|a| a.ubicacion() != ubicacion_directa))
                {
                    return Err(
                        "el evento local no puede cambiar el grupo ni su ubicación mundial".into(),
                    );
                }
                if camp
                    && m.actor(m.actor_jugador())
                        .is_some_and(|a| a.caracteristicas().any(|c| c.como_str() == "muerto"))
                {
                    return Err("el evento invalida el campamento preparado".into());
                }
                Ok(())
            },
        )?;
        if let Some(rumbos) = rumbos.into_inner() {
            self.rumbos = rumbos;
        }
        for lugar in std::mem::take(&mut self.eventos.posiciones_observadas) {
            let centro = self
                .contenido
                .presentacion()
                .lugar(lugar)
                .and_then(|p| p.coordenada_central())
                .ok_or("Lugar visitado sin coordenadas")?;
            self.vision.observar(&self.mapa, centro);
        }
        if self.mundo_visible.lugar_jugador != self.mundo.ubicacion_grupo() {
            let centro = self
                .contenido
                .presentacion()
                .lugar(self.mundo.ubicacion_grupo())
                .and_then(|p| p.coordenada_central())
                .ok_or("Lugar sin coordenadas")?;
            self.vision.observar(&self.mapa, centro);
        }
        let resumen = self.mundo_visible.resumen_npc_reciente.clone();
        self.mundo_visible = proyectar_mundo(
            &self.mundo,
            &self.mapa,
            &self.contenido,
            &self.vision,
            resumen,
        )?;
        match salida {
            Salida::Pendiente => {
                self.ordinal = self.ordinal.checked_add(1).ok_or("IDs agotados")?;
                self.vista = VistaSesion::ProcesandoCierre {
                    token: IdContinuacionCierre(self.ordinal),
                };
                Ok(())
            }
            Salida::Vista(v) => {
                if let Some(e) = &mut self.espera {
                    e.hubo_evento = true;
                }
                self.mundo_visible
                    .mostrar_expresion_grupo(v.expresion.as_deref());
                self.vista = if v.opciones.is_empty() {
                    VistaSesion::PresentandoEvento(*v)
                } else {
                    VistaSesion::EsperandoDecisionEvento(*v)
                };
                Ok(())
            }
            Salida::Combate(pelea) => self.iniciar_batalla(&pelea),
            Salida::Fin {
                omitir,
                interrumpir,
            } => {
                let continuar = self
                    .continuacion_evento
                    .take()
                    .ok_or("continuación narrativa ausente")?;
                if self.eventos.desenlace().is_some() {
                    self.terminar_partida();
                    return Ok(());
                }
                match continuar {
                    Continuacion::Encuentro => self.restaurar_encuentro(),
                    Continuacion::IniciarRecuperacion(objetivo) => {
                        if interrumpir {
                            self.vista = VistaSesion::Disponible(self.mundo_visible.clone());
                            Ok(())
                        } else {
                            self.iniciar_recuperacion_local(objetivo)
                        }
                    }
                    Continuacion::IniciarRescate(objetivo) => {
                        if interrumpir {
                            self.vista = VistaSesion::Disponible(self.mundo_visible.clone());
                            Ok(())
                        } else {
                            self.iniciar_rescate_local(objetivo)
                        }
                    }
                    Continuacion::IniciarAtaque(objetivo) => {
                        if interrumpir {
                            self.vista = VistaSesion::Disponible(self.mundo_visible.clone());
                            Ok(())
                        } else {
                            self.iniciar_ataque_local(objetivo)
                        }
                    }

                    Continuacion::Inicial => self.abrir_eventos(
                        self.contexto_sesion(ClasePunto::Disponible),
                        Continuacion::Disponible,
                    ),
                    Continuacion::AntesNpc => {
                        self.turno_npc = TurnoNpc::default();
                        self.seguir_turno_npc(0)
                    }
                    Continuacion::NpcPorHacer(i, solicitud) => {
                        self.eventos.ajena = false;
                        // El evento pudo matarlo, apresarlo o darle otro lugar.
                        let puede = !interrumpir && {
                            let SolicitudAccion::Viajar { actor, .. } = solicitud;
                            fase_npc::puede_actuar(&self.mundo, actor)
                        };
                        if puede && self.actuar_npc(i, solicitud)? {
                            return Ok(());
                        }
                        self.seguir_turno_npc(i + 1)
                    }
                    Continuacion::NpcHizo(i) => {
                        self.eventos.ajena = false;
                        self.seguir_turno_npc(i + 1)
                    }
                    Continuacion::Motor(id) => {
                        let e = self.ejecucion.as_mut().ok_or("viaje suspendido ausente")?;
                        let r = if interrumpir {
                            ResolucionPunto::Interrumpir
                        } else if omitir {
                            ResolucionPunto::OmitirRelato
                        } else {
                            ResolucionPunto::EjecutarGenerico
                        };
                        let salida = motor::resolver_punto(
                            &mut self.mundo,
                            e,
                            id,
                            r,
                            &ContextoAccion {
                                inicio: self.inicio,
                                rumbos: &self.rumbos,
                            },
                            self.azar.as_mut(),
                        )
                        .map_err(|e| e.to_string())?;
                        self.publicar(salida)
                    }
                    Continuacion::Restaurar(v) => {
                        if let VistaSesion::Acampando(camp) = *v {
                            self.reconstruir_campamento(camp.id)
                        } else {
                            self.vista = VistaSesion::Disponible(self.mundo_visible.clone());
                            Ok(())
                        }
                    }
                    Continuacion::Cerrar => {
                        self.limpiar_accion();
                        self.abrir_fechas(self.inicio, false, Continuacion::AntesNpc)
                    }
                    Continuacion::DespuesNpc => self.abrir_eventos(
                        self.contexto_sesion(ClasePunto::Disponible),
                        Continuacion::Disponible,
                    ),
                    // Lo que dejó la batalla (heridos, presos, muertos) tiene
                    // sus propios eventos.
                    Continuacion::Disponible if std::mem::take(&mut self.hubo_batalla) => self
                        .abrir_eventos(
                            self.contexto_sesion(ClasePunto::AccionTerminada),
                            Continuacion::Disponible,
                        ),
                    Continuacion::Disponible => self.terminar_cierre(),
                }
            }
        }
    }
    pub(super) fn publicar(&mut self, salida: SalidaMotor) -> Result<(), String> {
        match salida {
            SalidaMotor::Punto(p) => self.abrir_eventos(p.contexto, Continuacion::Motor(p.id)),
            SalidaMotor::Paso(paso) => self.publicar_generico(*paso),
        }
    }
}
