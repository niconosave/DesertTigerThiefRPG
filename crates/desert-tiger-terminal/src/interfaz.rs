use desert_tiger_app::{FormaBoca, VisibilidadTile};
use std::cell::Cell;
use std::collections::hash_map::DefaultHasher;
use std::collections::{BTreeSet, HashMap};
use std::hash::{Hash, Hasher};
use std::time::Duration;

use crate::animacion::{PASO_ANIMACION, PASO_FOGATA, RelojVisual};
use crate::audio::{AmbienteSonoro, AvisoAudio, PasoCombate, SonidoCombate, Timbre};

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, MouseButton, MouseEvent, MouseEventKind};
use desert_tiger_app::{
    AccionDisponible, ArteLugar, CausaIndisponibilidad, EntradaResumenNpc, ErrorIntencion,
    GraficoRetrato, IdActor, IdLugar, IntencionFrontend, Partida, RetratoActor, VistaActor,
    VistaDecision, VistaFragmento, VistaLugar, VistaMundo, VistaSesion,
};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Color;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use crate::recursos::RecursosVisuales;

#[cfg(test)]
use crate::{dibujo_caracteres::color_retrato, recursos::NEGRO_PURO};
#[cfg(test)]
use desert_tiger_app::ColorRetrato;

const ANCHO_MINIMO: u16 = 80;
const ALTO_MINIMO: u16 = 24;
const ANCHO_TEXTO_VINETA: usize = 66;
const LINEAS_POR_PAGINA: usize = 8;
const OPCIONES_POR_PAGINA: usize = 1;

#[derive(Clone)]
enum ModoLocal {
    Normal,
    Seleccion { destinos: Vec<IdLugar>, foco: usize },
}

pub(crate) struct Interfaz {
    partida: Partida,
    transcurrido_espera: Duration,
    campamento_suspendido: Option<crate::campamento::EstadoCampamento>,
    area_retratos_mapa: Cell<Option<Rect>>,
    vista: VistaSesion,
    ultima_vista_mundo: VistaMundo,
    retratos: HashMap<IdActor, RetratoActor>,
    modo: ModoLocal,
    planificacion: crate::planificacion_rutas::EstadoPlanificacion,
    menu_desarrollo: bool,
    foco_desarrollo: usize,
    mostrar_conexiones: bool,
    mostrar_mapa_completo: bool,
    inspector: crate::desarrollo::InspectorCoordenadas,
    geometria_mapa: Cell<Option<GeometriaMapa>>,
    tamano_terminal: Cell<(u16, u16)>,
    confirmar_salida: bool,
    salir: bool,
    error_recuperable: Option<String>,
    mostrar_detalle: bool,
    pagina: usize,
    area_dialogo: Cell<Rect>,
    /// El montaje de la viñeta: (id, paso) que se muestra y el paso del
    /// reloj en que empezó, para sacar las piezas de la mesa de a una.
    inicio_montaje: Cell<Option<(u64, u64, usize)>>,
    /// Cuándo empezó a anochecer en la viñeta: (id, paso, ms).
    inicio_anochece: Cell<Option<(u64, u64, u64)>>,
    /// La frase que se está diciendo: quién, una huella del texto y el
    /// instante en que empezó, para mover la boca (PLAN-2026-104).
    frase_hablada: Cell<Option<(IdActor, u64, u64)>>,
    /// La última sílaba que sonó: la frase y el dibujo de la boca.
    ultima_silaba: Option<(u64, u64)>,
    foco_evento: usize,
    pagina_antes_detalle: usize,
    reloj: RelojVisual,
    /// Mueve el agua del combate; se detiene con la pausa del jugador.
    reloj_agua: RelojVisual,
    trafico_maritimo: crate::trafico_decorativo::TraficoDecorativo,
    trafico_terrestre: crate::trafico_decorativo::TraficoDecorativo,
    campamento: Option<crate::campamento::EstadoCampamento>,
    musica: crate::musica_campamento::MusicaCampamento,
    seleccion_objeto: bool,
    seleccion_rescate: bool,
    objetivos_ataque: Option<(Vec<crate::encuentro::ObjetivoSeleccion>, usize)>,
    pausa_encuentro: bool,
    omitir_encuentro: bool,
    reloj_encuentro: Duration,
    intervalo_encuentro: Duration,
    /// Pausa del encuadre del último pulso, ya escalada por la velocidad.
    pausa_encuadre: Duration,
    capa_peligro: bool,
    /// Sonidos del combate aún no entregados al audio.
    sonidos_combate: Vec<SonidoCombate>,
    /// Pasos que se oyen ahora en el combate.
    paso_combate: PasoCombate,
    /// Vista y momento del pulso ya sonados: (encuentro, paso, anunciado) y
    /// la etapa (0 el anuncio, k+1 el efecto k, `usize::MAX` el resto).
    sonado: Option<((u64, u64, bool), Option<usize>)>,
    /// Cómo se movía cada bando (grupo, banda) en la vista anterior.
    pasos_bandos: [desert_tiger_app::PasoVisible; 2],
    /// Dónde estaba cada ficha en la vista anterior, para oír a quien se movió.
    posiciones: Vec<(usize, (u16, u16, u16))>,
    /// Quienes llegaron caminando o corriendo a la vista actual.
    andan: PasoCombate,
    /// Carpeta del registro de desarrollo de encuentros; `None` lo desactiva.
    carpeta_registros: Option<std::path::PathBuf>,
    archivos_registro: HashMap<u64, std::path::PathBuf>,
    altura_corte: Cell<u16>,
    encuentro_vista_id: Cell<Option<u64>>,
    camara_encuentro: Cell<Option<(u16, u16)>>,
    corte_manual: Cell<bool>,
    aviso_audio: Option<AvisoAudio>,
    aviso_audio_mostrado: Cell<bool>,
}

impl Interfaz {
    pub(crate) fn nueva(partida: Partida) -> Result<Self, String> {
        let vista = partida.vista();
        let mundo = &partida.mundo_visible();
        let ultima_vista_mundo = mundo.clone();
        let trafico_maritimo = crate::barcos::crear(mundo);
        let trafico_terrestre = crate::caravanas::crear(mundo);
        Ok(Self {
            partida,
            transcurrido_espera: Duration::ZERO,
            campamento_suspendido: None,
            area_retratos_mapa: Cell::new(None),
            vista,
            ultima_vista_mundo,
            retratos: HashMap::new(),
            modo: ModoLocal::Normal,
            planificacion: crate::planificacion_rutas::EstadoPlanificacion::default(),
            menu_desarrollo: false,
            foco_desarrollo: 0,
            mostrar_conexiones: false,
            mostrar_mapa_completo: false,
            inspector: crate::desarrollo::InspectorCoordenadas::default(),
            geometria_mapa: Cell::new(None),
            tamano_terminal: Cell::new((ANCHO_MINIMO, ALTO_MINIMO)),
            confirmar_salida: false,
            salir: false,
            error_recuperable: None,
            mostrar_detalle: false,
            pagina: 0,
            area_dialogo: Cell::new(Rect::new(0, 0, 40, 8)),
            inicio_montaje: Cell::new(None),
            inicio_anochece: Cell::new(None),
            frase_hablada: Cell::new(None),
            ultima_silaba: None,
            foco_evento: 0,
            pagina_antes_detalle: 0,
            reloj: RelojVisual::default(),
            reloj_agua: RelojVisual::default(),
            trafico_maritimo,
            trafico_terrestre,
            campamento: None,
            musica: crate::musica_campamento::MusicaCampamento::default(),
            objetivos_ataque: None,
            seleccion_objeto: false,
            seleccion_rescate: false,
            pausa_encuentro: true,
            omitir_encuentro: false,
            reloj_encuentro: Duration::ZERO,
            intervalo_encuentro: crate::encuentro::INTERVALO_BASE,
            pausa_encuadre: Duration::ZERO,
            capa_peligro: false,
            sonidos_combate: vec![],
            paso_combate: PasoCombate::default(),
            sonado: None,
            pasos_bandos: Default::default(),
            posiciones: Vec::new(),
            andan: PasoCombate::default(),
            carpeta_registros: None,
            archivos_registro: HashMap::new(),
            altura_corte: Cell::new(2),
            encuentro_vista_id: Cell::new(None),
            camara_encuentro: Cell::new(None),
            corte_manual: Cell::new(false),
            aviso_audio: None,
            aviso_audio_mostrado: Cell::new(false),
        })
    }

    pub(crate) fn con_retratos(mut self, retratos: HashMap<IdActor, RetratoActor>) -> Self {
        self.retratos = retratos;
        self.aplicar_retratos();
        self
    }

    fn aplicar_retratos(&mut self) {
        let disponible = match &mut self.vista {
            VistaSesion::Disponible(mundo) => Some(mundo),
            _ => None,
        };
        for mundo in std::iter::once(&mut self.ultima_vista_mundo).chain(disponible) {
            for actor in mundo
                .companeros
                .iter_mut()
                .chain(std::iter::once(&mut mundo.jugador))
            {
                if let Some(retrato) = self.retratos.get(&actor.id) {
                    actor.retrato = retrato.clone();
                }
            }
        }
    }

    pub(crate) fn debe_salir(&self) -> bool {
        self.salir
    }

    pub(crate) fn capturar_mouse(&self) -> bool {
        self.inspector.activo
            && !self.confirmar_salida
            && !self.salir
            && matches!(
                self.vista,
                VistaSesion::Disponible(_) | VistaSesion::EsperandoOrdenes(_)
            )
    }

    pub(crate) fn invalidar_geometria_mouse(&mut self) {
        self.geometria_mapa.set(None);
        self.inspector.puntero = None;
    }

    fn coordenada_bajo_mouse(&self) -> Option<desert_tiger_app::CoordenadaMapa> {
        let (x, y) = self.inspector.puntero?;
        let geometria = self.geometria_mapa.get()?;
        let sobre_retrato = disposicion_retratos(
            &self.ultima_vista_mundo,
            self.area_retratos_mapa.get().unwrap_or(geometria.area),
        )
        .any(|(actor, rx, ry)| {
            let base = actor.retrato.base();
            let ancho = i64::try_from(base.ancho()).unwrap_or(i64::MAX);
            let alto = i64::try_from(base.alto()).unwrap_or(i64::MAX);
            (rx..rx.saturating_add(ancho)).contains(&i64::from(x))
                && (ry..ry.saturating_add(alto)).contains(&i64::from(y))
        });
        if sobre_retrato {
            None
        } else {
            geometria.a_mapa(x, y)
        }
    }

    fn coordenada_inspeccion(&self) -> Option<desert_tiger_app::CoordenadaMapa> {
        if !self.capturar_mouse() || self.menu_desarrollo {
            return None;
        }
        self.inspector
            .fijada
            .or_else(|| self.coordenada_bajo_mouse())
    }

    pub(crate) fn manejar_mouse(&mut self, evento: MouseEvent) {
        if !self.capturar_mouse() || self.menu_desarrollo {
            return;
        }
        if self.aviso_audio_mostrado.replace(false) {
            self.aviso_audio = None;
        }
        self.inspector.puntero = Some((evento.column, evento.row));
        match evento.kind {
            MouseEventKind::Down(MouseButton::Left) => {
                if let Some(coordenada) = self.coordenada_bajo_mouse() {
                    self.inspector.fijada = Some(coordenada);
                }
            }
            MouseEventKind::Down(MouseButton::Right) => self.inspector.fijada = None,
            _ => {}
        }
    }

    pub(crate) fn ambiente_sonoro(&self) -> AmbienteSonoro {
        if self.salir || matches!(self.vista, VistaSesion::Fatal(_)) {
            return AmbienteSonoro::SILENCIO;
        }
        let lugar = match &self.vista {
            VistaSesion::PresentandoAccion(f) => f.progreso.lugar_confirmado,
            VistaSesion::EsperandoDecision(d) => d.progreso.lugar_confirmado,
            _ => self.ultima_vista_mundo.lugar_jugador,
        };
        AmbienteSonoro::del_lugar(
            &self.ultima_vista_mundo,
            lugar,
            matches!(self.vista, VistaSesion::Acampando(_))
                || matches!(&self.vista,VistaSesion::PresentandoAccion(f) if f.fogata_encendida),
        )
    }

    pub(crate) fn actualizar_musica(
        &mut self,
        ahora: Duration,
        progreso: Option<crate::musica_campamento::ProgresoMusica>,
        disponible: bool,
        ajustes: Option<crate::musica_campamento::AgendaMusica>,
    ) {
        use crate::musica_campamento::candidatos;
        if (ajustes.is_none() || !disponible)
            && let Some(campamento) = &self.campamento
        {
            self.musica.modo = campamento.modo_musica;
        }
        if let (VistaSesion::Acampando(vista), Some(ajustes)) = (&self.vista, ajustes)
            && disponible
            && !self.salir
        {
            if let Some(campamento) = &self.campamento {
                self.musica
                    .cambiar_modo(campamento.modo_musica, ahora, ajustes);
            }
            if self.musica.campamento() != Some(vista.id) {
                self.musica
                    .abrir(vista.id, candidatos(&self.partida, vista), ahora, ajustes);
            }
            self.musica
                .actualizar(ahora, progreso, self.confirmar_salida, ajustes);
        } else {
            self.musica.cancelar();
        }
        if let Some(campamento) = &mut self.campamento {
            campamento.musica = self.musica.notas();
            campamento.estado_musica =
                if campamento.modo_musica == crate::musica_campamento::ModoMusica::Silencio {
                    "Música desactivada".into()
                } else if !disponible {
                    "Audio no disponible".into()
                } else if ajustes.is_none() {
                    "Música aún no disponible: preparando las canciones o revisando el audio".into()
                } else if let Some(notas) = self.musica.notas() {
                    format!(
                        "{} está tocando",
                        self.ultima_vista_mundo
                            .companeros
                            .iter()
                            .chain(std::iter::once(&self.ultima_vista_mundo.jugador))
                            .find(|a| a.id == notas.actor)
                            .map(|a| a.nombre.as_str())
                            .unwrap_or("Un compañero")
                    )
                } else if self.musica.solicitud() != 0 {
                    "Iniciando la música…".into()
                } else if let VistaSesion::Acampando(vista) = &self.vista {
                    if candidatos(&self.partida, vista).is_empty() {
                        "No hay músicos disponibles en el grupo".into()
                    } else {
                        "Un músico tocará cuando llegue el momento".into()
                    }
                } else {
                    String::new()
                };
        }
    }
    pub(crate) fn solicitud_musica(&self) -> u32 {
        self.musica.solicitud()
    }

    pub(crate) fn recibir_aviso_audio(&mut self, aviso: AvisoAudio) {
        if self.aviso_audio.is_none() {
            self.aviso_audio = Some(aviso);
            self.aviso_audio_mostrado.set(false);
        }
    }

    fn aviso_audio_visible(&self) -> bool {
        self.aviso_audio.is_some()
            && !self.menu_desarrollo
            && !self.confirmar_salida
            && self.error_recuperable.is_none()
            && matches!(self.modo, ModoLocal::Normal)
            && matches!(
                self.vista,
                VistaSesion::Disponible(_) | VistaSesion::Acampando(_)
            )
    }

    pub(crate) fn diagnostico_fatal(&self) -> Option<String> {
        match &self.vista {
            VistaSesion::Fatal(fatal) => Some(fatal.mensaje.clone()),
            _ => None,
        }
    }

    pub(crate) fn avanzar_espera(&mut self) {
        if self.menu_desarrollo || self.confirmar_salida || self.salir {
            self.transcurrido_espera = Duration::ZERO;
            return;
        }
        match self.vista.clone() {
            VistaSesion::ProcesandoCierre { token } => {
                self.enviar(IntencionFrontend::ContinuarCierre { token })
            }
            VistaSesion::EsperandoOrdenes(v)
                if self.transcurrido_espera >= Duration::from_millis(250) =>
            {
                self.transcurrido_espera = Duration::ZERO;
                self.enviar(IntencionFrontend::AvanzarEspera {
                    espera: v.id,
                    intervalo: v.intervalo,
                });
            }
            _ => {}
        }
    }
    /// Lo que dura un pulso: los de una carrera pasan al doble de rápido.
    fn intervalo_pulso(&self, v: &desert_tiger_app::VistaEncuentro) -> Duration {
        if v.ritmo == desert_tiger_app::RitmoPulso::Carrera {
            self.intervalo_encuentro / 2
        } else {
            self.intervalo_encuentro
        }
    }
    pub(crate) fn avanzar_animacion(&mut self, transcurrido: Duration) {
        if !(matches!(self.vista, VistaSesion::Encuentro(_)) && self.pausa_encuentro) {
            self.reloj_agua.avanzar(transcurrido);
        }
        if let VistaSesion::Encuentro(v) = self.vista.clone()
            && self.tamano_terminal.get().0 >= 20
            && self.tamano_terminal.get().1 >= 8
            && !self.confirmar_salida
            && !self.pausa_encuentro
            && !self.mostrar_detalle
            && !v.finalizado
        {
            // Una decisión espera a que se vea el pulso que la trajo (la
            // alarma, el golpe): el reloj sigue hasta el final de la
            // presentación y no pide otro pulso. Omitir se corta: hay que
            // mirar.
            if v.decision.is_some() {
                self.omitir_encuentro = false;
                self.reloj_encuentro += transcurrido;
                self.marcar_sonidos();
                if !self.confirmar_salida {
                    self.reloj.avanzar(transcurrido);
                }
                return;
            }
            self.reloj_encuentro += transcurrido;
            // La pausa del encuadre demora el próximo pulso sin consumir ninguno.
            if self.omitir_encuentro
                || self.reloj_encuentro >= self.intervalo_pulso(&v) + self.pausa_encuadre
            {
                self.reloj_encuentro = Duration::ZERO;
                self.enviar(IntencionFrontend::AvanzarEncuentro {
                    id: v.id,
                    paso: v.paso,
                });
            }
        }
        if matches!(self.vista, VistaSesion::EsperandoOrdenes(_))
            && !self.confirmar_salida
            && !self.menu_desarrollo
        {
            self.transcurrido_espera = self.transcurrido_espera.saturating_add(transcurrido);
        } else {
            self.transcurrido_espera = Duration::ZERO;
        }
        if !self.confirmar_salida {
            self.reloj.avanzar(transcurrido);
        }
        self.marcar_sonidos();
    }

    /// Sonidos del combate, cada uno al entrar en su momento: el equipo de
    /// los que acometen con el anuncio, las hojas que chocan sin herir al
    /// terminar el anuncio, y cada efecto en su foco. Los pasos se oyen solo
    /// mientras el tablero se mueve.
    fn marcar_sonidos(&mut self) {
        use crate::encuentro::Momento;
        use desert_tiger_app::{ClaseEfecto, GravedadHerida, PasoVisible};
        let VistaSesion::Encuentro(v) = &self.vista else {
            self.paso_combate = PasoCombate::default();
            self.sonado = None;
            self.pasos_bandos = Default::default();
            self.posiciones.clear();
            return;
        };
        let detenido = self.pausa_encuentro
            || self.mostrar_detalle
            || self.confirmar_salida
            || v.finalizado
            || self.decision_a_la_vista(v);
        if self.omitir_encuentro {
            self.paso_combate = PasoCombate::default();
            return;
        }
        let clave = (v.id, v.paso, v.anunciado);
        if self.sonado.map(|(c, _)| c) != Some(clave) {
            if self.sonado.is_some_and(|((id, ..), _)| id != v.id) {
                self.posiciones.clear();
            }
            self.sonado = Some((clave, None));
            for (k, aliado) in [true, false].into_iter().enumerate() {
                let paso = v
                    .comportamientos
                    .iter()
                    .find(|c| c.aliado == aliado)
                    .map_or(PasoVisible::Quieto, |c| c.paso);
                if paso == PasoVisible::Carrera && self.pasos_bandos[k] != PasoVisible::Carrera {
                    self.sonidos_combate.push(SonidoCombate::Acometida);
                }
                self.pasos_bandos[k] = paso;
            }
            // El chapoteo y el raspón de quien trepa suenan al llegar la vista
            // del pulso: nadar y trepar no son focos, así que no hay etapa de
            // efectos que los dispare. Suenan una vez por pulso, aunque sean
            // varios.
            let mut nadan = false;
            let mut trepa = None;
            // Quien nada, trepa o salta no da pasos: tiene su propio sonido.
            let mut sin_pasos = Vec::new();
            for e in &v.efectos {
                match e.clase {
                    ClaseEfecto::Nado { nadador, .. } => {
                        nadan = true;
                        sin_pasos.push(nadador);
                    }
                    ClaseEfecto::Trepa { trepador, .. } => {
                        trepa.get_or_insert(trepador);
                        sin_pasos.push(trepador);
                    }
                    ClaseEfecto::Salto { saltador, .. } => sin_pasos.push(saltador),
                    _ => {}
                }
            }
            if nadan {
                self.sonidos_combate.push(SonidoCombate::Nado);
            }
            if let Some(id) = trepa {
                self.sonidos_combate
                    .push(SonidoCombate::Trepa(timbre_de(v, id)));
            }
            self.andan = andan(&v.fichas, &self.posiciones, self.pasos_bandos, &sin_pasos);
            self.posiciones = v.fichas.iter().map(|f| (f.id, (f.x, f.y, f.z))).collect();
        }
        let momento = crate::encuentro::momento(v, self.reloj_encuentro, self.intervalo_encuentro);
        let etapa = match momento {
            Momento::Encuadre => 0,
            Momento::Efecto { hasta, .. } => hasta,
            Momento::Resto => usize::MAX,
        };
        let anterior = self.sonado.and_then(|(_, e)| e);
        if anterior != Some(etapa) {
            if etapa > 0 && anterior.is_none_or(|e| e == 0) {
                let fallos = v.fichas.iter().filter(|f| f.impacto == Some(false)).count();
                for _ in 0..fallos.min(3) {
                    self.sonidos_combate.push(SonidoCombate::Choque);
                }
            }
            let enfocados = match momento {
                Momento::Efecto { desde, hasta, .. } => v.efectos.get(desde..hasta),
                _ => None,
            };
            for e in enfocados.unwrap_or_default() {
                // Suena la garganta de quien se queja o hace la fuerza.
                let timbre = |id: usize| timbre_de(v, id);
                let sonido = match e.clase {
                    // La chispa del choque todavía no suena (etapa de sonidos).
                    ClaseEfecto::Choque { .. } => None,
                    ClaseEfecto::Herida {
                        herido, gravedad, ..
                    } => Some(match gravedad {
                        GravedadHerida::Herida => SonidoCombate::Herida(timbre(herido)),
                        GravedadHerida::Caida => SonidoCombate::Caida(timbre(herido)),
                        GravedadHerida::Muerte => SonidoCombate::Muerte(timbre(herido)),
                    }),
                    ClaseEfecto::Salto {
                        saltador, al_agua, ..
                    } => Some(if al_agua {
                        SonidoCombate::SaltoAlAgua(timbre(saltador))
                    } else {
                        SonidoCombate::Salto(timbre(saltador))
                    }),
                    // Nadar y trepar no son focos: ya sonaron al llegar la
                    // vista del pulso.
                    ClaseEfecto::Nado { .. } | ClaseEfecto::Trepa { .. } => None,
                    ClaseEfecto::Empuje { por, .. } => Some(SonidoCombate::Empuje(timbre(por))),
                    ClaseEfecto::Levanta { por, .. } => Some(SonidoCombate::Levanta(timbre(por))),
                    ClaseEfecto::Libera { liberado, .. } => {
                        Some(SonidoCombate::Libera(timbre(liberado)))
                    }
                    ClaseEfecto::Oye { guardia, .. } => Some(SonidoCombate::Oye(timbre(guardia))),
                    ClaseEfecto::Alarma { guardia, .. } | ClaseEfecto::Grito { guardia, .. } => {
                        Some(SonidoCombate::Alarma(timbre(guardia)))
                    }
                    // El paso en silencio no suena; si lo oye, se sobresalta.
                    ClaseEfecto::Sigilo { .. } => None,
                    ClaseEfecto::Pisada { guardia, oida, .. } => {
                        oida.then(|| SonidoCombate::Oye(timbre(guardia)))
                    }
                    // El escudo y la salvación todavía no suenan (contrato 18, §7).
                    ClaseEfecto::Escudo { .. } | ClaseEfecto::Salvado { .. } => None,
                    // El tiro todavía no suena (contrato 23, §8).
                    ClaseEfecto::Tiro { .. } => None,
                    // La puerta con llave: la ganzúa o el esfuerzo mientras
                    // no se sabe; después, lo que se abre, se rompe o aguanta.
                    // La cerradura que no cede no suena.
                    ClaseEfecto::IntentoPuerta { ficha, accion, .. } => Some(match accion {
                        desert_tiger_app::AccionPuerta::Ganzua => SonidoCombate::Ganzua,
                        desert_tiger_app::AccionPuerta::Golpe => {
                            SonidoCombate::Esfuerzo(timbre(ficha))
                        }
                    }),
                    ClaseEfecto::PuertaCede {
                        accion, abierta, ..
                    } => match (accion, abierta) {
                        (desert_tiger_app::AccionPuerta::Ganzua, true) => {
                            Some(SonidoCombate::PuertaAbre)
                        }
                        (desert_tiger_app::AccionPuerta::Ganzua, false) => None,
                        (desert_tiger_app::AccionPuerta::Golpe, true) => {
                            Some(SonidoCombate::PuertaRota)
                        }
                        (desert_tiger_app::AccionPuerta::Golpe, false) => {
                            Some(SonidoCombate::GolpeSordo)
                        }
                    },
                };
                self.sonidos_combate.extend(sonido);
            }
            self.sonado = Some((clave, Some(etapa)));
        }
        self.paso_combate = if detenido || momento != Momento::Resto {
            PasoCombate::default()
        } else {
            self.andan
        };
    }

    pub(crate) fn tomar_sonidos_combate(&mut self) -> Vec<SonidoCombate> {
        if let Some(silaba) = self.silaba_nueva() {
            self.sonidos_combate.push(silaba);
        }
        std::mem::take(&mut self.sonidos_combate)
    }

    pub(crate) fn paso_combate(&self) -> PasoCombate {
        self.paso_combate
    }

    pub(crate) fn espera_animacion(&self, recursos: &RecursosVisuales) -> Duration {
        if self.confirmar_salida {
            return PASO_ANIMACION;
        }
        if let VistaSesion::Encuentro(v) = &self.vista
            && !self.pausa_encuentro
        {
            // Mientras se animan los efectos, cada fotograma se dibuja a tiempo.
            let paso = match crate::encuentro::momento(
                v,
                self.reloj_encuentro,
                self.intervalo_encuentro,
            ) {
                crate::encuentro::Momento::Efecto { .. } => {
                    crate::encuentro::paso_efecto(self.intervalo_encuentro)
                }
                _ => PASO_ANIMACION,
            };
            return if v.decision.is_some() {
                // Con una decisión no se pide otro pulso: se espera al final
                // de la presentación y después, a la tecla. Nunca cero: con
                // espera cero no se lee el teclado.
                match self.pausa_encuadre.saturating_sub(self.reloj_encuentro) {
                    Duration::ZERO => PASO_ANIMACION,
                    resta => resta.min(paso),
                }
            } else if self.omitir_encuentro {
                Duration::from_millis(1)
            } else {
                (self.intervalo_encuentro + self.pausa_encuadre)
                    .saturating_sub(self.reloj_encuentro)
                    .min(paso)
            };
        }
        let intervalo = if self.boca_en_movimiento()
            || self.luz_anochece().is_some()
            || self.campamento.is_some()
                && (recursos.efecto_fogata.is_some() || self.musica.notas().is_some())
        {
            PASO_FOGATA
        } else {
            PASO_ANIMACION
        };
        self.reloj.hasta_siguiente(intervalo)
    }

    pub(crate) fn manejar_tecla(&mut self, evento: KeyEvent) {
        if evento.kind != KeyEventKind::Press {
            return;
        }
        self.geometria_mapa.set(None);
        self.transcurrido_espera = Duration::ZERO;
        if self.aviso_audio_mostrado.replace(false) {
            self.aviso_audio = None;
        }
        if self.confirmar_salida {
            match normalizar_letra(evento.code) {
                Some('s') => self.salir = true,
                Some('n') => self.confirmar_salida = false,
                _ if evento.code == KeyCode::Esc => self.confirmar_salida = false,
                _ => {}
            }
            return;
        }
        if normalizar_letra(evento.code) == Some('q') {
            self.confirmar_salida = true;
            self.inspector.puntero = None;
            return;
        }
        if evento.code == KeyCode::Esc
            && !self.menu_desarrollo
            && let Some(espera) = self.partida.espera_activa()
        {
            self.enviar(IntencionFrontend::CancelarEspera { espera });
            return;
        }
        if matches!(evento.code, KeyCode::Char('[' | ']' | 'c' | 'C')) {
            let encuentro = match &self.vista {
                VistaSesion::Encuentro(v) => Some(v.clone()),
                _ => self.partida.encuentro_suspendido(),
            };
            if let Some(v) = encuentro {
                self.preparar_vista_encuentro(&v);
                match evento.code {
                    KeyCode::Char('[') => {
                        self.altura_corte
                            .set(self.altura_corte.get().saturating_sub(1));
                        self.corte_manual.set(true);
                    }
                    KeyCode::Char(']') => {
                        self.altura_corte.set(
                            self.altura_corte
                                .get()
                                .saturating_add(1)
                                .min(v.altura.saturating_sub(1)),
                        );
                        self.corte_manual.set(true);
                    }
                    _ => {
                        self.corte_manual.set(false);
                        self.preparar_vista_encuentro(&v);
                    }
                }
                return;
            }
        }
        if let Some(v) = self.evento().cloned() {
            let paginas = self.paginas_evento(&v);
            match evento.code {
                KeyCode::Char('d' | 'D') if v.detalle.is_some() => {
                    self.mostrar_detalle = !self.mostrar_detalle;
                    self.pagina = 0;
                }
                KeyCode::Left => self.pagina = self.pagina.saturating_sub(1),
                KeyCode::Right => {
                    self.pagina = (self.pagina + 1).min(paginas.len().saturating_sub(1))
                }
                // Las opciones se ven, y se recorren, en la última página.
                KeyCode::Up if self.eligiendo_evento(&v) => {
                    self.foco_evento = self.foco_evento.saturating_sub(1)
                }
                KeyCode::Down if self.eligiendo_evento(&v) => {
                    self.foco_evento =
                        (self.foco_evento + 1).min(v.opciones.len().saturating_sub(1))
                }
                KeyCode::Enter if self.pagina + 1 < paginas.len() => self.pagina += 1,
                KeyCode::Enter if !self.mostrar_detalle => {
                    let intencion = if let Some(o) = v.opciones.get(self.foco_evento) {
                        IntencionFrontend::ResponderEvento {
                            presentacion: v.id,
                            opcion: o.id,
                        }
                    } else {
                        IntencionFrontend::ContinuarEvento { presentacion: v.id }
                    };
                    self.enviar(intencion);
                }
                _ => {}
            }
            return;
        }
        if self.menu_desarrollo {
            match evento.code {
                KeyCode::Enter | KeyCode::Char(' ') => {
                    if self.foco_desarrollo == 0 {
                        self.mostrar_conexiones = !self.mostrar_conexiones;
                    } else if self.foco_desarrollo == 1 {
                        self.inspector.alternar();
                    } else if self.foco_desarrollo == 2 {
                        self.mostrar_mapa_completo = !self.mostrar_mapa_completo;
                    } else if self.foco_desarrollo == 3 {
                        self.partida.alternar_invulnerables();
                    } else if self.foco_desarrollo == 4 {
                        self.partida.cambiar_escenario_forzado(false);
                    } else {
                        self.partida.cambiar_franja_forzada(false);
                    }
                }
                KeyCode::Left | KeyCode::Right => {
                    let atras = evento.code == KeyCode::Left;
                    if self.foco_desarrollo == 5 {
                        self.partida.cambiar_franja_forzada(atras);
                    } else {
                        self.foco_desarrollo = 4;
                        self.partida.cambiar_escenario_forzado(atras);
                    }
                }
                KeyCode::Up => self.foco_desarrollo = self.foco_desarrollo.saturating_sub(1),
                KeyCode::Down => self.foco_desarrollo = (self.foco_desarrollo + 1).min(5),
                KeyCode::Esc => self.menu_desarrollo = false,
                _ => match normalizar_letra(evento.code) {
                    Some('c') => {
                        self.foco_desarrollo = 0;
                        self.mostrar_conexiones = !self.mostrar_conexiones;
                    }
                    Some('i') => {
                        self.foco_desarrollo = 1;
                        self.inspector.alternar();
                    }
                    Some('m') => {
                        self.foco_desarrollo = 2;
                        self.mostrar_mapa_completo = !self.mostrar_mapa_completo;
                    }
                    Some('g') => {
                        self.foco_desarrollo = 3;
                        self.partida.alternar_invulnerables();
                    }
                    Some('e') => {
                        self.foco_desarrollo = 4;
                        self.partida.cambiar_escenario_forzado(false);
                    }
                    Some('h') => {
                        self.foco_desarrollo = 5;
                        self.partida.cambiar_franja_forzada(false);
                    }
                    Some('d') => self.menu_desarrollo = false,
                    _ => {}
                },
            }
            return;
        }
        if normalizar_letra(evento.code) == Some('d')
            && matches!(
                self.vista,
                VistaSesion::Disponible(_) | VistaSesion::EsperandoOrdenes(_)
            )
        {
            self.menu_desarrollo = true;
            self.foco_desarrollo = 0;
            self.inspector.puntero = None;
            return;
        }
        if let VistaSesion::Encuentro(v) = self.vista.clone() {
            match evento.code {
                KeyCode::Enter if v.finalizado => self.enviar(IntencionFrontend::CerrarEncuentro {
                    id: v.id,
                    paso: v.paso,
                }),
                // Las decisiones las ofrece el plan: Enter toma la opción por
                // defecto y los dígitos eligen por número.
                // Antes de que termine de verse el pulso, Enter lo adelanta
                // hasta la decisión.
                KeyCode::Enter if v.decision.is_some() && !self.decision_a_la_vista(&v) => {
                    self.reloj_encuentro = self.pausa_encuadre;
                    self.pausa_encuentro = false;
                }
                KeyCode::Enter if v.decision.is_some() => {
                    let opcion = v.decision.as_ref().map_or(0, |d| d.por_defecto);
                    self.enviar(IntencionFrontend::ElegirEncuentro {
                        id: v.id,
                        paso: v.paso,
                        opcion,
                    });
                    self.pausa_encuentro = false;
                }
                KeyCode::Char(c @ '1'..='9')
                    if self.decision_a_la_vista(&v)
                        && v.decision
                            .as_ref()
                            .is_some_and(|d| (c as usize - '1' as usize) < d.opciones.len()) =>
                {
                    self.enviar(IntencionFrontend::ElegirEncuentro {
                        id: v.id,
                        paso: v.paso,
                        opcion: c as usize - '1' as usize,
                    });
                    self.pausa_encuentro = false;
                }
                KeyCode::Enter | KeyCode::Char(' ') => self.pausa_encuentro = !self.pausa_encuentro,
                KeyCode::Char('d' | 'D') => {
                    self.mostrar_detalle = !self.mostrar_detalle;
                    self.pausa_encuentro = true;
                }
                KeyCode::Char('s' | 'S') => {
                    self.omitir_encuentro = true;
                    self.pausa_encuentro = false;
                    self.mostrar_detalle = false;
                }
                KeyCode::Char('+') => {
                    self.intervalo_encuentro = self
                        .intervalo_encuentro
                        .div_f32(2.0)
                        .max(Duration::from_millis(40));
                    self.pausa_encuadre =
                        crate::encuentro::pausa_encuadre(&v, self.intervalo_encuentro);
                }
                KeyCode::Char('-') => {
                    self.intervalo_encuentro =
                        (self.intervalo_encuentro * 2).min(Duration::from_secs(2));
                    self.pausa_encuadre =
                        crate::encuentro::pausa_encuadre(&v, self.intervalo_encuentro);
                }
                KeyCode::Char('t' | 'T') => self.capa_peligro = !self.capa_peligro,
                _ => {}
            }
            return;
        }
        if let Some((opciones, foco)) = &mut self.objetivos_ataque {
            match evento.code {
                KeyCode::Esc => self.objetivos_ataque = None,
                KeyCode::Up => *foco = foco.saturating_sub(1),
                KeyCode::Down => *foco = (*foco + 1).min(opciones.len().saturating_sub(1)),
                KeyCode::Enter => {
                    if let Some(o) = opciones.get(*foco) {
                        let elegido = o.clone();
                        self.objetivos_ataque = None;
                        self.pausa_encuentro = true;
                        self.omitir_encuentro = false;
                        self.reloj_encuentro = Duration::ZERO;
                        let intencion = match elegido {
                            crate::encuentro::ObjetivoSeleccion::Objeto(o) => {
                                IntencionFrontend::ComenzarRecuperacion { objetivo: o.objeto }
                            }
                            crate::encuentro::ObjetivoSeleccion::Actor(a)
                                if self.seleccion_rescate =>
                            {
                                IntencionFrontend::ComenzarRescate { objetivo: a.actor }
                            }
                            crate::encuentro::ObjetivoSeleccion::Actor(a) => {
                                IntencionFrontend::ComenzarAtaque { objetivo: a.actor }
                            }
                        };
                        self.enviar(intencion);
                    }
                }
                _ => {}
            }
            return;
        }
        if matches!(normalizar_letra(evento.code), Some('t' | 'r'))
            && matches!(self.vista, VistaSesion::Disponible(_))
        {
            self.seleccion_rescate = normalizar_letra(evento.code) == Some('r');
            let mut opciones = Vec::new();
            for accion in &self.ultima_vista_mundo.acciones {
                match accion {
                    AccionDisponible::Atacar { objetivos } if !self.seleccion_rescate => {
                        opciones.extend(
                            objetivos
                                .iter()
                                .cloned()
                                .map(crate::encuentro::ObjetivoSeleccion::Actor),
                        );
                    }
                    AccionDisponible::Rescatar { objetivos } if self.seleccion_rescate => {
                        opciones.extend(
                            objetivos
                                .iter()
                                .cloned()
                                .map(crate::encuentro::ObjetivoSeleccion::Actor),
                        );
                    }
                    AccionDisponible::Recuperar { objetivos } if self.seleccion_rescate => {
                        opciones.extend(
                            objetivos
                                .iter()
                                .cloned()
                                .map(crate::encuentro::ObjetivoSeleccion::Objeto),
                        );
                    }
                    _ => {}
                }
            }
            self.seleccion_objeto = opciones
                .iter()
                .any(|o| matches!(o, crate::encuentro::ObjetivoSeleccion::Objeto(_)));
            if !opciones.is_empty() {
                self.objetivos_ataque = Some((opciones, 0));
            }
            return;
        }
        if let Some(campamento) = &mut self.campamento {
            if let Some(intencion) = campamento.manejar(evento.code, &self.partida) {
                self.enviar(intencion);
            }
            return;
        }
        if self.decision_planificacion().is_some() {
            let (ancho, alto) = self.tamano_terminal.get();
            if ancho < ANCHO_MINIMO || alto < ALTO_MINIMO {
                return;
            }
            self.manejar_planificacion(evento);
            return;
        }
        if normalizar_letra(evento.code) == Some('d') && self.vista_tiene_detalle() {
            if self.mostrar_detalle {
                self.mostrar_detalle = false;
                self.pagina = self.pagina_antes_detalle;
            } else {
                self.mostrar_detalle = true;
                self.pagina_antes_detalle = self.pagina;
                self.pagina = 0;
            }
            return;
        }
        match &mut self.modo {
            ModoLocal::Seleccion { destinos, foco } => match evento.code {
                KeyCode::Up => *foco = foco.saturating_sub(1),
                KeyCode::Down if *foco + 1 < destinos.len() => *foco += 1,
                KeyCode::Esc => {
                    self.modo = ModoLocal::Normal;
                    self.error_recuperable = None;
                }
                KeyCode::Enter => {
                    let destino = destinos[*foco];
                    self.enviar(IntencionFrontend::ComenzarViaje { destino });
                    if !matches!(self.vista, VistaSesion::Disponible(_)) {
                        self.modo = ModoLocal::Normal;
                    }
                }
                _ => {}
            },
            ModoLocal::Normal => self.manejar_modo_semantico(evento.code),
        }
    }

