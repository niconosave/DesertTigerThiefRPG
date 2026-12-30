use crossterm::event::{MouseButton, MouseEvent, MouseEventKind};
use ratatui::{
    Frame,
    layout::{Position, Rect},
    style::{Color, Style},
    widgets::{Block, Borders, Paragraph},
};

const RADIO_MAXIMO: u8 = 12;
const AZUL_FONDO: Color = Color::Rgb(27, 45, 66);
const AZUL_BARRA: Color = Color::Rgb(76, 124, 169);
const TEXTO: Color = Color::Rgb(221, 231, 240);
const AMBAR: Color = Color::Rgb(202, 153, 108);

#[derive(Clone, Copy)]
pub struct SelectorSombra {
    pub intensidad: u8,
    pub incremental: bool,
    circular: bool,
    radio: u8,
    fuerza_borde: u8,
}

impl Default for SelectorSombra {
    fn default() -> Self {
        Self {
            intensidad: 50,
            incremental: false,
            circular: false,
            radio: 1,
            fuerza_borde: 55,
        }
    }
}

impl SelectorSombra {
    fn radio_efectivo(self) -> i16 {
        if self.circular {
            i16::from(self.radio)
        } else {
            0
        }
    }

    fn intensidad_en(self, dx: i16, dy: i16, intensidad: u8) -> Option<u8> {
        let radio = self.radio_efectivo();
        let distancia2 = dx * dx + dy * dy;
        if distancia2 > radio * radio {
            return None;
        }
        if distancia2 == 0 {
            return Some(intensidad);
        }

        let distancia = f32::from(distancia2).sqrt() / f32::from(radio + 1);
        let exponente = 3.0 - 2.75 * f32::from(self.fuerza_borde) / 100.0;
        Some((f32::from(intensidad) * (1.0 - distancia).powf(exponente)).round() as u8)
    }

    pub fn huella(self, borrar: bool) -> Vec<(i16, i16, u8)> {
        let radio = self.radio_efectivo();
        let limpiar = !self.incremental && (borrar || self.intensidad == 0);
        let mut huella = Vec::new();
        for dy in -radio..=radio {
            for dx in -radio..=radio {
                if let Some(nivel) = self.intensidad_en(dx, dy, self.intensidad)
                    && (nivel > 0 || limpiar)
                {
                    huella.push((dx, dy, nivel));
                }
            }
        }
        huella
    }

    fn botones(area: Rect) -> (Rect, Rect) {
        let ancho = area.width.saturating_sub(2);
        let mitad = ancho / 2;
        let modo = Rect::new(area.x + 1, area.y + 1, mitad, 1);
        (modo, Rect::new(modo.right(), modo.y, ancho - mitad, 1))
    }

    fn barras(area: Rect) -> [Rect; 3] {
        [2, 3, 4].map(|fila| Rect::new(area.x + 1, area.y + fila, area.width.saturating_sub(2), 1))
    }

    fn pista(barra: Rect) -> Rect {
        let etiqueta = barra.width.min(16);
        Rect::new(
            barra.x + etiqueta,
            barra.y,
            barra.width - etiqueta,
            barra.height,
        )
    }

    pub fn mouse(&mut self, evento: MouseEvent, area: Rect) {
        let pos = Position::new(evento.column, evento.row);
        let (modo, forma) = Self::botones(area);
        if evento.kind == MouseEventKind::Down(MouseButton::Left) {
            if modo.contains(pos) {
                self.incremental = !self.incremental;
                return;
            }
            if forma.contains(pos) {
                self.circular = !self.circular;
                return;
            }
        }

        let [intensidad, radio, borde] = Self::barras(area);
        let (valor, barra, min, max) = if self.circular && radio.contains(pos) {
            (&mut self.radio, radio, 1, RADIO_MAXIMO)
        } else if self.circular && borde.contains(pos) {
            (&mut self.fuerza_borde, borde, 0, 100)
        } else {
            (&mut self.intensidad, intensidad, 0, 100)
        };

        let pista = Self::pista(barra);
        match evento.kind {
            MouseEventKind::ScrollUp => *valor = valor.saturating_add(1).min(max),
            MouseEventKind::ScrollDown => *valor = valor.saturating_sub(1).max(min),
            MouseEventKind::Down(MouseButton::Left) | MouseEventKind::Drag(MouseButton::Left)
                if pista.contains(pos) && pista.width > 1 =>
            {
                let pasos = pista.width - 1;
                *valor =
                    min + (((pos.x - pista.x) * u16::from(max - min) + pasos / 2) / pasos) as u8;
            }
            _ => {}
        }
    }

