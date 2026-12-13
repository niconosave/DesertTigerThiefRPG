//! Ladera: dos o tres alturas en franjas de borde irregular, separadas por
//! desniveles que se cruzan por rampas, con rocas sueltas (diseño, 4.1).
//! Se dibuja con la entrada al oeste y al final se orienta al azar.
use super::super::super::*;
use super::super::plano::{Plano, Zona};
use super::super::tipo::Ambiente;
use super::calles::entre;
use super::fondo::{self, ALTO, ANCHO, Casilla, Fondo, Rampa};

/// Desnivel entre dos alturas vecinas: la losa sube dos z.
pub(super) const DESNIVEL: u16 = 2;
/// Cuánto se aparta el borde de una altura de su línea recta.
const SINUOSIDAD: i32 = 2;

/// Hacia dónde corren las alturas, mirando desde la entrada.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Sentido {
    /// Suben hacia el fondo.
    Sube,
    /// Bajan hacia el fondo.
    Baja,
    /// Corren de costado: suben hacia un lado.
    Costado,
}

/// Decide las alturas, las rampas y las rocas de una ladera de `ancho ×
/// alto`. Nada de eso toca `evitar`, donde otra receta dibuja encima.
pub(crate) fn trazar(
    ancho: u16,
    alto: u16,
    ambiente: &BTreeSet<Ambiente>,
    evitar: Option<Zona>,
    azar: &mut dyn FuenteAzar,
) -> Result<Fondo, ErrorEncuentro> {
    let mut fondo = Fondo::llano(ancho, alto, ambiente);
    let carril = fondo.carril;
    let alturas = 2 + sortear(azar, 2)? as u16;
    let sentido = [Sentido::Sube, Sentido::Baja, Sentido::Costado][sortear(azar, 3)?];
    // `t` corre a través de las franjas y `s` a lo largo de sus bordes.
    let costado = sentido == Sentido::Costado;
    let (largo, ancho_s) = if costado {
        (alto, ancho)
    } else {
        (ancho, alto)
    };
    let casilla = |t: u16, s: u16| if costado { (s, t) } else { (t, s) };

    // Los bordes entre alturas: líneas que se tuercen de a una casilla.
    let mut bordes: Vec<Vec<u16>> = vec![];
    for i in 1..alturas {
        let base = i32::from(largo * i / alturas);
        let mut desvio = sortear(azar, 3)? as i32 - 1;
        let mut borde = vec![];
        for s in 0..ancho_s {
            if s > 0 {
                desvio = (desvio + sortear(azar, 3)? as i32 - 1).clamp(-SINUOSIDAD, SINUOSIDAD);
            }
            borde.push((base + desvio) as u16);
        }
        bordes.push(borde);
    }
    let franja = |bordes: &[Vec<u16>], t: u16, s: u16| {
        let k = bordes.iter().filter(|b| t >= b[usize::from(s)]).count() as u16;
        match sentido {
            Sentido::Baja => alturas - 1 - k,
            _ => k,
        }
    };

    // Las rampas de cada borde. Un carril cruza el borde a lo largo de `t`:
    // dos casillas del lado bajo y una del alto.
    let mut rampas = vec![];
    for i in 0..bordes.len() {
        let carriles_en = |bordes: &[Vec<u16>], s: u16| -> Option<Vec<[(u16, u16); 3]>> {
            let b = bordes[i][usize::from(s)];
            let antes = franja(bordes, b - 1, s);
            let despues = franja(bordes, b, s);
            let (abajo, medio, arriba) = if antes < despues {
                (b - 2, b - 1, b)
            } else {
                (b + 1, b, b - 1)
            };
            (s..s + carril)
                .map(|s| {
                    let c = [casilla(abajo, s), casilla(medio, s), casilla(arriba, s)];
                    let libre = c
                        .iter()
                        .all(|&(x, y)| evitar.is_none_or(|z| !z.contiene(x, y)));
                    libre.then_some(c)
                })
                .collect()
        };
        // Los lugares posibles, en tramos seguidos: cada tramo lleva al
        // menos una rampa, para que ninguna parte de una altura quede sin
        // subida.
        let mut tramos: Vec<Vec<u16>> = vec![];
        let mut anterior = None;
        for s in 1..ancho_s.saturating_sub(carril) {
            if carriles_en(&bordes, s).is_none() {
                continue;
            }
            match tramos.last_mut() {
                Some(t) if anterior == Some(s - 1) => t.push(s),
                _ => tramos.push(vec![s]),
            }
            anterior = Some(s);
        }
        if tramos.is_empty() {
            return Err("ladera sin lugar para una rampa".into());
        }
        let deseadas = (2 + sortear(azar, 2)?).max(tramos.len());
        for (k, tramo) in tramos.iter().enumerate() {
            // Las rampas que le tocan al tramo, repartidas en partes iguales
            // para que no se toquen.
            let cuantas = deseadas / tramos.len() + usize::from(k < deseadas % tramos.len());
            let caben = (tramo.len() / usize::from(carril + 1)).max(1);
            let cuantas = cuantas.min(caben);
            let parte = tramo.len() / cuantas;
            for j in 0..cuantas {
                let inicio = j * parte;
                let fin = ((j + 1) * parte)
                    .saturating_sub(usize::from(carril))
                    .max(inicio + 1);
                let lugares = &tramo[inicio..fin];
                let s = lugares[sortear(azar, lugares.len())?];
                // El borde corre derecho bajo los carriles de la rampa.
                let b = bordes[i][usize::from(s)];
                for s in s..s + carril {
                    bordes[i][usize::from(s)] = b;
                }
                let carriles = carriles_en(&bordes, s).ok_or("rampa sin lugar")?;
                rampas.push(Rampa { carriles });
            }
        }
    }

    for t in 0..largo {
        for s in 0..ancho_s {
            let (x, y) = casilla(t, s);
            fondo.poner(
                Zona::casilla(x, y),
                Casilla::Tierra(DESNIVEL * franja(&bordes, t, s)),
            );
        }
    }
    fondo.rampas = rampas;
    let respetar: Vec<Zona> = evitar.into_iter().collect();
    fondo.sembrar(fondo::rocas(ambiente), &respetar, azar)?;
    Ok(fondo)
}

pub(crate) fn construir(
    ambiente: &BTreeSet<Ambiente>,
    azar: &mut dyn FuenteAzar,
) -> Result<Plano, ErrorEncuentro> {
    let ancho = entre(azar, ANCHO)?;
    let alto = entre(azar, ALTO)?;
    let fondo = trazar(ancho, alto, ambiente, None, azar)?;
    fondo::sin_asentamiento(fondo, "ladera", azar)
}
