use super::*;
use crate::encuentro::{
    FichaEncuentro, ObjetivoAtaque, TerrenoEncuentro, VistaEncuentro, VozFicha,
};
use desert_tiger_core::azar::{huella, mezclar};
use desert_tiger_core::encuentros::{Arma, Pieza, ResultadoGolpe};
use desert_tiger_core::encuentros::{
    Asentamiento, Celda, ClaseDistraccion, ClaseGenerico, Desenlace, Encuentro, Identidad, Mision,
    ResultadoFicha, SituacionMision, Suceso, Terreno, TipoEscenario, TipoPlan, misiones_posibles,
    responsable,
};
use desert_tiger_core::{Caracteristica, ExtremoRelacion, OperacionMundo, TipoRelacion};
/// Textos de presentación del escenario por terreno y asentamiento: el del
/// comienzo y el de mientras dura la pelea.
fn presentacion(tipo: TipoEscenario) -> (&'static str, &'static str) {
    match (tipo.asentamiento, tipo.terreno) {
        (Asentamiento::Palacio, _) => (
            "Te preparás para entrar en un palacio de amplios salones, columnas y accesos vigilados.",
            "El grupo avanza entre columnas y salones para alcanzar a su objetivo.",
        ),
        (Asentamiento::GranPuerto, _) => (
            "Te preparás para entrar en el gran puerto: un recinto amurallado, con la aduana junto al portón, depósitos de mercadería y barcos amarrados a los muelles.",
            "El grupo avanza entre depósitos, pilas de carga y muelles para alcanzar a su objetivo.",
        ),
        (Asentamiento::Fuerte, _) => (
            "Te preparás para entrar en un fuerte: murallas gruesas con torres, una puerta entre dos de ellas y, adentro, la ciudadela en terrazas donde está quien manda.",
            "El grupo avanza por el patio del fuerte, bajo la mirada de las torres, para alcanzar a su objetivo.",
        ),
        (Asentamiento::Campamento, terreno) => (
            match terreno {
                Terreno::Bosque => {
                    "Te preparás para atacar un campamento en el bosque. Más allá de los árboles, los defensores vigilan los dos pasos de un barranco seco."
                }
                Terreno::Costa => {
                    "Te preparás para atacar un campamento junto a la costa. Los defensores vigilan los dos pasos de un barranco seco."
                }
                Terreno::Ribera => {
                    "Te preparás para atacar un campamento junto al río. Los defensores vigilan los dos pasos de un barranco seco."
                }
                Terreno::Pantano => {
                    "Te preparás para atacar un campamento en el pantano. Los defensores vigilan los dos pasos de un barranco seco."
                }
                Terreno::Descampado => {
                    "Te preparás para atacar un campamento en campo abierto. Los defensores vigilan los dos pasos de un barranco seco."
                }
                Terreno::Ladera | Terreno::Calles => {
                    "Te preparás para atacar un campamento entre las lomas. Más allá de las rocas, los defensores vigilan los dos pasos de un barranco seco."
                }
            },
            "El grupo busca abrirse paso entre las rocas y los defensores para alcanzar a su objetivo.",
        ),
        (Asentamiento::Ninguno, Terreno::Calles) => (
            "Te preparás para atacar entre las calles y callejones de la ciudad.",
            "El grupo se abre paso entre las manzanas y sus defensores.",
        ),
        (Asentamiento::Ninguno, Terreno::Bosque) => (
            "Te preparás para atacar en un bosque. Los troncos obligan a buscar pasos entre los árboles.",
            "El grupo maniobra entre los troncos para alcanzar a su objetivo.",
        ),
        (Asentamiento::Ninguno, Terreno::Ladera) => (
            "Te preparás para atacar entre rocas y desniveles. Los vacíos dejan un paso estrecho por la ladera.",
            "El grupo avanza por los pasos de la ladera, entre las rocas y sus adversarios.",
        ),
        (Asentamiento::Ninguno, Terreno::Costa) => (
            "Te preparás para atacar en la playa, entre rocas dispersas y la orilla. El agua limita el terreno transitable.",
            "El grupo avanza por la arena y busca paso entre las rocas de la costa.",
        ),
        (Asentamiento::Ninguno, Terreno::Ribera) => (
            "Te preparás para atacar en la orilla del río, entre rocas dispersas. El agua limita el terreno transitable.",
            "El grupo avanza por la orilla y busca paso entre las rocas.",
        ),
        (Asentamiento::Ninguno, Terreno::Pantano) => (
            "Te preparás para atacar en el pantano. El agua estancada limita el terreno transitable.",
            "El grupo avanza por la tierra firme del pantano, buscando paso.",
        ),
        (Asentamiento::Ninguno, Terreno::Descampado) => (
            "Te preparás para atacar en campo abierto, entre rocas sueltas. No hay dónde esconderse.",
            "El grupo cruza el descampado para alcanzar a su objetivo.",
        ),
    }
}
#[derive(Clone)]
pub(super) struct AtaqueActivo {
    id: u64,
    captor_rescate: Option<IdActor>,
    rescate_confirmado: bool,
    botin_confirmado: bool,
    consecuencias_cierre_confirmadas: bool,
    /// Quien pasó a buscar al grupo por un crimen visto (contrato 15, 4.18).
    buscados_por: Option<IdActor>,
    pub(super) motor: Encuentro,
    azar: ChaCha12Rng,
    pendiente: Option<VistaEncuentro>,
    secuencia: u64,
    fronteras: std::collections::BTreeSet<&'static str>,
    /// Encuadre del último pulso, elegido al avanzar.
    encuadre: Option<crate::encuentro::EncuadreEncuentro>,
    /// Si el grupo ya vio rivales: el primer avistamiento se encuadra una vez.
    rivales_vistos: bool,
    /// Efectos del último pulso.
    efectos: Vec<crate::encuentro::EfectoVisible>,
    /// Sangre de los pulsos anteriores al último.
    manchas: Vec<crate::encuentro::ManchaVisible>,
    /// Texto del registro de desarrollo aún no entregado a la interfaz.
    pub(super) registro: String,
}
impl AtaqueActivo {
    /// Si consiguió lo que vino a buscar.
    pub(super) fn logrado(&self) -> bool {
        if self.motor.botin.is_some() {
            self.botin_confirmado
        } else if self.motor.rescate {
            self.rescate_confirmado
        } else {
            self.motor.desenlace == Some(Desenlace::Exito)
        }
    }
    /// Un ataque que empieza, con la cabecera de su registro.
    pub(super) fn nuevo(
        id: u64,
        motor: Encuentro,
        azar: ChaCha12Rng,
        captor_rescate: Option<IdActor>,
        contenido: &ContenidoValidado,
    ) -> Self {
        let mut activo = AtaqueActivo {
            captor_rescate,
            rescate_confirmado: false,
            botin_confirmado: false,
            consecuencias_cierre_confirmadas: false,
            buscados_por: None,
            id,
            motor,
            azar,
            pendiente: None,
            secuencia: 0,
            fronteras: Default::default(),
            encuadre: None,
            rivales_vistos: false,
            efectos: vec![],
            manchas: vec![],
            registro: String::new(),
        };
        let nombre = |i| nombre_de(contenido, i);
        let objetivo = activo
            .motor
            .objetivo
            .and_then(|id| activo.motor.ficha(id))
            .map(|f| nombre(f.identidad))
            .unwrap_or_else(|| "un objetivo".into());
        activo.registro = super::registro_combate::cabecera(&activo.motor, &objetivo, &nombre);
        activo
    }
}
/// La gente tigre tiene su propia garganta.
/// El nombre de una ficha: el del actor, o «Guardia N» y «Sirviente N» para
/// los genéricos (contrato 15, 4.14).
pub(super) fn nombre_de(c: &ContenidoValidado, identidad: Identidad) -> String {
    match identidad {
        Identidad::Actor(actor) => c
            .presentacion()
            .actor(actor)
            .map(|a| a.nombre().to_owned())
            .unwrap_or_else(|| "Combatiente".into()),
        Identidad::Generico { clase, numero } => format!(
            "{} {numero}",
            match clase {
                ClaseGenerico::Guardia => "Guardia",
                ClaseGenerico::Sirviente => "Sirviente",
                ClaseGenerico::GuardiaCiudad => "Guardia de la ciudad",
                ClaseGenerico::Soldado => "Soldado",
                ClaseGenerico::Gente { sitio, quieto } => {
                    c.gente().nombre(sitio, quieto, numero).unwrap_or("Vecino")
                }
            }
        ),
    }
}
/// La voz de una ficha. Los genéricos hablan con voz humana.
fn voz(m: &Mundo, identidad: Identidad) -> VozFicha {
    let tigre = identidad
        .actor()
        .and_then(|a| m.actor(a))
        .is_some_and(|a| a.caracteristicas().any(|c| c.como_str() == "hombreTigre"));
    if tigre {
        VozFicha::Tigre
    } else {
        VozFicha::Humana
    }
}
pub(super) fn cautivo(m: &Mundo, a: IdActor) -> bool {
    m.relaciones()
        .iter()
        .any(|r| r.tipo() == TipoRelacion::PrisioneroDe && r.origen() == ExtremoRelacion::Actor(a))
}
/// El jugador y los integrantes vivos del grupo, en ese orden.
pub(super) fn grupo_de_ataque(m: &Mundo) -> Vec<IdActor> {
    std::iter::once(m.actor_jugador())
        .chain(m.grupo().integrantes().iter().copied())
        .filter(|&id| {
            m.actor(id)
                .is_some_and(|a| !a.caracteristicas().any(|c| c.como_str() == "muerto"))
        })
        .collect()
}
/// Lo que el mundo admite en el lugar del grupo, si el jugador puede atacar:
/// no está en un colectivo ni cautivo, muerto o incapacitado (contrato 15,
/// 4.11).
fn misiones(m: &Mundo) -> Vec<Mision> {
    if m.colectivo_de(m.actor_jugador()).is_some()
        || cautivo(m, m.actor_jugador())
        || m.actor(m.actor_jugador()).is_none_or(|a| {
            a.caracteristicas()
                .any(|c| matches!(c.como_str(), "muerto" | "incapacitado"))
        })
    {
        return vec![];
    }
    misiones_posibles(m, &grupo_de_ataque(m))
}
pub(super) fn objetivos(m: &Mundo, c: &ContenidoValidado) -> Vec<ObjetivoAtaque> {
    misiones(m)
        .into_iter()
        .filter_map(|mision| match mision {
            Mision::Matar(actor) => Some(ObjetivoAtaque {
                actor,
                nombre: c.presentacion().actor(actor)?.nombre().to_owned(),
            }),
            _ => None,
        })
        .collect()
}
/// Los cautivos que se pueden rescatar: quien los tiene no es del grupo.
pub(super) fn objetivos_rescate(m: &Mundo, c: &ContenidoValidado) -> Vec<ObjetivoAtaque> {
    let grupo = grupo_de_ataque(m);
    misiones(m)
        .into_iter()
        .filter_map(|mision| {
            let Mision::Rescatar(actor) = mision else {
                return None;
            };
            let situacion = SituacionMision {
                lugar: m.ubicacion_grupo(),
                grupo: grupo.clone(),
                mision,
                hora: desert_tiger_core::encuentros::HORA_DE_LLEGADA,
            };
            responsable(m, &situacion).filter(|captor| !grupo.contains(captor))?;
            Some(ObjetivoAtaque {
                actor,
                nombre: c.presentacion().actor(actor)?.nombre().into(),
            })
        })
        .collect()
}
pub(super) fn objetivos_objeto(m: &Mundo, c: &ContenidoValidado) -> Vec<crate::ObjetivoObjeto> {
    misiones(m)
        .into_iter()
        .filter_map(|mision| match mision {
            Mision::Robar(objeto) => Some(crate::ObjetivoObjeto {
                objeto,
                nombre: c.presentacion().objeto(objeto)?.nombre.clone(),
            }),
            _ => None,
        })
        .collect()
}
fn tiempo_encuentro(pulso: u64) -> Result<desert_tiger_core::TiempoAccion, String> {
    let segundos = 600u128 + u128::from(pulso) * 6;
    let partes = segundos * 2_400_000_000u128 / 86_400;
    Ok(desert_tiger_core::TiempoAccion {
        duracion: Duracion::desde_dias(
            u32::try_from(partes / 2_400_000_000).map_err(|_| "duración fuera de rango")?,
        ),
        fraccion: FraccionDia::nueva((partes % 2_400_000_000) as u32)
            .map_err(|_| "fracción fuera de rango")?,
    })
}
/// La decisión que el plan del grupo ofrece, en palabras: qué pasa y qué
/// puede elegir el jugador.
fn decision_visible(
    m: &Encuentro,
    nombre: &impl Fn(Identidad) -> String,
) -> Option<crate::encuentro::DecisionVisible> {
    use desert_tiger_core::encuentros::{MotivoBloqueo, Opcion, Situacion};
    let o = m.oportunidad()?;
    let de_ficha = |id| m.ficha(id).map(|f| nombre(f.identidad));
    let texto = match &o.situacion {
        Situacion::Descubiertos => {
            let guardia = m.sucesos.iter().find_map(|s| match s {
                Suceso::Alarma { guardia, .. } => de_ficha(*guardia),
                _ => None,
            });
            match guardia {
                Some(g) => format!("¡{g} da la alarma! Los descubrieron. ¿Qué hacen?"),
                None => "¡Los descubrieron! ¿Qué hacen?".into(),
            }
        }
        Situacion::EnPosicion => {
            let objetivo = m
                .objetivo
                .and_then(de_ficha)
                .unwrap_or_else(|| "el objetivo".into());
            format!(
                "Se acercaron a {objetivo} y los guardias no los vieron. \
                 ¿Se escabullen hasta él o forman línea y cargan?"
            )
        }
        Situacion::SinPasoOculto
            if m.plan_activo(true)
                .is_some_and(|p| p.tipo == TipoPlan::Salir) =>
        {
            "Ya lo tienen, pero esperaron y no hay forma de salir sin que los vean. \
             ¿Salen a la carrera o esperan otra vuelta?"
                .into()
        }
        Situacion::SinPasoOculto => "Esperaron a que la ronda pasara, pero no hay forma de \
             acercarse sin que los vean. ¿Forman línea y cargan, van a la carrera o se retiran?"
            .into(),
        Situacion::Liberado => {
            let cautivo = m
                .objetivo
                .and_then(de_ficha)
                .unwrap_or_else(|| "el cautivo".into());
            format!(
                "¡{cautivo} está libre, pero la alarma ya sonó! \
                 ¿Se hacen fuertes con él o salen corriendo?"
            )
        }
        Situacion::Rodeados => {
            "Tienen lo que vinieron a buscar, pero los guardias les cierran el camino a la salida."
                .into()
        }
        Situacion::Inactividad => "Nadie da el primer paso: ni el grupo avanza ni los defensores \
             salen a buscarlo. ¿Avanzan, esperan o se retiran?"
            .into(),
        Situacion::SinAvance => {
            let motivo = m
                .plan_activo(true)
                .and_then(|p| p.bloqueo)
                .or_else(|| m.planes().iter().find_map(|p| p.bloqueo));
            match motivo {
                Some(MotivoBloqueo::SinRuta) => {
                    "El grupo no encuentra una ruta practicable hacia su siguiente objetivo."
                }
                Some(MotivoBloqueo::ParticipanteNoDisponible) => {
                    "No hay un participante disponible para continuar esta tarea."
                }
                Some(MotivoBloqueo::SinParticipantes) => {
                    "El plan no tiene participantes asignados."
                }
                Some(MotivoBloqueo::PresupuestoAgotado) => "Se alcanzó el límite de planificación.",
                _ => "El grupo no consigue avanzar.",
            }
            .into()
        }
        Situacion::NoLograTrepar { ficha, salto } => {
            let quien = de_ficha(*ficha).unwrap_or_else(|| "El grupo".into());
            let que = if *salto { "saltar" } else { "trepar" };
            if m.retirandose() {
                format!(
                    "{quien} no logra {que}: ya lo intentó todo. Hay otro camino. \
                     ¿Sigue intentando o buscan otro camino?"
                )
            } else {
                format!(
                    "{quien} no logra {que}: ya lo intentó todo. Hay otro camino. \
                     ¿Sigue intentando, buscan otro camino o se retiran?"
                )
            }
        }
        Situacion::PuertaResiste { ficha, .. } => {
            let quien = de_ficha(*ficha).unwrap_or_else(|| "El grupo".into());
            if m.retirandose() {
                format!(
                    "La puerta no cede: {quien} ya lo intentó todo. Hay otro camino. \
                     ¿Siguen intentando o buscan otro camino?"
                )
            } else {
                format!(
                    "La puerta no cede: {quien} ya lo intentó todo. Hay otro camino. \
                     ¿Siguen intentando, buscan otro camino o se retiran?"
                )
            }
        }
        Situacion::EvacuacionIncompleta { caidos } => format!(
            "Quedan adentro, caídos: {}.",
            caidos
                .iter()
                .filter_map(|id| de_ficha(*id))
                .map(|n| n.to_string())
                .collect::<Vec<_>>()
                .join(", ")
        ),
    };
    let etiqueta = |opcion: Opcion| -> &'static str {
        match opcion {
            Opcion::DejarDecidir => "Que decidan ellos",
            Opcion::Cargar
                if matches!(
                    o.situacion,
                    Situacion::EnPosicion | Situacion::SinPasoOculto
                ) =>
            {
                "Formar línea y cargar"
            }
            Opcion::Cargar => "¡A la carga!",
            Opcion::Escabullirse => "Escabullirse hasta el objetivo",
            Opcion::Defenderse if o.situacion == Situacion::Liberado => "Hacerse fuertes con él",
            Opcion::Defenderse => "Hacerse fuertes y defenderse",
            Opcion::PorElObjetivo if o.situacion == Situacion::SinPasoOculto && m.rescate => {
                "A la carrera por el cautivo"
            }
            Opcion::PorElObjetivo
                if o.situacion == Situacion::SinPasoOculto && m.botin.is_some() =>
            {
                "A la carrera: tomar el botín y huir"
            }
            Opcion::PorElObjetivo if o.situacion == Situacion::SinPasoOculto => {
                "A la carrera por el objetivo"
            }
            Opcion::PorElObjetivo if m.rescate => "Ir por el cautivo",
            Opcion::PorElObjetivo if m.botin.is_some() => "Ir por el botín",
            Opcion::PorElObjetivo => "Ir por el objetivo",
            Opcion::Retirarse => "Retirarse",
            Opcion::AbrirsePaso => "Abrirse paso peleando",
            Opcion::SeguirSaliendo if o.situacion == Situacion::Liberado => "Salir corriendo",
            Opcion::SeguirSaliendo if o.situacion == Situacion::SinPasoOculto => {
                "Salir a la carrera"
            }
            Opcion::Esperar if o.situacion == Situacion::SinPasoOculto => "Esperar otra vuelta",
            Opcion::SeguirSaliendo => "Seguir saliendo",
            Opcion::Esperar => "Esperar",
            Opcion::Reintentar => "Reintentar",
            Opcion::Auxiliar => "Volver por ellos",
            Opcion::Abandonar => "Irse sin ellos",
            Opcion::SeguirIntentando => "Seguir intentando",
            Opcion::OtroCamino => "Buscar otro camino",
        }
    };
    let por_defecto = o.por_defecto();
    Some(crate::encuentro::DecisionVisible {
        texto,
        opciones: o.opciones.iter().map(|x| etiqueta(*x).to_owned()).collect(),
        por_defecto: o
            .opciones
            .iter()
            .position(|x| *x == por_defecto)
            .unwrap_or(0),
    })
}
/// El nombre de una pieza dentro de una frase: con la primera letra en
/// minúscula («su escudo mediano»).
fn en_frase(nombre: &str) -> String {
    let mut letras = nombre.chars();
    letras
        .next()
        .map(|p| p.to_lowercase().chain(letras).collect())
        .unwrap_or_default()
}

