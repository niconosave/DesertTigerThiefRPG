//! Lo que comparten los planes abiertos (`Asaltar`, `Resistir`,
//! `PorElObjetivo`): cuándo terminan, cuánto llevan quietos y qué se le
//! ofrece al jugador cuando nadie da el primer paso. Pasar de uno a otro es
//! seguir la misma pelea (ver `cambiar_plan`).
use super::super::*;
use super::Cambio;

impl Encuentro {
    /// Quebrado el grupo o dispersado el rival, se retiran. Con lo buscado
    /// en mano, salen; si el jugador mandó abrirse paso, cuando ya nadie les
    /// cierra el camino.
    pub(super) fn cambio_abierto(&self, plan: &PlanLocal) -> Option<Cambio> {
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
        if pelea {
            return None;
        }
        cambio(TipoPlan::Salir, MotivoCambioPlan::CaminoLibre)
    }
    /// Mide la quietud del plan abierto (`mejor`, `quietos`): está quieto
    /// si nadie hace nada: el grupo no se mueve ni se acerca al rival más
    /// cercano que conoce, nadie viene y no hay contacto. Sin rivales
    /// conocidos no hay contra quién estar quieto. También cuenta los pulsos
    /// sin que nadie venga (`sin_venir`), el plazo de Resistir.
    pub(crate) fn medir_quietud(&mut self, antes: &[Ficha]) {
        let se_movio =
            self.fichas.iter().zip(antes).any(|(a, b)| {
                a.id == b.id && a.aliado && a.puede_actuar() && a.posicion != b.posicion
            });
        let Some(id) = self
            .plan_activo(true)
            .filter(|p| p.tipo.abierto())
            .map(|p| p.id)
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
        a.sin_venir = if viene {
            0
        } else {
            a.sin_venir.saturating_add(1)
        };
        let Some(c) = cercania else {
            a.mejor = None;
            a.quietos = 0;
            return;
        };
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
    /// Nadie acorta la distancia: cargar, retirarse o esperar. Si ya
    /// esperaron y nada cambió, esperar otra vez no cambia nada: solo
    /// quedan cargar (por defecto) o retirarse.
    pub(super) fn oportunidad_abierta(&self) -> Option<(Situacion, Vec<Opcion>)> {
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
