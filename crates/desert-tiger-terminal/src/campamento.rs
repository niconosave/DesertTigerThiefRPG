use std::cell::Cell;
use std::collections::BTreeMap;

use crossterm::event::KeyCode;
use desert_tiger_app::{
    EntradaFicha, ExtremoRelacion, IntencionFrontend, Partida, TipoRelacion, VinculoFicha,
    VistaCampamento, VistaFicha, VistaMundo, VistaRelacionFicha,
};
use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
};
use unicode_width::UnicodeWidthChar;

use crate::{interfaz::dibujar_retratos, recursos::RecursosVisuales};

/// Categoría de la ficha (diseño «ficha-por-categorias»): el orden de
/// declaración es el orden en que se listan. Las que tienen hijos son
/// `Capacidades`, `TerrenoAmbiente` y `Deseos`.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Grupo {
    Salud,
    Naturaleza,
    Personalidad,
    Capacidades,
    Saberes,
    Cuerpo,
    Disposicion,
    TerrenoAmbiente,
    Relieve,
    AguaAmbiente,
    Recursos,
    Obras,
    Asentamiento,
    Valor,
    Familia,
    Enemigos,
    Cautiverio,
    Servicio,
    Trato,
    Gobierno,
    Geografia,
    LugaresConocidos,
    Deseos,
    DeseosConceptos,
    DeseosObjetos,
    Ubicacion,
    Colectivos,
    Otras,
}

impl Grupo {
    fn nombre(self) -> &'static str {
        match self {
            Grupo::Salud => "Salud",
            Grupo::Naturaleza => "Naturaleza",
            Grupo::Personalidad => "Personalidad",
            Grupo::Capacidades => "Capacidades",
            Grupo::Saberes => "Saberes y oficios",
            Grupo::Cuerpo => "Cuerpo",
            Grupo::Disposicion => "Disposición",
            Grupo::TerrenoAmbiente => "Terreno y ambiente",
            Grupo::Relieve => "Relieve",
            Grupo::AguaAmbiente => "Agua",
            Grupo::Recursos => "Recursos",
            Grupo::Obras => "Obras y paso",
            Grupo::Asentamiento => "Asentamiento",
            Grupo::Valor => "Valor",
            Grupo::Familia => "Familia",
            Grupo::Enemigos => "Enemigos y violencia",
            Grupo::Cautiverio => "Cautiverio y rescate",
            Grupo::Servicio => "Servicio y sometimiento",
            Grupo::Trato => "Trato, pactos y comercio",
            Grupo::Gobierno => "Gobierno y territorio",
            Grupo::Geografia => "Geografía y rutas",
            Grupo::LugaresConocidos => "Lugares conocidos",
            Grupo::Deseos => "Deseos y obligaciones",
            Grupo::DeseosConceptos => "Conceptos",
            Grupo::DeseosObjetos => "Objetos",
            Grupo::Ubicacion => "Ubicación y custodia",
            Grupo::Colectivos => "Colectivos y mando",
            Grupo::Otras => "Otras",
        }
    }
    fn glifo(self, ascii: bool) -> &'static str {
        if ascii {
            return match self {
                Grupo::Salud => "+",
                Grupo::Naturaleza => "N",
                Grupo::Personalidad => "P",
                Grupo::Capacidades | Grupo::Saberes | Grupo::Cuerpo | Grupo::Disposicion => "C",
                Grupo::TerrenoAmbiente | Grupo::Relieve | Grupo::AguaAmbiente | Grupo::Recursos => {
                    "T"
                }
                Grupo::Obras => "O",
                Grupo::Asentamiento => "A",
                Grupo::Valor => "V",
                Grupo::Familia => "F",
                Grupo::Enemigos => "X",
                Grupo::Cautiverio => "R",
                Grupo::Servicio => "S",
                Grupo::Trato => "T",
                Grupo::Gobierno => "G",
                Grupo::Geografia => "R",
                Grupo::LugaresConocidos => "L",
                Grupo::Deseos | Grupo::DeseosConceptos | Grupo::DeseosObjetos => "D",
                Grupo::Ubicacion => "U",
                Grupo::Colectivos => "M",
                Grupo::Otras => "-",
            };
        }
        match self {
            Grupo::Salud => "♥",
            Grupo::Naturaleza => "♣",
            Grupo::Personalidad => "✦",
            Grupo::Capacidades | Grupo::Saberes | Grupo::Cuerpo | Grupo::Disposicion => "⚒",
            Grupo::TerrenoAmbiente | Grupo::Relieve | Grupo::AguaAmbiente | Grupo::Recursos => "▲",
            Grupo::Obras => "═",
            Grupo::Asentamiento => "⌂",
            Grupo::Valor => "★",
            Grupo::Familia => "♡",
            Grupo::Enemigos => "⚔",
            Grupo::Cautiverio => "✕",
            Grupo::Servicio => "⚑",
            Grupo::Trato => "⇄",
            Grupo::Gobierno => "♜",
            Grupo::Geografia => "✈",
            Grupo::LugaresConocidos => "⌖",
            Grupo::Deseos | Grupo::DeseosConceptos | Grupo::DeseosObjetos => "✎",
            Grupo::Ubicacion => "⚓",
            Grupo::Colectivos => "☰",
            Grupo::Otras => "·",
        }
    }
    fn color(self) -> Color {
        match self {
            Grupo::Salud => Color::Red,
            Grupo::Naturaleza => Color::Green,
            Grupo::Personalidad => Color::Magenta,
            Grupo::Capacidades | Grupo::Saberes | Grupo::Cuerpo | Grupo::Disposicion => {
                Color::Yellow
            }
            Grupo::TerrenoAmbiente | Grupo::Relieve | Grupo::AguaAmbiente | Grupo::Recursos => {
                Color::Rgb(64, 160, 140)
            }
            Grupo::Obras => Color::Gray,
            Grupo::Asentamiento => Color::Rgb(100, 160, 220),
            Grupo::Valor => Color::Rgb(230, 200, 80),
            Grupo::Familia => Color::Rgb(230, 140, 180),
            Grupo::Enemigos => Color::Rgb(190, 60, 50),
            Grupo::Cautiverio => Color::Rgb(200, 130, 70),
            Grupo::Servicio => Color::Rgb(150, 160, 170),
            Grupo::Trato => Color::Rgb(220, 190, 90),
            Grupo::Gobierno => Color::Rgb(170, 120, 220),
            Grupo::Geografia => Color::Rgb(100, 150, 230),
            Grupo::LugaresConocidos => Color::Rgb(80, 200, 190),
            Grupo::Deseos | Grupo::DeseosConceptos | Grupo::DeseosObjetos => {
                Color::Rgb(180, 130, 230)
            }
            Grupo::Ubicacion => Color::Rgb(180, 140, 110),
            Grupo::Colectivos => Color::Cyan,
            Grupo::Otras => Color::DarkGray,
        }
    }
    /// Color de texto legible sobre el fondo de la categoría.
    fn contrario(self) -> Color {
        match self {
            Grupo::Salud
            | Grupo::Personalidad
            | Grupo::Enemigos
            | Grupo::Gobierno
            | Grupo::Valor
            | Grupo::Trato => Color::White,
            _ => Color::Black,
        }
    }
}

/// Ruta de categorías de una entrada: de la raíz a su hoja.
type Ruta = Vec<Grupo>;

/// Si la raíz de la ruta es una categoría de características (su encabezado
/// se dibuja con letras del color del tema, sin segmento sólido).
fn es_categoria_caracteristica(grupo: Grupo) -> bool {
    matches!(
        grupo,
        Grupo::Salud
            | Grupo::Naturaleza
            | Grupo::Personalidad
            | Grupo::Capacidades
            | Grupo::TerrenoAmbiente
            | Grupo::Obras
            | Grupo::Asentamiento
            | Grupo::Valor
            | Grupo::Otras
    )
}

/// Cadena de segmentos de la tabulación, al estilo de una barra de prompts:
/// cada segmento son dos celdas con su fondo, seguidas de la flecha pintada
/// en su color sobre el fondo del segmento siguiente (o sin fondo, si es el
/// último y `siguiente` es None). El selector de foco va en el primer
/// segmento.
fn spans_cadena(
    segmentos: &[Color],
    siguiente: Option<Color>,
    seleccionado: bool,
    invertido: bool,
    ascii: bool,
) -> Vec<Span<'static>> {
    let mut spans = vec![];
    for (i, fondo) in segmentos.iter().enumerate() {
        let texto = if i == 0 && seleccionado { "> " } else { "  " };
        let estilo_segmento = if invertido {
            Style::default().fg(*fondo).bg(Color::Black)
        } else {
            Style::default().fg(Color::Black).bg(*fondo)
        };
        spans.push(Span::styled(texto, estilo_segmento));
        let sig = segmentos.get(i + 1).copied().or(siguiente);
        let estilo_flecha = if invertido {
            Style::default().fg(sig.unwrap_or(Color::Black)).bg(*fondo)
        } else {
            let mut estilo = Style::default().fg(*fondo);
            if let Some(sig) = sig {
                estilo = estilo.bg(sig);
            }
            estilo
        };
        spans.push(Span::styled(
            if ascii { ">" } else { "\u{e0b0}" }.to_owned(),
            estilo_flecha,
        ));
    }
    spans
}

