//! Costa: agua a lo largo de un borde, arena limpia, con entradas de agua y,
//! si hay muelle, un muelle que entra en el agua (diseño, 4.1). Se dibuja con
//! la entrada al oeste y el agua al norte, y al final se orienta al azar.
use super::super::super::*;
use super::super::plano::{Plano, Zona};
use super::super::tipo::Ambiente;
use super::calles::entre;
use super::fondo::{self, ANCHO, Casilla, Fondo};

/// Más alta que los demás terrenos: se ve mucha agua.
const ALTO: (u16, u16) = (30, 34);
/// Fondo del agua desde el borde norte.
const ORILLA: (u16, u16) = (8, 12);
/// Casillas de agua baja desde la orilla, y después de profundidad 2; más
/// allá, profundidad 3.
const PLAYA: (u16, u16) = (2, 4);
const MEDIA_AGUA: u16 = 3;
/// Entradas de agua: cuántas, de qué ancho y cuánto más hondas.
const ENTRADAS: (u16, u16) = (1, 2);
const ANCHO_ENTRADA: (u16, u16) = (3, 5);
const HONDO_ENTRADA: (u16, u16) = (3, 5);

/// Agua al norte de `ancho × alto`: cuántas filas tapa en cada columna. La
/// orilla se tuerce de a una casilla. Nunca entra en `evitar` ni pasa de la
/// mitad del mapa, donde están la entrada y el blanco.
pub(super) fn orilla(
    ancho: u16,
    alto: u16,
    fondo_agua: (u16, u16),
    evitar: Option<Zona>,
    azar: &mut dyn FuenteAzar,
) -> Result<Vec<u16>, ErrorEncuentro> {
    let mut agua = vec![];
    let mut d = entre(azar, fondo_agua)?;
    for _ in 0..ancho {
        agua.push(d);
        d = (i32::from(d) + sortear(azar, 3)? as i32 - 1)
            .clamp(i32::from(fondo_agua.0), i32::from(fondo_agua.1)) as u16;
    }
    recortar(&mut agua, alto, evitar);
    Ok(agua)
}

/// El agua no pasa de la mitad del mapa ni entra en `evitar`.
pub(super) fn recortar(agua: &mut [u16], alto: u16, evitar: Option<Zona>) {
    for (x, d) in agua.iter_mut().enumerate() {
        let x = x as u16;
        let mut tope = alto / 2 - 3;
        if let Some(z) = evitar.filter(|z| z.x0 <= x && x <= z.x1) {
            tope = tope.min(z.y0);
        }
        *d = (*d).min(tope);
    }
}

pub(crate) fn trazar(
    ancho: u16,
    alto: u16,
    ambiente: &BTreeSet<Ambiente>,
    evitar: Option<Zona>,
    azar: &mut dyn FuenteAzar,
) -> Result<Fondo, ErrorEncuentro> {
    let mut fondo = Fondo::llano(ancho, alto, ambiente);
    fondo.obstaculos_bajos = true;
    let mut agua = orilla(ancho, alto, ORILLA, evitar, azar)?;
    // Las entradas de agua, lejos de los bordes de la entrada y el fondo.
    for _ in 0..entre(azar, ENTRADAS)? {
        let w = entre(azar, ANCHO_ENTRADA)?;
        let x0 = entre(azar, (6, ancho - 8 - w))?;
        let hondo = entre(azar, HONDO_ENTRADA)?;
        for d in &mut agua[usize::from(x0)..usize::from(x0 + w)] {
            *d += hondo;
        }
    }
    recortar(&mut agua, alto, evitar);
    // El fondo baja de a poco desde la orilla: la playa, media agua y
    // después lo hondo.
    let playa = entre(azar, PLAYA)?;
    for (x, &d) in agua.iter().enumerate() {
        for y in 0..d {
            let desde_la_orilla = d - 1 - y;
            let profundidad = if desde_la_orilla < playa {
                1
            } else if desde_la_orilla < playa + MEDIA_AGUA {
                2
            } else {
                3
            };
            let mar = Casilla::Agua {
                hundida: false,
                profundidad,
                agua: Agua::Mar,
            };
            fondo.poner(Zona::casilla(x as u16, y), mar);
        }
    }
    if ambiente.contains(&Ambiente::Puerto) || ambiente.contains(&Ambiente::Muelle) {
        // Un muelle de una casilla, desde la orilla hasta el borde.
        let x = entre(azar, (3, ancho - 4))?;
        if evitar.is_none_or(|z| !(z.x0..=z.x1).contains(&x)) {
            fondo.poner(Zona::nueva(x, 0, x, alto / 2), Casilla::Tierra(0));
        }
    }
    // Casi limpia: de ninguna roca a una por cada cien casillas de arena
    // (prueba jugable del plan 093, 2026-12-22).
    let respetar: Vec<Zona> = evitar.into_iter().collect();
    let rocas = sortear(azar, 2)?;
    fondo.sembrar(rocas, &respetar, azar)?;
    Ok(fondo)
}

pub(crate) fn construir(
    ambiente: &BTreeSet<Ambiente>,
    azar: &mut dyn FuenteAzar,
) -> Result<Plano, ErrorEncuentro> {
    let ancho = entre(azar, ANCHO)?;
    let alto = entre(azar, ALTO)?;
    let fondo = trazar(ancho, alto, ambiente, None, azar)?;
    fondo::sin_asentamiento(fondo, "costa", azar)
}
