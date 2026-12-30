//! El fondo de un terreno al aire libre (contrato 15, 4.5, «Plan 065» y
//! «Plan 069»): cada casilla es tierra con su altura, agua con su
//! profundidad o un hueco (el barranco); además, los
//! obstáculos que se levantan sobre el piso (rocas, troncos) y las rampas
//! entre alturas.
//!
//! Cada terreno arma su fondo con `trazar` y después lo dibuja. Sin
//! asentamiento, `sin_asentamiento` lo termina; el campamento lo modifica
//! antes de dibujarlo.
use super::super::super::*;
use super::super::plano::{Plano, Punto, Zona, sembrar};
use super::super::tipo::Ambiente;
use super::calles::salida;

/// Medidas de los terrenos sin asentamiento.
pub(crate) const ANCHO: (u16, u16) = (36, 44);
pub(crate) const ALTO: (u16, u16) = (22, 28);
/// Alcanza para tres alturas de la ladera y un muro encima.
pub(crate) const ALTURA: u16 = 8;
/// Rocas cada cien casillas; el doble si el lugar es rocoso.
const ROCAS: usize = 4;

/// Una rampa: sus carriles, cada uno de la casilla de abajo a la de arriba.
#[derive(Clone, Debug)]
pub(crate) struct Rampa {
    pub carriles: Vec<[(u16, u16); 3]>,
}

/// Lo que hay en una casilla del fondo.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Casilla {
    /// La altura de la losa.
    Tierra(u16),
    /// Con profundidad 1 se camina; con más, no. Si está hundida, la
    /// superficie queda un nivel por debajo de la tierra (ríos, arroyos y
    /// fosos); si no, al ras (el mar y el pantano).
    Agua {
        profundidad: u16,
        agua: Agua,
        hundida: bool,
    },
    /// Un zanjón: la tierra baja `hondo` niveles desde la losa `piso`, con
    /// piso en el fondo.
    Hueco { piso: u16, hondo: u16 },
}

/// Un terreno antes de dibujarse.
pub(crate) struct Fondo {
    pub ancho: u16,
    pub alto: u16,
    /// Por filas.
    casillas: Vec<Casilla>,
    /// Rocas, troncos o cercos: macizos sobre su piso.
    pub obstaculos: BTreeSet<(u16, u16)>,
    /// Si los obstáculos tienen una sola casilla de alto, como las rocas de
    /// la costa; si no, tapan a una persona.
    pub obstaculos_bajos: bool,
    pub rampas: Vec<Rampa>,
    /// Bajadas de un escalón al agua hundida: la casilla de la orilla y la
    /// del agua baja.
    pub bajadas: Vec<((u16, u16), (u16, u16))>,
    /// Ancho de las rampas y los pasos: uno con `riscoEstrecho`.
    pub carril: u16,
}