/// Línea de un encabezado plegado. Las categorías de características van
/// solo con las letras y el glifo del color del tema y la primera letra en
/// blanco, sin franjas ni segmento. Las de relaciones llevan la cadena de
/// segmentos de tabulación blancos (uno por nivel de jerarquía)
/// entrando a la etiqueta sólida, cerrada por la flecha final.
fn linea_encabezado(
    ruta: &[Grupo],
    conteo: usize,
    seleccionado: bool,
    ascii: bool,
    estilo_foco: Style,
) -> Line<'static> {
    let grupo = *ruta.last().expect("ruta no vacía");
    let fondo = grupo.color();
    let mut spans: Vec<Span<'static>> = if es_categoria_caracteristica(ruta[0]) {
        let nombre = grupo.nombre();
        let (primera, resto) = nombre.split_at(1);
        let sangria = "  ".repeat(ruta.len() - 1);
        let prefijo = format!("{sangria}{} ", if seleccionado { ">" } else { " " });
        vec![
            Span::styled(
                prefijo,
                if seleccionado {
                    estilo_foco
                } else {
                    Style::default()
                },
            ),
            Span::styled(
                format!("{} ", grupo.glifo(ascii)),
                Style::default().fg(fondo).add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                primera.to_owned(),
                Style::default()
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("{resto} ({conteo})"),
                Style::default().fg(fondo).add_modifier(Modifier::BOLD),
            ),
        ]
    } else {
        let previos: Vec<Color> = vec![Color::White; ruta.len()];
        let mut spans = spans_cadena(&previos, Some(fondo), false, false, ascii);
        spans.push(Span::styled(
            if seleccionado {
                format!(">{} {} ({conteo}) ", grupo.glifo(ascii), grupo.nombre())
            } else {
                format!(" {} {} ({conteo}) ", grupo.glifo(ascii), grupo.nombre())
            },
            Style::default()
                .fg(grupo.contrario())
                .bg(fondo)
                .add_modifier(Modifier::BOLD),
        ));
        spans.push(Span::styled(
            if ascii { ">" } else { "\u{e0b0}" }.to_owned(),
            Style::default().fg(fondo),
        ));
        spans
    };
    if seleccionado {
        if es_categoria_caracteristica(ruta[0]) {
            // Categoría de características enfocada: toda la línea en blanco
            // con letras negras.
            for span in &mut spans {
                span.style = span.style.fg(Color::Black).bg(Color::White);
            }
        } else {
            // Categoría de relaciones enfocada: las flechas de la cadena del
            // principio se vuelven blancas sobre fondo blanco (desaparecen);
            // la etiqueta pasa a blanca con letras negras y la flecha final
            // queda blanca sobre fondo transparente.
            let n = spans.len();
            let flechas_cadena = n - 2;
            for i in (1..flechas_cadena).step_by(2) {
                spans[i].style = spans[i].style.fg(Color::White).bg(Color::White);
            }
            spans[n - 2].style = spans[n - 2].style.fg(Color::Black).bg(Color::White);
            spans[n - 1].style = Style::default().fg(Color::White).bg(Color::Reset);
        }
    }
    Line::from(spans)
}

/// Línea de una entrada: sin marca [C]/[R]; la primera letra lleva el color
/// de la categoría (con fondo en características, solo el glifo en relaciones).
fn linea_entrada(
    entrada: &EntradaFicha,
    ruta: &[Grupo],
    seleccionado: bool,
    ascii: bool,
    estilo_foco: Style,
    estilo_base: Style,
) -> Line<'static> {
    let nombre = etiqueta_de(entrada);
    let grupo = *ruta.last().expect("ruta no vacía");
    let base = if seleccionado { estilo_foco } else { estilo_base };
    let sangria = "  ".repeat(ruta.len());
    let prefijo = format!("{sangria}{} ", if seleccionado { ">" } else { " " });
    match entrada {
        EntradaFicha::Caracteristica { .. } => {
            // Solo la primera letra, coloreada y en negrita, sin fondo.
            let mut chars = nombre.chars();
            let primera = chars.next().unwrap_or(' ');
            let resto: String = chars.collect();
            let estilo_primera = if seleccionado {
                Style::default()
                    .fg(Color::White)
                    .bg(grupo.color())
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
                    .fg(grupo.color())
                    .add_modifier(Modifier::BOLD)
            };
            Line::from(vec![
                Span::styled(prefijo, base),
                Span::styled(primera.to_string(), estilo_primera),
                Span::styled(resto, base),
            ])
        }
        EntradaFicha::Relacion(_) => {
            // Un solo color de tabulación: el de la categoría, cerrado por la
            // flecha en ese color sobre el fondo común. Enfocado, el bloque
            // pasa al fondo por defecto (`Reset`, el negro de Ratatui) con el
            // selector en el color de foco, y la flecha queda de ese negro
            // por defecto sobre el fondo de foco, continua con el texto.
            let fondo = grupo.color();
            let ancho = 2 * (ruta.len() + 1);
            let mut tab_chars: Vec<char> = vec![' '; ancho];
            if seleccionado && ancho > 0 {
                tab_chars[ancho - 1] = '>';
            }
            let tab: String = tab_chars.into_iter().collect();
            if seleccionado {
                let fondo_foco = estilo_foco.bg.unwrap_or(Color::Cyan);
                Line::from(vec![
                    Span::styled(
                        tab,
                        Style::default().fg(fondo_foco).bg(Color::Reset),
                    ),
                    Span::styled(
                        if ascii { ">" } else { "\u{e0b0}" }.to_owned(),
                        Style::default()
                            .fg(crate::recursos::NEGRO_PURO)
                            .bg(fondo_foco),
                    ),
                    Span::styled(" ", base),
                    Span::styled(nombre.to_owned(), base),
                ])
            } else {
                Line::from(vec![
                    Span::styled(
                        tab,
                        Style::default().fg(grupo.contrario()).bg(fondo),
                    ),
                    Span::styled(
                        if ascii { ">" } else { "\u{e0b0}" }.to_owned(),
                        Style::default().fg(fondo),
                    ),
                    Span::styled(" ", base),
                    Span::styled(nombre.to_owned(), base),
                ])
            }
        }
    }
}

fn ruta_caracteristica(clave: &str) -> Ruta {
    let directo = |g: Grupo| vec![g];
    match clave {
        "herido" | "azotado" | "incapacitado" | "muerto" | "cansado" | "esguince" | "rengo" | "tuerto"
        | "manoTorpe" | "debilitado" | "curtido" => directo(Grupo::Salud),
        "hombreTigre" | "ogro" => directo(Grupo::Naturaleza),
        "orgulloso" | "calculador" | "severo" | "astuto" | "riguroso" => {
            directo(Grupo::Personalidad)
        }
        "fuerte" | "agil" => vec![Grupo::Capacidades, Grupo::Cuerpo],
        "conCamellos" => vec![Grupo::Capacidades, Grupo::Disposicion],
        "montanoso" | "elevado" | "empinado" | "rocoso" | "arenoso" | "arido" | "desierto"
        | "abierto" | "estrecho" | "pantanoso" | "sombreado" | "resguardado" | "viento" => {
            vec![Grupo::TerrenoAmbiente, Grupo::Relieve]
        }
        "acuatico" | "fluvial" | "costero" | "maritimo" | "marAbierto" | "insular"
        | "aguaDulce" | "aguaSalada" | "aguaSalobre" | "aguasSomeras" | "corrienteRapida"
        | "caudaloso" | "canalNavegable" => vec![Grupo::TerrenoAmbiente, Grupo::AguaAmbiente],
        "fauna" | "faunaAbundante" | "peces" | "pecesAbundantes" | "fertil"
        | "vegetacionComestible" | "boscoso" => vec![Grupo::TerrenoAmbiente, Grupo::Recursos],
        "paso" | "riscoEstrecho" | "muroNatural" | "puente" | "vado" | "muelle" | "calzada"
        | "terraplen" | "camino" | "sendero" => directo(Grupo::Obras),
        "civilizado" | "poblado" | "pueblo" | "villa" | "ciudadela" | "ciudad" | "fortaleza"
        | "fortificado" | "mercado" | "posada" | "puerto" | "granPuerto" | "oculto"
        | "region" => directo(Grupo::Asentamiento),
        "tesoro" | "modesto" | "grande" | "enorme" => directo(Grupo::Valor),
        "administrador" | "expedicionario" | "herbalista" | "vagabundo" | "jinete"
        | "navegante" | "guerrero" | "disciplinado" | "estratega" | "adivino" | "carpintero"
        | "pescador" | "cazador" | "rastreador" | "superviviente" | "guia" | "camellero"
        | "conoceDesiertos" | "montaraz" | "musico" | "aduanero" | "estibador" => {
            vec![Grupo::Capacidades, Grupo::Saberes]
        }
        _ => directo(Grupo::Otras),
    }
}

fn ruta_relacion(r: &VistaRelacionFicha) -> Ruta {
    let directo = |g: Grupo| vec![g];
    match &r.vinculo {
        VinculoFicha::Registrado { tipo, .. } => match tipo {
            TipoRelacion::Padre | TipoRelacion::Madre | TipoRelacion::HermanoDeLeche => {
                directo(Grupo::Familia)
            }
            TipoRelacion::EnemigoDe
            | TipoRelacion::MatadoPor
            | TipoRelacion::HeridoPor
            | TipoRelacion::IncendiadoPor
            | TipoRelacion::LeTemeA
            | TipoRelacion::SigueLaHistoriaDe
            | TipoRelacion::DesconfiaDe => directo(Grupo::Enemigos),
            TipoRelacion::PrisioneroDe
            | TipoRelacion::ApresadoEn
            | TipoRelacion::LiberadoDe
            | TipoRelacion::SalvadoPor => directo(Grupo::Cautiverio),
            TipoRelacion::Sirviente | TipoRelacion::GuardiaDe | TipoRelacion::EsclavoDe => {
                directo(Grupo::Servicio)
            }
            TipoRelacion::PactoCon
            | TipoRelacion::AmigoDe
            | TipoRelacion::TratosCon
            | TipoRelacion::AyudaInteresada
            | TipoRelacion::ComerciaCon
            | TipoRelacion::Vende => directo(Grupo::Trato),
            TipoRelacion::Gobierna | TipoRelacion::Abarca => directo(Grupo::Gobierno),
            TipoRelacion::Conectado
            | TipoRelacion::Bloquea
            | TipoRelacion::AfluenteDe
            | TipoRelacion::OrigenDe => directo(Grupo::Geografia),
            TipoRelacion::Conoce => directo(Grupo::LugaresConocidos),
            TipoRelacion::LuchoEn
            | TipoRelacion::OcurreEn
            | TipoRelacion::ParteDe
            | TipoRelacion::OrdenadoPor
            | TipoRelacion::ConducidoPor
            | TipoRelacion::DefendidoPor => {
                directo(Grupo::Otras)
            }
            TipoRelacion::Desea
            | TipoRelacion::Debe
            | TipoRelacion::Necesita
            | TipoRelacion::EsLlamadoA => {
                if matches!(r.referencia.elemento, ExtremoRelacion::Objeto(_)) {
                    vec![Grupo::Deseos, Grupo::DeseosObjetos]
                } else {
                    vec![Grupo::Deseos, Grupo::DeseosConceptos]
                }
            }
            TipoRelacion::GuardadoEn | TipoRelacion::LlevadoPor | TipoRelacion::PerteneceA => {
                directo(Grupo::Ubicacion)
            }
        },
        VinculoFicha::Hermandad { .. } => directo(Grupo::Familia),
        VinculoFicha::Incorporacion => {
            if matches!(r.referencia.elemento, ExtremoRelacion::Lugar(_)) {
                directo(Grupo::Ubicacion)
            } else {
                directo(Grupo::Colectivos)
            }
        }
        VinculoFicha::Integrante | VinculoFicha::Liderazgo => directo(Grupo::Colectivos),
    }
}

