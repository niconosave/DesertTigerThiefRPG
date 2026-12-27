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
    /// Hay una ventana en la casilla: se pasa por ella sin tirada
    /// (contrato 20, §5.2).
    fn ventana_en(&self, _p: Posicion) -> bool {
        false
    }
    /// La puerta cerrada de la casilla tiene la llave echada para quien
    /// mira: el grupo, que no tiene la llave. Los del lugar la abren como
    /// cualquiera (diseño de las puertas de calle, §3.4).
    fn con_llave_en(&self, _p: Posicion) -> bool {
        false
    }

    // Marcas por casilla (contrato 19, paso 3): por defecto, la regla; la
    // tabla del grafo contesta con lo que calculó una vez.
    fn es_suelo(&self, p: Posicion) -> bool
    where
        Self: Sized,
    {
        suelo_regla(self, p)
    }
    fn es_pared(&self, p: Posicion) -> bool
    where
        Self: Sized,
    {
        en_pared_regla(self, p)
    }
    fn es_superficie(&self, p: Posicion) -> bool
    where
        Self: Sized,
    {
        en_superficie_regla(self, p)
    }
    fn es_apoyado_transitable(&self, p: Posicion) -> bool
    where
        Self: Sized,
    {
        apoyado_transitable_regla(self, p)
    }
    fn es_libre_perfil(&self, p: Posicion) -> bool
    where
        Self: Sized,
    {
        celda_libre_perfil_regla(self, p)
    }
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
    t.es_suelo(p)
}

/// La regla de `suelo`, sin marcas guardadas: la respuesta por defecto de
/// `Terreno::es_suelo`.
pub(crate) fn suelo_regla(t: &impl Terreno, p: Posicion) -> bool {
    p.z > 0
        && matches!(
            t.celda(Posicion { z: p.z - 1, ..p }),
            Some(Celda::Suelo | Celda::Muro | Celda::Solido(_))
        )
        // Con agua hasta la cintura se camina; si tapa la cabeza, no.
        && matches!(t.celda(p), Some(Celda::Aire | Celda::Agua(_)))
        && t.celda(Posicion { z: p.z + 1, ..p }) == Some(Celda::Aire)
}

/// Celda vecina sólida que sirve de pared para trepar: muro o sólido.
fn es_pared_celda(c: Option<Celda>) -> bool {
    matches!(c, Some(Celda::Muro | Celda::Solido(_)))
}

/// De donde se agarra quien trepa: un muro o un sólido, o el piso que está
/// sobre ellos, como el borde de un techo. Así se trepa hasta arriba de un
/// piso (contrato 20, §11.8). El piso de adentro, con aire abajo, no.
fn agarrable(t: &impl Terreno, q: Posicion) -> bool {
    match t.celda(q) {
        Some(Celda::Muro | Celda::Solido(_)) => true,
        Some(Celda::Suelo) => q.z > 0 && es_pared_celda(t.celda(Posicion { z: q.z - 1, ..q })),
        _ => false,
    }
}

fn continuo_bajo_pared(c: Option<Celda>) -> bool {
    matches!(c, Some(Celda::Muro | Celda::Solido(_) | Celda::Suelo))
}

/// La columna de pared que sostiene `p` a su altura, si hay una vecina.
fn pared_que_sostiene(t: &impl Terreno, p: Posicion) -> Option<Posicion> {
    if p.z == 0 || t.celda(p) != Some(Celda::Aire) {
        return None;
    }
    for dy in -1i32..=1 {
        for dx in -1i32..=1 {
            if dx == 0 && dy == 0 {
                continue;
            }
            let q = Posicion {
                x: (i32::from(p.x) + dx) as u16,
                y: (i32::from(p.y) + dy) as u16,
                z: p.z,
            };
            if agarrable(t, q) && continuo_bajo_pared(t.celda(Posicion { z: p.z - 1, ..q })) {
                return Some(q);
            }
        }
    }
    None
}

