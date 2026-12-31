//! La viñeta de la preparación antes del combate (contrato 21, §2): el
//! relato del espía, las preguntas, el globo del plan y el montaje del
//! equipo. Se arma como una lista de momentos que el jugador va pasando.
use std::collections::VecDeque;

use super::*;
use crate::frases::{Elenco, Papel, llenar};
use desert_tiger_core::encuentros::Personalidad;
use desert_tiger_core::encuentros::preparacion::{
    Como, Dato, Eleccion, NivelArmadura, OpcionArmadura, OpcionArmas, OpcionDistancia, OpcionMazas,
    Opciones, Parte, Reconocimiento,
};
use desert_tiger_core::encuentros::{Encuentro, Equipo, Ficha, IdFicha};
use desert_tiger_core::{ExtremoRelacion, TipoRelacion};

/// Lo que el jugador hace en la viñeta.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AccionPreparacion {
    /// Pasa al momento siguiente.
    Avanzar,
    /// En el globo: arriba y abajo cambian de parte; izquierda y derecha, de
    /// opción.
    Mover { parte: i8, opcion: i8 },
    /// A una pregunta de sí o no.
    Responder(bool),
}

/// Una parte del globo del plan, como se ve.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VistaParteGlobo {
    pub nombre: String,
    pub opciones: Vec<String>,
    pub elegida: usize,
    /// Su pedazo de la oración del globo, con la opción elegida: «✕» si la
    /// opción no tiene texto.
    pub texto: String,
}

/// Una pieza del equipo, como se ve: su nombre y la clave de su dibujo.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PiezaVista {
    pub nombre: String,
    pub dibujo: String,
    /// Qué pieza es, para ponerla sobre el retrato (contrato 22, §7).
    pub pieza: desert_tiger_core::encuentros::PiezaEquipo,
}

/// Lo que se ve en cada momento.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MomentoPreparacion {
    /// Alguien del grupo habla, como subtítulo.
    Dice {
        actor: IdActor,
        nombre: String,
        texto: String,
    },
    /// Un pensamiento en el globo del jugador.
    Pista { texto: String },
    /// Una pregunta de sí o no, en el globo del jugador.
    Pregunta { texto: String },
    /// El globo del plan: las partes, la elegida y el texto que se arma.
    Globo {
        partes: Vec<VistaParteGlobo>,
        actual: usize,
        texto: String,
    },
    /// Las piezas que cambian, por dueño, en el orden en que dejan la mesa.
    Montaje { piezas: Vec<(IdActor, PiezaVista)> },
    /// Pasa el tiempo hasta la noche: la pantalla se oscurece y se aclara.
    Anochece,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VistaPreparacion {
    pub id: u64,
    pub paso: u64,
    /// El fondo: el mapa con los retratos del grupo.
    pub mundo: VistaMundo,
    /// La mesa: lo que lleva y lo opcional de todas las clases del grupo.
    pub mesa: Vec<PiezaVista>,
    pub momento: MomentoPreparacion,
}

/// Qué se pregunta.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Pregunta {
    Hora,
    SinPlan,
    Retirarse,
}

#[derive(Clone, Debug)]
enum Momento {
    Ver(MomentoPreparacion),
    Preguntar(Pregunta, String),
    Globo,
    Montaje,
    /// La oportunidad de un comentario de ese momento: se elige al llegar,
    /// para que la economía use la hora real (contrato 24, §6).
    Comentar(String),
}

#[derive(Clone, Debug)]
pub(super) struct Vineta {
    id: u64,
    paso: u64,
    objetivo: ExtremoRelacion,
    rescate: bool,
    semilla: u64,
    reconocimiento: Option<Reconocimiento>,
    opciones: Opciones,
    eleccion: Eleccion,
    parte: usize,
    actual: Momento,
    siguientes: VecDeque<Momento>,
    azar: AzarChaCha,
    /// Los comentarios tienen su propio azar: dependen de la hora real, y
    /// así no cambian el resto de la viñeta.
    azar_comentarios: AzarChaCha,
}

/// Un azar propio de la viñeta, para no cambiar el del combate.
const SAL_VINETA: u64 = 0x7072_6570_6172;
const SAL_COMENTARIOS: u64 = 0x636f_6d65_6e74;

impl Vineta {
    fn sin_alarma(&self, motor: &Encuentro) -> Option<NivelArmadura> {
        match &self.reconocimiento {
            Some(r) => r.sin_alarma,
            None => motor.sin_alarma_a_ciegas(),
        }
    }
}

/// Lo que las condiciones de las frases preguntan, en esta escena
/// (contrato 24, §4.3).
struct HechosEscena<'a> {
    motor: &'a Encuentro,
    mundo: &'a desert_tiger_core::Mundo,
}

impl HechosEscena<'_> {
    fn ficha(&self, a: IdActor) -> Option<&Ficha> {
        self.motor.fichas.iter().find(|f| f.actor() == Some(a))
    }
}

