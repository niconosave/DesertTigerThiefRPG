//! Barrio viejo con relieve (diseño, 4.1, «Ciudad con relieve»; contrato 15,
//! 4.5, plan 075). Primero el terreno en mesetas, después las calles, chuecas,
//! con escaleras donde cruzan un risco, y al final las casas en lo que queda:
//! en hileras cortas que comparten paredes, con piezas, techo de terraza y a
//! veces un piso más.
use super::super::super::*;
use super::super::Uso;
use super::super::plano::{Plano, Zona};
use super::calles::entre;
use super::casa::{self, Hoja, LADOS, PISO, Pendiente};
use std::collections::VecDeque;

/// Un solo nivel con probabilidad 1 de `CHATO`.
const CHATO: usize = 4;
/// Largo de cada tramo recto de un risco y de una calle.
const TRAMO: (u16, u16) = (3, 6);
/// Cuánto cambia el risco de un tramo al siguiente.
const SALTO_RISCO: (u16, u16) = (1, 3);
/// Casillas entre el risco de la meseta 2 y el de la 3.
const ENTRE_MESETAS: u16 = 4;
/// Calles que salen hacia los bordes y callejones.
const CALLES: (u16, u16) = (2, 4);
const CALLEJONES: (u16, u16) = (3, 6);
/// Un tramo de calle en diagonal, 1 de `DIAGONAL`.
const DIAGONAL: usize = 8;
/// Pasos de más para una calle, por si no llega.
const PASOS: usize = 400;
/// Casa, por fuera: ancho y alto.
const CASA_ANCHO: (u16, u16) = (6, 10);
const CASA_ALTO: (u16, u16) = (5, 8);
/// Lo más grande que puede ser un pedazo para que sus casas formen una sola
/// hilera; más grande, se parte con un pasaje.
const HILERA: u16 = 150;
/// Probabilidades, 1 de n: segunda puerta, piso de más, escalera de afuera
/// y terraza abierta a la calle de arriba.
const SEGUNDA_PUERTA: usize = 3;
const CON_PISO: usize = 3;
const ESCALERA_AFUERA: usize = 2;
const TERRAZA_ABIERTA: usize = 3;
/// Veces que se trazan las calles antes de darse por vencido.
const INTENTOS: usize = 20;

/// El barrio levantado: la plaza y lo que falta conectar.
pub(crate) struct Viejo {
    pub plaza: Zona,
    /// Donde se para una ficha en la plaza.
    pub z_plaza: u16,
    /// En la bahía, con la plaza al agua: la casilla de la plaza que la toca.
    pub junto_al_agua: Option<(u16, u16)>,
    pendientes: Vec<Pendiente>,
}

/// La tierra del barrio, casilla por casilla.
struct Mapa {
    ancho: u16,
    tierra: Zona,
    /// Losa del nivel 1.
    losa1: u16,
    /// 0 fuera de la tierra; si no, 1 a 3.
    nivel: Vec<u8>,
    calle: Vec<bool>,
    /// Los dos escalones del medio de una escalera de calle.
    escalon: Vec<bool>,
    escaleras: Vec<[(u16, u16); 4]>,
    /// El agua dentro de la tierra: la bahía.
    agua: Vec<bool>,
}

impl Mapa {
    fn i(&self, (x, y): (u16, u16)) -> usize {
        usize::from(y) * usize::from(self.ancho) + usize::from(x)
    }
    fn en_tierra(&self, x: i32, y: i32) -> Option<(u16, u16)> {
        let (x, y) = (u16::try_from(x).ok()?, u16::try_from(y).ok()?);
        (self.tierra.contiene(x, y) && self.nivel[self.i((x, y))] != 0).then_some((x, y))
    }
    fn nivel(&self, c: (u16, u16)) -> u8 {
        self.nivel[self.i(c)]
    }
    fn losa(&self, nivel: u8) -> u16 {
        self.losa1 + PISO * u16::from(nivel - 1)
    }
    /// Donde se para una ficha en la casilla.
    fn pie(&self, c: (u16, u16)) -> u16 {
        self.losa(self.nivel(c)) + 1
    }
    fn es_calle(&self, c: (u16, u16)) -> bool {
        self.calle[self.i(c)]
    }
    fn es_escalon(&self, c: (u16, u16)) -> bool {
        self.escalon[self.i(c)]
    }
    fn vecina(&self, c: (u16, u16), (dx, dy): (i32, i32)) -> Option<(u16, u16)> {
        self.en_tierra(i32::from(c.0) + dx, i32::from(c.1) + dy)
    }
    fn en(&self, c: (u16, u16), z: u16) -> Posicion {
        Posicion { x: c.0, y: c.1, z }
    }