/// Pegado a una pared trepable, con el perfil libre para el cuerpo.
pub(crate) fn en_pared(t: &impl Terreno, p: Posicion) -> bool {
    t.es_pared(p)
}

/// La regla de `en_pared`, sin marcas guardadas: la respuesta por defecto de
/// `Terreno::es_pared`.
pub(crate) fn en_pared_regla(t: &impl Terreno, p: Posicion) -> bool {
    p.z > 0
        && t.celda(Posicion { z: p.z + 1, ..p }) == Some(Celda::Aire)
        && pared_que_sostiene(t, p).is_some()
        && obstaculo_en_perfil(t, p).is_none()
        && t.puerta_cerrada_en(p).is_none()
        && t.puerta_cerrada_en(Posicion { z: p.z + 1, ..p }).is_none()
}

/// Superficie de agua: la última celda de agua de la columna, con aire encima
/// y el perfil libre para el cuerpo. No es suelo firme ni agua vadeable.
pub(crate) fn en_superficie(t: &impl Terreno, p: Posicion) -> bool {
    t.es_superficie(p)
}

/// La regla de `en_superficie`, sin marcas guardadas: la respuesta por defecto de
/// `Terreno::es_superficie`.
pub(crate) fn en_superficie_regla(t: &impl Terreno, p: Posicion) -> bool {
    p.z > 0
        && matches!(t.celda(p), Some(Celda::Agua(_)))
        && t.celda(Posicion { z: p.z + 1, ..p }) == Some(Celda::Aire)
        && obstaculo_en_perfil(t, p).is_none()
        && t.puerta_cerrada_en(p).is_none()
        && t.puerta_cerrada_en(Posicion { z: p.z + 1, ..p }).is_none()
}

/// Donde una ficha puede estar durante una travesía: suelo firme o pared.
pub(crate) fn apoyado(t: &impl Terreno, p: Posicion) -> bool {
    suelo(t, p) || en_pared(t, p) || en_superficie(t, p)
}

/// Como `transitable`, pero sobre posiciones apoyadas (suelo o pared).
pub(crate) fn apoyado_transitable(t: &impl Terreno, p: Posicion) -> bool {
    t.es_apoyado_transitable(p)
}

/// La regla de `apoyado_transitable`, sin marcas guardadas: la respuesta por defecto de
/// `Terreno::es_apoyado_transitable`.
pub(crate) fn apoyado_transitable_regla(t: &impl Terreno, p: Posicion) -> bool {
    t.celda(p).is_some()
        && apoyado(t, p)
        && obstaculo_en_perfil(t, p).is_none()
        && t.puerta_cerrada_en(p).is_none()
        && t.puerta_cerrada_en(Posicion { z: p.z + 1, ..p }).is_none()
}

/// Entrada, recorrido o salida de agua. El desnivel de la orilla forma parte
/// de la transición; no es una escalera ni un paso caminable.
pub(crate) fn transicion_nado(t: &impl Terreno, a: Posicion, b: Posicion) -> bool {
    if distancia(a, b) != 1 || (!en_superficie(t, a) && !en_superficie(t, b)) {
        return false;
    }
    if !apoyado_transitable(t, a) || !apoyado_transitable(t, b) {
        return false;
    }
    esquinas_libres(t, a, b)
}

/// Vecinas de una posición de agua, incluyendo la entrada desde la orilla y
/// la salida a ella. El movimiento conserva las ocho direcciones horizontales.
pub(crate) fn nadadas(t: &impl Terreno, p: Posicion) -> Vecinos {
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
            for dz in -1i32..=1 {
                let z = i32::from(p.z) + dz;
                if z < 1 || z >= i32::from(d.altura) {
                    continue;
                }
                let q = Posicion {
                    x: x as u16,
                    y: y as u16,
                    z: z as u16,
                };
                if transicion_nado(t, p, q) {
                    r.agregar(q);
                }
            }
        }
    }
    r
}

