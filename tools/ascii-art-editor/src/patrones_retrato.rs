use std::{
    fs::{self, File},
    io::{self, BufRead, BufReader, Read},
    path::{Path, PathBuf},
    sync::OnceLock,
};

use flate2::read::GzDecoder;
use serde::Deserialize;

use super::Pincel;
use crate::ansi::{self, Arte};

// Los índices de Durdraw identifican los tonos editables del pincel.
const FRENTES: &[u8] = b" 12d45e78693jfg0g1";
const FONDOS: &[u8] = b" 124567 8";

pub(super) struct Forma {
    pub nombre: String,
    pub archivo: String,
    pub glifos: Vec<String>,
    pub tonos: Vec<Vec<u8>>,
    pub arte: Option<Arte>,
    /// Las partes del cuerpo de la forma, del archivo `.partes` que va al
    /// lado (docs/partes-del-cuerpo.md).
    pub partes: Option<Partes>,
}

/// Las letras de las partes del cuerpo que entiende el juego.
pub(crate) const LETRAS_PARTES: &str = ".AOCMUPDIVNTER";

/// La grilla de partes de una forma: `origen` es dónde empieza la forma
/// dentro de la grilla, que puede ser más grande para marcar lo que queda en
/// el aire.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Partes {
    pub origen: (i16, i16),
    pub grilla: Vec<Vec<char>>,
}

impl Partes {
    /// La letra de la celda `(x, y)` de la forma, que puede caer fuera de
    /// ella; `None` si no hay marca.
    pub(crate) fn letra(&self, x: i16, y: i16) -> Option<char> {
        let (x, y) = (x + self.origen.0, y + self.origen.1);
        let fila = self.grilla.get(usize::try_from(y).ok()?)?;
        fila.get(usize::try_from(x).ok()?)
            .copied()
            .filter(|c| *c != '.')
    }

    pub(crate) fn leer(texto: &str) -> Result<Self, String> {
        let mut lineas = texto.lines().peekable();
        let mut origen = (0, 0);
        if let Some(primera) = lineas.peek()
            && let Some(resto) = primera.strip_prefix("origen ")
        {
            let numeros: Vec<i16> = resto
                .split_whitespace()
                .map(|n| n.parse().map_err(|_| format!("origen inválido: {resto}")))
                .collect::<Result<_, _>>()?;
            let [x, y] = numeros[..] else {
                return Err(format!("origen inválido: {resto}"));
            };
            origen = (x, y);
            lineas.next();
        }
        let grilla: Vec<Vec<char>> = lineas
            .filter(|l| !l.trim().is_empty())
            .map(|l| l.chars().collect())
            .collect();
        if let Some(c) = grilla
            .iter()
            .flatten()
            .find(|c| !LETRAS_PARTES.contains(**c))
        {
            return Err(format!("letra desconocida: {c}"));
        }
        Ok(Self { origen, grilla })
    }

    /// Las de la forma de `ruta`, si tiene su archivo `.partes`.
    fn de_forma(ruta: &Path) -> io::Result<Option<Self>> {
        let ruta = ruta.with_extension("partes");
        match fs::read_to_string(&ruta) {
            Ok(texto) => Self::leer(&texto)
                .map(Some)
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e),
        }
    }
}

