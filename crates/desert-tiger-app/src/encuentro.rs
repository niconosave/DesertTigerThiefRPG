use crate::IdActor;
pub use desert_tiger_core::encuentros::{
    Agua, Arma, ArmaDistancia, Asentamiento, Escudo, Rumbo, Terreno, TipoEscenario,
};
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
    /// Agua sobre un fondo; la profundidad sale de cuántas hay apiladas.
    Agua(Agua),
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
    /// Un guardia sin disciplina que mira a otro lado o se apartó de su
    /// puesto.
    pub distraido: bool,
    /// Estaba ahí y no pelea: un sirviente.
    pub presente: bool,
    /// Gente de la calle (contrato 15, 4.16): se ve con `g`.
    pub gente: bool,
    /// La letra de su clase de personaje, con la que se ve quien pelea en el
    /// otro bando (contrato 18, §7).
    pub letra: char,
    /// Lleva lanza: se ve al lado de la ficha.
    pub lanza: bool,
    /// El arma corta que lleva (espada, hacha o maza); se ve lista para
    /// pelear si no lleva lanza.
    pub corta: Option<Arma>,
    /// El escudo que todavía protege; roto, ya no se ve.
    pub escudo: Option<Escudo>,
    /// Tiró este pulso: con qué y hacia dónde, en pasos de -1 a 1
    /// (contrato 23, §8.1).
    pub tiro: Option<(ArmaDistancia, (i8, i8))>,
    /// Cómo lleva las armas: tranquilo, en alerta o listo para pelear.
    pub guardia: GuardiaFicha,
    /// Hacia dónde está el rival más cercano que se ve, en pasos de -1 a 1.
    pub hacia: Option<(i8, i8)>,
    /// Duerme en una cama (contrato 15, 4.17).
    pub dormido: bool,
    /// Hacia dónde mira quien vigila sin que se dibuje su cono: se ve con
    /// una flecha (contrato 15, 4.17).
    pub mira: Option<(i8, i8)>,
    /// Con qué voz se queja, gruñe o hace fuerza.
    pub voz: VozFicha,
    /// Los colores propios de quien es del grupo del jugador: su letra va
    /// en el secundario y el resto en el principal.
    pub colores: Option<crate::ColoresActor>,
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
    /// La carrera de quien contesta una carga.
    Contracarga,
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
/// Cómo se intenta abrir una puerta con la llave echada.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AccionPuerta {
    /// Con la ganzúa, quien es cerrajero.
    Ganzua,
    /// A golpes, para derribarla.
    Golpe,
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
    /// El choque de una carga (diseño de la carga, 4.13): una chispa en la
    /// casilla de cada uno que quedó en contacto, aunque nadie hiera.
    Choque {
        fichas: Vec<(usize, (u16, u16, u16))>,
    },
    /// Golpe que hiere: destello en `en` y la sangre que salta hasta
    /// `sangre` y queda en el piso.
    Herida {
        herido: usize,
        atacante: Option<usize>,
        en: (u16, u16, u16),
        sangre: (u16, u16, u16),
        gravedad: GravedadHerida,
    },
    /// `saltador` salta sobre un hueco de `desde` a `hasta` (contrato 17);
    /// `al_agua` si cae en el agua en vez de en suelo firme.
    Salto {
        saltador: usize,
        desde: (u16, u16, u16),
        hasta: (u16, u16, u16),
        al_agua: bool,
    },
    /// `trepador` sube o baja pegado a la pared, de `desde` a `hasta`.
    Trepa {
        trepador: usize,
        desde: (u16, u16, u16),
        hasta: (u16, u16, u16),
    },
    /// `nadador` entra, cruza o sale del agua: de `desde` a `hasta`.
    Nado {
        nadador: usize,
        desde: (u16, u16, u16),
        hasta: (u16, u16, u16),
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
    /// `ficha` intenta abrir la puerta con llave de `en`: la pausa antes de
    /// saber si cede. El resultado viene en el efecto siguiente
    /// (`PuertaCede`), como la pisada después del paso en silencio.
    IntentoPuerta {
        ficha: usize,
        en: (u16, u16, u16),
        accion: AccionPuerta,
    },
    /// La puerta de `en` se abrió (`abierta`) o resistió el intento de
    /// `ficha`.
    PuertaCede {
        ficha: usize,
        en: (u16, u16, u16),
        accion: AccionPuerta,
        abierta: bool,
    },
    /// `por` le da a `ficha`, en `en`, en el escudo: se lo daña o se lo
    /// rompe (contrato 18, §7).
    Escudo {
        ficha: usize,
        por: usize,
        en: (u16, u16, u16),
        roto: bool,
    },
    /// Una pieza del equipo le salva a `ficha`, en `en`, la herida que le
    /// iba a hacer `por` (contrato 18, §7).
    Salvado {
        ficha: usize,
        por: usize,
        en: (u16, u16, u16),
    },
    /// `tirador` le tira con `arma` a `blanco`: lo tirado vuela de `desde`
    /// a `hasta` (contrato 23, §8.2).
    Tiro {
        tirador: usize,
        blanco: usize,
        desde: (u16, u16, u16),
        hasta: (u16, u16, u16),
        arma: ArmaDistancia,
    },
}
impl EfectoVisible {
    /// Quien lo sufre o lo recibe y quien lo causa.
    pub fn protagonistas(&self) -> (usize, Option<usize>) {
        match self.clase {
            ClaseEfecto::Choque { ref fichas } => (fichas.first().map_or(0, |f| f.0), None),
            ClaseEfecto::Herida {
                herido, atacante, ..
            } => (herido, atacante),
            ClaseEfecto::Salto { saltador, .. } => (saltador, Some(saltador)),
            ClaseEfecto::Nado { nadador, .. } => (nadador, Some(nadador)),
            ClaseEfecto::Trepa { trepador, .. } => (trepador, Some(trepador)),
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
            ClaseEfecto::IntentoPuerta { ficha, .. } | ClaseEfecto::PuertaCede { ficha, .. } => {
                (ficha, Some(ficha))
            }
            ClaseEfecto::Escudo { ficha, por, .. } | ClaseEfecto::Salvado { ficha, por, .. } => {
                (ficha, Some(por))
            }
            ClaseEfecto::Tiro {
                tirador, blanco, ..
            } => (blanco, Some(tirador)),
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
/// Cómo lleva las armas quien pelea: la lanza parada si está tranquilo, en
/// diagonal en alerta; listo para pelear, sube el escudo y apunta la lanza.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum GuardiaFicha {
    #[default]
    Tranquilo,
    Alerta,
    Pelea,
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum PosturaFicha {
    #[default]
    Firme,
    Huye,
    /// En el piso sin ocupar su casilla hasta levantarse (contrato 17).
    Derribado,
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
/// El ritmo de un pulso: el de siempre, el de una carrera (rápido y sin
/// pausas) o el de un choque (un instante quieto y los golpes juntos).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum RitmoPulso {
    #[default]
    Normal,
    Carrera,
    Choque,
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
    /// Los adornos conocidos, con su clave del catálogo.
    pub adornos: std::collections::BTreeMap<(u16, u16, u16), &'static str>,
    pub escaleras: Vec<(u16, u16, u16)>,
    pub recuperacion: bool,
    pub objeto: Option<ObjetoEncuentro>,
    pub rescate: bool,
    pub tipo: TipoEscenario,
    /// La franja del día del ataque: «noche», «mañana»… (contrato 15, 4.17).
    pub franja: &'static str,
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
    /// Momento destacado del pulso, si lo hay.
    pub encuadre: Option<EncuadreEncuentro>,
    /// Fichas del episodio en curso: quienes actúan, su objeto y quien
    /// responde. Vacío si no hay episodio.
    pub foco_episodio: Vec<usize>,
    pub comportamientos: Vec<ComportamientoVisible>,
    /// Capa de desarrollo: llegada rival y brechas.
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
    pub ritmo: RitmoPulso,
}
