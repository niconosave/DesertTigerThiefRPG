use crate::escena::caracter_editable;
use crossterm::event::{MouseButton, MouseEvent, MouseEventKind};
use ratatui::{
    Frame,
    layout::{Position, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::Paragraph,
};

const DINGBATS: std::ops::RangeInclusive<u32> = 0x2700..=0x27bf;

const PESTANAS: [(Pestana, &str); 3] = [
    (Pestana::Unicode, " Unicode "),
    (Pestana::Ascii, " ASCII "),
    (Pestana::Color, " Color "),
];

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Pestana {
    #[default]
    Unicode,
    Ascii,
    Color,
}

pub struct SelectorCaracter {
    pestana: Pestana,
    unicode: Vec<char>,
    ascii: Vec<char>,
    inicio: usize,
    elegido: Option<char>,
}

impl Default for SelectorCaracter {
    fn default() -> Self {
        let bloques = [
            0x2580..=0x259f,   // Bloques y tramas
            0x2500..=0x257f,   // Líneas y marcos
            0x1fb00..=0x1fb92, // Símbolos de terminales antiguos
            0x2190..=0x21ff,   // Flechas
            0x25a0..=0x25ff,   // Figuras geométricas
            0x2200..=0x22ff,   // Símbolos matemáticos
            0x2801..=0x28ff,   // Patrones braille
            0x00a1..=0x00ff,   // Latin-1
        ]
        .into_iter()
        .flatten()
        .filter_map(char::from_u32);
        let unicode = std::iter::once(' ')
            .chain(bloques)
            .chain(DINGBATS.filter_map(char::from_u32))
            .filter(|&c| caracter_editable(c))
            .collect();
        Self {
            pestana: Pestana::Unicode,
            unicode,
            ascii: (' '..='~').collect(),
            inicio: 0,
            elegido: None,
        }
    }
}

impl SelectorCaracter {
    pub fn usa_color(&self) -> bool {
        self.pestana == Pestana::Color
    }

    pub fn abrir_color(&mut self) {
        self.pestana = Pestana::Color;
    }

    pub fn mover_seleccion(&mut self, area: Rect, dx: i16, dy: i16) {
        let (columnas, filas) = Self::dimensiones(area);
        let caracteres = self.caracteres();
        if caracteres.is_empty() || filas == 0 {
            return;
        }
        let indice = self
            .elegido
            .and_then(|c| caracteres.iter().position(|&otro| otro == c));
        let fila = indice.map_or(self.inicio, |i| i / columnas);
        let columna = indice.map_or(0, |i| i % columnas);
        let ultima = (caracteres.len() - 1) / columnas;
        let fila = if indice.is_some() {
            fila.saturating_add_signed(dy as isize).min(ultima)
        } else {
            fila.min(ultima)
        };
        let columna = if indice.is_some() {
            columna.saturating_add_signed(dx as isize).min(columnas - 1)
        } else {
            columna
        };
        let nuevo = (fila * columnas + columna).min(caracteres.len() - 1);
        self.elegido = Some(caracteres[nuevo]);
        self.inicio = self.inicio.min(fila).max(fila.saturating_sub(filas - 1));
    }

    pub fn elegido(&self) -> Option<char> {
        self.elegido
    }

    pub fn cuerpo(area: Rect) -> Rect {
        Rect::new(
            area.x,
            area.y.saturating_add(1),
            area.width,
            area.height.saturating_sub(1),
        )
    }

    fn caracteres(&self) -> &[char] {
        match self.pestana {
            Pestana::Unicode => &self.unicode,
            Pestana::Ascii => &self.ascii,
            Pestana::Color => &[],
        }
    }

    fn dimensiones(area: Rect) -> (usize, usize) {
        (
            usize::from(area.width / 2).max(1),
            usize::from(area.height.saturating_sub(2)),
        )
    }

    fn ultima_fila(&self, columnas: usize, filas: usize) -> usize {
        self.caracteres()
            .len()
            .div_ceil(columnas)
            .saturating_sub(filas)
    }

    pub fn mouse(&mut self, evento: MouseEvent, area: Rect) -> bool {
        let pos = Position::new(evento.column, evento.row);
        if !area.contains(pos) {
            return false;
        }
        if pos.y == area.y {
            if evento.kind == MouseEventKind::Down(MouseButton::Left) {
                let mut x = usize::from(pos.x - area.x);
                for (pestana, titulo) in PESTANAS {
                    if x < titulo.len() {
                        self.pestana = pestana;
                        self.inicio = 0;
                        break;
                    }
                    x -= titulo.len();
                }
            }
            return true;
        }
        if self.usa_color() {
            return false;
        }

        let (columnas, filas) = Self::dimensiones(area);
        let maximo = self.ultima_fila(columnas, filas);
        match evento.kind {
            MouseEventKind::ScrollUp => self.inicio = self.inicio.saturating_sub(1),
            MouseEventKind::ScrollDown => self.inicio = (self.inicio + 1).min(maximo),
            MouseEventKind::Down(MouseButton::Left) => {
                if pos.y == area.bottom() - 1 {
                    if pos.x == area.right() - 3 {
                        self.inicio = self.inicio.saturating_sub(filas);
                    } else if pos.x == area.right() - 1 {
                        self.inicio = (self.inicio + filas).min(maximo);
                    }
                } else {
                    let fila = usize::from(pos.y - area.y - 1);
                    let columna = usize::from((pos.x - area.x) / 2);
                    if columna < columnas
                        && let Some(&c) = self
                            .caracteres()
                            .get((self.inicio + fila) * columnas + columna)
                    {
                        self.elegido = Some(c);
                    }
                }
            }
            _ => {}
        }
        true
    }

    pub fn dibujar(&mut self, f: &mut Frame<'_>, area: Rect) {
        let pestanas = PESTANAS.map(|(pestana, titulo)| {
            let estilo = if pestana == self.pestana {
                Style::default().fg(Color::Black).bg(Color::LightYellow)
            } else {
                Style::default().fg(Color::LightYellow)
            };
            Span::styled(titulo, estilo)
        });
        f.render_widget(
            Paragraph::new(Line::from(pestanas.to_vec())),
            Rect::new(area.x, area.y, area.width, 1),
        );
        if self.usa_color() {
            return;
        }

        let (columnas, filas) = Self::dimensiones(area);
        let maximo = self.ultima_fila(columnas, filas);
        self.inicio = self.inicio.min(maximo);
        for (i, &c) in self
            .caracteres()
            .iter()
            .skip(self.inicio * columnas)
            .take(filas * columnas)
            .enumerate()
        {
            let x = area.x + (i % columnas) as u16 * 2;
            let y = area.y + 1 + (i / columnas) as u16;
            let celda = &mut f.buffer_mut()[(x, y)];
            let es_dingbat = DINGBATS.contains(&u32::from(c));
            let color = if es_dingbat {
                Color::LightRed
            } else {
                Color::LightYellow
            };
            celda.set_char(if c == ' ' { '␠' } else { c });
            if self.elegido == Some(c) {
                celda.set_fg(Color::Black).set_bg(color);
            } else if es_dingbat {
                celda.set_fg(color);
            } else if c == ' ' {
                celda.set_fg(Color::DarkGray);
            }
        }
        let pie = area.bottom() - 1;
        let estado = self.elegido.map_or_else(
            || "Elegí un carácter".to_owned(),
            |c| match c {
                ' ' => "Espacio  U+0020".to_owned(),
                c if DINGBATS.contains(&u32::from(c)) => format!("{c}  Ver ancho y fuente"),
                c => format!("{c}  U+{:04X}", u32::from(c)),
            },
        );
        f.render_widget(
            Paragraph::new(estado).style(
                if self
                    .elegido
                    .is_some_and(|c| DINGBATS.contains(&u32::from(c)))
                {
                    Style::default().fg(Color::LightRed)
                } else {
                    Style::default()
                },
            ),
            Rect::new(area.x, pie, area.width.saturating_sub(4), 1),
        );
        if maximo > 0 {
            let arriba = &mut f.buffer_mut()[(area.right() - 3, pie)];
            arriba.set_char('↑').set_fg(if self.inicio > 0 {
                Color::LightYellow
            } else {
                Color::DarkGray
            });
            let abajo = &mut f.buffer_mut()[(area.right() - 1, pie)];
            abajo.set_char('↓').set_fg(if self.inicio < maximo {
                Color::LightYellow
            } else {
                Color::DarkGray
            });
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_espacio_va_primero_y_los_dingbats_al_final() {
        let selector = SelectorCaracter::default();
        assert_eq!(selector.unicode.first(), Some(&' '));
        assert_eq!(selector.ascii.first(), Some(&' '));
        let comienzo = selector
            .unicode
            .iter()
            .position(|&c| DINGBATS.contains(&u32::from(c)))
            .unwrap();
        let dingbats = &selector.unicode[comienzo..];
        assert!(dingbats.iter().all(|&c| DINGBATS.contains(&u32::from(c))));
        for simbolo in ['✪', '✧', '✦'] {
            assert!(dingbats.contains(&simbolo));
        }
    }
}
