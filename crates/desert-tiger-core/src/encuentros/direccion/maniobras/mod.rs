//! Las maniobras del repertorio de combate, una por archivo (PLAN-2026-090,
//! 6.3). Cada una responde `conviene_*`: si conviene ahora, con su motivo y
//! los papeles de sus participantes, o por qué no.
use super::*;

mod al_caido;
mod cargar;
mod escoltar;
mod juntos;
mod pelear;
mod perseguir;
mod por_el_jefe;

/// La forma común de una maniobra del repertorio: su tipo y `conviene`,
/// que dice si conviene ahora (con su motivo y los papeles) o por qué no.
pub(in crate::encuentros) struct Maniobra {
    pub(in crate::encuentros) tipo: TipoComportamiento,
    pub(in crate::encuentros) conviene:
        fn(&Encuentro, &PlanLocal, &[IdFicha], &MapaPeligro) -> Result<Propuesta, String>,
}

/// El repertorio de combate, en orden de urgencia: se elige la primera que
/// conviene.
pub(in crate::encuentros) const REPERTORIO: [Maniobra; 6] = [
    Maniobra {
        tipo: TipoComportamiento::AlCaido,
        conviene: Encuentro::conviene_al_caido,
    },
    Maniobra {
        tipo: TipoComportamiento::PorElJefe,
        conviene: Encuentro::conviene_por_el_jefe,
    },
    Maniobra {
        tipo: TipoComportamiento::Perseguir,
        conviene: Encuentro::conviene_perseguir,
    },
    Maniobra {
        tipo: TipoComportamiento::Pelear,
        conviene: Encuentro::conviene_pelear,
    },
    Maniobra {
        tipo: TipoComportamiento::Juntos,
        conviene: Encuentro::conviene_juntos,
    },
    Maniobra {
        tipo: TipoComportamiento::Cargar,
        conviene: Encuentro::conviene_cargar,
    },
];
