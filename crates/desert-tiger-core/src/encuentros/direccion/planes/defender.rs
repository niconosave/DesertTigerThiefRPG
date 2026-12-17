//! Defender: combatir a los intrusos. En combate decide el repertorio de
//! combate; si no elige nada, cada uno va por el intruso más cercano.
use super::super::combate::Decision;
use super::super::*;
use super::Cambio;

impl Encuentro {
    pub(super) fn decidir_defender(
        &mut self,
        plan: &PlanLocal,
        disponibles: &[IdFicha],
        reservados: &mut BTreeSet<IdFicha>,
    ) -> Result<Decision, ErrorEncuentro> {
        Ok(match self.decidir_combate(plan, disponibles)? {
            Some(d) => d,
            None => self.decidir_generico(plan, disponibles, reservados),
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
