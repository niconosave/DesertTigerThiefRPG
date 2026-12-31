//! Encuentro local efímero. Cada pulso elige intenciones desde una sola instantánea.
mod adornos;
mod amenaza;
pub use adornos::{Adorno, Porte};
mod conocimiento;
mod direccion;
use direccion::{combate, comportamientos, lectura, planes, postura, seguimiento, temple};
mod diagnostico;
pub use diagnostico::DiagRival;
mod memoria_vigilancia;
use lectura::LecturaRivales;
pub use lectura::{Lectura, Observado};
mod elementos;
mod equipo;
pub use equipo::{
    Arma, ArmaDistancia, Armadura, Casco, ClasePersonaje, ClasesDeParticipantes, ClasesPersonaje,
    Cobertura, EntradasEspeciales, Equipo, Escudo, FormaDeGolpe, IdClasePersonaje, Medio, Pieza,
    PiezaEquipo, TipoPersonalidad,
};
mod error;
mod espacio;
pub use error::ErrorEncuentro;
mod generacion;
pub mod preparacion;
mod pulso;
pub(crate) mod reglas;
use pulso::ResultadoGolpes;
#[cfg(test)]
use reglas::mover::{movimientos_permitidos, repartir_destinos};
mod mundo;
pub use generacion::Batalla;
pub use generacion::{
    Ambiente, Asentamiento, EscenarioForzado, Franja, HORA_DE_LLEGADA, Mision, SituacionMision,
    Terreno, TipoEscenario, ambientacion, claves_de_caracteristicas, deducir_tipo,
    escenarios_de_desarrollo, misiones_posibles, responsable,
};
pub use generacion::{
    CombateDePrueba, Inicio as InicioDePrueba, combates_de_prueba, combates_extra_de_prueba,
};
#[cfg(test)]
pub(crate) use generacion::{MapaPrueba, RecetaDePrueba};
mod notas;
mod peligro;
mod puertas;
pub use puertas::{RechazoPuerta, ResultadoPuerta};
mod resultado;
mod traza;
mod ubicacion;
mod vigilancia;
pub use combate::{DesenlaceComportamiento, EtapaCarga, MotivoComportamiento};
pub use comportamientos::{ClaseAccion, Papel, TipoComportamiento};
pub use conocimiento::AdondeLleva;
pub use elementos::{AparienciaLocal, EnvolventeLocal};
pub use notas::{CaminoDeInfiltracion, IdCamino, IdPaso, Ojos, ParaQue, PasoTactico, Vigilancia};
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
/// El tipo de una cerradura: da su nombre y qué tan difícil es de forzar
/// (contrato 20, §5.4). Por ahora hay uno solo; los demás, y lo que sabe el
/// ladrón para enfrentarlos, quedan para después.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TipoCerradura {
    DeGuardas,
}
impl TipoCerradura {
    pub fn nombre(self) -> &'static str {
        match self {
            TipoCerradura::DeGuardas => "cerradura de guardas",
        }
    }
    /// Con el dado de 20, sale si da esto o más.
    pub(crate) fn umbral(self) -> usize {
        match self {
            TipoCerradura::DeGuardas => 11,
        }
    }
}
/// La cerradura de una puerta. Los del lugar tienen la llave: solo frena al
/// grupo.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Cerradura {
    pub tipo: TipoCerradura,
    pub echada: bool,
}
/// Derribar una puerta: sale si el dado de 20, con los bonos, da esto o más
/// (contrato 20, §5.4).
pub(crate) const UMBRAL_DERRIBAR: usize = 17;
/// Derribar una puerta reforzada cuesta más (puertas de calle, §3.3).
pub(crate) const UMBRAL_DERRIBAR_REFORZADA: usize = 19;

