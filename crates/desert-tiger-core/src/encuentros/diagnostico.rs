//! Consultas de diagnóstico para el banco de capacidad (PLAN-2026-089).
//! Son de solo lectura y temporales: se borran en la etapa 6.
use super::*;

/// Un rival en un pulso, para medir el acierto de la lectura.
#[derive(Clone, Debug)]
pub struct DiagRival {
    pub id: IdFicha,
    pub lectura: Option<Lectura>,
    pub posicion: Posicion,
    pub enterado: bool,
    pub contacto: bool,
    pub fuera: bool,
    /// Huye de verdad: su bando se quebró.
    pub huye: bool,
    /// Veces que el grupo lo vio en los últimos 6 pulsos.
    pub vistas_recientes: usize,
    /// Cuánta información tiene el grupo sobre él (0 a 2).
    pub informacion: u8,
    /// Pulsos por el camino real hasta el miembro capaz más cercano.
    pub al_grupo: Option<u32>,
}

impl Encuentro {
    /// Quienes quisieron moverse en el último pulso y no pudieron porque su
    /// casilla estaba ocupada o la tomó otro, con `true` si el que la ocupaba
    /// o la tomó es de su bando. Los frenados por un golpe no aspiran a
    /// moverse, así que no cuentan.
    pub fn diag_tapados(&self) -> &[(IdFicha, bool)] {
        &self.tapados
    }

    pub(super) fn anotar_tapados(
        &mut self,
        aspirantes: &[(usize, Posicion)],
        destinos: &BTreeMap<usize, Posicion>,
        permitidos: &[usize],
    ) {
        let mut tapados = vec![];
        for &(i, p) in aspirantes {
            if permitidos.contains(&i) {
                continue;
            }
            let f = &self.fichas[i];
            // Quién la tiene: el que está parado ahí, o el que se la ganó.
            let ocupante = self
                .fichas
                .iter()
                .enumerate()
                .find(|(j, o)| *j != i && o.puede_actuar() && o.posicion == p)
                .map(|(j, _)| j)
                .or_else(|| {
                    destinos
                        .iter()
                        .find(|(j, q)| **j != i && **q == p)
                        .map(|(j, _)| *j)
                });
            let Some(j) = ocupante else { continue };
            tapados.push((f.id, self.fichas[j].aliado == f.aliado));
        }
        self.tapados = tapados;
    }

    /// Cuánta información tiene el grupo para leer al rival (0 poca, 1
    /// media, 2 mucha): poca si está lejos o la alarma acaba de sonar;
    /// mucha si está cerca, alarmado y sin obstáculos en el medio.
    pub fn informacion_sobre(&self, rival: IdFicha, al_grupo: Option<u32>) -> u8 {
        let Some(r) = self.ficha(rival) else { return 0 };
        let cerca = self
            .fichas
            .iter()
            .filter(|f| f.aliado && f.puede_actuar())
            .map(|f| distancia(f.posicion, r.posicion))
            .min()
            .unwrap_or(u16::MAX);
        let alarma_reciente = self
            .direccion
            .lectura
            .alarma_pulso
            .is_some_and(|t| self.pulso.saturating_sub(t) <= 2);
        if cerca > 12 || alarma_reciente {
            return 0;
        }
        let sabe = self
            .direccion
            .lectura
            .observados
            .get(&rival)
            .is_some_and(|o| o.sabe);
        let despejado = al_grupo.is_some_and(|d| d <= u32::from(cerca) + 2);
        if cerca <= 8 && sabe && despejado {
            2
        } else {
            1
        }
    }

    /// Cuántas veces vio el grupo al rival en la ventana de lectura.
    pub fn vistas_recientes(&self, rival: IdFicha) -> usize {
        self.direccion
            .lectura
            .observados
            .get(&rival)
            .map_or(0, |o| {
                o.vistas
                    .iter()
                    .filter(|(t, _)| self.pulso.saturating_sub(*t) <= super::lectura::VENTANA)
                    .count()
            })
    }

    /// Cada rival que pelea o puede sumarse, con lo que el grupo cree y lo
    /// que de verdad pasa.
    pub fn diag_rivales(&self) -> Vec<DiagRival> {
        let origenes: Vec<Posicion> = self
            .fichas
            .iter()
            .filter(|f| f.aliado && f.puede_actuar())
            .map(|f| f.posicion)
            .collect();
        let escena = self.perspectiva_real();
        let al_grupo = super::lectura::distancias_por_camino(&escena, &origenes);
        self.fichas
            .iter()
            .filter(|r| !r.aliado && !r.presente)
            .map(|r| DiagRival {
                id: r.id,
                lectura: self.lectura_de(r.id).map(|l| l.0),
                posicion: r.posicion,
                enterado: self.enterado(r.id),
                contacto: r.puede_actuar()
                    && origenes.iter().any(|m| self.contacto(*m, r.posicion)),
                fuera: r.salio || !r.puede_actuar() || self.huyendo(r.id),
                huye: self.huyendo(r.id),
                vistas_recientes: self.vistas_recientes(r.id),
                informacion: self.informacion_sobre(r.id, al_grupo.get(&r.posicion).copied()),
                al_grupo: al_grupo.get(&r.posicion).copied(),
            })
            .collect()
    }

    /// Para el banco: deja tantos oponentes como miembros capaces tiene el
    /// grupo. Se quedan el objetivo, si pelea, y los más cercanos a él; los
    /// demás que pelean o pueden sumarse (la guardia de la ciudad y los
    /// soldados) salen del lugar antes de empezar. Así se mira la IA y no el
    /// balance.
    pub fn igualar_bandos(&mut self) {
        let grupo = self
            .fichas
            .iter()
            .filter(|f| f.aliado && f.puede_actuar())
            .count();
        let objetivo = self.indice_objetivo();
        let centro = objetivo.map(|j| self.fichas[j].posicion);
        let mut oponentes: Vec<usize> = self
            .fichas
            .iter()
            .enumerate()
            .filter(|(_, f)| {
                !f.aliado && f.puede_actuar() && (f.pelea() || f.de_la_ciudad() || f.soldado())
            })
            .map(|(i, _)| i)
            .collect();
        oponentes.sort_by_key(|&i| {
            (
                Some(i) != objetivo,
                centro.map_or(0, |c| distancia(c, self.fichas[i].posicion)),
                i,
            )
        });
        for &i in oponentes.iter().skip(grupo) {
            self.fichas[i].salio = true;
        }
    }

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
