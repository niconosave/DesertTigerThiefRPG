//! El viaje de un colectivo: los mismos caminos y los mismos tiempos que el de
//! una persona, sin provisiones ni incidentes.
use super::rutas;
use super::tiempo::HorasViaje;
use super::{InstanteAccion, Mundo, OperacionMundo, proyectar_tiempo};
use crate::{EtapaViaje, ExtremoRelacion, IdActor, IdLugar};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};

/// Las etapas hasta ese lugar, o nada si no hay por dónde.
pub fn planear_viaje_simple(
    mundo: &Mundo,
    viajero: ExtremoRelacion,
    destino: IdLugar,
    inicio: InstanteAccion,
) -> Option<Vec<EtapaViaje>> {
    let (origen, viajeros) = match viajero {
        ExtremoRelacion::Colectivo(c) => (
            mundo.colectivo(c)?.lugar(),
            mundo.miembros_colectivo(c)?.to_vec(),
        ),
        ExtremoRelacion::Actor(a) => (mundo.ubicacion_actor(a)?, vec![a]),
        _ => return None,
    };
    // Una compañía va en sus barcos, si hay agua hasta ahí; si no, a pie.
    let con_barcos = matches!(viajero, ExtremoRelacion::Colectivo(_));
    let ruta = con_barcos
        .then(|| camino(mundo, origen, destino, &viajeros, true))
        .flatten()
        .or_else(|| camino(mundo, origen, destino, &viajeros, false))?;
    let ruta = mundo.expandir_pasajes(&ruta);
    let tiempos = rutas::tiempos(mundo, &ruta, &viajeros, 0, 0, 0).ok()?;
    let mut total = HorasViaje::CERO;
    ruta[1..]
        .iter()
        .zip(tiempos)
        .map(|(&destino, [a, b])| {
            total = total.sumar(HorasViaje::horas(a.checked_add(b)?)).ok()?;
            Some(EtapaViaje {
                cuando: proyectar_tiempo(inicio, total.tiempo().ok()?).ok()?,
                operaciones: vec![match viajero {
                    ExtremoRelacion::Colectivo(colectivo) => {
                        OperacionMundo::TrasladarColectivo { colectivo, destino }
                    }
                    ExtremoRelacion::Actor(actor) => OperacionMundo::Trasladar { actor, destino },
                    _ => return None,
                }],
            })
        })
        .collect()
}
/// El más corto; con `por_agua`, sin pisar tierra en el medio.
fn camino(
    mundo: &Mundo,
    origen: IdLugar,
    destino: IdLugar,
    viajeros: &[IdActor],
    por_agua: bool,
) -> Option<Vec<IdLugar>> {
    let mut mejor = BTreeMap::from([(origen, (0_u64, origen))]);
    let mut cola = BinaryHeap::from([Reverse((0_u64, origen))]);
    while let Some(Reverse((d, a))) = cola.pop() {
        if a == destino {
            break;
        }
        let agua = |l| rutas::lugar_tiene(mundo, l, "acuatico");
        if mejor[&a].0 != d || (por_agua && a != origen && !agua(a)) {
            continue;
        }
        // Los transitables son los de quien no tiene barco.
        let vecinos = if por_agua {
            mundo.lugares_conectados(a)?
        } else {
            mundo.lugares_transitables(a)?
        };
        for &b in vecinos {
            if por_agua && !agua(a) && !agua(b) {
                continue;
            }
            let t = rutas::tiempos(mundo, &[a, b], viajeros, 0, 0, 0).ok()?;
            let nuevo = d.checked_add(rutas::sumar_horas(&t).ok()?)?;
            if mejor.get(&b).is_none_or(|(v, _)| nuevo < *v) {
                mejor.insert(b, (nuevo, a));
                cola.push(Reverse((nuevo, b)));
            }
        }
    }
    let mut ruta = vec![destino];
    while *ruta.last()? != origen {
        ruta.push(mejor.get(ruta.last()?)?.1);
    }
    ruta.reverse();
    Some(ruta)
}
