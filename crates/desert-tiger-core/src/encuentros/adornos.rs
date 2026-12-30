//! Adornos (contrato 15, 4.15): lo que decora un lugar y dice qué es. Casi
//! todos son solo dibujo; su porte dice qué tapan.

/// Qué tapa un adorno.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Porte {
    /// Se pisa y no tapa nada.
    Suelo,
    /// Tapa el paso, no la vista.
    Mueble,
    /// Tapa el paso y la vista.
    Alto,
    /// Sobre las cabezas: no tapa nada.
    Arriba,
}

macro_rules! adornos {
    ($($variante:ident => $clave:literal, $porte:ident;)*) => {
        /// La lista cerrada de adornos, con su clave en el catálogo
        /// (`adornos.ron`) y su porte.
        #[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
        pub enum Adorno {
            $($variante,)*
        }

        impl Adorno {
            pub const TODOS: &'static [Adorno] = &[$(Adorno::$variante,)*];

            pub fn clave(self) -> &'static str {
                match self {
                    $(Adorno::$variante => $clave,)*
                }
            }

            pub fn porte(self) -> Porte {
                match self {
                    $(Adorno::$variante => Porte::$porte,)*
                }
            }
        }
    };
}

adornos! {
    // Del suelo.
    Piedras => "piedras", Suelo;
    Platos => "platos", Suelo;
    Alfombra => "alfombra", Suelo;
    Estera => "estera", Suelo;
    Pasto => "pasto", Suelo;
    Flores => "flores", Suelo;
    Helecho => "helecho", Suelo;
    Red => "red", Suelo;
    Cuerda => "cuerda", Suelo;
    Caracola => "caracola", Suelo;
    // El límite de las calles empedradas (plan 075).
    CordonHorizontal => "cordon_horizontal", Suelo;
    CordonVertical => "cordon_vertical", Suelo;
    // Muebles.
    Cama => "cama", Mueble;
    Catre => "catre", Mueble;
    Mesa => "mesa", Mueble;
    Silla => "silla", Mueble;
    Banco => "banco", Mueble;
    Divan => "divan", Mueble;
    Cofre => "cofre", Mueble;
    Vasija => "vasija", Mueble;
    Anfora => "anfora", Mueble;
    Tonel => "tonel", Mueble;
    Saco => "saco", Mueble;
    Cajon => "cajon", Mueble;
    Brasero => "brasero", Mueble;
    Horno => "horno", Mueble;
    Fogata => "fogata", Mueble;
    Lena => "lena", Mueble;
    Heno => "heno", Mueble;
    Abrevadero => "abrevadero", Mueble;
    Fuente => "fuente", Mueble;
    Balanza => "balanza", Mueble;
    Maceta => "maceta", Mueble;
    Farol => "farol", Mueble;
    Madero => "madero", Mueble;
    PiedraTallada => "piedraTallada", Mueble;
    Arbusto => "arbusto", Mueble;
    Mata => "mata", Mueble;
    Cardo => "cardo", Mueble;
    Junco => "junco", Mueble;
    Cana => "cana", Mueble;
    Papiro => "papiro", Mueble;
    Tronco => "tronco", Mueble;
    // La ventana deja ver y pasar sin tirada, no caminar (contrato 20,
    // §5.2).
    Ventana => "ventana", Mueble;
    // La aspillera deja ver y tirar, pero es muy angosta para pasar
    // (contrato 20, §5.2).
    Aspillera => "aspillera", Mueble;
    // Altos.
    Estanteria => "estanteria", Alto;
    Armero => "armero", Alto;
    Palmera => "palmera", Alto;
    Acacia => "acacia", Alto;
    Frutal => "frutal", Alto;
    Mastil => "mastil", Alto;
    // De arriba.
    Tendedero => "tendedero", Arriba;
    Vela => "vela", Arriba;
    Toldo => "toldo", Arriba;
    Cartel => "cartel", Arriba;
}

impl Adorno {
    /// Si no deja pasar.
    pub fn tapa_paso(self) -> bool {
        matches!(self.porte(), Porte::Mueble | Porte::Alto)
    }
}
