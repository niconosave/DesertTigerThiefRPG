//! Barrio nuevo (diseño, 4.1, «Ciudad con relieve»; contrato 15, 4.5, plan
//! 075, tercera vuelta): a la manera de Atenas. Calles anchas y empedradas,
//! con un cordón en todo su límite; manzanas de dos hileras de lotes,
//! espalda con espalda, con la casa sobre la calle, un pasillo al costado y
//! el jardín en el fondo; casonas que cruzan la manzana; una plaza grande y
//! placitas entre las casas; a veces una barranca en el fondo de una
//! manzana.
use super::super::super::*;
use super::super::Uso;
use super::super::plano::{Plano, Zona};
use super::calles::entre;
use super::casa::{self, Hoja, PISO, Pendiente, Puerta};
use super::orilla::tabla;

/// Manzanas, medias manzanas y calles.
const MANZANA_ANCHO: (u16, u16) = (22, 28);
const MANZANA_ALTO: (u16, u16) = (20, 28);
const MEDIA: (u16, u16) = (10, 14);
const CALLE: (u16, u16) = (3, 4);
/// La calle del borde oeste, por donde se entra.
const CALLE_DEL_BORDE: u16 = 3;
/// Cuánto corre una franja de manzanas sus cortes, como mucho.
const CORRIMIENTO: usize = 3;
/// El fondo de cada hilera de una manzana entera.
const HILERA: (u16, u16) = (10, 14);
/// Lo mínimo de jardín detrás de una casa.
const JARDIN: u16 = 4;
/// Una de cada tantas casas tiene jardín; las demás se alargan hacia el
/// fondo y les queda un patio chico (contrato 15, plan 075, paso 7f).
const CON_JARDIN: usize = 2;
/// El fondo del patio de una casa sin jardín.
const PATIO: (u16, u16) = (1, 2);
/// El fondo que pide una casa mediana.
const FONDO_MEDIANA: u16 = 12;
/// Probabilidad, 1 de n, de dos niveles.
const DOS_NIVELES: usize = 2;
const ESCALINATAS: (u16, u16) = (1, 2);
/// Tabiques de una casa: de 3 a 5 piezas.
const TABIQUES: (usize, usize) = (2, 4);
/// Una pileta: ancho y alto.
const PILETA: ((u16, u16), (u16, u16)) = ((2, 4), (2, 3));
/// El ancho de la plaza grande, y lo menos que deja para la hilera de
/// tiendas.
const PLAZA: (u16, u16) = (10, 14);
const RESTO_DE_LA_PLAZA: u16 = 9;
/// La casona: el ancho de su lote y la probabilidad (1 de n) por manzana.
const CASONA: (u16, u16) = (15, 20);
const CASONA_POR_MANZANA: usize = 3;
/// Probabilidad, 1 de n, de una casa con tienda junto a la plaza.
const TIENDA: usize = 3;
/// Placitas por barrio, su ancho y sus bancos; cada cuántas casillas va
/// un árbol en la calle ancha.
const PLACITAS: (u16, u16) = (1, 3);
const PLACITA: (u16, u16) = (5, 8);
const BANCOS: (u16, u16) = (2, 4);
const ARBOLEDA: u16 = 4;

/// La clase de una casa.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Clase {
    Chica,
    Mediana,
    Casona,
}

impl Clase {
    /// Ancho (sobre la calle) y fondo, por fuera.
    fn medidas(self) -> ((u16, u16), (u16, u16)) {
        match self {
            Self::Chica => ((7, 8), (5, 6)),
            Self::Mediana => ((9, 11), (7, 8)),
            Self::Casona => ((11, 14), (8, 10)),
        }
    }
    /// Probabilidades, 1 de n (0, nunca): un piso más, tapia y pileta.
    fn con_piso(self) -> usize {
        match self {
            Self::Chica => 4,
            Self::Mediana => 2,
            Self::Casona => 1,
        }
    }
    fn tapia(self) -> usize {
        match self {
            Self::Chica => 5,
            Self::Mediana => 3,
            Self::Casona => 2,
        }
    }
    fn pileta(self) -> usize {
        match self {
            Self::Chica => 0,
            Self::Mediana => 6,
            Self::Casona => 2,
        }
    }
}

/// Una franja con sus filas de comienzo y fin.
type Fila = (Franja, u16, u16);
/// Una manzana: su franja, el número de su fila y su zona.
type Manzana = (Franja, usize, Zona);

/// Una franja de norte a sur.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Franja {
    Calle,
    /// Una sola hilera, cortada por el borde; `true` si da al sur.
    Media(bool),
    Entera,
}

/// Una hilera de lotes: su zona y hacia dónde queda su calle. `a` corre a
/// lo largo de la calle; `t` es el fondo, 0 junto a la calle.
#[derive(Clone, Copy, Debug)]
struct Hilera {
    zona: Zona,
    frente: (i32, i32),
    manzana: usize,
    de_la_plaza: bool,
}

impl Hilera {
    fn a_lo_largo(&self) -> (u16, u16) {
        if self.frente.1 != 0 {
            (self.zona.x0, self.zona.x1)
        } else {
            (self.zona.y0, self.zona.y1)
        }
    }
    fn fondo(&self) -> u16 {
        if self.frente.1 != 0 {
            self.zona.y1 - self.zona.y0 + 1
        } else {
            self.zona.x1 - self.zona.x0 + 1
        }
    }
    fn punto(&self, a: u16, t: u16) -> (u16, u16) {
        let z = self.zona;
        match self.frente {
            (0, 1) => (a, z.y1 - t),
            (0, _) => (a, z.y0 + t),
            (1, _) => (z.x1 - t, a),
            _ => (z.x0 + t, a),
        }
    }
    fn rect(&self, (a0, a1): (u16, u16), (t0, t1): (u16, u16)) -> Zona {
        let (x0, y0) = self.punto(a0, t0);
        let (x1, y1) = self.punto(a1, t1);
        Zona::nueva(x0.min(x1), y0.min(y1), x0.max(x1), y0.max(y1))
    }
}

/// Reparte `largo` entre tramos de medidas `(mínimo, máximo)`: empiezan
/// en su mínimo y crecen de a una casilla, al azar; lo que ni así entra va
/// al último.
fn repartir(
    azar: &mut dyn FuenteAzar,
    largo: u16,
    medidas: &[(u16, u16)],
) -> Result<Vec<u16>, ErrorEncuentro> {
    let mut v: Vec<u16> = medidas.iter().map(|m| m.0).collect();
    let mut sobra = largo.saturating_sub(v.iter().sum());
    while sobra > 0 {
        let crecen: Vec<usize> = (0..v.len()).filter(|&k| v[k] < medidas[k].1).collect();
        if crecen.is_empty() {
            break;
        }
        v[crecen[sortear(azar, crecen.len())?]] += 1;
        sobra -= 1;
    }
    if let Some(u) = v.last_mut() {
        *u += sobra;
    }
    Ok(v)
}