pub(super) fn vista(a: &AtaqueActivo, c: &ContenidoValidado, mundo: &Mundo) -> VistaEncuentro {
    let m = &a.motor;
    let nombre = |i| nombre_de(c, i);
    let finalizado = m.desenlace.is_some();
    let texto = if let Some(b) = &m.botin {
        let nombre = c
            .presentacion()
            .objeto(b.objeto)
            .map(|o| o.nombre())
            .unwrap_or("el tesoro");
        if let Some(fin) = m.desenlace {
            match fin {
                Desenlace::Exito => format!(
                    "Logran sacar {nombre} del lugar. El tesoro queda en posesión del líder del grupo."
                ),
                Desenlace::Retirada => {
                    format!("El grupo se retira sin conseguir recuperar {nombre}.")
                }
                Desenlace::Captura { .. } => "El grupo queda fuera de combate. La oposición captura a quienes logra alcanzar.".into(),
                Desenlace::Derrota => {
                    "El intento termina con el grupo fuera de combate. Las pérdidas permanecen."
                        .into()
                }
            }
        } else if b.portador.is_some() {
            format!("Ya tienen {nombre}. El grupo busca la salida para llevárselo.")
        } else if m.retirandose() {
            "El grupo intenta retirarse. El tesoro sigue en el lugar.".into()
        } else {
            format!(
                "El grupo intenta alcanzar {nombre}, recogerlo y sacarlo del lugar. No hace falta eliminar a todos los guardias."
            )
        }
    } else if m.rescate {
        let quien = nombre(m.fichas[m.indice_objetivo().unwrap()].identidad);
        if let Some(fin) = m.desenlace {
            match fin {
                Desenlace::Exito=>format!("Logran sacar a {quien} y el grupo alcanza la salida. El rescate ha terminado."),
                Desenlace::Retirada=>format!("El grupo se retira sin conseguir sacar a {quien}."),
                Desenlace::Captura {..}=>"El grupo queda fuera de combate. La oposición captura a quienes logra alcanzar.".into(),
                Desenlace::Derrota=>"El rescate termina con el grupo fuera de combate. Las pérdidas y heridas permanecen.".into(),
            }
        } else if m.retirandose() {
            format!(
                "El grupo intenta retirarse del lugar. {quien} necesita alcanzar la salida para quedar a salvo."
            )
        } else if m.objetivo_muerto() {
            format!("{quien} ha muerto. El grupo intenta salir con sus supervivientes.")
        } else if !m.fichas[m.indice_objetivo().unwrap()].cautivo {
            format!("{quien} ya está desatado. El grupo intenta llevarlo hasta la salida.")
        } else {
            format!(
                "El grupo busca alcanzar a {quien}, soltar sus ataduras y sacarlo del lugar. Los guardias intentarán impedirlo."
            )
        }
    } else if m.batalla.is_some() {
        let jefe = nombre(m.fichas[m.indice_objetivo().unwrap()].identidad);
        match m.desenlace {
            Some(Desenlace::Exito) => {
                format!("Los hombres de {jefe} dejan de pelear. El campo es de ustedes.")
            }
            Some(Desenlace::Retirada) => {
                format!("El grupo abandona la batalla. El campo queda para {jefe}.")
            }
            Some(_) => format!("Ya no queda nadie en pie de su lado. {jefe} ganó la batalla."),
            None if m.retirandose() => {
                "El grupo intenta salir de la batalla con sus compañeros.".into()
            }
            None => format!("Los dos bandos pelean en las calles. Enfrente manda {jefe}."),
        }
    } else if let Some(fin) = m.desenlace {
        match fin {
        Desenlace::Exito=>"El objetivo ha muerto. El grupo logra salir del lugar.".into(),
        Desenlace::Retirada=>"El grupo alcanza la salida y abandona el ataque. El objetivo sigue vivo.".into(),
        Desenlace::Captura{..}=>"El grupo queda fuera de combate. La oposición captura a quienes logra alcanzar.".into(),
        Desenlace::Derrota=>"El enfrentamiento termina con el grupo fuera de combate. Sus pérdidas y heridas permanecen.".into(),
    }
    } else if m.retirandose() {
        "El grupo intenta retirarse y sacar a sus compañeros del lugar.".into()
    } else if m.objetivo_muerto() {
        "El objetivo ha caído. El grupo busca la salida.".into()
    } else {
        let (inicio, curso) = presentacion(m.tipo);
        if m.pulso == 0 {
            inicio.into()
        } else {
            curso.into()
        }
    };
    let texto = if let Some(resultado) = &m.resultado {
        let quedaron: Vec<_> = resultado
            .fichas
            .iter()
            .filter_map(|(id, estado)| {
                let f = m.ficha(*id)?;
                if !f.aliado {
                    return None;
                }
                match estado {
                    ResultadoFicha::Capturado(_) => {
                        Some(format!("{} queda cautivo", nombre(f.identidad)))
                    }
                    ResultadoFicha::Permanece(_) => {
                        Some(format!("{} queda en el lugar", nombre(f.identidad)))
                    }
                    ResultadoFicha::Muerto => Some(format!("{} ha muerto", nombre(f.identidad))),
                    _ => None,
                }
            })
            .collect();
        if quedaron.is_empty() {
            texto
        } else {
            format!("{texto} {}.", quedaron.join("; "))
        }
    } else {
        texto
    };
    let texto = match a.buscados_por.filter(|_| finalizado) {
        Some(g) => format!(
            "{texto} Hubo testigos: desde ahora, {} los tiene por enemigos.",
            nombre_de(c, Identidad::Actor(g))
        ),
        None => texto,
    };
    let decision = if a.pendiente.is_none() {
        decision_visible(m, &nombre)
    } else {
        None
    };
    let mut celdas: Vec<TerrenoEncuentro> = m
        .voxeles()
        .map(|(p, _)| match m.terreno_recordado(p) {
            None => TerrenoEncuentro::Desconocido,
            Some(Celda::Aire) => TerrenoEncuentro::Aire,
            Some(Celda::Suelo) => TerrenoEncuentro::Suelo,
            Some(Celda::Muro | Celda::Solido(_)) => TerrenoEncuentro::Muro,
            Some(Celda::Vacio) => TerrenoEncuentro::Vacio,
            Some(Celda::Agua(agua)) => TerrenoEncuentro::Agua(agua),
        })
        .collect();
    for e in m.elementos_recordados() {
        use desert_tiger_core::encuentros::{ClaseElemento, EstadoPuerta};
        let (tipo, alto) = match e.clase {
            ClaseElemento::PuertaManual {
                estado: EstadoPuerta::Cerrada,
                ..
            } => (TerrenoEncuentro::PuertaCerrada, e.alto),
            ClaseElemento::PuertaManual {
                estado: EstadoPuerta::Abierta,
                ..
            } => (TerrenoEncuentro::PuertaAbierta, 1),
            ClaseElemento::Obstaculo => (TerrenoEncuentro::Obstaculo, e.alto),
            ClaseElemento::PresenciaProbable => (TerrenoEncuentro::Indefinido, 1),
        };
        for z in e.posicion.z..e.posicion.z.saturating_add(alto).min(m.altura) {
            let i = usize::from((z * m.alto + e.posicion.y) * m.ancho + e.posicion.x);
            if let Some(c) = celdas.get_mut(i)
                && *c != TerrenoEncuentro::Desconocido
            {
                *c = tipo;
            }
        }
    }
    let grupo = grupo_de_ataque(mundo);
    let fichas = m
        .fichas
        .iter()
        .filter(|f| m.ficha_observable(f))
        .map(|f| {
            let (guardia, hacia) = super::encuadre::guardia(m, f);
            FichaEncuentro {
                cautivo: f.cautivo,
                rescatado: m.rescate && Some(f.id) == m.objetivo,
                id: usize::from(f.id.0),
                impacto: m
                    .sucesos
                    .iter()
                    .filter_map(|s| match s {
                        // La marca del golpe: llegó (a la persona o al escudo)
                        // o falló (contrato 18, §7).
                        Suceso::Golpe {
                            blanco, resultado, ..
                        } if *blanco == f.id => Some(*resultado != ResultadoGolpe::Fallo),
                        _ => None,
                    })
                    .max(),
                nombre: nombre(f.identidad),
                x: f.posicion.x,
                y: f.posicion.y,
                z: f.posicion.z,
                aliado: f.aliado,
                golpes: f.golpes,
                salio: f.salio,
                transportado: f.transportado_por.is_some(),
                postura: super::encuadre::postura(m, f),
                distraido: !m.enterado(f.id) && m.vigia(f.id).is_some_and(|v| v.distraido()),
                // La guardia de la ciudad desprevenida se ve como quien pelea.
                presente: f.presente && !f.de_la_ciudad(),
                gente: matches!(
                    f.identidad,
                    Identidad::Generico {
                        clase: ClaseGenerico::Gente { .. },
                        ..
                    }
                ),
                dormido: f.dormido,
                letra: f
                    .clase_personaje
                    .and_then(|id| c.clases().presentacion.get(usize::from(id.0)))
                    .map_or('E', |p| p.letra),
                corta: [f.equipo.principal, f.equipo.secundaria]
                    .into_iter()
                    .flatten()
                    .find(|a| *a != Arma::Lanza),
                lanza: [f.equipo.principal, f.equipo.secundaria].contains(&Some(Arma::Lanza)),
                escudo: f.equipo.escudo.filter(|_| f.equipo.heridas_escudo < 2),
                tiro: m.sucesos.iter().find_map(|s| match s {
                    Suceso::Golpe {
                        atacante,
                        blanco,
                        forma,
                        ..
                    } if *atacante == f.id => {
                        let b = m.ficha(*blanco)?;
                        let paso = |a: u16, b: u16| (i32::from(b) - i32::from(a)).signum() as i8;
                        Some((
                            forma.medio.tiro()?,
                            (
                                paso(f.posicion.x, b.posicion.x),
                                paso(f.posicion.y, b.posicion.y),
                            ),
                        ))
                    }
                    _ => None,
                }),
                guardia,
                hacia,
                // Quien vigila sin cono muestra hacia dónde mira (4.17).
                mira: m
                    .vigia(f.id)
                    .filter(|_| !f.aliado && !f.cono_visible() && !f.dormido && !m.enterado(f.id))
                    .map(|v| v.mirada),
                voz: voz(mundo, f.identidad),
                colores: f
                    .identidad
                    .actor()
                    .filter(|a| grupo.contains(a))
                    .and_then(|a| c.presentacion().actor(a))
                    .map(|a| {
                        a.colores().unwrap_or_else(|| {
                            a.retrato()
                                .map_or(crate::ColoresActor::NEUTROS, |r| r.colores_calculados())
                        })
                    }),
            }
        })
        .collect();
    let detalle = m
        .sucesos
        .iter()
        .filter_map(|s| match s {
            Suceso::Golpe {
                atacante,
                blanco,
                resultado,
                reaccion,
                forma,
            } => {
                let at = m.ficha(*atacante)?;
                let bl = m.ficha(*blanco)?;
                (m.ficha_observable(at) && m.ficha_observable(bl)).then(|| {
                    let (a, b) = (nombre(at.identidad), nombre(bl.identidad));
                    // El escudo, con su nombre de `equipamiento.ron` (contrato
                    // 18, §7); roto, sigue en el equipo con sus heridas.
                    let escudo = || {
                        bl.equipo.escudo.map_or("escudo".to_string(), |e| {
                            en_frase(c.clases().nombre_pieza(e.clave()))
                        })
                    };
                    let al_irse = if *reaccion {
                        " al intentar alejarse"
                    } else {
                        ""
                    };
                    // El tiro (contrato 23, §8.3): sin «lo» ni «la».
                    if let Some(arma) = forma.medio.tiro() {
                        let clases = c.clases();
                        let tira = format!("{a} le tira {} a {b}", clases.proyectil(arma));
                        let mut frase = match resultado {
                            ResultadoGolpe::Acierto => format!("{tira} y le da."),
                            ResultadoGolpe::Fallo => format!("{tira}, pero no le da."),
                            ResultadoGolpe::EscudoDanado => {
                                format!("{tira} y le daña su {}.", escudo())
                            }
                            ResultadoGolpe::EscudoRoto => {
                                format!("{tira} y le rompe su {}.", escudo())
                            }
                        };
                        if at.equipo.municion() == 0 {
                            frase
                                .push_str(&format!(" {a} se quedó sin {}.", clases.municion(arma)));
                        }
                        return frase;
                    }
                    match resultado {
                        ResultadoGolpe::Acierto => format!("{a} alcanza a {b}{al_irse}."),
                        ResultadoGolpe::Fallo => format!("{a} no alcanza a {b}{al_irse}."),
                        ResultadoGolpe::EscudoDanado => {
                            format!("{a} le daña a {b} su {}{al_irse}.", escudo())
                        }
                        ResultadoGolpe::EscudoRoto => {
                            format!("{a} le rompe a {b} su {}{al_irse}.", escudo())
                        }
                    }
                })
            }
            Suceso::Salvado {
                ficha,
                por,
                pieza,
                medio,
            } => {
                let f = m.ficha(*ficha)?;
                let p = m.ficha(*por)?;
                let clave = match pieza {
                    Pieza::Casco(x) => x.clave(),
                    Pieza::Escudo(x) => x.clave(),
                };
                (m.ficha_observable(f) && m.ficha_observable(p)).then(|| {
                    format!(
                        "{} se salva del {} de {} gracias a su {}.",
                        nombre(f.identidad),
                        if matches!(medio, desert_tiger_core::encuentros::Medio::Tiro(_)) {
                            "tiro"
                        } else {
                            "golpe"
                        },
                        nombre(p.identidad),
                        en_frase(c.clases().nombre_pieza(clave))
                    )
                })
            }
            Suceso::Desvio {
                tirador,
                blanco,
                companero,
            } => {
                let t = m.ficha(*tirador)?;
                let b = m.ficha(*blanco)?;
                let k = m.ficha(*companero)?;
                let arma = t.equipo.distancia?;
                (m.ficha_observable(t) && m.ficha_observable(k)).then(|| {
                    format!(
                        "{} le tira {} a {} y le da a {}.",
                        nombre(t.identidad),
                        c.clases().proyectil(arma),
                        nombre(b.identidad),
                        nombre(k.identidad)
                    )
                })
            }
            Suceso::ObjetoRecogido { por } => Some(format!(
                "{} recoge el tesoro. Ahora debe alcanzar la salida.",
                nombre(m.ficha(*por)?.identidad)
            )),
            Suceso::Liberado { ficha, por } => Some(format!(
                "{} suelta las ataduras de {}. El grupo intenta llevarlo hasta la salida.",
                nombre(m.ficha(*por)?.identidad),
                nombre(m.ficha(*ficha)?.identidad)
            )),
            Suceso::Recogido { ficha, por } => Some(format!(
                "{} carga a {} para sacarlo.",
                nombre(m.ficha(*por)?.identidad),
                nombre(m.ficha(*ficha)?.identidad)
            )),
            Suceso::Oye { guardia, .. } => {
                let g = m.ficha(*guardia)?;
                m.ficha_observable(g)
                    .then(|| format!("{} oye algo y va a mirar.", nombre(g.identidad)))
            }
            Suceso::Distraccion { guardia, clase } => {
                let g = m.ficha(*guardia)?;
                m.ficha_observable(g).then(|| match clase {
                    ClaseDistraccion::Mira => {
                        format!("{} se distrae y mira para otro lado.", nombre(g.identidad))
                    }
                    ClaseDistraccion::SeAparta => {
                        format!("{} se aparta de su puesto un rato.", nombre(g.identidad))
                    }
                })
            }
            Suceso::Alarma { guardia, intruso } => Some(format!(
                "{} descubre a {}.",
                nombre(m.ficha(*guardia)?.identidad),
                nombre(m.ficha(*intruso)?.identidad)
            )),
            Suceso::Grito { guardia, .. } => {
                let g = m.ficha(*guardia)?;
                m.ficha_observable(g)
                    .then(|| format!("{} grita y da la alarma.", nombre(g.identidad)))
            }
            Suceso::Salto { ficha, .. } => {
                let f = m.ficha(*ficha)?;
                m.ficha_observable(f)
                    .then(|| format!("{} salta sobre el hueco.", nombre(f.identidad)))
            }
            Suceso::Agarrado { ficha, .. } => {
                let f = m.ficha(*ficha)?;
                m.ficha_observable(f)
                    .then(|| format!("{} se agarra de la pared.", nombre(f.identidad)))
            }
            Suceso::Trepa { ficha, .. } => {
                let f = m.ficha(*ficha)?;
                m.ficha_observable(f)
                    .then(|| format!("{} trepa un nivel.", nombre(f.identidad)))
            }
            // Los caminos de infiltración (contrato 20, §11.11), si se ven.
            Suceso::Ventana { ficha, .. } => {
                let f = m.ficha(*ficha)?;
                m.ficha_observable(f)
                    .then(|| format!("{} pasa por la ventana.", nombre(f.identidad)))
            }
            Suceso::CerraduraForzada { ficha, .. } => {
                let f = m.ficha(*ficha)?;
                m.ficha_observable(f)
                    .then(|| format!("{} fuerza la cerradura.", nombre(f.identidad)))
            }
            Suceso::CerraduraResiste { ficha, .. } => {
                let f = m.ficha(*ficha)?;
                m.ficha_observable(f)
                    .then(|| "La cerradura no cede.".to_string())
            }
            Suceso::GolpeAPuerta {
                ficha, derribada, ..
            } => {
                let f = m.ficha(*ficha)?;
                m.ficha_observable(f).then(|| {
                    if *derribada {
                        format!("{} derriba la puerta.", nombre(f.identidad))
                    } else {
                        format!("{} golpea la puerta.", nombre(f.identidad))
                    }
                })
            }
            Suceso::Caida { ficha, dano, .. } => {
                let f = m.ficha(*ficha)?;
                m.ficha_observable(f).then(|| {
                    format!(
                        "{} se cae{}.",
                        nombre(f.identidad),
                        if *dano { " y se hiere" } else { "" }
                    )
                })
            }
            Suceso::Derribado { ficha, .. } => {
                let f = m.ficha(*ficha)?;
                m.ficha_observable(f)
                    .then(|| format!("{} queda derribado en el piso.", nombre(f.identidad)))
            }
            _ => None,
        })
        .collect();
    VistaEncuentro {
        escaleras: m
            .contexto
            .conexiones
            .iter()
            .filter(|c| c.recorrido.windows(2).any(|p| p[0].z != p[1].z))
            .flat_map(|c| c.recorrido.iter())
            .filter(|p| m.terreno_descubierto(**p))
            .map(|p| (p.x, p.y, p.z))
            .collect(),
        recuperacion: m.botin.is_some(),
        objeto: m
            .botin
            .as_ref()
            .filter(|b| m.punto_observable(b.posicion))
            .map(|b| crate::ObjetoEncuentro {
                objeto: b.objeto,
                nombre: c
                    .presentacion()
                    .objeto(b.objeto)
                    .map(|o| o.nombre.clone())
                    .unwrap_or_default(),
                x: b.posicion.x,
                y: b.posicion.y,
                z: b.posicion.z,
                recogido: b.portador.is_some(),
                fuera: b.fuera,
            }),
        adornos: m
            .adornos
            .iter()
            .filter(|(p, _)| m.terreno_recordado(**p).is_some())
            .map(|(p, a)| ((p.x, p.y, p.z), a.clave()))
            .collect(),
        rescate: m.rescate,
        tipo: m.tipo,
        franja: desert_tiger_core::encuentros::Franja::de_hora(m.hora).nombre(),
        id: a.id,
        paso: a.secuencia,
        ancho: m.ancho,
        alto: m.alto,
        altura: m.altura,
        celdas,
        fichas,
        texto,
        detalle,
        ronda: m.pulso,
        finalizado,
        decision,
        retirando: m.retirandose(),
        encuadre: a.encuadre.clone(),
        foco_episodio: super::encuadre::foco_episodio(m),
        comportamientos: super::encuadre::comportamientos_visibles(m),
        // La capa T ya no se muestra (vestigio): no se calcula.
        peligro: Vec::new(),
        vigiladas: m
            .casillas_vigiladas(|g| g.cono_visible() && m.ficha_observable(g))
            .into_iter()
            .map(|p| (p.x, p.y, p.z))
            .collect(),
        efectos: a.efectos.clone(),
        manchas: a.manchas.clone(),
        anunciado: false,
        // El pulso del choque se reconoce por su suceso: la carrera ya se
        // borró al cerrarlo (diseño de la carga, 4.11).
        ritmo: match m.etapa_carrera() {
            Some(desert_tiger_core::encuentros::EtapaCarga::Correr) => {
                crate::encuentro::RitmoPulso::Carrera
            }
            _ if m
                .sucesos
                .iter()
                .any(|s| matches!(s, Suceso::ChoqueDeCarga { .. })) =>
            {
                crate::encuentro::RitmoPulso::Choque
            }
            Some(_) => crate::encuentro::RitmoPulso::Choque,
            None => crate::encuentro::RitmoPulso::Normal,
        },
    }
}
fn golpes_antes(
    antes: &[desert_tiger_core::encuentros::Ficha],
    id: desert_tiger_core::encuentros::IdFicha,
) -> u8 {
    antes.iter().find(|f| f.id == id).map_or(0, |f| f.golpes)
}
/// Quién le dio el último golpe de este pulso, si es alguien del mundo.
fn autor_del_golpe(
    motor: &desert_tiger_core::encuentros::Encuentro,
    herido: desert_tiger_core::encuentros::IdFicha,
) -> Option<IdActor> {
    use desert_tiger_core::encuentros::{ResultadoGolpe, Suceso};
    motor
        .sucesos
        .iter()
        .rev()
        .find_map(|s| match s {
            Suceso::Golpe {
                atacante,
                blanco,
                resultado: ResultadoGolpe::Acierto,
                ..
            } if *blanco == herido => Some(*atacante),
            Suceso::Desvio {
                tirador, companero, ..
            } if *companero == herido => Some(*tirador),
            _ => None,
        })
        .and_then(|id| motor.ficha(id)?.actor())
}

