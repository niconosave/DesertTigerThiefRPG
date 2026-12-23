//! Cambios de plan: la lógica de cada plan decide cuándo pasar a otro; este
//! módulo los aplica. El plan anterior queda suspendido (y sus consignas
//! mueren con él); si ya hubo un plan del tipo nuevo, se lo reanuda. Entre
//! dos planes abiertos la pelea es la misma: sigue con sus consignas, lo
//! medido y la maniobra en curso.
use super::super::*;

impl Encuentro {
    /// Plan activo de un bando: el de mayor prioridad.
    pub fn plan_activo(&self, aliado: bool) -> Option<&PlanLocal> {
        self.direccion
            .planes
            .iter()
            .filter(|p| {
                p.tipo.del_grupo() == aliado
                    && matches!(p.estado, EstadoPlan::Activo | EstadoPlan::Bloqueado)
            })
            .min_by_key(|p| (std::cmp::Reverse(p.prioridad), p.id))
    }
    /// Si el grupo se retira.
    pub fn retirandose(&self) -> bool {
        self.plan_activo(true)
            .is_some_and(|p| p.tipo == TipoPlan::Retirada)
    }
    /// Si el grupo se hace fuerte en su lugar.
    pub(crate) fn resistiendo(&self) -> bool {
        self.plan_activo(true)
            .is_some_and(|p| p.tipo == TipoPlan::Resistir)
    }
    /// Si el plan activo del grupo tiene la consigna.
    pub(crate) fn consigna(&self, consigna: Consigna) -> bool {
        self.plan_activo(true).is_some_and(|p| p.tiene(consigna))
    }
    /// La consigna se cumplió: deja de regir.
    pub(crate) fn cumplir_consigna(&mut self, consigna: Consigna) {
        let Some(id) = self.plan_activo(true).map(|p| p.id) else {
            return;
        };
        if let Some(p) = self.direccion.planes.iter_mut().find(|p| p.id == id) {
            p.consignas.retain(|c| *c != consigna);
        }
    }
    /// Revisa los criterios de cambio de cada plan activo y aplica los que
    /// correspondan, uno por plan. Con `ofrecer`, el primer cambio que el
    /// jugador puede decidir y todavía no respondió queda como oportunidad
    /// en vez de aplicarse.
    pub(crate) fn revisar_planes(&mut self, ofrecer: bool) -> Result<(), ErrorEncuentro> {
        let _perfil = crate::perfil::medir("revisar_planes");
        if self.desenlace.is_some() {
            return Ok(());
        }
        let activos: Vec<IdPlan> = self
            .direccion
            .planes
            .iter()
            .filter(|p| matches!(p.estado, EstadoPlan::Activo | EstadoPlan::Bloqueado))
            .map(|p| p.id)
            .collect();
        for id in activos {
            let Some(plan) = self.direccion.planes.iter().find(|p| p.id == id).cloned() else {
                continue;
            };
            // En la carga en curso, el plan no cambia hasta que termine (4.11).
            if self.plan_en_la_carga(&plan) {
                continue;
            }
            let Some(cambio) = self.cambio_de_plan(&plan) else {
                continue;
            };
            if ofrecer
                && let Some((situacion, opciones)) = cambio.ofrecido
                && !plan.respondidas.contains(&situacion)
            {
                // Espera la respuesta del jugador; si ya hay otra decisión
                // pendiente, se ofrece al terminar esa.
                if self.direccion.oportunidad.is_none() {
                    self.direccion.oportunidad = Some(Oportunidad {
                        plan: id,
                        situacion,
                        opciones,
                    });
                }
                continue;
            }
            let nuevo = self.cambiar_plan(
                id,
                cambio.hacia,
                OrigenPlan::Cambio {
                    desde: id,
                    motivo: cambio.motivo,
                },
            )?;
            if let Some(p) = self.direccion.planes.iter_mut().find(|p| p.id == nuevo) {
                p.consignas.extend(cambio.consignas);
            }
        }
        Ok(())
    }
    /// Suspende el plan `desde` y activa uno del tipo `hacia` para el mismo
    /// bando: reanuda el que ya existía o crea uno nuevo.
    pub(crate) fn cambiar_plan(
        &mut self,
        desde: IdPlan,
        hacia: TipoPlan,
        origen: OrigenPlan,
    ) -> Result<IdPlan, ErrorEncuentro> {
        let anterior = self
            .direccion
            .planes
            .iter()
            .find(|p| p.id == desde)
            .cloned()
            .ok_or("plan inexistente")?;
        let aliado = anterior.tipo.del_grupo();
        if let Some(p) = self.direccion.planes.iter_mut().find(|p| p.id == desde) {
            p.estado = EstadoPlan::Suspendido;
            p.bloqueo = None;
            p.consignas.clear();
        }
        let participantes: Vec<IdFicha> = self
            .fichas
            .iter()
            .filter(|f| f.aliado == aliado && !f.cautivo)
            .map(|f| f.id)
            .collect();
        // Un plan reanudado conserva su propósito; uno nuevo hereda el de la
        // misión, salvo la retirada.
        let proposito = if hacia == TipoPlan::Retirada {
            PropositoPlan::Retirarse
        } else {
            anterior.proposito
        };
        let existente =
            self.direccion.planes.iter().position(|p| {
                p.tipo == hacia && p.id != desde && p.estado == EstadoPlan::Suspendido
            });
        let id = match existente {
            Some(i) => {
                let p = &mut self.direccion.planes[i];
                p.estado = EstadoPlan::Activo;
                p.participantes = participantes;
                p.origen = origen.clone();
                p.avance = Avance::default();
                p.arrime = anterior.arrime.clone();
                p.id
            }
            None => {
                let id = IdPlan(
                    self.direccion
                        .planes
                        .iter()
                        .map(|p| p.id.0)
                        .max()
                        .unwrap_or(0)
                        .checked_add(1)
                        .ok_or("identidades de plan agotadas")?,
                );
                let mut nuevo = PlanLocal::inicial(id, hacia, proposito, participantes);
                nuevo.origen = origen.clone();
                nuevo.arrime = anterior.arrime.clone();
                if hacia == TipoPlan::Retirada {
                    nuevo.prioridad = 20;
                }
                self.direccion.planes.push(nuevo);
                id
            }
        };
        if anterior.tipo.abierto() && hacia.abierto() {
            self.seguir_la_pelea(&anterior, id);
        }
        self.sucesos.push(Suceso::CambioPlan {
            aliado,
            desde: anterior.tipo,
            hacia,
            origen,
        });
        Ok(id)
    }
    /// El plan abierto `nuevo` sigue la pelea del `anterior`: conserva sus
    /// consignas, lo medido y sus comportamientos en curso.
    fn seguir_la_pelea(&mut self, anterior: &PlanLocal, nuevo: IdPlan) {
        if let Some(p) = self.direccion.planes.iter_mut().find(|p| p.id == nuevo) {
            p.consignas = anterior.consignas.clone();
            p.avance = anterior.avance.clone();
        }
        for b in self.direccion.comportamientos.values_mut() {
            if b.plan == anterior.id && !b.terminado() {
                b.plan = nuevo;
            }
        }
    }
    /// El grupo se retira (`true`) o, si se retiraba, retoma el plan que
    /// dejó (`false`).
    pub fn reconsiderar(&mut self, retirada: bool) {
        match self.plan_activo(true).map(|p| (p.id, p.tipo)) {
            Some(actual) => self.cambiar_plan_por_reconsiderar(actual, retirada),
            // Sin plan vigente, el grupo igual puede irse.
            None if retirada => self.crear_retirada(),
            None => {}
        }
        self.reabrir();
    }
    fn crear_retirada(&mut self) {
        let Some(id) = self
            .direccion
            .planes
            .iter()
            .map(|p| p.id.0)
            .max()
            .map_or(Some(1), |m| m.checked_add(1))
        else {
            return;
        };
        let participantes = self
            .fichas
            .iter()
            .filter(|f| f.aliado && !f.cautivo)
            .map(|f| f.id)
            .collect();
        let mut plan = PlanLocal::inicial(
            IdPlan(id),
            TipoPlan::Retirada,
            PropositoPlan::Retirarse,
            participantes,
        );
        plan.prioridad = 20;
        self.direccion.planes.push(plan);
    }
    fn cambiar_plan_por_reconsiderar(&mut self, actual: (IdPlan, TipoPlan), retirada: bool) {
        let origen = OrigenPlan::Eleccion {
            desde: actual.0,
            opcion: if retirada {
                Opcion::Retirarse
            } else {
                Opcion::Reintentar
            },
        };
        if retirada && actual.1 != TipoPlan::Retirada {
            let _ = self.cambiar_plan(actual.0, TipoPlan::Retirada, origen);
        } else if !retirada && actual.1 == TipoPlan::Retirada {
            // Retoma el último plan que el grupo dejó por la retirada. Las
            // órdenes no sobreviven a la retirada: si resistían o iban por el
            // objetivo, vuelven a asaltar.
            let retomado = self
                .direccion
                .planes
                .iter()
                .filter(|p| {
                    p.tipo.del_grupo()
                        && p.tipo != TipoPlan::Retirada
                        && p.estado == EstadoPlan::Suspendido
                })
                .map(|p| (p.id, p.tipo))
                .max();
            if let Some((_, tipo)) = retomado {
                let tipo = if tipo.abierto() {
                    TipoPlan::Asaltar
                } else {
                    tipo
                };
                let _ = self.cambiar_plan(actual.0, tipo, origen);
            }
            if let Some(p) = self.direccion.planes.iter_mut().find(|p| p.id == actual.0) {
                p.estado = EstadoPlan::Cancelado;
            }
        }
    }
    /// Después de una decisión del jugador, el encuentro sigue: los planes
    /// trabados vuelven a intentarlo y la medición de la inactividad empieza de nuevo.
    pub(crate) fn reabrir(&mut self) {
        self.direccion.oportunidad = None;
        for p in &mut self.direccion.planes {
            if p.estado == EstadoPlan::Bloqueado {
                p.estado = EstadoPlan::Activo;
                p.bloqueo = None;
            }
        }
        self.bloqueado = false;
        self.sin_progreso = 0;
        // Cada decisión del jugador abre una medición nueva.
        // (los planes abiertos miden su quietud desde cero; ver
        // `medir_quietud`).
        for p in self
            .direccion
            .planes
            .iter_mut()
            .filter(|p| p.tipo.abierto())
        {
            p.avance.mejor = None;
            p.avance.quietos = 0;
        }
        self.registrar_direccion(false);
    }
}
