//! Asaltar: llegar al objetivo abiertamente, combatiendo a quien se
//! interponga. En combate, el repertorio de combate decide cuándo cerrarse,
//! cargar o ir por un caído; fuera de combate, el plan explora y actúa sobre
//! el objetivo.
use super::super::combate::Decision;
use super::super::*;
use super::{Cambio, Rutas};

/// Pulsos sin que nadie venga para dejar de resistir.
const PLAZO_RESISTIR: u16 = 6;

impl Encuentro {
    pub(super) fn decidir_asaltar(
        &mut self,
        plan: &PlanLocal,
        disponibles: &[IdFicha],
        rutas: &Rutas,
        reservados: &mut BTreeSet<IdFicha>,
    ) -> Result<Decision, ErrorEncuentro> {
        // Por el objetivo, no se detienen a combatir: van a buscarlo y solo
        // pelean con quien les quede pegado.
        if plan.tiene(Consigna::AlObjetivo) {
            return Ok(self.decidir_generico(plan, disponibles, rutas, reservados));
        }
        Ok(match self.decidir_combate(plan, disponibles, rutas)? {
            Some(d) => d,
            None => self.decidir_generico(plan, disponibles, rutas, reservados),
        })
    }
    /// Quebrado el grupo o dispersado el rival, se retiran. Con lo buscado
    /// en mano, salen; si el jugador mandó abrirse paso, cuando ya nadie les
    /// cierra el camino.
    pub(super) fn cambio_asaltar(&self, plan: &PlanLocal) -> Option<Cambio> {
        let cambio = |hacia, motivo| {
            Some(Cambio {
                hacia,
                motivo,
                consignas: vec![],
                ofrecido: None,
            })
        };
        if self.temple(true).quebrado {
            return cambio(TipoPlan::Retirada, MotivoCambioPlan::Quiebre);
        }
        if self.rival_disperso {
            return cambio(TipoPlan::Retirada, MotivoCambioPlan::RivalDisperso);
        }
        if !self.condicion_salida() {
            return None;
        }
        if !plan.tiene(Consigna::AbrirsePaso) {
            return cambio(TipoPlan::Salir, MotivoCambioPlan::ObjetivoEnMano);
        }
        let pelea = !self.rivales_observados(true).is_empty() && !self.temple(false).quebrado;
        (!pelea).then_some(Cambio {
            hacia: TipoPlan::Salir,
            motivo: MotivoCambioPlan::CaminoLibre,
            consignas: vec![],
            ofrecido: None,
        })
    }
    /// Resistir es esperar a que vengan. Si en `PLAZO_RESISTIR` pulsos el
    /// grupo no lee a nadie viniendo ni peleando, algo pasó (no los oyeron,
    /// o ya no queda quién venga): dejan de resistir y el plan vuelve a ir
    /// por lo suyo. Lo decide el plan con lo que el grupo ve, no con el
    /// estado interno del rival.
    pub(crate) fn medir_resistir(&mut self) {
        let Some(id) = self
            .plan_activo(true)
            .filter(|p| p.tipo == TipoPlan::Asaltar && p.tiene(Consigna::Resistir))
            .map(|p| p.id)
        else {
            return;
        };
        let viene = self.fichas.iter().any(|r| {
            !r.aliado
                && self
                    .lectura_de(r.id)
                    .is_some_and(|(l, _)| matches!(l, Lectura::Viene | Lectura::Pelea))
        });
        let Some(p) = self.planes.iter_mut().find(|p| p.id == id) else {
            return;
        };
        p.avance.sin_venir = if viene {
            0
        } else {
            p.avance.sin_venir.saturating_add(1)
        };
        if p.avance.sin_venir >= PLAZO_RESISTIR {
            p.avance.sin_venir = 0;
            p.consignas.retain(|c| *c != Consigna::Resistir);
        }
    }
    /// Nadie acorta la distancia: cargar, retirarse o esperar.
    pub(super) fn oportunidad_asaltar(&self) -> Option<(Situacion, Vec<Opcion>)> {
        self.inactividad().then(|| {
            (
                Situacion::Inactividad,
                vec![Opcion::Cargar, Opcion::Retirarse, Opcion::Esperar],
            )
        })
    }
}
