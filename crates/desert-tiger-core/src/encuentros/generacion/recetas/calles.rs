//! Calles: manzanas de casas separadas por calles y callejones, con una plaza
//! (diseño, 4.1). Se dibuja con la entrada al oeste y la plaza hacia el este,
//! y al final se orienta al azar.
use super::super::super::*;
use super::super::plano::{Plano, Punto, Zona};
use super::super::tipo::Ambiente;

const ALTURA: u16 = 8;
const ANCHO: (u16, u16) = (36, 44);
const ALTO: (u16, u16) = (22, 28);
/// Lado de una manzana.
const MANZANA: (u16, u16) = (4, 7);
/// Ancho de cada tramo de calle: callejón de una casilla o calle de dos o
/// tres.
const CALLES: [u16; 4] = [1, 2, 2, 3];
/// Filas de agua del puerto, al norte, y del muelle que entra en ella.
pub(super) const AGUA: u16 = 3;
/// Filas del malecón entre el agua y las casas.
const MALECON: u16 = 2;

/// Un número entre los extremos, incluidos.
pub(super) fn entre(azar: &mut dyn FuenteAzar, (a, b): (u16, u16)) -> Result<u16, ErrorEncuentro> {
    Ok(a + sortear(azar, usize::from(b - a + 1))? as u16)
}

/// Tramo de una dirección: de `inicio` a `fin`, incluidos.
#[derive(Clone, Copy, Debug)]
pub(super) struct Tramo {
    pub inicio: u16,
    pub fin: u16,
    pub calle: bool,
}
impl Tramo {
    pub(super) fn medio(self) -> u16 {
        (self.inicio + self.fin) / 2
    }
}

/// Manzanas y calles alternadas a lo largo de `[desde, hasta]`, empezando
/// por una manzana. La última llega hasta `hasta`.
fn tramos(azar: &mut dyn FuenteAzar, desde: u16, hasta: u16) -> Result<Vec<Tramo>, ErrorEncuentro> {
    let mut v = vec![];
    let mut x = desde;
    while x <= hasta {
        let lado = entre(azar, MANZANA)?;
        let fin = (x + lado - 1).min(hasta);
        v.push(Tramo {
            inicio: x,
            fin,
            calle: false,
        });
        x = fin + 1;
        if x > hasta {
            break;
        }
        let ancho = CALLES[sortear(azar, CALLES.len())?];
        let fin = (x + ancho - 1).min(hasta);
        v.push(Tramo {
            inicio: x,
            fin,
            calle: true,
        });
        x = fin + 1;
    }
    Ok(v)
}

/// Cuadrícula de manzanas en la zona: columnas y filas alternan casas y
/// calles. Devuelve los tramos de columnas y de filas.
pub(super) fn manzanas(
    p: &mut Plano,
    zona: Zona,
    azar: &mut dyn FuenteAzar,
) -> Result<(Vec<Tramo>, Vec<Tramo>), ErrorEncuentro> {
    let columnas = tramos(azar, zona.x0, zona.x1)?;
    let filas = tramos(azar, zona.y0, zona.y1)?;
    for c in columnas.iter().filter(|t| !t.calle) {
        for f in filas.iter().filter(|t| !t.calle) {
            p.rellenar(Zona::nueva(c.inicio, f.inicio, c.fin, f.fin), Celda::Muro);
        }
    }
    Ok((columnas, filas))
}

/// Agua al norte, con un muelle de una casilla que entra en ella desde la
/// columna `muelle`.
pub(super) fn puerto(p: &mut Plano, muelle: u16) {
    p.rellenar(Zona::nueva(0, 0, p.ancho - 1, AGUA - 1), Celda::Vacio);
    p.rellenar(Zona::nueva(muelle, 0, muelle, AGUA - 1), Celda::Suelo);
}

/// Puestos de mercado en la plaza: hileras de una casilla con pasillos entre
/// ellas, salvo junto a `libre`.
pub(super) fn mercado(p: &mut Plano, plaza: Zona, libre: Posicion) {
    for y in plaza.y0 + 1..plaza.y1 {
        for x in plaza.x0 + 1..plaza.x1 {
            let lejos = x.abs_diff(libre.x) > 1 || y.abs_diff(libre.y) > 1;
            if lejos && (x - plaza.x0) % 3 == 1 && (y - plaza.y0) % 2 == 1 {
                p.rellenar(Zona::casilla(x, y), Celda::Muro);
            }
        }
    }
}

