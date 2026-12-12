//! Una receta por terreno y por asentamiento. Hasta la etapa 5 conviven con
//! las recetas actuales (`legado`), según la tabla de 4.5 del contrato 15.
pub(crate) mod calles;
pub(crate) mod campamento;
pub(crate) mod descampado;
pub(crate) mod ladera;
pub(crate) mod legado;
pub(crate) mod palacio;

use super::super::*;
use super::plano::Plano;
use super::tipo::{Ambiente, Asentamiento, Terreno, TipoEscenario};
pub use legado::RecetaLegado;

/// La receta que dibuja un tipo de escenario.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Receta {
    Legado(RecetaLegado),
    Descampado,
    Calles,
    Palacio,
    Ladera,
    Campamento,
}

impl Receta {
    /// Tabla de 4.5 del contrato 15: los tipos que todavía no tienen su
    /// receta usan la actual más parecida.
    pub(crate) fn de(tipo: TipoEscenario) -> Self {
        use RecetaLegado as L;
        Self::Legado(match (tipo.terreno, tipo.asentamiento) {
            (Terreno::Ladera, Asentamiento::Campamento) => return Self::Campamento,
            (_, Asentamiento::Campamento) => L::Campamento,
            (Terreno::Calles, Asentamiento::Palacio) => return Self::Palacio,
            (Terreno::Calles, _) => return Self::Calles,
            (Terreno::Bosque, _) => L::Bosque,
            (Terreno::Ladera, _) => return Self::Ladera,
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
            Self::Calles => calles::construir(ambiente, azar),
            Self::Palacio => palacio::construir(ambiente, azar),
            Self::Ladera => ladera::construir(ambiente, azar),
            Self::Campamento => campamento::construir(ambiente, azar),
        }
    }
}
