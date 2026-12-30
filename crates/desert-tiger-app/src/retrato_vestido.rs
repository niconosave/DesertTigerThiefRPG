//! El equipo puesto sobre el retrato (contrato 22). El retrato, tal como se
//! ve en ese momento, se pasa a píxeles de medio carácter; encima se pintan
//! la lanza, la armadura, el casco y el escudo, y las celdas tocadas se
//! vuelven a escribir con `▀`, `▄` y `█`. Lo demás queda transparente: el
//! resultado es una capa más, la última.
use crate::adornos::CatalogoEquipo;
use crate::contenido::{
    CeldaRetrato, ColorRetrato, EstiloCeldaRetrato, GraficoRetrato, ParteCuerpo, PosicionRetrato,
    RetratoActor, color_retrato,
};
use desert_tiger_core::encuentros::{Arma, ArmaDistancia, Escudo};
pub use desert_tiger_core::encuentros::{Armadura, Casco, PiezaEquipo};

/// Lo que lleva puesto alguien sobre el busto.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct EquipoPuesto {
    pub armadura: Option<Armadura>,
    pub casco: Option<Casco>,
    pub escudo: Option<Escudo>,
    /// Una sola cosa en la mano (contrato 23, §13): la lanza, si no el
    /// arma a distancia, si no la principal. La otra va al cinturón y no se
    /// ve.
    pub en_la_mano: Option<EnLaMano>,
    /// El arco cuyo carcaj cuelga detrás del busto, a la izquierda.
    pub espalda: Option<ArmaDistancia>,
    /// El casco que se sacó para hablar y lleva en la mano derecha: se ve
    /// su parte de arriba, delante del busto.
    pub casco_en_la_mano: Option<Casco>,
}

/// Lo que se lleva en la mano derecha.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EnLaMano {
    Lanza,
    ArcoLargo,
    ArcoCorto,
    Jabalinas,
    Corta(Arma),
}

impl EquipoPuesto {
    pub fn vacio(&self) -> bool {
        *self == Self::default()
    }

    /// Para hablar están descansando: sin armas en la mano ni escudo en el
    /// brazo, y el casco se lo sacan y lo llevan en la mano derecha
    /// (usuario, 2026-12-29).
    pub fn al_hablar(mut self) -> Self {
        self.casco_en_la_mano = self.casco.take();
        self.escudo = None;
        // Lo de la espalda queda: va colgado.
        self.en_la_mano = None;
        self
    }

    /// Se pone una pieza. Las armas llegan en orden: la lanza primero y
    /// después la principal. La lanza siempre va en la mano; sin lanza, la
    /// primera arma corta. Las del cinturón no se ven en el busto.
    /// Lo nuevo reemplaza lo que hay en la mano, salvo un arma de guerra:
    /// la lanza y el arco largo, tan grandes que no van al cinturón. Esas
    /// quedan, y entre las dos, la lanza (usuario, 2026-12-29).
    fn tomar(&mut self, nueva: EnLaMano) {
        let guerra = |m: EnLaMano| match m {
            EnLaMano::Lanza => 2,
            EnLaMano::ArcoLargo => 1,
            _ => 0,
        };
        if self.en_la_mano.is_none_or(|m| guerra(nueva) >= guerra(m)) {
            self.en_la_mano = Some(nueva);
        }
    }

    pub fn poner(&mut self, pieza: PiezaEquipo) {
        match pieza {
            PiezaEquipo::Armadura(a) => self.armadura = Some(a),
            PiezaEquipo::Casco(c) => self.casco = Some(c),
            PiezaEquipo::Escudo(e) => self.escudo = Some(e),
            PiezaEquipo::Arma(Arma::Lanza) => self.tomar(EnLaMano::Lanza),
            PiezaEquipo::Arma(a) => self.tomar(EnLaMano::Corta(a)),
            // Los cuchillos no se ven. Los arcos, con su carcaj en la
            // espalda (usuario, 2026-12-29).
            PiezaEquipo::Distancia(ArmaDistancia::Cuchillos) => {}
            PiezaEquipo::Distancia(a) => {
                if a != ArmaDistancia::Jabalinas {
                    self.espalda = Some(a);
                }
                self.tomar(match a {
                    ArmaDistancia::ArcoCorto => EnLaMano::ArcoCorto,
                    ArmaDistancia::Jabalinas => EnLaMano::Jabalinas,
                    _ => EnLaMano::ArcoLargo,
                });
            }
        }
    }
}

type Px = Option<ColorRetrato>;

/// El retrato en píxeles: dos por celda, arriba y abajo.
struct Lienzo {
    ancho: usize,
    alto: usize,
    /// Lo que se ve del retrato, con las capas de la cara de ese momento.
    base: Vec<Px>,
    /// El retrato base solo, sin las capas de la cara: de acá sale la forma
    /// de las piezas, que así no cambia al pestañear ni al hablar.
    cuerpo: Vec<Px>,
    /// Las celdas del retrato base con letras que no se parten (el ojo, las
    /// diagonales).
    detalle: Vec<bool>,
    /// El ojo está cerrado: el parpadeo está entre las capas.
    parpadeando: bool,
    /// Lo que pintan las piezas encima.
    pintura: Vec<Option<ColorRetrato>>,
    /// Las celdas cubiertas enteras por un patrón de carácter (la malla y
    /// las escamas). Si después otra pieza pinta encima, se borra.
    textura: Vec<Option<CeldaRetrato>>,
    /// Los píxeles que pintan las capas de la cara en ese momento (la
    /// expresión, el ojo cerrado, la boca que habla): van delante de la
    /// armadura, como la quijada que baja sobre el cuello.
    cara: Vec<bool>,
}

impl Lienzo {
    fn i(&self, x: usize, y: usize) -> usize {
        y * self.ancho + x
    }
    fn dentro(&self, x: i64, y: i64) -> bool {
        x >= 0 && y >= 0 && (x as usize) < self.ancho && (y as usize) < self.alto * 2
    }
    fn pintar(&mut self, x: usize, y: usize, c: ColorRetrato) {
        let i = self.i(x, y);
        self.poner(i, Some(c));
    }
    /// Pinta un píxel (o lo deja sin pintar) y borra el patrón de su celda.
    fn poner(&mut self, i: usize, c: Option<ColorRetrato>) {
        self.pintura[i] = c;
        let celda = (i / self.ancho / 2) * self.ancho + i % self.ancho;
        self.textura[celda] = None;
    }
}

