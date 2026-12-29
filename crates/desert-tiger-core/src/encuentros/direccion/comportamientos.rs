//! Repertorio de comportamientos y propuesta de acciones por papel.
//!
//! El plan elige el comportamiento y asigna un papel a cada participante; este
//! módulo traduce el papel en la acción del pulso. Las reglas físicas siguen en
//! el resolutor.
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
    /// Infiltrándose, hacia el camino elegido y por él (contrato 20,
    /// §11.10).
    Ingreso(IdCamino),
    Combatiente,
    Recuperador,
    Portador(IdFicha),
    Evacuado,
    Espera,
    Linea(Posicion),
    /// Arrimándose para cargar contra `blanco` (diseño de la carga, 4.12):
    /// hacia su casilla de la línea; quien llegó espera. `lider` guía:
    /// su casilla es el borde de la carrera. Escondido, por donde nadie mira.
    Arrime {
        blanco: IdFicha,
        casilla: Posicion,
        lider: bool,
        escondido: bool,
    },
    /// Acometida de una carga o una persecución: hacia su puesto de ataque,
    /// contra el rival junto a él.
    Carga {
        blanco: IdFicha,
        impulso: bool,
    },
    Asalto {
        jefe: IdFicha,
    },
    Huida,
    /// Pelea trabada: golpea al rival a mano que más rinde; si no tiene
    /// ninguno, va a su puesto de ataque.
    Pelea,
    /// Guardia que sigue su rutina de vigilancia.
    Vigia,
    /// Guardia que sabe del grupo y va hacia un compañero que no sabe,
    /// hasta que lo oiga gritar.
    Avisar(IdFicha),
    /// Emboscando o arrimándose: a esperar en el puesto del plan (el mirador
    /// o el lugar para cargar), en una casilla que nadie vigila. El plan dice
    /// el centro; qué casilla toma cada uno lo reparte el reparto
    /// (PLAN-2026-092, B).
    Apostado {
        centro: Posicion,
    },
    /// Escabulléndose: hacia una casilla cerca de `blanco` sin ser visto,
    /// para atacarlo al llegar.
    Acecho {
        blanco: IdFicha,
    },
    /// «Por el objetivo»: el elegido va derecho a lo que vinieron a buscar
    /// por el camino con menos ataques de oportunidad, sin quedarse a pelear.
    AlObjetivo,
    /// «Por el objetivo»: se pega a `blanco`, un enemigo suelto, para que no
    /// persiga al que va.
    Retener {
        blanco: IdFicha,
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
    Trepar,
    Saltar,
    Nadar,
    Atacar,
    ActuarSobreObjetivo,
    Recoger,
    Salir,
    Puerta,
    Esperar,
}
impl ClaseAccion {
    pub(in crate::encuentros) fn de(intento: &Intento) -> Self {
        match intento {
            Intento::Mover(_) | Intento::Ventana(_) => Self::Moverse,
            Intento::Trepar(_) => Self::Trepar,
            Intento::Saltar(_) => Self::Saltar,
            Intento::Nadar(_) => Self::Nadar,
            Intento::Atacar(..) | Intento::Tirar(..) => Self::Atacar,
            Intento::Liberar | Intento::TomarObjeto => Self::ActuarSobreObjetivo,
            Intento::Recoger(_) | Intento::Soltar => Self::Recoger,
            Intento::Salir | Intento::Huir => Self::Salir,
            Intento::Abrir(_) | Intento::Cerrar(_) | Intento::Forzar(_) | Intento::Derribar(_) => {
                Self::Puerta
            }
            Intento::Esperar => Self::Esperar,
        }
    }
}