impl Fondo {
    /// Todo tierra a la altura 0, sin obstáculos.
    pub(crate) fn llano(ancho: u16, alto: u16, ambiente: &BTreeSet<Ambiente>) -> Self {
        Self {
            ancho,
            alto,
            casillas: vec![Casilla::Tierra(0); usize::from(ancho) * usize::from(alto)],
            obstaculos: BTreeSet::new(),
            obstaculos_bajos: false,
            rampas: vec![],
            bajadas: vec![],
            carril: if ambiente.contains(&Ambiente::RiscoEstrecho) {
                1
            } else {
                2
            },
        }
    }
    fn indice(&self, x: u16, y: u16) -> usize {
        usize::from(y) * usize::from(self.ancho) + usize::from(x)
    }
    pub(crate) fn casilla(&self, x: u16, y: u16) -> Casilla {
        self.casillas[self.indice(x, y)]
    }
    /// La altura de la tierra; `None` si es agua o hueco.
    pub(crate) fn piso(&self, x: u16, y: u16) -> Option<u16> {
        match self.casilla(x, y) {
            Casilla::Tierra(piso) => Some(piso),
            _ => None,
        }
    }
    /// Cambia lo que hay en la zona y le quita los obstáculos.
    pub(crate) fn poner(&mut self, zona: Zona, casilla: Casilla) {
        for y in zona.y0..=zona.y1.min(self.alto - 1) {
            for x in zona.x0..=zona.x1.min(self.ancho - 1) {
                let i = self.indice(x, y);
                self.casillas[i] = casilla;
            }
        }
        self.despejar(zona);
    }
    /// Cuánto sube la tierra al dibujarse para que el agua honda tenga su
    /// fondo más abajo: el fondo más hondo, bajo la tierra, menos uno.
    fn alza(&self) -> u16 {
        self.casillas
            .iter()
            .filter_map(|c| match c {
                Casilla::Agua {
                    profundidad,
                    hundida,
                    ..
                } => Some(profundidad + u16::from(*hundida) - 1),
                Casilla::Hueco { piso, hondo } => Some(hondo.saturating_sub(*piso)),
                _ => None,
            })
            .max()
            .unwrap_or(0)
    }
    /// La losa de la tierra en `piso`, ya dibujada.
    pub(crate) fn losa(&self, piso: u16) -> u16 {
        piso + self.alza()
    }
    pub(crate) fn despejar(&mut self, zona: Zona) {
        self.obstaculos.retain(|&(x, y)| !zona.contiene(x, y));
    }
    /// Si se puede pisar: tierra o agua baja, sin nada encima.
    pub(crate) fn pisable(&self, x: u16, y: u16) -> bool {
        self.pie(x, y).is_some() && !self.obstaculos.contains(&(x, y))
    }
    /// Donde se para una ficha en esa casilla, ya dibujada: sobre la tierra o
    /// con el agua baja a la cintura.
    pub(crate) fn pie(&self, x: u16, y: u16) -> Option<Posicion> {
        let z = match self.casilla(x, y) {
            Casilla::Tierra(piso) => self.losa(piso) + 1,
            Casilla::Agua {
                profundidad: 1,
                hundida,
                ..
            } => self.alza() + 1 - u16::from(hundida),
            _ => return None,
        };
        Some(Posicion { x, y, z })
    }
    /// Las casillas de las rampas y las de alrededor.
    pub(crate) fn junto_a_rampas(&self) -> Vec<Zona> {
        self.rampas
            .iter()
            .flat_map(|r| r.carriles.iter().flatten())
            .map(|&(x, y)| alrededor(x, y, 1))
            .collect()
    }
    pub(crate) fn en_rampa(&self, x: u16, y: u16) -> bool {
        self.rampas
            .iter()
            .flat_map(|r| r.carriles.iter().flatten())
            .any(|&c| c == (x, y))
    }

    /// Obstáculos en `porcentaje` de cada cien casillas de tierra, salteando
    /// `respetar`, el borde y las rampas.
    pub(crate) fn sembrar(
        &mut self,
        porcentaje: usize,
        respetar: &[Zona],
        azar: &mut dyn FuenteAzar,
    ) -> Result<(), ErrorEncuentro> {
        let mut respetar = respetar.to_vec();
        respetar.extend(self.junto_a_rampas());
        let zona = Zona::nueva(1, 1, self.ancho - 2, self.alto - 2);
        for (x, y) in sembrar(zona, porcentaje, &respetar, azar)? {
            if self.piso(x, y).is_some() {
                self.obstaculos.insert((x, y));
            }
        }
        Ok(())
    }

