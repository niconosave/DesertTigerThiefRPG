//! Retirada: irse sin cumplir el propósito, con los caídos. Si llevan lo que
//! vinieron a buscar, la escolta lo rodea igual que al salir.
use super::super::combate::Decision;
use super::super::*;
use super::Rutas;

impl Encuentro {
    pub(super) fn decidir_retirada(
        &mut self,
        plan: &PlanLocal,
        disponibles: &[IdFicha],
        rutas: &Rutas,
        reservados: &mut BTreeSet<IdFicha>,
    ) -> Decision {
        self.decidir_salir(plan, disponibles, rutas, reservados)
    }
}
