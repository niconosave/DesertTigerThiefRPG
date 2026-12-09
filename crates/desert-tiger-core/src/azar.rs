use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::num::NonZeroUsize;

pub trait FuenteAzar {
    fn elegir_indice(&mut self, limite_exclusivo: NonZeroUsize) -> Result<usize, ErrorFuenteAzar>;
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ErrorFuenteAzar;

impl Display for ErrorFuenteAzar {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("la fuente de azar no pudo producir un índice")
    }
}

impl Error for ErrorFuenteAzar {}

/// Generador derivable: SplitMix64. Reproducible, sin dependencias y estable
/// entre versiones; con la misma semilla da siempre la misma secuencia.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AzarDerivado {
    estado: u64,
}

impl AzarDerivado {
    pub fn nuevo(semilla: u64) -> Self {
        Self { estado: semilla }
    }

    fn siguiente(&mut self) -> u64 {
        self.estado = self.estado.wrapping_add(0x9e37_79b9_7f4a_7c15);
        finalizar(self.estado)
    }
}

impl FuenteAzar for AzarDerivado {
    /// Elección uniforme por rechazo: descarta los valores del tramo final
    /// que no completan un múltiplo del límite.
    fn elegir_indice(&mut self, limite_exclusivo: NonZeroUsize) -> Result<usize, ErrorFuenteAzar> {
        let n = limite_exclusivo.get() as u64;
        let zona = u64::MAX - u64::MAX % n;
        loop {
            let valor = self.siguiente();
            if valor < zona {
                return Ok((valor % n) as usize);
            }
        }
    }
}

/// Finalizador de SplitMix64.
fn finalizar(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// Combina dos valores en una semilla nueva.
pub fn mezclar(a: u64, b: u64) -> u64 {
    finalizar(a ^ finalizar(b.wrapping_add(0x9e37_79b9_7f4a_7c15)))
}

/// Huella estable de un texto: FNV-1a de 64 bits.
pub fn huella(texto: &str) -> u64 {
    texto.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn huella_fnv1a_de_referencia() {
        assert_eq!(huella(""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(huella("a"), 0xaf63_dc4c_8601_ec8c);
        assert_eq!(huella("nuris"), huella("nuris"));
        assert_ne!(huella("nuris"), huella("zarabad"));
    }

    #[test]
    fn splitmix64_de_referencia() {
        // Primeros valores de SplitMix64 con semilla 0.
        let mut azar = AzarDerivado::nuevo(0);
        assert_eq!(azar.siguiente(), 0xe220_a839_7b1d_cdaf);
        assert_eq!(azar.siguiente(), 0x6e78_9e6a_a1b9_65f4);
    }

    #[test]
    fn valores_fijos_de_semillas() {
        // Si cambian, cambian todos los escenarios de todas las partidas.
        assert_eq!(mezclar(0, 0), mezclar(0, 0));
        assert_ne!(mezclar(1, 2), mezclar(2, 1));
        let mut azar = AzarDerivado::nuevo(mezclar(42, huella("nuris")));
        let n = NonZeroUsize::new(10).unwrap();
        let sorteo: Vec<_> = (0..6).map(|_| azar.elegir_indice(n).unwrap()).collect();
        assert_eq!(sorteo, vec![9, 5, 5, 1, 3, 3]);
    }
}
