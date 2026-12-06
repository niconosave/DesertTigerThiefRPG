//! Reproducción local de estados ya resueltos; no contiene reglas de combate.
use crate::recursos::RecursosVisuales;
use desert_tiger_app::{
    ClaseIndicacion, EscenarioEncuentro, IndicacionVisible, ObjetivoAtaque, PosturaFicha,
    TerrenoEncuentro, TipoEncuadre, VistaEncuentro,
};
use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Modifier, Style},
    widgets::{Clear, Paragraph},
};
use std::time::Duration;
#[derive(Clone)]
pub(crate) enum ObjetivoSeleccion {
    Actor(ObjetivoAtaque),
    Objeto(desert_tiger_app::ObjetivoObjeto),
}
impl ObjetivoSeleccion {
    pub fn nombre(&self) -> &str {
        match self {
            Self::Actor(a) => &a.nombre,
            Self::Objeto(o) => &o.nombre,
        }
    }
}

fn solido(t: TerrenoEncuentro) -> bool {
    matches!(
        t,
        TerrenoEncuentro::Suelo | TerrenoEncuentro::Muro | TerrenoEncuentro::Obstaculo
    )
}

// Sombra ficticia sobre suelo: tres casillas por tramo de altura hacia -X,+Y.
fn suelo_en_sombra(v: &VistaEncuentro, x: u16, y: u16, z: u16) -> bool {
    let celda = |x: u16, y: u16, z: u16| {
        if x >= v.ancho || y >= v.alto || z >= v.altura {
            return None;
        }
        v.celdas
            .get(usize::from((z * v.alto + y) * v.ancho + x))
            .copied()
    };
    if celda(x, y, z) != Some(TerrenoEncuentro::Suelo)
        || !matches!(
            celda(x, y, z + 1),
            Some(TerrenoEncuentro::Aire | TerrenoEncuentro::Vacio)
        )
    {
        return false;
    }
    for paso in 1..=v.altura.saturating_sub(1).saturating_sub(z) {
        for (dx, dy) in [(paso, paso), (paso, paso - 1), (paso - 1, paso)] {
            let Some(sx) = x.checked_add(dx) else {
                continue;
            };
            let Some(sy) = y.checked_sub(dy) else {
                continue;
            };
            // Cada bloque conocido proyecta su huella, incluso sobre un hueco.
            if celda(sx, sy, z + paso).is_some_and(solido) {
                return true;
            }
        }
    }
    false
}

fn apariencia_solido(
    v: &VistaEncuentro,
    x: u16,
    y: u16,
    z: u16,
    corte: u16,
) -> (&'static str, Color) {
    let bloque = if z == corte {
        Color::Gray
    } else if z.is_multiple_of(2) {
        Color::DarkGray
    } else {
        crate::dibujo_caracteres::color_retrato(desert_tiger_app::ColorRetrato::GrisMuyOscuro)
    };
    let celda = |x: u16, y: u16, z: u16| {
        if x >= v.ancho || y >= v.alto || z >= v.altura {
            return None;
        }
        v.celdas
            .get(usize::from((z * v.alto + y) * v.ancho + x))
            .copied()
    };
    // El corte atraviesa el sólido. Desconocido encima no demuestra una cara expuesta.
    if z >= corte
        || !matches!(
            celda(x, y, z + 1),
            Some(TerrenoEncuentro::Aire | TerrenoEncuentro::Vacio)
        )
    {
        return (" ", bloque);
    }
    // El suelo expuesto siempre es una baldosa, incluso junto a un hueco.
    if celda(x, y, z) == Some(TerrenoEncuentro::Suelo) {
        return (".", Color::Reset);
    }
    // Un coronamiento en el extremo del volumen siempre tiene borde expuesto.
    let interior = x > 0
        && y > 0
        && x + 1 < v.ancho
        && y + 1 < v.alto
        && [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]
            .iter()
            .all(|&(nx, ny)| celda(nx, ny, z).is_some_and(solido));
    if interior {
        (".", Color::Reset)
    } else {
        ("+", bloque)
    }
}

/// Bornes de la proyección completa conocida, independientes del corte elegido.
fn encuadre_vertical(v: &VistaEncuentro, disponible: u16, centro_y: u16) -> (i32, u16) {
    let mut minimo = -1i32;
    let maximo = i32::from(v.alto.saturating_sub(1));
    for z in 0..v.altura {
        for y in 0..v.alto {
            for x in 0..v.ancho {
                let t = v.celdas[usize::from((z * v.alto + y) * v.ancho + x)];
                if solido(t)
                    || matches!(
                        t,
                        TerrenoEncuentro::PuertaAbierta | TerrenoEncuentro::PuertaCerrada
                    )
                {
                    minimo = minimo.min(i32::from(y) - i32::from(z) - 1);
                }
            }
        }
    }
    for f in v.fichas.iter().filter(|f| !f.salio && !f.transportado) {
        minimo = minimo.min(i32::from(f.y) - i32::from(f.z) - i32::from(f.golpes < 2));
    }
    let alto = disponible.min((maximo - minimo + 1) as u16).max(1);
    let foco_y = foco(v)
        .map(|f| i32::from(f.y) - i32::from(f.z) - 1)
        .unwrap_or(i32::from(centro_y) - 1);
    let origen = (foco_y - i32::from(alto) / 2).clamp(minimo, maximo + 1 - i32::from(alto));
    (origen, alto)
}

pub(crate) fn foco(v: &VistaEncuentro) -> Option<&desert_tiger_app::FichaEncuentro> {
    v.fichas
        .iter()
        .filter(|f| f.aliado && !f.salio && !f.transportado)
        .min_by_key(|f| (f.id != 0, f.id))
}
#[derive(Clone, Copy)]
pub(crate) struct CamaraEncuentro {
    pub corte: u16,
    pub manual: bool,
    pub centro: Option<(u16, u16)>,
}

/// Qué agrega la presentación del combate táctico sobre el tablero.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct PresentacionEncuentro {
    /// Momento de pensar: el mapa se apaga salvo quienes deciden, con su
    /// rótulo y las marcas de lo que van a hacer.
    pub foco: bool,
    /// Durante un episodio, las fichas ajenas a él se ven atenuadas.
    pub episodio: bool,
    /// Capa de desarrollo con la llegada rival y las brechas.
    pub peligro: bool,
}

/// Intervalo de referencia del encuentro: a esa velocidad rigen las pausas base.
pub(crate) const INTERVALO_BASE: Duration = Duration::from_millis(350);

