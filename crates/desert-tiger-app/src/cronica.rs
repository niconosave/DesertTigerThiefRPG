//! La crónica: lo que pasó en la partida, en orden. No la escribe nadie: sale de
//! comparar cómo está el mundo con cómo estaba. Se muestra al terminar.
use crate::eventos::relato::Nombres;
use desert_tiger_core::{
    Encargo, EventoMundo, ExtremoRelacion as E, Fecha, IdActor, IdLugar, Mundo, TipoRelacion as T,
};
use std::collections::BTreeSet;

/// Algo que pasó.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EntradaCronica {
    pub fecha: Fecha,
    /// Dónde, si se sabe.
    pub lugar: Option<IdLugar>,
    pub texto: String,
}
/// Cómo está lo que la crónica cuenta.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Foto {
    jugador: IdActor,
    grupo: BTreeSet<IdActor>,
    relaciones: BTreeSet<(T, E, E)>,
    muertos: BTreeSet<IdActor>,
    /// Dónde están las que no están viajando.
    companias: Vec<(E, IdLugar)>,
    /// Las que van hacia un lugar.
    salidas: Vec<(E, IdLugar)>,
    eventos: Vec<EventoMundo>,
    /// Quién le ordenó qué a quién, y cuándo.
    ordenes: Vec<(IdActor, IdActor, Encargo, Fecha)>,
}
#[derive(Clone, Debug, Default)]
pub(crate) struct Cronica {
    entradas: Vec<EntradaCronica>,
    antes: Option<Foto>,
    lugar: Option<IdLugar>,
}
fn foto(m: &Mundo) -> Foto {
    let jugador = m.actor_jugador();
    Foto {
        jugador,
        eventos: m.eventos().to_vec(),
        ordenes: m
            .ordenes()
            .map(|o| (o.de(), o.a(), o.encargo(), o.desde()))
            .collect(),
        grupo: m.grupo().integrantes().iter().copied().collect(),
        relaciones: m
            .relaciones()
            .iter()
            .filter(|r| {
                matches!(
                    r.tipo(),
                    T::Gobierna
                        | T::MatadoPor
                        | T::HeridoPor
                        | T::IncendiadoPor
                        | T::PrisioneroDe
                        | T::EsclavoDe
                        | T::EnemigoDe
                        | T::PactoCon
                        | T::AmigoDe
                )
            })
            .map(|r| {
                let (a, b) = r.extremos();
                // Una simétrica vale igual para los dos lados.
                let (a, b) = if r.tipo().es_simetrica() && b < a {
                    (b, a)
                } else {
                    (a, b)
                };
                (r.tipo(), a, b)
            })
            .collect(),
        companias: m
            .colectivos()
            .iter()
            .map(|c| (E::Colectivo(c.id()), c.lugar()))
            .filter(|(c, _)| m.viaje(*c).is_none_or(|v| !v.partio()))
            .collect(),
        salidas: m
            .viajes()
            .filter(|v| v.partio() && matches!(v.viajero(), E::Colectivo(_)))
            .map(|v| (v.viajero(), v.destino()))
            .collect(),
        muertos: m
            .actores()
            .iter()
            .filter(|a| a.caracteristicas().any(|c| c.como_str() == "muerto"))
            .map(|a| a.id())
            .collect(),
    }
}
/// «Nadin, Rashak y Tamin».
fn lista(nombres: &[&str]) -> String {
    match nombres {
        [] => String::new(),
        [uno] => (*uno).to_owned(),
        [otros @ .., ultimo] => format!("{} {}", otros.join(", "), y(ultimo)),
    }
}
/// «y Nadin», pero «e Idris».
fn y(nombre: &str) -> String {
    let con_i = nombre.to_lowercase().starts_with(['i', 'í']);
    format!("{} {nombre}", if con_i { "e" } else { "y" })
}
impl Cronica {
    pub fn entradas(&self) -> Vec<EntradaCronica> {
        // Un viaje se confirma entero: lo que pasó en el medio se anota
        // después, con su fecha.
        let mut e = self.entradas.clone();
        e.sort_by_key(|e| e.fecha);
        e
    }
    fn anotar(&mut self, fecha: Fecha, lugar: Option<IdLugar>, texto: String) {
        self.entradas.push(EntradaCronica {
            fecha,
            lugar,
            texto,
        });
    }
    pub fn decidir(&mut self, m: &Mundo, nombres: &Nombres, fecha: Fecha, opcion: &str) {
        let jugador = m.actor_jugador();
        // Si murió, el que elige es el que juega.
        if foto(m).muertos.contains(&jugador) {
            return;
        }
        let quien = nombres.nombre(E::Actor(jugador));
        self.anotar(
            fecha,
            m.ubicacion_actor(jugador),
            format!("{quien} decide: «{opcion}»."),
        );
    }
    /// Anota lo que cambió desde la última vez. Con `llego`, también a dónde
    /// llegó el jugador: en medio de un viaje todavía no llegó.
    pub fn observar(&mut self, m: &Mundo, nombres: &Nombres, fecha: Fecha, llego: bool) {
        let n = |e: E| nombres.nombre(e);
        let ahora = foto(m);
        let donde = m.ubicacion_actor(ahora.jugador);
        let jugador = n(E::Actor(ahora.jugador));
        // En un barco que está de paso, todavía no llegó.
        let de_paso = m.viaje_en_que_va(E::Actor(ahora.jugador)).is_some();
        if llego && !de_paso && donde != self.lugar {
            if let Some(l) = donde.filter(|_| self.lugar.is_some()) {
                let con: Vec<_> = ahora.grupo.iter().map(|&a| n(E::Actor(a))).collect();
                let con = match con.is_empty() {
                    true => String::new(),
                    false => format!(", con {}", lista(&con)),
                };
                self.anotar(
                    fecha,
                    donde,
                    format!("{jugador} llega a {}{con}.", n(E::Lugar(l))),
                );
            }
            self.lugar = donde;
        }
        let Some(antes) = self.antes.replace(ahora.clone()) else {
            return;
        };
        if antes == ahora {
            return;
        }
        let vivo = |e: E| !matches!(e, E::Actor(a) if ahora.muertos.contains(&a));
        let preso = |a: E| {
            ahora
                .relaciones
                .iter()
                .any(|(t, x, _)| matches!(t, T::PrisioneroDe | T::EsclavoDe) && *x == a)
        };
        let mut frases: Vec<(E, String)> = vec![];
        for (i, e) in ahora.eventos.iter().enumerate() {
            let (de, nombre) = (E::Evento(e.id()), nombres.evento_en_frase(e.nombre()));
            if antes.eventos.get(i).is_none() {
                frases.push((de, format!("Empieza {nombre}.")));
            }
            if let Some(fin) = e.fin()
                && antes.eventos.get(i).is_none_or(|a| a.fin().is_none())
            {
                frases.push((
                    de,
                    match &fin.como {
                        Some(como) => format!("Termina {nombre}, {como}."),
                        None => format!("Termina {nombre}."),
                    },
                ));
            }
        }
        // Primero las muertes, que explican lo demás.
        for &a in ahora.muertos.difference(&antes.muertos) {
            let a = E::Actor(a);
            let quien = ahora
                .relaciones
                .iter()
                .find(|(t, x, _)| *t == T::MatadoPor && *x == a)
                .map(|r| r.2);
            frases.push((
                a,
                match quien {
                    Some(q) => format!("{} mata a {}.", n(q), n(a)),
                    None => format!("Muere {}.", n(a)),
                },
            ));
        }
        if ahora.jugador != antes.jugador {
            frases.push((
                E::Actor(ahora.jugador),
                format!("La historia sigue con {jugador}."),
            ));
        }
        for &(t, a, b) in antes.relaciones.difference(&ahora.relaciones) {
            if !vivo(a) || !vivo(b) {
                continue;
            }
            let frase = match t {
                T::PrisioneroDe | T::EsclavoDe if !preso(a) => {
                    format!("{} recupera la libertad.", n(a))
                }
                T::Gobierna => format!("{} pierde el gobierno de {}.", n(a), n(b)),
                T::PactoCon => format!("Se rompe el pacto entre {} {}.", n(a), y(n(b))),
                T::EnemigoDe => format!("{} {} dejan de ser enemigos.", n(a), y(n(b))),
                _ => continue,
            };
            frases.push((a, frase));
        }
        for &(de, a, que, cuando) in &ahora.ordenes {
            // Si se manda solo a viajar, ya se cuenta que sale.
            let sale = de == a && matches!(que, desert_tiger_core::Encargo::Viajar(_));
            if !sale && !antes.ordenes.contains(&(de, a, que, cuando)) {
                let (quien, que) = (E::Actor(de), nombres.encargo(que));
                let frase = if de == a {
                    format!("{} decide {que}.", n(quien))
                } else {
                    format!("{} le ordena a {} {que}.", n(quien), n(E::Actor(a)))
                };
                frases.push((quien, frase));
            }
        }
        for &(c, l) in &ahora.salidas {
            if !antes.salidas.contains(&(c, l)) {
                frases.push((c, format!("La {} sale hacia {}.", n(c), n(E::Lugar(l)))));
            }
        }
        for &(c, l) in &ahora.companias {
            if !antes.companias.contains(&(c, l)) {
                frases.push((
                    E::Lugar(l),
                    format!("La {} llega a {}.", n(c), n(E::Lugar(l))),
                ));
            }
        }
        for &(t, a, b) in ahora.relaciones.difference(&antes.relaciones) {
            let suyo = |e: E| {
                matches!(e, E::Actor(a) if a == ahora.jugador
                    || ahora.grupo.contains(&a)
                    || antes.grupo.contains(&a))
            };
            let frase = match t {
                T::Gobierna => format!("{} pasa a gobernar {}.", n(a), n(b)),
                T::IncendiadoPor => format!("{} incendia {}.", n(b), n(a)),
                T::PrisioneroDe => format!("{} cae en manos de {}.", n(a), n(b)),
                T::EsclavoDe => format!("{} pierde la libertad: ahora es de {}.", n(a), n(b)),
                T::PactoCon => format!("{} {} hacen un pacto.", n(a), y(n(b))),
                T::AmigoDe => format!("{} {} se hacen amigos.", n(a), y(n(b))),
                T::EnemigoDe if vivo(a) && vivo(b) => {
                    format!("{} {} quedan enemistados.", n(a), y(n(b)))
                }
                // Los golpes de los demás son demasiados.
                T::HeridoPor if vivo(a) && suyo(a) => format!("{} hiere a {}.", n(b), n(a)),
                _ => continue,
            };
            frases.push((a, frase));
        }
        // El grupo, si no se deshizo por una muerte o un cautiverio.
        if ahora.jugador == antes.jugador
            && vivo(E::Actor(ahora.jugador))
            && !preso(E::Actor(ahora.jugador))
        {
            for &a in ahora.grupo.difference(&antes.grupo) {
                frases.push((
                    E::Actor(a),
                    format!("{} se suma a {jugador}.", n(E::Actor(a))),
                ));
            }
            for &a in antes.grupo.difference(&ahora.grupo) {
                let a = E::Actor(a);
                if vivo(a) && !preso(a) {
                    frases.push((a, format!("{} se separa de {jugador}.", n(a))));
                }
            }
        }
        for (de, frase) in frases {
            let lugar = match de {
                E::Lugar(l) => Some(l),
                E::Evento(_) => m.relaciones().iter().find_map(|r| match r.extremos() {
                    (e, E::Lugar(l)) if e == de && r.tipo() == T::OcurreEn => Some(l),
                    _ => None,
                }),
                e => m.ubicacion_elemento(e),
            };
            self.anotar(fecha, lugar, frase);
        }
    }
}
const MESES: [&str; 12] = [
    "enero",
    "febrero",
    "marzo",
    "abril",
    "mayo",
    "junio",
    "julio",
    "agosto",
    "septiembre",
    "octubre",
    "noviembre",
    "diciembre",
];
/// «1 de marzo de 2025».
pub(crate) fn escribir_fecha(f: Fecha) -> String {
    let mes = MESES[usize::from(f.mes().numero()) - 1];
    format!("{} de {mes} de {}", f.dia(), f.anio())
}
/// La crónica para leer: cada día, con lo que pasó debajo.
pub fn escribir_cronica(entradas: &[EntradaCronica]) -> String {
    let mut lineas: Vec<String> = vec![];
    let mut dia = None;
    for e in entradas {
        if dia != Some(e.fecha) {
            if dia.is_some() {
                lineas.push(String::new());
            }
            dia = Some(e.fecha);
            lineas.push(escribir_fecha(e.fecha));
        }
        lineas.push(e.texto.clone());
    }
    lineas.join("\n")
}
