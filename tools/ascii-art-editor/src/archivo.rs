use std::{
    fs, io,
    path::{Path, PathBuf},
};

use crossterm::event::{KeyCode, MouseButton, MouseEvent, MouseEventKind};
use ratatui::{
    Frame,
    layout::{Position, Rect},
    style::{Color, Style},
    widgets::{Block, Borders, Clear, Paragraph},
};

use unicode_width::UnicodeWidthChar;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Operacion {
    Abrir,
    Guardar,
    Exportar,
    ExportarActor,
}

impl Operacion {
    fn titulo(&self) -> &'static str {
        match self {
            Self::Abrir => "Abrir archivo",
            Self::Guardar => "Guardar archivo",
            Self::Exportar => "Exportar dibujo",
            Self::ExportarActor => "Exportar retrato a actor RON",
        }
    }
}

pub struct DialogoArchivo {
    pub operacion: Operacion,
    carpeta: PathBuf,
    nombre: Vec<char>,
    cursor: usize,
    extension: &'static str,
    entradas: Vec<PathBuf>,
    seleccion: usize,
    editando: bool,
    reemplazar: bool,
    confirmar: Option<PathBuf>,
    vista_previa: Option<(PathBuf, Option<crate::escena::Lienzo>)>,
}

impl DialogoArchivo {
    pub fn abrir(
        operacion: Operacion,
        sugerida: &Path,
        ultima: Option<&Path>,
        extension: &'static str,
    ) -> io::Result<Self> {
        let carpeta = ultima
            .filter(|p| p.is_dir())
            .or_else(|| sugerida.parent().filter(|p| p.is_dir()))
            .unwrap_or(Path::new("."))
            .canonicalize()?;
        let nombre: Vec<_> = if operacion == Operacion::Abrir {
            Vec::new()
        } else {
            sugerida
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .chars()
                .collect()
        };
        let mut dialogo = Self {
            operacion,
            carpeta: PathBuf::new(),
            cursor: nombre.len(),
            nombre,
            extension,
            entradas: Vec::new(),
            seleccion: 0,
            editando: operacion != Operacion::Abrir,
            reemplazar: true,
            confirmar: None,
            vista_previa: None,
        };
        dialogo.entrar(carpeta)?;
        Ok(dialogo)
    }

    #[cfg(test)]
    pub(crate) fn carpeta_actual(&self) -> &Path {
        &self.carpeta
    }

    fn entrar(&mut self, carpeta: PathBuf) -> io::Result<()> {
        let mut carpetas: Vec<_> = fs::read_dir(&carpeta)?
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect();
        carpetas.sort();
        if let Some(padre) = carpeta.parent() {
            carpetas.insert(0, padre.to_path_buf());
        }
        {
            let mut archivos: Vec<_> = fs::read_dir(&carpeta)?
                .filter_map(Result::ok)
                .map(|e| e.path())
                .filter(|p| {
                    p.is_file()
                        && (crate::actor_ron::es_ron(p)
                            || self.operacion != Operacion::ExportarActor
                                && crate::ansi::es_ansi(p))
                })
                .collect();
            archivos.sort();
            carpetas.extend(archivos);
        }
        self.carpeta = carpeta;
        self.entradas = carpetas;
        self.seleccion = 0;
        self.confirmar = None;
        Ok(())
    }