/// Pausa del encuadre a velocidad normal, escalada como el intervalo. Solo se
/// detiene el tablero para pensar (alguien decide) o para respirar tras un
/// cierre; los choques, dudas y caídas pasan sin cortar el ritmo.
pub(crate) fn pausa_encuadre(v: &VistaEncuentro, intervalo: Duration) -> Duration {
    let base = match v.encuadre.as_ref().map(|e| e.tipo) {
        Some(
            TipoEncuadre::Comportamiento
            | TipoEncuadre::Respuesta
            | TipoEncuadre::Alerta
            | TipoEncuadre::Situacion,
        ) => 1600,
        Some(TipoEncuadre::Desenlace | TipoEncuadre::Quiebre) => 900,
        _ => return Duration::ZERO,
    };
    Duration::from_millis(base).mul_f64(intervalo.as_secs_f64() / INTERVALO_BASE.as_secs_f64())
}

/// Línea fija con el comportamiento y la fase de cada bando.
pub(crate) fn linea_comportamientos(v: &VistaEncuentro) -> String {
    v.comportamientos
        .iter()
        .map(|c| {
            let bando = if c.aliado { "Grupo" } else { "Banda" };
            if c.fase.is_empty() {
                format!("{bando}: {}", c.nombre)
            } else {
                format!("{bando}: {} ({})", c.nombre, c.fase)
            }
        })
        .collect::<Vec<_>>()
        .join(" · ")
}

pub(crate) fn dibujar(
    frame: &mut Frame<'_>,
    v: &VistaEncuentro,
    r: &RecursosVisuales,
    pausa: bool,
    detalle: bool,
    camara: CamaraEncuentro,
) {
    dibujar_con(
        frame,
        v,
        r,
        pausa,
        detalle,
        camara,
        PresentacionEncuentro::default(),
    );
}

