use crate::{color::Rgb, escena::Tinta};
use crossterm::event::{KeyCode, MouseButton, MouseEvent, MouseEventKind};
use ratatui::{
    Frame,
    layout::{Position, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
};

use crate::color::ColorTerminal;

const COLUMNAS: u16 = 16;
const FILAS: u16 = 8;

const TONOS: [Rgb; 16] = [
    Rgb(255, 51, 51),
    Rgb(255, 119, 51),
    Rgb(255, 187, 51),
    Rgb(255, 255, 51),
    Rgb(153, 221, 51),
    Rgb(51, 204, 77),
    Rgb(34, 204, 153),
    Rgb(51, 195, 255),
    Rgb(51, 119, 255),
    Rgb(119, 68, 238),
    Rgb(204, 68, 238),
    Rgb(238, 68, 136),
    Rgb(172, 119, 78),
    Rgb(158, 143, 112),
    Rgb(118, 139, 154),
    Rgb(153, 153, 153),
];

fn muestra(x: u16, y: u16) -> Rgb {
    let base = TONOS[usize::from(x)];
    if x == COLUMNAS - 1 {
        let gris = (y * 255 / (FILAS - 1)) as u8;
        Rgb(gris, gris, gris)
    } else if y < 4 {
        base.sombra((4 - y) * 19)
    } else {
        base.luz((y - 4) * 22)
    }
}

fn muestra_cercana(Rgb(r, g, b): Rgb) -> (u16, u16) {
    let distancia = |a, b| (i32::from(a) - i32::from(b)).pow(2);
    (0..FILAS)
        .flat_map(|y| (0..COLUMNAS).map(move |x| (x, y)))
        .min_by_key(|&(x, y)| {
            let Rgb(rojo, verde, azul) = muestra(x, y);
            distancia(r, rojo) + distancia(g, verde) + distancia(b, azul)
        })
        .unwrap_or((0, 0))
}

struct CampoColor {
    original: Rgb,
    terminal_original: Option<ColorTerminal>,
    color: Rgb,
    hex: String,
    elegido: bool,
    transparente: bool,
    terminal: Option<ColorTerminal>,
}

impl CampoColor {
    fn nuevo(color: Rgb) -> Self {
        Self {
            original: color,
            terminal_original: None,
            color,
            hex: color.hex(),
            elegido: false,
            transparente: false,
            terminal: None,
        }
    }

    fn elegir(&mut self, color: Rgb) {
        self.color = color;
        self.terminal = None;
        self.elegido = true;
        self.transparente = false;
        self.hex = color.hex();
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Control {
    Paleta,
    Canal(usize),
    Hex,
}

impl Control {
    const ORDEN: [Self; 5] = [
        Self::Paleta,
        Self::Canal(0),
        Self::Canal(1),
        Self::Canal(2),
        Self::Hex,
    ];
}

struct Distribucion {
    area: Rect,
    objetivo: Rect,
    paleta: Rect,
    ancho_muestra: u16,
    sliders: Rect,
    hex: Rect,
    pie: Rect,
}

impl Distribucion {
    fn nueva(pantalla: Rect) -> Self {
        let ancho = pantalla.width.min(58);
        let alto = pantalla.height.min(FILAS + 9);
        let area = Rect::new(
            pantalla.x + (pantalla.width - ancho) / 2,
            pantalla.y + (pantalla.height - alto) / 2,
            ancho,
            alto,
        );
        let interior = Rect::new(
            area.x + 1,
            area.y + 1,
            ancho.saturating_sub(2),
            alto.saturating_sub(2),
        );
        let filas = alto.saturating_sub(8).max(1);
        let ancho_muestra = (interior.width / COLUMNAS).max(1);
        let objetivo = Rect::new(interior.x, interior.y, interior.width, 1);
        let paleta = Rect::new(
            interior.x,
            objetivo.bottom(),
            ancho_muestra * COLUMNAS,
            filas,
        );
        let sliders = Rect::new(interior.x + 7, paleta.bottom(), interior.width - 7, 3);
        let hex = Rect::new(interior.x, sliders.bottom(), interior.width, 1);
        let pie = Rect::new(
            interior.x,
            hex.bottom(),
            interior.width,
            u16::from(alto >= 9),
        );
        Self {
            area,
            objetivo,
            paleta,
            ancho_muestra,
            sliders,
            hex,
            pie,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Cuentagotas {
    Glifo,
    Fondo,
    Ambos,
}

const CUENTAGOTAS: [(Cuentagotas, &str); 3] = [
    (Cuentagotas::Glifo, "[A]"),
    (Cuentagotas::Fondo, "[■]"),
    (Cuentagotas::Ambos, "[▣]"),
];

const ROTULO_GOTERO: &str = "Gotero ";

fn cuentagotas_en(area: Rect, pos: Position) -> Option<Cuentagotas> {
    let inicio = area.x + 1 + ROTULO_GOTERO.len() as u16;
    if pos.y != area.bottom().saturating_sub(1) || pos.x < inicio || pos.x >= area.right() - 1 {
        return None;
    }
    CUENTAGOTAS
        .get(usize::from((pos.x - inicio) / 3))
        .map(|&(modo, _)| modo)
}

pub struct DialogoColor {
    campos: Vec<CampoColor>,
    nombres: Vec<&'static str>,
    objetivo: usize,
    foco: Control,
    muestra: (u16, u16),
    reemplazar_hex: bool,
    retoque: bool,
    cuentagotas: Option<Cuentagotas>,
    ultimo_cuentagotas: Cuentagotas,
    arrastre: Option<usize>,
}

impl DialogoColor {
    pub fn nuevo(
        principal: &'static str,
        base: Rgb,
        secundario: Option<(&'static str, Rgb)>,
    ) -> Self {
        Self::con_canales(std::iter::once((principal, base)).chain(secundario))
    }

    pub fn con_canales(canales: impl IntoIterator<Item = (&'static str, Rgb)>) -> Self {
        let (nombres, campos): (Vec<_>, Vec<_>) = canales
            .into_iter()
            .map(|(nombre, color)| (nombre, CampoColor::nuevo(color)))
            .unzip();
        let base = campos[0].color;
        Self {
            campos,
            nombres,
            objetivo: 0,
            foco: Control::Paleta,
            muestra: muestra_cercana(base),
            reemplazar_hex: true,
            retoque: false,
            cuentagotas: None,
            ultimo_cuentagotas: Cuentagotas::Glifo,
            arrastre: None,
        }
    }

    pub fn para_retoques() -> Self {
        let mut panel = Self::nuevo("Glifo", Rgb(255, 255, 255), Some(("Fondo", Rgb::NEGRO)));
        panel.retoque = true;
        panel
    }

    pub fn tinta(&self) -> Tinta {
        Tinta {
            frente: self.campos[0].elegido.then_some(self.campos[0].color),
            fondo: (self.campos[1].elegido && !self.campos[1].transparente)
                .then_some(self.campos[1].color),
            sin_fondo: self.campos[1].elegido && self.campos[1].transparente,
            terminal_frente: self.campos[0].terminal.filter(|_| self.campos[0].elegido),
            terminal_fondo: self.campos[1]
                .terminal
                .filter(|_| self.campos[1].elegido && !self.campos[1].transparente),
        }
    }

    pub fn esperando_muestra(&self) -> bool {
        self.cuentagotas.is_some()
    }

    pub fn cancelar_muestra(&mut self) -> bool {
        self.cuentagotas.take().is_some()
    }

    fn alternar_cuentagotas(&mut self, modo: Cuentagotas) {
        self.ultimo_cuentagotas = modo;
        self.cuentagotas = (self.cuentagotas != Some(modo)).then_some(modo);
    }

    pub fn alternar_gotero(&mut self) -> bool {
        self.alternar_cuentagotas(self.ultimo_cuentagotas);
        self.esperando_muestra()
    }

    pub fn alternar_gotero_glifo(&mut self) -> bool {
        self.alternar_cuentagotas(Cuentagotas::Glifo);
        self.esperando_muestra()
    }

    pub fn elegir_sin_fondo(&mut self) {
        self.cancelar_muestra();
        self.elegir_objetivo(1);
        self.campos[1].elegido = true;
        self.campos[1].transparente = true;
    }

    pub fn tomar_muestra(&mut self, estilo: crate::color::Estilo) -> bool {
        let Some(modo) = self.cuentagotas.take() else {
            return false;
        };
        let aplicar = |panel: &mut Self, canal: usize, color: Option<Rgb>, referencia| {
            let campo = &mut panel.campos[canal];
            if let Some(color) = color {
                campo.elegir(color);
                campo.terminal = referencia;
                true
            } else if panel.retoque && canal == 1 {
                campo.elegido = true;
                campo.transparente = true;
                true
            } else {
                false
            }
        };
        let aplicado = match modo {
            Cuentagotas::Glifo => aplicar(
                self,
                self.objetivo,
                Some(estilo.frente),
                estilo.terminal_frente,
            ),
            Cuentagotas::Fondo => aplicar(self, self.objetivo, estilo.fondo, estilo.terminal_fondo),
            Cuentagotas::Ambos => {
                aplicar(self, 0, Some(estilo.frente), estilo.terminal_frente);
                if self.campos.len() > 1 {
                    aplicar(self, 1, estilo.fondo, estilo.terminal_fondo);
                }
                true
            }
        };
        self.enfocar(Control::Paleta);
        aplicado
    }

    fn campo(&mut self) -> &mut CampoColor {
        &mut self.campos[self.objetivo]
    }

    fn elegir_objetivo(&mut self, objetivo: usize) {
        self.objetivo = objetivo;
        let campo = &self.campos[self.objetivo];
        self.muestra = campo.terminal.filter(|_| !campo.transparente).map_or_else(
            || muestra_cercana(campo.color),
            |color| (color as u16, FILAS),
        );
        self.reemplazar_hex = true;
    }

    fn enfocar(&mut self, control: Control) {
        self.foco = control;
        if control == Control::Paleta {
            let campo = &self.campos[self.objetivo];
            self.muestra = campo.terminal.filter(|_| !campo.transparente).map_or_else(
                || muestra_cercana(campo.color),
                |color| (color as u16, FILAS),
            );
        }
        self.reemplazar_hex = true;
    }

    fn elegir_muestra(&mut self, x: u16, y: u16) {
        self.muestra = (x, y);
        let referencia = (y == FILAS).then(|| ColorTerminal::TODOS[usize::from(x)]);
        let campo = self.campo();
        campo.elegir(referencia.map_or_else(|| muestra(x, y), ColorTerminal::rgb));
        campo.terminal = referencia;
    }

    pub fn mover_muestra(&mut self, dx: i16, dy: i16) {
        if self.foco != Control::Paleta {
            self.enfocar(Control::Paleta);
        }
        self.elegir_muestra(
            self.muestra.0.saturating_add_signed(dx).min(COLUMNAS - 1),
            self.muestra.1.saturating_add_signed(dy).min(FILAS),
        );
    }

    pub fn editar(&mut self, tecla: KeyCode) {
        let tecla = if self.foco == Control::Hex {
            tecla
        } else {
            crate::tecla_direccion(tecla)
        };
        match tecla {
            KeyCode::End if self.foco == Control::Paleta => {
                self.elegir_muestra(self.muestra.0, FILAS);
            }
            KeyCode::Char(' ') if self.campos.len() > 1 => {
                self.elegir_objetivo((self.objetivo + 1) % self.campos.len());
            }
            KeyCode::Tab | KeyCode::BackTab => {
                let i = Control::ORDEN
                    .iter()
                    .position(|&c| c == self.foco)
                    .unwrap_or(0);
                let salto = if tecla == KeyCode::Tab {
                    1
                } else {
                    Control::ORDEN.len() - 1
                };
                self.enfocar(Control::ORDEN[(i + salto) % Control::ORDEN.len()]);
            }
            KeyCode::Left | KeyCode::Right | KeyCode::Up | KeyCode::Down => {
                let dx = i16::from(tecla == KeyCode::Right) - i16::from(tecla == KeyCode::Left);
                let dy = i16::from(tecla == KeyCode::Down) - i16::from(tecla == KeyCode::Up);
                match self.foco {
                    Control::Paleta => self.mover_muestra(dx, dy),
                    Control::Canal(canal) if self.campos[self.objetivo].terminal.is_none() => {
                        let paso = if dx != 0 { dx } else { -dy * 16 };
                        self.cambiar_canal(canal, |v| (i16::from(v) + paso).clamp(0, 255) as u8);
                    }
                    _ => {}
                }
            }
            KeyCode::Char(c) if c.is_ascii_hexdigit() || c == '#' => {
                if self.foco != Control::Hex {
                    self.enfocar(Control::Hex);
                }
                if std::mem::take(&mut self.reemplazar_hex) {
                    self.campo().hex.clear();
                }
                let campo = self.campo();
                if campo.hex.len() < 7 {
                    campo.hex.push(c);
                    if let Some(color) = Rgb::leer(&campo.hex) {
                        campo.color = color;
                        campo.elegido = true;
                        campo.transparente = false;
                        campo.terminal = None;
                    }
                }
            }
            KeyCode::Backspace if self.foco == Control::Hex => {
                self.reemplazar_hex = false;
                self.campo().hex.pop();
            }
            _ => {}
        }
    }

    fn cambiar_canal(&mut self, canal: usize, valor: impl FnOnce(u8) -> u8) {
        let Rgb(r, g, b) = self.campo().color;
        let mut canales = [r, g, b];
        canales[canal] = valor(canales[canal]);
        let [r, g, b] = canales;
        self.campo().elegir(Rgb(r, g, b));
    }

    pub fn restaurar_referencias(&mut self, referencias: [Option<ColorTerminal>; 5]) {
        for (campo, referencia) in self.campos.iter_mut().zip(referencias) {
            campo.terminal = referencia;
            campo.terminal_original = referencia;
        }
        self.enfocar(Control::Paleta);
    }

    pub fn tomar_cambios(&mut self) -> [Option<(Rgb, Option<ColorTerminal>)>; 5] {
        let mut colores = [None; 5];
        for (campo, cambio) in self.campos.iter_mut().zip(&mut colores) {
            if let Some(color) = Rgb::leer(&campo.hex)
                && (color != campo.original || campo.terminal != campo.terminal_original)
            {
                *cambio = Some((color, campo.terminal));
                campo.terminal_original = campo.terminal;
                campo.original = color;
            }
        }
        colores
    }

    fn canales_compactos(&self) -> bool {
        self.campos.len() > 2
    }

    fn rect_canal(i: usize, objetivo: Rect) -> Rect {
        Rect::new(objetivo.x + i as u16 * 3, objetivo.y, 3, 1)
    }

    fn canal_en(&self, objetivo: Rect, pos: Position) -> Option<usize> {
        (0..self.campos.len()).find(|&i| Self::rect_canal(i, objetivo).contains(pos))
    }

    fn fila_muestra(&self, fila: u16, visibles: u16) -> u16 {
        let filas_rgb = visibles.saturating_sub(1);
        if fila == filas_rgb {
            FILAS
        } else {
            self.muestra
                .1
                .min(FILAS - 1)
                .saturating_sub(filas_rgb / 2)
                .min(FILAS - filas_rgb)
                + fila
        }
    }

    pub fn ayuda_en(&self, panel: Rect, pos: Position) -> &'static str {
        if panel.width < 24 || panel.height < 8 {
            return "Ampliá la terminal para ver la paleta.";
        }
        let d = Distribucion::nueva(panel);
        if let Some(modo) = cuentagotas_en(d.area, pos) {
            return match modo {
                Cuentagotas::Glifo => {
                    "Gotero de glifo. Copia el color del carácter al canal activo."
                }
                Cuentagotas::Fondo => "Gotero de fondo. Copia el color de fondo al canal activo.",
                Cuentagotas::Ambos => {
                    "Gotero doble. Copia glifo y fondo a sus respectivos canales."
                }
            };
        }
        if d.hex.contains(pos) {
            "Hexadecimal. Escribí seis dígitos para elegir un color."
        } else if d.sliders.contains(pos) {
            "Deslizadores RGB. Arrastrá para ajustar rojo, verde o azul."
        } else if d.objetivo.contains(pos) {
            if self.canales_compactos() {
                self.canal_en(d.objetivo, pos).map_or(
                    "El texto indica qué canal de color está activo.",
                    |i| match self.nombres[i] {
                        "Piel" => "Piel. Cambia el color de la cara.",
                        "Pelaje" => "Pelaje. Cambia el color del pelaje de la cara.",
                        "Ojos" => "Ojos. Cambia el color de la pupila.",
                        "Bigote" => "Bigote. Cambia el color del bigote.",
                        "Barba" => "Barba. Cambia el color de la barba.",
                        _ => "Pelo. Cambia el color del pelo.",
                    },
                )
            } else {
                "Canal de color. Elegí qué parte vas a colorear."
            }
        } else if self.retoque
            && pos.y == d.area.y
            && (8..=18).contains(&pos.x.saturating_sub(d.area.x))
        {
            "Sin fondo. Elegí transparencia para el fondo del retoque."
        } else if self.retoque {
            "Paleta. Clic izquierdo elige el color del glifo y clic derecho el del fondo."
        } else {
            "Paleta. Hacé clic en una muestra para cambiar el color del canal activo."
        }
    }

    pub fn mouse(&mut self, evento: MouseEvent, pantalla: Rect) -> Option<KeyCode> {
        if pantalla.width < 24 || pantalla.height < 8 {
            return None;
        }
        let d = Distribucion::nueva(pantalla);
        let pos = Position::new(evento.column, evento.row);
        match evento.kind {
            MouseEventKind::ScrollUp | MouseEventKind::ScrollDown if d.paleta.contains(pos) => {
                let paso = if evento.kind == MouseEventKind::ScrollUp {
                    -1
                } else {
                    1
                };
                self.mover_muestra(0, paso);
            }
            MouseEventKind::Down(boton @ (MouseButton::Left | MouseButton::Right))
                if self.retoque || boton == MouseButton::Left =>
            {
                self.arrastre = None;
                if boton == MouseButton::Left
                    && let Some(modo) = cuentagotas_en(d.area, pos)
                {
                    self.alternar_cuentagotas(modo);
                } else if self.retoque
                    && pos.y == d.area.y
                    && (8..=18).contains(&(pos.x.saturating_sub(d.area.x)))
                    && d.area.contains(pos)
                {
                    self.elegir_sin_fondo();
                } else if d.objetivo.contains(pos) && self.canales_compactos() {
                    if let Some(i) = self.canal_en(d.objetivo, pos) {
                        self.elegir_objetivo(i);
                    }
                } else if d.objetivo.contains(pos) && self.campos.len() > 1 {
                    let x = pos.x - d.objetivo.x;
                    if self.retoque && (17..=19).contains(&x) {
                        for campo in &mut self.campos {
                            campo.elegido = false;
                        }
                    } else if x < 7 {
                        self.elegir_objetivo(0);
                    } else if x < 16 {
                        self.elegir_objetivo(1);
                    }
                } else if d.paleta.contains(pos) {
                    // Calculá la muestra antes de cambiar el canal, que también cambia el scroll.
                    let x = (pos.x - d.paleta.x) / d.ancho_muestra;
                    let y = self.fila_muestra(pos.y - d.paleta.y, d.paleta.height);
                    if self.retoque {
                        self.elegir_objetivo(usize::from(boton == MouseButton::Right));
                    }
                    self.enfocar(Control::Paleta);
                    self.elegir_muestra(x, y);
                } else if d.sliders.contains(pos) && self.campos[self.objetivo].terminal.is_none() {
                    if self.retoque {
                        self.elegir_objetivo(usize::from(boton == MouseButton::Right));
                    }
                    let canal = usize::from(pos.y - d.sliders.y);
                    self.enfocar(Control::Canal(canal));
                    self.arrastre = Some(canal);
                    self.mover_slider(canal, pos.x, d.sliders);
                } else if d.hex.contains(pos) {
                    self.enfocar(Control::Hex);
                } else if d.pie.contains(pos) {
                    if pos.x - d.pie.x <= 7 {
                        return Some(KeyCode::Esc);
                    }
                }
            }
            MouseEventKind::Drag(MouseButton::Left | MouseButton::Right) => {
                if let Some(canal) = self.arrastre {
                    self.mover_slider(canal, pos.x, d.sliders);
                }
            }
            MouseEventKind::Up(MouseButton::Left | MouseButton::Right) => self.arrastre = None,
            _ => {}
        }
        None
    }

    fn mover_slider(&mut self, canal: usize, x: u16, slider: Rect) {
        let paso = slider.width - 1;
        let x = x.saturating_sub(slider.x).min(paso);
        self.cambiar_canal(canal, |_| ((x * 255 + paso / 2) / paso) as u8);
    }

    pub fn editando_hex(&self) -> bool {
        self.foco == Control::Hex
    }

    pub fn arrastrando(&self) -> bool {
        self.arrastre.is_some()
    }

    pub fn dibujar(&self, f: &mut Frame<'_>, panel: Rect, estado: &str) {
        let d = Distribucion::nueva(panel);
        f.render_widget(Clear, d.area);
        let titulo = if self.retoque {
            let estilo = if self.tinta().sin_fondo {
                Style::default().fg(Color::Black).bg(Color::LightBlue)
            } else {
                Style::default().fg(Color::LightBlue)
            };
            Line::from(vec![
                Span::raw(" Color "),
                Span::styled("[Sin fondo]", estilo),
                Span::raw(" "),
            ])
        } else {
            Line::raw(" Color ")
        };
        f.render_widget(Block::default().borders(Borders::ALL).title(titulo), d.area);
        let botones = CUENTAGOTAS.map(|(modo, nombre)| {
            let estilo = if self.cuentagotas == Some(modo) {
                Style::default().fg(Color::Black).bg(Color::LightBlue)
            } else {
                Style::default().fg(Color::LightBlue)
            };
            Span::styled(nombre, estilo)
        });
        f.render_widget(
            Paragraph::new(Line::from(
                std::iter::once(Span::raw(ROTULO_GOTERO))
                    .chain(botones)
                    .collect::<Vec<_>>(),
            )),
            Rect::new(d.area.x + 1, d.area.bottom() - 1, d.area.width - 2, 1),
        );
        let campo = &self.campos[self.objetivo];
        if self.canales_compactos() {
            let iconos = ["[◐]", "[◉]", "[⌢]", "[▼]", "[≋]"];
            for (i, icono) in iconos.into_iter().take(self.nombres.len()).enumerate() {
                f.render_widget(
                    Paragraph::new(icono).style(estilo_foco(self.objetivo == i)),
                    Self::rect_canal(i, d.objetivo),
                );
            }
            let ancho_botones = self.nombres.len() as u16 * 3;
            f.render_widget(
                Paragraph::new(format!(" {}", self.nombres[self.objetivo]))
                    .style(Style::default().fg(Color::LightBlue)),
                Rect::new(
                    d.objetivo.x + ancho_botones,
                    d.objetivo.y,
                    d.objetivo.width - ancho_botones,
                    1,
                ),
            );
        } else {
            let objetivo = if let Some(secundario) = self.nombres.get(1) {
                Line::from(vec![
                    Span::styled(
                        format!("[{:4}] ", self.nombres[0]),
                        estilo_foco(self.objetivo == 0),
                    ),
                    Span::styled(format!(" [{secundario}]"), estilo_foco(self.objetivo == 1)),
                    Span::raw(if self.retoque {
                        " [−]"
                    } else {
                        "  Espacio cambia"
                    }),
                ])
            } else {
                Line::raw(format!("{} · flechas o clic", self.nombres[0]))
            };
            f.render_widget(Paragraph::new(objetivo), d.objetivo);
        }

        for fila in 0..d.paleta.height {
            let y = self.fila_muestra(fila, d.paleta.height);
            for x in 0..COLUMNAS {
                let referencia = (y == FILAS).then(|| ColorTerminal::TODOS[usize::from(x)]);
                let color = referencia.map_or_else(|| muestra(x, y), ColorTerminal::rgb);
                for i in 0..d.ancho_muestra {
                    let celda = &mut f.buffer_mut()
                        [(d.paleta.x + x * d.ancho_muestra + i, d.paleta.y + fila)];
                    celda
                        .set_char(' ')
                        .set_bg(referencia.map_or_else(|| terminal(color), ColorTerminal::color));
                    if i == d.ancho_muestra / 2
                        && ((x, y) == self.muestra && self.foco == Control::Paleta
                            || color == campo.color && referencia == campo.terminal)
                    {
                        celda.set_char('●').set_fg(contraste(color));
                    }
                }
            }
        }

        let Rgb(r, g, b) = campo.color;
        let canales = [r, g, b];
        if campo.terminal.is_some() {
            f.render_widget(
                Paragraph::new("Color de la terminal"),
                Rect::new(d.objetivo.x, d.sliders.y, d.objetivo.width, 1),
            );
        }
        for (i, nombre) in ['R', 'G', 'B']
            .into_iter()
            .enumerate()
            .filter(|_| campo.terminal.is_none())
        {
            let y = d.sliders.y + i as u16;
            let etiqueta = Rect::new(d.objetivo.x, y, 7, 1);
            f.render_widget(
                Paragraph::new(format!("{nombre} {:3}", canales[i]))
                    .style(estilo_foco(self.foco == Control::Canal(i))),
                etiqueta,
            );
            let paso = d.sliders.width - 1;
            let marcador = (u16::from(canales[i]) * paso + 127) / 255;
            for x in 0..d.sliders.width {
                let mut valores = canales;
                valores[i] = ((x * 255 + paso / 2) / paso) as u8;
                let [r, g, b] = valores;
                let color = Rgb(r, g, b);
                let celda = &mut f.buffer_mut()[(d.sliders.x + x, y)];
                celda
                    .set_char(if x == marcador { '│' } else { ' ' })
                    .set_bg(terminal(color))
                    .set_fg(contraste(color));
            }
        }

        f.render_widget(
            Paragraph::new(Line::from(vec![
                Span::raw(if campo.terminal.is_some() {
                    "ANSI "
                } else {
                    "Hex "
                }),
                Span::styled(
                    format!(
                        "{:12}",
                        campo
                            .terminal
                            .map(ColorTerminal::nombre)
                            .unwrap_or(&campo.hex)
                    ),
                    estilo_foco(self.foco == Control::Hex),
                ),
                Span::styled(
                    "    ",
                    Style::default().bg(campo
                        .terminal
                        .map_or_else(|| terminal(campo.color), ColorTerminal::color)),
                ),
            ])),
            d.hex,
        );
        if d.pie.height != 0 {
            f.render_widget(
                Paragraph::new(Line::from(vec![
                    Span::raw("[Cerrar] "),
                    Span::styled(
                        if estado.is_empty() {
                            "Última fila: ANSI"
                        } else {
                            estado
                        },
                        Style::default().fg(if estado.is_empty() {
                            Color::Reset
                        } else {
                            Color::Yellow
                        }),
                    ),
                ])),
                d.pie,
            );
        }
    }
}

fn estilo_foco(activo: bool) -> Style {
    if activo {
        Style::default().fg(Color::Cyan)
    } else {
        Style::default()
    }
}

fn terminal(Rgb(r, g, b): Rgb) -> Color {
    Color::Rgb(r, g, b)
}

fn contraste(Rgb(r, g, b): Rgb) -> Color {
    if u16::from(r) * 3 + u16::from(g) * 6 + u16::from(b) > 1400 {
        Color::Rgb(0, 0, 0)
    } else {
        Color::Rgb(255, 255, 255)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::color::Estilo;
    use crossterm::event::KeyModifiers;

    #[test]
    fn los_cuentagotas_copian_el_canal_elegido_y_el_fondo_transparente() {
        let area = Rect::new(0, 0, 26, 16);
        let glifo = Rgb(25, 50, 75);
        let fondo = Rgb(80, 100, 120);
        let estilo = Estilo::nuevo(glifo, Some(fondo));
        let mut panel = DialogoColor::para_retoques();
        let clic = |column| MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column,
            row: area.bottom() - 1,
            modifiers: KeyModifiers::NONE,
        };
        panel.elegir_objetivo(1);
        panel.mouse(clic(8), area);
        assert!(panel.tomar_muestra(estilo));
        assert_eq!(panel.tinta().fondo, Some(glifo));
        assert_eq!(panel.tinta().frente, None);
        panel.elegir_objetivo(0);
        panel.mouse(clic(11), area);
        assert!(panel.tomar_muestra(estilo));
        assert_eq!(panel.tinta().frente, Some(fondo));
        panel.mouse(clic(14), area);
        assert!(panel.tomar_muestra(Estilo::nuevo(glifo, None)));
        assert_eq!(panel.tinta().frente, Some(glifo));
        assert_eq!(panel.tinta().fondo, None);
        assert!(panel.tinta().sin_fondo);
        assert!(!panel.esperando_muestra());
    }
}