fn ruta_de(entrada: &EntradaFicha) -> Ruta {
    match entrada {
        EntradaFicha::Caracteristica { clave, .. } => ruta_caracteristica(clave),
        EntradaFicha::Relacion(r) => ruta_relacion(r),
    }
}

fn padre_de(ruta: &[Grupo]) -> Option<Ruta> {
    (ruta.len() > 1).then(|| ruta[..ruta.len() - 1].to_vec())
}

fn etiqueta_de(entrada: &EntradaFicha) -> &str {
    match entrada {
        EntradaFicha::Caracteristica { nombre, .. } => nombre,
        EntradaFicha::Relacion(r) => &r.etiqueta,
    }
}

/// Fila visible de la lista: un encabezado de categoría o una entrada.
#[derive(Clone, Debug, Eq, PartialEq)]
enum Fila {
    Encabezado(Ruta),
    Entrada(usize),
}

/// Dónde estaba el foco al reanudar, por identidad y no por índice plano.
#[derive(Clone, Debug)]
enum Foco {
    Encabezado(Ruta),
    Entrada(usize),
}

pub(crate) struct EstadoCampamento {
    vista: VistaCampamento,
    horizontal: usize,
    accion: usize,
    ficha: Option<VistaFicha>,
    /// Fila visible enfocada (encabezado o entrada); ver `filas`.
    fila: Option<usize>,
    /// Categorías que el jugador plegó/desplegó a mano, por elemento y ruta:
    /// la memoria es de cada ficha (personaje, lugar…), no de la sesión, y
    /// vive en este estado, que se descarta al abandonar el campamento. Lo
    /// que no está acá sigue la regla por defecto (ver `colapsada`).
    pliegues: BTreeMap<(ExtremoRelacion, Ruta), bool>,
    pagina: Cell<usize>,
    dimensiones_detalle: Cell<(u16, u16)>,
    error: Option<String>,
    pub(crate) estado_musica: String,
    pub(crate) modo_musica: crate::musica_campamento::ModoMusica,
    pub(crate) musica: Option<crate::musica_campamento::NotasMusicales>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum AccionCampamento {
    EsperarOrdenes,
    DarOrdenes,
    VerPersonajes,
    Musica,
    Abandonar,
}
/// El color de la opción que deja pasar el tiempo: se distingue sin gritar.
const COLOR_TIEMPO: ratatui::style::Color = ratatui::style::Color::Rgb(206, 170, 122);
impl AccionCampamento {
    fn intencion(self, campamento: desert_tiger_app::IdCampamento) -> Option<IntencionFrontend> {
        match self {
            Self::Abandonar => Some(IntencionFrontend::AbandonarCampamento { campamento }),
            Self::EsperarOrdenes => Some(IntencionFrontend::EsperarOrdenes { campamento }),
            Self::DarOrdenes => Some(IntencionFrontend::DarOrdenes { campamento }),
            Self::Musica | Self::VerPersonajes => None,
        }
    }
    fn nombre(self) -> &'static str {
        match self {
            Self::Musica => "Música",
            Self::VerPersonajes => "Ver a los personajes",
            Self::Abandonar => "Abandonar campamento",
            Self::EsperarOrdenes => "Esperar órdenes",
            Self::DarOrdenes => "Dar órdenes",
        }
    }
}
fn acciones_campamento(puede_esperar: bool, puede_ordenar: bool) -> Vec<AccionCampamento> {
    let mut acciones = vec![];
    if puede_esperar {
        acciones.push(AccionCampamento::EsperarOrdenes);
    }
    if puede_ordenar {
        acciones.push(AccionCampamento::DarOrdenes);
    }
    acciones.extend([
        AccionCampamento::VerPersonajes,
        AccionCampamento::Musica,
        AccionCampamento::Abandonar,
    ]);
    acciones
}
impl EstadoCampamento {
    pub(crate) fn nuevo(vista: VistaCampamento, partida: &Partida) -> Self {
        let horizontal = vista.integrantes.len().saturating_sub(1);
        let mut estado = Self {
            vista,
            horizontal,
            accion: 0,
            ficha: None,
            fila: None,
            pliegues: BTreeMap::new(),
            pagina: Cell::new(0),
            dimensiones_detalle: Cell::new((53, 6)),
            error: None,
            estado_musica: String::new(),
            modo_musica: Default::default(),
            musica: None,
        };
        // La ficha queda lista, pero lo primero que se ve es el menú.
        estado.seleccionar(horizontal, partida);
        estado.seleccionar(estado.vista.integrantes.len(), partida);
        estado
    }

    pub(crate) fn reanudar(mut self, vista: VistaCampamento, partida: &Partida) -> Self {
        let elemento = self.ficha.as_ref().map(|f| f.elemento);
        let foco = match self.fila_enfocada() {
            Some(Fila::Encabezado(ruta)) => Some(Foco::Encabezado(ruta)),
            Some(Fila::Entrada(i)) => Some(Foco::Entrada(i)),
            None => None,
        };
        let fila_anterior = self.fila;
        self.vista = vista;
        self.horizontal = self.horizontal.min(self.vista.integrantes.len());
        self.accion = self.accion.min(self.acciones().len().saturating_sub(1));
        if let Some(elemento) = elemento
            && !self.abrir(elemento, partida)
        {
            self.seleccionar(0, partida);
        }
        // Restaurar el foco por identidad (encabezado o entrada), no por
        // índice plano: las categorías plegadas pudieron cambiar las filas.
        let restaurado = match &foco {
            Some(Foco::Encabezado(ruta)) => self
                .filas()
                .iter()
                .position(|f| matches!(f, Fila::Encabezado(r) if r == ruta)),
            Some(Foco::Entrada(i)) if self.ficha.as_ref().is_some_and(|f| *i < f.entradas.len()) => {
                let destino = *i;
                self.enfocar_entrada(destino);
                self.fila
            }
            _ => None,
        };
        if restaurado.is_none() {
            let n = self.filas().len();
            self.fila = fila_anterior
                .filter(|&i| i < n)
                .or_else(|| (n > 0).then_some(n - 1))
                .or(self.fila.filter(|_| n > 0));
        }
        self.musica = None;
        self
    }
    fn acciones(&self) -> Vec<AccionCampamento> {
        acciones_campamento(self.vista.puede_esperar_ordenes, self.vista.puede_ordenar)
    }
    fn esperando(&self) -> bool {
        self.saliendo()
            && self.acciones().get(self.accion) == Some(&AccionCampamento::EsperarOrdenes)
    }
    fn saliendo(&self) -> bool {
        self.horizontal == self.vista.integrantes.len()
    }

    /// El árbol de la ficha actual: ruta de cada hoja → índices de entrada,
    /// ordenados por la etiqueta visible dentro de la hoja.
    fn arbol(&self) -> BTreeMap<Ruta, Vec<usize>> {
        let mut arbol: BTreeMap<Ruta, Vec<usize>> = BTreeMap::new();
        if let Some(ficha) = &self.ficha {
            for (i, entrada) in ficha.entradas.iter().enumerate() {
                arbol.entry(ruta_de(entrada)).or_default().push(i);
            }
            for indices in arbol.values_mut() {
                indices.sort_by(|&a, &b| {
                    etiqueta_de(&ficha.entradas[a])
                        .cmp(etiqueta_de(&ficha.entradas[b]))
                        .then(a.cmp(&b))
                });
            }
        }
        arbol
    }

    fn conteo(arbol: &BTreeMap<Ruta, Vec<usize>>, ruta: &[Grupo]) -> usize {
        arbol
            .iter()
            .filter(|(hoja, _)| hoja.starts_with(ruta))
            .map(|(_, v)| v.len())
            .sum()
    }

    /// Si una categoría está plegada para el elemento de la ficha actual:
    /// manda lo que eligió el jugador para ese elemento; si no eligió nada,
    /// Salud siempre desplegada y el resto plegado desde 4 ítems.
    fn colapsada(&self, arbol: &BTreeMap<Ruta, Vec<usize>>, ruta: &[Grupo]) -> bool {
        match self.ficha.as_ref() {
            Some(ficha) => Self::colapsada_en(&self.pliegues, ficha.elemento, arbol, ruta),
            None => false,
        }
    }

    fn colapsada_en(
        pliegues: &BTreeMap<(ExtremoRelacion, Ruta), bool>,
        elemento: ExtremoRelacion,
        arbol: &BTreeMap<Ruta, Vec<usize>>,
        ruta: &[Grupo],
    ) -> bool {
        if let Some(&plegada) = pliegues.get(&(elemento, ruta.to_vec())) {
            return plegada;
        }
        ruta != [Grupo::Salud] && Self::conteo(arbol, ruta) >= 4
    }

    /// Filas visibles ahora: encabezados y entradas no plegadas, en el orden
    /// de las categorías.
    fn filas(&self) -> Vec<Fila> {
        if self.ficha.is_none() {
            return vec![];
        }
        let arbol = self.arbol();
        let mut filas = vec![];
        fn emitir(
            prefijo: &[Grupo],
            elemento: ExtremoRelacion,
            arbol: &BTreeMap<Ruta, Vec<usize>>,
            pliegues: &BTreeMap<(ExtremoRelacion, Ruta), bool>,
            salida: &mut Vec<Fila>,
        ) {
            let mut hijos: Vec<Grupo> = vec![];
            for hoja in arbol.keys() {
                if hoja.len() > prefijo.len()
                    && hoja.starts_with(prefijo)
                    && !hijos.contains(&hoja[prefijo.len()])
                {
                    hijos.push(hoja[prefijo.len()]);
                }
            }
            hijos.sort_unstable();
            for hijo in hijos {
                let mut ruta = prefijo.to_vec();
                ruta.push(hijo);
                let plegada = EstadoCampamento::colapsada_en(pliegues, elemento, arbol, &ruta);
                if plegada {
                    salida.push(Fila::Encabezado(ruta.clone()));
                } else {
                    if let Some(indices) = arbol.get(&ruta) {
                        salida.extend(indices.iter().map(|&i| Fila::Entrada(i)));
                    }
                    emitir(&ruta, elemento, arbol, pliegues, salida);
                }
            }
        }
        let elemento = self.ficha.as_ref().expect("hay ficha: se cortó arriba").elemento;
        emitir(&[], elemento, &arbol, &self.pliegues, &mut filas);
        filas
    }

