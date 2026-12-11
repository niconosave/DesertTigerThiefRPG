//! Quién está en la pelea (contrato 15, 4.7 y 4.14): los actores del lugar
//! y su relación con el responsable de la misión, y los guardias y
//! sirvientes genéricos que paga su fortuna. Cada actor pasa por una lista
//! ordenada de reglas de presencia; la primera que decide, gana.
use super::super::*;
use super::analisis::Custodia;
use super::mision::{self, Mision, SituacionMision, relaciones};
use super::vocabulario::{SABE_PELEAR, TAMANOS_DE_TESORO, TESORO};
use crate::{IdLugar, TipoRelacion};

/// Qué hace en el encuentro.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Papel {
    /// Pelea para defender al responsable.
    Defensor,
    /// Estaba ahí y no pelea: ve, grita y huye.
    Presente,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Participante {
    pub identidad: Identidad,
    pub papel: Papel,
    /// El responsable de la misión.
    pub jefe: bool,
    /// Su guardia personal (`GuardiaDe` el responsable): siempre junto a él.
    pub escolta: bool,
}

/// Cuánta gente puede pagar el responsable: sale de su tesoro más grande.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Fortuna {
    Ninguna,
    Modesta,
    Regular,
    Grande,
}

/// Guardias y sirvientes genéricos de cada fortuna.
const GENERICOS: &[(Fortuna, u8, u8)] = &[
    (Fortuna::Modesta, 2, 2),
    (Fortuna::Regular, 5, 5),
    (Fortuna::Grande, 8, 8),
];

/// La fortuna de `actor`: la de su tesoro más grande, entre los objetos con
/// `tesoro` que le pertenecen.
pub(super) fn fortuna(mundo: &Mundo, actor: IdActor) -> Fortuna {
    relaciones(
        mundo,
        ExtremoRelacion::Actor(actor),
        TipoRelacion::PerteneceA,
    )
    .filter(|r| r.destino() == ExtremoRelacion::Actor(actor))
    .filter_map(|r| match r.origen() {
        ExtremoRelacion::Objeto(o) => mundo.objeto(o),
        _ => None,
    })
    .filter(|o| o.caracteristicas().any(|c| c.como_str() == TESORO))
    .map(|o| {
        TAMANOS_DE_TESORO
            .iter()
            .find(|(clave, _)| o.caracteristicas().any(|c| c.como_str() == *clave))
            .map_or(Fortuna::Modesta, |(_, f)| *f)
    })
    .max()
    .unwrap_or(Fortuna::Ninguna)
}

/// Los genéricos que paga `fortuna`: primero los guardias, que pelean, y
/// después los sirvientes.
fn genericos(fortuna: Fortuna) -> impl Iterator<Item = Participante> {
    let (guardias, sirvientes) = GENERICOS
        .iter()
        .find(|(f, ..)| *f == fortuna)
        .map_or((0, 0), |(_, g, s)| (*g, *s));
    let de = |clase, papel, cuantos| {
        (1..=cuantos).map(move |numero| Participante {
            identidad: Identidad::Generico { clase, numero },
            papel,
            jefe: false,
            escolta: false,
        })
    };
    de(ClaseGenerico::Guardia, Papel::Defensor, guardias).chain(de(
        ClaseGenerico::Sirviente,
        Papel::Presente,
        sirvientes,
    ))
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
                identidad: Identidad::Actor(actor),
                papel,
                jefe: contexto.responsable == Some(actor),
                escolta: contexto.hacia_el_responsable(actor, TipoRelacion::GuardiaDe),
            },
            posible,
        ));
    }
    // Un jefe muerto ya no le paga a nadie.
    if let Some(r) = contexto.responsable
        && mundo
            .actor(r)
            .is_some_and(|a| !a.caracteristicas().any(|c| c.como_str() == "muerto"))
    {
        presentes.extend(genericos(fortuna(mundo, r)).map(|p| (p, true)));
    }
    // Hasta 32 fichas con el grupo y el cautivo: se descartan primero los
    // sirvientes genéricos, después los guardias genéricos, después los
    // posibles y por último los de mayor id.
    let lugar =
        MAXIMO_FICHAS.saturating_sub(situacion.grupo.len() + usize::from(cautivo.is_some()));
    while presentes.len() > lugar {
        let k = presentes
            .iter()
            .enumerate()
            .max_by_key(|(_, (p, posible))| (orden_de_descarte(p.identidad), *posible, p.identidad))
            .map(|(k, _)| k)
            .ok_or("sin participantes que descartar")?;
        presentes.remove(k);
    }
    Ok(presentes.into_iter().map(|(p, _)| p).collect())
}

/// Lo que activa los roles del tesoro y del calabozo en el lugar.
pub(super) fn custodia(mundo: &Mundo, lugar: IdLugar, jefe: Option<IdActor>) -> Custodia {
    let objeto_tesoro = mundo.objetos().iter().any(|o| {
        mundo.ubicacion_objeto(o.id()) == Some(lugar)
            && o.caracteristicas().any(|c| c.como_str() == TESORO)
    });
    let Some(jefe) = jefe else {
        return Custodia {
            tesoro: objeto_tesoro,
            prisioneros: false,
        };
    };
    let prisionero = |a: IdActor| {
        [TipoRelacion::PrisioneroDe, TipoRelacion::EsclavoDe]
            .into_iter()
            .flat_map(|tipo| relaciones(mundo, ExtremoRelacion::Actor(a), tipo))
            .any(|r| {
                r.origen() == ExtremoRelacion::Actor(a)
                    && r.destino() == ExtremoRelacion::Actor(jefe)
            })
    };
    Custodia {
        tesoro: objeto_tesoro || fortuna(mundo, jefe) != Fortuna::Ninguna,
        prisioneros: mundo
            .actores_en_lugar(lugar)
            .into_iter()
            .flatten()
            .any(|a| prisionero(a.id())),
    }
}

/// El que tiene el número mayor se descarta antes.
fn orden_de_descarte(identidad: Identidad) -> u8 {
    match identidad {
        Identidad::Generico {
            clase: ClaseGenerico::Sirviente,
            ..
        } => 2,
        Identidad::Generico {
            clase: ClaseGenerico::Guardia,
            ..
        } => 1,
        Identidad::Actor(_) => 0,
    }
}