impl crate::frases::Hechos for HechosEscena<'_> {
    fn tiene(&self, a: IdActor, clave: &str) -> bool {
        self.mundo
            .actor(a)
            .is_some_and(|x| x.caracteristicas().any(|c| c.como_str() == clave))
    }
    fn colores(&self, a: IdActor) -> Personalidad {
        self.ficha(a).map(|f| f.personalidad).unwrap_or_default()
    }
    fn relacion(&self, de: IdActor, tipo: TipoRelacion, a: IdActor) -> bool {
        let (x, y) = (ExtremoRelacion::Actor(de), ExtremoRelacion::Actor(a));
        self.mundo.relaciones().iter().any(|r| {
            r.tipo() == tipo
                && ((r.origen() == x && r.destino() == y)
                    || (tipo.es_simetrica() && r.origen() == y && r.destino() == x))
        })
    }
    fn honor(&self, a: IdActor) -> bool {
        self.ficha(a)
            .and_then(|f| f.clase_personaje)
            .is_some_and(|k| self.motor.clases().tiene_honor(k))
    }
    fn en_la_ciudad(&self) -> bool {
        self.motor.civilizado
    }
}

/// Quién es quién en la reunión: el espía, el líder, el jugador y los demás
/// del grupo.
fn elenco(motor: &Encuentro, espia: Option<IdFicha>, jugador: IdActor) -> Elenco {
    let actor = |id: Option<IdFicha>| id.and_then(|i| motor.ficha(i)).and_then(|f| f.actor());
    let espia = actor(espia);
    let lider = actor(lider_del_grupo(motor, jugador));
    let libres = motor
        .fichas
        .iter()
        .filter(|f| f.aliado && !f.cautivo)
        .filter_map(|f| f.actor())
        .filter(|a| Some(*a) != espia && Some(*a) != lider && *a != jugador)
        .collect();
    Elenco {
        espia,
        lider,
        jugador,
        libres,
    }
}

fn lider_del_grupo(motor: &Encuentro, jugador: IdActor) -> Option<IdFicha> {
    motor.lider(true).or_else(|| {
        motor
            .fichas
            .iter()
            .find(|f| f.actor() == Some(jugador))
            .map(|f| f.id)
    })
}

impl Partida {
    /// Empieza la viñeta sobre el ataque recién armado.
    pub(super) fn iniciar_preparacion(
        &mut self,
        objetivo: ExtremoRelacion,
        rescate: bool,
        semilla: u64,
    ) -> Result<(), String> {
        let mut azar = AzarChaCha(ChaCha12Rng::seed_from_u64(semilla ^ SAL_VINETA));
        let a = self.ataque.as_mut().ok_or("ataque ausente")?;
        let reconocimiento = a.motor.reconocer(&mut azar).map_err(|e| format!("{e:?}"))?;
        let sin_alarma = reconocimiento
            .as_ref()
            .map_or_else(|| a.motor.sin_alarma_a_ciegas(), |r| r.sin_alarma);
        let opciones = a.motor.opciones(sin_alarma);
        let mut v = Vineta {
            id: self.ordinal,
            paso: 0,
            objetivo,
            rescate,
            semilla,
            reconocimiento,
            opciones,
            eleccion: Eleccion::default(),
            parte: 0,
            actual: Momento::Montaje,
            siguientes: VecDeque::new(),
            azar,
            azar_comentarios: AzarChaCha(ChaCha12Rng::seed_from_u64(semilla ^ SAL_COMENTARIOS)),
        };
        let mut momentos = self.planteo(&mut v);
        momentos.extend(self.relato(&mut v, true));
        momentos.extend(self.despues_del_relato(&mut v));
        v.siguientes = momentos.into();
        self.siguiente(&mut v).map_err(|e| format!("{e:?}"))?;
        self.vineta = Some(v);
        self.mostrar_preparacion();
        Ok(())
    }

    /// Las líneas de la entrada del momento que se dice, si alguna se
    /// cumple (contrato 24, §4.4).
    fn frase(&self, v: &mut Vineta, momento: &str, huecos: &[(&str, &str)]) -> Vec<Momento> {
        let Some(a) = self.ataque.as_ref() else {
            return vec![];
        };
        let jugador = self.mundo.actor_jugador();
        let espia = v.reconocimiento.as_ref().map(|r| r.espia);
        let elenco = elenco(&a.motor, espia, jugador);
        let hechos = HechosEscena {
            motor: &a.motor,
            mundo: &self.mundo,
        };
        let frases = self.contenido.frases();
        let azar = &mut v.azar;
        let Some((entrada, reparto)) = frases.elegir(momento, &elenco, &hechos, |n| {
            azar.elegir_indice(NonZeroUsize::new(n)?).ok()
        }) else {
            return vec![];
        };
        let mut m = self.lineas(entrada, &reparto, &elenco, &hechos, huecos);
        // Después de cada frase, la oportunidad de un comentario (§6).
        m.push(Momento::Comentar(momento.to_owned()));
        m
    }

    /// Un comentario del momento, si alguno se cumple y la economía lo deja
    /// salir (contrato 24, §7).
    fn comentario(&mut self, v: &mut Vineta, momento: &str) -> Vec<Momento> {
        let Some(a) = self.ataque.as_ref() else {
            return vec![];
        };
        let jugador = self.mundo.actor_jugador();
        let espia = v.reconocimiento.as_ref().map(|r| r.espia);
        let elenco = elenco(&a.motor, espia, jugador);
        let hechos = HechosEscena {
            motor: &a.motor,
            mundo: &self.mundo,
        };
        let frases = self.contenido.frases();
        let azar = &mut v.azar_comentarios;
        let Some((i, entrada, reparto)) = frases.elegir_comentario(
            momento,
            &elenco,
            &hechos,
            self.comentarios.recientes(),
            |n| azar.elegir_indice(NonZeroUsize::new(n)?).ok(),
        ) else {
            return vec![];
        };
        let m = self.lineas(entrada, &reparto, &elenco, &hechos, &[]);
        let ahora = self.comentarios.ahora();
        let azar = &mut v.azar_comentarios;
        let sale = self.comentarios.hablar(i, m.len(), ahora, |n| {
            azar.elegir_indice(NonZeroUsize::new(n)?).ok()
        });
        if sale { m } else { vec![] }
    }

