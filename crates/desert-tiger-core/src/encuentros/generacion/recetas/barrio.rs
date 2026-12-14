//! Barrios de un asentamiento (diseño, 4.1, «Ciudad»; contrato 15, 4.5, plan
//! 070). El barrio viejo levanta primero las casas, donde cada uno quiso, y
//! las calles son lo que queda; el ordenado traza calles anchas y parte las
//! manzanas en casas. Las casas tienen interior y una puerta a la calle.
use super::super::super::*;
use super::super::Uso;
use super::super::plano::{Plano, Zona};
use super::calles::entre;
use std::collections::VecDeque;

/// Qué barrio del asentamiento toca (contrato 15, 4.5).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Barrio {
    /// Donde empezó: callejuelas angostas y chuecas entre casas sueltas.
    Viejo,
    /// Donde se extendió con dinero: calles anchas entre manzanas.
    Ordenado,
}

/// Casa del barrio viejo: ancho y alto, con los muros.
const CASA_ANCHO: (u16, u16) = (4, 7);
const CASA_ALTO: (u16, u16) = (4, 6);
/// Intentos de colocar una casa más antes de dar el barrio por lleno.
const INTENTOS: usize = 300;
/// Manzana del barrio ordenado y ancho de sus calles.
const MANZANA: (u16, u16) = (6, 10);
const CALLES_ANCHAS: [u16; 2] = [2, 3];
/// Cuánto corre una franja de manzanas sus cortes, como mucho.
const CORRIMIENTO: usize = 3;
/// Interior desde el que la casa tiene dos piezas.
const DOS_PIEZAS: u16 = 5;

/// Una casa con interior: su espacio y su puerta, la casilla del muro que da
/// a la calle.
pub(crate) struct Casa {
    pub espacio: IdEspacio,
    pub puerta: (u16, u16),
}

/// Lo que dejó un barrio: las casas con interior y la calle.
pub(crate) struct Levantado {
    pub casas: Vec<Casa>,
    /// Las casillas de calle del barrio: lo libre que se conecta.
    pub calle: BTreeSet<(u16, u16)>,
}

fn tocan(a: Zona, b: Zona, margen: u16) -> bool {
    a.x0 <= b.x1 + margen && b.x0 <= a.x1 + margen && a.y0 <= b.y1 + margen && b.y0 <= a.y1 + margen
}

/// Levanta las casas de `barrio` en `zona`, que ya es suelo, sin tocar
/// `reservas`. Lo que no se conecta con `semillas` (casillas de calle) se
/// rellena de muro. Las casas con interior quedan con su espacio, registrado
/// antes que los de la calle para que la casa gane donde se superponen.
pub(crate) fn levantar(
    p: &mut Plano,
    zona: Zona,
    barrio: Barrio,
    reservas: &[Zona],
    semillas: &[(u16, u16)],
    azar: &mut dyn FuenteAzar,
) -> Result<Levantado, ErrorEncuentro> {
    let huellas = match barrio {
        Barrio::Viejo => sueltas(zona, reservas, azar)?,
        Barrio::Ordenado => ordenadas(zona, reservas, azar)?,
    };
    for &h in &huellas {
        p.rellenar(h, Celda::Muro);
    }
    let libre = |x: u16, y: u16| zona.contiene(x, y) && !huellas.iter().any(|h| h.contiene(x, y));
    // Lo que queda encerrado entre casas se rellena.
    let calle = conectadas(zona, &libre, semillas);
    for y in zona.y0..=zona.y1 {
        for x in zona.x0..=zona.x1 {
            if libre(x, y) && !calle.contains(&(x, y)) {
                p.rellenar(Zona::casilla(x, y), Celda::Muro);
            }
        }
    }
    let mut casas = vec![];
    for &h in &huellas {
        if let Some(casa) = vaciar(p, h, &calle, azar)? {
            casas.push(casa);
        }
    }
    Ok(Levantado { casas, calle })
}