fn celda_libre_perfil(t: &impl Terreno, p: Posicion) -> bool {
    t.es_libre_perfil(p)
}

/// La regla de `celda_libre_perfil`, sin marcas guardadas: la respuesta por defecto de
/// `Terreno::es_libre_perfil`.
pub(crate) fn celda_libre_perfil_regla(t: &impl Terreno, p: Posicion) -> bool {
    matches!(t.celda(p), Some(Celda::Aire | Celda::Agua(_)))
        && obstaculo_en_perfil(t, p).is_none()
        && t.puerta_cerrada_en(p).is_none()
        && t.puerta_cerrada_en(Posicion { z: p.z + 1, ..p }).is_none()
}

/// Esquinas que una diagonal no puede cortar: toda casilla intermedia al
/// cambiar uno o dos ejes XY debe estar libre en el perfil de origen y destino.
fn esquinas_libres(t: &impl Terreno, a: Posicion, b: Posicion) -> bool {
    let dx = i32::from(b.x) - i32::from(a.x);
    let dy = i32::from(b.y) - i32::from(a.y);
    if dx != 0 && dy != 0 {
        for z in [a.z, b.z] {
            let p1 = Posicion {
                x: (i32::from(a.x) + dx) as u16,
                y: a.y,
                z,
            };
            let p2 = Posicion {
                x: a.x,
                y: (i32::from(a.y) + dy) as u16,
                z,
            };
            if !celda_libre_perfil(t, p1) || !celda_libre_perfil(t, p2) {
                return false;
            }
        }
    }
    true
}

fn columna_pared_bajo(t: &impl Terreno, b: Posicion) -> Option<(u16, u16)> {
    if let Some(q) = pared_que_sostiene(t, b) {
        return Some((q.x, q.y));
    }
    if b.z > 0 && suelo(t, b) && agarrable(t, Posicion { z: b.z - 1, ..b }) {
        return Some((b.x, b.y));
    }
    None
}

/// Un nivel hacia arriba pegado a la pared, o el paso final a su parte
/// superior. La diagonal cuenta como un paso, igual que la recta.
pub(crate) fn transicion_trepa(t: &impl Terreno, a: Posicion, b: Posicion) -> bool {
    if b.z != a.z + 1 || distancia(a, b) > 1 {
        return false;
    }
    if !apoyado_transitable(t, a) || !apoyado_transitable(t, b) {
        return false;
    }
    let Some((wx, wy)) = columna_pared_bajo(t, b) else {
        return false;
    };
    // La misma columna de pared tiene que existir a la altura de origen
    // (o ser el suelo en la base), para no trepar de una pared a otra suelta.
    if !continuo_bajo_pared(t.celda(Posicion {
        x: wx,
        y: wy,
        z: a.z,
    })) {
        return false;
    }
    esquinas_libres(t, a, b)
}

/// Vecinas a las que se trepa un nivel desde `p`, y desde las que se baja
/// un nivel pegado a la misma pared (el reverso de una trepada).
pub(crate) fn trepadas(t: &impl Terreno, p: Posicion) -> Vecinos {
    let mut r = Vecinos::nuevo();
    for dy in -1i32..=1 {
        for dx in -1i32..=1 {
            let arriba = Posicion {
                x: (i32::from(p.x) + dx) as u16,
                y: (i32::from(p.y) + dy) as u16,
                z: p.z + 1,
            };
            if transicion_trepa(t, p, arriba) {
                r.agregar(arriba);
            }
            if p.z > 0 {
                let abajo = Posicion {
                    z: p.z - 1,
                    ..arriba
                };
                if transicion_trepa(t, abajo, p) {
                    r.agregar(abajo);
                }
            }
        }
    }
    r
}

