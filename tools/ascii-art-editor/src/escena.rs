use crate::color::{Estilo, Rgb};
use crate::retrato::{PiezaRetrato, Pincel};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::Path;

const VERSION: u16 = 11;
pub const MIN_ANCHO: u16 = 7;
pub const MIN_ALTO: u16 = 7;
pub const MAX_LADO: u16 = 200;
pub const MAX_OBJETOS: usize = 128;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Techo {
    Plano,
    DosAguas,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Material {
    Tejas,
    Paja,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Ventanas {
    Chicas,
    Grandes,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct Tinta {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub terminal_frente: Option<crate::color::ColorTerminal>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub terminal_fondo: Option<crate::color::ColorTerminal>,
    pub frente: Option<Rgb>,
    pub fondo: Option<Rgb>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub sin_fondo: bool,
}

impl Tinta {
    fn aplicar(self, estilo: &mut Estilo) {
        if let Some(frente) = self.frente {
            estilo.frente = frente;
            estilo.terminal_frente = self.terminal_frente;
        }
        if self.sin_fondo {
            estilo.fondo = None;
            estilo.terminal_fondo = None;
        } else if let Some(fondo) = self.fondo {
            estilo.fondo = Some(fondo);
            estilo.terminal_fondo = self.terminal_fondo;
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct GlifoLienzo {
    glifo: char,
    tinta: Tinta,
}

pub type Retoques = BTreeMap<(i16, i16), Tinta>;
pub type Caracteres = BTreeMap<(i16, i16), char>;
pub type Sombras = BTreeMap<(i16, i16), u8>;

pub fn caracter_editable(glifo: char) -> bool {
    glifo == ' '
        || !glifo.is_whitespace() && unicode_width::UnicodeWidthChar::width(glifo) == Some(1)
}

pub fn celda_original(posicion: i16, medida: u16, original: u16) -> i16 {
    ((2 * i32::from(posicion) + 1) * i32::from(original)).div_euclid(2 * i32::from(medida)) as i16
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Casa {
    pub x: u16,
    pub y: u16,
    pub ancho: u16,
    pub alto: u16,
    pub techo: Techo,
    pub material: Material,
    pub ventanas: Ventanas,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    retoques: Retoques,
    #[serde(default, skip_serializing_if = "Caracteres::is_empty")]
    caracteres: Caracteres,
    #[serde(default, skip_serializing_if = "Sombras::is_empty")]
    sombras: Sombras,
}
impl Casa {
    pub fn nueva(x: u16, y: u16) -> Self {
        Self {
            x,
            y,
            ancho: 17,
            alto: 11,
            techo: Techo::DosAguas,
            material: Material::Tejas,
            ventanas: Ventanas::Chicas,
            retoques: Retoques::new(),
            caracteres: Caracteres::new(),
            sombras: Sombras::new(),
        }
    }

    fn dibujar(&self, lienzo: &mut Lienzo) {
        let techo = match self.techo {
            Techo::Plano => 2,
            Techo::DosAguas => (self.alto / 3).clamp(2, 5),
        };
        let (estilo_techo, textura) = match self.material {
            Material::Tejas => (
                Estilo::nuevo(Rgb(217, 152, 114), Some(Rgb(104, 59, 53))),
                '=',
            ),
            Material::Paja => (
                Estilo::nuevo(Rgb(222, 193, 119), Some(Rgb(101, 81, 43))),
                '~',
            ),
        };
        let pared = Estilo::nuevo(Rgb(197, 171, 139), Some(Rgb(112, 88, 72)));
        let sombra = Estilo::nuevo(Rgb(157, 132, 110), Some(Rgb(73, 59, 53)));
        let vidrio = Estilo::nuevo(Rgb(161, 216, 221), Some(Rgb(43, 81, 91)));
        let madera = Estilo::nuevo(Rgb(191, 146, 112), Some(Rgb(87, 61, 50)));
        let mut pintar = |x, y, glifo, estilo| {
            lienzo.poner(self.x + x, (self.y + y) as i16, Celda { glifo, estilo });
        };
        for y in 0..techo {
            let margen = if self.techo == Techo::DosAguas {
                (techo - 1 - y) * ((self.ancho - 1) / 2) / (techo - 1)
            } else {
                0
            };
            for x in margen..self.ancho - margen {
                let glifo = if y + 1 == techo || self.techo == Techo::Plano && y == 0 {
                    '-'
                } else if x == margen && x == self.ancho - margen - 1 {
                    '^'
                } else if x == margen {
                    '/'
                } else if x == self.ancho - margen - 1 {
                    '\\'
                } else {
                    textura
                };
                pintar(x, y, glifo, estilo_techo);
            }
        }
        let piso = self.alto - 1;
        let centro = self.ancho / 2;
        let alto_puerta = ((self.alto - techo) / 2).clamp(2, 4);
        let puerta = centro.saturating_sub(1)..=(centro + 1).min(self.ancho - 2);
        let alto_ventana = if self.ventanas == Ventanas::Grandes {
            2
        } else {
            1
        };
        let distancia = (self.ancho / 4).max(2);
        let ventana_izq = centro.saturating_sub(distancia);
        let ventana_der = (centro + distancia).min(self.ancho - 2);
        for y in techo..=piso {
            for x in 1..self.ancho - 1 {
                let es_ventana = y >= techo + 1
                    && y <= techo + alto_ventana
                    && (x == ventana_izq
                        || x == ventana_der
                        || self.ventanas == Ventanas::Grandes
                            && (x + 1 == ventana_izq || x == ventana_der + 1));
                let (glifo, estilo) = if puerta.contains(&x) && y >= piso - alto_puerta {
                    (
                        if y == piso - alto_puerta {
                            '-'
                        } else if x == centro {
                            ':'
                        } else {
                            '|'
                        },
                        madera,
                    )
                } else if es_ventana {
                    ('+', vidrio)
                } else if y == piso {
                    ('_', sombra)
                } else if x == self.ancho - 2 {
                    ('|', sombra)
                } else if x == 1 {
                    ('|', pared)
                } else {
                    (if (x + y) % 3 == 0 { '.' } else { '-' }, pared)
                };
                pintar(x, y, glifo, estilo);
            }
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Objeto {
    Casa(Casa),
    Retrato(PiezaRetrato),
}

#[derive(Clone, Copy)]
pub struct Limites {
    pub x: u16,
    pub y: i16,
    pub ancho: u16,
    pub alto: u16,
}

impl Limites {
    pub fn tiene_tiradores(self) -> bool {
        self.ancho > 2 && self.alto > 2
    }

    pub fn esquina(self, x: u16, y: u16) -> bool {
        let y = y as i16;
        (x == self.x || x == self.x + self.ancho - 1)
            && (y == self.y || y == self.y + self.alto as i16 - 1)
    }
}

impl Objeto {
    fn dibujar(&self, lienzo: &mut Lienzo) {
        let (retoques, caracteres, sombras) = match self {
            Self::Casa(casa) => (&casa.retoques, &casa.caracteres, &casa.sombras),
            Self::Retrato(pieza) => (&pieza.retoques, &pieza.caracteres, &pieza.sombras),
        };
        if retoques.is_empty() && caracteres.is_empty() && sombras.is_empty() {
            self.dibujar_base(lienzo);
            return;
        }
        lienzo.trazo = Some(BTreeMap::new());
        self.dibujar_base(lienzo);
        for ((x, y), debajo) in lienzo.trazo.take().unwrap_or_default() {
            let original = self.celda_original(x, y);
            let celda =
                &mut lienzo.celdas[usize::from(y) * usize::from(lienzo.ancho) + usize::from(x)];
            if let Some(&glifo) = caracteres.get(&original) {
                celda.glifo = glifo;
            }
            if let Some(tinta) = retoques.get(&original) {
                tinta.aplicar(&mut celda.estilo);
            }
            if let Some(&intensidad) = sombras.get(&original) {
                *celda = celda.en_sombra(intensidad);
            }
            if celda.glifo == ' ' && celda.estilo.fondo.is_none() {
                *celda = debajo;
            }
        }
    }

    fn dibujar_base(&self, lienzo: &mut Lienzo) {
        match self {
            Self::Casa(casa) => casa.dibujar(lienzo),
            Self::Retrato(pieza) => pieza.dibujar(lienzo),
        }
    }

    pub fn limites_visibles(&self, ancho: u16, alto: u16) -> Limites {
        let mut lienzo = Lienzo::nuevo(ancho, alto);
        self.dibujar(&mut lienzo);
        let (mut izquierda, mut arriba, mut derecha, mut abajo) = (ancho, alto, 0, 0);
        for (i, celda) in lienzo.celdas.iter().enumerate() {
            if celda.glifo != ' ' || celda.estilo.fondo.is_some() {
                let x = (i % usize::from(ancho)) as u16;
                let y = (i / usize::from(ancho)) as u16;
                izquierda = izquierda.min(x);
                arriba = arriba.min(y);
                derecha = derecha.max(x);
                abajo = abajo.max(y);
            }
        }
        if izquierda > derecha {
            return self.limites();
        }
        Limites {
            x: izquierda,
            y: arriba as i16,
            ancho: derecha - izquierda + 1,
            alto: abajo - arriba + 1,
        }
    }

    /// Las celdas donde la pieza se ve: con un glifo o con fondo.
    pub fn celdas_visibles(&self, ancho: u16, alto: u16) -> BTreeSet<(u16, u16)> {
        let mut lienzo = Lienzo::nuevo(ancho, alto);
        self.dibujar(&mut lienzo);
        lienzo
            .celdas
            .iter()
            .enumerate()
            .filter(|(_, c)| c.glifo != ' ' || c.estilo.fondo.is_some())
            .map(|(i, _)| {
                (
                    (i % usize::from(ancho)) as u16,
                    (i / usize::from(ancho)) as u16,
                )
            })
            .collect()
    }

    pub fn celdas_dibujadas(&self, ancho: u16, alto: u16) -> BTreeSet<(u16, u16)> {
        let mut lienzo = Lienzo::nuevo(ancho, alto);
        lienzo.trazo = Some(BTreeMap::new());
        self.dibujar_base(&mut lienzo);
        lienzo.trazo.unwrap_or_default().into_keys().collect()
    }

    pub fn celda_original(&self, x: u16, y: u16) -> (i16, i16) {
        let l = self.limites();
        let (ancho, alto) = match self {
            Self::Casa(_) => (17, 11),
            Self::Retrato(pieza) => pieza.medidas_forma(),
        };
        (
            celda_original(x as i16 - l.x as i16, l.ancho, ancho),
            celda_original(y as i16 - l.y, l.alto, alto),
        )
    }

    pub fn pintar(&mut self, x: u16, y: u16, tinta: Tinta) {
        if tinta == Tinta::default() {
            return;
        }
        let celda = self.celda_original(x, y);
        let anterior = self.retoques_mut().entry(celda).or_default();
        if tinta.frente.is_some() {
            anterior.frente = tinta.frente;
            anterior.terminal_frente = tinta.terminal_frente;
        }
        if tinta.sin_fondo || tinta.fondo.is_some() {
            anterior.sin_fondo = tinta.sin_fondo;
            anterior.fondo = tinta.fondo;
            anterior.terminal_fondo = tinta.terminal_fondo;
        }
    }

    pub fn borrar_retoque(&mut self, x: u16, y: u16) {
        let celda = self.celda_original(x, y);
        self.retoques_mut().remove(&celda);
    }

    pub fn retocar_caracter(&mut self, x: u16, y: u16, glifo: Option<char>) {
        let celda = self.celda_original(x, y);
        let caracteres = match self {
            Self::Casa(casa) => &mut casa.caracteres,
            Self::Retrato(pieza) => &mut pieza.caracteres,
        };
        if let Some(glifo) = glifo {
            caracteres.insert(celda, glifo);
        } else {
            caracteres.remove(&celda);
        }
    }

    pub fn sombrear(&mut self, celda: (i16, i16), intensidad: u8) {
        let sombras = self.sombras_mut();
        if intensidad == 0 {
            sombras.remove(&celda);
        } else {
            sombras.insert(celda, intensidad.min(100));
        }
    }

    pub fn ajustar_sombra(&mut self, celda: (i16, i16), diferencia: i16) {
        let actual = self.sombras_mut().get(&celda).copied().unwrap_or(0);
        self.sombrear(celda, (i16::from(actual) + diferencia).clamp(0, 100) as u8);
    }

    fn sombras_mut(&mut self) -> &mut Sombras {
        match self {
            Self::Casa(casa) => &mut casa.sombras,
            Self::Retrato(pieza) => &mut pieza.sombras,
        }
    }

    fn sombras_validas(&self) -> bool {
        let sombras = match self {
            Self::Casa(casa) => &casa.sombras,
            Self::Retrato(pieza) => &pieza.sombras,
        };
        sombras.values().all(|&intensidad| intensidad <= 100)
    }

    fn caracteres_validos(&self) -> bool {
        let caracteres = match self {
            Self::Casa(casa) => &casa.caracteres,
            Self::Retrato(pieza) => &pieza.caracteres,
        };
        caracteres.values().copied().all(caracter_editable)
    }

    fn retoques_mut(&mut self) -> &mut Retoques {
        match self {
            Self::Casa(casa) => &mut casa.retoques,
            Self::Retrato(pieza) => &mut pieza.retoques,
        }
    }

    pub fn minimo(&self) -> (u16, u16) {
        match self {
            Self::Casa(_) => (MIN_ANCHO, MIN_ALTO),
            Self::Retrato(_) => (1, 1),
        }
    }

    pub fn nombre(&self) -> &'static str {
        match self {
            Self::Casa(_) => "Casa",
            Self::Retrato(pieza) if pieza.es_retrato_actor() => "Retrato de actor",
            Self::Retrato(pieza) => pieza.pincel.nombre(),
        }
    }

    pub fn limites(&self) -> Limites {
        let (x, y, ancho, alto) = match self {
            Self::Casa(c) => (c.x, c.y as i16, c.ancho, c.alto),
            Self::Retrato(c) => (c.x, c.y, c.ancho, c.alto),
        };
        Limites { x, y, ancho, alto }
    }

    pub fn editar_limites(&mut self, ancho: u16, alto: u16, cambiar: impl FnOnce(&mut Limites)) {
        let (min_ancho, min_alto) = self.minimo();
        let mut l = self.limites();
        cambiar(&mut l);
        l.ancho = l.ancho.clamp(min_ancho, ancho);
        l.alto = l.alto.clamp(min_alto, alto);
        l.x = l.x.min(ancho - l.ancho);
        l.y = l.y.min((alto - l.alto) as i16);
        match self {
            Self::Casa(c) => {
                (c.x, c.y, c.ancho, c.alto) = (l.x, l.y.max(0) as u16, l.ancho, l.alto)
            }
            Self::Retrato(c) => {
                (c.x, c.y, c.ancho, c.alto) = (l.x, l.y.max(0), l.ancho, l.alto);
                if l.y < 0 {
                    // Solo el margen vacío de la plantilla puede salir por arriba.
                    let margen = self.limites_visibles(ancho, alto).y.min(l.alto as i16 - 1);
                    if let Self::Retrato(c) = self {
                        c.y = l.y.max(-margen);
                    }
                }
            }
        }
    }

    pub fn contiene(&self, x: u16, y: u16) -> bool {
        let l = self.limites();
        let y = y as i16;
        x >= l.x
            && x < l.x + l.ancho
            && y >= l.y
            && y < l.y + l.alto as i16
            && match self {
                Self::Casa(_) => true,
                Self::Retrato(pieza) => pieza.glifo(x - l.x, (y - l.y) as u16).is_some(),
            }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum Destino {
    #[default]
    Lugar,
    Retrato,
}
impl Destino {
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Lugar => "Lugar",
            Self::Retrato => "Retrato",
        }
    }
    pub fn alternar(self) -> Self {
        match self {
            Self::Lugar => Self::Retrato,
            Self::Retrato => Self::Lugar,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Escena {
    version: u16,
    pub ancho: u16,
    pub alto: u16,
    pub objetos: Vec<Objeto>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    glifos_lienzo: BTreeMap<(u16, u16), GlifoLienzo>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origen_actor: Option<crate::actor_ron::OrigenActor>,
    #[serde(default)]
    pub destino: Destino,
}
impl Default for Escena {
    fn default() -> Self {
        Self {
            version: VERSION,
            ancho: 72,
            alto: 24,
            objetos: Vec::new(),
            glifos_lienzo: BTreeMap::new(),
            origen_actor: None,
            destino: Destino::Lugar,
        }
    }
}
impl Escena {
    pub fn nueva(ancho: u16, alto: u16, destino: Destino) -> io::Result<Self> {
        let escena = Self {
            ancho,
            alto,
            destino,
            ..Self::default()
        };
        escena.validar()?;
        Ok(escena)
    }

    pub fn pincel_retrato(&self, pincel: Pincel) -> Objeto {
        Objeto::Retrato(PiezaRetrato::nueva(pincel, self.ancho, self.alto))
    }

    pub fn leer(ruta: &Path) -> io::Result<Self> {
        let texto = fs::read_to_string(ruta)?;
        Self::desde_texto(&texto)
    }

    pub(crate) fn desde_texto(texto: &str) -> io::Result<Self> {
        let mut escena: Self = ron::from_str(texto).map_err(invalido)?;
        let version = escena.version;
        if (1..VERSION).contains(&version) {
            for objeto in &mut escena.objetos {
                if let Objeto::Retrato(pieza) = objeto {
                    if version < 7 {
                        pieza.migrar_busto_a_remera();
                    }
                    if version < 8 {
                        pieza.migrar_nariz_a_patrones();
                    }
                    if version < 11 {
                        pieza.separar_sombreros_del_pelo();
                    }
                }
            }
            escena.version = VERSION;
        }
        escena.validar()?;
        if version == 1 {
            escena.integrar_ojos_anteriores();
        }
        if (1..VERSION).contains(&version) {
            for objeto in &mut escena.objetos {
                if let Objeto::Retrato(pieza) = objeto {
                    if version <= 2 && pieza.es_tigre() {
                        if pieza.ancho == 10 {
                            pieza.ancho = 12;
                        }
                        pieza.ajustar_al_tigre();
                    }
                    if version < 4 {
                        pieza.actualizar_medidas_retrato();
                    }
                    pieza.actualizar_recorte_tocado(version);
                    objeto.editar_limites(escena.ancho, escena.alto, |_| {});
                }
            }
        }
        Ok(escena)
    }

    fn integrar_ojos_anteriores(&mut self) {
        let mut i = 0;
        while i < self.objetos.len() {
            if let Objeto::Retrato(ojos) = &self.objetos[i]
                && ojos.pincel == Pincel::Ojos
            {
                let (x, y) = (ojos.x + ojos.ancho / 2, ojos.y + ojos.alto as i16 / 2);
                let cabeza = self.objetos.iter().rposition(|objeto| {
                    matches!(objeto, Objeto::Retrato(pieza) if pieza.pincel == Pincel::Cabeza
                        && x >= pieza.x && x < pieza.x + pieza.ancho
                        && y >= pieza.y && y < pieza.y + pieza.alto as i16)
                });
                if let Some(cabeza) = cabeza {
                    let ojos = ojos.clone();
                    if let Objeto::Retrato(pieza) = &mut self.objetos[cabeza] {
                        pieza.incorporar_ojos(&ojos);
                    }
                    self.objetos.remove(i);
                    continue;
                }
            }
            i += 1;
        }
    }

    pub fn guardar(&self, ruta: &Path) -> io::Result<()> {
        self.validar()?;
        guardar_texto(ruta, &ron_pretty(self)?)
    }

    pub fn exportar(&self, ruta: &Path) -> io::Result<()> {
        self.validar()?;
        if !self.tiene_dibujo() {
            return Err(invalido("Dibujá o agregá un objeto antes de exportar."));
        }
        guardar_texto(ruta, &self.fragmento_arte()?)
    }

    pub fn tiene_dibujo(&self) -> bool {
        !self.objetos.is_empty() || !self.glifos_lienzo.is_empty()
    }

    fn validar(&self) -> io::Result<()> {
        if self.version != VERSION {
            return Err(invalido(format!(
                "Versión de escena no admitida: {}",
                self.version
            )));
        }
        if !(1..=MAX_LADO).contains(&self.ancho)
            || !(1..=MAX_LADO).contains(&self.alto)
            || self.objetos.len() > MAX_OBJETOS
            || self.glifos_lienzo.iter().any(|(&(x, y), celda)| {
                x >= self.ancho || y >= self.alto || !caracter_editable(celda.glifo)
            })
            || self.objetos.iter().any(|objeto| {
                let c = objeto.limites();
                let (min_ancho, min_alto) = objeto.minimo();
                matches!(objeto, Objeto::Retrato(pieza) if !pieza.forma_valida())
                    || !objeto.caracteres_validos()
                    || !objeto.sombras_validas()
                    || c.ancho < min_ancho
                    || c.alto < min_alto
                    || u32::from(c.x) + u32::from(c.ancho) > u32::from(self.ancho)
                    || c.y <= -(c.alto as i16)
                    || i32::from(c.y) + i32::from(c.alto) > i32::from(self.alto)
            })
        {
            return Err(invalido(
                "La escena contiene dimensiones, posiciones o variantes fuera de los límites.",
            ));
        }
        Ok(())
    }

    pub fn rasterizar(&self) -> Lienzo {
        let mut lienzo = Lienzo::nuevo(self.ancho, self.alto);
        for objeto in &self.objetos {
            objeto.dibujar(&mut lienzo);
        }
        for (&(x, y), glifo) in &self.glifos_lienzo {
            let mut celda = lienzo.celda(x, y);
            celda.glifo = glifo.glifo;
            glifo.tinta.aplicar(&mut celda.estilo);
            lienzo.poner(x, y as i16, celda);
        }
        lienzo
    }

    pub fn pintar_glifo_lienzo(&mut self, x: u16, y: u16, glifo: char, tinta: Tinta) {
        if x < self.ancho && y < self.alto {
            self.glifos_lienzo
                .insert((x, y), GlifoLienzo { glifo, tinta });
        }
    }

    pub fn borrar_glifo_lienzo(&mut self, x: u16, y: u16) {
        self.glifos_lienzo.remove(&(x, y));
    }

    fn fragmento_arte(&self) -> io::Result<String> {
        #[derive(Serialize)]
        struct Arte {
            paleta: BTreeMap<char, EstiloExportado>,
            base: Grafico,
        }
        #[derive(Serialize)]
        struct EstiloExportado {
            frente: String,
            fondo: Option<String>,
        }
        #[derive(Serialize)]
        struct Grafico {
            arte: String,
            estilos: Option<String>,
        }
        let lienzo = self.rasterizar();
        let mut arte = String::new();
        let mut estilos = String::new();
        let mut claves = BTreeMap::new();
        let mut paleta = BTreeMap::new();
        let mut codigos = codigos_paleta();
        for (i, fila) in lienzo.celdas.chunks(usize::from(self.ancho)).enumerate() {
            if i != 0 {
                arte.push('\n');
                estilos.push('\n');
            }
            for c in fila {
                let celda = c.para_arte();
                arte.push(celda.glifo);
                let clave = match claves.entry(celda.estilo) {
                    std::collections::btree_map::Entry::Occupied(entrada) => *entrada.get(),
                    std::collections::btree_map::Entry::Vacant(entrada) => {
                        let clave = codigos
                            .next()
                            .ok_or_else(|| invalido("Demasiados estilos para exportar."))?;
                        paleta.insert(
                            clave,
                            EstiloExportado {
                                frente: celda.estilo.frente_ron(),
                                fondo: celda.estilo.fondo_ron(),
                            },
                        );
                        *entrada.insert(clave)
                    }
                };
                estilos.push(clave);
            }
        }
        let dto = Arte {
            paleta,
            base: Grafico {
                arte,
                estilos: Some(estilos),
            },
        };
        let campo = match self.destino {
            Destino::Lugar => "arte",
            Destino::Retrato => "retrato",
        };
        Ok(format!("{campo}: Some({}),\n", ron_pretty(&dto)?))
    }
}

pub fn codigos_paleta() -> impl Iterator<Item = char> {
    ('!'..='~')
        .filter(|c| !matches!(c, '\'' | '"' | '\\'))
        .chain('\u{2801}'..='\u{28ff}')
        .chain('\u{2500}'..='\u{257f}')
        .chain('А'..='я')
}

#[derive(Clone, Copy)]
pub struct Celda {
    pub glifo: char,
    pub estilo: Estilo,
}

impl Celda {
    pub fn para_arte(self) -> Self {
        // El juego trata los espacios como transparentes.
        if let (' ', Some(fondo)) = (self.glifo, self.estilo.fondo) {
            Self {
                glifo: '█',
                estilo: Estilo {
                    frente: fondo,
                    terminal_frente: self.estilo.terminal_fondo,
                    ..self.estilo
                },
            }
        } else {
            self
        }
    }

    fn en_sombra(self, intensidad: u8) -> Self {
        let nivel = u16::from(intensidad.min(100));
        if nivel == 0 {
            return self;
        }
        if nivel == 100 {
            return Self {
                glifo: '█',
                estilo: Estilo::nuevo(Rgb::NEGRO, Some(Rgb::NEGRO)),
            };
        }
        let solido = match self.glifo {
            '█' => Some(self.estilo.frente),
            ' ' => self.estilo.fondo,
            _ => None,
        };
        if let Some(base) = solido {
            let (glifo, cobertura) = match nivel {
                1..=33 => ('░', 25),
                34..=66 => ('▒', 50),
                _ => ('▓', 75),
            };
            // Los dos tonos rodean el oscurecimiento pedido. Al ponderarlos
            // por la cobertura de la trama, el promedio queda cerca del nivel.
            let contraste = 36
                .min(nivel * 100 / cobertura)
                .min((100 - nivel) * 100 / (100 - cobertura));
            let frente = nivel + contraste * (100 - cobertura) / 100;
            let fondo = nivel - contraste * cobertura / 100;
            Self {
                glifo,
                estilo: Estilo::nuevo(base.sombra(frente), Some(base.sombra(fondo))),
            }
        } else {
            Self {
                glifo: self.glifo,
                estilo: Estilo::nuevo(
                    self.estilo.frente.sombra(nivel),
                    self.estilo.fondo.map(|c| c.sombra(nivel)),
                ),
            }
        }
    }
}

pub struct Lienzo {
    ancho: u16,
    celdas: Vec<Celda>,
    trazo: Option<BTreeMap<(u16, u16), Celda>>,
}
impl Lienzo {
    fn nuevo(ancho: u16, alto: u16) -> Self {
        Self {
            ancho,
            celdas: vec![
                Celda {
                    glifo: ' ',
                    estilo: Estilo::nuevo(Rgb(182, 184, 184), None)
                };
                usize::from(ancho) * usize::from(alto)
            ],
            trazo: None,
        }
    }

    pub fn ancho(&self) -> u16 {
        self.ancho
    }

    pub fn alto(&self) -> u16 {
        (self.celdas.len() / usize::from(self.ancho)) as u16
    }

    pub fn poner(&mut self, x: u16, y: i16, celda: Celda) {
        let Ok(y) = u16::try_from(y) else { return };
        let ancho = usize::from(self.ancho);
        if x < self.ancho
            && let Some(destino) = self.celdas.get_mut(usize::from(y) * ancho + usize::from(x))
        {
            if let Some(trazo) = &mut self.trazo {
                trazo.entry((x, y)).or_insert(*destino);
            }
            *destino = celda;
        }
    }

    pub fn marcar_celda_editable(&mut self, x: u16, y: i16, estilo: Estilo) {
        if self.trazo.is_some() {
            self.poner(x, y, Celda { glifo: ' ', estilo });
        }
    }
    pub fn fondo_medio_bloque(&self, x: u16, y: i16, glifo: char) -> Option<Rgb> {
        let y = u16::try_from(y).ok()?;
        if x >= self.ancho {
            return None;
        }
        let celda = self
            .celdas
            .get(usize::from(y) * usize::from(self.ancho) + usize::from(x))?;
        match (glifo, celda.glifo) {
            (_, '█') | ('▀', '▄') | ('▄', '▀') => Some(celda.estilo.frente),
            _ => celda.estilo.fondo,
        }
    }

    pub fn color_debajo(&self, x: u16, y: i16) -> Option<Rgb> {
        let y = u16::try_from(y).ok()?;
        if x >= self.ancho {
            return None;
        }
        let celda = self
            .celdas
            .get(usize::from(y) * usize::from(self.ancho) + usize::from(x))?;
        match celda.glifo {
            ' ' => celda.estilo.fondo,
            '█' => Some(celda.estilo.frente),
            _ => celda.estilo.fondo.or(Some(celda.estilo.frente)),
        }
    }

    pub fn celda(&self, x: u16, y: u16) -> Celda {
        self.celdas[usize::from(y) * usize::from(self.ancho) + usize::from(x)]
    }
}

fn invalido(error: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, error.to_string())
}

fn ron_pretty(value: &impl Serialize) -> io::Result<String> {
    ron::ser::to_string_pretty(value, ron::ser::PrettyConfig::default()).map_err(invalido)
}

pub(crate) fn guardar_texto(ruta: &Path, texto: &str) -> io::Result<()> {
    let mut temporal = ruta.as_os_str().to_owned();
    let mut sufijo = String::new();
    write!(sufijo, ".{}.tmp", std::process::id()).map_err(invalido)?;
    temporal.push(sufijo);
    let mut archivo = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporal)?;
    let resultado = archivo
        .write_all(texto.as_bytes())
        .and_then(|()| archivo.sync_all());
    drop(archivo);
    let resultado = resultado.and_then(|()| fs::rename(&temporal, ruta));
    if resultado.is_err() {
        let _ = fs::remove_file(&temporal);
    }
    resultado
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn la_barba_frondosa_crece_hacia_la_derecha() {
        use crate::retrato::Rasgo;
        let mut escena = Escena::nueva(24, 14, Destino::Retrato).unwrap();
        escena.objetos.push(escena.pincel_retrato(Pincel::Cabeza));
        let Objeto::Retrato(cabeza) = &mut escena.objetos[0] else {
            unreachable!()
        };
        cabeza.variar_vello(Rasgo::Barba, 3);
        assert_eq!(escena.rasterizar().celda(18, 10).glifo, ' ');
        let Objeto::Retrato(cabeza) = &mut escena.objetos[0] else {
            unreachable!()
        };
        cabeza.ajustar_rasgo(Rasgo::Barba, (0, 0), 2, 0);
        assert_eq!(escena.rasterizar().celda(18, 10).glifo, '█');
        escena.validar().unwrap();
    }

    #[test]
    fn el_bigote_alterna_entre_las_dos_mitades_de_la_celda() {
        use crate::retrato::Rasgo;

        let mut escena = Escena::nueva(24, 14, Destino::Retrato).unwrap();
        escena.objetos.push(escena.pincel_retrato(Pincel::Cabeza));
        let sin_bigote = escena.rasterizar().celda(15, 8);
        for esperado in ['▄', '▀', sin_bigote.glifo] {
            let Objeto::Retrato(cabeza) = &mut escena.objetos[0] else {
                unreachable!();
            };
            cabeza.variar_vello(Rasgo::Bigote, 1);
            assert_eq!(escena.rasterizar().celda(15, 8).glifo, esperado);
            escena.validar().unwrap();
        }
    }

    #[test]
    fn zahrim_tiene_cabeza_y_busto_editables_por_separado() {
        let mut escena = Escena::nueva(24, 14, Destino::Retrato).unwrap();
        let Objeto::Retrato(mut cabeza) = escena.pincel_retrato(Pincel::Cabeza) else {
            unreachable!()
        };
        let Objeto::Retrato(mut busto) = escena.pincel_retrato(Pincel::Busto) else {
            unreachable!()
        };
        cabeza.variar_forma(3);
        busto.variar_forma(3);
        assert_eq!(cabeza.nombre_forma(), "Cabeza de Zahrim");
        assert_eq!(busto.nombre_forma(), "Busto de Zahrim");
        assert!(cabeza.es_tigre());
        assert_eq!(cabeza.medidas_forma(), (13, 6));
        assert_eq!(busto.medidas_forma(), (20, 6));

        let (ojo_x, ojo_y) = cabeza.posicion_ojo(24).unwrap();
        escena.objetos.push(Objeto::Retrato(busto));
        let cuello = escena.rasterizar().celda(13, 10);
        assert_eq!(cuello.glifo, '█');
        assert_eq!(cuello.estilo.frente, Rgb(200, 153, 59));
        escena.objetos.push(Objeto::Retrato(cabeza));
        let retrato = escena.rasterizar();
        assert_eq!(retrato.celda(ojo_x + 1, ojo_y as u16).glifo, ')');
        assert_eq!(retrato.celda(8, 3).glifo, '▐');
        assert_eq!(retrato.celda(11, 3).glifo, '█');
        assert_eq!(retrato.celda(21, 13).estilo.frente, Rgb(157, 45, 44));
    }

    #[test]
    fn los_proyectos_anteriores_conservan_sus_pelos_y_sombreros() {
        for (anterior, pincel, variante) in [
            (0, Pincel::Pelo, 0),
            (1, Pincel::Sombrero, 0),
            (2, Pincel::Sombrero, 1),
            (3, Pincel::Pelo, 1),
            (4, Pincel::Pelo, 2),
        ] {
            let mut esperada = Escena::nueva(24, 14, Destino::Retrato).unwrap();
            let Objeto::Retrato(mut pieza) = esperada.pincel_retrato(pincel) else {
                unreachable!()
            };
            pieza.variar_forma(variante);
            pieza.color_personalizado = Some(Rgb(89, 135, 192));
            esperada.objetos.push(Objeto::Retrato(pieza));
            let texto = ron::to_string(&esperada)
                .unwrap()
                .replace("version:11", "version:10")
                .replace("pincel:Sombrero", "pincel:Pelo")
                .replace(
                    &format!("variante:{variante}"),
                    &format!("variante:{anterior}"),
                );
            assert_eq!(Escena::desde_texto(&texto).unwrap(), esperada);
        }
    }

    #[test]
    fn la_mandibula_de_mujer_deja_ver_la_piel_y_la_sombra_del_cuello() {
        let mut escena = Escena::nueva(24, 14, Destino::Retrato).unwrap();
        let Objeto::Retrato(mut busto) = escena.pincel_retrato(Pincel::Busto) else {
            unreachable!()
        };
        let Objeto::Retrato(mut cabeza) = escena.pincel_retrato(Pincel::Cabeza) else {
            unreachable!()
        };
        busto.variar_forma(1);
        cabeza.variar_forma(2);
        let cuello = busto.color_del_cuello();
        let cara = cabeza.color_base();
        escena.objetos.push(Objeto::Retrato(busto));
        let solo_busto = escena.rasterizar();
        for x in 13..=14 {
            let celda = solo_busto.celda(x, 9);
            assert_eq!(celda.glifo, '▄');
            assert_eq!(celda.estilo, Estilo::nuevo(cuello.sombra(38), None));
        }

        escena.objetos.push(Objeto::Retrato(cabeza));
        let retrato = escena.rasterizar();
        for (x, fondo) in [
            (11, None),
            (12, Some(cuello)),
            (13, Some(cuello.sombra(38))),
            (14, Some(cuello.sombra(38))),
            (15, None),
        ] {
            let celda = retrato.celda(x, 9);
            assert_eq!(celda.glifo, '▀');
            assert_eq!(celda.estilo, Estilo::nuevo(cara, fondo));
        }
    }

    #[test]
    fn la_sombra_gradua_las_tramas_y_preserva_los_glifos_comunes() {
        let claro = Rgb(200, 180, 140);
        let solido = Celda {
            glifo: '█',
            estilo: Estilo::nuevo(claro, None),
        };
        assert_eq!(solido.en_sombra(0).estilo, solido.estilo);
        for (nivel, glifo) in [(20, '░'), (50, '▒'), (80, '▓')] {
            let sombra = solido.en_sombra(nivel);
            assert_eq!(sombra.glifo, glifo);
            let fondo = sombra.estilo.fondo.unwrap();
            assert!(sombra.estilo.frente.0 < fondo.0 && fondo.0 < claro.0);
        }
        let letra = Celda {
            glifo: 'A',
            estilo: Estilo::nuevo(claro, Some(Rgb(100, 80, 60))),
        };
        let sombra = letra.en_sombra(50);
        assert_eq!(sombra.glifo, 'A');
        assert_eq!(
            sombra.estilo,
            Estilo::nuevo(Rgb(100, 90, 70), Some(Rgb(50, 40, 30)))
        );
        assert_eq!(letra.en_sombra(100).glifo, '█');
    }

    #[test]
    fn la_escena_reabierta_conserva_objetos_y_regenera_el_arte_al_editarlos() {
        let mut original = Escena::default();
        let mut casa = Casa::nueva(3, 2);
        casa.material = Material::Paja;
        original.objetos.push(Objeto::Casa(casa));
        let guardado = ron_pretty(&original).unwrap();
        let mut reabierta: Escena = ron::from_str(&guardado).unwrap();
        reabierta.validar().unwrap();
        assert_eq!(original, reabierta);
        assert_eq!(
            original.fragmento_arte().unwrap(),
            reabierta.fragmento_arte().unwrap()
        );

        let Objeto::Casa(casa) = &mut reabierta.objetos[0] else {
            unreachable!()
        };
        casa.x += 4;
        casa.techo = Techo::Plano;
        casa.ancho += 2;
        assert_eq!(reabierta.rasterizar().celda(7, 2).glifo, '-');
        assert_eq!(reabierta.rasterizar().celda(3, 2).glifo, ' ');
        assert_ne!(
            original.fragmento_arte().unwrap(),
            reabierta.fragmento_arte().unwrap()
        );
    }

    #[test]
    fn la_exportacion_mantiene_rectangulo_y_declara_todos_los_estilos() {
        #[derive(Deserialize)]
        struct Fragmento {
            arte: Option<Arte>,
        }
        #[derive(Deserialize)]
        struct Arte {
            paleta: BTreeMap<char, EstiloExportado>,
            base: Grafico,
        }
        #[derive(Deserialize)]
        struct EstiloExportado {
            frente: String,
            fondo: Option<String>,
        }
        #[derive(Deserialize)]
        struct Grafico {
            arte: String,
            estilos: Option<String>,
        }

        let mut escena = Escena::default();
        escena.objetos.push(Objeto::Casa(Casa::nueva(7, 3)));
        let (x, y) = (15, 3);
        escena.objetos[0].retocar_caracter(x, y, Some(' '));
        let color = Rgb(12, 34, 56);
        escena.objetos[0].pintar(
            x,
            y,
            Tinta {
                frente: None,
                fondo: Some(color),
                ..Tinta::default()
            },
        );
        let raster = escena.rasterizar();
        assert_eq!(raster.celda(x, y).glifo, ' ');
        assert_eq!(raster.celda(x, y).estilo.fondo, Some(color));
        let salida = format!("({})", escena.fragmento_arte().unwrap());
        let dto: Fragmento = ron::from_str(&salida).unwrap();
        let arte = dto.arte.unwrap();
        let estilos = arte.base.estilos.unwrap();
        assert_eq!(arte.base.arte.lines().count(), usize::from(escena.alto));
        assert_eq!(
            arte.base
                .arte
                .lines()
                .nth(usize::from(y))
                .unwrap()
                .chars()
                .nth(usize::from(x)),
            Some('█')
        );
        let clave = estilos
            .lines()
            .nth(usize::from(y))
            .unwrap()
            .chars()
            .nth(usize::from(x))
            .unwrap();
        assert_eq!(arte.paleta[&clave].frente, color.hex());
        assert_eq!(estilos.lines().count(), usize::from(escena.alto));
        for (fila, claves) in arte.base.arte.lines().zip(estilos.lines()) {
            assert_eq!(fila.chars().count(), usize::from(escena.ancho));
            assert_eq!(claves.chars().count(), usize::from(escena.ancho));
            for (glifo, clave) in fila.chars().zip(claves.chars()) {
                let estilo = &arte.paleta[&clave];
                assert!(estilo.frente.starts_with('#'));
                if glifo == ' ' {
                    assert!(estilo.fondo.is_none());
                }
            }
        }
    }
}
