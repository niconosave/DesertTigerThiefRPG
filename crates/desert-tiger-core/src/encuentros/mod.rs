//! Encuentro local efímero. Cada pulso elige intenciones desde una sola instantánea.
mod adornos;
pub use adornos::{Adorno, Porte};
mod combate;
mod comportamientos;
mod conocimiento;
mod elementos;
mod error;
mod espacio;
pub use error::ErrorEncuentro;
mod generacion;
mod mundo;
pub use generacion::{
    Ambiente, Asentamiento, EscenarioForzado, Franja, HORA_DE_LLEGADA, Mision, SituacionMision,
    Terreno, TipoEscenario, ambientacion, claves_de_caracteristicas, deducir_tipo,
    escenarios_de_desarrollo, misiones_posibles, responsable,
};
#[cfg(test)]
pub(crate) use generacion::{MapaPrueba, RecetaDePrueba};
mod notas;
mod peligro;
mod planes;
mod postura;
mod puertas;
pub use puertas::{RechazoPuerta, ResultadoPuerta};
mod resultado;
mod seguimiento;
mod temple;
mod traza;
mod ubicacion;
mod vigilancia;
pub use combate::{DesenlaceComportamiento, EtapaCarga, MotivoComportamiento};
pub use comportamientos::{ClaseAccion, Papel, TipoComportamiento};
pub use elementos::{AparienciaLocal, EnvolventeLocal};
pub use notas::{IdPaso, PasoTactico};
pub use planes::{DireccionFicha, MotivoBloqueo};
pub use resultado::{CausaFin, ResultadoBien, ResultadoEncuentro, ResultadoFicha};
pub use seguimiento::{
    CambioDireccion, ComportamientoActivo, EstadoComportamiento, FaseComportamiento, FasePlan,
    Frente, MemoriaPlan, SucesoDireccion,
};
pub use temple::EstadoTemple;
pub use traza::{Evaluacion, Traza};
pub use vigilancia::{ALCANCE_VISTA, ClaseDistraccion, PasoVigia, Vigia};

use crate::azar::FuenteAzar;
use crate::{ExtremoRelacion, IdActor, IdObjeto, Mundo};
use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroUsize;

macro_rules! id_local {
    ($n:ident) => {
        #[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
        pub struct $n(pub u16);
    };
}
id_local!(IdFicha);
id_local!(IdElementoLocal);
id_local!(IdEspacio);
id_local!(IdConexion);
id_local!(IdPista);
id_local!(IdPlan);
id_local!(IdComportamiento);
pub const MAX_ANCHO: u16 = 64;
pub const MAX_PROFUNDIDAD: u16 = 64;
pub const MAX_ALTURA: u16 = 16;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ErrorGeometria {
    VolumenInvalido,
    PerfilNoCabe(Posicion),
    VolumenOcupado(IdFicha),
    ReferenciaInvalida,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ImpedimentoOcupacion {
    FueraDeLimites,
    SinApoyoOAltura,
    PuertaCerrada(IdElementoLocal),
    Obstaculo(IdElementoLocal),
    Ficha(IdFicha),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct Posicion {
    pub x: u16,
    pub y: u16,
    pub z: u16,
}
pub type PosicionLocal = Posicion;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EstadoPuerta {
    Abierta,
    Cerrada,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ClaseElemento {
    PuertaManual {
        conexion: IdConexion,
        estado: EstadoPuerta,
    },
    Obstaculo,
    PresenciaProbable,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ElementoLocal {
    pub id: IdElementoLocal,
    pub clase: ClaseElemento,
    pub posicion: Posicion,
    pub alto: u16,
    pub definido: bool,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EspacioLocal {
    pub id: IdEspacio,
    pub nombre: String,
    pub min: Posicion,
    pub max: Posicion,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConexionLocal {
    pub id: IdConexion,
    pub desde: IdEspacio,
    pub hasta: IdEspacio,
    pub recorrido: Vec<Posicion>,
    pub control: Option<IdElementoLocal>,
    pub salida: bool,
}
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ContextoLocal {
    pub espacios: Vec<EspacioLocal>,
    pub conexiones: Vec<ConexionLocal>,
    pub revision_geometria: u64,
    pub revision_conocimiento: u64,
    /// Notas tácticas del escenario.
    pub pasos: Vec<PasoTactico>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PropositoPlan {
    Atacar,
    Rescatar,
    Recuperar,
    Retirarse,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EstadoPlan {
    Activo,
    Suspendido,
    Bloqueado,
    Cumplido,
    Cancelado,
}
/// La manera de actuar de un bando. Cada tipo tiene su lógica en
/// `planes/`: qué comportamiento usa, cuándo pasa a otro plan y qué
/// decisiones le ofrece al jugador.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum TipoPlan {
    // Del grupo.
    /// Llegar al objetivo y actuar sin ser visto.
    Infiltrarse,
    /// Acercarse sin ser visto a un mirador desde donde se ve al objetivo, y
    /// desde ahí escabullirse hasta él o cargar.
    Emboscar,
    /// Llegar al objetivo abiertamente, combatiendo a quien se interponga.
    Asaltar,
    /// Sacar lo que vinieron a buscar por la salida.
    Salir,
    /// Irse sin cumplir el propósito, con los caídos.
    Retirada,
    // De los defensores.
    /// Sostener puestos y rondas, investigar ruidos.
    Vigilar,
    /// Combatir a los intrusos.
    Defender,
    /// Escapar tras el quiebre.
    Huir,
}
impl TipoPlan {
    /// Si el plan es del grupo del jugador.
    pub fn del_grupo(self) -> bool {
        matches!(
            self,
            Self::Infiltrarse | Self::Emboscar | Self::Asaltar | Self::Salir | Self::Retirada
        )
    }
    /// Si el plan del grupo busca no ser visto mientras nadie dio la alarma.
    /// Asaltar es el único que va abiertamente.
    pub fn sigiloso(self) -> bool {
        matches!(
            self,
            Self::Infiltrarse | Self::Emboscar | Self::Salir | Self::Retirada
        )
    }
    /// Si el plan lleva al grupo a la salida, con sus caídos.
    pub fn evacua(self) -> bool {
        matches!(self, Self::Salir | Self::Retirada)
    }
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlanLocal {
    pub tipo: TipoPlan,
    pub id: IdPlan,
    pub proposito: PropositoPlan,
    pub prioridad: u8,
    pub participantes: Vec<IdFicha>,
    pub estado: EstadoPlan,
    pub bloqueo: Option<MotivoBloqueo>,
    /// Por qué existe: el inicial o el cambio de plan que lo creó.
    pub origen: OrigenPlan,
    /// Lugar al que el plan lleva al grupo: el mirador de la emboscada.
    pub puesto: Option<Posicion>,
    /// Lo que el jugador decidió dentro del plan; muere con él.
    pub consignas: Vec<Consigna>,
    /// Cuánto se acercó el grupo a la meta del plan, si es sigiloso.
    pub avance: Avance,
    /// Oportunidades que el jugador ya respondió en este plan.
    pub respondidas: BTreeSet<Situacion>,
}
/// Cuánto avanzó un plan sigiloso hacia su meta y desde cuándo no avanza
/// (ver `planes/sigilo.rs`).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Avance {
    /// Los pasos más cortos a la meta que logró el más cercano del grupo.
    pub mejor: Option<u16>,
    /// Pulsos seguidos sin avanzar.
    pub quietos: u16,
    /// Mientras exploran, la frontera hacia donde van. Cambia cuando
    /// descubren la anterior: eso también es avanzar, y la meta se vuelve a
    /// medir desde ahí.
    pub frontera: Vec<Posicion>,
}
/// Por qué existe un plan.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OrigenPlan {
    Inicial,
    /// La lógica del plan anterior decidió el cambio.
    Cambio {
        desde: IdPlan,
        motivo: MotivoCambioPlan,
    },
    /// El jugador lo eligió ante una oportunidad.
    Eleccion {
        desde: IdPlan,
        opcion: Opcion,
    },
}
/// Criterio por el que un plan pasa a otro.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MotivoCambioPlan {
    /// Algún guardia dio la alarma.
    Descubiertos,
    /// El aviso llegó a todos los defensores.
    TodosAvisados,
    /// Emboscando, el grupo se reunió en el mirador sin ser visto.
    EnPosicion,
    /// La línea se arrimó sin ser vista hasta cerca del enemigo: carga.
    Arrimados,
    /// El grupo no consiguió acercarse sin ser visto en una vuelta de la
    /// ronda.
    SinPasoOculto,
    /// Lo que vinieron a buscar ya es suyo (o se perdió para siempre).
    ObjetivoEnMano,
    /// Lo que sacaban volvió a quedar en el suelo: hay que recuperarlo.
    ObjetivoPerdido,
    /// Ya nadie les cierra el camino a la salida.
    CaminoLibre,
    /// El propio bando se quebró.
    Quiebre,
    /// Los defensores se dispersaron.
    RivalDisperso,
}
/// Lo que el jugador decidió dentro de un plan.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Consigna {
    /// Cargar en cuanto alguien llegue al contacto a tiempo; se cumple al
    /// empezar la carga o al llegar al contacto.
    Cargar,
    /// Pelear antes de salir: la salida espera a que el rival deje de
    /// cerrarles el camino.
    AbrirsePaso,
    /// Ir directo por el jefe rival, cada uno por su lado; se cumple al
    /// lanzarse o al llegar al contacto.
    PorElJefe,
    /// Emboscando: acercarse todos sin ser vistos hasta el objetivo y
    /// atacarlo al llegar.
    Escabullirse,
    /// Al formar línea y cargar (emboscando, o infiltrándose sin paso
    /// oculto): la línea se arrima sin ser vista al enemigo más cercano y,
    /// ya cerca, carga.
    Arrimarse,
    /// Descubiertos: hacerse fuertes en un lugar fácil de defender y pelear
    /// con los que vengan. Se cumple cuando el rival se quiebra o cuando
    /// nadie da el primer paso.
    Resistir,
    /// Descubiertos en un robo o un rescate: ir derecho por lo que vinieron
    /// a buscar, peleando solo con quien se interponga.
    AlObjetivo,
    /// Saliendo sin paso oculto: salir a la carrera, sin esconderse.
    ALaCarrera,
}
/// Situación en la que un plan le ofrece al jugador decidir.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Situacion {
    /// Un guardia los descubrió mientras se infiltraban.
    Descubiertos,
    /// Emboscando, el grupo llegó sin ser visto a un mirador desde donde ve
    /// al objetivo.
    EnPosicion,
    /// Saliendo con lo que vinieron a buscar, el rival les cierra el paso.
    Rodeados,
    /// Nadie toma la iniciativa: ningún bando acorta la distancia al otro
    /// ni sale a buscarlo, se vean o no.
    Inactividad,
    /// Infiltrándose o emboscando, el grupo no encontró cómo acercarse sin
    /// ser visto en una vuelta de la ronda.
    SinPasoOculto,
    /// Rescatando, liberaron al cautivo con la alarma dada.
    Liberado,
    /// El grupo no consigue avanzar.
    SinAvance,
    /// Hay caídos que no se pudieron sacar.
    EvacuacionIncompleta { caidos: Vec<IdFicha> },
}
impl Situacion {
    /// Si puede volver a ofrecerse en el mismo plan después de respondida.
    pub fn repetible(&self) -> bool {
        matches!(
            self,
            Self::Inactividad | Self::SinAvance | Self::EvacuacionIncompleta { .. }
        )
    }
}
/// Una de las opciones de una oportunidad.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Opcion {
    /// Que el plan siga su propio criterio.
    DejarDecidir,
    Cargar,
    /// Acercarse sin ser vistos hasta el objetivo y atacarlo.
    Escabullirse,
    /// Hacerse fuertes y pelear con los que tienen cerca.
    Defenderse,
    /// Lanzarse por lo que vinieron a buscar: el objetivo, el botín o el
    /// cautivo. Sin paso oculto, ir a la carrera.
    PorElObjetivo,
    Retirarse,
    AbrirsePaso,
    SeguirSaliendo,
    Esperar,
    Reintentar,
    Auxiliar,
    Abandonar,
}
/// Decisión que un plan le ofrece al jugador. Mientras está pendiente el
/// encuentro no avanza.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Oportunidad {
    pub plan: IdPlan,
    pub situacion: Situacion,
    pub opciones: Vec<Opcion>,
}
impl Oportunidad {
    /// La opción que deja al plan seguir con su propio criterio, sin
    /// ordenarle nada.
    pub fn por_defecto(&self) -> Opcion {
        [
            Opcion::DejarDecidir,
            Opcion::SeguirSaliendo,
            Opcion::Esperar,
            Opcion::Reintentar,
            Opcion::Auxiliar,
        ]
        .into_iter()
        .find(|o| self.opciones.contains(o))
        .unwrap_or(self.opciones[0])
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MaterialLocal {
    Piedra,
    Madera,
    Metal,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Celda {
    Aire,
    Suelo,
    Muro,
    Solido(MaterialLocal),
    Vacio,
    /// Agua sobre un fondo sólido; no tapa la vista (contrato 15, 4.4).
    Agua(Agua),
}
/// La clase de agua: cambia cómo se ve, no cómo se juega.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Agua {
    Mar,
    Rio(Rumbo),
    Estancada,
}
/// Hacia dónde corre un río.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Rumbo {
    Norte,
    Sur,
    Este,
    Oeste,
}
impl Rumbo {
    /// Después de girar el plano un cuarto de vuelta (el oeste queda al
    /// norte).
    pub(crate) fn girado(self) -> Self {
        match self {
            Self::Norte => Self::Este,
            Self::Este => Self::Sur,
            Self::Sur => Self::Oeste,
            Self::Oeste => Self::Norte,
        }
    }
    /// Después de reflejar el plano de norte a sur.
    pub(crate) fn reflejado(self) -> Self {
        match self {
            Self::Norte => Self::Sur,
            Self::Sur => Self::Norte,
            otro => otro,
        }
    }
}
/// Los personajes sin nombre que solo existen en el encuentro (contrato 15,
/// 4.14).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum ClaseGenerico {
    Guardia,
    Sirviente,
    /// Sirve a quien gobierna el lugar (contrato 15, 4.16).
    GuardiaCiudad,
    /// Soldado fuera de guardia en el fuerte: sirve al jefe y no vigila
    /// hasta que se entera (contrato 15, 4.16.3).
    Soldado,
    /// Anda por ahí: dónde anda y si se queda en un lugar (4.16).
    Gente {
        sitio: Sitio,
        quieto: bool,
    },
}

/// Dónde anda la gente: elige su lista de oficios en el contenido
/// (contrato 15, 4.16).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Sitio {
    BarrioViejo,
    BarrioNuevo,
    Mercado,
    Agua,
    GranPuerto,
}

/// Quién es una ficha: un actor del mundo o un genérico.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Identidad {
    Actor(IdActor),
    /// Sin nombre; `numero` empieza en 1 dentro de cada clase.
    Generico {
        clase: ClaseGenerico,
        numero: u8,
    },
}

