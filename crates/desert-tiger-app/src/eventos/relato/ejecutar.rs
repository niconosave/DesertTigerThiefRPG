//! Recorre un bloque: junta lo que se dice, cambia el mundo y para cuando hay
//! algo que mostrar.
use super::nombres::{Nombres, normalizar};
use super::{
    ANIMO, Bloque, Busqueda, Cambio, Clase, Comparacion, Condicion, Cuando, DIAS_PARA_PENSAR,
    Filtro, GANAS, Hecho, Instruccion as I, Intento, Mandado, Marcha, Otro, Parte, Quien, RIESGOS,
    Ref, Texto, Unidad,
};
use super::{ParteAccion, Verbo};
use crate::eventos::Decorado;
use crate::eventos::lua::Momento;
use desert_tiger_core::acciones::intervenciones::{ClasePunto, ContextoIntervencion};
use desert_tiger_core::azar::FuenteAzar;
use desert_tiger_core::{
    Caracteristica, Duracion, Encargo, ExtremoRelacion as E, Fecha, IdActor, IdColectivo, IdLugar,
    Mundo, OperacionMundo as Op, TipoRelacion as T, cambiar_de_manos,
};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::num::NonZeroUsize;

/// Un bloque que da más vueltas que esto sin mostrar nada está mal escrito.
const MAXIMO_PASOS: usize = 100_000;

