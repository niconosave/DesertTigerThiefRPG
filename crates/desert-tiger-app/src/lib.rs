//! Composición de partidas y fachada independiente del frontend.

mod adornos;
mod clases;
mod comentarios;
mod cronica;
pub use cronica::{EntradaCronica, escribir_cronica};
/// Juega esos eventos muchas veces, al azar, y cuenta por dónde pasó.
pub fn recorrer_eventos(
    contenido: &ContenidoValidado,
    preparacion: &str,
    claves: &[&str],
    veces: u32,
) -> Result<String, String> {
    eventos::relato::recorrer(contenido, preparacion, claves, veces)
}
mod frases;
mod gente;
pub use adornos::{
    CLAVES_PUERTAS, CatalogoAdornos, CatalogoEquipo, DibujoAdorno, GlifoAdorno, PREFIJO_TERMINAL,
};
/// Un color de retrato por su nombre (`azulClaro`, `#rrggbb`).
pub fn color_retrato_por_nombre(texto: &str) -> Option<ColorRetrato> {
    contenido::color_retrato(texto)
}
mod contenido;
mod retrato_vestido;
pub use retrato_vestido::{Armadura, Casco, EquipoPuesto, PiezaEquipo, vestir};
mod encuentro;
pub use encuentro::{
    AccionPuerta, Agua, Arma, ArmaDistancia, Asentamiento, CasillaPeligroVisible, ClaseEfecto, ClaseIndicacion, ComportamientoVisible,
    DecisionVisible, EfectoVisible, EncuadreEncuentro, Escudo, FichaEncuentro, GuardiaFicha, FraseVisible,
    GravedadHerida, ImportanciaEncuadre, IndicacionVisible, ManchaVisible, ObjetivoAtaque,
    ObjetivoObjeto, ObjetoEncuentro, PasoVisible, PosturaFicha, RitmoPulso, RotuloVisible, Rumbo,
    Terreno, TerrenoEncuentro, TipoEncuadre, TipoEscenario, VistaEncuentro, VozFicha,
};
mod eventos;
pub use eventos::{
    Decorado, FondoEvento, IdOpcionEvento, IdPresentacionEvento, OpcionEvento, VistaEvento,
};
mod contexto_viaje;
mod fase_npc;
mod fichas;
pub use desert_tiger_core::acciones::ErrorAcampada;
pub use desert_tiger_core::{ExtremoRelacion, IdConcepto, IdRelacion, TipoRelacion};
pub use fichas::{
    EntradaFicha, ErrorConsultaFicha, ResumenElemento, SentidoRelacionFicha, VistaFicha,
    VistaRelacionFicha,
};
mod lua;
mod narracion_viaje;
mod sesion;
mod tiempo;
mod vision_mapa;
pub use vision_mapa::VisibilidadTile;

pub use contenido::{
    ArteLugar, BocaRetrato, CeldaRetrato, ClaseDiagnosticoContenido, ClaveTipoTile, ColorRetrato,
    ColoresActor,
    ContenidoValidado, CoordenadaMapa, DiagnosticoContenido, ElementoDiagnosticoContenido,
    ErrorClaveTipoTile, ErrorContenido, EstiloCeldaRetrato, FormaBoca, GraficoRetrato,
    OrigenDiagnosticoContenido, ParpadeoRetrato, ParteCuerpo, PosicionDiagnosticoContenido,
    PosicionRetrato,
    RetratoActor, RostroRetrato, TipoElementoContenido, VozActor, VozBase, cargar_contenido,
    cargar_retrato,
    validar_documento_actor,
};
pub use desert_tiger_core::acciones::{
    ClaveEscena, RechazoAccion, RegistroProyecto, RolPresentacion,
};
pub use desert_tiger_core::{Duracion, Fecha, IdActor, IdLugar, Mes};
pub use fase_npc::{
    CodigoFalloPoliticaNpc, CronologiaNpc, DiagnosticoPoliticaNpc, EntradaResumenNpc,
    EtapaFalloPoliticaNpc, ResumenNpc,
};
pub use sesion::{
    AccionDisponible, CausaIndisponibilidad, CodigoErrorCrearPartida, CodigoFatalSesion,
    ConfiguracionPartida, ErrorCrearPartida, FilaCombatePrueba, ErrorIntencion, IdDecisionVista, IdFragmento,
    IdOpcionVista, IntencionFrontend, Partida, VistaActor, VistaDecision, VistaFatal, VistaFin,
    VistaFragmento, VistaLugar, VistaMapa, VistaMundo, VistaOpcionDecision, VistaProgresoViaje,
    VistaSesion,
};

pub use sesion::{IdCampamento, IntegranteCampamento, VistaCampamento};
pub use sesion::{
    AccionPreparacion, MomentoPreparacion, PiezaVista, VistaParteGlobo, VistaPreparacion,
};

pub use desert_tiger_core::{HermanoDerivado, Progenitores, UbicacionActor};
pub use fichas::{VinculoFicha, VistaUbicacionActor};

pub use sesion::{PresentacionDecision, VistaRutaPropuesta};

pub use desert_tiger_core::IdColectivo;
pub use sesion::{IdCierre, IdContinuacionCierre, IdEspera, VistaColectivo, VistaEsperaOrdenes};

pub use desert_tiger_core::IdObjeto;
