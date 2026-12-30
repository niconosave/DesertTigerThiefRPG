//! El equipo de combate (contrato 18): las piezas, sus tablas y la única
//! cuenta del golpe. La resolución, las preguntas de la IA y la estimación
//! de la carga salen de los umbrales de acá; nadie repite la fórmula.
//!
//! Las piezas son fijas, porque cada una tiene sus reglas; las clases de
//! personaje vienen del contenido (`clases.ron`).
use super::*;
use crate::Caracteristica;

/// Las armas (diseño §4). Todas se usan con una mano.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Arma {
    Espada,
    Hacha,
    Maza,
    Lanza,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Escudo {
    Chico,
    Mediano,
    Grande,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Casco {
    Abierto,
    Cerrado,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Armadura {
    Coraza,
    Malla,
    GambesonMalla,
    GambesonEscamas,
}

impl Arma {
    pub const TODAS: [Self; 4] = [Self::Espada, Self::Hacha, Self::Maza, Self::Lanza];
    /// La clave con que la nombra el contenido.
    pub fn clave(self) -> &'static str {
        match self {
            Self::Espada => "espada",
            Self::Hacha => "hacha",
            Self::Maza => "maza",
            Self::Lanza => "lanza",
        }
    }
}

/// Las armas a distancia (contrato 23, §3.1): cada una trae su munición.
/// Van aparte de `Arma`, que es lo que pega de cerca.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum ArmaDistancia {
    Cuchillos,
    Jabalinas,
    ArcoCorto,
    ArcoLargo,
}

impl ArmaDistancia {
    pub const TODAS: [Self; 4] = [
        Self::Cuchillos,
        Self::Jabalinas,
        Self::ArcoCorto,
        Self::ArcoLargo,
    ];
    pub fn clave(self) -> &'static str {
        match self {
            Self::Cuchillos => "cuchillosArrojadizos",
            Self::Jabalinas => "jabalinas",
            Self::ArcoCorto => "arcoCorto",
            Self::ArcoLargo => "arcoLargo",
        }
    }
    /// Hasta dónde llega, en casillas (diseño §4.2).
    pub fn alcance(self) -> u16 {
        match self {
            Self::Cuchillos => 4,
            Self::Jabalinas => 8,
            Self::ArcoCorto => 16,
            Self::ArcoLargo => 24,
        }
    }
    /// La munición entera.
    pub fn municion(self) -> u8 {
        match self {
            Self::Cuchillos | Self::Jabalinas => 3,
            Self::ArcoCorto | Self::ArcoLargo => 12,
        }
    }
    /// Los arcos: con el arco en las manos no hay escudo (diseño §4.1).
    pub fn dos_manos(self) -> bool {
        matches!(self, Self::ArcoCorto | Self::ArcoLargo)
    }
    /// El arco largo es grande, como la lanza: no va al cinturón.
    pub fn grande(self) -> bool {
        self == Self::ArcoLargo
    }
}

/// Con qué se ataca: la mano vacía, un arma de mano o un tiro.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Medio {
    Desarmado,
    Arma(Arma),
    Tiro(ArmaDistancia),
}

impl Medio {
    /// Un golpe a mano, con esta arma o sin ninguna.
    pub fn de(arma: Option<Arma>) -> Self {
        arma.map_or(Self::Desarmado, Self::Arma)
    }
    /// El arma de mano, si es un golpe con arma.
    pub fn arma(self) -> Option<Arma> {
        match self {
            Self::Arma(a) => Some(a),
            _ => None,
        }
    }
    pub fn tiro(self) -> Option<ArmaDistancia> {
        match self {
            Self::Tiro(a) => Some(a),
            _ => None,
        }
    }
    /// La clave del contenido; la mano vacía no tiene.
    pub fn clave(self) -> Option<&'static str> {
        match self {
            Self::Desarmado => None,
            Self::Arma(a) => Some(a.clave()),
            Self::Tiro(a) => Some(a.clave()),
        }
    }
}

/// Lo que cubre al blanco de un tiro (diseño §4.7).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Cobertura {
    #[default]
    Ninguna,
    Mueble,
    Aspillera,
}

impl Cobertura {
    /// Lo que suma a la defensa; no se suma al escudo, vale el mayor.
    pub fn bono(self) -> i16 {
        match self {
            Self::Ninguna => 0,
            Self::Mueble => 3,
            Self::Aspillera => 6,
        }
    }
}

impl Escudo {
    pub const TODOS: [Self; 3] = [Self::Chico, Self::Mediano, Self::Grande];
    pub fn clave(self) -> &'static str {
        match self {
            Self::Chico => "escudoChico",
            Self::Mediano => "escudoMediano",
            Self::Grande => "escudoGrande",
        }
    }
}

