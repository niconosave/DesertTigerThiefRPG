//! Lo que comparten los planes sigilosos que van hacia algo (`Infiltrarse` y
//! `Emboscar`): medir si avanzan, esperar la oportunidad y, si no hay paso
//! oculto, ofrecer la decisión; y la línea que se arrima para cargar.
//!
//! **Avance.** Cada pulso se mide si el grupo se acercó a la meta del plan:
//! lo que vinieron a buscar (`Infiltrarse`), el mirador (`Emboscar`), el
//! objetivo (escabulléndose) o el enemigo más cercano (arrimándose). Avanza
//! si el más cercano de ellos queda a menos pasos de la meta que nunca antes
//! en el plan. Hasta conocer lo buscado exploran y no se mide: no hay meta
//! (si los ven explorando, la alarma trae su propia decisión).
//!
//! **Esperar la oportunidad.** Mientras no avanzan siguen sus rutas
//! sigilosas, que ya esperan a que pase una ronda. El plazo es una vuelta de
//! la ronda más larga que ven: las rutinas se repiten, así que otra vuelta no
//! trae nada nuevo. Sin rondas, `ESPERA_MINIMA`: se arriman lo más que pueden
//! y ahí deciden. Si alguno de los que ven no tiene disciplina, puede
//! distraerse: esperan dos vueltas y al menos `ESPERA_INDISCIPLINA` pulsos.
//! Vencido el plazo, no hay paso oculto.
use super::super::*;
use super::Cambio;

/// Cuánto se aleja del centro el lugar de cada uno: el grupo espera junto.
pub(super) const RADIO_PUESTO: u16 = 2;
/// Pulsos sin avanzar para dar por perdido el paso oculto, aunque no haya
/// rondas que esperar.
const ESPERA_MINIMA: u16 = 4;
/// Pulsos que se espera, al menos, a que un guardia sin disciplina se
/// distraiga.
const ESPERA_INDISCIPLINA: u16 = 30;

impl Encuentro {
    /// Mide el avance de los planes sigilosos activos del grupo, al final
    /// del pulso.
    pub(crate) fn medir_avance(&mut self) {
        let medidas: Vec<(IdPlan, Option<u16>)> = self
            .planes
            .iter()
            .filter(|p| {
                p.estado == EstadoPlan::Activo
                    && matches!(p.tipo, TipoPlan::Infiltrarse | TipoPlan::Emboscar)
            })
            .map(|p| (p.id, self.pasos_a_la_meta(p)))
            .collect();
        for (id, pasos) in medidas {
            let Some(p) = self.planes.iter_mut().find(|p| p.id == id) else {
                continue;
            };
            let a = &mut p.avance;
            match pasos {
                Some(d) if a.mejor.is_none_or(|m| d < m) => {
                    a.mejor = Some(d);
                    a.quietos = 0;
                }
                Some(_) => a.quietos = a.quietos.saturating_add(1),
                None => *a = Avance::default(),
            }
        }
    }

    /// Dónde quiere llegar el plan sin ser visto, si ya lo sabe.
    fn meta_sigilosa(&self, plan: &PlanLocal) -> Option<Posicion> {
        let miembros = self.capaces_del_plan(plan);
        let buscado = || {
            if !self.objetivo_conocido() {
                return None;
            }
            match &self.botin {
                Some(b) => Some(b.posicion),
                None => self.indice_objetivo().map(|j| self.fichas[j].posicion),
            }
        };
        if plan.tiene(Consigna::Arrimarse) {
            self.por_cercania(&miembros).first().copied()
        } else if plan.tipo == TipoPlan::Emboscar && !plan.tiene(Consigna::Escabullirse) {
            plan.puesto.or_else(buscado)
        } else {
            buscado()
        }
    }

    /// Los pasos a la meta del más cercano de los miembros capaces.
    fn pasos_a_la_meta(&self, plan: &PlanLocal) -> Option<u16> {
        let meta = self.meta_sigilosa(plan)?;
        let miembros: BTreeSet<Posicion> = self
            .capaces_del_plan(plan)
            .iter()
            .filter_map(|id| self.ficha(*id).map(|f| f.posicion))
            .collect();
        let mut vistos = BTreeSet::from([meta]);
        let mut frontera = vec![meta];
        let mut pasos = 0u16;
        while !frontera.is_empty() {
            if frontera.iter().any(|p| miembros.contains(p)) {
                return Some(pasos);
            }
            pasos = pasos.saturating_add(1);
            frontera = frontera
                .into_iter()
                .flat_map(|a| self.vecinos(a))
                .filter(|b| vistos.insert(*b))
                .collect();
        }
        None
    }

