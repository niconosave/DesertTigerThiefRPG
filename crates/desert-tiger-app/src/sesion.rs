#[cfg(test)]
mod apertura_pruebas;
mod ataque;
mod batalla;
mod encuadre;
mod espera;
mod elegir;
mod eventos_partida;
mod fin;
mod ordenar;
#[cfg(test)]
mod eventos_pruebas;
#[cfg(test)]
mod pasajes_pruebas;
mod preparacion;
mod registro_combate;
mod serie_prueba;
pub use preparacion::{
    AccionPreparacion, MomentoPreparacion, PiezaVista, VistaParteGlobo, VistaPreparacion,
};
pub use serie_prueba::FilaCombatePrueba;
use crate::contenido::{
    ArteLugar, ClaveTipoTile, ContenidoValidado, CoordenadaMapa, EstadoMapa, RetratoActor,
};
use crate::eventos::{IdOpcionEvento, IdPresentacionEvento, VistaEvento};
use crate::fase_npc::ResumenNpc;
use crate::vision_mapa::{VisibilidadTile, VisionMapa};
use desert_tiger_core::acciones::intervenciones::{
    self as motor_eventos, ClasePunto, EjecucionIntervenida,
};
use desert_tiger_core::acciones::{
    self, ClaveEscena, ClaveTarjeta, ContextoAccion, IdPaso, OpcionViaje, PasoAccion,
    RechazoAccion, RegistroEscena, RegistroProyecto, RespuestaDecision, RolPresentacion,
};
use desert_tiger_core::azar::{ErrorFuenteAzar, FuenteAzar};
use desert_tiger_core::{
    Duracion, Fecha, FraccionDia, IdActor, IdColectivo, IdLugar, InstanteAccion, Mundo,
};
use rand::rngs::SysRng;
use rand::{RngExt, SeedableRng, TryRng};
use rand_chacha::ChaCha12Rng;
use std::{error::Error, fmt, num::NonZeroUsize};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ConfiguracionPartida {
    pub semilla: Option<u64>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CodigoErrorCrearPartida {
    ContenidoInconsistente,
    EntropiaNoDisponible,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ErrorCrearPartida {
    pub codigo: CodigoErrorCrearPartida,
    pub detalle: String,
}
impl fmt::Display for ErrorCrearPartida {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.detalle)
    }
}
impl Error for ErrorCrearPartida {}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub struct IdFragmento(u64);
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub struct IdDecisionVista(u64);
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub struct IdOpcionVista(u32);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IntencionFrontend {
    ComenzarRecuperacion {
        objetivo: crate::IdObjeto,
    },
    ComenzarRescate {
        objetivo: IdActor,
    },
    ComenzarAtaque {
        objetivo: IdActor,
    },
    AvanzarEncuentro {
        id: u64,
        paso: u64,
    },
    /// Responde la decisión que el encuentro ofrece: `opcion` es el índice
    /// en `VistaEncuentro::decision`.
    ElegirEncuentro {
        id: u64,
        paso: u64,
        opcion: usize,
    },
    CerrarEncuentro {
        id: u64,
        paso: u64,
    },
    EsperarOrdenes {
        campamento: IdCampamento,
    },
    /// Encargarle algo a quien está al servicio del jugador.
    DarOrdenes {
        campamento: IdCampamento,
    },
    AvanzarEspera {
        espera: IdEspera,
        intervalo: u64,
    },
    CancelarEspera {
        espera: IdEspera,
    },
    ContinuarCierre {
        token: IdContinuacionCierre,
    },
    ContinuarEvento {
        presentacion: IdPresentacionEvento,
    },
    ResponderEvento {
        presentacion: IdPresentacionEvento,
        opcion: IdOpcionEvento,
    },
    ComenzarCampamento,
    AbandonarCampamento {
        campamento: IdCampamento,
    },
    ComenzarViaje {
        destino: IdLugar,
    },
    ResponderDecision {
        decision: IdDecisionVista,
        opcion: IdOpcionVista,
    },
    ContinuarPresentacion {
        fragmento: IdFragmento,
    },
    /// En la viñeta de la preparación antes del combate (contrato 21).
    Preparar {
        id: u64,
        paso: u64,
        accion: AccionPreparacion,
    },
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ErrorIntencion {
    CampamentoNoVigente,
    AcampadaRechazada(acciones::ErrorAcampada),
    FaseIncompatible,
    FragmentoNoVigente,
    DecisionNoVigente,
    OpcionNoVigente,
    AccionRechazada(RechazoAccion),
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum VistaSesion {
    Encuentro(crate::VistaEncuentro),
    EsperandoOrdenes(VistaEsperaOrdenes),
    ProcesandoCierre { token: IdContinuacionCierre },
    PresentandoEvento(VistaEvento),
    EsperandoDecisionEvento(VistaEvento),
    Acampando(VistaCampamento),
    Disponible(VistaMundo),
    PresentandoAccion(VistaFragmento),
    EsperandoDecision(VistaDecision),
    Fatal(VistaFatal),
    /// Al final de los combates de prueba: una fila por combate.
    ResultadosCombates(Vec<FilaCombatePrueba>),
    /// La partida terminó.
    Fin(VistaFin),
    /// La viñeta antes del combate (contrato 21).
    Preparacion(Box<VistaPreparacion>),
}
/// El epílogo: cómo terminó y qué fue de cada uno.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VistaFin {
    pub titulo: String,
    pub gana: bool,
    pub texto: String,
    /// Todo lo que pasó, por día.
    pub cronica: String,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VistaMundo {
    pub colectivo: Option<Box<VistaColectivo>>,
    /// Quien encabeza el grupo en el que va el jugador, si va en el de otro.
    pub va_con: Option<IdActor>,
    pub mapa: VistaMapa,
    pub lugares: Vec<VistaLugar>,
    pub lugar_jugador: IdLugar,
    pub jugador: VistaActor,
    pub companeros: Vec<VistaActor>,
    pub acciones: Vec<AccionDisponible>,
    pub causa_indisponibilidad: Option<CausaIndisponibilidad>,
    pub resumen_npc_reciente: Option<ResumenNpc>,
    /// Lo que lleva puesto cada uno del grupo al hablar (contrato 22).
    pub equipo_al_hablar: Vec<(IdActor, crate::EquipoPuesto)>,
}
impl VistaMundo {
    /// Señal visual para los retratos del grupo; no modifica actores del Mundo.
    /// Una expresión ausente del retrato conserva su cara base.
    pub fn mostrar_expresion_grupo(&mut self, expresion: Option<&str>) {
        for actor in std::iter::once(&mut self.jugador).chain(&mut self.companeros) {
            actor.expresion = expresion.map(str::to_owned);
        }
    }
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VistaMapa {
    pub ancho: usize,
    pub alto: usize,
    pub celdas: Vec<ClaveTipoTile>,
    pub visibilidad: Vec<VisibilidadTile>,
    pub tipos_declarados: Vec<ClaveTipoTile>,
}
impl VistaMapa {
    pub fn visibilidad_en(&self, coordenada: CoordenadaMapa) -> VisibilidadTile {
        if coordenada.x >= self.ancho || coordenada.y >= self.alto {
            return VisibilidadTile::Desconocido;
        }
        self.visibilidad
            .get(coordenada.y * self.ancho + coordenada.x)
            .copied()
            .unwrap_or(VisibilidadTile::Desconocido)
    }
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VistaLugar {
    pub id: IdLugar,
    pub nombre: String,
    pub nombre_abreviado: String,
    pub descripcion: String,
    pub arte: Option<ArteLugar>,
    pub simbolo: Option<char>,
    pub coordenada_central: CoordenadaMapa,
    pub coordenadas_rotulo: Vec<CoordenadaMapa>,
    pub caracteristicas: Vec<String>,
    pub conectados: Vec<IdLugar>,
}
impl VistaLugar {
    pub fn es_region(&self) -> bool {
        self.caracteristicas.iter().any(|c| c == "region")
    }
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VistaActor {
    pub nombre: String,
    pub id: IdActor,
    pub retrato: RetratoActor,
    pub expresion: Option<String>,
    pub colores: crate::ColoresActor,
    pub voz: crate::VozActor,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AccionDisponible {
    Recuperar {
        objetivos: Vec<crate::ObjetivoObjeto>,
    },
    Rescatar {
        objetivos: Vec<crate::ObjetivoAtaque>,
    },
    Atacar {
        objetivos: Vec<crate::ObjetivoAtaque>,
    },
    Acampar,
    Viajar {
        destinos: Vec<IdLugar>,
    },
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CausaIndisponibilidad {
    JugadorMuerto,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VistaFragmento {
    pub fogata_encendida: bool,
    pub id: IdFragmento,
    pub titulo: String,
    pub texto: String,
    pub escena: Option<ClaveEscena>,
    pub rol: RolPresentacion,
    pub proyecto: Option<RegistroProyecto>,
    pub progreso: VistaProgresoViaje,
    pub detalle: Vec<String>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VistaProgresoViaje {
    pub lugar_paisaje: IdLugar,
    pub lugar_confirmado: IdLugar,
    pub nombre_lugar_confirmado: String,
    pub siguiente_lugar: Option<IdLugar>,
    pub nombre_siguiente_lugar: Option<String>,
    pub destino_final: IdLugar,
    pub nombre_destino_final: String,
    pub duracion_transcurrida: Duracion,
    pub tiempo_transcurrido: String,
    pub fecha_proyectada: Fecha,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VistaDecision {
    pub presentacion: PresentacionDecision,
    pub id: IdDecisionVista,
    pub titulo: String,
    pub texto: String,
    pub escena: Option<ClaveEscena>,
    pub rol: RolPresentacion,
    pub proyecto: Option<RegistroProyecto>,
    pub progreso: VistaProgresoViaje,
    pub detalle: Vec<String>,
    pub opciones: Vec<VistaOpcionDecision>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PresentacionDecision {
    Vineta,
    PlanificacionRutas,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VistaRutaPropuesta {
    pub proponentes: Vec<String>,
    pub lugares: Vec<IdLugar>,
    pub tiempo_previsto: String,
    pub respaldos: Vec<String>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VistaOpcionDecision {
    pub ruta: Option<VistaRutaPropuesta>,
    pub id: IdOpcionVista,
    pub texto: String,
    pub detalle: Option<String>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CodigoFatalSesion {
    EventoNarrativo,
    Motor,
    Calendario,
    IntegracionNpc,
    AzarNpc,
    CoordinacionNpc,
    EstadoInconsistente,
    ContadorAgotado,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VistaFatal {
    pub codigo: CodigoFatalSesion,
    pub mensaje: String,
}

#[derive(Clone, Debug)]
struct AzarChaCha(ChaCha12Rng);
impl FuenteAzar for AzarChaCha {
    fn elegir_indice(&mut self, n: NonZeroUsize) -> Result<usize, ErrorFuenteAzar> {
        Ok(self.0.random_range(0..n.get()))
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub struct IdCampamento(u64);

impl IdCampamento {
    /// El campamento con ese ordinal en la sesión (0 es el primero).
    pub const fn desde_ordinal(ordinal: u64) -> Self {
        Self(ordinal)
    }
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IntegranteCampamento {
    pub actor: IdActor,
    pub nombre: String,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VistaCampamento {
    pub descanso_cubierto: bool,
    pub colectivo: Option<Box<VistaColectivo>>,
    pub puede_esperar_ordenes: bool,
    /// Alguien está a su servicio y puede recibir una orden.
    pub puede_ordenar: bool,
    /// Está preso: no espera órdenes, deja pasar el tiempo.
    pub preso: bool,
    /// No va con nadie que le dé órdenes: deja pasar los días.
    pub libre: bool,
    pub id: IdCampamento,
    pub lugar: IdLugar,
    pub integrantes: Vec<IntegranteCampamento>,
}
#[derive(Debug)]
enum FalloCierreAccion {
    Calendario(String),
    Proyeccion(String),
}
impl FalloCierreAccion {
    fn codigo(&self) -> CodigoFatalSesion {
        match self {
            Self::Calendario(_) => CodigoFatalSesion::Calendario,
            Self::Proyeccion(_) => CodigoFatalSesion::EstadoInconsistente,
        }
    }
    fn detalle(self) -> String {
        match self {
            Self::Calendario(s) | Self::Proyeccion(s) => s,
        }
    }
}
pub struct Partida {
    ataque: Option<ataque::AtaqueActivo>,
    espera: Option<espera::EsperaOrdenes>,
    cierre: Option<IdCierre>,
    eventos: crate::eventos::coordinador::Coordinador,
    continuacion_evento: Option<eventos_partida::Continuacion>,
    turno_npc: eventos_partida::TurnoNpc,
    /// Hubo una batalla dentro de un evento y falta mirar lo que dejó.
    hubo_batalla: bool,
    /// Lo que se le pregunta al jugador mientras da una orden.
    ordenando: Option<ordenar::Ordenando>,
    /// Todavía no se eligió con quién jugar.
    eligiendo: bool,
    acampada: Option<acciones::Acampada>,
    mundo: Mundo,
    mapa: EstadoMapa,
    vision: VisionMapa,
    contenido: ContenidoValidado,
    vista: VistaSesion,
    mundo_visible: VistaMundo,
    azar: Box<dyn FuenteAzar>,
    /// Semilla de la partida: de ella sale la de cada lugar.
    semilla: u64,
    ejecucion: Option<EjecucionIntervenida>,
    paso: Option<IdPaso>,
    opciones: Vec<OpcionViaje>,
    rumbos: acciones::CatalogoRumbos,
    inicio: InstanteAccion,
    resto: FraccionDia,
    ordinal: u64,
    /// Opción de desarrollo: el grupo no puede ser herido en los encuentros.
    invulnerables: bool,
    /// Opción de desarrollo: el escenario de los próximos ataques, por su
    /// lugar en `escenarios_de_desarrollo`; sin él, el que sale del mundo.
    escenario_forzado: Option<usize>,
    /// Opción de desarrollo: la franja del día de los próximos ataques.
    franja_forzada: Option<desert_tiger_core::encuentros::Franja>,
    /// Los combates de prueba, si la partida es solo eso.
    serie: Option<serie_prueba::Serie>,
    /// La viñeta antes del combate, mientras dura.
    vineta: Option<preparacion::Vineta>,
    /// Cuánto hablaron los personajes hace poco (contrato 24, §7).
    comentarios: crate::comentarios::Economia,
}
fn error_crear(detalle: String) -> ErrorCrearPartida {
    ErrorCrearPartida {
        codigo: CodigoErrorCrearPartida::ContenidoInconsistente,
        detalle,
    }
}
impl Partida {
    pub fn nueva(
        contenido: &ContenidoValidado,
        config: ConfiguracionPartida,
    ) -> Result<Self, ErrorCrearPartida> {
        let semilla = Self::semilla_de(config)?;
        Self::con_azar(
            contenido,
            Box::new(AzarChaCha(ChaCha12Rng::seed_from_u64(semilla))),
            semilla,
        )
    }
    fn semilla_de(config: ConfiguracionPartida) -> Result<u64, ErrorCrearPartida> {
        config.semilla.map_or_else(
            || {
                SysRng.try_next_u64().map_err(|e| ErrorCrearPartida {
                    codigo: CodigoErrorCrearPartida::EntropiaNoDisponible,
                    detalle: e.to_string(),
                })
            },
            Ok,
        )
    }
    fn con_azar(
        contenido: &ContenidoValidado,
        azar: Box<dyn FuenteAzar>,
        semilla: u64,
    ) -> Result<Self, ErrorCrearPartida> {
        let mut partida = Self::sin_empezar(contenido, azar, semilla)?;
        partida.empezar();
        Ok(partida)
    }
    fn empezar(&mut self) {
        let hoy = self.mundo.fecha();
        if let Err(e) = self.abrir_fecha(hoy, eventos_partida::Continuacion::Inicial) {
            self.fatal(CodigoFatalSesion::EventoNarrativo, e);
        }
    }
    fn sin_empezar(
        contenido: &ContenidoValidado,
        azar: Box<dyn FuenteAzar>,
        semilla: u64,
    ) -> Result<Self, ErrorCrearPartida> {
        let (mundo, mapa) = contenido
            .instanciar_estado()
            .map_err(|e| error_crear(e.to_string()))?;
        let rumbos = crate::contexto_viaje::construir(&mundo, contenido.presentacion())
            .map_err(error_crear)?;
        let inicio = InstanteAccion {
            fecha: mundo.fecha(),
            fraccion: FraccionDia::CERO,
        };
        let mut vision = VisionMapa::nueva(&mapa);
        let origen = contenido
            .presentacion()
            .lugar(mundo.ubicacion_grupo())
            .ok_or_else(|| error_crear("falta el lugar inicial del observador".into()))?
            .coordenada_central()
            .ok_or_else(|| error_crear("lugar inicial fuera del mapa".into()))?;
        vision.observar(&mapa, origen);
        let base = proyectar_mundo(&mundo, &mapa, contenido, &vision, None).map_err(error_crear)?;
        Ok(Self {
            espera: None,
            cierre: None,
            ataque: None,
            eventos: Default::default(),
            continuacion_evento: None,
            turno_npc: Default::default(),
            hubo_batalla: false,
            ordenando: None,
            eligiendo: false,
            acampada: None,
            mundo,
            mapa,
            vision,
            contenido: contenido.clone(),
            vista: VistaSesion::Disponible(base.clone()),
            mundo_visible: base,
            azar,
            semilla,
            ejecucion: None,
            paso: None,
            opciones: Vec::new(),
            rumbos,
            inicio,
            resto: FraccionDia::CERO,
            ordinal: 0,
            invulnerables: false,
            escenario_forzado: None,
            franja_forzada: None,
            serie: None,
            vineta: None,
            comentarios: Default::default(),
        })
    }
    pub fn fecha_actual(&self) -> Fecha {
        self.mundo.fecha()
    }
    pub fn vista(&self) -> VistaSesion {
        self.vista.clone()
    }
    pub fn mundo_visible(&self) -> VistaMundo {
        self.mundo_visible.clone()
    }
    /// Opción de desarrollo: si el grupo puede ser herido en los encuentros.
    /// Vale para el encuentro en curso y los siguientes.
    pub fn invulnerables(&self) -> bool {
        self.invulnerables
    }
    pub fn alternar_invulnerables(&mut self) {
        self.invulnerables = !self.invulnerables;
        if let Some(a) = &mut self.ataque {
            a.motor.invulnerables = self.invulnerables;
        }
    }
    /// Opción de desarrollo: el nombre del escenario forzado, o `None` si
    /// los ataques usan el que sale del mundo.
    pub fn escenario_forzado(&self) -> Option<&'static str> {
        self.escenario_forzado
            .map(|i| desert_tiger_core::encuentros::escenarios_de_desarrollo()[i].nombre)
    }
    /// Pasa al escenario forzado siguiente (o al anterior, con `atras`); después
    /// del último vuelve al escenario del mundo.
    pub fn cambiar_escenario_forzado(&mut self, atras: bool) {
        let n = desert_tiger_core::encuentros::escenarios_de_desarrollo().len();
        // 0 es el escenario del mundo; i + 1, el forzado i.
        let actual = self.escenario_forzado.map_or(0, |i| i + 1);
        let siguiente = if atras {
            (actual + n) % (n + 1)
        } else {
            (actual + 1) % (n + 1)
        };
        self.escenario_forzado = siguiente.checked_sub(1);
    }
    /// Opción de desarrollo: la franja de los próximos ataques, o `None` si
    /// llegan a la hora de siempre (contrato 15, 4.17).
    pub fn franja_forzada(&self) -> Option<&'static str> {
        self.franja_forzada.map(|f| f.nombre())
    }
    /// Pasa a la franja siguiente (o a la anterior, con `atras`); después de
    /// la última vuelve a la hora de siempre.
    pub fn cambiar_franja_forzada(&mut self, atras: bool) {
        use desert_tiger_core::encuentros::Franja;
        let n = Franja::TODAS.len();
        let actual = self
            .franja_forzada
            .and_then(|f| Franja::TODAS.iter().position(|t| *t == f))
            .map_or(0, |i| i + 1);
        let siguiente = if atras {
            (actual + n) % (n + 1)
        } else {
            (actual + 1) % (n + 1)
        };
        self.franja_forzada = siguiente.checked_sub(1).map(|i| Franja::TODAS[i]);
    }
    /// La hora de los próximos ataques.
    pub(crate) fn hora_del_ataque(&self) -> u8 {
        self.franja_forzada
            .map_or(desert_tiger_core::encuentros::HORA_DE_LLEGADA, |f| f.hora())
    }
    /// Proyección de depuración: revela el terreno actual sin alterar la exploración.
    pub fn mapa_completo_para_desarrollo(&self) -> VistaMapa {
        VistaMapa {
            ancho: self.mapa.ancho(),
            alto: self.mapa.alto(),
            celdas: self.mapa.celdas().to_vec(),
            visibilidad: vec![VisibilidadTile::Visible; self.mapa.celdas().len()],
            tipos_declarados: self.mapa.tipos_declarados().cloned().collect(),
        }
    }
    pub fn procesar(
        &mut self,
        intencion: IntencionFrontend,
    ) -> Result<VistaSesion, ErrorIntencion> {
        // Lo que el jugador decide en un evento es parte de la crónica.
        let decide = match (&intencion, &self.vista) {
            (
                IntencionFrontend::ResponderEvento { opcion, .. },
                VistaSesion::EsperandoDecisionEvento(v),
            ) => v
                .opciones
                .iter()
                .find(|o| o.id == *opcion)
                .map(|o| (v.fecha, o.texto.clone())),
            _ => None,
        };
        if let Some((fecha, opcion)) = decide {
            self.eventos.cronica.decidir(
                &self.mundo,
                &self.contenido.eventos().nombres,
                fecha,
                &opcion,
            );
        }
        let vista = self.procesar_intencion(intencion)?;
        self.anotar_cronica();
        Ok(vista)
    }
    /// Lo que cambió fuera de los eventos: los golpes de un combate, un viaje.
    pub(crate) fn anotar_cronica(&mut self) {
        let fecha = match &self.vista {
            VistaSesion::PresentandoAccion(v) => v.progreso.fecha_proyectada,
            _ => self.mundo.fecha(),
        };
        let llego = self.ejecucion.is_none() && self.continuacion_evento.is_none();
        self.eventos.cronica.observar(
            &self.mundo,
            &self.contenido.eventos().nombres,
            fecha,
            llego,
        );
    }
    /// Lo que pasó en la partida hasta ahora, por fecha.
    pub fn cronica(&self) -> Vec<crate::EntradaCronica> {
        self.eventos.cronica.entradas()
    }
    fn procesar_intencion(
        &mut self,
        intencion: IntencionFrontend,
    ) -> Result<VistaSesion, ErrorIntencion> {
        if matches!(
            intencion,
            IntencionFrontend::ComenzarAtaque { .. }
                | IntencionFrontend::ComenzarRescate { .. }
                | IntencionFrontend::ComenzarRecuperacion { .. }
                | IntencionFrontend::AvanzarEncuentro { .. }
                | IntencionFrontend::ElegirEncuentro { .. }
                | IntencionFrontend::CerrarEncuentro { .. }
        ) {
            return self.procesar_ataque(intencion);
        }
        if let IntencionFrontend::Preparar { id, paso, accion } = intencion {
            return self.procesar_preparacion(id, paso, accion);
        }
        if matches!(
            intencion,
            IntencionFrontend::EsperarOrdenes { .. }
                | IntencionFrontend::AvanzarEspera { .. }
                | IntencionFrontend::CancelarEspera { .. }
                | IntencionFrontend::ContinuarCierre { .. }
        ) {
            return self.procesar_espera(intencion);
        }
        if let IntencionFrontend::DarOrdenes { campamento } = intencion {
            return self.comenzar_orden(campamento);
        }
        if let IntencionFrontend::ContinuarEvento { presentacion } = intencion {
            if !matches!(&self.vista,VistaSesion::PresentandoEvento(v) if v.id==presentacion) {
                return Err(ErrorIntencion::FragmentoNoVigente);
            }
            self.eventos
                .responder(presentacion, None, self.contenido.eventos())
                .map_err(|_| ErrorIntencion::FragmentoNoVigente)?;
            if let Err(e) = self.conducir_eventos() {
                self.fatal(CodigoFatalSesion::EventoNarrativo, e);
            }
            return Ok(self.vista());
        }
        if let IntencionFrontend::ResponderEvento {
            presentacion,
            opcion,
        } = intencion
        {
            if !matches!(&self.vista,VistaSesion::EsperandoDecisionEvento(v) if v.id==presentacion)
            {
                return Err(ErrorIntencion::DecisionNoVigente);
            }
            if self.eligiendo {
                return self.responder_personaje(opcion.numero());
            }
            if self.ordenando.is_some() {
                return self.responder_orden(opcion.numero());
            }
            self.eventos
                .responder(presentacion, Some(opcion), self.contenido.eventos())
                .map_err(|_| ErrorIntencion::OpcionNoVigente)?;
            if let Err(e) = self.conducir_eventos() {
                self.fatal(CodigoFatalSesion::EventoNarrativo, e);
            }
            return Ok(self.vista());
        }
        match intencion {
            IntencionFrontend::ComenzarAtaque { .. }
            | IntencionFrontend::ComenzarRescate { .. }
            | IntencionFrontend::ComenzarRecuperacion { .. }
            | IntencionFrontend::AvanzarEncuentro { .. }
            | IntencionFrontend::ElegirEncuentro { .. }
            | IntencionFrontend::CerrarEncuentro { .. }
            | IntencionFrontend::Preparar { .. } => {
                return Err(ErrorIntencion::FaseIncompatible);
            }
            IntencionFrontend::EsperarOrdenes { .. }
            | IntencionFrontend::AvanzarEspera { .. }
            | IntencionFrontend::CancelarEspera { .. }
            | IntencionFrontend::ContinuarCierre { .. }
            | IntencionFrontend::DarOrdenes { .. } => unreachable!("tratadas antes"),
            IntencionFrontend::ContinuarEvento { .. }
            | IntencionFrontend::ResponderEvento { .. } => {
                return Err(ErrorIntencion::FaseIncompatible);
            }
            IntencionFrontend::ComenzarCampamento => {
                if !matches!(self.vista, VistaSesion::Disponible(_)) {
                    return Err(ErrorIntencion::FaseIncompatible);
                }
                let acampada = acciones::iniciar_acampada(&self.mundo, self.mundo.actor_jugador())
                    .map_err(ErrorIntencion::AcampadaRechazada)?;
                let Some(ordinal) = self.ordinal.checked_add(1) else {
                    self.fatal(
                        CodigoFatalSesion::ContadorAgotado,
                        "contador de campamentos agotado".into(),
                    );
                    return Ok(self.vista());
                };
                let mut mundo = match proyectar_mundo(
                    &self.mundo,
                    &self.mapa,
                    &self.contenido,
                    &self.vision,
                    None,
                ) {
                    Ok(m) => m,
                    Err(e) => {
                        self.fatal(CodigoFatalSesion::EstadoInconsistente, e);
                        return Ok(self.vista());
                    }
                };
                let integrantes = mundo
                    .companeros
                    .iter()
                    .chain(std::iter::once(&mundo.jugador))
                    .map(|a| IntegranteCampamento {
                        actor: a.id,
                        nombre: a.nombre.clone(),
                    })
                    .collect();
                mundo.acciones.clear();
                self.ordinal = ordinal;
                self.inicio = InstanteAccion {
                    fecha: self.mundo.fecha(),
                    fraccion: self.resto,
                };
                self.acampada = Some(acampada);
                self.vista = VistaSesion::Acampando(VistaCampamento {
                    descanso_cubierto: false,
                    colectivo: mundo.colectivo.clone(),
                    puede_esperar_ordenes: self.quien_ordena().is_some(),
                    puede_ordenar: self.puede_ordenar_algo(),
                    preso: self.mundo.preso(self.mundo.actor_jugador()),
                    libre: self.decide_solo(),
                    id: IdCampamento(ordinal),
                    lugar: mundo.lugar_jugador,
                    integrantes,
                });
                self.mundo_visible = mundo;
                let mut ctx = self.contexto_sesion(ClasePunto::AcamparInicio);
                ctx.accion = Some("acampar");
                ctx.objetivo = Some(crate::ExtremoRelacion::Lugar(ctx.lugar));
                if let Err(e) = self.abrir_eventos(
                    ctx,
                    eventos_partida::Continuacion::Restaurar(Box::new(self.vista())),
                ) {
                    self.fatal(CodigoFatalSesion::EventoNarrativo, e);
                }
                return Ok(self.vista());
            }
            IntencionFrontend::AbandonarCampamento { campamento } => {
                let VistaSesion::Acampando(v) = &self.vista else {
                    return Err(ErrorIntencion::FaseIncompatible);
                };
                if v.id != campamento {
                    return Err(ErrorIntencion::CampamentoNoVigente);
                }
                let Some(acampada) = self.acampada.take() else {
                    self.fatal(
                        CodigoFatalSesion::EstadoInconsistente,
                        "campamento sin acampada".into(),
                    );
                    return Ok(self.vista());
                };
                let resultado = acciones::finalizar_acampada(acampada);
                if resultado.tiempo.duracion == Duracion::desde_dias(0)
                    && resultado.tiempo.fraccion == FraccionDia::CERO
                {
                    if let Err(e) = self.terminar_cierre() {
                        self.fatal(CodigoFatalSesion::EstadoInconsistente, e);
                    }
                    return Ok(self.vista());
                }
                self.inicio = InstanteAccion {
                    fecha: self.mundo.fecha(),
                    fraccion: self.resto,
                };
                if let Err(e) = self.concluir_accion(resultado.tiempo) {
                    self.fatal(e.codigo(), e.detalle());
                }
                return Ok(self.vista());
            }
            IntencionFrontend::ComenzarViaje { .. }
            | IntencionFrontend::ContinuarPresentacion { .. }
            | IntencionFrontend::ResponderDecision { .. } => {}
        }
        let resultado = match intencion {
            IntencionFrontend::ComenzarAtaque { .. }
            | IntencionFrontend::ComenzarRescate { .. }
            | IntencionFrontend::ComenzarRecuperacion { .. }
            | IntencionFrontend::AvanzarEncuentro { .. }
            | IntencionFrontend::ElegirEncuentro { .. }
            | IntencionFrontend::CerrarEncuentro { .. }
            | IntencionFrontend::Preparar { .. } => {
                return Err(ErrorIntencion::FaseIncompatible);
            }
            IntencionFrontend::EsperarOrdenes { .. }
            | IntencionFrontend::AvanzarEspera { .. }
            | IntencionFrontend::CancelarEspera { .. }
            | IntencionFrontend::ContinuarCierre { .. }
            | IntencionFrontend::DarOrdenes { .. } => unreachable!("tratadas antes"),
            IntencionFrontend::ContinuarEvento { .. }
            | IntencionFrontend::ResponderEvento { .. }
            | IntencionFrontend::ComenzarCampamento
            | IntencionFrontend::AbandonarCampamento { .. } => {
                return Err(ErrorIntencion::FaseIncompatible);
            }
            IntencionFrontend::ComenzarViaje { destino } => {
                if ataque::cautivo(&self.mundo, self.mundo.actor_jugador())
                    || self
                        .mundo
                        .actor(self.mundo.actor_jugador())
                        .is_none_or(|a| {
                            a.caracteristicas()
                                .any(|c| matches!(c.como_str(), "incapacitado" | "muerto"))
                        })
                {
                    return Err(ErrorIntencion::FaseIncompatible);
                }
                if !matches!(self.vista, VistaSesion::Disponible(_)) {
                    return Err(ErrorIntencion::FaseIncompatible);
                }
                if compania_del_jugador(&self.mundo).is_some() {
                    return self.viajar_con_compania(destino);
                }
                self.inicio = InstanteAccion {
                    fecha: self.mundo.fecha(),
                    fraccion: self.resto,
                };
                let contexto = ContextoAccion {
                    inicio: self.inicio,
                    rumbos: &self.rumbos,
                };
                match motor_eventos::iniciar(
                    &self.mundo,
                    acciones::SolicitudAccion::Viajar {
                        actor: self.mundo_visible.jugador.id,
                        destino,
                    },
                    &contexto,
                ) {
                    Ok((ejecucion, salida)) => {
                        self.ejecucion = Some(ejecucion);
                        Ok(salida)
                    }
                    Err(e) => Err(e),
                }
            }
            IntencionFrontend::ContinuarPresentacion { fragmento } => {
                let VistaSesion::PresentandoAccion(v) = &self.vista else {
                    return Err(ErrorIntencion::FaseIncompatible);
                };
                if v.id != fragmento {
                    return Err(ErrorIntencion::FragmentoNoVigente);
                }
                let paso = self.paso.ok_or(ErrorIntencion::FaseIncompatible)?;
                let e = self
                    .ejecucion
                    .as_mut()
                    .ok_or(ErrorIntencion::FaseIncompatible)?;
                motor_eventos::avanzar(
                    &mut self.mundo,
                    e,
                    paso,
                    &ContextoAccion {
                        inicio: self.inicio,
                        rumbos: &self.rumbos,
                    },
                    self.azar.as_mut(),
                )
            }
            IntencionFrontend::ResponderDecision { decision, opcion } => {
                let VistaSesion::EsperandoDecision(d) = &self.vista else {
                    return Err(ErrorIntencion::FaseIncompatible);
                };
                if d.id != decision {
                    return Err(ErrorIntencion::DecisionNoVigente);
                }
                let i = d
                    .opciones
                    .iter()
                    .position(|o| o.id == opcion)
                    .ok_or(ErrorIntencion::OpcionNoVigente)?;
                let seleccion = *self
                    .opciones
                    .get(i)
                    .ok_or(ErrorIntencion::OpcionNoVigente)?;
                let e = self
                    .ejecucion
                    .as_mut()
                    .ok_or(ErrorIntencion::FaseIncompatible)?;
                motor_eventos::responder(
                    &mut self.mundo,
                    e,
                    RespuestaDecision {
                        paso: self.paso.ok_or(ErrorIntencion::FaseIncompatible)?,
                        opcion: seleccion,
                    },
                    &ContextoAccion {
                        inicio: self.inicio,
                        rumbos: &self.rumbos,
                    },
                    self.azar.as_mut(),
                )
            }
        };
        match resultado {
            Ok(paso) => {
                if let Err(e) = self.publicar(paso) {
                    self.fatal(CodigoFatalSesion::EstadoInconsistente, e);
                }
            }
            Err(acciones::ErrorMotor::Rechazo(r)) => {
                return Err(ErrorIntencion::AccionRechazada(r));
            }
            Err(e) => self.fatal(CodigoFatalSesion::Motor, e.to_string()),
        }
        Ok(self.vista())
    }
    pub fn consultar_ficha(
        &self,
        campamento: IdCampamento,
        elemento: crate::ExtremoRelacion,
    ) -> Result<crate::VistaFicha, crate::ErrorConsultaFicha> {
        let VistaSesion::Acampando(v) = &self.vista else {
            return Err(crate::ErrorConsultaFicha::FaseIncompatible);
        };
        if v.id != campamento {
            return Err(crate::ErrorConsultaFicha::CampamentoNoVigente);
        }
        crate::fichas::proyectar(&self.mundo, &self.contenido, elemento)
    }
    fn concluir_accion(
        &mut self,
        tiempo: desert_tiger_core::TiempoAccion,
    ) -> Result<(), FalloCierreAccion> {
        self.ordinal = self
            .ordinal
            .checked_add(1)
            .ok_or_else(|| FalloCierreAccion::Proyeccion("IDs agotados".into()))?;
        self.cierre = Some(IdCierre(self.ordinal));
        self.eventos.actividades.clear();
        let mut ctx = if let Some(espera) = &self.espera {
            let mut c = self.contexto_sesion(ClasePunto::AccionTerminada);
            c.accion = Some("esperarOrdenes");
            c.objetivo = match espera.quien {
                espera::QuienOrdena::Nadie => None,
                espera::QuienOrdena::Colectivo(id) => Some(crate::ExtremoRelacion::Colectivo(id)),
                espera::QuienOrdena::Grupo(quien) | espera::QuienOrdena::Captor(quien) => {
                    Some(crate::ExtremoRelacion::Actor(quien))
                }
            };
            c
        } else if let Some(a) = &self.ataque {
            let mut c = self.contexto_sesion(ClasePunto::AccionTerminada);
            c.accion = Some(if a.motor.botin.is_some() {
                "recuperar"
            } else if a.motor.rescate {
                "rescatar"
            } else {
                "atacar"
            });
            c.objetivo = Some(a.motor.objetivo_mundo());
            c.logrado = Some(a.logrado());
            c
        } else if let Some(e) = &self.ejecucion {
            e.contexto(ClasePunto::AccionTerminada)
        } else {
            let mut c = self.contexto_sesion(ClasePunto::AccionTerminada);
            c.accion = Some("acampar");
            c.objetivo = Some(crate::ExtremoRelacion::Lugar(c.lugar));
            c.logrado = Some(true);
            c
        };
        ctx.instante = desert_tiger_core::proyectar_tiempo(self.inicio, tiempo)
            .map_err(|e| FalloCierreAccion::Calendario(e.to_string()))?;
        // Los eventos ven el mundo con el tiempo ya pasado.
        crate::tiempo::confirmar(&mut self.mundo, &mut self.resto, tiempo)
            .map_err(FalloCierreAccion::Calendario)?;
        self.avanzar_viajes(ctx.instante);
        self.abrir_eventos(ctx, eventos_partida::Continuacion::Cerrar)
            .map_err(FalloCierreAccion::Proyeccion)
    }
    fn limpiar_accion(&mut self) {
        self.ataque = None;
        self.ejecucion = None;
        self.paso = None;
        self.opciones.clear();
        if self.espera.is_none() {
            self.acampada = None;
        }
        if let Some(camp) = self.acampada.as_mut().filter(|_| self.espera.is_some()) {
            camp.cubrir_descanso_por_espera();
        }
    }
    fn publicar_turno_npc(&mut self, resumen: Option<ResumenNpc>) -> Result<(), FalloCierreAccion> {
        self.mundo_visible = proyectar_mundo(
            &self.mundo,
            &self.mapa,
            &self.contenido,
            &self.vision,
            resumen,
        )
        .map_err(FalloCierreAccion::Proyeccion)?;
        self.vista = VistaSesion::Disponible(self.mundo_visible.clone());
        Ok(())
    }
    fn publicar_generico(&mut self, paso: PasoAccion) -> Result<(), String> {
        if let PasoAccion::Finalizada(fin) = paso {
            if let Err(e) = self.concluir_accion(fin.tiempo) {
                self.fatal(e.codigo(), e.detalle());
            }
            return Ok(());
        }
        let (registro, opciones) = match paso {
            PasoAccion::Escena(r) => (r, None),
            PasoAccion::Decision(d) => (d.escena, Some(d.opciones)),
            PasoAccion::Finalizada(_) => return Err("finalización duplicada".into()),
        };
        self.ordinal = self
            .ordinal
            .checked_add(1)
            .ok_or("contador de vistas agotado")?;
        self.paso = Some(registro.id);
        self.observar_traslados(&registro)?;
        let narrador = crate::narracion_viaje::Narrador(&self.contenido);
        let texto = narrador.redactar(&registro);
        let progreso = progreso(&registro, &narrador);
        self.mundo_visible =
            proyectar_mundo(&self.mundo, &self.mapa, &self.contenido, &self.vision, None)?;
        self.mundo_visible.lugar_jugador = registro.lugar;
        self.mundo_visible.companeros = registro
            .participantes
            .iter()
            .copied()
            .filter(|&id| id != self.mundo_visible.jugador.id)
            .map(|id| proyectar_actor(&self.contenido, id))
            .collect::<Result<_, _>>()?;
        self.mundo_visible.mostrar_expresion_grupo(texto.expresion);
        let escena = Some(match registro.tarjeta {
            ClaveTarjeta::Llegada => ClaveEscena::ViajeLlegada,
            ClaveTarjeta::PasoMontanoso | ClaveTarjeta::Navegar => ClaveEscena::ViajeMarcha,
            ClaveTarjeta::Andar | ClaveTarjeta::Caballo | ClaveTarjeta::Camello => {
                ClaveEscena::ViajeMarcha
            }
            _ => ClaveEscena::ViajeRumboIncierto,
        });
        let rol = if registro.tarjeta == ClaveTarjeta::Llegada {
            RolPresentacion::Conclusion
        } else {
            RolPresentacion::DesenlaceSituacion
        };
        self.vista = if let Some(opciones) = opciones {
            self.opciones = opciones;
            let opciones = self
                .opciones
                .iter()
                .enumerate()
                .map(|(i, &o)| {
                    let propuesta = match (&registro.contenido, o) {
                        (acciones::ContenidoEscena::Plan { propuestas }, acciones::OpcionViaje::ElegirRuta(id)) => {
                            Some(propuestas.iter().find(|p| p.id == id).ok_or("propuesta de opción ausente")?)
                        }
                        _ => None,
                    };
                    let (etiqueta, detalle, ruta) = if let Some(p) = propuesta {
                        let (etiqueta, mut detalle, respaldos) = narrador.describir_propuesta(p);
                        for tramo in p.ruta.windows(2) {if self.mundo.ofrece_pasaje(tramo[0],tramo[1]) {detalle.push_str(&format!("\nPasaje en barco: {} → {}.",narrador.lugar(tramo[0]),narrador.lugar(tramo[1])));}}
                        let mut actores=std::collections::BTreeSet::new();
                        let proponentes=p.respaldos.iter().filter(|r|actores.insert(r.actor)).map(|r|narrador.actor(r.actor)).collect();
                        let ruta = VistaRutaPropuesta {
                            proponentes,
                            lugares: self.mundo.expandir_pasajes(&p.ruta),
                            tiempo_previsto: crate::tiempo::formatear(p.previsto),
                            respaldos,
                        };
                        (etiqueta, Some(detalle), Some(ruta))
                    } else {
                        let detalle = if matches!(registro.contenido, acciones::ContenidoEscena::Plan { .. }) {
                            Some(if o == acciones::OpcionViaje::Improvisar {
                                "Te orientarás sobre la marcha, sin adoptar un itinerario conocido. No hay previsión de duración."
                            } else {
                                "Si cancelás, no partís. La deliberación habrá ocupado un día."
                            }.to_owned())
                        } else { None };
                        (crate::narracion_viaje::opcion(o).into(), detalle, None)
                    };
                    Ok(VistaOpcionDecision {
                        ruta,
                        id: IdOpcionVista(u32::try_from(i).map_err(|_| "demasiadas opciones")?),
                        texto: etiqueta,
                        detalle,
                    })
                })
                .collect::<Result<Vec<_>, String>>()?;
            VistaSesion::EsperandoDecision(VistaDecision {
                presentacion: if matches!(
                    registro.contenido,
                    acciones::ContenidoEscena::Plan { .. }
                ) {
                    PresentacionDecision::PlanificacionRutas
                } else {
                    PresentacionDecision::Vineta
                },
                id: IdDecisionVista(self.ordinal),
                titulo: texto.titulo,
                texto: texto.texto,
                escena,
                rol,
                proyecto: None,
                progreso,
                detalle: texto.detalle,
                opciones,
            })
        } else {
            self.opciones.clear();
            VistaSesion::PresentandoAccion(VistaFragmento {
                fogata_encendida: matches!(&registro.contenido, acciones::ContenidoEscena::PasoMontanoso(p) if p.momento == acciones::MomentoPaso::Campamento),
                id: IdFragmento(self.ordinal),
                titulo: texto.titulo,
                texto: texto.texto,
                escena,
                rol,
                proyecto: None,
                progreso,
                detalle: texto.detalle,
            })
        };
        Ok(())
    }
    fn observar_traslados(&mut self, registro: &RegistroEscena) -> Result<(), String> {
        for cambio in &registro.cambios {
            if let desert_tiger_core::CambioConfirmado::ActoresTrasladados {
                actores,
                origen,
                destino,
            } = cambio
                && origen != destino
                && actores.contains(&self.mundo.actor_jugador())
            {
                let coordenada = self
                    .contenido
                    .presentacion()
                    .lugar(*destino)
                    .ok_or("falta el lugar del observador")?
                    .coordenada_central()
                    .ok_or("destino del observador fuera del mapa")?;
                self.vision.observar(&self.mapa, coordenada);
            }
        }
        Ok(())
    }
    fn fatal(&mut self, codigo: CodigoFatalSesion, mensaje: String) {
        self.espera = None;
        self.cierre = None;
        self.vista = VistaSesion::Fatal(VistaFatal {
            codigo,
            mensaje: crate::contenido::sanear(&mensaje),
        });
    }
}
fn progreso(r: &RegistroEscena, n: &crate::narracion_viaje::Narrador<'_>) -> VistaProgresoViaje {
    VistaProgresoViaje {
        lugar_paisaje: crate::narracion_viaje::lugar_paisaje(r),
        lugar_confirmado: r.lugar,
        nombre_lugar_confirmado: n.lugar(r.lugar),
        siguiente_lugar: r.siguiente,
        nombre_siguiente_lugar: r.siguiente.map(|id| n.lugar(id)),
        destino_final: r.destino_final,
        nombre_destino_final: n.lugar(r.destino_final),
        duracion_transcurrida: r.total.duracion,
        tiempo_transcurrido: crate::narracion_viaje::tiempo_texto(r.total),
        fecha_proyectada: r.instante.fecha,
    }
}
impl Partida {
    pub fn nombre_actor_dialogo(&self, id: IdActor) -> String {
        self.contenido
            .presentacion()
            .actor(id)
            .map(|a| a.nombre().to_owned())
            .unwrap_or_else(|| "Actor desconocido".into())
    }
    /// Lo que se les ve puesto a los que están en pantalla en ese evento.
    pub fn equipo_en_evento(
        &self,
        grupo: &[IdActor],
        siempre: &[(IdActor, crate::EquipoPuesto)],
        v: &VistaEvento,
    ) -> Vec<(IdActor, crate::EquipoPuesto)> {
        preparacion::equipo_en_evento(&self.mundo, &self.contenido, grupo, siempre, v)
    }
    pub fn presentacion_actor(&self, id: IdActor) -> Result<VistaActor, String> {
        if self.mundo.actor(id).is_none() {
            return Err("Actor desconocido".into());
        }
        proyectar_actor(&self.contenido, id)
    }
}

fn proyectar_actor(contenido: &ContenidoValidado, id: IdActor) -> Result<VistaActor, String> {
    let actor = contenido
        .presentacion()
        .actor(id)
        .ok_or("Actor desconocido")?;
    let retrato = contenido
        .presentacion()
        .actor(id)
        .and_then(|a| a.retrato())
        .cloned()
        .unwrap_or_else(RetratoActor::provisional);
    Ok(VistaActor {
        nombre: actor.nombre().to_owned(),
        id,
        colores: actor
            .colores()
            .unwrap_or_else(|| retrato.colores_calculados()),
        voz: actor.voz(),
        retrato,
        expresion: None,
    })
}
/// La que encabeza el jugador, si va en ella y puede mandar.
fn compania_del_jugador(m: &Mundo) -> Option<IdColectivo> {
    let jugador = m.actor_jugador();
    m.compania_que_lleva(jugador).filter(|&c| {
        m.colectivo_de(jugador) == Some(c)
            && m.puede_ordenar(jugador, jugador)
            && m.actor(jugador)
                .is_some_and(|a| !a.caracteristicas().any(|c| c.como_str() == "incapacitado"))
    })
}
fn proyectar_mundo(
    m: &Mundo,
    mapa: &EstadoMapa,
    c: &ContenidoValidado,
    vision: &VisionMapa,
    resumen: Option<ResumenNpc>,
) -> Result<VistaMundo, String> {
    let jugador = proyectar_actor(c, m.actor_jugador())?;
    let muerto = m
        .actor(m.actor_jugador())
        .ok_or("jugador ausente")?
        .caracteristicas()
        .any(|c| c.como_str() == "muerto");
    let colectivo = proyectar_colectivo(m, c)?;
    // En el grupo de otro, el jugador acampa y espera órdenes, como en un
    // colectivo (diseño «fichas que valen», §3.1).
    let va_con = m.lider_de(m.actor_jugador());
    let acciones = if muerto {
        Vec::new()
    } else if let Some(c) = compania_del_jugador(m) {
        // El que encabeza una compañía decide adónde va.
        vec![
            AccionDisponible::Viajar {
                destinos: acciones::destinos_de_compania(m, c),
            },
            AccionDisponible::Acampar,
        ]
    } else if colectivo.is_some()
        || va_con.is_some()
        || ataque::cautivo(m, m.actor_jugador())
        || m.actor(m.actor_jugador())
            .is_some_and(|a| a.caracteristicas().any(|c| c.como_str() == "incapacitado"))
    {
        vec![AccionDisponible::Acampar]
    } else {
        vec![
            AccionDisponible::Viajar {
                destinos: acciones::destinos_seleccionables_jugador(m)
                    .map_err(|e| e.to_string())?,
            },
            AccionDisponible::Acampar,
            AccionDisponible::Atacar {
                objetivos: ataque::objetivos(m, c),
            },
            AccionDisponible::Rescatar {
                objetivos: ataque::objetivos_rescate(m, c),
            },
            AccionDisponible::Recuperar {
                objetivos: ataque::objetivos_objeto(m, c),
            },
        ]
    };
    let (celdas, visibilidad) = vision.proyectar(mapa);
    Ok(VistaMundo {
        colectivo,
        va_con,
        mapa: VistaMapa {
            ancho: mapa.ancho(),
            alto: mapa.alto(),
            celdas,
            visibilidad,
            tipos_declarados: mapa.tipos_declarados().cloned().collect(),
        },
        lugares: c
            .presentacion()
            .lugares()
            .iter()
            .filter(|l| l.coordenada_central().is_some())
            .map(|l| {
                Ok(VistaLugar {
                    id: l.id(),
                    nombre: l.nombre().into(),
                    nombre_abreviado: l.nombre_abreviado().into(),
                    descripcion: l.descripcion().into(),
                    arte: l.arte().cloned(),
                    simbolo: l.simbolo(),
                    coordenada_central: l.coordenada_central().ok_or("lugar fuera del mapa")?,
                    coordenadas_rotulo: l.coordenadas_rotulo().to_vec(),
                    caracteristicas: m
                        .lugar(l.id())
                        .ok_or("Lugar sin estado")?
                        .caracteristicas()
                        .map(|c| c.como_str().to_owned())
                        .collect(),
                    conectados: m
                        .lugares_conectados(l.id())
                        .ok_or("Lugar sin conexiones")?
                        .to_vec(),
                })
            })
            .collect::<Result<_, String>>()?,
        lugar_jugador: m
            .ubicacion_actor(m.actor_jugador())
            .ok_or("jugador sin Lugar")?,
        jugador,
        // Los que viajan con el jugador: su grupo, o el que encabeza el grupo
        // en el que va y el resto de sus integrantes.
        companeros: va_con
            .into_iter()
            .chain(va_con.map_or(m.grupo(), |l| m.grupo_de(l)).integrantes().iter().copied())
            .filter(|&id| id != m.actor_jugador())
            .map(|id| proyectar_actor(c, id))
            .collect::<Result<_, _>>()?,
        acciones,
        causa_indisponibilidad: if muerto {
            Some(CausaIndisponibilidad::JugadorMuerto)
        } else {
            None
        },
        resumen_npc_reciente: resumen,
        equipo_al_hablar: preparacion::equipo_al_hablar(m, c),
    })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IdEspera(u64);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IdCierre(u64);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IdContinuacionCierre(u64);
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VistaEsperaOrdenes {
    pub id: IdEspera,
    pub intervalo: u64,
    /// No espera a nadie: es el jugador el que decide.
    pub libre: bool,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VistaColectivo {
    pub id: IdColectivo,
    pub nombre: String,
    pub lugar: IdLugar,
    pub lider: Option<String>,
}
fn proyectar_colectivo(
    m: &Mundo,
    c: &ContenidoValidado,
) -> Result<Option<Box<VistaColectivo>>, String> {
    let Some(id) = m.colectivo_de(m.actor_jugador()) else {
        return Ok(None);
    };
    let colectivo = m.colectivo(id).ok_or("colectivo ausente")?;
    let p = c
        .presentacion()
        .colectivo(id)
        .ok_or("colectivo sin presentación")?;
    Ok(Some(Box::new(VistaColectivo {
        id,
        nombre: p.nombre().into(),
        lugar: colectivo.lugar(),
        lider: colectivo
            .lider()
            .and_then(|a| c.presentacion().actor(a))
            .map(|a| a.nombre().into()),
    })))
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::{EntradaFicha, ErrorConsultaFicha, ExtremoRelacion, SentidoRelacionFicha};
    use desert_tiger_core::{Caracteristica, LoteOperaciones, OperacionMundo, TiempoAccion};

    #[test]
    fn vista_ofrece_destinos_conocidos_o_vecinos_y_excluye_conocidos_aislados() {
        let c = contenido();
        let (mut mundo, mapa) = c.instanciar_estado().unwrap();
        let id = |nombre: &str| {
            c.presentacion()
                .lugares()
                .iter()
                .find(|l| l.nombre() == nombre)
                .unwrap()
                .id()
        };
        let lista = |mundo: &Mundo| {
            let vista = proyectar_mundo(mundo, &mapa, &c, &VisionMapa::nueva(&mapa), None).unwrap();
            vista
                .acciones
                .into_iter()
                .find_map(|a| match a {
                    AccionDisponible::Viajar { destinos } => Some(destinos),
                    _ => None,
                })
                .unwrap()
        };
        let inicial = lista(&mundo);
        assert!(inicial.contains(&id("Costa Ámbar"))); // vecino desconocido
        assert!(inicial.contains(&id("Shahraz de las Siete Puertas"))); // conocido por Rashak
        assert!(!inicial.contains(&id("Valle del Drâa"))); // conocido por Cazador, fuera del grupo
        assert!(!inicial.contains(&mundo.ubicacion_grupo()));
        for nombre in ["Valle del Drâa", "Río Izir", "CORDILLERA DE AZRUM"] {
            mundo
                .aplicar_lote(LoteOperaciones::uno(
                    OperacionMundo::RegistrarConocimiento {
                        actor: mundo.actor_jugador(),
                        lugar: id(nombre),
                    },
                ))
                .unwrap();
        }
        let actual = lista(&mundo);
        assert!(actual.contains(&id("Valle del Drâa")));
        assert!(!actual.contains(&id("Río Izir")));
        assert!(!actual.contains(&id("CORDILLERA DE AZRUM")));
        assert_eq!(actual.len(), inicial.len() + 1);
    }

    #[test]
    fn acampar_consulta_estado_actual_y_relaciones_sin_consumir_azar() {
        struct SinAzar;
        impl FuenteAzar for SinAzar {
            fn elegir_indice(&mut self, _: NonZeroUsize) -> Result<usize, ErrorFuenteAzar> {
                panic!("una consulta no puede consumir azar");
            }
        }
        let c = contenido();
        let mut p = Partida::con_azar(&c, Box::new(SinAzar), 0).unwrap();
        let jugador = p.mundo.actor_jugador();
        let lugar = p.mundo.ubicacion_actor(jugador).unwrap();
        p.mundo
            .aplicar_lote(
                LoteOperaciones::nuevo(vec![
                    OperacionMundo::AnadirCaracteristicaActor {
                        actor: jugador,
                        caracteristica: Caracteristica::nueva("rasgoNuevo".into()).unwrap(),
                    },
                    OperacionMundo::RegistrarConocimiento {
                        actor: jugador,
                        lugar,
                    },
                ])
                .unwrap(),
            )
            .unwrap();
        let antes = format!("{:?}", p.mundo);
        let VistaSesion::Acampando(v) = p.procesar(IntencionFrontend::ComenzarCampamento).unwrap()
        else {
            panic!()
        };
        let ficha = p
            .consultar_ficha(v.id, ExtremoRelacion::Actor(jugador))
            .unwrap();
        assert_eq!(ficha.nombre, "Ashur");
        assert!(ficha.entradas.iter().any(|e| matches!(e, EntradaFicha::Caracteristica { clave, descripcion: None, .. } if clave == "rasgoNuevo")));
        assert!(ficha.entradas.iter().any(|e| matches!(e, EntradaFicha::Relacion(r) if matches!(&r.vinculo, crate::VinculoFicha::Registrado { sentido: SentidoRelacionFicha::Saliente, .. }))));
        let cazador = IdActor::desde_posicion(2).unwrap();
        assert!(c.presentacion().actor(cazador).unwrap().retrato().is_none());
        for _ in 0..100 {
            let f = p
                .consultar_ficha(v.id, ExtremoRelacion::Actor(cazador))
                .unwrap();
            let referencia = f
                .entradas
                .iter()
                .find_map(|e| match e {
                    EntradaFicha::Relacion(r) => Some(&r.referencia),
                    _ => None,
                })
                .unwrap();
            let f = p.consultar_ficha(v.id, referencia.elemento).unwrap();
            assert!(f.entradas.iter().any(|e| matches!(e, EntradaFicha::Relacion(r) if matches!(&r.vinculo, crate::VinculoFicha::Registrado { sentido: SentidoRelacionFicha::Entrante, .. }) && r.referencia.elemento == ExtremoRelacion::Actor(cazador))));
            assert!(f.entradas.iter().any(|e| matches!(e, EntradaFicha::Relacion(r) if matches!(&r.vinculo, crate::VinculoFicha::Registrado { sentido: SentidoRelacionFicha::Simetrica, .. }))));
        }
        assert_eq!(
            p.consultar_ficha(
                v.id,
                ExtremoRelacion::Actor(IdActor::desde_posicion(999).unwrap())
            ),
            Err(ErrorConsultaFicha::ElementoInexistente)
        );
        assert_eq!(
            p.procesar(IntencionFrontend::ComenzarCampamento),
            Err(ErrorIntencion::FaseIncompatible)
        );
        assert_eq!(format!("{:?}", p.mundo), antes);
    }

    #[test]
    fn acampar_confirma_un_dia_con_resto_y_npc_una_sola_vez() {
        use std::{cell::Cell, rc::Rc};
        struct Contado(Rc<Cell<usize>>);
        impl FuenteAzar for Contado {
            fn elegir_indice(&mut self, n: NonZeroUsize) -> Result<usize, ErrorFuenteAzar> {
                self.0.set(self.0.get() + 1);
                Ok(match n.get() {
                    20 => 19,
                    9 => 8,
                    _ => 0,
                })
            }
        }
        let cuenta = Rc::new(Cell::new(0));
        let mut p = Partida::con_azar(&contenido(), Box::new(Contado(cuenta.clone())), 0).unwrap();
        p.resto = FraccionDia::nueva(300_000_000).unwrap();
        let fecha = p.mundo.fecha();
        let lugar = p.mundo.ubicacion_actor(p.mundo.actor_jugador());
        let VistaSesion::Acampando(v) = p.procesar(IntencionFrontend::ComenzarCampamento).unwrap()
        else {
            panic!()
        };
        assert_eq!(cuenta.get(), 0);
        assert!(matches!(
            p.procesar(IntencionFrontend::AbandonarCampamento { campamento: v.id })
                .unwrap(),
            VistaSesion::Disponible(_)
        ));
        let fin = desert_tiger_core::proyectar_tiempo(
            InstanteAccion {
                fecha,
                fraccion: FraccionDia::CERO,
            },
            TiempoAccion {
                duracion: Duracion::desde_dias(1),
                fraccion: FraccionDia::CERO,
            },
        )
        .unwrap();
        assert_eq!(p.mundo.fecha(), fin.fecha);
        assert_eq!(p.resto.partes(), 300_000_000);
        assert_eq!(p.mundo.ubicacion_actor(p.mundo.actor_jugador()), lugar);
        assert!(
            cuenta.get() > 0,
            "la política NPC debe actuar al cambiar de mes"
        );
        let llamadas = cuenta.get();
        assert_eq!(
            p.procesar(IntencionFrontend::AbandonarCampamento { campamento: v.id }),
            Err(ErrorIntencion::FaseIncompatible)
        );
        let VistaSesion::Acampando(nuevo) =
            p.procesar(IntencionFrontend::ComenzarCampamento).unwrap()
        else {
            panic!()
        };
        assert_ne!(nuevo.id, v.id);
        assert_eq!(
            p.procesar(IntencionFrontend::AbandonarCampamento { campamento: v.id }),
            Err(ErrorIntencion::CampamentoNoVigente)
        );
        assert_eq!(
            p.consultar_ficha(v.id, ExtremoRelacion::Actor(p.mundo.actor_jugador())),
            Err(ErrorConsultaFicha::CampamentoNoVigente)
        );
        assert_eq!(cuenta.get(), llamadas);
        assert_eq!(p.mundo.fecha(), fin.fecha);
    }

    #[test]
    fn acampar_rechaza_muerto_y_calendario_no_desborda_parcialmente() {
        let mut p = Partida::con_azar(&contenido(), Box::new(AzarFavorable), 0).unwrap();
        let fecha = p.mundo.fecha();
        let limite = Fecha::nueva(9999, desert_tiger_core::Mes::Diciembre, 31).unwrap();
        let meses = (9999 - u32::from(fecha.anio())) * 12 + 11;
        p.mundo.avanzar_fecha(Duracion::desde_meses(meses)).unwrap();
        p.resto = FraccionDia::nueva(123).unwrap();
        let VistaSesion::Acampando(v) = p.procesar(IntencionFrontend::ComenzarCampamento).unwrap()
        else {
            panic!()
        };
        assert!(matches!(
            p.procesar(IntencionFrontend::AbandonarCampamento { campamento: v.id })
                .unwrap(),
            VistaSesion::Fatal(VistaFatal {
                codigo: CodigoFatalSesion::Calendario,
                ..
            })
        ));
        assert_eq!(p.mundo.fecha(), limite);
        assert_eq!(p.resto.partes(), 123);
        let mut p = Partida::con_azar(&contenido(), Box::new(AzarFavorable), 0).unwrap();
        p.mundo
            .aplicar_lote(
                LoteOperaciones::nuevo(vec![OperacionMundo::AnadirCaracteristicaActor {
                    actor: p.mundo.actor_jugador(),
                    caracteristica: Caracteristica::nueva("muerto".into()).unwrap(),
                }])
                .unwrap(),
            )
            .unwrap();
        assert_eq!(
            p.procesar(IntencionFrontend::ComenzarCampamento),
            Err(ErrorIntencion::AcampadaRechazada(
                acciones::ErrorAcampada::ActorMuerto
            ))
        );
    }

    #[test]
    fn campamento_sin_companeros_admite_ficha_vacia_y_cierre() {
        let c = contenido();
        let mut p = Partida::con_azar(&c, Box::new(AzarFavorable), 0).unwrap();
        let lugar = p.mundo.ubicacion_actor(p.mundo.actor_jugador()).unwrap();
        let operaciones = p
            .mundo
            .grupo()
            .integrantes()
            .iter()
            .map(|&actor| OperacionMundo::SepararCompanero { actor, lugar })
            .collect();
        p.mundo
            .aplicar_lote(LoteOperaciones::nuevo(operaciones).unwrap())
            .unwrap();
        let VistaSesion::Acampando(v) = p.procesar(IntencionFrontend::ComenzarCampamento).unwrap()
        else {
            panic!()
        };
        assert_eq!(v.integrantes.len(), 1);
        assert_eq!(v.integrantes[0].actor, p.mundo.actor_jugador());
        assert!(
            p.consultar_ficha(
                v.id,
                ExtremoRelacion::Actor(IdActor::desde_posicion(4).unwrap())
            )
            .unwrap()
            .entradas
            .is_empty()
        );
        assert!(matches!(
            p.procesar(IntencionFrontend::AbandonarCampamento { campamento: v.id })
                .unwrap(),
            VistaSesion::Disponible(_)
        ));
        assert!(
            p.mundo_visible()
                .acciones
                .iter()
                .any(|a| matches!(a, AccionDisponible::Acampar))
        );
    }
    struct AzarFavorable;
    impl FuenteAzar for AzarFavorable {
        fn elegir_indice(&mut self, n: NonZeroUsize) -> Result<usize, ErrorFuenteAzar> {
            // Pruebas máximas, materialización sin desperdicio y buena búsqueda.
            Ok(match n.get() {
                20 => 19,
                9 => 8,
                _ => 0,
            })
        }
    }

    #[test]
    fn vision_observa_traslados_confirmados_en_orden_y_no_los_npc() {
        let c = contenido();
        let mut p = Partida::con_azar(&c, Box::new(AzarFavorable), 0).unwrap();
        let jugador = p.mundo.actor_jugador();
        let origen = p.mundo.ubicacion_grupo();
        let oeste = c.claves().lugar_por_clave("mar_de_poniente").unwrap();
        let este = c.claves().lugar_por_clave("mar_de_levante").unwrap();
        // El viaje real solo provee una escena; los traslados se fabrican.
        let vecino = c.claves().lugar_por_clave("costa_ambar").unwrap();
        let contexto = ContextoAccion {
            inicio: p.inicio,
            rumbos: &p.rumbos,
        };
        let inicio = acciones::iniciar(
            &mut p.mundo,
            acciones::SolicitudAccion::Viajar {
                actor: jugador,
                destino: vecino,
            },
            &contexto,
            p.azar.as_mut(),
        )
        .unwrap();
        let mut r = match inicio.paso {
            PasoAccion::Escena(r) => r,
            PasoAccion::Decision(d) => d.escena,
            _ => panic!(),
        };
        r.cambios.clear();
        let antes = p.vision.proyectar(&p.mapa);
        p.observar_traslados(&r).unwrap();
        assert_eq!(p.vision.proyectar(&p.mapa), antes);
        let npc = p.mundo.grupo().integrantes()[0];
        r.cambios
            .push(desert_tiger_core::CambioConfirmado::ActoresTrasladados {
                actores: vec![npc],
                origen,
                destino: este,
            });
        p.observar_traslados(&r).unwrap();
        assert_eq!(p.vision.proyectar(&p.mapa), antes);
        for destino in [oeste, este] {
            r.cambios
                .push(desert_tiger_core::CambioConfirmado::ActoresTrasladados {
                    actores: vec![jugador],
                    origen,
                    destino,
                });
        }
        p.observar_traslados(&r).unwrap();
        let vision = p.vision.proyectar(&p.mapa).1;
        let indice = |id| {
            let c = c
                .presentacion()
                .lugar(id)
                .unwrap()
                .coordenada_central()
                .unwrap();
            c.y * p.mapa.ancho() + c.x
        };
        assert_eq!(vision[indice(oeste)], VisibilidadTile::Recordado);
        assert_eq!(vision[indice(este)], VisibilidadTile::Visible);
        // La consulta pública se limita a proyectar/copiar el estado.
        let publico = p.vista();
        assert_eq!(p.vista(), publico);
        assert_eq!(p.vision.proyectar(&p.mapa).1, vision);
    }
    /// Contenido oficial con la partida clásica, sin la apertura de campaña.
    fn contenido() -> ContenidoValidado {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NUMERO: AtomicUsize = AtomicUsize::new(0);
        let raiz = std::env::temp_dir().join(format!(
            "desert-tiger-sesion-{}-{}",
            std::process::id(),
            NUMERO.fetch_add(1, Ordering::Relaxed)
        ));
        super::eventos_pruebas::preparar_contenido_clasico(&raiz);
        let contenido = crate::cargar_contenido(&raiz).unwrap();
        let _ = std::fs::remove_dir_all(&raiz);
        contenido
    }

    struct ContenidoDescriptivo(std::path::PathBuf);

    impl ContenidoDescriptivo {
        fn nuevo() -> Self {
            use std::sync::atomic::{AtomicUsize, Ordering};
            static NUMERO: AtomicUsize = AtomicUsize::new(0);
            let raiz = std::env::temp_dir().join(format!(
                "desert-tiger-llegadas-{}-{}",
                std::process::id(),
                NUMERO.fetch_add(1, Ordering::Relaxed)
            ));
            super::eventos_pruebas::preparar_contenido_clasico(&raiz);
            for entrada in std::fs::read_dir(raiz.join("places")).unwrap() {
                let ruta = entrada.unwrap().path();
                let clave = ruta.file_stem().unwrap().to_str().unwrap();
                // Solo la Hamada Roja conserva arte: se quita el arte oficial.
                let mut dentro_del_arte = false;
                let texto = std::fs::read_to_string(&ruta)
                    .unwrap()
                    .lines()
                    .filter(|l| {
                        if l.starts_with("    arte: Some((") {
                            dentro_del_arte = true;
                        }
                        let conservar = !dentro_del_arte;
                        if dentro_del_arte && *l == "    ))," {
                            dentro_del_arte = false;
                        }
                        conservar
                    })
                    .map(|l| format!("{l}\n"))
                    .collect::<String>();
                let descripcion = if texto
                    .lines()
                    .any(|l| l.trim_start().starts_with("descripcion:"))
                {
                    String::new()
                } else {
                    format!("    descripcion: \"Ves el paisaje de {clave}.\",\n")
                };
                let arte = if clave == "zona_arida" {
                    "arte: Some((base: (arte: \"^.^\", estilos: None))),\n"
                } else {
                    ""
                };
                std::fs::write(
                    &ruta,
                    texto.replacen("(\n", &format!("(\n{descripcion}    {arte}"), 1),
                )
                .unwrap();
            }
            Self(raiz)
        }

        fn cargar(&self) -> ContenidoValidado {
            crate::cargar_contenido(&self.0).unwrap()
        }
    }

    impl Drop for ContenidoDescriptivo {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn descripcion_y_arte_del_lugar_se_proyectan_sin_modificar_el_mundo() {
        let fixture = ContenidoDescriptivo::nuevo();
        let c = fixture.cargar();
        let p = Partida::con_azar(&c, Box::new(AzarFavorable), 0).unwrap();
        let zona = c.claves().lugar_por_clave("zona_arida").unwrap();
        let vista = p.mundo_visible();
        let lugar = vista.lugares.iter().find(|l| l.id == zona).unwrap();
        assert_eq!(lugar.descripcion, "Ves el paisaje de zona_arida.");
        let arte = lugar.arte.as_ref().unwrap();
        assert_eq!((arte.ancho(), arte.alto()), (3, 1));
        assert_eq!(
            arte.celdas().iter().map(|c| c.glifo).collect::<String>(),
            "^.^"
        );
        let otro = vista.lugares.iter().find(|l| l.id != zona).unwrap();
        assert!(otro.arte.is_none());
        assert_eq!(p.vista(), p.vista());
    }

    fn recorrer_con_descripciones(p: &mut Partida, destino: IdLugar) -> Vec<String> {
        let mut vista = p
            .procesar(IntencionFrontend::ComenzarViaje { destino })
            .unwrap();
        let mut descripciones = Vec::new();
        let mut vio_desplazamiento = false;
        let mut explorado = vec![false; p.mapa.celdas().len()];
        for _ in 0..500 {
            assert_eq!(p.vista(), vista, "releer la vista conserva su narración");
            let mapa = p.mundo_visible().mapa;
            for (antes, estado) in explorado.iter_mut().zip(&mapa.visibilidad) {
                assert!(
                    !*antes || *estado != VisibilidadTile::Desconocido,
                    "la memoria se conserva durante el viaje y su cierre"
                );
                *antes |= *estado != VisibilidadTile::Desconocido;
            }
            let centro = p
                .contenido
                .presentacion()
                .lugar(p.mundo.ubicacion_grupo())
                .unwrap()
                .coordenada_central()
                .unwrap();
            assert_eq!(mapa.visibilidad_en(centro), VisibilidadTile::Visible);
            let (texto, detalle, progreso, escena) = match &vista {
                VistaSesion::PresentandoAccion(v) => (&v.texto, &v.detalle, &v.progreso, v.escena),
                VistaSesion::EsperandoDecision(v) => (&v.texto, &v.detalle, &v.progreso, v.escena),
                VistaSesion::Disponible(_) => {
                    assert!(vio_desplazamiento);
                    return descripciones;
                }
                otra => panic!("vista inesperada: {otra:?}"),
            };
            let paisaje = p
                .contenido
                .presentacion()
                .lugar(progreso.lugar_paisaje)
                .unwrap();
            if texto.contains("Partís de ") {
                vio_desplazamiento = true;
                assert_ne!(
                    progreso.lugar_paisaje, progreso.lugar_confirmado,
                    "el paisaje del inicio del tramo es independiente de la posición ya confirmada"
                );
                assert!(texto.starts_with(paisaje.descripcion()));
            } else {
                assert_eq!(progreso.lugar_paisaje, progreso.lugar_confirmado);
            }
            if escena == Some(ClaveEscena::ViajeLlegada) {
                assert_eq!(progreso.lugar_paisaje, destino);
            }
            for descripcion in texto
                .lines()
                .filter(|l| l.starts_with("Ves el paisaje de "))
            {
                assert!(detalle.iter().any(|d| d.contains(descripcion)));
                descripciones.push(descripcion.to_owned());
            }
            vista = match vista {
                VistaSesion::PresentandoAccion(v) => p
                    .procesar(IntencionFrontend::ContinuarPresentacion { fragmento: v.id })
                    .unwrap(),
                VistaSesion::EsperandoDecision(v) => p
                    .procesar(IntencionFrontend::ResponderDecision {
                        decision: v.id,
                        opcion: v.opciones[0].id,
                    })
                    .unwrap(),
                _ => unreachable!(),
            };
        }
        panic!("el viaje no terminó");
    }

    #[test]
    fn viaje_describe_el_paisaje_al_partir_y_al_llegar() {
        let fixture = ContenidoDescriptivo::nuevo();
        let c = fixture.cargar();
        let destino = c.claves().lugar_por_clave("valle_fertil").unwrap();
        let origen = c.claves().lugar_por_clave("zona_arida").unwrap();
        let mut p = Partida::con_azar(&c, Box::new(AzarFavorable), 0).unwrap();
        let primera = recorrer_con_descripciones(&mut p, destino);
        assert!(
            primera.len() > 1,
            "se describen también lugares intermedios"
        );
        assert!(primera.contains(&"Ves el paisaje de valle_fertil.".to_owned()));
        assert!(primera.contains(&"Ves el paisaje de zona_arida.".to_owned()));
        let segunda = recorrer_con_descripciones(&mut p, origen);
        assert!(segunda.contains(&"Ves el paisaje de zona_arida.".to_owned()));
        assert!(
            primera.iter().any(|d| segunda.contains(d)),
            "el otro viaje vuelve a describir lugares"
        );
    }

    #[test]
    fn mapa_de_desarrollo_muestra_terreno_actual_sin_cambiar_memoria() {
        let c = contenido();
        let mut p = Partida::con_azar(&c, Box::new(AzarFavorable), 0).unwrap();
        let origen = CoordenadaMapa { x: 0, y: 0 };
        p.vision.observar(&p.mapa, origen);
        p.vision.observar(
            &p.mapa,
            CoordenadaMapa {
                x: p.mapa.ancho() - 1,
                y: p.mapa.alto() - 1,
            },
        );
        let nuevo = p
            .mapa
            .tipos_declarados()
            .find(|t| **t != p.mapa.celdas()[0])
            .unwrap()
            .clone();
        p.mapa.cambiar_tipo(origen, nuevo.clone()).unwrap();
        let antes = p.vision.proyectar(&p.mapa);
        let completo = p.mapa_completo_para_desarrollo();
        assert_eq!(completo.celdas[0], nuevo);
        assert!(
            completo
                .visibilidad
                .iter()
                .all(|v| *v == VisibilidadTile::Visible)
        );
        assert_eq!(p.vision.proyectar(&p.mapa), antes);
        assert_eq!(antes.1[0], VisibilidadTile::Recordado);
    }

    #[test]
    fn expresiones_de_vineta_llegan_al_grupo_y_se_limpian_al_final() {
        let c = contenido();
        let mut p = Partida::con_azar(&c, Box::new(AzarFavorable), 0).unwrap();
        let mut vista = p.mundo_visible();
        let antes = p.mundo_visible();
        vista.mostrar_expresion_grupo(Some("angry"));
        assert!(
            std::iter::once(&vista.jugador)
                .chain(&vista.companeros)
                .all(|a| a.expresion.as_deref() == Some("angry"))
        );
        assert_eq!(p.mundo_visible(), antes);
        let AccionDisponible::Viajar { destinos } = &antes.acciones[0] else {
            panic!("se esperaba Viajar")
        };
        let destino = destinos[0];
        let mut v = p
            .procesar(IntencionFrontend::ComenzarViaje { destino })
            .unwrap();
        let mut vio_happy = false;
        for _ in 0..500 {
            let mundo = p.mundo_visible();
            let expresion = mundo.jugador.expresion.as_deref();
            assert!(
                mundo
                    .companeros
                    .iter()
                    .all(|a| a.expresion.as_deref() == expresion)
            );
            vio_happy |= expresion == Some("happy");
            v = match v {
                VistaSesion::PresentandoAccion(r) => p
                    .procesar(IntencionFrontend::ContinuarPresentacion { fragmento: r.id })
                    .unwrap(),
                VistaSesion::EsperandoDecision(d) => p
                    .procesar(IntencionFrontend::ResponderDecision {
                        decision: d.id,
                        opcion: d.opciones[0].id,
                    })
                    .unwrap(),
                VistaSesion::Disponible(_) => {
                    assert_eq!(expresion, None);
                    assert!(vio_happy);
                    return;
                }
                VistaSesion::PresentandoEvento(_) | VistaSesion::EsperandoDecisionEvento(_) => {
                    panic!("evento inesperado sin catálogo")
                }
                VistaSesion::ProcesandoCierre { token } => p
                    .procesar(IntencionFrontend::ContinuarCierre { token })
                    .unwrap(),
                VistaSesion::EsperandoOrdenes(_) => panic!("espera inesperada"),
                VistaSesion::Acampando(_) | VistaSesion::Encuentro(_) => {
                    panic!("vista inesperada durante Viajar")
                }
                VistaSesion::ResultadosCombates(_) | VistaSesion::Fin(_) | VistaSesion::Preparacion(_) => {
                    panic!("resultados inesperados")
                }
                VistaSesion::Fatal(f) => panic!("{}", f.mensaje),
            };
        }
        panic!("el viaje no terminó");
    }
    #[test]
    fn todos_los_destinos_terminan_y_no_hay_desfase() {
        let c = contenido();
        let inicial = Partida::nueva(&c, ConfiguracionPartida { semilla: Some(1) }).unwrap();
        let VistaSesion::Disponible(v) = inicial.vista() else {
            panic!()
        };
        let AccionDisponible::Viajar { destinos } = &v.acciones[0] else {
            panic!("se esperaba Viajar")
        };
        let mut llegadas = 0;
        for &destino in destinos {
            let antes = llegadas;
            for semilla in 0..8 {
                let mut p = Partida::nueva(
                    &c,
                    ConfiguracionPartida {
                        semilla: Some(semilla),
                    },
                )
                .unwrap();
                let inicio = p.mundo.fecha();
                let mut vista = p
                    .procesar(IntencionFrontend::ComenzarViaje { destino })
                    .unwrap();
                let mut ultimo = None;
                for _ in 0..500 {
                    vista = match vista {
                        VistaSesion::PresentandoAccion(r) => {
                            ultimo = Some(r.progreso.fecha_proyectada);
                            let id = r.id;
                            let v = p
                                .procesar(IntencionFrontend::ContinuarPresentacion {
                                    fragmento: id,
                                })
                                .unwrap();
                            assert!(
                                p.procesar(IntencionFrontend::ContinuarPresentacion {
                                    fragmento: id
                                })
                                .is_err()
                            );
                            v
                        }
                        VistaSesion::EsperandoDecision(d) => p
                            .procesar(IntencionFrontend::ResponderDecision {
                                decision: d.id,
                                opcion: d.opciones[0].id,
                            })
                            .unwrap(),
                        VistaSesion::Disponible(ref v) => {
                            if v.lugar_jugador == destino {
                                llegadas += 1;
                            }
                            if let Some(fecha) = ultimo {
                                assert_eq!(p.mundo.fecha(), fecha);
                            }
                            assert!(p.mundo.fecha() >= inicio);
                            break;
                        }
                        VistaSesion::PresentandoEvento(_)
                        | VistaSesion::EsperandoDecisionEvento(_) => {
                            panic!("evento inesperado sin catálogo")
                        }
                        VistaSesion::ProcesandoCierre { token } => p
                            .procesar(IntencionFrontend::ContinuarCierre { token })
                            .unwrap(),
                        VistaSesion::EsperandoOrdenes(_) => panic!("espera inesperada"),
                        VistaSesion::Acampando(_) | VistaSesion::Encuentro(_) => {
                            panic!("vista inesperada durante Viajar")
                        }
                        VistaSesion::ResultadosCombates(_) | VistaSesion::Fin(_) | VistaSesion::Preparacion(_) => {
                    panic!("resultados inesperados")
                }
                        VistaSesion::Fatal(f) => {
                            panic!("destino {destino:?}, semilla {semilla}: {}", f.mensaje)
                        }
                    };
                }
                assert!(matches!(vista, VistaSesion::Disponible(_)), "no termina");
            }
            // Se comprueba además la alcanzabilidad sin incidentes. Las semillas
            // ordinarias pueden terminar válidamente sin alcanzar el destino.
            let mut p = Partida::con_azar(&c, Box::new(AzarFavorable), 0).unwrap();
            let mut v = p
                .procesar(IntencionFrontend::ComenzarViaje { destino })
                .unwrap();
            for _ in 0..500 {
                v = match v {
                    VistaSesion::PresentandoAccion(r) => p
                        .procesar(IntencionFrontend::ContinuarPresentacion { fragmento: r.id })
                        .unwrap(),
                    VistaSesion::EsperandoDecision(d) => p
                        .procesar(IntencionFrontend::ResponderDecision {
                            decision: d.id,
                            opcion: d.opciones[0].id,
                        })
                        .unwrap(),
                    VistaSesion::Disponible(ref m) => {
                        assert_eq!(
                            m.lugar_jugador, destino,
                            "destino inaccesible incluso sin incidentes: {destino:?}"
                        );
                        llegadas += 1;
                        break;
                    }
                    VistaSesion::PresentandoEvento(_) | VistaSesion::EsperandoDecisionEvento(_) => {
                        panic!("evento inesperado sin catálogo")
                    }
                    VistaSesion::ProcesandoCierre { token } => p
                        .procesar(IntencionFrontend::ContinuarCierre { token })
                        .unwrap(),
                    VistaSesion::EsperandoOrdenes(_) => panic!("espera inesperada"),
                    VistaSesion::Acampando(_) | VistaSesion::Encuentro(_) => {
                        panic!("vista inesperada durante Viajar")
                    }
                    VistaSesion::ResultadosCombates(_) | VistaSesion::Fin(_) | VistaSesion::Preparacion(_) => {
                    panic!("resultados inesperados")
                }
                    VistaSesion::Fatal(f) => panic!("{}", f.mensaje),
                };
            }
            assert!(matches!(v, VistaSesion::Disponible(_)));
            assert!(llegadas > antes);
        }
        assert!(llegadas > 0);
    }
    #[test]
    fn las_vistas_no_revelan_prevision_antes_del_plan() {
        let c = contenido();
        let p = Partida::nueva(&c, ConfiguracionPartida { semilla: Some(2) }).unwrap();
        assert!(matches!(p.vista(), VistaSesion::Disponible(_)));
    }
}
