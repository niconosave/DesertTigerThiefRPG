//! Huir: tras el quiebre, cada defensor escapa del tablero.
use super::super::combate::{Decision, Efecto};
use super::super::*;

impl Encuentro {
    pub(super) fn decidir_huir(&self, plan: &PlanLocal, disponibles: &[IdFicha]) -> Decision {
        let mut efectos = vec![];
        if self
            .instancia_vigente(plan.id)
            .is_none_or(|b| b.tipo != TipoComportamiento::Huir)
        {
            efectos.push(Efecto::Traza(Traza::Decision {
                aliado: plan.tipo.del_grupo(),
                momento: "bando quebrado".into(),
                vigente: None,
                evaluados: vec![],
                elegido: TipoComportamiento::Huir,
                nuevo: true,
            }));
        }
        Decision {
            tipo: TipoComportamiento::Huir,
            papeles: disponibles.iter().map(|&id| (id, Papel::Huida)).collect(),
            inicio: None,
            efectos,
        }
    }
}