    pub fn tecla(&mut self, tecla: KeyCode) -> Result<Option<PathBuf>, String> {
        if tecla != KeyCode::Enter {
            self.confirmar = None;
        }
        match tecla {
            KeyCode::Tab | KeyCode::BackTab => self.editando = !self.editando,
            KeyCode::Up | KeyCode::Down => {
                self.editando = false;
                self.seleccion = if tecla == KeyCode::Up {
                    self.seleccion.saturating_sub(1)
                } else {
                    (self.seleccion + 1).min(self.entradas.len().saturating_sub(1))
                };
            }
            KeyCode::Left if !self.editando => {
                if let Some(padre) = self.carpeta.parent() {
                    self.entrar(padre.to_path_buf())
                        .map_err(|e| e.to_string())?;
                }
            }
            KeyCode::Enter | KeyCode::Right if !self.editando => {
                return self.elegir_entrada(self.seleccion);
            }
            KeyCode::Enter => {
                let texto: String = self.nombre.iter().collect();
                let nombre = texto.trim().trim_end_matches('.');
                if nombre.is_empty() || nombre == "." || nombre == ".." || nombre.contains('/') {
                    return Err("Ingresá un nombre de archivo.".into());
                }
                let mut ruta = self.carpeta.join(nombre);
                if Path::new(nombre).extension().is_none() {
                    ruta.set_extension(self.extension);
                }
                if self.operacion == Operacion::Abrir {
                    if ruta.is_dir() {
                        self.entrar(ruta).map_err(|e| e.to_string())?;
                        self.editando = false;
                        return Ok(None);
                    }
                    return Ok(Some(ruta));
                }
                match fs::symlink_metadata(&ruta) {
                    Ok(meta) if meta.is_dir() => {
                        return Err("Ese nombre ya corresponde a una carpeta.".into());
                    }
                    Ok(_) if self.confirmar.as_ref() != Some(&ruta) => {
                        self.confirmar = Some(ruta);
                        return Err("Ya existe. Enter confirma que querés reemplazarlo.".into());
                    }
                    Ok(_) => {}
                    Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                    Err(e) => return Err(e.to_string()),
                }
                return Ok(Some(ruta));
            }
            KeyCode::Left | KeyCode::Right | KeyCode::Home | KeyCode::End if self.editando => {
                self.reemplazar = false;
                self.cursor = match tecla {
                    KeyCode::Left => self.cursor.saturating_sub(1),
                    KeyCode::Right => (self.cursor + 1).min(self.nombre.len()),
                    KeyCode::Home => 0,
                    _ => self.nombre.len(),
                };
            }
            KeyCode::Backspace if self.editando => {
                self.reemplazar = false;
                if self.cursor > 0 {
                    self.cursor -= 1;
                    self.nombre.remove(self.cursor);
                }
            }
            KeyCode::Delete if self.editando => {
                self.reemplazar = false;
                if self.cursor < self.nombre.len() {
                    self.nombre.remove(self.cursor);
                }
            }
            KeyCode::Char(c) if self.editando => {
                if std::mem::take(&mut self.reemplazar) {
                    self.nombre.clear();
                    self.cursor = 0;
                }
                self.nombre.insert(self.cursor, c);
                self.cursor += 1;
            }
            _ => {}
        }
        Ok(None)
    }

    fn elegir_entrada(&mut self, indice: usize) -> Result<Option<PathBuf>, String> {
        let Some(ruta) = self.entradas.get(indice).cloned() else {
            return Ok(None);
        };
        if ruta.is_dir() {
            self.entrar(ruta).map_err(|e| e.to_string())?;
            self.editando = false;
            Ok(None)
        } else {
            self.nombre = ruta
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .chars()
                .collect();
            self.cursor = self.nombre.len();
            self.editando = true;
            self.reemplazar = false;
            Ok((self.operacion == Operacion::Abrir).then_some(ruta))
        }
    }

    pub fn confirmar_descartar(&mut self, ruta: &Path) -> bool {
        if self.confirmar.as_deref() == Some(ruta) {
            true
        } else {
            self.confirmar = Some(ruta.to_path_buf());
            false
        }
    }

    fn area(pantalla: Rect) -> Rect {
        let ancho = pantalla.width.min(76);
        let alto = pantalla.height.min(26);
        Rect::new(
            pantalla.x + (pantalla.width - ancho) / 2,
            pantalla.y + (pantalla.height - alto) / 2,
            ancho,
            alto,
        )
    }

    fn inicio(&self, visibles: usize) -> usize {
        (self.seleccion + 1).saturating_sub(visibles)
    }

    fn campo_nombre(area: Rect) -> Rect {
        Rect::new(
            area.x + 9,
            area.bottom() - 4,
            area.width.saturating_sub(10),
            1,
        )
    }

