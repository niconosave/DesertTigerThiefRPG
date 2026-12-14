//! Calles: manzanas de casas separadas por calles y callejones, con una plaza
//! (diseño, 4.1). Se dibuja con la entrada al oeste y la plaza hacia el este,
//! y al final se orienta al azar.
use super::super::super::*;
use super::super::Uso;
use super::super::plano::{Plano, Punto, Zona};
use super::super::tipo::Ambiente;
use super::barrio::{Barrio, levantar, puertas};

const ALTURA: u16 = 8;
const ANCHO: (u16, u16) = (36, 44);
const ALTO: (u16, u16) = (22, 28);

/// Un número entre los extremos, incluidos.
pub(super) fn entre(azar: &mut dyn FuenteAzar, (a, b): (u16, u16)) -> Result<u16, ErrorEncuentro> {
    Ok(a + sortear(azar, usize::from(b - a + 1))? as u16)
}

/// Dónde amarran los barcos (contrato 15, 4.5, plan 070).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Amarre {
    Ninguno,
    /// Planchas de madera puestas donde se pudo.
    Muelle,
    /// Malecón de piedra con grúas y una calle ancha para la carga.
    Puerto,
}

impl Amarre {
    /// Junto al mar o a un río hay amarre: puerto en una ciudad, muelle en
    /// lo demás.
    pub(crate) fn de(ambiente: &BTreeSet<Ambiente>) -> Self {
        let agua = ambiente.contains(&Ambiente::Costero) || ambiente.contains(&Ambiente::Fluvial);
        match (agua, ambiente.contains(&Ambiente::Ciudad)) {
            (false, _) => Self::Ninguno,
            (true, true) => Self::Puerto,
            (true, false) => Self::Muelle,
        }
    }
    /// Filas de tierra entre el agua y las casas.
    pub(crate) fn orilla(self) -> u16 {
        match self {
            Self::Ninguno => 0,
            Self::Muelle => 2,
            Self::Puerto => 3,
        }
    }
}

/// Plataformas del muelle: cuántas, ancho y largo.
const PLATAFORMAS: (u16, u16) = (2, 4);
const ANCHO_PLATAFORMA: (u16, u16) = (1, 2);
const LARGO_PLATAFORMA: (u16, u16) = (2, 5);
/// Espigones del puerto: cuántos; su ancho es el de la calle del puerto.
const ESPIGONES: (u16, u16) = (2, 3);
/// Ancho de la calle que sale del puerto.
pub(super) const CALLE_DEL_PUERTO: u16 = 3;

/// Dónde espera el blanco de la misión en las calles (diseño, 4.1,
/// «Ciudad»).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Frente {
    /// En la plaza, como siempre.
    Plaza,
    /// En el amarre, junto a los barcos: la gente del mar.
    Agua,
}

