//! Memoria de dirección. Solo registra decisiones y resultados de pulsos confirmados.
use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FasePlan {
    Preparacion,
    Aproximacion,
    Oposicion,
    Objetivo,
    Salida,
    Terminado,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EstadoComportamiento {
    Activo,
    Suspendido,
    Bloqueado,
    Cumplido,
    Interrumpido,
    Cancelado,
}
/// Fase dramática de un comportamiento. Los genéricos tienen una sola.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FaseComportamiento {
    Unica,
    Tension,
    Choque,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ComportamientoActivo {
    pub id: IdComportamiento,
    pub plan: IdPlan,
    pub tipo: TipoComportamiento,
    pub participantes: Vec<IdFicha>,
    pub papeles: BTreeMap<IdFicha, Papel>,
    pub motivo: Option<MotivoComportamiento>,
    pub fase: FaseComportamiento,
    /// `None` en los genéricos.
    pub combustible: Option<u8>,
    pub desenlace: Option<DesenlaceComportamiento>,
    pub destinos: BTreeMap<IdFicha, Posicion>,
    pub referencias: BTreeMap<IdFicha, Vec<IdFicha>>,
    pub estado: EstadoComportamiento,
    pub bloqueo: Option<MotivoBloqueo>,
    pub pulsos: u64,
    pub ultimo_pulso: Option<u64>,
    pub pulsos_sin_progreso: u8,
    pub resultados: Vec<Suceso>,
    /// Comportamiento rival al que ya se respondió.
    pub respondida: Option<IdComportamiento>,
    /// Pulso en que se inició.
    pub inicio: u64,
    /// Frente de una formación (Juntos).
    pub frente: Option<Frente>,
}
/// Frente de una formación: el centro de la primera fila y el rumbo, en
/// ocho direcciones, hacia el que mira.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Frente {
    pub ancla: Posicion,
    pub rumbo: (i32, i32),
}

