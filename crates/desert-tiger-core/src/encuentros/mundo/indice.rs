//! Lo que hay en cada casilla, derivado de la estructura (contrato 16,
//! 4.1.2). No guarda estado: el de las puertas y las fichas se lee en vivo.
use super::super::{ClaseElemento, ElementoLocal, Encuentro};
use super::{Casilla, Csr, Dimensiones};

pub(crate) const SIN: u16 = u16::MAX;

#[derive(Clone, Debug)]
pub(crate) struct IndiceMundo {
    pub(crate) dims: Dimensiones,
    /// Primer espacio, en el orden de `contexto.espacios`, que contiene la
    /// casilla (su posición en esa lista), o `SIN`.
    espacio: Vec<u16>,
    elementos: TablaElementos,
    /// Conexiones cuyo recorrido pasa por la casilla, con la primera posición
    /// de la casilla en el recorrido, en el orden de `contexto.conexiones`.
    conexiones: Csr<(u16, u16)>,
}

impl IndiceMundo {
    pub(crate) fn construir(enc: &Encuentro) -> Self {
        let _perfil = crate::perfil::medir("IndiceMundo::construir");
        let dims = Dimensiones {
            ancho: enc.ancho,
            alto: enc.alto,
            altura: enc.altura,
        };
        let total = dims.total();
        let mut espacio = vec![SIN; total];
        for (i, e) in enc.contexto.espacios.iter().enumerate() {
            for z in e.min.z..=e.max.z.min(dims.altura.saturating_sub(1)) {
                for y in e.min.y..=e.max.y.min(dims.alto.saturating_sub(1)) {
                    for x in e.min.x..=e.max.x.min(dims.ancho.saturating_sub(1)) {
                        if let Some(c) = dims.casilla(super::Posicion { x, y, z }) {
                            let v = &mut espacio[c.indice()];
                            if *v == SIN {
                                *v = i as u16;
                            }
                        }
                    }
                }
            }
        }
        let elementos = TablaElementos::construir(dims, &enc.elementos);
        let mut conexiones = Vec::new();
        for (i, con) in enc.contexto.conexiones.iter().enumerate() {
            for (k, p) in con.recorrido.iter().enumerate() {
                // Solo la primera aparición: `vecinos` usa `position`.
                if con.recorrido[..k].contains(p) {
                    continue;
                }
                if let Some(c) = dims.casilla(*p) {
                    conexiones.push((c, (i as u16, k as u16)));
                }
            }
        }
        Self {
            dims,
            espacio,
            elementos,
            conexiones: Csr::desde_pares(total, &conexiones),
        }
    }

    #[inline]
    pub(crate) fn espacio(&self, c: Casilla) -> Option<u16> {
        let v = self.espacio[c.indice()];
        (v != SIN).then_some(v)
    }

    #[inline]
    pub(crate) fn obstaculo(&self, c: Casilla) -> Option<u16> {
        self.elementos.obstaculo(c)
    }

    #[inline]
    pub(crate) fn puertas(&self, c: Casilla) -> &[u16] {
        self.elementos.puertas(c)
    }

    #[inline]
    pub(crate) fn conexiones(&self, c: Casilla) -> &[(u16, u16)] {
        self.conexiones.de(c)
    }
}

/// Obstáculos y puertas por casilla, para una lista de elementos: la real o la
/// que recuerda el grupo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TablaElementos {
    /// Primer elemento `Obstaculo`, en el orden de la lista, que ocupa la
    /// casilla (su posición en esa lista), o `SIN`.
    obstaculo: Vec<u16>,
    /// Puertas que ocupan la casilla, en el orden de la lista.
    puertas: Csr<u16>,
}

impl TablaElementos {
    pub(crate) fn construir(dims: Dimensiones, elementos: &[ElementoLocal]) -> Self {
        let total = dims.total();
        let mut obstaculo = vec![SIN; total];
        let mut puertas = Vec::new();
        for (i, e) in elementos.iter().enumerate() {
            let es_obstaculo = matches!(e.clase, ClaseElemento::Obstaculo);
            let es_puerta = matches!(e.clase, ClaseElemento::PuertaManual { .. });
            if !es_obstaculo && !es_puerta {
                continue;
            }
            for dz in 0..e.alto {
                let Some(z) = e.posicion.z.checked_add(dz) else {
                    break;
                };
                let Some(c) = dims.casilla(super::Posicion { z, ..e.posicion }) else {
                    continue;
                };
                if es_obstaculo {
                    let v = &mut obstaculo[c.indice()];
                    if *v == SIN {
                        *v = i as u16;
                    }
                } else {
                    puertas.push((c, i as u16));
                }
            }
        }
        Self {
            obstaculo,
            puertas: Csr::desde_pares(total, &puertas),
        }
    }

    #[inline]
    pub(crate) fn obstaculo(&self, c: Casilla) -> Option<u16> {
        let v = self.obstaculo[c.indice()];
        (v != SIN).then_some(v)
    }

    #[inline]
    pub(crate) fn puertas(&self, c: Casilla) -> &[u16] {
        self.puertas.de(c)
    }
}