/// El barrio levantado: la plaza y lo que falta conectar.
pub(crate) struct Nuevo {
    pub plaza: Zona,
    pub z_plaza: u16,
    /// El lugar de honor, junto a la fuente.
    pub honor: (u16, u16),
    /// Lo que el mercado deja libre alrededor de la fuente.
    pub alrededor_de_la_fuente: Zona,
    /// La entrada, a nivel del plano.
    pub entrada: (u16, u16),
    pendientes: Vec<Pendiente>,
    /// Cada jardín abierto y cada placita, con su zona; los tapiados se
    /// cruzan por sus puertas, que van en `pendientes`.
    jardines: Vec<(IdEspacio, Zona)>,
    /// El río, si lo hay (plan 076).
    pub rio: Option<RioNuevo>,
}

/// El río del barrio nuevo: sus columnas y las filas de sus puentes, una
/// por cada calle de este a oeste.
pub(crate) struct RioNuevo {
    pub columnas: (u16, u16),
    pub puentes: Vec<(u16, u16)>,
}

/// Una tapia por poner cuando ya están todas las casas: el lote, su casa,
/// su losa, su jardín y dónde van sus puertas.
struct Tapia {
    lote: Zona,
    casa: Zona,
    l: u16,
    jardin: IdEspacio,
    huecos: Vec<(u16, u16)>,
}

/// Las dos casillas de la pared de `casa` que da hacia `d`, al azar.
fn pared(
    casa: Zona,
    d: (i32, i32),
    azar: &mut dyn FuenteAzar,
) -> Result<Vec<(u16, u16)>, ErrorEncuentro> {
    Ok(match d {
        (0, -1) | (0, 1) => {
            let y = if d.1 < 0 { casa.y0 } else { casa.y1 };
            let x = entre(azar, (casa.x0 + 1, casa.x1 - 2))?;
            vec![(x, y), (x + 1, y)]
        }
        _ => {
            let x = if d.0 < 0 { casa.x0 } else { casa.x1 };
            let y = entre(azar, (casa.y0 + 1, casa.y1 - 2))?;
            vec![(x, y), (x, y + 1)]
        }
    })
}

/// Un paso hacia `d`, si no sale de la zona `z`.
fn paso(z: Zona, (x, y): (u16, u16), d: (i32, i32)) -> Option<(u16, u16)> {
    let x = u16::try_from(i32::from(x) + d.0).ok()?;
    let y = u16::try_from(i32::from(y) + d.1).ok()?;
    z.contiene(x, y).then_some((x, y))
}