impl Casco {
    pub const TODOS: [Self; 2] = [Self::Abierto, Self::Cerrado];
    pub fn clave(self) -> &'static str {
        match self {
            Self::Abierto => "cascoAbierto",
            Self::Cerrado => "cascoCerrado",
        }
    }
}

impl Armadura {
    pub const TODAS: [Self; 4] = [
        Self::Coraza,
        Self::Malla,
        Self::GambesonMalla,
        Self::GambesonEscamas,
    ];
    pub fn clave(self) -> &'static str {
        match self {
            Self::Coraza => "coraza",
            Self::Malla => "malla",
            Self::GambesonMalla => "gambesonMalla",
            Self::GambesonEscamas => "gambesonEscamas",
        }
    }
}

/// Lo que lleva una ficha en el encuentro. Se asigna al armarlo y se olvida
/// al terminar.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Equipo {
    /// `None`: desarmado.
    pub principal: Option<Arma>,
    /// Nunca una lanza (se comprueba al cargar las clases).
    pub secundaria: Option<Arma>,
    pub escudo: Option<Escudo>,
    pub casco: Option<Casco>,
    pub armadura: Option<Armadura>,
    /// 0 sano, 1 dañado, 2 destruido.
    pub heridas_escudo: u8,
    /// El arma a distancia (contrato 23).
    pub distancia: Option<ArmaDistancia>,
    /// Lo que ya tiró en este encuentro: 0 es la munición entera.
    pub municion_gastada: u8,
}

impl Equipo {
    /// Las armas que lleva, la principal primero.
    pub fn armas(&self) -> impl Iterator<Item = Arma> + '_ {
        self.principal.into_iter().chain(self.secundaria)
    }
    pub fn armado(&self) -> bool {
        self.principal.is_some() || self.secundaria.is_some()
    }
    /// La munición que le queda.
    pub fn municion(&self) -> u8 {
        self.distancia
            .map_or(0, |a| a.municion().saturating_sub(self.municion_gastada))
    }
}

/// Cómo pega un golpe o un tiro: con qué y si va al escudo o a la persona.
/// La elige la IA (contrato 18, §4.1).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FormaDeGolpe {
    pub medio: Medio,
    pub al_escudo: bool,
}

impl FormaDeGolpe {
    /// Un tiro con un arma a distancia, no un golpe de mano.
    pub fn es_tiro(&self) -> bool {
        matches!(self.medio, Medio::Tiro(_))
    }
    /// Con la principal, a la persona.
    pub fn principal(equipo: &Equipo) -> Self {
        Self {
            medio: Medio::de(equipo.principal.or(equipo.secundaria)),
            al_escudo: false,
        }
    }
}

/// Índice de una clase de personaje en `ClasesPersonaje`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct IdClasePersonaje(pub u8);

/// Una pieza del equipo, de cualquier tipo: así se listan los opcionales.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PiezaEquipo {
    Arma(Arma),
    Distancia(ArmaDistancia),
    Escudo(Escudo),
    Casco(Casco),
    Armadura(Armadura),
}

/// Una clase de personaje del contenido: su clave, su equipo por defecto y
/// lo que puede llevar además (contrato 21, §6.1).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClasePersonaje {
    pub clave: Caracteristica,
    pub equipo: Equipo,
    pub opcional: Vec<PiezaEquipo>,
}

/// Qué clases conocen las entradas especiales de cada lugar (contrato 21,
/// §3.4).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct EntradasEspeciales {
    pub civilizados: Vec<IdClasePersonaje>,
    pub campo: Vec<IdClasePersonaje>,
}

/// Las clases del contenido, como las usa el encuentro (contrato 18, §3.1).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClasesPersonaje {
    clases: Vec<ClasePersonaje>,
    sin_clase: IdClasePersonaje,
    guardia: IdClasePersonaje,
    guardia_ciudad: IdClasePersonaje,
    soldado: IdClasePersonaje,
    especiales: EntradasEspeciales,
    /// Las que vigilan bien y las que tienen honor (contrato 21, §15).
    vigias: Vec<IdClasePersonaje>,
    honor: Vec<IdClasePersonaje>,
    /// Las personalidades con sus colores (contrato 24, §2.1).
    personalidades: Vec<TipoPersonalidad>,
}

/// Una personalidad del contenido: la característica y sus colores.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TipoPersonalidad {
    pub clave: Caracteristica,
    pub colores: Personalidad,
}

/// Qué clase usa cada participante sin nombre que pelea.
#[derive(Clone, Copy, Debug)]
pub struct ClasesDeParticipantes {
    pub sin_clase: IdClasePersonaje,
    pub guardia: IdClasePersonaje,
    pub guardia_ciudad: IdClasePersonaje,
    pub soldado: IdClasePersonaje,
}

