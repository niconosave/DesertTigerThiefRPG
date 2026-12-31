//! Los asedios en curso: una compañía rodea una ciudad y el tiempo pasa por
//! tramos (diseño «eventos en el mundo», §5). Acá está lo que vale para
//! cualquiera; qué decide cada bando y el dado son de los eventos.
use super::*;
use crate::{Duracion, LoteOperaciones};

/// Lo que dura un tramo.
const TRAMO: u32 = 10;
/// Cuándo empieza el hambre y cuándo no queda nada.
const HAMBRE: i64 = 20;
const AGOTAMIENTO: i64 = 40;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FinAsedio {
    Tomada,
    Rendida,
    /// Se fueron, o se quedaron sin quien los lleve.
    Resiste,
}
impl FinAsedio {
    pub const TODOS: [Self; 3] = [Self::Tomada, Self::Rendida, Self::Resiste];
    /// Cómo terminó, en palabras.
    pub fn como(self) -> &'static str {
        match self {
            Self::Tomada => "con la caída de la ciudad",
            Self::Rendida => "con la rendición de la ciudad",
            Self::Resiste => "sin tomar la ciudad",
        }
    }
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Asedio {
    colectivo: IdColectivo,
    quien: IdActor,
    ordena: IdActor,
    lugar: IdLugar,
    nombre: IdNombreEvento,
    desde: Fecha,
    /// Sin él, todavía no empezó.
    proximo: Option<Fecha>,
    fin: Option<FinAsedio>,
}
impl Asedio {
    pub fn colectivo(&self) -> IdColectivo {
        self.colectivo
    }
    /// El que lo lleva.
    pub fn quien(&self) -> IdActor {
        self.quien
    }
    /// Para quién es la ciudad, si cae.
    pub fn ordena(&self) -> IdActor {
        self.ordena
    }
    pub fn lugar(&self) -> IdLugar {
        self.lugar
    }
    pub fn desde(&self) -> Fecha {
        self.desde
    }
    pub fn empezo(&self) -> bool {
        self.proximo.is_some()
    }
    /// Cuándo toca decidir otra vez.
    pub fn proximo(&self) -> Option<Fecha> {
        self.proximo
    }
}
fn caracteristica(clave: &str) -> Result<Caracteristica, ErrorOperacionMundo> {
    Caracteristica::nueva(clave.into()).map_err(|_| ErrorOperacionMundo::EstadoGrupoInconsistente)
}
/// Una ciudad cambia de manos: todo lo que eso implica, sea por un asedio o por
/// otra cosa. El que gobernaba queda preso si está ahí.
pub fn cambiar_de_manos(mundo: &Mundo, lugar: IdLugar, nuevo: IdActor) -> Vec<OperacionMundo> {
    let gobierno = |crear, origen| {
        let (tipo, origen) = (TipoRelacion::Gobierna, ExtremoRelacion::Actor(origen));
        let (destino, mercancia) = (ExtremoRelacion::Lugar(lugar), None);
        if crear {
            OperacionMundo::CrearRelacion {
                tipo,
                origen,
                destino,
                mercancia,
            }
        } else {
            OperacionMundo::QuitarRelacion {
                tipo,
                origen,
                destino,
                mercancia,
            }
        }
    };
    let mut operaciones = vec![];
    for anterior in mundo.gobernantes(lugar) {
        if anterior == nuevo {
            continue;
        }
        operaciones.push(gobierno(false, anterior));
        if mundo.ubicacion_actor(anterior) == Some(lugar)
            && mundo.en_condiciones(anterior)
            && mundo.vive(nuevo)
        {
            operaciones.push(OperacionMundo::RegistrarCautiverio {
                actor: anterior,
                captor: nuevo,
            });
        }
    }
    if !mundo.gobernantes(lugar).any(|a| a == nuevo) {
        operaciones.push(gobierno(true, nuevo));
    }
    operaciones
}
impl Mundo {
    pub fn gobernantes(&self, lugar: IdLugar) -> impl Iterator<Item = IdActor> {
        self.relaciones()
            .iter()
            .filter_map(move |r| match (r.tipo(), r.extremos()) {
                (
                    TipoRelacion::Gobierna,
                    (ExtremoRelacion::Actor(a), ExtremoRelacion::Lugar(l)),
                ) if l == lugar => Some(a),
                _ => None,
            })
    }
    pub(super) fn vive(&self, a: IdActor) -> bool {
        self.actor(a)
            .is_some_and(|a| !a.caracteristicas().any(|c| c.como_str() == "muerto"))
    }
    pub(super) fn en_condiciones(&self, a: IdActor) -> bool {
        self.vive(a) && !self.preso(a)
    }
    pub fn hay_pacto(&self, a: IdActor, b: IdActor) -> bool {
        self.relaciones().iter().any(|r| {
            let (o, d) = r.extremos();
            r.tipo() == TipoRelacion::PactoCon
                && [(o, d), (d, o)]
                    .contains(&(ExtremoRelacion::Actor(a), ExtremoRelacion::Actor(b)))
        })
    }
    pub fn asedios(&self) -> impl Iterator<Item = &Asedio> {
        self.asedios.values()
    }
    pub fn asedio(&self, c: IdColectivo) -> Option<&Asedio> {
        self.asedios.get(&c)
    }
    /// El que lleva esa persona, o el que sufre ese lugar.
    pub fn asedio_de(&self, de: ExtremoRelacion) -> Option<&Asedio> {
        self.asedios().find(|a| {
            de == ExtremoRelacion::Actor(a.quien) || de == ExtremoRelacion::Lugar(a.lugar)
        })
    }
    /// Hace falta encabezar una compañía que esté ahí, y que la ciudad sea de
    /// otro.
    pub(super) fn asedio_nuevo(
        &self,
        quien: IdActor,
        lugar: IdLugar,
        nombre: IdNombreEvento,
        ordena: Option<IdActor>,
        desde: Fecha,
    ) -> Result<Asedio, ErrorOperacionMundo> {
        let imposible = ErrorOperacionMundo::AsedioImposible { quien, lugar };
        let Some(c) = self
            .colectivos()
            .iter()
            .find(|c| c.lider() == Some(quien) && c.lugar() == lugar)
        else {
            return Err(imposible);
        };
        // El que sirve a alguien lo hace en su nombre.
        let sirve_a = || {
            self.relaciones()
                .iter()
                .find_map(|r| match (r.tipo(), r.extremos()) {
                    (TipoRelacion::Sirviente, (o, ExtremoRelacion::Actor(d)))
                        if o == ExtremoRelacion::Actor(quien) =>
                    {
                        Some(d)
                    }
                    _ => None,
                })
        };
        let ordena = ordena.or_else(sirve_a).unwrap_or(quien);
        let de_otro = self.gobernantes(lugar).any(|g| g != ordena);
        if !de_otro || !self.en_condiciones(quien) {
            return Err(imposible);
        }
        Ok(Asedio {
            colectivo: c.id(),
            quien,
            ordena,
            lugar,
            nombre,
            desde,
            proximo: None,
            fin: None,
        })
    }
    /// Desde ahora el asedio ocurre, y queda como un evento en el mundo.
    pub fn empezar_asedio(&mut self, c: IdColectivo) -> Result<(), ErrorOperacionMundo> {
        let Some(a) = self.asedios.get(&c).cloned() else {
            return Ok(());
        };
        eventos_mundo::empezar(&mut self.eventos, a.nombre, a.desde)?;
        self.relaciones_por_evento
            .resize_with(self.eventos.len(), Vec::new);
        let evento = self
            .evento_llamado(a.nombre)
            .ok_or(ErrorOperacionMundo::EstadoGrupoInconsistente)?
            .id();
        let relacion = |tipo, destino| OperacionMundo::CrearRelacion {
            tipo,
            origen: ExtremoRelacion::Evento(evento),
            destino,
            mercancia: None,
        };
        let mut operaciones = vec![
            relacion(TipoRelacion::OcurreEn, ExtremoRelacion::Lugar(a.lugar)),
            relacion(TipoRelacion::OrdenadoPor, ExtremoRelacion::Actor(a.ordena)),
            relacion(TipoRelacion::ConducidoPor, ExtremoRelacion::Actor(a.quien)),
        ];
        operaciones.extend(
            self.gobernantes(a.lugar)
                .map(|g| relacion(TipoRelacion::DefendidoPor, ExtremoRelacion::Actor(g))),
        );
        operaciones.push(marca(a.lugar, "sitiado", true)?);
        self.aplicar_lote(LoteOperaciones { operaciones })?;
        if let Some(a) = self.asedios.get_mut(&c) {
            a.proximo = Some(mas_tarde(a.desde)?);
        }
        Ok(())
    }
    /// Pasó un tramo: la ciudad se gasta.
    pub fn pasar_tramo(&mut self, c: IdColectivo) -> Result<(), ErrorOperacionMundo> {
        let Some((desde, hoy, lugar)) = self
            .asedios
            .get(&c)
            .and_then(|a| Some((a.desde, a.proximo?, a.lugar)))
        else {
            return Ok(());
        };
        let dias = hoy.ordinal() as i64 - desde.ordinal() as i64;
        let mut operaciones = vec![];
        for (cuando, clave) in [(HAMBRE, "hambriento"), (AGOTAMIENTO, "agotado")] {
            if dias >= cuando {
                operaciones.push(marca(lugar, clave, true)?);
            }
        }
        if !operaciones.is_empty() {
            self.aplicar_lote(LoteOperaciones { operaciones })?;
        }
        if let Some(a) = self.asedios.get_mut(&c) {
            a.proximo = Some(mas_tarde(hoy)?);
        }
        Ok(())
    }
    /// Si ya no puede seguir, cómo terminó.
    pub fn fin_de_asedio(&self, c: IdColectivo) -> Option<FinAsedio> {
        let a = self.asedios.get(&c)?;
        if a.fin.is_some() {
            return a.fin;
        }
        if self.gobernantes(a.lugar).any(|g| g == a.ordena) {
            return Some(FinAsedio::Tomada);
        }
        let sigue = self
            .colectivo(c)
            .is_some_and(|c| c.lugar() == a.lugar && c.lider() == Some(a.quien))
            && self.en_condiciones(a.quien)
            && self.en_condiciones(a.ordena)
            && self.viaje(ExtremoRelacion::Colectivo(c)).is_none()
            && !self
                .gobernantes(a.lugar)
                .any(|g| self.hay_pacto(g, a.ordena))
            && (!a.empezo()
                || self
                    .evento_llamado(a.nombre)
                    .is_some_and(|e| e.fin().is_none()));
        (!sigue).then_some(FinAsedio::Resiste)
    }
    /// Se termina: la ciudad cambia de manos, o los que asediaban se vuelven.
    pub fn terminar_asedio(
        &mut self,
        c: IdColectivo,
        fin: FinAsedio,
        hoy: Fecha,
    ) -> Result<(), ErrorOperacionMundo> {
        let Some(a) = self.asedios.remove(&c) else {
            return Ok(());
        };
        if !a.empezo() {
            return Ok(());
        }
        let mut operaciones = ["sitiado", "hambriento", "agotado"]
            .into_iter()
            .map(|k| marca(a.lugar, k, false))
            .collect::<Result<Vec<_>, _>>()?;
        let viajero = ExtremoRelacion::Colectivo(c);
        if fin != FinAsedio::Resiste {
            operaciones.extend(cambiar_de_manos(self, a.lugar, a.ordena));
        } else if self.viaje(viajero).is_none()
            && self.colectivo(c).is_some_and(|c| c.lugar() == a.lugar)
            && let Some(destino) = self.ubicacion_actor(a.ordena).filter(|l| *l != a.lugar)
        {
            operaciones.push(OperacionMundo::EmprenderViaje {
                viajero,
                destino,
                desde: hoy,
            });
        }
        eventos_mundo::terminar(&mut self.eventos, a.nombre, hoy, Some(fin.como().into()));
        self.aplicar_lote(LoteOperaciones { operaciones })?;
        Ok(())
    }
}
pub(super) fn marca(
    lugar: IdLugar,
    clave: &str,
    presente: bool,
) -> Result<OperacionMundo, ErrorOperacionMundo> {
    Ok(OperacionMundo::CambiarCaracteristicaElemento {
        elemento: ExtremoRelacion::Lugar(lugar),
        caracteristica: caracteristica(clave)?,
        presente,
    })
}
fn mas_tarde(desde: Fecha) -> Result<Fecha, ErrorOperacionMundo> {
    desde
        .sumar(Duracion::desde_dias(TRAMO))
        .map_err(|_| ErrorOperacionMundo::EstadoGrupoInconsistente)
}
impl Asedio {
    pub(super) fn decidir(&mut self, fin: FinAsedio) {
        self.fin = Some(fin);
    }
}
