//! Capa 1: el mundo (contrato 16, 4.1). Casillas densas y el índice de lo
//! que hay en cada una.
pub(crate) mod grafo;
mod indice;
pub(crate) mod perspectiva;
pub(crate) mod terreno;

pub(crate) use indice::IndiceMundo;

use super::Posicion;

/// Índice lineal de una casilla, en el mismo orden que `celdas`:
/// (z · alto + y) · ancho + x. No implementa `Ord` a propósito: los
/// desempates siguen usando `Posicion` (contrato 16, 2.5).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub(crate) struct Casilla(pub(crate) u32);

impl Casilla {
    pub(crate) fn indice(self) -> usize {
        self.0 as usize
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Dimensiones {
    pub ancho: u16,
    pub alto: u16,
    pub altura: u16,
}

impl Dimensiones {
    /// `None` fuera de límites.
    #[inline]
    pub(crate) fn casilla(self, p: Posicion) -> Option<Casilla> {
        (p.x < self.ancho && p.y < self.alto && p.z < self.altura).then(|| {
            Casilla(
                (u32::from(p.z) * u32::from(self.alto) + u32::from(p.y)) * u32::from(self.ancho)
                    + u32::from(p.x),
            )
        })
    }

    /// La usan las pruebas; la usará el grafo de pasos.
    #[allow(dead_code)]
    #[inline]
    pub(crate) fn posicion(self, c: Casilla) -> Posicion {
        let ancho = u32::from(self.ancho);
        let alto = u32::from(self.alto);
        Posicion {
            x: (c.0 % ancho) as u16,
            y: (c.0 / ancho % alto) as u16,
            z: (c.0 / ancho / alto) as u16,
        }
    }

    pub(crate) fn total(self) -> usize {
        usize::from(self.ancho) * usize::from(self.alto) * usize::from(self.altura)
    }
}

/// Listas por casilla en formato comprimido: las de `c` están en
/// `datos[inicio[c]..inicio[c + 1]]`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Csr<T> {
    inicio: Vec<u32>,
    datos: Vec<T>,
}

impl<T: Copy> Csr<T> {
    /// Arma las listas a partir de pares (casilla, dato), conservando el
    /// orden de llegada dentro de cada casilla.
    pub(crate) fn desde_pares(total: usize, pares: &[(Casilla, T)]) -> Self {
        let mut inicio = vec![0u32; total + 1];
        for (c, _) in pares {
            inicio[c.indice() + 1] += 1;
        }
        for i in 0..total {
            inicio[i + 1] += inicio[i];
        }
        let mut cursor = inicio.clone();
        let mut datos: Vec<Option<T>> = vec![None; pares.len()];
        for (c, d) in pares {
            let i = &mut cursor[c.indice()];
            datos[*i as usize] = Some(*d);
            *i += 1;
        }
        Self {
            inicio,
            datos: datos.into_iter().map(Option::unwrap).collect(),
        }
    }

    #[inline]
    pub(crate) fn de(&self, c: Casilla) -> &[T] {
        let i = c.indice();
        &self.datos[self.inicio[i] as usize..self.inicio[i + 1] as usize]
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn casilla_ida_y_vuelta_en_los_bordes() {
        let d = Dimensiones {
            ancho: 64,
            alto: 64,
            altura: 16,
        };
        for p in [
            Posicion { x: 0, y: 0, z: 0 },
            Posicion { x: 63, y: 0, z: 0 },
            Posicion { x: 0, y: 63, z: 0 },
            Posicion {
                x: 63,
                y: 63,
                z: 15,
            },
            Posicion { x: 5, y: 7, z: 9 },
        ] {
            let c = d.casilla(p).unwrap();
            assert_eq!(d.posicion(c), p);
            assert!(c.indice() < d.total());
        }
        assert_eq!(d.casilla(Posicion { x: 64, y: 0, z: 0 }), None);
        assert_eq!(d.casilla(Posicion { x: 0, y: 0, z: 16 }), None);
    }
}
