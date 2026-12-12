//! Ladera: dos o tres alturas en franjas de borde irregular, separadas por
//! desniveles que se cruzan por rampas, con rocas sueltas (diseño, 4.1).
//! Se dibuja con la entrada al oeste y al final se orienta al azar.
//!
//! La receta se arma en dos tiempos: `trazar` decide la altura de cada
//! casilla y dónde van las rampas, y `Trazado::dibujar` lo escribe en el
//! plano. Entre uno y otro, el campamento nivela su recinto y abre el
//! barranco.
use super::super::super::*;
use super::super::plano::{Plano, Punto, Zona, sembrar};
use super::super::tipo::Ambiente;
use super::calles::{entre, salida};

const ANCHO: (u16, u16) = (36, 44);
const ALTO: (u16, u16) = (22, 28);
pub(super) const ALTURA: u16 = 8;
/// Desnivel entre dos alturas vecinas: la losa sube dos z.
pub(super) const DESNIVEL: u16 = 2;
/// Cuánto se aparta el borde de una altura de su línea recta.
const SINUOSIDAD: i32 = 2;
/// Rocas cada cien casillas; el doble si el lugar es rocoso.
const ROCAS: usize = 4;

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

/// Una rampa: sus carriles, cada uno de la casilla de abajo a la de arriba.
#[derive(Clone, Debug)]
pub(crate) struct Rampa {
    pub carriles: Vec<[(u16, u16); 3]>,
}

/// La ladera antes de dibujarse.
pub(crate) struct Trazado {
    pub ancho: u16,
    pub alto: u16,
    /// La losa de cada casilla, por filas; `None` es un hueco sin fondo.
    pisos: Vec<Option<u16>>,
    pub rampas: Vec<Rampa>,
    /// Ancho de las rampas y los pasos: uno con `riscoEstrecho`.
    pub carril: u16,
}

impl Trazado {
    pub(crate) fn piso(&self, x: u16, y: u16) -> Option<u16> {
        self.pisos[usize::from(y) * usize::from(self.ancho) + usize::from(x)]
    }
    pub(crate) fn poner_piso(&mut self, zona: Zona, piso: Option<u16>) {
        for y in zona.y0..=zona.y1 {
            for x in zona.x0..=zona.x1 {
                self.pisos[usize::from(y) * usize::from(self.ancho) + usize::from(x)] = piso;
            }
        }
    }
    /// Donde se para una ficha en esa casilla.
    pub(crate) fn pie(&self, x: u16, y: u16) -> Option<Posicion> {
        self.piso(x, y).map(|piso| Posicion { x, y, z: piso + 1 })
    }
    /// Las casillas de las rampas y las de alrededor, que quedan libres de
    /// rocas.
    pub(crate) fn junto_a_rampas(&self) -> Vec<Zona> {
        self.rampas
            .iter()
            .flat_map(|r| r.carriles.iter().flatten())
            .map(|&(x, y)| alrededor(x, y, 1))
            .collect()
    }
    fn en_rampa(&self, x: u16, y: u16) -> bool {
        self.rampas
            .iter()
            .flat_map(|r| r.carriles.iter().flatten())
            .any(|&c| c == (x, y))
    }

    /// Escribe las alturas y las rampas. Cada rampa es una conexión entre
    /// los espacios de sus dos puntas.
    pub(crate) fn dibujar(&self, p: &mut Plano, espacio: impl Fn(u16, u16) -> IdEspacio) {
        for y in 0..self.alto {
            for x in 0..self.ancho {
                let casilla = Zona::casilla(x, y);
                match self.piso(x, y) {
                    Some(piso) => p.rellenar_sobre(casilla, Celda::Suelo, piso),
                    None => p.rellenar_sobre(casilla, Celda::Vacio, 0),
                }
            }
        }
        for carril in self.rampas.iter().flat_map(|r| &r.carriles) {
            let [abajo, _, arriba] = *carril;
            let base = self.piso(abajo.0, abajo.1).unwrap_or(0);
            let recorrido = carril
                .iter()
                .zip(1..)
                .map(|(&(x, y), k)| Posicion { x, y, z: base + k })
                .collect();
            p.escalera(
                recorrido,
                (espacio(abajo.0, abajo.1), espacio(arriba.0, arriba.1)),
            );
        }
    }

    /// Rocas sueltas sobre la ladera, salteando las zonas de `respetar`, las
    /// rampas y los huecos. Devuelve dónde quedaron.
    pub(crate) fn rocas(
        &self,
        p: &mut Plano,
        ambiente: &BTreeSet<Ambiente>,
        respetar: &[Zona],
        azar: &mut dyn FuenteAzar,
    ) -> Result<BTreeSet<(u16, u16)>, ErrorEncuentro> {
        let porcentaje = if ambiente.contains(&Ambiente::Rocoso) {
            2 * ROCAS
        } else {
            ROCAS
        };
        let mut respetar = respetar.to_vec();
        respetar.extend(self.junto_a_rampas());
        let zona = Zona::nueva(1, 1, self.ancho - 2, self.alto - 2);
        let mut rocas = BTreeSet::new();
        for (x, y) in sembrar(zona, porcentaje, &respetar, azar)? {
            if let Some(piso) = self.piso(x, y) {
                p.rellenar_sobre(Zona::casilla(x, y), Celda::Muro, piso);
                rocas.insert((x, y));
            }
        }
        Ok(rocas)
    }
}