    fn decision_planificacion(&self) -> Option<&VistaDecision> {
        match &self.vista {
            VistaSesion::EsperandoDecision(d)
                if d.presentacion == desert_tiger_app::PresentacionDecision::PlanificacionRutas =>
            {
                Some(d)
            }
            _ => None,
        }
    }

    fn manejar_planificacion(&mut self, evento: KeyEvent) {
        let Some(d) = self.decision_planificacion() else {
            return;
        };
        let cantidad = d.opciones.len();
        if self.mostrar_detalle {
            match evento.code {
                KeyCode::Esc | KeyCode::Char('d' | 'D') => {
                    self.mostrar_detalle = false;
                    self.pagina = self.pagina_antes_detalle;
                }
                KeyCode::Up | KeyCode::PageUp => self.pagina = self.pagina.saturating_sub(1),
                KeyCode::Down | KeyCode::PageDown => {
                    self.pagina = (self.pagina + 1).min(self.paginas_vigentes().saturating_sub(1))
                }
                _ => {}
            }
            return;
        }
        if !self.planificacion.eligiendo {
            match evento.code {
                KeyCode::Enter => {
                    if self.pagina + 1 < self.paginas_vigentes() {
                        self.pagina += 1;
                    } else {
                        self.planificacion.eligiendo = true;
                        self.pagina = 0;
                    }
                }
                KeyCode::Left | KeyCode::PageUp => self.pagina = self.pagina.saturating_sub(1),
                KeyCode::Right | KeyCode::PageDown => {
                    self.pagina = (self.pagina + 1).min(self.paginas_vigentes().saturating_sub(1))
                }
                KeyCode::Char('d' | 'D') => {
                    self.pagina_antes_detalle = self.pagina;
                    self.mostrar_detalle = true;
                    self.pagina = 0;
                }
                _ => {}
            }
            return;
        }
        if evento
            .modifiers
            .contains(crossterm::event::KeyModifiers::SHIFT)
        {
            let (x, y) = self.planificacion.desplazamiento.get();
            self.planificacion.desplazamiento.set(match evento.code {
                KeyCode::Left => (x.saturating_sub(1), y),
                KeyCode::Right => (x.saturating_add(1), y),
                KeyCode::Up => (x, y.saturating_sub(1)),
                KeyCode::Down => (x, y.saturating_add(1)),
                _ => (x, y),
            });
            return;
        }
        match evento.code {
            KeyCode::Up | KeyCode::Left => {
                self.planificacion.foco = self.planificacion.foco.saturating_sub(1);
                self.planificacion.desplazamiento.set((0, 0));
            }
            KeyCode::Down | KeyCode::Right => {
                self.planificacion.foco =
                    (self.planificacion.foco + 1).min(cantidad.saturating_sub(1));
                self.planificacion.desplazamiento.set((0, 0));
            }
            KeyCode::Esc => {
                self.planificacion.foco = cantidad.saturating_sub(1);
                self.planificacion.desplazamiento.set((0, 0));
            }
            KeyCode::Home => self.planificacion.desplazamiento.set((0, 0)),
            KeyCode::Char('d' | 'D') => {
                self.pagina_antes_detalle = self.pagina;
                self.mostrar_detalle = true;
                self.pagina = 0;
            }
            KeyCode::Enter => {
                if let Some(d) = self.decision_planificacion()
                    && let Some(o) = d.opciones.get(self.planificacion.foco)
                {
                    self.enviar(IntencionFrontend::ResponderDecision {
                        decision: d.id,
                        opcion: o.id,
                    });
                }
            }
            _ => {}
        }
    }

    fn manejar_modo_semantico(&mut self, tecla: KeyCode) {
        // En la viñeta antes del combate, las flechas mueven el globo.
        if let VistaSesion::Preparacion(p) = &self.vista {
            if let Some(accion) = accion_preparacion(&p.momento, tecla) {
                self.enviar(IntencionFrontend::Preparar {
                    id: p.id,
                    paso: p.paso,
                    accion,
                });
            }
            return;
        }
        if matches!(tecla, KeyCode::Left | KeyCode::PageUp) {
            self.pagina = self.pagina.saturating_sub(1);
            return;
        }
        if matches!(tecla, KeyCode::Right | KeyCode::PageDown) {
            let paginas = self.paginas_vigentes();
            self.pagina = (self.pagina + 1).min(paginas.saturating_sub(1));
            return;
        }
        // Consultar el desglose nunca responde una decisión ni confirma una escena.
        if self.mostrar_detalle {
            if tecla == KeyCode::Enter {
                self.pagina = (self.pagina + 1).min(self.paginas_vigentes().saturating_sub(1));
            }
            return;
        }
        match &self.vista {
            VistaSesion::Encuentro(_) => {}
            VistaSesion::Preparacion(_) => {}
            VistaSesion::Disponible(mundo)
                if normalizar_letra(tecla) == Some('a')
                    && mundo
                        .acciones
                        .iter()
                        .any(|a| matches!(a, AccionDisponible::Acampar)) =>
            {
                self.enviar(IntencionFrontend::ComenzarCampamento);
            }
            VistaSesion::Disponible(mundo) if normalizar_letra(tecla) == Some('v') => {
                if let Some(destinos) =
                    destinos_viaje(mundo).filter(|destinos| !destinos.is_empty())
                {
                    let mut destinos = destinos.to_vec();
                    destinos.sort_by_cached_key(|id| {
                        mundo
                            .lugares
                            .iter()
                            .find(|l| l.id == *id)
                            .map(|l| (l.nombre_abreviado.to_lowercase(), *id))
                    });
                    self.modo = ModoLocal::Seleccion {
                        foco: mundo
                            .lugares
                            .iter()
                            .find(|lugar| lugar.id == mundo.lugar_jugador)
                            .and_then(|lugar| {
                                foco_mas_cercano(
                                    &destinos,
                                    &mundo.lugares,
                                    lugar.coordenada_central,
                                )
                            })
                            .unwrap_or(0),
                        destinos,
                    };
                    self.error_recuperable = None;
                }
            }
            VistaSesion::PresentandoAccion(fragmento) if tecla == KeyCode::Enter => {
                let paginas = self.paginas_vigentes();
                if self.pagina + 1 < paginas {
                    self.pagina += 1;
                } else if !self.mostrar_detalle {
                    self.enviar(IntencionFrontend::ContinuarPresentacion {
                        fragmento: fragmento.id,
                    });
                }
            }
            VistaSesion::EsperandoDecision(decision) => {
                let Some(inicio) = inicio_opciones_decision(decision, self.pagina) else {
                    if tecla == KeyCode::Enter {
                        self.pagina += 1;
                    }
                    return;
                };
                if let Some(letra) = normalizar_letra(tecla)
                    && let Some((_, opcion)) = atajos_decision(decision)
                        .into_iter()
                        .skip(inicio)
                        .take(OPCIONES_POR_PAGINA)
                        .find(|(atajo, _)| *atajo == letra)
                {
                    self.enviar(IntencionFrontend::ResponderDecision {
                        decision: decision.id,
                        opcion,
                    });
                }
            }
            VistaSesion::EsperandoOrdenes(_) | VistaSesion::ProcesandoCierre { .. } => {}
            VistaSesion::Fin(_)
                if tecla == KeyCode::Enter && self.pagina + 1 < self.paginas_vigentes() =>
            {
                self.pagina += 1;
            }
            VistaSesion::ResultadosCombates(_) | VistaSesion::Fin(_) if tecla == KeyCode::Enter => {
                self.salir = true
            }
            VistaSesion::ResultadosCombates(_) | VistaSesion::Fin(_) => {}
            VistaSesion::PresentandoEvento(_)
            | VistaSesion::EsperandoDecisionEvento(_)
            | VistaSesion::Acampando(_)
            | VistaSesion::Fatal(_)
            | VistaSesion::Disponible(_)
            | VistaSesion::PresentandoAccion(_) => {}
        }
    }

    /// Activa el registro de desarrollo de encuentros en `carpeta`.
    pub(crate) fn registrar_encuentros_en(&mut self, carpeta: std::path::PathBuf) {
        self.carpeta_registros = Some(carpeta);
    }
    /// Agrega al archivo del encuentro el texto pendiente de su registro. Los
    /// errores de escritura no interrumpen la partida.
    fn volcar_registro(&mut self) {
        let Some((id, texto)) = self.partida.tomar_registro_encuentro() else {
            return;
        };
        let Some(carpeta) = &self.carpeta_registros else {
            return;
        };
        let archivo = self
            .archivos_registro
            .entry(id)
            .or_insert_with(|| {
                let segundos = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                carpeta.join(format!("encuentro-{segundos}-{id}.log"))
            })
            .clone();
        let _ = std::fs::create_dir_all(carpeta);
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(archivo)
        {
            use std::io::Write;
            let _ = f.write_all(texto.as_bytes());
        }
    }
    /// Si la decisión pendiente ya se ofrece: terminó de verse el pulso.
    fn decision_a_la_vista(&self, v: &desert_tiger_app::VistaEncuentro) -> bool {
        v.decision.is_some()
            && crate::encuentro::momento(v, self.reloj_encuentro, self.intervalo_encuentro)
                == crate::encuentro::Momento::Resto
    }
    fn enviar(&mut self, intencion: IntencionFrontend) {
        let resultado = self.partida.procesar(intencion);
        self.volcar_registro();
        match resultado {
            Ok(vista) => {
                self.vista = vista;
                self.pausa_encuadre = match &self.vista {
                    VistaSesion::Encuentro(v) => {
                        crate::encuentro::pausa_encuadre(v, self.intervalo_encuentro)
                    }
                    _ => Duration::ZERO,
                };
                self.planificacion = crate::planificacion_rutas::EstadoPlanificacion::default();
                if !matches!(
                    self.vista,
                    VistaSesion::Disponible(_) | VistaSesion::EsperandoOrdenes(_)
                ) {
                    self.inspector.puntero = None;
                }
                self.error_recuperable = None;
                self.mostrar_detalle = false;
                self.pagina = 0;
                self.foco_evento = 0;
                self.pagina_antes_detalle = 0;
                self.actualizar_mundo();
                self.transcurrido_espera = Duration::ZERO;
                if self.partida.espera_activa().is_some()
                    && let Some(camp) = self.campamento.take()
                {
                    self.campamento_suspendido = Some(camp);
                }
                self.campamento = if let VistaSesion::Acampando(v) = &self.vista {
                    Some(if let Some(camp) = self.campamento_suspendido.take() {
                        camp.reanudar(v.clone(), &self.partida)
                    } else {
                        {
                            let mut camp = crate::campamento::EstadoCampamento::nuevo(
                                v.clone(),
                                &self.partida,
                            );
                            camp.modo_musica = self.musica.modo;
                            camp
                        }
                    })
                } else {
                    None
                };
                if self.partida.espera_activa().is_none() {
                    self.campamento_suspendido = None;
                }
            }
            Err(error) => self.error_recuperable = Some(texto_error_intencion(error)),
        }
    }

    fn actualizar_mundo(&mut self) {
        let anterior = std::mem::replace(
            &mut self.ultima_vista_mundo,
            self.partida.mundo_visible(),
        );
        if let VistaSesion::Disponible(mundo) = &self.vista {
            self.ultima_vista_mundo = mundo.clone();
            self.modo = ModoLocal::Normal;
        }
        // Si cambió algún lugar, los barcos y las caravanas buscan sus caminos
        // de nuevo.
        if anterior.lugares != self.ultima_vista_mundo.lugares {
            self.trafico_maritimo = crate::barcos::crear(&self.ultima_vista_mundo);
            self.trafico_terrestre = crate::caravanas::crear(&self.ultima_vista_mundo);
        }
        self.aplicar_retratos();
    }

    pub(crate) fn dibujar(&self, frame: &mut Frame<'_>, recursos: &RecursosVisuales) {
        self.dibujar_contenido(frame, recursos);
        if let Some((opciones, foco)) = &self.objetivos_ataque {
            crate::encuentro::objetivos(
                frame,
                opciones,
                *foco,
                recursos,
                if self.seleccion_rescate {
                    match nombre_recuperacion(&self.ultima_vista_mundo.acciones) {
                        Some("[R] Robar") => "robar",
                        Some("[R] Rescatar") => "rescatar",
                        _ => "recuperar",
                    }
                } else {
                    "atacar"
                },
            );
        }
        recursos.paleta.aplicar(frame.buffer_mut());
        if let Some(luz) = self.luz_anochece() {
            recursos.paleta.oscurecer(frame.buffer_mut(), luz);
        }
    }

    /// La luz mientras anochece en la viñeta: baja, queda apagada un rato y
    /// vuelve (contrato 21, §15.5). `None` si no está anocheciendo.
    fn luz_anochece(&self) -> Option<f32> {
        const BAJA: u64 = 1200;
        const APAGADA: u64 = 600;
        const SUBE: u64 = 1200;
        let VistaSesion::Preparacion(p) = &self.vista else {
            return None;
        };
        if !matches!(p.momento, desert_tiger_app::MomentoPreparacion::Anochece) {
            return None;
        }
        let ahora = self.reloj.instante_ms();
        let inicio = match self.inicio_anochece.get() {
            Some((id, paso, inicio)) if id == p.id && paso == p.paso => inicio,
            _ => {
                self.inicio_anochece.set(Some((p.id, p.paso, ahora)));
                ahora
            }
        };
        let t = ahora.saturating_sub(inicio);
        let luz = if t < BAJA {
            1.0 - t as f32 / BAJA as f32
        } else if t < BAJA + APAGADA {
            0.0
        } else if t < BAJA + APAGADA + SUBE {
            (t - BAJA - APAGADA) as f32 / SUBE as f32
        } else {
            return None;
        };
        Some(luz)
    }

    fn preparar_vista_encuentro(&self, v: &desert_tiger_app::VistaEncuentro) {
        if self.encuentro_vista_id.get() != Some(v.id) {
            self.encuentro_vista_id.set(Some(v.id));
            self.corte_manual.set(false);
            self.altura_corte.set(2.min(v.altura.saturating_sub(1)));
            self.camara_encuentro.set(None);
        }
        if let Some(f) = crate::encuentro::foco(v) {
            self.camara_encuentro.set(Some((f.x, f.y)));
            if !self.corte_manual.get() {
                self.altura_corte.set(f.z.saturating_add(1));
            }
        }
        self.altura_corte
            .set(self.altura_corte.get().min(v.altura.saturating_sub(1)));
    }

    fn dibujar_contenido(&self, frame: &mut Frame<'_>, recursos: &RecursosVisuales) {
        self.tamano_terminal
            .set((frame.area().width, frame.area().height));
        if let VistaSesion::Encuentro(v) = &self.vista {
            self.preparar_vista_encuentro(v);
            let momento =
                crate::encuentro::momento(v, self.reloj_encuentro, self.intervalo_encuentro);
            crate::encuentro::dibujar_con(
                frame,
                v,
                recursos,
                self.pausa_encuentro,
                self.mostrar_detalle,
                crate::encuentro::CamaraEncuentro {
                    corte: self.altura_corte.get(),
                    manual: self.corte_manual.get(),
                    centro: self.camara_encuentro.get(),
                },
                crate::encuentro::PresentacionEncuentro {
                    foco: momento == crate::encuentro::Momento::Encuadre
                        || (self.pausa_encuentro
                            && !matches!(momento, crate::encuentro::Momento::Efecto { .. })),
                    episodio: true,
                    peligro: self.capa_peligro,
                    momento,
                    paso: self.reloj_agua.paso_250_ms(),
                },
            );
            if self.confirmar_salida {
                self.dibujar_ventana(
                    frame,
                    frame.area(),
                    "Salir",
                    "¿Salir de la partida? S / N",
                    None,
                    recursos,
                );
            }
            return;
        }
        self.geometria_mapa.set(None);
        let area = frame.area();
        self.tamano_terminal.set((area.width, area.height));
        let fondo = recursos.paleta.fondo_pantalla(recursos.ui.pantalla.bg);
        frame.render_widget(Block::default().style(recursos.ui.pantalla.bg(fondo)), area);
        if area.width < ANCHO_MINIMO || area.height < ALTO_MINIMO {
            let texto = format!(
                "Terminal insuficiente: se requieren 80 x 24; tamaño actual {} x {}. [Q] Salir",
                area.width, area.height
            );
            frame.render_widget(Paragraph::new(texto).style(recursos.ui.error), area);
            if self.confirmar_salida {
                self.dibujar_confirmacion_compacta(frame, recursos);
            }
            return;
        }
        let mundo_revelado = self.mostrar_mapa_completo.then(|| {
            let mut mundo = self.ultima_vista_mundo.clone();
            mundo.mapa = self.partida.mapa_completo_para_desarrollo();
            mundo
        });
        let mundo = mundo_revelado.as_ref().unwrap_or(&self.ultima_vista_mundo);
        let region_mundo = Rect::new(area.x, area.y, area.width, area.height - 2);
        if let Some(encuentro) = self.partida.encuentro_suspendido() {
            self.preparar_vista_encuentro(&encuentro);
            crate::encuentro::dibujar(
                frame,
                &encuentro,
                recursos,
                true,
                false,
                crate::encuentro::CamaraEncuentro {
                    corte: self.altura_corte.get(),
                    manual: self.corte_manual.get(),
                    centro: self.camara_encuentro.get(),
                },
            );
        } else if self.decision_planificacion().is_some() {
            self.dibujar_mundo(frame, region_mundo, mundo, recursos);
        } else if let Some(campamento) = &self.campamento {
            campamento.dibujar(frame, region_mundo, mundo, recursos, &self.reloj);
        } else if let ModoLocal::Seleccion { destinos, foco } = &self.modo {
            let ancho_nombre = destinos
                .iter()
                .filter_map(|id| mundo.lugares.iter().find(|l| l.id == *id))
                .map(|l| l.nombre_abreviado.chars().count())
                .max()
                .unwrap_or(0);
            let ancho_lista = (ancho_nombre + 4)
                .clamp(18, usize::from((region_mundo.width / 3).clamp(26, 40)))
                as u16;
            let mapa = Rect::new(
                region_mundo.x,
                region_mundo.y,
                region_mundo.width - ancho_lista,
                region_mundo.height,
            );
            let lista = Rect::new(
                mapa.right(),
                region_mundo.y,
                ancho_lista,
                region_mundo.height,
            );
            self.dibujar_mundo(frame, mapa, mundo, recursos);
            self.dibujar_destinos(frame, lista, destinos, *foco, recursos);
        } else {
            self.dibujar_mundo(frame, region_mundo, mundo, recursos);
        }
        let contextual = Rect::new(area.x, area.y + area.height - 2, area.width, 1);
        if self.aviso_audio_visible() {
            self.aviso_audio_mostrado.set(true);
        }
        let acciones = Rect::new(area.x, area.y + area.height - 1, area.width, 1);
        frame.render_widget(
            Paragraph::new(self.texto_contextual()).style(self.estilo_contextual(recursos)),
            contextual,
        );
        frame.render_widget(
            Paragraph::new(self.texto_acciones()).style(recursos.ui.barra_acciones),
            acciones,
        );
        match &self.vista {
            VistaSesion::Encuentro(_) => {}
            VistaSesion::Preparacion(p) => self.dibujar_preparacion(frame, region_mundo, p),
            VistaSesion::PresentandoEvento(v) | VistaSesion::EsperandoDecisionEvento(v) => {
                let paginas = self.paginas_evento(v);
                let pagina = self.pagina.min(paginas.len().saturating_sub(1));
                if let Some(id) = v.hablante.filter(|_| !self.mostrar_detalle) {
                    let area = self.area_dialogo.get();
                    let nombre = self
                        .ultima_vista_mundo
                        .companeros
                        .iter()
                        .chain(std::iter::once(&self.ultima_vista_mundo.jugador))
                        .find(|a| a.id == id)
                        .map(|a| a.nombre.clone())
                        .or_else(|| self.partida.presentacion_actor(id).ok().map(|a| a.nombre))
                        .unwrap_or_else(|| self.partida.nombre_actor_dialogo(id));
                    let lineas: Vec<String> = paginas[pagina].lines().map(str::to_owned).collect();
                    crate::preparacion::dibujar_subtitulo(
                        frame,
                        area,
                        Some(&titulo_paginado(&nombre, pagina, paginas.len())),
                        &lineas,
                        self.colores_de(id),
                    );
                    // Encima de lo que se dijo.
                    let techo = area.bottom().saturating_sub(lineas.len() as u16 + 1);
                    self.dibujar_opciones_dialogo(frame, region_mundo, techo, v, recursos);
                } else {
                    self.dibujar_ventana_con(
                        frame,
                        region_mundo,
                        &titulo_paginado(&v.titulo, pagina, paginas.len()),
                        &paginas[pagina],
                        None,
                        &self.lineas_opciones(v, 70, recursos),
                        recursos,
                    );
                }
            }
            VistaSesion::PresentandoAccion(fragmento) => {
                let paginas = paginas_fragmento(fragmento, self.mostrar_detalle);
                let pagina = self.pagina.min(paginas.len().saturating_sub(1));
                let titulo = titulo_paginado(&fragmento.titulo, pagina, paginas.len());
                self.dibujar_ventana(
                    frame,
                    region_mundo,
                    &titulo,
                    &paginas[pagina],
                    fragmento.escena.filter(|_| !self.mostrar_detalle),
                    recursos,
                )
            }
            VistaSesion::EsperandoDecision(decision) if self.decision_planificacion().is_some() => {
                if !self.planificacion.eligiendo && !self.mostrar_detalle {
                    let paginas = paginar_texto(&decision.texto);
                    let pagina = self.pagina.min(paginas.len().saturating_sub(1));
                    self.dibujar_ventana(
                        frame,
                        region_mundo,
                        &titulo_paginado("Antes de partir", pagina, paginas.len()),
                        &paginas[pagina],
                        decision.escena,
                        recursos,
                    );
                } else if self.mostrar_detalle {
                    let paginas = paginar_texto(&crate::planificacion_rutas::detalle(
                        decision,
                        self.planificacion.foco,
                    ));
                    let pagina = self.pagina.min(paginas.len().saturating_sub(1));
                    self.dibujar_ventana(
                        frame,
                        region_mundo,
                        &titulo_paginado("Detalles del camino", pagina, paginas.len()),
                        &paginas[pagina],
                        None,
                        recursos,
                    );
                }
            }
            VistaSesion::EsperandoDecision(decision) => {
                let paginas = if self.mostrar_detalle {
                    paginas_detalle_decision(decision, self.pagina_antes_detalle)
                } else {
                    paginas_decision(decision)
                };
                let pagina = self.pagina.min(paginas.len().saturating_sub(1));
                let titulo = titulo_paginado(&decision.titulo, pagina, paginas.len());
                self.dibujar_ventana(
                    frame,
                    region_mundo,
                    &titulo,
                    &paginas[pagina],
                    decision.escena.filter(|_| !self.mostrar_detalle),
                    recursos,
                )
            }
            VistaSesion::Fatal(fatal) => {
                self.dibujar_ventana(frame, region_mundo, "Error", &fatal.mensaje, None, recursos)
            }
            VistaSesion::Fin(fin) => {
                let paginas = paginas_fin(fin);
                let pagina = self.pagina.min(paginas.len().saturating_sub(1));
                self.dibujar_ventana(
                    frame,
                    region_mundo,
                    if pagina == 0 { &fin.titulo } else { "Crónica" },
                    &paginas[pagina],
                    None,
                    recursos,
                )
            }
            VistaSesion::ResultadosCombates(filas) => self.dibujar_ventana(
                frame,
                region_mundo,
                "Combates de prueba",
                &tabla_combates(filas),
                None,
                recursos,
            ),
            VistaSesion::Disponible(_)
            | VistaSesion::Acampando(_)
            | VistaSesion::EsperandoOrdenes(_)
            | VistaSesion::ProcesandoCierre { .. } => {}
        }
        if self.menu_desarrollo {
            crate::desarrollo::dibujar_menu(
                frame,
                region_mundo,
                crate::desarrollo::OpcionesMenu {
                    conexiones: self.mostrar_conexiones,
                    coordenadas: self.inspector.activo,
                    mapa_completo: self.mostrar_mapa_completo,
                    invulnerables: self.partida.invulnerables(),
                    escenario: self.partida.escenario_forzado(),
                    franja: self.partida.franja_forzada(),
                },
                self.foco_desarrollo,
                recursos,
            );
        }
        if self.confirmar_salida {
            self.dibujar_confirmacion(frame, region_mundo, recursos);
        }
    }

    fn dibujar_destinos(
        &self,
        frame: &mut Frame<'_>,
        area: Rect,
        destinos: &[IdLugar],
        foco: usize,
        recursos: &RecursosVisuales,
    ) {
        let bloque = Block::default()
            .borders(Borders::ALL)
            .title(" Destinos ")
            .title_bottom(format!(" {}/{} ", foco + 1, destinos.len()))
            .style(recursos.ui.pantalla)
            .border_style(recursos.ui.marco)
            .title_style(recursos.ui.titulo);
        let interior = bloque.inner(area);
        frame.render_widget(bloque, area);
        let filas = usize::from(interior.height);
        let inicio = foco
            .saturating_sub(filas / 2)
            .min(destinos.len().saturating_sub(filas));
        let lineas = destinos
            .iter()
            .enumerate()
            .skip(inicio)
            .take(filas)
            .map(|(indice, id)| {
                let nombre = self
                    .ultima_vista_mundo
                    .lugares
                    .iter()
                    .find(|l| l.id == *id)
                    .map(|l| l.nombre_abreviado.as_str())
                    .unwrap_or("Lugar desconocido");
                let (prefijo, estilo) = if indice == foco {
                    ("> ", recursos.ui.foco)
                } else {
                    ("  ", recursos.ui.texto_normal)
                };
                Line::styled(format!("{prefijo}{nombre}"), estilo)
            })
            .collect::<Vec<_>>();
        frame.render_widget(Paragraph::new(lineas), interior);
    }

    fn dibujar_mundo(
        &self,
        frame: &mut Frame<'_>,
        area: Rect,
        mundo: &VistaMundo,
        recursos: &RecursosVisuales,
    ) {
        // Los diálogos van como subtítulos (contrato 21, §10.1): flotan sobre
        // la imagen, abajo, a la altura del pecho de los retratos.
        let exterior = area;
        if self.hablante_actual().is_some() && !self.mostrar_detalle {
            let alto = 6.min((area.height / 3).max(1));
            // El pecho: a tres cuartos del retrato más alto, desde arriba.
            let pecho = disposicion_retratos(mundo, exterior)
                .map(|(a, _, y)| y + (a.retrato.base().alto() as i64 * 3) / 4)
                .min()
                .unwrap_or(i64::from(area.bottom()));
            let abajo = (pecho + 3).clamp(
                i64::from(area.y) + i64::from(alto),
                i64::from(area.bottom()),
            ) as u16;
            let ancho = (area.width * 4 / 5).max(20).min(area.width);
            self.area_dialogo.set(Rect::new(
                area.x + (area.width - ancho) / 2,
                abajo - alto,
                ancho,
                alto,
            ));
        }
        self.area_retratos_mapa.set(Some(exterior));
        // En la viñeta antes del combate no se ve el mapa: el fondo de la
        // terminal y los retratos del grupo.
        if matches!(self.vista, VistaSesion::Preparacion(_)) {
            self.geometria_mapa.set(None);
            frame.render_widget(
                Block::default().style(Style::reset().bg(recursos.paleta.fondo_pantalla(None))),
                area,
            );
            dibujar_retratos_dialogo(
                frame,
                exterior,
                exterior,
                mundo,
                recursos,
                self.reloj.paso_250_ms(),
                false,
                self.boca_actual(),
                &self.equipo_puesto(),
            );
            return;
        }
        // Un evento puede tapar el mapa con un fondo.
        if let Some(fondo) = self.evento().and_then(|v| v.decorado.fondo) {
            self.geometria_mapa.set(None);
            crate::fondos::dibujar(frame, area, fondo, recursos, self.reloj.paso_250_ms());
            self.dibujar_personas(frame, exterior, mundo, recursos);
            return;
        }
        let area = if let Some(colectivo) = &mundo.colectivo {
            let grosor = 3
                .min(area.width.saturating_sub(1) / 2)
                .min(area.height.saturating_sub(1) / 2);
            let interior = Rect::new(
                area.x + grosor,
                area.y + grosor,
                area.width.saturating_sub(grosor * 2),
                area.height.saturating_sub(grosor * 2),
            );
            let estilo = Style::reset()
                .bg(recursos.paleta.fondo_pantalla(Some(Color::Black)))
                .fg(Color::White);
            for y in area.y..area.bottom() {
                for x in area.x..area.right() {
                    if !interior.contains((x, y).into())
                        && let Some(c) = frame.buffer_mut().cell_mut((x, y))
                    {
                        c.reset();
                        c.set_char(' ').set_style(estilo);
                    }
                }
            }
            frame.render_widget(
                Paragraph::new(format!("Dentro de: {}", colectivo.nombre))
                    .alignment(ratatui::layout::Alignment::Center)
                    .style(estilo),
                Rect::new(area.x, area.y, area.width, 1),
            );
            interior
        } else {
            area
        };
        let objetivo = if let Some(d) = self.decision_planificacion() {
            self.planificacion.objetivo(d, mundo, area)
        } else {
            self.objetivo_camara(mundo)
        };
        let (origen_x, margen_x) =
            origen_eje(mundo.mapa.ancho, usize::from(area.width), objetivo.x);
        let (origen_y, margen_y) =
            origen_eje(mundo.mapa.alto, usize::from(area.height), objetivo.y);
        let geometria = GeometriaMapa {
            area,
            origen_x,
            origen_y,
            margen_x,
            margen_y,
            ancho: mundo.mapa.ancho,
            alto: mundo.mapa.alto,
        };
        self.geometria_mapa.set(Some(geometria));
        for vy in 0..usize::from(area.height) {
            for vx in 0..usize::from(area.width) {
                let Some(mx) = vx
                    .checked_sub(margen_x)
                    .and_then(|x| x.checked_add(origen_x))
                else {
                    continue;
                };
                let Some(my) = vy
                    .checked_sub(margen_y)
                    .and_then(|y| y.checked_add(origen_y))
                else {
                    continue;
                };
                if mx >= mundo.mapa.ancho || my >= mundo.mapa.alto {
                    continue;
                }
                let vision = mundo
                    .mapa
                    .visibilidad_en(desert_tiger_app::CoordenadaMapa { x: mx, y: my });
                if vision == VisibilidadTile::Desconocido {
                    continue;
                }
                let clave = &mundo.mapa.celdas[my * mundo.mapa.ancho + mx];
                let paso = if vision == VisibilidadTile::Recordado {
                    0
                } else {
                    self.reloj.paso_250_ms()
                };
                let mut apariencia = recursos.tile(clave, mx, my, paso);
                if vision == VisibilidadTile::Recordado {
                    apariencia.estilo = recursos.estilo_recordado();
                }
                poner_celda(
                    frame,
                    area.x + vx as u16,
                    area.y + vy as u16,
                    apariencia.glifo,
                    apariencia.estilo,
                );
            }
        }
        if let Some(d) = self.decision_planificacion()
            && let Some(ruta) = self.planificacion.ruta(d)
        {
            crate::planificacion_rutas::dibujar_ruta(
                frame,
                mundo,
                ruta,
                recursos,
                self.reloj.paso_250_ms(),
                |c| geometria.a_pantalla(c),
            );
        }
        let foco = match &self.modo {
            ModoLocal::Seleccion { destinos, foco } => destinos.get(*foco).copied(),
            ModoLocal::Normal => None,
        };
        for lugar in &mundo.lugares {
            if let Some(simbolo) = lugar.simbolo
                && let Some((x, y)) = geometria.a_pantalla(lugar.coordenada_central)
                && let Some(estilo) = estilo_mapa_observado(
                    mundo,
                    lugar.coordenada_central,
                    estilo_lugar_mapa(lugar, foco, recursos),
                    recursos,
                )
            {
                poner_celda(frame, x, y, simbolo, estilo);
            }
        }
        if self.mostrar_conexiones && self.decision_planificacion().is_none() {
            crate::desarrollo::dibujar_conexiones(
                frame,
                mundo,
                self.reloj.paso_250_ms(),
                recursos.estilo_recordado(),
                |coordenada| proyectar(coordenada, area, origen_x, origen_y, margen_x, margen_y),
            );
        }
        // Las regiones son rótulos de fondo; los nombres de lugares tienen prioridad.
        for lugar in mundo
            .lugares
            .iter()
            .filter(|l| l.es_region() && foco != Some(l.id))
            .chain(
                mundo
                    .lugares
                    .iter()
                    .filter(|l| !l.es_region() && foco != Some(l.id)),
            )
            .chain(mundo.lugares.iter().filter(|l| foco == Some(l.id)))
        {
            let estilo = estilo_lugar_mapa(lugar, foco, recursos);
            for (caracter, coordenada) in lugar.nombre.chars().zip(&lugar.coordenadas_rotulo) {
                if let Some((x, y)) =
                    proyectar(*coordenada, area, origen_x, origen_y, margen_x, margen_y)
                    && let Some(estilo) = if foco == Some(lugar.id) {
                        Some(estilo)
                    } else {
                        estilo_mapa_observado(mundo, *coordenada, estilo, recursos)
                    }
                {
                    poner_celda(frame, x, y, caracter, estilo);
                }
            }
        }
        self.trafico_maritimo
            .dibujar(frame, mundo, recursos, self.reloj.paso_250_ms(), |c| {
                geometria.a_pantalla(c)
            });
        self.trafico_terrestre
            .dibujar(frame, mundo, recursos, self.reloj.paso_250_ms(), |c| {
                geometria.a_pantalla(c)
            });
        if let Some(arte) = self.arte_lugar_visible() {
            crate::arte_lugares::dibujar(frame, area, arte, recursos);
        }
        let lugar_grupo = match &self.vista {
            VistaSesion::PresentandoAccion(fragmento) => fragmento.progreso.lugar_confirmado,
            VistaSesion::EsperandoDecision(decision) => decision.progreso.lugar_confirmado,
            _ => mundo.lugar_jugador,
        };
        if let Some(coordenada) = mundo
            .lugares
            .iter()
            .find(|lugar| lugar.id == lugar_grupo)
            .map(|lugar| lugar.coordenada_central)
            && let Some((x, y)) =
                proyectar(coordenada, area, origen_x, origen_y, margen_x, margen_y)
        {
            poner_celda(frame, x, y, '@', recursos.ui.foco);
        }
        if let Some(d) = self.decision_planificacion()
            && let Some(ruta) = self.planificacion.ruta(d)
        {
            crate::planificacion_rutas::dibujar_numeros(
                frame,
                mundo,
                ruta,
                recursos,
                self.reloj.paso_250_ms(),
                |c| geometria.a_pantalla(c),
            );
        }
        if let Some(coordenada) = self.coordenada_inspeccion()
            && let Some(posicion) = geometria.a_pantalla(coordenada)
            && let Some(celda) = frame.buffer_mut().cell_mut(posicion)
        {
            celda.set_style(Style::default().add_modifier(Modifier::REVERSED));
        }
        self.dibujar_personas(frame, exterior, mundo, recursos);
    }

