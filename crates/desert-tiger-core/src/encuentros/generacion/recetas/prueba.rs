//! Mapas fijos de las pruebas (contrato 15, 8.3): la planta dibujada en
//! texto, con las mismas coordenadas que tenían las recetas viejas, más sus
//! espacios, conexiones y puertas. Solo existen al compilar las pruebas.
use super::super::super::*;
use super::super::plano::{Plano, Punto, Zona};
use super::super::tipo::{Asentamiento, Terreno, TipoEscenario};

const ALTURA: u16 = 8;

/// `.` suelo, `#` muro, `~` hueco.
const RECINTO: [&str; 17] = [
    "###############################",
    "#..............#..............#",
    "#..............#..............#",
    "#......~~~.....#..............#",
    "#......~~~.....#.......#......#",
    "#......~~~.....#..............#",
    "#.........#....#........#.....#",
    "#..............#..............#",
    "#.............................#",
    "#..............#..............#",
    "#..............#..............#",
    "#..............#..............#",
    "#..............#...........#..#",
    "#.............##.#............#",
    "#..............#.......#......#",
    "#..............#..............#",
    "###############################",
];

/// Un barranco en x 20 con dos pasos de dos filas; el dibujo tiene los de
/// `MapaPrueba::CAMPAMENTO` (filas 3 y 12).
const CAMPAMENTO: [&str; 17] = [
    "....................~..........",
    "....................~..........",
    "....................~....##....",
    ".........................##....",
    "...........##..................",
    "...........##.......~..........",
    "....................~..........",
    "....................~..........",
    "....................~..........",
    "....................~..........",
    "....................~..........",
    ".............##.....~..........",
    ".............##................",
    "..........................##...",
    "....................~.....##...",
    "....................~..........",
    "....................~..........",
];

/// Tres salas. A la intermedia se entra por la puerta principal (11, 8) o
/// por el pasillo de servicio (11, 14); al salón del objetivo, por el arco
/// (21, 8) o por la puerta lateral (21, 2).
const PALACIO: [&str; 17] = [
    "###############################",
    "#..........#.........#........#",
    "#..........#..................#",
    "#..........#.........#........#",
    "#..........#..##..##.#..##....#",
    "#..........#..##..##.#..##....#",
    "#..........#.........#........#",
    "#..........#.........#........#",
    "#.............................#",
    "#..........#.........#........#",
    "#..........#.........#........#",
    "#..........#..##..##.#..##....#",
    "#..........#..##..##.#..##....#",
    "#..........#.........#........#",
    "#....................#........#",
    "#..........#.........#........#",
    "###############################",
];

/// Los mapas fijos de las pruebas.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MapaPrueba {
    /// Dos mitades separadas por un muro con una brecha en (15, 8).
    Recinto,
    /// La primera fila de cada paso del barranco: el norte y el sur.
    Campamento {
        pasos: [u16; 2],
    },
    Palacio,
    /// El recinto sin muro del medio, con una plataforma en z 3 y su
    /// escalera.
    DosAlturas,
}

impl MapaPrueba {
    pub const CAMPAMENTO: Self = Self::Campamento { pasos: [3, 12] };

    pub(crate) fn tipo(self) -> TipoEscenario {
        let (terreno, asentamiento) = match self {
            Self::Recinto => (Terreno::Descampado, Asentamiento::Ninguno),
            Self::Campamento { .. } => (Terreno::Ladera, Asentamiento::Campamento),
            Self::Palacio | Self::DosAlturas => (Terreno::Calles, Asentamiento::Palacio),
        };
        TipoEscenario {
            terreno,
            asentamiento,
        }
    }

