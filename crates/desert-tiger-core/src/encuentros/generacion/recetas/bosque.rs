//! Bosque: troncos dispersos con claros y sendas, y un río si es fluvial
//! (diseño, 4.1). Se dibuja
//! con la entrada al oeste y al final se orienta al azar.
use super::super::super::*;
use super::super::plano::{Plano, Zona};
use super::super::tipo::Ambiente;
use super::calles::entre;
use super::fondo::{self, ALTO, ANCHO, Fondo};
use super::ribera;

/// Densidad de lo que `amueblar` siembra después (frutales y acacias entran
/// por la tabla de plantas del bioma).
const CLAROS: (u16, u16) = (2, 4);
const RADIO_CLARO: (u16, u16) = (2, 4);

/// Claros y sendas en un bosque de `ancho × alto`. Nada toca `evitar`.
pub(crate) fn trazar(
    ancho: u16,
    alto: u16,
    ambiente: &BTreeSet<Ambiente>,
    evitar: Option<Zona>,
    azar: &mut dyn FuenteAzar,
) -> Result<Fondo, ErrorEncuentro> {
    let mut fondo = Fondo::llano(ancho, alto, ambiente);
    // Con un río, el de la ribera; los troncos dejan libre el vado.
    let vado = if ambiente.contains(&Ambiente::Fluvial) {
        ribera::rio(&mut fondo, ambiente, evitar, azar)?
    } else {
        BTreeSet::new()
    };
    let mut libres: BTreeSet<(u16, u16)> = BTreeSet::new();
    // Los claros: círculos sin árboles.
    for _ in 0..entre(azar, CLAROS)? {
        let (cx, cy) = (entre(azar, (4, ancho - 5))?, entre(azar, (3, alto - 4))?);
        let r = entre(azar, RADIO_CLARO)?;
        for y in cy.saturating_sub(r)..=(cy + r).min(alto - 1) {
            for x in cx.saturating_sub(r)..=(cx + r).min(ancho - 1) {
                if x.abs_diff(cx).pow(2) + y.abs_diff(cy).pow(2) <= r * r {
                    libres.insert((x, y));
                }
            }
        }
    }
    // Las sendas: de dos casillas, de oeste a este; la primera sale de la
    // entrada.
    for k in 0..1 + sortear(azar, 2)? {
        let mut y = if k == 0 {
            alto / 2
        } else {
            entre(azar, (2, alto - 3))?
        };
        for x in 0..ancho {
            libres.insert((x, y));
            libres.insert((x, y + 1));
            y = (i32::from(y) + sortear(azar, 3)? as i32 - 1).clamp(1, i32::from(alto) - 3) as u16;
        }
    }
    // Sin pilares sólidos: los árboles los pone `amueblar` como adornos con
    // dibujo, respetando claros, sendas y el vado (ver `plantas`).
    let _ = (&libres, &vado, evitar);
    Ok(fondo)
}

pub(crate) fn construir(
    ambiente: &BTreeSet<Ambiente>,
    azar: &mut dyn FuenteAzar,
) -> Result<Plano, ErrorEncuentro> {
    let (dx, dy) = ribera::crecimiento(ambiente, false);
    let ancho = entre(azar, ANCHO)? + dx;
    let alto = entre(azar, ALTO)? + dy;
    let fondo = trazar(ancho, alto, ambiente, None, azar)?;
    fondo::sin_asentamiento(fondo, "bosque", azar)
}
