//! Los eventos en el mundo: algo que ocurre y dura, lo vea alguien o no. Se
//! crean durante la partida y quedan (diseño «eventos en el mundo», §4). Su
//! nombre es del contenido; quiénes y dónde, relaciones.
use super::{ErrorOperacionMundo, Fecha, IdEvento, IdNombreEvento, Mundo};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FinEvento {
    pub fecha: Fecha,
    /// En palabras: «con una tregua».
    pub como: Option<String>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EventoMundo {
    id: IdEvento,
    nombre: IdNombreEvento,
    inicio: Fecha,
    fin: Option<FinEvento>,
}
impl IdEvento {
    pub fn indice(self) -> Option<usize> {
        usize::try_from(self.0).ok()
    }
}
impl IdNombreEvento {
    pub fn indice(self) -> Option<usize> {
        usize::try_from(self.0).ok()
    }
}
impl EventoMundo {
    pub fn id(&self) -> IdEvento {
        self.id
    }
    pub fn nombre(&self) -> IdNombreEvento {
        self.nombre
    }
    pub fn inicio(&self) -> Fecha {
        self.inicio
    }
    /// Sin él, todavía ocurre.
    pub fn fin(&self) -> Option<&FinEvento> {
        self.fin.as_ref()
    }
}
impl Mundo {
    pub fn eventos(&self) -> &[EventoMundo] {
        &self.eventos
    }
    pub fn evento(&self, id: IdEvento) -> Option<&EventoMundo> {
        self.eventos.get(id.indice()?)
    }
    /// El último que empezó con ese nombre.
    pub fn evento_llamado(&self, nombre: IdNombreEvento) -> Option<&EventoMundo> {
        self.eventos.iter().rev().find(|e| e.nombre == nombre)
    }
}
pub(super) fn empezar(
    eventos: &mut Vec<EventoMundo>,
    nombre: IdNombreEvento,
    hoy: Fecha,
) -> Result<Option<IdEvento>, ErrorOperacionMundo> {
    if eventos
        .iter()
        .any(|e| e.nombre == nombre && e.fin.is_none())
    {
        return Ok(None);
    }
    let id = IdEvento::desde_posicion(eventos.len())
        .map_err(|_| ErrorOperacionMundo::EstadoGrupoInconsistente)?;
    eventos.push(EventoMundo {
        id,
        nombre,
        inicio: hoy,
        fin: None,
    });
    Ok(Some(id))
}
pub(super) fn terminar(
    eventos: &mut [EventoMundo],
    nombre: IdNombreEvento,
    hoy: Fecha,
    como: Option<String>,
) -> Option<IdEvento> {
    let e = eventos
        .iter_mut()
        .find(|e| e.nombre == nombre && e.fin.is_none())?;
    e.fin = Some(FinEvento { fecha: hoy, como });
    Some(e.id)
}
