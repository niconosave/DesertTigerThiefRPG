//! La preparación antes del combate (contrato 21): el espía, las opciones
//! del grupo y lo que se aplica al empezar.
use super::*;

mod aplicar;
mod opciones;
mod reconocimiento;
pub use opciones::{
    Como, Eleccion, OpcionArmadura, OpcionArmas, OpcionDistancia, OpcionMazas, Opciones, Parte,
};
pub use reconocimiento::{
    DIFICULTAD, Dato, HORA_DE_NOCHE, Llegada, NivelArmadura, Reconocimiento, Tirada, Vigia, alcanza,
};
