//! Repertorio de comportamientos y propuesta de acciones por papel.
//!
//! El plan elige el comportamiento y asigna un papel a cada participante; este
//! módulo traduce el papel en la acción del pulso. Las reglas físicas siguen en
//! el resolutor.
use super::combate::Mapas;
use super::*;

/// Comportamientos que un plan puede elegir.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum TipoComportamiento {
    // Genéricos.
    Explorar,
    Combatir,
    ActuarSobreObjetivo,
    Evacuar,
    Esperar,
    /// Guardias en su puesto o su ronda, mientras nadie dio la alarma.
    Vigilar,
    /// Acercarse sin ser visto al objetivo, o a un mirador desde donde se lo
    /// ve, y esperar ahí.
    Acechar,
    // De combate.
    Juntos,
    Cargar,
    Perseguir,
    AlCaido,
    PorElJefe,
    /// Trabados cuerpo a cuerpo: cada uno pelea donde está y aprovecha lo
    /// que encuentra. Quien quedó libre va adonde más rinde.
    Pelear,
    /// Con el cautivo liberado y rivales cerca: rodearlo y sacarlo.
    Escoltar,
    // Forzado por el quiebre de los defensores.
    Huir,
}
impl TipoComportamiento {
    pub fn es_combate(self) -> bool {
        matches!(
            self,
            Self::Juntos
                | Self::Cargar
                | Self::Perseguir
                | Self::AlCaido
                | Self::PorElJefe
                | Self::Pelear
                | Self::Escoltar
        )
    }
    /// Comportamientos con los que un bando va a buscar el combate.
    pub fn es_ofensivo(self) -> bool {
        matches!(self, Self::Cargar | Self::Perseguir | Self::PorElJefe)
    }
}

/// Lo que hace cada participante dentro de su comportamiento.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Papel {
    Explorador,
    Combatiente,
    Recuperador,
    Portador(IdFicha),
    Evacuado,
    Espera,
    Linea(Posicion),
    /// Acometida de una carga o una persecución: hacia una casilla de ataque
    /// propia, contra el rival junto a ella.
    Carga {
        blanco: IdFicha,
        casilla: Posicion,
        impulso: bool,
    },
    Cubridor(Posicion),
    Asalto {
        jefe: IdFicha,
        casilla: Posicion,
    },
    Huida,
    /// Pelea trabada: golpea al rival a mano que más rinde; si no tiene
    /// ninguno, va a la casilla de ataque que más rinde.
    Pelea,
    /// Guardia que sigue su rutina de vigilancia.
    Vigia,
    /// Guardia que sabe del grupo y va hacia un compañero que no sabe,
    /// hasta que lo oiga gritar.
    Avisar(IdFicha),
    /// Emboscando: su lugar junto al mirador, al que llega sin ser visto y
    /// donde espera.
    Apostado(Posicion),
    /// Escabulléndose: hacia una casilla junto a `blanco` sin ser visto, para
    /// atacarlo al llegar.
    Acecho {
        blanco: IdFicha,
        casilla: Posicion,
    },
    /// Junto al rescatado (o a quien lo carga), camino de la salida. Si en el
    /// pulso anterior lo golpearon sin que devolviera, `devolver`.
    Escolta {
        devolver: bool,
    },
}

/// Clase de la última acción propuesta para una ficha.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ClaseAccion {
    Moverse,
    Atacar,
    ActuarSobreObjetivo,
    Recoger,
    Salir,
    Puerta,
    Esperar,
}
impl ClaseAccion {
    pub(super) fn de(intento: &Intento) -> Self {
        match intento {
            Intento::Mover(_) => Self::Moverse,
            Intento::Atacar(_) => Self::Atacar,
            Intento::Liberar | Intento::TomarObjeto => Self::ActuarSobreObjetivo,
            Intento::Recoger(_) | Intento::Soltar => Self::Recoger,
            Intento::Salir | Intento::Huir => Self::Salir,
            Intento::Abrir(_) | Intento::Cerrar(_) => Self::Puerta,
            Intento::Esperar => Self::Esperar,
        }
    }
}