    /// Los bustos del grupo y el de quien habla, con lo que llevan puesto.
    fn dibujar_personas(
        &self,
        frame: &mut Frame<'_>,
        exterior: Rect,
        mundo: &VistaMundo,
        recursos: &RecursosVisuales,
    ) {
        let hablante = self.boca_actual();
        // Fuera de un lugar civilizado, con el equipo de su clase; en un
        // evento, con lo que el evento pida.
        let vestidos = match self.evento() {
            Some(v) => {
                let grupo: Vec<_> = mundo
                    .companeros
                    .iter()
                    .chain(std::iter::once(&mundo.jugador))
                    .map(|a| a.id)
                    .collect();
                self.partida.equipo_en_evento(&grupo, &mundo.equipo_al_hablar, v)
            }
            None => mundo.equipo_al_hablar.clone(),
        };
        dibujar_retratos_dialogo(
            frame,
            exterior,
            exterior,
            mundo,
            recursos,
            self.reloj.paso_250_ms(),
            false,
            hablante,
            &vestidos,
        );
        if let Some((id, boca)) = hablante
            && !mundo
                .companeros
                .iter()
                .chain(std::iter::once(&mundo.jugador))
                .any(|a| a.id == id)
            && let Some(actor) = self.actor_interlocutor(id)
        {
            let x = i64::from(exterior.right()).saturating_sub(actor.retrato.base().ancho() as i64);
            let y = i64::from(exterior.bottom()).saturating_sub(actor.retrato.base().alto() as i64);
            let capas = actor.retrato.capas(
                actor.expresion.as_deref(),
                parpadeando(&actor, self.reloj.paso_250_ms()),
                boca,
            );
            let equipo = vestido(&actor, &capas, &vestidos);
            let origen_equipo = desert_tiger_app::PosicionRetrato { x: 0, y: 0 };
            for (origen, grafico) in capas
                .into_iter()
                .flatten()
                .chain(equipo.as_ref().map(|g| (origen_equipo, g)))
            {
                dibujar_grafico_retrato(
                    frame,
                    exterior,
                    x + origen.x as i64,
                    y + origen.y as i64,
                    grafico,
                    recursos,
                );
            }
        }
    }

    fn arte_lugar_visible(&self) -> Option<&ArteLugar> {
        if self.decision_planificacion().is_some()
            || self.campamento.is_some()
            || self.inspector.activo
            || self.mostrar_conexiones
        {
            return None;
        }
        let arte_en = |id| {
            self.ultima_vista_mundo
                .lugares
                .iter()
                .find(|lugar| lugar.id == id)?
                .arte
                .as_ref()
        };
        let id = match &self.vista {
            VistaSesion::Encuentro(_) => return None,
            VistaSesion::Preparacion(p) => p.mundo.lugar_jugador,
            VistaSesion::PresentandoEvento(v) | VistaSesion::EsperandoDecisionEvento(v) => v.lugar,
            VistaSesion::Disponible(_)
            | VistaSesion::EsperandoOrdenes(_)
            | VistaSesion::ProcesandoCierre { .. } => self.ultima_vista_mundo.lugar_jugador,
            VistaSesion::PresentandoAccion(v) => {
                return arte_en(v.progreso.lugar_confirmado)
                    .or_else(|| arte_en(v.progreso.lugar_paisaje));
            }
            VistaSesion::EsperandoDecision(v) => {
                return arte_en(v.progreso.lugar_confirmado)
                    .or_else(|| arte_en(v.progreso.lugar_paisaje));
            }
            VistaSesion::Acampando(_)
            | VistaSesion::Fatal(_)
            | VistaSesion::Fin(_)
            | VistaSesion::ResultadosCombates(_) => return None,
        };
        arte_en(id)
    }

    fn objetivo_camara(&self, mundo: &VistaMundo) -> desert_tiger_app::CoordenadaMapa {
        let id = match &self.modo {
            ModoLocal::Seleccion { destinos, foco } => destinos[*foco],
            ModoLocal::Normal => match &self.vista {
                VistaSesion::PresentandoAccion(fragmento) => fragmento.progreso.lugar_confirmado,
                VistaSesion::EsperandoDecision(decision) => decision.progreso.lugar_confirmado,
                _ => mundo.lugar_jugador,
            },
        };
        mundo
            .lugares
            .iter()
            .find(|lugar| lugar.id == id)
            .map(|lugar| lugar.coordenada_central)
            .unwrap_or(desert_tiger_app::CoordenadaMapa { x: 0, y: 0 })
    }

    fn texto_contextual(&self) -> String {
        if self.aviso_audio_visible()
            && let Some(aviso) = self.aviso_audio
        {
            return aviso.mensaje().to_owned();
        }
        if self.confirmar_salida {
            return "La partida actual no se guardará. Confirma si quieres salir.".to_owned();
        }
        if let Some(error) = &self.error_recuperable {
            return format!("Error: {error}");
        }
        if self.capturar_mouse() && !self.menu_desarrollo {
            return if let Some(c) = self.coordenada_inspeccion() {
                let estado = if self.inspector.fijada.is_some() {
                    " (fijada)"
                } else {
                    ""
                };
                format!(
                    "Mapa: X={}, Y={}{}. Clic: fijar | Clic derecho: liberar",
                    c.x, c.y, estado
                )
            } else {
                "Mueve el mouse sobre el mapa. Clic: fijar | Clic derecho: liberar".into()
            };
        }
        if let ModoLocal::Seleccion { destinos, foco } = &self.modo {
            let nombre = self
                .ultima_vista_mundo
                .lugares
                .iter()
                .find(|lugar| lugar.id == destinos[*foco])
                .map(|lugar| lugar.nombre.as_str())
                .unwrap_or("destino");
            return format!("> Destino: {nombre}. Elige adónde viajar.");
        }
        if let Some(d) = self.decision_planificacion() {
            if !self.planificacion.eligiendo {
                return "Te detenés a deliberar cómo emprender el viaje.".into();
            }
            if let Some(o) = d.opciones.get(self.planificacion.foco) {
                let quienes = o
                    .ruta
                    .as_ref()
                    .map(|r| r.proponentes.join(", "))
                    .unwrap_or_default();
                return format!(
                    "Camino {}/{}: {}{}",
                    self.planificacion.foco + 1,
                    d.opciones.len(),
                    o.texto,
                    if quienes.is_empty() {
                        String::new()
                    } else {
                        format!(" — {quienes}")
                    }
                );
            }
        }
        match &self.vista {
            VistaSesion::Encuentro(v) => v.texto.clone(),
            VistaSesion::Preparacion(_) => "Antes del combate".to_owned(),
            VistaSesion::EsperandoOrdenes(_) | VistaSesion::ProcesandoCierre { .. } => {
                let f = self.partida.fecha_actual();
                format!(
                    "{} — {:02}/{:02}/{}",
                    match &self.vista {
                        VistaSesion::EsperandoOrdenes(v) if v.libre => "Pasan los días",
                        VistaSesion::EsperandoOrdenes(_) => "Esperando órdenes",
                        _ => "Resolviendo sucesos",
                    },
                    f.dia(),
                    f.mes().numero(),
                    f.anio()
                )
            }
            VistaSesion::PresentandoAccion(fragmento) => texto_progreso(&fragmento.progreso),
            VistaSesion::EsperandoDecision(decision) => texto_progreso(&decision.progreso),
            VistaSesion::Acampando(_) => self
                .campamento
                .as_ref()
                .map(|c| c.contexto())
                .unwrap_or_default(),
            VistaSesion::Fatal(_) => "La sesión encontró un error fatal.".to_owned(),
            VistaSesion::ResultadosCombates(_) => "Combates de prueba: resultados".to_owned(),
            VistaSesion::Fin(fin) => format!("Fin de la partida — {}", fin.titulo),
            VistaSesion::Disponible(mundo) => contexto_mundo(mundo),
            VistaSesion::PresentandoEvento(v) | VistaSesion::EsperandoDecisionEvento(v) => {
                format!(
                    "{} — {:02}/{:02}/{}",
                    v.titulo,
                    v.fecha.dia(),
                    v.fecha.mes().numero(),
                    v.fecha.anio()
                )
            }
        }
    }

    fn estilo_contextual(&self, recursos: &RecursosVisuales) -> Style {
        if self.aviso_audio_visible() {
            return recursos.ui.secundario;
        }
        if self.error_recuperable.is_some() || matches!(self.vista, VistaSesion::Fatal(_)) {
            recursos.ui.error
        } else {
            recursos.ui.barra_contextual
        }
    }

    fn texto_acciones(&self) -> String {
        if let Some(d) = self.decision_planificacion()
            && !self.confirmar_salida
        {
            return if self.mostrar_detalle {
                " ↑↓/PgUp/PgDn Leer | D/Esc Volver | Q Salir".into()
            } else if !self.planificacion.eligiendo {
                " Enter Continuar | ←→ Página | D Detalles | Q Salir".into()
            } else {
                let opcion = d
                    .opciones
                    .get(self.planificacion.foco)
                    .map_or("", |o| o.texto.as_str());
                format!(" ←→ Camino | Enter {opcion} | D Detalles | Esc Cancelar | Q Salir")
            };
        }
        if self.menu_desarrollo && !self.confirmar_salida {
            return " [↑/↓] Opción  [Enter/Espacio] Alternar  [←/→] Escenario  [C/I/M/G/E] Atajos  [Esc/D] Cerrar"
                .into();
        }
        if self.campamento.is_some() && !self.confirmar_salida {
            return " ←→ Grupo | ↑↓ Info | Enter Abrir/Salir | PgUp/PgDn Leer | Esc Salir | Q Juego".into();
        }
        if self.confirmar_salida {
            return " [S] Sí  [N] No  [Esc] Cancelar".to_owned();
        }
        match &self.modo {
            ModoLocal::Seleccion { .. } => {
                " [↑/↓] Destino  [Enter] Confirmar  [Esc] Cancelar  [D] Desarrollo  [Q] Salir"
                    .to_owned()
            }
            ModoLocal::Normal => match &self.vista {
                VistaSesion::Encuentro(_) => String::new(),
                VistaSesion::Preparacion(p) => match p.momento {
                    desert_tiger_app::MomentoPreparacion::Pregunta { .. } => {
                        " [S] Sí  [N] No  [Q] Salir".into()
                    }
                    desert_tiger_app::MomentoPreparacion::Globo { .. } => {
                        " [↑/↓] Qué cambiar  [←/→] Cambiar  [Enter] Confirmar  [Q] Salir".into()
                    }
                    _ => " [Enter] Seguir  [Q] Salir".into(),
                },
                VistaSesion::Fin(_) if self.pagina + 1 < self.paginas_vigentes() => {
                    " [Enter] Seguir  [←/→] Página  [Q] Salir".into()
                }
                VistaSesion::ResultadosCombates(_) | VistaSesion::Fin(_) => {
                    " [Enter] Salir  [Q] Salir".into()
                }
                VistaSesion::EsperandoOrdenes(_) => {
                    " [Esc] Volver al campamento  [D] Desarrollo  [Q] Salir".into()
                }
                VistaSesion::ProcesandoCierre { .. } => if self.partida.espera_activa().is_some() {
                    " [Esc] Cancelar espera  [Q] Salir"
                } else {
                    " [Q] Salir"
                }
                .into(),
                VistaSesion::Disponible(mundo) => {
                    let mut opciones = Vec::new();
                    if let Some(destinos) = destinos_viaje(mundo) {
                        opciones.push(if destinos.is_empty() {
                            "Viajar (no disponible)"
                        } else {
                            "[V] Viajar"
                        });
                    }
                    if mundo.acciones.contains(&AccionDisponible::Acampar) {
                        opciones.push("[A] Acampar");
                    }
                    for accion in &mundo.acciones {
                        match accion {
                            AccionDisponible::Atacar { objetivos } if !objetivos.is_empty() => {
                                opciones.push("[T] Atacar")
                            }
                            _ => {}
                        }
                    }
                    if let Some(nombre) = nombre_recuperacion(&mundo.acciones) {
                        opciones.push(nombre);
                    }
                    opciones.extend(["[D] Desarrollo", "[Q] Salir"]);
                    format!(" {}", opciones.join(" "))
                }
                VistaSesion::PresentandoAccion(fragmento) => {
                    let detalle = if fragmento.detalle.is_empty() {
                        ""
                    } else if self.mostrar_detalle {
                        "  [D] Ocultar detalles"
                    } else {
                        "  [D] Detalles"
                    };
                    let paginas = self.paginas_vigentes();
                    let navegar = if paginas > 1 {
                        "  [←/→] Página"
                    } else {
                        ""
                    };
                    let accion = if self.mostrar_detalle {
                        "[Enter] Página siguiente"
                    } else {
                        "[Enter] Continuar"
                    };
                    format!(" {accion}{navegar}{detalle}  [Q] Salir")
                }
                VistaSesion::EsperandoDecision(decision) => {
                    let inicio = inicio_opciones_decision(decision, self.pagina);
                    let opciones = if self.mostrar_detalle {
                        "[Enter] Página siguiente".to_owned()
                    } else if let Some(inicio) = inicio {
                        atajos_decision(decision)
                            .into_iter()
                            .skip(inicio)
                            .take(OPCIONES_POR_PAGINA)
                            .zip(decision.opciones.iter().skip(inicio))
                            .map(|((tecla, _), opcion)| {
                                format!("[{}] {}", tecla.to_ascii_uppercase(), opcion.texto)
                            })
                            .collect::<Vec<_>>()
                            .join("  ")
                    } else {
                        "[Enter] Continuar".to_owned()
                    };
                    let detalle = if self.vista_tiene_detalle() {
                        if self.mostrar_detalle {
                            "  [D] Ocultar detalles"
                        } else {
                            "  [D] Detalles"
                        }
                    } else {
                        ""
                    };
                    let navegar = if self.paginas_vigentes() > 1 {
                        "  [←/→] Página"
                    } else {
                        ""
                    };
                    format!(" {opciones}{navegar}{detalle}  [Q] Salir")
                }
                VistaSesion::PresentandoEvento(v) | VistaSesion::EsperandoDecisionEvento(v) => {
                    format!(
                        " [Enter] {}  [←/→] Página  {}[D] Detalles  [Q] Salir",
                        if self.eligiendo_evento(v) {
                            "Elegir"
                        } else {
                            "Continuar"
                        },
                        if self.eligiendo_evento(v) {
                            "[↑/↓] Opción  "
                        } else {
                            ""
                        }
                    )
                }
                VistaSesion::Acampando(_) | VistaSesion::Fatal(_) => String::new(),
            },
        }
    }

    /// Quién habla: en un evento o en la viñeta antes del combate.
    /// Quién habla y la frase que se ve ahora (la página, en un evento).
    fn frase_actual(&self) -> Option<(IdActor, String)> {
        match &self.vista {
            VistaSesion::PresentandoEvento(v) | VistaSesion::EsperandoDecisionEvento(v)
                if !self.mostrar_detalle =>
            {
                let id = v.hablante?;
                let paginas = self.paginas_evento(v);
                let pagina = self.pagina.min(paginas.len().saturating_sub(1));
                Some((id, paginas.into_iter().nth(pagina)?))
            }
            VistaSesion::Preparacion(p) => match &p.momento {
                desert_tiger_app::MomentoPreparacion::Dice { actor, texto, .. } => {
                    Some((*actor, texto.clone()))
                }
                _ => None,
            },
            _ => None,
        }
    }

    /// Quién habla, en qué dibujo va su boca y cuál es: recorre la frase
    /// desde que empezó. Una frase nueva (otro texto u otra página) vuelve a
    /// empezar.
    fn estado_boca(&self) -> Option<(IdActor, u64, u64, Option<FormaBoca>, bool)> {
        let (id, texto) = self.frase_actual()?;
        let ahora = self.reloj.instante_ms();
        let mut huella = DefaultHasher::new();
        texto.hash(&mut huella);
        let huella = huella.finish();
        let inicio = match self.frase_hablada.get() {
            Some((quien, h, inicio)) if quien == id && h == huella => inicio,
            _ => {
                self.frase_hablada.set(Some((id, huella, ahora)));
                ahora
            }
        };
        let mut semilla = DefaultHasher::new();
        (id, huella).hash(&mut semilla);
        let ms = ahora.saturating_sub(inicio);
        Some((
            id,
            huella,
            crate::boca::paso_de(ms),
            crate::boca::forma_boca(&texto, ms, semilla.finish()),
            crate::boca::grita(&texto),
        ))
    }

    fn boca_actual(&self) -> Option<(IdActor, Option<FormaBoca>)> {
        self.estado_boca().map(|(id, _, _, forma, _)| (id, forma))
    }

    /// Una sílaba por cada dibujo nuevo con la boca abierta, con la voz de
    /// quien habla (PLAN-2026-104).
    fn silaba_nueva(&mut self) -> Option<SonidoCombate> {
        let (id, huella, paso, forma, grita) = self.estado_boca()?;
        if self.ultima_silaba == Some((huella, paso)) {
            return None;
        }
        self.ultima_silaba = Some((huella, paso));
        let voz = self.vista_de(id)?.voz;
        Some(SonidoCombate::Habla(crate::audio::SilabaVoz {
            voz,
            forma: forma?,
            grita,
        }))
    }

    /// Si alguien sigue diciendo su frase: la boca pide un pulso más corto.
    fn boca_en_movimiento(&self) -> bool {
        let Some((_, texto)) = self.frase_actual() else {
            return false;
        };
        let inicio = self.frase_hablada.get().map_or(0, |f| f.2);
        self.reloj.instante_ms().saturating_sub(inicio) < crate::boca::duracion_ms(&texto)
    }

    fn hablante_actual(&self) -> Option<IdActor> {
        match &self.vista {
            VistaSesion::PresentandoEvento(v) | VistaSesion::EsperandoDecisionEvento(v) => {
                v.hablante
            }
            VistaSesion::Preparacion(p) => match &p.momento {
                desert_tiger_app::MomentoPreparacion::Dice { actor, .. } => Some(*actor),
                _ => None,
            },
            _ => None,
        }
    }

    /// Cuántas piezas del montaje ya dejaron la mesa: una cada medio
    /// segundo. Lo usan la mesa y los retratos.
    fn piezas_movidas(&self, p: &desert_tiger_app::VistaPreparacion) -> usize {
        let desert_tiger_app::MomentoPreparacion::Montaje { piezas } = &p.momento else {
            return 0;
        };
        let ahora = self.reloj.paso_250_ms();
        let inicio = match self.inicio_montaje.get() {
            Some((id, paso, inicio)) if id == p.id && paso == p.paso => inicio,
            _ => {
                self.inicio_montaje.set(Some((p.id, p.paso, ahora)));
                ahora
            }
        };
        (ahora.saturating_sub(inicio) / 2).min(piezas.len())
    }

    /// Lo que ya tiene puesto cada uno en la viñeta (contrato 22, §7).
    fn equipo_puesto(&self) -> Vec<(IdActor, desert_tiger_app::EquipoPuesto)> {
        let VistaSesion::Preparacion(p) = &self.vista else {
            return vec![];
        };
        let desert_tiger_app::MomentoPreparacion::Montaje { piezas } = &p.momento else {
            return vec![];
        };
        let mut puestos: Vec<(IdActor, desert_tiger_app::EquipoPuesto)> = vec![];
        for (actor, pieza) in &piezas[..self.piezas_movidas(p)] {
            match puestos.iter_mut().find(|(a, _)| a == actor) {
                Some((_, e)) => e.poner(pieza.pieza),
                None => {
                    let mut e = desert_tiger_app::EquipoPuesto::default();
                    e.poner(pieza.pieza);
                    puestos.push((*actor, e));
                }
            }
        }
        puestos
    }

    /// La viñeta antes del combate (contrato 21, §10), sobre el mapa con
    /// los retratos.
    fn dibujar_preparacion(
        &self,
        frame: &mut Frame<'_>,
        region: Rect,
        p: &desert_tiger_app::VistaPreparacion,
    ) {
        use crate::preparacion::{
            LineaGlobo, dibujar_globo, dibujar_mesa, dibujar_subtitulo, oracion_globo,
        };
        use desert_tiger_app::MomentoPreparacion as M;
        let exterior = self.area_retratos_mapa.get().unwrap_or(region);
        let mundo = &self.ultima_vista_mundo;
        let retratos: Vec<(IdActor, i64, i64, i64)> = disposicion_retratos(mundo, exterior)
            .map(|(a, x, y)| (a.id, x, a.retrato.base().ancho() as i64, y))
            .collect();
        let arriba_retratos = retratos
            .iter()
            .map(|r| r.3)
            .min()
            .unwrap_or(i64::from(region.bottom()));
        let escena = Rect::new(
            region.x,
            region.y,
            region.width,
            (arriba_retratos - i64::from(region.y)).clamp(0, i64::from(region.height)) as u16,
        );
        // El montaje: las piezas dejan la mesa de a una, cada medio segundo.
        let mut mesa = p.mesa.clone();
        if let M::Montaje { piezas } = &p.momento {
            for (_, pieza) in &piezas[..self.piezas_movidas(p)] {
                if let Some(i) = mesa.iter().position(|m| m.nombre == pieza.nombre) {
                    mesa.remove(i);
                }
            }
        }
        // Mientras alguien habla, abajo queda lugar para el subtítulo.
        let reserva = if matches!(p.momento, M::Dice { .. }) {
            region
                .bottom()
                .saturating_sub(self.area_dialogo.get().y)
                .saturating_sub(region.bottom().saturating_sub(escena.bottom()))
        } else {
            0
        };
        dibujar_mesa(frame, escena, &mesa, reserva);
        let jugador = mundo.jugador.id;
        let cabeza = retratos
            .iter()
            .find(|r| r.0 == jugador)
            .map(|&(_, x, ancho, y)| (x + ancho / 2, y))
            .unwrap_or((i64::from(region.x) + 4, i64::from(region.bottom())));
        let envolver = |t: &str| -> Vec<LineaGlobo> {
            paginar_con_medidas(t, 50, 100)
                .into_iter()
                .flat_map(|pag| pag.lines().map(str::to_owned).collect::<Vec<_>>())
                .map(|texto| LineaGlobo {
                    texto,
                    negrita: false,
                    resalte: None,
                })
                .collect()
        };
        match &p.momento {
            M::Dice {
                actor,
                nombre,
                texto,
            } => {
                let area = self.area_dialogo.get();
                let lineas: Vec<String> = paginar_con_medidas(
                    texto,
                    usize::from(area.width.saturating_sub(4)).max(1),
                    100,
                )
                .into_iter()
                .flat_map(|pag| pag.lines().map(str::to_owned).collect::<Vec<_>>())
                .collect();
                dibujar_subtitulo(frame, area, Some(nombre), &lineas, self.colores_de(*actor));
            }
            M::Pista { texto } => dibujar_globo(frame, region, cabeza, &envolver(texto)),
            M::Pregunta { texto } => {
                let mut l = envolver(texto);
                l.push(LineaGlobo {
                    texto: String::new(),
                    negrita: false,
                    resalte: None,
                });
                l.push(LineaGlobo {
                    texto: "[S] Sí    [N] No".into(),
                    negrita: true,
                    resalte: None,
                });
                dibujar_globo(frame, region, cabeza, &l);
            }
            M::Globo { partes, actual, .. } => {
                // Solo la oración: la parte que se elige, en amarillo.
                let pedazos: Vec<String> = partes.iter().map(|p| p.texto.clone()).collect();
                let l = oracion_globo(&pedazos, *actual, 50);
                dibujar_globo(frame, region, cabeza, &l);
            }
            M::Montaje { .. } | M::Anochece => {}
        }
    }

    fn evento(&self) -> Option<&desert_tiger_app::VistaEvento> {
        match &self.vista {
            VistaSesion::PresentandoEvento(v) | VistaSesion::EsperandoDecisionEvento(v) => Some(v),
            _ => None,
        }
    }
    fn vista_tiene_detalle(&self) -> bool {
        match &self.vista {
            VistaSesion::PresentandoEvento(v) | VistaSesion::EsperandoDecisionEvento(v) => {
                v.detalle.is_some()
            }
            VistaSesion::PresentandoAccion(fragmento) => !fragmento.detalle.is_empty(),
            VistaSesion::EsperandoDecision(decision) => {
                !decision.detalle.is_empty()
                    || decision
                        .opciones
                        .iter()
                        .any(|opcion| opcion.detalle.is_some())
            }
            _ => false,
        }
    }

    /// Quien habla: del grupo, o de su presentación.
    fn vista_de(&self, id: IdActor) -> Option<VistaActor> {
        let mundo = &self.ultima_vista_mundo;
        mundo
            .companeros
            .iter()
            .chain(std::iter::once(&mundo.jugador))
            .find(|a| a.id == id)
            .cloned()
            .or_else(|| self.actor_interlocutor(id))
    }

    fn colores_de(&self, id: IdActor) -> Option<desert_tiger_app::ColoresActor> {
        self.vista_de(id).map(|a| a.colores)
    }

    fn actor_interlocutor(&self, id: IdActor) -> Option<VistaActor> {
        let alternativo = self.retratos.get(&id);
        let mut actor = self.partida.presentacion_actor(id).ok().or_else(|| {
            alternativo.map(|retrato| VistaActor {
                nombre: self.partida.nombre_actor_dialogo(id),
                id,
                colores: retrato.colores_calculados(),
                voz: desert_tiger_app::VozActor::default(),
                retrato: retrato.clone(),
                expresion: None,
            })
        })?;
        if let Some(retrato) = alternativo {
            actor.retrato = retrato.clone();
        }
        actor.expresion = self.evento().and_then(|v| v.expresion.clone());
        Some(actor)
    }

    fn paginas_evento(&self, v: &desert_tiger_app::VistaEvento) -> Vec<String> {
        if self.mostrar_detalle {
            return paginar_texto(v.detalle.as_deref().unwrap_or(""));
        }
        if v.hablante.is_some() {
            let area = self.area_dialogo.get();
            paginar_con_medidas(
                &v.texto,
                usize::from(area.width).max(1),
                usize::from(area.height.saturating_sub(2)).max(1),
            )
        } else {
            paginar_texto(&v.texto)
        }
    }
    fn paginas_vigentes(&self) -> usize {
        if let Some(v) = self.evento() {
            return self.paginas_evento(v).len();
        }
        if let Some(d) = self.decision_planificacion() {
            return if self.mostrar_detalle {
                paginar_texto(&crate::planificacion_rutas::detalle(
                    d,
                    self.planificacion.foco,
                ))
                .len()
            } else if !self.planificacion.eligiendo {
                paginar_texto(&d.texto).len()
            } else {
                1
            };
        }
        match &self.vista {
            VistaSesion::PresentandoAccion(fragmento) => {
                paginas_fragmento(fragmento, self.mostrar_detalle).len()
            }
            VistaSesion::EsperandoDecision(decision) => {
                if self.mostrar_detalle {
                    paginas_detalle_decision(decision, self.pagina_antes_detalle).len()
                } else {
                    paginas_decision(decision).len()
                }
            }
            VistaSesion::Fin(fin) => paginas_fin(fin).len(),
            _ => 1,
        }
    }

    /// Si el evento espera que elija: hay opciones y ya leyó todo.
    fn eligiendo_evento(&self, v: &desert_tiger_app::VistaEvento) -> bool {
        !v.opciones.is_empty()
            && !self.mostrar_detalle
            && self.pagina + 1 >= self.paginas_evento(v).len()
    }

    /// Las opciones, una debajo de la otra, con la elegida resaltada entera.
    fn lineas_opciones(
        &self,
        v: &desert_tiger_app::VistaEvento,
        ancho: usize,
        recursos: &RecursosVisuales,
    ) -> Vec<Line<'static>> {
        if !self.eligiendo_evento(v) {
            return vec![];
        }
        let mut lineas = vec![];
        for (i, o) in v.opciones.iter().enumerate() {
            let elegida = i == self.foco_evento;
            let estilo = if elegida {
                recursos.ui.foco
            } else {
                recursos.ui.texto_normal
            };
            let renglones = paginar_con_medidas(&o.texto, ancho.saturating_sub(4).max(1), 1);
            for (j, r) in renglones.iter().enumerate() {
                let marca = if elegida && j == 0 { " > " } else { "   " };
                let mut texto = format!("{marca}{r}");
                let falta = ancho.saturating_sub(UnicodeWidthStr::width(texto.as_str()));
                texto.push_str(&" ".repeat(falta));
                lineas.push(Line::styled(texto, estilo));
            }
        }
        lineas
    }

    /// Las opciones cuando alguien habla: un recuadro con el borde de abajo
    /// en `techo`, donde empieza lo que dice.
    fn dibujar_opciones_dialogo(
        &self,
        frame: &mut Frame<'_>,
        region: Rect,
        techo: u16,
        v: &desert_tiger_app::VistaEvento,
        recursos: &RecursosVisuales,
    ) {
        let maximo = usize::from(region.width.saturating_sub(4)).min(70);
        let ancho = v
            .opciones
            .iter()
            .map(|o| UnicodeWidthStr::width(o.texto.as_str()) + 4)
            .max()
            .unwrap_or(0)
            .clamp(24.min(maximo), maximo);
        let lineas = self.lineas_opciones(v, ancho, recursos);
        if lineas.is_empty() {
            return;
        }
        let alto = (lineas.len() as u16 + 2).min(region.height);
        let y = techo.saturating_sub(alto).max(region.y);
        let ancho = ancho as u16 + 2;
        let recuadro = Rect::new(region.x + (region.width - ancho) / 2, y, ancho, alto);
        frame.render_widget(Clear, recuadro);
        frame.render_widget(
            Paragraph::new(lineas).block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(Span::styled("Qué hacer", recursos.ui.titulo))
                    .style(recursos.ui.marco),
            ),
            recuadro,
        );
    }

    fn dibujar_ventana(
        &self,
        frame: &mut Frame<'_>,
        area: Rect,
        titulo: &str,
        texto: &str,
        escena: Option<desert_tiger_app::ClaveEscena>,
        recursos: &RecursosVisuales,
    ) {
        self.dibujar_ventana_con(frame, area, titulo, texto, escena, &[], recursos);
    }

    /// La ventana, con las opciones de un evento debajo del texto.
    #[allow(clippy::too_many_arguments)]
    fn dibujar_ventana_con(
        &self,
        frame: &mut Frame<'_>,
        area: Rect,
        titulo: &str,
        texto: &str,
        escena: Option<desert_tiger_app::ClaveEscena>,
        opciones: &[Line<'static>],
        recursos: &RecursosVisuales,
    ) {
        let ancho = 72.min(area.width.saturating_sub(4)).max(40);
        // Reservamos espacio real para las ocho líneas paginadas y el arte:
        // una ventana fija de doce filas ocultaba las últimas líneas del relato.
        let arte = escena.and_then(|clave| recursos.escena(clave)).or_else(|| {
            self.evento()
                .filter(|_| !self.mostrar_detalle && !self.confirmar_salida)
                .and_then(|v| v.ilustracion.as_deref())
                .and_then(|k| recursos.ilustracion_evento(k))
        });
        let arte = arte.map(|a| &a[..a.len().min(usize::from(area.height.saturating_sub(14)))]);
        let filas_arte = arte.map_or(0, |filas| filas.len() + 1);
        let filas_opciones = opciones.len() + usize::from(!opciones.is_empty());
        let alto = (filas_arte + texto.lines().count() + filas_opciones + 2)
            .max(12)
            .min(usize::from(area.height.saturating_sub(2)))
            .max(7) as u16;
        let ventana = Rect::new(
            area.x + (area.width - ancho) / 2,
            area.y + (area.height - alto) / 2,
            ancho,
            alto,
        );
        frame.render_widget(Clear, ventana);
        let bloque = Block::default()
            .borders(Borders::ALL)
            .title(Span::styled(titulo, recursos.ui.titulo))
            .style(recursos.ui.marco);
        let interior = bloque.inner(ventana);
        frame.render_widget(bloque, ventana);
        let mut lineas = Vec::new();
        if let Some(arte) = arte {
            lineas.extend(
                arte.iter()
                    .map(|fila| Line::styled(fila.clone(), recursos.ui.destacado)),
            );
            lineas.push(Line::default());
        }
        lineas.extend(
            texto
                .lines()
                .map(|linea| Line::styled(linea.to_owned(), recursos.ui.texto_normal)),
        );
        if !opciones.is_empty() {
            lineas.push(Line::default());
            lineas.extend(opciones.iter().cloned());
            // Si no entra todo, se va lo de arriba: las opciones se ven siempre.
            let sobran = lineas.len().saturating_sub(usize::from(interior.height));
            lineas.drain(..sobran);
        }
        frame.render_widget(
            Paragraph::new(lineas).wrap(ratatui::widgets::Wrap { trim: false }),
            interior,
        );
    }

    fn dibujar_confirmacion(&self, frame: &mut Frame<'_>, area: Rect, recursos: &RecursosVisuales) {
        self.dibujar_ventana(
            frame,
            area,
            "Salir",
            "La partida actual no se guardará. ¿Quieres salir del juego?",
            None,
            recursos,
        );
    }

    fn dibujar_confirmacion_compacta(&self, frame: &mut Frame<'_>, recursos: &RecursosVisuales) {
        frame.render_widget(
            Paragraph::new("Salir: [S] Sí  [N] No  [Esc] Cancelar").style(recursos.ui.error),
            frame.area(),
        );
    }
}