impl ClasesPersonaje {
    /// Valida lo que el contenido ya revisó: que los índices existan y que
    /// la secundaria nunca sea una lanza.
    pub fn nuevas(
        clases: Vec<ClasePersonaje>,
        participantes: ClasesDeParticipantes,
        especiales: EntradasEspeciales,
    ) -> Result<Self, String> {
        let ClasesDeParticipantes {
            sin_clase,
            guardia,
            guardia_ciudad,
            soldado,
        } = participantes;
        if clases.len() > usize::from(u8::MAX) {
            return Err("demasiadas clases de personaje".into());
        }
        if [sin_clase, guardia, guardia_ciudad, soldado]
            .iter()
            .chain(especiales.civilizados.iter())
            .chain(especiales.campo.iter())
            .any(|id| usize::from(id.0) >= clases.len())
        {
            return Err("clase de personaje inexistente".into());
        }
        if let Some(c) = clases
            .iter()
            .find(|c| c.equipo.secundaria == Some(Arma::Lanza))
        {
            return Err(format!(
                "{}: la lanza no va de secundaria",
                c.clave.como_str()
            ));
        }
        Ok(Self {
            clases,
            sin_clase,
            guardia,
            guardia_ciudad,
            soldado,
            especiales,
            vigias: vec![],
            honor: vec![],
            personalidades: vec![],
        })
    }
    /// Suma las clases que vigilan bien y las que tienen honor (contrato
    /// 21, §15.2 y §15.4).
    pub fn con_vigias_y_honor(
        mut self,
        vigias: Vec<IdClasePersonaje>,
        honor: Vec<IdClasePersonaje>,
    ) -> Result<Self, String> {
        if vigias
            .iter()
            .chain(honor.iter())
            .any(|id| usize::from(id.0) >= self.clases.len())
        {
            return Err("clase de personaje inexistente".into());
        }
        self.vigias = vigias;
        self.honor = honor;
        Ok(self)
    }
    /// Suma las personalidades (contrato 24, §2.1): sin colores repetidos
    /// entre dos, y ninguna sin colores.
    pub fn con_personalidades(mut self, tipos: Vec<TipoPersonalidad>) -> Result<Self, String> {
        for (i, t) in tipos.iter().enumerate() {
            let nombre = t.clave.como_str();
            if t.colores.vacia() {
                return Err(format!("personalidad {nombre} sin colores"));
            }
            if let Some(otra) = tipos[..i]
                .iter()
                .find(|o| o.colores == t.colores || o.clave == t.clave)
            {
                return Err(format!(
                    "personalidades {} y {nombre} repetidas",
                    otra.clave.como_str()
                ));
            }
        }
        self.personalidades = tipos;
        Ok(self)
    }
    pub fn personalidades(&self) -> &[TipoPersonalidad] {
        &self.personalidades
    }
    /// Los colores de las personalidades de un actor (contrato 24, §2.2):
    /// error si dos repiten un color, o si la combinación entera tiene su
    /// propio nombre y no se usa ese.
    pub fn personalidad_de<'c>(
        &self,
        caracteristicas: impl Iterator<Item = &'c Caracteristica>,
    ) -> Result<Personalidad, String> {
        let mut colores = Personalidad::default();
        let mut cuantas = 0;
        for c in caracteristicas {
            if let Some(t) = self.personalidades.iter().find(|t| t.clave == *c) {
                if colores.se_cruza(t.colores) {
                    return Err(format!(
                        "personalidades que repiten un color: {}",
                        c.como_str()
                    ));
                }
                colores = colores.junto(t.colores);
                cuantas += 1;
            }
        }
        if cuantas > 1
            && let Some(t) = self.personalidades.iter().find(|t| t.colores == colores)
        {
            return Err(format!(
                "esas personalidades juntas son {}",
                t.clave.como_str()
            ));
        }
        Ok(colores)
    }
    /// Si la clase vigila bien.
    pub fn vigila_bien(&self, id: IdClasePersonaje) -> bool {
        self.vigias.contains(&id)
    }
    /// Si la clase tiene un honor que la lleva a mostrarse al enemigo.
    pub fn tiene_honor(&self, id: IdClasePersonaje) -> bool {
        self.honor.contains(&id)
    }
    /// Para las pruebas del núcleo: una sola clase, persona (espada y nada
    /// más), para todos. Así el golpe es el de siempre.
    #[cfg(test)]
    pub(crate) fn de_prueba() -> std::sync::Arc<Self> {
        let persona = ClasePersonaje {
            clave: Caracteristica::nueva("persona".into()).expect("clave válida"),
            equipo: Equipo {
                principal: Some(Arma::Espada),
                ..Equipo::default()
            },
            opcional: vec![],
        };
        let id = IdClasePersonaje(0);
        std::sync::Arc::new(
            Self::nuevas(
                vec![persona],
                ClasesDeParticipantes {
                    sin_clase: id,
                    guardia: id,
                    guardia_ciudad: id,
                    soldado: id,
                },
                EntradasEspeciales::default(),
            )
            .expect("clases de prueba"),
        )
    }
    pub fn clase(&self, id: IdClasePersonaje) -> Option<&ClasePersonaje> {
        self.clases.get(usize::from(id.0))
    }
    /// La clase de esta clave, si es una clase.
    pub fn por_clave(&self, clave: &str) -> Option<IdClasePersonaje> {
        self.clases
            .iter()
            .position(|c| c.clave.como_str() == clave)
            .map(|i| IdClasePersonaje(i as u8))
    }
    pub fn sin_clase(&self) -> IdClasePersonaje {
        self.sin_clase
    }
    /// Las clases que conocen las entradas especiales de un lugar
    /// civilizado o del campo.
    pub fn conocen_especiales(&self, civilizado: bool) -> &[IdClasePersonaje] {
        if civilizado {
            &self.especiales.civilizados
        } else {
            &self.especiales.campo
        }
    }
    /// Lo que una clase puede llevar además de su equipo por defecto.
    pub fn opcional(&self, id: IdClasePersonaje) -> &[PiezaEquipo] {
        self.clase(id).map_or(&[], |c| &c.opcional)
    }
    /// La clase de un participante sin nombre; `None` si no pelea.
    pub fn de_generico(&self, clase: ClaseGenerico) -> Option<IdClasePersonaje> {
        match clase {
            ClaseGenerico::Guardia => Some(self.guardia),
            ClaseGenerico::GuardiaCiudad => Some(self.guardia_ciudad),
            ClaseGenerico::Soldado => Some(self.soldado),
            ClaseGenerico::Sirviente | ClaseGenerico::Gente { .. } => None,
        }
    }
    /// La clase de un actor, por sus características: la que está acá, o la
    /// de quien no tiene otra. Dos clases son un error de contenido.
    pub fn de_actor<'c>(
        &self,
        caracteristicas: impl Iterator<Item = &'c Caracteristica>,
    ) -> Result<IdClasePersonaje, ErrorEncuentro> {
        let mut encontrada = None;
        for c in caracteristicas {
            if let Some(id) = self.por_clave(c.como_str()) {
                if encontrada.is_some_and(|e| e != id) {
                    return Err("actor con dos clases de personaje".into());
                }
                encontrada = Some(id);
            }
        }
        Ok(encontrada.unwrap_or(self.sin_clase))
    }
    pub fn equipo(&self, id: IdClasePersonaje) -> Equipo {
        self.clase(id).map(|c| c.equipo).unwrap_or_default()
    }
}