impl Forma {
    fn desde_ansi(ruta: &Path, nombre: String, archivo: String) -> io::Result<Self> {
        let arte = Arte::leer(ruta)?;
        Ok(Self {
            partes: Partes::de_forma(ruta)?,
            nombre,
            archivo,
            glifos: arte
                .filas
                .iter()
                .map(|fila| fila.iter().map(|(c, _)| c).collect())
                .collect(),
            tonos: Vec::new(),
            arte: Some(arte),
        })
    }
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
        pincel: Pincel::Busto,
        archivo: "bustos/atuendo-azul.dur",
        nombre: "Atuendo azul con ribetes",
        ancho: 18,
        alto: 6,
    },
    Entrada {
        pincel: Pincel::Busto,
        archivo: "bustos/atuendo-rosa-y-verde.dur",
        nombre: "Atuendo rosa y verde",
        ancho: 18,
        alto: 6,
    },
    Entrada {
        pincel: Pincel::Busto,
        archivo: "bustos/tunica-con-banda-roja.dur",
        nombre: "Túnica azul con banda roja",
        ancho: 18,
        alto: 6,
    },
    Entrada {
        pincel: Pincel::Busto,
        archivo: "bustos/capa-azul-con-broche.dur",
        nombre: "Capa azul con broche",
        ancho: 18,
        alto: 6,
    },
    Entrada {
        pincel: Pincel::Busto,
        archivo: "bustos/manto-marfil-con-lazo.dur",
        nombre: "Manto de marfil con lazo",
        ancho: 18,
        alto: 6,
    },
    Entrada {
        pincel: Pincel::Busto,
        archivo: "bustos/capa-de-cuello-alto.dur",
        nombre: "Capa de cuello alto",
        ancho: 18,
        alto: 6,
    },
    Entrada {
        pincel: Pincel::Busto,
        archivo: "bustos/armadura-laminar.dur",
        nombre: "Armadura laminar",
        ancho: 18,
        alto: 6,
    },
    Entrada {
        pincel: Pincel::Busto,
        archivo: "bustos/coraza-de-escamas.dur",
        nombre: "Coraza de escamas",
        ancho: 18,
        alto: 6,
    },
    Entrada {
        pincel: Pincel::Busto,
        archivo: "bustos/armadura-con-manto-rojo.dur",
        nombre: "Armadura con manto rojo",
        ancho: 18,
        alto: 6,
    },
    Entrada {
        pincel: Pincel::Busto,
        archivo: "bustos/ogro-con-hombrera.dur",
        nombre: "Ogro con hombrera",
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
        pincel: Pincel::Cabeza,
        archivo: "caras/ogro-gris.dur",
        nombre: "Ogro gris",
        ancho: 12,
        alto: 7,
    },
    Entrada {
        pincel: Pincel::Cabeza,
        archivo: "caras/ogro-rojizo.dur",
        nombre: "Ogro rojizo",
        ancho: 12,
        alto: 7,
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
        pincel: Pincel::Pelo,
        archivo: "pelos/mechones-negros.dur",
        nombre: "Mechones negros",
        ancho: 13,
        alto: 8,
    },
    Entrada {
        pincel: Pincel::Pelo,
        archivo: "pelos/trenzas-con-anillos.dur",
        nombre: "Trenzas con anillos dorados",
        ancho: 13,
        alto: 11,
    },
    Entrada {
        pincel: Pincel::Pelo,
        archivo: "pelos/coleta-rubia.dur",
        nombre: "Coleta rubia",
        ancho: 13,
        alto: 11,
    },
    Entrada {
        pincel: Pincel::Pelo,
        archivo: "pelos/ondas-doradas.dur",
        nombre: "Ondas doradas",
        ancho: 13,
        alto: 11,
    },
    Entrada {
        pincel: Pincel::Pelo,
        archivo: "pelos/barba-gris-larga.dur",
        nombre: "Barba gris larga",
        ancho: 10,
        alto: 9,
    },
    Entrada {
        pincel: Pincel::Pelo,
        archivo: "pelos/cresta-cobriza.dur",
        nombre: "Cresta cobriza",
        ancho: 9,
        alto: 7,
    },
    Entrada {
        pincel: Pincel::Pelo,
        archivo: "pelos/barba-cobriza-trenzada.dur",
        nombre: "Barba cobriza trenzada",
        ancho: 13,
        alto: 9,
    },
    Entrada {
        pincel: Pincel::Pelo,
        archivo: "pelos/melena-de-ogro.dur",
        nombre: "Melena de ogro",
        ancho: 13,
        alto: 9,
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
    Entrada {
        pincel: Pincel::Sombrero,
        archivo: "sombreros/tocado-azul.dur",
        nombre: "Tocado azul con broche",
        ancho: 12,
        alto: 8,
    },
    Entrada {
        pincel: Pincel::Sombrero,
        archivo: "sombreros/aros-dorados.dur",
        nombre: "Aros dorados",
        ancho: 8,
        alto: 3,
    },
    Entrada {
        pincel: Pincel::Sombrero,
        archivo: "sombreros/aro-dorado-abierto.dur",
        nombre: "Aro dorado abierto",
        ancho: 3,
        alto: 2,
    },
    Entrada {
        pincel: Pincel::Sombrero,
        archivo: "sombreros/capucha-azul.dur",
        nombre: "Capucha azul",
        ancho: 12,
        alto: 7,
    },
    Entrada {
        pincel: Pincel::Sombrero,
        archivo: "sombreros/capucha-marfil.dur",
        nombre: "Capucha de marfil",
        ancho: 12,
        alto: 8,
    },
    Entrada {
        pincel: Pincel::Sombrero,
        archivo: "sombreros/sombrero-puntiagudo.dur",
        nombre: "Sombrero puntiagudo",
        ancho: 13,
        alto: 5,
    },
    Entrada {
        pincel: Pincel::Sombrero,
        archivo: "sombreros/casco-de-hierro-alado.dur",
        nombre: "Casco de hierro alado",
        ancho: 12,
        alto: 7,
    },
    Entrada {
        pincel: Pincel::Sombrero,
        archivo: "sombreros/casco-laminar-con-cuernos.dur",
        nombre: "Casco laminar con cuernos",
        ancho: 12,
        alto: 8,
    },
    Entrada {
        pincel: Pincel::Sombrero,
        archivo: "sombreros/casco-con-cresta-cobriza.dur",
        nombre: "Casco con cresta cobriza",
        ancho: 12,
        alto: 7,
    },
    Entrada {
        pincel: Pincel::Sombrero,
        archivo: "sombreros/casco-con-turbante.dur",
        nombre: "Casco con turbante",
        ancho: 12,
        alto: 8,
    },
    Entrada {
        pincel: Pincel::Sombrero,
        archivo: "sombreros/casco-conico-con-venda.dur",
        nombre: "Casco cónico con venda",
        ancho: 12,
        alto: 8,
    },
    Entrada {
        pincel: Pincel::Sombrero,
        archivo: "sombreros/casco-con-penacho-blanco.dur",
        nombre: "Casco labrado con penacho blanco",
        ancho: 13,
        alto: 8,
    },
];

