//! Lo que un evento pide que se vea alrededor de lo que se dice: el fondo de la
//! pantalla y cómo van vestidos los bustos. No cambia nada del mundo.
use crate::EquipoPuesto;
use crate::retrato_vestido::EnLaMano;
use desert_tiger_core::IdActor;
use desert_tiger_core::encuentros::preparacion::NivelArmadura;
use desert_tiger_core::encuentros::{Arma, Armadura, Casco, Escudo};
use std::hash::{DefaultHasher, Hash, Hasher};

/// Lo que tapa el mapa mientras dura una escena.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FondoEvento {
    Negro,
    /// Peligro, sangre.
    Rojo,
    Amanecer,
    Atardecer,
    Noche,
    /// Negro, con el mar en una sola fila, como el horizonte.
    Mar,
    /// El mismo mar, con la luz de esa hora en el cielo.
    MarDeDia,
    MarAmanecer,
    MarAtardecer,
    MarDeNoche,
}
/// Cómo va vestido alguien.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Vestuario {
    /// Con lo que lleva su clase, listo para pelear.
    DeCombate,
    Ligero,
    Pesado,
    Nada,
    Piezas(EquipoPuesto),
}
pub(crate) const FONDOS: [(&str, Option<FondoEvento>); 11] = [
    ("negro", Some(FondoEvento::Negro)),
    ("rojo", Some(FondoEvento::Rojo)),
    ("amanecer", Some(FondoEvento::Amanecer)),
    ("atardecer", Some(FondoEvento::Atardecer)),
    ("noche", Some(FondoEvento::Noche)),
    ("mar", Some(FondoEvento::Mar)),
    ("mar de día", Some(FondoEvento::MarDeDia)),
    ("mar al amanecer", Some(FondoEvento::MarAmanecer)),
    ("mar al atardecer", Some(FondoEvento::MarAtardecer)),
    ("mar de noche", Some(FondoEvento::MarDeNoche)),
    ("ninguno", None),
];
pub(crate) const VESTUARIOS: [(&str, Option<Vestuario>); 5] = [
    ("de combate", Some(Vestuario::DeCombate)),
    ("ligero", Some(Vestuario::Ligero)),
    ("pesado", Some(Vestuario::Pesado)),
    ("nada", Some(Vestuario::Nada)),
    ("como siempre", None),
];
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Decorado {
    pub fondo: Option<FondoEvento>,
    /// El de todos los que pueden llevar armas.
    pub(crate) equipo: Option<Vestuario>,
    /// El de alguien en especial.
    pub(crate) de: Vec<(IdActor, Vestuario)>,
}
impl Decorado {
    pub(crate) fn vestir(&mut self, quien: Option<IdActor>, como: Option<Vestuario>) {
        match quien {
            Some(quien) => {
                self.de.retain(|(a, _)| *a != quien);
                self.de.extend(como.map(|c| (quien, c)));
            }
            None => {
                self.equipo = como;
                self.de.clear();
            }
        }
    }
    /// Lo que se le ve a `quien`, o `None` si el evento no pide nada de él.
    /// `armado`: si le toca lo que se pide para todos.
    pub(crate) fn puesto(
        &self,
        quien: IdActor,
        clase: EquipoPuesto,
        armado: bool,
    ) -> Option<EquipoPuesto> {
        let como = self
            .de
            .iter()
            .find(|(a, _)| *a == quien)
            .map(|(_, c)| *c)
            .or(self.equipo.filter(|_| armado))?;
        Some(como.puesto(quien, clase))
    }
}
impl Vestuario {
    /// Parte de lo que lleva su clase y completa lo que falta. Cada persona
    /// completa siempre igual, y no todas lo mismo.
    fn puesto(self, quien: IdActor, clase: EquipoPuesto) -> EquipoPuesto {
        let mut azar = DefaultHasher::new();
        quien.hash(&mut azar);
        let n = azar.finish() as usize;
        let elegir = |armas: [EnLaMano; 3]| Some(armas[n % 3]);
        match self {
            Self::Nada => EquipoPuesto::default(),
            Self::Piezas(p) => p,
            Self::DeCombate => clase,
            Self::Ligero => EquipoPuesto {
                armadura: Some(Armadura::Coraza),
                casco: None,
                escudo: Some(Escudo::Chico),
                en_la_mano: clase
                    .en_la_mano
                    .filter(|m| *m != EnLaMano::Lanza)
                    .or(elegir(
                        [Arma::Espada, Arma::Hacha, Arma::Maza].map(EnLaMano::Corta),
                    )),
                ..clase
            },
            Self::Pesado => EquipoPuesto {
                armadura: clase
                    .armadura
                    .filter(|a| NivelArmadura::de(Some(*a)) == NivelArmadura::Pesada)
                    .or(Some(
                        [
                            Armadura::GambesonMalla,
                            Armadura::GambesonEscamas,
                            Armadura::Malla,
                        ][n / 3 % 3],
                    )),
                casco: clase.casco.or(Some(Casco::Abierto)),
                escudo: clase
                    .escudo
                    .filter(|e| *e != Escudo::Chico)
                    .or(Some([Escudo::Mediano, Escudo::Grande][n / 9 % 2])),
                en_la_mano: clase
                    .en_la_mano
                    .filter(|m| !matches!(m, EnLaMano::Corta(Arma::Espada) | EnLaMano::Jabalinas))
                    .or(elegir([
                        EnLaMano::Lanza,
                        EnLaMano::Corta(Arma::Hacha),
                        EnLaMano::Corta(Arma::Maza),
                    ])),
                ..clase
            },
        }
    }
}
