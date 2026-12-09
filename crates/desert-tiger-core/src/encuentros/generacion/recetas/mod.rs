//! Una receta por terreno y por asentamiento. Hasta la etapa 5 conviven con
//! las recetas actuales (`legado`), según la tabla de 4.5 del contrato 15.
pub(crate) mod descampado;
pub(crate) mod legado;

use super::super::*;
use super::plano::Plano;
use super::tipo::{Ambiente, Asentamiento, Terreno, TipoEscenario};
pub use legado::RecetaLegado;

/// La receta que dibuja un tipo de escenario.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Receta {
    Legado(RecetaLegado),
    Descampado,
}

impl Receta {
    /// Tabla de correspondencia de la etapa 2: cada tipo usa la receta
    /// actual más parecida, salvo el descampado, que ya tiene la suya.
    pub(crate) fn de(tipo: TipoEscenario) -> Self {
        use RecetaLegado as L;
        Self::Legado(match (tipo.terreno, tipo.asentamiento) {
            (_, Asentamiento::Campamento) => L::Campamento,
            (Terreno::Calles, Asentamiento::Palacio) => L::Palacio,
            (Terreno::Calles, _) => L::Ciudad,
            (Terreno::Bosque, _) => L::Bosque,
            (Terreno::Ladera, _) => L::Montana,
            (Terreno::Costa | Terreno::Pantano | Terreno::Ribera, _) => L::Playa,
            (Terreno::Descampado, _) => return Self::Descampado,
        })
    }

    pub(crate) fn construir(
        self,
        ambiente: &BTreeSet<Ambiente>,
        azar: &mut dyn FuenteAzar,
    ) -> Result<Plano, ErrorEncuentro> {
        match self {
            Self::Legado(receta) => legado::construir_legado(receta, azar),
            Self::Descampado => descampado::construir(ambiente, azar),
        }
    }
}
