//! La amenaza entre grupos, lo que no depende del pulso (PLAN-2026-089):
//! el campo de salida y las notas que cada bando toma de lo que vio.
//!
//! El campo de salida dice, para cada casilla, cuánto falta para el borde.
//! Quien huye lo sigue cuesta abajo sin buscar bordes por el tablero. Se
//! calcula una vez por grafo (lo que el bando conoce del lugar) y por versión
//! de sus notas, y se guarda en la pizarra.
use super::mundo::grafo::GrafoPasos;
use super::mundo::terreno::Terreno;
use super::*;
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::sync::Arc;

/// Entradas del rival que se recuerdan.
const MAX_ENTRADAS: usize = 8;
/// Distancia al borde dentro de la cual una herida marca la salida como
/// peligrosa.
const CERCA_DEL_BORDE: u16 = 2;
/// Bordes que se evitan alrededor de una salida peligrosa.
const RADIO_SALIDA_PELIGROSA: u16 = 3;

/// Lo que un bando anota de lo que vio durante el encuentro.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(super) struct NotasAmenaza {
    /// Por dónde vino el rival: dónde estaba al trabarse con uno de los
    /// nuestros. Las más recientes al final.
    pub entradas: Vec<Posicion>,
    /// Dónde hirieron a alguien del bando cerca del borde.
    pub salidas_peligrosas: BTreeSet<Posicion>,
    /// Cambia cuando cambian las salidas peligrosas (invalida el campo).
    pub version: u64,
}

/// Distancia al borde, por casilla, en pulsos. `u32::MAX` si no se llega.
#[derive(Debug)]
pub(crate) struct CampoSalida {
    dims: mundo::Dimensiones,
    distancia: Vec<u32>,
}

impl CampoSalida {
    pub(super) fn distancia(&self, p: Posicion) -> u32 {
        self.dims
            .casilla(p)
            .map_or(u32::MAX, |c| self.distancia[c.indice()])
    }
}

/// Clave del campo en la pizarra: el grafo con que se calculó, el bando y la
/// versión de sus notas.
pub(crate) type CampoGuardado = (Arc<GrafoPasos>, bool, u64, Arc<CampoSalida>);

impl Encuentro {
    fn notas_amenaza(&self, aliado: bool) -> &NotasAmenaza {
        &self.direccion.notas_amenaza[usize::from(aliado)]
    }

    /// Anota, al cerrar el pulso, por dónde vino el rival (quien se trabó con
    /// uno de los nuestros y antes no lo estaba) y las salidas donde hirieron
    /// a alguien.
    pub(super) fn anotar_amenaza(&mut self, antes: &[Ficha]) {
        let mut entradas: [Vec<Posicion>; 2] = Default::default();
        let mut heridas: [Vec<Posicion>; 2] = Default::default();
        for (a, f) in antes.iter().zip(&self.fichas) {
            if f.pelea() {
                let trabado = |p: Posicion, fichas: &[Ficha]| {
                    fichas
                        .iter()
                        .any(|o| o.aliado != f.aliado && o.pelea() && self.contacto(p, o.posicion))
                };
                if trabado(f.posicion, &self.fichas) && !trabado(a.posicion, antes) {
                    entradas[usize::from(!f.aliado)].push(a.posicion);
                }
            }
            if f.golpes > a.golpes && self.cerca_del_borde(f.posicion) {
                heridas[usize::from(f.aliado)].push(f.posicion);
            }
        }
        for (notas, (entradas, heridas)) in self
            .direccion
            .notas_amenaza
            .iter_mut()
            .zip(entradas.into_iter().zip(heridas))
        {
            notas.entradas.extend(entradas);
            let sobra = notas.entradas.len().saturating_sub(MAX_ENTRADAS);
            notas.entradas.drain(..sobra);
            let antes = notas.salidas_peligrosas.len();
            notas.salidas_peligrosas.extend(heridas);
            if notas.salidas_peligrosas.len() != antes {
                notas.version += 1;
            }
        }
    }

