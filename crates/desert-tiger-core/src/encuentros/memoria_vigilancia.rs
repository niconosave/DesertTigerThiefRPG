//! Memoria de vigilancia por casilla (PLAN-2026-089, «el tiempo de los
//! guardias»): el grupo anota en qué pulsos vio vigilada cada casilla y
//! deduce de eso cuándo volverá a estarlo. No simula a los guardias: solo
//! recuerda lo que los vio mirar, como quien se queda observando antes de
//! colarse.
use super::{IdFicha, Posicion};
use std::collections::{BTreeMap, BTreeSet};

/// Tramos que se recuerdan por casilla.
const MAX_TRAMOS: usize = 6;
/// Un tramo más viejo que esto ya no se tiene en cuenta.
const VIDA_TRAMO: u64 = 160;
/// Diferencia aceptada entre dos períodos para que sigan siendo el mismo.
const TOLERANCIA: u64 = 1;
/// Tramos seguidos que tienen que encajar para confiar en un período (dos
/// vueltas vistas).
const MINIMO_TRAMOS: usize = 3;

/// Un tramo en que la casilla estuvo vigilada, de `desde` a `hasta`
/// (inclusive).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Tramo {
    desde: u64,
    hasta: u64,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(super) struct MemoriaVigilancia {
    casillas: BTreeMap<Posicion, Vec<Tramo>>,
    /// Lo que se vio vigilar a cada guardia, alguna vez.
    por_vigia: BTreeMap<IdFicha, BTreeSet<Posicion>>,
    /// Último pulso anotado.
    ultimo: Option<u64>,
}

/// Lo que el grupo deduce de una casilla que vio vigilada.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Lectura {
    /// Se repite: una o dos series (dos guardias con rondas distintas).
    Periodica(Vec<Serie>),
    /// No encaja o falta ver más: es riesgosa.
    SinPatron,
}

/// Una serie periódica: el último tramo visto, el período, lo que dura y el
/// margen que se deja de cada lado.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Serie {
    ultimo: u64,
    periodo: u64,
    dura: u64,
    margen: u64,
}

impl Serie {
    /// Si se espera vigilada en el pulso `t`.
    fn vigilada(&self, t: u64) -> bool {
        if t + self.margen < self.ultimo {
            return false;
        }
        // Vueltas desde el último tramo hasta `t`: la que contiene a `t`
        // y la anterior, por el margen.
        let k = (t + self.margen).saturating_sub(self.ultimo) / self.periodo;
        [k.saturating_sub(1), k].iter().any(|&k| {
            let inicio = self.ultimo + k * self.periodo;
            t + self.margen >= inicio && t <= inicio + self.dura.saturating_sub(1) + self.margen
        })
    }
}

impl MemoriaVigilancia {
    /// Anota lo que vigila cada guardia a la vista en el pulso `pulso`.
    /// Volver a anotar el mismo pulso no cambia nada.
    pub(super) fn anotar<'a>(
        &mut self,
        pulso: u64,
        conos: impl IntoIterator<Item = (IdFicha, &'a [Posicion])>,
    ) {
        if self.ultimo.is_some_and(|u| u > pulso) {
            return;
        }
        for (id, cono) in conos {
            let del_vigia = self.por_vigia.entry(id).or_default();
            for &q in cono {
                del_vigia.insert(q);
                let tramos = self.casillas.entry(q).or_default();
                match tramos.last_mut() {
                    Some(t) if t.hasta + 1 >= pulso => t.hasta = t.hasta.max(pulso),
                    _ => tramos.push(Tramo {
                        desde: pulso,
                        hasta: pulso,
                    }),
                }
                if tramos.len() > MAX_TRAMOS {
                    tramos.remove(0);
                }
            }
        }
        if self.ultimo != Some(pulso) {
            self.ultimo = Some(pulso);
            for tramos in self.casillas.values_mut() {
                tramos.retain(|t| t.hasta + VIDA_TRAMO >= pulso);
            }
            self.casillas.retain(|_, t| !t.is_empty());
        }
    }

    /// Las casillas que alguna vez se vieron vigiladas, con su lectura en
    /// el pulso `ahora`.
    pub(super) fn lecturas(&self, ahora: u64) -> impl Iterator<Item = (Posicion, Lectura)> + '_ {
        self.casillas.iter().map(move |(q, t)| (*q, leer(t, ahora)))
    }

    pub(super) fn alguna_vez(&self) -> impl Iterator<Item = Posicion> + '_ {
        self.casillas.keys().copied()
    }

    pub(super) fn por_vigia(&self) -> impl Iterator<Item = (IdFicha, &BTreeSet<Posicion>)> {
        self.por_vigia.iter().map(|(id, c)| (*id, c))
    }
}

