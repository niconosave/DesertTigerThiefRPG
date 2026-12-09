//! Defender: combatir a los intrusos. En el perfil táctico, el repertorio de
//! combate decide; fuera de él, cada uno va por el intruso más cercano.
use super::super::combate::Decision;
use super::super::*;
use super::{Cambio, Rutas};

impl Encuentro {
    pub(super) fn decidir_defender(
        &mut self,
        plan: &PlanLocal,
        disponibles: &[IdFicha],
        rutas: &Rutas,
        reservados: &mut BTreeSet<IdFicha>,
    ) -> Result<Decision, ErrorEncuentro> {
        Ok(match self.decidir_combate(plan, disponibles, rutas)? {
            Some(d) => d,
            None => self.decidir_generico(plan, disponibles, rutas, reservados),
        })
    }
    pub(super) fn cambio_defender(&self) -> Option<Cambio> {
        self.temple(false).quebrado.then_some(Cambio {
            hacia: TipoPlan::Huir,
            motivo: MotivoCambioPlan::Quiebre,
            consignas: vec![],
            ofrecido: None,
        })
    }
}
