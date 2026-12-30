//! Casas con interior (contrato 15, 4.5, plan 075): paredes, piezas,
//! pisos, terraza y escaleras de adentro. Las usan el barrio viejo y el
//! nuevo; cada uno decide dónde van y por dónde se entra.
use super::super::super::*;
use super::super::Uso;
use super::super::plano::{Plano, Zona};
use super::calles::entre;
use std::collections::VecDeque;

/// Alto de un piso o de un nivel de terreno.
pub(crate) const PISO: u16 = 3;
/// Desde qué largo interior una pieza se parte con un tabique.
const PARTIR: u16 = 5;

pub(crate) const LADOS: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

fn en(c: (u16, u16), z: u16) -> Posicion {
    Posicion { x: c.0, y: c.1, z }
}

fn vecina(c: (u16, u16), d: (i32, i32)) -> Option<(u16, u16)> {
    Some((
        u16::try_from(i32::from(c.0) + d.0).ok()?,
        u16::try_from(i32::from(c.1) + d.1).ok()?,
    ))
}

/// La hoja de una puerta.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Hoja {
    /// Siempre tiene hoja: las de un portón o una tapia.
    Siempre,
    /// Tres de cada cuatro, con una ventana al lado.
    AVeces,
    /// Nunca: la puerta de una tienda, abierta de día.
    Sin,
}

/// Una puerta de la casa: la casilla de la pared y hacia dónde da afuera.
#[derive(Clone, Copy)]
pub(crate) struct Puerta {
    pub en: (u16, u16),
    pub hacia: (i32, i32),
    pub hoja: Hoja,
}

/// Lo que deja una casa levantada.
pub(crate) struct Levantada {
    /// Las casillas del techo que no se pisan: los huecos de la escalera.
    pub huecos: BTreeSet<(u16, u16)>,
}