/// Un lado del golpe, sin posiciones (contrato 18, §3.1).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Lado {
    /// Sin la penalidad de herido: la cuenta la aplica.
    pub ataque: i16,
    pub defensa: i16,
    pub golpes: u8,
    pub equipo: Equipo,
    /// Tira con arco este pulso: las dos manos en el arco. Lo pone solo la
    /// resolución (contrato 23, §3.1).
    pub con_el_arco: bool,
}

impl Lado {
    pub fn de(f: &Ficha) -> Self {
        Self {
            ataque: f.ataque,
            defensa: f.defensa,
            golpes: f.golpes,
            equipo: f.equipo,
            con_el_arco: false,
        }
    }
    pub fn incapacitado(&self) -> bool {
        self.golpes >= 2
    }
}

/// Un golpe posible: quién pega, a quién y con qué ayuda de los compañeros
/// del que recibe.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Encaro {
    pub atacante: Lado,
    pub defensor: Lado,
    pub companeros: i16,
    /// El que recibe no ubicó al que pega: no recibe nada del equipo.
    pub desprevenido: bool,
    /// Lo que cubre al que recibe un tiro; en los golpes, ninguna.
    pub cobertura: Cobertura,
}

/// Lo que la armadura suma al número para herir (diseño §5, menos 15; los
/// tiros, armas a distancia §4.3).
pub fn proteccion(medio: Medio, armadura: Option<Armadura>) -> i16 {
    use ArmaDistancia::*;
    use Armadura::*;
    let Some(armadura) = armadura else {
        return 0;
    };
    match medio {
        Medio::Desarmado => 0,
        Medio::Arma(a) => proteccion_mano(a, armadura),
        // Los cuchillos, como la espada; las jabalinas, como la lanza.
        Medio::Tiro(Cuchillos) => proteccion_mano(Arma::Espada, armadura),
        Medio::Tiro(Jabalinas) => proteccion_mano(Arma::Lanza, armadura),
        Medio::Tiro(ArcoCorto) => match armadura {
            Coraza | Malla => 2,
            GambesonMalla | GambesonEscamas => 5,
        },
        Medio::Tiro(ArcoLargo) => match armadura {
            Coraza | Malla => 0,
            GambesonMalla => 2,
            GambesonEscamas => 3,
        },
    }
}