/// Aplana las capas como las dibuja la terminal: un espacio deja ver lo de
/// abajo salvo que su fondo sea «reset», y un fondo que falta conserva el
/// de abajo.
fn aplanar(
    base: &GraficoRetrato,
    capas: &[Option<(PosicionRetrato, &GraficoRetrato)>],
) -> Vec<CeldaRetrato> {
    let ancho = base.ancho();
    let mut celdas = base.celdas().to_vec();
    for (origen, g) in capas.iter().flatten().skip(1) {
        for (i, c) in g.celdas().iter().enumerate() {
            let fondo = c.estilo.and_then(|e| e.fondo);
            if c.glifo == ' ' && fondo != Some(ColorRetrato::Reset) {
                continue;
            }
            let x = origen.x + i % g.ancho().max(1);
            let y = origen.y + i / g.ancho().max(1);
            if x >= ancho || y >= base.alto() {
                continue;
            }
            let destino = &mut celdas[y * ancho + x];
            let abajo = destino.estilo.and_then(|e| e.fondo);
            *destino = CeldaRetrato {
                glifo: c.glifo,
                estilo: c.estilo.map(|e| EstiloCeldaRetrato {
                    frente: e.frente,
                    fondo: e.fondo.or(abajo),
                }),
            };
        }
    }
    celdas
}

/// Los dos píxeles de una celda, y si es una letra que no se parte.
fn mitades(c: &CeldaRetrato) -> (Px, Px, bool) {
    let frente = c.estilo.map(|e| e.frente);
    let fondo = c.estilo.and_then(|e| e.fondo);
    match c.glifo {
        ' ' => (fondo, fondo, false),
        '█' => (frente, frente, false),
        '▀' => (frente, fondo, false),
        '▄' => (fondo, frente, false),
        _ => (frente.or(fondo), frente.or(fondo), true),
    }
}

fn lienzo(retrato: &RetratoActor, capas: &[Option<(PosicionRetrato, &GraficoRetrato)>]) -> Lienzo {
    let base = retrato.base();
    let (ancho, alto) = (base.ancho(), base.alto());
    let celdas = aplanar(base, capas);
    let mut px = vec![None; ancho * alto * 2];
    let mut detalle = vec![false; ancho * alto];
    let mut cara = vec![false; ancho * alto * 2];
    for (origen, g) in capas.iter().flatten().skip(1) {
        for (i, c) in g.celdas().iter().enumerate() {
            let fondo = c.estilo.and_then(|e| e.fondo);
            if c.glifo == ' ' && fondo != Some(ColorRetrato::Reset) {
                continue;
            }
            let (x, y) = (
                origen.x + i % g.ancho().max(1),
                origen.y + i / g.ancho().max(1),
            );
            if x >= ancho || y >= alto {
                continue;
            }
            let (a, b, _) = mitades(c);
            cara[2 * y * ancho + x] |= a.is_some();
            cara[(2 * y + 1) * ancho + x] |= b.is_some();
        }
    }
    let mut cuerpo = vec![None; ancho * alto * 2];
    for y in 0..alto {
        for x in 0..ancho {
            let (a, b, _) = mitades(&celdas[y * ancho + x]);
            px[(2 * y) * ancho + x] = a;
            px[(2 * y + 1) * ancho + x] = b;
            let (a, b, d) = mitades(&base.celdas()[y * ancho + x]);
            cuerpo[(2 * y) * ancho + x] = a;
            cuerpo[(2 * y + 1) * ancho + x] = b;
            detalle[y * ancho + x] = d;
        }
    }
    let parpadeando = retrato.parpadeo().is_some_and(|p| {
        capas
            .iter()
            .flatten()
            .any(|(_, g)| std::ptr::eq(*g, p.ojo_cerrado()))
    });
    Lienzo {
        ancho,
        alto,
        base: px,
        cuerpo,
        detalle,
        parpadeando,
        pintura: vec![None; ancho * alto * 2],
        textura: vec![None; ancho * alto],
        cara,
    }
}

fn en_el_cuerpo(p: ParteCuerpo) -> bool {
    use ParteCuerpo as P;
    matches!(
        p,
        P::ArribaDeLaCabeza
            | P::CostadoDeLaCabeza
            | P::Nuca
            | P::Cara
            | P::Mejillas
            | P::Cuello
            | P::Pecho
            | P::BrazoDerecho
            | P::BrazoIzquierdo
    )
}

/// Los píxeles que cubre una pieza con estas partes (§3.3): en el cuerpo,
/// donde el dibujo tiene un borde de media celda, solo esa mitad.
fn mascara(retrato: &RetratoActor, l: &Lienzo, partes: &[ParteCuerpo]) -> Vec<bool> {
    let mut m = vec![false; l.ancho * l.alto * 2];
    for y in 0..l.alto {
        for x in 0..l.ancho {
            let Some(p) = retrato.parte_del_cuerpo(x, y) else {
                continue;
            };
            if !partes.contains(&p) {
                continue;
            }
            let (arriba, abajo) = (l.i(x, 2 * y), l.i(x, 2 * y + 1));
            // Una mitad con el fondo de la terminal («reset») se ve vacía:
            // también marca el borde de la silueta.
            let lleno = |i: usize| l.cuerpo[i].is_some_and(|c| c != ColorRetrato::Reset);
            let borde =
                en_el_cuerpo(p) && !l.detalle[y * l.ancho + x] && lleno(arriba) != lleno(abajo);
            if borde {
                m[arriba] = lleno(arriba);
                m[abajo] = lleno(abajo);
            } else {
                m[arriba] = true;
                m[abajo] = true;
            }
        }
    }
    m
}

fn rgb(r: u8, g: u8, b: u8) -> ColorRetrato {
    ColorRetrato::Rgb(r, g, b)
}

/// La parte oscura de la crin: la mitad del color.
fn crin_oscura(crin: ColorRetrato) -> ColorRetrato {
    let (r, g, b) = a_rgb(crin);
    rgb(r / 2, g / 2, b / 2)
}

/// Un color con nombre, como lo muestra más o menos una terminal.
fn a_rgb(c: ColorRetrato) -> (u8, u8, u8) {
    use ColorRetrato as C;
    match c {
        C::Rgb(r, g, b) => (r, g, b),
        C::Reset | C::Negro => (0, 0, 0),
        C::Rojo => (170, 40, 40),
        C::Verde => (40, 150, 60),
        C::Amarillo => (200, 170, 40),
        C::Azul => (40, 90, 180),
        C::Magenta => (160, 50, 160),
        C::Cian => (40, 160, 170),
        C::Gris => (180, 180, 180),
        C::GrisOscuro => (110, 110, 110),
        C::GrisMuyOscuro => (60, 60, 60),
        C::RojoClaro => (230, 80, 80),
        C::VerdeClaro => (90, 210, 100),
        C::AmarilloClaro => (240, 220, 90),
        C::Blanco => (240, 240, 240),
        _ => (200, 200, 200),
    }
}

/// Pinta lo marcado con un material: `color(x, y, mascara)`.
fn rellenar(
    l: &mut Lienzo,
    m: &[bool],
    color: impl Fn(usize, usize, &[bool], usize) -> ColorRetrato,
) {
    let ancho = l.ancho;
    for y in 0..l.alto * 2 {
        for x in 0..ancho {
            if m[y * ancho + x] {
                let c = color(x, y, m, ancho);
                l.pintar(x, y, c);
            }
        }
    }
}

fn marcado(m: &[bool], ancho: usize, x: i64, y: i64) -> bool {
    x >= 0
        && y >= 0
        && (x as usize) < ancho
        && m.get(y as usize * ancho + x as usize)
            .copied()
            .unwrap_or(false)
}