/// Levanta el barrio nuevo en `tierra` (ya es suelo del nivel del plano),
/// con la entrada en el borde oeste. Con `plaza_al_agua`, la plaza va en
/// la primera franja; `con_agua`, el norte da a la orilla.
///
/// Con `palacio` (la última columna de las manzanas y la fila de la calle
/// por donde llega el grupo), es el barrio frente al palacio (plan 075,
/// paso 9b): una manzana partida por esa calle, con las hileras de norte a
/// sur, una que da a la calle del borde oeste y otra a la avenida, sin
/// plaza, placitas, casonas ni barranca.
///
/// Con `rio` (su ancho y su agua), el río toma la calle de norte a sur del
/// medio y cada calle de este a oeste lo cruza por un puente; no hay
/// barranca (plan 076). La tierra ya trae el ancho del río y uno más.
#[allow(clippy::too_many_arguments)]
pub(crate) fn levantar(
    p: &mut Plano,
    tierra: Zona,
    plaza_al_agua: bool,
    con_agua: bool,
    fertil: bool,
    palacio: Option<(u16, u16)>,
    rio: Option<(u16, Agua)>,
    azar: &mut dyn FuenteAzar,
) -> Result<Nuevo, ErrorEncuentro> {
    // (franja, número de fila, zona) de cada manzana.
    type Trazo = (Vec<Fila>, Vec<Manzana>, Option<(u16, u16)>);
    let (filas, manzanas, rio_cols): Trazo = if let Some((ultima, cruce)) = palacio {
        let x0 = tierra.x0 + CALLE_DEL_BORDE;
        (
            vec![],
            vec![
                (
                    Franja::Entera,
                    0,
                    Zona::nueva(x0, tierra.y0, ultima, cruce - 2),
                ),
                (
                    Franja::Entera,
                    1,
                    Zona::nueva(x0, cruce + 2, ultima, tierra.y1),
                ),
            ],
            None,
        )
    } else {
        // De norte a sur: con agua, una calle junto a la orilla; si no, media
        // manzana. Después, tantas manzanas enteras como entren, y al final
        // una calle y media manzana.
        let patron = |n: usize| -> Vec<Franja> {
            let mut v = vec![if con_agua {
                Franja::Calle
            } else {
                Franja::Media(true)
            }];
            for _ in 0..n {
                v.push(Franja::Calle);
                v.push(Franja::Entera);
            }
            if con_agua {
                v.remove(1);
            }
            v.push(Franja::Calle);
            v.push(Franja::Media(false));
            v
        };
        let medida = |f: Franja| match f {
            Franja::Calle => CALLE,
            Franja::Media(_) => MEDIA,
            Franja::Entera => MANZANA_ALTO,
        };
        let alto = tierra.y1 - tierra.y0 + 1;
        let mut n = 1;
        while patron(n + 1).iter().map(|&f| medida(f).0).sum::<u16>() <= alto {
            n += 1;
        }
        let franjas = patron(n);
        let medidas: Vec<(u16, u16)> = franjas.iter().map(|&f| medida(f)).collect();
        let mut filas = vec![];
        let mut y = tierra.y0;
        for (f, m) in franjas.iter().zip(repartir(azar, alto, &medidas)?) {
            filas.push((*f, y, y + m - 1));
            y += m;
        }
        // De oeste a este: la calle del borde y manzanas separadas por calles.
        // Con río, se cuentan sin él: toma el lugar de la calle del medio,
        // ensanchada para que, con el corrimiento de las franjas, le queden
        // paseos de 1 a 3 a cada lado.
        let ancho = tierra.x1 - tierra.x0 + 1;
        let base = ancho - rio.map_or(0, |(w, _)| w + 1);
        let mut columnas_m = vec![(CALLE_DEL_BORDE, CALLE_DEL_BORDE), MANZANA_ANCHO];
        while columnas_m.iter().map(|m| m.0).sum::<u16>() + CALLE.0 + MANZANA_ANCHO.0 <= base {
            columnas_m.push(CALLE);
            columnas_m.push(MANZANA_ANCHO);
        }
        let calles = (columnas_m.len() - 2) / 2;
        let hueco = match rio {
            Some(_) if calles == 0 => {
                return Err("el barrio nuevo no tiene por dónde pasar el río".into());
            }
            Some((w, _)) => Some((2 * calles.div_ceil(2), w)),
            None => None,
        };
        if let Some((g, w)) = hueco {
            columnas_m[g] = (w + 4, w + 4);
        }
        let mut columnas = vec![];
        let mut rio_cols = None;
        let mut x = tierra.x0;
        for (k, m) in repartir(azar, ancho, &columnas_m)?.into_iter().enumerate() {
            if k % 2 == 1 {
                columnas.push((x, (x + m - 1).min(tierra.x1)));
            }
            if let Some((g, w)) = hueco
                && k == g
            {
                rio_cols = Some((x + 3, x + w + 2));
            }
            x += m;
        }
        // Las manzanas, con el corrimiento de su franja: (franja, número de
        // fila, zona).
        let mut manzanas: Vec<(Franja, usize, Zona)> = vec![];
        for (banda, &(f, y0, y1)) in filas.iter().enumerate() {
            if f == Franja::Calle {
                continue;
            }
            let corrido = sortear(azar, CORRIMIENTO)? as u16;
            for &(x0, x1) in &columnas {
                let (x0, x1) = (x0 + corrido, (x1 + corrido).min(tierra.x1));
                if x0 <= x1 {
                    manzanas.push((f, banda, Zona::nueva(x0, y0, x1, y1)));
                }
            }
        }
        (filas, manzanas, rio_cols)
    };
    let en_alguna = |x: u16, y: u16| manzanas.iter().any(|(_, _, z)| z.contiene(x, y));
    let enteras: Vec<usize> = (0..manzanas.len())
        .filter(|&k| manzanas[k].0 == Franja::Entera)
        .collect();
    let primera_entera = enteras.first().map(|&k| manzanas[k].1);
    // La plaza grande: una manzana entera de la mitad este; al agua, de la
    // primera franja de manzanas enteras.
    // Sin mar, al agua es junto al río: la manzana pegada a su paseo este.
    let mitad = (tierra.x0 + tierra.x1) / 2;
    let al_rio = plaza_al_agua && !con_agua && rio_cols.is_some();
    let posibles = |k: &usize| match rio_cols {
        Some((_, rb)) if al_rio => (rb + 1..=rb + 4).contains(&manzanas[*k].2.x0),
        _ => !plaza_al_agua || Some(manzanas[*k].1) == primera_entera,
    };
    let candidatas: Vec<usize> = enteras
        .iter()
        .copied()
        .filter(|k| posibles(k) && (al_rio || manzanas[*k].2.x0 > mitad))
        .collect();
    let k_plaza = if palacio.is_some() {
        None
    } else if candidatas.is_empty() {
        Some(
            enteras
                .iter()
                .copied()
                .filter(posibles)
                .max_by_key(|&k| manzanas[k].2.x1)
                .ok_or("el barrio nuevo no tiene manzanas enteras")?,
        )
    } else {
        Some(candidatas[sortear(azar, candidatas.len())?])
    };
    let mut hileras: Vec<Hilera> = vec![];
    let mut mz = None;
    let mut plaza = None;
    if let Some(k_plaza) = k_plaza {
        let m = manzanas[k_plaza].2;
        mz = Some(m);
        let mz = m;
        let ancho_mz = mz.x1 - mz.x0 + 1;
        let pw = entre(azar, PLAZA)?.min(ancho_mz);
        plaza = Some(if ancho_mz >= pw + RESTO_DE_LA_PLAZA {
            // Lo que queda es una hilera de tiendas que dan a la plaza; junto
            // al río, la plaza va de su lado.
            if !al_rio && sortear(azar, 2)? == 0 {
                hileras.push(Hilera {
                    zona: Zona::nueva(mz.x0, mz.y0, mz.x1 - pw, mz.y1),
                    frente: (1, 0),
                    manzana: k_plaza,
                    de_la_plaza: true,
                });
                Zona::nueva(mz.x1 + 1 - pw, mz.y0, mz.x1, mz.y1)
            } else {
                hileras.push(Hilera {
                    zona: Zona::nueva(mz.x0 + pw, mz.y0, mz.x1, mz.y1),
                    frente: (-1, 0),
                    manzana: k_plaza,
                    de_la_plaza: true,
                });
                Zona::nueva(mz.x0, mz.y0, mz.x0 + pw - 1, mz.y1)
            }
        } else {
            mz
        });
    }
    // Las casonas: cada manzana entera, 1 de 3; si no salió ninguna, la
    // más grande. Su lote cruza la manzana de calle a calle.
    let otras: Vec<usize> = enteras
        .iter()
        .copied()
        .filter(|&k| palacio.is_none() && Some(k) != k_plaza)
        .collect();
    let mut con_casona: Vec<usize> = vec![];
    for &k in &otras {
        if sortear(azar, CASONA_POR_MANZANA)? == 0 {
            con_casona.push(k);
        }
    }
    let mayor = otras.iter().copied().max_by_key(|&k| {
        let z = manzanas[k].2;
        (z.x1 - z.x0 + 1) * (z.y1 - z.y0 + 1)
    });
    if let Some(k) = mayor.filter(|_| con_casona.is_empty()) {
        con_casona.push(k);
    }
    let mut casonas: Vec<(usize, Zona)> = vec![];
    for &k in &con_casona {
        let m = manzanas[k].2;
        let largo = m.x1 - m.x0 + 1;
        if largo < CASONA.0 {
            continue;
        }
        let mut cw = entre(azar, (CASONA.0, CASONA.1.min(largo)))?;
        // Si al costado no entra un lote, la casona ocupa todo el ancho.
        if largo - cw < Clase::Chica.medidas().0.0 + 1 {
            cw = largo;
        }
        // A cada lado, nada o lugar para un lote.
        let mut lugares = vec![m.x0, m.x1 + 1 - cw];
        if largo >= cw + 16 {
            lugares.extend(m.x0 + 8..=m.x1 + 1 - cw - 8);
        }
        let c0 = lugares[sortear(azar, lugares.len())?];
        casonas.push((k, Zona::nueva(c0, m.y0, c0 + cw - 1, m.y1)));
    }
    // El fondo de las hileras de cada franja de manzanas enteras: una
    // misma línea para toda la franja.
    let mut linea_del_fondo: Vec<(usize, u16)> = vec![];
    for (banda, &(f, y0, y1)) in filas.iter().enumerate() {
        if f == Franja::Entera {
            let h = y1 - y0 + 1;
            let lo = HILERA.0.max(h.saturating_sub(HILERA.1));
            let hi = HILERA.1.min(h.saturating_sub(HILERA.0)).max(lo);
            linea_del_fondo.push((banda, y0 + entre(azar, (lo, hi))?));
        }
    }
    let fondo_de = |banda: usize| {
        linea_del_fondo
            .iter()
            .find(|(b, _)| *b == banda)
            .map(|(_, y)| *y)
    };
    // Dos niveles: la barranca es la línea del fondo de una franja de
    // manzanas enteras. La plaza y las casonas de esa franja quedan
    // enteras abajo.
    let mut ym = None;
    let mut bajas: Vec<Zona> = vec![];
    let mut tramos: Vec<u16> = vec![];
    if rio_cols.is_none() && sortear(azar, DOS_NIVELES)? == 0 && !linea_del_fondo.is_empty() {
        let (banda, y) = linea_del_fondo[sortear(azar, linea_del_fondo.len())?];
        let calle = |x: u16| (y - 1..=y + 2).all(|yy| tierra.contiene(x, yy) && !en_alguna(x, yy));
        let mut x = tierra.x0;
        while x + 2 <= tierra.x1 {
            if (x..x + 3).all(calle) {
                tramos.push(x);
                x += 3;
                while x <= tierra.x1 && calle(x) {
                    x += 1;
                }
            } else {
                x += 1;
            }
        }
        if !tramos.is_empty() {
            ym = Some(y);
            for &(k, z) in &casonas {
                if manzanas[k].1 == banda {
                    bajas.push(z);
                }
            }
            if let (Some(k), Some(z)) = (k_plaza, mz)
                && manzanas[k].1 == banda
            {
                bajas.push(z);
            }
        }
    }
    let nivel_de = |x: u16, y: u16| {
        if ym.is_some_and(|m| y >= m) && !bajas.iter().any(|b| b.contiene(x, y)) {
            2u16
        } else {
            1
        }
    };
    let nivel_base = p.nivel;
    let losa = |x: u16, y: u16| nivel_base + PISO * (nivel_de(x, y) - 1);
    for y in tierra.y0..=tierra.y1 {
        for x in tierra.x0..=tierra.x1 {
            p.rellenar_sobre(Zona::casilla(x, y), Celda::Suelo, losa(x, y));
        }
    }
    // El río, hundido, con un puente recto en cada calle de este a oeste.
    let puentes: Vec<(u16, u16)> = filas
        .iter()
        .filter(|f| f.0 == Franja::Calle)
        .map(|f| (f.1, f.2))
        .collect();
    if let (Some((ra, rb)), Some((_, agua))) = (rio_cols, rio) {
        for y in tierra.y0..=tierra.y1 {
            for x in ra..=rb {
                p.inundar(Zona::casilla(x, y), nivel_base - 2, 2, agua);
                if puentes.iter().any(|&(a, b)| (a..=b).contains(&y)) {
                    tabla(p, x, y);
                }
            }
        }
    }
    let en_rio = |x: u16| rio_cols.is_some_and(|(a, b)| (a..=b).contains(&x));
    // La entrada, en la calle del borde oeste, en el medio de lo de abajo.
    let entrada = match palacio {
        Some((_, cruce)) => (tierra.x0, cruce),
        None => (tierra.x0, (tierra.y0 + ym.map_or(tierra.y1, |m| m - 1)) / 2),
    };
    // Sin plaza (frente al palacio), lo que se devuelve de ella es la
    // entrada.
    let (zona_plaza, honor, alrededor_de_la_fuente, lp) = match plaza {
        Some(plaza) => {
            // La fuente: un pilón de 3 × 3 de agua honda con una columna en el
            // medio, y cuatro bancos alrededor. El lugar de honor, entre el pilón
            // y el banco del oeste, del lado de la entrada.
            let (cx, cy) = ((plaza.x0 + plaza.x1) / 2, (plaza.y0 + plaza.y1) / 2);
            let lp = losa(cx, cy);
            for y in cy - 1..=cy + 1 {
                for x in cx - 1..=cx + 1 {
                    if (x, y) != (cx, cy) {
                        p.inundar(Zona::casilla(x, y), lp - 2, 2, Agua::Estancada);
                    }
                }
            }
            p.poner(
                Posicion {
                    x: cx,
                    y: cy,
                    z: lp + 1,
                },
                Celda::Muro,
            );
            p.adorno(
                Posicion {
                    x: cx,
                    y: cy,
                    z: lp + 2,
                },
                Adorno::Fuente,
            );
            for (x, y) in [(cx - 3, cy), (cx + 3, cy), (cx, cy - 3), (cx, cy + 3)] {
                p.adorno(Posicion { x, y, z: lp + 1 }, Adorno::Banco);
            }
            let honor = (cx - 2, cy);
            let alrededor_de_la_fuente = Zona::nueva(cx - 5, cy.saturating_sub(5), cx + 5, cy + 5);
            (plaza, honor, alrededor_de_la_fuente, lp)
        }
        None => {
            let e = Zona::casilla(entrada.0, entrada.1);
            (e, entrada, e, losa(entrada.0, entrada.1))
        }
    };
    let mut pendientes = vec![];
    let mut escalones: Vec<(u16, u16)> = vec![];
    // Las escalinatas: tres carriles rectos en calles que cruzan la
    // barranca.
    if let Some(ym) = ym {
        let z1 = p.nivel + 1;
        for _ in 0..entre(azar, ESCALINATAS)? {
            if tramos.is_empty() {
                break;
            }
            let x = tramos.remove(sortear(azar, tramos.len())?);
            for c in x..x + 3 {
                for k in 0..4 {
                    escalones.push((c, ym - 1 + k));
                }
                let recorrido = (0..4)
                    .map(|k| Posicion {
                        x: c,
                        y: ym - 1 + k,
                        z: z1 + k,
                    })
                    .collect();
                pendientes.push(Pendiente::Escalera {
                    desde: None,
                    hasta: None,
                    recorrido,
                });
            }
        }
    }

    // Frente al palacio, una misma línea del fondo para las dos manzanas.
    let fondo_palacio = match manzanas.first() {
        Some(&(_, _, m)) if palacio.is_some() => {
            let w = m.x1 - m.x0 + 1;
            let lo = HILERA.0.max(w.saturating_sub(HILERA.1));
            let hi = HILERA.1.min(w.saturating_sub(HILERA.0)).max(lo);
            m.x0 + entre(azar, (lo, hi))?
        }
        _ => 0,
    };
    // Las hileras: la de la plaza ya está; cada manzana entera tiene dos,
    // partidas por su casona; la media manzana, una.
    for (k, &(f, banda, m)) in manzanas.iter().enumerate() {
        if Some(k) == k_plaza {
            continue;
        }
        let partes: Vec<(Zona, (i32, i32))> = match f {
            Franja::Media(al_sur) => vec![(m, if al_sur { (0, 1) } else { (0, -1) })],
            // Frente al palacio: el fondo corre de norte a sur.
            _ if palacio.is_some() => {
                let x = fondo_palacio;
                vec![
                    (Zona::nueva(m.x0, m.y0, x - 1, m.y1), (-1, 0)),
                    (Zona::nueva(x, m.y0, m.x1, m.y1), (1, 0)),
                ]
            }
            _ => {
                let y = fondo_de(banda).unwrap_or((m.y0 + m.y1) / 2);
                vec![
                    (Zona::nueva(m.x0, m.y0, m.x1, y - 1), (0, -1)),
                    (Zona::nueva(m.x0, y, m.x1, m.y1), (0, 1)),
                ]
            }
        };
        let casona = casonas.iter().find(|(c, _)| *c == k).map(|(_, z)| *z);
        for (z, frente) in partes {
            let tramos_x = match casona {
                Some(c) => vec![(z.x0, c.x0.wrapping_sub(1)), (c.x1 + 1, z.x1)],
                None => vec![(z.x0, z.x1)],
            };
            for (x0, x1) in tramos_x {
                if x0 <= x1 && x1 <= z.x1 && x0 >= z.x0 {
                    hileras.push(Hilera {
                        zona: Zona::nueva(x0, z.y0, x1, z.y1),
                        frente,
                        manzana: k,
                        de_la_plaza: false,
                    });
                }
            }
        }
    }
    // Las placitas: de 1 a 3, en hileras distintas, fuera de la manzana de
    // la plaza y de las de una casona.
    let mut para_placita: Vec<usize> = (0..hileras.len())
        .filter(|&k| {
            let h = hileras[k];
            let (a0, a1) = h.a_lo_largo();
            !h.de_la_plaza
                && !casonas.iter().any(|(c, _)| *c == h.manzana)
                && a1 - a0 + 1 >= PLACITA.0
        })
        .collect();
    let mut con_placita = vec![];
    let cuantas = if palacio.is_some() {
        0
    } else {
        entre(azar, PLACITAS)?
    };
    for _ in 0..cuantas {
        if para_placita.is_empty() {
            break;
        }
        con_placita.push(para_placita.remove(sortear(azar, para_placita.len())?));
    }

    // De quién es cada casilla: 0 la calle, k + 1 el lote k, -(k + 1) la
    // placita k. `fondo`, lo de detrás de cada casa.
    let (ancho_p, alto_p) = (usize::from(p.ancho), usize::from(p.alto));
    let indice = |x: u16, y: u16| usize::from(y) * ancho_p + usize::from(x);
    let mut dueno = vec![0i32; ancho_p * alto_p];
    let mut fondo = vec![false; ancho_p * alto_p];
    let mut lotes = 0i32;
    let mut placitas = 0i32;
    let mut jardines = vec![];
    let mut tapias: Vec<Tapia> = vec![];
    let mut puertas_puestas: Vec<(u16, u16)> = vec![];
    // Cerca de la plaza: a lo sumo una calle de distancia de su manzana.
    let cerca = mz.map(|mz| {
        Zona::nueva(
            mz.x0.saturating_sub(CALLE.1),
            mz.y0.saturating_sub(CALLE.1),
            mz.x1 + CALLE.1,
            mz.y1 + CALLE.1,
        )
    });
    let es_calle = |(x, y): (i32, i32)| -> bool {
        x >= i32::from(tierra.x0)
            && y >= i32::from(tierra.y0)
            && x <= i32::from(tierra.x1)
            && y <= i32::from(tierra.y1)
            && !en_alguna(x as u16, y as u16)
    };
    for (k_hilera, h) in hileras.iter().enumerate() {
        let (a0, a1) = h.a_lo_largo();
        let largo = a1 - a0 + 1;
        let d_h = h.fondo();
        // Los lotes a lo largo, cada uno con su clase y el ancho de su
        // casa; lo que sobra agranda los pasillos.
        let mut placita_w = if con_placita.contains(&k_hilera) {
            Some(entre(azar, PLACITA)?.min(largo))
        } else {
            None
        };
        let mut resto = largo - placita_w.unwrap_or(0);
        let mut anchos: Vec<(Clase, u16)> = vec![];
        while resto > Clase::Chica.medidas().0.0 {
            let mut clases = vec![Clase::Chica];
            if d_h >= FONDO_MEDIANA && resto > Clase::Mediana.medidas().0.0 {
                clases.push(Clase::Mediana);
            }
            let c = clases[sortear(azar, clases.len())?];
            let ((w0, w1), _) = c.medidas();
            let w = entre(azar, (w0, w1.min(resto - 1)))?;
            anchos.push((c, w));
            resto -= w + 1;
        }
        let mut pasillos = vec![1u16; anchos.len()];
        if anchos.is_empty() {
            if let Some(w) = placita_w.as_mut() {
                *w += resto;
            }
        } else {
            for _ in 0..resto {
                let k = sortear(azar, pasillos.len())?;
                pasillos[k] += 1;
            }
        }
        // El orden: la placita en un lugar al azar entre los lotes.
        let donde_placita = sortear(azar, anchos.len() + 1)?;
        let pasillo_al_final = sortear(azar, 2)? == 0;
        let mut a = a0;
        for item in 0..=anchos.len() {
            if let Some(w) = placita_w.filter(|_| item == donde_placita) {
                {
                    let z = h.rect((a, a + w - 1), (0, d_h - 1));
                    let (qx, qy) = ((z.x0 + z.x1) / 2, (z.y0 + z.y1) / 2);
                    let l = losa(qx, qy);
                    let e = p.espacio_entre("placita", z, l + 1, l + PISO);
                    p.uso(e, Uso::Plaza);
                    jardines.push((e, z));
                    placitas += 1;
                    for y in z.y0..=z.y1 {
                        for x in z.x0..=z.x1 {
                            dueno[indice(x, y)] = -placitas;
                        }
                    }
                    let centro = if sortear(azar, 2)? == 0 {
                        Adorno::Fuente
                    } else if fertil {
                        Adorno::Frutal
                    } else {
                        Adorno::Palmera
                    };
                    p.adorno(
                        Posicion {
                            x: qx,
                            y: qy,
                            z: l + 1,
                        },
                        centro,
                    );
                    let mut lugares: Vec<(u16, u16)> =
                        [(qx - 2, qy), (qx + 2, qy), (qx, qy - 2), (qx, qy + 2)]
                            .into_iter()
                            .filter(|&(x, y)| z.contiene(x, y))
                            .collect();
                    for _ in 0..entre(azar, BANCOS)? {
                        if lugares.is_empty() {
                            break;
                        }
                        let (x, y) = lugares.remove(sortear(azar, lugares.len())?);
                        p.adorno(Posicion { x, y, z: l + 1 }, Adorno::Banco);
                    }
                    a += w;
                }
            }
            let Some(&(clase, w)) = anchos.get(item) else {
                continue;
            };
            let pasillo = pasillos.get(item).copied().unwrap_or(1);
            let (la0, la1) = (a, a + w + pasillo - 1);
            a = la1 + 1;
            let casa_a = if pasillo_al_final {
                (la0, la0 + w - 1)
            } else {
                (la0 + pasillo, la1)
            };
            let lote = h.rect((la0, la1), (0, d_h - 1));
            let (fx, fy) = h.punto((la0 + la1) / 2, 0);
            let calle_de_enfrente = (i32::from(fx) + h.frente.0, i32::from(fy) + h.frente.1);
            let tienda = h.de_la_plaza
                || (cerca.is_some_and(|c| {
                    c.contiene(calle_de_enfrente.0 as u16, calle_de_enfrente.1 as u16)
                }) && sortear(azar, TIENDA)? == 0);
            // Un pasillo en la punta que da a una calle no se cierra: sin
            // tapia.
            let punta = if pasillo_al_final { la1 } else { la0 };
            let mas_alla = if pasillo_al_final {
                punta + 1
            } else {
                punta.wrapping_sub(1)
            };
            let (px, py) = h.punto(mas_alla, 0);
            let pasillo_a_la_calle =
                (punta == a1 || punta == a0) && es_calle((i32::from(px), i32::from(py)));
            let con_jardin = sortear(azar, CON_JARDIN)? == 0;
            let tapia =
                con_jardin && !tienda && !pasillo_a_la_calle && sortear(azar, clase.tapia())? == 0;
            let retiro = if tienda || tapia {
                0
            } else {
                entre(azar, (0, 1))?
            };
            let (_, (d0, d1)) = clase.medidas();
            let dmax = d1.min(d_h.saturating_sub(retiro + JARDIN));
            let d = if !con_jardin && d_h > retiro + PATIO.1 + d0 {
                // La casa sigue hasta el fondo, con un patio chico detrás.
                d_h - retiro - entre(azar, PATIO)?
            } else if dmax >= d0 {
                entre(azar, (d0, dmax))?
            } else {
                dmax.max(3)
            };
            let casa_z = h.rect(casa_a, (retiro, retiro + d - 1));
            let l = losa(fx, fy);
            let porton = pared(casa_z, h.frente, azar)?;
            let hoja = if tienda { Hoja::Sin } else { Hoja::Siempre };
            let mut puertas: Vec<Puerta> = porton
                .iter()
                .map(|&en| Puerta {
                    en,
                    hacia: h.frente,
                    hoja,
                })
                .collect();
            let atras = (-h.frente.0, -h.frente.1);
            puertas.push(Puerta {
                en: pared(casa_z, atras, azar)?[0],
                hacia: atras,
                hoja: Hoja::AVeces,
            });
            puertas_puestas.extend(puertas.iter().map(|q| q.en));
            let (pisos, uso) = if tienda {
                (2, Uso::Tienda)
            } else if sortear(azar, clase.con_piso())? == 0 {
                (2, Uso::Casa)
            } else {
                (1, Uso::Casa)
            };
            casa::levantar(
                p,
                casa_z,
                l,
                pisos,
                &puertas,
                TABIQUES,
                uso,
                &mut pendientes,
                azar,
            )?;
            if tienda {
                tienda_afuera(p, porton[0], h.frente, l);
            }
            let jardin = if con_jardin {
                pileta(p, lote, casa_z, clase, tapia, l, azar)?;
                let jardin = p.espacio_entre("jardín", lote, l + 1, l + PISO);
                p.uso(jardin, Uso::Jardin);
                jardin
            } else {
                let patio = p.espacio_entre("patio trasero", lote, l + 1, l + PISO);
                p.uso(patio, Uso::Patio);
                patio
            };
            lotes += 1;
            for aa in la0..=la1 {
                for t in 0..d_h {
                    let (x, y) = h.punto(aa, t);
                    dueno[indice(x, y)] = lotes;
                    // El cerco va del lado del jardín: el patio no lo lleva.
                    fondo[indice(x, y)] = con_jardin && t >= retiro + d;
                }
            }
            if tapia {
                // La puerta de la tapia cierra el pasillo, sobre la calle.
                let pas = if pasillo_al_final {
                    (la0 + w, la1)
                } else {
                    (la0, la0 + pasillo - 1)
                };
                let hueco = h.punto(entre(azar, pas)?, 0);
                tapias.push(Tapia {
                    lote,
                    casa: casa_z,
                    l,
                    jardin,
                    huecos: vec![hueco],
                });
            } else {
                jardines.push((jardin, lote));
            }
        }
    }
    // Las casonas: la casa contra una de las dos calles, con jardín al
    // costado y detrás, hasta la calle de enfrente.
    for &(_, lote) in &casonas {
        // Abajo de la barranca, la calle de atrás queda más alta: da al
        // norte.
        let baja = bajas.contains(&lote);
        let frente = if baja || sortear(azar, 2)? == 0 {
            (0, -1)
        } else {
            (0, 1)
        };
        let h = Hilera {
            zona: lote,
            frente,
            manzana: 0,
            de_la_plaza: false,
        };
        let (a0, a1) = h.a_lo_largo();
        let d_h = h.fondo();
        let tapia = sortear(azar, Clase::Casona.tapia())? == 0;
        let margen = if tapia { 2 } else { 1 };
        let ((w0, w1), (d0, d1)) = Clase::Casona.medidas();
        let w = entre(azar, (w0, w1.min(a1 - a0 + 1 - 2 * margen)))?;
        let ca0 = entre(azar, (a0 + margen, a1 + 1 - margen - w))?;
        let retiro = entre(azar, (1, 2))? + u16::from(tapia);
        let d = entre(azar, (d0, d1.min(d_h - retiro - JARDIN)))?;
        let casa_z = h.rect((ca0, ca0 + w - 1), (retiro, retiro + d - 1));
        let (fx, fy) = h.punto(ca0, 0);
        let l = losa(fx, fy);
        let porton = pared(casa_z, frente, azar)?;
        let atras = (-frente.0, -frente.1);
        let mut puertas: Vec<Puerta> = if tapia {
            vec![Puerta {
                en: porton[0],
                hacia: frente,
                hoja: Hoja::AVeces,
            }]
        } else {
            porton
                .iter()
                .map(|&en| Puerta {
                    en,
                    hacia: frente,
                    hoja: Hoja::Siempre,
                })
                .collect()
        };
        puertas.push(Puerta {
            en: pared(casa_z, atras, azar)?[0],
            hacia: atras,
            hoja: Hoja::AVeces,
        });
        puertas_puestas.extend(puertas.iter().map(|q| q.en));
        casa::levantar(
            p,
            casa_z,
            l,
            2,
            &puertas,
            TABIQUES,
            Uso::Casa,
            &mut pendientes,
            azar,
        )?;
        pileta(p, lote, casa_z, Clase::Casona, tapia, l, azar)?;
        let jardin = p.espacio_entre("jardín", lote, l + 1, l + PISO);
        p.uso(jardin, Uso::Jardin);
        lotes += 1;
        for aa in a0..=a1 {
            for t in 0..d_h {
                let (x, y) = h.punto(aa, t);
                dueno[indice(x, y)] = lotes;
                fondo[indice(x, y)] = t >= retiro;
            }
        }
        if tapia {
            // El portón en la tapia, frente a la puerta de la casa; a veces
            // una puerta de servicio sobre la calle de atrás.
            let mut huecos: Vec<(u16, u16)> = porton.iter().map(|&(x, _)| h.punto(x, 0)).collect();
            if !baja && sortear(azar, 2)? == 0 {
                huecos.push(h.punto(entre(azar, (a0 + 2, a1 - 2))?, d_h - 1));
            }
            tapias.push(Tapia {
                lote,
                casa: casa_z,
                l,
                jardin,
                huecos,
            });
        } else {
            jardines.push((jardin, lote));
        }
    }
    // Las tapias, cuando ya están todas las casas: todo el borde del lote
    // que no es casa, salvo donde afuera ya hay pared y en sus puertas.
    for t in tapias {
        let z = t.lote;
        for y in z.y0..=z.y1 {
            for x in z.x0..=z.x1 {
                if t.casa.contiene(x, y) || t.huecos.contains(&(x, y)) {
                    continue;
                }
                let afuera: Vec<(i32, i32)> = casa::LADOS
                    .iter()
                    .copied()
                    .filter(|&d| paso(z, (x, y), d).is_none())
                    .collect();
                if afuera.is_empty() {
                    continue;
                }
                let cerrado = afuera.iter().all(|&d| {
                    paso(tierra, (x, y), d).is_some_and(|(ax, ay)| {
                        p.celda(Posicion {
                            x: ax,
                            y: ay,
                            z: t.l + 1,
                        }) == Some(Celda::Muro)
                    })
                });
                if cerrado {
                    continue;
                }
                for zz in t.l + 1..=t.l + 2 {
                    p.poner(Posicion { x, y, z: zz }, Celda::Muro);
                }
            }
        }
        for &(x, y) in &t.huecos {
            puertas_puestas.push((x, y));
            pendientes.push(Pendiente::Puerta {
                casa: t.jardin,
                en: Posicion { x, y, z: t.l + 1 },
                hoja: Hoja::Siempre,
            });
        }
    }
    // Los cercos: entre dos lotes, o un lote y una placita, va un muro bajo
    // en el lado del jardín de atrás.
    for y in tierra.y0..=tierra.y1 {
        for x in tierra.x0..=tierra.x1 {
            for d in [(1, 0), (0, 1)] {
                let Some((bx, by)) = paso(tierra, (x, y), d) else {
                    continue;
                };
                let (oa, ob) = (dueno[indice(x, y)], dueno[indice(bx, by)]);
                if oa == ob || oa == 0 || ob == 0 {
                    continue;
                }
                let (za, zb) = (losa(x, y) + 1, losa(bx, by) + 1);
                let qa = Posicion { x, y, z: za };
                let qb = Posicion {
                    x: bx,
                    y: by,
                    z: zb,
                };
                if za != zb || !p.pisable(qa) || !p.pisable(qb) {
                    continue;
                }
                if oa > 0 && fondo[indice(x, y)] {
                    p.poner(qa, Celda::Muro);
                } else if ob > 0 && fondo[indice(bx, by)] {
                    p.poner(qb, Celda::Muro);
                }
            }
        }
    }
    // Los árboles de las calles anchas, de un lado, y un farol en cada
    // cruce: lejos de las puertas, las escalinatas, la entrada y la plaza.
    let en_plaza = |x: u16, y: u16| plaza.is_some_and(|z| z.contiene(x, y));
    let en_manzana = |x: u16, y: u16| en_alguna(x, y) && !en_plaza(x, y);
    let libre_para = |x: u16, y: u16| {
        tierra.contiene(x, y)
            && !en_manzana(x, y)
            && !en_rio(x)
            && !en_plaza(x, y)
            && (x, y) != entrada
            && !puertas_puestas
                .iter()
                .chain(escalones.iter())
                .any(|&(a, b)| a.abs_diff(x) <= 1 && b.abs_diff(y) <= 1)
    };
    let arbol = if fertil {
        Adorno::Frutal
    } else {
        Adorno::Palmera
    };
    let ancho_calle = |x: u16, y: u16, d: (u16, u16)| {
        let mut n = 0;
        let (mut cx, mut cy) = (x, y);
        while tierra.contiene(cx, cy) && !en_manzana(cx, cy) && !en_rio(cx) && n <= CALLE.1 {
            n += 1;
            cx += d.0;
            cy += d.1;
        }
        n
    };
    let mut adornos = vec![];
    for &(_, _, m) in &manzanas {
        let (mx, my) = ((m.x0 + m.x1) / 2, (m.y0 + m.y1) / 2);
        if m.x1 < tierra.x1 && ancho_calle(m.x1 + 1, my, (1, 0)) == CALLE.1 {
            for y in (m.y0 + 1..m.y1).step_by(usize::from(ARBOLEDA)) {
                adornos.push((m.x1 + 1, y, arbol));
            }
        }
        if m.y1 < tierra.y1 && ancho_calle(mx, m.y1 + 1, (0, 1)) == CALLE.1 {
            for x in (m.x0 + 1..m.x1).step_by(usize::from(ARBOLEDA)) {
                adornos.push((x, m.y1 + 1, arbol));
            }
        }
        adornos.push((m.x1 + 1, m.y1 + 1, Adorno::Farol));
    }
    for (x, y, a) in adornos {
        if libre_para(x, y) {
            p.adorno(
                Posicion {
                    x,
                    y,
                    z: losa(x, y) + 1,
                },
                a,
            );
        }
    }
    // El cordón: en cada casilla de la calle, la plaza o una placita que
    // toca un lote, del lado del lote. Va al final, donde quede libre.
    for y in tierra.y0..=tierra.y1 {
        for x in tierra.x0..=tierra.x1 {
            if dueno[indice(x, y)] > 0 || escalones.contains(&(x, y)) || en_rio(x) {
                continue;
            }
            let lote_hacia = |d: (i32, i32)| {
                paso(tierra, (x, y), d).is_some_and(|(bx, by)| dueno[indice(bx, by)] > 0)
            };
            let cordon = if lote_hacia((0, -1)) || lote_hacia((0, 1)) {
                Adorno::CordonHorizontal
            } else if lote_hacia((-1, 0)) || lote_hacia((1, 0)) {
                Adorno::CordonVertical
            } else {
                continue;
            };
            p.adorno_si_libre(
                Posicion {
                    x,
                    y,
                    z: losa(x, y) + 1,
                },
                cordon,
            );
        }
    }
    Ok(Nuevo {
        plaza: zona_plaza,
        honor,
        alrededor_de_la_fuente,
        z_plaza: lp + 1,
        entrada,
        pendientes,
        jardines,
        rio: rio_cols.map(|columnas| RioNuevo { columnas, puentes }),
    })
}