// Las coordenadas solo ordenan el foco visual; los destinos permitidos siguen
// siendo exactamente los que entregó la aplicación.
fn foco_mas_cercano(
    destinos: &[IdLugar],
    lugares: &[desert_tiger_app::VistaLugar],
    origen: desert_tiger_app::CoordenadaMapa,
) -> Option<usize> {
    destinos
        .iter()
        .enumerate()
        .filter_map(|(indice, id)| {
            let punto = lugares
                .iter()
                .find(|lugar| lugar.id == *id)?
                .coordenada_central;
            let dx = punto.x.abs_diff(origen.x) as f64;
            let dy = punto.y.abs_diff(origen.y) as f64;
            let distancia = dx * dx + dy * dy;
            Some((indice, *id, distancia))
        })
        .min_by(|a, b| a.2.total_cmp(&b.2).then_with(|| a.1.cmp(&b.1)))
        .map(|(indice, _, _)| indice)
}

fn destinos_viaje(mundo: &VistaMundo) -> Option<&[IdLugar]> {
    mundo.acciones.iter().find_map(|a| match a {
        AccionDisponible::Viajar { destinos } => Some(destinos.as_slice()),
        AccionDisponible::Acampar
        | AccionDisponible::Atacar { .. }
        | AccionDisponible::Rescatar { .. }
        | AccionDisponible::Recuperar { .. } => None,
    })
}

fn atajos_decision(decision: &VistaDecision) -> Vec<(char, desert_tiger_app::IdOpcionVista)> {
    let mut usados = BTreeSet::from(['d', 'q']);
    decision
        .opciones
        .iter()
        .enumerate()
        .map(|(indice, opcion)| {
            if indice > 0 && indice % 24 == 0 {
                usados = BTreeSet::from(['d', 'q']);
            }
            let preferida = opcion
                .texto
                .chars()
                .find(|c| c.is_ascii_alphabetic() && !usados.contains(&c.to_ascii_lowercase()))
                .map(|c| c.to_ascii_lowercase());
            let tecla = preferida
                .or_else(|| ('a'..='z').find(|c| !usados.contains(c)))
                .unwrap_or('?');
            usados.insert(tecla);
            (tecla, opcion.id)
        })
        .collect()
}

fn paginas_fragmento(fragmento: &VistaFragmento, detalle: bool) -> Vec<String> {
    if detalle {
        paginar_texto(&format!("DETALLES\n{}", fragmento.detalle.join("\n\n")))
    } else {
        paginar_texto(&fragmento.texto)
    }
}

fn inicio_opciones_decision(decision: &VistaDecision, pagina: usize) -> Option<usize> {
    let paginas_relato = paginar_texto(&decision.texto).len();
    let inicio = pagina.checked_sub(paginas_relato.saturating_sub(1))? * OPCIONES_POR_PAGINA;
    (inicio < decision.opciones.len()).then_some(inicio)
}

fn paginas_decision(decision: &VistaDecision) -> Vec<String> {
    let mut paginas = paginar_texto(&decision.texto);
    if let Some(ultima) = paginas.last().cloned() {
        // La primera opción aparece al terminar de leer; las restantes conservan
        // ese contexto, cada una con su página de la barra de acciones.
        paginas.extend(std::iter::repeat_n(
            ultima,
            decision
                .opciones
                .len()
                .div_ceil(OPCIONES_POR_PAGINA)
                .saturating_sub(1),
        ));
    }
    paginas
}

fn paginas_detalle_decision(decision: &VistaDecision, pagina_origen: usize) -> Vec<String> {
    let mut texto = format!("DETALLES\n{}", decision.detalle.join("\n\n"));
    if let Some(inicio) = inicio_opciones_decision(decision, pagina_origen) {
        let atajos = atajos_decision(decision);
        for (i, opcion) in decision
            .opciones
            .iter()
            .enumerate()
            .skip(inicio)
            .take(OPCIONES_POR_PAGINA)
        {
            if let Some(detalle) = &opcion.detalle {
                texto.push_str(&format!(
                    "\n\n[{}] {}\n{detalle}",
                    atajos[i].0.to_ascii_uppercase(),
                    opcion.texto
                ));
            }
        }
    }
    paginar_texto(&texto)
}

fn titulo_paginado(titulo: &str, pagina: usize, total: usize) -> String {
    if total > 1 {
        format!("{titulo} · {}/{}", pagina + 1, total)
    } else {
        titulo.to_owned()
    }
}

/// El epílogo y, después, la crónica.
fn paginas_fin(fin: &desert_tiger_app::VistaFin) -> Vec<String> {
    let mut paginas = vec![fin.texto.clone()];
    if !fin.cronica.is_empty() {
        paginas.extend(paginar_con_medidas(&fin.cronica, ANCHO_TEXTO_VINETA, 14));
    }
    paginas
}
fn paginar_texto(texto: &str) -> Vec<String> {
    paginar_con_medidas(texto, ANCHO_TEXTO_VINETA, LINEAS_POR_PAGINA)
}

pub(crate) fn paginar_con_medidas(texto: &str, ancho: usize, alto: usize) -> Vec<String> {
    let mut lineas = Vec::new();
    for parrafo in texto.split('\n') {
        if parrafo.is_empty() {
            lineas.push(String::new());
            continue;
        }
        let mut linea = String::new();
        for palabra in parrafo.split_whitespace() {
            let separador = usize::from(!linea.is_empty());
            let ancho_linea = linea
                .chars()
                .map(|caracter| caracter.width().unwrap_or(0))
                .sum::<usize>();
            let ancho_palabra = palabra
                .chars()
                .map(|caracter| caracter.width().unwrap_or(0))
                .sum::<usize>();
            if ancho_linea + separador + ancho_palabra > ancho && !linea.is_empty() {
                lineas.push(std::mem::take(&mut linea));
            }
            if ancho_palabra > ancho {
                let mut fragmento = String::new();
                let mut ancho_fragmento = 0;
                for caracter in palabra.chars() {
                    let ancho_caracter = caracter.width().unwrap_or(0);
                    if ancho_fragmento + ancho_caracter > ancho && !fragmento.is_empty() {
                        lineas.push(std::mem::take(&mut fragmento));
                        ancho_fragmento = 0;
                    }
                    fragmento.push(caracter);
                    ancho_fragmento += ancho_caracter;
                }
                linea = fragmento;
                continue;
            }
            if !linea.is_empty() {
                linea.push(' ');
            }
            linea.push_str(palabra);
        }
        lineas.push(linea);
    }
    let mut paginas = lineas
        .chunks(alto)
        .map(|lineas| lineas.join("\n"))
        .collect::<Vec<_>>();
    if paginas.is_empty() {
        paginas.push(String::new());
    }
    paginas
}

fn contexto_mundo(mundo: &VistaMundo) -> String {
    if mundo.causa_indisponibilidad == Some(CausaIndisponibilidad::JugadorMuerto) {
        return "El personaje jugador está muerto y no puede actuar.".to_owned();
    }
    if let Some(resumen) = &mundo.resumen_npc_reciente
        && let Some(entrada) = resumen.entradas().first()
    {
        let actividad = resumen
            .cronologias()
            .first()
            .map(|cronologia| {
                format!(
                    " {} escenas; {} simulados.",
                    cronologia.escenas, cronologia.tiempo_visible
                )
            })
            .unwrap_or_default();
        return match entrada {
            EntradaResumenNpc::ViajeCompletado { .. } => {
                format!("Un actor completó un viaje mientras transcurría el tiempo.{actividad}")
            }
            EntradaResumenNpc::ViajeInterrumpido { .. } => {
                format!("Un actor intentó viajar, pero interrumpió el recorrido.{actividad}")
            }
            EntradaResumenNpc::SolicitudViajeRechazada { .. } => {
                "Error: una acción de un NPC fue rechazada.".to_owned()
            }
            EntradaResumenNpc::ErrorPolitica { .. } => {
                "Error: la política de un NPC no pudo evaluarse.".to_owned()
            }
        };
    }
    if destinos_viaje(mundo).is_some_and(<[IdLugar]>::is_empty) {
        "No hay destinos disponibles para viajar.".to_owned()
    } else {
        "Elige una acción en el mundo.".to_owned()
    }
}

fn texto_progreso(progreso: &desert_tiger_app::VistaProgresoViaje) -> String {
    let siguiente = progreso
        .nombre_siguiente_lugar
        .as_deref()
        .map(|nombre| format!(" · siguiente: {nombre}"))
        .unwrap_or_default();
    format!(
        "{} · {:02}/{:02}/{} · {}{siguiente}",
        progreso.nombre_lugar_confirmado,
        progreso.fecha_proyectada.dia(),
        progreso.fecha_proyectada.mes().numero(),
        progreso.fecha_proyectada.anio(),
        progreso.tiempo_transcurrido,
    )
}

fn texto_error_intencion(error: ErrorIntencion) -> String {
    match error {
        ErrorIntencion::CampamentoNoVigente => "el campamento ya no está vigente",
        ErrorIntencion::AcampadaRechazada(_) => "no se puede abrir el campamento",
        ErrorIntencion::FaseIncompatible => "esa orden no está disponible ahora",
        ErrorIntencion::FragmentoNoVigente => "esa viñeta ya no está vigente",
        ErrorIntencion::DecisionNoVigente => "esa decisión ya no está vigente",
        ErrorIntencion::OpcionNoVigente => "esa opción ya no está vigente",
        ErrorIntencion::AccionRechazada(_) => "la acción fue rechazada por el mundo",
    }
    .to_owned()
}

fn normalizar_letra(tecla: KeyCode) -> Option<char> {
    match tecla {
        KeyCode::Char(c) if c.is_ascii_alphabetic() => Some(c.to_ascii_lowercase()),
        _ => None,
    }
}

fn estilo_mapa_observado(
    mundo: &VistaMundo,
    coordenada: desert_tiger_app::CoordenadaMapa,
    estilo: Style,
    recursos: &RecursosVisuales,
) -> Option<Style> {
    match mundo.mapa.visibilidad_en(coordenada) {
        VisibilidadTile::Desconocido => None,
        VisibilidadTile::Recordado => Some(recursos.estilo_recordado()),
        VisibilidadTile::Visible => Some(estilo),
    }
}

fn estilo_lugar_mapa(
    lugar: &VistaLugar,
    foco: Option<IdLugar>,
    recursos: &RecursosVisuales,
) -> Style {
    let estilo = if foco == Some(lugar.id) {
        recursos.ui.foco
    } else if lugar.es_region() {
        recursos.estilo_region(&lugar.caracteristicas)
    } else {
        recursos.estilo_lugar(&lugar.caracteristicas)
    };
    // Símbolo y rótulo controlan su intensidad, sin heredar la del tile.
    estilo
        .remove_modifier(Modifier::BOLD | Modifier::DIM)
        .add_modifier(estilo.add_modifier)
}

#[derive(Clone, Copy)]
struct GeometriaMapa {
    area: Rect,
    origen_x: usize,
    origen_y: usize,
    margen_x: usize,
    margen_y: usize,
    ancho: usize,
    alto: usize,
}

impl GeometriaMapa {
    fn a_mapa(self, x: u16, y: u16) -> Option<desert_tiger_app::CoordenadaMapa> {
        let vx = usize::from(x.checked_sub(self.area.x)?);
        let vy = usize::from(y.checked_sub(self.area.y)?);
        if vx >= usize::from(self.area.width) || vy >= usize::from(self.area.height) {
            return None;
        }
        let x = vx.checked_sub(self.margen_x)?.checked_add(self.origen_x)?;
        let y = vy.checked_sub(self.margen_y)?.checked_add(self.origen_y)?;
        (x < self.ancho && y < self.alto).then_some(desert_tiger_app::CoordenadaMapa { x, y })
    }

    fn a_pantalla(self, coordenada: desert_tiger_app::CoordenadaMapa) -> Option<(u16, u16)> {
        if coordenada.x >= self.ancho || coordenada.y >= self.alto {
            return None;
        }
        proyectar(
            coordenada,
            self.area,
            self.origen_x,
            self.origen_y,
            self.margen_x,
            self.margen_y,
        )
    }
}

fn nombre_recuperacion(acciones: &[AccionDisponible]) -> Option<&'static str> {
    let personas = acciones
        .iter()
        .any(|a| matches!(a, AccionDisponible::Rescatar { objetivos } if !objetivos.is_empty()));
    let objetos = acciones
        .iter()
        .any(|a| matches!(a, AccionDisponible::Recuperar { objetivos } if !objetivos.is_empty()));
    match (personas, objetos) {
        (true, true) => Some("[R] Recuperar"),
        (true, false) => Some("[R] Rescatar"),
        (false, true) => Some("[R] Robar"),
        (false, false) => None,
    }
}

fn origen_eje(mapa: usize, vista: usize, objetivo: usize) -> (usize, usize) {
    if mapa <= vista {
        (0, (vista - mapa) / 2)
    } else {
        (objetivo.saturating_sub(vista / 2).min(mapa - vista), 0)
    }
}

fn proyectar(
    coordenada: desert_tiger_app::CoordenadaMapa,
    area: Rect,
    origen_x: usize,
    origen_y: usize,
    margen_x: usize,
    margen_y: usize,
) -> Option<(u16, u16)> {
    let vx = coordenada.x.checked_sub(origen_x)?.checked_add(margen_x)?;
    let vy = coordenada.y.checked_sub(origen_y)?.checked_add(margen_y)?;
    if vx >= usize::from(area.width) || vy >= usize::from(area.height) {
        return None;
    }
    Some((
        area.x + u16::try_from(vx).ok()?,
        area.y + u16::try_from(vy).ok()?,
    ))
}

pub(crate) fn disposicion_retratos(
    mundo: &VistaMundo,
    area: Rect,
) -> impl Iterator<Item = (&VistaActor, i64, i64)> {
    mundo
        .companeros
        .iter()
        .chain(std::iter::once(&mundo.jugador))
        .scan(
            (i64::from(area.x), None::<usize>),
            move |(x, anterior), actor| {
                let base = actor.retrato.base();
                if let Some(ancho) = *anterior {
                    let solapamiento = 1.max(ancho.min(base.ancho()) / 4);
                    *x = x.saturating_add(i64::try_from(ancho - solapamiento).unwrap_or(i64::MAX));
                }
                *anterior = Some(base.ancho());
                let y = i64::from(area.bottom())
                    .saturating_sub(i64::try_from(base.alto()).unwrap_or(i64::MAX));
                Some((actor, *x, y))
            },
        )
}

pub(crate) fn dibujar_retratos(
    frame: &mut Frame<'_>,
    area: Rect,
    recorte: Rect,
    mundo: &VistaMundo,
    recursos: &RecursosVisuales,
    paso: usize,
    musica: bool,
) -> i64 {
    dibujar_retratos_dialogo(frame, area, recorte, mundo, recursos, paso, musica, None, &[])
}

/// Dibuja los retratos del grupo; `vestidos` es lo que lleva puesto cada
/// uno (contrato 22): va encima, como la última capa.
#[allow(clippy::too_many_arguments)]
pub(crate) fn dibujar_retratos_dialogo(
    frame: &mut Frame<'_>,
    area: Rect,
    recorte: Rect,
    mundo: &VistaMundo,
    recursos: &RecursosVisuales,
    paso: usize,
    musica: bool,
    hablante: Option<(IdActor, Option<FormaBoca>)>,
    vestidos: &[(IdActor, desert_tiger_app::EquipoPuesto)],
) -> i64 {
    let mut fin = i64::from(area.x);
    for (actor, x, inicio_y) in disposicion_retratos(mundo, area) {
        let retrato = &actor.retrato;
        let boca = hablante.filter(|h| h.0 == actor.id).and_then(|h| h.1);
        let capas = retrato.capas(
            expresion_retrato(actor, musica),
            parpadeando(actor, paso),
            boca,
        );
        let equipo = vestido(actor, &capas, vestidos);
        let origen_equipo = desert_tiger_app::PosicionRetrato { x: 0, y: 0 };
        for (origen, grafico) in capas
            .into_iter()
            .flatten()
            .chain(equipo.as_ref().map(|g| (origen_equipo, g)))
        {
            let px = x.saturating_add(i64::try_from(origen.x).unwrap_or(i64::MAX));
            let py = inicio_y.saturating_add(i64::try_from(origen.y).unwrap_or(i64::MAX));
            dibujar_grafico_retrato(frame, recorte, px, py, grafico, recursos);
            if hablante.is_some_and(|h| h.0 != actor.id) {
                for (i, celda) in grafico.celdas().iter().enumerate() {
                    if celda.glifo == ' ' || grafico.ancho() == 0 {
                        continue;
                    }
                    let x = px + (i % grafico.ancho()) as i64;
                    let y = py + (i / grafico.ancho()) as i64;
                    if x >= recorte.x as i64
                        && x < recorte.right() as i64
                        && y >= recorte.y as i64
                        && y < recorte.bottom() as i64
                        && let Some(c) = frame.buffer_mut().cell_mut((x as u16, y as u16))
                    {
                        c.fg = gris_dialogo(c.fg);
                        c.bg = gris_dialogo(c.bg);
                    }
                }
            }
        }
        fin = x.saturating_add(i64::try_from(retrato.base().ancho()).unwrap_or(i64::MAX));
    }
    fin
}

/// El equipo de `actor` sobre su retrato, si lleva algo.
fn vestido(
    actor: &VistaActor,
    capas: &[Option<(desert_tiger_app::PosicionRetrato, &GraficoRetrato)>],
    vestidos: &[(IdActor, desert_tiger_app::EquipoPuesto)],
) -> Option<GraficoRetrato> {
    let (_, puesto) = vestidos
        .iter()
        .find(|(id, p)| *id == actor.id && !p.vacio())?;
    Some(desert_tiger_app::vestir(
        &actor.retrato,
        capas,
        puesto,
        actor.colores.secundario,
        crate::preparacion::CATALOGO_EQUIPO.get(),
    ))
}

fn gris_dialogo(color: Color) -> Color {
    match color {
        Color::Reset | Color::Black | Color::White | Color::Gray | Color::DarkGray => color,
        Color::Rgb(r, g, b) => {
            let l =
                ((2126 * u32::from(r) + 7152 * u32::from(g) + 722 * u32::from(b)) / 10000) as u8;
            Color::Rgb(l, l, l)
        }
        Color::Indexed(i) => match i {
            0 => Color::Black,
            1..=6 => Color::DarkGray,
            7..=15 => Color::Gray,
            16..=231 => {
                let n = i - 16;
                let r = u32::from(n / 36);
                let g = u32::from(n / 6 % 6);
                let b = u32::from(n % 6);
                let nivel = |v| if v == 0 { 0 } else { 55 + 40 * v };
                let l = ((2126 * nivel(r) + 7152 * nivel(g) + 722 * nivel(b)) / 10000) as u8;
                Color::Rgb(l, l, l)
            }
            _ => color,
        },
        Color::Red | Color::Green | Color::Yellow | Color::Blue | Color::Magenta | Color::Cyan => {
            Color::DarkGray
        }
        _ => Color::Gray,
    }
}

fn expresion_retrato(actor: &VistaActor, musica: bool) -> Option<&str> {
    if musica
        && actor
            .retrato
            .rostro()
            .is_some_and(|r| r.expresion("music").is_some())
    {
        Some("music")
    } else {
        actor.expresion.as_deref()
    }
}

fn parpadeando(actor: &VistaActor, paso: usize) -> bool {
    let Some(parpadeo) = actor.retrato.parpadeo() else {
        return false;
    };
    let intervalo = u128::from(parpadeo.intervalo_ms() / 250);
    let duracion = u128::from(parpadeo.duracion_ms() / 250);
    // Es un desfase visual estable por ID. Nunca consume azar de la Partida.
    let mut hash = DefaultHasher::new();
    actor.id.hash(&mut hash);
    let desfase = u128::from(hash.finish()) % intervalo;
    (paso as u128 + desfase) % intervalo >= intervalo - duracion
}

fn dibujar_grafico_retrato(
    frame: &mut Frame<'_>,
    area: Rect,
    x: i64,
    y: i64,
    grafico: &GraficoRetrato,
    recursos: &RecursosVisuales,
) {
    crate::dibujo_caracteres::dibujar_celdas(
        frame,
        area,
        x,
        y,
        grafico.ancho(),
        grafico.celdas(),
        recursos,
    );
}

fn poner_celda(frame: &mut Frame<'_>, x: u16, y: u16, caracter: char, estilo: Style) {
    if let Some(celda) = frame.buffer_mut().cell_mut((x, y)) {
        celda.set_char(caracter).set_style(estilo);
    }
}

/// Quienes cambiaron de casilla desde la vista anterior. Corre quien huye,
/// quien va en un bando que acomete o persigue, y quien avanzó más de una
/// casilla; el resto camina. Al que llevan en brazos no se lo oye: se oye a
/// quien lo carga. Quien nada tampoco pisa nada: suena el chapoteo.
/// Garganta de la ficha `id`: la gente tigre gruñe y bufa.
fn timbre_de(v: &desert_tiger_app::VistaEncuentro, id: usize) -> Timbre {
    match v.fichas.iter().find(|f| f.id == id).map(|f| f.voz) {
        Some(desert_tiger_app::VozFicha::Tigre) => Timbre::Tigre,
        _ => Timbre::Humano,
    }
}

fn andan(
    fichas: &[desert_tiger_app::FichaEncuentro],
    antes: &[(usize, (u16, u16, u16))],
    bandos: [desert_tiger_app::PasoVisible; 2],
    sin_pasos: &[usize],
) -> PasoCombate {
    use desert_tiger_app::{PasoVisible, PosturaFicha};
    let mut paso = PasoCombate::default();
    for f in fichas
        .iter()
        .filter(|f| !f.transportado && !f.salio && !sin_pasos.contains(&f.id))
    {
        let Some(&(_, (x, y, z))) = antes.iter().find(|(id, _)| *id == f.id) else {
            continue;
        };
        let distancia = x.abs_diff(f.x).max(y.abs_diff(f.y)).max(z.abs_diff(f.z));
        if distancia == 0 {
            continue;
        }
        let bando = bandos[usize::from(!f.aliado)];
        let corre =
            distancia > 1 || f.postura == PosturaFicha::Huye || bando == PasoVisible::Carrera;
        let cuenta = if corre {
            &mut paso.corren
        } else {
            &mut paso.marchan
        };
        *cuenta = cuenta.saturating_add(1);
    }
    paso
}

#[cfg(test)]
mod pruebas_pasos {
    use super::*;
    use desert_tiger_app::{FichaEncuentro, PasoVisible, PosturaFicha};

    fn ficha(id: usize, x: u16, aliado: bool) -> FichaEncuentro {
        FichaEncuentro {
            cautivo: false,
            rescatado: false,
            id,
            impacto: None,
            nombre: String::new(),
            x,
            y: 0,
            z: 0,
            aliado,
            golpes: 0,
            salio: false,
            transportado: false,
            postura: PosturaFicha::Firme,
            distraido: false,
            presente: false,
            gente: false,
            letra: 'E',
            lanza: false,
            corta: None,
            escudo: None,
            tiro: None,
            guardia: Default::default(),
            hacia: None,
            dormido: false,
            mira: None,
            voz: Default::default(),
            colores: None,
        }
    }