    fn fila_enfocada(&self) -> Option<Fila> {
        self.fila.and_then(|i| self.filas().get(i).cloned())
    }

    fn alternar(&mut self, ruta: &Ruta) {
        let Some(elemento) = self.ficha.as_ref().map(|f| f.elemento) else {
            return;
        };
        let arbol = self.arbol();
        let actual = self.colapsada(&arbol, ruta);
        self.pliegues.insert((elemento, ruta.clone()), !actual);
        self.pagina.set(0);
        // Si se plegó una categoría y el foco quedó en una fila que ya no se
        // ve, el foco baja a su encabezado.
        let filas = self.filas();
        let sigue = self
            .fila
            .and_then(|i| filas.get(i))
            .is_some_and(|f| matches!(f, Fila::Encabezado(r) if r == ruta));
        if !sigue {
            // Al desplegar, el encabezado desaparece: el foco baja a su
            // primera fila hija. Al plegar desde un encabezado, queda en él.
            if let Some(pos) = filas.iter().position(|f| match f {
                Fila::Encabezado(r) => r != ruta && r.starts_with(ruta.as_slice()),
                Fila::Entrada(i) => self
                    .ficha
                    .as_ref()
                    .and_then(|fi| fi.entradas.get(*i))
                    .is_some_and(|e| ruta_de(e).starts_with(ruta.as_slice())),
            }) {
                self.fila = Some(pos);
            } else if let Some(pos) = filas
                .iter()
                .position(|f| matches!(f, Fila::Encabezado(r) if r == ruta))
            {
                self.fila = Some(pos);
            }
        }
    }

    /// Retroceso: colapsa la categoría más interna que contiene al foco y
    /// deja el foco en su encabezado; si el foco ya está en un encabezado
    /// plegado, colapsa su padre. En la raíz plegada no hace nada.
    fn retroceder(&mut self) {
        let arbol = self.arbol();
        let Some(foco) = self.fila_enfocada() else {
            return;
        };
        let ruta_destino = match &foco {
            Fila::Entrada(i) => self
                .ficha
                .as_ref()
                .and_then(|f| f.entradas.get(*i).map(|e| ruta_de(e))),
            Fila::Encabezado(ruta) => {
                if self.colapsada(&arbol, ruta) {
                    padre_de(ruta)
                } else {
                    Some(ruta.clone())
                }
            }
        };
        let Some(mut destino) = ruta_destino else {
            return;
        };
        let Some(elemento) = self.ficha.as_ref().map(|f| f.elemento) else {
            return;
        };
        loop {
            self.pliegues.insert((elemento, destino.clone()), true);
            let filas = self.filas();
            if let Some(pos) = filas
                .iter()
                .position(|f| matches!(f, Fila::Encabezado(r) if *r == destino))
            {
                self.fila = Some(pos);
                break;
            }
            // El padre también quedó oculto por otro pliegue: seguir subiendo.
            match padre_de(&destino) {
                Some(padre) => destino = padre,
                None => break,
            }
        }
        self.pagina.set(0);
    }

    /// Enfoca la entrada plana `i`, desplegando su camino.
    fn enfocar_entrada(&mut self, i: usize) {
        if let Some(entrada) = self.ficha.as_ref().and_then(|f| f.entradas.get(i)) {
            let ruta = ruta_de(entrada);
            if let Some(elemento) = self.ficha.as_ref().map(|f| f.elemento) {
                for k in 1..=ruta.len() {
                    self.pliegues.insert((elemento, ruta[..k].to_vec()), false);
                }
            }
        }
        self.fila = self.filas().iter().position(|f| matches!(f, Fila::Entrada(x) if *x == i));
    }

    #[cfg(test)]
    fn entrada_enfocada(&self) -> Option<usize> {
        match self.fila_enfocada() {
            Some(Fila::Entrada(i)) => Some(i),
            _ => None,
        }
    }

    fn abrir(&mut self, elemento: ExtremoRelacion, partida: &Partida) -> bool {
        match partida.consultar_ficha(self.vista.id, elemento) {
            Ok(ficha) => {
                self.fila = (!ficha.entradas.is_empty()).then_some(0);
                self.ficha = Some(ficha);
                self.pagina.set(0);
                self.error = None;
                true
            }
            Err(error) => {
                self.error = Some(error.to_string());
                false
            }
        }
    }

    fn seleccionar(&mut self, indice: usize, partida: &Partida) {
        if indice >= self.vista.integrantes.len() {
            self.horizontal = indice;
            self.fila = None;
            self.error = None;
        } else if let Some(actor) = self.vista.integrantes.get(indice).map(|a| a.actor)
            && self.abrir(ExtremoRelacion::Actor(actor), partida)
        {
            self.horizontal = indice;
        }
    }

    pub(crate) fn manejar(
        &mut self,
        tecla: KeyCode,
        partida: &Partida,
    ) -> Option<IntencionFrontend> {
        match tecla {
            KeyCode::Left => {
                let n = self.vista.integrantes.len() + 1;
                self.seleccionar((self.horizontal + n - 1) % n, partida);
            }
            KeyCode::Right => self.seleccionar(
                (self.horizontal + 1) % (self.vista.integrantes.len() + 1),
                partida,
            ),
            // De una ficha se vuelve al menú; en el menú, a la salida.
            KeyCode::Esc if self.saliendo() => {
                self.accion = self.acciones().len() - 1;
            }
            KeyCode::Esc => self.seleccionar(self.vista.integrantes.len(), partida),
            KeyCode::Enter
                if self.saliendo()
                    && self.acciones().get(self.accion)
                        == Some(&AccionCampamento::VerPersonajes) =>
            {
                self.seleccionar(self.vista.integrantes.len().saturating_sub(1), partida);
            }
            KeyCode::Enter
                if self.saliendo()
                    && self.acciones().get(self.accion) == Some(&AccionCampamento::Musica) =>
            {
                self.modo_musica = self.modo_musica.siguiente();
            }
            KeyCode::Enter if self.saliendo() => {
                return self
                    .acciones()
                    .get(self.accion)
                    .and_then(|a| a.intencion(self.vista.id));
            }
            KeyCode::Enter => match self.fila_enfocada() {
                Some(Fila::Encabezado(ruta)) => self.alternar(&ruta),
                Some(Fila::Entrada(i)) => {
                    let destino = self
                        .ficha
                        .as_ref()
                        .and_then(|f| f.entradas.get(i))
                        .and_then(|e| match e {
                            EntradaFicha::Relacion(r) => Some(r.referencia.elemento),
                            EntradaFicha::Caracteristica { .. } => None,
                        });
                    if let Some(destino) = destino {
                        self.abrir(destino, partida);
                    }
                }
                None => {}
            },
            KeyCode::Backspace if !self.saliendo() => self.retroceder(),
            KeyCode::Up | KeyCode::Down if self.saliendo() => {
                self.accion = if tecla == KeyCode::Up {
                    self.accion.saturating_sub(1)
                } else {
                    (self.accion + 1).min(self.acciones().len() - 1)
                };
            }
            KeyCode::Up | KeyCode::Down if !self.saliendo() => {
                let n = self.filas().len();
                if n > 0 {
                    let i = self.fila.unwrap_or(0);
                    self.fila = Some(if tecla == KeyCode::Up {
                        i.saturating_sub(1)
                    } else {
                        (i + 1).min(n - 1)
                    });
                    self.pagina.set(0);
                }
            }
            KeyCode::PageUp if !self.saliendo() => {
                self.pagina.set(self.pagina.get().saturating_sub(1))
            }
            KeyCode::PageDown if !self.saliendo() => self
                .pagina
                .set((self.pagina.get() + 1).min(self.paginas().len().saturating_sub(1))),
            _ => {}
        }
        None
    }

    fn detalle_encabezado(&self, ruta: &[Grupo]) -> String {
        let Some(ficha) = &self.ficha else {
            return "Sin características ni relaciones".into();
        };
        let arbol = self.arbol();
        let total = Self::conteo(&arbol, ruta);
        let mut nombres: Vec<&str> = vec![];
        for (hoja, indices) in &arbol {
            if hoja.starts_with(ruta) {
                nombres.extend(
                    indices
                        .iter()
                        .map(|&i| etiqueta_de(&ficha.entradas[i])),
                );
            }
        }
        let preview = nombres.iter().take(6).cloned().collect::<Vec<_>>().join(", ");
        let resto = total.saturating_sub(6);
        let grupo = *ruta.last().expect("ruta no vacía");
        format!(
            "{} ({total})\n{}{}\nEnter: desplegar · Retroceso: colapsar y subir",
            grupo.nombre(),
            preview,
            if resto > 0 {
                format!(" y {resto} más")
            } else {
                String::new()
            }
        )
    }

    fn detalle(&self) -> String {
        let Some(ficha) = &self.ficha else {
            return "No se pudo abrir la ficha. Esc permite enfocar Salir.".into();
        };
        let foco = self.fila_enfocada();
        let entrada = match &foco {
            Some(Fila::Entrada(i)) => ficha.entradas.get(*i),
            _ => None,
        };
        let mut texto = match entrada {
            Some(EntradaFicha::Caracteristica {
                clave,
                nombre,
                descripcion,
            }) => format!(
                "{nombre} ({clave})\n{}",
                descripcion
                    .as_deref()
                    .unwrap_or("Sin descripción disponible")
            ),
            Some(EntradaFicha::Relacion(r)) => format!(
                "{}\n{}\n{}\nEnter: abrir ficha",
                r.etiqueta, r.referencia.nombre, r.referencia.texto
            ),
            None => match &foco {
                Some(Fila::Encabezado(ruta)) => self.detalle_encabezado(ruta),
                _ => "Sin características ni relaciones".into(),
            },
        };
        if let Some(EntradaFicha::Relacion(r)) = entrada
            && let Some(explicacion) = &r.explicacion
        {
            texto.push_str(&format!("\n{explicacion}"));
        }
        texto.push_str(&format!("\n\nFicha: {}", ficha.nombre));
        if let Some(ubicacion) = &ficha.ubicacion {
            texto.push_str(&format!(
                "\nUbicación: {}",
                match ubicacion {
                    desert_tiger_app::VistaUbicacionActor::EnLugar { nombre, .. } =>
                        nombre.as_str(),
                    desert_tiger_app::VistaUbicacionActor::FueraDelEscenario =>
                        "Fuera de la región",
                }
            ));
        }
        if let Some(bio) = &ficha.biografia {
            let titulo = match ficha.elemento {
                ExtremoRelacion::Actor(_) => "Biografía",
                ExtremoRelacion::Objeto(_)
                | ExtremoRelacion::Lugar(_)
                | ExtremoRelacion::Concepto(_)
                | ExtremoRelacion::Evento(_)
                | ExtremoRelacion::Colectivo(_) => "Descripción",
            };
            texto.push_str(&format!(
                "\n\n{titulo} de {}\n{}",
                ficha.nombre,
                if bio.trim().is_empty() {
                    "Sin biografía disponible"
                } else {
                    bio
                }
            ));
        }
        texto
    }