    /// Los participantes del plan que pueden actuar y siguen adentro.
    pub(super) fn capaces_del_plan(&self, plan: &PlanLocal) -> Vec<IdFicha> {
        plan.participantes
            .iter()
            .copied()
            .filter(|id| {
                self.ficha(*id)
                    .is_some_and(|f| f.puede_actuar() && !f.salio)
            })
            .collect()
    }

    /// Una vuelta de la ronda más larga que el grupo ve, o `ESPERA_MINIMA`.
    /// Si entre los que ve hay alguno sin disciplina, vale la pena esperar
    /// más a que se distraiga: dos vueltas, y al menos `ESPERA_INDISCIPLINA`.
    pub(crate) fn plazo_de_espera(&self) -> u16 {
        let vistos: Vec<(&Ficha, &Vigia)> = self
            .vigias
            .iter()
            .filter_map(|(id, v)| Some((self.ficha(*id)?, v)))
            .filter(|(f, _)| f.puede_actuar() && self.ficha_observable(f))
            .collect();
        let vuelta = vistos
            .iter()
            .filter(|(_, v)| v.de_ronda())
            .map(|(_, v)| v.vuelta())
            .max()
            .unwrap_or(0);
        if vistos.iter().any(|(f, _)| !f.disciplinado) {
            vuelta.saturating_mul(2).max(ESPERA_INDISCIPLINA)
        } else {
            vuelta.max(ESPERA_MINIMA)
        }
    }

    /// El grupo espera escondido su oportunidad: su plan sigiloso tiene meta
    /// y, o no venció el plazo, o venció y todavía no se decidió qué hacer.
    /// No es un atasco: el plan mide su avance y, si no hay paso oculto, el
    /// jugador decide.
    pub(crate) fn esperando_oportunidad(&self) -> bool {
        self.plan_activo(true).is_some_and(|p| {
            matches!(p.tipo, TipoPlan::Infiltrarse | TipoPlan::Emboscar)
                && p.avance.mejor.is_some()
                && (!self.sin_paso_oculto(p) || !p.respondidas.contains(&Situacion::SinPasoOculto))
        })
    }

    /// Pasó el plazo sin que el grupo avanzara: no hay paso oculto.
    pub(super) fn sin_paso_oculto(&self, plan: &PlanLocal) -> bool {
        plan.avance.quietos >= self.plazo_de_espera()
    }

    /// Sin paso oculto, el jugador decide: formar línea y cargar, ir a la
    /// carrera o retirarse.
    pub(super) fn ofrecer_sin_paso(&self) -> Cambio {
        Cambio {
            hacia: TipoPlan::Asaltar,
            motivo: MotivoCambioPlan::SinPasoOculto,
            consignas: vec![],
            ofrecido: Some((
                Situacion::SinPasoOculto,
                vec![Opcion::Cargar, Opcion::PorElObjetivo, Opcion::Retirarse],
            )),
        }
    }

    /// Arrimándose ya decidieron cargar: cargan al llegar cerca, en cuanto
    /// los vean o cuando ya no pueden arrimarse más sin ser vistos.
    pub(super) fn cambio_arrimarse(&self, plan: &PlanLocal) -> Option<Cambio> {
        let motivo = if self.alarma {
            MotivoCambioPlan::Descubiertos
        } else if self.arrimados(plan) {
            MotivoCambioPlan::Arrimados
        } else if self.sin_paso_oculto(plan) {
            MotivoCambioPlan::SinPasoOculto
        } else {
            return None;
        };
        Some(Cambio {
            hacia: TipoPlan::Asaltar,
            motivo,
            ofrecido: None,
            consignas: vec![Consigna::Cargar],
        })
    }

    /// Arrimándose: cada uno a una casilla a dos pasos del enemigo más
    /// cercano, sin ser visto. Quien llega espera ahí a los demás.
    pub(super) fn arrimarse(&self, disponibles: &[IdFicha]) -> BTreeMap<IdFicha, Papel> {
        let lugares = self.lugares_para_cargar(disponibles).unwrap_or_default();
        disponibles
            .iter()
            .map(|id| {
                let papel = lugares
                    .get(id)
                    .map_or(Papel::Espera, |q| Papel::Apostado(*q));
                (*id, papel)
            })
            .collect()
    }