impl Ficha {
    /// Le quedan intentos para abrir una puerta con llave: forzarla, si es
    /// cerrajero, o derribarla. Sin ellos, como quien falló trepando, sus
    /// rutas no pasan por ahí.
    pub(crate) fn abre_con_llave(&self) -> bool {
        (self.cerrajero && self.fallos_forzando < MAX_FALLOS) || self.fallos_derribando < MAX_FALLOS
    }
    /// Si puede trepar con lo que lleva (contrato 17, §6.6): no con un arma
    /// de guerra (la lanza o el arco largo) ni con el escudo grande, porque
    /// hacen falta las dos manos.
    pub(crate) fn trepa_con_su_equipo(&self) -> bool {
        let e = &self.equipo;
        !e.armas().any(|a| a == Arma::Lanza)
            && e.distancia != Some(ArmaDistancia::ArcoLargo)
            && e.escudo != Some(Escudo::Grande)
    }
    /// Cuánto le cuesta de más trepar y saltar por su armadura (contrato 17,
    /// §6.6).
    pub(crate) fn penalidad_acrobacia(&self) -> i16 {
        use preparacion::NivelArmadura;
        match NivelArmadura::de(self.equipo.armadura) {
            NivelArmadura::Ninguna => 0,
            NivelArmadura::Ligera => PENALIDAD_ARMADURA_LIGERA,
            NivelArmadura::Pesada => PENALIDAD_ARMADURA_PESADA,
        }
    }
}
/// Lo que cuesta cada cosa en el tablero, con el nombre que tiene en las
/// pruebas de los eventos: tiene que ser lo mismo en los dos lados.
pub fn dificultades_del_tablero() -> [(&'static str, i64); 8] {
    let salto = |n| i64::from(reglas::dificultad_salto(n));
    [
        ("derribar una puerta", UMBRAL_DERRIBAR as i64),
        (
            "derribar una puerta reforzada",
            UMBRAL_DERRIBAR_REFORZADA as i64,
        ),
        (
            "forzar una cerradura",
            TipoCerradura::DeGuardas.umbral() as i64,
        ),
        ("trepar", i64::from(reglas::DIFICULTAD_TREPAR)),
        ("dar un salto corto", salto(2)),
        ("dar un salto", salto(3)),
        ("dar un salto largo", salto(4)),
        ("dar un salto muy largo", salto(5)),
    ]
}
/// Qué puerta es, para cerrarla con llave mientras la gente duerme (diseño
/// de las puertas de calle, §3.1). Se ven igual.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TipoPuerta {
    /// Entre dos lugares de adentro.
    #[default]
    Adentro,
    /// Da de afuera hacia adentro: la de una casa a la calle.
    Calle,
    /// La de la muralla de un fuerte: cuesta más derribarla.
    Reforzada,
}
/// Lo que suma ser fuerte, y lo que suma llevar una maza, al derribar.
pub(crate) const BONO_DERRIBAR: usize = 4;
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ClaseElemento {
    PuertaManual {
        conexion: IdConexion,
        tipo: TipoPuerta,
        estado: EstadoPuerta,
        /// Sin cerradura, o forzada, es una puerta como cualquiera.
        cerradura: Option<Cerradura>,
        /// La derribaron: queda abierta para siempre.
        derribada: bool,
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
    /// Los espacios del asentamiento: adonde se viene (contrato 20, §4.1
    /// bis).
    pub recinto: BTreeSet<IdEspacio>,
    /// Las calles por donde se llega al recinto.
    pub calles_principales: BTreeSet<IdEspacio>,
    /// Los caminos de infiltración que anotó la receta.
    pub caminos: Vec<CaminoDeInfiltracion>,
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
/// Cuánto suman como mucho a la defensa los compañeros de al lado.
pub(in crate::encuentros) const BONO_JUNTOS_MAXIMO: usize = 2;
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
    /// Hacerse fuertes en un lugar fácil de defender y pelear con los que
    /// vengan.
    Resistir,
    /// Ir derecho por lo que vinieron a buscar (el botín o el cautivo),
    /// peleando solo con quien se interponga.
    PorElObjetivo,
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
    /// Los planes que entran por un camino de infiltración (contrato 20,
    /// §11.10).
    pub fn usa_caminos(self) -> bool {
        matches!(self, TipoPlan::Infiltrarse | TipoPlan::Emboscar)
    }
    /// Si el plan es del grupo del jugador.
    pub fn del_grupo(self) -> bool {
        matches!(
            self,
            Self::Infiltrarse
                | Self::Emboscar
                | Self::Asaltar
                | Self::Resistir
                | Self::PorElObjetivo
                | Self::Salir
                | Self::Retirada
        )
    }
    /// Si el plan del grupo va abiertamente, sin esconderse (ver
    /// `planes/abiertos.rs`).
    pub fn abierto(self) -> bool {
        matches!(self, Self::Asaltar | Self::Resistir | Self::PorElObjetivo)
    }
    /// Si el plan del grupo busca no ser visto mientras nadie dio la alarma.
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
    /// Lugar al que el plan lleva al grupo a esperar sin ser visto: el
    /// mirador de la emboscada o el lugar para cargar.
    pub puesto: Option<Posicion>,
    /// El arrime antes de cargar (diseño de la carga, 4.12): lo elegido se
    /// conserva y pasa al plan siguiente, de escondido a la vista.
    pub arrime: Option<Arrime>,
    /// «Por el objetivo»: quién va y quién quedó detenido en el camino (ver
    /// `planes/por_el_objetivo.rs`).
    pub ida: Ida,
    /// Lo que el jugador decidió dentro del plan; muere con él.
    pub consignas: Vec<Consigna>,
    /// Cuánto se acercó el grupo a la meta del plan, si es sigiloso.
    pub avance: Avance,
    /// Oportunidades que el jugador ya respondió en este plan.
    pub respondidas: BTreeSet<Situacion>,
    /// Infiltrándose: el camino de infiltración elegido, quién abre su
    /// puerta con llave y los que ya se descartaron (contrato 20, §11.10).
    pub ingreso: Ingreso,
}
/// El camino por el que el plan entra al recinto. Se elige una vez y no se
/// cambia en el camino: si no sale, se descarta y se elige otro.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Ingreso {
    pub elegido: Option<IdCamino>,
    /// Quien fuerza o derriba la puerta con llave del elegido.
    pub abre: Option<IdFicha>,
    pub descartados: BTreeSet<IdCamino>,
}
/// El arrime de un bando antes de cargar: contra quién, quién guía, dónde
/// queda el líder (el borde de la carrera) y la casilla de cada uno.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Arrime {
    pub blanco: IdFicha,
    pub lider: IdFicha,
    pub destino: Posicion,
    pub casillas: BTreeMap<IdFicha, Posicion>,
    pub escondido: bool,
}
/// «Por el objetivo»: el elegido no se cambia en el camino; el que detuvieron
/// vuelve a poder ir cuando ya no tiene a nadie pegado.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Ida {
    pub elegido: Option<IdFicha>,
    pub detenido: Option<IdFicha>,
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
    /// Vigías que alguna vez vigilan el camino más corto a la meta: de
    /// ellos sale el plazo de espera.
    pub bloquean: Vec<IdFicha>,
    /// Pulsos seguidos en que el grupo no lee a ningún rival viniendo ni
    /// peleando (lo usa Resistir para dejar de esperarlos).
    pub sin_venir: u16,
    /// Veces que el jugador eligió esperar ante la inactividad sin que
    /// después cambiara nada (planes abiertos): con una, ya no se ofrece esperar.
    pub esperas: u16,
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
    /// Resistiendo, el rival se quebró: ya no hay de quién defenderse.
    RivalQuebrado,
    /// Resistiendo, nadie vino a buscarlos.
    NadieViene,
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
    /// Emboscando: acercarse todos sin ser vistos hasta el objetivo y
    /// atacarlo al llegar.
    Escabullirse,
    /// Al formar línea y cargar (emboscando, o infiltrándose sin paso
    /// oculto): la línea se arrima sin ser vista al enemigo más cercano y,
    /// ya cerca, carga.
    Arrimarse,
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
    /// La puerta con llave resistió todos los intentos de `ficha`, y hay
    /// otro camino sin pasar por ella (puertas de calle, §9).
    PuertaResiste {
        puerta: IdElementoLocal,
        ficha: IdFicha,
    },
    /// `ficha` agotó sus intentos de trepar (o de saltar, con `salto`), y
    /// hay otro camino sin trepadas ni saltos (puertas de calle, §10).
    NoLograTrepar { ficha: IdFicha, salto: bool },
}
impl Situacion {
    /// Si puede volver a ofrecerse en el mismo plan después de respondida.
    pub fn repetible(&self) -> bool {
        matches!(
            self,
            Self::Inactividad
                | Self::SinAvance
                | Self::EvacuacionIncompleta { .. }
                | Self::PuertaResiste { .. }
                | Self::NoLograTrepar { .. }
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
    /// Volver a intentar con la puerta que resistió.
    SeguirIntentando,
    /// Dejar la puerta y buscar otro camino.
    OtroCamino,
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
            Opcion::OtroCamino,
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

/// Fallos seguidos que una ficha admite en cada acrobacia: al llegar a este
/// tope ya no la intenta, hasta que logre moverse sin fallar (contrato 17).
pub const MAX_FALLOS: u8 = 3;
/// Lo que suma la armadura a la dificultad de trepar y saltar (contrato 17,
/// §6.6): la coraza un poco, la malla y las escamas bastante más.
pub const PENALIDAD_ARMADURA_LIGERA: i16 = 2;
pub const PENALIDAD_ARMADURA_PESADA: i16 = 5;

/// Un color de la personalidad (contrato 24, §2).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Color {
    Blanco,
    Azul,
    Negro,
    Rojo,
    Verde,
}

impl Color {
    pub const TODOS: [Color; 5] = [
        Color::Blanco,
        Color::Azul,
        Color::Negro,
        Color::Rojo,
        Color::Verde,
    ];
    fn bit(self) -> u8 {
        1 << self as u8
    }
}

/// Los colores de la personalidad de alguien: los de todas sus
/// personalidades juntas (contrato 24, §2.2).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct Personalidad(u8);

impl Personalidad {
    pub fn de(colores: &[Color]) -> Self {
        Self(colores.iter().fold(0, |b, c| b | c.bit()))
    }
    pub fn tiene(self, color: Color) -> bool {
        self.0 & color.bit() != 0
    }
    pub fn vacia(self) -> bool {
        self.0 == 0
    }
    /// Si comparte algún color con la otra.
    pub fn se_cruza(self, otra: Self) -> bool {
        self.0 & otra.0 != 0
    }
    /// Si tiene todos los colores de la otra.
    pub fn contiene(self, otra: Self) -> bool {
        self.0 & otra.0 == otra.0
    }
    pub fn junto(self, otra: Self) -> Self {
        Self(self.0 | otra.0)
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
    /// Cayó sobre una casilla ocupada sin hueco para empujar: está en el piso
    /// sin ocupar su casilla (contrato 17). No es una herida.
    pub derribado: bool,
    /// Chequeos de trepada tirados y fallados seguidos. Al llegar a
    /// `MAX_FALLOS`, esta ficha ya no trepa; vuelve a cero al moverse sin
    /// fallar (contrato 17).
    pub fallos_trepando: u8,
    /// Chequeos de salto tirados y fallados seguidos, con su propia cuenta
    /// separada de la trepada (contrato 17 §6.5).
    pub fallos_saltando: u8,
    /// Sabe forzar cerraduras (característica «cerrajero», contrato 20).
    pub cerrajero: bool,
    /// Característica «fuerte»: suma al derribar una puerta (contrato 20).
    pub fuerte: bool,
    /// Intentos de forzar una cerradura fallados seguidos, con su tope
    /// `MAX_FALLOS`, como al trepar (contrato 20).
    pub fallos_forzando: u8,
    /// Golpes a una puerta fallados seguidos, con el mismo tope.
    pub fallos_derribando: u8,
    /// Su personalidad, para la preparación antes del combate (contrato 21,
    /// §12).
    pub personalidad: Personalidad,
    /// Característica «explorador»: suma al espiar (contrato 21, §3.1).
    pub explorador: bool,
    /// Lo que lleva en este encuentro (contrato 18, §3).
    pub equipo: Equipo,
    /// Su clase de personaje; sin clase, quien no pelea.
    pub clase_personaje: Option<IdClasePersonaje>,
}
impl Ficha {
    /// Azul o negro: quiere saber dónde se mete antes de entrar (contrato
    /// 24, §2.4).
    pub fn quiere_saber_antes(&self) -> bool {
        self.personalidad.tiene(Color::Azul) || self.personalidad.tiene(Color::Negro)
    }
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
        !self.cautivo
            && !self.derribado
            && self.golpes < 2
            && !self.salio
            && self.transportado_por.is_none()
    }
    /// Sigue en el encuentro a los fines del cierre, aunque este pulso no
    /// pueda actuar por estar derribado (contrato 17): todavía se levanta.
    pub fn sigue_en_pie(&self) -> bool {
        !self.muerto() && !self.salio && !self.cautivo && (self.puede_actuar() || self.derribado)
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
/// Qué hizo un golpe (contrato 18, §7). Sin la persona ni el escudo, falla.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResultadoGolpe {
    Fallo,
    /// Le llegó a la persona: la hiera o no.
    Acierto,
    EscudoDanado,
    EscudoRoto,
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
    /// Forzó la cerradura: la puerta se abre (contrato 20, §5.4).
    CerraduraForzada {
        ficha: IdFicha,
        elemento: IdElementoLocal,
    },
    /// La cerradura no cedió.
    CerraduraResiste {
        ficha: IdFicha,
        elemento: IdElementoLocal,
    },
    /// Golpeó la puerta, y si la derribó. Cada golpe se oye hasta el alcance
    /// del grito.
    GolpeAPuerta {
        ficha: IdFicha,
        elemento: IdElementoLocal,
        derribada: bool,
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
    /// Subió un nivel pegado a la pared (contrato 17).
    Trepa {
        ficha: IdFicha,
        desde: Posicion,
        hasta: Posicion,
    },
    /// Saltó sobre un hueco y aterrizó en el destino elegido (contrato 17).
    Salto {
        ficha: IdFicha,
        desde: Posicion,
        hasta: Posicion,
    },
    /// Entró, avanzó o salió nadando por la superficie del agua.
    Nado {
        ficha: IdFicha,
        desde: Posicion,
        hasta: Posicion,
    },
    /// Pasó por una ventana (contrato 20, §5.2).
    Ventana {
        ficha: IdFicha,
        desde: Posicion,
        hasta: Posicion,
    },
    /// El salto quedó corto junto a una pared y quedó agarrado de ella, sin
    /// caer: ocupa esa casilla apoyada (contrato 17 §6.5).
    Agarrado {
        ficha: IdFicha,
        en: Posicion,
    },
    /// Cayó al fallar una trepada (o al quedar incapacitado en la pared).
    /// `dano` dice si la altura le aplicó un golpe común.
    Caida {
        ficha: IdFicha,
        desde: Posicion,
        hasta: Posicion,
        dano: bool,
    },
    /// La caída no encontró hueco para empujar a quien estaba debajo: quedó
    /// en el piso sin ocupar su casilla hasta levantarse (contrato 17).
    Derribado {
        ficha: IdFicha,
        en: Posicion,
    },
    Golpe {
        atacante: IdFicha,
        blanco: IdFicha,
        reaccion: bool,
        forma: FormaDeGolpe,
        resultado: ResultadoGolpe,
    },
    /// Una pieza le salvó una herida (contrato 18, §4.2).
    Salvado {
        ficha: IdFicha,
        por: IdFicha,
        pieza: Pieza,
        /// De qué se salvó: un golpe o un tiro.
        medio: Medio,
    },
    /// Un tiro que no acertó al blanco hirió a un compañero del que tiró,
    /// pegado al blanco (contrato 23, §6.3). Lo sigue su `Herida`.
    Desvio {
        tirador: IdFicha,
        blanco: IdFicha,
        companero: IdFicha,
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
    /// Una carga se lanza: los que corren salen todos juntos. `valor`: lo
    /// que rinde la carga simulada al lanzarse.
    Acometida {
        aliado: bool,
        participantes: Vec<IdFicha>,
        valor: Option<i64>,
        /// Sale al encuentro de una carrera del rival que ya empezó.
        contracarga: bool,
    },
    /// El choque de una carga, al cerrar su último pulso: quienes quedaron
    /// en contacto con un rival de la carrera (diseño de la carga, 4.13).
    ChoqueDeCarga {
        fichas: Vec<IdFicha>,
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
    /// Un guardia que no sabía del grupo quiere pisar la casilla de un
    /// intruso y choca con él: lo descubre.
    Choque {
        guardia: IdFicha,
        intruso: IdFicha,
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
            // Dañar el escudo también es progreso.
            Self::Golpe { resultado, .. } => *resultado != ResultadoGolpe::Fallo,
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
            | Self::Eleccion { .. }
            | Self::Caida { .. }
            | Self::Agarrado { .. }
            | Self::Derribado { .. } => false,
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
    interacciones_puerta: BTreeMap<IdFicha, (IdPlan, IdElementoLocal, EstadoPuerta)>,
    puertas_inicio: BTreeMap<IdElementoLocal, EstadoPuerta>,
    /// Datos derivados (contrato 16, 4.1.6): no son parte de la identidad.
    derivados: Derivados,
    pub fichas: Vec<Ficha>,
    /// Las clases de personaje del contenido (contrato 18, §3.1).
    clases: std::sync::Arc<ClasesPersonaje>,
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
    /// Alguien del grupo conoce las entradas especiales del lugar. Se
    /// calcula al generar (contrato 21, §3.4).
    conoce_especiales: bool,
    /// El lugar es civilizado; si no, es del campo (contrato 21, §3.1).
    pub civilizado: bool,
    /// Los vigías con razón para desconfiar del grupo por quién es: dan la
    /// alarma al verlo en cualquier casilla (contrato 15, 4.16.2).
    desconfian: BTreeSet<IdFicha>,
    pub entrada: Posicion,
    pub pulso: u64,
    pub descubierta: bool,
    espacios_descubiertos: BTreeSet<IdEspacio>,
    /// Los descubiertos que solo contó el espía: el grupo todavía no los vio
    /// (contrato 21, §4).
    espacios_de_oidas: BTreeSet<IdEspacio>,
    /// Las entradas especiales que el espía adelantó con su chequeo.
    caminos_adelantados: BTreeSet<IdCamino>,
    /// El camino que eligió el jugador para ir escondido.
    camino_preferido: Option<IdCamino>,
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
    pub desenlace: Option<Desenlace>,
    pub capturas: BTreeMap<IdFicha, IdFicha>,
    pub resultado: Option<ResultadoEncuentro>,
    /// Sucesos de las decisiones del jugador entre pulsos: se registran al
    /// empezar el pulso siguiente.
    sucesos_pendientes: Vec<Suceso>,
    abandonados_confirmados: BTreeSet<IdFicha>,
    /// Caídos por los que el jugador eligió volver: no se pregunta otra vez
    /// por ellos (diseño de la evacuación, 3).
    vuelven_por: BTreeSet<IdFicha>,
    evacuados: BTreeMap<IdFicha, IdFicha>,
    prioridad: Vec<usize>,
    sin_progreso: u8,
    pub bloqueado: bool,
    /// Opción de desarrollo: los golpes no hieren al grupo (un acierto solo
    /// lo hace ceder). Para probar escenarios sin perder cada pelea.
    pub invulnerables: bool,
    /// Una batalla de un evento: se gana al vencer, sin salir. Dice cuántas de
    /// las primeras fichas son del grupo del jugador; las demás de su lado son
    /// aliados.
    pub batalla: Option<usize>,
    /// Enfrente no toman prisioneros: los que caen, si se pierde, mueren.
    pub a_muerte: bool,
    /// Marca de cierre: todos los defensores huyeron.
    pub rival_disperso: bool,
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
    /// Lo que cada guardia que el grupo vio vigila alguna vez en su rutina:
    /// lo de afuera está a salvo.
    vigilancia_por_vigia: Vec<(IdFicha, std::sync::Arc<BTreeSet<Posicion>>)>,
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
    /// Diagnóstico temporal (PLAN-2026-090, 6.1): quienes quisieron moverse
    /// este pulso y quedaron tapados por una casilla ocupada, y si fue por un
    /// compañero. No entra en la huella.
    tapados: Vec<(IdFicha, bool)>,
    /// Estado de la dirección (PLAN-2026-090, 6.2b).
    direccion: direccion::Direccion,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Intento {
    Esperar,
    Mover(Posicion),
    /// Un nivel pegado a la pared (contrato 17). El chequeo se resuelve en la
    /// fase de movimiento, no al proponer.
    Trepar(Posicion),
    /// Un salto sobre un hueco al destino elegido (contrato 17 §6.5). El
    /// chequeo único se resuelve en la fase de movimiento; si falla, el
    /// destino real lo fija el margen.
    Saltar(Posicion),
    /// Entrar, cruzar o salir de agua profunda; no consume chequeo.
    Nadar(Posicion),
    /// Pasar por una ventana; no consume chequeo (contrato 20, §5.2).
    Ventana(Posicion),
    /// Forzar la cerradura de una puerta: solo un cerrajero (contrato 20).
    Forzar(IdElementoLocal),
    /// Golpear una puerta con la llave echada para derribarla.
    Derribar(IdElementoLocal),
    /// A quién y cómo (contrato 18, §4.1).
    Atacar(usize, FormaDeGolpe),
    /// Tirarle a alguien con el arma a distancia (contrato 23, §6).
    Tirar(usize, FormaDeGolpe),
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

fn distancia(a: Posicion, b: Posicion) -> u16 {
    a.x.abs_diff(b.x).max(a.y.abs_diff(b.y))
}
/// Fichas detenidas, fichas que cedieron y casillas reservadas por los ceses.
type GolpesResueltos = (BTreeSet<usize>, BTreeSet<usize>, BTreeSet<Posicion>);
impl Encuentro {
    /// Las clases de personaje del contenido (contrato 18, §3.1).
    pub fn clases(&self) -> &std::sync::Arc<ClasesPersonaje> {
        &self.clases
    }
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
            self.sucesos, self.desenlace, self.direccion.oportunidad
        );
        for f in &self.fichas {
            let _ = write!(h, "{:?}", self.direccion.direcciones.get(&f.id));
        }
        let todos: BTreeMap<_, _> = self
            .direccion
            .terminadas
            .recientes()
            .map(|b| (&b.id, b))
            .chain(self.direccion.comportamientos.iter())
            .collect();
        let _ = write!(h, "{:?}", todos);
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
        // Lo que está pegado a alguien del grupo se ve, aunque sea otro
        // espacio: el guardia en el escalón de arriba.
        if self
            .fichas
            .iter()
            .any(|m| m.aliado && m.puede_actuar() && self.contacto(m.posicion, f.posicion))
        {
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
        // Al empezar y en cada pulso: los caminos que conoce el grupo
        // cambian con lo que descubre, no solo cuando descubre algo nuevo.
        self.recordar_caminos();
        // Lo que está pegado a alguien del grupo también se ve, aunque sea
        // de un espacio todavía sin descubrir (la puerta del umbral).
        let presentes: Vec<Posicion> = self
            .fichas
            .iter()
            .filter(|a| a.aliado && a.puede_actuar())
            .map(|a| a.posicion)
            .collect();
        for e in &self.elementos {
            let pegado = || {
                presentes
                    .iter()
                    .any(|&p| distancia(p, e.posicion) <= 1 && self.contacto(p, e.posicion))
            };
            if self
                .espacio_en(e.posicion)
                .is_some_and(|id| observables.contains(&id))
                || pegado()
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
    /// Quien conoce un camino de infiltración sabe por dónde pasa: recuerda
    /// sus casillas y las de al lado, la pared que se trepa incluida, aunque
    /// sean de un espacio que no descubrió (contrato 20, §4.3).
    pub(super) fn recordar_caminos(&mut self) {
        if self.memoria_terreno.len() != self.celdas.len() {
            self.memoria_terreno.resize(self.celdas.len(), None);
        }
        let dims = self.indice_mundo().dims;
        let casillas: BTreeSet<Posicion> = self
            .caminos_conocidos()
            .flat_map(|c| c.casillas.iter().copied())
            .collect();
        for q in casillas {
            for dz in -1i32..=1 {
                for dy in -1i32..=1 {
                    for dx in -1i32..=1 {
                        let v = Posicion {
                            x: (i32::from(q.x) + dx).max(0) as u16,
                            y: (i32::from(q.y) + dy).max(0) as u16,
                            z: (i32::from(q.z) + dz).max(0) as u16,
                        };
                        let Some(c) = dims.casilla(v) else {
                            continue;
                        };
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
                || f.fuerte != tiene("fuerte")
                || f.cerrajero != tiene("cerrajero")
                || f.defensa != if tiene("agil") { 2 } else { 0 }
                // Un evento no le cambia la clase en medio del encuentro
                // (contrato 18, §3.3).
                || candidato.clases.de_actor(a.caracteristicas()).ok() != f.clase_personaje
            {
                return Err("el evento desincroniza el actor y su ficha".into());
            }
        }
        if let Some(b) = &mut candidato.botin
            && !b.fuera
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
            || !self.direccion.decision_evacuacion.is_empty()
            || self.direccion.oportunidad.is_some()
        {
            return Err(ErrorEncuentro::EstadoIncompatible {
                operacion: "avanzar un encuentro terminado o pendiente de decisión",
            });
        }
        let mut candidato = self.clone();
        candidato.direccion.transiciones_direccion = 0;
        match candidato.resolver(azar) {
            Err(ErrorEncuentro::PresupuestoDireccionAgotado) => {
                // Toda decisión parcial se descarta antes de acciones, azar y tiempo.
                self.sucesos.clear();
                self.bloqueado = true;
                self.direccion.transiciones_direccion = self.direccion.limite_direccion;
                for p in self
                    .direccion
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
    /// El bono de `j` por pelear juntos, contra un golpe de `i`: uno por cada
    /// compañero que tiene al lado, hasta `BONO_JUNTOS_MAXIMO`. Cuenta quien
    /// está en pie, pelea, no carga a nadie y sabe del atacante.
    pub(super) fn bono_por_companeros(&self, fichas: &[Ficha], j: usize, i: usize) -> i16 {
        fichas
            .iter()
            .filter(|k| {
                k.id != fichas[j].id
                    && k.aliado == fichas[j].aliado
                    && k.pelea()
                    && !fichas.iter().any(|c| c.transportado_por == Some(k.id))
                    && self.contacto(k.posicion, fichas[j].posicion)
                    && self.ubicado(k.id, fichas[i].id)
            })
            .take(BONO_JUNTOS_MAXIMO)
            .count() as i16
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
        e.direccion.limite_direccion = 1;
        let fichas = e.fichas.clone();
        let mut azar = Cuenta(0);
        e.avanzar(&mut azar).unwrap();
        assert_eq!(azar.0, 0);
        assert_eq!(e.pulso, 0);
        assert_eq!(e.fichas, fichas);
        assert!(e.bloqueado && e.direccion.comportamientos.is_empty());
        assert!(
            e.direccion
                .planes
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
        e.direccion.limite_direccion = 128;
        e.reconsiderar(false);
        e.avanzar(&mut Dado(10)).unwrap();
        assert_eq!(e.pulso, 1);
        assert!(e.direccion.transiciones_direccion <= 128);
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
            e.direccion
                .planes
                .iter()
                .find(|p| p.id == IdPlan(0))
                .unwrap()
                .bloqueo,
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
            e.direccion
                .planes
                .iter()
                .find(|p| p.id == IdPlan(0))
                .unwrap()
                .bloqueo,
            Some(MotivoBloqueo::ParticipanteNoDisponible)
        );
        e.direccion
            .planes
            .iter_mut()
            .find(|p| p.id == IdPlan(0))
            .unwrap()
            .participantes
            .clear();
        e.coordinar_planes().unwrap();
        assert_eq!(
            e.direccion
                .planes
                .iter()
                .find(|p| p.id == IdPlan(0))
                .unwrap()
                .bloqueo,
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
        for p in &mut e.direccion.planes {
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
            e.direccion
                .planes
                .iter()
                .find(|p| p.tipo == TipoPlan::Defender)
                .unwrap()
                .estado,
            EstadoPlan::Cumplido
        );
        assert_eq!(
            e.direccion
                .planes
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
        assert!(e.direccion.comportamientos.is_empty());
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
            .direccion
            .planes
            .iter()
            .find(|p| p.proposito == PropositoPlan::Retirarse)
            .unwrap()
            .id;
        e.reconsiderar(false);
        assert_eq!(
            e.direccion
                .planes
                .iter()
                .find(|p| p.id == retirada)
                .unwrap()
                .estado,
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
            e.direccion
                .planes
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
        e.direccion.decision_evacuacion.push(e.fichas[0].id);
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
        e.direccion.planes.clear(); // Un plan sin progreso debe devolver el control, no girar eternamente.
        for _ in 0..8 {
            e.avanzar(&mut Dado(0)).unwrap();
        }
        assert_eq!(e.direccion.decision_evacuacion, vec![e.fichas[1].id]);
        let pulso = e.pulso;
        assert!(e.avanzar(&mut Dado(0)).is_err());
        e.responder_evacuacion(false).unwrap();
        assert_eq!(e.pulso, pulso);
        assert!(e.abandonados_confirmados.is_empty());
        e.direccion.planes.clear();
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
            if let Some(o) = &e.direccion.oportunidad {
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
        e.direccion.planes.clear();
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
            if let Some(o) = &e.direccion.oportunidad {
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
    /// La traba de la copa (plan 093, 5.1): quien lleva el tesoro espera en
    /// la salida, otro carga a un caído detrás y el jugador quedó caído
    /// adentro. Sin nadie que los persiga, tienen que sacarlos a todos; con
    /// un enemigo de cerca y el jugador caído, se van sin él (5.3).
    #[test]
    fn evacuacion_la_copa_en_la_salida_no_traba_al_resto() {
        for perseguidos in [false, true] {
            evacuacion_la_copa(perseguidos);
        }
    }
    fn evacuacion_la_copa(perseguidos: bool) {
        use crate::{ObjetoInicial, RelacionInicial, TipoRelacion};
        let mut d = datos(5, 4);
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
        let guardias: Vec<IdActor> = if perseguidos { vec![actor(4)] } else { vec![] };
        let mut e = Encuentro::fijo_robo(
            &m,
            &[actor(0), actor(1), actor(2), actor(3)],
            objeto,
            None,
            &guardias,
            &mut Dado(19),
            RecetaDePrueba::Prueba(MapaPrueba::CAMPAMENTO),
        )
        .unwrap();
        assert_eq!(e.fichas.len(), if perseguidos { 5 } else { 4 });
        let salida = e.entrada;
        let adentro = e.botin.as_ref().unwrap().posicion;
        let detras = e
            .fichas
            .iter()
            .map(|f| f.posicion)
            .find(|p| *p != salida)
            .unwrap();
        // Ashur, el jugador, caído donde estaba la copa; Nadin con la copa
        // en la salida; Rashak carga a Tamin justo detrás.
        e.fichas[0].posicion = adentro;
        e.fichas[0].golpes = 2;
        e.fichas[1].posicion = salida;
        e.fichas[2].posicion = detras;
        e.fichas[3].posicion = detras;
        e.fichas[3].golpes = 2;
        e.fichas[3].transportado_por = Some(e.fichas[2].id);
        let nadin = e.fichas[1].id;
        let botin = e.botin.as_mut().unwrap();
        botin.portador = Some(nadin);
        botin.posicion = salida;
        e.descubierta = true;
        // Conocen todo el campamento: si no, nadie ve camino hasta Ashur.
        for k in 0..64 {
            e.espacios_descubiertos.insert(IdEspacio(k));
        }
        // El perseguidor, enterado, a pocos pasos de la salida.
        if perseguidos {
            let cerca = (4..9)
                .map(|dx| Posicion {
                    x: salida.x + dx,
                    ..salida
                })
                .find(|p| e.suelo(*p) && e.fichas.iter().all(|f| f.posicion != *p))
                .unwrap();
            e.fichas[4].posicion = cerca;
            let id = e.fichas[4].id;
            e.enterados.insert(id);
            e.direccion.alerta.extend([true, false]);
        }
        e.recordar_terreno();
        e.reconsiderar(true);
        for _ in 0..300 {
            if e.desenlace.is_some() {
                break;
            }
            e.avanzar(&mut Dado(19)).unwrap();
        }
        if perseguidos {
            assert!(e.desenlace.is_some(), "{:?}", e.direccion.oportunidad);
            assert!(!e.fichas[0].salio);
            assert!(e.abandonados_confirmados.contains(&e.fichas[0].id));
            return;
        }
        assert_eq!(
            e.desenlace,
            Some(Desenlace::Exito),
            "bloqueado {} · {:?} · {:?}",
            e.bloqueado,
            e.direccion.oportunidad,
            e.fichas[0]
        );
        assert!(e.fichas.iter().all(|f| f.salio), "{:?}", e.fichas);
        assert!(e.botin.as_ref().unwrap().fuera);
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
                if let Some(o) = &e.direccion.oportunidad {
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
    /// La ficha guarda la clase que le da el mundo; si no coincide, el
    /// evento desincroniza (contrato 18, §3.3).
    #[test]
    fn la_clase_de_la_ficha_sigue_al_actor() {
        let m = mundo(3, 2);
        let mut e =
            Encuentro::nuevo_de_prueba(&m, &[actor(0), actor(1)], actor(2), &[], &mut Dado(19))
                .unwrap();
        assert_eq!(e.fichas[0].clase_personaje, Some(e.clases().sin_clase()));
        assert!(e.aplicar_comandos(&[], &m).is_ok());
        e.fichas[0].clase_personaje = None;
        assert!(e.aplicar_comandos(&[], &m).is_err());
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
            if e.direccion.oportunidad.is_some() {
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
            e.direccion.decision_evacuacion = vec![e.fichas[1].id];
            e.bloqueado = true;
            e.ofrecer_oportunidad();
            e
        };
        let encerrado = preparar(true);
        assert_eq!(
            encerrado.direccion.oportunidad.as_ref().unwrap().opciones,
            vec![Opcion::Abandonar]
        );
        let mut libre = preparar(false);
        assert_eq!(
            libre.direccion.oportunidad.as_ref().unwrap().opciones,
            vec![Opcion::Auxiliar, Opcion::Abandonar]
        );
        libre.elegir(Opcion::Auxiliar).unwrap();
        assert!(!libre.bloqueado);
        assert!(
            libre
                .direccion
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
                .filter(|s| {
                    matches!(
                        s,
                        Suceso::Golpe {
                            resultado: ResultadoGolpe::Acierto,
                            ..
                        }
                    )
                })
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
            if e.desenlace.is_some()
                || e.direccion.oportunidad.is_some()
                || movieron == [true, true]
            {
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
            .direccion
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
            e.direccion
                .direcciones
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
        e.direccion.planes[0].estado = EstadoPlan::Cancelado;
        e.reconsiderar(true);
        e.reconsiderar(false);
        assert_eq!(
            e.direccion
                .planes
                .iter()
                .find(|p| p.id == IdPlan(0))
                .unwrap()
                .estado,
            EstadoPlan::Cancelado
        );
        e.coordinar_planes().unwrap();
        assert!(e.direccion(e.fichas[0].id).is_none());
        e.direccion.planes[0].estado = EstadoPlan::Activo;
        e.fichas[0].golpes = 2;
        e.coordinar_planes().unwrap();
        assert_eq!(
            e.direccion.planes[0].bloqueo,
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
            .direccion
            .planes
            .iter()
            .position(|p| p.tipo == TipoPlan::Retirada)
            .unwrap();
        assert_eq!(e.direccion.planes[retirada].prioridad, 20);
        assert_eq!(e.prioridad, orden);
        assert_eq!(e.direccion.planes[0].estado, EstadoPlan::Suspendido);
        e.direccion.planes[0].estado = EstadoPlan::Activo;
        assert_eq!(e.intento_de(0), Intento::Salir);
        e.direccion.planes[0].prioridad = 21;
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
        e.direccion.planes[0].tipo = TipoPlan::Asaltar;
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
    fn la_vista_llega_a_otras_alturas_pero_no_atraviesa_un_piso() {
        let e = Encuentro::fijo_matar(
            &mundo(2, 1),
            &[actor(0)],
            actor(1),
            &[],
            &mut Dado(0),
            RecetaDePrueba::Prueba(MapaPrueba::DosAlturas),
        )
        .unwrap();
        let en = |x, y, z| Posicion { x, y, z };
        // Desde el borde de la plataforma se ve la planta baja.
        assert!(e.suelo(en(13, 11, 1)));
        assert!(e.ve(en(18, 9, 4), (-1, 0), en(13, 11, 1)));
        // Desde abajo no se ve a quien está arriba, a través del piso.
        assert!(e.suelo(en(24, 8, 4)));
        assert!(!e.ve(en(22, 8, 1), (1, 0), en(24, 8, 4)));
        // A la misma altura, como siempre.
        assert!(e.ve(en(20, 8, 4), (1, 0), en(24, 8, 4)));
    }

    #[test]
    fn verlo_colgado_de_una_pared_da_la_alarma_tambien_en_la_calle() {
        let mut e = Encuentro::fijo_matar(
            &mundo(2, 1),
            &[actor(0)],
            actor(1),
            &[],
            &mut Dado(0),
            RecetaDePrueba::Prueba(MapaPrueba::DosAlturas),
        )
        .unwrap();
        let en = |x, y, z| Posicion { x, y, z };
        let calle = e.espacio_en(en(3, 5, 1)).unwrap();
        e.publicos.insert(calle);
        let guardia = e.fichas[1].clone();
        // Colgado del muro del borde, sobre la calle.
        let colgado = en(1, 5, 2);
        assert!(!e.suelo(colgado) && mundo::terreno::en_pared(&e, colgado));
        assert!(!e.alarma_en(&guardia, en(3, 5, 1)));
        assert!(!e.privada(colgado), "la pared da a la calle");
        assert!(e.alarma_en(&guardia, colgado));
    }

    #[test]
    fn puerta_con_llave_se_fuerza_o_se_derriba_y_el_golpe_se_oye_lejos() {
        let armar = || {
            let mut e = Encuentro::fijo_matar(
                &mundo(2, 1),
                &[actor(0)],
                actor(1),
                &[],
                &mut Dado(0),
                RecetaDePrueba::Prueba(MapaPrueba::Palacio),
            )
            .unwrap();
            if let ClaseElemento::PuertaManual { cerradura, .. } = &mut e.elementos[0].clase {
                *cerradura = Some(Cerradura {
                    tipo: TipoCerradura::DeGuardas,
                    echada: true,
                });
            }
            e.fichas[0].posicion = Posicion { x: 10, y: 8, z: 1 };
            e.fichas[1].posicion = Posicion { x: 18, y: 8, z: 1 };
            e.sucesos.clear();
            e
        };
        let puerta = IdElementoLocal(0);
        let abierta = |e: &Encuentro| {
            matches!(
                e.elementos[0].clase,
                ClaseElemento::PuertaManual {
                    estado: EstadoPuerta::Abierta,
                    ..
                }
            )
        };
        let mut intentos = vec![Intento::Esperar; 2];
        // El grupo no la abre como cualquier puerta.
        let mut e = armar();
        intentos[0] = Intento::Abrir(puerta);
        let antes = e.fichas.clone();
        e.abrir(0, &antes, &intentos);
        assert!(!abierta(&e));
        // Forzar: solo un cerrajero, contra la cerradura de guardas (11).
        intentos[0] = Intento::Forzar(puerta);
        e.forzar(0, &antes, &intentos, &mut Dado(10)).unwrap();
        assert!(!abierta(&e), "sin ser cerrajero no la fuerza");
        e.fichas[0].cerrajero = true;
        let antes = e.fichas.clone();
        e.forzar(0, &antes, &intentos, &mut Dado(9)).unwrap();
        assert!(!abierta(&e));
        assert_eq!(e.fichas[0].fallos_forzando, 1);
        e.forzar(0, &antes, &intentos, &mut Dado(10)).unwrap();
        assert!(abierta(&e));
        assert!(
            e.sucesos
                .iter()
                .any(|s| matches!(s, Suceso::CerraduraForzada { .. }))
        );
        // Derribar: cualquiera, contra 17, con 4 por ser fuerte.
        let mut e = armar();
        intentos[0] = Intento::Derribar(puerta);
        let antes = e.fichas.clone();
        e.derribar(0, &antes, &intentos, &mut Dado(15)).unwrap();
        assert!(!abierta(&e));
        assert_eq!(e.fichas[0].fallos_derribando, 1);
        // Cada golpe se oye hasta el alcance del grito: el guardia, a siete
        // pasos, va a mirar sin enterarse.
        e.vigilar(&mut Dado(0)).unwrap();
        assert!(
            e.sucesos
                .iter()
                .any(|s| matches!(s, Suceso::Oye { guardia, .. } if *guardia == e.fichas[1].id))
        );
        assert!(!e.enterado(e.fichas[1].id));
        e.fichas[0].fuerte = true;
        let antes = e.fichas.clone();
        e.derribar(0, &antes, &intentos, &mut Dado(12)).unwrap();
        assert!(abierta(&e));
        assert!(e.cambiar_puerta(puerta, EstadoPuerta::Cerrada, 0).is_err());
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
        if let Some(o) = &e.direccion.oportunidad {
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