    /// Calle en `c` y, según el ancho, a los costados del paso, si están al
    /// mismo nivel.
    fn marcar(&mut self, c: (u16, u16), paso: (i32, i32), ancho: u16) {
        let i = self.i(c);
        self.calle[i] = true;
        let costado = if paso.1 == 0 { (0, 1) } else { (1, 0) };
        let mut lados = vec![];
        if ancho >= 2 {
            lados.push(costado);
        }
        if ancho >= 3 {
            lados.push((-costado.0, -costado.1));
        }
        for d in lados {
            if let Some(q) = self.vecina(c, d)
                && self.nivel(q) == self.nivel(c)
                && !self.es_escalon(q)
            {
                let j = self.i(q);
                self.calle[j] = true;
            }
        }
    }

    /// Una calle de `desde` hacia `hacia`, en tramos rectos de 3 a 6 y a
    /// veces en diagonal. Donde cruza un risco sigue derecho dos casillas
    /// más y deja una escalera de cuatro escalones. Con `hasta_calle`, para
    /// al tocar otra calle.
    fn caminar(
        &mut self,
        desde: (u16, u16),
        hacia: (u16, u16),
        ancho: u16,
        hasta_calle: bool,
        azar: &mut dyn FuenteAzar,
    ) -> Result<Vec<(u16, u16)>, ErrorEncuentro> {
        let mut camino = vec![desde];
        let mut propias = BTreeSet::from([desde]);
        self.marcar(desde, (1, 0), ancho);
        let mut cruces = vec![];
        let (hx, hy) = (i32::from(hacia.0), i32::from(hacia.1));
        let (mut x, mut y) = (i32::from(desde.0), i32::from(desde.1));
        let (mut dir, mut resto, mut diagonal, mut alterna, mut forzado) =
            ((0, 0), 0u16, false, false, 0u16);
        for _ in 0..PASOS {
            if (x, y) == (hx, hy) {
                break;
            }
            if forzado == 0 && resto == 0 {
                let (dx, dy) = ((hx - x).signum(), (hy - y).signum());
                diagonal = dx != 0 && dy != 0 && sortear(azar, DIAGONAL)? == 0;
                dir = if diagonal {
                    (dx, dy)
                } else if dx != 0 && (dy == 0 || sortear(azar, 2)? == 0) {
                    (dx, 0)
                } else {
                    (0, dy)
                };
                resto = entre(azar, TRAMO)?;
                if !diagonal {
                    let falta = if dir.0 != 0 { hx - x } else { hy - y };
                    resto = resto.min(falta.unsigned_abs() as u16).max(1);
                }
            }
            let paso = if diagonal && forzado == 0 {
                alterna = !alterna;
                if alterna { (dir.0, 0) } else { (0, dir.1) }
            } else {
                dir
            };
            let actual = (x as u16, y as u16);
            let Some(q) = self.en_tierra(x + paso.0, y + paso.1) else {
                break;
            };
            if self.es_escalon(q) {
                break;
            }
            if self.nivel(q) != self.nivel(actual) {
                if self.nivel(q).abs_diff(self.nivel(actual)) != 1 || forzado > 0 {
                    break;
                }
                cruces.push(camino.len() - 1);
                diagonal = false;
                dir = paso;
                forzado = 2;
                resto = 0;
            }
            let ya = self.es_calle(q) && !propias.contains(&q);
            (x, y) = (i32::from(q.0), i32::from(q.1));
            camino.push(q);
            propias.insert(q);
            self.marcar(q, paso, ancho);
            if forzado > 0 {
                forzado -= 1;
            } else {
                resto = resto.saturating_sub(1);
            }
            if hasta_calle && ya && camino.len() > 3 && forzado == 0 {
                break;
            }
        }
        for i in cruces {
            if i == 0 || i + 2 >= camino.len() {
                continue;
            }
            let s = [camino[i - 1], camino[i], camino[i + 1], camino[i + 2]];
            // Los escalones del medio no caen en otra escalera, ni en su
            // descanso.
            let descansos: BTreeSet<(u16, u16)> =
                self.escaleras.iter().flat_map(|e| [e[0], e[3]]).collect();
            if s.iter().all(|&c| !self.es_escalon(c))
                && !descansos.contains(&s[1])
                && !descansos.contains(&s[2])
                && self.nivel(s[0]) == self.nivel(s[1])
                && self.nivel(s[2]) == self.nivel(s[3])
            {
                for c in [s[1], s[2]] {
                    let j = self.i(c);
                    self.escalon[j] = true;
                }
                self.escaleras.push(s);
            }
        }
        Ok(camino)
    }