    fn vista_nombre(&self, campo: Rect) -> (usize, usize) {
        let ancho = usize::from(campo.width.saturating_sub(1));
        let mut inicio = self.cursor;
        let mut columnas = 0;
        while inicio > 0 {
            let siguiente = self.nombre[inicio - 1].width().unwrap_or(0);
            if columnas + siguiente > ancho {
                break;
            }
            inicio -= 1;
            columnas += siguiente;
        }
        (inicio, columnas)
    }

    pub fn mouse(&mut self, evento: MouseEvent, pantalla: Rect) -> Result<Option<PathBuf>, String> {
        let area = Self::area(pantalla);
        if area.height < 8 || !area.contains(Position::new(evento.column, evento.row)) {
            return Ok(None);
        }
        let fila = evento.row - area.y;
        match evento.kind {
            MouseEventKind::ScrollUp => self.tecla(KeyCode::Up),
            MouseEventKind::ScrollDown => self.tecla(KeyCode::Down),
            MouseEventKind::Down(MouseButton::Left) if fila == area.height - 4 => {
                let campo = Self::campo_nombre(area);
                let (inicio, _) = self.vista_nombre(campo);
                let mut columnas = usize::from(evento.column.saturating_sub(campo.x));
                self.cursor = inicio;
                for &c in &self.nombre[inicio..] {
                    let ancho = c.width().unwrap_or(0);
                    if columnas < ancho {
                        break;
                    }
                    columnas -= ancho;
                    self.cursor += 1;
                }
                self.editando = true;
                self.reemplazar = false;
                self.confirmar = None;
                Ok(None)
            }
            MouseEventKind::Down(MouseButton::Left) if fila == area.height - 3 => {
                self.editando = true;
                self.tecla(KeyCode::Enter)
            }
            MouseEventKind::Down(MouseButton::Left) if (2..area.height - 4).contains(&fila) => {
                let i = self.inicio(usize::from(area.height - 6)) + usize::from(fila - 2);
                if Self::panel_previo(area).contains(Position::new(evento.column, evento.row)) {
                    return Ok(None);
                }
                if let Some(ruta) = self.entradas.get(i)
                    && ruta.is_file()
                {
                    self.seleccion = i;
                    self.editando = false;
                    self.confirmar = None;
                    Ok(None)
                } else {
                    self.elegir_entrada(i)
                }
            }
            _ => Ok(None),
        }
    }

    fn panel_previo(area: Rect) -> Rect {
        if area.width < 52 || area.height < 10 {
            return Rect::ZERO;
        }
        let ancho = area.width / 2;
        Rect::new(area.right() - ancho - 1, area.y + 2, ancho, area.height - 6)
    }

    fn dibujar_previo(&mut self, f: &mut Frame<'_>, panel: Rect) {
        if panel.is_empty() {
            return;
        }
        let ruta = if self.editando {
            let nombre: String = self.nombre.iter().collect();
            let mut ruta = self.carpeta.join(nombre.trim());
            if ruta.extension().is_none() {
                ruta.set_extension(self.extension);
            }
            Some(ruta)
        } else {
            self.entradas.get(self.seleccion).cloned()
        };
        let ruta = ruta
            .filter(|p| (crate::ansi::es_ansi(p) || crate::actor_ron::es_ron(p)) && p.is_file());
        if self.vista_previa.as_ref().map(|(p, _)| p) != ruta.as_ref() {
            self.vista_previa = ruta.map(|p| {
                let lienzo = crate::Editor::leer_escena(&p).ok().map(|e| e.rasterizar());
                (p, lienzo)
            });
        }
        let marco = Block::default()
            .borders(Borders::ALL)
            .title(" Vista previa ");
        let interior = marco.inner(panel);
        f.render_widget(marco, panel);
        if let Some((_, Some(lienzo))) = &self.vista_previa {
            let ancho = lienzo.ancho().min(interior.width);
            let alto = lienzo.alto().min(interior.height);
            let x0 = interior.x + (interior.width - ancho) / 2;
            let y0 = interior.y + (interior.height - alto) / 2;
            for y in 0..alto {
                for x in 0..ancho {
                    let celda = lienzo.celda(x, y);
                    f.buffer_mut()[(x0 + x, y0 + y)]
                        .set_char(celda.glifo)
                        .set_fg(celda.estilo.frente_terminal())
                        .set_bg(celda.estilo.fondo_terminal());
                }
            }
        } else {
            f.render_widget(Paragraph::new("Sin vista previa"), interior);
        }
    }

