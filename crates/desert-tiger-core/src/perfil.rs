//! Medición por etiquetas para el refactor del combate (etapa 0).
//!
//! Con la feature `perfil` apagada todo es vacío y no cuesta nada.

/// Una línea del informe: etiqueta, veces y nanosegundos acumulados.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Linea {
    pub etiqueta: &'static str,
    pub veces: u64,
    pub nanos: u128,
}

#[cfg(feature = "perfil")]
mod activo {
    use super::Linea;
    use std::cell::RefCell;
    use std::collections::BTreeMap;
    use std::time::Instant;

    thread_local! {
        static TABLA: RefCell<BTreeMap<&'static str, (u64, u128)>> =
            const { RefCell::new(BTreeMap::new()) };
    }

    /// Mide el tiempo hasta que se suelta.
    pub struct Guarda {
        etiqueta: &'static str,
        inicio: Instant,
    }

    impl Drop for Guarda {
        fn drop(&mut self) {
            let nanos = self.inicio.elapsed().as_nanos();
            TABLA.with(|t| {
                let mut t = t.borrow_mut();
                let e = t.entry(self.etiqueta).or_default();
                e.0 += 1;
                e.1 += nanos;
            });
        }
    }

    #[inline]
    pub fn medir(etiqueta: &'static str) -> Guarda {
        Guarda {
            etiqueta,
            inicio: Instant::now(),
        }
    }

    #[inline]
    pub fn contar(etiqueta: &'static str) {
        TABLA.with(|t| t.borrow_mut().entry(etiqueta).or_default().0 += 1);
    }

    pub fn reiniciar() {
        TABLA.with(|t| t.borrow_mut().clear());
    }

    pub fn informe() -> Vec<Linea> {
        TABLA.with(|t| {
            t.borrow()
                .iter()
                .map(|(&etiqueta, &(veces, nanos))| Linea {
                    etiqueta,
                    veces,
                    nanos,
                })
                .collect()
        })
    }
}

#[cfg(not(feature = "perfil"))]
mod activo {
    use super::Linea;

    /// Vacía: sin la feature no mide nada.
    pub struct Guarda;

    #[inline(always)]
    pub fn medir(_: &'static str) -> Guarda {
        Guarda
    }

    #[inline(always)]
    pub fn contar(_: &'static str) {}

    pub fn reiniciar() {}

    pub fn informe() -> Vec<Linea> {
        Vec::new()
    }
}

pub use activo::{Guarda, contar, informe, medir, reiniciar};

/// Verdadero si se compiló con la feature `perfil`.
pub const ACTIVO: bool = cfg!(feature = "perfil");
