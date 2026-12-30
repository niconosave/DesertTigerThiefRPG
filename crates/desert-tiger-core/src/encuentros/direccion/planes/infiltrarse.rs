//! Infiltrarse: llegar al objetivo y actuar sobre él sin ser visto. Las rutas
//! del grupo evitan lo que vigilarán los guardias (`mapa_rutas`). Si no hay
//! paso oculto (ver `sigilo`), el jugador decide; formar línea y cargar es
//! arrimarse como en `Emboscar`.
use super::super::combate::{Decision, Efecto};
use super::super::*;
use super::Cambio;

impl Encuentro {
    pub(super) fn decidir_infiltrarse(
        &self,
        plan: &PlanLocal,
        disponibles: &[IdFicha],
        reservados: &mut BTreeSet<IdFicha>,
    ) -> Decision {
        if plan.tiene(Consigna::Arrimarse) {
            return self.decidir_arrimarse(plan, disponibles);
        }
        let decision = self.decidir_generico(plan, disponibles, reservados);
        self.con_ingreso(plan, decision)
    }

    /// Primero el camino de infiltración (contrato 20, §4.3): los de afuera
    /// del recinto van a él; los que ya entraron siguen con lo que decidió
    /// el plan. Lo usan Infiltrarse y Emboscar.
    pub(super) fn con_ingreso(&self, plan: &PlanLocal, mut decision: Decision) -> Decision {
        let ingreso = self.ingreso_actualizado(plan);
        if let Some(c) = ingreso.elegido {
            for (id, papel) in decision.papeles.iter_mut() {
                if self
                    .ficha(*id)
                    .is_some_and(|f| f.aliado && !self.en_el_recinto(f.posicion))
                {
                    *papel = Papel::Ingreso(c);
                }
            }
        }
        if ingreso != plan.ingreso {
            decision.efectos.push(Efecto::Ingreso(plan.id, ingreso));
        }
        decision
    }

    /// La lógica del camino de infiltración, en cada pulso (contrato 20,
    /// §11.10): terminar cuando todos entraron, descartar el elegido si no
    /// sale, elegir otro y nombrar a quien abre.
    pub(super) fn ingreso_actualizado(&self, plan: &PlanLocal) -> Ingreso {
        let mut ingreso = plan.ingreso.clone();
        let afuera: Vec<&Ficha> = self
            .capaces_del_plan(plan)
            .into_iter()
            .filter_map(|id| self.ficha(id))
            .filter(|f| !self.en_el_recinto(f.posicion))
            .collect();
        if afuera.is_empty() {
            ingreso.elegido = None;
            ingreso.abre = None;
            return ingreso;
        }
        if let Some(c) = ingreso.elegido.and_then(|id| self.camino(id)) {
            // Venció la espera, o alguien sobre la cadena o al pie ya no
            // puede pasar.
            let sin_poder = afuera.iter().any(|f| {
                let en_la_cadena =
                    c.casillas.contains(&f.posicion) || distancia(f.posicion, c.casillas[0]) <= 1;
                let fallos = f
                    .fallos_trepando
                    .max(f.fallos_saltando)
                    .max(f.fallos_forzando)
                    .max(f.fallos_derribando);
                en_la_cadena && fallos >= MAX_FALLOS
            });
            if sin_poder || self.paso_confuso(plan) {
                ingreso.descartados.insert(c.id);
                ingreso.elegido = None;
                ingreso.abre = None;
            }
        }
        if ingreso.elegido.is_none() {
            ingreso.elegido = self.elegir_camino(&afuera, &ingreso.descartados);
        }
        let camino = ingreso.elegido.and_then(|id| self.camino(id));
        ingreso.abre = camino.and_then(|c| {
            let puerta = self.posicion_recordada(self.con_llave(c)?)?;
            self.quien_abre(&afuera, puerta, ingreso.abre)
        });
        ingreso
    }

