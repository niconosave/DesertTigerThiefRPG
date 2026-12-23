//! Asaltar: llegar al objetivo abiertamente, combatiendo a quien se
//! interponga. En combate, el repertorio de combate decide cuándo cerrarse,
//! cargar o ir por un caído; fuera de combate, el plan explora y actúa sobre
//! el objetivo. Sus cambios y su oportunidad son los de los planes abiertos.
use super::super::combate::Decision;
use super::super::*;

impl Encuentro {
    pub(super) fn decidir_asaltar(
        &self,
        plan: &PlanLocal,
        disponibles: &[IdFicha],
        reservados: &mut BTreeSet<IdFicha>,
        caida: Option<bool>,
    ) -> Result<Decision, ErrorEncuentro> {
        Ok(match caida {
            // Sin maniobra y sin necesidad de pelear (4.9), el plan sigue con
            // lo suyo: ir al objetivo o salir.
            Some(caida) => {
                let combate = self.decidir_combate(plan, disponibles, caida)?;
                if combate.tipo == TipoComportamiento::Combatir
                    && self.sin_necesidad_de_pelear(plan).is_some()
                {
                    let mut generico = self.decidir_generico(plan, disponibles, reservados);
                    generico.efectos.extend(combate.efectos);
                    generico
                } else {
                    combate
                }
            }
            None => self.decidir_generico(plan, disponibles, reservados),
        })
    }
}
