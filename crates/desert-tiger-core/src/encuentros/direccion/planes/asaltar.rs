//! Asaltar: llegar al objetivo abiertamente, combatiendo a quien se
//! interponga. En combate, el repertorio de combate decide cuándo cerrarse,
//! cargar o ir por un caído; fuera de combate, el plan explora y actúa sobre
//! el objetivo.
use super::super::combate::Decision;
use super::super::*;
use super::Cambio;

/// Pulsos sin que nadie venga para dejar de resistir.
const PLAZO_RESISTIR: u16 = 6;

impl Encuentro {
    pub(super) fn decidir_asaltar(
        &self,
        plan: &PlanLocal,
        disponibles: &[IdFicha],
        reservados: &mut BTreeSet<IdFicha>,
        caida: Option<bool>,
    ) -> Result<Decision, ErrorEncuentro> {
        // Por el objetivo, no se detienen a combatir: van a buscarlo y solo
        // pelean con quien les quede pegado.
        if plan.tiene(Consigna::AlObjetivo) {
            return Ok(self.decidir_generico(plan, disponibles, reservados));
        }
        Ok(match caida {
            Some(caida) => self.decidir_combate(plan, disponibles, caida)?,
            None => self.decidir_generico(plan, disponibles, reservados),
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
    /// Resistir es esperar a que vengan. Si en `PLAZO_RESISTIR` pulsos el
    /// grupo no lee a nadie viniendo ni peleando, algo pasó (no los oyeron,
    /// o ya no queda quién venga): dejan de resistir y el plan vuelve a ir
    /// por lo suyo. Lo decide el plan con lo que el grupo ve, no con el
    /// estado interno del rival.
    ///
    /// Además, Asaltar mide su quietud (`mejor`, `quietos`): está quieto
    /// si nadie hace nada: el grupo no se mueve ni se acerca al rival más
    /// cercano que conoce, nadie viene y no hay contacto. Sin rivales
    /// conocidos no hay contra quién estar quieto.
    pub(crate) fn medir_asaltar(&mut self, antes: &[Ficha]) {
        let se_movio =
            self.fichas.iter().zip(antes).any(|(a, b)| {
                a.id == b.id && a.aliado && a.puede_actuar() && a.posicion != b.posicion
            });
        let Some((id, resistir)) = self
            .plan_activo(true)
            .filter(|p| p.tipo == TipoPlan::Asaltar)
            .map(|p| (p.id, p.tiene(Consigna::Resistir)))
        else {
            return;
        };
        let cercania = self
            .direccion
            .lectura
            .cercania
            .map(|c| c.min(u32::from(u16::MAX)) as u16);
        let contacto = self.grupo_en_contacto();
        let viene = self.fichas.iter().any(|r| {
            !r.aliado
                && self
                    .lectura_de(r.id)
                    .is_some_and(|(l, _)| matches!(l, Lectura::Viene | Lectura::Pelea))
        });
        let Some(p) = self.direccion.planes.iter_mut().find(|p| p.id == id) else {
            return;
        };
        let a = &mut p.avance;
        match cercania {
            None => {
                a.mejor = None;
                a.quietos = 0;
            }
            Some(c) => {
                let avanza = contacto || viene || a.mejor.is_some_and(|m| c < m);
                if avanza || a.mejor.is_none() {
                    a.mejor = Some(c);
                    a.quietos = 0;
                } else if se_movio {
                    a.quietos = 0;
                } else {
                    a.quietos = a.quietos.saturating_add(1);
                }
                if avanza {
                    a.esperas = 0;
                }
            }
        }
        if !resistir {
            return;
        }
        p.avance.sin_venir = if viene {
            0
        } else {
            p.avance.sin_venir.saturating_add(1)
        };
        if p.avance.sin_venir >= PLAZO_RESISTIR {
            p.avance.sin_venir = 0;
            p.consignas.retain(|c| *c != Consigna::Resistir);
        }
    }
    /// Nadie acorta la distancia: cargar, retirarse o esperar. Si ya
    /// esperaron y nada cambió, esperar otra vez no cambia nada: solo
    /// quedan cargar (por defecto) o retirarse.
    pub(super) fn oportunidad_asaltar(&self) -> Option<(Situacion, Vec<Opcion>)> {
        self.inactividad().then(|| {
            let esperaron = self.plan_activo(true).is_some_and(|p| p.avance.esperas > 0);
            let opciones = if esperaron {
                vec![Opcion::Cargar, Opcion::Retirarse]
            } else {
                vec![Opcion::Cargar, Opcion::Retirarse, Opcion::Esperar]
            };
            (Situacion::Inactividad, opciones)
        })
    }
}
