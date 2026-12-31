use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt::{self, Display, Formatter};

use crate::{Duracion, ErrorCalendario, Fecha};

pub const MAX_BYTES_CARACTERISTICA: usize = 64;
pub const MAX_BYTES_CLAVE_VARIABLE_GLOBAL: usize = 64;

macro_rules! identificador {
    ($nombre:ident) => {
        #[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
        pub struct $nombre(u32);

        impl $nombre {
            pub fn desde_posicion(posicion: usize) -> Result<Self, ErrorIdentificador> {
                u32::try_from(posicion)
                    .map(Self)
                    .map_err(|_| ErrorIdentificador::PosicionFueraDeRango { posicion })
            }
        }
    };
}

identificador!(IdActor);
identificador!(IdObjeto);
impl IdObjeto {
    pub fn indice(self) -> Option<usize> {
        usize::try_from(self.0).ok()
    }
}
identificador!(IdLugar);
identificador!(IdMapa);
identificador!(IdConcepto);
identificador!(IdEvento);
identificador!(IdNombreEvento);
identificador!(IdColectivo);
impl IdColectivo {
    pub fn indice(self) -> Option<usize> {
        usize::try_from(self.0).ok()
    }
}
#[path = "colectivos.rs"]
mod colectivos;
#[path = "eventos_mundo.rs"]
mod eventos_mundo;
pub use eventos_mundo::{EventoMundo, FinEvento};
#[path = "viajes.rs"]
mod viajes;
pub use viajes::{EtapaViaje, PasoViaje, Viaje};
#[path = "asedios.rs"]
mod asedios;
pub use asedios::{Asedio, FinAsedio, cambiar_de_manos};
#[path = "ordenes.rs"]
mod ordenes;
pub use ordenes::{Encargo, Orden, PasoOrden};
pub use colectivos::{ActorColectivo, ColectivoInicial};
identificador!(IdRelacion);

impl IdActor {
    pub fn indice(self) -> Option<usize> {
        usize::try_from(self.0).ok()
    }
}

impl IdLugar {
    pub fn indice(self) -> Option<usize> {
        usize::try_from(self.0).ok()
    }
}

impl IdConcepto {
    pub fn indice(self) -> Option<usize> {
        usize::try_from(self.0).ok()
    }
}

impl IdRelacion {
    fn indice(self) -> Option<usize> {
        usize::try_from(self.0).ok()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ErrorIdentificador {
    PosicionFueraDeRango { posicion: usize },
}

impl Display for ErrorIdentificador {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::PosicionFueraDeRango { posicion } => {
                write!(formatter, "posición fuera del rango de u32: {posicion}")
            }
        }
    }
}

impl Error for ErrorIdentificador {}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Caracteristica(String);

impl Caracteristica {
    pub fn nueva(valor: String) -> Result<Self, ErrorCaracteristica> {
        if valor.len() > MAX_BYTES_CARACTERISTICA {
            return Err(ErrorCaracteristica::DemasiadoLarga {
                longitud_bytes: valor.len(),
                maximo_bytes: MAX_BYTES_CARACTERISTICA,
            });
        }
        if !es_lower_camel_case(&valor) {
            return Err(ErrorCaracteristica::SintaxisInvalida);
        }
        Ok(Self(valor))
    }

    pub fn como_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ErrorCaracteristica {
    SintaxisInvalida,
    DemasiadoLarga {
        longitud_bytes: usize,
        maximo_bytes: usize,
    },
}

impl Display for ErrorCaracteristica {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::SintaxisInvalida => formatter.write_str("sintaxis de Característica inválida"),
            Self::DemasiadoLarga {
                longitud_bytes,
                maximo_bytes,
            } => write!(
                formatter,
                "Característica demasiado larga: {longitud_bytes} bytes; máximo {maximo_bytes}"
            ),
        }
    }
}

impl Error for ErrorCaracteristica {}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ClaveVariableGlobal(String);

impl ClaveVariableGlobal {
    pub fn nueva(valor: String) -> Result<Self, ErrorClaveVariableGlobal> {
        if valor.len() > MAX_BYTES_CLAVE_VARIABLE_GLOBAL {
            return Err(ErrorClaveVariableGlobal::DemasiadoLarga {
                longitud_bytes: valor.len(),
                maximo_bytes: MAX_BYTES_CLAVE_VARIABLE_GLOBAL,
            });
        }
        if !es_lower_camel_case(&valor) {
            return Err(ErrorClaveVariableGlobal::SintaxisInvalida);
        }
        Ok(Self(valor))
    }

