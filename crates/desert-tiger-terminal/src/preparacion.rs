//! La viñeta antes del combate (contrato 21, §10): la mesa con el equipo,
//! el globo de pensamiento sobre el retrato del jugador, los diálogos como
//! subtítulos y el montaje del equipo junto a los retratos.
use desert_tiger_app::{CatalogoEquipo, GlifoAdorno, IdActor, PiezaVista};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use unicode_width::UnicodeWidthStr;

/// Los dibujos del equipo, cargados al empezar.
pub(crate) static CATALOGO_EQUIPO: std::sync::OnceLock<CatalogoEquipo> = std::sync::OnceLock::new();

const MADERA: Color = Color::Rgb(120, 80, 45);
const MADERA_OSCURA: Color = Color::Rgb(80, 52, 30);
const GLOBO: Color = Color::Rgb(235, 235, 225);
const NEGRO: Color = Color::Rgb(0, 0, 0);

fn dibujo(clave: &str) -> Option<&'static [Vec<Option<GlifoAdorno>>]> {
    CATALOGO_EQUIPO.get()?.dibujo(clave)
}

fn ancho_dibujo(clave: &str) -> u16 {
    dibujo(clave)
        .and_then(|d| d.iter().map(Vec::len).max())
        .unwrap_or(1) as u16
}

fn alto_dibujo(clave: &str) -> u16 {
    dibujo(clave).map_or(1, <[_]>::len) as u16
}

/// Pone un carácter, si cae adentro del recorte.
fn poner(frame: &mut Frame<'_>, recorte: Rect, x: i64, y: i64, s: &str, estilo: Style) {
    if x < i64::from(recorte.x)
        || y < i64::from(recorte.y)
        || x >= i64::from(recorte.right())
        || y >= i64::from(recorte.bottom())
    {
        return;
    }
    if let Some(c) = frame.buffer_mut().cell_mut((x as u16, y as u16)) {
        c.set_symbol(s).set_style(estilo);
    }
}

/// Dibuja una pieza con su esquina de arriba a la izquierda en (x, y). Lo
/// vacío deja ver lo de abajo.
fn dibujar_pieza(frame: &mut Frame<'_>, recorte: Rect, x: i64, y: i64, clave: &str) {
    let Some(filas) = dibujo(clave) else {
        return;
    };
    for (dy, fila) in filas.iter().enumerate() {
        for (dx, g) in fila.iter().enumerate() {
            let Some(g) = g else {
                continue;
            };
            let mut estilo = Style::default().fg(crate::encuentro::color_adorno(&g.color));
            if let Some(fondo) = &g.fondo {
                estilo = estilo.bg(crate::encuentro::color_adorno(fondo));
            }
            poner(
                frame,
                recorte,
                x + dx as i64,
                y + dy as i64,
                &g.caracter,
                estilo,
            );
        }
    }
}

