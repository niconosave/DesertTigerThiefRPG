//! Descampado: terreno abierto con obstáculos sueltos (diseño, 4.1). Mide 31 ×
//! 17 y deja la entrada al oeste y el lugar de honor al este, para que la
//! colocación transitoria de las etapas 2 y 3 siga sirviendo.
use super::super::super::*;
use super::super::plano::{Plano, Punto, Zona};
use super::super::tipo::Ambiente;
use super::fondo::{self, Fondo};

const ANCHO: u16 = 31;
const ALTO: u16 = 17;
const ALTURA: u16 = 8;
/// Rocas cada cien casillas; el doble si el lugar es rocoso.
const ROCAS: usize = 4;

pub(crate) fn construir(
    ambiente: &BTreeSet<Ambiente>,
    azar: &mut dyn FuenteAzar,
) -> Result<Plano, ErrorEncuentro> {
    let mut p = Plano::nuevo(ANCHO, ALTO, ALTURA)?;
    let (x1, y1) = (ANCHO - 1, ALTO - 1);
    p.rellenar(Zona::nueva(0, 0, x1, y1), Celda::Suelo);
    let rocas = if ambiente.contains(&Ambiente::Rocoso) {
        2 * ROCAS
    } else {
        ROCAS
    };
    let entrada = Posicion { x: 2, y: 8, z: 1 };
    let honor = Posicion { x: 27, y: 8, z: 1 };
    // La franja central queda libre: por ahí llegan el grupo y los defensores.
    p.dispersar(
        Celda::Muro,
        Zona::nueva(5, 1, x1 - 1, y1 - 1),
        rocas,
        &[Zona::nueva(0, 7, x1, 9)],
        azar,
    )?;
    let umbral = 15;
    let lejos = p.espacio("entrada", Zona::nueva(0, 0, umbral, y1));
    let cerca = p.espacio("objetivo", Zona::nueva(umbral + 1, 0, x1, y1));
    p.conexion(
        lejos,
        cerca,
        vec![Posicion {
            x: umbral,
            ..entrada
        }],
    );
    let salida = p.conexion(lejos, lejos, vec![entrada]);
    if let Some(c) = p.contexto.conexiones.iter_mut().find(|c| c.id == salida) {
        c.salida = true;
    }
    p.entrada = entrada;
    p.punto(Punto::Honor, honor);
    p.referencias = vec![("entrada".into(), entrada), ("objetivo".into(), honor)];
    p.espacio_entrada = lejos;
    p.espacio_blanco = cerca;
    Ok(p)
}

/// Un descampado de `ancho × alto` con rocas sueltas, para un campamento:
/// nada toca `evitar`.
pub(crate) fn trazar(
    ancho: u16,
    alto: u16,
    ambiente: &BTreeSet<Ambiente>,
    evitar: Option<Zona>,
    azar: &mut dyn FuenteAzar,
) -> Result<Fondo, ErrorEncuentro> {
    let mut f = Fondo::llano(ancho, alto, ambiente);
    let respetar: Vec<Zona> = evitar.into_iter().collect();
    f.sembrar(fondo::rocas(ambiente), &respetar, azar)?;
    Ok(f)
}