    pub fn dibujar(&mut self, f: &mut Frame<'_>, estado: &str) {
        let area = Self::area(f.area());
        f.render_widget(Clear, area);
        f.render_widget(
            Block::default()
                .borders(Borders::ALL)
                .title(self.operacion.titulo()),
            area,
        );
        if area.height < 8 || area.width < 4 {
            return;
        }
        let fila = |y| Rect::new(area.x + 1, area.y + y, area.width - 2, 1);
        let activo = Style::default().fg(Color::Black).bg(Color::LightBlue);
        f.render_widget(Paragraph::new(self.carpeta.display().to_string()), fila(1));
        let panel = Self::panel_previo(area);
        let visibles = usize::from(area.height - 6);
        for (i, p) in self
            .entradas
            .iter()
            .enumerate()
            .skip(self.inicio(visibles))
            .take(visibles)
        {
            let nombre = if self.carpeta.parent() == Some(p.as_path()) {
                "..".into()
            } else {
                p.file_name().unwrap_or_default().to_string_lossy()
            };
            let estilo = if !self.editando && i == self.seleccion {
                activo
            } else {
                Style::default()
            };
            f.render_widget(
                Paragraph::new(format!("{nombre}{}", if p.is_dir() { "/" } else { "" }))
                    .style(estilo),
                {
                    let mut linea = fila(2 + (i - self.inicio(visibles)) as u16);
                    if !panel.is_empty() {
                        linea.width = panel.x - linea.x;
                    }
                    linea
                },
            );
        }
        self.dibujar_previo(f, panel);
        let campo = Self::campo_nombre(area);
        let (inicio, columnas) = self.vista_nombre(campo);
        let nombre: String = self.nombre[inicio..].iter().collect();
        f.render_widget(Paragraph::new("Nombre"), fila(area.height - 4));
        f.render_widget(
            Paragraph::new(nombre).style(if self.editando {
                activo
            } else {
                Style::default()
            }),
            campo,
        );
        if self.editando && campo.width > 0 {
            f.set_cursor_position((campo.x + columnas as u16, campo.y));
        }
        f.render_widget(
            Paragraph::new(format!(
                "[{}] · Tab cambia el foco · Esc cancela",
                self.operacion.titulo()
            ))
            .style(Style::default().fg(Color::LightBlue)),
            fila(area.height - 3),
        );
        f.render_widget(
            Paragraph::new(estado).style(Style::default().fg(Color::LightYellow)),
            fila(area.height - 2),
        );
    }
}