    /// Las casillas de calle que se alcanzan desde `desde`, por calles del
    /// mismo nivel y por las escaleras.
    fn alcanzables(&self, desde: (u16, u16)) -> BTreeSet<(u16, u16)> {
        let mut saltos: BTreeMap<(u16, u16), Vec<Escalon4>> = BTreeMap::new();
        for s in &self.escaleras {
            saltos.entry(s[0]).or_default().push(*s);
            saltos.entry(s[3]).or_default().push(*s);
        }
        let mut vistas = BTreeSet::from([desde]);
        let mut cola = VecDeque::from([desde]);
        while let Some(c) = cola.pop_front() {
            for d in LADOS {
                if let Some(q) = self.vecina(c, d)
                    && self.es_calle(q)
                    && !self.es_escalon(q)
                    && self.nivel(q) == self.nivel(c)
                    && vistas.insert(q)
                {
                    cola.push_back(q);
                }
            }
            for s in saltos.get(&c).into_iter().flatten() {
                vistas.insert(s[1]);
                vistas.insert(s[2]);
                let otro = if s[0] == c { s[3] } else { s[0] };
                if vistas.insert(otro) {
                    cola.push_back(otro);
                }
            }
        }
        vistas
    }
}

/// Un risco a lo largo de `largo` casillas: cuánto entra la meseta en cada
/// una, entre los extremos, cambiando cada 3 a 6.
fn risco(
    largo: u16,
    (a, b): (u16, u16),
    azar: &mut dyn FuenteAzar,
) -> Result<Vec<u16>, ErrorEncuentro> {
    let mut d = entre(azar, (a, b))?;
    let mut v = vec![];
    while v.len() < usize::from(largo) {
        for _ in 0..entre(azar, TRAMO)? {
            v.push(d);
        }
        let s = entre(azar, SALTO_RISCO)?;
        d = if sortear(azar, 2)? == 0 {
            d.saturating_sub(s).max(a)
        } else {
            (d + s).min(b)
        };
    }
    v.truncate(usize::from(largo));
    Ok(v)
}

/// Las mesetas: de 1 a 3 niveles, pegadas al borde sur o al este.
fn relieve(m: &mut Mapa, solo_sur: bool, azar: &mut dyn FuenteAzar) -> Result<(), ErrorEncuentro> {
    let t = m.tierra;
    for y in t.y0..=t.y1 {
        for x in t.x0..=t.x1 {
            let i = m.i((x, y));
            m.nivel[i] = u8::from(!m.agua[i]);
        }
    }
    if sortear(azar, CHATO)? == 0 {
        return Ok(());
    }
    let tres = sortear(azar, 2)? == 0;
    let sur = sortear(azar, 2)? == 0 || solo_sur;
    let (w, h) = (t.x1 - t.x0 + 1, t.y1 - t.y0 + 1);
    let (largo, fondo) = if sur { (w, h / 2 - 3) } else { (h, w / 2 - 3) };
    let minimo = (fondo / 2).max(3);
    let d2 = risco(largo, (minimo, fondo), azar)?;
    let d3 = if tres && fondo >= ENTRE_MESETAS + 3 {
        let base = risco(largo, (3, fondo - ENTRE_MESETAS), azar)?;
        (0..usize::from(largo))
            .map(|k| {
                let cerca = d2[k.saturating_sub(1)..=(k + 1).min(usize::from(largo) - 1)]
                    .iter()
                    .min()
                    .copied()
                    .unwrap_or(0);
                let d = base[k].min(cerca.saturating_sub(ENTRE_MESETAS));
                if d < 3 { 0 } else { d }
            })
            .collect()
    } else {
        vec![0; usize::from(largo)]
    };
    for k in 0..largo {
        for j in 0..d2[usize::from(k)] {
            let c = if sur {
                (t.x0 + k, t.y1 - j)
            } else {
                (t.x1 - j, t.y0 + k)
            };
            let i = m.i(c);
            if !m.agua[i] {
                m.nivel[i] = if j < d3[usize::from(k)] { 3 } else { 2 };
            }
        }
    }
    Ok(())
}

/// Un rectángulo de casa, por fuera, y su nivel.
#[derive(Clone, Copy)]
struct Lote {
    zona: Zona,
    nivel: u8,
}