    /// Las líneas de una entrada, con los huecos llenos.
    fn lineas(
        &self,
        entrada: &crate::frases::Entrada,
        reparto: &crate::frases::Reparto,
        elenco: &Elenco,
        hechos: &HechosEscena<'_>,
        huecos: &[(&str, &str)],
    ) -> Vec<Momento> {
        let frases = self.contenido.frases();
        let mut huecos = huecos.to_vec();
        let espia_nombre = elenco
            .espia
            .map(|e| self.nombre_actor_dialogo(e))
            .unwrap_or_default();
        huecos.push(("espia", &espia_nombre));
        let papeles = [
            ("espia", Papel::Espia),
            ("lider", Papel::Lider),
            ("jugador", Papel::Jugador),
            ("uno", Papel::Uno),
            ("otro", Papel::Otro),
        ];
        let nombres: Vec<(String, String)> = papeles
            .iter()
            .filter_map(|(k, p)| {
                reparto
                    .de(*p)
                    .map(|id| (format!("nombre:{k}"), self.nombre_actor_dialogo(id)))
            })
            .collect();
        huecos.extend(nombres.iter().map(|(k, n)| (k.as_str(), n.as_str())));
        let mut m = vec![];
        for linea in &entrada.lineas {
            let Some(quien) = reparto.de(linea.quien) else {
                continue;
            };
            // Cómo llama el que habla a cada uno: el trato, o el nombre.
            let tratos: Vec<(String, String)> = papeles
                .iter()
                .filter_map(|(k, p)| {
                    let id = reparto.de(*p)?;
                    let t = frases
                        .trato(quien, id, hechos)
                        .map_or_else(|| self.nombre_actor_dialogo(id), str::to_owned);
                    Some((format!("trato:{k}"), t))
                })
                .collect();
            let mut todos = huecos.clone();
            todos.extend(tratos.iter().map(|(k, t)| (k.as_str(), t.as_str())));
            let texto = llenar(&linea.texto, &todos);
            // El jugador piensa en su globo; en un comentario, contesta.
            m.push(match linea.quien {
                Papel::Jugador if !entrada.comentario => {
                    Momento::Ver(MomentoPreparacion::Pista { texto })
                }
                _ => Momento::Ver(MomentoPreparacion::Dice {
                    actor: quien,
                    nombre: self.nombre_actor_dialogo(quien),
                    texto,
                }),
            });
        }
        m
    }

    fn planteo(&self, v: &mut Vineta) -> Vec<Momento> {
        let Some(a) = self.ataque.as_ref() else {
            return vec![];
        };
        let objetivo = a
            .motor
            .objetivo
            .and_then(|id| a.motor.ficha(id))
            .map(|f| ataque::nombre_de(&self.contenido, f.identidad));
        let mision = match (a.motor.botin.is_some(), a.motor.rescate, objetivo) {
            (true, ..) => "llevarnos lo que buscamos".to_owned(),
            (_, true, Some(n)) => format!("sacar a {n}"),
            (_, _, Some(n)) => format!("terminar con {n}"),
            _ => "lo que vinimos".to_owned(),
        };
        let lugar = self
            .mundo_visible
            .lugares
            .iter()
            .find(|l| l.id == self.mundo_visible.lugar_jugador)
            .map(|l| l.nombre.clone())
            .unwrap_or_default();
        let mut m = self.frase(v, "planteo", &[("mision", &mision), ("lugar", &lugar)]);
        // El espía ya fue y volvió (contrato 21, §15.5); sin espía, nadie
        // lo nota.
        if v.reconocimiento.is_some() {
            m.extend(self.frase(v, "espiaVolvio", &[]));
        }
        m
    }

