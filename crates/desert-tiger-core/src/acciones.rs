//! Motor semántico: una escena o decisión por paso, sin presentación ni reloj real.
use crate::azar::FuenteAzar;
use crate::{IdActor, IdLugar, InstanteAccion, Mundo};
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    fmt,
    num::NonZeroUsize,
};
mod acampar;
pub mod intervenciones;
mod particulares;
pub use acampar::{
    Acampada, ErrorAcampada, ResultadoAcampada, finalizar_acampada, iniciar_acampada,
};
mod viajar;
pub use particulares::chequeos::{
    AccionParticular, ModificadorAplicado, ResultadoChequeo, evaluar_capacidad, resolver_chequeo,
};
pub use viajar::registros::*;
pub use viajar::reservas::{RegistroConsumo, ReservasViaje};
pub use viajar::rutas::Medio;
pub use viajar::simple::planear_viaje_simple;
pub use viajar::{EjecucionAccion, InicioAccion, avanzar, iniciar, responder};

pub type Resultado<T> = Result<T, ErrorMotor>;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SolicitudAccion {
    Viajar { actor: IdActor, destino: IdLugar },
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RechazoAccion {
    ActorIncorporado,
    ActorFueraDelEscenario,
    ActorDesconocido,
    JugadorMuerto,
    DestinoInvalido,
    SinRuta,
    IntegranteDelGrupo,
    PasoNoVigente,
    OpcionNoVigente,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FalloMotor {
    Invariante(&'static str),
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ErrorMotor {
    Rechazo(RechazoAccion),
    Fatal(FalloMotor),
}
impl fmt::Display for ErrorMotor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for ErrorMotor {}
impl fmt::Display for RechazoAccion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for RechazoAccion {}
pub(crate) fn fallo(causa: &'static str) -> ErrorMotor {
    ErrorMotor::Fatal(FalloMotor::Invariante(causa))
}
pub(crate) fn sortear(azar: &mut dyn FuenteAzar, n: usize) -> Resultado<usize> {
    let limite = NonZeroUsize::new(n).ok_or_else(|| fallo("sorteo sin candidatos"))?;
    if n == 1 {
        return Ok(0);
    }
    let i = azar
        .elegir_indice(limite)
        .map_err(|_| fallo("fuente de azar fallida"))?;
    if i >= n {
        Err(fallo("índice aleatorio fuera de rango"))
    } else {
        Ok(i)
    }
}
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CatalogoRumbos(pub BTreeMap<(IdLugar, IdLugar), u8>);
pub struct ContextoAccion<'a> {
    pub inicio: InstanteAccion,
    pub rumbos: &'a CatalogoRumbos,
}

pub fn destinos_disponibles(mundo: &Mundo, actor: IdActor) -> Result<Vec<IdLugar>, RechazoAccion> {
    let actual = mundo.actor(actor).ok_or(RechazoAccion::ActorDesconocido)?;
    if actual.caracteristicas().any(|c| c.como_str() == "muerto") {
        return Err(RechazoAccion::JugadorMuerto);
    }
    // Quien va en el grupo de otro no elige adónde ir, tampoco el jugador.
    if mundo.lider_de(actor).is_some() {
        return Err(RechazoAccion::IntegranteDelGrupo);
    }
    if matches!(actual.ubicacion(), crate::UbicacionActor::EnColectivo(_)) {
        return Err(RechazoAccion::ActorIncorporado);
    }
    let lugar = mundo
        .ubicacion_actor(actor)
        .ok_or(RechazoAccion::ActorFueraDelEscenario)?;
    let mut vistos = BTreeSet::from([lugar]);
    let mut cola = VecDeque::from([lugar]);
    while let Some(l) = cola.pop_front() {
        for &vecino in mundo.lugares_transitables(l).unwrap_or(&[]) {
            if vistos.insert(vecino) {
                cola.push_back(vecino);
            }
        }
    }
    vistos.remove(&lugar);
    Ok(vistos.into_iter().collect())
}

/// Adonde puede ir una compañía: en sus barcos, a cualquier costa; a pie, a los
/// lugares vecinos y a los que conoce quien la lleva.
pub fn destinos_de_compania(mundo: &Mundo, c: crate::IdColectivo) -> Vec<IdLugar> {
    let Some(compania) = mundo.colectivo(c) else {
        return vec![];
    };
    let origen = compania.lugar();
    let agua = |l: IdLugar| {
        mundo
            .lugar(l)
            .is_some_and(|l| l.caracteristicas().any(|c| c.como_str() == "acuatico"))
    };
    let recorrer = |por_agua: bool| {
        let mut vistos = BTreeSet::from([origen]);
        let mut cola = VecDeque::from([origen]);
        while let Some(l) = cola.pop_front() {
            // En la costa se baja: no sigue por tierra con los barcos.
            if por_agua && l != origen && !agua(l) {
                continue;
            }
            let vecinos = if por_agua {
                mundo.lugares_conectados(l)
            } else {
                mundo.lugares_transitables(l)
            };
            for &v in vecinos.unwrap_or(&[]) {
                if (!por_agua || agua(l) || agua(v)) && vistos.insert(v) {
                    cola.push_back(v);
                }
            }
        }
        vistos
    };
    let conocidos = compania
        .lider()
        .and_then(|a| mundo.lugares_conocidos(a))
        .unwrap_or(&[]);
    let vecinos = mundo.lugares_transitables(origen).unwrap_or(&[]);
    let mut destinos = recorrer(true);
    destinos.extend(
        recorrer(false)
            .into_iter()
            .filter(|l| conocidos.contains(l) || vecinos.contains(l)),
    );
    destinos.retain(|&l| {
        l != origen && !lugar_oculto(mundo, l) && mundo.lugar(l).is_some_and(|l| !l.es_region())
    });
    destinos.into_iter().collect()
}

/// Destinos ofrecidos al jugador; el grafo usado para construir rutas no se filtra.
pub fn destinos_seleccionables_jugador(mundo: &Mundo) -> Result<Vec<IdLugar>, RechazoAccion> {
    let actor = mundo.actor_jugador();
    let alcanzables = destinos_disponibles(mundo, actor)?;
    let mut permitidos = BTreeSet::new();
    // Los lugares ocultos forman parte del recorrido, pero no interrumpen
    // la vecindad visible: se puede elegir la salida al otro lado del paso.
    let origen = mundo.ubicacion_grupo();
    let mut vistos = BTreeSet::from([origen]);
    let mut pendientes = VecDeque::from([origen]);
    while let Some(actual) = pendientes.pop_front() {
        for &vecino in mundo.lugares_transitables(actual).unwrap_or(&[]) {
            if !vistos.insert(vecino) {
                continue;
            }
            if lugar_oculto(mundo, vecino) {
                pendientes.push_back(vecino);
            } else {
                permitidos.insert(vecino);
            }
        }
    }
    for viajero in std::iter::once(actor).chain(mundo.grupo().integrantes().iter().copied()) {
        permitidos.extend(
            mundo
                .lugares_conocidos(viajero)
                .unwrap_or(&[])
                .iter()
                .copied(),
        );
    }
    Ok(alcanzables
        .into_iter()
        .filter(|lugar| permitidos.contains(lugar) && !lugar_oculto(mundo, *lugar))
        .collect())
}

fn lugar_oculto(mundo: &Mundo, id: IdLugar) -> bool {
    mundo
        .lugar(id)
        .is_some_and(|l| l.caracteristicas().any(|c| c.como_str() == "oculto"))
}

// Claves de presentación neutrales que el frontend ya asocia a su arte local.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ClaveEscena {
    ViajeMarcha,
    ViajeObstaculo,
    ViajeRumboIncierto,
    ViajeLlegada,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RolPresentacion {
    Apertura,
    Deliberacion,
    Compromiso,
    PlanteamientoSituacion,
    DesarrolloSituacion,
    DesenlaceSituacion,
    Replanteamiento,
    Conclusion,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RegistroProyecto {
    Proposito,
    Propuesta,
    Compromiso,
    Subobjetivo,
    Interpretacion,
    Replanteamiento,
}
