use serde::{Deserialize, Deserializer, Serialize};

use crate::ansi::Arte;
use crate::color::{Estilo, Rgb};
use crate::escena::{Caracteres, Celda, Lienzo, MAX_LADO, Retoques, Sombras, celda_original};

#[path = "patrones_retrato.rs"]
mod patrones;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Pincel {
    Busto,
    Cabeza,
    Ojos,
    Pelo,
    Sombrero,
}

const FORMA_TIGRE: u8 = 1;
const ROSTRO_MUJER: u8 = 2;
const ROSTRO_ZAHRIM: u8 = 3;
const ROSTRO_OGRO_GRIS: u8 = 4;
const ROSTRO_OGRO_ROJIZO: u8 = 5;
const BUSTO_MUJER: u8 = 1;
const BUSTO_MALLA: u8 = 2;
const BIGOTE_SUPERIOR: u8 = 3;
const BARBA_FRONDOSA: u8 = 3;
const BUSTO_ZAHRIM: u8 = 3;
const BUSTO_PIEL: u8 = 4;
const BUSTO_AZUL: u8 = 5;
const BUSTO_ROSA: u8 = 6;
const BUSTO_BANDA_ROJA: u8 = 7;
const BUSTO_CAPA_AZUL: u8 = 8;
const BUSTO_MANTO_MARFIL: u8 = 9;
const BUSTO_CUELLO_ALTO: u8 = 10;
const BUSTO_ARMADURA_LAMINAR: u8 = 11;
const BUSTO_CORAZA_ESCAMAS: u8 = 12;
const BUSTO_MANTO_ROJO: u8 = 13;
const BUSTO_OGRO: u8 = 14;
const ANCHO_BUSTO_ZAHRIM: u16 = 20;
const PELO_CORTO_SUELTO: u8 = 0;
const SOMBRERO_TURBANTE: u8 = 0;
const SOMBRERO_CORONA: u8 = 1;
const SOMBRERO_PENACHO: u8 = 2;
const SOMBRERO_AZUL: u8 = 3;
const SOMBRERO_AROS: u8 = 4;
const SOMBRERO_ARO_ABIERTO: u8 = 5;
const SOMBRERO_CAPUCHA_AZUL: u8 = 6;
const SOMBRERO_CAPUCHA_MARFIL: u8 = 7;
const SOMBRERO_PUNTIAGUDO: u8 = 8;
const SOMBRERO_CASCO_ALADO: u8 = 9;
const SOMBRERO_CASCO_LAMINAR: u8 = 10;
const SOMBRERO_CASCO_CRESTA: u8 = 11;
const SOMBRERO_CASCO_TURBANTE: u8 = 12;
const SOMBRERO_CASCO_CONICO: u8 = 13;
const SOMBRERO_PENACHO_BLANCO: u8 = 14;
const PELO_MUJER: u8 = 1;
const PELO_MUJER_CORTO: u8 = 2;
const PELO_RECOGIDO: u8 = 3;
const PELO_MECHONES: u8 = 4;
const PELO_TRENZAS: u8 = 5;
const PELO_COLETA_RUBIA: u8 = 6;
const PELO_ONDAS_DORADAS: u8 = 7;
const PELO_BARBA_GRIS: u8 = 8;
const PELO_CRESTA_COBRIZA: u8 = 9;
const PELO_BARBA_COBRIZA: u8 = 10;
const PELO_MELENA_OGRO: u8 = 11;
const ANCHO_TIGRE: u16 = 13;
const ANCHO_CABEZA: u16 = 12;
const ANCHO_PELO: u16 = 13;
const ALTO_PELO: u16 = 9;
const ALTO_PELO_LARGO: u16 = 12;
const ALTO_TIGRE: u16 = 6;
#[derive(Clone, Copy)]
struct RecorteTocado {
    alto_referencia: u16,
    margen_x: u16,
    margen_y: u16,
    ancho: u16,
    alto: u16,
}

const CORTO_SUELTO: RecorteTocado = RecorteTocado {
    alto_referencia: ALTO_PELO,
    margen_x: 3,
    margen_y: 3,
    ancho: 9,
    alto: 6,
};

const TURBANTE: RecorteTocado = RecorteTocado {
    alto_referencia: ALTO_PELO,
    margen_x: 1,
    margen_y: 3,
    ancho: 12,
    alto: 4,
};
const PENACHO: RecorteTocado = RecorteTocado {
    alto_referencia: ALTO_PELO,
    margen_x: 1,
    margen_y: 0,
    ancho: 12,
    alto: 7,
};
const PENACHO_BLANCO: RecorteTocado = RecorteTocado {
    alto_referencia: ALTO_PELO,
    margen_x: 0,
    margen_y: 0,
    ancho: ANCHO_PELO,
    alto: 8,
};
const CAPUCHA_AZUL: RecorteTocado = RecorteTocado {
    alto_referencia: ALTO_PELO,
    margen_x: 0,
    margen_y: 0,
    ancho: 12,
    alto: 7,
};
const TOCADO_AZUL: RecorteTocado = RecorteTocado {
    alto_referencia: ALTO_PELO,
    margen_x: 1,
    margen_y: 0,
    ancho: 12,
    alto: 8,
};
const PUNTIAGUDO: RecorteTocado = RecorteTocado {
    alto_referencia: ALTO_PELO,
    margen_x: 0,
    margen_y: 0,
    ancho: ANCHO_PELO,
    alto: 5,
};
const AROS: RecorteTocado = RecorteTocado {
    alto_referencia: ALTO_PELO,
    margen_x: 4,
    margen_y: 5,
    ancho: 8,
    alto: 3,
};
const ARO_ABIERTO: RecorteTocado = RecorteTocado {
    alto_referencia: ALTO_PELO,
    margen_x: 3,
    margen_y: 6,
    ancho: 3,
    alto: 2,
};
const TRENZAS: RecorteTocado = RecorteTocado {
    alto_referencia: ALTO_PELO_LARGO,
    margen_x: 0,
    margen_y: 1,
    ancho: 13,
    alto: 11,
};
const BARBA_GRIS: RecorteTocado = RecorteTocado {
    alto_referencia: ALTO_PELO_LARGO,
    margen_x: 3,
    margen_y: 3,
    ancho: 10,
    alto: 9,
};
const CRESTA_COBRIZA: RecorteTocado = RecorteTocado {
    alto_referencia: ALTO_PELO,
    margen_x: 2,
    margen_y: 0,
    ancho: 9,
    alto: 7,
};
const BARBA_COBRIZA: RecorteTocado = RecorteTocado {
    alto_referencia: ALTO_PELO_LARGO,
    margen_x: 0,
    margen_y: 3,
    ancho: 13,
    alto: 9,
};
const MELENA_OGRO: RecorteTocado = RecorteTocado {
    alto_referencia: ALTO_PELO,
    margen_x: 0,
    margen_y: 0,
    ancho: ANCHO_PELO,
    alto: ALTO_PELO,
};
const CORONA: RecorteTocado = RecorteTocado {
    alto_referencia: ALTO_PELO,
    margen_x: 3,
    margen_y: 1,
    ancho: 7,
    alto: 1,
};

const PELO_CORTO: RecorteTocado = RecorteTocado {
    alto_referencia: ALTO_PELO,
    margen_x: 1,
    margen_y: 4,
    ancho: 11,
    alto: 5,
};

const PELO_LARGO: RecorteTocado = RecorteTocado {
    alto_referencia: ALTO_PELO_LARGO,
    margen_x: 0,
    margen_y: 4,
    ancho: ANCHO_PELO,
    alto: 8,
};

const MALLA_GRIS: Rgb = Rgb(124, 126, 129);
const MALLA_OSCURA: Rgb = Rgb(66, 68, 72);
use patrones::Forma;
pub(crate) use patrones::{Partes, cargar_catalogo};

impl Pincel {
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Busto => "Busto",
            Self::Cabeza => "Cabeza",
            Self::Ojos => "Ojos",
            Self::Pelo => "Pelo",
            Self::Sombrero => "Sombrero",
        }
    }

    pub fn listar_formas(self) {
        for forma in self.formas() {
            let ancho = forma.glifos[0].chars().count();
            println!(
                "{}\t{}\t{}×{}\t{}",
                self.nombre(),
                forma.archivo,
                ancho,
                forma.glifos.len(),
                forma.nombre
            );
        }
    }

    fn formas(self) -> &'static [Forma] {
        patrones::formas(self)
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum Nariz {
    Recta,
    Aguilena,
    Chata,
    SinDibujo,
    #[default]
    PorDefecto,
}

impl Nariz {
    const VARIANTES: [Self; 4] = [Self::Recta, Self::Aguilena, Self::Chata, Self::SinDibujo];

    fn coordenada_inicial(self) -> (i8, i8) {
        match self {
            Self::Aguilena => (0, 1),
            Self::Chata => (-1, 0),
            _ => (0, 0),
        }
    }
}

const NARIZ_X: std::ops::RangeInclusive<i8> = -1..=2;
const NARIZ_Y: std::ops::RangeInclusive<i8> = -1..=1;

fn acotar_nariz(x: i32, y: i32) -> (i8, i8) {
    (
        x.clamp(i32::from(*NARIZ_X.start()), i32::from(*NARIZ_X.end())) as i8,
        y.clamp(i32::from(*NARIZ_Y.start()), i32::from(*NARIZ_Y.end())) as i8,
    )
}