/// Levanta una casa en `h` (por fuera) sobre la losa `l`, de `pisos` pisos:
/// paredes, losas y el techo de terraza; las puertas; de `tabiques.0` a
/// `tabiques.1` tabiques que la parten en piezas; y la escalera de adentro,
/// de la planta baja al piso o a la terraza y del piso a la terraza.
#[allow(clippy::too_many_arguments)]
pub(crate) fn levantar(
    p: &mut Plano,
    h: Zona,
    l: u16,
    pisos: u16,
    puertas: &[Puerta],
    tabiques: (usize, usize),
    uso: Uso,
    pendientes: &mut Vec<Pendiente>,
    azar: &mut dyn FuenteAzar,
) -> Result<Levantada, ErrorEncuentro> {
    let interior = Zona::nueva(h.x0 + 1, h.y0 + 1, h.x1 - 1, h.y1 - 1);
    let techo = l + PISO * pisos;
    // Paredes hasta el techo, losas de cada piso y el techo de terraza.
    for y in h.y0..=h.y1 {
        for x in h.x0..=h.x1 {
            let pared = !interior.contiene(x, y);
            for z in l + 1..techo {
                let losa = (z - l).is_multiple_of(PISO);
                p.poner(
                    Posicion { x, y, z },
                    if pared {
                        Celda::Muro
                    } else if losa {
                        Celda::Suelo
                    } else {
                        Celda::Aire
                    },
                );
            }
            p.poner(Posicion { x, y, z: techo }, Celda::Suelo);
        }
    }
    let mut adentro_de_puertas = BTreeSet::new();
    for pu in puertas {
        let (c, d) = (pu.en, pu.hacia);
        p.poner(en(c, l + 1), Celda::Aire);
        p.poner(en(c, l + 2), Celda::Aire);
        if let Some(a) = vecina(c, (-d.0, -d.1)) {
            adentro_de_puertas.insert(a);
        }
    }
    // Las piezas: un tabique a lo largo del lado más largo y, a veces, otro
    // en una de las mitades. Ninguno pasa junto a una puerta.
    let mut planta: BTreeSet<(u16, u16)> = (interior.x0..=interior.x1)
        .flat_map(|x| (interior.y0..=interior.y1).map(move |y| (x, y)))
        .collect();
    let mut piezas = vec![interior];
    for _ in 0..entre(azar, (tabiques.0 as u16, tabiques.1 as u16))? {
        let Some((k, &z)) = piezas
            .iter()
            .enumerate()
            .max_by_key(|(_, z)| (z.x1 - z.x0).max(z.y1 - z.y0))
        else {
            break;
        };
        let (w, alto) = (z.x1 - z.x0 + 1, z.y1 - z.y0 + 1);
        let a_lo_ancho = w >= alto;
        if w.max(alto) < PARTIR {
            break;
        }
        let linea: Vec<(u16, u16)> = if a_lo_ancho {
            let x = z.x0 + w / 2;
            (z.y0..=z.y1).map(|y| (x, y)).collect()
        } else {
            let y = z.y0 + alto / 2;
            (z.x0..=z.x1).map(|x| (x, y)).collect()
        };
        if linea.iter().any(|c| adentro_de_puertas.contains(c)) {
            continue;
        }
        let paso = linea[sortear(azar, linea.len())?];
        let mut sin = planta.clone();
        for c in &linea {
            if *c != paso {
                sin.remove(c);
            }
        }
        if !unidas(&sin) {
            continue;
        }
        for &c in &linea {
            if c != paso {
                p.poner(en(c, l + 1), Celda::Muro);
                p.poner(en(c, l + 2), Celda::Muro);
            }
        }
        planta = sin;
        let (a, b) = if a_lo_ancho {
            let x = z.x0 + w / 2;
            (
                Zona::nueva(z.x0, z.y0, x - 1, z.y1),
                Zona::nueva(x + 1, z.y0, z.x1, z.y1),
            )
        } else {
            let y = z.y0 + alto / 2;
            (
                Zona::nueva(z.x0, z.y0, z.x1, y - 1),
                Zona::nueva(z.x0, y + 1, z.x1, z.y1),
            )
        };
        piezas.remove(k);
        piezas.push(a);
        piezas.push(b);
    }
    let espacio = p.espacio_entre("casa", interior, l + 1, l + PISO);
    p.uso(espacio, uso);
    for pu in puertas {
        pendientes.push(Pendiente::Puerta {
            casa: espacio,
            en: en(pu.en, l + 1),
            hoja: pu.hoja,
        });
    }

    // La escalera de adentro: de la planta baja al piso o a la terraza; y
    // del piso a la terraza.
    let mut huecos = BTreeSet::new();
    let alto_piso = (pisos == 2).then(|| {
        let e = p.espacio_entre("piso", interior, l + PISO + 1, l + 2 * PISO);
        p.uso(e, Uso::Aposentos);
        e
    });
    let mut evitar: BTreeSet<(u16, u16)> = adentro_de_puertas.clone();
    let tramos = tramo_de_escalera(&planta, &evitar, azar)?;
    let mut subida = None;
    for s in tramos {
        let mut resto = planta.clone();
        resto.remove(&s[1]);
        resto.remove(&s[2]);
        if unidas(&resto) {
            subida = Some(s);
            break;
        }
    }
    if let Some(s) = subida {
        let recorrido = s
            .iter()
            .zip(0u16..)
            .map(|(&c, k)| en(c, l + 1 + k))
            .collect();
        pendientes.push(Pendiente::Escalera {
            desde: Some(espacio),
            hasta: alto_piso,
            recorrido,
        });
        // La escalera abre la losa sobre sus tres primeros escalones.
        huecos.extend([s[0], s[1], s[2]]);
        if alto_piso.is_some() {
            // Arriba: el piso entero, sin los huecos de la escalera.
            let arriba: BTreeSet<(u16, u16)> = (interior.x0..=interior.x1)
                .flat_map(|x| (interior.y0..=interior.y1).map(move |y| (x, y)))
                .filter(|c| !huecos.contains(c))
                .collect();
            evitar.clear();
            evitar.insert(s[3]);
            for t in tramo_de_escalera(&arriba, &evitar, azar)? {
                let mut resto = arriba.clone();
                resto.remove(&t[1]);
                resto.remove(&t[2]);
                if unidas(&resto) {
                    let recorrido = t
                        .iter()
                        .zip(0u16..)
                        .map(|(&c, k)| en(c, l + PISO + 1 + k))
                        .collect();
                    pendientes.push(Pendiente::Escalera {
                        desde: alto_piso,
                        hasta: None,
                        recorrido,
                    });
                    huecos.extend([t[0], t[1], t[2]]);
                    break;
                }
            }
        }
    }
    // Ventanas en el piso de arriba, a la calle.
    if pisos == 2 {
        for pu in puertas {
            p.ventana(en(pu.en, l + PISO + 1));
        }
    }
    Ok(Levantada { huecos })
}

/// Lo que se conecta cuando ya están los espacios de la calle.
pub(crate) enum Pendiente {
    /// La puerta de una casa: la conexión con la calle de enfrente.
    Puerta {
        casa: IdEspacio,
        en: Posicion,
        hoja: Hoja,
    },
    /// Una escalera; `None` es el espacio de la calle en ese extremo.
    Escalera {
        desde: Option<IdEspacio>,
        hasta: Option<IdEspacio>,
        recorrido: Vec<Posicion>,
    },
}

