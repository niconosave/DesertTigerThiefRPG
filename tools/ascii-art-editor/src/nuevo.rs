use crossterm::event::KeyCode;
use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
};
use std::path::{Path, PathBuf};

use crate::escena::{Destino, Escena};

pub struct NuevoLienzo {
    destino: Destino,
    campos: [String; 3],
    foco: usize,
    reemplazar_campo: bool,
    confirmar: bool,
}

impl NuevoLienzo {
    pub fn abrir(proyecto: &Path) -> Self {
        Self {
            destino: Destino::Retrato,
            campos: [
                "24".into(),
                "14".into(),
                proyecto
                    .with_file_name("retrato.ascii.ron")
                    .display()
                    .to_string(),
            ],
            foco: 0,
            reemplazar_campo: true,
            confirmar: false,
        }
    }

    pub fn editar(&mut self, tecla: KeyCode) {
        self.confirmar = false;
        let tecla = if self.foco == 3 {
            tecla
        } else {
            crate::tecla_direccion(tecla)
        };
        match tecla {
            KeyCode::Tab | KeyCode::Down => self.foco = (self.foco + 1) % 4,
            KeyCode::BackTab | KeyCode::Up => self.foco = (self.foco + 3) % 4,
            KeyCode::Left | KeyCode::Right | KeyCode::Char(' ') if self.foco == 0 => {
                self.destino = self.destino.alternar();
                let (ancho, alto) = match self.destino {
                    Destino::Lugar => ("72", "24"),
                    Destino::Retrato => ("24", "14"),
                };
                self.campos[0] = ancho.into();
                self.campos[1] = alto.into();
                return;
            }
            KeyCode::Char(c) if self.foco == 3 || self.foco > 0 && c.is_ascii_digit() => {
                let campo = &mut self.campos[self.foco - 1];
                if self.reemplazar_campo {
                    campo.clear();
                }
                campo.push(c);
                self.reemplazar_campo = false;
                return;
            }
            KeyCode::Backspace if self.foco > 0 => {
                self.campos[self.foco - 1].pop();
                self.reemplazar_campo = false;
                return;
            }
            _ => return,
        }
        self.reemplazar_campo = true;
    }

    pub fn crear(&mut self, modificado: bool) -> Result<Option<(Escena, PathBuf)>, String> {
        let [ancho, alto, ruta] = &self.campos;
        let medida = |s: &str| {
            s.parse::<u16>()
                .map_err(|_| "Ingresá un ancho y un alto entre 1 y 200.".to_owned())
        };
        let escena = Escena::nueva(medida(ancho)?, medida(alto)?, self.destino)
            .map_err(|_| "Ingresá un ancho y un alto entre 1 y 200.".to_owned())?;
        if ruta.trim().is_empty() {
            return Err("Ingresá una ruta para el proyecto nuevo.".into());
        }
        let ruta = PathBuf::from(ruta.trim());
        if ruta.try_exists().map_err(|e| e.to_string())? {
            return Err("Ya existe un archivo en esa ruta. Elegí otro nombre.".into());
        }
        if modificado && !self.confirmar {
            self.confirmar = true;
            return Ok(None);
        }
        Ok(Some((escena, ruta)))
    }

    pub fn dibujar(&self, f: &mut Frame<'_>, estado: &str) {
        let area = f.area();
        if area.height < 9 {
            f.render_widget(Clear, area);
            f.render_widget(
                Paragraph::new("Ampliá la terminal para crear el lienzo."),
                area,
            );
            return;
        }
        let ancho = area.width.min(66);
        let alto = area.height.min(11);
        let modal = Rect::new(
            (area.width - ancho) / 2,
            (area.height - alto) / 2,
            ancho,
            alto,
        );
        let campos = [
            self.destino.nombre(),
            &self.campos[0],
            &self.campos[1],
            &self.campos[2],
        ];
        let mut lineas: Vec<_> = ["Tipo  ", "Ancho ", "Alto  ", "Ruta  "]
            .into_iter()
            .zip(campos)
            .enumerate()
            .map(|(i, (nombre, valor))| {
                let estilo = if i == self.foco {
                    Style::default().fg(Color::Cyan)
                } else {
                    Style::default()
                };
                let visible: String = if i == 3 {
                    // Mantiene visible el final del nombre mientras se escribe.
                    let maximo = usize::from(ancho.saturating_sub(10));
                    valor
                        .chars()
                        .skip(valor.chars().count().saturating_sub(maximo))
                        .collect()
                } else {
                    valor.to_owned()
                };
                Line::from(vec![Span::raw(nombre), Span::styled(visible, estilo)])
            })
            .collect();
        lineas.push(Line::raw("Tab campo · ←/→ tipo · Enter crear · Esc volver"));
        if !estado.is_empty() {
            lineas.push(Line::styled(estado, Style::default().fg(Color::Yellow)));
        }
        f.render_widget(Clear, modal);
        f.render_widget(
            Paragraph::new(lineas).block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" Nuevo lienzo "),
            ),
            modal,
        );
    }
}