impl Partida {
    /// Entrega el texto pendiente del registro de desarrollo del encuentro en
    /// curso, con la identidad del encuentro. Cada llamada vacía lo pendiente.
    pub fn tomar_registro_encuentro(&mut self) -> Option<(u64, String)> {
        let a = self.ataque.as_mut()?;
        if a.registro.is_empty() {
            return None;
        }
        Some((a.id, std::mem::take(&mut a.registro)))
    }
    /// Vista local durante un relato suspendido, sin adelantar reglas ni azar.
    pub fn encuentro_suspendido(&self) -> Option<VistaEncuentro> {
        if !matches!(
            self.continuacion_evento,
            Some(eventos_partida::Continuacion::Encuentro)
        ) {
            return None;
        }
        let mut activo = self.ataque.as_ref()?.clone();
        if let Some((motor, _)) = &self.eventos.encuentro {
            activo.motor = motor.clone();
        }
        Some(vista(&activo, &self.contenido, &self.mundo))
    }
    pub(super) fn restaurar_encuentro(&mut self) -> Result<(), String> {
        let (motor, _) = self
            .eventos
            .encuentro
            .take()
            .ok_or("tablero narrativo ausente")?;
        let activo = self.ataque.as_mut().ok_or("ataque ausente")?;
        activo.motor = motor;
        activo.secuencia = activo.secuencia.checked_add(1).ok_or("secuencia agotada")?;
        self.vista = VistaSesion::Encuentro(vista(activo, &self.contenido, &self.mundo));
        Ok(())
    }
    pub(super) fn publicar_frontera_encuentro(&mut self) -> Result<bool, String> {
        // Los combates de prueba no tienen relato; durante la viñeta, la
        // frontera espera a que termine (contrato 21, §2).
        // Una batalla ocurre adentro de un evento, que ya está abierto.
        let batalla = self.ataque.as_ref().is_some_and(|a| a.motor.batalla.is_some());
        if self.serie.is_some() || self.vineta.is_some() || batalla {
            return Ok(false);
        }
        let a = self.ataque.as_mut().ok_or("ataque ausente")?;
        if a.pendiente.is_some() {
            return Ok(false);
        }
        let objetivo = a.motor.objetivo.and_then(|id| a.motor.ficha(id));
        let frontera = if !a.fronteras.contains("preparacion") {
            Some(("preparacion", ClasePunto::EncuentroAntesVineta))
        } else if a.motor.contacto_hostil() && !a.fronteras.contains("contacto") {
            Some(("contacto", ClasePunto::EncuentroMomento))
        } else if objetivo.is_some_and(|f| f.golpes == 1) && !a.fronteras.contains("herida") {
            Some(("herida", ClasePunto::EncuentroMomento))
        } else if a.motor.desenlace.is_some() && !a.fronteras.contains("conclusion") {
            Some(("conclusion", ClasePunto::EncuentroAntesCierre))
        } else {
            None
        };
        let Some((momento, clase)) = frontera else {
            return Ok(false);
        };
        let id_objetivo = a.motor.objetivo_mundo();
        let objeto = a.motor.botin.is_some();
        let pulso = a.motor.pulso;
        let rescate = a.motor.rescate;
        a.fronteras.insert(momento);
        self.eventos.encuentro = Some((a.motor.clone(), momento.into()));
        let mut ctx = self.contexto_sesion(clase);
        ctx.accion = Some(if objeto {
            "recuperar"
        } else if rescate {
            "rescatar"
        } else {
            "atacar"
        });
        ctx.instante = desert_tiger_core::proyectar_tiempo(self.inicio, tiempo_encuentro(pulso)?)
            .map_err(|e| e.to_string())?;
        ctx.objetivo = Some(id_objetivo);
        self.abrir_eventos(ctx, eventos_partida::Continuacion::Encuentro)?;
        Ok(true)
    }
    pub(super) fn iniciar_ataque_local(&mut self, objetivo: IdActor) -> Result<(), String> {
        if !objetivos(&self.mundo, &self.contenido)
            .iter()
            .any(|o| o.actor == objetivo)
        {
            self.vista = VistaSesion::Disponible(self.mundo_visible.clone());
            return Ok(());
        }
        self.crear_ataque_local(ExtremoRelacion::Actor(objetivo), false)
            .map_err(|e| format!("{e:?}"))?;
        self.publicar_frontera_encuentro()?;
        Ok(())
    }
    pub(super) fn iniciar_rescate_local(&mut self, objetivo: IdActor) -> Result<(), String> {
        if !objetivos_rescate(&self.mundo, &self.contenido)
            .iter()
            .any(|o| o.actor == objetivo)
        {
            self.vista = VistaSesion::Disponible(self.mundo_visible.clone());
            return Ok(());
        }
        self.crear_ataque_local(ExtremoRelacion::Actor(objetivo), true)
            .map_err(|e| format!("{e:?}"))?;
        self.publicar_frontera_encuentro()?;
        Ok(())
    }
    fn crear_ataque_local(
        &mut self,
        objetivo: ExtremoRelacion,
        rescate: bool,
    ) -> Result<(), ErrorIntencion> {
        let seed = self
            .azar
            .elegir_indice(NonZeroUsize::new(u32::MAX as usize).unwrap())
            .map_err(|_| ErrorIntencion::FaseIncompatible)? as u64;
        let hora = self.hora_del_ataque();
        self.armar_ataque_local(objetivo, rescate, seed, hora)?;
        // Los combates de prueba no tienen viñeta.
        if self.serie.is_none() {
            self.iniciar_preparacion(objetivo, rescate, seed)
                .map_err(|_| ErrorIntencion::FaseIncompatible)?;
        }
        Ok(())
    }
    /// Arma el ataque con esta semilla y esta hora. Con la misma semilla y
    /// otra hora sale el mismo lugar con la misma gente (contrato 21, §7).
    pub(super) fn armar_ataque_local(
        &mut self,
        objetivo: ExtremoRelacion,
        rescate: bool,
        seed: u64,
        hora: u8,
    ) -> Result<(), ErrorIntencion> {
        let grupo = grupo_de_ataque(&self.mundo);
        let mut azar = ChaCha12Rng::seed_from_u64(seed);
        let mision = match objetivo {
            ExtremoRelacion::Objeto(o) => Mision::Robar(o),
            ExtremoRelacion::Actor(a) if rescate => Mision::Rescatar(a),
            ExtremoRelacion::Actor(a) => Mision::Matar(a),
            _ => return Err(ErrorIntencion::FaseIncompatible),
        };
        let situacion = SituacionMision {
            lugar: self.mundo.ubicacion_grupo(),
            grupo: grupo.clone(),
            mision,
            hora,
        };
        // El mismo lugar se ve igual durante toda la partida.
        let clave = self
            .contenido
            .claves()
            .clave_lugar(situacion.lugar)
            .ok_or(ErrorIntencion::FaseIncompatible)?;
        let semilla_lugar = mezclar(self.semilla, huella(clave));
        let forzado = self
            .escenario_forzado
            .map(|i| &desert_tiger_core::encuentros::escenarios_de_desarrollo()[i]);
        let mut motor = Encuentro::generar_forzado(
            &self.mundo,
            &self.contenido.clases().nucleo,
            &situacion,
            semilla_lugar,
            forzado,
            &mut AzarChaCha(azar.clone()),
        )
        .map_err(|_| ErrorIntencion::AccionRechazada(RechazoAccion::DestinoInvalido))?;
        motor.invulnerables = self.invulnerables;
        // Lo libera de quien lo tiene, que puede no ser el que manda en el lugar.
        let captor_rescate = if rescate {
            self.mundo
                .relaciones()
                .iter()
                .find_map(|r| match (r.tipo(), r.destino()) {
                    (
                        TipoRelacion::PrisioneroDe | TipoRelacion::EsclavoDe,
                        ExtremoRelacion::Actor(captor),
                    ) if r.origen() == objetivo => Some(captor),
                    _ => None,
                })
                .or_else(|| responsable(&self.mundo, &situacion))
        } else {
            None
        };
        // Flujo separado de resolución, independiente del número de sorteos del generador.
        azar = ChaCha12Rng::seed_from_u64(seed ^ 0x617461717565);
        self.ordinal = self
            .ordinal
            .checked_add(1)
            .ok_or(ErrorIntencion::FaseIncompatible)?;
        let activo =
            AtaqueActivo::nuevo(self.ordinal, motor, azar, captor_rescate, &self.contenido);
        self.inicio = InstanteAccion {
            fecha: self.mundo.fecha(),
            fraccion: self.resto,
        };
        self.vista = VistaSesion::Encuentro(vista(&activo, &self.contenido, &self.mundo));
        self.ataque = Some(activo);
        Ok(())
    }
    pub(super) fn iniciar_recuperacion_local(
        &mut self,
        objetivo: crate::IdObjeto,
    ) -> Result<(), String> {
        if !objetivos_objeto(&self.mundo, &self.contenido)
            .iter()
            .any(|o| o.objeto == objetivo)
        {
            self.vista = VistaSesion::Disponible(self.mundo_visible.clone());
            return Ok(());
        }
        self.crear_ataque_local(ExtremoRelacion::Objeto(objetivo), false)
            .map_err(|e| format!("{e:?}"))?;
        self.publicar_frontera_encuentro()?;
        Ok(())
    }
    pub(super) fn procesar_ataque(
        &mut self,
        i: IntencionFrontend,
    ) -> Result<VistaSesion, ErrorIntencion> {
        if let IntencionFrontend::ComenzarRecuperacion { objetivo } = i {
            if !matches!(self.vista, VistaSesion::Disponible(_))
                || !objetivos_objeto(&self.mundo, &self.contenido)
                    .iter()
                    .any(|o| o.objeto == objetivo)
            {
                return Err(ErrorIntencion::FaseIncompatible);
            }
            let mut ctx = self.contexto_sesion(ClasePunto::RecuperarInicio);
            ctx.accion = Some("recuperar");
            ctx.objetivo = Some(ExtremoRelacion::Objeto(objetivo));
            if let Err(e) = self.abrir_eventos(
                ctx,
                eventos_partida::Continuacion::IniciarRecuperacion(objetivo),
            ) {
                self.fatal(CodigoFatalSesion::EventoNarrativo, e);
            }
            return Ok(self.vista());
        }
        if let IntencionFrontend::ComenzarAtaque { objetivo }
        | IntencionFrontend::ComenzarRescate { objetivo } = i
        {
            let rescate = matches!(i, IntencionFrontend::ComenzarRescate { .. });
            if !matches!(self.vista, VistaSesion::Disponible(_)) {
                return Err(ErrorIntencion::FaseIncompatible);
            }
            if !(if rescate {
                objetivos_rescate(&self.mundo, &self.contenido)
            } else {
                objetivos(&self.mundo, &self.contenido)
            })
            .iter()
            .any(|o| o.actor == objetivo)
            {
                return Err(ErrorIntencion::AccionRechazada(
                    RechazoAccion::DestinoInvalido,
                ));
            }
            let mut ctx = self.contexto_sesion(if rescate {
                ClasePunto::RescatarInicio
            } else {
                ClasePunto::AtacarInicio
            });
            ctx.accion = Some(if rescate { "rescatar" } else { "atacar" });
            ctx.objetivo = Some(crate::ExtremoRelacion::Actor(objetivo));
            if let Err(e) = self.abrir_eventos(
                ctx,
                if rescate {
                    eventos_partida::Continuacion::IniciarRescate(objetivo)
                } else {
                    eventos_partida::Continuacion::IniciarAtaque(objetivo)
                },
            ) {
                self.fatal(CodigoFatalSesion::EventoNarrativo, e);
            }
            return Ok(self.vista());
        }
        let (id, paso) = match i {
            IntencionFrontend::AvanzarEncuentro { id, paso }
            | IntencionFrontend::ElegirEncuentro { id, paso, .. }
            | IntencionFrontend::CerrarEncuentro { id, paso } => (id, paso),
            _ => return Err(ErrorIntencion::FaseIncompatible),
        };
        if !matches!(&self.vista,VistaSesion::Encuentro(v) if v.id==id&&v.paso==paso) {
            return Err(ErrorIntencion::FragmentoNoVigente);
        }
        if matches!(
            i,
            IntencionFrontend::AvanzarEncuentro { .. } | IntencionFrontend::CerrarEncuentro { .. }
        ) {
            match self.publicar_frontera_encuentro() {
                Ok(true) => return Ok(self.vista()),
                Ok(false) => {}
                Err(e) => {
                    self.fatal(CodigoFatalSesion::EventoNarrativo, e);
                    return Ok(self.vista());
                }
            }
        }
        let a = self
            .ataque
            .as_ref()
            .ok_or(ErrorIntencion::FaseIncompatible)?;
        if matches!(i, IntencionFrontend::CerrarEncuentro { .. }) {
            if a.motor.desenlace.is_none() || a.pendiente.is_some() {
                return Err(ErrorIntencion::FaseIncompatible);
            }
            let resultado = a
                .motor
                .resultado
                .as_ref()
                .ok_or(ErrorIntencion::FaseIncompatible)?;
            a.motor
                .validar_conclusion(resultado)
                .map_err(|_| ErrorIntencion::FaseIncompatible)?;
            if a.motor.batalla.is_some() {
                if let Err(e) = self.cerrar_batalla() {
                    self.fatal(CodigoFatalSesion::EventoNarrativo, e);
                }
                return Ok(self.vista());
            }
            if self.serie.is_some() {
                self.cerrar_combate_de_prueba();
                return Ok(self.vista());
            }
            let tiempo =
                tiempo_encuentro(a.motor.pulso).map_err(|_| ErrorIntencion::FaseIncompatible)?;
            if let Err(e) = self.concluir_accion(tiempo) {
                self.fatal(e.codigo(), e.detalle());
            }
            return Ok(self.vista());
        }
        let mut nuevo = a.clone();
        nuevo.secuencia = nuevo
            .secuencia
            .checked_add(1)
            .ok_or(ErrorIntencion::FaseIncompatible)?;
        if let IntencionFrontend::ElegirEncuentro { opcion, .. } = i {
            // Un frame pendiente se muestra antes de aceptar la decisión.
            if nuevo.pendiente.is_some() {
                return Err(ErrorIntencion::FaseIncompatible);
            }
            let elegida = nuevo
                .motor
                .oportunidad()
                .and_then(|o| o.opciones.get(opcion).copied())
                .ok_or(ErrorIntencion::FaseIncompatible)?;
            nuevo
                .motor
                .elegir(elegida)
                .map_err(|_| ErrorIntencion::FaseIncompatible)?;
            self.vista = VistaSesion::Encuentro(vista(&nuevo, &self.contenido, &self.mundo));
            self.ataque = Some(nuevo);
            return Ok(self.vista());
        }
        if let Some(mut pendiente) = nuevo.pendiente.take() {
            pendiente.paso = nuevo.secuencia;
            // Desde ahora la sangre está en el piso: el estado del ataque es
            // lo que se ve, también si la vista se vuelve a armar (después de
            // un evento, por ejemplo).
            nuevo.manchas = pendiente.manchas.clone();
            nuevo.efectos = pendiente.efectos.clone();
            self.vista = VistaSesion::Encuentro(pendiente);
            self.ataque = Some(nuevo);
            if let Err(e) = self.publicar_frontera_encuentro() {
                self.fatal(CodigoFatalSesion::EventoNarrativo, e);
            }
            return Ok(self.vista());
        }
        if nuevo.motor.desenlace.is_some() || nuevo.motor.oportunidad().is_some() {
            return Err(ErrorIntencion::FaseIncompatible);
        }
        let posiciones = nuevo
            .motor
            .fichas
            .iter()
            .map(|f| f.posicion)
            .collect::<Vec<_>>();
        let mut azar = AzarChaCha(nuevo.azar.clone());
        let antes = nuevo.motor.fichas.clone();
        if let Err(e) = nuevo.motor.avanzar(&mut azar) {
            self.fatal(CodigoFatalSesion::Motor, e.to_string());
            return Ok(self.vista());
        }
        nuevo.azar = azar.0;
        if let Some(serie) = &mut self.serie {
            serie.contar(&nuevo.motor);
        }
        {
            let nombre = |i| nombre_de(&self.contenido, i);
            nuevo.encuadre =
                super::encuadre::encuadrar(&nuevo.motor, nuevo.rivales_vistos, &nombre);
            let previas = std::mem::take(&mut nuevo.efectos);
            nuevo.manchas.extend(super::encuadre::manchas(&previas));
            let pieza = |clave| en_frase(self.contenido.clases().nombre_pieza(clave));
            nuevo.efectos = super::encuadre::efectos(&nuevo.motor, &antes, &nombre, &pieza);
            let bloque = super::registro_combate::pulso(
                &nuevo.motor,
                &antes,
                nuevo.encuadre.as_ref(),
                &nombre,
            );
            nuevo.registro.push_str(&bloque);
            nuevo.rivales_vistos |= nuevo.motor.grupo_observa_rivales();
        }
        let mut operaciones = vec![];
        if let Some(b) = &nuevo.motor.botin
            && b.fuera
            && !nuevo.botin_confirmado
        {
            operaciones.push(OperacionMundo::SituarElemento {
                elemento: ExtremoRelacion::Objeto(b.objeto),
                destino: ExtremoRelacion::Actor(self.mundo.actor_jugador()),
            });
            nuevo.botin_confirmado = true;
        }
        if nuevo.motor.rescatado_fuera() && !nuevo.rescate_confirmado {
            let actor = nuevo
                .motor
                .objetivo_actor()
                .ok_or(ErrorIntencion::FaseIncompatible)?;
            operaciones.push(OperacionMundo::ConfirmarRescate {
                actor,
                captor: nuevo
                    .captor_rescate
                    .ok_or(ErrorIntencion::FaseIncompatible)?,
                rescatador: self.mundo.actor_jugador(),
            });
            operaciones.push(OperacionMundo::IncorporarCompanero {
                actor,
                lider: self.mundo.actor_jugador(),
            });
            nuevo.rescate_confirmado = true;
        }
        // Los genéricos no están en el mundo: sus heridas quedan en el
        // encuentro.
        for (f, actor) in nuevo
            .motor
            .fichas
            .iter()
            .filter_map(|f| Some((f, f.actor()?)))
        {
            let actual = self
                .mundo
                .actor(actor)
                .ok_or(ErrorIntencion::FaseIncompatible)?;
            for (tag, activa) in [
                ("herido", f.golpes >= 1),
                ("incapacitado", f.golpes == 2),
                ("muerto", f.golpes >= 3),
            ] {
                let tiene = actual.caracteristicas().any(|c| c.como_str() == tag);
                if activa && !tiene {
                    operaciones.push(OperacionMundo::AnadirCaracteristicaActor {
                        actor,
                        caracteristica: Caracteristica::nueva(tag.into())
                            .map_err(|_| ErrorIntencion::FaseIncompatible)?,
                    });
                }
                // Quién lo hirió o lo mató queda en el mundo, si tiene nombre.
                let empeora = f.golpes > golpes_antes(&antes, f.id);
                if activa
                    && empeora
                    && let Some(autor) = autor_del_golpe(&nuevo.motor, f.id).or_else(|| {
                        // En una batalla a muerte lo remata el que manda.
                        let remata = nuevo.motor.a_muerte && f.aliado && tag == "muerto";
                        remata.then(|| nuevo.motor.objetivo_actor()).flatten()
                    })
                    && let Some(tipo) = match tag {
                        "herido" => Some(TipoRelacion::HeridoPor),
                        "muerto" => Some(TipoRelacion::MatadoPor),
                        _ => None,
                    }
                    && autor != actor
                {
                    operaciones.push(OperacionMundo::CrearRelacion {
                        tipo,
                        origen: ExtremoRelacion::Actor(actor),
                        destino: ExtremoRelacion::Actor(autor),
                        mercancia: None,
                    });
                }
                if !activa && tiene {
                    operaciones.push(OperacionMundo::QuitarCaracteristicaActor {
                        actor,
                        caracteristica: Caracteristica::nueva(tag.into())
                            .map_err(|_| ErrorIntencion::FaseIncompatible)?,
                    });
                }
            }
        }
        if let Some(resultado) = &nuevo.motor.resultado
            && !nuevo.consecuencias_cierre_confirmadas
        {
            nuevo
                .motor
                .validar_conclusion(resultado)
                .map_err(|_| ErrorIntencion::FaseIncompatible)?;
            // Si alguno del grupo queda atrás, el grupo deja la compañía con la
            // que viajaba: nadie se separa del grupo adentro de una.
            let se_separa = |ficha: &_, estado: &_| {
                matches!(
                    estado,
                    ResultadoFicha::Permanece(_) | ResultadoFicha::Capturado(_)
                ) && nuevo
                    .motor
                    .ficha(*ficha)
                    .and_then(|f| f.actor())
                    .is_some_and(|a| self.mundo.grupo().contiene(a))
            };
            if let Some(colectivo) = self.mundo.colectivo_de(self.mundo.actor_jugador())
                && resultado.fichas.iter().any(|(f, e)| se_separa(f, e))
            {
                operaciones.push(OperacionMundo::SalirGrupoDeColectivo { colectivo });
            }
            for (&ficha, estado) in &resultado.fichas {
                let f = nuevo
                    .motor
                    .ficha(ficha)
                    .ok_or(ErrorIntencion::FaseIncompatible)?;
                let Some(actor) = f.actor() else {
                    continue;
                };
                if let ResultadoFicha::Capturado(captor) = estado {
                    // Un genérico captura en nombre del jefe; sin nadie con
                    // nombre vivo, no hay cautiverio.
                    let captor = nuevo
                        .motor
                        .ficha(*captor)
                        .ok_or(ErrorIntencion::FaseIncompatible)?;
                    // Los guardias no le entregan a un gobernante su propia
                    // persona, ni a los que van con él.
                    if let Some(captor) = nuevo
                        .motor
                        .captor_en_el_mundo(captor)
                        .filter(|&c| {
                            c != self.mundo.actor_jugador() && !self.mundo.grupo().contiene(c)
                        })
                    {
                        operaciones.push(OperacionMundo::RegistrarCautiverio { actor, captor });
                    }
                }
                if matches!(
                    estado,
                    ResultadoFicha::Permanece(_) | ResultadoFicha::Capturado(_)
                ) && !f.muerto()
                    && actor != self.mundo.actor_jugador()
                    && self.mundo.grupo().contiene(actor)
                {
                    operaciones.push(OperacionMundo::SepararCompanero {
                        actor,
                        lugar: nuevo.motor.lugar,
                    });
                }
            }
            // Un crimen visto: el grupo pasa a ser enemigo de quien gobierna
            // (contrato 15, 4.18). El rescatado no entró con el grupo.
            if let Some(g) = nuevo.motor.quien_los_busca() {
                let rescatado = nuevo
                    .motor
                    .rescate
                    .then(|| nuevo.motor.objetivo_actor())
                    .flatten();
                let enemigos = |a: IdActor| {
                    self.mundo
                        .relaciones_de(ExtremoRelacion::Actor(a))
                        .unwrap_or_default()
                        .iter()
                        .filter_map(|id| self.mundo.relacion(*id))
                        .any(|r| {
                            r.tipo() == TipoRelacion::EnemigoDe
                                && (r.origen() == ExtremoRelacion::Actor(g)
                                    || r.destino() == ExtremoRelacion::Actor(g))
                        })
                };
                for f in nuevo
                    .motor
                    .fichas
                    .iter()
                    .filter(|f| f.aliado && !f.muerto())
                {
                    let Some(actor) = f.actor() else { continue };
                    if Some(actor) == rescatado || actor == g || enemigos(actor) {
                        continue;
                    }
                    operaciones.push(OperacionMundo::RegistrarEnemistad { actor, enemigo: g });
                    nuevo.buscados_por = Some(g);
                }
            }
            nuevo.consecuencias_cierre_confirmadas = true;
        }
        let preparado = match self.mundo.preparar_operaciones(operaciones) {
            Ok(p) => p,
            Err(e) => {
                self.fatal(CodigoFatalSesion::Motor, e.to_string());
                return Ok(self.vista());
            }
        };
        let mut movimiento = vista(&nuevo, &self.contenido, &self.mundo);
        let mut impacto = movimiento.clone();
        // Si el encuentro termina con heridas, no hay pulso siguiente que deje
        // la sangre en el piso: el cuadro final va después del impacto.
        let ultima_sangre = movimiento.finalizado
            && movimiento
                .efectos
                .iter()
                .any(|e| matches!(e.clase, crate::encuentro::ClaseEfecto::Herida { .. }));
        if !movimiento.detalle.is_empty() || ultima_sangre {
            // La reacción/ataque se ve en el origen; después se muestra el movimiento colectivo.
            for (f, _) in nuevo
                .motor
                .fichas
                .iter()
                .enumerate()
                .filter(|(_, f)| nuevo.motor.ficha_observable(f))
            {
                let id = usize::from(nuevo.motor.fichas[f].id.0);
                if let Some(vf) = impacto.fichas.iter_mut().find(|vf| vf.id == id) {
                    vf.x = posiciones[f].x;
                    vf.y = posiciones[f].y;
                    vf.z = posiciones[f].z;
                }
            }
            impacto.finalizado = false;
            impacto.decision = None;
            for ficha in &mut movimiento.fichas {
                ficha.impacto = None;
            }
            // Los golpes, al cuerpo o al escudo, y la chispa del choque se ven
            // en el impacto; el movimiento trae lo que se desplaza y la sangre
            // que ya cayó.
            let (golpes, desplazamientos): (Vec<_>, Vec<_>) =
                movimiento.efectos.drain(..).partition(|e| {
                    matches!(
                        e.clase,
                        crate::encuentro::ClaseEfecto::Herida { .. }
                            | crate::encuentro::ClaseEfecto::Choque { .. }
                            | crate::encuentro::ClaseEfecto::Escudo { .. }
                            | crate::encuentro::ClaseEfecto::Salvado { .. }
                    )
                });
            movimiento.manchas.extend(super::encuadre::manchas(&golpes));
            movimiento.efectos = desplazamientos;
            movimiento.anunciado = true;
            impacto.efectos = golpes;
            nuevo.pendiente = Some(movimiento);
        }
        preparado.confirmar(&mut self.mundo);
        self.vista = VistaSesion::Encuentro(impacto);
        self.ataque = Some(nuevo);
        if let Err(e) = self.publicar_frontera_encuentro() {
            self.fatal(CodigoFatalSesion::EventoNarrativo, e);
        }
        Ok(self.vista())
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    /// Empieza un ataque y pasa la viñeta antes del combate con todo como
    /// siempre: el camino básico (contrato 21, §5.1).
    fn comenzar(p: &mut Partida, i: IntencionFrontend) -> Result<VistaSesion, ErrorIntencion> {
        let mut v = p.procesar(i)?;
        while let VistaSesion::Preparacion(x) = &v {
            let accion = match x.momento {
                crate::MomentoPreparacion::Pregunta { .. } => {
                    crate::AccionPreparacion::Responder(false)
                }
                _ => crate::AccionPreparacion::Avanzar,
            };
            v = p.procesar(IntencionFrontend::Preparar {
                id: x.id,
                paso: x.paso,
                accion,
            })?;
        }
        Ok(v)
    }
    use desert_tiger_core::{LoteOperaciones, UbicacionActor};

    /// Gente de la calle o guardia de la ciudad (contrato 15, 4.16).
    fn de_la_calle(f: &desert_tiger_core::encuentros::Ficha) -> bool {
        matches!(
            f.identidad,
            Identidad::Generico {
                clase: ClaseGenerico::Gente { .. } | ClaseGenerico::GuardiaCiudad,
                ..
            }
        )
    }
    fn partida() -> (Partida, IdActor) {
        partida_con_semilla(42)
    }
    /// La partida de siempre, con un evento que hiere a Rima cuando pasa eso y
    /// a Zulema cuando no se logra.
    fn partida_que_espera(si: &str, no: &str) -> Partida {
        let raiz = std::env::temp_dir().join(format!(
            "dt-accion-{}-{}",
            std::process::id(),
            si.replace(' ', "-")
        ));
        super::super::eventos_pruebas::copiar(&contenido_base(), &raiz);
        for (i, (cuando, quien)) in [(si, "Rima"), (no, "Zulema")].iter().enumerate() {
            let texto = format!(
                "# Espera {i}\nCuando: {cuando}\n\n== Pasó {i} ==\n> {quien} queda herido\n-> Fin\n"
            );
            std::fs::write(raiz.join(format!("events/espera_{i}.evento")), texto).unwrap();
        }
        let (p, _) = partida_desde(&raiz, 42);
        std::fs::remove_dir_all(raiz).unwrap();
        p
    }
    /// Solo reaccionó el que esperaba que se lograra.
    fn se_entero(p: &Partida) -> bool {
        let herido = |k: &str| {
            let a = p.contenido.claves().actor_por_clave(k).unwrap();
            let a = p.mundo.actor(a).unwrap();
            a.caracteristicas().any(|c| c.como_str() == "herido")
        };
        assert!(!herido("zulema"));
        herido("rima")
    }
    fn contenido_base() -> std::path::PathBuf {
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../content/base")
    }
    fn partida_con_semilla(semilla: u64) -> (Partida, IdActor) {
        partida_desde(&contenido_base(), semilla)
    }
    fn partida_desde(raiz: &std::path::Path, semilla: u64) -> (Partida, IdActor) {
        let c = crate::cargar_contenido(raiz).unwrap();
        let objetivo = c.claves().actor_por_clave("miraz").unwrap();
        let mut p = Partida::nueva(
            &c,
            crate::ConfiguracionPartida {
                semilla: Some(semilla),
            },
        )
        .unwrap();
        for _ in 0..100 {
            let intencion = match p.vista() {
                VistaSesion::Disponible(_) => break,
                VistaSesion::PresentandoEvento(v) => {
                    IntencionFrontend::ContinuarEvento { presentacion: v.id }
                }
                VistaSesion::EsperandoDecisionEvento(v) => IntencionFrontend::ResponderEvento {
                    presentacion: v.id,
                    opcion: v.opciones[0].id,
                },
                VistaSesion::ProcesandoCierre { token } => {
                    IntencionFrontend::ContinuarCierre { token }
                }
                otra => panic!("prólogo inesperado: {otra:?}"),
            };
            p.procesar(intencion).unwrap();
        }
        let lugar = match p.mundo.actor(objetivo).unwrap().ubicacion() {
            UbicacionActor::EnLugar(l) => l,
            _ => panic!("objetivo fuera del mapa"),
        };
        p.mundo
            .aplicar_lote(LoteOperaciones::uno(OperacionMundo::Trasladar {
                actor: p.mundo.actor_jugador(),
                destino: lugar,
            }))
            .unwrap();
        p.mundo_visible =
            proyectar_mundo(&p.mundo, &p.mapa, &p.contenido, &p.vision, None).unwrap();
        p.vista = VistaSesion::Disponible(p.mundo_visible.clone());
        (p, objetivo)
    }
    /// Elige la opción con ese rótulo en la decisión pendiente, o la opción
    /// por defecto si no se da rótulo.
    fn elegir(p: &mut Partida, rotulo: Option<&str>) {
        let VistaSesion::Encuentro(v) = p.vista() else {
            panic!("no hay encuentro")
        };
        let d = v.decision.as_ref().expect("no hay decisión pendiente");
        let opcion = match rotulo {
            Some(r) => d
                .opciones
                .iter()
                .position(|o| o == r)
                .unwrap_or_else(|| panic!("sin opción {r}: {:?}", d.opciones)),
            None => d.por_defecto,
        };
        p.procesar(IntencionFrontend::ElegirEncuentro {
            id: v.id,
            paso: v.paso,
            opcion,
        })
        .unwrap();
    }
    /// Responde como jugador las decisiones del encuentro: manda la carga
    /// cuando se ofrece y confirma que los incapacitados quedan atrás. Falla
    /// si el grupo quedó sin avance.
    fn avanzar_o_abandonar(p: &mut Partida) -> bool {
        let VistaSesion::Encuentro(v) = p.vista() else {
            panic!("no hay encuentro")
        };
        let Some(d) = &v.decision else {
            return false;
        };
        assert!(
            !d.opciones.iter().any(|o| o == "Reintentar"),
            "encuentro bloqueado: {}",
            d.texto
        );
        let rotulo = ["¡A la carga!", "Irse sin ellos"]
            .into_iter()
            .find(|r| d.opciones.iter().any(|o| o == r));
        elegir(p, rotulo);
        true
    }
    /// Ante una decisión se retira si se puede; si no, deja la opción por
    /// defecto.
    fn elegir_retirada_o_defecto(p: &mut Partida) {
        let retirarse = matches!(
            p.vista(),
            VistaSesion::Encuentro(v) if v.decision.as_ref().is_some_and(|d| d.opciones.iter().any(|o| o == "Retirarse"))
        );
        elegir(p, retirarse.then_some("Retirarse"));
    }
    /// Ya no hay retirada en cualquier momento: los tests que necesitan el
    /// desenlace de retirada se la ordenan al motor directamente.
    fn ordenar_retirada(p: &mut Partida) {
        p.ataque.as_mut().unwrap().motor.reconsiderar(true);
    }
    fn avanzar(p: &mut Partida) {
        let VistaSesion::Encuentro(v) = p.vista() else {
            panic!("no hay encuentro")
        };
        p.procesar(IntencionFrontend::AvanzarEncuentro {
            id: v.id,
            paso: v.paso,
        })
        .unwrap();
    }
    fn cierre(p: &mut Partida) {
        let VistaSesion::Encuentro(v) = p.vista() else {
            panic!()
        };
        p.procesar(IntencionFrontend::CerrarEncuentro {
            id: v.id,
            paso: v.paso,
        })
        .unwrap();
        for _ in 0..100 {
            match p.vista() {
                VistaSesion::Disponible(_) => return,
                VistaSesion::PresentandoEvento(v) => {
                    p.procesar(IntencionFrontend::ContinuarEvento { presentacion: v.id })
                        .unwrap();
                }
                VistaSesion::ProcesandoCierre { token } => {
                    p.procesar(IntencionFrontend::ContinuarCierre { token })
                        .unwrap();
                }
                // Antes de cerrar se publica lo que quedaba del encuentro
                // (así pasa con una captura): se vuelve a cerrar.
                VistaSesion::Encuentro(n) if n.finalizado => {
                    p.procesar(IntencionFrontend::CerrarEncuentro {
                        id: n.id,
                        paso: n.paso,
                    })
                    .unwrap();
                }
                otra => panic!("cierre inesperado: {otra:?}"),
            }
        }
        panic!("cierre sin terminar");
    }
    fn preparar_ogro(p: &mut Partida) -> IdActor {
        let destino = p.contenido.claves().lugar_por_clave("costa_ambar").unwrap();
        p.mundo
            .aplicar_lote(LoteOperaciones::uno(OperacionMundo::Trasladar {
                actor: p.mundo.actor_jugador(),
                destino,
            }))
            .unwrap();
        p.mundo_visible =
            proyectar_mundo(&p.mundo, &p.mapa, &p.contenido, &p.vision, None).unwrap();
        p.vista = VistaSesion::Disponible(p.mundo_visible.clone());
        p.contenido.claves().actor_por_clave("ogro_gorun").unwrap()
    }
    fn preparar_rescate(p: &mut Partida, sin_guardias: bool) -> IdActor {
        let destino = p
            .contenido
            .claves()
            .lugar_por_clave("lomas_de_anir")
            .unwrap();
        let mut ops = vec![OperacionMundo::Trasladar {
            actor: p.mundo.actor_jugador(),
            destino,
        }];
        if sin_guardias {
            for clave in [
                "jefe_bandido_kazir",
                "bandido_nazur",
                "bandido_hazek",
                "bandido_sufan",
            ] {
                ops.push(OperacionMundo::AnadirCaracteristicaActor {
                    actor: p.contenido.claves().actor_por_clave(clave).unwrap(),
                    caracteristica: Caracteristica::nueva("muerto".into()).unwrap(),
                });
            }
        }
        p.mundo
            .aplicar_lote(LoteOperaciones::nuevo(ops).unwrap())
            .unwrap();
        p.mundo_visible =
            proyectar_mundo(&p.mundo, &p.mapa, &p.contenido, &p.vision, None).unwrap();
        p.vista = VistaSesion::Disponible(p.mundo_visible.clone());
        p.contenido.claves().actor_por_clave("tamin").unwrap()
    }
    fn preparar_tesoro(p: &mut Partida, sin_guardias: bool) {
        let destino = p.contenido.claves().lugar_por_clave("nuris").unwrap();
        if p.mundo.ubicacion_actor(p.mundo.actor_jugador()) != Some(destino) {
            p.mundo
                .aplicar_lote(LoteOperaciones::uno(OperacionMundo::Trasladar {
                    actor: p.mundo.actor_jugador(),
                    destino,
                }))
                .unwrap();
        }
        if sin_guardias {
            for clave in ["miraz", "guardia_idris", "guardia_qasim"] {
                p.mundo
                    .aplicar_lote(LoteOperaciones::uno(
                        OperacionMundo::AnadirCaracteristicaActor {
                            actor: p.contenido.claves().actor_por_clave(clave).unwrap(),
                            caracteristica: Caracteristica::nueva("muerto".into()).unwrap(),
                        },
                    ))
                    .unwrap();
            }
        }
        p.mundo_visible =
            proyectar_mundo(&p.mundo, &p.mapa, &p.contenido, &p.vision, None).unwrap();
        p.vista = VistaSesion::Disponible(p.mundo_visible.clone());
    }
    #[test]
    fn objetos_batalla_por_la_copa_cierra_con_resultado_real() {
        let (mut p, _) = partida();
        preparar_tesoro(&mut p, false);
        let objeto = p
            .contenido
            .claves()
            .objeto_por_clave("copa_dos_mareas")
            .unwrap();
        comenzar(
            &mut p,
            IntencionFrontend::ComenzarRecuperacion { objetivo: objeto },
        )
        .unwrap();
        assert_eq!(
            p.ataque
                .as_ref()
                .unwrap()
                .motor
                .fichas
                .iter()
                .filter(|f| !f.aliado && !de_la_calle(f))
                .map(|f| f.presente)
                .fold((0, 0), |(g, s), presente| if presente {
                    (g, s + 1)
                } else {
                    (g + 1, s)
                }),
            // Miraz, Idris, Qasim y los 5 guardias que paga su tesoro; y sus
            // 5 sirvientes.
            (8, 5)
        );
        // Se entra en silencio: mientras el grupo ve a un guardia tranquilo,
        // se ve su cono.
        let mut alarma = false;
        for _ in 0..1000 {
            if matches!(p.vista(),VistaSesion::Encuentro(v) if v.finalizado) {
                break;
            }
            if let VistaSesion::Encuentro(v) = p.vista() {
                let m = &p.ataque.as_ref().unwrap().motor;
                // Solo se dibuja el cono de los guardias despiertos; la gente
                // de la calle, además, solo vigila lo privado (contrato 15,
                // 4.16.2 y 4.17). Distraído contra una pared, no ve nada.
                let dibujadas: std::collections::BTreeSet<(u16, u16, u16)> =
                    v.vigiladas.iter().copied().collect();
                let tranquilos = m.fichas.iter().filter(|f| {
                    !f.aliado
                        && !de_la_calle(f)
                        && f.cono_visible()
                        && f.puede_actuar()
                        && !m.enterado(f.id)
                        && m.ficha_observable(f)
                });
                for f in tranquilos {
                    assert!(
                        m.casillas_vigiladas(|g| g.id == f.id)
                            .iter()
                            .all(|q| dibujadas.contains(&(q.x, q.y, q.z))),
                        "pulso {}",
                        m.pulso
                    );
                }
                alarma |= v
                    .efectos
                    .iter()
                    .any(|e| matches!(e.clase, crate::encuentro::ClaseEfecto::Alarma { .. }));
            }
            if matches!(p.vista(), VistaSesion::Encuentro(v) if v.decision.is_some()) {
                elegir_retirada_o_defecto(&mut p);
                continue;
            }
            avanzar(&mut p);
        }
        assert!(matches!(p.vista(),VistaSesion::Encuentro(v) if v.finalizado));
        assert_eq!(alarma, p.ataque.as_ref().unwrap().motor.alarma);
        let fuera = p
            .ataque
            .as_ref()
            .unwrap()
            .motor
            .botin
            .as_ref()
            .unwrap()
            .fuera;
        assert_eq!(
            matches!(
                p.mundo.destino_ubicacion(ExtremoRelacion::Objeto(objeto)),
                Some(ExtremoRelacion::Actor(_))
            ),
            fuera
        );
        cierre(&mut p);
        // La copa, los tesoros de Miraz y Zahrim y el cofre de Darun.
        assert_eq!(p.mundo.objetos().len(), 4);
    }
    #[test]
    fn consecuencias_locales_capturados_separados_y_rescate_no_ficticio() {
        let (mut p, _) = partida();
        let preso = preparar_rescate(&mut p, false);
        comenzar(
            &mut p,
            IntencionFrontend::ComenzarRescate { objetivo: preso },
        )
        .unwrap();
        let companeros = p.mundo.grupo().integrantes().to_vec();
        {
            let m = &mut p.ataque.as_mut().unwrap().motor;
            for f in m.fichas.iter_mut().filter(|f| f.aliado && !f.cautivo) {
                f.golpes = 2;
            }
            m.planes_mut().clear();
        }
        avanzar(&mut p);
        let m = &p.ataque.as_ref().unwrap().motor;
        assert!(m.resultado.is_some());
        assert!(!m.capturas.is_empty());
        for (&id, &captor) in &m.capturas {
            let actor = m.ficha(id).unwrap().actor().unwrap();
            assert!(
                p.mundo
                    .relaciones()
                    .iter()
                    .any(|r| r.tipo() == TipoRelacion::PrisioneroDe
                        && r.origen() == ExtremoRelacion::Actor(actor)
                        && r.destino()
                            == ExtremoRelacion::Actor(m.ficha(captor).unwrap().actor().unwrap()))
            );
            if companeros.contains(&actor) {
                assert!(!p.mundo.grupo().contiene(actor));
            }
        }
        assert!(cautivo(&p.mundo, preso));
        assert!(!p.mundo.grupo().contiene(preso));
    }
    #[test]
    fn consecuencias_locales_abandono_separa_sin_repetir_tiempo_ni_tokens() {
        let (mut p, _) = partida();
        preparar_tesoro(&mut p, true);
        let objeto = p
            .contenido
            .claves()
            .objeto_por_clave("copa_dos_mareas")
            .unwrap();
        comenzar(
            &mut p,
            IntencionFrontend::ComenzarRecuperacion { objetivo: objeto },
        )
        .unwrap();
        let actor = {
            let m = &mut p.ataque.as_mut().unwrap().motor;
            let lider = p.mundo.actor_jugador();
            let f = m
                .fichas
                .iter_mut()
                .find(|f| f.aliado && f.actor() != Some(lider))
                .unwrap();
            f.golpes = 2;
            let actor = f.actor().unwrap();
            m.reconsiderar(true);
            // Se retiran, pero nadie queda para cargar al herido.
            for plan in m.planes_mut() {
                plan.participantes.clear();
            }
            actor
        };
        let ubicacion_objeto = p.mundo.destino_ubicacion(ExtremoRelacion::Objeto(objeto));
        let antes = p.resto;
        // Con gente en la calle, la presentación tiene más que mostrar.
        for _ in 0..16 {
            if matches!(p.vista(), VistaSesion::Encuentro(v) if v.decision.is_some()) {
                break;
            }
            avanzar(&mut p);
        }
        let VistaSesion::Encuentro(v) = p.vista() else {
            panic!()
        };
        let d = v.decision.as_ref().expect("evacuación pendiente");
        let abandonar = d
            .opciones
            .iter()
            .position(|o| o == "Irse sin ellos")
            .unwrap();
        assert!(p.mundo.grupo().contiene(actor));
        let pulso = p.ataque.as_ref().unwrap().motor.pulso;
        let decision = IntencionFrontend::ElegirEncuentro {
            id: v.id,
            paso: v.paso,
            opcion: abandonar,
        };
        p.procesar(decision).unwrap();
        let vista = p.vista();
        assert!(p.procesar(decision).is_err());
        assert_eq!(p.vista(), vista);
        assert_eq!(p.ataque.as_ref().unwrap().motor.pulso, pulso);
        {
            // Con el herido abandonado, el resto vuelve a la retirada.
            let m = &mut p.ataque.as_mut().unwrap().motor;
            let grupo: Vec<_> = m.fichas.iter().filter(|f| f.aliado).map(|f| f.id).collect();
            for plan in m.planes_mut() {
                plan.participantes = grupo.clone();
            }
        }
        for _ in 0..100 {
            if matches!(p.vista(), VistaSesion::Encuentro(v) if v.finalizado) {
                break;
            }
            avanzar(&mut p);
        }
        assert!(matches!(p.vista(), VistaSesion::Encuentro(v) if v.finalizado));
        assert!(!p.mundo.grupo().contiene(actor));
        assert_eq!(
            p.mundo.ubicacion_actor(actor),
            Some(p.mundo.ubicacion_grupo())
        );
        assert!(!cautivo(&p.mundo, actor));
        assert_eq!(p.resto, antes);
        let tiempo = tiempo_encuentro(p.ataque.as_ref().unwrap().motor.pulso).unwrap();
        let VistaSesion::Encuentro(v) = p.vista() else {
            panic!()
        };
        let token = IntencionFrontend::CerrarEncuentro {
            id: v.id,
            paso: v.paso,
        };
        cierre(&mut p);
        let despues = p.resto;
        assert_eq!(
            u64::from(despues.partes()),
            (u64::from(antes.partes()) + u64::from(tiempo.fraccion.partes())) % 2_400_000_000
        );
        assert!(p.procesar(token).is_err());
        assert_eq!(p.resto, despues);
        assert_eq!(
            p.mundo.destino_ubicacion(ExtremoRelacion::Objeto(objeto)),
            ubicacion_objeto
        );
    }
    #[test]
    fn consecuencias_locales_recuperar_copa_y_entregarla_al_lider() {
        let mut p = partida_que_espera(
            "alguien roba Copa de las Dos Mareas",
            "alguien no logra robar algo",
        );
        preparar_tesoro(&mut p, true);
        let objeto = p
            .contenido
            .claves()
            .objeto_por_clave("copa_dos_mareas")
            .unwrap();
        let antes = p.mundo.grupo().integrantes().to_vec();
        comenzar(
            &mut p,
            IntencionFrontend::ComenzarRecuperacion { objetivo: objeto },
        )
        .unwrap();
        assert_eq!(
            p.ataque
                .as_ref()
                .unwrap()
                .motor
                .fichas
                .iter()
                .filter(|f| !de_la_calle(f))
                .count(),
            1 + antes.len()
        );
        // Sin guardias, el grupo explora el palacio y otro integrante recoge
        // y extrae el tesoro; la posesión final es del líder.
        for _ in 0..500 {
            if matches!(p.vista(),VistaSesion::Encuentro(v) if v.finalizado) {
                break;
            }
            // La gente de la calle puede ver la salida: se sale a la carrera.
            if matches!(p.vista(), VistaSesion::Encuentro(v) if v.decision.is_some()) {
                elegir(&mut p, None);
                continue;
            }
            avanzar(&mut p);
        }
        let e = &p.ataque.as_ref().unwrap().motor;
        assert_eq!(e.desenlace, Some(Desenlace::Exito));
        // Quién la recoge depende de quién llega primero (con gente en la
        // calle cambian los caminos); lo que importa es que termine en el
        // líder.
        let portador = p.mundo.actor_jugador();
        assert_eq!(
            p.mundo.destino_ubicacion(ExtremoRelacion::Objeto(objeto)),
            Some(ExtremoRelacion::Actor(portador))
        );
        assert_eq!(p.mundo.grupo().integrantes(), antes);
        assert!(
            objetivos_objeto(&p.mundo, &p.contenido)
                .iter()
                .all(|o| o.objeto != objeto)
        );
        let ficha =
            crate::fichas::proyectar(&p.mundo, &p.contenido, ExtremoRelacion::Actor(portador))
                .unwrap();
        assert!(ficha.entradas.iter().any(|e|matches!(e,crate::EntradaFicha::Relacion(r) if r.referencia.elemento==ExtremoRelacion::Objeto(objeto))));
        cierre(&mut p);
        assert!(se_entero(&p));
        assert!(
            comenzar(
                &mut p,
                IntencionFrontend::ComenzarRecuperacion { objetivo: objeto }
            )
            .is_err()
        );
        let costa = p.contenido.claves().lugar_por_clave("costa_ambar").unwrap();
        p.mundo
            .aplicar_lote(LoteOperaciones::uno(OperacionMundo::Trasladar {
                actor: p.mundo.actor_jugador(),
                destino: costa,
            }))
            .unwrap();
        assert_eq!(p.mundo.ubicacion_objeto(objeto), Some(costa));
        // La copa, los tesoros y el cofre de Darun: no aparece ningún objeto.
        assert_eq!(p.mundo.objetos().len(), 4);
        let tamin = p.contenido.claves().actor_por_clave("tamin").unwrap();
        assert_ne!(p.mundo.ubicacion_actor(tamin), Some(costa));
    }
    #[test]
    fn el_grupo_invulnerable_llega_al_encuentro_y_se_puede_quitar() {
        let (mut p, _) = partida();
        p.alternar_invulnerables();
        preparar_tesoro(&mut p, false);
        let objeto = p
            .contenido
            .claves()
            .objeto_por_clave("copa_dos_mareas")
            .unwrap();
        comenzar(
            &mut p,
            IntencionFrontend::ComenzarRecuperacion { objetivo: objeto },
        )
        .unwrap();
        assert!(p.ataque.as_ref().unwrap().motor.invulnerables);
        // Quitarla vale también para el encuentro en curso.
        p.alternar_invulnerables();
        assert!(!p.invulnerables());
        assert!(!p.ataque.as_ref().unwrap().motor.invulnerables);
    }
    #[test]
    fn objetos_retirada_sin_tesoro_conserva_la_ubicacion() {
        let (mut p, _) = partida();
        preparar_tesoro(&mut p, false);
        let objeto = p
            .contenido
            .claves()
            .objeto_por_clave("copa_dos_mareas")
            .unwrap();
        let ubicacion = p.mundo.destino_ubicacion(ExtremoRelacion::Objeto(objeto));
        comenzar(
            &mut p,
            IntencionFrontend::ComenzarRecuperacion { objetivo: objeto },
        )
        .unwrap();
        ordenar_retirada(&mut p);
        for _ in 0..100 {
            if matches!(p.vista(),VistaSesion::Encuentro(v) if v.finalizado) {
                break;
            }
            avanzar(&mut p);
        }
        assert_eq!(
            p.ataque.as_ref().unwrap().motor.desenlace,
            Some(Desenlace::Retirada)
        );
        cierre(&mut p);
        assert_eq!(
            p.mundo.destino_ubicacion(ExtremoRelacion::Objeto(objeto)),
            ubicacion
        );
    }
    #[test]
    fn rescate_sesion_con_guardias_tiene_cierre_valido() {
        let (mut p, _) = partida();
        let objetivo = preparar_rescate(&mut p, false);
        comenzar(&mut p, IntencionFrontend::ComenzarRescate { objetivo }).unwrap();
        // Manda a los guardias su captor, no el cautivo.
        let motor = &p.ataque.as_ref().unwrap().motor;
        let kazir = p
            .contenido
            .claves()
            .actor_por_clave("jefe_bandido_kazir")
            .unwrap();
        let lider = motor.lider(false).and_then(|id| motor.ficha(id)).unwrap();
        assert_eq!(lider.actor(), Some(kazir));
        for _ in 0..1000 {
            if matches!(p.vista(),VistaSesion::Encuentro(v) if v.finalizado) {
                break;
            }
            if matches!(p.vista(), VistaSesion::Encuentro(v) if v.decision.is_some()) {
                elegir_retirada_o_defecto(&mut p);
                continue;
            }
            avanzar(&mut p);
        }
        assert!(matches!(p.vista(),VistaSesion::Encuentro(v) if v.finalizado));
        let fuera = p.ataque.as_ref().unwrap().motor.rescatado_fuera();
        assert_eq!(p.mundo.grupo().contiene(objetivo), fuera);
        assert_eq!(cautivo(&p.mundo, objetivo), !fuera);
        cierre(&mut p);
    }
    #[test]
    fn rescate_sesion_tamin_sin_guardias_confirma_y_no_se_repite() {
        let mut p =
            partida_que_espera("alguien rescata a Tamin", "alguien no logra rescatar a Tamin");
        let objetivo = preparar_rescate(&mut p, true);
        assert!(
            objetivos_rescate(&p.mundo, &p.contenido)
                .iter()
                .any(|o| o.actor == objetivo)
        );
        let antes = p.resto;
        comenzar(&mut p, IntencionFrontend::ComenzarRescate { objetivo }).unwrap();
        assert!(matches!(p.vista(),VistaSesion::Encuentro(v) if v.rescate));
        // Tamin espera al fondo del campamento: aparece como el cautivo a
        // rescatar cuando el grupo lo ve.
        let mut visto_cautivo = false;
        let mut liberaciones = vec![];
        for _ in 0..400 {
            let VistaSesion::Encuentro(v) = p.vista() else {
                panic!()
            };
            visto_cautivo |= v.fichas.iter().any(|f| f.cautivo && f.rescatado);
            if v.finalizado {
                break;
            }
            liberaciones.extend(
                v.efectos
                    .iter()
                    .filter(|e| matches!(e.clase, crate::encuentro::ClaseEfecto::Libera { .. }))
                    .map(|e| e.frase.texto.clone()),
            );
            // Si el espía no los metió sin ser vistos, la alarma ya sonó y
            // el plan pregunta (contrato 21, §6).
            if v.decision.is_some() {
                elegir(&mut p, None);
                continue;
            }
            avanzar(&mut p);
        }
        assert!(visto_cautivo);
        // La liberación tiene su momento, con la frase que la cuenta.
        assert!(
            liberaciones.iter().any(|t| t.contains("Tamin")),
            "{liberaciones:?}"
        );
        assert_eq!(
            p.ataque.as_ref().unwrap().motor.desenlace,
            Some(Desenlace::Exito)
        );
        assert!(!cautivo(&p.mundo, objetivo));
        assert!(p.mundo.grupo().contiene(objetivo));
        assert!(
            p.mundo
                .relaciones()
                .iter()
                .any(|r| r.tipo() == TipoRelacion::SalvadoPor
                    && r.origen() == ExtremoRelacion::Actor(objetivo)
                    && r.destino() == ExtremoRelacion::Actor(p.mundo.actor_jugador()))
        );
        assert!(objetivos_rescate(&p.mundo, &p.contenido).is_empty());
        assert_eq!(p.resto, antes);
        assert!(!se_entero(&p));
        cierre(&mut p);
        assert!(se_entero(&p));
        assert_ne!(p.resto, antes);
        assert!(comenzar(&mut p, IntencionFrontend::ComenzarRescate { objetivo }).is_err());
    }
    #[test]
    fn rescatar_a_rima_la_libera_de_zahrim() {
        // Rima es esclava de Zahrim, no prisionera: el rescate la libera
        // igual. Un compañero cae, como en la partida que encontró el error.
        let (mut p, _) = partida();
        let claves = p.contenido.claves();
        let (rima, zahrim) = (
            claves.actor_por_clave("rima").unwrap(),
            claves.actor_por_clave("zahrim").unwrap(),
        );
        let zarabad = claves.lugar_por_clave("zarabad").unwrap();
        p.mundo
            .aplicar_lote(LoteOperaciones::uno(OperacionMundo::Trasladar {
                actor: p.mundo.actor_jugador(),
                destino: zarabad,
            }))
            .unwrap();
        p.mundo_visible =
            proyectar_mundo(&p.mundo, &p.mapa, &p.contenido, &p.vision, None).unwrap();
        p.vista = VistaSesion::Disponible(p.mundo_visible.clone());
        assert!(
            objetivos_rescate(&p.mundo, &p.contenido)
                .iter()
                .any(|o| o.actor == rima)
        );
        comenzar(
            &mut p,
            IntencionFrontend::ComenzarRescate { objetivo: rima },
        )
        .unwrap();
        let motor = &mut p.ataque.as_mut().unwrap().motor;
        for f in &mut motor.fichas {
            if !f.aliado {
                f.golpes = 3;
            }
        }
        let caido = motor
            .fichas
            .iter()
            .position(|f| f.aliado && !f.cautivo && f.actor() != Some(p.mundo.actor_jugador()))
            .unwrap();
        motor.fichas[caido].golpes = 2;
        for _ in 0..800 {
            match p.vista() {
                VistaSesion::Encuentro(v) if v.finalizado => break,
                VistaSesion::Encuentro(v) if v.decision.is_some() => {
                    elegir(&mut p, None);
                }
                VistaSesion::Encuentro(_) => avanzar(&mut p),
                otra => panic!("{otra:?}"),
            }
        }
        assert_eq!(
            p.ataque.as_ref().unwrap().motor.desenlace,
            Some(Desenlace::Exito)
        );
        assert!(p.mundo.grupo().contiene(rima));
        assert!(
            p.mundo
                .relaciones()
                .iter()
                .any(|r| r.tipo() == TipoRelacion::LiberadoDe
                    && r.origen() == ExtremoRelacion::Actor(rima)
                    && r.destino() == ExtremoRelacion::Actor(zahrim))
        );
        let VistaSesion::Encuentro(v) = p.vista() else {
            panic!()
        };
        p.procesar(IntencionFrontend::CerrarEncuentro {
            id: v.id,
            paso: v.paso,
        })
        .unwrap();
        assert!(
            !matches!(p.vista(), VistaSesion::Fatal(_)),
            "{:?}",
            p.vista()
        );
    }
    #[test]
    fn rescate_sesion_retirada_guarda_cautiverio_y_guarnicion() {
        let (mut p, _) = partida();
        let objetivo = preparar_rescate(&mut p, false);
        comenzar(&mut p, IntencionFrontend::ComenzarRescate { objetivo }).unwrap();
        // Kazir y Nazur siempre; Hazek y Sufan, sirvientes, a veces.
        assert!(
            (2..=4).contains(
                &p.ataque
                    .as_ref()
                    .unwrap()
                    .motor
                    .fichas
                    .iter()
                    .filter(|f| !f.aliado)
                    .count()
            )
        );
        ordenar_retirada(&mut p);
        for _ in 0..150 {
            if matches!(p.vista(),VistaSesion::Encuentro(v) if v.finalizado) {
                break;
            }
            avanzar(&mut p);
        }
        assert_eq!(
            p.ataque.as_ref().unwrap().motor.desenlace,
            Some(Desenlace::Retirada)
        );
        cierre(&mut p);
        assert!(cautivo(&p.mundo, objetivo));
        assert!(!p.mundo.grupo().contiene(objetivo));
    }
    #[test]
    fn atacar_a_un_guardaespaldas_lleva_a_la_casa_de_su_jefe() {
        let (mut p, _) = partida();
        let lomas = p
            .contenido
            .claves()
            .lugar_por_clave("lomas_de_anir")
            .unwrap();
        p.mundo
            .aplicar_lote(LoteOperaciones::uno(OperacionMundo::Trasladar {
                actor: p.mundo.actor_jugador(),
                destino: lomas,
            }))
            .unwrap();
        let claves = p.contenido.claves();
        let kazir = claves.actor_por_clave("jefe_bandido_kazir").unwrap();
        let situacion = SituacionMision {
            lugar: lomas,
            grupo: vec![p.mundo.actor_jugador()],
            mision: Mision::Matar(claves.actor_por_clave("bandido_hazek").unwrap()),
            hora: desert_tiger_core::encuentros::HORA_DE_LLEGADA,
        };
        assert_eq!(responsable(&p.mundo, &situacion), Some(kazir));
        let e = Encuentro::generar(
            &p.mundo,
            &p.contenido.clases().nucleo,
            &situacion,
            7,
            &mut AzarChaCha(ChaCha12Rng::seed_from_u64(1)),
        )
        .unwrap();
        assert_eq!(e.tipo.asentamiento, Asentamiento::Campamento);
        assert!(
            e.fichas
                .iter()
                .any(|f| !f.aliado && f.actor() == Some(kazir))
        );
    }
    #[test]
    fn todos_los_escenarios_de_desarrollo_se_generan() {
        let (p, _) = partida();
        let claves = p.contenido.claves();
        let situacion = SituacionMision {
            lugar: claves.lugar_por_clave("nuris").unwrap(),
            grupo: vec![p.mundo.actor_jugador()],
            mision: Mision::Matar(claves.actor_por_clave("guardia_qasim").unwrap()),
            hora: desert_tiger_core::encuentros::HORA_DE_LLEGADA,
        };
        for (i, forzado) in desert_tiger_core::encuentros::escenarios_de_desarrollo()
            .iter()
            .enumerate()
        {
            for semilla in 0..4 {
                Encuentro::generar_forzado(
                    &p.mundo,
                    &p.contenido.clases().nucleo,
                    &situacion,
                    7,
                    Some(forzado),
                    &mut AzarChaCha(ChaCha12Rng::seed_from_u64(semilla + 10 * i as u64)),
                )
                .unwrap_or_else(|e| panic!("{}: {e:?}", forzado.nombre));
            }
        }
    }
    /// Corre un escenario de desarrollo desde el motor, sin la sesión:
    /// responde las decisiones con la opción por defecto (o abandonando a los
    /// caídos) y llama `al_pulso` tras cada pulso. Devuelve el tiempo de
    /// generación (contrato 16, 4.8).
    fn correr_escenario(
        p: &Partida,
        forzado: &desert_tiger_core::encuentros::EscenarioForzado,
        semilla: u64,
        pulsos: u64,
        mut al_pulso: impl FnMut(&Encuentro),
    ) -> std::time::Duration {
        let claves = p.contenido.claves();
        let situacion = SituacionMision {
            lugar: claves.lugar_por_clave("nuris").unwrap(),
            grupo: vec![p.mundo.actor_jugador()],
            mision: Mision::Matar(claves.actor_por_clave("guardia_qasim").unwrap()),
            hora: desert_tiger_core::encuentros::HORA_DE_LLEGADA,
        };
        let inicio = std::time::Instant::now();
        let mut motor = Encuentro::generar_forzado(
            &p.mundo,
            &p.contenido.clases().nucleo,
            &situacion,
            semilla,
            Some(forzado),
            &mut AzarChaCha(ChaCha12Rng::seed_from_u64(semilla)),
        )
        .unwrap_or_else(|e| panic!("{}: {e:?}", forzado.nombre));
        let generacion = inicio.elapsed();
        let mut azar = AzarChaCha(ChaCha12Rng::seed_from_u64(semilla ^ 0x617461717565));
        while motor.pulso < pulsos && motor.desenlace.is_none() {
            if let Some(o) = motor.oportunidad() {
                let opcion = o.por_defecto();
                motor.elegir(opcion).unwrap();
            } else if !motor.decision_evacuacion().is_empty() {
                motor.responder_evacuacion(true).unwrap();
            } else if motor.avanzar(&mut azar).is_err() || motor.bloqueado {
                break;
            } else {
                al_pulso(&motor);
            }
        }
        generacion
    }
    fn escenarios_elegidos(
        defecto: &[&str],
    ) -> Vec<&'static desert_tiger_core::encuentros::EscenarioForzado> {
        let todos = desert_tiger_core::encuentros::escenarios_de_desarrollo();
        let pedidos = std::env::var("ESCENARIOS").ok();
        let nombres: Vec<String> = match &pedidos {
            Some(v) if v == "todos" => todos.iter().map(|e| e.nombre.to_string()).collect(),
            Some(v) => v.split(';').map(str::to_string).collect(),
            None => defecto.iter().map(|s| s.to_string()).collect(),
        };
        nombres
            .iter()
            .map(|n| {
                todos
                    .iter()
                    .find(|e| e.nombre == n.as_str())
                    .unwrap_or_else(|| panic!("no hay escenario «{n}»"))
            })
            .collect()
    }
    /// Equivalencia del índice del mundo (contrato 16, 4.8; temporal,
    /// etapa 1): en todos los escenarios de desarrollo, al generar y tras
    /// unos pulsos (con puertas que cambian).
    #[test]
    #[ignore]
    fn equivalencia_del_indice() {
        let (p, _) = partida();
        // `ESCENARIOS`, `SEMILLA` (3), `PULSOS` (20) y `CADA` (5) para buscar
        // una diferencia puntual.
        let var = |n: &str, d: u64| std::env::var(n).map_or(d, |v| v.parse().unwrap());
        let (semilla, hasta, cada) = (var("SEMILLA", 3), var("PULSOS", 20), var("CADA", 5));
        let todos: Vec<&str> = desert_tiger_core::encuentros::escenarios_de_desarrollo()
            .iter()
            .map(|e| e.nombre)
            .collect();
        for forzado in escenarios_elegidos(&todos) {
            let mut pulsos = 0;
            correr_escenario(&p, forzado, semilla, hasta, |m| {
                pulsos += 1;
                if pulsos % cada == 1 % cada {
                    m.verificar_indice()
                        .unwrap_or_else(|e| panic!("{}: {e}", forzado.nombre));
                }
            });
        }
    }
    /// Banco de capacidad (PLAN-2026-089): los casos de la etapa 5.
    const CASOS_CAPACIDAD: [(&str, &str, &str); 8] = [
        ("Calles, barrio ordenado, sin agua", "matar", "nuris"),
        ("Calles, barrio viejo, río y mar, puerto", "matar", "nuris"),
        ("Palacio, barrio ordenado, puerto", "robar", "nuris"),
        (
            "Palacio, barrio viejo, sin agua",
            "rescatar",
            "lomas_de_anir",
        ),
        ("Gran puerto, blanco en la aduana", "matar", "nuris"),
        ("Campamento elevado en ladera", "matar", "nuris"),
        ("Fuerte en descampado", "matar", "nuris"),
        ("Descampado", "matar", "nuris"),
    ];