/// Las casillas de una fila de cuatro, en línea o doblando al final, dentro
/// de `libres`, sin pasar por `evitar`.
pub(crate) fn tramo_de_escalera(
    libres: &BTreeSet<(u16, u16)>,
    evitar: &BTreeSet<(u16, u16)>,
    azar: &mut dyn FuenteAzar,
) -> Result<Vec<[(u16, u16); 4]>, ErrorEncuentro> {
    let ok = |c: &(u16, u16)| libres.contains(c) && !evitar.contains(c);
    let mut v = vec![];
    for &c in libres {
        for d in LADOS {
            let paso = |c: (u16, u16), d: (i32, i32)| {
                Some((
                    u16::try_from(i32::from(c.0) + d.0).ok()?,
                    u16::try_from(i32::from(c.1) + d.1).ok()?,
                ))
            };
            let (Some(s1), Some(s2)) = (paso(c, d), paso(c, (2 * d.0, 2 * d.1))) else {
                continue;
            };
            let mut finales = vec![paso(s2, d)];
            finales.push(paso(s2, (d.1, d.0)));
            finales.push(paso(s2, (-d.1, -d.0)));
            for s3 in finales.into_iter().flatten() {
                let s = [c, s1, s2, s3];
                if s.iter().all(ok) {
                    v.push(s);
                }
            }
        }
    }
    // Barajadas, para no elegir siempre la misma esquina.
    for i in (1..v.len()).rev() {
        let j = sortear(azar, i + 1)?;
        v.swap(i, j);
    }
    Ok(v)
}

/// Si todas las casillas se tocan entre sí.
pub(crate) fn unidas(celdas: &BTreeSet<(u16, u16)>) -> bool {
    let Some(&inicio) = celdas.iter().next() else {
        return true;
    };
    let mut vistas = BTreeSet::from([inicio]);
    let mut cola = VecDeque::from([inicio]);
    while let Some(c) = cola.pop_front() {
        for (dx, dy) in LADOS {
            let (Ok(x), Ok(y)) = (
                u16::try_from(i32::from(c.0) + dx),
                u16::try_from(i32::from(c.1) + dy),
            ) else {
                continue;
            };
            if celdas.contains(&(x, y)) && vistas.insert((x, y)) {
                cola.push_back((x, y));
            }
        }
    }
    vistas.len() == celdas.len()
}

/// Conecta lo pendiente cuando ya están los espacios de la calle: las
/// puertas (tres de cada cuatro con una puerta cerrada y una ventana al
/// lado) y las escaleras.
pub(crate) fn conectar(
    p: &mut Plano,
    pendientes: Vec<Pendiente>,
    azar: &mut dyn FuenteAzar,
) -> Result<(), ErrorEncuentro> {
    let calle_en = |p: &Plano, q: Posicion| p.espacio_en(q).ok_or("casilla sin espacio");
    for pendiente in pendientes {
        match pendiente {
            Pendiente::Puerta { casa, en, hoja } => {
                // La calle de enfrente: la casilla vecina que no es de la casa.
                let afuera = LADOS
                    .iter()
                    .filter_map(|&(dx, dy)| {
                        Some(Posicion {
                            x: u16::try_from(i32::from(en.x) + dx).ok()?,
                            y: u16::try_from(i32::from(en.y) + dy).ok()?,
                            z: en.z,
                        })
                    })
                    .find(|q| p.pisable(*q) && p.espacio_en(*q) != Some(casa))
                    .ok_or("puerta sin calle enfrente")?;
                let c = p.conexion(calle_en(p, afuera)?, casa, vec![en]);
                let con_hoja = match hoja {
                    Hoja::Siempre => true,
                    Hoja::AVeces => sortear(azar, 4)? != 0,
                    Hoja::Sin => false,
                };
                if con_hoja {
                    p.puerta_de(c, TipoPuerta::Calle)?;
                }
                if hoja == Hoja::AVeces {
                    ventana_junto(p, en);
                }
            }
            Pendiente::Escalera {
                desde,
                hasta,
                recorrido,
            } => {
                let (Some(&a), Some(&b)) = (recorrido.first(), recorrido.last()) else {
                    continue;
                };
                let desde = match desde {
                    Some(e) => e,
                    None => calle_en(p, a)?,
                };
                // El final se pisa recién cuando está la escalera: su
                // espacio es el de la calle o el del piso.
                let hasta = match hasta {
                    Some(e) => e,
                    None => calle_en(p, b)?,
                };
                p.escalera(recorrido, (desde, hasta));
            }
        }
    }
    Ok(())
}

/// Una ventana en la misma pared que la puerta, a dos casillas.
fn ventana_junto(p: &mut Plano, puerta: Posicion) {
    let Posicion { x, y, z } = puerta;
    for (dx, dy) in [(2i32, 0i32), (-2, 0), (0, 2), (0, -2)] {
        let (Ok(wx), Ok(wy)) = (
            u16::try_from(i32::from(x) + dx),
            u16::try_from(i32::from(y) + dy),
        ) else {
            continue;
        };
        let en = |x: u16, y: u16| Posicion { x, y, z };
        let lados = if dx != 0 {
            [en(wx, wy.wrapping_sub(1)), en(wx, wy + 1)]
        } else {
            [en(wx.wrapping_sub(1), wy), en(wx + 1, wy)]
        };
        if p.celda(en(wx, wy)) == Some(Celda::Muro)
            && lados.iter().all(|&q| p.celda(q) == Some(Celda::Aire))
        {
            p.ventana(en(wx, wy));
            return;
        }
    }
}