    #[test]
    fn se_oye_a_cada_uno_que_cambio_de_casilla() {
        let antes = [
            (0, (0, 0, 0)),
            (1, (5, 0, 0)),
            (2, (9, 0, 0)),
            (3, (3, 0, 0)),
        ];
        let mut huye = ficha(2, 10, false);
        huye.postura = PosturaFicha::Huye;
        let mut cargado = ficha(3, 4, true);
        cargado.transportado = true;
        let fichas = [
            ficha(0, 1, true),  // camina una casilla
            ficha(1, 5, true),  // quieto
            huye,               // corre: huye
            cargado,            // lo llevan: se oye a quien lo carga
            ficha(4, 2, false), // recién aparece: sin posición anterior
        ];
        let quietos = [PasoVisible::Quieto; 2];
        assert_eq!(
            andan(&fichas, &antes, quietos, &[]),
            PasoCombate {
                marchan: 1,
                corren: 1
            }
        );
        // El bando que acomete corre aunque avance una casilla.
        let acometen = [PasoVisible::Carrera, PasoVisible::Quieto];
        assert_eq!(
            andan(&fichas, &antes, acometen, &[]),
            PasoCombate {
                marchan: 0,
                corren: 2
            }
        );
        assert!(andan(&fichas, &[], quietos, &[]).quieto());
        // Quien nada cambió de casilla, pero no se le oyen los pasos.
        assert_eq!(
            andan(&fichas, &antes, acometen, &[0]),
            PasoCombate {
                marchan: 0,
                corren: 1
            }
        );
        assert!(andan(&fichas, &antes, quietos, &[0, 2]).quieto());
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    /// Pasa la viñeta antes del combate con las teclas, con todo como
    /// siempre (contrato 21, §5.1).
    fn pasar_vineta(i: &mut Interfaz) {
        let tecla = |c| KeyEvent::new(c, KeyModifiers::NONE);
        for _ in 0..200 {
            let VistaSesion::Preparacion(p) = &i.vista else {
                return;
            };
            match p.momento {
                desert_tiger_app::MomentoPreparacion::Pregunta { .. } => {
                    i.manejar_tecla(tecla(KeyCode::Char('n')))
                }
                _ => i.manejar_tecla(tecla(KeyCode::Enter)),
            }
        }
        panic!("la viñeta no termina");
    }
    use crossterm::event::KeyModifiers;
    use desert_tiger_app::{ConfiguracionPartida, cargar_contenido};
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use std::path::PathBuf;

    /// La tecla con que el jugador responde una decisión en las pruebas:
    /// el número de la carga o del abandono, o Enter para la opción por
    /// defecto.
    fn tecla_decision(v: &desert_tiger_app::VistaEncuentro) -> KeyCode {
        let d = v.decision.as_ref().unwrap();
        ["¡A la carga!", "Irse sin ellos"]
            .iter()
            .find_map(|r| d.opciones.iter().position(|o| o == r))
            .map_or(KeyCode::Enter, |n| {
                KeyCode::Char(char::from(b'1' + n as u8))
            })
    }

    #[test]
    fn objetos_terminal_robar_copa_y_verla_en_la_ficha_del_portador() {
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
        let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let tmp = std::env::temp_dir().join(format!("dt-objeto-ui-{}", std::process::id()));
        copiar(&raiz.join("content/base"), &tmp);
        let ruta = tmp.join("objects/copa_dos_mareas.ron");
        let texto = std::fs::read_to_string(&ruta)
            .unwrap()
            .replace("Lugar(\"nuris\")", "Lugar(\"costa_ambar\")");
        std::fs::write(ruta, texto).unwrap();
        // Este caso comprueba el glifo visible desde el inicio: en la costa,
        // sin nadie que gobierne el lugar, se pelea en campo abierto y se ve
        // todo. El palacio lo oculta hasta descubrir la habitación, cubierto
        // por las pruebas de sesión.
        let c = cargar_contenido(&tmp).unwrap();
        std::fs::remove_dir_all(tmp).unwrap();
        let mut i = Interfaz::nueva(
            Partida::nueva(&c, ConfiguracionPartida { semilla: Some(42) }).unwrap(),
        )
        .unwrap();
        for _ in 0..100 {
            match i.vista.clone() {
                VistaSesion::Disponible(_) => break,
                VistaSesion::PresentandoEvento(v) => {
                    i.enviar(IntencionFrontend::ContinuarEvento { presentacion: v.id })
                }
                VistaSesion::EsperandoDecisionEvento(v) => {
                    i.enviar(IntencionFrontend::ResponderEvento {
                        presentacion: v.id,
                        opcion: v.opciones[0].id,
                    })
                }
                VistaSesion::ProcesandoCierre { token } => {
                    i.enviar(IntencionFrontend::ContinuarCierre { token })
                }
                otra => panic!("prólogo: {otra:?}"),
            }
        }
        let tecla = |c| KeyEvent::new(c, KeyModifiers::NONE);
        assert_eq!(
            nombre_recuperacion(&i.ultima_vista_mundo.acciones),
            Some("[R] Robar")
        );
        let acciones = i.ultima_vista_mundo.acciones.clone();
        i.ultima_vista_mundo
            .acciones
            .push(AccionDisponible::Rescatar {
                objetivos: vec![desert_tiger_app::ObjetivoAtaque {
                    actor: desert_tiger_app::IdActor::desde_posicion(0).unwrap(),
                    nombre: "Persona de prueba".into(),
                }],
            });
        assert_eq!(
            nombre_recuperacion(&i.ultima_vista_mundo.acciones),
            Some("[R] Recuperar")
        );
        i.manejar_tecla(tecla(KeyCode::Char('r')));
        assert_eq!(i.objetivos_ataque.as_ref().unwrap().0.len(), 2);
        i.manejar_tecla(tecla(KeyCode::Esc));
        i.ultima_vista_mundo.acciones = acciones;
        i.manejar_tecla(tecla(KeyCode::Char('r')));
        assert!(i.seleccion_objeto);
        assert_eq!(
            i.objetivos_ataque.as_ref().unwrap().0[0].nombre(),
            "Copa de las Dos Mareas"
        );
        i.manejar_tecla(tecla(KeyCode::Enter));
        pasar_vineta(&mut i);
        assert!(matches!(&i.vista,VistaSesion::Encuentro(v) if v.recuperacion));
        let recursos = RecursosVisuales::cargar(&raiz.join("assets/terminal")).unwrap();
        let mut t = Terminal::new(TestBackend::new(80, 24)).unwrap();
        let mut pantalla = |i: &Interfaz| {
            t.draw(|f| i.dibujar(f, &recursos)).unwrap();
            t.backend()
                .buffer()
                .content
                .iter()
                .map(|c| c.symbol())
                .collect::<String>()
        };
        assert!(pantalla(&i).contains("RECUPERAR"));
        i.manejar_tecla(tecla(KeyCode::Enter));
        // La copa está guardada al fondo del salón: se dibuja cuando la ven.
        let mut vio_la_copa = false;
        for _ in 0..500 {
            if matches!(&i.vista,VistaSesion::Encuentro(v) if v.finalizado) {
                break;
            }
            if !vio_la_copa
                && matches!(&i.vista, VistaSesion::Encuentro(v) if v.objeto.as_ref().is_some_and(|o| !o.recogido))
            {
                assert!(pantalla(&i).contains("$"));
                vio_la_copa = true;
            }
            i.avanzar_animacion(Duration::from_secs(1));
        }
        assert!(vio_la_copa);
        assert!(matches!(&i.vista,VistaSesion::Encuentro(v) if v.finalizado));
        i.manejar_tecla(tecla(KeyCode::Enter));
        for _ in 0..100 {
            if matches!(i.vista, VistaSesion::Disponible(_)) {
                break;
            }
            i.avanzar_espera();
        }
        assert!(matches!(i.vista, VistaSesion::Disponible(_)));
        assert!(!i.texto_acciones().contains("[R] Robar"));
    }
    #[test]
    fn rescate_terminal_selector_y_extraccion_de_tamin() {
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
        let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let temporal = std::env::temp_dir().join(format!("dt-rescate-ui-{}", std::process::id()));
        copiar(&raiz.join("content/base"), &temporal);
        let archivo = temporal.join("actors/tamin.ron");
        let texto = std::fs::read_to_string(&archivo)
            .unwrap()
            .replace("Lugar(\"lomas_de_anir\")", "Lugar(\"costa_ambar\")");
        std::fs::write(archivo, texto).unwrap();
        let c = cargar_contenido(&temporal).unwrap();
        std::fs::remove_dir_all(temporal).unwrap();
        let mut i = Interfaz::nueva(
            Partida::nueva(&c, ConfiguracionPartida { semilla: Some(42) }).unwrap(),
        )
        .unwrap();
        for _ in 0..100 {
            match i.vista.clone() {
                VistaSesion::Disponible(_) => break,
                VistaSesion::PresentandoEvento(v) => {
                    i.enviar(IntencionFrontend::ContinuarEvento { presentacion: v.id })
                }
                VistaSesion::EsperandoDecisionEvento(v) => {
                    i.enviar(IntencionFrontend::ResponderEvento {
                        presentacion: v.id,
                        opcion: v.opciones[0].id,
                    })
                }
                VistaSesion::ProcesandoCierre { token } => {
                    i.enviar(IntencionFrontend::ContinuarCierre { token })
                }
                otra => panic!("prólogo: {otra:?}"),
            }
        }
        let tecla = |c| KeyEvent::new(c, KeyModifiers::NONE);
        i.manejar_tecla(tecla(KeyCode::Char('r')));
        assert!(i.seleccion_rescate);
        assert_eq!(i.objetivos_ataque.as_ref().unwrap().0[0].nombre(), "Tamin");
        i.manejar_tecla(tecla(KeyCode::Esc));
        assert!(i.objetivos_ataque.is_none());
        i.manejar_tecla(tecla(KeyCode::Char('r')));
        i.manejar_tecla(tecla(KeyCode::Enter));
        pasar_vineta(&mut i);
        assert!(matches!(&i.vista,VistaSesion::Encuentro(v) if v.rescate));
        let recursos = RecursosVisuales::cargar(&raiz.join("assets/terminal")).unwrap();
        let mut t = Terminal::new(TestBackend::new(80, 24)).unwrap();
        let mut pantalla = |i: &Interfaz| {
            t.draw(|f| i.dibujar(f, &recursos)).unwrap();
            t.backend()
                .buffer()
                .content
                .iter()
                .map(|c| c.symbol())
                .collect::<String>()
        };
        assert!(pantalla(&i).contains("RESCATE"));
        i.manejar_tecla(tecla(KeyCode::Enter));
        // Tamin espera en el lugar resguardado: se marca con @ cuando lo ven.
        let mut vio_a_tamin = false;
        // Las alturas (escalera y plataforma) vuelven a probarse con la galería
        // elevada del palacio, en la etapa 5 de la generación por tipo.
        for _ in 0..1000 {
            if matches!(&i.vista,VistaSesion::Encuentro(v) if v.finalizado) {
                break;
            }
            if !vio_a_tamin
                && matches!(&i.vista, VistaSesion::Encuentro(v) if v.fichas.iter().any(|f| f.rescatado && !f.salio))
            {
                assert!(pantalla(&i).contains("@"));
                vio_a_tamin = true;
            }
            // Si el espía no los metió sin ser vistos, la alarma ya sonó y
            // el plan pregunta (contrato 21, §6): Enter elige por defecto.
            if matches!(&i.vista, VistaSesion::Encuentro(v) if v.decision.is_some()) {
                i.manejar_tecla(tecla(KeyCode::Enter));
            }
            i.avanzar_animacion(Duration::from_secs(1));
        }
        assert!(vio_a_tamin);
        assert!(matches!(&i.vista,VistaSesion::Encuentro(v) if v.finalizado));
        i.manejar_tecla(tecla(KeyCode::Enter));
        for _ in 0..100 {
            if matches!(i.vista, VistaSesion::Disponible(_)) {
                break;
            }
            i.avanzar_espera();
        }
        assert!(matches!(i.vista, VistaSesion::Disponible(_)));
        assert!(
            i.ultima_vista_mundo
                .companeros
                .iter()
                .any(|a| a.nombre == "Tamin")
        );
    }

    /// El contenido base más los eventos aplazados de Gorun, con el contacto
    /// adaptado a dos rocas de la costa, donde hoy pelea.
    fn contenido_con_gorun(
        raiz: &std::path::Path,
        prueba: &str,
    ) -> desert_tiger_app::ContenidoValidado {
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
        let tmp = std::env::temp_dir().join(format!("dt-gorun-ui-{prueba}-{}", std::process::id()));
        copiar(&raiz.join("content/base"), &tmp);
        copiar(
            &raiz.join("content/demos/gorun/events/encuentros"),
            &tmp.join("events/encuentros"),
        );
        let contacto = tmp.join("events/encuentros/gorun_contacto.ron");
        let fuente = std::fs::read_to_string(&contacto)
            .unwrap()
            .replace(
                "encuentro:referencia('brecha_norte')",
                "{x = 10, y = 3, z = 1}",
            )
            .replace(
                "encuentro:referencia('brecha_sur')",
                "{x = 20, y = 8, z = 1}",
            );
        std::fs::write(&contacto, fuente).unwrap();
        let c = cargar_contenido(&tmp).unwrap();
        std::fs::remove_dir_all(tmp).unwrap();
        c
    }

    #[test]
    fn corte_altura_controles_en_encuentro_suspendido_no_avanzan_evento() {
        let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let c = contenido_con_gorun(&raiz, "corte");
        let mut i = Interfaz::nueva(
            Partida::nueva(&c, ConfiguracionPartida { semilla: Some(42) }).unwrap(),
        )
        .unwrap();
        for _ in 0..100 {
            match i.vista.clone() {
                VistaSesion::Disponible(_) => break,
                VistaSesion::PresentandoEvento(v) => {
                    i.enviar(IntencionFrontend::ContinuarEvento { presentacion: v.id })
                }
                VistaSesion::EsperandoDecisionEvento(v) => {
                    i.enviar(IntencionFrontend::ResponderEvento {
                        presentacion: v.id,
                        opcion: v.opciones[0].id,
                    })
                }
                VistaSesion::ProcesandoCierre { token } => {
                    i.enviar(IntencionFrontend::ContinuarCierre { token })
                }
                otra => panic!("prólogo inesperado: {otra:?}"),
            }
        }
        let tecla = |c| KeyEvent::new(c, KeyModifiers::NONE);
        i.manejar_tecla(tecla(KeyCode::Char('t')));
        let (opciones, foco) = i.objetivos_ataque.as_mut().unwrap();
        *foco = opciones
            .iter()
            .position(|o| o.nombre() == "Gorun el Tragahuesos")
            .unwrap();
        i.manejar_tecla(tecla(KeyCode::Enter));
        pasar_vineta(&mut i);
        let suspendido = i
            .partida
            .encuentro_suspendido()
            .expect("preparación narrativa");
        let evento = i.vista.clone();
        // La altura depende del terreno (la arena sube con el agua honda):
        // lo que se prueba es que el corte no avanza el evento.
        let antes = i.altura_corte.get();
        i.manejar_tecla(tecla(KeyCode::Char(']')));
        let corte = i.altura_corte.get();
        assert!(corte >= antes);
        assert_eq!(i.vista, evento);
        assert_eq!(i.partida.encuentro_suspendido(), Some(suspendido.clone()));
        let recursos = RecursosVisuales::cargar(&raiz.join("assets/terminal")).unwrap();
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
        terminal.draw(|f| i.dibujar(f, &recursos)).unwrap();
        assert_eq!(i.altura_corte.get(), corte);
        i.manejar_tecla(tecla(KeyCode::Char('c')));
        assert_eq!(i.altura_corte.get(), corte - 1);
        assert!(!i.corte_manual.get());
        assert_eq!(i.partida.encuentro_suspendido(), Some(suspendido));
    }

    #[test]
    fn integracion_encuentros_3d_selector_pausa_omision_y_tamano() {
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
        let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let carpeta = std::env::temp_dir().join(format!("dt-encuentro-ui-{}", std::process::id()));
        copiar(&raiz.join("content/base"), &carpeta);
        let archivo = carpeta.join("actors/miraz.ron");
        let fuente = std::fs::read_to_string(&archivo)
            .unwrap()
            .replace("EnLugar(\"nuris\")", "EnLugar(\"costa_ambar\")")
            .replace("Lugar(\"nuris\")", "Lugar(\"costa_ambar\")");
        std::fs::write(archivo, fuente).unwrap();
        // El palacio sale del tipo: Miraz gobierna la costa y la costa es una ciudad.
        let costa = carpeta.join("places/costa_ambar.ron");
        let fuente = std::fs::read_to_string(&costa)
            .unwrap()
            .replace("[\"costero\",", "[\"civilizado\", \"costero\",");
        std::fs::write(costa, fuente).unwrap();
        let c = cargar_contenido(&carpeta).unwrap();
        std::fs::remove_dir_all(carpeta).unwrap();
        let mut i = Interfaz::nueva(
            Partida::nueva(&c, ConfiguracionPartida { semilla: Some(42) }).unwrap(),
        )
        .unwrap();
        for _ in 0..100 {
            match i.vista.clone() {
                VistaSesion::Disponible(_) => break,
                VistaSesion::PresentandoEvento(v) => {
                    i.enviar(IntencionFrontend::ContinuarEvento { presentacion: v.id })
                }
                VistaSesion::EsperandoDecisionEvento(v) => {
                    i.enviar(IntencionFrontend::ResponderEvento {
                        presentacion: v.id,
                        opcion: v.opciones[0].id,
                    })
                }
                VistaSesion::ProcesandoCierre { token } => {
                    i.enviar(IntencionFrontend::ContinuarCierre { token })
                }
                otra => panic!("prólogo inesperado: {otra:?}"),
            }
        }
        let tecla = |c| KeyEvent::new(c, KeyModifiers::NONE);
        i.manejar_tecla(tecla(KeyCode::Char('t')));
        assert!(i.objetivos_ataque.is_some());
        let (opciones, foco) = i.objetivos_ataque.as_mut().unwrap();
        *foco = opciones.iter().position(|o| o.nombre() == "Miraz").unwrap();
        i.manejar_tecla(tecla(KeyCode::Enter));
        pasar_vineta(&mut i);
        let VistaSesion::Encuentro(inicial) = i.vista.clone() else {
            panic!("{:?}", i.vista)
        };
        // Miraz gobierna una costa civilizada: calles con palacio.
        assert_eq!(
            (inicial.tipo.terreno, inicial.tipo.asentamiento),
            (
                desert_tiger_app::Terreno::Calles,
                desert_tiger_app::Asentamiento::Palacio
            )
        );
        // El corte sigue a la ficha en foco: un nivel sobre su torso.
        let piso = crate::encuentro::foco(&inicial).unwrap().z;
        let tope = inicial.altura - 1;
        i.manejar_tecla(tecla(KeyCode::Char(']')));
        assert!(i.corte_manual.get());
        assert_eq!(i.altura_corte.get(), (piso + 2).min(tope));
        assert_eq!(i.vista, VistaSesion::Encuentro(inicial.clone()));
        i.manejar_tecla(tecla(KeyCode::Char('c')));
        assert!(!i.corte_manual.get());
        assert_eq!(i.altura_corte.get(), (piso + 1).min(tope));
        let mut superior = inicial.clone();
        superior.fichas[0].z = 4;
        i.preparar_vista_encuentro(&superior);
        assert_eq!(i.altura_corte.get(), 5);
        i.corte_manual.set(true);
        i.altura_corte.set(1);
        i.preparar_vista_encuentro(&superior);
        assert_eq!(i.altura_corte.get(), 1);
        superior.id += 100;
        i.preparar_vista_encuentro(&superior);
        assert!(!i.corte_manual.get());
        assert_eq!(i.altura_corte.get(), 5);
        i.preparar_vista_encuentro(&inicial);
        i.avanzar_animacion(Duration::from_secs(1));
        assert_eq!(i.vista, VistaSesion::Encuentro(inicial.clone()));
        i.manejar_tecla(tecla(KeyCode::Enter));
        i.avanzar_animacion(Duration::from_secs(1));
        assert!(matches!(&i.vista,VistaSesion::Encuentro(v) if v.paso>inicial.paso));
        let r = RecursosVisuales::cargar(&raiz.join("assets/terminal")).unwrap();
        let mut t = Terminal::new(TestBackend::new(12, 5)).unwrap();
        t.draw(|f| i.dibujar(f, &r)).unwrap();
        let antes = i.vista.clone();
        i.avanzar_animacion(Duration::from_secs(1));
        assert_eq!(i.vista, antes);
        t.backend_mut().resize(80, 24);
        t.resize(ratatui::layout::Rect::new(0, 0, 80, 24)).unwrap();
        t.draw(|f| i.dibujar(f, &r)).unwrap();
        i.manejar_tecla(tecla(KeyCode::Char('s')));
        let mut vio_puerta_abierta = false;
        for _ in 0..3000 {
            if let VistaSesion::Encuentro(v) = &i.vista {
                vio_puerta_abierta |= v
                    .celdas
                    .contains(&desert_tiger_app::TerrenoEncuentro::PuertaAbierta);
            }
            if matches!(&i.vista,VistaSesion::Encuentro(v) if v.finalizado) {
                break;
            }
            // Omitir no decide por el jugador: cada decisión pausa y corta la
            // omisión. Respondida, se vuelve a omitir.
            if matches!(&i.vista,VistaSesion::Encuentro(v) if v.decision.is_some()) {
                i.manejar_tecla(tecla(KeyCode::Enter));
                i.manejar_tecla(tecla(KeyCode::Char('s')));
            }
            i.avanzar_animacion(Duration::from_millis(1));
        }
        assert!(matches!(&i.vista,VistaSesion::Encuentro(v) if v.finalizado));

        assert!(vio_puerta_abierta, "se abre la puerta durante el recorrido");
        i.manejar_tecla(tecla(KeyCode::Enter));
        for _ in 0..100 {
            if matches!(i.vista, VistaSesion::Disponible(_)) {
                break;
            }
            // Lo que dejó el combate: heridas o prisión.
            if let VistaSesion::PresentandoEvento(v) = i.vista.clone() {
                i.enviar(IntencionFrontend::ContinuarEvento { presentacion: v.id });
            }
            i.avanzar_espera();
        }
        assert!(matches!(i.vista, VistaSesion::Disponible(_)));
    }

    #[test]
    fn encuadre_pausa_por_importancia_omision_y_capa_de_peligro() {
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
        let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let carpeta = std::env::temp_dir().join(format!("dt-encuadre-ui-{}", std::process::id()));
        copiar(&raiz.join("content/base"), &carpeta);
        // La banda de Kazir acampa junto al punto de partida.
        for actor in [
            "jefe_bandido_kazir",
            "bandido_nazur",
            "bandido_hazek",
            "bandido_sufan",
        ] {
            let archivo = carpeta.join(format!("actors/{actor}.ron"));
            let fuente = std::fs::read_to_string(&archivo)
                .unwrap()
                .replace("EnLugar(\"lomas_de_anir\")", "EnLugar(\"costa_ambar\")");
            std::fs::write(archivo, fuente).unwrap();
        }
        let c = cargar_contenido(&carpeta).unwrap();
        std::fs::remove_dir_all(carpeta).unwrap();
        let mut i = Interfaz::nueva(
            Partida::nueva(&c, ConfiguracionPartida { semilla: Some(42) }).unwrap(),
        )
        .unwrap();
        for _ in 0..100 {
            match i.vista.clone() {
                VistaSesion::Disponible(_) => break,
                VistaSesion::PresentandoEvento(v) => {
                    i.enviar(IntencionFrontend::ContinuarEvento { presentacion: v.id })
                }
                VistaSesion::EsperandoDecisionEvento(v) => {
                    i.enviar(IntencionFrontend::ResponderEvento {
                        presentacion: v.id,
                        opcion: v.opciones[0].id,
                    })
                }
                VistaSesion::ProcesandoCierre { token } => {
                    i.enviar(IntencionFrontend::ContinuarCierre { token })
                }
                otra => panic!("prólogo inesperado: {otra:?}"),
            }
        }
        let tecla = |c| KeyEvent::new(c, KeyModifiers::NONE);
        i.manejar_tecla(tecla(KeyCode::Char('t')));
        let (opciones, foco) = i.objetivos_ataque.as_mut().unwrap();
        *foco = opciones.iter().position(|o| o.nombre() == "Kazir").unwrap();
        i.manejar_tecla(tecla(KeyCode::Enter));
        pasar_vineta(&mut i);
        assert!(matches!(&i.vista, VistaSesion::Encuentro(v)
            if v.tipo.asentamiento == desert_tiger_app::Asentamiento::Campamento));
        i.manejar_tecla(tecla(KeyCode::Enter));
        assert!(!i.pausa_encuentro);
        let paso = |i: &Interfaz| match &i.vista {
            VistaSesion::Encuentro(v) => v.paso,
            _ => u64::MAX,
        };
        // Avanza hasta el primer encuadre con pausa.
        let mut encuadre = None;
        for _ in 0..400 {
            if let VistaSesion::Encuentro(v) = &i.vista
                && let Some(e) = &v.encuadre
                && e.importancia >= desert_tiger_app::ImportanciaEncuadre::Media
            {
                encuadre = Some(e.clone());
                break;
            }
            i.avanzar_animacion(i.intervalo_encuentro);
        }
        let encuadre = encuadre.expect("ningún encuadre con pausa");
        let pausa = i.pausa_encuadre;
        assert!(pausa >= Duration::from_millis(900), "{encuadre:?}");
        // Pasado el intervalo, la pausa sigue demorando el próximo pulso.
        let antes = paso(&i);
        i.avanzar_animacion(i.intervalo_encuentro);
        assert_eq!(paso(&i), antes);
        let r = RecursosVisuales::cargar(&raiz.join("assets/terminal")).unwrap();
        let mut t = Terminal::new(TestBackend::new(100, 30)).unwrap();
        t.draw(|f| i.dibujar(f, &r)).unwrap();
        let pantalla: String = t
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(pantalla.contains(encuadre.texto().split(' ').next().unwrap()));
        // Cumplida la pausa, avanza.
        i.avanzar_animacion(pausa);
        assert!(paso(&i) > antes);
        // `+` acorta las pausas como el intervalo.
        i.manejar_tecla(tecla(KeyCode::Char('+')));
        if let VistaSesion::Encuentro(v) = &i.vista {
            assert_eq!(
                i.pausa_encuadre,
                crate::encuentro::pausa_encuadre(v, i.intervalo_encuentro)
            );
            assert!(i.intervalo_encuentro < crate::encuentro::INTERVALO_BASE);
        }
        // `T` alterna la capa de peligro sin pedir pulsos.
        let antes = paso(&i);
        i.manejar_tecla(tecla(KeyCode::Char('t')));
        assert!(i.capa_peligro);
        t.draw(|f| i.dibujar(f, &r)).unwrap();
        assert_eq!(paso(&i), antes);
        i.manejar_tecla(tecla(KeyCode::Char('T')));
        assert!(!i.capa_peligro);
        // Jugando, suenan los golpes cada uno en su foco, y se oyen pasos
        // mientras el tablero se mueve.
        i.tomar_sonidos_combate();
        let mut sonidos = vec![];
        let mut pasos = BTreeSet::new();
        for _ in 0..6000 {
            match &i.vista {
                VistaSesion::Encuentro(v) if v.finalizado => break,
                VistaSesion::Encuentro(v) if v.decision.is_some() => {
                    // Con una decisión pendiente se sigue leyendo el teclado:
                    // una espera cero no lo lee nunca.
                    let recursos = RecursosVisuales::cargar(
                        &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/terminal"),
                    )
                    .unwrap();
                    let decidir = tecla(tecla_decision(v));
                    i.avanzar_animacion(Duration::from_secs(60));
                    assert!(!i.espera_animacion(&recursos).is_zero());
                    i.manejar_tecla(decidir);
                }
                _ => {}
            }
            i.avanzar_animacion(Duration::from_millis(50));
            sonidos.extend(i.tomar_sonidos_combate());
            pasos.insert(format!("{:?}", i.paso_combate()));
            if sonidos.iter().any(|s| {
                matches!(
                    s,
                    SonidoCombate::Herida(_) | SonidoCombate::Caida(_) | SonidoCombate::Muerte(_)
                )
            }) && pasos.len() > 1
            {
                break;
            }
        }
        assert!(
            sonidos.iter().any(|s| matches!(
                s,
                SonidoCombate::Herida(_) | SonidoCombate::Caida(_) | SonidoCombate::Muerte(_)
            )),
            "{sonidos:?}"
        );
        assert!(pasos.len() > 1, "nunca se oyeron pasos: {pasos:?}");
        // `S` omite las pausas hasta el final, en silencio.
        i.manejar_tecla(tecla(KeyCode::Char('s')));
        for _ in 0..2000 {
            match &i.vista {
                VistaSesion::Encuentro(v) if v.finalizado => break,
                // Una decisión espera al jugador: carga si se ofrece y deja
                // atrás a los que no se pueden evacuar. Si queda un cuadro
                // por mostrar, la elección espera a que se muestre.
                VistaSesion::Encuentro(v) if v.decision.is_some() => {
                    i.manejar_tecla(tecla(tecla_decision(v)));
                    i.avanzar_animacion(Duration::from_millis(1));
                }
                _ => i.avanzar_animacion(Duration::from_millis(1)),
            }
        }
        assert!(matches!(&i.vista, VistaSesion::Encuentro(v) if v.finalizado));
        assert!(i.tomar_sonidos_combate().is_empty());
        assert_eq!(i.paso_combate(), PasoCombate::default());
    }

    #[test]
    fn dialogos_banda_inferior_paginas_y_actor_externo() {
        fn copiar(a: &std::path::Path, b: &std::path::Path) {
            std::fs::create_dir_all(b).unwrap();
            for e in std::fs::read_dir(a).unwrap() {
                let e = e.unwrap();
                if e.path().is_dir() {
                    copiar(&e.path(), &b.join(e.file_name()));
                } else {
                    std::fs::copy(e.path(), b.join(e.file_name())).unwrap();
                }
            }
        }
        let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let carpeta = std::env::temp_dir().join(format!("dt-dialogos-ui-{}", std::process::id()));
        copiar(&raiz.join("content/base"), &carpeta);
        let texto = "Una advertencia larga para comprobar la lectura y sus páginas. ".repeat(12);
        let fuente = format!(
            r##"(clave:"dialogo_prueba",prioridad:10000,puntos:["partida.disponible"],condicion:"return true",inicio:"escena",pasos:[Vigneta(clave:"escena",presentacion:r#"return {{titulo="Escena",detalle="Detalle de la escena",momentos={{ui.decir("sirviente","{texto}"),ui.decir("zahrim","Te estaba esperando."),ui.narrar("El rey guarda silencio.")}}}}"#,siguiente:Some("fin")),Fin(clave:"fin",control:Continuar)])"##
        );
        std::fs::write(carpeta.join("events/dialogo_prueba.ron"), fuente).unwrap();
        let c = cargar_contenido(&carpeta).unwrap();
        std::fs::remove_dir_all(carpeta).unwrap();
        let mut i =
            Interfaz::nueva(Partida::nueva(&c, ConfiguracionPartida { semilla: Some(1) }).unwrap())
                .unwrap();
        for _ in 0..20 {
            let Some(v) = i.evento().cloned() else { break };
            if v.evento == "dialogo_prueba" {
                break;
            }
            if let Some(o) = v.opciones.first() {
                i.enviar(IntencionFrontend::ResponderEvento {
                    presentacion: v.id,
                    opcion: o.id,
                });
            } else {
                i.enviar(IntencionFrontend::ContinuarEvento { presentacion: v.id });
            }
        }
        let r = RecursosVisuales::cargar(&raiz.join("assets/terminal")).unwrap();
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        let antes = i.partida.fecha_actual();
        terminal.draw(|f| i.dibujar(f, &r)).unwrap();
        let area = i.area_dialogo.get();
        // Los diálogos van como subtítulos (contrato 21, §10.1): el nombre,
        // en alguna fila del área.
        let fila = (area.y..area.bottom())
            .flat_map(|y| (0..80).map(move |x| (x, y)))
            .map(|p| terminal.backend().buffer()[p].symbol())
            .collect::<String>();
        assert!(
            fila.contains("Nadin"),
            "fila={fila:?}, area={area:?}, evento={:?}",
            i.evento().map(|v| (&v.evento, v.hablante))
        );
        assert!(i.paginas_vigentes() > 1);
        let id = i.evento().unwrap().id;
        i.manejar_tecla(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert_eq!(i.evento().unwrap().id, id);
        i.manejar_tecla(KeyEvent::new(KeyCode::Char('d'), KeyModifiers::NONE));
        i.manejar_tecla(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert_eq!(i.evento().unwrap().id, id);
        i.manejar_tecla(KeyEvent::new(KeyCode::Char('d'), KeyModifiers::NONE));
        while i.pagina + 1 < i.paginas_vigentes() {
            i.manejar_tecla(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        }
        i.manejar_tecla(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        terminal.draw(|f| i.dibujar(f, &r)).unwrap();
        // Los diálogos van como subtítulos (contrato 21, §10.1): el nombre,
        // en alguna fila del área.
        let fila = (area.y..area.bottom())
            .flat_map(|y| (0..80).map(move |x| (x, y)))
            .map(|p| terminal.backend().buffer()[p].symbol())
            .collect::<String>();
        assert!(fila.contains("Zahrim"));
        assert_eq!(i.partida.fecha_actual(), antes);
        // Un terminal estrecho no pierde la intervención ni accede fuera del buffer.
        let mut pequeno = Terminal::new(TestBackend::new(12, 6)).unwrap();
        pequeno.draw(|f| i.dibujar(f, &r)).unwrap();
        assert!(i.evento().unwrap().hablante.is_some());
    }

    #[test]
    fn dialogos_grises_conservan_glifos_transparencia_y_hablante() {
        let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let c = cargar_contenido(&raiz.join("content/base")).unwrap();
        let p = Partida::nueva(&c, ConfiguracionPartida { semilla: Some(7) }).unwrap();
        let mundo = p.mundo_visible();
        let r = RecursosVisuales::cargar(&raiz.join("assets/terminal")).unwrap();
        for (w, h) in [(120, 40), (5, 3)] {
            let mut terminal = Terminal::new(TestBackend::new(w, h)).unwrap();
            let area = Rect::new(0, 0, w, h);
            terminal
                .draw(|f| {
                    for y in 0..h {
                        for x in 0..w {
                            let celda = f.buffer_mut().cell_mut((x, y)).unwrap();
                            celda
                                .set_char('?')
                                .set_fg(Color::Magenta)
                                .set_bg(Color::Blue);
                        }
                    }
                    dibujar_retratos(f, area, area, &mundo, &r, 0, false);
                })
                .unwrap();
            let normal = terminal.backend().buffer().clone();
            terminal
                .draw(|f| {
                    for y in 0..h {
                        for x in 0..w {
                            let celda = f.buffer_mut().cell_mut((x, y)).unwrap();
                            celda
                                .set_char('?')
                                .set_fg(Color::Magenta)
                                .set_bg(Color::Blue);
                        }
                    }
                    dibujar_retratos_dialogo(
                        f,
                        area,
                        area,
                        &mundo,
                        &r,
                        0,
                        false,
                        Some((mundo.jugador.id, None)),
                        &[],
                    );
                })
                .unwrap();
            let gris = terminal.backend().buffer();
            assert_eq!(normal.content().len(), gris.content().len());
            for (a, b) in normal.content().iter().zip(gris.content()) {
                assert_eq!(a.symbol(), b.symbol());
                if a.symbol() == "?" {
                    assert_eq!(a, b);
                }
            }
            if w > 5 {
                assert!(
                    normal
                        .content()
                        .iter()
                        .zip(gris.content())
                        .any(|(a, b)| a.fg != b.fg)
                );
            }
        }
        assert_eq!(gris_dialogo(Color::Reset), Color::Reset);
        assert_eq!(gris_dialogo(Color::Black), Color::Black);
        assert!(matches!(gris_dialogo(Color::Rgb(200,100,20)),Color::Rgb(r,g,b) if r==g && g==b));
        let paginas = paginar_con_medidas("palabralarguísima y más texto", 4, 1);
        assert!(paginas.len() > 1);
        assert!(
            paginas
                .iter()
                .all(|s| s.chars().map(|c| c.width().unwrap_or(0)).sum::<usize>() <= 4)
        );
    }

    #[test]
    fn colectivos_marco_respeta_retratos_barras_y_coordenadas() {
        let mut i = Interfaz::nueva(partida_preparada(None, false, true)).unwrap();
        let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let recursos = RecursosVisuales::cargar(&raiz.join("assets/terminal")).unwrap();
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        let fecha = i.partida.fecha_actual();
        terminal.draw(|f| i.dibujar(f, &recursos)).unwrap();
        let con_marco = terminal.backend().buffer().clone();
        let geometria = i.geometria_mapa.get().unwrap();
        assert_eq!(geometria.area, Rect::new(3, 3, 74, 16));
        assert!(geometria.a_mapa(0, 5).is_none());
        assert!(i.texto_acciones().contains("[A] Acampar"));
        assert!(!i.texto_acciones().contains("[V] Viajar"));
        let fila = (0..80)
            .map(|x| con_marco[(x, 0)].symbol())
            .collect::<String>();
        assert!(fila.contains("Dentro de: Compañía de prueba"));
        assert_eq!(con_marco[(0, 4)].bg, Color::Black);
        let colectivo = i.ultima_vista_mundo.colectivo.take();
        terminal.draw(|f| i.dibujar(f, &recursos)).unwrap();
        let sin_marco = terminal.backend().buffer();
        for (actor, x, y) in disposicion_retratos(&i.ultima_vista_mundo, Rect::new(0, 0, 80, 22)) {
            for (dy, fila) in actor
                .retrato
                .base()
                .celdas()
                .chunks(actor.retrato.base().ancho())
                .enumerate()
            {
                for (dx, celda) in fila.iter().enumerate() {
                    if celda.glifo != ' ' {
                        let px = x + dx as i64;
                        let py = y + dy as i64;
                        if (0..80).contains(&px) && (0..22).contains(&py) {
                            let a = &con_marco[(px as u16, py as u16)];
                            let b = &sin_marco[(px as u16, py as u16)];
                            assert_eq!(
                                (a.symbol(), a.fg, a.modifier),
                                (b.symbol(), b.fg, b.modifier)
                            );
                            // Los fondos transparentes dejan ver el marco cuando
                            // coincide con ellos, conservando el arte y su frente.
                        }
                    }
                }
            }
        }
        i.ultima_vista_mundo.colectivo = colectivo;
        terminal.backend_mut().resize(120, 40);
        terminal.resize(Rect::new(0, 0, 120, 40)).unwrap();
        terminal.draw(|f| i.dibujar(f, &recursos)).unwrap();
        assert_eq!(i.partida.fecha_actual(), fecha);
    }
    #[test]
    fn colectivos_reloj_cancelacion_menu_y_retorno_conservan_tiempo_y_foco() {
        let mut i = Interfaz::nueva(partida_preparada(None, false, true)).unwrap();
        let tecla = |code| KeyEvent::new(code, KeyModifiers::NONE);
        i.manejar_tecla(tecla(KeyCode::Char('a')));
        i.manejar_tecla(tecla(KeyCode::Right));
        i.manejar_tecla(tecla(KeyCode::Right));
        assert!(i.texto_contextual().contains("Esperar órdenes"));
        i.manejar_tecla(tecla(KeyCode::Enter));
        assert!(matches!(i.vista, VistaSesion::EsperandoOrdenes(_)));
        assert!(!i.ambiente_sonoro().fogata);
        let fecha = i.partida.fecha_actual();
        i.avanzar_animacion(Duration::from_millis(499));
        i.avanzar_espera();
        assert_eq!(i.partida.fecha_actual(), fecha);
        i.avanzar_animacion(Duration::from_millis(1));
        i.avanzar_espera();
        let despues = i.partida.fecha_actual();
        assert_ne!(despues, fecha);
        i.manejar_tecla(tecla(KeyCode::Char('d')));
        assert!(i.menu_desarrollo);
        i.avanzar_animacion(Duration::from_secs(30));
        i.avanzar_espera();
        assert_eq!(i.partida.fecha_actual(), despues);
        i.manejar_tecla(tecla(KeyCode::Esc));
        i.avanzar_espera();
        assert_eq!(i.partida.fecha_actual(), despues);
        i.manejar_tecla(tecla(KeyCode::Esc));
        assert!(matches!(i.vista, VistaSesion::Acampando(_)));
        assert!(i.texto_contextual().contains("Esperar órdenes"));
        assert!(i.ambiente_sonoro().fogata);
        i.manejar_tecla(tecla(KeyCode::Esc));
        i.manejar_tecla(tecla(KeyCode::Enter));
        assert_eq!(i.partida.fecha_actual(), despues);
        assert!(matches!(i.vista, VistaSesion::Disponible(_)));
    }

    fn preparar_inspector() -> (Interfaz, RecursosVisuales, Terminal<TestBackend>) {
        let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let contenido = cargar_contenido(&raiz.join("content/base")).unwrap();
        let partida =
            Partida::nueva(&contenido, ConfiguracionPartida { semilla: Some(0) }).unwrap();
        let i = Interfaz::nueva(partida).unwrap();
        let recursos = RecursosVisuales::cargar(&raiz.join("assets/terminal")).unwrap();
        (
            i,
            recursos,
            Terminal::new(TestBackend::new(120, 50)).unwrap(),
        )
    }

    fn raton(kind: MouseEventKind, x: u16, y: u16) -> MouseEvent {
        MouseEvent {
            kind,
            column: x,
            row: y,
            modifiers: KeyModifiers::NONE,
        }
    }

    #[test]
    fn geometria_mouse_respeta_camara_margenes_y_limites_del_mapa() {
        for (ancho, alto, area, objetivo) in [
            (192, 64, Rect::new(7, 5, 80, 22), (0, 0)),
            (192, 64, Rect::new(7, 5, 80, 22), (100, 32)),
            (192, 64, Rect::new(7, 5, 80, 22), (191, 63)),
            (20, 10, Rect::new(7, 5, 80, 22), (10, 5)),
        ] {
            let (origen_x, margen_x) = origen_eje(ancho, usize::from(area.width), objetivo.0);
            let (origen_y, margen_y) = origen_eje(alto, usize::from(area.height), objetivo.1);
            let g = GeometriaMapa {
                area,
                origen_x,
                origen_y,
                margen_x,
                margen_y,
                ancho,
                alto,
            };
            for y in area.y..area.bottom() {
                for x in area.x..area.right() {
                    if let Some(c) = g.a_mapa(x, y) {
                        assert!(c.x < ancho && c.y < alto);
                        assert_eq!(g.a_pantalla(c), Some((x, y)));
                    }
                }
            }
            assert_eq!(g.a_mapa(area.x - 1, area.y), None);
            assert_eq!(g.a_mapa(area.right(), area.y), None);
            assert_eq!(g.a_mapa(area.x, area.bottom()), None);
            if ancho == 20 {
                assert_eq!(g.a_mapa(area.x, area.y), None);
                assert_eq!(
                    g.a_mapa(area.x + 30, area.y + 6),
                    Some(desert_tiger_app::CoordenadaMapa { x: 0, y: 0 })
                );
                assert_eq!(g.a_mapa(area.x + 50, area.y + 6), None);
            }
        }
    }

    #[test]
    fn inspector_seguimiento_fijado_y_liberacion_no_modifican_la_partida() {
        let (mut i, recursos, mut terminal) = preparar_inspector();
        let antes = i.partida.vista();
        let tecla = |code| KeyEvent::new(code, KeyModifiers::NONE);
        assert!(!i.capturar_mouse());
        i.manejar_tecla(tecla(KeyCode::Char('d')));
        i.manejar_tecla(tecla(KeyCode::Down));
        i.manejar_tecla(tecla(KeyCode::Enter));
        assert!(i.inspector.activo && !i.mostrar_conexiones);
        i.manejar_mouse(raton(MouseEventKind::Moved, 60, 2));
        assert!(i.inspector.puntero.is_none(), "el menú consume el mouse");
        i.manejar_tecla(tecla(KeyCode::Esc));
        terminal.draw(|f| i.dibujar(f, &recursos)).unwrap();
        let celda = terminal.backend().buffer()[(60, 2)].clone();
        let esperado = i.geometria_mapa.get().unwrap().a_mapa(60, 2).unwrap();
        i.manejar_mouse(raton(MouseEventKind::Moved, 60, 2));
        assert_eq!(i.coordenada_inspeccion(), Some(esperado));
        terminal.draw(|f| i.dibujar(f, &recursos)).unwrap();
        let resaltada = &terminal.backend().buffer()[(60, 2)];
        assert_eq!(resaltada.symbol(), celda.symbol());
        assert!(resaltada.modifier.contains(Modifier::REVERSED));
        assert!(
            i.texto_contextual()
                .contains(&format!("X={}, Y={}", esperado.x, esperado.y))
        );
        i.manejar_mouse(raton(MouseEventKind::Down(MouseButton::Left), 60, 2));
        i.manejar_mouse(raton(MouseEventKind::Moved, 70, 3));
        assert_eq!(i.coordenada_inspeccion(), Some(esperado));
        assert!(i.texto_contextual().contains("fijada"));
        i.manejar_mouse(raton(MouseEventKind::Down(MouseButton::Left), 70, 3));
        let nueva = i.geometria_mapa.get().unwrap().a_mapa(70, 3).unwrap();
        assert_ne!(nueva, esperado);
        assert_eq!(i.coordenada_inspeccion(), Some(nueva));
        i.manejar_mouse(raton(MouseEventKind::Down(MouseButton::Right), 119, 49));
        assert!(i.inspector.fijada.is_none());
        assert!(
            i.coordenada_inspeccion().is_none(),
            "las barras no son mapa"
        );
        i.manejar_mouse(raton(MouseEventKind::Down(MouseButton::Left), 0, 47));
        assert!(
            i.inspector.fijada.is_none(),
            "el retrato no es un tile seleccionable"
        );
        terminal.draw(|f| i.dibujar(f, &recursos)).unwrap();
        assert_eq!(
            terminal.backend().buffer()[(60, 2)].modifier,
            celda.modifier
        );
        assert_eq!(i.partida.vista(), antes);
        i.manejar_tecla(tecla(KeyCode::Char('q')));
        assert!(!i.capturar_mouse());
        assert!(i.inspector.puntero.is_none());
        i.manejar_tecla(tecla(KeyCode::Char('n')));
        assert!(i.capturar_mouse());
        i.manejar_tecla(tecla(KeyCode::Char('d')));
        i.manejar_tecla(tecla(KeyCode::Char('i')));
        assert!(!i.inspector.activo && !i.capturar_mouse());
        assert!(i.inspector.puntero.is_none() && i.inspector.fijada.is_none());
    }

    #[test]
    fn inspector_usa_viewport_del_selector_y_se_invalida_al_redimensionar() {
        let (mut i, recursos, mut terminal) = preparar_inspector();
        let tecla = |code| KeyEvent::new(code, KeyModifiers::NONE);
        i.manejar_tecla(tecla(KeyCode::Char('d')));
        i.manejar_tecla(tecla(KeyCode::Char('i')));
        i.manejar_tecla(tecla(KeyCode::Esc));
        i.manejar_tecla(tecla(KeyCode::Char('v')));
        terminal.draw(|f| i.dibujar(f, &recursos)).unwrap();
        let g = i.geometria_mapa.get().unwrap();
        assert!(g.area.width < 120);
        i.manejar_mouse(raton(
            MouseEventKind::Down(MouseButton::Left),
            g.area.right(),
            2,
        ));
        assert!(i.inspector.fijada.is_none(), "la lista lateral no es mapa");
        i.manejar_mouse(raton(MouseEventKind::Moved, 10, 2));
        assert_eq!(i.coordenada_inspeccion(), g.a_mapa(10, 2));
        i.manejar_tecla(tecla(KeyCode::Down));
        terminal.draw(|f| i.dibujar(f, &recursos)).unwrap();
        assert_eq!(
            i.coordenada_inspeccion(),
            i.geometria_mapa.get().unwrap().a_mapa(10, 2)
        );
        i.manejar_mouse(raton(MouseEventKind::Down(MouseButton::Left), 10, 2));
        let fijada = i.inspector.fijada;
        assert!(fijada.is_some());
        i.invalidar_geometria_mouse();
        assert!(i.geometria_mapa.get().is_none() && i.inspector.puntero.is_none());
        assert_eq!(i.inspector.fijada, fijada);
        terminal.backend_mut().resize(90, 30);
        terminal.resize(Rect::new(0, 0, 90, 30)).unwrap();
        terminal.draw(|f| i.dibujar(f, &recursos)).unwrap();
        assert_eq!(i.coordenada_inspeccion(), fijada);
        i.manejar_mouse(raton(MouseEventKind::Down(MouseButton::Right), 10, 2));
        assert_eq!(
            i.coordenada_inspeccion(),
            i.geometria_mapa.get().unwrap().a_mapa(10, 2)
        );
        i.manejar_tecla(tecla(KeyCode::Esc));
        i.manejar_tecla(tecla(KeyCode::Char('a')));
        assert!(!i.capturar_mouse());
        assert!(i.inspector.puntero.is_none());
        terminal.draw(|f| i.dibujar(f, &recursos)).unwrap();
        assert!(i.geometria_mapa.get().is_none());
    }

    #[test]
    fn revelar_mapa_es_reversible_y_no_modifica_la_exploracion() {
        let (mut i, recursos, mut terminal) = preparar_inspector();
        let memoria = i.partida.mundo_visible().mapa;
        let sesion = i.partida.vista();
        terminal.draw(|f| i.dibujar(f, &recursos)).unwrap();
        let original = terminal.backend().buffer().clone();
        let tecla = |code| KeyEvent::new(code, KeyModifiers::NONE);
        i.manejar_tecla(tecla(KeyCode::Char('d')));
        i.manejar_tecla(tecla(KeyCode::Char('m')));
        i.manejar_tecla(tecla(KeyCode::Esc));
        assert!(i.mostrar_mapa_completo);
        terminal.draw(|f| i.dibujar(f, &recursos)).unwrap();
        assert_ne!(terminal.backend().buffer(), &original);
        assert_eq!(i.partida.mundo_visible().mapa, memoria);
        assert_eq!(i.ultima_vista_mundo.mapa, memoria);
        assert_eq!(i.partida.vista(), sesion);
        i.manejar_tecla(tecla(KeyCode::Char('d')));
        i.manejar_tecla(tecla(KeyCode::Down));
        i.manejar_tecla(tecla(KeyCode::Down));
        i.manejar_tecla(tecla(KeyCode::Enter));
        i.manejar_tecla(tecla(KeyCode::Esc));
        assert!(!i.mostrar_mapa_completo);
        terminal.draw(|f| i.dibujar(f, &recursos)).unwrap();
        assert_eq!(terminal.backend().buffer(), &original);
    }

    #[test]
    fn menu_de_desarrollo_alterna_conexiones_sin_jugar_y_conserva_la_seleccion() {
        let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let contenido = cargar_contenido(&raiz.join("content/base")).unwrap();
        let partida =
            Partida::nueva(&contenido, ConfiguracionPartida { semilla: Some(0) }).unwrap();
        let mut i = Interfaz::nueva(partida).unwrap();
        let antes = i.partida.vista();
        let tecla = |code| KeyEvent::new(code, KeyModifiers::NONE);
        assert!(!i.mostrar_conexiones);
        i.manejar_tecla(tecla(KeyCode::Char('D')));
        assert!(i.menu_desarrollo);
        i.manejar_tecla(tecla(KeyCode::Char('v')));
        assert!(matches!(i.modo, ModoLocal::Normal));
        i.manejar_tecla(tecla(KeyCode::Enter));
        assert!(i.mostrar_conexiones);
        i.manejar_tecla(tecla(KeyCode::Esc));
        assert!(!i.menu_desarrollo);
        i.manejar_tecla(tecla(KeyCode::Char('v')));
        let ModoLocal::Seleccion { destinos, foco } = &i.modo else {
            panic!("debe seleccionar destino");
        };
        let seleccion = (destinos.clone(), *foco);
        i.manejar_tecla(tecla(KeyCode::Char('d')));
        i.manejar_tecla(tecla(KeyCode::Char(' ')));
        assert!(!i.mostrar_conexiones);
        i.manejar_tecla(tecla(KeyCode::Char('c')));
        assert!(i.mostrar_conexiones);
        i.manejar_tecla(tecla(KeyCode::Char('d')));
        assert!(!i.menu_desarrollo);
        assert!(
            matches!(&i.modo, ModoLocal::Seleccion { destinos, foco } if (destinos, *foco) == (&seleccion.0, seleccion.1))
        );
        assert_eq!(i.partida.vista(), antes);
        let recursos = RecursosVisuales::cargar(&raiz.join("assets/terminal")).unwrap();
        let mut terminal = Terminal::new(TestBackend::new(100, 30)).unwrap();
        i.manejar_tecla(tecla(KeyCode::Char('d')));
        terminal.draw(|frame| i.dibujar(frame, &recursos)).unwrap();
        let texto: String = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(texto.contains("Desarrollo"));
        assert!(texto.contains("[x] Mostrar conexiones de lugares"));
    }

    #[test]
    fn simbolo_central_respeta_color_foco_camara_y_prioridad_de_marcadores() {
        let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let c = cargar_contenido(&raiz.join("content/base")).unwrap();
        let p = Partida::nueva(&c, ConfiguracionPartida { semilla: Some(0) }).unwrap();
        let mut i = Interfaz::nueva(p).unwrap();
        let antes = i.partida.vista();
        let mut mundo = i.ultima_vista_mundo.clone();
        for lugar in &mut mundo.lugares {
            lugar.coordenadas_rotulo.clear();
        }
        let clave = desert_tiger_app::ClaveTipoTile::nueva("montana".into()).unwrap();
        let recursos = RecursosVisuales::cargar(&raiz.join("assets/terminal"))
            .unwrap()
            .con_fotogramas_prueba(clave.clone(), &["^"]);
        mundo.mapa.celdas.fill(clave);
        mundo.lugares[1].coordenada_central = desert_tiger_app::CoordenadaMapa { x: 40, y: 8 };
        let mut terminal = Terminal::new(TestBackend::new(192, 66)).unwrap();
        let area = Rect::new(0, 0, 192, 64);
        terminal
            .draw(|f| i.dibujar_mundo(f, area, &mundo, &recursos))
            .unwrap();
        assert_eq!(terminal.backend().buffer()[(40, 8)].symbol(), "^");
        mundo.lugares[1].simbolo = Some('H');
        terminal
            .draw(|f| i.dibujar_mundo(f, area, &mundo, &recursos))
            .unwrap();
        let simbolo = &terminal.backend().buffer()[(40, 8)];
        assert_eq!(simbolo.symbol(), "H");
        assert_eq!(simbolo.fg, recursos.ui.lugar_geografico.fg.unwrap());
        assert!(!simbolo.modifier.intersects(Modifier::BOLD | Modifier::DIM));
        mundo.lugares[1].caracteristicas.push("civilizado".into());
        terminal
            .draw(|f| i.dibujar_mundo(f, area, &mundo, &recursos))
            .unwrap();
        assert_eq!(
            terminal.backend().buffer()[(40, 8)].fg,
            recursos.ui.lugar_civilizado.fg.unwrap()
        );
        i.modo = ModoLocal::Seleccion {
            destinos: vec![mundo.lugares[1].id],
            foco: 0,
        };
        terminal
            .draw(|f| i.dibujar_mundo(f, area, &mundo, &recursos))
            .unwrap();
        assert_eq!(
            terminal.backend().buffer()[(40, 8)].bg,
            recursos.ui.foco.bg.unwrap()
        );
        i.modo = ModoLocal::Normal;
        let mut pequena = Terminal::new(TestBackend::new(80, 24)).unwrap();
        pequena
            .draw(|f| i.dibujar_mundo(f, Rect::new(0, 0, 80, 22), &mundo, &recursos))
            .unwrap();
        let fuera = pequena.backend().buffer().clone();
        mundo.lugares[1].simbolo = None;
        pequena
            .draw(|f| i.dibujar_mundo(f, Rect::new(0, 0, 80, 22), &mundo, &recursos))
            .unwrap();
        assert_eq!(
            pequena.backend().buffer(),
            &fuera,
            "el símbolo fuera de cámara no escribe celdas"
        );
        mundo.lugares[1].simbolo = Some('H');
        i.mostrar_conexiones = true;
        terminal
            .draw(|f| i.dibujar_mundo(f, area, &mundo, &recursos))
            .unwrap();
        assert_eq!(terminal.backend().buffer()[(40, 8)].symbol(), "O");
        mundo.lugar_jugador = mundo.lugares[1].id;
        terminal
            .draw(|f| i.dibujar_mundo(f, area, &mundo, &recursos))
            .unwrap();
        assert_eq!(terminal.backend().buffer()[(40, 8)].symbol(), "@");
        assert_eq!(i.partida.vista(), antes);
    }

    #[test]
    fn regiones_toman_color_y_modificadores_del_terreno_sin_copiar_su_fondo() {
        let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let contenido = cargar_contenido(&raiz.join("content/base")).unwrap();
        let partida =
            Partida::nueva(&contenido, ConfiguracionPartida { semilla: Some(7) }).unwrap();
        let interfaz = Interfaz::nueva(partida).unwrap();
        let mut mundo = interfaz.ultima_vista_mundo.clone();
        mundo.mapa.visibilidad.fill(VisibilidadTile::Visible);
        let clave = desert_tiger_app::ClaveTipoTile::nueva("montana".into()).unwrap();
        let mut recursos = RecursosVisuales::cargar(&raiz.join("assets/terminal"))
            .unwrap()
            .con_fotogramas_prueba(clave.clone(), &["^"]);
        recursos.ui.region = recursos.ui.region.bg(Color::Magenta);
        mundo.mapa.celdas.fill(clave);
        for lugar in &mut mundo.lugares {
            lugar.coordenadas_rotulo.clear();
        }
        let coordenada = |x| desert_tiger_app::CoordenadaMapa { x, y: 8 };
        mundo.lugares[0].nombre = "L".into();
        mundo.lugares[0].coordenadas_rotulo = vec![coordenada(20)];
        mundo.lugares[26].nombre = "RR".into();
        mundo.lugares[26].coordenadas_rotulo = vec![coordenada(20), coordenada(21)];
        let mut terminal = Terminal::new(TestBackend::new(192, 66)).unwrap();
        // El tile de montaña de prueba es verde: verifica que el color se consulta
        // en el catálogo y no queda fijado a gris en el código del rótulo.
        for (marcas, tile) in [
            (vec!["region"], None),
            (vec!["region", "acuatico"], Some("agua")),
            (vec!["region", "montanoso"], Some("montana")),
            (vec!["region", "boscoso"], Some("bosque")),
            (vec!["region", "arenoso"], Some("arena")),
            (vec!["region", "arido"], Some("sueloArido")),
            (vec!["region", "fertil"], Some("vegetacion")),
            (vec!["region", "pantanoso"], Some("vegetacion")),
            (vec!["region", "fluvial"], Some("aguaRio")),
            (vec!["region", "montanoso", "acuatico"], Some("agua")),
        ] {
            let esperado = tile
                .map(|nombre: &str| {
                    let clave = desert_tiger_app::ClaveTipoTile::nueva(nombre.into()).unwrap();
                    recursos.tile(&clave, 0, 0, 0).estilo
                })
                .unwrap_or(recursos.ui.region);
            mundo.lugares[26].caracteristicas = marcas.into_iter().map(str::to_owned).collect();
            terminal
                .draw(|frame| {
                    interfaz.dibujar_mundo(frame, Rect::new(0, 0, 192, 64), &mundo, &recursos)
                })
                .unwrap();
            let buffer = terminal.backend().buffer();
            assert_eq!(buffer[(20, 8)].symbol(), "L");
            assert_eq!(buffer[(20, 8)].fg, recursos.ui.lugar_geografico.fg.unwrap());
            assert!(!buffer[(20, 8)].modifier.contains(Modifier::BOLD));
            assert!(!buffer[(20, 8)].modifier.contains(Modifier::DIM));
            assert_eq!(buffer[(21, 8)].symbol(), "R");
            assert_eq!(buffer[(21, 8)].fg, esperado.fg.unwrap());
            assert_eq!(buffer[(21, 8)].modifier, esperado.add_modifier);
            assert_eq!(buffer[(21, 8)].bg, Color::Magenta);
        }
        mundo.lugares[0].caracteristicas.push("civilizado".into());
        terminal
            .draw(|frame| {
                interfaz.dibujar_mundo(frame, Rect::new(0, 0, 192, 64), &mundo, &recursos)
            })
            .unwrap();
        let civilizado = &terminal.backend().buffer()[(20, 8)];
        assert_eq!(civilizado.fg, recursos.ui.lugar_civilizado.fg.unwrap());
        assert_eq!(
            civilizado.modifier,
            recursos.ui.lugar_civilizado.add_modifier
        );
        assert!(!civilizado.modifier.contains(Modifier::DIM));
        let mut interfaz = interfaz;
        interfaz.modo = ModoLocal::Seleccion {
            destinos: vec![mundo.lugares[0].id],
            foco: 0,
        };
        terminal
            .draw(|frame| {
                interfaz.dibujar_mundo(frame, Rect::new(0, 0, 192, 64), &mundo, &recursos)
            })
            .unwrap();
        assert_eq!(
            terminal.backend().buffer()[(20, 8)].fg,
            recursos.ui.foco.fg.unwrap()
        );
    }

    #[test]
    fn retratos_conservan_color_y_modificadores_sobre_cada_terreno_al_redimensionar() {
        let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let contenido = cargar_contenido(&raiz.join("content/base")).unwrap();
        let partida =
            Partida::nueva(&contenido, ConfiguracionPartida { semilla: Some(7) }).unwrap();
        let interfaz = Interfaz::nueva(partida).unwrap();
        let mut recursos = RecursosVisuales::cargar(&raiz.join("assets/terminal")).unwrap();
        for fija in [false, true] {
            recursos.paleta = if fija {
                crate::colores::PaletaColores::fija()
            } else {
                crate::colores::PaletaColores::default()
            };
            for ancho in [80, 97, 120] {
                let area = Rect::new(0, 0, ancho, 22);
                let mut mundo = interfaz.ultima_vista_mundo.clone();
                for lugar in &mut mundo.lugares {
                    lugar.coordenadas_rotulo.clear();
                }
                // Se miden los retratos sobre el terreno, sin el equipo.
                mundo.equipo_al_hablar.clear();
                let mut terminal = Terminal::new(TestBackend::new(ancho, 24)).unwrap();
                terminal
                    .draw(|f| {
                        dibujar_retratos(f, area, area, &mundo, &recursos, 0, false);
                        recursos.paleta.aplicar(f.buffer_mut());
                    })
                    .unwrap();
                let retratos = terminal.backend().buffer().clone();
                for tipo in ["agua", "montana", "bosque", "arido", "bosqueQuemado"] {
                    let clave = desert_tiger_app::ClaveTipoTile::nueva(tipo.into()).unwrap();
                    mundo.mapa.celdas.fill(clave);
                    terminal
                        .draw(|f| {
                            interfaz.dibujar_mundo(f, area, &mundo, &recursos);
                            recursos.paleta.aplicar(f.buffer_mut());
                        })
                        .unwrap();
                    let mapa = terminal.backend().buffer();
                    for y in 0..22 {
                        for x in 0..ancho {
                            let esperado = &retratos[(x, y)];
                            if esperado.symbol() == " " {
                                continue;
                            }
                            let actual = &mapa[(x, y)];
                            assert_eq!(
                                actual.symbol(),
                                esperado.symbol(),
                                "glifo en {tipo}, ancho {ancho}, ({x},{y})"
                            );
                            assert_eq!(
                                actual.fg, esperado.fg,
                                "color en {tipo}, ancho {ancho}, ({x},{y})"
                            );
                            assert_eq!(
                                actual.modifier, esperado.modifier,
                                "atributos en {tipo}, ancho {ancho}, ({x},{y})"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn retrato_no_hereda_atributos_pero_conserva_fondos_espacios_y_estilo_propio() {
        let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let contenido = cargar_contenido(&raiz.join("content/base")).unwrap();
        let p = Partida::nueva(&contenido, ConfiguracionPartida { semilla: Some(7) }).unwrap();
        let mundo = p.mundo_visible();
        let base = mundo
            .companeros
            .iter()
            .find(|a| a.nombre == "Sirviente")
            .unwrap()
            .retrato
            .base();
        let sin_estilo = partida_con_retrato_capas().mundo_visible();
        let sin_estilo = sin_estilo
            .jugador
            .retrato
            .rostro()
            .unwrap()
            .expresion("sinEstilo")
            .unwrap();
        let recursos = RecursosVisuales::cargar(&raiz.join("assets/terminal")).unwrap();
        let heredados = Modifier::BOLD | Modifier::DIM | Modifier::REVERSED;
        for grafico in [base, sin_estilo] {
            let render = |modificadores| {
                let mut t = Terminal::new(TestBackend::new(80, 24)).unwrap();
                t.draw(|f| {
                    for c in &mut f.buffer_mut().content {
                        c.set_char('?').set_style(
                            Style::default()
                                .fg(Color::Green)
                                .bg(Color::Blue)
                                .add_modifier(modificadores),
                        );
                    }
                    dibujar_grafico_retrato(f, Rect::new(0, 0, 80, 24), 0, 0, grafico, &recursos);
                })
                .unwrap();
                t.backend().buffer().clone()
            };
            let plano = render(Modifier::empty());
            let decorado = render(heredados);
            for (i, celda) in grafico.celdas().iter().enumerate() {
                let posicion = ((i % grafico.ancho()) as u16, (i / grafico.ancho()) as u16);
                if celda.glifo == ' ' {
                    assert_eq!(decorado[posicion].symbol(), "?");
                    assert_eq!(decorado[posicion].modifier, heredados);
                    assert_eq!(decorado[posicion].bg, Color::Blue);
                } else {
                    assert_eq!(decorado[posicion], plano[posicion]);
                    match celda.estilo {
                        None => {
                            assert_eq!(
                                decorado[posicion].modifier,
                                recursos.ui.destacado.add_modifier
                            );
                            assert_eq!(decorado[posicion].bg, Color::Blue);
                        }
                        Some(estilo) if estilo.fondo.is_none() => {
                            assert_eq!(decorado[posicion].bg, Color::Blue)
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    #[test]
    fn musica_continua_desde_menu_con_sirviente_del_grupo() {
        use crate::musica_campamento::{AgendaMusica, ProgresoMusica};
        let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let c = cargar_contenido(&raiz.join("content/base")).unwrap();
        let mut p = Partida::nueva(&c, ConfiguracionPartida { semilla: Some(7) }).unwrap();
        for _ in 0..20 {
            if let VistaSesion::PresentandoEvento(v) = p.vista() {
                p.procesar(IntencionFrontend::ContinuarEvento { presentacion: v.id })
                    .unwrap();
            } else {
                break;
            }
        }
        let mut i = Interfaz::nueva(p).unwrap();
        i.enviar(IntencionFrontend::ComenzarCampamento);
        assert!(i.campamento.is_some());
        let ajustes = Some(AgendaMusica {
            inicial: (60, 60),
            pausa: (20, 180),
        });
        i.actualizar_musica(Duration::ZERO, None, true, None);
        for code in [KeyCode::Esc, KeyCode::Up, KeyCode::Enter] {
            i.manejar_tecla(KeyEvent::new(code, KeyModifiers::NONE));
        }
        i.actualizar_musica(Duration::ZERO, None, true, None);
        assert_eq!(i.solicitud_musica(), 0);
        assert!(
            i.campamento
                .as_ref()
                .unwrap()
                .estado_musica
                .contains("preparando")
        );
        i.actualizar_musica(Duration::from_secs(1), None, true, ajustes);
        let evento = i.solicitud_musica();
        assert!(
            evento > 0,
            "sin solicitud; candidatos: {:?}",
            crate::musica_campamento::candidatos(
                &i.partida,
                match &i.vista {
                    VistaSesion::Acampando(v) => v,
                    _ => panic!("no está acampando"),
                }
            )
        );
        i.actualizar_musica(
            Duration::from_secs(2),
            Some(ProgresoMusica {
                evento,
                transcurrido: Duration::from_secs(1),
                finalizada: false,
            }),
            true,
            ajustes,
        );
        assert!(i.musica.notas().is_some());
    }

    #[test]
    fn notas_musicales_siguen_al_sirviente_solo_con_audio_confirmado_y_respetan_recorte() {
        use crate::musica_campamento::{AgendaMusica, ProgresoMusica};
        let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let c = cargar_contenido(&raiz.join("content/base")).unwrap();
        let mut i =
            Interfaz::nueva(Partida::nueva(&c, ConfiguracionPartida { semilla: Some(7) }).unwrap())
                .unwrap();
        let mut r = RecursosVisuales::cargar(&raiz.join("assets/terminal")).unwrap();
        r.efecto_fogata = None;
        i.enviar(IntencionFrontend::ComenzarCampamento);
        // Esta prueba aísla las notas: la misma cara musical en ambos cuadros.
        for actor in i
            .ultima_vista_mundo
            .companeros
            .iter_mut()
            .chain(std::iter::once(&mut i.ultima_vista_mundo.jugador))
        {
            actor.expresion = Some("music".into());
        }
        let ajustes = Some(AgendaMusica {
            inicial: (1, 1),
            pausa: (2, 2),
        });
        i.actualizar_musica(Duration::ZERO, None, true, ajustes);
        i.actualizar_musica(Duration::from_secs(1), None, true, ajustes);
        let evento = i.solicitud_musica();
        assert!(evento > 0 && i.musica.notas().is_none());
        let base = cuadro_campamento(&i, &r, 80, 24);
        let mut vistos = 0;
        let mut cuadros = Vec::new();
        for ms in [0, 450, 900, 1400] {
            i.actualizar_musica(
                Duration::from_secs(2),
                Some(ProgresoMusica {
                    evento,
                    transcurrido: Duration::from_millis(ms),
                    finalizada: false,
                }),
                true,
                ajustes,
            );
            let notas = i.musica.notas().unwrap();
            assert_eq!(
                i.ultima_vista_mundo
                    .companeros
                    .iter()
                    .find(|a| a.id == notas.actor)
                    .unwrap()
                    .nombre,
                "Sirviente"
            );
            let cuadro = cuadro_campamento(&i, &r, 80, 24);
            for y in 0..24 {
                for x in 0..80 {
                    if cuadro[(x, y)] != base[(x, y)] {
                        assert_eq!(base[(x, y)].symbol(), " ");
                        assert_eq!(cuadro[(x, y)].bg, base[(x, y)].bg);
                        assert!(["♪", "♫", "♩"].contains(&cuadro[(x, y)].symbol()));
                        assert!((6..22).contains(&y));
                        vistos += 1;
                    }
                }
            }
            cuadros.push(cuadro);
            let _ = cuadro_campamento(&i, &r, 79, 23);
        }
        assert!(
            vistos > 0,
            "debe verse alguna nota en los retratos oficiales"
        );
        assert_ne!(cuadros[0], cuadros[2]);
        for glifo in ['♪', '♫', '♩'] {
            assert_eq!(UnicodeWidthChar::width(glifo), Some(1));
        }
        i.actualizar_musica(Duration::from_secs(3), None, false, ajustes);
        assert!(i.musica.notas().is_none() && i.solicitud_musica() == 0);
        assert_eq!(base, cuadro_campamento(&i, &r, 80, 24));
    }

    #[test]
    fn rostro_music_es_para_todo_el_grupo_y_restaura_las_expresiones_previas() {
        let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let c = cargar_contenido(&raiz.join("content/base")).unwrap();
        let p = Partida::nueva(&c, ConfiguracionPartida { semilla: Some(7) }).unwrap();
        let antes = p.vista();
        let mut mundo = p.mundo_visible();
        for actor in mundo
            .companeros
            .iter_mut()
            .chain(std::iter::once(&mut mundo.jugador))
        {
            actor.expresion = Some("angry".into());
        }
        let recursos = RecursosVisuales::cargar(&raiz.join("assets/terminal")).unwrap();
        let paso = (0..40)
            .find(|&p| {
                mundo
                    .companeros
                    .iter()
                    .chain(std::iter::once(&mundo.jugador))
                    .all(|a| !parpadeando(a, p))
            })
            .unwrap();
        let render = |mundo: &VistaMundo, musica| {
            let mut t = Terminal::new(TestBackend::new(80, 24)).unwrap();
            t.draw(|f| {
                let area = f.area();
                dibujar_retratos(f, area, area, mundo, &recursos, paso, musica);
            })
            .unwrap();
            t.backend().buffer().clone()
        };
        let base = render(&mundo, false);
        let disfrutando = render(&mundo, true);
        let rectangulos: Vec<_> = disposicion_retratos(&mundo, Rect::new(0, 0, 80, 24))
            .map(|(actor, x, y)| {
                let rostro = actor.retrato.rostro().unwrap();
                let grafico = rostro
                    .expresion("music")
                    .expect("el grupo inicial tiene cara musical");
                // Al cambiar de expresión también desaparecen los píxeles de
                // la anterior; los dibujos pueden tener tamaños diferentes.
                let anterior = actor.expresion.as_deref().and_then(|e| rostro.expresion(e));
                let ancho = anterior.map_or(grafico.ancho(), |g| g.ancho().max(grafico.ancho()));
                let alto = anterior.map_or(grafico.alto(), |g| g.alto().max(grafico.alto()));
                (
                    x + rostro.origen().x as i64,
                    y + rostro.origen().y as i64,
                    ancho as i64,
                    alto as i64,
                )
            })
            .collect();
        for &(x, y, ancho, alto) in &rectangulos {
            assert!((y..y + alto).any(|py| {
                (x..x + ancho)
                    .any(|px| base[(px as u16, py as u16)] != disfrutando[(px as u16, py as u16)])
            }));
        }
        for py in 0..24 {
            for px in 0..80 {
                if base[(px, py)] != disfrutando[(px, py)] {
                    assert!(
                        rectangulos
                            .iter()
                            .any(|&(x, y, w, h)| (x..x + w).contains(&i64::from(px))
                                && (y..y + h).contains(&i64::from(py)))
                    );
                }
            }
        }
        assert_eq!(render(&mundo, false), base);
        assert!(
            mundo
                .companeros
                .iter()
                .chain(std::iter::once(&mundo.jugador))
                .all(|a| a.expresion.as_deref() == Some("angry"))
        );
        let mut sin_variante = partida_con_retrato_capas().mundo_visible();
        sin_variante.companeros.clear();
        sin_variante.jugador.expresion = Some("enojado".into());
        assert_eq!(render(&sin_variante, true), render(&sin_variante, false));
        assert_eq!(p.vista(), antes);
    }

    #[test]
    fn paisaje_del_viaje_sigue_lugar_confirmado_y_no_foco_o_siguiente_lugar() {
        let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let contenido = cargar_contenido(&raiz.join("content/base")).unwrap();
        let mut i = Interfaz::nueva(
            Partida::nueva(&contenido, ConfiguracionPartida { semilla: Some(7) }).unwrap(),
        )
        .unwrap();
        let inicial = i.ambiente_sonoro();
        i.manejar_tecla(KeyEvent::new(KeyCode::Char('v'), KeyModifiers::NONE));
        i.manejar_tecla(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
        assert_eq!(i.ambiente_sonoro(), inicial);
        i.manejar_tecla(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
        let bosque = i
            .ultima_vista_mundo
            .lugares
            .iter()
            .find(|l| l.nombre == "Bosque oscuro")
            .unwrap()
            .id;
        let mar = i
            .ultima_vista_mundo
            .lugares
            .iter()
            .find(|l| l.nombre == "Aguas de Ámbar")
            .unwrap()
            .id;
        // El bandido conoce este recorrido: habrá una decisión de plan sin
        // depender de incidentes aleatorios o de la topología de los mares.
        let destino_conocido = i
            .ultima_vista_mundo
            .lugares
            .iter()
            .find(|l| l.nombre == "Hamada de Zahrun")
            .unwrap()
            .id;
        i.enviar(IntencionFrontend::ComenzarViaje {
            destino: destino_conocido,
        });
        let mut hubo_fragmento = false;
        let mut hubo_decision = false;
        for _ in 0..500 {
            let vista_real = i.vista.clone();
            match &mut i.vista {
                VistaSesion::PresentandoAccion(f) => {
                    f.progreso.lugar_confirmado = bosque;
                    f.progreso.siguiente_lugar = Some(mar);
                    hubo_fragmento = true;
                }
                VistaSesion::EsperandoDecision(d) => {
                    d.progreso.lugar_confirmado = bosque;
                    d.progreso.siguiente_lugar = Some(mar);
                    hubo_decision = true;
                }
                _ => break,
            }
            let paisaje = i.ambiente_sonoro();
            assert!(paisaje.exterior && paisaje.bosque && paisaje.rio && !paisaje.mar);
            i.vista = vista_real;
            if hubo_fragmento && hubo_decision {
                break;
            }
            match i.vista.clone() {
                VistaSesion::PresentandoAccion(f) => {
                    i.enviar(IntencionFrontend::ContinuarPresentacion { fragmento: f.id })
                }
                VistaSesion::EsperandoDecision(d) => {
                    i.enviar(IntencionFrontend::ResponderDecision {
                        decision: d.id,
                        opcion: d.opciones[0].id,
                    })
                }
                _ => break,
            }
        }
        assert!(hubo_fragmento && hubo_decision);
    }

    #[test]
    fn aviso_audio_respeta_prioridades_y_solo_se_retira_despues_de_dibujarse() {
        let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let contenido = cargar_contenido(&raiz.join("content/base")).unwrap();
        let recursos = RecursosVisuales::cargar(&raiz.join("assets/terminal")).unwrap();
        let mut i = Interfaz::nueva(
            Partida::nueva(&contenido, ConfiguracionPartida { semilla: Some(7) }).unwrap(),
        )
        .unwrap();
        let tecla = |c| KeyEvent::new(c, KeyModifiers::NONE);
        i.manejar_tecla(tecla(KeyCode::Char('q')));
        i.recibir_aviso_audio(AvisoAudio::Configuracion);
        assert!(!i.aviso_audio_visible());
        i.manejar_tecla(tecla(KeyCode::Char('n')));
        assert!(i.aviso_audio.is_some());
        let mut pequena = Terminal::new(TestBackend::new(79, 23)).unwrap();
        pequena.draw(|f| i.dibujar(f, &recursos)).unwrap();
        i.manejar_tecla(tecla(KeyCode::Char('x')));
        assert!(i.aviso_audio.is_some());
        i.error_recuperable = Some("problema de juego".into());
        assert!(!i.aviso_audio_visible());
        assert!(i.texto_contextual().contains("problema de juego"));
        i.error_recuperable = None;
        i.manejar_tecla(tecla(KeyCode::Char('v')));
        assert!(!i.aviso_audio_visible());
        i.manejar_tecla(tecla(KeyCode::Esc));
        i.manejar_tecla(tecla(KeyCode::Char('a')));
        assert!(i.aviso_audio_visible());
        let mut normal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        normal.draw(|f| i.dibujar(f, &recursos)).unwrap();
        assert!(i.texto_contextual().contains("Audio no disponible"));
        assert_eq!(i.estilo_contextual(&recursos), recursos.ui.secundario);
        i.manejar_tecla(tecla(KeyCode::Right));
        assert!(i.aviso_audio.is_none());
        assert!(i.ambiente_sonoro().fogata);
    }

    #[test]
    fn ambiente_se_conserva_en_fichas_y_cierre_rechazado_pero_no_en_salida_o_fatal() {
        let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let contenido = cargar_contenido(&raiz.join("content/base")).unwrap();
        let mut i = Interfaz::nueva(
            Partida::nueva(&contenido, ConfiguracionPartida { semilla: Some(7) }).unwrap(),
        )
        .unwrap();
        let tecla = |c| KeyEvent::new(c, KeyModifiers::NONE);
        i.manejar_tecla(tecla(KeyCode::Char('a')));
        for codigo in [
            KeyCode::Enter,
            KeyCode::PageDown,
            KeyCode::Left,
            KeyCode::Right,
            KeyCode::Up,
            KeyCode::Down,
        ] {
            i.manejar_tecla(tecla(codigo));
            assert!(i.ambiente_sonoro().fogata);
        }
        let id = match &i.vista {
            VistaSesion::Acampando(v) => v.id,
            _ => panic!("campamento esperado"),
        };
        i.enviar(IntencionFrontend::AbandonarCampamento { campamento: id });
        i.enviar(IntencionFrontend::ComenzarCampamento);
        // Un token del campamento anterior no puede cerrar el actual.
        i.enviar(IntencionFrontend::AbandonarCampamento { campamento: id });
        assert!(i.ambiente_sonoro().fogata);
        assert!(i.error_recuperable.is_some());
        i.manejar_tecla(tecla(KeyCode::Char('q')));
        i.manejar_tecla(tecla(KeyCode::Char('s')));
        assert_eq!(i.ambiente_sonoro(), AmbienteSonoro::SILENCIO);
        i.salir = false;
        i.vista = VistaSesion::Fatal(desert_tiger_app::VistaFatal {
            codigo: desert_tiger_app::CodigoFatalSesion::Motor,
            mensaje: "fallo de prueba".into(),
        });
        assert_eq!(i.ambiente_sonoro(), AmbienteSonoro::SILENCIO);
    }

    #[test]
    fn campamento_por_teclas_conserva_ficha_al_cancelar_q_y_vuelve_a_viajar() {
        let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let contenido = cargar_contenido(&raiz.join("content/base")).unwrap();
        let recursos = RecursosVisuales::cargar(&raiz.join("assets/terminal")).unwrap();
        let partida =
            Partida::nueva(&contenido, ConfiguracionPartida { semilla: Some(7) }).unwrap();
        let mut interfaz = Interfaz::nueva(partida).unwrap();
        let tecla = |c| KeyEvent::new(c, KeyModifiers::NONE);
        assert!(!interfaz.ambiente_sonoro().fogata);
        interfaz.manejar_tecla(tecla(KeyCode::Char('a')));
        assert!(interfaz.ambiente_sonoro().fogata);
        assert!(matches!(interfaz.vista, VistaSesion::Acampando(_)));
        let antes = interfaz.texto_contextual();
        interfaz.manejar_tecla(tecla(KeyCode::Char('q')));
        assert!(interfaz.confirmar_salida);
        assert!(interfaz.ambiente_sonoro().fogata);
        interfaz.manejar_tecla(tecla(KeyCode::Char('n')));
        assert_eq!(interfaz.texto_contextual(), antes);
        let mut terminal = Terminal::new(TestBackend::new(79, 24)).unwrap();
        terminal.draw(|f| interfaz.dibujar(f, &recursos)).unwrap();
        assert!(interfaz.ambiente_sonoro().fogata);
        assert_eq!(interfaz.texto_contextual(), antes);
        terminal.backend_mut().resize(80, 24);
        terminal.resize(Rect::new(0, 0, 80, 24)).unwrap();
        terminal.draw(|f| interfaz.dibujar(f, &recursos)).unwrap();
        assert!(interfaz.campamento.is_some());
        interfaz.manejar_tecla(tecla(KeyCode::Esc));
        assert!(matches!(interfaz.vista, VistaSesion::Acampando(_)));
        interfaz.manejar_tecla(tecla(KeyCode::Enter));
        assert!(matches!(interfaz.vista, VistaSesion::Disponible(_)));
        assert!(interfaz.campamento.is_none());
        assert!(!interfaz.ambiente_sonoro().fogata);
        interfaz.manejar_tecla(tecla(KeyCode::Char('v')));
        assert!(matches!(interfaz.modo, ModoLocal::Seleccion { .. }));
    }

    fn partida_con_retrato_capas() -> Partida {
        partida_con_retrato_y_arte(None)
    }

    fn partida_con_retrato_y_arte(arte: Option<&str>) -> Partida {
        partida_con_retrato_y_arte_y_viajero(arte, false)
    }
    fn partida_con_retrato_y_arte_y_viajero(arte: Option<&str>, viajero: bool) -> Partida {
        partida_preparada(arte, viajero, false)
    }
    fn partida_preparada(arte: Option<&str>, viajero: bool, colectivo: bool) -> Partida {
        use std::fs;
        use std::sync::atomic::{AtomicU64, Ordering};
        static NUMERO: AtomicU64 = AtomicU64::new(0);
        let destino = std::env::temp_dir().join(format!(
            "desert-tiger-retrato-capas-{}-{}",
            std::process::id(),
            NUMERO.fetch_add(1, Ordering::Relaxed)
        ));
        struct Temporal(PathBuf);
        impl Drop for Temporal {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.0);
            }
        }
        fn copiar(origen: &std::path::Path, destino: &std::path::Path) {
            fs::create_dir_all(destino).unwrap();
            for entrada in fs::read_dir(origen).unwrap() {
                let entrada = entrada.unwrap();
                let siguiente = destino.join(entrada.file_name());
                if entrada.file_type().unwrap().is_dir() {
                    copiar(&entrada.path(), &siguiente);
                } else {
                    fs::copy(entrada.path(), siguiente).unwrap();
                }
            }
        }
        let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../content/base");
        fs::create_dir(&destino).unwrap();
        let _temporal = Temporal(destino.clone());
        copiar(&raiz, &destino);
        fs::write(
            destino.join("actors/principe_perdido.ron"),
            r#"(
            clave: "principe_perdido", nombre: "Príncipe Perdido", ubicacion_inicial: EnLugar("zona_arida"),
            caracteristicas: [], relaciones: [], politica: Ninguna,
            retrato: Some((
                paleta: {
                    'b': (frente: "blanco", fondo: Some("negro")),
                    'e': (frente: "rojo", fondo: Some("verde")),
                    'p': (frente: "cian", fondo: None),
                },
                base: (arte: "abcd\nefgh\nijkl", estilos: Some("bbbb\nbbbb\nbbbb")),
                rostro: Some((origen: (x: 0, y: 0), expresiones: {
                    "enojado": (arte: "X ZW\n Q  ", estilos: Some("eeee\neeee")),
                    "sinEstilo": (arte: "a b", estilos: None),
                })),
                parpadeo: Some((origen: (x: 1, y: 0), intervalo_ms: 1000, duracion_ms: 250,
                    ojo_cerrado: (arte: " C ", estilos: Some("ppp")),
                )),
            )),
        )"#,
        )
        .unwrap();
        // Sin la apertura, que habla de Ashur: Rashak ya va en el grupo.
        fs::remove_dir_all(destino.join("events")).unwrap();
        let world = destino.join("world.ron");
        fs::write(
            &world,
            fs::read_to_string(&world).unwrap().replace(
                "companeros_iniciales: [",
                "companeros_iniciales: [\"bandido\",",
            ),
        )
        .unwrap();
        for nombre in ["bandido", "sirviente"] {
            let ruta = destino.join("actors").join(format!("{nombre}.ron"));
            let original = fs::read_to_string(&ruta).unwrap();
            fs::write(
                ruta,
                original.replace(
                    "ubicacion_inicial: EnLugar(\"costa_ambar\")",
                    "ubicacion_inicial: EnLugar(\"zona_arida\")",
                ),
            )
            .unwrap();
        }
        if let Some(arte) = arte {
            let ruta = destino.join("places/zona_arida.ron");
            let original = fs::read_to_string(&ruta).unwrap();
            fs::write(&ruta, original.replacen("(\n", &format!("(\n{arte}\n"), 1)).unwrap();
        }
        if viajero {
            let ruta = destino.join("actors/principe_perdido.ron");
            let texto = fs::read_to_string(&ruta).unwrap();
            fs::write(
                ruta,
                texto.replace(
                    "caracteristicas: [], relaciones: []",
                    "caracteristicas: [\"viajero\"], relaciones: []",
                ),
            )
            .unwrap();
        }
        if colectivo {
            let world = destino.join("world.ron");
            fs::write(
                &world,
                fs::read_to_string(&world).unwrap().replacen(
                    '(',
                    "(colectivos:[\"compania_prueba\"],",
                    1,
                ),
            )
            .unwrap();
            fs::create_dir(destino.join("collectives")).unwrap();
            fs::write(destino.join("collectives/compania_prueba.ron"),r#"(clave:"compania_prueba",nombre:"Compañía de prueba",descripcion:"Una compañía.",ubicacion_inicial:EnLugar("zona_arida"))"#).unwrap();
            for nombre in ["principe_perdido", "bandido", "sirviente"] {
                let ruta = destino.join("actors").join(format!("{nombre}.ron"));
                let t = fs::read_to_string(&ruta).unwrap().replace(
                    "ubicacion_inicial: EnLugar(\"zona_arida\")",
                    "ubicacion_inicial: EnColectivo(\"compania_prueba\")",
                );
                fs::write(ruta, t).unwrap();
            }
        }
        let contenido = cargar_contenido(&destino).unwrap();
        Partida::nueva(&contenido, ConfiguracionPartida { semilla: Some(0) }).unwrap()
    }

    #[test]
    fn paisaje_respeta_contexto_capas_seleccion_y_exclusiones() {
        let dibujo = vec!["#".repeat(100); 10].join("\n");
        let campo = format!("arte: Some((base: (arte: {dibujo:?}, estilos: None))),");
        let mut i = Interfaz::nueva(partida_con_retrato_y_arte(Some(&campo))).unwrap();
        i.ultima_vista_mundo.companeros.clear();
        let origen = i.ultima_vista_mundo.lugar_jugador;
        let arte = i.arte_lugar_visible().unwrap().clone();
        assert!(
            i.ultima_vista_mundo
                .lugares
                .iter()
                .find(|l| l.id == origen)
                .unwrap()
                .descripcion
                .is_empty()
        );
        let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let recursos = RecursosVisuales::cargar(&raiz.join("assets/terminal")).unwrap();
        let render = |i: &Interfaz, ancho, alto| {
            let mut t = Terminal::new(TestBackend::new(ancho, alto)).unwrap();
            t.draw(|f| i.dibujar(f, &recursos)).unwrap();
            t.backend().buffer().clone()
        };
        let completo = render(&i, 80, 24);
        assert_eq!(completo[(70, 21)].symbol(), "#");
        assert_ne!(
            completo[(0, 21)].symbol(),
            "#",
            "el actor queda por delante"
        );
        assert!(
            completo
                .content
                .iter()
                .enumerate()
                .filter(|(n, _)| n / 80 >= 22)
                .all(|(_, c)| c.symbol() != "#")
        );
        let original = i.partida.vista();
        let amplio = render(&i, 120, 30);
        assert_eq!(amplio[(109, 27)].symbol(), "#");
        assert_ne!(amplio[(110, 27)].symbol(), "#");
        assert_eq!(i.partida.vista(), original);

        let destino = i
            .ultima_vista_mundo
            .acciones
            .iter()
            .find_map(|a| match a {
                AccionDisponible::Viajar { destinos } => destinos.first().copied(),
                _ => None,
            })
            .unwrap();
        i.modo = ModoLocal::Seleccion {
            destinos: vec![destino],
            foco: 0,
        };
        assert_eq!(
            i.arte_lugar_visible(),
            Some(&arte),
            "seleccionar no previsualiza otro lugar"
        );
        let selector = render(&i, 80, 24);
        assert_eq!(selector[(40, 21)].symbol(), "#");
        let borde_lista = i.geometria_mapa.get().unwrap().area.right();
        assert!((borde_lista..80).all(|x| (0..22).all(|y| selector[(x, y)].symbol() != "#")));
        i.modo = ModoLocal::Normal;
        i.inspector.activo = true;
        assert!(i.arte_lugar_visible().is_none());
        i.inspector.activo = false;
        i.mostrar_conexiones = true;
        assert!(i.arte_lugar_visible().is_none());
        i.mostrar_conexiones = false;
        i.enviar(IntencionFrontend::ComenzarViaje { destino });
        match &mut i.vista {
            VistaSesion::PresentandoAccion(v) => {
                v.progreso.lugar_confirmado = destino;
                v.progreso.lugar_paisaje = origen;
            }
            VistaSesion::EsperandoDecision(v) => {
                // La composición del paisaje se prueba en una viñeta ordinaria.
                v.presentacion = desert_tiger_app::PresentacionDecision::Vineta;
                v.progreso.lugar_confirmado = destino;
                v.progreso.lugar_paisaje = origen;
            }
            _ => panic!("se esperaba una viñeta"),
        }
        assert_eq!(i.arte_lugar_visible(), Some(&arte));
        let modal = render(&i, 80, 24);
        assert!(
            modal.content.iter().filter(|c| c.symbol() == "#").count()
                < completo
                    .content
                    .iter()
                    .filter(|c| c.symbol() == "#")
                    .count(),
            "la ventana tapa el paisaje"
        );
        let antes = i.vista.clone();
        i.mostrar_detalle = true;
        render(&i, 100, 28);
        assert_eq!(i.vista, antes);
        i.ultima_vista_mundo
            .lugares
            .iter_mut()
            .find(|l| l.id == origen)
            .unwrap()
            .arte = None;
        assert!(i.arte_lugar_visible().is_none());
        assert!(render(&i, 80, 24).content.iter().all(|c| c.symbol() != "#"));

        i.ultima_vista_mundo
            .lugares
            .iter_mut()
            .find(|l| l.id == destino)
            .unwrap()
            .arte = Some(arte.clone());
        assert_eq!(i.arte_lugar_visible(), Some(&arte));
        assert!(render(&i, 80, 24).content.iter().any(|c| c.symbol() == "#"));

        let oculto = i
            .ultima_vista_mundo
            .lugares
            .iter_mut()
            .find(|l| l.caracteristicas.iter().any(|c| c == "oculto"))
            .unwrap();
        oculto.nombre.clear();
        oculto.coordenadas_rotulo.clear();
        oculto.arte = Some(arte.clone());
        let id_oculto = oculto.id;
        i.ultima_vista_mundo.lugar_jugador = id_oculto;
        i.vista = VistaSesion::Disponible(i.ultima_vista_mundo.clone());
        assert_eq!(i.arte_lugar_visible(), Some(&arte));
        assert!(render(&i, 79, 24).content.iter().all(|c| c.symbol() != "#"));
        i.vista = VistaSesion::Fatal(desert_tiger_app::VistaFatal {
            codigo: desert_tiger_app::CodigoFatalSesion::Motor,
            mensaje: "Error de prueba".into(),
        });
        assert!(i.arte_lugar_visible().is_none());
        let mut campamento = Interfaz::nueva(partida_con_retrato_y_arte(Some(&campo))).unwrap();
        campamento.enviar(IntencionFrontend::ComenzarCampamento);
        assert!(campamento.arte_lugar_visible().is_none());
    }

    #[test]
    fn el_final_muestra_el_epilogo_y_la_cronica_y_enter_sale() {
        let (mut i, recursos, mut terminal) = preparar_inspector();
        i.vista = VistaSesion::Fin(desert_tiger_app::VistaFin {
            titulo: "La muerte de Ashur".into(),
            gana: false,
            texto: "Pasaron 40 días.\n\nAshur murió a manos de Zahrim.\nNadin vive.\n\nEn Nuris gobierna Miraz.".into(),
            cronica: "3 de marzo de 2025\nZahrim mata a Ashur.".into(),
        });
        terminal.draw(|f| i.dibujar(f, &recursos)).unwrap();
        let ancho = terminal.backend().buffer().area.width as usize;
        let celdas = &terminal.backend().buffer().content;
        let pantalla: Vec<String> = celdas
            .chunks(ancho)
            .map(|f| f.iter().map(|c| c.symbol()).collect())
            .collect();
        for texto in ["La muerte de Ashur", "Nadin vive.", "En Nuris gobierna Miraz."] {
            assert!(pantalla.iter().any(|f| f.contains(texto)), "{texto}");
        }
        i.manejar_tecla(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert!(!i.salir);
        terminal.draw(|f| i.dibujar(f, &recursos)).unwrap();
        let pantalla: String = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(pantalla.contains("Zahrim mata a Ashur."));
        i.manejar_tecla(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert!(i.salir);
    }

    #[test]
    fn retratos_alternativos_se_proyectan_en_campamento_y_cada_vista_sin_modificar_partida() {
        let (interfaz, recursos, mut terminal) = preparar_inspector();
        let original = interfaz.partida.mundo_visible();
        let alternativa = partida_con_retrato_capas().mundo_visible().jugador.retrato;
        let jugador = original.jugador.id;
        let companero = original.companeros[0].id;
        let mut interfaz = interfaz.con_retratos(HashMap::from([
            (jugador, alternativa.clone()),
            (companero, alternativa.clone()),
        ]));
        let comprobar = |interfaz: &Interfaz| {
            let mundo = &interfaz.ultima_vista_mundo;
            assert_eq!(mundo.jugador.retrato, alternativa);
            assert_eq!(mundo.companeros[0].retrato, alternativa);
            assert_eq!(mundo.companeros[1].retrato, original.companeros[1].retrato);
            assert_eq!(
                interfaz.partida.mundo_visible().jugador.retrato,
                original.jugador.retrato
            );
            if let VistaSesion::Disponible(disponible) = &interfaz.vista {
                assert_eq!(disponible.jugador.retrato, alternativa);
                assert_eq!(disponible.companeros[0].retrato, alternativa);
            }
        };
        comprobar(&interfaz);
        assert_ne!(
            original.jugador.retrato.base().ancho(),
            alternativa.base().ancho()
        );
        interfaz.enviar(IntencionFrontend::ComenzarCampamento);
        comprobar(&interfaz);
        let VistaSesion::Acampando(campamento) = &interfaz.vista else {
            panic!("campamento esperado")
        };
        let campamento = campamento.id;
        interfaz.ultima_vista_mundo.jugador.expresion = Some("enojado".into());
        let actor = &interfaz.ultima_vista_mundo.jugador;
        let abierto = (0..4).find(|&paso| !parpadeando(actor, paso)).unwrap();
        interfaz.reloj.avanzar(PASO_ANIMACION * abierto as u32);
        let area = Rect::new(0, 0, 120, 48);
        let (_, x, y) = disposicion_retratos(&interfaz.ultima_vista_mundo, area)
            .find(|(actor, _, _)| actor.id == jugador)
            .unwrap();
        assert_eq!(
            y, 45,
            "la altura alternativa determina la posición en campamento"
        );
        terminal
            .draw(|frame| interfaz.dibujar(frame, &recursos))
            .unwrap();
        assert_eq!(
            terminal.backend().buffer()[(x as u16, y as u16)].symbol(),
            "X"
        );
        interfaz.enviar(IntencionFrontend::AbandonarCampamento { campamento });
        comprobar(&interfaz);
        let destino = destinos_viaje(&interfaz.ultima_vista_mundo).unwrap()[0];
        interfaz.enviar(IntencionFrontend::ComenzarViaje { destino });
        for _ in 0..500 {
            comprobar(&interfaz);
            match interfaz.vista.clone() {
                VistaSesion::PresentandoAccion(fragmento) => {
                    interfaz.enviar(IntencionFrontend::ContinuarPresentacion {
                        fragmento: fragmento.id,
                    })
                }
                VistaSesion::EsperandoDecision(decision) => {
                    interfaz.enviar(IntencionFrontend::ResponderDecision {
                        decision: decision.id,
                        opcion: decision.opciones[0].id,
                    })
                }
                VistaSesion::Disponible(_) => return,
                _ => panic!("vista inesperada durante el viaje"),
            }
        }
        panic!("el viaje debe terminar");
    }

    #[test]
    fn expresion_y_ojo_se_superponen_con_transparencia_y_prioridad() {
        let mut interfaz = Interfaz::nueva(partida_con_retrato_capas()).unwrap();
        interfaz.ultima_vista_mundo.companeros.clear();
        let antes = interfaz.partida.vista();
        let actor = &interfaz.ultima_vista_mundo.jugador;
        let abierto = (0..4).find(|&p| !parpadeando(actor, p)).unwrap();
        let cerrado = (0..4).find(|&p| parpadeando(actor, p)).unwrap();
        let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/terminal");
        let recursos = RecursosVisuales::cargar(&raiz).unwrap();
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        interfaz.reloj = RelojVisual::default();
        interfaz.reloj.avanzar(PASO_ANIMACION * abierto as u32);
        interfaz.ultima_vista_mundo.jugador.expresion = Some("enojado".into());
        terminal.draw(|f| interfaz.dibujar(f, &recursos)).unwrap();
        let buffer = terminal.backend().buffer();
        assert_eq!(buffer[(0, 19)].symbol(), "X");
        assert_eq!(buffer[(1, 19)].symbol(), "b");
        assert_eq!(buffer[(2, 19)].symbol(), "Z");
        assert_eq!(buffer[(1, 20)].symbol(), "Q");
        interfaz.reloj = RelojVisual::default();
        interfaz.reloj.avanzar(PASO_ANIMACION * cerrado as u32);
        terminal.draw(|f| interfaz.dibujar(f, &recursos)).unwrap();
        let buffer = terminal.backend().buffer();
        assert_eq!(buffer[(0, 19)].symbol(), "X");
        assert_eq!(buffer[(1, 19)].symbol(), "b");
        assert_eq!(buffer[(2, 19)].symbol(), "C");
        assert_eq!(buffer[(3, 19)].symbol(), "W");
        assert_eq!(buffer[(2, 19)].fg, Color::Cyan);
        assert_eq!(buffer[(2, 19)].bg, Color::Green);
        interfaz.reloj = RelojVisual::default();
        interfaz.reloj.avanzar(PASO_ANIMACION * abierto as u32);
        interfaz.ultima_vista_mundo.jugador.expresion = Some("inexistente".into());
        terminal.draw(|f| interfaz.dibujar(f, &recursos)).unwrap();
        assert_eq!(terminal.backend().buffer()[(0, 19)].symbol(), "a");
        assert_eq!(interfaz.partida.vista(), antes);
    }

    #[test]
    fn los_actores_no_comparten_todos_la_fase_de_parpadeo() {
        let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../content/base");
        let contenido = cargar_contenido(&raiz).unwrap();
        let partida =
            Partida::nueva(&contenido, ConfiguracionPartida { semilla: Some(0) }).unwrap();
        let interfaz = Interfaz::nueva(partida).unwrap();
        let mut actor = interfaz.ultima_vista_mundo.jugador.clone();
        let periodo =
            usize::try_from(actor.retrato.parpadeo().unwrap().intervalo_ms() / 250).unwrap();
        let secuencias: Vec<Vec<bool>> = (0..5)
            .map(|id| {
                actor.id = desert_tiger_app::IdActor::desde_posicion(id).unwrap();
                (0..periodo).map(|p| parpadeando(&actor, p)).collect()
            })
            .collect();
        assert!(
            secuencias
                .iter()
                .all(|s| s.iter().any(|&cerrado| cerrado) && s.iter().any(|&cerrado| !cerrado))
        );
        assert!(secuencias[1..].iter().any(|s| s != &secuencias[0]));
    }

    #[test]
    fn acampar_antes_de_preparar_musica_espera_sin_notas_y_arranca_la_agenda_al_estar_lista() {
        use crate::musica_campamento::{AgendaMusica, ProgresoMusica};
        let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let contenido = cargar_contenido(&raiz.join("content/base")).unwrap();
        let partida =
            Partida::nueva(&contenido, ConfiguracionPartida { semilla: Some(0) }).unwrap();
        let mut i = Interfaz::nueva(partida).unwrap();
        i.manejar_tecla(KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE));
        let estado = i.partida.vista();
        for segundos in [0, 1, 5, 10] {
            i.actualizar_musica(Duration::from_secs(segundos), None, true, None);
            assert_eq!(i.solicitud_musica(), 0);
            assert!(i.musica.notas().is_none());
            assert!(i.ambiente_sonoro().fogata);
        }
        let agenda = Some(AgendaMusica {
            inicial: (1, 1),
            pausa: (20, 180),
        });
        i.actualizar_musica(Duration::from_secs(10), None, true, agenda);
        assert_eq!(i.solicitud_musica(), 0);
        i.actualizar_musica(Duration::from_secs(11), None, true, agenda);
        let evento = i.solicitud_musica();
        assert_ne!(evento, 0);
        assert!(i.musica.notas().is_none());
        i.actualizar_musica(
            Duration::from_millis(11100),
            Some(ProgresoMusica {
                evento,
                transcurrido: Duration::from_millis(100),
                finalizada: false,
            }),
            true,
            agenda,
        );
        assert!(i.musica.notas().is_some());
        assert_eq!(i.partida.vista(), estado);
    }

    #[test]
    fn confirmacion_congela_y_reanuda_la_animacion() {
        let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let contenido = cargar_contenido(&raiz.join("content/base")).expect("contenido válido");
        let partida = Partida::nueva(&contenido, ConfiguracionPartida { semilla: Some(0) })
            .expect("partida válida");
        let mut interfaz = Interfaz::nueva(partida).expect("interfaz válida");
        interfaz.avanzar_animacion(PASO_ANIMACION * 1);
        assert_eq!(interfaz.reloj.paso_250_ms(), 1);
        interfaz.manejar_tecla(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE));
        interfaz.avanzar_animacion(PASO_ANIMACION * 3);
        assert_eq!(interfaz.reloj.paso_250_ms(), 1);
        interfaz.manejar_tecla(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
        interfaz.avanzar_animacion(PASO_ANIMACION * 1);
        assert_eq!(interfaz.reloj.paso_250_ms(), 2);
    }

    #[test]
    fn detalle_largo_se_pagina_y_enter_no_confirma_la_vineta() {
        let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let contenido = cargar_contenido(&raiz.join("content/base")).expect("contenido válido");
        let partida = Partida::nueva(&contenido, ConfiguracionPartida { semilla: Some(0) })
            .expect("partida válida");
        let mut interfaz = Interfaz::nueva(partida).expect("interfaz válida");
        interfaz.manejar_tecla(KeyEvent::new(KeyCode::Char('v'), KeyModifiers::NONE));
        interfaz.manejar_tecla(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        // La primera vista puede ser una decisión de ruta o carga. Avanzamos
        // por la fachada hasta una escena automática, sin suponer su número.
        while let VistaSesion::EsperandoDecision(decision) = interfaz.vista.clone() {
            interfaz.enviar(IntencionFrontend::ResponderDecision {
                decision: decision.id,
                opcion: decision.opciones[0].id,
            });
        }
        let id = match &mut interfaz.vista {
            VistaSesion::PresentandoAccion(fragmento) => {
                fragmento.texto = "El grupo considera el propósito del viaje. ".repeat(20);
                fragmento.detalle = vec!["factor visible y consecuencia comprobada ".repeat(20)];
                fragmento.id
            }
            _ => panic!("se esperaba una viñeta"),
        };
        interfaz.manejar_tecla(KeyEvent::new(KeyCode::Char('d'), KeyModifiers::NONE));
        assert!(interfaz.mostrar_detalle);
        assert!(interfaz.paginas_vigentes() > 1);
        interfaz.manejar_tecla(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert_eq!(interfaz.pagina, 1);
        assert!(matches!(
            &interfaz.vista,
            VistaSesion::PresentandoAccion(fragmento) if fragmento.id == id
        ));
        interfaz.pagina = interfaz.paginas_vigentes() - 1;
        interfaz.manejar_tecla(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert!(matches!(
            &interfaz.vista,
            VistaSesion::PresentandoAccion(fragmento) if fragmento.id == id
        ));
    }

    #[test]
    fn decisiones_conservan_detalle_comun_paginan_y_restauran_su_opcion() {
        let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let contenido = cargar_contenido(&raiz.join("content/base")).unwrap();
        let recursos = RecursosVisuales::cargar(&raiz.join("assets/terminal")).unwrap();
        let partida =
            Partida::nueva(&contenido, ConfiguracionPartida { semilla: Some(0) }).unwrap();
        let mut i = Interfaz::nueva(partida).unwrap();
        let destino = i
            .ultima_vista_mundo
            .lugares
            .iter()
            .find(|l| l.nombre == "Paso Escarpado")
            .unwrap()
            .id;
        i.enviar(IntencionFrontend::ComenzarViaje { destino });
        // Esta prueba aísla la paginación de las decisiones ordinarias.
        let VistaSesion::EsperandoDecision(d) = &mut i.vista else {
            panic!("se esperaba decisión");
        };
        d.presentacion = desert_tiger_app::PresentacionDecision::Vineta;
        for o in &mut d.opciones {
            o.detalle = None;
        }
        assert!(
            !d.detalle.is_empty(),
            "la aplicación conserva el detalle común"
        );
        assert!(d.opciones.iter().all(|o| o.detalle.is_none()));
        i.manejar_tecla(KeyEvent::new(KeyCode::Char('d'), KeyModifiers::NONE));
        assert!(i.mostrar_detalle, "D funciona aun sin detalles de opciones");
        i.manejar_tecla(KeyEvent::new(KeyCode::Char('d'), KeyModifiers::NONE));
        let VistaSesion::EsperandoDecision(d) = &mut i.vista else {
            panic!();
        };
        d.texto = (0..16)
            .map(|n| format!("relato_{n:02}"))
            .collect::<Vec<_>>()
            .join("\n");
        d.detalle = vec![
            (0..24)
                .map(|n| format!("factor_{n:02}"))
                .collect::<Vec<_>>()
                .join("\n"),
        ];
        d.opciones[0].detalle = Some("Detalle exclusivo de la primera alternativa".into());
        d.opciones[1].detalle = Some("Detalle exclusivo de la segunda alternativa".into());
        let atajo = atajos_decision(d)[1].0;
        let paginas_relato = paginar_texto(&d.texto).len();
        let vista = i.vista.clone();
        let sesion = i.partida.vista();
        // Antes de completar el relato, las teclas de opciones no actúan.
        i.manejar_tecla(KeyEvent::new(KeyCode::Char(atajo), KeyModifiers::NONE));
        assert_eq!(i.vista, vista);
        let mut leido = String::new();
        for pagina in 0..paginas_relato {
            i.pagina = pagina;
            let cuadro = cuadro_campamento(&i, &recursos, 80, 24);
            leido.extend(cuadro.content.iter().flat_map(|c| c.symbol().chars()));
        }
        assert!(
            leido.contains("relato_15"),
            "arte y texto caben en la ventana"
        );
        // Seleccionamos la segunda página de opciones sin responderla.
        i.pagina = paginas_relato;
        let pagina_opcion = i.pagina;
        i.manejar_tecla(KeyEvent::new(KeyCode::Char('d'), KeyModifiers::NONE));
        assert_eq!(i.pagina, 0);
        assert!(!i.texto_acciones().contains("segunda alternativa"));
        leido.clear();
        for pagina in 0..i.paginas_vigentes() {
            i.pagina = pagina;
            for (ancho, alto) in [(80, 24), (110, 35)] {
                let cuadro = cuadro_campamento(&i, &recursos, ancho, alto);
                leido.extend(cuadro.content.iter().flat_map(|c| c.symbol().chars()));
            }
            i.manejar_tecla(KeyEvent::new(KeyCode::Char(atajo), KeyModifiers::NONE));
            assert_eq!(i.vista, vista);
            assert_eq!(i.partida.vista(), sesion);
        }
        for n in 0..24 {
            assert!(leido.contains(&format!("factor_{n:02}")));
        }
        assert!(leido.contains("Detalle exclusivo de la segunda alternativa"));
        assert!(!leido.contains("Detalle exclusivo de la primera alternativa"));
        assert!(
            !leido.contains("relato_00"),
            "el desglose no duplica el relato"
        );
        let ultima = i.pagina;
        i.manejar_tecla(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert_eq!(i.pagina, ultima);
        assert_eq!(i.partida.vista(), sesion);
        i.manejar_tecla(KeyEvent::new(KeyCode::Char('d'), KeyModifiers::NONE));
        assert_eq!(i.pagina, pagina_opcion);
        assert!(!i.mostrar_detalle);
        i.manejar_tecla(KeyEvent::new(KeyCode::Char(atajo), KeyModifiers::NONE));
        assert_ne!(
            i.partida.vista(),
            sesion,
            "el atajo recupera la opción correcta"
        );
    }

    #[test]
    fn paginacion_de_texto_no_descarta_contenido() {
        let texto = (0..30)
            .map(|indice| format!("línea causal {indice}: intención, esfuerzo y consecuencia"))
            .collect::<Vec<_>>()
            .join("\n");
        let paginas = paginar_texto(&texto);
        assert!(paginas.len() > 3);
        for indice in 0..30 {
            assert!(
                paginas
                    .iter()
                    .any(|pagina| pagina.contains(&format!("línea causal {indice}:")))
            );
        }
    }

    #[test]
    fn viaje_completo_renderiza_cada_paso_y_redimensiona_sin_avanzar() {
        let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let contenido = cargar_contenido(&raiz.join("content/base")).unwrap();
        let recursos = RecursosVisuales::cargar(&raiz.join("assets/terminal")).unwrap();
        let partida =
            Partida::nueva(&contenido, ConfiguracionPartida { semilla: Some(7) }).unwrap();
        let mut interfaz = Interfaz::nueva(partida).unwrap();
        let destino = interfaz
            .ultima_vista_mundo
            .lugares
            .iter()
            .find(|l| l.nombre == "Aguas de Tamrut")
            .unwrap()
            .id;
        interfaz.enviar(IntencionFrontend::ComenzarViaje { destino });
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        let mut pasos = 0;
        loop {
            terminal
                .draw(|frame| interfaz.dibujar(frame, &recursos))
                .unwrap();
            pasos += 1;
            assert!(pasos < 500);
            match interfaz.vista.clone() {
                VistaSesion::PresentandoAccion(r) => {
                    let anterior = interfaz.vista.clone();
                    terminal.backend_mut().resize(79, 24);
                    terminal.resize(Rect::new(0, 0, 79, 24)).unwrap();
                    terminal
                        .draw(|frame| interfaz.dibujar(frame, &recursos))
                        .unwrap();
                    assert_eq!(interfaz.vista, anterior);
                    terminal.backend_mut().resize(80, 24);
                    terminal.resize(Rect::new(0, 0, 80, 24)).unwrap();
                    interfaz.enviar(IntencionFrontend::ContinuarPresentacion { fragmento: r.id });
                }
                VistaSesion::EsperandoDecision(d) => {
                    interfaz.enviar(IntencionFrontend::ResponderDecision {
                        decision: d.id,
                        opcion: d.opciones[0].id,
                    })
                }
                VistaSesion::Disponible(_) => break,
                VistaSesion::PresentandoEvento(_) | VistaSesion::EsperandoDecisionEvento(_) => {
                    panic!("evento inesperado sin catálogo")
                }
                VistaSesion::ProcesandoCierre { token } => {
                    interfaz.enviar(IntencionFrontend::ContinuarCierre { token })
                }
                VistaSesion::EsperandoOrdenes(_) => panic!("espera inesperada"),
                VistaSesion::Acampando(_) | VistaSesion::Encuentro(_) => {
                    panic!("vista inesperada durante Viajar")
                }
                VistaSesion::ResultadosCombates(_)
                | VistaSesion::Fin(_)
                | VistaSesion::Preparacion(_) => {
                    panic!("resultados inesperados")
                }
                VistaSesion::Fatal(f) => panic!("{}", f.mensaje),
            }
        }
        assert!(pasos > 4);
    }

    #[test]
    fn lista_destinos_ordena_nombres_y_solo_confirma_al_pulsar_enter() {
        use desert_tiger_app::CoordenadaMapa;
        let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let contenido = cargar_contenido(&raiz.join("content/base")).unwrap();
        let partida =
            Partida::nueva(&contenido, ConfiguracionPartida { semilla: Some(0) }).unwrap();
        let mut i = Interfaz::nueva(partida).unwrap();
        let mut mundo = i.ultima_vista_mundo.clone();
        let destinos = destinos_viaje(&mundo).unwrap()[..3].to_vec();
        for ((id, nombre), (x, y)) in destinos
            .iter()
            .copied()
            .zip(["Zoco", "Abadía", "Monte"])
            .zip([(50, 50), (55, 50), (55, 55)])
        {
            let lugar = mundo.lugares.iter_mut().find(|l| l.id == id).unwrap();
            lugar.nombre = format!("Nombre completo de {nombre}");
            lugar.nombre_abreviado = nombre.into();
            lugar.coordenada_central = CoordenadaMapa { x, y };
        }
        mundo
            .lugares
            .iter_mut()
            .find(|l| l.id == mundo.lugar_jugador)
            .unwrap()
            .coordenada_central = CoordenadaMapa { x: 49, y: 50 };
        mundo.acciones = vec![AccionDisponible::Viajar {
            destinos: destinos.clone(),
        }];
        i.ultima_vista_mundo = mundo.clone();
        i.vista = VistaSesion::Disponible(mundo);
        let antes = i.partida.vista();
        let tecla = |code| KeyEvent::new(code, KeyModifiers::NONE);
        i.manejar_tecla(tecla(KeyCode::Char('v')));
        let ordenados = vec![destinos[1], destinos[2], destinos[0]];
        assert!(
            matches!(&i.modo, ModoLocal::Seleccion { destinos, foco: 2 } if destinos == &ordenados)
        );
        assert!(i.texto_acciones().contains("↑/↓"));
        for (direccion, esperado) in [
            (KeyCode::Down, 2),
            (KeyCode::Up, 1),
            (KeyCode::Up, 0),
            (KeyCode::Up, 0),
            (KeyCode::Down, 1),
        ] {
            i.manejar_tecla(tecla(direccion));
            assert!(matches!(i.modo, ModoLocal::Seleccion { foco, .. } if foco == esperado));
            assert_eq!(i.partida.vista(), antes);
            assert_eq!(
                i.objetivo_camara(&i.ultima_vista_mundo),
                i.ultima_vista_mundo
                    .lugares
                    .iter()
                    .find(|l| l.id == ordenados[esperado])
                    .unwrap()
                    .coordenada_central
            );
        }
        i.manejar_tecla(tecla(KeyCode::Esc));
        assert!(matches!(i.modo, ModoLocal::Normal));
        assert_eq!(i.partida.vista(), antes);
        i.manejar_tecla(tecla(KeyCode::Char('v')));
        i.manejar_tecla(tecla(KeyCode::Up));
        i.manejar_tecla(tecla(KeyCode::Enter));
        let progreso = match &i.vista {
            VistaSesion::PresentandoAccion(v) => &v.progreso,
            VistaSesion::EsperandoDecision(v) => &v.progreso,
            otra => panic!("vista inesperada: {otra:?}"),
        };
        assert_eq!(progreso.destino_final, destinos[2]);
    }

    #[test]
    fn lista_lateral_desplaza_el_foco_y_conserva_mapa_y_barras_al_redimensionar() {
        let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let contenido = cargar_contenido(&raiz.join("content/base")).unwrap();
        let recursos = RecursosVisuales::cargar(&raiz.join("assets/terminal")).unwrap();
        let partida =
            Partida::nueva(&contenido, ConfiguracionPartida { semilla: Some(0) }).unwrap();
        let mut i = Interfaz::nueva(partida).unwrap();
        // Esta prueba de desplazamiento usa una lista larga controlada, independiente
        // del conocimiento del grupo en el contenido oficial.
        let destinos: Vec<_> = i
            .ultima_vista_mundo
            .lugares
            .iter()
            .filter(|l| !l.es_region())
            .map(|l| l.id)
            .collect();
        assert!(destinos.len() > 20);
        for (n, id) in destinos.iter().enumerate() {
            let lugar = i
                .ultima_vista_mundo
                .lugares
                .iter_mut()
                .find(|l| l.id == *id)
                .unwrap();
            lugar.nombre = format!("Nombre completo del destino {n:02}");
            lugar.nombre_abreviado = format!("Destino {n:02}");
        }
        i.modo = ModoLocal::Seleccion {
            destinos: destinos.clone(),
            foco: 0,
        };
        let antes = i.partida.vista();
        for foco in 0..destinos.len() {
            for (ancho, alto) in [(80, 24), (120, 35)] {
                let cuadro = cuadro_campamento(&i, &recursos, ancho, alto);
                let fila = |y| {
                    (0..ancho)
                        .map(|x| cuadro[(x, y)].symbol())
                        .collect::<String>()
                };
                let inicio_lista = ancho - 18;
                let lista = (0..alto - 2)
                    .map(|y| {
                        (inicio_lista..ancho)
                            .map(|x| cuadro[(x, y)].symbol())
                            .collect::<String>()
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                assert!(lista.contains(&format!("> Destino {foco:02}")), "{lista}");
                assert!(!lista.contains("Nombre completo"));
                assert!(lista.contains(&format!("{}/{}", foco + 1, destinos.len())));
                assert!(fila(alto - 1).contains("[↑/↓] Destino"));
                assert!(fila(alto - 2).contains(&format!("Nombre completo del destino {foco:02}")));
                assert!(
                    (0..alto - 2)
                        .any(|y| (0..inicio_lista).any(|x| cuadro[(x, y)].symbol() != " "))
                );
            }
            assert_eq!(i.partida.vista(), antes);
            i.manejar_tecla(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
        }
        assert!(matches!(i.modo, ModoLocal::Seleccion { foco, .. } if foco == destinos.len() - 1));
    }

    #[test]
    fn mosaico_conserva_la_celda_global_al_mover_la_camara() {
        let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let contenido = cargar_contenido(&raiz.join("content/base")).expect("contenido válido");
        let partida = Partida::nueva(&contenido, ConfiguracionPartida { semilla: Some(0) })
            .expect("partida válida");
        let mut interfaz = Interfaz::nueva(partida).expect("interfaz válida");
        let recursos =
            RecursosVisuales::cargar(&raiz.join("assets/terminal")).expect("recursos válidos");
        let bosque = desert_tiger_app::ClaveTipoTile::nueva("bosque".to_owned()).unwrap();
        let recursos = recursos.con_fotogramas_prueba(bosque.clone(), &["ab\ncd", "wx\nyz"]);
        let mut mundo = interfaz.ultima_vista_mundo.clone();
        mundo.mapa.ancho = 120;
        mundo.mapa.alto = 60;
        mundo.mapa.celdas = vec![bosque.clone(); 120 * 60];
        mundo.mapa.visibilidad = vec![VisibilidadTile::Visible; 120 * 60];
        mundo.mapa.tipos_declarados = vec![bosque.clone()];
        for lugar in &mut mundo.lugares {
            lugar.coordenadas_rotulo.clear();
        }
        mundo.lugares[0].coordenada_central = desert_tiger_app::CoordenadaMapa { x: 50, y: 30 };
        mundo.lugares[1].coordenada_central = desert_tiger_app::CoordenadaMapa { x: 51, y: 31 };
        let destinos = vec![mundo.lugares[0].id, mundo.lugares[1].id];
        mundo.lugar_jugador = destinos[0];
        let area = Rect::new(0, 0, 80, 22);
        let esperado = recursos.tile(&bosque, 40, 21, 0);
        // Estas fases del mosaico distinguen coordenadas de mapa y de pantalla.
        assert_ne!(esperado.glifo, recursos.tile(&bosque, 30, 2, 0).glifo);
        assert_ne!(esperado.glifo, recursos.tile(&bosque, 29, 1, 0).glifo);
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        interfaz.modo = ModoLocal::Seleccion {
            destinos: destinos.clone(),
            foco: 0,
        };
        terminal
            .draw(|frame| interfaz.dibujar_mundo(frame, area, &mundo, &recursos))
            .unwrap();
        // La celda global (40, 21) queda en una fila libre de retratos.
        let primera = terminal.backend().buffer()[(30, 2)].clone();
        assert_eq!(primera.symbol(), esperado.glifo.to_string());
        assert_eq!(primera.fg, esperado.estilo.fg.unwrap_or(Color::Reset));
        assert_eq!(primera.bg, esperado.estilo.bg.unwrap_or(Color::Reset));
        assert_eq!(primera.modifier, esperado.estilo.add_modifier);

        interfaz.modo = ModoLocal::Seleccion { destinos, foco: 1 };
        terminal
            .draw(|frame| interfaz.dibujar_mundo(frame, area, &mundo, &recursos))
            .unwrap();
        let segunda = &terminal.backend().buffer()[(29, 1)];
        assert_eq!(
            &primera, segunda,
            "mover la cámara en ambos ejes debe conservar el glifo y estilo de la celda global"
        );
        let vista_antes = interfaz.partida.vista();
        interfaz.avanzar_animacion(PASO_ANIMACION * 2);
        terminal
            .draw(|frame| interfaz.dibujar_mundo(frame, area, &mundo, &recursos))
            .unwrap();
        let animada = &terminal.backend().buffer()[(29, 1)];
        assert_eq!(animada.symbol(), "y");
        assert_eq!(animada.fg, primera.fg);
        assert_eq!(animada.bg, primera.bg);
        assert_eq!(interfaz.partida.vista(), vista_antes);
    }

    #[test]
    fn niebla_oculta_y_recuerdo_gris_no_anima_ni_revela_por_camara() {
        let (mut i, recursos, _) = preparar_inspector();
        let agua = desert_tiger_app::ClaveTipoTile::nueva("agua".into()).unwrap();
        let recursos = recursos.con_fotogramas_prueba(agua.clone(), &["x", "y"]);
        let mut mundo = i.ultima_vista_mundo.clone();
        mundo.mapa.ancho = 80;
        mundo.mapa.alto = 22;
        mundo.mapa.celdas = vec![agua; 80 * 22];
        mundo.mapa.visibilidad = vec![VisibilidadTile::Desconocido; 80 * 22];
        for l in &mut mundo.lugares {
            l.coordenadas_rotulo.clear();
            l.simbolo = None;
            l.arte = None;
        }
        mundo.lugares[0].coordenada_central = desert_tiger_app::CoordenadaMapa { x: 40, y: 11 };
        mundo.lugares[0].nombre = "ABC".into();
        mundo.lugares[0].coordenadas_rotulo = (3..6)
            .map(|x| desert_tiger_app::CoordenadaMapa { x, y: 3 })
            .collect();
        mundo.lugares[1].coordenada_central = desert_tiger_app::CoordenadaMapa { x: 6, y: 3 };
        mundo.lugares[1].simbolo = Some('S');
        for y in [2, 3] {
            mundo.mapa.visibilidad[y * 80 + 3] = VisibilidadTile::Visible;
            mundo.mapa.visibilidad[y * 80 + 4] = VisibilidadTile::Recordado;
        }
        mundo.mapa.visibilidad[3 * 80 + 6] = VisibilidadTile::Recordado;
        mundo.mapa.visibilidad[11 * 80 + 40] = VisibilidadTile::Visible;
        i.ultima_vista_mundo = mundo.clone();
        i.vista = VistaSesion::Disponible(mundo);
        let render = |i: &Interfaz| {
            let mut t = Terminal::new(TestBackend::new(80, 24)).unwrap();
            t.draw(|f| i.dibujar(f, &recursos)).unwrap();
            t.backend().buffer().clone()
        };
        let a = render(&i);
        i.avanzar_animacion(PASO_ANIMACION * 2);
        let b = render(&i);
        assert_ne!(a[(3, 2)].symbol(), b[(3, 2)].symbol());
        assert_eq!(a[(4, 2)], b[(4, 2)]);
        assert_eq!(a[(4, 2)].fg, Color::DarkGray);
        assert_eq!(
            a[(4, 2)].bg,
            recursos.paleta.fondo_pantalla(recursos.ui.pantalla.bg)
        );
        assert!(a[(4, 2)].modifier.is_empty());
        assert_eq!(a[(5, 2)].symbol(), " ");
        assert_eq!(a[(3, 3)].symbol(), "A");
        assert_eq!(a[(4, 3)].symbol(), "B");
        assert_eq!(a[(4, 3)].fg, Color::DarkGray);
        assert_eq!(a[(5, 3)].symbol(), " ");
        assert_eq!(a[(6, 3)].symbol(), "S");
        assert_eq!(a[(6, 3)].fg, Color::DarkGray);
        let antes = i.partida.mundo_visible().mapa;
        i.manejar_tecla(KeyEvent::new(KeyCode::Char('v'), KeyModifiers::NONE));
        i.manejar_tecla(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
        let mut grande = Terminal::new(TestBackend::new(120, 40)).unwrap();
        grande.draw(|f| i.dibujar(f, &recursos)).unwrap();
        assert_eq!(i.partida.mundo_visible().mapa, antes);
    }

    #[test]
    fn destino_en_foco_muestra_rotulo_sin_descubrir_el_terreno() {
        let (mut i, recursos, mut terminal) = preparar_inspector();
        let antes = i.partida.mundo_visible().mapa;
        for l in &mut i.ultima_vista_mundo.lugares {
            l.coordenadas_rotulo.clear();
            l.simbolo = None;
            l.arte = None;
        }
        let destinos = vec![
            i.ultima_vista_mundo.lugares[1].id,
            i.ultima_vista_mundo.lugares[2].id,
        ];
        for (indice, x) in [(1, 80), (2, 100)] {
            let lugar = &mut i.ultima_vista_mundo.lugares[indice];
            lugar.nombre = "Destino remoto".into();
            lugar.coordenada_central = desert_tiger_app::CoordenadaMapa { x, y: 25 };
            lugar.coordenadas_rotulo = (0..14)
                .map(|n| desert_tiger_app::CoordenadaMapa {
                    x: x - 7 + n,
                    y: 10,
                })
                .collect();
        }
        // Otro lugar con el mismo rótulo no debe tapar el resaltado del foco.
        i.ultima_vista_mundo.lugares[3].nombre = "Destino remoto".into();
        i.ultima_vista_mundo.lugares[3].coordenadas_rotulo =
            i.ultima_vista_mundo.lugares[1].coordenadas_rotulo.clone();
        for estado in [VisibilidadTile::Desconocido, VisibilidadTile::Recordado] {
            i.ultima_vista_mundo.mapa.visibilidad.fill(estado);
            i.modo = ModoLocal::Seleccion {
                destinos: destinos.clone(),
                foco: 0,
            };
            terminal.draw(|f| i.dibujar(f, &recursos)).unwrap();
            let g = i.geometria_mapa.get().unwrap();
            for (c, pos) in i.ultima_vista_mundo.lugares[1]
                .nombre
                .chars()
                .zip(&i.ultima_vista_mundo.lugares[1].coordenadas_rotulo)
            {
                let posicion = g.a_pantalla(*pos).unwrap();
                let celda = &terminal.backend().buffer()[posicion];
                assert_eq!(celda.symbol(), c.to_string());
                assert_eq!(celda.fg, recursos.ui.foco.fg.unwrap());
            }
        }
        i.ultima_vista_mundo
            .mapa
            .visibilidad
            .fill(VisibilidadTile::Desconocido);
        i.modo = ModoLocal::Seleccion { destinos, foco: 1 };
        terminal.draw(|f| i.dibujar(f, &recursos)).unwrap();
        let g = i.geometria_mapa.get().unwrap();
        for pos in &i.ultima_vista_mundo.lugares[1].coordenadas_rotulo {
            if let Some(pos) = g.a_pantalla(*pos) {
                assert_eq!(terminal.backend().buffer()[pos].symbol(), " ");
            }
        }
        assert!(
            i.ultima_vista_mundo
                .mapa
                .visibilidad
                .iter()
                .all(|v| *v == VisibilidadTile::Desconocido)
        );
        assert_eq!(i.partida.mundo_visible().mapa, antes);
    }

    #[test]
    fn jugador_a_la_derecha_conserva_transparencia_colores_y_parpadeo() {
        assert_eq!(color_retrato(ColorRetrato::Negro), Color::Black);
        assert_eq!(
            color_retrato(ColorRetrato::GrisMuyOscuro),
            Color::Rgb(32, 32, 32)
        );

        let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let contenido = cargar_contenido(&raiz.join("content/base")).expect("contenido valido");
        let partida = Partida::nueva(&contenido, ConfiguracionPartida { semilla: Some(0) })
            .expect("partida valida");
        let mut interfaz = Interfaz::nueva(partida).expect("interfaz valida");
        let recursos =
            RecursosVisuales::cargar(&raiz.join("assets/terminal")).expect("recursos validos");
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).expect("backend valido");
        let actor = &interfaz.ultima_vista_mundo.jugador;
        let periodo =
            usize::try_from(actor.retrato.parpadeo().unwrap().intervalo_ms() / 250).unwrap();
        let abierto = (0..periodo).find(|&p| !parpadeando(actor, p)).unwrap();
        let cerrado = (0..periodo).find(|&p| parpadeando(actor, p)).unwrap();
        interfaz.reloj = RelojVisual::default();
        interfaz.reloj.avanzar(PASO_ANIMACION * cerrado as u32);
        terminal
            .draw(|frame| interfaz.dibujar(frame, &recursos))
            .expect("primer fotograma valido");
        let cerrado_buffer = terminal.backend().buffer().clone();
        interfaz.reloj = RelojVisual::default();
        interfaz.reloj.avanzar(PASO_ANIMACION * abierto as u32);
        terminal
            .draw(|frame| interfaz.dibujar(frame, &recursos))
            .expect("segundo fotograma valido");
        let abierto_buffer = terminal.backend().buffer();
        // El ojo del príncipe identifica su posición sin fijar cuántos compañeros
        // eligió el diseñador ni reproducir el algoritmo de solapamiento.
        let ojo_x = (1..80_u16)
            .find(|&x| {
                let ojo = &abierto_buffer[(x, 15)];
                // El contorno de la nariz es contenido artístico editable.
                ojo.symbol() == "o" && ojo.fg == Color::Cyan
            })
            .expect("el ojo del príncipe es visible");
        let mundo = &interfaz.ultima_vista_mundo;
        if !mundo.companeros.is_empty() {
            assert!(
                ojo_x > 14,
                "el jugador debe aparecer después de sus compañeros"
            );
        }
        let inicio_jugador = ojo_x - 14;
        let area_mundo = Rect::new(0, 0, 80, 22);
        let objetivo = interfaz.objetivo_camara(mundo);
        let (origen_x, margen_x) =
            origen_eje(mundo.mapa.ancho, usize::from(area_mundo.width), objetivo.x);
        let (origen_y, margen_y) =
            origen_eje(mundo.mapa.alto, usize::from(area_mundo.height), objetivo.y);

        let mapa_x = usize::from(ojo_x).checked_sub(margen_x).unwrap() + origen_x;
        let mapa_y = 15usize.checked_sub(margen_y).unwrap() + origen_y;
        let fondo_mapa = recursos
            .tile(
                &mundo.mapa.celdas[mapa_y * mundo.mapa.ancho + mapa_x],
                mapa_x,
                mapa_y,
                interfaz.reloj.paso_250_ms(),
            )
            .estilo
            .bg
            .or(recursos.ui.pantalla.bg)
            .unwrap_or(Color::Reset);

        let cerrado = &cerrado_buffer[(ojo_x, 15)];
        assert_eq!(cerrado.symbol(), "▀");
        assert_eq!(cerrado.fg, Color::LightMagenta);
        // Base y parpadeo heredan el lienzo, como el retrato del sirviente.
        assert_eq!(cerrado.bg, fondo_mapa);
        let transparente = terminal.backend().buffer()[(inicio_jugador, 8)].symbol();
        let mapa_transparente_x = usize::from(inicio_jugador)
            .checked_sub(margen_x)
            .and_then(|x| x.checked_add(origen_x))
            .expect("la celda transparente se proyecta dentro del mapa");
        let mapa_transparente_y = 8usize
            .checked_sub(margen_y)
            .and_then(|y| y.checked_add(origen_y))
            .expect("la celda transparente se proyecta dentro del mapa");
        let clave_transparente =
            &mundo.mapa.celdas[mapa_transparente_y * mundo.mapa.ancho + mapa_transparente_x];
        assert_eq!(
            transparente,
            recursos
                .tile(
                    clave_transparente,
                    mapa_transparente_x,
                    mapa_transparente_y,
                    interfaz.reloj.paso_250_ms(),
                )
                .glifo
                .to_string(),
            "una celda transparente debe conservar el glifo vigente del mapa"
        );

        let abierto = &abierto_buffer[(ojo_x, 15)];
        assert_eq!(abierto.symbol(), "o");
        assert_eq!(abierto.fg, Color::Cyan);
        assert_eq!(abierto.bg, fondo_mapa);
    }

    fn cuadro_campamento(
        interfaz: &Interfaz,
        recursos: &RecursosVisuales,
        ancho: u16,
        alto: u16,
    ) -> ratatui::buffer::Buffer {
        let mut t = Terminal::new(TestBackend::new(ancho, alto)).unwrap();
        t.draw(|f| interfaz.dibujar(f, recursos)).unwrap();
        t.backend().buffer().clone()
    }

    #[test]
    fn fogata_cambia_solo_el_arte_y_conserva_pausa_resize_y_estilos_de_la_ficha() {
        let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let contenido = cargar_contenido(&raiz.join("content/base")).unwrap();
        let mut recursos = RecursosVisuales::cargar(&raiz.join("assets/terminal")).unwrap();
        let mut i = Interfaz::nueva(
            Partida::nueva(&contenido, ConfiguracionPartida { semilla: Some(7) }).unwrap(),
        )
        .unwrap();
        let tecla = |c| KeyEvent::new(c, KeyModifiers::NONE);
        i.manejar_tecla(tecla(KeyCode::Char('a')));
        assert_eq!(i.espera_animacion(&recursos), PASO_FOGATA);
        i.avanzar_animacion(Duration::from_millis(249));
        assert_eq!(i.reloj.paso_250_ms(), 0);
        assert_eq!(i.espera_animacion(&recursos), Duration::from_millis(1));
        let antes = i.partida.vista();
        let animado = cuadro_campamento(&i, &recursos, 80, 24);
        assert_eq!(animado, cuadro_campamento(&i, &recursos, 80, 24));
        let config = recursos.efecto_fogata.take();
        assert_eq!(i.espera_animacion(&recursos), Duration::from_millis(1));
        let estatico = cuadro_campamento(&i, &recursos, 80, 24);
        let alto = i
            .ultima_vista_mundo
            .companeros
            .iter()
            .chain(std::iter::once(&i.ultima_vista_mundo.jugador))
            .map(|a| a.retrato.base().alto())
            .max()
            .unwrap();
        assert!(alto >= 10);
        let fin_ficha = 22 - alto.min(16) as u16;
        for y in (0..fin_ficha).chain(22..24) {
            for x in 0..80 {
                assert_eq!(animado[(x, y)], estatico[(x, y)]);
            }
        }
        assert_ne!(animado, estatico);
        recursos.efecto_fogata = config;
        i.manejar_tecla(tecla(KeyCode::Char('q')));
        let pausa = cuadro_campamento(&i, &recursos, 80, 24);
        i.avanzar_animacion(Duration::from_secs(30));
        assert_eq!(i.espera_animacion(&recursos), PASO_ANIMACION);
        assert_eq!(pausa, cuadro_campamento(&i, &recursos, 80, 24));
        i.manejar_tecla(tecla(KeyCode::Esc));
        assert_eq!(animado, cuadro_campamento(&i, &recursos, 80, 24));
        let _ = cuadro_campamento(&i, &recursos, 120, 40);
        assert_eq!(animado, cuadro_campamento(&i, &recursos, 80, 24));
        let _ = cuadro_campamento(&i, &recursos, 79, 23);
        assert_eq!(animado, cuadro_campamento(&i, &recursos, 80, 24));
        i.avanzar_animacion(Duration::from_millis(1));
        assert_eq!(i.reloj.paso_250_ms(), 1);
        assert_eq!(i.reloj.instante_ms(), 250);
        i.avanzar_animacion(Duration::from_millis(500));
        assert_ne!(animado, cuadro_campamento(&i, &recursos, 80, 24));
        assert_eq!(i.partida.vista(), antes);
    }

    #[test]
    fn animar_campamento_no_cambia_el_cierre_ni_el_azar_del_viaje_siguiente() {
        let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let contenido = cargar_contenido(&raiz.join("content/base")).unwrap();
        let recursos = RecursosVisuales::cargar(&raiz.join("assets/terminal")).unwrap();
        let recorrer = |animar: bool| {
            let mut i = Interfaz::nueva(
                Partida::nueva(&contenido, ConfiguracionPartida { semilla: Some(7) }).unwrap(),
            )
            .unwrap();
            let tecla = |c| KeyEvent::new(c, KeyModifiers::NONE);
            assert_eq!(i.espera_animacion(&recursos), PASO_ANIMACION);
            i.manejar_tecla(tecla(KeyCode::Char('a')));
            let inicial = i.partida.vista();
            if animar {
                for _ in 0..30 {
                    i.avanzar_animacion(Duration::from_millis(53));
                    let _ = cuadro_campamento(&i, &recursos, 80, 24);
                }
            }
            assert_eq!(i.partida.vista(), inicial);
            i.manejar_tecla(tecla(KeyCode::Esc));
            i.manejar_tecla(tecla(KeyCode::Enter));
            assert!(matches!(i.vista, VistaSesion::Disponible(_)));
            let mut vistas = vec![i.vista.clone()];
            let destino = i
                .ultima_vista_mundo
                .acciones
                .iter()
                .find_map(|a| match a {
                    AccionDisponible::Viajar { destinos } => destinos.first().copied(),
                    AccionDisponible::Acampar
                    | AccionDisponible::Atacar { .. }
                    | AccionDisponible::Rescatar { .. }
                    | AccionDisponible::Recuperar { .. } => None,
                })
                .unwrap();
            i.enviar(IntencionFrontend::ComenzarViaje { destino });
            for _ in 0..500 {
                vistas.push(i.vista.clone());
                match i.vista.clone() {
                    VistaSesion::PresentandoAccion(f) => {
                        i.enviar(IntencionFrontend::ContinuarPresentacion { fragmento: f.id })
                    }
                    VistaSesion::EsperandoDecision(d) => {
                        i.enviar(IntencionFrontend::ResponderDecision {
                            decision: d.id,
                            opcion: d.opciones[0].id,
                        })
                    }
                    VistaSesion::Disponible(_) => return vistas,
                    otra => panic!("vista inesperada: {otra:?}"),
                }
            }
            panic!("el viaje no terminó");
        };
        assert_eq!(recorrer(false), recorrer(true));
    }
    #[test]
    fn paleta_consultada_solo_afecta_luz_y_modo_fijo_cubre_la_pantalla_completa() {
        use crate::colores::PaletaColores;
        let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let contenido = cargar_contenido(&raiz.join("content/base")).unwrap();
        let mut recursos = RecursosVisuales::cargar(&raiz.join("assets/terminal")).unwrap();
        let mut i = Interfaz::nueva(
            Partida::nueva(&contenido, ConfiguracionPartida { semilla: Some(7) }).unwrap(),
        )
        .unwrap();
        let normal = cuadro_campamento(&i, &recursos, 80, 24);
        recursos.paleta.registrar(13, [187, 136, 170]);
        assert_eq!(normal, cuadro_campamento(&i, &recursos, 80, 24));
        i.manejar_tecla(KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE));
        let parcial = cuadro_campamento(&i, &recursos, 80, 24);
        recursos.paleta = PaletaColores::default();
        let desconocida = cuadro_campamento(&i, &recursos, 80, 24);
        assert!(
            parcial
                .content
                .iter()
                .zip(&desconocida.content)
                .any(|(a, b)| a.fg != b.fg || a.bg != b.bg)
        );
        for (a, b) in parcial.content.iter().zip(&desconocida.content) {
            assert_eq!(a.symbol(), b.symbol());
            if b.fg == Color::Blue {
                assert_eq!(a.fg, Color::Blue);
            }
            if b.bg == Color::Blue {
                assert_eq!(a.bg, Color::Blue);
            }
        }
        recursos.paleta.registrar(13, [187, 136, 170]);
        recursos.paleta.registrar(4, [80, 90, 140]);
        assert_ne!(parcial, cuadro_campamento(&i, &recursos, 80, 24));
        recursos.paleta = PaletaColores::fija();
        for (ancho, alto) in [(80, 24), (79, 23)] {
            for celda in &cuadro_campamento(&i, &recursos, ancho, alto).content {
                assert!(matches!(celda.fg, Color::Rgb(..)));
                assert!(matches!(celda.bg, Color::Rgb(..)));
            }
        }
        i.manejar_tecla(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE));
        for celda in &cuadro_campamento(&i, &recursos, 80, 24).content {
            assert!(matches!(celda.fg, Color::Rgb(..)) && matches!(celda.bg, Color::Rgb(..)));
        }
    }
    #[test]
    fn fondo_negro_solo_cambia_el_lienzo_y_conserva_arte_y_colores() {
        let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let contenido = cargar_contenido(&raiz.join("content/base")).unwrap();
        let mut r = RecursosVisuales::cargar(&raiz.join("assets/terminal")).unwrap();
        let mut i = Interfaz::nueva(
            Partida::nueva(&contenido, ConfiguracionPartida { semilla: Some(7) }).unwrap(),
        )
        .unwrap();
        for (acampar, modal, ancho, alto) in [
            (false, false, 80, 24),
            (true, false, 80, 24),
            (true, true, 80, 24),
            (true, true, 79, 23),
        ] {
            if acampar && i.campamento.is_none() {
                i.manejar_tecla(KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE));
            }
            if modal && !i.confirmar_salida {
                i.manejar_tecla(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE));
            }
            r.paleta.forzar_fondo_negro(false);
            let nativo = cuadro_campamento(&i, &r, ancho, alto);
            r.paleta.forzar_fondo_negro(true);
            let negro = cuadro_campamento(&i, &r, ancho, alto);
            if ancho >= ANCHO_MINIMO && alto >= ALTO_MINIMO {
                assert!(nativo.content.iter().any(|c| c.bg == Color::Reset));
            }
            for (n, b) in nativo.content.iter().zip(&negro.content) {
                assert_eq!(n.symbol(), b.symbol());
                assert_eq!(n.fg, b.fg);
                assert_eq!(n.modifier, b.modifier);
                assert_eq!(
                    b.bg,
                    if n.bg == Color::Reset {
                        NEGRO_PURO
                    } else {
                        n.bg
                    }
                );
            }
        }
    }
    #[test]
    fn planificacion_considera_sin_confirmar_y_enter_adopta_el_camino() {
        let mut i = Interfaz::nueva(partida_con_retrato_y_arte_y_viajero(None, true)).unwrap();
        let destino = i
            .ultima_vista_mundo
            .lugares
            .iter()
            .find(|l| l.nombre == "Paso Escarpado")
            .unwrap()
            .id;
        i.enviar(IntencionFrontend::ComenzarViaje { destino });
        let d = i
            .decision_planificacion()
            .expect("debe ofrecer propuestas")
            .clone();
        assert!(d.opciones.iter().any(|o| o.ruta.is_some()));
        assert!(d.opciones.len() >= 3);
        assert!(i.arte_lugar_visible().is_none());
        let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let recursos = RecursosVisuales::cargar(&raiz.join("assets/terminal")).unwrap();
        let sesion = i.partida.vista();
        for (ancho, alto) in [(80, 24), (120, 40), (79, 23)] {
            let cuadro = cuadro_campamento(&i, &recursos, ancho, alto);
            assert_eq!(cuadro.area.width, ancho);
            assert_eq!(i.partida.vista(), sesion);
        }
        cuadro_campamento(&i, &recursos, 80, 24);
        let tecla = |c| KeyEvent::new(c, KeyModifiers::NONE);
        assert!(!i.planificacion.eligiendo);
        assert!(
            i.planificacion.ruta(&d).is_none(),
            "el relato no previsualiza una elección todavía"
        );
        i.manejar_tecla(tecla(KeyCode::Down));
        assert_eq!(i.planificacion.foco, 0, "leer la viñeta no elige otra ruta");
        while !i.planificacion.eligiendo {
            i.manejar_tecla(tecla(KeyCode::Enter));
            assert_eq!(
                i.partida.vista(),
                sesion,
                "asentir no confirma la decisión del motor"
            );
        }
        let cuadro = cuadro_campamento(&i, &recursos, 80, 24);
        assert_eq!(
            i.geometria_mapa.get().unwrap().area.width,
            80,
            "el mapa ya no tiene panel lateral"
        );
        assert!(
            !cuadro
                .content
                .iter()
                .map(|c| c.symbol())
                .collect::<String>()
                .contains("Caminos")
        );
        assert!(i.planificacion.ruta(&d).is_some());
        i.manejar_tecla(tecla(KeyCode::Right));
        assert_eq!(i.planificacion.foco, 1);
        assert_eq!(i.partida.vista(), sesion);
        i.manejar_tecla(tecla(KeyCode::Up));
        i.manejar_tecla(KeyEvent::new(KeyCode::Right, KeyModifiers::SHIFT));
        assert_eq!(i.planificacion.desplazamiento.get(), (1, 0));
        i.manejar_tecla(tecla(KeyCode::Char('d')));
        assert!(i.mostrar_detalle);
        let foco = i.planificacion.foco;
        i.manejar_tecla(tecla(KeyCode::Down));
        i.manejar_tecla(tecla(KeyCode::Enter));
        assert_eq!(i.planificacion.foco, foco);
        assert_eq!(i.partida.vista(), sesion);
        i.manejar_tecla(tecla(KeyCode::Esc));
        assert!(!i.mostrar_detalle);
        assert_eq!(i.planificacion.desplazamiento.get(), (1, 0));
        i.manejar_tecla(tecla(KeyCode::Esc));
        assert_eq!(i.planificacion.foco, d.opciones.len() - 1);
        assert!(
            i.planificacion
                .ruta(i.decision_planificacion().unwrap())
                .is_none()
        );
        assert_eq!(i.partida.vista(), sesion);
        i.manejar_tecla(tecla(KeyCode::Home));
        assert_eq!(i.planificacion.desplazamiento.get(), (0, 0));
        i.planificacion.foco = 0;
        i.manejar_tecla(tecla(KeyCode::Enter));
        assert_ne!(i.partida.vista(), sesion);
        assert!(i.decision_planificacion().is_none());
    }
    #[test]
    fn fogata_de_vineta_conserva_el_ambiente_y_se_apaga_al_continuar() {
        let (mut i, _, _) = preparar_inspector();
        let ambiente = i.ambiente_sonoro();
        i.manejar_tecla(KeyEvent::new(KeyCode::Char('v'), KeyModifiers::NONE));
        i.manejar_tecla(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        while let VistaSesion::EsperandoDecision(d) = i.vista.clone() {
            i.enviar(IntencionFrontend::ResponderDecision {
                decision: d.id,
                opcion: d.opciones[0].id,
            });
        }
        let VistaSesion::PresentandoAccion(f) = &mut i.vista else {
            panic!("se esperaba viñeta");
        };
        assert!(!f.fogata_encendida);
        f.fogata_encendida = true;
        let id = f.id;
        let con_fuego = i.ambiente_sonoro();
        assert!(con_fuego.fogata);
        assert_eq!(con_fuego.exterior, ambiente.exterior);
        assert_eq!(con_fuego.rio, ambiente.rio);
        assert_eq!(con_fuego.mar, ambiente.mar);
        assert_eq!(con_fuego.bosque, ambiente.bosque);
        i.manejar_tecla(KeyEvent::new(KeyCode::Char('d'), KeyModifiers::NONE));
        assert!(i.ambiente_sonoro().fogata);
        i.manejar_tecla(KeyEvent::new(KeyCode::Right, KeyModifiers::NONE));
        assert!(i.ambiente_sonoro().fogata);
        i.enviar(IntencionFrontend::ContinuarPresentacion { fragmento: id });
        assert!(!i.ambiente_sonoro().fogata);
    }
    #[test]
    fn evento_inicial_dibuja_paginas_detalle_y_decision_sin_avanzar_el_mundo() {
        fn tecla(codigo: KeyCode) -> KeyEvent {
            KeyEvent::new(codigo, KeyModifiers::NONE)
        }
        fn copiar(a: &std::path::Path, b: &std::path::Path) {
            std::fs::create_dir_all(b).unwrap();
            for e in std::fs::read_dir(a).unwrap() {
                let e = e.unwrap();
                if e.path().is_dir() {
                    copiar(&e.path(), &b.join(e.file_name()));
                } else {
                    std::fs::copy(e.path(), b.join(e.file_name())).unwrap();
                }
            }
        }
        let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let carpeta = std::env::temp_dir().join(format!("dt-ui-evento-{}", std::process::id()));
        copiar(&raiz.join("content/base"), &carpeta);
        std::fs::create_dir_all(carpeta.join("events")).unwrap();
        let texto = "Un relato extenso que ocupa varias páginas y permite comprobar que leer no avanza el mundo. ".repeat(35);
        let evento = format!(
            r##"(clave:"prueba",puntos:["partida.disponible"],condicion:"return true",inicio:"ver",pasos:[Vigneta(clave:"ver",ilustracion:Some("demo_camino"),presentacion:r#"return {{titulo="Encuentro inicial",texto="{texto}",detalle="Información adicional"}}"#,opciones:[(clave:"seguir",texto:"Seguir",siguiente:"fin"),(clave:"otro",texto:"Otra opción",siguiente:"fin")]),Fin(clave:"fin",control:Continuar)])"##
        );
        std::fs::write(carpeta.join("events/prueba.ron"), evento).unwrap();
        let contenido = cargar_contenido(&carpeta).unwrap();
        std::fs::remove_dir_all(&carpeta).unwrap();
        let partida =
            Partida::nueva(&contenido, ConfiguracionPartida { semilla: Some(0) }).unwrap();
        let mut i = Interfaz::nueva(partida).unwrap();
        let vista = i.partida.vista();
        let mundo = i.partida.mundo_visible();
        let recursos = RecursosVisuales::cargar(&raiz.join("assets/terminal")).unwrap();
        assert!(i.paginas_vigentes() > 1);
        for (ancho, alto) in [(80, 24), (120, 45), (90, 28)] {
            let mut terminal = Terminal::new(TestBackend::new(ancho, alto)).unwrap();
            terminal.draw(|f| i.dibujar(f, &recursos)).unwrap();
        }
        i.manejar_tecla(tecla(KeyCode::Right));
        i.manejar_tecla(tecla(KeyCode::Char('d')));
        assert!(i.mostrar_detalle);
        i.manejar_tecla(tecla(KeyCode::Char('d')));
        assert_eq!(i.partida.vista(), vista);
        assert_eq!(i.partida.mundo_visible(), mundo);
        while i.pagina + 1 < i.paginas_vigentes() {
            i.manejar_tecla(tecla(KeyCode::Enter));
        }
        i.manejar_tecla(tecla(KeyCode::Down));
        assert_eq!(i.foco_evento, 1);
        // Las dos opciones se ven, y la elegida, resaltada.
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal.draw(|f| i.dibujar(f, &recursos)).unwrap();
        let b = terminal.backend().buffer();
        let fila = |t: &str| {
            (0..b.area.height)
                .map(|y| (0..80).map(|x| b[(x, y)].symbol()).collect::<String>())
                .position(|f| f.contains(t))
                .unwrap() as u16
        };
        assert_eq!(b[(10, fila("> Otra opción"))].style().bg, recursos.ui.foco.bg);
        assert_ne!(b[(10, fila("  Seguir"))].style().bg, recursos.ui.foco.bg);
        i.manejar_tecla(tecla(KeyCode::Enter));
        assert!(matches!(i.partida.vista(), VistaSesion::Disponible(_)));
    }
}

/// La pantalla final de los combates de prueba: una fila por combate
/// (diseño de los combates de prueba, 3.5). Cada combate deja su registro en
/// `target/registros-combate`.
fn tabla_combates(filas: &[desert_tiger_app::FilaCombatePrueba]) -> String {
    let mut texto = String::new();
    for f in filas {
        let nada = |n: u32, uno: &str, varios: &str| match n {
            0 => String::new(),
            1 => format!("1 {uno}"),
            n => format!("{n} {varios}"),
        };
        let cargas = [
            nada(f.cargas, "carga", "cargas"),
            nada(f.choques, "choque", "choques"),
        ]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(", ");
        texto.push_str(&format!(
            "{}\n  {} en {} pulsos · caídos {} / {} · {} · persecuciones: {} · trabas: {}\n\n",
            f.nombre,
            f.resultado,
            f.pulsos,
            f.caidos_grupo,
            f.caidos_rivales,
            if cargas.is_empty() {
                "sin cargas".into()
            } else {
                cargas
            },
            f.persecuciones,
            if f.trabas.is_empty() {
                "—"
            } else {
                &f.trabas
            },
        ));
    }
    texto.push_str("Los registros de cada combate quedaron en target/registros-combate.");
    texto
}

/// La tecla, en la viñeta antes del combate (contrato 21, §2).
fn accion_preparacion(
    momento: &desert_tiger_app::MomentoPreparacion,
    tecla: KeyCode,
) -> Option<desert_tiger_app::AccionPreparacion> {
    use desert_tiger_app::{AccionPreparacion as A, MomentoPreparacion as M};
    match momento {
        M::Pregunta { .. } => match normalizar_letra(tecla) {
            Some('s') => Some(A::Responder(true)),
            Some('n') => Some(A::Responder(false)),
            _ => None,
        },
        M::Globo { .. } => match tecla {
            KeyCode::Up => Some(A::Mover {
                parte: -1,
                opcion: 0,
            }),
            KeyCode::Down => Some(A::Mover {
                parte: 1,
                opcion: 0,
            }),
            KeyCode::Left => Some(A::Mover {
                parte: 0,
                opcion: -1,
            }),
            KeyCode::Right => Some(A::Mover {
                parte: 0,
                opcion: 1,
            }),
            KeyCode::Enter => Some(A::Avanzar),
            _ => None,
        },
        _ => (tecla == KeyCode::Enter).then_some(A::Avanzar),
    }
}