fn patron_nariz((x, y): (i8, i8)) -> &'static str {
    // Filas de arriba hacia abajo; columnas de izquierda a derecha.
    const PATRONES: [[&str; 4]; 3] = [
        ["🬎", "🬂", "🬌", "🮅"],
        ["🭜", "▀", "🭍", "🭍🬿"],
        ["𜴳", "🭏", "█", "𜴴"],
    ];
    PATRONES[(y - NARIZ_Y.start()) as usize][(x - NARIZ_X.start()) as usize]
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum Pupila {
    #[default]
    Chica,
    Grande,
    Curva,
}

impl Pupila {
    const VARIANTES: [Self; 3] = [Self::Chica, Self::Grande, Self::Curva];
    const COLOR: Rgb = Rgb(90, 217, 223);

    pub fn glifo(self) -> char {
        Pincel::Ojos.formas()[self as usize].glifos[0]
            .chars()
            .nth(1)
            .expect("la plantilla de ojos tiene dos celdas")
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub enum Rasgo {
    Nariz,
    Ojo,
    Bigote,
    Barba,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Vello {
    forma: u8,
    ajuste: (i8, i8),
}

impl Vello {
    fn sin_cambios(&self) -> bool {
        *self == Self::default()
    }

    fn valido(self, max_forma: u8) -> bool {
        self.forma <= max_forma
            && (-4..=4).contains(&self.ajuste.0)
            && (-4..=4).contains(&self.ajuste.1)
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PiezaRetrato {
    pub pincel: Pincel,
    pub x: u16,
    pub y: i16,
    pub ancho: u16,
    pub alto: u16,
    #[serde(deserialize_with = "leer_variante")]
    variante: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    forma_archivo: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    arte_importado: Option<Arte>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    retrato_actor: bool,
    #[serde(default, skip_serializing_if = "sin_cofia")]
    pub cofia: bool,
    #[serde(default, skip_serializing_if = "nariz_por_defecto")]
    pub nariz: Nariz,
    #[serde(default, skip_serializing_if = "sin_ajuste")]
    pub ajuste_nariz: (i8, i8),
    #[serde(default, skip_serializing_if = "sin_ajuste")]
    posicion_nariz: (i8, i8),
    #[serde(default, skip_serializing_if = "sin_ajuste")]
    posicion_bigote: (i8, i8),
    #[serde(default, skip_serializing_if = "Vello::sin_cambios")]
    bigote: Vello,
    #[serde(default, skip_serializing_if = "Vello::sin_cambios")]
    barba: Vello,
    #[serde(default, skip_serializing_if = "es_pupila_chica")]
    pub pupila: Pupila,
    #[serde(default, skip_serializing_if = "sin_desplazamiento_ojo")]
    desplazamiento_ojo: (i16, i16),
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color_pupila: Option<Rgb>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color_bigote: Option<Rgb>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color_barba: Option<Rgb>,
    pub color: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color_personalizado: Option<Rgb>,
    #[serde(default)]
    pub colores_terminal: [Option<crate::color::ColorTerminal>; 4],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color_cuello: Option<Rgb>,
    #[serde(default, skip_serializing_if = "Retoques::is_empty")]
    pub(crate) retoques: Retoques,
    #[serde(default, skip_serializing_if = "Caracteres::is_empty")]
    pub(crate) caracteres: Caracteres,
    #[serde(default, skip_serializing_if = "Sombras::is_empty")]
    pub(crate) sombras: Sombras,
}

impl PiezaRetrato {
    pub fn nueva(pincel: Pincel, ancho_lienzo: u16, alto_lienzo: u16) -> Self {
        // Los pinceles comparten una guía de composición de 24 × 14.
        let (x, y, ancho, alto) = match pincel {
            Pincel::Busto => (2, 8, 18, 6),
            Pincel::Cabeza => (6, 3, ANCHO_CABEZA, 7),
            Pincel::Ojos => (12, 6, 2, 1),
            Pincel::Pelo | Pincel::Sombrero => (5, 1, ANCHO_PELO, ALTO_PELO),
        };
        let escalar = |valor: u16, medida: u16, guia: u16| (valor * medida + guia / 2) / guia;
        let ancho_guia = ancho_lienzo.min(24);
        let alto_guia = alto_lienzo.min(14);
        let mut pieza = Self {
            pincel,
            x: (ancho_lienzo - ancho_guia) / 2 + escalar(x, ancho_guia, 24),
            y: ((alto_lienzo - alto_guia) / 2 + escalar(y, alto_guia, 14)) as i16,
            ancho: escalar(ancho, ancho_guia, 24).max(1),
            alto: escalar(alto, alto_guia, 14).max(1),
            variante: 0,
            forma_archivo: None,
            arte_importado: None,
            retrato_actor: false,
            cofia: false,
            nariz: Nariz::default(),
            ajuste_nariz: (0, 0),
            posicion_nariz: (0, 0),
            posicion_bigote: (0, 0),
            bigote: Vello::default(),
            barba: Vello::default(),
            pupila: Pupila::default(),
            desplazamiento_ojo: (0, 0),
            color_pupila: None,
            color_bigote: None,
            color_barba: None,
            color: false,
            color_personalizado: None,
            colores_terminal: [None; 4],
            color_cuello: None,
            retoques: Retoques::new(),
            caracteres: Caracteres::new(),
            sombras: Sombras::new(),
        };
        if let Some(recorte) = pieza.recorte_tocado() {
            pieza.recortar_caja_tocado(recorte);
        }
        pieza
    }

    fn forma(&self) -> &Forma {
        let formas = self.pincel.formas();
        self.indice_forma().map_or(&formas[0], |i| &formas[i])
    }

    fn indice_forma(&self) -> Option<usize> {
        let formas = self.pincel.formas();
        if let Some(archivo) = &self.forma_archivo {
            formas.iter().position(|forma| &forma.archivo == archivo)
        } else {
            let indice = usize::from(self.variante);
            (indice < patrones::cantidad_builtin(self.pincel)).then_some(indice)
        }
    }

    pub fn desde_ansi(arte: Arte, pincel: Pincel) -> Self {
        let (ancho, alto) = arte.medidas();
        let mut pieza = Self::nueva(pincel, ancho, alto);
        (pieza.x, pieza.y, pieza.ancho, pieza.alto) = (0, 0, ancho, alto);
        pieza.variante = u8::MAX;
        pieza.arte_importado = Some(arte);
        pieza
    }

    pub fn desde_retrato_actor(arte: Arte) -> Self {
        let mut pieza = Self::desde_ansi(arte, Pincel::Cabeza);
        pieza.retrato_actor = true;
        pieza
    }

    pub fn nombre_forma(&self) -> &str {
        if self.retrato_actor {
            "Retrato de actor"
        } else if self.es_arte_importado() {
            "Arte ANSI"
        } else {
            &self.forma().nombre
        }
    }

    /// Las partes del cuerpo de su forma; un arte importado o un retrato de
    /// actor no tienen (docs/partes-del-cuerpo.md).
    pub(crate) fn partes(&self) -> Option<&Partes> {
        if self.es_arte_importado() || self.retrato_actor {
            return None;
        }
        self.forma().partes.as_ref()
    }

    pub fn es_arte_importado(&self) -> bool {
        self.arte_importado.is_some()
    }

    pub fn es_retrato_actor(&self) -> bool {
        self.retrato_actor
    }

    pub fn tiene_rasgos_editables(&self) -> bool {
        self.pincel == Pincel::Cabeza && self.variante != u8::MAX
    }

    pub fn es_tigre(&self) -> bool {
        self.pincel == Pincel::Cabeza && matches!(self.variante, FORMA_TIGRE | ROSTRO_ZAHRIM)
    }

    fn es_ogro(&self) -> bool {
        self.pincel == Pincel::Cabeza
            && matches!(self.variante, ROSTRO_OGRO_GRIS | ROSTRO_OGRO_ROJIZO)
    }

    pub fn admite_cofia(&self) -> bool {
        self.pincel == Pincel::Cabeza
            && self.variante != u8::MAX
            && !self.es_tigre()
            && !self.es_ogro()
    }

    fn recorte_tocado(&self) -> Option<RecorteTocado> {
        match (self.pincel, self.variante) {
            (Pincel::Pelo, PELO_CORTO_SUELTO) => Some(CORTO_SUELTO),
            (Pincel::Sombrero, SOMBRERO_TURBANTE) => Some(TURBANTE),
            (Pincel::Sombrero, SOMBRERO_CORONA) => Some(CORONA),
            (Pincel::Sombrero, SOMBRERO_PENACHO | SOMBRERO_CASCO_ALADO | SOMBRERO_CASCO_CRESTA) => {
                Some(PENACHO)
            }
            (
                Pincel::Sombrero,
                SOMBRERO_AZUL
                | SOMBRERO_CAPUCHA_MARFIL
                | SOMBRERO_CASCO_LAMINAR
                | SOMBRERO_CASCO_TURBANTE
                | SOMBRERO_CASCO_CONICO,
            ) => Some(TOCADO_AZUL),
            (Pincel::Sombrero, SOMBRERO_AROS) => Some(AROS),
            (Pincel::Sombrero, SOMBRERO_ARO_ABIERTO) => Some(ARO_ABIERTO),
            (Pincel::Sombrero, SOMBRERO_CAPUCHA_AZUL) => Some(CAPUCHA_AZUL),
            (Pincel::Sombrero, SOMBRERO_PENACHO_BLANCO) => Some(PENACHO_BLANCO),
            (Pincel::Sombrero, SOMBRERO_PUNTIAGUDO) => Some(PUNTIAGUDO),
            (Pincel::Pelo, PELO_TRENZAS | PELO_COLETA_RUBIA | PELO_ONDAS_DORADAS) => Some(TRENZAS),
            (Pincel::Pelo, PELO_BARBA_GRIS) => Some(BARBA_GRIS),
            (Pincel::Pelo, PELO_CRESTA_COBRIZA) => Some(CRESTA_COBRIZA),
            (Pincel::Pelo, PELO_BARBA_COBRIZA) => Some(BARBA_COBRIZA),
            (Pincel::Pelo, PELO_MELENA_OGRO) => Some(MELENA_OGRO),
            (Pincel::Pelo, PELO_MUJER_CORTO) => Some(PELO_CORTO),
            (Pincel::Pelo, PELO_MUJER | PELO_RECOGIDO | PELO_MECHONES) => Some(PELO_LARGO),
            _ => None,
        }
    }

    fn es_pelo_de_mujer(&self) -> bool {
        self.pincel == Pincel::Pelo && matches!(self.variante, PELO_MUJER | PELO_MUJER_CORTO)
    }

    pub fn glifo_pupila(&self) -> char {
        if self.es_tigre() {
            Pupila::Curva.glifo()
        } else {
            self.pupila.glifo()
        }
    }

    pub fn elegir_forma_archivo(&mut self, archivo: &str) -> std::io::Result<()> {
        let indice = self
            .pincel
            .formas()
            .iter()
            .position(|forma| forma.archivo == archivo)
            .ok_or_else(|| {
                crate::argumento(&format!(
                    "Forma desconocida para {}: {archivo}.",
                    self.pincel.nombre()
                ))
            })?;
        self.variar_forma(indice as i32 - self.indice_forma().unwrap_or_default() as i32);
        Ok(())
    }

    pub fn variar_forma(&mut self, pasos: i32) {
        if self.arte_importado.is_some() {
            return;
        }
        let era_tigre = self.es_tigre();
        let base_del_sombrero = self.y + self.alto as i16;
        let recorte_anterior = self.recorte_tocado();
        let variante_anterior = self.variante;
        let formas = self.pincel.formas();
        let anterior = self.indice_forma().unwrap_or_default();
        let nueva = (anterior as i32 + pasos).rem_euclid(formas.len() as i32) as usize;
        if nueva == anterior {
            return;
        }
        if nueva < patrones::cantidad_builtin(self.pincel) {
            self.variante = nueva as u8;
            self.forma_archivo = None;
        } else {
            self.variante = u8::MAX;
            self.forma_archivo = Some(formas[nueva].archivo.clone());
        }
        if self.forma_archivo.is_some() || variante_anterior == u8::MAX {
            let anterior = &formas[anterior];
            let (ancho, alto) = self.medidas_forma();
            self.cambiar_medida_nativa(
                (
                    anterior.glifos[0].chars().count() as u16,
                    anterior.glifos.len() as u16,
                ),
                (ancho, alto),
            );
            if self.pincel == Pincel::Sombrero {
                self.y = base_del_sombrero - self.alto as i16;
            }
            return;
        }
        match (era_tigre, self.es_tigre()) {
            (false, true) => self.ajustar_al_tigre(),
            (true, false) => {
                self.cambiar_medida_nativa((ANCHO_TIGRE, ALTO_TIGRE), (ANCHO_CABEZA, 7))
            }
            _ => {}
        }
        if self.pincel == Pincel::Busto && variante_anterior != self.variante {
            let ancho = |variante| {
                if variante == BUSTO_ZAHRIM {
                    ANCHO_BUSTO_ZAHRIM
                } else {
                    18
                }
            };
            self.cambiar_medida_nativa((ancho(variante_anterior), 6), (ancho(self.variante), 6));
        }
        if variante_anterior != self.variante
            && let Some(recorte) = recorte_anterior
        {
            self.ampliar_caja_tocado(recorte);
        }
        if matches!(self.pincel, Pincel::Pelo | Pincel::Sombrero)
            && variante_anterior != self.variante
        {
            let recorte_nuevo = self.recorte_tocado();
            let alto_referencia =
                |recorte: Option<RecorteTocado>| recorte.map_or(ALTO_PELO, |r| r.alto_referencia);
            self.cambiar_medida_nativa(
                (ANCHO_PELO, alto_referencia(recorte_anterior)),
                (ANCHO_PELO, alto_referencia(recorte_nuevo)),
            );
            if let Some(recorte) = recorte_nuevo {
                self.recortar_caja_tocado(recorte);
            }
            if self.pincel == Pincel::Sombrero {
                // Cada tocado apoya sobre la misma fila aunque cambie su altura.
                self.y = base_del_sombrero - self.alto as i16;
            }
        }
    }

    pub fn migrar_busto_a_remera(&mut self) {
        if self.pincel == Pincel::Busto {
            self.variante = self.variante.saturating_sub(1);
        }
    }

    pub fn separar_sombreros_del_pelo(&mut self) {
        if self.pincel == Pincel::Pelo {
            match self.variante {
                1 | 2 => {
                    self.pincel = Pincel::Sombrero;
                    self.variante -= 1;
                }
                3 | 4 => self.variante -= 2,
                _ => {}
            }
        }
    }

    pub fn actualizar_recorte_tocado(&mut self, version: u16) {
        match (self.pincel, self.variante) {
            (Pincel::Pelo, PELO_CORTO_SUELTO) if version < 10 => {
                self.recortar_caja_tocado(CORTO_SUELTO)
            }
            (Pincel::Sombrero, SOMBRERO_TURBANTE) if version < 5 => {
                self.recortar_caja_tocado(TURBANTE)
            }
            (Pincel::Sombrero, SOMBRERO_CORONA) if version < 6 => self.recortar_caja_tocado(CORONA),
            (Pincel::Pelo, PELO_MUJER) if version < 9 => self.recortar_caja_tocado(PELO_LARGO),
            _ => {}
        }
    }

    fn recortar_caja_tocado(&mut self, tocado: RecorteTocado) {
        let recortar = |medida: u16, nativo: u16, margen: u16, visible: u16| {
            let muestra =
                |p: u16| (2 * u32::from(p) + 1) * u32::from(nativo) / (2 * u32::from(medida));
            let comienzo = (0..medida)
                .find(|&p| muestra(p) >= u32::from(margen))
                .unwrap_or(medida - 1);
            let fin = (comienzo..medida)
                .find(|&p| muestra(p) >= u32::from(margen + visible))
                .unwrap_or(medida);
            (comienzo, (fin - comienzo).max(1))
        };
        let (dx, ancho) = recortar(self.ancho, ANCHO_PELO, tocado.margen_x, tocado.ancho);
        let (dy, alto) = recortar(
            self.alto,
            tocado.alto_referencia,
            tocado.margen_y,
            tocado.alto,
        );
        (self.x, self.y, self.ancho, self.alto) = (self.x + dx, self.y + dy as i16, ancho, alto);
    }

    fn ampliar_caja_tocado(&mut self, tocado: RecorteTocado) {
        let ampliar = |medida: u16, nativo: u16, visible: u16| {
            (u32::from(medida) * u32::from(nativo))
                .div_ceil(u32::from(visible))
                .min(u32::from(MAX_LADO)) as u16
        };
        let desplazar = |coord: u16, medida: u16, margen: u16, nativo: u16| {
            coord.saturating_sub((medida * margen + nativo / 2) / nativo)
        };
        self.ancho = ampliar(self.ancho, ANCHO_PELO, tocado.ancho);
        self.alto = ampliar(self.alto, tocado.alto_referencia, tocado.alto);
        self.x = desplazar(self.x, self.ancho, tocado.margen_x, ANCHO_PELO);
        self.y = (self.y
            - ((self.alto * tocado.margen_y + tocado.alto_referencia / 2) / tocado.alto_referencia)
                as i16)
            .max(0);
    }

    pub fn ajustar_al_tigre(&mut self) {
        self.cambiar_medida_nativa((ANCHO_CABEZA, 7), (ANCHO_TIGRE, ALTO_TIGRE));
    }

    pub fn actualizar_medidas_retrato(&mut self) {
        match self.pincel {
            Pincel::Cabeza if !self.es_tigre() => {
                self.cambiar_medida_nativa((10, 7), (ANCHO_CABEZA, 7))
            }
            Pincel::Pelo | Pincel::Sombrero => {
                self.cambiar_medida_nativa((11, 7), (ANCHO_PELO, ALTO_PELO))
            }
            _ => {}
        }
    }

    fn cambiar_medida_nativa(&mut self, antes: (u16, u16), despues: (u16, u16)) {
        if self.ancho == antes.0 {
            self.ancho = despues.0;
        }
        if self.alto == antes.1 {
            self.alto = despues.1;
        }
    }

    fn tipo_nariz(&self) -> Nariz {
        match self.nariz {
            Nariz::PorDefecto if self.admite_cofia() => Nariz::Recta,
            Nariz::PorDefecto => Nariz::SinDibujo,
            tipo => tipo,
        }
    }

    pub fn coordenada_nariz(&self) -> Option<(i8, i8)> {
        (self.tipo_nariz() != Nariz::SinDibujo).then_some(self.ajuste_nariz)
    }

    pub fn variar_nariz(&mut self, pasos: i32) {
        let i = self.tipo_nariz() as i32;
        self.nariz =
            Nariz::VARIANTES[(i + pasos).rem_euclid(Nariz::VARIANTES.len() as i32) as usize];
        self.ajuste_nariz = self.nariz.coordenada_inicial();
    }

    pub fn migrar_nariz_a_patrones(&mut self) {
        if self.pincel != Pincel::Cabeza {
            return;
        }
        if self.variante == ROSTRO_MUJER && self.nariz == Nariz::SinDibujo {
            // Antes la punta venía dibujada en esta cabeza aun con el control apagado.
            self.nariz = Nariz::PorDefecto;
        }
        self.ajuste_nariz = if self.ajuste_nariz == (0, 0) {
            self.nariz.coordenada_inicial()
        } else {
            let (x, y) = self.ajuste_nariz;
            acotar_nariz(i32::from(x), i32::from(y))
        };
    }

    pub fn variar_pupila(&mut self, pasos: i32) {
        self.pupila = Pupila::VARIANTES[(self.pupila as i32 + pasos).rem_euclid(3) as usize];
    }

    pub fn color_de_pupila(&self) -> Rgb {
        self.color_pupila.unwrap_or(if self.es_tigre() {
            Rgb(246, 214, 104)
        } else {
            Pupila::COLOR
        })
    }

    pub fn incorporar_ojos(&mut self, ojos: &Self) {
        self.pupila = Pupila::VARIANTES[usize::from(ojos.variante)];
        self.color_pupila = Some(ojos.color_base());
    }

    pub fn desplazamiento_rasgo(&self, rasgo: Rasgo) -> (i16, i16) {
        let (x, y) = match rasgo {
            Rasgo::Nariz => self.posicion_nariz,
            Rasgo::Bigote => self.posicion_bigote,
            Rasgo::Ojo | Rasgo::Barba => unreachable!(),
        };
        (i16::from(x), i16::from(y))
    }

    pub fn mover_rasgo(&mut self, rasgo: Rasgo, x: i32, y: i32) {
        let posicion = (x.clamp(-8, 8) as i8, y.clamp(-8, 8) as i8);
        match rasgo {
            Rasgo::Nariz => self.posicion_nariz = posicion,
            Rasgo::Bigote => self.posicion_bigote = posicion,
            Rasgo::Ojo | Rasgo::Barba => unreachable!(),
        }
    }

    pub fn ajuste_de(&self, rasgo: Rasgo) -> (i16, i16) {
        let (x, y) = match rasgo {
            Rasgo::Nariz => self.ajuste_nariz,
            Rasgo::Bigote => self.bigote.ajuste,
            Rasgo::Barba => self.barba.ajuste,
            Rasgo::Ojo => {
                let (x, y) = self.desplazamiento_ojo;
                return self.acotar_desplazamiento_ojo(i32::from(x), i32::from(y));
            }
        };
        (i16::from(x), i16::from(y))
    }

    pub fn ajustar_rasgo(&mut self, rasgo: Rasgo, inicial: (i16, i16), dx: i32, dy: i32) {
        let x = i32::from(inicial.0) + dx;
        let y = i32::from(inicial.1) + dy;
        match rasgo {
            Rasgo::Nariz => {
                if (dx != 0 || dy != 0) && self.tipo_nariz() == Nariz::SinDibujo {
                    self.nariz = Nariz::Recta;
                }
                self.ajuste_nariz = acotar_nariz(x, y);
            }
            Rasgo::Ojo => self.desplazamiento_ojo = self.acotar_desplazamiento_ojo(x, y),
            Rasgo::Bigote | Rasgo::Barba => {
                let vello = self.vello_mut(rasgo);
                vello.ajuste = (x.clamp(-4, 4) as i8, y.clamp(-4, 4) as i8);
                vello.forma = vello.forma.max(1);
            }
        }
    }

    fn ancla_ojo(&self) -> (u16, u16) {
        let (ancho, alto, fila) = if self.es_tigre() {
            (ANCHO_TIGRE, ALTO_TIGRE, 2)
        } else if self.es_ogro() {
            (ANCHO_CABEZA, 7, 3)
        } else {
            (ANCHO_CABEZA, 7, 4)
        };
        (
            (7 * self.ancho / ancho).min(self.ancho.saturating_sub(2)),
            fila * self.alto / alto,
        )
    }

    fn acotar_desplazamiento_ojo(&self, x: i32, y: i32) -> (i16, i16) {
        let (base_x, base_y) = self.ancla_ojo();
        let max_x = self.ancho.saturating_sub(2) - base_x;
        let max_y = self.alto.saturating_sub(1) - base_y;
        (
            x.clamp(-i32::from(base_x), i32::from(max_x)) as i16,
            y.clamp(-i32::from(base_y), i32::from(max_y)) as i16,
        )
    }

    pub fn posicion_ojo(&self, ancho_lienzo: u16) -> Option<(u16, i16)> {
        if !self.tiene_rasgos_editables() {
            return None;
        }
        let (base_x, base_y) = self.ancla_ojo();
        let (dx, dy) = self.ajuste_de(Rasgo::Ojo);
        let x = (self.x + base_x.saturating_add_signed(dx)).min(ancho_lienzo.saturating_sub(2));
        let y = self.y + base_y.saturating_add_signed(dy) as i16;
        Some((x, y))
    }

    pub fn variar_vello(&mut self, rasgo: Rasgo, pasos: i32) {
        let formas: &[u8] = if rasgo == Rasgo::Bigote {
            &[0, 1, BIGOTE_SUPERIOR]
        } else {
            &[0, 1, 2, BARBA_FRONDOSA]
        };
        let vello = self.vello_mut(rasgo);
        // Los bigotes antiguos con forma 2 se dibujaban como la forma inferior.
        let indice = formas
            .iter()
            .position(|&forma| forma == vello.forma)
            .unwrap_or(1);
        vello.forma = formas[(indice as i32 + pasos).rem_euclid(formas.len() as i32) as usize];
    }

    fn vello_mut(&mut self, rasgo: Rasgo) -> &mut Vello {
        match rasgo {
            Rasgo::Bigote => &mut self.bigote,
            Rasgo::Barba => &mut self.barba,
            Rasgo::Nariz | Rasgo::Ojo => unreachable!(),
        }
    }

    pub fn forma_valida(&self) -> bool {
        self.arte_importado
            .as_ref()
            .map_or_else(|| self.indice_forma().is_some(), Arte::valido)
            && NARIZ_X.contains(&self.ajuste_nariz.0)
            && NARIZ_Y.contains(&self.ajuste_nariz.1)
            && self.desplazamiento_ojo.0.unsigned_abs() < MAX_LADO
            && self.desplazamiento_ojo.1.unsigned_abs() < MAX_LADO
            && [self.posicion_nariz, self.posicion_bigote]
                .into_iter()
                .all(|(x, y)| (-8..=8).contains(&x) && (-8..=8).contains(&y))
            && self.bigote.valido(BIGOTE_SUPERIOR)
            && self.barba.valido(BARBA_FRONDOSA)
    }

    pub fn medidas_forma(&self) -> (u16, u16) {
        if let Some(arte) = &self.arte_importado {
            return arte.medidas();
        }
        if let Some(arte) = &self.forma().arte {
            return arte.medidas();
        }
        let ancho = match self.pincel {
            Pincel::Busto if self.variante == BUSTO_ZAHRIM => ANCHO_BUSTO_ZAHRIM,
            Pincel::Busto => 18,
            Pincel::Cabeza if self.es_tigre() => ANCHO_TIGRE,
            Pincel::Cabeza => ANCHO_CABEZA,
            Pincel::Ojos => 2,
            Pincel::Pelo | Pincel::Sombrero => self
                .recorte_tocado()
                .map_or(ANCHO_PELO, |recorte| recorte.ancho),
        };
        (ancho, self.forma().glifos.len() as u16)
    }

    fn coordenadas_forma(&self, x: u16, y: u16) -> (usize, usize) {
        let (ancho, alto) = self.medidas_forma();
        (
            celda_original(x as i16, self.ancho, ancho) as usize,
            celda_original(y as i16, self.alto, alto) as usize,
        )
    }

    pub fn glifo(&self, x: u16, y: u16) -> Option<char> {
        let (x, y) = self.coordenadas_forma(x, y);
        self.glifo_de_forma(x, y)
    }

    fn glifo_de_forma(&self, x: usize, y: usize) -> Option<char> {
        if let Some(arte) = &self.arte_importado {
            return arte.filas.get(y)?.get(x).map(|&(glifo, _)| glifo);
        }
        let forma = self.forma();
        if y >= forma.glifos.len() {
            return None;
        }
        let glifo = forma.glifos[y].chars().nth(x)?;
        if self.admite_cofia() {
            if self.cofia {
                if Self::cubre_cofia(x, y) {
                    return Some(if y == 1 && matches!(x, 3 | 9) {
                        '▄'
                    } else {
                        '█'
                    });
                }
                if y == 3 {
                    return (6..10)
                        .contains(&x)
                        .then_some(if x == 8 { '▄' } else { '█' });
                }
                if self.variante == ROSTRO_MUJER && y == 6 {
                    return match x {
                        6 => Some('█'),
                        7..=9 => Some('▀'),
                        _ => None,
                    };
                }
                // La cofia reemplaza el contorno del cráneo hasta la frente.
                if y <= 2 || x < 3 {
                    return None;
                }
            }
        }
        (glifo != ' '
            || forma
                .arte
                .as_ref()
                .is_some_and(|arte| arte.filas[y][x].1.fondo.is_some()))
        .then_some(glifo)
    }

    fn cubre_cofia(x: usize, y: usize) -> bool {
        let tramo = match y {
            1 | 2 => 3..10,
            3..=6 => 3..6,
            _ => 0..0,
        };
        tramo.contains(&x)
    }

    pub fn color_base(&self) -> Rgb {
        self.color_personalizado
            .unwrap_or_else(|| self.color_base_original())
    }

    fn color_base_original(&self) -> Rgb {
        if self.variante == u8::MAX
            && let Some(color) = self
                .arte_importado
                .as_ref()
                .or(self.forma().arte.as_ref())
                .and_then(|arte| {
                    arte.filas.iter().flatten().find_map(|&(c, estilo)| {
                        (c != ' ' && estilo.frente != Rgb::NEGRO).then_some(estilo.frente)
                    })
                })
        {
            return color;
        }
        match (self.pincel, self.color) {
            (Pincel::Busto, _) if self.variante == BUSTO_BANDA_ROJA => Rgb(91, 95, 151),
            (Pincel::Busto, _) if self.variante == BUSTO_CAPA_AZUL => Rgb(53, 68, 119),
            (Pincel::Sombrero, _) if self.variante == SOMBRERO_CAPUCHA_AZUL => Rgb(53, 68, 119),
            (Pincel::Busto, _) if self.variante == BUSTO_MANTO_MARFIL => Rgb(237, 224, 192),
            (Pincel::Busto, _) if self.variante == BUSTO_CUELLO_ALTO => Rgb(54, 108, 132),
            (Pincel::Busto, _) if self.variante == BUSTO_ARMADURA_LAMINAR => Rgb(116, 112, 112),
            (Pincel::Busto, _) if self.variante == BUSTO_CORAZA_ESCAMAS => Rgb(133, 151, 155),
            (Pincel::Busto, _) if self.variante == BUSTO_MANTO_ROJO => Rgb(151, 43, 34),
            (Pincel::Busto, _) if self.variante == BUSTO_OGRO => Rgb(84, 66, 49),
            (Pincel::Cabeza, _) if self.variante == ROSTRO_OGRO_GRIS => Rgb(136, 143, 118),
            (Pincel::Cabeza, _) if self.variante == ROSTRO_OGRO_ROJIZO => Rgb(176, 112, 75),
            (Pincel::Pelo, _) if self.variante == PELO_MELENA_OGRO => Rgb(71, 61, 60),
            (Pincel::Sombrero, _) if self.variante == SOMBRERO_CASCO_TURBANTE => Rgb(221, 209, 176),
            (Pincel::Sombrero, _) if self.variante == SOMBRERO_CASCO_CONICO => Rgb(91, 98, 109),
            (Pincel::Sombrero, _) if self.variante == SOMBRERO_PENACHO_BLANCO => Rgb(111, 129, 137),
            (Pincel::Sombrero, _) if self.variante == SOMBRERO_CASCO_LAMINAR => Rgb(116, 112, 112),
            (Pincel::Sombrero, _) if self.variante == SOMBRERO_CASCO_CRESTA => Rgb(146, 172, 181),
            (Pincel::Sombrero, _) if self.variante == SOMBRERO_PUNTIAGUDO => Rgb(244, 199, 57),
            (Pincel::Sombrero, _) if self.variante == SOMBRERO_CASCO_ALADO => Rgb(66, 67, 66),
            (Pincel::Pelo, _) if self.variante == PELO_BARBA_GRIS => Rgb(138, 133, 121),
            (Pincel::Pelo, _) if self.variante == PELO_CRESTA_COBRIZA => Rgb(205, 150, 102),
            (Pincel::Pelo, _) if self.variante == PELO_BARBA_COBRIZA => Rgb(184, 110, 71),
            (Pincel::Sombrero, _) if self.variante == SOMBRERO_CAPUCHA_MARFIL => Rgb(237, 224, 192),
            (Pincel::Pelo, _) if self.variante == PELO_ONDAS_DORADAS => Rgb(213, 151, 66),
            (Pincel::Pelo, _) if self.variante == PELO_COLETA_RUBIA => Rgb(250, 235, 183),
            (Pincel::Sombrero, _) if self.variante == SOMBRERO_ARO_ABIERTO => Rgb(239, 188, 61),
            (Pincel::Busto, _) if self.variante == BUSTO_ROSA => Rgb(213, 46, 99),
            (Pincel::Pelo, _) if self.variante == PELO_TRENZAS => Rgb(20, 15, 28),
            (Pincel::Sombrero, _) if self.variante == SOMBRERO_AROS => Rgb(238, 180, 43),
            (Pincel::Busto, _) if self.variante == BUSTO_AZUL => Rgb(20, 47, 93),
            (Pincel::Sombrero, _) if self.variante == SOMBRERO_AZUL => Rgb(20, 47, 93),
            (Pincel::Pelo, _) if self.variante == PELO_MECHONES => Rgb(24, 23, 32),
            (Pincel::Busto, false) if self.variante == BUSTO_PIEL => Rgb(97, 57, 41),
            (Pincel::Busto, true) if self.variante == BUSTO_PIEL => Rgb(67, 59, 73),
            (Pincel::Pelo, false) if self.variante == PELO_RECOGIDO => Rgb(104, 61, 43),
            (Pincel::Pelo, true) if self.variante == PELO_RECOGIDO => Rgb(63, 49, 49),
            (Pincel::Sombrero, false) if self.variante == SOMBRERO_PENACHO => Rgb(172, 37, 51),
            (Pincel::Sombrero, true) if self.variante == SOMBRERO_PENACHO => Rgb(112, 55, 133),
            (Pincel::Busto, false) if self.variante == BUSTO_ZAHRIM => Rgb(157, 45, 44),
            (Pincel::Busto, true) if self.variante == BUSTO_ZAHRIM => Rgb(108, 59, 96),
            (Pincel::Busto, false) if self.variante == BUSTO_MUJER => Rgb(48, 110, 115),
            (Pincel::Busto, false) => Rgb(50, 82, 132),
            (Pincel::Busto, true) => Rgb(103, 64, 76),
            (Pincel::Cabeza, false) if self.es_tigre() => Rgb(200, 153, 59),
            (Pincel::Cabeza, true) if self.es_tigre() => Rgb(179, 162, 132),
            (Pincel::Cabeza, false) => Rgb(187, 128, 97),
            (Pincel::Cabeza, true) => Rgb(146, 91, 66),
            (Pincel::Ojos, false) => Rgb(90, 217, 223),
            (Pincel::Ojos, true) => Rgb(224, 190, 107),
            (Pincel::Pelo, false) if self.es_pelo_de_mujer() => Rgb(37, 31, 37),
            (Pincel::Sombrero, false) if self.variante == SOMBRERO_TURBANTE => Rgb(233, 229, 218),
            (Pincel::Pelo | Pincel::Sombrero, false) => Rgb(217, 173, 77),
            (Pincel::Pelo | Pincel::Sombrero, true) => Rgb(163, 141, 120),
        }
    }

    pub fn color_del_cuello(&self) -> Rgb {
        self.color_cuello
            .unwrap_or_else(|| self.color_cuello_original())
    }

    fn color_cuello_original(&self) -> Rgb {
        if self.pincel == Pincel::Busto && self.variante == BUSTO_ZAHRIM {
            Rgb(200, 153, 59)
        } else if self.pincel == Pincel::Busto && self.variante == BUSTO_ROSA {
            Rgb(183, 101, 55)
        } else if self.pincel == Pincel::Busto && self.variante == BUSTO_OGRO {
            Rgb(136, 143, 118)
        } else if self.color {
            Rgb(146, 91, 66)
        } else {
            Rgb(187, 128, 97)
        }
    }

    fn teñir_ansi(&self, estilo: Estilo) -> Estilo {
        if self.color_personalizado.is_none() && self.color_cuello.is_none() {
            return estilo;
        }
        let ajuste = |color: Rgb, original: Rgb, nuevo: Rgb| {
            let canal = |c: u8, a: u8, b: u8| {
                (i16::from(c) + i16::from(b) - i16::from(a)).clamp(0, 255) as u8
            };
            Rgb(
                canal(color.0, original.0, nuevo.0),
                canal(color.1, original.1, nuevo.1),
                canal(color.2, original.2, nuevo.2),
            )
        };
        let color = |color| {
            if color == Rgb::NEGRO {
                color
            } else if self.pincel == Pincel::Busto && color == self.color_cuello_original() {
                self.color_del_cuello()
            } else if let Some(nuevo) = self.color_personalizado {
                ajuste(color, self.color_base_original(), nuevo)
            } else {
                color
            }
        };
        Estilo::nuevo(color(estilo.frente), estilo.fondo.map(color))
    }

    pub fn dibujar(&self, lienzo: &mut Lienzo) {
        self.dibujar_forma(lienzo);
        if self.tiene_rasgos_editables() {
            self.dibujar_barba(lienzo);
            self.dibujar_bigote(lienzo);
            self.dibujar_nariz(lienzo, self.color_base());
            self.dibujar_ojo(lienzo);
        }
    }

    fn dibujar_forma(&self, lienzo: &mut Lienzo) {
        let base = self.color_base();
        let piel = self.color_del_cuello();
        let acento_ropa = base.complemento().luz(15);
        let arte = self.arte_importado.as_ref().or(self.forma().arte.as_ref());
        for y in 0..self.alto {
            for x in 0..self.ancho {
                let (columna, fila) = self.coordenadas_forma(x, y);
                let Some(glifo) = self.glifo_de_forma(columna, fila) else {
                    continue;
                };
                let tonos = self
                    .forma()
                    .tonos
                    .get(fila)
                    .map(Vec::as_slice)
                    .unwrap_or_default();
                let frente = tonos.get(columna * 2).copied().unwrap_or(b' ');
                let fondo = tonos.get(columna * 2 + 1).copied().unwrap_or(b' ');
                let cofia = self.admite_cofia() && self.cofia && Self::cubre_cofia(columna, fila);
                let cuello_de_malla = self.pincel == Pincel::Busto
                    && self.variante == BUSTO_MALLA
                    && matches!((frente, fondo), (b'9', b'7') | (b'1', b'8'));
                if cofia || cuello_de_malla {
                    let (glifo, fondo) = if cofia && glifo == '▄' {
                        ('▄', None)
                    } else {
                        (
                            if (self.x + x) % 2 == 0 { '▀' } else { '▄' },
                            Some(MALLA_OSCURA),
                        )
                    };
                    lienzo.poner(
                        self.x + x,
                        self.y + y as i16,
                        Celda {
                            glifo,
                            estilo: Estilo::nuevo(MALLA_GRIS, fondo),
                        },
                    );
                    continue;
                }
                let mut estilo = match (self.pincel, glifo) {
                    (Pincel::Cabeza, _) if self.admite_cofia() && self.cofia && fila == 3 => {
                        Estilo::nuevo(base, (columna == 8).then(|| base.sombra(28)))
                    }
                    _ if let Some(arte) = arte => {
                        let (_, estilo) = arte.filas[fila][columna];
                        self.teñir_ansi(estilo)
                    }
                    (Pincel::Ojos, '█') => Estilo::nuevo(Rgb::NEGRO, Some(Rgb::NEGRO)),
                    (Pincel::Ojos, _) => Estilo::nuevo(base, Some(Rgb::NEGRO)),
                    (Pincel::Cabeza, _) if self.variante == ROSTRO_ZAHRIM => {
                        Self::estilo_zahrim(frente, fondo, base, base)
                    }
                    (Pincel::Busto, _) if self.variante == BUSTO_ZAHRIM => {
                        Self::estilo_zahrim(frente, fondo, base, piel)
                    }
                    (Pincel::Cabeza, _) if self.es_tigre() => {
                        let tono = match frente {
                            b'1' => Rgb(19, 18, 19),
                            b'5' => base.mezclar(Rgb(159, 45, 44), 90),
                            b'7' => base,
                            b'8' => Rgb(170, 171, 166),
                            b'0' => Rgb(235, 233, 220),
                            b'd' => base.mezclar(Rgb(218, 83, 71), 87),
                            _ => base,
                        };
                        Estilo::nuevo(tono, None)
                    }
                    _ => {
                        if self.pincel == Pincel::Cabeza && frente == b' ' {
                            let piel = if columna <= 3 {
                                base.sombra(28)
                            } else if fila <= 2 && columna >= 6 {
                                base.luz(12)
                            } else {
                                base
                            };
                            Estilo::nuevo(piel, None)
                        } else {
                            self.estilo_referencia(frente, fondo, base, piel, acento_ropa, glifo)
                        }
                    }
                };
                let x = self.x + x;
                let y = self.y + y as i16;
                let mandibula =
                    self.pincel == Pincel::Cabeza && self.variante == ROSTRO_MUJER && fila == 6;
                let sombra_del_cuello =
                    self.pincel == Pincel::Busto && self.variante == BUSTO_MUJER && fila == 1;
                if (mandibula || sombra_del_cuello) && matches!(glifo, '▀' | '▄') {
                    estilo.fondo = lienzo.fondo_medio_bloque(x, y, glifo);
                }
                let referencia = |color| {
                    if self.pincel == Pincel::Busto
                        && color == self.color_del_cuello()
                        && self.colores_terminal[1].is_some()
                    {
                        self.colores_terminal[1]
                    } else if color == base {
                        self.colores_terminal[0]
                    } else {
                        None
                    }
                };
                estilo.terminal_frente = referencia(estilo.frente).or(estilo.terminal_frente);
                estilo.terminal_fondo = estilo.fondo.and_then(referencia).or(estilo.terminal_fondo);
                if self.arte_importado.is_some() && glifo == ' ' && estilo.fondo.is_none() {
                    lienzo.marcar_celda_editable(x, y, estilo);
                } else {
                    lienzo.poner(x, y, Celda { glifo, estilo });
                }
            }
        }
    }

    fn dibujar_ojo(&self, lienzo: &mut Lienzo) {
        let Some((x, y)) = self.posicion_ojo(lienzo.ancho()) else {
            return;
        };
        let negro = Some(Rgb::NEGRO);
        // El bloque negro representa la celda vacía del ojo en el exportador.
        if lienzo.ancho() >= 2 {
            lienzo.poner(
                x,
                y,
                Celda {
                    glifo: '█',
                    estilo: Estilo::nuevo(Rgb::NEGRO, negro),
                },
            );
        }
        lienzo.poner(
            x + u16::from(lienzo.ancho() >= 2),
            y,
            Celda {
                glifo: self.glifo_pupila(),
                estilo: Estilo {
                    terminal_frente: self.colores_terminal[1],
                    ..Estilo::nuevo(self.color_de_pupila(), negro)
                },
            },
        );
    }

    fn patron_bigote((x, y): (i8, i8)) -> (char, u16) {
        let punta = match (x, y) {
            (_, -4..=-3) => '🬲',
            (_, -2) => '🬱',
            (_, -1) => '▄',
            (_, 2..=4) => '🭥',
            (_, 1) => '▖',
            (-1, _) => '🭇',
            _ => '🭈',
        };
        // Los primeros dos pasos afinan o rellenan la misma celda de la punta.
        let extension = match x {
            -4 => 3,
            -3 => 2,
            -2 | -1 => 1,
            _ => 0,
        };
        (punta, extension)
    }

    pub fn color_de_bigote(&self) -> Rgb {
        self.color_bigote.unwrap_or(Rgb(63, 42, 32))
    }

    pub fn color_de_barba(&self) -> Rgb {
        self.color_barba.unwrap_or(Rgb(63, 42, 32))
    }

    fn dibujar_bigote(&self, lienzo: &mut Lienzo) {
        if self.bigote.forma == 0 {
            return;
        }
        let (ancho_cabeza, alto_cabeza, frente, boca) = self.ancla_rostro();
        let (mut punta, extension) = Self::patron_bigote(self.bigote.ajuste);
        let superior = self.bigote.forma == BIGOTE_SUPERIOR;
        let cuerpo = if superior {
            let (largo, curva) = self.bigote.ajuste;
            punta = match curva {
                -4..=-2 => '▛',
                -1 => '▘',
                1 => '▌',
                2..=4 => '▙',
                _ if largo == -1 => '▝',
                _ => '▀',
            };
            '▀'
        } else {
            '▄'
        };
        let ancho = i32::from(extension) + 1;
        let (dx, dy) = self.desplazamiento_rasgo(Rasgo::Bigote);
        let fin_x = i32::from(self.x + (frente * self.ancho / ancho_cabeza).max(1)) + i32::from(dx);
        let y = i32::from(self.y + (boca * self.alto / alto_cabeza) as i16) + i32::from(dy);
        let Ok(y) = i16::try_from(y) else { return };
        for i in 0..ancho {
            let Ok(x) = u16::try_from(fin_x - ancho + i) else {
                continue;
            };
            let glifo = if i == 0 && extension != 0 {
                punta
            } else {
                cuerpo
            };
            lienzo.poner(
                x,
                y,
                Celda {
                    glifo,
                    estilo: Estilo {
                        terminal_frente: self.colores_terminal[2],
                        ..Estilo::nuevo(
                            self.color_de_bigote(),
                            if glifo == '▀' {
                                lienzo.fondo_medio_bloque(x, y, glifo)
                            } else {
                                lienzo.color_debajo(x, y)
                            },
                        )
                    },
                },
            );
        }
    }

    fn ancla_rostro(&self) -> (u16, u16, u16, u16) {
        if self.es_tigre() {
            (ANCHO_TIGRE, ALTO_TIGRE, 12, 3)
        } else if self.es_ogro() {
            (ANCHO_CABEZA, 7, 11, 3)
        } else {
            (ANCHO_CABEZA, 7, 10, 5)
        }
    }

    fn dibujar_barba(&self, lienzo: &mut Lienzo) {
        let vello = self.barba;
        if vello.forma == 0 {
            return;
        }
        let (ancho_cabeza, alto_cabeza, frente, boca) = self.ancla_rostro();
        let frondosa = vello.forma == BARBA_FRONDOSA;
        let (ancho_base, alto) = match vello.forma {
            1 => (4, 2),
            BARBA_FRONDOSA => (5, 3),
            _ => (3, 3),
        };
        let fila = boca + 1;
        let medida = |base: u8, lado: u16, nativo: u16, ajuste: i8| {
            (u16::from(base) * lado / nativo)
                .saturating_add_signed(i16::from(ajuste))
                .max(1)
        };
        let ancho = medida(ancho_base, self.ancho, ancho_cabeza, vello.ajuste.0);
        let alto = medida(alto, self.alto, alto_cabeza, vello.ajuste.1);
        let frente = self.x + (frente * self.ancho / ancho_cabeza).max(1);
        let inicio_y = self.y + (fila * self.alto / alto_cabeza) as i16;
        let (inicio_x, limite_x) = if frondosa {
            let base = medida(ancho_base, self.ancho, ancho_cabeza, 0);
            let inicio = (frente + 1).saturating_sub(base);
            (inicio, inicio + ancho)
        } else {
            (frente.saturating_sub(ancho), frente)
        };
        let color = self.color_de_barba();
        for dy in 0..alto {
            let margen = if vello.forma == 2 {
                dy * ancho.saturating_sub(1) / alto
            } else {
                0
            };
            for x in inicio_x + margen..limite_x {
                let glifo = match vello.forma {
                    1 => '▓',
                    BARBA_FRONDOSA if x + 1 == limite_x && dy == 0 => '▄',
                    BARBA_FRONDOSA if x + 1 == limite_x && dy + 1 == alto => '▘',
                    BARBA_FRONDOSA if dy + 1 == alto => '▓',
                    _ => '█',
                };
                let luz = if (x + dy) % 2 == 0 { 12 } else { 0 };
                let y = inicio_y + dy as i16;
                let fondo = if glifo == '█' {
                    None
                } else {
                    lienzo.color_debajo(x, y)
                };
                lienzo.poner(
                    x,
                    y,
                    Celda {
                        glifo,
                        estilo: Estilo {
                            terminal_frente: (luz == 0)
                                .then_some(self.colores_terminal[3])
                                .flatten(),
                            ..Estilo::nuevo(color.luz(luz), fondo)
                        },
                    },
                );
            }
        }
    }

    fn estilo_zahrim(frente: u8, fondo: u8, ropa: Rgb, piel: Rgb) -> Estilo {
        let color = |codigo| match codigo {
            b'1' => Rgb(19, 18, 19),
            b'2' => Rgb(43, 70, 111),
            b'4' | b'5' => ropa.sombra(32),
            b'6' => piel,
            b'7' => piel.mezclar(Rgb(170, 171, 166), 60),
            b'8' => Rgb(170, 171, 166),
            b'f' => piel.luz(40),
            b'g' => Rgb(235, 233, 220),
            _ => ropa,
        };
        Estilo::nuevo(color(frente), (fondo != b'8').then(|| color(fondo)))
    }

    fn estilo_referencia(
        &self,
        frente: u8,
        fondo: u8,
        base: Rgb,
        piel: Rgb,
        acento: Rgb,
        glifo: char,
    ) -> Estilo {
        if self.es_ogro()
            || matches!(
                (self.pincel, self.variante),
                (Pincel::Busto, BUSTO_OGRO) | (Pincel::Pelo, PELO_MELENA_OGRO)
            )
        {
            let color = |rol| match rol {
                b'1' => base.sombra(77),
                b'4' => base.luz(27),
                b'5' => base.sombra(34),
                b'6' if self.pincel == Pincel::Busto => Rgb(113, 107, 91),
                b'6' => Rgb(230, 217, 175),
                b'7' if self.pincel == Pincel::Busto => piel,
                b'7' => Rgb(176, 152, 112),
                _ => base,
            };
            return Estilo::nuevo(
                color(frente),
                (!matches!(fondo, b' ' | b'8')).then(|| color(fondo)),
            );
        }
        if self.pincel == Pincel::Sombrero && self.variante == SOMBRERO_PENACHO_BLANCO {
            let color = |rol| match rol {
                b'4' => base.luz(54),
                b'5' => base.sombra(52),
                b'6' => Rgb(241, 241, 232),
                b'7' => Rgb(174, 183, 180),
                _ => base,
            };
            return Estilo::nuevo(
                color(frente),
                (!matches!(fondo, b' ' | b'8')).then(|| color(fondo)),
            );
        }
        if self.pincel == Pincel::Sombrero && self.variante == SOMBRERO_CASCO_CONICO {
            let color = |rol| match rol {
                b'4' => base.luz(34),
                b'5' => base.sombra(39),
                b'6' => Rgb(226, 226, 221),
                b'7' => Rgb(149, 162, 172),
                _ => base,
            };
            return Estilo::nuevo(
                color(frente),
                (!matches!(fondo, b' ' | b'8')).then(|| color(fondo)),
            );
        }
        if matches!(
            (self.pincel, self.variante),
            (Pincel::Busto, BUSTO_MANTO_ROJO) | (Pincel::Sombrero, SOMBRERO_CASCO_TURBANTE)
        ) {
            let color = |rol| match rol {
                b'1' => Rgb(38, 43, 50),
                b'4' => base.luz(24),
                b'5' => base.sombra(35),
                b'6' => Rgb(80, 91, 103),
                b'7' => Rgb(158, 119, 62),
                _ => base,
            };
            return Estilo::nuevo(
                color(frente),
                (!matches!(fondo, b' ' | b'8')).then(|| color(fondo)),
            );
        }
        if matches!(
            (self.pincel, self.variante),
            (Pincel::Busto, BUSTO_CORAZA_ESCAMAS) | (Pincel::Sombrero, SOMBRERO_CASCO_CRESTA)
        ) {
            let color = |rol| match rol {
                b'1' => base.sombra(69),
                b'4' => base.luz(52),
                b'5' => base.sombra(44),
                b'6' if self.pincel == Pincel::Sombrero => Rgb(155, 83, 54),
                b'6' => Rgb(142, 52, 48),
                b'7' if self.pincel == Pincel::Sombrero => Rgb(198, 130, 86),
                b'7' => Rgb(133, 102, 58),
                _ => base,
            };
            return Estilo::nuevo(
                color(frente),
                (!matches!(fondo, b' ' | b'8')).then(|| color(fondo)),
            );
        }
        if matches!(
            (self.pincel, self.variante),
            (Pincel::Busto, BUSTO_ARMADURA_LAMINAR) | (Pincel::Sombrero, SOMBRERO_CASCO_LAMINAR)
        ) {
            let color = |rol| match rol {
                b'1' => base.sombra(71),
                b'4' => base.luz(31),
                b'5' => base.sombra(38),
                b'6' => Rgb(111, 45, 37),
                b'7' => Rgb(173, 125, 64),
                _ => base,
            };
            return Estilo::nuevo(
                color(frente),
                (!matches!(fondo, b' ' | b'8')).then(|| color(fondo)),
            );
        }
        if self.pincel == Pincel::Pelo
            && matches!(self.variante, PELO_CRESTA_COBRIZA | PELO_BARBA_COBRIZA)
        {
            let color = |rol| match rol {
                b'1' => base.sombra(61),
                b'4' => base.mezclar(Rgb(250, 225, 188), 45),
                b'5' => base.sombra(29),
                b'6' => Rgb(112, 71, 39),
                b'7' => Rgb(191, 151, 81),
                _ => base,
            };
            return Estilo::nuevo(
                color(frente),
                (!matches!(fondo, b' ' | b'8')).then(|| color(fondo)),
            );
        }
        if matches!(
            (self.pincel, self.variante),
            (Pincel::Sombrero, SOMBRERO_CASCO_ALADO) | (Pincel::Pelo, PELO_BARBA_GRIS)
        ) {
            let color = |rol| match rol {
                b'1' => base.sombra(70),
                b'4' => base.luz(22),
                b'5' => base.sombra(37),
                b'7' => Rgb(156, 120, 63),
                _ => base,
            };
            return Estilo::nuevo(
                color(frente),
                (!matches!(fondo, b' ' | b'8')).then(|| color(fondo)),
            );
        }
        if matches!(
            (self.pincel, self.variante),
            (Pincel::Busto, BUSTO_CUELLO_ALTO) | (Pincel::Sombrero, SOMBRERO_PUNTIAGUDO)
        ) {
            let color = |rol| match rol {
                b'1' => base.sombra(68),
                b'4' => base.luz(28),
                b'5' => base.sombra(31),
                b'7' => base.mezclar(Rgb(179, 88, 24), 60),
                _ => base,
            };
            return Estilo::nuevo(
                color(frente),
                (!matches!(fondo, b' ' | b'8')).then(|| color(fondo)),
            );
        }
        if matches!(
            (self.pincel, self.variante),
            (Pincel::Busto, BUSTO_MANTO_MARFIL)
                | (Pincel::Sombrero, SOMBRERO_CAPUCHA_MARFIL)
                | (Pincel::Pelo, PELO_ONDAS_DORADAS)
        ) {
            let color = |rol| match rol {
                b'4' => base.luz(37),
                b'5' => base.mezclar(Rgb(114, 76, 49), 46),
                b'6' if self.pincel == Pincel::Busto => Rgb(114, 36, 32),
                b'6' => base.sombra(18),
                b'7' if self.pincel == Pincel::Busto => Rgb(190, 53, 36),
                b'7' => Rgb(128, 80, 42),
                _ => base,
            };
            return Estilo::nuevo(
                color(frente),
                (!matches!(fondo, b' ' | b'8')).then(|| color(fondo)),
            );
        }
        if matches!(
            (self.pincel, self.variante),
            (Pincel::Busto, BUSTO_CAPA_AZUL) | (Pincel::Sombrero, SOMBRERO_CAPUCHA_AZUL)
        ) {
            let color = |rol| match rol {
                b'1' => base.sombra(73),
                b'4' => base.luz(19),
                b'5' => base.sombra(35),
                b'6' => Rgb(219, 203, 157),
                b'7' => Rgb(151, 124, 73),
                _ => base,
            };
            return Estilo::nuevo(color(frente), (fondo != b' ').then(|| color(fondo)));
        }
        if matches!(
            (self.pincel, self.variante),
            (Pincel::Busto, BUSTO_BANDA_ROJA)
                | (Pincel::Pelo, PELO_COLETA_RUBIA)
                | (Pincel::Sombrero, SOMBRERO_ARO_ABIERTO)
        ) {
            let color = |rol| match rol {
                b'1' => base.sombra(66),
                b'5' => Rgb(68, 39, 30),
                b'7' if self.pincel == Pincel::Busto => Rgb(239, 188, 61),
                b'8' => base.sombra(31),
                b'e' => piel,
                b'f' => Rgb(197, 58, 44),
                _ => base,
            };
            return Estilo::nuevo(
                color(frente),
                (!matches!(fondo, b' ' | b'8')).then(|| color(fondo)),
            );
        }
        if matches!(
            (self.pincel, self.variante),
            (Pincel::Busto, BUSTO_ROSA)
                | (Pincel::Pelo, PELO_TRENZAS)
                | (Pincel::Sombrero, SOMBRERO_AROS)
        ) {
            let color = |rol| match rol {
                b'9' => base.mezclar(Rgb(82, 80, 151), 62),
                b'7' if self.pincel != Pincel::Sombrero => Rgb(238, 180, 43),
                b'd' => Rgb(82, 124, 43),
                b'5' => base.mezclar(Rgb(109, 12, 20), 73),
                b'e' => piel,
                b'4' => piel.sombra(27),
                _ => base,
            };
            return Estilo::nuevo(
                color(frente),
                (!matches!(fondo, b' ' | b'8')).then(|| color(fondo)),
            );
        }
        if matches!(
            (self.pincel, self.variante),
            (Pincel::Busto, BUSTO_AZUL)
                | (Pincel::Pelo, PELO_MECHONES)
                | (Pincel::Sombrero, SOMBRERO_AZUL)
        ) {
            let color = |rol| match rol {
                b'1' if self.pincel != Pincel::Pelo => Rgb(22, 21, 29),
                b'5' => Rgb(137, 34, 42),
                b'7' => Rgb(202, 151, 54),
                b'8' => Rgb(157, 157, 185),
                b'9' if self.pincel == Pincel::Busto => Rgb(90, 106, 138),
                b'9' => base.sombra(37),
                _ => base,
            };
            return Estilo::nuevo(
                color(frente),
                (!matches!(fondo, b' ' | b'8')).then(|| color(fondo)),
            );
        }
        if matches!(
            (self.pincel, self.variante),
            (Pincel::Busto, BUSTO_PIEL)
                | (Pincel::Pelo, PELO_RECOGIDO)
                | (Pincel::Sombrero, SOMBRERO_PENACHO)
        ) {
            let color = |rol| match rol {
                b'1' => base.sombra(47),
                b'5' if self.pincel == Pincel::Busto => Rgb(121, 35, 45),
                b'5' if self.pincel == Pincel::Sombrero => base.sombra(33),
                b'6' if self.pincel == Pincel::Busto => piel,
                b'7' => Rgb(207, 156, 48),
                b'8' => Rgb(128, 130, 133),
                b'f' => base.luz(15),
                b'g' if self.pincel == Pincel::Sombrero => Rgb(209, 211, 212),
                b'g' => Rgb(220, 196, 157),
                _ => base,
            };
            return Estilo::nuevo(
                color(frente),
                (!matches!(fondo, b' ' | b'8')).then(|| color(fondo)),
            );
        }
        if self.es_pelo_de_mujer() && frente == b'1' {
            let luz = match glifo {
                '░' => 10,
                '▒' => 16,
                '▓' => 20,
                _ => 14,
            };
            let fondo = match fondo {
                b'1' => Some(base.sombra(11)),
                b'5' => Some(base),
                _ => None,
            };
            return Estilo::nuevo(base.luz(luz), fondo);
        }
        if self.pincel == Pincel::Busto
            && self.variante == BUSTO_MUJER
            && !matches!(frente, b'e' | b'j')
        {
            let tonalidad = |rol| match rol {
                b'1' => base.sombra(70),
                b'2' => base.sombra(35),
                b'3' => base.luz(15),
                b'5' => base.sombra(46),
                _ => base,
            };
            return Estilo::nuevo(tonalidad(frente), (fondo != b'8').then(|| tonalidad(fondo)));
        }
        if self.pincel == Pincel::Sombrero && self.variante == SOMBRERO_TURBANTE {
            let tono = match frente {
                b'1' => Rgb(25, 24, 27),
                b'6' => base.mezclar(Rgb(124, 78, 111), 77),
                b'9' => base.sombra(57),
                b'8' => base.sombra(30),
                _ => base,
            };
            return Estilo::nuevo(tono, None);
        }
        let tono = match (self.pincel, frente) {
            (_, b'0' | b'1') => Rgb(25, 24, 27),
            (_, b'9') => Rgb(93, 90, 94),
            (_, b'8') => Rgb(167, 163, 161),
            (Pincel::Busto, b'7') => acento,
            (Pincel::Busto, b'e') => piel,
            (Pincel::Busto, b'j') => piel.sombra(38),
            (Pincel::Busto, b'g') => Rgb(185, 186, 182),
            (Pincel::Busto, b'd') => base.mezclar(Rgb(147, 88, 56), 75),
            (Pincel::Cabeza, b'6') => base.sombra(29),
            (Pincel::Pelo | Pincel::Sombrero, b'7') => base.sombra(30),
            (Pincel::Sombrero, b'g') if self.variante == SOMBRERO_CORONA => base.luz(75),
            (Pincel::Pelo, b'g') => base,
            _ => base,
        };
        let fondo = match (self.pincel, fondo) {
            (Pincel::Busto, b'7') => Some(Rgb(138, 122, 86)),
            (Pincel::Busto, b'9') => Some(Rgb(72, 75, 79)),
            (Pincel::Busto, b'h') => Some(base),
            (Pincel::Busto, b'5') => Some(piel.sombra(38)),
            (Pincel::Busto, b'6') => Some(piel.mezclar(Rgb(91, 48, 68), 48)),
            (Pincel::Cabeza, b'5') => Some(base.sombra(40)),
            (Pincel::Cabeza, b'6') => Some(base.mezclar(Rgb(90, 45, 67), 51)),
            (Pincel::Pelo, b'6') => Some(base.sombra(37)),
            _ => None,
        };
        Estilo::nuevo(tono, fondo)
    }

    fn dibujar_nariz(&self, lienzo: &mut Lienzo, piel: Rgb) {
        let Some(coordenada) = self.coordenada_nariz() else {
            return;
        };
        let (ancho, alto, columna, fila) = self.ancla_rostro();
        let fila = fila - u16::from(coordenada.1 < 0);
        let (dx, dy) = self.desplazamiento_rasgo(Rasgo::Nariz);
        let inicio_x = i32::from(self.x + columna * self.ancho / ancho) + i32::from(dx);
        let y = i32::from(self.y + (fila * self.alto / alto) as i16) + i32::from(dy);
        let Ok(y) = i16::try_from(y) else { return };
        let frente = if self.es_tigre() {
            Rgb(54, 35, 32)
        } else {
            piel
        };
        for (i, glifo) in patron_nariz(coordenada).chars().enumerate() {
            let Ok(x) = u16::try_from(inicio_x + i as i32) else {
                continue;
            };
            lienzo.poner(
                x,
                y,
                Celda {
                    glifo,
                    estilo: Estilo {
                        terminal_frente: (!self.es_tigre())
                            .then_some(self.colores_terminal[0])
                            .flatten(),
                        ..Estilo::nuevo(frente, lienzo.color_debajo(x, y))
                    },
                },
            );
        }
    }
}

fn nariz_por_defecto(nariz: &Nariz) -> bool {
    *nariz == Nariz::PorDefecto
}

fn sin_cofia(cofia: &bool) -> bool {
    !*cofia
}

fn leer_variante<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u8, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum VarianteGuardada {
        Indice(u8),
        Anterior(bool),
    }
    Ok(match VarianteGuardada::deserialize(deserializer)? {
        VarianteGuardada::Indice(indice) => indice,
        VarianteGuardada::Anterior(alternativa) => u8::from(alternativa),
    })
}

fn sin_ajuste(ajuste: &(i8, i8)) -> bool {
    *ajuste == (0, 0)
}

fn sin_desplazamiento_ojo(desplazamiento: &(i16, i16)) -> bool {
    *desplazamiento == (0, 0)
}

fn es_pupila_chica(pupila: &Pupila) -> bool {
    *pupila == Pupila::Chica
}
