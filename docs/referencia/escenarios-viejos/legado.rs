//! Las ocho recetas actuales, de coordenadas fijas. Solo construyen terreno,
//! espacios, conexiones, elementos, puntos y referencias. Se van en la etapa 5
//! de la hoja de ruta; donde una herramienta no reproduce el orden de hoy, la
//! receta escribe esa parte directamente.
use super::super::super::*;
use super::super::plano::{Plano, Punto, Zona};

/// Las recetas actuales, de coordenadas fijas.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum RecetaLegado {
    #[default]
    Recinto,
    Campamento,
    Palacio,
    Ciudad,
    Bosque,
    Montana,
    Playa,
    DosAlturas,
}

const ANCHO: u16 = 31;
const ALTO: u16 = 17;
const ALTURA: u16 = 8;

/// Aberturas de los muros del palacio: puerta principal, pasillo de
/// servicio, arco y puerta lateral.
const ABERTURAS_PALACIO: [(u16, u16); 4] = [(11, 8), (11, 14), (21, 8), (21, 2)];

fn en(x: u16, y: u16, z: u16) -> Posicion {
    Posicion { x, y, z }
}

/// Conexión con número fijo, como la numeran hoy el palacio y el campamento.
fn conexion_fija(
    plano: &mut Plano,
    id: u16,
    separa: (u16, u16),
    recorrido: Vec<Posicion>,
    control: Option<IdElementoLocal>,
    salida: bool,
) {
    plano.contexto.conexiones.push(ConexionLocal {
        id: IdConexion(id),
        desde: IdEspacio(separa.0),
        hasta: IdEspacio(separa.1),
        recorrido,
        control,
        salida,
    });
}

pub(crate) fn construir_legado(
    receta: RecetaLegado,
    azar: &mut dyn FuenteAzar,
) -> Result<Plano, ErrorEncuentro> {
    let mut p = Plano::nuevo(ANCHO, ALTO, ALTURA)?;
    let (norte, sur) = if receta == RecetaLegado::Campamento {
        (3 + sortear(azar, 2)? as u16, 11 + sortear(azar, 2)? as u16)
    } else {
        (3, 11)
    };
    terreno(&mut p, receta, norte, sur, azar)?;
    espacios_y_conexiones(&mut p, receta, norte, sur);
    if receta == RecetaLegado::DosAlturas {
        dos_alturas(&mut p);
    }
    p.entrada = en(2, 8, 1);
    p.punto(Punto::Honor, en(27, 8, 1));
    p.referencias = match receta {
        RecetaLegado::Recinto => vec![
            ("entrada", 2, 8),
            ("acceso", 15, 8),
            ("brecha_norte", 15, 7),
            ("brecha_sur", 15, 9),
        ],
        RecetaLegado::Campamento => vec![
            ("entrada", 2, 8),
            ("paso_norte", 20, norte),
            ("paso_sur", 20, sur),
            ("puesto_jefe", 27, 8),
        ],
        _ => vec![("entrada", 2, 8), ("objetivo", 27, 8)],
    }
    .into_iter()
    .map(|(nombre, x, y)| (nombre.to_owned(), en(x, y, 1)))
    .collect();
    p.espacio_entrada = IdEspacio(0);
    // El lugar de honor está en el último espacio: el salón del palacio o el
    // lado de adentro en las demás.
    p.espacio_blanco = IdEspacio(p.contexto.espacios.len() as u16 - 1);
    // El campamento y el palacio legados son asentamientos: todo menos el
    // espacio de la entrada.
    if matches!(receta, RecetaLegado::Campamento | RecetaLegado::Palacio) {
        p.asentamiento = (1..p.contexto.espacios.len() as u16)
            .map(IdEspacio)
            .collect();
    }
    Ok(p)
}