/// Lo que los eventos recuerdan durante toda la partida.
#[derive(Clone, Debug, Default)]
pub(crate) struct Memoria {
    notas: BTreeMap<String, i64>,
    /// La última vez que pasó cada escena.
    escenas: BTreeMap<String, Fecha>,
    /// Los que esperan que pase un tiempo para seguir.
    esperas: Vec<Espera>,
    /// Cómo estaba cada uno la última vez que se miró, y lo que pasó desde
    /// entonces.
    antes: Option<(BTreeMap<IdActor, u8>, BTreeSet<IdActor>)>,
    hechos: Vec<(Hecho, IdActor)>,
    /// Los que ya estaban muertos al empezar.
    muertos: Option<BTreeSet<IdActor>>,
    /// Cómo terminó la partida, si un evento la terminó.
    pub desenlace: Option<Desenlace>,
    /// Qué evento ya atendió qué hecho.
    atendidos: BTreeSet<(String, Hecho, IdActor)>,
    /// Hasta cuándo no se vuelve a pensar en cada motivo.
    pensados: BTreeMap<String, Fecha>,
    /// El día que se está mirando, si el turno viene atrasado.
    pub dia: Option<Fecha>,
}
#[derive(Clone, Debug)]
pub(crate) struct Desenlace {
    pub titulo: String,
    pub gana: bool,
}
#[derive(Clone, Debug)]
struct Espera {
    evento: String,
    estado: Estado,
    desde: Fecha,
    n: i64,
    unidad: Unidad,
}
/// Cuán herido está, sin contar a los muertos.
fn heridas(mundo: &Mundo) -> BTreeMap<IdActor, u8> {
    mundo
        .actores()
        .iter()
        .filter_map(|a| {
            let tiene = |t: &str| a.caracteristicas().any(|c| c.como_str() == t);
            let grado = if tiene("muerto") {
                0
            } else if tiene("incapacitado") {
                2
            } else {
                u8::from(tiene("herido"))
            };
            (grado > 0).then_some((a.id(), grado))
        })
        .collect()
}
fn muertos(mundo: &Mundo) -> BTreeSet<IdActor> {
    mundo
        .actores()
        .iter()
        .filter(|a| a.caracteristicas().any(|c| c.como_str() == "muerto"))
        .map(|a| a.id())
        .collect()
}
fn presos(mundo: &Mundo) -> BTreeSet<IdActor> {
    mundo
        .actores()
        .iter()
        .map(|a| a.id())
        .filter(|&a| mundo.preso(a))
        .collect()
}
impl Memoria {
    /// Anota quién quedó peor desde la última vez.
    pub fn mirar_hechos(&mut self, mundo: &Mundo) {
        let (h, p) = (heridas(mundo), presos(mundo));
        if let Some((heridas, presos)) = &self.antes {
            self.hechos = h
                .iter()
                .filter(|(a, g)| heridas.get(a).is_none_or(|x| x < *g))
                .map(|(&a, _)| (Hecho::QuedaHerido, a))
                .chain(p.difference(presos).map(|&a| (Hecho::CaePreso, a)))
                .collect();
        }
        self.muertos.get_or_insert_with(|| muertos(mundo));
        // Una muerte pasa una sola vez en la partida.
        self.atendidos.retain(|(_, h, _)| *h == Hecho::Muere);
        self.antes = Some((h, p));
    }
    /// El que se curó o quedó libre puede volver a caer. Al empezar la partida,
    /// anota cómo está cada uno.
    pub fn olvidar_curados(&mut self, mundo: &Mundo) {
        let (h, p) = (heridas(mundo), presos(mundo));
        self.muertos.get_or_insert_with(|| muertos(mundo));
        let Some((heridas, presos)) = &mut self.antes else {
            self.antes = Some((h, p));
            return;
        };
        heridas.retain(|a, _| h.contains_key(a));
        for (a, g) in heridas {
            *g = (*g).min(h[a]);
        }
        presos.retain(|a| p.contains(a));
    }
    /// Algún evento que esperaba y al que le llegó el momento. Los que ya no
    /// tienen sentido se olvidan.
    /// Las notas del mundo que están puestas.
    pub(super) fn notas_puestas(&self) -> impl Iterator<Item = &str> {
        self.notas
            .iter()
            .filter(|(_, n)| **n != 0)
            .map(|(k, _)| k.as_str())
    }
    pub(super) fn vio(&self, bloque: &str, escena: &str) -> bool {
        self.escenas
            .contains_key(&claves_de_escena(bloque, escena)[0])
    }
    pub fn despertar<'c>(
        &mut self,
        mundo: &Mundo,
        bloque: impl Fn(&str) -> Option<&'c Bloque>,
    ) -> Option<(String, Estado)> {
        let esperas = std::mem::take(&mut self.esperas);
        let vigentes: Vec<_> = esperas
            .into_iter()
            .filter(|e| {
                bloque(&e.evento).is_some_and(|b| {
                    Mirada {
                        mundo,
                        memoria: self,
                        notas: &e.estado.notas,
                        papeles: &e.estado.papeles,
                    }
                    .cumple(&b.mientras)
                })
            })
            .collect();
        self.esperas = vigentes;
        let i = self
            .esperas
            .iter()
            .position(|e| pasaron(e.desde, mundo.fecha(), e.n, e.unidad))?;
        let e = self.esperas.remove(i);
        Some((e.evento, e.estado))
    }
    pub fn esperar(
        &mut self,
        evento: String,
        estado: Estado,
        desde: Fecha,
        n: i64,
        unidad: Unidad,
    ) {
        self.esperas.push(Espera {
            evento,
            estado,
            desde,
            n,
            unidad,
        });
    }
}
#[derive(Clone, Debug)]
struct Vuelta {
    papel: usize,
    quedan: VecDeque<E>,
}
/// Por dónde va un bloque.
#[derive(Clone, Debug)]
pub(crate) struct Estado {
    papeles: Vec<Option<E>>,
    notas: BTreeMap<String, i64>,
    donde: usize,
    escena: usize,
    /// A dónde vuelve cada «hacer», cuántas repeticiones había abiertas y en qué
    /// escena estaba.
    llamadas: Vec<(usize, usize, usize)>,
    vueltas: Vec<Vuelta>,
    momentos: Vec<Momento>,
    ultimo: Option<Momento>,
    decorado: Decorado,
    /// Si el jugador lo ve.
    pub visible: bool,
    /// Se puso en lugar de la acción: no ocurre.
    pub impide: bool,
}
pub(crate) enum Parada {
    Mostrar {
        titulo: String,
        momentos: Vec<Momento>,
        /// El número de cada opción en el bloque, y su texto.
        opciones: Vec<(usize, String)>,
    },
    /// Sigue cuando pase ese tiempo.
    Esperar(i64, Unidad),
    /// Pelean, y sigue con `Bloque::pelear`.
    Combatir(Pelea),
    Fin,
}
/// Los que pelean, además del grupo del jugador.
#[derive(Clone, Debug)]
pub(crate) struct Pelea {
    pub jefe: IdActor,
    pub otros: Vec<IdActor>,
    pub soldados: u8,
    pub aliados: Vec<IdActor>,
    pub guardias: u8,
    pub a_muerte: bool,
}
pub(super) fn claves_de_escena(bloque: &str, escena: &str) -> [String; 2] {
    let e = normalizar(escena);
    [format!("{} / {e}", normalizar(bloque)), e]
}
/// Con qué se responden las preguntas.
struct Mirada<'a> {
    mundo: &'a Mundo,
    memoria: &'a Memoria,
    notas: &'a BTreeMap<String, i64>,
    papeles: &'a [Option<E>],
}
fn actor(e: E) -> Result<IdActor, String> {
    match e {
        E::Actor(a) => Ok(a),
        _ => Err("eso solo le puede pasar a una persona".into()),
    }
}
fn lugar(e: E) -> Result<IdLugar, String> {
    match e {
        E::Lugar(l) => Ok(l),
        _ => Err("ahí hace falta un lugar".into()),
    }
}
fn compania(e: E) -> Result<IdColectivo, String> {
    match e {
        E::Colectivo(c) => Ok(c),
        _ => Err("ahí hace falta una compañía".into()),
    }
}
impl Mirada<'_> {
    fn quien(&self, r: Ref) -> Option<E> {
        match r {
            Ref::Fijo(e) => Some(e),
            Ref::Papel(i) => self.papeles.get(i).copied().flatten(),
            Ref::Jugador => Some(E::Actor(self.mundo.actor_jugador())),
            Ref::Evento(n) => self.mundo.evento_llamado(n).map(|e| E::Evento(e.id())),
        }
    }
    fn persona(&self, r: Ref) -> Option<IdActor> {
        self.quien(r).and_then(|e| actor(e).ok())
    }
    fn tiene(&self, e: E, c: &Caracteristica) -> bool {
        match e {
            E::Actor(a) => self
                .mundo
                .actor(a)
                .is_some_and(|a| a.tiene_caracteristica(c)),
            E::Lugar(l) => self
                .mundo
                .lugar(l)
                .is_some_and(|l| l.tiene_caracteristica(c)),
            E::Objeto(o) => self
                .mundo
                .objeto(o)
                .is_some_and(|o| o.caracteristicas().any(|x| x == c)),
            E::Concepto(_) | E::Colectivo(_) | E::Evento(_) => false,
        }
    }
    /// Los que tienen esa relación con `a`.
    fn relacionados(&self, a: E, tipo: T, inversa: bool) -> impl Iterator<Item = E> {
        self.mundo
            .relaciones_de(a)
            .unwrap_or(&[])
            .iter()
            .filter_map(|&id| self.mundo.relacion(id))
            .filter(move |r| r.tipo() == tipo)
            .filter_map(move |r| {
                let (o, d) = r.extremos();
                if tipo.es_simetrica() {
                    r.otro_extremo(a)
                } else if inversa {
                    (d == a).then_some(o)
                } else {
                    (o == a).then_some(d)
                }
            })
    }
    fn donde(&self, a: E) -> Option<IdLugar> {
        match a {
            E::Colectivo(c) => self.mundo.colectivo(c).map(|c| c.lugar()),
            E::Lugar(l) => Some(l),
            a => self.mundo.ubicacion_elemento(a),
        }
    }
    /// En ese lugar, o en uno que esa región abarca.
    fn dentro(&self, donde: IdLugar, region: IdLugar) -> bool {
        let mut pendientes = vec![E::Lugar(region)];
        let mut vistos = Vec::new();
        while let Some(l) = pendientes.pop() {
            if l == E::Lugar(donde) {
                return true;
            }
            if !vistos.contains(&l) {
                vistos.push(l);
                pendientes.extend(self.relacionados(l, T::Abarca, false));
            }
        }
        false
    }
    fn nota(&self, n: &str) -> i64 {
        self.notas
            .get(n)
            .or_else(|| self.memoria.notas.get(n))
            .copied()
            .unwrap_or(0)
    }
    fn cumple(&self, c: &Condicion) -> bool {
        match c {
            Condicion::Todas(c) => c.iter().all(|c| self.cumple(c)),
            Condicion::Alguna(c) => c.iter().any(|c| self.cumple(c)),
            Condicion::No(c) => !self.cumple(c),
            Condicion::Es(a, c) => self.quien(*a).is_some_and(|a| self.tiene(a, c)),
            Condicion::Mismo(a, b) => self.quien(*a).is_some_and(|a| self.quien(*b) == Some(a)),
            Condicion::Relacion(a, tipos, otro) => {
                let Some(a) = self.quien(*a) else {
                    return false;
                };
                tipos.iter().any(|&(tipo, inversa)| {
                    self.relacionados(a, tipo, inversa).any(|b| match otro {
                        Otro::Uno(r) => self.quien(*r) == Some(b),
                        Otro::Alguno(c) => c.iter().all(|c| self.tiene(b, c)),
                    })
                })
            }
            Condicion::Hermano(a, b) => self
                .persona(*a)
                .zip(self.persona(*b))
                .and_then(|(a, b)| Some(self.mundo.hermanos_de(a)?.iter().any(|h| h.actor == b)))
                .unwrap_or(false),
            Condicion::En(a, b) => {
                let Some(a) = self.quien(*a) else {
                    return false;
                };
                let b = match b {
                    Otro::Uno(r) => self.quien(*r),
                    // «en un lugar civilizado»
                    Otro::Alguno(c) => {
                        return self
                            .donde(a)
                            .is_some_and(|l| c.iter().all(|c| self.tiene(E::Lugar(l), c)));
                    }
                };
                match (a, b) {
                    (E::Actor(a), Some(E::Colectivo(c))) => self.mundo.colectivo_de(a) == Some(c),
                    (a, Some(E::Lugar(l))) => self.donde(a).is_some_and(|d| self.dentro(d, l)),
                    _ => false,
                }
            }
            Condicion::Grupo(a, b) => {
                let Some((a, b)) = self.persona(*a).zip(self.persona(*b)) else {
                    return false;
                };
                let lider = self.mundo.lider_de(b).unwrap_or(b);
                a != b && (a == lider || self.mundo.grupo_de(lider).contiene(a))
            }
            Condicion::Encabeza(a) => self
                .persona(*a)
                .is_some_and(|a| !self.mundo.grupo_de(a).integrantes().is_empty()),
            Condicion::Lleva(a, c) => self.persona(*a).is_some_and(|a| {
                self.quien(*c).is_some_and(|c| {
                    matches!(c, E::Colectivo(c) if self.mundo.colectivo(c).is_some_and(|c| c.lider() == Some(a)))
                })
            }),
            Condicion::Preso(a) => self.persona(*a).is_some_and(|a| self.mundo.preso(a)),
            Condicion::EnCamino(a, a_donde) => self
                .quien(*a)
                .and_then(|a| self.mundo.viaje_en_que_va(a))
                .is_some_and(|v| {
                    a_donde.is_none_or(|l| self.quien(l) == Some(E::Lugar(v.destino())))
                }),
            Condicion::ConOrden(a, que) => self
                .persona(*a)
                .and_then(|a| self.mundo.orden_de(a))
                .is_some_and(|o| {
                    let es = |r: &Ref, l| self.quien(*r) == Some(E::Lugar(l));
                    match (que, o.encargo()) {
                        (None, _) | (Some(Mandado::Volver), Encargo::Volver) => true,
                        (Some(Mandado::Viajar(r)), Encargo::Viajar(l))
                        | (Some(Mandado::Asediar(r)), Encargo::Asediar(l, _))
                        | (Some(Mandado::Incendiar(r)), Encargo::Incendiar(l)) => es(r, l),
                        _ => false,
                    }
                }),
            Condicion::EsJugador(a) => self.persona(*a) == Some(self.mundo.actor_jugador()),
            Condicion::Anotado(n) => self.nota(n) != 0,
            Condicion::Contador(n, c, v) => match c {
                Comparacion::Igual => self.nota(n) == *v,
                Comparacion::OMas => self.nota(n) >= *v,
                Comparacion::OMenos => self.nota(n) <= *v,
            },
            Condicion::YaPaso(e) => self.memoria.escenas.contains_key(e),
            Condicion::Pasaron(n, unidad, e) => self
                .memoria
                .escenas
                .get(e)
                .is_some_and(|desde| pasaron(*desde, self.mundo.fecha(), *n, *unidad)),
            Condicion::Puede(i) => self.quien_la_hace(i).is_some(),
            Condicion::Antes(f) => self.memoria.dia.unwrap_or(self.mundo.fecha()) < *f,
            Condicion::Despues(f) => self.memoria.dia.unwrap_or(self.mundo.fecha()) > *f,
            Condicion::Evento(n, m) => {
                self.mundo
                    .evento_llamado(*n)
                    .is_some_and(|e| match (m, e.fin()) {
                        (Marcha::Empezo, _) => true,
                        (Marcha::Sigue, fin) => fin.is_none(),
                        (Marcha::Termino(_), None) => false,
                        (Marcha::Termino(None), Some(_)) => true,
                        (Marcha::Termino(Some(como)), Some(f)) => {
                            f.como.as_deref().is_some_and(|c| normalizar(c) == *como)
                        }
                    })
            }
        }
    }
    /// Quién intenta la prueba y cuánto suma, si alguien puede.
    fn quien_la_hace(&self, i: &Intento) -> Option<(IdActor, i64)> {
        let candidatos = match i.quien {
            Quien::Uno(r) => vec![self.persona(r)?],
            Quien::ElMejor => {
                let uno = self.persona(Ref::Papel(0))?;
                let lider = self.mundo.lider_de(uno).unwrap_or(uno);
                std::iter::once(uno)
                    .chain([lider])
                    .chain(self.mundo.grupo_de(lider).integrantes().iter().copied())
                    .filter(|&a| self.mundo.ubicacion_actor(a) == self.mundo.ubicacion_actor(uno))
                    .collect()
            }
        };
        let otro = i.otro.and_then(|r| self.quien(r));
        let mut mejor = None;
        for a in candidatos {
            let papeles = [Some(E::Actor(a)), otro];
            let mirada = Mirada {
                papeles: &papeles,
                ..*self
            };
            let puede = !["muerto", "incapacitado"].iter().any(|k| {
                self.mundo
                    .actor(a)
                    .is_none_or(|a| a.caracteristicas().any(|c| c.como_str() == *k))
            }) && i.prueba.solo.as_ref().is_none_or(|c| mirada.cumple(c));
            if !puede {
                continue;
            }
            let bono = i
                .prueba
                .ajustes
                .iter()
                .filter(|(_, c)| mirada.cumple(c))
                .map(|(n, _)| n)
                .sum();
            // A igual bono, el primero: el protagonista.
            if mejor.is_none_or(|(_, b)| bono > b) {
                mejor = Some((a, bono));
            }
        }
        mejor
    }
    /// Los que pasan el filtro, siempre en el mismo orden; el jugador, primero.
    fn todos(&self, f: &Filtro) -> Vec<E> {
        let mut candidatos: Vec<E> = match f.clase {
            Clase::Persona => std::iter::once(self.mundo.actor_jugador())
                .chain(
                    self.mundo
                        .actores()
                        .iter()
                        .map(|a| a.id())
                        .filter(|&a| a != self.mundo.actor_jugador()),
                )
                .map(E::Actor)
                .collect(),
            Clase::Lugar => self
                .mundo
                .lugares()
                .iter()
                .map(|l| E::Lugar(l.id()))
                .collect(),
            Clase::Objeto => self
                .mundo
                .objetos()
                .iter()
                .map(|o| E::Objeto(o.id()))
                .collect(),
        };
        let mut papeles = self.papeles.to_vec();
        candidatos.retain(|&e| {
            if f.vivos
                && let E::Actor(a) = e
                && self
                    .mundo
                    .actor(a)
                    .is_some_and(|a| a.caracteristicas().any(|c| c.como_str() == "muerto"))
            {
                return false;
            }
            papeles[f.papel] = Some(e);
            Mirada {
                papeles: &papeles,
                ..*self
            }
            .cumple(&f.condicion)
        });
        candidatos
    }
    fn buscar(&self, b: &Busqueda) -> Option<E> {
        match b {
            Busqueda::Fija(r) => self.quien(*r),
            Busqueda::Primero(b) => b.iter().find_map(|b| self.buscar(b)),
            Busqueda::Que(f) => self.todos(f).first().copied(),
        }
    }
    fn escribir(&self, t: &Texto, nombres: &Nombres) -> String {
        t.iter()
            .map(|p| match p {
                Parte::Fija(s) => s.clone(),
                Parte::Nombre(Ref::Evento(n)) => nombres.evento_en_frase(*n).to_owned(),
                Parte::Nombre(r) => self
                    .quien(*r)
                    .map_or("alguien", |e| nombres.nombre_en(self.mundo, e))
                    .to_owned(),
                Parte::Orden => self
                    .persona(Ref::Papel(0))
                    .and_then(|a| self.mundo.orden_de(a))
                    .map_or("nada".to_owned(), |o| nombres.encargo(o.encargo())),
            })
            .collect()
    }
    fn exigir(&self, r: Ref) -> Result<E, String> {
        self.quien(r).ok_or_else(|| match r {
            Ref::Evento(_) => "ese evento en el mundo todavía no empezó".into(),
            _ => "un papel quedó vacío".into(),
        })
    }
    /// Lo que hay que hacerle al mundo.
    fn operaciones(&self, c: &Cambio, nombres: &Nombres) -> Result<Vec<Op>, String> {
        let persona = |r: &Ref| self.exigir(*r).and_then(actor);
        let donde = |a: IdActor| {
            self.mundo
                .ubicacion_actor(a)
                .ok_or_else(|| "esa persona no está en ningún lugar".to_owned())
        };
        Ok(match c {
            Cambio::Anotar { .. }
            | Cambio::Borrar(_)
            | Cambio::Sumar { .. }
            | Cambio::Impedir
            | Cambio::Terminar(_) => vec![],
            Cambio::Seguir(a) => vec![Op::CambiarJugador { actor: persona(a)? }],
            Cambio::Caracteristica(a, c, presente) => vec![Op::CambiarCaracteristicaElemento {
                elemento: self.exigir(*a)?,
                caracteristica: c.clone(),
                presente: *presente,
            }],
            Cambio::Relacion(tipo, a, b, mercancia, crear) => {
                let (origen, destino) = (self.exigir(*a)?, self.exigir(*b)?);
                let (tipo, mercancia) = (*tipo, mercancia.clone());
                vec![if *crear {
                    Op::CrearRelacion {
                        tipo,
                        origen,
                        destino,
                        mercancia,
                    }
                } else {
                    Op::QuitarRelacion {
                        tipo,
                        origen,
                        destino,
                        mercancia,
                    }
                }]
            }
            Cambio::Apresar(a, b) => vec![Op::RegistrarCautiverio {
                actor: persona(a)?,
                captor: persona(b)?,
            }],
            Cambio::Esclavizar(a, b) => {
                let actor = persona(a)?;
                let mut ops = vec![];
                // El que compran deja de ser prisionero del que lo vendió.
                if self.mundo.preso(actor) {
                    ops.push(Op::Liberar {
                        actor,
                        escapa: true,
                    });
                }
                ops.push(Op::RegistrarEsclavitud {
                    actor,
                    amo: persona(b)?,
                });
                ops
            }
            Cambio::Liberar(a, escapa) => vec![Op::Liberar {
                actor: persona(a)?,
                escapa: *escapa,
            }],
            Cambio::Rescatar(a, b) => {
                let actor = persona(b)?;
                vec![Op::ConfirmarRescate {
                    actor,
                    captor: self
                        .mundo
                        .captor_de(actor)
                        .ok_or("nadie tiene presa a esa persona")?,
                    rescatador: persona(a)?,
                }]
            }
            Cambio::Conocer(a, b) => vec![Op::RegistrarConocimiento {
                actor: persona(a)?,
                lugar: self.exigir(*b).and_then(lugar)?,
            }],
            Cambio::Llevar(a, b) => vec![Op::SituarElemento {
                elemento: self.exigir(*b)?,
                destino: E::Actor(persona(a)?),
            }],
            Cambio::Hacer(a, b, queda, tipo) => vec![
                Op::CambiarCaracteristicaElemento {
                    elemento: self.exigir(*b)?,
                    caracteristica: Caracteristica::nueva((*queda).into())
                        .map_err(|e| e.to_string())?,
                    presente: true,
                },
                Op::CrearRelacion {
                    tipo: *tipo,
                    origen: self.exigir(*b)?,
                    destino: E::Actor(persona(a)?),
                    mercancia: None,
                },
            ],
            Cambio::Unir(a, b) => vec![Op::IncorporarCompanero {
                actor: persona(a)?,
                lider: persona(b)?,
            }],
            Cambio::DejarGrupo(a) => {
                let actor = persona(a)?;
                // El que no iba con nadie no deja nada.
                if self.mundo.lider_de(actor).is_none() {
                    return Ok(vec![]);
                }
                vec![Op::SepararCompanero {
                    actor,
                    lugar: donde(actor)?,
                }]
            }
            Cambio::Viajar(a, b) => {
                let (viajero, destino) = (self.exigir(*a)?, self.exigir(*b).and_then(lugar)?);
                let jugador = E::Actor(self.mundo.actor_jugador());
                // El jugador lleva su propio viaje: si le toca este papel, llega.
                if viajero == jugador {
                    if self.mundo.ubicacion_grupo() == destino {
                        return Ok(vec![]);
                    }
                    return Ok(vec![Op::Trasladar {
                        actor: self.mundo.actor_jugador(),
                        destino,
                    }]);
                }
                vec![Op::EmprenderViaje {
                    viajero,
                    destino,
                    desde: self.mundo.fecha(),
                }]
            }
            Cambio::Ordenar(de, a, que) => {
                let lugar = |r: &Ref| self.exigir(*r).and_then(lugar);
                let op = Op::Ordenar {
                    de: persona(de)?,
                    a: persona(a)?,
                    encargo: match que {
                        Mandado::Viajar(l) => Encargo::Viajar(lugar(l)?),
                        Mandado::Asediar(l) => nombres
                            .encargo_de_asediar(lugar(l)?)
                            .ok_or("eso no se puede asediar")?,
                        Mandado::Incendiar(l) => Encargo::Incendiar(lugar(l)?),
                        Mandado::Volver => Encargo::Volver,
                    },
                    desde: self.mundo.fecha(),
                };
                // Si no lo sirve o no está en condiciones, no hay orden.
                match self.mundo.preparar_operaciones(vec![op.clone()]) {
                    Ok(_) => vec![op],
                    Err(_) => vec![],
                }
            }
            Cambio::Asediar(a, b) => {
                let (quien, lugar) = (persona(a)?, self.exigir(*b).and_then(lugar)?);
                vec![Op::Asediar {
                    quien,
                    lugar,
                    nombre: nombres.sitio(lugar).ok_or("eso no se puede asediar")?,
                    ordena: None,
                    desde: self.mundo.fecha(),
                }]
            }
            Cambio::DecidirAsedio(a, fin) => vec![Op::DecidirAsedio {
                de: self.exigir(*a)?,
                fin: *fin,
            }],
            Cambio::CambiarDeManos(a, b) => {
                cambiar_de_manos(self.mundo, self.exigir(*a).and_then(lugar)?, persona(b)?)
            }
            Cambio::Aparecer(a, b) => {
                // «Junto a» alguien: donde esté.
                let destino = match self.exigir(*b)? {
                    E::Actor(b) => E::Lugar(donde(b)?),
                    b => b,
                };
                let quien = self.exigir(*a)?;
                // El que ya está ahí no se mueve.
                if let E::Actor(a) = quien
                    && self.mundo.ubicacion_actor(a).map(E::Lugar) == Some(destino)
                {
                    return Ok(vec![]);
                }
                let mut ops = vec![];
                if self.mundo.viaje(quien).is_some() {
                    ops.push(Op::SuspenderViaje { viajero: quien });
                }
                // El que iba con una compañía, sin ser su preso, la deja.
                if let E::Actor(actor) = quien
                    && !self.mundo.preso(actor)
                    && let Some(colectivo) = self.mundo.colectivo_de(actor)
                {
                    ops.push(Op::SalirActorDeColectivo { actor, colectivo });
                }
                ops.push(match quien {
                    E::Colectivo(colectivo) => Op::TrasladarColectivo {
                        colectivo,
                        destino: lugar(destino)?,
                    },
                    E::Actor(actor) if !self.mundo.preso(actor) => Op::Trasladar {
                        actor,
                        destino: lugar(destino)?,
                    },
                    elemento => Op::SituarElemento { elemento, destino },
                });
                ops
            }
            Cambio::GrupoEntra(a, b) | Cambio::GrupoSale(a, b) => {
                let (a, colectivo) = (persona(a)?, self.exigir(*b).and_then(compania)?);
                let entra = matches!(c, Cambio::GrupoEntra(..));
                let lider = self.mundo.lider_de(a).unwrap_or(a);
                if lider == self.mundo.actor_jugador() {
                    return Ok(vec![if entra {
                        Op::IngresarGrupoEnColectivo { colectivo }
                    } else {
                        Op::SalirGrupoDeColectivo { colectivo }
                    }]);
                }
                std::iter::once(lider)
                    .chain(self.mundo.grupo_de(lider).integrantes().iter().copied())
                    .map(|actor| {
                        if entra {
                            Op::IngresarActorEnColectivo { actor, colectivo }
                        } else {
                            Op::SalirActorDeColectivo { actor, colectivo }
                        }
                    })
                    .collect()
            }
            Cambio::Entrar(a, c) => vec![Op::IngresarActorEnColectivo {
                actor: persona(a)?,
                colectivo: self.exigir(*c).and_then(compania)?,
            }],
            Cambio::Salir(a, c) => vec![Op::SalirActorDeColectivo {
                actor: persona(a)?,
                colectivo: self.exigir(*c).and_then(compania)?,
            }],
            Cambio::EmpezarEvento(nombre) => vec![Op::EmpezarEvento { nombre: *nombre }],
            Cambio::TerminarEvento(nombre, como) => vec![Op::TerminarEvento {
                nombre: *nombre,
                como: como.clone(),
            }],
            Cambio::Encabezar(a, c) => vec![Op::EstablecerLiderColectivo {
                lider: Some(persona(a)?),
                colectivo: self.exigir(*c).and_then(compania)?,
            }],
        })
    }
}
fn tirar(azar: &mut dyn FuenteAzar, caras: usize) -> Result<usize, String> {
    let caras = NonZeroUsize::new(caras).ok_or("un dado sin caras")?;
    azar.elegir_indice(caras).map_err(|e| e.to_string())
}
fn pasaron(desde: Fecha, hoy: Fecha, n: i64, unidad: Unidad) -> bool {
    let dias = hoy.ordinal() as i64 - desde.ordinal() as i64;
    let meses = || {
        let cuenta = |f: Fecha| i64::from(f.anio()) * 12 + i64::from(f.mes().numero());
        cuenta(hoy) - cuenta(desde) - i64::from(hoy.dia() < desde.dia())
    };
    match unidad {
        Unidad::Dias => dias >= n,
        Unidad::Semanas => dias >= n * 7,
        Unidad::Meses => meses() >= n,
        Unidad::Anios => meses() >= n * 12,
    }
}
impl Bloque {
    /// Si ahora ocurre, con quién: llena los papeles y mira las condiciones.
    pub fn empezar(&self, clave: &str, mundo: &Mundo, memoria: &mut Memoria) -> Option<Estado> {
        let Cuando::Hecho(hecho) = self.cuando else {
            return match self.cuando {
                Cuando::Accion(_) => None,
                _ => self.empezar_con(None, None, mundo, memoria),
            };
        };
        if hecho == Hecho::Muere {
            // Se mira en el momento: la muerte puede venir de otro evento.
            let antes = memoria.muertos.get_or_insert_with(|| muertos(mundo));
            let nuevos: Vec<_> = muertos(mundo).difference(antes).copied().collect();
            return nuevos.into_iter().find_map(|quien| {
                memoria
                    .atendidos
                    .insert((clave.to_owned(), hecho, quien))
                    .then(|| self.empezar_con(Some(quien), None, mundo, memoria))?
            });
        }
        // Cada hecho pasa una vez por cada evento que lo espera.
        for (h, quien) in memoria.hechos.clone() {
            let vigente = match h {
                Hecho::QuedaHerido => heridas(mundo).contains_key(&quien),
                Hecho::CaePreso => mundo.preso(quien),
                Hecho::Muere => false,
            };
            if h == hecho
                && vigente
                && !memoria.atendidos.contains(&(clave.to_owned(), h, quien))
                && let Some(e) = self.empezar_con(Some(quien), None, mundo, memoria)
            {
                memoria.atendidos.insert((clave.to_owned(), h, quien));
                // Lo que esperaba por la vez anterior ya no cuenta.
                memoria
                    .esperas
                    .retain(|x| x.evento != clave || x.estado.papeles[0] != Some(E::Actor(quien)));
                return Some(e);
            }
        }
        None
    }
    /// Un motivo suelto: se cumple todo lo que esperaba, y lo puede hacer.
    pub fn soltar(
        &self,
        clave: &str,
        mundo: &Mundo,
        memoria: &Memoria,
        nombres: &Nombres,
    ) -> Option<Estado> {
        let motivo = self.motivo.as_ref()?;
        let dia = memoria.dia.unwrap_or(mundo.fecha());
        if memoria.pensados.get(clave).is_some_and(|f| dia < *f) {
            return None;
        }
        let e = self.empezar_con(None, None, mundo, memoria)?;
        let Some(hace) = &motivo.hace else {
            return Some(e);
        };
        let mirada = Mirada {
            mundo,
            memoria,
            notas: &e.notas,
            papeles: &e.papeles,
        };
        // El jugador viaja por su cuenta: a él no se le mira el camino.
        let solo = matches!(hace, Cambio::Viajar(..) | Cambio::Asediar(..));
        let puede = (solo && e.papeles[0] == Some(E::Actor(mundo.actor_jugador())))
            || mirada
                .operaciones(hace, nombres)
                .is_ok_and(|ops| !ops.is_empty() && mundo.preparar_operaciones(ops).is_ok());
        puede.then_some(e)
    }
    /// Si se anima. El jugador siempre se entera; lo que hace lo decide él.
    pub fn se_anima(
        &self,
        clave: &str,
        e: &Estado,
        mundo: &Mundo,
        memoria: &mut Memoria,
        azar: &mut dyn FuenteAzar,
    ) -> Result<bool, String> {
        let motivo = self.motivo.as_ref().ok_or("no es un motivo")?;
        let dia = memoria.dia.unwrap_or(mundo.fecha());
        let mirada = Mirada {
            mundo,
            memoria,
            notas: &e.notas,
            papeles: &e.papeles,
        };
        let se_anima = if e.papeles[0] == Some(E::Actor(mundo.actor_jugador())) {
            true
        } else {
            let cuantos = |c: &[Condicion]| c.iter().filter(|c| mirada.cumple(c)).count();
            let ganas = (motivo.ganas + cuantos(&motivo.mas))
                .saturating_sub(cuantos(&motivo.menos))
                .min(ANIMO.len() - 1);
            tirar(azar, 100)? >= 100 - ANIMO[ganas]
        };
        let hasta = dia
            .sumar(Duracion::desde_dias(DIAS_PARA_PENSAR))
            .map_err(|e| e.to_string())?;
        memoria.pensados.insert(clave.to_owned(), hasta);
        Ok(se_anima)
    }
    /// Si espera la acción de ese momento, sobre eso y con ese resultado.
    pub fn empezar_en(
        &self,
        ctx: &ContextoIntervencion,
        mundo: &Mundo,
        memoria: &Memoria,
    ) -> Option<Estado> {
        let Cuando::Accion(a) = self.cuando else {
            return None;
        };
        let verbo = match ctx.accion? {
            "viajar" => Verbo::Viajar,
            "atacar" => Verbo::Atacar,
            "rescatar" => Verbo::Rescatar,
            "recuperar" => Verbo::Robar,
            "acampar" => Verbo::Acampar,
            "asediar" => Verbo::Asediar,
            "tomar" => Verbo::Tomar,
            "incendiar" => Verbo::Incendiar,
            "cumplir" => Verbo::Cumplir,
            _ => return None,
        };
        let parte = match ctx.logrado {
            None if ctx.clase == ClasePunto::AsediarTramo => ParteAccion::EnCurso,
            None => ParteAccion::PorHacer,
            Some(true) => ParteAccion::Lograda,
            Some(false) => ParteAccion::Fallida,
        };
        if a.verbo != verbo || a.parte != parte || a.punto() != ctx.clase {
            return None;
        }
        let objetivo = match a.objetivo {
            Some(Ref::Fijo(o)) => Some(o),
            Some(Ref::Jugador) => Some(E::Actor(mundo.actor_jugador())),
            _ => None,
        };
        if objetivo.is_some() && objetivo != ctx.objetivo {
            return None;
        }
        let sobre = (a.papel, ctx.objetivo?);
        // El protagonista es quien la hace, salvo que el evento diga otro.
        let quien = match a.quien {
            Some(Ref::Fijo(q)) if q != E::Actor(ctx.actor) => return None,
            Some(Ref::Jugador) if mundo.actor_jugador() != ctx.actor => return None,
            Some(_) => None,
            None => Some(ctx.actor),
        };
        self.empezar_con(quien, Some(sobre), mundo, memoria)
    }
    fn empezar_con(
        &self,
        quien: Option<IdActor>,
        sobre: Option<(usize, E)>,
        mundo: &Mundo,
        memoria: &Memoria,
    ) -> Option<Estado> {
        let mut papeles = vec![None; self.huecos];
        let notas = BTreeMap::new();
        for (i, b) in self.papeles.iter().enumerate() {
            if let Some((_, o)) = sobre.filter(|(papel, _)| *papel == i) {
                papeles[i] = Some(o);
                continue;
            }
            if i == 0
                && let Some(quien) = quien
            {
                let sirve = match b {
                    Busqueda::Que(f) => Mirada {
                        mundo,
                        memoria,
                        notas: &notas,
                        papeles: &papeles,
                    }
                    .todos(f)
                    .contains(&E::Actor(quien)),
                    b => {
                        Mirada {
                            mundo,
                            memoria,
                            notas: &notas,
                            papeles: &papeles,
                        }
                        .buscar(b)
                            == Some(E::Actor(quien))
                    }
                };
                if !sirve {
                    return None;
                }
                papeles[0] = Some(E::Actor(quien));
                continue;
            }
            papeles[i] = Some(
                Mirada {
                    mundo,
                    memoria,
                    notas: &notas,
                    papeles: &papeles,
                }
                .buscar(b)?,
            );
        }
        let mirada = Mirada {
            mundo,
            memoria,
            notas: &notas,
            papeles: &papeles,
        };
        if !mirada.cumple(&self.si) {
            return None;
        }
        // Lo ve si le pasa a él, o si en algún momento le toca elegir.
        let jugador = Some(E::Actor(mundo.actor_jugador()));
        let visible = papeles[0] == jugador
            || self
                .codigo
                .iter()
                .any(|i| matches!(i, I::Opciones(Some(r), _) if mirada.quien(*r) == jugador));
        Some(Estado {
            papeles,
            notas,
            donde: 0,
            escena: 0,
            llamadas: vec![],
            vueltas: vec![],
            momentos: vec![],
            ultimo: None,
            decorado: Decorado::default(),
            visible,
            impide: false,
        })
    }
    /// Sigue hasta que haya algo para mostrar o se termine. `cambiar` aplica
    /// las operaciones al mundo.
    pub fn seguir(
        &self,
        e: &mut Estado,
        mundo: &mut Mundo,
        memoria: &mut Memoria,
        nombres: &Nombres,
        azar: &mut dyn FuenteAzar,
        mut cambiar: impl FnMut(&mut Mundo, Vec<Op>) -> Result<(), String>,
    ) -> Result<Parada, String> {
        for _ in 0..MAXIMO_PASOS {
            let instruccion = self.codigo.get(e.donde).ok_or("el bloque se cortó")?;
            let mirada = Mirada {
                mundo,
                memoria,
                notas: &e.notas,
                papeles: &e.papeles,
            };
            let mostrar = |e: &mut Estado, opciones| Parada::Mostrar {
                titulo: self.escenas[e.escena].clone(),
                momentos: std::mem::take(&mut e.momentos),
                opciones,
            };
            match instruccion {
                I::Escena(i) => {
                    // Cada escena se muestra aparte, con su título.
                    if !e.momentos.is_empty() {
                        return Ok(mostrar(e, vec![]));
                    }
                    e.escena = *i;
                    for k in claves_de_escena(&self.titulo, &self.escenas[*i]) {
                        memoria.escenas.insert(k, mundo.fecha());
                    }
                }
                I::Decir(quien, texto) => {
                    if e.visible {
                        let m = Momento {
                            actor: quien.and_then(|r| mirada.persona(r)),
                            texto: mirada.escribir(texto, nombres),
                            decorado: e.decorado.clone(),
                        };
                        e.ultimo = Some(m.clone());
                        e.momentos.push(m);
                    }
                }
                I::Fondo(f) => e.decorado.fondo = *f,
                I::Equipo(quien, como) => match quien {
                    None => e.decorado.vestir(None, *como),
                    Some(r) => {
                        if let Some(a) = mirada.persona(*r) {
                            e.decorado.vestir(Some(a), *como);
                        }
                    }
                },
                I::Cambio(c, linea) => {
                    let error = |m: String| format!("{}, línea {linea}: {m}", self.archivo);
                    let operaciones = mirada.operaciones(c, nombres).map_err(error)?;
                    match c {
                        Cambio::Anotar { mundo, nota } => {
                            if *mundo {
                                &mut memoria.notas
                            } else {
                                &mut e.notas
                            }
                            .insert(nota.clone(), 1);
                        }
                        Cambio::Impedir => e.impide = true,
                        Cambio::Terminar(gana) => {
                            memoria.desenlace = Some(Desenlace {
                                titulo: self.titulo.clone(),
                                gana: *gana,
                            });
                        }
                        Cambio::Borrar(nota) => {
                            e.notas.remove(nota);
                            memoria.notas.remove(nota);
                        }
                        Cambio::Sumar { mundo, nota, n } => {
                            let v = if *mundo {
                                &mut memoria.notas
                            } else {
                                &mut e.notas
                            }
                            .entry(nota.clone())
                            .or_default();
                            *v = v.saturating_add(*n);
                        }
                        _ => {}
                    }
                    if !operaciones.is_empty() {
                        cambiar(mundo, operaciones).map_err(error)?;
                    }
                }
                I::SiNo(c, si_no) => {
                    if !mirada.cumple(c) {
                        e.donde = *si_no;
                        continue;
                    }
                }
                I::Saltar(d) => {
                    e.donde = *d;
                    continue;
                }
                I::IrA(d) => {
                    e.vueltas.truncate(e.llamadas.last().map_or(0, |l| l.1));
                    e.donde = *d;
                    e.decorado.fondo = None;
                    continue;
                }
                I::SeVe(texto) => {
                    let jugador = mundo.actor_jugador();
                    let cerca = !e.visible
                        && mirada.persona(Ref::Papel(0)).is_some_and(|p| {
                            mundo.ubicacion_actor(p) == mundo.ubicacion_actor(jugador)
                        });
                    if cerca {
                        e.momentos.push(Momento {
                            actor: None,
                            texto: mirada.escribir(texto, nombres),
                            decorado: Decorado::default(),
                        });
                    }
                }
                I::Tabla(caras, ajustes, filas) => {
                    let suma: i64 = ajustes
                        .iter()
                        .filter(|(_, c)| mirada.cumple(c))
                        .map(|(n, _)| n)
                        .sum();
                    let salio = (tirar(azar, *caras as usize)? as i64 + 1 + suma).clamp(1, *caras);
                    e.donde = filas
                        .iter()
                        .find(|(hasta, _)| salio <= *hasta)
                        .ok_or("la tabla no tiene esa fila")?
                        .1;
                    continue;
                }
                I::Dado(riesgo, ayuda, complica, mal) => {
                    let cuantos = |c: &[Condicion]| c.iter().filter(|c| mirada.cumple(c)).count();
                    let riesgo = (riesgo + cuantos(complica))
                        .saturating_sub(cuantos(ayuda))
                        .min(RIESGOS.len() - 1);
                    if tirar(azar, 100)? >= RIESGOS[riesgo].1 {
                        e.donde = *mal;
                        continue;
                    }
                }
                I::Prueba(i, mal) => {
                    let quien = mirada.quien_la_hace(i);
                    let sale = match quien {
                        Some((_, bono)) => {
                            tirar(azar, 20)? as i64 + 1 + bono >= i.prueba.dificultad
                        }
                        None => false,
                    };
                    e.papeles[i.hueco] = quien.map(|(a, _)| E::Actor(a)).or(e.papeles[0]);
                    if !sale {
                        e.donde = *mal;
                        continue;
                    }
                }
                I::Combate(bandos, perder) => {
                    if !e.momentos.is_empty() {
                        return Ok(mostrar(e, vec![]));
                    }
                    let jugador = mundo.actor_jugador();
                    let puede = |a: IdActor| {
                        mundo.ubicacion_actor(a) == Some(mundo.ubicacion_grupo())
                            && !mundo.preso(a)
                            && mundo.actor(a).is_some_and(|a| {
                                !a.caracteristicas()
                                    .any(|c| matches!(c.como_str(), "muerto" | "incapacitado"))
                            })
                    };
                    let presentes = |quienes: &[Ref]| {
                        let mut salida = vec![];
                        for a in quienes.iter().filter_map(|r| mirada.persona(*r)) {
                            if puede(a) && !salida.contains(&a) {
                                salida.push(a);
                            }
                        }
                        salida
                    };
                    let del_grupo = |a: &IdActor| *a == jugador || mundo.grupo().contiene(*a);
                    let mut otros = presentes(&bandos.enemigos);
                    otros.retain(|a| !del_grupo(a));
                    if !e.visible || !puede(jugador) {
                        // Se define lejos del jugador.
                        if tirar(azar, 2)? == 1 {
                            e.donde = *perder;
                            continue;
                        }
                    } else if !otros.is_empty() {
                        let jefe = otros.remove(0);
                        let mut aliados = presentes(&bandos.aliados);
                        aliados.retain(|a| !del_grupo(a) && *a != jefe && !otros.contains(a));
                        return Ok(Parada::Combatir(Pelea {
                            jefe,
                            otros,
                            soldados: bandos.soldados,
                            aliados,
                            guardias: bandos.guardias,
                            a_muerte: bandos.a_muerte,
                        }));
                    }
                }
                I::Despues(donde, n, unidad) => {
                    if !e.momentos.is_empty() {
                        return Ok(mostrar(e, vec![]));
                    }
                    e.vueltas.clear();
                    e.llamadas.clear();
                    e.donde = *donde;
                    e.decorado = Decorado::default();
                    return Ok(Parada::Esperar(*n, *unidad));
                }
                I::Opciones(quien, o) => {
                    let posibles = o
                        .iter()
                        .enumerate()
                        .filter(|(_, o)| o.si.as_ref().is_none_or(|c| mirada.cumple(c)));
                    let elige = mirada.persona(quien.unwrap_or(Ref::Papel(0)));
                    if elige != Some(mundo.actor_jugador()) {
                        // Un NPC: cada opción pesa según sus ganas.
                        let pesos: Vec<(usize, usize)> = posibles
                            .map(|(_, o)| {
                                let cuantos =
                                    |c: &[Condicion]| c.iter().filter(|c| mirada.cumple(c)).count();
                                let ganas = (o.ganas + cuantos(&o.mas))
                                    .saturating_sub(cuantos(&o.menos))
                                    .min(GANAS.len() - 1);
                                (GANAS[ganas].1, o.inicio)
                            })
                            .collect();
                        let total: usize = pesos.iter().map(|(p, _)| p).sum();
                        let mut salio = if total == 0 { 0 } else { tirar(azar, total)? };
                        e.donde = pesos
                            .iter()
                            .find(|(p, _)| {
                                let es = total == 0 || salio < *p;
                                salio = salio.saturating_sub(*p);
                                es
                            })
                            .ok_or("no hay nada que elegir")?
                            .1;
                        continue;
                    }
                    let opciones = posibles
                        .map(|(i, o)| {
                            let mut texto = mirada.escribir(&o.texto, nombres);
                            if let Some(p) = &o.porque {
                                texto.push_str(&format!(" ({})", mirada.escribir(p, nombres)));
                            }
                            (i, texto)
                        })
                        .collect();
                    if e.momentos.is_empty() {
                        // Se repite lo último, como se ve ahora.
                        e.momentos.extend(e.ultimo.clone().map(|m| Momento {
                            decorado: e.decorado.clone(),
                            ..m
                        }));
                    }
                    return Ok(mostrar(e, opciones));
                }
                I::ParaCada(f) => {
                    let quedan = mirada.todos(f).into();
                    e.vueltas.push(Vuelta {
                        papel: f.papel,
                        quedan,
                    });
                }
                I::Siguiente(fin) => {
                    let v = e.vueltas.last_mut().ok_or("repetición perdida")?;
                    let papel = v.papel;
                    let Some(quien) = v.quedan.pop_front() else {
                        e.vueltas.pop();
                        e.donde = *fin;
                        continue;
                    };
                    e.papeles[papel] = Some(quien);
                }
                I::Hacer(d) => {
                    if e.llamadas.len() >= 64 {
                        return Err(format!("{}: «hacer» se llama a sí misma", self.archivo));
                    }
                    e.llamadas.push((e.donde + 1, e.vueltas.len(), e.escena));
                    e.donde = *d;
                    continue;
                }
                I::FinEscena => {
                    if !e.momentos.is_empty() {
                        return Ok(mostrar(e, vec![]));
                    }
                    let Some((vuelta, vueltas, escena)) = e.llamadas.pop() else {
                        return Err("la escena no dice cómo sigue".into());
                    };
                    e.escena = escena;
                    e.vueltas.truncate(vueltas);
                    e.donde = vuelta;
                    continue;
                }
                I::Fin => {
                    if !e.momentos.is_empty() {
                        return Ok(mostrar(e, vec![]));
                    }
                    return Ok(Parada::Fin);
                }
            }
            e.donde += 1;
        }
        Err(format!(
            "{}: da vueltas sin mostrar nada ni terminar",
            self.archivo
        ))
    }
    /// Terminó el combate en el que estaba.
    pub fn pelear(&self, e: &mut Estado, gano: bool) -> Result<(), String> {
        let Some(I::Combate(_, perder)) = self.codigo.get(e.donde) else {
            return Err("no había ningún combate".into());
        };
        e.donde = if gano { e.donde + 1 } else { *perder };
        Ok(())
    }
    /// El jugador eligió la opción con ese número.
    pub fn elegir(&self, e: &mut Estado, opcion: usize) -> Result<(), String> {
        let Some(I::Opciones(_, o)) = self.codigo.get(e.donde) else {
            return Err("no hay nada que elegir".into());
        };
        e.donde = o.get(opcion).ok_or("opción de evento inválida")?.inicio;
        Ok(())
    }
}
