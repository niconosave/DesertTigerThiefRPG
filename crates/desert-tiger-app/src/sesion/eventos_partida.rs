use super::*;
use crate::eventos::coordinador::{Coordinador, Salida};
use crate::fase_npc;
use desert_tiger_core::acciones::intervenciones::{
    self as motor, ClasePunto, ContextoIntervencion, IdIntervencion, ResolucionPunto, SalidaMotor,
};
use desert_tiger_core::acciones::{self, SolicitudAccion};
use desert_tiger_core::{
    Asedio, ExtremoRelacion, FinAsedio, IdColectivo, LoteOperaciones, OperacionMundo, Orden,
    PasoOrden, PasoViaje,
};
use std::collections::VecDeque;

/// Lo que van haciendo los NPC en su turno.
#[derive(Default)]
pub(super) struct TurnoNpc {
    resumen: ResumenNpc,
    /// Los viajes que terminaron y todavía no se contaron, y si llegaron.
    terminados: VecDeque<PasoViaje>,
    /// Hasta qué fecha ya se vieron las citas; `None`, no queda ninguna.
    citas: Option<Fecha>,
    /// En qué día va: lo que pasa ahora puede haber pasado hace semanas.
    dia: Option<Fecha>,
    /// La conducta que sigue.
    sigue: usize,
    /// Hasta qué día ya se miraron los motivos.
    motivos: Option<Fecha>,
}
/// Qué pasó al mirar los asedios o las órdenes.
enum Paso {
    /// Se abrió un evento: el turno sigue cuando termine.
    Evento,
    Cambio,
    Nada,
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
    /// Alguien está por salir de viaje.
    NpcPorHacer(ExtremoRelacion),
    /// Terminó el suyo.
    NpcHizo,
    /// Está por empezar un asedio.
    AsedioPorEmpezar(IdColectivo),
    /// Le llegó una orden.
    OrdenRecibida(IdActor),
    /// Está por prender el fuego.
    PorIncendiar(IdActor, IdLugar),
    /// La ciudad está por caer.
    AsedioPorCaer(IdColectivo, FinAsedio),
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
    /// Abre un momento del viaje de otro. Con `false`, ningún evento espera
    /// nada ahí, o no lo lleva nadie.
    fn abrir_ajeno(
        &mut self,
        (clase, logrado): (ClasePunto, Option<bool>),
        (viajero, destino): (ExtremoRelacion, IdLugar),
        cuando: InstanteAccion,
        continuar: Continuacion,
    ) -> Result<bool, String> {
        let Some(actor) = self
            .mundo
            .quien_viaja(viajero)
            .filter(|_| Coordinador::escucha(self.contenido.eventos(), clase))
        else {
            return Ok(false);
        };
        let mut ctx = self.contexto_sesion(clase);
        ctx.instante = cuando;
        ctx.actor = actor;
        ctx.accion = Some("viajar");
        ctx.objetivo = Some(ExtremoRelacion::Lugar(destino));
        ctx.lugar = self.mundo.ubicacion_actor(actor).ok_or("NPC sin lugar")?;
        ctx.participantes = match viajero {
            ExtremoRelacion::Colectivo(c) => {
                self.mundo.miembros_colectivo(c).unwrap_or(&[]).to_vec()
            }
            _ => std::iter::once(actor)
                .chain(self.mundo.grupo_de(actor).integrantes().iter().copied())
                .collect(),
        };
        ctx.logrado = logrado;
        self.eventos.ajena = true;
        self.abrir_eventos(ctx, continuar)?;
        Ok(true)
    }
    fn ahora(&self) -> InstanteAccion {
        InstanteAccion {
            fecha: self.mundo.fecha(),
            fraccion: self.resto,
        }
    }
    /// Los demás siguen viajando hasta ese momento.
    pub(super) fn avanzar_viajes(&mut self, hasta: InstanteAccion) {
        // Lo que pasó antes se anota antes.
        if self.mundo.viajes().next().is_some() {
            self.anotar_cronica();
        }
        while let Some(p) = self.mundo.avanzar_viajes(hasta) {
            self.eventos.cronica.observar(
                &self.mundo,
                &self.contenido.eventos().nombres,
                p.cuando.fecha,
                false,
            );
            if p.fin.is_some() {
                if let ExtremoRelacion::Colectivo(c) = p.viajero {
                    self.eventos.actividades.insert(c);
                }
                self.turno_npc.terminados.push_back(p);
            }
        }
    }
    /// La próxima cita que cae dentro de lo que duró la acción.
    fn proxima_cita(&self) -> Option<Fecha> {
        use std::ops::Bound::{Excluded, Included};
        let (desde, hasta) = (self.turno_npc.citas?, self.mundo.fecha());
        if desde >= hasta {
            return None;
        }
        let eventos = self.contenido.eventos();
        let entre = (Excluded(desde), Included(hasta));
        let cita = eventos.fechas.range(entre).next().map(|(f, _)| *f);
        // El día en que se puede soltar un motivo también se mira.
        cita.into_iter()
            .chain(eventos.dias.range(entre).next().copied())
            .min()
    }
    /// Los que ese día se sueltan a hacer lo que querían, una vez por día.
    fn seguir_motivos(&mut self) -> Result<Paso, String> {
        let dia = self.dia_del_turno();
        if self.turno_npc.motivos == Some(dia) {
            return Ok(Paso::Nada);
        }
        self.turno_npc.motivos = Some(dia);
        if !self
            .eventos
            .hay_motivos(self.contenido.eventos(), &self.mundo, dia)
        {
            return Ok(Paso::Nada);
        }
        let mut ctx = self.contexto_sesion(ClasePunto::Motivos);
        ctx.instante = self.a_primera_hora(dia);
        self.abrir_eventos(ctx, Continuacion::NpcHizo)?;
        Ok(Paso::Evento)
    }
    /// Hasta cuándo pueden viajar los demás: una cita ocurre a primera hora, y
    /// nadie llega después de ella antes de que ocurra.
    fn limite_viajes(&self) -> InstanteAccion {
        let (cita, tramo) = (self.proxima_cita(), self.proximo_tramo().map(|t| t.0));
        cita.into_iter().chain(tramo).min().map_or_else(
            || self.ahora(),
            |fecha| InstanteAccion {
                fecha,
                fraccion: FraccionDia::CERO,
            },
        )
    }
    /// Ese día, sin pasarse de ahora.
    fn a_primera_hora(&self, fecha: Fecha) -> InstanteAccion {
        let ahora = self.ahora();
        if fecha < ahora.fecha {
            InstanteAccion {
                fecha,
                fraccion: FraccionDia::CERO,
            }
        } else {
            ahora
        }
    }
    /// El próximo tramo de un asedio que ya llegó, y de cuál.
    fn proximo_tramo(&self) -> Option<(Fecha, IdColectivo)> {
        self.mundo
            .asedios()
            .filter_map(|a| Some((a.proximo()?, a.colectivo())))
            .filter(|(f, _)| *f <= self.mundo.fecha())
            .min()
    }
    /// Abre un momento de un asedio. Con `false`, ningún evento espera nada ahí.
    fn momento_asedio(
        &mut self,
        (clase, accion, logrado): (ClasePunto, &'static str, Option<bool>),
        a: &Asedio,
        continuar: Continuacion,
    ) -> Result<bool, String> {
        if !Coordinador::escucha(self.contenido.eventos(), clase) {
            return Ok(false);
        }
        let mut ctx = self.contexto_sesion(clase);
        ctx.instante = self.a_primera_hora(self.dia_del_turno());
        ctx.actor = a.quien();
        ctx.accion = Some(accion);
        ctx.objetivo = Some(ExtremoRelacion::Lugar(a.lugar()));
        ctx.lugar = a.lugar();
        ctx.participantes = self
            .mundo
            .miembros_colectivo(a.colectivo())
            .unwrap_or(&[])
            .to_vec();
        ctx.logrado = logrado;
        self.eventos.ajena = true;
        self.abrir_eventos(ctx, continuar)?;
        Ok(true)
    }
    /// En qué día va el turno, que puede venir atrasado.
    fn dia_del_turno(&self) -> Fecha {
        self.turno_npc.dia.unwrap_or(self.mundo.fecha())
    }
    /// Los asedios que empiezan y los que terminan.
    fn seguir_asedios(&mut self) -> Result<Paso, String> {
        let asedios: Vec<_> = self.mundo.asedios().cloned().collect();
        for a in asedios {
            let c = a.colectivo();
            let fin = self.mundo.fin_de_asedio(c);
            if !a.empezo() && fin.is_none() {
                self.turno_npc.dia = Some(a.desde());
                if self.momento_asedio(
                    (ClasePunto::AsediarInicio, "asediar", None),
                    &a,
                    Continuacion::AsedioPorEmpezar(c),
                )? {
                    return Ok(Paso::Evento);
                }
                return self.empezar_asedio(c);
            }
            let Some(fin) = fin else {
                continue;
            };
            // Un evento ya pudo cambiarla de manos.
            let falta = a.empezo()
                && fin != FinAsedio::Resiste
                && self.mundo.gobernantes(a.lugar()).all(|g| g != a.ordena());
            if falta
                && self.momento_asedio(
                    (ClasePunto::TomarInicio, "tomar", None),
                    &a,
                    Continuacion::AsedioPorCaer(c, fin),
                )?
            {
                return Ok(Paso::Evento);
            }
            return self.terminar_asedio(c, fin);
        }
        Ok(Paso::Nada)
    }
    /// Las órdenes que llegan, y lo próximo que hace cada uno para cumplir la
    /// suya.
    fn seguir_ordenes(&mut self) -> Result<Paso, String> {
        let ordenes: Vec<_> = self.mundo.ordenes().cloned().collect();
        for o in ordenes {
            if o.recibida() {
                self.turno_npc.dia = Some(o.desde());
                if self.momento_orden(&o, None)? {
                    return Ok(Paso::Evento);
                }
                self.mundo.aceptar_orden(o.a());
                return Ok(Paso::Cambio);
            }
            let paso = self
                .mundo
                .seguir_orden(o.a(), self.dia_del_turno())
                .map_err(|e| e.to_string())?;
            match paso {
                PasoOrden::Nada => {}
                PasoOrden::Cambio => return Ok(Paso::Cambio),
                PasoOrden::PorIncendiar(l) => {
                    let continuar = Continuacion::PorIncendiar(o.a(), l);
                    if self.momento_fuego(o.a(), l, None, continuar)? {
                        return Ok(Paso::Evento);
                    }
                    return self.incendiar(o.a(), l);
                }
                PasoOrden::Fin(cumplida) => return self.terminar_orden(&o, cumplida),
            }
        }
        Ok(Paso::Nada)
    }
    fn incendiar(&mut self, a: IdActor, l: IdLugar) -> Result<Paso, String> {
        self.mundo.incendiar(a, l).map_err(|e| e.to_string())?;
        self.anotar_en(self.dia_del_turno());
        Ok(
            if self.momento_fuego(a, l, Some(true), Continuacion::NpcHizo)? {
                Paso::Evento
            } else {
                Paso::Cambio
            },
        )
    }
    /// Alguien está por incendiar un lugar, o ya lo hizo.
    fn momento_fuego(
        &mut self,
        a: IdActor,
        l: IdLugar,
        logrado: Option<bool>,
        continuar: Continuacion,
    ) -> Result<bool, String> {
        let clase = match logrado {
            None => ClasePunto::IncendiarInicio,
            Some(_) => ClasePunto::AccionTerminada,
        };
        if !Coordinador::escucha(self.contenido.eventos(), clase) {
            return Ok(false);
        }
        let mut ctx = self.contexto_sesion(clase);
        ctx.instante = self.a_primera_hora(self.dia_del_turno());
        ctx.actor = a;
        ctx.accion = Some("incendiar");
        ctx.objetivo = Some(ExtremoRelacion::Lugar(l));
        ctx.lugar = l;
        ctx.participantes = vec![a];
        ctx.logrado = logrado;
        self.eventos.ajena = true;
        self.abrir_eventos(ctx, continuar)?;
        Ok(true)
    }
    fn terminar_orden(&mut self, o: &Orden, cumplida: bool) -> Result<Paso, String> {
        self.mundo.olvidar_orden(o.a());
        Ok(if self.momento_orden(o, Some(cumplida))? {
            Paso::Evento
        } else {
            Paso::Cambio
        })
    }
    /// Le llega una orden, o terminó con ella. Con `false`, ningún evento
    /// espera nada ahí.
    fn momento_orden(&mut self, o: &Orden, cumplida: Option<bool>) -> Result<bool, String> {
        let clase = match cumplida {
            None => ClasePunto::OrdenRecibida,
            Some(_) => ClasePunto::AccionTerminada,
        };
        let Some(lugar) = self
            .mundo
            .ubicacion_actor(o.a())
            .filter(|_| Coordinador::escucha(self.contenido.eventos(), clase))
        else {
            return Ok(false);
        };
        let mut ctx = self.contexto_sesion(clase);
        ctx.instante = self.a_primera_hora(self.dia_del_turno());
        ctx.actor = o.a();
        ctx.accion = Some("cumplir");
        ctx.objetivo = Some(ExtremoRelacion::Actor(o.de()));
        ctx.lugar = lugar;
        ctx.participantes = vec![o.a()];
        ctx.logrado = cumplida;
        self.eventos.ajena = true;
        let continuar = match cumplida {
            None => Continuacion::OrdenRecibida(o.a()),
            Some(_) => Continuacion::NpcHizo,
        };
        self.abrir_eventos(ctx, continuar)?;
        Ok(true)
    }
    fn empezar_asedio(&mut self, c: IdColectivo) -> Result<Paso, String> {
        self.mundo.empezar_asedio(c).map_err(|e| e.to_string())?;
        let Some(a) = self.mundo.asedio(c).cloned() else {
            return Ok(Paso::Cambio);
        };
        self.anotar_en(self.dia_del_turno());
        self.reaccion_asedio((ClasePunto::AccionTerminada, "asediar", Some(true)), &a)
    }
    fn terminar_asedio(&mut self, c: IdColectivo, fin: FinAsedio) -> Result<Paso, String> {
        let dia = self.dia_del_turno();
        let Some(a) = self.mundo.asedio(c).cloned() else {
            return Ok(Paso::Cambio);
        };
        self.mundo
            .terminar_asedio(c, fin, dia)
            .map_err(|e| e.to_string())?;
        self.anotar_en(dia);
        if !a.empezo() {
            return Ok(Paso::Cambio);
        }
        let logrado = Some(fin != FinAsedio::Resiste);
        self.reaccion_asedio((ClasePunto::AccionTerminada, "tomar", logrado), &a)
    }
    fn reaccion_asedio(
        &mut self,
        momento: (ClasePunto, &'static str, Option<bool>),
        a: &Asedio,
    ) -> Result<Paso, String> {
        Ok(if self.momento_asedio(momento, a, Continuacion::NpcHizo)? {
            Paso::Evento
        } else {
            Paso::Cambio
        })
    }
    fn seguir_despues(&mut self, paso: Paso) -> Result<(), String> {
        match paso {
            Paso::Evento => Ok(()),
            _ => self.seguir_turno_npc(),
        }
    }
    fn anotar_en(&mut self, dia: Fecha) {
        self.eventos
            .cronica
            .observar(&self.mundo, &self.contenido.eventos().nombres, dia, false);
    }
    /// Terminó la acción del jugador: lo que pasó mientras tanto.
    pub(super) fn empezar_turno_npc(&mut self) -> Result<(), String> {
        self.turno_npc.citas = Some(self.inicio.fecha);
        self.turno_npc.dia = Some(self.inicio.fecha);
        self.seguir_turno_npc()
    }
    /// El turno de los demás, en orden de fecha: los viajes que terminaron, los
    /// que salen y las citas. Al final, lo que decide cada conducta.
    fn seguir_turno_npc(&mut self) -> Result<(), String> {
        loop {
            if let Some(p) = self.turno_npc.terminados.pop_front() {
                let (viajero, destino, llego) = (p.viajero, p.destino, p.fin == Some(true));
                self.turno_npc.dia = Some(p.cuando.fecha);
                if let ExtremoRelacion::Actor(a) = viajero {
                    self.turno_npc
                        .resumen
                        .termino(&self.mundo, a, destino, llego);
                }
                if self.abrir_ajeno(
                    (ClasePunto::AccionTerminada, Some(llego)),
                    (viajero, destino),
                    p.cuando,
                    Continuacion::NpcHizo,
                )? {
                    return Ok(());
                }
                continue;
            }
            let sale = self
                .mundo
                .viajes()
                .find(|v| !v.partio())
                .map(|v| ((v.viajero(), v.destino()), v.desde()));
            if let Some((viaje, desde)) = sale {
                if self.abrir_ajeno(
                    (ClasePunto::ViajarInicio, None),
                    viaje,
                    self.a_primera_hora(desde),
                    Continuacion::NpcPorHacer(viaje.0),
                )? {
                    return Ok(());
                }
                self.partir(viaje.0)?;
                continue;
            }
            match self.seguir_ordenes()? {
                Paso::Evento => return Ok(()),
                Paso::Cambio => continue,
                Paso::Nada => {}
            }
            match self.seguir_asedios()? {
                Paso::Evento => return Ok(()),
                Paso::Cambio => continue,
                Paso::Nada => {}
            }
            match self.seguir_motivos()? {
                Paso::Evento => return Ok(()),
                Paso::Cambio => continue,
                Paso::Nada => {}
            }
            self.avanzar_viajes(self.limite_viajes());
            if !self.turno_npc.terminados.is_empty() {
                continue;
            }
            let (cita, tramo) = (self.proxima_cita(), self.proximo_tramo());
            // El mismo día, primero la cita.
            if let Some(dia) = cita.filter(|c| tramo.is_none_or(|(t, _)| *c <= t)) {
                self.turno_npc.citas = cita;
                self.turno_npc.dia = cita;
                return self.abrir_fecha(dia, Continuacion::AntesNpc);
            }
            if let Some((dia, c)) = tramo {
                self.turno_npc.dia = Some(dia);
                self.mundo.pasar_tramo(c).map_err(|e| e.to_string())?;
                if let Some(a) = self.mundo.asedio(c).cloned()
                    && let Paso::Evento =
                        self.reaccion_asedio((ClasePunto::AsediarTramo, "asediar", None), &a)?
                {
                    return Ok(());
                }
                continue;
            }
            // Ya se vio todo lo que tenía fecha.
            self.turno_npc.dia = None;
            match self.seguir_motivos()? {
                Paso::Evento => return Ok(()),
                Paso::Cambio => continue,
                Paso::Nada => {}
            }
            let politicas = fase_npc::en_orden(self.contenido.politicas());
            let Some(politica) = politicas.get(self.turno_npc.sigue) else {
                break;
            };
            self.turno_npc.sigue += 1;
            let decide = fase_npc::decidir(
                &self.mundo,
                politica,
                self.contenido.claves(),
                &mut self.turno_npc.resumen,
            )
            .map_err(|e| e.0)?;
            if let Some(SolicitudAccion::Viajar { actor, destino }) = decide {
                self.mundo
                    .aplicar_lote(LoteOperaciones::uno(OperacionMundo::EmprenderViaje {
                        viajero: ExtremoRelacion::Actor(actor),
                        destino,
                        desde: self.mundo.fecha(),
                    }))
                    .map_err(|e| e.to_string())?;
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
    /// Sale: se resuelve el viaje entero, y cada etapa espera su día.
    fn partir(&mut self, viajero: ExtremoRelacion) -> Result<(), String> {
        let Some(v) = self.mundo.viaje(viajero) else {
            return Ok(());
        };
        let destino = v.destino();
        let inicio = self.a_primera_hora(v.desde());
        let etapas = match viajero {
            // El que cumple una orden va, sin arrepentirse en el camino.
            ExtremoRelacion::Actor(actor) if self.mundo.orden_de(actor).is_none() => {
                fase_npc::planear(
                    &self.mundo,
                    SolicitudAccion::Viajar { actor, destino },
                    &self.rumbos,
                    inicio,
                    self.azar.as_mut(),
                    &mut self.turno_npc.resumen,
                )
                .map_err(|e| e.0)?
            }
            _ => acciones::planear_viaje_simple(&self.mundo, viajero, destino, inicio),
        };
        let Some(etapas) = etapas else {
            // No hay por dónde: se queda.
            return self.suspender(viajero);
        };
        self.mundo.partir(viajero, etapas);
        self.eventos.cronica.observar(
            &self.mundo,
            &self.contenido.eventos().nombres,
            inicio.fecha,
            false,
        );
        self.avanzar_viajes(self.limite_viajes());
        Ok(())
    }
    fn suspender(&mut self, viajero: ExtremoRelacion) -> Result<(), String> {
        self.mundo
            .aplicar_lote(LoteOperaciones::uno(OperacionMundo::SuspenderViaje {
                viajero,
            }))
            .map_err(|e| e.to_string())?;
        Ok(())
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
    pub(super) fn abrir_fecha(
        &mut self,
        dia: Fecha,
        continuar: Continuacion,
    ) -> Result<(), String> {
        self.eventos.abrir_fecha(
            self.contexto_sesion(ClasePunto::Disponible),
            dia,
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
                    Continuacion::AntesNpc => self.seguir_turno_npc(),
                    Continuacion::NpcPorHacer(viajero) => {
                        self.eventos.ajena = false;
                        if interrumpir {
                            self.suspender(viajero)?;
                        } else {
                            self.partir(viajero)?;
                        }
                        self.seguir_turno_npc()
                    }
                    Continuacion::NpcHizo => {
                        self.eventos.ajena = false;
                        self.seguir_turno_npc()
                    }
                    Continuacion::AsedioPorEmpezar(c) => {
                        self.eventos.ajena = false;
                        let paso = if interrumpir {
                            let dia = self.dia_del_turno();
                            self.mundo
                                .terminar_asedio(c, FinAsedio::Resiste, dia)
                                .map_err(|e| e.to_string())?;
                            Paso::Cambio
                        } else {
                            self.empezar_asedio(c)?
                        };
                        self.seguir_despues(paso)
                    }
                    Continuacion::OrdenRecibida(a) => {
                        self.eventos.ajena = false;
                        let paso = match self.mundo.orden_de(a).cloned() {
                            Some(o) if interrumpir => self.terminar_orden(&o, false)?,
                            _ => {
                                self.mundo.aceptar_orden(a);
                                Paso::Cambio
                            }
                        };
                        self.seguir_despues(paso)
                    }
                    Continuacion::PorIncendiar(a, l) => {
                        self.eventos.ajena = false;
                        let paso = match self.mundo.orden_de(a).cloned() {
                            Some(o) if interrumpir => self.terminar_orden(&o, false)?,
                            Some(_) => self.incendiar(a, l)?,
                            None => Paso::Cambio,
                        };
                        self.seguir_despues(paso)
                    }
                    Continuacion::AsedioPorCaer(c, fin) => {
                        self.eventos.ajena = false;
                        let fin = if interrumpir { FinAsedio::Resiste } else { fin };
                        let paso = self.terminar_asedio(c, fin)?;
                        self.seguir_despues(paso)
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
                        self.empezar_turno_npc()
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
        let hasta = match &salida {
            SalidaMotor::Punto(p) => Some(p.contexto.instante),
            SalidaMotor::Paso(p) => match &**p {
                PasoAccion::Escena(r) => Some(r.instante),
                PasoAccion::Decision(d) => Some(d.escena.instante),
                PasoAccion::Finalizada(_) => None,
            },
        };
        if let Some(hasta) = hasta {
            self.avanzar_viajes(hasta);
        }
        match salida {
            SalidaMotor::Punto(p) => self.abrir_eventos(p.contexto, Continuacion::Motor(p.id)),
            SalidaMotor::Paso(paso) => self.publicar_generico(*paso),
        }
    }
}
