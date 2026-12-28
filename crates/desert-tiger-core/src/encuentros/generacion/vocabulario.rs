//! Las claves de contenido que el generador reconoce (contrato 15, 5.1). Es
//! el único lugar del código de generación con esas cadenas.
use super::participantes::Fortuna;
use super::tipo::{Ambiente, Terreno};

/// Las personalidades y el explorador (contrato 21, §12).
pub(super) const AGRESIVO: &str = "agresivo";
pub(super) const CAUTO: &str = "cauto";
pub(super) const ORDENADO: &str = "ordenado";
pub(super) const EXPLORADOR: &str = "explorador";

/// El lugar civilizado; sin ella, es del campo (contrato 21, §3.1).
pub(super) const CIVILIZADO: &str = "civilizado";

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
    (&["puerto"], Ambiente::Puerto),
    (&["muelle"], Ambiente::Muelle),
    (&["mercado"], Ambiente::Mercado),
    (&["vado", "aguasSomeras"], Ambiente::AguasSomeras),
    (&["caudaloso"], Ambiente::Caudaloso),
    (&["fertil"], Ambiente::Fertil),
    (&["fluvial"], Ambiente::Fluvial),
    (&["costero", "maritimo"], Ambiente::Costero),
    (&["ciudad"], Ambiente::Ciudad),
    (&["fortificado"], Ambiente::Fortificado),
];

/// Características del actor por las que un sirviente defiende a su señor
/// en vez de quedar como presente.
pub(super) const SABE_PELEAR: &[&str] = &["guerrero", "navegante"];

/// Oficios del mar: quien los tiene espera junto a los barcos.
pub(super) const GENTE_DEL_MAR: &[&str] = &["navegante", "pescador"];

/// Oficios del puerto mismo, que con los del mar llevan el combate adentro
/// del gran puerto (diseño, 3.2).
pub(super) const OFICIOS_DEL_PUERTO: &[&str] = &["aduanero", "estibador"];
/// Dentro del gran puerto, el estibador espera en la zona de carga; el
/// aduanero, como quien no tiene oficio del mar, en la aduana.
pub(super) const ESTIBADOR: &str = "estibador";

/// Característica del lugar que tiene un gran puerto.
pub(super) const GRAN_PUERTO: &str = "granPuerto";

/// Característica de un lugar con una fortaleza: quien manda ahí pelea en el fuerte.
pub(super) const FORTALEZA: &str = "fortaleza";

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
        .chain(GENTE_DEL_MAR)
        .chain(OFICIOS_DEL_PUERTO)
        .chain(TAMANOS_DE_TESORO.iter().map(|(clave, _)| clave))
        .chain([
            &DISCIPLINADO,
            &TESORO,
            &GRAN_PUERTO,
            &FORTALEZA,
            &CIVILIZADO,
        ])
        .chain([&AGRESIVO, &CAUTO, &ORDENADO, &EXPLORADOR])
        .copied()
}
