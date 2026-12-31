use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use desert_tiger_core::{
    ActorInicial, Caracteristica, ClaveVariableGlobal, ColectivoInicial, DatosInicialesMundo,
    ExtremoRelacion, Fecha, IdActor, IdColectivo, IdConcepto, IdLugar, IdMapa, IdObjeto,
    LugarInicial, Mes, Mundo, ObjetoInicial, RelacionInicial, TipoRelacion, ValorVariableGlobal,
    VariableGlobalInicial,
};
use serde::de::{DeserializeOwned, MapAccess, Visitor};
use serde::{Deserialize, Deserializer};
use unicode_width::UnicodeWidthChar;

use crate::lua::{PoliticaLuaValidada, ResolucionClavesLua, validar_politica};

pub const MAX_BYTES_CLAVE_TIPO_TILE: usize = 64;
const MAX_BYTES_CLAVE_EXTERNA: usize = 64;

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ClaveTipoTile(String);

impl ClaveTipoTile {
    pub fn nueva(valor: String) -> Result<Self, ErrorClaveTipoTile> {
        if valor.len() > MAX_BYTES_CLAVE_TIPO_TILE {
            return Err(ErrorClaveTipoTile::DemasiadoLarga {
                longitud_bytes: valor.len(),
                maximo_bytes: MAX_BYTES_CLAVE_TIPO_TILE,
            });
        }
        if !es_lower_camel(&valor) {
            return Err(ErrorClaveTipoTile::SintaxisInvalida);
        }
        Ok(Self(valor))
    }

    pub fn como_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ErrorClaveTipoTile {
    SintaxisInvalida,
    DemasiadoLarga {
        longitud_bytes: usize,
        maximo_bytes: usize,
    },
}

impl Display for ErrorClaveTipoTile {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::SintaxisInvalida => formatter.write_str("sintaxis de tipo de tile inválida"),
            Self::DemasiadoLarga {
                longitud_bytes,
                maximo_bytes,
            } => write!(
                formatter,
                "tipo de tile demasiado largo: {longitud_bytes} bytes; máximo {maximo_bytes}"
            ),
        }
    }
}

impl Error for ErrorClaveTipoTile {}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct CoordenadaMapa {
    pub x: usize,
    pub y: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GraficoRetrato {
    ancho: usize,
    alto: usize,
    celdas: Vec<CeldaRetrato>,
}

impl GraficoRetrato {
    pub fn ancho(&self) -> usize {
        self.ancho
    }

    pub fn alto(&self) -> usize {
        self.alto
    }

