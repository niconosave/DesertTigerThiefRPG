//! Calles: manzanas de casas separadas por calles y callejones, con una plaza
//! (diseño, 4.1). Se dibuja con la entrada al oeste y la plaza hacia el este,
//! y al final se orienta al azar.
use super::super::super::*;
use super::super::Uso;
use super::super::plano::{Plano, Punto, Zona};
use super::super::tipo::Ambiente;
use super::barrio::Barrio;
use super::{casa, nuevo, orilla, viejo};

/// La tierra de las calles (plan 075); el agua y su orilla van aparte.
const ANCHO: (u16, u16) = (44, 52);
const ALTO: (u16, u16) = (28, 34);
/// La tierra del barrio nuevo (tercera vuelta): la mitad de cada lote es
/// jardín, así que necesita más lugar.
const ANCHO_NUEVO: (u16, u16) = (56, 62);
const ALTO_NUEVO: (u16, u16) = (46, 52);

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
    /// La orilla, sin nada donde amarrar.
    Orilla,
}

impl Amarre {
    /// Junto al mar o a un río hay orilla; el amarre, solo si el lugar lo
    /// tiene: `puerto` o `muelle` (diseño, 4.1, «Primero el lugar»).
    pub(crate) fn de(ambiente: &BTreeSet<Ambiente>) -> Self {
        let agua = ambiente.contains(&Ambiente::Costero) || ambiente.contains(&Ambiente::Fluvial);
        if !agua {
            Self::Ninguno
        } else if ambiente.contains(&Ambiente::Puerto) {
            Self::Puerto
        } else if ambiente.contains(&Ambiente::Muelle) {
            Self::Muelle
        } else {
            Self::Orilla
        }
    }
    /// Se puede amarrar un barco: hay puerto o muelle.
    pub(crate) fn amarra(self) -> bool {
        matches!(self, Self::Puerto | Self::Muelle)
    }
    /// Filas de tierra entre el agua y las casas.
    pub(crate) fn orilla(self) -> u16 {
        match self {
            Self::Ninguno => 0,
            Self::Muelle | Self::Orilla => 2,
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
        Amarre::Ninguno | Amarre::Orilla => {}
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
            for x in elegir(entre(azar, ESPIGONES)?, CALLE_DEL_PUERTO + 4, azar)? {
                espigon(p, x, &|_| filas, azar)?;
            }
        }
    }
    Ok(())
}

/// Un espigón de tierra centrado en `x` que entra en el agua hasta dejar una
/// fila libre (`fin(x)` es la primera fila de tierra en cada columna), con
/// una grúa en la punta y, si cabe, un barco amarrado a un costado.
pub(super) fn espigon(
    p: &mut Plano,
    x: u16,
    fin: &dyn Fn(u16) -> u16,
    azar: &mut dyn FuenteAzar,
) -> Result<(), ErrorEncuentro> {
    let nivel = p.nivel;
    let medio = CALLE_DEL_PUERTO / 2;
    let x0 = x.saturating_sub(medio);
    let x1 = (x0 + CALLE_DEL_PUERTO - 1).min(p.ancho - 1);
    for c in x0..=x1 {
        p.rellenar(Zona::nueva(c, 1, c, fin(c) - 1), Celda::Suelo);
    }
    let punta = if sortear(azar, 2)? == 0 { x0 } else { x1 };
    p.rellenar(Zona::casilla(punta, 1), Celda::Muro);
    // El casco: dos de ancho, pegado al espigón, sin tocar la orilla ni el
    // borde del mapa.
    let (b0, b1) = if sortear(azar, 2)? == 0 && x0 >= 3 {
        (x0 - 2, x0 - 1)
    } else if x1 + 2 < p.ancho {
        (x1 + 1, x1 + 2)
    } else {
        return Ok(());
    };
    let largo = fin(b0).min(fin(b1)).saturating_sub(2).min(4);
    for y in 1..1 + largo {
        for bx in b0..=b1 {
            for z in nivel..=nivel + 1 {
                p.poner(Posicion { x: bx, y, z }, Celda::Muro);
            }
        }
    }
    // El mástil, con la vela.
    p.adorno(
        Posicion {
            x: b0,
            y: 1 + largo / 2,
            z: nivel + 2,
        },
        Adorno::Mastil,
    );
    Ok(())
}