/// Parte un pedazo en lotes. Los cortes de un pedazo chico comparten la
/// pared; los de uno grande dejan un pasaje de una casilla entre hileras.
fn partir(
    zona: Zona,
    nivel: u8,
    lotes: &mut Vec<Lote>,
    pasajes: &mut Vec<Zona>,
    azar: &mut dyn FuenteAzar,
) -> Result<(), ErrorEncuentro> {
    let (w, h) = (zona.x1 - zona.x0 + 1, zona.y1 - zona.y0 + 1);
    if w <= CASA_ANCHO.1 && h <= CASA_ALTO.1 {
        lotes.push(Lote { zona, nivel });
        return Ok(());
    }
    let a_lo_ancho = w > CASA_ANCHO.1 && (h <= CASA_ALTO.1 || w >= h);
    let (a, b, minimo) = if a_lo_ancho {
        (zona.x0, zona.x1, CASA_ANCHO.0)
    } else {
        (zona.y0, zona.y1, CASA_ALTO.0)
    };
    let grande = w * h > HILERA && b >= a + 2 * minimo;
    // El corte: la pared compartida o el pasaje.
    let (fin1, corte, ini2) = if grande {
        let c = entre(azar, (a + minimo, b - minimo))?;
        (c - 1, Some(c), c + 1)
    } else if b + 1 >= a + 2 * minimo - 1 {
        let c = entre(azar, (a + minimo - 1, b + 1 - minimo))?;
        (c, None, c)
    } else {
        lotes.push(Lote { zona, nivel });
        return Ok(());
    };
    let (z1, z2, pasaje) = if a_lo_ancho {
        (
            Zona::nueva(zona.x0, zona.y0, fin1, zona.y1),
            Zona::nueva(ini2, zona.y0, zona.x1, zona.y1),
            corte.map(|c| Zona::nueva(c, zona.y0, c, zona.y1)),
        )
    } else {
        (
            Zona::nueva(zona.x0, zona.y0, zona.x1, fin1),
            Zona::nueva(zona.x0, ini2, zona.x1, zona.y1),
            corte.map(|c| Zona::nueva(zona.x0, c, zona.x1, c)),
        )
    };
    pasajes.extend(pasaje);
    partir(z1, nivel, lotes, pasajes, azar)?;
    partir(z2, nivel, lotes, pasajes, azar)
}

/// Achica la zona hasta que quede toda dentro de `dentro`, sacando cada vez
/// el borde con más casillas afuera. `None` si queda más chica que una casa
/// con interior.
fn recortar(mut z: Zona, dentro: &impl Fn((u16, u16)) -> bool) -> Option<Zona> {
    loop {
        if z.x1 < z.x0 + 3 || z.y1 < z.y0 + 3 {
            return None;
        }
        let fuera = |a: (u16, u16), b: (u16, u16)| {
            (a.0..=b.0)
                .flat_map(|x| (a.1..=b.1).map(move |y| (x, y)))
                .filter(|&c| !dentro(c))
                .count()
        };
        let bordes = [
            fuera((z.x0, z.y0), (z.x0, z.y1)),
            fuera((z.x1, z.y0), (z.x1, z.y1)),
            fuera((z.x0, z.y0), (z.x1, z.y0)),
            fuera((z.x0, z.y1), (z.x1, z.y1)),
        ];
        let (k, &peor) = bordes.iter().enumerate().max_by_key(|(_, n)| **n)?;
        if peor == 0 {
            return Some(z);
        }
        match k {
            0 => z.x0 += 1,
            1 => z.x1 -= 1,
            2 => z.y0 += 1,
            _ => z.y1 -= 1,
        }
    }
}

/// Muro bajo, de dos de alto, sobre la losa del nivel: lo que queda sin
/// casa ni calle. Su tope no se camina desde la calle ni desde un techo.
fn macizo(p: &mut Plano, m: &Mapa, c: (u16, u16)) {
    let l = m.losa(m.nivel(c));
    for z in l + 1..=l + 2 {
        p.poner(m.en(c, z), Celda::Muro);
    }
}

/// Las cuatro casillas de una escalera de la calle.
type Escalon4 = [(u16, u16); 4];
/// Lo que deja `trazar`: el mapa, la plaza y, con `norte`, dónde la calle
/// llega al agua.
type Trazado = (Mapa, Zona, Option<(u16, u16)>);

