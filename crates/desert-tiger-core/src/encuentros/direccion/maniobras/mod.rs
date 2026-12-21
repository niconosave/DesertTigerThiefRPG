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
    /// Menor es más urgente: una más urgente interrumpe a la vigente.
    pub(in crate::encuentros) urgencia: u8,
    pub(in crate::encuentros) conviene:
        fn(&Encuentro, &PlanLocal, &[IdFicha], &MapaPeligro) -> Result<Propuesta, String>,
}

/// El repertorio de combate, en orden de urgencia: se elige la más urgente
/// que conviene.
pub(in crate::encuentros) const REPERTORIO: [Maniobra; 6] = [
    Maniobra {
        tipo: TipoComportamiento::AlCaido,
        urgencia: 0,
        conviene: Encuentro::conviene_al_caido,
    },
    Maniobra {
        tipo: TipoComportamiento::PorElJefe,
        urgencia: 1,
        conviene: Encuentro::conviene_por_el_jefe,
    },
    Maniobra {
        tipo: TipoComportamiento::Perseguir,
        urgencia: 2,
        conviene: Encuentro::conviene_perseguir,
    },
    Maniobra {
        tipo: TipoComportamiento::Pelear,
        urgencia: 3,
        conviene: Encuentro::conviene_pelear,
    },
    Maniobra {
        tipo: TipoComportamiento::Juntos,
        urgencia: 4,
        conviene: Encuentro::conviene_juntos,
    },
    Maniobra {
        tipo: TipoComportamiento::Cargar,
        urgencia: 5,
        conviene: Encuentro::conviene_cargar,
    },
];

/// Urgencia de un comportamiento: la de su maniobra; Escoltar, como AlCaido.
pub(in crate::encuentros) fn urgencia(tipo: TipoComportamiento) -> u8 {
    if tipo == TipoComportamiento::Escoltar {
        return 0;
    }
    REPERTORIO
        .iter()
        .find(|m| m.tipo == tipo)
        .map_or(u8::MAX, |m| m.urgencia)
}

/// El repertorio que dejan el plan y sus consignas (solo las del grupo),
/// con la urgencia de cada maniobra, de la más urgente a la menos.
///
/// - Cargar y PorElJefe fuerzan su maniobra, con la urgencia de una orden.
/// - El plan Resistir deja AlCaido, Pelear y Juntos; el resto queda en guardia.
pub(in crate::encuentros) fn repertorio(plan: &PlanLocal) -> Vec<(u8, &'static Maniobra)> {
    let aliado = plan.tipo.del_grupo();
    let forzada = |tipo| {
        REPERTORIO
            .iter()
            .filter(|m| m.tipo == tipo)
            .map(|m| (0, m))
            .collect()
    };
    if aliado && plan.tiene(Consigna::Cargar) {
        return forzada(TipoComportamiento::Cargar);
    }
    if aliado && plan.tiene(Consigna::PorElJefe) {
        return forzada(TipoComportamiento::PorElJefe);
    }
    let resistir = plan.tipo == TipoPlan::Resistir;
    REPERTORIO
        .iter()
        .filter(|m| {
            !resistir
                || matches!(
                    m.tipo,
                    TipoComportamiento::AlCaido
                        | TipoComportamiento::Pelear
                        | TipoComportamiento::Juntos
                )
        })
        .map(|m| (m.urgencia, m))
        .collect()
}

impl Encuentro {
    /// La elección uniforme: cada maniobra del repertorio del plan responde
    /// `conviene`, de la más urgente a la menos, y se elige la primera que
    /// conviene, con su urgencia. Devuelve también lo evaluado, para la
    /// traza.
    pub(in crate::encuentros) fn elegir_maniobra(
        &self,
        plan: &PlanLocal,
        disponibles: &[IdFicha],
        mapa: &MapaPeligro,
    ) -> (Vec<Evaluacion>, Option<(u8, Propuesta)>) {
        let mut evaluados = vec![];
        for (urgencia, m) in repertorio(plan) {
            match (m.conviene)(self, plan, disponibles, mapa) {
                Ok(p) => {
                    evaluados.push((m.tipo, Ok(p.motivo)));
                    return (evaluados, Some((urgencia, p)));
                }
                Err(razon) => evaluados.push((m.tipo, Err(razon))),
            }
        }
        (evaluados, None)
    }
}
