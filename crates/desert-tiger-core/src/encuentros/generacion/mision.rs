//! Lo que el grupo vino a hacer y quién lo defiende (contrato 15, 4.1).
use super::super::*;
use crate::{IdLugar, IdObjeto, Relacion, TipoRelacion};

/// Lo que el grupo vino a hacer.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Mision {
    Matar(IdActor),
    Rescatar(IdActor),
    Robar(IdObjeto),
}

/// La hora a la que llega el grupo, por ahora siempre la misma: las 15, de
/// tarde (contrato 15, 4.17). La hora 0 es la medianoche.
pub const HORA_DE_LLEGADA: u8 = 15;

/// Las franjas del día (contrato 15, 4.17).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Franja {
    /// De 21 a 5.
    Noche,
    /// De 5 a 7: la gente se levanta antes de ir a trabajar.
    Madrugada,
    /// De 7 a 12.
    Manana,
    /// De 12 a 18.
    Tarde,
    /// De 18 a 21.
    Anochecer,
}

impl Franja {
    pub const TODAS: [Franja; 5] = [
        Franja::Noche,
        Franja::Madrugada,
        Franja::Manana,
        Franja::Tarde,
        Franja::Anochecer,
    ];
    pub fn de_hora(hora: u8) -> Self {
        match hora % 24 {
            5..=6 => Self::Madrugada,
            7..=11 => Self::Manana,
            12..=17 => Self::Tarde,
            18..=20 => Self::Anochecer,
            _ => Self::Noche,
        }
    }
    /// Una hora de la franja, para elegirla en el menú de desarrollo.
    pub fn hora(self) -> u8 {
        match self {
            Self::Noche => 1,
            Self::Madrugada => 6,
            Self::Manana => 9,
            Self::Tarde => HORA_DE_LLEGADA,
            Self::Anochecer => 19,
        }
    }
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Noche => "noche",
            Self::Madrugada => "madrugada",
            Self::Manana => "mañana",
            Self::Tarde => "tarde",
            Self::Anochecer => "anochecer",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SituacionMision {
    pub lugar: IdLugar,
    /// El jugador y los integrantes vivos del grupo, en ese orden.
    pub grupo: Vec<IdActor>,
    pub mision: Mision,
    /// La hora del encuentro, de 0 a 23 (contrato 15, 4.17).
    pub hora: u8,
}

/// Relaciones de un tipo que tocan a `extremo`, por orden de id.
pub(super) fn relaciones(
    mundo: &Mundo,
    extremo: ExtremoRelacion,
    tipo: TipoRelacion,
) -> impl Iterator<Item = &Relacion> + '_ {
    mundo
        .relaciones_de(extremo)
        .unwrap_or_default()
        .iter()
        .filter_map(|id| mundo.relacion(*id))
        .filter(move |r| r.tipo() == tipo)
}

/// Quien gobierna el lugar; el de menor id si hay más de uno.
pub(super) fn gobernante(mundo: &Mundo, lugar: IdLugar) -> Option<IdActor> {
    relaciones(mundo, ExtremoRelacion::Lugar(lugar), TipoRelacion::Gobierna)
        .filter(|r| r.destino() == ExtremoRelacion::Lugar(lugar))
        .filter_map(|r| match r.origen() {
            ExtremoRelacion::Actor(a) => Some(a),
            _ => None,
        })
        .min()
}

/// Quienes gobiernan el lugar o un lugar que lo abarca, del más cercano al
/// más lejano, sin los muertos (contrato 15, 4.16).
pub(super) fn gobernantes(mundo: &Mundo, lugar: IdLugar) -> Vec<IdActor> {
    let vivo = |a: &IdActor| {
        mundo
            .actor(*a)
            .is_some_and(|a| !a.caracteristicas().any(|c| c.como_str() == "muerto"))
    };
    let mut vistos = BTreeSet::from([lugar]);
    let mut nivel = vec![lugar];
    let mut todos = vec![];
    while !nivel.is_empty() {
        let mut arriba = vec![];
        for l in nivel {
            todos.extend(gobernante(mundo, l).filter(vivo));
            arriba.extend(
                relaciones(mundo, ExtremoRelacion::Lugar(l), TipoRelacion::Abarca)
                    .filter(|r| r.destino() == ExtremoRelacion::Lugar(l))
                    .filter_map(|r| match r.origen() {
                        ExtremoRelacion::Lugar(p) => Some(p),
                        _ => None,
                    })
                    .filter(|p| vistos.insert(*p)),
            );
        }
        arriba.sort();
        nivel = arriba;
    }
    todos.dedup();
    todos
}