/// La tienda: un toldo sobre la calle frente a la puerta y un cartel al
/// lado, a la altura de la cabeza.
fn tienda_afuera(p: &mut Plano, puerta: (u16, u16), frente: (i32, i32), l: u16) {
    let fuera = |(x, y): (u16, u16)| Posicion {
        x: (i32::from(x) + frente.0) as u16,
        y: (i32::from(y) + frente.1) as u16,
        z: l + 1,
    };
    p.adorno(fuera(puerta), Adorno::Toldo);
    let al_lado = if frente.0 != 0 {
        (puerta.0, puerta.1 - 1)
    } else {
        (puerta.0 - 1, puerta.1)
    };
    p.adorno(fuera(al_lado), Adorno::Cartel);
}

/// La pileta, lejos de la casa y del borde del lote; honda o baja.
fn pileta(
    p: &mut Plano,
    lote: Zona,
    casa_z: Zona,
    clase: Clase,
    tapia: bool,
    l: u16,
    azar: &mut dyn FuenteAzar,
) -> Result<(), ErrorEncuentro> {
    let n = clase.pileta();
    if n == 0 || sortear(azar, n)? != 0 {
        return Ok(());
    }
    let borde = if tapia { 2 } else { 1 };
    let (pw, ph) = (entre(azar, PILETA.0)?, entre(azar, PILETA.1)?);
    let mut posibles = vec![];
    for py in lote.y0 + borde..=(lote.y1 + 1).saturating_sub(borde + ph) {
        for px in lote.x0 + borde..=(lote.x1 + 1).saturating_sub(borde + pw) {
            let z = Zona::nueva(px, py, px + pw - 1, py + ph - 1);
            let lejos = z.x1 + 1 < casa_z.x0
                || z.x0 > casa_z.x1 + 1
                || z.y1 + 1 < casa_z.y0
                || z.y0 > casa_z.y1 + 1;
            if lejos {
                posibles.push(z);
            }
        }
    }
    if !posibles.is_empty() {
        let z = posibles[sortear(azar, posibles.len())?];
        if sortear(azar, 2)? == 0 {
            p.inundar(z, l - 2, 2, Agua::Estancada);
        } else {
            p.inundar(z, l, 1, Agua::Estancada);
        }
    }
    Ok(())
}

