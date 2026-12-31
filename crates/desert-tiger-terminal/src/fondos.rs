//! Los fondos de los eventos: tapan el mapa, detrás de los bustos.
use crate::recursos::RecursosVisuales;
use desert_tiger_app::{ClaveTipoTile, FondoEvento};
use ratatui::{Frame, buffer::Buffer, layout::Rect, style::Color, style::Style};

/// Cuántas filas arriba del borde de abajo va el horizonte: a la altura de la
/// boca de los bustos, que se apoyan en ese borde.
const HORIZONTE: u16 = 6;

type Rgb = [f32; 3];

/// El color de toda la pantalla; sin color, el fondo de la terminal.
fn color(fondo: FondoEvento) -> Option<Color> {
    match fondo {
        FondoEvento::Rojo => Some(Color::Rgb(128, 16, 16)),
        FondoEvento::Amanecer => Some(Color::Rgb(112, 80, 68)),
        FondoEvento::Atardecer => Some(Color::Rgb(100, 54, 34)),
        FondoEvento::Noche => Some(Color::Rgb(14, 18, 40)),
        FondoEvento::Negro
        | FondoEvento::Mar
        | FondoEvento::MarDeDia
        | FondoEvento::MarAmanecer
        | FondoEvento::MarAtardecer
        | FondoEvento::MarDeNoche => None,
    }
}

pub(crate) fn dibujar(
    frame: &mut Frame<'_>,
    area: Rect,
    fondo: FondoEvento,
    recursos: &RecursosVisuales,
    paso: usize,
) {
    let lienzo = recursos.paleta.fondo_pantalla(color(fondo));
    let estilo = Style::reset().bg(lienzo);
    let buffer = frame.buffer_mut();
    for y in area.y..area.bottom() {
        for x in area.x..area.right() {
            if let Some(c) = buffer.cell_mut((x, y)) {
                c.reset();
                c.set_style(estilo);
            }
        }
    }
    let horizonte = area.bottom().saturating_sub(HORIZONTE).max(area.y);
    let mut cielo = Cielo {
        buffer,
        area,
        horizonte,
        paso,
        ascii: recursos.ascii,
    };
    match fondo {
        FondoEvento::Mar => {}
        FondoEvento::MarDeDia => cielo.dia(),
        FondoEvento::MarAmanecer => cielo.sol_bajo(&AMANECER),
        FondoEvento::MarAtardecer => cielo.sol_bajo(&ATARDECER),
        FondoEvento::MarDeNoche => cielo.noche(),
        _ => return,
    }
    // El patrón del mar del mapa, en una sola fila.
    let clave = ClaveTipoTile::nueva("agua".to_owned()).expect("clave de agua válida");
    for x in area.x..area.right() {
        let agua = recursos.tile(&clave, usize::from(x), 0, paso);
        if let Some(c) = buffer.cell_mut((x, horizonte)) {
            c.set_char(agua.glifo).set_style(agua.estilo.bg(lienzo));
        }
    }
}

/// Los colores de un sol en el horizonte, del más cercano al más lejano.
struct Luz {
    sol: Rgb,
    colores: [Rgb; 4],
}
const ATARDECER: Luz = Luz {
    sol: [255., 190., 90.],
    colores: [
        [235., 130., 85.],
        [200., 85., 110.],
        [125., 60., 125.],
        [50., 35., 80.],
    ],
};
const AMANECER: Luz = Luz {
    sol: [255., 225., 150.],
    colores: [
        [235., 185., 120.],
        [205., 135., 130.],
        [115., 100., 145.],
        [45., 55., 90.],
    ],
};

