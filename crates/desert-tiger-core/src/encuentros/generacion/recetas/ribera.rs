//! Ribera: un río con sus orillas (diseño, 4.1). Sin vado, corre a lo largo
//! de un borde y la otra orilla queda fuera del mapa. Con vado, cruza el mapa
//! entre la entrada y el fondo, y el vado es el único paso. Se dibuja con la
//! entrada al oeste y al final se orienta al azar.
use super::super::super::*;
use super::super::plano::{Plano, Zona};
use super::super::tipo::Ambiente;
use super::calles::entre;
use super::costa::orilla;
use super::fondo::{self, ALTO, ANCHO, Casilla, Fondo};

const RIO: (u16, u16) = (3, 4);
const RIO_CAUDALOSO: (u16, u16) = (5, 7);
const VADO: (u16, u16) = (2, 3);
/// Troncos cada cien casillas de orilla; más si es fértil y casi ninguno en
/// tierra árida.
const ARBOLEDA: usize = 8;
const ARBOLEDA_FERTIL: usize = 14;
const ARBOLEDA_ARIDA: usize = 1;
/// Troncos sueltos cada cien casillas en el resto del mapa.
const SUELTOS: usize = 2;
const SUELTOS_FERTIL: usize = 3;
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
    let (densidad, sueltos) = if ambiente.contains(&Ambiente::Arido) {
        (ARBOLEDA_ARIDA, 0)
    } else if ambiente.contains(&Ambiente::Fertil) {
        (ARBOLEDA_FERTIL, SUELTOS_FERTIL)
    } else {
        (ARBOLEDA, SUELTOS)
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
    let respetar: Vec<Zona> = frente_al_vado(&vado).into_iter().chain(evitar).collect();
    lejos.extend(respetar.iter().copied());
    fondo.sembrar(densidad, &lejos, azar)?;
    // Alguno suelto más lejos, sin llegar a ser un bosque.
    fondo.sembrar(sueltos, &respetar, azar)?;
    Ok(fondo)
}

/// Traza el río sobre `fondo` y devuelve las casillas del vado. Con
/// `AguasSomeras` y sin campamento cruza de norte a sur por el medio, y el
/// vado, de agua baja, es el único paso; si no, corre a lo largo del borde
/// norte. Corre hacia un lado, al azar.
/// Lo que crece un tablero cuyo terreno no trae agua cuando `Fluvial` le
/// suma el río (contrato 15, plan 075, «Agua agregada»): el ancho máximo
/// del río más 2, en el sentido en que lo cruza. `cruza` es el río de
/// norte a sur (sin zona que evitar y con `AguasSomeras`).
pub(super) fn crecimiento(ambiente: &BTreeSet<Ambiente>, evita: bool) -> (u16, u16) {
    if !ambiente.contains(&Ambiente::Fluvial) {
        return (0, 0);
    }
    let w = if ambiente.contains(&Ambiente::Caudaloso) {
        RIO_CAUDALOSO.1
    } else {
        RIO.1
    } + 2;
    if ambiente.contains(&Ambiente::AguasSomeras) && !evita {
        (w, 0)
    } else {
        (0, w)
    }
}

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
    let cruza = ambiente.contains(&Ambiente::AguasSomeras) && evitar.is_none();
    let rumbos = if cruza {
        [Rumbo::Norte, Rumbo::Sur]
    } else {
        [Rumbo::Este, Rumbo::Oeste]
    };
    let agua = Agua::Rio(rumbos[sortear(azar, 2)?]);
    let hondo = Casilla::Agua {
        profundidad: 2,
        agua,
        hundida: true,
    };
    if cruza {
        // Se tuerce de a una casilla.
        let medio = i32::from(ancho / 2);
        let mut c = medio;
        let filas = entre(azar, VADO)?;
        let y_vado = entre(azar, (2, alto - 3 - filas))?;
        for y in 0..alto {
            let x0 = (c - i32::from(w) / 2) as u16;
            let es_vado = (y_vado..y_vado + filas).contains(&y);
            for x in x0..x0 + w {
                let profundidad = if es_vado {
                    vado.insert((x, y));
                    1
                } else {
                    2
                };
                fondo.poner(
                    Zona::casilla(x, y),
                    Casilla::Agua {
                        profundidad,
                        agua,
                        hundida: true,
                    },
                );
            }
            // Se baja al vado desde las dos orillas.
            if es_vado {
                fondo.bajadas.push(((x0 - 1, y), (x0, y)));
                fondo.bajadas.push(((x0 + w, y), (x0 + w - 1, y)));
            }
            c = (c + sortear(azar, 3)? as i32 - 1).clamp(medio - 3, medio + 3);
        }
    } else {
        let agua = orilla(ancho, alto, (w, w + 1), evitar, azar)?;
        for (x, &d) in agua.iter().enumerate() {
            if d > 0 {
                fondo.poner(Zona::nueva(x as u16, 0, x as u16, d - 1), hondo);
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
