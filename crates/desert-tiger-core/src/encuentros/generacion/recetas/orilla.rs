//! La orilla de las calles (diseño, 4.1, «Ciudad con relieve»; contrato 15,
//! 4.5, plan 075). La del barrio viejo es quebrada, en L, en zigzag o en
//! bahía, con casas sobre pilotes y una pasarela de madera que corre a lo
//! largo y las rodea; el muelle suma salidas sobre pilotes y el puerto,
//! espigones. La del barrio nuevo es pareja, con un amarradero de piedra y
//! un varadero, o un muelle chico.
use super::super::super::*;
use super::super::Uso;
use super::super::plano::{Plano, Zona};
use super::super::tipo::Ambiente;
use super::calles::{Amarre, CALLE_DEL_PUERTO, entre, espigon};
use super::casa::Pendiente;

/// Cuánto entra la orilla en la tierra, como mucho: el tablero lo suma.
const AMPLITUD: u16 = 4;
/// Lo mismo en la orilla pareja, y lo que mide su único giro.
const AMPLITUD_PAREJA: u16 = 2;
const GIRO_PAREJO: (u16, u16) = (1, 2);
/// Ancho del agua del costado, en L.
const LADO: (u16, u16) = (8, 10);
/// Giros de la orilla norte: en zigzag y en L.
const GIROS_ZIGZAG: (u16, u16) = (3, 5);
const GIROS_L: (u16, u16) = (1, 2);
const GIROS_BAHIA: (u16, u16) = (2, 4);
const GIRO: (u16, u16) = (2, 4);
/// Casas sobre pilotes y su ancho.
const CASAS: (u16, u16) = (1, 3);
const ANCHO_CASA: (u16, u16) = (5, 7);
/// Salidas del muelle: cuántas, ancho y largo.
const SALIDAS: (u16, u16) = (2, 4);
const ANCHO_SALIDA: (u16, u16) = (1, 2);
const LARGO_SALIDA: (u16, u16) = (2, 5);
/// Espigones del puerto.
const ESPIGONES: (u16, u16) = (2, 3);
/// Lo que la pasarela deja sin cubrir en cada punta.
const PUNTA: (u16, u16) = (2, 5);
/// Barrio nuevo: probabilidad, 1 de n, del muelle chico en vez del
/// amarradero; largo de su plancha.
const MUELLE_CHICO: usize = 3;
const PLANCHA: (u16, u16) = (4, 6);
/// Filas de agua que el amarradero deja libres al norte.
const AGUA_LIBRE: u16 = 2;
/// Barcos de cada lado del amarradero y el largo de su casco (el ancho es
/// 2), de popa contra la piedra.
const BARCOS: (u16, u16) = (2, 4);
const LARGO_BARCO: u16 = 4;
/// Ancho del varadero.
const VARADERO: u16 = 3;

/// La forma de la orilla.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Forma {
    Zigzag,
    /// El agua también ocupa el costado este, `lado` de ancho.
    L {
        lado: u16,
    },
    /// El agua es una bahía en la esquina noreste y el barrio la rodea.
    Bahia,
    /// La del barrio nuevo: recta o con un giro suave.
    Pareja,
}

impl Forma {
    pub(crate) fn sortear(azar: &mut dyn FuenteAzar) -> Result<Self, ErrorEncuentro> {
        Ok(match sortear(azar, 3)? {
            0 => Self::Zigzag,
            1 => Self::L {
                lado: entre(azar, LADO)?,
            },
            _ => Self::Bahia,
        })
    }
    /// Columnas que suma el tablero.
    pub(crate) fn columnas(self, amarre: Amarre) -> u16 {
        match self {
            Self::Zigzag | Self::Bahia | Self::Pareja => 0,
            Self::L { lado } => lado + amarre.orilla(),
        }
    }
    /// Filas que suma el tablero: lo que la orilla entra en la tierra.
    pub(crate) fn amplitud(self) -> u16 {
        if self == Self::Pareja {
            AMPLITUD_PAREJA
        } else {
            AMPLITUD
        }
    }
}

/// Dónde está el agua: hasta qué fila llega en cada columna del norte y,
/// en L, desde qué columna empieza en cada fila del este.
pub(crate) struct Orilla {
    /// Primera fila de tierra de cada columna.
    pub fin: Vec<u16>,
    /// Primera columna de agua de cada fila, en L y en la bahía.
    pub este: Option<Vec<u16>>,
    /// En la bahía, el agua es donde se cruzan las dos.
    pub bahia: bool,
}