pub(crate) fn dibujar_con(
    frame: &mut Frame<'_>,
    v: &VistaEncuentro,
    r: &RecursosVisuales,
    pausa: bool,
    detalle: bool,
    camara: CamaraEncuentro,
    presentacion: PresentacionEncuentro,
) {
    let foco_encuadre: Option<&[usize]> = v
        .encuadre
        .as_ref()
        .filter(|e| presentacion.foco && !e.foco.is_empty())
        .map(|e| e.foco.as_slice());
    let foco_episodio: Option<&[usize]> = (presentacion.episodio
        && foco_encuadre.is_none()
        && !v.foco_episodio.is_empty()
        && !v.finalizado)
        .then_some(v.foco_episodio.as_slice());
    // Al pensar, solo se ve el terreno cercano a quienes están en foco.
    let cercanas: Vec<(u16, u16)> = foco_encuadre
        .map(|foco| {
            v.fichas
                .iter()
                .filter(|f| foco.contains(&f.id))
                .map(|f| (f.x, f.y))
                .collect()
        })
        .unwrap_or_default();
    let apagada = |x: u16, y: u16| {
        foco_encuadre.is_some()
            && !cercanas
                .iter()
                .any(|&(fx, fy)| fx.abs_diff(x) <= 2 && fy.abs_diff(y) <= 2)
    };
    let CamaraEncuentro {
        corte,
        manual: corte_manual,
        centro: centro_guardado,
    } = camara;
    let a = frame.area();
    frame.render_widget(Clear, a);
    frame.render_widget(Paragraph::new("").style(r.ui.pantalla), a);
    if a.width < 20 || a.height < 8 {
        frame.render_widget(
            Paragraph::new("Ampliá la terminal para ver el encuentro."),
            a,
        );
        return;
    }
    frame.render_widget(
        Paragraph::new(format!(
            "{} · {} · ronda {} · {} · z≤{} {}",
            if v.recuperacion {
                "RECUPERAR"
            } else if v.rescate {
                "RESCATE"
            } else {
                "ATAQUE"
            },
            match v.escenario {
                EscenarioEncuentro::Recinto => "recinto",
                EscenarioEncuentro::Campamento => "campamento",
                EscenarioEncuentro::Palacio => "palacio",
                EscenarioEncuentro::Ciudad => "ciudad",
                EscenarioEncuentro::Bosque => "bosque",
                EscenarioEncuentro::Montana => "montaña",
                EscenarioEncuentro::Playa => "playa",
                EscenarioEncuentro::DosAlturas => "dos alturas",
            },
            v.ronda,
            if pausa { "pausa" } else { "en curso" },
            corte.min(v.altura.saturating_sub(1)),
            if corte_manual {
                "manual"
            } else {
                "seguimiento"
            }
        ))
        .style(r.ui.titulo),
        Rect::new(1, 0, a.width - 2, 1),
    );
    let comportamientos = linea_comportamientos(v);
    if !comportamientos.is_empty() {
        frame.render_widget(
            Paragraph::new(comportamientos).style(r.ui.secundario),
            Rect::new(1, 1, a.width - 2, 1),
        );
    }
    let ancho = (a.width.saturating_sub(2) / 2).min(v.ancho).max(1);
    let centro = foco(v)
        .map(|f| (f.x, f.y))
        .or(centro_guardado)
        .unwrap_or((v.ancho / 2, v.alto / 2));
    let ox = centro
        .0
        .saturating_sub(ancho / 2)
        .min(v.ancho.saturating_sub(ancho));
    let (oy, alto) = encuadre_vertical(v, a.height.saturating_sub(9).max(1), centro.1);
    let mut desconocidos = std::collections::BTreeSet::new();
    let izquierda = (a.width - ancho * 2) / 2;
    let mut propietarios = std::collections::BTreeMap::new();
    // Composición de fondo a frente; Z solo desempata dentro de una fila física.
    for y in 0..v.alto {
        for z in 0..=corte.min(v.altura.saturating_sub(1)) {
            for x in ox..ox + ancho {
                let fila = 2 + i32::from(y) - oy - i32::from(z);
                let sx = izquierda + (x - ox) * 2;
                let t = v.celdas[usize::from((z * v.alto + y) * v.ancho + x)];
                let color = if z % 2 == 0 { Color::Cyan } else { Color::Blue };
                let (glifo, mut fondo) = match t {
                    TerrenoEncuentro::Aire | TerrenoEncuentro::Vacio => continue,
                    TerrenoEncuentro::Desconocido => (" ", Color::Reset),
                    TerrenoEncuentro::Suelo
                    | TerrenoEncuentro::Muro
                    | TerrenoEncuentro::Obstaculo => apariencia_solido(v, x, y, z, corte),
                    TerrenoEncuentro::PuertaAbierta => ("/", Color::Reset),
                    TerrenoEncuentro::PuertaCerrada => ("+", Color::DarkGray),
                    TerrenoEncuentro::Indefinido => (";", Color::Reset),
                };
                let piso = t == TerrenoEncuentro::Suelo && glifo == ".";
                if piso {
                    fondo = if suelo_en_sombra(v, x, y, z) {
                        Color::Reset
                    } else {
                        match (z % 2, (x + y) % 2) {
                            (0, 0) => Color::Rgb(18, 26, 36),
                            (0, _) => Color::Rgb(25, 35, 46),
                            (_, 0) => Color::Rgb(24, 34, 25),
                            (_, _) => Color::Rgb(33, 44, 31),
                        }
                    };
                }
                let superior = solido(t) && z < corte && matches!(glifo, "." | "+");
                // En el corte se ve una sección plana; las caras inferiores dan volumen.
                let seccion = solido(t) && z == corte.min(v.altura.saturating_sub(1));
                let frente_vacio = y + 1 == v.alto
                    || matches!(
                        v.celdas
                            .get(usize::from((z * v.alto + y + 1) * v.ancho + x)),
                        Some(TerrenoEncuentro::Aire | TerrenoEncuentro::Vacio)
                    );
                let mut muestras = vec![];
                if seccion {
                    muestras.push((fila, [glifo, " "], fondo));
                } else if superior {
                    if t != TerrenoEncuentro::Suelo {
                        muestras.push((fila, [" ", " "], fondo));
                    } else if frente_vacio {
                        let cara = if z == corte {
                            Color::Gray
                        } else if z.is_multiple_of(2) {
                            Color::DarkGray
                        } else {
                            crate::dibujo_caracteres::color_retrato(
                                desert_tiger_app::ColorRetrato::GrisMuyOscuro,
                            )
                        };
                        muestras.push((fila, [" ", " "], cara));
                    }
                    muestras.push((
                        fila - 1,
                        if piso {
                            [" ", " "]
                        } else if glifo == "+" {
                            ["+", "+"]
                        } else {
                            [glifo, " "]
                        },
                        fondo,
                    ));
                } else if t != TerrenoEncuentro::Suelo || frente_vacio {
                    muestras.push((fila, [glifo, " "], fondo));
                }
                for (fila, simbolos, fondo) in muestras {
                    if fila < 2 || fila >= i32::from(2 + alto) {
                        continue;
                    }
                    let sy = fila as u16;
                    let (color, fondo) = if apagada(x, y) {
                        (
                            Color::Rgb(60, 60, 60),
                            if fondo == Color::Reset {
                                Color::Reset
                            } else {
                                Color::Rgb(22, 22, 22)
                            },
                        )
                    } else {
                        (color, fondo)
                    };
                    for dx in 0..2 {
                        if t == TerrenoEncuentro::Desconocido {
                            desconocidos.insert((sx + dx, sy));
                        }
                        propietarios
                            .insert((sx + dx, sy), (t == TerrenoEncuentro::Desconocido, None));
                        if let Some(c) = frame.buffer_mut().cell_mut((sx + dx, sy)) {
                            c.set_symbol(simbolos[usize::from(dx)])
                                .set_style(Style::default().fg(color).bg(fondo));
                        }
                    }
                }
            }
            for &(x, ey, ez) in &v.escaleras {
                if ey != y || ez != z || x < ox || x >= ox + ancho {
                    continue;
                }
                let fila = 2 + i32::from(y) - oy - i32::from(z);
                if fila >= 2 && fila < i32::from(2 + alto) {
                    frame.buffer_mut()[(izquierda + (x - ox) * 2, fila as u16)]
                        .set_symbol(if r.ascii { ">" } else { "△" })
                        .set_fg(Color::Blue);
                }
            }
            let mut fichas: Vec<_> = v.fichas.iter().collect();
            fichas.sort_by_key(|f| std::cmp::Reverse(f.id));
            for f in fichas {
                if f.salio || f.transportado || f.y != y || f.x < ox || f.x >= ox + ancho {
                    continue;
                }
                let torso = f.golpes < 2 && z == f.z + 1;
                if z != f.z && !torso {
                    continue;
                }
                let fila = 2 + i32::from(y) - oy - i32::from(z);
                if fila < 2 || fila >= i32::from(2 + alto) {
                    continue;
                }
                let glifo = if f.golpes >= 3 {
                    '%'
                } else if f.golpes == 2 {
                    'x'
                } else if !torso {
                    '^'
                } else if f.rescatado {
                    '@'
                } else if f.aliado {
                    (b'A' + (f.id % 26) as u8) as char
                } else {
                    'E'
                };
                let color = if f.postura == PosturaFicha::Huye && f.golpes < 2 {
                    Color::Gray
                } else if f.golpes > 0 {
                    Color::LightRed
                } else if f.aliado {
                    Color::Cyan
                } else {
                    Color::Yellow
                };
                let (color, modificador) = match (foco_encuadre, foco_episodio) {
                    (Some(foco), _) if foco.contains(&f.id) => (color, Modifier::BOLD),
                    (Some(_), _) => (Color::DarkGray, Modifier::empty()),
                    (None, Some(foco)) if !foco.contains(&f.id) => {
                        (Color::DarkGray, Modifier::empty())
                    }
                    _ => (color, Modifier::empty()),
                };
                propietarios.insert(
                    (izquierda + (f.x - ox) * 2, fila as u16),
                    (false, Some(f.id)),
                );
                frame.buffer_mut()[(izquierda + (f.x - ox) * 2, fila as u16)]
                    .set_char(glifo)
                    .set_fg(color)
                    .set_style(Style::default().add_modifier(modificador));
                if torso && let Some(acierto) = f.impacto {
                    let sx = izquierda + (f.x - ox) * 2 + 1;
                    frame.buffer_mut()[(sx, fila as u16)]
                        .set_symbol(if acierto { "*" } else { "-" })
                        .set_fg(color);
                    propietarios.insert((sx, fila as u16), (false, Some(f.id)));
                }
            }
            if let Some(o) = &v.objeto
                && !o.fuera
                && !o.recogido
                && o.y == y
                && o.z == z
                && o.x >= ox
                && o.x < ox + ancho
            {
                let fila = 2 + i32::from(y) - oy - i32::from(z);
                if fila >= 2 && fila < i32::from(2 + alto) {
                    frame.buffer_mut()[(izquierda + (o.x - ox) * 2, fila as u16)]
                        .set_symbol("$")
                        .set_fg(Color::Yellow);
                }
            }
        }
    }
    for f in &v.fichas {
        if f.salio || f.transportado || f.z > corte || f.x < ox || f.x >= ox + ancho {
            continue;
        }
        let z = (f.z + u16::from(f.golpes < 2)).min(corte);
        let fila = 2 + i32::from(f.y) - oy - i32::from(z);
        if fila < 2 || fila >= i32::from(2 + alto) {
            continue;
        }
        let punto = (izquierda + (f.x - ox) * 2, fila as u16);
        if propietarios.get(&punto) == Some(&(false, None)) && !desconocidos.contains(&punto) {
            let letra = if f.golpes >= 3 {
                '%'
            } else if f.golpes == 2 {
                'x'
            } else if f.aliado {
                (b'A' + (f.id % 26) as u8) as char
            } else {
                'E'
            };
            frame.buffer_mut()[punto]
                .set_char(letra)
                .set_fg(Color::Rgb(0, 0, 0))
                .set_bg(if f.aliado { Color::Cyan } else { Color::Yellow });
        }
    }
    // Casilla en pantalla de una posición del tablero, a la altura del torso.
    let en_pantalla = |x: u16, y: u16, z: u16| -> Option<(u16, u16)> {
        if x < ox || x >= ox + ancho {
            return None;
        }
        let z = (z + 1).min(corte);
        let fila = 2 + i32::from(y) - oy - i32::from(z);
        (fila >= 2 && fila < i32::from(2 + alto)).then(|| (izquierda + (x - ox) * 2, fila as u16))
    };
    if let Some(e) = v.encuadre.as_ref().filter(|_| foco_encuadre.is_some()) {
        let ocupada = |p: (u16, u16)| matches!(propietarios.get(&p), Some((_, Some(_))));
        for ind in &e.indicaciones {
            match *ind {
                IndicacionVisible::Casilla { en, .. } => {
                    if let Some((sx, sy)) = en_pantalla(en.0, en.1, en.2) {
                        for dx in 0..2 {
                            if let Some(c) = frame.buffer_mut().cell_mut((sx + dx, sy)) {
                                c.set_bg(Color::Rgb(0, 70, 100));
                            }
                        }
                    }
                }
                IndicacionVisible::Flecha { clase, ref ruta } => {
                    let color = match clase {
                        ClaseIndicacion::Ataque => Color::LightRed,
                        ClaseIndicacion::Rescate => Color::LightGreen,
                        ClaseIndicacion::Linea => Color::LightCyan,
                    };
                    // Puntos por la ruta y la punta en la última casilla.
                    for (k, par) in ruta.windows(2).enumerate() {
                        let (a, b) = (par[0], par[1]);
                        let ultima = k + 2 == ruta.len();
                        let Some((sx, sy)) = en_pantalla(b.0, b.1, b.2) else {
                            continue;
                        };
                        let paso = (
                            i32::from(b.0) - i32::from(a.0),
                            i32::from(b.1) - i32::from(a.1),
                        );
                        let (columna, glifo) = if ultima {
                            let punta = match (paso.0.signum(), paso.1.signum(), r.ascii) {
                                (1, 0, false) => "→",
                                (-1, 0, false) => "←",
                                (0, -1, false) => "↑",
                                (0, 1, false) => "↓",
                                (1, -1, false) => "↗",
                                (-1, -1, false) => "↖",
                                (1, 1, false) => "↘",
                                (-1, 1, false) => "↙",
                                (1, 0, true) => ">",
                                (-1, 0, true) => "<",
                                (0, -1, true) => "^",
                                (0, 1, true) => "v",
                                (1, -1, true) | (-1, 1, true) => "/",
                                _ => "\\",
                            };
                            (if ocupada((sx, sy)) { sx + 1 } else { sx }, punta)
                        } else {
                            (sx + 1, if r.ascii { "." } else { "·" })
                        };
                        if let Some(c) = frame.buffer_mut().cell_mut((columna, sy)) {
                            c.set_symbol(glifo)
                                .set_style(Style::default().fg(color).add_modifier(Modifier::BOLD));
                        }
                    }
                }
            }
        }
        // Rótulos junto a quienes deciden, sin pisarse entre ellos.
        let mut puestos: Vec<(u16, u16, u16)> = vec![];
        for rot in &e.rotulos {
            let Some((sx, sy)) = en_pantalla(rot.x, rot.y, rot.z) else {
                continue;
            };
            let largo = rot.texto.chars().count() as u16 + 2;
            let x0 = sx
                .saturating_sub(largo / 2)
                .min(a.width.saturating_sub(largo + 1))
                .max(1);
            // Encima del actor; en la fila de arriba del tablero no hay lugar
            // y el rótulo taparía las casillas vecinas: va debajo.
            let arriba = sy > 2;
            let mut fila = if arriba { sy - 1 } else { sy + 1 };
            let limite = if arriba {
                2
            } else {
                a.height.saturating_sub(3)
            };
            while fila != limite
                && puestos
                    .iter()
                    .any(|&(f, i, l)| f == fila && x0 < i + l && i < x0 + largo)
            {
                fila = if arriba { fila - 1 } else { fila + 1 };
            }
            puestos.push((fila, x0, largo));
            frame.render_widget(
                Paragraph::new(format!(" {} ", rot.texto)).style(
                    Style::default()
                        .fg(Color::Black)
                        .bg(if rot.aliado {
                            Color::LightCyan
                        } else {
                            Color::LightYellow
                        })
                        .add_modifier(Modifier::BOLD),
                ),
                Rect::new(x0, fila, largo.min(a.width.saturating_sub(x0)), 1),
            );
        }
    }
    if presentacion.peligro {
        for c in &v.peligro {
            if c.z > corte || c.x < ox || c.x >= ox + ancho {
                continue;
            }
            let fila = 2 + i32::from(c.y) - oy - i32::from(c.z);
            if fila < 2 || fila >= i32::from(2 + alto) {
                continue;
            }
            // La marca va en la segunda columna de la casilla: no tapa fichas.
            let punto = (izquierda + (c.x - ox) * 2 + 1, fila as u16);
            if matches!(propietarios.get(&punto), Some((_, Some(_)))) {
                continue;
            }
            let digito = c
                .llegada
                .map(|t| char::from(b'0' + t.min(9)))
                .unwrap_or('·');
            let celda = &mut frame.buffer_mut()[punto];
            celda.set_char(digito).set_fg(if c.brecha {
                Color::LightRed
            } else {
                Color::DarkGray
            });
            if c.brecha {
                celda.set_bg(Color::Rgb(70, 0, 0));
            }
        }
    }
    let pie = 2 + alto;
    let texto = match &v.encuadre {
        Some(e) if !v.finalizado => format!("{} {}", e.texto, v.texto),
        _ => v.texto.clone(),
    };
    frame.render_widget(
        Paragraph::new(if v.evacuacion_pendiente.is_empty() { texto } else {
                format!("No se pudo evacuar a: {}. Enter: continuar el auxilio. A: confirmar que quedan atrás.", v.evacuacion_pendiente.iter().map(|p| format!("{} ({})", p.nombre, p.motivo)).collect::<Vec<_>>().join(", "))
            })
            .wrap(ratatui::widgets::Wrap { trim: true })
            .style(r.ui.texto_normal),
        Rect::new(1, pie, a.width - 2, 3.min(a.height.saturating_sub(pie))),
    );
    let roster = v
        .fichas
        .iter()
        .enumerate()
        .filter(|(_, f)| f.aliado)
        .map(|(_, f)| {
            format!(
                "{} {}{}",
                if f.rescatado {
                    '@'
                } else {
                    (b'A' + (f.id % 26) as u8) as char
                },
                f.nombre,
                if f.golpes >= 3 {
                    " (muerto)"
                } else if f.golpes == 2 {
                    " (incapacitado)"
                } else if f.golpes == 1 {
                    " (herido)"
                } else if f.cautivo {
                    " (cautivo)"
                } else if f.rescatado {
                    " (acompañando)"
                } else {
                    ""
                }
            )
        })
        .collect::<Vec<_>>()
        .join(" · ");
    frame.render_widget(
        Paragraph::new(roster).style(r.ui.secundario),
        Rect::new(1, a.height - 3, a.width - 2, 1),
    );
    if let Some(o) = &v.objeto {
        frame.render_widget(
            Paragraph::new(format!(
                "$ {} · {}",
                o.nombre,
                if o.fuera {
                    "fuera del escenario"
                } else if o.recogido {
                    "transportado"
                } else {
                    "en el lugar"
                }
            ))
            .style(r.ui.secundario),
            Rect::new(1, a.height - 2, a.width - 2, 1),
        );
    }
    let controles = if v.finalizado {
        "Enter: cerrar episodio · D: detalles · Q: salir"
    } else if !v.evacuacion_pendiente.is_empty() {
        "Evacuación incompleta: Enter auxiliar · A abandonar · D detalles · Q salir"
    } else if v.empate {
        "Empate: C ¡a la carga! · R retirarse · Enter esperar · D detalles · Q salir"
    } else if v.pausa_decision {
        "Sin avance: Enter reintentar · R retirarse · D detalles · Q salir"
    } else {
        "Enter/Espacio pausa · R retirada · +/- velocidad · S omitir · T peligro · D detalles · Q salir"
    };
    frame.render_widget(
        Paragraph::new(controles).style(r.ui.barra_acciones),
        Rect::new(0, a.height - 1, a.width, 1),
    );
    if detalle {
        let h = a.height.saturating_sub(4).min(12);
        let area = Rect::new(2, 2, a.width - 4, h);
        frame.render_widget(Clear, area);
        let t = if v.detalle.is_empty() {
            "No hubo intercambios en este paso.".into()
        } else {
            v.detalle.join("\n")
        };
        frame.render_widget(
            Paragraph::new(t)
                .wrap(ratatui::widgets::Wrap { trim: true })
                .style(r.ui.texto_normal),
            area,
        );
    }
}
pub(crate) fn objetivos(
    frame: &mut Frame<'_>,
    opciones: &[ObjetivoSeleccion],
    foco: usize,
    r: &RecursosVisuales,
    verbo: &str,
) {
    let a = frame.area();
    let w = a.width.min(48);
    let h = (opciones.len() as u16 + 3).min(a.height);
    let area = Rect::new(a.width.saturating_sub(w), 0, w, h);
    frame.render_widget(Clear, area);
    let texto = std::iter::once(if verbo == "recuperar" {
        "Elegí qué recuperar (Esc cancela)".into()
    } else {
        format!("Elegí a quién {verbo} (Esc cancela)")
    })
    .chain(
        opciones
            .iter()
            .enumerate()
            .map(|(i, o)| format!("{} {}", if i == foco { ">" } else { " " }, o.nombre())),
    )
    .collect::<Vec<_>>()
    .join("\n");
    frame.render_widget(
        Paragraph::new(texto).style(r.ui.texto_normal.fg(Color::Cyan)),
        area,
    );
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use desert_tiger_app::FichaEncuentro;
    use ratatui::{Terminal, backend::TestBackend};
    fn fixture() -> VistaEncuentro {
        VistaEncuentro {
            escaleras: vec![],
            recuperacion: false,
            objeto: None,
            rescate: false,
            escenario: EscenarioEncuentro::Recinto,
            id: 1,
            paso: 0,
            ancho: 9,
            alto: 9,
            altura: 3,
            celdas: {
                let mut c = vec![TerrenoEncuentro::Aire; 9 * 9 * 3];
                c[..81].fill(TerrenoEncuentro::Suelo);
                c
            },
            fichas: vec![FichaEncuentro {
                cautivo: false,
                rescatado: false,
                id: 0,
                impacto: Some(true),
                nombre: "Prueba".into(),
                x: 4,
                y: 4,
                z: 1,
                aliado: true,
                golpes: 1,
                salio: false,
                transportado: false,
                postura: PosturaFicha::Firme,
            }],
            texto: "El grupo entra en combate.".into(),
            detalle: vec![],
            ronda: 1,
            finalizado: false,
            puede_retirar: true,
            pausa_decision: false,
            empate: false,
            evacuacion_pendiente: Vec::new(),
            retirando: false,
            encuadre: None,
            foco_episodio: vec![],
            comportamientos: vec![],
            peligro: vec![],
        }
    }

    #[test]
    fn episodio_pausa_al_pensar_y_dibuja_rotulo_y_flecha() {
        use desert_tiger_app::{EncuadreEncuentro, ImportanciaEncuadre, RotuloVisible};
        let recursos = RecursosVisuales::cargar(
            &std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/terminal"),
        )
        .unwrap();
        let mut v = fixture();
        let encuadre = |tipo| EncuadreEncuentro {
            tipo,
            importancia: ImportanciaEncuadre::Alta,
            foco: vec![0],
            texto: "Prueba carga.".into(),
            rotulos: vec![RotuloVisible {
                aliado: true,
                texto: "¡Carga!".into(),
                x: 4,
                y: 4,
                z: 1,
            }],
            indicaciones: vec![IndicacionVisible::Flecha {
                clase: ClaseIndicacion::Ataque,
                ruta: vec![(4, 4, 1), (5, 4, 1), (6, 4, 1), (7, 4, 1)],
            }],
        };
        // Los choques no detienen el tablero; decidir sí.
        v.encuadre = Some(encuadre(TipoEncuadre::Choque));
        assert_eq!(pausa_encuadre(&v, INTERVALO_BASE), Duration::ZERO);
        v.encuadre = Some(encuadre(TipoEncuadre::Comportamiento));
        assert!(pausa_encuadre(&v, INTERVALO_BASE) > Duration::ZERO);
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 30)).unwrap();
        terminal
            .draw(|f| {
                dibujar_con(
                    f,
                    &v,
                    &recursos,
                    false,
                    false,
                    CamaraEncuentro {
                        corte: 2,
                        manual: true,
                        centro: None,
                    },
                    PresentacionEncuentro {
                        foco: true,
                        episodio: true,
                        peligro: false,
                    },
                )
            })
            .unwrap();
        let buffer = terminal.backend().buffer();
        let pantalla: String = (0..buffer.area.height)
            .map(|y| {
                (0..buffer.area.width)
                    .map(|x| buffer[(x, y)].symbol().to_owned())
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert!(pantalla.contains("¡Carga!"), "{pantalla}");
        assert!(
            pantalla.contains('→') || pantalla.contains('>'),
            "{pantalla}"
        );
    }
    #[test]
    fn rotulo_en_la_fila_de_arriba_no_tapa_las_casillas_de_la_linea() {
        use desert_tiger_app::{EncuadreEncuentro, ImportanciaEncuadre, RotuloVisible};
        let recursos = RecursosVisuales::cargar(
            &std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/terminal"),
        )
        .unwrap();
        let mut v = fixture();
        // Con corte 2, la fila 1 del tablero es la primera de la pantalla.
        let fila = 1;
        v.encuadre = Some(EncuadreEncuentro {
            tipo: TipoEncuadre::Comportamiento,
            importancia: ImportanciaEncuadre::Alta,
            foco: vec![0],
            texto: "Juntos.".into(),
            rotulos: vec![RotuloVisible {
                aliado: true,
                texto: "¡Juntos!".into(),
                x: 4,
                y: fila,
                z: 1,
            }],
            indicaciones: [3, 5, 6]
                .into_iter()
                .map(|x| IndicacionVisible::Casilla {
                    clase: ClaseIndicacion::Linea,
                    en: (x, fila, 1),
                })
                .collect(),
        });
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 30)).unwrap();
        terminal
            .draw(|f| {
                dibujar_con(
                    f,
                    &v,
                    &recursos,
                    false,
                    false,
                    CamaraEncuentro {
                        corte: 2,
                        manual: true,
                        centro: None,
                    },
                    PresentacionEncuentro {
                        foco: true,
                        episodio: true,
                        peligro: false,
                    },
                )
            })
            .unwrap();
        let buffer = terminal.backend().buffer();
        let marcadas = buffer
            .content()
            .iter()
            .filter(|c| c.bg == Color::Rgb(0, 70, 100))
            .count();
        assert_eq!(marcadas, 6, "las tres casillas, de dos columnas cada una");
        let pantalla: String = (0..buffer.area.height)
            .flat_map(|y| (0..buffer.area.width).map(move |x| (x, y)))
            .map(|p| buffer[p].symbol().to_owned())
            .collect();
        assert!(pantalla.contains("¡Juntos!"));
    }
    #[test]
    fn esquinas_de_muros_conservan_coronamiento() {
        let mut v = fixture();
        for y in 0..v.alto {
            for x in 0..v.ancho {
                if x == 0 || y == 0 || x == v.ancho - 1 || y == v.alto - 1 {
                    v.celdas[usize::from((v.alto + y) * v.ancho + x)] = TerrenoEncuentro::Muro;
                }
            }
        }
        for (x, y) in [(0, 0), (8, 0), (0, 8), (8, 8)] {
            let (glifo, fondo) = apariencia_solido(&v, x, y, 1, 2);
            assert_eq!(glifo, "+");
            assert_ne!(fondo, Color::Reset);
        }
    }
    #[test]
    fn encuadre_muestra_pared_alta_torso_y_cara_inferior() {
        let recursos = RecursosVisuales::cargar(
            &std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/terminal"),
        )
        .unwrap();
        let mut v = fixture();
        v.altura = 8;
        v.celdas.resize(9 * 9 * 8, TerrenoEncuentro::Aire);
        for z in 1..=5 {
            v.celdas[(z * 9) * 9 + 2] = TerrenoEncuentro::Muro;
        }
        v.fichas[0].y = 0;
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 40)).unwrap();
        terminal
            .draw(|f| {
                dibujar(
                    f,
                    &v,
                    &recursos,
                    false,
                    false,
                    CamaraEncuentro {
                        corte: 6,
                        manual: true,
                        centro: None,
                    },
                )
            })
            .unwrap();
        let buffer = terminal.backend().buffer();
        assert_eq!(
            buffer[(45, 2)].symbol(),
            "+",
            "coronamiento alto sin recorte"
        );
        assert_eq!(buffer[(49, 6)].symbol(), "A");
        assert_eq!(buffer[(49, 7)].symbol(), "^");
        assert_eq!(
            buffer[(41, 16)].bg,
            Color::DarkGray,
            "cara inferior fuera de la planta XY"
        );
        assert_eq!(encuadre_vertical(&v, 31, 0), (-6, 15));
        let (origen, alto) = encuadre_vertical(&v, 5, 0);
        let torso = 2 - i32::from(v.fichas[0].z) - 1 - origen;
        assert!(torso >= 2 && torso + 1 < 2 + i32::from(alto));
    }
    #[test]
    fn sombra_fondo_negro_y_longitud_independiente_del_corte() {
        use ratatui::{Terminal, backend::TestBackend};
        let recursos = RecursosVisuales::cargar(
            &std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/terminal"),
        )
        .unwrap();
        let mut v = fixture();
        v.fichas.clear();
        v.altura = 5;
        v.celdas.resize(9 * 9 * 5, TerrenoEncuentro::Aire);
        for z in 1..=3 {
            v.celdas[(z * 9 + 2) * 9 + 5] = TerrenoEncuentro::Muro;
        }
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        for corte in [1, 2, 4] {
            terminal
                .draw(|f| {
                    dibujar(
                        f,
                        &v,
                        &recursos,
                        false,
                        false,
                        CamaraEncuentro {
                            corte,
                            manual: true,
                            centro: None,
                        },
                    )
                })
                .unwrap();
            // Piso en (2,5): extremo lejano de la sombra de altura tres.
            assert_eq!(terminal.backend().buffer()[(35, 8)].bg, Color::Reset);
            assert_eq!(
                terminal.backend().buffer()[(33, 9)].bg,
                Color::Rgb(25, 35, 46)
            );
        }
    }
    #[test]
    fn sombra_bloque_elevado_con_aire_debajo() {
        let mut v = fixture();
        v.altura = 5;
        v.celdas.resize(9 * 9 * 5, TerrenoEncuentro::Aire);
        let bloque = (3 * 9 + 2) * 9 + 5;
        v.celdas[bloque] = TerrenoEncuentro::Suelo;
        for (x, y) in [(2, 4), (2, 5), (3, 5)] {
            assert!(suelo_en_sombra(&v, x, y, 0));
        }
        // Los niveles vacíos no rellenan los tramos primero y segundo.
        assert!(!suelo_en_sombra(&v, 4, 3, 0));
        assert!(!suelo_en_sombra(&v, 3, 4, 0));
        v.celdas[bloque] = TerrenoEncuentro::Desconocido;
        assert!(!suelo_en_sombra(&v, 2, 5, 0));
        v.celdas[bloque] = TerrenoEncuentro::Aire;
        assert!(!suelo_en_sombra(&v, 2, 5, 0));
    }
    #[test]
    fn sombra_diagonal_tres_niveles_solo_en_suelo_conocido() {
        let mut v = fixture();
        v.altura = 5;
        v.celdas.resize(9 * 9 * 5, TerrenoEncuentro::Aire);
        for z in 1..=3 {
            v.celdas[(z * 9 + 2) * 9 + 5] = TerrenoEncuentro::Muro;
        }
        for (x, y) in [
            (4, 2),
            (4, 3),
            (5, 3),
            (3, 3),
            (3, 4),
            (4, 4),
            (2, 4),
            (2, 5),
            (3, 5),
        ] {
            assert!(suelo_en_sombra(&v, x, y, 0), "{x},{y}");
        }
        assert!(!suelo_en_sombra(&v, 1, 6, 0));
        assert!(!suelo_en_sombra(&v, 5, 1, 0));
        assert!(suelo_en_sombra(&v, 2, 5, 0));
        v.celdas[5 * 9 + 2] = TerrenoEncuentro::Muro;
        assert!(!suelo_en_sombra(&v, 2, 5, 0));
        v.celdas[(3 * 9 + 2) * 9 + 5] = TerrenoEncuentro::Desconocido;
        assert!(!suelo_en_sombra(&v, 3, 5, 0));
    }
    #[test]
    fn seccion_plana_y_volumen_segun_altura_del_corte() {
        let recursos = RecursosVisuales::cargar(
            &std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/terminal"),
        )
        .unwrap();
        let mut v = fixture();
        v.fichas.clear();
        v.altura = 8;
        v.celdas.resize(9 * 9 * 8, TerrenoEncuentro::Aire);
        for z in 1..=4 {
            v.celdas[(z * 9 + 7) * 9 + 4] = TerrenoEncuentro::Muro;
        }
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
        for corte in 1..=7 {
            terminal
                .draw(|f| {
                    dibujar(
                        f,
                        &v,
                        &recursos,
                        false,
                        false,
                        CamaraEncuentro {
                            corte,
                            manual: true,
                            centro: None,
                        },
                    )
                })
                .unwrap();
            let filas: Vec<_> = (2..11)
                .filter(|&y| {
                    matches!(
                        terminal.backend().buffer()[(39, y)].bg,
                        Color::Gray | Color::DarkGray | Color::Rgb(32, 32, 32)
                    )
                })
                .collect();
            let cima = if corte <= 4 { 10 - corte } else { 5 };
            assert_eq!(filas, (cima..=9).collect::<Vec<_>>(), "corte {corte}");
        }
        // La sección del suelo usa su Z; al mirar encima se ve la cara Z+1.
        terminal
            .draw(|f| {
                dibujar(
                    f,
                    &v,
                    &recursos,
                    false,
                    false,
                    CamaraEncuentro {
                        corte: 0,
                        manual: true,
                        centro: None,
                    },
                )
            })
            .unwrap();
        assert_eq!(terminal.backend().buffer()[(33, 3)].bg, Color::Gray);
        terminal
            .draw(|f| {
                dibujar(
                    f,
                    &v,
                    &recursos,
                    false,
                    false,
                    CamaraEncuentro {
                        corte: 1,
                        manual: true,
                        centro: None,
                    },
                )
            })
            .unwrap();
        assert_eq!(
            terminal.backend().buffer()[(33, 2)].bg,
            Color::Rgb(25, 35, 46)
        );
    }
    #[test]
    fn piso_perimetral_sin_coronamiento_artificial() {
        let mut v = fixture();
        for (x, y) in [(0, 0), (8, 0), (0, 8), (8, 8), (4, 8), (0, 4)] {
            assert_eq!(apariencia_solido(&v, x, y, 0, 1), (".", Color::Reset));
        }
        // Tampoco hay una franja gris junto a los huecos internos.
        v.celdas[4 * 9 + 4] = TerrenoEncuentro::Vacio;
        assert_eq!(apariencia_solido(&v, 4, 3, 0, 1).0, ".");
        v.fichas.clear();
        let recursos = RecursosVisuales::cargar(
            &std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/terminal"),
        )
        .unwrap();
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
        terminal
            .draw(|f| {
                dibujar(
                    f,
                    &v,
                    &recursos,
                    false,
                    false,
                    CamaraEncuentro {
                        corte: 1,
                        manual: true,
                        centro: None,
                    },
                )
            })
            .unwrap();
        for punto in [(31, 2), (31, 10), (47, 2), (47, 10)] {
            assert_eq!(
                terminal.backend().buffer()[punto].bg,
                Color::Rgb(18, 26, 36)
            );
        }
        assert_eq!(
            terminal.backend().buffer()[(39, 5)].bg,
            Color::Rgb(25, 35, 46)
        );
    }
    #[test]
    fn solidos_corte_superficie_y_coronamiento() {
        let mut v = fixture();
        assert_eq!(apariencia_solido(&v, 4, 4, 0, 0), (" ", Color::Gray));
        assert_eq!(apariencia_solido(&v, 4, 4, 0, 1), (".", Color::Reset));
        v.celdas[81 + 4 * 9 + 4] = TerrenoEncuentro::Muro;
        assert_eq!(apariencia_solido(&v, 4, 4, 0, 2), (" ", Color::DarkGray));
        assert_eq!(apariencia_solido(&v, 4, 4, 1, 1), (" ", Color::Gray));
        assert_eq!(
            apariencia_solido(&v, 4, 4, 1, 2),
            ("+", Color::Rgb(32, 32, 32))
        );
        v.celdas[162 + 4 * 9 + 4] = TerrenoEncuentro::Desconocido;
        assert_eq!(
            apariencia_solido(&v, 4, 4, 1, 2),
            (" ", Color::Rgb(32, 32, 32))
        );
    }
    #[test]
    fn vista_oblicua_cuerpo_escalera_y_corte_estable() {
        use ratatui::{Terminal, backend::TestBackend};
        let recursos = RecursosVisuales::cargar(
            &std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/terminal"),
        )
        .unwrap();
        let mut v = fixture();
        v.escaleras.push((6, 6, 1));
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        let dibujar_vista = |t: &mut Terminal<TestBackend>, v: &VistaEncuentro, corte| {
            t.draw(|f| {
                dibujar(
                    f,
                    v,
                    &recursos,
                    false,
                    false,
                    CamaraEncuentro {
                        corte,
                        manual: true,
                        centro: None,
                    },
                )
            })
            .unwrap();
        };
        dibujar_vista(&mut terminal, &v, 2);
        let cuerpo = terminal.backend().buffer().clone();
        let buscar = |b: &ratatui::buffer::Buffer, signo: &str| {
            b.content
                .iter()
                .enumerate()
                .find_map(|(i, c)| ((160..880).contains(&i) && c.symbol() == signo).then_some(i))
                .unwrap_or_else(|| panic!("símbolo ausente: {signo}"))
        };
        let torso = buscar(&cuerpo, "A");
        let piernas = buscar(&cuerpo, "^");
        assert_eq!(piernas, torso + 80);
        assert_eq!(cuerpo.content[torso].bg, Color::Rgb(25, 35, 46));
        assert_eq!(cuerpo.content[piernas].bg, Color::Rgb(18, 26, 36));
        buscar(&cuerpo, "△");
        // Una columna detrás comparte píxel con los pies, no su casilla física.
        let sin_columna = v.clone();
        for z in 0..=2 {
            v.celdas[(z * 9 + 3) * 9 + 4] = TerrenoEncuentro::Muro;
        }
        dibujar_vista(&mut terminal, &v, 2);
        assert_eq!(terminal.backend().buffer().content[piernas].symbol(), "^");
        assert_eq!(
            terminal.backend().buffer().content[piernas].bg,
            Color::Reset
        );
        v = sin_columna;

        v.altura = 4;
        v.celdas.resize(9 * 9 * 4, TerrenoEncuentro::Aire);
        let pared = usize::from((3 * v.alto + 5) * v.ancho + 4);
        v.celdas[pared] = TerrenoEncuentro::Muro;
        dibujar_vista(&mut terminal, &v, 3);
        assert_eq!(
            terminal.backend().buffer().content[torso].fg,
            Color::Rgb(0, 0, 0)
        );
        assert_eq!(terminal.backend().buffer().content[torso].bg, Color::Cyan);
        v.celdas[pared] = TerrenoEncuentro::Desconocido;
        dibujar_vista(&mut terminal, &v, 3);
        assert_ne!(terminal.backend().buffer().content[torso].symbol(), "A");

        dibujar_vista(&mut terminal, &v, 1);
        assert_eq!(buscar(terminal.backend().buffer(), "^"), piernas);
        assert!(
            !terminal
                .backend()
                .buffer()
                .content
                .iter()
                .enumerate()
                .any(|(i, c)| (160..880).contains(&i) && c.symbol() == "A")
        );
    }
    #[test]
    fn consecuencias_locales_muestra_persona_y_opciones_de_evacuacion() {
        use ratatui::{Terminal, backend::TestBackend};
        let recursos = RecursosVisuales::cargar(
            &std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/terminal"),
        )
        .unwrap();
        let mut v = fixture();
        v.evacuacion_pendiente = vec![desert_tiger_app::ParticipanteEvacuacion {
            id: 1,
            nombre: "Nadine".into(),
            motivo: "incapacitado, sin evacuar".into(),
        }];
        v.pausa_decision = true;
        let antes = v.clone();
        let mut t = Terminal::new(TestBackend::new(100, 30)).unwrap();
        t.draw(|f| {
            dibujar(
                f,
                &v,
                &recursos,
                false,
                false,
                CamaraEncuentro {
                    corte: 2,
                    manual: false,
                    centro: None,
                },
            )
        })
        .unwrap();
        let texto = t
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect::<String>();
        assert!(texto.contains("Nadine"));
        assert!(texto.contains("Enter auxiliar"));
        assert!(texto.contains("A abandonar"));
        assert_eq!(v, antes);
    }
    #[test]
    fn corte_altura_dibuja_fichas_impactos_y_admite_resize() {
        let recursos = RecursosVisuales::cargar(
            &std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/terminal"),
        )
        .unwrap();
        let mut v = fixture();
        let mut t = Terminal::new(TestBackend::new(80, 24)).unwrap();
        t.draw(|f| {
            dibujar(
                f,
                &v,
                &recursos,
                true,
                false,
                CamaraEncuentro {
                    corte: 2,
                    manual: false,
                    centro: None,
                },
            )
        })
        .unwrap();
        let texto = t
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect::<String>();
        assert!(texto.contains("A*"));
        assert!(texto.contains("El grupo entra en combate."));
        assert!(texto.contains("herido"));
        v.fichas[0].impacto = Some(false);
        t.draw(|f| {
            dibujar(
                f,
                &v,
                &recursos,
                false,
                false,
                CamaraEncuentro {
                    corte: 2,
                    manual: false,
                    centro: None,
                },
            )
        })
        .unwrap();
        let texto = t
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect::<String>();
        assert!(texto.contains("A-"));
        v.celdas[4 * 9 + 3] = TerrenoEncuentro::Muro;
        for (escenario, nombre) in [
            (EscenarioEncuentro::Bosque, "bosque"),
            (EscenarioEncuentro::Montana, "montaña"),
            (EscenarioEncuentro::Playa, "playa"),
            (EscenarioEncuentro::Ciudad, "ciudad"),
            (EscenarioEncuentro::Palacio, "palacio"),
        ] {
            v.escenario = escenario;
            t.draw(|f| {
                dibujar(
                    f,
                    &v,
                    &recursos,
                    true,
                    false,
                    CamaraEncuentro {
                        corte: 2,
                        manual: false,
                        centro: None,
                    },
                )
            })
            .unwrap();
            let texto = t
                .backend()
                .buffer()
                .content
                .iter()
                .map(|c| c.symbol())
                .collect::<String>();
            assert!(texto.contains(nombre));
        }
        t.backend_mut().resize(120, 40);
        t.resize(Rect::new(0, 0, 120, 40)).unwrap();
        t.draw(|f| {
            dibujar(
                f,
                &v,
                &recursos,
                true,
                true,
                CamaraEncuentro {
                    corte: 2,
                    manual: false,
                    centro: None,
                },
            )
        })
        .unwrap();
        t.backend_mut().resize(12, 5);
        t.resize(Rect::new(0, 0, 12, 5)).unwrap();
        t.draw(|f| {
            dibujar(
                f,
                &v,
                &recursos,
                true,
                false,
                CamaraEncuentro {
                    corte: 2,
                    manual: false,
                    centro: None,
                },
            )
        })
        .unwrap();
    }
}