/// Las casillas libres que se alcanzan desde las semillas.
fn conectadas(
    zona: Zona,
    libre: &impl Fn(u16, u16) -> bool,
    semillas: &[(u16, u16)],
) -> BTreeSet<(u16, u16)> {
    let mut vistas: BTreeSet<(u16, u16)> = semillas
        .iter()
        .copied()
        .filter(|&(x, y)| libre(x, y))
        .collect();
    let mut cola: VecDeque<(u16, u16)> = vistas.iter().copied().collect();
    while let Some((x, y)) = cola.pop_front() {
        for (dx, dy) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)] {
            let (nx, ny) = (i32::from(x) + dx, i32::from(y) + dy);
            if nx < i32::from(zona.x0) || ny < i32::from(zona.y0) {
                continue;
            }
            let q = (nx as u16, ny as u16);
            if libre(q.0, q.1) && vistas.insert(q) {
                cola.push_back(q);
            }
        }
    }
    vistas
}

/// Barrio viejo: casas de a una, donde caben, con al menos una casilla entre
/// casa y casa.
fn sueltas(
    zona: Zona,
    reservas: &[Zona],
    azar: &mut dyn FuenteAzar,
) -> Result<Vec<Zona>, ErrorEncuentro> {
    let mut casas: Vec<Zona> = vec![];
    for _ in 0..INTENTOS {
        let (w, h) = (entre(azar, CASA_ANCHO)?, entre(azar, CASA_ALTO)?);
        if zona.x1 - zona.x0 + 1 < w || zona.y1 - zona.y0 + 1 < h {
            continue;
        }
        let x = entre(azar, (zona.x0, zona.x1 + 1 - w))?;
        let y = entre(azar, (zona.y0, zona.y1 + 1 - h))?;
        let casa = Zona::nueva(x, y, x + w - 1, y + h - 1);
        // Una o dos casillas de calle: a veces se pide una más de margen.
        let margen = 1 + u16::from(sortear(azar, 3)? == 0);
        if casas.iter().any(|&c| tocan(c, casa, margen))
            || reservas.iter().any(|&r| tocan(r, casa, 1))
        {
            continue;
        }
        casas.push(casa);
    }
    Ok(casas)
}

/// Tramos alternados de manzana y calle a lo largo de `[desde, hasta]`.
fn franjas(
    azar: &mut dyn FuenteAzar,
    desde: u16,
    hasta: u16,
) -> Result<Vec<(u16, u16, bool)>, ErrorEncuentro> {
    let mut v = vec![];
    let mut x = desde;
    let mut manzana = true;
    while x <= hasta {
        let largo = if manzana {
            entre(azar, MANZANA)?
        } else {
            CALLES_ANCHAS[sortear(azar, CALLES_ANCHAS.len())?]
        };
        let fin = (x + largo - 1).min(hasta);
        v.push((x, fin, manzana));
        x = fin + 1;
        manzana = !manzana;
    }
    Ok(v)
}

/// Barrio ordenado: manzanas entre calles anchas; cada franja corre sus
/// cortes, y cada manzana se parte en una a cuatro casas que comparten muro.
fn ordenadas(
    zona: Zona,
    reservas: &[Zona],
    azar: &mut dyn FuenteAzar,
) -> Result<Vec<Zona>, ErrorEncuentro> {
    let columnas = franjas(azar, zona.x0, zona.x1)?;
    let filas = franjas(azar, zona.y0, zona.y1)?;
    let mut casas = vec![];
    for &(y0, y1, manzana) in &filas {
        if !manzana {
            continue;
        }
        let corrido = sortear(azar, CORRIMIENTO)? as u16;
        for &(x0, x1, manzana) in &columnas {
            if !manzana {
                continue;
            }
            let (x0, x1) = (x0 + corrido, (x1 + corrido).min(zona.x1));
            if x1 < x0 + CASA_ANCHO.0 - 1 || y1 < y0 + CASA_ALTO.0 - 1 {
                continue;
            }
            let m = Zona::nueva(x0, y0, x1, y1);
            if reservas.iter().any(|&r| tocan(r, m, 1)) {
                continue;
            }
            casas.extend(partir(m, azar)?);
        }
    }
    Ok(casas)
}

