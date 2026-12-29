//! Catálogo de adornos (contrato 15, 4.15): el carácter y el color con que
//! se dibuja cada adorno, cada puerta y la ventana. Vive en el contenido
//! (`adornos.ron`) para cambiarlo sin tocar código. Una entrada puede
//! nombrar un dibujo de varias filas hecho con el editor (`adornos/*.ascii.ron`).
use std::collections::BTreeMap;
use std::path::Path;

use desert_tiger_core::encuentros::Adorno;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Entrada {
    clave: String,
    #[allow(dead_code)]
    nombre: String,
    #[serde(default)]
    caracter: Option<String>,
    #[serde(default)]
    color: Option<String>,
    #[serde(default)]
    fondo: Option<String>,
    /// Archivo del editor en `adornos/`, en lugar de carácter y color.
    #[serde(default)]
    dibujo: Option<String>,
}

/// Lo que se lee de un archivo `.ascii.ron` del editor; el resto se ignora.
#[derive(Debug, Deserialize)]
struct Lienzo {
    ancho: usize,
    alto: usize,
    glifos_lienzo: BTreeMap<(usize, usize), GlifoLienzo>,
}

#[derive(Debug, Deserialize)]
struct GlifoLienzo {
    glifo: char,
    tinta: Tinta,
}

type Rgb = (u8, u8, u8);

#[derive(Debug, Deserialize)]
struct Tinta {
    #[serde(default)]
    frente: Option<Rgb>,
    #[serde(default)]
    fondo: Option<Rgb>,
    #[serde(default)]
    sin_fondo: bool,
}

fn hex((r, g, b): Rgb) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// Un carácter de un dibujo: su color (un nombre como `marron` o
/// `#rrggbb`) y su fondo, si tiene.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GlifoAdorno {
    pub caracter: String,
    pub color: String,
    pub fondo: Option<String>,
}

/// Cómo se dibuja un adorno: filas de abajo hacia arriba (cada una, un
/// nivel más de altura) y columnas de pantalla. `ancla` es la columna que
/// cae sobre la primera columna de la casilla. Una casilla vacía es
/// transparente.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DibujoAdorno {
    pub filas: Vec<Vec<Option<GlifoAdorno>>>,
    pub ancla: usize,
}

#[derive(Clone, Debug, Default)]
pub struct CatalogoAdornos {
    entradas: BTreeMap<String, DibujoAdorno>,
}

/// Claves del catálogo que no son adornos: las puertas y el segundo
/// carácter de la fogata.
pub const CLAVES_PUERTAS: &[&str] = &[
    "puertaCerradaH",
    "puertaCerradaV",
    "puertaAbiertaH",
    "puertaAbiertaV",
    "portonCerradoH",
    "portonCerradoV",
    "portonAbiertoH",
    "portonAbiertoV",
    "fogataTitila",
];

impl CatalogoAdornos {
    pub fn cargar(raiz: &Path) -> Result<Self, String> {
        let ruta = raiz.join("adornos.ron");
        let texto =
            std::fs::read_to_string(&ruta).map_err(|e| format!("{}: {e}", ruta.display()))?;
        Self::de_texto(&texto, &raiz.join("adornos"))
    }

    /// `carpeta` es donde se buscan los dibujos que nombran las entradas.
    pub fn de_texto(texto: &str, carpeta: &Path) -> Result<Self, String> {
        let lista: Vec<Entrada> = ron::from_str(texto).map_err(|e| format!("adornos.ron: {e}"))?;
        let mut entradas = BTreeMap::new();
        for e in lista {
            let dibujo = match (&e.dibujo, &e.caracter, &e.color) {
                (Some(archivo), None, None) => leer_dibujo(&carpeta.join(archivo))?,
                (None, Some(caracter), Some(color)) => {
                    let n = caracter.chars().count();
                    if !(1..=2).contains(&n) {
                        return Err(format!(
                            "adornos.ron: {} tiene que tener uno o dos caracteres",
                            e.clave
                        ));
                    }
                    let mut fila: Vec<_> = caracter
                        .chars()
                        .map(|c| {
                            Some(GlifoAdorno {
                                caracter: c.into(),
                                color: color.clone(),
                                fondo: e.fondo.clone(),
                            })
                        })
                        .collect();
                    if n == 1 {
                        fila.push(Some(GlifoAdorno {
                            caracter: " ".into(),
                            color: color.clone(),
                            fondo: e.fondo.clone(),
                        }));
                    }
                    DibujoAdorno {
                        filas: vec![fila],
                        ancla: 0,
                    }
                }
                _ => {
                    return Err(format!(
                        "adornos.ron: {} lleva `dibujo` o bien `caracter` y `color`",
                        e.clave
                    ));
                }
            };
            if entradas.insert(e.clave.clone(), dibujo).is_some() {
                return Err(format!("adornos.ron: clave duplicada {}", e.clave));
            }
        }
        Ok(Self { entradas })
    }

    pub fn dibujo(&self, clave: &str) -> Option<&DibujoAdorno> {
        self.entradas.get(clave)
    }

