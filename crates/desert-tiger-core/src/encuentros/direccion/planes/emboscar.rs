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
use super::super::combate::{Decision, Efecto};
use super::super::vigilancia::{ALCANCE_VISTA, COSTO_VISTO, linea};
use super::super::*;
use super::Cambio;
use super::sigilo::RADIO_PUESTO;

impl Encuentro {
    pub(super) fn decidir_emboscar(
        &self,
        plan: &PlanLocal,
        disponibles: &[IdFicha],
        reservados: &mut BTreeSet<IdFicha>,
    ) -> Decision {
        // Hasta ver al objetivo no hay mirador que buscar: exploran. Una vez
        // elegido el mirador, saben dónde está aunque lo pierdan de vista.
        if plan.puesto.is_none() && !plan.tiene(Consigna::Escabullirse) && !self.objetivo_conocido()
        {
            return self.decidir_generico(plan, disponibles, reservados);
        }
        let mut efectos = vec![];
        let papeles = if plan.tiene(Consigna::Escabullirse) {
            self.acecho(disponibles)
        } else if plan.tiene(Consigna::Arrimarse) {
            let (centro, papeles) = self.arrimarse(disponibles);
            efectos.push(Efecto::Puesto(plan.id, centro));
            papeles
        } else {
            let (puesto, papeles) = self.ir_al_mirador(plan, disponibles);
            efectos.push(Efecto::Puesto(plan.id, puesto));
            papeles
        };
        Decision {
            tipo: TipoComportamiento::Acechar,
            papeles,
            inicio: None,
            efectos,
        }
    }

    /// Todos al mirador, a esperar en las casillas de alrededor que nadie
    /// vigilará (cuál toma cada uno lo reparte el reparto). El mirador se
    /// conserva mientras siga a salvo y con lugar para todos.
    fn ir_al_mirador(
        &self,
        plan: &PlanLocal,
        disponibles: &[IdFicha],
    ) -> (Option<Posicion>, BTreeMap<IdFicha, Papel>) {
        let vigente = plan
            .puesto
            .filter(|p| self.hay_lugar_en_el_mirador(*p, disponibles));
        let puesto = vigente.or_else(|| self.mirador(disponibles));
        let papeles = disponibles
            .iter()
            .map(|id| {
                let papel = puesto.map_or(Papel::Espera, |centro| Papel::Apostado {
                    centro,
                    borde: false,
                    a_salvo: true,
                });
                (*id, papel)
            })
            .collect();
        (puesto, papeles)
    }

    /// Escabulléndose: todos hacia el objetivo, por donde no los vean, para
    /// atacarlo al llegar.
    fn acecho(&self, disponibles: &[IdFicha]) -> BTreeMap<IdFicha, Papel> {
        let papel = self
            .objetivo
            .and_then(|id| self.ficha(id))
            .map_or(Papel::Espera, |o| Papel::Acecho { blanco: o.id });
        disponibles.iter().map(|id| (*id, papel)).collect()
    }

    /// Con el objetivo muerto, a la salida; quebrados, se retiran.
    /// Escabulléndose, la alarma los lanza sobre el objetivo. Si no, al ser
    /// descubiertos, al llegar al mirador o si no hay paso oculto (ver
    /// `sigilo`), el jugador decide.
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
            if self.alarma {
                return Some(Cambio {
                    hacia: TipoPlan::Asaltar,
                    motivo: MotivoCambioPlan::Descubiertos,
                    ofrecido: None,
                    consignas: vec![Consigna::PorElJefe],
                });
            }
            return self.sin_paso_oculto(plan).then(|| self.ofrecer_sin_paso());
        }
        if plan.tiene(Consigna::Arrimarse) {
            return self.cambio_arrimarse(plan);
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
        self.sin_paso_oculto(plan).then(|| self.ofrecer_sin_paso())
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
            .filter(|p| self.hay_lugar_en_el_mirador(*p, &miembros))
        else {
            return false;
        };
        !miembros.is_empty()
            && miembros.iter().all(|id| {
                self.ficha(*id).is_some_and(|f| {
                    distancia(f.posicion, puesto) <= RADIO_PUESTO && self.a_salvo(f.posicion)
                })
            })
    }

    /// El mejor mirador al alcance del grupo, si hay alguno. Ver la
    /// cabecera del módulo.
    fn mirador(&self, miembros: &[IdFicha]) -> Option<Posicion> {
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
        self.mapa_rutas(self.fichas.iter().position(|f| f.id == lider)?)
            .iter()
            .filter(|(_, (coste, _))| *coste < COSTO_VISTO)
            .filter_map(|(q, (coste, _))| {
                if !self.hay_lugar_en_el_mirador(*q, miembros) {
                    return None;
                }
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

    /// Si junto al mirador hay casillas que nadie vigilará para todos.
    fn hay_lugar_en_el_mirador(&self, mirador: Posicion, miembros: &[IdFicha]) -> bool {
        self.a_salvo(mirador)
            && self.transitable(mirador)
            && self.casillas_apostado(mirador, false, true).len() >= miembros.len()
    }
}