/// El relieve, la plaza y las calles. `None` si las calles no llegan a la
/// plaza o, con `norte`, al agua.
#[allow(clippy::too_many_arguments)]
fn trazar(
    (ancho, alto, losa1): (u16, u16, u16),
    tierra: Zona,
    entrada: (u16, u16),
    plaza_medidas: (u16, u16),
    plaza_al_agua: bool,
    norte: Option<((u16, u16), u16)>,
    agua: &dyn Fn(u16, u16) -> bool,
    solo_sur: bool,
    plaza_fija: Option<Zona>,
    azar: &mut dyn FuenteAzar,
) -> Result<Option<Trazado>, ErrorEncuentro> {
    let n = usize::from(ancho) * usize::from(alto);
    let mut m = Mapa {
        ancho,
        tierra,
        losa1,
        nivel: vec![0; n],
        calle: vec![false; n],
        escalon: vec![false; n],
        escaleras: vec![],
        agua: (0..n)
            .map(|i| {
                agua(
                    (i % usize::from(ancho)) as u16,
                    (i / usize::from(ancho)) as u16,
                )
            })
            .collect(),
    };
    // Con la plaza dada (frente al palacio), un solo nivel.
    if plaza_fija.is_some() {
        let t = m.tierra;
        for y in t.y0..=t.y1 {
            for x in t.x0..=t.x1 {
                let i = m.i((x, y));
                m.nivel[i] = u8::from(!m.agua[i]);
            }
        }
    } else {
        relieve(&mut m, solo_sur, azar)?;
    }

    // La plaza, pareja, en la mitad del fondo.
    let (pw, ph) = plaza_medidas;
    let mut plaza = None;
    let mut junto = None;
    let bahia = m.agua.iter().any(|&a| a);
    if plaza_fija.is_some() {
        plaza = plaza_fija;
    }
    for _ in 0..if plaza_fija.is_some() { 0 } else { 40 } {
        let px = entre(azar, ((tierra.x0 + tierra.x1) / 2 + 2, tierra.x1 - pw))?;
        let py = if plaza_al_agua && !bahia {
            tierra.y0
        } else {
            entre(azar, (tierra.y0 + 1, tierra.y1 - ph))?
        };
        let z = Zona::nueva(px, py, px + pw - 1, py + ph - 1);
        let nivel = m.nivel((px, py));
        let pareja =
            nivel != 0 && (z.x0..=z.x1).all(|x| (z.y0..=z.y1).all(|y| m.nivel((x, y)) == nivel));
        // En la bahía, la plaza al agua tiene una casilla que la toca.
        let orilla = (z.x0..=z.x1)
            .flat_map(|x| (z.y0..=z.y1).map(move |y| (x, y)))
            .find(|&c| {
                LADOS.iter().any(|&(dx, dy)| {
                    let (qx, qy) = (i32::from(c.0) + dx, i32::from(c.1) + dy);
                    qx >= 0
                        && qy >= 0
                        && qx < i32::from(m.ancho)
                        && m.agua.get(m.i((qx as u16, qy as u16))) == Some(&true)
                })
            });
        let al_agua = !plaza_al_agua || (if bahia { orilla.is_some() } else { nivel == 1 });
        if pareja && al_agua {
            plaza = Some(z);
            junto = orilla.filter(|_| plaza_al_agua && bahia);
            break;
        }
    }
    let Some(plaza) = plaza else {
        return Ok(None);
    };
    for y in plaza.y0..=plaza.y1 {
        for x in plaza.x0..=plaza.x1 {
            let i = m.i((x, y));
            m.calle[i] = true;
        }
    }

    // Las calles: la troncal de la entrada a la plaza, un segundo acceso a
    // la plaza, la que baja al agua, las que van a los bordes y los
    // callejones.
    for y in entrada.1.saturating_sub(1)..=entrada.1 + 1 {
        for x in 0..2 {
            if tierra.contiene(x, y) {
                let i = m.i((x, y));
                m.calle[i] = true;
            }
        }
    }
    let medio_plaza = (plaza.y0 + plaza.y1) / 2;
    let troncal = m.caminar(entrada, (plaza.x0, medio_plaza), 2, false, azar)?;
    let otra_punta = if plaza.y0 - tierra.y0 > tierra.y1 - plaza.y1 {
        ((plaza.x0 + plaza.x1) / 2, plaza.y0 - 1)
    } else {
        ((plaza.x0 + plaza.x1) / 2, (plaza.y1 + 1).min(tierra.y1))
    };
    let desde = troncal[sortear(azar, troncal.len().div_ceil(2))?];
    m.caminar(desde, otra_punta, 2, false, azar)?;
    if let Some((inicio, ancho)) = norte {
        let hacia = troncal[sortear(azar, troncal.len())?];
        m.caminar(inicio, hacia, ancho, true, azar)?;
    }
    let calles: Vec<(u16, u16)> = (0..m.calle.len())
        .filter(|&i| m.calle[i])
        .map(|i| {
            (
                (i % usize::from(m.ancho)) as u16,
                (i / usize::from(m.ancho)) as u16,
            )
        })
        .collect();
    for _ in 0..entre(azar, CALLES)? {
        let desde = calles[sortear(azar, calles.len())?];
        let hacia = match sortear(azar, if norte.is_some() { 2 } else { 3 })? {
            0 => (entre(azar, (tierra.x0, tierra.x1))?, tierra.y1),
            1 => (tierra.x1, entre(azar, (tierra.y0, tierra.y1))?),
            _ => (entre(azar, (tierra.x0, tierra.x1))?, tierra.y0),
        };
        m.caminar(desde, hacia, 2, true, azar)?;
    }
    for _ in 0..entre(azar, CALLEJONES)? {
        let desde = calles[sortear(azar, calles.len())?];
        let hacia = (
            entre(azar, (tierra.x0, tierra.x1))?,
            entre(azar, (tierra.y0, tierra.y1))?,
        );
        m.caminar(desde, hacia, 1, true, azar)?;
    }

    // Lo que no se alcanza desde la entrada vuelve a ser tierra para casas.
    let alcanzables = m.alcanzables(entrada);
    if !alcanzables.contains(&(plaza.x0, plaza.y0)) {
        return Ok(None);
    }
    if norte.is_some_and(|(inicio, _)| !alcanzables.contains(&inicio)) {
        return Ok(None);
    }
    for i in 0..m.calle.len() {
        let c = (
            (i % usize::from(m.ancho)) as u16,
            (i / usize::from(m.ancho)) as u16,
        );
        if m.calle[i] && !alcanzables.contains(&c) {
            m.calle[i] = false;
            m.escalon[i] = false;
        }
    }
    let escaleras: Vec<_> = m
        .escaleras
        .iter()
        .copied()
        .filter(|s| alcanzables.contains(&s[0]))
        .collect();
    m.escaleras = escaleras;

    Ok(Some((m, plaza, junto)))
}

