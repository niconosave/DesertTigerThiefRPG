//! Infiltrarse: llegar al objetivo y actuar sobre él sin ser visto. Las rutas
//! del grupo evitan lo que vigilarán los guardias (`mapa_rutas`).
use super::super::combate::Decision;
use super::super::*;
use super::{Cambio, Rutas};

impl Encuentro {
    pub(super) fn decidir_infiltrarse(
        &self,
        plan: &PlanLocal,
        disponibles: &[IdFicha],
        rutas: &Rutas,
        reservados: &mut BTreeSet<IdFicha>,
    ) -> Decision {
        self.decidir_generico(plan, disponibles, rutas, reservados)
    }
    /// Con lo buscado en mano, a la salida (en silencio, si nadie los vio).
    /// Descubiertos, el jugador decide cómo responder; si no, asaltan.
    pub(super) fn cambio_infiltrarse(&self, _plan: &PlanLocal) -> Option<Cambio> {
        if self.condicion_salida() {
            return Some(Cambio {
                hacia: TipoPlan::Salir,
                motivo: MotivoCambioPlan::ObjetivoEnMano,
                consignas: vec![],
                ofrecido: None,
            });
        }
        if self.temple(true).quebrado {
            return Some(Cambio {
                hacia: TipoPlan::Retirada,
                motivo: MotivoCambioPlan::Quiebre,
                consignas: vec![],
                ofrecido: None,
            });
        }
        self.alarma.then(|| Cambio {
            hacia: TipoPlan::Asaltar,
            motivo: MotivoCambioPlan::Descubiertos,
            consignas: vec![],
            ofrecido: Some((
                Situacion::Descubiertos,
                vec![Opcion::Defenderse, Opcion::PorElObjetivo, Opcion::Retirarse],
            )),
        })
    }
}