    fn cerca_del_borde(&self, p: Posicion) -> bool {
        p.x < CERCA_DEL_BORDE
            || p.y < CERCA_DEL_BORDE
            || p.x + CERCA_DEL_BORDE >= self.ancho
            || p.y + CERCA_DEL_BORDE >= self.alto
    }

    /// Lo lejos que queda `q` de las entradas anotadas del rival.
    pub(super) fn lejos_de_las_entradas(&self, aliado: bool, q: Posicion) -> u16 {
        self.notas_amenaza(aliado)
            .entradas
            .iter()
            .map(|e| distancia(*e, q))
            .min()
            .unwrap_or(u16::MAX)
    }

    /// El campo de salida del bando, sobre lo que conoce del lugar. Los
    /// bordes cerca de una salida peligrosa no cuentan, salvo que no quede
    /// otro.
    pub(super) fn campo_salida(&self, ficha: IdFicha) -> Option<Arc<CampoSalida>> {
        let aliado = self.ficha(ficha)?.aliado;
        let vista = self.perspectiva_de(ficha)?;
        let grafo = Arc::clone(vista.grafo());
        let version = self.notas_amenaza(aliado).version;
        if let Some((_, _, _, c)) = self
            .derivados
            .pizarra
            .borrow()
            .campos_salida
            .iter()
            .find(|(g, a, v, _)| Arc::ptr_eq(g, &grafo) && *a == aliado && *v == version)
        {
            return Some(Arc::clone(c));
        }
        let _perfil = crate::perfil::medir("campo_salida");
        let dims = Terreno::dimensiones(&vista);
        let peligrosas = &self.notas_amenaza(aliado).salidas_peligrosas;
        let bordes: Vec<Posicion> = (0..dims.altura)
            .flat_map(|z| {
                (0..dims.alto).flat_map(move |y| {
                    (0..dims.ancho)
                        .filter(move |&x| {
                            y == 0 || y + 1 == dims.alto || x == 0 || x + 1 == dims.ancho
                        })
                        .map(move |x| Posicion { x, y, z })
                })
            })
            .filter(|&p| grafo.transitable(p) || grafo.transitable_abriendo(p))
            .collect();
        let seguros: Vec<Posicion> = bordes
            .iter()
            .copied()
            .filter(|b| {
                peligrosas
                    .iter()
                    .all(|s| distancia(*s, *b) > RADIO_SALIDA_PELIGROSA)
            })
            .collect();
        let fuentes = if seguros.is_empty() { bordes } else { seguros };
        let mut dist = vec![u32::MAX; dims.total()];
        let mut cola = BinaryHeap::new();
        for p in fuentes {
            if let Some(c) = dims.casilla(p) {
                dist[c.indice()] = 0;
                cola.push(Reverse((0u32, p)));
            }
        }
        while let Some(Reverse((d, a))) = cola.pop() {
            let Some(ia) = dims.casilla(a).map(|c| c.indice()) else {
                continue;
            };
            if dist[ia] != d {
                continue;
            }
            for &(b, clase) in vista.pasos(a).iter() {
                let pulsos = clase.pulsos();
                let Some(ib) = dims.casilla(b).map(|c| c.indice()) else {
                    continue;
                };
                let nueva = d + u32::from(pulsos);
                if nueva < dist[ib] {
                    dist[ib] = nueva;
                    cola.push(Reverse((nueva, b)));
                }
            }
        }
        let campo = Arc::new(CampoSalida {
            dims,
            distancia: dist,
        });
        let mut pizarra = self.derivados.pizarra.borrow_mut();
        pizarra
            .campos_salida
            .retain(|(g, a, _, _)| !(Arc::ptr_eq(g, &grafo) && *a == aliado));
        pizarra
            .campos_salida
            .push((grafo, aliado, version, Arc::clone(&campo)));
        Some(campo)
    }
}
