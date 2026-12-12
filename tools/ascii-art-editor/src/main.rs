mod actor_ron;
mod ansi;
mod archivo;
mod ayuda;
mod color;
mod escena;
mod etiquetas;
mod nuevo;
mod pinceles;
mod receta;
mod retrato;
mod selector_caracter;
mod selector_color;
mod selector_sombra;

use archivo::{DialogoArchivo, Operacion};
use color::Rgb;
use crossterm::{
    event::{
        self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEvent, KeyEventKind,
        KeyModifiers, MouseButton, MouseEventKind,
    },
    execute,
    terminal::{self, EnterAlternateScreen, LeaveAlternateScreen},
};
use escena::{Casa, Destino, Escena, Limites, MAX_OBJETOS, Material, Objeto, Tinta, Ventanas};
use etiquetas::{Control, Etiqueta, MAX_ETIQUETAS};
use nuevo::NuevoLienzo;
use pinceles::{PincelEditor, Pinceles};
use ratatui::{
    Frame, Terminal,
    backend::CrosstermBackend,
    layout::Rect,
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
};
use retrato::{Pincel, Rasgo};
use selector_caracter::SelectorCaracter;
use selector_color::DialogoColor;
use selector_sombra::SelectorSombra;
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    io,
    path::{Path, PathBuf},
};

struct Pantalla {
    teclado_mejorado: bool,
}
impl Pantalla {
    fn abrir() -> io::Result<Self> {
        terminal::enable_raw_mode()?;
        let mut pantalla = Self {
            teclado_mejorado: false,
        };
        execute!(io::stdout(), EnterAlternateScreen, EnableMouseCapture)?;
        if terminal::supports_keyboard_enhancement().unwrap_or(false) {
            execute!(
                io::stdout(),
                event::PushKeyboardEnhancementFlags(
                    event::KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES
                        | event::KeyboardEnhancementFlags::REPORT_EVENT_TYPES
                        | event::KeyboardEnhancementFlags::REPORT_ALL_KEYS_AS_ESCAPE_CODES
                )
            )?;
            pantalla.teclado_mejorado = true;
        }
        Ok(pantalla)
    }
}
impl Drop for Pantalla {
    fn drop(&mut self) {
        if self.teclado_mejorado {
            let _ = execute!(io::stdout(), event::PopKeyboardEnhancementFlags);
        }
        let _ = execute!(io::stdout(), DisableMouseCapture, LeaveAlternateScreen);
        let _ = terminal::disable_raw_mode();
    }
}

enum RetoqueTrazo {
    Color(Tinta),
    Glifo(char, Tinta),
    Sombra(TrazoSombra),
    BorrarColor,
    BorrarGlifo,
}

impl RetoqueTrazo {
    fn aplicar(&mut self, objeto: &mut Objeto, celdas: &BTreeSet<(u16, u16)>, x: u16, y: u16) {
        if let Self::Sombra(trazo) = self {
            trazo.aplicar(objeto, celdas, x, y);
            return;
        }
        if !celdas.contains(&(x, y)) {
            return;
        }
        match *self {
            Self::Color(tinta) => objeto.pintar(x, y, tinta),
            Self::Glifo(glifo, tinta) => {
                objeto.retocar_caracter(x, y, Some(glifo));
                objeto.pintar(x, y, tinta);
            }
            Self::BorrarColor => objeto.borrar_retoque(x, y),
            Self::BorrarGlifo => objeto.retocar_caracter(x, y, None),
            Self::Sombra(_) => unreachable!(),
        }
    }
}

struct TrazoSombra {
    opciones: SelectorSombra,
    borrar: bool,
    huella: Vec<(i16, i16, u8)>,
    aplicadas: BTreeMap<(i16, i16), u8>,
}

impl TrazoSombra {
    fn nuevo(opciones: SelectorSombra, borrar: bool) -> Self {
        Self {
            opciones,
            borrar,
            huella: opciones.huella(borrar),
            aplicadas: BTreeMap::new(),
        }
    }

    fn aplicar(&mut self, objeto: &mut Objeto, celdas: &BTreeSet<(u16, u16)>, x: u16, y: u16) {
        for &(dx, dy, nivel) in &self.huella {
            let (Some(x), Some(y)) = (x.checked_add_signed(dx), y.checked_add_signed(dy)) else {
                continue;
            };
            if !celdas.contains(&(x, y)) {
                continue;
            }
            let original = objeto.celda_original(x, y);
            let intensidad = if self.borrar && !self.opciones.incremental {
                0
            } else {
                nivel
            };
            let anterior = self.aplicadas.get(&original).copied();
            if anterior.is_some_and(|anterior| anterior >= intensidad) {
                continue;
            }
            self.aplicadas.insert(original, intensidad);
            if self.opciones.incremental {
                // El centro reemplaza el aporte del borde dentro del mismo trazo.
                let diferencia = i16::from(intensidad - anterior.unwrap_or(0));
                objeto.ajustar_sombra(original, if self.borrar { -diferencia } else { diferencia });
            } else {
                objeto.sombrear(original, intensidad);
            }
        }
    }
}

enum Arrastre {
    Mover(u16, i16),
    Pintar {
        boton: MouseButton,
        retoque: RetoqueTrazo,
        destino: DestinoPintura,
        anterior: (u16, u16),
    },
    Variante {
        control: Control,
        inicio: u16,
        ultima_fila: u16,
        movido: bool,
    },
    EstirarRasgo {
        rasgo: Rasgo,
        mover: bool,
        inicial: (i16, i16),
        origen: (u16, u16),
    },
    Redimensionar {
        inicial: Limites,
        desfase: (i16, i16),
        izquierda: bool,
        arriba: bool,
    },
}

enum DestinoPintura {
    Objeto {
        indice: usize,
        celdas: BTreeSet<(u16, u16)>,
    },
    Lienzo,
}

const LIMITE_HISTORIAL: usize = 100;

struct EstadoEdicion {
    escena: Escena,
    seleccion: Option<usize>,
    cursor: (u16, u16),
}

struct Editor {
    pinceles: Pinceles,
    escena: Escena,
    ruta: PathBuf,
    seleccion: Option<usize>,
    cursor: (u16, u16),
    origen: (u16, u16),
    area: Rect,
    pantalla: Rect,
    ayuda_activa: bool,
    guia: Option<u16>,
    mantener_guia: bool,
    arrastre: Option<Arrastre>,
    guardado: Option<Escena>,
    deshacer: VecDeque<EstadoEdicion>,
    rehacer: Vec<EstadoEdicion>,
    antes_del_arrastre: Option<EstadoEdicion>,
    confirmar_salida: bool,
    estado: String,
    nuevo: Option<NuevoLienzo>,
    archivo: Option<DialogoArchivo>,
    ultima_carpeta: Option<PathBuf>,
    capas: bool,
    dialogo_color: Option<DialogoColor>,
    paleta_retoque: DialogoColor,
    selector_caracter: SelectorCaracter,
    color_caracter: DialogoColor,
    selector_sombra: SelectorSombra,
    colores: bool,
    foco_color: bool,
    seleccion_color: Option<usize>,
    pelo_color: Option<usize>,
    area_color: Rect,
    area_capas: Rect,
    etiquetas: [Option<Etiqueta>; MAX_ETIQUETAS],
}

impl Editor {
    fn abrir(ruta: PathBuf) -> io::Result<Self> {
        let escena = match Self::leer_escena(&ruta) {
            Ok(e) => e,
            Err(e) if e.kind() == io::ErrorKind::NotFound && !ansi::es_ansi(&ruta) => {
                Escena::nueva(24, 14, Destino::Retrato)?
            }
            Err(e) => return Err(e),
        };
        Ok(Self::con_escena(ruta, escena))
    }

    fn leer_escena(ruta: &Path) -> io::Result<Escena> {
        if ansi::es_ansi(ruta) {
            return Self::escena_ansi(ansi::Arte::leer(ruta)?);
        }
        if actor_ron::es_ron(ruta) {
            let texto = std::fs::read_to_string(ruta)?;
            if ruta
                .file_name()
                .is_some_and(|n| n.to_string_lossy().ends_with(".ascii.ron"))
            {
                return Escena::desde_texto(&texto);
            }
            return Escena::desde_texto(&texto).or_else(|_| actor_ron::abrir(ruta, texto));
        }
        Escena::leer(ruta)
    }

    fn escena_ansi(arte: ansi::Arte) -> io::Result<Escena> {
        let (ancho, alto) = arte.medidas();
        let mut escena = Escena::nueva(ancho, alto, Destino::Retrato)?;
        escena
            .objetos
            .push(Objeto::Retrato(retrato::PiezaRetrato::desde_ansi(
                arte,
                Pincel::Pelo,
            )));
        Ok(escena)
    }

    fn vacio() -> io::Result<Self> {
        Ok(Self::con_escena(
            PathBuf::from("escena.ascii.ron"),
            Escena::nueva(24, 14, Destino::Retrato)?,
        ))
    }

    fn con_escena(ruta: PathBuf, escena: Escena) -> Self {
        let seleccion = (!escena.objetos.is_empty()).then_some(0);
        let cursor = (2.min(escena.ancho - 1), 2.min(escena.alto - 1));
        Self {
            pinceles: Pinceles::default(),
            guardado: Some(escena.clone()),
            escena,
            ruta,
            seleccion,
            cursor,
            origen: (0, 0),
            area: Rect::ZERO,
            pantalla: Rect::ZERO,
            ayuda_activa: false,
            guia: None,
            mantener_guia: false,
            arrastre: None,
            deshacer: VecDeque::new(),
            rehacer: Vec::new(),
            antes_del_arrastre: None,
            confirmar_salida: false,
            estado: String::new(),
            nuevo: None,
            archivo: None,
            ultima_carpeta: archivo::ultima_carpeta(),
            capas: true,
            dialogo_color: None,
            paleta_retoque: DialogoColor::para_retoques(),
            selector_caracter: SelectorCaracter::default(),
            color_caracter: DialogoColor::para_retoques(),
            selector_sombra: SelectorSombra::default(),
            colores: true,
            foco_color: false,
            seleccion_color: None,
            pelo_color: None,
            area_color: Rect::ZERO,
            area_capas: Rect::ZERO,
            etiquetas: [None; MAX_ETIQUETAS],
        }
    }

    fn modificado(&self) -> bool {
        self.guardado.as_ref() != Some(&self.escena)
    }

    fn capturar(&self) -> EstadoEdicion {
        EstadoEdicion {
            escena: self.escena.clone(),
            seleccion: self.seleccion,
            cursor: self.cursor,
        }
    }

    fn guardar_paso(&mut self, antes: EstadoEdicion) {
        if self.deshacer.len() == LIMITE_HISTORIAL {
            self.deshacer.pop_front();
        }
        self.deshacer.push_back(antes);
    }

    fn registrar_cambio(&mut self, antes: EstadoEdicion) {
        if antes.escena != self.escena {
            self.guardar_paso(antes);
            self.rehacer.clear();
        }
    }

    fn cerrar_arrastre(&mut self) {
        self.arrastre = None;
        if let Some(antes) = self.antes_del_arrastre.take() {
            self.registrar_cambio(antes);
        }
    }

    fn recorrer_historial(&mut self, rehacer: bool) {
        if self.nuevo.is_some() {
            return;
        }
        self.cerrar_arrastre();
        self.cancelar_salida();
        let destino = if rehacer {
            self.rehacer.pop()
        } else {
            self.deshacer.pop_back()
        };
        let Some(destino) = destino else {
            self.estado = if rehacer {
                "Nada para rehacer."
            } else {
                "Nada para deshacer."
            }
            .into();
            return;
        };
        let actual = self.capturar();
        if rehacer {
            self.guardar_paso(actual);
        } else {
            self.rehacer.push(actual);
        }
        self.escena = destino.escena;
        self.seleccion = destino.seleccion;
        self.cursor = destino.cursor;
        if self.colores {
            self.actualizar_editor_color();
        }
        self.estado = if rehacer {
            "Cambio rehecho."
        } else {
            "Cambio deshecho."
        }
        .into();
    }

    fn agregar(&mut self, mut objeto: Objeto) {
        if self.escena.objetos.len() == MAX_OBJETOS {
            self.estado = "La escena llegó al máximo de objetos.".into();
            return;
        }
        objeto.editar_limites(self.escena.ancho, self.escena.alto, |_| {});
        self.estado = format!("{} agregado al frente.", objeto.nombre());
        self.seleccion = Some(self.escena.objetos.len());
        self.escena.objetos.push(objeto);
    }

    fn editar(&mut self, cambiar: impl FnOnce(&mut Objeto)) {
        if let Some(i) = self.seleccion {
            let objeto = &mut self.escena.objetos[i];
            let anterior = objeto.clone();
            cambiar(objeto);
            if *objeto != anterior {
                let l = objeto.limites();
                self.cursor = (l.x, l.y.max(0) as u16);
                self.estado.clear();
            }
        }
    }

    fn variar_control(&mut self, control: Control, pasos: i32) {
        let (ancho, alto) = (self.escena.ancho, self.escena.alto);
        self.editar(|objeto| {
            control.variar(objeto, pasos);
            objeto.editar_limites(ancho, alto, |_| {});
        });
    }

    fn editar_limites(&mut self, cambiar: impl FnOnce(&mut Limites)) {
        let (ancho, alto) = (self.escena.ancho, self.escena.alto);
        self.editar(|objeto| objeto.editar_limites(ancho, alto, cambiar));
    }

    fn mover_capa(&mut self, adelante: bool) {
        if let Some(i) = self.seleccion {
            let otra = if adelante {
                (i + 1 < self.escena.objetos.len()).then_some(i + 1)
            } else {
                i.checked_sub(1)
            };
            if let Some(otra) = otra {
                self.escena.objetos.swap(i, otra);
                self.seleccion = Some(otra);
            }
        }
    }

    fn tecla_nuevo(&mut self, tecla: KeyCode) {
        let modificado = self.modificado();
        let Some(nuevo) = &mut self.nuevo else { return };
        match tecla {
            KeyCode::Esc => {
                self.nuevo = None;
                self.estado.clear();
            }
            KeyCode::Enter => match nuevo.crear(modificado) {
                Ok(Some((escena, ruta))) => {
                    self.escena = escena;
                    self.ruta = ruta;
                    self.guardado = None;
                    self.deshacer.clear();
                    self.rehacer.clear();
                    self.seleccion = None;
                    self.cursor = (0, 0);
                    self.origen = (0, 0);
                    self.arrastre = None;
                    self.nuevo = None;
                    self.dialogo_color = None;
                    self.estado = "Lienzo nuevo. Ctrl+G guarda el proyecto.".into();
                }
                Ok(None) => {
                    self.estado = "Enter confirma que se descarten los cambios anteriores.".into()
                }
                Err(e) => self.estado = e,
            },
            otra => {
                nuevo.editar(otra);
                self.estado.clear();
            }
        }
    }

    fn elegir_archivo(&mut self, operacion: Operacion) {
        let origen_actor = self.escena.origen_actor.as_ref();
        let guarda_actor = origen_actor.is_some_and(|origen| origen.ruta == self.ruta);
        let sugerida = match operacion {
            Operacion::Abrir | Operacion::Guardar => self.ruta.clone(),
            Operacion::Exportar => self.ruta.with_extension("ansi"),
            Operacion::ExportarActor if origen_actor.is_some() => {
                origen_actor.unwrap().ruta.clone()
            }
            Operacion::ExportarActor => {
                let mut ruta = self.ruta.with_extension("ron");
                if let Some(nombre) = self.ruta.file_name().and_then(|nombre| nombre.to_str())
                    && let Some(clave) = nombre.strip_suffix(".ascii.ron")
                {
                    ruta.set_file_name(format!("{clave}.ron"));
                }
                ruta
            }
            Operacion::Exportar => ruta_exportacion(&self.ruta, self.escena.destino),
        };
        let extension = match operacion {
            Operacion::Guardar if guarda_actor => "ron",
            Operacion::Guardar if ansi::es_ansi(&self.ruta) => "ansi",
            Operacion::Abrir | Operacion::Guardar => "ascii.ron",
            Operacion::Exportar => "ansi",
            Operacion::ExportarActor => "ron",
        };
        let carpeta_sugerida = sugerida
            .parent()
            .filter(|p| !p.as_os_str().is_empty() && p.is_dir());
        match DialogoArchivo::abrir(
            operacion,
            &sugerida,
            if operacion == Operacion::Guardar && (ansi::es_ansi(&self.ruta) || guarda_actor)
                || matches!(operacion, Operacion::Exportar | Operacion::ExportarActor)
                    && origen_actor.is_some()
                || operacion == Operacion::Guardar && carpeta_sugerida.is_some()
            {
                sugerida.parent()
            } else {
                self.ultima_carpeta.as_deref()
            },
            extension,
        ) {
            Ok(dialogo) => {
                self.archivo = Some(dialogo);
                self.estado.clear();
            }
            Err(e) => self.estado = format!("No se pudo abrir la carpeta: {e}"),
        }
    }

    fn recordar_ultima_carpeta(&mut self, carpeta: &Path) {
        self.ultima_carpeta = Some(carpeta.to_path_buf());
        if let Err(e) = archivo::recordar_carpeta(carpeta) {
            self.estado
                .push_str(&format!(" · No se pudo recordar la carpeta: {e}"));
        }
    }

    fn confirmar_archivo(&mut self, resultado: Result<Option<PathBuf>, String>) {
        let ruta = match resultado {
            Ok(Some(ruta)) => ruta,
            Ok(None) => {
                self.estado.clear();
                return;
            }
            Err(e) => {
                self.estado = e;
                return;
            }
        };
        if self.archivo.as_ref().unwrap().operacion == Operacion::Abrir {
            let escena = match Self::leer_escena(&ruta) {
                Ok(escena) => escena,
                Err(e) => {
                    self.estado = format!("No se pudo abrir el archivo: {e}");
                    return;
                }
            };
            if (self.modificado() || !self.deshacer.is_empty() || !self.rehacer.is_empty())
                && !self.archivo.as_mut().unwrap().confirmar_descartar(&ruta)
            {
                self.estado =
                    "Enter confirma que querés reemplazar el lienzo y su historial.".into();
                return;
            }
            let carpeta_abierta = ruta.parent().map(Path::to_path_buf);
            self.escena = escena;
            self.ruta = ruta;
            self.guardado = Some(self.escena.clone());
            self.deshacer.clear();
            self.rehacer.clear();
            self.seleccion = (!self.escena.objetos.is_empty()).then_some(0);
            self.cursor = (0, 0);
            self.origen = (0, 0);
            self.foco_color = false;
            self.actualizar_editor_color();
            self.archivo = None;
            self.estado = format!("Abierto {}", self.ruta.display());
            if let Some(carpeta) = carpeta_abierta {
                self.recordar_ultima_carpeta(&carpeta);
            }
            return;
        }
        let operacion = self.archivo.as_ref().unwrap().operacion;
        let guardar = operacion == Operacion::Guardar;
        let es_proyecto = ruta
            .file_name()
            .is_some_and(|n| n.to_string_lossy().ends_with(".ascii.ron"));
        let actor = operacion == Operacion::ExportarActor
            || guardar
                && (actor_ron::es_destino_actor(&ruta)
                    || !es_proyecto
                        && actor_ron::es_ron(&ruta)
                        && self.escena.origen_actor.is_some());
        let mut ruta = ruta;
        if guardar && !actor && !ansi::es_ansi(&ruta) {
            ruta = ruta_con_ascii(&ruta);
        }
        let escritura = if actor {
            actor_ron::exportar(&self.escena, &ruta).map(|origen| {
                if guardar {
                    self.escena.origen_actor = Some(origen);
                }
            })
        } else if guardar && ansi::es_ansi(&ruta) {
            ansi::escribir(&ruta, &self.escena.rasterizar(), self.escena.alto)
        } else if guardar {
            guardar_proyecto(&self.escena, &ruta)
        } else if operacion == Operacion::Exportar {
            ansi::escribir(&ruta, &self.escena.rasterizar(), self.escena.alto)
        } else {
            exportar(&self.escena, &self.ruta, &ruta)
        };
        if let Err(e) = escritura {
            self.estado = format!("No se pudo escribir el archivo: {e}");
            return;
        }
        if guardar {
            self.ruta = ruta.clone();
            self.guardado = Some(self.escena.clone());
        }
        self.archivo = None;
        let mensaje = if guardar {
            "Guardado en"
        } else {
            "Exportado a"
        };
        self.estado = format!("{mensaje} {}", ruta.display());
        if let Some(carpeta) = ruta.parent() {
            self.recordar_ultima_carpeta(carpeta);
        }
    }

