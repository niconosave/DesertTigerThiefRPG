//! Los fondos de los eventos: tapan el mapa, detrás de los bustos.
use crate::recursos::RecursosVisuales;
use desert_tiger_app::{ClaveTipoTile, FondoEvento};
use ratatui::{Frame, layout::Rect, style::Color, style::Style};

/// Cuántas filas arriba del borde de abajo va el horizonte: a la altura de la
/// boca de los bustos, que se apoyan en ese borde.
const HORIZONTE: u16 = 6;

fn color(fondo: FondoEvento) -> Color {
    match fondo {
        FondoEvento::Negro | FondoEvento::Mar => Color::Rgb(0, 0, 0),
        FondoEvento::Rojo => Color::Rgb(128, 16, 16),
        FondoEvento::Amanecer => Color::Rgb(112, 80, 68),
        FondoEvento::Atardecer => Color::Rgb(100, 54, 34),
        FondoEvento::Noche => Color::Rgb(14, 18, 40),
    }
}

pub(crate) fn dibujar(
    frame: &mut Frame<'_>,
    area: Rect,
    fondo: FondoEvento,
    recursos: &RecursosVisuales,
    paso: usize,
) {
    let estilo = Style::reset().bg(color(fondo));
    for y in area.y..area.bottom() {
        for x in area.x..area.right() {
            if let Some(c) = frame.buffer_mut().cell_mut((x, y)) {
                c.reset();
                c.set_style(estilo);
            }
        }
    }
    if fondo != FondoEvento::Mar {
        return;
    }
    // El patrón del mar del mapa, en una sola fila.
    let clave = ClaveTipoTile::nueva("agua".to_owned()).expect("clave de agua válida");
    let y = area.bottom().saturating_sub(HORIZONTE).max(area.y);
    for x in area.x..area.right() {
        let agua = recursos.tile(&clave, usize::from(x), 0, paso);
        if let Some(c) = frame.buffer_mut().cell_mut((x, y)) {
            c.set_char(agua.glifo)
                .set_style(agua.estilo.bg(color(fondo)));
        }
    }
}
