//! Posiciones iniciales de cada ficha. Transitorio: es la colocación de las
//! recetas actuales, que la etapa 4 reemplaza por la colocación por papel.
use super::super::*;
use super::plano::{Plano, Zona};
use super::recetas::{Receta, RecetaLegado};

/// Arma las fichas del grupo, del objetivo y de los defensores en las
/// casillas de hoy, y limpia el terreno donde no se pueda pisar.
pub(super) fn colocar_legado(
    plano: &mut Plano,
    mundo: &Mundo,
    grupo: &[IdActor],
    objetivo: Option<IdActor>,
    defensores: &[IdActor],
    receta: Receta,
) -> Result<Vec<Ficha>, ErrorEncuentro> {
    let mut fichas = Vec::new();
    let mut vistos = BTreeSet::new();
    for (i, actor) in grupo
        .iter()
        .chain(objetivo.iter())
        .chain(defensores)
        .copied()
        .enumerate()
    {
        if !vistos.insert(actor) {
            return Err("Actor repetido en el encuentro".into());
        }
        let a = mundo.actor(actor).ok_or("Actor inexistente")?;
        if mundo.ubicacion_actor(actor) != Some(mundo.ubicacion_grupo()) {
            return Err("participante fuera del Lugar".into());
        }
        let tiene = |c: &str| a.caracteristicas().any(|v| v.como_str() == c);
        if tiene("muerto") {
            return Err("participante muerto".into());
        }
        let aliado = i < grupo.len();
        let posicion = if aliado {
            Posicion {
                z: 1,
                x: 2 + (i / 13) as u16,
                y: 2 + (i % 13) as u16,
            }
        } else if i == grupo.len() && objetivo.is_some() {
            Posicion { z: 1, x: 27, y: 8 }
        } else if receta == Receta::Legado(RecetaLegado::Campamento) {
            let j = i - grupo.len() - usize::from(objetivo.is_some());
            Posicion {
                z: 1,
                x: 23 + (j % 3) as u16,
                y: 4 + 4 * (j / 3) as u16,
            }
        } else {
            Posicion {
                z: 1,
                x: 17 + (i - grupo.len() - usize::from(objetivo.is_some())) as u16,
                y: 8,
            }
        };
        if posicion.x >= plano.ancho - 1 {
            return Err("demasiados defensores".into());
        }
        // Donde la receta dejó muro o hueco, la ficha necesita suelo.
        let pisable = plano.celda(Posicion { z: 0, ..posicion }) == Some(Celda::Suelo)
            && plano.celda(posicion) == Some(Celda::Aire);
        if !pisable {
            plano.rellenar(Zona::casilla(posicion.x, posicion.y), Celda::Suelo);
        }
        fichas.push(Ficha {
            id: IdFicha(i as u16),
            cautivo: false,
            actor,
            posicion,
            aliado,
            golpes: if tiene("incapacitado") {
                2
            } else if tiene("herido") {
                1
            } else {
                0
            },
            ataque: if tiene("fuerte") { 2 } else { 0 },
            defensa: if tiene("agil") { 2 } else { 0 },
            orgulloso: tiene("orgulloso"),
            salio: false,
            transportado_por: None,
        });
    }
    if receta == Receta::Legado(RecetaLegado::DosAlturas) {
        // Los defensores esperan arriba, en la plataforma.
        for (j, ficha) in fichas.iter_mut().filter(|f| !f.aliado).enumerate() {
            ficha.posicion = Posicion {
                x: 24 + j as u16,
                y: 7 + j as u16,
                z: 4,
            };
        }
    }
    Ok(fichas)
}

/// El objeto que se viene a robar, en `posicion`, con suelo debajo.
pub(super) fn colocar_botin(
    encuentro: &mut Encuentro,
    mundo: &Mundo,
    objeto: IdObjeto,
    posicion: Posicion,
) -> Result<(), ErrorEncuentro> {
    if posicion.x < encuentro.ancho && posicion.y < encuentro.alto {
        encuentro.celdas[usize::from(posicion.y * encuentro.ancho + posicion.x)] = Celda::Suelo;
    }
    encuentro.botin = Some(Botin {
        ubicacion_inicial: mundo
            .destino_ubicacion(ExtremoRelacion::Objeto(objeto))
            .ok_or("objeto sin ubicación")?,
        objeto,
        posicion,
        portador: None,
        fuera: false,
    });
    Ok(())
}