    fn pelo_de_cabeza(&self) -> Option<usize> {
        let Objeto::Retrato(cabeza) = self.escena.objetos.get(self.seleccion?)? else {
            return None;
        };
        if cabeza.pincel != Pincel::Cabeza {
            return None;
        }
        let cara = self.escena.objetos[self.seleccion?].limites();
        self.escena
            .objetos
            .iter()
            .enumerate()
            .filter_map(|(i, objeto)| {
                if !matches!(objeto, Objeto::Retrato(pieza) if pieza.pincel == Pincel::Pelo) {
                    return None;
                }
                let pelo = objeto.limites();
                let ancho = (cara.x + cara.ancho)
                    .min(pelo.x + pelo.ancho)
                    .saturating_sub(cara.x.max(pelo.x));
                let alto =
                    (cara.y + cara.alto as i16).min(pelo.y + pelo.alto as i16) - cara.y.max(pelo.y);
                (ancho > 0 && alto > 0)
                    .then_some((u32::from(ancho) * u32::from(alto.max(0) as u16), i))
            })
            .max()
            .map(|(_, i)| i)
    }

    fn actualizar_editor_color(&mut self) {
        self.seleccion_color = self.seleccion;
        self.pelo_color = self.pelo_de_cabeza();
        self.dialogo_color = None;
        if let Some(Objeto::Retrato(pieza)) = self.seleccion.map(|i| &self.escena.objetos[i]) {
            if pieza.tiene_rasgos_editables() {
                let principal = if pieza.es_tigre() {
                    if self.pelo_color.is_some() {
                        "Pelaje"
                    } else {
                        "Pelo"
                    }
                } else {
                    "Piel"
                };
                let mut canales = vec![
                    (principal, pieza.color_base()),
                    ("Ojos", pieza.color_de_pupila()),
                    ("Bigote", pieza.color_de_bigote()),
                    ("Barba", pieza.color_de_barba()),
                ];
                if let Some(i) = self.pelo_color
                    && let Objeto::Retrato(pelo) = &self.escena.objetos[i]
                {
                    canales.push(("Pelo", pelo.color_base()));
                }
                let [a, b, c, d] = pieza.colores_terminal;
                let mut panel = DialogoColor::con_canales(canales);
                let pelo = self.pelo_color.and_then(|i| match &self.escena.objetos[i] {
                    Objeto::Retrato(pieza) => pieza.colores_terminal[0],
                    _ => None,
                });
                panel.restaurar_referencias([a, b, c, d, pelo]);
                self.dialogo_color = Some(panel);
                return;
            }
            let (principal, secundario) = match pieza.pincel {
                Pincel::Busto => ("Ropa", Some(("Cuello", pieza.color_del_cuello()))),
                Pincel::Cabeza => ("Tinte", None),
                Pincel::Pelo => ("Pelo", None),
                Pincel::Sombrero => ("Sombrero", None),
                Pincel::Ojos => ("Pupila", None),
            };
            let mut panel = DialogoColor::nuevo(principal, pieza.color_base(), secundario);
            let [a, b, c, d] = pieza.colores_terminal;
            panel.restaurar_referencias([a, b, c, d, None]);
            self.dialogo_color = Some(panel);
        }
    }

    fn retocando(&self) -> bool {
        matches!(
            self.pinceles.actual(),
            PincelEditor::PincelColor
                | PincelEditor::PincelGlifo
                | PincelEditor::Glifos
                | PincelEditor::PincelArrastre
                | PincelEditor::PincelSombra
        )
    }

    fn retocando_caracter(&self) -> bool {
        self.pinceles.actual().pinta_glifos()
    }

    fn panel_color(&self) -> Option<&DialogoColor> {
        match self.pinceles.actual() {
            PincelEditor::PincelColor => Some(&self.paleta_retoque),
            PincelEditor::PincelGlifo | PincelEditor::Glifos => self
                .selector_caracter
                .usa_color()
                .then_some(&self.color_caracter),
            PincelEditor::PincelArrastre | PincelEditor::PincelSombra => None,
            _ => self.dialogo_color.as_ref(),
        }
    }

    fn panel_color_mut(&mut self) -> Option<&mut DialogoColor> {
        match self.pinceles.actual() {
            PincelEditor::PincelColor => Some(&mut self.paleta_retoque),
            PincelEditor::PincelGlifo | PincelEditor::Glifos => self
                .selector_caracter
                .usa_color()
                .then_some(&mut self.color_caracter),
            PincelEditor::PincelArrastre | PincelEditor::PincelSombra => None,
            _ => self.dialogo_color.as_mut(),
        }
    }

    fn gotero_compatible(&self) -> bool {
        let pincel = self.pinceles.actual();
        pincel == PincelEditor::PincelColor
            || pincel.pinta_glifos()
            || self.panel_color().is_some()
    }

    fn area_paleta(&self) -> Rect {
        if self.retocando_caracter() {
            SelectorCaracter::cuerpo(self.area_color)
        } else {
            self.area_color
        }
    }

    fn tecla_color(&mut self, tecla: KeyCode) {
        let Some(dialogo) = self.panel_color_mut() else {
            return;
        };
        match tecla {
            KeyCode::Esc => {
                self.colores = false;
                self.foco_color = false;
                self.dialogo_color = None;
                self.estado.clear();
            }
            KeyCode::Enter => self.foco_color = false,
            otra => {
                dialogo.editar(otra);
                self.estado.clear();
                self.aplicar_color();
            }
        }
    }

    fn aplicar_color(&mut self) {
        if self.retocando() {
            return;
        }
        let Some(dialogo) = &mut self.dialogo_color else {
            return;
        };
        let [base, secundario, bigote, barba, pelo] = dialogo.tomar_cambios();
        self.editar(|objeto| {
            if let Objeto::Retrato(pieza) = objeto {
                if let Some((color, referencia)) = base {
                    pieza.colores_terminal[0] = referencia;
                    pieza.color_personalizado = Some(color);
                }
                if let Some((color, referencia)) = bigote {
                    pieza.color_bigote = Some(color);
                    pieza.colores_terminal[2] = referencia;
                }
                if let Some((color, referencia)) = barba {
                    pieza.color_barba = Some(color);
                    pieza.colores_terminal[3] = referencia;
                }
                if let Some((color, referencia)) = secundario {
                    pieza.colores_terminal[1] = referencia;
                    match pieza.pincel {
                        Pincel::Cabeza => pieza.color_pupila = Some(color),
                        Pincel::Busto => pieza.color_cuello = Some(color),
                        _ => {}
                    }
                }
            }
        });
        if let Some((color, referencia)) = pelo
            && let Some(i) = self.pelo_color
            && let Objeto::Retrato(pieza) = &mut self.escena.objetos[i]
        {
            pieza.color_personalizado = Some(color);
            pieza.colores_terminal[0] = referencia;
        }
    }

