//! Por el objetivo: ir derecho por lo que vinieron a buscar en un robo o un
//! rescate. No se detienen a combatir: solo pelean con quien les quede
//! pegado. Sus cambios y su oportunidad son los de los planes abiertos.
use super::super::combate::Decision;
use super::super::*;

impl Encuentro {
    pub(super) fn decidir_por_el_objetivo(
        &self,
        plan: &PlanLocal,
        disponibles: &[IdFicha],
        reservados: &mut BTreeSet<IdFicha>,
    ) -> Decision {
        self.decidir_generico(plan, disponibles, reservados)
    }
}