    /// El relato del espía, en el orden del diseño: los alrededores, las
    /// entradas, los enemigos, el objetivo y la hora.
    fn relato(&self, v: &mut Vineta, con_hora: bool) -> Vec<Momento> {
        let Some(r) = v.reconocimiento.clone() else {
            return vec![];
        };
        let Some(a) = self.ataque.as_ref() else {
            return vec![];
        };
        let motor = &a.motor;
        let mut m = vec![];
        let logro = |d: fn(&Dato) -> bool| r.tiradas.iter().find(|t| d(&t.dato)).map(|t| t.logrado);
        // Los alrededores.
        match logro(|d| matches!(d, Dato::Vigias)) {
            Some(true) => m.extend(self.frase(v, "vigias.si", &[])),
            Some(false) => m.extend(self.frase(v, "vigias.no", &[])),
            None => {}
        }
        match logro(|d| matches!(d, Dato::MeterAlGrupo)) {
            Some(true) => m.extend(self.frase(v, "meterAlGrupo.si", &[])),
            Some(false) => m.extend(self.frase(v, "meterAlGrupo.no", &[])),
            None => {}
        }
        // Las entradas.
        let mut alguna = false;
        for t in r.tiradas.iter().filter(|t| t.logrado) {
            let (momento, id) = match t.dato {
                Dato::FormaDeEntrar(id) => ("formaDeEntrar.si", id),
                Dato::EntradaEspecial(id) => ("entradaEspecial.si", id),
                _ => continue,
            };
            alguna = true;
            let nombre = motor
                .camino(id)
                .map(|c| c.nombre.clone())
                .unwrap_or_default();
            m.extend(self.frase(v, momento, &[("camino", &nombre)]));
        }
        if !alguna {
            m.extend(self.frase(v, "entradas.no", &[]));
        }
        // Los enemigos.
        let cuantos = motor
            .fichas
            .iter()
            .filter(|f| !f.aliado && f.pelea() && motor.vigia(f.id).is_some())
            .count()
            .to_string();
        match logro(|d| matches!(d, Dato::Guardias)) {
            Some(true) => {
                m.extend(self.frase(v, "guardias.si", &[("cuantos", &cuantos)]));
            }
            Some(false) => m.extend(self.frase(v, "guardias.no", &[])),
            None => {}
        }
        if logro(|d| matches!(d, Dato::Rondas)) == Some(true) {
            m.extend(self.frase(v, "rondas.si", &[]));
        }
        if r.tiradas
            .iter()
            .any(|t| t.logrado && matches!(t.dato, Dato::PuertaConLlave(_)))
        {
            m.extend(self.frase(v, "puertaConLlave.si", &[]));
            m.extend(self.frase(v, "pista.puertaConLlave", &[]));
        }
        // El objetivo.
        match logro(|d| matches!(d, Dato::Objetivo)) {
            Some(true) => m.extend(self.frase(v, "objetivo.si", &[])),
            Some(false) => m.extend(self.frase(v, "objetivo.no", &[])),
            None => {}
        }
        if r.sin_alarma.is_some_and(|n| n < NivelArmadura::Pesada) {
            m.extend(self.frase(v, "pista.requisito", &[]));
        }
        // La hora.
        if con_hora && r.hora_propuesta.is_some() {
            m.extend(self.frase(v, "hora", &[]));
            m.extend(self.frase(v, "hora.aviso", &[]));
            m.push(Momento::Preguntar(
                Pregunta::Hora,
                self.texto_de(v, "hora.pregunta"),
            ));
        }
        m
    }

    /// Mandarse sin plan, o el globo.
    fn despues_del_relato(&self, v: &mut Vineta) -> Vec<Momento> {
        let mut m = vec![];
        // Alguien con honor propone ir a la carga; si es solo el jugador,
        // nadie lo dice (§15.4).
        if v.opciones.carga.is_some() {
            m.extend(self.frase(v, "carga", &[]));
        }
        let sin_plan = if v.opciones.sin_plan.is_some() {
            self.frase(v, "sinPlan", &[])
        } else {
            vec![]
        };
        if !sin_plan.is_empty() {
            m.extend(sin_plan);
            m.push(Momento::Preguntar(
                Pregunta::SinPlan,
                self.texto_de(v, "sinPlan.pregunta"),
            ));
            return m;
        }
        m.push(Momento::Globo);
        m
    }

    /// El texto de una frase del jugador, sin elegir quién: la primera.
    fn texto_de(&self, _v: &Vineta, momento: &str) -> String {
        self.contenido
            .frases()
            .texto_de(momento)
            .unwrap_or_default()
            .to_owned()
    }

    fn mostrar_preparacion(&mut self) {
        let (Some(v), Some(a)) = (self.vineta.as_ref(), self.ataque.as_ref()) else {
            return;
        };
        let momento = match &v.actual {
            Momento::Ver(m) => m.clone(),
            Momento::Preguntar(_, texto) => MomentoPreparacion::Pregunta {
                texto: texto.clone(),
            },
            Momento::Globo => self.vista_globo(v, &a.motor),
            Momento::Montaje => MomentoPreparacion::Montaje {
                piezas: self.piezas_del_montaje(v, &a.motor),
            },
            // Nunca es el actual: `siguiente` lo resuelve antes.
            Momento::Comentar(_) => return,
        };
        self.vista = VistaSesion::Preparacion(Box::new(VistaPreparacion {
            id: v.id,
            paso: v.paso,
            mundo: self.mundo_visible.clone(),
            mesa: self.mesa(&a.motor),
            momento,
        }));
    }

    /// Las piezas de la mesa: lo que lleva y lo opcional de cada clase del
    /// grupo, sin repetir.
    fn mesa(&self, motor: &Encuentro) -> Vec<PiezaVista> {
        let mut piezas = vec![];
        for f in motor.fichas.iter().filter(|f| f.aliado && !f.cautivo) {
            let mut sumar = |p| {
                if !piezas.contains(&p) {
                    piezas.push(p);
                }
            };
            for p in piezas_de(&f.equipo) {
                sumar(p);
            }
            if let Some(k) = f.clase_personaje {
                for p in motor.clases().opcional(k) {
                    sumar(*p);
                }
            }
        }
        piezas
            .into_iter()
            .map(|p| self.pieza_vista(p, false))
            .collect()
    }

    /// El nombre de la pieza y su dibujo; los cascos, para la cabeza de un
    /// tigre o la de un hombre.
    fn pieza_vista(
        &self,
        pieza: desert_tiger_core::encuentros::PiezaEquipo,
        tigre: bool,
    ) -> PiezaVista {
        let clave = clave_pieza(pieza);
        let dibujo = if clave.starts_with("casco") {
            format!("{clave}-{}", if tigre { "tigre" } else { "hombre" })
        } else {
            clave.to_owned()
        };
        PiezaVista {
            nombre: self.contenido.clases().nombre_pieza(clave).to_owned(),
            dibujo,
            pieza,
        }
    }

