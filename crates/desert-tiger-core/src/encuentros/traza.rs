//! Traza de desarrollo del pulso: por qué decidió cada bando, qué propuso cada
//! ficha y cómo se resolvieron golpes y chequeos. No afecta las reglas; sirve
//! para registrar y analizar combates.
use super::*;

/// Resultado de imaginar un comportamiento: su motivo o la razón del descarte.
pub type Evaluacion = (TipoComportamiento, Result<MotivoComportamiento, String>);

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Traza {
    /// Un bando en un momento de decisión.
    Decision {
        aliado: bool,
        momento: String,
        vigente: Option<TipoComportamiento>,
        evaluados: Vec<Evaluacion>,
        elegido: TipoComportamiento,
        /// `true` si se inicia una instancia nueva.
        nuevo: bool,
    },
    /// Lo que propuso una ficha con su papel.
    Propuesta {
        ficha: IdFicha,
        papel: Papel,
        intento: String,
    },
    Golpe {
        atacante: IdFicha,
        blanco: IdFicha,
        dado: i16,
        margen: i16,
        /// Compañeros del blanco que también tocan al atacante.
        companeros: i16,
        reaccion: bool,
        /// El blanco no se había enterado: no se defendió.
        desprevenido: bool,
        /// Con qué pegó y si fue al escudo.
        forma: FormaDeGolpe,
        /// Lo que la armadura sumó al número para herir.
        proteccion: i16,
        /// Tiradas de salvación hechas.
        salvaciones: u8,
        /// La distancia de un tiro; en un golpe, ninguna.
        distancia: Option<u16>,
        /// Lo que cubrió al blanco de un tiro.
        cobertura: Cobertura,
        resultado: &'static str,
    },
    /// El dado de un tiro fallado contra el compañero pegado al blanco.
    Desvio {
        tirador: IdFicha,
        blanco: IdFicha,
        companero: IdFicha,
        dado: i16,
        hiere: bool,
    },
    Temple {
        ficha: IdFicha,
        hecho: String,
        umbral: i16,
        dado: i16,
        supera: bool,
    },
}

impl Encuentro {
    pub(super) fn describir_intento(&self, intento: &Intento) -> String {
        let id = |j: usize| {
            self.fichas
                .get(j)
                .map(|f| format!("{}", f.id.0))
                .unwrap_or_else(|| "?".into())
        };
        match intento {
            Intento::Esperar => "esperar".into(),
            Intento::Mover(p) => format!("mover a ({},{})", p.x, p.y),
            Intento::Trepar(p) => format!("trepar a ({},{},{})", p.x, p.y, p.z),
            Intento::Saltar(p) => format!("saltar a ({},{},{})", p.x, p.y, p.z),
            Intento::Nadar(p) => format!("nadar a ({},{},{})", p.x, p.y, p.z),
            Intento::Ventana(p) => format!("pasar por la ventana a ({},{},{})", p.x, p.y, p.z),
            Intento::Forzar(e) => format!("forzar la puerta {}", e.0),
            Intento::Derribar(e) => format!("derribar la puerta {}", e.0),
            Intento::Atacar(j, forma) => format!(
                "atacar a #{}{}",
                id(*j),
                if forma.al_escudo { " al escudo" } else { "" }
            ),
            Intento::Tirar(j, forma) => format!(
                "tirar a #{} con {}{}",
                id(*j),
                forma.medio.clave().unwrap_or("?"),
                if forma.al_escudo { " al escudo" } else { "" }
            ),
            Intento::Recoger(j) => format!("recoger a #{}", id(*j)),
            Intento::Soltar => "soltar a quien carga".into(),
            Intento::Liberar => "liberar".into(),
            Intento::TomarObjeto => "tomar el objeto".into(),
            Intento::Salir => "salir".into(),
            Intento::Abrir(e) => format!("abrir {e:?}"),
            Intento::Cerrar(e) => format!("cerrar {e:?}"),
            Intento::Huir => "huir".into(),
        }
    }
}
