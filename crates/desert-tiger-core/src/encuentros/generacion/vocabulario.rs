//! Las claves de contenido que el generador reconoce (contrato 15, 5.1). Es
//! el único lugar del código de generación con esas cadenas.
use super::participantes::Fortuna;
use super::tipo::{Ambiente, Terreno};

/// Características del lugar que deciden el terreno, en orden: gana la
/// primera fila que se cumple. El pantano va antes que la ribera porque un
/// pantano puede ser también `fluvial`.
pub(super) const TERRENOS: &[(&[&str], Terreno)] = &[
    (&["civilizado", "poblado"], Terreno::Calles),
    (&["boscoso"], Terreno::Bosque),
    (&["montanoso", "empinado", "elevado"], Terreno::Ladera),
    (&["costero", "maritimo"], Terreno::Costa),
    (&["pantanoso"], Terreno::Pantano),
    (&["fluvial", "vado"], Terreno::Ribera),
];

/// Características del lugar que deciden el aspecto.
pub(super) const AMBIENTES: &[(&[&str], Ambiente)] = &[
    (&["arido", "arenoso", "desierto"], Ambiente::Arido),
    (&["rocoso"], Ambiente::Rocoso),
    (&["sombreado"], Ambiente::Sombreado),
    (&["riscoEstrecho"], Ambiente::RiscoEstrecho),
    (&["puerto", "muelle"], Ambiente::Puerto),
    (&["mercado"], Ambiente::Mercado),
    (&["vado", "aguasSomeras"], Ambiente::AguasSomeras),
    (&["caudaloso"], Ambiente::Caudaloso),
    (&["fertil"], Ambiente::Fertil),
    (&["fluvial"], Ambiente::Fluvial),
    (&["costero", "maritimo"], Ambiente::Costero),
    (&["ciudad"], Ambiente::Ciudad),
];

/// Características del actor por las que un sirviente defiende a su señor
/// en vez de quedar como presente.
pub(super) const SABE_PELEAR: &[&str] = &["guerrero", "navegante"];

/// Característica de un objeto que se puede robar.
pub(super) const TESORO: &str = "tesoro";

/// Características de un tesoro que dicen su tamaño, de mayor a menor. Un
/// tesoro sin ninguna es `Modesta` (contrato 15, 4.14).
pub(super) const TAMANOS_DE_TESORO: &[(&str, Fortuna)] = &[
    ("enorme", Fortuna::Grande),
    ("grande", Fortuna::Regular),
    ("modesto", Fortuna::Modesta),
];

/// Característica del defensor que cumple siempre su rutina (contrato 15,
/// 4.13).
pub(crate) const DISCIPLINADO: &str = "disciplinado";

/// Todas las claves de características del vocabulario, para comprobar que
/// existen en el catálogo del contenido (invariante I6).
pub fn claves_de_caracteristicas() -> impl Iterator<Item = &'static str> {
    TERRENOS
        .iter()
        .flat_map(|(claves, _)| claves.iter())
        .chain(AMBIENTES.iter().flat_map(|(claves, _)| claves.iter()))
        .chain(SABE_PELEAR)
        .chain(TAMANOS_DE_TESORO.iter().map(|(clave, _)| clave))
        .chain([&DISCIPLINADO, &TESORO])
        .copied()
}