    /// Dónde forma la línea antes de cargar: a dos casillas del enemigo más
    /// cercano al que pueden arrimarse sin quedar a la vista (con lugar para
    /// todos donde nadie vigilará); si no hay ninguno así, del más cercano.
    fn lugares_para_cargar(&self, miembros: &[IdFicha]) -> Option<BTreeMap<IdFicha, Posicion>> {
        let cercanos = self.por_cercania(miembros);
        let a_salvo = |q: Posicion| self.a_salvo(q);
        cercanos
            .iter()
            .find_map(|b| {
                self.lugares_alrededor(*b, miembros, |q| {
                    distancia(q, *b) == RADIO_PUESTO && a_salvo(q)
                })
            })
            .or_else(|| {
                let b = *cercanos.first()?;
                self.lugares_alrededor(b, miembros, |q| distancia(q, b) == RADIO_PUESTO)
            })
    }

    /// Los enemigos a la vista, del más cercano a los miembros al más lejano.
    pub(super) fn por_cercania(&self, miembros: &[IdFicha]) -> Vec<Posicion> {
        let propias: Vec<Posicion> = miembros
            .iter()
            .filter_map(|id| self.ficha(*id).map(|f| f.posicion))
            .collect();
        let mut rivales: Vec<(u16, Posicion)> = self
            .rivales_observados(true)
            .iter()
            .filter_map(|r| {
                let d = propias.iter().map(|p| distancia(*p, r.posicion)).min()?;
                Some((d, r.posicion))
            })
            .collect();
        rivales.sort();
        rivales.into_iter().map(|(_, p)| p).collect()
    }

    /// Todos los que pueden actuar están en su lugar para cargar, o a un paso.
    fn arrimados(&self, plan: &PlanLocal) -> bool {
        let miembros: Vec<IdFicha> = plan
            .participantes
            .iter()
            .copied()
            .filter(|id| self.ficha(*id).is_some_and(|f| f.puede_actuar()))
            .collect();
        let Some(lugares) = self.lugares_para_cargar(&miembros) else {
            return false;
        };
        !miembros.is_empty()
            && miembros.iter().all(|id| {
                self.ficha(*id)
                    .zip(lugares.get(id))
                    .is_some_and(|(f, q)| distancia(f.posicion, *q) <= 1)
            })
    }

    /// Un lugar para cada miembro alrededor de `centro`, de lo más cercano a
    /// lo más lejano (hasta `RADIO_PUESTO`), en casillas transitables que
    /// cumplen `admite` y sin rivales encima. El más cercano a cada casilla
    /// la toma. `None` si no hay lugar para todos.
    pub(super) fn lugares_alrededor(
        &self,
        centro: Posicion,
        miembros: &[IdFicha],
        admite: impl Fn(Posicion) -> bool,
    ) -> Option<BTreeMap<IdFicha, Posicion>> {
        let libre = |q: Posicion| {
            self.transitable(q)
                && admite(q)
                && !self
                    .fichas
                    .iter()
                    .any(|r| !r.aliado && r.puede_actuar() && r.posicion == q)
        };
        let mut casillas: Vec<Posicion> = vec![];
        let mut visto = BTreeSet::from([centro]);
        let mut frontera = vec![centro];
        if libre(centro) {
            casillas.push(centro);
        }
        while !frontera.is_empty() && casillas.len() < miembros.len() {
            let mut siguiente = vec![];
            for a in frontera {
                for b in self.vecinos_caminables(a) {
                    if distancia(centro, b) <= RADIO_PUESTO && visto.insert(b) {
                        siguiente.push(b);
                        if libre(b) {
                            casillas.push(b);
                        }
                    }
                }
            }
            frontera = siguiente;
        }
        if casillas.len() < miembros.len() {
            return None;
        }
        let mut libres: Vec<IdFicha> = miembros.to_vec();
        let mut lugares = BTreeMap::new();
        for q in casillas {
            let Some(k) = libres
                .iter()
                .enumerate()
                .filter_map(|(k, id)| Some((distancia(self.ficha(*id)?.posicion, q), *id, k)))
                .min()
                .map(|(.., k)| k)
            else {
                break;
            };
            lugares.insert(libres.remove(k), q);
        }
        Some(lugares)
    }
}