/// El borde de media celda de la malla y las escamas, con los colores de
/// sus baldosas.
fn malla(x: usize, y: usize, _: &[bool], _: usize) -> ColorRetrato {
    if (x + y) % 2 == 0 {
        ColorRetrato::Azul
    } else {
        ColorRetrato::GrisMuyOscuro
    }
}

fn escamas(x: usize, y: usize, _: &[bool], _: usize) -> ColorRetrato {
    if (x + y) % 2 == 0 {
        ColorRetrato::Azul
    } else {
        ColorRetrato::Cian
    }
}

fn cuero(x: usize, y: usize, m: &[bool], ancho: usize) -> ColorRetrato {
    let (x, y) = (x as i64, y as i64);
    let borde = [(1, 0), (-1, 0), (0, 1)]
        .iter()
        .any(|(dx, dy)| !marcado(m, ancho, x + dx, y + dy));
    if !marcado(m, ancho, x, y - 1) {
        rgb(190, 135, 80)
    } else if borde {
        rgb(95, 60, 30)
    } else {
        rgb(150, 100, 55)
    }
}

/// El metal, con la luz de arriba: claro donde no hay casco arriba, oscuro
/// donde no hay abajo o atrás.
fn metal(x: usize, y: usize, m: &[bool], ancho: usize) -> ColorRetrato {
    let (x, y) = (x as i64, y as i64);
    if !marcado(m, ancho, x, y - 1) {
        rgb(225, 228, 235)
    } else if !marcado(m, ancho, x, y + 1) || !marcado(m, ancho, x - 1, y) {
        rgb(95, 98, 108)
    } else {
        rgb(165, 168, 178)
    }
}

/// Pone un carácter de patrón en cada celda que la máscara cubre entera;
/// en el borde del dibujo queda el medio bloque ya pintado.
fn texturar(l: &mut Lienzo, m: &[bool], patron: impl Fn(usize, usize) -> Option<CeldaRetrato>) {
    for y in 0..l.alto {
        for x in 0..l.ancho {
            if m[l.i(x, 2 * y)]
                && m[l.i(x, 2 * y + 1)]
                && let Some(c) = patron(x, y)
            {
                l.textura[y * l.ancho + x] = Some(c);
            }
        }
    }
}

/// Un carácter de baldosa: letra, color y fondo (sin fondo, transparente).
type Baldosa = (char, ColorRetrato, Option<ColorRetrato>);

/// Las baldosas del usuario (`assets/patron.ascii.ron`, 2026-12-29): se
/// repiten sobre lo que cubre la pieza. La malla es la opción de la izquierda,
/// con `▞`.
const MALLA: [[Baldosa; 5]; 3] = {
    use ColorRetrato as C;
    [
        [
            ('▞', C::GrisMuyOscuro, Some(C::Azul)),
            ('▞', C::GrisMuyOscuro, Some(C::Azul)),
            ('▞', C::GrisMuyOscuro, Some(C::Azul)),
            ('▞', C::GrisMuyOscuro, Some(C::Azul)),
            ('▞', C::GrisMuyOscuro, Some(C::Azul)),
        ],
        [
            ('▞', C::GrisMuyOscuro, Some(C::Azul)),
            ('▞', C::GrisMuyOscuro, Some(C::Azul)),
            ('▞', C::GrisMuyOscuro, Some(C::Azul)),
            ('▞', C::GrisMuyOscuro, Some(C::Azul)),
            ('▞', C::GrisMuyOscuro, Some(C::Azul)),
        ],
        [
            ('▞', C::GrisMuyOscuro, Some(C::Azul)),
            ('▞', C::GrisMuyOscuro, Some(C::Azul)),
            ('▞', C::GrisMuyOscuro, Some(C::Azul)),
            ('▞', C::GrisMuyOscuro, Some(C::Azul)),
            ('▞', C::GrisMuyOscuro, Some(C::Azul)),
        ],
    ]
};

const ESCAMAS: [[Baldosa; 10]; 3] = {
    use ColorRetrato as C;
    [
        [
            ('⋏', C::Azul, Some(C::Cian)),
            ('⋏', C::Azul, Some(C::Cian)),
            ('⋏', C::Azul, Some(C::Cian)),
            ('⋏', C::Azul, Some(C::Cian)),
            ('⋏', C::Azul, Some(C::Cian)),
            ('⋏', C::Azul, Some(C::Cian)),
            ('⋏', C::Azul, Some(C::Cian)),
            ('⋏', C::Azul, Some(C::Cian)),
            ('⋏', C::Azul, Some(C::Cian)),
            ('⋏', C::Azul, Some(C::Cian)),
        ],
        [
            ('⋏', C::Azul, Some(C::Cian)),
            ('⋏', C::Azul, Some(C::Cian)),
            ('⋏', C::Azul, Some(C::Cian)),
            ('⋏', C::Azul, Some(C::Cian)),
            ('⋏', C::Azul, Some(C::Cian)),
            ('⋏', C::Azul, Some(C::Cian)),
            ('⋏', C::Azul, Some(C::Cian)),
            ('⋏', C::Azul, Some(C::Cian)),
            ('⋏', C::Azul, Some(C::Cian)),
            ('⋏', C::Azul, Some(C::Cian)),
        ],
        [
            ('⋏', C::Azul, Some(C::Cian)),
            ('⋏', C::Azul, Some(C::Cian)),
            ('⋏', C::Azul, Some(C::Cian)),
            ('⋏', C::Azul, Some(C::Cian)),
            ('⋏', C::Azul, Some(C::Cian)),
            ('⋏', C::Azul, Some(C::Cian)),
            ('⋏', C::Azul, Some(C::Cian)),
            ('⋏', C::Azul, Some(C::Cian)),
            ('⋏', C::Azul, Some(C::Cian)),
            ('⋏', C::Azul, Some(C::Cian)),
        ],
    ]
};

/// La crin: diagonales de pelo que cae, algunas más grandes que la celda,
/// como pelo despeinado. Los huecos quedan con el medio bloque.
const CRIN: [[Option<Baldosa>; 6]; 3] = {
    use ColorRetrato as C;
    [
        [
            None,
            None,
            Some(('🭆', C::Rojo, None)),
            Some(('🭄', C::RojoClaro, Some(C::Magenta))),
            Some(('🭄', C::RojoClaro, Some(C::Magenta))),
            Some(('🭚', C::RojoClaro, Some(C::Rojo))),
        ],
        [
            Some(('🭆', C::Rojo, None)),
            Some(('🭠', C::RojoClaro, Some(C::Magenta))),
            Some(('🭃', C::RojoClaro, Some(C::Rojo))),
            Some(('🭚', C::RojoClaro, Some(C::Rojo))),
            Some(('🭃', C::RojoClaro, Some(C::Magenta))),
            Some(('🭚', C::RojoClaro, None)),
        ],
        [
            Some(('🭠', C::RojoClaro, Some(C::Magenta))),
            Some(('🭝', C::RojoClaro, Some(C::Magenta))),
            Some(('🭚', C::RojoClaro, Some(C::Rojo))),
            Some(('🭚', C::RojoClaro, None)),
            Some(('🭚', C::RojoClaro, Some(C::Rojo))),
            None,
        ],
    ]
};