impl Lectura {
    /// Si se espera vigilada en el pulso `t`. Sin patrón, siempre.
    pub(super) fn vigilada(&self, t: u64) -> bool {
        match self {
            Lectura::Periodica(series) => series.iter().any(|s| s.vigilada(t)),
            Lectura::SinPatron => true,
        }
    }
}

fn leer(tramos: &[Tramo], ahora: u64) -> Lectura {
    if let Some(s) = serie(tramos, ahora) {
        return Lectura::Periodica(vec![s]);
    }
    // Dos guardias con rondas distintas: los tramos se alternan.
    let pares: Vec<Tramo> = tramos.iter().rev().step_by(2).rev().copied().collect();
    let impares: Vec<Tramo> = tramos
        .iter()
        .rev()
        .skip(1)
        .step_by(2)
        .rev()
        .copied()
        .collect();
    match (serie(&pares, ahora), serie(&impares, ahora)) {
        (Some(a), Some(b)) => Lectura::Periodica(vec![a, b]),
        _ => Lectura::SinPatron,
    }
}

/// El período de los últimos tramos, si los más recientes encajan y el
/// siguiente no está atrasado (si lo está, algo cambió y queda en duda).
fn serie(tramos: &[Tramo], ahora: u64) -> Option<Serie> {
    let n = tramos.len();
    if n < MINIMO_TRAMOS {
        return None;
    }
    let ultimo = tramos[n - 1];
    let periodo = ultimo.desde - tramos[n - 2].desde;
    if periodo == 0 {
        return None;
    }
    // Cuántos de los últimos encajan con ese período.
    let encajan = 1 + tramos
        .windows(2)
        .rev()
        .take_while(|w| (w[1].desde - w[0].desde).abs_diff(periodo) <= TOLERANCIA)
        .count();
    if encajan < MINIMO_TRAMOS {
        return None;
    }
    let margen = if encajan > MINIMO_TRAMOS { 1 } else { 2 };
    // Lo que dura: el más largo de los cerrados (el último puede seguir).
    let dura = tramos[n - encajan..]
        .iter()
        .map(|t| t.hasta - t.desde + 1)
        .max()?;
    // Atrasado: ya debía haber empezado el siguiente y no se lo vio.
    if ahora > ultimo.desde + periodo + TOLERANCIA + margen {
        return None;
    }
    Some(Serie {
        ultimo: ultimo.desde,
        periodo,
        dura,
        margen,
    })
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn q() -> Posicion {
        Posicion { x: 3, y: 3, z: 1 }
    }

    /// Anota la casilla vigilada en los pulsos de `vigilada` (de 0 a `fin`).
    fn memoria(vigilada: impl Fn(u64) -> bool, fin: u64) -> MemoriaVigilancia {
        let mut m = MemoriaVigilancia::default();
        let cono = [q()];
        for t in 0..=fin {
            let conos: Vec<(IdFicha, &[Posicion])> = if vigilada(t) {
                vec![(IdFicha(1), &cono[..])]
            } else {
                vec![]
            };
            m.anotar(t, conos);
        }
        m
    }

    fn lectura(m: &MemoriaVigilancia, ahora: u64) -> Lectura {
        m.lecturas(ahora).next().unwrap().1
    }

    #[test]
    fn una_ronda_fija_da_un_patron_tras_dos_vueltas() {
        // Vigilada 3 pulsos cada 20.
        let ronda = |t: u64| t % 20 < 3;
        let una = memoria(ronda, 25);
        assert_eq!(lectura(&una, 25), Lectura::SinPatron);
        let m = memoria(ronda, 45);
        let l = lectura(&m, 45);
        assert!(matches!(l, Lectura::Periodica(_)));
        // El hueco: libre en el medio, vigilada (con margen) cerca de 60.
        assert!(!l.vigilada(50));
        assert!(l.vigilada(60));
        assert!(l.vigilada(58));
        assert!(!l.vigilada(66));
    }

    #[test]
    fn un_desvio_pone_el_patron_en_duda() {
        let ronda = |t: u64| t % 20 < 3 || t == 50;
        let m = memoria(ronda, 52);
        assert_eq!(lectura(&m, 52), Lectura::SinPatron);
        // Si el siguiente no aparece cuando debía, también queda en duda.
        let atrasado = memoria(|t| t % 20 < 3 && t < 50, 66);
        assert_eq!(lectura(&atrasado, 66), Lectura::SinPatron);
    }

    #[test]
    fn dos_rondas_sobre_la_misma_casilla() {
        // Una cada 20 desde 0 y otra cada 20 desde 7.
        let m = memoria(|t| t % 20 < 2 || (t + 13) % 20 < 2, 70);
        let l = lectura(&m, 70);
        let Lectura::Periodica(series) = &l else {
            panic!("sin patrón: {l:?}");
        };
        assert_eq!(series.len(), 2);
        assert!(l.vigilada(80));
        assert!(l.vigilada(87));
        assert!(!l.vigilada(84));
    }
}