    fn tecla_guia(&mut self, tecla: KeyEvent) -> bool {
        let es_n = matches!(tecla.code, KeyCode::Char('n' | 'N'))
            && !tecla
                .modifiers
                .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT);
        if es_n && self.archivo.is_none() && self.nuevo.is_none() {
            match tecla.kind {
                KeyEventKind::Press if self.mantener_guia || self.guia.is_none() => {
                    self.guia = Some(0)
                }
                KeyEventKind::Press => self.guia = None,
                KeyEventKind::Release if self.mantener_guia => self.guia = None,
                _ => {}
            }
            return true;
        }
        if let Some(inicio) = &mut self.guia {
            if tecla.kind != KeyEventKind::Release {
                match tecla_direccion(tecla.code) {
                    KeyCode::Up => *inicio = ayuda::desplazar(*inicio, -1),
                    KeyCode::Down => *inicio = ayuda::desplazar(*inicio, 1),
                    KeyCode::PageUp => *inicio = ayuda::desplazar(*inicio, -5),
                    KeyCode::PageDown => *inicio = ayuda::desplazar(*inicio, 5),
                    KeyCode::Esc => self.guia = None,
                    _ => {}
                }
            }
            return true;
        }
        false
    }

    fn tecla_terminal(&mut self, tecla: KeyEvent) -> bool {
        if tecla.modifiers.contains(KeyModifiers::CONTROL) {
            match tecla.code {
                KeyCode::Char(c @ ('a' | 'A' | 'g' | 'G' | 'e' | 'E')) => {
                    if self.archivo.is_none() && self.nuevo.is_none() {
                        let operacion = match c.to_ascii_lowercase() {
                            'a' => Operacion::Abrir,
                            'g' => Operacion::Guardar,
                            'e' if tecla.modifiers.contains(KeyModifiers::SHIFT) => {
                                Operacion::ExportarActor
                            }
                            _ => Operacion::Exportar,
                        };
                        self.cancelar_salida();
                        self.cerrar_arrastre();
                        self.elegir_archivo(operacion);
                    }
                }
                KeyCode::Char('z' | 'Z') if self.archivo.is_none() => {
                    self.recorrer_historial(tecla.modifiers.contains(KeyModifiers::SHIFT))
                }
                KeyCode::Char('c' | 'C') => return self.tecla(KeyCode::Esc),
                _ => return self.tecla(tecla.code),
            }
            return false;
        }
        self.tecla(tecla.code)
    }

    fn cancelar_salida(&mut self) {
        if std::mem::take(&mut self.confirmar_salida) {
            self.estado.clear();
        }
    }

    fn atajo_pincel(&mut self, tecla: KeyCode) -> bool {
        let pincel = self.pinceles.actual();
        let pinta_color = pincel == PincelEditor::PincelColor || pincel.pinta_glifos();
        let editando_hex =
            self.foco_color && self.panel_color().is_some_and(DialogoColor::editando_hex);
        match tecla {
            KeyCode::Char('f' | 'F') if !editando_hex && self.gotero_compatible() => {
                self.colores = true;
                if pincel.pinta_glifos() {
                    self.selector_caracter.abrir_color();
                }
                let activo = self
                    .panel_color_mut()
                    .is_some_and(DialogoColor::alternar_gotero_glifo);
                self.estado = if activo {
                    "Cuentagotas activo. Hacé clic en el lienzo.".into()
                } else {
                    String::new()
                };
                true
            }
            KeyCode::Char('e' | 'E')
                if !editando_hex && (pinta_color || self.panel_color().is_some()) =>
            {
                self.colores = true;
                if pincel.pinta_glifos() {
                    self.selector_caracter.abrir_color();
                }
                let activo = self
                    .panel_color_mut()
                    .is_some_and(DialogoColor::alternar_gotero);
                self.estado = if activo {
                    "Cuentagotas activo. Hacé clic en el lienzo.".into()
                } else {
                    String::new()
                };
                true
            }
            KeyCode::Char('r' | 'R') if pinta_color => {
                let panel = if pincel.pinta_glifos() {
                    &mut self.color_caracter
                } else {
                    &mut self.paleta_retoque
                };
                panel.elegir_sin_fondo();
                self.estado = "Sin fondo seleccionado para el pincel.".into();
                true
            }
            _ if pinta_color
                && self.colores
                && (!self.foco_color || self.panel_color().is_none()) =>
            {
                let (dx, dy) = match tecla_direccion(tecla) {
                    KeyCode::Left => (-1, 0),
                    KeyCode::Right => (1, 0),
                    KeyCode::Up => (0, -1),
                    KeyCode::Down => (0, 1),
                    _ => return false,
                };
                if pincel.pinta_glifos() && !self.selector_caracter.usa_color() {
                    self.selector_caracter
                        .mover_seleccion(self.area_color, dx, dy);
                } else if let Some(panel) = self.panel_color_mut() {
                    panel.mover_muestra(dx, dy);
                }
                self.estado.clear();
                true
            }
            _ => false,
        }
    }

    fn tecla(&mut self, tecla: KeyCode) -> bool {
        if tecla != KeyCode::Esc {
            self.cancelar_salida();
        }
        self.cerrar_arrastre();
        if tecla == KeyCode::Esc
            && self.archivo.is_none()
            && self.nuevo.is_none()
            && self
                .panel_color_mut()
                .is_some_and(DialogoColor::cancelar_muestra)
        {
            self.estado.clear();
            return false;
        }
        if let Some(dialogo) = &mut self.archivo {
            if tecla == KeyCode::Esc {
                self.archivo = None;
                self.estado.clear();
            } else {
                let resultado = dialogo.tecla(tecla);
                self.confirmar_archivo(resultado);
            }
            return false;
        }
        if self.nuevo.is_some() {
            self.tecla_nuevo(tecla);
            return false;
        }
        if tecla == KeyCode::Char('?') {
            self.alternar_ayuda();
            return false;
        }
        if tecla == KeyCode::Esc && self.ayuda_activa {
            self.alternar_ayuda();
            return false;
        }
        let antes = self.capturar();
        if matches!(tecla, KeyCode::Char('1'..='4'))
            && !self.panel_color().is_some_and(DialogoColor::editando_hex)
        {
            self.foco_color = false;
        }
        let salir = if self.atajo_pincel(tecla) {
            false
        } else if self.foco_color
            && self.panel_color().is_some()
            && !matches!(
                tecla,
                KeyCode::Char('r' | 'R' | 'x' | 'X' | 'q' | 'Q')
                    | KeyCode::Delete
                    | KeyCode::Esc
                    | KeyCode::F(2 | 3)
            )
        {
            self.tecla_color(tecla);
            false
        } else {
            self.procesar_tecla(tecla)
        };
        self.registrar_cambio(antes);
        salir
    }

    fn procesar_tecla(&mut self, tecla: KeyCode) -> bool {
        let tecla = match tecla_direccion(tecla) {
            KeyCode::Char(c) => KeyCode::Char(c.to_ascii_lowercase()),
            otra => otra,
        };
        if tecla == KeyCode::Esc {
            let modificado = self.modificado();
            let hay_historial = !self.deshacer.is_empty() || !self.rehacer.is_empty();
            if self.confirmar_salida || (!modificado && !hay_historial) {
                return true;
            }
            self.confirmar_salida = true;
            self.estado = if modificado {
                "Cambios sin guardar. Ctrl+G guarda la escena. Esc otra vez confirma la salida."
            } else {
                "Se perderá el historial de edición. Esc otra vez confirma la salida."
            }
            .into();
            return false;
        }
        match tecla {
            KeyCode::F(2) => {
                self.nuevo = Some(NuevoLienzo::abrir(&self.ruta));
                self.estado.clear();
            }
            KeyCode::Char('x') => self.capas = !self.capas,
            KeyCode::Char('c') => {
                self.colores = !self.colores;
                self.foco_color = self.colores;
                if self.colores {
                    self.actualizar_editor_color();
                }
            }
            KeyCode::PageUp => self.mover_capa(true),
            KeyCode::PageDown => self.mover_capa(false),
            KeyCode::Char(c @ '1'..='4') => self.pinceles.elegir_ranura((c as u8 - b'1') as usize),
            KeyCode::F(3) => {
                self.pinceles.abierto = !self.pinceles.abierto;
            }
            KeyCode::Char(' ') => match self.pinceles.actual() {
                PincelEditor::Retrato(pincel) => self.agregar(self.escena.pincel_retrato(pincel)),
                PincelEditor::Puntero => {}
                PincelEditor::Glifos => {
                    self.estado = "Elegí un glifo y pintá en el lienzo.".into();
                }
                PincelEditor::PincelArrastre => {
                    self.estado = "Hacé clic sobre un color y arrastrá para copiarlo.".into();
                }
                PincelEditor::PincelColor
                | PincelEditor::PincelGlifo
                | PincelEditor::PincelSombra => {
                    self.estado = "Seleccioná una pieza y pintá con clic izquierdo.".into()
                }
                PincelEditor::Casa => {
                    if self.escena.ancho >= escena::MIN_ANCHO
                        && self.escena.alto >= escena::MIN_ALTO
                    {
                        self.agregar(Objeto::Casa(Casa::nueva(self.cursor.0, self.cursor.1)));
                    } else {
                        self.estado = "La casa necesita un lienzo de al menos 7 × 7.".into();
                    }
                }
            },
            KeyCode::Tab | KeyCode::BackTab if !self.escena.objetos.is_empty() => {
                let n = self.escena.objetos.len();
                self.seleccion = Some(self.seleccion.map_or(
                    if tecla == KeyCode::Tab { 0 } else { n - 1 },
                    |i| {
                        if tecla == KeyCode::Tab {
                            (i + 1) % n
                        } else {
                            (i + n - 1) % n
                        }
                    },
                ));
            }
            KeyCode::Delete | KeyCode::Char('q') => {
                if let Some(i) = self.seleccion {
                    self.escena.objetos.remove(i);
                    self.seleccion = i
                        .checked_sub(1)
                        .filter(|&i| i < self.escena.objetos.len())
                        .or_else(|| (!self.escena.objetos.is_empty()).then_some(0));
                    if self.colores {
                        self.actualizar_editor_color();
                    }
                    self.estado = "Objeto eliminado.".into();
                }
            }
            KeyCode::Left => self.mover(-1, 0),
            KeyCode::Right => self.mover(1, 0),
            KeyCode::Up => self.mover(0, -1),
            KeyCode::Down => self.mover(0, 1),
            KeyCode::Char('-') => self.editar_limites(|c| c.ancho -= 1),
            KeyCode::Char('+' | '=') => self.editar_limites(|c| c.ancho += 1),
            KeyCode::Char('[') => self.editar_limites(|c| c.alto -= 1),
            KeyCode::Char(']') => self.editar_limites(|c| c.alto += 1),
            KeyCode::Char('t') => self.variar_control(Control::Forma, 1),
            KeyCode::Char('b') => self.editar(|o| match o {
                Objeto::Casa(c) => {
                    c.material = match c.material {
                        Material::Tejas => Material::Paja,
                        Material::Paja => Material::Tejas,
                    };
                }
                Objeto::Retrato(pieza) => {
                    pieza.color = !pieza.color;
                    pieza.color_personalizado = None;
                    pieza.color_cuello = None;
                    pieza.colores_terminal[0] = None;
                    if pieza.pincel == Pincel::Busto {
                        pieza.colores_terminal[1] = None;
                    }
                }
            }),
            KeyCode::Char('v') => self.editar(|o| {
                if let Objeto::Casa(c) = o {
                    c.ventanas = match c.ventanas {
                        Ventanas::Chicas => Ventanas::Grandes,
                        Ventanas::Grandes => Ventanas::Chicas,
                    };
                }
            }),
            _ => {}
        }
        false
    }

    fn seleccionar_capa(&mut self, arriba: bool) {
        if let Some(ultima) = self.escena.objetos.len().checked_sub(1) {
            self.seleccion = Some(self.seleccion.map_or(ultima, |i| {
                if arriba {
                    (i + 1).min(ultima)
                } else {
                    i.saturating_sub(1)
                }
            }));
        }
    }

    fn mover(&mut self, dx: i16, dy: i16) {
        if self.seleccion.is_some() {
            self.editar_limites(|c| {
                c.x = c.x.saturating_add_signed(dx);
                c.y = c.y.saturating_add(dy);
            });
        } else {
            self.cursor.0 = self
                .cursor
                .0
                .saturating_add_signed(dx)
                .min(self.escena.ancho - 1);
            self.cursor.1 = self
                .cursor
                .1
                .saturating_add_signed(dy)
                .min(self.escena.alto - 1);
        }
    }

    fn mouse(&mut self, evento: crossterm::event::MouseEvent) {
        self.cancelar_salida();
        if matches!(
            evento.kind,
            MouseEventKind::Down(MouseButton::Left | MouseButton::Right)
        ) {
            self.cerrar_arrastre();
            let antes = self.capturar();
            self.procesar_mouse(evento);
            if self.arrastre.is_some() || self.panel_color().is_some_and(DialogoColor::arrastrando)
            {
                self.antes_del_arrastre = Some(antes);
            } else {
                self.registrar_cambio(antes);
            }
        } else {
            self.procesar_mouse(evento);
            if matches!(
                evento.kind,
                MouseEventKind::Up(MouseButton::Left | MouseButton::Right)
            ) {
                self.cerrar_arrastre();
            }
        }
    }

    fn boton_ayuda(pantalla: Rect) -> Rect {
        Rect::new(
            pantalla.right().saturating_sub(3),
            pantalla.y,
            pantalla.width.min(3),
            1,
        )
    }

    fn alternar_ayuda(&mut self) {
        self.ayuda_activa = !self.ayuda_activa;
        self.estado = if self.ayuda_activa {
            "Ayuda activa. Hacé clic en un control para ver qué hace.".into()
        } else {
            String::new()
        };
    }

    fn ayuda_en(&self, pos: ratatui::layout::Position) -> &'static str {
        if self.area_color.contains(pos) {
            return self
                .panel_color()
                .map_or("Opciones del pincel activo.", |panel| {
                    panel.ayuda_en(self.area_paleta(), pos)
                });
        }
        if self.pinceles.contiene(pos) {
            return "Pinceles. Elegí una ranura con 1–4 y hacé clic para asignarle un pincel.";
        }
        if self.area_capas.contains(pos) {
            return "Capas. Seleccioná una pieza. RePág y AvPág cambian su orden.";
        }
        if let Some(etiqueta) = self
            .etiquetas
            .iter()
            .flatten()
            .find(|e| e.ancla.contains(pos))
        {
            return etiqueta.control.ayuda();
        }
        if self.area.contains(pos) {
            "Lienzo. Seleccioná, mové o pintá según el pincel activo."
        } else {
            "Hacé clic en un botón, etiqueta o panel para ver qué hace."
        }
    }

    fn procesar_mouse(&mut self, evento: crossterm::event::MouseEvent) {
        if let Some(dialogo) = &mut self.archivo {
            if matches!(
                evento.kind,
                MouseEventKind::Down(MouseButton::Left)
                    | MouseEventKind::ScrollUp
                    | MouseEventKind::ScrollDown
            ) {
                let resultado = dialogo.mouse(evento, self.pantalla);
                self.confirmar_archivo(resultado);
            }
            return;
        }
        if evento.kind == MouseEventKind::Up(MouseButton::Left)
            && let Some(Arrastre::Variante {
                control: control @ (Control::Nariz | Control::Bigote | Control::Barba),
                inicio,
                movido: false,
                ..
            }) = self.arrastre
            && evento.row == inicio
        {
            self.variar_control(control, 1);
        }
        if self.nuevo.is_some() || self.area.is_empty() {
            return;
        }
        let pos = ratatui::layout::Position::new(evento.column, evento.row);
        if evento.kind == MouseEventKind::Down(MouseButton::Left) {
            if Self::boton_ayuda(self.pantalla).contains(pos) {
                self.alternar_ayuda();
                return;
            }
            if self.ayuda_activa {
                self.estado = self.ayuda_en(pos).into();
                self.ayuda_activa = false;
                return;
            }
        }
        if self.colores
            && self
                .panel_color()
                .is_some_and(DialogoColor::esperando_muestra)
            && self.area.contains(pos)
            && let MouseEventKind::Down(boton @ (MouseButton::Left | MouseButton::Right)) =
                evento.kind
        {
            if boton == MouseButton::Left {
                let x = pos.x - self.area.x + self.origen.0;
                let y = pos.y - self.area.y + self.origen.1;
                let estilo = self.escena.rasterizar().celda(x, y).estilo;
                if self
                    .panel_color_mut()
                    .is_some_and(|panel| panel.tomar_muestra(estilo))
                {
                    self.aplicar_color();
                    self.estado.clear();
                } else {
                    self.estado =
                        "La celda no tiene un color de fondo que copiar a ese canal.".into();
                }
            } else if let Some(panel) = self.panel_color_mut() {
                panel.cancelar_muestra();
                self.estado.clear();
            }
            return;
        }
        if self.arrastre.is_none() {
            if self.retocando_caracter()
                && !self.panel_color().is_some_and(DialogoColor::arrastrando)
                && self.selector_caracter.mouse(evento, self.area_color)
            {
                self.foco_color = false;
                self.estado.clear();
                return;
            }
            if self.pinceles.actual() == PincelEditor::PincelSombra && self.area_color.contains(pos)
            {
                self.selector_sombra.mouse(evento, self.area_color);
                return;
            }
            if self.area_color.contains(pos)
                || self.panel_color().is_some_and(DialogoColor::arrastrando)
            {
                if matches!(
                    evento.kind,
                    MouseEventKind::Down(MouseButton::Left | MouseButton::Right)
                ) {
                    self.foco_color = true;
                }
                let area = self.area_paleta();
                if let Some(dialogo) = self.panel_color_mut() {
                    if let Some(tecla) = dialogo.mouse(evento, area) {
                        self.tecla_color(tecla);
                    } else {
                        if dialogo.esperando_muestra() {
                            self.estado = "Cuentagotas activo. Hacé clic en el lienzo.".into();
                        } else {
                            self.aplicar_color();
                        }
                    }
                }
                return;
            }
            if matches!(evento.kind, MouseEventKind::Down(_)) {
                self.foco_color = false;
            }
            if self.pinceles.mouse(evento) {
                return;
            }
            if self.area_capas.contains(pos) {
                let (inicio, visibles) = self.filas_capas(self.area_capas);
                match evento.kind {
                    MouseEventKind::ScrollUp => self.seleccionar_capa(true),
                    MouseEventKind::ScrollDown => self.seleccionar_capa(false),
                    MouseEventKind::Down(MouseButton::Left) if evento.row > self.area_capas.y => {
                        let fila = usize::from(evento.row - self.area_capas.y - 1);
                        if fila < visibles
                            && let Some(i) =
                                self.escena.objetos.len().checked_sub(inicio + fila + 1)
                        {
                            self.seleccion = Some(i);
                        }
                    }
                    _ => {}
                }
                return;
            }
        }
        if evento.kind == MouseEventKind::Down(MouseButton::Left)
            && let Some(etiqueta) = self.etiquetas.iter().flatten().find(|e| {
                e.ancla
                    .contains(ratatui::layout::Position::new(evento.column, evento.row))
            })
        {
            if etiqueta.control == Control::Malla {
                self.variar_control(Control::Malla, 1);
                return;
            }
            self.arrastre =
                if let Control::Estirar(rasgo) | Control::Mover(rasgo) = etiqueta.control {
                    let mover = matches!(etiqueta.control, Control::Mover(_));
                    self.seleccion.and_then(|i| {
                        let Objeto::Retrato(pieza) = &self.escena.objetos[i] else {
                            return None;
                        };
                        Some(Arrastre::EstirarRasgo {
                            rasgo,
                            mover,
                            inicial: if mover {
                                pieza.desplazamiento_rasgo(rasgo)
                            } else {
                                pieza.ajuste_de(rasgo)
                            },
                            origen: (evento.column, evento.row),
                        })
                    })
                } else {
                    Some(Arrastre::Variante {
                        control: etiqueta.control,
                        inicio: evento.row,
                        ultima_fila: evento.row,
                        movido: false,
                    })
                };
            return;
        }
        if let Some(Arrastre::EstirarRasgo {
            rasgo,
            mover,
            inicial,
            origen,
        }) = self.arrastre
        {
            if evento.kind == MouseEventKind::Drag(MouseButton::Left) {
                let dx = i32::from(evento.column) - i32::from(origen.0);
                let dy = i32::from(evento.row) - i32::from(origen.1);
                self.editar(|objeto| {
                    if let Objeto::Retrato(pieza) = objeto {
                        if mover {
                            pieza.mover_rasgo(
                                rasgo,
                                i32::from(inicial.0) + dx,
                                i32::from(inicial.1) + dy,
                            );
                        } else {
                            pieza.ajustar_rasgo(rasgo, inicial, dx, dy);
                        }
                    }
                });
            }
            return;
        }
        if let Some(Arrastre::Variante {
            control,
            inicio,
            ultima_fila,
            ..
        }) = self.arrastre
        {
            if evento.kind == MouseEventKind::Drag(MouseButton::Left) {
                let pasos = i32::from(evento.row) - i32::from(ultima_fila);
                if pasos != 0 {
                    self.variar_control(control, pasos);
                    self.arrastre = Some(Arrastre::Variante {
                        control,
                        inicio,
                        ultima_fila: evento.row,
                        movido: true,
                    });
                }
            }
            return;
        }
        let dentro = self
            .area
            .contains(ratatui::layout::Position::new(evento.column, evento.row));
        let x =
            evento.column.clamp(self.area.x, self.area.right() - 1) - self.area.x + self.origen.0;
        let y = evento.row.clamp(self.area.y, self.area.bottom() - 1) - self.area.y + self.origen.1;
        if self.retocando() {
            self.pintar_con_mouse(evento, dentro, (x, y));
            return;
        }
        match evento.kind {
            MouseEventKind::Down(boton @ (MouseButton::Left | MouseButton::Right)) if dentro => {
                self.cursor = (x, y);
                let seleccion = self.seleccion.map(|i| &self.escena.objetos[i]);
                let forzar = boton == MouseButton::Right
                    || evento.modifiers.contains(event::KeyModifiers::SHIFT);
                if let Some(objeto) = seleccion {
                    let visible = objeto.limites_visibles(self.escena.ancho, self.escena.alto);
                    if visible.esquina(x, y) && (visible.tiene_tiradores() || forzar) {
                        let inicial = objeto.limites();
                        let izquierda = x != visible.x + visible.ancho - 1;
                        let arriba = y as i16 != visible.y + visible.alto as i16 - 1;
                        let borde_x = if izquierda {
                            inicial.x
                        } else {
                            inicial.x + inicial.ancho - 1
                        };
                        let borde_y = if arriba {
                            inicial.y
                        } else {
                            inicial.y + inicial.alto as i16 - 1
                        };
                        self.arrastre = Some(Arrastre::Redimensionar {
                            inicial,
                            desfase: (borde_x as i16 - x as i16, borde_y - y as i16),
                            izquierda,
                            arriba,
                        });
                        return;
                    }
                }
                if boton == MouseButton::Right {
                    return;
                }
                if !seleccion.is_some_and(|o| !o.limites().tiene_tiradores() && o.contiene(x, y)) {
                    self.seleccion = self.escena.objetos.iter().rposition(|o| o.contiene(x, y));
                }
                self.arrastre = self.seleccion.map(|i| {
                    let c = self.escena.objetos[i].limites();
                    Arrastre::Mover(x - c.x, y as i16 - c.y)
                });
            }
            MouseEventKind::Drag(MouseButton::Left | MouseButton::Right) => match self.arrastre {
                Some(Arrastre::Mover(dx, dy)) => {
                    self.editar_limites(|c| {
                        c.x = x.saturating_sub(dx);
                        c.y = y as i16 - dy;
                    });
                }
                Some(Arrastre::Redimensionar {
                    inicial,
                    desfase,
                    izquierda,
                    arriba,
                }) => {
                    let Some(i) = self.seleccion else { return };
                    let (min_ancho, min_alto) = self.escena.objetos[i].minimo();
                    self.editar_limites(|c| {
                        let (x, ancho) = redimensionar_eje(
                            inicial.x as i16,
                            inicial.ancho,
                            (x as i16 + desfase.0).max(0),
                            izquierda,
                            min_ancho,
                        );
                        (c.x, c.ancho) = (x as u16, ancho);
                        (c.y, c.alto) = redimensionar_eje(
                            inicial.y,
                            inicial.alto,
                            y as i16 + desfase.1,
                            arriba,
                            min_alto,
                        );
                    });
                }
                Some(
                    Arrastre::Variante { .. }
                    | Arrastre::EstirarRasgo { .. }
                    | Arrastre::Pintar { .. },
                )
                | None => {}
            },
            _ => {}
        }
    }

    fn retoque_trazo(&mut self, boton: MouseButton, x: u16, y: u16) -> Option<RetoqueTrazo> {
        use PincelEditor::{Glifos, PincelArrastre, PincelColor, PincelGlifo, PincelSombra};
        let borrar = boton == MouseButton::Right;
        match self.pinceles.actual() {
            PincelSombra => Some(RetoqueTrazo::Sombra(TrazoSombra::nuevo(
                self.selector_sombra,
                borrar,
            ))),
            PincelGlifo | Glifos if borrar => Some(RetoqueTrazo::BorrarGlifo),
            PincelGlifo | Glifos => match self.selector_caracter.elegido() {
                Some(glifo) => Some(RetoqueTrazo::Glifo(glifo, self.color_caracter.tinta())),
                None => {
                    self.estado = "Elegí un carácter Unicode o ASCII.".into();
                    None
                }
            },
            PincelColor | PincelArrastre if borrar => Some(RetoqueTrazo::BorrarColor),
            PincelColor => {
                let tinta = self.paleta_retoque.tinta();
                if tinta == Tinta::default() {
                    self.estado = "Elegí un color de glifo o de fondo en la paleta.".into();
                    return None;
                }
                Some(RetoqueTrazo::Color(tinta))
            }
            PincelArrastre => {
                let estilo = self.escena.rasterizar().celda(x, y).estilo;
                Some(RetoqueTrazo::Color(Tinta {
                    frente: Some(estilo.frente),
                    terminal_frente: estilo.terminal_frente,
                    terminal_fondo: estilo.terminal_fondo,
                    fondo: estilo.fondo,
                    sin_fondo: estilo.fondo.is_none(),
                }))
            }
            _ => None,
        }
    }

    fn pintar_con_mouse(&mut self, evento: event::MouseEvent, dentro: bool, (x, y): (u16, u16)) {
        if !dentro {
            return;
        }
        if let MouseEventKind::Down(boton @ (MouseButton::Left | MouseButton::Right)) = evento.kind
        {
            let destino = if self.pinceles.actual() == PincelEditor::Glifos {
                DestinoPintura::Lienzo
            } else {
                if boton == MouseButton::Left
                    && (self.seleccion.is_none() || evento.modifiers.contains(KeyModifiers::SHIFT))
                {
                    self.seleccion = self.escena.objetos.iter().rposition(|o| o.contiene(x, y));
                    return;
                }
                let Some(indice) = self.seleccion else { return };
                DestinoPintura::Objeto {
                    indice,
                    celdas: self.escena.objetos[indice]
                        .celdas_dibujadas(self.escena.ancho, self.escena.alto),
                }
            };
            let Some(retoque) = self.retoque_trazo(boton, x, y) else {
                return;
            };
            self.arrastre = Some(Arrastre::Pintar {
                boton,
                retoque,
                destino,
                anterior: (x, y),
            });
        }

        let muestrear = self.pinceles.actual() == PincelEditor::PincelArrastre;
        let Some(Arrastre::Pintar {
            boton,
            retoque,
            destino,
            anterior,
        }) = &mut self.arrastre
        else {
            return;
        };
        if evento.kind != MouseEventKind::Down(*boton)
            && evento.kind != MouseEventKind::Drag(*boton)
        {
            return;
        }
        let solo_arrastre = muestrear && *boton == MouseButton::Left;
        if solo_arrastre && *anterior == (x, y) {
            return;
        }
        let (ax, ay) = (i32::from(anterior.0), i32::from(anterior.1));
        let (dx, dy) = (i32::from(x) - ax, i32::from(y) - ay);
        let pasos = dx.abs().max(dy.abs()).max(1);
        for paso in i32::from(solo_arrastre)..=pasos {
            let x = (ax + dx * paso / pasos) as u16;
            let y = (ay + dy * paso / pasos) as u16;
            match destino {
                DestinoPintura::Objeto { indice, celdas } => {
                    retoque.aplicar(&mut self.escena.objetos[*indice], celdas, x, y);
                }
                DestinoPintura::Lienzo => match *retoque {
                    RetoqueTrazo::Glifo(glifo, tinta) => {
                        self.escena.pintar_glifo_lienzo(x, y, glifo, tinta);
                    }
                    RetoqueTrazo::BorrarGlifo => self.escena.borrar_glifo_lienzo(x, y),
                    _ => unreachable!("Glifos solo pinta o borra glifos"),
                },
            }
        }
        *anterior = (x, y);
    }

    fn dibujar(&mut self, f: &mut Frame<'_>) {
        let area = f.area();
        self.pantalla = area;
        if self.colores
            && (self.seleccion_color != self.seleccion || self.pelo_color != self.pelo_de_cabeza())
        {
            self.actualizar_editor_color();
        }
        self.area_color = Rect::ZERO;
        self.area_capas = Rect::ZERO;
        self.etiquetas = [None; MAX_ETIQUETAS];
        if area.width < 24 || area.height < 8 {
            self.area = Rect::ZERO;
            f.render_widget(Paragraph::new("Ampliá la terminal (mínimo 24 × 8)."), area);
            return;
        }
        let objeto = self.seleccion.map(|i| &self.escena.objetos[i]);
        let ojo_seleccionado = match objeto {
            Some(Objeto::Retrato(pieza)) => pieza.posicion_ojo(self.escena.ancho),
            _ => None,
        };
        let seleccionado = objeto.map(|o| o.limites_visibles(self.escena.ancho, self.escena.alto));
        let editar_con_mouse = !self.retocando();
        let detalle = objeto.map_or_else(
            || "Sin selección".into(),
            |objeto| {
                let c = objeto.limites();
                let variante = match objeto {
                    Objeto::Casa(c) => format!(
                        "{:?} / {:?} / ventanas {:?}",
                        c.techo, c.material, c.ventanas
                    ),
                    Objeto::Retrato(p) => {
                        if p.pincel == Pincel::Cabeza {
                            format!(
                                "{}{} · Nariz {} · Pupila {} · {}",
                                p.nombre_forma(),
                                if p.cofia && p.admite_cofia() {
                                    " con cofia"
                                } else {
                                    ""
                                },
                                p.coordenada_nariz().map_or_else(
                                    || "sin dibujo".into(),
                                    |(x, y)| format!("({x},{y})")
                                ),
                                p.glifo_pupila(),
                                p.color_base().hex()
                            )
                        } else {
                            format!("{} · {}", p.nombre_forma(), p.color_base().hex())
                        }
                    }
                };
                format!("{} · {}×{} · {variante}", objeto.nombre(), c.ancho, c.alto)
            },
        );
        let titulo = format!(
            "{} · {}×{} · {detalle}",
            self.escena.destino.nombre(),
            self.escena.ancho,
            self.escena.alto
        );
        f.render_widget(
            Paragraph::new(titulo).style(Style::default().fg(Color::Cyan)),
            Rect::new(0, 0, area.width - 3, 1),
        );
        let alto = area.height - 4;
        let ancho_pinceles = if self.pinceles.abierto && area.width >= 42 {
            18
        } else {
            0
        };
        let ancho_panel = if (self.colores || self.capas) && area.width - ancho_pinceles >= 48 {
            (area.width / 3).clamp(24, 42)
        } else {
            0
        };
        let espacio = Rect::new(
            ancho_pinceles,
            1,
            area.width - ancho_pinceles - ancho_panel,
            alto,
        );
        let panel = Rect::new(espacio.right(), espacio.y, ancho_panel, alto);
        if ancho_panel > 0 {
            let reserva_capas = if self.capas && alto >= 12 { 3 } else { 0 };
            let alto_color = if self.colores && alto >= 9 {
                let maximo = if self.pinceles.actual() == PincelEditor::PincelSombra {
                    20
                } else {
                    17
                };
                (alto - reserva_capas).min(maximo)
            } else {
                0
            };
            let alto_capas = if self.capas && alto - alto_color >= 3 {
                alto - alto_color
            } else {
                0
            };
            if alto_capas > 0 {
                self.area_capas = Rect::new(panel.x, panel.y, panel.width, alto_capas);
            }
            if alto_color > 0 {
                self.area_color = Rect::new(panel.x, panel.y + alto_capas, panel.width, alto_color);
            }
        }
        let marco = Rect::new(
            espacio.x,
            espacio.y,
            espacio.width.min(self.escena.ancho + 2),
            espacio.height.min(self.escena.alto + 2),
        );
        self.area = Rect::new(marco.x + 1, marco.y + 1, marco.width - 2, marco.height - 2);
        if self.arrastre.is_none() {
            let foco = seleccionado.map_or(self.cursor, |c| (c.x, c.y.max(0) as u16));
            self.origen = (
                encuadrar(self.origen.0, foco.0, self.area.width, self.escena.ancho),
                encuadrar(self.origen.1, foco.1, self.area.height, self.escena.alto),
            );
        }
        let mut bordes = Borders::NONE;
        if self.origen.0 == 0 {
            bordes |= Borders::LEFT;
        }
        if self.origen.1 == 0 {
            bordes |= Borders::TOP;
        }
        if self.origen.0 + self.area.width == self.escena.ancho {
            bordes |= Borders::RIGHT;
        }
        if self.origen.1 + self.area.height == self.escena.alto {
            bordes |= Borders::BOTTOM;
        }
        let mut bloque = Block::default().borders(bordes);
        if marco.width >= 10 && bordes.contains(Borders::TOP) {
            bloque = bloque.title(" Lienzo ");
        }
        f.render_widget(bloque, marco);
        let lienzo = self.escena.rasterizar();
        for dy in 0..self.area.height {
            for dx in 0..self.area.width {
                let (x, y) = (self.origen.0 + dx, self.origen.1 + dy);
                let celda = lienzo.celda(x, y);
                let destino = &mut f.buffer_mut()[(self.area.x + dx, self.area.y + dy)];
                let estilo = celda.estilo;
                destino
                    .set_char(celda.glifo)
                    .set_fg(estilo.frente_terminal());
                destino.set_bg(estilo.fondo_terminal());
                if let Some(c) = seleccionado.filter(|c| c.esquina(x, y)) {
                    let es_ojo = ojo_seleccionado.is_some_and(|(ox, oy)| {
                        oy == y as i16
                            && (ox..ox + 2).contains(&x)
                            && estilo.fondo == Some(Rgb::NEGRO)
                    });
                    if c.tiene_tiradores() && !es_ojo && editar_con_mouse {
                        destino.set_char('◆').set_fg(Color::Cyan);
                    } else {
                        destino.set_style(Style::default().add_modifier(Modifier::UNDERLINED));
                    }
                } else if seleccionado.is_none() && (x, y) == self.cursor {
                    destino.set_style(Style::default().add_modifier(Modifier::REVERSED));
                    if celda.glifo == ' ' {
                        destino.set_char('.');
                    }
                }
            }
        }
        if let (Some(objeto), Some(visible)) = (objeto, seleccionado)
            && self.nuevo.is_none()
            && editar_con_mouse
        {
            self.etiquetas =
                etiquetas::distribuir(objeto, visible, espacio, self.area, self.origen);
            for etiqueta in self.etiquetas.iter().flatten() {
                let mut area = etiqueta.ancla;
                if let Some(Arrastre::Variante {
                    control,
                    inicio,
                    ultima_fila,
                    ..
                }) = self.arrastre
                    && etiqueta.control == control
                {
                    let y = i32::from(area.y) + i32::from(ultima_fila) - i32::from(inicio);
                    area.y = y.clamp(i32::from(espacio.y), i32::from(espacio.bottom() - 1)) as u16;
                }
                if let Some(Arrastre::EstirarRasgo {
                    rasgo,
                    mover,
                    inicial,
                    ..
                }) = self.arrastre
                    && etiqueta.control
                        == if mover {
                            Control::Mover(rasgo)
                        } else {
                            Control::Estirar(rasgo)
                        }
                    && let Objeto::Retrato(pieza) = objeto
                {
                    let (x, y) = if mover {
                        pieza.desplazamiento_rasgo(rasgo)
                    } else {
                        pieza.ajuste_de(rasgo)
                    };
                    area.x = area
                        .x
                        .saturating_add_signed(x - inicial.0)
                        .clamp(espacio.x, espacio.right() - area.width);
                    area.y = area
                        .y
                        .saturating_add_signed(y - inicial.1)
                        .clamp(espacio.y, espacio.bottom() - 1);
                }
                f.render_widget(
                    Paragraph::new(etiqueta.control.nombre()).style(
                        if matches!(etiqueta.control, Control::Estirar(_)) {
                            Style::default().fg(Color::Blue).bg(Color::Yellow)
                        } else if matches!(etiqueta.control, Control::Mover(_)) {
                            Style::default().fg(Color::Black).bg(Color::LightGreen)
                        } else if etiqueta.control == Control::Malla
                            && matches!(objeto, Objeto::Retrato(pieza) if pieza.cofia)
                        {
                            Style::default()
                                .fg(Color::Black)
                                .bg(Color::Cyan)
                                .add_modifier(Modifier::BOLD)
                        } else {
                            Style::default().fg(Color::Black).bg(Color::LightBlue)
                        },
                    ),
                    area,
                );
            }
        }
        let estado = format!(
            "{}{}",
            if self.modificado() { "* " } else { "" },
            if self.estado.is_empty() {
                "N ayuda"
            } else {
                &self.estado
            }
        );
        let filas_estado = unicode_width::UnicodeWidthStr::width(estado.as_str())
            .div_ceil(usize::from(area.width))
            .clamp(1, 3) as u16;
        let area_estado = Rect::new(0, area.height - filas_estado, area.width, filas_estado);
        f.render_widget(Clear, area_estado);
        f.render_widget(
            Paragraph::new(estado).wrap(Wrap { trim: false }),
            area_estado,
        );
        if self.pinceles.abierto {
            self.pinceles
                .dibujar(f, Rect::new(0, espacio.y, ancho_pinceles, alto));
        }
        if !self.area_capas.is_empty() {
            self.dibujar_capas(f, self.area_capas);
        }
        if !self.area_color.is_empty() {
            if self.retocando_caracter() {
                self.selector_caracter.dibujar(f, self.area_color);
                if self.selector_caracter.usa_color() {
                    self.color_caracter
                        .dibujar(f, self.area_paleta(), &self.estado);
                }
            } else if self.pinceles.actual() == PincelEditor::PincelSombra {
                self.selector_sombra.dibujar(f, self.area_color);
            } else if self.pinceles.actual() == PincelEditor::PincelArrastre {
                f.render_widget(
                    Paragraph::new("Hacé clic en el lienzo para tomar los colores y arrastrá para aplicarlos a la pieza seleccionada.")
                        .wrap(Wrap { trim: true })
                        .block(Block::default().borders(Borders::ALL).title(" PincelArrastre ")),
                    self.area_color,
                );
            } else if let Some(dialogo) = self.panel_color() {
                dialogo.dibujar(f, self.area_color, &self.estado);
            } else {
                f.render_widget(
                    Paragraph::new("Seleccioná un retrato.")
                        .block(Block::default().borders(Borders::ALL).title(" Color ")),
                    self.area_color,
                );
            }
        }
        if self.colores && self.area_color.is_empty()
            || self.capas && self.area_capas.is_empty()
            || self.pinceles.abierto && ancho_pinceles == 0
        {
            f.render_widget(
                Paragraph::new("Ampliá la terminal para ver los paneles abiertos."),
                Rect::new(0, area.height - 1, area.width, 1),
            );
        }
        let boton = Self::boton_ayuda(area);
        f.render_widget(Clear, boton);
        let estilo = if self.ayuda_activa {
            Style::default().fg(Color::Black).bg(Color::LightBlue)
        } else {
            Style::default().fg(Color::LightBlue)
        };
        f.render_widget(Paragraph::new("[?]").style(estilo), boton);
        if let Some(nuevo) = &self.nuevo {
            nuevo.dibujar(f, &self.estado);
        }
        if let Some(archivo) = &mut self.archivo {
            archivo.dibujar(f, &self.estado);
        }
        if let Some(inicio) = self.guia {
            ayuda::dibujar(f, inicio, self.mantener_guia);
        }
    }

    fn filas_capas(&self, area: Rect) -> (usize, usize) {
        let visibles = usize::from(area.height.saturating_sub(2));
        let fila = self
            .seleccion
            .map_or(0, |i| self.escena.objetos.len() - i - 1);
        ((fila + 1).saturating_sub(visibles), visibles)
    }

    fn dibujar_capas(&self, f: &mut Frame<'_>, area: Rect) {
        let bloque = Block::default()
            .borders(Borders::ALL)
            .title(" Capas · frente arriba ");
        let (inicio, visibles) = self.filas_capas(area);
        let total = self.escena.objetos.len();
        let mut lineas = Vec::new();
        for (i, objeto) in self
            .escena
            .objetos
            .iter()
            .enumerate()
            .rev()
            .skip(inicio)
            .take(visibles)
        {
            let activo = self.seleccion == Some(i);
            let prefijo = if activo { "›" } else { " " };
            let estilo = if activo {
                Style::default().fg(Color::Cyan)
            } else {
                Style::default()
            };
            lineas.push(ratatui::text::Line::styled(
                format!("{prefijo} {} {}", i + 1, objeto.nombre()),
                estilo,
            ));
        }
        if total == 0 {
            lineas.push("Lienzo vacío".into());
        }
        f.render_widget(Clear, area);
        f.render_widget(Paragraph::new(lineas).block(bloque), area);
    }
}