fn baldosa<const N: usize>(b: &[[Baldosa; N]; 3], x: usize, y: usize) -> Option<CeldaRetrato> {
    let (glifo, frente, fondo) = b[y % 3][x % N];
    Some(CeldaRetrato {
        glifo,
        estilo: Some(EstiloCeldaRetrato { frente, fondo }),
    })
}

/// La crin del usuario, en el color de la crin: lo claro de su dibujo, en
/// ese color; lo oscuro y los fondos, a la mitad.
fn crin_patron(
    x: usize,
    y: usize,
    crin: ColorRetrato,
    oscura: ColorRetrato,
) -> Option<CeldaRetrato> {
    let (glifo, frente, fondo) = CRIN[y % 3][x % 6]?;
    let frente = if frente == ColorRetrato::RojoClaro {
        crin
    } else {
        oscura
    };
    Some(CeldaRetrato {
        glifo,
        estilo: Some(EstiloCeldaRetrato {
            frente,
            fondo: fondo.map(|_| oscura),
        }),
    })
}

fn armadura(retrato: &RetratoActor, l: &mut Lienzo, a: Armadura) {
    use ParteCuerpo as P;
    // Lo que pintan las capas de la cara queda delante de la armadura.
    let mascara = |retrato: &RetratoActor, l: &Lienzo, partes: &[P]| {
        let mut m = mascara(retrato, l, partes);
        for (m, cara) in m.iter_mut().zip(&l.cara) {
            *m &= !cara;
        }
        m
    };
    let todo = [
        P::ArribaDeLaCabeza,
        P::CostadoDeLaCabeza,
        P::Nuca,
        P::Cuello,
        P::Pecho,
        P::BrazoDerecho,
        P::BrazoIzquierdo,
    ];
    match a {
        Armadura::Malla | Armadura::GambesonMalla => {
            let m = mascara(retrato, l, &todo);
            rellenar(l, &m, malla);
            texturar(l, &m, |x, y| baldosa(&MALLA, x, y));
        }
        // Las escamas van también sobre la capucha del gambesón: cubren la
        // cabeza y el cuello como la malla.
        Armadura::GambesonEscamas => {
            let m = mascara(retrato, l, &todo);
            rellenar(l, &m, escamas);
            texturar(l, &m, |x, y| baldosa(&ESCAMAS, x, y));
        }
        Armadura::Coraza => {
            let m = mascara(retrato, l, &[P::Pecho]);
            rellenar(l, &m, cuero);
        }
    }
}