    pub fn celdas(&self) -> &[CeldaRetrato] {
        &self.celdas
    }
    /// Un gráfico armado en el juego (el equipo puesto, contrato 22).
    pub(crate) fn desde_celdas(ancho: usize, celdas: Vec<CeldaRetrato>) -> Self {
        let alto = if ancho == 0 { 0 } else { celdas.len() / ancho };
        Self { ancho, alto, celdas }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CeldaRetrato {
    pub glifo: char,
    pub estilo: Option<EstiloCeldaRetrato>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EstiloCeldaRetrato {
    pub frente: ColorRetrato,
    pub fondo: Option<ColorRetrato>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ColorRetrato {
    Reset,
    Negro,
    Rojo,
    Verde,
    Amarillo,
    Azul,
    Magenta,
    Cian,
    Gris,
    GrisOscuro,
    GrisMuyOscuro,
    RojoClaro,
    VerdeClaro,
    AmarilloClaro,
    AzulClaro,
    MagentaClaro,
    CianClaro,
    Blanco,
    Rgb(u8, u8, u8),
}

/// El color principal y el secundario de un personaje (PLAN-2026-104):
/// escritos a mano en su archivo o calculados de su retrato.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ColoresActor {
    pub principal: ColorRetrato,
    pub secundario: ColorRetrato,
}

impl ColoresActor {
    /// Sin colores propios: texto blanco y nombre cian, como antes.
    pub const NEUTROS: Self = Self {
        principal: ColorRetrato::Blanco,
        secundario: ColorRetrato::Cian,
    };
}

/// Las voces de base (PLAN-2026-104), por género y raza. La clave es lo que
/// se escribe en el archivo del personaje, `voz: Some("tigreGrave")`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum VozBase {
    HombreGrave,
    #[default]
    HombreMedio,
    HombreAgudo,
    MujerGrave,
    MujerAguda,
    TigreGrave,
    TigreRonco,
    TigresaGrave,
    TigresaAguda,
    Ogro,
    Nino,
}

impl VozBase {
    pub const TODAS: [(&'static str, VozBase); 11] = [
        ("hombreGrave", Self::HombreGrave),
        ("hombreMedio", Self::HombreMedio),
        ("hombreAgudo", Self::HombreAgudo),
        ("mujerGrave", Self::MujerGrave),
        ("mujerAguda", Self::MujerAguda),
        ("tigreGrave", Self::TigreGrave),
        ("tigreRonco", Self::TigreRonco),
        ("tigresaGrave", Self::TigresaGrave),
        ("tigresaAguda", Self::TigresaAguda),
        ("ogro", Self::Ogro),
        ("nino", Self::Nino),
    ];

    pub fn clave(self) -> &'static str {
        Self::TODAS.iter().find(|(_, v)| *v == self).map_or("", |(c, _)| c)
    }

    fn desde_clave(clave: &str) -> Option<Self> {
        Self::TODAS.iter().find(|(c, _)| *c == clave).map(|(_, v)| *v)
    }
}

/// La voz de un personaje: su voz de base y un número propio, sacado de su
/// clave, que la modifica para que cada uno suene distinto.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct VozActor {
    pub base: VozBase,
    pub variacion: u8,
}

impl VozActor {
    /// La escrita a mano o, si no hay, una elegida por raza y género.
    fn elegir(clave: &str, caracteristicas: &[String], escrita: Option<VozBase>) -> Self {
        // FNV-1a: el mismo número en cada partida y en cada máquina.
        let numero = clave.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        });
        let tiene = |c: &str| caracteristicas.iter().any(|x| x == c);
        let mujer = tiene("mujer");
        let grupo: &[VozBase] = if tiene("ogro") {
            &[VozBase::Ogro]
        } else if tiene("hombreTigre") {
            if mujer {
                &[VozBase::TigresaGrave, VozBase::TigresaAguda]
            } else {
                &[VozBase::TigreGrave, VozBase::TigreRonco]
            }
        } else if mujer {
            &[VozBase::MujerGrave, VozBase::MujerAguda]
        } else {
            &[VozBase::HombreGrave, VozBase::HombreMedio, VozBase::HombreAgudo]
        };
        Self {
            base: escrita.unwrap_or(grupo[(numero >> 8) as usize % grupo.len()]),
            variacion: numero as u8,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RetratoActor {
    base: GraficoRetrato,
    rostro: Option<RostroRetrato>,
    parpadeo: Option<ParpadeoRetrato>,
    boca: Option<BocaRetrato>,
    /// Qué parte del cuerpo es cada carácter de la base, fila por fila.
    partes: Option<Vec<Option<ParteCuerpo>>>,
    /// El color de la piel escrito a mano, si lo hay.
    piel: Option<ColorRetrato>,
    /// Con el casco en la mano usa el genérico.
    casco_generico: bool,
}

impl RetratoActor {
    pub(crate) fn provisional() -> Self {
        let filas = [
   "                ",
   "                ",
   "                ",
   "      ▄█████▄   ",
   "      ███████   ",
   "      ████▏o█   ",
   "      ████████  ",
   "       ██████   ",
   "       █████    ",
   "▄▄████████████▄ ",
   "████████████████",
   "████████████████",
        ];
        let estilo = Some(EstiloCeldaRetrato {
            frente: ColorRetrato::GrisOscuro,
            fondo: None,
        });
        Self {
            base: GraficoRetrato {
                ancho: 16,
                alto: filas.len(),
                celdas: filas
                    .iter()
                    .flat_map(|f| f.chars().map(|glifo| CeldaRetrato { glifo, estilo }))
                    .collect(),
            },
            rostro: None,
            parpadeo: None,
            boca: None,
            partes: None,
            piel: None,
            casco_generico: false,
        }
    }

    /// Recorre la base y todos los gráficos de expresiones y parpadeo.
    pub fn graficos(&self) -> impl Iterator<Item = &GraficoRetrato> {
        std::iter::once(&self.base)
            .chain(
                self.rostro
                    .iter()
                    .flat_map(|rostro| rostro.expresiones.values()),
            )
            .chain(self.parpadeo.iter().map(|parpadeo| &parpadeo.ojo_cerrado))
            .chain(
                self.boca
                    .iter()
                    .flat_map(|boca| [&boca.abierta, &boca.dientes, &boca.u]),
            )
    }

    pub fn base(&self) -> &GraficoRetrato {
        &self.base
    }

    pub fn rostro(&self) -> Option<&RostroRetrato> {
        self.rostro.as_ref()
    }

    pub fn parpadeo(&self) -> Option<&ParpadeoRetrato> {
        self.parpadeo.as_ref()
    }

    /// Los dos colores que más se usan en la base, sin contar el negro, el
    /// blanco ni los grises. Con uno solo, es los dos; sin ninguno, neutros.
    pub fn colores_calculados(&self) -> ColoresActor {
        let mut cuentas: Vec<(ColorRetrato, usize)> = Vec::new();
        let colores = self
            .base
            .celdas
            .iter()
            .filter(|celda| celda.glifo != ' ')
            .filter_map(|celda| celda.estilo)
            .flat_map(|estilo| [Some(estilo.frente), estilo.fondo])
            .flatten();
        for color in colores {
            let neutro = match color {
                ColorRetrato::Reset
                | ColorRetrato::Negro
                | ColorRetrato::Blanco
                | ColorRetrato::Gris
                | ColorRetrato::GrisOscuro
                | ColorRetrato::GrisMuyOscuro => true,
                ColorRetrato::Rgb(r, g, b) => r == g && g == b,
                _ => false,
            };
            if neutro {
                continue;
            }
            match cuentas.iter_mut().find(|(c, _)| *c == color) {
                Some((_, n)) => *n += 1,
                None => cuentas.push((color, 1)),
            }
        }
        // De mayor a menor; a igual cuenta, el que apareció primero.
        cuentas.sort_by(|a, b| b.1.cmp(&a.1));
        match cuentas.as_slice() {
            [] => ColoresActor::NEUTROS,
            [(uno, _)] => ColoresActor {
                principal: *uno,
                secundario: *uno,
            },
            [(primero, _), (segundo, _), ..] => ColoresActor {
                principal: *primero,
                secundario: *segundo,
            },
        }
    }

    /// La parte del cuerpo de un carácter de la base, si el retrato las
    /// marca y ese carácter tiene una.
    /// El color de la piel escrito a mano en el retrato, si lo hay.
    pub fn piel(&self) -> Option<ColorRetrato> {
        self.piel
    }

    /// Con el casco en la mano usa el genérico y no el suyo recortado.
    pub fn casco_generico(&self) -> bool {
        self.casco_generico
    }

    pub fn parte_del_cuerpo(&self, x: usize, y: usize) -> Option<ParteCuerpo> {
        let partes = self.partes.as_ref()?;
        if x >= self.base.ancho {
            return None;
        }
        partes.get(y * self.base.ancho + x).copied().flatten()
    }

    pub fn boca(&self) -> Option<&BocaRetrato> {
        self.boca.as_ref()
    }

    /// Las capas a dibujar en orden: la base, la expresión, el ojo cerrado y
    /// la boca. Sin `boca` (o con `None`) queda la boca cerrada de la base.
    pub fn capas(
        &self,
        expresion: Option<&str>,
        parpadeando: bool,
        boca: Option<FormaBoca>,
    ) -> [Option<(PosicionRetrato, &GraficoRetrato)>; 4] {
        let rostro = self.rostro.as_ref().and_then(|rostro| {
            expresion.and_then(|clave| {
                rostro
                    .expresion(clave)
                    .map(|grafico| (rostro.origen, grafico))
            })
        });
        let ojo = self
            .parpadeo
            .as_ref()
            .filter(|_| parpadeando)
            .map(|parpadeo| (parpadeo.origen, &parpadeo.ojo_cerrado));
        let boca = self
            .boca
            .as_ref()
            .zip(boca)
            .map(|(b, forma)| (b.origen, b.forma(forma)));
        [
            Some((PosicionRetrato { x: 0, y: 0 }, &self.base)),
            rostro,
            ojo,
            boca,
        ]
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PosicionRetrato {
    pub x: usize,
    pub y: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RostroRetrato {
    origen: PosicionRetrato,
    expresiones: BTreeMap<String, GraficoRetrato>,
}

impl RostroRetrato {
    pub fn origen(&self) -> PosicionRetrato {
        self.origen
    }

    pub fn expresion(&self, clave: &str) -> Option<&GraficoRetrato> {
        self.expresiones.get(clave)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParpadeoRetrato {
    origen: PosicionRetrato,
    ojo_cerrado: GraficoRetrato,
    intervalo_ms: u64,
    duracion_ms: u64,
}

impl ParpadeoRetrato {
    pub fn origen(&self) -> PosicionRetrato {
        self.origen
    }

    pub fn ojo_cerrado(&self) -> &GraficoRetrato {
        &self.ojo_cerrado
    }

    pub fn intervalo_ms(&self) -> u64 {
        self.intervalo_ms
    }

    pub fn duracion_ms(&self) -> u64 {
        self.duracion_ms
    }
}

/// Las partes del cuerpo que el dibujante marca en el retrato, carácter por
/// carácter, para saber dónde puede ir el equipo (el casco y la armadura).
/// Una parte que un retrato no marca, simplemente no se dibuja.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ParteCuerpo {
    ArribaDeLaCabeza,
    CostadoDeLaCabeza,
    Cara,
    Mejillas,
    Cuello,
    Pecho,
    /// El de adelante, con el hombro: a la izquierda de la imagen.
    BrazoDerecho,
    /// El de atrás, con el hombro, medio tapado por el pecho: a la derecha.
    BrazoIzquierdo,
    Visera,
    /// La parte de atrás de la cabeza.
    Nuca,
    /// Lo que sobresale hacia atrás desde la nuca, como en el casco romano.
    SaleDeLaNuca,
    ExtensionDeArriba,
    Crin,
}

impl ParteCuerpo {
    /// La letra con que se marca cada parte; `.` es ninguna.
    pub const LETRAS: [(char, ParteCuerpo); 13] = [
        ('A', Self::ArribaDeLaCabeza),
        ('O', Self::CostadoDeLaCabeza),
        ('C', Self::Cara),
        ('M', Self::Mejillas),
        ('U', Self::Cuello),
        ('P', Self::Pecho),
        ('D', Self::BrazoDerecho),
        ('I', Self::BrazoIzquierdo),
        ('V', Self::Visera),
        ('N', Self::Nuca),
        ('T', Self::SaleDeLaNuca),
        ('E', Self::ExtensionDeArriba),
        ('R', Self::Crin),
    ];

    fn desde_letra(letra: char) -> Option<Self> {
        Self::LETRAS.iter().find(|(l, _)| *l == letra).map(|(_, p)| *p)
    }
}

/// Los dibujos de la boca al hablar; la cerrada es la de la base.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FormaBoca {
    Abierta,
    Dientes,
    U,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BocaRetrato {
    origen: PosicionRetrato,
    abierta: GraficoRetrato,
    dientes: GraficoRetrato,
    u: GraficoRetrato,
}

impl BocaRetrato {
    pub fn origen(&self) -> PosicionRetrato {
        self.origen
    }

    pub fn forma(&self, forma: FormaBoca) -> &GraficoRetrato {
        match forma {
            FormaBoca::Abierta => &self.abierta,
            FormaBoca::Dientes => &self.dientes,
            FormaBoca::U => &self.u,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ClaseDiagnosticoContenido {
    AccesoFilesystem,
    RutaFueraDeRaiz,
    FormatoRonInvalido,
    ClaveInvalida,
    Duplicado,
    ReferenciaInvalida,
    ValorInvalido,
    PoliticaLuaInvalida,
    InvarianteDominio,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TipoElementoContenido {
    Objeto,
    Concepto,
    Colectivo,
    Mundo,
    Mapa,
    Lugar,
    Actor,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OrigenDiagnosticoContenido {
    Raiz { ruta: PathBuf },
    Archivo { ruta_relativa: PathBuf },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ElementoDiagnosticoContenido {
    pub tipo: TipoElementoContenido,
    pub clave: Option<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PosicionDiagnosticoContenido {
    Fuente { linea: usize, columna: usize },
    Matriz { x: usize, y: usize },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DiagnosticoContenido {
    clase: ClaseDiagnosticoContenido,
    origen: OrigenDiagnosticoContenido,
    elemento: Option<ElementoDiagnosticoContenido>,
    posicion: Option<PosicionDiagnosticoContenido>,
    detalle: String,
}

impl DiagnosticoContenido {
    pub fn clase(&self) -> ClaseDiagnosticoContenido {
        self.clase
    }
    pub fn origen(&self) -> &OrigenDiagnosticoContenido {
        &self.origen
    }
    pub fn elemento(&self) -> Option<&ElementoDiagnosticoContenido> {
        self.elemento.as_ref()
    }
    pub fn posicion(&self) -> Option<PosicionDiagnosticoContenido> {
        self.posicion
    }
    pub fn detalle(&self) -> &str {
        &self.detalle
    }
}

#[derive(Debug)]
pub struct ErrorContenido {
    diagnosticos: Vec<DiagnosticoContenido>,
}

impl ErrorContenido {
    pub fn diagnosticos(&self) -> &[DiagnosticoContenido] {
        &self.diagnosticos
    }

    fn uno(diagnostico: DiagnosticoContenido) -> Self {
        Self {
            diagnosticos: vec![diagnostico],
        }
    }
}

impl Display for ErrorContenido {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "contenido inválido: {} diagnóstico(s)",
            self.diagnosticos.len()
        )
    }
}

impl Error for ErrorContenido {}

#[derive(Clone)]
pub struct ContenidoValidado {
    interno: Arc<ContenidoValidadoInterno>,
}

struct ContenidoValidadoInterno {
    objetos: Vec<ObjetoInicial>,
    plantilla_mundo: DatosInicialesMundo,
    presentacion: CatalogoPresentacion,
    claves: CatalogoClaves,
    politicas: Vec<PoliticaLuaValidada>,
    eventos: crate::eventos::contenido::Catalogo,
    gente: crate::gente::CatalogoGente,
    clases: crate::clases::CatalogoClases,
    frases: crate::frases::CatalogoFrases,
    jugables: Vec<(IdActor, String)>,
}

impl ContenidoValidado {
    /// Con quiénes se puede jugar, y cómo se los presenta.
    pub(crate) fn jugables(&self) -> &[(IdActor, String)] {
        &self.interno.jugables
    }
    pub(crate) fn eventos(&self) -> &crate::eventos::contenido::Catalogo {
        &self.interno.eventos
    }
    /// Los oficios de la gente de la calle (contrato 15, 4.16).
    pub(crate) fn gente(&self) -> &crate::gente::CatalogoGente {
        &self.interno.gente
    }
    pub(crate) fn clases(&self) -> &crate::clases::CatalogoClases {
        &self.interno.clases
    }
    /// Las frases de la preparación antes del combate (contrato 21, §9).
    pub(crate) fn frases(&self) -> &crate::frases::CatalogoFrases {
        &self.interno.frases
    }
    /// El retrato de un Actor y sus colores (la vista de prueba del equipo).
    pub fn retrato_y_colores(&self, id: IdActor) -> Option<(RetratoActor, ColoresActor)> {
        let actor = self.presentacion().actor(id)?;
        let retrato = actor.retrato()?.clone();
        let colores = actor.colores().unwrap_or_else(|| retrato.colores_calculados());
        Some((retrato, colores))
    }
    /// Identifica los Actores por sus claves estables de contenido.
    pub fn claves_actores(&self) -> impl Iterator<Item = (IdActor, &str)> {
        self.interno
            .claves
            .claves_por_actor
            .iter()
            .map(|(id, clave)| (*id, clave.as_str()))
    }

    pub(crate) fn instanciar_estado(
        &self,
    ) -> Result<(Mundo, EstadoMapa), ErrorInstanciarContenido> {
        let mundo = Mundo::nuevo_con_elementos(
            self.interno.plantilla_mundo.clone(),
            self.interno.presentacion.conceptos.len(),
            self.interno.objetos.clone(),
        )
        .map_err(ErrorInstanciarContenido::Mundo)?;
        let mapa = self.interno.presentacion.instanciar_mapa();
        if mundo.id_mapa() != mapa.id() {
            return Err(ErrorInstanciarContenido::MapaNoCorresponde {
                esperado: mundo.id_mapa(),
                encontrado: mapa.id(),
            });
        }
        Ok((mundo, mapa))
    }

    pub(crate) fn presentacion(&self) -> &CatalogoPresentacion {
        &self.interno.presentacion
    }
    pub(crate) fn claves(&self) -> &CatalogoClaves {
        &self.interno.claves
    }
    pub(crate) fn politicas(&self) -> &[PoliticaLuaValidada] {
        &self.interno.politicas
    }
}

#[derive(Debug)]
pub(crate) enum ErrorInstanciarContenido {
    Mundo(desert_tiger_core::ErrorConstruirMundo),
    MapaNoCorresponde {
        esperado: IdMapa,
        encontrado: IdMapa,
    },
}

impl Display for ErrorInstanciarContenido {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Mundo(error) => write!(formatter, "el Mundo no pudo construirse: {error}"),
            Self::MapaNoCorresponde {
                esperado,
                encontrado,
            } => write!(
                formatter,
                "el mapa no corresponde al Mundo: esperado {esperado:?}, encontrado {encontrado:?}"
            ),
        }
    }
}

#[derive(Clone)]
struct PlantillaMapa {
    id: IdMapa,
    ancho: usize,
    alto: usize,
    celdas_iniciales: Vec<ClaveTipoTile>,
    alturas: Vec<u16>,
    vision: ParametrosVision,
    tipos_declarados: BTreeSet<ClaveTipoTile>,
}

pub(crate) struct CatalogoPresentacion {
    objetos: Vec<PresentacionObjeto>,
    mapa: PlantillaMapa,
    lugares: Vec<PresentacionLugar>,
    actores: Vec<PresentacionActor>,
    conceptos: Vec<PresentacionConcepto>,
    colectivos: Vec<PresentacionColectivo>,
    pub(crate) caracteristicas: BTreeMap<String, DescripcionCaracteristica>,
}

/// Ilustración estática de un Lugar, disponible para cualquier frontend.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ArteLugar {
    grafico: GraficoRetrato,
    compacto: Option<GraficoRetrato>,
}

impl ArteLugar {
    pub fn grafico_para_ancho(&self, ancho: usize) -> &GraficoRetrato {
        if ancho < self.grafico.ancho()
            && let Some(compacto) = &self.compacto
        {
            return compacto;
        }
        &self.grafico
    }

    pub fn ancho(&self) -> usize {
        self.grafico.ancho()
    }

    pub fn alto(&self) -> usize {
        self.grafico.alto()
    }

    pub fn celdas(&self) -> &[CeldaRetrato] {
        self.grafico.celdas()
    }
}

pub(crate) struct PresentacionLugar {
    id: IdLugar,
    nombre: String,
    nombre_abreviado: String,
    simbolo: Option<char>,
    descripcion: String,
    arte: Option<ArteLugar>,
    coordenada_central: Option<CoordenadaMapa>,
    coordenadas_rotulo: Vec<CoordenadaMapa>,
}

pub(crate) struct PresentacionColectivo {
    id: IdColectivo,
    nombre: String,
    descripcion: String,
}
impl PresentacionColectivo {
    pub(crate) fn nombre(&self) -> &str {
        &self.nombre
    }
    pub(crate) fn descripcion(&self) -> &str {
        &self.descripcion
    }
}

pub(crate) struct PresentacionObjeto {
    pub id: IdObjeto,
    pub nombre: String,
    pub descripcion: String,
}
impl PresentacionObjeto {
    pub fn nombre(&self) -> &str {
        &self.nombre
    }
    pub fn descripcion(&self) -> &str {
        &self.descripcion
    }
}
pub(crate) struct PresentacionConcepto {
    id: IdConcepto,
    nombre: String,
    descripcion: String,
}
impl PresentacionConcepto {
    pub(crate) fn nombre(&self) -> &str {
        &self.nombre
    }
    pub(crate) fn descripcion(&self) -> &str {
        &self.descripcion
    }
}

pub(crate) struct PresentacionActor {
    id: IdActor,
    nombre: String,
    biografia: String,
    retrato: Option<RetratoActor>,
    colores: Option<ColoresActor>,
    voz: VozActor,
}

impl CatalogoPresentacion {
    pub fn objeto(&self, id: IdObjeto) -> Option<&PresentacionObjeto> {
        self.objetos.get(id.indice()?).filter(|o| o.id == id)
    }
    pub(crate) fn colectivo(&self, id: IdColectivo) -> Option<&PresentacionColectivo> {
        self.colectivos.get(id.indice()?).filter(|c| c.id == id)
    }
    pub(crate) fn concepto(&self, id: IdConcepto) -> Option<&PresentacionConcepto> {
        self.conceptos.get(id.indice()?).filter(|c| c.id == id)
    }

    pub(crate) fn lugares(&self) -> &[PresentacionLugar] {
        &self.lugares
    }
    #[allow(dead_code)]
    pub(crate) fn actores(&self) -> &[PresentacionActor] {
        &self.actores
    }
    #[allow(dead_code)]
    pub(crate) fn lugar(&self, id: IdLugar) -> Option<&PresentacionLugar> {
        self.lugares
            .get(id.indice()?)
            .filter(|lugar| lugar.id == id)
    }
    pub(crate) fn actor(&self, id: IdActor) -> Option<&PresentacionActor> {
        self.actores
            .get(id.indice()?)
            .filter(|actor| actor.id == id)
    }
    fn instanciar_mapa(&self) -> EstadoMapa {
        EstadoMapa {
            id: self.mapa.id,
            ancho: self.mapa.ancho,
            alto: self.mapa.alto,
            celdas: self.mapa.celdas_iniciales.clone(),
            alturas: self.mapa.alturas.clone(),
            vision: self.mapa.vision,
            tipos_declarados: self.mapa.tipos_declarados.clone(),
        }
    }
}

impl PresentacionLugar {
    pub(crate) fn descripcion(&self) -> &str {
        &self.descripcion
    }
    pub(crate) fn arte(&self) -> Option<&ArteLugar> {
        self.arte.as_ref()
    }
    pub(crate) fn id(&self) -> IdLugar {
        self.id
    }
    pub(crate) fn nombre(&self) -> &str {
        &self.nombre
    }
    pub(crate) fn nombre_abreviado(&self) -> &str {
        &self.nombre_abreviado
    }
    pub(crate) fn simbolo(&self) -> Option<char> {
        self.simbolo
    }
    pub(crate) fn coordenada_central(&self) -> Option<CoordenadaMapa> {
        self.coordenada_central
    }
    pub(crate) fn coordenadas_rotulo(&self) -> &[CoordenadaMapa] {
        &self.coordenadas_rotulo
    }
}

impl PresentacionActor {
    pub(crate) fn nombre(&self) -> &str {
        &self.nombre
    }
    pub(crate) fn biografia(&self) -> &str {
        &self.biografia
    }
    #[allow(dead_code)]
    pub(crate) fn id(&self) -> IdActor {
        self.id
    }
    pub(crate) fn retrato(&self) -> Option<&RetratoActor> {
        self.retrato.as_ref()
    }
    /// Los colores escritos a mano en el archivo, si los hay.
    pub(crate) fn colores(&self) -> Option<ColoresActor> {
        self.colores
    }
    pub(crate) fn voz(&self) -> VozActor {
        self.voz
    }
}

pub(crate) struct EstadoMapa {
    id: IdMapa,
    ancho: usize,
    alto: usize,
    celdas: Vec<ClaveTipoTile>,
    alturas: Vec<u16>,
    vision: ParametrosVision,
    tipos_declarados: BTreeSet<ClaveTipoTile>,
}

impl EstadoMapa {
    pub(crate) fn alturas(&self) -> &[u16] {
        &self.alturas
    }
    pub(crate) fn parametros_vision(&self) -> ParametrosVision {
        self.vision
    }

    pub(crate) fn id(&self) -> IdMapa {
        self.id
    }
    pub(crate) fn ancho(&self) -> usize {
        self.ancho
    }
    pub(crate) fn alto(&self) -> usize {
        self.alto
    }
    pub(crate) fn celdas(&self) -> &[ClaveTipoTile] {
        &self.celdas
    }
    pub(crate) fn tipos_declarados(&self) -> impl ExactSizeIterator<Item = &ClaveTipoTile> + '_ {
        self.tipos_declarados.iter()
    }
    #[allow(dead_code)]
    pub(crate) fn tipo_en(&self, coordenada: CoordenadaMapa) -> Option<&ClaveTipoTile> {
        if coordenada.x >= self.ancho || coordenada.y >= self.alto {
            return None;
        }
        let indice = coordenada
            .y
            .checked_mul(self.ancho)?
            .checked_add(coordenada.x)?;
        self.celdas.get(indice)
    }
    #[allow(dead_code)]
    pub(crate) fn cambiar_tipo(
        &mut self,
        coordenada: CoordenadaMapa,
        nuevo_tipo: ClaveTipoTile,
    ) -> Result<(), ErrorCambiarTile> {
        if coordenada.x >= self.ancho || coordenada.y >= self.alto {
            return Err(ErrorCambiarTile::CoordenadaFueraDeLimites {
                coordenada,
                ancho: self.ancho,
                alto: self.alto,
            });
        }
        if !self.tipos_declarados.contains(&nuevo_tipo) {
            return Err(ErrorCambiarTile::TipoNoDeclarado { tipo: nuevo_tipo });
        }
        let indice = coordenada
            .y
            .checked_mul(self.ancho)
            .and_then(|base| base.checked_add(coordenada.x))
            .ok_or(ErrorCambiarTile::CoordenadaFueraDeLimites {
                coordenada,
                ancho: self.ancho,
                alto: self.alto,
            })?;
        self.celdas[indice] = nuevo_tipo;
        Ok(())
    }
}

#[allow(dead_code)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum ErrorCambiarTile {
    CoordenadaFueraDeLimites {
        coordenada: CoordenadaMapa,
        ancho: usize,
        alto: usize,
    },
    TipoNoDeclarado {
        tipo: ClaveTipoTile,
    },
}

pub(crate) struct CatalogoClaves {
    objetos_por_clave: BTreeMap<String, IdObjeto>,
    claves_por_objeto: BTreeMap<IdObjeto, String>,
    colectivos_por_clave: BTreeMap<String, IdColectivo>,
    claves_por_colectivo: BTreeMap<IdColectivo, String>,
    actores_por_clave: BTreeMap<String, IdActor>,
    claves_por_actor: BTreeMap<IdActor, String>,
    lugares_por_clave: BTreeMap<String, IdLugar>,
    claves_por_lugar: BTreeMap<IdLugar, String>,
    conceptos_por_clave: BTreeMap<String, IdConcepto>,
    claves_por_concepto: BTreeMap<IdConcepto, String>,
}

impl CatalogoClaves {
    pub fn objeto_por_clave(&self, k: &str) -> Option<IdObjeto> {
        self.objetos_por_clave.get(k).copied()
    }
    pub fn clave_objeto(&self, id: IdObjeto) -> Option<&str> {
        self.claves_por_objeto.get(&id).map(String::as_str)
    }
    pub(crate) fn colectivo_por_clave(&self, k: &str) -> Option<IdColectivo> {
        self.colectivos_por_clave.get(k).copied()
    }
    pub(crate) fn clave_colectivo(&self, id: IdColectivo) -> Option<&str> {
        self.claves_por_colectivo.get(&id).map(String::as_str)
    }
    pub(crate) fn concepto_por_clave(&self, clave: &str) -> Option<IdConcepto> {
        self.conceptos_por_clave.get(clave).copied()
    }
    pub(crate) fn clave_concepto(&self, id: IdConcepto) -> Option<&str> {
        self.claves_por_concepto.get(&id).map(String::as_str)
    }

    pub(crate) fn actor_por_clave(&self, s: &str) -> Option<IdActor> {
        self.actores_por_clave.get(s).copied()
    }
    pub(crate) fn lugar_por_clave(&self, s: &str) -> Option<IdLugar> {
        self.lugares_por_clave.get(s).copied()
    }
    pub(crate) fn clave_actor(&self, actor: IdActor) -> Option<&str> {
        self.claves_por_actor.get(&actor).map(String::as_str)
    }

    pub(crate) fn clave_lugar(&self, lugar: IdLugar) -> Option<&str> {
        self.claves_por_lugar.get(&lugar).map(String::as_str)
    }
}

impl ResolucionClavesLua for CatalogoClaves {
    fn clave_actor(&self, actor: IdActor) -> Option<&str> {
        self.clave_actor(actor)
    }

    fn clave_lugar(&self, lugar: IdLugar) -> Option<&str> {
        self.clave_lugar(lugar)
    }
    fn lugar_por_clave(&self, clave: &str) -> Option<IdLugar> {
        self.lugares_por_clave.get(clave).copied()
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MundoDto {
    #[serde(default)]
    objetos: Vec<String>,
    #[serde(default)]
    colectivos: Vec<String>,
    #[serde(default)]
    conceptos: Vec<String>,
    mapa: String,
    lugares: Vec<String>,
    actores: Vec<String>,
    actor_jugador: String,
    companeros_iniciales: Vec<String>,
    /// Con quiénes se puede jugar, y cómo se los presenta.
    #[serde(default)]
    jugables: Vec<(String, String)>,
    fecha_inicial: FechaDto,
    variables_globales: VariablesGlobalesDto,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FechaDto {
    anio: u64,
    mes: u64,
    dia: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct VariablesGlobalesDto {
    booleanas: Vec<GlobalBooleanaDto>,
    enteras: Vec<GlobalEnteraDto>,
    textos: Vec<GlobalTextoDto>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GlobalBooleanaDto {
    clave: String,
    valor: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GlobalEnteraDto {
    clave: String,
    valor: i128,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GlobalTextoDto {
    clave: String,
    valor: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MapaDto {
    clave: String,
    leyenda: LeyendaDto,
    matriz: String,
    alturas: AlturasMapaDto,
    #[serde(default)]
    vision: ParametrosVision,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AlturasMapaDto {
    leyenda: LeyendaAlturasDto,
    matriz: String,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ParametrosVision {
    pub radio: u16,
    pub altura_observador: u16,
}
impl Default for ParametrosVision {
    fn default() -> Self {
        Self {
            radio: 32,
            altura_observador: 1,
        }
    }
}
struct LeyendaAlturasDto(Vec<(char, u16)>);
impl<'de> Deserialize<'de> for LeyendaAlturasDto {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Visitante;
        impl<'de> Visitor<'de> for Visitante {
            type Value = LeyendaAlturasDto;
            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("un mapa de símbolos a alturas")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut acceso: A) -> Result<Self::Value, A::Error> {
                let mut entradas = Vec::new();
                while let Some(entrada) = acceso.next_entry()? {
                    entradas.push(entrada);
                }
                Ok(LeyendaAlturasDto(entradas))
            }
        }
        deserializer.deserialize_map(Visitante)
    }
}

struct LeyendaDto {
    entradas: Vec<(char, String)>,
}

impl<'de> Deserialize<'de> for LeyendaDto {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Visitante;
        impl<'de> Visitor<'de> for Visitante {
            type Value = LeyendaDto;
            fn expecting(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
                formatter.write_str("un mapa de símbolos a tipos visuales")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut acceso: A) -> Result<Self::Value, A::Error> {
                let mut entradas = Vec::new();
                while let Some(entrada) = acceso.next_entry::<char, String>()? {
                    entradas.push(entrada);
                }
                Ok(LeyendaDto { entradas })
            }
        }
        deserializer.deserialize_map(Visitante)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LugarDto {
    clave: String,
    nombre: String,
    #[serde(default)]
    nombre_abreviado: String,
    #[serde(default)]
    simbolo: String,
    #[serde(default)]
    descripcion: String,
    #[serde(default)]
    arte: Option<ArteLugarDto>,
    caracteristicas: Vec<String>,
    relaciones: Vec<DeclaracionRelacionDto>,
    #[serde(default)]
    fuera_del_mapa: bool,
    #[serde(default, deserialize_with = "coordenada_opcional")]
    coordenada_central: Option<CoordenadaDto>,
    #[serde(default)]
    coordenadas_rotulo: Vec<CoordenadaDto>,
}

// Conserva el formato `(x: ..., y: ...)` de los lugares cartografiados.
fn coordenada_opcional<'de, D: Deserializer<'de>>(d: D) -> Result<Option<CoordenadaDto>, D::Error> {
    CoordenadaDto::deserialize(d).map(Some)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CoordenadaDto {
    x: u64,
    y: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ObjetoDto {
    clave: String,
    nombre: String,
    descripcion: String,
    #[serde(default)]
    caracteristicas: Vec<String>,
    #[serde(default)]
    relaciones: Vec<DeclaracionRelacionDto>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ActorDto {
    clave: String,
    nombre: String,
    #[serde(default)]
    biografia: String,
    #[serde(default, deserialize_with = "ubicacion_actor_opcional")]
    ubicacion_inicial: Option<UbicacionInicialDto>,
    caracteristicas: Vec<String>,
    relaciones: Vec<DeclaracionRelacionDto>,
    #[serde(deserialize_with = "deserializar_opcion_requerida")]
    retrato: Option<RetratoDto>,
    /// Escritos a mano; si faltan se calculan del retrato (PLAN-2026-104).
    #[serde(default)]
    colores: Option<ColoresActorDto>,
    /// Una de `VozBase::TODAS`; si falta, se elige sola (PLAN-2026-104).
    #[serde(default)]
    voz: Option<String>,
    politica: PoliticaDto,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ColoresActorDto {
    principal: String,
    secundario: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
enum UbicacionInicialDto {
    EnColectivo(String),
    EnLugar(String),
    FueraDelEscenario,
}

fn ubicacion_actor_opcional<'de, D: Deserializer<'de>>(
    d: D,
) -> Result<Option<UbicacionInicialDto>, D::Error> {
    UbicacionInicialDto::deserialize(d).map(Some)
}
fn deserializar_opcion_requerida<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RetratoDto {
    paleta: PaletaRetratoDto,
    base: GraficoRetratoDto,
    #[serde(default)]
    rostro: Option<RostroRetratoDto>,
    #[serde(default)]
    parpadeo: Option<ParpadeoRetratoDto>,
    #[serde(default)]
    boca: Option<BocaRetratoDto>,
    /// Una grilla del tamaño de la base: la letra de la parte del cuerpo de
    /// cada carácter (`ParteCuerpo::LETRAS`), o `.` si no es ninguna.
    #[serde(default)]
    partes_del_cuerpo: Option<String>,
    /// El color de la piel, para la mano que agarra el arma; si falta, se
    /// calcula de la cara.
    #[serde(default)]
    piel: Option<String>,
    /// Con el casco en la mano usa el genérico y no el suyo recortado: por
    /// ejemplo, si el casco tiene un agujero para el turbante.
    #[serde(default)]
    casco_generico: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ArteLugarDto {
    #[serde(default)]
    paleta: PaletaRetratoDto,
    base: GraficoRetratoDto,
    #[serde(default)]
    compacto: Option<GraficoRetratoDto>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RostroRetratoDto {
    origen: CoordenadaDto,
    expresiones: ExpresionesRetratoDto,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BocaRetratoDto {
    origen: CoordenadaDto,
    abierta: GraficoRetratoDto,
    dientes: GraficoRetratoDto,
    u: GraficoRetratoDto,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ParpadeoRetratoDto {
    origen: CoordenadaDto,
    ojo_cerrado: GraficoRetratoDto,
    #[serde(default = "intervalo_parpadeo")]
    intervalo_ms: u64,
    #[serde(default = "duracion_parpadeo")]
    duracion_ms: u64,
}

fn intervalo_parpadeo() -> u64 {
    4500
}

fn duracion_parpadeo() -> u64 {
    250
}

struct ExpresionesRetratoDto(Vec<(String, GraficoRetratoDto)>);

impl<'de> Deserialize<'de> for ExpresionesRetratoDto {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Visitante;
        impl<'de> Visitor<'de> for Visitante {
            type Value = ExpresionesRetratoDto;
            fn expecting(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
                formatter.write_str("un mapa de expresiones de rostro")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut acceso: A) -> Result<Self::Value, A::Error> {
                let mut entradas = Vec::new();
                while let Some(entrada) = acceso.next_entry()? {
                    entradas.push(entrada);
                }
                Ok(ExpresionesRetratoDto(entradas))
            }
        }
        deserializer.deserialize_map(Visitante)
    }
}

#[derive(Default)]
struct PaletaRetratoDto(Vec<(char, EstiloCeldaRetratoDto)>);

impl<'de> Deserialize<'de> for PaletaRetratoDto {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Visitante;
        impl<'de> Visitor<'de> for Visitante {
            type Value = PaletaRetratoDto;

            fn expecting(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
                formatter.write_str("un mapa de claves de estilo de retrato")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut acceso: A) -> Result<Self::Value, A::Error> {
                let mut entradas = Vec::new();
                while let Some(entrada) = acceso.next_entry::<char, EstiloCeldaRetratoDto>()? {
                    entradas.push(entrada);
                }
                Ok(PaletaRetratoDto(entradas))
            }
        }
        deserializer.deserialize_map(Visitante)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EstiloCeldaRetratoDto {
    frente: String,
    fondo: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GraficoRetratoDto {
    arte: String,
    estilos: Option<String>,
}

#[derive(Deserialize)]
enum PoliticaDto {
    Ninguna,
    Lua(String),
}

#[derive(Deserialize)]
enum TipoRelacionDto {
    GuardadoEn,
    ApresadoEn,
    LlevadoPor,
    Desea,
    Debe,
    Necesita,
    EsLlamadoA,
    Gobierna,
    EnemigoDe,
    PactoCon,
    AmigoDe,
    PrisioneroDe,
    LiberadoDe,
    SalvadoPor,
    TratosCon,
    ComerciaCon,
    HermanoDeLeche,
    AyudaInteresada,
    DesconfiaDe,
    Sirviente,
    GuardiaDe,
    PerteneceA,
    EsclavoDe,
    Padre,
    Madre,
    MatadoPor,
    HeridoPor,
    IncendiadoPor,
    LeTemeA,
    SigueLaHistoriaDe,
    Conectado,
    Abarca,
    OrigenDe,
    AfluenteDe,
    Bloquea,
    Vende,
    Compra,
    Conoce,
}

#[derive(Deserialize)]
enum DestinoRelacionDto {
    Objeto(String),
    Colectivo(String),
    Concepto(String),
    Lugar(String),
    Actor(String),
}

fn mercancia_opcional<'de, D: Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    String::deserialize(d).map(Some)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DeclaracionRelacionDto {
    #[serde(default, deserialize_with = "mercancia_opcional")]
    mercancia: Option<String>,
    tipo: TipoRelacionDto,
    destino: DestinoRelacionDto,
}

struct MapaValidado {
    plantilla: PlantillaMapa,
}
struct LugarValidado {
    inicial: LugarInicial,
    presentacion: PresentacionLugar,
    relaciones: Vec<RelacionDeclarada>,
}
struct ActorValidado {
    inicial: ActorInicial,
    presentacion: PresentacionActor,
    politica: Option<PoliticaLuaValidada>,
    relaciones: Vec<RelacionDeclarada>,
}

struct RelacionDeclarada {
    inicial: RelacionInicial,
    ruta: PathBuf,
    tipo_elemento: TipoElementoContenido,
    clave_elemento: String,
    posicion: usize,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ColectivoDto {
    clave: String,
    nombre: String,
    descripcion: String,
    ubicacion_inicial: UbicacionInicialDto,
    #[serde(default)]
    caracteristicas: Vec<String>,
    #[serde(default)]
    lider: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ConceptoDto {
    clave: String,
    nombre: String,
    descripcion: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CatalogoCaracteristicasDto {
    entradas: Vec<DescripcionCaracteristicaDto>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DescripcionCaracteristicaDto {
    clave: String,
    nombre: String,
    #[serde(default, deserialize_with = "texto_optativo")]
    descripcion: Option<String>,
}
/// Un texto que puede faltar: presente, se escribe suelto, sin `Some`.
pub(crate) fn texto_optativo<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<String>, D::Error> {
    <String as Deserialize>::deserialize(d).map(Some)
}
pub(crate) struct DescripcionCaracteristica {
    pub(crate) nombre: String,
    /// Optativa: sin ella, la ficha dice «Sin descripción disponible».
    pub(crate) descripcion: Option<String>,
}

pub(crate) fn validar_texto_presentacion(
    texto: &str,
    multilinea: bool,
    requerido: bool,
) -> Result<String, String> {
    let normalizado = texto.replace("\r\n", "\n");
    if normalizado
        .chars()
        .any(|c| c.is_control() && !(multilinea && c == '\n'))
    {
        return Err("contiene controles no permitidos".into());
    }
    if requerido && normalizado.trim().is_empty() {
        return Err("no puede estar vacío".into());
    }
    Ok(normalizado)
}

fn error_catalogo(clase: ClaseDiagnosticoContenido, detalle: String) -> ErrorContenido {
    ErrorContenido::uno(DiagnosticoContenido {
        clase,
        origen: OrigenDiagnosticoContenido::Archivo {
            ruta_relativa: PathBuf::from("caracteristicas.ron"),
        },
        elemento: None,
        posicion: None,
        detalle: sanear(&detalle),
    })
}

fn cargar_catalogo_caracteristicas(
    raiz: &Path,
) -> Result<BTreeMap<String, DescripcionCaracteristica>, ErrorContenido> {
    let ruta = Path::new("caracteristicas.ron");
    match fs::symlink_metadata(raiz.join(ruta)) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
        Err(e) => {
            return Err(error_catalogo(
                ClaseDiagnosticoContenido::AccesoFilesystem,
                e.to_string(),
            ));
        }
        Ok(_) => {}
    }
    let dto: CatalogoCaracteristicasDto = leer_ron(raiz, ruta, TipoElementoContenido::Mundo, None)
        .map_err(|mut error| {
            for d in &mut error.diagnosticos {
                d.elemento = None;
            }
            error
        })?;
    validar_catalogo_caracteristicas(dto)
}
fn validar_catalogo_caracteristicas(
    dto: CatalogoCaracteristicasDto,
) -> Result<BTreeMap<String, DescripcionCaracteristica>, ErrorContenido> {
    let mut resultado = BTreeMap::new();
    for entrada in dto.entradas {
        let error = |detalle| {
            error_catalogo(
                ClaseDiagnosticoContenido::ValorInvalido,
                format!("característica {}: {detalle}", entrada.clave),
            )
        };
        Caracteristica::nueva(entrada.clave.clone()).map_err(|e| error(e.to_string()))?;
        let nombre = validar_texto_presentacion(&entrada.nombre, false, true).map_err(error)?;
        let descripcion = entrada
            .descripcion
            .as_deref()
            .map(|d| validar_texto_presentacion(d, true, true))
            .transpose()
            .map_err(error)?;
        let clave = entrada.clave.clone();
        if resultado
            .insert(
                entrada.clave,
                DescripcionCaracteristica {
                    nombre,
                    descripcion,
                },
            )
            .is_some()
        {
            return Err(error_catalogo(
                ClaseDiagnosticoContenido::ValorInvalido,
                format!("clave duplicada en caracteristicas.ron: {clave}"),
            ));
        }
    }
    Ok(resultado)
}

/// Carga un retrato independiente con el mismo formato y validación del Actor.
pub fn cargar_retrato(ruta: &Path) -> Result<RetratoActor, ErrorContenido> {
    let clave = ruta
        .file_stem()
        .and_then(|nombre| nombre.to_str())
        .unwrap_or("retrato");
    let texto = fs::read_to_string(ruta).map_err(|error| {
        error_archivo(
            ruta,
            TipoElementoContenido::Actor,
            Some(clave),
            ClaseDiagnosticoContenido::AccesoFilesystem,
            None,
            format!("no se pudo leer UTF-8: {}", sanear(&error.to_string())),
        )
    })?;
    let dto = deserializar_ron(&texto, ruta, TipoElementoContenido::Actor, Some(clave))?;
    validar_retrato(dto, ruta, clave)
}

/// Valida un documento de actor sin resolver sus referencias contra un mundo.
pub fn validar_documento_actor(texto: &str, ruta: &Path) -> Result<(), ErrorContenido> {
    let tipo = TipoElementoContenido::Actor;
    let dto: ActorDto = deserializar_ron(texto, ruta, tipo, None)?;
    let error = |detalle| {
        error_archivo(
            ruta,
            tipo,
            Some(&dto.clave),
            ClaseDiagnosticoContenido::ValorInvalido,
            None,
            detalle,
        )
    };
    validar_clave_externa(&dto.clave).map_err(&error)?;
    validar_texto_presentacion(&dto.nombre, false, true)
        .map_err(|detalle| error(format!("nombre: {detalle}")))?;
    validar_texto_presentacion(&dto.biografia, true, false)
        .map_err(|detalle| error(format!("biografia: {detalle}")))?;
    if let Some(retrato) = dto.retrato {
        validar_retrato(retrato, ruta, &dto.clave)?;
    }
    Ok(())
}

pub fn cargar_contenido(raiz: &Path) -> Result<ContenidoValidado, ErrorContenido> {
    let raiz_canonica = fs::canonicalize(raiz).map_err(|error| {
        ErrorContenido::uno(diagnostico_raiz(
            raiz,
            ClaseDiagnosticoContenido::AccesoFilesystem,
            format!(
                "no se pudo resolver la raíz: {}",
                sanear(&error.to_string())
            ),
        ))
    })?;
    if !raiz_canonica.is_dir() {
        return Err(ErrorContenido::uno(diagnostico_raiz(
            raiz,
            ClaseDiagnosticoContenido::AccesoFilesystem,
            "la raíz de contenido no es un directorio".to_owned(),
        )));
    }

    let mundo: MundoDto = leer_ron(
        &raiz_canonica,
        Path::new("world.ron"),
        TipoElementoContenido::Mundo,
        None,
    )?;
    if !mundo.objetos.is_empty() {
        validar_lista_claves(&mundo.objetos, "objetos", &raiz_canonica)?;
    }
    validar_lista_claves(&mundo.lugares, "lugares", &raiz_canonica)?;
    validar_lista_claves(&mundo.actores, "actores", &raiz_canonica)?;
    if !mundo.colectivos.is_empty() {
        validar_lista_claves(&mundo.colectivos, "colectivos", &raiz_canonica)?;
    }
    if !mundo.conceptos.is_empty() {
        validar_lista_claves(&mundo.conceptos, "conceptos", &raiz_canonica)?;
    }
    // Se puede empezar solo.
    if !mundo.companeros_iniciales.is_empty() {
        validar_lista_claves(
            &mundo.companeros_iniciales,
            "companeros_iniciales",
            &raiz_canonica,
        )?;
    }
    validar_clave_externa(&mundo.mapa)
        .map_err(|detalle| error_mundo(ClaseDiagnosticoContenido::ClaveInvalida, detalle))?;

    let id_mapa = IdMapa::desde_posicion(0).map_err(|error| {
        error_mundo(
            ClaseDiagnosticoContenido::InvarianteDominio,
            error.to_string(),
        )
    })?;
    let mapa_ruta = PathBuf::from("maps").join(format!("{}.ron", mundo.mapa));
    let mapa_dto: MapaDto = leer_ron(
        &raiz_canonica,
        &mapa_ruta,
        TipoElementoContenido::Mapa,
        Some(&mundo.mapa),
    )?;
    let mapa = validar_mapa(mapa_dto, &mundo.mapa, id_mapa, &mapa_ruta)?;

    let mut lugares_por_clave = BTreeMap::new();
    let mut claves_por_lugar = BTreeMap::new();
    for (posicion, clave) in mundo.lugares.iter().enumerate() {
        let id = IdLugar::desde_posicion(posicion).map_err(|error| {
            error_mundo(
                ClaseDiagnosticoContenido::InvarianteDominio,
                error.to_string(),
            )
        })?;
        lugares_por_clave.insert(clave.clone(), id);
        claves_por_lugar.insert(id, clave.clone());
    }
    let mut actores_por_clave = BTreeMap::new();
    let mut claves_por_actor = BTreeMap::new();
    for (posicion, clave) in mundo.actores.iter().enumerate() {
        let id = IdActor::desde_posicion(posicion).map_err(|error| {
            error_mundo(
                ClaseDiagnosticoContenido::InvarianteDominio,
                error.to_string(),
            )
        })?;
        actores_por_clave.insert(clave.clone(), id);
        claves_por_actor.insert(id, clave.clone());
    }
    let mut conceptos_por_clave = BTreeMap::new();
    let mut claves_por_concepto = BTreeMap::new();
    let mut conceptos = Vec::new();
    for (posicion, clave) in mundo.conceptos.iter().enumerate() {
        let id = IdConcepto::desde_posicion(posicion).map_err(|e| {
            error_mundo(ClaseDiagnosticoContenido::InvarianteDominio, e.to_string())
        })?;
        let ruta = PathBuf::from("concepts").join(format!("{clave}.ron"));
        let dto: ConceptoDto = leer_ron(
            &raiz_canonica,
            &ruta,
            TipoElementoContenido::Concepto,
            Some(clave),
        )?;
        validar_clave_y_archivo(&dto.clave, clave, &ruta, TipoElementoContenido::Concepto)?;
        let texto = |valor: &str, multilinea| {
            validar_texto_presentacion(valor, multilinea, true).map_err(|detalle| {
                error_archivo(
                    &ruta,
                    TipoElementoContenido::Concepto,
                    Some(clave),
                    ClaseDiagnosticoContenido::ValorInvalido,
                    None,
                    detalle,
                )
            })
        };
        conceptos.push(PresentacionConcepto {
            id,
            nombre: texto(&dto.nombre, false)?,
            descripcion: texto(&dto.descripcion, true)?,
        });
        conceptos_por_clave.insert(clave.clone(), id);
        claves_por_concepto.insert(id, clave.clone());
    }
    let mut colectivos_por_clave = BTreeMap::new();
    let mut claves_por_colectivo = BTreeMap::new();
    for (posicion, clave) in mundo.colectivos.iter().enumerate() {
        let id = IdColectivo::desde_posicion(posicion).map_err(|e| {
            error_mundo(ClaseDiagnosticoContenido::InvarianteDominio, e.to_string())
        })?;
        colectivos_por_clave.insert(clave.clone(), id);
        claves_por_colectivo.insert(id, clave.clone());
    }
    let objetos_por_clave = mundo
        .objetos
        .iter()
        .enumerate()
        .map(|(i, k)| {
            Ok((
                k.clone(),
                IdObjeto::desde_posicion(i).map_err(|e| {
                    error_mundo(ClaseDiagnosticoContenido::InvarianteDominio, e.to_string())
                })?,
            ))
        })
        .collect::<Result<BTreeMap<_, _>, ErrorContenido>>()?;
    let claves_por_objeto = objetos_por_clave
        .iter()
        .map(|(k, v)| (*v, k.clone()))
        .collect();
    let claves = CatalogoClaves {
        objetos_por_clave,
        claves_por_objeto,
        colectivos_por_clave,
        claves_por_colectivo,
        actores_por_clave,
        claves_por_actor,
        lugares_por_clave,
        claves_por_lugar,
        conceptos_por_clave,
        claves_por_concepto,
    };

    let mut lugares = Vec::with_capacity(mundo.lugares.len());
    for (posicion, clave) in mundo.lugares.iter().enumerate() {
        let ruta = PathBuf::from("places").join(format!("{clave}.ron"));
        let dto: LugarDto = leer_ron(
            &raiz_canonica,
            &ruta,
            TipoElementoContenido::Lugar,
            Some(clave),
        )?;
        lugares.push(validar_lugar(
            dto,
            clave,
            IdLugar::desde_posicion(posicion).expect("la posición ya se validó"),
            mapa.plantilla.ancho,
            mapa.plantilla.alto,
            &claves,
            &ruta,
        )?);
    }

    let jugador = claves
        .actores_por_clave
        .get(&mundo.actor_jugador)
        .copied()
        .ok_or_else(|| {
            error_mundo(
                ClaseDiagnosticoContenido::ReferenciaInvalida,
                format!(
                    "actor_jugador desconocido: {}",
                    sanear(&mundo.actor_jugador)
                ),
            )
        })?;
    let companeros = resolver_actores(&mundo.companeros_iniciales, &claves)?;
    let (quienes, dichos): (Vec<_>, Vec<_>) = mundo.jugables.iter().cloned().unzip();
    let jugables = resolver_actores(&quienes, &claves)?
        .into_iter()
        .zip(dichos)
        .collect();
    if companeros.contains(&jugador) {
        return Err(error_mundo(
            ClaseDiagnosticoContenido::ReferenciaInvalida,
            "el jugador no puede integrar companeros_iniciales".to_owned(),
        ));
    }

    let mut actores = Vec::with_capacity(mundo.actores.len());
    for (posicion, clave) in mundo.actores.iter().enumerate() {
        let ruta = PathBuf::from("actors").join(format!("{clave}.ron"));
        let dto: ActorDto = leer_ron(
            &raiz_canonica,
            &ruta,
            TipoElementoContenido::Actor,
            Some(clave),
        )?;
        let id = IdActor::desde_posicion(posicion).expect("la posición ya se validó");
        let requiere_retrato = id == jugador || companeros.contains(&id);
        actores.push(validar_actor(
            dto,
            clave,
            id,
            requiere_retrato,
            &claves,
            &ruta,
        )?);
    }

    let mut objetos = Vec::new();
    let mut presentacion_objetos = Vec::new();
    let mut relaciones_objetos = Vec::new();
    for clave in &mundo.objetos {
        let ruta = PathBuf::from("objects").join(format!("{clave}.ron"));
        let dto: ObjetoDto = leer_ron(
            &raiz_canonica,
            &ruta,
            TipoElementoContenido::Objeto,
            Some(clave),
        )?;
        validar_clave_y_archivo(&dto.clave, clave, &ruta, TipoElementoContenido::Objeto)?;
        let texto = |v: &str, multi| {
            validar_texto_presentacion(v, multi, true).map_err(|d| {
                error_archivo(
                    &ruta,
                    TipoElementoContenido::Objeto,
                    Some(clave),
                    ClaseDiagnosticoContenido::ValorInvalido,
                    None,
                    d,
                )
            })
        };
        let nombre = texto(&dto.nombre, false)?;
        let descripcion = texto(&dto.descripcion, true)?;
        let id = claves.objeto_por_clave(clave).unwrap();
        let caracteristicas = validar_caracteristicas(
            dto.caracteristicas,
            &ruta,
            TipoElementoContenido::Objeto,
            clave,
        )?;
        relaciones_objetos.extend(validar_relaciones(
            dto.relaciones,
            ExtremoRelacion::Objeto(id),
            &claves,
            &ruta,
            TipoElementoContenido::Objeto,
            clave,
        )?);
        objetos.push(ObjetoInicial {
            id,
            caracteristicas,
        });
        presentacion_objetos.push(PresentacionObjeto {
            id,
            nombre,
            descripcion,
        });
    }
    let fecha = validar_fecha(mundo.fecha_inicial)?;
    let variables_globales = validar_globales(mundo.variables_globales)?;
    let relaciones = normalizar_relaciones(
        lugares
            .iter()
            .flat_map(|lugar| lugar.relaciones.iter())
            .chain(actores.iter().flat_map(|actor| actor.relaciones.iter()))
            .chain(relaciones_objetos.iter()),
    )?;
    let externos: BTreeSet<_> = lugares
        .iter()
        .filter(|l| l.presentacion.coordenada_central.is_none())
        .map(|l| l.inicial.id)
        .collect();
    if relaciones.iter().any(|r| {
        matches!(r.tipo, TipoRelacion::Conectado)
            && [r.origen, r.destino]
                .iter()
                .any(|e| matches!(e, ExtremoRelacion::Lugar(id) if externos.contains(id)))
    }) {
        return Err(error_mundo(
            ClaseDiagnosticoContenido::ValorInvalido,
            "un lugar fuera_del_mapa no admite relaciones Conectado".into(),
        ));
    }
    if actores.iter().any(|a| matches!(a.inicial.ubicacion, desert_tiger_core::UbicacionActor::EnLugar(id) if externos.contains(&id))) {
        return Err(error_mundo(ClaseDiagnosticoContenido::ValorInvalido,
            "un actor no puede iniciar en un lugar fuera_del_mapa; usá FueraDelEscenario".into()));
    }
    let mut colectivos = Vec::new();
    let mut presentacion_colectivos = Vec::new();
    for clave in &mundo.colectivos {
        let ruta = PathBuf::from("collectives").join(format!("{clave}.ron"));
        let dto: ColectivoDto = leer_ron(
            &raiz_canonica,
            &ruta,
            TipoElementoContenido::Colectivo,
            Some(clave),
        )?;
        validar_clave_y_archivo(&dto.clave, clave, &ruta, TipoElementoContenido::Colectivo)?;
        let error = |detalle| {
            error_archivo(
                &ruta,
                TipoElementoContenido::Colectivo,
                Some(clave),
                ClaseDiagnosticoContenido::ValorInvalido,
                None,
                detalle,
            )
        };
        let nombre = validar_texto_presentacion(&dto.nombre, false, true).map_err(error)?;
        let descripcion =
            validar_texto_presentacion(&dto.descripcion, true, true).map_err(error)?;
        let UbicacionInicialDto::EnLugar(lugar) = dto.ubicacion_inicial else {
            return Err(error("el colectivo exige EnLugar".into()));
        };
        let lugar = claves
            .lugar_por_clave(&lugar)
            .filter(|l| !externos.contains(l))
            .ok_or_else(|| error("Lugar local desconocido".into()))?;
        let lider = dto
            .lider
            .map(|k| {
                claves
                    .actor_por_clave(&k)
                    .ok_or_else(|| error(format!("líder desconocido {k}")))
            })
            .transpose()?;
        let id = claves.colectivo_por_clave(clave).expect("clave registrada");
        let caracteristicas = validar_caracteristicas(
            dto.caracteristicas,
            &ruta,
            TipoElementoContenido::Colectivo,
            clave,
        )?;
        colectivos.push(ColectivoInicial {
            id,
            lugar,
            lider,
            caracteristicas,
        });
        presentacion_colectivos.push(PresentacionColectivo {
            id,
            nombre,
            descripcion,
        });
    }
    let datos = DatosInicialesMundo {
        colectivos,
        mapa: id_mapa,
        fecha,
        lugares: lugares.iter().map(|lugar| lugar.inicial.clone()).collect(),
        actores: actores.iter().map(|actor| actor.inicial.clone()).collect(),
        actor_jugador: jugador,
        companeros: companeros.clone(),
        variables_globales,
        relaciones,
    };
    Mundo::nuevo_con_elementos(datos.clone(), conceptos.len(), objetos.clone())
        .map_err(|error| diagnosticar_modelo(error, &claves))?;

    let politicas: Vec<_> = actores
        .iter_mut()
        .filter_map(|actor| actor.politica.take())
        .collect();
    // Los oficios de la gente; sin el archivo, la gente se llama «Vecino».
    let gente = match fs::read_to_string(raiz_canonica.join("gente.ron")) {
        Ok(texto) => crate::gente::CatalogoGente::de_texto(&texto)
            .map_err(|e| error_mundo(ClaseDiagnosticoContenido::ValorInvalido, e))?,
        Err(_) => crate::gente::CatalogoGente::default(),
    };
    // Las clases de personaje (contrato 18, §3.4); sin `clases.ron`, todos
    // son personas con espada. Con él, `equipamiento.ron` es obligatorio.
    let mut clases = match fs::read_to_string(raiz_canonica.join("clases.ron")) {
        Ok(texto) => {
            let equipamiento = fs::read_to_string(raiz_canonica.join("equipamiento.ron"))
                .map_err(|e| {
                    error_mundo(
                        ClaseDiagnosticoContenido::AccesoFilesystem,
                        format!("equipamiento.ron: {e}"),
                    )
                })?;
            crate::clases::CatalogoClases::de_textos(&equipamiento, &texto)
                .map_err(|e| error_mundo(ClaseDiagnosticoContenido::ValorInvalido, e))?
        }
        Err(_) => crate::clases::CatalogoClases::default(),
    };
    // Las frases de la preparación (contrato 21, §9); sin el archivo, nadie
    // dice nada.
    let mut frases = match fs::read_to_string(raiz_canonica.join("preparacion.ron")) {
        Ok(texto) => crate::frases::CatalogoFrases::de_texto(&texto)
            .map_err(|e| error_mundo(ClaseDiagnosticoContenido::ValorInvalido, e))?,
        Err(_) => crate::frases::CatalogoFrases::default(),
    };
    // Cómo se tratan los personajes (contrato 24, §5).
    if let Ok(texto) = fs::read_to_string(raiz_canonica.join("terminos.ron")) {
        frases
            .con_terminos(&texto)
            .map_err(|e| error_mundo(ClaseDiagnosticoContenido::ValorInvalido, e))?;
    }
    // Los comentarios: todos los archivos de la carpeta, en orden de nombre
    // (contrato 24, §4.6).
    if let Ok(carpeta) = fs::read_dir(raiz_canonica.join("comentarios")) {
        let mut archivos: Vec<_> = carpeta
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "ron"))
            .collect();
        archivos.sort();
        for ruta in archivos {
            let nombre = ruta.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let texto = fs::read_to_string(&ruta)
                .map_err(|e| error_mundo(ClaseDiagnosticoContenido::AccesoFilesystem, format!("comentarios/{nombre}: {e}")))?;
            frases
                .con_comentarios(&nombre, &texto)
                .map_err(|e| error_mundo(ClaseDiagnosticoContenido::ValorInvalido, e))?;
        }
    }
    // Un solo catálogo de características: las clases se suman, sin repetir
    // claves.
    let mut caracteristicas = cargar_catalogo_caracteristicas(&raiz_canonica)?;
    for c in &clases.presentacion {
        let previa = caracteristicas.insert(
            c.clave.clone(),
            DescripcionCaracteristica {
                nombre: c.nombre.clone(),
                descripcion: c.descripcion.clone(),
            },
        );
        if previa.is_some() {
            return Err(error_mundo(
                ClaseDiagnosticoContenido::ValorInvalido,
                format!("clave en clases.ron y en caracteristicas.ron: {}", c.clave),
            ));
        }
    }
    // Las personalidades y sus colores (contrato 24, §2): cada una es una
    // característica, las frases nombran solo características que hay, y
    // ningún actor repite colores.
    if let Ok(texto) = fs::read_to_string(raiz_canonica.join("personalidades.ron")) {
        clases
            .con_personalidades(&texto)
            .map_err(|e| error_mundo(ClaseDiagnosticoContenido::ValorInvalido, e))?;
    }
    if let Some(t) = clases.nucleo.personalidades().iter().find(|t| !caracteristicas.contains_key(t.clave.como_str())) {
        return Err(error_mundo(ClaseDiagnosticoContenido::ValorInvalido, format!("personalidades.ron: {} no está en caracteristicas.ron", t.clave.como_str())));
    }
    frases
        .revisar_claves(|k| caracteristicas.contains_key(k))
        .map_err(|e| error_mundo(ClaseDiagnosticoContenido::ValorInvalido, e))?;
    for actor in &datos.actores {
        clases
            .nucleo
            .personalidad_de(actor.caracteristicas.iter())
            .map_err(|e| error_mundo(ClaseDiagnosticoContenido::ValorInvalido, format!("actor {:?}: {e}", actor.id)))?;
    }
    // Un actor no tiene dos clases.
    for actor in &datos.actores {
        clases
            .nucleo
            .de_actor(actor.caracteristicas.iter())
            .map_err(|e| error_mundo(ClaseDiagnosticoContenido::ValorInvalido, format!("actor {:?}: {e}", actor.id)))?;
    }
    // Los eventos, al final: nombran lugares, personas y características.
    let mut nombres = crate::eventos::relato::Nombres::default();
    for (clave, c) in &caracteristicas {
        nombres.agregar_caracteristica(clave, &c.nombre);
    }
    for a in &actores {
        let id = a.presentacion.id;
        nombres.agregar(ExtremoRelacion::Actor(id), claves.clave_actor(id), &a.presentacion.nombre);
    }
    for l in &lugares {
        let id = l.presentacion.id;
        nombres.agregar(ExtremoRelacion::Lugar(id), claves.clave_lugar(id), &l.presentacion.nombre);
        let corto = match l.presentacion.nombre_abreviado.as_str() {
            "" => &l.presentacion.nombre,
            corto => corto,
        };
        nombres.agregar_sitio(id, corto);
    }
    for o in &presentacion_objetos {
        nombres.agregar(ExtremoRelacion::Objeto(o.id), claves.clave_objeto(o.id), &o.nombre);
    }
    for c in &presentacion_colectivos {
        nombres.agregar(ExtremoRelacion::Colectivo(c.id), claves.clave_colectivo(c.id), &c.nombre);
    }
    for c in &conceptos {
        nombres.agregar(ExtremoRelacion::Concepto(c.id), claves.clave_concepto(c.id), &c.nombre);
    }
    for (pieza, quienes) in clases.quienes_llevan() {
        nombres.agregar_equipo(&pieza, quienes);
    }
    for (nombre, pieza) in clases.piezas() {
        nombres.agregar_pieza(nombre, pieza);
    }
    // Las pruebas de los eventos; sin el archivo, no hay ninguna.
    if let Ok(texto) = fs::read_to_string(raiz_canonica.join("pruebas.txt")) {
        nombres
            .agregar_pruebas(&texto)
            .map_err(|e| error_mundo(ClaseDiagnosticoContenido::ValorInvalido, e))?;
    }
    let eventos = crate::eventos::contenido::cargar(&raiz_canonica, &claves, nombres)
        .map_err(|e| error_mundo(ClaseDiagnosticoContenido::ValorInvalido, e))?;
    if eventos.fechas.keys().any(|f| *f < fecha) {
        return Err(error_mundo(
            ClaseDiagnosticoContenido::ValorInvalido,
            "cita anterior a la fecha inicial".into(),
        ));
    }
    let contenido = ContenidoValidado {
        interno: Arc::new(ContenidoValidadoInterno {
            gente,
            clases,
            frases,
            jugables,
            plantilla_mundo: datos,
            objetos,
            presentacion: CatalogoPresentacion {
                objetos: presentacion_objetos,
                colectivos: presentacion_colectivos,
                conceptos,
                caracteristicas,
                mapa: mapa.plantilla,
                lugares: lugares
                    .into_iter()
                    .map(|lugar| lugar.presentacion)
                    .collect(),
                actores: actores
                    .into_iter()
                    .map(|actor| actor.presentacion)
                    .collect(),
            },
            eventos,
            claves,
            politicas,
        }),
    };
    let (mundo, _) = contenido
        .instanciar_estado()
        .map_err(|e| error_mundo(ClaseDiagnosticoContenido::InvarianteDominio, e.to_string()))?;
    crate::contexto_viaje::construir(&mundo, contenido.presentacion())
        .map_err(|e| error_mundo(ClaseDiagnosticoContenido::ValorInvalido, e))?;
    Ok(contenido)
}

fn diagnosticar_modelo(
    error: desert_tiger_core::ErrorConstruirMundo,
    claves: &CatalogoClaves,
) -> ErrorContenido {
    use desert_tiger_core::ErrorConstruirMundo as E;
    let region_invalida = match &error {
        E::ConexionConRegion { lugar, .. } => {
            Some((*lugar, "una región no admite relaciones Conectado"))
        }
        E::OrigenAbarcaNoEsRegion { lugar, .. } => Some((
            *lugar,
            "el origen de Abarca debe tener la característica region",
        )),
        _ => None,
    };
    if let Some((lugar, detalle)) = region_invalida
        && let Some(clave) = claves.clave_lugar(lugar)
    {
        return error_archivo(
            &PathBuf::from("places").join(format!("{clave}.ron")),
            TipoElementoContenido::Lugar,
            Some(clave),
            ClaseDiagnosticoContenido::InvarianteDominio,
            None,
            detalle.to_owned(),
        );
    }
    let actor = match &error {
        E::ProgenitorMultiplicado { actor, .. }
        | E::ProgenitoresNoDistintos { actor, .. }
        | E::JugadorFueraDelEscenario { actor }
        | E::IntegranteGrupoFueraDelEscenario { actor } => Some(*actor),
        E::CicloAscendencia { actores } => actores.first().copied(),
        _ => None,
    };
    let detalle = if let E::CicloAscendencia { actores } = &error {
        format!(
            "relaciones: ciclo de ascendencia: {}",
            actores
                .iter()
                .map(|&id| claves.clave_actor(id).unwrap_or("Actor desconocido"))
                .collect::<Vec<_>>()
                .join(" → ")
        )
    } else {
        format!("ubicacion_inicial o relaciones: {error}")
    };
    if let Some(clave) = actor.and_then(|a| claves.clave_actor(a)) {
        return error_archivo(
            &PathBuf::from("actors").join(format!("{clave}.ron")),
            TipoElementoContenido::Actor,
            Some(clave),
            ClaseDiagnosticoContenido::InvarianteDominio,
            None,
            detalle,
        );
    }
    error_mundo(ClaseDiagnosticoContenido::InvarianteDominio, detalle)
}

fn leer_ron<T: DeserializeOwned>(
    raiz: &Path,
    relativa: &Path,
    tipo: TipoElementoContenido,
    clave: Option<&str>,
) -> Result<T, ErrorContenido> {
    let canonica = fs::canonicalize(raiz.join(relativa)).map_err(|error| {
        error_archivo(
            relativa,
            tipo,
            clave,
            ClaseDiagnosticoContenido::AccesoFilesystem,
            None,
            format!(
                "no se pudo abrir el archivo: {}",
                sanear(&error.to_string())
            ),
        )
    })?;
    if !canonica.starts_with(raiz) {
        return Err(error_archivo(
            relativa,
            tipo,
            clave,
            ClaseDiagnosticoContenido::RutaFueraDeRaiz,
            None,
            "el archivo resuelve fuera de la raíz de contenido".to_owned(),
        ));
    }
    let texto = fs::read_to_string(&canonica).map_err(|error| {
        error_archivo(
            relativa,
            tipo,
            clave,
            ClaseDiagnosticoContenido::AccesoFilesystem,
            None,
            format!("no se pudo leer UTF-8: {}", sanear(&error.to_string())),
        )
    })?;
    deserializar_ron(&texto, relativa, tipo, clave)
}

fn deserializar_ron<T: DeserializeOwned>(
    texto: &str,
    relativa: &Path,
    tipo: TipoElementoContenido,
    clave: Option<&str>,
) -> Result<T, ErrorContenido> {
    let mut deserializador = ron::de::Deserializer::from_str(texto)
        .map_err(|error| error_ron(relativa, tipo, clave, error))?;
    if !deserializador.extensions().is_empty() {
        return Err(error_archivo(
            relativa,
            tipo,
            clave,
            ClaseDiagnosticoContenido::FormatoRonInvalido,
            None,
            "no se permiten extensiones RON".to_owned(),
        ));
    }
    let valor = T::deserialize(&mut deserializador)
        .map_err(|error| error_ron_sin_posicion(relativa, tipo, clave, error))?;
    deserializador
        .end()
        .map_err(|error| error_ron_sin_posicion(relativa, tipo, clave, error))?;
    Ok(valor)
}

fn error_ron_sin_posicion(
    relativa: &Path,
    tipo: TipoElementoContenido,
    clave: Option<&str>,
    error: ron::error::Error,
) -> ErrorContenido {
    error_archivo(
        relativa,
        tipo,
        clave,
        ClaseDiagnosticoContenido::FormatoRonInvalido,
        None,
        sanear(&error.to_string()),
    )
}

fn error_ron(
    relativa: &Path,
    tipo: TipoElementoContenido,
    clave: Option<&str>,
    error: ron::error::SpannedError,
) -> ErrorContenido {
    error_archivo(
        relativa,
        tipo,
        clave,
        ClaseDiagnosticoContenido::FormatoRonInvalido,
        Some(PosicionDiagnosticoContenido::Fuente {
            linea: error.span.start.line,
            columna: error.span.start.col,
        }),
        sanear(&error.code.to_string()),
    )
}

fn validar_alturas(
    dto: AlturasMapaDto,
    ancho: usize,
    alto: usize,
    ruta: &Path,
    clave: &str,
) -> Result<Vec<u16>, ErrorContenido> {
    let error = |detalle, posicion| {
        error_archivo(
            ruta,
            TipoElementoContenido::Mapa,
            Some(clave),
            ClaseDiagnosticoContenido::ValorInvalido,
            posicion,
            format!("alturas: {detalle}"),
        )
    };
    let mut leyenda = BTreeMap::new();
    for (simbolo, altura) in dto.leyenda.0 {
        if !simbolo.is_ascii_graphic() || simbolo.is_ascii_digit() {
            return Err(error(
                format!("símbolo no admitido: {}", simbolo.escape_default()),
                None,
            ));
        }
        if leyenda.insert(simbolo, altura).is_some() {
            return Err(error(format!("símbolo duplicado: {simbolo}"), None));
        }
    }
    if leyenda.is_empty() {
        return Err(error("leyenda vacía".into(), None));
    }
    let cuerpo = normalizar_bloque(&dto.matriz).map_err(|e| error(e, None))?;
    let filas: Vec<_> = cuerpo.split('\n').collect();
    if filas.len() != alto {
        return Err(error(
            format!("se esperaban {alto} filas y hay {}", filas.len()),
            None,
        ));
    }
    let mut alturas = Vec::with_capacity(ancho * alto);
    for (y, fila) in filas.iter().enumerate() {
        if fila.chars().count() != ancho {
            return Err(error(
                format!("la fila {y} debe tener {ancho} columnas"),
                Some(PosicionDiagnosticoContenido::Matriz {
                    x: fila.chars().count().min(ancho),
                    y,
                }),
            ));
        }
        for (x, c) in fila.chars().enumerate() {
            alturas.push(*leyenda.get(&c).ok_or_else(|| {
                error(
                    format!("símbolo sin declarar: {}", c.escape_default()),
                    Some(PosicionDiagnosticoContenido::Matriz { x, y }),
                )
            })?);
        }
    }
    Ok(alturas)
}

fn validar_mapa(
    dto: MapaDto,
    esperada: &str,
    id: IdMapa,
    ruta: &Path,
) -> Result<MapaValidado, ErrorContenido> {
    validar_clave_y_archivo(&dto.clave, esperada, ruta, TipoElementoContenido::Mapa)?;
    if dto.leyenda.entradas.is_empty() {
        return Err(error_archivo(
            ruta,
            TipoElementoContenido::Mapa,
            Some(esperada),
            ClaseDiagnosticoContenido::ValorInvalido,
            None,
            "la leyenda está vacía".to_owned(),
        ));
    }
    let mut simbolos = BTreeMap::new();
    let mut tipos = BTreeSet::new();
    for (simbolo, texto_tipo) in dto.leyenda.entradas {
        if !simbolo.is_ascii()
            || !simbolo.is_ascii_graphic()
            || matches!(simbolo, '\'' | '"' | '\\')
        {
            return Err(error_archivo(
                ruta,
                TipoElementoContenido::Mapa,
                Some(esperada),
                ClaseDiagnosticoContenido::ValorInvalido,
                None,
                format!("símbolo de leyenda inválido: {}", simbolo.escape_default()),
            ));
        }
        if simbolos.contains_key(&simbolo) {
            return Err(error_archivo(
                ruta,
                TipoElementoContenido::Mapa,
                Some(esperada),
                ClaseDiagnosticoContenido::Duplicado,
                None,
                format!("símbolo duplicado: {}", simbolo.escape_default()),
            ));
        }
        let tipo = ClaveTipoTile::nueva(texto_tipo).map_err(|error| {
            error_archivo(
                ruta,
                TipoElementoContenido::Mapa,
                Some(esperada),
                ClaseDiagnosticoContenido::ClaveInvalida,
                None,
                error.to_string(),
            )
        })?;
        if !tipos.insert(tipo.clone()) {
            return Err(error_archivo(
                ruta,
                TipoElementoContenido::Mapa,
                Some(esperada),
                ClaseDiagnosticoContenido::Duplicado,
                None,
                format!("tipo visual duplicado: {}", tipo.como_str()),
            ));
        }
        simbolos.insert(simbolo, tipo);
    }
    let cuerpo = normalizar_bloque(&dto.matriz).map_err(|detalle| {
        error_archivo(
            ruta,
            TipoElementoContenido::Mapa,
            Some(esperada),
            ClaseDiagnosticoContenido::ValorInvalido,
            None,
            detalle,
        )
    })?;
    let filas: Vec<&str> = cuerpo.split('\n').collect();
    if filas.is_empty()
        || filas[0].is_empty()
        || filas
            .iter()
            .any(|fila| fila.is_empty() || fila.contains('\t'))
    {
        return Err(error_archivo(
            ruta,
            TipoElementoContenido::Mapa,
            Some(esperada),
            ClaseDiagnosticoContenido::ValorInvalido,
            None,
            "la matriz contiene una fila vacía o tabulación".to_owned(),
        ));
    }
    let ancho = filas[0].len();
    if filas
        .iter()
        .any(|fila| fila.len() != ancho || !fila.is_ascii())
    {
        return Err(error_archivo(
            ruta,
            TipoElementoContenido::Mapa,
            Some(esperada),
            ClaseDiagnosticoContenido::ValorInvalido,
            None,
            "la matriz no es ASCII rectangular".to_owned(),
        ));
    }
    let alto = filas.len();
    let mut celdas = Vec::with_capacity(ancho.checked_mul(alto).unwrap_or(0));
    for (y, fila) in filas.iter().enumerate() {
        for (x, simbolo) in fila.chars().enumerate() {
            let Some(tipo) = simbolos.get(&simbolo) else {
                return Err(error_archivo(
                    ruta,
                    TipoElementoContenido::Mapa,
                    Some(esperada),
                    ClaseDiagnosticoContenido::ReferenciaInvalida,
                    Some(PosicionDiagnosticoContenido::Matriz { x, y }),
                    format!("símbolo sin declarar: {}", simbolo.escape_default()),
                ));
            };
            celdas.push(tipo.clone());
        }
    }
    let alturas = validar_alturas(dto.alturas, ancho, alto, ruta, esperada)?;
    if dto.vision.radio == 0 || dto.vision.altura_observador == 0 {
        return Err(error_archivo(
            ruta,
            TipoElementoContenido::Mapa,
            Some(esperada),
            ClaseDiagnosticoContenido::ValorInvalido,
            None,
            "vision: radio y altura_observador deben ser positivos".into(),
        ));
    }
    Ok(MapaValidado {
        plantilla: PlantillaMapa {
            id,
            ancho,
            alto,
            celdas_iniciales: celdas,
            alturas,
            vision: dto.vision,
            tipos_declarados: tipos,
        },
    })
}

fn validar_lugar(
    dto: LugarDto,
    esperada: &str,
    id: IdLugar,
    ancho: usize,
    alto: usize,
    claves: &CatalogoClaves,
    ruta: &Path,
) -> Result<LugarValidado, ErrorContenido> {
    validar_clave_y_archivo(&dto.clave, esperada, ruta, TipoElementoContenido::Lugar)?;
    if dto.nombre.is_empty() && !dto.caracteristicas.iter().any(|c| c == "oculto") {
        return Err(error_archivo(
            ruta,
            TipoElementoContenido::Lugar,
            Some(esperada),
            ClaseDiagnosticoContenido::ValorInvalido,
            None,
            "el nombre está vacío; solo los lugares con la característica oculto pueden omitirlo"
                .to_owned(),
        ));
    }
    for (indice, caracter) in dto.nombre.chars().enumerate() {
        if caracter.is_control() || UnicodeWidthChar::width(caracter) != Some(1) {
            return Err(error_archivo(
                ruta,
                TipoElementoContenido::Lugar,
                Some(esperada),
                ClaseDiagnosticoContenido::ValorInvalido,
                None,
                format!(
                    "carácter de nombre no presentable en posición {indice}: {}",
                    caracter.escape_default()
                ),
            ));
        }
    }
    let nombre_abreviado = if dto.nombre_abreviado.is_empty() {
        dto.nombre.clone()
    } else {
        validar_texto_presentacion(&dto.nombre_abreviado, false, true)
            .and_then(|nombre| {
                if nombre
                    .chars()
                    .all(|c| UnicodeWidthChar::width(c) == Some(1))
                {
                    Ok(nombre)
                } else {
                    Err("todos los caracteres deben ocupar una columna".into())
                }
            })
            .map_err(|detalle| {
                error_archivo(
                    ruta,
                    TipoElementoContenido::Lugar,
                    Some(esperada),
                    ClaseDiagnosticoContenido::ValorInvalido,
                    None,
                    format!("nombre_abreviado: {detalle}"),
                )
            })?
    };
    let simbolo =
        if dto.simbolo.is_empty() {
            None
        } else {
            let mut caracteres = dto.simbolo.chars();
            match caracteres.next() {
                Some(c)
                    if caracteres.next().is_none()
                        && !c.is_control()
                        && !c.is_whitespace()
                        && UnicodeWidthChar::width(c) == Some(1) =>
                {
                    Some(c)
                }
                _ => return Err(error_archivo(
                    ruta,
                    TipoElementoContenido::Lugar,
                    Some(esperada),
                    ClaseDiagnosticoContenido::ValorInvalido,
                    None,
                    "simbolo: debe estar vacío o contener un único carácter visible de una columna"
                        .into(),
                )),
            }
        };
    if !dto.coordenadas_rotulo.is_empty()
        && dto.coordenadas_rotulo.len() != dto.nombre.chars().count()
    {
        return Err(error_archivo(
            ruta,
            TipoElementoContenido::Lugar,
            Some(esperada),
            ClaseDiagnosticoContenido::ValorInvalido,
            None,
            "el rótulo no tiene una coordenada por carácter".to_owned(),
        ));
    }
    let invalido = |detalle: &str| {
        error_archivo(
            ruta,
            TipoElementoContenido::Lugar,
            Some(esperada),
            ClaseDiagnosticoContenido::ValorInvalido,
            None,
            detalle.to_owned(),
        )
    };
    let central = if dto.fuera_del_mapa {
        if dto.coordenada_central.is_some()
            || !dto.coordenadas_rotulo.is_empty()
            || simbolo.is_some()
            || dto.arte.is_some()
        {
            return Err(invalido(
                "un lugar fuera_del_mapa no admite coordenadas, rótulo, símbolo ni arte",
            ));
        }
        None
    } else {
        Some(convertir_coordenada(
            dto.coordenada_central
                .ok_or_else(|| invalido("falta coordenada_central del lugar"))?,
            ancho,
            alto,
            ruta,
            TipoElementoContenido::Lugar,
            esperada,
        )?)
    };
    let mut vistas = BTreeSet::new();
    if let Some(central) = central {
        vistas.insert(central);
    }
    let mut rotulo = Vec::with_capacity(dto.coordenadas_rotulo.len());
    for coordenada in dto.coordenadas_rotulo {
        let coordenada = convertir_coordenada(
            coordenada,
            ancho,
            alto,
            ruta,
            TipoElementoContenido::Lugar,
            esperada,
        )?;
        if !vistas.insert(coordenada) {
            return Err(error_archivo(
                ruta,
                TipoElementoContenido::Lugar,
                Some(esperada),
                ClaseDiagnosticoContenido::Duplicado,
                None,
                "coordenada repetida dentro del lugar".to_owned(),
            ));
        }
        rotulo.push(coordenada);
    }
    let caracteristicas = validar_caracteristicas(
        dto.caracteristicas,
        ruta,
        TipoElementoContenido::Lugar,
        esperada,
    )?;
    let relaciones = validar_relaciones(
        dto.relaciones,
        ExtremoRelacion::Lugar(id),
        claves,
        ruta,
        TipoElementoContenido::Lugar,
        esperada,
    )?;
    let descripcion = validar_texto_presentacion(&dto.descripcion, true, false)
        .map(|texto| texto.trim().to_owned())
        .map_err(|detalle| {
            error_archivo(
                ruta,
                TipoElementoContenido::Lugar,
                Some(esperada),
                ClaseDiagnosticoContenido::ValorInvalido,
                None,
                format!("descripcion: {detalle}"),
            )
        })?;
    let arte = dto
        .arte
        .map(|arte| validar_arte_lugar(arte, ruta, esperada))
        .transpose()?;
    Ok(LugarValidado {
        inicial: LugarInicial {
            id,
            caracteristicas,
        },
        presentacion: PresentacionLugar {
            id,
            nombre: dto.nombre,
            nombre_abreviado,
            simbolo,
            descripcion,
            arte,
            coordenada_central: central,
            coordenadas_rotulo: rotulo,
        },
        relaciones,
    })
}

fn validar_actor(
    dto: ActorDto,
    esperada: &str,
    id: IdActor,
    requiere_retrato: bool,
    claves: &CatalogoClaves,
    ruta: &Path,
) -> Result<ActorValidado, ErrorContenido> {
    validar_clave_y_archivo(&dto.clave, esperada, ruta, TipoElementoContenido::Actor)?;
    let nombre = validar_texto_presentacion(&dto.nombre, false, true).map_err(|detalle| {
        error_archivo(
            ruta,
            TipoElementoContenido::Actor,
            Some(esperada),
            ClaseDiagnosticoContenido::ValorInvalido,
            None,
            format!("nombre: {detalle}"),
        )
    })?;
    let biografia = validar_texto_presentacion(&dto.biografia, true, false).map_err(|detalle| {
        error_archivo(
            ruta,
            TipoElementoContenido::Actor,
            Some(esperada),
            ClaseDiagnosticoContenido::ValorInvalido,
            None,
            format!("biografia: {detalle}"),
        )
    })?;
    let ubicacion_declarada = dto
        .ubicacion_inicial
        .or_else(|| {
            dto.relaciones.iter().find_map(|r| {
                if matches!(r.tipo, TipoRelacionDto::GuardadoEn | TipoRelacionDto::ApresadoEn) {
                    match &r.destino {
                        DestinoRelacionDto::Lugar(k) => {
                            Some(UbicacionInicialDto::EnLugar(k.clone()))
                        }
                        DestinoRelacionDto::Colectivo(k) => {
                            Some(UbicacionInicialDto::EnColectivo(k.clone()))
                        }
                        _ => None,
                    }
                } else if matches!(r.tipo, TipoRelacionDto::LlevadoPor) {
                    Some(UbicacionInicialDto::FueraDelEscenario)
                } else {
                    None
                }
            })
        })
        .ok_or_else(|| {
            error_archivo(
                ruta,
                TipoElementoContenido::Actor,
                Some(esperada),
                ClaseDiagnosticoContenido::ValorInvalido,
                None,
                "el actor requiere ubicación inicial o una relación espacial".into(),
            )
        })?;
    let ubicacion = match ubicacion_declarada {
        UbicacionInicialDto::EnColectivo(k) => desert_tiger_core::UbicacionActor::EnColectivo(
            claves.colectivo_por_clave(&k).ok_or_else(|| {
                error_archivo(
                    ruta,
                    TipoElementoContenido::Actor,
                    Some(esperada),
                    ClaseDiagnosticoContenido::ReferenciaInvalida,
                    None,
                    format!("colectivo desconocido {k}"),
                )
            })?,
        ),
        UbicacionInicialDto::FueraDelEscenario => {
            desert_tiger_core::UbicacionActor::FueraDelEscenario
        }
        UbicacionInicialDto::EnLugar(clave) => {
            let id = claves
                .lugares_por_clave
                .get(&clave)
                .copied()
                .ok_or_else(|| {
                    error_archivo(
                        ruta,
                        TipoElementoContenido::Actor,
                        Some(esperada),
                        ClaseDiagnosticoContenido::ReferenciaInvalida,
                        None,
                        format!("ubicacion_inicial: Lugar desconocido: {}", sanear(&clave)),
                    )
                })?;
            desert_tiger_core::UbicacionActor::EnLugar(id)
        }
    };
    let escrita = dto
        .voz
        .as_deref()
        .map(|voz| {
            VozBase::desde_clave(voz).ok_or_else(|| {
                error_archivo(
                    ruta,
                    TipoElementoContenido::Actor,
                    Some(esperada),
                    ClaseDiagnosticoContenido::ValorInvalido,
                    None,
                    format!("voz desconocida: {}", sanear(voz)),
                )
            })
        })
        .transpose()?;
    let voz = VozActor::elegir(esperada, &dto.caracteristicas, escrita);
    let caracteristicas = validar_caracteristicas(
        dto.caracteristicas,
        ruta,
        TipoElementoContenido::Actor,
        esperada,
    )?;
    let relaciones = validar_relaciones(
        dto.relaciones,
        ExtremoRelacion::Actor(id),
        claves,
        ruta,
        TipoElementoContenido::Actor,
        esperada,
    )?;
    let retrato = match dto.retrato {
        Some(retrato) => Some(validar_retrato(retrato, ruta, esperada)?),
        None if requiere_retrato => {
            return Err(error_archivo(
                ruta,
                TipoElementoContenido::Actor,
                Some(esperada),
                ClaseDiagnosticoContenido::ValorInvalido,
                None,
                "el jugador y sus compañeros requieren retrato".to_owned(),
            ));
        }
        None => None,
    };
    let colores = dto
        .colores
        .map(|colores| {
            let color = |texto: &str| {
                color_retrato(texto).ok_or_else(|| {
                    error_archivo(
                        ruta,
                        TipoElementoContenido::Actor,
                        Some(esperada),
                        ClaseDiagnosticoContenido::ValorInvalido,
                        None,
                        format!("colores: color desconocido: {}", sanear(texto)),
                    )
                })
            };
            Ok::<_, ErrorContenido>(ColoresActor {
                principal: color(&colores.principal)?,
                secundario: color(&colores.secundario)?,
            })
        })
        .transpose()?;
    let politica = match dto.politica {
        PoliticaDto::Ninguna => None,
        PoliticaDto::Lua(codigo) => Some(
            validar_politica(id, esperada.to_owned(), ruta.to_path_buf(), codigo).map_err(
                |error| {
                    error_archivo(
                        ruta,
                        TipoElementoContenido::Actor,
                        Some(esperada),
                        ClaseDiagnosticoContenido::PoliticaLuaInvalida,
                        None,
                        error.to_string(),
                    )
                },
            )?,
        ),
    };
    Ok(ActorValidado {
        inicial: ActorInicial {
            id,
            ubicacion,
            caracteristicas,
        },
        presentacion: PresentacionActor {
            id,
            nombre,
            biografia,
            retrato,
            colores,
            voz,
        },
        politica,
        relaciones,
    })
}

fn validar_relaciones(
    declaraciones: Vec<DeclaracionRelacionDto>,
    origen: ExtremoRelacion,
    claves: &CatalogoClaves,
    ruta: &Path,
    tipo_elemento: TipoElementoContenido,
    clave_elemento: &str,
) -> Result<Vec<RelacionDeclarada>, ErrorContenido> {
    let mut resultado = Vec::with_capacity(declaraciones.len());
    for (posicion, declaracion) in declaraciones.into_iter().enumerate() {
        let tipo = match declaracion.tipo {
            TipoRelacionDto::GuardadoEn => TipoRelacion::GuardadoEn,
            TipoRelacionDto::ApresadoEn => TipoRelacion::ApresadoEn,
            TipoRelacionDto::LlevadoPor => TipoRelacion::LlevadoPor,
            TipoRelacionDto::Desea => TipoRelacion::Desea,
            TipoRelacionDto::Debe => TipoRelacion::Debe,
            TipoRelacionDto::Necesita => TipoRelacion::Necesita,
            TipoRelacionDto::EsLlamadoA => TipoRelacion::EsLlamadoA,
            TipoRelacionDto::Gobierna => TipoRelacion::Gobierna,
            TipoRelacionDto::EnemigoDe => TipoRelacion::EnemigoDe,
            TipoRelacionDto::PactoCon => TipoRelacion::PactoCon,
            TipoRelacionDto::AmigoDe => TipoRelacion::AmigoDe,
            TipoRelacionDto::PrisioneroDe => TipoRelacion::PrisioneroDe,
            TipoRelacionDto::LiberadoDe => TipoRelacion::LiberadoDe,
            TipoRelacionDto::SalvadoPor => TipoRelacion::SalvadoPor,
            TipoRelacionDto::TratosCon => TipoRelacion::TratosCon,
            TipoRelacionDto::ComerciaCon => TipoRelacion::ComerciaCon,
            TipoRelacionDto::HermanoDeLeche => TipoRelacion::HermanoDeLeche,
            TipoRelacionDto::AyudaInteresada => TipoRelacion::AyudaInteresada,
            TipoRelacionDto::DesconfiaDe => TipoRelacion::DesconfiaDe,

            TipoRelacionDto::EsclavoDe => TipoRelacion::EsclavoDe,
            TipoRelacionDto::Sirviente => TipoRelacion::Sirviente,
            TipoRelacionDto::GuardiaDe => TipoRelacion::GuardiaDe,
            TipoRelacionDto::PerteneceA => TipoRelacion::PerteneceA,
            TipoRelacionDto::Padre => TipoRelacion::Padre,
            TipoRelacionDto::Madre => TipoRelacion::Madre,
            TipoRelacionDto::MatadoPor => TipoRelacion::MatadoPor,
            TipoRelacionDto::HeridoPor => TipoRelacion::HeridoPor,
            TipoRelacionDto::IncendiadoPor => TipoRelacion::IncendiadoPor,
            TipoRelacionDto::LeTemeA => TipoRelacion::LeTemeA,
            TipoRelacionDto::SigueLaHistoriaDe => TipoRelacion::SigueLaHistoriaDe,
            TipoRelacionDto::Conectado => TipoRelacion::Conectado,
            TipoRelacionDto::Abarca => TipoRelacion::Abarca,
            TipoRelacionDto::OrigenDe => TipoRelacion::OrigenDe,
            TipoRelacionDto::AfluenteDe => TipoRelacion::AfluenteDe,
            TipoRelacionDto::Bloquea => TipoRelacion::Bloquea,
            TipoRelacionDto::Vende | TipoRelacionDto::Compra => TipoRelacion::Vende,
            TipoRelacionDto::Conoce => TipoRelacion::Conoce,
        };
        let mercancia = match (tipo, declaracion.mercancia) {
            (TipoRelacion::Vende, Some(texto)) => Some(
                validar_texto_presentacion(&texto, false, true)
                    .map_err(|detalle| {
                        error_archivo(
                            ruta,
                            tipo_elemento,
                            Some(clave_elemento),
                            ClaseDiagnosticoContenido::ValorInvalido,
                            None,
                            format!("relaciones[{posicion}].mercancia: {detalle}"),
                        )
                    })?
                    .trim()
                    .to_owned(),
            ),
            (TipoRelacion::Vende, None) | (_, Some(_)) => {
                return Err(error_archivo(
                    ruta,
                    tipo_elemento,
                    Some(clave_elemento),
                    ClaseDiagnosticoContenido::ValorInvalido,
                    None,
                    format!(
                        "relaciones[{posicion}]: mercancia es obligatoria solo en Vende/Compra"
                    ),
                ));
            }
            (_, None) => None,
        };
        if mercancia.as_deref().is_some_and(str::is_empty) {
            return Err(error_archivo(
                ruta,
                tipo_elemento,
                Some(clave_elemento),
                ClaseDiagnosticoContenido::ValorInvalido,
                None,
                format!("relaciones[{posicion}].mercancia no puede estar vacía"),
            ));
        }
        let destino = match declaracion.destino {
            DestinoRelacionDto::Objeto(k) => {
                ExtremoRelacion::Objeto(claves.objeto_por_clave(&k).ok_or_else(|| {
                    error_archivo(
                        ruta,
                        tipo_elemento,
                        Some(clave_elemento),
                        ClaseDiagnosticoContenido::ReferenciaInvalida,
                        None,
                        format!("Objeto inexistente: {k}"),
                    )
                })?)
            }
            DestinoRelacionDto::Colectivo(k) => {
                ExtremoRelacion::Colectivo(claves.colectivo_por_clave(&k).ok_or_else(|| {
                    error_archivo(
                        ruta,
                        tipo_elemento,
                        Some(clave_elemento),
                        ClaseDiagnosticoContenido::ReferenciaInvalida,
                        None,
                        format!("Colectivo inexistente: {k}"),
                    )
                })?)
            }
            DestinoRelacionDto::Concepto(clave) => {
                validar_clave_externa(&clave).map_err(|detalle| {
                    error_archivo(
                        ruta,
                        tipo_elemento,
                        Some(clave_elemento),
                        ClaseDiagnosticoContenido::ClaveInvalida,
                        None,
                        detalle,
                    )
                })?;
                ExtremoRelacion::Concepto(claves.concepto_por_clave(&clave).ok_or_else(|| {
                    error_archivo(
                        ruta,
                        tipo_elemento,
                        Some(clave_elemento),
                        ClaseDiagnosticoContenido::ReferenciaInvalida,
                        None,
                        format!(
                            "relaciones[{posicion}].destino: Concepto desconocido: {}",
                            sanear(&clave)
                        ),
                    )
                })?)
            }

            DestinoRelacionDto::Lugar(clave) => {
                validar_clave_externa(&clave).map_err(|detalle| {
                    error_archivo(
                        ruta,
                        tipo_elemento,
                        Some(clave_elemento),
                        ClaseDiagnosticoContenido::ClaveInvalida,
                        None,
                        format!("relaciones[{posicion}].destino: {detalle}"),
                    )
                })?;
                ExtremoRelacion::Lugar(claves.lugares_por_clave.get(&clave).copied().ok_or_else(
                    || {
                        error_archivo(
                            ruta,
                            tipo_elemento,
                            Some(clave_elemento),
                            ClaseDiagnosticoContenido::ReferenciaInvalida,
                            None,
                            format!(
                                "relaciones[{posicion}].destino: Lugar desconocido: {}",
                                sanear(&clave)
                            ),
                        )
                    },
                )?)
            }
            DestinoRelacionDto::Actor(clave) => {
                validar_clave_externa(&clave).map_err(|detalle| {
                    error_archivo(
                        ruta,
                        tipo_elemento,
                        Some(clave_elemento),
                        ClaseDiagnosticoContenido::ClaveInvalida,
                        None,
                        format!("relaciones[{posicion}].destino: {detalle}"),
                    )
                })?;
                ExtremoRelacion::Actor(claves.actores_por_clave.get(&clave).copied().ok_or_else(
                    || {
                        error_archivo(
                            ruta,
                            tipo_elemento,
                            Some(clave_elemento),
                            ClaseDiagnosticoContenido::ReferenciaInvalida,
                            None,
                            format!(
                                "relaciones[{posicion}].destino: Actor desconocido: {}",
                                sanear(&clave)
                            ),
                        )
                    },
                )?)
            }
        };
        let extremos_validos = tipo.admite_extremos(origen, destino);
        if !extremos_validos {
            let requisito = match tipo {
                TipoRelacion::GuardadoEn => "Actor u Objeto hacia Lugar o Colectivo",
                TipoRelacion::ApresadoEn => "Actor hacia Lugar o Colectivo",
                TipoRelacion::LlevadoPor => "Actor u Objeto hacia Actor",
                TipoRelacion::Desea
                | TipoRelacion::Debe
                | TipoRelacion::Necesita
                | TipoRelacion::EsLlamadoA => {
                    "esta relación exige un Actor de origen y un Concepto de destino"
                }
                TipoRelacion::Gobierna | TipoRelacion::ComerciaCon => {
                    "esta relación exige un Actor de origen y un Lugar de destino"
                }
                TipoRelacion::EnemigoDe
                | TipoRelacion::PactoCon
                | TipoRelacion::AmigoDe
                | TipoRelacion::PrisioneroDe
                | TipoRelacion::LiberadoDe
                | TipoRelacion::SalvadoPor
                | TipoRelacion::TratosCon
                | TipoRelacion::HermanoDeLeche
                | TipoRelacion::AyudaInteresada
                | TipoRelacion::DesconfiaDe => "esta relación exige dos Actores",

                TipoRelacion::Padre
                | TipoRelacion::Madre
                | TipoRelacion::MatadoPor
                | TipoRelacion::HeridoPor
                | TipoRelacion::LeTemeA
                | TipoRelacion::SigueLaHistoriaDe
                | TipoRelacion::EsclavoDe
                | TipoRelacion::Sirviente
                | TipoRelacion::GuardiaDe => "esta relación exige dos Actores",
                TipoRelacion::IncendiadoPor => "esta relación exige un Lugar u Objeto y un Actor",
                TipoRelacion::LuchoEn | TipoRelacion::OcurreEn | TipoRelacion::ParteDe | TipoRelacion::OrdenadoPor | TipoRelacion::ConducidoPor | TipoRelacion::DefendidoPor => {
                    "esta relación exige un evento en el mundo"
                }
                TipoRelacion::PerteneceA => "esta relación exige un Objeto y un Actor",
                TipoRelacion::Conectado => "Conectado exige dos Lugares",
                TipoRelacion::OrigenDe => "OrigenDe exige dos Lugares",
                TipoRelacion::AfluenteDe => "AfluenteDe exige dos Lugares",
                TipoRelacion::Bloquea => "Bloquea exige dos Lugares",
                TipoRelacion::Vende => "Vende y Compra exigen dos Lugares",
                TipoRelacion::Abarca => "Abarca exige dos Lugares, con una región de origen",
                TipoRelacion::Conoce => "Conoce exige un Actor de origen y un Lugar de destino",
            };
            return Err(error_archivo(
                ruta,
                tipo_elemento,
                Some(clave_elemento),
                ClaseDiagnosticoContenido::ValorInvalido,
                None,
                format!("relaciones[{posicion}]: {requisito}"),
            ));
        }
        if origen == destino {
            return Err(error_archivo(
                ruta,
                tipo_elemento,
                Some(clave_elemento),
                ClaseDiagnosticoContenido::ValorInvalido,
                None,
                format!("relaciones[{posicion}]: una Relación no puede ser reflexiva"),
            ));
        }
        let (origen, destino) = if matches!(declaracion.tipo, TipoRelacionDto::Compra) {
            (destino, origen)
        } else {
            (origen, destino)
        };
        resultado.push(RelacionDeclarada {
            inicial: RelacionInicial {
                mercancia,
                tipo,
                origen,
                destino,
            },
            ruta: ruta.to_path_buf(),
            tipo_elemento,
            clave_elemento: clave_elemento.to_owned(),
            posicion,
        });
    }
    Ok(resultado)
}

fn normalizar_relaciones<'a>(
    declaraciones: impl Iterator<Item = &'a RelacionDeclarada>,
) -> Result<Vec<RelacionInicial>, ErrorContenido> {
    let mut vistas: BTreeMap<_, (PathBuf, usize)> = BTreeMap::new();
    let mut resultado = Vec::new();
    for declaracion in declaraciones {
        let r = &declaracion.inicial;
        let (a, b) = if r.tipo.es_simetrica() && r.origen > r.destino {
            (r.destino, r.origen)
        } else {
            (r.origen, r.destino)
        };
        let par = (r.tipo, a, b);
        let par = (par, declaracion.inicial.mercancia.clone());
        if let Some((ruta_primera, posicion_primera)) = vistas.get(&par) {
            return Err(error_archivo(
                &declaracion.ruta,
                declaracion.tipo_elemento,
                Some(&declaracion.clave_elemento),
                ClaseDiagnosticoContenido::Duplicado,
                None,
                format!(
                    "relaciones[{}] duplica la declaración {} de {}",
                    declaracion.posicion,
                    posicion_primera,
                    ruta_primera.display()
                ),
            ));
        }
        vistas.insert(par, (declaracion.ruta.clone(), declaracion.posicion));
        resultado.push(declaracion.inicial.clone());
    }
    Ok(resultado)
}

fn validar_paleta_grafico(
    dto: PaletaRetratoDto,
    error: &impl Fn(String) -> ErrorContenido,
) -> Result<BTreeMap<char, EstiloCeldaRetrato>, ErrorContenido> {
    let mut paleta = BTreeMap::new();
    for (codigo, estilo) in dto.0 {
        if codigo.is_whitespace()
            || codigo.is_control()
            || codigo.width() != Some(1)
            || matches!(codigo, '\'' | '"' | '\\')
        {
            return Err(error(format!(
                "clave de paleta de retrato no admitida: {}",
                codigo.escape_default()
            )));
        }
        let frente = color_retrato(&estilo.frente).ok_or_else(|| {
            error(format!(
                "color frontal de retrato desconocido: {}",
                sanear(&estilo.frente)
            ))
        })?;
        let fondo = estilo
            .fondo
            .as_deref()
            .map(|texto| {
                let color = match texto {
                    "reset" => Some(ColorRetrato::Reset),
                    _ => color_retrato(texto),
                };
                color.ok_or_else(|| {
                    error(format!(
                        "color de fondo de retrato desconocido: {}",
                        sanear(texto)
                    ))
                })
            })
            .transpose()?;
        if paleta
            .insert(codigo, EstiloCeldaRetrato { frente, fondo })
            .is_some()
        {
            return Err(error(format!(
                "clave de paleta de retrato duplicada: {codigo}"
            )));
        }
    }

    Ok(paleta)
}

fn validar_arte_lugar(
    dto: ArteLugarDto,
    ruta: &Path,
    clave: &str,
) -> Result<ArteLugar, ErrorContenido> {
    let error = |detalle| {
        error_archivo(
            ruta,
            TipoElementoContenido::Lugar,
            Some(clave),
            ClaseDiagnosticoContenido::ValorInvalido,
            None,
            format!("arte: {detalle}"),
        )
    };
    let paleta = validar_paleta_grafico(dto.paleta, &error)?;
    let grafico = validar_grafico_retrato(dto.base, &paleta, &error, "base")?;
    let compacto = dto
        .compacto
        .map(|dto| validar_grafico_retrato(dto, &paleta, &error, "compacto"))
        .transpose()?;
    if compacto
        .as_ref()
        .is_some_and(|c| c.ancho() >= grafico.ancho())
    {
        return Err(error(
            "el gráfico compacto debe ser más angosto que la base".to_owned(),
        ));
    }
    Ok(ArteLugar { grafico, compacto })
}

fn validar_retrato(
    dto: RetratoDto,
    ruta: &Path,
    clave: &str,
) -> Result<RetratoActor, ErrorContenido> {
    let error = |detalle| {
        error_archivo(
            ruta,
            TipoElementoContenido::Actor,
            Some(clave),
            ClaseDiagnosticoContenido::ValorInvalido,
            None,
            detalle,
        )
    };
    let paleta = validar_paleta_grafico(dto.paleta, &error)?;

    let base = validar_grafico_retrato(dto.base, &paleta, &error, "base")?;
    let rostro = dto
        .rostro
        .map(|rostro| {
            let origen = validar_posicion_retrato(rostro.origen, &base, &error)?;
            let mut expresiones = BTreeMap::new();
            for (nombre, grafico) in rostro.expresiones.0 {
                if nombre.len() > MAX_BYTES_CLAVE_EXTERNA || !es_lower_camel(&nombre) {
                    return Err(error(format!(
                        "clave de expresión inválida: {}",
                        sanear(&nombre)
                    )));
                }
                let grafico = validar_grafico_retrato(grafico, &paleta, &error, &nombre)?;
                validar_limites_capa(origen, &grafico, &base, &error)?;
                if expresiones.insert(nombre.clone(), grafico).is_some() {
                    return Err(error(format!("expresión duplicada: {nombre}")));
                }
            }
            Ok(RostroRetrato {
                origen,
                expresiones,
            })
        })
        .transpose()?;
    let parpadeo = dto.parpadeo.map(|parpadeo| {
        if parpadeo.duracion_ms == 0 || parpadeo.intervalo_ms <= parpadeo.duracion_ms
            || parpadeo.intervalo_ms % 250 != 0 || parpadeo.duracion_ms % 250 != 0 {
            return Err(error("parpadeo: intervalo y duración deben ser múltiplos positivos de 250 ms y la duración debe ser menor que el intervalo".to_owned()));
        }
        let origen = validar_posicion_retrato(parpadeo.origen, &base, &error)?;
        let ojo_cerrado = validar_grafico_retrato(parpadeo.ojo_cerrado, &paleta, &error, "ojo_cerrado")?;
        validar_limites_capa(origen, &ojo_cerrado, &base, &error)?;
        Ok(ParpadeoRetrato { origen, ojo_cerrado, intervalo_ms: parpadeo.intervalo_ms, duracion_ms: parpadeo.duracion_ms })
    }).transpose()?;
    let boca = dto
        .boca
        .map(|boca| {
            let origen = validar_posicion_retrato(boca.origen, &base, &error)?;
            let forma = |dto, nombre| {
                let grafico = validar_grafico_retrato(dto, &paleta, &error, nombre)?;
                validar_limites_capa(origen, &grafico, &base, &error)?;
                Ok::<_, ErrorContenido>(grafico)
            };
            Ok(BocaRetrato {
                abierta: forma(boca.abierta, "abierta")?,
                dientes: forma(boca.dientes, "dientes")?,
                u: forma(boca.u, "u")?,
                origen,
            })
        })
        .transpose()?;
    let partes = dto
        .partes_del_cuerpo
        .map(|texto| {
            let fallo = |detalle: String| error(format!("partes_del_cuerpo: {detalle}"));
            let cuerpo = normalizar_bloque(&texto).map_err(fallo)?;
            let filas: Vec<Vec<char>> = cuerpo.lines().map(|f| f.chars().collect()).collect();
            if filas.len() != base.alto || filas.iter().any(|f| f.len() != base.ancho) {
                return Err(fallo("la grilla no coincide con el arte".to_owned()));
            }
            let mut partes = Vec::with_capacity(base.ancho * base.alto);
            for (y, fila) in filas.into_iter().enumerate() {
                for (x, letra) in fila.into_iter().enumerate() {
                    partes.push(match letra {
                        '.' => None,
                        otra => Some(ParteCuerpo::desde_letra(otra).ok_or_else(|| {
                            fallo(format!(
                                "letra desconocida en ({x}, {y}): {}",
                                otra.escape_default()
                            ))
                        })?),
                    });
                }
            }
            Ok(partes)
        })
        .transpose()?;
    let piel = match dto.piel {
        Some(texto) => Some(
            color_retrato(&texto).ok_or_else(|| error(format!("piel: color desconocido: {texto}")))?,
        ),
        None => None,
    };
    Ok(RetratoActor {
        base,
        rostro,
        parpadeo,
        boca,
        partes,
        piel,
        casco_generico: dto.casco_generico,
    })
}

fn validar_posicion_retrato(
    dto: CoordenadaDto,
    base: &GraficoRetrato,
    error: &impl Fn(String) -> ErrorContenido,
) -> Result<PosicionRetrato, ErrorContenido> {
    let x = usize::try_from(dto.x)
        .map_err(|_| error("coordenada de retrato fuera de rango".to_owned()))?;
    let y = usize::try_from(dto.y)
        .map_err(|_| error("coordenada de retrato fuera de rango".to_owned()))?;
    if x >= base.ancho || y >= base.alto {
        return Err(error("origen de capa fuera del retrato base".to_owned()));
    }
    Ok(PosicionRetrato { x, y })
}

fn validar_limites_capa(
    origen: PosicionRetrato,
    grafico: &GraficoRetrato,
    base: &GraficoRetrato,
    error: &impl Fn(String) -> ErrorContenido,
) -> Result<(), ErrorContenido> {
    if !origen
        .x
        .checked_add(grafico.ancho)
        .is_some_and(|x| x <= base.ancho)
        || !origen
            .y
            .checked_add(grafico.alto)
            .is_some_and(|y| y <= base.alto)
    {
        return Err(error(
            "la capa excede los límites del retrato base".to_owned(),
        ));
    }
    Ok(())
}

fn validar_grafico_retrato(
    grafico: GraficoRetratoDto,
    paleta: &BTreeMap<char, EstiloCeldaRetrato>,
    error: &impl Fn(String) -> ErrorContenido,
    contexto: &str,
) -> Result<GraficoRetrato, ErrorContenido> {
    let fallo = |detalle| error(format!("{contexto}: {detalle}"));
    let cuerpo = normalizar_bloque(&grafico.arte).map_err(fallo)?;
    let filas: Vec<Vec<char>> = cuerpo.lines().map(|fila| fila.chars().collect()).collect();
    if filas.is_empty() || filas[0].is_empty() || filas.iter().any(Vec::is_empty) {
        return Err(fallo("gráfico vacío".to_owned()));
    }
    let ancho = filas[0].len();
    let alto = filas.len();
    if filas.iter().any(|fila| fila.len() != ancho) {
        return Err(fallo("arte no rectangular".to_owned()));
    }
    for (y, fila) in filas.iter().enumerate() {
        for (x, caracter) in fila.iter().copied().enumerate() {
            if caracter.is_control() || caracter.width() != Some(1) {
                return Err(fallo(format!(
                    "glifo de retrato no admitido en ({x}, {y}): {}",
                    caracter.escape_default()
                )));
            }
        }
    }
    let estilos = match grafico.estilos {
        None => vec![None; ancho * alto],
        Some(texto) => {
            let cuerpo = normalizar_bloque(&texto).map_err(fallo)?;
            let filas_estilo: Vec<Vec<char>> =
                cuerpo.lines().map(|fila| fila.chars().collect()).collect();
            if filas_estilo.len() != alto || filas_estilo.iter().any(|fila| fila.len() != ancho) {
                return Err(fallo(
                    "matriz de estilos no coincide con el arte".to_owned(),
                ));
            }
            let mut estilos = Vec::with_capacity(ancho * alto);
            for (y, fila) in filas_estilo.into_iter().enumerate() {
                for (x, codigo) in fila.into_iter().enumerate() {
                    let estilo = paleta.get(&codigo).copied().ok_or_else(|| {
                        fallo(format!(
                            "estilo de retrato no declarado en ({x}, {y}): {}",
                            codigo.escape_default()
                        ))
                    })?;
                    estilos.push(Some(estilo));
                }
            }
            estilos
        }
    };
    let celdas = filas
        .into_iter()
        .flatten()
        .zip(estilos)
        .map(|(glifo, estilo)| CeldaRetrato { glifo, estilo })
        .collect();
    Ok(GraficoRetrato {
        ancho,
        alto,
        celdas,
    })
}

pub(crate) fn color_retrato(texto: &str) -> Option<ColorRetrato> {
    if let Some(hex) = texto.strip_prefix('#') {
        if hex.len() != 6 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return None;
        }
        return Some(ColorRetrato::Rgb(
            u8::from_str_radix(&hex[..2], 16).ok()?,
            u8::from_str_radix(&hex[2..4], 16).ok()?,
            u8::from_str_radix(&hex[4..], 16).ok()?,
        ));
    }
    match texto {
        "negro" => Some(ColorRetrato::Negro),
        "rojo" => Some(ColorRetrato::Rojo),
        "verde" => Some(ColorRetrato::Verde),
        "amarillo" => Some(ColorRetrato::Amarillo),
        "azul" => Some(ColorRetrato::Azul),
        "magenta" => Some(ColorRetrato::Magenta),
        "cian" => Some(ColorRetrato::Cian),
        "gris" => Some(ColorRetrato::Gris),
        "grisOscuro" => Some(ColorRetrato::GrisOscuro),
        "grisMuyOscuro" => Some(ColorRetrato::GrisMuyOscuro),
        "rojoClaro" => Some(ColorRetrato::RojoClaro),
        "verdeClaro" => Some(ColorRetrato::VerdeClaro),
        "amarilloClaro" => Some(ColorRetrato::AmarilloClaro),
        "azulClaro" => Some(ColorRetrato::AzulClaro),
        "magentaClaro" => Some(ColorRetrato::MagentaClaro),
        "cianClaro" => Some(ColorRetrato::CianClaro),
        "blanco" => Some(ColorRetrato::Blanco),
        _ => {
            let hex = texto.strip_prefix('#')?;
            if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                return None;
            }
            let rgb = u32::from_str_radix(hex, 16).ok()?;
            Some(ColorRetrato::Rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8))
        }
    }
}

fn validar_fecha(dto: FechaDto) -> Result<Fecha, ErrorContenido> {
    let anio = u16::try_from(dto.anio)
        .ok()
        .filter(|anio| (1..=9999).contains(anio));
    let mes = u8::try_from(dto.mes)
        .ok()
        .and_then(|numero| Mes::desde_numero(numero).ok());
    let dia = u8::try_from(dto.dia).ok();
    match (anio, mes, dia) {
        (Some(anio), Some(mes), Some(dia)) => Fecha::nueva(anio, mes, dia).map_err(|error| {
            error_mundo(ClaseDiagnosticoContenido::ValorInvalido, error.to_string())
        }),
        _ => Err(error_mundo(
            ClaseDiagnosticoContenido::ValorInvalido,
            "fecha inicial fuera de rango".to_owned(),
        )),
    }
}

fn validar_globales(
    dto: VariablesGlobalesDto,
) -> Result<Vec<VariableGlobalInicial>, ErrorContenido> {
    let mut vistas = BTreeSet::new();
    let mut resultado = Vec::new();
    for entrada in dto.booleanas {
        insertar_global(
            &mut resultado,
            &mut vistas,
            entrada.clave,
            ValorVariableGlobal::Booleana(entrada.valor),
        )?;
    }
    for entrada in dto.enteras {
        let valor = i64::try_from(entrada.valor).map_err(|_| {
            error_mundo(
                ClaseDiagnosticoContenido::ValorInvalido,
                "entero global fuera de i64".to_owned(),
            )
        })?;
        insertar_global(
            &mut resultado,
            &mut vistas,
            entrada.clave,
            ValorVariableGlobal::Entera(valor),
        )?;
    }
    for entrada in dto.textos {
        insertar_global(
            &mut resultado,
            &mut vistas,
            entrada.clave,
            ValorVariableGlobal::Texto(entrada.valor),
        )?;
    }
    Ok(resultado)
}

fn insertar_global(
    resultado: &mut Vec<VariableGlobalInicial>,
    vistas: &mut BTreeSet<String>,
    texto: String,
    valor: ValorVariableGlobal,
) -> Result<(), ErrorContenido> {
    if !vistas.insert(texto.clone()) {
        return Err(error_mundo(
            ClaseDiagnosticoContenido::Duplicado,
            format!("variable global duplicada: {}", sanear(&texto)),
        ));
    }
    let clave = ClaveVariableGlobal::nueva(texto).map_err(|error| {
        error_mundo(ClaseDiagnosticoContenido::ClaveInvalida, error.to_string())
    })?;
    resultado.push(VariableGlobalInicial { clave, valor });
    Ok(())
}

fn validar_caracteristicas(
    valores: Vec<String>,
    ruta: &Path,
    tipo: TipoElementoContenido,
    clave: &str,
) -> Result<Vec<Caracteristica>, ErrorContenido> {
    let mut vistas = BTreeSet::new();
    let mut resultado = Vec::new();
    for valor in valores {
        let caracteristica = Caracteristica::nueva(valor).map_err(|error| {
            error_archivo(
                ruta,
                tipo,
                Some(clave),
                ClaseDiagnosticoContenido::ClaveInvalida,
                None,
                error.to_string(),
            )
        })?;
        if !vistas.insert(caracteristica.clone()) {
            return Err(error_archivo(
                ruta,
                tipo,
                Some(clave),
                ClaseDiagnosticoContenido::Duplicado,
                None,
                format!("característica duplicada: {}", caracteristica.como_str()),
            ));
        }
        resultado.push(caracteristica);
    }
    Ok(resultado)
}

fn validar_lista_claves(
    valores: &[String],
    campo: &str,
    _raiz: &Path,
) -> Result<(), ErrorContenido> {
    if valores.is_empty() {
        return Err(error_mundo(
            ClaseDiagnosticoContenido::ValorInvalido,
            format!("{campo} no puede estar vacío"),
        ));
    }
    let mut vistas = BTreeSet::new();
    for valor in valores {
        validar_clave_externa(valor)
            .map_err(|detalle| error_mundo(ClaseDiagnosticoContenido::ClaveInvalida, detalle))?;
        if !vistas.insert(valor) {
            return Err(error_mundo(
                ClaseDiagnosticoContenido::Duplicado,
                format!("clave repetida en {campo}: {}", sanear(valor)),
            ));
        }
    }
    Ok(())
}

fn resolver_actores(
    valores: &[String],
    claves: &CatalogoClaves,
) -> Result<Vec<IdActor>, ErrorContenido> {
    valores
        .iter()
        .map(|clave| {
            claves.actores_por_clave.get(clave).copied().ok_or_else(|| {
                error_mundo(
                    ClaseDiagnosticoContenido::ReferenciaInvalida,
                    format!("actor desconocido: {}", sanear(clave)),
                )
            })
        })
        .collect()
}

fn validar_clave_y_archivo(
    valor: &str,
    esperado: &str,
    ruta: &Path,
    tipo: TipoElementoContenido,
) -> Result<(), ErrorContenido> {
    validar_clave_externa(valor).map_err(|detalle| {
        error_archivo(
            ruta,
            tipo,
            Some(esperado),
            ClaseDiagnosticoContenido::ClaveInvalida,
            None,
            detalle,
        )
    })?;
    if valor != esperado {
        return Err(error_archivo(
            ruta,
            tipo,
            Some(esperado),
            ClaseDiagnosticoContenido::ReferenciaInvalida,
            None,
            format!(
                "la clave interna {} no coincide con el archivo {esperado}",
                sanear(valor)
            ),
        ));
    }
    Ok(())
}

fn validar_clave_externa(valor: &str) -> Result<(), String> {
    if valor.len() > MAX_BYTES_CLAVE_EXTERNA || valor.is_empty() {
        return Err(format!(
            "clave externa de longitud inválida: {}",
            sanear(valor)
        ));
    }
    let bytes = valor.as_bytes();
    if !bytes[0].is_ascii_lowercase()
        || bytes
            .iter()
            .any(|byte| !byte.is_ascii_lowercase() && !byte.is_ascii_digit() && *byte != b'_')
        || valor.split('_').any(str::is_empty)
    {
        return Err(format!("clave externa inválida: {}", sanear(valor)));
    }
    Ok(())
}

pub(crate) fn clave_externa_valida(valor: &str) -> bool {
    validar_clave_externa(valor).is_ok()
}

fn convertir_coordenada(
    dto: CoordenadaDto,
    ancho: usize,
    alto: usize,
    ruta: &Path,
    tipo: TipoElementoContenido,
    clave: &str,
) -> Result<CoordenadaMapa, ErrorContenido> {
    let x = usize::try_from(dto.x).ok();
    let y = usize::try_from(dto.y).ok();
    match (x, y) {
        (Some(x), Some(y)) if x < ancho && y < alto => Ok(CoordenadaMapa { x, y }),
        _ => Err(error_archivo(
            ruta,
            tipo,
            Some(clave),
            ClaseDiagnosticoContenido::ValorInvalido,
            None,
            "coordenada fuera del mapa".to_owned(),
        )),
    }
}

fn normalizar_bloque(texto: &str) -> Result<String, String> {
    let mut normalizado = String::with_capacity(texto.len());
    let mut caracteres = texto.chars().peekable();
    while let Some(caracter) = caracteres.next() {
        if caracter == '\r' {
            if caracteres.next_if_eq(&'\n').is_some() {
                normalizado.push('\n');
                continue;
            }
            return Err("el bloque contiene un retorno de carro aislado".to_owned());
        }
        normalizado.push(caracter);
    }
    if normalizado.starts_with('\n') {
        normalizado.remove(0);
    }
    if normalizado.ends_with('\n') {
        normalizado.pop();
    }
    Ok(normalizado)
}

fn diagnostico_raiz(
    raiz: &Path,
    clase: ClaseDiagnosticoContenido,
    detalle: String,
) -> DiagnosticoContenido {
    DiagnosticoContenido {
        clase,
        origen: OrigenDiagnosticoContenido::Raiz {
            ruta: raiz.to_path_buf(),
        },
        elemento: None,
        posicion: None,
        detalle: sanear(&detalle),
    }
}

fn error_mundo(clase: ClaseDiagnosticoContenido, detalle: String) -> ErrorContenido {
    ErrorContenido::uno(DiagnosticoContenido {
        clase,
        origen: OrigenDiagnosticoContenido::Archivo {
            ruta_relativa: PathBuf::from("world.ron"),
        },
        elemento: Some(ElementoDiagnosticoContenido {
            tipo: TipoElementoContenido::Mundo,
            clave: None,
        }),
        posicion: None,
        detalle: sanear(&detalle),
    })
}

fn error_archivo(
    ruta: &Path,
    tipo: TipoElementoContenido,
    clave: Option<&str>,
    clase: ClaseDiagnosticoContenido,
    posicion: Option<PosicionDiagnosticoContenido>,
    detalle: String,
) -> ErrorContenido {
    ErrorContenido::uno(DiagnosticoContenido {
        clase,
        origen: OrigenDiagnosticoContenido::Archivo {
            ruta_relativa: ruta.to_path_buf(),
        },
        elemento: Some(ElementoDiagnosticoContenido {
            tipo,
            clave: clave.map(str::to_owned),
        }),
        posicion,
        detalle: sanear(&detalle),
    })
}

pub(crate) fn sanear(texto: &str) -> String {
    texto
        .chars()
        .flat_map(|caracter| {
            if caracter == '\u{1b}' || caracter.is_control() {
                caracter.escape_default().collect::<Vec<_>>()
            } else {
                vec![caracter]
            }
        })
        .collect()
}

fn es_lower_camel(valor: &str) -> bool {
    let mut bytes = valor.bytes();
    matches!(bytes.next(), Some(inicial) if inicial.is_ascii_lowercase())
        && bytes.all(|byte| byte.is_ascii_alphabetic())
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::lua::{ResultadoPoliticaLua, evaluar_politica};
    use desert_tiger_core::Duracion;
    use desert_tiger_core::acciones::SolicitudAccion;

    struct FixtureTemporal(PathBuf);
    impl Drop for FixtureTemporal {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fn fixture_temporal() -> FixtureTemporal {
        static NUMERO: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        fn copiar(origen: &Path, destino: &Path) {
            fs::create_dir_all(destino).unwrap();
            for entrada in fs::read_dir(origen).unwrap() {
                let entrada = entrada.unwrap();
                let ruta = entrada.path();
                let salida = destino.join(entrada.file_name());
                if ruta.is_dir() {
                    copiar(&ruta, &salida);
                } else {
                    fs::copy(&ruta, &salida).unwrap();
                }
            }
        }
        let fixture = FixtureTemporal(std::env::temp_dir().join(format!(
            "desert-tiger-familia-{}-{}",
            std::process::id(),
            NUMERO.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        )));
        copiar(&raiz_base(), &fixture.0);
        fixture
    }

    #[test]
    fn conceptos_rechazan_destinos_ausentes_tipos_incompatibles_y_simetria_duplicada() {
        let fixture = fixture_temporal();
        let ruta = fixture.0.join("actors/zahrim.ron");
        let original = fs::read_to_string(&ruta).unwrap();
        for (antes, despues, clase) in [
            (
                "Concepto(\"controlar_salida_mar_del_viento\")",
                "Concepto(\"concepto_ausente\")",
                ClaseDiagnosticoContenido::ReferenciaInvalida,
            ),
            (
                "Concepto(\"controlar_salida_mar_del_viento\")",
                "Actor(\"miraz\")",
                ClaseDiagnosticoContenido::ValorInvalido,
            ),
        ] {
            fs::write(&ruta, original.replace(antes, despues)).unwrap();
            let e = cargar_contenido(&fixture.0).err().unwrap();
            assert_eq!(e.diagnosticos()[0].clase(), clase);
        }
        fs::write(&ruta, original).unwrap();
        let ruta = fixture.0.join("actors/miraz.ron");
        let original = fs::read_to_string(&ruta).unwrap();
        fs::write(
            &ruta,
            original.replace(
                "relaciones: [",
                "relaciones: [\n        (tipo: EnemigoDe, destino: Actor(\"zahrim\")),",
            ),
        )
        .unwrap();
        let e = cargar_contenido(&fixture.0).err().unwrap();
        assert_eq!(
            e.diagnosticos()[0].clase(),
            ClaseDiagnosticoContenido::Duplicado
        );
    }

    #[test]
    fn manifiestos_sin_conceptos_siguen_cargando() {
        let fixture = fixture_temporal();
        let ruta = fixture.0.join("world.ron");
        let mut s = fs::read_to_string(&ruta).unwrap();
        let inicio = s.find("    conceptos: [").unwrap();
        let fin = inicio + s[inicio..].find("    ],").unwrap() + "    ],\n".len();
        s.replace_range(inicio..fin, "");
        fs::write(&ruta, s).unwrap();
        for entry in fs::read_dir(fixture.0.join("actors")).unwrap() {
            let ruta = entry.unwrap().path();
            let texto = fs::read_to_string(&ruta).unwrap();
            let texto = texto
                .lines()
                .filter(|l| !l.contains("destino: Concepto("))
                .collect::<Vec<_>>()
                .join("\n");
            fs::write(ruta, texto).unwrap();
        }
        let c = cargar_contenido(&fixture.0).unwrap();
        assert!(c.presentacion().conceptos.is_empty());
        c.instanciar_estado().unwrap();
    }

    #[test]
    fn lugar_admite_descripcion_y_arte_opcionales_sin_cambiar_su_logica() {
        let fixture = fixture_temporal();
        let ruta = fixture.0.join("places/costa_ambar.ron");
        let original = fs::read_to_string(&ruta).unwrap();
        let anterior = cargar_contenido(&fixture.0).unwrap();
        let id = anterior.claves().lugar_por_clave("costa_ambar").unwrap();
        let lugar = anterior.presentacion().lugar(id).unwrap();
        assert!(lugar.arte().is_none());
        // La descripción puede existir en el contenido oficial; quitar los
        // campos nuevos se comprueba separadamente en un DTO mínimo.
        let dto: LugarDto = ron::from_str(
            r#"(
            clave: "prueba", nombre: "Prueba", caracteristicas: [], relaciones: [],
            coordenada_central: (x: 0, y: 0), coordenadas_rotulo: [],
        )"#,
        )
        .unwrap();
        assert!(dto.descripcion.is_empty());
        assert!(dto.arte.is_none());
        let nuevo = original.replacen(
            "    nombre:",
            r#"    descripcion: "  Ves roca rojiza.\r\nEl horizonte se abre ante vos.  ",
    arte: Some((
        paleta: {'r': (frente: "rojo", fondo: Some("negro"))},
        base: (arte: "^ \n /", estilos: Some("rr\nrr")),
    )),
    nombre:"#,
            1,
        );
        fs::write(&ruta, nuevo).unwrap();
        let posterior = cargar_contenido(&fixture.0).unwrap();
        let lugar = posterior.presentacion().lugar(id).unwrap();
        assert_eq!(
            lugar.descripcion(),
            "Ves roca rojiza.\nEl horizonte se abre ante vos."
        );
        let arte = lugar.arte().unwrap();
        assert_eq!((arte.ancho(), arte.alto()), (2, 2));
        assert_eq!(
            arte.celdas().iter().map(|c| c.glifo).collect::<String>(),
            "^  /"
        );
        assert_eq!(arte.celdas()[0].estilo.unwrap().frente, ColorRetrato::Rojo);
        assert_eq!(
            arte.celdas()[0].estilo.unwrap().fondo,
            Some(ColorRetrato::Negro)
        );
        assert_eq!(
            anterior.interno.plantilla_mundo.lugares,
            posterior.interno.plantilla_mundo.lugares
        );
    }

    #[test]
    fn alturas_validan_dimensiones_simbolos_y_parametros() {
        let ruta = Path::new("maps/mapa_inicial.ron");
        let texto = fs::read_to_string(raiz_base().join(ruta)).unwrap();
        let leer = || ron::from_str::<MapaDto>(&texto).unwrap();
        let mapa = validar_mapa(
            leer(),
            "mapa_inicial",
            IdMapa::desde_posicion(0).unwrap(),
            ruta,
        )
        .unwrap();
        assert_eq!(mapa.plantilla.alturas.len(), 192 * 64);
        assert!(mapa.plantilla.alturas.iter().any(|&h| h >= 9));
        for caso in 0..7 {
            let mut dto = leer();
            match caso {
                0 => dto.alturas.matriz = "~".into(),
                1 => dto.alturas.matriz = dto.alturas.matriz.replacen('~', "$", 1),
                2 => dto.alturas.leyenda.0.push(('~', 5)),
                3 => dto.alturas.leyenda.0.push(('2', 2)),
                4 => dto.alturas.leyenda.0.push((' ', 0)),
                5 => dto.vision.radio = 0,
                _ => dto.vision.altura_observador = 0,
            }
            let error = validar_mapa(
                dto,
                "mapa_inicial",
                IdMapa::desde_posicion(0).unwrap(),
                ruta,
            )
            .err()
            .unwrap();
            let d = &error.diagnosticos()[0];
            assert!(
                d.detalle()
                    .contains(if caso >= 5 { "vision" } else { "alturas" })
            );
            assert!(
                matches!(d.origen(), OrigenDiagnosticoContenido::Archivo { ruta_relativa } if ruta_relativa == ruta)
            );
            if caso == 1 {
                assert_eq!(
                    d.posicion(),
                    Some(PosicionDiagnosticoContenido::Matriz { x: 0, y: 0 })
                );
            }
        }
        let mut dto = leer();
        dto.alturas.matriz = dto.alturas.matriz.replace('\n', "\r\n");
        validar_mapa(
            dto,
            "mapa_inicial",
            IdMapa::desde_posicion(0).unwrap(),
            ruta,
        )
        .unwrap();
        let sin_vision = texto.replace("    vision: (radio: 32, altura_observador: 1),", "");
        let dto: MapaDto = ron::from_str(&sin_vision).unwrap();
        assert_eq!(dto.vision.radio, 32);
        assert_eq!(dto.vision.altura_observador, 1);
    }

    #[test]
    fn un_lugar_con_nombre_admite_rotulo_omitido_pero_no_incompleto() {
        let fixture = fixture_temporal();
        let archivo = fixture.0.join("places/tazar.ron");
        let original = fs::read_to_string(&archivo).unwrap();
        let inicio = original.find("coordenadas_rotulo: [").unwrap();
        let fin = inicio + original[inicio..].find(']').unwrap() + 1;
        let mut sin_rotulo = original.clone();
        sin_rotulo.replace_range(inicio..fin, "coordenadas_rotulo: []");
        fs::write(&archivo, &sin_rotulo).unwrap();
        let contenido = cargar_contenido(&fixture.0).unwrap();
        let lugar = contenido
            .presentacion()
            .lugares()
            .iter()
            .find(|l| l.nombre() == "Tazar")
            .unwrap();
        assert!(lugar.coordenadas_rotulo().is_empty());
        fs::write(
            &archivo,
            sin_rotulo.replace(
                "coordenadas_rotulo: []",
                "coordenadas_rotulo: [(x: 124, y: 16)]",
            ),
        )
        .unwrap();
        assert!(cargar_contenido(&fixture.0).is_err());
    }

    #[test]
    fn solo_un_lugar_oculto_admite_nombre_y_rotulo_vacios() {
        let fixture = fixture_temporal();
        let ruta = fixture.0.join("places/zona_arida.ron");
        let original = fs::read_to_string(&ruta).unwrap();
        let mut sin_nombre = original
            .replace("nombre: \"Hamada Roja\"", "nombre: \"\"")
            .replace("nombre_abreviado: \"H. Roja\"", "nombre_abreviado: \"\"");
        let inicio = sin_nombre.find("coordenadas_rotulo: [").unwrap();
        let fin = inicio + sin_nombre[inicio..].find("],").unwrap() + 2;
        sin_nombre.replace_range(inicio..fin, "coordenadas_rotulo: [],");
        fs::write(&ruta, &sin_nombre).unwrap();
        let error = cargar_contenido(&fixture.0).err().unwrap();
        assert!(
            error
                .diagnosticos()
                .iter()
                .any(|d| d.detalle().contains("nombre está vacío"))
        );
        fs::write(
            &ruta,
            sin_nombre.replacen("caracteristicas: [", "caracteristicas: [\"oculto\", ", 1),
        )
        .unwrap();
        let c = cargar_contenido(&fixture.0).unwrap();
        let id = c.claves().lugar_por_clave("zona_arida").unwrap();
        let lugar = c.presentacion().lugar(id).unwrap();
        assert!(lugar.nombre().is_empty());
        assert!(lugar.nombre_abreviado().is_empty());
        assert!(lugar.coordenadas_rotulo().is_empty());
        assert_eq!(
            crate::narracion_viaje::Narrador(&c).lugar(id),
            "un tramo del camino"
        );
    }

    #[test]
    fn zunir_tiene_dos_accesos_con_rotulo_comun_y_un_centro_oculto_transitable() {
        use desert_tiger_core::{LoteOperaciones, OperacionMundo};
        let c = cargar_contenido(&raiz_base()).unwrap();
        let id = |clave| c.claves().lugar_por_clave(clave).unwrap();
        let entrada = id("entrada_paso_de_zunir");
        let salida = id("salida_paso_de_zunir");
        let centro = id("paso_de_zunir");
        let a = c.presentacion().lugar(entrada).unwrap();
        let b = c.presentacion().lugar(salida).unwrap();
        let medio = c.presentacion().lugar(centro).unwrap();
        assert_eq!(a.nombre(), "Paso de Zunir");
        assert_eq!(a.nombre(), b.nombre());
        assert_eq!(a.coordenadas_rotulo(), b.coordenadas_rotulo());
        assert_eq!(a.nombre().chars().count(), a.coordenadas_rotulo().len());
        assert!(a.descripcion().is_empty() && b.descripcion().is_empty());
        // Oculto controla la selección; el autor puede conservar un rótulo.
        assert!(!medio.descripcion().is_empty());
        let (mut mundo, _) = c.instanciar_estado().unwrap();
        assert!(mundo.lugares_conectados(centro).unwrap().contains(&entrada));
        assert!(mundo.lugares_conectados(centro).unwrap().contains(&salida));
        for clave in [
            "hamada_de_zahrun",
            "mesa_del_sol",
            "espinazo_gris",
            "pico_de_izir",
        ] {
            assert!(
                mundo
                    .lugares_conectados(entrada)
                    .unwrap()
                    .contains(&id(clave))
            );
        }
        assert!(
            mundo
                .lugares_conectados(salida)
                .unwrap()
                .contains(&id("pico_de_izir"))
        );
        mundo
            .aplicar_lote(LoteOperaciones::uno(OperacionMundo::Trasladar {
                actor: mundo.actor_jugador(),
                destino: entrada,
            }))
            .unwrap();
        let destinos =
            desert_tiger_core::acciones::destinos_seleccionables_jugador(&mundo).unwrap();
        assert!(!destinos.contains(&centro));
        assert!(destinos.contains(&salida));
    }

    #[test]
    fn lugar_rechaza_descripciones_inseguras_y_arte_invalido_con_origen_correcto() {
        let fixture = fixture_temporal();
        let ruta = fixture.0.join("places/costa_ambar.ron");
        let original = fs::read_to_string(&ruta).unwrap();
        for (campos, contexto) in [
            (r#"descripcion: "Ves\u{1b}[31mroca","#, "descripcion"),
            (
                r#"arte: Some((base: (arte: "x\nxx", estilos: None))),"#,
                "arte",
            ),
            (
                r#"arte: Some((base: (arte: "界", estilos: None))),"#,
                "arte",
            ),
            (
                r#"arte: Some((base: (arte: "x", estilos: Some("p")))) ,"#,
                "arte",
            ),
            (
                r#"arte: Some((paleta: {'p': (frente: "inexistente", fondo: None)}, base: (arte: "x", estilos: Some("p")))) ,"#,
                "arte",
            ),
            (
                r#"arte: Some((paleta: {'p': (frente: "rojo", fondo: None), 'p': (frente: "azul", fondo: None)}, base: (arte: "x", estilos: Some("p")))) ,"#,
                "arte",
            ),
            (
                r#"arte: Some((base: (arte: "xx", estilos: Some("p")))) ,"#,
                "arte",
            ),
        ] {
            fs::write(
                &ruta,
                original.replacen("    nombre:", &format!("    {campos}\n    nombre:"), 1),
            )
            .unwrap();
            let error = cargar_contenido(&fixture.0)
                .err()
                .expect("se rechaza el campo inválido");
            let d = error
                .diagnosticos()
                .iter()
                .find(|d| d.detalle().contains(contexto))
                .unwrap();
            assert_eq!(d.clase(), ClaseDiagnosticoContenido::ValorInvalido);
            assert!(
                matches!(d.origen(), OrigenDiagnosticoContenido::Archivo { ruta_relativa } if ruta_relativa == Path::new("places/costa_ambar.ron"))
            );
            assert!(matches!(
                d.elemento(),
                Some(ElementoDiagnosticoContenido {
                    tipo: TipoElementoContenido::Lugar,
                    ..
                })
            ));
        }
    }

    #[test]
    fn ubicacion_ron_rechaza_formato_anterior_y_actores_jugables_externos() {
        let fixture = fixture_temporal();
        let archivo = fixture.0.join("actors/principe_perdido.ron");
        let original = fs::read_to_string(&archivo).unwrap();
        for reemplazo in [
            "lugar_inicial: \"zona_arida\"",
            "ubicacion_inicial: None",
            "ubicacion_inicial: \"zona_arida\"",
            "ubicacion_inicial: EnLugar(\"ausente\")",
            "ubicacion_inicial: FueraDelEscenario",
        ] {
            fs::write(
                &archivo,
                original.replace("ubicacion_inicial: EnLugar(\"costa_ambar\")", reemplazo),
            )
            .unwrap();
            let error = cargar_contenido(&fixture.0)
                .err()
                .expect("debe rechazar ubicación inválida");
            assert!(
                matches!(&error.diagnosticos[0].origen,OrigenDiagnosticoContenido::Archivo{ruta_relativa} if ruta_relativa==Path::new("actors/principe_perdido.ron"))
            );
        }
        fs::write(&archivo, &original).unwrap();
        let archivo = fixture.0.join("actors/sirviente.ron");
        let original = fs::read_to_string(&archivo).unwrap();
        fs::write(
            &archivo,
            original.replace(
                "ubicacion_inicial: EnLugar(\"costa_ambar\")",
                "ubicacion_inicial: FueraDelEscenario",
            ),
        )
        .unwrap();
        let error = cargar_contenido(&fixture.0).err().unwrap();
        assert!(
            error.diagnosticos[0]
                .detalle
                .contains("IntegranteGrupoFueraDelEscenario")
        );
    }

    #[test]
    fn diagnosticos_familiares_identifican_archivo_tipo_y_recorrido_del_ciclo() {
        let fixture = fixture_temporal();
        let archivo = fixture.0.join("actors/principe_perdido.ron");
        let original = fs::read_to_string(&archivo).unwrap();
        fs::write(
            &archivo,
            original.replace(
                "relaciones: [",
                "relaciones: [\n        (tipo: Padre, destino: Actor(\"hermano_del_rey\")),",
            ),
        )
        .unwrap();
        let error = cargar_contenido(&fixture.0).err().unwrap();
        assert!(
            error.diagnosticos[0]
                .detalle
                .contains("ProgenitorMultiplicado")
        );
        assert!(error.diagnosticos[0].detalle.contains("Padre"));
        assert!(
            matches!(&error.diagnosticos[0].origen,OrigenDiagnosticoContenido::Archivo{ruta_relativa} if ruta_relativa==Path::new("actors/principe_perdido.ron"))
        );
        fs::write(&archivo, &original).unwrap();
        let rey = fixture.0.join("actors/rey.ron");
        let texto = fs::read_to_string(&rey).unwrap();
        fs::write(
            &rey,
            texto.replace(
                "Padre, destino: Actor(\"abuelo_paterno\")",
                "Padre, destino: Actor(\"principe_perdido\")",
            ),
        )
        .unwrap();
        let error = cargar_contenido(&fixture.0).err().unwrap();
        assert!(
            error.diagnosticos[0]
                .detalle
                .contains("principe_perdido → rey → principe_perdido")
        );
    }

    #[test]
    fn simbolo_de_lugar_es_opcional_se_proyecta_y_valida_una_celda() {
        let fixture = fixture_temporal();
        let ruta = fixture.0.join("places/paso_escarpado.ron");
        let original = fs::read_to_string(&ruta).unwrap();
        let escribir = |entrada: Option<&str>| {
            let texto = entrada.map_or_else(
                || original.clone(),
                |simbolo| {
                    original.replacen(
                        "    nombre:",
                        &format!(
                            "    simbolo: {},\n    nombre:",
                            ron::to_string(simbolo).unwrap()
                        ),
                        1,
                    )
                },
            );
            fs::write(&ruta, texto).unwrap();
        };
        for (entrada, esperado) in [
            (None, None),
            (Some(""), None),
            (Some("#"), Some('#')),
            (Some("⌂"), Some('⌂')),
        ] {
            escribir(entrada);
            let c = cargar_contenido(&fixture.0).unwrap();
            let id = IdLugar::desde_posicion(2).unwrap();
            assert_eq!(c.presentacion().lugar(id).unwrap().simbolo(), esperado);
            let p = crate::Partida::nueva(&c, crate::ConfiguracionPartida { semilla: Some(0) })
                .unwrap();
            assert_eq!(
                p.mundo_visible()
                    .lugares
                    .iter()
                    .find(|l| l.id == id)
                    .unwrap()
                    .simbolo,
                esperado
            );
        }
        for invalido in [
            "ab", " ", "\t", "\n", "\u{1b}", "\u{301}", "e\u{301}", "界", "🌊",
        ] {
            escribir(Some(invalido));
            let error = cargar_contenido(&fixture.0).err().unwrap();
            let d = &error.diagnosticos[0];
            assert_eq!(d.clase, ClaseDiagnosticoContenido::ValorInvalido);
            assert!(d.detalle.contains("simbolo"));
            assert!(
                matches!(&d.origen, OrigenDiagnosticoContenido::Archivo { ruta_relativa } if ruta_relativa == Path::new("places/paso_escarpado.ron"))
            );
        }
    }

    #[test]
    fn nombres_abreviados_de_lugar_validan_y_conservan_compatibilidad() {
        let fixture = fixture_temporal();
        let ruta = fixture.0.join("places/paso_escarpado.ron");
        let original = fs::read_to_string(&ruta).unwrap();
        let sin_abreviado = original
            .lines()
            .filter(|l| !l.trim_start().starts_with("nombre_abreviado:"))
            .collect::<Vec<_>>()
            .join("\n");
        let escribir = |abreviado: Option<&str>| {
            let texto = if let Some(nombre) = abreviado {
                sin_abreviado.replacen(
                    "    nombre:",
                    &format!(
                        "    nombre_abreviado: {},\n    nombre:",
                        ron::to_string(nombre).unwrap()
                    ),
                    1,
                )
            } else {
                sin_abreviado.clone()
            };
            fs::write(&ruta, texto).unwrap();
        };
        for (entrada, esperado) in [
            (None, "Paso Escarpado"),
            (Some(""), "Paso Escarpado"),
            (Some("Paso Esc."), "Paso Esc."),
        ] {
            escribir(entrada);
            let c = cargar_contenido(&fixture.0).unwrap();
            let lugar = c
                .presentacion()
                .lugares()
                .iter()
                .find(|l| l.nombre() == "Paso Escarpado")
                .unwrap();
            assert_eq!(lugar.nombre_abreviado(), esperado);
            assert_eq!(
                lugar.coordenadas_rotulo().len(),
                lugar.nombre().chars().count()
            );
            let p = crate::Partida::nueva(&c, crate::ConfiguracionPartida { semilla: Some(0) })
                .unwrap();
            let vista = p.mundo_visible();
            let publico = vista.lugares.iter().find(|l| l.id == lugar.id()).unwrap();
            assert_eq!(publico.nombre, "Paso Escarpado");
            assert_eq!(publico.nombre_abreviado, esperado);
        }
        for invalido in ["  ", "Paso\nEsc.", "Paso\t", "\u{1b}[31m", "界", "a\u{301}"] {
            escribir(Some(invalido));
            let error = cargar_contenido(&fixture.0).err().unwrap();
            assert!(
                error
                    .diagnosticos()
                    .iter()
                    .any(|d| d.detalle().contains("nombre_abreviado"))
            );
        }
    }

    #[test]
    fn metadatos_de_actor_validan_texto_y_biografia_opcional() {
        assert_eq!(
            validar_texto_presentacion("una\r\notra", true, false).unwrap(),
            "una\notra"
        );
        for texto in ["texto\rsolo", "texto\t", "texto\u{1b}[0m", "texto\u{85}"] {
            assert!(validar_texto_presentacion(texto, true, false).is_err());
        }
        assert!(validar_texto_presentacion("a\nb", false, true).is_err());
        assert!(validar_texto_presentacion("  ", false, true).is_err());
        let texto = fs::read_to_string(raiz_base().join("actors/principe_perdido.ron")).unwrap();
        let sin_bio = texto
            .lines()
            .filter(|l| !l.trim_start().starts_with("biografia:"))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            ron::from_str::<ActorDto>(&sin_bio)
                .unwrap()
                .biografia
                .is_empty()
        );
        let sin_nombre = sin_bio
            .lines()
            .filter(|l| !l.trim_start().starts_with("nombre:"))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(ron::from_str::<ActorDto>(&sin_nombre).is_err());
        let c = cargar_contenido(&raiz_base()).unwrap();
        assert!(
            c.presentacion()
                .actor(IdActor::desde_posicion(999).unwrap())
                .is_none()
        );
        assert!(
            c.presentacion()
                .lugar(IdLugar::desde_posicion(999).unwrap())
                .is_none()
        );
    }

    #[test]
    fn catalogo_rechaza_duplicados_claves_y_descripciones_invalidas() {
        let entrada = || DescripcionCaracteristicaDto {
            clave: "fuerte".into(),
            nombre: "Fuerte".into(),
            descripcion: Some("Una descripción".into()),
        };
        let duplicado = validar_catalogo_caracteristicas(CatalogoCaracteristicasDto {
            entradas: vec![entrada(), entrada()],
        })
        .err()
        .unwrap();
        assert!(duplicado.diagnosticos()[0].detalle().contains("fuerte"));
        assert!(duplicado.diagnosticos[0].elemento.is_none());
        for (clave, nombre, descripcion) in [
            ("Fuerte", "Fuerte", "x"),
            ("fuerte", " ", "x"),
            ("fuerte", "Fuerte", "  "),
            ("fuerte", "Fuerte", "x\t"),
        ] {
            assert!(
                validar_catalogo_caracteristicas(CatalogoCaracteristicasDto {
                    entradas: vec![DescripcionCaracteristicaDto {
                        clave: clave.into(),
                        nombre: nombre.into(),
                        descripcion: Some(descripcion.into())
                    }]
                })
                .is_err()
            );
        }
        assert!(
            validar_catalogo_caracteristicas(CatalogoCaracteristicasDto { entradas: vec![] })
                .unwrap()
                .is_empty()
        );
        let c = cargar_contenido(&raiz_base()).unwrap();
        assert!(c.presentacion().caracteristicas.contains_key("cansado"));
    }

    #[test]
    fn catalogo_opcional_distingue_ausencia_de_archivo_invalido_y_ruta_externa() {
        static NUMERO: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        struct Temporal(PathBuf);
        impl Drop for Temporal {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.0);
            }
        }
        let temp = Temporal(std::env::temp_dir().join(format!(
            "desert-tiger-catalogo-{}-{}",
            std::process::id(),
            NUMERO.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        )));
        fs::create_dir_all(temp.0.join("contenido")).unwrap();
        let raiz = fs::canonicalize(temp.0.join("contenido")).unwrap();
        assert!(cargar_catalogo_caracteristicas(&raiz).unwrap().is_empty());
        let archivo = raiz.join("caracteristicas.ron");
        fs::write(&archivo, "no es RON").unwrap();
        assert!(cargar_catalogo_caracteristicas(&raiz).is_err());
        fs::write(&archivo, "(entradas: [])").unwrap();
        assert!(cargar_catalogo_caracteristicas(&raiz).unwrap().is_empty());
        #[cfg(unix)]
        {
            fs::remove_file(&archivo).unwrap();
            fs::write(temp.0.join("externo.ron"), "(entradas: [])").unwrap();
            std::os::unix::fs::symlink(temp.0.join("externo.ron"), &archivo).unwrap();
            let error = cargar_catalogo_caracteristicas(&raiz).err().unwrap();
            assert_eq!(
                error.diagnosticos[0].clase,
                ClaseDiagnosticoContenido::RutaFueraDeRaiz
            );
            fs::remove_file(&archivo).unwrap();
            std::os::unix::fs::symlink(temp.0.join("ausente.ron"), &archivo).unwrap();
            assert!(cargar_catalogo_caracteristicas(&raiz).is_err());
        }
    }

    fn raiz_base() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../content/base")
    }

    #[test]
    fn regiones_oficiales_cubren_el_atlas_sin_agregar_destinos_y_validan_sus_relaciones() {
        let contenido = cargar_contenido(&raiz_base()).unwrap();
        let (mundo, _) = contenido.instanciar_estado().unwrap();
        let regiones: Vec<_> = mundo.lugares().iter().filter(|l| l.es_region()).collect();
        assert_eq!(regiones.len(), 13);
        let destinos =
            desert_tiger_core::acciones::destinos_disponibles(&mundo, mundo.actor_jugador())
                .unwrap();
        assert_eq!(destinos.len(), 52);
        for region in regiones {
            assert!(!destinos.contains(&region.id()));
            assert!(mundo.lugares_conectados(region.id()).unwrap().is_empty());
            assert!(
                mundo
                    .relaciones_de(ExtremoRelacion::Lugar(region.id()))
                    .unwrap()
                    .iter()
                    .all(|&id| mundo.relacion(id).unwrap().tipo() == TipoRelacion::Abarca)
            );
        }
        for lugar in mundo.lugares().iter().filter(|l| !l.es_region()) {
            let tiene_region = mundo
                .relaciones_de(ExtremoRelacion::Lugar(lugar.id()))
                .unwrap()
                .iter()
                .any(|&id| mundo.relacion(id).unwrap().tipo() == TipoRelacion::Abarca);
            // Los tres ríos no tienen una región declarada.
            assert_eq!(
                tiene_region,
                contenido
                    .presentacion()
                    .lugar(lugar.id())
                    .unwrap()
                    .coordenada_central()
                    .is_some()
                    && ![40, 41, 42]
                        .into_iter()
                        .any(|i| lugar.id() == IdLugar::desde_posicion(i).unwrap())
            );
        }
        let fixture = fixture_temporal();
        let archivo = fixture.0.join("places/tierras_de_sahran.ron");
        let original = fs::read_to_string(&archivo).unwrap();
        fs::write(
            &archivo,
            original.replacen("tipo: Abarca", "tipo: Conectado", 1),
        )
        .unwrap();
        let error = cargar_contenido(&fixture.0).err().unwrap();
        assert!(
            error.diagnosticos[0]
                .detalle
                .contains("una región no admite")
        );
        fs::write(&archivo, original.replace("\"region\", ", "")).unwrap();
        let error = cargar_contenido(&fixture.0).err().unwrap();
        assert!(error.diagnosticos[0].detalle.contains("origen de Abarca"));
    }

    #[test]
    fn compra_se_normaliza_y_las_mercancias_distinguen_vinculos() {
        let fixture = fixture_temporal();
        let archivo = fixture.0.join("places/talassia.ron");
        let original = fs::read_to_string(&archivo).unwrap();
        let agregar = |mercancia: &str| {
            original.replace("relaciones: [",
            &format!("relaciones: [\n (tipo: Compra, destino: Lugar(\"vardanes\"), mercancia: \"{mercancia}\"),"))
        };
        fs::write(&archivo, agregar("cobre")).unwrap();
        let error = cargar_contenido(&fixture.0).err().unwrap();
        assert_eq!(
            error.diagnosticos[0].clase,
            ClaseDiagnosticoContenido::Duplicado
        );
        fs::write(&archivo, agregar("hierro")).unwrap();
        let c = cargar_contenido(&fixture.0).unwrap();
        let (mundo, _) = c.instanciar_estado().unwrap();
        let venta = mundo
            .relaciones()
            .iter()
            .find(|r| r.mercancia() == Some("hierro"))
            .unwrap();
        assert_eq!(venta.tipo(), TipoRelacion::Vende);
        let ExtremoRelacion::Lugar(origen) = venta.origen() else {
            panic!("origen Lugar")
        };
        assert_eq!(c.presentacion().lugar(origen).unwrap().nombre(), "Vardanes");
        for texto in [
            "(tipo: Vende, destino: Lugar(\"talassia\"))",
            "(tipo: Vende, destino: Lugar(\"talassia\"), mercancia: \" \")",
            "(tipo: Conectado, destino: Lugar(\"talassia\"), mercancia: \"cobre\")",
            "(tipo: Vende, destino: Actor(\"rey\"), mercancia: \"cobre\")",
        ] {
            fs::write(
                &archivo,
                original.replace("relaciones: [", &format!("relaciones: [{texto},")),
            )
            .unwrap();
            assert!(cargar_contenido(&fixture.0).is_err(), "{texto}");
        }
    }

    #[test]
    fn ciudades_exteriores_no_tienen_centro_mapa_ni_destinos() {
        let c = cargar_contenido(&raiz_base()).unwrap();
        let (mundo, _) = c.instanciar_estado().unwrap();
        let partida =
            crate::Partida::nueva(&c, crate::ConfiguracionPartida { semilla: Some(0) }).unwrap();
        let vista = partida.mundo_visible();
        let destinos =
            desert_tiger_core::acciones::destinos_disponibles(&mundo, mundo.actor_jugador())
                .unwrap();
        let externos: Vec<_> = c
            .presentacion()
            .lugares()
            .iter()
            .filter(|l| l.coordenada_central().is_none())
            .collect();
        assert_eq!(externos.len(), 4);
        for lugar in externos {
            assert!(!lugar.descripcion().is_empty());
            assert!(lugar.coordenadas_rotulo().is_empty());
            assert!(!vista.lugares.iter().any(|l| l.id == lugar.id()));
            assert!(!destinos.contains(&lugar.id()));
            assert!(mundo.lugares_conectados(lugar.id()).unwrap().is_empty());
        }
        let fixture = fixture_temporal();
        let archivo = fixture.0.join("places/vardanes.ron");
        let original = fs::read_to_string(&archivo).unwrap();
        for cambio in [
            original.replace(
                "fuera_del_mapa: true,",
                "fuera_del_mapa: true, coordenada_central: (x: 0, y: 0),",
            ),
            original.replace("fuera_del_mapa: true,", "fuera_del_mapa: false,"),
            original
                .replace("tipo: Vende", "tipo: Conectado")
                .replace(", mercancia: \"cobre\"", ""),
        ] {
            fs::write(&archivo, cambio).unwrap();
            assert!(cargar_contenido(&fixture.0).is_err());
        }
        fs::write(&archivo, original).unwrap();
        let actor = fixture.0.join("actors/principe_perdido.ron");
        let texto = fs::read_to_string(&actor)
            .unwrap()
            .replace("Lugar(\"costa_ambar\")", "Lugar(\"vardanes\")");
        fs::write(&actor, texto).unwrap();
        assert!(cargar_contenido(&fixture.0).is_err());
    }

    #[test]
    fn las_letras_del_mapa_del_cuerpo() {
        assert_eq!(ParteCuerpo::desde_letra('T'), Some(ParteCuerpo::SaleDeLaNuca));
        assert_eq!(ParteCuerpo::desde_letra('N'), Some(ParteCuerpo::Nuca));
        assert_eq!(ParteCuerpo::desde_letra('Z'), None);
    }

    #[test]
    fn carga_e_instancia_el_fixture_oficial() {
        assert_eq!(
            color_retrato("grisMuyOscuro"),
            Some(ColorRetrato::GrisMuyOscuro)
        );
        assert_eq!(color_retrato("GrisMuyOscuro"), None);

        let contenido = cargar_contenido(&raiz_base()).expect("el fixture debe ser válido");
        let (mundo, mapa) = contenido
            .instanciar_estado()
            .expect("el contenido validado debe instanciarse");

        assert_eq!(mapa.ancho(), 192);
        assert_eq!(mapa.alto(), 64);
        assert_eq!(mapa.celdas().len(), 192 * 64);
        assert_eq!(mundo.fecha().anio(), 2025);
        assert_eq!(mundo.fecha().mes(), Mes::Enero);
        assert_eq!(mundo.fecha().dia(), 31);
        assert_eq!(
            mundo.grupo().integrantes(),
            contenido.interno.plantilla_mundo.companeros.as_slice()
        );
        assert_eq!(mundo.relaciones().len(), 308);
        assert_eq!(
            mundo.lugares_conectados(IdLugar::desde_posicion(2).expect("ID válido")),
            Some(
                [
                    IdLugar::desde_posicion(10).expect("ID válido"),
                    IdLugar::desde_posicion(22).expect("ID válido"),
                    IdLugar::desde_posicion(50).expect("ID válido"),
                    IdLugar::desde_posicion(74).expect("ID válido"),
                ]
                .as_slice()
            )
        );
        assert_eq!(contenido.presentacion().lugares().len(), 82);
        for (origen, intermedio, destino) in [
            (1, 21, 6),
            (2, 22, 3),
            (3, 23, 11),
            (11, 24, 15),
            (15, 25, 12),
        ] {
            let origen = IdLugar::desde_posicion(origen).expect("ID válido");
            let intermedio = IdLugar::desde_posicion(intermedio).expect("ID válido");
            let destino = IdLugar::desde_posicion(destino).expect("ID válido");
            assert!(
                mundo
                    .lugares_conectados(origen)
                    .expect("Lugar válido")
                    .contains(&intermedio)
            );
            assert!(
                mundo
                    .lugares_conectados(intermedio)
                    .expect("Lugar válido")
                    .contains(&destino)
            );
            assert!(
                !mundo
                    .lugares_conectados(origen)
                    .expect("Lugar válido")
                    .contains(&destino)
            );
        }
        assert_eq!(contenido.presentacion().actores().len(), 37);
        let bandido = IdActor::desde_posicion(1).expect("ID válido");
        let cazador = IdActor::desde_posicion(2).expect("ID válido");
        let id_lugar = |posicion| IdLugar::desde_posicion(posicion).expect("ID válido");
        assert_eq!(
            mundo.lugares_conocidos(bandido),
            Some([id_lugar(62), id_lugar(63)].as_slice())
        );
        assert!(
            mundo
                .actor_conoce_lugar(cazador, id_lugar(11))
                .expect("consulta válida")
        );
        assert_eq!(contenido.politicas().len(), 1);
        assert_eq!(
            contenido.presentacion().lugares()[1].nombre(),
            "Hamada Roja"
        );
        assert_eq!(
            contenido.presentacion().lugares()[3].nombre(),
            "Valle del Drâa"
        );
        let retrato = contenido.presentacion().actores()[0]
            .retrato()
            .expect("el príncipe tiene retrato");
        assert_eq!((retrato.base().ancho(), retrato.base().alto()), (24, 15));
        let ojo = 7 * 24 + 14;
        assert_eq!(
            retrato.parpadeo().unwrap().ojo_cerrado().celdas()[1].glifo,
            '▀'
        );
        assert_eq!(retrato.base().celdas()[ojo].glifo, 'o');
        assert_eq!(
            retrato.base().celdas()[ojo].estilo,
            Some(EstiloCeldaRetrato {
                frente: ColorRetrato::Cian,
                fondo: Some(ColorRetrato::Reset),
            })
        );
    }

    #[test]
    fn carga_retrato_independiente_y_recorre_todas_sus_capas() {
        let fixture = fixture_temporal();
        let ruta = fixture.0.join("retrato.ron");
        fs::write(
            &ruta,
            r#"(
            paleta: {'p': (frente: "blanco", fondo: None)},
            base: (arte: "(o)", estilos: Some("ppp")),
            rostro: Some((origen: (x: 1, y: 0), expresiones: {
                "alegre": (arte: "^", estilos: None),
                "music": (arte: "♪", estilos: None),
            })),
            parpadeo: Some((origen: (x: 1, y: 0), ojo_cerrado: (arte: "-", estilos: None))),
        )"#,
        )
        .unwrap();
        let retrato = cargar_retrato(&ruta).unwrap();
        assert_eq!((retrato.base().ancho(), retrato.base().alto()), (3, 1));
        assert_eq!(retrato.parpadeo().unwrap().intervalo_ms(), 4500);
        let glifos: Vec<_> = retrato
            .graficos()
            .map(|grafico| {
                grafico
                    .celdas()
                    .iter()
                    .map(|celda| celda.glifo)
                    .collect::<String>()
            })
            .collect();
        assert_eq!(glifos, ["(o)", "^", "♪", "-"]);
        assert_eq!(
            retrato.base().celdas()[0].estilo.unwrap().frente,
            ColorRetrato::Blanco
        );
    }

    #[test]
    fn retrato_independiente_conserva_validacion_y_diagnosticos_de_archivo() {
        let fixture = fixture_temporal();
        let ruta = fixture.0.join("alternativo.ron");
        for (texto, clase) in [
            (
                "(paleta: {}, base: (arte: \"界\", estilos: None))",
                ClaseDiagnosticoContenido::ValorInvalido,
            ),
            (
                "(paleta: {}, base: (arte: \"x\", estilos: None), nombre: \"Actor\")",
                ClaseDiagnosticoContenido::FormatoRonInvalido,
            ),
            (
                "#![enable(implicit_some)]\n(paleta: {}, base: (arte: \"x\", estilos: None))",
                ClaseDiagnosticoContenido::FormatoRonInvalido,
            ),
            (
                "(paleta: {}, base: (arte: \"x\", estilos: None)) extra",
                ClaseDiagnosticoContenido::FormatoRonInvalido,
            ),
        ] {
            fs::write(&ruta, texto).unwrap();
            let error = cargar_retrato(&ruta).unwrap_err();
            let diagnostico = &error.diagnosticos()[0];
            assert_eq!(diagnostico.clase(), clase);
            assert!(
                matches!(diagnostico.origen(), OrigenDiagnosticoContenido::Archivo { ruta_relativa } if ruta_relativa == &ruta)
            );
        }
        let error = cargar_retrato(&fixture.0.join("ausente.ron")).unwrap_err();
        assert_eq!(
            error.diagnosticos()[0].clase(),
            ClaseDiagnosticoContenido::AccesoFilesystem
        );
    }

    fn retrato_de_prueba(
        arte: &str,
        estilos: Option<&str>,
        paleta: Vec<(char, EstiloCeldaRetratoDto)>,
    ) -> RetratoDto {
        RetratoDto {
            paleta: PaletaRetratoDto(paleta),
            base: GraficoRetratoDto {
                arte: arte.to_owned(),
                estilos: estilos.map(str::to_owned),
            },
            rostro: None,
            parpadeo: None,
            boca: None,
            partes_del_cuerpo: None,
            piel: None,
            casco_generico: false,
        }
    }

    fn estilo_dto() -> EstiloCeldaRetratoDto {
        EstiloCeldaRetratoDto {
            frente: "blanco".to_owned(),
            fondo: None,
        }
    }

    fn retrato_capas_de_prueba() -> RetratoDto {
        ron::from_str(
            r#"(
            paleta: {
                'b': (frente: "blanco", fondo: Some("negro")),
                'e': (frente: "rojo", fondo: Some("verde")),
                'p': (frente: "cian", fondo: None),
            },
            base: (arte: "abcd\nefgh\nijkl", estilos: Some("bbbb\nbbbb\nbbbb")),
            rostro: Some((origen: (x: 0, y: 0), expresiones: {
                "enojado": (arte: "X ZW\n Q  ", estilos: Some("eeee\neeee")),
            })),
            parpadeo: Some((origen: (x: 1, y: 0),
                intervalo_ms: 1000, duracion_ms: 250,
                ojo_cerrado: (arte: " C ", estilos: Some("ppp")),
            )),
        )"#,
        )
        .expect("retrato de prueba válido")
    }

    #[test]
    fn capas_tienen_origen_y_orden_sin_imponer_un_ojo_de_dos_celdas() {
        let retrato = validar_retrato(
            retrato_capas_de_prueba(),
            Path::new("actors/prueba.ron"),
            "prueba",
        )
        .unwrap();
        let capas = retrato.capas(Some("enojado"), true, None);
        assert_eq!(capas[0].unwrap().1.celdas()[0].glifo, 'a');
        assert_eq!(capas[1].unwrap().1.celdas()[0].glifo, 'X');
        assert_eq!(capas[1].unwrap().1.celdas()[1].glifo, ' ');
        let (origen, ojo) = capas[2].unwrap();
        assert_eq!(origen, PosicionRetrato { x: 1, y: 0 });
        assert_eq!((ojo.ancho(), ojo.alto()), (3, 1));
        assert!(retrato.capas(Some("desconocida"), false, None)[1].is_none());
        assert!(retrato.capas(None, false, None)[2].is_none());
    }

    #[test]
    fn rechaza_capas_fuera_del_retrato_y_expresiones_duplicadas() {
        let mut dto = retrato_capas_de_prueba();
        dto.parpadeo.as_mut().unwrap().origen.x = 2;
        let error = validar_retrato(dto, Path::new("actors/prueba.ron"), "prueba").unwrap_err();
        assert!(error.diagnosticos()[0].detalle().contains("límites"));
        let mut dto = retrato_capas_de_prueba();
        dto.rostro.as_mut().unwrap().expresiones.0.push((
            "enojado".into(),
            GraficoRetratoDto {
                arte: "x".into(),
                estilos: None,
            },
        ));
        let error = validar_retrato(dto, Path::new("actors/prueba.ron"), "prueba").unwrap_err();
        assert!(error.diagnosticos()[0].detalle().contains("duplicada"));
        let mut dto = retrato_capas_de_prueba();
        dto.rostro.as_mut().unwrap().origen.x = u64::MAX;
        assert!(validar_retrato(dto, Path::new("actors/prueba.ron"), "prueba").is_err());
    }

    #[test]
    fn rechaza_tiempos_invalidos_y_admite_retratos_sin_capas() {
        for (intervalo, duracion) in [
            (0, 250),
            (1000, 0),
            (1000, 1000),
            (1000, 1250),
            (1100, 250),
            (1000, 100),
        ] {
            let mut dto = retrato_capas_de_prueba();
            let parpadeo = dto.parpadeo.as_mut().unwrap();
            parpadeo.intervalo_ms = intervalo;
            parpadeo.duracion_ms = duracion;
            assert!(validar_retrato(dto, Path::new("actors/prueba.ron"), "prueba").is_err());
        }
        let retrato = validar_retrato(
            retrato_de_prueba("x", None, vec![]),
            Path::new("actors/prueba.ron"),
            "prueba",
        )
        .unwrap();
        assert!(retrato.rostro().is_none());
        assert!(retrato.parpadeo().is_none());
    }

    #[test]
    fn retrato_rechaza_glifos_anchos_y_matrices_de_estilo_incompatibles() {
        let ruta = Path::new("actors/prueba.ron");
        let ancho = validar_retrato(retrato_de_prueba("界", None, vec![]), ruta, "prueba")
            .expect_err("un glifo ancho debe rechazarse");
        assert!(ancho.diagnosticos()[0].detalle().contains("glifo"));

        let matriz = validar_retrato(
            retrato_de_prueba("xx\nxx", Some("0"), vec![('0', estilo_dto())]),
            ruta,
            "prueba",
        )
        .expect_err("las matrices deben coincidir");
        assert!(matriz.diagnosticos()[0].detalle().contains("no coincide"));
    }

    #[test]
    fn retrato_rechaza_estilos_ausentes_y_claves_duplicadas() {
        let ruta = Path::new("actors/prueba.ron");
        let ausente = validar_retrato(retrato_de_prueba("x", Some("X"), vec![]), ruta, "prueba")
            .expect_err("un estilo no declarado debe rechazarse");
        assert!(ausente.diagnosticos()[0].detalle().contains("no declarado"));

        let duplicada = validar_retrato(
            retrato_de_prueba(
                "x",
                Some("0"),
                vec![('0', estilo_dto()), ('0', estilo_dto())],
            ),
            ruta,
            "prueba",
        )
        .expect_err("una clave duplicada debe rechazarse");
        assert!(duplicada.diagnosticos()[0].detalle().contains("duplicada"));
    }

    #[test]
    fn dos_instancias_no_comparten_estado_mutable() {
        let contenido = cargar_contenido(&raiz_base()).expect("fixture válido");
        let (mut mundo_uno, mut mapa_uno) = contenido.instanciar_estado().expect("instancia uno");
        let (mundo_dos, mapa_dos) = contenido.instanciar_estado().expect("instancia dos");
        let coordenada = CoordenadaMapa { x: 0, y: 0 };
        let tipo_original = mapa_dos
            .tipo_en(coordenada)
            .expect("celda existente")
            .clone();
        let quemado = ClaveTipoTile::nueva("bosqueQuemado".to_owned()).expect("clave válida");

        mapa_uno
            .cambiar_tipo(coordenada, quemado.clone())
            .expect("tipo declarado");
        mundo_uno
            .avanzar_fecha(Duracion::desde_dias(1))
            .expect("fecha válida");

        assert_eq!(mapa_uno.tipo_en(coordenada), Some(&quemado));
        assert_eq!(mapa_dos.tipo_en(coordenada), Some(&tipo_original));
        assert_eq!(mundo_dos.fecha().dia(), 31);
        assert_eq!(
            mapa_uno.tipos_declarados().count(),
            mapa_dos.tipos_declarados().count()
        );
    }

    #[test]
    fn politica_oficial_observa_la_fecha_sin_mutar_el_mundo() {
        let contenido = cargar_contenido(&raiz_base()).expect("fixture válido");
        let (mut mundo, _) = contenido.instanciar_estado().expect("instancia válida");
        let politica = &contenido.politicas()[0];

        assert_eq!(
            evaluar_politica(politica, &mundo, contenido.claves()).expect("evaluación de enero"),
            ResultadoPoliticaLua::Ninguna
        );
        mundo
            .avanzar_fecha(Duracion::desde_meses(1))
            .expect("fecha válida");
        let esperado = SolicitudAccion::Viajar {
            actor: IdActor::desde_posicion(2).expect("ID válido"),
            destino: IdLugar::desde_posicion(1).expect("ID válido"),
        };
        assert_eq!(
            evaluar_politica(politica, &mundo, contenido.claves()).expect("evaluación de febrero"),
            ResultadoPoliticaLua::Solicitud(esperado)
        );
        assert_eq!(mundo.fecha().mes(), Mes::Febrero);
        assert_eq!(
            mundo.ubicacion_actor(IdActor::desde_posicion(2).expect("ID válido")),
            Some(IdLugar::desde_posicion(3).expect("ID válido"))
        );
    }

    #[test]
    fn cambiar_tile_rechaza_sin_mutacion() {
        let contenido = cargar_contenido(&raiz_base()).expect("fixture válido");
        let (_, mut mapa) = contenido.instanciar_estado().expect("instancia válida");
        let coordenada = CoordenadaMapa { x: 0, y: 0 };
        let antes = mapa.tipo_en(coordenada).expect("celda existente").clone();
        let desconocido = ClaveTipoTile::nueva("nieve".to_owned()).expect("clave válida");
        assert!(mapa.cambiar_tipo(coordenada, desconocido).is_err());
        assert_eq!(mapa.tipo_en(coordenada), Some(&antes));
    }

    #[test]
    fn relaciones_geograficas_ron_validan_extremos_y_preservan_direccion() {
        let contenido = cargar_contenido(&raiz_base()).unwrap();
        let claves = contenido.claves();
        let origen = ExtremoRelacion::Lugar(claves.lugares_por_clave["monte_tazir"]);
        let destino = ExtremoRelacion::Lugar(claves.lugares_por_clave["rio_tazir"]);
        let actor = ExtremoRelacion::Actor(claves.actores_por_clave["principe_perdido"]);
        for tipo in ["OrigenDe", "AfluenteDe", "Bloquea"] {
            let validar = |desde, hacia: &str| {
                let declaracion: DeclaracionRelacionDto =
                    ron::from_str(&format!("(tipo: {tipo}, destino: {hacia})")).unwrap();
                validar_relaciones(
                    vec![declaracion],
                    desde,
                    claves,
                    Path::new("places/monte_tazir.ron"),
                    TipoElementoContenido::Lugar,
                    "monte_tazir",
                )
            };
            let primera = validar(origen, "Lugar(\"rio_tazir\")").unwrap();
            let inversa = validar(destino, "Lugar(\"monte_tazir\")").unwrap();
            assert_eq!(
                normalizar_relaciones(primera.iter().chain(inversa.iter()))
                    .unwrap()
                    .len(),
                2
            );
            assert_eq!(
                normalizar_relaciones(primera.iter().chain(primera.iter()))
                    .unwrap_err()
                    .diagnosticos()[0]
                    .clase(),
                ClaseDiagnosticoContenido::Duplicado
            );
            for (desde, hacia, clase) in [
                (
                    actor,
                    "Lugar(\"rio_tazir\")",
                    ClaseDiagnosticoContenido::ValorInvalido,
                ),
                (
                    origen,
                    "Actor(\"principe_perdido\")",
                    ClaseDiagnosticoContenido::ValorInvalido,
                ),
                (
                    origen,
                    "Lugar(\"monte_tazir\")",
                    ClaseDiagnosticoContenido::ValorInvalido,
                ),
                (
                    origen,
                    "Lugar(\"rio_inexistente\")",
                    ClaseDiagnosticoContenido::ReferenciaInvalida,
                ),
            ] {
                let error = validar(desde, hacia).err().expect("declaración inválida");
                assert_eq!(error.diagnosticos()[0].clase(), clase, "{tipo} {hacia}");
                assert!(error.diagnosticos()[0].detalle.contains("relaciones[0]"));
            }
        }
    }

    #[test]
    fn relaciones_de_contenido_rechazan_referencias_tipos_y_duplicados() {
        let lugar_cero = IdLugar::desde_posicion(0).expect("ID válido");
        let lugar_uno = IdLugar::desde_posicion(1).expect("ID válido");
        let actor_cero = IdActor::desde_posicion(0).expect("ID válido");
        let claves = CatalogoClaves {
            objetos_por_clave: BTreeMap::new(),
            claves_por_objeto: BTreeMap::new(),
            colectivos_por_clave: BTreeMap::new(),
            claves_por_colectivo: BTreeMap::new(),
            conceptos_por_clave: BTreeMap::new(),
            claves_por_concepto: BTreeMap::new(),
            actores_por_clave: BTreeMap::from([("actor".to_owned(), actor_cero)]),
            claves_por_actor: BTreeMap::from([(actor_cero, "actor".to_owned())]),
            lugares_por_clave: BTreeMap::from([
                ("origen".to_owned(), lugar_cero),
                ("destino".to_owned(), lugar_uno),
            ]),
            claves_por_lugar: BTreeMap::from([
                (lugar_cero, "origen".to_owned()),
                (lugar_uno, "destino".to_owned()),
            ]),
        };
        let declaracion = || DeclaracionRelacionDto {
            mercancia: None,
            tipo: TipoRelacionDto::Conectado,
            destino: DestinoRelacionDto::Lugar("destino".to_owned()),
        };
        let primera = validar_relaciones(
            vec![declaracion()],
            ExtremoRelacion::Lugar(lugar_cero),
            &claves,
            Path::new("places/origen.ron"),
            TipoElementoContenido::Lugar,
            "origen",
        )
        .unwrap_or_else(|_| panic!("Relación válida"));
        let inversa = validar_relaciones(
            vec![DeclaracionRelacionDto {
                mercancia: None,
                tipo: TipoRelacionDto::Conectado,
                destino: DestinoRelacionDto::Lugar("origen".to_owned()),
            }],
            ExtremoRelacion::Lugar(lugar_uno),
            &claves,
            Path::new("places/destino.ron"),
            TipoElementoContenido::Lugar,
            "destino",
        )
        .unwrap_or_else(|_| panic!("Relación inversa aislada válida"));
        let duplicada = normalizar_relaciones(primera.iter().chain(inversa.iter()))
            .expect_err("la orientación inversa también duplica");
        assert_eq!(
            duplicada.diagnosticos()[0].clase(),
            ClaseDiagnosticoContenido::Duplicado
        );

        let actor = validar_relaciones(
            vec![declaracion()],
            ExtremoRelacion::Actor(actor_cero),
            &claves,
            Path::new("actors/actor.ron"),
            TipoElementoContenido::Actor,
            "actor",
        )
        .err()
        .expect("Conectado no admite Actores");
        assert_eq!(
            actor.diagnosticos()[0].clase(),
            ClaseDiagnosticoContenido::ValorInvalido
        );

        let desconocida = validar_relaciones(
            vec![DeclaracionRelacionDto {
                mercancia: None,
                tipo: TipoRelacionDto::Conectado,
                destino: DestinoRelacionDto::Lugar("ausente".to_owned()),
            }],
            ExtremoRelacion::Lugar(lugar_cero),
            &claves,
            Path::new("places/origen.ron"),
            TipoElementoContenido::Lugar,
            "origen",
        )
        .err()
        .expect("una referencia inexistente se rechaza");
        assert_eq!(
            desconocida.diagnosticos()[0].clase(),
            ClaseDiagnosticoContenido::ReferenciaInvalida
        );
    }
}