fn tecla_direccion(tecla: KeyCode) -> KeyCode {
    match tecla {
        KeyCode::Char('a' | 'A') => KeyCode::Left,
        KeyCode::Char('s' | 'S') => KeyCode::Down,
        KeyCode::Char('d' | 'D') => KeyCode::Right,
        KeyCode::Char('w' | 'W') => KeyCode::Up,
        otra => otra,
    }
}

fn encuadrar(origen: u16, foco: u16, visible: u16, lado: u16) -> u16 {
    origen
        .max(foco.saturating_sub(visible.saturating_sub(1)))
        .min(foco)
        .min(lado - visible)
}

fn redimensionar_eje(
    inicio: i16,
    medida: u16,
    puntero: i16,
    desde_inicio: bool,
    minimo: u16,
) -> (i16, u16) {
    if desde_inicio {
        let fin = inicio + medida as i16;
        let inicio = puntero.min(fin - minimo as i16);
        (inicio, (fin - inicio) as u16)
    } else {
        (inicio, (puntero + 1 - inicio).max(minimo as i16) as u16)
    }
}

fn rgb(Rgb(r, g, b): Rgb) -> Color {
    Color::Rgb(r, g, b)
}

fn extension_exportacion(destino: Destino) -> &'static str {
    match destino {
        Destino::Lugar => "arte.ron",
        Destino::Retrato => "retrato.ron",
    }
}

fn ruta_exportacion(ruta: &Path, destino: Destino) -> PathBuf {
    ruta.with_extension(extension_exportacion(destino))
}

fn ruta_con_ascii(ruta: &Path) -> PathBuf {
    let Some(nombre) = ruta.file_name().and_then(|n| n.to_str()) else {
        return ruta.to_path_buf();
    };
    let minusculas = nombre.to_ascii_lowercase();
    if minusculas.ends_with(".ascii.ron") {
        return ruta.to_path_buf();
    }
    if minusculas.ends_with(".ron") {
        let nuevo = format!("{}.ascii.ron", &nombre[..nombre.len() - 4]);
        return ruta.with_file_name(nuevo);
    }
    ruta.to_path_buf()
}

fn ejecutar() -> io::Result<()> {
    let mut args = std::env::args_os().skip(1);
    let primera = args.next();
    if primera.as_deref() == Some(std::ffi::OsStr::new("--help")) {
        println!(
            "ascii-art-editor [PROYECTO | FORMA.ansi]\n\
             ascii-art-editor --exportar PROYECTO [SALIDA]\n\
             ascii-art-editor --exportar-actor PROYECTO ACTOR.ron\n\
             ascii-art-editor --listar-formas\n\
             ascii-art-editor --componer RECETA.json PROYECTO.ascii.ron\n\
             ascii-art-editor --nueva-forma ANCHO ALTO [FORMA.ansi]"
        );
        return Ok(());
    }
    retrato::cargar_catalogo()?;
    if primera.as_deref() == Some(std::ffi::OsStr::new("--listar-formas")) {
        if args.next().is_some() {
            return Err(argumento("--listar-formas no recibe argumentos."));
        }
        for pincel in [
            Pincel::Busto,
            Pincel::Cabeza,
            Pincel::Pelo,
            Pincel::Sombrero,
        ] {
            pincel.listar_formas();
        }
        return Ok(());
    }
    if primera.as_deref() == Some(std::ffi::OsStr::new("--componer")) {
        let entrada = args
            .next()
            .map(PathBuf::from)
            .ok_or_else(|| argumento("Falta RECETA.json."))?;
        let salida = args
            .next()
            .map(PathBuf::from)
            .ok_or_else(|| argumento("Falta PROYECTO.ascii.ron."))?;
        if args.next().is_some() {
            return Err(argumento("Demasiados argumentos."));
        }
        return receta::componer(&entrada, &salida);
    }
    let exportar_actor = primera.as_deref() == Some(std::ffi::OsStr::new("--exportar-actor"));
    if exportar_actor || primera.as_deref() == Some(std::ffi::OsStr::new("--exportar")) {
        let entrada = args
            .next()
            .map(PathBuf::from)
            .ok_or_else(|| argumento("Falta PROYECTO."))?;
        let escena = Editor::leer_escena(&entrada)?;
        let salida = match args.next() {
            Some(salida) => PathBuf::from(salida),
            None if exportar_actor => return Err(argumento("Falta ACTOR.ron.")),
            None => ruta_exportacion(&entrada, escena.destino),
        };
        if args.next().is_some() {
            return Err(argumento("Demasiados argumentos."));
        }
        if exportar_actor {
            return actor_ron::exportar(&escena, &salida).map(|_| ());
        }
        return exportar(&escena, &entrada, &salida);
    }
    let mut editor = if primera.as_deref() == Some(std::ffi::OsStr::new("--nueva-forma")) {
        let dimension = |valor: Option<std::ffi::OsString>| {
            valor
                .and_then(|s| s.to_str()?.parse::<u16>().ok())
                .filter(|n| (1..=escena::MAX_LADO).contains(n))
                .ok_or_else(|| argumento("Indicá el ancho y el alto de la forma entre 1 y 200."))
        };
        let ancho = dimension(args.next())?;
        let alto = dimension(args.next())?;
        let ruta = args
            .next()
            .map_or_else(|| PathBuf::from("forma.ansi"), PathBuf::from);
        if !ansi::es_ansi(&ruta) {
            return Err(argumento(
                "Usá la extensión .ansi o .ans para la forma nueva.",
            ));
        }
        Editor::con_escena(ruta, Editor::escena_ansi(ansi::Arte::vacio(ancho, alto))?)
    } else {
        match primera {
            Some(ruta) => Editor::abrir(PathBuf::from(ruta))?,
            None => Editor::vacio()?,
        }
    };
    if args.next().is_some() {
        return Err(argumento("Usá --help para ver los argumentos."));
    }
    let pantalla = Pantalla::abrir()?;
    editor.mantener_guia = pantalla.teclado_mejorado;
    let mut consola = Terminal::new(CrosstermBackend::new(io::stdout()))?;
    loop {
        consola.draw(|f| editor.dibujar(f))?;
        loop {
            match event::read()? {
                Event::Key(k) if editor.tecla_guia(k) => break,
                Event::Mouse(_) if editor.guia.is_some() => break,
                Event::Key(k) if matches!(k.kind, KeyEventKind::Press | KeyEventKind::Repeat) => {
                    if k.kind == KeyEventKind::Repeat
                        && !matches!(
                            k.code,
                            KeyCode::Left
                                | KeyCode::Right
                                | KeyCode::Up
                                | KeyCode::Down
                                | KeyCode::Char(
                                    '+' | '='
                                        | '-'
                                        | '['
                                        | ']'
                                        | 'w'
                                        | 'a'
                                        | 's'
                                        | 'd'
                                        | 'W'
                                        | 'A'
                                        | 'S'
                                        | 'D'
                                )
                        )
                    {
                        continue;
                    }
                    if editor.tecla_terminal(k) {
                        consola.show_cursor()?;
                        return Ok(());
                    }
                    break;
                }
                Event::Mouse(m) if !matches!(m.kind, MouseEventKind::Moved) => {
                    editor.mouse(m);
                    break;
                }
                Event::Resize(..) => {
                    editor.cerrar_arrastre();
                    break;
                }
                _ => {}
            }
        }
    }
}