impl Orilla {
    pub(crate) fn agua(&self, x: u16, y: u16) -> bool {
        let norte = y < self.fin[usize::from(x)];
        let este = self.este.as_ref().is_some_and(|e| x >= e[usize::from(y)]);
        if self.bahia {
            norte && este
        } else {
            norte || este
        }
    }

    /// Las columnas del agua del norte, de donde salen los espigones y las
    /// salidas: desde `.0` hasta antes de `.1`.
    pub(crate) fn columnas(&self, ancho: u16) -> (u16, u16) {
        let este = self.este.iter().flatten();
        if self.bahia {
            (este.max().map_or(0, |x| x + 2), ancho)
        } else {
            (0, este.min().copied().unwrap_or(ancho))
        }
    }
}

/// Un perfil de `largo` casillas, entre 0 y `tope`, con `giros` cambios
/// de `giro` casillas.
fn perfil(
    largo: u16,
    giros: u16,
    (tope, giro): (u16, (u16, u16)),
    azar: &mut dyn FuenteAzar,
) -> Result<Vec<u16>, ErrorEncuentro> {
    let mut cortes = BTreeSet::new();
    for _ in 0..giros {
        if largo > 8 {
            cortes.insert(entre(azar, (3, largo - 4))?);
        }
    }
    let mut d = sortear(azar, usize::from(tope) + 1)? as u16;
    let mut v = vec![];
    for x in 0..largo {
        if cortes.contains(&x) {
            let s = entre(azar, (giro.0.min(tope), giro.1.min(tope)))?;
            let arriba = d + s <= tope;
            let abajo = d >= s;
            d = match (arriba, abajo) {
                (true, true) if sortear(azar, 2)? == 0 => d + s,
                (true, _) => d + s,
                (_, true) => d - s,
                _ => tope - d,
            };
        }
        v.push(d);
    }
    Ok(v)
}

/// La forma de la orilla en un tablero de `ancho` × `alto` con `agua`
/// filas de agua al norte, como poco.
pub(crate) fn trazar(
    (ancho, alto): (u16, u16),
    agua: u16,
    forma: Forma,
    azar: &mut dyn FuenteAzar,
) -> Result<Orilla, ErrorEncuentro> {
    let giros = match forma {
        Forma::Zigzag => entre(azar, GIROS_ZIGZAG)?,
        Forma::L { .. } => entre(azar, GIROS_L)?,
        Forma::Bahia => entre(azar, GIROS_BAHIA)?,
        // Recta o con un solo giro, por igual.
        Forma::Pareja => sortear(azar, 2)? as u16,
    };
    // La bahía entra 4 casillas más en la tierra.
    let hondo = if forma == Forma::Bahia {
        agua + 4
    } else {
        agua
    };
    let medida = if forma == Forma::Pareja {
        (AMPLITUD_PAREJA, GIRO_PAREJO)
    } else {
        (AMPLITUD, GIRO)
    };
    let fin = perfil(ancho, giros, medida, azar)?
        .into_iter()
        .map(|d| hondo + d)
        .collect();
    let este = match forma {
        Forma::Zigzag | Forma::Pareja => None,
        Forma::Bahia => Some(
            perfil(alto, entre(azar, GIROS_L)?, (AMPLITUD, GIRO), azar)?
                .into_iter()
                .map(|d| ancho * 2 / 5 + d)
                .collect(),
        ),
        Forma::L { lado } => Some(
            perfil(alto, 1, (2, GIRO), azar)?
                .into_iter()
                .map(|d| ancho - lado + d)
                .collect(),
        ),
    };
    Ok(Orilla {
        fin,
        este,
        bahia: forma == Forma::Bahia,
    })
}

/// La puerta de una casa sobre pilotes, para conectarla cuando están los
/// espacios de la calle.
pub(crate) struct PuertaPendiente {
    pub casa: IdEspacio,
    pub en: Posicion,
}