const GRUPOS: [(Pincel, &str); 5] = [
    (Pincel::Busto, "bustos"),
    (Pincel::Cabeza, "caras"),
    (Pincel::Ojos, "ojos"),
    (Pincel::Pelo, "pelos"),
    (Pincel::Sombrero, "sombreros"),
];

static FORMAS: OnceLock<Result<Vec<Vec<Forma>>, String>> = OnceLock::new();

fn catalogo() -> Result<&'static [Vec<Forma>], &'static str> {
    FORMAS
        .get_or_init(|| {
            let directorio = std::env::var_os("ASCII_EDITOR_FORMAS").map_or_else(
                || Path::new(env!("CARGO_MANIFEST_DIR")).join("formas"),
                PathBuf::from,
            );
            GRUPOS
                .iter()
                .map(|&(pincel, grupo)| cargar_grupo(&directorio, pincel, grupo))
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
    let indice = GRUPOS.iter().position(|&(tipo, _)| tipo == pincel).unwrap();
    &catalogo[indice]
}

pub(super) fn cantidad_builtin(pincel: Pincel) -> usize {
    CATALOGO
        .iter()
        .filter(|entrada| entrada.pincel == pincel)
        .count()
}

fn cargar_grupo(directorio: &Path, pincel: Pincel, grupo: &str) -> Result<Vec<Forma>, String> {
    let mut formas = Vec::new();
    for entrada in CATALOGO.iter().filter(|entrada| entrada.pincel == pincel) {
        let legado = directorio.join(entrada.archivo);
        let ansi = [legado.with_extension("ansi"), legado.with_extension("ans")]
            .into_iter()
            .find(|ruta| ruta.is_file());
        let forma = if let Some(ansi) = ansi {
            Forma::desde_ansi(&ansi, entrada.nombre.into(), clave(&ansi))
                .map_err(|e| format!("{}: {e}", ansi.display()))?
        } else {
            cargar(&legado, entrada).map_err(|e| format!("{}: {e}", legado.display()))?
        };
        formas.push(forma);
    }

    let carpeta = directorio.join(grupo);
    let archivos = fs::read_dir(&carpeta).map_err(|e| format!("{}: {e}", carpeta.display()))?;
    let mut nuevos = Vec::new();
    for entrada in archivos {
        let ruta = entrada
            .map_err(|e| format!("{}: {e}", carpeta.display()))?
            .path();
        if ruta.is_file() && ansi::es_ansi(&ruta) {
            nuevos.push(ruta);
        }
    }
    nuevos.sort_by_cached_key(|ruta| {
        (
            clave(ruta),
            !ruta
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("ansi")),
            ruta.clone(),
        )
    });
    for ruta in nuevos {
        let archivo = clave(&ruta);
        if formas.iter().any(|forma| forma.archivo == archivo) {
            continue;
        }
        let nombre = archivo.replace(['-', '_'], " ");
        formas.push(
            Forma::desde_ansi(&ruta, nombre, archivo)
                .map_err(|e| format!("{}: {e}", ruta.display()))?,
        );
    }
    Ok(formas)
}

fn clave(ruta: &Path) -> String {
    ruta.file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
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
        nombre: entrada.nombre.into(),
        archivo: clave(ruta),
        glifos: fotograma.contents,
        tonos,
        arte: None,
        partes: Partes::de_forma(ruta)?,
    })
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::color::{Estilo, Rgb};

    #[test]
    fn agrega_archivos_por_nombre_y_prefiere_ansi_a_ans() {
        let raiz = std::env::temp_dir().join(format!("editor-catalogo-{}", std::process::id()));
        let ojos = raiz.join("ojos");
        fs::create_dir_all(&ojos).unwrap();
        for nombre in ["pupila-o", "pupila-o-mayuscula", "pupila-curva"] {
            fs::write(ojos.join(format!("{nombre}.ansi")), "o\n").unwrap();
        }
        fs::write(ojos.join("zeta.ansi"), "z\n").unwrap();
        fs::write(ojos.join("a-primera.ans"), "X\n").unwrap();
        fs::write(
            ojos.join("a-primera.ansi"),
            "\x1b[38;2;19;20;21;48;2;22;23;24m▄\x1b[0m\n",
        )
        .unwrap();
        let formas = cargar_grupo(&raiz, Pincel::Ojos, "ojos").unwrap();
        fs::remove_dir_all(raiz).unwrap();
        assert_eq!(formas[0].nombre, "Pupila o");
        assert_eq!(formas[3].archivo, "a-primera");
        assert_eq!(formas[3].nombre, "a primera");
        assert_eq!(formas[4].archivo, "zeta");
        assert_eq!(
            formas[3].arte.as_ref().unwrap().filas[0][0],
            ('▄', Estilo::nuevo(Rgb(19, 20, 21), Some(Rgb(22, 23, 24))))
        );
    }
}
