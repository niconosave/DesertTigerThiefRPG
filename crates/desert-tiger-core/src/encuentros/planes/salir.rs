//! Salir: sacar lo que vinieron a buscar (el cautivo libre o el botín) por la
//! salida, con los caídos. Con rivales encima, la escolta lo rodea.
use super::super::combate::ALCANCE_CARGA;
use super::super::combate::Decision;
use super::super::*;
use super::{Cambio, Rutas};

impl Encuentro {
    pub(super) fn decidir_salir(
        &mut self,
        plan: &PlanLocal,
        disponibles: &[IdFicha],
        rutas: &Rutas,
        reservados: &mut BTreeSet<IdFicha>,
    ) -> Decision {
        match self.decidir_escolta(plan, disponibles) {
            Some(d) => d,
            None => self.decidir_generico(plan, disponibles, rutas, reservados),
        }
    }
    /// Quebrados o con el rival disperso, se retiran. Si lo que sacaban
    /// quedó en el suelo (cayó quien llevaba el botín), vuelven al plan con
    /// que lo fueron a buscar.
    pub(super) fn cambio_salir(&self, plan: &PlanLocal) -> Option<Cambio> {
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
            let anterior = match plan.origen {
                OrigenPlan::Cambio { desde, .. } | OrigenPlan::Eleccion { desde, .. } => self
                    .planes
                    .iter()
                    .find(|p| p.id == desde)
                    .map(|p| p.tipo)
                    .filter(|t| matches!(t, TipoPlan::Infiltrarse | TipoPlan::Asaltar)),
                OrigenPlan::Inicial => None,
            };
            return cambio(
                anterior.unwrap_or(TipoPlan::Asaltar),
                MotivoCambioPlan::ObjetivoPerdido,
            );
        }
        None
    }
    /// Liberado el cautivo con la alarma dada: hacerse fuertes con él o
    /// salir corriendo (una vez por plan). Rodeados: el rival está encima de
    /// lo que sacan y más cerca de la salida que ellos; abrirse paso
    /// peleando o seguir saliendo. Saliendo en silencio sin paso oculto
    /// (esperaron su oportunidad y no llegó): salir a la carrera o esperar
    /// otra vuelta.
    pub(super) fn oportunidad_salir(&self, plan: &PlanLocal) -> Option<(Situacion, Vec<Opcion>)> {
        if self.grupo_en_silencio()
            && plan.avance.mejor.is_some()
            && self.sin_paso_oculto(plan)
            && !plan.respondidas.contains(&Situacion::SinPasoOculto)
        {
            return Some((
                Situacion::SinPasoOculto,
                vec![Opcion::SeguirSaliendo, Opcion::Esperar],
            ));
        }
        if self.rescate && self.alarma && !plan.respondidas.contains(&Situacion::Liberado) {
            return Some((
                Situacion::Liberado,
                vec![Opcion::Defenderse, Opcion::SeguirSaliendo],
            ));
        }
        self.rodeados().then(|| {
            (
                Situacion::Rodeados,
                vec![Opcion::AbrirsePaso, Opcion::SeguirSaliendo],
            )
        })
    }
    /// Algún rival capaz a la vista está al alcance de una carga sobre lo
    /// que sacan y les gana el camino a la salida.
    fn rodeados(&self) -> bool {
        if !self.en_alerta(true) {
            return false;
        }
        let Some(protegido) = self.protegido().and_then(|(id, _)| self.ficha(id)) else {
            return false;
        };
        let p = protegido.posicion;
        self.rivales_observados(true).iter().any(|r| {
            distancia(r.posicion, p) <= u16::from(ALCANCE_CARGA)
                && distancia(r.posicion, self.entrada) < distancia(p, self.entrada)
        })
    }
}