/// La mesa, en el medio: un tablón con las piezas encima, una al lado de la
/// otra. Si no entran, se apilan en otra fila. `reserva` son las filas de
/// abajo que quedan libres para los subtítulos; si no entra con ellas, la
/// mesa no se dibuja.
pub(crate) fn dibujar_mesa(frame: &mut Frame<'_>, area: Rect, piezas: &[PiezaVista], reserva: u16) {
    if piezas.is_empty() || area.width < 12 || area.height < 6 {
        return;
    }
    let ancho_max = area.width.saturating_sub(4).min(60);
    // Las filas de piezas.
    let mut filas: Vec<Vec<&PiezaVista>> = vec![vec![]];
    let mut usado = 0u16;
    for p in piezas {
        let w = ancho_dibujo(&p.dibujo) + 1;
        if usado + w > ancho_max.saturating_sub(2) && !filas.last().unwrap().is_empty() {
            filas.push(vec![]);
            usado = 0;
        }
        filas.last_mut().unwrap().push(p);
        usado += w;
    }
    let alto_fila =
        |f: &Vec<&PiezaVista>| f.iter().map(|p| alto_dibujo(&p.dibujo)).max().unwrap_or(1);
    let alto_piezas: u16 = filas.iter().map(alto_fila).sum();
    let ancho_mesa = filas
        .iter()
        .map(|f| f.iter().map(|p| ancho_dibujo(&p.dibujo) + 1).sum::<u16>())
        .max()
        .unwrap_or(0)
        + 3;
    let x0 = i64::from(area.x + area.width.saturating_sub(ancho_mesa) / 2);
    // Arriba, dejando abajo lugar para los subtítulos (cuatro filas); si
    // sobra, centrada en lo que queda.
    let alto_mesa = i64::from(alto_piezas) + 3;
    if i64::from(area.height) < alto_mesa + 1 + i64::from(reserva) {
        return;
    }
    let libre = (i64::from(area.height) - i64::from(reserva) - 1 - alto_mesa).max(0);
    let y_tablon = i64::from(area.y) + 1 + i64::from(alto_piezas) + libre / 2;
    // Un fondo oscuro detrás, para que las piezas se lean sobre el mapa.
    let fondo = Style::default().bg(NEGRO);
    for y in (y_tablon - i64::from(alto_piezas) - 1)..=(y_tablon + 2) {
        for x in (x0 - 1)..=(x0 + i64::from(ancho_mesa)) {
            poner(frame, area, x, y, " ", fondo);
        }
    }
    // El tablón y las patas.
    let madera = Style::default().fg(MADERA).bg(MADERA_OSCURA);
    for dx in 0..i64::from(ancho_mesa) {
        poner(frame, area, x0 + dx, y_tablon, "▀", madera);
    }
    for pata in [x0 + 1, x0 + i64::from(ancho_mesa) - 2] {
        poner(
            frame,
            area,
            pata,
            y_tablon + 1,
            "█",
            Style::default().fg(MADERA_OSCURA),
        );
        poner(
            frame,
            area,
            pata,
            y_tablon + 2,
            "█",
            Style::default().fg(MADERA_OSCURA),
        );
    }
    // Las piezas, apoyadas sobre el tablón: la última fila abajo.
    let mut base = y_tablon;
    for fila in filas.iter().rev() {
        let mut x = x0 + 2;
        for p in fila {
            let alto = i64::from(alto_dibujo(&p.dibujo));
            dibujar_pieza(frame, area, x, base - alto, &p.dibujo);
            x += i64::from(ancho_dibujo(&p.dibujo)) + 1;
        }
        base -= i64::from(alto_fila(fila));
    }
}

/// El montaje: las piezas que ya dejaron la mesa, apiladas encima del
/// retrato de su dueño. `retratos` da, por actor, la columna del retrato,
/// su ancho y la fila de su borde de arriba.
pub(crate) fn dibujar_montaje(
    frame: &mut Frame<'_>,
    area: Rect,
    piezas: &[(IdActor, PiezaVista)],
    retratos: &[(IdActor, i64, i64, i64)],
) {
    for &(actor, x, ancho, arriba) in retratos {
        let mut y = arriba;
        let mut columna = 0;
        for (_, p) in piezas.iter().filter(|(a, _)| *a == actor) {
            let alto = i64::from(alto_dibujo(&p.dibujo));
            let w = i64::from(ancho_dibujo(&p.dibujo));
            if y - alto < i64::from(area.y) {
                // Sin lugar arriba: otra columna al lado.
                columna += w + 1;
                y = arriba;
            }
            let px = x + (ancho - w).max(0) / 2 + columna;
            dibujar_pieza(frame, area, px, y - alto, &p.dibujo);
            y -= alto;
        }
    }
}

/// Una línea de texto del globo: lo que dice, y si va en negrita.
pub(crate) struct LineaGlobo {
    pub texto: String,
    pub negrita: bool,
}