/// Levanta el barrio viejo en `tierra` (ya es suelo del nivel del plano).
/// La entrada está en `entrada`, en el borde oeste. Con `norte`, una calle
/// de ese ancho sale de esa casilla de la orilla. `agua` marca la bahía,
/// que no es tierra. Con `plaza_al_agua`, la
/// plaza toca el borde norte. Con `solo_sur`, las mesetas van al sur: el
/// este es agua.
#[allow(clippy::too_many_arguments)]
pub(crate) fn levantar(
    p: &mut Plano,
    tierra: Zona,
    entrada: (u16, u16),
    plaza_medidas: (u16, u16),
    plaza_al_agua: bool,
    norte: Option<((u16, u16), u16)>,
    agua: &dyn Fn(u16, u16) -> bool,
    solo_sur: bool,
    plaza_fija: Option<Zona>,
    azar: &mut dyn FuenteAzar,
) -> Result<Viejo, ErrorEncuentro> {
    // Las calles se trazan de nuevo si no llegan a la plaza o al agua.
    let mut trazado = None;
    for _ in 0..INTENTOS {
        trazado = trazar(
            (p.ancho, p.alto, p.nivel),
            tierra,
            entrada,
            plaza_medidas,
            plaza_al_agua,
            norte,
            agua,
            solo_sur,
            plaza_fija,
            azar,
        )?;
        if trazado.is_some() {
            break;
        }
    }
    let (mut m, plaza, junto_al_agua) =
        trazado.ok_or("el barrio viejo no llega a la plaza o al agua")?;

    // El terreno de cada nivel.
    for y in tierra.y0..=tierra.y1 {
        for x in tierra.x0..=tierra.x1 {
            if m.nivel((x, y)) == 0 {
                continue;
            }
            let l = m.losa(m.nivel((x, y)));
            p.rellenar_sobre(Zona::casilla(x, y), Celda::Suelo, l);
        }
    }

    // Las casas, en lo que queda: cada pedazo del mismo nivel se parte en
    // lotes.
    let libre = |m: &Mapa, c: (u16, u16)| m.nivel(c) != 0 && !m.es_calle(c) && !m.es_escalon(c);
    let mut tomadas = BTreeSet::new();
    let mut lotes = vec![];
    let mut pasajes = vec![];
    for y in tierra.y0..=tierra.y1 {
        for x in tierra.x0..=tierra.x1 {
            if !libre(&m, (x, y)) || tomadas.contains(&(x, y)) {
                continue;
            }
            let nivel = m.nivel((x, y));
            let mut pedazo = BTreeSet::from([(x, y)]);
            let mut cola = VecDeque::from([(x, y)]);
            while let Some(c) = cola.pop_front() {
                for d in LADOS {
                    if let Some(q) = m.vecina(c, d)
                        && libre(&m, q)
                        && m.nivel(q) == nivel
                        && pedazo.insert(q)
                    {
                        cola.push_back(q);
                    }
                }
            }
            let caja = Zona::nueva(
                pedazo.iter().map(|c| c.0).min().unwrap_or(x),
                pedazo.iter().map(|c| c.1).min().unwrap_or(y),
                pedazo.iter().map(|c| c.0).max().unwrap_or(x),
                pedazo.iter().map(|c| c.1).max().unwrap_or(y),
            );
            let mut suyos = vec![];
            let mut sus_pasajes = vec![];
            partir(caja, nivel, &mut suyos, &mut sus_pasajes, azar)?;
            for l in &mut suyos {
                if let Some(z) = recortar(l.zona, &|c| pedazo.contains(&c)) {
                    l.zona = z;
                    lotes.push(*l);
                }
            }
            for z in sus_pasajes {
                for y in z.y0..=z.y1 {
                    for x in z.x0..=z.x1 {
                        if pedazo.contains(&(x, y)) {
                            pasajes.push((x, y));
                        }
                    }
                }
            }
            tomadas.extend(pedazo);
        }
    }
    // Los pasajes que tocan una calle son calle; los demás, macizos.
    let mut cambio = true;
    let mut pasajes: BTreeSet<(u16, u16)> = pasajes.into_iter().collect();
    while cambio {
        cambio = false;
        for c in pasajes.clone() {
            let toca = LADOS.iter().any(|&d| {
                m.vecina(c, d)
                    .is_some_and(|q| m.es_calle(q) && !m.es_escalon(q) && m.nivel(q) == m.nivel(c))
            });
            // Un pasaje no puede quedar dentro de un lote recortado.
            let en_lote = lotes.iter().any(|l| l.zona.contiene(c.0, c.1));
            if toca && !en_lote {
                let i = m.i(c);
                m.calle[i] = true;
                pasajes.remove(&c);
                cambio = true;
            }
        }
    }

    let mut pendientes = vec![];
    let mut casas = vec![];
    for lote in &lotes {
        if let Some(casa) = casa(p, &m, *lote, &mut pendientes, azar)? {
            casas.push(casa);
        }
    }
    // Lo que no es calle ni casa: macizo.
    let mut en_casa = BTreeSet::new();
    for c in &casas {
        for y in c.zona.y0..=c.zona.y1 {
            for x in c.zona.x0..=c.zona.x1 {
                en_casa.insert((x, y));
            }
        }
    }
    for y in tierra.y0..=tierra.y1 {
        for x in tierra.x0..=tierra.x1 {
            if m.nivel((x, y)) != 0 && !m.es_calle((x, y)) && !en_casa.contains(&(x, y)) {
                macizo(p, &m, (x, y));
            }
        }
    }
    // Delante de cada puerta y en las escaleras de la calle no se pone otra
    // escalera.
    let mut ocupadas: BTreeSet<(u16, u16)> = casas.iter().flat_map(|c| c.delante.clone()).collect();
    ocupadas.extend(m.escaleras.iter().flatten().copied());
    for c in &casas {
        terraza(p, &m, c, &mut ocupadas, &mut pendientes, azar)?;
    }
    for s in &m.escaleras {
        let z0 = m.pie(s[0]);
        let sube = m.nivel(s[3]) > m.nivel(s[0]);
        let recorrido = s
            .iter()
            .zip(0u16..)
            .map(|(&c, k)| m.en(c, if sube { z0 + k } else { z0 - k }))
            .collect();
        pendientes.push(Pendiente::Escalera {
            desde: None,
            hasta: None,
            recorrido,
        });
    }
    Ok(Viejo {
        plaza,
        z_plaza: m.pie((plaza.x0, plaza.y0)),
        junto_al_agua,
        pendientes,
    })
}

