//! El río que cruza las calles (diseño, 4.1, «Río en la ciudad»; contrato
//! 15, 4.5; plan 076). Corre de sur a norte entre la entrada y la plaza,
//! hondo y hundido como el mar, y se cruza por puentes. En el barrio viejo
//! zigzaguea; en el nuevo corre derecho por el lugar de una calle. Sin mar,
//! si el lugar tiene amarre, los barcos amarran en él.
use super::super::super::*;
use super::super::plano::{Plano, Zona};
use super::super::tipo::Ambiente;
use super::calles::{Amarre, entre};
use super::orilla::tabla;

/// Ancho del río; caudaloso, o con barcos y sin mar, más ancho.
const ANCHO: (u16, u16) = (3, 4);
const ANCHO_GRANDE: (u16, u16) = (5, 7);
/// El zigzag del barrio viejo: cada cuántas filas se corre el río, y
/// cuántas columnas.
const TRAMO: (u16, u16) = (3, 6);
const CORRIDA: (u16, u16) = (1, 2);
/// Largo del casco de un barco amarrado de costado; el ancho es 2.
const LARGO_BARCO: u16 = 4;
/// Barrio nuevo: probabilidad, 1 de n, del muelle chico en vez de los
/// barcos; su largo, como mucho.
const MUELLE_CHICO: usize = 3;
const LARGO_MUELLE: u16 = 3;

/// Por dónde corre el río.
pub(crate) struct Rio {
    /// Las columnas del agua en cada fila del tablero, de `.0` a `.1`.
    pub filas: Vec<(u16, u16)>,
    /// El agua, con su rumbo.
    pub agua: Agua,
}

impl Rio {
    pub(crate) fn contiene(&self, x: u16, y: u16) -> bool {
        self.filas
            .get(usize::from(y))
            .is_some_and(|&(a, b)| (a..=b).contains(&x))
    }
    /// Las columnas que toca en alguna fila, de la primera a la última.
    pub(crate) fn columnas(&self) -> (u16, u16) {
        let a = self.filas.iter().map(|f| f.0).min().unwrap_or(0);
        let b = self.filas.iter().map(|f| f.1).max().unwrap_or(0);
        (a, b)
    }
    /// La columna está a más de `d` de cualquier columna del río.
    pub(crate) fn lejos(&self, x: u16, d: u16) -> bool {
        let (a, b) = self.columnas();
        x + d < a || x > b + d
    }
}

/// El ancho del río: caudaloso, o con amarre y sin mar, para que entren los
/// barcos, es más ancho.
pub(crate) fn ancho(
    ambiente: &BTreeSet<Ambiente>,
    amarre: Amarre,
    azar: &mut dyn FuenteAzar,
) -> Result<u16, ErrorEncuentro> {
    let sin_mar = !ambiente.contains(&Ambiente::Costero);
    let grande = ambiente.contains(&Ambiente::Caudaloso) || (amarre.amarra() && sin_mar);
    entre(azar, if grande { ANCHO_GRANDE } else { ANCHO })
}

/// El agua del río: corre hacia el mar si lo hay; si no, al norte o al sur.
pub(crate) fn agua(al_mar: bool, azar: &mut dyn FuenteAzar) -> Result<Agua, ErrorEncuentro> {
    Ok(Agua::Rio(if al_mar || sortear(azar, 2)? == 0 {
        Rumbo::Norte
    } else {
        Rumbo::Sur
    }))
}

/// El río del barrio viejo, en las `alto` filas del tablero: cada 3 a 6
/// filas se corre una o dos columnas, y su ancho es `ancho` o una casilla
/// más. Su borde oeste queda entre los extremos. Al norte de la fila
/// `recto`, sigue derecho hasta el mar.
pub(crate) fn zigzag(
    alto: u16,
    ancho: u16,
    (lo, hi): (u16, u16),
    recto: u16,
    agua: Agua,
    azar: &mut dyn FuenteAzar,
) -> Result<Rio, ErrorEncuentro> {
    let hi = hi.max(lo);
    let mut a = entre(azar, (lo, hi))?;
    let mut filas = vec![];
    while filas.len() < usize::from(alto) {
        let w = ancho + sortear(azar, 2)? as u16;
        for _ in 0..entre(azar, TRAMO)? {
            filas.push((a, a + w - 1));
        }
        // Se corre menos que su ancho: un tramo siempre toca al siguiente.
        let s = entre(azar, CORRIDA)?;
        a = if sortear(azar, 2)? == 0 {
            a.saturating_sub(s).max(lo)
        } else {
            (a + s).min(hi)
        };
    }
    filas.truncate(usize::from(alto));
    if let Some(&f) = filas.get(usize::from(recto)) {
        for fila in filas.iter_mut().take(usize::from(recto)) {
            *fila = f;
        }
    }
    Ok(Rio { filas, agua })
}

