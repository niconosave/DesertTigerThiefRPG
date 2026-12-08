//! Dirección: cada plan elige su comportamiento y asigna un papel a cada
//! participante disponible.
use super::*;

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
        if self.perfil == PerfilCombate::Tactico {
            self.actualizar_alerta();
        }
        self.revisar_abrirse_paso();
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
            .map(|(i, p)| (std::cmp::Reverse(p.prioridad), p.id, i))
            .collect();
        orden.sort();
        let mut reservados = BTreeSet::new();
        for (_, _, i) in orden {
            self.consumir_transicion()?;
            let plan = self.planes[i].clone();
            let mut disponibles: Vec<_> = self
                .fichas
                .iter()
                .filter(|f| {
                    f.puede_actuar()
                        && plan.participantes.contains(&f.id)
                        && !self.direcciones.contains_key(&f.id)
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
                if self.infiltrandose() && self.vigia(id).is_some() {
                    continue;
                }
                let indice = self
                    .fichas
                    .iter()
                    .position(|a| a.id == id)
                    .ok_or("ficha inexistente")?;
                rutas.insert(id, self.mapa_rutas(indice));
            }
            let decision = self.decidir_combate(&plan, &disponibles, &rutas)?;
            let (tipo, papeles, inicio) = match decision {
                Some(d) => (d.tipo, d.papeles, d.inicio),
                None => {
                    let (tipo, papeles) =
                        self.decidir_generico(&plan, &disponibles, &rutas, &mut reservados);
                    (tipo, papeles, None)
                }
            };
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
        if self.perfil == PerfilCombate::Tactico {
            self.planificar_movimientos();
        }
        Ok(())
    }
    /// Comportamiento genérico del plan, con la asignación de portadores.
    fn decidir_generico(
        &self,
        plan: &PlanLocal,
        disponibles: &[IdFicha],
        rutas: &BTreeMap<IdFicha, BTreeMap<Posicion, (u32, Posicion)>>,
        reservados: &mut BTreeSet<IdFicha>,
    ) -> (TipoComportamiento, BTreeMap<IdFicha, Papel>) {
        let tipo = self.tipo_generico(plan);
        let salida = self.plan_en_salida(plan);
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
        (tipo, papeles)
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