/// Una casa levantada.
struct Casa {
    zona: Zona,
    nivel: u8,
    pisos: u16,
    /// La calle delante de sus puertas.
    delante: Vec<(u16, u16)>,
    /// Las casillas del techo que no se pisan (huecos de escalera).
    huecos: BTreeSet<(u16, u16)>,
}

/// Levanta una casa en el lote: paredes, puertas a la calle, piezas,
/// quizás un piso más, el techo y la escalera de adentro. `None` si no da
/// a ninguna calle; el lote queda macizo.
fn casa(
    p: &mut Plano,
    m: &Mapa,
    lote: Lote,
    pendientes: &mut Vec<Pendiente>,
    azar: &mut dyn FuenteAzar,
) -> Result<Option<Casa>, ErrorEncuentro> {
    let h = lote.zona;
    let interior = Zona::nueva(h.x0 + 1, h.y0 + 1, h.x1 - 1, h.y1 - 1);
    // Puertas posibles: una casilla de pared, sin esquina, con la calle
    // afuera al mismo nivel.
    let mut posibles: Vec<((u16, u16), (i32, i32))> = vec![];
    for y in h.y0..=h.y1 {
        for x in h.x0..=h.x1 {
            if interior.contiene(x, y) {
                continue;
            }
            for d in LADOS {
                let adentro = m.vecina((x, y), (-d.0, -d.1));
                let afuera = m.vecina((x, y), d);
                if let (Some(a), Some(f)) = (adentro, afuera)
                    && interior.contiene(a.0, a.1)
                    && m.es_calle(f)
                    && !m.es_escalon(f)
                    && m.nivel(f) == lote.nivel
                {
                    posibles.push(((x, y), d));
                }
            }
        }
    }
    if posibles.is_empty() {
        return Ok(None);
    }
    let primera = posibles[sortear(azar, posibles.len())?];
    let mut puertas = vec![primera];
    if sortear(azar, SEGUNDA_PUERTA)? == 0 {
        let otras: Vec<_> = posibles.iter().filter(|q| q.1 != primera.1).collect();
        if !otras.is_empty() {
            puertas.push(*otras[sortear(azar, otras.len())?]);
        }
    }
    let pisos = if lote.nivel < 3 && sortear(azar, CON_PISO)? == 0 {
        2
    } else {
        1
    };
    let l = m.losa(lote.nivel);
    let delante = puertas
        .iter()
        .filter_map(|&(c, d)| m.vecina(c, d))
        .collect();
    let puertas: Vec<casa::Puerta> = puertas
        .iter()
        .map(|&(en, hacia)| casa::Puerta {
            en,
            hacia,
            hoja: Hoja::AVeces,
        })
        .collect();
    let hecha = casa::levantar(
        p,
        h,
        l,
        pisos,
        &puertas,
        (1, 2),
        Uso::Casa,
        pendientes,
        azar,
    )?;
    let huecos = hecha.huecos;
    Ok(Some(Casa {
        zona: h,
        nivel: lote.nivel,
        pisos,
        delante,
        huecos,
    }))
}

