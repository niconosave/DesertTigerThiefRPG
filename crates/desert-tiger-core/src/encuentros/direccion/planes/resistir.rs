//! Resistir: hacerse fuertes en un lugar fácil de defender y pelear con los
//! que vengan. Decide como Asaltar, pero en combate usa solo una parte del
//! repertorio (`maniobras`) y fuera de combate cada uno espera en su lugar en
//! vez de explorar. Termina cuando no queda de quién
//! defenderse, y el grupo pasa a asaltar.
use super::super::*;
use super::Cambio;

/// Pulsos sin que nadie venga para dejar de resistir.
const PLAZO_RESISTIR: u16 = 6;

impl Encuentro {
    /// Resistir es esperar a que vengan. Si el rival se quiebra, o si en
    /// `PLAZO_RESISTIR` pulsos el grupo no lee a nadie viniendo ni peleando
    /// (no los oyeron, o ya no queda quién venga), pasan a asaltar. Lo decide
    /// el plan con lo que el grupo ve, no con el estado interno del rival.
    pub(super) fn cambio_resistir(&self, plan: &PlanLocal) -> Option<Cambio> {
        if let Some(cambio) = self.cambio_abierto(plan) {
            return Some(cambio);
        }
        let motivo = if self.hay_combate(true) && self.temple(false).quebrado {
            MotivoCambioPlan::RivalQuebrado
        } else if plan.avance.sin_venir >= PLAZO_RESISTIR {
            MotivoCambioPlan::NadieViene
        } else {
            return None;
        };
        Some(Cambio {
            hacia: TipoPlan::Asaltar,
            motivo,
            consignas: vec![],
            ofrecido: None,
        })
    }
}