fn proteccion_mano(arma: Arma, armadura: Armadura) -> i16 {
    use Arma::*;
    use Armadura::*;
    match (armadura, arma) {
        (Coraza, Lanza) => 2,
        (Coraza, _) => 0,
        (Malla, Espada) => 5,
        (Malla, _) => 0,
        (GambesonMalla, Espada) => 5,
        (GambesonMalla, Maza) => 2,
        (GambesonMalla, _) => 0,
        (GambesonEscamas, Espada) => 5,
        (GambesonEscamas, Maza) => 2,
        (GambesonEscamas, Hacha | Lanza) => 3,
    }
}

/// Heridas que hace un golpe o un tiro que hiere: dos las armas de guerra y
/// las jabalinas.
pub fn heridas(medio: Medio) -> u8 {
    match medio {
        Medio::Arma(Arma::Hacha | Arma::Maza | Arma::Lanza) => 2,
        Medio::Tiro(ArmaDistancia::Jabalinas) => 2,
        _ => 1,
    }
}

/// Lo que el escudo suma a la defensa: el chico solo salva; el grande
/// protege más de los tiros.
pub fn bono_escudo(escudo: Escudo, medio: Medio) -> i16 {
    match escudo {
        Escudo::Chico => 0,
        Escudo::Mediano => 3,
        Escudo::Grande if matches!(medio, Medio::Tiro(_)) => 6,
        Escudo::Grande => 4,
    }
}

/// Número para dañar el escudo y heridas que le hace (diseño §6); `None`
/// si con eso no se puede ir al escudo.
pub fn dano_escudo(medio: Medio) -> Option<(i16, u8)> {
    match medio {
        Medio::Arma(Arma::Espada) => Some((20, 1)),
        Medio::Arma(Arma::Hacha) => Some((14, 2)),
        Medio::Arma(Arma::Maza) => Some((15, 1)),
        Medio::Arma(Arma::Lanza) | Medio::Tiro(ArmaDistancia::Jabalinas) => Some((18, 1)),
        Medio::Tiro(_) | Medio::Desarmado => None,
    }
}

/// Hasta dónde llega un arma: el cubo de golpe (diseño §8).
pub fn alcance(arma: Arma) -> u8 {
    match arma {
        Arma::Lanza => 2,
        _ => 1,
    }
}

/// La pieza que salvó una herida.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Pieza {
    Casco(Casco),
    Escudo(Escudo),
}

/// Las tiradas de salvación del que recibe, en orden: casco, escudo chico.
/// El desprevenido no tiene ninguna; el incapacitado no usa el escudo, ni
/// quien tiene el arco en las manos; el escudo chico no salva de un tiro.
pub fn salvaciones(e: &Encaro, medio: Medio) -> impl Iterator<Item = (Pieza, i16)> {
    let d = e.defensor;
    let casco = d.equipo.casco.filter(|_| !e.desprevenido).map(|c| {
        let n = match c {
            Casco::Abierto => 15,
            Casco::Cerrado => 11,
        };
        (Pieza::Casco(c), n)
    });
    let chico = d
        .equipo
        .escudo
        .filter(|s| {
            *s == Escudo::Chico
                && !e.desprevenido
                && !d.incapacitado()
                && !d.con_el_arco
                && !matches!(medio, Medio::Tiro(_))
        })
        .map(|s| (Pieza::Escudo(s), 15));
    casco.into_iter().chain(chico)
}

/// Si el escudo del que recibe está en juego: mediano o grande, sin
/// destruir, y el que lo lleva puede usarlo.
pub fn escudo_en_juego(e: &Encaro) -> bool {
    let d = e.defensor;
    matches!(d.equipo.escudo, Some(Escudo::Mediano | Escudo::Grande))
        && d.equipo.heridas_escudo < 2
        && !d.incapacitado()
        && !d.con_el_arco
        && !e.desprevenido
}

/// Lo que suma el que pega (diseño §2, §5 y §7).
/// Quien ataca con algo, un arma de mano o un tiro, está armado.
fn suma_atacante(e: &Encaro, medio: Medio) -> i16 {
    let a = e.atacante;
    let d = e.defensor;
    let armado = medio != Medio::Desarmado;
    let mut suma = a.ataque - if a.golpes > 0 { 2 } else { 0 };
    if armado && !d.equipo.armado() {
        suma += 5;
    }
    if !armado {
        suma -= 5;
    }
    if d.incapacitado() {
        suma += 10;
    }
    suma
}