    fn partes_globo(&self, v: &Vineta) -> Vec<Parte> {
        v.opciones.partes(&v.eleccion)
    }

    /// Las opciones de una parte, en el orden del globo.
    fn opciones_de(&self, v: &Vineta, parte: Parte) -> usize {
        match parte {
            Parte::Como => v.opciones.como().len(),
            Parte::PorDonde => v.opciones.caminos.len(),
            Parte::Armadura => v.opciones.armaduras.len(),
            Parte::Armas => v.opciones.armas.len(),
            Parte::Mazas => v.opciones.mazas.len(),
            Parte::Distancia => v.opciones.distancia.len(),
        }
    }

    fn elegida(&self, v: &Vineta, parte: Parte) -> usize {
        let o = &v.opciones;
        let e = &v.eleccion;
        match parte {
            Parte::Como => o.como().iter().position(|c| *c == e.como),
            Parte::PorDonde => e
                .camino
                .and_then(|c| o.caminos.iter().position(|x| *x == c)),
            Parte::Armadura => o.armaduras.iter().position(|x| *x == e.armadura),
            Parte::Armas => o.armas.iter().position(|x| *x == e.armas),
            Parte::Mazas => o.mazas.iter().position(|x| *x == e.mazas),
            Parte::Distancia => o.distancia.iter().position(|x| *x == e.distancia),
        }
        .unwrap_or(0)
    }

    fn elegir(v: &mut Vineta, parte: Parte, i: usize) {
        let o = v.opciones.clone();
        match parte {
            Parte::Como => v.eleccion.como = o.como()[i],
            Parte::PorDonde => v.eleccion.camino = o.caminos.get(i).copied(),
            Parte::Armadura => v.eleccion.armadura = o.armaduras[i],
            Parte::Armas => v.eleccion.armas = o.armas[i],
            Parte::Mazas => v.eleccion.mazas = o.mazas[i],
            Parte::Distancia => v.eleccion.distancia = o.distancia[i],
        }
    }

    fn vista_globo(&self, v: &Vineta, motor: &Encuentro) -> MomentoPreparacion {
        let partes = self.partes_globo(v);
        let pedazos = self.pedazos_globo(v, motor);
        let nombre_camino = |id| {
            motor
                .camino(id)
                .map(|c| c.nombre.clone())
                .unwrap_or_default()
        };
        let vistas = partes
            .iter()
            .zip(pedazos)
            .map(|(&p, pedazo)| {
                let (nombre, opciones): (&str, Vec<String>) = match p {
                    Parte::Como => (
                        "Cómo",
                        v.opciones
                            .como()
                            .iter()
                            .map(|c| {
                                match c {
                                    Como::Basico => "directo",
                                    Como::Escondido => "escondidos",
                                    Como::Carga => "a la carga",
                                    Como::Retirarse => "retirarse",
                                }
                                .to_owned()
                            })
                            .collect(),
                    ),
                    Parte::PorDonde => (
                        "Por dónde",
                        v.opciones
                            .caminos
                            .iter()
                            .map(|c| nombre_camino(*c))
                            .collect(),
                    ),
                    Parte::Armadura => (
                        "Armadura",
                        v.opciones
                            .armaduras
                            .iter()
                            .map(|a| {
                                match a {
                                    OpcionArmadura::ComoSiempre => "como siempre",
                                    OpcionArmadura::Pesada => "pesada",
                                    OpcionArmadura::Ligera => "ligera",
                                    OpcionArmadura::Ninguna => "ninguna",
                                }
                                .to_owned()
                            })
                            .collect(),
                    ),
                    Parte::Armas => (
                        "Armas",
                        v.opciones
                            .armas
                            .iter()
                            .map(|a| {
                                match a {
                                    OpcionArmas::ComoSiempre => "como siempre",
                                    OpcionArmas::Livianas => "livianas",
                                    OpcionArmas::Grandes => "grandes",
                                }
                                .to_owned()
                            })
                            .collect(),
                    ),
                    Parte::Mazas => (
                        "Mazas o hachas",
                        v.opciones
                            .mazas
                            .iter()
                            .map(|m| {
                                match m {
                                    OpcionMazas::DeSiempre => "las de siempre",
                                    OpcionMazas::Mazas => "mazas",
                                    OpcionMazas::Hachas => "hachas",
                                }
                                .to_owned()
                            })
                            .collect(),
                    ),
                    Parte::Distancia => (
                        "A distancia",
                        v.opciones
                            .distancia
                            .iter()
                            .map(|d| {
                                match d {
                                    OpcionDistancia::ComoSiempre => "como siempre",
                                    OpcionDistancia::Con => "con armas a distancia",
                                }
                                .to_owned()
                            })
                            .collect(),
                    ),
                };
                VistaParteGlobo {
                    nombre: nombre.to_owned(),
                    opciones,
                    elegida: self.elegida(v, p),
                    texto: if pedazo.is_empty() {
                        "✕".to_owned()
                    } else {
                        pedazo
                    },
                }
            })
            .collect();
        MomentoPreparacion::Globo {
            partes: vistas,
            actual: v.parte.min(partes.len().saturating_sub(1)),
            texto: self.texto_globo(v, motor),
        }
    }

