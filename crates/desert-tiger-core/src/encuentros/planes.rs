//! Dirección: cada plan elige su comportamiento y asigna un papel a cada
//! participante disponible.
//!
//! Cada tipo de plan tiene su lógica en un submódulo con tres partes: qué
//! comportamiento usa (`decidir_*`), con qué criterio pasa a otro plan
//! (`cambio_*`) y qué decisión le ofrece al jugador (`oportunidad_*`). Este
//! módulo solo despacha según el tipo.
use super::combate::Decision;
use super::*;

mod asaltar;
mod cambios;
mod defender;
mod emboscar;
mod huir;
mod infiltrarse;
mod oportunidades;
mod retirada;
mod salir;
mod sigilo;
mod vigilar;

use super::combate::Rutas;

/// Paso a otro plan que decide la lógica del plan vigente.
pub(super) struct Cambio {
    pub hacia: TipoPlan,
    pub motivo: MotivoCambioPlan,
    /// Si el cambio se le ofrece antes al jugador: la situación y las
    /// opciones. Sin respuesta, se toma el cambio tal cual.
    pub ofrecido: Option<(Situacion, Vec<Opcion>)>,
    /// Lo que el plan nuevo hereda como consigna al tomarse el cambio sin
    /// preguntar.
    pub consignas: Vec<Consigna>,
}