impl Identidad {
    pub fn actor(self) -> Option<IdActor> {
        match self {
            Self::Actor(a) => Some(a),
            Self::Generico { .. } => None,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Ficha {
    pub id: IdFicha,
    pub cautivo: bool,
    pub identidad: Identidad,
    pub posicion: Posicion,
    pub aliado: bool,
    pub golpes: u8,
    pub ataque: i16,
    pub defensa: i16,
    /// Modifica el temple.
    pub orgulloso: bool,
    /// Cumple siempre su rutina de guardia; sin disciplina, se distrae
    /// (contrato 15, 4.13).
    pub disciplinado: bool,
    pub salio: bool,
    pub transportado_por: Option<IdFicha>,
    /// Estaba ahí y no pelea: un sirviente. Ve, grita y huye.
    pub presente: bool,
    /// Duerme en una cama: no ve hasta que lo despiertan (contrato 15,
    /// 4.17).
    pub dormido: bool,
}
impl Ficha {
    /// El actor del mundo, si no es un genérico.
    pub fn actor(&self) -> Option<IdActor> {
        self.identidad.actor()
    }
    /// Puede actuar y pelea: no es un presente. Todo lo que busca rivales
    /// o compañeros de pelea usa esto (contrato 15, 4.14).
    pub fn pelea(&self) -> bool {
        self.puede_actuar() && !self.presente
    }
    /// Gente de la calle o guardia de la ciudad: no son del jefe (contrato
    /// 15, 4.16).
    #[cfg(test)]
    pub(crate) fn de_la_calle(&self) -> bool {
        self.de_la_ciudad()
            || self.soldado()
            || matches!(
                self.identidad,
                Identidad::Generico {
                    clase: ClaseGenerico::Gente { .. },
                    ..
                }
            )
    }
    /// Si se dibuja su cono de visión: los guardias del jefe despiertos. La
    /// gente, los sirvientes, los soldados fuera de guardia y la guardia de
    /// la ciudad ven igual, pero se muestran con una flecha (4.17).
    pub fn cono_visible(&self) -> bool {
        self.pelea() && !self.de_la_ciudad() && !self.dormido
    }
    /// Soldado fuera de guardia (contrato 15, 4.16.3).
    pub fn soldado(&self) -> bool {
        matches!(
            self.identidad,
            Identidad::Generico {
                clase: ClaseGenerico::Soldado,
                ..
            }
        )
    }
    /// De la guardia de la ciudad (contrato 15, 4.16).
    pub fn de_la_ciudad(&self) -> bool {
        matches!(
            self.identidad,
            Identidad::Generico {
                clase: ClaseGenerico::GuardiaCiudad,
                ..
            }
        )
    }
    /// Gente de la calle: su lugar (0 calle, 1 mercado, 2 agua) y si se
    /// queda quieta. Los trabajadores del gran puerto no: van a tareas,
    /// como los sirvientes (contrato 15, 4.16).
    pub(crate) fn lugar_de_gente(&self) -> Option<(usize, bool)> {
        let Identidad::Generico {
            clase: ClaseGenerico::Gente { sitio, quieto },
            ..
        } = self.identidad
        else {
            return None;
        };
        let lugar = match sitio {
            Sitio::BarrioViejo | Sitio::BarrioNuevo => 0,
            Sitio::Mercado => 1,
            Sitio::Agua => 2,
            Sitio::GranPuerto => return None,
        };
        Some((lugar, quieto))
    }
    pub fn puede_actuar(&self) -> bool {
        !self.cautivo && self.golpes < 2 && !self.salio && self.transportado_por.is_none()
    }
    pub fn muerto(&self) -> bool {
        self.golpes >= 3
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Desenlace {
    Exito,
    Retirada,
    Captura { captor: IdActor },
    Derrota,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Suceso {
    InteraccionPuerta {
        ficha: IdFicha,
        elemento: IdElementoLocal,
        solicitado: EstadoPuerta,
        resultado: ResultadoPuerta,
    },
    PuertaCambiada {
        elemento: IdElementoLocal,
        por: IdFicha,
        estado: EstadoPuerta,
    },
    ObjetoRecogido {
        por: IdFicha,
    },
    Liberado {
        ficha: IdFicha,
        por: IdFicha,
    },
    Paso {
        ficha: IdFicha,
        desde: Posicion,
        hasta: Posicion,
    },
    Golpe {
        atacante: IdFicha,
        blanco: IdFicha,
        acierto: bool,
        reaccion: bool,
    },
    Recogido {
        ficha: IdFicha,
        por: IdFicha,
    },
    Soltado {
        ficha: IdFicha,
        por: IdFicha,
    },
    ComportamientoIniciado {
        aliado: bool,
        tipo: TipoComportamiento,
        motivo: MotivoComportamiento,
        participantes: Vec<IdFicha>,
        respuesta: bool,
    },
    FaseComportamiento {
        aliado: bool,
        tipo: TipoComportamiento,
        fase: FaseComportamiento,
    },
    DesenlaceComportamiento {
        aliado: bool,
        tipo: TipoComportamiento,
        desenlace: DesenlaceComportamiento,
    },
    /// La línea de una carga deja de avanzar en bloque y acomete: cada
    /// participante ya tiene su casilla de ataque y su camino.
    Acometida {
        aliado: bool,
        participantes: Vec<IdFicha>,
    },
    Cede {
        ficha: IdFicha,
        por: IdFicha,
        desde: Posicion,
        hasta: Posicion,
    },
    Herida {
        atacante: IdFicha,
        blanco: IdFicha,
    },
    Duda {
        ficha: IdFicha,
    },
    Quiebre {
        aliado: bool,
    },
    Huyo {
        ficha: IdFicha,
    },
    /// Un guardia sin disciplina se distrae: mira a otro lado o se aparta.
    Distraccion {
        guardia: IdFicha,
        clase: ClaseDistraccion,
    },
    /// Un guardia oye un ruido del grupo y va a mirar.
    Oye {
        guardia: IdFicha,
        ruido: Posicion,
    },
    /// Un guardia ve a un intruso (o lo golpean) y da la alarma.
    Alarma {
        guardia: IdFicha,
        intruso: IdFicha,
    },
    /// Un guardia que sabe del grupo grita, y los compañeros que lo oyen se
    /// enteran.
    Grito {
        guardia: IdFicha,
        oyentes: Vec<IdFicha>,
    },
    /// `ficha` dio un paso pegada a `guardia`, que no se había enterado;
    /// `oida` dice si la oyó (y entonces los descubrió).
    Pisada {
        ficha: IdFicha,
        guardia: IdFicha,
        oida: bool,
    },
    /// La ficha busca a rivales que todavía no ubicó: no ubicó a ninguno de
    /// los que ve, o quiso golpear a uno que no ubicó (y no pudo).
    Orientarse {
        ficha: IdFicha,
    },
    /// Un bando ve que el rival puede alcanzarlo pronto.
    Alerta {
        aliado: bool,
        ficha: IdFicha,
        rival: IdFicha,
    },
    /// Un bando cambia de plan.
    CambioPlan {
        aliado: bool,
        desde: TipoPlan,
        hacia: TipoPlan,
        origen: OrigenPlan,
    },
    /// El jugador eligió ante una oportunidad.
    Eleccion {
        situacion: Situacion,
        opcion: Opcion,
    },
}
impl Suceso {
    pub fn es_progreso(&self) -> bool {
        match self {
            Self::Golpe { acierto, .. } => *acierto,
            Self::InteraccionPuerta { resultado, .. } => matches!(
                resultado,
                ResultadoPuerta::Cambiada | ResultadoPuerta::Concurrente { .. }
            ),
            Self::ComportamientoIniciado { .. }
            | Self::FaseComportamiento { .. }
            | Self::DesenlaceComportamiento { .. }
            | Self::Acometida { .. }
            | Self::Herida { .. }
            | Self::Duda { .. }
            | Self::Quiebre { .. }
            | Self::Alerta { .. }
            | Self::CambioPlan { .. }
            | Self::Eleccion { .. } => false,
            _ => true,
        }
    }
}
/// Transformaciones explícitas de autor, sin simular su causa narrativa.
#[derive(Clone, Debug)]
pub enum ComandoEncuentro {
    Voxel { posicion: Posicion, terreno: Celda },
    Despejar { posicion: Posicion, alto: u16 },
    Reubicar { actor: IdActor, posicion: Posicion },
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Botin {
    pub ubicacion_inicial: ExtremoRelacion,
    pub objeto: IdObjeto,
    pub posicion: Posicion,
    pub portador: Option<IdFicha>,
    pub fuera: bool,
}

/// Datos derivados del encuentro (contrato 16, 4.1.6). No son parte de su
/// identidad: dos encuentros con el mismo estado son iguales aunque uno tenga
/// el índice armado y el otro no. Clonar copia punteros.
#[derive(Clone, Default)]
pub(crate) struct Derivados {
    indice: std::cell::OnceCell<std::sync::Arc<mundo::IndiceMundo>>,
    pizarra: std::cell::RefCell<mundo::perspectiva::Pizarra>,
}
impl PartialEq for Derivados {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}
impl Eq for Derivados {}
impl std::fmt::Debug for Derivados {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Derivados { .. }")
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Encuentro {
    pub lugar: crate::IdLugar,
    pub botin: Option<Botin>,
    pub rescate: bool,
    pub tipo: TipoEscenario,
    pub referencias: BTreeMap<String, Posicion>,
    pub ancho: u16,
    pub alto: u16,
    pub altura: u16,
    celdas: Vec<Celda>,
    pub elementos: Vec<ElementoLocal>,
    /// Los adornos, donde están (contrato 15, 4.15).
    pub adornos: BTreeMap<Posicion, Adorno>,
    pub contexto: ContextoLocal,
    pub planes: Vec<PlanLocal>,
    interacciones_puerta: BTreeMap<IdFicha, (IdPlan, IdElementoLocal, EstadoPuerta)>,
    puertas_inicio: BTreeMap<IdElementoLocal, EstadoPuerta>,
    direcciones: BTreeMap<IdFicha, DireccionFicha>,
    proximo_comportamiento: u16,
    limite_direccion: u16,
    transiciones_direccion: u16,
    comportamientos: BTreeMap<IdComportamiento, ComportamientoActivo>,
    memoria_planes: BTreeMap<IdPlan, MemoriaPlan>,
    historial_direccion: Vec<SucesoDireccion>,
    rutas_decision: BTreeMap<IdFicha, BTreeMap<Posicion, (u32, Posicion)>>,
    /// Datos derivados (contrato 16, 4.1.6): no son parte de la identidad.
    derivados: Derivados,
    pub fichas: Vec<Ficha>,
    pub objetivo: Option<IdFicha>,
    /// Quien manda a los defensores, si alguien lo hace: no siempre es el
    /// objetivo (en un rescate, el objetivo es el cautivo y manda su captor).
    lider_defensores: Option<IdFicha>,
    /// Quien gobierna el lugar: en su nombre captura la guardia de la
    /// ciudad (contrato 15, 4.16).
    gobernante: Option<IdActor>,
    /// La hora del encuentro, de 0 a 23 (contrato 15, 4.17).
    pub hora: u8,
    /// Los espacios públicos: calles, plazas y amarre fuera del
    /// asentamiento. Lo demás es privado (contrato 15, 4.16.2).
    publicos: BTreeSet<IdEspacio>,
    /// Los vigías con razón para desconfiar del grupo por quién es: dan la
    /// alarma al verlo en cualquier casilla (contrato 15, 4.16.2).
    desconfian: BTreeSet<IdFicha>,
    pub entrada: Posicion,
    pub pulso: u64,
    pub descubierta: bool,
    espacios_descubiertos: BTreeSet<IdEspacio>,
    /// Terreno que recuerda el grupo, por casilla (orden de `celdas`);
    /// `None` = nunca visto. Vacío hasta el primer recuerdo.
    memoria_terreno: Vec<Option<Celda>>,
    /// Sube cada vez que cambia la memoria del grupo (terreno o elementos):
    /// es parte de la clave de su vista en la pizarra.
    version_memoria: u64,
    memoria_elementos: BTreeMap<IdElementoLocal, ElementoLocal>,
    pub sucesos: Vec<Suceso>,
    /// Traza de desarrollo del último pulso.
    pub traza: Vec<Traza>,
    /// Bandos en alerta.
    alerta: BTreeSet<bool>,
    /// Paso elegido para cada actor que avanza o espera en guardia.
    /// Movimientos tácticos planificados para el pulso.
    movimientos: BTreeMap<IdFicha, postura::Movimiento>,
    /// Distancia entre bandos y pulsos sin acortarla (inactividad).
    medicion: postura::Medicion,
    pub desenlace: Option<Desenlace>,
    pub capturas: BTreeMap<IdFicha, IdFicha>,
    pub resultado: Option<ResultadoEncuentro>,
    pub decision_evacuacion: Vec<IdFicha>,
    /// Decisión que espera al jugador: el encuentro no avanza hasta que elija.
    pub oportunidad: Option<Oportunidad>,
    /// Sucesos de las decisiones del jugador entre pulsos: se registran al
    /// empezar el pulso siguiente.
    sucesos_pendientes: Vec<Suceso>,
    abandonados_confirmados: BTreeSet<IdFicha>,
    evacuados: BTreeMap<IdFicha, IdFicha>,
    prioridad: Vec<usize>,
    sin_progreso: u8,
    pub bloqueado: bool,
    /// Opción de desarrollo: los golpes no hieren al grupo (un acierto solo
    /// lo hace ceder). Para probar escenarios sin perder cada pelea.
    pub invulnerables: bool,
    /// Temple por bando (aliado = true).
    temple: BTreeMap<bool, EstadoTemple>,
    /// Marca de cierre: todos los defensores huyeron.
    pub rival_disperso: bool,
    /// Bandos que perdieron un compañero en el pulso anterior.
    caida_reciente: BTreeSet<bool>,
    /// Rutina y estado de cada guardia mientras el grupo se infiltra.
    vigias: BTreeMap<IdFicha, vigilancia::Vigia>,
    /// Algún guardia descubrió al grupo. No quiere decir que todos lo sepan:
    /// ver `enterados`.
    pub alarma: bool,
    /// Los guardias que saben del grupo: lo vieron, los golpearon o oyeron
    /// el grito de un compañero. El resto sigue su rutina.
    pub enterados: BTreeSet<IdFicha>,
    /// Lo que vigilarán los guardias que ve el grupo en los próximos pulsos.
    vigilancia_prevista: Vec<BTreeSet<Posicion>>,
    /// Lo que esos guardias vigilan siempre, de vuelta en su rutina: cuenta
    /// más allá del horizonte de la previsión.
    vigilancia_siempre: BTreeSet<Posicion>,
    /// Lo que esos guardias vigilarán alguna vez: lo de afuera está a salvo.
    vigilancia_alguna_vez: BTreeSet<Posicion>,
    /// Puertas cerradas que, al abrirlas, oiría alguno de esos guardias.
    puertas_oidas: BTreeSet<IdElementoLocal>,
    /// Hubo un acto del grupo: un golpe o una herida entre bandos, un robo
    /// o una liberación (contrato 15, 4.18).
    hubo_acto: bool,
    /// Rivales que cada ficha veía al cierre del último pulso; `None` antes
    /// del primero. Ver `ubicacion`.
    vistas: Option<BTreeMap<IdFicha, BTreeSet<IdFicha>>>,
    /// Rivales que cada ficha ya ubicó.
    ubicados: BTreeMap<IdFicha, BTreeSet<IdFicha>>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Intento {
    Esperar,
    Mover(Posicion),
    Atacar(usize),
    Recoger(usize),
    /// Dejar en el suelo a quien se carga.
    Soltar,
    Liberar,
    TomarObjeto,
    Salir,
    Abrir(IdElementoLocal),
    Cerrar(IdElementoLocal),
    /// Abandonar el tablero por el borde al huir.
    Huir,
}
fn sortear(azar: &mut dyn FuenteAzar, n: usize) -> Result<usize, ErrorEncuentro> {
    azar.elegir_indice(NonZeroUsize::new(n).ok_or("sorteo vacío")?)
        .map_err(|e| ErrorEncuentro::Azar(e.to_string()))
}
/// Quiénes pueden ir a su destino: está libre, o quien lo ocupa también se
/// mueve. Compañeros que se cruzan o rotan (un ciclo que vuelve al primero,
/// todos del mismo bando) se mueven juntos; entre rivales, no.
fn movimientos_permitidos(destinos: &BTreeMap<usize, Posicion>, fichas: &[Ficha]) -> Vec<usize> {
    fn disponible(
        i: usize,
        origen: usize,
        d: &BTreeMap<usize, Posicion>,
        f: &[Ficha],
        visitados: &mut BTreeSet<usize>,
    ) -> bool {
        if !visitados.insert(i) {
            return i == origen && visitados.iter().all(|&k| f[k].aliado == f[origen].aliado);
        }
        let Some(p) = d.get(&i) else {
            return false;
        };
        if let Some(j) = f
            .iter()
            .enumerate()
            .find_map(|(j, f)| (j != i && f.puede_actuar() && f.posicion == *p).then_some(j))
        {
            disponible(j, origen, d, f, visitados)
        } else {
            true
        }
    }
    destinos
        .keys()
        .copied()
        .filter(|&i| disponible(i, i, destinos, fichas, &mut BTreeSet::new()))
        .collect()
}

/// Cada casilla para uno solo: el primero en prioridad que la quiere. Si ese
/// no puede moverse (la casilla a la que va no se libera), la toma el
/// siguiente que la quiere y sí puede: un cruce posible no se pierde porque
/// otro de más prioridad quería la misma casilla.
fn repartir_destinos(
    aspirantes: &[(usize, Posicion)],
    reservados: &BTreeSet<Posicion>,
    fichas: &[Ficha],
) -> BTreeMap<usize, Posicion> {
    let mut descartados = BTreeSet::new();
    loop {
        let mut tomadas = reservados.clone();
        let mut destinos = BTreeMap::new();
        for &(i, p) in aspirantes {
            if !descartados.contains(&i) && tomadas.insert(p) {
                destinos.insert(i, p);
            }
        }
        let permitidos: BTreeSet<usize> = movimientos_permitidos(&destinos, fichas)
            .into_iter()
            .collect();
        let trabados: Vec<usize> = destinos
            .iter()
            .filter(|&(i, p)| {
                !permitidos.contains(i)
                    && aspirantes
                        .iter()
                        .any(|(j, q)| q == p && j != i && !descartados.contains(j))
            })
            .map(|(i, _)| *i)
            .collect();
        if trabados.is_empty() {
            return destinos;
        }
        descartados.extend(trabados);
    }
}

fn distancia(a: Posicion, b: Posicion) -> u16 {
    a.x.abs_diff(b.x).max(a.y.abs_diff(b.y))
}
/// Fichas detenidas, fichas que cedieron y casillas reservadas por los ceses.
type GolpesResueltos = (BTreeSet<usize>, BTreeSet<usize>, BTreeSet<Posicion>);
impl Encuentro {
    /// Huella del estado tras un pulso (FNV-1a de 64 bits): sirve para
    /// comprobar que un refactor no cambia el comportamiento (contrato 16).
    pub fn huella_pulso(&self) -> u64 {
        struct Fnv(u64);
        impl std::fmt::Write for Fnv {
            fn write_str(&mut self, s: &str) -> std::fmt::Result {
                for b in s.bytes() {
                    self.0 = (self.0 ^ u64::from(b)).wrapping_mul(0x100000001b3);
                }
                Ok(())
            }
        }
        use std::fmt::Write as _;
        let mut h = Fnv(0xcbf29ce484222325);
        for b in self.pulso.to_le_bytes() {
            h.0 = (h.0 ^ u64::from(b)).wrapping_mul(0x100000001b3);
        }
        let _ = write!(h, "{:?}", self.fichas);
        let _ = write!(
            h,
            "{:?}{:?}{:?}",
            self.sucesos, self.desenlace, self.oportunidad
        );
        for f in &self.fichas {
            let _ = write!(h, "{:?}", self.direcciones.get(&f.id));
        }
        let _ = write!(h, "{:?}", self.comportamientos);
        h.0
    }

    pub fn espacio_en(&self, p: Posicion) -> Option<IdEspacio> {
        crate::perfil::contar("espacio_en");
        let indice = self.indice_mundo();
        match indice.dims.casilla(p) {
            Some(c) => indice
                .espacio(c)
                .map(|i| self.contexto.espacios[usize::from(i)].id),
            None => self.espacio_en_por_lista(p),
        }
    }

    /// El índice del mundo; se arma en la primera consulta después de un
    /// cambio de estructura.
    #[inline]
    pub(crate) fn indice_mundo(&self) -> &mundo::IndiceMundo {
        self.derivados
            .indice
            .get_or_init(|| std::sync::Arc::new(mundo::IndiceMundo::construir(self)))
    }

    /// Cambió la estructura (elementos, espacios o conexiones): los datos
    /// derivados se vuelven a armar cuando se necesiten.
    /// También cambia la estructura cuando un comando toca `celdas`. Las
    /// pruebas que arman escenarios a mano la llaman después de hacerlo.
    pub(crate) fn estructura_cambiada(&mut self) {
        self.derivados = Derivados::default();
    }

    pub(super) fn espacio_en_por_lista(&self, p: Posicion) -> Option<IdEspacio> {
        self.contexto
            .espacios
            .iter()
            .find(|e| {
                (e.min.x..=e.max.x).contains(&p.x)
                    && (e.min.y..=e.max.y).contains(&p.y)
                    && (e.min.z..=e.max.z).contains(&p.z)
            })
            .map(|e| e.id)
    }

    pub fn conexiones_desde(&self, espacio: IdEspacio) -> impl Iterator<Item = &ConexionLocal> {
        self.contexto
            .conexiones
            .iter()
            .filter(move |c| c.desde == espacio || c.hasta == espacio)
    }
    pub fn terreno_descubierto(&self, p: Posicion) -> bool {
        self.espacio_en(p)
            .is_some_and(|id| self.espacios_descubiertos.contains(&id))
    }

    fn conexion_abierta(&self, c: &ConexionLocal) -> bool {
        c.control.is_none_or(|id| {
            self.elementos.iter().any(|e| {
                e.id == id
                    && matches!(
                        e.clase,
                        ClaseElemento::PuertaManual {
                            estado: EstadoPuerta::Abierta,
                            ..
                        }
                    )
            })
        })
    }

    pub fn ficha_observable(&self, f: &Ficha) -> bool {
        if f.aliado && !f.cautivo {
            return true;
        }
        let Some(destino) = self.espacio_en(f.posicion) else {
            return false;
        };
        self.espacio_observable(destino)
    }

    fn espacio_observable(&self, destino: IdEspacio) -> bool {
        if !self.espacios_descubiertos.contains(&destino) {
            return false;
        }
        self.fichas
            .iter()
            .filter(|a| a.aliado && !a.cautivo && !a.salio && !a.muerto())
            .filter_map(|a| self.espacio_en(a.posicion))
            .any(|origen| {
                origen == destino
                    || self.conexiones_desde(origen).any(|c| {
                        !c.salida
                            && (c.desde == destino || c.hasta == destino)
                            && self.conexion_abierta(c)
                    })
            })
    }

    fn recordar_terreno(&mut self) {
        let _perfil = crate::perfil::medir("recordar_terreno");
        let observables: BTreeSet<_> = self
            .espacios_descubiertos
            .iter()
            .copied()
            .filter(|&id| self.espacio_observable(id))
            .collect();
        self.recordar_espacios(&observables);
        for e in &self.elementos {
            if self
                .espacio_en(e.posicion)
                .is_some_and(|id| observables.contains(&id))
            {
                if self.memoria_elementos.get(&e.id) != Some(e) {
                    self.memoria_elementos.insert(e.id, e.clone());
                    self.version_memoria += 1;
                }
            }
        }
    }

    /// Guarda en la memoria del grupo el terreno de esos espacios, como
    /// está ahora.
    pub(super) fn recordar_espacios(&mut self, espacios: &BTreeSet<IdEspacio>) {
        let _perfil = crate::perfil::medir("recordar_espacios");
        if espacios.is_empty() {
            return;
        }
        if self.memoria_terreno.len() != self.celdas.len() {
            self.memoria_terreno.resize(self.celdas.len(), None);
        }
        // Se recorre la caja de cada espacio y se escribe donde el primer
        // espacio que contiene la casilla es uno de los pedidos: lo mismo que
        // filtrar todas las casillas por `espacio_en`.
        let indice = std::sync::Arc::clone(
            self.derivados
                .indice
                .get_or_init(|| std::sync::Arc::new(mundo::IndiceMundo::construir(self))),
        );
        let dims = indice.dims;
        for e in &self.contexto.espacios {
            if !espacios.contains(&e.id) {
                continue;
            }
            for z in e.min.z..=e.max.z.min(dims.altura.saturating_sub(1)) {
                for y in e.min.y..=e.max.y.min(dims.alto.saturating_sub(1)) {
                    for x in e.min.x..=e.max.x.min(dims.ancho.saturating_sub(1)) {
                        let Some(c) = dims.casilla(Posicion { x, y, z }) else {
                            continue;
                        };
                        if indice.espacio(c).is_some_and(|i| {
                            espacios.contains(&self.contexto.espacios[usize::from(i)].id)
                        }) {
                            let nueva = Some(self.celdas[c.indice()]);
                            if self.memoria_terreno[c.indice()] != nueva {
                                self.memoria_terreno[c.indice()] = nueva;
                                self.version_memoria += 1;
                            }
                        }
                    }
                }
            }
        }
    }

    /// Si los golpes no pueden herir a esta ficha (opción de desarrollo).
    fn invulnerable(&self, f: &Ficha) -> bool {
        self.invulnerables && f.aliado
    }

    pub fn terreno_recordado(&self, p: Posicion) -> Option<Celda> {
        let c = self.indice_mundo().dims.casilla(p)?;
        self.memoria_terreno.get(c.indice()).copied().flatten()
    }

    pub fn indice_objetivo(&self) -> Option<usize> {
        let id = self.objetivo?;
        self.fichas.iter().position(|f| f.id == id)
    }

    pub fn ficha(&self, id: IdFicha) -> Option<&Ficha> {
        self.fichas.iter().find(|f| f.id == id)
    }

    pub fn objetivo_mundo(&self) -> ExtremoRelacion {
        if let Some(b) = &self.botin {
            ExtremoRelacion::Objeto(b.objeto)
        } else {
            ExtremoRelacion::Actor(self.objetivo_actor().expect("objetivo actor"))
        }
    }
    pub fn objetivo_actor(&self) -> Option<IdActor> {
        self.indice_objetivo().and_then(|i| self.fichas[i].actor())
    }
    /// Vinieron a matar a alguien de la banda (no a robar ni a rescatar).
    pub fn mision_de_matar(&self) -> bool {
        !self.rescate
            && self.botin.is_none()
            && self
                .objetivo
                .and_then(|id| self.ficha(id))
                .is_some_and(|f| !f.aliado)
    }
    pub fn objetivo_muerto(&self) -> bool {
        self.indice_objetivo()
            .is_some_and(|i| self.fichas[i].muerto())
    }
    pub fn extraccion_fuera(&self) -> bool {
        self.rescatado_fuera() || self.botin.as_ref().is_some_and(|b| b.fuera)
    }
    pub fn rescatado_fuera(&self) -> bool {
        self.rescate
            && self.fichas[self.indice_objetivo().unwrap()].salio
            && !self.fichas[self.indice_objetivo().unwrap()].muerto()
    }
    pub fn aplicar_comandos(
        &mut self,
        comandos: &[ComandoEncuentro],
        mundo: &Mundo,
    ) -> Result<(), ErrorEncuentro> {
        let mut candidato = self.clone();
        for comando in comandos {
            let posicion = match comando {
                ComandoEncuentro::Voxel { posicion, .. }
                | ComandoEncuentro::Despejar { posicion, .. }
                | ComandoEncuentro::Reubicar { posicion, .. } => *posicion,
            };
            if candidato.terreno(posicion).is_none() {
                return Err(ErrorEncuentro::PosicionFueraDeLimites(posicion));
            }
            let alto_editado = match *comando {
                ComandoEncuentro::Voxel { .. } => 1,
                ComandoEncuentro::Despejar { alto, .. } => alto,
                ComandoEncuentro::Reubicar { .. } => 0,
            };
            if alto_editado > 0
                && candidato.elementos.iter().any(|e| {
                    e.posicion.x == posicion.x
                        && e.posicion.y == posicion.y
                        && posicion.z < e.posicion.z.saturating_add(e.alto)
                        && e.posicion.z < posicion.z.saturating_add(alto_editado)
                })
            {
                return Err("la edición de terreno intersecta un elemento local".into());
            }
            match *comando {
                ComandoEncuentro::Voxel { terreno, .. } => {
                    if terreno != Celda::Aire
                        && (posicion == candidato.entrada
                            || candidato
                                .botin
                                .as_ref()
                                .is_some_and(|b| !b.fuera && b.posicion == posicion)
                            || candidato
                                .fichas
                                .iter()
                                .any(|f| !f.salio && f.posicion == posicion))
                    {
                        return Err("terreno bloquea una ficha o la salida".into());
                    }
                    let indice = usize::from(
                        ((posicion.z * candidato.alto + posicion.y) * candidato.ancho) + posicion.x,
                    );
                    candidato.celdas[indice] = terreno;
                    candidato.estructura_cambiada();
                }
                ComandoEncuentro::Despejar { alto, .. } => {
                    if alto == 0
                        || posicion.z == 0
                        || posicion.z.saturating_add(alto) > candidato.altura
                    {
                        return Err("despeje inválido".into());
                    }
                    for z in posicion.z..posicion.z + alto {
                        let p = Posicion { z, ..posicion };
                        if candidato
                            .fichas
                            .iter()
                            .any(|f| f.puede_actuar() && f.posicion == p)
                        {
                            return Err("despeje intersecta ficha".into());
                        }
                        let indice = usize::from(
                            ((z * candidato.alto + posicion.y) * candidato.ancho) + posicion.x,
                        );
                        candidato.celdas[indice] = Celda::Aire;
                        candidato.estructura_cambiada();
                    }
                }
                ComandoEncuentro::Reubicar { actor, .. } => {
                    if !candidato.suelo(posicion) {
                        return Err("destino no transitable".into());
                    }
                    let indice = candidato
                        .fichas
                        .iter()
                        .position(|f| f.actor() == Some(actor))
                        .ok_or("actor fuera del encuentro")?;
                    if !candidato.fichas[indice].puede_actuar()
                        || candidato
                            .fichas
                            .iter()
                            .any(|f| f.transportado_por == Some(candidato.fichas[indice].id))
                        || candidato
                            .fichas
                            .iter()
                            .enumerate()
                            .any(|(i, f)| i != indice && f.puede_actuar() && f.posicion == posicion)
                    {
                        return Err("reubicación incompatible con ocupación o estado".into());
                    }
                    candidato.fichas[indice].posicion = posicion;
                }
            }
        }
        // La pertenencia y estados mundiales no pueden desincronizar las
        // fichas. Los genéricos no están en el mundo.
        for f in &candidato.fichas {
            let Some(actor) = f.actor() else {
                continue;
            };
            let a = mundo
                .actor(actor)
                .ok_or(ErrorEncuentro::ReferenciaInvalida {
                    referencia: ExtremoRelacion::Actor(actor),
                    detalle: "actor ausente",
                })?;
            let tiene = |tag: &str| a.caracteristicas().any(|c| c.como_str() == tag);
            let golpes = if tiene("muerto") {
                3
            } else if tiene("incapacitado") {
                2
            } else if tiene("herido") {
                1
            } else {
                0
            };
            if mundo.ubicacion_actor(actor) != Some(mundo.ubicacion_grupo())
                || golpes != f.golpes
                || f.ataque != if tiene("fuerte") { 2 } else { 0 }
                || f.defensa != if tiene("agil") { 2 } else { 0 }
            {
                return Err("el evento desincroniza el actor y su ficha".into());
            }
        }
        if let Some(b) = &mut candidato.botin
            && let Some(i) = b.portador
        {
            b.posicion = candidato
                .fichas
                .iter()
                .find(|f| f.id == i)
                .ok_or("portador inexistente")?
                .posicion;
        }
        if let Some(b) = &candidato.botin {
            let esperado = if b.fuera {
                ExtremoRelacion::Actor(mundo.actor_jugador())
            } else {
                b.ubicacion_inicial
            };
            if mundo.destino_ubicacion(ExtremoRelacion::Objeto(b.objeto)) != Some(esperado) {
                return Err("el evento desincroniza el tesoro".into());
            }
        }
        candidato
            .validar_geometria()
            .map_err(ErrorEncuentro::Geometria)?;
        if candidato.celdas != self.celdas {
            candidato.contexto.revision_geometria = self.contexto.revision_geometria + 1;
        }
        candidato.recordar_terreno();
        if let Some(r) = &candidato.resultado {
            candidato.validar_conclusion(r)?;
        }
        candidato.sucesos.clear();
        candidato.bloqueado = false;
        candidato.sin_progreso = 0;
        *self = candidato;
        Ok(())
    }

    pub fn avanzar(&mut self, azar: &mut dyn FuenteAzar) -> Result<(), ErrorEncuentro> {
        let _perfil = crate::perfil::medir("avanzar");
        if self.desenlace.is_some()
            || !self.decision_evacuacion.is_empty()
            || self.oportunidad.is_some()
        {
            return Err(ErrorEncuentro::EstadoIncompatible {
                operacion: "avanzar un encuentro terminado o pendiente de decisión",
            });
        }
        let mut candidato = self.clone();
        candidato.transiciones_direccion = 0;
        match candidato.resolver(azar) {
            Err(ErrorEncuentro::PresupuestoDireccionAgotado) => {
                // Toda decisión parcial se descarta antes de acciones, azar y tiempo.
                self.sucesos.clear();
                self.bloqueado = true;
                self.transiciones_direccion = self.limite_direccion;
                for p in self
                    .planes
                    .iter_mut()
                    .filter(|p| p.estado == EstadoPlan::Activo)
                {
                    p.estado = EstadoPlan::Bloqueado;
                    p.bloqueo = Some(MotivoBloqueo::PresupuestoAgotado);
                }
                self.ofrecer_oportunidad();
                self.registrar_direccion(false);
                return Ok(());
            }
            Err(e) => return Err(e),
            Ok(()) => {}
        }
        *self = candidato;
        Ok(())
    }
    /// Compañeros del blanco `j` que también están en contacto con el atacante
    /// `i` y podrían intervenir: capaces y sin nadie a cuestas.
    pub(super) fn apoyo_en_defensa(&self, fichas: &[Ficha], j: usize, i: usize) -> i16 {
        let apoyan = fichas.iter().filter(|k| {
            k.id != fichas[j].id
                && k.aliado == fichas[j].aliado
                && k.pelea()
                && !fichas.iter().any(|c| c.transportado_por == Some(k.id))
                && self.contacto(k.posicion, fichas[i].posicion)
        });
        i16::try_from(apoyan.count()).unwrap_or(i16::MAX)
    }
    /// Resuelve los golpes del pulso desde la instantánea `antes`. Devuelve las
    /// fichas detenidas por una reacción, las que cedieron y las casillas
    /// reservadas por los ceses.
    pub(super) fn resolver_golpes(
        &mut self,
        antes: &[Ficha],
        golpes: BTreeMap<(usize, usize), bool>,
        azar: &mut dyn FuenteAzar,
    ) -> Result<GolpesResueltos, ErrorEncuentro> {
        let mut danos = vec![0u8; antes.len()];
        let mut detenidos = BTreeSet::new();
        // (blanco, atacante, ya herido por este golpe)
        let mut ceses: Vec<(usize, usize, bool)> = vec![];
        for ((i, j), reaccion) in golpes {
            let dado = (sortear(azar, 20)? + 1) as i16;
            let penalidad = if antes[i].golpes > 0 { 2 } else { 0 };
            // Perfil táctico: cada compañero del blanco que también toca al
            // atacante le estorba la maniobra. Hace más difícil acertar, no herir.
            // Nadie se defiende de quien no ubicó: el golpe lo toma
            // desprevenido, sin defensa ni compañeros que estorben. Un
            // guardia que no se enteró no ubicó a nadie.
            let desprevenido = !self.ubicado(antes[j].id, antes[i].id);
            let defensa = if desprevenido { 0 } else { antes[j].defensa };
            let apoyo = if !desprevenido {
                self.apoyo_en_defensa(antes, j, i)
            } else {
                0
            };
            let acierto = antes[j].golpes == 2
                || dado == 20
                || (dado != 1 && dado + antes[i].ataque - penalidad >= 10 + defensa + apoyo);
            self.sucesos.push(Suceso::Golpe {
                atacante: antes[i].id,
                blanco: antes[j].id,
                acierto,
                reaccion,
            });
            let margen = dado + antes[i].ataque - penalidad - (10 + defensa);
            let herida = (dado == 20 || margen >= 5 || antes[j].golpes == 2)
                && !self.invulnerable(&antes[j]);
            let resultado = match (acierto, reaccion, herida) {
                (false, ..) => "falla",
                (true, true, true) => "detiene e hiere",
                (true, true, false) => "detiene",
                (true, false, true) if self.impulso(antes[i].id) => "hiere con impulso",
                (true, false, true) => "hiere",
                (true, false, false) => "acierto justo",
            };
            self.traza.push(Traza::Golpe {
                atacante: antes[i].id,
                blanco: antes[j].id,
                dado,
                margen,
                apoyo,
                reaccion,
                desprevenido,
                resultado,
            });
            if !acierto {
                continue;
            }
            // Un acierto justo hace ceder; uno amplio hiere.
            if herida {
                danos[j] = danos[j].saturating_add(1);
                self.sucesos.push(Suceso::Herida {
                    atacante: antes[i].id,
                    blanco: antes[j].id,
                });
            }
            if reaccion {
                detenidos.insert(j);
            } else if !herida || self.impulso(antes[i].id) {
                ceses.push((j, i, herida));
            }
        }
        // Se aplican todos los golpes calculados desde la instantánea: muerte mutua posible.
        for (i, dano) in danos.into_iter().enumerate() {
            self.fichas[i].golpes = self.fichas[i].golpes.saturating_add(dano).min(3);
        }
        let mut cedidos = BTreeSet::new();
        let mut reservados = BTreeSet::new();
        for (j, i, herido) in ceses {
            if cedidos.contains(&j) || !self.fichas[j].puede_actuar() {
                continue;
            }
            let desde = self.fichas[j].posicion;
            let hasta = self
                .vecinos_caminables(desde)
                .into_iter()
                .filter(|q| {
                    !reservados.contains(q)
                        && self.obstaculo_en_perfil(*q).is_none()
                        && !self
                            .fichas
                            .iter()
                            .any(|f| f.puede_actuar() && f.posicion == *q)
                })
                .max_by_key(|q| (distancia(*q, antes[i].posicion), std::cmp::Reverse(*q)));
            match hasta {
                Some(hasta) => {
                    reservados.insert(hasta);
                    cedidos.insert(j);
                    self.fichas[j].posicion = hasta;
                    self.sucesos.push(Suceso::Cede {
                        ficha: antes[j].id,
                        por: antes[i].id,
                        desde,
                        hasta,
                    });
                }
                // Acorralado: sin casilla para ceder, el golpe hiere.
                None if !herido && !self.invulnerable(&antes[j]) => {
                    self.fichas[j].golpes = self.fichas[j].golpes.saturating_add(1).min(3);
                    self.sucesos.push(Suceso::Herida {
                        atacante: antes[i].id,
                        blanco: antes[j].id,
                    });
                }
                None => {}
            }
        }
        Ok((detenidos, cedidos, reservados))
    }
    fn resolver(&mut self, azar: &mut dyn FuenteAzar) -> Result<(), ErrorEncuentro> {
        let _perfil = crate::perfil::medir("resolver");
        self.pulso = self.pulso.checked_add(1).ok_or("contador agotado")?;
        self.sucesos.clear();
        self.sucesos.append(&mut self.sucesos_pendientes);
        self.traza.clear();
        self.puertas_inicio = self
            .elementos
            .iter()
            .filter_map(|e| match e.clase {
                ClaseElemento::PuertaManual { estado, .. } => Some((e.id, estado)),
                _ => None,
            })
            .collect();
        self.coordinar_planes()?;
        let antes = self.fichas.clone();
        let mapas = combate::Mapas::nuevo(self);
        let mut intentos = (0..antes.len())
            .map(|i| self.elegir_con(i, &mapas))
            .collect::<Vec<_>>();
        drop(mapas);
        for (intento, f) in intentos.iter_mut().zip(&antes) {
            // Nadie golpea a quien no ubicó: ese pulso lo pasa ubicándolo.
            // Quien ve rivales y no ubicó a ninguno también busca, aunque
            // pueda moverse.
            let sin_ubicar = matches!(*intento, Intento::Atacar(j)
                if !self.ubicado(f.id, antes[j].id));
            if sin_ubicar {
                *intento = Intento::Esperar;
            }
            if sin_ubicar || self.desorientado(f) {
                self.sucesos.push(Suceso::Orientarse { ficha: f.id });
            }
            // Una ruta sigilosa puede pedir quedarse: es esperar.
            if *intento == Intento::Mover(f.posicion) {
                *intento = Intento::Esperar;
            }
            if let Intento::Mover(p) = *intento
                && let Some(puerta) = self.puerta_cerrada_en(p)
            {
                *intento = Intento::Abrir(puerta);
            }
        }
        // Esperar escondido la oportunidad no bloquea: el plan sigiloso
        // sigue activo, mide su avance y, al vencer el plazo, ofrece qué
        // hacer (sin paso oculto).
        let esperando = self.esperando_oportunidad();
        let motivos: Vec<_> = antes
            .iter()
            .zip(&intentos)
            .map(|(f, intento)| {
                if !matches!(intento, Intento::Esperar) || (f.aliado && esperando) {
                    return None;
                }
                if !f.puede_actuar() {
                    return Some(MotivoBloqueo::ParticipanteNoDisponible);
                }
                let oponente = !f.aliado
                    && self
                        .direcciones
                        .get(&f.id)
                        .is_some_and(|d| d.papel == Papel::Combatiente);
                if oponente
                    && !antes.iter().any(|otro| {
                        otro.aliado != f.aliado
                            && otro.pelea()
                            && self.participante_observable_por(f, otro)
                    })
                {
                    Some(MotivoBloqueo::ParticipanteNoDisponible)
                } else {
                    Some(MotivoBloqueo::SinRuta)
                }
            })
            .collect();
        for ((ficha, intento), motivo) in antes.iter().zip(&intentos).zip(motivos) {
            if let Some(d) = self.direcciones.get_mut(&ficha.id) {
                d.bloqueo = motivo;
                d.accion = Some(ClaseAccion::de(intento));
            }
        }
        for (ficha, intento) in antes.iter().zip(&intentos) {
            if let Some(d) = self.direcciones.get(&ficha.id) {
                let traza = Traza::Propuesta {
                    ficha: ficha.id,
                    papel: d.papel,
                    intento: self.describir_intento(intento),
                };
                self.traza.push(traza);
            }
        }
        self.registrar_propuestas(&intentos)?;
        // Quien carga a alguien no puede golpear, ni por intención ni al reaccionar.
        let puede_golpear = |i: usize| {
            antes[i].pelea()
                && !antes
                    .iter()
                    .any(|c| c.transportado_por == Some(antes[i].id))
        };
        let mut golpes: BTreeMap<(usize, usize), bool> = BTreeMap::new();
        for (i, intento) in intentos.iter().enumerate() {
            if let Intento::Atacar(j) = intento
                && puede_golpear(i)
            {
                golpes.insert((i, *j), false);
            }
        }
        // Una reacción por defensor y pulso. Toda salida amenazada cuenta, incluso dentro del alcance.
        // Solo reacciona quien ya está peleando, y contra quien ubicó.
        for &i in &self.prioridad {
            if !puede_golpear(i) || !self.peleando(&antes[i]) {
                continue;
            }
            if let Some(j) = self.prioridad.iter().copied().find(|&j| {
                antes[i].aliado != antes[j].aliado
                    && matches!(
                        intentos[j],
                        Intento::Mover(_) | Intento::Salir | Intento::Huir
                    )
                    && self.contacto(antes[i].posicion, antes[j].posicion)
                    && self.ubicado(antes[i].id, antes[j].id)
            }) {
                golpes.insert((i, j), true);
            }
        }
        let (detenidos, cedidos, reservados) = self.resolver_golpes(&antes, golpes, azar)?;
        for &i in &self.prioridad {
            if !self.fichas[i].puede_actuar() {
                continue;
            }
            let abrir = match intentos[i] {
                Intento::Abrir(id)
                    if self.puertas_inicio.get(&id) == Some(&EstadoPuerta::Cerrada)
                        && self.elementos.iter().any(|e| {
                            e.id == id && self.contacto(antes[i].posicion, e.posicion)
                        }) =>
                {
                    Some(id)
                }
                _ => None,
            };
            if let Some(id) = abrir
                && let Some(elemento) = self.elementos.iter_mut().find(|e| e.id == id)
                && let ClaseElemento::PuertaManual { estado, .. } = &mut elemento.clase
                && *estado == EstadoPuerta::Cerrada
            {
                *estado = EstadoPuerta::Abierta;
                self.contexto.revision_geometria += 1;
                self.sucesos.push(Suceso::PuertaCambiada {
                    elemento: id,
                    por: antes[i].id,
                    estado: EstadoPuerta::Abierta,
                });
            }
            if matches!(intentos[i], Intento::TomarObjeto)
                && let Some(b) = &mut self.botin
                && b.portador.is_none()
                && !b.fuera
            {
                b.portador = Some(self.fichas[i].id);
                self.sucesos
                    .push(Suceso::ObjetoRecogido { por: antes[i].id });
            }
            if matches!(intentos[i], Intento::Liberar)
                && self.rescate
                && self.fichas[self.indice_objetivo().unwrap()].cautivo
            {
                let objetivo = self.indice_objetivo().unwrap();
                self.fichas[objetivo].cautivo = false;
                let liberado = self.fichas[objetivo].id;
                for plan in &mut self.planes {
                    if matches!(
                        plan.proposito,
                        PropositoPlan::Rescatar | PropositoPlan::Retirarse
                    ) && !matches!(plan.estado, EstadoPlan::Cancelado | EstadoPlan::Cumplido)
                        && !plan.participantes.contains(&liberado)
                    {
                        plan.participantes.push(liberado);
                    }
                }
                self.sucesos.push(Suceso::Liberado {
                    ficha: self.objetivo.unwrap(),
                    por: antes[i].id,
                });
            }
            // Se carga a uno solo por vez.
            if let Intento::Recoger(j) = intentos[i]
                && self.fichas[j].golpes == 2
                && self.fichas[j].transportado_por.is_none()
                && !self.cargando(antes[i].id)
            {
                self.fichas[j].transportado_por = Some(self.fichas[i].id);
                self.sucesos.push(Suceso::Recogido {
                    ficha: antes[j].id,
                    por: antes[i].id,
                });
            }
            if matches!(intentos[i], Intento::Soltar) {
                let por = antes[i].id;
                for f in &mut self.fichas {
                    if f.transportado_por == Some(por) {
                        f.transportado_por = None;
                        self.sucesos.push(Suceso::Soltado { ficha: f.id, por });
                    }
                }
            }
        }
        let mut aspirantes = vec![];
        for &i in &self.prioridad {
            if matches!(intentos[i], Intento::Huir)
                && self.fichas[i].puede_actuar()
                && !detenidos.contains(&i)
                && !cedidos.contains(&i)
            {
                self.fichas[i].salio = true;
                self.sucesos.push(Suceso::Huyo { ficha: antes[i].id });
                continue;
            }
            if self.fichas[i].puede_actuar() && !detenidos.contains(&i) && !cedidos.contains(&i) {
                if let Intento::Mover(p) = intentos[i] {
                    aspirantes.push((i, p));
                }
                if matches!(intentos[i], Intento::Salir) {
                    let id = self.fichas[i].id;
                    for f in &mut self.fichas {
                        if f.transportado_por == Some(id) {
                            f.salio = true;
                            self.evacuados.insert(f.id, id);
                            f.transportado_por = None;
                        }
                    }
                    let quedan = self.fichas.iter().any(|f| {
                        f.aliado
                            && !f.cautivo
                            && f.golpes == 2
                            && !f.salio
                            && f.transportado_por.is_none()
                            && !self.abandonados_confirmados.contains(&f.id)
                    });
                    if !quedan {
                        self.fichas[i].salio = true;
                    }
                }
            }
        }
        let destinos = repartir_destinos(&aspirantes, &reservados, &self.fichas);
        let permitidos = movimientos_permitidos(&destinos, &self.fichas);
        for i in permitidos {
            let p = destinos[&i];
            let desde = self.fichas[i].posicion;
            self.fichas[i].posicion = p;
            if antes[i].aliado
                && let (Some(origen), Some(destino)) = (self.espacio_en(desde), self.espacio_en(p))
                && origen != destino
                && self.conexiones_desde(origen).any(|c| {
                    !c.salida
                        && (c.desde == destino || c.hasta == destino)
                        && self.conexion_abierta(c)
                })
                && self.espacios_descubiertos.insert(destino)
            {
                self.contexto.revision_conocimiento += 1;
                self.descubierta = true;
            }
            self.sucesos.push(Suceso::Paso {
                ficha: antes[i].id,
                desde,
                hasta: p,
            });
        }
        self.cerrar_puertas_del_pulso(&antes, &intentos);
        for i in 0..self.fichas.len() {
            if let Some(id) = self.fichas[i].transportado_por {
                let j = self
                    .fichas
                    .iter()
                    .position(|f| f.id == id)
                    .ok_or("transportista inexistente")?;
                if self.fichas[j].puede_actuar() || self.fichas[j].salio {
                    self.fichas[i].posicion = self.fichas[j].posicion;
                    self.fichas[i].salio = self.fichas[j].salio;
                } else {
                    self.fichas[i].transportado_por = None;
                }
            }
        }
        if let Some(b) = &mut self.botin
            && let Some(i) = b.portador
        {
            let i = self
                .fichas
                .iter()
                .position(|f| f.id == i)
                .ok_or("portador inexistente")?;
            b.posicion = self.fichas[i].posicion;
            if self.fichas[i].salio {
                b.fuera = true;
            } else if !self.fichas[i].puede_actuar() {
                b.portador = None;
            }
        }
        self.asomarse();
        self.hubo_acto |= !self.actos().is_empty();
        self.vigilar(azar)?;
        self.actualizar_ubicacion();
        self.recordar_terreno();
        self.evaluar_conclusion()?;
        if self.desenlace.is_none() {
            self.registrar_combate(&antes);
            self.procesar_temple(&antes, azar)?;
            self.comprobar_dispersion();
            self.actualizar_medicion();
        }
        // Con los hechos del pulso, cada plan decide si cambia; los cambios
        // que puede decidir el jugador quedan ofrecidos.
        self.medir_avance();
        self.revisar_planes(true)?;
        self.actualizar_bloqueos_direccion();
        // Esperar escondido la oportunidad no es estar trabado: el plan
        // sigiloso mide su propio avance y decide al vencer el plazo.
        // Las rutinas (la ronda de un guardia, la gente que pasea) no son
        // progreso: solo lo que cambia el grupo o quien ya pelea.
        let en_la_pelea = |id: IdFicha| {
            self.ficha(id)
                .is_some_and(|f| f.aliado || (f.pelea() && self.enterado(id)))
        };
        let de_rutina = |s: &Suceso| match *s {
            Suceso::Distraccion { .. } => true,
            Suceso::Paso { ficha, .. } | Suceso::Cede { ficha, .. } => !en_la_pelea(ficha),
            _ => false,
        };
        let progreso = self
            .sucesos
            .iter()
            .any(|s| s.es_progreso() && !de_rutina(s))
            || antes
                .iter()
                .zip(&self.fichas)
                .any(|(a, b)| a != b && (b.aliado || (b.pelea() && self.enterado(b.id))))
            || self.esperando_oportunidad();
        if progreso {
            self.sin_progreso = 0;
        } else {
            self.sin_progreso = self.sin_progreso.saturating_add(1);
        }
        // En combate, el grupo no sigue la ruta de su plan sino a sus
        // comportamientos: si la pelea se estanca, el plan lo ofrece como
        // inactividad.
        let en_combate = self.en_alerta(true) && !self.retirandose();
        let estancado = !en_combate
            && self.desenlace.is_none()
            && !progreso
            && self.grupo_sin_direccion_practicable();
        self.bloqueado = self.sin_progreso >= 8 || estancado;
        if self.bloqueado
            && self.desenlace.is_none()
            && (self.retirandose() || self.extraccion_fuera() || self.objetivo_muerto())
        {
            self.decision_evacuacion = self.pendientes_evacuacion();
        }
        if self.bloqueado {
            for plan in self
                .planes
                .iter_mut()
                .filter(|p| p.estado == EstadoPlan::Activo)
            {
                plan.estado = EstadoPlan::Bloqueado;
                plan.bloqueo = Some(MotivoBloqueo::SinProgreso);
            }
        }
        if let Some(resultado) = self.desenlace {
            for plan in &mut self.planes {
                if plan.estado == EstadoPlan::Cancelado {
                    continue;
                }
                let oposicion = !plan.tipo.del_grupo();
                let cumplido = if oposicion {
                    matches!(resultado, Desenlace::Captura { .. } | Desenlace::Derrota)
                } else {
                    match plan.proposito {
                        PropositoPlan::Retirarse => {
                            matches!(resultado, Desenlace::Retirada | Desenlace::Exito)
                        }
                        _ => resultado == Desenlace::Exito,
                    }
                };
                plan.estado = if cumplido {
                    EstadoPlan::Cumplido
                } else {
                    EstadoPlan::Cancelado
                };
                plan.bloqueo = None;
            }
        }
        self.ofrecer_oportunidad();
        self.registrar_direccion(true);
        Ok(())
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::{
        ActorInicial, Caracteristica, DatosInicialesMundo, Fecha, IdLugar, IdMapa, LugarInicial,
        Mes, UbicacionActor,
    };
    use std::collections::VecDeque;
    struct Dado(usize);
    impl FuenteAzar for Dado {
        fn elegir_indice(
            &mut self,
            n: NonZeroUsize,
        ) -> Result<usize, crate::azar::ErrorFuenteAzar> {
            Ok(self.0.min(n.get() - 1))
        }
    }
    fn actor(i: usize) -> IdActor {
        IdActor::desde_posicion(i).unwrap()
    }
    fn mundo(n: usize, grupo: usize) -> Mundo {
        Mundo::nuevo(datos(n, grupo)).unwrap()
    }
    fn datos(n: usize, grupo: usize) -> DatosInicialesMundo {
        let lugar = IdLugar::desde_posicion(0).unwrap();
        DatosInicialesMundo {
            colectivos: vec![],
            mapa: IdMapa::desde_posicion(0).unwrap(),
            fecha: Fecha::nueva(2026, Mes::Enero, 1).unwrap(),
            lugares: vec![LugarInicial {
                id: lugar,
                caracteristicas: vec![Caracteristica::nueva("civilizado".into()).unwrap()],
            }],
            actores: (0..n.max(3))
                .map(|i| ActorInicial {
                    id: actor(i),
                    ubicacion: UbicacionActor::EnLugar(lugar),
                    caracteristicas: vec![Caracteristica::nueva("disciplinado".into()).unwrap()],
                })
                .collect(),
            actor_jugador: actor(0),
            companeros: (1..grupo.max(2)).map(actor).collect(),
            variables_globales: vec![],
            relaciones: vec![],
        }
    }
    #[test]
    fn base_pendiente_presupuesto_pausa_sin_azar_ni_avance_parcial() {
        struct Cuenta(usize);
        impl FuenteAzar for Cuenta {
            fn elegir_indice(
                &mut self,
                _: NonZeroUsize,
            ) -> Result<usize, crate::azar::ErrorFuenteAzar> {
                self.0 += 1;
                Err(crate::azar::ErrorFuenteAzar)
            }
        }
        let mut e =
            Encuentro::nuevo_de_prueba(&mundo(2, 1), &[actor(0)], actor(1), &[], &mut Dado(0))
                .unwrap();
        e.fichas[0].posicion = Posicion { x: 5, y: 8, z: 1 };
        e.fichas[1].posicion = Posicion { x: 6, y: 8, z: 1 };
        e.recordar_terreno();
        e.limite_direccion = 1;
        let fichas = e.fichas.clone();
        let mut azar = Cuenta(0);
        e.avanzar(&mut azar).unwrap();
        assert_eq!(azar.0, 0);
        assert_eq!(e.pulso, 0);
        assert_eq!(e.fichas, fichas);
        assert!(e.bloqueado && e.comportamientos.is_empty());
        assert!(
            e.planes
                .iter()
                .all(|p| p.bloqueo == Some(MotivoBloqueo::PresupuestoAgotado))
        );
        assert!(e.sucesos_direccion().iter().any(|s| matches!(
            s.cambio,
            CambioDireccion::Plan {
                motivo: Some(MotivoBloqueo::PresupuestoAgotado),
                ..
            }
        )));
        e.limite_direccion = 128;
        e.reconsiderar(false);
        e.avanzar(&mut Dado(10)).unwrap();
        assert_eq!(e.pulso, 1);
        assert!(e.transiciones_direccion <= 128);
    }
    #[test]
    fn base_pendiente_bloqueos_distinguen_ruta_y_disponibilidad() {
        let mut e =
            Encuentro::nuevo_de_prueba(&mundo(2, 1), &[actor(0)], actor(1), &[], &mut Dado(0))
                .unwrap();
        let conexiones = e.contexto.conexiones.clone();
        e.contexto.conexiones.clear();
        e.estructura_cambiada();
        e.avanzar(&mut Dado(0)).unwrap();
        assert!(e.bloqueado);
        let b = e
            .comportamiento(e.direccion(e.fichas[0].id).unwrap().id)
            .unwrap();
        assert_eq!(b.estado, EstadoComportamiento::Bloqueado);
        assert_eq!(b.bloqueo, Some(MotivoBloqueo::SinRuta));
        assert_eq!(
            e.planes.iter().find(|p| p.id == IdPlan(0)).unwrap().bloqueo,
            Some(MotivoBloqueo::SinRuta)
        );
        e.contexto.conexiones = conexiones;
        e.estructura_cambiada();
        e.reconsiderar(false);
        e.avanzar(&mut Dado(0)).unwrap();
        assert!(
            e.sucesos
                .iter()
                .any(|s| matches!(s,Suceso::Paso{ficha,..} if *ficha==e.fichas[0].id))
        );
        e.fichas[0].golpes = 2;
        e.coordinar_planes().unwrap();
        assert_eq!(
            e.planes.iter().find(|p| p.id == IdPlan(0)).unwrap().bloqueo,
            Some(MotivoBloqueo::ParticipanteNoDisponible)
        );
        e.planes
            .iter_mut()
            .find(|p| p.id == IdPlan(0))
            .unwrap()
            .participantes
            .clear();
        e.coordinar_planes().unwrap();
        assert_eq!(
            e.planes.iter().find(|p| p.id == IdPlan(0)).unwrap().bloqueo,
            Some(MotivoBloqueo::SinParticipantes)
        );
    }
    #[test]
    fn base_pendiente_puerta_resultado_por_participante() {
        let mut e = Encuentro::fijo_matar(
            &mundo(3, 2),
            &[actor(0), actor(1)],
            actor(2),
            &[],
            &mut Dado(19),
            RecetaDePrueba::Prueba(MapaPrueba::Palacio),
        )
        .unwrap();
        e.fichas[0].posicion = Posicion { x: 10, y: 8, z: 1 };
        e.fichas[1].posicion = Posicion { x: 12, y: 8, z: 1 };
        for f in [e.fichas[0].id, e.fichas[1].id] {
            e.solicitar_puerta(f, IdElementoLocal(0), EstadoPuerta::Abierta)
                .unwrap();
        }
        e.avanzar(&mut Dado(0)).unwrap();
        let resultados: Vec<_> = e
            .sucesos
            .iter()
            .filter_map(|s| {
                if let Suceso::InteraccionPuerta {
                    ficha, resultado, ..
                } = s
                {
                    Some((*ficha, *resultado))
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(resultados.len(), 2);
        let ejecutor = resultados
            .iter()
            .find(|(_, r)| *r == ResultadoPuerta::Cambiada)
            .unwrap()
            .0;
        assert!(
            resultados
                .iter()
                .any(|(_, r)| *r == ResultadoPuerta::Concurrente { ejecutor })
        );
        for f in [e.fichas[0].id, e.fichas[1].id] {
            e.solicitar_puerta(f, IdElementoLocal(0), EstadoPuerta::Abierta)
                .unwrap();
        }
        e.avanzar(&mut Dado(0)).unwrap();
        assert_eq!(
            e.sucesos
                .iter()
                .filter(|s| matches!(
                    s,
                    Suceso::InteraccionPuerta {
                        resultado: ResultadoPuerta::SinCambio,
                        ..
                    }
                ))
                .count(),
            2
        );
        assert!(
            !e.sucesos
                .iter()
                .filter(|s| matches!(s, Suceso::InteraccionPuerta { .. }))
                .any(Suceso::es_progreso)
        );
        for f in &e.fichas[..2] {
            let id = e.direccion(f.id).unwrap().id;
            assert_eq!(e.comportamiento(id).unwrap().pulsos_sin_progreso, 1);
        }
        let id = e.fichas[1].id;
        e.fichas[1].posicion = Posicion { x: 11, y: 8, z: 1 };
        for p in &mut e.planes {
            p.participantes.retain(|&f| f != id);
        }
        e.solicitar_puerta(e.fichas[0].id, IdElementoLocal(0), EstadoPuerta::Cerrada)
            .unwrap();
        e.avanzar(&mut Dado(0)).unwrap();
        assert!(e.sucesos.iter().any(|s| matches!(
            s,
            Suceso::InteraccionPuerta {
                resultado: ResultadoPuerta::Rechazada(RechazoPuerta::VanoOcupado),
                ..
            }
        )));
        assert!(matches!(
            e.elementos[0].clase,
            ClaseElemento::PuertaManual {
                estado: EstadoPuerta::Abierta,
                ..
            }
        ));
    }
    #[test]
    fn base_pendiente_conclusion_reutiliza_rutas_y_rechaza_estado_cambiado() {
        let mut e =
            Encuentro::nuevo_de_prueba(&mundo(2, 1), &[actor(0)], actor(1), &[], &mut Dado(0))
                .unwrap();
        e.fichas[0].golpes = 2;
        espacio::BUSQUEDAS_PRUEBA.with(|n| n.set(0));
        e.avanzar(&mut Dado(0)).unwrap();
        let cantidad = espacio::BUSQUEDAS_PRUEBA.with(|n| n.get());
        assert!(
            cantidad <= 2,
            "{cantidad}: una búsqueda inicial y una final para el captor"
        );
        let r = e.resultado.as_ref().unwrap().clone();
        let original = e.clone();
        for _ in 0..4 {
            e.validar_conclusion(&r).unwrap();
        }
        assert_eq!(espacio::BUSQUEDAS_PRUEBA.with(|n| n.get()), cantidad);
        assert_eq!(e, original);
        e.fichas[1].posicion.x -= 1;
        assert!(e.validar_conclusion(&r).is_err());
        assert_eq!(espacio::BUSQUEDAS_PRUEBA.with(|n| n.get()), cantidad);
        let mut otra_geometria = original;
        otra_geometria.celdas[0] = Celda::Vacio;
        assert!(otra_geometria.validar_conclusion(&r).is_err());
        assert_eq!(espacio::BUSQUEDAS_PRUEBA.with(|n| n.get()), cantidad);
    }
    #[test]
    fn planes_locales_oposicion_tiene_resultado_propio() {
        let mut e =
            Encuentro::nuevo_de_prueba(&mundo(2, 1), &[actor(0)], actor(1), &[], &mut Dado(0))
                .unwrap();
        e.fichas[0].golpes = 2;
        e.avanzar(&mut Dado(0)).unwrap();
        assert_eq!(
            e.planes
                .iter()
                .find(|p| p.tipo == TipoPlan::Defender)
                .unwrap()
                .estado,
            EstadoPlan::Cumplido
        );
        assert_eq!(
            e.planes
                .iter()
                .find(|p| p.tipo == TipoPlan::Asaltar)
                .unwrap()
                .estado,
            EstadoPlan::Cancelado
        );
        assert_eq!(e.memoria_plan(IdPlan(0)).unwrap().fase, FasePlan::Terminado);
    }
    #[test]
    fn planes_locales_fallo_de_pulso_no_confirma_memoria_ni_sucesos() {
        struct SinAzar;
        impl FuenteAzar for SinAzar {
            fn elegir_indice(
                &mut self,
                _: NonZeroUsize,
            ) -> Result<usize, crate::azar::ErrorFuenteAzar> {
                Err(crate::azar::ErrorFuenteAzar)
            }
        }
        let mut e =
            Encuentro::nuevo_de_prueba(&mundo(2, 1), &[actor(0)], actor(1), &[], &mut Dado(0))
                .unwrap();
        e.fichas[0].posicion = Posicion { x: 5, y: 8, z: 1 };
        e.fichas[1].posicion = Posicion { x: 6, y: 8, z: 1 };
        e.recordar_terreno();
        let anterior = e.clone();
        assert!(e.avanzar(&mut SinAzar).is_err());
        assert_eq!(e, anterior);
        assert!(e.comportamientos.is_empty());
    }
    #[test]
    fn planes_locales_memoria_suspension_reanudacion_y_sucesos_unicos() {
        let mut e = Encuentro::fijo_matar(
            &mundo(2, 1),
            &[actor(0)],
            actor(1),
            &[],
            &mut Dado(0),
            RecetaDePrueba::Prueba(MapaPrueba::Palacio),
        )
        .unwrap();
        assert_eq!(
            e.memoria_plan(IdPlan(0)).unwrap().fase,
            FasePlan::Preparacion
        );
        e.avanzar(&mut Dado(0)).unwrap();
        let id = e.direccion(e.fichas[0].id).unwrap().id;
        let memoria = e.comportamiento(id).unwrap().clone();
        assert_eq!(memoria.pulsos, 1);
        assert!(
            memoria
                .resultados
                .iter()
                .any(|s| matches!(s, Suceso::Paso { .. }))
        );
        e.reconsiderar(true);
        assert_eq!(
            e.comportamiento(id).unwrap().estado,
            EstadoComportamiento::Suspendido
        );
        let fase = e.memoria_plan(IdPlan(0)).unwrap().fase;
        e.avanzar(&mut Dado(0)).unwrap();
        assert_eq!(e.comportamiento(id).unwrap().pulsos, 1);
        assert_eq!(e.memoria_plan(IdPlan(0)).unwrap().fase, fase);
        let retirada = e
            .planes
            .iter()
            .find(|p| p.proposito == PropositoPlan::Retirarse)
            .unwrap()
            .id;
        e.reconsiderar(false);
        assert_eq!(
            e.planes.iter().find(|p| p.id == retirada).unwrap().estado,
            EstadoPlan::Cancelado
        );
        e.avanzar(&mut Dado(0)).unwrap();
        assert_eq!(e.direccion(e.fichas[0].id).unwrap().id, id);
        assert_eq!(e.comportamiento(id).unwrap().pulsos, 2);
        assert_eq!(e.comportamiento(id).unwrap().destinos, memoria.destinos);
        assert_eq!(e.comportamiento(id).unwrap().resultados.len(), 2);
        assert_eq!(e.memoria_plan(IdPlan(0)).unwrap().fase, fase);
        let historial = e.sucesos_direccion().to_vec();
        let resultados = e.memoria_plan(IdPlan(0)).unwrap().resultados.clone();
        e.registrar_direccion(true);
        assert_eq!(e.sucesos_direccion(), historial);
        assert_eq!(e.memoria_plan(IdPlan(0)).unwrap().resultados, resultados);
        e.reconsiderar(true);
        assert!(
            e.planes
                .iter()
                .any(|p| p.proposito == PropositoPlan::Retirarse
                    && p.id != retirada
                    && p.estado == EstadoPlan::Activo)
        );
    }
    #[test]
    fn planes_locales_incapacidad_interrumpe_sin_borrar_progreso() {
        let mut e = Encuentro::fijo_matar(
            &mundo(3, 2),
            &[actor(0), actor(1)],
            actor(2),
            &[],
            &mut Dado(0),
            RecetaDePrueba::Prueba(MapaPrueba::Palacio),
        )
        .unwrap();
        e.avanzar(&mut Dado(0)).unwrap();
        let id = e.direccion(e.fichas[0].id).unwrap().id;
        let resultados = e.comportamiento(id).unwrap().resultados.clone();
        // Un solo comportamiento para el plan del grupo, con un papel por ficha.
        assert_eq!(e.direccion(e.fichas[1].id).unwrap().id, id);
        assert_eq!(e.comportamiento(id).unwrap().papeles.len(), 2);
        e.fichas[0].golpes = 2;
        e.avanzar(&mut Dado(0)).unwrap();
        // La ficha incapacitada sale sin interrumpir a las demás ni borrar resultados.
        let b = e.comportamiento(id).unwrap();
        assert_eq!(b.estado, EstadoComportamiento::Activo);
        assert!(!b.participantes.contains(&e.fichas[0].id));
        assert!(b.resultados.starts_with(&resultados));
        assert!(e.direccion(e.fichas[0].id).is_none());
        assert_eq!(e.direccion(e.fichas[1].id).unwrap().id, id);
        // Sin participantes capaces, el grupo pierde y la instancia termina.
        e.fichas[1].golpes = 2;
        e.avanzar(&mut Dado(0)).unwrap();
        assert!(e.comportamiento(id).unwrap().terminado());
    }
    #[test]
    fn planes_locales_exploracion_elige_frontera_mas_cercana() {
        let mut e = Encuentro::fijo_matar(
            &mundo(2, 1),
            &[actor(0)],
            actor(1),
            &[],
            &mut Dado(0),
            RecetaDePrueba::Prueba(MapaPrueba::Palacio),
        )
        .unwrap();
        e.fichas[0].posicion = Posicion { x: 9, y: 2, z: 1 };
        for z in 1..=2 {
            e.celdas[usize::from((z * e.alto + 2) * e.ancho + 11)] = Celda::Aire;
        }
        e.contexto.conexiones.push(ConexionLocal {
            id: IdConexion(7),
            desde: IdEspacio(0),
            hasta: IdEspacio(1),
            recorrido: vec![Posicion { x: 11, y: 2, z: 1 }],
            control: None,
            salida: false,
        });
        e.recordar_terreno();
        e.coordinar_planes().unwrap();
        let elegido = e.intento_de(0);
        assert!(
            matches!(elegido,Intento::Mover(p) if p.x>=10 && p.y<=3),
            "{elegido:?}"
        );
        e.contexto.conexiones.reverse();
        assert_eq!(e.intento_de(0), elegido);
        assert!(!e.espacios_descubiertos.contains(&IdEspacio(1)));
    }
    #[test]
    fn errores_locales_conservan_ids_y_rechazan_antes_de_mutar() {
        let mundo = mundo(3, 2);
        let mut e =
            Encuentro::nuevo_de_prueba(&mundo, &[actor(0)], actor(2), &[], &mut Dado(0)).unwrap();
        let posicion = Posicion {
            x: e.ancho,
            y: 0,
            z: 1,
        };
        let terreno = e.celdas.clone();
        assert_eq!(
            e.aplicar_comandos(
                &[ComandoEncuentro::Voxel {
                    posicion,
                    terreno: Celda::Muro
                }],
                &mundo
            ),
            Err(ErrorEncuentro::PosicionFueraDeLimites(posicion))
        );
        assert_eq!(e.celdas, terreno);
        assert_eq!(e.pulso, 0);
        let ficha = IdFicha(99);
        let elemento = IdElementoLocal(99);
        assert_eq!(
            e.solicitar_puerta(ficha, elemento, EstadoPuerta::Abierta),
            Err(ErrorEncuentro::ReferenciaLocal { ficha, elemento })
        );
        e.decision_evacuacion.push(e.fichas[0].id);
        assert!(matches!(
            e.avanzar(&mut Dado(0)),
            Err(ErrorEncuentro::EstadoIncompatible { .. })
        ));
        assert_eq!(e.pulso, 0);
    }
    #[test]
    fn consecuencias_locales_decision_abandono_y_contabilidad_completa() {
        let mut e = Encuentro::fijo_matar(
            &mundo(3, 2),
            &[actor(0), actor(1)],
            actor(2),
            &[],
            &mut Dado(0),
            RecetaDePrueba::Prueba(MapaPrueba::Palacio),
        )
        .unwrap();
        e.fichas[1].golpes = 2;
        e.fichas[2].golpes = 3;
        e.reconsiderar(true);
        e.planes.clear(); // Un plan sin progreso debe devolver el control, no girar eternamente.
        for _ in 0..8 {
            e.avanzar(&mut Dado(0)).unwrap();
        }
        assert_eq!(e.decision_evacuacion, vec![e.fichas[1].id]);
        let pulso = e.pulso;
        assert!(e.avanzar(&mut Dado(0)).is_err());
        e.responder_evacuacion(false).unwrap();
        assert_eq!(e.pulso, pulso);
        assert!(e.abandonados_confirmados.is_empty());
        e.planes.clear();
        for _ in 0..8 {
            e.avanzar(&mut Dado(0)).unwrap();
        }
        e.responder_evacuacion(true).unwrap();
        let fin = e.pulso + 100;
        while e.pulso < fin {
            if e.resultado.is_some() {
                break;
            }
            // Sin planes nadie avanza: el jugador reintenta hasta el cierre.
            if let Some(o) = &e.oportunidad {
                e.elegir(o.por_defecto()).unwrap();
                continue;
            }
            e.avanzar(&mut Dado(0)).unwrap();
        }
        let r = e.resultado.as_ref().unwrap();
        assert_eq!(r.causa, CausaFin::SalidaResuelta);
        assert_eq!(r.fichas[&e.fichas[0].id], ResultadoFicha::Salio);
        assert_eq!(
            r.fichas[&e.fichas[1].id],
            ResultadoFicha::Permanece(e.lugar)
        );
        assert_eq!(r.fichas[&e.fichas[2].id], ResultadoFicha::Muerto);
        assert!(!e.fichas[1].salio);
        e.validar_conclusion(r).unwrap();
        let mut incompleto = r.clone();
        incompleto.fichas.remove(&e.fichas[1].id);
        assert!(e.validar_conclusion(&incompleto).is_err());
        let mut causa_falsa = r.clone();
        causa_falsa.causa = CausaFin::Derrota;
        assert!(e.validar_conclusion(&causa_falsa).is_err());
    }
    #[test]
    fn consecuencias_locales_captura_parcial_no_atraviesa_espacios() {
        let mut e = Encuentro::fijo_matar(
            &mundo(3, 2),
            &[actor(0), actor(1)],
            actor(2),
            &[],
            &mut Dado(0),
            RecetaDePrueba::Prueba(MapaPrueba::Palacio),
        )
        .unwrap();
        e.fichas[0].golpes = 2;
        e.fichas[1].golpes = 2;
        let enemigo = e.fichas[2].posicion;
        e.fichas[1].posicion = Posicion {
            x: enemigo.x - 1,
            ..enemigo
        };
        e.contexto.conexiones.clear();
        e.estructura_cambiada();
        // Aislar físicamente al primer herido; quitar pistas no levanta paredes.
        let aislado = e.fichas[0].posicion;
        for y in aislado.y - 1..=aislado.y + 1 {
            for x in aislado.x - 1..=aislado.x + 1 {
                if (x, y) != (aislado.x, aislado.y) {
                    for z in aislado.z..=aislado.z + 1 {
                        let indice = usize::from((z * e.alto + y) * e.ancho + x);
                        e.celdas[indice] = Celda::Muro;
                    }
                }
            }
        }
        e.planes.clear();
        e.avanzar(&mut Dado(0)).unwrap();
        let r = e.resultado.as_ref().unwrap();
        assert_eq!(r.causa, CausaFin::Captura);
        assert_eq!(
            r.fichas[&e.fichas[0].id],
            ResultadoFicha::Permanece(e.lugar)
        );
        assert_eq!(
            r.fichas[&e.fichas[1].id],
            ResultadoFicha::Capturado(e.fichas[2].id)
        );
        e.validar_conclusion(r).unwrap();
    }
    #[test]
    fn robo_palacio_companeros_cruzan_umbral() {
        use crate::{ObjetoInicial, RelacionInicial, TipoRelacion};
        let mut d = datos(4, 3);
        let objeto = IdObjeto::desde_posicion(0).unwrap();
        d.relaciones.push(RelacionInicial {
            mercancia: None,
            tipo: TipoRelacion::GuardadoEn,
            origen: ExtremoRelacion::Objeto(objeto),
            destino: ExtremoRelacion::Lugar(IdLugar::desde_posicion(0).unwrap()),
        });
        let m = Mundo::nuevo_con_elementos(
            d,
            0,
            vec![ObjetoInicial {
                id: objeto,
                caracteristicas: vec![],
            }],
        )
        .unwrap();
        let mut e = Encuentro::fijo_robo(
            &m,
            &[actor(0), actor(1), actor(2)],
            objeto,
            None,
            &[actor(3)],
            &mut Dado(19),
            RecetaDePrueba::Prueba(MapaPrueba::Palacio),
        )
        .unwrap();
        e.fichas.iter_mut().find(|f| !f.aliado).unwrap().ataque = -1000;
        let mut cruzaron = BTreeSet::new();
        for _ in 0..300 {
            if e.desenlace.is_some() {
                break;
            }
            // El guardia mira el camino: van a la carrera por el botín (con
            // un dado fijo, pelear con él no termina nunca).
            if let Some(o) = &e.oportunidad {
                let opcion = if o.opciones.contains(&Opcion::PorElObjetivo) {
                    Opcion::PorElObjetivo
                } else {
                    o.por_defecto()
                };
                e.elegir(opcion).unwrap();
                continue;
            }
            e.avanzar(&mut Dado(10)).unwrap();
            for f in e.fichas.iter().filter(|f| f.aliado && f.posicion.x > 11) {
                cruzaron.insert(f.id);
            }
            if e.bloqueado {
                panic!(
                    "bloqueo: {:?}; intentos {:?}; conocidos {:?}",
                    e.fichas,
                    (0..e.fichas.len())
                        .map(|i| e.intento_de(i))
                        .collect::<Vec<_>>(),
                    e.espacios_descubiertos
                );
            }
        }
        assert_eq!(cruzaron.len(), 3, "{:?}", e.fichas);
        assert_eq!(e.desenlace, Some(Desenlace::Exito));
    }
    #[test]
    fn objetos_encuentro_extrae_y_recoge_de_nuevo_si_cae_el_portador() {
        use crate::{ObjetoInicial, RelacionInicial, TipoRelacion};
        let mut d = datos(3, 2);
        let objeto = IdObjeto::desde_posicion(0).unwrap();
        d.relaciones.push(RelacionInicial {
            mercancia: None,
            tipo: TipoRelacion::GuardadoEn,
            origen: ExtremoRelacion::Objeto(objeto),
            destino: ExtremoRelacion::Lugar(IdLugar::desde_posicion(0).unwrap()),
        });
        let m = Mundo::nuevo_con_elementos(
            d,
            0,
            vec![ObjetoInicial {
                id: objeto,
                caracteristicas: vec![],
            }],
        )
        .unwrap();
        for caer in [false, true] {
            let mut e = Encuentro::fijo_robo(
                &m,
                &[actor(0), actor(1)],
                objeto,
                None,
                &[],
                &mut Dado(19),
                RecetaDePrueba::Prueba(MapaPrueba::CAMPAMENTO),
            )
            .unwrap();
            assert_eq!(e.fichas.len(), 2);
            assert!(e.objetivo.is_none());
            let mut cayo = false;
            let mut recogidas = 0;
            for _ in 0..500 {
                if e.desenlace.is_some() {
                    break;
                }
                if caer
                    && !cayo
                    && let Some(i) = e.botin.as_ref().unwrap().portador
                {
                    e.fichas.iter_mut().find(|f| f.id == i).unwrap().golpes = 2;
                    cayo = true;
                }
                e.avanzar(&mut Dado(19)).unwrap();
                recogidas += e
                    .sucesos
                    .iter()
                    .filter(|s| matches!(s, Suceso::ObjetoRecogido { .. }))
                    .count();
                assert!(!e.bloqueado);
            }
            assert_eq!(e.desenlace, Some(Desenlace::Exito));
            assert!(e.botin.as_ref().unwrap().fuera);
            assert_eq!(recogidas, if caer { 2 } else { 1 });
        }
    }
    #[test]
    fn rescate_relaciones_conserva_ids_y_no_duplica_al_recapturar() {
        use crate::{ExtremoRelacion, LoteOperaciones, OperacionMundo as Op, TipoRelacion};
        let mut m = mundo(3, 2);
        let confirmar = Op::ConfirmarRescate {
            actor: actor(1),
            captor: actor(2),
            rescatador: actor(0),
        };
        for _ in 0..2 {
            m.aplicar_lote(LoteOperaciones::uno(Op::RegistrarCautiverio {
                actor: actor(1),
                captor: actor(2),
            }))
            .unwrap();
            let id = m
                .relaciones()
                .iter()
                .find(|r| r.tipo() == TipoRelacion::PrisioneroDe)
                .unwrap()
                .id();
            m.aplicar_lote(LoteOperaciones::uno(confirmar.clone()))
                .unwrap();
            assert_eq!(m.relacion(id).unwrap().tipo(), TipoRelacion::LiberadoDe);
            m.aplicar_lote(LoteOperaciones::uno(confirmar.clone()))
                .unwrap();
            assert_eq!(m.relaciones().len(), 3);
            let ids = m.relaciones_de(ExtremoRelacion::Actor(actor(0))).unwrap();
            assert_eq!(ids.len(), 1);
            assert_eq!(m.relacion(ids[0]).unwrap().tipo(), TipoRelacion::SalvadoPor);
        }
    }
    #[test]
    fn rescatar_a_un_esclavo_lo_libera_de_su_amo() {
        use crate::{
            ExtremoRelacion, LoteOperaciones, OperacionMundo as Op, RelacionInicial, TipoRelacion,
        };
        let mut d = datos(3, 2);
        d.relaciones.push(RelacionInicial {
            mercancia: None,
            tipo: TipoRelacion::EsclavoDe,
            origen: ExtremoRelacion::Actor(actor(1)),
            destino: ExtremoRelacion::Actor(actor(2)),
        });
        let mut m = Mundo::nuevo(d).unwrap();
        m.aplicar_lote(LoteOperaciones::uno(Op::ConfirmarRescate {
            actor: actor(1),
            captor: actor(2),
            rescatador: actor(0),
        }))
        .unwrap();
        let tipos: Vec<_> = m
            .relaciones_de(ExtremoRelacion::Actor(actor(1)))
            .unwrap()
            .iter()
            .map(|id| m.relacion(*id).unwrap().tipo())
            .collect();
        assert!(tipos.contains(&TipoRelacion::LiberadoDe));
        assert!(tipos.contains(&TipoRelacion::SalvadoPor));
        assert!(!tipos.contains(&TipoRelacion::EsclavoDe));
    }
    #[test]
    fn rescate_libera_y_extrae_incluso_incapacitado() {
        let m = mundo(3, 2);
        for golpes in [0, 2] {
            let mut e = Encuentro::fijo_rescate(
                &m,
                &[actor(0), actor(1)],
                actor(2),
                None,
                &[],
                &mut Dado(19),
                RecetaDePrueba::Prueba(MapaPrueba::CAMPAMENTO),
            )
            .unwrap();
            let objetivo = e.indice_objetivo().unwrap();
            e.fichas[objetivo].golpes = golpes;
            let mut liberaciones = 0;
            for _ in 0..300 {
                if e.desenlace.is_some() {
                    break;
                }
                e.avanzar(&mut Dado(19)).unwrap();
                liberaciones += e
                    .sucesos
                    .iter()
                    .filter(|s| matches!(s, Suceso::Liberado { .. }))
                    .count();
                assert!(!e.bloqueado);
            }
            assert_eq!(e.desenlace, Some(Desenlace::Exito));
            assert_eq!(liberaciones, 1);
            assert!(e.rescatado_fuera());
            assert_eq!(e.fichas[e.indice_objetivo().unwrap()].golpes, golpes);
        }
    }
    #[test]
    fn rescate_retirada_sin_liberar_no_es_exito() {
        let m = mundo(3, 2);
        let mut e = Encuentro::fijo_rescate(
            &m,
            &[actor(0), actor(1)],
            actor(2),
            None,
            &[],
            &mut Dado(19),
            RecetaDePrueba::Prueba(MapaPrueba::CAMPAMENTO),
        )
        .unwrap();
        e.reconsiderar(true);
        for _ in 0..40 {
            if e.desenlace.is_some() {
                break;
            }
            e.avanzar(&mut Dado(19)).unwrap();
        }
        assert_eq!(e.desenlace, Some(Desenlace::Retirada));
        assert!(e.fichas[e.indice_objetivo().unwrap()].cautivo);
        assert!(!e.rescatado_fuera());
    }
    #[test]
    fn escenarios_simples_conectados_distintos_y_jugables() {
        let m = mundo(7, 3);
        let mut formas = Vec::new();
        for escenario in [
            RecetaDePrueba::Prueba(MapaPrueba::Palacio),
            RecetaDePrueba::Calles(generacion::Barrio::Viejo, generacion::Frente::Plaza),
            RecetaDePrueba::Bosque,
            RecetaDePrueba::Ladera,
            RecetaDePrueba::Costa,
        ] {
            let mut e = Encuentro::fijo_matar(
                &m,
                &[actor(0), actor(1), actor(2)],
                actor(3),
                &[actor(4), actor(5), actor(6)],
                &mut Dado(19),
                escenario,
            )
            .unwrap();
            let otra = Encuentro::fijo_matar(
                &m,
                &[actor(0), actor(1), actor(2)],
                actor(3),
                &[actor(4), actor(5), actor(6)],
                &mut Dado(19),
                escenario,
            )
            .unwrap();
            assert_eq!(e, otra);
            assert!(
                !formas.contains(&e.celdas),
                "geometría repetida: {escenario:?}"
            );
            formas.push(e.celdas.clone());
            let mut vistos = BTreeSet::from([e.entrada]);
            let mut cola = VecDeque::from([e.entrada]);
            while let Some(p) = cola.pop_front() {
                for vecino in e.vecinos(p) {
                    if vistos.insert(vecino) {
                        cola.push_back(vecino);
                    }
                }
            }
            assert!(
                e.fichas.iter().all(|f| vistos.contains(&f.posicion)),
                "inicio aislado: {escenario:?}"
            );
            for _ in 0..400 {
                if e.desenlace.is_some() {
                    break;
                }
                if let Some(o) = &e.oportunidad {
                    assert_ne!(o.situacion, Situacion::SinAvance, "atasco: {escenario:?}");
                    e.elegir(o.por_defecto()).unwrap();
                    continue;
                }
                e.avanzar(&mut Dado(19)).unwrap();
                assert!(!e.bloqueado, "atasco: {escenario:?}");
            }
            assert!(e.desenlace.is_some(), "no termina: {escenario:?}");
        }
    }
    #[test]
    fn ciclo3_campamento_conectado_reproducible_con_dos_pasos() {
        let m = mundo(7, 3);
        for dado in [0, 19] {
            let e = Encuentro::fijo_matar(
                &m,
                &[actor(0), actor(1), actor(2)],
                actor(3),
                &[actor(4), actor(5), actor(6)],
                &mut Dado(dado),
                RecetaDePrueba::Prueba(MapaPrueba::CAMPAMENTO),
            )
            .unwrap();
            let otra = Encuentro::fijo_matar(
                &m,
                &[actor(0), actor(1), actor(2)],
                actor(3),
                &[actor(4), actor(5), actor(6)],
                &mut Dado(dado),
                RecetaDePrueba::Prueba(MapaPrueba::CAMPAMENTO),
            )
            .unwrap();
            assert_eq!(e, otra);
            // Al llegar solo conocen la orilla de entrada: el campamento
            // queda lejos de la vista.
            assert_eq!(e.espacios_descubiertos, BTreeSet::from([IdEspacio(0)]));
            assert!(!e.contacto_hostil());
            assert!(!e.referencias.contains_key("brecha_norte"));
            let mut vistos = BTreeSet::from([e.entrada]);
            let mut cola = VecDeque::from([e.entrada]);
            while let Some(p) = cola.pop_front() {
                for vecino in e.vecinos(p) {
                    if vistos.insert(vecino) {
                        cola.push_back(vecino);
                    }
                }
            }
            assert!(e.fichas.iter().all(|f| vistos.contains(&f.posicion)));
            for nombre in ["paso_norte", "paso_sur"] {
                let paso = e.referencias[nombre];
                assert!(vistos.contains(&paso));
                assert_eq!(e.terreno(paso), Some(Celda::Aire));
            }
            assert_eq!(
                (1..16)
                    .filter(|&y| e.suelo(Posicion { z: 1, x: 20, y }))
                    .count(),
                4
            );
            // Espacios divididos sobre el barranco, con una conexión por paso.
            assert_eq!(e.contexto.espacios[0].max.x, 20);
            assert_eq!(e.contexto.espacios[1].min.x, 21);
            let cruces: Vec<_> = e.contexto.conexiones.iter().filter(|c| !c.salida).collect();
            assert_eq!(cruces.len(), 2);
            assert!(cruces.iter().all(|c| {
                c.desde == IdEspacio(0)
                    && c.hasta == IdEspacio(1)
                    && c.recorrido.iter().all(|p| p.x == 20 && e.suelo(*p))
            }));
            // Dos pasos de ancho 2, cada uno rodeo del otro.
            assert_eq!(e.contexto.pasos.len(), 2);
            for (paso, otro) in [(0, 1), (1, 0)] {
                let p = &e.contexto.pasos[paso];
                assert_eq!(p.ancho, 2);
                assert_eq!(p.casillas.len(), 2);
                assert_eq!(p.rodeos, vec![IdPaso(otro)]);
                assert!(p.casillas.iter().all(|c| e.suelo(*c)));
            }
            assert_eq!(
                e.contexto.pasos[0].casillas[0].y,
                e.referencias["paso_norte"].y
            );
            assert_eq!(
                e.contexto.pasos[1].casillas[0].y,
                e.referencias["paso_sur"].y
            );
            let mut retirada = e.clone();
            retirada.reconsiderar(true);
            for _ in 0..50 {
                if retirada.desenlace.is_some() {
                    break;
                }
                retirada.avanzar(&mut Dado(19)).unwrap();
            }
            assert_eq!(retirada.desenlace, Some(Desenlace::Retirada));
        }
    }
    #[test]
    fn notas_tacticas_rechazan_pasos_invalidos() {
        let m = mundo(5, 2);
        let base = Encuentro::fijo_matar(
            &m,
            &[actor(0), actor(1)],
            actor(2),
            &[actor(3), actor(4)],
            &mut Dado(0),
            RecetaDePrueba::Prueba(MapaPrueba::CAMPAMENTO),
        )
        .unwrap();
        base.validar_geometria().unwrap();
        let invalida = |cambiar: &dyn Fn(&mut Vec<PasoTactico>)| {
            let mut e = base.clone();
            cambiar(&mut e.contexto.pasos);
            e.validar_geometria().is_err()
        };
        assert!(invalida(&|p| p[0].ancho = 0));
        assert!(invalida(&|p| p[0].ancho = 3));
        assert!(invalida(&|p| p[0].casillas[0].y = 0));
        assert!(invalida(&|p| p[0].une = (IdEspacio(0), IdEspacio(7))));
        assert!(invalida(&|p| p[0].une = (IdEspacio(0), IdEspacio(0))));
        assert!(invalida(&|p| p[0].rodeos = vec![IdPaso(9)]));
        assert!(invalida(&|p| p[1].id = IdPaso(0)));
        assert!(invalida(&|p| p.truncate(1)));
    }
    #[test]
    fn ciclo2_comandos_locales_validan_y_no_confirman_prefijos_invalidos() {
        let m = mundo(3, 2);
        let mut e =
            Encuentro::nuevo_de_prueba(&m, &[actor(0), actor(1)], actor(2), &[], &mut Dado(19))
                .unwrap();
        let inicial = e.clone();
        let abrir = ComandoEncuentro::Despejar {
            posicion: Posicion { z: 1, x: 15, y: 7 },
            alto: 2,
        };
        let invalido = ComandoEncuentro::Reubicar {
            actor: actor(0),
            posicion: e.fichas[1].posicion,
        };
        assert!(e.aplicar_comandos(&[abrir.clone(), invalido], &m).is_err());
        assert_eq!(e, inicial);
        let destino = Posicion { z: 1, x: 5, y: 8 };
        e.aplicar_comandos(
            &[
                abrir,
                ComandoEncuentro::Reubicar {
                    actor: actor(0),
                    posicion: destino,
                },
            ],
            &m,
        )
        .unwrap();
        assert_eq!(e.fichas[0].posicion, destino);
        assert_eq!(e.terreno(Posicion { z: 1, x: 15, y: 7 }), Some(Celda::Aire));
        let inicial = e.clone();
        assert!(
            e.aplicar_comandos(
                &[ComandoEncuentro::Voxel {
                    posicion: e.entrada,
                    terreno: Celda::Muro
                }],
                &m
            )
            .is_err()
        );
        assert_eq!(e, inicial);
    }
    #[test]
    fn companeros_rodean_al_aliado_que_ya_combate() {
        let m = mundo(4, 3);
        let mut e = Encuentro::nuevo_de_prueba(
            &m,
            &[actor(0), actor(1), actor(2)],
            actor(3),
            &[],
            &mut Dado(19),
        )
        .unwrap();
        for (i, x) in [20, 19, 18, 21].into_iter().enumerate() {
            e.fichas[i].posicion = Posicion { z: 1, x, y: 8 };
        }
        e.descubierta = true;
        // Todos los golpes fallan: comprobamos posicionamiento, sin que una baja abra espacio.
        // Una pelea en la que nadie acierta termina ofreciéndose como sin
        // avance; para entonces ya rodearon.
        e.espacios_descubiertos.insert(IdEspacio(1));
        for _ in 0..12 {
            if e.oportunidad.is_some() {
                break;
            }
            e.avanzar(&mut Dado(0)).unwrap();
        }
        assert!(
            e.fichas[..3]
                .iter()
                .all(|f| e.contacto(f.posicion, e.fichas[3].posicion))
        );
        let posiciones = e.fichas.iter().map(|f| f.posicion).collect::<BTreeSet<_>>();
        assert_eq!(posiciones.len(), 4);
    }
    #[test]
    fn los_companeros_se_cruzan_en_un_paso_angosto() {
        let m = mundo(3, 1);
        let mut e =
            Encuentro::nuevo_de_prueba(&m, &[actor(0), actor(1)], actor(2), &[], &mut Dado(19))
                .unwrap();
        // Uno va hacia adentro y el otro hacia afuera, por la brecha.
        let (a, b) = (
            Posicion { x: 14, y: 8, z: 1 },
            Posicion { x: 15, y: 8, z: 1 },
        );
        e.fichas[0].posicion = a;
        e.fichas[1].posicion = b;
        e.fichas[2].posicion = Posicion { x: 27, y: 8, z: 1 };
        let destinos = BTreeMap::from([(0, b), (1, a)]);
        assert_eq!(movimientos_permitidos(&destinos, &e.fichas), vec![0, 1]);
        // Un rival no se deja atravesar.
        e.fichas[1].posicion = Posicion { x: 2, y: 8, z: 1 };
        e.fichas[2].posicion = b;
        let destinos = BTreeMap::from([(0, b), (2, a)]);
        assert!(movimientos_permitidos(&destinos, &e.fichas).is_empty());
        // Tres compañeros en rueda también rotan; si uno no se mueve, nadie.
        e.fichas[1].posicion = b;
        e.fichas[2].posicion = Posicion { x: 27, y: 8, z: 1 };
        let c = Posicion { x: 14, y: 9, z: 1 };
        let mut tres = e.clone();
        tres.fichas[2].aliado = true;
        tres.fichas[2].posicion = c;
        let rueda = BTreeMap::from([(0, b), (1, c), (2, a)]);
        assert_eq!(movimientos_permitidos(&rueda, &tres.fichas), vec![0, 1, 2]);
        let trabada = BTreeMap::from([(0, b), (1, c)]);
        assert!(movimientos_permitidos(&trabada, &tres.fichas).is_empty());
        // Si el primero que quiere una casilla no puede moverse, la toma el
        // siguiente que sí: el cruce no se pierde.
        let aspirantes = [(2, a), (0, b), (1, a)];
        let destinos = repartir_destinos(&aspirantes, &BTreeSet::new(), &tres.fichas);
        assert_eq!(destinos, BTreeMap::from([(0, b), (1, a)]));
        assert_eq!(movimientos_permitidos(&destinos, &tres.fichas), vec![0, 1]);
    }
    #[test]
    fn auxiliar_solo_si_alguien_llega_y_al_elegirlo_siguen() {
        let m = mundo(3, 1);
        let base =
            Encuentro::nuevo_de_prueba(&m, &[actor(0), actor(1)], actor(2), &[], &mut Dado(19))
                .unwrap();
        let caido = Posicion { x: 5, y: 12, z: 1 };
        let preparar = |encerrado: bool| {
            let mut e = base.clone();
            e.fichas[0].posicion = Posicion { x: 2, y: 8, z: 1 };
            e.fichas[1].posicion = caido;
            e.fichas[1].golpes = 2;
            e.fichas[2].golpes = 3;
            if encerrado {
                for y in 11..=13 {
                    for x in 4..=6 {
                        if (x, y) != (5, 12) {
                            for z in 0..=2 {
                                let i = usize::from((z * e.alto + y) * e.ancho + x);
                                e.celdas[i] = Celda::Muro;
                            }
                        }
                    }
                }
            }
            e.recordar_terreno();
            e.decision_evacuacion = vec![e.fichas[1].id];
            e.bloqueado = true;
            e.ofrecer_oportunidad();
            e
        };
        let encerrado = preparar(true);
        assert_eq!(
            encerrado.oportunidad.as_ref().unwrap().opciones,
            vec![Opcion::Abandonar]
        );
        let mut libre = preparar(false);
        assert_eq!(
            libre.oportunidad.as_ref().unwrap().opciones,
            vec![Opcion::Auxiliar, Opcion::Abandonar]
        );
        libre.elegir(Opcion::Auxiliar).unwrap();
        assert!(!libre.bloqueado);
        assert!(
            libre
                .planes
                .iter()
                .all(|p| p.estado != EstadoPlan::Bloqueado)
        );
    }
    #[test]
    fn ataques_simultaneos_no_anulan_la_intencion_del_rival() {
        let m = mundo(2, 1);
        let mut e =
            Encuentro::nuevo_de_prueba(&m, &[actor(0)], actor(1), &[], &mut Dado(19)).unwrap();
        e.fichas[0].posicion = Posicion { z: 1, x: 20, y: 8 };
        e.fichas[1].posicion = Posicion { z: 1, x: 21, y: 8 };
        e.fichas[0].golpes = 1;
        e.fichas[1].golpes = 1;
        e.descubierta = true;
        e.espacios_descubiertos.insert(IdEspacio(1));
        e.avanzar(&mut Dado(19)).unwrap();
        assert_eq!((e.fichas[0].golpes, e.fichas[1].golpes), (2, 2));
        assert_eq!(
            e.sucesos
                .iter()
                .filter(|s| matches!(s, Suceso::Golpe { acierto: true, .. }))
                .count(),
            2
        );
    }
    #[test]
    fn reaccion_al_rodear_acierta_detiene_y_fallo_permite_paso() {
        for (dado, se_mueve) in [(19, false), (0, true)] {
            let m = mundo(2, 1);
            let mut e =
                Encuentro::nuevo_de_prueba(&m, &[actor(0)], actor(1), &[], &mut Dado(19)).unwrap();
            e.fichas[0].posicion = Posicion { z: 1, x: 20, y: 8 };
            e.fichas[1].posicion = Posicion { z: 1, x: 21, y: 8 };
            e.entrada = Posicion { z: 1, x: 21, y: 7 };
            e.reconsiderar(true);
            e.descubierta = true;
            e.espacios_descubiertos.insert(IdEspacio(1));
            e.recordar_terreno();
            assert_eq!(e.intento_de(0), Intento::Mover(e.entrada));
            e.avanzar(&mut Dado(dado)).unwrap();
            assert_eq!(e.fichas[0].posicion == e.entrada, se_mueve);
            assert_eq!(
                e.sucesos
                    .iter()
                    .filter(|s| matches!(
                        s,
                        Suceso::Golpe {
                            atacante: IdFicha(1),
                            reaccion: true,
                            ..
                        }
                    ))
                    .count(),
                1
            );
        }
    }
    #[test]
    fn diagonales_sin_cortar_esquinas_y_movimiento_de_ambos_bandos() {
        let m = mundo(10, 5);
        let grupo = (0..5).map(actor).collect::<Vec<_>>();
        let defensa = (6..10).map(actor).collect::<Vec<_>>();
        let mut e =
            Encuentro::nuevo_de_prueba(&m, &grupo, actor(5), &defensa, &mut Dado(0)).unwrap();
        e.descubierta = true;
        for (i, f) in e.fichas.iter_mut().enumerate() {
            f.posicion = Posicion {
                z: 1,
                x: if i < 5 { 4 } else { 25 },
                y: 2 + ((i % 5) * 3) as u16,
            };
        }
        assert!(
            e.vecinos(Posicion { z: 1, x: 4, y: 8 })
                .contains(&Posicion { z: 1, x: 5, y: 9 })
        );
        assert!(!e.contacto(
            Posicion { z: 1, x: 14, y: 7 },
            Posicion { z: 1, x: 15, y: 8 }
        ));
        // Cada bando se mueve cuando su plan lo decide (la defensa espera
        // hasta ver venir al grupo): de a una casilla, sin pisarse.
        let mut movieron = [false, false];
        for _ in 0..30 {
            if e.desenlace.is_some() || e.oportunidad.is_some() || movieron == [true, true] {
                break;
            }
            let antes = e.fichas.clone();
            e.avanzar(&mut Dado(0)).unwrap();
            for s in &e.sucesos {
                if let Suceso::Paso { ficha, .. } = s {
                    movieron[usize::from(ficha.0 >= 5)] = true;
                }
            }
            for (a, b) in antes.iter().zip(&e.fichas) {
                assert!(distancia(a.posicion, b.posicion) <= 1);
            }
            let ocupadas = e.fichas.iter().filter(|f| f.puede_actuar()).count();
            let posiciones = e
                .fichas
                .iter()
                .filter(|f| f.puede_actuar())
                .map(|f| f.posicion)
                .collect::<BTreeSet<_>>();
            assert_eq!(posiciones.len(), ocupadas);
        }
        assert_eq!(movieron, [true, true]);
    }
    #[test]
    fn generacion_reproducible_y_retirada_carga_a_los_incapacitados() {
        let m = mundo(4, 3);
        let grupo = [actor(0), actor(1), actor(2)];
        let mut e = Encuentro::nuevo_de_prueba(&m, &grupo, actor(3), &[], &mut Dado(0)).unwrap();
        assert_eq!(
            e,
            Encuentro::nuevo_de_prueba(&m, &grupo, actor(3), &[], &mut Dado(0)).unwrap()
        );
        e.fichas[1].golpes = 2;
        e.fichas[2].golpes = 2;
        e.reconsiderar(true);
        for _ in 0..150 {
            if e.desenlace.is_some() {
                break;
            }
            e.avanzar(&mut Dado(0)).unwrap();
            if e.bloqueado {
                e.reconsiderar(true);
            }
        }
        assert_eq!(e.desenlace, Some(Desenlace::Retirada));
        assert!(e.fichas.iter().filter(|f| f.aliado).all(|f| f.salio));
    }
    #[test]
    fn contexto_local_rechaza_puerta_compartida_por_conexiones_distintas() {
        let mut e = Encuentro::fijo_matar(
            &mundo(2, 1),
            &[actor(0)],
            actor(1),
            &[],
            &mut Dado(0),
            RecetaDePrueba::Prueba(MapaPrueba::Palacio),
        )
        .unwrap();
        let mut falsa = e
            .contexto
            .conexiones
            .iter()
            .find(|c| c.control.is_some())
            .unwrap()
            .clone();
        falsa.id = IdConexion(200);
        e.contexto.conexiones.push(falsa);
        assert_eq!(
            e.validar_geometria(),
            Err(ErrorGeometria::ReferenciaInvalida)
        );
    }

    #[test]
    fn espacio_local_rechaza_botin_sin_apoyo() {
        let mut e =
            Encuentro::nuevo_de_prueba(&mundo(2, 1), &[actor(0)], actor(1), &[], &mut Dado(0))
                .unwrap();
        e.botin = Some(Botin {
            objeto: IdObjeto::desde_posicion(0).unwrap(),
            ubicacion_inicial: ExtremoRelacion::Lugar(IdLugar::desde_posicion(0).unwrap()),
            posicion: Posicion { x: 2, y: 2, z: 7 },
            portador: None,
            fuera: false,
        });
        assert_eq!(
            e.validar_geometria(),
            Err(ErrorGeometria::ReferenciaInvalida)
        );
    }

    #[test]
    fn contexto_local_navegacion_no_publica_el_blanco_oculto() {
        let e = Encuentro::nuevo_de_prueba(&mundo(2, 1), &[actor(0)], actor(1), &[], &mut Dado(0))
            .unwrap();
        let vista = e.perspectiva_de(e.fichas[0].id).unwrap();
        assert_eq!(e.terreno_recordado(e.fichas[1].posicion), None);
        assert!(vista.ficha(e.fichas[1].id).is_some_and(|f| f.salio));
        assert!(e.terreno_recordado(e.fichas[0].posicion).is_some());
    }

    #[test]
    fn espacio_local_presencia_probable_tiene_envolvente_estable() {
        let e = ElementoLocal {
            id: IdElementoLocal(99),
            clase: ClaseElemento::PresenciaProbable,
            posicion: Posicion { x: 2, y: 2, z: 1 },
            alto: 2,
            definido: false,
        };
        assert_eq!(e.apariencia(), AparienciaLocal::Indefinida);
        assert_eq!(e.envolvente().unwrap().max.z, 2);
        assert_eq!(
            Celda::Solido(MaterialLocal::Metal).material(),
            Some(MaterialLocal::Metal)
        );
    }

    #[test]
    fn espacio_local_rechaza_ciclo_de_transportistas() {
        let mut e = Encuentro::nuevo_de_prueba(
            &mundo(3, 2),
            &[actor(0), actor(1)],
            actor(2),
            &[],
            &mut Dado(0),
        )
        .unwrap();
        let primero = e.fichas[0].id;
        let segundo = e.fichas[1].id;
        e.fichas[0].transportado_por = Some(segundo);
        e.fichas[1].transportado_por = Some(primero);
        assert_eq!(
            e.validar_geometria(),
            Err(ErrorGeometria::ReferenciaInvalida)
        );
    }

    #[test]
    fn espacio_local_dos_alturas_y_cuerpos_de_altura_dos() {
        let e = Encuentro::fijo_matar(
            &mundo(2, 1),
            &[actor(0)],
            actor(1),
            &[],
            &mut Dado(0),
            RecetaDePrueba::Prueba(MapaPrueba::DosAlturas),
        )
        .unwrap();
        assert_eq!((e.ancho, e.alto, e.altura), (31, 17, 8));
        for z in 1..=2 {
            assert_eq!(e.terreno(Posicion { x: 18, y: 5, z }), Some(Celda::Muro));
        }
        for z in 4..=5 {
            assert_eq!(e.terreno(Posicion { x: 18, y: 5, z }), Some(Celda::Muro));
            assert_eq!(e.terreno(Posicion { x: 18, y: 8, z }), Some(Celda::Aire));
        }
        assert!(e.puede_ocupar(Posicion { x: 18, y: 8, z: 4 }, None).is_ok());
        let ruta = e
            .contexto
            .conexiones
            .iter()
            .find(|c| c.id == IdConexion(2))
            .unwrap();
        for paso in ruta.recorrido.windows(2) {
            assert_eq!(
                paso[0].x.abs_diff(paso[1].x) + paso[0].y.abs_diff(paso[1].y),
                1
            );
            assert!(paso[0].z.abs_diff(paso[1].z) <= 1);
            assert!(e.vecinos_caminables(paso[0]).contains(&paso[1]));
            assert!(e.vecinos_caminables(paso[1]).contains(&paso[0]));
        }
        assert!(
            e.vecinos_caminables(Posicion { x: 18, y: 8, z: 4 })
                .contains(&Posicion { x: 19, y: 8, z: 4 })
        );
        assert!(!e.contacto(
            Posicion { x: 18, y: 8, z: 1 },
            Posicion { x: 19, y: 8, z: 4 }
        ));
    }
    #[test]
    fn contexto_local_rechaza_escalera_sin_altura_de_transicion() {
        let m = mundo(2, 1);
        let mut e = Encuentro::fijo_matar(
            &m,
            &[actor(0)],
            actor(1),
            &[],
            &mut Dado(0),
            RecetaDePrueba::Prueba(MapaPrueba::DosAlturas),
        )
        .unwrap();
        let anterior = e.clone();
        let techo = ComandoEncuentro::Voxel {
            posicion: Posicion { x: 15, y: 8, z: 3 },
            terreno: Celda::Muro,
        };
        assert!(e.aplicar_comandos(&[techo], &m).is_err());
        assert_eq!(e, anterior);
    }

    #[test]
    fn consecuencias_locales_captor_en_otra_altura_necesita_acceso() {
        let mut e = Encuentro::fijo_matar(
            &mundo(2, 1),
            &[actor(0)],
            actor(1),
            &[],
            &mut Dado(19),
            RecetaDePrueba::Prueba(MapaPrueba::DosAlturas),
        )
        .unwrap();
        // El captor espera arriba, en la plataforma.
        e.fichas[1].posicion = Posicion { x: 24, y: 7, z: 4 };
        e.fichas[0].golpes = 2;
        let mut aislado = e.clone();
        aislado
            .contexto
            .conexiones
            .retain(|c| c.recorrido.len() == 1);
        aislado.estructura_cambiada();
        aislado.avanzar(&mut Dado(19)).unwrap();
        assert_eq!(aislado.desenlace, Some(Desenlace::Derrota));
        assert!(aislado.capturas.is_empty());
        e.avanzar(&mut Dado(19)).unwrap();
        assert_eq!(e.capturas.get(&e.fichas[0].id), Some(&e.fichas[1].id));
    }

    #[test]
    fn vista_local_memoria_de_puerta_no_revela_cierre_fuera_de_observacion() {
        let mut e = Encuentro::fijo_matar(
            &mundo(2, 1),
            &[actor(0)],
            actor(1),
            &[],
            &mut Dado(0),
            RecetaDePrueba::Prueba(MapaPrueba::Palacio),
        )
        .unwrap();
        e.fichas[0].posicion = Posicion { x: 10, y: 8, z: 1 };
        e.cambiar_puerta(IdElementoLocal(0), EstadoPuerta::Abierta, 0)
            .unwrap();
        e.recordar_terreno();
        e.fichas[0].posicion = Posicion { x: 25, y: 8, z: 1 };
        e.espacios_descubiertos.extend([IdEspacio(1), IdEspacio(2)]);
        e.fichas[1].posicion = Posicion { x: 10, y: 8, z: 1 };
        e.cambiar_puerta(IdElementoLocal(0), EstadoPuerta::Cerrada, 1)
            .unwrap();
        e.recordar_terreno();
        assert!(!e.punto_observable(e.elementos[0].posicion));
        assert!(matches!(
            e.elementos_recordados().next().unwrap().clase,
            ClaseElemento::PuertaManual {
                estado: EstadoPuerta::Abierta,
                ..
            }
        ));
    }

    #[test]
    fn contexto_local_puerta_oculta_cambios_del_espacio_recordado() {
        let m = mundo(2, 1);
        let mut e = Encuentro::fijo_matar(
            &m,
            &[actor(0)],
            actor(1),
            &[],
            &mut Dado(0),
            RecetaDePrueba::Prueba(MapaPrueba::Palacio),
        )
        .unwrap();
        // Sin el pasillo de servicio, a la sala intermedia solo se ve por la
        // puerta.
        e.contexto.conexiones.retain(|c| c.id != IdConexion(3));
        let pasillo = Posicion { x: 11, y: 14, z: 1 };
        e.contexto.pasos.retain(|p| !p.casillas.contains(&pasillo));
        notas::derivar_rodeos(&mut e.contexto.pasos);
        for z in 0..=2 {
            let i = usize::from((z * e.alto + 14) * e.ancho + 11);
            e.celdas[i] = Celda::Muro;
        }
        let p = Posicion { x: 17, y: 8, z: 1 };
        assert_eq!(e.terreno_recordado(p), None);
        e.fichas[0].posicion = Posicion { x: 10, y: 8, z: 1 };
        e.espacios_descubiertos.insert(IdEspacio(1));
        e.cambiar_puerta(IdElementoLocal(0), EstadoPuerta::Abierta, 0)
            .unwrap();
        e.recordar_terreno();
        assert_eq!(e.terreno_recordado(p), Some(Celda::Aire));
        e.cambiar_puerta(IdElementoLocal(0), EstadoPuerta::Cerrada, 0)
            .unwrap();
        e.aplicar_comandos(
            &[ComandoEncuentro::Voxel {
                posicion: p,
                terreno: Celda::Muro,
            }],
            &m,
        )
        .unwrap();
        assert_eq!(e.terreno(p), Some(Celda::Muro));
        assert_eq!(e.terreno_recordado(p), Some(Celda::Aire));
        assert!(!e.ficha_observable(&e.fichas[1]));
    }

    #[test]
    fn contexto_local_rechaza_control_de_puerta_ajeno() {
        let mut e = Encuentro::fijo_matar(
            &mundo(2, 1),
            &[actor(0)],
            actor(1),
            &[],
            &mut Dado(0),
            RecetaDePrueba::Prueba(MapaPrueba::Palacio),
        )
        .unwrap();
        assert_eq!(e.espacio_en(e.entrada), Some(IdEspacio(0)));
        assert!(e.conexiones_desde(IdEspacio(0)).any(|c| c.salida));
        e.contexto.conexiones[0].control = Some(IdElementoLocal(99));
        assert_eq!(
            e.validar_geometria(),
            Err(ErrorGeometria::ReferenciaInvalida)
        );
    }

    #[test]
    fn espacio_local_obstaculo_en_la_cabeza_impide_el_paso() {
        let mut e =
            Encuentro::nuevo_de_prueba(&mundo(2, 1), &[actor(0)], actor(1), &[], &mut Dado(0))
                .unwrap();
        let p = Posicion { x: 3, y: 8, z: 1 };
        let id = IdElementoLocal(42);
        e.elementos.push(ElementoLocal {
            id,
            clase: ClaseElemento::Obstaculo,
            posicion: Posicion { z: 2, ..p },
            alto: 1,
            definido: true,
        });
        e.estructura_cambiada();
        assert_eq!(
            e.puede_ocupar(p, None),
            Err(ImpedimentoOcupacion::Obstaculo(id))
        );
        assert!(!e.vecinos_caminables(e.entrada).contains(&p));
    }

    #[test]
    fn contexto_local_invalida_revision_al_cambiar_puerta() {
        let mut e = Encuentro::fijo_matar(
            &mundo(2, 1),
            &[actor(0)],
            actor(1),
            &[],
            &mut Dado(0),
            RecetaDePrueba::Prueba(MapaPrueba::Palacio),
        )
        .unwrap();
        e.fichas[0].posicion = Posicion { x: 10, y: 8, z: 1 };
        let revision = e.contexto.revision_geometria;
        e.cambiar_puerta(IdElementoLocal(0), EstadoPuerta::Abierta, 0)
            .unwrap();
        assert!(e.contexto.revision_geometria > revision);
        assert!(e.puede_ocupar(Posicion { x: 11, y: 8, z: 1 }, None).is_ok());
    }
    #[test]
    fn planes_locales_comportamiento_estable_y_reanudacion_sin_reinicio() {
        let mut e =
            Encuentro::nuevo_de_prueba(&mundo(2, 1), &[actor(0)], actor(1), &[], &mut Dado(0))
                .unwrap();
        let actor = e.fichas[0].id;
        e.coordinar_planes().unwrap();
        let original = e.direccion(actor).unwrap().id;
        e.coordinar_planes().unwrap();
        assert_eq!(e.direccion(actor).unwrap().id, original);
        e.avanzar(&mut Dado(0)).unwrap();
        let posicion = e.ficha(actor).unwrap().posicion;
        e.reconsiderar(true);
        e.coordinar_planes().unwrap();
        assert_ne!(e.direccion(actor).unwrap().id, original);
        e.reconsiderar(false);
        e.coordinar_planes().unwrap();
        assert_eq!(e.direccion(actor).unwrap().plan, IdPlan(0));
        assert_eq!(e.ficha(actor).unwrap().posicion, posicion);
    }

    #[test]
    fn planes_locales_rutas_no_revelan_destino_oculto() {
        let e = Encuentro::nuevo_de_prueba(&mundo(2, 1), &[actor(0)], actor(1), &[], &mut Dado(0))
            .unwrap();
        let rutas = e.mapa_rutas(0);
        assert!(!rutas.contains_key(&e.fichas[1].posicion));
        assert!(rutas.contains_key(&Posicion { x: 16, y: 8, z: 1 }));
    }

    #[test]
    fn planes_locales_auxilio_unico_y_sustitucion_por_incapacidad() {
        let mut e = Encuentro::nuevo_de_prueba(
            &mundo(5, 4),
            &[actor(0), actor(1), actor(2), actor(3)],
            actor(4),
            &[],
            &mut Dado(0),
        )
        .unwrap();
        e.fichas[3].golpes = 2;
        e.reconsiderar(true);
        e.coordinar_planes().unwrap();
        let herido = e.fichas[3].id;
        let auxiliares: Vec<_> = e
            .direcciones
            .iter()
            .filter(|(_, d)| d.papel == Papel::Portador(herido))
            .map(|(id, _)| *id)
            .collect();
        assert_eq!(auxiliares.len(), 1);
        let anterior = auxiliares[0];
        e.fichas
            .iter_mut()
            .find(|f| f.id == anterior)
            .unwrap()
            .golpes = 2;
        e.coordinar_planes().unwrap();
        assert!(e.direccion(anterior).is_none());
        assert_eq!(
            e.direcciones
                .values()
                .filter(|d| d.papel == Papel::Portador(herido))
                .count(),
            1
        );
    }

    #[test]
    fn planes_locales_cancelado_no_se_reanuda_y_sin_participantes_bloquea() {
        let mut e =
            Encuentro::nuevo_de_prueba(&mundo(2, 1), &[actor(0)], actor(1), &[], &mut Dado(0))
                .unwrap();
        e.planes[0].estado = EstadoPlan::Cancelado;
        e.reconsiderar(true);
        e.reconsiderar(false);
        assert_eq!(
            e.planes.iter().find(|p| p.id == IdPlan(0)).unwrap().estado,
            EstadoPlan::Cancelado
        );
        e.coordinar_planes().unwrap();
        assert!(e.direccion(e.fichas[0].id).is_none());
        e.planes[0].estado = EstadoPlan::Activo;
        e.fichas[0].golpes = 2;
        e.coordinar_planes().unwrap();
        assert_eq!(
            e.planes[0].bloqueo,
            Some(MotivoBloqueo::ParticipanteNoDisponible)
        );
    }

    #[test]
    fn planes_locales_prioridad_no_cambia_orden_fisico() {
        let mut e =
            Encuentro::nuevo_de_prueba(&mundo(2, 1), &[actor(0)], actor(1), &[], &mut Dado(0))
                .unwrap();
        let orden = e.prioridad.clone();
        e.fichas[0].posicion = e.entrada;
        e.reconsiderar(true);
        let retirada = e
            .planes
            .iter()
            .position(|p| p.tipo == TipoPlan::Retirada)
            .unwrap();
        assert_eq!(e.planes[retirada].prioridad, 20);
        assert_eq!(e.prioridad, orden);
        assert_eq!(e.planes[0].estado, EstadoPlan::Suspendido);
        e.planes[0].estado = EstadoPlan::Activo;
        assert_eq!(e.intento_de(0), Intento::Salir);
        e.planes[0].prioridad = 21;
        assert!(matches!(e.intento_de(0), Intento::Mover(_)));
    }
    #[test]
    fn puerta_local_cierre_compite_con_cruce_sin_aplastar() {
        let mut e = Encuentro::fijo_matar(
            &mundo(2, 1),
            &[actor(0)],
            actor(1),
            &[],
            &mut Dado(0),
            RecetaDePrueba::Prueba(MapaPrueba::Palacio),
        )
        .unwrap();
        // Lo que se prueba es la puerta: el grupo va directo al objetivo, sin
        // buscar un puesto de emboscada.
        e.planes[0].tipo = TipoPlan::Asaltar;
        e.fichas[0].posicion = Posicion { x: 10, y: 8, z: 1 };
        e.fichas[1].posicion = Posicion { x: 12, y: 8, z: 1 };
        e.espacios_descubiertos.insert(IdEspacio(1));
        e.cambiar_puerta(IdElementoLocal(0), EstadoPuerta::Abierta, 0)
            .unwrap();
        e.recordar_terreno();
        e.solicitar_puerta(e.fichas[1].id, IdElementoLocal(0), EstadoPuerta::Cerrada)
            .unwrap();
        e.avanzar(&mut Dado(0)).unwrap();
        assert_eq!(e.fichas[0].posicion.x, 11);
        assert!(matches!(
            e.elementos[0].clase,
            ClaseElemento::PuertaManual {
                estado: EstadoPuerta::Abierta,
                ..
            }
        ));
        assert!(!e.sucesos.iter().any(|s| matches!(
            s,
            Suceso::PuertaCambiada {
                estado: EstadoPuerta::Cerrada,
                ..
            }
        )));
    }

    #[test]
    fn puerta_local_abrir_y_cerrar_no_se_encadenan_en_un_pulso() {
        let mut e = Encuentro::fijo_matar(
            &mundo(2, 1),
            &[actor(0)],
            actor(1),
            &[],
            &mut Dado(0),
            RecetaDePrueba::Prueba(MapaPrueba::Palacio),
        )
        .unwrap();
        e.fichas[0].posicion = Posicion { x: 10, y: 8, z: 1 };
        e.fichas[1].posicion = Posicion { x: 12, y: 8, z: 1 };
        e.solicitar_puerta(e.fichas[0].id, IdElementoLocal(0), EstadoPuerta::Abierta)
            .unwrap();
        e.solicitar_puerta(e.fichas[1].id, IdElementoLocal(0), EstadoPuerta::Cerrada)
            .unwrap();
        e.avanzar(&mut Dado(0)).unwrap();
        assert!(matches!(
            e.elementos[0].clase,
            ClaseElemento::PuertaManual {
                estado: EstadoPuerta::Abierta,
                ..
            }
        ));
        assert_eq!(
            e.sucesos
                .iter()
                .filter(|s| matches!(s, Suceso::PuertaCambiada { .. }))
                .count(),
            1
        );
        // Junto al blanco, el guardia los descubre: dejan decidir al plan.
        if let Some(o) = &e.oportunidad {
            e.elegir(o.por_defecto()).unwrap();
        }
        e.solicitar_puerta(e.fichas[0].id, IdElementoLocal(0), EstadoPuerta::Cerrada)
            .unwrap();
        e.solicitar_puerta(e.fichas[1].id, IdElementoLocal(0), EstadoPuerta::Cerrada)
            .unwrap();
        e.avanzar(&mut Dado(0)).unwrap();
        assert_eq!(
            e.sucesos
                .iter()
                .filter(|s| matches!(
                    s,
                    Suceso::PuertaCambiada {
                        estado: EstadoPuerta::Cerrada,
                        ..
                    }
                ))
                .count(),
            1
        );
    }

    #[test]
    fn puerta_local_rechaza_cierre_ocupado_y_persiste_abierta() {
        let mut e = Encuentro::fijo_matar(
            &mundo(2, 1),
            &[actor(0)],
            actor(1),
            &[],
            &mut Dado(0),
            RecetaDePrueba::Prueba(MapaPrueba::Palacio),
        )
        .unwrap();
        e.fichas[0].posicion = Posicion { x: 10, y: 8, z: 1 };
        e.cambiar_puerta(IdElementoLocal(0), EstadoPuerta::Abierta, 0)
            .unwrap();
        e.fichas[1].posicion = Posicion { x: 11, y: 8, z: 1 };
        assert!(
            e.cambiar_puerta(IdElementoLocal(0), EstadoPuerta::Cerrada, 0)
                .is_err()
        );
        assert!(matches!(
            e.elementos[0].clase,
            ClaseElemento::PuertaManual {
                estado: EstadoPuerta::Abierta,
                ..
            }
        ));
    }
    #[test]
    fn generacion_local_palacio_separa_los_tres_salones() {
        let e = Encuentro::fijo_matar(
            &mundo(2, 1),
            &[actor(0)],
            actor(1),
            &[],
            &mut Dado(0),
            RecetaDePrueba::Prueba(MapaPrueba::Palacio),
        )
        .unwrap();
        assert_eq!(
            e.espacio_en(Posicion { x: 2, y: 8, z: 1 }),
            Some(IdEspacio(0))
        );
        assert_eq!(
            e.espacio_en(Posicion { x: 17, y: 8, z: 1 }),
            Some(IdEspacio(1))
        );
        assert_eq!(
            e.espacio_en(Posicion { x: 27, y: 8, z: 1 }),
            Some(IdEspacio(2))
        );
        assert!(
            e.contexto
                .conexiones
                .iter()
                .any(|c| c.desde == IdEspacio(1) && c.hasta == IdEspacio(2))
        );
    }

    #[test]
    fn generacion_local_exteriores_sin_muro_perimetral() {
        for escenario in [RecetaDePrueba::Prueba(MapaPrueba::CAMPAMENTO)] {
            let e = Encuentro::fijo_matar(
                &mundo(2, 1),
                &[actor(0)],
                actor(1),
                &[],
                &mut Dado(0),
                escenario,
            )
            .unwrap();
            for y in 0..e.alto {
                for x in 0..e.ancho {
                    if x == 0 || y == 0 || x == e.ancho - 1 || y == e.alto - 1 {
                        assert_ne!(
                            e.terreno(Posicion { x, y, z: 1 }),
                            Some(Celda::Muro),
                            "{escenario:?} {x},{y}"
                        );
                    }
                }
            }
            assert!(
                e.vecinos_caminables(Posicion { x: 0, y: 0, z: 1 })
                    .iter()
                    .all(|p| p.x < e.ancho && p.y < e.alto)
            );
            if escenario == RecetaDePrueba::Prueba(MapaPrueba::CAMPAMENTO) {
                assert!(!e.suelo(Posicion { x: 20, y: 0, z: 1 }));
                assert!(!e.suelo(Posicion {
                    x: 20,
                    y: e.alto - 1,
                    z: 1
                }));
            }
        }
    }
    #[test]
    fn generacion_local_todos_los_perfiles_respetan_limites() {
        for escenario in [
            RecetaDePrueba::Prueba(MapaPrueba::Recinto),
            RecetaDePrueba::Prueba(MapaPrueba::CAMPAMENTO),
            RecetaDePrueba::Prueba(MapaPrueba::Palacio),
            RecetaDePrueba::Prueba(MapaPrueba::DosAlturas),
        ] {
            let e = Encuentro::fijo_matar(
                &mundo(2, 1),
                &[actor(0)],
                actor(1),
                &[],
                &mut Dado(0),
                escenario,
            )
            .unwrap();
            assert!(e.ancho <= MAX_ANCHO && e.alto <= MAX_PROFUNDIDAD && e.altura <= MAX_ALTURA);
            assert_eq!(e.celdas.len(), usize::from(e.ancho * e.alto * e.altura));
            assert!(e.fichas.iter().all(|f| e.suelo(f.posicion)));
        }
    }
}