/// La planta: suelo, muros y huecos de cada receta.
fn terreno(
    p: &mut Plano,
    receta: RecetaLegado,
    norte: u16,
    sur: u16,
    azar: &mut dyn FuenteAzar,
) -> Result<(), ErrorEncuentro> {
    let (x1, y1) = (ANCHO - 1, ALTO - 1);
    p.rellenar(Zona::nueva(0, 0, x1, y1), Celda::Suelo);
    if matches!(
        receta,
        RecetaLegado::Recinto | RecetaLegado::Palacio | RecetaLegado::DosAlturas
    ) {
        for borde in [
            Zona::nueva(0, 0, x1, 0),
            Zona::nueva(0, y1, x1, y1),
            Zona::nueva(0, 0, 0, y1),
            Zona::nueva(x1, 0, x1, y1),
        ] {
            p.rellenar(borde, Celda::Muro);
        }
    }
    match receta {
        RecetaLegado::Recinto => {
            p.rellenar(Zona::nueva(15, 0, 15, 7), Celda::Muro);
            p.rellenar(Zona::nueva(15, 9, 15, y1), Celda::Muro);
            p.rellenar(Zona::nueva(7, 3, 9, 5), Celda::Vacio);
            for _ in 0..12 {
                let x = 3 + sortear(azar, 25)? as u16;
                let y = 2 + sortear(azar, 13)? as u16;
                if (7..=10).contains(&y) || x == 15 {
                    continue;
                }
                p.rellenar(Zona::casilla(x, y), Celda::Muro);
            }
        }
        RecetaLegado::Campamento => {
            for y in 0..ALTO {
                if !(norte..=norte + 1).contains(&y) && !(sur..=sur + 1).contains(&y) {
                    p.rellenar(Zona::casilla(20, y), Celda::Vacio);
                }
            }
            for (x0, y0) in [(11, 4), (13, 11), (25, 2), (26, 13)] {
                p.rellenar(Zona::nueva(x0, y0, x0 + 1, y0 + 1), Celda::Muro);
            }
        }
        RecetaLegado::Palacio => {
            // Tres salas. A la intermedia se entra por la puerta principal o
            // por el pasillo de servicio; al salón del tesoro, por el arco o
            // por una puerta lateral.
            for x in [11, 21] {
                p.rellenar(Zona::nueva(x, 1, x, 15), Celda::Muro);
            }
            for (x, y) in ABERTURAS_PALACIO {
                p.rellenar(Zona::casilla(x, y), Celda::Suelo);
            }
            // Columnas que tapan la vista.
            for (x, y) in [(14, 4), (14, 11), (18, 4), (18, 11), (24, 4), (24, 11)] {
                p.rellenar(Zona::nueva(x, y, x + 1, y + 1), Celda::Muro);
            }
        }
        RecetaLegado::Ciudad => {
            for (x0, y0, x1, y1) in [
                (7, 2, 11, 5),
                (7, 11, 11, 14),
                (17, 2, 21, 5),
                (18, 11, 22, 14),
                (25, 2, 28, 5),
            ] {
                p.rellenar(Zona::nueva(x0, y0, x1, y1), Celda::Muro);
            }
        }
        RecetaLegado::Bosque => {
            let desplazamiento = sortear(azar, 2)? as u16;
            for x in [6, 9, 12, 15, 18, 21, 24] {
                for y in [3, 6, 11, 14] {
                    p.rellenar(Zona::casilla(x + desplazamiento, y), Celda::Muro);
                }
            }
        }
        RecetaLegado::Montana => {
            p.rellenar(Zona::nueva(10, 1, 13, 5), Celda::Muro);
            p.rellenar(Zona::nueva(10, 11, 13, 15), Celda::Muro);
            p.rellenar(Zona::nueva(17, 2, 20, 6), Celda::Vacio);
            p.rellenar(Zona::nueva(17, 10, 20, 14), Celda::Vacio);
        }
        RecetaLegado::Playa => {
            p.rellenar(Zona::nueva(5, 13, 29, 15), Celda::Vacio);
            p.rellenar(Zona::nueva(7, 11, 10, 12), Celda::Vacio);
            p.rellenar(Zona::nueva(10, 3, 11, 4), Celda::Muro);
            p.rellenar(Zona::nueva(20, 8, 21, 9), Celda::Muro);
        }
        RecetaLegado::DosAlturas => {}
    }
    Ok(())
}