    /// El texto del globo: los pedazos de las partes, unidos.
    fn texto_globo(&self, v: &Vineta, motor: &Encuentro) -> String {
        let pedazos: Vec<String> = self
            .pedazos_globo(v, motor)
            .into_iter()
            .filter(|p| !p.is_empty())
            .collect();
        format!("{}.", pedazos.join(", "))
    }

    /// El pedazo de la oración de cada parte del globo, en su orden, con la
    /// opción elegida. Vacío si la opción no tiene texto.
    fn pedazos_globo(&self, v: &Vineta, motor: &Encuentro) -> Vec<String> {
        let e = &v.eleccion;
        let frase = |m: &str| self.texto_de(v, m);
        self.partes_globo(v)
            .into_iter()
            .map(|parte| match parte {
                Parte::Como => frase(match e.como {
                    Como::Basico => "globo.basico",
                    Como::Escondido => "globo.escondido",
                    Como::Carga => "globo.carga",
                    Como::Retirarse => "globo.retirarse",
                }),
                Parte::PorDonde => e
                    .camino
                    .and_then(|id| motor.camino(id))
                    .map(|c| llenar(&frase("globo.porDonde"), &[("camino", &c.nombre)]))
                    .unwrap_or_default(),
                Parte::Armadura => frase(match e.armadura {
                    OpcionArmadura::ComoSiempre => "globo.armadura.comoSiempre",
                    OpcionArmadura::Pesada => "globo.armadura.pesada",
                    OpcionArmadura::Ligera => "globo.armadura.ligera",
                    OpcionArmadura::Ninguna => "globo.armadura.ninguna",
                }),
                Parte::Armas => frase(match e.armas {
                    OpcionArmas::ComoSiempre => "globo.armas.comoSiempre",
                    OpcionArmas::Livianas => "globo.armas.livianas",
                    OpcionArmas::Grandes => "globo.armas.grandes",
                }),
                Parte::Mazas => frase(match e.mazas {
                    OpcionMazas::DeSiempre => "globo.mazas.deSiempre",
                    OpcionMazas::Mazas => "globo.mazas.mazas",
                    OpcionMazas::Hachas => "globo.mazas.hachas",
                }),
                Parte::Distancia => frase(match e.distancia {
                    OpcionDistancia::ComoSiempre => "globo.distancia.comoSiempre",
                    OpcionDistancia::Con => "globo.distancia.con",
                }),
            })
            .collect()
    }