    fn paginas(&self) -> Vec<String> {
        let (ancho, alto) = self.dimensiones_detalle.get();
        envolver(&self.detalle(), usize::from(ancho.max(1)))
            .chunks(usize::from(alto.max(1)))
            .map(|p| p.join("\n"))
            .collect()
    }

    pub(crate) fn contexto(&self) -> String {
        if let Some(error) = &self.error {
            return format!("Error: {error}");
        }
        if self.saliendo() && self.acciones().get(self.accion) == Some(&AccionCampamento::Musica) {
            return "Enter: cambiar entre A gusto, Todo el tiempo y No tocar. Requiere un músico en el grupo.".into();
        }
        if self.saliendo()
            && self.acciones().get(self.accion) == Some(&AccionCampamento::VerPersonajes)
        {
            return "Cómo es y a quién conoce cada uno del grupo. Enter: ver; Esc vuelve a este menú.".into();
        }
        if self.saliendo()
            && self.acciones().get(self.accion) == Some(&AccionCampamento::DarOrdenes)
        {
            return "Mandar a tu compañía, si encabezás una, o a quien está a tu servicio. Enter: elegir a quién.".into();
        }
        if self.esperando() && self.vista.libre {
            return "Dejar pasar los días en este lugar. Enter confirma; Esc cancela durante la espera.".into();
        }
        if self.esperando() && self.vista.preso {
            return "Dejar pasar el tiempo, un mes por vez. Enter confirma; Esc cancela durante la espera.".into();
        }
        if self.esperando() {
            return "Esperar órdenes: ver el mapa y dejar pasar el tiempo. Enter confirma; Esc cancela durante la espera.".into();
        }
        if self.saliendo() {
            return if self.vista.descanso_cubierto {
                "Abandonar el campamento sin añadir tiempo. Enter confirma."
            } else {
                "Abandonar el campamento hará pasar un día. Enter confirma."
            }
            .into();
        }
        let contexto = format!(
            "Ficha: {} | Selector: {}",
            self.ficha
                .as_ref()
                .map(|f| f.nombre.as_str())
                .unwrap_or("Sin ficha"),
            self.vista
                .integrantes
                .get(self.horizontal)
                .map(|a| a.nombre.as_str())
                .unwrap_or("Salir")
        );
        self.vista
            .colectivo
            .as_ref()
            .map(|c| format!("Dentro de: {} | {contexto}", c.nombre))
            .unwrap_or(contexto)
    }

    pub(crate) fn dibujar(
        &self,
        frame: &mut Frame<'_>,
        area: Rect,
        mundo: &VistaMundo,
        recursos: &RecursosVisuales,
        reloj: &crate::animacion::RelojVisual,
    ) {
        let alto = mundo
            .companeros
            .iter()
            .chain(std::iter::once(&mundo.jugador))
            .map(|a| a.retrato.base().alto())
            .chain(std::iter::once(recursos.alto_fogata()))
            .max()
            .unwrap_or(0);
        let alto_arte = u16::try_from(alto)
            .unwrap_or(u16::MAX)
            .min(area.height.saturating_sub(6));
        let ficha_alto = area.height - alto_arte;
        let arte = Rect::new(area.x, area.y + ficha_alto, area.width, alto_arte);
        let fin_retratos = dibujar_retratos(
            frame,
            area,
            arte,
            mundo,
            recursos,
            reloj.paso_250_ms(),
            self.musica.is_some(),
        );
        if let Some(musica) = self.musica {
            crate::musica_campamento::dibujar_notas(
                frame,
                area,
                arte,
                mundo,
                musica,
                recursos.ui.destacado,
            );
        }
        let fogata_x = fin_retratos.saturating_add(1);
        let fogata_y = i64::from(area.bottom())
            .saturating_sub(i64::try_from(recursos.alto_fogata()).unwrap_or(i64::MAX));
        if let Some(configuracion) = &recursos.efecto_fogata {
            crate::fogata::dibujar(
                frame.buffer_mut(),
                arte,
                (fogata_x, fogata_y),
                reloj.instante_ms(),
                configuracion,
                &recursos.paleta,
            );
        } else {
            for (y, fila) in recursos.fogata.iter().enumerate() {
                for (x, c) in fila.chars().enumerate() {
                    if c == ' ' {
                        continue;
                    }
                    let px = fogata_x.saturating_add(i64::try_from(x).unwrap_or(i64::MAX));
                    let py = fogata_y.saturating_add(i64::try_from(y).unwrap_or(i64::MAX));
                    if px >= i64::from(arte.x)
                        && px < i64::from(arte.right())
                        && py >= i64::from(arte.y)
                        && py < i64::from(arte.bottom())
                        && let (Ok(x), Ok(y)) = (u16::try_from(px), u16::try_from(py))
                        && let Some(celda) = frame.buffer_mut().cell_mut((x, y))
                    {
                        celda.set_char(c).set_style(recursos.estilo_fogata);
                    }
                }
            }
        }
        if self.saliendo() {
            let normal = recursos.ui.texto_normal.fg(ratatui::style::Color::Cyan);
            let mut lineas = vec![
                Line::styled("Acciones del campamento", normal),
                Line::default(),
            ];
            for (i, accion) in self.acciones().iter().enumerate() {
                let tiempo = *accion == AccionCampamento::EsperarOrdenes;
                let texto = if *accion == AccionCampamento::Musica {
                    format!("Música: {} (Enter para cambiar)", self.modo_musica.nombre())
                } else if (self.vista.preso || self.vista.libre) && tiempo {
                    "Dejar pasar el tiempo".to_owned()
                } else {
                    accion.nombre().to_owned()
                };
                let estilo = if tiempo { normal.fg(COLOR_TIEMPO) } else { normal };
                lineas.push(if i == self.accion {
                    Line::styled(format!("> {texto}"), estilo.add_modifier(Modifier::BOLD))
                } else {
                    Line::styled(format!("  {texto}"), estilo)
                });
            }
            lineas.push(Line::default());
            for texto in [
                self.estado_musica.clone(),
                self.contexto(),
                "↑/↓: elegir acción · Enter: confirmar · ←/→: cambiar sección".to_owned(),
            ] {
                lineas.push(Line::styled(texto, normal));
            }
            frame.render_widget(
                Paragraph::new(lineas),
                Rect::new(area.x, area.y, area.width, ficha_alto),
            );
            return;
        }
        let titulo = self
            .ficha
            .as_ref()
            .map(|f| {
                format!(
                    "{}: {}",
                    match f.elemento {
                        ExtremoRelacion::Actor(_) => "Actor",
                        ExtremoRelacion::Objeto(_) => "Objeto",
                        ExtremoRelacion::Lugar(_) => "Lugar",
                        ExtremoRelacion::Concepto(_) => "Concepto",
                        ExtremoRelacion::Evento(_) => "Evento",
                        ExtremoRelacion::Colectivo(_) => "Colectivo",
                    },
                    f.nombre
                )
            })
            .unwrap_or_else(|| "Campamento".into());
        frame.render_widget(
            Paragraph::new(titulo).style(recursos.ui.titulo),
            Rect::new(area.x, area.y, area.width, 1),
        );
        let ancho_lista = (area.width / 3).clamp(24, 36);
        let cuerpo_alto = ficha_alto.saturating_sub(2).max(1);
        let detalle = Rect::new(
            area.x + ancho_lista + 1,
            area.y + 1,
            area.width - ancho_lista - 1,
            cuerpo_alto,
        );
        self.dimensiones_detalle
            .set((detalle.width, detalle.height));
        let paginas = self.paginas();
        let pagina = self.pagina.get().min(paginas.len().saturating_sub(1));
        self.pagina.set(pagina);
        if let Some(texto) = paginas.get(pagina) {
            frame.render_widget(
                Paragraph::new(texto.as_str()).style(recursos.ui.texto_normal),
                detalle,
            );
        }
        let arbol = self.arbol();
        let filas = self.filas();
        let total = filas.len();
        let primero = self
            .fila
            .unwrap_or(0)
            .saturating_sub(usize::from(cuerpo_alto) - 1);
        if let Some(ficha) = &self.ficha {
            for (pos, fila) in filas
                .iter()
                .enumerate()
                .skip(primero)
                .take(usize::from(cuerpo_alto))
            {
                let seleccionado = self.fila == Some(pos);
                let linea = match fila {
                    Fila::Encabezado(ruta) => linea_encabezado(
                        ruta,
                        Self::conteo(&arbol, ruta),
                        seleccionado,
                        recursos.ascii,
                        recursos.ui.foco,
                    ),
                    Fila::Entrada(i) => {
                        let entrada = &ficha.entradas[*i];
                        linea_entrada(
                            entrada,
                            &ruta_de(entrada),
                            seleccionado,
                            recursos.ascii,
                            recursos.ui.foco,
                            recursos.ui.texto_normal,
                        )
                    }
                };
                frame.render_widget(
                    Paragraph::new(linea),
                    Rect::new(area.x, area.y + 1 + (pos - primero) as u16, ancho_lista, 1),
                );
            }
        }
        frame.render_widget(
            Paragraph::new(format!(
                "Información {}/{} | Texto {}/{} — PgUp/PgDn para leer",
                self.fila.map(|i| i + 1).unwrap_or(0),
                total,
                pagina + 1,
                paginas.len()
            ))
            .style(recursos.ui.secundario),
            Rect::new(area.x, area.y + ficha_alto - 1, area.width, 1),
        );
    }
}