fn casco(retrato: &RetratoActor, l: &mut Lienzo, c: Casco, crin: ColorRetrato) {
    use ParteCuerpo as P;
    let mut partes = vec![
        P::ArribaDeLaCabeza,
        P::CostadoDeLaCabeza,
        P::Nuca,
        P::SaleDeLaNuca,
        P::Mejillas,
        P::Visera,
    ];
    if c == Casco::Cerrado {
        partes.extend([P::ExtensionDeArriba, P::Cara]);
    }
    let m = mascara(retrato, l, &partes);
    rellenar(l, &m, metal);
    // La crin va con el casco pesado: en el ligero, sin la parte alta, queda
    // flotando donde iría el cono.
    if c == Casco::Cerrado {
        let oscura = crin_oscura(crin);
        let m = mascara(retrato, l, &[P::Crin]);
        rellenar(l, &m, |x, _, _, _| if x % 2 == 0 { crin } else { oscura });
        // Donde la crin toca el vacío (ni retrato ni otra pieza), pelo sin
        // fondo en diagonal de abajo a la izquierda hacia arriba a la
        // derecha, turnando glifos; adentro, el patrón (usuario, 2026-12-29).
        let (ancho, alto) = (l.ancho as i64, l.alto as i64);
        let vacia = |x: i64, y: i64| {
            if x < 0 || y < 0 || x >= ancho || y >= alto {
                return true;
            }
            [2 * y, 2 * y + 1].iter().all(|&py| {
                let i = py as usize * l.ancho + x as usize;
                l.base[i].is_none() && l.pintura[i].is_none() && !m[i]
            })
        };
        let contorno: Vec<bool> = (0..alto)
            .flat_map(|y| (0..ancho).map(move |x| (x, y)))
            .map(|(x, y)| {
                [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .iter()
                    .any(|(dx, dy)| vacia(x + dx, y + dy))
            })
            .collect();
        const PELO: [char; 6] = ['🭃', '🭄', '🭆', '🭅', '🭂', '🭊'];
        texturar(l, &m, |x, y| {
            if contorno[y * ancho as usize + x] {
                Some(CeldaRetrato {
                    glifo: PELO[(x * 7 + y * 3) % PELO.len()],
                    estilo: Some(EstiloCeldaRetrato {
                        frente: crin,
                        fondo: None,
                    }),
                })
            } else {
                crin_patron(x, y, crin, oscura)
            }
        });
    }
    if c == Casco::Cerrado {
        ranura(retrato, l);
    }
}

/// En las filas del ojo, la cara y las mejillas quedan negras y el ojo, sin
/// pintar: se lo ve. Cerrado, la ranura queda toda negra: el ojo se apaga en
/// la oscuridad del casco, sin mostrar el párpado (usuario, 2026-12-29).
fn ranura(retrato: &RetratoActor, l: &mut Lienzo) {
    let Some(p) = retrato.parpadeo() else {
        return;
    };
    let (o, ojo) = (p.origen(), p.ojo_cerrado());
    for y in o.y..(o.y + ojo.alto()).min(l.alto) {
        for x in 0..l.ancho {
            if !matches!(
                retrato.parte_del_cuerpo(x, y),
                Some(ParteCuerpo::Cara | ParteCuerpo::Mejillas)
            ) {
                continue;
            }
            let es_ojo = x >= o.x && x < o.x + ojo.ancho() && !l.parpadeando;
            for py in [2 * y, 2 * y + 1] {
                let i = l.i(x, py);
                let c = if es_ojo {
                    None
                } else {
                    Some(ColorRetrato::Negro)
                };
                l.poner(i, c);
            }
        }
    }
}

/// Un color de un dibujo del equipo: de la terminal o RGB.
fn color_equipo(texto: &str) -> Option<ColorRetrato> {
    color_retrato(
        texto
            .strip_prefix(crate::adornos::PREFIJO_TERMINAL)
            .unwrap_or(texto),
    )
}

/// Un dibujo del equipo: su ancho, su alto en píxeles, los píxeles y, por
/// celda, los caracteres que no son de medio bloque (`░`, `▋`…), que se
/// copian enteros.
type Dibujo = (usize, usize, Vec<Px>, Vec<Option<CeldaRetrato>>);

/// Un dibujo del editor, en píxeles.
fn dibujo_en_pixeles(dibujos: &CatalogoEquipo, clave: &str) -> Option<Dibujo> {
    let mut filas = dibujos.dibujo(clave)?;
    // Las filas vacías de abajo no cuentan: el dibujo se apoya en la última
    // que tiene algo.
    while let [resto @ .., ultima] = filas
        && !resto.is_empty()
        && ultima.iter().all(Option::is_none)
    {
        filas = resto;
    }
    let ancho = filas.iter().map(Vec::len).max()?;
    let alto = filas.len() * 2;
    let mut px = vec![None; ancho * alto];
    let mut enteros = vec![None; ancho * filas.len()];
    for (cy, fila) in filas.iter().enumerate() {
        for (x, g) in fila.iter().enumerate() {
            let Some(g) = g else {
                continue;
            };
            let celda = CeldaRetrato {
                glifo: g.caracter.chars().next().unwrap_or(' '),
                estilo: color_equipo(&g.color).map(|frente| EstiloCeldaRetrato {
                    frente,
                    fondo: g.fondo.as_deref().and_then(color_equipo),
                }),
            };
            let (a, b, entero) = mitades(&celda);
            px[2 * cy * ancho + x] = a;
            px[(2 * cy + 1) * ancho + x] = b;
            if entero {
                enteros[cy * ancho + x] = Some(celda);
            }
        }
    }
    Some((ancho, alto, px, enteros))
}

/// La columna del medio de lo marcado con estas partes en la última fila.
fn medio_abajo(retrato: &RetratoActor, l: &Lienzo, partes: &[ParteCuerpo]) -> Option<usize> {
    let y = l.alto.checked_sub(1)?;
    let xs: Vec<usize> = (0..l.ancho)
        .filter(|&x| {
            retrato
                .parte_del_cuerpo(x, y)
                .is_some_and(|p| partes.contains(&p))
        })
        .collect();
    Some((xs.first()? + xs.last()?) / 2)
}

/// La columna del brazo de adelante en la última fila: el medio de lo
/// marcado con `D`. Sin `D`, se supone que está a la izquierda del cuerpo: el
/// medio del tercio izquierdo de lo dibujado en la última fila. Sin nada
/// dibujado, a un cuarto del ancho.
fn brazo_derecho(retrato: &RetratoActor, l: &Lienzo) -> usize {
    medio_abajo(retrato, l, &[ParteCuerpo::BrazoDerecho]).unwrap_or_else(|| {
        let y = l.alto * 2 - 1;
        let xs: Vec<usize> = (0..l.ancho)
            .filter(|&x| l.base[l.i(x, y)].is_some_and(|c| c != ColorRetrato::Reset))
            .collect();
        match (xs.first(), xs.last()) {
            (Some(&a), Some(&b)) => a + (b - a) / 6,
            _ => l.ancho / 4,
        }
    })
}

fn pegar(l: &mut Lienzo, dibujo: &Dibujo, x0: i64, y0: i64) {
    let (ancho, alto, px, enteros) = dibujo;
    for dy in 0..*alto {
        for dx in 0..*ancho {
            let Some(c) = px[dy * ancho + dx] else {
                continue;
            };
            let (x, y) = (x0 + dx as i64, y0 + dy as i64);
            if !l.dentro(x, y) {
                continue;
            }
            let i = l.i(x as usize, y as usize);
            l.poner(i, Some(c));
        }
    }
    // Los caracteres enteros van como un patrón, sobre lo recién pintado.
    if y0 % 2 != 0 {
        return;
    }
    for (k, celda) in enteros.iter().enumerate() {
        let Some(celda) = celda else {
            continue;
        };
        let (x, y) = (x0 + (k % ancho) as i64, y0 / 2 + (k / ancho) as i64);
        if l.dentro(x, 2 * y) {
            l.textura[y as usize * l.ancho + x as usize] = Some(*celda);
        }
    }
}

/// El casco que se sacó para hablar, en la mano derecha: su parte de
/// arriba, abajo y delante del busto, centrada en el brazo de adelante. Es
/// el casco del personaje recortado hasta la visera, o el genérico
/// (`cascoAbierto-mano`, `cascoCerrado-mano`) si su retrato lo pide: por
/// ejemplo, si al casco le dejó un agujero para el turbante.
fn casco_en_la_mano(
    retrato: &RetratoActor,
    capas: &[Option<(PosicionRetrato, &GraficoRetrato)>],
    l: &mut Lienzo,
    c: Casco,
    crin: ColorRetrato,
    dibujos: Option<&CatalogoEquipo>,
) {
    let dibujo = if retrato.casco_generico() {
        casco_generico(dibujos, c, crin)
    } else {
        casco_recortado(retrato, capas, c, crin)
    };
    let Some(d) = dibujo else {
        return;
    };
    if d.0 > l.ancho || d.1 > l.alto * 2 {
        return;
    }
    let medio = brazo_derecho(retrato, l);
    let x0 = medio.saturating_sub(d.0 / 2).min(l.ancho - d.0);
    let y0 = (l.alto * 2 - d.1) as i64;
    pegar(l, &d, x0 as i64, y0);
}

/// El casco genérico, con la crin pintada en dos colores de muestra: el
/// rojo claro de la terminal es la crin y el rojo, su parte oscura.
fn casco_generico(
    dibujos: Option<&CatalogoEquipo>,
    c: Casco,
    crin: ColorRetrato,
) -> Option<Dibujo> {
    let clave = match c {
        Casco::Abierto => "cascoAbierto-mano",
        Casco::Cerrado => "cascoCerrado-mano",
    };
    let mut d = dibujo_en_pixeles(dibujos?, clave)?;
    let tono = |color: ColorRetrato| match color {
        ColorRetrato::RojoClaro => crin,
        ColorRetrato::Rojo => crin_oscura(crin),
        otro => otro,
    };
    for p in d.2.iter_mut().flatten() {
        *p = tono(*p);
    }
    for e in d.3.iter_mut().flatten().filter_map(|c| c.estilo.as_mut()) {
        e.frente = tono(e.frente);
        e.fondo = e.fondo.map(tono);
    }
    Some(d)
}

/// El casco puesto del personaje, recortado hasta la fila de la visera (sin
/// visera, hasta lo alto de la cabeza), como un dibujo.
fn casco_recortado(
    retrato: &RetratoActor,
    capas: &[Option<(PosicionRetrato, &GraficoRetrato)>],
    c: Casco,
    crin: ColorRetrato,
) -> Option<Dibujo> {
    use ParteCuerpo as P;
    let mut puesto = lienzo(retrato, capas);
    casco(retrato, &mut puesto, c, crin);
    let pintada = |x: usize, y: usize| {
        puesto.textura[y * puesto.ancho + x].is_some()
            || puesto.pintura[puesto.i(x, 2 * y)].is_some()
            || puesto.pintura[puesto.i(x, 2 * y + 1)].is_some()
    };
    let filas_de = |partes: &[P]| -> Vec<usize> {
        (0..puesto.alto)
            .filter(|&y| {
                (0..puesto.ancho).any(|x| {
                    retrato
                        .parte_del_cuerpo(x, y)
                        .is_some_and(|p| partes.contains(&p))
                })
            })
            .collect()
    };
    let corte = filas_de(&[P::Visera]).into_iter().max().or_else(|| {
        filas_de(&[P::ArribaDeLaCabeza, P::ExtensionDeArriba])
            .into_iter()
            .max()
    })?;
    let celdas: Vec<(usize, usize)> = (0..=corte)
        .flat_map(|y| (0..puesto.ancho).map(move |x| (x, y)))
        .filter(|&(x, y)| pintada(x, y))
        .collect();
    let arriba = celdas.iter().map(|c| c.1).min()?;
    let izquierda = celdas.iter().map(|c| c.0).min()?;
    let derecha = celdas.iter().map(|c| c.0).max()?;
    let (ancho, alto) = (derecha - izquierda + 1, corte - arriba + 1);
    let mut px = vec![None; ancho * alto * 2];
    let mut enteros = vec![None; ancho * alto];
    for (x, y) in celdas {
        let (dx, dy) = (x - izquierda, y - arriba);
        for mitad in 0..2 {
            px[(2 * dy + mitad) * ancho + dx] = puesto.pintura[puesto.i(x, 2 * y + mitad)];
        }
        enteros[dy * ancho + dx] = puesto.textura[y * puesto.ancho + x];
    }
    Some((ancho, alto * 2, px, enteros))
}

/// El color de la piel sacado del retrato: el más común en la cara y las
/// mejillas, sin contar el negro ni el fondo. Sin grilla, un tono de piel.
fn piel_de_la_cara(retrato: &RetratoActor, l: &Lienzo) -> ColorRetrato {
    let mut cuentas: Vec<(ColorRetrato, usize)> = Vec::new();
    for y in 0..l.alto * 2 {
        for x in 0..l.ancho {
            let parte = retrato.parte_del_cuerpo(x, y / 2);
            if !matches!(parte, Some(ParteCuerpo::Cara | ParteCuerpo::Mejillas)) {
                continue;
            }
            let Some(c) = l.base[l.i(x, y)] else {
                continue;
            };
            if matches!(c, ColorRetrato::Reset | ColorRetrato::Negro) {
                continue;
            }
            match cuentas.iter_mut().find(|(o, _)| *o == c) {
                Some((_, n)) => *n += 1,
                None => cuentas.push((c, 1)),
            }
        }
    }
    cuentas
        .into_iter()
        .rev()
        .max_by_key(|(_, n)| *n)
        .map_or(ColorRetrato::Rgb(200, 150, 110), |(c, _)| c)
}

/// La sombra de un color: el oscuro de los 16 de la terminal, o el RGB más
/// oscuro.
fn sombra(c: ColorRetrato) -> ColorRetrato {
    use ColorRetrato as C;
    let oscuro = |r: u8, g: u8, b: u8| {
        let f = |v: u8| (u16::from(v) * 6 / 10) as u8;
        C::Rgb(f(r), f(g), f(b))
    };
    match c {
        C::RojoClaro => C::Rojo,
        C::VerdeClaro => C::Verde,
        C::AmarilloClaro => C::Amarillo,
        C::AzulClaro => C::Azul,
        C::MagentaClaro => C::Magenta,
        C::CianClaro => C::Cian,
        C::Blanco => C::Gris,
        C::Gris => C::GrisOscuro,
        C::GrisOscuro => C::GrisMuyOscuro,
        C::Rojo => oscuro(128, 0, 0),
        C::Verde => oscuro(0, 128, 0),
        C::Amarillo => oscuro(128, 128, 0),
        C::Azul => oscuro(0, 0, 128),
        C::Magenta => oscuro(128, 0, 128),
        C::Cian => oscuro(0, 128, 128),
        C::Rgb(r, g, b) => oscuro(r, g, b),
        otro => otro,
    }
}

/// Las columnas del mango de un arma: de la primera a la última dibujada en
/// la fila de abajo del dibujo.
fn mango(d: &Dibujo) -> (usize, usize) {
    let xs: Vec<usize> = (0..d.0)
        .filter(|&x| d.2[(d.1 - 1) * d.0 + x].is_some())
        .collect();
    match (xs.first(), xs.last()) {
        (Some(&a), Some(&b)) => (a, b),
        _ => (d.0 / 2, d.0 / 2),
    }
}

/// Las columnas del hueco de la mano por donde pasa el mango: las vacías
/// entre lo pintado en la fila de abajo del dibujo. Sin hueco, la del medio.
fn hueco(d: &Dibujo) -> (usize, usize) {
    let fila = &d.2[(d.1 - 1) * d.0..d.1 * d.0];
    let pintadas: Vec<usize> = (0..d.0).filter(|&x| fila[x].is_some()).collect();
    if let (Some(&primera), Some(&ultima)) = (pintadas.first(), pintadas.last()) {
        let vacias: Vec<usize> = (primera..ultima).filter(|&x| fila[x].is_none()).collect();
        if let (Some(&a), Some(&b)) = (vacias.first(), vacias.last()) {
            return (a, b);
        }
    }
    (d.0 / 2, d.0 / 2)
}

/// Cuánto más a la derecha va la mano con el arma que el brazo de
/// adelante: deja ver el hombro y lo que cuelga de él (usuario, 2026-12-29).
const CORRIDA_MANO: usize = 5;

fn clave_arma(a: Arma) -> Option<&'static str> {
    match a {
        Arma::Espada => Some("espada-retrato"),
        Arma::Hacha => Some("hacha-retrato"),
        Arma::Maza => Some("maza-retrato"),
        Arma::Lanza => None,
    }
}