impl Encuentro {
    /// La misión del grupo ya está resuelta o perdida y corresponde salir.
    pub(super) fn condicion_salida(&self) -> bool {
        self.objetivo_muerto()
            || self
                .botin
                .as_ref()
                .is_some_and(|b| b.portador.is_some() || b.fuera)
            || (self.rescate
                && self
                    .indice_objetivo()
                    .is_some_and(|j| !self.fichas[j].cautivo))
    }
    /// Si el grupo sabe dónde está lo que vino a buscar. Lo que no se mueve
    /// (el botín, un cautivo) se sabe desde que se descubrió su lugar; a
    /// quien se mueve, solo mientras se lo ve.
    pub(super) fn objetivo_conocido(&self) -> bool {
        self.botin
            .as_ref()
            .is_some_and(|b| self.terreno_descubierto(b.posicion))
            || self.indice_objetivo().is_some_and(|j| {
                let f = &self.fichas[j];
                if f.cautivo {
                    self.terreno_descubierto(f.posicion)
                } else {
                    self.ficha_observable(f)
                }
            })
    }
    /// Comportamiento genérico que corresponde al plan en este momento.
    pub(super) fn tipo_generico(&self, plan: &PlanLocal) -> TipoComportamiento {
        if plan.tipo.evacua() {
            TipoComportamiento::Evacuar
        } else if plan.tipo == TipoPlan::Vigilar {
            TipoComportamiento::Vigilar
        } else if !plan.tipo.del_grupo() || plan.tiene(Consigna::Resistir) {
            // Quien se hace fuerte espera en su lugar a que lo ataquen: no
            // explora ni va por el objetivo.
            TipoComportamiento::Combatir
        } else if !self.objetivo_conocido() {
            TipoComportamiento::Explorar
        } else if matches!(
            plan.proposito,
            PropositoPlan::Rescatar | PropositoPlan::Recuperar
        ) {
            TipoComportamiento::ActuarSobreObjetivo
        } else {
            TipoComportamiento::Combatir
        }
    }
    /// Papel genérico de una ficha en el plan, sin la asignación de portadores.
    pub(super) fn papel_generico(&self, plan: &PlanLocal, f: &Ficha) -> Papel {
        // Un presente hace sus tareas hasta que se entera; entonces huye.
        if f.presente {
            return if self.enterado(f.id) || self.vigia(f.id).is_none() {
                Papel::Huida
            } else {
                Papel::Vigia
            };
        }
        if plan.tipo.evacua() {
            Papel::Evacuado
        } else if plan.tipo == TipoPlan::Vigilar
            && self.vigia(f.id).is_some()
            && !self.enterado(f.id)
        {
            Papel::Vigia
        } else if !f.aliado || plan.tiene(Consigna::Resistir) {
            Papel::Combatiente
        } else if !self.objetivo_conocido() {
            Papel::Explorador
        } else if matches!(
            plan.proposito,
            PropositoPlan::Rescatar | PropositoPlan::Recuperar
        ) {
            Papel::Recuperador
        } else {
            Papel::Combatiente
        }
    }
    /// Plan activo de mayor prioridad que incluye a la ficha.
    pub(super) fn plan_vigente(&self, f: &Ficha) -> Option<&PlanLocal> {
        self.planes
            .iter()
            .filter(|p| p.estado == EstadoPlan::Activo && p.participantes.contains(&f.id))
            .min_by_key(|p| (std::cmp::Reverse(p.prioridad), p.id))
    }
    /// Papel asignado este pulso, o derivado del plan vigente si no hubo decisión.
    pub(super) fn papel_de(&self, i: usize) -> Option<(IdPlan, Papel)> {
        let f = &self.fichas[i];
        let plan = self.plan_vigente(f)?;
        Some(match self.direccion(f.id) {
            Some(d) if d.plan == plan.id => (d.plan, d.papel),
            _ => (plan.id, self.papel_generico(plan, f)),
        })
    }

