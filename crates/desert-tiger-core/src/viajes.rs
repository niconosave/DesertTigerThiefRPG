//! Los viajes en curso de los NPC y los colectivos: van lugar por lugar, y cada
//! etapa tiene su fecha. El del jugador no pasa por acá: lo lleva la sesión.
use super::*;
use crate::InstanteAccion;
use std::collections::VecDeque;

/// Lo que cambia al terminar un tramo, y cuándo.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EtapaViaje {
    pub cuando: InstanteAccion,
    pub operaciones: Vec<OperacionMundo>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Viaje {
    viajero: ExtremoRelacion,
    destino: IdLugar,
    desde: Fecha,
    /// Dónde tiene que estar para seguir.
    lugar: IdLugar,
    /// Lo llevaba alguien: si le falta, no sigue.
    con_lider: bool,
    /// Sin ellas, todavía no partió.
    etapas: Option<VecDeque<EtapaViaje>>,
}
impl Viaje {
    /// Un actor o un colectivo.
    pub fn viajero(&self) -> ExtremoRelacion {
        self.viajero
    }
    pub fn destino(&self) -> IdLugar {
        self.destino
    }
    pub fn desde(&self) -> Fecha {
        self.desde
    }
    pub fn partio(&self) -> bool {
        self.etapas.is_some()
    }
}
/// Una etapa cumplida.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PasoViaje {
    pub viajero: ExtremoRelacion,
    pub destino: IdLugar,
    pub cuando: InstanteAccion,
    /// Si con esta terminó, si llegó.
    pub fin: Option<bool>,
}
fn orden(i: InstanteAccion) -> (Fecha, u32) {
    (i.fecha, i.fraccion.partes())
}
fn muerto(a: &Actor) -> bool {
    a.caracteristicas().any(|c| c.como_str() == "muerto")
}
impl Mundo {
    pub fn viajes(&self) -> impl Iterator<Item = &Viaje> {
        self.viajes.values()
    }
    pub fn viaje(&self, viajero: ExtremoRelacion) -> Option<&Viaje> {
        self.viajes.get(&viajero)
    }
    /// El viaje en el que va, aunque lo lleve otro o vaya en un colectivo.
    pub fn viaje_en_que_va(&self, quien: ExtremoRelacion) -> Option<&Viaje> {
        let ExtremoRelacion::Actor(a) = quien else {
            return self.viaje(quien);
        };
        if let Some(c) = self.colectivo_de(a) {
            return self.viaje(ExtremoRelacion::Colectivo(c));
        }
        self.viaje(ExtremoRelacion::Actor(self.lider_de(a).unwrap_or(a)))
    }
    /// Quién viaja por él: el mismo actor, o quien lleva el colectivo.
    pub fn quien_viaja(&self, viajero: ExtremoRelacion) -> Option<IdActor> {
        match viajero {
            ExtremoRelacion::Actor(a) => Some(a),
            ExtremoRelacion::Colectivo(c) => self.colectivo(c)?.lider(),
            _ => None,
        }
    }
    fn puede_viajar(&self, viajero: ExtremoRelacion) -> bool {
        match viajero {
            ExtremoRelacion::Colectivo(c) => self.colectivo(c).is_some(),
            ExtremoRelacion::Actor(a) => {
                a != self.actor_jugador
                    && self.lider_de(a).is_none()
                    && !self.preso(a)
                    && self.actor(a).is_some_and(|a| {
                        matches!(a.ubicacion, UbicacionActor::EnLugar(_)) && !muerto(a)
                    })
            }
            _ => false,
        }
    }
    fn lugar_de(&self, viajero: ExtremoRelacion) -> Option<IdLugar> {
        match viajero {
            ExtremoRelacion::Colectivo(c) => self.colectivo(c).map(|c| c.lugar()),
            ExtremoRelacion::Actor(a) => self.ubicacion_actor(a),
            _ => None,
        }
    }
    pub(super) fn viaje_nuevo(
        &self,
        viajero: ExtremoRelacion,
        destino: IdLugar,
        desde: Fecha,
    ) -> Result<Option<Viaje>, ErrorOperacionMundo> {
        if self.lugar(destino).is_none_or(Lugar::es_region) {
            return Err(ErrorOperacionMundo::DestinoDesconocido { destino });
        }
        if !self.puede_viajar(viajero) {
            return Err(ErrorOperacionMundo::ElementoDesconocido { elemento: viajero });
        }
        let lugar = self
            .lugar_de(viajero)
            .ok_or(ErrorOperacionMundo::ElementoDesconocido { elemento: viajero })?;
        Ok((lugar != destino).then(|| Viaje {
            viajero,
            destino,
            desde,
            lugar,
            con_lider: self.quien_viaja(viajero).is_some(),
            etapas: None,
        }))
    }
    /// Parte: desde ahora se cumplen esas etapas. La última puede no mover a
    /// nadie: dice cuándo terminó.
    pub fn partir(&mut self, viajero: ExtremoRelacion, etapas: Vec<EtapaViaje>) {
        if let Some(v) = self.viajes.get_mut(&viajero) {
            v.etapas = Some(etapas.into());
        }
    }
    /// Cumple la próxima etapa de todos los viajes, si es antes de `hasta`. Se
    /// llama hasta que no quede ninguna: así ocurren en orden.
    pub fn avanzar_viajes(&mut self, hasta: InstanteAccion) -> Option<PasoViaje> {
        let (viajero, cuando) = self
            .viajes
            .values()
            .filter_map(|v| Some((v.viajero, v.etapas.as_ref()?.front()?.cuando)))
            .filter(|(_, c)| orden(*c) <= orden(hasta))
            .min_by_key(|(v, c)| (orden(*c), *v))?;
        let mut v = self.viajes.remove(&viajero)?;
        let etapa = v.etapas.as_mut()?.pop_front()?;
        // Un evento pudo moverlo, apresarlo o dejarlo sin quien lo lleve.
        let sigue = self.puede_viajar(viajero)
            && self.lugar_de(viajero) == Some(v.lugar)
            && (!v.con_lider || self.quien_viaja(viajero).is_some())
            && (etapa.operaciones.is_empty()
                || self
                    .aplicar_lote(LoteOperaciones {
                        operaciones: etapa.operaciones,
                    })
                    .is_ok());
        let lugar = self.lugar_de(viajero);
        let fin = if sigue && !v.etapas.as_ref()?.is_empty() {
            v.lugar = lugar?;
            None
        } else {
            Some(lugar == Some(v.destino))
        };
        let destino = v.destino;
        if fin.is_none() {
            self.viajes.insert(viajero, v);
        }
        Some(PasoViaje {
            viajero,
            destino,
            cuando,
            fin,
        })
    }
}