    pub(crate) fn construir(self) -> Result<Plano, ErrorEncuentro> {
        let mut p = Plano::nuevo(31, 17, ALTURA)?;
        let planta: &[&str] = match self {
            Self::Recinto => &RECINTO,
            Self::Campamento { .. } => &CAMPAMENTO,
            Self::Palacio => &PALACIO,
            Self::DosAlturas => &RECINTO,
        };
        for (y, fila) in planta.iter().enumerate() {
            for (x, c) in fila.chars().enumerate() {
                let (x, y) = (x as u16, y as u16);
                // Las dos alturas usan el borde del recinto, sin su interior.
                let borde = x == 0 || y == 0 || x == 30 || y == 16;
                let celda = match (self, c) {
                    (Self::DosAlturas, _) if !borde => Celda::Suelo,
                    (Self::Campamento { pasos }, _) if x == 20 => {
                        if pasos.iter().any(|&n| (n..=n + 1).contains(&y)) {
                            Celda::Suelo
                        } else {
                            Celda::Vacio
                        }
                    }
                    (_, '#') => Celda::Muro,
                    (_, '~') => Celda::Vacio,
                    _ => Celda::Suelo,
                };
                p.rellenar(Zona::casilla(x, y), celda);
            }
        }
        self.espacios_y_conexiones(&mut p);
        if self == Self::DosAlturas {
            dos_alturas(&mut p);
        }
        p.entrada = en(2, 8, 1);
        p.punto(Punto::Honor, en(27, 8, 1));
        p.referencias = match self {
            Self::Recinto => vec![
                ("entrada", 2, 8),
                ("acceso", 15, 8),
                ("brecha_norte", 15, 7),
                ("brecha_sur", 15, 9),
            ],
            Self::Campamento {
                pasos: [norte, sur],
            } => vec![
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
        // El lugar de honor está en el último espacio.
        p.espacio_blanco = IdEspacio(p.contexto.espacios.len() as u16 - 1);
        if matches!(self, Self::Campamento { .. } | Self::Palacio) {
            p.asentamiento = (1..p.contexto.espacios.len() as u16)
                .map(IdEspacio)
                .collect();
        }
        Ok(p)
    }

    fn espacios_y_conexiones(self, p: &mut Plano) {
        let (x1, y1) = (30, 16);
        let umbral = match self {
            Self::Palacio => 11,
            // La orilla de entrada incluye la columna del barranco.
            Self::Campamento { .. } => 20,
            _ => 15,
        };
        let (entrada, objetivo) = match self {
            Self::Campamento { .. } => ("orilla de entrada", "campamento"),
            Self::Palacio => ("entrada", "salón intermedio"),
            _ => ("entrada", "objetivo"),
        };
        p.espacio(entrada, Zona::nueva(0, 0, umbral, y1));
        match self {
            Self::Palacio => {
                p.espacio(objetivo, Zona::nueva(umbral + 1, 0, 21, y1));
                p.espacio("salón del objetivo", Zona::nueva(22, 0, x1, y1));
                conexion(p, 2, (1, 2), vec![en(21, 8, 1)], None, false);
                conexion(p, 3, (0, 1), vec![en(11, 14, 1)], None, false);
                conexion(p, 4, (1, 2), vec![en(21, 2, 1)], Some(1), false);
                for (id, conexion, x, y) in [(0, 0, 11, 8), (1, 4, 21, 2)] {
                    p.elementos.push(ElementoLocal {
                        id: IdElementoLocal(id),
                        clase: ClaseElemento::PuertaManual {
                            conexion: IdConexion(conexion),
                            tipo: TipoPuerta::Adentro,
                            estado: EstadoPuerta::Cerrada,
                            cerradura: None,
                            derribada: false,
                        },
                        posicion: en(x, y, 1),
                        alto: 2,
                        definido: true,
                    });
                }
                conexion(p, 0, (0, 1), vec![en(11, 8, 1)], Some(0), false);
            }
            Self::Campamento {
                pasos: [norte, sur],
            } => {
                p.espacio(objetivo, Zona::nueva(umbral + 1, 0, x1, y1));
                // Una conexión por cada paso del barranco.
                for (id, y0) in [(0, norte), (2, sur)] {
                    let casillas = vec![en(20, y0, 1), en(20, y0 + 1, 1)];
                    conexion(p, id, (0, 1), casillas, None, false);
                }
            }
            _ => {
                p.espacio(objetivo, Zona::nueva(umbral + 1, 0, x1, y1));
                conexion(p, 0, (0, 1), vec![en(15, 8, 1)], None, false);
            }
        }
        conexion(p, 1, (0, 0), vec![en(2, 8, 1)], None, true);
    }
}

fn en(x: u16, y: u16, z: u16) -> Posicion {
    Posicion { x, y, z }
}

/// Conexión con número fijo, como las numeran las pruebas.
fn conexion(
    p: &mut Plano,
    id: u16,
    separa: (u16, u16),
    recorrido: Vec<Posicion>,
    control: Option<u16>,
    salida: bool,
) {
    p.contexto.conexiones.push(ConexionLocal {
        id: IdConexion(id),
        desde: IdEspacio(separa.0),
        hasta: IdEspacio(separa.1),
        recorrido,
        control: control.map(IdElementoLocal),
        salida,
    });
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