    /// Escribe pisos, obstáculos y rampas. Cada rampa es una conexión entre
    /// los espacios de sus dos puntas.
    pub(crate) fn dibujar(&self, p: &mut Plano, espacio: impl Fn(u16, u16) -> IdEspacio) {
        let alza = self.alza();
        for y in 0..self.alto {
            for x in 0..self.ancho {
                let zona = Zona::casilla(x, y);
                match self.casilla(x, y) {
                    Casilla::Tierra(piso) if self.obstaculos.contains(&(x, y)) => {
                        if self.obstaculos_bajos {
                            p.rellenar_sobre(zona, Celda::Suelo, piso + alza);
                            p.poner(
                                Posicion {
                                    x,
                                    y,
                                    z: piso + alza + 1,
                                },
                                Celda::Muro,
                            );
                        } else {
                            p.rellenar_sobre(zona, Celda::Muro, piso + alza)
                        }
                    }
                    Casilla::Tierra(piso) => p.rellenar_sobre(zona, Celda::Suelo, piso + alza),
                    // La superficie queda a la altura de los pies en la tierra.
                    Casilla::Agua {
                        profundidad,
                        agua,
                        hundida,
                    } => p.inundar(
                        zona,
                        alza + 1 - profundidad - u16::from(hundida),
                        profundidad,
                        agua,
                    ),
                    Casilla::Hueco { piso, hondo } => {
                        p.rellenar_sobre(zona, Celda::Suelo, piso + alza - hondo)
                    }
                }
            }
        }
        for carril in self.rampas.iter().flat_map(|r| &r.carriles) {
            let [abajo, _, arriba] = *carril;
            let base = self.losa(self.piso(abajo.0, abajo.1).unwrap_or(0));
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
        // Las bajadas no tocan celdas: la orilla y el agua baja ya se pisan.
        for &(orilla, agua) in &self.bajadas {
            if !self.pisable(orilla.0, orilla.1) {
                continue;
            }
            if let (Some(arriba), Some(abajo)) =
                (self.pie(orilla.0, orilla.1), self.pie(agua.0, agua.1))
            {
                p.conexion(
                    espacio(orilla.0, orilla.1),
                    espacio(agua.0, agua.1),
                    vec![arriba, abajo],
                );
            }
        }
    }
}

/// Las rocas sueltas de un terreno: el doble si es rocoso.
pub(crate) fn rocas(ambiente: &BTreeSet<Ambiente>) -> usize {
    if ambiente.contains(&Ambiente::Rocoso) {
        2 * ROCAS
    } else {
        ROCAS
    }
}

/// La zona de `radio` casillas alrededor de una, recortada en cero.
pub(crate) fn alrededor(x: u16, y: u16, radio: u16) -> Zona {
    Zona::nueva(
        x.saturating_sub(radio),
        y.saturating_sub(radio),
        x + radio,
        y + radio,
    )
}

/// Un terreno sin asentamiento, dibujado con la entrada en el medio del borde
/// oeste: `Honor` al fondo, sobre tierra y lejos de las rampas, y dos
/// espacios, la mitad de la entrada y la del fondo. Al final se orienta al
/// azar.
pub(crate) fn sin_asentamiento(
    mut fondo: Fondo,
    nombre: &str,
    azar: &mut dyn FuenteAzar,
) -> Result<Plano, ErrorEncuentro> {
    let (ancho, alto) = (fondo.ancho, fondo.alto);
    let junto_a_rampas = fondo.junto_a_rampas();
    let candidatas: Vec<(u16, u16)> = (ancho - 6..=ancho - 3)
        .flat_map(|x| (alto / 2 - 3..=alto / 2 + 3).map(move |y| (x, y)))
        .filter(|&(x, y)| {
            fondo.piso(x, y).is_some() && !junto_a_rampas.iter().any(|z| z.contiene(x, y))
        })
        .collect();
    if candidatas.is_empty() {
        return Err("terreno sin lugar para el blanco".into());
    }
    let (hx, hy) = candidatas[sortear(azar, candidatas.len())?];
    fondo.despejar(alrededor(hx, hy, 1));
    fondo.despejar(alrededor(0, alto / 2, 2));
    let honor = fondo.pie(hx, hy).ok_or("blanco sobre un hueco")?;
    let entrada = fondo.pie(0, alto / 2).ok_or("entrada sobre un hueco")?;

    let mut p = Plano::nuevo(ancho, alto, ALTURA)?;
    let (x1, y1) = (ancho - 1, alto - 1);
    let medio = ancho / 2;
    let cerca = p.espacio(
        &format!("{nombre} de la entrada"),
        Zona::nueva(0, 0, medio - 1, y1),
    );
    let lejos = p.espacio(
        &format!("{nombre} del fondo"),
        Zona::nueva(medio, 0, x1, y1),
    );
    fondo.dibujar(&mut p, |x, _| if x < medio { cerca } else { lejos });

    // Cada tramo seguido de la línea entre las dos mitades es una conexión.
    let mut tramo: Vec<Posicion> = vec![];
    let mut tramos = vec![];
    for y in 0..alto {
        let pie = fondo
            .pie(medio, y)
            .filter(|_| fondo.pisable(medio, y) && !fondo.en_rampa(medio, y));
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