/// Puestos de mercado en la plaza: hileras de una casilla con pasillos entre
/// ellas, salvo junto a `libre` y en `reservada`.
pub(super) fn mercado(p: &mut Plano, plaza: Zona, libre: Posicion, reservada: Option<Zona>) {
    for y in plaza.y0 + 1..plaza.y1 {
        for x in plaza.x0 + 1..plaza.x1 {
            let lejos = (x.abs_diff(libre.x) > 1 || y.abs_diff(libre.y) > 1)
                && !reservada.is_some_and(|r| r.contiene(x, y));
            if lejos && (x - plaza.x0) % 3 == 1 && (y - plaza.y0) % 2 == 1 {
                p.rellenar_sobre(Zona::casilla(x, y), Celda::Muro, libre.z - 1);
                p.puestos_de_mercado.push(Posicion { x, y, z: libre.z });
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
const FILAS_AGUA: (u16, u16) = (12, 16);

pub(crate) fn construir(
    barrio: Barrio,
    frente: Frente,
    ambiente: &BTreeSet<Ambiente>,
    azar: &mut dyn FuenteAzar,
) -> Result<Plano, ErrorEncuentro> {
    let (medida_ancho, medida_alto) = match barrio {
        Barrio::Viejo => (ANCHO, ALTO),
        Barrio::Ordenado => (ANCHO_NUEVO, ALTO_NUEVO),
    };
    let ancho = entre(azar, medida_ancho)?;
    let alto = entre(azar, medida_alto)?;
    let amarre_ = Amarre::de(ambiente);
    let agua = if amarre_ == Amarre::Ninguno {
        0
    } else {
        entre(azar, FILAS_AGUA)?
    };
    // La orilla del barrio viejo es quebrada y la del nuevo, pareja: el
    // tablero suma lo que entra en la tierra y, en L, el agua del costado.
    let forma = match (amarre_, barrio) {
        (Amarre::Ninguno, _) => None,
        (_, Barrio::Viejo) => Some(orilla::Forma::sortear(azar)?),
        (_, Barrio::Ordenado) => Some(orilla::Forma::Pareja),
    };
    let mas_columnas = forma.map_or(0, |f| f.columnas(amarre_));
    let ancho = ancho.min(MAX_ANCHO - mas_columnas) + mas_columnas;
    let y0 = agua + amarre_.orilla() + forma.map_or(0, |f| f.amplitud());
    // Con agua, la tierra se achica para no pasar del alto máximo.
    let alto = alto.min(MAX_PROFUNDIDAD - y0);
    let mut p = Plano::nuevo(ancho, alto + y0, MAX_ALTURA)?;
    p.nivelar(NIVEL)?;
    let (x1, y1) = (ancho - 1, alto + y0 - 1);
    p.rellenar(Zona::nueva(0, 0, x1, y1), Celda::Suelo);
    let costa = forma
        .map(|f| orilla::trazar((p.ancho, p.alto), agua, f, azar))
        .transpose()?;
    match barrio {
        Barrio::Viejo => {
            let plaza = (entre(azar, PLAZA_ANCHO)?, entre(azar, PLAZA_ALTO)?);
            construir_viejo(
                p,
                y0,
                costa.zip(forma),
                plaza,
                frente,
                amarre_,
                ambiente,
                azar,
            )
        }
        Barrio::Ordenado => construir_nuevo(p, y0, costa, frente, ambiente, azar),
    }
}

/// El umbral, la columna antes de la plaza: cada tramo que lo cruza a pie,
/// a cualquier altura, es un acceso a la plaza.
fn accesos_a_la_plaza(p: &mut Plano, x: u16, (afuera, adentro): (IdEspacio, IdEspacio)) {
    for z in 1..p.altura - 1 {
        let mut tramo = vec![];
        for y in 0..=p.alto {
            let a = Posicion { x: x - 1, y, z };
            let b = Posicion { x, y, z };
            let cruza = y < p.alto
                && p.pisable(a)
                && p.pisable(b)
                && p.espacio_en(a) == Some(afuera)
                && p.espacio_en(b) == Some(adentro);
            if cruza {
                tramo.push(b);
            } else if !tramo.is_empty() {
                p.conexion(afuera, adentro, std::mem::take(&mut tramo));
            }
        }
    }
}

/// Lo último de las calles: los espacios de la calle y la plaza, la
/// entrada en el borde oeste y el lugar de honor.
fn terminar(
    mut p: Plano,
    (afuera, adentro): (IdEspacio, IdEspacio),
    medio: u16,
    honor: Posicion,
    azar: &mut dyn FuenteAzar,
) -> Result<Plano, ErrorEncuentro> {
    let entrada = Posicion {
        x: 0,
        y: medio,
        z: p.nivel + 1,
    };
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

/// Las calles del barrio nuevo (plan 075): manzanas con casas sueltas y
/// jardín, a veces una meseta, y la orilla pareja. `y0` es la primera fila
/// de la tierra.
fn construir_nuevo(
    mut p: Plano,
    y0: u16,
    costa: Option<orilla::Orilla>,
    frente: Frente,
    ambiente: &BTreeSet<Ambiente>,
    azar: &mut dyn FuenteAzar,
) -> Result<Plano, ErrorEncuentro> {
    let (x1, y1) = (p.ancho - 1, p.alto - 1);
    let al_agua = frente == Frente::Agua && costa.is_some();
    let fertil = ambiente.contains(&Ambiente::Fertil);
    let barrio_ = nuevo::levantar(
        &mut p,
        Zona::nueva(0, y0, x1, y1),
        al_agua,
        costa.is_some(),
        fertil,
        None,
        azar,
    )?;
    let medio = barrio_.entrada.1;
    let plaza = barrio_.plaza;
    // Junto a la fuente; con el blanco en el agua, en la orilla.
    let honor = if al_agua {
        Posicion {
            x: (plaza.x0 + plaza.x1) / 2,
            y: y0 - 1,
            z: p.nivel + 1,
        }
    } else {
        Posicion {
            x: barrio_.honor.0,
            y: barrio_.honor.1,
            z: barrio_.z_plaza,
        }
    };
    if ambiente.contains(&Ambiente::Mercado) {
        mercado(&mut p, plaza, honor, Some(barrio_.alrededor_de_la_fuente));
    }
    let umbral = plaza.x0 - 1;
    let varadero = match &costa {
        Some(c) => {
            let principal = if al_agua {
                honor.x
            } else {
                entre(azar, (CALLE_DEL_PUERTO, p.ancho / 2 - 2))?
            };
            orilla::levantar_pareja(&mut p, c, ambiente, principal, &[umbral], azar)?
        }
        None => vec![],
    };
    let afuera = p.espacio("calles", Zona::nueva(0, 0, umbral - 1, y1));
    let adentro = p.espacio("plaza", Zona::nueva(umbral, 0, x1, y1));
    nuevo::conectar(&mut p, barrio_, azar)?;
    casa::conectar(&mut p, varadero, azar)?;
    accesos_a_la_plaza(&mut p, umbral, (afuera, adentro));
    terminar(p, (afuera, adentro), medio, honor, azar)
}

/// Las calles del barrio viejo (plan 075): relieve, calles primero y casas
/// con terraza. `filas` es el agua y el comienzo de la tierra.
#[allow(clippy::too_many_arguments)]
fn construir_viejo(
    mut p: Plano,
    y0: u16,
    costa: Option<(orilla::Orilla, orilla::Forma)>,
    plaza_medidas: (u16, u16),
    frente: Frente,
    amarre_: Amarre,
    ambiente: &BTreeSet<Ambiente>,
    azar: &mut dyn FuenteAzar,
) -> Result<Plano, ErrorEncuentro> {
    let (x1, y1) = (p.ancho - 1, p.alto - 1);
    let (costa, forma) = match costa {
        Some((c, f)) => (Some(c), Some(f)),
        None => (None, None),
    };
    // En la bahía la tierra empieza en la fila 0.
    let medio = if forma == Some(orilla::Forma::Bahia) {
        y1 / 2
    } else {
        (y0 + y1) / 2
    };
    let al_agua = frente == Frente::Agua && amarre_.amarra();
    let libre_amarre = entre(azar, (CALLE_DEL_PUERTO, p.ancho / 2 - 2))?;
    let bahia = forma == Some(orilla::Forma::Bahia);
    // En la bahía, la calle al agua sale de su orilla sur; si no, del borde
    // norte de la tierra.
    let inicio = match &costa {
        Some(c) if bahia => {
            let (a, b) = c.columnas(p.ancho);
            let x = entre(azar, (a + 1, b.saturating_sub(4).max(a + 1)))?;
            (x, c.fin[usize::from(x)])
        }
        _ => (libre_amarre, y0),
    };
    let norte = match amarre_ {
        Amarre::Ninguno => None,
        Amarre::Muelle | Amarre::Orilla => Some((inicio, 2)),
        Amarre::Puerto => Some((inicio, CALLE_DEL_PUERTO)),
    };
    let tierra_x1 = x1 - forma.map_or(0, |f| f.columnas(amarre_));
    let tierra = Zona::nueva(0, if bahia { 0 } else { y0 }, tierra_x1, y1);
    let solo_sur = matches!(forma, Some(orilla::Forma::L { .. } | orilla::Forma::Bahia));
    let mojada = |x: u16, y: u16| bahia && costa.as_ref().is_some_and(|c| c.agua(x, y));
    let barrio_ = viejo::levantar(
        &mut p,
        tierra,
        (0, medio),
        plaza_medidas,
        al_agua,
        norte,
        &mojada,
        solo_sur,
        None,
        azar,
    )?;
    let plaza = barrio_.plaza;
    let z = barrio_.z_plaza;
    let honor = match barrio_.junto_al_agua {
        Some((x, y)) => Posicion { x, y, z },
        None => Posicion {
            x: (plaza.x0 + plaza.x1) / 2,
            y: if al_agua {
                y0 - 1
            } else {
                (plaza.y0 + plaza.y1) / 2
            },
            z,
        },
    };
    if ambiente.contains(&Ambiente::Mercado) {
        mercado(&mut p, plaza, honor, None);
    }
    let umbral = plaza.x0 - 1;
    let principal = match &costa {
        Some(c) if bahia => {
            let (a, b) = c.columnas(p.ancho);
            if al_agua && (a..b.saturating_sub(3)).contains(&honor.x) {
                honor.x
            } else {
                inicio.0
            }
        }
        _ if al_agua => honor.x,
        _ => libre_amarre,
    };
    let pilotes = match &costa {
        Some(c) => orilla::levantar(
            &mut p,
            c,
            tierra,
            amarre_,
            ambiente,
            principal,
            &[umbral],
            azar,
        )?,
        None => vec![],
    };
    let afuera = p.espacio("calles", Zona::nueva(0, 0, umbral - 1, y1));
    let adentro = p.espacio("plaza", Zona::nueva(umbral, 0, x1, y1));
    viejo::conectar(&mut p, barrio_, azar)?;
    for casa in pilotes {
        let afuera_puerta = [casa.en.x.wrapping_sub(1), casa.en.x + 1]
            .into_iter()
            .map(|x| Posicion { x, ..casa.en })
            .find(|q| p.pisable(*q) && p.espacio_en(*q) != Some(casa.casa))
            .ok_or("casa sobre pilotes sin orilla enfrente")?;
        let espacio = p.espacio_en(afuera_puerta).ok_or("orilla sin espacio")?;
        let c = p.conexion(espacio, casa.casa, vec![casa.en]);
        if sortear(azar, 4)? != 0 {
            p.puerta(c)?;
        }
    }
    accesos_a_la_plaza(&mut p, umbral, (afuera, adentro));
    terminar(p, (afuera, adentro), medio, honor, azar)
}
