//! Oportunidades: decisiones que un plan le ofrece al jugador. Mientras hay
//! una pendiente el encuentro no avanza; `elegir` la responde. Una opción
//! puede cambiar de plan o dejar una consigna dentro del plan.
use super::super::*;

impl Encuentro {
    /// Al final del pulso, después de `revisar_planes(true)`, la decisión
    /// que espera al jugador, si la hay: una evacuación incompleta, un cambio
    /// de plan ofrecido, una oportunidad dentro del plan del grupo o un grupo
    /// que no consigue avanzar.
    /// Ofrece la decisión que corresponda. Si el personaje del jugador (el
    /// líder del grupo) está incapacitado, no puede decidir: elige el plan,
    /// con la opción por defecto. Si esa elección falla, queda ofrecida.
    pub(crate) fn ofrecer_oportunidad(&mut self) {
        self.proponer_oportunidad();
        if let Some(o) = &self.direccion.oportunidad
            && !self.jugador_decide()
        {
            // Con el jugador caído y enemigos de cerca, se van (diseño de la
            // evacuación, 3).
            let opcion = if matches!(o.situacion, Situacion::EvacuacionIncompleta { .. })
                && self.de_cerca()
            {
                Opcion::Abandonar
            } else {
                o.por_defecto()
            };
            let _ = self.elegir(opcion);
        }
    }
    /// Si el personaje del jugador está en condiciones de decidir: no está
    /// incapacitado. Afuera, a salvo, sigue decidiendo por los de adentro.
    pub fn jugador_decide(&self) -> bool {
        self.lider(true)
            .and_then(|id| self.ficha(id))
            .is_none_or(|f| f.golpes < 2)
    }
    fn proponer_oportunidad(&mut self) {
        if self.desenlace.is_some() {
            self.direccion.oportunidad = None;
            return;
        }
        // En la carga en curso las decisiones esperan a que termine (4.11).
        if self
            .plan_activo(true)
            .is_some_and(|p| self.plan_en_la_carga(p))
        {
            return;
        }
        if !self.direccion.decision_evacuacion.is_empty() {
            let plan = self.plan_activo(true).map(|p| p.id).unwrap_or(IdPlan(0));
            // Auxiliar solo si queda adentro alguien que pueda llegar hasta
            // un caído: los que salieron no vuelven a entrar.
            let opciones = self
                .auxilio_posible()
                .then_some(Opcion::Auxiliar)
                .into_iter()
                .chain([Opcion::Abandonar])
                .collect();
            self.direccion.oportunidad = Some(Oportunidad {
                plan,
                situacion: Situacion::EvacuacionIncompleta {
                    caidos: self.direccion.decision_evacuacion.clone(),
                },
                opciones,
            });
            return;
        }
        if self.direccion.oportunidad.is_some() {
            return;
        }
        if let Some(situacion) = self.intento_agotado() {
            let plan = self.plan_activo(true).map(|p| p.id).unwrap_or(IdPlan(0));
            let mut opciones = vec![Opcion::SeguirIntentando, Opcion::OtroCamino];
            if !self.retirandose() {
                opciones.push(Opcion::Retirarse);
            }
            self.direccion.oportunidad = Some(Oportunidad {
                plan,
                situacion,
                opciones,
            });
            return;
        }
        if let Some(plan) = self.plan_activo(true).cloned()
            && let Some((situacion, opciones)) = self.oportunidad_de_plan(&plan)
            && (situacion.repetible() || !plan.respondidas.contains(&situacion))
        {
            self.direccion.oportunidad = Some(Oportunidad {
                plan: plan.id,
                situacion,
                opciones,
            });
            return;
        }
        if self.bloqueado {
            let plan = self.plan_activo(true).map(|p| p.id).unwrap_or(IdPlan(0));
            let mut opciones = vec![Opcion::Reintentar];
            if !self.retirandose() {
                opciones.push(Opcion::Retirarse);
            }
            self.direccion.oportunidad = Some(Oportunidad {
                plan,
                situacion: Situacion::SinAvance,
                opciones,
            });
        }
    }
    /// La puerta con llave a la que, en este pulso, uno del grupo le agotó
    /// todos sus intentos, si hay otro camino a donde iba sin pasar por
    /// puertas con llave: su ruta ya no cuenta con ellas. Sin otro camino no
    /// se pregunta: siguen intentando los demás (puertas de calle, §9).
    /// Lo mismo al trepar o saltar: quien cayó (o quedó agarrado) en este
    /// pulso con su último intento, si llega por otro camino sin trepadas
    /// ni saltos (§10).
    fn intento_agotado(&self) -> Option<Situacion> {
        self.puerta_que_resistio()
            .map(|(puerta, ficha)| Situacion::PuertaResiste { puerta, ficha })
            .or_else(|| self.trepada_agotada())
    }