/// El número que tiene que sacar el d20 para acertar a la persona. Con
/// `con_escudo`, cuenta el escudo si está en juego. La cobertura no se suma
/// al escudo: vale lo que más cubre, y le vale también al desprevenido,
/// porque es del lugar. El 20 siempre llega y el 1 nunca: eso lo aplica
/// quien tira.
pub fn umbral_acierto(e: &Encaro, medio: Medio, con_escudo: bool) -> i16 {
    let cubre = e.cobertura.bono();
    let defensa = if e.desprevenido {
        cubre
    } else {
        let escudo = match e.defensor.equipo.escudo {
            Some(s) if con_escudo && escudo_en_juego(e) => bono_escudo(s, medio),
            _ => 0,
        };
        e.defensor.defensa + escudo.max(cubre)
    };
    10 + defensa + e.companeros - suma_atacante(e, medio)
}

/// El número para herir a la persona con `medio`: el de acierto, más 5, más
/// la protección de su armadura.
pub fn umbral_herida(e: &Encaro, medio: Medio, con_escudo: bool) -> i16 {
    let proteccion = if e.desprevenido {
        0
    } else {
        proteccion(medio, e.defensor.equipo.armadura)
    };
    umbral_acierto(e, medio, con_escudo) + 5 + proteccion
}

/// Una tirada que llega a `umbral`: el 20 siempre, el 1 nunca.
fn llega(dado: i16, umbral: i16) -> bool {
    dado == 20 || (dado != 1 && dado >= umbral)
}

/// Si este dado acierta a la persona; en una reacción, si la frena. No
/// cuenta el acierto justo que paran los compañeros: eso es del golpe.
pub fn acierta(e: &Encaro, medio: Medio, con_escudo: bool, dado: i16) -> bool {
    llega(dado, umbral_acierto(e, medio, con_escudo))
}

/// Si este dado hiere a la persona con `medio`, antes de las salvaciones.
pub fn hiere(e: &Encaro, medio: Medio, con_escudo: bool, dado: i16) -> bool {
    llega(dado, umbral_herida(e, medio, con_escudo))
}

/// Si este dado daña el escudo: el d20 solo, contra la tabla (diseño §6).
pub fn dana_escudo(medio: Medio, dado: i16) -> bool {
    dano_escudo(medio).is_some_and(|(n, _)| dado >= n)
}

/// Cuántas de las veinte caras cumplen `condicion`.
fn contar(condicion: impl Fn(i16) -> bool) -> u8 {
    (1..=20).filter(|&d| condicion(d)).count() as u8
}

/// Las preguntas de la IA (contrato 18, §4.1), en caras del d20. Salen de
/// las mismas tiradas que la resolución.
#[allow(dead_code)] // pregunta del contrato 18 (§4.1), sin uso todavía
pub fn caras_acierto(e: &Encaro, medio: Medio, con_escudo: bool) -> u8 {
    contar(|d| acierta(e, medio, con_escudo, d))
}

pub fn caras_herida(e: &Encaro, medio: Medio, con_escudo: bool) -> u8 {
    contar(|d| hiere(e, medio, con_escudo, d))
}

pub fn caras_escudo(medio: Medio) -> u8 {
    contar(|d| dana_escudo(medio, d))
}

/// Las caras que salvan en cada tirada de salvación, en orden.
pub fn caras_salvacion(e: &Encaro, medio: Medio) -> impl Iterator<Item = u8> {
    salvaciones(e, medio).map(|(_, n)| contar(|d| d >= n))
}

/// Golpes que hieren hasta dejarlo fuera de combate; al que ya lo está, el
/// que lo mata.
pub fn golpes_para_incapacitar(d: &Lado, medio: Medio) -> u8 {
    2u8.saturating_sub(d.golpes).max(1).div_ceil(heridas(medio))
}