    /// Todas las piezas que lleva cada uno, en el orden en que se las pone
    /// (contrato 22, §7): también las de siempre.
    fn piezas_del_montaje(&self, v: &Vineta, motor: &Encuentro) -> Vec<(IdActor, PiezaVista)> {
        motor
            .fichas
            .iter()
            .filter(|f| f.aliado && !f.cautivo)
            .filter_map(|f| f.actor().map(|a| (f, a)))
            .flat_map(|(f, actor)| {
                let nuevo = motor.equipo_elegido(f, &v.eleccion);
                piezas_de(&nuevo)
                    .into_iter()
                    .map(|p| (actor, self.pieza_vista(p, self.es_tigre(actor))))
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    fn es_tigre(&self, actor: IdActor) -> bool {
        self.mundo
            .actor(actor)
            .is_some_and(|a| a.caracteristicas().any(|c| c.como_str() == "hombreTigre"))
    }

    /// Lo que hace el jugador en la viñeta.
    pub(super) fn procesar_preparacion(
        &mut self,
        id: u64,
        paso: u64,
        accion: AccionPreparacion,
    ) -> Result<VistaSesion, ErrorIntencion> {
        let Some(mut v) = self.vineta.take() else {
            return Err(ErrorIntencion::FaseIncompatible);
        };
        if v.id != id || v.paso != paso {
            self.vineta = Some(v);
            return Err(ErrorIntencion::FragmentoNoVigente);
        }
        let resultado = self.aplicar_accion(&mut v, accion);
        match resultado {
            Ok(Fin::Sigue) => {
                v.paso += 1;
                self.vineta = Some(v);
                self.mostrar_preparacion();
            }
            Ok(Fin::Combate) => {
                if let Err(e) = self.empezar_tras_preparacion(&mut v) {
                    self.fatal(CodigoFatalSesion::EventoNarrativo, e);
                }
            }
            Ok(Fin::Retirarse) => {
                if let Err(e) = self.retirarse_de_la_preparacion() {
                    self.fatal(CodigoFatalSesion::EventoNarrativo, e);
                }
            }
            Err(e) => {
                self.vineta = Some(v);
                return Err(e);
            }
        }
        Ok(self.vista())
    }

    fn aplicar_accion(
        &mut self,
        v: &mut Vineta,
        accion: AccionPreparacion,
    ) -> Result<Fin, ErrorIntencion> {
        let fase = Err(ErrorIntencion::FaseIncompatible);
        match (&v.actual.clone(), accion) {
            (Momento::Ver(_), AccionPreparacion::Avanzar) => self.siguiente(v),
            (Momento::Preguntar(p, _), AccionPreparacion::Responder(si)) => {
                self.responder(v, *p, si)
            }
            (Momento::Globo, AccionPreparacion::Mover { parte, opcion }) => {
                let partes = self.partes_globo(v);
                let n = partes.len() as i64;
                v.parte = (v.parte as i64 + i64::from(parte)).clamp(0, n - 1) as usize;
                let p = partes[v.parte];
                let total = self.opciones_de(v, p) as i64;
                if opcion != 0 && total > 0 {
                    let i = (self.elegida(v, p) as i64 + i64::from(opcion)).rem_euclid(total);
                    Self::elegir(v, p, i as usize);
                    if p == Parte::Como && v.eleccion.como == Como::Escondido {
                        v.eleccion.camino =
                            v.eleccion.camino.or(v.opciones.caminos.first().copied());
                    }
                }
                Ok(Fin::Sigue)
            }
            (Momento::Globo, AccionPreparacion::Avanzar) => {
                if v.eleccion.como == Como::Retirarse {
                    v.siguientes.push_front(Momento::Globo);
                    v.actual = Momento::Preguntar(
                        Pregunta::Retirarse,
                        self.texto_de(v, "retirarse.pregunta"),
                    );
                    return Ok(Fin::Sigue);
                }
                // El texto pasa a ser lo que dice el personaje del jugador.
                let jugador = self.mundo.actor_jugador();
                let texto = self
                    .ataque
                    .as_ref()
                    .map(|a| self.texto_globo(v, &a.motor))
                    .unwrap_or_default();
                // Los comentarios sobre el plan (§6).
                let plan = match v.eleccion.como {
                    Como::Escondido => "plan.escondido",
                    Como::Carga => "plan.carga",
                    Como::Basico | Como::Retirarse => "plan.directo",
                };
                v.siguientes.clear();
                v.siguientes.push_back(Momento::Comentar(plan.into()));
                v.siguientes.push_back(Momento::Montaje);
                v.actual = Momento::Ver(MomentoPreparacion::Dice {
                    actor: jugador,
                    nombre: self.nombre_actor_dialogo(jugador),
                    texto,
                });
                Ok(Fin::Sigue)
            }
            (Momento::Montaje, AccionPreparacion::Avanzar) => Ok(Fin::Combate),
            _ => fase,
        }
    }

    /// Pasa al momento siguiente; una oportunidad de comentario se
    /// reemplaza por sus líneas, o por nada.
    fn siguiente(&mut self, v: &mut Vineta) -> Result<Fin, ErrorIntencion> {
        loop {
            match v.siguientes.pop_front().unwrap_or(Momento::Montaje) {
                Momento::Comentar(momento) => {
                    for m in self.comentario(v, &momento).into_iter().rev() {
                        v.siguientes.push_front(m);
                    }
                }
                m => {
                    v.actual = m;
                    return Ok(Fin::Sigue);
                }
            }
        }
    }

    fn responder(&mut self, v: &mut Vineta, p: Pregunta, si: bool) -> Result<Fin, ErrorIntencion> {
        match (p, si) {
            (Pregunta::Hora, true) => {
                // Se vuelve a generar con la misma semilla y la otra hora, y
                // el espía reconoce de nuevo (§7).
                let hora = v
                    .reconocimiento
                    .as_ref()
                    .and_then(|r| r.hora_propuesta)
                    .ok_or(ErrorIntencion::FaseIncompatible)?;
                self.armar_ataque_local(v.objetivo, v.rescate, v.semilla, hora)?;
                let a = self
                    .ataque
                    .as_mut()
                    .ok_or(ErrorIntencion::FaseIncompatible)?;
                let anterior = v
                    .reconocimiento
                    .clone()
                    .ok_or(ErrorIntencion::FaseIncompatible)?;
                v.reconocimiento = a
                    .motor
                    .reconocer_de_nuevo(&mut v.azar, &anterior)
                    .map_err(|_| ErrorIntencion::FaseIncompatible)?;
                let sin_alarma = v.sin_alarma(&a.motor);
                v.opciones = a.motor.opciones(sin_alarma);
                v.id = self.ordinal;
                v.paso = 0;
                // Pasa el tiempo: la pantalla se oscurece y se aclara (§15.5).
                let mut m = vec![
                    Momento::Ver(MomentoPreparacion::Anochece),
                    Momento::Comentar("anochece".into()),
                ];
                m.extend(self.relato(v, false));
                m.extend(self.despues_del_relato(v));
                v.siguientes = m.into();
                self.siguiente(v)
            }
            (Pregunta::Hora, false) | (Pregunta::Retirarse, false) => self.siguiente(v),
            (Pregunta::SinPlan, true) => {
                // Todo por defecto: el camino básico, como siempre.
                v.eleccion = Eleccion::default();
                v.siguientes.clear();
                v.actual = Momento::Montaje;
                Ok(Fin::Sigue)
            }
            (Pregunta::SinPlan, false) => {
                v.siguientes.clear();
                v.actual = Momento::Globo;
                Ok(Fin::Sigue)
            }
            (Pregunta::Retirarse, true) => Ok(Fin::Retirarse),
        }
    }

    /// Aplica lo elegido, abre la frontera «preparación» y muestra el
    /// tablero.
    fn empezar_tras_preparacion(&mut self, v: &mut Vineta) -> Result<(), String> {
        let a = self.ataque.as_mut().ok_or("ataque ausente")?;
        let sin_alarma = v.sin_alarma(&a.motor);
        let llegada = a
            .motor
            .aplicar_preparacion(&mut v.azar, sin_alarma, &v.eleccion)
            .map_err(|e| format!("{e:?}"))?;
        a.registro.push_str(&super::registro_combate::preparacion(
            v.reconocimiento.as_ref(),
            &v.eleccion,
            llegada,
        ));
        self.vista = VistaSesion::Encuentro(ataque::vista(a, &self.contenido, &self.mundo));
        self.publicar_frontera_encuentro()?;
        Ok(())
    }

    /// Retirarse: se cancela el ataque, el grupo vuelve al mapa como estaba
    /// y pasa un día.
    fn retirarse_de_la_preparacion(&mut self) -> Result<(), String> {
        let un_dia = desert_tiger_core::TiempoAccion {
            duracion: Duracion::desde_dias(1),
            fraccion: FraccionDia::CERO,
        };
        self.limpiar_accion();
        crate::tiempo::confirmar(&mut self.mundo, &mut self.resto, un_dia)?;
        self.abrir_fechas(self.inicio, false, eventos_partida::Continuacion::AntesNpc)
    }
}

enum Fin {
    Sigue,
    Combate,
    Retirarse,
}

fn clave_pieza(p: desert_tiger_core::encuentros::PiezaEquipo) -> &'static str {
    use desert_tiger_core::encuentros::PiezaEquipo as P;
    match p {
        P::Arma(a) => a.clave(),
        P::Distancia(a) => a.clave(),
        P::Escudo(e) => e.clave(),
        P::Casco(c) => c.clave(),
        P::Armadura(a) => a.clave(),
    }
}

/// Lo que lleva cada uno del grupo al hablar fuera de un lugar civilizado:
/// el equipo de su clase, con el casco en la mano. En un lugar civilizado,
/// nada (van de civil).
pub(crate) fn equipo_al_hablar(
    m: &desert_tiger_core::Mundo,
    c: &crate::ContenidoValidado,
) -> Vec<(IdActor, crate::EquipoPuesto)> {
    let civilizado = m
        .lugar(m.ubicacion_grupo())
        .is_some_and(|l| l.caracteristicas().any(|c| c.como_str() == "civilizado"));
    if civilizado {
        return vec![];
    }
    let clases = &c.clases().nucleo;
    std::iter::once(m.actor_jugador())
        .chain(m.grupo().integrantes().iter().copied())
        .filter_map(|id| {
            let clase = clases.de_actor(m.actor(id)?.caracteristicas()).ok()?;
            let mut puesto = crate::EquipoPuesto::default();
            for pieza in piezas_de(&clases.equipo(clase)) {
                puesto.poner(pieza);
            }
            Some((id, puesto.al_hablar()))
        })
        .collect()
}

/// Lo que lleva cada uno mientras se ve un evento: el grupo, y quien habla.
/// Lo que el evento pide va primero; si no pide nada, queda lo de `siempre`.
pub(crate) fn equipo_en_evento(
    m: &desert_tiger_core::Mundo,
    c: &crate::ContenidoValidado,
    grupo: &[IdActor],
    siempre: &[(IdActor, crate::EquipoPuesto)],
    v: &crate::VistaEvento,
) -> Vec<(IdActor, crate::EquipoPuesto)> {
    let clases = &c.clases().nucleo;
    let mut salida = siempre.to_vec();
    for id in grupo.iter().copied().chain(v.hablante) {
        let Some(actor) = m.actor(id) else { continue };
        let mut clase = crate::EquipoPuesto::default();
        if let Ok(k) = clases.de_actor(actor.caracteristicas()) {
            piezas_de(&clases.equipo(k)).into_iter().for_each(|p| clase.poner(p));
        }
        // El que está preso, fuera del grupo, no lleva armas.
        let armado = grupo.contains(&id) || !m.preso(id);
        if let Some(puesto) = v.decorado.puesto(id, clase, armado) {
            salida.retain(|(a, _)| *a != id);
            salida.push((id, puesto));
        }
    }
    salida
}

/// Las piezas que lleva, en el orden en que se las pone: la armadura, el
/// casco, el escudo, la lanza y las armas del cinturón.
fn piezas_de(e: &Equipo) -> Vec<desert_tiger_core::encuentros::PiezaEquipo> {
    use desert_tiger_core::encuentros::PiezaEquipo as P;
    // Las armas: la secundaria, la de distancia y la principal. Cada una
    // toma la mano, salvo que haya un arma de guerra (`EquipoPuesto::poner`).
    e.armadura
        .map(P::Armadura)
        .into_iter()
        .chain(e.casco.map(P::Casco))
        .chain(e.escudo.map(P::Escudo))
        .chain(e.secundaria.map(P::Arma))
        .chain(e.distancia.map(P::Distancia))
        .chain(e.principal.map(P::Arma))
        .collect()
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use desert_tiger_core::encuentros::{Arma, Armadura, Casco, Escudo, PiezaEquipo as P};

    /// El montaje pone todas las piezas, también las de siempre, en el orden
    /// en que se las pone (contrato 22, §7).
    #[test]
    fn el_caballero_se_pone_todas_sus_piezas_en_orden() {
        let caballero = Equipo {
            principal: Some(Arma::Espada),
            secundaria: Some(Arma::Lanza),
            escudo: Some(Escudo::Mediano),
            casco: Some(Casco::Abierto),
            armadura: Some(Armadura::GambesonMalla),
            ..Default::default()
        };
        assert_eq!(
            piezas_de(&caballero),
            vec![
                P::Armadura(Armadura::GambesonMalla),
                P::Casco(Casco::Abierto),
                P::Escudo(Escudo::Mediano),
                P::Arma(Arma::Lanza),
                P::Arma(Arma::Espada),
            ]
        );
    }
}
