//! Qué barrio de un asentamiento toca (diseño, 4.1, «Ciudad»; contrato 15,
//! 4.5). Cada barrio se levanta en su módulo: `viejo` y `nuevo` (plan 075).
//! Las calles, el palacio y el gran puerto los usan.

/// Qué barrio del asentamiento toca (contrato 15, 4.5).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Barrio {
    /// Donde empezó: callejuelas angostas y chuecas entre casas sueltas.
    Viejo,
    /// Donde se extendió con dinero: calles anchas entre manzanas.
    Ordenado,
}