/// El globo de pensamiento sobre el retrato del jugador: un recuadro de
/// bordes redondeados y unas burbujas que bajan hasta la cabeza.
pub(crate) fn dibujar_globo(
    frame: &mut Frame<'_>,
    area: Rect,
    cabeza: (i64, i64),
    lineas: &[LineaGlobo],
) {
    if lineas.is_empty() || area.width < 10 || area.height < 5 {
        return;
    }
    let max_interior = (area.width.saturating_sub(4)).min(56) as usize;
    let ancho_interior = lineas
        .iter()
        .map(|l| UnicodeWidthStr::width(l.texto.as_str()))
        .max()
        .unwrap_or(0)
        .clamp(8, max_interior);
    let ancho = ancho_interior as i64 + 4;
    let alto = lineas.len() as i64 + 2;
    let (cx, cy) = cabeza;
    // El recuadro, arriba de la cabeza con lugar para dos burbujas.
    let y0 = (cy - 3 - alto).max(i64::from(area.y));
    let x0 = (cx - ancho / 3)
        .min(i64::from(area.right()) - ancho)
        .max(i64::from(area.x));
    let borde = Style::default().fg(GLOBO).bg(NEGRO);
    let interior = Style::default().fg(GLOBO).bg(NEGRO);
    for dy in 0..alto {
        for dx in 0..ancho {
            let s = match (dy, dx) {
                (0, 0) => "╭",
                (0, x) if x == ancho - 1 => "╮",
                (y, 0) if y == alto - 1 => "╰",
                (y, x) if y == alto - 1 && x == ancho - 1 => "╯",
                (0, _) => "─",
                (y, _) if y == alto - 1 => "─",
                (_, 0) => "│",
                (_, x) if x == ancho - 1 => "│",
                _ => " ",
            };
            poner(frame, area, x0 + dx, y0 + dy, s, borde);
        }
    }
    for (i, l) in lineas.iter().enumerate() {
        let estilo = if l.negrita {
            interior
                .add_modifier(Modifier::BOLD)
                .fg(Color::Rgb(255, 230, 120))
        } else {
            interior
        };
        let mut x = x0 + 2;
        for ch in l.texto.chars() {
            let w = unicode_width::UnicodeWidthChar::width(ch).unwrap_or(0) as i64;
            if x + w > x0 + ancho - 2 {
                break;
            }
            let mut b = [0; 4];
            poner(
                frame,
                area,
                x,
                y0 + 1 + i as i64,
                ch.encode_utf8(&mut b),
                estilo,
            );
            x += w.max(1);
        }
    }
    // Las burbujas: de la cabeza al recuadro.
    let fin = y0 + alto;
    poner(frame, area, cx, cy - 1, "∘", borde);
    if fin < cy - 1 {
        poner(frame, area, cx - 1, (fin + cy - 1) / 2, "○", borde);
    }
}

/// Un diálogo como subtítulo de película (contrato 21, §10.1): flotando
/// sobre la imagen, abajo y centrado, sin caja. Cada línea lleva un borde
/// oscuro de un espacio a cada lado para leerse sobre cualquier dibujo.
pub(crate) fn dibujar_subtitulo(
    frame: &mut Frame<'_>,
    area: Rect,
    nombre: Option<&str>,
    lineas: &[String],
    colores: Option<desert_tiger_app::ColoresActor>,
) {
    let todas: Vec<(String, bool)> = nombre
        .map(|n| (n.to_owned(), true))
        .into_iter()
        .chain(lineas.iter().map(|l| (l.clone(), false)))
        .collect();
    let alto = todas.len() as u16;
    let y0 = area.bottom().saturating_sub(alto);
    for (i, (texto, es_nombre)) in todas.iter().enumerate() {
        let w = UnicodeWidthStr::width(texto.as_str()) as u16 + 2;
        let x = area.x + area.width.saturating_sub(w) / 2;
        // Con colores propios (PLAN-2026-104): el texto en el principal y el
        // nombre en el secundario, aclarados para que se lean sobre negro.
        let (texto_color, nombre_color) = match colores {
            Some(c) if c != desert_tiger_app::ColoresActor::NEUTROS => {
                (color_legible(c.principal), color_legible(c.secundario))
            }
            _ => (Color::Rgb(245, 245, 235), Color::Cyan),
        };
        let estilo = if *es_nombre {
            Style::default()
                .fg(nombre_color)
                .bg(NEGRO)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(texto_color).bg(NEGRO)
        };
        let fila = Rect::new(x, y0 + i as u16, w.min(area.width), 1).intersection(area);
        frame.render_widget(
            ratatui::widgets::Paragraph::new(format!(" {texto} ")).style(estilo),
            fila,
        );
    }
}

/// Los colores oscuros pasan a su versión clara: sobre el fondo negro del
/// subtítulo no se leerían.
fn color_legible(color: desert_tiger_app::ColorRetrato) -> Color {
    use desert_tiger_app::ColorRetrato as C;
    crate::dibujo_caracteres::color_retrato(match color {
        C::Rojo => C::RojoClaro,
        C::Verde => C::VerdeClaro,
        C::Amarillo => C::AmarilloClaro,
        C::Azul => C::AzulClaro,
        C::Magenta => C::MagentaClaro,
        C::Cian => C::CianClaro,
        otro => otro,
    })
}
