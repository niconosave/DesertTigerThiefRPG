//! Emboscar: entrar en silencio para matar a alguien. El grupo no va directo
//! al objetivo: primero se acerca a un mirador desde donde lo ve, lejos de
//! la vista de los guardias, y ahí el jugador decide:
//!
//! - **Escabullirse** hasta el objetivo, todos juntos, y atacarlo. Si llegan
//!   sin ser vistos, lo eliminan rápido; si los descubren en el camino,
//!   quedan rodeados. Es una consigna dentro del plan: siguen emboscando.
//! - **Formar línea y cargar** contra el enemigo más cercano, contra todos
//!   juntos pero con la sorpresa. Es otra consigna dentro del plan: la línea
//!   se arrima sin ser vista hasta dos casillas de él, los primeros esperan
//!   a los demás, y recién ahí carga (pasa a asaltar con la orden de cargar).
//!   Si los ven antes, cargan desde donde estén.
//!
//! El mirador sale del mapa. Tiene que ser una casilla a la que el grupo
//! llega sin ser visto, donde puede esperar sin que lo vean y con lugar para
//! todos. Entre esas se prefiere, en orden: que se vea al objetivo, que
//! quede fuera del alcance de la vista de cada guardia, que el camino derecho
//! hasta el objetivo cruce lo menos posible lo que vigilan (a su espalda o a
//! un costado) y que esté más cerca del objetivo. Si el lugar no ofrece nada
//! mejor, se conforman con menos.
use super::super::combate::Decision;
use super::super::vigilancia::{ALCANCE_VISTA, COSTO_VISTO, linea};
use super::super::*;
use super::{Cambio, Rutas};

/// Cuánto se aleja del mirador el lugar de cada uno: el grupo espera junto.
const RADIO_PUESTO: u16 = 2;

impl Encuentro {
    pub(super) fn decidir_emboscar(
        &mut self,
        plan: &PlanLocal,
        disponibles: &[IdFicha],
        rutas: &Rutas,
        reservados: &mut BTreeSet<IdFicha>,
    ) -> Decision {
        // Hasta ver al objetivo no hay mirador que buscar: exploran. Una vez
        // elegido el mirador, saben dónde está aunque lo pierdan de vista.
        if plan.puesto.is_none() && !plan.tiene(Consigna::Escabullirse) && !self.objetivo_conocido()
        {
            return self.decidir_generico(plan, disponibles, rutas, reservados);
        }
        let papeles = if plan.tiene(Consigna::Escabullirse) {
            self.acecho(disponibles)
        } else if plan.tiene(Consigna::Arrimarse) {
            self.arrimarse(disponibles)
        } else {
            self.ir_al_mirador(plan, disponibles, rutas)
        };
        Decision {
            tipo: TipoComportamiento::Acechar,
            papeles,
            inicio: None,
        }
    }

