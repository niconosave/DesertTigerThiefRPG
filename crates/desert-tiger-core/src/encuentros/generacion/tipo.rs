//! El tipo de escenario: terreno, asentamiento y ambientación, deducidos del
//! mundo (contrato 15, 4.2; diseño, 3.2).
use super::super::*;
use super::mision::{self, SituacionMision};
use super::vocabulario;
use crate::{IdLugar, TipoRelacion};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum Terreno {
    Calles,
    Bosque,
    Ladera,
    Costa,
    Pantano,
    Ribera,
    Descampado,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum Asentamiento {
    Ninguno,
    Palacio,
    Campamento,
    GranPuerto,
    Fuerte,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct TipoEscenario {
    pub terreno: Terreno,
    pub asentamiento: Asentamiento,
}

impl TipoEscenario {
    /// Número fijo por combinación, escrito a mano para que reordenar los
    /// `enum` no cambie las semillas.
    pub fn codigo(self) -> u64 {
        let terreno = match self.terreno {
            Terreno::Calles => 1,
            Terreno::Bosque => 2,
            Terreno::Ladera => 3,
            Terreno::Costa => 4,
            Terreno::Descampado => 5,
            Terreno::Pantano => 6,
            Terreno::Ribera => 7,
        };
        let asentamiento = match self.asentamiento {
            Asentamiento::Ninguno => 0,
            Asentamiento::Palacio => 1,
            Asentamiento::Campamento => 2,
            Asentamiento::GranPuerto => 3,
            Asentamiento::Fuerte => 4,
        };
        terreno * 16 + asentamiento
    }
}

/// Rasgos del lugar que no deciden el tipo, pero sí el aspecto.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum Ambiente {
    Arido,
    Rocoso,
    Sombreado,
    RiscoEstrecho,
    Puerto,
    /// Tiene un muelle de planchas (sin `Puerto`, el amarre es este).
    Muelle,
    Mercado,
    /// Agua que se puede vadear: el vado de la ribera, más franjas en el pantano.
    AguasSomeras,
    Caudaloso,
    Fertil,
    /// Un río: lo usa el bosque, porque la ribera ya lo es.
    Fluvial,
    /// Da al mar: el amarre de un asentamiento es de mar.
    Costero,
    /// Una ciudad grande: tiene barrio ordenado y puerto.
    Ciudad,
    /// Bien defendido: el fuerte es más grande.
    Fortificado,
}

fn tiene(mundo: &Mundo, lugar: IdLugar, claves: &[&str]) -> bool {
    mundo
        .lugar(lugar)
        .is_some_and(|l| l.caracteristicas().any(|c| claves.contains(&c.como_str())))
}

/// Si el lugar es civilizado (contrato 21, §3.1).
pub(crate) fn civilizado(mundo: &Mundo, lugar: IdLugar) -> bool {
    tiene(mundo, lugar, &[vocabulario::CIVILIZADO])
}

pub(crate) fn deducir_terreno(mundo: &Mundo, lugar: IdLugar) -> Terreno {
    vocabulario::TERRENOS
        .iter()
        .find(|(claves, _)| tiene(mundo, lugar, claves))
        .map_or(Terreno::Descampado, |(_, terreno)| *terreno)
}

/// Lo que miran las reglas de asentamiento.
struct Hechos {
    terreno: Terreno,
    /// El responsable `Gobierna` el lugar.
    gobierna: bool,
    /// Algún actor del lugar es de la gente del responsable.
    gente_propia: bool,
    /// El lugar tiene una fortaleza.
    fortaleza: bool,
    /// El lugar tiene un gran puerto.
    gran_puerto: bool,
    /// El responsable trabaja en el puerto: gente del mar o del puerto.
    del_puerto: bool,
}

/// Una regla: si los hechos la cumplen, el lugar tiene ese asentamiento.
type ReglaAsentamiento = (fn(&Hechos) -> bool, Asentamiento);

/// Reglas de asentamiento, en orden: gana la primera que se cumple.
const ASENTAMIENTOS: &[ReglaAsentamiento] = &[
    (
        |h| h.fortaleza && (h.gobierna || h.gente_propia),
        Asentamiento::Fuerte,
    ),
    (
        |h| h.gobierna && h.terreno == Terreno::Calles,
        Asentamiento::Palacio,
    ),
    (
        |h| h.gran_puerto && h.del_puerto && h.terreno == Terreno::Calles,
        Asentamiento::GranPuerto,
    ),
    (
        |h| h.gente_propia && h.terreno != Terreno::Calles,
        Asentamiento::Campamento,
    ),
];

/// Relaciones que hacen de alguien gente propia del responsable.
const GENTE_PROPIA: &[TipoRelacion] = &[TipoRelacion::Sirviente, TipoRelacion::GuardiaDe];

pub fn deducir_tipo(mundo: &Mundo, situacion: &SituacionMision) -> TipoEscenario {
    let lugar = situacion.lugar;
    let terreno = deducir_terreno(mundo, lugar);
    let responsable = mision::responsable(mundo, situacion);
    let oficio = |claves: &[&str]| {
        responsable
            .and_then(|r| mundo.actor(r))
            .is_some_and(|a| a.caracteristicas().any(|c| claves.contains(&c.como_str())))
    };
    let hechos = Hechos {
        terreno,
        fortaleza: tiene(mundo, lugar, &[vocabulario::FORTALEZA]),
        gran_puerto: tiene(mundo, lugar, &[vocabulario::GRAN_PUERTO]),
        del_puerto: oficio(vocabulario::GENTE_DEL_MAR) || oficio(vocabulario::OFICIOS_DEL_PUERTO),
        gobierna: responsable.is_some_and(|r| {
            mision::relaciones(mundo, ExtremoRelacion::Actor(r), TipoRelacion::Gobierna).any(
                |rel| {
                    rel.origen() == ExtremoRelacion::Actor(r)
                        && rel.destino() == ExtremoRelacion::Lugar(lugar)
                },
            )
        }),
        gente_propia: responsable.is_some_and(|r| {
            GENTE_PROPIA.iter().any(|tipo| {
                mision::relaciones(mundo, ExtremoRelacion::Actor(r), *tipo).any(|rel| {
                    rel.destino() == ExtremoRelacion::Actor(r)
                        && matches!(rel.origen(), ExtremoRelacion::Actor(a)
                            if a != r && mundo.ubicacion_actor(a) == Some(lugar))
                })
            })
        }),
    };
    let asentamiento = ASENTAMIENTOS
        .iter()
        .find(|(regla, _)| regla(&hechos))
        .map_or(Asentamiento::Ninguno, |(_, a)| *a);
    TipoEscenario {
        terreno,
        asentamiento,
    }
}

pub fn ambientacion(mundo: &Mundo, lugar: IdLugar) -> BTreeSet<Ambiente> {
    vocabulario::AMBIENTES
        .iter()
        .filter(|(claves, _)| tiene(mundo, lugar, claves))
        .map(|(_, ambiente)| *ambiente)
        .collect()
}