impl ComportamientoActivo {
    pub(in crate::encuentros) fn nuevo(
        id: IdComportamiento,
        plan: IdPlan,
        tipo: TipoComportamiento,
        participantes: &[IdFicha],
    ) -> Self {
        Self {
            id,
            plan,
            tipo,
            participantes: participantes.to_vec(),
            papeles: BTreeMap::new(),
            motivo: None,
            fase: FaseComportamiento::Unica,
            combustible: None,
            desenlace: None,
            destinos: BTreeMap::new(),
            referencias: BTreeMap::new(),
            estado: EstadoComportamiento::Activo,
            bloqueo: None,
            pulsos: 0,
            ultimo_pulso: None,
            pulsos_sin_progreso: 0,
            resultados: vec![],
            respondida: None,
            inicio: 0,
            frente: None,
        }
    }
    pub fn terminado(&self) -> bool {
        matches!(
            self.estado,
            EstadoComportamiento::Cumplido
                | EstadoComportamiento::Interrumpido
                | EstadoComportamiento::Cancelado
        )
    }
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MemoriaPlan {
    pub proposito_inicial: PropositoPlan,
    pub fase: FasePlan,
    pub estado: EstadoPlan,
    pub resultados: Vec<Suceso>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CambioDireccion {
    Plan {
        anterior: Option<EstadoPlan>,
        nuevo: EstadoPlan,
        motivo: Option<MotivoBloqueo>,
    },
    Fase {
        anterior: FasePlan,
        nueva: FasePlan,
    },
    Comportamiento {
        id: IdComportamiento,
        anterior: Option<EstadoComportamiento>,
        nuevo: EstadoComportamiento,
        motivo: Option<MotivoBloqueo>,
    },
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SucesoDireccion {
    pub pulso: u64,
    pub plan: IdPlan,
    pub participantes: Vec<IdFicha>,
    pub cambio: CambioDireccion,
}
impl Encuentro {
    pub fn comportamiento(&self, id: IdComportamiento) -> Option<&ComportamientoActivo> {
        self.direccion
            .comportamientos
            .get(&id)
            .or_else(|| self.direccion.terminadas.recientes().find(|b| b.id == id))
    }
    pub fn memoria_plan(&self, id: IdPlan) -> Option<&MemoriaPlan> {
        self.direccion.memoria_planes.get(&id)
    }
    pub fn sucesos_direccion(&self) -> Vec<SucesoDireccion> {
        self.direccion
            .historial_direccion
            .en_orden()
            .into_iter()
            .cloned()
            .collect()
    }
    /// Las maniobras terminadas salen del estado que se copia (regla 6).
    fn archivar_terminadas(&mut self) {
        let ids: Vec<IdComportamiento> = self
            .direccion
            .comportamientos
            .values()
            .filter(|b| b.terminado())
            .map(|b| b.id)
            .collect();
        for id in ids {
            if let Some(b) = self.direccion.comportamientos.remove(&id) {
                self.direccion.terminadas.agregar(b);
            }
        }
    }

    pub(in crate::encuentros) fn cambiar_comportamiento(
        &mut self,
        id: IdComportamiento,
        nuevo: EstadoComportamiento,
        motivo: Option<MotivoBloqueo>,
    ) {
        let Some(b) = self.direccion.comportamientos.get_mut(&id) else {
            return;
        };
        if b.estado == nuevo && b.bloqueo == motivo {
            return;
        }
        let anterior = b.estado;
        b.estado = nuevo;
        b.bloqueo = motivo;
        self.direccion.historial_direccion.agregar(SucesoDireccion {
            pulso: self.pulso,
            plan: b.plan,
            participantes: b.participantes.clone(),
            cambio: CambioDireccion::Comportamiento {
                id,
                anterior: Some(anterior),
                nuevo,
                motivo,
            },
        });
    }
    pub(in crate::encuentros) fn registrar_direccion(&mut self, pulso_resuelto: bool) {
        for p in &self.direccion.planes {
            let fase = if matches!(p.estado, EstadoPlan::Cumplido | EstadoPlan::Cancelado) {
                FasePlan::Terminado
            } else if p.estado == EstadoPlan::Suspendido {
                self.direccion
                    .memoria_planes
                    .get(&p.id)
                    .map(|m| m.fase)
                    .unwrap_or(FasePlan::Preparacion)
            } else if p.proposito == PropositoPlan::Retirarse
                || (p
                    .participantes
                    .iter()
                    .any(|id| self.ficha(*id).is_some_and(|f| f.aliado))
                    && (self.objetivo_muerto()
                        || self.extraccion_fuera()
                        || self.botin.as_ref().is_some_and(|b| b.portador.is_some())
                        || (self.rescate
                            && self
                                .indice_objetivo()
                                .is_some_and(|i| !self.fichas[i].cautivo))))
            {
                FasePlan::Salida
            } else if !pulso_resuelto {
                self.direccion
                    .memoria_planes
                    .get(&p.id)
                    .map(|m| m.fase)
                    .unwrap_or(FasePlan::Preparacion)
            } else if self
                .direccion
                .direcciones
                .values()
                .any(|d| d.plan == p.id && d.accion == Some(ClaseAccion::ActuarSobreObjetivo))
            {
                FasePlan::Objetivo
            } else if !p.tipo.del_grupo()
                || self
                    .direccion
                    .direcciones
                    .values()
                    .any(|d| d.plan == p.id && d.accion == Some(ClaseAccion::Atacar))
            {
                FasePlan::Oposicion
            } else {
                FasePlan::Aproximacion
            };
            let existe = self.direccion.memoria_planes.contains_key(&p.id);
            let memoria = self
                .direccion
                .memoria_planes
                .entry(p.id)
                .or_insert_with(|| MemoriaPlan {
                    proposito_inicial: p.proposito,
                    fase: FasePlan::Preparacion,
                    estado: p.estado,
                    resultados: vec![],
                });
            if !existe || memoria.estado != p.estado {
                self.direccion.historial_direccion.agregar(SucesoDireccion {
                    pulso: self.pulso,
                    plan: p.id,
                    participantes: p.participantes.clone(),
                    cambio: CambioDireccion::Plan {
                        anterior: existe.then_some(memoria.estado),
                        nuevo: p.estado,
                        motivo: p.bloqueo,
                    },
                });
            }
            if memoria.fase != fase {
                self.direccion.historial_direccion.agregar(SucesoDireccion {
                    pulso: self.pulso,
                    plan: p.id,
                    participantes: p.participantes.clone(),
                    cambio: CambioDireccion::Fase {
                        anterior: memoria.fase,
                        nueva: fase,
                    },
                });
            }
            memoria.estado = p.estado;
            memoria.fase = fase;
        }
        let ids: Vec<_> = self.direccion.comportamientos.keys().copied().collect();
        for id in ids {
            let b = &self.direccion.comportamientos[&id];
            if matches!(
                b.estado,
                EstadoComportamiento::Cumplido
                    | EstadoComportamiento::Cancelado
                    | EstadoComportamiento::Interrumpido
            ) {
                continue;
            }
            let plan = self.direccion.planes.iter().find(|p| p.id == b.plan);
            let disponible = b
                .participantes
                .iter()
                .any(|id| self.ficha(*id).is_some_and(Ficha::puede_actuar));
            let efectivo = b.participantes.iter().any(|id| {
                self.direccion
                    .direcciones
                    .get(id)
                    .is_some_and(|d| d.id == b.id)
            });
            let logrado=b.participantes.iter().all(|id|self.ficha(*id).is_some_and(|f|f.salio))
                || b.destinos.iter().any(|(id, p)| b.participantes.contains(id) && self.ficha(*id).is_some_and(|f| f.posicion == *p))
                || b.resultados.iter().any(|s|matches!(s,Suceso::Liberado{..}|Suceso::ObjetoRecogido{..}|Suceso::Recogido{..}))
                || b.resultados.iter().any(|s|matches!(s,Suceso::Golpe{blanco,resultado:ResultadoGolpe::Acierto,..} if self.ficha(*blanco).is_some_and(|f|f.golpes>=2)));
            let mut nuevo = match plan.map(|p| p.estado) {
                Some(EstadoPlan::Cancelado) | None => EstadoComportamiento::Cancelado,
                Some(EstadoPlan::Cumplido) => {
                    if logrado {
                        EstadoComportamiento::Cumplido
                    } else {
                        EstadoComportamiento::Cancelado
                    }
                }
                Some(EstadoPlan::Suspendido) => EstadoComportamiento::Suspendido,
                _ if !disponible
                    && b.participantes
                        .iter()
                        .all(|id| self.ficha(*id).is_some_and(|f| f.salio)) =>
                {
                    EstadoComportamiento::Cumplido
                }
                _ if !disponible => EstadoComportamiento::Interrumpido,
                _ if !efectivo
                    && b.participantes.iter().any(|id| {
                        self.direccion
                            .direcciones
                            .get(id)
                            .is_some_and(|d| d.plan != b.plan)
                    }) =>
                {
                    EstadoComportamiento::Suspendido
                }
                _ if !efectivo && pulso_resuelto => {
                    if logrado {
                        EstadoComportamiento::Cumplido
                    } else {
                        EstadoComportamiento::Interrumpido
                    }
                }
                Some(EstadoPlan::Bloqueado) => EstadoComportamiento::Bloqueado,
                _ => b.estado,
            };
            if pulso_resuelto && efectivo && b.ultimo_pulso != Some(self.pulso) {
                let participantes = b.participantes.clone();
                let plan = b.plan;
                let resultados: Vec<_> = self
                    .sucesos
                    .iter()
                    .filter(|s| match s {
                        Suceso::Paso { ficha, .. }
                        | Suceso::Trepa { ficha, .. }
                        | Suceso::Salto { ficha, .. }
                        | Suceso::Nado { ficha, .. }
                        | Suceso::Ventana { ficha, .. }
                        | Suceso::CerraduraForzada { ficha, .. }
                        | Suceso::CerraduraResiste { ficha, .. }
                        | Suceso::GolpeAPuerta { ficha, .. }
                        | Suceso::InteraccionPuerta { ficha, .. } => participantes.contains(ficha),
                        Suceso::Golpe { atacante, .. } => participantes.contains(atacante),
                        Suceso::Desvio { tirador, .. } => participantes.contains(tirador),
                        Suceso::PuertaCambiada { por, .. }
                        | Suceso::ObjetoRecogido { por }
                        | Suceso::Liberado { por, .. }
                        | Suceso::Recogido { por, .. }
                        | Suceso::Soltado { por, .. }
                        | Suceso::Salvado { por, .. } => participantes.contains(por),
                        Suceso::Cede { ficha, por, .. } => {
                            participantes.contains(ficha) || participantes.contains(por)
                        }
                        Suceso::Herida { atacante, .. } => participantes.contains(atacante),
                        Suceso::Duda { ficha }
                        | Suceso::Huyo { ficha }
                        | Suceso::Orientarse { ficha } => participantes.contains(ficha),
                        Suceso::Oye { guardia, .. }
                        | Suceso::Distraccion { guardia, .. }
                        | Suceso::Alarma { guardia, .. }
                        | Suceso::Choque { guardia, .. }
                        | Suceso::Grito { guardia, .. } => participantes.contains(guardia),
                        Suceso::Pisada { ficha, .. } => participantes.contains(ficha),
                        Suceso::ComportamientoIniciado { .. }
                        | Suceso::FaseComportamiento { .. }
                        | Suceso::DesenlaceComportamiento { .. }
                        | Suceso::Acometida { .. }
                        | Suceso::ChoqueDeCarga { .. }
                        | Suceso::Quiebre { .. }
                        | Suceso::Alerta { .. }
                        | Suceso::CambioPlan { .. }
                        | Suceso::Eleccion { .. }
                        | Suceso::Caida { .. }
                        | Suceso::Agarrado { .. }
                        | Suceso::Derribado { .. } => false,
                    })
                    .cloned()
                    .collect();
                let Some(b) = self.direccion.comportamientos.get_mut(&id) else {
                    continue;
                };
                b.pulsos += 1;
                b.ultimo_pulso = Some(self.pulso);
                let progreso = resultados.iter().any(Suceso::es_progreso);
                b.pulsos_sin_progreso = if progreso {
                    0
                } else {
                    b.pulsos_sin_progreso.saturating_add(1)
                };
                if b.pulsos_sin_progreso >= 8 && nuevo == EstadoComportamiento::Activo {
                    nuevo = EstadoComportamiento::Bloqueado;
                }
                b.resultados.extend(resultados.iter().cloned());
                if let Some(m) = self.direccion.memoria_planes.get_mut(&plan) {
                    m.resultados.extend(resultados);
                }
            }
            let motivo = match nuevo {
                EstadoComportamiento::Interrumpido
                    if !self.direccion.comportamientos[&id]
                        .participantes
                        .iter()
                        .any(|id| self.ficha(*id).is_some_and(Ficha::puede_actuar)) =>
                {
                    Some(MotivoBloqueo::ParticipanteNoDisponible)
                }
                EstadoComportamiento::Bloqueado
                    if self.direccion.planes.iter().any(|p| {
                        p.id == self.direccion.comportamientos[&id].plan
                            && p.bloqueo == Some(MotivoBloqueo::PresupuestoAgotado)
                    }) =>
                {
                    Some(MotivoBloqueo::PresupuestoAgotado)
                }
                EstadoComportamiento::Bloqueado => self.direccion.comportamientos[&id]
                    .participantes
                    .iter()
                    .find_map(|id| self.direccion.direcciones.get(id).and_then(|d| d.bloqueo))
                    .or_else(|| {
                        self.direccion
                            .planes
                            .iter()
                            .find(|p| p.id == self.direccion.comportamientos[&id].plan)
                            .and_then(|p| p.bloqueo)
                    })
                    .or(Some(MotivoBloqueo::SinProgreso)),
                _ => None,
            };
            self.cambiar_comportamiento(id, nuevo, motivo);
        }
        self.archivar_terminadas();
    }
}