/// Un salto de `a` a `b` (contrato 17 §6.5): recta en una de las ocho
/// direcciones horizontales, distancia total 2 a 5, `dz` de a lo sumo un
/// nivel, y puerta de hueco: caminar no puede recorrer la trayectoria porque
/// alguna casilla intermedia no es suelo caminable. Las intermedias van a la
/// altura de `a` y tienen que estar libres en el perfil.
pub(crate) fn transicion_salto(t: &impl Terreno, a: Posicion, b: Posicion) -> bool {
    let dx = i32::from(b.x) - i32::from(a.x);
    let dy = i32::from(b.y) - i32::from(a.y);
    let dz = i32::from(b.z) - i32::from(a.z);
    let dist = dx.abs().max(dy.abs());
    if !(2..=5).contains(&dist) || dz.abs() > 1 {
        return false;
    }
    if dx != 0 && dy != 0 && dx.abs() != dy.abs() {
        return false;
    }
    // Se salta hacia el agua, no desde el agua (contrato 17 §6.5.4).
    if en_superficie(t, a) || !apoyado_transitable(t, a) || !apoyado_transitable(t, b) {
        return false;
    }
    let sx = dx.signum();
    let sy = dy.signum();
    let mut hay_hueco = false;
    for i in 1..dist {
        let p = Posicion {
            x: (i32::from(a.x) + sx * i) as u16,
            y: (i32::from(a.y) + sy * i) as u16,
            z: a.z,
        };
        if !celda_libre_perfil(t, p) {
            return false;
        }
        if !suelo(t, p) {
            hay_hueco = true;
        }
    }
    hay_hueco
}

/// Pasar por una ventana (contrato 20, §11.6): `a` y `b` a la misma altura y
/// a dos casillas en línea recta, la ventana en medio, las dos casillas
/// donde se puede estar y al menos una con piso.
pub(crate) fn transicion_ventana(t: &impl Terreno, a: Posicion, b: Posicion) -> bool {
    if a.z != b.z {
        return false;
    }
    let dx = i32::from(b.x) - i32::from(a.x);
    let dy = i32::from(b.y) - i32::from(a.y);
    if !((dx.abs() == 2 && dy == 0) || (dy.abs() == 2 && dx == 0)) {
        return false;
    }
    let medio = Posicion {
        x: (i32::from(a.x) + dx / 2) as u16,
        y: (i32::from(a.y) + dy / 2) as u16,
        z: a.z,
    };
    t.ventana_en(medio)
        && apoyado_transitable(t, a)
        && apoyado_transitable(t, b)
        && (suelo(t, a) || suelo(t, b))
}

/// Las ventanas que se pueden pasar desde `p`, en las cuatro direcciones.
pub(crate) fn ventanas(t: &impl Terreno, p: Posicion) -> Vecinos {
    let mut r = Vecinos::nuevo();
    let d = t.dimensiones();
    for (dx, dy) in [(2i32, 0i32), (-2, 0), (0, 2), (0, -2)] {
        let (x, y) = (i32::from(p.x) + dx, i32::from(p.y) + dy);
        if x < 0 || y < 0 || x >= i32::from(d.ancho) || y >= i32::from(d.alto) {
            continue;
        }
        let q = Posicion {
            x: x as u16,
            y: y as u16,
            z: p.z,
        };
        if transicion_ventana(t, p, q) {
            r.agregar(q);
        }
    }
    r
}

/// Destinos de salto desde `p` (hasta 8 direcciones × 4 distancias × 3
/// alturas), solo los que pasan la puerta de hueco.
pub(crate) fn saltos(t: &impl Terreno, p: Posicion) -> Vec<Posicion> {
    destinos_de_salto(t.dimensiones(), p)
        .filter(|&q| transicion_salto(t, p, q))
        .collect()
}