    fn trepada_agotada(&self) -> Option<Situacion> {
        self.sucesos.iter().find_map(|s| {
            let ficha = match s {
                Suceso::Caida { ficha, .. } | Suceso::Agarrado { ficha, .. } => *ficha,
                _ => return None,
            };
            let i = self.indice_de(ficha)?;
            let f = &self.fichas[i];
            let salto = f.fallos_saltando >= MAX_FALLOS;
            if !f.aliado || !(salto || f.fallos_trepando >= MAX_FALLOS) {
                return None;
            }
            let destino = *self.direccion.destinos.get(&ficha)?;
            self.mapa_rutas(i)
                .contains_key(&destino)
                .then_some(Situacion::NoLograTrepar { ficha, salto })
        })
    }

    fn puerta_que_resistio(&self) -> Option<(IdElementoLocal, IdFicha)> {
        self.sucesos.iter().find_map(|s| {
            let (ficha, puerta) = match s {
                Suceso::CerraduraResiste { ficha, elemento }
                | Suceso::GolpeAPuerta {
                    ficha,
                    elemento,
                    derribada: false,
                } => (*ficha, *elemento),
                _ => return None,
            };
            let i = self.indice_de(ficha)?;
            let f = &self.fichas[i];
            if !f.aliado
                || f.abre_con_llave()
                || self.direccion.puertas_descartadas.contains(&puerta)
            {
                return None;
            }
            let destino = *self.direccion.destinos.get(&ficha)?;
            self.mapa_rutas(i)
                .contains_key(&destino)
                .then_some((puerta, ficha))
        })
    }
    /// Respuesta del jugador a la oportunidad pendiente. No ejecuta un pulso:
    /// cambia de plan o deja una consigna, y la elección se registra como
    /// suceso al empezar el pulso siguiente.
    pub fn elegir(&mut self, opcion: Opcion) -> Result<(), ErrorEncuentro> {
        let incompatible = ErrorEncuentro::EstadoIncompatible {
            operacion: "elegir sin una oportunidad que lo ofrezca",
        };
        let Some(o) = self.direccion.oportunidad.clone() else {
            return Err(incompatible);
        };
        if !o.opciones.contains(&opcion) {
            return Err(incompatible);
        }
        let mut candidato = self.clone();
        candidato.direccion.oportunidad = None;
        let antes = candidato.sucesos.len();
        candidato.aplicar_eleccion(&o, opcion)?;
        let nuevos: Vec<Suceso> = candidato.sucesos.drain(antes..).collect();
        candidato.sucesos_pendientes.push(Suceso::Eleccion {
            situacion: o.situacion,
            opcion,
        });
        candidato.sucesos_pendientes.extend(nuevos);
        *self = candidato;
        Ok(())
    }
    fn aplicar_eleccion(&mut self, o: &Oportunidad, opcion: Opcion) -> Result<(), ErrorEncuentro> {
        if !o.situacion.repetible()
            && let Some(p) = self.direccion.planes.iter_mut().find(|p| p.id == o.plan)
        {
            p.respondidas.insert(o.situacion.clone());
        }
        let eleccion = OrigenPlan::Eleccion {
            desde: o.plan,
            opcion,
        };
        match (&o.situacion, opcion) {
            // Como toda decisión, reabre los planes: si no, quien va a
            // auxiliar sigue trabado y la pregunta vuelve.
            (Situacion::EvacuacionIncompleta { .. }, _) => {
                self.responder_evacuacion(opcion == Opcion::Abandonar)?;
            }
            (Situacion::PuertaResiste { ficha, .. }, Opcion::SeguirIntentando) => {
                if let Some(i) = self.indice_de(*ficha) {
                    self.fichas[i].fallos_forzando = 0;
                    self.fichas[i].fallos_derribando = 0;
                    self.contexto.revision_geometria += 1;
                }
            }
            (Situacion::NoLograTrepar { ficha, .. }, Opcion::SeguirIntentando) => {
                if let Some(i) = self.indice_de(*ficha) {
                    self.fichas[i].fallos_trepando = 0;
                    self.fichas[i].fallos_saltando = 0;
                    self.contexto.revision_geometria += 1;
                }
            }
            // Sin intentos ya va por otro camino: no hay nada que cambiar.
            (Situacion::NoLograTrepar { .. }, Opcion::OtroCamino) => {}
            (Situacion::PuertaResiste { puerta, .. }, Opcion::OtroCamino) => {
                self.direccion.puertas_descartadas.insert(*puerta);
                self.contexto.revision_geometria += 1;
            }
            (_, Opcion::Retirarse) => self.reconsiderar(true),
            // Hacerse fuertes es prepararse para pelear: el grupo queda en
            // alerta aunque todavía no tenga a nadie cerca.
            (Situacion::Descubiertos, Opcion::Defenderse) => {
                self.cambiar_plan(o.plan, TipoPlan::Resistir, eleccion)?;
                self.direccion.alerta.insert(true);
            }
            // Ir por el objetivo (descubiertos, o a la carrera sin paso
            // oculto): lo que vinieron a llevarse, a liberar o a matar.
            (Situacion::Descubiertos | Situacion::SinPasoOculto, Opcion::PorElObjetivo) => {
                self.cambiar_plan(o.plan, TipoPlan::PorElObjetivo, eleccion)?;
            }
            // Formar línea y cargar desde el mirador: primero se arriman sin
            // ser vistos; la carga sale de cerca (ver `Emboscar`).
            (Situacion::EnPosicion, Opcion::Cargar) => {
                self.agregar_consignas(o.plan, &[Consigna::Arrimarse]);
            }
            // Sin paso oculto, formar línea y cargar es arrimarse igual que
            // desde el mirador: ya no se escabullen.
            (Situacion::SinPasoOculto, Opcion::Cargar) => {
                if let Some(p) = self.direccion.planes.iter_mut().find(|p| p.id == o.plan) {
                    p.consignas.retain(|c| *c != Consigna::Escabullirse);
                }
                self.agregar_consignas(o.plan, &[Consigna::Arrimarse]);
            }
            // Liberado el cautivo: hacerse fuertes con él en el mejor lugar
            // que tengan y salir cuando nadie les cierre el camino.
            (Situacion::Liberado, Opcion::Defenderse) => {
                let id = self.cambiar_plan(o.plan, TipoPlan::Resistir, eleccion)?;
                self.agregar_consignas(id, &[Consigna::AbrirsePaso]);
            }
            // Escabullirse no cambia de plan: siguen emboscando.
            (Situacion::EnPosicion, Opcion::Escabullirse) => {
                self.agregar_consignas(o.plan, &[Consigna::Escabullirse]);
            }
            (Situacion::Descubiertos | Situacion::EnPosicion, _) => {
                self.cambiar_plan(o.plan, TipoPlan::Asaltar, eleccion)?;
            }
            (Situacion::Rodeados, Opcion::AbrirsePaso) => {
                let id = self.cambiar_plan(o.plan, TipoPlan::Asaltar, eleccion)?;
                self.agregar_consignas(id, &[Consigna::AbrirsePaso, Consigna::Cargar]);
            }
            // Mandar cargar es salir a pelear, con el plan que tengan: pasan
            // a asaltar y el grupo queda en alerta aunque el rival no lo esté.
            (Situacion::Inactividad, Opcion::Cargar) => {
                let id = self.pasar_a_asaltar(o.plan, eleccion)?;
                self.agregar_consignas(id, &[Consigna::Cargar]);
                self.direccion.alerta.insert(true);
            }
            // Si nadie da el primer paso, ya no resisten a nadie: esperan
            // con el criterio de Asaltar.
            (Situacion::Inactividad, Opcion::Esperar) => {
                let id = if self.resistiendo() {
                    self.pasar_a_asaltar(o.plan, eleccion)?
                } else {
                    o.plan
                };
                if let Some(p) = self.direccion.planes.iter_mut().find(|p| p.id == id) {
                    p.avance.esperas = p.avance.esperas.saturating_add(1);
                }
            }
            // Saliendo sin paso oculto: a la carrera, o esperar otra vuelta
            // (la pregunta vuelve si tampoco llega la oportunidad).
            (Situacion::SinPasoOculto, Opcion::SeguirSaliendo) => {
                self.agregar_consignas(o.plan, &[Consigna::ALaCarrera]);
            }
            (Situacion::SinPasoOculto, Opcion::Esperar) => {
                if let Some(p) = self.direccion.planes.iter_mut().find(|p| p.id == o.plan) {
                    p.avance = Avance::default();
                    p.respondidas.remove(&Situacion::SinPasoOculto);
                }
            }
            _ => {}
        }
        self.reabrir();
        Ok(())
    }
    /// El plan pasa a Asaltar, si no lo era ya.
    fn pasar_a_asaltar(
        &mut self,
        plan: IdPlan,
        origen: OrigenPlan,
    ) -> Result<IdPlan, ErrorEncuentro> {
        if self
            .plan_activo(true)
            .is_some_and(|p| p.tipo == TipoPlan::Asaltar)
        {
            return Ok(plan);
        }
        self.cambiar_plan(plan, TipoPlan::Asaltar, origen)
    }
    /// Una consigna nueva cambia la meta del plan: el avance se vuelve a
    /// medir desde cero.
    fn agregar_consignas(&mut self, plan: IdPlan, consignas: &[Consigna]) {
        if let Some(p) = self.direccion.planes.iter_mut().find(|p| p.id == plan) {
            p.avance = Avance::default();
            // Otra intención, otro lugar.
            p.puesto = None;
            for c in consignas {
                if !p.tiene(*c) {
                    p.consignas.push(*c);
                }
            }
        }
    }
}
