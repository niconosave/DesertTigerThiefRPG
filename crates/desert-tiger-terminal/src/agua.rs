//! El agua del combate (contrato 15, 4.12, «Plan 069»): el patrón del mapa
//! del mundo y, encima, un segundo patrón que le da movimiento: olas que
//! llegan a la orilla en el mar y corriente que baja en el río.
use desert_tiger_app::{Agua, ClaveTipoTile, Rumbo, TerrenoEncuentro, VistaEncuentro};
use serde::Deserialize;

use crate::recursos::RecursosVisuales;

/// Los segundos patrones, de `assets/terminal/agua.ron`.
#[derive(Clone, Debug, Deserialize)]
pub(crate) struct PatronesAgua {
    olas: Olas,
    corriente: Corriente,
}

/// Crestas paralelas a la orilla que avanzan hacia ella.
#[derive(Clone, Debug, Deserialize)]
struct Olas {
    /// Casillas entre una cresta y la siguiente.
    periodo: u16,
    /// Pasos de animación (250 ms) que tarda una cresta en avanzar una
    /// casilla.
    pasos_por_casilla: u16,
    /// Los dos caracteres de una cresta.
    cresta: String,
    /// La cresta que rompe junto a la orilla.
    rompiente: String,
}

/// Trazos alargados que bajan con el río.
#[derive(Clone, Debug, Deserialize)]
struct Corriente {
    /// Casillas entre un trazo y el siguiente del mismo carril.
    periodo: u16,
    /// Pasos de animación que tarda un trazo en avanzar una casilla.
    pasos_por_casilla: u16,
    /// Uno de cada tantos carriles lleva trazos.
    carriles: u16,
    /// Las casillas del trazo, de la cabeza a la cola.
    trazo: Vec<String>,
}

impl PatronesAgua {
    pub(crate) fn glifos(&self) -> impl Iterator<Item = char> + '_ {
        [&self.olas.cresta, &self.olas.rompiente]
            .into_iter()
            .chain(&self.corriente.trazo)
            .flat_map(|s| s.chars())
    }

    pub(crate) fn validar(&self) -> Result<(), String> {
        let pares = [&self.olas.cresta, &self.olas.rompiente]
            .into_iter()
            .chain(&self.corriente.trazo);
        for s in pares {
            if s.chars().count() != 2 {
                return Err(format!("«{s}» debe tener dos caracteres"));
            }
        }
        if self.olas.periodo == 0
            || self.olas.pasos_por_casilla == 0
            || self.corriente.periodo == 0
            || self.corriente.pasos_por_casilla == 0
            || self.corriente.carriles == 0
            || self.corriente.trazo.is_empty()
        {
            return Err("los periodos, pasos y carriles deben ser positivos".into());
        }
        Ok(())
    }
}

/// Cómo se ve la superficie de una casilla de agua.
pub(crate) struct Superficie {
    pub glifos: [String; 2],
    /// El color del patrón del mapa.
    pub color: Option<ratatui::style::Color>,
    /// Cuántas celdas de agua se ven sobre el fondo, hasta el corte.
    pub profundidad: u16,
    /// Cuántas hay en realidad: con 1 es arena mojada.
    pub real: u16,
    pub agua: Agua,
}

fn celda(v: &VistaEncuentro, x: u16, y: u16, z: u16) -> Option<TerrenoEncuentro> {
    (x < v.ancho && y < v.alto && z < v.altura)
        .then(|| v.celdas[usize::from((z * v.alto + y) * v.ancho + x)])
}

/// Cuántas celdas de agua seguidas hay encima de `(x, y, z)`, sin pasar del
/// corte: lo que está por encima del corte no se ve.
pub(crate) fn agua_encima(v: &VistaEncuentro, x: u16, y: u16, z: u16, corte: u16) -> u16 {
    (z + 1..=corte.min(v.altura.saturating_sub(1)))
        .take_while(|&z| matches!(celda(v, x, y, z), Some(TerrenoEncuentro::Agua(_))))
        .count() as u16
}

/// Si la columna es agua en su parte de arriba.
fn es_agua(v: &VistaEncuentro, x: u16, y: u16) -> bool {
    (0..v.altura)
        .rev()
        .map(|z| celda(v, x, y, z))
        .find(|c| !matches!(c, Some(TerrenoEncuentro::Aire | TerrenoEncuentro::Vacio)))
        .is_some_and(|c| matches!(c, Some(TerrenoEncuentro::Agua(_))))
}

/// Distancia de cada columna de agua a la tierra más cercana, en pasos
/// ortogonales; las demás columnas valen 0. Se calcula una vez por dibujo.
pub(crate) fn distancias_a_orilla(v: &VistaEncuentro) -> Vec<u16> {
    let (ancho, alto) = (usize::from(v.ancho), usize::from(v.alto));
    let mut d = vec![u16::MAX; ancho * alto];
    let mut cola = std::collections::VecDeque::new();
    for y in 0..v.alto {
        for x in 0..v.ancho {
            if !es_agua(v, x, y) {
                d[usize::from(y) * ancho + usize::from(x)] = 0;
                cola.push_back((x, y));
            }
        }
    }
    while let Some((x, y)) = cola.pop_front() {
        let actual = d[usize::from(y) * ancho + usize::from(x)];
        for (nx, ny) in [
            (x.wrapping_sub(1), y),
            (x + 1, y),
            (x, y.wrapping_sub(1)),
            (x, y + 1),
        ] {
            if nx < v.ancho && ny < v.alto {
                let i = usize::from(ny) * ancho + usize::from(nx);
                if d[i] == u16::MAX {
                    d[i] = actual + 1;
                    cola.push_back((nx, ny));
                }
            }
        }
    }
    d
}