    /// Una partida del banco: corre hasta el desenlace o `tope` pulsos y
    /// devuelve su línea de métricas.
    /// Nombre de la variante de un valor, sin sus datos.
    fn variante(v: &impl std::fmt::Debug) -> String {
        let t = format!("{v:?}");
        t.split(['{', '(', ' ']).next().unwrap_or("").to_string()
    }

    /// Detectores de trabas y conteo de momentos del banco (PLAN-2026-090,
    /// 6.1). Cuentan rachas: pulsos seguidos en que una ficha va y vuelve, o
    /// quiere moverse y la tapa una casilla ocupada. Solo cuentan el grupo y
    /// quien pelea enterado; la rutina de los guardias, no.
    #[derive(Default)]
    struct Trabas {
        // Por ficha: posiciones de los dos pulsos anteriores y rachas en curso.
        previas: std::collections::BTreeMap<
            u16,
            (
                Option<desert_tiger_core::encuentros::Posicion>,
                Option<desert_tiger_core::encuentros::Posicion>,
            ),
        >,
        en_curso: std::collections::BTreeMap<(u8, u16), (u32, u64)>,
        estancado: (u32, u64),
        // Por detector: largo de racha → cuántas.
        rachas: std::collections::BTreeMap<(u8, u32), u32>,
        // Por detector: la racha más larga, con semilla, pulso y ficha.
        peor: std::collections::BTreeMap<u8, (u32, u64, u64, u16)>,
        momentos: std::collections::BTreeMap<String, u32>,
    }
    const DETECTORES: [&str; 4] = [
        "idas y vueltas",
        "tapado por un compañero",
        "tapado por un rival",
        "sin progreso",
    ];
    impl Trabas {
        fn momento(&mut self, m: String) {
            *self.momentos.entry(m).or_default() += 1;
        }
        fn terminar(&mut self, d: u8, ficha: u16, semilla: u64, pulso: u64) {
            let (n, desde) = if d == 3 {
                std::mem::take(&mut self.estancado)
            } else {
                self.en_curso.remove(&(d, ficha)).unwrap_or_default()
            };
            if n == 0 {
                return;
            }
            *self.rachas.entry((d, n)).or_default() += 1;
            let _ = pulso;
            let peor = self.peor.entry(d).or_default();
            if n > peor.0 {
                *peor = (n, semilla, desde, ficha);
            }
        }
        fn seguir(&mut self, d: u8, ficha: u16, sigue: bool, semilla: u64, pulso: u64) {
            if sigue {
                let e = if d == 3 {
                    &mut self.estancado
                } else {
                    self.en_curso.entry((d, ficha)).or_default()
                };
                if e.0 == 0 {
                    e.1 = pulso;
                }
                e.0 += 1;
            } else {
                self.terminar(d, ficha, semilla, pulso);
            }
        }
        fn observar(&mut self, m: &Encuentro, _caso: &str, semilla: u64) {
            use desert_tiger_core::encuentros::Suceso;
            let pulso = m.pulso;
            let tapados = m.diag_tapados();
            for f in &m.fichas {
                let cuenta = f.puede_actuar() && (f.aliado || (f.pelea() && m.enterado(f.id)));
                let id = f.id.0;
                let (p2, p1) = self.previas.get(&id).copied().unwrap_or_default();
                let vuelve = cuenta && p2 == Some(f.posicion) && p1 != Some(f.posicion);
                self.seguir(0, id, vuelve, semilla, pulso);
                let tapado = tapados.iter().find(|(t, _)| *t == f.id).map(|(_, c)| *c);
                self.seguir(1, id, cuenta && tapado == Some(true), semilla, pulso);
                self.seguir(2, id, cuenta && tapado == Some(false), semilla, pulso);
                self.previas.insert(id, (p1, Some(f.posicion)));
            }
            self.seguir(3, 0, m.pulsos_sin_progreso() > 0, semilla, pulso);
            for s in &m.sucesos {
                let nombre = match s {
                    Suceso::ComportamientoIniciado {
                        tipo,
                        motivo,
                        aliado,
                        ..
                    } => format!(
                        "inicia {} {tipo:?} por {}",
                        if *aliado { "grupo" } else { "banda" },
                        variante(motivo)
                    ),
                    Suceso::Acometida { aliado, .. } => {
                        format!("acomete {}", if *aliado { "grupo" } else { "banda" })
                    }
                    Suceso::DesenlaceComportamiento {
                        tipo, desenlace, ..
                    } => {
                        format!("desenlace {tipo:?}: {}", variante(desenlace))
                    }
                    // Detector: golpes a quien no pelea (gente de la calle,
                    // sirvientes). No debería haber ninguno.
                    Suceso::Golpe {
                        blanco, reaccion, ..
                    } if m.ficha(*blanco).is_some_and(|f| f.presente) => {
                        format!(
                            "golpe a quien no pelea ({})",
                            if *reaccion { "reacción" } else { "ataque" }
                        )
                    }
                    _ => continue,
                };
                self.momento(nombre);
            }
        }
        /// Fin de una partida: se cierran las rachas abiertas.
        fn cerrar(&mut self, _caso: &str, semilla: u64, pulso: u64) {
            let abiertas: Vec<(u8, u16)> = self.en_curso.keys().copied().collect();
            for (d, f) in abiertas {
                self.terminar(d, f, semilla, pulso);
            }
            self.terminar(3, 0, semilla, pulso);
            self.previas.clear();
        }
        fn informar(&self, caso: &str) {
            println!("== trabas {caso}");
            for (d, nombre) in DETECTORES.iter().enumerate() {
                let d = d as u8;
                let dist: Vec<String> = self
                    .rachas
                    .iter()
                    .filter(|((k, _), _)| *k == d)
                    .map(|((_, n), c)| format!("{n}:{c}"))
                    .collect();
                let peor = self
                    .peor
                    .get(&d)
                    .map(|(n, s, p, f)| format!(" · peor {n} (semilla {s}, pulso {p}, ficha {f})"))
                    .unwrap_or_default();
                println!("   {nombre}: [{}]{peor}", dist.join(" "));
            }
            for (m, n) in &self.momentos {
                println!("   momento {m}: {n}");
            }
        }
    }