/// El agua, las casas sobre pilotes, la pasarela y, según el amarre, las
/// salidas del muelle o los espigones del puerto. La primera salida o el
/// primer espigón van en `principal`; cerca de `libres` no va ninguno.
#[allow(clippy::too_many_arguments)]
pub(crate) fn levantar(
    p: &mut Plano,
    orilla: &Orilla,
    tierra: Zona,
    amarre: Amarre,
    ambiente: &BTreeSet<Ambiente>,
    principal: u16,
    libres: &[u16],
    azar: &mut dyn FuenteAzar,
) -> Result<Vec<PuertaPendiente>, ErrorEncuentro> {
    inundar(p, orilla, ambiente, azar)?;
    let lejos = |x: u16, d: u16| libres.iter().all(|l| x.abs_diff(*l) > d);
    // Las columnas del agua del norte.
    let (borde_oeste, borde_este) = orilla.columnas(p.ancho);
    let mut ocupadas: Vec<(u16, u16)> = vec![];
    let mut espigones: Vec<(u16, u16)> = vec![];

    // El puerto: espigones de tierra.
    if amarre == Amarre::Puerto {
        let mut columnas: Vec<u16> = (borde_oeste.max(3)..borde_este.saturating_sub(4))
            .filter(|&x| lejos(x, 3))
            .collect();
        let mut puestos = vec![principal];
        while puestos.len() < usize::from(entre(azar, ESPIGONES)?) {
            columnas.retain(|x| {
                puestos
                    .iter()
                    .all(|q| x.abs_diff(*q) > CALLE_DEL_PUERTO + 4)
            });
            if columnas.is_empty() {
                break;
            }
            puestos.push(columnas[sortear(azar, columnas.len())?]);
        }
        for &x in &puestos {
            espigon(p, x, &|c| orilla.fin[usize::from(c)], azar)?;
            ocupadas.push((x.saturating_sub(4), x + 4));
            espigones.push((x.saturating_sub(4), x + 4));
        }
    }

    // Las casas sobre pilotes: en un tramo recto, con parte sobre el agua y
    // una fila de orilla libre detrás.
    let mut puertas = vec![];
    let mut casas = vec![];
    let cuantas = if orilla.bahia { 0 } else { entre(azar, CASAS)? };
    for _ in 0..cuantas {
        let w = entre(azar, ANCHO_CASA)?;
        let mut posibles = vec![];
        for x0 in 2..borde_este.saturating_sub(w + 2) {
            let e = orilla.fin[usize::from(x0)];
            let recto = (x0 - 1..=x0 + w).all(|x| orilla.fin[usize::from(x)] == e);
            let libre = ocupadas.iter().all(|&(a, b)| x0 + w + 1 < a || x0 > b + 1)
                && (x0..x0 + w).all(|x| lejos(x, 2))
                && x0 != principal;
            if recto && libre && e + 3 <= tierra.y0 && e >= 5 {
                posibles.push((x0, e));
            }
        }
        if posibles.is_empty() {
            break;
        }
        let (x0, e) = posibles[sortear(azar, posibles.len())?];
        let casa = Zona::nueva(x0, e - 3, x0 + w - 1, e + 1);
        ocupadas.push((x0, x0 + w - 1));
        casas.push(casa);
        puertas.push(casa_sobre_pilotes(p, casa, e, azar)?);
    }

    // La pasarela: sobre el agua que toca la orilla o una casa, salvo en
    // las puntas y junto a los espigones.
    let (ini, fin) = (entre(azar, PUNTA)?, entre(azar, PUNTA)?);
    let en_casa = |x: u16, y: u16| casas.iter().any(|c| c.contiene(x, y));
    let mojada = |x: u16, y: u16| orilla.agua(x, y) && !en_casa(x, y);
    let mut tablas = BTreeSet::new();
    for y in 0..p.alto {
        for x in ini..p.ancho.saturating_sub(fin) {
            if !mojada(x, y)
                || y + fin >= p.alto
                || espigones.iter().any(|&(a, b)| (a..=b).contains(&x))
            {
                continue;
            }
            let toca = [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .any(|&(dx, dy)| {
                    let (Ok(nx), Ok(ny)) = (
                        u16::try_from(i32::from(x) + dx),
                        u16::try_from(i32::from(y) + dy),
                    ) else {
                        return false;
                    };
                    nx < p.ancho && ny < p.alto && !mojada(nx, ny)
                });
            if toca {
                tablas.insert((x, y));
            }
        }
    }
    for &(x, y) in &tablas.clone() {
        tabla(p, x, y);
    }

    // Las salidas del muelle, sobre pilotes, hacia el agua del norte.
    if amarre == Amarre::Muelle {
        let mut columnas: Vec<u16> = ((ini + 1).max(borde_oeste)
            ..borde_este.saturating_sub(fin + 2))
            .filter(|&x| lejos(x, 3) && !casas.iter().any(|c| x + 1 >= c.x0 && x <= c.x1 + 1))
            .collect();
        let mut puestas = vec![principal];
        while puestas.len() < usize::from(entre(azar, SALIDAS)?) {
            columnas.retain(|x| puestas.iter().all(|q| x.abs_diff(*q) > 3));
            if columnas.is_empty() {
                break;
            }
            puestas.push(columnas[sortear(azar, columnas.len())?]);
        }
        for x in puestas {
            let ancho = entre(azar, ANCHO_SALIDA)?;
            let largo = entre(azar, LARGO_SALIDA)?;
            for c in x..(x + ancho).min(borde_este) {
                let e = orilla.fin[usize::from(c)];
                // Desde la pasarela (fila e - 1) hacia el norte.
                for y in e.saturating_sub(1 + largo).max(1)..e {
                    if mojada(c, y) {
                        tabla(p, c, y);
                    }
                }
            }
        }
    }
    Ok(puertas)
}

/// El agua, hundida: de mar o de río.
fn inundar(
    p: &mut Plano,
    orilla: &Orilla,
    ambiente: &BTreeSet<Ambiente>,
    azar: &mut dyn FuenteAzar,
) -> Result<(), ErrorEncuentro> {
    let nivel = p.nivel;
    let clase = if ambiente.contains(&Ambiente::Costero) {
        Agua::Mar
    } else {
        Agua::Rio(if sortear(azar, 2)? == 0 {
            Rumbo::Este
        } else {
            Rumbo::Oeste
        })
    };
    for y in 0..p.alto {
        for x in 0..p.ancho {
            if orilla.agua(x, y) {
                p.inundar(Zona::casilla(x, y), nivel - 2, 2, clase);
            }
        }
    }
    Ok(())
}

/// La orilla pareja del barrio nuevo: el agua y, en `principal`, un muelle
/// chico o un amarradero de piedra con sus barcos; con el amarradero, un
/// varadero en otro tramo recto de la orilla, lejos de `libres`. Devuelve
/// las escaleras del varadero, que se conectan cuando están los espacios
/// de la calle.
pub(crate) fn levantar_pareja(
    p: &mut Plano,
    orilla: &Orilla,
    ambiente: &BTreeSet<Ambiente>,
    principal: u16,
    libres: &[u16],
    azar: &mut dyn FuenteAzar,
) -> Result<Vec<Pendiente>, ErrorEncuentro> {
    inundar(p, orilla, ambiente, azar)?;
    let nivel = p.nivel;
    let fin = |x: u16| orilla.fin[usize::from(x)];
    if sortear(azar, MUELLE_CHICO)? == 0 {
        // El muelle chico: una plancha recta de 2 de ancho, sobre pilotes.
        let largo = entre(azar, PLANCHA)?;
        for c in principal..(principal + 2).min(p.ancho - 1) {
            for y in fin(c).saturating_sub(largo).max(1)..fin(c) {
                tabla(p, c, y);
            }
        }
        return Ok(vec![]);
    }
    // El amarradero: una calle de piedra de 3 de ancho que entra en el agua
    // hasta dejar 2 filas libres.
    let x0 = principal.saturating_sub(CALLE_DEL_PUERTO / 2).max(1);
    let x1 = (x0 + CALLE_DEL_PUERTO - 1).min(p.ancho - 2);
    for c in x0..=x1 {
        p.rellenar(Zona::nueva(c, AGUA_LIBRE, c, fin(c) - 1), Celda::Suelo);
    }
    // Los barcos, de popa contra la piedra, uno al lado del otro, sin tocar
    // la orilla ni el borde del tablero.
    for oeste in [true, false] {
        let (b0, b1) = if oeste {
            if x0 < LARGO_BARCO + 2 {
                continue;
            }
            (x0 - LARGO_BARCO, x0 - 1)
        } else {
            if x1 + LARGO_BARCO + 2 > p.ancho {
                continue;
            }
            (x1 + 1, x1 + LARGO_BARCO)
        };
        let mut y = AGUA_LIBRE;
        for _ in 0..entre(azar, BARCOS)? {
            if (b0..=b1).any(|c| y + 2 >= fin(c)) {
                break;
            }
            for c in b0..=b1 {
                for f in y..=y + 1 {
                    for z in nivel..=nivel + 1 {
                        p.poner(Posicion { x: c, y: f, z }, Celda::Muro);
                    }
                }
            }
            p.adorno(
                Posicion {
                    x: (b0 + b1) / 2,
                    y,
                    z: nivel + 2,
                },
                Adorno::Mastil,
            );
            y += 3;
        }
    }
    // El varadero: una barranca de 3 de ancho que baja al agua hasta un
    // nivel por debajo de la superficie, en un tramo recto de la orilla,
    // lejos del amarradero y de sus barcos.
    let lejos = |c: u16| {
        libres
            .iter()
            .all(|l| (c..c + VARADERO).all(|x| x.abs_diff(*l) > 1))
            && (c + VARADERO + 1 < x0.saturating_sub(LARGO_BARCO) || c > x1 + LARGO_BARCO + 1)
    };
    let posibles: Vec<u16> = (2..p.ancho.saturating_sub(VARADERO + 2))
        .filter(|&c| {
            let e = fin(c);
            (c - 1..=c + VARADERO).all(|x| fin(x) == e) && e >= AGUA_LIBRE + 3 && lejos(c)
        })
        .collect();
    let mut pendientes = vec![];
    if !posibles.is_empty() {
        let c0 = posibles[sortear(azar, posibles.len())?];
        let e = fin(c0);
        let varadero = p.espacio("varadero", Zona::nueva(c0, e - 2, c0 + VARADERO - 1, e - 1));
        // Público, como el muelle (contrato 15, 4.16).
        p.uso(varadero, Uso::Muelle);
        for x in c0..c0 + VARADERO {
            let en = |y: u16, z: u16| Posicion { x, y, z };
            pendientes.push(Pendiente::Escalera {
                desde: None,
                hasta: Some(varadero),
                recorrido: vec![en(e, nivel + 1), en(e - 1, nivel), en(e - 2, nivel - 1)],
            });
        }
    }
    Ok(pendientes)
}

/// Una tabla de madera al nivel de la orilla, sobre el agua, con un pilote
/// debajo cada dos casillas.
pub(crate) fn tabla(p: &mut Plano, x: u16, y: u16) {
    let nivel = p.nivel;
    p.poner(Posicion { x, y, z: nivel }, Celda::Suelo);
    if (x + y).is_multiple_of(2) {
        p.poner(Posicion { x, y, z: nivel - 1 }, Celda::Muro);
    }
}

/// Una casa de un piso con las tres filas del norte sobre el agua: el piso
/// es una plataforma sobre pilotes. La puerta da a la orilla por un costado,
/// en la primera fila de tierra (`e`).
fn casa_sobre_pilotes(
    p: &mut Plano,
    casa: Zona,
    e: u16,
    azar: &mut dyn FuenteAzar,
) -> Result<PuertaPendiente, ErrorEncuentro> {
    let nivel = p.nivel;
    let interior = Zona::nueva(casa.x0 + 1, casa.y0 + 1, casa.x1 - 1, casa.y1 - 1);
    for y in casa.y0..=casa.y1 {
        for x in casa.x0..=casa.x1 {
            if y < e {
                tabla(p, x, y);
            }
            let pared = !interior.contiene(x, y);
            for z in nivel + 1..=nivel + 2 {
                p.poner(
                    Posicion { x, y, z },
                    if pared { Celda::Muro } else { Celda::Aire },
                );
            }
            p.poner(Posicion { x, y, z: nivel + 3 }, Celda::Suelo);
        }
    }
    let x = if sortear(azar, 2)? == 0 {
        casa.x0
    } else {
        casa.x1
    };
    for z in nivel + 1..=nivel + 2 {
        p.poner(Posicion { x, y: e, z }, Celda::Aire);
    }
    let espacio = p.espacio_entre("casa", interior, nivel + 1, nivel + 3);
    p.uso(espacio, Uso::Casa);
    Ok(PuertaPendiente {
        casa: espacio,
        en: Posicion {
            x,
            y: e,
            z: nivel + 1,
        },
    })
}
