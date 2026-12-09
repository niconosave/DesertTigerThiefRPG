use crate::IdActor;
use crate::contenido::CatalogoClaves;
pub use desert_tiger_core::encuentros::Escenario as EscenarioEncuentro;
use serde::Deserialize;
use std::path::Path;
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ConfigEncuentros {
    #[serde(default)]
    pub rescates: Vec<RescateConfigurado>,
    #[serde(default)]
    pub recuperaciones: Vec<RecuperacionConfigurada>,
    #[serde(default)]
    pub objetivos: Vec<ObjetivoConfigurado>,
}
#[derive(Clone, Copy, Debug, Default, Deserialize)]
pub(crate) enum EscenarioConfigurado {
    #[default]
    Automatico,
    Recinto,
    Campamento,
    Palacio,
    Ciudad,
    Bosque,
    Montana,
    Playa,
    DosAlturas,
}
impl EscenarioConfigurado {
    pub fn motor(
        self,
        mundo: &desert_tiger_core::Mundo,
    ) -> desert_tiger_core::encuentros::Escenario {
        use desert_tiger_core::encuentros::Escenario;
        match self {
            Self::Automatico => {
                let lugar = mundo.lugar(mundo.ubicacion_grupo());
                let tiene = |tag: &str| {
                    lugar.is_some_and(|l| l.caracteristicas().any(|c| c.como_str() == tag))
                };
                if tiene("civilizado") {
                    Escenario::Ciudad
                } else if tiene("boscoso") {
                    Escenario::Bosque
                } else if tiene("montanoso") {
                    Escenario::Montana
                } else if tiene("costero") {
                    Escenario::Playa
                } else {
                    Escenario::Campamento
                }
            }
            Self::Palacio => Escenario::Palacio,
            Self::Ciudad => Escenario::Ciudad,
            Self::Bosque => Escenario::Bosque,
            Self::Montana => Escenario::Montana,
            Self::Playa => Escenario::Playa,
            Self::DosAlturas => Escenario::DosAlturas,
            Self::Recinto => desert_tiger_core::encuentros::Escenario::Recinto,
            Self::Campamento => desert_tiger_core::encuentros::Escenario::Campamento,
        }
    }
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ObjetivoConfigurado {
    #[serde(default)]
    pub escenario: EscenarioConfigurado,
    pub actor: String,
    #[serde(default)]
    pub defensores: Vec<String>,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RescateConfigurado {
    pub actor: String,
    pub captor: String,
    #[serde(default)]
    pub defensores: Vec<String>,
    #[serde(default)]
    pub escenario: EscenarioConfigurado,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RecuperacionConfigurada {
    pub objeto: String,
    pub custodio: String,
    #[serde(default)]
    pub defensores: Vec<String>,
    #[serde(default)]
    pub escenario: EscenarioConfigurado,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ObjetivoObjeto {
    pub objeto: crate::IdObjeto,
    pub nombre: String,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ObjetoEncuentro {
    pub objeto: crate::IdObjeto,
    pub nombre: String,
    pub x: u16,
    pub y: u16,
    pub z: u16,
    pub recogido: bool,
    pub fuera: bool,
}
impl ConfigEncuentros {
    pub(crate) fn cargar(raiz: &Path, claves: &CatalogoClaves) -> Result<Option<Self>, String> {
        let ruta = raiz.join("encounters.ron");
        let texto = match std::fs::read_to_string(&ruta) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(format!("{}: {e}", ruta.display())),
        };
        let c: Self = ron::from_str(&texto).map_err(|e| format!("{}: {e}", ruta.display()))?;
        let mut vistos = std::collections::BTreeSet::new();
        for o in &c.objetivos {
            if !vistos.insert(&o.actor)
                || claves.actor_por_clave(&o.actor).is_none()
                || o.defensores.len() > 8
            {
                return Err("encounters.ron: objetivo inválido o repetido".into());
            }
            let mut defensa = std::collections::BTreeSet::new();
            for d in &o.defensores {
                if d == &o.actor || !defensa.insert(d) || claves.actor_por_clave(d).is_none() {
                    return Err("encounters.ron: defensor inválido o repetido".into());
                }
            }
        }
        let mut vistos = std::collections::BTreeSet::new();
        for r in &c.rescates {
            if !vistos.insert(&r.actor)
                || r.actor == r.captor
                || claves.actor_por_clave(&r.actor).is_none()
                || claves.actor_por_clave(&r.captor).is_none()
                || r.defensores.len() > 8
            {
                return Err("encounters.ron: rescate inválido".into());
            }
            let mut defensa = std::collections::BTreeSet::new();
            for d in &r.defensores {
                if d == &r.actor
                    || d == &r.captor
                    || !defensa.insert(d)
                    || claves.actor_por_clave(d).is_none()
                {
                    return Err("encounters.ron: defensor de rescate inválido".into());
                }
            }
        }
        let mut objetos = std::collections::BTreeSet::new();
        for r in &c.recuperaciones {
            if !objetos.insert(&r.objeto)
                || claves.objeto_por_clave(&r.objeto).is_none()
                || claves.actor_por_clave(&r.custodio).is_none()
                || r.defensores.len() > 8
            {
                return Err("encounters.ron: recuperación inválida".into());
            }
            let mut defensa = std::collections::BTreeSet::new();
            for d in &r.defensores {
                if d == &r.custodio || !defensa.insert(d) || claves.actor_por_clave(d).is_none() {
                    return Err("encounters.ron: defensor de tesoro inválido".into());
                }
            }
        }
        Ok(Some(c))
    }
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ObjetivoAtaque {
    pub actor: IdActor,
    pub nombre: String,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TerrenoEncuentro {
    Desconocido,
    Aire,
    Suelo,
    Muro,
    Vacio,
    PuertaAbierta,
    PuertaCerrada,
    Obstaculo,
    Indefinido,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FichaEncuentro {
    pub cautivo: bool,
    pub rescatado: bool,
    pub id: usize,
    pub impacto: Option<bool>,
    pub nombre: String,
    pub x: u16,
    pub y: u16,
    pub z: u16,
    pub aliado: bool,
    pub golpes: u8,
    pub salio: bool,
    pub transportado: bool,
    pub postura: PosturaFicha,
    /// Con qué voz se queja, gruñe o hace fuerza.
    pub voz: VozFicha,
}
/// Garganta de quien está en la ficha: la gente tigre no suena como un hombre.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum VozFicha {
    #[default]
    Humana,
    Tigre,
}
/// Peso de un encuadre: decide cuánto se detiene la presentación.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum ImportanciaEncuadre {
    Baja,
    Media,
    Alta,
    Remate,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TipoEncuadre {
    Situacion,
    Comportamiento,
    Respuesta,
    Tension,
    Desenlace,
    Duda,
    Quiebre,
    /// Un bando ve venir al rival.
    Alerta,
}
/// Rótulo breve que se dibuja junto a quienes deciden.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RotuloVisible {
    pub aliado: bool,
    pub texto: String,
    /// Casilla del actor junto al que va el rótulo.
    pub x: u16,
    pub y: u16,
    pub z: u16,
}
/// Qué intención muestra una indicación.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ClaseIndicacion {
    Ataque,
    Rescate,
    Linea,
}
/// Marca sobre el tablero de lo que un actor va a hacer.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum IndicacionVisible {
    /// Por dónde va: su casilla y las de su ruta planificada.
    Flecha {
        clase: ClaseIndicacion,
        ruta: Vec<(u16, u16, u16)>,
    },
    /// Casilla que va a ocupar o cubrir.
    Casilla {
        clase: ClaseIndicacion,
        en: (u16, u16, u16),
    },
}
/// Cuánto lo lastimó el golpe.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum GravedadHerida {
    Herida,
    Caida,
    Muerte,
}
/// Frase que explica lo que pasa, del bando de quien la protagoniza (`None`
/// si no es de ninguno en particular).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FraseVisible {
    pub aliado: Option<bool>,
    pub texto: String,
}
/// Efecto breve sobre el tablero, con la frase que lo cuenta. Cada uno tiene
/// su propio momento de foco, después del encuadre del pulso.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EfectoVisible {
    pub clase: ClaseEfecto,
    pub frase: FraseVisible,
}
/// Qué muestra un efecto. Las fichas se identifican como en
/// `FichaEncuentro::id`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ClaseEfecto {
    /// Golpe que hiere: destello en `en` y la sangre que salta hasta
    /// `sangre` y queda en el piso.
    Herida {
        herido: usize,
        atacante: Option<usize>,
        en: (u16, u16, u16),
        sangre: (u16, u16, u16),
        gravedad: GravedadHerida,
    },
    /// `empujado` cede terreno ante `por`: de `desde` a `hasta`.
    Empuje {
        empujado: usize,
        por: usize,
        desde: (u16, u16, u16),
        hasta: (u16, u16, u16),
    },
    /// `por` libera al cautivo `liberado`, que está en `en`.
    Libera {
        por: usize,
        liberado: usize,
        en: (u16, u16, u16),
    },
    /// `por`, en `en`, levanta a `caido`.
    Levanta {
        por: usize,
        caido: usize,
        en: (u16, u16, u16),
        aliado: bool,
    },
    /// El guardia `guardia`, en `en`, oye algo hacia `hacia` y va a mirar.
    Oye {
        guardia: usize,
        en: (u16, u16, u16),
        hacia: (u16, u16, u16),
    },
    /// El guardia `guardia`, en `en`, descubre a `intruso` y da la alarma.
    Alarma {
        guardia: usize,
        intruso: usize,
        en: (u16, u16, u16),
    },
    /// El guardia `guardia`, en `en`, grita: los guardias cercanos se enteran.
    Grito { guardia: usize, en: (u16, u16, u16) },
    /// `ficha`, en `en`, pasa en silencio pegada a `guardia`, que no se
    /// enteró. El resultado viene en el efecto siguiente (`Pisada`).
    Sigilo {
        ficha: usize,
        guardia: usize,
        en: (u16, u16, u16),
    },
    /// El guardia `guardia`, en `en`, oyó (`oida`) o no la pisada de `ficha`.
    Pisada {
        ficha: usize,
        guardia: usize,
        en: (u16, u16, u16),
        oida: bool,
    },
}
impl EfectoVisible {
    /// Quien lo sufre o lo recibe y quien lo causa.
    pub fn protagonistas(&self) -> (usize, Option<usize>) {
        match self.clase {
            ClaseEfecto::Herida {
                herido, atacante, ..
            } => (herido, atacante),
            ClaseEfecto::Empuje { empujado, por, .. } => (empujado, Some(por)),
            ClaseEfecto::Levanta { caido, por, .. } => (caido, Some(por)),
            ClaseEfecto::Libera { liberado, por, .. } => (liberado, Some(por)),
            ClaseEfecto::Oye { guardia, .. } => (guardia, None),
            ClaseEfecto::Alarma {
                guardia, intruso, ..
            } => (intruso, Some(guardia)),
            ClaseEfecto::Grito { guardia, .. } => (guardia, None),
            ClaseEfecto::Sigilo { ficha, guardia, .. } => (guardia, Some(ficha)),
            ClaseEfecto::Pisada { ficha, guardia, .. } => (guardia, Some(ficha)),
        }
    }
}
/// Sangre que quedó en el piso.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ManchaVisible {
    pub en: (u16, u16, u16),
    pub grande: bool,
}
/// El momento del pulso que la presentación destaca.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EncuadreEncuentro {
    pub tipo: TipoEncuadre,
    pub importancia: ImportanciaEncuadre,
    /// Identidades de las fichas en foco, como en `FichaEncuentro::id`.
    pub foco: Vec<usize>,
    /// Lo que pasa, frase por frase, cada una del bando que la protagoniza.
    pub frases: Vec<FraseVisible>,
    pub rotulos: Vec<RotuloVisible>,
    pub indicaciones: Vec<IndicacionVisible>,
}
impl EncuadreEncuentro {
    /// Las frases seguidas, como se leen.
    pub fn texto(&self) -> String {
        self.frases
            .iter()
            .map(|f| f.texto.as_str())
            .collect::<Vec<_>>()
            .join(" ")
    }
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum PosturaFicha {
    #[default]
    Firme,
    Huye,
    /// Ve rivales que todavía no ubicó: este pulso lo pasa buscándolos.
    Busca,
}
/// Comportamiento de combate de un bando y su fase, para la línea fija.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ComportamientoVisible {
    pub aliado: bool,
    pub nombre: String,
    pub fase: String,
    /// Cómo se mueve el bando, para el sonido de sus pasos.
    pub paso: PasoVisible,
}
/// Cómo se mueve un bando en su comportamiento.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd)]
pub enum PasoVisible {
    /// Sin un movimiento de conjunto que se oiga.
    #[default]
    Quieto,
    /// Se reúnen o avanzan en bloque.
    Marcha,
    /// Acometen o persiguen.
    Carrera,
}
/// Casilla de la capa de desarrollo de peligro.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CasillaPeligroVisible {
    pub x: u16,
    pub y: u16,
    pub z: u16,
    /// Pulsos que tarda el rival más rápido en poder atacarla.
    pub llegada: Option<u8>,
    pub brecha: bool,
}
/// Decisión que el plan del grupo le ofrece al jugador. El encuentro espera
/// hasta que elija.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DecisionVisible {
    pub texto: String,
    pub opciones: Vec<String>,
    /// La opción que deja al grupo seguir su propio criterio.
    pub por_defecto: usize,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VistaEncuentro {
    pub escaleras: Vec<(u16, u16, u16)>,
    pub recuperacion: bool,
    pub objeto: Option<ObjetoEncuentro>,
    pub rescate: bool,
    pub escenario: EscenarioEncuentro,
    pub id: u64,
    pub paso: u64,
    pub ancho: u16,
    pub alto: u16,
    pub altura: u16,
    pub celdas: Vec<TerrenoEncuentro>,
    pub fichas: Vec<FichaEncuentro>,
    pub texto: String,
    pub detalle: Vec<String>,
    pub ronda: u64,
    pub finalizado: bool,
    /// Decisión pendiente: el encuentro no avanza hasta responderla.
    pub decision: Option<DecisionVisible>,
    pub retirando: bool,
    /// Momento destacado del pulso; `None` fuera del perfil táctico.
    pub encuadre: Option<EncuadreEncuentro>,
    /// Fichas del episodio en curso: quienes actúan, su objeto y quien
    /// responde. Vacío si no hay episodio.
    pub foco_episodio: Vec<usize>,
    pub comportamientos: Vec<ComportamientoVisible>,
    /// Capa de desarrollo; vacía fuera del perfil táctico.
    pub peligro: Vec<CasillaPeligroVisible>,
    /// Mientras el grupo se infiltra: lo que vigilan los guardias que ve.
    pub vigiladas: Vec<(u16, u16, u16)>,
    /// Efectos de este momento del pulso.
    pub efectos: Vec<EfectoVisible>,
    /// Sangre de pulsos anteriores.
    pub manchas: Vec<ManchaVisible>,
    /// El encuadre ya se anunció en la vista anterior del mismo pulso: queda
    /// su texto, sin otra pausa.
    pub anunciado: bool,
}
