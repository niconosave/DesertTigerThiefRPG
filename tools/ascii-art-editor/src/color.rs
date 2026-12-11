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

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Estilo {
    pub frente: Rgb,
    pub fondo: Option<Rgb>,
}
impl Estilo {
    pub const fn nuevo(frente: Rgb, fondo: Option<Rgb>) -> Self {
        Self { frente, fondo }
    }
}
