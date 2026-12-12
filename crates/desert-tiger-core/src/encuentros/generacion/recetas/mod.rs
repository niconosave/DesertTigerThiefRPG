//! Una receta por terreno y por asentamiento. Las recetas viejas (`legado`)
//! quedan solo para las pruebas, hasta el plan 066.
pub(crate) mod bosque;
pub(crate) mod calles;
pub(crate) mod campamento;
pub(crate) mod costa;
pub(crate) mod descampado;
pub(crate) mod fondo;
pub(crate) mod ladera;
pub(crate) mod legado;
pub(crate) mod palacio;
pub(crate) mod pantano;
pub(crate) mod ribera;

use super::super::*;
use super::plano::Plano;
use super::tipo::{Ambiente, Asentamiento, Terreno, TipoEscenario};
pub use legado::RecetaLegado;

/// La receta que dibuja un tipo de escenario.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Receta {
    /// Las recetas viejas: solo las usan las pruebas, hasta el plan 066.
    #[cfg_attr(not(test), allow(dead_code))]
    Legado(RecetaLegado),
    Descampado,
    Calles,
    Palacio,
    Ladera,
    Bosque,
    Costa,
    Ribera,
    Pantano,
    /// Un campamento sobre ese terreno.
    Campamento(Terreno),
}

impl Receta {
    /// Tabla de 4.5 del contrato 15: cada terreno tiene su receta, y el
    /// campamento va sobre cualquiera salvo las calles.
    pub(crate) fn de(tipo: TipoEscenario) -> Self {
        match (tipo.terreno, tipo.asentamiento) {
            (Terreno::Calles, Asentamiento::Palacio) => Self::Palacio,
            (Terreno::Calles, _) => Self::Calles,
            (terreno, Asentamiento::Campamento) => Self::Campamento(terreno),
            (Terreno::Ladera, _) => Self::Ladera,
            (Terreno::Bosque, _) => Self::Bosque,
            (Terreno::Costa, _) => Self::Costa,
            (Terreno::Ribera, _) => Self::Ribera,
            (Terreno::Pantano, _) => Self::Pantano,
            (Terreno::Descampado, _) => Self::Descampado,
        }
    }

    pub(crate) fn construir(
        self,
        ambiente: &BTreeSet<Ambiente>,
        azar: &mut dyn FuenteAzar,
    ) -> Result<Plano, ErrorEncuentro> {
        match self {
            Self::Legado(receta) => legado::construir_legado(receta, azar),
            Self::Descampado => descampado::construir(ambiente, azar),
            Self::Calles => calles::construir(ambiente, azar),
            Self::Palacio => palacio::construir(ambiente, azar),
            Self::Ladera => ladera::construir(ambiente, azar),
            Self::Bosque => bosque::construir(ambiente, azar),
            Self::Costa => costa::construir(ambiente, azar),
            Self::Ribera => ribera::construir(ambiente, azar),
            Self::Pantano => pantano::construir(ambiente, azar),
            Self::Campamento(terreno) => campamento::construir(terreno, ambiente, azar),
        }
    }
}