/// La zona de `radio` casillas alrededor de una, recortada en cero.
pub(super) fn alrededor(x: u16, y: u16, radio: u16) -> Zona {
    Zona::nueva(
        x.saturating_sub(radio),
        y.saturating_sub(radio),
        x + radio,
        y + radio,
    )
}

/// Decide las alturas y las rampas de una ladera de `ancho × alto`. Ninguna
/// rampa toca `evitar`, donde otra receta dibuja encima.
pub(crate) fn trazar(
    ancho: u16,
    alto: u16,
    ambiente: &BTreeSet<Ambiente>,
    evitar: Option<Zona>,
    azar: &mut dyn FuenteAzar,
) -> Result<Trazado, ErrorEncuentro> {
    let alturas = 2 + sortear(azar, 2)? as u16;
    let sentido = [Sentido::Sube, Sentido::Baja, Sentido::Costado][sortear(azar, 3)?];
    let carril = if ambiente.contains(&Ambiente::RiscoEstrecho) {
        1
    } else {
        2
    };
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

    let mut pisos = vec![None; usize::from(ancho) * usize::from(alto)];
    for t in 0..largo {
        for s in 0..ancho_s {
            let (x, y) = casilla(t, s);
            pisos[usize::from(y) * usize::from(ancho) + usize::from(x)] =
                Some(DESNIVEL * franja(&bordes, t, s));
        }
    }
    Ok(Trazado {
        ancho,
        alto,
        pisos,
        rampas,
        carril,
    })
}

pub(crate) fn construir(
    ambiente: &BTreeSet<Ambiente>,
    azar: &mut dyn FuenteAzar,
) -> Result<Plano, ErrorEncuentro> {
    let ancho = entre(azar, ANCHO)?;
    let alto = entre(azar, ALTO)?;
    let trazado = trazar(ancho, alto, ambiente, None, azar)?;
    let mut p = Plano::nuevo(ancho, alto, ALTURA)?;
    let (x1, y1) = (ancho - 1, alto - 1);
    let medio = ancho / 2;
    let cerca = p.espacio("ladera de la entrada", Zona::nueva(0, 0, medio - 1, y1));
    let lejos = p.espacio("ladera del fondo", Zona::nueva(medio, 0, x1, y1));
    let espacio = |x: u16, _: u16| if x < medio { cerca } else { lejos };
    trazado.dibujar(&mut p, espacio);

    // `Honor`, al fondo, lejos de las rampas.
    let candidatas: Vec<(u16, u16)> = (ancho - 6..=ancho - 3)
        .flat_map(|x| (alto / 2 - 3..=alto / 2 + 3).map(move |y| (x, y)))
        .filter(|&(x, y)| !trazado.junto_a_rampas().iter().any(|z| z.contiene(x, y)))
        .collect();
    if candidatas.is_empty() {
        return Err("ladera sin lugar para el blanco".into());
    }
    let (hx, hy) = candidatas[sortear(azar, candidatas.len())?];
    let honor = trazado.pie(hx, hy).ok_or("blanco sobre un hueco")?;
    let entrada = trazado.pie(0, alto / 2).ok_or("entrada sobre un hueco")?;
    let rocas = trazado.rocas(
        &mut p,
        ambiente,
        &[alrededor(entrada.x, entrada.y, 2), alrededor(hx, hy, 1)],
        azar,
    )?;

    // Cada tramo seguido de la línea entre las dos mitades es una conexión.
    let mut tramo: Vec<Posicion> = vec![];
    let mut tramos = vec![];
    for y in 0..alto {
        let pie = trazado
            .pie(medio, y)
            .filter(|_| !rocas.contains(&(medio, y)) && !trazado.en_rampa(medio, y));
        match pie {
            Some(q) if tramo.last().is_none_or(|u| u.z == q.z) => tramo.push(q),
            _ => {
                if !tramo.is_empty() {
                    tramos.push(std::mem::take(&mut tramo));
                }
                tramo.extend(pie);
            }
        }
    }
    tramos.extend((!tramo.is_empty()).then_some(tramo));
    for recorrido in tramos {
        p.conexion(cerca, lejos, recorrido);
    }

    salida(&mut p, cerca, entrada);
    p.entrada = entrada;
    p.punto(Punto::Honor, honor);
    p.referencias = vec![("entrada".into(), entrada), ("objetivo".into(), honor)];
    p.espacio_entrada = cerca;
    p.espacio_blanco = lejos;
    p.orientar(azar)?;
    Ok(p)
}
