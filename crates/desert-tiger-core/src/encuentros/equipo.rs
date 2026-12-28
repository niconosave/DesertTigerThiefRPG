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
}

impl Equipo {
    /// Las armas que lleva, la principal primero.
    pub fn armas(&self) -> impl Iterator<Item = Arma> + '_ {
        self.principal.into_iter().chain(self.secundaria)
    }
    pub fn armado(&self) -> bool {
        self.principal.is_some() || self.secundaria.is_some()
    }
}

/// Cómo pega un golpe: con qué arma y si va al escudo o a la persona. La
/// elige la IA (contrato 18, §4.1); `arma` `None` es desarmado.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FormaDeGolpe {
    pub arma: Option<Arma>,
    pub al_escudo: bool,
}

impl FormaDeGolpe {
    /// Con la principal, a la persona.
    pub fn principal(equipo: &Equipo) -> Self {
        Self {
            arma: equipo.principal.or(equipo.secundaria),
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
        })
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
}

impl Lado {
    pub fn de(f: &Ficha) -> Self {
        Self {
            ataque: f.ataque,
            defensa: f.defensa,
            golpes: f.golpes,
            equipo: f.equipo,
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
}

/// Lo que la armadura suma al número para herir (diseño §5, menos 15).
pub fn proteccion(arma: Option<Arma>, armadura: Option<Armadura>) -> i16 {
    use Arma::*;
    use Armadura::*;
    match (armadura, arma) {
        (None, _) | (_, None) => 0,
        (Some(Coraza), Some(Lanza)) => 2,
        (Some(Coraza), Some(_)) => 0,
        (Some(Malla), Some(Espada)) => 5,
        (Some(Malla), Some(_)) => 0,
        (Some(GambesonMalla), Some(Espada)) => 5,
        (Some(GambesonMalla), Some(Maza)) => 2,
        (Some(GambesonMalla), Some(_)) => 0,
        (Some(GambesonEscamas), Some(Espada)) => 5,
        (Some(GambesonEscamas), Some(Maza)) => 2,
        (Some(GambesonEscamas), Some(Hacha | Lanza)) => 3,
    }
}

/// Heridas que hace un golpe que hiere: dos las armas de guerra.
pub fn heridas(arma: Option<Arma>) -> u8 {
    match arma {
        Some(Arma::Hacha | Arma::Maza | Arma::Lanza) => 2,
        Some(Arma::Espada) | None => 1,
    }
}

/// Lo que el escudo suma a la defensa: el chico solo salva.
pub fn bono_escudo(escudo: Escudo) -> i16 {
    match escudo {
        Escudo::Chico => 0,
        Escudo::Mediano => 3,
        Escudo::Grande => 4,
    }
}

/// Número para dañar el escudo y heridas que le hace (diseño §6).
pub fn dano_escudo(arma: Arma) -> (i16, u8) {
    match arma {
        Arma::Espada => (20, 1),
        Arma::Hacha => (14, 2),
        Arma::Maza => (15, 1),
        Arma::Lanza => (18, 1),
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
/// El desprevenido no tiene ninguna; el incapacitado no usa el escudo.
pub fn salvaciones(e: &Encaro) -> impl Iterator<Item = (Pieza, i16)> {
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
        .filter(|s| *s == Escudo::Chico && !e.desprevenido && !d.incapacitado())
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
        && !e.desprevenido
}

/// Lo que suma el que pega (diseño §2, §5 y §7).
fn suma_atacante(e: &Encaro) -> i16 {
    let a = e.atacante;
    let d = e.defensor;
    let mut suma = a.ataque - if a.golpes > 0 { 2 } else { 0 };
    if a.equipo.armado() && !d.equipo.armado() {
        suma += 5;
    }
    if !a.equipo.armado() {
        suma -= 5;
    }
    if d.incapacitado() {
        suma += 10;
    }
    suma
}

/// El número que tiene que sacar el d20 para acertar a la persona. Con
/// `con_escudo`, cuenta el escudo si está en juego. El 20 siempre llega y el
/// 1 nunca: eso lo aplica quien tira.
pub fn umbral_acierto(e: &Encaro, con_escudo: bool) -> i16 {
    let defensa = if e.desprevenido {
        0
    } else {
        let escudo = match e.defensor.equipo.escudo {
            Some(s) if con_escudo && escudo_en_juego(e) => bono_escudo(s),
            _ => 0,
        };
        e.defensor.defensa + escudo
    };
    10 + defensa + e.companeros - suma_atacante(e)
}

/// El número para herir a la persona con `arma`: el de acierto, más 5, más
/// la protección de su armadura.
pub fn umbral_herida(e: &Encaro, arma: Option<Arma>, con_escudo: bool) -> i16 {
    let proteccion = if e.desprevenido {
        0
    } else {
        proteccion(arma, e.defensor.equipo.armadura)
    };
    umbral_acierto(e, con_escudo) + 5 + proteccion
}

/// Una tirada que llega a `umbral`: el 20 siempre, el 1 nunca.
fn llega(dado: i16, umbral: i16) -> bool {
    dado == 20 || (dado != 1 && dado >= umbral)
}

/// Si este dado acierta a la persona; en una reacción, si la frena. No
/// cuenta el acierto justo que paran los compañeros: eso es del golpe.
pub fn acierta(e: &Encaro, con_escudo: bool, dado: i16) -> bool {
    llega(dado, umbral_acierto(e, con_escudo))
}

/// Si este dado hiere a la persona con `arma`, antes de las salvaciones.
pub fn hiere(e: &Encaro, arma: Option<Arma>, con_escudo: bool, dado: i16) -> bool {
    llega(dado, umbral_herida(e, arma, con_escudo))
}

/// Si este dado daña el escudo: el d20 solo, contra la tabla (diseño §6).
pub fn dana_escudo(arma: Arma, dado: i16) -> bool {
    dado >= dano_escudo(arma).0
}

/// Cuántas de las veinte caras cumplen `condicion`.
fn contar(condicion: impl Fn(i16) -> bool) -> u8 {
    (1..=20).filter(|&d| condicion(d)).count() as u8
}

/// Las preguntas de la IA (contrato 18, §4.1), en caras del d20. Salen de
/// las mismas tiradas que la resolución.
#[allow(dead_code)] // pregunta del contrato 18 (§4.1), sin uso todavía
pub fn caras_acierto(e: &Encaro, con_escudo: bool) -> u8 {
    contar(|d| acierta(e, con_escudo, d))
}

pub fn caras_herida(e: &Encaro, arma: Option<Arma>, con_escudo: bool) -> u8 {
    contar(|d| hiere(e, arma, con_escudo, d))
}

pub fn caras_escudo(arma: Arma) -> u8 {
    contar(|d| dana_escudo(arma, d))
}

/// Las caras que salvan en cada tirada de salvación, en orden.
pub fn caras_salvacion(e: &Encaro) -> impl Iterator<Item = u8> {
    salvaciones(e).map(|(_, n)| contar(|d| d >= n))
}

/// Golpes que hieren hasta dejarlo fuera de combate; al que ya lo está, el
/// que lo mata.
pub fn golpes_para_incapacitar(d: &Lado, arma: Option<Arma>) -> u8 {
    2u8.saturating_sub(d.golpes).max(1).div_ceil(heridas(arma))
}

/// Golpes al escudo hasta destruirlo; 0 si no hay escudo que romper.
pub fn golpes_para_romper(equipo: &Equipo, arma: Arma) -> u8 {
    match equipo.escudo {
        Some(Escudo::Mediano | Escudo::Grande) => 2u8
            .saturating_sub(equipo.heridas_escudo)
            .div_ceil(dano_escudo(arma).1),
        _ => 0,
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn lado(equipo: Equipo) -> Lado {
        Lado {
            ataque: 0,
            defensa: 0,
            golpes: 0,
            equipo,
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
                };
                assert_eq!(
                    umbral_herida(&e, Some(arma), true),
                    n,
                    "{arma:?} {armadura:?}"
                );
            }
        }
        assert_eq!(heridas(Some(Arma::Espada)), 1);
        assert_eq!(heridas(Some(Arma::Hacha)), 2);
        assert_eq!(dano_escudo(Arma::Hacha), (14, 2));
        assert_eq!(alcance(Arma::Lanza), 2);
    }

    #[test]
    fn las_preguntas_del_escudo_y_los_golpes_que_faltan() {
        // Caras para dañar el escudo (diseño §6): 20, 14, 15 y 18.
        let caras: Vec<u8> = Arma::TODAS.into_iter().map(caras_escudo).collect();
        assert_eq!(caras, [1, 7, 6, 3]);
        let mediano = Equipo {
            escudo: Some(Escudo::Mediano),
            ..Equipo::default()
        };
        assert_eq!(golpes_para_romper(&mediano, Arma::Hacha), 1);
        assert_eq!(golpes_para_romper(&mediano, Arma::Lanza), 2);
        assert_eq!(golpes_para_romper(&Equipo::default(), Arma::Lanza), 0);
        let mut sano = lado(Equipo::default());
        assert_eq!(golpes_para_incapacitar(&sano, Some(Arma::Lanza)), 1);
        assert_eq!(golpes_para_incapacitar(&sano, Some(Arma::Espada)), 2);
        sano.golpes = 1;
        assert_eq!(golpes_para_incapacitar(&sano, Some(Arma::Espada)), 1);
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
        };
        // El escudo mediano suma 3 a los dos números.
        assert_eq!(umbral_acierto(&e, true), 13);
        assert_eq!(umbral_herida(&e, Some(Arma::Espada), true), 23);
        assert_eq!(caras_herida(&e, Some(Arma::Espada), true), 1);
        assert_eq!(salvaciones(&e).count(), 1);
        // El desprevenido no recibe nada del equipo.
        e.desprevenido = true;
        assert_eq!(umbral_herida(&e, Some(Arma::Espada), true), 15);
        assert_eq!(salvaciones(&e).count(), 0);
        // El incapacitado: +10 al que pega, sin escudo, con casco.
        e.desprevenido = false;
        defensor.golpes = 2;
        e.defensor = defensor;
        assert_eq!(umbral_acierto(&e, true), 0);
        assert!(!escudo_en_juego(&e));
        assert_eq!(salvaciones(&e).count(), 1);
        // Desarmado contra armado: −5.
        e.defensor.golpes = 0;
        e.atacante.equipo = Equipo::default();
        assert_eq!(umbral_acierto(&e, false), 15);
    }
}