/// Lo que cuelga en la espalda: el carcaj de los arcos.
fn clave_espalda(_: ArmaDistancia) -> &'static str {
    "carcaj-retrato"
}

/// Pega un dibujo detrás del busto: solo donde el retrato no tiene nada.
/// Los caracteres enteros (`░`, `│`…) van solo en las celdas donde el
/// retrato no tiene nada en ninguna de sus dos mitades.
fn pegar_detras(l: &mut Lienzo, dibujo: &Dibujo, x0: i64, y0: i64) {
    let (ancho, alto, px, enteros) = dibujo;
    let libre = |l: &Lienzo, i: usize| l.base[i].is_none_or(|b| b == ColorRetrato::Reset);
    for dy in 0..*alto {
        for dx in 0..*ancho {
            let Some(c) = px[dy * ancho + dx] else {
                continue;
            };
            let (x, y) = (x0 + dx as i64, y0 + dy as i64);
            if !l.dentro(x, y) {
                continue;
            }
            let i = l.i(x as usize, y as usize);
            if l.base[i].is_some_and(|b| b != ColorRetrato::Reset) {
                continue;
            }
            l.poner(i, Some(c));
        }
    }
    // Los caracteres enteros, sobre lo recién pintado.
    if y0 % 2 == 0 {
        for (k, celda) in enteros.iter().enumerate() {
            let Some(celda) = celda else {
                continue;
            };
            let (x, y) = (x0 + (k % ancho) as i64, y0 / 2 + (k / ancho) as i64);
            if !l.dentro(x, 2 * y) {
                continue;
            }
            let (arriba, abajo) = (
                l.i(x as usize, 2 * y as usize),
                l.i(x as usize, 2 * y as usize + 1),
            );
            if libre(l, arriba) && libre(l, abajo) {
                l.textura[y as usize * l.ancho + x as usize] = Some(*celda);
            }
        }
    }
}

