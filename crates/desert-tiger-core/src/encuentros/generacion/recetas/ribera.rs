//! Ribera: un río con sus orillas (diseño, 4.1). Sin vado, corre a lo largo
//! de un borde y la otra orilla queda fuera del mapa. Con vado, cruza el mapa
//! entre la entrada y el fondo, y el vado es el único paso. Se dibuja con la
//! entrada al oeste y al final se orienta al azar.
use super::super::super::*;
use super::super::plano::{Plano, Zona};
use super::super::tipo::Ambiente;
use super::calles::entre;
use super::costa::orilla;
use super::fondo::{self, ALTO, ANCHO, Fondo};

const RIO: (u16, u16) = (3, 4);
const RIO_CAUDALOSO: (u16, u16) = (5, 7);
const VADO: (u16, u16) = (2, 3);
/// Troncos cada cien casillas de orilla: como el bosque, más si es fértil y
/// casi ninguno en tierra árida.
const ARBOLEDA: usize = 12;
const ARBOLEDA_FERTIL: usize = 20;
const ARBOLEDA_ARIDA: usize = 2;
/// Casillas desde el agua que cuentan como orilla.
const ORILLA: u16 = 3;

/// El río y sus orillas en `ancho × alto`. Con un campamento (`evitar`), el
/// río corre siempre a lo largo del borde: no puede cruzar el centro.
pub(crate) fn trazar(
    ancho: u16,
    alto: u16,
    ambiente: &BTreeSet<Ambiente>,
    evitar: Option<Zona>,
    azar: &mut dyn FuenteAzar,
) -> Result<Fondo, ErrorEncuentro> {
    let mut fondo = Fondo::llano(ancho, alto, ambiente);
    let vado = rio(&mut fondo, ambiente, evitar, azar)?;
    let densidad = if ambiente.contains(&Ambiente::Arido) {
        ARBOLEDA_ARIDA
    } else if ambiente.contains(&Ambiente::Fertil) {
        ARBOLEDA_FERTIL
    } else {
        ARBOLEDA
    };
    // Arboledas en las orillas: se respeta todo lo demás.
    let mut lejos: Vec<Zona> = vec![];
    for y in 0..alto {
        for x in 0..ancho {
            let orilla = fondo.piso(x, y).is_some()
                && (x.saturating_sub(ORILLA)..=(x + ORILLA).min(ancho - 1)).any(|a| {
                    (y.saturating_sub(ORILLA)..=(y + ORILLA).min(alto - 1))
                        .any(|b| fondo.piso(a, b).is_none())
                });
            if !orilla {
                lejos.push(Zona::casilla(x, y));
            }
        }
    }
    lejos.extend(frente_al_vado(&vado));
    lejos.extend(evitar);
    fondo.sembrar(densidad, &lejos, azar)?;
    Ok(fondo)
}

/// Traza el río sobre `fondo` y devuelve las casillas del vado. Con
/// `AguasSomeras` y sin campamento cruza de norte a sur por el medio, y el
/// vado es el único paso; si no, corre a lo largo del borde norte.
pub(super) fn rio(
    fondo: &mut Fondo,
    ambiente: &BTreeSet<Ambiente>,
    evitar: Option<Zona>,
    azar: &mut dyn FuenteAzar,
) -> Result<BTreeSet<(u16, u16)>, ErrorEncuentro> {
    let (ancho, alto) = (fondo.ancho, fondo.alto);
    let w = entre(
        azar,
        if ambiente.contains(&Ambiente::Caudaloso) {
            RIO_CAUDALOSO
        } else {
            RIO
        },
    )?;
    let mut vado = BTreeSet::new();
    if ambiente.contains(&Ambiente::AguasSomeras) && evitar.is_none() {
        // Se tuerce de a una casilla.
        let medio = i32::from(ancho / 2);
        let mut c = medio;
        let filas = entre(azar, VADO)?;
        let y_vado = entre(azar, (2, alto - 3 - filas))?;
        for y in 0..alto {
            let x0 = (c - i32::from(w) / 2) as u16;
            let es_vado = (y_vado..y_vado + filas).contains(&y);
            for x in x0..x0 + w {
                if es_vado {
                    vado.insert((x, y));
                } else {
                    fondo.poner_piso(Zona::casilla(x, y), None);
                }
            }
            c = (c + sortear(azar, 3)? as i32 - 1).clamp(medio - 3, medio + 3);
        }
    } else {
        let agua = orilla(ancho, alto, (w, w + 1), evitar, azar)?;
        for (x, &d) in agua.iter().enumerate() {
            if d > 0 {
                fondo.poner_piso(Zona::nueva(x as u16, 0, x as u16, d - 1), None);
            }
        }
    }
    Ok(vado)
}

/// Lo que queda libre de troncos frente al vado, para poder llegar a él.
pub(super) fn frente_al_vado(vado: &BTreeSet<(u16, u16)>) -> Vec<Zona> {
    vado.iter()
        .map(|&(x, y)| {
            Zona::nueva(
                x.saturating_sub(ORILLA),
                y.saturating_sub(2),
                x + ORILLA,
                y + 2,
            )
        })
        .collect()
}

pub(crate) fn construir(
    ambiente: &BTreeSet<Ambiente>,
    azar: &mut dyn FuenteAzar,
) -> Result<Plano, ErrorEncuentro> {
    let ancho = entre(azar, ANCHO)?;
    let alto = entre(azar, ALTO)?;
    let fondo = trazar(ancho, alto, ambiente, None, azar)?;
    fondo::sin_asentamiento(fondo, "ribera", azar)
}