/// Las casillas adonde podría llegar un salto desde `p`, dentro del mapa y
/// en el orden de `saltos`, sin mirar la regla.
pub(crate) fn destinos_de_salto(d: Dimensiones, p: Posicion) -> impl Iterator<Item = Posicion> {
    [-1i32, 0, 1]
        .into_iter()
        .flat_map(|dy| [-1i32, 0, 1].into_iter().map(move |dx| (dx, dy)))
        .filter(|&(dx, dy)| dx != 0 || dy != 0)
        .flat_map(|(dx, dy)| (2..=5i32).map(move |k| (dx, dy, k)))
        .flat_map(|(dx, dy, k)| (-1i32..=1).map(move |dz| (dx, dy, k, dz)))
        .filter_map(move |(dx, dy, k, dz)| {
            let x = i32::from(p.x) + dx * k;
            let y = i32::from(p.y) + dy * k;
            let z = i32::from(p.z) + dz;
            (x >= 0
                && y >= 0
                && z >= 0
                && x < i32::from(d.ancho)
                && y < i32::from(d.alto)
                && z < i32::from(d.altura))
            .then(|| Posicion {
                x: x as u16,
                y: y as u16,
                z: z as u16,
            })
        })
}

/// Si el par `a`→`b` es una arista de trepada en cualquier sentido (subir o
/// bajar pegado a la pared), sin contar las vecinas caminables. La usan el
/// reparto para convertir el primer paso y el resolver para clasificarla.
pub(crate) fn es_trepa(t: &impl Terreno, a: Posicion, b: Posicion) -> bool {
    !vecinos(t, a).iter().any(|q| *q == b)
        && (transicion_trepa(t, a, b)
            || (b.z.checked_add(1) == Some(a.z) && transicion_trepa(t, b, a)))
}

pub(crate) fn es_nado(t: &impl Terreno, a: Posicion, b: Posicion) -> bool {
    !vecinos(t, a).iter().any(|q| *q == b) && transicion_nado(t, a, b)
}

/// El cubo de golpe: Chebyshev en los tres ejes hasta el alcance, sin cortar
/// esquinas. No es el contacto que usan recoger/abrir/apoyar/percibir.
pub(crate) fn a_alcance_golpe(t: &impl Terreno, a: Posicion, b: Posicion, alcance: u8) -> bool {
    let dx = a.x.abs_diff(b.x);
    let dy = a.y.abs_diff(b.y);
    let dz = a.z.abs_diff(b.z);
    if dx > alcance as u16 || dy > alcance as u16 || dz > alcance as u16 {
        return false;
    }
    // Sin cortar esquinas: toda casilla intermedia de cada eje que la recta
    // cruza tiene que estar libre en el perfil (aire/agua, sin obstáculo ni
    // puerta cerrada). Para alcance 1 son las esquinas de la diagonal.
    let pasos_x = i32::from(dx);
    let pasos_y = i32::from(dy);
    let pasos_z = i32::from(dz);
    let sx = (i32::from(b.x) - i32::from(a.x)).signum();
    let sy = (i32::from(b.y) - i32::from(a.y)).signum();
    let sz = (i32::from(b.z) - i32::from(a.z)).signum();
    for ix in 0..=pasos_x {
        for iy in 0..=pasos_y {
            for iz in 0..=pasos_z {
                if (ix == 0 && iy == 0 && iz == 0)
                    || (ix == pasos_x && iy == pasos_y && iz == pasos_z)
                {
                    continue;
                }
                let p = Posicion {
                    x: (i32::from(a.x) + sx * ix) as u16,
                    y: (i32::from(a.y) + sy * iy) as u16,
                    z: (i32::from(a.z) + sz * iz) as u16,
                };
                if !celda_libre_perfil(t, p) {
                    return false;
                }
            }
        }
    }
    true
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
    /// Una puerta con la llave echada, para quien no tiene la llave: hay
    /// que forzarla o derribarla (diseño de las puertas de calle, §3.4).
    ConLlave(IdElementoLocal),
    /// Un nivel pegado a una pared (contrato 17). Cuesta un pulso de tiempo,
    /// igual que caminar; el riesgo de fallar lo suma la búsqueda de rutas.
    Trepar,
    /// Un salto sobre un hueco (contrato 17), con la distancia elegida: un
    /// pulso de tiempo cuando acierta; el riesgo de caer a mitad crece con la
    /// distancia y lo suma la búsqueda de rutas.
    Saltar(u8),
    /// Una transición de entrada, nado o salida sobre agua profunda.
    Nadar,
    /// Pasar por una ventana, de un lado al otro de la pared, sin tirada
    /// (contrato 20, §5.2).
    Ventana,
}