/// Parte una manzana en dos a lo largo de cada lado que lo permite, con el
/// muro compartido.
fn partir(m: Zona, azar: &mut dyn FuenteAzar) -> Result<Vec<Zona>, ErrorEncuentro> {
    let corte =
        |a: u16, b: u16, azar: &mut dyn FuenteAzar| -> Result<Option<u16>, ErrorEncuentro> {
            // Cada mitad mide al menos 4 con el muro compartido.
            if b < a + 6 || sortear(azar, 3)? == 0 {
                return Ok(None);
            }
            Ok(Some(entre(azar, (a + 3, b - 3))?))
        };
    let xs = match corte(m.x0, m.x1, azar)? {
        Some(c) => vec![(m.x0, c), (c, m.x1)],
        None => vec![(m.x0, m.x1)],
    };
    let ys = match corte(m.y0, m.y1, azar)? {
        Some(c) => vec![(m.y0, c), (c, m.y1)],
        None => vec![(m.y0, m.y1)],
    };
    Ok(xs
        .iter()
        .flat_map(|&(x0, x1)| ys.iter().map(move |&(y0, y1)| Zona::nueva(x0, y0, x1, y1)))
        .collect())
}

/// Vacía la casa si tiene lugar adentro y un muro que dé a la calle: el
/// interior es suelo, con un tabique si es largo, y la puerta queda abierta
/// en el muro. Si no, la casa sigue maciza.
fn vaciar(
    p: &mut Plano,
    h: Zona,
    calle: &BTreeSet<(u16, u16)>,
    azar: &mut dyn FuenteAzar,
) -> Result<Option<Casa>, ErrorEncuentro> {
    if h.x1 < h.x0 + 3 || h.y1 < h.y0 + 3 {
        return Ok(None);
    }
    let interior = Zona::nueva(h.x0 + 1, h.y0 + 1, h.x1 - 1, h.y1 - 1);
    // Casillas del muro, sin las esquinas, con la calle justo afuera.
    let mut puertas = vec![];
    for x in interior.x0..=interior.x1 {
        if h.y0 > 0 && calle.contains(&(x, h.y0 - 1)) {
            puertas.push((x, h.y0));
        }
        if calle.contains(&(x, h.y1 + 1)) {
            puertas.push((x, h.y1));
        }
    }
    for y in interior.y0..=interior.y1 {
        if h.x0 > 0 && calle.contains(&(h.x0 - 1, y)) {
            puertas.push((h.x0, y));
        }
        if calle.contains(&(h.x1 + 1, y)) {
            puertas.push((h.x1, y));
        }
    }
    if puertas.is_empty() {
        return Ok(None);
    }
    let puerta = puertas[sortear(azar, puertas.len())?];
    p.rellenar(interior, Celda::Suelo);
    p.rellenar(Zona::casilla(puerta.0, puerta.1), Celda::Suelo);
    // Dos piezas: un tabique a lo ancho, con un paso.
    let (ancho, alto) = (interior.x1 - interior.x0 + 1, interior.y1 - interior.y0 + 1);
    if ancho >= DOS_PIEZAS && ancho >= alto {
        let x = interior.x0 + ancho / 2;
        if puerta.0 != x {
            p.rellenar(Zona::nueva(x, interior.y0, x, interior.y1), Celda::Muro);
            let paso = entre(azar, (interior.y0, interior.y1))?;
            p.rellenar(Zona::casilla(x, paso), Celda::Suelo);
        }
    } else if alto >= DOS_PIEZAS {
        let y = interior.y0 + alto / 2;
        if puerta.1 != y {
            p.rellenar(Zona::nueva(interior.x0, y, interior.x1, y), Celda::Muro);
            let paso = entre(azar, (interior.x0, interior.x1))?;
            p.rellenar(Zona::casilla(paso, y), Celda::Suelo);
        }
    }
    let espacio = p.espacio("casa", interior);
    p.uso(espacio, Uso::Casa);
    Ok(Some(Casa { espacio, puerta }))
}

/// Las puertas de las casas: cada una es una conexión con el espacio de la
/// calle de enfrente, y tres de cada cuatro tienen una puerta cerrada.
pub(crate) fn puertas(
    p: &mut Plano,
    casas: &[Casa],
    espacio_de: impl Fn(u16, u16) -> IdEspacio,
    azar: &mut dyn FuenteAzar,
) -> Result<(), ErrorEncuentro> {
    let z = p.nivel + 1;
    for casa in casas {
        let (x, y) = casa.puerta;
        let c = p.conexion(espacio_de(x, y), casa.espacio, vec![Posicion { x, y, z }]);
        if sortear(azar, 4)? != 0 {
            p.puerta(c)?;
        }
        // Una ventana en la misma pared, a dos casillas de la puerta.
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
                break;
            }
        }
    }
    Ok(())
}
