//! Pantano: islotes de tierra firme entre aguas estancadas, unidos por
//! franjas angostas (diseño, 4.1). Se dibuja con la entrada al oeste y al
//! final se orienta al azar.
use super::super::super::*;
use super::super::plano::{Plano, Zona};
use super::super::tipo::Ambiente;
use super::calles::entre;
use super::fondo::{self, ALTO, ANCHO, Fondo};

/// Islotes sueltos, además del de la entrada y el del fondo.
const ISLOTES: (u16, u16) = (4, 6);
const RADIO_X: (u16, u16) = (3, 5);
const RADIO_Y: (u16, u16) = (2, 4);
/// Franjas de más con `aguasSomeras`.
const FRANJAS_DE_MAS: u16 = 3;

/// Un islote: su centro y sus radios.
#[derive(Clone, Copy)]
struct Islote {
    x: u16,
    y: u16,
    rx: u16,
    ry: u16,
}

/// Islotes y franjas en `ancho × alto`. Con un campamento, `evitar` es un
/// islote más, de tierra entera.
pub(crate) fn trazar(
    ancho: u16,
    alto: u16,
    ambiente: &BTreeSet<Ambiente>,
    evitar: Option<Zona>,
    azar: &mut dyn FuenteAzar,
) -> Result<Fondo, ErrorEncuentro> {
    let mut fondo = Fondo::llano(ancho, alto, ambiente);
    fondo.poner_piso(Zona::nueva(0, 0, ancho - 1, alto - 1), None);
    let (medio, x1, y1) = (alto / 2, ancho - 1, alto - 1);
    // El de la entrada, contra el borde oeste, y el del fondo.
    let mut islotes = vec![
        Islote {
            x: 1,
            y: medio,
            rx: 4,
            ry: 3,
        },
        Islote {
            x: ancho - 5,
            y: medio,
            rx: 4,
            ry: 4,
        },
    ];
    if let Some(z) = evitar {
        islotes.push(Islote {
            x: (z.x0 + z.x1) / 2,
            y: (z.y0 + z.y1) / 2,
            rx: 0,
            ry: 0,
        });
        fondo.poner_piso(z, Some(0));
    }
    for _ in 0..entre(azar, ISLOTES)? {
        islotes.push(Islote {
            x: entre(azar, (4, ancho - 5))?,
            y: entre(azar, (3, alto - 4))?,
            rx: entre(azar, RADIO_X)?,
            ry: entre(azar, RADIO_Y)?,
        });
    }
    for i in &islotes {
        if i.rx == 0 {
            continue;
        }
        for y in i.y.saturating_sub(i.ry)..=(i.y + i.ry).min(y1) {
            for x in i.x.saturating_sub(i.rx)..=(i.x + i.rx).min(x1) {
                // Elipse: (dx/rx)² + (dy/ry)² ≤ 1.
                let (dx, dy) = (u32::from(x.abs_diff(i.x)), u32::from(y.abs_diff(i.y)));
                let (rx, ry) = (u32::from(i.rx), u32::from(i.ry));
                if dx * dx * ry * ry + dy * dy * rx * rx <= rx * rx * ry * ry {
                    fondo.poner_piso(Zona::casilla(x, y), Some(0));
                }
            }
        }
    }
    // Se unen en cadena, cada uno con el más cercano de los ya unidos.
    let distancia = |a: &Islote, b: &Islote| a.x.abs_diff(b.x) + a.y.abs_diff(b.y);
    let mut unidos = vec![0];
    let mut franjas = vec![];
    while unidos.len() < islotes.len() {
        let (a, b) = unidos
            .iter()
            .flat_map(|&a| {
                (0..islotes.len())
                    .filter(|b| !unidos.contains(b))
                    .map(move |b| (a, b))
            })
            .min_by_key(|&(a, b)| distancia(&islotes[a], &islotes[b]))
            .ok_or("pantano sin islotes")?;
        franjas.push((a, b));
        unidos.push(b);
    }
    if ambiente.contains(&Ambiente::AguasSomeras) {
        for _ in 0..FRANJAS_DE_MAS {
            let a = sortear(azar, islotes.len())?;
            let b = sortear(azar, islotes.len())?;
            franjas.push((a, b));
        }
    }
    // Cada franja, de una casilla: primero a lo ancho y después a lo alto.
    for (a, b) in franjas {
        let (a, b) = (islotes[a], islotes[b]);
        for x in a.x.min(b.x)..=a.x.max(b.x) {
            fondo.poner_piso(Zona::casilla(x, a.y), Some(0));
        }
        for y in a.y.min(b.y)..=a.y.max(b.y) {
            fondo.poner_piso(Zona::casilla(b.x, y), Some(0));
        }
    }
    Ok(fondo)
}

pub(crate) fn construir(
    ambiente: &BTreeSet<Ambiente>,
    azar: &mut dyn FuenteAzar,
) -> Result<Plano, ErrorEncuentro> {
    let ancho = entre(azar, ANCHO)?;
    let alto = entre(azar, ALTO)?;
    let fondo = trazar(ancho, alto, ambiente, None, azar)?;
    fondo::sin_asentamiento(fondo, "pantano", azar)
}