/// El techo de una casa de un piso junto a una meseta queda a la altura de
/// la calle de arriba: a veces se pasa; si no, un pretil lo corta. A veces,
/// una escalera de afuera sube de la calle a la terraza.
fn terraza(
    p: &mut Plano,
    m: &Mapa,
    casa: &Casa,
    ocupadas: &mut BTreeSet<(u16, u16)>,
    pendientes: &mut Vec<Pendiente>,
    azar: &mut dyn FuenteAzar,
) -> Result<(), ErrorEncuentro> {
    if casa.pisos != 1 {
        return Ok(());
    }
    let h = casa.zona;
    let l = m.losa(casa.nivel);
    let arriba = l + PISO + 1;
    let borde: Vec<(u16, u16)> = (h.x0..=h.x1)
        .flat_map(|x| (h.y0..=h.y1).map(move |y| (x, y)))
        .filter(|&(x, y)| x == h.x0 || x == h.x1 || y == h.y0 || y == h.y1)
        .collect();
    let mut pretil = BTreeSet::new();
    if sortear(azar, TERRAZA_ABIERTA)? != 0 {
        for &c in &borde {
            let junto = LADOS.iter().any(|&d| {
                m.vecina(c, d)
                    .is_some_and(|q| m.es_calle(q) && !m.es_escalon(q) && m.pie(q) == arriba)
            });
            if junto {
                p.poner(m.en(c, arriba), Celda::Muro);
                pretil.insert(c);
            }
        }
    }
    if sortear(azar, ESCALERA_AFUERA)? != 0 {
        return Ok(());
    }
    // De la calle, junto a la fachada: dos escalones en la calle y el
    // último sobre la pared. La calle de afuera de los escalones sigue libre.
    let mut posibles = vec![];
    for &w in &borde {
        // La pared compartida con una casa más alta no es terraza.
        if pretil.contains(&w) || casa.huecos.contains(&w) || !p.pisable(m.en(w, arriba)) {
            continue;
        }
        for d in LADOS {
            let Some(s2) = m.vecina(w, d) else { continue };
            for e in [(d.1, d.0), (-d.1, -d.0)] {
                let Some(s1) = m.vecina(s2, (-e.0, -e.1)) else {
                    continue;
                };
                let Some(s0) = m.vecina(s1, (-e.0, -e.1)) else {
                    continue;
                };
                let calle_libre = |c: (u16, u16)| {
                    m.es_calle(c)
                        && !m.es_escalon(c)
                        && m.nivel(c) == casa.nivel
                        && !ocupadas.contains(&c)
                };
                let pared = |c: (u16, u16)| {
                    m.vecina(c, (-d.0, -d.1))
                        .is_some_and(|q| h.contiene(q.0, q.1))
                };
                let carril = |c: (u16, u16)| m.vecina(c, d).is_some_and(calle_libre);
                if [s0, s1, s2].iter().all(|&c| calle_libre(c))
                    && pared(s1)
                    && carril(s1)
                    && carril(s2)
                {
                    posibles.push(([s0, s1, s2, w], d));
                }
            }
        }
    }
    if posibles.is_empty() {
        return Ok(());
    }
    let (s, d) = posibles[sortear(azar, posibles.len())?];
    ocupadas.extend([s[0], s[1], s[2]]);
    ocupadas.extend([s[1], s[2]].iter().filter_map(|&c| m.vecina(c, d)));
    let recorrido = s
        .iter()
        .zip(0u16..)
        .map(|(&c, k)| m.en(c, l + 1 + k))
        .collect();
    pendientes.push(Pendiente::Escalera {
        desde: None,
        hasta: None,
        recorrido,
    });
    Ok(())
}

/// Conecta lo pendiente cuando ya están los espacios de la calle.
pub(crate) fn conectar(
    p: &mut Plano,
    viejo: Viejo,
    azar: &mut dyn FuenteAzar,
) -> Result<(), ErrorEncuentro> {
    casa::conectar(p, viejo.pendientes, azar)
}