fn clave_escudo(e: Escudo) -> &'static str {
    match e {
        Escudo::Chico => "escudoChico-retrato",
        Escudo::Mediano => "escudoMediano-retrato",
        Escudo::Grande => "escudoGrande-retrato",
    }
}

/// Vuelve a escribir una celda con sus dos píxeles (§3.5). El «reset» solo
/// puede ir de fondo.
fn celda(a: Px, b: Px) -> CeldaRetrato {
    use ColorRetrato::Reset;
    let estilo = |frente, fondo| Some(EstiloCeldaRetrato { frente, fondo });
    let (glifo, estilo) = match (a, b) {
        (None, None) => (' ', None),
        (Some(x), Some(y)) if x == y => {
            if x == Reset {
                (' ', estilo(Reset, Some(Reset)))
            } else {
                ('█', estilo(x, None))
            }
        }
        (Some(Reset), None) | (None, Some(Reset)) => (' ', estilo(Reset, Some(Reset))),
        (Some(x), None) => ('▀', estilo(x, None)),
        (None, Some(y)) => ('▄', estilo(y, None)),
        (Some(Reset), Some(y)) => ('▄', estilo(y, Some(Reset))),
        (Some(x), Some(y)) => ('▀', estilo(x, Some(y))),
    };
    CeldaRetrato { glifo, estilo }
}

/// La capa del equipo: del tamaño de la base, transparente donde no hay
/// nada puesto. `capas` son las del retrato en ese momento (`capas()`), y
/// `crin` el color de la crin.
pub fn vestir(
    retrato: &RetratoActor,
    capas: &[Option<(PosicionRetrato, &GraficoRetrato)>],
    puesto: &EquipoPuesto,
    crin: ColorRetrato,
    dibujos: Option<&CatalogoEquipo>,
) -> GraficoRetrato {
    let mut l = lienzo(retrato, capas);
    use ParteCuerpo as P;
    // Lo de la espalda va primero y solo donde no está el busto: queda
    // detrás, asomando a la izquierda de la imagen, sobre el hombro del
    // brazo de adelante (usuario, 2026-12-29).
    if let Some(d) = puesto
        .espalda
        .and_then(|a| dibujos.and_then(|d| dibujo_en_pixeles(d, clave_espalda(a))))
    {
        // Un renglón más abajo y una columna a la derecha del brazo, para
        // que se apoye en el hombro (usuario, 2026-12-29).
        let x = (brazo_derecho(retrato, &l) + 1).saturating_sub(d.0 / 2);
        let y = (l.alto * 2) as i64 - d.1 as i64 - (l.alto as i64) / 2 + 2;
        // En una fila par, para que entren los caracteres enteros.
        let y = y - y.rem_euclid(2);
        pegar_detras(&mut l, &d, x as i64, y);
    }
    if let Some(a) = puesto.armadura {
        armadura(retrato, &mut l, a);
    }
    if let Some(c) = puesto.casco {
        casco(retrato, &mut l, c, crin);
    }
    if let Some(e) = puesto.escudo
        && let Some(d) = dibujos.and_then(|d| dibujo_en_pixeles(d, clave_escudo(e)))
    {
        let medio = medio_abajo(retrato, &l, &[P::Pecho, P::BrazoDerecho, P::BrazoIzquierdo])
            .unwrap_or(l.ancho / 2);
        let x = medio.min(l.ancho.saturating_sub(d.0));
        let y = (l.alto * 2) as i64 - d.1 as i64;
        pegar(&mut l, &d, x as i64, y);
    }
    if let Some(c) = puesto.casco_en_la_mano {
        casco_en_la_mano(retrato, capas, &mut l, c, crin, dibujos);
    }
    // El arma en la mano derecha, levantada y delante de todo: la lanza o el
    // arma corta (usuario, 2026-12-29). Con ella, la mano que la agarra.
    let arma = match puesto.en_la_mano {
        Some(EnLaMano::Lanza) => Some("lanza-retrato"),
        Some(EnLaMano::ArcoLargo) => Some("arcoLargo-retrato"),
        Some(EnLaMano::ArcoCorto) => Some("arcoCorto-retrato"),
        Some(EnLaMano::Jabalinas) => Some("jabalinas-retrato"),
        Some(EnLaMano::Corta(a)) => clave_arma(a),
        None => None,
    };
    if let Some(d) = arma.and_then(|clave| dibujos.and_then(|d| dibujo_en_pixeles(d, clave))) {
        let mano = dibujos.and_then(|d| dibujo_en_pixeles(d, "mano-retrato"));
        // Las cuentas van en medias columnas, para centrar un mango de
        // cualquier ancho en el hueco de la mano.
        let (a, b) = mango(&d);
        let x = (brazo_derecho(retrato, &l) + CORRIDA_MANO) as i64;
        // El medio del mango, en el medio de la columna del brazo.
        let mut x_arma = x - (a + b) as i64 / 2;
        // El medio del hueco de la mano, en el medio del mango.
        let mut x_mano = mano.as_ref().map(|m| {
            let (h1, h2) = hueco(m);
            x_arma + ((a + b) as i64 - (h1 + h2) as i64).div_euclid(2)
        });
        // Si algo se pasa del borde izquierdo, los dos se corren a la derecha.
        let corrida = (-x_arma).max(-x_mano.unwrap_or(0)).max(0);
        x_arma += corrida;
        x_mano = x_mano.map(|x| x + corrida);
        let y = (l.alto * 2) as i64 - d.1 as i64;
        pegar(&mut l, &d, x_arma, y);
        // La mano, pintada con dos colores de muestra: el magenta claro es
        // la piel y el magenta, su sombra.
        if let (Some(mut m), Some(x_mano)) = (mano, x_mano) {
            let piel = retrato
                .piel()
                .unwrap_or_else(|| piel_de_la_cara(retrato, &l));
            let tono = |c: ColorRetrato| match c {
                ColorRetrato::MagentaClaro => piel,
                ColorRetrato::Magenta => sombra(piel),
                otro => otro,
            };
            for p in m.2.iter_mut().flatten() {
                *p = tono(*p);
            }
            for e in m.3.iter_mut().flatten().filter_map(|c| c.estilo.as_mut()) {
                e.frente = tono(e.frente);
                e.fondo = e.fondo.map(tono);
            }
            let y = (l.alto * 2) as i64 - m.1 as i64;
            pegar(&mut l, &m, x_mano, y);
        }
    }
    let mut celdas = vec![
        CeldaRetrato {
            glifo: ' ',
            estilo: None
        };
        l.ancho * l.alto
    ];
    for y in 0..l.alto {
        for x in 0..l.ancho {
            let (i, j) = (l.i(x, 2 * y), l.i(x, 2 * y + 1));
            if let Some(t) = l.textura[y * l.ancho + x] {
                celdas[y * l.ancho + x] = t;
                continue;
            }
            if l.pintura[i].is_none() && l.pintura[j].is_none() {
                continue;
            }
            celdas[y * l.ancho + x] = celda(l.pintura[i].or(l.base[i]), l.pintura[j].or(l.base[j]));
        }
    }
    GraficoRetrato::desde_celdas(l.ancho, celdas)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn retrato(ruta: &str) -> RetratoActor {
        let raiz = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        if ruta.starts_with("assets") {
            return crate::contenido::cargar_retrato(&raiz.join(ruta)).expect("retrato");
        }
        let contenido =
            crate::contenido::cargar_contenido(&raiz.join("content/base")).expect("contenido");
        let (id, _) = contenido
            .claves_actores()
            .find(|(_, c)| *c == "sirviente")
            .expect("Nadin");
        contenido
            .presentacion()
            .actores()
            .iter()
            .find(|a| a.id() == id)
            .and_then(|a| a.retrato())
            .expect("retrato")
            .clone()
    }

    fn con(r: &RetratoActor, casco: Casco) -> GraficoRetrato {
        let puesto = EquipoPuesto {
            casco: Some(casco),
            ..Default::default()
        };
        vestir(
            r,
            &r.capas(None, false, None),
            &puesto,
            ColorRetrato::Rojo,
            None,
        )
    }

    fn tocadas(g: &GraficoRetrato, r: &RetratoActor, parte: ParteCuerpo) -> (usize, usize) {
        let mut n = (0, 0);
        for (i, c) in g.celdas().iter().enumerate() {
            if r.parte_del_cuerpo(i % g.ancho(), i / g.ancho()) == Some(parte) {
                n.1 += 1;
                if c.estilo.is_some() {
                    n.0 += 1;
                }
            }
        }
        n
    }

    #[test]
    fn el_casco_abierto_deja_la_cara_y_el_cerrado_solo_el_ojo() {
        let r = retrato("content/base/actors/sirviente.ron");
        let abierto = con(&r, Casco::Abierto);
        let (a, total) = tocadas(&abierto, &r, ParteCuerpo::ArribaDeLaCabeza);
        assert_eq!(a, total);
        assert_eq!(tocadas(&abierto, &r, ParteCuerpo::Cara).0, 0);
        assert_eq!(tocadas(&abierto, &r, ParteCuerpo::ExtensionDeArriba).0, 0);
        let cerrado = con(&r, Casco::Cerrado);
        let (c, total) = tocadas(&cerrado, &r, ParteCuerpo::Cara);
        let ojo = r.parpadeo().expect("ojo");
        assert_eq!(c, total - ojo.ojo_cerrado().ancho());
        let i = ojo.origen().y * cerrado.ancho() + ojo.origen().x;
        assert!(cerrado.celdas()[i].estilo.is_none());
    }

    #[test]
    fn sin_marcas_no_cambia_nada() {
        let r = retrato("assets/terminal/alternativos/ascii/actors/sirviente.ron");
        let g = con(&r, Casco::Cerrado);
        assert!(g.celdas().iter().all(|c| c.estilo.is_none()));
    }

    #[test]
    fn en_el_borde_del_dibujo_se_pinta_solo_la_mitad_llena() {
        let r = retrato("content/base/actors/sirviente.ron");
        let l = lienzo(&r, &r.capas(None, false, None));
        let partes = [
            ParteCuerpo::ArribaDeLaCabeza,
            ParteCuerpo::Cuello,
            ParteCuerpo::BrazoDerecho,
        ];
        let m = mascara(&r, &l, &partes);
        let mut bordes = 0;
        for y in 0..l.alto {
            for x in 0..l.ancho {
                let (i, j) = (l.i(x, 2 * y), l.i(x, 2 * y + 1));
                if m[i] != m[j] {
                    bordes += 1;
                    let lleno = |k: usize| l.cuerpo[k].is_some_and(|c| c != ColorRetrato::Reset);
                    assert_eq!((m[i], m[j]), (lleno(i), lleno(j)));
                }
            }
        }
        assert!(bordes > 0);
    }

    #[test]
    fn una_celda_se_vuelve_a_escribir_con_sus_dos_mitades() {
        let gris = ColorRetrato::Gris;
        let rojo = ColorRetrato::Rojo;
        assert_eq!(celda(Some(gris), Some(gris)).glifo, '█');
        assert_eq!(celda(Some(gris), None).glifo, '▀');
        assert_eq!(celda(None, Some(gris)).glifo, '▄');
        let c = celda(Some(gris), Some(rojo));
        assert_eq!((c.glifo, c.estilo.and_then(|e| e.fondo)), ('▀', Some(rojo)));
        let c = celda(Some(ColorRetrato::Reset), Some(rojo));
        assert_eq!(
            (c.glifo, c.estilo.and_then(|e| e.fondo)),
            ('▄', Some(ColorRetrato::Reset))
        );
    }
}
#[cfg(test)]
mod pruebas_en_mano {
    use super::*;