fn exportar(escena: &Escena, proyecto: &Path, salida: &Path) -> io::Result<()> {
    if actor_ron::es_destino_actor(salida) {
        return actor_ron::exportar(escena, salida).map(|_| ());
    }
    if salida == proyecto
        || std::fs::canonicalize(proyecto)
            .ok()
            .is_some_and(|p| std::fs::canonicalize(salida).ok().as_ref() == Some(&p))
    {
        return Err(argumento(
            "La exportación y el proyecto deben ser archivos distintos.",
        ));
    }
    if ansi::es_ansi(salida) {
        ansi::escribir(salida, &escena.rasterizar(), escena.alto)
    } else {
        match std::fs::read_to_string(salida) {
            Ok(texto) => {
                let texto = texto.trim_start();
                if !texto.starts_with("arte:") && !texto.starts_with("retrato:") {
                    return Err(argumento(
                        "El destino contiene otro documento RON. Elegí otro archivo.",
                    ));
                }
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
        escena.exportar(salida)
    }
}

fn guardar_proyecto(escena: &Escena, ruta: &Path) -> io::Result<()> {
    match Escena::leer(ruta) {
        Ok(_) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) if error.kind() == io::ErrorKind::InvalidData => {
            return Err(argumento(
                "El archivo existente no es un proyecto del editor.",
            ));
        }
        Err(error) => return Err(error),
    }
    escena.guardar(ruta)
}

fn argumento(mensaje: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, mensaje)
}