pub(crate) fn envolver(texto: &str, ancho: usize) -> Vec<String> {
    let mut filas = Vec::new();
    for parrafo in texto.split('\n') {
        let mut fila = String::new();
        let mut usado = 0;
        for c in parrafo.chars() {
            let n = UnicodeWidthChar::width(c).unwrap_or(0);
            if usado + n > ancho && !fila.is_empty() {
                filas.push(std::mem::take(&mut fila));
                usado = 0;
            }
            fila.push(c);
            usado += n;
        }
        filas.push(fila);
    }
    filas
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use desert_tiger_app::{ConfiguracionPartida, IdActor, IdLugar, VistaSesion, cargar_contenido};
    use ratatui::{Terminal, backend::TestBackend};
    use std::path::PathBuf;

    fn escenario() -> (Partida, EstadoCampamento, RecursosVisuales) {
        let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let contenido = cargar_contenido(&raiz.join("content/base")).unwrap();
        let mut partida =
            Partida::nueva(&contenido, ConfiguracionPartida { semilla: Some(7) }).unwrap();
        let VistaSesion::Acampando(vista) = partida
            .procesar(IntencionFrontend::ComenzarCampamento)
            .unwrap()
        else {
            panic!()
        };
        let mut estado = EstadoCampamento::nuevo(vista, &partida);
        // Lo primero es el menú; las pruebas miran las fichas.
        assert!(estado.saliendo());
        estado.accion = estado
            .acciones()
            .iter()
            .position(|a| *a == AccionCampamento::VerPersonajes)
            .unwrap();
        estado.manejar(KeyCode::Enter, &partida);
        (
            partida,
            estado,
            RecursosVisuales::cargar(&raiz.join("assets/terminal")).unwrap(),
        )
    }

    #[test]
    fn la_referencia_de_deseo_abre_y_dibuja_un_concepto() {
        let (p, mut e, recursos) = escenario();
        let deseada = e.ficha.as_ref().unwrap().entradas.iter().position(|entrada| {
            matches!(entrada, EntradaFicha::Relacion(r) if r.etiqueta.starts_with("Desea:"))
        }).unwrap();
        e.enfocar_entrada(deseada);
        assert!(e.entrada_enfocada().is_some());
        e.manejar(KeyCode::Enter, &p);
        let ficha = e.ficha.as_ref().unwrap();
        assert!(matches!(ficha.elemento, ExtremoRelacion::Concepto(_)));
        assert_eq!(ficha.nombre, "Recuperar el trono del Drâa");
        let mut terminal = Terminal::new(TestBackend::new(100, 30)).unwrap();
        terminal
            .draw(|f| {
                e.dibujar(
                    f,
                    Rect::new(0, 0, 100, 28),
                    &p.mundo_visible(),
                    &recursos,
                    &crate::animacion::RelojVisual::default(),
                )
            })
            .unwrap();
        let texto: String = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(texto.contains("Recuperar el trono del Drâa"));
        assert!(texto.contains("Concepto"));
    }

    #[test]
    fn ficha_real_del_rey_navega_por_asesinato_y_hermandad_con_explicacion() {
        let (p, mut e, recursos) = escenario();
        let antes = p.mundo_visible();
        let padre_rey = e.ficha.as_ref().unwrap().entradas.iter().position(
            |entrada| matches!(entrada, EntradaFicha::Relacion(r) if r.etiqueta == "Padre: Rey"),
        ).unwrap();
        e.enfocar_entrada(padre_rey);
        e.manejar(KeyCode::Enter, &p);
        assert_eq!(e.ficha.as_ref().unwrap().nombre, "Rey");
        assert!(e.detalle().contains("Fuera de la región"));
        let asesino = e
            .ficha
            .as_ref()
            .unwrap()
            .entradas
            .iter()
            .position(
                |x| matches!(x,EntradaFicha::Relacion(r) if r.etiqueta.starts_with("Matado por:")),
            )
            .unwrap();
        e.enfocar_entrada(asesino);
        e.manejar(KeyCode::Enter, &p);
        assert_eq!(e.ficha.as_ref().unwrap().nombre, "Hermano del rey");
        let parentesco=e.ficha.as_ref().unwrap().entradas.iter().position(|x|matches!(x,EntradaFicha::Relacion(r) if matches!(r.vinculo,desert_tiger_app::VinculoFicha::Hermandad{..}))).unwrap();
        e.enfocar_entrada(parentesco);
        assert!(
            e.detalle()
                .contains("Progenitores en común: Abuelo paterno, Abuela paterna")
        );
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal
            .draw(|f| {
                e.dibujar(
                    f,
                    Rect::new(0, 0, 80, 22),
                    &p.mundo_visible(),
                    &recursos,
                    &crate::animacion::RelojVisual::default(),
                )
            })
            .unwrap();
        let paginas = e.paginas().len();
        let mut explicacion = false;
        for _ in 0..paginas {
            terminal
                .draw(|f| {
                    e.dibujar(
                        f,
                        Rect::new(0, 0, 80, 22),
                        &p.mundo_visible(),
                        &recursos,
                        &crate::animacion::RelojVisual::default(),
                    )
                })
                .unwrap();
            let texto: String = terminal
                .backend()
                .buffer()
                .content
                .iter()
                .map(|c| c.symbol())
                .collect();
            explicacion |= texto.contains("Progenitores en común");
            e.manejar(KeyCode::PageDown, &p);
        }
        assert!(explicacion);
        e.manejar(KeyCode::Enter, &p);
        assert_eq!(e.ficha.as_ref().unwrap().nombre, "Rey");
        e.manejar(KeyCode::Left, &p);
        assert_eq!(e.ficha.as_ref().unwrap().nombre, "Sirviente");
        assert_eq!(p.mundo_visible(), antes);
    }

    #[test]
    fn focos_referencias_externas_ciclos_y_salida_no_alteran_el_grupo() {
        let (p, mut e, _) = escenario();
        let antes = p.mundo_visible();
        assert_eq!(e.horizontal, e.vista.integrantes.len() - 1);
        assert_eq!(e.ficha.as_ref().unwrap().nombre, "Príncipe Perdido");
        assert_eq!(e.fila, Some(0));
        e.manejar(KeyCode::Right, &p);
        assert!(e.saliendo());
        e.manejar(KeyCode::Right, &p);
        assert_eq!(e.horizontal, 0);
        for _ in 0..200 {
            e.manejar(KeyCode::Down, &p);
        }
        assert_eq!(e.fila, Some(e.filas().len() - 1));
        for _ in 0..200 {
            e.manejar(KeyCode::Up, &p);
        }
        assert_eq!(e.fila, Some(0));
        // Lugar con Conoce entrante del cazador, un Actor externo sin retrato.
        assert!(e.abrir(
            ExtremoRelacion::Lugar(IdLugar::desde_posicion(2).unwrap()),
            &p
        ));
        let cazador = ExtremoRelacion::Actor(IdActor::desde_posicion(2).unwrap());
        for _ in 0..30 {
            let indice = e
                .ficha
                .as_ref()
                .unwrap()
                .entradas
                .iter()
                .position(
                    |x| matches!(x,EntradaFicha::Relacion(r) if r.referencia.elemento == cazador),
                )
                .unwrap();
            e.enfocar_entrada(indice);
            e.manejar(KeyCode::Enter, &p);
            assert_eq!(e.ficha.as_ref().unwrap().elemento, cazador);
            let indice = e.ficha.as_ref().unwrap().entradas.iter().position(|x| matches!(x,EntradaFicha::Relacion(r) if r.referencia.elemento == ExtremoRelacion::Lugar(IdLugar::desde_posicion(2).unwrap()))).unwrap();
            e.enfocar_entrada(indice);
            e.manejar(KeyCode::Enter, &p);
        }
        e.manejar(KeyCode::Right, &p);
        assert_eq!(e.horizontal, 1);
        assert_eq!(e.ficha.as_ref().unwrap().nombre, "Sirviente");
        let ficha = e.ficha.clone();
        let indice = e.fila;
        let horizontal = e.horizontal;
        assert!(!e.abrir(
            ExtremoRelacion::Actor(IdActor::desde_posicion(999).unwrap()),
            &p
        ));
        assert_eq!(e.ficha, ficha);
        assert_eq!(e.fila, indice);
        assert_eq!(e.horizontal, horizontal);
        e.manejar(KeyCode::Esc, &p);
        e.manejar(KeyCode::Esc, &p);
        assert!(matches!(
            e.manejar(KeyCode::Enter, &p),
            Some(IntencionFrontend::AbandonarCampamento { .. })
        ));
        assert_eq!(p.mundo_visible(), antes);
    }

    #[test]
    fn render_minimo_pagina_biografia_y_conserva_lista_al_redimensionar() {
        let (p, mut e, mut r) = escenario();
        r.efecto_fogata = None;
        let ficha = e.ficha.as_mut().unwrap();
        ficha.biografia = Some(format!(
            "{}\nFINBIO",
            "Una historia para leer completa. ".repeat(100)
        ));
        ficha.entradas = (0..100)
            .map(|i| EntradaFicha::Caracteristica {
                clave: format!("entrada{i}"),
                nombre: format!("Entrada {i}"),
                descripcion: Some("Una explicación".into()),
            })
            .collect();
        e.enfocar_entrada(99);
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal
            .draw(|f| {
                e.dibujar(
                    f,
                    Rect::new(0, 0, 80, 22),
                    &p.mundo_visible(),
                    &r,
                    &crate::animacion::RelojVisual::default(),
                )
            })
            .unwrap();
        assert_eq!(terminal.backend().buffer()[(59, 18)].symbol(), "/");
        let lineas: String = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(lineas.contains("Entrada 99"));
        let mut fin = false;
        for _ in 0..e.paginas().len() {
            terminal
                .draw(|f| {
                    e.dibujar(
                        f,
                        Rect::new(0, 0, 80, 22),
                        &p.mundo_visible(),
                        &r,
                        &crate::animacion::RelojVisual::default(),
                    )
                })
                .unwrap();
            let texto: String = terminal
                .backend()
                .buffer()
                .content
                .iter()
                .map(|c| c.symbol())
                .collect();
            fin |= texto.contains("FINBIO");
            e.manejar(KeyCode::PageDown, &p);
        }
        assert!(fin, "toda la biografía debe poder leerse");
        terminal.backend_mut().resize(120, 40);
        terminal.resize(Rect::new(0, 0, 120, 40)).unwrap();
        terminal
            .draw(|f| {
                e.dibujar(
                    f,
                    Rect::new(0, 0, 120, 38),
                    &p.mundo_visible(),
                    &r,
                    &crate::animacion::RelojVisual::default(),
                )
            })
            .unwrap();
        terminal.backend_mut().resize(80, 24);
        terminal.resize(Rect::new(0, 0, 80, 24)).unwrap();
        terminal
            .draw(|f| {
                e.dibujar(
                    f,
                    Rect::new(0, 0, 80, 22),
                    &p.mundo_visible(),
                    &r,
                    &crate::animacion::RelojVisual::default(),
                )
            })
            .unwrap();
        assert_eq!(e.entrada_enfocada(), Some(99));
        assert!(e.pagina.get() < e.paginas().len());
    }

    fn estado_sintetico(entradas: Vec<EntradaFicha>) -> EstadoCampamento {
        use desert_tiger_app::{IdActor, IdCampamento, IdLugar};
        EstadoCampamento {
            vista: VistaCampamento {
                descanso_cubierto: false,
                colectivo: None,
                puede_esperar_ordenes: false,
                puede_ordenar: false,
                preso: false,
                libre: false,
                id: IdCampamento::desde_ordinal(0),
                lugar: IdLugar::desde_posicion(0).unwrap(),
                integrantes: vec![],
            },
            horizontal: 0,
            accion: 0,
            fila: Some(0),
            pliegues: BTreeMap::new(),
            ficha: Some(VistaFicha {
                elemento: ExtremoRelacion::Actor(IdActor::desde_posicion(0).unwrap()),
                nombre: "Prueba".into(),
                biografia: None,
                ubicacion: None,
                entradas,
            }),
            pagina: Cell::new(0),
            dimensiones_detalle: Cell::new((53, 6)),
            error: None,
            estado_musica: String::new(),
            modo_musica: Default::default(),
            musica: None,
        }
    }

    fn car(clave: &str) -> EntradaFicha {
        EntradaFicha::Caracteristica {
            clave: clave.into(),
            nombre: clave.into(),
            descripcion: None,
        }
    }

    fn rel(tipo: TipoRelacion, destino: ExtremoRelacion, etiqueta: &str) -> EntradaFicha {
        use desert_tiger_app::{IdRelacion, ResumenElemento, SentidoRelacionFicha};
        EntradaFicha::Relacion(VistaRelacionFicha {
            vinculo: VinculoFicha::Registrado {
                id: IdRelacion::desde_posicion(0).unwrap(),
                tipo,
                sentido: SentidoRelacionFicha::Saliente,
            },
            etiqueta: etiqueta.into(),
            referencia: ResumenElemento {
                elemento: destino,
                nombre: etiqueta.into(),
                texto: String::new(),
            },
            explicacion: None,
        })
    }

    #[test]
    fn las_categorias_asignan_cada_cosa_a_su_lugar() {
        use desert_tiger_app::{IdActor, IdLugar, IdObjeto};
        assert_eq!(ruta_caracteristica("herido"), vec![Grupo::Salud]);
        assert_eq!(
            ruta_caracteristica("fuerte"),
            vec![Grupo::Capacidades, Grupo::Cuerpo]
        );
        assert_eq!(ruta_caracteristica("inventada"), vec![Grupo::Otras]);
        assert_eq!(
            ruta_relacion(&match rel(
                TipoRelacion::Padre,
                ExtremoRelacion::Actor(IdActor::desde_posicion(1).unwrap()),
                "Padre: X",
            ) {
                EntradaFicha::Relacion(r) => r,
                _ => unreachable!(),
            }),
            vec![Grupo::Familia]
        );
        assert_eq!(
            ruta_relacion(&match rel(
                TipoRelacion::Conoce,
                ExtremoRelacion::Lugar(IdLugar::desde_posicion(1).unwrap()),
                "Conoce X",
            ) {
                EntradaFicha::Relacion(r) => r,
                _ => unreachable!(),
            }),
            vec![Grupo::LugaresConocidos]
        );
        assert_eq!(
            ruta_relacion(&match rel(
                TipoRelacion::Desea,
                ExtremoRelacion::Objeto(IdObjeto::desde_posicion(1).unwrap()),
                "Desea: X",
            ) {
                EntradaFicha::Relacion(r) => r,
                _ => unreachable!(),
            }),
            vec![Grupo::Deseos, Grupo::DeseosObjetos]
        );
        assert_eq!(
            ruta_relacion(&match rel(
                TipoRelacion::GuardadoEn,
                ExtremoRelacion::Lugar(IdLugar::desde_posicion(1).unwrap()),
                "Se encuentra en: X",
            ) {
                EntradaFicha::Relacion(r) => r,
                _ => unreachable!(),
            }),
            vec![Grupo::Ubicacion]
        );
    }

    fn elemento_prueba() -> ExtremoRelacion {
        ExtremoRelacion::Actor(desert_tiger_app::IdActor::desde_posicion(0).unwrap())
    }

    #[test]
    fn el_pliegue_se_recuerda_por_elemento_y_el_default_es_desde_4() {
        use desert_tiger_app::IdActor;
        let saberes = vec![Grupo::Capacidades, Grupo::Saberes];
        let mut e = estado_sintetico(vec![car("guerrero"), car("guerrero")]);
        // Con 2 ítems arranca desplegada; el jugador la pliega.
        assert!(e.filas().iter().any(|f| matches!(f, Fila::Entrada(_))));
        e.alternar(&saberes);
        assert!(!e.filas().iter().any(|f| matches!(f, Fila::Entrada(_))));
        // Para otro elemento no hay memoria: vuelve el default (desplegada).
        e.ficha.as_mut().unwrap().elemento =
            ExtremoRelacion::Actor(IdActor::desde_posicion(1).unwrap());
        assert!(e.filas().iter().any(|f| matches!(f, Fila::Entrada(_))));
        // Al volver al primer elemento, su pliegue sigue recordado.
        e.ficha.as_mut().unwrap().elemento = elemento_prueba();
        assert!(!e.filas().iter().any(|f| matches!(f, Fila::Entrada(_))));
        // El default nuevo: con exactamente 4 ítems ya arranca plegada.
        let e = estado_sintetico(vec![
            car("guerrero"), car("guerrero"), car("guerrero"), car("guerrero"),
        ]);
        assert!(e.filas().iter().any(|f| matches!(f, Fila::Encabezado(_))));
        assert!(!e.filas().iter().any(|f| matches!(f, Fila::Entrada(_))));
    }

    #[test]
    fn retroceso_colapsa_la_categoria_del_item_y_sube_al_padre() {
        let mut e = estado_sintetico(vec![
            car("guerrero"),
            car("guerrero"),
            car("guerrero"),
            car("guerrero"),
            car("guerrero"),
            car("fuerte"),
        ]);
        // Saberes tiene 5: colapsada por defecto; enfocar una entrada la despliega.
        let saberes = vec![Grupo::Capacidades, Grupo::Saberes];
        e.enfocar_entrada(0);
        e.retroceder();
        assert_eq!(e.pliegues.get(&(elemento_prueba(), saberes.clone())), Some(&true));
        assert_eq!(
            e.fila_enfocada(),
            Some(Fila::Encabezado(saberes.clone()))
        );
        // Segundo retroceso desde el encabezado plegado: colapsa el padre.
        e.retroceder();
        assert_eq!(e.pliegues.get(&(elemento_prueba(), vec![Grupo::Capacidades])), Some(&true));
        assert_eq!(
            e.fila_enfocada(),
            Some(Fila::Encabezado(vec![Grupo::Capacidades]))
        );
        assert!(
            !e.filas()
                .iter()
                .any(|f| matches!(f, Fila::Encabezado(r) if *r == saberes)),
            "la subcategoría queda oculta bajo el padre plegado"
        );
    }

    #[test]
    fn la_caracteristica_es_solo_color_y_la_relacion_lleva_franjas_en_la_tabulacion() {
        let estilo = Style::default();
        let linea = linea_entrada(
            &car("herido"),
            &[Grupo::Salud],
            false,
            false,
            estilo,
            estilo,
        );
        // Característica: primera letra coloreada en negrita, sin fondo.
        assert_eq!(linea.spans[1].content.as_ref(), "h");
        assert_eq!(linea.spans[1].style.fg, Some(Grupo::Salud.color()));
        assert_eq!(linea.spans[1].style.bg, None);
        let relacion = rel(
            TipoRelacion::Conoce,
            ExtremoRelacion::Lugar(desert_tiger_app::IdLugar::desde_posicion(1).unwrap()),
            "Conoce Azul",
        );
        let linea = linea_entrada(
            &relacion,
            &[Grupo::LugaresConocidos],
            false,
            false,
            estilo,
            estilo,
        );
        // Relación de primer nivel: un solo color de tabulación (el de la
        // categoría) cerrado por la flecha en ese color sobre el fondo
        // común; el texto queda común, sin colorear.
        assert_eq!(linea.spans.len(), 4);
        assert_eq!(linea.spans[0].style.bg, Some(Grupo::LugaresConocidos.color()));
        assert_eq!(linea.spans[0].content.chars().count(), 4);
        assert_eq!(linea.spans[1].content.as_ref(), "\u{e0b0}");
        assert_eq!(linea.spans[1].style.fg, Some(Grupo::LugaresConocidos.color()));
        assert_eq!(linea.spans[1].style.bg, None);
        assert_eq!(linea.spans[2].content.as_ref(), " ");
        assert_eq!(linea.spans[3].content.as_ref(), "Conoce Azul");
        assert_eq!(linea.spans[3].style.bg, None);
        assert_eq!(linea.spans[3].style.fg, None);
        // Relación de segundo nivel: el tabulado sigue siendo de un solo
        // color (ya no hay complementario), solo que más ancho.
        let deseo = rel(
            TipoRelacion::Desea,
            ExtremoRelacion::Concepto(desert_tiger_app::IdConcepto::desde_posicion(1).unwrap()),
            "Desea: X",
        );
        let linea = linea_entrada(
            &deseo,
            &[Grupo::Deseos, Grupo::DeseosConceptos],
            false,
            false,
            estilo,
            estilo,
        );
        let fondo = Grupo::DeseosConceptos.color();
        assert_eq!(linea.spans.len(), 4);
        assert_eq!(linea.spans[0].style.bg, Some(fondo));
        assert_eq!(linea.spans[0].content.chars().count(), 6);
        assert_eq!(linea.spans[1].style.fg, Some(fondo));
        assert_eq!(linea.spans[1].style.bg, None);
        assert_eq!(linea.spans[3].content.as_ref(), "Desea: X");
    }

    #[test]
    fn el_encabezado_plegado_es_una_etiqueta_con_flecha_final() {
        let linea = linea_encabezado(
            &[Grupo::Familia],
            3,
            false,
            false,
            Style::default(),
        );
        assert_eq!(linea.spans.len(), 4);
        assert_eq!(linea.spans[0].style.bg, Some(Color::White));
        assert_eq!(linea.spans[1].style.bg, Some(Grupo::Familia.color()));
        assert_eq!(linea.spans[1].style.fg, Some(Color::White));
        assert_eq!(linea.spans[2].style.bg, Some(Grupo::Familia.color()));
        assert_eq!(linea.spans[2].style.fg, Some(Grupo::Familia.contrario()));
        assert!(linea.spans[2].content.contains("Familia (3)"));
        assert_eq!(linea.spans[3].content.as_ref(), "\u{e0b0}");
        assert_eq!(linea.spans[3].style.fg, Some(Grupo::Familia.color()));
    }

    #[test]
    fn el_encabezado_de_caracteristica_va_con_letras_del_color_y_la_primera_en_blanco() {
        let linea = linea_encabezado(
            &[Grupo::Salud],
            2,
            false,
            false,
            Style::default(),
        );
        // Sin franjas ni fondo: prefijo común, glifo del color, primera letra
        // blanca y el resto del nombre del color de la categoría.
        assert_eq!(linea.spans.len(), 4);
        assert_eq!(linea.spans[0].style.bg, None);
        assert!(linea.spans[1].content.contains(Grupo::Salud.glifo(false)));
        assert_eq!(linea.spans[1].style.fg, Some(Grupo::Salud.color()));
        assert_eq!(linea.spans[1].style.bg, None);
        assert_eq!(linea.spans[2].content.as_ref(), "S");
        assert_eq!(linea.spans[2].style.fg, Some(Color::White));
        assert_eq!(linea.spans[3].content.as_ref(), "alud (2)");
        assert_eq!(linea.spans[3].style.fg, Some(Grupo::Salud.color()));
        assert_eq!(linea.spans[3].style.bg, None);
    }

    #[test]
    fn el_foco_se_lee_en_toda_la_linea() {
        let estilo = Style::default();
        // Encabezado de relaciones enfocado: las flechas de la cadena se
        // vuelven blancas sobre blanco (invisibles); la etiqueta
        // pasa a blanca con letras negras y la flecha final queda blanca
        // sobre el fondo por defecto (`Reset`).
        let linea = linea_encabezado(&[Grupo::Familia], 3, true, false, estilo);
        assert_eq!(linea.spans[0].style.bg, Some(Color::White));
        assert_eq!(linea.spans[1].style.fg, Some(Color::White));
        assert_eq!(linea.spans[1].style.bg, Some(Color::White));
        assert!(linea.spans[2].content.starts_with('>'), "{:?}", linea.spans[2].content);
        assert_eq!(linea.spans[2].style.bg, Some(Color::White));
        assert_eq!(linea.spans[2].style.fg, Some(Color::Black));
        assert_eq!(linea.spans[3].style.fg, Some(Color::White));
        assert_eq!(linea.spans[3].style.bg, Some(Color::Reset));
        // Relación enfocada: la tabulación se invierte con el texto.
        let relacion = rel(
            TipoRelacion::Conoce,
            ExtremoRelacion::Lugar(desert_tiger_app::IdLugar::desde_posicion(1).unwrap()),
            "Conoce Azul",
        );
        let linea = linea_entrada(
            &relacion,
            &[Grupo::LugaresConocidos],
            true,
            false,
            estilo,
            estilo,
        );
        // El tabulado va sobre el fondo por defecto (`Reset`, el negro de
        // Ratatui) con el selector en el color de foco, y la flecha queda de
        // ese negro por defecto sobre el fondo de foco, continua con el texto.
        assert_eq!(linea.spans.len(), 4);
        assert_eq!(linea.spans[0].content.as_ref(), "   >");
        assert_eq!(linea.spans[0].style.bg, Some(Color::Reset));
        assert_eq!(linea.spans[0].style.fg, Some(Color::Cyan));
        assert_eq!(linea.spans[1].content.as_ref(), "\u{e0b0}");
        assert_eq!(linea.spans[1].style.fg, Some(crate::recursos::NEGRO_PURO));
        assert_eq!(linea.spans[1].style.bg, Some(Color::Cyan));
        assert_eq!(linea.spans[3].content.as_ref(), "Conoce Azul");
        let profunda = linea_entrada(
            &relacion,
            &[Grupo::Deseos, Grupo::DeseosConceptos],
            true,
            false,
            estilo,
            estilo,
        );
        assert_eq!(profunda.spans[0].content.as_ref(), "     >");
        // Característica enfocada: su primera letra se invierte a chip.
        let linea = linea_entrada(
            &car("herido"),
            &[Grupo::Salud],
            true,
            false,
            estilo,
            estilo,
        );
        assert_eq!(linea.spans[1].content.as_ref(), "h");
        assert_eq!(linea.spans[1].style.bg, Some(Grupo::Salud.color()));
        assert_eq!(linea.spans[1].style.fg, Some(Color::White));
    }

    #[test]
    fn al_desplegar_el_encabezado_se_oculta_y_mandan_los_items() {
        let mut e = estado_sintetico(vec![
            car("guerrero"), car("guerrero"), car("guerrero"), car("guerrero"), car("guerrero"),
        ]);
        let ruta = vec![Grupo::Capacidades, Grupo::Saberes];
        let padre = vec![Grupo::Capacidades];
        // Capacidades (5) arranca plegada: solo se ve su encabezado.
        assert!(e.filas().iter().any(|f| matches!(f, Fila::Encabezado(r) if *r == padre)));
        assert!(!e.filas().iter().any(|f| matches!(f, Fila::Encabezado(r) if *r == ruta)));
        assert!(!e.filas().iter().any(|f| matches!(f, Fila::Entrada(_))));
        e.alternar(&padre);
        let pos = e.filas().iter().position(|f| matches!(f, Fila::Encabezado(r) if *r == ruta)).expect("encabezado de Saberes");
        e.fila = Some(pos);
        e.alternar(&ruta);
        assert!(!e.filas().iter().any(|f| matches!(f, Fila::Encabezado(r) if *r == ruta)),
            "desplegada: el encabezado se oculta");
        assert_eq!(e.filas().iter().filter(|f| matches!(f, Fila::Entrada(_))).count(), 5);
        assert!(matches!(e.fila_enfocada(), Some(Fila::Entrada(_))),
            "el foco baja al primer ítem: {:?}", e.fila_enfocada());
    }

    #[test]
    fn las_categorias_vacias_no_aparecen_y_la_grande_arranca_plegada() {
        use desert_tiger_app::IdLugar;
        let mut entradas: Vec<EntradaFicha> = (0..5)
            .map(|i| {
                rel(
                    TipoRelacion::Conoce,
                    ExtremoRelacion::Lugar(IdLugar::desde_posicion(i).unwrap()),
                    &format!("Conoce L{i}"),
                )
            })
            .collect();
        entradas.push(car("inventada"));
        let e = estado_sintetico(entradas);
        let filas = e.filas();
        // Solo un encabezado visible: Lugares conocidos (plegado: 5 > 4).
        // Otras está desplegada, así que su encabezado se oculta.
        let encabezados: Vec<&Ruta> = filas
            .iter()
            .filter_map(|f| match f {
                Fila::Encabezado(r) => Some(r),
                Fila::Entrada(_) => None,
            })
            .collect();
        assert_eq!(encabezados, vec![&vec![Grupo::LugaresConocidos]], "{filas:?}");
        assert_eq!(
            filas
                .iter()
                .filter_map(|f| match f {
                    Fila::Entrada(i) => Some(*i),
                    Fila::Encabezado(_) => None,
                })
                .collect::<Vec<_>>(),
            vec![5],
            "Lugares conocidos arranca plegado; Otras (1) no"
        );
    }

    #[test]
    fn texto_unicode_y_palabras_largas_no_pierden_caracteres() {
        let texto = "áéíóú verylongwordwithoutspaces 海水 texto";
        let filas = envolver(texto, 7);
        assert_eq!(filas.concat(), texto);
        assert!(filas.iter().all(|f| {
            f.chars()
                .map(|c| UnicodeWidthChar::width(c).unwrap_or(0))
                .sum::<usize>()
                <= 7
        }));
    }

    #[test]
    fn arte_alto_y_grupo_ancho_se_recortan_sin_tapar_ficha() {
        let (p, e, r) = escenario();
        let mut mundo = p.mundo_visible();
        mundo.companeros.clear();
        let mut terminal = Terminal::new(TestBackend::new(80, 12)).unwrap();
        // Una región más baja que la base fuerza un origen lógico negativo.
        terminal
            .draw(|f| {
                e.dibujar(
                    f,
                    Rect::new(0, 0, 80, 10),
                    &mundo,
                    &r,
                    &crate::animacion::RelojVisual::default(),
                )
            })
            .unwrap();
        assert_eq!(terminal.backend().buffer()[(3, 9)].symbol(), "█");
        assert_eq!(terminal.backend().buffer()[(0, 0)].symbol(), "A");
        mundo.companeros = vec![mundo.jugador.clone(); 100];
        terminal
            .draw(|f| {
                e.dibujar(
                    f,
                    Rect::new(0, 0, 80, 10),
                    &mundo,
                    &r,
                    &crate::animacion::RelojVisual::default(),
                )
            })
            .unwrap();
        assert_eq!(terminal.backend().buffer()[(0, 0)].symbol(), "A");
        assert_eq!(terminal.backend().buffer()[(0, 10)].symbol(), " ");
    }
}

#[cfg(test)]
mod pruebas_acciones_campamento {
    use super::*;
    #[test]
    fn acciones_contextuales_comparten_una_lista() {
        use AccionCampamento as A;
        assert_eq!(
            acciones_campamento(false, false),
            vec![A::VerPersonajes, A::Musica, A::Abandonar]
        );
        assert_eq!(
            acciones_campamento(true, true),
            vec![
                A::EsperarOrdenes,
                A::DarOrdenes,
                A::VerPersonajes,
                A::Musica,
                A::Abandonar
            ]
        );
    }
}
