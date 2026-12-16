//! Consultas de diagnóstico para el banco de capacidad (PLAN-2026-089).
//! Son de solo lectura y temporales: se borran en la etapa 6.
use super::*;

impl Encuentro {
    /// Si el grupo alcanzó lo que vino a buscar: el cautivo liberado, el
    /// botín en manos de alguien del grupo o el blanco fuera de combate.
    pub fn objetivo_alcanzado(&self) -> bool {
        if self.rescate {
            return self
                .indice_objetivo()
                .is_some_and(|i| !self.fichas[i].cautivo);
        }
        if let Some(b) = &self.botin {
            return b
                .portador
                .and_then(|id| self.ficha(id))
                .is_some_and(|f| f.aliado);
        }
        self.indice_objetivo()
            .is_some_and(|i| self.fichas[i].golpes >= 2)
    }

    /// Si algún guardia capaz y despierto ve, con su cono, a un miembro capaz
    /// del grupo.
    pub fn grupo_a_la_vista(&self) -> bool {
        self.vigias.iter().any(|(id, v)| {
            self.ficha(*id).is_some_and(|g| {
                g.puede_actuar()
                    && !g.dormido
                    && self.fichas.iter().any(|f| {
                        f.aliado && f.puede_actuar() && self.ve(g.posicion, v.mirada, f.posicion)
                    })
            })
        })
    }

    /// Pulsos seguidos sin progreso hasta ahora.
    pub fn pulsos_sin_progreso(&self) -> u8 {
        self.sin_progreso
    }
}
