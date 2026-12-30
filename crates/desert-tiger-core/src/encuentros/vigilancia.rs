//! Vigilancia: guardias que miran y oyen mientras el grupo se infiltra.
//!
//! Cada guardia sigue una rutina: un puesto fijo mirando hacia un lado o una
//! ronda que va y vuelve. Ve solo en un cono, y los muros y las puertas
//! cerradas le tapan la vista. Un ruido no da la alarma: el guardia se
//! vuelve, va a mirar y, si no ve a nadie, vuelve a su rutina. Descubre al
//! grupo quien ve a un intruso, recibe un golpe u oye una pisada pegada a él
//! (es difícil); el que descubre grita, y la alarma se propaga de grito en
//! grito.
//!
//! Mientras dura la infiltración el grupo elige rutas que evitan lo que los
//! guardias que conoce van a ver: prevé sus rutinas unos pulsos y prefiere
//! esperar o dar un rodeo antes que cruzar una mirada.
use super::generacion::analisis::Cama;
use super::generacion::{Franja, horario};
use super::*;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

/// Hasta dónde despierta un ruido a quien duerme, en pasos (4.17).
const RUIDO_DESPIERTA: u32 = 3;
/// Hasta dónde ve un guardia, en casillas.
pub const ALCANCE_VISTA: u16 = 7;
/// Alcance de los ruidos, en pasos de recorrido (una puerta cerrada en el
/// medio cuenta como varios).
const RUIDO_PUERTA: u32 = 5;
const RUIDO_LIBERAR: u32 = 5;
/// Una puerta cerrada amortigua el ruido como estos pasos.
const AMORTIGUA_PUERTA: u32 = 3;
/// Pulsos que el grupo prevé las rutinas de los guardias que conoce.
const HORIZONTE_SIGILO: u8 = 16;
/// Pulsos que, a lo sumo, se sigue el desvío de un guardia al prever qué
/// vigila siempre.
const MAXIMO_DESVIO: usize = 64;
/// Costo, en pasos, de quedar a la vista de un guardia.
pub(super) const COSTO_VISTO: u32 = 40;
/// Costo extra de abrir una puerta al infiltrarse: hace ruido.
const COSTO_PUERTA_SIGILO: u32 = 12;
/// Hasta dónde llega el grito de un guardia, en pasos de recorrido (una
/// puerta cerrada lo amortigua como al ruido).
pub(super) const ALCANCE_GRITO: u32 = 8;
/// Una pisada pegada a un guardia desprevenido se oye con un d20 desde este
/// valor: 18 o más, el 15 %.
const OIDO_PISADA: usize = 18;
/// Pausa de una ronda en cada extremo.
const PAUSA_RONDA: usize = 2;
/// Un guardia sin disciplina, tranquilo en su rutina, empieza a distraerse
/// con esta probabilidad en cada pulso: 1 en 15.
const DISTRACCION: (usize, usize) = (1, 15);
/// Pulsos que dura una distracción: mirando a otro lado o quieto donde se
/// apartó. El grupo cuenta con el mínimo.
const MIRAR_OTRO_LADO: (u16, u16) = (5, 8);
/// Pasos de recorrido a los que se aparta de su puesto.
const APARTARSE: (u32, u32) = (4, 8);
/// Las ocho direcciones, en orden de giro.
const DIRECCIONES: [(i8, i8); 8] = [
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
    (0, -1),
    (1, -1),
];

/// Dónde está un guardia en un momento de su rutina y hacia dónde mira.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PasoVigia {
    pub en: Posicion,
    pub mirada: (i8, i8),
}

/// De qué depende lo que vigila un guardia en su rutina.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ClaveRutina {
    revision: u64,
    desconfia: bool,
    rutina: Vec<PasoVigia>,
}

/// Rutina y estado de un guardia.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Vigia {
    /// Ciclo de la rutina: una sola casilla si es un puesto fijo.
    rutina: Vec<PasoVigia>,
    /// Paso de la rutina donde está (o adonde vuelve tras un desvío).
    indice: usize,
    /// Desvío fuera de la rutina, para ir a ver un ruido o por una
    /// distracción, y volver; vacío si sigue su rutina.
    desvio: VecDeque<PasoVigia>,
    /// La distracción que guía el desvío, si no es un ruido.
    distraccion: Option<Distraccion>,
    pub mirada: (i8, i8),
    /// El compañero de pareja al que acompaña, en la guardia de la ciudad
    /// (contrato 15, 4.16): va a su lado y mira hacia donde mira él.
    acompana: Option<IdFicha>,
}

/// Cómo se distrae un guardia sin disciplina.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ClaseDistraccion {
    /// Mira hacia otro lado sin moverse.
    Mira,
    /// Se aparta de su puesto, se queda un rato y vuelve.
    SeAparta,
}

/// Una distracción en curso: el desvío tiene primero los pasos de `ida`,
/// después los `quieto` pulsos de la distracción y por último la vuelta.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Distraccion {
    clase: ClaseDistraccion,
    ida: u16,
    quieto: u16,
    /// Pulsos quieto más allá del mínimo: el grupo no cuenta con ellos.
    sobra: u16,
}

impl Vigia {
    /// Próximo paso: el del desvío, si lo hay, o el siguiente de la rutina.
    fn objetivo(&self) -> PasoVigia {
        self.desvio
            .front()
            .copied()
            .unwrap_or(self.rutina[(self.indice + 1) % self.rutina.len()])
    }
    fn avanzar(&mut self) {
        let paso = self.objetivo();
        if self.desvio.pop_front().is_some() {
            if let Some(d) = &mut self.distraccion {
                if d.ida > 0 {
                    d.ida -= 1;
                } else {
                    d.quieto = d.quieto.saturating_sub(1);
                }
            }
        } else {
            self.distraccion = None;
            self.indice = (self.indice + 1) % self.rutina.len();
        }
        self.mirada = paso.mirada;
    }
    /// Lo que el grupo puede esperar de él: de una distracción, solo el
    /// mínimo.
    fn previsible(&self) -> Self {
        let mut v = self.clone();
        if let Some(d) = &mut v.distraccion {
            let quitar = d.sobra.min(d.quieto);
            let desde = usize::from(d.ida);
            v.desvio.drain(desde..desde + usize::from(quitar));
            d.quieto -= quitar;
            d.sobra -= quitar;
        }
        v
    }
    /// En su rutina, sin desvío ni distracción.
    fn en_rutina(&self) -> bool {
        self.desvio.is_empty() && self.distraccion.is_none()
    }
    /// Si está distraído (mirando a otro lado o apartado de su puesto).
    pub fn distraido(&self) -> bool {
        self.distraccion.is_some()
    }
    pub(in crate::encuentros) fn rutina(&self) -> &[PasoVigia] {
        &self.rutina
    }
    pub fn de_ronda(&self) -> bool {
        self.rutina.len() > 1
    }
    /// Pulsos que tarda en volver al mismo paso de su rutina.
    pub fn vuelta(&self) -> u16 {
        u16::try_from(self.rutina.len()).unwrap_or(u16::MAX)
    }
    /// Oyó algo y fue a ver: todavía no volvió a su rutina.
    pub fn inquieto(&self) -> bool {
        !self.desvio.is_empty() && self.distraccion.is_none()
    }
}

/// Cómo se aposta un guardia al empezar el encuentro.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Puesto {
    /// La primera casilla es donde empieza; con más de una, hace la ronda
    /// entre ellas, ida y vuelta.
    pub puntos: Vec<Posicion>,
    /// Hacia dónde mira en un puesto fijo.
    pub mirada: (i8, i8),
}

/// Dónde está la gente de cada lugar, en el orden del reparto: el primer
/// punto es donde empieza y el segundo, adónde va y viene (contrato 15,
/// 4.16).
#[derive(Clone, Debug, Default)]
pub(crate) struct LugaresDeGente {
    pub calle: Vec<Puesto>,
    pub mercado: Vec<Puesto>,
    pub agua: Vec<Puesto>,
}

/// Un defensor, su puesto y hacia dónde mira si no tiene.
type Asignado<'a> = (IdFicha, Option<&'a Puesto>, Option<(i8, i8)>);

/// Para qué está un guardia: los roles de la guardia del jefe, en el orden
/// en que se reparten (contrato 15, 4.14).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub(super) enum ClaseRol {
    Entradas,
    Guardaespaldas,
    Tesoro,
    Calabozo,
}

/// Un rol activo y sus puestos: el k-ésimo miembro va al k-ésimo puesto.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Rol {
    pub clase: ClaseRol,
    pub puestos: Vec<Puesto>,
}

/// El rol (índice en `clases`) de cada defensor, en orden: primero los
/// `escoltas`, que van a `Guardaespaldas`; después los `otros`, de a uno al
/// rol con menos miembros, y si empatan al primero (contrato 15, 4.14).
pub(super) fn repartir(escoltas: usize, otros: usize, clases: &[ClaseRol]) -> Vec<Option<usize>> {
    let guardaespaldas = clases.iter().position(|c| *c == ClaseRol::Guardaespaldas);
    let mut miembros = vec![0usize; clases.len()];
    let mut reparto = vec![];
    for k in 0..escoltas + otros {
        let rol = if k < escoltas {
            guardaespaldas
        } else {
            (0..clases.len()).min_by_key(|&r| (miembros[r], r))
        };
        if let Some(r) = rol {
            miembros[r] += 1;
        }
        reparto.push(rol);
    }
    reparto
}

fn direccion(a: Posicion, b: Posicion) -> (i8, i8) {
    (
        (i32::from(b.x) - i32::from(a.x)).signum() as i8,
        (i32::from(b.y) - i32::from(a.y)).signum() as i8,
    )
}

/// Si el vector `(vx, vy)` cae en el cono de 90° alrededor de `mirada`.
fn en_cono(mirada: (i8, i8), vx: i32, vy: i32) -> bool {
    let (dx, dy) = (i32::from(mirada.0), i32::from(mirada.1));
    match (dx, dy) {
        (0, 0) => false,
        (0, _) => vy * dy > 0 && vx.abs() <= vy * dy,
        (_, 0) => vx * dx > 0 && vy.abs() <= vx * dx,
        _ => vx * dx >= 0 && vy * dy >= 0,
    }
}

