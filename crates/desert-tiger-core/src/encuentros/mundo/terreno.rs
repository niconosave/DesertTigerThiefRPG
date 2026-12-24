//! El trait `Terreno` y las reglas de movimiento (contrato 16, 4.1.4). Las
//! reglas son funciones genéricas: el mundo real y, desde la etapa 2, las
//! perspectivas solo responden las preguntas del trait.
use super::super::{
    Celda, ConexionLocal, Ficha, IdElementoLocal, IdFicha, ImpedimentoOcupacion, Posicion,
    distancia,
};
use super::Dimensiones;

/// Lo que las reglas de movimiento necesitan saber del mundo. Ninguna
/// implementación redefine las reglas.
pub(crate) trait Terreno {
    fn dimensiones(&self) -> Dimensiones;
    /// `None` fuera de límites.
    fn celda(&self, p: Posicion) -> Option<Celda>;
    fn obstaculo_en(&self, p: Posicion) -> Option<IdElementoLocal>;
    fn puerta_cerrada_en(&self, p: Posicion) -> Option<IdElementoLocal>;
    /// Conexiones cuyo recorrido pasa por `p`, en el orden de
    /// `contexto.conexiones`, con la primera posición de `p` en el recorrido.
    fn conexiones_en(&self, p: Posicion) -> impl Iterator<Item = (&ConexionLocal, usize)>;
}

/// Hasta 16 vecinas (8 en el plano y 8 verticales) sin reservar memoria. Se
/// lee como `&[Posicion]`.
#[derive(Clone, Copy)]
pub(crate) struct Vecinos {
    largo: u8,
    datos: [Posicion; 16],
}

impl Vecinos {
    const VACIO: Posicion = Posicion { x: 0, y: 0, z: 0 };

    pub(crate) fn nuevo() -> Self {
        Self {
            largo: 0,
            datos: [Self::VACIO; 16],
        }
    }

    pub(crate) fn agregar(&mut self, p: Posicion) {
        self.datos[usize::from(self.largo)] = p;
        self.largo += 1;
    }

    fn retener(mut self, mut f: impl FnMut(Posicion) -> bool) -> Self {
        let mut r = Self::nuevo();
        for p in &self.datos[..usize::from(self.largo)] {
            if f(*p) {
                r.agregar(*p);
            }
        }
        self.largo = 0;
        r
    }
}

impl std::ops::Deref for Vecinos {
    type Target = [Posicion];
    fn deref(&self) -> &[Posicion] {
        &self.datos[..usize::from(self.largo)]
    }
}

impl IntoIterator for Vecinos {
    type Item = Posicion;
    type IntoIter = std::iter::Take<std::array::IntoIter<Posicion, 16>>;
    fn into_iter(self) -> Self::IntoIter {
        self.datos.into_iter().take(usize::from(self.largo))
    }
}