    /// La lanza va siempre en la mano; sin lanza, la principal. La otra
    /// queda en el cinturón.
    #[test]
    fn en_la_mano_va_la_lanza_o_la_principal() {
        let con = |armas: &[Arma]| {
            let mut p = EquipoPuesto::default();
            armas.iter().for_each(|a| p.poner(PiezaEquipo::Arma(*a)));
            p
        };
        assert_eq!(
            con(&[Arma::Lanza, Arma::Espada]).en_la_mano,
            Some(EnLaMano::Lanza)
        );
        // Primero la secundaria y después la principal, que queda.
        assert_eq!(
            con(&[Arma::Espada, Arma::Hacha]).en_la_mano,
            Some(EnLaMano::Corta(Arma::Hacha))
        );
        // El arco largo, antes que la espada y después de la lanza; al
        // hablar, lo de la espalda queda (contrato 23, §14).
        let mut p = EquipoPuesto::default();
        p.poner(PiezaEquipo::Distancia(ArmaDistancia::ArcoLargo));
        p.poner(PiezaEquipo::Arma(Arma::Espada));
        assert_eq!(p.en_la_mano, Some(EnLaMano::ArcoLargo));
        let mut q = EquipoPuesto::default();
        q.poner(PiezaEquipo::Arma(Arma::Lanza));
        q.poner(PiezaEquipo::Distancia(ArmaDistancia::ArcoLargo));
        assert_eq!(q.en_la_mano, Some(EnLaMano::Lanza));
        assert_eq!(q.al_hablar().espalda, Some(ArmaDistancia::ArcoLargo));
        // El arco corto y las jabalinas, en la mano como el arco largo; con
        // lanza no se ven. Las jabalinas no cuelgan en la espalda.
        let mut j = EquipoPuesto::default();
        j.poner(PiezaEquipo::Distancia(ArmaDistancia::Jabalinas));
        assert_eq!((j.en_la_mano, j.espalda), (Some(EnLaMano::Jabalinas), None));
        let mut c = EquipoPuesto::default();
        c.poner(PiezaEquipo::Arma(Arma::Lanza));
        c.poner(PiezaEquipo::Distancia(ArmaDistancia::ArcoCorto));
        assert_eq!(c.en_la_mano, Some(EnLaMano::Lanza));
    }
}
