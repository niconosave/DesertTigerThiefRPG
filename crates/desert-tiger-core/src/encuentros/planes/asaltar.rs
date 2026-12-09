//! Asaltar: llegar al objetivo abiertamente, combatiendo a quien se
//! interponga. En combate, el repertorio de combate decide cuándo cerrarse,
//! cargar o ir por un caído; fuera de combate, el plan explora y actúa sobre
//! el objetivo.
use super::super::combate::Decision;
use super::super::*;
use super::{Cambio, Rutas};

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