impl std::fmt::Debug for Vecinos {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

pub(crate) fn suelo(t: &impl Terreno, p: Posicion) -> bool {
    p.z > 0
        && matches!(
            t.celda(Posicion { z: p.z - 1, ..p }),
            Some(Celda::Suelo | Celda::Muro | Celda::Solido(_))
        )
        // Con agua hasta la cintura se camina; si tapa la cabeza, no.
        && matches!(t.celda(p), Some(Celda::Aire | Celda::Agua(_)))
        && t.celda(Posicion { z: p.z + 1, ..p }) == Some(Celda::Aire)
}

pub(crate) fn obstaculo_en_perfil(t: &impl Terreno, p: Posicion) -> Option<IdElementoLocal> {
    t.obstaculo_en(p).or_else(|| {
        t.obstaculo_en(Posicion {
            z: p.z.saturating_add(1),
            ..p
        })
    })
}

/// Dos casillas en contacto: vecinas en el mismo nivel (en diagonal, sin
/// cortar esquinas) o unidas por un paso de escalera: en una escalera se
/// pelea de un escalón al otro.
pub(crate) fn contacto(t: &impl Terreno, a: Posicion, b: Posicion) -> bool {
    if a.z != b.z {
        return transicion_vertical(t, a, b);
    }
    if distancia(a, b) != 1 {
        return false;
    }
    if a.x != b.x && a.y != b.y {
        [Posicion { y: b.y, ..a }, Posicion { x: b.x, ..a }]
            .into_iter()
            .all(|p| {
                suelo(t, p)
                    && obstaculo_en_perfil(t, p).is_none()
                    && t.puerta_cerrada_en(p).is_none()
            })
    } else {
        true
    }
}

/// Si un golpe de lanza pasa por la casilla `p` (contrato 18, §5): ni pared
/// ni sólido en ella ni en la de arriba, ni obstáculo, ni puerta cerrada. Una
/// persona no lo corta.
pub(crate) fn deja_pasar_golpe(t: &impl Terreno, p: Posicion) -> bool {
    let arriba = Posicion {
        z: p.z.saturating_add(1),
        ..p
    };
    [p, arriba]
        .into_iter()
        .all(|c| !matches!(t.celda(c), Some(Celda::Muro | Celda::Solido(_)) | None))
        && obstaculo_en_perfil(t, p).is_none()
        && t.puerta_cerrada_en(p).is_none()
}

/// Las casillas del medio de un golpe de `a` a `b` a dos, sin repetir: en
/// cada eje, la del centro si la diferencia es 2, o las dos puntas si es 1.
/// Así no rodea una pared por una diagonal. Recto o en diagonal es una
/// casilla; en los otros ángulos, dos (contrato 18, §6.3).
fn medio(a: Posicion, b: Posicion) -> impl Iterator<Item = Posicion> {
    let eje = |p: u16, q: u16| -> ([u16; 2], usize) {
        match p.abs_diff(q) {
            2 => ([p.midpoint(q); 2], 1),
            1 => ([p, q], 2),
            _ => ([p; 2], 1),
        }
    };
    let (xs, nx) = eje(a.x, b.x);
    let (ys, ny) = eje(a.y, b.y);
    xs.into_iter().take(nx).flat_map(move |x| {
        ys.into_iter()
            .take(ny)
            .map(move |y| Posicion { x, y, z: a.z })
    })
}

/// Un golpe a dos casillas en el mismo nivel: ninguna casilla del medio corta
/// el golpe (`deja_pasar_golpe`).
pub(crate) fn alcance_dos(t: &impl Terreno, a: Posicion, b: Posicion) -> bool {
    a.z == b.z && distancia(a, b) == 2 && medio(a, b).all(|m| deja_pasar_golpe(t, m))
}

/// Los 16 desplazamientos del anillo a dos, en orden de `y` y después de `x`.
const ANILLO: [(i16, i16); 16] = [
    (-2, -2),
    (-1, -2),
    (0, -2),
    (1, -2),
    (2, -2),
    (-2, -1),
    (2, -1),
    (-2, 0),
    (2, 0),
    (-2, 1),
    (2, 1),
    (-2, 2),
    (-1, 2),
    (0, 2),
    (1, 2),
    (2, 2),
];

/// Las casillas con suelo del anillo a dos de `p` a las que llega un golpe
/// de lanza, en orden de `y` y después de `x`. `pasa` responde
/// `deja_pasar_golpe`: el esqueleto de la postura le pasa sus marcas para no
/// repetir preguntas.
pub(crate) fn a_dos_con(
    t: &impl Terreno,
    p: Posicion,
    mut pasa: impl FnMut(Posicion) -> bool,
    con_suelo: impl Fn(Posicion) -> bool,
) -> Vecinos {
    let d = t.dimensiones();
    let mut v = Vecinos::nuevo();
    for (dx, dy) in ANILLO {
        let (Some(x), Some(y)) = (p.x.checked_add_signed(dx), p.y.checked_add_signed(dy)) else {
            continue;
        };
        if x >= d.ancho || y >= d.alto {
            continue;
        }
        let q = Posicion { x, y, z: p.z };
        if con_suelo(q) && medio(p, q).all(&mut pasa) {
            v.agregar(q);
        }
    }
    v
}

/// La regla sin caché de `a_dos_con`.
pub(crate) fn a_dos(t: &impl Terreno, p: Posicion) -> Vecinos {
    a_dos_con(t, p, |m| deja_pasar_golpe(t, m), |q| suelo(t, q))
}

pub(crate) fn transicion_vertical(t: &impl Terreno, a: Posicion, b: Posicion) -> bool {
    let inferior = if a.z < b.z { a } else { b };
    a.z.abs_diff(b.z) == 1
        && u32::from(a.x.abs_diff(b.x)) + u32::from(a.y.abs_diff(b.y)) == 1
        && suelo(t, a)
        && suelo(t, b)
        && t.celda(Posicion {
            z: inferior.z + 2,
            ..inferior
        }) == Some(Celda::Aire)
}

/// Orden de salida (contrato 16, 2.5): dy de −1 a 1, dx de −1 a 1, y después
/// los pasos verticales en el orden de las conexiones, sin repetir.
pub(crate) fn vecinos(t: &impl Terreno, p: Posicion) -> Vecinos {
    crate::perfil::contar("vecinos");
    let d = t.dimensiones();
    let mut r = Vecinos::nuevo();
    for dy in -1i32..=1 {
        for dx in -1i32..=1 {
            if dx == 0 && dy == 0 {
                continue;
            }
            let x = i32::from(p.x) + dx;
            let y = i32::from(p.y) + dy;
            if x < 0 || y < 0 || x >= i32::from(d.ancho) || y >= i32::from(d.alto) {
                continue;
            }
            let q = Posicion {
                z: p.z,
                x: x as u16,
                y: y as u16,
            };
            if suelo(t, q) && obstaculo_en_perfil(t, q).is_none() && contacto(t, p, q) {
                r.agregar(q);
            }
        }
    }
    for (conexion, k) in t.conexiones_en(p) {
        for q in [
            k.checked_sub(1),
            (k + 1 < conexion.recorrido.len()).then_some(k + 1),
        ]
        .into_iter()
        .flatten()
        .map(|j| conexion.recorrido[j])
        {
            if transicion_vertical(t, p, q)
                && obstaculo_en_perfil(t, q).is_none()
                && !r.contains(&q)
            {
                r.agregar(q);
            }
        }
    }
    r
}

/// Vecinas en contacto: desde ellas se golpea o se recoge, también de un
/// escalón al otro.
pub(crate) fn contactos(t: &impl Terreno, p: Posicion) -> Vecinos {
    vecinos(t, p).retener(|q| contacto(t, p, q))
}

/// Cómo se da un paso hacia una vecina (contrato 16, 4.6.4): libre, o
/// abriendo una puerta cerrada y pasando. Toda búsqueda cobra el paso con
/// `pulsos`: ninguna trata la puerta como pared ni como un paso común.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ClasePaso {
    Libre,
    Puerta(IdElementoLocal),
}

