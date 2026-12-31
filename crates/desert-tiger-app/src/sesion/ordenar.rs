//! El jugador da una orden desde el campamento: a quién, qué y dónde. Se
//! pregunta igual que en un evento; la orden es la misma que da cualquiera.
use super::*;
use desert_tiger_core::{Encargo, ExtremoRelacion, LoteOperaciones, OperacionMundo};

/// Las que entran en la pantalla de una vez.
const POR_PAGINA: usize = 7;

pub(super) struct Ordenando {
    campamento: IdCampamento,
    a: Option<IdActor>,
    pagina: usize,
    pregunta: Pregunta,
    elecciones: Vec<Eleccion>,
}
#[derive(Clone, Copy, PartialEq)]
enum Pregunta {
    AQuien,
    Que,
    AdondeViaja,
    QueAsedia,
    QueIncendia,
    Dicho,
}
#[derive(Clone, Copy)]
enum Eleccion {
    Persona(IdActor),
    Preguntar(Pregunta),
    Mandar(Encargo),
    Mas,
    Salir,
}
impl Partida {
    fn a_quien_ordenar(&self) -> Vec<IdActor> {
        let jugador = self.mundo.actor_jugador();
        let mut todos = self.mundo.a_su_servicio(jugador);
        todos.retain(|&a| self.mundo.puede_ordenar(jugador, a));
        if compania_del_jugador(&self.mundo).is_some() {
            todos.insert(0, jugador);
        }
        todos
    }
    pub(super) fn puede_ordenar_algo(&self) -> bool {
        !self.a_quien_ordenar().is_empty()
    }
    pub(super) fn comenzar_orden(
        &mut self,
        campamento: IdCampamento,
    ) -> Result<VistaSesion, ErrorIntencion> {
        let VistaSesion::Acampando(v) = &self.vista else {
            return Err(ErrorIntencion::FaseIncompatible);
        };
        if v.id != campamento {
            return Err(ErrorIntencion::CampamentoNoVigente);
        }
        if !self.puede_ordenar_algo() {
            return Err(ErrorIntencion::FaseIncompatible);
        }
        self.ordenando = Some(Ordenando {
            campamento,
            a: None,
            pagina: 0,
            pregunta: Pregunta::AQuien,
            elecciones: vec![],
        });
        self.seguir_orden();
        Ok(self.vista())
    }
    pub(super) fn responder_orden(&mut self, opcion: usize) -> Result<VistaSesion, ErrorIntencion> {
        let o = self
            .ordenando
            .as_mut()
            .ok_or(ErrorIntencion::FaseIncompatible)?;
        let eleccion = *o
            .elecciones
            .get(opcion)
            .ok_or(ErrorIntencion::OpcionNoVigente)?;
        let pagina = std::mem::take(&mut o.pagina);
        match eleccion {
            Eleccion::Persona(a) => {
                o.a = Some(a);
                o.pregunta = Pregunta::Que;
            }
            Eleccion::Preguntar(p) => o.pregunta = p,
            Eleccion::Mas => o.pagina = pagina + 1,
            Eleccion::Mandar(encargo) => {
                o.pregunta = Pregunta::Dicho;
                let a = o.a.ok_or(ErrorIntencion::FaseIncompatible)?;
                let orden = OperacionMundo::Ordenar {
                    de: self.mundo.actor_jugador(),
                    a,
                    encargo,
                    desde: self.mundo.fecha(),
                };
                if let Err(e) = self.mundo.aplicar_lote(LoteOperaciones::uno(orden)) {
                    self.fatal(CodigoFatalSesion::EstadoInconsistente, e.to_string());
                    return Ok(self.vista());
                }
            }
            Eleccion::Salir => {
                let campamento = o.campamento;
                self.ordenando = None;
                if let Err(e) = self.reconstruir_campamento(campamento) {
                    self.fatal(CodigoFatalSesion::EstadoInconsistente, e);
                }
                return Ok(self.vista());
            }
        }
        self.seguir_orden();
        Ok(self.vista())
    }
    fn seguir_orden(&mut self) {
        if let Err(e) = self.preguntar_orden() {
            self.fatal(CodigoFatalSesion::EstadoInconsistente, e);
        }
    }
    /// Adonde el jugador podría ir, o que conoce alguno de los dos, si hay
    /// por dónde.
    fn adonde_mandar(&self, a: IdActor, para: Pregunta) -> Vec<(String, Eleccion)> {
        let jugador = self.mundo.actor_jugador();
        let nombres = &self.contenido.eventos().nombres;
        let aca = self.mundo.ubicacion_actor(a);
        let viajero = self
            .mundo
            .colectivo_de(a)
            .map_or(ExtremoRelacion::Actor(a), ExtremoRelacion::Colectivo);
        let llega = |l| {
            aca == Some(l)
                || acciones::planear_viaje_simple(&self.mundo, viajero, l, self.inicio).is_some()
        };
        let mut lugares =
            acciones::destinos_seleccionables_jugador(&self.mundo).unwrap_or_default();
        for quien in [jugador, a] {
            lugares.extend(self.mundo.lugares_conocidos(quien).unwrap_or_default());
        }
        if let Some(c) = self.mundo.compania_que_lleva(a) {
            lugares.extend(acciones::destinos_de_compania(&self.mundo, c));
        }
        lugares.extend(aca);
        lugares.sort_unstable();
        lugares.dedup();
        // Ni la ciudad propia ni la de aquel a quien sirve.
        let mut mios: Vec<_> = (self.mundo.actores().iter())
            .map(|g| g.id())
            .filter(|&g| self.mundo.a_su_servicio(g).contains(&jugador))
            .collect();
        mios.push(jugador);
        lugares
            .into_iter()
            .filter_map(|l| {
                let lugar = self.mundo.lugar(l).filter(|l| !l.es_region())?;
                let ajeno = || self.mundo.gobernantes(l).any(|g| !mios.contains(&g));
                // Con un pacto de por medio, el asedio no empezaría.
                let pacto = || {
                    self.mundo
                        .gobernantes(l)
                        .any(|g| mios.iter().any(|&m| self.mundo.hay_pacto(g, m)))
                };
                let encargo = if para == Pregunta::QueIncendia {
                    let ardio = lugar
                        .caracteristicas()
                        .any(|c| c.como_str() == "incendiado");
                    (!ardio && ajeno()).then_some(Encargo::Incendiar(l))?
                } else if para == Pregunta::QueAsedia {
                    (ajeno() && !pacto()).then(|| nombres.encargo_de_asediar(l))??
                } else if aca == Some(lugar.id()) {
                    return None;
                } else {
                    Encargo::Viajar(l)
                };
                if !llega(l) {
                    return None;
                }
                let nombre = nombres.nombre(ExtremoRelacion::Lugar(l)).to_owned();
                Some((nombre, Eleccion::Mandar(encargo)))
            })
            .collect()
    }
    fn preguntar_orden(&mut self) -> Result<(), String> {
        let id = self.eventos.nueva_presentacion()?;
        let o = self.ordenando.as_ref().ok_or("no se está ordenando nada")?;
        let nombres = &self.contenido.eventos().nombres;
        let jugador = self.mundo.actor_jugador();
        let nombre = |a| {
            if a == jugador {
                return "tu compañía".to_owned();
            }
            nombres.nombre(ExtremoRelacion::Actor(a)).to_owned()
        };
        let a = o.a.unwrap_or(self.mundo.actor_jugador());
        let volver = |p| ("Otra cosa".to_owned(), Eleccion::Preguntar(p));
        let salir = |s: &str| (s.to_owned(), Eleccion::Salir);
        let (texto, todas, ultima) = match o.pregunta {
            Pregunta::AQuien => (
                "¿A quién?".to_owned(),
                self.a_quien_ordenar()
                    .into_iter()
                    .map(|a| (nombre(a), Eleccion::Persona(a)))
                    .collect(),
                salir("A nadie"),
            ),
            Pregunta::Que => {
                let mut que = vec![(
                    "Viajar".to_owned(),
                    Eleccion::Preguntar(Pregunta::AdondeViaja),
                )];
                for (texto, p) in [
                    ("Asediar una ciudad", Pregunta::QueAsedia),
                    ("Incendiar una ciudad", Pregunta::QueIncendia),
                ] {
                    if self.mundo.puede_asediar(a) && !self.adonde_mandar(a, p).is_empty() {
                        que.push((texto.to_owned(), Eleccion::Preguntar(p)));
                    }
                }
                if self.mundo.ubicacion_actor(a) != Some(self.mundo.ubicacion_grupo()) {
                    que.push((
                        "Volver con vos".to_owned(),
                        Eleccion::Mandar(Encargo::Volver),
                    ));
                }
                let texto = match self.mundo.orden_de(a) {
                    Some(antes) => format!(
                        "{} todavía tiene otra orden: {}. ¿Qué tiene que hacer ahora?",
                        nombre(a),
                        nombres.encargo(antes.encargo())
                    ),
                    None => format!("¿Qué tiene que hacer {}?", nombre(a)),
                };
                (texto, que, salir("Nada"))
            }
            Pregunta::AdondeViaja => (
                format!("¿Adónde va {}?", nombre(a)),
                self.adonde_mandar(a, Pregunta::AdondeViaja),
                volver(Pregunta::Que),
            ),
            Pregunta::QueAsedia => (
                format!("¿Qué ciudad asedia {}?", nombre(a)),
                self.adonde_mandar(a, Pregunta::QueAsedia),
                volver(Pregunta::Que),
            ),
            Pregunta::QueIncendia => (
                format!("¿Qué ciudad incendia {}?", nombre(a)),
                self.adonde_mandar(a, Pregunta::QueIncendia),
                volver(Pregunta::Que),
            ),
            Pregunta::Dicho => (
                format!(
                    "La orden para {}: {}.",
                    nombre(a),
                    self.mundo
                        .orden_de(a)
                        .map_or("nada".into(), |o| nombres.encargo(o.encargo()))
                ),
                vec![],
                salir("Seguir en el campamento"),
            ),
        };
        let paginas = todas.len().div_ceil(POR_PAGINA).max(1);
        let mut lista: Vec<_> = todas
            .into_iter()
            .skip(o.pagina % paginas * POR_PAGINA)
            .take(POR_PAGINA)
            .collect();
        if paginas > 1 {
            lista.push(("Ver más".to_owned(), Eleccion::Mas));
        }
        lista.push(ultima);
        let (textos, elecciones) = lista.into_iter().unzip();
        let donde = (self.mundo.ubicacion_grupo(), self.mundo.fecha());
        let vista = VistaEvento::pregunta(id, "Dar órdenes", texto, textos, donde);
        if let Some(o) = self.ordenando.as_mut() {
            o.elecciones = elecciones;
        }
        self.vista = VistaSesion::EsperandoDecisionEvento(vista);
        Ok(())
    }
}