    /// Las claves que el juego usa y faltan en el catálogo (I9).
    pub fn faltantes(&self) -> Vec<&'static str> {
        Adorno::TODOS
            .iter()
            .map(|a| a.clave())
            .chain(CLAVES_PUERTAS.iter().copied())
            .filter(|c| !self.entradas.contains_key(*c))
            .collect()
    }
}

/// Lee un dibujo del editor. El ancho es impar y se apoya en el carácter
/// del medio de la fila de abajo.
fn leer_dibujo(ruta: &Path) -> Result<DibujoAdorno, String> {
    let error = |e: &dyn std::fmt::Display| format!("{}: {e}", ruta.display());
    let texto = std::fs::read_to_string(ruta).map_err(|e| error(&e))?;
    let lienzo: Lienzo = ron::from_str(&texto).map_err(|e| error(&e))?;
    if lienzo.ancho % 2 == 0 || lienzo.alto == 0 {
        return Err(error(&"el ancho tiene que ser impar"));
    }
    let mut filas = vec![vec![None; lienzo.ancho]; lienzo.alto];
    for ((x, y), g) in lienzo.glifos_lienzo {
        if x >= lienzo.ancho || y >= lienzo.alto {
            continue;
        }
        filas[lienzo.alto - 1 - y][x] = Some(GlifoAdorno {
            caracter: g.glifo.into(),
            color: g.tinta.frente.map(hex).unwrap_or_else(|| "blanco".into()),
            fondo: g.tinta.fondo.filter(|_| !g.tinta.sin_fondo).map(hex),
        });
    }
    // Las filas vacías de arriba no cuentan.
    while filas.len() > 1 && filas.last().is_some_and(|f| f.iter().all(Option::is_none)) {
        filas.pop();
    }
    Ok(DibujoAdorno {
        filas,
        ancla: lienzo.ancho / 2,
    })
}

/// Los dibujos del equipo para la mesa y el montaje de la preparación antes
/// del combate (contrato 21, §10): uno por archivo en `equipo/`, con el
/// nombre de la clave de la pieza. Los cascos tienen dos: `-hombre` y
/// `-tigre`. Las filas van de arriba hacia abajo.
#[derive(Clone, Debug, Default)]
pub struct CatalogoEquipo {
    dibujos: BTreeMap<String, Vec<Vec<Option<GlifoAdorno>>>>,
}

/// Los dibujos que el juego usa.
pub const DIBUJOS_EQUIPO: &[&str] = &[
    "espada",
    "hacha",
    "maza",
    "lanza",
    "escudoChico",
    "escudoMediano",
    "escudoGrande",
    "cascoAbierto-hombre",
    "cascoAbierto-tigre",
    "cascoCerrado-hombre",
    "cascoCerrado-tigre",
    "coraza",
    "malla",
    "gambesonMalla",
    "gambesonEscamas",
    "escudoChico-retrato",
    "escudoMediano-retrato",
    "escudoGrande-retrato",
    "lanza-retrato",
    "espada-retrato",
    "hacha-retrato",
    "maza-retrato",
];

impl CatalogoEquipo {
    pub fn cargar(raiz: &Path) -> Result<Self, String> {
        let mut dibujos = BTreeMap::new();
        for clave in DIBUJOS_EQUIPO {
            let ruta = raiz.join("equipo").join(format!("{clave}.ascii.ron"));
            dibujos.insert((*clave).to_owned(), leer_filas(&ruta)?);
        }
        Ok(Self { dibujos })
    }
    pub fn dibujo(&self, clave: &str) -> Option<&[Vec<Option<GlifoAdorno>>]> {
        self.dibujos.get(clave).map(Vec::as_slice)
    }
}

/// Lee un dibujo del editor, con las filas de arriba hacia abajo.
fn leer_filas(ruta: &Path) -> Result<Vec<Vec<Option<GlifoAdorno>>>, String> {
    let error = |e: &dyn std::fmt::Display| format!("{}: {e}", ruta.display());
    let texto = std::fs::read_to_string(ruta).map_err(|e| error(&e))?;
    let lienzo: Lienzo = ron::from_str(&texto).map_err(|e| error(&e))?;
    let mut filas = vec![vec![None; lienzo.ancho]; lienzo.alto];
    for ((x, y), g) in lienzo.glifos_lienzo {
        if x >= lienzo.ancho || y >= lienzo.alto {
            continue;
        }
        filas[y][x] = Some(GlifoAdorno {
            caracter: g.glifo.into(),
            color: g.tinta.frente.map(hex).unwrap_or_else(|| "blanco".into()),
            fondo: g.tinta.fondo.filter(|_| !g.tinta.sin_fondo).map(hex),
        });
    }
    Ok(filas)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// I9: el catálogo base tiene todas las claves.
    #[test]
    fn el_catalogo_base_tiene_todos_los_adornos() {
        let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/base");
        let catalogo = CatalogoAdornos::cargar(&raiz).unwrap();
        assert_eq!(catalogo.faltantes(), Vec::<&str>::new());
        let mastil = catalogo.dibujo("mastil").unwrap();
        assert_eq!((mastil.filas.len(), mastil.ancla), (7, 3));
        // Los dibujos del equipo de la preparación (contrato 21, §10).
        let equipo = CatalogoEquipo::cargar(&raiz).unwrap();
        assert_eq!(equipo.dibujo("lanza").unwrap().len(), 5);
    }
}