impl ClasePaso {
    /// Pulsos que cuesta el paso: abrir la puerta es un pulso y pasar, otro.
    pub(crate) fn pulsos(self) -> u8 {
        match self {
            ClasePaso::Libre => 1,
            ClasePaso::Puerta(_) => 2,
        }
    }
}

pub(crate) fn clase_paso(t: &impl Terreno, q: Posicion) -> ClasePaso {
    t.puerta_cerrada_en(q)
        .map_or(ClasePaso::Libre, ClasePaso::Puerta)
}

/// Las vecinas con los pulsos que cuesta llegar a cada una.
pub(crate) fn pasos(t: &impl Terreno, p: Posicion) -> Pasos {
    let mut r = Pasos::nuevo();
    for q in vecinos(t, p) {
        r.agregar(q, clase_paso(t, q).pulsos());
    }
    r
}

/// Como `transitable`, contando abiertas las puertas cerradas: donde se puede
/// parar un actor después de abrir.
pub(crate) fn transitable_abriendo(t: &impl Terreno, p: Posicion) -> bool {
    t.celda(p).is_some() && suelo(t, p) && obstaculo_en_perfil(t, p).is_none()
}

/// Hasta 16 vecinas con los pulsos del paso, sin reservar memoria.
#[derive(Clone, Copy)]
pub(crate) struct Pasos {
    largo: u8,
    datos: [(Posicion, u8); 16],
}

impl Pasos {
    pub(crate) fn nuevo() -> Self {
        Self {
            largo: 0,
            datos: [(Vecinos::VACIO, 0); 16],
        }
    }
    pub(crate) fn agregar(&mut self, p: Posicion, pulsos: u8) {
        self.datos[usize::from(self.largo)] = (p, pulsos);
        self.largo += 1;
    }
}

impl std::ops::Deref for Pasos {
    type Target = [(Posicion, u8)];
    fn deref(&self) -> &[(Posicion, u8)] {
        &self.datos[..usize::from(self.largo)]
    }
}

pub(crate) fn vecinos_caminables(t: &impl Terreno, p: Posicion) -> Vecinos {
    vecinos(t, p).retener(|q| t.puerta_cerrada_en(q).is_none())
}

/// Casilla donde un actor puede pararse, sin contar a otros actores.
pub(crate) fn transitable(t: &impl Terreno, p: Posicion) -> bool {
    t.celda(p).is_some()
        && suelo(t, p)
        && obstaculo_en_perfil(t, p).is_none()
        && t.puerta_cerrada_en(p).is_none()
        && t.puerta_cerrada_en(Posicion { z: p.z + 1, ..p }).is_none()
}

/// Si un actor puede pararse en `p`, con las fichas que ve quien pregunta.
pub(crate) fn puede_ocupar(
    t: &impl Terreno,
    fichas: &[Ficha],
    p: Posicion,
    excluir: Option<IdFicha>,
) -> Result<(), ImpedimentoOcupacion> {
    if t.celda(p).is_none() {
        return Err(ImpedimentoOcupacion::FueraDeLimites);
    }
    if !suelo(t, p) {
        return Err(ImpedimentoOcupacion::SinApoyoOAltura);
    }
    if let Some(id) = obstaculo_en_perfil(t, p) {
        return Err(ImpedimentoOcupacion::Obstaculo(id));
    }
    if let Some(id) = t
        .puerta_cerrada_en(p)
        .or_else(|| t.puerta_cerrada_en(Posicion { z: p.z + 1, ..p }))
    {
        return Err(ImpedimentoOcupacion::PuertaCerrada(id));
    }
    if let Some(f) = fichas.iter().find(|f| {
        Some(f.id) != excluir
            && f.puede_actuar()
            && f.posicion.x == p.x
            && f.posicion.y == p.y
            && f.posicion.z.abs_diff(p.z) < 2
    }) {
        return Err(ImpedimentoOcupacion::Ficha(f.id));
    }
    Ok(())
}