impl Encuentro {
    /// La misión del grupo ya está resuelta o perdida y corresponde salir.
    pub(in crate::encuentros) fn condicion_salida(&self) -> bool {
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
    pub(in crate::encuentros) fn objetivo_conocido(&self) -> bool {
        self.botin
            .as_ref()
            .is_some_and(|b| self.terreno_descubierto(b.posicion))
            || self
                .indice_objetivo()
                .is_some_and(|j| self.objetivo_ubicado(&self.fichas[j]))
    }
    /// Si el grupo sabe dónde está el objetivo: el cautivo y el caído no se
    /// mueven solos, así que se los sigue ubicando donde se los vio (si
    /// nadie se los lleva); al que anda, solo mientras se lo ve.
    pub(in crate::encuentros) fn objetivo_ubicado(&self, f: &Ficha) -> bool {
        let quieto = f.cautivo || (f.golpes == 2 && f.transportado_por.is_none());
        if quieto {
            self.terreno_descubierto(f.posicion)
        } else {
            self.ficha_observable(f)
        }
    }
    /// Comportamiento genérico que corresponde al plan en este momento.
    pub(in crate::encuentros) fn tipo_generico(&self, plan: &PlanLocal) -> TipoComportamiento {
        if plan.tipo.evacua() {
            TipoComportamiento::Evacuar
        } else if plan.tipo == TipoPlan::Vigilar {
            TipoComportamiento::Vigilar
        } else if !plan.tipo.del_grupo() || plan.tipo == TipoPlan::Resistir {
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
    pub(in crate::encuentros) fn papel_generico(&self, plan: &PlanLocal, f: &Ficha) -> Papel {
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
        } else if !f.aliado && self.vigia(f.id).is_some() && !self.enterado(f.id) {
            Papel::Vigia
        } else if !f.aliado || plan.tipo == TipoPlan::Resistir {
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
    pub(in crate::encuentros) fn plan_vigente(&self, f: &Ficha) -> Option<&PlanLocal> {
        self.direccion
            .planes
            .iter()
            .filter(|p| p.estado == EstadoPlan::Activo && p.participantes.contains(&f.id))
            .min_by_key(|p| (std::cmp::Reverse(p.prioridad), p.id))
    }
    /// Papel asignado este pulso, o derivado del plan vigente si no hubo decisión.
    pub(in crate::encuentros) fn papel_de(&self, i: usize) -> Option<(IdPlan, Papel)> {
        let f = &self.fichas[i];
        let plan = self.plan_vigente(f)?;
        Some(match self.direccion(f.id) {
            Some(d) if d.plan == plan.id => (d.plan, d.papel),
            _ => (plan.id, self.papel_generico(plan, f)),
        })
    }

    /// Lo que la ficha `i` haría en el pulso (para las pruebas).
    #[cfg(test)]
    pub(in crate::encuentros) fn intento_de(&self, i: usize) -> Intento {
        self.clone().decidir_intentos()[i]
    }
    /// Si la ficha lleva a alguien a cuestas.
    pub(in crate::encuentros) fn cargando(&self, id: IdFicha) -> bool {
        self.fichas.iter().any(|c| c.transportado_por == Some(id))
    }
    /// Ataca al primer rival capaz que tenga al alcance (contrato 18, §5),
    /// si existe. Quien carga a alguien no puede atacar, y quien todavía no
    /// pelea no busca pelea.
    pub(in crate::encuentros) fn atacar_al_alcance(&self, i: usize) -> Option<Intento> {
        let f = &self.fichas[i];
        if self.cargando(f.id) || !f.pelea() || !self.peleando(f) {
            return None;
        }
        self.fichas.iter().enumerate().find_map(|(j, e)| {
            (e.aliado != f.aliado && (e.pelea() || e.derribado) && self.alcanza(&self.fichas, i, j))
                .then(|| self.atacar(i, j))
        })
    }
    /// En qué orden se explora un espacio (contrato 20, §11.9): con recinto,
    /// los lugares privados que no son de él quedan afuera; desde afuera
    /// van primero las calles principales y desde adentro, el recinto. Sin
    /// recinto, todo igual.
    fn rango_exploracion(&self, espacio: IdEspacio, adentro: bool) -> Option<u8> {
        if self.contexto.recinto.is_empty() {
            return Some(0);
        }
        match (self.adonde_lleva(espacio), adentro) {
            (AdondeLleva::Privado, _) => None,
            (AdondeLleva::CallePrincipal, false) | (AdondeLleva::Recinto, true) => Some(0),
            (AdondeLleva::Recinto, false) | (AdondeLleva::CallePrincipal, true) => Some(1),
            (AdondeLleva::Publico, _) => Some(2),
        }
    }
    /// Si el grupo recuerda la puerta de la conexión con la llave echada:
    /// explorar por ahí es forzarla o derribarla, así que va después de lo
    /// que se explora sin abrir nada (diseño de las puertas de calle, §3.4).
    fn entrada_con_llave(&self, conexion: IdConexion) -> bool {
        self.contexto
            .conexiones
            .get(usize::from(conexion.0))
            .and_then(|c| c.control)
            .and_then(|id| self.memoria_elementos.get(&id))
            .is_some_and(|e| {
                matches!(
                    e.clase,
                    ClaseElemento::PuertaManual {
                        estado: EstadoPuerta::Cerrada,
                        cerradura: Some(Cerradura { echada: true, .. }),
                        ..
                    }
                )
            })
    }
    /// Si la casilla es de un espacio del recinto.
    pub(in crate::encuentros) fn en_el_recinto(&self, p: Posicion) -> bool {
        self.espacio_en(p)
            .is_some_and(|e| self.contexto.recinto.contains(&e))
    }
    pub(in crate::encuentros) fn frontera_exploracion(&self, i: usize) -> Option<Posicion> {
        let f = &self.fichas[i];
        let rutas = self.mapa_rutas(i);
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
        let adentro = self.en_el_recinto(f.posicion);
        self.frontera()
            .into_iter()
            .filter(|&(_, p)| {
                p != f.posicion
                    && !self
                        .fichas
                        .iter()
                        .any(|otra| otra.puede_actuar() && otra.posicion == p)
            })
            .filter_map(|(id, p)| {
                let rango = self.rango_exploracion(self.espacio_en(p)?, adentro)?;
                Some((rango, self.entrada_con_llave(id), rutas.get(&p)?.0, id, p))
            })
            .min()
            .map(|(.., p)| p)
    }
    /// La búsqueda que arma el plan: a cada explorador, las casillas de
    /// frontera por donde su equipo entra a la zona que le toca. Una zona es
    /// un espacio sin descubrir al que lleva la frontera; sus entradas, las
    /// conexiones que llevan a él, cada una con sus casillas libres.
    ///
    /// - **Equipos.** Nadie busca solo salvo que sea el único. En silencio
    ///   (infiltrarse, emboscar), tantos equipos de dos o más como se pueda:
    ///   cubren más terreno antes de que los vean. Yendo abiertamente, uno.
    ///   Cada equipo se forma con los más cercanos entre sí.
    /// - **Zonas.** Cada equipo, en orden, sigue con la zona adonde ya iba
    ///   alguno de los suyos (el destino del pulso anterior), si todavía
    ///   llega a ella, o toma la más
    ///   cercana que nadie tiene; si no queda ninguna libre, comparte la más
    ///   cercana.
    /// - **Entradas.** Preferidas por cercanía al equipo (la del más
    ///   cercano de los suyos), que así entra junto.
    pub(in crate::encuentros) fn busqueda(&self) -> BTreeMap<IdFicha, BTreeMap<Posicion, u32>> {
        let _perfil = crate::perfil::medir("busqueda");
        let mut zonas: BTreeMap<IdEspacio, BTreeMap<IdConexion, Vec<Posicion>>> = BTreeMap::new();
        // Una casilla con alguien encima no se puede pisar: la zona cuenta
        // con las demás.
        let ocupada = |p: Posicion| {
            self.fichas
                .iter()
                .any(|o| o.puede_actuar() && o.posicion == p)
        };
        for (c, p) in self.frontera() {
            if !ocupada(p)
                && let Some(e) = self.espacio_en(p)
                && self.rango_exploracion(e, false).is_some()
            {
                zonas.entry(e).or_default().entry(c).or_default().push(p);
            }
        }
        let mut por_plan: BTreeMap<IdPlan, Vec<usize>> = BTreeMap::new();
        for (i, f) in self.fichas.iter().enumerate() {
            if !f.aliado || !f.puede_actuar() {
                continue;
            }
            // Busca quien explora, y quien combate sin nadie a la vista.
            let busca = match self.papel_de(i) {
                Some((plan, Papel::Explorador)) => Some(plan),
                Some((plan, Papel::Combatiente)) if self.blanco_de_combate(i).is_none() => {
                    Some(plan)
                }
                _ => None,
            };
            if let Some(plan) = busca {
                por_plan.entry(plan).or_default().push(i);
            }
        }
        let mut resultado = BTreeMap::new();
        if zonas.is_empty() {
            return resultado;
        }
        let mut tomadas: BTreeSet<IdEspacio> = BTreeSet::new();
        for (plan, mut libres) in por_plan {
            let silencio = self.direccion.planes.iter().any(|p| {
                p.id == plan && matches!(p.tipo, TipoPlan::Infiltrarse | TipoPlan::Emboscar)
            });
            let mut equipos_por_armar = if silencio {
                (libres.len() / 2).max(1)
            } else {
                1
            };
            while let Some(&primero) = libres.first() {
                let tam = libres.len().div_ceil(equipos_por_armar);
                equipos_por_armar = equipos_por_armar.saturating_sub(1).max(1);
                let origen = self.fichas[primero].posicion;
                libres.sort_by_key(|&j| (distancia(self.fichas[j].posicion, origen), j));
                let equipo: Vec<usize> = libres.drain(..tam).collect();
                // Lo que tarda el equipo en llegar: lo que tarda el más
                // cercano de los suyos.
                let rutas: Vec<_> = equipo.iter().map(|&j| self.mapa_rutas(j)).collect();
                let llegada =
                    |p: &Posicion| rutas.iter().filter_map(|r| r.get(p).map(|r| r.0)).min();
                let cercania = |casillas: &[Posicion]| casillas.iter().filter_map(llegada).min();
                let cercania_zona = |entradas: &BTreeMap<IdConexion, Vec<Posicion>>| {
                    entradas.values().filter_map(|c| cercania(c)).min()
                };
                let previas: Vec<Posicion> = equipo
                    .iter()
                    .filter_map(|&j| self.direccion.destinos.get(&self.fichas[j].id).copied())
                    .collect();
                let previa = previas.iter().find_map(|d| {
                    let e = self.espacio_en(*d)?;
                    (!tomadas.contains(&e) && cercania_zona(zonas.get(&e)?).is_some()).then_some(e)
                });
                // El orden de §11.9 del contrato 20: primero el rango, según
                // si el primero del equipo está en el recinto.
                let adentro = self.en_el_recinto(origen);
                let mas_cercana = |libre: bool| {
                    zonas
                        .iter()
                        .filter(|(e, _)| !libre || !tomadas.contains(*e))
                        .filter_map(|(e, c)| {
                            // Con llave, si todas sus entradas la tienen.
                            let con_llave = c.keys().all(|&id| self.entrada_con_llave(id));
                            Some((
                                self.rango_exploracion(*e, adentro)?,
                                con_llave,
                                cercania_zona(c)?,
                                *e,
                            ))
                        })
                        .min()
                        .map(|(.., e)| e)
                };
                let Some(zona) = previa
                    .or_else(|| mas_cercana(true))
                    .or_else(|| mas_cercana(false))
                else {
                    continue;
                };
                tomadas.insert(zona);
                // Las entradas, preferidas por cercanía al equipo: todos
                // van a la misma y, si está tomada, a la siguiente.
                // Si la zona tiene alguna entrada sin llave, se entra por
                // ahí: forzar una puerta no acorta el camino.
                let entradas = &zonas[&zona];
                let abierta = entradas.keys().any(|&id| !self.entrada_con_llave(id));
                let casillas: BTreeMap<Posicion, u32> = entradas
                    .iter()
                    .filter(|(id, _)| !abierta || !self.entrada_con_llave(**id))
                    .flat_map(|(_, c)| c)
                    .filter_map(|p| Some((*p, llegada(p)?)))
                    .collect();
                for j in equipo {
                    resultado.insert(self.fichas[j].id, casillas.clone());
                }
            }
        }
        resultado
    }
    /// Las casillas por donde se entra a lo que falta explorar: por cada
    /// conexión entre un espacio descubierto y otro que no, las del espacio
    /// nuevo con suelo en su recorrido o vecinas a él. En una escalera, el
    /// espacio nuevo puede estar en cualquier punta.
    pub(in crate::encuentros) fn frontera(&self) -> Vec<(IdConexion, Posicion)> {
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
    /// El rival más cercano a la vista con quien combatir (o el objetivo de
    /// una misión de matar, aunque no pelee).
    pub(in crate::encuentros) fn blanco_de_combate(&self, i: usize) -> Option<usize> {
        let f = &self.fichas[i];
        let objetivo = self.objetivo_actor();
        let enemigos = self.fichas.iter().enumerate().filter(|(_, e)| {
            let rematar = !self.rescate
                && self.botin.is_none()
                && f.aliado
                && e.actor().is_some_and(|a| Some(a) == objetivo)
                && !e.muerto();
            e.aliado != f.aliado
                && !e.salio
                && e.transportado_por.is_none()
                && ((e.pelea() && self.participante_observable_por(f, e))
                    || (rematar && self.objetivo_ubicado(e)))
        });
        enemigos
            .min_by_key(|(j, e)| (distancia(f.posicion, e.posicion), *j))
            .map(|(j, _)| j)
    }
    /// Destino que la propuesta deja registrado en el comportamiento.
    fn destino_propuesto(&self, i: usize, papel: Papel, intento: &Intento) -> Option<Posicion> {
        let f = &self.fichas[i];
        match intento {
            Intento::Mover(p)
            | Intento::Trepar(p)
            | Intento::Saltar(p)
            | Intento::Nadar(p)
            | Intento::Ventana(p) => match papel {
                Papel::Evacuado => Some(self.entrada),
                Papel::Portador(id) => self.ficha(id).map(|h| h.posicion),
                Papel::Linea(p) => Some(p),
                Papel::Arrime { casilla, .. } => Some(casilla),
                Papel::Carga { .. } | Papel::Asalto { .. } => {
                    self.direccion.movimientos.get(&f.id).map(|m| m.destino)
                }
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
            Intento::Atacar(j, _) | Intento::Tirar(j, _) | Intento::Recoger(j) => {
                Some(self.fichas[*j].posicion)
            }
            Intento::Salir => Some(self.entrada),
            _ => None,
        }
    }
    /// Registra en cada comportamiento lo que propusieron sus participantes.
    pub(in crate::encuentros) fn registrar_propuestas(
        &mut self,
        intentos: &[Intento],
    ) -> Result<(), ErrorEncuentro> {
        let mut bloqueos: BTreeMap<IdComportamiento, (usize, Option<MotivoBloqueo>)> =
            BTreeMap::new();
        for (i, intento) in intentos.iter().enumerate() {
            let ficha = self.fichas[i].id;
            let Some(d) = self.direccion.direcciones.get(&ficha).cloned() else {
                continue;
            };
            self.consumir_transicion()?;
            let destino = self.destino_propuesto(i, d.papel, intento);
            let objetivo = self.objetivo;
            let fichas_j = |j: usize| self.fichas[j].id;
            let referencias = match intento {
                Intento::Atacar(j, _) | Intento::Tirar(j, _) | Intento::Recoger(j) => {
                    Some(vec![fichas_j(*j)])
                }
                Intento::Liberar => Some(objetivo.into_iter().collect()),
                Intento::Esperar | Intento::Abrir(_) | Intento::Cerrar(_) => None,
                _ => Some(vec![]),
            };
            let clase = ClaseAccion::de(intento);
            let b = self
                .direccion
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
                    Some(p)
                        if clase == ClaseAccion::Moverse
                            || clase == ClaseAccion::Trepar
                            || clase == ClaseAccion::Saltar
                            || clase == ClaseAccion::Nadar =>
                    {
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