/// Casillas entre `a` y `b` en línea recta, sin contarlas.
pub(super) fn linea(a: Posicion, b: Posicion) -> Vec<Posicion> {
    let (x0, y0) = (i32::from(a.x), i32::from(a.y));
    let (x1, y1) = (i32::from(b.x), i32::from(b.y));
    let (dx, dy) = ((x1 - x0).abs(), -(y1 - y0).abs());
    let (sx, sy) = ((x1 - x0).signum(), (y1 - y0).signum());
    let (mut x, mut y, mut err) = (x0, y0, dx + dy);
    let mut v = vec![];
    while (x, y) != (x1, y1) {
        if (x, y) != (x0, y0) {
            v.push(Posicion {
                x: x as u16,
                y: y as u16,
                z: a.z,
            });
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
    }
    v
}

/// La regla de la línea libre, con lo que tapa dado: `opaca` a cualquier
/// altura, y `suelo` los pisos, que tapan entre alturas (contrato 20,
/// §11.4). La usan la vista, el tiro y la lectura de los tiros de la IA
/// (contrato 23, §10.8).
pub(in crate::encuentros) fn linea_libre_con(
    a: Posicion,
    b: Posicion,
    opaca: impl Fn(Posicion) -> bool,
    suelo: impl Fn(Posicion) -> bool,
) -> bool {
    if a.z == b.z {
        return linea(a, b).iter().all(|q| !opaca(*q));
    }
    // La línea entre dos alturas: en cada columna que cruza, las alturas
    // por donde pasa. Además de lo que tapa a la misma altura, tapan los
    // pisos: nadie ve a través de uno.
    let mut columnas = vec![(a.x, a.y)];
    columnas.extend(linea(a, b).iter().map(|q| (q.x, q.y)));
    columnas.push((b.x, b.y));
    let n = (columnas.len() - 1) as f32;
    let (za, zb) = (f32::from(a.z), f32::from(b.z));
    let altura = |t: f32| za + (zb - za) * t.clamp(0.0, 1.0);
    let (bajo, alto) = (a.z.min(b.z), a.z.max(b.z));
    columnas.iter().enumerate().all(|(k, &(x, y))| {
        let (t0, t1) = ((k as f32 - 0.5) / n, (k as f32 + 0.5) / n);
        let (h0, h1) = (altura(t0), altura(t1));
        let desde = (h0.min(h1).round() as u16).clamp(bajo, alto);
        let hasta = (h0.max(h1).round() as u16).clamp(bajo, alto);
        (desde..=hasta).all(|z| {
            let q = Posicion { x, y, z };
            q == a || q == b || !(opaca(q) || suelo(q))
        })
    })
}

/// La regla de la cobertura, con lo que cubre cada casilla dado: la última
/// casilla de la línea antes del blanco, a su altura. La usan el tiro y la
/// lectura de los tiros de la IA (contrato 23, §10.8).
pub(in crate::encuentros) fn cobertura_con(
    desde: Posicion,
    hasta: Posicion,
    cubre: impl Fn(Posicion) -> super::equipo::Cobertura,
) -> super::equipo::Cobertura {
    let Some(&q) = linea(desde, hasta).last() else {
        return super::equipo::Cobertura::Ninguna;
    };
    cubre(Posicion { z: hasta.z, ..q })
}

/// Lo que tapa y cubre cada casilla, copiado del encuentro, para mirar
/// líneas de tiro con las mismas reglas sin el encuentro (contrato 23,
/// §10.8). Se guarda en la pizarra mientras no cambie la geometría.
pub(crate) struct LineasDeTiro {
    dims: super::mundo::Dimensiones,
    /// Por casilla del mundo: 1 si tapa a cualquier altura, 2 si es un piso.
    tapa: Vec<u8>,
    cubre: Vec<super::equipo::Cobertura>,
}

impl LineasDeTiro {
    fn tapa(&self, p: Posicion, bit: u8) -> bool {
        self.dims
            .casilla(p)
            .is_none_or(|c| self.tapa[c.indice()] & bit != 0)
    }

    /// Si la línea de `a` a `b` está libre, con la regla de la vista.
    pub(crate) fn libre(&self, a: Posicion, b: Posicion) -> bool {
        linea_libre_con(a, b, |q| self.tapa(q, 1), |q| self.tapa(q, 2))
    }

    /// Lo que cubre en `b` de un tiro desde `a`, con la regla del tiro.
    pub(crate) fn cobertura(&self, a: Posicion, b: Posicion) -> super::equipo::Cobertura {
        cobertura_con(a, b, |q| {
            self.dims
                .casilla(q)
                .map_or(super::equipo::Cobertura::Ninguna, |c| {
                    self.cubre[c.indice()]
                })
        })
    }
}

impl Encuentro {
    /// Las líneas de tiro del lugar, de la pizarra o calculadas.
    pub(crate) fn lineas_de_tiro(&self) -> std::sync::Arc<LineasDeTiro> {
        let revision = self.contexto.revision_geometria;
        if let Some((r, l)) = &self.derivados.pizarra.borrow().lineas_de_tiro
            && *r == revision
        {
            return std::sync::Arc::clone(l);
        }
        let _perfil = crate::perfil::medir("lineas_de_tiro");
        let dims = self.indice_mundo().dims;
        let mut tapa = vec![0u8; dims.total()];
        let mut cubre = vec![super::equipo::Cobertura::Ninguna; dims.total()];
        for z in 0..dims.altura {
            for y in 0..dims.alto {
                for x in 0..dims.ancho {
                    let p = Posicion { x, y, z };
                    let Some(c) = dims.casilla(p) else {
                        continue;
                    };
                    tapa[c.indice()] = u8::from(self.opaca(p)) | (u8::from(self.es_piso(p)) << 1);
                    cubre[c.indice()] = self.cubre_en(p);
                }
            }
        }
        let lineas = std::sync::Arc::new(LineasDeTiro { dims, tapa, cubre });
        self.derivados.pizarra.borrow_mut().lineas_de_tiro =
            Some((revision, std::sync::Arc::clone(&lineas)));
        lineas
    }
}

/// Media vuelta a la izquierda y a la derecha.
fn girar(m: (i8, i8)) -> [(i8, i8); 2] {
    [(-m.1, m.0), (m.1, -m.0)]
}

/// Si dos direcciones son la misma o vecinas (a 45°).
fn se_tocan(a: (i8, i8), b: (i8, i8)) -> bool {
    let i = DIRECCIONES.iter().position(|d| *d == a);
    let j = DIRECCIONES.iter().position(|d| *d == b);
    match (i, j) {
        (Some(i), Some(j)) => {
            let k = i.abs_diff(j);
            k.min(8 - k) <= 1
        }
        _ => false,
    }
}

impl Encuentro {
    /// Hecho: hay guardias apostados y nadie dio la alarma. Los defensores
    /// no saben del grupo y siguen su rutina.
    pub fn guardia_tranquila(&self) -> bool {
        !self.vigias.is_empty() && !self.alarma
    }
    /// Si el defensor sabe del grupo. Sin guardias apostados lo saben todos.
    pub fn enterado(&self, id: IdFicha) -> bool {
        !self.vigias.contains_key(&id) || self.enterados.contains(&id)
    }
    /// Si el plan del grupo es entrar sin ser visto: infiltrarse o emboscar.
    pub fn infiltrandose(&self) -> bool {
        self.plan_activo(true)
            .is_some_and(|p| matches!(p.tipo, TipoPlan::Infiltrarse | TipoPlan::Emboscar))
    }
    /// Si el grupo se mueve en silencio: nadie dio la alarma y su plan busca
    /// no ser visto. Al lanzarse al ataque deja de esconderse aunque los
    /// guardias todavía no lo sepan.
    pub fn grupo_en_silencio(&self) -> bool {
        self.guardia_tranquila()
            && self
                .plan_activo(true)
                .is_some_and(|p| p.tipo.sigiloso() && !p.tiene(Consigna::ALaCarrera))
    }
    /// Si la ficha ya está peleando: el grupo, cuando dejó de esconderse; un
    /// defensor, cuando se enteró. Quien no pelea no golpea al paso: un
    /// guardia desprevenido no ve venir a nadie y el grupo en silencio no se
    /// delata atacando a quien tiene al lado.
    pub(super) fn peleando(&self, f: &Ficha) -> bool {
        if f.aliado {
            !self.grupo_en_silencio()
        } else {
            self.enterado(f.id)
        }
    }
    pub fn vigia(&self, ficha: IdFicha) -> Option<&Vigia> {
        self.vigias.get(&ficha)
    }

    /// Aposta a los defensores (contrato 15, 4.14): el líder, a su puesto;
    /// su guardia personal (`escoltas`), a `Guardaespaldas`; y los demás, de
    /// a uno, al rol con menos miembros (si empatan, al primero). Dentro de
    /// cada rol, el k-ésimo miembro toma el k-ésimo puesto. Quien se queda
    /// sin puesto vigila desde la casilla libre más cercana a donde está,
    /// junto al jefe: un guardaespaldas mira como él; los demás, hacia la
    /// entrada. Los presentes, en orden, van a sus `tareas`.
    pub(super) fn apostar(
        &mut self,
        analisis: &generacion::analisis::Analisis,
        escoltas: &BTreeSet<IdFicha>,
    ) {
        let jefe = &analisis.puesto_jefe;
        let roles = &analisis.roles[..];
        let tareas = &analisis.presentes[..];
        let gente = &analisis.gente;
        let rondas_de_ciudad = &analisis.rondas_de_ciudad[..];
        let tropa = &analisis.tropa[..];
        let lider = self.lider(false);
        let mut defensores: Vec<&Ficha> = self
            .fichas
            .iter()
            .filter(|f| !f.aliado && f.pelea() && Some(f.id) != lider && !f.de_la_ciudad())
            .collect();
        // La guardia personal primero; después los demás, actores antes que
        // genéricos.
        defensores.sort_by_key(|f| (!escoltas.contains(&f.id), f.identidad));
        let clases: Vec<ClaseRol> = roles.iter().map(|r| r.clase).collect();
        let n_escoltas = defensores
            .iter()
            .filter(|f| escoltas.contains(&f.id))
            .count();
        let reparto = repartir(n_escoltas, defensores.len() - n_escoltas, &clases);
        let mut miembros = vec![0usize; roles.len()];
        // (ficha, puesto, mirada si no tiene puesto)
        let mut asignados: Vec<Asignado> = vec![];
        if let Some(l) = lider.filter(|l| self.ficha(*l).is_some_and(Ficha::puede_actuar)) {
            asignados.push((l, Some(jefe), None));
        }
        // Los presentes, en orden, a sus tareas; la gente de la calle, a
        // sus lugares (contrato 15, 4.16).
        let mut presentes: Vec<&Ficha> = self
            .fichas
            .iter()
            .filter(|f| {
                f.presente
                    && f.puede_actuar()
                    && f.lugar_de_gente().is_none()
                    && !f.de_la_ciudad()
                    && !f.soldado()
            })
            .collect();
        presentes.sort_by_key(|f| f.identidad);
        asignados.extend(
            presentes
                .iter()
                .enumerate()
                .map(|(k, f)| (f.id, tareas.get(k), None)),
        );
        // Los soldados fuera de guardia, a las tareas de la tropa (4.16.3).
        let mut soldados: Vec<&Ficha> = self
            .fichas
            .iter()
            .filter(|f| f.soldado() && f.puede_actuar())
            .collect();
        soldados.sort_by_key(|f| f.identidad);
        asignados.extend(
            soldados
                .iter()
                .enumerate()
                .map(|(k, f)| (f.id, tropa.get(k), None)),
        );
        // La gente: la k-ésima de un lugar toma el k-ésimo puesto; si no
        // alcanzan, los que sobran toman de la calle. Quien está quieto se
        // queda en el primer punto, mirando hacia el segundo.
        let mut propios: Vec<(IdFicha, Puesto)> = vec![];
        let mut usados = [0usize; 3];
        let mut de_gente: Vec<(&Ficha, usize, bool)> = self
            .fichas
            .iter()
            .filter(|f| f.puede_actuar())
            .filter_map(|f| f.lugar_de_gente().map(|(lugar, quieto)| (f, lugar, quieto)))
            .collect();
        de_gente.sort_by_key(|(f, ..)| f.identidad);
        let listas = [&gente.calle, &gente.mercado, &gente.agua];
        let mut sin_lugar = vec![];
        for (f, lugar, quieto) in de_gente {
            let puesto = [lugar, 0].into_iter().find_map(|l| {
                let p = listas[l].get(usados[l])?;
                usados[l] += 1;
                Some(p)
            });
            match puesto {
                Some(p) if quieto => propios.push((
                    f.id,
                    Puesto {
                        puntos: vec![p.puntos[0]],
                        mirada: p.mirada,
                    },
                )),
                Some(p) => propios.push((f.id, p.clone())),
                None => sin_lugar.push(f.id),
            }
        }
        // La guardia de la ciudad: la pareja k, a la ronda k. El segundo
        // acompaña al primero.
        let mut ciudad: Vec<&Ficha> = self
            .fichas
            .iter()
            .filter(|f| f.de_la_ciudad() && f.puede_actuar())
            .collect();
        ciudad.sort_by_key(|f| f.identidad);
        let mut acompanan: Vec<(IdFicha, IdFicha)> = vec![];
        for (k, pareja) in ciudad.chunks(2).enumerate() {
            let primero = pareja[0].id;
            match rondas_de_ciudad.get(k) {
                Some(r) => propios.push((primero, r.clone())),
                None => sin_lugar.push(primero),
            }
            if let Some(segundo) = pareja.get(1) {
                acompanan.push((segundo.id, primero));
            }
        }
        for (id, puesto) in &propios {
            asignados.push((*id, Some(puesto), None));
        }
        for id in sin_lugar.iter().chain(acompanan.iter().map(|(s, _)| s)) {
            asignados.push((*id, None, None));
        }
        let mut rol_de: BTreeMap<IdFicha, usize> = BTreeMap::new();
        for (f, rol) in defensores.iter().zip(reparto) {
            if let Some(r) = rol {
                rol_de.insert(f.id, r);
            }
            let Some(rol) = rol else {
                asignados.push((f.id, None, None));
                continue;
            };
            let puesto = roles[rol].puestos.get(miembros[rol]);
            miembros[rol] += 1;
            let mirada = (roles[rol].clase == ClaseRol::Guardaespaldas).then_some(jefe.mirada);
            asignados.push((f.id, puesto, mirada));
        }
        // Primero van a sus puestos; después, quien no tiene puesto se corre
        // si alguien ya ocupa su casilla.
        let mut ocupadas: BTreeSet<Posicion> = self
            .fichas
            .iter()
            .filter(|f| f.aliado && !f.salio)
            .map(|f| f.posicion)
            .collect();
        for (id, puesto, _) in &asignados {
            if let (Some(p), Some(i)) = (puesto, self.fichas.iter().position(|f| f.id == *id)) {
                self.fichas[i].posicion = p.puntos[0];
                ocupadas.insert(p.puntos[0]);
            }
        }
        for (segundo, primero) in &acompanan {
            let (Some(s), Some(p)) = (self.indice_de(*segundo), self.ficha(*primero)) else {
                continue;
            };
            self.fichas[s].posicion = p.posicion;
        }
        for (id, puesto, _) in &asignados {
            if puesto.is_some() {
                continue;
            }
            let Some(i) = self.fichas.iter().position(|f| f.id == *id) else {
                continue;
            };
            let libre = self.casilla_libre_cercana(self.fichas[i].posicion, &ocupadas);
            self.fichas[i].posicion = libre;
            ocupadas.insert(libre);
        }
        // Las rondas rodean a los que vigilan quietos: no pasan por sus
        // casillas.
        let quietos: BTreeSet<Posicion> = asignados
            .iter()
            .filter(|(_, puesto, _)| puesto.is_none_or(|p| p.puntos.len() == 1))
            .filter_map(|(id, ..)| self.ficha(*id).map(|f| f.posicion))
            .collect();
        for (id, puesto, sin_puesto) in asignados {
            let Some(i) = self.fichas.iter().position(|f| f.id == id) else {
                continue;
            };
            let desde = self.fichas[i].posicion;
            let rutina = match puesto {
                Some(p) if p.puntos.len() > 1 => self.rutina_de_ronda(&p.puntos, &quietos),
                _ => vec![PasoVigia {
                    en: desde,
                    mirada: puesto
                        .map(|p| p.mirada)
                        .or(sin_puesto)
                        .unwrap_or_else(|| direccion(desde, self.entrada)),
                }],
            };
            let mirada = rutina[0].mirada;
            self.vigias.insert(
                id,
                Vigia {
                    rutina,
                    indice: 0,
                    desvio: VecDeque::new(),
                    distraccion: None,
                    mirada,
                    acompana: acompanan.iter().find(|(s, _)| *s == id).map(|(_, p)| *p),
                },
            );
        }
        self.acostar(&analisis.camas, &rol_de);
        // Con guardias apostados, el grupo entra en silencio y los guardias
        // vigilan. A matar a alguien se entra emboscando; a llevarse algo,
        // infiltrándose.
        if self.vigias.is_empty() {
            return;
        }
        // El grupo ya no se esconde solo: ir escondido lo propone alguien en
        // la preparación (contrato 21, §8.1).
        for plan in &mut self.direccion.planes {
            plan.tipo = match plan.tipo {
                TipoPlan::Defender => TipoPlan::Vigilar,
                otro => otro,
            };
        }
    }

    /// Según la hora, parte de los genéricos duerme (contrato 15, 4.17):
    /// cada uno en la cama libre más cercana de los usos que le tocan y, si
    /// no hay, de cualquier cama del asentamiento (la gente, solo en las
    /// casas). Sin cama, no está. De los guardias queda despierto al menos
    /// uno por rol.
    fn acostar(&mut self, camas: &[Cama], rol_de: &BTreeMap<IdFicha, usize>) {
        let franja = Franja::de_hora(self.hora);
        let lider = self.lider(false);
        let mut grupos: BTreeMap<u8, (horario::Quienes, Vec<IdFicha>)> = BTreeMap::new();
        let mut candidatos: Vec<&Ficha> = self
            .fichas
            .iter()
            .filter(|f| !f.aliado && f.puede_actuar() && Some(f.id) != lider)
            .filter(|f| self.vigias.contains_key(&f.id))
            .collect();
        candidatos.sort_by_key(|f| f.identidad);
        for f in candidatos {
            let Some(q) = horario::Quienes::de(f.identidad) else {
                continue;
            };
            let clave = match q {
                horario::Quienes::Gente(s) => s as u8,
                horario::Quienes::Sirvientes => 10,
                horario::Quienes::Soldados => 11,
                horario::Quienes::Guardias => 12,
            };
            grupos.entry(clave).or_insert((q, vec![])).1.push(f.id);
        }
        let mut por_rol: BTreeMap<usize, usize> = BTreeMap::new();
        for r in rol_de.values() {
            *por_rol.entry(*r).or_insert(0) += 1;
        }
        let mut dormidos: Vec<(IdFicha, horario::Quienes)> = vec![];
        for (q, ids) in grupos.into_values() {
            let mut quedan = horario::cuantos_duermen(q, franja, ids.len());
            // Duermen los últimos; un guardia, solo si su rol queda cubierto.
            for id in ids.into_iter().rev() {
                if quedan == 0 {
                    break;
                }
                if q == horario::Quienes::Guardias
                    && let Some(r) = rol_de.get(&id)
                {
                    let n = por_rol.entry(*r).or_insert(0);
                    if *n <= 1 {
                        continue;
                    }
                    *n -= 1;
                }
                dormidos.push((id, q));
                quedan -= 1;
            }
        }
        let mut tomadas: BTreeSet<Posicion> = self
            .fichas
            .iter()
            .filter(|f| !f.salio)
            .map(|f| f.posicion)
            .collect();
        for (id, q) in dormidos {
            let Some(i) = self.indice_de(id) else {
                continue;
            };
            let desde = self.fichas[i].posicion;
            let libre = |c: &&Cama| !tomadas.contains(&c.en);
            let usos = horario::donde_duerme(q);
            let cama = usos
                .iter()
                .find_map(|uso| {
                    camas
                        .iter()
                        .filter(libre)
                        .filter(|c| c.uso == Some(*uso))
                        .min_by_key(|c| (distancia(c.en, desde), c.en))
                })
                .or_else(|| {
                    (!matches!(q, horario::Quienes::Gente(_)))
                        .then(|| {
                            camas
                                .iter()
                                .filter(libre)
                                .filter(|c| c.del_asentamiento)
                                .min_by_key(|c| (distancia(c.en, desde), c.en))
                        })
                        .flatten()
                })
                .map(|c| c.en);
            match cama {
                Some(en) => {
                    tomadas.remove(&desde);
                    tomadas.insert(en);
                    self.fichas[i].posicion = en;
                    self.fichas[i].dormido = true;
                    let v = self.vigias.get_mut(&id).expect("vigía");
                    v.rutina = vec![PasoVigia {
                        en,
                        mirada: v.mirada,
                    }];
                    v.indice = 0;
                    v.acompana = None;
                }
                None => {
                    tomadas.remove(&desde);
                    self.fichas[i].salio = true;
                    self.vigias.remove(&id);
                }
            }
        }
    }

    /// Lo despierta: un grito, un ruido cerca o que lo toquen (4.17).
    pub(super) fn despertar(&mut self, id: IdFicha) {
        if let Some(i) = self.indice_de(id) {
            self.fichas[i].dormido = false;
        }
    }

    /// Ciclo de una ronda: de punto a punto y de vuelta, con una pausa en
    /// cada extremo mirando hacia donde venía. Rodea las casillas `quietos`
    /// si puede.
    fn rutina_de_ronda(&self, puntos: &[Posicion], quietos: &BTreeSet<Posicion>) -> Vec<PasoVigia> {
        let mut paradas: Vec<Posicion> = puntos.to_vec();
        paradas.extend(puntos.iter().rev().skip(1));
        let mut rutina: Vec<PasoVigia> = vec![];
        let mut actual = paradas[0];
        let mut mirada = (0, 0);
        for &destino in paradas.iter().skip(1) {
            let mut camino = self.camino_evitando(actual, destino, quietos);
            if camino.last() != Some(&destino) {
                camino = self.camino_de_guardia(actual, destino);
            }
            for q in camino {
                mirada = direccion(actual, q);
                rutina.push(PasoVigia { en: q, mirada });
                actual = q;
            }
            for _ in 0..PAUSA_RONDA {
                rutina.push(PasoVigia { en: actual, mirada });
            }
        }
        // La última parada es el primer punto: el ciclo empieza ahí.
        rutina.rotate_right(1);
        if rutina.is_empty() {
            rutina.push(PasoVigia {
                en: puntos[0],
                mirada: (1, 0),
            });
        }
        rutina
    }

    /// `desde` si está libre; si no, la casilla transitable libre más cercana
    /// caminando.
    fn casilla_libre_cercana(&self, desde: Posicion, ocupadas: &BTreeSet<Posicion>) -> Posicion {
        let mut vistas = BTreeSet::from([desde]);
        let mut cola = VecDeque::from([desde]);
        while let Some(a) = cola.pop_front() {
            if !ocupadas.contains(&a) && self.transitable(a) {
                return a;
            }
            for b in self.vecinos_caminables(a) {
                if vistas.insert(b) {
                    cola.push_back(b);
                }
            }
        }
        desde
    }

    /// Camino por casillas transitables, sin contar a nadie: los guardias
    /// conocen su casa. No incluye la casilla de partida.
    fn camino_de_guardia(&self, desde: Posicion, hasta: Posicion) -> Vec<Posicion> {
        self.camino_evitando(desde, hasta, &BTreeSet::new())
    }

    /// Como `camino_de_guardia`, sin pisar las casillas `evitar`.
    fn camino_evitando(
        &self,
        desde: Posicion,
        hasta: Posicion,
        evitar: &BTreeSet<Posicion>,
    ) -> Vec<Posicion> {
        let mut previo: BTreeMap<Posicion, Posicion> = BTreeMap::from([(desde, desde)]);
        let mut cola = VecDeque::from([desde]);
        while let Some(a) = cola.pop_front() {
            if a == hasta {
                break;
            }
            for b in self.vecinos_caminables(a) {
                if evitar.contains(&b) {
                    continue;
                }
                if let std::collections::btree_map::Entry::Vacant(e) = previo.entry(b) {
                    e.insert(a);
                    cola.push_back(b);
                }
            }
        }
        // Si no se llega, el más cercano al que se llega.
        let fin = if previo.contains_key(&hasta) {
            hasta
        } else {
            *previo
                .keys()
                .min_by_key(|p| (distancia(**p, hasta), **p))
                .unwrap_or(&desde)
        };
        let mut camino = vec![];
        let mut p = fin;
        while p != desde {
            camino.push(p);
            p = previo[&p];
        }
        camino.reverse();
        camino
    }

    /// Una casilla tapa la vista: muro, sólido o puerta cerrada.
    pub(in crate::encuentros) fn opaca(&self, p: Posicion) -> bool {
        matches!(self.terreno(p), Some(Celda::Muro | Celda::Solido(_)) | None)
            || self.puerta_cerrada_en(p).is_some()
            || self
                .adornos
                .get(&p)
                .is_some_and(|a| a.porte() == Porte::Alto)
    }

    /// Ninguna casilla entre `a` y `b` (sin contarlas) tapa la vista.
    pub(super) fn linea_libre(&self, a: Posicion, b: Posicion) -> bool {
        linea_libre_con(a, b, |q| self.opaca(q), |q| self.es_piso(q))
    }

    /// Un piso: tapa la línea entre alturas.
    pub(in crate::encuentros) fn es_piso(&self, q: Posicion) -> bool {
        matches!(self.terreno(q), Some(Celda::Suelo))
    }

    /// Si desde `desde` se ve `q` mirando alrededor: al alcance de la vista
    /// y sin nada en el medio.
    pub(super) fn a_la_vista(&self, desde: Posicion, q: Posicion) -> bool {
        q.z == desde.z && distancia(desde, q) <= ALCANCE_VISTA && self.linea_libre(desde, q)
    }

    /// Si quien está en `desde` mirando hacia `mirada` ve la casilla `q`: en
    /// su cono y sin nada en el medio. Lo que tiene a la espalda no lo ve,
    /// aunque esté al lado.
    pub fn ve(&self, desde: Posicion, mirada: (i8, i8), q: Posicion) -> bool {
        // En varios niveles (contrato 20, §11.4): hacia arriba o hacia abajo,
        // hasta donde ve de lado.
        if q == desde || q.z.abs_diff(desde.z) > ALCANCE_VISTA {
            return false;
        }
        let d = distancia(desde, q);
        if q.z == desde.z && d <= 1 && !self.contacto(desde, q) {
            return false;
        }
        if q.x == desde.x && q.y == desde.y {
            return false;
        }
        d <= ALCANCE_VISTA
            && en_cono(
                mirada,
                i32::from(q.x) - i32::from(desde.x),
                i32::from(q.y) - i32::from(desde.y),
            )
            && self.linea_libre(desde, q)
    }

    /// Casillas que ve quien está en `desde` mirando hacia `mirada`.
    pub(in crate::encuentros) fn cono(&self, desde: Posicion, mirada: (i8, i8)) -> Vec<Posicion> {
        let mut v = vec![];
        let (x0, y0) = (
            desde.x.saturating_sub(ALCANCE_VISTA),
            desde.y.saturating_sub(ALCANCE_VISTA),
        );
        // Las alturas donde alguien puede estar: parado, colgado o nadando.
        let z0 = desde.z.saturating_sub(ALCANCE_VISTA);
        let z1 = (desde.z + ALCANCE_VISTA).min(self.altura.saturating_sub(1));
        for y in y0..=(desde.y + ALCANCE_VISTA).min(self.alto.saturating_sub(1)) {
            for x in x0..=(desde.x + ALCANCE_VISTA).min(self.ancho.saturating_sub(1)) {
                if !en_cono(
                    mirada,
                    i32::from(x) - i32::from(desde.x),
                    i32::from(y) - i32::from(desde.y),
                ) {
                    continue;
                }
                for z in z0..=z1 {
                    let q = Posicion { x, y, z };
                    let puede_estar = self.suelo(q)
                        || (z != desde.z
                            && (mundo::terreno::en_pared(self, q)
                                || mundo::terreno::en_superficie(self, q)));
                    if puede_estar && self.ve(desde, mirada, q) {
                        v.push(q);
                    }
                }
            }
        }
        v
    }

    /// Casillas que vigilan ahora los guardias capaces que cumplen `incluir`
    /// y todavía no saben del grupo.
    pub fn casillas_vigiladas(&self, incluir: impl Fn(&Ficha) -> bool) -> BTreeSet<Posicion> {
        self.vigias
            .iter()
            .filter_map(|(id, v)| Some((self.ficha(*id)?, v)))
            .filter(|(f, _)| f.puede_actuar() && !self.enterado(f.id) && incluir(f))
            .flat_map(|(f, v)| self.cono(f.posicion, v.mirada))
            .collect()
    }

    /// Lo que harán los guardias que el grupo ve en los próximos pulsos: en
    /// `[t]`, las casillas vigiladas al terminar el pulso `t`; y las puertas
    /// que no se pueden abrir sin que alguno lo oiga. Se calcula una vez por
    /// pulso, al empezar a decidir.
    ///
    /// La previsión sale de lo que el grupo vio vigilar (la memoria por
    /// casilla). Si un plan sigiloso no encuentra paso en su plazo, recurre a
    /// simular a los guardias (el respaldo) hasta que el plan cambie.
    pub(super) fn prever_vigilancia(&mut self) {
        let _perfil = crate::perfil::medir("prever_vigilancia");
        self.vigilancia_prevista.clear();
        self.vigilancia_siempre.clear();
        self.vigilancia_por_vigia.clear();
        self.puertas_oidas.clear();
        if !self.guardia_tranquila() {
            return;
        }
        let guardias = self.guardias_a_la_vista();
        self.puertas_oidas = self
            .elementos
            .iter()
            .filter(|e| {
                matches!(
                    e.clase,
                    ClaseElemento::PuertaManual {
                        estado: EstadoPuerta::Cerrada,
                        ..
                    }
                )
            })
            .filter(|e| {
                let oido = self.propagar_ruido(e.posicion, RUIDO_PUERTA);
                guardias.iter().any(|(_, p, _, _)| oido.contains_key(p))
            })
            .map(|e| e.id)
            .collect();
        // Anotar lo que se ve vigilar ahora.
        let conos: Vec<(IdFicha, std::sync::Arc<[Posicion]>)> = guardias
            .iter()
            .map(|(id, p, v, d)| (*id, self.cono_vigia(*p, v.mirada, *d)))
            .collect();
        let pulso = self.pulso;
        self.direccion
            .memoria_vigilancia
            .anotar(pulso, conos.iter().map(|(id, c)| (*id, &c[..])));
        self.vigilancia_por_vigia = self
            .direccion
            .memoria_vigilancia
            .vistos()
            .filter(|id| !self.enterado(*id))
            .filter(|id| {
                self.ficha(*id)
                    .is_some_and(|f| f.puede_actuar() && !f.dormido)
            })
            .filter_map(|id| Some((id, self.rutina_vigilada(id)?)))
            .collect();
        // El respaldo: se activa al vencer el plazo de observar y vale
        // mientras siga el mismo plan.
        let plan = self
            .plan_activo(true)
            .filter(|p| self.mide_avance(p))
            .map(|p| (p.id, self.paso_confuso(p)));
        self.direccion.respaldo_vigilancia = match plan {
            Some((id, _)) if self.direccion.respaldo_vigilancia == Some(id) => Some(id),
            Some((id, true)) => Some(id),
            _ => None,
        };
        if self.direccion.respaldo_vigilancia.is_some() {
            crate::perfil::contar("vigilancia_respaldo");
            self.simular_vigilancia(guardias);
            return;
        }
        self.leer_memoria_vigilancia(&conos);
    }

    /// Los guardias que el grupo ve y siguen tranquilos, con lo que se puede
    /// prever de ellos. Quien no desconfía del grupo solo da la alarma en lo
    /// privado: de su cono cuenta eso (contrato 15, 4.16.2).
    fn guardias_a_la_vista(&self) -> Vec<(IdFicha, Posicion, Vigia, bool)> {
        self.vigias
            .iter()
            .filter_map(|(id, v)| Some((self.ficha(*id)?, v)))
            .filter(|(f, _)| {
                f.puede_actuar() && !f.dormido && !self.enterado(f.id) && self.ficha_observable(f)
            })
            .map(|(f, v)| {
                (
                    f.id,
                    f.posicion,
                    v.previsible(),
                    self.desconfian.contains(&f.id),
                )
            })
            .collect()
    }

    /// El cono que cuenta de un guardia: todo si desconfía, si no lo privado.
    /// Se guarda en la pizarra con la revisión de geometría.
    fn cono_vigia(
        &self,
        p: Posicion,
        mirada: (i8, i8),
        desconfia: bool,
    ) -> std::sync::Arc<[Posicion]> {
        let revision = self.contexto.revision_geometria;
        let cono = {
            let mut pizarra = self.derivados.pizarra.borrow_mut();
            let conos = match &mut pizarra.conos {
                Some((r, c)) if *r == revision => c,
                otro => &mut otro.insert((revision, BTreeMap::new())).1,
            };
            conos.get(&(p, mirada)).cloned()
        };
        let cono = cono.unwrap_or_else(|| {
            let c: std::sync::Arc<[Posicion]> = self.cono(p, mirada).into();
            if let Some((_, conos)) = &mut self.derivados.pizarra.borrow_mut().conos {
                conos.insert((p, mirada), std::sync::Arc::clone(&c));
            }
            c
        });
        if desconfia {
            cono
        } else {
            cono.iter().copied().filter(|q| self.privada(*q)).collect()
        }
    }

    /// Todo lo que un guardia vigila en una vuelta entera de su rutina, sin
    /// los desvíos: lo que miró una vez de paso no cuenta. Quien acompaña a
    /// otro mira hacia donde mira él. Se guarda en la pizarra.
    fn rutina_vigilada(&self, id: IdFicha) -> Option<std::sync::Arc<BTreeSet<Posicion>>> {
        let v = self.vigias.get(&id)?;
        let rutina = &v
            .acompana
            .and_then(|p| self.vigias.get(&p))
            .unwrap_or(v)
            .rutina;
        let clave = ClaveRutina {
            revision: self.contexto.revision_geometria,
            desconfia: self.desconfian.contains(&id),
            rutina: rutina.clone(),
        };
        if let Some((c, r)) = self.derivados.pizarra.borrow().rutinas.get(&id)
            && *c == clave
        {
            return Some(std::sync::Arc::clone(r));
        }
        let vigiladas: std::sync::Arc<BTreeSet<Posicion>> = std::sync::Arc::new(
            rutina
                .iter()
                .flat_map(|p| self.cono_vigia(p.en, p.mirada, clave.desconfia).to_vec())
                .collect(),
        );
        self.derivados
            .pizarra
            .borrow_mut()
            .rutinas
            .insert(id, (clave, std::sync::Arc::clone(&vigiladas)));
        Some(vigiladas)
    }

    /// Si algún guardia que el grupo vio vigila la casilla en su rutina.
    fn en_alguna_rutina(&self, q: Posicion) -> bool {
        self.vigilancia_por_vigia
            .iter()
            .any(|(_, c)| c.contains(&q))
    }

    /// La previsión según la memoria: lo de ahora es lo que se ve; lo que
    /// sigue, lo que se deduce de cada casilla. Una casilla sin patrón cuenta
    /// como vigilada siempre: pasar sin saber es un riesgo. Lo que un guardia
    /// miró fuera de su rutina cuenta solo mientras lo mira.
    fn leer_memoria_vigilancia(&mut self, conos: &[(IdFicha, std::sync::Arc<[Posicion]>)]) {
        let horizonte = usize::from(HORIZONTE_SIGILO);
        let ahora: BTreeSet<Posicion> = conos.iter().flat_map(|(_, c)| c.iter().copied()).collect();
        let mut previstas = vec![ahora; horizonte + 1];
        let mut siempre = BTreeSet::new();
        let lecturas = self.direccion.memoria_vigilancia.lecturas(self.pulso);
        for (q, lectura) in lecturas.filter(|(q, _)| self.en_alguna_rutina(*q)) {
            if lectura == memoria_vigilancia::Lectura::SinPatron {
                siempre.insert(q);
            }
            for (t, prevista) in previstas.iter_mut().enumerate().skip(1) {
                if lectura.vigilada(self.pulso + t as u64) {
                    prevista.insert(q);
                } else {
                    prevista.remove(&q);
                }
            }
        }
        self.vigilancia_prevista = previstas;
        self.vigilancia_siempre = siempre;
    }

    /// El respaldo (el sistema anterior): sigue a los guardias hasta que
    /// todos vuelven a su rutina y un horizonte más, con su estado interno.
    pub(super) fn simular_vigilancia(
        &mut self,
        mut guardias: Vec<(IdFicha, Posicion, Vigia, bool)>,
    ) {
        let _perfil = crate::perfil::medir("simular_vigilancia");
        // Se sigue a los guardias hasta que todos vuelven a su rutina y un
        // horizonte más: lo que vigilan durante todo ese horizonte es lo que
        // vigilan siempre (un distraído o uno que fue a ver un ruido vuelve a
        // vigilar lo de siempre).
        let horizonte = usize::from(HORIZONTE_SIGILO);
        let mut previstas: Vec<BTreeSet<Posicion>> = vec![];
        let mut en_rutina = None;
        for t in 0.. {
            if t > 0 {
                for (_, p, v, _) in &mut guardias {
                    let paso = v.objetivo();
                    if distancia(*p, paso.en) <= 1 {
                        *p = paso.en;
                        v.avanzar();
                    }
                }
            }
            let mut vigiladas = BTreeSet::new();
            for (_, p, v, d) in &guardias {
                vigiladas.extend(self.cono_vigia(*p, v.mirada, *d).iter().copied());
            }
            previstas.push(vigiladas);
            if en_rutina.is_none()
                && (guardias.iter().all(|(_, _, v, _)| v.en_rutina()) || t >= MAXIMO_DESVIO)
            {
                en_rutina = Some(t);
            }
            if en_rutina.is_some_and(|k| t >= k + horizonte) {
                break;
            }
        }
        let desde = en_rutina.unwrap_or(0) + 1;
        let mut siempre = previstas[desde].clone();
        siempre.retain(|q| {
            previstas[desde..=desde + horizonte - 1]
                .iter()
                .all(|v| v.contains(q))
        });
        previstas.truncate(horizonte + 1);
        self.vigilancia_prevista = previstas;
        self.vigilancia_siempre = siempre;
    }

    /// Si ninguno de los guardias que vio el grupo vigila la casilla ahora ni
    /// en su rutina.
    pub(super) fn a_salvo(&self, q: Posicion) -> bool {
        !self.en_alguna_rutina(q)
            && !self
                .vigilancia_prevista
                .first()
                .is_some_and(|v| v.contains(&q))
    }

    /// Rutas de una ficha del grupo que se infiltra, sobre lo que conoce: un
    /// recorrido en el tiempo que evita quedar a la vista de los guardias que
    /// ve. Esperar en el lugar es un paso más; el primer paso puede ser
    /// quedarse. Más allá del horizonte solo cuenta lo que se vigila siempre.
    #[cfg(test)]
    pub(super) fn mapa_rutas_sigilosas(&self, desde: usize) -> BTreeMap<Posicion, (u32, Posicion)> {
        self.rutas_sigilosas(&self.perspectiva_real(), desde)
    }

    pub(super) fn rutas_sigilosas(
        &self,
        vista: &super::mundo::perspectiva::Perspectiva,
        desde: usize,
    ) -> BTreeMap<Posicion, (u32, Posicion)> {
        let _perfil = crate::perfil::medir("mapa_rutas_sigilosas");
        let ficha = &vista.fichas()[desde];
        let origen = ficha.posicion;
        let celdas = usize::from(self.ancho) * usize::from(self.alto) * usize::from(self.altura);
        let indice = |p: Posicion| {
            (usize::from(p.z) * usize::from(self.alto) + usize::from(p.y)) * usize::from(self.ancho)
                + usize::from(p.x)
        };
        let capas = usize::from(HORIZONTE_SIGILO) + 1;
        // Vigilada en la capa t; la última capa es "siempre".
        let mut vigilada = vec![false; celdas * capas];
        for (t, v) in self.vigilancia_prevista.iter().enumerate().take(capas - 1) {
            for q in v {
                vigilada[t * celdas + indice(*q)] = true;
            }
        }
        for q in &self.vigilancia_siempre {
            vigilada[(capas - 1) * celdas + indice(*q)] = true;
        }
        // Como en las rutas físicas: no se pasa por un rival ni por un
        // compañero trabado en combate. Cruzar a un civil es dejarse ver.
        let civiles = super::espacio::civiles_para(vista.fichas(), ficha.id);
        let bloqueadas: BTreeSet<Posicion> = vista
            .fichas()
            .iter()
            .filter(|f| {
                f.id != ficha.id
                    && f.puede_actuar()
                    && !f.presente
                    && (f.aliado != ficha.aliado
                        || vista.fichas().iter().any(|enemigo| {
                            enemigo.puede_actuar()
                                && enemigo.aliado != f.aliado
                                && vista.contacto(f.posicion, enemigo.posicion)
                        }))
            })
            .map(|f| f.posicion)
            .collect();
        // Trepar, saltar, nadar y pasar por una ventana, solo entre dos
        // casillas seguidas del camino de infiltración en uso, en los dos
        // sentidos (contrato 20, §4.3).
        let cadena: BTreeSet<(Posicion, Posicion)> = self
            .camino_en_uso(ficha.id)
            .map(|c| {
                c.casillas
                    .windows(2)
                    .flat_map(|par| [(par[0], par[1]), (par[1], par[0])])
                    .collect()
            })
            .unwrap_or_default();
        // Pasos desde cada casilla, con sus pulsos y su costo, calculados una
        // sola vez.
        let mut pasos: Vec<Option<Vec<(Posicion, u8, u32, bool)>>> = vec![None; celdas];
        let ultima = HORIZONTE_SIGILO;
        let mut costo = vec![u32::MAX; celdas * capas];
        let mut primero: Vec<Option<Posicion>> = vec![None; celdas * capas];
        let estado = |p: Posicion, t: u8| usize::from(t) * celdas + indice(p);
        let capa = |t: u8, pulsos: u8| (t + pulsos).min(ultima);
        // Quedarse donde está: el pulso siguiente es la capa 1.
        let quedarse_visto = vigilada[celdas + indice(origen)];
        costo[estado(origen, 0)] = 0;
        primero[estado(origen, 0)] = Some(origen);
        let mut cola = BinaryHeap::from([Reverse((0u32, 0u8, origen))]);
        while let Some(Reverse((c, t, a))) = cola.pop() {
            let k = estado(a, t);
            if costo[k] != c {
                continue;
            }
            let previo = primero[k];
            let desde_a = pasos[indice(a)].get_or_insert_with(|| {
                std::iter::once((a, 1, 1, false))
                    .chain(
                        vista
                            .pasos(a)
                            .iter()
                            .filter(|(b, clase)| {
                                use super::mundo::terreno::ClasePaso;
                                let acrobacia = matches!(
                                    clase,
                                    ClasePaso::Trepar
                                        | ClasePaso::Saltar(_)
                                        | ClasePaso::Nadar
                                        | ClasePaso::Ventana
                                );
                                let sin_intentos = (matches!(clase, ClasePaso::ConLlave(_))
                                    && !ficha.abre_con_llave())
                                    || (*clase == ClasePaso::Trepar
                                        && !ficha.trepa_con_su_equipo());
                                !bloqueadas.contains(b)
                                    && !sin_intentos
                                    && (!acrobacia || cadena.contains(&(a, *b)))
                            })
                            .map(|&(b, clase)| {
                                let pulsos = clase.pulsos();
                                // Abrir una puerta que un guardia oiría es
                                // como quedar a su vista: viene a mirar.
                                match clase {
                                    super::mundo::terreno::ClasePaso::Puerta(p)
                                    | super::mundo::terreno::ClasePaso::ConLlave(p)
                                        if self.puertas_oidas.contains(&p) =>
                                    {
                                        let c = u32::from(pulsos) + COSTO_PUERTA_SIGILO;
                                        (b, pulsos, c + COSTO_VISTO, true)
                                    }
                                    super::mundo::terreno::ClasePaso::Puerta(_)
                                    | super::mundo::terreno::ClasePaso::ConLlave(_) => {
                                        (b, pulsos, u32::from(pulsos) + COSTO_PUERTA_SIGILO, false)
                                    }
                                    // Caminar, o un paso del camino en uso.
                                    _ => (b, pulsos, 1, false),
                                }
                            }),
                    )
                    .collect()
            });
            for &(b, pulsos, paso, oida) in desde_a.iter() {
                let t2 = capa(t, pulsos);
                // Abriendo, se queda en `a` el primer pulso: también cuenta si
                // lo ven ahí.
                let visto = civiles.contains(&b)
                    || vigilada[usize::from(t2) * celdas + indice(b)]
                    || (pulsos > 1 && vigilada[usize::from(capa(t, 1)) * celdas + indice(a)]);
                // Sin paso oculto no se expone: espera escondido donde está
                // (y vencido el plazo, el jugador decide).
                if a == origen && t == 0 && b != a && (visto || oida) && !quedarse_visto {
                    continue;
                }
                let nuevo = c + paso + if visto { COSTO_VISTO } else { 0 };
                let k2 = estado(b, t2);
                if costo[k2] <= nuevo {
                    continue;
                }
                costo[k2] = nuevo;
                primero[k2] = if a == origen && t == 0 {
                    Some(b)
                } else {
                    previo
                };
                cola.push(Reverse((nuevo, t2, b)));
            }
        }
        let mut rutas: BTreeMap<Posicion, (u32, Posicion)> = BTreeMap::new();
        for p in vista.voxeles() {
            let mejor = (0..capas)
                .map(|t| {
                    (
                        costo[t * celdas + indice(p)],
                        primero[t * celdas + indice(p)],
                    )
                })
                .min_by_key(|(c, _)| *c);
            if let Some((c, Some(q))) = mejor
                && c != u32::MAX
            {
                rutas.insert(p, (c, q));
            }
        }
        rutas.insert(origen, (0, origen));
        rutas
    }

    /// Si la casilla es privada: fuera de calles, plazas y amarre
    /// (contrato 15, 4.16.2).
    pub(super) fn privada(&self, p: Posicion) -> bool {
        self.espacio_en(p)
            .is_none_or(|e| !self.publicos.contains(&e))
    }

    /// Si quien vigila da la alarma al ver al grupo en `p`: con razón por
    /// quién es el grupo, en cualquier casilla; si no, solo en lo privado
    /// (contrato 15, 4.16.2).
    pub(super) fn alarma_en(&self, f: &Ficha, p: Posicion) -> bool {
        // Colgado de una pared da la alarma en cualquier lado: nadie trepa
        // un muro de la ciudad sin motivo (contrato 20, §11.5).
        self.desconfian.contains(&f.id)
            || self.privada(p)
            || (!self.suelo(p) && mundo::terreno::en_pared(self, p))
    }

    /// Lo que hace un guardia mientras no sabe del grupo: seguir su rutina
    /// o su desvío. El segundo de una pareja va junto al primero.
    pub(super) fn intento_vigia(&self, i: usize) -> Option<Intento> {
        let f = &self.fichas[i];
        if self.enterado(f.id) {
            return None;
        }
        let v = self.vigias.get(&f.id)?;
        if f.dormido {
            return Some(Intento::Esperar);
        }
        if let Some(primero) = v.acompana.and_then(|p| self.ficha(p))
            && v.desvio.is_empty()
        {
            if !primero.puede_actuar() || self.contacto(f.posicion, primero.posicion) {
                return Some(Intento::Esperar);
            }
            let ahora = distancia(f.posicion, primero.posicion);
            return Some(
                self.vecinos_caminables(f.posicion)
                    .into_iter()
                    .map(|q| (distancia(q, primero.posicion), q))
                    .filter(|(d, _)| *d < ahora)
                    .min()
                    .map_or(Intento::Esperar, |(_, q)| Intento::Mover(q)),
            );
        }
        let paso = v.objetivo();
        Some(
            if paso.en != f.posicion && self.vecinos_caminables(f.posicion).contains(&paso.en) {
                Intento::Mover(paso.en)
            } else {
                Intento::Esperar
            },
        )
    }

    /// Quien sigue su rutina sin saber del grupo y lo tiene en su próximo
    /// paso se hace a un lado y después vuelve: en un pasaje angosto, nadie
    /// queda trabado frente a frente. Si no tiene adónde, espera.
    fn abrir_paso(&mut self, f: &Ficha) {
        let Some(v) = self.vigias.get(&f.id) else {
            return;
        };
        let paso = v.objetivo().en;
        let Some(quien) = self
            .fichas
            .iter()
            .find(|o| o.aliado && o.puede_actuar() && o.posicion == paso)
            .map(|o| o.posicion)
        else {
            return;
        };
        let Some(lado) = self
            .vecinos_caminables(f.posicion)
            .into_iter()
            .filter(|q| {
                self.obstaculo_en_perfil(*q).is_none()
                    && !self
                        .fichas
                        .iter()
                        .any(|o| o.puede_actuar() && !o.salio && o.posicion == *q)
            })
            .max_by_key(|q| (distancia(*q, quien), std::cmp::Reverse(*q)))
        else {
            return;
        };
        let v = self.vigias.get_mut(&f.id).expect("vigía");
        v.desvio.push_front(PasoVigia {
            en: f.posicion,
            mirada: direccion(lado, f.posicion),
        });
        v.desvio.push_front(PasoVigia {
            en: lado,
            mirada: direccion(f.posicion, lado),
        });
    }

    /// Distancia de recorrido desde un ruido, hasta `alcance`.
    fn propagar_ruido(&self, origen: Posicion, alcance: u32) -> BTreeMap<Posicion, u32> {
        let mut costos = BTreeMap::from([(origen, 0u32)]);
        let mut cola = BinaryHeap::from([Reverse((0u32, origen))]);
        while let Some(Reverse((c, a))) = cola.pop() {
            if costos[&a] != c {
                continue;
            }
            for b in self.vecinos(a) {
                let nuevo = c
                    + 1
                    + if self.puerta_cerrada_en(b).is_some() {
                        AMORTIGUA_PUERTA
                    } else {
                        0
                    };
                if nuevo > alcance || costos.get(&b).is_some_and(|&p| p <= nuevo) {
                    continue;
                }
                costos.insert(b, nuevo);
                cola.push(Reverse((nuevo, b)));
            }
        }
        costos
    }

    /// El guardia oye algo en `ruido`: se vuelve, va a mirar, mira alrededor
    /// y vuelve a su rutina.
    fn oir(&mut self, id: IdFicha, ruido: Posicion) {
        self.despertar(id);
        let Some(f) = self.ficha(id).cloned() else {
            return;
        };
        let Some(v) = self.vigias.get(&id).cloned() else {
            return;
        };
        let cerca = self
            .camino_de_guardia(f.posicion, ruido)
            .into_iter()
            .take_while(|q| *q != ruido)
            .collect::<Vec<_>>();
        let mut desvio = VecDeque::new();
        let mut actual = f.posicion;
        for q in cerca {
            desvio.push_back(PasoVigia {
                en: q,
                mirada: direccion(actual, q),
            });
            actual = q;
        }
        let hacia = if actual == ruido {
            v.mirada
        } else {
            direccion(actual, ruido)
        };
        for mirada in [hacia, girar(hacia)[0], girar(hacia)[1], hacia] {
            desvio.push_back(PasoVigia { en: actual, mirada });
        }
        let regreso = v.rutina[v.indice].en;
        for q in self.camino_de_guardia(actual, regreso) {
            desvio.push_back(PasoVigia {
                en: q,
                mirada: direccion(actual, q),
            });
            actual = q;
        }
        let v = self.vigias.get_mut(&id).expect("vigía");
        v.desvio = desvio;
        v.distraccion = None;
        if f.posicion != ruido {
            v.mirada = direccion(f.posicion, ruido);
        }
    }

    /// Un guardia sin disciplina, tranquilo en su puesto o su ronda, puede
    /// distraerse: mira a otro lado o se aparta un rato y vuelve.
    fn distraerse(&mut self, f: &Ficha, azar: &mut dyn FuenteAzar) -> Result<(), ErrorEncuentro> {
        let Some(v) = self.vigias.get(&f.id) else {
            return Ok(());
        };
        if !v.en_rutina() || f.posicion != v.rutina[v.indice].en {
            return Ok(());
        }
        if super::sortear(azar, DISTRACCION.1)? >= DISTRACCION.0 {
            return Ok(());
        }
        let (minimo, maximo) = MIRAR_OTRO_LADO;
        let pulsos = minimo
            + u16::try_from(super::sortear(azar, usize::from(maximo - minimo + 1))?).unwrap_or(0);
        let sobra = pulsos - minimo;
        let destinos = if super::sortear(azar, 2)? == 0 {
            vec![]
        } else {
            self.lugares_para_apartarse(f.posicion)
        };
        let mirada = v.mirada;
        let (clase, desvio, distraccion, ahora) = if destinos.is_empty() {
            // Mira a otro lado: el primer pulso, ya.
            let otras: Vec<(i8, i8)> = DIRECCIONES
                .iter()
                .copied()
                .filter(|d| !se_tocan(*d, mirada))
                .collect();
            let otra = otras[super::sortear(azar, otras.len())?];
            let quieto = PasoVigia {
                en: f.posicion,
                mirada: otra,
            };
            let desvio: VecDeque<PasoVigia> =
                std::iter::repeat_n(quieto, usize::from(pulsos - 1)).collect();
            let d = Distraccion {
                clase: ClaseDistraccion::Mira,
                ida: 0,
                quieto: pulsos - 1,
                sobra,
            };
            (ClaseDistraccion::Mira, desvio, d, otra)
        } else {
            let destino = destinos[super::sortear(azar, destinos.len())?];
            let mut desvio = VecDeque::new();
            let mut actual = f.posicion;
            let mut hacia = mirada;
            for q in self.camino_de_guardia(f.posicion, destino) {
                hacia = direccion(actual, q);
                desvio.push_back(PasoVigia {
                    en: q,
                    mirada: hacia,
                });
                actual = q;
            }
            let ida = u16::try_from(desvio.len()).unwrap_or(u16::MAX);
            desvio.extend(std::iter::repeat_n(
                PasoVigia {
                    en: actual,
                    mirada: hacia,
                },
                usize::from(pulsos),
            ));
            for q in self.camino_de_guardia(actual, f.posicion) {
                desvio.push_back(PasoVigia {
                    en: q,
                    mirada: direccion(actual, q),
                });
                actual = q;
            }
            let d = Distraccion {
                clase: ClaseDistraccion::SeAparta,
                ida,
                quieto: pulsos,
                sobra,
            };
            (ClaseDistraccion::SeAparta, desvio, d, mirada)
        };
        let v = self.vigias.get_mut(&f.id).expect("vigía");
        v.desvio = desvio;
        v.distraccion = Some(distraccion);
        v.mirada = ahora;
        self.sucesos.push(Suceso::Distraccion {
            guardia: f.id,
            clase,
        });
        Ok(())
    }

    /// Casillas libres a `APARTARSE` pasos de recorrido de `desde`, hacia
    /// adentro: ninguna más cerca de la entrada que su puesto. El que se
    /// aparta deja el hueco y no sale al encuentro de quien llega.
    fn lugares_para_apartarse(&self, desde: Posicion) -> Vec<Posicion> {
        let ocupadas: BTreeSet<Posicion> = self
            .fichas
            .iter()
            .filter(|f| !f.salio)
            .map(|f| f.posicion)
            .collect();
        let desde_entrada = self.recorrido(self.entrada, u32::MAX);
        let propia = desde_entrada.get(&desde).copied().unwrap_or(0);
        self.recorrido(desde, APARTARSE.1)
            .into_iter()
            .filter(|(q, n)| {
                *n >= APARTARSE.0
                    && !ocupadas.contains(q)
                    && desde_entrada.get(q).is_some_and(|e| *e >= propia)
            })
            .map(|(q, _)| q)
            .collect()
    }

    /// Pasos de recorrido desde `origen` hasta cada casilla, hasta `limite`.
    fn recorrido(&self, origen: Posicion, limite: u32) -> BTreeMap<Posicion, u32> {
        let mut pasos = BTreeMap::from([(origen, 0u32)]);
        let mut cola = VecDeque::from([origen]);
        while let Some(a) = cola.pop_front() {
            let n = pasos[&a];
            if n >= limite {
                continue;
            }
            for b in self.vecinos_caminables(a) {
                if let std::collections::btree_map::Entry::Vacant(e) = pasos.entry(b) {
                    e.insert(n + 1);
                    cola.push_back(b);
                }
            }
        }
        pasos
    }

    /// El guardia descubre al grupo: ve a un intruso o lo golpean. Se entera
    /// solo él; los demás, cuando oigan su grito.
    fn dar_alarma(&mut self, guardia: IdFicha, intruso: IdFicha) {
        if !self.enterados.insert(guardia) {
            return;
        }
        self.a_la_pelea(guardia);
        self.alarma = true;
        self.contexto.revision_conocimiento += 1;
        self.sucesos.push(Suceso::Alarma { guardia, intruso });
    }

    /// La guardia de la ciudad y los soldados no pelean hasta que se enteran:
    /// hasta entonces son presentes, y nadie los cuenta como rivales
    /// (contrato 15, 4.16).
    fn a_la_pelea(&mut self, id: IdFicha) {
        self.despertar(id);
        if let Some(i) = self.indice_de(id)
            && (self.fichas[i].de_la_ciudad() || self.fichas[i].soldado())
        {
            self.fichas[i].presente = false;
        }
    }

    /// Para las pruebas y los combates de prueba: todos los defensores ya saben del grupo.
    pub(crate) fn alarma_general(&mut self) {
        self.alarma = true;
        self.enterados = self
            .fichas
            .iter()
            .filter(|f| !f.aliado)
            .map(|f| f.id)
            .collect();
    }

    /// Para las pruebas de las mecánicas del combate: la alarma ya está dada
    /// y los planes iniciales son los de un ataque sin guardias, el grupo
    /// asaltando y los defensores defendiendo.
    pub(crate) fn abrir_combate(&mut self) {
        self.alarma_general();
        for plan in &mut self.direccion.planes {
            plan.tipo = match plan.tipo {
                TipoPlan::Emboscar | TipoPlan::Infiltrarse => TipoPlan::Asaltar,
                TipoPlan::Vigilar => TipoPlan::Defender,
                otro => otro,
            };
        }
    }

    /// Combates de prueba, sin alerta: cada defensor que pelea queda como
    /// vigía fijo en su casilla, mirando hacia `hacia`, y el grupo entra en
    /// silencio, como cuando hay guardias apostados (diseño de los combates
    /// de prueba, 6).
    pub(super) fn vigilar_hacia(&mut self, hacia: Posicion) {
        self.vigias.clear();
        let rivales: Vec<(IdFicha, Posicion)> = self
            .fichas
            .iter()
            .filter(|f| !f.aliado && f.pelea())
            .map(|f| (f.id, f.posicion))
            .collect();
        for (id, en) in rivales {
            let mirada = direccion(en, hacia);
            self.vigias.insert(
                id,
                Vigia {
                    rutina: vec![PasoVigia { en, mirada }],
                    indice: 0,
                    desvio: VecDeque::new(),
                    distraccion: None,
                    mirada,
                    acompana: None,
                },
            );
        }
        for plan in &mut self.direccion.planes {
            plan.tipo = match plan.tipo {
                TipoPlan::Asaltar if plan.proposito == PropositoPlan::Atacar => TipoPlan::Emboscar,
                TipoPlan::Asaltar => TipoPlan::Infiltrarse,
                TipoPlan::Defender => TipoPlan::Vigilar,
                otro => otro,
            };
        }
    }

    /// Defensores capaces que todavía no saben del grupo.
    pub(super) fn sin_enterarse(&self) -> Vec<IdFicha> {
        self.fichas
            .iter()
            .filter(|f| !f.aliado && f.puede_actuar() && !self.enterado(f.id))
            .map(|f| f.id)
            .collect()
    }

    /// Los que pelean por el jefe y no se enteraron: a quienes se va a
    /// avisar y quienes faltan para defender juntos (contrato 15, 4.16).
    pub(super) fn por_avisar(&self) -> Vec<IdFicha> {
        self.fichas
            .iter()
            .filter(|f| {
                !f.aliado
                    && (f.pelea() || (f.soldado() && f.puede_actuar()))
                    && !self.enterado(f.id)
            })
            .map(|f| f.id)
            .collect()
    }

    /// Los compañeros que oirían gritar a quien está en `desde`.
    pub(super) fn al_alcance_del_grito(&self, desde: Posicion) -> Vec<IdFicha> {
        let oido = self.propagar_ruido(desde, ALCANCE_GRITO);
        self.sin_enterarse()
            .into_iter()
            .filter(|id| {
                self.ficha(*id)
                    .is_some_and(|f| oido.contains_key(&f.posicion))
            })
            .collect()
    }

    /// Los actos del grupo en este pulso, con dónde se ven y su autor: un
    /// golpe entre bandos, una herida, un robo, una liberación (contrato 15,
    /// 4.16 y 4.18).
    pub(super) fn actos(&self) -> Vec<(Posicion, IdFicha)> {
        let aliado = |e: &Encuentro, id: IdFicha| e.ficha(id).is_some_and(|f| f.aliado);
        let pos = |e: &Encuentro, id: IdFicha| e.ficha(id).map(|f| f.posicion);
        self.sucesos
            .iter()
            .flat_map(|s| -> Vec<(Option<Posicion>, IdFicha)> {
                match *s {
                    Suceso::Golpe {
                        atacante, blanco, ..
                    } if aliado(self, atacante) != aliado(self, blanco) => {
                        let autor = if aliado(self, atacante) {
                            atacante
                        } else {
                            blanco
                        };
                        vec![(pos(self, atacante), autor), (pos(self, blanco), autor)]
                    }
                    Suceso::Herida { atacante, blanco } => vec![(pos(self, blanco), atacante)],
                    Suceso::ObjetoRecogido { por } if aliado(self, por) => {
                        vec![(pos(self, por), por)]
                    }
                    Suceso::Liberado { ficha, por } => vec![(pos(self, ficha), por)],
                    _ => vec![],
                }
            })
            .filter_map(|(p, autor)| p.map(|p| (p, autor)))
            .collect()
    }

    /// Quien busca al grupo por lo que hizo acá (contrato 15, 4.18): quien
    /// gobierna el lugar, si hubo un acto, queda un testigo vivo que no es
    /// del grupo y el gobernante no murió en el encuentro.
    pub fn quien_los_busca(&self) -> Option<IdActor> {
        let g = self.gobernante?;
        let testigo = self
            .enterados
            .iter()
            .filter_map(|id| self.ficha(*id))
            .any(|f| !f.aliado && !f.muerto());
        let murio = self
            .fichas
            .iter()
            .any(|f| f.actor() == Some(g) && f.muerto());
        (self.hubo_acto && testigo && !murio).then_some(g)
    }

    /// Para las pruebas: quién gobierna el lugar.
    #[cfg(test)]
    pub(crate) fn fijar_gobernante(&mut self, g: Option<IdActor>) {
        self.gobernante = g;
    }

    /// Al final del pulso: los guardias que no saben del grupo avanzan en su
    /// rutina, oyen los ruidos del grupo y miran; ver a un intruso o recibir
    /// un golpe los entera. Los que ya sabían gritan, y quien los oye se
    /// entera: el aviso corre de a un salto por pulso.
    pub(super) fn vigilar(&mut self, azar: &mut dyn FuenteAzar) -> Result<(), ErrorEncuentro> {
        if self.vigias.is_empty() {
            return Ok(());
        }
        // Gritan los que ya sabían antes de este pulso y los que descubren
        // al grupo ahora; los que se enteran por el grito, recién el próximo.
        let mut gritan: Vec<IdFicha> = self.enterados.iter().copied().collect();
        let ids: Vec<IdFicha> = self
            .vigias
            .keys()
            .copied()
            .filter(|id| !self.enterado(*id))
            .collect();
        for id in &ids {
            let Some(f) = self
                .ficha(*id)
                .filter(|f| f.puede_actuar() && !f.dormido)
                .cloned()
            else {
                continue;
            };
            let v = self.vigias.get_mut(id).expect("vigía");
            if f.posicion == v.objetivo().en {
                v.avanzar();
            }
            if !f.disciplinado {
                self.distraerse(&f, azar)?;
            }
            self.abrir_paso(&f);
        }
        // El segundo de una pareja mira hacia donde mira el primero.
        let parejas: Vec<(IdFicha, IdFicha)> = self
            .vigias
            .iter()
            .filter_map(|(id, v)| v.acompana.map(|p| (*id, p)))
            .collect();
        for (segundo, primero) in parejas {
            if let Some(m) = self.vigias.get(&primero).map(|v| v.mirada)
                && let Some(v) = self.vigias.get_mut(&segundo)
            {
                v.mirada = m;
            }
        }
        let aliado = |e: &Encuentro, id: IdFicha| e.ficha(id).is_some_and(|f| f.aliado);
        let golpes: Vec<(IdFicha, IdFicha)> = self
            .sucesos
            .iter()
            .filter_map(|s| match *s {
                Suceso::Golpe {
                    atacante, blanco, ..
                } if aliado(self, atacante) != aliado(self, blanco) => {
                    Some(if aliado(self, atacante) {
                        (blanco, atacante)
                    } else {
                        (atacante, blanco)
                    })
                }
                _ => None,
            })
            .collect();
        let choques = self.sucesos.iter().filter_map(|s| match *s {
            Suceso::Choque { guardia, intruso } => Some((guardia, intruso)),
            _ => None,
        });
        let golpes: Vec<(IdFicha, IdFicha)> = golpes.into_iter().chain(choques).collect();
        for (guardia, intruso) in golpes {
            if !self.enterado(guardia) {
                self.dar_alarma(guardia, intruso);
                gritan.push(guardia);
            }
        }
        // Ver un acto entera a cualquiera (contrato 15, 4.16).
        let actos = self.actos();
        for id in &ids {
            let Some(g) = self
                .ficha(*id)
                .filter(|f| f.puede_actuar() && !f.dormido && !self.enterado(f.id))
            else {
                continue;
            };
            let mirada = self.vigias[id].mirada;
            if let Some(&(_, autor)) = actos
                .iter()
                .find(|(p, _)| *p == g.posicion || self.ve(g.posicion, mirada, *p))
            {
                self.dar_alarma(*id, autor);
                gritan.push(*id);
            }
        }
        // Cada ruido, con su alcance y hasta dónde despierta a quien duerme.
        let ruidos: Vec<(Posicion, u32, u32)> = self
            .sucesos
            .iter()
            .filter_map(|s| match *s {
                Suceso::PuertaCambiada { elemento, por, .. } if aliado(self, por) => self
                    .elementos
                    .iter()
                    .find(|e| e.id == elemento)
                    .map(|e| (e.posicion, RUIDO_PUERTA, RUIDO_DESPIERTA)),
                Suceso::Liberado { ficha, .. } => self
                    .ficha(ficha)
                    .map(|f| (f.posicion, RUIDO_LIBERAR, RUIDO_DESPIERTA)),
                // El golpe a una puerta llega como el grito, y como el grito
                // despierta (contrato 20, §5.4).
                Suceso::GolpeAPuerta { elemento, .. } => self
                    .elementos
                    .iter()
                    .find(|e| e.id == elemento)
                    .map(|e| (e.posicion, ALCANCE_GRITO, ALCANCE_GRITO)),
                _ => None,
            })
            .collect();
        for (origen, alcance, despierta) in ruidos {
            let oido = self.propagar_ruido(origen, alcance);
            for id in &ids {
                if !self.enterado(*id)
                    && self.ficha(*id).is_some_and(|f| {
                        f.puede_actuar()
                            && f.lugar_de_gente().is_none()
                            && oido
                                .get(&f.posicion)
                                .is_some_and(|c| !f.dormido || *c <= despierta)
                    })
                {
                    self.oir(*id, origen);
                    self.sucesos.push(Suceso::Oye {
                        guardia: *id,
                        ruido: origen,
                    });
                }
            }
        }
        for id in &ids {
            let Some(g) = self
                .ficha(*id)
                .filter(|f| f.puede_actuar() && !f.dormido && !self.enterado(f.id))
            else {
                continue;
            };
            let mirada = self.vigias[id].mirada;
            if let Some(intruso) = self
                .fichas
                .iter()
                .filter(|f| f.aliado && f.puede_actuar())
                .find(|f| self.alarma_en(g, f.posicion) && self.ve(g.posicion, mirada, f.posicion))
                .map(|f| f.id)
            {
                self.dar_alarma(*id, intruso);
                gritan.push(*id);
            }
        }
        // Quien dio un paso y quedó pegado a un guardia que no se enteró
        // puede delatarse con la pisada.
        let pasos: Vec<(IdFicha, Posicion)> = self
            .sucesos
            .iter()
            .filter_map(|s| match *s {
                Suceso::Paso { ficha, hasta, .. } if aliado(self, ficha) => Some((ficha, hasta)),
                _ => None,
            })
            .collect();
        for id in &ids {
            let Some(g) = self
                .ficha(*id)
                .filter(|f| f.puede_actuar() && !self.enterado(f.id))
                .cloned()
            else {
                continue;
            };
            let Some(&(intruso, _)) = pasos.iter().find(|(f, q)| {
                self.ficha(*f).is_some_and(|f| f.puede_actuar())
                    && self.alarma_en(&g, *q)
                    && self.contacto(g.posicion, *q)
            }) else {
                continue;
            };
            let oida = super::sortear(azar, 20)? + 1 >= OIDO_PISADA;
            self.sucesos.push(Suceso::Pisada {
                ficha: intruso,
                guardia: *id,
                oida,
            });
            if oida {
                self.dar_alarma(*id, intruso);
                gritan.push(*id);
            }
        }
        for guardia in gritan {
            let Some(g) = self.ficha(guardia).filter(|f| f.puede_actuar()) else {
                continue;
            };
            let oyentes = self.al_alcance_del_grito(g.posicion);
            if oyentes.is_empty() {
                continue;
            }
            self.enterados.extend(oyentes.iter().copied());
            for id in &oyentes {
                self.a_la_pelea(*id);
            }
            self.contexto.revision_conocimiento += 1;
            self.sucesos.push(Suceso::Grito { guardia, oyentes });
        }
        Ok(())
    }
}

#[cfg(test)]
pub(super) mod pruebas {
    use super::super::combate::pruebas::{
        Secuencia, Semilla, actor, datos_mundo, jugar, rescate_infiltrado,
    };
    use super::*;
    use crate::{IdLugar, ObjetoInicial, RelacionInicial, TipoRelacion};

    /// Robo en el palacio: el grupo es `actor(0..grupo)`; el custodio, el
    /// primero de los `guardias`.
    pub(crate) fn robo_palacio(grupo: usize, guardias: usize, semilla: u64) -> Encuentro {
        let mut d = datos_mundo(grupo, guardias, &[]);
        let objeto = IdObjeto::desde_posicion(0).unwrap();
        d.relaciones.push(RelacionInicial {
            mercancia: None,
            tipo: TipoRelacion::GuardadoEn,
            origen: ExtremoRelacion::Objeto(objeto),
            destino: ExtremoRelacion::Lugar(IdLugar::desde_posicion(0).unwrap()),
        });
        let m = Mundo::nuevo_con_elementos(
            d,
            0,
            vec![ObjetoInicial {
                id: objeto,
                caracteristicas: vec![],
            }],
        )
        .unwrap();
        let g: Vec<_> = (0..grupo).map(actor).collect();
        let d: Vec<_> = (grupo + 1..grupo + 1 + guardias).map(actor).collect();
        Encuentro::fijo_robo(
            &m,
            &g,
            objeto,
            Some(actor(grupo + 1)),
            &d,
            &mut Semilla(semilla),
            RecetaDePrueba::Prueba(MapaPrueba::Palacio),
        )
        .unwrap()
    }
    fn p(x: u16, y: u16) -> Posicion {
        Posicion { x, y, z: 1 }
    }
    fn guardia(e: &Encuentro, k: usize) -> IdFicha {
        e.fichas.iter().filter(|f| !f.aliado).nth(k).unwrap().id
    }

    #[test]
    fn el_reparto_va_de_a_uno_al_rol_con_menos_gente() {
        use ClaseRol::{Calabozo as C, Entradas as E, Guardaespaldas as G, Tesoro as T};
        let roles = |escoltas, otros, clases: &[ClaseRol]| -> Vec<ClaseRol> {
            repartir(escoltas, otros, clases)
                .into_iter()
                .map(|r| clases[r.unwrap()])
                .collect()
        };
        // Con tres, uno por rol; el cuarto, otra vez a las entradas.
        assert_eq!(roles(0, 3, &[E, G, T]), [E, G, T]);
        assert_eq!(roles(0, 4, &[E, G, T]), [E, G, T, E]);
        assert_eq!(roles(0, 7, &[E, G, T, C]), [E, G, T, C, E, G, T]);
        // La guardia personal, siempre con el jefe, aunque las entradas
        // queden vacías; cuenta para su rol.
        assert_eq!(roles(2, 0, &[E, G, T]), [G, G]);
        assert_eq!(roles(1, 3, &[E, G, T]), [G, E, T, E]);
        // Sin asentamiento no hay entradas: todos con el jefe.
        assert_eq!(roles(0, 2, &[G]), [G, G]);
    }

    #[test]
    fn el_cono_mira_hacia_adelante_y_los_muros_tapan() {
        let e = robo_palacio(3, 3, 0);
        // El custodio, en el lugar de honor, mira hacia el arco.
        let miraz = e.ficha(guardia(&e, 0)).unwrap().posicion;
        assert_eq!(miraz, p(27, 8));
        let mirada = e.vigia(guardia(&e, 0)).unwrap().mirada;
        assert_eq!(mirada, (-1, 0));
        assert!(e.ve(miraz, mirada, p(22, 8)));
        // A la espalda no ve, ni siquiera pegado a él.
        assert!(!e.ve(miraz, mirada, p(28, 8)));
        assert!(!e.ve(miraz, mirada, p(29, 9)));
        // Fuera del cono, aunque esté cerca.
        assert!(!e.ve(miraz, mirada, p(27, 6)));
        // Las columnas tapan: (24, 4)-(25, 5) entre él y (23, 2).
        assert!(!e.ve(p(24, 7), (0, -1), p(24, 2)));
        // El muro entre salas tapa.
        assert!(!e.ve(miraz, mirada, p(20, 11)));
    }

    #[test]
    fn la_ronda_va_y_vuelve() {
        // Con seis guardias, el sexto (el tercero de las entradas) hace la
        // ronda de la sala intermedia, entre el pasillo de servicio y la
        // puerta lateral.
        let mut e = robo_palacio(3, 6, 0);
        let ronda = guardia(&e, 5);
        assert!(e.vigia(ronda).unwrap().de_ronda());
        // Sin nadie del grupo en juego: solo cuenta la ronda (si no, ahora
        // pueden sorprenderlo por la espalda y cortarla).
        for p in e.direccion.planes.iter_mut().filter(|p| p.tipo.del_grupo()) {
            p.participantes.clear();
        }
        // La ronda va de su casilla a la punta más lejana y vuelve.
        let inicio = e.ficha(ronda).unwrap().posicion;
        let punta = e
            .vigia(ronda)
            .unwrap()
            .rutina()
            .iter()
            .map(|paso| paso.en)
            .max_by_key(|q| distancia(inicio, *q))
            .unwrap();
        assert!(distancia(inicio, punta) > 6, "{inicio:?} {punta:?}");
        let mut recorrido = vec![];
        for _ in 0..60 {
            // Sin nadie del grupo, en las pausas de la ronda nadie se mueve:
            // el jugador sigue esperando.
            if e.direccion.oportunidad.is_some() {
                e.elegir(Opcion::Reintentar).unwrap();
            }
            e.avanzar(&mut Semilla(1)).unwrap();
            assert!(!e.alarma);
            recorrido.push(e.ficha(ronda).unwrap().posicion);
        }
        let llegada = recorrido
            .iter()
            .position(|q| *q == punta)
            .unwrap_or_else(|| panic!("llega a la punta: {recorrido:?}"));
        assert!(
            recorrido[llegada..]
                .iter()
                .any(|q| distancia(*q, inicio) < distancia(punta, inicio) / 2),
            "{recorrido:?}"
        );
    }

    #[test]
    fn un_golpe_con_testigo_vivo_hace_buscar_al_grupo() {
        let mut e = robo_palacio(1, 2, 0);
        let g = actor(50);
        e.fijar_gobernante(Some(g));
        assert_eq!(e.quien_los_busca(), None);
        let blanco = guardia(&e, 1);
        e.sucesos.push(Suceso::Golpe {
            atacante: e.fichas[0].id,
            blanco,
            reaccion: false,
            forma: FormaDeGolpe::principal(&Equipo::default()),
            resultado: ResultadoGolpe::Acierto,
        });
        e.hubo_acto |= !e.actos().is_empty();
        e.vigilar(&mut Semilla(0)).unwrap();
        assert_eq!(e.quien_los_busca(), Some(g));
        // Si mueren todos los que se enteraron, nadie lo sabe.
        let enterados: Vec<_> = e.enterados.iter().copied().collect();
        for id in enterados {
            let i = e.indice_de(id).unwrap();
            e.fichas[i].golpes = 3;
        }
        assert_eq!(e.quien_los_busca(), None);
    }

    #[test]
    fn el_ruido_hace_mirar_sin_dar_la_alarma() {
        let mut e = robo_palacio(1, 5, 0);
        // El grupo abre la puerta principal: el centinela de adentro (el
        // primero que se reparte, a las entradas) lo oye, se vuelve y va a
        // mirar.
        let puerta = guardia(&e, 1);
        assert_eq!(e.ficha(puerta).unwrap().posicion, p(14, 8));
        e.fichas[0].posicion = p(10, 7);
        e.sucesos.push(Suceso::PuertaCambiada {
            elemento: IdElementoLocal(0),
            por: e.fichas[0].id,
            estado: EstadoPuerta::Abierta,
        });
        e.vigilar(&mut Semilla(0)).unwrap();
        assert!(
            e.sucesos
                .iter()
                .any(|s| matches!(s, Suceso::Oye { guardia, .. } if *guardia == puerta))
        );
        assert!(e.vigia(puerta).unwrap().inquieto());
        // La puerta sigue cerrada: no ve a nadie todavía.
        assert!(!e.alarma);
    }

    /// El centinela de la puerta, sin disciplina, en el palacio sin nadie
    /// del grupo en juego.
    fn centinela_indisciplinado() -> (Encuentro, IdFicha) {
        let mut e = robo_palacio(1, 5, 0);
        for p in e.direccion.planes.iter_mut().filter(|p| p.tipo.del_grupo()) {
            p.participantes.clear();
        }
        let g = guardia(&e, 1);
        assert_eq!(e.ficha(g).unwrap().posicion, p(14, 8));
        e.fichas
            .iter_mut()
            .find(|f| f.id == g)
            .unwrap()
            .disciplinado = false;
        (e, g)
    }

    /// Empieza la distracción con el azar dado y desde ahí el guardia ya no
    /// se distrae de nuevo; devuelve, por pulso, dónde está y si sigue
    /// distraído, hasta que vuelve a su rutina.
    fn distraer(e: &mut Encuentro, g: IdFicha, azar: &[usize]) -> Vec<(Posicion, bool)> {
        let f = e.ficha(g).unwrap().clone();
        e.distraerse(&f, &mut Secuencia::nueva(azar, 0)).unwrap();
        assert!(e.vigia(g).unwrap().distraido());
        e.fichas
            .iter_mut()
            .find(|f| f.id == g)
            .unwrap()
            .disciplinado = true;
        let mut pulsos = vec![];
        let mut azar = Semilla(1);
        while e.vigia(g).unwrap().distraido() {
            assert!(pulsos.len() < 40, "no vuelve: {pulsos:?}");
            e.avanzar(&mut azar).unwrap();
            assert!(!e.alarma);
            pulsos.push((
                e.ficha(g).unwrap().posicion,
                e.vigia(g).unwrap().distraido(),
            ));
        }
        pulsos
    }

    #[test]
    fn un_indisciplinado_mira_a_otro_lado_y_vuelve() {
        let (mut e, g) = centinela_indisciplinado();
        let antes = e.vigia(g).unwrap().mirada;
        // Se distrae, 8 pulsos, mirando a otro lado (el primero que no toca
        // su mirada).
        let f = e.ficha(g).unwrap().clone();
        let mut c = e.clone();
        c.distraerse(&f, &mut Secuencia::nueva(&[0, 3, 0, 0], 0))
            .unwrap();
        let v = c.vigia(g).unwrap();
        assert!(!se_tocan(v.mirada, antes), "{:?} {antes:?}", v.mirada);
        assert!(!v.inquieto());
        assert!(c.sucesos.iter().any(|s| matches!(
            s,
            Suceso::Distraccion { guardia, clase: ClaseDistraccion::Mira } if *guardia == g
        )));
        // El grupo cuenta con que siga así lo mínimo: 5 pulsos contando este.
        assert_eq!(v.desvio.len(), 7);
        assert_eq!(v.previsible().desvio.len(), 4);
        let pulsos = distraer(&mut e, g, &[0, 3, 0, 0]);
        // Siete pulsos más distraído, sin moverse, y vuelve a mirar como
        // antes.
        assert_eq!(pulsos.iter().filter(|(_, d)| *d).count(), 7);
        assert!(pulsos.iter().all(|(q, _)| *q == p(14, 8)));
        assert_eq!(e.vigia(g).unwrap().mirada, antes);
    }

    #[test]
    fn un_indisciplinado_se_aparta_de_su_puesto_y_vuelve() {
        let (mut e, g) = centinela_indisciplinado();
        let antes = e.vigia(g).unwrap().mirada;
        let pulsos = distraer(&mut e, g, &[0, 0, 1, 0]);
        let lejos = pulsos
            .iter()
            .map(|(q, _)| distancia(*q, p(14, 8)))
            .max()
            .unwrap();
        assert!(lejos >= 2, "{pulsos:?}");
        // Se queda 5 pulsos donde se apartó.
        let veces = |donde: Posicion| pulsos.iter().filter(|(q, _)| *q == donde).count();
        let donde = pulsos
            .iter()
            .map(|(q, _)| *q)
            .max_by_key(|q| veces(*q))
            .unwrap();
        assert!(distancia(donde, p(14, 8)) >= 2);
        assert!(veces(donde) >= 5, "{pulsos:?}");
        // Vuelve a su puesto y a su mirada.
        assert_eq!(e.ficha(g).unwrap().posicion, p(14, 8));
        assert_eq!(e.vigia(g).unwrap().mirada, antes);
        assert!(e.vigia(g).unwrap().en_rutina());
    }

    #[test]
    fn solo_los_indisciplinados_sacan_del_azar() {
        struct Cuenta(usize);
        impl FuenteAzar for Cuenta {
            fn elegir_indice(
                &mut self,
                n: std::num::NonZeroUsize,
            ) -> Result<usize, crate::azar::ErrorFuenteAzar> {
                self.0 += 1;
                Ok(n.get() - 1)
            }
        }
        let (mut e, g) = centinela_indisciplinado();
        let mut cuenta = Cuenta(0);
        e.vigilar(&mut cuenta).unwrap();
        // Uno solo sortea, y no se distrae.
        assert_eq!(cuenta.0, 1);
        assert!(!e.vigia(g).unwrap().distraido());
        e.fichas
            .iter_mut()
            .find(|f| f.id == g)
            .unwrap()
            .disciplinado = true;
        let mut cuenta = Cuenta(0);
        e.vigilar(&mut cuenta).unwrap();
        assert_eq!(cuenta.0, 0);
    }

    #[test]
    fn lo_que_un_guardia_mira_de_paso_no_queda_vigilado() {
        let (mut e, g) = centinela_indisciplinado();
        let sala = e.espacio_en(p(14, 8)).unwrap();
        e.espacios_descubiertos.insert(sala);
        e.fichas[0].posicion = p(16, 8);
        let en = e.ficha(g).unwrap().posicion;
        let mirada = e.vigia(g).unwrap().mirada;
        let rutina: BTreeSet<Posicion> = e.cono(en, mirada).into_iter().collect();
        e.vigias.retain(|id, _| *id == g);
        // Mira un momento hacia el sur y vuelve a lo suyo.
        e.vigias.get_mut(&g).unwrap().mirada = (0, 1);
        let de_paso: Vec<Posicion> = e
            .cono(en, (0, 1))
            .into_iter()
            .filter(|q| !rutina.contains(q))
            .collect();
        e.prever_vigilancia();
        assert!(!de_paso.is_empty() && de_paso.iter().all(|q| !e.a_salvo(*q)));
        e.vigias.get_mut(&g).unwrap().mirada = mirada;
        e.pulso += 1;
        e.prever_vigilancia();
        assert!(de_paso.iter().all(|q| e.a_salvo(*q)));
        assert!(
            e.vigilancia_prevista
                .iter()
                .all(|v| de_paso.iter().all(|q| !v.contains(q)))
        );
        assert!(rutina.iter().all(|q| !e.a_salvo(*q)));
    }

    #[test]
    fn el_grupo_ve_el_hueco_que_deja_el_distraido() {
        let (mut e, g) = centinela_indisciplinado();
        // El grupo conoce al centinela: uno está en su sala, a su espalda.
        let sala = e.espacio_en(p(14, 8)).unwrap();
        e.espacios_descubiertos.insert(sala);
        e.fichas[0].posicion = p(16, 8);
        assert!(e.ficha_observable(e.ficha(g).unwrap()));
        let f = e.ficha(g).unwrap().clone();
        let cono_rutina: BTreeSet<Posicion> = e
            .cono(f.posicion, e.vigia(g).unwrap().mirada)
            .into_iter()
            .collect();
        // El hueco del distraído se ve simulando (el respaldo).
        let mut tranquilo = e.clone();
        tranquilo.simular_vigilancia(tranquilo.guardias_a_la_vista());
        // Mira hacia el sur, no hacia el que tiene a la espalda.
        e.distraerse(&f, &mut Secuencia::nueva(&[0, 3, 0, 2], 0))
            .unwrap();
        assert_eq!(e.vigia(g).unwrap().mirada, (0, 1));
        e.simular_vigilancia(e.guardias_a_la_vista());
        let previstas = e.vigilancia_prevista.clone();
        assert!(!previstas.is_empty(), "el grupo no ve al centinela");
        let hueco: Vec<Posicion> = cono_rutina
            .iter()
            .copied()
            .filter(|q| !previstas[0].contains(q))
            .collect();
        assert!(!hueco.is_empty());
        // Cuenta con el hueco los 5 pulsos mínimos y no más.
        for (t, prevista) in previstas.iter().enumerate().take(5) {
            assert!(hueco.iter().all(|q| !prevista.contains(q)), "t = {t}");
        }
        assert!(hueco.iter().all(|q| previstas[5].contains(q)));
        // Y cruza por él: con el centinela mirando a otro lado llega sin ser
        // visto adonde, si no, solo llegaría a su vista.
        let rutas = e.mapa_rutas_sigilosas(0);
        let cerca = hueco
            .iter()
            .copied()
            .filter(|q| rutas.get(q).is_some_and(|(c, _)| *c < COSTO_VISTO))
            .min_by_key(|q| (distancia(*q, p(16, 8)), *q))
            .expect("cruza por el hueco");
        // Tranquilo, el hueco no existe; y el grupo no se expone: el primer
        // paso hacia allá no entra en su vista, espera escondido.
        let (costo, primero) = tranquilo.mapa_rutas_sigilosas(0)[&cerca];
        assert!(costo >= COSTO_VISTO);
        assert!(!tranquilo.vigilancia_prevista[1].contains(&primero));
    }

    #[test]
    fn un_golpe_da_la_alarma() {
        let mut e = robo_palacio(1, 1, 0);
        let g = guardia(&e, 0);
        e.sucesos.push(Suceso::Golpe {
            atacante: e.fichas[0].id,
            blanco: g,
            reaccion: false,
            forma: FormaDeGolpe::principal(&Equipo::default()),
            resultado: ResultadoGolpe::Fallo,
        });
        e.vigilar(&mut Semilla(0)).unwrap();
        assert!(e.alarma);
        assert!(!e.guardia_tranquila());
    }

    #[test]
    fn mientras_se_infiltran_nadie_entra_en_alerta() {
        let mut e = rescate_infiltrado(3, 3, 0);
        assert!(e.infiltrandose());
        for _ in 0..3 {
            e.avanzar(&mut Semilla(2)).unwrap();
        }
        if !e.alarma {
            assert!(!e.en_alerta(true) && !e.en_alerta(false));
            let defensor = e.fichas.iter().find(|f| !f.aliado).unwrap();
            assert!(
                e.fichas
                    .iter()
                    .filter(|f| f.aliado)
                    .all(|f| !e.participante_observable_por(defensor, f))
            );
        }
    }

    /// Cuántos robos y rescates terminan sin alarma, con alarma después de
    /// tomar el objetivo o con alarma antes.
    fn resumen(crear: fn(u64) -> Encuentro, semillas: u64) -> BTreeMap<String, u32> {
        let mut r = BTreeMap::new();
        for s in 0..semillas {
            let mut e = crear(s);
            let cronica = jugar(&mut e, s, 400);
            let alarma = cronica.iter().position(|l| l.contains("ALARMA"));
            let tomado = cronica
                .iter()
                .position(|l| l.contains("libera") || l.contains("toma el botín"));
            let clave = format!(
                "{} · {:?}",
                match (alarma, tomado) {
                    (None, _) => "sin alarma",
                    (Some(_), None) => "alarma sin tomarlo",
                    (Some(a), Some(t)) if a < t => "alarma antes de tomarlo",
                    _ => "alarma después de tomarlo",
                },
                e.desenlace
            );
            *r.entry(clave).or_insert(0) += 1;
        }
        r
    }

    #[test]
    fn descubiertos_eligen_defenderse_ir_por_el_botin_o_retirarse() {
        // Con tres guardias, el centinela de la puerta principal los ve al
        // entrar.
        let mut e = robo_palacio(3, 3, 0);
        let mut azar = Semilla(0);
        for _ in 0..300 {
            if e.direccion
                .oportunidad
                .as_ref()
                .is_some_and(|o| o.situacion == Situacion::Descubiertos)
            {
                break;
            }
            if let Some(o) = e.direccion.oportunidad.clone() {
                e.elegir(o.por_defecto()).unwrap();
                continue;
            }
            e.avanzar(&mut azar).unwrap();
        }
        let o = e.direccion.oportunidad.clone().expect("los descubren");
        assert_eq!(
            o.opciones,
            vec![Opcion::Defenderse, Opcion::PorElObjetivo, Opcion::Retirarse]
        );
        let consignas = |opcion| {
            let mut c = e.clone();
            c.elegir(opcion).unwrap();
            let p = c.plan_activo(true).unwrap();
            (p.tipo, p.consignas.clone())
        };
        assert_eq!(consignas(Opcion::Defenderse), (TipoPlan::Resistir, vec![]));
        // En un robo, ir por el objetivo es ir por el botín.
        assert_eq!(
            consignas(Opcion::PorElObjetivo),
            (TipoPlan::PorElObjetivo, vec![])
        );
    }

    #[test]
    fn hacerse_fuertes_es_esperar_en_alerta_sin_explorar() {
        let mut e = robo_palacio(3, 3, 0);
        let o = hasta(&mut e, Situacion::Descubiertos, 0);
        assert!(o.opciones.contains(&Opcion::Defenderse));
        e.elegir(Opcion::Defenderse).unwrap();
        // Prepararse para pelear: en alerta aunque no vean a nadie, y
        // esperan en su lugar en vez de explorar.
        assert!(e.en_alerta(true));
        let plan = e.plan_activo(true).unwrap().clone();
        assert_eq!(e.tipo_generico(&plan), TipoComportamiento::Combatir);
        for f in e.fichas.iter().filter(|f| f.aliado && f.pelea()) {
            assert_eq!(e.papel_generico(&plan, f), Papel::Combatiente);
        }
    }

    /// Juega con un solo azar hasta que el plan ofrece `situacion`,
    /// respondiendo lo demás por defecto.
    fn hasta(e: &mut Encuentro, situacion: Situacion, semilla: u64) -> Oportunidad {
        let mut azar = Semilla(semilla);
        for _ in 0..300 {
            if let Some(o) = e.direccion.oportunidad.clone() {
                if o.situacion == situacion {
                    return o;
                }
                e.elegir(o.por_defecto()).unwrap();

                continue;
            }
            e.avanzar(&mut azar).unwrap();
        }
        panic!("no llega a {situacion:?}");
    }

    #[test]
    fn sin_paso_oculto_esperan_una_vuelta_y_el_jugador_decide() {
        // Con cuatro guardias en el palacio no hay cómo llegar al botín sin
        // ser visto: esperan una vuelta de la ronda, sin alarma, y deciden.
        let mut e = robo_palacio(3, 4, 1);
        let o = hasta(&mut e, Situacion::SinPasoOculto, 1);
        assert!(!e.alarma);
        assert_eq!(
            o.opciones,
            vec![Opcion::Cargar, Opcion::PorElObjetivo, Opcion::Retirarse]
        );
        let plan = e.plan_activo(true).unwrap();
        assert_eq!(plan.tipo, TipoPlan::Infiltrarse);
        assert!(plan.avance.quietos >= e.plazo_de_espera(plan));
        let elegido = |opcion| {
            let mut c = e.clone();
            c.elegir(opcion).unwrap();
            let p = c.plan_activo(true).unwrap();
            (p.tipo, p.consignas.clone())
        };
        // Formar línea y cargar: arrimarse sin ser vistos y cargar desde ahí.
        assert_eq!(
            elegido(Opcion::Cargar),
            (TipoPlan::Infiltrarse, vec![Consigna::Arrimarse])
        );
        // A la carrera: derecho al botín.
        assert_eq!(
            elegido(Opcion::PorElObjetivo),
            (TipoPlan::PorElObjetivo, vec![])
        );
        assert_eq!(elegido(Opcion::Retirarse).0, TipoPlan::Retirada);
        // Cada camino termina, y la línea que se arrima termina cargando.
        for opcion in [Opcion::Cargar, Opcion::PorElObjetivo, Opcion::Retirarse] {
            let mut c = e.clone();
            c.elegir(opcion).unwrap();
            jugar(&mut c, 0, 600);
            assert!(c.desenlace.is_some() && !c.bloqueado, "{opcion:?}");
            if opcion == Opcion::Cargar {
                assert!(
                    c.direccion
                        .planes
                        .iter()
                        .any(|p| p.tipo == TipoPlan::Asaltar)
                );
            }
        }
    }

    #[test]
    fn con_indisciplinados_esperan_mas_a_que_se_distraigan() {
        let mut e = robo_palacio(3, 4, 1);
        hasta(&mut e, Situacion::SinPasoOculto, 1);
        // Cuentan solo los vigías que vigilan el camino a la meta.
        let plan = e.plan_activo(true).unwrap().clone();
        assert!(!plan.avance.bloquean.is_empty());
        let vuelta = plan
            .avance
            .bloquean
            .iter()
            .filter_map(|id| e.vigias.get(id))
            .filter(|v| v.de_ronda())
            .map(|v| v.vuelta())
            .max()
            .unwrap_or(0);
        assert_eq!(e.plazo_de_espera(&plan), vuelta.max(4));
        for f in e.fichas.iter_mut().filter(|f| !f.aliado) {
            f.disciplinado = false;
        }
        assert_eq!(e.plazo_de_espera(&plan), (2 * vuelta).max(30));
    }

    #[test]
    fn liberado_con_la_alarma_se_hacen_fuertes_o_salen_corriendo() {
        let mut e = rescate_infiltrado(3, 4, 0);
        let j = e.indice_objetivo().unwrap();
        e.fichas[j].cautivo = false;
        e.alarma = true;
        let plan = e.plan_activo(true).unwrap().id;
        e.cambiar_plan(plan, TipoPlan::Salir, OrigenPlan::Inicial)
            .unwrap();
        e.ofrecer_oportunidad();
        let o = e
            .direccion
            .oportunidad
            .clone()
            .expect("pregunta al liberarlo");
        assert_eq!(o.situacion, Situacion::Liberado);
        assert_eq!(o.opciones, vec![Opcion::Defenderse, Opcion::SeguirSaliendo]);
        // Salir corriendo es lo que haría el plan; se pregunta una sola vez.
        assert_eq!(o.por_defecto(), Opcion::SeguirSaliendo);
        let mut corren = e.clone();
        corren.elegir(Opcion::SeguirSaliendo).unwrap();
        assert_eq!(corren.plan_activo(true).unwrap().tipo, TipoPlan::Salir);
        corren.ofrecer_oportunidad();
        assert!(
            corren
                .direccion
                .oportunidad
                .as_ref()
                .is_none_or(|o| o.situacion != Situacion::Liberado)
        );
        // Hacerse fuertes: resisten en el mejor lugar y salen cuando nadie
        // les cierra el camino.
        e.elegir(Opcion::Defenderse).unwrap();
        let p = e.plan_activo(true).unwrap();
        assert_eq!(p.tipo, TipoPlan::Resistir);
        assert_eq!(p.consignas, vec![Consigna::AbrirsePaso]);
        jugar(&mut e, 0, 600);
        assert!(e.desenlace.is_some() && !e.bloqueado);
    }

    #[test]
    fn el_robo_y_el_rescate_terminan_sin_bloquearse() {
        for s in 0..4 {
            for mut e in [robo_palacio(3, 3, s), rescate_infiltrado(3, 4, s)] {
                jugar(&mut e, s, 600);
                assert!(e.desenlace.is_some() && !e.bloqueado, "{s}");
            }
        }
    }

    #[test]
    fn los_ataques_tambien_entran_en_silencio_y_terminan() {
        for escenario in [
            RecetaDePrueba::Prueba(MapaPrueba::Palacio),
            RecetaDePrueba::Prueba(MapaPrueba::CAMPAMENTO),
        ] {
            for s in 0..3 {
                let m = super::super::combate::pruebas::mundo(3, 3, &[]);
                let g: Vec<_> = (0..3).map(actor).collect();
                let d: Vec<_> = (4..7).map(actor).collect();
                let mut e = Encuentro::fijo_matar(&m, &g, actor(3), &d, &mut Semilla(s), escenario)
                    .unwrap();
                assert!(e.infiltrandose());
                // El objetivo manda y toma el primer puesto.
                assert_eq!(e.lider(false), e.objetivo);
                jugar(&mut e, s, 600);
                assert!(e.desenlace.is_some() && !e.bloqueado, "{escenario:?} {s}");
            }
        }
    }

    /// Barrido de infiltraciones (contrato 15, 8.5): robo, robo con cinco
    /// guardias y rescate, con guardias disciplinados o no, eligiendo cargar,
    /// ir a la carrera o defenderse. Resume desenlaces y bloqueos.
    #[test]
    #[ignore = "diagnóstico: barrido de infiltraciones con y sin disciplina"]
    fn diagnostico_barrido_infiltraciones() {
        type Crear = fn(u64) -> Encuentro;
        let escenarios: [(&str, Crear); 3] = [
            ("robo", |s| robo_palacio(3, 3, s)),
            ("robo5", |s| robo_palacio(3, 5, s)),
            ("rescate", |s| rescate_infiltrado(3, 4, s)),
        ];
        for disciplina in [true, false] {
            let mut resumen: BTreeMap<String, u32> = BTreeMap::new();
            for (nombre, crear) in escenarios {
                for opcion in [Opcion::Cargar, Opcion::PorElObjetivo, Opcion::Defenderse] {
                    for s in 0..6 {
                        let mut e = crear(s);
                        for f in e.fichas.iter_mut().filter(|f| !f.aliado) {
                            f.disciplinado = disciplina;
                        }
                        let mut azar = Semilla(s ^ 0x9e37);
                        let (mut distracciones, mut sin_paso) = (0, false);
                        while e.pulso < 600 && e.desenlace.is_none() && !e.bloqueado {
                            if !e.direccion.decision_evacuacion.is_empty() {
                                e.responder_evacuacion(true).unwrap();
                                continue;
                            }
                            if let Some(o) = e.direccion.oportunidad.clone() {
                                sin_paso |= o.situacion == Situacion::SinPasoOculto;
                                let elegida = if o.opciones.contains(&opcion) {
                                    opcion
                                } else {
                                    o.por_defecto()
                                };
                                e.elegir(elegida).unwrap();
                                continue;
                            }
                            e.avanzar(&mut azar).unwrap();
                            distracciones += e
                                .sucesos
                                .iter()
                                .filter(|x| matches!(x, Suceso::Distraccion { .. }))
                                .count();
                        }
                        let fin = match (&e.desenlace, e.bloqueado) {
                            (_, true) => "BLOQUEO".to_owned(),
                            (Some(d), _) => format!("{d:?}"),
                            (None, _) => "NO TERMINA".to_owned(),
                        };
                        println!(
                            "disciplina={disciplina} {nombre} {opcion:?} s={s}: {fin} \
                             pulso={} sin_paso={sin_paso} distracciones={distracciones}",
                            e.pulso
                        );
                        *resumen.entry(format!("{nombre} {fin}")).or_default() += 1;
                    }
                }
            }
            println!("disciplina={disciplina}: {resumen:#?}");
        }
    }

    #[test]
    #[ignore = "diagnóstico: imprime cómo terminan las infiltraciones"]
    fn diagnostico_infiltraciones() {
        println!("robo: {:#?}", resumen(|s| robo_palacio(3, 3, s), 20));
        println!(
            "rescate: {:#?}",
            resumen(|s| rescate_infiltrado(3, 4, s), 20)
        );
        for s in 0..2 {
            let mut e = robo_palacio(3, 3, s);
            println!("robo {s}: {:#?}", jugar(&mut e, s, 400));
            let mut e = rescate_infiltrado(3, 4, s);
            println!("rescate {s}: {:#?}", jugar(&mut e, s, 400));
        }
    }
}

#[cfg(test)]
mod dibujo {
    use super::super::combate::pruebas::{Semilla, rescate_infiltrado};
    use super::pruebas::robo_palacio;
    use super::*;

    /// Tablero en texto: muros, conos, guardias (con su mirada) y el grupo.
    fn dibujar(e: &Encuentro) -> String {
        let conos = e.casillas_vigiladas(|_| true);
        let mut s = String::new();
        for y in 0..e.alto {
            for x in 0..e.ancho {
                let p = Posicion { x, y, z: 1 };
                let ficha = e.fichas.iter().find(|f| f.posicion == p && !f.salio);
                let c = if let Some(f) = ficha {
                    if f.aliado {
                        if f.cautivo {
                            '@'
                        } else {
                            (b'0' + f.id.0 as u8) as char
                        }
                    } else {
                        match e.vigia(f.id).map(|v| v.mirada) {
                            Some((0, -1)) => '^',
                            Some((0, 1)) => 'v',
                            Some((-1, 0)) => '<',
                            Some((1, 0)) => '>',
                            Some(_) => 'X',
                            None => 'E',
                        }
                    }
                } else if e
                    .botin
                    .as_ref()
                    .is_some_and(|b| b.posicion == p && b.portador.is_none())
                {
                    '$'
                } else if e.puerta_cerrada_en(p).is_some() {
                    '+'
                } else if !e.suelo(p) {
                    '#'
                } else if conos.contains(&p) {
                    '.'
                } else {
                    ' '
                };
                s.push(c);
            }
            s.push('\n');
        }
        s
    }

    #[test]
    #[ignore = "diagnóstico: dibuja una infiltración pulso a pulso"]
    fn diagnostico_dibujar_infiltracion() {
        let semilla: u64 = std::env::var("SEMILLA")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        let rescate = std::env::var("RESCATE").is_ok();
        let mut e = if rescate {
            rescate_infiltrado(3, 4, semilla)
        } else {
            robo_palacio(3, 3, semilla)
        };
        let mut azar = Semilla(semilla ^ 0x9e37);
        for _ in 0..80 {
            println!(
                "pulso {} {:?}\n{}",
                e.pulso,
                e.sucesos
                    .iter()
                    .filter(|s| !matches!(s, Suceso::Paso { .. }))
                    .collect::<Vec<_>>(),
                dibujar(&e)
            );
            if e.alarma || e.desenlace.is_some() {
                break;
            }
            e.avanzar(&mut azar).unwrap();
        }
    }
}

#[cfg(test)]
mod medicion {
    use super::super::combate::pruebas::Semilla;
    use super::pruebas::robo_palacio;
    #[test]
    #[ignore = "diagnóstico: mide el tiempo por pulso"]
    fn diagnostico_tiempo_por_pulso() {
        let mut e = robo_palacio(3, 3, 0);
        let mut azar = Semilla(7);
        for _ in 0..60 {
            let t = std::time::Instant::now();
            let infiltrados = e.infiltrandose();
            e.avanzar(&mut azar).unwrap();
            println!(
                "pulso {} {} {:?}",
                e.pulso,
                if infiltrados { "sigilo" } else { "combate" },
                t.elapsed()
            );
            if e.desenlace.is_some() {
                break;
            }
        }
    }
}