    fn partida_de_capacidad(
        p: &Partida,
        (nombre, mision, lugar): (&str, &str, &str),
        semilla: u64,
        tope: u64,
        tiempos: &mut Vec<f64>,
        mut registro: Option<&mut Vec<Vec<desert_tiger_core::encuentros::DiagRival>>>,
        trabas: &mut Trabas,
    ) -> String {
        use desert_tiger_core::encuentros::{Desenlace, Situacion};
        let claves = p.contenido.claves();
        let mision = match mision {
            "matar" => Mision::Matar(claves.actor_por_clave("guardia_qasim").unwrap()),
            "robar" => Mision::Robar(claves.objeto_por_clave("copa_dos_mareas").unwrap()),
            "rescatar" => Mision::Rescatar(claves.actor_por_clave("tamin").unwrap()),
            otra => panic!("misión desconocida: {otra}"),
        };
        let situacion = SituacionMision {
            lugar: claves.lugar_por_clave(lugar).unwrap(),
            grupo: grupo_de_ataque(&p.mundo),
            mision,
            hora: desert_tiger_core::encuentros::HORA_DE_LLEGADA,
        };
        let forzado = desert_tiger_core::encuentros::escenarios_de_desarrollo()
            .iter()
            .find(|e| e.nombre == nombre)
            .unwrap_or_else(|| panic!("no hay escenario «{nombre}»"));
        let mut motor = Encuentro::generar_forzado(
            &p.mundo,
            &p.contenido.clases().nucleo,
            &situacion,
            semilla,
            Some(forzado),
            &mut AzarChaCha(ChaCha12Rng::seed_from_u64(semilla)),
        )
        .unwrap_or_else(|e| panic!("{nombre}: {e:?}"));
        // Se mira la IA, no el balance: tantos oponentes como atacantes.
        motor.igualar_bandos();
        let mut azar = AzarChaCha(ChaCha12Rng::seed_from_u64(semilla ^ 0x617461717565));
        let (mut objetivo, mut alarma_antes) = (None, false);
        let (mut sin_progreso, mut esperando, mut sin_paso, mut a_la_vista) = (0, 0, 0, 0);
        let mut se_retiro = false;
        let mut bloqueado = false;
        while motor.pulso < tope && motor.desenlace.is_none() {
            if let Some(o) = motor.oportunidad() {
                if o.situacion == Situacion::SinPasoOculto {
                    sin_paso += 1;
                }
                trabas.momento(format!("decisión {}", variante(&o.situacion)));
                let opcion = o.por_defecto();
                motor.elegir(opcion).unwrap();
                continue;
            }
            if !motor.decision_evacuacion().is_empty() {
                motor.responder_evacuacion(true).unwrap();
                continue;
            }
            let inicio = std::time::Instant::now();
            if motor.avanzar(&mut azar).is_err() || motor.bloqueado {
                bloqueado = true;
                break;
            }
            tiempos.push(inicio.elapsed().as_secs_f64() * 1000.0);
            trabas.observar(&motor, nombre, semilla);
            if let Some(r) = registro.as_deref_mut() {
                r.push(motor.diag_rivales());
            }
            if objetivo.is_none() && motor.objetivo_alcanzado() {
                objetivo = Some(motor.pulso);
                alarma_antes = motor.en_alerta(false);
            }
            sin_progreso += u32::from(motor.pulsos_sin_progreso() > 0);
            esperando += u32::from(motor.espera_del_grupo().is_some());
            a_la_vista += u32::from(motor.grupo_a_la_vista());
            se_retiro |= motor.retirandose();
        }
        trabas.cerrar(nombre, semilla, motor.pulso);
        let desenlace = match motor.desenlace {
            Some(Desenlace::Exito) => "exito",
            Some(Desenlace::Retirada) => "retirada",
            Some(Desenlace::Captura { .. }) => "captura",
            Some(Desenlace::Derrota) => "derrota",
            None if bloqueado => "bloqueado",
            None => "sin_desenlace",
        };
        let sin_alarma = u8::from(objetivo.is_some() && !alarma_antes);
        let extraccion = if forzado.nombre.starts_with("Palacio") {
            u8::from(motor.extraccion_fuera()).to_string()
        } else {
            "-".into()
        };
        let retirada = if se_retiro {
            u8::from(matches!(
                motor.desenlace,
                Some(Desenlace::Retirada | Desenlace::Exito)
            ))
            .to_string()
        } else {
            "-".into()
        };
        let objetivo = objetivo.map_or("-".into(), |p| p.to_string());
        format!(
            "{nombre}|{semilla}|{desenlace}|{sin_alarma}|{extraccion}|{retirada}|{objetivo}|{sin_progreso}|{esperando}|{sin_paso}|{a_la_vista}|{}",
            motor.pulso
        )
    }

    /// Banco de capacidad (PLAN-2026-089, contrato 16, 8.5). La primera vez
    /// (o con `GRABAR=1`) graba la referencia; si no, compara con ella.
    /// `CASOS="a;b"`, `SEMILLAS` (20) y `PULSOS` (200).
    /// Acierto de la lectura del rival (PLAN-2026-089, punto 0): cada
    /// lectura se compara con lo que el rival hizo de verdad en los pulsos
    /// siguientes. Temporal: se borra en la etapa 6.
    #[test]
    #[ignore]
    fn acierto_lectura() {
        use desert_tiger_core::encuentros::{DiagRival, Lectura};
        use std::collections::BTreeMap;
        let (p, _) = partida();
        let (mut p_rescate, _) = partida();
        preparar_rescate(&mut p_rescate, false);
        let var = |n: &str, d: u64| std::env::var(n).map_or(d, |v| v.parse().unwrap());
        let (semillas, tope) = (var("SEMILLAS", 5), var("PULSOS", 200));
        let filtro = std::env::var("CASOS").ok();
        // La verdad sale de lo que el rival hace en los pulsos siguientes.
        let verdad = |pulsos: &[Vec<DiagRival>], t: usize, k: usize| -> Option<Lectura> {
            let r = &pulsos[t][k];
            if r.contacto {
                return Some(Lectura::Pelea);
            }
            if !r.enterado {
                return Some(Lectura::Ronda);
            }
            let futuro: Vec<&DiagRival> = pulsos[t + 1..].iter().take(6).map(|p| &p[k]).collect();
            if futuro.len() < 4 {
                return None;
            }
            // Solo cuenta lo que hace el rival: si el grupo se le acerca a
            // un guardia quieto, el guardia se atrinchera, no viene.
            if futuro.iter().take(4).all(|f| {
                let (a, b) = (f.posicion, r.posicion);
                a.x.abs_diff(b.x).max(a.y.abs_diff(b.y)) <= 1 && a.z == b.z
            }) {
                return Some(Lectura::SeAtrinchera);
            }
            if futuro.iter().any(|f| f.contacto) {
                return Some(Lectura::Viene);
            }
            // Huir es que su bando se quebró; alejarse sin eso (ir a avisar,
            // dar un rodeo) no es huir.
            if r.huye || futuro.iter().take(2).any(|f| f.huye) {
                return Some(Lectura::Huye);
            }
            let fin = futuro.last()?;
            let (d0, d1) = (r.al_grupo? as i64, fin.al_grupo? as i64);
            (d1 <= d0 - 3).then_some(Lectura::Viene)
        };
        let mut tabla: BTreeMap<(Lectura, Option<Lectura>), u32> = BTreeMap::new();
        let mut demoras: Vec<u32> = vec![];
        let mut por_info: BTreeMap<(Lectura, u8), (u32, u32)> = BTreeMap::new();
        let mut conjunto: BTreeMap<(Lectura, u8), (u32, u32)> = BTreeMap::new();
        for caso in CASOS_CAPACIDAD {
            if filtro
                .as_deref()
                .is_some_and(|f| !f.split(';').any(|c| c == caso.0))
            {
                continue;
            }
            let pp = if caso.1 == "rescatar" { &p_rescate } else { &p };
            for semilla in 1..=semillas {
                let mut pulsos = vec![];
                partida_de_capacidad(
                    pp,
                    caso,
                    semilla,
                    tope,
                    &mut vec![],
                    Some(&mut pulsos),
                    &mut Trabas::default(),
                );
                for t in 0..pulsos.len() {
                    for k in 0..pulsos[t].len() {
                        let Some(l) = pulsos[t][k].lectura else {
                            continue;
                        };
                        if l == Lectura::Desconocido {
                            continue;
                        }
                        *tabla.entry((l, verdad(&pulsos, t, k))).or_default() += 1;
                        if let Some(v) = verdad(&pulsos, t, k) {
                            let nivel = pulsos[t][k].informacion;
                            let e = por_info.entry((v, nivel)).or_insert((0u32, 0u32));
                            e.1 += 1;
                            e.0 += u32::from(l.asumida() == v);
                            let c = conjunto.entry((v, nivel)).or_insert((0u32, 0u32));
                            c.1 += 1;
                            c.0 += u32::from(l.posibles().contains(&v));
                        }
                    }
                }
                // Demora: cuando la verdad cambia, pulsos hasta que la lectura
                // la alcanza.
                for k in 0..pulsos.first().map_or(0, Vec::len) {
                    let mut previa = None;
                    for t in 0..pulsos.len() {
                        let v = verdad(&pulsos, t, k);
                        if v.is_some() && v != previa && previa.is_some() {
                            let n = (t..pulsos.len())
                                .find(|&u| pulsos[u][k].lectura == v)
                                .map_or(99, |u| (u - t) as u32);
                            demoras.push(n);
                        }
                        if v.is_some() {
                            previa = v;
                        }
                    }
                }
            }
        }
        let mut por_verdad: BTreeMap<Option<Lectura>, (u32, u32)> = BTreeMap::new();
        for ((l, v), n) in &tabla {
            let e = por_verdad.entry(*v).or_default();
            e.1 += n;
            if Some(*l) == *v {
                e.0 += n;
            }
            println!("lectura {l:?} / verdad {v:?}: {n}");
        }
        let (mut bien, mut total) = (0, 0);
        for (v, (b, t)) in &por_verdad {
            println!("verdad {v:?}: {b}/{t} acertadas");
            if v.is_some() {
                bien += b;
                total += t;
            }
        }
        for ((v, nivel), (b, t)) in &por_info {
            let nombre = ["poca", "media", "mucha"][usize::from(*nivel)];
            let (cb, _) = conjunto[&(*v, *nivel)];
            println!(
                "info {nombre:5} verdad {v:?}: asumida {b}/{t} ({:.0} %), entre las posibles {cb}/{t} ({:.0} %)",
                100.0 * f64::from(*b) / f64::from((*t).max(1)),
                100.0 * f64::from(cb) / f64::from((*t).max(1))
            );
        }
        demoras.sort();
        println!(
            "acierto {:.0} % ({bien}/{total}); demora mediana {:?}, p80 {:?}",
            100.0 * f64::from(bien) / f64::from(total.max(1)),
            demoras.get(demoras.len() / 2),
            demoras.get(demoras.len() * 4 / 5)
        );
    }

