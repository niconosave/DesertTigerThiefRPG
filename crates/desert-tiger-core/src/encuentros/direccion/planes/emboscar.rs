//! Emboscar: entrar en silencio para matar a alguien. El grupo no va directo
//! al objetivo: primero se acerca a un mirador desde donde lo ve, lejos de
//! la vista de los guardias, y ahí el jugador decide:
//!
//! - **Escabullirse** hasta el objetivo, todos juntos, y atacarlo. Si llegan
//!   sin ser vistos, lo eliminan rápido; si los descubren en el camino,
//!   quedan rodeados. Es una consigna dentro del plan: siguen emboscando.
//! - **Formar línea y cargar** contra el enemigo más cercano, contra todos
//!   juntos pero con la sorpresa. Es otra consigna dentro del plan: van sin
//!   ser vistos al lugar para cargar (ver `sigilo`), los primeros esperan a
//!   los demás, y recién ahí cargan (pasan a asaltar con la orden de cargar).
//!   Si los ven antes, cargan desde donde estén.
//!
//! El mirador sale del mapa. Tiene que ser una casilla a la que el grupo
//! llega sin ser visto, donde puede esperar sin que lo vean y con lugar para
//! todos. Entre esas se prefiere, en orden: que se vea al objetivo, que
//! quede fuera del alcance de la vista de cada guardia, que el camino derecho
//! hasta el objetivo cruce lo menos posible lo que vigilan (a su espalda o a
//! un costado) y que esté más cerca del objetivo. Si el lugar no ofrece nada
//! mejor, se conforman con menos.
use super::super::combate::{Decision, Efecto};
use super::super::vigilancia::{ALCANCE_VISTA, COSTO_VISTO, linea};
use super::super::*;
use super::Cambio;

impl Encuentro {
    pub(super) fn decidir_emboscar(
        &self,
        plan: &PlanLocal,
        disponibles: &[IdFicha],
        reservados: &mut BTreeSet<IdFicha>,
    ) -> Decision {
        if !plan.tiene(Consigna::Arrimarse)
            && let Some(entrando) = self.entrar_por_un_camino(plan, disponibles, reservados)
        {
            return entrando;
        }
        // Hasta ver al objetivo no hay mirador que buscar: exploran. Una vez
        // elegido el mirador, saben dónde está aunque lo pierdan de vista.
        if plan.puesto.is_none() && !plan.tiene(Consigna::Escabullirse) && !self.objetivo_conocido()
        {
            return self.decidir_generico(plan, disponibles, reservados);
        }
        if plan.tiene(Consigna::Arrimarse) {
            return self.decidir_arrimarse(plan, disponibles);
        }
        let mut efectos = vec![];
        let papeles = if plan.tiene(Consigna::Escabullirse) {
            self.acecho(disponibles)
        } else {
            // El mirador se conserva mientras siga a salvo y con lugar para
            // todos.
            let puesto = plan
                .puesto
                .filter(|p| self.hay_lugar_en_el_puesto(*p, disponibles))
                .or_else(|| self.mirador(disponibles));
            efectos.push(Efecto::Puesto(plan.id, puesto));
            Self::al_puesto(puesto, disponibles)
        };
        Decision {
            tipo: TipoComportamiento::Acechar,
            papeles,
            inicio: None,
            efectos,
        }
    }

    /// Si el objetivo está en el recinto y hay un camino de infiltración
    /// para entrar, mientras entran deciden como al infiltrarse (contrato 20,
    /// §11.10): los de afuera van al camino y los que ya entraron siguen
    /// adentro, sin volver a salir hacia un mirador ni quedarse en la
    /// salida de la cadena. Con todos adentro, o el objetivo afuera, la
    /// emboscada sigue como siempre.
    fn entrar_por_un_camino(
        &self,
        plan: &PlanLocal,
        disponibles: &[IdFicha],
        reservados: &mut BTreeSet<IdFicha>,
    ) -> Option<Decision> {
        let afuera = self
            .objetivo
            .and_then(|id| self.ficha(id))
            .is_some_and(|o| !self.en_el_recinto(o.posicion));
        if afuera || self.ingreso_actualizado(plan).elegido.is_none() {
            return None;
        }
        let decision = self.decidir_generico(plan, disponibles, reservados);
        Some(self.con_ingreso(plan, decision))
    }

