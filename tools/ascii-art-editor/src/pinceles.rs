use crate::retrato::Pincel;
use crossterm::event::{MouseButton, MouseEvent, MouseEventKind};
use ratatui::{
    Frame,
    layout::{Position, Rect},
    style::{Color, Style},
    widgets::{Block, Borders, Clear, Paragraph},
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PincelEditor {
    Retrato(Pincel),
    Casa,
    PincelColor,
    PincelGlifo,
    Glifos,
    PincelArrastre,
    PincelSombra,
    Puntero,
}

use PincelEditor::{Casa, Retrato};
const CATALOGO: &[PincelEditor] = &[
    PincelEditor::Puntero,
    PincelEditor::PincelColor,
    PincelEditor::PincelGlifo,
    PincelEditor::PincelArrastre,
    PincelEditor::PincelSombra,
    Retrato(Pincel::Busto),
    Retrato(Pincel::Cabeza),
    Retrato(Pincel::Pelo),
    Retrato(Pincel::Sombrero),
    Casa,
    PincelEditor::Glifos,
];

impl PincelEditor {
    pub fn nombre(self) -> &'static str {
        match self {
            Retrato(p) => p.nombre(),
            Casa => "Casa",
            Self::PincelColor => "PincelColor",
            Self::PincelGlifo => "PincelGlifo",
            Self::Glifos => "Glifos",
            Self::PincelArrastre => "PincelArrastre",
            Self::PincelSombra => "PincelSombra",
            Self::Puntero => "Puntero",
        }
    }

    pub fn pinta_glifos(self) -> bool {
        matches!(self, Self::PincelGlifo | Self::Glifos)
    }

    fn color_de_tipo(self) -> Color {
        match self {
            Self::Puntero => Color::LightCyan,
            Self::PincelColor
            | Self::PincelGlifo
            | Self::Glifos
            | Self::PincelArrastre
            | Self::PincelSombra => Color::LightYellow,
            Retrato(_) | Casa => Color::LightGreen,
        }
    }
}

pub struct Pinceles {
    ranuras: [PincelEditor; 4],
    activa: usize,
    pub abierto: bool,
    inicio: usize,
    panel: Rect,
    arrastrando_barra: bool,
}

impl Default for Pinceles {
    fn default() -> Self {
        Self {
            ranuras: [
                PincelEditor::Puntero,
                PincelEditor::PincelColor,
                Retrato(Pincel::Busto),
                Retrato(Pincel::Cabeza),
            ],
            activa: 0,
            abierto: true,
            inicio: 0,
            panel: Rect::ZERO,
            arrastrando_barra: false,
        }
    }
}

impl Pinceles {
    pub fn elegir_ranura(&mut self, indice: usize) {
        self.activa = indice;
    }

    pub fn actual(&self) -> PincelEditor {
        self.ranuras[self.activa]
    }

    pub fn contiene(&self, pos: Position) -> bool {
        self.abierto && self.panel.contains(pos)
    }

    pub fn mouse(&mut self, evento: MouseEvent) -> bool {
        if !self.abierto {
            self.arrastrando_barra = false;
            return false;
        }
        let dentro = self
            .panel
            .contains(Position::new(evento.column, evento.row));
        let filas = usize::from(self.panel.height.saturating_sub(2));
        let maximo = CATALOGO.len().saturating_sub(filas);
        let fin_botones = self.panel.right().saturating_sub(1 + u16::from(maximo > 0));
        let fila = evento.row.saturating_sub(self.panel.y + 1) as usize;
        match evento.kind {
            MouseEventKind::ScrollUp if dentro => self.inicio = self.inicio.saturating_sub(1),
            MouseEventKind::ScrollDown if dentro => self.inicio = (self.inicio + 1).min(maximo),
            MouseEventKind::Down(MouseButton::Left)
                if dentro && evento.row > self.panel.y && fila < filas =>
            {
                if evento.column == fin_botones && maximo > 0 {
                    self.arrastrando_barra = true;
                    self.inicio = fila * maximo / filas.saturating_sub(1).max(1);
                } else if evento.column > self.panel.x
                    && evento.column < fin_botones
                    && let Some(&pincel) = CATALOGO.get(self.inicio + fila)
                {
                    self.ranuras[self.activa] = pincel;
                }
            }
            MouseEventKind::Drag(MouseButton::Left) if self.arrastrando_barra => {
                self.inicio =
                    fila.min(filas.saturating_sub(1)) * maximo / filas.saturating_sub(1).max(1);
                return true;
            }
            MouseEventKind::Up(MouseButton::Left) if self.arrastrando_barra => {
                self.arrastrando_barra = false;
                return true;
            }
            _ => {}
        }
        dentro
    }

    pub fn dibujar(&mut self, f: &mut Frame<'_>, espacio: Rect) {
        let ancho = espacio.width.min(22);
        if ancho < 4 || espacio.height < 3 {
            self.panel = Rect::ZERO;
            return;
        }
        let filas = usize::from(espacio.height - 2).min(CATALOGO.len()) as u16;
        self.panel = Rect::new(espacio.right() - ancho, espacio.y, ancho, filas + 2);
        f.render_widget(Clear, self.panel);
        f.render_widget(
            Block::default().borders(Borders::ALL).title(" Pinceles "),
            self.panel,
        );
        let maximo = CATALOGO.len().saturating_sub(usize::from(filas));
        self.inicio = self.inicio.min(maximo);
        for (i, pincel) in CATALOGO
            .iter()
            .skip(self.inicio)
            .take(usize::from(filas))
            .enumerate()
        {
            let fila = self.panel.y + 1 + i as u16;
            let color = pincel.color_de_tipo();
            let estilo = if *pincel == self.actual() {
                Style::default().fg(Color::Black).bg(color)
            } else {
                Style::default().fg(color)
            };
            let mut etiqueta = pincel.nombre().to_owned();
            for (indice, asignado) in self.ranuras.iter().enumerate() {
                if asignado == pincel {
                    etiqueta.push(' ');
                    etiqueta.push(char::from(b'1' + indice as u8));
                }
            }
            f.render_widget(
                Paragraph::new(etiqueta).style(estilo),
                Rect::new(self.panel.x + 1, fila, ancho - 2 - u16::from(maximo > 0), 1),
            );
        }
        if maximo > 0 {
            let posicion = self.inicio * usize::from(filas.saturating_sub(1)) / maximo;
            for fila in 0..filas {
                let glifo = if usize::from(fila) == posicion {
                    '█'
                } else {
                    '│'
                };
                f.buffer_mut()[(self.panel.right() - 2, self.panel.y + 1 + fila)].set_char(glifo);
            }
        }
    }
}