    /// PLAN-2026-091, paso 1: reproduce los errores de la prueba jugable del
    /// 2026-12-19. Juega las partidas respondiendo como el usuario y busca
    /// semillas donde aparece cada error. `SEMILLAS=N`, `PULSOS=N`.
    #[test]
    #[ignore]
    fn errores_prueba_jugable() {
        use desert_tiger_core::encuentros::{
            DesenlaceComportamiento, Opcion, Papel, Posicion, Situacion, Suceso, TipoComportamiento,
        };
        use std::collections::BTreeMap;
        type Respuestas = &'static [(Situacion, Opcion)];
        const CASOS: [(&str, &str, &str, &str, Respuestas); 8] = [
            (
                "palacio, emboscar a Kazir y cargar",
                "Palacio, barrio viejo, sin agua",
                "kazir",
                "lomas_de_anir",
                &[(Situacion::EnPosicion, Opcion::Cargar)],
            ),
            (
                "calles, emboscar a Kazir y cargar",
                "Calles, barrio viejo, sin agua",
                "kazir",
                "lomas_de_anir",
                &[(Situacion::EnPosicion, Opcion::Cargar)],
            ),
            (
                "campamento, defenderse y esperar",
                "Campamento elevado en ladera",
                "rescatar",
                "lomas_de_anir",
                &[
                    (Situacion::Descubiertos, Opcion::Defenderse),
                    (Situacion::Inactividad, Opcion::Esperar),
                ],
            ),
            (
                "campamento, liberado, resistir y retirarse",
                "Campamento elevado en ladera",
                "rescatar",
                "lomas_de_anir",
                &[
                    (Situacion::SinPasoOculto, Opcion::PorElObjetivo),
                    (Situacion::Liberado, Opcion::Defenderse),
                    (Situacion::Inactividad, Opcion::Retirarse),
                ],
            ),
            (
                "palacio, rescate por el objetivo",
                "Palacio, barrio viejo, sin agua",
                "rescatar",
                "lomas_de_anir",
                &[
                    (Situacion::SinPasoOculto, Opcion::PorElObjetivo),
                    (Situacion::Inactividad, Opcion::Retirarse),
                ],
            ),
            (
                "palacio, emboscar y cargar",
                "Palacio, barrio ordenado, puerto",
                "matar",
                "nuris",
                &[(Situacion::EnPosicion, Opcion::Cargar)],
            ),
            (
                "calles, emboscar y cargar",
                "Calles, barrio viejo, sin agua",
                "matar",
                "nuris",
                &[(Situacion::EnPosicion, Opcion::Cargar)],
            ),
            // Por el objetivo con la alarma ya sonando: uno va a matar a Qasim.
            (
                "palacio, descubiertos, por el objetivo",
                "Palacio, barrio ordenado, puerto",
                "matar",
                "nuris",
                &[
                    (Situacion::Descubiertos, Opcion::PorElObjetivo),
                    (Situacion::SinPasoOculto, Opcion::PorElObjetivo),
                    (Situacion::Inactividad, Opcion::Retirarse),
                ],
            ),
        ];
        const ERRORES: [&str; 7] = [
            "1-3 expuesto solo",
            "4 carga que queda sola",
            "5 puesto de acecho que cambia",
            "6 compañeros que se intercambian",
            "7 grupo partido buscando",
            "sin progreso 30 pulsos",
            "8 persecución que se reinicia",
        ];
        let (p, _) = partida();
        let (mut p_rescate, _) = partida();
        preparar_rescate(&mut p_rescate, false);
        let var = |n: &str, d: u64| std::env::var(n).map_or(d, |v| v.parse().unwrap());
        let (semillas, tope) = (var("SEMILLAS", 20), var("PULSOS", 300));
        let claves = p.contenido.claves();
        let cerca = |a: Posicion, b: Posicion| {
            a.z == b.z && a.x.abs_diff(b.x) <= 1 && a.y.abs_diff(b.y) <= 1 && a != b
        };
        // `REGISTRAR=semilla` y `CASO=parte del título`: escribe el registro
        // de esa partida en `DT_REGISTROS` (o en el temporal).
        let registrar: Option<u64> = std::env::var("REGISTRAR").ok().map(|v| v.parse().unwrap());
        let caso_pedido = std::env::var("CASO").ok();
        // `BANCO=escenario;misión;lugar`: un caso del banco, con las opciones
        // por defecto.
        let banco: Vec<(&str, &str, &str, &str, Respuestas)> = std::env::var("BANCO")
            .ok()
            .map(|v| {
                let v: &'static str = Box::leak(v.into_boxed_str());
                let c: Vec<&'static str> = v.split(';').collect();
                vec![("banco", c[0], c[1], c[2], &[][..])]
            })
            .unwrap_or_else(|| CASOS.to_vec());
        for (titulo, escenario, mision, lugar, respuestas) in banco {
            if caso_pedido
                .as_ref()
                .is_some_and(|c| !titulo.contains(c.as_str()))
            {
                continue;
            }
            // error → (semilla, pulso, ficha, valor) de cada aparición
            let mut vistos: BTreeMap<usize, Vec<(u64, u64, u16, u32)>> = BTreeMap::new();
            // Dónde se cierra el grupo: contra un paso angosto o en el lugar.
            let mut formaciones = [0u32; 2];
            for semilla in 1..=semillas {
                let p = if matches!(mision, "matar" | "robar") {
                    &p
                } else {
                    &p_rescate
                };
                let m = match mision {
                    "kazir" => Mision::Matar(claves.actor_por_clave("jefe_bandido_kazir").unwrap()),
                    "matar" => Mision::Matar(claves.actor_por_clave("guardia_qasim").unwrap()),
                    "robar" => Mision::Robar(claves.objeto_por_clave("copa_dos_mareas").unwrap()),
                    _ => Mision::Rescatar(claves.actor_por_clave("tamin").unwrap()),
                };
                let situacion = SituacionMision {
                    lugar: claves.lugar_por_clave(lugar).unwrap(),
                    grupo: grupo_de_ataque(&p.mundo),
                    mision: m,
                    hora: desert_tiger_core::encuentros::HORA_DE_LLEGADA,
                };
                let forzado = desert_tiger_core::encuentros::escenarios_de_desarrollo()
                    .iter()
                    .find(|e| e.nombre == escenario)
                    .unwrap();
                let mut motor = Encuentro::generar_forzado(
                    &p.mundo,
                    &p.contenido.clases().nucleo,
                    &situacion,
                    semilla,
                    Some(forzado),
                    &mut AzarChaCha(ChaCha12Rng::seed_from_u64(semilla)),
                )
                .unwrap();
                motor.igualar_bandos();
                let nombre = |i| nombre_de(&p.contenido, i);
                let mut texto = (registrar == Some(semilla))
                    .then(|| super::super::registro_combate::cabecera(&motor, titulo, &nombre));
                let mut azar = AzarChaCha(ChaCha12Rng::seed_from_u64(semilla ^ 0x617461717565));
                let mut antes: BTreeMap<u16, Posicion> = BTreeMap::new();
                let mut puestos: BTreeMap<u16, (Posicion, u32)> = BTreeMap::new();
                let mut cruces: BTreeMap<(u16, u16), u32> = BTreeMap::new();
                let mut partido = 0u32;
                // 8: el pulso en que cada bando agotó su última persecución.
                let mut agotada: [Option<u64>; 2] = [None, None];
                let mut quietos = 0u32;
                while motor.pulso < tope && motor.desenlace.is_none() {
                    if let Some(o) = motor.oportunidad() {
                        let opcion = respuestas
                            .iter()
                            .find(|(s, op)| *s == o.situacion && o.opciones.contains(op))
                            .map_or(o.por_defecto(), |(_, op)| *op);
                        if let Some(t) = texto.as_mut() {
                            t.push_str(&format!("\nDECISIÓN {:?} → {opcion:?}\n", o.situacion));
                        }
                        motor.elegir(opcion).unwrap();
                        continue;
                    }
                    if !motor.decision_evacuacion().is_empty() {
                        motor.responder_evacuacion(true).unwrap();
                        continue;
                    }
                    let previas = motor.fichas.clone();
                    let fallo = motor.avanzar(&mut azar).is_err();
                    if let Some(t) = texto.as_mut() {
                        t.push_str(&super::super::registro_combate::pulso(
                            &motor, &previas, None, &nombre,
                        ));
                    }
                    if fallo || motor.bloqueado {
                        println!("   bloqueado: semilla {semilla}, pulso {}", motor.pulso);
                        break;
                    }
                    let pulso = motor.pulso;
                    let capaces: Vec<_> =
                        motor.fichas.iter().filter(|f| f.puede_actuar()).collect();
                    let carga = motor
                        .combate_vigente(true)
                        .is_some_and(|c| c.tipo == TipoComportamiento::Cargar);
                    // 1-3: un miembro del grupo se mueve a donde lo alcanzan al
                    // menos dos rivales y más que compañeros tiene al lado. No
                    // cuenta quien sale de donde lo alcanzaban más (PLAN-2026-092).
                    for f in capaces.iter().filter(|f| f.aliado) {
                        let desde = antes.get(&f.id.0).copied().filter(|p| *p != f.posicion);
                        let rivales_en = |q: Posicion| {
                            capaces
                                .iter()
                                .filter(|r| !r.aliado && r.pelea() && cerca(r.posicion, q))
                                .count()
                        };
                        let rivales = rivales_en(f.posicion);
                        let aliados = capaces
                            .iter()
                            .filter(|r| r.aliado && cerca(r.posicion, f.posicion))
                            .count();
                        let mejora = desde.is_some_and(|p| rivales_en(p) > rivales);
                        if desde.is_some()
                            && !mejora
                            && !carga
                            && rivales >= 2
                            && rivales > aliados + 1
                        {
                            vistos.entry(0).or_default().push((
                                semilla,
                                pulso,
                                f.id.0,
                                rivales as u32,
                            ));
                        }
                    }
                    for s in &motor.sucesos {
                        // 8: una persecución que empieza a menos de 3 pulsos
                        // de agotarse otra del mismo bando.
                        match s {
                            Suceso::DesenlaceComportamiento {
                                tipo: TipoComportamiento::Perseguir,
                                desenlace: DesenlaceComportamiento::Agotado,
                                aliado,
                            } => agotada[usize::from(*aliado)] = Some(motor.pulso),
                            Suceso::ComportamientoIniciado {
                                tipo: TipoComportamiento::Perseguir,
                                aliado,
                                ..
                            } if agotada[usize::from(*aliado)]
                                .is_some_and(|p| motor.pulso <= p + 2) =>
                            {
                                vistos.entry(6).or_default().push((
                                    semilla,
                                    pulso,
                                    0,
                                    u32::from(*aliado),
                                ));
                            }
                            _ => {}
                        }
                        if let Suceso::ComportamientoIniciado {
                            tipo: TipoComportamiento::Juntos,
                            aliado: true,
                            motivo,
                            ..
                        } = s
                        {
                            let paso = matches!(
                                motivo,
                                desert_tiger_core::encuentros::MotivoComportamiento::PasoCercano { .. }
                            );
                            formaciones[usize::from(!paso)] += 1;
                        }
                        if let Suceso::DesenlaceComportamiento {
                            tipo: TipoComportamiento::Cargar,
                            desenlace: DesenlaceComportamiento::QuedaSolo(q),
                            ..
                        } = s
                            && motor.ficha(*q).is_some_and(|f| f.aliado)
                        {
                            vistos.entry(1).or_default().push((semilla, pulso, q.0, 0));
                        }
                    }
                    // 5: la casilla que elige alguien en su puesto cambia pulso
                    // tras pulso.
                    for f in capaces.iter().filter(|f| f.aliado) {
                        let apostado = motor
                            .direccion(f.id)
                            .is_some_and(|d| matches!(d.papel, Papel::Apostado { .. }));
                        let Some(q) = motor.destino_elegido(f.id).filter(|_| apostado) else {
                            puestos.remove(&f.id.0);
                            continue;
                        };
                        let e = puestos.entry(f.id.0).or_insert((q, 0));
                        if e.0 != q {
                            e.1 += 1;
                            if e.1 == 5 {
                                vistos
                                    .entry(2)
                                    .or_default()
                                    .push((semilla, pulso, f.id.0, 5));
                            }
                        } else {
                            e.1 = 0;
                        }
                        e.0 = q;
                    }
                    // 6: dos compañeros se cambian de lugar pulso tras pulso.
                    let grupo: Vec<_> = capaces.iter().filter(|f| f.aliado).collect();
                    for a in &grupo {
                        for b in grupo.iter().filter(|b| b.id.0 > a.id.0) {
                            let cruzan = antes.get(&a.id.0) == Some(&b.posicion)
                                && antes.get(&b.id.0) == Some(&a.posicion);
                            let n = cruces.entry((a.id.0, b.id.0)).or_default();
                            *n = if cruzan { *n + 1 } else { 0 };
                            if *n == 4 {
                                vistos.entry(3).or_default().push((
                                    semilla,
                                    pulso,
                                    a.id.0,
                                    u32::from(b.id.0),
                                ));
                            }
                        }
                    }
                    // 7: con dos o más buscando, alguno sin compañero a 8
                    // casillas o menos, 10 pulsos (nadie busca solo).
                    let exploran: Vec<_> = grupo
                        .iter()
                        .filter(|f| {
                            motor
                                .direccion(f.id)
                                .is_some_and(|d| d.papel == Papel::Explorador)
                        })
                        .collect();
                    let lejos = exploran.len() > 1
                        && exploran.iter().any(|a| {
                            !exploran.iter().any(|b| {
                                b.id != a.id
                                    // Una escalera cambia de piso de a un
                                    // nivel: en ella, en fila, no están
                                    // separados.
                                    && a.posicion.z.abs_diff(b.posicion.z) <= 3
                                    && a.posicion
                                        .x
                                        .abs_diff(b.posicion.x)
                                        .max(a.posicion.y.abs_diff(b.posicion.y))
                                        <= 8
                            })
                        });
                    quietos = if motor.pulsos_sin_progreso() > 0 {
                        quietos + 1
                    } else {
                        0
                    };
                    if quietos == 30 {
                        vistos.entry(5).or_default().push((semilla, pulso, 0, 30));
                    }
                    partido = if lejos { partido + 1 } else { 0 };
                    if partido == 10 {
                        vistos.entry(4).or_default().push((semilla, pulso, 0, 10));
                    }
                    antes = motor.fichas.iter().map(|f| (f.id.0, f.posicion)).collect();
                }
                if let Some(t) = texto {
                    let carpeta = std::env::var("DT_REGISTROS")
                        .map(std::path::PathBuf::from)
                        .unwrap_or_else(|_| std::env::temp_dir().join("dt-registros-combate"));
                    std::fs::create_dir_all(&carpeta).unwrap();
                    let archivo = carpeta.join(format!(
                        "error-s{semilla}-{}.log",
                        titulo.replace([' ', ','], "_")
                    ));
                    std::fs::write(&archivo, t).unwrap();
                    println!("registro: {}", archivo.display());
                }
            }
            println!("== {titulo} ({escenario})");
            println!(
                "   el grupo se cierra: contra un paso {}, en el lugar {}",
                formaciones[0], formaciones[1]
            );
            for (i, nombre) in ERRORES.iter().enumerate() {
                let v = vistos.get(&i).map(Vec::as_slice).unwrap_or_default();
                let mut por_semilla: BTreeMap<u64, Vec<String>> = BTreeMap::new();
                for (s, pu, fi, val) in v {
                    por_semilla
                        .entry(*s)
                        .or_default()
                        .push(format!("p{pu}·f{fi}·{val}"));
                }
                let lista: Vec<String> = por_semilla
                    .iter()
                    .map(|(s, l)| {
                        format!(
                            "s{s}[{}]",
                            l.iter().take(3).cloned().collect::<Vec<_>>().join(" ")
                        )
                    })
                    .collect();
                println!(
                    "   {nombre}: {} veces en {} semillas · {}",
                    v.len(),
                    por_semilla.len(),
                    lista.join(" ")
                );
            }
        }
    }

    #[test]
    #[ignore]
    fn capacidad_combate() {
        const NOMBRES: [&str; 10] = [
            "desenlace",
            "objetivo sin alarma",
            "extracción",
            "retirada cumplida",
            "pulsos hasta el objetivo",
            "pulsos sin progreso",
            "pulsos esperando",
            "esperas sin paso oculto",
            "pulsos a la vista",
            "pulsos",
        ];
        let (p, _) = partida();
        // El rescate necesita al grupo en las Lomas de Anir, con Tamín cautivo.
        let (mut p_rescate, _) = partida();
        preparar_rescate(&mut p_rescate, false);
        let var = |n: &str, d: u64| std::env::var(n).map_or(d, |v| v.parse().unwrap());
        let (semillas, tope) = (var("SEMILLAS", 20), var("PULSOS", 200));
        let pedidos: Option<Vec<String>> = std::env::var("CASOS")
            .ok()
            .map(|v| v.split(';').map(str::to_string).collect());
        let ruta =
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/datos/capacidad.txt");
        let mut lineas = Vec::new();
        let mut tiempos = Vec::new();
        let mut trabas: std::collections::BTreeMap<&str, Trabas> = Default::default();
        for caso in CASOS_CAPACIDAD {
            if pedidos
                .as_ref()
                .is_some_and(|v| !v.iter().any(|n| n == caso.0))
            {
                continue;
            }
            for semilla in 1..=semillas {
                let p = if caso.1 == "rescatar" { &p_rescate } else { &p };
                lineas.push(partida_de_capacidad(
                    p,
                    caso,
                    semilla,
                    tope,
                    &mut tiempos,
                    None,
                    trabas.entry(caso.0).or_default(),
                ));
            }
        }
        for (caso, t) in &trabas {
            t.informar(caso);
        }
        tiempos.sort_by(f64::total_cmp);
        if let (Some(max), false) = (tiempos.last(), tiempos.is_empty()) {
            println!(
                "tiempo por pulso: mediana {:.1} ms, máximo {:.1} ms",
                tiempos[tiempos.len() / 2],
                max
            );
        }
        let texto = lineas.join("\n") + "\n";
        if std::env::var("GRABAR").is_ok() || !ruta.exists() {
            std::fs::create_dir_all(ruta.parent().unwrap()).unwrap();
            std::fs::write(&ruta, &texto).unwrap();
            println!("referencia grabada: {} partidas", lineas.len());
            return;
        }
        // Comparación por caso y métrica (tolerancias del contrato 16, 12).
        let referencia: std::collections::BTreeMap<(String, String), Vec<String>> =
            std::fs::read_to_string(&ruta)
                .unwrap()
                .lines()
                .map(|l| {
                    let c: Vec<String> = l.split('|').map(str::to_string).collect();
                    ((c[0].clone(), c[1].clone()), c[2..].to_vec())
                })
                .collect();
        let mut fallas = Vec::new();
        let mut por_caso: std::collections::BTreeMap<String, Vec<(Vec<String>, Vec<String>)>> =
            Default::default();
        for l in &lineas {
            let c: Vec<String> = l.split('|').map(str::to_string).collect();
            let r = referencia
                .get(&(c[0].clone(), c[1].clone()))
                .unwrap_or_else(|| panic!("sin referencia para {} {}", c[0], c[1]));
            por_caso
                .entry(c[0].clone())
                .or_default()
                .push((r.clone(), c[2..].to_vec()));
        }
        let num = |v: &str| v.parse::<f64>().ok();
        for (caso, filas) in &por_caso {
            println!("== {caso}");
            let reparto = |k: usize, cual: bool| {
                let mut m: std::collections::BTreeMap<&str, u32> = Default::default();
                for (r, a) in filas {
                    *m.entry(if cual { a[k].as_str() } else { r[k].as_str() })
                        .or_default() += 1;
                }
                m
            };
            let (antes, ahora) = (reparto(0, false), reparto(0, true));
            println!("   desenlace: antes {antes:?}, ahora {ahora:?}");
            if ahora.len() == 1 && antes.len() > 1 && filas.len() > 1 {
                println!("   ATENCIÓN: ahora todas las semillas terminan igual");
            }
            // Métricas que «más es mejor» (1, 2, 3) y «menos es mejor» (5 a 8).
            for k in [1, 2, 3, 5, 6, 7, 8] {
                let mas_es_mejor = k <= 3;
                let (mut peores, mut mejores) = (0, 0);
                for (r, a) in filas {
                    let (Some(x), Some(y)) = (num(&r[k]), num(&a[k])) else {
                        continue;
                    };
                    let peor = if mas_es_mejor { y < x } else { y > x };
                    let mejor = if mas_es_mejor { y > x } else { y < x };
                    peores += u32::from(peor);
                    mejores += u32::from(mejor);
                }
                println!("   {}: {peores} peores, {mejores} mejores", NOMBRES[k]);
                // Una partida que diverge un pulso sigue otro rumbo: cuenta el
                // balance, no las peores solas.
                if peores > mejores + 2 {
                    fallas.push(format!(
                        "{caso}: {} empeora en {peores} semillas y mejora en {mejores}",
                        NOMBRES[k]
                    ));
                }
            }
            // Pulsos hasta el objetivo: mediana, +10 % como mucho, solo con
            // al menos 5 semillas que lleguen en las dos pasadas.
            let mediana = |cual: bool| {
                let mut v: Vec<f64> = filas
                    .iter()
                    .filter_map(|(r, a)| num(if cual { &a[4] } else { &r[4] }))
                    .collect();
                v.sort_by(f64::total_cmp);
                (v.len() >= 5).then(|| v[v.len() / 2])
            };
            if let (Some(x), Some(y)) = (mediana(false), mediana(true)) {
                println!("   pulsos hasta el objetivo (mediana): antes {x}, ahora {y}");
                if y > x * 1.1 {
                    fallas.push(format!("{caso}: pulsos hasta el objetivo {x} → {y}"));
                }
            }
        }
        assert!(
            fallas.is_empty(),
            "fuera de tolerancia:\n{}",
            fallas.join("\n")
        );
    }