/// La salida del grupo: una conexión del espacio de la entrada consigo
/// mismo, sobre la casilla de la entrada.
pub(super) fn salida(p: &mut Plano, espacio: IdEspacio, entrada: Posicion) {
    let salida = p.conexion(espacio, espacio, vec![entrada]);
    if let Some(c) = p.contexto.conexiones.iter_mut().find(|c| c.id == salida) {
        c.salida = true;
    }
}

pub(crate) fn construir(
    ambiente: &BTreeSet<Ambiente>,
    azar: &mut dyn FuenteAzar,
) -> Result<Plano, ErrorEncuentro> {
    let ancho = entre(azar, ANCHO)?;
    let alto = entre(azar, ALTO)?;
    let orilla = if ambiente.contains(&Ambiente::Puerto) {
        AGUA + MALECON
    } else {
        0
    };
    let mut p = Plano::nuevo(ancho, alto + orilla, ALTURA)?;
    let (x1, y1) = (ancho - 1, alto + orilla - 1);
    p.rellenar(Zona::nueva(0, 0, x1, y1), Celda::Suelo);
    let (columnas, filas) = manzanas(&mut p, Zona::nueva(0, orilla, x1, y1), azar)?;

    // La plaza: una manzana de la mitad este. Las manzanas son los tramos
    // pares, así que la de dos tramos antes también es una manzana.
    let candidatas: Vec<usize> = columnas
        .iter()
        .enumerate()
        .filter(|(i, t)| !t.calle && *i >= 2 && t.inicio >= ancho / 2)
        .map(|(i, _)| i)
        .collect();
    if candidatas.is_empty() {
        return Err("calles sin manzana para la plaza".into());
    }
    let i = candidatas[sortear(azar, candidatas.len())?];
    let bloques: Vec<&Tramo> = filas.iter().filter(|t| !t.calle).collect();
    let fila = *bloques[sortear(azar, bloques.len())?];
    let columna = columnas[i];
    let plaza = Zona::nueva(columna.inicio, fila.inicio, columna.fin, fila.fin);
    p.rellenar(plaza, Celda::Suelo);
    let honor = Posicion {
        x: columna.medio(),
        y: fila.medio(),
        z: 1,
    };
    if ambiente.contains(&Ambiente::Mercado) {
        mercado(&mut p, plaza, honor);
    }

    // El umbral corta la columna de manzanas al oeste de la plaza: las
    // calles que lo cruzan son los accesos a la plaza.
    let umbral = columnas[i - 2].medio();
    let afuera = p.espacio("calles", Zona::nueva(0, 0, umbral - 1, y1));
    let adentro = p.espacio("plaza", Zona::nueva(umbral, 0, x1, y1));
    for f in filas.iter().filter(|t| t.calle) {
        let recorrido = (f.inicio..=f.fin)
            .map(|y| Posicion { x: umbral, y, z: 1 })
            .collect();
        p.conexion(afuera, adentro, recorrido);
    }
    if orilla > 0 {
        let malecon = (AGUA..orilla)
            .map(|y| Posicion { x: umbral, y, z: 1 })
            .collect();
        p.conexion(afuera, adentro, malecon);
        let muelle = entre(azar, (1, umbral - 1))?;
        puerto(&mut p, muelle);
    }

    // La entrada, en el borde oeste, sobre la calle más cercana al medio.
    let medio = (orilla + y1) / 2;
    let calle = filas
        .iter()
        .filter(|t| t.calle)
        .min_by_key(|t| t.medio().abs_diff(medio))
        .ok_or("calles sin calles")?;
    let entrada = Posicion {
        x: 0,
        y: calle.medio(),
        z: 1,
    };
    salida(&mut p, afuera, entrada);
    p.entrada = entrada;
    p.punto(Punto::Honor, honor);
    p.referencias = vec![("entrada".into(), entrada), ("objetivo".into(), honor)];
    p.espacio_entrada = afuera;
    p.espacio_blanco = adentro;
    p.orientar(azar)?;
    Ok(p)
}