/// Un número que parece al azar pero sale siempre igual de `n`: rompe las
/// líneas de olas y elige los carriles de la corriente.
fn mezcla(n: u32) -> u32 {
    let mut h = n.wrapping_mul(0x9E37_79B1);
    h ^= h >> 15;
    h = h.wrapping_mul(0x85EB_CA6B);
    h ^ (h >> 13)
}

/// El agua de la columna que empieza en `(x, y, z)`, sobre su fondo, o
/// `None` si esa celda no es la de abajo de su columna de agua.
pub(crate) fn superficie(
    v: &VistaEncuentro,
    r: &RecursosVisuales,
    orilla: &[u16],
    (x, y, z): (u16, u16, u16),
    corte: u16,
    paso: usize,
) -> Option<Superficie> {
    let Some(TerrenoEncuentro::Agua(agua)) = celda(v, x, y, z) else {
        return None;
    };
    if z.checked_sub(1)
        .is_some_and(|z| matches!(celda(v, x, y, z), Some(TerrenoEncuentro::Agua(_))))
    {
        return None;
    }
    let profundidad = 1 + agua_encima(v, x, y, z, corte);
    let real = 1 + agua_encima(v, x, y, z, v.altura);
    let clave = match agua {
        Agua::Rio(_) => "aguaRio",
        Agua::Mar | Agua::Estancada => "agua",
    };
    let clave = ClaveTipoTile::nueva(clave.to_owned()).expect("clave de agua válida");
    let (px, py) = (usize::from(x) * 2, usize::from(y));
    let primero = r.tile(&clave, px, py, paso);
    let color = primero.estilo.fg;
    let mut glifos = [
        primero.glifo.to_string(),
        r.tile(&clave, px + 1, py, paso).glifo.to_string(),
    ];
    if let Some(p) = r.agua.as_ref() {
        let distancia = orilla[usize::from(y) * usize::from(v.ancho) + usize::from(x)];
        let segundo = match agua {
            Agua::Mar => p.olas.en(distancia, x, y, paso),
            Agua::Rio(rumbo) => p.corriente.en(rumbo, x, y, paso),
            Agua::Estancada => None,
        };
        if let Some(s) = segundo {
            let mut c = s.chars();
            glifos = [
                c.next().unwrap_or(' ').to_string(),
                c.next().unwrap_or(' ').to_string(),
            ];
        }
    }
    Some(Superficie {
        glifos,
        color,
        profundidad,
        real,
        agua,
    })
}

impl Olas {
    /// La cresta está a `k · periodo` casillas de la orilla y se acerca con
    /// el tiempo. Una de cada cuatro casillas no la lleva: así la línea se
    /// rompe y no parece una regla.
    fn en(&self, distancia: u16, x: u16, y: u16, paso: usize) -> Option<&str> {
        let avance = (paso / usize::from(self.pasos_por_casilla)) % usize::from(self.periodo);
        let fase = (usize::from(distancia) + avance) % usize::from(self.periodo);
        let corte = mezcla(u32::from(x) << 16 | u32::from(y)).is_multiple_of(4);
        (fase == 0 && !corte && distancia > 0).then_some(if distancia == 1 {
            self.rompiente.as_str()
        } else {
            self.cresta.as_str()
        })
    }
}

impl Corriente {
    /// Cada carril que corre en el sentido del río lleva trazos que avanzan
    /// aguas abajo; cada carril tiene su propio desfase.
    fn en(&self, rumbo: Rumbo, x: u16, y: u16, paso: usize) -> Option<&str> {
        // Cuánto avanzó la casilla en el sentido de la corriente, y en qué
        // carril está.
        let (avance, carril) = match rumbo {
            Rumbo::Este => (i32::from(x), y),
            Rumbo::Oeste => (-i32::from(x), y),
            Rumbo::Sur => (i32::from(y), x),
            Rumbo::Norte => (-i32::from(y), x),
        };
        let h = mezcla(u32::from(carril));
        if !h.is_multiple_of(u32::from(self.carriles)) {
            return None;
        }
        let periodo = i32::from(self.periodo);
        let tiempo = (paso / usize::from(self.pasos_por_casilla)) as i64 % i64::from(periodo);
        let desfase = (h >> 8) as i32 % periodo;
        // La cabeza está donde (avance - tiempo + desfase) es múltiplo del
        // periodo; la cola, aguas arriba.
        let posicion = (i64::from(avance + desfase) - tiempo).rem_euclid(i64::from(periodo));
        let detras = (i64::from(periodo) - posicion) % i64::from(periodo);
        self.trazo.get(detras as usize).map(String::as_str)
    }
}