    #[cfg(test)]
    pub(super) fn intento_de(&self, i: usize) -> Intento {
        self.elegir_con(i, &Mapas::nuevo(self))
    }
    pub(super) fn elegir_con(&self, i: usize, mapas: &Mapas) -> Intento {
        let f = &self.fichas[i];
        if !f.puede_actuar() {
            return Intento::Esperar;
        }
        let Some((plan, papel)) = self.papel_de(i) else {
            return Intento::Esperar;
        };
        if let Some((plan_puerta, puerta, estado)) = self.interacciones_puerta.get(&f.id)
            && self.direccion(f.id).is_some_and(|d| d.plan == *plan_puerta)
        {
            return match estado {
                EstadoPuerta::Abierta => Intento::Abrir(*puerta),
                EstadoPuerta::Cerrada => Intento::Cerrar(*puerta),
            };
        }
        if papel == Papel::Vigia {
            return self.intento_vigia(i).unwrap_or(Intento::Esperar);
        }
        let rutas = std::cell::OnceCell::new();
        let siguiente = |meta, adyacente| {
            rutas
                .get_or_init(|| {
                    self.rutas_decision
                        .get(&f.id)
                        .cloned()
                        .unwrap_or_else(|| self.mapa_rutas(i))
                })
                .iter()
                .filter(|&(p, _)| {
                    *p != f.posicion
                        && !self
                            .fichas
                            .iter()
                            .any(|otra| otra.puede_actuar() && otra.posicion == *p)
                        && if adyacente {
                            self.contacto(*p, meta)
                        } else {
                            *p == meta
                        }
                })
                .min_by_key(|&(p, (coste, _))| (*coste, *p))
                .map(|(_, &(_, primero))| primero)
        };
        // Cargar a alguien solo tiene sentido en un papel que lo lleva.
        if self.cargando(f.id) && !matches!(papel, Papel::Portador(_) | Papel::Evacuado) {
            return Intento::Soltar;
        }
        let tipo = self
            .direccion(f.id)
            .filter(|d| d.plan == plan)
            .and_then(|d| self.comportamiento(d.id))
            .map(|b| b.tipo);
        if tipo == Some(TipoComportamiento::Escoltar) {
            return match papel {
                Papel::Escolta { devolver } => self.escoltar(i, devolver, &siguiente, mapas),
                // El rescatado y quien lo carga van a la salida.
                _ => self.comportamiento_evacuar(i, &siguiente),
            };
        }
        if tipo.is_some_and(|t| t.es_combate() || t == TipoComportamiento::Huir) {
            return self.proponer_combate(i, papel, &siguiente, mapas);
        }
        // Perfil táctico: avanzar o esperar en guardia.
        if let Some(m) = self.movimientos.get(&f.id) {
            return self
                .atacar_en_contacto(i)
                .or_else(|| m.siguiente().map(Intento::Mover))
                .unwrap_or(Intento::Esperar);
        }
        let proposito = self
            .planes
            .iter()
            .find(|p| p.id == plan)
            .map(|p| p.proposito);
        match papel {
            Papel::Evacuado | Papel::Portador(_) if f.aliado => {
                self.comportamiento_evacuar(i, &siguiente)
            }
            Papel::Espera => Intento::Esperar,
            Papel::Avisar(c) => self
                .ficha(c)
                .and_then(|c| siguiente(c.posicion, true))
                .map(Intento::Mover)
                .unwrap_or(Intento::Esperar),
            Papel::Apostado(q) if f.posicion == q => Intento::Esperar,
            Papel::Apostado(q) => siguiente(q, false)
                .map(Intento::Mover)
                .unwrap_or(Intento::Esperar),
            Papel::Acecho { blanco, casilla } => {
                let a_mano = self.fichas.iter().position(|b| {
                    b.id == blanco && b.pelea() && self.contacto(f.posicion, b.posicion)
                });
                match a_mano {
                    Some(j) => Intento::Atacar(j),
                    None => siguiente(casilla, false)
                        .map(Intento::Mover)
                        .unwrap_or(Intento::Esperar),
                }
            }
            Papel::Recuperador => self.comportamiento_recuperar(i, &siguiente),
            Papel::Explorador => {
                if let Some(intento) = self.comportamiento_explorar(i, &siguiente) {
                    intento
                } else if matches!(
                    proposito,
                    Some(PropositoPlan::Rescatar | PropositoPlan::Recuperar)
                ) && f.aliado
                {
                    self.comportamiento_recuperar(i, &siguiente)
                } else {
                    self.comportamiento_combatir(i, &siguiente)
                }
            }
            Papel::Linea(_)
            | Papel::Carga { .. }
            | Papel::Cubridor(_)
            | Papel::Asalto { .. }
            | Papel::Huida => self.proponer_combate(i, papel, &siguiente, mapas),
            _ => self.comportamiento_combatir(i, &siguiente),
        }
    }
    /// Si la ficha lleva a alguien a cuestas.
    pub(super) fn cargando(&self, id: IdFicha) -> bool {
        self.fichas.iter().any(|c| c.transportado_por == Some(id))
    }
    /// Ataca al primer rival capaz en contacto, si existe. Quien carga a
    /// alguien no puede atacar, y quien todavía no pelea no busca pelea.
    pub(super) fn atacar_en_contacto(&self, i: usize) -> Option<Intento> {
        let f = &self.fichas[i];
        if self.cargando(f.id) || !f.pelea() || !self.peleando(f) {
            return None;
        }
        self.fichas.iter().enumerate().find_map(|(j, e)| {
            (e.aliado != f.aliado && e.pelea() && self.contacto(f.posicion, e.posicion))
                .then_some(Intento::Atacar(j))
        })
    }
    pub(super) fn comportamiento_evacuar(
        &self,
        i: usize,
        siguiente: &impl Fn(Posicion, bool) -> Option<Posicion>,
    ) -> Intento {
        let f = &self.fichas[i];

        if !self.fichas.iter().any(|p| p.transportado_por == Some(f.id))
            && let Some((j, herido)) = self
                .fichas
                .iter()
                .enumerate()
                .filter(|(_, p)| {
                    p.aliado
                        && !p.cautivo
                        && p.golpes == 2
                        && !p.salio
                        && p.transportado_por.is_none()
                        && self
                            .direccion(f.id)
                            .is_none_or(|d| matches!(d.papel, Papel::Portador(id) if id == p.id))
                })
                .min_by_key(|(_, p)| distancia(f.posicion, p.posicion))
        {
            if self.contacto(f.posicion, herido.posicion) {
                return Intento::Recoger(j);
            }
            if let Some(p) = siguiente(herido.posicion, true) {
                return Intento::Mover(p);
            }
        }
        if f.posicion == self.entrada {
            return Intento::Salir;
        }
        if let Some(p) = siguiente(self.entrada, false) {
            return Intento::Mover(p);
        }
        self.atacar_en_contacto(i).unwrap_or(Intento::Esperar)
    }
    fn comportamiento_explorar(
        &self,
        i: usize,
        siguiente: &impl Fn(Posicion, bool) -> Option<Posicion>,
    ) -> Option<Intento> {
        let f = &self.fichas[i];
        if self.objetivo_conocido() || !f.aliado {
            return None;
        }
        self.frontera_exploracion(i)
            .and_then(|p| siguiente(p, false))
            .map(Intento::Mover)
    }
    pub(super) fn frontera_exploracion(&self, i: usize) -> Option<Posicion> {
        let f = &self.fichas[i];
        let rutas_propias;
        let rutas = if let Some(r) = self.rutas_decision.get(&f.id) {
            r
        } else {
            rutas_propias = self.mapa_rutas(i);
            &rutas_propias
        };
        // Mantener el destino del comportamiento hasta alcanzarlo o perder su ruta.
        // Suspender el plan no obliga a elegir otra frontera al reanudarlo.
        if let Some(d) = self.direccion(f.id)
            && let Some(b) = self.comportamiento(d.id)
            && b.plan == d.plan
            && b.tipo == TipoComportamiento::Explorar
            && matches!(
                b.estado,
                EstadoComportamiento::Activo
                    | EstadoComportamiento::Suspendido
                    | EstadoComportamiento::Bloqueado
            )
            && let Some(&p) = b.destinos.get(&f.id)
            && self
                .espacio_en(p)
                .is_some_and(|espacio| !self.espacios_descubiertos.contains(&espacio))
            && rutas.contains_key(&p)
            && !self
                .fichas
                .iter()
                .any(|otra| otra.puede_actuar() && otra.posicion == p)
        {
            return Some(p);
        }
        self.frontera()
            .into_iter()
            .filter(|&(_, p)| {
                p != f.posicion
                    && !self
                        .fichas
                        .iter()
                        .any(|otra| otra.puede_actuar() && otra.posicion == p)
            })
            .filter_map(|(id, p)| Some((rutas.get(&p)?.0, id, p)))
            .min_by_key(|&(coste, id, p)| (coste, id, p))
            .map(|(_, _, p)| p)
    }
    /// Las casillas por donde se entra a lo que falta explorar: por cada
    /// conexión entre un espacio descubierto y otro que no, las del espacio
    /// nuevo con suelo en su recorrido o vecinas a él. En una escalera, el
    /// espacio nuevo puede estar en cualquier punta.
    pub(super) fn frontera(&self) -> Vec<(IdConexion, Posicion)> {
        self.contexto
            .conexiones
            .iter()
            .filter(|c| !c.salida)
            .flat_map(|c| {
                let destino = match (
                    self.espacios_descubiertos.contains(&c.desde),
                    self.espacios_descubiertos.contains(&c.hasta),
                ) {
                    (true, false) => Some(c.hasta),
                    (false, true) => Some(c.desde),
                    _ => None,
                };
                c.recorrido
                    .iter()
                    .flat_map(|&umbral| std::iter::once(umbral).chain(self.vecinos(umbral)))
                    .filter(move |&p| {
                        destino.is_some_and(|d| self.espacio_en(p) == Some(d)) && self.suelo(p)
                    })
                    .map(move |p| (c.id, p))
            })
            .collect()
    }
    fn comportamiento_recuperar(
        &self,
        i: usize,
        siguiente: &impl Fn(Posicion, bool) -> Option<Posicion>,
    ) -> Intento {
        let f = &self.fichas[i];
        let posicion = match (&self.botin, self.indice_objetivo()) {
            (Some(b), _) => b.posicion,
            (None, Some(j)) => self.fichas[j].posicion,
            (None, None) => return Intento::Esperar,
        };
        if self.contacto(f.posicion, posicion) {
            return if self.botin.is_some() {
                Intento::TomarObjeto
            } else {
                Intento::Liberar
            };
        }
        if let Some(golpe) = self.atacar_en_contacto(i) {
            return golpe;
        }
        siguiente(posicion, true)
            .map(Intento::Mover)
            .unwrap_or(Intento::Esperar)
    }
    pub(super) fn comportamiento_combatir(
        &self,
        i: usize,
        siguiente: &impl Fn(Posicion, bool) -> Option<Posicion>,
    ) -> Intento {
        let f = &self.fichas[i];
        let objetivo = self.objetivo_actor();
        let enemigos = self.fichas.iter().enumerate().filter(|(_, e)| {
            e.aliado != f.aliado
                && self.participante_observable_por(f, e)
                && !e.salio
                && e.transportado_por.is_none()
                && (e.pelea()
                    || (!self.rescate
                        && self.botin.is_none()
                        && f.aliado
                        && e.actor().is_some_and(|a| Some(a) == objetivo)
                        && !e.muerto()))
        });
        let blanco = enemigos
            .min_by_key(|(j, e)| (distancia(f.posicion, e.posicion), *j))
            .map(|(j, _)| j);
        // Sin nadie a la vista, el grupo busca lo que todavía no conoce.
        let Some(j) = blanco else {
            return self
                .comportamiento_explorar(i, siguiente)
                .unwrap_or(Intento::Esperar);
        };
        if self.contacto(f.posicion, self.fichas[j].posicion) {
            return Intento::Atacar(j);
        }
        siguiente(self.fichas[j].posicion, true)
            .map(Intento::Mover)
            .unwrap_or(Intento::Esperar)
    }
    /// Destino que la propuesta deja registrado en el comportamiento.
    fn destino_propuesto(&self, i: usize, papel: Papel, intento: &Intento) -> Option<Posicion> {
        let f = &self.fichas[i];
        match intento {
            Intento::Mover(p) => match papel {
                Papel::Evacuado => Some(self.entrada),
                Papel::Portador(id) => self.ficha(id).map(|h| h.posicion),
                Papel::Linea(p) | Papel::Cubridor(p) => Some(p),
                Papel::Carga { casilla, .. } | Papel::Asalto { casilla, .. } => Some(casilla),
                Papel::Huida => Some(*p),
                _ if !f.aliado => self
                    .fichas
                    .iter()
                    .filter(|e| {
                        e.aliado != f.aliado && e.pelea() && self.participante_observable_por(f, e)
                    })
                    .min_by_key(|e| (distancia(f.posicion, e.posicion), e.id))
                    .map(|e| e.posicion),
                _ => self
                    .botin
                    .as_ref()
                    .filter(|b| self.terreno_descubierto(b.posicion))
                    .map(|b| b.posicion)
                    .or_else(|| {
                        self.indice_objetivo()
                            .filter(|&j| self.ficha_observable(&self.fichas[j]))
                            .map(|j| self.fichas[j].posicion)
                    })
                    .or_else(|| self.frontera_exploracion(i)),
            },
            Intento::Atacar(j) | Intento::Recoger(j) => Some(self.fichas[*j].posicion),
            Intento::Salir => Some(self.entrada),
            _ => None,
        }
    }
    /// Registra en cada comportamiento lo que propusieron sus participantes.
    pub(super) fn registrar_propuestas(
        &mut self,
        intentos: &[Intento],
    ) -> Result<(), ErrorEncuentro> {
        let mut bloqueos: BTreeMap<IdComportamiento, (usize, Option<MotivoBloqueo>)> =
            BTreeMap::new();
        for (i, intento) in intentos.iter().enumerate() {
            let ficha = self.fichas[i].id;
            let Some(d) = self.direcciones.get(&ficha).cloned() else {
                continue;
            };
            self.consumir_transicion()?;
            let destino = self.destino_propuesto(i, d.papel, intento);
            let objetivo = self.objetivo;
            let fichas_j = |j: usize| self.fichas[j].id;
            let referencias = match intento {
                Intento::Atacar(j) | Intento::Recoger(j) => Some(vec![fichas_j(*j)]),
                Intento::Liberar => Some(objetivo.into_iter().collect()),
                Intento::Esperar | Intento::Abrir(_) | Intento::Cerrar(_) => None,
                _ => Some(vec![]),
            };
            let clase = ClaseAccion::de(intento);
            let b = self
                .comportamientos
                .get_mut(&d.id)
                .ok_or("comportamiento de la dirección inexistente")?;
            if !matches!(
                intento,
                Intento::Esperar | Intento::Abrir(_) | Intento::Cerrar(_)
            ) || destino.is_some()
            {
                match destino {
                    // El destino de exploración se pierde al pasar a otra clase de acción.
                    Some(p) if clase == ClaseAccion::Moverse => {
                        b.destinos.insert(ficha, p);
                    }
                    Some(p) if b.tipo != TipoComportamiento::Explorar => {
                        b.destinos.insert(ficha, p);
                    }
                    _ => {
                        b.destinos.remove(&ficha);
                    }
                }
            }
            if let Some(r) = referencias {
                b.referencias.insert(ficha, r);
            }
            let entrada = bloqueos.entry(d.id).or_insert((0, None));
            match d.bloqueo {
                Some(m) => {
                    entrada.1.get_or_insert(m);
                }
                None => entrada.0 += 1,
            }
        }
        for (id, (libres, motivo)) in bloqueos {
            if libres == 0 {
                self.cambiar_comportamiento(id, EstadoComportamiento::Bloqueado, motivo);
            } else {
                self.cambiar_comportamiento(id, EstadoComportamiento::Activo, None);
            }
        }
        Ok(())
    }
}