/// El agua del amarre en las `filas` del norte, hundida un nivel bajo la
/// orilla, de mar o de río; y encima, las plataformas del muelle o los
/// espigones del puerto con sus barcos. La primera plataforma o espigón va
/// centrada en `principal`; las columnas de `libres` quedan sin nada.
#[allow(clippy::too_many_arguments)]
pub(super) fn amarre(
    p: &mut Plano,
    amarre: Amarre,
    filas: u16,
    ambiente: &BTreeSet<Ambiente>,
    principal: u16,
    libres: &[u16],
    azar: &mut dyn FuenteAzar,
) -> Result<(), ErrorEncuentro> {
    if amarre == Amarre::Ninguno {
        return Ok(());
    }
    let agua = if ambiente.contains(&Ambiente::Costero) {
        Agua::Mar
    } else {
        Agua::Rio(if sortear(azar, 2)? == 0 {
            Rumbo::Este
        } else {
            Rumbo::Oeste
        })
    };
    let nivel = p.nivel;
    p.inundar(
        Zona::nueva(0, 0, p.ancho - 1, filas - 1),
        nivel - 2,
        2,
        agua,
    );
    let mut columnas: Vec<u16> = (2..p.ancho - 4)
        .filter(|x| libres.iter().all(|l| x.abs_diff(*l) > 3))
        .collect();
    // Elige la columna de cada pieza: la primera, la principal; las demás,
    // al azar y con `separacion` de agua entre una y otra.
    let mut elegir = |cuantas: u16,
                      separacion: u16,
                      azar: &mut dyn FuenteAzar|
     -> Result<Vec<u16>, ErrorEncuentro> {
        let mut puestas = vec![principal];
        while puestas.len() < usize::from(cuantas) {
            columnas.retain(|x| puestas.iter().all(|q| x.abs_diff(*q) > separacion));
            if columnas.is_empty() {
                break;
            }
            puestas.push(columnas[sortear(azar, columnas.len())?]);
        }
        Ok(puestas)
    };
    match amarre {
        Amarre::Ninguno => {}
        Amarre::Muelle => {
            for x in elegir(entre(azar, PLATAFORMAS)?, 3, azar)? {
                let ancho = entre(azar, ANCHO_PLATAFORMA)?;
                let largo = entre(azar, LARGO_PLATAFORMA)?.min(filas - 1);
                // El tablero, al nivel de la orilla, sobre el agua.
                for y in filas - largo..filas {
                    for x in x..(x + ancho).min(p.ancho) {
                        p.poner(Posicion { x, y, z: nivel }, Celda::Suelo);
                    }
                }
            }
        }
        Amarre::Puerto => {
            // Espigones de tierra que entran en el agua hasta dejar una fila
            // libre, con un barco amarrado a un costado y una grúa en la
            // punta.
            let medio = CALLE_DEL_PUERTO / 2;
            for x in elegir(entre(azar, ESPIGONES)?, CALLE_DEL_PUERTO + 4, azar)? {
                let x0 = x.saturating_sub(medio);
                let x1 = (x0 + CALLE_DEL_PUERTO - 1).min(p.ancho - 1);
                p.rellenar(Zona::nueva(x0, 1, x1, filas - 1), Celda::Suelo);
                let punta = if sortear(azar, 2)? == 0 { x0 } else { x1 };
                p.rellenar(Zona::casilla(punta, 1), Celda::Muro);
                // El casco: dos de ancho, pegado al espigón, sin tocar la
                // orilla ni el borde del mapa.
                let (b0, b1) = if sortear(azar, 2)? == 0 && x0 >= 3 {
                    (x0 - 2, x0 - 1)
                } else if x1 + 2 < p.ancho {
                    (x1 + 1, x1 + 2)
                } else {
                    continue;
                };
                let largo = filas.saturating_sub(2).min(4);
                for y in 1..1 + largo {
                    for bx in b0..=b1 {
                        for z in nivel..=nivel + 1 {
                            p.poner(Posicion { x: bx, y, z }, Celda::Muro);
                        }
                    }
                }
                // El mástil, con la vela recogida encima.
                let m = Posicion {
                    x: b0,
                    y: 1 + largo / 2,
                    z: nivel + 2,
                };
                p.adorno(m, Adorno::Mastil);
            }
        }
    }
    Ok(())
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

/// Plaza: ancho y alto.
const PLAZA_ANCHO: (u16, u16) = (5, 7);
const PLAZA_ALTO: (u16, u16) = (4, 6);
/// Nivel de la losa: deja lugar abajo para el agua hundida.
const NIVEL: u16 = 2;
/// Filas de agua del amarre.
const FILAS_AGUA: (u16, u16) = (4, 6);

/// Los cortes de una línea en tramos de casillas caminables, salteando las
/// que `ocupada` dice.
pub(super) fn tramos_libres(
    desde: u16,
    hasta: u16,
    ocupada: impl Fn(u16) -> bool,
) -> Vec<(u16, u16)> {
    let mut v = vec![];
    let mut inicio = None;
    for k in desde..=hasta + 1 {
        let libre = k <= hasta && !ocupada(k);
        match (libre, inicio) {
            (true, None) => inicio = Some(k),
            (false, Some(i)) => {
                v.push((i, k - 1));
                inicio = None;
            }
            _ => {}
        }
    }
    v
}

pub(crate) fn construir(
    barrio: Barrio,
    frente: Frente,
    ambiente: &BTreeSet<Ambiente>,
    azar: &mut dyn FuenteAzar,
) -> Result<Plano, ErrorEncuentro> {
    let ancho = entre(azar, ANCHO)?;
    let alto = entre(azar, ALTO)?;
    let amarre_ = Amarre::de(ambiente);
    let agua = if amarre_ == Amarre::Ninguno {
        0
    } else {
        entre(azar, FILAS_AGUA)?
    };
    let y0 = agua + amarre_.orilla();
    let mut p = Plano::nuevo(ancho, alto + y0, ALTURA)?;
    p.nivelar(NIVEL)?;
    let z = NIVEL + 1;
    let (x1, y1) = (ancho - 1, alto + y0 - 1);
    p.rellenar(Zona::nueva(0, 0, x1, y1), Celda::Suelo);

    // Lo que se reserva antes de las casas: la plaza en la mitad del fondo,
    // la entrada y, con puerto, la calle que sale del malecón.
    let (pw, ph) = (entre(azar, PLAZA_ANCHO)?, entre(azar, PLAZA_ALTO)?);
    let px = entre(azar, (ancho / 2 + 2, x1 - pw))?;
    // La gente del mar espera en el amarre: la plaza se abre sobre la orilla.
    let al_agua = frente == Frente::Agua && amarre_ != Amarre::Ninguno;
    let py = if al_agua {
        y0
    } else {
        entre(azar, (y0 + 1, y1 - ph))?
    };
    let plaza = Zona::nueva(px, py, px + pw - 1, py + ph - 1);
    let medio = (y0 + y1) / 2;
    let entrada_zona = Zona::nueva(0, medio - 1, 1, medio + 1);
    let libre_amarre = entre(azar, (CALLE_DEL_PUERTO, ancho / 2 - 2))?;
    // Un segundo paso a la plaza: una calle que cruza el umbral lejos de
    // ella, por el lado donde hay más lugar.
    let umbral = plaza.x0 - 1;
    let (arriba, abajo) = (plaza.y0 - y0, y1 - plaza.y1);
    let cruce = if arriba >= abajo {
        (y0 + plaza.y0) / 2
    } else {
        (plaza.y1 + y1) / 2
    };
    let cruce = Zona::nueva(umbral - 2, cruce, umbral + 1, cruce + 1);
    let mut reservas = vec![plaza, entrada_zona, cruce];
    if amarre_ == Amarre::Puerto {
        reservas.push(Zona::nueva(
            libre_amarre - 1,
            y0,
            libre_amarre + 1,
            (y0 + 5).min(y1),
        ));
    }
    let semillas = [(0, medio)];
    let barrio_ = levantar(
        &mut p,
        Zona::nueva(0, y0, x1, y1),
        barrio,
        &reservas,
        &semillas,
        azar,
    )?;
    let honor = Posicion {
        x: (plaza.x0 + plaza.x1) / 2,
        y: if al_agua {
            y0 - 1
        } else {
            (plaza.y0 + plaza.y1) / 2
        },
        z,
    };
    if ambiente.contains(&Ambiente::Mercado) {
        mercado(&mut p, plaza, honor);
    }
    // El umbral, una columna antes de la plaza: los tramos de calle que lo
    // cruzan son los accesos a la plaza.
    let principal = if al_agua { honor.x } else { libre_amarre };
    amarre(&mut p, amarre_, agua, ambiente, principal, &[umbral], azar)?;
    let afuera = p.espacio("calles", Zona::nueva(0, 0, umbral - 1, y1));
    let adentro = p.espacio("plaza", Zona::nueva(umbral, 0, x1, y1));
    let espacio_de = |x: u16, _| if x < umbral { afuera } else { adentro };
    puertas(&mut p, &barrio_.casas, espacio_de, azar)?;
    // Del agua no se cruza: los tramos empiezan en la orilla.
    let pisable = |x: u16, y: u16| (agua..y0).contains(&y) || barrio_.calle.contains(&(x, y));
    for (a, b) in tramos_libres(agua, y1, |y| !pisable(umbral, y) || !pisable(umbral - 1, y)) {
        let recorrido = (a..=b).map(|y| Posicion { x: umbral, y, z }).collect();
        p.conexion(afuera, adentro, recorrido);
    }

    // La entrada, en el borde oeste.
    let entrada = Posicion { x: 0, y: medio, z };
    salida(&mut p, afuera, entrada);
    p.entrada = entrada;
    p.punto(Punto::Honor, honor);
    p.referencias = vec![("entrada".into(), entrada), ("objetivo".into(), honor)];
    p.espacio_entrada = afuera;
    p.espacio_blanco = adentro;
    p.uso(afuera, Uso::Calle);
    p.uso(adentro, Uso::Plaza);
    p.orientar(azar)?;
    Ok(p)
}