    pub fn dibujar(self, f: &mut Frame<'_>, area: Rect) {
        f.render_widget(
            Block::default()
                .borders(Borders::ALL)
                .title(" PincelSombra "),
            area,
        );
        let (modo, forma) = Self::botones(area);
        let estilo = Style::default().fg(TEXTO).bg(AZUL_FONDO);
        f.render_widget(
            Paragraph::new(if self.incremental {
                "Incremental"
            } else {
                "Fijo"
            })
            .centered()
            .style(estilo),
            Rect {
                width: modo.width.saturating_sub(1),
                ..modo
            },
        );
        f.render_widget(
            Paragraph::new(if self.circular { "Círculo" } else { "Punto" })
                .centered()
                .style(estilo),
            forma,
        );

        let barras = Self::barras(area);
        let indicadores = [
            (self.intensidad, format!("Intensidad {}%", self.intensidad)),
            (
                (u16::from(self.radio) * 100 / u16::from(RADIO_MAXIMO)) as u8,
                format!("Radio {}", self.radio),
            ),
            (self.fuerza_borde, format!("Borde {}%", self.fuerza_borde)),
        ];
        for ((nivel, texto), barra) in
            indicadores
                .into_iter()
                .zip(barras)
                .take(if self.circular { 3 } else { 1 })
        {
            let pista = Self::pista(barra);
            let ancho_etiqueta = pista.x - barra.x;
            f.render_widget(
                Paragraph::new(texto).style(Style::default().fg(TEXTO)),
                Rect {
                    width: ancho_etiqueta,
                    ..barra
                },
            );
            let ancho_barra = pista.width;
            let llenas = (ancho_barra * u16::from(nivel) + 50) / 100;
            for i in 0..ancho_barra {
                f.buffer_mut()[(pista.x + i, pista.y)]
                    .set_char(' ')
                    .set_bg(if i < llenas { AZUL_BARRA } else { AZUL_FONDO });
            }
        }
        let y = area.y + if self.circular { 5 } else { 3 };
        let alto = area.bottom().saturating_sub(y + 1);
        let radio = self.radio_efectivo();
        let visible = radio
            .min((alto.saturating_sub(1) / 2) as i16)
            .min((area.width.saturating_sub(4) / 4) as i16);
        let centro_x = area.x + area.width / 2;
        let centro_y = y + alto.saturating_sub(1) / 2;
        for dy in -visible..=visible {
            for dx in -visible..=visible {
                let escalar = |p| if visible == 0 { 0 } else { p * radio / visible };
                let densidad = self
                    .intensidad_en(escalar(dx), escalar(dy), self.intensidad)
                    .map(|nivel| u16::from(nivel) * 100 / u16::from(self.intensidad.max(1)));
                let glifo = match densidad {
                    None | Some(0) => ' ',
                    Some(1..=25) => '░',
                    Some(26..=50) => '▒',
                    Some(51..=75) => '▓',
                    Some(_) => '█',
                };
                let x = centro_x.saturating_add_signed(dx * 2);
                let y = centro_y.saturating_add_signed(dy);
                f.buffer_mut()[(x, y)].set_char(glifo).set_fg(AMBAR);
            }
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn arrastrar_a_los_extremos_de_la_pista_cubre_todo_el_rango() {
        let mut opciones = SelectorSombra {
            circular: true,
            ..SelectorSombra::default()
        };
        let area = Rect::new(40, 3, 24, 12);
        for (i, barra) in SelectorSombra::barras(area).into_iter().enumerate() {
            let pista = SelectorSombra::pista(barra);
            for (x, maximo) in [(pista.right() - 1, true), (pista.x, false)] {
                opciones.mouse(
                    MouseEvent {
                        kind: MouseEventKind::Drag(MouseButton::Left),
                        column: x,
                        row: pista.y,
                        modifiers: crossterm::event::KeyModifiers::NONE,
                    },
                    area,
                );
                let (valor, min, max) = match i {
                    0 => (opciones.intensidad, 0, 100),
                    1 => (opciones.radio, 1, RADIO_MAXIMO),
                    _ => (opciones.fuerza_borde, 0, 100),
                };
                assert_eq!(valor, if maximo { max } else { min });
            }
        }
    }

    #[test]
    fn el_radio_y_la_fuerza_definen_la_huella() {
        let mut opciones = SelectorSombra {
            intensidad: 80,
            ..SelectorSombra::default()
        };
        assert_eq!(opciones.huella(false), [(0, 0, 80)]);
        opciones.circular = true;
        assert_eq!(opciones.huella(false).len(), 5);
        assert!(opciones.intensidad_en(1, 1, 80).is_none());
        opciones.radio = 4;
        opciones.fuerza_borde = 0;
        let suave = opciones.intensidad_en(3, 0, 80).unwrap();
        opciones.fuerza_borde = 100;
        let firme = opciones.intensidad_en(3, 0, 80).unwrap();
        assert!(suave < firme && firme < 80);
        assert_eq!(opciones.intensidad_en(0, 0, 80), Some(80));
        assert!(opciones.intensidad_en(5, 0, 80).is_none());
    }
}
