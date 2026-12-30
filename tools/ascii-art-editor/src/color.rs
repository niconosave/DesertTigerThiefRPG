use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    pub const NEGRO: Self = Self(0, 0, 0);

    pub fn leer(texto: &str) -> Option<Self> {
        let hex = texto.trim().trim_start_matches('#');
        if hex.len() != 6 || !hex.bytes().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        let rgb = u32::from_str_radix(hex, 16).ok()?;
        Some(Self((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8))
    }

    pub fn hex(self) -> String {
        let Self(r, g, b) = self;
        format!("#{r:02x}{g:02x}{b:02x}")
    }

    pub fn mezclar(self, otro: Self, proporcion: u16) -> Self {
        let canal =
            |a, b| ((u16::from(a) * (100 - proporcion) + u16::from(b) * proporcion) / 100) as u8;
        Self(
            canal(self.0, otro.0),
            canal(self.1, otro.1),
            canal(self.2, otro.2),
        )
    }

    pub fn luz(self, proporcion: u16) -> Self {
        self.mezclar(Self(255, 255, 255), proporcion)
    }

    pub fn sombra(self, proporcion: u16) -> Self {
        self.mezclar(Self::NEGRO, proporcion)
    }

    pub fn complemento(self) -> Self {
        // Girar 180° el tono HSL equivale a reflejar los canales entre su mínimo y máximo.
        let min = self.0.min(self.1).min(self.2);
        let max = self.0.max(self.1).max(self.2);
        let reflejar = |c| max - (c - min);
        Self(reflejar(self.0), reflejar(self.1), reflejar(self.2))
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct Estilo {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub terminal_frente: Option<ColorTerminal>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub terminal_fondo: Option<ColorTerminal>,
    pub frente: Rgb,
    pub fondo: Option<Rgb>,
}
impl Estilo {
    pub const fn nuevo(frente: Rgb, fondo: Option<Rgb>) -> Self {
        Self {
            frente,
            fondo,
            terminal_frente: None,
            terminal_fondo: None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum ColorTerminal {
    Negro,
    Rojo,
    Verde,
    Amarillo,
    Azul,
    Magenta,
    Cian,
    Gris,
    GrisOscuro,
    RojoClaro,
    VerdeClaro,
    AmarilloClaro,
    AzulClaro,
    MagentaClaro,
    CianClaro,
    Blanco,
    /// El fondo de la terminal («reset» en los retratos del juego). No está
    /// en `TODOS`: no se elige en la paleta, pero se conserva al abrir y
    /// guardar un actor.
    Reset,
}
impl ColorTerminal {
    pub const TODOS: [Self; 16] = [
        Self::Negro,
        Self::Rojo,
        Self::Verde,
        Self::Amarillo,
        Self::Azul,
        Self::Magenta,
        Self::Cian,
        Self::Gris,
        Self::GrisOscuro,
        Self::RojoClaro,
        Self::VerdeClaro,
        Self::AmarilloClaro,
        Self::AzulClaro,
        Self::MagentaClaro,
        Self::CianClaro,
        Self::Blanco,
    ];
    pub fn nombre(self) -> &'static str {
        if self == Self::Reset {
            return "reset";
        }
        [
            "negro",
            "rojo",
            "verde",
            "amarillo",
            "azul",
            "magenta",
            "cian",
            "gris",
            "grisOscuro",
            "rojoClaro",
            "verdeClaro",
            "amarilloClaro",
            "azulClaro",
            "magentaClaro",
            "cianClaro",
            "blanco",
        ][self as usize]
    }
    pub fn rgb(self) -> Rgb {
        if self == Self::Reset {
            return Rgb(0, 0, 0);
        }
        crate::ansi::color_indexado(self as u8)
    }
    pub fn color(self) -> ratatui::style::Color {
        use ratatui::style::Color::*;
        if self == Self::Reset {
            return Reset;
        }
        [
            Black,
            Red,
            Green,
            Yellow,
            Blue,
            Magenta,
            Cyan,
            Gray,
            DarkGray,
            LightRed,
            LightGreen,
            LightYellow,
            LightBlue,
            LightMagenta,
            LightCyan,
            White,
        ][self as usize]
    }
}
impl Estilo {
    pub fn frente_terminal(self) -> ratatui::style::Color {
        self.terminal_frente
            .map_or_else(|| crate::rgb(self.frente), ColorTerminal::color)
    }
    pub fn fondo_terminal(self) -> ratatui::style::Color {
        self.terminal_fondo.map_or_else(
            || self.fondo.map_or(ratatui::style::Color::Reset, crate::rgb),
            ColorTerminal::color,
        )
    }
    pub fn frente_ron(self) -> String {
        self.terminal_frente
            .map_or_else(|| self.frente.hex(), |c| c.nombre().into())
    }
    pub fn fondo_ron(self) -> Option<String> {
        self.fondo.map(|rgb| {
            self.terminal_fondo
                .map_or_else(|| rgb.hex(), |c| c.nombre().into())
        })
    }
}