impl PlanLocal {
    pub(super) fn inicial(
        id: IdPlan,
        tipo: TipoPlan,
        proposito: PropositoPlan,
        participantes: Vec<IdFicha>,
    ) -> Self {
        Self {
            tipo,
            id,
            proposito,
            prioridad: 10,
            participantes,
            estado: EstadoPlan::Activo,
            bloqueo: None,
            origen: OrigenPlan::Inicial,
            puesto: None,
            consignas: vec![],
            avance: Avance::default(),
            respondidas: BTreeSet::new(),
        }
    }
    pub fn tiene(&self, consigna: Consigna) -> bool {
        self.consignas.contains(&consigna)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MotivoBloqueo {
    SinParticipantes,
    SinRuta,
    SinProgreso,
    PresupuestoAgotado,
    ParticipanteNoDisponible,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DireccionFicha {
    pub id: IdComportamiento,
    pub plan: IdPlan,
    pub papel: Papel,
    pub bloqueo: Option<MotivoBloqueo>,
    /// Clase de la última acción propuesta.
    pub accion: Option<ClaseAccion>,
}
impl Encuentro {
    pub fn direccion(&self, ficha: IdFicha) -> Option<&DireccionFicha> {
        self.direcciones.get(&ficha)
    }

    pub(super) fn consumir_transicion(&mut self) -> Result<(), ErrorEncuentro> {
        if self.transiciones_direccion >= self.limite_direccion {
            return Err(ErrorEncuentro::PresupuestoDireccionAgotado);
        }
        self.transiciones_direccion += 1;
        Ok(())
    }
    fn nueva_identidad_comportamiento(&mut self) -> Result<IdComportamiento, ErrorEncuentro> {
        let id = IdComportamiento(self.proximo_comportamiento);
        self.proximo_comportamiento = self.proximo_comportamiento.checked_add(1).ok_or(
            ErrorEncuentro::IdentidadesAgotadas {
                dominio: "comportamiento",
            },
        )?;
        Ok(id)
    }
    /// Instancia vigente del plan, de cualquier tipo.
    pub(super) fn instancia_vigente(&self, plan: IdPlan) -> Option<&ComportamientoActivo> {
        self.comportamientos
            .values()
            .filter(|b| {
                b.plan == plan
                    && matches!(
                        b.estado,
                        EstadoComportamiento::Activo
                            | EstadoComportamiento::Suspendido
                            | EstadoComportamiento::Bloqueado
                    )
            })
            .max_by_key(|b| b.id)
    }
    /// Conserva la instancia vigente del mismo tipo o crea una nueva.
    pub(super) fn instancia_para(
        &mut self,
        plan: IdPlan,
        tipo: TipoComportamiento,
        participantes: &[IdFicha],
    ) -> Result<IdComportamiento, ErrorEncuentro> {
        if let Some(b) = self.instancia_vigente(plan).filter(|b| b.tipo == tipo) {
            let id = b.id;
            let b = self
                .comportamientos
                .get_mut(&id)
                .ok_or("instancia ausente")?;
            b.participantes = participantes.to_vec();
            b.papeles.retain(|f, _| participantes.contains(f));
            return Ok(id);
        }
        let id = self.nueva_identidad_comportamiento()?;
        self.comportamientos.insert(
            id,
            ComportamientoActivo::nuevo(id, plan, tipo, participantes),
        );
        self.historial_direccion.push(SucesoDireccion {
            pulso: self.pulso,
            plan,
            participantes: participantes.to_vec(),
            cambio: CambioDireccion::Comportamiento {
                id,
                anterior: None,
                nuevo: EstadoComportamiento::Activo,
                motivo: None,
            },
        });
        Ok(id)
    }
    pub(super) fn coordinar_planes(&mut self) -> Result<(), ErrorEncuentro> {
        self.actualizar_alerta();
        self.revisar_planes(false)?;
        self.prever_vigilancia();
        self.direcciones.clear();
        self.rutas_decision.clear();
        let mut orden: Vec<_> = self
            .planes
            .iter()
            .enumerate()
            .filter(|(_, p)| {
                !matches!(
                    p.estado,
                    EstadoPlan::Suspendido | EstadoPlan::Cumplido | EstadoPlan::Cancelado
                )
            })
            // A igual prioridad, el grupo tiene la iniciativa y la banda
            // responde. No depende de cuándo se creó cada plan: un cambio de
            // plan no debe ceder la iniciativa.
            .map(|(i, p)| (std::cmp::Reverse(p.prioridad), !p.tipo.del_grupo(), p.id, i))
            .collect();
        orden.sort();
        let mut reservados = BTreeSet::new();
        for (.., i) in orden {
            self.consumir_transicion()?;
            let plan = self.planes[i].clone();
            let mut disponibles: Vec<_> = self
                .fichas
                .iter()
                .filter(|f| {
                    // Quien no pelea, igual vigila mientras no se entera: la
                    // gente de la calle sigue su rutina (contrato 15, 4.16).
                    let vigila = plan.tipo == TipoPlan::Vigilar
                        && self.vigias.contains_key(&f.id)
                        && !self.enterado(f.id);
                    (f.pelea() || vigila)
                        && plan.participantes.contains(&f.id)
                        && !self.direcciones.contains_key(&f.id)
                        // Quien no se enteró sigue su rutina, aunque su
                        // bando ya pelee (contrato 15, 4.16).
                        && (plan.tipo == TipoPlan::Vigilar
                            || f.aliado
                            || self.enterado(f.id)
                            || !self.vigias.contains_key(&f.id))
                })
                .map(|f| f.id)
                .collect();
            disponibles.sort();
            self.planes[i].estado = if disponibles.is_empty() {
                EstadoPlan::Bloqueado
            } else {
                EstadoPlan::Activo
            };
            self.planes[i].bloqueo =
                disponibles
                    .is_empty()
                    .then_some(if plan.participantes.is_empty() {
                        MotivoBloqueo::SinParticipantes
                    } else {
                        MotivoBloqueo::ParticipanteNoDisponible
                    });
            if disponibles.is_empty() {
                continue;
            }
            let mut rutas = BTreeMap::new();
            for &id in &disponibles {
                // Un guardia que vigila sigue su rutina: no necesita rutas.
                if plan.tipo == TipoPlan::Vigilar {
                    continue;
                }
                let indice = self
                    .fichas
                    .iter()
                    .position(|a| a.id == id)
                    .ok_or("ficha inexistente")?;
                rutas.insert(id, self.mapa_rutas(indice));
            }
            let Decision {
                tipo,
                papeles,
                inicio,
            } = self.decidir_plan(&plan, &disponibles, &rutas, &mut reservados)?;
            let comportamiento = self.instancia_para(plan.id, tipo, &disponibles)?;
            if let Some(inicio) = inicio {
                self.iniciar_combate(comportamiento, &plan, inicio);
            }
            for id in disponibles {
                self.consumir_transicion()?;
                let papel = papeles.get(&id).copied().unwrap_or(Papel::Espera);
                if let Some(r) = rutas.remove(&id) {
                    self.rutas_decision.insert(id, r);
                }
                if let Some(b) = self.comportamientos.get_mut(&comportamiento) {
                    b.papeles.insert(id, papel);
                }
                self.direcciones.insert(
                    id,
                    DireccionFicha {
                        id: comportamiento,
                        plan: plan.id,
                        papel,
                        bloqueo: None,
                        accion: None,
                    },
                );
            }
        }
        self.planificar_movimientos();
        Ok(())
    }
    /// Comportamiento que el plan usa este pulso, según su tipo.
    fn decidir_plan(
        &mut self,
        plan: &PlanLocal,
        disponibles: &[IdFicha],
        rutas: &Rutas,
        reservados: &mut BTreeSet<IdFicha>,
    ) -> Result<Decision, ErrorEncuentro> {
        Ok(match plan.tipo {
            TipoPlan::Infiltrarse => self.decidir_infiltrarse(plan, disponibles, rutas, reservados),
            TipoPlan::Emboscar => self.decidir_emboscar(plan, disponibles, rutas, reservados),
            TipoPlan::Asaltar => self.decidir_asaltar(plan, disponibles, rutas, reservados)?,
            TipoPlan::Salir => self.decidir_salir(plan, disponibles, rutas, reservados),
            TipoPlan::Retirada => self.decidir_retirada(plan, disponibles, rutas, reservados),
            TipoPlan::Vigilar => self.decidir_vigilar(disponibles),
            TipoPlan::Defender => self.decidir_defender(plan, disponibles, rutas, reservados)?,
            TipoPlan::Huir => self.decidir_huir(plan, disponibles),
        })
    }
    /// Paso a otro plan que decide la lógica del plan, si corresponde.
    pub(super) fn cambio_de_plan(&self, plan: &PlanLocal) -> Option<Cambio> {
        match plan.tipo {
            TipoPlan::Infiltrarse => self.cambio_infiltrarse(plan),
            TipoPlan::Emboscar => self.cambio_emboscar(plan),
            TipoPlan::Asaltar => self.cambio_asaltar(plan),
            TipoPlan::Salir => self.cambio_salir(plan),
            TipoPlan::Retirada => None,
            TipoPlan::Vigilar => self.cambio_vigilar(),
            TipoPlan::Defender => self.cambio_defender(),
            TipoPlan::Huir => None,
        }
    }
    /// Decisión que el plan le ofrece al jugador sin cambiar de plan.
    pub(super) fn oportunidad_de_plan(&self, plan: &PlanLocal) -> Option<(Situacion, Vec<Opcion>)> {
        match plan.tipo {
            TipoPlan::Asaltar => self.oportunidad_asaltar(),
            TipoPlan::Salir => self.oportunidad_salir(plan),
            _ => None,
        }
    }
    /// Comportamiento genérico del plan, con la asignación de portadores:
    /// explorar, actuar sobre el objetivo, combatir o evacuar.
    pub(super) fn decidir_generico(
        &self,
        plan: &PlanLocal,
        disponibles: &[IdFicha],
        rutas: &Rutas,
        reservados: &mut BTreeSet<IdFicha>,
    ) -> Decision {
        let tipo = self.tipo_generico(plan);
        let salida = plan.tipo.evacua();
        let mut papeles = BTreeMap::new();
        for &id in disponibles {
            let Some(f) = self.ficha(id) else { continue };
            let portador = if salida
                && f.aliado
                && !self.fichas.iter().any(|h| h.transportado_por == Some(id))
            {
                let rutas = &rutas[&id];
                self.fichas
                    .iter()
                    .filter(|h| {
                        h.aliado
                            && !h.cautivo
                            && !h.salio
                            && h.golpes == 2
                            && h.transportado_por.is_none()
                            && !reservados.contains(&h.id)
                            && !self.abandonados_confirmados.contains(&h.id)
                    })
                    .filter_map(|h| {
                        rutas
                            .iter()
                            .filter(|(p, _)| self.contacto(**p, h.posicion))
                            .map(|(_, (coste, _))| *coste)
                            .min()
                            .map(|coste| (coste, h.id))
                    })
                    .min()
                    .map(|(_, id)| id)
            } else {
                None
            };
            let papel = if let Some(h) = portador {
                reservados.insert(h);
                Papel::Portador(h)
            } else {
                self.papel_generico(plan, f)
            };
            papeles.insert(id, papel);
        }
        Decision {
            tipo,
            papeles,
            inicio: None,
        }
    }
    pub(super) fn actualizar_bloqueos_direccion(&mut self) {
        for plan in self
            .planes
            .iter_mut()
            .filter(|p| p.estado == EstadoPlan::Activo)
        {
            let ds: Vec<_> = self
                .direcciones
                .values()
                .filter(|d| d.plan == plan.id)
                .collect();
            if !ds.is_empty() && ds.iter().all(|d| d.bloqueo.is_some()) {
                plan.estado = EstadoPlan::Bloqueado;
                plan.bloqueo = ds[0].bloqueo;
            }
        }
    }
    pub(super) fn grupo_sin_direccion_practicable(&self) -> bool {
        let ds: Vec<_> = self
            .fichas
            .iter()
            .filter(|f| f.aliado && f.puede_actuar())
            .map(|f| self.direcciones.get(&f.id))
            .collect();
        !ds.is_empty() && ds.iter().all(|d| d.is_some_and(|d| d.bloqueo.is_some()))
    }
}