/// El agua del río, hundida como la del mar, salvo donde ya hay mar.
pub(crate) fn inundar(p: &mut Plano, rio: &Rio, mar: &dyn Fn(u16, u16) -> bool) {
    let nivel = p.nivel;
    for y in 0..p.alto {
        let (a, b) = rio.filas[usize::from(y)];
        for x in a..=b.min(p.ancho - 1) {
            if !mar(x, y) {
                p.inundar(Zona::casilla(x, y), nivel - 2, 2, rio.agua);
            }
        }
    }
}

/// Un barco sobre el agua, en la zona, con su mástil.
fn barco(p: &mut Plano, casco: Zona) {
    let nivel = p.nivel;
    for y in casco.y0..=casco.y1 {
        for x in casco.x0..=casco.x1 {
            for z in nivel..=nivel + 1 {
                p.poner(Posicion { x, y, z }, Celda::Muro);
            }
        }
    }
    p.adorno(
        Posicion {
            x: casco.x0,
            y: (casco.y0 + casco.y1) / 2,
            z: nivel + 2,
        },
        Adorno::Mastil,
    );
}

/// El amarre en el río del barrio viejo, en `filas` seguidas de su orilla
/// este: una pasarela de tablas; con puerto, la mitad del norte es un
/// malecón de piedra de dos de ancho, con una grúa del lado del agua.
/// Contra ellos, barcos de costado, dejando agua libre en el río.
pub(crate) fn amarrar_viejo(p: &mut Plano, rio: &Rio, filas: &[u16], amarre: Amarre) {
    let malecon = if amarre == Amarre::Puerto {
        filas.len() / 2
    } else {
        0
    };
    // La primera columna de agua libre de cada fila, junto al amarre.
    let mut libre = vec![];
    for (k, &y) in filas.iter().enumerate() {
        let (_, b) = rio.filas[usize::from(y)];
        if k < malecon {
            p.rellenar(Zona::nueva(b - 1, y, b, y), Celda::Suelo);
            libre.push(b - 2);
        } else {
            tabla(p, b, y);
            libre.push(b - 1);
        }
    }
    if malecon > 0 {
        let y = filas[malecon / 2];
        let (_, b) = rio.filas[usize::from(y)];
        p.rellenar(Zona::casilla(b - 1, y), Celda::Muro);
    }
    // Un barco donde cuatro filas seguidas tienen el amarre parejo, y una
    // fila de agua entre barco y barco.
    let largo = usize::from(LARGO_BARCO);
    let mut k = 0;
    while k + largo <= filas.len() {
        let c = libre[k];
        let parejo = (k..k + largo).all(|j| {
            let y = filas[j];
            libre[j] == c && y == filas[k] + (j - k) as u16 && c >= rio.filas[usize::from(y)].0 + 2
        });
        if parejo {
            barco(p, Zona::nueva(c - 1, filas[k], c, filas[k + largo - 1]));
            k += largo + 1;
        } else {
            k += 1;
        }
    }
}

/// El amarre en el río del barrio nuevo, contra el paseo de la orilla este
/// (`rb`) entre las filas dadas: un muelle chico de tablas en el medio o
/// barcos de costado.
pub(crate) fn amarrar_nuevo(
    p: &mut Plano,
    (ra, rb): (u16, u16),
    (y0, y1): (u16, u16),
    azar: &mut dyn FuenteAzar,
) -> Result<(), ErrorEncuentro> {
    if sortear(azar, MUELLE_CHICO)? == 0 {
        // Dos filas que entran en el río sin cerrarlo.
        let largo = (rb - ra + 1).saturating_sub(2).min(LARGO_MUELLE);
        let medio = (y0 + y1) / 2;
        for y in medio..=medio + 1 {
            for x in rb + 1 - largo..=rb {
                tabla(p, x, y);
            }
        }
        return Ok(());
    }
    let mut y = y0;
    while y + LARGO_BARCO - 1 <= y1 {
        barco(p, Zona::nueva(rb - 1, y, rb, y + LARGO_BARCO - 1));
        y += LARGO_BARCO + 1;
    }
    Ok(())
}