    /// Escabulléndose: todos hacia el objetivo, por donde no los vean, para
    /// atacarlo al llegar.
    fn acecho(&self, disponibles: &[IdFicha]) -> BTreeMap<IdFicha, Papel> {
        let papel = self
            .objetivo
            .and_then(|id| self.ficha(id))
            .map_or(Papel::Espera, |o| Papel::Acecho { blanco: o.id });
        disponibles.iter().map(|id| (*id, papel)).collect()
    }

    /// Con el objetivo muerto, a la salida; quebrados, se retiran.
    /// Escabulléndose, la alarma los lanza sobre el objetivo. Si no, al ser
    /// descubiertos, al llegar al mirador o si no hay paso oculto (ver
    /// `sigilo`), el jugador decide.
    pub(super) fn cambio_emboscar(&self, plan: &PlanLocal) -> Option<Cambio> {
        let cambio = |hacia, motivo, ofrecido| {
            Some(Cambio {
                hacia,
                motivo,
                consignas: vec![],
                ofrecido,
            })
        };
        if self.condicion_salida() {
            return cambio(TipoPlan::Salir, MotivoCambioPlan::ObjetivoEnMano, None);
        }
        if self.temple(true).quebrado {
            return cambio(TipoPlan::Retirada, MotivoCambioPlan::Quiebre, None);
        }
        // Escabulléndose ya decidieron: al sonar la alarma, van por el
        // objetivo.
        if plan.tiene(Consigna::Escabullirse) {
            if self.alarma {
                return cambio(
                    TipoPlan::PorElObjetivo,
                    MotivoCambioPlan::Descubiertos,
                    None,
                );
            }
            return self.sin_paso_oculto(plan).then(|| self.ofrecer_sin_paso());
        }
        if plan.tiene(Consigna::Arrimarse) {
            return self.cambio_arrimarse(plan);
        }
        if self.alarma {
            return cambio(
                TipoPlan::Asaltar,
                MotivoCambioPlan::Descubiertos,
                Some((
                    Situacion::Descubiertos,
                    vec![Opcion::Defenderse, Opcion::PorElObjetivo, Opcion::Retirarse],
                )),
            );
        }
        if self.en_el_puesto(plan) {
            return cambio(
                TipoPlan::Asaltar,
                MotivoCambioPlan::EnPosicion,
                Some((
                    Situacion::EnPosicion,
                    vec![Opcion::Escabullirse, Opcion::Cargar],
                )),
            );
        }
        self.sin_paso_oculto(plan).then(|| self.ofrecer_sin_paso())
    }

    /// El mejor mirador al alcance del grupo, si hay alguno. Ver la
    /// cabecera del módulo.
    fn mirador(&self, miembros: &[IdFicha]) -> Option<Posicion> {
        let objetivo = self.ficha(self.objetivo?)?;
        let lider = self
            .lider(true)
            .filter(|l| miembros.contains(l))
            .or_else(|| miembros.first().copied())?;
        let guardias: Vec<Posicion> = self
            .fichas
            .iter()
            .filter(|r| !r.aliado && r.puede_actuar() && self.ficha_observable(r))
            .map(|r| r.posicion)
            .collect();
        let vigiladas = self
            .vigilancia_prevista
            .first()
            .cloned()
            .unwrap_or_default();
        self.mapa_rutas(self.fichas.iter().position(|f| f.id == lider)?)
            .iter()
            .filter(|(_, (coste, _))| *coste < COSTO_VISTO)
            .filter_map(|(q, (coste, _))| {
                if !self.hay_lugar_en_el_puesto(*q, miembros) {
                    return None;
                }
                let sin_vista =
                    q.z != objetivo.posicion.z || !self.linea_libre(*q, objetivo.posicion);
                let al_alcance = guardias.iter().any(|g| distancia(*q, *g) <= ALCANCE_VISTA);
                // Cuánto del camino derecho hasta el objetivo está a la vista
                // de algún guardia: desde la espalda o un costado, poco.
                let expuesto = linea(*q, objetivo.posicion)
                    .iter()
                    .filter(|c| vigiladas.contains(c))
                    .count();
                Some((
                    (
                        sin_vista,
                        al_alcance,
                        expuesto,
                        distancia(*q, objetivo.posicion),
                        *coste,
                    ),
                    *q,
                ))
            })
            .min()
            .map(|(_, q)| q)
    }
}
