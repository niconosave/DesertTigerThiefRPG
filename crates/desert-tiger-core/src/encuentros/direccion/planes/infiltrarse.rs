//! Infiltrarse: llegar al objetivo y actuar sobre él sin ser visto. Las rutas
//! del grupo evitan lo que vigilarán los guardias (`mapa_rutas`). Si no hay
//! paso oculto (ver `sigilo`), el jugador decide; formar línea y cargar es
//! arrimarse como en `Emboscar`.
use super::super::combate::{Decision, Efecto};
use super::super::*;
use super::Cambio;

impl Encuentro {
    pub(super) fn decidir_infiltrarse(
        &self,
        plan: &PlanLocal,
        disponibles: &[IdFicha],
        reservados: &mut BTreeSet<IdFicha>,
    ) -> Decision {
        if plan.tiene(Consigna::Arrimarse) {
            let puesto = self.lugar_para_cargar(plan, disponibles);
            return Decision {
                tipo: TipoComportamiento::Acechar,
                papeles: Self::al_puesto(puesto, disponibles),
                inicio: None,
                efectos: vec![Efecto::Puesto(plan.id, puesto)],
            };
        }
        self.decidir_generico(plan, disponibles, reservados)
    }
    /// Con lo buscado en mano, a la salida (en silencio, si nadie los vio).
    /// Descubiertos, o sin paso oculto, el jugador decide cómo responder.
    pub(super) fn cambio_infiltrarse(&self, plan: &PlanLocal) -> Option<Cambio> {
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
        if plan.tiene(Consigna::Arrimarse) {
            return self.cambio_arrimarse(plan);
        }
        if self.alarma {
            return Some(Cambio {
                hacia: TipoPlan::Asaltar,
                motivo: MotivoCambioPlan::Descubiertos,
                consignas: vec![],
                ofrecido: Some((
                    Situacion::Descubiertos,
                    vec![Opcion::Defenderse, Opcion::PorElObjetivo, Opcion::Retirarse],
                )),
            });
        }
        self.sin_paso_oculto(plan).then(|| self.ofrecer_sin_paso())
    }
}