    /// Cada uno a su lugar junto al mirador. El mirador se conserva mientras
    /// siga a salvo y con lugar para todos.
    fn ir_al_mirador(
        &mut self,
        plan: &PlanLocal,
        disponibles: &[IdFicha],
        rutas: &Rutas,
    ) -> BTreeMap<IdFicha, Papel> {
        let vigente = plan
            .puesto
            .filter(|p| self.lugares_en_el_mirador(*p, disponibles).is_some());
        let puesto = vigente.or_else(|| self.mirador(disponibles, rutas));
        if let Some(p) = self.planes.iter_mut().find(|p| p.id == plan.id) {
            p.puesto = puesto;
        }
        let lugares = puesto
            .and_then(|p| self.lugares_en_el_mirador(p, disponibles))
            .unwrap_or_default();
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

    /// Escabulléndose: cada uno a una casilla junto al objetivo, por donde
    /// no lo vean, para atacarlo al llegar.
    fn acecho(&self, disponibles: &[IdFicha]) -> BTreeMap<IdFicha, Papel> {
        let Some(objetivo) = self.objetivo.and_then(|id| self.ficha(id)) else {
            return disponibles.iter().map(|id| (*id, Papel::Espera)).collect();
        };
        let blanco = objetivo.id;
        let lugares = self
            .lugares_alrededor(objetivo.posicion, disponibles, |_| true)
            .unwrap_or_default();
        disponibles
            .iter()
            .map(|id| {
                let papel = lugares.get(id).map_or(Papel::Espera, |q| Papel::Acecho {
                    blanco,
                    casilla: *q,
                });
                (*id, papel)
            })
            .collect()
    }

    /// Arrimándose: cada uno a una casilla a dos pasos del enemigo más
    /// cercano, sin ser visto. Quien llega espera ahí a los demás.
    fn arrimarse(&self, disponibles: &[IdFicha]) -> BTreeMap<IdFicha, Papel> {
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
        let a_salvo = |q: Posicion| !self.vigilancia_prevista.iter().any(|v| v.contains(&q));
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
    fn por_cercania(&self, miembros: &[IdFicha]) -> Vec<Posicion> {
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

    /// Con el objetivo muerto, a la salida; quebrados, se retiran.
    /// Escabulléndose, la alarma los lanza sobre el objetivo. Si no, al ser
    /// descubiertos o al llegar al mirador, el jugador decide.
    pub(super) fn cambio_emboscar(&self, plan: &PlanLocal) -> Option<Cambio> {
        let cambio = |hacia, motivo, ofrecido| {
            Some(Cambio {
                hacia,
                motivo,
                consignas: vec![],
                ofrecido,
            })
        };
        if self.condicion_salida() {
            return cambio(TipoPlan::Salir, MotivoCambioPlan::ObjetivoEnMano, None);
        }
        if self.temple(true).quebrado {
            return cambio(TipoPlan::Retirada, MotivoCambioPlan::Quiebre, None);
        }
        // Escabulléndose ya decidieron: al sonar la alarma, cada uno se
        // lanza sobre el objetivo.
        if plan.tiene(Consigna::Escabullirse) {
            return self.alarma.then(|| Cambio {
                hacia: TipoPlan::Asaltar,
                motivo: MotivoCambioPlan::Descubiertos,
                ofrecido: None,
                consignas: vec![Consigna::PorElJefe],
            });
        }
        // Arrimándose ya decidieron cargar: cargan al llegar cerca o en
        // cuanto los vean.
        if plan.tiene(Consigna::Arrimarse) {
            let motivo = if self.alarma {
                MotivoCambioPlan::Descubiertos
            } else if self.arrimados(plan) {
                MotivoCambioPlan::Arrimados
            } else {
                return None;
            };
            return Some(Cambio {
                hacia: TipoPlan::Asaltar,
                motivo,
                ofrecido: None,
                consignas: vec![Consigna::Cargar],
            });
        }
        if self.alarma {
            return cambio(
                TipoPlan::Asaltar,
                MotivoCambioPlan::Descubiertos,
                Some((
                    Situacion::Descubiertos,
                    vec![Opcion::Defenderse, Opcion::PorElObjetivo, Opcion::Retirarse],
                )),
            );
        }
        if self.en_el_mirador(plan) {
            return cambio(
                TipoPlan::Asaltar,
                MotivoCambioPlan::EnPosicion,
                Some((
                    Situacion::EnPosicion,
                    vec![Opcion::Escabullirse, Opcion::Cargar],
                )),
            );
        }
        None
    }

    /// Todos los que pueden actuar están juntos en el mirador: a no más de
    /// `RADIO_PUESTO` de él y donde nadie vigilará. Cuál casilla ocupa cada
    /// uno no importa: en un pasillo, el último no siempre llega a la suya.
    fn en_el_mirador(&self, plan: &PlanLocal) -> bool {
        let miembros: Vec<IdFicha> = plan
            .participantes
            .iter()
            .copied()
            .filter(|id| self.ficha(*id).is_some_and(|f| f.puede_actuar()))
            .collect();
        let Some(puesto) = plan
            .puesto
            .filter(|p| self.lugares_en_el_mirador(*p, &miembros).is_some())
        else {
            return false;
        };
        !miembros.is_empty()
            && miembros.iter().all(|id| {
                self.ficha(*id).is_some_and(|f| {
                    distancia(f.posicion, puesto) <= RADIO_PUESTO
                        && !self
                            .vigilancia_prevista
                            .iter()
                            .any(|v| v.contains(&f.posicion))
                })
            })
    }

    /// El mejor mirador al alcance del grupo, si hay alguno. Ver la
    /// cabecera del módulo.
    fn mirador(&self, miembros: &[IdFicha], rutas: &Rutas) -> Option<Posicion> {
        let objetivo = self.ficha(self.objetivo?)?;
        let lider = self
            .lider(true)
            .filter(|l| miembros.contains(l))
            .or_else(|| miembros.first().copied())?;
        let guardias: Vec<Posicion> = self
            .fichas
            .iter()
            .filter(|r| !r.aliado && r.puede_actuar() && self.ficha_observable(r))
            .map(|r| r.posicion)
            .collect();
        let vigiladas = self
            .vigilancia_prevista
            .first()
            .cloned()
            .unwrap_or_default();
        rutas
            .get(&lider)?
            .iter()
            .filter(|(_, (coste, _))| *coste < COSTO_VISTO)
            .filter_map(|(q, (coste, _))| {
                self.lugares_en_el_mirador(*q, miembros)?;
                let sin_vista =
                    q.z != objetivo.posicion.z || !self.linea_libre(*q, objetivo.posicion);
                let al_alcance = guardias.iter().any(|g| distancia(*q, *g) <= ALCANCE_VISTA);
                // Cuánto del camino derecho hasta el objetivo está a la vista
                // de algún guardia: desde la espalda o un costado, poco.
                let expuesto = linea(*q, objetivo.posicion)
                    .iter()
                    .filter(|c| vigiladas.contains(c))
                    .count();
                Some((
                    (
                        sin_vista,
                        al_alcance,
                        expuesto,
                        distancia(*q, objetivo.posicion),
                        *coste,
                    ),
                    *q,
                ))
            })
            .min()
            .map(|(_, q)| q)
    }

    /// Dónde espera cada uno junto al mirador: casillas cercanas que nadie
    /// vigilará, sin rivales encima. `None` si no hay lugar para todos.
    fn lugares_en_el_mirador(
        &self,
        mirador: Posicion,
        miembros: &[IdFicha],
    ) -> Option<BTreeMap<IdFicha, Posicion>> {
        let a_salvo = |q: Posicion| !self.vigilancia_prevista.iter().any(|v| v.contains(&q));
        if !a_salvo(mirador) || !self.transitable(mirador) {
            return None;
        }
        self.lugares_alrededor(mirador, miembros, a_salvo)
    }

    /// Un lugar para cada miembro alrededor de `centro`, de lo más cercano a
    /// lo más lejano (hasta `RADIO_PUESTO`), en casillas transitables que
    /// cumplen `admite` y sin rivales encima. El más cercano a cada casilla
    /// la toma. `None` si no hay lugar para todos.
    fn lugares_alrededor(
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
