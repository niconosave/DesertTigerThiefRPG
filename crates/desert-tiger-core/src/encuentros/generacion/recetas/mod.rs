//! Una receta por terreno y por asentamiento. Las pruebas suman sus mapas
//! fijos (`prueba`).
pub(crate) mod barrio;
pub(crate) mod bosque;
pub(crate) mod calles;
pub(crate) mod campamento;
pub(crate) mod casa;
pub(crate) mod costa;
pub(crate) mod descampado;
pub(crate) mod fondo;
pub(crate) mod fuerte;
pub(crate) mod gran_puerto;
pub(crate) mod ladera;
pub(crate) mod nuevo;
pub(crate) mod orilla;
pub(crate) mod palacio;
pub(crate) mod pantano;
#[cfg(test)]
pub(crate) mod prueba;
pub(crate) mod ribera;
pub(crate) mod rio;
pub(crate) mod vacia;
pub(crate) mod viejo;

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
    /// Las calles del barrio que toca, con el blanco en la plaza o en el
    /// amarre.
    Calles(barrio::Barrio, calles::Frente),
    /// El palacio, con el barrio que toca enfrente.
    Palacio(barrio::Barrio),
    /// El gran puerto, con el blanco donde lo pone su oficio.
    GranPuerto(gran_puerto::Puesto),
    Ladera,
    Bosque,
    Costa,
    Ribera,
    Pantano,
    /// Un campamento sobre ese terreno, defendido según su jefe.
    Campamento(Terreno, campamento::Defensa),
    /// Un fuerte sobre ese terreno.
    Fuerte(Terreno),
    /// El espacio vacío de los combates de prueba; no sale en la partida.
    Vacia(vacia::Vacia),
}

impl Receta {
    /// Tabla de 4.5 del contrato 15: cada terreno tiene su receta, y el
    /// campamento va sobre cualquiera salvo las calles, con la defensa que
    /// elige su jefe.
    pub(crate) fn de(
        tipo: TipoEscenario,
        defensa: campamento::Defensa,
        barrio: barrio::Barrio,
        frente: calles::Frente,
        puesto: gran_puerto::Puesto,
    ) -> Self {
        match (tipo.terreno, tipo.asentamiento) {
            (terreno, Asentamiento::Fuerte) => Self::Fuerte(terreno),
            (Terreno::Calles, Asentamiento::Palacio) => Self::Palacio(barrio),
            (Terreno::Calles, Asentamiento::GranPuerto) => Self::GranPuerto(puesto),
            (Terreno::Calles, _) => Self::Calles(barrio, frente),
            (terreno, Asentamiento::Campamento) => Self::Campamento(terreno, defensa),
            (Terreno::Ladera, _) => Self::Ladera,
            (Terreno::Bosque, _) => Self::Bosque,
            (Terreno::Costa, _) => Self::Costa,
            (Terreno::Ribera, _) => Self::Ribera,
            (Terreno::Pantano, _) => Self::Pantano,
            (Terreno::Descampado, _) => Self::Descampado,
        }
    }

    /// El barrio de la receta, si tiene: las calles y el palacio, el suyo;
    /// el gran puerto, uno viejo (contrato 15, 4.16).
    pub(crate) fn barrio(&self) -> Option<barrio::Barrio> {
        match self {
            Self::Calles(b, _) | Self::Palacio(b) => Some(*b),
            Self::GranPuerto(_) => Some(barrio::Barrio::Viejo),
            _ => None,
        }
    }

    /// Si en sus calles hay mercado y agua: solo las calles y el palacio.
    pub(crate) fn mercado_y_agua(&self, ambiente: &BTreeSet<Ambiente>) -> (bool, bool) {
        match self {
            Self::Calles(..) | Self::Palacio(_) => (
                ambiente.contains(&Ambiente::Mercado),
                calles::Amarre::de(ambiente) != calles::Amarre::Ninguno,
            ),
            _ => (false, false),
        }
    }

    pub(crate) fn construir(
        self,
        ambiente: &BTreeSet<Ambiente>,
        azar: &mut dyn FuenteAzar,
    ) -> Result<Plano, ErrorEncuentro> {
        let mut plano = match self {
            #[cfg(test)]
            Self::Prueba(mapa) => mapa.construir(),
            Self::Descampado => descampado::construir(ambiente, azar),
            Self::Calles(barrio, frente) => calles::construir(barrio, frente, ambiente, azar),
            Self::Palacio(barrio) => palacio::construir(barrio, ambiente, azar),
            Self::GranPuerto(puesto) => gran_puerto::construir(puesto, azar),
            Self::Ladera => ladera::construir(ambiente, azar),
            Self::Bosque => bosque::construir(ambiente, azar),
            Self::Costa => costa::construir(ambiente, azar),
            Self::Ribera => ribera::construir(ambiente, azar),
            Self::Pantano => pantano::construir(ambiente, azar),
            Self::Campamento(terreno, defensa) => {
                campamento::construir(terreno, defensa, ambiente, azar)
            }
            Self::Fuerte(terreno) => fuerte::construir(terreno, ambiente, azar),
            Self::Vacia(vacia) => vacia.construir(),
        }?;
        // El recinto es información de contexto: sigue después de generar
        // (contrato 20, §4.1 bis).
        plano.contexto.recinto = plano.asentamiento.clone();
        Ok(plano)
    }

    /// El tipo que dibuja la receta, para las pruebas y el escenario forzado
    /// del menú de desarrollo, que la eligen directamente.
    pub(crate) fn tipo(self) -> TipoEscenario {
        let (terreno, asentamiento) = match self {
            #[cfg(test)]
            Self::Prueba(mapa) => return mapa.tipo(),
            Self::Descampado => (Terreno::Descampado, Asentamiento::Ninguno),
            Self::Calles(..) => (Terreno::Calles, Asentamiento::Ninguno),
            Self::Palacio(_) => (Terreno::Calles, Asentamiento::Palacio),
            Self::GranPuerto(_) => (Terreno::Calles, Asentamiento::GranPuerto),
            Self::Ladera => (Terreno::Ladera, Asentamiento::Ninguno),
            Self::Bosque => (Terreno::Bosque, Asentamiento::Ninguno),
            Self::Costa => (Terreno::Costa, Asentamiento::Ninguno),
            Self::Ribera => (Terreno::Ribera, Asentamiento::Ninguno),
            Self::Pantano => (Terreno::Pantano, Asentamiento::Ninguno),
            Self::Campamento(terreno, _) => (terreno, Asentamiento::Campamento),
            Self::Fuerte(terreno) => (terreno, Asentamiento::Fuerte),
            Self::Vacia(_) => (Terreno::Descampado, Asentamiento::Ninguno),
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