/// Golpes al escudo hasta destruirlo; 0 si no hay escudo que romper.
pub fn golpes_para_romper(equipo: &Equipo, medio: Medio) -> u8 {
    match (equipo.escudo, dano_escudo(medio)) {
        (Some(Escudo::Mediano | Escudo::Grande), Some((_, heridas))) => {
            2u8.saturating_sub(equipo.heridas_escudo).div_ceil(heridas)
        }
        _ => 0,
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    const ESPADA: Medio = Medio::Arma(Arma::Espada);

    fn lado(equipo: Equipo) -> Lado {
        Lado {
            ataque: 0,
            defensa: 0,
            golpes: 0,
            equipo,
            con_el_arco: false,
        }
    }
    fn con(arma: Arma) -> Equipo {
        Equipo {
            principal: Some(arma),
            ..Equipo::default()
        }
    }

    #[test]
    fn la_tabla_de_armaduras_es_la_del_diseno() {
        // Número para herir sin rasgos: 15 + protección (diseño §5).
        let tabla = [
            (None, [15, 15, 15, 15]),
            (Some(Armadura::Coraza), [15, 15, 15, 17]),
            (Some(Armadura::Malla), [20, 15, 15, 15]),
            (Some(Armadura::GambesonMalla), [20, 15, 17, 15]),
            (Some(Armadura::GambesonEscamas), [20, 18, 17, 18]),
        ];
        for (armadura, numeros) in tabla {
            for (arma, n) in Arma::TODAS.into_iter().zip(numeros) {
                let e = Encaro {
                    atacante: lado(con(arma)),
                    defensor: lado(Equipo {
                        principal: Some(Arma::Espada),
                        armadura,
                        ..Equipo::default()
                    }),
                    companeros: 0,
                    desprevenido: false,
                    cobertura: Cobertura::Ninguna,
                };
                assert_eq!(
                    umbral_herida(&e, Medio::Arma(arma), true),
                    n,
                    "{arma:?} {armadura:?}"
                );
            }
        }
        assert_eq!(heridas(Medio::Arma(Arma::Espada)), 1);
        assert_eq!(heridas(Medio::Arma(Arma::Hacha)), 2);
        assert_eq!(dano_escudo(Medio::Arma(Arma::Hacha)), Some((14, 2)));
        assert_eq!(alcance(Arma::Lanza), 2);
    }

    #[test]
    fn las_preguntas_del_escudo_y_los_golpes_que_faltan() {
        // Caras para dañar el escudo (diseño §6): 20, 14, 15 y 18.
        let caras: Vec<u8> = Arma::TODAS
            .into_iter()
            .map(|a| caras_escudo(Medio::Arma(a)))
            .collect();
        assert_eq!(caras, [1, 7, 6, 3]);
        let mediano = Equipo {
            escudo: Some(Escudo::Mediano),
            ..Equipo::default()
        };
        assert_eq!(golpes_para_romper(&mediano, Medio::Arma(Arma::Hacha)), 1);
        assert_eq!(golpes_para_romper(&mediano, Medio::Arma(Arma::Lanza)), 2);
        assert_eq!(
            golpes_para_romper(&Equipo::default(), Medio::Arma(Arma::Lanza)),
            0
        );
        let mut sano = lado(Equipo::default());
        assert_eq!(golpes_para_incapacitar(&sano, Medio::Arma(Arma::Lanza)), 1);
        assert_eq!(golpes_para_incapacitar(&sano, Medio::Arma(Arma::Espada)), 2);
        sano.golpes = 1;
        assert_eq!(golpes_para_incapacitar(&sano, Medio::Arma(Arma::Espada)), 1);
    }

    #[test]
    fn escudo_incapacitado_desprevenido_y_desarmado() {
        let mut defensor = lado(Equipo {
            principal: Some(Arma::Espada),
            escudo: Some(Escudo::Mediano),
            casco: Some(Casco::Abierto),
            armadura: Some(Armadura::Malla),
            ..Equipo::default()
        });
        let mut e = Encaro {
            atacante: lado(con(Arma::Espada)),
            defensor,
            companeros: 0,
            desprevenido: false,
            cobertura: Cobertura::Ninguna,
        };
        // El escudo mediano suma 3 a los dos números.
        assert_eq!(umbral_acierto(&e, ESPADA, true), 13);
        assert_eq!(umbral_herida(&e, ESPADA, true), 23);
        assert_eq!(caras_herida(&e, ESPADA, true), 1);
        assert_eq!(salvaciones(&e, ESPADA).count(), 1);
        // El desprevenido no recibe nada del equipo.
        e.desprevenido = true;
        assert_eq!(umbral_herida(&e, ESPADA, true), 15);
        assert_eq!(salvaciones(&e, ESPADA).count(), 0);
        // El incapacitado: +10 al que pega, sin escudo, con casco.
        e.desprevenido = false;
        defensor.golpes = 2;
        e.defensor = defensor;
        assert_eq!(umbral_acierto(&e, ESPADA, true), 0);
        assert!(!escudo_en_juego(&e));
        assert_eq!(salvaciones(&e, ESPADA).count(), 1);
        // Desarmado contra armado: −5.
        e.defensor.golpes = 0;
        e.atacante.equipo = Equipo::default();
        assert_eq!(umbral_acierto(&e, Medio::Desarmado, false), 15);
    }

    #[test]
    fn la_tabla_de_los_tiros_es_la_del_diseno() {
        // Número para herir sin rasgos (armas a distancia, §4.3), y el
        // alcance, la munición y las heridas (§4.2).
        let tabla = [
            (None, [15, 15, 15, 15]),
            (Some(Armadura::Coraza), [15, 17, 17, 15]),
            (Some(Armadura::Malla), [20, 15, 17, 15]),
            (Some(Armadura::GambesonMalla), [20, 15, 20, 17]),
            (Some(Armadura::GambesonEscamas), [20, 18, 20, 18]),
        ];
        for (armadura, numeros) in tabla {
            for (arma, n) in ArmaDistancia::TODAS.into_iter().zip(numeros) {
                let e = Encaro {
                    atacante: lado(Equipo::default()),
                    defensor: lado(Equipo {
                        principal: Some(Arma::Espada),
                        armadura,
                        ..Equipo::default()
                    }),
                    companeros: 0,
                    desprevenido: false,
                    cobertura: Cobertura::Ninguna,
                };
                assert_eq!(
                    umbral_herida(&e, Medio::Tiro(arma), true),
                    n,
                    "{arma:?} {armadura:?}"
                );
            }
        }
        let alcances: Vec<u16> = ArmaDistancia::TODAS
            .into_iter()
            .map(|a| a.alcance())
            .collect();
        assert_eq!(alcances, [4, 8, 16, 24]);
        let heridas_tiro: Vec<u8> = ArmaDistancia::TODAS
            .into_iter()
            .map(|a| heridas(Medio::Tiro(a)))
            .collect();
        assert_eq!(heridas_tiro, [1, 2, 1, 1]);
        assert_eq!(
            dano_escudo(Medio::Tiro(ArmaDistancia::Jabalinas)),
            Some((18, 1))
        );
        assert_eq!(dano_escudo(Medio::Tiro(ArmaDistancia::ArcoCorto)), None);
        let arquero = Equipo {
            distancia: Some(ArmaDistancia::ArcoCorto),
            municion_gastada: 2,
            ..Equipo::default()
        };
        assert_eq!(arquero.municion(), 10);
    }

    #[test]
    fn escudo_grande_cobertura_y_arco_en_las_manos() {
        let flecha = Medio::Tiro(ArmaDistancia::ArcoCorto);
        let mut e = Encaro {
            atacante: lado(Equipo::default()),
            defensor: lado(Equipo {
                principal: Some(Arma::Espada),
                escudo: Some(Escudo::Grande),
                ..Equipo::default()
            }),
            companeros: 0,
            desprevenido: false,
            cobertura: Cobertura::Ninguna,
        };
        // El grande: 6 contra un tiro, 4 contra un golpe.
        assert_eq!(umbral_acierto(&e, flecha, true), 16);
        assert_eq!(umbral_acierto(&e, ESPADA, true), 14);
        // La cobertura no se suma al escudo: vale el mayor.
        e.cobertura = Cobertura::Aspillera;
        assert_eq!(umbral_acierto(&e, flecha, true), 16);
        e.cobertura = Cobertura::Mueble;
        assert_eq!(umbral_acierto(&e, flecha, true), 16);
        // Con el arco en las manos, el escudo no está en juego.
        e.defensor.con_el_arco = true;
        assert!(!escudo_en_juego(&e));
        assert_eq!(umbral_acierto(&e, flecha, true), 13);
        // Al desprevenido le vale la cobertura.
        e.defensor.con_el_arco = false;
        e.desprevenido = true;
        assert_eq!(umbral_acierto(&e, flecha, true), 13);
        // El escudo chico no salva de un tiro.
        e.desprevenido = false;
        e.defensor.equipo.escudo = Some(Escudo::Chico);
        assert_eq!(salvaciones(&e, flecha).count(), 0);
        assert_eq!(salvaciones(&e, ESPADA).count(), 1);
    }
}

#[cfg(test)]
mod pruebas_personalidades {
    use super::*;

    /// Contrato 24, §2: los colores no se repiten entre personalidades ni
    /// en un actor, y una combinación con nombre usa ese nombre.
    #[test]
    fn las_personalidades_no_se_repiten() {
        let c = |k: &str| Caracteristica::nueva(k.into()).unwrap();
        let tipo = |k: &str, colores: &[Color]| TipoPersonalidad {
            clave: c(k),
            colores: Personalidad::de(colores),
        };
        let base = || (*ClasesPersonaje::de_prueba()).clone();
        assert!(
            base()
                .con_personalidades(vec![
                    tipo("cauto", &[Color::Azul, Color::Negro]),
                    tipo("otro", &[Color::Negro, Color::Azul]),
                ])
                .is_err()
        );
        let clases = base()
            .con_personalidades(vec![
                tipo("recto", &[Color::Blanco]),
                tipo("impulsivo", &[Color::Rojo]),
                tipo("valiente", &[Color::Rojo, Color::Blanco]),
                tipo("cauto", &[Color::Azul, Color::Negro]),
            ])
            .unwrap();
        let de = |claves: &[&str]| {
            let v: Vec<_> = claves.iter().map(|k| c(k)).collect();
            clases.personalidad_de(v.iter())
        };
        assert!(de(&["valiente", "recto"]).is_err());
        assert!(de(&["impulsivo", "recto"]).is_err());
        let p = de(&["impulsivo", "cauto", "fuerte"]).unwrap();
        assert!(p.tiene(Color::Rojo) && p.tiene(Color::Azul) && !p.tiene(Color::Blanco));
    }
}
