use std::{
    fs::File,
    io::{self, BufRead, BufReader, Read},
    path::{Path, PathBuf},
    sync::OnceLock,
};

use flate2::read::GzDecoder;
use serde::Deserialize;

use super::Pincel;

// Los índices de Durdraw identifican los tonos editables del pincel.
const FRENTES: &[u8] = b" 12d45e78693jfg0g1";
const FONDOS: &[u8] = b" 124567 8";

pub(super) struct Forma {
    pub nombre: &'static str,
    pub glifos: Vec<String>,
    pub tonos: Vec<Vec<u8>>,
}

#[derive(Deserialize)]
struct Archivo {
    #[serde(rename = "DurMovie")]
    pelicula: Pelicula,
}

#[derive(Deserialize)]
struct Pelicula {
    #[serde(rename = "formatVersion")]
    version: u32,
    #[serde(rename = "colorFormat")]
    formato_color: String,
    columns: usize,
    lines: usize,
    frames: Vec<Fotograma>,
}

#[derive(Deserialize)]
struct Fotograma {
    contents: Vec<String>,
    #[serde(rename = "colorMap")]
    colores: Vec<Vec<[usize; 2]>>,
}

#[derive(PartialEq, Eq)]
struct Entrada {
    pincel: Pincel,
    archivo: &'static str,
    nombre: &'static str,
    ancho: usize,
    alto: usize,
}

// El orden conserva los índices de variante de los proyectos guardados.
const CATALOGO: &[Entrada] = &[
    Entrada {
        pincel: Pincel::Busto,
        archivo: "bustos/remera.dur",
        nombre: "Remera",
        ancho: 18,
        alto: 6,
    },
    Entrada {
        pincel: Pincel::Busto,
        archivo: "bustos/mujer.dur",
        nombre: "Busto de mujer",
        ancho: 18,
        alto: 6,
    },
    Entrada {
        pincel: Pincel::Busto,
        archivo: "bustos/malla.dur",
        nombre: "Cuello de cota de malla",
        ancho: 18,
        alto: 6,
    },
    Entrada {
        pincel: Pincel::Busto,
        archivo: "bustos/zahrim.dur",
        nombre: "Busto de Zahrim",
        ancho: 20,
        alto: 6,
    },
    Entrada {
        pincel: Pincel::Busto,
        archivo: "bustos/capa-de-piel.dur",
        nombre: "Capa de piel",
        ancho: 18,
        alto: 6,
    },
    Entrada {
        pincel: Pincel::Cabeza,
        archivo: "caras/humano.dur",
        nombre: "Rostro humano",
        ancho: 12,
        alto: 7,
    },
    Entrada {
        pincel: Pincel::Cabeza,
        archivo: "caras/tigre.dur",
        nombre: "Tigre",
        ancho: 13,
        alto: 6,
    },
    Entrada {
        pincel: Pincel::Cabeza,
        archivo: "caras/mujer.dur",
        nombre: "Rostro de mujer",
        ancho: 12,
        alto: 7,
    },
    Entrada {
        pincel: Pincel::Cabeza,
        archivo: "caras/zahrim.dur",
        nombre: "Cabeza de Zahrim",
        ancho: 13,
        alto: 6,
    },
    Entrada {
        pincel: Pincel::Ojos,
        archivo: "ojos/pupila-o.dur",
        nombre: "Pupila o",
        ancho: 2,
        alto: 1,
    },
    Entrada {
        pincel: Pincel::Ojos,
        archivo: "ojos/pupila-o-mayuscula.dur",
        nombre: "Pupila O",
        ancho: 2,
        alto: 1,
    },
    Entrada {
        pincel: Pincel::Ojos,
        archivo: "ojos/pupila-curva.dur",
        nombre: "Pupila )",
        ancho: 2,
        alto: 1,
    },
    Entrada {
        pincel: Pincel::Pelo,
        archivo: "pelos/corto-suelto.dur",
        nombre: "Corto suelto",
        ancho: 9,
        alto: 6,
    },
    Entrada {
        pincel: Pincel::Pelo,
        archivo: "pelos/largo-mujer.dur",
        nombre: "Largo de mujer",
        ancho: 13,
        alto: 8,
    },
    Entrada {
        pincel: Pincel::Pelo,
        archivo: "pelos/corto-mujer.dur",
        nombre: "Corto de mujer",
        ancho: 11,
        alto: 5,
    },
    Entrada {
        pincel: Pincel::Pelo,
        archivo: "pelos/recogido-con-cinta.dur",
        nombre: "Recogido con cinta",
        ancho: 13,
        alto: 8,
    },
    Entrada {
        pincel: Pincel::Sombrero,
        archivo: "sombreros/turbante.dur",
        nombre: "Turbante",
        ancho: 12,
        alto: 4,
    },
    Entrada {
        pincel: Pincel::Sombrero,
        archivo: "sombreros/corona-zahrim.dur",
        nombre: "Corona de Zahrim",
        ancho: 7,
        alto: 1,
    },
    Entrada {
        pincel: Pincel::Sombrero,
        archivo: "sombreros/casco-con-penacho.dur",
        nombre: "Casco con penacho",
        ancho: 12,
        alto: 7,
    },
];