impl ClasePaso {
    /// Pulsos que cuesta el paso: abrir la puerta es un pulso y pasar, otro.
    pub(crate) fn pulsos(self) -> u8 {
        match self {
            ClasePaso::Libre
            | ClasePaso::Trepar
            | ClasePaso::Saltar(_)
            | ClasePaso::Nadar
            | ClasePaso::Ventana => 1,
            ClasePaso::Puerta(_) => 2,
            // Forzarla o derribarla lleva varios intentos.
            ClasePaso::ConLlave(_) => 4,
        }
    }

    /// Costo de preferencia en una búsqueda de rutas: trepar y saltar
    /// arriesgan una caída, así que cuestan un pulso más que caminar esa misma
    /// casilla. No es tiempo: las llegadas siguen contando `pulsos`.
    pub(crate) fn costo_ruta(self) -> u32 {
        match self {
            ClasePaso::Trepar => 2,
            ClasePaso::Saltar(d) => 1 + u32::from(d),
            // Puede no ceder, y derribarla se oye: se busca otro camino si
            // lo hay, aunque sea bastante más largo.
            ClasePaso::ConLlave(_) => COSTO_RUTA_CON_LLAVE,
            otra => u32::from(otra.pulsos()),
        }
    }
}

/// Lo que cuesta en una ruta pasar por una puerta con llave: como dar la
/// vuelta a una manzana. Forzar una casa no es un atajo.
pub(crate) const COSTO_RUTA_CON_LLAVE: u32 = 40;

pub(crate) fn clase_paso(t: &impl Terreno, q: Posicion) -> ClasePaso {
    t.puerta_cerrada_en(q).map_or(ClasePaso::Libre, |id| {
        if t.con_llave_en(q) {
            ClasePaso::ConLlave(id)
        } else {
            ClasePaso::Puerta(id)
        }
    })
}

/// Las vecinas con la clase del paso: caminar/abrir (de `vecinos`) y trepar
/// un nivel pegado a la pared, sin repetir destinos.
pub(crate) fn pasos(t: &impl Terreno, p: Posicion) -> Pasos {
    let mut r = Pasos::nuevo();
    for q in vecinos(t, p) {
        r.agregar(q, clase_paso(t, q));
    }
    for q in trepadas(t, p) {
        if !r.iter().any(|(d, _)| *d == q) {
            r.agregar(q, ClasePaso::Trepar);
        }
    }
    for q in saltos(t, p) {
        if !r.iter().any(|(d, _)| *d == q) {
            r.agregar(q, ClasePaso::Saltar(distancia(p, q) as u8));
        }
    }
    for q in nadadas(t, p) {
        if !r.iter().any(|(d, _)| *d == q) {
            r.agregar(q, ClasePaso::Nadar);
        }
    }
    for q in ventanas(t, p) {
        if !r.iter().any(|(d, _)| *d == q) {
            r.agregar(q, ClasePaso::Ventana);
        }
    }
    r
}

/// Como `transitable`, contando abiertas las puertas cerradas: donde se puede
/// parar un actor después de abrir.
pub(crate) fn transitable_abriendo(t: &impl Terreno, p: Posicion) -> bool {
    t.celda(p).is_some() && suelo(t, p) && obstaculo_en_perfil(t, p).is_none()
}