fn espacios_y_conexiones(p: &mut Plano, receta: RecetaLegado, norte: u16, sur: u16) {
    let (x1, y1) = (ANCHO - 1, ALTO - 1);
    let umbral = match receta {
        RecetaLegado::Palacio => 11,
        // La orilla de entrada incluye la columna del barranco y sus pasos.
        RecetaLegado::Campamento => 20,
        _ => 15,
    };
    let (entrada, objetivo) = match receta {
        RecetaLegado::Campamento => ("orilla de entrada", "campamento"),
        RecetaLegado::Palacio => ("entrada", "salón intermedio"),
        _ => ("entrada", "objetivo"),
    };
    p.espacio(entrada, Zona::nueva(0, 0, umbral, y1));
    if receta == RecetaLegado::Palacio {
        p.espacio(objetivo, Zona::nueva(umbral + 1, 0, 21, y1));
        p.espacio("salón del objetivo", Zona::nueva(22, 0, x1, y1));
        conexion_fija(p, 2, (1, 2), vec![en(21, 8, 1)], None, false);
        conexion_fija(p, 3, (0, 1), vec![en(11, 14, 1)], None, false);
        conexion_fija(
            p,
            4,
            (1, 2),
            vec![en(21, 2, 1)],
            Some(IdElementoLocal(1)),
            false,
        );
        for (id, conexion, x, y) in [(0, 0, 11, 8), (1, 4, 21, 2)] {
            p.elementos.push(ElementoLocal {
                id: IdElementoLocal(id),
                clase: ClaseElemento::PuertaManual {
                    conexion: IdConexion(conexion),
                    estado: EstadoPuerta::Cerrada,
                },
                posicion: en(x, y, 1),
                alto: 2,
                definido: true,
            });
        }
        conexion_fija(
            p,
            0,
            (0, 1),
            vec![en(11, 8, 1)],
            Some(IdElementoLocal(0)),
            false,
        );
    } else {
        p.espacio(objetivo, Zona::nueva(umbral + 1, 0, x1, y1));
    }
    if receta == RecetaLegado::Campamento {
        // Una conexión por cada hueco del barranco.
        for (conexion, y0) in [(0, norte), (2, sur)] {
            let casillas = vec![en(20, y0, 1), en(20, y0 + 1, 1)];
            conexion_fija(p, conexion, (0, 1), casillas, None, false);
        }
    } else if receta != RecetaLegado::Palacio {
        conexion_fija(p, 0, (0, 1), vec![en(15, 8, 1)], None, false);
    }
    conexion_fija(p, 1, (0, 0), vec![en(2, 8, 1)], None, true);
}

/// Plataforma en z 3 con escalera cardinal hasta pies en z 4.
fn dos_alturas(p: &mut Plano) {
    // Cuatro pilares sostienen la plataforma sin cerrar la planta baja.
    p.plataforma(
        Zona::nueva(18, 5, 27, 11),
        3,
        &[(18, 5), (27, 5), (18, 11), (27, 11)],
    );
    // Cerramiento superior con un acceso ancho frente a la escalera.
    for z in 4..=5 {
        for y in 5..=11 {
            for x in 18..=27 {
                if (y == 5 || y == 11 || x == 27 || x == 18) && !(x == 18 && (7..=9).contains(&y)) {
                    p.poner(en(x, y, z), Celda::Muro);
                }
            }
        }
    }
    p.escalera(
        vec![en(15, 8, 1), en(16, 8, 2), en(17, 8, 3), en(18, 8, 4)],
        (IdEspacio(0), IdEspacio(1)),
    );
}

/// El tipo que representa cada receta actual, para las pruebas que la usan
/// directamente.
#[cfg(test)]
pub(crate) fn tipo_representado(receta: RecetaLegado) -> super::super::tipo::TipoEscenario {
    use super::super::tipo::{Asentamiento as A, Terreno as T, TipoEscenario};
    let (terreno, asentamiento) = match receta {
        RecetaLegado::Recinto => (T::Descampado, A::Ninguno),
        RecetaLegado::Campamento => (T::Ladera, A::Campamento),
        RecetaLegado::Palacio | RecetaLegado::DosAlturas => (T::Calles, A::Palacio),
        RecetaLegado::Ciudad => (T::Calles, A::Ninguno),
        RecetaLegado::Bosque => (T::Bosque, A::Ninguno),
        RecetaLegado::Montana => (T::Ladera, A::Ninguno),
        RecetaLegado::Playa => (T::Costa, A::Ninguno),
    };
    TipoEscenario {
        terreno,
        asentamiento,
    }
}