    const ESCENARIOS_PESADOS: [&str; 5] = [
        "Calles, barrio ordenado, sin agua",
        "Calles, barrio viejo, río y mar, puerto",
        "Palacio, barrio ordenado, puerto",
        "Gran puerto, blanco en la aduana",
        "Descampado",
    ];
    /// Mide pulsos y generación por escenario (contrato 16, 4.8). Con
    /// `--features perfil` agrega el informe por etiqueta.
    /// `ESCENARIOS="a;b"|todos`, `PULSOS` (40), `SEMILLA` (7).
    #[test]
    #[ignore]
    fn medicion_pulsos() {
        let (p, _) = partida();
        let pulsos = std::env::var("PULSOS").map_or(40, |v| v.parse().unwrap());
        let semilla = std::env::var("SEMILLA").map_or(7, |v| v.parse().unwrap());
        for forzado in escenarios_elegidos(&ESCENARIOS_PESADOS) {
            desert_tiger_core::perfil::reiniciar();
            let mut tiempos = Vec::new();
            let mut ultimo = std::time::Instant::now();
            // Esperas del grupo: (pulso de inicio, plazo, pulsos que duró).
            let mut esperas: Vec<(u64, u16, u64)> = Vec::new();
            let mut en_curso: Option<(u64, u16, u64)> = None;
            // `PICOS=<ms>`: el detalle por etiqueta de cada pulso más lento.
            let picos: Option<f64> = std::env::var("PICOS").ok().map(|v| v.parse().unwrap());
            let mut antes = desert_tiger_core::perfil::informe();
            let generacion = correr_escenario(&p, forzado, semilla, pulsos, |m| {
                tiempos.push(ultimo.elapsed().as_secs_f64() * 1000.0);
                let ahora = desert_tiger_core::perfil::informe();
                if let Some(umbral) = picos
                    && tiempos.len() > 1
                    && *tiempos.last().unwrap() > umbral
                {
                    let mut partes: Vec<(u128, &str, u64)> = ahora
                        .iter()
                        .map(|l| {
                            let previo = antes.iter().find(|a| a.etiqueta == l.etiqueta);
                            (
                                l.nanos - previo.map_or(0, |a| a.nanos),
                                l.etiqueta,
                                l.veces - previo.map_or(0, |a| a.veces),
                            )
                        })
                        .filter(|(n, _, _)| *n > 500_000)
                        .collect();
                    partes.sort_by(|a, b| b.cmp(a));
                    let detalle: Vec<String> = partes
                        .iter()
                        .map(|(n, e, v)| format!("{e} {:.1}ms×{v}", *n as f64 / 1e6))
                        .collect();
                    println!(
                        "    pico en el pulso {}: {:.1} ms: {}",
                        m.pulso,
                        tiempos.last().unwrap(),
                        detalle.join(", ")
                    );
                }
                antes = ahora;
                match (m.espera_del_grupo(), &mut en_curso) {
                    (Some(_), Some(e)) => e.2 += 1,
                    (Some(plazo), None) => en_curso = Some((m.pulso, plazo, 1)),
                    (None, e) => esperas.extend(e.take()),
                }
                ultimo = std::time::Instant::now();
            });
            esperas.extend(en_curso);
            // El primer intervalo incluye la generación: se mide aparte.
            if let Some(t) = tiempos.first_mut() {
                *t -= generacion.as_secs_f64() * 1000.0;
            }
            let n = tiempos.len().max(1) as f64;
            let media = tiempos.iter().sum::<f64>() / n;
            let maximo = tiempos.iter().copied().fold(0.0, f64::max);
            println!(
                "{}: generación {:.0} ms, {} pulsos, media {:.1} ms, máximo {:.1} ms",
                forzado.nombre,
                generacion.as_secs_f64() * 1000.0,
                tiempos.len(),
                media,
                maximo
            );
            for (inicio, plazo, duro) in &esperas {
                println!("    espera desde el pulso {inicio}: plazo {plazo}, duró {duro}");
            }
            for l in desert_tiger_core::perfil::informe() {
                println!(
                    "    {:<24} {:>10} veces {:>10.1} ms {:>8.2} por pulso",
                    l.etiqueta,
                    l.veces,
                    l.nanos as f64 / 1e6,
                    l.veces as f64 / n
                );
            }
        }
    }
    /// Huellas de referencia del comportamiento (contrato 16, 4.8): la
    /// primera vez graba `tests/datos/huellas-combate.txt`; después compara.
    /// `GRABAR=1` vuelve a grabar.
    #[test]
    #[ignore]
    fn huellas_combate() {
        let (p, _) = partida();
        let ruta = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/datos/huellas-combate.txt");
        let mut lineas = Vec::new();
        for forzado in escenarios_elegidos(&ESCENARIOS_PESADOS) {
            for semilla in [1, 2, 3] {
                let mut huellas = Vec::new();
                correr_escenario(&p, forzado, semilla, 60, |m| {
                    huellas.push(format!("{:016x}", m.huella_pulso()))
                });
                lineas.push(format!(
                    "{}|{semilla}|{}",
                    forzado.nombre,
                    huellas.join(" ")
                ));
            }
        }
        let texto = lineas.join("\n") + "\n";
        if std::env::var("GRABAR").is_ok() || !ruta.exists() {
            std::fs::create_dir_all(ruta.parent().unwrap()).unwrap();
            std::fs::write(&ruta, texto).unwrap();
            return;
        }
        let referencia = std::fs::read_to_string(&ruta).unwrap();
        for (r, l) in referencia.lines().zip(texto.lines()) {
            if r != l {
                let (nombre, resto) = r.split_once('|').unwrap();
                let a: Vec<&str> = resto.split(' ').collect();
                let b: Vec<&str> = l.split_once('|').unwrap().1.split(' ').collect();
                let pulso = a.iter().zip(&b).position(|(x, y)| x != y);
                panic!("{nombre}: la huella difiere desde el pulso {pulso:?}");
            }
        }
        assert_eq!(referencia.lines().count(), texto.lines().count());
    }
    #[test]
    fn tipo_de_escenario_del_contenido_base() {
        use desert_tiger_core::encuentros::{Ambiente, ambientacion, deducir_tipo};
        let (p, _) = partida();
        let claves = p.contenido.claves();
        let actor = |k| claves.actor_por_clave(k).unwrap();
        let lugar = |k| claves.lugar_por_clave(k).unwrap();
        let tipo = |l, mision| {
            let t = deducir_tipo(
                &p.mundo,
                &SituacionMision {
                    lugar: lugar(l),
                    grupo: vec![],
                    mision,
                    hora: desert_tiger_core::encuentros::HORA_DE_LLEGADA,
                },
            );
            (t.terreno, t.asentamiento)
        };
        let copa = claves.objeto_por_clave("copa_dos_mareas").unwrap();
        let palacio = (Terreno::Calles, Asentamiento::Palacio);
        let campamento = (Terreno::Ladera, Asentamiento::Campamento);
        assert_eq!(tipo("nuris", Mision::Matar(actor("miraz"))), palacio);
        assert_eq!(tipo("zarabad", Mision::Matar(actor("zahrim"))), palacio);
        assert_eq!(tipo("nuris", Mision::Robar(copa)), palacio);
        let kazir = Mision::Matar(actor("jefe_bandido_kazir"));
        assert_eq!(tipo("lomas_de_anir", kazir), campamento);
        assert_eq!(
            tipo("lomas_de_anir", Mision::Rescatar(actor("tamin"))),
            campamento
        );
        let gorun = Mision::Matar(actor("ogro_gorun"));
        assert_eq!(
            tipo("costa_ambar", gorun),
            (Terreno::Costa, Asentamiento::Ninguno)
        );
        // El terreno sale solo del lugar: cualquier misión sirve para mirarlo.
        assert_eq!(tipo("marisma_verde", gorun).0, Terreno::Pantano);
        assert_eq!(tipo("vado_de_tamrut", gorun).0, Terreno::Ribera);
        assert!(ambientacion(&p.mundo, lugar("vado_de_tamrut")).contains(&Ambiente::AguasSomeras));
    }
    #[test]
    fn el_mismo_lugar_se_ve_igual_en_toda_la_partida() {
        // El azar de la partida avanza entre ataque y ataque; el terreno no
        // depende de él, solo de la semilla de la partida y del lugar.
        let terreno = |sorteos: usize| {
            let (mut p, _) = partida_con_semilla(42);
            for _ in 0..sorteos {
                p.azar
                    .elegir_indice(NonZeroUsize::new(1000).unwrap())
                    .unwrap();
            }
            let destino = p
                .contenido
                .claves()
                .lugar_por_clave("lomas_de_anir")
                .unwrap();
            p.mundo
                .aplicar_lote(LoteOperaciones::uno(OperacionMundo::Trasladar {
                    actor: p.mundo.actor_jugador(),
                    destino,
                }))
                .unwrap();
            let tamin = p.contenido.claves().actor_por_clave("tamin").unwrap();
            let situacion = SituacionMision {
                lugar: destino,
                grupo: vec![p.mundo.actor_jugador()],
                mision: Mision::Rescatar(tamin),
                hora: desert_tiger_core::encuentros::HORA_DE_LLEGADA,
            };
            let clave = p.contenido.claves().clave_lugar(destino).unwrap();
            let e = Encuentro::generar(
                &p.mundo,
                &p.contenido.clases().nucleo,
                &situacion,
                mezclar(p.semilla, huella(clave)),
                &mut AzarChaCha(ChaCha12Rng::seed_from_u64(sorteos as u64)),
            )
            .unwrap();
            (0..e.altura)
                .flat_map(|z| (0..e.alto).flat_map(move |y| (0..e.ancho).map(move |x| (x, y, z))))
                .map(|(x, y, z)| e.terreno(desert_tiger_core::encuentros::Posicion { x, y, z }))
                .collect::<Vec<_>>()
        };
        assert_eq!(terreno(0), terreno(7));
    }
    /// Herramienta de análisis: juega el ataque a Kazir con varias semillas y
    /// escribe el registro de desarrollo de cada combate.
    ///
    /// `DT_REGISTROS=<carpeta> DT_SEMILLAS=<n> cargo test -p desert-tiger-app
    /// --lib registrar_combates_contra_kazir -- --ignored --nocapture`
    /// Partida en las lomas de Anir, con el ataque a Kazir ya comenzado.
    fn atacar_a_kazir(semilla: u64) -> Partida {
        let (mut p, _) = partida_con_semilla(semilla);
        let destino = p
            .contenido
            .claves()
            .lugar_por_clave("lomas_de_anir")
            .unwrap();
        p.mundo
            .aplicar_lote(LoteOperaciones::uno(OperacionMundo::Trasladar {
                actor: p.mundo.actor_jugador(),
                destino,
            }))
            .unwrap();
        p.mundo_visible =
            proyectar_mundo(&p.mundo, &p.mapa, &p.contenido, &p.vision, None).unwrap();
        p.vista = VistaSesion::Disponible(p.mundo_visible.clone());
        let jefe = p
            .contenido
            .claves()
            .actor_por_clave("jefe_bandido_kazir")
            .unwrap();
        comenzar(&mut p, IntencionFrontend::ComenzarAtaque { objetivo: jefe }).unwrap();
        p
    }
    #[test]
    fn la_gente_tigre_tiene_su_propia_voz() {
        let mut p = atacar_a_kazir(3);
        // Kazir espera del otro lado del barranco: hay que verlo primero.
        let ve_a_kazir = |p: &Partida| {
            matches!(p.vista(), VistaSesion::Encuentro(v)
                if v.fichas.iter().any(|f| f.nombre.contains("Kazir")))
        };
        for _ in 0..400 {
            if ve_a_kazir(&p) {
                break;
            }
            if matches!(p.vista(), VistaSesion::Encuentro(v) if v.decision.is_some()) {
                elegir(&mut p, None);
                continue;
            }
            avanzar(&mut p);
        }
        let VistaSesion::Encuentro(v) = p.vista() else {
            panic!()
        };
        let voces: Vec<_> = v
            .fichas
            .iter()
            .map(|f| (f.nombre.as_str(), f.voz))
            .collect();
        assert!(
            voces
                .iter()
                .any(|(n, voz)| n.contains("Kazir") && *voz == VozFicha::Tigre),
            "{voces:?}"
        );
        assert!(
            voces.iter().any(|(_, voz)| *voz == VozFicha::Humana),
            "{voces:?}"
        );
    }
    #[test]
    fn la_sangre_vuela_en_el_impacto_y_queda_en_el_piso() {
        use crate::encuentro::ClaseEfecto;
        let mut p = atacar_a_kazir(1);
        let (mut heridas, mut manchas) = (0, 0);
        for _ in 0..800 {
            let VistaSesion::Encuentro(v) = p.vista() else {
                panic!()
            };
            // Lo que cae queda: las manchas nunca se borran. La sangre de un
            // pulso aparece en la vista siguiente, también en la final.
            assert!(v.manchas.len() >= manchas);
            manchas = v.manchas.len();
            if v.finalizado
                || v.decision
                    .as_ref()
                    .is_some_and(|d| d.opciones.iter().any(|o| o == "Reintentar"))
            {
                break;
            }
            for e in &v.efectos {
                if let ClaseEfecto::Herida {
                    en, sangre, herido, ..
                } = e.clase
                {
                    // La frase nombra al herido: así se sabe quién es su letra.
                    let nombre = &v.fichas.iter().find(|f| f.id == herido).unwrap().nombre;
                    assert!(e.frase.texto.contains(nombre.as_str()), "{e:?}");
                    // La sangre cae donde estaba el herido o al lado.
                    assert!(en.0.abs_diff(sangre.0) <= 1 && en.1.abs_diff(sangre.1) <= 1);
                    // Se ve en el impacto, con el herido todavía ahí.
                    assert!(
                        v.fichas
                            .iter()
                            .any(|f| (f.x, f.y, f.z) == en && f.impacto == Some(true)),
                        "{e:?}"
                    );
                    heridas += 1;
                }
            }
            if avanzar_o_abandonar(&mut p) {
                continue;
            }
            avanzar(&mut p);
        }
        assert!(heridas > 0, "nadie salió herido");
        assert!(
            manchas >= heridas,
            "{manchas} manchas para {heridas} heridas"
        );
    }
    #[test]
    #[ignore = "herramienta: escribe registros de combate"]
    fn registrar_combates_contra_kazir() {
        let carpeta = std::env::var("DT_REGISTROS")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|_| std::env::temp_dir().join("dt-registros-combate"));
        let semillas: u64 = std::env::var("DT_SEMILLAS")
            .ok()
            .and_then(|n| n.parse().ok())
            .unwrap_or(6);
        std::fs::create_dir_all(&carpeta).unwrap();
        for semilla in 0..semillas {
            let mut p = atacar_a_kazir(semilla);
            let mut texto = String::new();
            for _ in 0..800 {
                if let Some((_, t)) = p.tomar_registro_encuentro() {
                    texto.push_str(&t);
                }
                let VistaSesion::Encuentro(v) = p.vista() else {
                    panic!()
                };
                if v.finalizado {
                    break;
                }
                if let Some(d) = &v.decision {
                    if d.opciones.iter().any(|o| o == "Reintentar") {
                        texto.push_str(&format!("\nBLOQUEO: {}\n", d.texto));
                        break;
                    }
                    texto.push_str(&format!("\nDECISIÓN (pulso {}): {}\n", v.ronda, d.texto));
                }
                if avanzar_o_abandonar(&mut p) {
                    continue;
                }
                avanzar(&mut p);
            }
            let archivo = carpeta.join(format!("kazir-semilla-{semilla}.log"));
            std::fs::write(&archivo, texto).unwrap();
            println!("{}", archivo.display());
        }
    }
    #[test]
    fn encuadre_atacar_a_kazir_encuadra_sin_fichas_ocultas() {
        use crate::encuentro::{ImportanciaEncuadre, TipoEncuadre};
        let (mut p, _) = partida();
        let destino = p
            .contenido
            .claves()
            .lugar_por_clave("lomas_de_anir")
            .unwrap();
        p.mundo
            .aplicar_lote(LoteOperaciones::uno(OperacionMundo::Trasladar {
                actor: p.mundo.actor_jugador(),
                destino,
            }))
            .unwrap();
        p.mundo_visible =
            proyectar_mundo(&p.mundo, &p.mapa, &p.contenido, &p.vision, None).unwrap();
        p.vista = VistaSesion::Disponible(p.mundo_visible.clone());
        let jefe = p
            .contenido
            .claves()
            .actor_por_clave("jefe_bandido_kazir")
            .unwrap();
        comenzar(&mut p, IntencionFrontend::ComenzarAtaque { objetivo: jefe }).unwrap();
        let mut tipos = vec![];
        let mut con_comportamientos = false;
        let mut situaciones = 0;
        for _ in 0..800 {
            let VistaSesion::Encuentro(v) = p.vista() else {
                panic!()
            };
            if let Some(e) = &v.encuadre {
                assert!(!e.texto().is_empty());
                // El foco solo nombra fichas que el grupo ve.
                assert!(
                    e.foco.iter().all(|id| v.fichas.iter().any(|f| f.id == *id)),
                    "{e:?}"
                );
                if e.tipo == TipoEncuadre::Situacion {
                    situaciones += 1;
                }
                tipos.push((e.tipo, e.importancia));
            }
            con_comportamientos |= !v.comportamientos.is_empty();
            if v.finalizado {
                break;
            }
            if avanzar_o_abandonar(&mut p) {
                continue;
            }
            avanzar(&mut p);
        }
        assert!(matches!(p.vista(), VistaSesion::Encuentro(v) if v.finalizado));
        assert_eq!(situaciones, 1, "{tipos:?}");
        assert!(con_comportamientos);
        assert!(
            tipos
                .iter()
                .any(|(t, _)| *t == TipoEncuadre::Comportamiento),
            "{tipos:?}"
        );
        assert!(
            tipos.iter().any(|(_, i)| *i == ImportanciaEncuadre::Remate),
            "{tipos:?}"
        );
        cierre(&mut p);
        assert!(p.ataque.is_none());
    }
    #[test]
    fn ciclo3_bandidos_campamento_abierto_termina_y_no_libera_cautivo() {
        let (mut p, _) = partida();
        let destino = p
            .contenido
            .claves()
            .lugar_por_clave("lomas_de_anir")
            .unwrap();
        p.mundo
            .aplicar_lote(LoteOperaciones::uno(OperacionMundo::Trasladar {
                actor: p.mundo.actor_jugador(),
                destino,
            }))
            .unwrap();
        p.mundo_visible =
            proyectar_mundo(&p.mundo, &p.mapa, &p.contenido, &p.vision, None).unwrap();
        p.vista = VistaSesion::Disponible(p.mundo_visible.clone());
        let jefe = p
            .contenido
            .claves()
            .actor_por_clave("jefe_bandido_kazir")
            .unwrap();
        let preso = p.contenido.claves().actor_por_clave("tamin").unwrap();
        comenzar(&mut p, IntencionFrontend::ComenzarAtaque { objetivo: jefe }).unwrap();
        let VistaSesion::Encuentro(inicial) = p.vista() else {
            panic!()
        };
        // Del otro lado del barranco no se ve: el campamento empieza
        // desconocido.
        assert!(inicial.celdas.contains(&TerrenoEncuentro::Desconocido));
        assert!(inicial.texto.contains("campamento"));
        let motor = &p.ataque.as_ref().unwrap().motor;
        assert_eq!(motor.tipo.asentamiento, Asentamiento::Campamento);
        // Kazir y Nazur siempre; Hazek y Sufan, sirvientes, a veces.
        assert!((2..=4).contains(&motor.fichas.iter().filter(|f| !f.aliado).count()));
        assert!(motor.fichas.iter().all(|f| f.actor() != Some(preso)));
        let antes = motor.fichas.clone();
        avanzar(&mut p);
        let despues = &p.ataque.as_ref().unwrap().motor.fichas;
        // El grupo avanza; los defensores esperan en guardia hasta verlo venir.
        assert!(
            antes
                .iter()
                .zip(despues)
                .any(|(a, b)| a.aliado && a.posicion != b.posicion)
        );
        for _ in 0..800 {
            if matches!(p.vista(),VistaSesion::Encuentro(v) if v.finalizado) {
                break;
            }
            if avanzar_o_abandonar(&mut p) {
                continue;
            }
            avanzar(&mut p);
        }
        assert!(matches!(p.vista(),VistaSesion::Encuentro(v) if v.finalizado));
        cierre(&mut p);
        assert!(cautivo(&p.mundo, preso));
        assert!(
            !p.mundo
                .actor(preso)
                .unwrap()
                .caracteristicas()
                .any(|c| c.como_str() == "muerto")
        );
    }
    fn copiar(a: &std::path::Path, b: &std::path::Path) {
        std::fs::create_dir_all(b).unwrap();
        for e in std::fs::read_dir(a).unwrap() {
            let e = e.unwrap();
            let destino = b.join(e.file_name());
            if e.path().is_dir() {
                copiar(&e.path(), &destino);
            } else {
                std::fs::copy(e.path(), destino).unwrap();
            }
        }
    }
    fn copiar_con_gorun(tmp: &std::path::Path) {
        let raiz = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../content");
        copiar(&raiz.join("base"), tmp);
        copiar(
            &raiz.join("demos/gorun/events/encuentros"),
            &tmp.join("events/encuentros"),
        );
        let contacto = tmp.join("events/encuentros/gorun_contacto.ron");
        let fuente = std::fs::read_to_string(&contacto).unwrap();
        let adaptada = fuente
            .replace(
                "encuentro:referencia('brecha_norte')",
                "{x = 10, y = 3, z = 1}",
            )
            .replace(
                "encuentro:referencia('brecha_sur')",
                "{x = 20, y = 8, z = 1}",
            );
        assert_ne!(fuente, adaptada);
        std::fs::write(&contacto, adaptada).unwrap();
    }
    /// Casillas de la costa de Gorun, buscadas en el mapa que se genera: una
    /// roca, agua honda, arena libre, la altura de los pies en la arena y el
    /// lugar donde empieza el ogro.
    type Casilla = (u16, u16);
    struct CostaDeGorun {
        roca: Casilla,
        agua: Casilla,
        libre: Casilla,
        pie: u16,
        inicio: u16,
    }
    fn costa_de_gorun() -> CostaDeGorun {
        use desert_tiger_core::encuentros::Posicion;
        let (mut p, _) = partida();
        let ogro = preparar_ogro(&mut p);
        comenzar(&mut p, IntencionFrontend::ComenzarAtaque { objetivo: ogro }).unwrap();
        let m = &p.ataque.as_ref().unwrap().motor;
        let en = |x, y, z| m.terreno(Posicion { x, y, z });
        let casillas: Vec<(u16, u16)> = (0..m.alto)
            .flat_map(|y| (0..m.ancho).map(move |x| (x, y)))
            .collect();
        let buscar =
            |f: &dyn Fn(u16, u16) -> bool| *casillas.iter().find(|&&(x, y)| f(x, y)).unwrap();
        let ogro_en = m
            .fichas
            .iter()
            .find(|f| f.actor() == Some(ogro))
            .unwrap()
            .posicion;
        // Los pies del ogro están sobre la arena.
        let pie = ogro_en.z;
        let roca = buscar(&|x, y| en(x, y, pie) == Some(Celda::Muro));
        let agua = buscar(&|x, y| {
            (0..m.altura)
                .filter(|&z| matches!(en(x, y, z), Some(Celda::Agua(_))))
                .count()
                >= 2
        });
        let libre = buscar(&|x, y| {
            en(x, y, pie - 1) == Some(Celda::Suelo)
                && en(x, y, pie) == Some(Celda::Aire)
                && en(x, y, pie + 1) == Some(Celda::Aire)
                && !m
                    .fichas
                    .iter()
                    .any(|f| (f.posicion.x, f.posicion.y) == (x, y))
        });
        CostaDeGorun {
            roca,
            agua,
            libre,
            pie,
            inicio: ogro_en.x,
        }
    }
    #[test]
    fn eventos_locales_3d_efectos_mixtos_atomicos_y_reubicacion() {
        let CostaDeGorun {
            roca,
            agua,
            libre,
            pie,
            inicio,
        } = costa_de_gorun();
        for (valido, (x, y)) in [(false, agua), (true, libre)] {
            let (mut p, _) = partida();
            let ogro = preparar_ogro(&mut p);
            let tmp = std::env::temp_dir()
                .join(format!("dt-ciclo2-mixto-{}-{valido}", std::process::id()));
            copiar_con_gorun(&tmp);
            let fuente = format!(
                r##"(
                clave:"prueba_mixta",prioridad:10000,puntos:["encuentro.antes_vineta"],
                filtros:(objetivo:Some(Actor("ogro_gorun"))),condicion:"return true",inicio:"cambiar",
                pasos:[Efectos(clave:"cambiar",salidas:["fin"],resolver:r#"return {{
                    operaciones={{op.anadir_caracteristica('samir','herido')}},
                    encuentro={{op_encuentro.despejar({rx},{ry},{pie},2),op_encuentro.reubicar('ogro_gorun',{x},{y},{pie})}},
                    siguiente='fin'}}"#),Fin(clave:"fin",control:Continuar)]
            )"##,
                rx = roca.0,
                ry = roca.1,
            );
            std::fs::write(tmp.join("events/prueba_mixta.ron"), fuente).unwrap();
            p.contenido = crate::cargar_contenido(&tmp).unwrap();
            std::fs::remove_dir_all(tmp).unwrap();
            comenzar(&mut p, IntencionFrontend::ComenzarAtaque { objetivo: ogro }).unwrap();
            let samir = p.contenido.claves().actor_por_clave("samir").unwrap();
            let herido = p
                .mundo
                .actor(samir)
                .unwrap()
                .caracteristicas()
                .any(|c| c.como_str() == "herido");
            assert_eq!(herido, valido);
            let local = &p.eventos.encuentro.as_ref().unwrap().0;
            assert_eq!(
                local.terreno(desert_tiger_core::encuentros::Posicion {
                    z: pie,
                    x: roca.0,
                    y: roca.1
                }),
                Some(if valido { Celda::Aire } else { Celda::Muro })
            );
            let ficha = local
                .fichas
                .iter()
                .find(|f| f.actor() == Some(ogro))
                .unwrap();
            assert_eq!(ficha.posicion.x, if valido { libre.0 } else { inicio });
            if valido {
                assert!(matches!(p.vista(), VistaSesion::PresentandoEvento(_)));
            } else {
                assert!(matches!(p.vista(), VistaSesion::Fatal(_)));
            }
        }
    }
    /// Copia el contenido base a una carpeta temporal nueva.
    fn copiar_contenido_base(nombre: &str) -> std::path::PathBuf {
        fn copiar(desde: &std::path::Path, hasta: &std::path::Path) {
            std::fs::create_dir_all(hasta).unwrap();
            for entrada in std::fs::read_dir(desde).unwrap() {
                let entrada = entrada.unwrap();
                let destino = hasta.join(entrada.file_name());
                if entrada.file_type().unwrap().is_dir() {
                    copiar(&entrada.path(), &destino);
                } else {
                    std::fs::copy(entrada.path(), destino).unwrap();
                }
            }
        }
        let raiz = std::env::temp_dir().join(format!("dt-{nombre}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&raiz);
        copiar(&contenido_base(), &raiz);
        raiz
    }
    #[test]
    fn un_actor_y_un_tesoro_nuevos_se_atacan_y_roban_sin_tocar_codigo() {
        // Contrato 15, 8.4 (principio 5 del diseño): solo contenido.
        let raiz = copiar_contenido_base("actor-y-tesoro-nuevos");
        std::fs::write(
            raiz.join("actors/visir_prueba.ron"),
            r#"(
    clave: "visir_prueba",
    nombre: "Visir de prueba",
    biografia: "Un visir que solo existe en esta prueba.",
    ubicacion_inicial: EnLugar("nuris"),
    caracteristicas: [],
    relaciones: [],
    retrato: None,
    politica: Ninguna,
)"#,
        )
        .unwrap();
        std::fs::write(
            raiz.join("actors/escolta_prueba.ron"),
            r#"(
    clave: "escolta_prueba",
    nombre: "Escolta de prueba",
    biografia: "Cuida al visir de prueba.",
    ubicacion_inicial: EnLugar("nuris"),
    caracteristicas: ["guerrero"],
    relaciones: [
        (tipo: GuardiaDe, destino: Actor("visir_prueba")),
    ],
    retrato: None,
    politica: Ninguna,
)"#,
        )
        .unwrap();
        std::fs::write(
            raiz.join("objects/anillo_prueba.ron"),
            r#"(
    clave: "anillo_prueba",
    nombre: "Anillo de prueba",
    descripcion: "Un anillo que solo existe en esta prueba.",
    caracteristicas: ["tesoro"],
    relaciones: [
        (tipo: GuardadoEn, destino: Lugar("nuris")),
    ],
)"#,
        )
        .unwrap();
        let mundo = std::fs::read_to_string(raiz.join("world.ron")).unwrap();
        let mundo = mundo
            .replacen(
                r#"objetos: ["copa_dos_mareas","#,
                r#"objetos: ["copa_dos_mareas", "anillo_prueba","#,
                1,
            )
            .replacen(
                r#""bandido_hazek","#,
                r#""bandido_hazek", "visir_prueba", "escolta_prueba","#,
                1,
            );
        std::fs::write(raiz.join("world.ron"), mundo).unwrap();
        let (mut p, _) = partida_desde(&raiz, 42);
        let _ = std::fs::remove_dir_all(&raiz);
        let claves = p.contenido.claves();
        let (visir, escolta) = (
            claves.actor_por_clave("visir_prueba").unwrap(),
            claves.actor_por_clave("escolta_prueba").unwrap(),
        );
        let anillo = claves.objeto_por_clave("anillo_prueba").unwrap();
        let nuris = claves.lugar_por_clave("nuris").unwrap();
        if p.mundo.ubicacion_grupo() != nuris {
            p.mundo
                .aplicar_lote(LoteOperaciones::uno(OperacionMundo::Trasladar {
                    actor: p.mundo.actor_jugador(),
                    destino: nuris,
                }))
                .unwrap();
        }
        assert!(
            objetivos(&p.mundo, &p.contenido)
                .iter()
                .any(|o| o.actor == visir)
        );
        assert!(
            objetivos_objeto(&p.mundo, &p.contenido)
                .iter()
                .any(|o| o.objeto == anillo)
        );
        // Atacarlo arma el escenario con su escolta, deducida de la relación.
        p.mundo_visible =
            proyectar_mundo(&p.mundo, &p.mapa, &p.contenido, &p.vision, None).unwrap();
        p.vista = VistaSesion::Disponible(p.mundo_visible.clone());
        comenzar(
            &mut p,
            IntencionFrontend::ComenzarAtaque { objetivo: visir },
        )
        .unwrap();
        let motor = &p.ataque.as_ref().expect("ataque").motor;
        for actor in [visir, escolta] {
            assert!(
                motor
                    .fichas
                    .iter()
                    .any(|f| f.actor() == Some(actor) && !f.aliado)
            );
        }
    }
    #[test]
    fn las_misiones_del_contenido_base_salen_del_mundo() {
        // Contrato 15, 8.4: sin listas escritas a mano.
        let (mut p, _) = partida();
        let contenido = p.contenido.clone();
        let claves = contenido.claves();
        let ir = |p: &mut Partida, lugar: &str| {
            let destino = claves.lugar_por_clave(lugar).unwrap();
            if p.mundo.ubicacion_grupo() == destino {
                return;
            }
            p.mundo
                .aplicar_lote(LoteOperaciones::uno(OperacionMundo::Trasladar {
                    actor: p.mundo.actor_jugador(),
                    destino,
                }))
                .unwrap();
        };
        let actor = |k| claves.actor_por_clave(k).unwrap();
        for (lugar, blancos) in [
            ("nuris", &["miraz"][..]),
            ("zarabad", &["zahrim"]),
            ("lomas_de_anir", &["jefe_bandido_kazir"]),
            ("costa_ambar", &["ogro_gorun"]),
        ] {
            ir(&mut p, lugar);
            let atacables: Vec<IdActor> = objetivos(&p.mundo, &p.contenido)
                .iter()
                .map(|o| o.actor)
                .collect();
            for b in blancos {
                assert!(atacables.contains(&actor(b)), "{lugar}: {b}");
            }
        }
        ir(&mut p, "lomas_de_anir");
        assert!(
            objetivos_rescate(&p.mundo, &p.contenido)
                .iter()
                .any(|o| o.actor == actor("tamin"))
        );
        ir(&mut p, "nuris");
        let copa = claves.objeto_por_clave("copa_dos_mareas").unwrap();
        assert!(
            objetivos_objeto(&p.mundo, &p.contenido)
                .iter()
                .any(|o| o.objeto == copa)
        );
    }
    #[test]
    fn objetivos_de_prueba_ogro_banda_y_cautivo() {
        let (mut p, _) = partida();
        // Los defensores salen de las relaciones: Gorun está solo y Kazir
        // tiene a Nazur de guardia y a dos sirvientes guerreros, que pueden
        // no estar.
        for (lugar, clave, defensores) in [
            ("costa_ambar", "ogro_gorun", 0..=0),
            ("lomas_de_anir", "jefe_bandido_kazir", 1..=3),
        ] {
            let destino = p.contenido.claves().lugar_por_clave(lugar).unwrap();
            p.mundo
                .aplicar_lote(LoteOperaciones::uno(OperacionMundo::Trasladar {
                    actor: p.mundo.actor_jugador(),
                    destino,
                }))
                .unwrap();
            let objetivo = p.contenido.claves().actor_por_clave(clave).unwrap();
            assert!(
                objetivos(&p.mundo, &p.contenido)
                    .iter()
                    .any(|o| o.actor == objetivo)
            );
            let situacion = SituacionMision {
                lugar: destino,
                grupo: vec![p.mundo.actor_jugador()],
                mision: Mision::Matar(objetivo),
                hora: desert_tiger_core::encuentros::HORA_DE_LLEGADA,
            };
            let e = Encuentro::generar(
                &p.mundo,
                &p.contenido.clases().nucleo,
                &situacion,
                0,
                &mut AzarChaCha(ChaCha12Rng::seed_from_u64(0)),
            )
            .unwrap();
            let guardias = e.fichas.iter().filter(|f| !f.aliado).count();
            assert!(defensores.contains(&(guardias - 1)), "{clave}: {guardias}");
        }
        let preso = p.contenido.claves().actor_por_clave("tamin").unwrap();
        assert!(cautivo(&p.mundo, preso));
        assert!(
            !objetivos(&p.mundo, &p.contenido)
                .iter()
                .any(|o| o.actor == preso)
        );
    }
    /// La viñeta antes del combate (contrato 21, §13, 7): el relato, el
    /// globo y, al confirmar, el tablero; retirarse vuelve al mapa con un
    /// día más.
    #[test]
    fn la_vineta_lleva_al_tablero_o_retirarse_pasa_un_dia() {
        use crate::{AccionPreparacion as A, MomentoPreparacion as M};
        let hasta_el_globo = |p: &mut Partida, v: VistaSesion| {
            let mut v = v;
            let mut hablaron = false;
            loop {
                let VistaSesion::Preparacion(x) = &v else {
                    panic!("sin globo: {v:?}")
                };
                let accion = match &x.momento {
                    M::Globo { partes, texto, .. } => {
                        assert_eq!(partes[0].nombre, "Cómo");
                        assert!(!texto.is_empty());
                        assert!(hablaron, "el relato va antes del globo");
                        return v;
                    }
                    M::Dice { .. } => {
                        hablaron = true;
                        A::Avanzar
                    }
                    M::Pregunta { .. } => A::Responder(false),
                    _ => A::Avanzar,
                };
                v = p
                    .procesar(IntencionFrontend::Preparar {
                        id: x.id,
                        paso: x.paso,
                        accion,
                    })
                    .unwrap();
            }
        };
        let enviar = |p: &mut Partida, v: &VistaSesion, accion| {
            let VistaSesion::Preparacion(x) = v else {
                panic!("sin viñeta")
            };
            p.procesar(IntencionFrontend::Preparar {
                id: x.id,
                paso: x.paso,
                accion,
            })
            .unwrap()
        };
        // Confirmar el globo: lo dice el jugador, el montaje y el tablero.
        let (mut p, objetivo) = partida();
        let v = p
            .procesar(IntencionFrontend::ComenzarAtaque { objetivo })
            .unwrap();
        let v = hasta_el_globo(&mut p, v);
        let v = enviar(&mut p, &v, A::Avanzar);
        assert!(matches!(&v, VistaSesion::Preparacion(x) if matches!(x.momento, M::Dice { .. })));
        let v = enviar(&mut p, &v, A::Avanzar);
        assert!(
            matches!(&v, VistaSesion::Preparacion(x) if matches!(x.momento, M::Montaje { .. }))
        );
        let v = enviar(&mut p, &v, A::Avanzar);
        assert!(
            matches!(
                v,
                VistaSesion::Encuentro(_) | VistaSesion::PresentandoEvento(_)
            ),
            "{v:?}"
        );
        // Retirarse: se confirma, se cancela el ataque y pasa un día.
        let (mut p, objetivo) = partida();
        let antes = p.mundo.fecha();
        let v = p
            .procesar(IntencionFrontend::ComenzarAtaque { objetivo })
            .unwrap();
        let v = hasta_el_globo(&mut p, v);
        // A la izquierda de «directo» está «retirarse».
        let v = enviar(
            &mut p,
            &v,
            A::Mover {
                parte: 0,
                opcion: -1,
            },
        );
        let v = enviar(&mut p, &v, A::Avanzar);
        assert!(
            matches!(&v, VistaSesion::Preparacion(x) if matches!(x.momento, M::Pregunta { .. }))
        );
        // Con «no», vuelve al globo.
        let v = enviar(&mut p, &v, A::Responder(false));
        assert!(matches!(&v, VistaSesion::Preparacion(x) if matches!(x.momento, M::Globo { .. })));
        let v = enviar(&mut p, &v, A::Avanzar);
        enviar(&mut p, &v, A::Responder(true));
        assert!(p.ataque.is_none());
        assert_eq!(
            p.mundo.fecha(),
            antes
                .sumar(desert_tiger_core::Duracion::desde_dias(1))
                .unwrap()
        );
    }
    #[test]
    fn ataque_sesion_retirada_tokens_y_tiempo_una_vez() {
        let (mut p, objetivo) = partida();
        let antes = p.resto;
        let v = comenzar(&mut p, IntencionFrontend::ComenzarAtaque { objetivo }).unwrap();
        let VistaSesion::Encuentro(v) = v else {
            panic!("{v:?}")
        };
        // Al entrar se ve al grupo y, si anda cerca, a la gente de la calle.
        assert!(v.fichas.iter().all(|f| f.aliado || f.gente));
        assert!(v.celdas.contains(&TerrenoEncuentro::Desconocido));
        let viejo = IntencionFrontend::AvanzarEncuentro {
            id: v.id,
            paso: v.paso,
        };
        p.procesar(viejo).unwrap();
        let estado = p.ataque.as_ref().unwrap().motor.clone();
        assert!(p.procesar(viejo).is_err());
        assert_eq!(p.ataque.as_ref().unwrap().motor, estado);
        ordenar_retirada(&mut p);
        for _ in 0..200 {
            if matches!(p.vista(),VistaSesion::Encuentro(v) if v.finalizado) {
                break;
            }
            avanzar(&mut p);
        }
        assert_eq!(
            p.ataque.as_ref().unwrap().motor.desenlace,
            Some(Desenlace::Retirada)
        );
        let VistaSesion::Encuentro(v) = p.vista() else {
            panic!()
        };
        let duplicado = IntencionFrontend::CerrarEncuentro {
            id: v.id,
            paso: v.paso,
        };
        cierre(&mut p);
        assert_ne!(antes, p.resto);
        let tiempo = p.resto;
        assert!(p.ataque.is_none());
        assert!(p.procesar(duplicado).is_err());
        assert_eq!(tiempo, p.resto);
    }
    #[test]
    fn ataque_sesion_episodio_completo_avanza_y_termina() {
        // El combate se juega de verdad: ganar o perder depende del azar y
        // del balance, que va a seguir cambiando. Lo que se exige es que
        // avance sin trabarse, termine y el cierre devuelva la partida.
        let autores = |p: &Partida| {
            let por = |t| matches!(t, TipoRelacion::HeridoPor | TipoRelacion::MatadoPor);
            let relaciones = p.mundo.relaciones();
            relaciones.iter().filter(|r| por(r.tipo())).count()
        };
        let (mut p, objetivo) = partida();
        let antes = autores(&p);
        comenzar(&mut p, IntencionFrontend::ComenzarAtaque { objetivo }).unwrap();
        for _ in 0..800 {
            if matches!(p.vista(),VistaSesion::Encuentro(v) if v.finalizado) {
                break;
            }
            if avanzar_o_abandonar(&mut p) {
                continue;
            }
            avanzar(&mut p);
        }
        assert!(matches!(p.vista(),VistaSesion::Encuentro(v) if v.finalizado));
        assert!(p.ataque.as_ref().unwrap().motor.desenlace.is_some());
        // Si cayó alguien con nombre, queda en el mundo quién fue.
        assert!(autores(&p) > antes);
        cierre(&mut p);
        assert!(!matches!(p.vista(), VistaSesion::Encuentro(_)));
    }
    #[test]
    fn ataque_sesion_captura_persistente_y_rechazo_viaje() {
        let (mut p, objetivo) = partida();
        comenzar(&mut p, IntencionFrontend::ComenzarAtaque { objetivo }).unwrap();
        // Preparamos la frontera de derrota para verificar la integración, no la probabilidad del combate.
        for f in &mut p.ataque.as_mut().unwrap().motor.fichas {
            if f.aliado {
                f.golpes = 2;
            }
        }
        avanzar(&mut p);
        assert!(cautivo(&p.mundo, p.mundo.actor_jugador()));
        if !matches!(p.vista(),VistaSesion::Encuentro(v) if v.finalizado) {
            avanzar(&mut p);
        }
        cierre(&mut p);
        assert!(objetivos(&p.mundo, &p.contenido).is_empty());
        assert!(
            p.procesar(IntencionFrontend::ComenzarViaje {
                destino: p.mundo.ubicacion_grupo()
            })
            .is_err()
        );
    }
    #[test]
    fn ataque_sesion_el_descanso_no_revive_ni_libera() {
        let (mut p, captor) = partida();
        let actor = p.mundo.actor_jugador();
        let companero = p.mundo.grupo().integrantes()[0];
        p.mundo
            .aplicar_lote(
                LoteOperaciones::nuevo(vec![
                    OperacionMundo::AnadirCaracteristicaActor {
                        actor: companero,
                        caracteristica: Caracteristica::nueva("muerto".into()).unwrap(),
                    },
                    OperacionMundo::RegistrarCautiverio { actor, captor },
                ])
                .unwrap(),
            )
            .unwrap();
        p.vista = VistaSesion::Disponible(
            proyectar_mundo(&p.mundo, &p.mapa, &p.contenido, &p.vision, None).unwrap(),
        );
        assert!(
            p.procesar(IntencionFrontend::ComenzarViaje {
                destino: p.mundo.ubicacion_grupo()
            })
            .is_err()
        );
        let VistaSesion::Acampando(v) = p.procesar(IntencionFrontend::ComenzarCampamento).unwrap()
        else {
            panic!()
        };
        p.procesar(IntencionFrontend::AbandonarCampamento { campamento: v.id })
            .unwrap();
        for _ in 0..100 {
            match p.vista() {
                VistaSesion::Disponible(_) => break,
                VistaSesion::ProcesandoCierre { token } => {
                    p.procesar(IntencionFrontend::ContinuarCierre { token })
                        .unwrap();
                }
                VistaSesion::PresentandoEvento(v) => {
                    p.procesar(IntencionFrontend::ContinuarEvento { presentacion: v.id })
                        .unwrap();
                }
                otra => panic!("descanso inesperado: {otra:?}"),
            }
        }
        assert!(cautivo(&p.mundo, actor));
        assert!(
            p.mundo
                .actor(companero)
                .unwrap()
                .caracteristicas()
                .any(|c| c.como_str() == "muerto")
        );
    }
    /// El preso deja pasar el tiempo hasta que algo cambia: nadie queda trabado
    /// en la celda.
    #[test]
    fn ataque_sesion_la_prision_siempre_termina() {
        let (mut p, captor) = partida();
        let actor = p.mundo.actor_jugador();
        let desde = p.mundo.fecha();
        p.mundo
            .aplicar_lote(LoteOperaciones::uno(OperacionMundo::RegistrarCautiverio {
                actor,
                captor,
            }))
            .unwrap();
        p.vista = VistaSesion::Disponible(
            proyectar_mundo(&p.mundo, &p.mapa, &p.contenido, &p.vision, None).unwrap(),
        );
        let VistaSesion::Acampando(v) = p.procesar(IntencionFrontend::ComenzarCampamento).unwrap()
        else {
            panic!()
        };
        assert!(v.puede_esperar_ordenes);
        p.procesar(IntencionFrontend::EsperarOrdenes { campamento: v.id })
            .unwrap();
        let mut escenas = 0;
        for _ in 0..5000 {
            match p.vista() {
                VistaSesion::Disponible(_) => break,
                VistaSesion::EsperandoOrdenes(v) => {
                    p.procesar(IntencionFrontend::AvanzarEspera {
                        espera: v.id,
                        intervalo: v.intervalo,
                    })
                    .unwrap();
                }
                VistaSesion::ProcesandoCierre { token } => {
                    p.procesar(IntencionFrontend::ContinuarCierre { token })
                        .unwrap();
                }
                VistaSesion::PresentandoEvento(v) => {
                    escenas += 1;
                    p.procesar(IntencionFrontend::ContinuarEvento { presentacion: v.id })
                        .unwrap();
                }
                // Cada evento corta la espera: vuelve a dejar pasar el tiempo.
                VistaSesion::Acampando(v) => {
                    p.procesar(IntencionFrontend::EsperarOrdenes { campamento: v.id })
                        .unwrap();
                }
                otra => panic!("espera inesperada: {otra:?}"),
            }
        }
        assert!(matches!(p.vista(), VistaSesion::Disponible(_)));
        assert!(escenas >= 2);
        assert!(p.mundo.fecha() > desde);
        assert!(
            !cautivo(&p.mundo, actor)
                || p.mundo
                    .actor(actor)
                    .unwrap()
                    .caracteristicas()
                    .any(|c| c.como_str() == "muerto")
        );
    }
    #[test]
    fn ataque_sesion_exito_persiste_y_oculta_objetivo_muerto() {
        let (mut p, objetivo) = partida();
        comenzar(&mut p, IntencionFrontend::ComenzarAtaque { objetivo }).unwrap();
        let motor = &mut p.ataque.as_mut().unwrap().motor;
        let indice = motor.indice_objetivo().unwrap();
        motor.fichas[indice].golpes = 3;
        for f in motor.fichas.iter_mut().filter(|f| f.aliado) {
            f.posicion = motor.entrada;
        }
        avanzar(&mut p);
        assert_eq!(
            p.ataque.as_ref().unwrap().motor.desenlace,
            Some(Desenlace::Exito)
        );
        cierre(&mut p);
        assert!(matches!(p.vista(), VistaSesion::Disponible(_)));
        assert!(
            p.mundo
                .actor(objetivo)
                .unwrap()
                .caracteristicas()
                .any(|c| c.como_str() == "muerto")
        );
        assert!(
            !objetivos(&p.mundo, &p.contenido)
                .iter()
                .any(|o| o.actor == objetivo)
        );
    }

    /// Diagnóstico de las pruebas jugables de los planes 063 y 064: qué se
    /// ve al llegar al palacio o al campamento y si el grupo se traba, con el
    /// contenido real. `DT_CASO=matar_kazir0` elige un solo caso.
    #[test]
    #[ignore = "diagnóstico: cargo test --release -p desert-tiger-app diagnostico_palacio_real -- --ignored --nocapture"]
    fn diagnostico_palacio_real() {
        for caso in [
            "matar_zahrim",
            "rescatar_rima",
            "robar_copa",
            "matar_miraz",
            "matar_kazir",
            "rescatar_tamin",
        ] {
            for semilla in 0..6 {
                if std::env::var("DT_CASO").is_ok_and(|c| c != format!("{caso}{semilla}")) {
                    continue;
                }
                let (mut p, _) = partida_con_semilla(semilla);
                let claves = p.contenido.claves();
                let lugar = if caso.contains("zahrim") || caso.contains("rima") {
                    "zarabad"
                } else if caso.contains("kazir") || caso.contains("tamin") {
                    "lomas_de_anir"
                } else {
                    "nuris"
                };
                let destino = claves.lugar_por_clave(lugar).unwrap();
                if p.mundo.ubicacion_actor(p.mundo.actor_jugador()) != Some(destino) {
                    p.mundo
                        .aplicar_lote(LoteOperaciones::uno(OperacionMundo::Trasladar {
                            actor: p.mundo.actor_jugador(),
                            destino,
                        }))
                        .unwrap();
                }
                p.mundo_visible =
                    proyectar_mundo(&p.mundo, &p.mapa, &p.contenido, &p.vision, None).unwrap();
                p.vista = VistaSesion::Disponible(p.mundo_visible.clone());
                let intencion = match caso {
                    "matar_zahrim" => IntencionFrontend::ComenzarAtaque {
                        objetivo: claves.actor_por_clave("zahrim").unwrap(),
                    },
                    "matar_miraz" => IntencionFrontend::ComenzarAtaque {
                        objetivo: claves.actor_por_clave("miraz").unwrap(),
                    },
                    "rescatar_rima" => IntencionFrontend::ComenzarRescate {
                        objetivo: claves.actor_por_clave("rima").unwrap(),
                    },
                    "matar_kazir" => IntencionFrontend::ComenzarAtaque {
                        objetivo: claves.actor_por_clave("jefe_bandido_kazir").unwrap(),
                    },
                    "rescatar_tamin" => IntencionFrontend::ComenzarRescate {
                        objetivo: claves.actor_por_clave("tamin").unwrap(),
                    },
                    _ => IntencionFrontend::ComenzarRecuperacion {
                        objetivo: claves.objeto_por_clave("copa_dos_mareas").unwrap(),
                    },
                };
                if let Err(e) = comenzar(&mut p, intencion) {
                    println!("{caso} s={semilla}: no se puede empezar: {e:?}");
                    continue;
                }
                let m = &p.ataque.as_ref().unwrap().motor;
                let rivales = m.fichas.iter().filter(|f| !f.aliado).count();
                let direcciones: Vec<_> = m
                    .fichas
                    .iter()
                    .filter(|f| !f.aliado)
                    .map(|f| (f.posicion, m.espacio_en(f.posicion)))
                    .collect();
                let botin = m
                    .botin
                    .as_ref()
                    .map(|b| (b.posicion, m.espacio_en(b.posicion)));
                let VistaSesion::Encuentro(v) = p.vista() else {
                    panic!()
                };
                println!(
                    "{caso} s={semilla}: {}x{} entrada {:?}; rivales {rivales} {direcciones:?}; \
                     al llegar ve rivales={} vigiladas={} objeto={:?} botin={botin:?}",
                    v.ancho,
                    v.alto,
                    m.entrada,
                    v.fichas.iter().filter(|f| !f.aliado).count(),
                    v.vigiladas.len(),
                    v.objeto.as_ref().map(|o| (o.x, o.y, o.z)),
                );
                let mut visto_rival = None;
                let mut visto_objeto = None;
                for paso in 0..800 {
                    let VistaSesion::Encuentro(v) = p.vista() else {
                        break;
                    };
                    if v.finalizado {
                        break;
                    }
                    if v.fichas.iter().any(|f| !f.aliado)
                        && paso % 20 == 0
                        && std::env::var("DT_CONOS").is_ok()
                    {
                        let m = &p.ataque.as_ref().unwrap().motor;
                        let todas = m.casillas_vigiladas(|_| true);
                        let celda = |x: u16, y: u16, z: u16| {
                            v.celdas[usize::from((z * v.alto + y) * v.ancho + x)]
                        };
                        let desconocidas = v
                            .vigiladas
                            .iter()
                            .filter(|&&(x, y, z)| {
                                celda(x, y, z) == crate::encuentro::TerrenoEncuentro::Desconocido
                            })
                            .count();
                        let pisos_desconocidos = v
                            .vigiladas
                            .iter()
                            .filter(|&&(x, y, z)| {
                                z > 0
                                    && celda(x, y, z - 1)
                                        == crate::encuentro::TerrenoEncuentro::Desconocido
                            })
                            .count();
                        println!(
                            "   paso {paso}: rivales visibles {} de {}; conos publicados {} (de {} en total), aire desconocido {desconocidas}, piso desconocido {pisos_desconocidos}",
                            v.fichas.iter().filter(|f| !f.aliado).count(),
                            m.fichas.iter().filter(|f| !f.aliado).count(),
                            v.vigiladas.len(),
                            todas.len(),
                        );
                        let zs: std::collections::BTreeMap<u16, usize> =
                            v.vigiladas.iter().fold(Default::default(), |mut m, c| {
                                *m.entry(c.2).or_default() += 1;
                                m
                            });
                        println!(
                            "     z de los conos {zs:?}; guardias {:?}",
                            v.fichas
                                .iter()
                                .filter(|f| !f.aliado)
                                .map(|f| (f.x, f.y, f.z))
                                .collect::<Vec<_>>()
                        );
                        let mut vs = v.vigiladas.clone();
                        vs.sort_by_key(|c| (c.1, c.0));
                        println!("     {vs:?}");
                    }
                    if visto_rival.is_none() && v.fichas.iter().any(|f| !f.aliado) {
                        visto_rival = Some(paso);
                    }
                    if visto_objeto.is_none() && v.objeto.is_some() {
                        visto_objeto = Some(paso);
                    }
                    if let Some(d) = v.decision.clone() {
                        let m = &p.ataque.as_ref().unwrap().motor;
                        println!(
                            "   paso {paso} pulso {}: {} {:?} aliados {:?}",
                            m.pulso,
                            d.texto,
                            d.opciones,
                            m.fichas
                                .iter()
                                .filter(|f| f.aliado)
                                .map(|f| (f.posicion, m.espacio_en(f.posicion)))
                                .collect::<Vec<_>>()
                        );
                        if d.texto.contains("ruta practicable") || d.texto.contains("no consigue") {
                            if std::env::var("DT_DETALLE").is_ok() {
                                use desert_tiger_core::encuentros::{Celda, Posicion};
                                for z in [1u16, 4, 7] {
                                    println!(
                                        "     z{z}  (letra: espacio; minúscula: descubierto; # muro; ' ' roca/aire sin piso)"
                                    );
                                    for y in 0..m.alto {
                                        let mut fila = String::new();
                                        for x in 0..m.ancho {
                                            let q = Posicion { x, y, z };
                                            let abajo = Posicion { x, y, z: z - 1 };
                                            let ficha =
                                                m.fichas.iter().position(|f| f.posicion == q);
                                            let elem = m.elementos.iter().any(|e| e.posicion == q);
                                            let c = match (m.terreno(q), m.terreno(abajo)) {
                                                _ if ficha.is_some() => {
                                                    char::from(b'0' + ficha.unwrap() as u8)
                                                }
                                                _ if elem => '+',
                                                (Some(Celda::Aire), Some(a))
                                                    if a != Celda::Aire =>
                                                {
                                                    match m.espacio_en(q) {
                                                        Some(id) => {
                                                            let l =
                                                                (b'A' + (id.0 % 26) as u8) as char;
                                                            if m.terreno_descubierto(q) {
                                                                l.to_ascii_lowercase()
                                                            } else {
                                                                l
                                                            }
                                                        }
                                                        None => '?',
                                                    }
                                                }
                                                (Some(Celda::Aire), _) => ' ',
                                                _ => '#',
                                            };
                                            fila.push(c);
                                        }
                                        println!("     {fila}");
                                    }
                                }
                                for c in &m.contexto.conexiones {
                                    println!(
                                        "     c{} {:?}->{:?} {:?}",
                                        c.id.0, c.desde, c.hasta, c.recorrido
                                    );
                                }
                                for pl in m.planes() {
                                    println!("     {pl:?}");
                                }
                                for t in m.traza.iter().rev().take(40).rev() {
                                    println!("     {t:?}");
                                }
                            }
                            break;
                        }
                        p.procesar(IntencionFrontend::ElegirEncuentro {
                            id: v.id,
                            paso: v.paso,
                            opcion: d.por_defecto,
                        })
                        .unwrap();
                        continue;
                    }
                    avanzar(&mut p);
                    if std::env::var("DT_DETALLE").is_ok() {
                        let m = &p.ataque.as_ref().unwrap().motor;
                        let ts: Vec<String> = m
                            .traza
                            .iter()
                            .filter_map(|t| match t {
                                desert_tiger_core::encuentros::Traza::Propuesta {
                                    ficha,
                                    intento,
                                    ..
                                } if ficha.0 < 3 => Some(format!("{}:{intento}", ficha.0)),
                                _ => None,
                            })
                            .collect();
                        let dest: Vec<_> = m
                            .fichas
                            .iter()
                            .filter(|f| f.aliado)
                            .filter_map(|f| {
                                let d = m.direccion(f.id)?;
                                let b = m.comportamiento(d.id)?;
                                Some((
                                    f.posicion.x,
                                    f.posicion.y,
                                    f.posicion.z,
                                    b.tipo,
                                    b.destinos.get(&f.id).copied(),
                                ))
                            })
                            .collect();
                        println!(
                            "     pulso {} {:?} avance {:?} desc {:?}",
                            m.pulso,
                            ts,
                            m.planes().first().map(|p| &p.avance),
                            dest
                        );
                    }
                }
                let m = &p.ataque.as_ref().unwrap().motor;
                println!(
                    "   fin {:?} pulso {} ve rival en paso {visto_rival:?}, objeto en {visto_objeto:?}",
                    m.desenlace, m.pulso
                );
            }
        }
    }
}