/// Hasta 64 vecinas con la clase del paso, sin reservar memoria: caminables
/// más trepadas y saltos.
#[derive(Clone, Copy)]
pub(crate) struct Pasos {
    largo: u8,
    datos: [(Posicion, ClasePaso); 64],
}

impl Pasos {
    pub(crate) fn nuevo() -> Self {
        Self {
            largo: 0,
            datos: [(Vecinos::VACIO, ClasePaso::Libre); 64],
        }
    }
    pub(crate) fn agregar(&mut self, p: Posicion, clase: ClasePaso) {
        if usize::from(self.largo) >= self.datos.len() {
            return;
        }
        self.datos[usize::from(self.largo)] = (p, clase);
        self.largo += 1;
    }
}

impl std::ops::Deref for Pasos {
    type Target = [(Posicion, ClasePaso)];
    fn deref(&self) -> &[(Posicion, ClasePaso)] {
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

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::encuentros::Agua;

    struct TerrenoAgua {
        celdas: [Celda; 12],
    }

    impl TerrenoAgua {
        fn nuevo() -> Self {
            let mut celdas = [Celda::Aire; 12];
            for x in 0..3 {
                celdas[x] = Celda::Suelo;
            }
            celdas[3] = Celda::Aire;
            celdas[4] = Celda::Agua(Agua::Estancada);
            celdas[5] = Celda::Agua(Agua::Estancada);
            celdas[7] = Celda::Agua(Agua::Estancada);
            celdas[8] = Celda::Agua(Agua::Estancada);
            Self { celdas }
        }
    }

    impl Terreno for TerrenoAgua {
        fn dimensiones(&self) -> Dimensiones {
            Dimensiones {
                ancho: 3,
                alto: 1,
                altura: 4,
            }
        }
        fn celda(&self, p: Posicion) -> Option<Celda> {
            self.dimensiones()
                .casilla(p)
                .map(|c| self.celdas[c.indice()])
        }
        fn obstaculo_en(&self, _: Posicion) -> Option<IdElementoLocal> {
            None
        }
        fn puerta_cerrada_en(&self, _: Posicion) -> Option<IdElementoLocal> {
            None
        }
        fn conexiones_en(&self, _: Posicion) -> impl Iterator<Item = (&ConexionLocal, usize)> {
            std::iter::empty()
        }
    }

    /// Una pared en x = 2 con un hueco a la altura del pie: ventana o
    /// aspillera, según `ventana`.
    struct TerrenoVentana {
        ventana: bool,
    }
    impl Terreno for TerrenoVentana {
        fn dimensiones(&self) -> Dimensiones {
            Dimensiones {
                ancho: 5,
                alto: 1,
                altura: 4,
            }
        }
        fn celda(&self, p: Posicion) -> Option<Celda> {
            self.dimensiones().casilla(p)?;
            Some(match (p.x, p.z) {
                (_, 0) => Celda::Suelo,
                (2, 2) => Celda::Muro,
                _ => Celda::Aire,
            })
        }
        fn obstaculo_en(&self, p: Posicion) -> Option<IdElementoLocal> {
            (p.x == 2 && p.z == 1).then_some(IdElementoLocal(0))
        }
        fn puerta_cerrada_en(&self, _: Posicion) -> Option<IdElementoLocal> {
            None
        }
        fn conexiones_en(&self, _: Posicion) -> impl Iterator<Item = (&ConexionLocal, usize)> {
            std::iter::empty()
        }
        fn ventana_en(&self, p: Posicion) -> bool {
            self.ventana && p.x == 2 && p.z == 1
        }
    }

    /// Una casa de un piso en x = 2: muro en z 1 y 2, techo en z 3.
    struct TerrenoCasa;
    impl Terreno for TerrenoCasa {
        fn dimensiones(&self) -> Dimensiones {
            Dimensiones {
                ancho: 3,
                alto: 1,
                altura: 6,
            }
        }
        fn celda(&self, p: Posicion) -> Option<Celda> {
            self.dimensiones().casilla(p)?;
            Some(match (p.x, p.z) {
                (_, 0) => Celda::Suelo,
                (2, 1 | 2) => Celda::Muro,
                (2, 3) => Celda::Suelo,
                _ => Celda::Aire,
            })
        }
        fn obstaculo_en(&self, _: Posicion) -> Option<IdElementoLocal> {
            None
        }
        fn puerta_cerrada_en(&self, _: Posicion) -> Option<IdElementoLocal> {
            None
        }
        fn conexiones_en(&self, _: Posicion) -> impl Iterator<Item = (&ConexionLocal, usize)> {
            std::iter::empty()
        }
    }

    #[test]
    fn se_trepa_hasta_arriba_del_techo_de_una_casa() {
        let t = TerrenoCasa;
        let calle = Posicion { x: 1, y: 0, z: 1 };
        let colgado = Posicion { x: 1, y: 0, z: 2 };
        let al_borde = Posicion { x: 1, y: 0, z: 3 };
        let techo = Posicion { x: 2, y: 0, z: 4 };
        assert!(suelo(&t, techo));
        assert!(trepadas(&t, calle).contains(&colgado));
        assert!(trepadas(&t, colgado).contains(&al_borde));
        assert!(trepadas(&t, al_borde).contains(&techo));
    }

    #[test]
    fn la_ventana_deja_pasar_sin_tirada_y_la_aspillera_no() {
        let afuera = Posicion { x: 1, y: 0, z: 1 };
        let adentro = Posicion { x: 3, y: 0, z: 1 };
        let ventana = TerrenoVentana { ventana: true };
        assert!(!vecinos(&ventana, afuera).contains(&Posicion { x: 2, ..afuera }));
        assert!(
            pasos(&ventana, afuera)
                .iter()
                .any(|&(q, c)| q == adentro && c == ClasePaso::Ventana)
        );
        assert!(transicion_ventana(&ventana, adentro, afuera));
        let aspillera = TerrenoVentana { ventana: false };
        assert!(!transicion_ventana(&aspillera, afuera, adentro));
    }

    #[test]
    fn superficie_de_agua_separa_vadeo_y_nado() {
        let t = TerrenoAgua::nuevo();
        let orilla = Posicion { x: 0, y: 0, z: 1 };
        let agua = Posicion { x: 1, y: 0, z: 2 };
        let otra = Posicion { x: 2, y: 0, z: 2 };
        assert!(suelo(&t, orilla));
        assert!(!suelo(&t, agua));
        assert!(en_superficie(&t, agua));
        assert!(transicion_nado(&t, orilla, agua));
        assert!(transicion_nado(&t, agua, otra));
        assert!(nadadas(&t, orilla).contains(&agua));
        assert!(nadadas(&t, agua).contains(&orilla));
        assert!(nadadas(&t, agua).contains(&otra));
    }

    /// Se salta hacia el agua, no desde el agua (contrato 17 §6.5.4): orilla
    /// en x = 0, hueco en x = 1, agua en x = 2.
    #[test]
    fn se_salta_hacia_el_agua_y_no_desde_el_agua() {
        let mut t = TerrenoAgua::nuevo();
        t.celdas = [Celda::Aire; 12];
        t.celdas[0] = Celda::Suelo;
        t.celdas[2] = Celda::Agua(Agua::Estancada);
        t.celdas[5] = Celda::Agua(Agua::Estancada);
        let orilla = Posicion { x: 0, y: 0, z: 1 };
        let agua = Posicion { x: 2, y: 0, z: 1 };
        assert!(suelo(&t, orilla));
        assert!(en_superficie(&t, agua));
        assert!(transicion_salto(&t, orilla, agua));
        assert!(!transicion_salto(&t, agua, orilla));
    }
}
