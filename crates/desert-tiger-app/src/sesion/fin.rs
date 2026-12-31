//! El final de la partida y su epílogo. Todo lo que cuenta sale del mundo.
use super::*;
use desert_tiger_core::{ExtremoRelacion as E, TipoRelacion as T};

impl Partida {
    /// Cierra la partida: por un evento que la terminó, o porque murió el
    /// jugador y nadie sigue su historia.
    pub(super) fn terminar_partida(&mut self) {
        let jugador = self.mundo.actor_jugador();
        let murio = self
            .mundo
            .actor(jugador)
            .is_some_and(|a| a.caracteristicas().any(|c| c.como_str() == "muerto"));
        let (titulo, gana) = match self.eventos.desenlace() {
            Some(d) if d.gana || !murio => (d.titulo.clone(), d.gana),
            _ => (
                format!("La muerte de {}", self.nombrar(E::Actor(jugador))),
                false,
            ),
        };
        self.anotar_cronica();
        self.vista = VistaSesion::Fin(VistaFin {
            cronica: crate::escribir_cronica(&self.cronica()),
            titulo,
            gana,
            texto: self.epilogo(gana),
        });
        self.ataque = None;
        self.espera = None;
        self.acampada = None;
        self.ejecucion = None;
        self.continuacion_evento = None;
    }
    fn nombrar(&self, e: E) -> String {
        self.contenido.eventos().nombres.nombre(e).to_owned()
    }
    fn con(&self, a: E, tipo: T) -> Option<String> {
        self.mundo.relaciones().iter().find_map(|r| {
            let (o, d) = r.extremos();
            (r.tipo() == tipo && o == a).then(|| self.nombrar(d))
        })
    }
    /// «Nadin vive, en Zarabad.»
    fn destino_de(&self, actor: IdActor) -> String {
        let (a, nombre) = (E::Actor(actor), self.nombrar(E::Actor(actor)));
        let muerto = self
            .mundo
            .actor(actor)
            .is_some_and(|a| a.caracteristicas().any(|c| c.como_str() == "muerto"));
        if muerto {
            return match self.con(a, T::MatadoPor) {
                Some(quien) => format!("{nombre} murió a manos de {quien}."),
                None => format!("{nombre} murió."),
            };
        }
        let donde = self
            .mundo
            .ubicacion_actor(actor)
            .map(|l| format!(", en {}", self.nombrar(E::Lugar(l))))
            .unwrap_or_default();
        if let Some(quien) = self.con(a, T::PrisioneroDe) {
            format!("{nombre} sigue en manos de {quien}{donde}.")
        } else if let Some(quien) = self.con(a, T::EsclavoDe) {
            format!("{nombre} todavía le pertenece a {quien}{donde}.")
        } else {
            format!("{nombre} vive{donde}.")
        }
    }
    fn epilogo(&self, gana: bool) -> String {
        let hoy = self.mundo.fecha();
        let jugador = self.mundo.actor_jugador();
        // Con quién empezó la partida, si no es el mismo.
        let inicial = self.contenido.instanciar_estado().ok().map(|(m, _)| m);
        let mut suyos = vec![jugador];
        let mut lineas = vec![];
        if gana {
            lineas.push("Ganaste.".to_owned());
        }
        if let Some(m) = &inicial {
            if m.actor_jugador() != jugador {
                suyos.insert(0, m.actor_jugador());
            }
            let dias = hoy.ordinal().saturating_sub(m.fecha().ordinal());
            lineas.push(match dias {
                0 => "Todo pasó en un día.".to_owned(),
                1 => "Pasó un día.".to_owned(),
                n => format!("Pasaron {n} días."),
            });
        }
        lineas.push(String::new());
        lineas.extend(suyos.iter().map(|&a| self.destino_de(a)));
        // Los que tuvieron que ver con ellos y están en el mapa.
        let mut otros = vec![];
        for r in self.mundo.relaciones() {
            if let (E::Actor(a), E::Actor(b)) = r.extremos() {
                for (uno, otro) in [(a, b), (b, a)] {
                    if suyos.contains(&uno)
                        && !suyos.contains(&otro)
                        && !otros.contains(&otro)
                        && self.mundo.ubicacion_actor(otro).is_some()
                    {
                        otros.push(otro);
                    }
                }
            }
        }
        // Y los que gobernaban cuando empezó, aunque no los haya conocido.
        for r in inicial.iter().flat_map(|m| m.relaciones()) {
            if let (T::Gobierna, E::Actor(a)) = (r.tipo(), r.extremos().0)
                && !suyos.contains(&a)
                && !otros.contains(&a)
            {
                otros.push(a);
            }
        }
        lineas.extend(otros.into_iter().map(|a| self.destino_de(a)));
        lineas.push(String::new());
        for r in self.mundo.relaciones() {
            let (quien, lugar) = r.extremos();
            if r.tipo() == T::Gobierna {
                let ardio = match self.con(lugar, T::IncendiadoPor) {
                    Some(autor) => format!(" La incendió {autor}."),
                    None => String::new(),
                };
                lineas.push(format!(
                    "En {} gobierna {}.{ardio}",
                    self.nombrar(lugar),
                    self.nombrar(quien)
                ));
            }
        }
        lineas.join("\n")
    }
}
