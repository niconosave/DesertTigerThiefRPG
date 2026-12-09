//! Quién está en la pelea (contrato 15, 4.7): los actores del lugar y su
//! relación con el responsable de la misión. Cada candidato pasa por una
//! lista ordenada de reglas de presencia; la primera que decide, gana.
use super::super::*;
use super::mision::{self, Mision, SituacionMision, relaciones};
use super::vocabulario::SABE_PELEAR;
use crate::TipoRelacion;

/// Qué hace en el encuentro.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Papel {
    /// Pelea para defender al responsable.
    Defensor,
    /// Estaba ahí y no pelea. Hasta la etapa 6 no se agrega al encuentro.
    Presente,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Participante {
    pub actor: IdActor,
    pub papel: Papel,
    /// El responsable de la misión.
    pub jefe: bool,
}

/// Una de cada dos veces está un sirviente.
const PRESENCIA_SIRVIENTE: (usize, usize) = (1, 2);
/// Fichas como máximo en un encuentro.
const MAXIMO_FICHAS: usize = 32;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Presencia {
    Siempre(Papel),
    Posible(Papel),
}

/// Lo que las reglas necesitan saber.
struct ContextoPresencia<'a> {
    mundo: &'a Mundo,
    responsable: Option<IdActor>,
}

impl ContextoPresencia<'_> {
    /// Si `actor` tiene una relación `tipo` hacia el responsable.
    fn hacia_el_responsable(&self, actor: IdActor, tipo: TipoRelacion) -> bool {
        let Some(r) = self.responsable else {
            return false;
        };
        relaciones(self.mundo, ExtremoRelacion::Actor(actor), tipo).any(|rel| {
            rel.origen() == ExtremoRelacion::Actor(actor)
                && rel.destino() == ExtremoRelacion::Actor(r)
        })
    }
    fn tiene(&self, actor: IdActor, claves: &[&str]) -> bool {
        self.mundo
            .actor(actor)
            .is_some_and(|a| a.caracteristicas().any(|c| claves.contains(&c.como_str())))
    }
}

type ReglaPresencia = fn(&ContextoPresencia, IdActor) -> Option<Presencia>;

/// Las reglas, en orden. Una regla nueva (alguien `cobarde`, un niño, un
/// `EnemigoDe`) es una función más.
const REGLAS: &[ReglaPresencia] = &[es_responsable, es_guardia, es_sirviente];

fn es_responsable(c: &ContextoPresencia, actor: IdActor) -> Option<Presencia> {
    (c.responsable == Some(actor)).then_some(Presencia::Siempre(Papel::Defensor))
}

fn es_guardia(c: &ContextoPresencia, actor: IdActor) -> Option<Presencia> {
    c.hacia_el_responsable(actor, TipoRelacion::GuardiaDe)
        .then_some(Presencia::Siempre(Papel::Defensor))
}

fn es_sirviente(c: &ContextoPresencia, actor: IdActor) -> Option<Presencia> {
    if !c.hacia_el_responsable(actor, TipoRelacion::Sirviente) {
        return None;
    }
    Some(Presencia::Posible(if c.tiene(actor, SABE_PELEAR) {
        Papel::Defensor
    } else {
        Papel::Presente
    }))
}

/// Los que están en el encuentro además del grupo. En un rescate el cautivo
/// no es candidato: es una ficha del grupo, cautiva.
pub(crate) fn deducir_participantes(
    mundo: &Mundo,
    situacion: &SituacionMision,
    azar: &mut dyn FuenteAzar,
) -> Result<Vec<Participante>, ErrorEncuentro> {
    let contexto = ContextoPresencia {
        mundo,
        responsable: mision::responsable(mundo, situacion),
    };
    let cautivo = match situacion.mision {
        Mision::Rescatar(a) => Some(a),
        _ => None,
    };
    let mut candidatos: Vec<IdActor> = mundo
        .actores_en_lugar(situacion.lugar)
        .ok_or("lugar inexistente")?
        .filter(|a| !a.caracteristicas().any(|c| c.como_str() == "muerto"))
        .map(|a| a.id())
        .filter(|id| !situacion.grupo.contains(id) && Some(*id) != cautivo)
        .collect();
    candidatos.sort();
    // (participante, si era posible)
    let mut presentes: Vec<(Participante, bool)> = vec![];
    for actor in candidatos {
        let Some(presencia) = REGLAS.iter().find_map(|regla| regla(&contexto, actor)) else {
            continue;
        };
        let (papel, posible) = match presencia {
            Presencia::Siempre(p) => (p, false),
            Presencia::Posible(p) => {
                let (veces, de) = PRESENCIA_SIRVIENTE;
                if sortear(azar, de)? >= veces {
                    continue;
                }
                (p, true)
            }
        };
        presentes.push((
            Participante {
                actor,
                papel,
                jefe: contexto.responsable == Some(actor),
            },
            posible,
        ));
    }
    // Hasta 32 fichas con el grupo y el cautivo: se descartan primero los
    // posibles y después los de mayor id.
    let lugar =
        MAXIMO_FICHAS.saturating_sub(situacion.grupo.len() + usize::from(cautivo.is_some()));
    while presentes.len() > lugar {
        let k = presentes
            .iter()
            .enumerate()
            .max_by_key(|(_, (p, posible))| (*posible, p.actor))
            .map(|(k, _)| k)
            .ok_or("sin participantes que descartar")?;
        presentes.remove(k);
    }
    Ok(presentes.into_iter().map(|(p, _)| p).collect())
}