fn main() -> std::process::ExitCode {
    match ejecutar() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Editor ASCII: {e}");
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use ratatui::backend::TestBackend;

    #[test]
    fn el_panel_del_busto_aplica_un_color_de_terminal() {
        let mut editor = Editor::vacio().unwrap();
        editor.agregar(editor.escena.pincel_retrato(Pincel::Busto));
        editor.actualizar_editor_color();
        let mut terminal = Terminal::new(TestBackend::new(100, 16)).unwrap();
        terminal.draw(|f| editor.dibujar(f)).unwrap();
        let area = editor.area_color;
        let buffer = terminal.backend().buffer();
        assert!((area.y..area.bottom()).any(|y| {
            color::ColorTerminal::TODOS
                .into_iter()
                .all(|color| (area.x..area.right()).any(|x| buffer[(x, y)].bg == color.color()))
        }));
        editor.foco_color = true;
        editor.tecla(KeyCode::End);
        let Objeto::Retrato(pieza) = &editor.escena.objetos[0] else {
            unreachable!();
        };
        let color = pieza.colores_terminal[0].unwrap();
        let dibujo = editor.escena.rasterizar();
        assert!((0..editor.escena.alto).any(|y| {
            (0..editor.escena.ancho)
                .any(|x| dibujo.celda(x, y).estilo.terminal_frente == Some(color))
        }));
    }

    #[test]
    fn la_guia_se_cierra_al_soltar_n_o_al_volver_a_pulsar() {
        let mut editor = Editor::vacio().unwrap();
        let tecla = KeyCode::Char('n');
        let pulsar = KeyEvent::new(tecla, KeyModifiers::NONE);
        editor.mantener_guia = true;
        assert!(editor.tecla_guia(pulsar));
        assert_eq!(editor.guia, Some(0));
        editor.tecla_guia(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
        assert_eq!(editor.guia, Some(1));
        editor.tecla_guia(KeyEvent::new_with_kind(
            tecla,
            KeyModifiers::NONE,
            KeyEventKind::Release,
        ));
        assert_eq!(editor.guia, None);
        editor.mantener_guia = false;
        editor.tecla_guia(pulsar);
        assert_eq!(editor.guia, Some(0));
        editor.tecla_guia(pulsar);
        assert_eq!(editor.guia, None);
    }

    #[test]
    fn glifos_dibuja_en_el_lienzo_vacio_y_borra_solo_la_capa_superior() {
        let mut editor = Editor::vacio().unwrap();
        let mut terminal = Terminal::new(TestBackend::new(112, 32)).unwrap();
        terminal.draw(|f| editor.dibujar(f)).unwrap();
        let mouse = |kind, column, row| event::MouseEvent {
            kind,
            column,
            row,
            modifiers: KeyModifiers::NONE,
        };
        let fila_glifos = (0..terminal.backend().buffer().area.height)
            .find(|&y| {
                let fila: String = (1..10)
                    .map(|x| terminal.backend().buffer()[(x, y)].symbol())
                    .collect();
                fila.starts_with("Glifos")
            })
            .unwrap();
        editor.mouse(mouse(
            MouseEventKind::Down(MouseButton::Left),
            2,
            fila_glifos,
        ));
        assert!(editor.pinceles.actual() == PincelEditor::Glifos);
        terminal.draw(|f| editor.dibujar(f)).unwrap();
        editor.tecla(KeyCode::Right);
        editor.tecla(KeyCode::Right);
        assert_eq!(editor.selector_caracter.elegido(), Some('▀'));

        let (x, y) = (editor.area.x, editor.area.y);
        editor.mouse(mouse(MouseEventKind::Down(MouseButton::Left), x, y));
        editor.mouse(mouse(MouseEventKind::Drag(MouseButton::Left), x + 3, y));
        editor.mouse(mouse(MouseEventKind::Up(MouseButton::Left), x + 3, y));
        assert!(editor.escena.objetos.is_empty());
        assert!((0..4).all(|i| editor.escena.rasterizar().celda(i, 0).glifo == '▀'));
        editor.recorrer_historial(false);
        assert!((0..4).all(|i| editor.escena.rasterizar().celda(i, 0).glifo == ' '));
        editor.recorrer_historial(true);

        let prefijo = std::env::temp_dir().join(format!("editor-glifos-{}", std::process::id()));
        let proyecto = prefijo.with_extension("ascii.ron");
        let exportado = prefijo.with_extension("ron");
        let ansi = prefijo.with_extension("ansi");
        editor.escena.guardar(&proyecto).unwrap();
        assert_eq!(Escena::leer(&proyecto).unwrap(), editor.escena);
        editor.escena.exportar(&exportado).unwrap();
        assert!(
            std::fs::read_to_string(&exportado)
                .unwrap()
                .contains("▀▀▀▀")
        );
        exportar(&editor.escena, &proyecto, &ansi).unwrap();
        assert_eq!(
            Editor::leer_escena(&ansi)
                .unwrap()
                .rasterizar()
                .celda(3, 0)
                .glifo,
            '▀'
        );
        for ruta in [proyecto, exportado, ansi] {
            std::fs::remove_file(ruta).unwrap();
        }

        let mut base = ansi::Arte::vacio(1, 1);
        base.filas[0][0].0 = 'B';
        editor
            .escena
            .objetos
            .push(Objeto::Retrato(retrato::PiezaRetrato::desde_ansi(
                base,
                Pincel::Pelo,
            )));
        assert_eq!(editor.escena.rasterizar().celda(0, 0).glifo, '▀');
        editor.mouse(mouse(MouseEventKind::Down(MouseButton::Right), x + 3, y));
        editor.mouse(mouse(MouseEventKind::Drag(MouseButton::Right), x, y));
        editor.mouse(mouse(MouseEventKind::Up(MouseButton::Right), x, y));
        let dibujo = editor.escena.rasterizar();
        assert_eq!(dibujo.celda(0, 0).glifo, 'B');
        assert!((1..4).all(|i| dibujo.celda(i, 0).glifo == ' '));
    }

    #[test]
    fn el_panel_de_la_cabeza_colorea_el_vello_y_el_pelo_superpuesto() {
        let mut editor = Editor::vacio().unwrap();
        editor.agregar(editor.escena.pincel_retrato(Pincel::Cabeza));
        editor.agregar(editor.escena.pincel_retrato(Pincel::Pelo));
        editor.seleccion = Some(0);
        let mut terminal = Terminal::new(TestBackend::new(80, 32)).unwrap();
        terminal.draw(|f| editor.dibujar(f)).unwrap();
        assert_eq!(editor.pelo_color, Some(1));
        let panel = editor.area_color;
        for (canal, hex) in [(2, "#123456"), (3, "#234567"), (4, "#345678")] {
            editor.mouse(event::MouseEvent {
                kind: MouseEventKind::Down(MouseButton::Left),
                column: panel.x + 1 + canal * 3,
                row: panel.y + 1,
                modifiers: KeyModifiers::NONE,
            });
            for c in hex.chars() {
                editor.tecla(KeyCode::Char(c));
            }
        }
        let Objeto::Retrato(cabeza) = &editor.escena.objetos[0] else {
            unreachable!()
        };
        let Objeto::Retrato(pelo) = &editor.escena.objetos[1] else {
            unreachable!()
        };
        assert_eq!(cabeza.color_bigote, Rgb::leer("#123456"));
        assert_eq!(cabeza.color_barba, Rgb::leer("#234567"));
        assert_eq!(pelo.color_personalizado, Rgb::leer("#345678"));
        assert_eq!(editor.seleccion, Some(0));
    }

    #[test]
    fn la_ayuda_describe_el_gotero_sin_activarlo() {
        let mut editor = Editor::vacio().unwrap();
        editor.tecla(KeyCode::Char('2'));
        let mut terminal = Terminal::new(TestBackend::new(80, 32)).unwrap();
        terminal.draw(|f| editor.dibujar(f)).unwrap();
        let clic = |column, row| event::MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column,
            row,
            modifiers: KeyModifiers::NONE,
        };
        let boton = Editor::boton_ayuda(editor.pantalla);
        editor.mouse(clic(boton.x + 1, boton.y));
        assert!(editor.ayuda_activa);
        let paleta = editor.area_paleta();
        editor.mouse(clic(paleta.x + 8, paleta.bottom() - 1));
        assert!(editor.estado.contains("Gotero de glifo"));
        assert!(!editor.ayuda_activa);
        assert!(!editor.paleta_retoque.esperando_muestra());
    }

    #[test]
    fn control_g_y_control_e_abren_el_dialogo_correspondiente() {
        let mut editor = Editor::vacio().unwrap();
        for (tecla, operacion) in [('g', Operacion::Guardar), ('e', Operacion::Exportar)] {
            assert!(
                !editor.tecla_terminal(KeyEvent::new(KeyCode::Char(tecla), KeyModifiers::CONTROL))
            );
            assert!(
                editor
                    .archivo
                    .as_ref()
                    .is_some_and(|dialogo| dialogo.operacion == operacion)
            );
            editor.tecla(KeyCode::Esc);
        }
    }

    #[test]
    fn ctrl_e_exporta_ansi_y_ctrl_shift_e_propone_el_actor_original() {
        let carpeta =
            std::env::temp_dir().join(format!("editor-dialogo-actor-{}", std::process::id()));
        std::fs::create_dir_all(&carpeta).unwrap();
        let ruta = carpeta.join("principe_perdido.ron");
        let original = include_str!("../../../content/base/actors/principe_perdido.ron");
        std::fs::write(&ruta, original).unwrap();
        let mut editor = Editor::abrir(ruta.clone()).unwrap();
        assert_eq!(editor.escena.objetos[0].nombre(), "Retrato de actor");
        editor
            .escena
            .pintar_glifo_lienzo(0, 0, '@', Tinta::default());

        editor.tecla_terminal(KeyEvent::new(KeyCode::Char('e'), KeyModifiers::CONTROL));
        editor.tecla(KeyCode::Enter);
        assert_eq!(std::fs::read_to_string(&ruta).unwrap(), original);
        assert!(ruta.with_extension("ansi").exists());
        assert!(editor.estado.contains("Exportado a"));

        editor.tecla_terminal(KeyEvent::new(
            KeyCode::Char('E'),
            KeyModifiers::CONTROL | KeyModifiers::SHIFT,
        ));
        editor.tecla(KeyCode::Enter);
        assert_eq!(std::fs::read_to_string(&ruta).unwrap(), original);
        assert!(editor.estado.contains("confirma"));
        editor.tecla(KeyCode::Esc);
        std::fs::remove_dir_all(carpeta).unwrap();
    }

    #[test]
    fn la_f_activa_el_gotero_de_glifo_solo_en_modos_con_color() {
        use crossterm::event::{KeyModifiers, MouseEvent};

        let mut editor = Editor::vacio().unwrap();
        editor.tecla(KeyCode::Char('2'));
        assert!(editor.pinceles.actual() == PincelEditor::PincelColor);
        editor.tecla(KeyCode::Char('f'));
        assert!(editor.paleta_retoque.esperando_muestra());
        editor.tecla(KeyCode::Char('f'));
        assert!(!editor.paleta_retoque.esperando_muestra());

        let mut terminal = Terminal::new(TestBackend::new(80, 32)).unwrap();
        terminal.draw(|f| editor.dibujar(f)).unwrap();
        let clic = |kind, column, row| MouseEvent {
            kind,
            column,
            row,
            modifiers: KeyModifiers::NONE,
        };
        editor.tecla(KeyCode::Char('1'));
        editor.mouse(clic(MouseEventKind::Down(MouseButton::Left), 2, 6));
        assert!(editor.pinceles.actual() == PincelEditor::PincelSombra);
        editor.tecla(KeyCode::Char('f'));
        assert!(editor.panel_color().is_none());
        assert!(!editor.paleta_retoque.esperando_muestra());

        editor.tecla(KeyCode::Char('4'));
        editor.tecla(KeyCode::Char(' '));
        terminal.draw(|f| editor.dibujar(f)).unwrap();
        editor.tecla(KeyCode::Char('f'));
        assert!(editor
            .panel_color()
            .is_some_and(DialogoColor::esperando_muestra));
    }

    #[test]
    fn los_pinceles_navegan_el_panel_y_distinguen_el_gotero_de_exportar() {
        use crossterm::event::{KeyModifiers, MouseEvent};

        let mut editor = Editor::vacio().unwrap();
        let mut terminal = Terminal::new(TestBackend::new(112, 32)).unwrap();
        terminal.draw(|f| editor.dibujar(f)).unwrap();
        let clic = |column, row| MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column,
            row,
            modifiers: KeyModifiers::NONE,
        };
        editor.mouse(clic(2, 4));
        assert!(editor.retocando_caracter());
        terminal.draw(|f| editor.dibujar(f)).unwrap();
        let cursor = editor.cursor;
        editor.tecla(KeyCode::Right);
        assert_eq!(editor.selector_caracter.elegido(), Some(' '));
        editor.tecla(KeyCode::Char('d'));
        assert_eq!(editor.selector_caracter.elegido(), Some('▀'));
        editor.tecla(KeyCode::Char('s'));
        assert_ne!(editor.selector_caracter.elegido(), Some('▀'));
        editor.tecla(KeyCode::Up);
        assert_eq!(editor.selector_caracter.elegido(), Some('▀'));
        assert_eq!(editor.cursor, cursor);

        editor.tecla(KeyCode::Char('r'));
        assert!(editor.color_caracter.tinta().sin_fondo);
        assert!(!editor.selector_caracter.usa_color());
        editor.tecla(KeyCode::Char('e'));
        assert!(editor.selector_caracter.usa_color());
        assert!(editor.color_caracter.esperando_muestra());
        editor.tecla(KeyCode::Esc);
        assert!(!editor.color_caracter.esperando_muestra());

        editor.tecla(KeyCode::Char('2'));
        editor.tecla(KeyCode::Right);
        assert!(editor.paleta_retoque.tinta().frente.is_some());
        assert_eq!(editor.cursor, cursor);
        editor.tecla(KeyCode::Char('r'));
        assert!(editor.paleta_retoque.tinta().sin_fondo);
        editor.tecla(KeyCode::F(3));
        assert!(!editor.pinceles.abierto);
        editor.tecla_terminal(KeyEvent::new(KeyCode::Char('e'), KeyModifiers::CONTROL));
        assert!(
            editor
                .archivo
                .as_ref()
                .is_some_and(|d| d.operacion == Operacion::Exportar)
        );
        assert!(!editor.paleta_retoque.esperando_muestra());
    }

    #[test]
    fn abrir_proyecto_confirma_el_descarte_y_limpia_el_historial() {
        let ruta = std::env::temp_dir().join(format!(
            "ascii-editor-abrir-{}.ascii.ron",
            std::process::id()
        ));
        let guardada = Escena::nueva(31, 16, Destino::Retrato).unwrap();
        guardada.guardar(&ruta).unwrap();
        let previa = archivo::ultima_carpeta();
        let mut editor = Editor::vacio().unwrap();
        editor.tecla(KeyCode::Char('3'));
        editor.tecla(KeyCode::Char(' '));
        editor.tecla_terminal(KeyEvent::new(KeyCode::Char('a'), KeyModifiers::CONTROL));
        assert!(editor.archivo.is_some());
        editor.confirmar_archivo(Ok(Some(ruta.clone())));
        assert_eq!(editor.escena.objetos.len(), 1);
        assert!(editor.archivo.is_some());
        editor.confirmar_archivo(Ok(Some(ruta.clone())));
        assert_eq!(editor.escena, guardada);
        assert!(!editor.modificado());
        assert!(editor.deshacer.is_empty());
        assert!(editor.archivo.is_none());
        assert_eq!(
            editor.ultima_carpeta,
            ruta.parent().map(Path::to_path_buf)
        );
        if let Some(previa) = previa {
            archivo::recordar_carpeta(&previa).unwrap();
        }
        std::fs::remove_file(ruta).unwrap();
    }

    #[test]
    fn guardar_un_lienzo_nuevo_abre_en_su_carpeta_y_no_en_la_recordada() {
        let carpeta =
            std::env::temp_dir().join(format!("editor-guardar-nuevo-{}", std::process::id()));
        std::fs::create_dir_all(&carpeta).unwrap();
        let mut editor = Editor::vacio().unwrap();
        editor.ruta = carpeta.join("nuevo.ascii.ron");
        editor.ultima_carpeta = Some(PathBuf::from(env!("CARGO_MANIFEST_DIR")));
        editor.elegir_archivo(Operacion::Guardar);
        let dialogo = editor.archivo.as_ref().unwrap();
        assert_eq!(
            dialogo.carpeta_actual(),
            carpeta.canonicalize().unwrap().as_path()
        );
        std::fs::remove_dir_all(carpeta).unwrap();
    }

    #[test]
    fn guardar_proyecto_ron_pelado_agrega_ascii_al_nombre() {
        assert_eq!(
            ruta_con_ascii(Path::new("foo.ron")),
            PathBuf::from("foo.ascii.ron")
        );
        assert_eq!(
            ruta_con_ascii(Path::new("dir/foo.RON")),
            PathBuf::from("dir/foo.ascii.ron")
        );
        assert_eq!(
            ruta_con_ascii(Path::new("foo.ascii.ron")),
            PathBuf::from("foo.ascii.ron")
        );
    }

    #[test]
    fn la_cabeza_y_el_torso_se_pueden_arrastrar_hasta_la_primera_fila() {
        for ranura in ['3', '4'] {
            let mut editor =
                Editor::abrir(PathBuf::from("proyecto-de-prueba-inexistente.ron")).unwrap();
            editor.escena = Escena::nueva(24, 14, Destino::Retrato).unwrap();
            editor.tecla(KeyCode::Char(ranura));
            editor.tecla(KeyCode::Char(' '));
            editor.tecla(KeyCode::Char('1'));
            let mut terminal = Terminal::new(TestBackend::new(80, 32)).unwrap();
            terminal.draw(|f| editor.dibujar(f)).unwrap();

            let visible = editor.escena.objetos[0].limites_visibles(24, 14);
            let dibujo = editor.escena.rasterizar();
            let x = (visible.x + 1..visible.x + visible.ancho - 1)
                .find(|&x| dibujo.celda(x, visible.y as u16).glifo != ' ')
                .unwrap();
            let antes = dibujo.celda(x, visible.y as u16);
            let col = editor.area.x + x;
            let boton = MouseButton::Left;
            for (kind, row) in [
                (
                    MouseEventKind::Down(boton),
                    editor.area.y + visible.y as u16,
                ),
                (MouseEventKind::Drag(boton), editor.area.y),
                (MouseEventKind::Up(boton), editor.area.y),
            ] {
                editor.mouse(event::MouseEvent {
                    kind,
                    column: col,
                    row,
                    modifiers: KeyModifiers::NONE,
                });
            }
            let objeto = &editor.escena.objetos[0];
            assert_eq!(objeto.limites_visibles(24, 14).y, 0);
            assert!(objeto.limites().y < 0);
            let texto = ron::to_string(&editor.escena).unwrap();
            let guardada: Escena = ron::from_str(&texto).unwrap();
            let despues = guardada.rasterizar().celda(x, 0);
            assert_eq!((despues.glifo, despues.estilo), (antes.glifo, antes.estilo));
        }
    }

    #[test]
    fn la_caja_de_la_cabeza_empieza_donde_empieza_el_dibujo() {
        let mut editor =
            Editor::abrir(PathBuf::from("proyecto-de-prueba-inexistente.ron")).unwrap();
        editor.escena = Escena::nueva(24, 14, Destino::Retrato).unwrap();
        editor.tecla(KeyCode::Char('4'));
        editor.tecla(KeyCode::Char(' '));
        let original = editor.escena.objetos[0].limites();
        let visible = editor.escena.objetos[0].limites_visibles(24, 14);
        assert_eq!(visible.y, original.y + 2);
        let mut terminal = Terminal::new(TestBackend::new(80, 32)).unwrap();
        terminal.draw(|f| editor.dibujar(f)).unwrap();

        let (x, y) = (editor.area.x + visible.x, editor.area.y + visible.y as u16);
        let buffer = terminal.backend().buffer();
        assert_eq!(buffer[(x, y)].symbol(), "◆");
        assert_eq!(buffer[(x, y - 1)].symbol(), " ");

        let boton = MouseButton::Left;
        for (kind, row) in [
            (MouseEventKind::Down(boton), y),
            (MouseEventKind::Drag(boton), y - 1),
            (MouseEventKind::Up(boton), y - 1),
        ] {
            editor.mouse(event::MouseEvent {
                kind,
                column: x,
                row,
                modifiers: KeyModifiers::NONE,
            });
        }
        let editado = editor.escena.objetos[0].limites();
        assert_eq!(
            (editado.y, editado.alto),
            (original.y - 1, original.alto + 1)
        );
    }

    #[test]
    fn la_sombra_incremental_suma_una_vez_por_trazo_y_resta_con_el_derecho() {
        let mut editor =
            Editor::abrir(PathBuf::from("proyecto-de-prueba-inexistente.ron")).unwrap();
        editor.escena = Escena::nueva(24, 14, Destino::Lugar).unwrap();
        let antes = editor.capturar();
        editor.agregar(Objeto::Casa(Casa::nueva(2, 2)));
        editor.registrar_cambio(antes);
        let color = Rgb(200, 180, 150);
        for x in 8..=13 {
            for y in 6..=8 {
                let objeto = &mut editor.escena.objetos[0];
                objeto.retocar_caracter(x, y, Some('A'));
                objeto.pintar(
                    x,
                    y,
                    Tinta {
                        frente: Some(color),
                        ..Tinta::default()
                    },
                );
            }
        }

        let mut terminal = Terminal::new(TestBackend::new(80, 32)).unwrap();
        terminal.draw(|f| editor.dibujar(f)).unwrap();
        let mouse = |kind, column, row| event::MouseEvent {
            kind,
            column,
            row,
            modifiers: KeyModifiers::NONE,
        };
        let (izq, der) = (MouseButton::Left, MouseButton::Right);
        editor.mouse(mouse(MouseEventKind::Down(izq), 2, 6));
        terminal.draw(|f| editor.dibujar(f)).unwrap();
        let panel = editor.area_color;
        editor.mouse(mouse(MouseEventKind::Down(izq), panel.x + 2, panel.y + 1));
        editor.mouse(mouse(
            MouseEventKind::Down(izq),
            panel.right() - 2,
            panel.y + 1,
        ));
        editor.selector_sombra.intensidad = 12;
        assert!(editor.selector_sombra.incremental);

        let (col, fila) = (editor.area.x + 9, editor.area.y + 7);
        editor.mouse(mouse(MouseEventKind::Down(izq), col, fila));
        editor.mouse(mouse(MouseEventKind::Drag(izq), col + 2, fila));
        editor.mouse(mouse(MouseEventKind::Drag(izq), col, fila));
        editor.mouse(mouse(MouseEventKind::Up(izq), col, fila));
        let pintado = editor.escena.rasterizar();
        for x in 9..=11 {
            assert_eq!(pintado.celda(x, 7).estilo.frente, color.sombra(12));
        }
        assert!(pintado.celda(11, 6).estilo.frente.0 < color.0);
        assert_eq!(pintado.celda(12, 6).estilo.frente, color);

        editor.mouse(mouse(MouseEventKind::Down(izq), col, fila));
        editor.mouse(mouse(MouseEventKind::Up(izq), col, fila));
        assert_eq!(
            editor.escena.rasterizar().celda(9, 7).estilo.frente,
            color.sombra(24)
        );
        editor.mouse(mouse(MouseEventKind::Down(der), col, fila));
        editor.mouse(mouse(MouseEventKind::Up(der), col, fila));
        assert_eq!(
            editor.escena.rasterizar().celda(9, 7).estilo.frente,
            color.sombra(12)
        );
        editor.recorrer_historial(false);
        assert_eq!(
            editor.escena.rasterizar().celda(9, 7).estilo.frente,
            color.sombra(24)
        );
    }

    #[test]
    fn pincel_sombra_pinta_y_borra_encima_de_los_retoques() {
        let mut editor =
            Editor::abrir(PathBuf::from("proyecto-de-prueba-inexistente.ron")).unwrap();
        editor.escena = Escena::nueva(24, 14, Destino::Retrato).unwrap();
        editor.tecla(KeyCode::Char('4'));
        editor.tecla(KeyCode::Char(' '));

        let (x, y) = (11, 5);
        let color = Rgb(206, 125, 89);
        let objeto = &mut editor.escena.objetos[0];
        objeto.retocar_caracter(x, y, Some(' '));
        objeto.pintar(
            x,
            y,
            Tinta {
                fondo: Some(color),
                ..Tinta::default()
            },
        );
        let base = editor.escena.clone();

        let mut terminal = Terminal::new(TestBackend::new(80, 32)).unwrap();
        terminal.draw(|f| editor.dibujar(f)).unwrap();
        let mouse = |kind, column, row| event::MouseEvent {
            kind,
            column,
            row,
            modifiers: KeyModifiers::NONE,
        };
        let izq = MouseButton::Left;
        editor.tecla(KeyCode::Char('1'));
        editor.mouse(mouse(MouseEventKind::Down(izq), 2, 6));
        assert!(editor.pinceles.actual() == PincelEditor::PincelSombra);
        terminal.draw(|f| editor.dibujar(f)).unwrap();

        let (col, fila) = (editor.area.x + x, editor.area.y + y);
        editor.mouse(mouse(MouseEventKind::Down(izq), col, fila));
        editor.mouse(mouse(MouseEventKind::Up(izq), col, fila));
        let celda = editor.escena.rasterizar().celda(x, y);
        assert_eq!(celda.glifo, '▒');
        assert_eq!(celda.estilo.frente, color.sombra(68));
        assert_eq!(celda.estilo.fondo, Some(color.sombra(32)));

        let panel = editor.area_color;
        editor.mouse(mouse(
            MouseEventKind::Down(izq),
            panel.right() - 2,
            panel.y + 2,
        ));
        assert_eq!(editor.selector_sombra.intensidad, 100);
        editor.mouse(mouse(MouseEventKind::Down(izq), col, fila));
        editor.mouse(mouse(MouseEventKind::Up(izq), col, fila));
        let celda = editor.escena.rasterizar().celda(x, y);
        assert_eq!(celda.glifo, '█');
        assert_eq!(celda.estilo.frente, Rgb::NEGRO);
        assert_eq!(celda.estilo.fondo, Some(Rgb::NEGRO));

        let ron = ron::to_string(&editor.escena).unwrap();
        assert!(ron.contains("sombras:"));
        assert_eq!(ron::from_str::<Escena>(&ron).unwrap(), editor.escena);

        let der = MouseButton::Right;
        editor.mouse(mouse(MouseEventKind::Down(der), col, fila));
        editor.mouse(mouse(MouseEventKind::Up(der), col, fila));
        assert_eq!(editor.escena, base);
        editor.recorrer_historial(false);
        assert_eq!(
            editor.escena.rasterizar().celda(x, y).estilo.frente,
            Rgb::NEGRO
        );
    }

    #[test]
    fn pincel_arrastre_copia_del_lienzo_y_pinta_solo_la_pieza_seleccionada() {
        let mut editor =
            Editor::abrir(PathBuf::from("proyecto-de-prueba-inexistente.ron")).unwrap();
        let mut base = Objeto::Casa(Casa::nueva(2, 2));
        let mut superior = Objeto::Casa(Casa::nueva(2, 2));
        superior.editar_limites(24, 14, |l| {
            l.ancho = 7;
            l.alto = 7;
        });
        base.pintar(
            6,
            8,
            Tinta {
                frente: Some(Rgb(50, 60, 70)),
                ..Tinta::default()
            },
        );
        superior.pintar(
            6,
            8,
            Tinta {
                frente: Some(Rgb(10, 20, 30)),
                fondo: Some(Rgb(40, 50, 60)),
                ..Tinta::default()
            },
        );
        editor.escena.objetos.extend([base, superior]);
        editor.seleccion = Some(0);
        let mut terminal = Terminal::new(TestBackend::new(80, 32)).unwrap();
        terminal.draw(|f| editor.dibujar(f)).unwrap();
        let mouse = |kind, column, row| event::MouseEvent {
            kind,
            column,
            row,
            modifiers: KeyModifiers::NONE,
        };
        let izq = MouseButton::Left;
        editor.mouse(mouse(MouseEventKind::Down(izq), 2, 5));
        assert!(editor.pinceles.actual() == PincelEditor::PincelArrastre);
        terminal.draw(|f| editor.dibujar(f)).unwrap();

        let antes = editor.escena.clone();
        let lienzo = antes.rasterizar();
        let muestra = lienzo.celda(6, 8).estilo;
        let (col, fila) = (editor.area.x + 6, editor.area.y + 8);
        editor.mouse(mouse(MouseEventKind::Down(izq), col, fila));
        assert_eq!(editor.escena, antes);
        editor.mouse(mouse(MouseEventKind::Drag(izq), col + 7, fila));
        editor.mouse(mouse(MouseEventKind::Up(izq), col + 7, fila));
        assert_eq!(editor.seleccion, Some(0));
        assert_eq!(editor.escena.objetos[1], antes.objetos[1]);
        let pintado = editor.escena.rasterizar();
        for x in 9..=13 {
            assert_eq!(pintado.celda(x, 8).estilo, muestra);
            assert_eq!(pintado.celda(x, 8).glifo, lienzo.celda(x, 8).glifo);
        }
        editor.recorrer_historial(false);
        assert_eq!(editor.escena, antes);
    }

    #[test]
    fn pincel_glifo_combina_capas_y_conserva_el_retoque_al_redimensionar() {
        let mut editor =
            Editor::abrir(PathBuf::from("proyecto-de-prueba-inexistente.ron")).unwrap();
        editor.escena = Escena::nueva(24, 14, Destino::Retrato).unwrap();
        editor.tecla(KeyCode::Char('4'));
        editor.tecla(KeyCode::Char(' '));
        let mut terminal = Terminal::new(TestBackend::new(80, 32)).unwrap();
        terminal.draw(|f| editor.dibujar(f)).unwrap();

        let clic = |boton, column, row| event::MouseEvent {
            kind: MouseEventKind::Down(boton),
            column,
            row,
            modifiers: KeyModifiers::NONE,
        };
        editor.tecla(KeyCode::Char('1'));
        editor.mouse(clic(MouseButton::Left, 2, 4));
        assert!(editor.retocando_caracter());
        terminal.draw(|f| editor.dibujar(f)).unwrap();
        let area = editor.area_color;
        editor.mouse(clic(MouseButton::Left, area.x, area.y + 1));
        assert_eq!(editor.selector_caracter.elegido(), Some(' '));
        editor.mouse(clic(MouseButton::Left, area.x + 9, area.y));
        editor.mouse(clic(MouseButton::Left, area.x, area.y + 1));
        assert_eq!(editor.selector_caracter.elegido(), Some(' '));
        editor.mouse(clic(MouseButton::Left, area.x + 2, area.y + 1));
        assert_eq!(editor.selector_caracter.elegido(), Some('!'));
        editor.mouse(clic(MouseButton::Left, area.x + 16, area.y));
        terminal.draw(|f| editor.dibujar(f)).unwrap();
        let paleta = editor.area_paleta();
        editor.mouse(clic(MouseButton::Left, paleta.x + 1, paleta.y + 2));
        editor.mouse(clic(MouseButton::Right, paleta.x + 2, paleta.y + 2));
        let tinta = editor.color_caracter.tinta();
        assert!(tinta.frente.is_some() && tinta.fondo.is_some());

        let antes = editor.escena.clone();
        editor.mouse(clic(
            MouseButton::Left,
            editor.area.x + 11,
            editor.area.y + 5,
        ));
        assert_eq!(editor.escena.rasterizar().celda(11, 5).glifo, '!');
        editor.recorrer_historial(false);
        assert_eq!(editor.escena, antes);
        editor.recorrer_historial(true);
        editor.editar_limites(|l| {
            l.x = 0;
            l.y = 0;
            l.ancho *= 2;
            l.alto *= 2;
        });
        let texto = ron::to_string(&editor.escena).unwrap();
        assert!(texto.contains("retoques") && texto.contains("caracteres"));
        let restaurada: Escena = ron::from_str(&texto).unwrap();
        assert_eq!(restaurada, editor.escena);
        let raster = restaurada.rasterizar();
        for y in 4..=5 {
            for x in 10..=11 {
                let celda = raster.celda(x, y);
                assert_eq!(celda.glifo, '!');
                assert_eq!(Some(celda.estilo.frente), tinta.frente);
                assert_eq!(celda.estilo.fondo, tinta.fondo);
            }
        }

        terminal.draw(|f| editor.dibujar(f)).unwrap();
        editor.mouse(clic(
            MouseButton::Right,
            editor.area.x + 11,
            editor.area.y + 4,
        ));
        let original = editor.escena.rasterizar().celda(10, 4);
        assert_ne!(original.glifo, '!');
        assert_eq!(original.estilo, raster.celda(10, 4).estilo);

        editor.mouse(clic(MouseButton::Left, area.x, area.y));
        editor.mouse(clic(MouseButton::Left, area.x, area.y + 1));
        editor.mouse(clic(MouseButton::Left, area.x + 16, area.y));
        terminal.draw(|f| editor.dibujar(f)).unwrap();
        let paleta = editor.area_paleta();
        editor.mouse(clic(MouseButton::Left, paleta.x + 8, paleta.y));
        assert!(editor.color_caracter.tinta().sin_fondo);
        editor.mouse(clic(
            MouseButton::Left,
            editor.area.x + 11,
            editor.area.y + 4,
        ));
        let texto = ron::to_string(&editor.escena).unwrap();
        let restaurada: Escena = ron::from_str(&texto).unwrap();
        let lienzo = restaurada.rasterizar();
        assert_eq!(lienzo.celda(10, 4).glifo, ' ');
        assert_eq!(lienzo.celda(10, 4).estilo.fondo, None);
    }

    #[test]
    fn el_puntero_selecciona_mueve_y_redimensiona() {
        let mut editor =
            Editor::abrir(PathBuf::from("proyecto-de-prueba-inexistente.ron")).unwrap();
        editor.escena = Escena::nueva(24, 14, Destino::Retrato).unwrap();
        editor.tecla(KeyCode::Char('3'));
        editor.tecla(KeyCode::Char(' '));
        editor.tecla(KeyCode::Char('4'));
        editor.tecla(KeyCode::Char(' '));
        let mut terminal = Terminal::new(TestBackend::new(80, 32)).unwrap();
        terminal.draw(|f| editor.dibujar(f)).unwrap();
        let mouse = |kind, column, row| event::MouseEvent {
            kind,
            column,
            row,
            modifiers: KeyModifiers::NONE,
        };
        editor.tecla(KeyCode::Char('1'));
        assert!(editor.pinceles.actual() == PincelEditor::Puntero);
        let inicial = editor.escena.objetos[0].limites();
        let (col, fila) = (editor.area.x + 8, editor.area.y + 12);
        editor.mouse(mouse(MouseEventKind::Down(MouseButton::Left), col, fila));
        assert_eq!(editor.seleccion, Some(0));
        editor.mouse(mouse(
            MouseEventKind::Drag(MouseButton::Left),
            col + 1,
            fila,
        ));
        editor.mouse(mouse(MouseEventKind::Up(MouseButton::Left), col + 1, fila));
        editor.mouse(mouse(
            MouseEventKind::Down(MouseButton::Left),
            editor.area.x,
            editor.area.y,
        ));
        assert_eq!(editor.seleccion, None);
        editor.tecla(KeyCode::Char(' '));
        assert_eq!(editor.escena.objetos.len(), 2);
        assert_eq!(editor.escena.objetos[0].limites().x, inicial.x + 1);
        editor.mouse(mouse(MouseEventKind::Down(MouseButton::Left), col, fila));
        editor.mouse(mouse(MouseEventKind::Up(MouseButton::Left), col, fila));
        terminal.draw(|f| editor.dibujar(f)).unwrap();
        assert!(editor.etiquetas[0].is_some());
        let limites = editor.escena.objetos[0].limites();
        let visible =
            editor.escena.objetos[0].limites_visibles(editor.escena.ancho, editor.escena.alto);
        let x = editor.area.x + visible.x + visible.ancho - 1;
        let y = editor.area.y + visible.y as u16 + visible.alto - 1;
        editor.mouse(mouse(MouseEventKind::Down(MouseButton::Left), x, y));
        editor.mouse(mouse(MouseEventKind::Drag(MouseButton::Left), x + 1, y));
        editor.mouse(mouse(MouseEventKind::Up(MouseButton::Left), x + 1, y));
        assert_eq!(editor.escena.objetos[0].limites().ancho, limites.ancho + 1);

        editor.tecla(KeyCode::Char('2'));
        editor.tecla(KeyCode::Char('1'));
        assert!(editor.pinceles.actual() == PincelEditor::Puntero);
    }

    #[test]
    fn otra_accion_cancela_la_confirmacion_de_salida() {
        let mut editor =
            Editor::abrir(PathBuf::from("proyecto-de-prueba-inexistente.ron")).unwrap();
        editor.tecla(KeyCode::Char('3'));
        editor.tecla(KeyCode::Char(' '));
        assert!(!editor.tecla(KeyCode::Esc));
        assert!(editor.confirmar_salida);

        editor.mouse(event::MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: 0,
            row: 0,
            modifiers: KeyModifiers::NONE,
        });
        assert!(!editor.confirmar_salida);
        assert!(editor.estado.is_empty());

        assert!(!editor.tecla(KeyCode::Esc));
        editor.tecla(KeyCode::Char('c'));
        assert!(!editor.confirmar_salida);
        assert!(editor.estado.is_empty());
        assert!(!editor.tecla(KeyCode::Esc));
        assert!(editor.tecla(KeyCode::Esc));
    }

    #[test]
    fn escape_pide_confirmacion_con_historial_aunque_el_lienzo_este_vacio() {
        let mut editor =
            Editor::abrir(PathBuf::from("proyecto-de-prueba-inexistente.ron")).unwrap();
        assert!(editor.tecla(KeyCode::Esc));

        editor.tecla(KeyCode::Char('3'));
        editor.tecla(KeyCode::Char(' '));
        editor.tecla(KeyCode::Char('q'));
        assert!(editor.escena.objetos.is_empty());
        assert!(!editor.modificado());
        assert!(!editor.tecla(KeyCode::Esc));
        assert!(editor.estado.contains("historial"));
        assert!(editor.tecla(KeyCode::Esc));

        editor.recorrer_historial(false);
        editor.recorrer_historial(false);
        assert!(!editor.modificado());
        assert!(editor.deshacer.is_empty());
        assert!(!editor.tecla(KeyCode::Esc));
        assert!(editor.tecla(KeyCode::Esc));
    }

    #[test]
    fn retoque_pinta_la_pieza_y_se_proyecta_al_redimensionar() {
        use crossterm::event::MouseEvent;

        let mut editor =
            Editor::abrir(PathBuf::from("proyecto-de-prueba-inexistente.ron")).unwrap();
        editor.escena = Escena::nueva(24, 14, Destino::Retrato).unwrap();
        editor.tecla(KeyCode::Char('4'));
        editor.tecla(KeyCode::Char(' '));
        let mut terminal = Terminal::new(TestBackend::new(80, 32)).unwrap();
        terminal.draw(|f| editor.dibujar(f)).unwrap();
        let evento = |kind, column, row| MouseEvent {
            kind,
            column,
            row,
            modifiers: KeyModifiers::NONE,
        };
        let clic = |boton, col, fila| evento(MouseEventKind::Down(boton), col, fila);
        editor.tecla(KeyCode::Char('2'));
        assert!(editor.retocando());
        terminal.draw(|f| editor.dibujar(f)).unwrap();

        let antes = editor.escena.clone();
        let paleta_x = editor.area_color.x + 1;
        let paleta_y = editor.area_color.y + 2;
        editor.mouse(clic(MouseButton::Left, paleta_x, paleta_y));
        editor.mouse(clic(MouseButton::Right, paleta_x + 2, paleta_y));
        let tinta = editor.paleta_retoque.tinta();
        assert!(tinta.frente.is_some() && tinta.fondo.is_some());
        assert_ne!(tinta.frente, tinta.fondo);
        assert_eq!(editor.escena, antes);

        let col = editor.area.x + 11;
        let fila = editor.area.y + 5;
        editor.mouse(clic(MouseButton::Left, col, fila));
        editor.mouse(evento(
            MouseEventKind::Drag(MouseButton::Left),
            col + 1,
            fila,
        ));
        editor.mouse(evento(MouseEventKind::Up(MouseButton::Left), col + 1, fila));
        let sin_tinta = antes.rasterizar();
        let pintado = editor.escena.rasterizar();
        for x in 11..=12 {
            assert_eq!(pintado.celda(x, 5).glifo, sin_tinta.celda(x, 5).glifo);
            assert_eq!(Some(pintado.celda(x, 5).estilo.frente), tinta.frente);
            assert_eq!(pintado.celda(x, 5).estilo.fondo, tinta.fondo);
        }
        editor.recorrer_historial(false);
        assert_eq!(editor.escena, antes);
        editor.recorrer_historial(true);

        editor.editar_limites(|l| {
            l.x = 0;
            l.y = 0;
            l.ancho *= 2;
            l.alto *= 2;
        });
        let texto = ron::to_string(&editor.escena).unwrap();
        let restaurada: Escena = ron::from_str(&texto).unwrap();
        assert_eq!(restaurada, editor.escena);
        let grande = restaurada.rasterizar();
        for y in 4..=5 {
            for x in 10..=13 {
                assert_eq!(Some(grande.celda(x, y).estilo.frente), tinta.frente);
                assert_eq!(grande.celda(x, y).estilo.fondo, tinta.fondo);
            }
        }
        terminal.draw(|f| editor.dibujar(f)).unwrap();
        editor.mouse(clic(
            MouseButton::Right,
            editor.area.x + 11,
            editor.area.y + 5,
        ));
        let borrado = editor.escena.rasterizar();
        for y in 4..=5 {
            for x in 10..=11 {
                assert_ne!(borrado.celda(x, y).estilo, grande.celda(x, y).estilo);
            }
            assert_eq!(borrado.celda(12, y).estilo, grande.celda(12, y).estilo);
        }
        editor.recorrer_historial(false);
        assert_eq!(editor.escena, restaurada);
        let (col, fila) = (editor.area.x + 10, editor.area.y + 4);
        editor.mouse(clic(MouseButton::Right, col, fila));
        editor.mouse(evento(
            MouseEventKind::Drag(MouseButton::Right),
            col + 3,
            fila,
        ));
        editor.mouse(evento(
            MouseEventKind::Up(MouseButton::Right),
            col + 3,
            fila,
        ));
        let borrado = editor.escena.rasterizar();
        for x in 10..=13 {
            assert_ne!(borrado.celda(x, 4).estilo, grande.celda(x, 4).estilo);
        }
        editor.recorrer_historial(false);
        assert_eq!(editor.escena, restaurada);
    }

    #[test]
    fn los_paneles_coexisten_y_el_lienzo_recibe_clics() {
        use crossterm::event::MouseEvent;

        let mut editor =
            Editor::abrir(PathBuf::from("proyecto-de-prueba-inexistente.ron")).unwrap();
        editor.tecla(KeyCode::Char('3'));
        editor.tecla(KeyCode::Char(' '));
        let mut terminal = Terminal::new(TestBackend::new(80, 32)).unwrap();
        terminal.draw(|f| editor.dibujar(f)).unwrap();
        assert!(!editor.area_color.is_empty());
        assert!(!editor.area_capas.is_empty());
        assert!(editor.pinceles.abierto);
        assert!(editor.area.right() <= editor.area_color.x);
        assert_eq!(editor.area_capas.bottom(), editor.area_color.y);
        let panel = terminal.backend().buffer();
        assert_eq!(panel[(1, 2)].symbol(), "P");
        assert_eq!(panel[(1, 2)].fg, Color::LightCyan);
        assert_eq!(panel[(1, 3)].fg, Color::LightYellow);
        assert_eq!(panel[(1, 4)].fg, Color::LightYellow);
        assert_eq!(panel[(1, 5)].fg, Color::LightYellow);
        assert_eq!(panel[(1, 6)].fg, Color::LightYellow);
        assert_eq!(panel[(1, 7)].bg, Color::LightGreen);
        assert_eq!(panel[(7, 7)].symbol(), "3");
        assert!(editor.area.x > 18);

        let click = |column, row| MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column,
            row,
            modifiers: KeyModifiers::NONE,
        };
        editor.mouse(click(editor.area_color.x + 1, editor.area_color.y + 1));
        assert!(editor.foco_color);
        let original = editor.escena.clone();
        for tecla in "#12345".chars() {
            editor.tecla(KeyCode::Char(tecla));
        }
        assert_eq!(editor.escena, original);
        editor.tecla(KeyCode::Char('6'));
        let Objeto::Retrato(pieza) = &editor.escena.objetos[0] else {
            unreachable!()
        };
        assert_eq!(pieza.color_base(), color::Rgb(0x12, 0x34, 0x56));
        editor.recorrer_historial(false);
        assert_eq!(editor.escena, original);
        editor.mouse(click(editor.area.x, editor.area.y));
        assert!(!editor.foco_color);
        editor.tecla(KeyCode::Char('4'));
        editor.tecla(KeyCode::Char(' '));
        assert_eq!(editor.escena.objetos.len(), 2);

        terminal.draw(|f| editor.dibujar(f)).unwrap();
        editor.mouse(click(editor.area_capas.x + 1, editor.area_capas.y + 2));
        assert_eq!(editor.seleccion, Some(0));
        terminal.draw(|f| editor.dibujar(f)).unwrap();
        assert_eq!(editor.seleccion_color, Some(0));
        assert!(editor.colores && editor.capas && editor.pinceles.abierto);
    }

    #[test]
    fn el_borde_termina_donde_termina_el_lienzo() {
        let mut editor =
            Editor::abrir(PathBuf::from("proyecto-de-prueba-inexistente.ron")).unwrap();
        let mut terminal = Terminal::new(TestBackend::new(80, 32)).unwrap();

        editor.escena = Escena::nueva(24, 14, Destino::Retrato).unwrap();
        terminal.draw(|f| editor.dibujar(f)).unwrap();
        let buffer = terminal.backend().buffer();
        assert_eq!(buffer[(editor.area.x - 1 + 25, 15)].symbol(), "│");
        assert_eq!(buffer[(editor.area.x - 1 + 25, 16)].symbol(), "┘");
        assert_eq!(buffer[(editor.area.x - 1 + 26, 16)].symbol(), " ");

        editor.escena = Escena::nueva(28, 16, Destino::Retrato).unwrap();
        terminal.draw(|f| editor.dibujar(f)).unwrap();
        let buffer = terminal.backend().buffer();
        assert_eq!(buffer[(editor.area.x - 1 + 25, 16)].symbol(), " ");
        assert_eq!(buffer[(editor.area.x - 1 + 29, 18)].symbol(), "┘");
    }
    #[test]
    fn las_etiquetas_cambian_su_propiedad_y_vuelven_al_ancla() {
        use crossterm::event::{KeyModifiers, MouseEvent};
        use retrato::Nariz;

        let mut editor =
            Editor::abrir(PathBuf::from("proyecto-de-prueba-inexistente.ron")).unwrap();
        editor.escena = Escena::nueva(24, 14, Destino::Retrato).unwrap();
        editor.tecla(KeyCode::Char('4'));
        editor.tecla(KeyCode::Char(' '));
        let mut terminal = Terminal::new(TestBackend::new(80, 32)).unwrap();
        terminal.draw(|f| editor.dibujar(f)).unwrap();
        let forma = editor.etiquetas[0].unwrap();
        let nariz = editor.etiquetas[1].unwrap();

        for (etiqueta, delta) in [(nariz, 2u16), (forma, 2u16)] {
            let evento = |kind, row| MouseEvent {
                kind,
                column: etiqueta.ancla.x + 1,
                row,
                modifiers: KeyModifiers::NONE,
            };
            let fila = etiqueta.ancla.y;
            let columna = etiqueta.ancla.x + 1;
            let nombre = etiqueta
                .control
                .nombre()
                .trim_start()
                .chars()
                .next()
                .unwrap()
                .to_string();
            editor.mouse(evento(MouseEventKind::Down(MouseButton::Left), fila));
            editor.mouse(evento(
                MouseEventKind::Drag(MouseButton::Left),
                fila + delta,
            ));
            terminal.draw(|f| editor.dibujar(f)).unwrap();
            assert_eq!(
                terminal.backend().buffer()[(columna, fila + delta)].symbol(),
                nombre
            );

            editor.mouse(evento(MouseEventKind::Up(MouseButton::Left), fila + delta));
            terminal.draw(|f| editor.dibujar(f)).unwrap();
            assert_eq!(
                terminal.backend().buffer()[(columna, fila)].symbol(),
                nombre
            );
        }

        let Objeto::Retrato(cabeza) = &editor.escena.objetos[0] else {
            unreachable!()
        };
        assert_eq!(cabeza.nariz, Nariz::Chata);
        assert_eq!(cabeza.nombre_forma(), "Rostro de mujer");
        assert_eq!((cabeza.x, cabeza.y), (6, 3));
    }
    #[test]
    fn la_cofia_cubre_la_cabeza_y_el_pelo_puede_cubrir_la_cofia() {
        use crossterm::event::{KeyModifiers, MouseEvent};

        let mut editor =
            Editor::abrir(PathBuf::from("proyecto-de-prueba-inexistente.ron")).unwrap();
        editor.escena = Escena::nueva(24, 14, Destino::Retrato).unwrap();
        editor.tecla(KeyCode::Char('4'));
        editor.tecla(KeyCode::Char(' '));
        let mut terminal = Terminal::new(TestBackend::new(80, 32)).unwrap();
        terminal.draw(|f| editor.dibujar(f)).unwrap();

        let cabeza = editor.escena.rasterizar();
        let piel = cabeza.celda(11, 5);
        assert_eq!(piel.glifo, '█');
        assert!((6..18).all(|x| cabeza.celda(x, 4).glifo == ' '));
        assert_eq!(cabeza.celda(9, 5).glifo, '▄');
        assert!((9..16).all(|x| cabeza.celda(x, 6).estilo.frente == piel.estilo.frente));
        assert!(cabeza.celda(14, 6).estilo.fondo.is_some());
        assert_eq!(cabeza.celda(16, 6).glifo, ' ');
        let malla = editor.etiquetas[4].unwrap();
        editor.mouse(MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: malla.ancla.x + 1,
            row: malla.ancla.y,
            modifiers: KeyModifiers::NONE,
        });
        let dibujo = editor.escena.rasterizar();
        assert_eq!(dibujo.celda(9, 4).glifo, '▄');
        assert_eq!(dibujo.celda(15, 4).glifo, '▄');
        for x in 9..16 {
            let glifo = if x % 2 == 0 { '▀' } else { '▄' };
            assert_eq!(dibujo.celda(x, 5).glifo, glifo);
        }
        assert!((5..10).all(|y| dibujo.celda(9, y).glifo == '▄'));
        for y in 4..=6 {
            assert_eq!(dibujo.celda(8, y).glifo, ' ');
            assert_eq!(dibujo.celda(16, y).glifo, ' ');
        }
        for x in 12..16 {
            let frente = dibujo.celda(x, 6);
            assert_ne!(frente.glifo, ' ');
            assert_eq!(frente.estilo.frente, piel.estilo.frente);
        }
        assert!(dibujo.celda(14, 6).estilo.fondo.is_some());
        let gris = dibujo.celda(11, 5).estilo.frente;
        let gris_oscuro = dibujo.celda(11, 5).estilo.fondo.unwrap();
        assert_ne!(gris, gris_oscuro);
        assert_eq!(dibujo.celda(12, 5).estilo.frente, gris);
        assert_eq!(dibujo.celda(12, 5).estilo.fondo, Some(gris_oscuro));
        assert_ne!(piel.estilo.frente, gris);
        assert_eq!(dibujo.celda(14, 7).glifo, 'o');

        editor.agregar(editor.escena.pincel_retrato(Pincel::Pelo));
        let pelo = editor.escena.rasterizar().celda(11, 5);
        assert_ne!(pelo.estilo.frente, gris);
        assert_ne!(pelo.estilo.frente, gris_oscuro);
    }
    #[test]
    fn bigote_y_barba_se_dibujan_y_redimensionan_por_separado() {
        use crossterm::event::{KeyModifiers, MouseEvent};

        let mut editor =
            Editor::abrir(PathBuf::from("proyecto-de-prueba-inexistente.ron")).unwrap();
        editor.escena = Escena::nueva(24, 14, Destino::Retrato).unwrap();
        editor.tecla(KeyCode::Char('4'));
        editor.tecla(KeyCode::Char(' '));
        let mut terminal = Terminal::new(TestBackend::new(80, 32)).unwrap();
        terminal.draw(|f| editor.dibujar(f)).unwrap();
        let original = editor.escena.rasterizar();
        for (indice, dx, dy) in [(5, -2, 1), (7, 1, 2)] {
            let etiqueta = editor.etiquetas[indice].unwrap();
            let tirador = editor.etiquetas[indice + 1].unwrap();
            assert_eq!(etiqueta.ancla.right(), tirador.ancla.x);
            let evento = |kind, column, row| MouseEvent {
                kind,
                column,
                row,
                modifiers: KeyModifiers::NONE,
            };
            editor.mouse(evento(
                MouseEventKind::Down(MouseButton::Left),
                etiqueta.ancla.x,
                etiqueta.ancla.y,
            ));
            editor.mouse(evento(
                MouseEventKind::Up(MouseButton::Left),
                etiqueta.ancla.x,
                etiqueta.ancla.y,
            ));
            editor.mouse(evento(
                MouseEventKind::Down(MouseButton::Left),
                tirador.ancla.x,
                tirador.ancla.y,
            ));
            editor.mouse(evento(
                MouseEventKind::Drag(MouseButton::Left),
                tirador.ancla.x.saturating_add_signed(dx),
                tirador.ancla.y.saturating_add_signed(dy),
            ));
            editor.mouse(evento(
                MouseEventKind::Up(MouseButton::Left),
                tirador.ancla.x.saturating_add_signed(dx),
                tirador.ancla.y.saturating_add_signed(dy),
            ));
        }
        let dibujo = editor.escena.rasterizar();
        assert_ne!(dibujo.celda(14, 8).glifo, original.celda(14, 8).glifo);
        assert_ne!(dibujo.celda(11, 12).glifo, original.celda(11, 12).glifo);
        assert_eq!(
            dibujo.celda(14, 8).estilo.fondo,
            Some(original.celda(14, 8).estilo.frente)
        );
        assert_eq!(
            dibujo.celda(12, 9).estilo.fondo,
            Some(original.celda(12, 9).estilo.frente)
        );
        assert_eq!(dibujo.celda(11, 12).estilo.fondo, None);
        assert_eq!(dibujo.celda(14, 7).glifo, 'o');
        let Objeto::Retrato(cabeza) = &editor.escena.objetos[0] else {
            unreachable!()
        };
        assert_eq!(cabeza.ajuste_de(Rasgo::Bigote), (-2, 1));
        assert_eq!(cabeza.ajuste_de(Rasgo::Barba), (1, 2));
        assert_eq!(cabeza.ajuste_de(Rasgo::Nariz), (0, 0));
        assert_eq!(dibujo.celda(14, 8).glifo, '▖');

        for indice in [10, 11] {
            let ancla = editor.etiquetas[indice].unwrap().ancla;
            for (kind, dx, dy) in [
                (MouseEventKind::Down(MouseButton::Left), 0, 0),
                (MouseEventKind::Drag(MouseButton::Left), 1, 2),
                (MouseEventKind::Up(MouseButton::Left), 1, 2),
            ] {
                editor.mouse(MouseEvent {
                    kind,
                    column: ancla.x + dx,
                    row: ancla.y + dy,
                    modifiers: KeyModifiers::NONE,
                });
            }
        }
        let Objeto::Retrato(cabeza) = &editor.escena.objetos[0] else {
            unreachable!()
        };
        assert_eq!(cabeza.desplazamiento_rasgo(Rasgo::Nariz), (1, 2));
        assert_eq!(cabeza.desplazamiento_rasgo(Rasgo::Bigote), (1, 2));
        assert_eq!(cabeza.ajuste_de(Rasgo::Nariz), (0, 0));
        assert_eq!(cabeza.ajuste_de(Rasgo::Bigote), (-2, 1));
        assert_eq!(editor.escena.rasterizar().celda(15, 10).glifo, '▖');
    }
    #[test]
    fn las_cajas_de_tocados_abarcan_el_dibujo() {
        let mut editor =
            Editor::abrir(PathBuf::from("proyecto-de-prueba-inexistente.ron")).unwrap();
        editor.escena = Escena::nueva(24, 14, Destino::Retrato).unwrap();
        editor.agregar(editor.escena.pincel_retrato(Pincel::Pelo));
        let corto = editor.escena.objetos[0].limites();
        assert_eq!((corto.x, corto.y, corto.ancho, corto.alto), (8, 4, 9, 6));
        assert_eq!(editor.escena.rasterizar().celda(9, 4).glifo, '▄');

        editor.escena.objetos[0] = editor.escena.pincel_retrato(Pincel::Sombrero);

        let l = editor.escena.objetos[0].limites();
        assert_eq!((l.x, l.y, l.ancho, l.alto), (6, 4, 12, 4));
        let dibujo = editor.escena.rasterizar();
        assert_eq!(dibujo.celda(8, l.y as u16).glifo, '█');
        assert_eq!(dibujo.celda(8, l.y as u16 + l.alto - 1).glifo, '█');
        assert_eq!(dibujo.celda(8, l.y as u16 - 1).glifo, ' ');
        assert_eq!(dibujo.celda(8, l.y as u16 + l.alto).glifo, ' ');

        let mut terminal = Terminal::new(TestBackend::new(80, 32)).unwrap();
        terminal.draw(|f| editor.dibujar(f)).unwrap();
        let buffer = terminal.backend().buffer();
        assert_eq!(
            buffer[(editor.area.x + l.x, editor.area.y + l.y as u16)].symbol(),
            "◆"
        );
        assert_eq!(
            buffer[(
                editor.area.x + l.x + l.ancho - 1,
                editor.area.y + l.y as u16 + l.alto - 1
            )]
                .symbol(),
            "◆"
        );

        editor.tecla(KeyCode::Char('t'));
        let corona = editor.escena.objetos[0].limites();
        assert_eq!(
            (corona.x, corona.y, corona.ancho, corona.alto),
            (8, l.y + l.alto as i16 - 1, 7, 1)
        );
        let dibujo = editor.escena.rasterizar();
        assert_eq!(
            (8..15)
                .map(|x| dibujo.celda(x, corona.y as u16).glifo)
                .collect::<String>(),
            "█▄█▄█▄█"
        );
        assert!((0..24).all(|x| dibujo.celda(x, corona.y as u16 - 1).glifo == ' '));
        editor.tecla(KeyCode::Char('t'));
        let casco = editor.escena.objetos[0].limites();
        assert_eq!((casco.ancho, casco.alto), (12, 7));
        assert_eq!(casco.y + casco.alto as i16, l.y + l.alto as i16);
        editor.tecla(KeyCode::Char('t'));
        editor.tecla(KeyCode::Char('t'));
        editor.tecla(KeyCode::Char('t'));
        editor.tecla(KeyCode::Char('t'));
        let capucha = editor.escena.objetos[0].limites();
        assert_eq!((capucha.ancho, capucha.alto), (12, 7));
        assert_eq!(capucha.y + capucha.alto as i16, l.y + l.alto as i16);
        editor.tecla(KeyCode::Char('t'));
        let capucha_marfil = editor.escena.objetos[0].limites();
        assert_eq!((capucha_marfil.ancho, capucha_marfil.alto), (12, 8));
        assert_eq!(
            capucha_marfil.y + capucha_marfil.alto as i16,
            l.y + l.alto as i16
        );
        editor.tecla(KeyCode::Char('t'));
        let puntiagudo = editor.escena.objetos[0].limites();
        assert_eq!((puntiagudo.ancho, puntiagudo.alto), (13, 5));
        assert_eq!(puntiagudo.y + puntiagudo.alto as i16, l.y + l.alto as i16);
        editor.tecla(KeyCode::Char('t'));
        let casco_alado = editor.escena.objetos[0].limites();
        assert_eq!((casco_alado.ancho, casco_alado.alto), (12, 7));
        assert_eq!(casco_alado.y + casco_alado.alto as i16, l.y + l.alto as i16);
        editor.tecla(KeyCode::Char('t'));
        let casco_laminar = editor.escena.objetos[0].limites();
        assert_eq!((casco_laminar.ancho, casco_laminar.alto), (12, 8));
        assert_eq!(
            casco_laminar.y + casco_laminar.alto as i16,
            l.y + l.alto as i16
        );
        editor.tecla(KeyCode::Char('t'));
        let casco_cresta = editor.escena.objetos[0].limites();
        assert_eq!((casco_cresta.ancho, casco_cresta.alto), (12, 7));
        assert_eq!(
            casco_cresta.y + casco_cresta.alto as i16,
            l.y + l.alto as i16
        );
        editor.tecla(KeyCode::Char('t'));
        let casco_turbante = editor.escena.objetos[0].limites();
        assert_eq!((casco_turbante.ancho, casco_turbante.alto), (12, 8));
        assert_eq!(
            casco_turbante.y + casco_turbante.alto as i16,
            l.y + l.alto as i16
        );
        editor.tecla(KeyCode::Char('t'));
        let casco_conico = editor.escena.objetos[0].limites();
        assert_eq!((casco_conico.ancho, casco_conico.alto), (12, 8));
        assert_eq!(
            casco_conico.y + casco_conico.alto as i16,
            l.y + l.alto as i16
        );
        editor.tecla(KeyCode::Char('t'));
        let penacho_blanco = editor.escena.objetos[0].limites();
        assert_eq!((penacho_blanco.ancho, penacho_blanco.alto), (13, 8));
        assert_eq!(
            penacho_blanco.y + penacho_blanco.alto as i16,
            l.y + l.alto as i16
        );
        editor.tecla(KeyCode::Char('t'));
        let turbante = editor.escena.objetos[0].limites();
        assert_eq!((turbante.y, turbante.alto), (l.y, l.alto));
        editor.escena.objetos[0] = editor.escena.pincel_retrato(Pincel::Pelo);
        editor.tecla(KeyCode::Char('t'));
        let pelo = editor.escena.objetos[0].limites();
        assert_eq!((pelo.x, pelo.y, pelo.ancho, pelo.alto), (5, 5, 13, 8));
        let dibujo = editor.escena.rasterizar();
        assert_eq!(dibujo.celda(9, 4).glifo, ' ');
        assert_eq!(dibujo.celda(9, 5).glifo, '▄');
        assert_eq!(dibujo.celda(10, 12).glifo, '▒');
        editor.variar_control(Control::Forma, -5);
        let barba = editor.escena.objetos[0].limites();
        assert_eq!((barba.ancho, barba.alto), (10, 9));
        editor.tecla(KeyCode::Char('t'));
        let cresta = editor.escena.objetos[0].limites();
        assert_eq!((cresta.ancho, cresta.alto), (9, 7));
        editor.tecla(KeyCode::Char('t'));
        let barba_cobriza = editor.escena.objetos[0].limites();
        assert_eq!((barba_cobriza.ancho, barba_cobriza.alto), (13, 9));
        editor.tecla(KeyCode::Char('t'));
        let melena = editor.escena.objetos[0].limites();
        assert_eq!((melena.ancho, melena.alto), (13, 9));
    }
    #[test]
    fn los_ogros_conservan_los_colmillos_con_el_ojo_editable() {
        let mut escena = Escena::nueva(24, 14, Destino::Retrato).unwrap();
        for (forma, nombre, colmillo_x) in [(4, "Ogro gris", 10), (5, "Ogro rojizo", 9)] {
            let Objeto::Retrato(mut cabeza) = escena.pincel_retrato(Pincel::Cabeza) else {
                unreachable!()
            };
            cabeza.variar_forma(forma);
            assert_eq!(cabeza.nombre_forma(), nombre);
            assert_eq!(cabeza.coordenada_nariz(), None);
            let (ojo_x, ojo_y) = cabeza.posicion_ojo(24).unwrap();
            let colmillo = (cabeza.x + colmillo_x, (cabeza.y + 4) as u16);
            escena.objetos = vec![Objeto::Retrato(cabeza)];
            let dibujo = escena.rasterizar();
            assert_eq!(dibujo.celda(ojo_x + 1, ojo_y as u16).glifo, 'o');
            assert_eq!(
                dibujo.celda(colmillo.0, colmillo.1).estilo.frente,
                color::Rgb(230, 217, 175)
            );
        }
    }
    #[test]
    fn la_quijada_de_mujer_termina_en_medio_bloque() {
        let mut editor =
            Editor::abrir(PathBuf::from("proyecto-de-prueba-inexistente.ron")).unwrap();
        editor.escena = Escena::nueva(24, 14, Destino::Retrato).unwrap();
        editor.tecla(KeyCode::Char('4'));
        editor.tecla(KeyCode::Char(' '));
        editor.variar_control(Control::Forma, 2);
        let dibujo = editor.escena.rasterizar();
        assert_eq!(dibujo.celda(16, 8).glifo, '▀');
        assert_eq!(
            (11..16)
                .map(|x| dibujo.celda(x, 9).glifo)
                .collect::<String>(),
            "▀▀▀▀▀"
        );
        assert_eq!(dibujo.celda(16, 9).glifo, ' ');
    }
    #[test]
    fn el_tirador_de_nariz_selecciona_glifos_y_no_estira_el_retrato() {
        use crossterm::event::{KeyModifiers, MouseEvent};

        let mut editor =
            Editor::abrir(PathBuf::from("proyecto-de-prueba-inexistente.ron")).unwrap();
        editor.escena = Escena::nueva(24, 14, Destino::Retrato).unwrap();
        editor.tecla(KeyCode::Char('4'));
        editor.tecla(KeyCode::Char(' '));
        editor.variar_control(Control::Forma, 2);
        let mut terminal = Terminal::new(TestBackend::new(80, 32)).unwrap();
        terminal.draw(|f| editor.dibujar(f)).unwrap();
        let tirador = editor.etiquetas[2].unwrap();
        let (x, y) = (tirador.ancla.x + 1, tirador.ancla.y);
        let mouse = |kind, column, row| MouseEvent {
            kind,
            column,
            row,
            modifiers: KeyModifiers::NONE,
        };

        editor.mouse(mouse(MouseEventKind::Down(MouseButton::Left), x, y));
        for (dx, dy, glifo) in [(0, 1, '🭏'), (1, 1, '█'), (2, 0, '🭍'), (0, 0, '▀')] {
            editor.mouse(mouse(
                MouseEventKind::Drag(MouseButton::Left),
                x + dx,
                y + dy,
            ));
            let dibujo = editor.escena.rasterizar();
            assert_eq!(dibujo.celda(16, 8).glifo, glifo);
            assert_eq!(dibujo.celda(17, 8).glifo, if dx == 2 { '🬿' } else { ' ' });
            assert_eq!(dibujo.celda(14, 7).glifo, 'o');
        }
        editor.mouse(mouse(MouseEventKind::Up(MouseButton::Left), x, y));
        editor.variar_control(Control::Nariz, -1);
        assert_eq!(editor.escena.rasterizar().celda(16, 8).glifo, ' ');
    }
    #[test]
    fn el_ojo_se_mueve_por_separado_y_conserva_sus_dos_celdas_al_redimensionar() {
        use crossterm::event::{KeyModifiers, MouseEvent};

        let mut editor =
            Editor::abrir(PathBuf::from("proyecto-de-prueba-inexistente.ron")).unwrap();
        editor.escena = Escena::nueva(40, 24, Destino::Retrato).unwrap();
        editor.tecla(KeyCode::Char('4'));
        editor.tecla(KeyCode::Char(' '));
        editor.editar_limites(|l| {
            l.x = 6;
            l.y = 3;
        });
        let mut terminal = Terminal::new(TestBackend::new(80, 32)).unwrap();
        terminal.draw(|f| editor.dibujar(f)).unwrap();
        let ojos = editor.etiquetas[3].unwrap();
        let tirador = editor.etiquetas[9].unwrap();
        assert_eq!(ojos.ancla.right(), tirador.ancla.x);
        let (x, y) = (tirador.ancla.x + 1, tirador.ancla.y);
        let mouse = |kind, column, row| MouseEvent {
            kind,
            column,
            row,
            modifiers: KeyModifiers::NONE,
        };
        editor.mouse(mouse(MouseEventKind::Down(MouseButton::Left), x, y));
        editor.mouse(mouse(MouseEventKind::Drag(MouseButton::Left), x - 2, y + 1));
        editor.mouse(mouse(MouseEventKind::Up(MouseButton::Left), x - 2, y + 1));

        let dibujo = editor.escena.rasterizar();
        assert_eq!(dibujo.celda(11, 8).estilo.fondo, Some(Rgb::NEGRO));
        assert_eq!(dibujo.celda(12, 8).glifo, 'o');
        assert_eq!(dibujo.celda(13, 7).glifo, '█');
        assert_eq!(dibujo.celda(13, 7).estilo.fondo, None);
        assert_eq!(dibujo.celda(14, 7).glifo, '█');

        editor.editar_limites(|l| {
            l.ancho = 24;
            l.alto = 14;
        });
        let dibujo = editor.escena.rasterizar();
        assert_eq!(dibujo.celda(18, 12).estilo.fondo, Some(Rgb::NEGRO));
        assert_eq!(dibujo.celda(19, 12).glifo, 'o');
        assert_ne!(dibujo.celda(20, 12).estilo.fondo, Some(Rgb::NEGRO));
        assert_ne!(dibujo.celda(19, 13).glifo, 'o');

        editor.editar_limites(|l| {
            l.x = 39;
            l.ancho = 1;
        });
        let dibujo = editor.escena.rasterizar();
        assert_eq!(dibujo.celda(38, 12).estilo.fondo, Some(Rgb::NEGRO));
        assert_eq!(dibujo.celda(39, 12).glifo, 'o');
    }
    #[test]
    fn la_nariz_masculina_se_puede_quitar_del_retrato() {
        let mut editor =
            Editor::abrir(PathBuf::from("proyecto-de-prueba-inexistente.ron")).unwrap();
        editor.escena = Escena::nueva(24, 14, Destino::Retrato).unwrap();
        editor.tecla(KeyCode::Char('4'));
        editor.tecla(KeyCode::Char(' '));
        assert_eq!(editor.escena.rasterizar().celda(16, 8).glifo, '▀');

        editor.variar_control(Control::Nariz, -1);
        let dibujo = editor.escena.rasterizar();
        assert_eq!(dibujo.celda(16, 8).glifo, ' ');
        assert_eq!(dibujo.celda(15, 8).glifo, '█');

        editor.variar_control(Control::Nariz, 2);
        assert_eq!(editor.escena.rasterizar().celda(16, 8).glifo, '🭏');
    }
    #[test]
    fn los_atajos_restauran_el_estado_guardado_y_descartan_la_rama_al_editar() {
        let mut editor =
            Editor::abrir(PathBuf::from("proyecto-de-prueba-inexistente.ron")).unwrap();
        let control = |tecla| KeyEvent::new(KeyCode::Char(tecla), KeyModifiers::CONTROL);
        let antes = editor.capturar();
        editor.agregar(Objeto::Casa(Casa::nueva(2, 2)));
        editor.registrar_cambio(antes);
        editor.guardado = Some(editor.escena.clone());
        assert!(!editor.modificado());

        editor.tecla(KeyCode::Char('d'));
        editor.tecla(KeyCode::Char('q'));
        assert!(editor.escena.objetos.is_empty());

        editor.tecla_terminal(control('z'));
        assert_eq!(editor.escena.objetos[0].limites().x, 3);
        editor.tecla_terminal(control('z'));
        assert!(!editor.modificado());
        editor.tecla(KeyCode::Tab);
        editor.tecla_terminal(KeyEvent::new(
            KeyCode::Char('z'),
            KeyModifiers::CONTROL | KeyModifiers::SHIFT,
        ));
        assert_eq!(editor.escena.objetos[0].limites().x, 3);

        editor.tecla(KeyCode::Down);
        editor.tecla_terminal(KeyEvent::new(
            KeyCode::Char('z'),
            KeyModifiers::CONTROL | KeyModifiers::SHIFT,
        ));
        assert_eq!(editor.escena.objetos[0].limites().y, 3);
        assert_eq!(editor.estado, "Nada para rehacer.");
    }

    #[test]
    fn varios_movimientos_del_mouse_se_deshacen_en_un_paso() {
        use crossterm::event::MouseEvent;

        let mut editor =
            Editor::abrir(PathBuf::from("proyecto-de-prueba-inexistente.ron")).unwrap();
        editor.tecla(KeyCode::Char('3'));
        let antes = editor.capturar();
        editor.agregar(Objeto::Casa(Casa::nueva(2, 2)));
        editor.registrar_cambio(antes);
        let mut terminal = Terminal::new(TestBackend::new(80, 32)).unwrap();
        terminal.draw(|f| editor.dibujar(f)).unwrap();
        let x = editor.area.x + 7;
        let y = editor.area.y + 7;
        let mouse = |kind, column, row| MouseEvent {
            kind,
            column,
            row,
            modifiers: KeyModifiers::NONE,
        };
        editor.mouse(mouse(MouseEventKind::Down(MouseButton::Left), x, y));
        editor.mouse(mouse(MouseEventKind::Drag(MouseButton::Left), x + 1, y));
        editor.mouse(mouse(MouseEventKind::Drag(MouseButton::Left), x + 3, y + 1));
        editor.mouse(mouse(MouseEventKind::Up(MouseButton::Left), x + 3, y + 1));
        assert_eq!(editor.escena.objetos[0].limites().x, 5);

        editor.tecla_terminal(KeyEvent::new(KeyCode::Char('z'), KeyModifiers::CONTROL));
        let l = editor.escena.objetos[0].limites();
        assert_eq!((l.x, l.y), (2, 2));
        editor.tecla_terminal(KeyEvent::new(
            KeyCode::Char('z'),
            KeyModifiers::CONTROL | KeyModifiers::SHIFT,
        ));
        let l = editor.escena.objetos[0].limites();
        assert_eq!((l.x, l.y), (5, 3));
    }
}
#[test]
fn una_forma_ansi_vacia_admite_glifos_y_colores_en_cualquier_celda() {
    let mut escena = Editor::escena_ansi(ansi::Arte::vacio(4, 3)).unwrap();
    let objeto = &mut escena.objetos[0];
    let celdas = objeto.celdas_dibujadas(4, 3);
    let frente = Rgb(41, 129, 194);
    let fondo = Rgb(9, 50, 61);
    RetoqueTrazo::Glifo(
        '▄',
        Tinta {
            frente: Some(frente),
            fondo: Some(fondo),
            sin_fondo: false,
            ..Tinta::default()
        },
    )
    .aplicar(objeto, &celdas, 3, 2);
    let lienzo = escena.rasterizar();
    let ruta = std::env::temp_dir().join(format!("editor-forma-{}.ansi", std::process::id()));
    ansi::escribir(&ruta, &lienzo, escena.alto).unwrap();
    let abierta = Editor::leer_escena(&ruta).unwrap();
    std::fs::remove_file(ruta).unwrap();
    let dibujo = abierta.rasterizar();
    let celda = dibujo.celda(3, 2);
    assert_eq!((abierta.ancho, abierta.alto), (4, 3));
    assert_eq!(celda.glifo, '▄');
    assert_eq!(celda.estilo.frente, frente);
    assert_eq!(celda.estilo.fondo, Some(fondo));
    assert_eq!(dibujo.celda(2, 2).estilo.fondo, None);
}