/// Una casilla del borde de un jardín y hacia dónde queda afuera.
type Borde = ((u16, u16), (i32, i32));

/// Conecta lo pendiente cuando ya están los espacios de la calle: puertas,
/// escaleras y el borde de cada jardín con la calle.
pub(crate) fn conectar(
    p: &mut Plano,
    nuevo: Nuevo,
    azar: &mut dyn FuenteAzar,
) -> Result<(), ErrorEncuentro> {
    casa::conectar(p, nuevo.pendientes, azar)?;
    for (jardin, z) in nuevo.jardines {
        // Cada lado: las casillas del borde de adentro y su vecina de
        // afuera.
        let lados: [Vec<Borde>; 4] = [
            (z.x0..=z.x1).map(|x| ((x, z.y0), (0, -1))).collect(),
            (z.x0..=z.x1).map(|x| ((x, z.y1), (0, 1))).collect(),
            (z.y0..=z.y1).map(|y| ((z.x0, y), (-1, 0))).collect(),
            (z.y0..=z.y1).map(|y| ((z.x1, y), (1, 0))).collect(),
        ];
        for lado in lados {
            // Tramos seguidos con la misma calle afuera y a la misma altura.
            let mut tramo: Vec<Posicion> = vec![];
            let mut de: Option<IdEspacio> = None;
            for ((x, y), (dx, dy)) in lado {
                let cruce = (1..p.altura - 1).find_map(|zz| {
                    let a = Posicion { x, y, z: zz };
                    let b = Posicion {
                        x: u16::try_from(i32::from(x) + dx).ok()?,
                        y: u16::try_from(i32::from(y) + dy).ok()?,
                        z: zz,
                    };
                    let otro = p.espacio_en(b)?;
                    (p.pisable(a)
                        && p.pisable(b)
                        && p.espacio_en(a) == Some(jardin)
                        && otro != jardin)
                        .then_some((a, otro))
                });
                match cruce {
                    Some((a, otro))
                        if de == Some(otro) && tramo.last().is_some_and(|q| q.z == a.z) =>
                    {
                        tramo.push(a);
                    }
                    Some((a, otro)) => {
                        if let Some(o) = de.filter(|_| !tramo.is_empty()) {
                            p.conexion(o, jardin, std::mem::take(&mut tramo));
                        }
                        tramo = vec![a];
                        de = Some(otro);
                    }
                    None => {
                        if let Some(o) = de.filter(|_| !tramo.is_empty()) {
                            p.conexion(o, jardin, std::mem::take(&mut tramo));
                        }
                        de = None;
                    }
                }
            }
            if let Some(o) = de.filter(|_| !tramo.is_empty()) {
                p.conexion(o, jardin, tramo);
            }
        }
    }
    Ok(())
}