fn ruta_preferencias() -> Option<PathBuf> {
    std::env::var_os("XDG_STATE_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|v| PathBuf::from(v).join(".local/state")))
        .map(|v| v.join("ascii-art-editor/ultima-carpeta"))
}

pub fn ultima_carpeta() -> Option<PathBuf> {
    let carpeta = PathBuf::from(fs::read_to_string(ruta_preferencias()?).ok()?);
    carpeta.is_dir().then_some(carpeta)
}

pub fn recordar_carpeta(carpeta: &Path) -> io::Result<()> {
    let Some(ruta) = ruta_preferencias() else {
        return Ok(());
    };
    fs::create_dir_all(ruta.parent().expect("el archivo tiene carpeta"))?;
    fs::write(ruta, carpeta.as_os_str().as_encoded_bytes())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn muestra_colores_del_archivo_al_abrir_y_guardar() {
        let carpeta = std::env::temp_dir().join(format!("editor-previo-{}", std::process::id()));
        fs::create_dir_all(&carpeta).unwrap();
        let archivo = carpeta.join("muestra.ansi");
        fs::write(&archivo, "\x1b[38;2;10;20;30;48;2;40;50;60m█\n").unwrap();
        for operacion in [Operacion::Abrir, Operacion::Guardar] {
            let mut dialogo = DialogoArchivo::abrir(operacion, &archivo, None, "ansi").unwrap();
            if operacion == Operacion::Abrir {
                dialogo.tecla(KeyCode::Down).unwrap();
            }
            let mut terminal =
                ratatui::Terminal::new(ratatui::backend::TestBackend::new(90, 28)).unwrap();
            terminal.draw(|f| dialogo.dibujar(f, "")).unwrap();
            assert!(terminal.backend().buffer().content.iter().any(|celda| {
                celda.symbol() == "█"
                    && celda.fg == Color::Rgb(10, 20, 30)
                    && celda.bg == Color::Rgb(40, 50, 60)
            }));
        }
        fs::remove_dir_all(carpeta).unwrap();
    }

    #[test]
    fn edita_con_cursor_y_completa_la_extension() {
        let raiz = Path::new(env!("CARGO_MANIFEST_DIR"));
        for (operacion, extension) in [
            (Operacion::Guardar, "ascii.ron"),
            (Operacion::Exportar, "retrato.ron"),
        ] {
            let mut dialogo = DialogoArchivo::abrir(
                operacion,
                &raiz.join("tentativo.ron"),
                Some(raiz),
                extension,
            )
            .unwrap();
            for c in "añXo".chars() {
                dialogo.tecla(KeyCode::Char(c)).unwrap();
            }
            let pantalla = Rect::new(0, 0, 80, 24);
            let campo = DialogoArchivo::campo_nombre(DialogoArchivo::area(pantalla));
            dialogo.tecla(KeyCode::Tab).unwrap();
            dialogo
                .mouse(
                    MouseEvent {
                        kind: MouseEventKind::Down(MouseButton::Left),
                        column: campo.x + 2,
                        row: campo.y,
                        modifiers: crossterm::event::KeyModifiers::NONE,
                    },
                    pantalla,
                )
                .unwrap();
            assert!(dialogo.editando);
            assert_eq!(dialogo.cursor, 2);
            dialogo.tecla(KeyCode::Delete).unwrap();
            dialogo.tecla(KeyCode::Right).unwrap();
            dialogo.tecla(KeyCode::Backspace).unwrap();
            dialogo.tecla(KeyCode::Char('a')).unwrap();
            assert_eq!(
                dialogo.tecla(KeyCode::Enter).unwrap(),
                Some(raiz.join(format!("aña.{extension}"))),
            );
        }
    }

    #[test]
    fn navega_carpetas_y_pide_confirmacion_antes_de_reemplazar() {
        let raiz = Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut dialogo = DialogoArchivo::abrir(
            Operacion::Exportar,
            &raiz.join("main.rs"),
            Some(raiz),
            "retrato.ron",
        )
        .unwrap();
        dialogo.tecla(KeyCode::Tab).unwrap();
        let src = dialogo
            .entradas
            .iter()
            .position(|p| p == &raiz.join("src"))
            .unwrap();
        for _ in 0..src {
            dialogo.tecla(KeyCode::Down).unwrap();
        }
        assert_eq!(dialogo.tecla(KeyCode::Enter).unwrap(), None);
        assert_eq!(dialogo.carpeta, raiz.join("src"));
        dialogo.tecla(KeyCode::Tab).unwrap();
        assert!(dialogo.tecla(KeyCode::Enter).is_err());
        assert_eq!(
            dialogo.tecla(KeyCode::Enter).unwrap(),
            Some(raiz.join("src/main.rs"))
        );
        for c in "otro.retrato.ron".chars() {
            dialogo.tecla(KeyCode::Char(c)).unwrap();
        }
        assert_eq!(
            dialogo.tecla(KeyCode::Enter).unwrap(),
            Some(raiz.join("src/otro.retrato.ron"))
        );
    }
}
