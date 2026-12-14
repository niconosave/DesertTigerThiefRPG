//! Escenarios elegidos a mano desde el menú de desarrollo, para mirar cada
//! receta sin buscar en el mundo una misión que la produzca. Solo cambian el
//! terreno: los participantes salen de la misión, como siempre.
use super::recetas::Receta;
use super::recetas::barrio::Barrio;
use super::recetas::calles::Frente;
use super::recetas::campamento::Defensa;
use super::recetas::gran_puerto::Puesto;
use super::tipo::{Ambiente, Terreno};
use std::collections::BTreeSet;

/// El agua que se le impone a una ciudad.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Agua {
    Seca,
    Muelle,
    Puerto,
}

/// Un escenario del menú de desarrollo.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EscenarioForzado {
    pub nombre: &'static str,
    pub(super) receta: Receta,
    agua: Option<Agua>,
}

impl EscenarioForzado {
    /// El ambiente del lugar con el agua del escenario: lo que decide el
    /// amarre es `Costero` y `Ciudad`.
    pub(super) fn ambiente(&self, mut ambiente: BTreeSet<Ambiente>) -> BTreeSet<Ambiente> {
        if let Some(agua) = self.agua {
            for a in [Ambiente::Costero, Ambiente::Fluvial, Ambiente::Ciudad] {
                ambiente.remove(&a);
            }
            match agua {
                Agua::Seca => {}
                Agua::Muelle => {
                    ambiente.insert(Ambiente::Costero);
                }
                Agua::Puerto => {
                    ambiente.extend([Ambiente::Costero, Ambiente::Ciudad]);
                }
            }
        }
        ambiente
    }
}

const fn e(nombre: &'static str, receta: Receta, agua: Option<Agua>) -> EscenarioForzado {
    EscenarioForzado {
        nombre,
        receta,
        agua,
    }
}

use Agua::{Muelle, Puerto, Seca};
use Barrio::{Ordenado, Viejo};
use Frente::{Agua as AlAgua, Plaza};

const ESCENARIOS: &[EscenarioForzado] = &[
    e(
        "Calles, barrio viejo, sin agua",
        Receta::Calles(Viejo, Plaza),
        Some(Seca),
    ),
    e(
        "Calles, barrio viejo, muelle",
        Receta::Calles(Viejo, Plaza),
        Some(Muelle),
    ),
    e(
        "Calles, barrio viejo, muelle, blanco al agua",
        Receta::Calles(Viejo, AlAgua),
        Some(Muelle),
    ),
    e(
        "Calles, barrio viejo, puerto",
        Receta::Calles(Viejo, Plaza),
        Some(Puerto),
    ),
    e(
        "Calles, barrio ordenado, sin agua",
        Receta::Calles(Ordenado, Plaza),
        Some(Seca),
    ),
    e(
        "Calles, barrio ordenado, puerto",
        Receta::Calles(Ordenado, Plaza),
        Some(Puerto),
    ),
    e(
        "Calles, barrio ordenado, puerto, blanco al agua",
        Receta::Calles(Ordenado, AlAgua),
        Some(Puerto),
    ),
    e(
        "Palacio, barrio viejo, sin agua",
        Receta::Palacio(Viejo),
        Some(Seca),
    ),
    e(
        "Palacio, barrio viejo, muelle",
        Receta::Palacio(Viejo),
        Some(Muelle),
    ),
    e(
        "Palacio, barrio ordenado, puerto",
        Receta::Palacio(Ordenado),
        Some(Puerto),
    ),
    e(
        "Gran puerto, blanco en su barco",
        Receta::GranPuerto(Puesto::Barco),
        None,
    ),
    e(
        "Gran puerto, blanco en la carga",
        Receta::GranPuerto(Puesto::Carga),
        None,
    ),
    e(
        "Gran puerto, blanco en la aduana",
        Receta::GranPuerto(Puesto::Aduana),
        None,
    ),
    e(
        "Campamento cavado en ladera",
        Receta::Campamento(Terreno::Ladera, Defensa::Cavada),
        None,
    ),
    e(
        "Campamento elevado en ladera",
        Receta::Campamento(Terreno::Ladera, Defensa::Elevada),
        None,
    ),
    e(
        "Campamento cavado en descampado",
        Receta::Campamento(Terreno::Descampado, Defensa::Cavada),
        None,
    ),
    e(
        "Campamento elevado en bosque",
        Receta::Campamento(Terreno::Bosque, Defensa::Elevada),
        None,
    ),
    e(
        "Fuerte en descampado",
        Receta::Fuerte(Terreno::Descampado),
        None,
    ),
    e("Fuerte en ladera", Receta::Fuerte(Terreno::Ladera), None),
    e("Fuerte en ribera", Receta::Fuerte(Terreno::Ribera), None),
    e("Ladera", Receta::Ladera, None),
    e("Bosque", Receta::Bosque, None),
    e("Costa", Receta::Costa, None),
    e("Ribera", Receta::Ribera, None),
    e("Pantano", Receta::Pantano, None),
    e("Descampado", Receta::Descampado, None),
];

/// Los escenarios que ofrece el menú de desarrollo, en orden.
pub fn escenarios_de_desarrollo() -> &'static [EscenarioForzado] {
    ESCENARIOS
}