static FORMAS: OnceLock<Result<Vec<Forma>, String>> = OnceLock::new();

fn catalogo() -> Result<&'static [Forma], &'static str> {
    FORMAS
        .get_or_init(|| {
            let directorio = std::env::var_os("ASCII_EDITOR_FORMAS").map_or_else(
                || Path::new(env!("CARGO_MANIFEST_DIR")).join("formas"),
                PathBuf::from,
            );
            CATALOGO
                .iter()
                .map(|entrada| {
                    let archivo = directorio.join(entrada.archivo);
                    cargar(&archivo, entrada).map_err(|e| format!("{}: {e}", archivo.display()))
                })
                .collect()
        })
        .as_deref()
        .map_err(String::as_str)
}

pub(crate) fn cargar_catalogo() -> io::Result<()> {
    catalogo()
        .map(|_| ())
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

pub(super) fn formas(pincel: Pincel) -> &'static [Forma] {
    let catalogo = catalogo().unwrap_or_else(|error| panic!("{error}"));
    let inicio = CATALOGO
        .iter()
        .position(|entrada| entrada.pincel == pincel)
        .unwrap();
    let cantidad = CATALOGO[inicio..]
        .iter()
        .take_while(|entrada| entrada.pincel == pincel)
        .count();
    &catalogo[inicio..inicio + cantidad]
}

fn cargar(ruta: &Path, entrada: &Entrada) -> io::Result<Forma> {
    let invalido = |mensaje| io::Error::new(io::ErrorKind::InvalidData, mensaje);
    let mut datos = Vec::new();
    let mut archivo = BufReader::new(File::open(ruta)?);
    let comprimido = archivo.fill_buf()?.starts_with(&[0x1f, 0x8b]);
    let maximo = 256 * 1024;
    if comprimido {
        GzDecoder::new(archivo)
            .take(maximo + 1)
            .read_to_end(&mut datos)?;
    } else {
        archivo.take(maximo + 1).read_to_end(&mut datos)?;
    }
    if datos.len() > 256 * 1024 {
        return Err(invalido("el archivo descomprimido supera 256 KiB"));
    }
    let Archivo { pelicula } = serde_json::from_slice(&datos)?;
    if pelicula.version < 8 {
        return Err(invalido(
            "guardá la forma en el formato JSON de Durdraw 8 o posterior",
        ));
    }
    if pelicula.formato_color != "16" {
        return Err(invalido("guardá la forma en modo de 16 colores"));
    }
    if (pelicula.columns, pelicula.lines) != (entrada.ancho, entrada.alto) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "la plantilla debe medir {} × {} celdas",
                entrada.ancho, entrada.alto
            ),
        ));
    }
    let fotograma = pelicula
        .frames
        .into_iter()
        .next()
        .ok_or_else(|| invalido("falta el primer fotograma"))?;
    if fotograma.contents.len() != entrada.alto || fotograma.colores.len() != entrada.alto {
        return Err(invalido("el primer fotograma tiene un alto incorrecto"));
    }
    let mut tonos = Vec::with_capacity(entrada.alto);
    for (glifos, colores) in fotograma.contents.iter().zip(fotograma.colores) {
        if glifos.chars().count() != entrada.ancho || colores.len() != entrada.ancho {
            return Err(invalido(
                "el primer fotograma tiene una fila con ancho incorrecto",
            ));
        }
        let mut fila = Vec::with_capacity(entrada.ancho * 2);
        for [frente, fondo] in colores {
            fila.push(
                *FRENTES
                    .get(frente)
                    .ok_or_else(|| invalido("color frontal fuera de la paleta"))?,
            );
            fila.push(
                *FONDOS
                    .get(fondo)
                    .ok_or_else(|| invalido("color de fondo fuera de la paleta"))?,
            );
        }
        tonos.push(fila);
    }
    Ok(Forma {
        nombre: entrada.nombre,
        glifos: fotograma.contents,
        tonos,
    })
}