/// Misiones que el mundo admite en el lugar del grupo, ordenadas (contrato
/// 15, 4.1). Las condiciones del jugador (estar cautivo, en un colectivo,
/// incapacitado) las mira la app.
pub fn misiones_posibles(mundo: &Mundo, grupo: &[IdActor]) -> Vec<Mision> {
    let lugar = mundo.ubicacion_grupo();
    let cautivo = |a: IdActor| {
        [TipoRelacion::PrisioneroDe, TipoRelacion::EsclavoDe]
            .into_iter()
            .flat_map(|tipo| relaciones(mundo, ExtremoRelacion::Actor(a), tipo))
            .any(|r| r.origen() == ExtremoRelacion::Actor(a))
    };
    let prisionero = |a: IdActor| {
        relaciones(mundo, ExtremoRelacion::Actor(a), TipoRelacion::PrisioneroDe)
            .any(|r| r.origen() == ExtremoRelacion::Actor(a))
    };
    let mut misiones: Vec<Mision> = vec![];
    for a in mundo.actores_en_lugar(lugar).into_iter().flatten() {
        if grupo.contains(&a.id()) || a.caracteristicas().any(|c| c.como_str() == "muerto") {
            continue;
        }
        // A un prisionero se lo rescata, no se lo ataca.
        if prisionero(a.id()) {
            misiones.push(Mision::Rescatar(a.id()));
            continue;
        }
        misiones.push(Mision::Matar(a.id()));
        if cautivo(a.id()) {
            misiones.push(Mision::Rescatar(a.id()));
        }
    }
    for o in mundo.objetos() {
        let id = o.id();
        let llevado_por_el_grupo = matches!(
            mundo.destino_ubicacion(ExtremoRelacion::Objeto(id)),
            Some(ExtremoRelacion::Actor(a)) if grupo.contains(&a)
        );
        if mundo.ubicacion_objeto(id) == Some(lugar)
            && o.caracteristicas()
                .any(|c| c.como_str() == super::vocabulario::TESORO)
            && !llevado_por_el_grupo
        {
            misiones.push(Mision::Robar(id));
        }
    }
    misiones.sort();
    misiones
}

/// El señor de la casa de `actor` en el lugar: si es guardia o sirviente de
/// alguien que está ahí, se sube por esas relaciones hasta quien no sirve a
/// nadie del lugar (diseño, 3.2, «El señor de la casa»).
fn senor(mundo: &Mundo, lugar: IdLugar, actor: IdActor) -> IdActor {
    let mut actual = actor;
    let mut vistos = BTreeSet::from([actor]);
    while let Some(arriba) = [TipoRelacion::GuardiaDe, TipoRelacion::Sirviente]
        .into_iter()
        .flat_map(|tipo| relaciones(mundo, ExtremoRelacion::Actor(actual), tipo))
        .filter(|r| r.origen() == ExtremoRelacion::Actor(actual))
        .filter_map(|r| match r.destino() {
            ExtremoRelacion::Actor(a) => Some(a),
            _ => None,
        })
        .filter(|a| mundo.ubicacion_actor(*a) == Some(lugar))
        .min()
    {
        if !vistos.insert(arriba) {
            break;
        }
        actual = arriba;
    }
    actual
}

/// Quien defiende la misión y manda a los suyos: el señor de la casa del
/// blanco, del captor o del custodio.
pub fn responsable(mundo: &Mundo, situacion: &SituacionMision) -> Option<IdActor> {
    directo(mundo, situacion).map(|a| senor(mundo, situacion.lugar, a))
}

/// El blanco, el captor o el custodio, antes de subir a su señor.
fn directo(mundo: &Mundo, situacion: &SituacionMision) -> Option<IdActor> {
    match situacion.mision {
        Mision::Matar(a) => Some(a),
        Mision::Rescatar(a) => [TipoRelacion::PrisioneroDe, TipoRelacion::EsclavoDe]
            .into_iter()
            .flat_map(|tipo| relaciones(mundo, ExtremoRelacion::Actor(a), tipo))
            .filter(|r| r.origen() == ExtremoRelacion::Actor(a))
            .min_by_key(|r| r.id())
            .and_then(|r| match r.destino() {
                ExtremoRelacion::Actor(captor) => Some(captor),
                _ => None,
            }),
        Mision::Robar(o) => relaciones(mundo, ExtremoRelacion::Objeto(o), TipoRelacion::LlevadoPor)
            .filter(|r| r.origen() == ExtremoRelacion::Objeto(o))
            .find_map(|r| match r.destino() {
                ExtremoRelacion::Actor(a) => Some(a),
                _ => None,
            })
            .or_else(|| gobernante(mundo, situacion.lugar)),
    }
}