    /// Entre los caminos que conoce y no descartó: primero los que se pasan
    /// en silencio, después los que hay que derribar; dentro de cada grupo,
    /// el menos vigilado y, entre iguales, el que alcanza antes el más
    /// cercano de los de afuera.
    pub(in crate::encuentros) fn elegir_camino(
        &self,
        afuera: &[&Ficha],
        descartados: &BTreeSet<IdCamino>,
    ) -> Option<IdCamino> {
        let cerrajero = afuera
            .iter()
            .any(|f| f.cerrajero && f.fallos_forzando < MAX_FALLOS);
        let derriba = afuera.iter().any(|f| f.fallos_derribando < MAX_FALLOS);
        let rutas: Vec<_> = afuera
            .iter()
            .filter_map(|f| self.indice_de(f.id))
            .map(|i| self.mapa_rutas(i))
            .collect();
        // Con alguien que no trepa con lo que lleva, no sirve un camino que
        // se trepa (contrato 17, §6.6).
        let no_trepan = afuera.iter().any(|f| !f.trepa_con_su_equipo());
        self.caminos_conocidos()
            .filter(|c| !descartados.contains(&c.id))
            .filter(|c| {
                !no_trepan
                    || !c
                        .casillas
                        .windows(2)
                        .any(|w| crate::encuentros::mundo::terreno::es_trepa(self, w[0], w[1]))
            })
            .filter_map(|c| {
                // El que eligió el jugador va primero (contrato 21, §6).
                let elegido = self.camino_preferido != Some(c.id);
                let ruido = match self.con_llave(c) {
                    None => 0,
                    Some(_) if cerrajero => 0,
                    Some(_) if derriba => 1,
                    Some(_) => return None,
                };
                let llegada = rutas
                    .iter()
                    .filter_map(|r| r.get(&c.casillas[0]).map(|x| x.0))
                    .min()
                    .unwrap_or(u32::MAX);
                Some(((elegido, ruido, c.vigilancia, llegada, c.id), c.id))
            })
            .min()
            .map(|(_, id)| id)
    }

    /// Quién abre la puerta con llave: el que ya la abría, si todavía puede;
    /// si no, el cerrajero más cercano que puede actuar o, sin cerrajero, el
    /// de más bono para derribar y, entre iguales, el más cercano.
    fn quien_abre(
        &self,
        afuera: &[&Ficha],
        puerta: Posicion,
        actual: Option<IdFicha>,
    ) -> Option<IdFicha> {
        let fuerza = |f: &Ficha| f.cerrajero && f.fallos_forzando < MAX_FALLOS;
        let derriba = |f: &Ficha| f.fallos_derribando < MAX_FALLOS;
        if let Some(f) = actual.and_then(|id| afuera.iter().find(|f| f.id == id))
            && (fuerza(f) || derriba(f))
        {
            return Some(f.id);
        }
        let cerca = |f: &Ficha| distancia(f.posicion, puerta);
        afuera
            .iter()
            .filter(|f| fuerza(f))
            .min_by_key(|f| (cerca(f), f.id))
            .or_else(|| {
                afuera
                    .iter()
                    .filter(|f| derriba(f))
                    .min_by_key(|f| (std::cmp::Reverse(Self::bono_derribar(f)), cerca(f), f.id))
            })
            .map(|f| f.id)
    }
    /// Con lo buscado en mano, a la salida (en silencio, si nadie los vio).
    /// Descubiertos, o sin paso oculto, el jugador decide cómo responder.
    pub(super) fn cambio_infiltrarse(&self, plan: &PlanLocal) -> Option<Cambio> {
        if self.condicion_salida() {
            return Some(Cambio {
                hacia: TipoPlan::Salir,
                motivo: MotivoCambioPlan::ObjetivoEnMano,
                consignas: vec![],
                ofrecido: None,
            });
        }
        if self.temple(true).quebrado {
            return Some(Cambio {
                hacia: TipoPlan::Retirada,
                motivo: MotivoCambioPlan::Quiebre,
                consignas: vec![],
                ofrecido: None,
            });
        }
        if plan.tiene(Consigna::Arrimarse) {
            return self.cambio_arrimarse(plan);
        }
        if self.alarma {
            return Some(Cambio {
                hacia: TipoPlan::Asaltar,
                motivo: MotivoCambioPlan::Descubiertos,
                consignas: vec![],
                ofrecido: Some((
                    Situacion::Descubiertos,
                    vec![Opcion::Defenderse, Opcion::PorElObjetivo, Opcion::Retirarse],
                )),
            });
        }
        self.sin_paso_oculto(plan).then(|| self.ofrecer_sin_paso())
    }
}