struct Cielo<'a> {
    buffer: &'a mut Buffer,
    area: Rect,
    horizonte: u16,
    paso: usize,
    ascii: bool,
}
impl Cielo<'_> {
    fn poner(&mut self, x: u16, y: u16, glifo: char, [r, g, b]: Rgb) {
        if self.area.contains((x, y).into())
            && let Some(c) = self.buffer.cell_mut((x, y))
        {
            c.set_char(if self.ascii { en_ascii(glifo) } else { glifo });
            c.set_fg(Color::Rgb(r as u8, g as u8, b as u8));
        }
    }
    /// La columna a esa parte del ancho: a la derecha, lejos de los bustos.
    fn columna(&self, parte: f32) -> u16 {
        self.area.x + (f32::from(self.area.width) * parte) as u16
    }
    fn alto(&self) -> f32 {
        f32::from(self.horizonte.saturating_sub(self.area.y)).max(1.)
    }
    fn dia(&mut self) {
        let alto = self.alto();
        for y in self.area.y..self.horizonte {
            // 0 en el horizonte, 1 arriba de todo.
            let altura = f32::from(self.horizonte - y) / alto;
            for x in self.area.x..self.area.right() {
                let luz = (1. - altura / 0.55).max(0.);
                let n = nube(x, y);
                if n > 0.66 && altura > 0.12 {
                    let c = mezclar([70., 95., 110.], [150., 175., 185.], (n - 0.66) * 4.);
                    self.tramar(x, y, 0.35 + (n - 0.66) * 1.6, c);
                } else {
                    let c = mezclar([20., 65., 90.], [60., 150., 170.], luz);
                    self.tramar(x, y, luz * 0.55, c);
                }
            }
        }
        let (x, y) = (self.columna(0.92), self.area.y + 1);
        self.despejar(x, y);
        self.poner(x, y, '☀', [250., 225., 130.]);
        self.estela(x, [90., 170., 185.]);
    }
    fn sol_bajo(&mut self, luz: &Luz) {
        let sol = self.columna(0.8);
        // Llega más lejos a los costados que para arriba.
        let largo = f32::from(self.area.width) * 0.6;
        let alto = self.alto() * 0.95;
        for y in self.area.y..self.horizonte {
            for x in self.area.x..self.area.right() {
                let dx = f32::from(x.abs_diff(sol)) / largo;
                let dy = f32::from(self.horizonte - y) / alto;
                let lejos = (dx * dx + dy * dy).sqrt();
                let n = nube(x, y);
                // Las nubes reciben la luz desde más lejos que el cielo.
                let (fuerza, tono) = if n > 0.6 {
                    ((1.15 - lejos) * 0.85, lejos * 0.8)
                } else {
                    ((1. - lejos).max(0.).powi(2) * 0.75, lejos)
                };
                self.tramar(x, y, fuerza, degradar(&luz.colores, tono));
            }
        }
        let y = self.horizonte.saturating_sub(1);
        self.despejar(sol, y);
        self.poner(sol, y, '☀', luz.sol);
        self.estela(sol, luz.colores[0]);
    }
    fn noche(&mut self) {
        let alto = self.alto();
        let agua = f32::from(self.area.bottom().saturating_sub(self.horizonte + 1));
        for y in self.area.y..self.horizonte {
            for x in self.area.x..self.area.right() {
                let azar = revolver(x, y);
                if azar % 53 != 0 {
                    continue;
                }
                // Pocas titilan, y cada una a su tiempo.
                let titila = azar / 53 % 4 == 0 && (self.paso / 3 + azar as usize) % 7 == 0;
                let brillo = if titila { 0.45 } else { 1. };
                let (glifo, color) = match azar / 212 % 9 {
                    0 => ('✦', [205., 215., 235.]),
                    1 | 2 => ('•', [150., 160., 195.]),
                    _ => ('·', [120., 130., 165.]),
                };
                self.poner(x, y, glifo, color.map(|c| c * brillo));
                // En el agua, a la misma distancia del horizonte, apretada:
                // el mar ocupa menos filas que el cielo.
                if glifo != '·' {
                    let hondo = f32::from(self.horizonte - y) / alto * agua;
                    let abajo = self.horizonte + 1 + hondo as u16;
                    let corre = (self.paso / 4 + azar as usize) % 2;
                    self.poner(
                        x + corre as u16,
                        abajo,
                        '╵',
                        color.map(|c| c * brillo * 0.45),
                    );
                }
            }
        }
        let (x, y) = (self.columna(0.92), self.area.y + 1);
        self.despejar(x, y);
        self.poner(x, y, '☾', [235., 230., 205.]);
        self.estela(x, [120., 125., 150.]);
    }
    /// Un lugar vacío alrededor del sol o de la luna, para que se lea.
    fn despejar(&mut self, x: u16, y: u16) {
        for x in x.saturating_sub(1)..=x + 1 {
            self.poner(x, y, ' ', [0.; 3]);
        }
    }
    /// El reflejo del sol o de la luna: rayas que se angostan al acercarse.
    fn estela(&mut self, centro: u16, color: Rgb) {
        for y in self.horizonte + 1..self.area.bottom() {
            let hondo = y - self.horizonte;
            let ancho = 1 + hondo;
            for x in centro.saturating_sub(ancho)..=centro + ancho {
                // Cambia despacio, como el agua.
                let azar = revolver(x, y.wrapping_add((self.paso / 4) as u16 * 31));
                if azar % 5 < 2 {
                    let brillo = 0.75 - f32::from(hondo) * 0.09;
                    self.poner(x, y, '╌', color.map(|c| c * brillo.max(0.2)));
                }
            }
        }
    }
    /// Pinta con una trama de vetas a lo largo: cuanta más luz, más vetas,
    /// más llenas y más claras.
    fn tramar(&mut self, x: u16, y: u16, fuerza: f32, color: Rgb) {
        let fuerza = fuerza.clamp(0., 1.);
        let grano = (revolver(x, y) % 1000) as f32 / 1000.;
        let umbral = veta(x, y) * 0.7 + grano * 0.3;
        let glifo = match fuerza * 1.7 - umbral {
            n if n < 0. => return,
            n if n < 0.12 => '·',
            n if n < 0.85 => '░',
            _ => '▒',
        };
        let brillo = 0.35 + 0.65 * (fuerza * 1.6).min(1.);
        self.poner(x, y, glifo, color.map(|c| c * brillo));
    }
}
fn en_ascii(glifo: char) -> char {
    match glifo {
        '☀' => 'O',
        '☾' => 'C',
        '✦' | '•' => '*',
        '·' => '.',
        '░' => ':',
        '▒' => '%',
        '╌' => '-',
        '╵' => '\'',
        c => c,
    }
}
fn mezclar(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0., 1.);
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}
fn degradar(colores: &[Rgb; 4], t: f32) -> Rgb {
    let t = t.clamp(0., 1.) * 3.;
    let i = (t as usize).min(2);
    mezclar(colores[i], colores[i + 1], t - i as f32)
}
/// Un número al azar, siempre el mismo para la misma celda.
fn revolver(x: u16, y: u16) -> u32 {
    let mut n = u32::from(x).wrapping_mul(0x9e37_79b1) ^ u32::from(y).wrapping_mul(0x85eb_ca77);
    n = (n ^ (n >> 15)).wrapping_mul(0x2c1b_3c6d);
    n = (n ^ (n >> 12)).wrapping_mul(0x297a_2d39);
    n ^ (n >> 15)
}
/// Manchas suaves, de 0 a 1, de ese ancho y ese alto.
fn manchas(x: u16, y: u16, ancho: f32, alto: f32, corrida: u16) -> f32 {
    let (fx, fy) = (f32::from(x) / ancho, f32::from(y) / alto);
    let (ix, iy) = (fx as u16 + corrida, fy as u16 + corrida);
    let punto = |dx, dy| (revolver(ix + dx, iy + dy) % 1000) as f32 / 1000.;
    let suave = |t: f32| t * t * (3. - 2. * t);
    let (tx, ty) = (suave(fx.fract()), suave(fy.fract()));
    let fila = |dy| punto(0, dy) + (punto(1, dy) - punto(0, dy)) * tx;
    fila(0) + (fila(1) - fila(0)) * ty
}
/// Cuánta nube hay: manchas largas y finas.
fn nube(x: u16, y: u16) -> f32 {
    manchas(x, y, 22., 2.5, 7) * 0.7 + manchas(x, y, 7., 1.3, 90) * 0.3
}
/// Rayas de una sola fila.
fn veta(x: u16, y: u16) -> f32 {
    manchas(x, y, 6., 1., 200)
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};

    /// En cualquier tamaño, el mar usa el fondo de la terminal y no llena la
    /// pantalla de luz.
    #[test]
    fn los_mares_no_llenan_la_pantalla() {
        let raiz = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/terminal");
        let recursos = RecursosVisuales::cargar(&raiz).unwrap();
        for (ancho, alto) in [(1, 1), (20, 8), (91, 29), (240, 70)] {
            for fondo in [
                FondoEvento::Mar,
                FondoEvento::MarDeDia,
                FondoEvento::MarAmanecer,
                FondoEvento::MarAtardecer,
                FondoEvento::MarDeNoche,
            ] {
                let mut t = Terminal::new(TestBackend::new(ancho, alto)).unwrap();
                t.draw(|f| dibujar(f, f.area(), fondo, &recursos, 5))
                    .unwrap();
                let b = t.backend().buffer();
                assert!(b.content.iter().all(|c| c.bg == Color::Reset), "{fondo:?}");
                let llenas = b.content.iter().filter(|c| c.symbol() != " ").count();
                if alto > 20 {
                    assert!(llenas * 10 < b.content.len() * 7, "{fondo:?}: {llenas}");
                }
                if std::env::var_os("VER_FONDOS").is_some() && ancho == 91 {
                    println!("## {fondo:?}");
                    for (i, c) in b.content.iter().enumerate() {
                        let Color::Rgb(r, g, a) = c.fg else {
                            print!("{}{}", c.symbol(), if i % 91 == 90 { "\n" } else { "" });
                            continue;
                        };
                        print!("\x1b[38;2;{r};{g};{a}m{}\x1b[0m", c.symbol());
                        if i % 91 == 90 {
                            println!();
                        }
                    }
                }
            }
        }
    }
}
