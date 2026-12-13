//! Una receta por terreno y por asentamiento. Las pruebas suman sus mapas
//! fijos (`prueba`).
pub(crate) mod bosque;
pub(crate) mod calles;
pub(crate) mod campamento;
pub(crate) mod costa;
pub(crate) mod descampado;
pub(crate) mod fondo;
pub(crate) mod ladera;
pub(crate) mod palacio;
pub(crate) mod pantano;
#[cfg(test)]
pub(crate) mod prueba;
pub(crate) mod ribera;

use super::super::*;
use super::plano::Plano;
use super::tipo::{Ambiente, Asentamiento, Terreno, TipoEscenario};
#[cfg(test)]
pub(crate) use prueba::MapaPrueba;

/// La receta que dibuja un tipo de escenario.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Receta {
    /// Un mapa fijo de las pruebas.
    #[cfg(test)]
    Prueba(MapaPrueba),
    Descampado,
    Calles,
    Palacio,
    Ladera,
    Bosque,
    Costa,
    Ribera,
    Pantano,
    /// Un campamento sobre ese terreno, defendido según su jefe.
    Campamento(Terreno, campamento::Defensa),
}

impl Receta {
    /// Tabla de 4.5 del contrato 15: cada terreno tiene su receta, y el
    /// campamento va sobre cualquiera salvo las calles, con la defensa que
    /// elige su jefe.
    pub(crate) fn de(tipo: TipoEscenario, defensa: campamento::Defensa) -> Self {
        match (tipo.terreno, tipo.asentamiento) {
            (Terreno::Calles, Asentamiento::Palacio) => Self::Palacio,
            (Terreno::Calles, _) => Self::Calles,
            (terreno, Asentamiento::Campamento) => Self::Campamento(terreno, defensa),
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
            #[cfg(test)]
            Self::Prueba(mapa) => mapa.construir(),
            Self::Descampado => descampado::construir(ambiente, azar),
            Self::Calles => calles::construir(ambiente, azar),
            Self::Palacio => palacio::construir(ambiente, azar),
            Self::Ladera => ladera::construir(ambiente, azar),
            Self::Bosque => bosque::construir(ambiente, azar),
            Self::Costa => costa::construir(ambiente, azar),
            Self::Ribera => ribera::construir(ambiente, azar),
            Self::Pantano => pantano::construir(ambiente, azar),
            Self::Campamento(terreno, defensa) => {
                campamento::construir(terreno, defensa, ambiente, azar)
            }
        }
    }

    /// El tipo que dibuja la receta, para las pruebas que la eligen
    /// directamente.
    #[cfg(test)]
    pub(crate) fn tipo(self) -> TipoEscenario {
        let (terreno, asentamiento) = match self {
            Self::Prueba(mapa) => return mapa.tipo(),
            Self::Descampado => (Terreno::Descampado, Asentamiento::Ninguno),
            Self::Calles => (Terreno::Calles, Asentamiento::Ninguno),
            Self::Palacio => (Terreno::Calles, Asentamiento::Palacio),
            Self::Ladera => (Terreno::Ladera, Asentamiento::Ninguno),
            Self::Bosque => (Terreno::Bosque, Asentamiento::Ninguno),
            Self::Costa => (Terreno::Costa, Asentamiento::Ninguno),
            Self::Ribera => (Terreno::Ribera, Asentamiento::Ninguno),
            Self::Pantano => (Terreno::Pantano, Asentamiento::Ninguno),
            Self::Campamento(terreno, _) => (terreno, Asentamiento::Campamento),
        };
        TipoEscenario {
            terreno,
            asentamiento,
        }
    }
}

#[cfg(test)]
impl From<MapaPrueba> for Receta {
    fn from(mapa: MapaPrueba) -> Self {
        Self::Prueba(mapa)
    }
}