    pub fn como_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TipoVariableGlobal {
    Booleana,
    Entera,
    Texto,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ValorVariableGlobal {
    Booleana(bool),
    Entera(i64),
    Texto(String),
}

impl ValorVariableGlobal {
    pub fn tipo(&self) -> TipoVariableGlobal {
        match self {
            Self::Booleana(_) => TipoVariableGlobal::Booleana,
            Self::Entera(_) => TipoVariableGlobal::Entera,
            Self::Texto(_) => TipoVariableGlobal::Texto,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VariableGlobalInicial {
    pub clave: ClaveVariableGlobal,
    pub valor: ValorVariableGlobal,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ErrorClaveVariableGlobal {
    SintaxisInvalida,
    DemasiadoLarga {
        longitud_bytes: usize,
        maximo_bytes: usize,
    },
}

impl Display for ErrorClaveVariableGlobal {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::SintaxisInvalida => formatter.write_str("sintaxis de clave global inválida"),
            Self::DemasiadoLarga {
                longitud_bytes,
                maximo_bytes,
            } => write!(
                formatter,
                "clave global demasiado larga: {longitud_bytes} bytes; máximo {maximo_bytes}"
            ),
        }
    }
}

impl Error for ErrorClaveVariableGlobal {}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ErrorConsultaVariableGlobal {
    Inexistente {
        clave: ClaveVariableGlobal,
    },
    TipoIncompatible {
        clave: ClaveVariableGlobal,
        esperado: TipoVariableGlobal,
        encontrado: TipoVariableGlobal,
    },
}

impl Display for ErrorConsultaVariableGlobal {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Inexistente { clave } => {
                write!(
                    formatter,
                    "variable global inexistente: {}",
                    clave.como_str()
                )
            }
            Self::TipoIncompatible {
                clave,
                esperado,
                encontrado,
            } => write!(
                formatter,
                "tipo incompatible para {}: se esperaba {esperado:?} y se encontró {encontrado:?}",
                clave.como_str()
            ),
        }
    }
}

impl Error for ErrorConsultaVariableGlobal {}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LugarInicial {
    pub id: IdLugar,
    pub caracteristicas: Vec<Caracteristica>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ActorInicial {
    pub id: IdActor,
    pub ubicacion: UbicacionActor,
    pub caracteristicas: Vec<Caracteristica>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UbicacionActor {
    EnLugar(IdLugar),
    EnColectivo(IdColectivo),
    FueraDelEscenario,
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Progenitores {
    pub padre: Option<IdActor>,
    pub madre: Option<IdActor>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HermanoDerivado {
    pub actor: IdActor,
    pub progenitores_compartidos: Vec<IdActor>,
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum ExtremoRelacion {
    Objeto(IdObjeto),
    Concepto(IdConcepto),
    Colectivo(IdColectivo),
    Actor(IdActor),
    Lugar(IdLugar),
    /// Un evento en el mundo: algo que ocurre y dura.
    Evento(IdEvento),
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum TipoRelacion {
    GuardadoEn,
    /// Donde está encerrado un prisionero. Ocupa el lugar de `GuardadoEn`
    /// mientras está preso; si se lo lleva alguien, es `LlevadoPor`.
    ApresadoEn,
    LlevadoPor,
    Desea,
    Debe,
    Necesita,
    EsLlamadoA,
    Gobierna,
    EnemigoDe,
    PactoCon,
    /// Se quieren bien: vale igual para los dos.
    AmigoDe,
    PrisioneroDe,
    LiberadoDe,
    SalvadoPor,
    TratosCon,
    ComerciaCon,
    Sirviente,
    /// Lo protege: un guardia de su señor.
    GuardiaDe,
    /// El objeto es de ese actor: su dueño (plan 068, la fortuna del jefe).
    PerteneceA,
    EsclavoDe,
    Padre,
    Madre,
    MatadoPor,
    HeridoPor,
    /// Un lugar o un objeto, y quien le prendió fuego.
    IncendiadoPor,
    /// Le tiene miedo.
    LeTemeA,
    /// De un Actor a otro: si el otro muere siendo el jugador, la partida puede
    /// seguir con este. La pone a mano quien escribe el contenido; provisoria.
    SigueLaHistoriaDe,
    Conectado,
    Abarca,
    OrigenDe,
    AfluenteDe,
    Bloquea,
    Vende,
    Conoce,
    /// Se criaron juntos: el chico que la casa crió con su hijo (contrato
    /// 24, §3).
    HermanoDeLeche,
    /// Le prometió ayuda, por su propio interés.
    AyudaInteresada,
    /// No confía en él.
    DesconfiaDe,
    /// Peleó en ese evento en el mundo.
    LuchoEn,
    /// Dónde ocurre un evento en el mundo.
    OcurreEn,
    /// Un evento en el mundo dentro de otro: el sitio, de la guerra.
    ParteDe,
    /// Quién ordenó, quién lleva y quién defiende un asedio.
    OrdenadoPor,
    ConducidoPor,
    DefendidoPor,
}

impl TipoRelacion {
    /// Cada tipo con su nombre, como se escribe en el contenido.
    pub const NOMBRES: [(&'static str, TipoRelacion); 43] = [
        ("GuardadoEn", Self::GuardadoEn),
        ("ApresadoEn", Self::ApresadoEn),
        ("LlevadoPor", Self::LlevadoPor),
        ("Desea", Self::Desea),
        ("Debe", Self::Debe),
        ("Necesita", Self::Necesita),
        ("EsLlamadoA", Self::EsLlamadoA),
        ("Gobierna", Self::Gobierna),
        ("EnemigoDe", Self::EnemigoDe),
        ("PactoCon", Self::PactoCon),
        ("AmigoDe", Self::AmigoDe),
        ("PrisioneroDe", Self::PrisioneroDe),
        ("LiberadoDe", Self::LiberadoDe),
        ("SalvadoPor", Self::SalvadoPor),
        ("TratosCon", Self::TratosCon),
        ("ComerciaCon", Self::ComerciaCon),
        ("Sirviente", Self::Sirviente),
        ("GuardiaDe", Self::GuardiaDe),
        ("PerteneceA", Self::PerteneceA),
        ("EsclavoDe", Self::EsclavoDe),
        ("Padre", Self::Padre),
        ("Madre", Self::Madre),
        ("MatadoPor", Self::MatadoPor),
        ("HeridoPor", Self::HeridoPor),
        ("IncendiadoPor", Self::IncendiadoPor),
        ("LeTemeA", Self::LeTemeA),
        ("SigueLaHistoriaDe", Self::SigueLaHistoriaDe),
        ("Conectado", Self::Conectado),
        ("Abarca", Self::Abarca),
        ("OrigenDe", Self::OrigenDe),
        ("AfluenteDe", Self::AfluenteDe),
        ("Bloquea", Self::Bloquea),
        ("Vende", Self::Vende),
        ("Conoce", Self::Conoce),
        ("HermanoDeLeche", Self::HermanoDeLeche),
        ("AyudaInteresada", Self::AyudaInteresada),
        ("DesconfiaDe", Self::DesconfiaDe),
        ("LuchoEn", Self::LuchoEn),
        ("OcurreEn", Self::OcurreEn),
        ("ParteDe", Self::ParteDe),
        ("OrdenadoPor", Self::OrdenadoPor),
        ("ConducidoPor", Self::ConducidoPor),
        ("DefendidoPor", Self::DefendidoPor),
    ];
    /// El tipo con ese nombre.
    pub fn por_nombre(nombre: &str) -> Option<Self> {
        Self::NOMBRES
            .iter()
            .find(|(n, _)| *n == nombre)
            .map(|(_, t)| *t)
    }
    pub fn es_simetrica(self) -> bool {
        matches!(
            self,
            Self::Conectado
                | Self::EnemigoDe
                | Self::AmigoDe
                | Self::PactoCon
                | Self::TratosCon
        )
    }

    /// Si dice dónde está algo. Cada elemento tiene a lo sumo una.
    pub fn ubica(self) -> bool {
        matches!(self, Self::GuardadoEn | Self::ApresadoEn | Self::LlevadoPor)
    }

    /// Si un evento puede crearla o quitarla con el efecto general. Las demás
    /// van por su propio efecto (dónde está algo, el cautiverio, conocer un
    /// lugar) o no cambian nunca (los padres) (diseño «fichas que valen»,
    /// §3.3).
    pub fn cambia_por_evento(self) -> bool {
        match self {
            Self::Desea
            | Self::Debe
            | Self::Necesita
            | Self::EsLlamadoA
            | Self::Gobierna
            | Self::EnemigoDe
            | Self::AmigoDe
            | Self::PactoCon
            | Self::TratosCon
            | Self::ComerciaCon
            | Self::Sirviente
            | Self::GuardiaDe
            | Self::PerteneceA
            | Self::MatadoPor
            | Self::HeridoPor
            | Self::IncendiadoPor
            | Self::LeTemeA
            | Self::SigueLaHistoriaDe
            | Self::HermanoDeLeche
            | Self::AyudaInteresada
            | Self::DesconfiaDe
            | Self::LuchoEn
            | Self::OcurreEn
            | Self::ParteDe
            | Self::OrdenadoPor
            | Self::ConducidoPor
            | Self::DefendidoPor
            | Self::Conectado
            | Self::Abarca
            | Self::OrigenDe
            | Self::AfluenteDe
            | Self::Bloquea
            | Self::Vende => true,
            Self::GuardadoEn
            | Self::ApresadoEn
            | Self::LlevadoPor
            | Self::PrisioneroDe
            | Self::EsclavoDe
            | Self::LiberadoDe
            | Self::SalvadoPor
            | Self::Conoce
            | Self::Padre
            | Self::Madre => false,
        }
    }

    pub fn admite_extremos(self, origen: ExtremoRelacion, destino: ExtremoRelacion) -> bool {
        use ExtremoRelacion::{Actor, Colectivo, Concepto, Evento, Lugar, Objeto};
        match self {
            Self::GuardadoEn => matches!(
                (origen, destino),
                (Actor(_) | Objeto(_), Lugar(_) | Colectivo(_))
            ),
            Self::ApresadoEn => {
                matches!((origen, destino), (Actor(_), Lugar(_) | Colectivo(_)))
            }
            Self::LlevadoPor => matches!((origen, destino), (Actor(_) | Objeto(_), Actor(_))),
            Self::PerteneceA => matches!((origen, destino), (Objeto(_), Actor(_))),
            Self::IncendiadoPor => {
                matches!((origen, destino), (Lugar(_) | Objeto(_), Actor(_)))
            }
            Self::Desea | Self::Debe | Self::Necesita | Self::EsLlamadoA => {
                matches!((origen, destino), (Actor(_), Concepto(_) | Objeto(_)))
            }
            Self::LuchoEn => matches!((origen, destino), (Actor(_), Evento(_))),
            Self::OcurreEn => matches!((origen, destino), (Evento(_), Lugar(_))),
            Self::ParteDe => matches!((origen, destino), (Evento(_), Evento(_))),
            Self::OrdenadoPor | Self::ConducidoPor | Self::DefendidoPor => {
                matches!((origen, destino), (Evento(_), Actor(_)))
            }
            Self::Conoce | Self::Gobierna | Self::ComerciaCon => {
                matches!((origen, destino), (Actor(_), Lugar(_)))
            }
            Self::Padre
            | Self::Madre
            | Self::MatadoPor
            | Self::HeridoPor
            | Self::LeTemeA
            | Self::SigueLaHistoriaDe
            | Self::EsclavoDe
            | Self::Sirviente
            | Self::GuardiaDe
            | Self::EnemigoDe
            | Self::AmigoDe
            | Self::PactoCon
            | Self::PrisioneroDe
            | Self::LiberadoDe
            | Self::SalvadoPor
            | Self::TratosCon
            | Self::HermanoDeLeche
            | Self::AyudaInteresada
            | Self::DesconfiaDe => matches!((origen, destino), (Actor(_), Actor(_))),
            Self::Conectado
            | Self::Abarca
            | Self::OrigenDe
            | Self::AfluenteDe
            | Self::Bloquea
            | Self::Vende => matches!((origen, destino), (Lugar(_), Lugar(_))),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RelacionInicial {
    pub mercancia: Option<String>,
    pub tipo: TipoRelacion,
    pub origen: ExtremoRelacion,
    pub destino: ExtremoRelacion,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Relacion {
    mercancia: Option<String>,
    id: IdRelacion,
    tipo: TipoRelacion,
    origen: ExtremoRelacion,
    destino: ExtremoRelacion,
}

impl Relacion {
    /// Si es de ese tipo y une esos extremos; en las simétricas, en cualquier
    /// orden.
    fn une(&self, tipo: TipoRelacion, origen: ExtremoRelacion, destino: ExtremoRelacion) -> bool {
        self.tipo == tipo
            && ((self.origen == origen && self.destino == destino)
                || (tipo.es_simetrica() && self.origen == destino && self.destino == origen))
    }
    pub fn mercancia(&self) -> Option<&str> {
        self.mercancia.as_deref()
    }
    pub fn id(&self) -> IdRelacion {
        self.id
    }

    pub fn tipo(&self) -> TipoRelacion {
        self.tipo
    }

    pub fn origen(&self) -> ExtremoRelacion {
        self.origen
    }

    pub fn destino(&self) -> ExtremoRelacion {
        self.destino
    }

    pub fn extremos(&self) -> (ExtremoRelacion, ExtremoRelacion) {
        (self.origen, self.destino)
    }

    pub fn contiene(&self, extremo: ExtremoRelacion) -> bool {
        self.origen == extremo || self.destino == extremo
    }

    pub fn otro_extremo(&self, extremo: ExtremoRelacion) -> Option<ExtremoRelacion> {
        if extremo == self.origen {
            Some(self.destino)
        } else if extremo == self.destino {
            Some(self.origen)
        } else {
            None
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ObjetoInicial {
    pub id: IdObjeto,
    pub caracteristicas: Vec<Caracteristica>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Objeto {
    id: IdObjeto,
    caracteristicas: BTreeSet<Caracteristica>,
}
impl Objeto {
    pub fn id(&self) -> IdObjeto {
        self.id
    }
    pub fn caracteristicas(&self) -> impl ExactSizeIterator<Item = &Caracteristica> {
        self.caracteristicas.iter()
    }
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DatosInicialesMundo {
    pub mapa: IdMapa,
    pub fecha: Fecha,
    pub lugares: Vec<LugarInicial>,
    pub actores: Vec<ActorInicial>,
    pub colectivos: Vec<ColectivoInicial>,
    pub actor_jugador: IdActor,
    pub companeros: Vec<IdActor>,
    pub variables_globales: Vec<VariableGlobalInicial>,
    pub relaciones: Vec<RelacionInicial>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Lugar {
    id: IdLugar,
    caracteristicas: BTreeSet<Caracteristica>,
}

impl Lugar {
    pub fn id(&self) -> IdLugar {
        self.id
    }

    pub fn es_region(&self) -> bool {
        self.caracteristicas().any(|c| c.como_str() == "region")
    }

    pub fn tiene_caracteristica(&self, caracteristica: &Caracteristica) -> bool {
        self.caracteristicas.contains(caracteristica)
    }

    pub fn caracteristicas(&self) -> impl ExactSizeIterator<Item = &Caracteristica> + '_ {
        self.caracteristicas.iter()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Actor {
    id: IdActor,
    ubicacion: UbicacionActor,
    caracteristicas: BTreeSet<Caracteristica>,
}

impl Actor {
    pub fn id(&self) -> IdActor {
        self.id
    }

    pub fn ubicacion(&self) -> UbicacionActor {
        self.ubicacion
    }
    pub fn lugar_directo(&self) -> Option<IdLugar> {
        match self.ubicacion {
            UbicacionActor::EnLugar(id) => Some(id),
            UbicacionActor::FueraDelEscenario | UbicacionActor::EnColectivo(_) => None,
        }
    }

    pub fn tiene_caracteristica(&self, caracteristica: &Caracteristica) -> bool {
        self.caracteristicas.contains(caracteristica)
    }

    pub fn caracteristicas(&self) -> impl ExactSizeIterator<Item = &Caracteristica> + '_ {
        self.caracteristicas.iter()
    }
}

/// Los que van con alguien que los encabeza. El que encabeza no es
/// integrante. Cualquier personaje puede encabezar uno, y cada personaje va a
/// lo sumo en uno (diseño «fichas que valen», §3.1).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Grupo {
    integrantes: Vec<IdActor>,
}

static GRUPO_VACIO: Grupo = Grupo {
    integrantes: Vec::new(),
};

/// Quién encabeza el grupo en el que va `actor`, si va en alguno.
fn lider_en(grupos: &BTreeMap<IdActor, Grupo>, actor: IdActor) -> Option<IdActor> {
    grupos
        .iter()
        .find(|(_, g)| g.contiene(actor))
        .map(|(&lider, _)| lider)
}

impl Grupo {
    pub fn integrantes(&self) -> &[IdActor] {
        &self.integrantes
    }

    pub fn contiene(&self, actor: IdActor) -> bool {
        self.integrantes.contains(&actor)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Mundo {
    objetos: Vec<Objeto>,
    relaciones_por_objeto: Vec<Vec<IdRelacion>>,
    relaciones_por_colectivo: Vec<Vec<IdRelacion>>,
    ubicaciones: BTreeMap<ExtremoRelacion, ExtremoRelacion>,
    mapa: IdMapa,
    fecha: Fecha,
    lugares: Vec<Lugar>,
    actores: Vec<Actor>,
    colectivos: Vec<ActorColectivo>,
    miembros_por_colectivo: Vec<Vec<IdActor>>,
    actor_jugador: IdActor,
    /// Por quien encabeza; sin grupos vacíos.
    grupos: BTreeMap<IdActor, Grupo>,
    variables_globales: BTreeMap<ClaveVariableGlobal, ValorVariableGlobal>,
    relaciones: Vec<Relacion>,
    relaciones_por_lugar: Vec<Vec<IdRelacion>>,
    relaciones_por_actor: Vec<Vec<IdRelacion>>,
    relaciones_por_concepto: Vec<Vec<IdRelacion>>,
    /// Los eventos en el mundo, en el orden en que empezaron. Ninguno se borra.
    eventos: Vec<EventoMundo>,
    relaciones_por_evento: Vec<Vec<IdRelacion>>,
    /// Los viajes en curso, uno por viajero.
    viajes: BTreeMap<ExtremoRelacion, Viaje>,
    /// Los asedios en curso, por la compañía que asedia.
    asedios: BTreeMap<IdColectivo, Asedio>,
    /// Las órdenes sin cumplir, por quien las recibió: una por persona.
    ordenes: BTreeMap<IdActor, Orden>,
    rutas: Rutas,
    lugares_conocidos_por_actor: Vec<Vec<IdLugar>>,
    progenitores_por_actor: Vec<Progenitores>,
    hijos_por_actor: Vec<Vec<IdActor>>,
}

/// Por dónde se puede ir: sale de los lugares, sus conexiones y lo que se
/// venden. Se vuelve a calcular cuando algo de eso cambia.
#[derive(Clone, Debug, Eq, PartialEq)]
struct Rutas {
    conectados_por_lugar: Vec<Vec<IdLugar>>,
    pasajes_por_lugar: Vec<Vec<IdLugar>>,
    recorridos_pasaje: BTreeMap<(IdLugar, IdLugar), Vec<IdLugar>>,
    tramos_pasaje: BTreeSet<(IdLugar, IdLugar)>,
    transitables_por_lugar: Vec<Vec<IdLugar>>,
}

impl Rutas {
    fn calcular(lugares: &[Lugar], relaciones: &[Relacion]) -> Self {
        let mut conectados_por_lugar = vec![Vec::new(); lugares.len()];
        let mut pasajes_por_lugar = vec![Vec::new(); lugares.len()];
        for r in relaciones {
            if let (TipoRelacion::Conectado, ExtremoRelacion::Lugar(a), ExtremoRelacion::Lugar(b)) =
                (r.tipo, r.origen, r.destino)
            {
                conectados_por_lugar[a.indice().expect("Lugar validado")].push(b);
                conectados_por_lugar[b.indice().expect("Lugar validado")].push(a);
            }
        }
        for vecinos in &mut conectados_por_lugar {
            vecinos.sort_unstable();
        }
        let acuatico = |l: IdLugar| {
            resolver_lugar(lugares, l)
                .is_some_and(|l| l.caracteristicas().any(|c| c.como_str() == "acuatico"))
        };
        let puerto = |l: IdLugar| {
            resolver_lugar(lugares, l).is_some_and(|l| {
                !l.es_region()
                    && l.caracteristicas().any(|c| c.como_str() == "puerto")
                    && !l
                        .caracteristicas()
                        .any(|c| c.como_str() == "fuera_del_mapa")
            })
        };
        let mut recorridos_pasaje = BTreeMap::new();
        for relacion in relaciones {
            if relacion.tipo() != TipoRelacion::Vende {
                continue;
            }
            let (ExtremoRelacion::Lugar(a), ExtremoRelacion::Lugar(b)) =
                (relacion.origen(), relacion.destino())
            else {
                continue;
            };
            if !puerto(a) || !puerto(b) || recorridos_pasaje.contains_key(&(a, b)) {
                continue;
            }
            let mut cola = std::collections::VecDeque::from([a]);
            let mut padres = BTreeMap::from([(a, a)]);
            while let Some(actual) = cola.pop_front() {
                for &vecino in &conectados_por_lugar[actual.indice().expect("Lugar validado")] {
                    if padres.contains_key(&vecino) || (vecino != b && !acuatico(vecino)) {
                        continue;
                    }
                    // Un servicio debe pasar por al menos un Lugar marítimo.
                    if actual == a && vecino == b {
                        continue;
                    }
                    padres.insert(vecino, actual);
                    cola.push_back(vecino);
                }
            }
            if !padres.contains_key(&b) {
                continue;
            }
            let mut ruta = vec![b];
            while *ruta.last().unwrap() != a {
                ruta.push(padres[ruta.last().unwrap()]);
            }
            ruta.reverse();
            recorridos_pasaje.insert((a, b), ruta.clone());
            ruta.reverse();
            recorridos_pasaje.insert((b, a), ruta);
            pasajes_por_lugar[a.indice().unwrap()].push(b);
            pasajes_por_lugar[b.indice().unwrap()].push(a);
        }
        for v in &mut pasajes_por_lugar {
            v.sort_unstable();
            v.dedup();
        }
        let tramos_pasaje = recorridos_pasaje
            .values()
            .flat_map(|r| r.windows(2).map(|p| (p[0], p[1])))
            .collect();
        let transitables_por_lugar = conectados_por_lugar
            .iter()
            .enumerate()
            .map(|(i, vecinos)| {
                let a = IdLugar::desde_posicion(i).expect("Lugar validado");
                vecinos
                    .iter()
                    .copied()
                    .filter(|&b| !acuatico(a) && !acuatico(b))
                    .chain(pasajes_por_lugar[i].iter().copied())
                    .collect::<BTreeSet<_>>()
                    .into_iter()
                    .collect()
            })
            .collect();
        Self {
            conectados_por_lugar,
            pasajes_por_lugar,
            recorridos_pasaje,
            tramos_pasaje,
            transitables_por_lugar,
        }
    }
}

impl Mundo {
    pub fn progenitores(&self, actor: IdActor) -> Option<Progenitores> {
        self.actor(actor)?;
        self.progenitores_por_actor.get(actor.indice()?).copied()
    }

    pub fn hijos_de(&self, actor: IdActor) -> Option<&[IdActor]> {
        self.actor(actor)?;
        self.hijos_por_actor.get(actor.indice()?).map(Vec::as_slice)
    }

    pub fn hermanos_de(&self, actor: IdActor) -> Option<Vec<HermanoDerivado>> {
        let padres = self.progenitores(actor)?;
        let mut encontrados: BTreeMap<IdActor, BTreeSet<IdActor>> = BTreeMap::new();
        for progenitor in [padres.padre, padres.madre].into_iter().flatten() {
            for &hijo in self.hijos_de(progenitor)? {
                if hijo != actor {
                    encontrados.entry(hijo).or_default().insert(progenitor);
                }
            }
        }
        Some(
            encontrados
                .into_iter()
                .map(|(actor, compartidos)| HermanoDerivado {
                    actor,
                    progenitores_compartidos: compartidos.into_iter().collect(),
                })
                .collect(),
        )
    }

    pub fn nuevo(datos: DatosInicialesMundo) -> Result<Self, ErrorConstruirMundo> {
        Self::nuevo_con_conceptos(datos, 0)
    }

    /// Los Conceptos son identidades pasivas; sus textos pertenecen al contenido.
    pub fn nuevo_con_conceptos(
        datos: DatosInicialesMundo,
        cantidad: usize,
    ) -> Result<Self, ErrorConstruirMundo> {
        Self::nuevo_con_elementos(datos, cantidad, vec![])
    }
    pub fn nuevo_con_elementos(
        datos: DatosInicialesMundo,
        cantidad: usize,
        iniciales: Vec<ObjetoInicial>,
    ) -> Result<Self, ErrorConstruirMundo> {
        let mut objetos = Vec::new();
        for (posicion, o) in iniciales.into_iter().enumerate() {
            if IdObjeto::desde_posicion(posicion).ok() != Some(o.id) {
                return Err(ErrorConstruirMundo::ObjetoInvalido { posicion });
            }
            let caracteristicas = conjunto_caracteristicas(o.caracteristicas)
                .map_err(|_| ErrorConstruirMundo::ObjetoInvalido { posicion })?;
            objetos.push(Objeto {
                id: o.id,
                caracteristicas,
            });
        }
        let mut relaciones_por_objeto = vec![vec![]; objetos.len()];
        if cantidad > 0 {
            IdConcepto::desde_posicion(cantidad - 1).map_err(|_| {
                ErrorConstruirMundo::PosicionConceptoFueraDeRango {
                    posicion: cantidad - 1,
                }
            })?;
        }
        let mut relaciones_por_concepto = vec![Vec::new(); cantidad];
        if datos.lugares.is_empty() {
            return Err(ErrorConstruirMundo::SinLugares);
        }
        if datos.actores.is_empty() {
            return Err(ErrorConstruirMundo::SinActores);
        }

        let mut lugares = Vec::with_capacity(datos.lugares.len());
        for (posicion, inicial) in datos.lugares.into_iter().enumerate() {
            let esperado = IdLugar::desde_posicion(posicion)
                .map_err(|_| ErrorConstruirMundo::PosicionLugarFueraDeRango { posicion })?;
            if inicial.id != esperado {
                return Err(ErrorConstruirMundo::IdLugarNoCanonico {
                    posicion,
                    esperado,
                    encontrado: inicial.id,
                });
            }
            let caracteristicas =
                conjunto_caracteristicas(inicial.caracteristicas).map_err(|caracteristica| {
                    ErrorConstruirMundo::CaracteristicaLugarDuplicada {
                        lugar: inicial.id,
                        caracteristica,
                    }
                })?;
            lugares.push(Lugar {
                id: inicial.id,
                caracteristicas,
            });
        }

        let colectivos = colectivos::construir(datos.colectivos, &lugares)?;
        let mut actores = Vec::with_capacity(datos.actores.len());
        for (posicion, inicial) in datos.actores.into_iter().enumerate() {
            let esperado = IdActor::desde_posicion(posicion)
                .map_err(|_| ErrorConstruirMundo::PosicionActorFueraDeRango { posicion })?;
            if inicial.id != esperado {
                return Err(ErrorConstruirMundo::IdActorNoCanonico {
                    posicion,
                    esperado,
                    encontrado: inicial.id,
                });
            }
            if let UbicacionActor::EnLugar(lugar) = inicial.ubicacion
                && resolver_lugar(&lugares, lugar).is_none()
            {
                return Err(ErrorConstruirMundo::LugarDeActorDesconocido {
                    actor: inicial.id,
                    lugar,
                });
            }
            if let UbicacionActor::EnColectivo(id) = inicial.ubicacion
                && !colectivos.iter().any(|c| c.id == id)
            {
                return Err(ErrorConstruirMundo::ColectivoInvalido {
                    detalle: format!("colectivo desconocido: {id:?}"),
                });
            }
            let caracteristicas =
                conjunto_caracteristicas(inicial.caracteristicas).map_err(|caracteristica| {
                    ErrorConstruirMundo::CaracteristicaActorDuplicada {
                        actor: inicial.id,
                        caracteristica,
                    }
                })?;
            actores.push(Actor {
                id: inicial.id,
                ubicacion: inicial.ubicacion,
                caracteristicas,
            });
        }

        colectivos::validar_lideres(&colectivos, &actores).map_err(|e| {
            ErrorConstruirMundo::ColectivoInvalido {
                detalle: e.to_string(),
            }
        })?;
        let jugador = resolver_actor(&actores, datos.actor_jugador).ok_or(
            ErrorConstruirMundo::ActorJugadorDesconocido {
                actor: datos.actor_jugador,
            },
        )?;
        let lugar_jugador = colectivos::ubicacion(jugador.ubicacion, &colectivos).ok_or(
            ErrorConstruirMundo::JugadorFueraDelEscenario {
                actor: datos.actor_jugador,
            },
        )?;

        let mut vistos = BTreeSet::new();
        for &integrante in &datos.companeros {
            if integrante == datos.actor_jugador {
                return Err(ErrorConstruirMundo::JugadorIncluidoEnGrupo { actor: integrante });
            }
            if !vistos.insert(integrante) {
                return Err(ErrorConstruirMundo::IntegranteGrupoDuplicado { actor: integrante });
            }
            let actor = resolver_actor(&actores, integrante)
                .ok_or(ErrorConstruirMundo::IntegranteGrupoDesconocido { actor: integrante })?;
            let lugar_actor = colectivos::ubicacion(actor.ubicacion, &colectivos).ok_or(
                ErrorConstruirMundo::IntegranteGrupoFueraDelEscenario { actor: integrante },
            )?;
            if lugar_actor != lugar_jugador || actor.ubicacion != jugador.ubicacion {
                return Err(ErrorConstruirMundo::IntegranteGrupoSeparado {
                    actor: integrante,
                    lugar_actor,
                    lugar_jugador,
                });
            }
        }

        let mut variables_globales = BTreeMap::new();
        for variable in datos.variables_globales {
            if variables_globales.contains_key(&variable.clave) {
                return Err(ErrorConstruirMundo::VariableGlobalDuplicada {
                    clave: variable.clave,
                });
            }
            variables_globales.insert(variable.clave, variable.valor);
        }

        let mut relaciones_por_colectivo = vec![vec![]; colectivos.len()];
        let mut relaciones = Vec::with_capacity(datos.relaciones.len());
        let mut relaciones_por_lugar = vec![Vec::new(); lugares.len()];
        let mut relaciones_por_actor = vec![Vec::new(); actores.len()];
        let mut lugares_conocidos_por_actor = vec![Vec::new(); actores.len()];
        let mut relaciones_vistas = BTreeMap::new();
        for (posicion, inicial) in datos.relaciones.into_iter().enumerate() {
            let id = IdRelacion::desde_posicion(posicion)
                .map_err(|_| ErrorConstruirMundo::PosicionRelacionFueraDeRango { posicion })?;
            for extremo in [inicial.origen, inicial.destino] {
                let existe = match extremo {
                    ExtremoRelacion::Objeto(id) => id
                        .indice()
                        .is_some_and(|i| objetos.get(i).is_some_and(|o| o.id == id)),
                    ExtremoRelacion::Actor(actor) => resolver_actor(&actores, actor).is_some(),
                    ExtremoRelacion::Lugar(lugar) => resolver_lugar(&lugares, lugar).is_some(),
                    ExtremoRelacion::Concepto(id) => id.indice().is_some_and(|i| i < cantidad),
                    ExtremoRelacion::Colectivo(id) => colectivos.iter().any(|c| c.id == id),
                    // Se crean durante la partida.
                    ExtremoRelacion::Evento(_) => false,
                };
                if !existe {
                    return Err(ErrorConstruirMundo::ExtremoRelacionDesconocido {
                        posicion,
                        extremo,
                    });
                }
            }
            if inicial.origen == inicial.destino {
                return Err(ErrorConstruirMundo::RelacionReflexiva {
                    posicion,
                    tipo: inicial.tipo,
                    extremo: inicial.origen,
                });
            }
            if inicial.tipo == TipoRelacion::Conectado {
                for extremo in [inicial.origen, inicial.destino] {
                    if let ExtremoRelacion::Lugar(lugar) = extremo
                        && resolver_lugar(&lugares, lugar).is_some_and(Lugar::es_region)
                    {
                        return Err(ErrorConstruirMundo::ConexionConRegion { posicion, lugar });
                    }
                }
            }
            if inicial.tipo == TipoRelacion::Abarca
                && let ExtremoRelacion::Lugar(lugar) = inicial.origen
                && !resolver_lugar(&lugares, lugar).is_some_and(Lugar::es_region)
            {
                return Err(ErrorConstruirMundo::OrigenAbarcaNoEsRegion { posicion, lugar });
            }
            let mercancia_valida = match (inicial.tipo, inicial.mercancia.as_deref()) {
                (TipoRelacion::Vende, Some(texto)) => {
                    !texto.is_empty()
                        && texto.trim() == texto
                        && !texto.chars().any(char::is_control)
                }
                (TipoRelacion::Vende, None) | (_, Some(_)) => false,
                (_, None) => true,
            };
            if !mercancia_valida {
                return Err(ErrorConstruirMundo::MercanciaRelacionInvalida { posicion });
            }
            if !inicial
                .tipo
                .admite_extremos(inicial.origen, inicial.destino)
            {
                return Err(ErrorConstruirMundo::ExtremosRelacionIncompatibles {
                    posicion,
                    tipo: inicial.tipo,
                    origen: inicial.origen,
                    destino: inicial.destino,
                });
            }
            let (origen, destino) =
                if inicial.tipo.es_simetrica() && inicial.origen > inicial.destino {
                    (inicial.destino, inicial.origen)
                } else {
                    (inicial.origen, inicial.destino)
                };
            let clave_duplicado = (inicial.tipo, origen, destino);
            let clave_duplicado = (clave_duplicado, inicial.mercancia.clone());
            if let Some(&primera) = relaciones_vistas.get(&clave_duplicado) {
                return Err(ErrorConstruirMundo::RelacionDuplicada { posicion, primera });
            }
            relaciones_vistas.insert(clave_duplicado, id);

            for extremo in [inicial.origen, inicial.destino] {
                match extremo {
                    ExtremoRelacion::Objeto(o) => {
                        relaciones_por_objeto[o.indice().unwrap()].push(id)
                    }
                    ExtremoRelacion::Actor(a) => {
                        relaciones_por_actor[a.indice().expect("Actor validado")].push(id)
                    }
                    ExtremoRelacion::Lugar(l) => {
                        relaciones_por_lugar[l.indice().expect("Lugar validado")].push(id)
                    }
                    ExtremoRelacion::Colectivo(c) => {
                        relaciones_por_colectivo[c.indice().unwrap()].push(id)
                    }
                    ExtremoRelacion::Concepto(c) => {
                        relaciones_por_concepto[c.indice().expect("Concepto validado")].push(id)
                    }
                    ExtremoRelacion::Evento(_) => {}
                }
            }
            if let (ExtremoRelacion::Actor(a), ExtremoRelacion::Lugar(l)) =
                (inicial.origen, inicial.destino)
                && inicial.tipo == TipoRelacion::Conoce
            {
                lugares_conocidos_por_actor[a.indice().expect("Actor validado")].push(l);
            }
            relaciones.push(Relacion {
                mercancia: inicial.mercancia,
                id,
                tipo: inicial.tipo,
                origen: inicial.origen,
                destino: inicial.destino,
            });
        }
        for conocidos in &mut lugares_conocidos_por_actor {
            conocidos.sort_unstable();
        }

        let rutas = Rutas::calcular(&lugares, &relaciones);
        ajustar_encierros(&mut relaciones);
        let (progenitores_por_actor, hijos_por_actor) =
            construir_parentesco(&actores, &relaciones)?;
        let mut mundo = Self {
            objetos,
            relaciones_por_objeto,
            relaciones_por_colectivo,
            ubicaciones: BTreeMap::new(),
            progenitores_por_actor,
            hijos_por_actor,
            mapa: datos.mapa,
            fecha: datos.fecha,
            lugares,
            miembros_por_colectivo: colectivos::indexar(&actores, colectivos.len()),
            colectivos,
            actores,
            actor_jugador: datos.actor_jugador,
            grupos: BTreeMap::from([(
                datos.actor_jugador,
                Grupo {
                    integrantes: datos.companeros,
                },
            )]),
            variables_globales,
            relaciones,
            relaciones_por_lugar,
            relaciones_por_actor,
            relaciones_por_concepto,
            eventos: vec![],
            relaciones_por_evento: vec![],
            viajes: BTreeMap::new(),
            asedios: BTreeMap::new(),
            ordenes: BTreeMap::new(),
            rutas,
            lugares_conocidos_por_actor,
        };
        mundo
            .actualizar_indices_ubicacion()
            .map_err(|_| ErrorConstruirMundo::UbicacionElementoInvalida)?;
        Ok(mundo)
    }

    pub fn id_mapa(&self) -> IdMapa {
        self.mapa
    }

    pub fn actor_jugador(&self) -> IdActor {
        self.actor_jugador
    }

    /// El grupo que encabeza el personaje del jugador; vacío si va en el de
    /// otro.
    pub fn grupo(&self) -> &Grupo {
        self.grupo_de(self.actor_jugador)
    }

    /// El grupo que encabeza `lider`; vacío si no encabeza ninguno.
    pub fn grupo_de(&self, lider: IdActor) -> &Grupo {
        self.grupos.get(&lider).unwrap_or(&GRUPO_VACIO)
    }

    /// Quién encabeza el grupo en el que va `actor`, si va en alguno.
    pub fn lider_de(&self, actor: IdActor) -> Option<IdActor> {
        lider_en(&self.grupos, actor)
    }

    pub fn ubicacion_grupo(&self) -> IdLugar {
        self.ubicacion_actor(self.actor_jugador)
            .expect("jugador local validado")
    }

    pub fn actor(&self, id: IdActor) -> Option<&Actor> {
        resolver_actor(&self.actores, id)
    }

    pub fn lugar(&self, id: IdLugar) -> Option<&Lugar> {
        resolver_lugar(&self.lugares, id)
    }

    pub fn ubicacion_actor(&self, id: IdActor) -> Option<IdLugar> {
        self.actor(id)?;
        self.ubicacion_elemento(ExtremoRelacion::Actor(id))
    }
    pub fn objeto(&self, id: IdObjeto) -> Option<&Objeto> {
        self.objetos.get(id.indice()?).filter(|o| o.id == id)
    }
    pub fn objetos(&self) -> &[Objeto] {
        &self.objetos
    }
    pub fn ubicacion_objeto(&self, id: IdObjeto) -> Option<IdLugar> {
        self.objeto(id)?;
        self.ubicacion_elemento(ExtremoRelacion::Objeto(id))
    }
    pub fn destino_ubicacion(&self, e: ExtremoRelacion) -> Option<ExtremoRelacion> {
        self.ubicaciones.get(&e).copied()
    }
    pub fn ubicacion_elemento(&self, e: ExtremoRelacion) -> Option<IdLugar> {
        self.relaciones_de(e)?;
        resolver_ubicacion(e, &self.ubicaciones, &self.actores, &self.colectivos)
    }
    fn actualizar_indices_ubicacion(&mut self) -> Result<(), ErrorOperacionMundo> {
        let mut ubicaciones = BTreeMap::new();
        for r in &self.relaciones {
            if r.tipo.ubica() && ubicaciones.insert(r.origen, r.destino).is_some() {
                return Err(ErrorOperacionMundo::EstadoGrupoInconsistente);
            }
        }
        self.ubicaciones = ubicaciones;
        for o in &self.objetos {
            if self.ubicacion_objeto(o.id).is_none() {
                return Err(ErrorOperacionMundo::EstadoGrupoInconsistente);
            }
        }
        let posiciones = self
            .actores
            .iter()
            .map(|a| {
                if self.ubicaciones.contains_key(&ExtremoRelacion::Actor(a.id)) {
                    let lugar = self
                        .ubicacion_actor(a.id)
                        .ok_or(ErrorOperacionMundo::EstadoGrupoInconsistente)?;
                    Ok(Some(lugar))
                } else {
                    Ok(None)
                }
            })
            .collect::<Result<Vec<_>, ErrorOperacionMundo>>()?;
        for (a, p) in self.actores.iter_mut().zip(posiciones) {
            if let Some(l) = p {
                match self.ubicaciones.get(&ExtremoRelacion::Actor(a.id)) {
                    Some(ExtremoRelacion::Colectivo(c)) => {
                        a.ubicacion = UbicacionActor::EnColectivo(*c)
                    }
                    _ => a.ubicacion = UbicacionActor::EnLugar(l),
                }
            }
        }
        self.relaciones_por_actor = vec![vec![]; self.actores.len()];
        self.relaciones_por_lugar = vec![vec![]; self.lugares.len()];
        self.relaciones_por_objeto = vec![vec![]; self.objetos.len()];
        self.relaciones_por_colectivo = vec![vec![]; self.colectivos.len()];
        self.relaciones_por_concepto.iter_mut().for_each(Vec::clear);
        self.relaciones_por_evento = vec![vec![]; self.eventos.len()];
        for r in &self.relaciones {
            for e in [r.origen, r.destino] {
                match e {
                    ExtremoRelacion::Actor(a) => {
                        self.relaciones_por_actor[a.indice().unwrap()].push(r.id)
                    }
                    ExtremoRelacion::Lugar(a) => {
                        self.relaciones_por_lugar[a.indice().unwrap()].push(r.id)
                    }
                    ExtremoRelacion::Objeto(a) => {
                        self.relaciones_por_objeto[a.indice().unwrap()].push(r.id)
                    }
                    ExtremoRelacion::Colectivo(a) => {
                        self.relaciones_por_colectivo[a.indice().unwrap()].push(r.id)
                    }
                    ExtremoRelacion::Concepto(c) => {
                        self.relaciones_por_concepto[c.indice().unwrap()].push(r.id)
                    }
                    ExtremoRelacion::Evento(e) => {
                        self.relaciones_por_evento[e.indice().unwrap()].push(r.id)
                    }
                }
            }
        }
        if self.ubicacion_actor(self.actor_jugador).is_none() {
            return Err(ErrorOperacionMundo::EstadoGrupoInconsistente);
        }
        for (&lider, grupo) in &self.grupos {
            let lugar = self.ubicacion_actor(lider);
            if lugar.is_none()
                || grupo
                    .integrantes
                    .iter()
                    .any(|&a| self.ubicacion_actor(a) != lugar)
            {
                return Err(ErrorOperacionMundo::EstadoGrupoInconsistente);
            }
        }
        colectivos::limpiar_lideres(&mut self.colectivos, &self.actores);
        self.miembros_por_colectivo = colectivos::indexar(&self.actores, self.colectivos.len());
        Ok(())
    }

    pub fn actores(&self) -> &[Actor] {
        &self.actores
    }

    pub fn lugares(&self) -> &[Lugar] {
        &self.lugares
    }

    pub fn relaciones(&self) -> &[Relacion] {
        &self.relaciones
    }

    pub fn relacion(&self, id: IdRelacion) -> Option<&Relacion> {
        self.relaciones
            .get(id.indice()?)
            .filter(|relacion| relacion.id == id)
    }

    pub fn relaciones_de(&self, extremo: ExtremoRelacion) -> Option<&[IdRelacion]> {
        match extremo {
            ExtremoRelacion::Objeto(id) => self
                .relaciones_por_objeto
                .get(id.indice()?)
                .map(Vec::as_slice),
            ExtremoRelacion::Colectivo(id) => self
                .relaciones_por_colectivo
                .get(id.indice()?)
                .map(Vec::as_slice),
            ExtremoRelacion::Concepto(id) => self
                .relaciones_por_concepto
                .get(id.indice()?)
                .map(Vec::as_slice),
            ExtremoRelacion::Evento(id) => self
                .relaciones_por_evento
                .get(id.indice()?)
                .map(Vec::as_slice),
            ExtremoRelacion::Actor(actor) => {
                self.actor(actor)?;
                self.relaciones_por_actor
                    .get(actor.indice()?)
                    .map(Vec::as_slice)
            }
            ExtremoRelacion::Lugar(lugar) => {
                self.lugar(lugar)?;
                self.relaciones_por_lugar
                    .get(lugar.indice()?)
                    .map(Vec::as_slice)
            }
        }
    }

    pub fn lugares_conectados(&self, lugar: IdLugar) -> Option<&[IdLugar]> {
        self.lugar(lugar)?;
        self.rutas
            .conectados_por_lugar
            .get(lugar.indice()?)
            .map(Vec::as_slice)
    }

    /// Grafo de viaje: tierra y servicios comerciales, sin navegación libre implícita.
    pub fn lugares_transitables(&self, lugar: IdLugar) -> Option<&[IdLugar]> {
        self.lugar(lugar)?;
        self.rutas
            .transitables_por_lugar
            .get(lugar.indice()?)
            .map(Vec::as_slice)
    }
    pub fn destinos_pasaje(&self, lugar: IdLugar) -> Option<&[IdLugar]> {
        self.lugar(lugar)?;
        self.rutas
            .pasajes_por_lugar
            .get(lugar.indice()?)
            .map(Vec::as_slice)
    }
    pub fn ofrece_pasaje(&self, a: IdLugar, b: IdLugar) -> bool {
        self.destinos_pasaje(a)
            .is_some_and(|v| v.binary_search(&b).is_ok())
    }
    pub fn recorrido_pasaje(&self, a: IdLugar, b: IdLugar) -> Option<&[IdLugar]> {
        self.rutas.recorridos_pasaje.get(&(a, b)).map(Vec::as_slice)
    }
    pub fn es_tramo_pasaje(&self, a: IdLugar, b: IdLugar) -> bool {
        self.rutas.tramos_pasaje.contains(&(a, b))
    }
    pub fn expandir_pasajes(&self, ruta: &[IdLugar]) -> Vec<IdLugar> {
        let mut salida = ruta.first().copied().into_iter().collect::<Vec<_>>();
        for p in ruta.windows(2) {
            if let Some(r) = self.recorrido_pasaje(p[0], p[1]) {
                salida.extend_from_slice(&r[1..]);
            } else {
                salida.push(p[1]);
            }
        }
        salida
    }
    pub fn lugares_conocidos(&self, actor: IdActor) -> Option<&[IdLugar]> {
        self.actor(actor)?;
        self.lugares_conocidos_por_actor
            .get(actor.indice()?)
            .map(Vec::as_slice)
    }

    pub fn actor_conoce_lugar(
        &self,
        actor: IdActor,
        lugar: IdLugar,
    ) -> Result<bool, ErrorConsultaRelacion> {
        if self.actor(actor).is_none() {
            return Err(ErrorConsultaRelacion::ActorDesconocido { actor });
        }
        if self.lugar(lugar).is_none() {
            return Err(ErrorConsultaRelacion::LugarDesconocido { lugar });
        }
        Ok(self
            .lugares_conocidos(actor)
            .is_some_and(|lugares| lugares.binary_search(&lugar).is_ok()))
    }

    pub fn lugares_conocidos_por_viajeros(
        &self,
        viajeros: &[IdActor],
    ) -> Result<Vec<IdLugar>, ErrorConsultaRelacion> {
        let mut resultado = BTreeSet::new();
        for &actor in viajeros {
            let lugares = self
                .lugares_conocidos(actor)
                .ok_or(ErrorConsultaRelacion::ActorDesconocido { actor })?;
            resultado.extend(lugares.iter().copied());
        }
        Ok(resultado.into_iter().collect())
    }

    pub fn actores_en_lugar(&self, lugar: IdLugar) -> Option<impl Iterator<Item = &Actor> + '_> {
        self.lugar(lugar)?;
        Some(
            self.actores
                .iter()
                .filter(move |actor| self.ubicacion_actor(actor.id) == Some(lugar)),
        )
    }

    pub fn fecha(&self) -> Fecha {
        self.fecha
    }

    pub fn avanzar_fecha(&mut self, duracion: Duracion) -> Result<Fecha, ErrorCalendario> {
        let nueva = self.fecha.sumar(duracion)?;
        self.fecha = nueva;
        Ok(nueva)
    }

    pub fn variable_global(
        &self,
        clave: &ClaveVariableGlobal,
    ) -> Result<&ValorVariableGlobal, ErrorConsultaVariableGlobal> {
        self.variables_globales
            .get(clave)
            .ok_or_else(|| ErrorConsultaVariableGlobal::Inexistente {
                clave: clave.clone(),
            })
    }

    pub fn variable_booleana(
        &self,
        clave: &ClaveVariableGlobal,
    ) -> Result<bool, ErrorConsultaVariableGlobal> {
        match self.variable_global(clave)? {
            ValorVariableGlobal::Booleana(valor) => Ok(*valor),
            encontrado => Err(error_tipo(clave, TipoVariableGlobal::Booleana, encontrado)),
        }
    }

    pub fn variable_entera(
        &self,
        clave: &ClaveVariableGlobal,
    ) -> Result<i64, ErrorConsultaVariableGlobal> {
        match self.variable_global(clave)? {
            ValorVariableGlobal::Entera(valor) => Ok(*valor),
            encontrado => Err(error_tipo(clave, TipoVariableGlobal::Entera, encontrado)),
        }
    }

    pub fn variable_texto(
        &self,
        clave: &ClaveVariableGlobal,
    ) -> Result<&str, ErrorConsultaVariableGlobal> {
        match self.variable_global(clave)? {
            ValorVariableGlobal::Texto(valor) => Ok(valor),
            encontrado => Err(error_tipo(clave, TipoVariableGlobal::Texto, encontrado)),
        }
    }

    pub fn variables_globales(
        &self,
    ) -> impl ExactSizeIterator<Item = (&ClaveVariableGlobal, &ValorVariableGlobal)> + '_ {
        self.variables_globales.iter()
    }

    pub fn trasladar(
        &mut self,
        actor: IdActor,
        destino: IdLugar,
    ) -> Result<TrasladoConfirmado, ErrorTraslado> {
        let lote = LoteOperaciones::uno(OperacionMundo::Trasladar { actor, destino });
        let cambios = self
            .aplicar_lote(lote)
            .map_err(error_operacion_como_traslado)?;
        let [
            CambioConfirmado::ActoresTrasladados {
                actores,
                origen,
                destino,
            },
        ] = cambios.como_slice()
        else {
            return Err(ErrorTraslado::EstadoInconsistente);
        };
        Ok(TrasladoConfirmado {
            actores: actores.clone(),
            origen: *origen,
            destino: *destino,
        })
    }

    fn validar_relacion_de_evento(
        &self,
        tipo: TipoRelacion,
        origen: ExtremoRelacion,
        destino: ExtremoRelacion,
    ) -> Result<(), ErrorOperacionMundo> {
        if !tipo.cambia_por_evento() {
            return Err(ErrorOperacionMundo::RelacionConReglasPropias { tipo });
        }
        if origen == destino || !tipo.admite_extremos(origen, destino) {
            return Err(ErrorOperacionMundo::ExtremosIncompatibles { tipo });
        }
        for elemento in [origen, destino] {
            if self.relaciones_de(elemento).is_none() {
                return Err(ErrorOperacionMundo::ElementoDesconocido { elemento });
            }
        }
        Ok(())
    }

    /// Quien lo tiene preso.
    pub fn captor_de(&self, actor: IdActor) -> Option<IdActor> {
        self.relaciones
            .iter()
            .find(|r| {
                r.tipo == TipoRelacion::PrisioneroDe && r.origen == ExtremoRelacion::Actor(actor)
            })
            .and_then(|r| match r.destino {
                ExtremoRelacion::Actor(a) => Some(a),
                _ => None,
            })
    }

    /// Si es prisionero de alguien.
    pub fn preso(&self, actor: IdActor) -> bool {
        preso_en(&self.relaciones, actor)
    }

    pub fn preparar_operaciones(
        &self,
        operaciones: Vec<OperacionMundo>,
    ) -> Result<MundoPreparado, ErrorOperacionMundo> {
        let mut mundo = self.clone();
        if !operaciones.is_empty() {
            mundo.aplicar_lote(LoteOperaciones { operaciones })?;
        }
        Ok(MundoPreparado { mundo })
    }
    pub fn aplicar_lote(
        &mut self,
        lote: LoteOperaciones,
    ) -> Result<CambiosConfirmados, ErrorOperacionMundo> {
        let mut espacial = false;
        let mut actores_virtuales = self.actores.clone();
        let mut colectivos_virtuales = self.colectivos.clone();
        let mut grupos_virtuales = self.grupos.clone();
        let mut jugador = self.actor_jugador;
        let mut relaciones_virtuales = self.relaciones.clone();
        let mut por_actor = self.relaciones_por_actor.clone();
        let mut por_lugar = self.relaciones_por_lugar.clone();
        let mut conocidos = self.lugares_conocidos_por_actor.clone();
        let mut globales = self.variables_globales.clone();
        let mut lugares_virtuales = self.lugares.clone();
        let mut objetos_virtuales = self.objetos.clone();
        let mut eventos = self.eventos.clone();
        let mut viajes = self.viajes.clone();
        let mut asedios = self.asedios.clone();
        let mut ordenes = self.ordenes.clone();
        let mut cambios = Vec::with_capacity(lote.operaciones.len());

        for operacion in lote.operaciones {
            match operacion {
                OperacionMundo::IncorporarCompanero { actor, lider } => {
                    // Sumarse a alguien que va con otro es sumarse al grupo en
                    // el que va.
                    let pedido = lider;
                    let lider = lider_en(&grupos_virtuales, lider).unwrap_or(lider);
                    if actor == lider && pedido != actor {
                        continue;
                    }
                    let nuevo = resolver_actor(&actores_virtuales, actor)
                        .ok_or(ErrorOperacionMundo::ActorDesconocido { actor })?;
                    let jefe = resolver_actor(&actores_virtuales, lider)
                        .ok_or(ErrorOperacionMundo::ActorDesconocido { actor: lider })?;
                    let muerto = |a: &Actor| a.caracteristicas().any(|c| c.como_str() == "muerto");
                    // Se suma alguien vivo y libre, en el mismo lugar.
                    if actor == lider
                        || nuevo.ubicacion != jefe.ubicacion
                        || !matches!(nuevo.ubicacion, UbicacionActor::EnLugar(_))
                        || muerto(nuevo)
                        || muerto(jefe)
                        || preso_en(&relaciones_virtuales, actor)
                        || preso_en(&relaciones_virtuales, lider)
                    {
                        return Err(ErrorOperacionMundo::EstadoGrupoInconsistente);
                    }
                    let anterior = lider_en(&grupos_virtuales, actor);
                    if anterior == Some(lider) {
                        continue;
                    }
                    // Deja el grupo en el que iba; si encabezaba uno, los
                    // suyos van con él.
                    if let Some(anterior) = anterior
                        && let Some(grupo) = grupos_virtuales.get_mut(&anterior)
                    {
                        grupo.integrantes.retain(|&a| a != actor);
                    }
                    let suyos = grupos_virtuales
                        .remove(&actor)
                        .map_or_else(Vec::new, |g| g.integrantes);
                    let grupo = grupos_virtuales.entry(lider).or_insert_with(|| Grupo {
                        integrantes: Vec::new(),
                    });
                    for actor in std::iter::once(actor).chain(suyos) {
                        grupo.integrantes.push(actor);
                        cambios.push(CambioConfirmado::CompaneroIncorporado { actor, lider });
                    }
                }
                OperacionMundo::EmprenderViaje {
                    viajero,
                    destino,
                    desde,
                } => {
                    viajes.remove(&viajero);
                    if let Some(v) = self.viaje_nuevo(viajero, destino, desde)? {
                        viajes.insert(viajero, v);
                    }
                }
                OperacionMundo::SuspenderViaje { viajero } => {
                    viajes.remove(&viajero);
                }
                OperacionMundo::Asediar {
                    quien,
                    lugar,
                    nombre,
                    ordena,
                    desde,
                } => {
                    let a = self.asedio_nuevo(quien, lugar, nombre, ordena, desde)?;
                    asedios.entry(a.colectivo()).or_insert(a);
                }
                OperacionMundo::Ordenar {
                    de,
                    a,
                    encargo,
                    desde,
                } => {
                    ordenes.insert(a, self.orden_nueva(de, a, encargo, desde)?);
                }
                OperacionMundo::DecidirAsedio { de, fin } => {
                    // Sin asedio no hay nada que decidir.
                    if let Some(c) = self.asedio_de(de).map(|a| a.colectivo())
                        && let Some(a) = asedios.get_mut(&c)
                    {
                        a.decidir(fin);
                    }
                }
                OperacionMundo::EmpezarEvento { nombre } => {
                    if let Some(evento) = eventos_mundo::empezar(&mut eventos, nombre, self.fecha)? {
                        cambios.push(CambioConfirmado::EventoEmpezado { evento });
                    }
                }
                OperacionMundo::TerminarEvento { nombre, como } => {
                    if let Some(evento) =
                        eventos_mundo::terminar(&mut eventos, nombre, self.fecha, como)
                    {
                        cambios.push(CambioConfirmado::EventoTerminado { evento });
                    }
                }
                OperacionMundo::EstablecerGlobal { clave, valor } => {
                    if let Some(anterior) = globales.get(&clave)
                        && std::mem::discriminant(anterior) != std::mem::discriminant(&valor)
                    {
                        return Err(ErrorOperacionMundo::TipoGlobalIncompatible);
                    }
                    globales.insert(clave.clone(), valor.clone());
                    cambios.push(CambioConfirmado::GlobalEstablecida { clave, valor });
                }
                OperacionMundo::SituarElemento { elemento, destino } => {
                    let tipo = match destino {
                        ExtremoRelacion::Actor(_) => TipoRelacion::LlevadoPor,
                        _ => TipoRelacion::GuardadoEn,
                    };
                    if !tipo.admite_extremos(elemento, destino)
                        || elemento == destino
                        || self.relaciones_de(elemento).is_none()
                        || self.relaciones_de(destino).is_none()
                    {
                        return Err(ErrorOperacionMundo::EstadoGrupoInconsistente);
                    }
                    // A un preso, aunque sea el jugador, lo mueven otros.
                    if let ExtremoRelacion::Actor(a) = elemento
                        && !preso_en(&relaciones_virtuales, a)
                        && (a == self.actor_jugador
                            || grupos_virtuales.contains_key(&a)
                            || lider_en(&grupos_virtuales, a).is_some())
                    {
                        return Err(ErrorOperacionMundo::EstadoGrupoInconsistente);
                    }
                    situar_relacion(&mut relaciones_virtuales, elemento, destino)?;
                    if let ExtremoRelacion::Actor(a) = elemento {
                        let mapa = mapa_ubicaciones(&relaciones_virtuales);
                        let lugar = resolver_ubicacion(
                            elemento,
                            &mapa,
                            &actores_virtuales,
                            &colectivos_virtuales,
                        )
                        .ok_or(ErrorOperacionMundo::EstadoGrupoInconsistente)?;
                        resolver_actor_mut(&mut actores_virtuales, a)
                            .unwrap()
                            .ubicacion = match destino {
                            ExtremoRelacion::Colectivo(c) => UbicacionActor::EnColectivo(c),
                            _ => UbicacionActor::EnLugar(lugar),
                        };
                    }
                    espacial = true;
                    cambios.push(CambioConfirmado::ElementoSituado { elemento, destino });
                }
                OperacionMundo::Trasladar { actor, destino } => {
                    espacial = true;
                    // Un preso no viaja: lo libera, o lo mueve, quien lo tiene.
                    if preso_en(&relaciones_virtuales, actor) {
                        return Err(ErrorOperacionMundo::ActorPreso { actor });
                    }
                    if actor != self.actor_jugador
                        && relaciones_virtuales.iter().any(|r| {
                            r.origen == ExtremoRelacion::Actor(actor)
                                && r.tipo == TipoRelacion::LlevadoPor
                        })
                    {
                        return Err(ErrorOperacionMundo::EstadoGrupoInconsistente);
                    }
                    let traslado = trasladar_en_estado(
                        &mut actores_virtuales,
                        &self.lugares,
                        &grupos_virtuales,
                        actor,
                        destino,
                    )?;
                    for a in &traslado.actores {
                        if let Some(r) = relaciones_virtuales.iter_mut().find(|r| {
                            r.origen == ExtremoRelacion::Actor(*a)
                                && matches!(
                                    r.tipo,
                                    TipoRelacion::GuardadoEn | TipoRelacion::ApresadoEn
                                )
                        }) {
                            r.destino = ExtremoRelacion::Lugar(destino);
                        }
                    }
                    cambios.push(CambioConfirmado::ActoresTrasladados {
                        actores: traslado.actores,
                        origen: traslado.origen,
                        destino: traslado.destino,
                    });
                }
                OperacionMundo::AnadirCaracteristicaActor {
                    actor,
                    caracteristica,
                } => {
                    let actual = resolver_actor_mut(&mut actores_virtuales, actor)
                        .ok_or(ErrorOperacionMundo::ActorDesconocido { actor })?;
                    if actual.caracteristicas.insert(caracteristica.clone()) {
                        cambios.push(CambioConfirmado::CaracteristicaActorAnadida {
                            actor,
                            caracteristica,
                        });
                    }
                }
                OperacionMundo::QuitarCaracteristicaActor {
                    actor,
                    caracteristica,
                } => {
                    let actual = resolver_actor_mut(&mut actores_virtuales, actor)
                        .ok_or(ErrorOperacionMundo::ActorDesconocido { actor })?;
                    if actual.caracteristicas.remove(&caracteristica) {
                        cambios.push(CambioConfirmado::CaracteristicaActorQuitada {
                            actor,
                            caracteristica,
                        });
                    }
                }
                OperacionMundo::CambiarJugador { actor } => {
                    let actual = resolver_actor(&actores_virtuales, actor)
                        .ok_or(ErrorOperacionMundo::ActorDesconocido { actor })?;
                    if actual.ubicacion == UbicacionActor::FueraDelEscenario
                        || actual
                            .caracteristicas
                            .iter()
                            .any(|c| c.como_str() == "muerto")
                    {
                        return Err(ErrorOperacionMundo::EstadoGrupoInconsistente);
                    }
                    jugador = actor;
                }
                OperacionMundo::SepararCompanero { actor, lugar } => {
                    let Some(lider) = lider_en(&grupos_virtuales, actor) else {
                        return Err(ErrorOperacionMundo::EstadoGrupoInconsistente);
                    };
                    if resolver_lugar(&self.lugares, lugar).is_none() {
                        return Err(ErrorOperacionMundo::DestinoDesconocido { destino: lugar });
                    }
                    let actual = resolver_actor_mut(&mut actores_virtuales, actor)
                        .ok_or(ErrorOperacionMundo::ActorDesconocido { actor })?;
                    if matches!(actual.ubicacion, UbicacionActor::EnColectivo(_)) {
                        return Err(ErrorOperacionMundo::ActorIncorporado { actor });
                    }
                    actual.ubicacion = UbicacionActor::EnLugar(lugar);
                    if let Some(grupo) = grupos_virtuales.get_mut(&lider) {
                        grupo.integrantes.retain(|&id| id != actor);
                        if grupo.integrantes.is_empty() {
                            grupos_virtuales.remove(&lider);
                        }
                    }
                    cambios.push(CambioConfirmado::CompaneroSeparado { actor, lugar });
                }
                OperacionMundo::ConfirmarRescate {
                    actor,
                    captor,
                    rescatador,
                } => {
                    for id in [actor, captor, rescatador] {
                        if resolver_actor(&actores_virtuales, id).is_none() {
                            return Err(ErrorOperacionMundo::ActorDesconocido { actor: id });
                        }
                    }
                    if actor == captor
                        || actor == rescatador
                        || resolver_actor(&actores_virtuales, actor)
                            .unwrap()
                            .caracteristicas
                            .iter()
                            .any(|c| c.como_str() == "muerto")
                    {
                        return Err(ErrorOperacionMundo::EstadoGrupoInconsistente);
                    }
                    let origen = ExtremoRelacion::Actor(actor);
                    let ubicaciones = mapa_ubicaciones(&relaciones_virtuales);
                    let lugar = resolver_ubicacion(
                        origen,
                        &ubicaciones,
                        &actores_virtuales,
                        &colectivos_virtuales,
                    )
                    .ok_or(ErrorOperacionMundo::EstadoGrupoInconsistente)?;
                    situar_relacion(
                        &mut relaciones_virtuales,
                        origen,
                        ExtremoRelacion::Lugar(lugar),
                    )?;
                    resolver_actor_mut(&mut actores_virtuales, actor)
                        .unwrap()
                        .ubicacion = UbicacionActor::EnLugar(lugar);
                    espacial = true;
                    let destino = ExtremoRelacion::Actor(captor);
                    let ya = relaciones_virtuales.iter().any(|r| {
                        r.tipo == TipoRelacion::LiberadoDe
                            && r.origen == origen
                            && r.destino == destino
                    });
                    // Se rescata a un prisionero o a un esclavo: los dos quedan
                    // liberados de quien los tenía.
                    let mut cambio = false;
                    for r in &mut relaciones_virtuales {
                        if matches!(r.tipo, TipoRelacion::PrisioneroDe | TipoRelacion::EsclavoDe)
                            && r.origen == origen
                            && r.destino == destino
                        {
                            r.tipo = TipoRelacion::LiberadoDe;
                            cambio = true;
                        }
                    }
                    if !cambio && !ya {
                        return Err(ErrorOperacionMundo::EstadoGrupoInconsistente);
                    }
                    let destino = ExtremoRelacion::Actor(rescatador);
                    if !relaciones_virtuales.iter().any(|r| {
                        r.tipo == TipoRelacion::SalvadoPor
                            && r.origen == origen
                            && r.destino == destino
                    }) {
                        let id = IdRelacion::desde_posicion(relaciones_virtuales.len())
                            .map_err(|_| ErrorOperacionMundo::EstadoGrupoInconsistente)?;
                        relaciones_virtuales.push(Relacion {
                            id,
                            tipo: TipoRelacion::SalvadoPor,
                            origen,
                            destino,
                            mercancia: None,
                        });
                        por_actor[actor.indice().unwrap()].push(id);
                        por_actor[rescatador.indice().unwrap()].push(id);
                    }
                    if cambio {
                        cambios.push(CambioConfirmado::RescateConfirmado {
                            actor,
                            captor,
                            rescatador,
                        });
                    }
                }
                OperacionMundo::RegistrarCautiverio { actor, captor: amo } => {
                    for id in [actor, amo] {
                        let actual = resolver_actor(&actores_virtuales, id)
                            .ok_or(ErrorOperacionMundo::ActorDesconocido { actor: id })?;
                        if actual
                            .caracteristicas
                            .iter()
                            .any(|c| c.como_str() == "muerto")
                        {
                            return Err(ErrorOperacionMundo::EstadoGrupoInconsistente);
                        }
                    }
                    if actor == amo {
                        return Err(ErrorOperacionMundo::EstadoGrupoInconsistente);
                    }
                    let origen_actor = ExtremoRelacion::Actor(actor);
                    if !relaciones_virtuales
                        .iter()
                        .any(|r| r.origen == origen_actor && r.tipo.ubica())
                    {
                        let lugar = colectivos::ubicacion(
                            resolver_actor(&actores_virtuales, actor).unwrap().ubicacion,
                            &colectivos_virtuales,
                        )
                        .ok_or(ErrorOperacionMundo::EstadoGrupoInconsistente)?;
                        situar_relacion(
                            &mut relaciones_virtuales,
                            origen_actor,
                            ExtremoRelacion::Lugar(lugar),
                        )?;
                        espacial = true;
                    }
                    let origen = ExtremoRelacion::Actor(actor);
                    let destino = ExtremoRelacion::Actor(amo);
                    // Un preso lo es de una sola persona: cambia de captor.
                    if quitar_relaciones(&mut relaciones_virtuales, |r| {
                        r.tipo == TipoRelacion::PrisioneroDe
                            && r.origen == origen
                            && r.destino != destino
                    }) {
                        espacial = true;
                    }
                    if let Some(r) = relaciones_virtuales.iter_mut().find(|r| {
                        r.tipo == TipoRelacion::LiberadoDe
                            && r.origen == origen
                            && r.destino == destino
                    }) {
                        r.tipo = TipoRelacion::PrisioneroDe;
                        cambios.push(CambioConfirmado::CautiverioRegistrado { actor, captor: amo });
                    }
                    if !relaciones_virtuales.iter().any(|r| {
                        r.tipo == TipoRelacion::PrisioneroDe
                            && r.origen == origen
                            && r.destino == destino
                    }) {
                        let id = IdRelacion::desde_posicion(relaciones_virtuales.len())
                            .map_err(|_| ErrorOperacionMundo::EstadoGrupoInconsistente)?;
                        relaciones_virtuales.push(Relacion {
                            id,
                            tipo: TipoRelacion::PrisioneroDe,
                            origen,
                            destino,
                            mercancia: None,
                        });
                        por_actor[actor.indice().unwrap()].push(id);
                        por_actor[amo.indice().unwrap()].push(id);
                        cambios.push(CambioConfirmado::CautiverioRegistrado { actor, captor: amo });
                    }
                }
                OperacionMundo::RegistrarEsclavitud { actor, amo } => {
                    for id in [actor, amo] {
                        if resolver_actor(&actores_virtuales, id).is_none() {
                            return Err(ErrorOperacionMundo::ActorDesconocido { actor: id });
                        }
                    }
                    if actor == amo {
                        return Err(ErrorOperacionMundo::EstadoGrupoInconsistente);
                    }
                    let origen = ExtremoRelacion::Actor(actor);
                    let destino = ExtremoRelacion::Actor(amo);
                    if !relaciones_virtuales.iter().any(|r| {
                        r.tipo == TipoRelacion::EsclavoDe
                            && r.origen == origen
                            && r.destino == destino
                    }) {
                        let id = IdRelacion::desde_posicion(relaciones_virtuales.len())
                            .map_err(|_| ErrorOperacionMundo::EstadoGrupoInconsistente)?;
                        relaciones_virtuales.push(Relacion {
                            id,
                            tipo: TipoRelacion::EsclavoDe,
                            origen,
                            destino,
                            mercancia: None,
                        });
                        por_actor[actor.indice().unwrap()].push(id);
                        por_actor[amo.indice().unwrap()].push(id);
                        cambios.push(CambioConfirmado::EsclavitudRegistrada { actor, amo });
                    }
                }
                OperacionMundo::Liberar { actor, escapa } => {
                    if resolver_actor(&actores_virtuales, actor).is_none() {
                        return Err(ErrorOperacionMundo::ActorDesconocido { actor });
                    }
                    let origen = ExtremoRelacion::Actor(actor);
                    let duenos: Vec<_> = relaciones_virtuales
                        .iter()
                        .filter(|r| {
                            r.origen == origen
                                && matches!(
                                    r.tipo,
                                    TipoRelacion::PrisioneroDe | TipoRelacion::EsclavoDe
                                )
                        })
                        .map(|r| r.destino)
                        .collect();
                    if !duenos.is_empty() {
                        // Si alguien lo llevaba, queda donde estaba.
                        let lugar = resolver_ubicacion(
                            origen,
                            &mapa_ubicaciones(&relaciones_virtuales),
                            &actores_virtuales,
                            &colectivos_virtuales,
                        );
                        if let Some(lugar) = lugar
                            && relaciones_virtuales
                                .iter()
                                .any(|r| r.origen == origen && r.tipo == TipoRelacion::LlevadoPor)
                        {
                            situar_relacion(
                                &mut relaciones_virtuales,
                                origen,
                                ExtremoRelacion::Lugar(lugar),
                            )?;
                            resolver_actor_mut(&mut actores_virtuales, actor)
                                .ok_or(ErrorOperacionMundo::ActorDesconocido { actor })?
                                .ubicacion = UbicacionActor::EnLugar(lugar);
                        }
                        quitar_relaciones(&mut relaciones_virtuales, |r| {
                            r.origen == origen
                                && matches!(
                                    r.tipo,
                                    TipoRelacion::PrisioneroDe | TipoRelacion::EsclavoDe
                                )
                        });
                        let queda = duenos.iter().filter(|_| !escapa).copied();
                        for dueno in queda {
                            crear_relacion(
                                &mut relaciones_virtuales,
                                TipoRelacion::LiberadoDe,
                                origen,
                                dueno,
                                None,
                            )?;
                        }
                        espacial = true;
                        cambios.push(CambioConfirmado::ActorLiberado { actor });
                    }
                }
                OperacionMundo::CrearRelacion {
                    tipo,
                    origen,
                    destino,
                    mercancia,
                } => {
                    self.validar_relacion_de_evento(tipo, origen, destino)?;
                    let region = |e| {
                        matches!(e, ExtremoRelacion::Lugar(l)
                            if resolver_lugar(&lugares_virtuales, l).is_some_and(Lugar::es_region))
                    };
                    let valida = match tipo {
                        TipoRelacion::Vende => mercancia
                            .as_deref()
                            .is_some_and(|m| !m.is_empty() && m.trim() == m),
                        TipoRelacion::Conectado => !region(origen) && !region(destino),
                        TipoRelacion::Abarca => region(origen),
                        _ => true,
                    };
                    if !valida || (mercancia.is_some() && tipo != TipoRelacion::Vende) {
                        return Err(ErrorOperacionMundo::ExtremosIncompatibles { tipo });
                    }
                    // Un objeto tiene un solo dueño: crear la relación lo
                    // cambia.
                    if tipo == TipoRelacion::PerteneceA
                        && quitar_relaciones(&mut relaciones_virtuales, |r| {
                            r.tipo == tipo && r.origen == origen && r.destino != destino
                        })
                    {
                        espacial = true;
                    }
                    if crear_relacion(&mut relaciones_virtuales, tipo, origen, destino, mercancia)?
                    {
                        espacial = true;
                        cambios.push(CambioConfirmado::RelacionCreada {
                            tipo,
                            origen,
                            destino,
                        });
                    }
                }
                OperacionMundo::QuitarRelacion {
                    tipo,
                    origen,
                    destino,
                    mercancia,
                } => {
                    self.validar_relacion_de_evento(tipo, origen, destino)?;
                    if quitar_relaciones(&mut relaciones_virtuales, |r| {
                        r.une(tipo, origen, destino)
                            && (mercancia.is_none() || r.mercancia == mercancia)
                    }) {
                        espacial = true;
                        cambios.push(CambioConfirmado::RelacionQuitada {
                            tipo,
                            origen,
                            destino,
                        });
                    }
                }
                OperacionMundo::CambiarCaracteristicaElemento {
                    elemento,
                    caracteristica,
                    presente,
                } => {
                    let conjunto = match elemento {
                        ExtremoRelacion::Lugar(id) => id
                            .indice()
                            .and_then(|i| lugares_virtuales.get_mut(i))
                            .map(|l| &mut l.caracteristicas),
                        ExtremoRelacion::Objeto(id) => id
                            .indice()
                            .and_then(|i| objetos_virtuales.get_mut(i))
                            .map(|o| &mut o.caracteristicas),
                        ExtremoRelacion::Actor(id) => {
                            resolver_actor_mut(&mut actores_virtuales, id)
                                .map(|a| &mut a.caracteristicas)
                        }
                        ExtremoRelacion::Colectivo(_)
                        | ExtremoRelacion::Concepto(_)
                        | ExtremoRelacion::Evento(_) => None,
                    }
                    .ok_or(ErrorOperacionMundo::ElementoDesconocido { elemento })?;
                    let cambio = if presente {
                        conjunto.insert(caracteristica.clone())
                    } else {
                        conjunto.remove(&caracteristica)
                    };
                    if cambio {
                        cambios.push(CambioConfirmado::CaracteristicaElementoCambiada {
                            elemento,
                            caracteristica,
                            presente,
                        });
                    }
                }
                OperacionMundo::RegistrarEnemistad { actor, enemigo } => {
                    for id in [actor, enemigo] {
                        if resolver_actor(&actores_virtuales, id).is_none() {
                            return Err(ErrorOperacionMundo::ActorDesconocido { actor: id });
                        }
                    }
                    if actor == enemigo {
                        return Err(ErrorOperacionMundo::EstadoGrupoInconsistente);
                    }
                    let origen = ExtremoRelacion::Actor(actor);
                    let destino = ExtremoRelacion::Actor(enemigo);
                    if !relaciones_virtuales.iter().any(|r| {
                        r.tipo == TipoRelacion::EnemigoDe
                            && ((r.origen == origen && r.destino == destino)
                                || (r.origen == destino && r.destino == origen))
                    }) {
                        let id = IdRelacion::desde_posicion(relaciones_virtuales.len())
                            .map_err(|_| ErrorOperacionMundo::EstadoGrupoInconsistente)?;
                        relaciones_virtuales.push(Relacion {
                            id,
                            tipo: TipoRelacion::EnemigoDe,
                            origen,
                            destino,
                            mercancia: None,
                        });
                        por_actor[actor.indice().unwrap()].push(id);
                        por_actor[enemigo.indice().unwrap()].push(id);
                        cambios.push(CambioConfirmado::EnemistadRegistrada { actor, enemigo });
                    }
                }
                OperacionMundo::RegistrarConocimiento { actor, lugar } => {
                    let ai = actor
                        .indice()
                        .filter(|&i| actores_virtuales.get(i).is_some_and(|a| a.id == actor))
                        .ok_or(ErrorOperacionMundo::ActorDesconocido { actor })?;
                    let li = lugar
                        .indice()
                        .filter(|&i| self.lugares.get(i).is_some_and(|l| l.id == lugar))
                        .ok_or(ErrorOperacionMundo::DestinoDesconocido { destino: lugar })?;
                    if conocidos[ai].binary_search(&lugar).is_err() {
                        let id = IdRelacion::desde_posicion(relaciones_virtuales.len())
                            .map_err(|_| ErrorOperacionMundo::EstadoGrupoInconsistente)?;
                        relaciones_virtuales.push(Relacion {
                            mercancia: None,
                            id,
                            tipo: TipoRelacion::Conoce,
                            origen: ExtremoRelacion::Actor(actor),
                            destino: ExtremoRelacion::Lugar(lugar),
                        });
                        por_actor[ai].push(id);
                        por_lugar[li].push(id);
                        conocidos[ai].push(lugar);
                        conocidos[ai].sort_unstable();
                        cambios.push(CambioConfirmado::ConocimientoRegistrado { actor, lugar });
                    }
                }
                colectiva => {
                    espacial = true;
                    colectivos::aplicar(
                        colectiva,
                        &mut actores_virtuales,
                        &mut colectivos_virtuales,
                        &self.lugares,
                        self.actor_jugador,
                        grupos_virtuales
                            .get(&self.actor_jugador)
                            .unwrap_or(&GRUPO_VACIO),
                        &mut cambios,
                    )?
                }
            }
            colectivos::limpiar_lideres(&mut colectivos_virtuales, &actores_virtuales);
        }
        for (antes, despues) in self.actores.iter().zip(&actores_virtuales) {
            if antes.ubicacion != despues.ubicacion
                && let Some(r) = relaciones_virtuales.iter_mut().find(|r| {
                    r.origen == ExtremoRelacion::Actor(despues.id)
                        && matches!(r.tipo, TipoRelacion::GuardadoEn | TipoRelacion::ApresadoEn)
                })
            {
                match despues.ubicacion {
                    UbicacionActor::EnLugar(l) => r.destino = ExtremoRelacion::Lugar(l),
                    UbicacionActor::EnColectivo(c) => r.destino = ExtremoRelacion::Colectivo(c),
                    UbicacionActor::FueraDelEscenario => {
                        return Err(ErrorOperacionMundo::EstadoGrupoInconsistente);
                    }
                }
                espacial = true;
            }
        }
        if ajustar_encierros(&mut relaciones_virtuales) {
            espacial = true;
        }
        // Un preso no va con nadie.
        for grupo in grupos_virtuales.values_mut() {
            grupo
                .integrantes
                .retain(|&a| !preso_en(&relaciones_virtuales, a));
        }
        // Si el que encabeza muere o cae preso, el grupo se deshace: cada uno
        // queda donde está (diseño «fichas que valen», §3.1).
        grupos_virtuales.retain(|&lider, grupo| {
            let sigue = !grupo.integrantes.is_empty()
                && resolver_actor(&actores_virtuales, lider)
                    .is_some_and(|a| !a.caracteristicas().any(|c| c.como_str() == "muerto"))
                && !preso_en(&relaciones_virtuales, lider);
            if !sigue && !grupo.integrantes.is_empty() {
                cambios.push(CambioConfirmado::GrupoDeshecho { lider });
            }
            sigue
        });
        let mut candidato = self.clone();
        candidato.actor_jugador = jugador;
        candidato.miembros_por_colectivo =
            colectivos::indexar(&actores_virtuales, colectivos_virtuales.len());
        candidato.colectivos = colectivos_virtuales;

        candidato.variables_globales = globales;
        candidato.actores = actores_virtuales;
        candidato.grupos = grupos_virtuales;
        candidato.lugares = lugares_virtuales;
        candidato.objetos = objetos_virtuales;
        candidato.relaciones = relaciones_virtuales;
        let cambian_rutas = cambios.iter().any(|c| match c {
            CambioConfirmado::RelacionCreada { tipo, .. }
            | CambioConfirmado::RelacionQuitada { tipo, .. } => {
                matches!(tipo, TipoRelacion::Conectado | TipoRelacion::Vende)
            }
            CambioConfirmado::CaracteristicaElementoCambiada {
                elemento: ExtremoRelacion::Lugar(_),
                ..
            } => true,
            _ => false,
        });
        if cambian_rutas {
            candidato.rutas = Rutas::calcular(&candidato.lugares, &candidato.relaciones);
        }
        candidato
            .relaciones_por_evento
            .resize_with(eventos.len(), Vec::new);
        candidato.eventos = eventos;
        candidato.viajes = viajes;
        candidato.asedios = asedios;
        candidato.ordenes = ordenes;
        candidato.relaciones_por_actor = por_actor;
        candidato.relaciones_por_lugar = por_lugar;
        candidato.lugares_conocidos_por_actor = conocidos;
        if espacial {
            candidato.actualizar_indices_ubicacion()?;
        }
        *self = candidato;
        Ok(CambiosConfirmados { cambios })
    }
}

/// Provisional privado: se instala bajo la exclusión de la Partida, sin callbacks.
pub struct MundoPreparado {
    mundo: Mundo,
}
impl MundoPreparado {
    pub fn mundo(&self) -> &Mundo {
        &self.mundo
    }
    pub fn confirmar(self, mundo: &mut Mundo) {
        *mundo = self.mundo;
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TrasladoConfirmado {
    pub actores: Vec<IdActor>,
    pub origen: IdLugar,
    pub destino: IdLugar,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OperacionMundo {
    /// Un NPC o un colectivo decide viajar. Deja el viaje que estaba haciendo;
    /// si ya está en ese lugar, se queda. Parte con [`Mundo::partir`].
    EmprenderViaje {
        viajero: ExtremoRelacion,
        destino: IdLugar,
        desde: Fecha,
    },
    /// Se queda donde está.
    SuspenderViaje {
        viajero: ExtremoRelacion,
    },
    /// El que encabeza una compañía asedia la ciudad donde está. Empieza con
    /// [`Mundo::empezar_asedio`]; si ya la asedia, no hace nada.
    Asediar {
        quien: IdActor,
        lugar: IdLugar,
        nombre: IdNombreEvento,
        /// Para quién; sin él, para aquel a quien sirve.
        ordena: Option<IdActor>,
        desde: Fecha,
    },
    /// Alguien le da una orden a quien está a su servicio. Reemplaza la que
    /// estaba cumpliendo.
    Ordenar {
        de: IdActor,
        a: IdActor,
        encargo: Encargo,
        desde: Fecha,
    },
    /// Cómo termina el asedio que lleva esa persona o que sufre ese lugar.
    DecidirAsedio {
        de: ExtremoRelacion,
        fin: FinAsedio,
    },
    /// Empieza un evento en el mundo. Si ya está ocurriendo, no hace nada.
    EmpezarEvento {
        nombre: IdNombreEvento,
    },
    /// Termina el que está ocurriendo con ese nombre, si hay uno.
    TerminarEvento {
        nombre: IdNombreEvento,
        como: Option<String>,
    },
    /// La partida sigue con otro personaje, vivo y en el mapa.
    CambiarJugador {
        actor: IdActor,
    },
    SituarElemento {
        elemento: ExtremoRelacion,
        destino: ExtremoRelacion,
    },

    ConfirmarRescate {
        actor: IdActor,
        captor: IdActor,
        rescatador: IdActor,
    },
    RegistrarCautiverio {
        actor: IdActor,
        captor: IdActor,
    },
    RegistrarEsclavitud {
        actor: IdActor,
        amo: IdActor,
    },
    /// Deja de ser prisionero o esclavo de quien sea. El que escapa no queda
    /// `LiberadoDe` nadie.
    Liberar {
        actor: IdActor,
        escapa: bool,
    },
    /// Solo las relaciones que [`TipoRelacion::cambia_por_evento`] permite.
    /// `mercancia`, solo para lo que un lugar le vende a otro.
    CrearRelacion {
        tipo: TipoRelacion,
        origen: ExtremoRelacion,
        destino: ExtremoRelacion,
        mercancia: Option<String>,
    },
    /// Sin `mercancia`, quita todas las ventas entre esos dos lugares.
    QuitarRelacion {
        tipo: TipoRelacion,
        origen: ExtremoRelacion,
        destino: ExtremoRelacion,
        mercancia: Option<String>,
    },
    /// Da o quita una característica a un actor, un lugar o un objeto.
    CambiarCaracteristicaElemento {
        elemento: ExtremoRelacion,
        caracteristica: Caracteristica,
        presente: bool,
    },
    /// `actor` pasa a ir en el grupo que encabeza `lider`, o en el que va
    /// `lider` si va con otro.
    IncorporarCompanero {
        actor: IdActor,
        lider: IdActor,
    },
    IngresarActorEnColectivo {
        actor: IdActor,
        colectivo: IdColectivo,
    },
    IngresarGrupoEnColectivo {
        colectivo: IdColectivo,
    },
    SalirActorDeColectivo {
        actor: IdActor,
        colectivo: IdColectivo,
    },
    SalirGrupoDeColectivo {
        colectivo: IdColectivo,
    },
    TrasladarColectivo {
        colectivo: IdColectivo,
        destino: IdLugar,
    },
    EstablecerLiderColectivo {
        colectivo: IdColectivo,
        lider: Option<IdActor>,
    },
    EstablecerGlobal {
        clave: ClaveVariableGlobal,
        valor: ValorVariableGlobal,
    },
    SepararCompanero {
        actor: IdActor,
        lugar: IdLugar,
    },
    /// El actor pasa a ser `EnemigoDe` el otro, si no lo era (contrato 15,
    /// 4.18).
    RegistrarEnemistad {
        actor: IdActor,
        enemigo: IdActor,
    },
    RegistrarConocimiento {
        actor: IdActor,
        lugar: IdLugar,
    },
    Trasladar {
        actor: IdActor,
        destino: IdLugar,
    },
    AnadirCaracteristicaActor {
        actor: IdActor,
        caracteristica: Caracteristica,
    },
    QuitarCaracteristicaActor {
        actor: IdActor,
        caracteristica: Caracteristica,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LoteOperaciones {
    operaciones: Vec<OperacionMundo>,
}

impl LoteOperaciones {
    pub fn nuevo(operaciones: Vec<OperacionMundo>) -> Result<Self, ErrorOperacionMundo> {
        if operaciones.is_empty() {
            return Err(ErrorOperacionMundo::LoteVacio);
        }
        Ok(Self { operaciones })
    }

    pub fn uno(operacion: OperacionMundo) -> Self {
        Self {
            operaciones: vec![operacion],
        }
    }

    pub fn operaciones(&self) -> &[OperacionMundo] {
        &self.operaciones
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CambiosConfirmados {
    cambios: Vec<CambioConfirmado>,
}

impl CambiosConfirmados {
    pub fn como_slice(&self) -> &[CambioConfirmado] {
        &self.cambios
    }

    pub fn en_vec(self) -> Vec<CambioConfirmado> {
        self.cambios
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CambioConfirmado {
    EventoEmpezado {
        evento: IdEvento,
    },
    EventoTerminado {
        evento: IdEvento,
    },
    ElementoSituado {
        elemento: ExtremoRelacion,
        destino: ExtremoRelacion,
    },

    RescateConfirmado {
        actor: IdActor,
        captor: IdActor,
        rescatador: IdActor,
    },
    CautiverioRegistrado {
        actor: IdActor,
        captor: IdActor,
    },
    CompaneroIncorporado {
        actor: IdActor,
        lider: IdActor,
    },
    ActorLiberado {
        actor: IdActor,
    },
    RelacionCreada {
        tipo: TipoRelacion,
        origen: ExtremoRelacion,
        destino: ExtremoRelacion,
    },
    RelacionQuitada {
        tipo: TipoRelacion,
        origen: ExtremoRelacion,
        destino: ExtremoRelacion,
    },
    CaracteristicaElementoCambiada {
        elemento: ExtremoRelacion,
        caracteristica: Caracteristica,
        presente: bool,
    },
    /// El que encabezaba murió o cayó preso; cada integrante quedó donde
    /// estaba.
    GrupoDeshecho {
        lider: IdActor,
    },
    PertenenciaColectivaCambiada {
        actores: Vec<IdActor>,
        colectivo: IdColectivo,
        ingreso: bool,
    },
    ColectivoTrasladado {
        colectivo: IdColectivo,
        origen: IdLugar,
        destino: IdLugar,
    },
    LiderColectivoCambiado {
        colectivo: IdColectivo,
        lider: Option<IdActor>,
    },
    GlobalEstablecida {
        clave: ClaveVariableGlobal,
        valor: ValorVariableGlobal,
    },
    CompaneroSeparado {
        actor: IdActor,
        lugar: IdLugar,
    },
    EsclavitudRegistrada {
        actor: IdActor,
        amo: IdActor,
    },
    EnemistadRegistrada {
        actor: IdActor,
        enemigo: IdActor,
    },
    ConocimientoRegistrado {
        actor: IdActor,
        lugar: IdLugar,
    },
    ActoresTrasladados {
        actores: Vec<IdActor>,
        origen: IdLugar,
        destino: IdLugar,
    },
    CaracteristicaActorAnadida {
        actor: IdActor,
        caracteristica: Caracteristica,
    },
    CaracteristicaActorQuitada {
        actor: IdActor,
        caracteristica: Caracteristica,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ErrorOperacionMundo {
    ActorIncorporado {
        actor: IdActor,
    },
    ColectivoDesconocido {
        colectivo: IdColectivo,
    },
    PertenenciaIncompatible,
    LugarColectivoInvalido,
    LiderColectivoInvalido,
    TipoGlobalIncompatible,
    ActorFueraDelEscenario {
        actor: IdActor,
    },
    /// Hace falta encabezar una compañía que esté ahí, y que la ciudad sea de
    /// otro.
    AsedioImposible {
        quien: IdActor,
        lugar: IdLugar,
    },
    /// No está a su servicio, no está en condiciones, o no tiene con qué.
    OrdenImposible {
        de: IdActor,
        a: IdActor,
    },
    LoteVacio,
    ActorDesconocido {
        actor: IdActor,
    },
    DestinoDesconocido {
        destino: IdLugar,
    },
    DestinoEsLugarActual {
        lugar: IdLugar,
    },
    IntegranteGrupoNoPuedeTrasladarseSolo {
        actor: IdActor,
    },
    ActorPreso {
        actor: IdActor,
    },
    /// Tiene su propio efecto, o no cambia durante la partida.
    RelacionConReglasPropias {
        tipo: TipoRelacion,
    },
    ExtremosIncompatibles {
        tipo: TipoRelacion,
    },
    ElementoDesconocido {
        elemento: ExtremoRelacion,
    },
    EstadoGrupoInconsistente,
}

impl Display for ErrorOperacionMundo {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "no se pudo aplicar el lote del Mundo: {self:?}")
    }
}

impl Error for ErrorOperacionMundo {}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ErrorConstruirMundo {
    ObjetoInvalido {
        posicion: usize,
    },
    UbicacionElementoInvalida,

    ColectivoInvalido {
        detalle: String,
    },
    JugadorFueraDelEscenario {
        actor: IdActor,
    },
    IntegranteGrupoFueraDelEscenario {
        actor: IdActor,
    },
    ProgenitorMultiplicado {
        actor: IdActor,
        tipo: TipoRelacion,
    },
    ProgenitoresNoDistintos {
        actor: IdActor,
        progenitor: IdActor,
    },
    CicloAscendencia {
        actores: Vec<IdActor>,
    },
    SinLugares,
    SinActores,
    PosicionLugarFueraDeRango {
        posicion: usize,
    },
    PosicionConceptoFueraDeRango {
        posicion: usize,
    },
    PosicionActorFueraDeRango {
        posicion: usize,
    },
    IdLugarNoCanonico {
        posicion: usize,
        esperado: IdLugar,
        encontrado: IdLugar,
    },
    IdActorNoCanonico {
        posicion: usize,
        esperado: IdActor,
        encontrado: IdActor,
    },
    CaracteristicaLugarDuplicada {
        lugar: IdLugar,
        caracteristica: Caracteristica,
    },
    CaracteristicaActorDuplicada {
        actor: IdActor,
        caracteristica: Caracteristica,
    },
    LugarDeActorDesconocido {
        actor: IdActor,
        lugar: IdLugar,
    },
    ActorJugadorDesconocido {
        actor: IdActor,
    },
    JugadorIncluidoEnGrupo {
        actor: IdActor,
    },
    IntegranteGrupoDuplicado {
        actor: IdActor,
    },
    IntegranteGrupoDesconocido {
        actor: IdActor,
    },
    IntegranteGrupoSeparado {
        actor: IdActor,
        lugar_actor: IdLugar,
        lugar_jugador: IdLugar,
    },
    VariableGlobalDuplicada {
        clave: ClaveVariableGlobal,
    },
    PosicionRelacionFueraDeRango {
        posicion: usize,
    },
    ExtremoRelacionDesconocido {
        posicion: usize,
        extremo: ExtremoRelacion,
    },
    ExtremosRelacionIncompatibles {
        posicion: usize,
        tipo: TipoRelacion,
        origen: ExtremoRelacion,
        destino: ExtremoRelacion,
    },
    ConexionConRegion {
        posicion: usize,
        lugar: IdLugar,
    },
    OrigenAbarcaNoEsRegion {
        posicion: usize,
        lugar: IdLugar,
    },
    RelacionReflexiva {
        posicion: usize,
        tipo: TipoRelacion,
        extremo: ExtremoRelacion,
    },
    MercanciaRelacionInvalida {
        posicion: usize,
    },
    RelacionDuplicada {
        posicion: usize,
        primera: IdRelacion,
    },
}

impl Display for ErrorConstruirMundo {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "no se pudo construir el Mundo: {self:?}")
    }
}

impl Error for ErrorConstruirMundo {}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ErrorTraslado {
    ActorIncorporado { actor: IdActor },
    ActorFueraDelEscenario { actor: IdActor },
    ActorDesconocido { actor: IdActor },
    DestinoDesconocido { destino: IdLugar },
    DestinoEsLugarActual { lugar: IdLugar },
    IntegranteGrupoNoPuedeTrasladarseSolo { actor: IdActor },
    EstadoInconsistente,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ErrorConsultaRelacion {
    ActorDesconocido { actor: IdActor },
    LugarDesconocido { lugar: IdLugar },
}

impl Display for ErrorConsultaRelacion {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "no se pudo consultar la Relación: {self:?}")
    }
}

impl Error for ErrorConsultaRelacion {}

impl Display for ErrorTraslado {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "no se pudo trasladar: {self:?}")
    }
}

impl Error for ErrorTraslado {}

// Los Actores son canónicos y todos los extremos ya fueron resueltos por
// Mundo::nuevo antes de construir estos índices. Sus índices son posiciones
// válidas de los vectores siguientes; los expect expresan esa invariante interna.
fn construir_parentesco(
    actores: &[Actor],
    relaciones: &[Relacion],
) -> Result<(Vec<Progenitores>, Vec<Vec<IdActor>>), ErrorConstruirMundo> {
    let mut padres = vec![Progenitores::default(); actores.len()];
    let mut hijos = vec![Vec::new(); actores.len()];
    for relacion in relaciones {
        if !matches!(relacion.tipo, TipoRelacion::Padre | TipoRelacion::Madre) {
            continue;
        }
        let (ExtremoRelacion::Actor(actor), ExtremoRelacion::Actor(progenitor)) =
            relacion.extremos()
        else {
            unreachable!("los extremos parentales fueron validados");
        };
        let p = &mut padres[actor.indice().expect("Actor validado")];
        let lugar = if relacion.tipo == TipoRelacion::Padre {
            &mut p.padre
        } else {
            &mut p.madre
        };
        if lugar.replace(progenitor).is_some() {
            return Err(ErrorConstruirMundo::ProgenitorMultiplicado {
                actor,
                tipo: relacion.tipo,
            });
        }
        if p.padre.is_some() && p.padre == p.madre {
            return Err(ErrorConstruirMundo::ProgenitoresNoDistintos { actor, progenitor });
        }
        hijos[progenitor.indice().expect("progenitor validado")].push(actor);
    }
    let mut colores = vec![0u8; actores.len()];
    for raiz in 0..actores.len() {
        if colores[raiz] != 0 {
            continue;
        }
        colores[raiz] = 1;
        let mut pila = vec![(raiz, 0usize)];
        while let Some(&(nodo, siguiente)) = pila.last() {
            if siguiente == 2 {
                colores[nodo] = 2;
                pila.pop();
                continue;
            }
            if let Some(tope) = pila.last_mut() {
                tope.1 += 1;
            }
            let Some(padre) = [padres[nodo].padre, padres[nodo].madre][siguiente] else {
                continue;
            };
            let indice = padre.indice().expect("progenitor validado");
            match colores[indice] {
                0 => {
                    colores[indice] = 1;
                    pila.push((indice, 0));
                }
                1 => {
                    let inicio = pila
                        .iter()
                        .position(|&(i, _)| i == indice)
                        .expect("un nodo en curso está en la pila");
                    let mut recorrido = pila[inicio..]
                        .iter()
                        .map(|&(i, _)| actores[i].id)
                        .collect::<Vec<_>>();
                    recorrido.push(padre);
                    return Err(ErrorConstruirMundo::CicloAscendencia { actores: recorrido });
                }
                _ => {}
            }
        }
    }
    for lista in &mut hijos {
        lista.sort_unstable();
    }
    Ok((padres, hijos))
}

fn es_lower_camel_case(valor: &str) -> bool {
    let mut bytes = valor.bytes();
    matches!(bytes.next(), Some(inicial) if inicial.is_ascii_lowercase())
        && bytes.all(|byte| byte.is_ascii_alphabetic())
}

fn conjunto_caracteristicas(
    caracteristicas: Vec<Caracteristica>,
) -> Result<BTreeSet<Caracteristica>, Caracteristica> {
    let mut resultado = BTreeSet::new();
    for caracteristica in caracteristicas {
        if !resultado.insert(caracteristica.clone()) {
            return Err(caracteristica);
        }
    }
    Ok(resultado)
}

fn resolver_actor(actores: &[Actor], id: IdActor) -> Option<&Actor> {
    actores.get(id.indice()?).filter(|actor| actor.id == id)
}

fn resolver_actor_mut(actores: &mut [Actor], id: IdActor) -> Option<&mut Actor> {
    actores.get_mut(id.indice()?).filter(|actor| actor.id == id)
}

fn trasladar_en_estado(
    actores_estado: &mut [Actor],
    lugares: &[Lugar],
    grupos: &BTreeMap<IdActor, Grupo>,
    actor: IdActor,
    destino: IdLugar,
) -> Result<TrasladoConfirmado, ErrorOperacionMundo> {
    let indice_actor = actor
        .indice()
        .filter(|&indice| {
            actores_estado
                .get(indice)
                .is_some_and(|actual| actual.id == actor)
        })
        .ok_or(ErrorOperacionMundo::ActorDesconocido { actor })?;
    if resolver_lugar(lugares, destino).is_none() {
        return Err(ErrorOperacionMundo::DestinoDesconocido { destino });
    }
    if matches!(
        actores_estado[indice_actor].ubicacion,
        UbicacionActor::EnColectivo(_)
    ) {
        return Err(ErrorOperacionMundo::ActorIncorporado { actor });
    }
    let origen = actores_estado[indice_actor]
        .lugar_directo()
        .ok_or(ErrorOperacionMundo::ActorFueraDelEscenario { actor })?;
    if resolver_lugar(lugares, origen).is_none() {
        return Err(ErrorOperacionMundo::EstadoGrupoInconsistente);
    }
    if destino == origen {
        return Err(ErrorOperacionMundo::DestinoEsLugarActual { lugar: origen });
    }
    if lider_en(grupos, actor).is_some() {
        return Err(ErrorOperacionMundo::IntegranteGrupoNoPuedeTrasladarseSolo { actor });
    }

    // El que encabeza lleva a su grupo, sea el jugador o un NPC.
    let integrantes = grupos.get(&actor).map_or(&[][..], |g| &g.integrantes[..]);
    let mut actores = Vec::with_capacity(integrantes.len() + 1);
    actores.push(actor);
    actores.extend(integrantes.iter().copied());

    let mut indices = Vec::with_capacity(actores.len());
    let mut vistos = BTreeSet::new();
    for &id in &actores {
        if !vistos.insert(id) {
            return Err(ErrorOperacionMundo::EstadoGrupoInconsistente);
        }
        let Some(indice) = id.indice() else {
            return Err(ErrorOperacionMundo::EstadoGrupoInconsistente);
        };
        let Some(actual) = actores_estado.get(indice) else {
            return Err(ErrorOperacionMundo::EstadoGrupoInconsistente);
        };
        if actual.id != id || actual.lugar_directo() != Some(origen) {
            return Err(ErrorOperacionMundo::EstadoGrupoInconsistente);
        }
        indices.push(indice);
    }

    for indice in indices {
        actores_estado[indice].ubicacion = UbicacionActor::EnLugar(destino);
    }

    Ok(TrasladoConfirmado {
        actores,
        origen,
        destino,
    })
}

fn error_operacion_como_traslado(error: ErrorOperacionMundo) -> ErrorTraslado {
    match error {
        ErrorOperacionMundo::ActorIncorporado { actor } => {
            ErrorTraslado::ActorIncorporado { actor }
        }
        ErrorOperacionMundo::ActorFueraDelEscenario { actor } => {
            ErrorTraslado::ActorFueraDelEscenario { actor }
        }
        ErrorOperacionMundo::ActorDesconocido { actor } => {
            ErrorTraslado::ActorDesconocido { actor }
        }
        ErrorOperacionMundo::DestinoDesconocido { destino } => {
            ErrorTraslado::DestinoDesconocido { destino }
        }
        ErrorOperacionMundo::DestinoEsLugarActual { lugar } => {
            ErrorTraslado::DestinoEsLugarActual { lugar }
        }
        ErrorOperacionMundo::IntegranteGrupoNoPuedeTrasladarseSolo { actor } => {
            ErrorTraslado::IntegranteGrupoNoPuedeTrasladarseSolo { actor }
        }
        ErrorOperacionMundo::TipoGlobalIncompatible
        | ErrorOperacionMundo::LoteVacio
        | ErrorOperacionMundo::EstadoGrupoInconsistente => ErrorTraslado::EstadoInconsistente,
        _ => ErrorTraslado::EstadoInconsistente,
    }
}

fn resolver_lugar(lugares: &[Lugar], id: IdLugar) -> Option<&Lugar> {
    lugares.get(id.indice()?).filter(|lugar| lugar.id == id)
}

fn error_tipo(
    clave: &ClaveVariableGlobal,
    esperado: TipoVariableGlobal,
    encontrado: &ValorVariableGlobal,
) -> ErrorConsultaVariableGlobal {
    ErrorConsultaVariableGlobal::TipoIncompatible {
        clave: clave.clone(),
        esperado,
        encontrado: encontrado.tipo(),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::Mes;

    #[test]
    fn pertenece_a_va_de_un_objeto_a_un_actor() {
        let objeto = ExtremoRelacion::Objeto(IdObjeto::desde_posicion(0).unwrap());
        let actor = ExtremoRelacion::Actor(id_actor(0));
        let lugar = ExtremoRelacion::Lugar(id_lugar(0));
        let admite = |o, d| TipoRelacion::PerteneceA.admite_extremos(o, d);
        assert!(admite(objeto, actor));
        assert!(!admite(actor, objeto));
        assert!(!admite(actor, actor));
        assert!(!admite(objeto, lugar));
    }

    fn id_actor(posicion: usize) -> IdActor {
        IdActor::desde_posicion(posicion).expect("ID de prueba válido")
    }

    fn id_lugar(posicion: usize) -> IdLugar {
        IdLugar::desde_posicion(posicion).expect("ID de prueba válido")
    }

    fn caracteristica(valor: &str) -> Caracteristica {
        Caracteristica::nueva(valor.to_owned()).expect("Característica de prueba válida")
    }

    fn clave(valor: &str) -> ClaveVariableGlobal {
        ClaveVariableGlobal::nueva(valor.to_owned()).expect("clave de prueba válida")
    }

    fn datos_familia() -> DatosInicialesMundo {
        let mut datos = datos_validos();
        for i in 3..9 {
            datos.actores.push(ActorInicial {
                id: id_actor(i),
                ubicacion: UbicacionActor::FueraDelEscenario,
                caracteristicas: if i == 7 {
                    vec![caracteristica("muerto")]
                } else {
                    vec![]
                },
            });
        }
        for (tipo, hijo, progenitor) in [
            (TipoRelacion::Padre, 0, 3),
            (TipoRelacion::Madre, 0, 4),
            (TipoRelacion::Padre, 2, 3),
            (TipoRelacion::Padre, 5, 3),
            (TipoRelacion::Madre, 5, 4),
            (TipoRelacion::MatadoPor, 7, 8),
        ] {
            datos.relaciones.push(RelacionInicial {
                mercancia: None,
                tipo,
                origen: ExtremoRelacion::Actor(id_actor(hijo)),
                destino: ExtremoRelacion::Actor(id_actor(progenitor)),
            });
        }
        datos
    }

    fn mundo_con_objeto() -> (Mundo, IdObjeto) {
        let mut d = datos_validos();
        d.actores.push(ActorInicial {
            id: id_actor(3),
            ubicacion: UbicacionActor::EnLugar(id_lugar(1)),
            caracteristicas: vec![],
        });
        let o = IdObjeto::desde_posicion(0).unwrap();
        d.relaciones.push(RelacionInicial {
            mercancia: None,
            tipo: TipoRelacion::GuardadoEn,
            origen: ExtremoRelacion::Objeto(o),
            destino: ExtremoRelacion::Lugar(id_lugar(1)),
        });
        d.relaciones.push(RelacionInicial {
            mercancia: None,
            tipo: TipoRelacion::GuardadoEn,
            origen: ExtremoRelacion::Actor(id_actor(2)),
            destino: ExtremoRelacion::Lugar(id_lugar(1)),
        });
        d.relaciones.push(RelacionInicial {
            mercancia: None,
            tipo: TipoRelacion::PrisioneroDe,
            origen: ExtremoRelacion::Actor(id_actor(2)),
            destino: ExtremoRelacion::Actor(id_actor(0)),
        });
        (
            Mundo::nuevo_con_elementos(
                d,
                0,
                vec![ObjetoInicial {
                    id: o,
                    caracteristicas: vec![],
                }],
            )
            .unwrap(),
            o,
        )
    }
    #[test]
    fn objetos_ubicacion_sigue_al_colectivo_sin_mover_otro_cautivo() {
        let mut d = datos_validos();
        let objeto = IdObjeto::desde_posicion(0).unwrap();
        let c = IdColectivo::desde_posicion(0).unwrap();
        d.colectivos.push(ColectivoInicial {
            id: c,
            lugar: id_lugar(0),
            lider: None,
            caracteristicas: vec![],
        });
        d.relaciones.push(RelacionInicial {
            mercancia: None,
            tipo: TipoRelacion::GuardadoEn,
            origen: ExtremoRelacion::Objeto(objeto),
            destino: ExtremoRelacion::Colectivo(c),
        });
        d.relaciones.push(RelacionInicial {
            mercancia: None,
            tipo: TipoRelacion::GuardadoEn,
            origen: ExtremoRelacion::Actor(id_actor(2)),
            destino: ExtremoRelacion::Lugar(id_lugar(1)),
        });
        let mut m = Mundo::nuevo_con_elementos(
            d,
            0,
            vec![ObjetoInicial {
                id: objeto,
                caracteristicas: vec![],
            }],
        )
        .unwrap();
        m.aplicar_lote(LoteOperaciones::uno(
            OperacionMundo::IngresarGrupoEnColectivo { colectivo: c },
        ))
        .unwrap();
        for destino in [id_lugar(1), id_lugar(0)] {
            m.aplicar_lote(LoteOperaciones::uno(OperacionMundo::TrasladarColectivo {
                colectivo: c,
                destino,
            }))
            .unwrap();
            assert_eq!(m.ubicacion_objeto(objeto), Some(destino));
            assert_eq!(m.ubicacion_grupo(), destino);
            assert_eq!(m.ubicacion_actor(id_actor(2)), Some(id_lugar(1)));
        }
    }
    #[test]
    fn objetos_ubicacion_compartida_y_separada_del_cautiverio() {
        let (mut m, o) = mundo_con_objeto();
        assert_eq!(m.ubicacion_objeto(o), Some(id_lugar(1)));
        m.aplicar_lote(LoteOperaciones::uno(OperacionMundo::SituarElemento {
            elemento: ExtremoRelacion::Objeto(o),
            destino: ExtremoRelacion::Actor(id_actor(1)),
        }))
        .unwrap();
        let id = m.relaciones_de(ExtremoRelacion::Objeto(o)).unwrap()[0];
        assert_eq!(m.relacion(id).unwrap().tipo(), TipoRelacion::LlevadoPor);
        assert_eq!(m.ubicacion_objeto(o), Some(id_lugar(0)));
        for destino in [id_lugar(1), id_lugar(0)] {
            m.aplicar_lote(LoteOperaciones::uno(OperacionMundo::Trasladar {
                actor: id_actor(0),
                destino,
            }))
            .unwrap();
            assert_eq!(m.ubicacion_objeto(o), Some(destino));
            assert_eq!(m.ubicacion_actor(id_actor(2)), Some(id_lugar(1)));
        }
        m.aplicar_lote(LoteOperaciones::uno(OperacionMundo::SituarElemento {
            elemento: ExtremoRelacion::Actor(id_actor(2)),
            destino: ExtremoRelacion::Actor(id_actor(1)),
        }))
        .unwrap();
        m.aplicar_lote(LoteOperaciones::uno(OperacionMundo::Trasladar {
            actor: id_actor(0),
            destino: id_lugar(1),
        }))
        .unwrap();
        assert_eq!(m.ubicacion_actor(id_actor(2)), m.ubicacion_objeto(o));
        m.aplicar_lote(LoteOperaciones::uno(OperacionMundo::SituarElemento {
            elemento: ExtremoRelacion::Objeto(o),
            destino: ExtremoRelacion::Lugar(id_lugar(0)),
        }))
        .unwrap();
        assert_eq!(m.relacion(id).unwrap().tipo(), TipoRelacion::GuardadoEn);
        assert!(
            !m.relaciones_de(ExtremoRelacion::Actor(id_actor(1)))
                .unwrap()
                .contains(&id)
        );
        assert!(
            m.relaciones_de(ExtremoRelacion::Lugar(id_lugar(0)))
                .unwrap()
                .contains(&id)
        );
    }
    #[test]
    fn objetos_ciclos_y_ubicacion_ambigua_se_rechazan_atomicamente() {
        let (mut m, o) = mundo_con_objeto();
        let antes = m.clone();
        let ops = vec![
            OperacionMundo::SituarElemento {
                elemento: ExtremoRelacion::Objeto(o),
                destino: ExtremoRelacion::Actor(id_actor(2)),
            },
            OperacionMundo::SituarElemento {
                elemento: ExtremoRelacion::Actor(id_actor(2)),
                destino: ExtremoRelacion::Actor(id_actor(3)),
            },
            OperacionMundo::SituarElemento {
                elemento: ExtremoRelacion::Actor(id_actor(3)),
                destino: ExtremoRelacion::Actor(id_actor(2)),
            },
        ];
        assert!(
            m.aplicar_lote(LoteOperaciones::nuevo(ops).unwrap())
                .is_err()
        );
        assert_eq!(m, antes);
        let mut d = datos_validos();
        assert!(
            Mundo::nuevo_con_elementos(
                d.clone(),
                0,
                vec![ObjetoInicial {
                    id: o,
                    caracteristicas: vec![]
                }]
            )
            .is_err()
        );
        for destino in [
            ExtremoRelacion::Lugar(id_lugar(0)),
            ExtremoRelacion::Actor(id_actor(2)),
        ] {
            d.relaciones.push(RelacionInicial {
                mercancia: None,
                tipo: if matches!(destino, ExtremoRelacion::Actor(_)) {
                    TipoRelacion::LlevadoPor
                } else {
                    TipoRelacion::GuardadoEn
                },
                origen: ExtremoRelacion::Objeto(o),
                destino,
            });
        }
        assert!(
            Mundo::nuevo_con_elementos(
                d,
                0,
                vec![ObjetoInicial {
                    id: o,
                    caracteristicas: vec![]
                }]
            )
            .is_err()
        );
    }
    #[test]
    fn actores_externos_existen_sin_ocupar_lugares_y_no_pueden_ser_jugador_o_grupo() {
        let datos = datos_familia();
        let mundo = Mundo::nuevo(datos.clone()).unwrap();
        assert_eq!(
            mundo.actor(id_actor(3)).unwrap().ubicacion(),
            UbicacionActor::FueraDelEscenario
        );
        assert_eq!(mundo.ubicacion_actor(id_actor(3)), None);
        assert_eq!(mundo.ubicacion_actor(id_actor(99)), None);
        assert!(mundo.actor(id_actor(3)).is_some());
        assert!(mundo.actor(id_actor(99)).is_none());
        assert_eq!(mundo.actores_en_lugar(id_lugar(0)).unwrap().count(), 2);
        let mut erroneos = datos.clone();
        erroneos.actores[0].ubicacion = UbicacionActor::FueraDelEscenario;
        assert!(matches!(
            Mundo::nuevo(erroneos),
            Err(ErrorConstruirMundo::JugadorFueraDelEscenario { .. })
        ));
        let mut erroneos = datos;
        erroneos.actores[1].ubicacion = UbicacionActor::FueraDelEscenario;
        assert!(matches!(
            Mundo::nuevo(erroneos),
            Err(ErrorConstruirMundo::IntegranteGrupoFueraDelEscenario { .. })
        ));
    }

    #[test]
    fn actor_externo_vivo_rechaza_acciones_y_lotes_sin_azar_ni_cambios_parciales() {
        use crate::{
            FraccionDia, InstanteAccion, acciones,
            azar::{ErrorFuenteAzar, FuenteAzar},
        };
        struct SinAzar;
        impl FuenteAzar for SinAzar {
            fn elegir_indice(
                &mut self,
                _: std::num::NonZeroUsize,
            ) -> Result<usize, ErrorFuenteAzar> {
                panic!("no debe sortear")
            }
        }
        let mut mundo = Mundo::nuevo(datos_familia()).unwrap();
        let antes = Mundo::nuevo(datos_familia()).unwrap();
        let actor = id_actor(8);
        assert_eq!(
            acciones::destinos_disponibles(&mundo, actor),
            Err(acciones::RechazoAccion::ActorFueraDelEscenario)
        );
        assert_eq!(
            acciones::iniciar_acampada(&mundo, actor).unwrap_err(),
            acciones::ErrorAcampada::ActorFueraDelEscenario
        );
        let contexto = acciones::ContextoAccion {
            inicio: InstanteAccion {
                fecha: mundo.fecha(),
                fraccion: FraccionDia::CERO,
            },
            rumbos: &acciones::CatalogoRumbos::default(),
        };
        assert!(matches!(
            acciones::iniciar(
                &mut mundo,
                acciones::SolicitudAccion::Viajar {
                    actor,
                    destino: id_lugar(1)
                },
                &contexto,
                &mut SinAzar
            ),
            Err(acciones::ErrorMotor::Rechazo(
                acciones::RechazoAccion::ActorFueraDelEscenario
            ))
        ));
        assert_eq!(
            mundo.trasladar(actor, id_lugar(1)),
            Err(ErrorTraslado::ActorFueraDelEscenario { actor })
        );
        assert_eq!(
            mundo.aplicar_lote(
                LoteOperaciones::nuevo(vec![
                    OperacionMundo::AnadirCaracteristicaActor {
                        actor: id_actor(0),
                        caracteristica: caracteristica("herido")
                    },
                    OperacionMundo::Trasladar {
                        actor,
                        destino: id_lugar(1)
                    },
                ])
                .unwrap()
            ),
            Err(ErrorOperacionMundo::ActorFueraDelEscenario { actor })
        );
        assert_eq!(mundo, antes);
    }

    #[test]
    fn hermanos_se_deducen_con_evidencia_sin_materializar_parejas() {
        let mut mundo = Mundo::nuevo(datos_familia()).unwrap();
        let antes = Mundo::nuevo(datos_familia()).unwrap();
        assert_eq!(
            mundo.progenitores(id_actor(0)),
            Some(Progenitores {
                padre: Some(id_actor(3)),
                madre: Some(id_actor(4))
            })
        );
        assert_eq!(
            mundo.hijos_de(id_actor(3)),
            Some([id_actor(0), id_actor(2), id_actor(5)].as_slice())
        );
        let esperado = vec![
            HermanoDerivado {
                actor: id_actor(2),
                progenitores_compartidos: vec![id_actor(3)],
            },
            HermanoDerivado {
                actor: id_actor(5),
                progenitores_compartidos: vec![id_actor(3), id_actor(4)],
            },
        ];
        assert_eq!(mundo.hermanos_de(id_actor(0)), Some(esperado.clone()));
        assert_eq!(mundo.hermanos_de(id_actor(1)), Some(vec![]));
        assert_eq!(mundo.hermanos_de(id_actor(99)), None);
        assert_eq!(mundo, antes);
        mundo
            .aplicar_lote(LoteOperaciones::uno(
                OperacionMundo::RegistrarConocimiento {
                    actor: id_actor(0),
                    lugar: id_lugar(1),
                },
            ))
            .unwrap();
        assert_eq!(mundo.hermanos_de(id_actor(0)), Some(esperado));
        assert_eq!(mundo.relaciones().len(), antes.relaciones().len() + 1);
        assert_eq!(
            mundo
                .relaciones_de(ExtremoRelacion::Actor(id_actor(3)))
                .unwrap()
                .len(),
            3
        );
    }

    #[test]
    fn filiacion_rechaza_cardinalidad_igualdad_autorreferencias_y_extremos_invalidos() {
        for tipo in [TipoRelacion::Padre, TipoRelacion::Madre] {
            let mut datos = datos_validos();
            for padre in [1, 2] {
                datos.relaciones.push(RelacionInicial {
                    mercancia: None,
                    tipo,
                    origen: ExtremoRelacion::Actor(id_actor(0)),
                    destino: ExtremoRelacion::Actor(id_actor(padre)),
                });
            }
            assert!(matches!(
                Mundo::nuevo(datos),
                Err(ErrorConstruirMundo::ProgenitorMultiplicado { .. })
            ));
        }
        let mut datos = datos_validos();
        for tipo in [TipoRelacion::Padre, TipoRelacion::Madre] {
            datos.relaciones.push(RelacionInicial {
                mercancia: None,
                tipo,
                origen: ExtremoRelacion::Actor(id_actor(0)),
                destino: ExtremoRelacion::Actor(id_actor(2)),
            });
        }
        assert!(matches!(
            Mundo::nuevo(datos),
            Err(ErrorConstruirMundo::ProgenitoresNoDistintos { .. })
        ));
        for tipo in [
            TipoRelacion::Padre,
            TipoRelacion::Madre,
            TipoRelacion::MatadoPor,
        ] {
            let mut datos = datos_validos();
            datos.relaciones.push(RelacionInicial {
                mercancia: None,
                tipo,
                origen: ExtremoRelacion::Actor(id_actor(0)),
                destino: ExtremoRelacion::Actor(id_actor(0)),
            });
            assert!(matches!(
                Mundo::nuevo(datos),
                Err(ErrorConstruirMundo::RelacionReflexiva { .. })
            ));
            let mut datos = datos_validos();
            datos.relaciones.push(RelacionInicial {
                mercancia: None,
                tipo,
                origen: ExtremoRelacion::Actor(id_actor(0)),
                destino: ExtremoRelacion::Lugar(id_lugar(0)),
            });
            assert!(matches!(
                Mundo::nuevo(datos),
                Err(ErrorConstruirMundo::ExtremosRelacionIncompatibles { .. })
            ));
        }
    }

    #[test]
    fn ascendencia_detecta_ciclos_mezclados_pero_no_prohibe_ciclos_historicos() {
        let mut datos = datos_validos();
        for (hijo, padre, tipo) in [
            (0, 1, TipoRelacion::Padre),
            (1, 2, TipoRelacion::Madre),
            (2, 0, TipoRelacion::Padre),
        ] {
            datos.relaciones.push(RelacionInicial {
                mercancia: None,
                tipo,
                origen: ExtremoRelacion::Actor(id_actor(hijo)),
                destino: ExtremoRelacion::Actor(id_actor(padre)),
            });
        }
        let Err(ErrorConstruirMundo::CicloAscendencia { actores }) = Mundo::nuevo(datos) else {
            panic!("no detectó el ciclo")
        };
        assert_eq!(
            actores,
            vec![id_actor(0), id_actor(1), id_actor(2), id_actor(0)]
        );
        let mut datos = datos_validos();
        for (a, b) in [(0, 2), (2, 0)] {
            datos.relaciones.push(RelacionInicial {
                mercancia: None,
                tipo: TipoRelacion::MatadoPor,
                origen: ExtremoRelacion::Actor(id_actor(a)),
                destino: ExtremoRelacion::Actor(id_actor(b)),
            });
        }
        assert!(Mundo::nuevo(datos).is_ok());
    }

    #[test]
    fn genealogia_profunda_no_depende_de_la_pila_de_llamadas() {
        let mut datos = datos_validos();
        for i in 3..20_000 {
            datos.actores.push(ActorInicial {
                id: id_actor(i),
                ubicacion: UbicacionActor::FueraDelEscenario,
                caracteristicas: vec![],
            });
        }
        for i in 2..19_999 {
            datos.relaciones.push(RelacionInicial {
                mercancia: None,
                tipo: TipoRelacion::Padre,
                origen: ExtremoRelacion::Actor(id_actor(i)),
                destino: ExtremoRelacion::Actor(id_actor(i + 1)),
            });
        }
        let mundo = Mundo::nuevo(datos).unwrap();
        assert_eq!(
            mundo.progenitores(id_actor(19_998)).unwrap().padre,
            Some(id_actor(19_999))
        );
        assert_eq!(mundo.hermanos_de(id_actor(2)), Some(vec![]));
    }

    fn datos_validos() -> DatosInicialesMundo {
        DatosInicialesMundo {
            colectivos: vec![],
            mapa: IdMapa::desde_posicion(0).expect("ID de mapa válido"),
            fecha: Fecha::nueva(2025, Mes::Enero, 31).expect("fecha válida"),
            lugares: vec![
                LugarInicial {
                    id: id_lugar(0),
                    caracteristicas: vec![caracteristica("arido")],
                },
                LugarInicial {
                    id: id_lugar(1),
                    caracteristicas: vec![caracteristica("fertil")],
                },
            ],
            actores: vec![
                ActorInicial {
                    id: id_actor(0),
                    ubicacion: crate::UbicacionActor::EnLugar(id_lugar(0)),
                    caracteristicas: vec![],
                },
                ActorInicial {
                    id: id_actor(1),
                    ubicacion: crate::UbicacionActor::EnLugar(id_lugar(0)),
                    caracteristicas: vec![caracteristica("fuerte")],
                },
                ActorInicial {
                    id: id_actor(2),
                    ubicacion: crate::UbicacionActor::EnLugar(id_lugar(1)),
                    caracteristicas: vec![],
                },
            ],
            actor_jugador: id_actor(0),
            companeros: vec![id_actor(1)],
            variables_globales: vec![
                VariableGlobalInicial {
                    clave: clave("eventoOcurrio"),
                    valor: ValorVariableGlobal::Booleana(true),
                },
                VariableGlobalInicial {
                    clave: clave("contador"),
                    valor: ValorVariableGlobal::Entera(3),
                },
                VariableGlobalInicial {
                    clave: clave("estado"),
                    valor: ValorVariableGlobal::Texto("inicial".to_owned()),
                },
            ],
            relaciones: vec![RelacionInicial {
                mercancia: None,
                tipo: TipoRelacion::Conectado,
                origen: ExtremoRelacion::Lugar(id_lugar(0)),
                destino: ExtremoRelacion::Lugar(id_lugar(1)),
            }],
        }
    }

    #[test]
    fn conceptos_tienen_indices_propios_y_no_son_lugares_transitables() {
        let mut datos = datos_validos();
        let c = ExtremoRelacion::Concepto(IdConcepto::desde_posicion(0).unwrap());
        for (tipo, actor) in [(TipoRelacion::Desea, 0), (TipoRelacion::Necesita, 1)] {
            datos.relaciones.push(RelacionInicial {
                mercancia: None,
                tipo,
                origen: ExtremoRelacion::Actor(id_actor(actor)),
                destino: c,
            });
        }
        assert!(matches!(
            Mundo::nuevo(datos.clone()),
            Err(ErrorConstruirMundo::ExtremoRelacionDesconocido { .. })
        ));
        let mundo = Mundo::nuevo_con_conceptos(datos.clone(), 1).unwrap();
        assert_eq!(mundo.relaciones_de(c).unwrap().len(), 2);
        assert_eq!(
            mundo.lugares_conectados(id_lugar(0)),
            Some([id_lugar(1)].as_slice())
        );
        assert_eq!(mundo.actores().len(), 3);
        assert!(
            mundo
                .relaciones_de(ExtremoRelacion::Concepto(
                    IdConcepto::desde_posicion(1).unwrap()
                ))
                .is_none()
        );
        datos.relaciones[1].destino = ExtremoRelacion::Lugar(id_lugar(0));
        assert!(matches!(
            Mundo::nuevo_con_conceptos(datos, 1),
            Err(ErrorConstruirMundo::ExtremosRelacionIncompatibles { .. })
        ));
    }

    #[test]
    fn enemistad_mutua_rechaza_declarar_dos_veces_el_mismo_hecho() {
        let mut datos = datos_validos();
        for (a, b) in [(0, 1), (1, 0)] {
            datos.relaciones.push(RelacionInicial {
                mercancia: None,
                tipo: TipoRelacion::EnemigoDe,
                origen: ExtremoRelacion::Actor(id_actor(a)),
                destino: ExtremoRelacion::Actor(id_actor(b)),
            });
        }
        assert!(matches!(
            Mundo::nuevo(datos),
            Err(ErrorConstruirMundo::RelacionDuplicada { .. })
        ));
    }

    #[test]
    fn abarcar_indexa_ambos_extremos_sin_crear_rutas_para_jugador_ni_npcs() {
        let mut datos = datos_validos();
        datos.lugares.push(LugarInicial {
            id: id_lugar(2),
            caracteristicas: vec![caracteristica("region")],
        });
        datos.relaciones.push(RelacionInicial {
            mercancia: None,
            tipo: TipoRelacion::Abarca,
            origen: ExtremoRelacion::Lugar(id_lugar(2)),
            destino: ExtremoRelacion::Lugar(id_lugar(0)),
        });
        let mundo = Mundo::nuevo(datos.clone()).unwrap();
        let id = IdRelacion::desde_posicion(1).unwrap();
        assert!(mundo.lugar(id_lugar(2)).unwrap().es_region());
        assert_eq!(mundo.lugares_conectados(id_lugar(2)), Some([].as_slice()));
        assert_eq!(
            mundo.relaciones_de(ExtremoRelacion::Lugar(id_lugar(2))),
            Some([id].as_slice())
        );
        assert!(
            mundo
                .relaciones_de(ExtremoRelacion::Lugar(id_lugar(0)))
                .unwrap()
                .contains(&id)
        );
        assert_eq!(
            crate::acciones::destinos_disponibles(&mundo, id_actor(0)).unwrap(),
            vec![id_lugar(1)]
        );
        assert_eq!(
            crate::acciones::destinos_disponibles(&mundo, id_actor(2)).unwrap(),
            vec![id_lugar(0)]
        );
        for (a, b) in [(0, 2), (2, 0)] {
            let mut invalido = datos.clone();
            invalido.relaciones.push(RelacionInicial {
                mercancia: None,
                tipo: TipoRelacion::Conectado,
                origen: ExtremoRelacion::Lugar(id_lugar(a)),
                destino: ExtremoRelacion::Lugar(id_lugar(b)),
            });
            assert!(matches!(
                Mundo::nuevo(invalido),
                Err(ErrorConstruirMundo::ConexionConRegion { .. })
            ));
        }
        let mut invalido = datos.clone();
        invalido.relaciones[1].origen = ExtremoRelacion::Lugar(id_lugar(1));
        assert!(matches!(
            Mundo::nuevo(invalido),
            Err(ErrorConstruirMundo::OrigenAbarcaNoEsRegion { .. })
        ));
        datos.relaciones.push(datos.relaciones[1].clone());
        assert!(matches!(
            Mundo::nuevo(datos),
            Err(ErrorConstruirMundo::RelacionDuplicada { .. })
        ));
    }

    #[test]
    fn comercio_indexa_mercancias_sin_crear_conectividad() {
        let mut datos = datos_validos();
        datos.relaciones = ["grano", "cerveza"]
            .into_iter()
            .map(|mercancia| RelacionInicial {
                tipo: TipoRelacion::Vende,
                origen: ExtremoRelacion::Lugar(id_lugar(0)),
                destino: ExtremoRelacion::Lugar(id_lugar(1)),
                mercancia: Some(mercancia.into()),
            })
            .collect();
        let mundo = Mundo::nuevo(datos.clone()).unwrap();
        assert_eq!(mundo.relaciones().len(), 2);
        for id in [id_lugar(0), id_lugar(1)] {
            assert_eq!(
                mundo
                    .relaciones_de(ExtremoRelacion::Lugar(id))
                    .unwrap()
                    .len(),
                2
            );
            assert!(mundo.lugares_conectados(id).unwrap().is_empty());
        }
        assert_eq!(mundo.relaciones()[0].mercancia(), Some("grano"));
        datos.relaciones.push(datos.relaciones[0].clone());
        assert!(matches!(
            Mundo::nuevo(datos),
            Err(ErrorConstruirMundo::RelacionDuplicada { .. })
        ));
    }

    #[test]
    fn mercancia_es_obligatoria_y_exclusiva_del_comercio() {
        for (tipo, mercancia) in [
            (TipoRelacion::Vende, None),
            (TipoRelacion::Vende, Some("")),
            (TipoRelacion::Vende, Some("  ")),
            (TipoRelacion::Vende, Some("grano\n")),
            (TipoRelacion::Conectado, Some("grano")),
        ] {
            let mut datos = datos_validos();
            datos.relaciones = vec![RelacionInicial {
                tipo,
                mercancia: mercancia.map(str::to_owned),
                origen: ExtremoRelacion::Lugar(id_lugar(0)),
                destino: ExtremoRelacion::Lugar(id_lugar(1)),
            }];
            assert!(matches!(
                Mundo::nuevo(datos),
                Err(ErrorConstruirMundo::MercanciaRelacionInvalida { .. })
            ));
        }
    }

    #[test]
    fn relaciones_geograficas_son_dirigidas_y_no_alteran_los_caminos() {
        for tipo in [
            TipoRelacion::OrigenDe,
            TipoRelacion::AfluenteDe,
            TipoRelacion::Bloquea,
        ] {
            let mut datos = datos_validos();
            datos.lugares.push(LugarInicial {
                id: id_lugar(2),
                caracteristicas: vec![caracteristica("region")],
            });
            // Una relación descriptiva puede coexistir con Conectado, y una
            // región puede participar sin convertirse en destino transitable.
            for (origen, destino) in [(0, 1), (0, 2), (2, 0)] {
                datos.relaciones.push(RelacionInicial {
                    mercancia: None,
                    tipo,
                    origen: ExtremoRelacion::Lugar(id_lugar(origen)),
                    destino: ExtremoRelacion::Lugar(id_lugar(destino)),
                });
            }
            let mundo = Mundo::nuevo(datos).unwrap();
            let ids: Vec<_> = (0..4)
                .map(|i| IdRelacion::desde_posicion(i).unwrap())
                .collect();
            assert_eq!(
                mundo.relaciones_de(ExtremoRelacion::Lugar(id_lugar(0))),
                Some(ids.as_slice())
            );
            assert_eq!(
                mundo.relaciones_de(ExtremoRelacion::Lugar(id_lugar(2))),
                Some(&ids[2..])
            );
            assert_eq!(
                mundo.relacion(ids[2]).unwrap().extremos(),
                (
                    ExtremoRelacion::Lugar(id_lugar(0)),
                    ExtremoRelacion::Lugar(id_lugar(2))
                )
            );
            assert_eq!(
                mundo.relacion(ids[3]).unwrap().extremos(),
                (
                    ExtremoRelacion::Lugar(id_lugar(2)),
                    ExtremoRelacion::Lugar(id_lugar(0))
                )
            );
            assert_eq!(mundo.lugares_conectados(id_lugar(2)), Some([].as_slice()));
            assert_eq!(
                crate::acciones::destinos_disponibles(&mundo, id_actor(0)).unwrap(),
                vec![id_lugar(1)]
            );
            assert_eq!(
                crate::acciones::destinos_disponibles(&mundo, id_actor(2)).unwrap(),
                vec![id_lugar(0)]
            );
        }
    }

    #[test]
    fn relaciones_geograficas_rechazan_extremos_invalidos_y_duplicados() {
        for tipo in [
            TipoRelacion::OrigenDe,
            TipoRelacion::AfluenteDe,
            TipoRelacion::Bloquea,
        ] {
            let mut datos = datos_validos();
            datos.relaciones[0].tipo = tipo;

            let mut desconocida = datos.clone();
            desconocida.relaciones[0].destino = ExtremoRelacion::Lugar(id_lugar(9));
            assert!(matches!(
                Mundo::nuevo(desconocida),
                Err(ErrorConstruirMundo::ExtremoRelacionDesconocido { posicion: 0, .. })
            ));

            for origen_actor in [false, true] {
                let mut incompatible = datos.clone();
                if origen_actor {
                    incompatible.relaciones[0].origen = ExtremoRelacion::Actor(id_actor(0));
                } else {
                    incompatible.relaciones[0].destino = ExtremoRelacion::Actor(id_actor(0));
                }
                assert!(matches!(
                    Mundo::nuevo(incompatible),
                    Err(ErrorConstruirMundo::ExtremosRelacionIncompatibles { posicion: 0, .. })
                ));
            }

            let mut reflexiva = datos.clone();
            reflexiva.relaciones[0].destino = ExtremoRelacion::Lugar(id_lugar(0));
            assert!(matches!(
                Mundo::nuevo(reflexiva),
                Err(ErrorConstruirMundo::RelacionReflexiva { posicion: 0, .. })
            ));

            datos.relaciones.push(datos.relaciones[0].clone());
            assert!(matches!(
                Mundo::nuevo(datos),
                Err(ErrorConstruirMundo::RelacionDuplicada { posicion: 1, .. })
            ));
        }
    }

    #[test]
    fn construye_y_consulta_un_mundo_valido_en_orden_canonico() {
        let mundo = Mundo::nuevo(datos_validos()).expect("Mundo válido");
        assert_eq!(mundo.actor_jugador(), id_actor(0));
        assert_eq!(mundo.grupo().integrantes(), &[id_actor(1)]);
        assert_eq!(mundo.ubicacion_grupo(), id_lugar(0));
        assert_eq!(
            mundo.actores().iter().map(Actor::id).collect::<Vec<_>>(),
            vec![id_actor(0), id_actor(1), id_actor(2)]
        );
        assert_eq!(
            mundo
                .actores_en_lugar(id_lugar(0))
                .expect("Lugar existente")
                .map(Actor::id)
                .collect::<Vec<_>>(),
            vec![id_actor(0), id_actor(1)]
        );
        assert!(mundo.actores_en_lugar(id_lugar(9)).is_none());
        assert!(
            mundo
                .lugar(id_lugar(0))
                .expect("Lugar existente")
                .tiene_caracteristica(&caracteristica("arido"))
        );
        let id_relacion = IdRelacion::desde_posicion(0).expect("ID válido");
        let relacion = mundo.relacion(id_relacion).expect("Relación existente");
        assert_eq!(relacion.tipo(), TipoRelacion::Conectado);
        assert_eq!(
            relacion.extremos(),
            (
                ExtremoRelacion::Lugar(id_lugar(0)),
                ExtremoRelacion::Lugar(id_lugar(1))
            )
        );
        assert_eq!(
            mundo.lugares_conectados(id_lugar(0)),
            Some([id_lugar(1)].as_slice())
        );
        assert_eq!(
            mundo.lugares_conectados(id_lugar(1)),
            Some([id_lugar(0)].as_slice())
        );
        assert_eq!(
            mundo.relaciones_de(ExtremoRelacion::Lugar(id_lugar(1))),
            Some([id_relacion].as_slice())
        );
        assert_eq!(
            mundo.relaciones_de(ExtremoRelacion::Actor(id_actor(0))),
            Some([].as_slice())
        );
        assert!(mundo.lugares_conectados(id_lugar(9)).is_none());
    }

    #[test]
    fn rechaza_relaciones_invalidas_sin_publicar_indices() {
        let mut desconocida = datos_validos();
        desconocida.relaciones[0].destino = ExtremoRelacion::Lugar(id_lugar(9));
        assert!(matches!(
            Mundo::nuevo(desconocida),
            Err(ErrorConstruirMundo::ExtremoRelacionDesconocido { posicion: 0, .. })
        ));

        let mut incompatible = datos_validos();
        incompatible.relaciones[0].destino = ExtremoRelacion::Actor(id_actor(2));
        assert!(matches!(
            Mundo::nuevo(incompatible),
            Err(ErrorConstruirMundo::ExtremosRelacionIncompatibles { posicion: 0, .. })
        ));

        let mut reflexiva = datos_validos();
        reflexiva.relaciones[0].destino = ExtremoRelacion::Lugar(id_lugar(0));
        assert!(matches!(
            Mundo::nuevo(reflexiva),
            Err(ErrorConstruirMundo::RelacionReflexiva { posicion: 0, .. })
        ));

        let mut duplicada = datos_validos();
        duplicada.relaciones.push(RelacionInicial {
            mercancia: None,
            tipo: TipoRelacion::Conectado,
            origen: ExtremoRelacion::Lugar(id_lugar(1)),
            destino: ExtremoRelacion::Lugar(id_lugar(0)),
        });
        assert_eq!(
            Mundo::nuevo(duplicada),
            Err(ErrorConstruirMundo::RelacionDuplicada {
                posicion: 1,
                primera: IdRelacion::desde_posicion(0).expect("ID válido"),
            })
        );
    }

    #[test]
    fn valida_ids_y_sintaxis_de_etiquetas_sin_truncar() {
        assert_eq!(
            IdActor::desde_posicion(usize::MAX),
            Err(ErrorIdentificador::PosicionFueraDeRango {
                posicion: usize::MAX
            })
        );
        for invalida in ["", "CargaTesoro", "carga_tesoro", "carga2", "rápido"] {
            assert_eq!(
                Caracteristica::nueva(invalida.to_owned()),
                Err(ErrorCaracteristica::SintaxisInvalida)
            );
            assert_eq!(
                ClaveVariableGlobal::nueva(invalida.to_owned()),
                Err(ErrorClaveVariableGlobal::SintaxisInvalida)
            );
        }
        assert!(matches!(
            Caracteristica::nueva("a".repeat(65)),
            Err(ErrorCaracteristica::DemasiadoLarga { .. })
        ));
        assert_eq!(caracteristica("cargaTesoro").como_str(), "cargaTesoro");
    }

    #[test]
    fn respeta_precedencia_y_rechaza_invariantes_de_construccion() {
        let mut datos = datos_validos();
        datos.lugares.clear();
        datos.actores.clear();
        assert_eq!(Mundo::nuevo(datos), Err(ErrorConstruirMundo::SinLugares));

        let mut datos = datos_validos();
        datos.actores.clear();
        assert_eq!(Mundo::nuevo(datos), Err(ErrorConstruirMundo::SinActores));

        let mut datos = datos_validos();
        datos.lugares[0].id = id_lugar(1);
        datos.lugares[0].caracteristicas = vec![caracteristica("arido"); 2];
        assert!(matches!(
            Mundo::nuevo(datos),
            Err(ErrorConstruirMundo::IdLugarNoCanonico { posicion: 0, .. })
        ));

        let mut datos = datos_validos();
        datos.actores[2].ubicacion = UbicacionActor::EnLugar(id_lugar(8));
        assert!(matches!(
            Mundo::nuevo(datos),
            Err(ErrorConstruirMundo::LugarDeActorDesconocido { actor, .. })
                if actor == id_actor(2)
        ));

        let mut datos = datos_validos();
        datos.actores[0].id = id_actor(1);
        assert!(matches!(
            Mundo::nuevo(datos),
            Err(ErrorConstruirMundo::IdActorNoCanonico { posicion: 0, .. })
        ));

        let mut datos = datos_validos();
        datos.actor_jugador = id_actor(8);
        assert_eq!(
            Mundo::nuevo(datos),
            Err(ErrorConstruirMundo::ActorJugadorDesconocido { actor: id_actor(8) })
        );

        let mut datos = datos_validos();
        datos.companeros = vec![];
        // Se puede empezar solo.
        assert!(Mundo::nuevo(datos).is_ok());

        let mut datos = datos_validos();
        datos.companeros = vec![id_actor(0)];
        assert_eq!(
            Mundo::nuevo(datos),
            Err(ErrorConstruirMundo::JugadorIncluidoEnGrupo { actor: id_actor(0) })
        );

        let mut datos = datos_validos();
        datos.companeros = vec![id_actor(1), id_actor(1)];
        assert_eq!(
            Mundo::nuevo(datos),
            Err(ErrorConstruirMundo::IntegranteGrupoDuplicado { actor: id_actor(1) })
        );

        let mut datos = datos_validos();
        datos.companeros = vec![id_actor(8)];
        assert_eq!(
            Mundo::nuevo(datos),
            Err(ErrorConstruirMundo::IntegranteGrupoDesconocido { actor: id_actor(8) })
        );

        let mut datos = datos_validos();
        datos.actores[1].ubicacion = UbicacionActor::EnLugar(id_lugar(1));
        assert!(matches!(
            Mundo::nuevo(datos),
            Err(ErrorConstruirMundo::IntegranteGrupoSeparado { actor, .. })
                if actor == id_actor(1)
        ));
    }

    #[test]
    fn rechaza_caracteristicas_y_globales_duplicadas() {
        let mut datos = datos_validos();
        datos.lugares[0].caracteristicas = vec![caracteristica("arido"); 2];
        assert!(matches!(
            Mundo::nuevo(datos),
            Err(ErrorConstruirMundo::CaracteristicaLugarDuplicada { .. })
        ));

        let mut datos = datos_validos();
        datos.actores[0].caracteristicas = vec![caracteristica("herido"); 2];
        assert!(matches!(
            Mundo::nuevo(datos),
            Err(ErrorConstruirMundo::CaracteristicaActorDuplicada { .. })
        ));

        let mut datos = datos_validos();
        datos.variables_globales.push(VariableGlobalInicial {
            clave: clave("contador"),
            valor: ValorVariableGlobal::Texto(String::new()),
        });
        assert_eq!(
            Mundo::nuevo(datos),
            Err(ErrorConstruirMundo::VariableGlobalDuplicada {
                clave: clave("contador")
            })
        );
    }

    #[test]
    fn consulta_globales_tipadas_y_en_orden_lexicografico() {
        let mundo = Mundo::nuevo(datos_validos()).expect("Mundo válido");
        assert_eq!(mundo.variable_booleana(&clave("eventoOcurrio")), Ok(true));
        assert_eq!(mundo.variable_entera(&clave("contador")), Ok(3));
        assert_eq!(mundo.variable_texto(&clave("estado")), Ok("inicial"));
        assert_eq!(
            mundo.variable_entera(&clave("eventoOcurrio")),
            Err(ErrorConsultaVariableGlobal::TipoIncompatible {
                clave: clave("eventoOcurrio"),
                esperado: TipoVariableGlobal::Entera,
                encontrado: TipoVariableGlobal::Booleana,
            })
        );
        assert_eq!(
            mundo.variable_booleana(&clave("inventadaEnContenido")),
            Err(ErrorConsultaVariableGlobal::Inexistente {
                clave: clave("inventadaEnContenido")
            })
        );
        assert_eq!(
            mundo
                .variables_globales()
                .map(|(clave, _)| clave.como_str())
                .collect::<Vec<_>>(),
            vec!["contador", "estado", "eventoOcurrio"]
        );
    }

    #[test]
    fn traslada_npc_o_jugador_con_grupo_y_devuelve_el_resultado() {
        let mut mundo = Mundo::nuevo(datos_validos()).expect("Mundo válido");
        let npc = mundo
            .trasladar(id_actor(2), id_lugar(0))
            .expect("traslado válido");
        assert_eq!(
            npc,
            TrasladoConfirmado {
                actores: vec![id_actor(2)],
                origen: id_lugar(1),
                destino: id_lugar(0),
            }
        );

        let grupo = mundo
            .trasladar(id_actor(0), id_lugar(1))
            .expect("traslado válido");
        assert_eq!(grupo.actores, vec![id_actor(0), id_actor(1)]);
        assert_eq!(mundo.ubicacion_actor(id_actor(0)), Some(id_lugar(1)));
        assert_eq!(mundo.ubicacion_actor(id_actor(1)), Some(id_lugar(1)));
    }

    #[test]
    fn un_npc_encabeza_su_grupo_y_el_jugador_puede_ir_en_el() {
        let mut datos = datos_validos();
        datos.actores.push(ActorInicial {
            id: id_actor(3),
            ubicacion: crate::UbicacionActor::EnLugar(id_lugar(1)),
            caracteristicas: vec![],
        });
        let mut mundo = Mundo::nuevo(datos).expect("Mundo válido");
        let unir = |actor, lider| {
            LoteOperaciones::uno(OperacionMundo::IncorporarCompanero {
                actor: id_actor(actor),
                lider: id_actor(lider),
            })
        };
        mundo.aplicar_lote(unir(3, 2)).expect("se suma al NPC");
        assert_eq!(mundo.lider_de(id_actor(3)), Some(id_actor(2)));
        // El que encabeza lleva a su grupo; el integrante no viaja solo.
        let viaje = mundo.trasladar(id_actor(2), id_lugar(0)).unwrap();
        assert_eq!(viaje.actores, vec![id_actor(2), id_actor(3)]);
        assert!(mundo.trasladar(id_actor(3), id_lugar(1)).is_err());
        // El jugador se suma, y los suyos van con él.
        mundo.aplicar_lote(unir(0, 2)).expect("el jugador se suma");
        assert_eq!(mundo.lider_de(id_actor(1)), Some(id_actor(2)));
        assert!(mundo.grupo().integrantes().is_empty());
        assert!(mundo.trasladar(id_actor(0), id_lugar(1)).is_err());
        let viaje = mundo.trasladar(id_actor(2), id_lugar(1)).unwrap();
        assert_eq!(
            viaje.actores,
            vec![id_actor(2), id_actor(3), id_actor(0), id_actor(1)]
        );
        assert_eq!(mundo.ubicacion_grupo(), id_lugar(1));
        // Si el que encabeza cae preso, el grupo se deshace.
        let cambios = mundo
            .aplicar_lote(LoteOperaciones::uno(OperacionMundo::RegistrarCautiverio {
                actor: id_actor(2),
                captor: id_actor(1),
            }))
            .unwrap();
        assert!(
            cambios
                .como_slice()
                .contains(&CambioConfirmado::GrupoDeshecho { lider: id_actor(2) })
        );
        assert_eq!(mundo.lider_de(id_actor(0)), None);
        assert_eq!(mundo.lider_de(id_actor(3)), None);
        assert_eq!(mundo.ubicacion_actor(id_actor(3)), Some(id_lugar(1)));
    }

    #[test]
    fn sumarse_al_jugador_que_va_con_otro_es_sumarse_a_ese_grupo() {
        let mut datos = datos_validos();
        datos.actores.push(ActorInicial {
            id: id_actor(3),
            ubicacion: crate::UbicacionActor::EnLugar(id_lugar(0)),
            caracteristicas: vec![],
        });
        let mut mundo = Mundo::nuevo(datos).unwrap();
        let unir = |actor, lider| OperacionMundo::IncorporarCompanero {
            actor: id_actor(actor),
            lider: id_actor(lider),
        };
        mundo
            .aplicar_lote(
                LoteOperaciones::nuevo(vec![
                    OperacionMundo::SepararCompanero {
                        actor: id_actor(1),
                        lugar: id_lugar(0),
                    },
                    unir(0, 3),
                    unir(1, 0),
                    // Ya van juntos: no cambia nada.
                    unir(3, 0),
                ])
                .unwrap(),
            )
            .unwrap();
        assert_eq!(mundo.lider_de(id_actor(0)), Some(id_actor(3)));
        assert_eq!(mundo.lider_de(id_actor(1)), Some(id_actor(3)));
        assert!(mundo.grupo().integrantes().is_empty());
    }

    #[test]
    fn un_preso_no_viaja_ni_va_con_nadie_hasta_que_lo_liberan() {
        let mut mundo = Mundo::nuevo(datos_validos()).unwrap();
        let uno = LoteOperaciones::uno;
        let apresar = |captor| OperacionMundo::RegistrarCautiverio {
            actor: id_actor(1),
            captor: id_actor(captor),
        };
        let tiene = |m: &Mundo, tipo, captor| {
            m.relaciones_de(ExtremoRelacion::Actor(id_actor(captor)))
                .unwrap()
                .iter()
                .filter_map(|&id| m.relacion(id))
                .any(|r| r.tipo() == tipo && r.origen() == ExtremoRelacion::Actor(id_actor(1)))
        };
        let tiene_en = |m: &Mundo, tipo, lugar| {
            m.relaciones().iter().any(|r| {
                r.tipo() == tipo
                    && r.origen() == ExtremoRelacion::Actor(id_actor(1))
                    && r.destino() == ExtremoRelacion::Lugar(lugar)
            })
        };
        mundo.aplicar_lote(uno(apresar(0))).unwrap();
        assert!(mundo.preso(id_actor(1)));
        assert!(mundo.grupo().integrantes().is_empty());
        assert!(mundo.trasladar(id_actor(1), id_lugar(1)).is_err());
        let unir = OperacionMundo::IncorporarCompanero {
            actor: id_actor(1),
            lider: id_actor(0),
        };
        assert!(mundo.aplicar_lote(uno(unir.clone())).is_err());
        // Encerrado donde lo apresaron; su captor se lo puede llevar.
        assert!(tiene_en(&mundo, TipoRelacion::ApresadoEn, id_lugar(0)));
        let situar = |destino| OperacionMundo::SituarElemento {
            elemento: ExtremoRelacion::Actor(id_actor(1)),
            destino,
        };
        mundo
            .aplicar_lote(uno(situar(ExtremoRelacion::Actor(id_actor(0)))))
            .unwrap();
        mundo.trasladar(id_actor(0), id_lugar(1)).unwrap();
        assert_eq!(mundo.ubicacion_actor(id_actor(1)), Some(id_lugar(1)));
        mundo
            .aplicar_lote(uno(situar(ExtremoRelacion::Lugar(id_lugar(0)))))
            .unwrap();
        mundo.trasladar(id_actor(0), id_lugar(0)).unwrap();
        assert!(tiene_en(&mundo, TipoRelacion::ApresadoEn, id_lugar(0)));
        // Cambia de captor: uno solo por vez.
        mundo.aplicar_lote(uno(apresar(2))).unwrap();
        assert!(!tiene(&mundo, TipoRelacion::PrisioneroDe, 0));
        assert!(tiene(&mundo, TipoRelacion::PrisioneroDe, 2));
        mundo
            .aplicar_lote(uno(OperacionMundo::Liberar {
                actor: id_actor(1),
                escapa: false,
            }))
            .unwrap();
        assert!(!mundo.preso(id_actor(1)));
        assert!(tiene(&mundo, TipoRelacion::LiberadoDe, 2));
        assert!(tiene_en(&mundo, TipoRelacion::GuardadoEn, id_lugar(0)));
        mundo.aplicar_lote(uno(unir)).unwrap();
        mundo.trasladar(id_actor(0), id_lugar(1)).unwrap();
        assert_eq!(mundo.ubicacion_actor(id_actor(1)), Some(id_lugar(1)));
    }

    #[test]
    fn un_sitio_es_parte_de_una_guerra_y_puede_repetirse() {
        let mut mundo = Mundo::nuevo(datos_validos()).unwrap();
        let nombre = |i| IdNombreEvento::desde_posicion(i).unwrap();
        let (guerra, sitio) = (nombre(0), nombre(1));
        let empezar = |m: &mut Mundo, nombre| {
            m.aplicar_lote(LoteOperaciones::uno(OperacionMundo::EmpezarEvento { nombre }))
                .unwrap()
                .en_vec()
                .len()
        };
        assert_eq!(empezar(&mut mundo, guerra), 1);
        assert_eq!(empezar(&mut mundo, sitio), 1);
        // Ya está ocurriendo.
        assert_eq!(empezar(&mut mundo, sitio), 0);
        let id = |m: &Mundo, n| ExtremoRelacion::Evento(m.evento_llamado(n).unwrap().id());
        let primero = id(&mundo, sitio);
        for (tipo, destino) in [
            (TipoRelacion::ParteDe, id(&mundo, guerra)),
            (TipoRelacion::OcurreEn, ExtremoRelacion::Lugar(id_lugar(0))),
        ] {
            mundo
                .aplicar_lote(LoteOperaciones::uno(OperacionMundo::CrearRelacion {
                    tipo,
                    origen: primero,
                    destino,
                    mercancia: None,
                }))
                .unwrap();
        }
        mundo
            .aplicar_lote(LoteOperaciones::uno(OperacionMundo::TerminarEvento {
                nombre: sitio,
                como: None,
            }))
            .unwrap();
        // Otro sitio con el mismo nombre es otro: el primero queda.
        assert_eq!(empezar(&mut mundo, sitio), 1);
        assert_ne!(id(&mundo, sitio), primero);
        assert_eq!(mundo.eventos().len(), 3);
        assert_eq!(mundo.relaciones_de(primero).unwrap().len(), 2);
        assert!(mundo.relaciones_de(id(&mundo, sitio)).unwrap().is_empty());
    }

    #[test]
    fn los_eventos_cambian_lugares_y_relaciones_sin_reglas_propias() {
        let mut mundo = Mundo::nuevo(datos_validos()).unwrap();
        let uno = LoteOperaciones::uno;
        let lugar = ExtremoRelacion::Lugar(id_lugar(0));
        let marcar = |clave: &str| OperacionMundo::CambiarCaracteristicaElemento {
            elemento: lugar,
            caracteristica: caracteristica(clave),
            presente: true,
        };
        mundo.aplicar_lote(uno(marcar("incendiada"))).unwrap();
        assert!(
            mundo
                .lugar(id_lugar(0))
                .unwrap()
                .tiene_caracteristica(&caracteristica("incendiada"))
        );
        // Las rutas siguen a los lugares: hundido, ya no se llega a pie.
        assert_eq!(
            mundo.lugares_transitables(id_lugar(1)).unwrap(),
            &[id_lugar(0)]
        );
        mundo.aplicar_lote(uno(marcar("acuatico"))).unwrap();
        assert!(mundo.lugares_transitables(id_lugar(1)).unwrap().is_empty());

        let gobierna = |quien| {
            (
                TipoRelacion::Gobierna,
                ExtremoRelacion::Actor(id_actor(quien)),
            )
        };
        let crear = |(tipo, origen)| OperacionMundo::CrearRelacion {
            tipo,
            origen,
            destino: lugar,
            mercancia: None,
        };
        let quitar = |(tipo, origen)| OperacionMundo::QuitarRelacion {
            tipo,
            origen,
            destino: lugar,
            mercancia: None,
        };
        let gobernantes = |m: &Mundo| {
            m.relaciones_de(lugar)
                .unwrap()
                .iter()
                .filter_map(|&id| m.relacion(id))
                .filter(|r| r.tipo() == TipoRelacion::Gobierna)
                .map(Relacion::origen)
                .collect::<Vec<_>>()
        };
        mundo.aplicar_lote(uno(crear(gobierna(2)))).unwrap();
        // Un golpe: sale uno y entra otro, en el mismo lote.
        mundo
            .aplicar_lote(
                LoteOperaciones::nuevo(vec![quitar(gobierna(2)), crear(gobierna(0))]).unwrap(),
            )
            .unwrap();
        assert_eq!(gobernantes(&mundo), vec![gobierna(0).1]);
        // Las que tienen reglas propias no pasan por acá.
        assert!(matches!(
            mundo.aplicar_lote(uno(crear((TipoRelacion::Conoce, gobierna(0).1)))),
            Err(ErrorOperacionMundo::RelacionConReglasPropias { .. })
        ));
    }

    #[test]
    fn rechazos_de_traslado_no_cambian_el_mundo() {
        let casos = [
            (
                id_actor(9),
                id_lugar(1),
                ErrorTraslado::ActorDesconocido { actor: id_actor(9) },
            ),
            (
                id_actor(0),
                id_lugar(9),
                ErrorTraslado::DestinoDesconocido {
                    destino: id_lugar(9),
                },
            ),
            (
                id_actor(0),
                id_lugar(0),
                ErrorTraslado::DestinoEsLugarActual { lugar: id_lugar(0) },
            ),
            (
                id_actor(1),
                id_lugar(1),
                ErrorTraslado::IntegranteGrupoNoPuedeTrasladarseSolo { actor: id_actor(1) },
            ),
        ];

        for (actor, destino, esperado) in casos {
            let mut mundo = Mundo::nuevo(datos_validos()).expect("Mundo válido");
            let antes = mundo
                .actores()
                .iter()
                .map(Actor::lugar_directo)
                .collect::<Vec<_>>();
            assert_eq!(mundo.trasladar(actor, destino), Err(esperado));
            assert_eq!(
                mundo
                    .actores()
                    .iter()
                    .map(Actor::lugar_directo)
                    .collect::<Vec<_>>(),
                antes
            );
        }
    }

    #[test]
    fn detecta_grupo_inconsistente_antes_de_escribir() {
        let mut mundo = Mundo::nuevo(datos_validos()).expect("Mundo válido");
        mundo.actores[1].ubicacion = UbicacionActor::EnLugar(id_lugar(1));
        assert_eq!(
            mundo.trasladar(id_actor(0), id_lugar(1)),
            Err(ErrorTraslado::EstadoInconsistente)
        );
        assert_eq!(mundo.ubicacion_actor(id_actor(0)), Some(id_lugar(0)));
    }

    #[test]
    fn lote_aplica_cambios_en_orden_y_omite_operaciones_idempotentes() {
        let mut mundo = Mundo::nuevo(datos_validos()).expect("Mundo válido");
        let fatigado = caracteristica("fatigado");
        let herido = caracteristica("herido");
        let lote = LoteOperaciones::nuevo(vec![
            OperacionMundo::AnadirCaracteristicaActor {
                actor: id_actor(0),
                caracteristica: fatigado.clone(),
            },
            OperacionMundo::AnadirCaracteristicaActor {
                actor: id_actor(0),
                caracteristica: fatigado.clone(),
            },
            OperacionMundo::QuitarCaracteristicaActor {
                actor: id_actor(0),
                caracteristica: fatigado.clone(),
            },
            OperacionMundo::AnadirCaracteristicaActor {
                actor: id_actor(0),
                caracteristica: herido.clone(),
            },
        ])
        .expect("lote no vacío");

        let cambios = mundo.aplicar_lote(lote).expect("lote válido");
        assert_eq!(
            cambios.como_slice(),
            [
                CambioConfirmado::CaracteristicaActorAnadida {
                    actor: id_actor(0),
                    caracteristica: fatigado.clone(),
                },
                CambioConfirmado::CaracteristicaActorQuitada {
                    actor: id_actor(0),
                    caracteristica: fatigado.clone(),
                },
                CambioConfirmado::CaracteristicaActorAnadida {
                    actor: id_actor(0),
                    caracteristica: herido.clone(),
                },
            ]
        );
        let actor = mundo.actor(id_actor(0)).expect("Actor existente");
        assert!(!actor.tiene_caracteristica(&fatigado));
        assert!(actor.tiene_caracteristica(&herido));
    }

    #[test]
    fn registrar_enemistad_la_crea_una_sola_vez() {
        let mut mundo = Mundo::nuevo(datos_validos()).expect("Mundo válido");
        let enemistad = |a, b| OperacionMundo::RegistrarEnemistad {
            actor: id_actor(a),
            enemigo: id_actor(b),
        };
        let cambios = mundo
            .aplicar_lote(LoteOperaciones::nuevo(vec![enemistad(0, 1)]).unwrap())
            .expect("lote válido");
        assert_eq!(cambios.como_slice().len(), 1);
        // Ya son enemigos, en cualquier sentido: no se repite.
        let cambios = mundo
            .aplicar_lote(LoteOperaciones::nuevo(vec![enemistad(1, 0), enemistad(0, 1)]).unwrap())
            .expect("lote válido");
        assert!(cambios.como_slice().is_empty());
        let enemistades = mundo
            .relaciones_de(ExtremoRelacion::Actor(id_actor(0)))
            .unwrap_or_default()
            .iter()
            .filter_map(|id| mundo.relacion(*id))
            .filter(|r| r.tipo() == TipoRelacion::EnemigoDe)
            .count();
        assert_eq!(enemistades, 1);
    }

    #[test]
    fn lote_fallido_no_confirma_ninguna_operacion_anterior() {
        let mut mundo = Mundo::nuevo(datos_validos()).expect("Mundo válido");
        let antes = mundo.actores.clone();
        let lote = LoteOperaciones::nuevo(vec![
            OperacionMundo::AnadirCaracteristicaActor {
                actor: id_actor(0),
                caracteristica: caracteristica("fatigado"),
            },
            OperacionMundo::Trasladar {
                actor: id_actor(9),
                destino: id_lugar(1),
            },
        ])
        .expect("lote no vacío");

        assert_eq!(
            mundo.aplicar_lote(lote),
            Err(ErrorOperacionMundo::ActorDesconocido { actor: id_actor(9) })
        );
        assert_eq!(mundo.actores, antes);
    }

    #[test]
    fn lote_combina_traslado_de_grupo_y_caracteristicas_atomicamente() {
        let mut mundo = Mundo::nuevo(datos_validos()).expect("Mundo válido");
        let herido = caracteristica("herido");
        let lote = LoteOperaciones::nuevo(vec![
            OperacionMundo::Trasladar {
                actor: id_actor(0),
                destino: id_lugar(1),
            },
            OperacionMundo::AnadirCaracteristicaActor {
                actor: id_actor(1),
                caracteristica: herido.clone(),
            },
        ])
        .expect("lote no vacío");
        let cambios = mundo.aplicar_lote(lote).expect("lote válido");

        assert!(matches!(
            cambios.como_slice(),
            [
                CambioConfirmado::ActoresTrasladados { actores, .. },
                CambioConfirmado::CaracteristicaActorAnadida { actor, caracteristica }
            ] if actores == &vec![id_actor(0), id_actor(1)]
                && *actor == id_actor(1)
                && caracteristica == &herido
        ));
        assert_eq!(mundo.ubicacion_actor(id_actor(0)), Some(id_lugar(1)));
        assert_eq!(mundo.ubicacion_actor(id_actor(1)), Some(id_lugar(1)));
        assert!(
            mundo
                .actor(id_actor(1))
                .expect("Actor existente")
                .tiene_caracteristica(&herido)
        );
    }

    #[test]
    fn lote_vacio_se_rechaza_antes_de_aplicar() {
        assert_eq!(
            LoteOperaciones::nuevo(vec![]),
            Err(ErrorOperacionMundo::LoteVacio)
        );
    }

    #[test]
    fn avanza_fecha_atomicamente() {
        let mut mundo = Mundo::nuevo(datos_validos()).expect("Mundo válido");
        assert_eq!(
            mundo.avanzar_fecha(Duracion::desde_dias(2)),
            Fecha::nueva(2025, Mes::Febrero, 2)
        );
        let limite = Fecha::nueva(9999, Mes::Diciembre, 31).expect("fecha válida");
        mundo.fecha = limite;
        assert_eq!(
            mundo.avanzar_fecha(Duracion::desde_dias(1)),
            Err(ErrorCalendario::Desbordamiento)
        );
        assert_eq!(mundo.fecha(), limite);
    }
    #[test]
    fn preparacion_globales_es_atomica_admite_vacio_y_no_escribe_antes_de_confirmar() {
        let mut mundo = Mundo::nuevo(datos_validos()).unwrap();
        let antes = mundo.clone();
        mundo
            .preparar_operaciones(vec![])
            .unwrap()
            .confirmar(&mut mundo);
        assert_eq!(mundo, antes);
        let operaciones = vec![
            OperacionMundo::EstablecerGlobal {
                clave: clave("nueva"),
                valor: ValorVariableGlobal::Booleana(true),
            },
            OperacionMundo::AnadirCaracteristicaActor {
                actor: id_actor(0),
                caracteristica: caracteristica("herido"),
            },
        ];
        let preparado = mundo.preparar_operaciones(operaciones.clone()).unwrap();
        assert_eq!(mundo, antes);
        assert_eq!(
            preparado.mundo().variable_booleana(&clave("nueva")),
            Ok(true)
        );
        let mut fallido = operaciones;
        fallido.push(OperacionMundo::EstablecerGlobal {
            clave: clave("contador"),
            valor: ValorVariableGlobal::Texto("invalido".into()),
        });
        assert!(mundo.preparar_operaciones(fallido).is_err());
        assert_eq!(mundo, antes);
        preparado.confirmar(&mut mundo);
        assert_eq!(mundo.variable_booleana(&clave("nueva")), Ok(true));
        assert!(
            mundo
                .actor(id_actor(0))
                .unwrap()
                .tiene_caracteristica(&caracteristica("herido"))
        );
    }
}

fn mapa_ubicaciones(relaciones: &[Relacion]) -> BTreeMap<ExtremoRelacion, ExtremoRelacion> {
    relaciones
        .iter()
        .filter(|r| r.tipo.ubica())
        .map(|r| (r.origen, r.destino))
        .collect()
}
/// Un preso está `ApresadoEn` un lugar y quien no lo es, `GuardadoEn`.
/// Devuelve si cambió algo.
fn ajustar_encierros(relaciones: &mut [Relacion]) -> bool {
    let presos: BTreeSet<_> = relaciones
        .iter()
        .filter(|r| r.tipo == TipoRelacion::PrisioneroDe)
        .map(|r| r.origen)
        .collect();
    let mut cambio = false;
    for r in relaciones {
        let debe = match r.tipo {
            TipoRelacion::GuardadoEn if presos.contains(&r.origen) => TipoRelacion::ApresadoEn,
            TipoRelacion::ApresadoEn if !presos.contains(&r.origen) => TipoRelacion::GuardadoEn,
            _ => continue,
        };
        r.tipo = debe;
        cambio = true;
    }
    cambio
}

fn preso_en(relaciones: &[Relacion], actor: IdActor) -> bool {
    relaciones
        .iter()
        .any(|r| r.tipo == TipoRelacion::PrisioneroDe && r.origen == ExtremoRelacion::Actor(actor))
}

/// Agrega la relación si no estaba; devuelve si la agregó.
fn crear_relacion(
    relaciones: &mut Vec<Relacion>,
    tipo: TipoRelacion,
    origen: ExtremoRelacion,
    destino: ExtremoRelacion,
    mercancia: Option<String>,
) -> Result<bool, ErrorOperacionMundo> {
    if relaciones
        .iter()
        .any(|r| r.une(tipo, origen, destino) && r.mercancia == mercancia)
    {
        return Ok(false);
    }
    let id = IdRelacion::desde_posicion(relaciones.len())
        .map_err(|_| ErrorOperacionMundo::EstadoGrupoInconsistente)?;
    relaciones.push(Relacion {
        id,
        tipo,
        origen,
        destino,
        mercancia,
    });
    Ok(true)
}

/// Quita las que cumplen y renumera el resto: el id de una relación es su
/// posición. Quien la llama tiene que rehacer los índices.
fn quitar_relaciones(relaciones: &mut Vec<Relacion>, quitar: impl Fn(&Relacion) -> bool) -> bool {
    let antes = relaciones.len();
    relaciones.retain(|r| !quitar(r));
    if relaciones.len() == antes {
        return false;
    }
    for (posicion, r) in relaciones.iter_mut().enumerate() {
        r.id = IdRelacion::desde_posicion(posicion).expect("posición menor que una ya válida");
    }
    true
}

fn situar_relacion(
    relaciones: &mut Vec<Relacion>,
    elemento: ExtremoRelacion,
    destino: ExtremoRelacion,
) -> Result<(), ErrorOperacionMundo> {
    let tipo = if matches!(destino, ExtremoRelacion::Actor(_)) {
        TipoRelacion::LlevadoPor
    } else {
        TipoRelacion::GuardadoEn
    };
    if let Some(r) = relaciones
        .iter_mut()
        .find(|r| r.origen == elemento && r.tipo.ubica())
    {
        r.tipo = tipo;
        r.destino = destino;
    } else {
        let id = IdRelacion::desde_posicion(relaciones.len())
            .map_err(|_| ErrorOperacionMundo::EstadoGrupoInconsistente)?;
        relaciones.push(Relacion {
            id,
            tipo,
            origen: elemento,
            destino,
            mercancia: None,
        });
    }
    Ok(())
}
fn resolver_ubicacion(
    mut elemento: ExtremoRelacion,
    ubicaciones: &BTreeMap<ExtremoRelacion, ExtremoRelacion>,
    actores: &[Actor],
    colectivos: &[ActorColectivo],
) -> Option<IdLugar> {
    let mut vistos = BTreeSet::new();
    loop {
        if !vistos.insert(elemento) {
            return None;
        }
        if let Some(destino) = ubicaciones.get(&elemento) {
            elemento = *destino;
            continue;
        }
        return match elemento {
            ExtremoRelacion::Lugar(l) => Some(l),
            ExtremoRelacion::Colectivo(c) => colectivos
                .get(c.indice()?)
                .filter(|x| x.id() == c)
                .map(|x| x.lugar()),
            ExtremoRelacion::Actor(a) => {
                colectivos::ubicacion(resolver_actor(actores, a)?.ubicacion, colectivos)
            }
            _ => None,
        };
    }
}
