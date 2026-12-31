//! Reproducción local de estados ya resueltos; no contiene reglas de combate.
use crate::recursos::RecursosVisuales;
use desert_tiger_app::{
    AccionPuerta, Agua, Arma, ArmaDistancia, Asentamiento, ClaseEfecto, ClaseIndicacion,
    EfectoVisible, Escudo, FichaEncuentro, FraseVisible, GravedadHerida, GuardiaFicha,
    IndicacionVisible, ObjetivoAtaque, PosturaFicha, RitmoPulso, Terreno, TerrenoEncuentro,
    TipoEncuadre, TipoEscenario, VistaEncuentro,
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
            Some(TerrenoEncuentro::Aire | TerrenoEncuentro::Vacio | TerrenoEncuentro::Agua(_))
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

/// El catálogo de adornos, cargado al empezar (contrato 15, 4.15).
pub(crate) static CATALOGO: std::sync::OnceLock<desert_tiger_app::CatalogoAdornos> =
    std::sync::OnceLock::new();

pub(crate) fn color_adorno(nombre: &str) -> Color {
    // Uno de los 16 de la terminal, elegido en el editor: con el tema.
    if let Some(color) = nombre
        .strip_prefix(desert_tiger_app::PREFIJO_TERMINAL)
        .and_then(desert_tiger_app::color_retrato_por_nombre)
    {
        return crate::dibujo_caracteres::color_retrato(color);
    }
    if let Some(hex) = nombre.strip_prefix('#')
        && let Ok(n) = u32::from_str_radix(hex, 16)
    {
        return Color::Rgb((n >> 16) as u8, (n >> 8) as u8, n as u8);
    }
    match nombre {
        "blanco" => Color::Rgb(225, 225, 215),
        "gris" => Color::Rgb(150, 150, 150),
        "grisOscuro" => Color::Rgb(90, 90, 90),
        "rojo" => Color::Rgb(190, 60, 50),
        "rojoOscuro" => Color::Rgb(120, 35, 35),
        "rosa" => Color::Rgb(220, 130, 170),
        "naranja" => Color::Rgb(230, 130, 40),
        "amarillo" => Color::Rgb(230, 200, 70),
        "dorado" => Color::Rgb(200, 160, 50),
        "verde" => Color::Rgb(90, 170, 70),
        "verdeOscuro" => Color::Rgb(50, 110, 50),
        "oliva" => Color::Rgb(140, 140, 70),
        "azul" => Color::Rgb(70, 110, 200),
        "cian" => Color::Rgb(110, 190, 200),
        "marron" => Color::Rgb(150, 100, 55),
        "marronOscuro" => Color::Rgb(100, 65, 35),
        "beige" => Color::Rgb(210, 190, 150),
        "terracota" => Color::Rgb(190, 100, 60),
        _ => Color::White,
    }
}

/// El dibujo de un adorno o una puerta del catálogo; sin catálogo, la
/// inicial de la clave.
fn dibujo_adorno(clave: &str) -> desert_tiger_app::DibujoAdorno {
    CATALOGO
        .get()
        .and_then(|c| c.dibujo(clave))
        .cloned()
        .unwrap_or_else(|| desert_tiger_app::DibujoAdorno {
            filas: vec![vec![Some(desert_tiger_app::GlifoAdorno {
                caracter: clave.chars().take(1).collect(),
                color: "blanco".into(),
                fondo: None,
            })]],
            ancla: 0,
        })
}

/// La clave del catálogo para una puerta: según la pared en que está, su
/// estado y si es la hoja de un portón (otra puerta al lado).
fn clave_puerta(v: &VistaEncuentro, x: u16, y: u16, z: u16, abierta: bool) -> String {
    let celda = |x: i32, y: i32| {
        if x < 0 || y < 0 || x >= i32::from(v.ancho) || y >= i32::from(v.alto) {
            return None;
        }
        v.celdas
            .get(usize::from((z * v.alto + y as u16) * v.ancho + x as u16))
            .copied()
    };
    let (xi, yi) = (i32::from(x), i32::from(y));
    let puerta = |c: Option<TerrenoEncuentro>| {
        matches!(
            c,
            Some(TerrenoEncuentro::PuertaAbierta | TerrenoEncuentro::PuertaCerrada)
        )
    };
    let muro_o_puerta =
        |c: Option<TerrenoEncuentro>| puerta(c) || c == Some(TerrenoEncuentro::Muro);
    let horizontal = muro_o_puerta(celda(xi - 1, yi)) && muro_o_puerta(celda(xi + 1, yi));
    let porton = [(-1, 0), (1, 0), (0, -1), (0, 1)]
        .iter()
        .any(|(dx, dy)| puerta(celda(xi + dx, yi + dy)));
    let base = match (porton, abierta) {
        (false, false) => "puertaCerrada",
        (false, true) => "puertaAbierta",
        (true, false) => "portonCerrado",
        (true, true) => "portonAbierto",
    };
    format!("{base}{}", if horizontal { "H" } else { "V" })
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
            Some(TerrenoEncuentro::Aire | TerrenoEncuentro::Vacio | TerrenoEncuentro::Agua(_))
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
    /// En qué momento del pulso está la presentación.
    pub momento: Momento,
    /// Paso de la animación (250 ms): mueve el agua.
    pub paso: usize,
}

/// Momentos de un pulso, uno después del otro: primero el anuncio del
/// encuadre y después un foco por cada efecto.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum Momento {
    /// El anuncio: rótulos y flechas, sin efectos.
    Encuadre,
    /// Foco en los efectos `desde..hasta` (uno, o todos los del choque de
    /// una carga, juntos); `avance` de su animación, de 0 a 1 (más allá de 1
    /// queda el último fotograma).
    Efecto {
        desde: usize,
        hasta: usize,
        avance: f32,
    },
    /// Pasaron todos los focos: queda lo que dejaron.
    #[default]
    Resto,
}

/// La flecha de una mirada.
fn flecha((dx, dy): (i8, i8), ascii: bool) -> &'static str {
    match (dx.signum(), dy.signum(), ascii) {
        (1, 0, false) => "→",
        (-1, 0, false) => "←",
        (0, -1, false) => "↑",
        (0, 1, false) => "↓",
        (1, -1, false) => "↗",
        (-1, -1, false) => "↖",
        (1, 1, false) => "↘",
        (-1, 1, false) => "↙",
        (1, _, true) => ">",
        (-1, _, true) => "<",
        (0, -1, true) => "^",
        (0, 1, true) => "v",
        _ => "·",
    }
}

/// Lo que se ve al lado de una ficha en pie cuando no hace nada que
/// mostrar. Tranquilo: la lanza parada (punta arriba, vara abajo); el escudo
/// va del otro lado de la letra, en la casilla vecina. En alerta: la lanza en diagonal y el escudo abajo. Listo para
/// pelear: el escudo sube al lado de la letra, del lado del rival (o, sin
/// escudo, ahí va el arma); el arma que va más allá del escudo se dibuja
/// después, si la casilla vecina está libre.
fn pieza_al_lado(f: &FichaEncuentro, torso: bool, ascii: bool) -> Option<&'static str> {
    // El derribado no está en guardia: solo su letra y la `v`.
    if f.golpes >= 2 || f.postura == PosturaFicha::Derribado {
        return None;
    }
    // El pulso en que tira, el arma a distancia hacia el blanco (contrato
    // 23, §8.1).
    if let (true, Some((arma, hacia))) = (torso, f.tiro) {
        return Some(glifo_tirador(arma, hacia, ascii));
    }
    let escudo = f.escudo.map(|e| glifo_escudo(e, ascii));
    let vara = if ascii { "|" } else { "|" };
    match (f.guardia, torso) {
        (GuardiaFicha::Tranquilo, true) => f.lanza.then_some(if ascii { "|" } else { "ᛏ" }),
        (GuardiaFicha::Tranquilo, false) => f.lanza.then_some(vara),
        (GuardiaFicha::Alerta, true) => f.lanza.then_some(if ascii { "/" } else { "↗" }),
        (GuardiaFicha::Alerta, false) => escudo,
        (GuardiaFicha::Pelea, true) => escudo.or(arma_lista(f, ascii)),
        (_, false) => None,
    }
}

/// Quien tira: el arco abierto hacia el blanco, la jabalina o el cuchillo.
fn glifo_tirador(arma: ArmaDistancia, (dx, _): (i8, i8), ascii: bool) -> &'static str {
    match (arma, ascii) {
        (ArmaDistancia::ArcoCorto | ArmaDistancia::ArcoLargo, _) if dx < 0 => "(",
        (ArmaDistancia::ArcoCorto | ArmaDistancia::ArcoLargo, _) => ")",
        (ArmaDistancia::Jabalinas, _) => "/",
        (ArmaDistancia::Cuchillos, false) => "†",
        (ArmaDistancia::Cuchillos, true) => "'",
    }
}

/// Lo que vuela: la flecha apunta hacia donde va.
fn glifo_vuelo(arma: ArmaDistancia, hacia: (i8, i8), ascii: bool) -> &'static str {
    match (arma, ascii) {
        (ArmaDistancia::ArcoCorto | ArmaDistancia::ArcoLargo, _) => flecha(hacia, ascii),
        (ArmaDistancia::Jabalinas, false) => "—",
        (ArmaDistancia::Jabalinas, true) => "=",
        (ArmaDistancia::Cuchillos, false) => "·",
        (ArmaDistancia::Cuchillos, true) => "'",
    }
}

fn glifo_escudo(e: Escudo, ascii: bool) -> &'static str {
    match (e, ascii) {
        (Escudo::Chico, false) => "ၜ",
        (Escudo::Mediano, false) => "𐐅",
        (Escudo::Grande, false) => "႐",
        (Escudo::Chico, true) => "°",
        (Escudo::Mediano, true) => "O",
        (Escudo::Grande, true) => "0",
    }
}

/// El arma con que pelea, lista: la lanza apunta al rival; sin lanza, el
/// arma corta.
fn arma_lista(f: &FichaEncuentro, ascii: bool) -> Option<&'static str> {
    if f.lanza {
        return Some(flecha(f.hacia.unwrap_or((1, 0)), ascii));
    }
    f.corta.and_then(|a| match (a, ascii) {
        (Arma::Espada, false) => Some("⸸"),
        (Arma::Hacha, false) => Some("⅂"),
        (Arma::Maza, false) => Some("⚲"),
        (Arma::Espada, true) => Some("+"),
        (Arma::Hacha, true) => Some("7"),
        (Arma::Maza, true) => Some("*"),
        (Arma::Lanza, _) => None,
    })
}

/// Las columnas de la letra y de lo que va a su lado dentro de la casilla.
/// Con el rival a la izquierda, la ficha se da vuelta (salvo en alerta): la
/// letra a la derecha y lo que lleva a su izquierda.
fn columnas(f: &FichaEncuentro) -> (u16, u16) {
    if a_la_izquierda(f) && f.guardia != GuardiaFicha::Alerta {
        (1, 0)
    } else {
        (0, 1)
    }
}

/// El rival más cercano está a la izquierda: escudo y lanza van de ese lado.
fn a_la_izquierda(f: &FichaEncuentro) -> bool {
    f.hacia.is_some_and(|(dx, _)| dx < 0)
}

/// Los colores propios de quien es del grupo del jugador: la letra en el
/// secundario y lo demás (piernas, armas, escudo) en el principal.
fn colores_propios(f: &FichaEncuentro) -> Option<(Color, Color)> {
    use crate::dibujo_caracteres::color_retrato;
    f.colores
        .filter(|_| f.aliado)
        .map(|c| (color_retrato(c.secundario), color_retrato(c.principal)))
}

/// Intervalo de referencia del encuentro: a esa velocidad rigen las pausas base.
pub(crate) const INTERVALO_BASE: Duration = Duration::from_millis(350);

/// La letra de una ficha en pie: cada uno del grupo con la suya; de los
/// otros, quien pelea con la letra de su clase (`E` sin clase), `g` la gente
/// de la calle y `s` quien solo estaba ahí (un sirviente).
fn letra_de(f: &FichaEncuentro) -> char {
    if f.aliado {
        (b'A' + (f.id % 26) as u8) as char
    } else if f.gente {
        'g'
    } else if f.presente {
        's'
    } else {
        f.letra
    }
}

/// Pausa del encuadre a velocidad normal, escalada como el intervalo. Solo se
/// detiene el tablero para pensar (alguien decide) o para respirar tras un
/// cierre; los choques, dudas y caídas pasan sin cortar el ritmo.
pub(crate) fn pausa_encuadre(v: &VistaEncuentro, intervalo: Duration) -> Duration {
    let focos: u64 = grupos(v).iter().map(|(_, ms)| ms).sum();
    escalar(
        Duration::from_millis(chispa(v) + anuncio(v) + quieto(v) + focos),
        intervalo,
    )
}

/// El instante quieto antes de los golpes del choque de una carga.
const QUIETO_CHOQUE: u64 = 600;
fn quieto(v: &VistaEncuentro) -> u64 {
    if v.ritmo == RitmoPulso::Choque && v.efectos.len() > primer_foco(v) {
        QUIETO_CHOQUE
    } else {
        0
    }
}

/// Los focos del pulso, en orden, con su duración: uno por efecto, salvo en
/// el choque de una carga, donde los golpes se ven todos juntos.
fn grupos(v: &VistaEncuentro) -> Vec<(std::ops::Range<usize>, u64)> {
    let desde = primer_foco(v);
    if desde >= v.efectos.len() {
        return vec![];
    }
    if v.ritmo == RitmoPulso::Choque {
        let ms = v.efectos[desde..]
            .iter()
            .filter(|e| es_foco(e))
            .map(foco_efecto)
            .max()
            .unwrap_or(0);
        return if ms == 0 {
            vec![]
        } else {
            vec![(desde..v.efectos.len(), ms)]
        };
    }
    // Nadar y trepar no son focos: solo suenan y se ven en la ficha. Cada
    // casilla nadada o trepada no debe detener el pulso ni mostrar un cartel.
    // Los tiros de un pulso vuelan juntos, en un solo foco (contrato 23,
    // §8.2): diez arqueros no hacen esperar diez veces.
    let mut grupos: Vec<(std::ops::Range<usize>, u64)> = vec![];
    for (k, e) in v.efectos.iter().enumerate().skip(desde) {
        if !es_foco(e) {
            continue;
        }
        let tiro = matches!(e.clase, ClaseEfecto::Tiro { .. });
        if let Some((r, ms)) = grupos.last_mut()
            && tiro
            && r.end == k
            && matches!(v.efectos[r.start].clase, ClaseEfecto::Tiro { .. })
        {
            r.end = k + 1;
            *ms = (*ms).max(foco_efecto(e));
            continue;
        }
        grupos.push((k..k + 1, foco_efecto(e)));
    }
    grupos
}

/// Nadar y trepar se oyen al llegar el pulso, sin detenerlo: no son focos.
fn es_foco(e: &EfectoVisible) -> bool {
    !matches!(
        e.clase,
        ClaseEfecto::Nado { .. } | ClaseEfecto::Trepa { .. }
    )
}

/// Lo que dura la chispa del choque de una carga (diseño de la carga, 4.13).
const CHISPA_MS: u64 = 700;
/// La chispa del choque va primero, apenas dejan de moverse, antes del
/// anuncio: es el primer efecto del pulso, si lo hay.
fn chispa(v: &VistaEncuentro) -> u64 {
    if matches!(
        v.efectos.first().map(|e| &e.clase),
        Some(ClaseEfecto::Choque { .. })
    ) {
        CHISPA_MS
    } else {
        0
    }
}
/// El primer efecto que se muestra después del anuncio: después de la
/// chispa, si la hay.
fn primer_foco(v: &VistaEncuentro) -> usize {
    usize::from(chispa(v) > 0)
}

/// Pausa del anuncio del encuadre, en milisegundos a velocidad normal: la de
/// su tipo y el tiempo de leer lo que explica.
fn anuncio(v: &VistaEncuentro) -> u64 {
    let Some(e) = v.encuadre.as_ref().filter(|_| !v.anunciado) else {
        return 0;
    };
    let base = match e.tipo {
        TipoEncuadre::Comportamiento
        | TipoEncuadre::Respuesta
        | TipoEncuadre::Alerta
        | TipoEncuadre::Situacion => 1600,
        TipoEncuadre::Desenlace | TipoEncuadre::Quiebre => 900,
        _ => 0,
    };
    base + e.frases.iter().map(|f| lectura(&f.texto)).sum::<u64>()
}

/// Lo que se alarga una pausa para leer una frase, a velocidad normal.
fn lectura(texto: &str) -> u64 {
    if texto.is_empty() {
        return 0;
    }
    (300 + 15 * texto.chars().count() as u64).min(1500)
}

/// La paleta de la chispa del choque: colores llamativos y poco comunes para
/// una chispa (diseño de la carga, 4.13).
const CHISPA: [Color; 8] = [
    Color::Rgb(0, 255, 255),
    Color::Rgb(255, 0, 255),
    Color::Rgb(150, 255, 0),
    Color::Rgb(140, 60, 255),
    Color::Rgb(0, 110, 255),
    Color::Rgb(255, 80, 180),
    Color::Rgb(255, 240, 0),
    Color::Rgb(255, 255, 255),
];

/// Las chispas calmas, la mayoría: gris, blanco, amarillo y naranja
/// apagados.
const CHISPA_CALMA: [Color; 4] = [
    Color::Rgb(190, 190, 185),
    Color::Rgb(250, 245, 230),
    Color::Rgb(225, 195, 95),
    Color::Rgb(215, 135, 60),
];

/// El color de la chispa `k` de `n`: solo 2 o 3, repartidas entre todas,
/// llevan los colores llamativos; las demás, los calmos.
fn color_de_chispa(k: usize, n: usize) -> Color {
    let llamativas = if n >= 6 { 3 } else { 2.min(n) };
    let es_llamativa = (0..llamativas).any(|j| j * n / llamativas == k);
    if es_llamativa {
        CHISPA[(3 * k) % CHISPA.len()]
    } else {
        CHISPA_CALMA[k % CHISPA_CALMA.len()]
    }
}

/// Hacia dónde saltan las chispitas, en ocho rumbos.
const RUMBOS_CHISPA: [(i16, i16); 8] = [
    (-1, -1),
    (0, -1),
    (1, -1),
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
];

/// La chispita que salta, según el avance: grande al saltar, chica al
/// apagarse; al principio y al final, nada.
fn chispita(avance: f32, ascii: bool) -> Option<&'static str> {
    match avance {
        a if (0.08..0.4).contains(&a) => Some("*"),
        a if (0.4..0.75).contains(&a) => Some(if ascii { "." } else { "·" }),
        _ => None,
    }
}

/// El brillo de la chispa a lo largo de su animación, de 0 a 1: destella
/// casi enseguida, como un golpe, y se apaga despacio.
fn brillo_chispa(avance: f32) -> f32 {
    const PICO: f32 = 0.1;
    let a = avance.clamp(0.0, 1.0);
    if a < PICO {
        a / PICO
    } else {
        (1.0 - a) / (1.0 - PICO)
    }
}

/// El fondo y el carácter de una casilla de la chispa con su color y su
/// brillo: oscura al empezar y al apagarse, su color a medio brillo y casi
/// blanca en el pico.
fn color_chispa(color: Color, brillo: f32) -> (Color, Color) {
    let Color::Rgb(r, g, b) = color else {
        return (color, Color::White);
    };
    let mezclar = |c: u8, hacia: f32, k: f32| (f32::from(c) + (hacia - f32::from(c)) * k) as u8;
    let tono = |k: f32| {
        // Hasta 0,7 sube desde lo oscuro hasta el color; de ahí, hacia el
        // blanco.
        if k < 0.7 {
            let k = k / 0.7;
            Color::Rgb(
                mezclar(r, 0.0, 1.0 - k),
                mezclar(g, 0.0, 1.0 - k),
                mezclar(b, 0.0, 1.0 - k),
            )
        } else {
            let k = (k - 0.7) / 0.3 * 0.8;
            Color::Rgb(
                mezclar(r, 255.0, k),
                mezclar(g, 255.0, k),
                mezclar(b, 255.0, k),
            )
        }
    };
    // El carácter va un poco más brillante que el fondo.
    (tono(brillo), tono((brillo + 0.25).min(1.0)))
}

/// Duración de la animación de un efecto, a velocidad normal.
const ANIMACION_EFECTO: u64 = 900;

/// Foco de cada efecto: su animación y un momento para mirarlo.
fn foco_efecto(e: &EfectoVisible) -> u64 {
    let mirar = match e.clase {
        // Un instante para ver dónde chocaron.
        ClaseEfecto::Choque { .. } => 300,
        ClaseEfecto::Herida { .. } => 500,
        ClaseEfecto::Salto { .. } => 400,
        // El nado solo necesita un destello sonoro y visual; no debe detener
        // el pulso como un salto o una herida.
        ClaseEfecto::Nado { .. } | ClaseEfecto::Trepa { .. } => 100,
        ClaseEfecto::Empuje { .. } | ClaseEfecto::Levanta { .. } => 200,
        // Soltar a quien vinieron a buscar merece mirarlo un poco más.
        ClaseEfecto::Libera { .. } => 600,
        ClaseEfecto::Oye { .. } => 400,
        // Que los descubran cambia todo: hay que verlo.
        ClaseEfecto::Alarma { .. } => 800,
        ClaseEfecto::Grito { .. } => 500,
        // Una pausa para leer el paso en silencio antes de saber si lo oyó.
        ClaseEfecto::Sigilo { .. } => 700,
        ClaseEfecto::Pisada { .. } => 600,
        // Lo que paró el escudo o salvó una pieza: casi una herida.
        ClaseEfecto::Escudo { .. } | ClaseEfecto::Salvado { .. } => 400,
        // Lo que se tira vuela hasta el blanco.
        ClaseEfecto::Tiro { .. } => 400,
        // La espera antes de saber si la puerta cede: lo que suena la
        // ganzúa trabajando, o el esfuerzo de quien junta fuerzas.
        ClaseEfecto::IntentoPuerta {
            accion: AccionPuerta::Ganzua,
            ..
        } => 900,
        ClaseEfecto::IntentoPuerta {
            accion: AccionPuerta::Golpe,
            ..
        } => 600,
        // Y lo que se abre, se rompe o aguanta.
        ClaseEfecto::PuertaCede { .. } => 700,
    };
    ANIMACION_EFECTO + mirar + lectura(&e.frase.texto)
}

/// Las puertas que se abren en este pulso y todavía tienen que verse
/// cerradas: hasta que llega el foco de su resultado (`PuertaCede`), el
/// jugador no sabe si cedieron.
fn puertas_por_abrir(v: &VistaEncuentro, momento: Momento) -> Vec<(u16, u16, u16)> {
    v.efectos
        .iter()
        .enumerate()
        .filter_map(|(k, e)| match e.clase {
            ClaseEfecto::PuertaCede {
                en, abierta: true, ..
            } => Some((k, en)),
            _ => None,
        })
        .filter(|(k, _)| match momento {
            Momento::Encuadre => true,
            Momento::Efecto { hasta, .. } => hasta <= *k,
            Momento::Resto => false,
        })
        .map(|(_, en)| en)
        .collect()
}

/// El salto que está en foco y su avance. Se calcula antes de dibujar las
/// fichas para ocultar la posición final mientras el personaje está en el
/// aire; de lo contrario el efecto se vería como un símbolo sobre un personaje
/// que ya apareció en el destino.
fn salto_activo(
    v: &VistaEncuentro,
    momento: Momento,
) -> Option<(usize, (u16, u16, u16), (u16, u16, u16), f32)> {
    let Momento::Efecto {
        desde: indice,
        hasta,
        avance,
    } = momento
    else {
        return None;
    };
    if hasta != indice + 1 {
        return None;
    }
    let e = v.efectos.get(indice)?;
    let ClaseEfecto::Salto {
        saltador,
        desde,
        hasta,
        ..
    } = e.clase
    else {
        return None;
    };
    Some((saltador, desde, hasta, avance.clamp(0.0, 1.0)))
}

/// Punto visible de una ficha durante el salto. La parábola levanta la ficha
/// dos filas en el centro y la interpolación horizontal aprovecha todos los
/// redibujos de la animación, no solo tres posiciones discretas.
fn punto_salto(desde: (u16, u16), hasta: (u16, u16), avance: f32) -> (u16, u16) {
    let t = avance.clamp(0.0, 1.0);
    let x = (f32::from(desde.0) + (f32::from(hasta.0) - f32::from(desde.0)) * t).round() as u16;
    let base = (f32::from(desde.1) + (f32::from(hasta.1) - f32::from(desde.1)) * t).round() as u16;
    let arco = (4.0 * t * (1.0 - t)).round() as u16;
    (x, base.saturating_sub(arco))
}

/// Momento del pulso tras `transcurrido` desde que llegó la vista.
pub(crate) fn momento(v: &VistaEncuentro, transcurrido: Duration, intervalo: Duration) -> Momento {
    let chispa = escalar(Duration::from_millis(chispa(v)), intervalo);
    if transcurrido < chispa {
        return Momento::Efecto {
            desde: 0,
            hasta: 1,
            avance: transcurrido.as_secs_f32() / chispa.as_secs_f32().max(f32::EPSILON),
        };
    }
    let mut inicio = chispa + escalar(Duration::from_millis(anuncio(v) + quieto(v)), intervalo);
    if transcurrido < inicio {
        return Momento::Encuadre;
    }
    let animacion = escalar(Duration::from_millis(ANIMACION_EFECTO), intervalo);
    for (rango, ms) in grupos(v) {
        let fin = inicio + escalar(Duration::from_millis(ms), intervalo);
        if transcurrido < fin {
            return Momento::Efecto {
                desde: rango.start,
                hasta: rango.end,
                avance: (transcurrido - inicio).as_secs_f32()
                    / animacion.as_secs_f32().max(f32::EPSILON),
            };
        }
        inicio = fin;
    }
    Momento::Resto
}

/// Cada cuánto redibujar durante la animación de un efecto.
pub(crate) fn paso_efecto(intervalo: Duration) -> Duration {
    // Más fino que los tres fotogramas: la chispa sube y baja de a poco.
    escalar(Duration::from_millis(ANIMACION_EFECTO / 15), intervalo)
}

fn escalar(base: Duration, intervalo: Duration) -> Duration {
    base.mul_f64(intervalo.as_secs_f64() / INTERVALO_BASE.as_secs_f64())
}

/// Ancho máximo del texto que explica lo que pasa.
const ANCHO_EXPLICACION: u16 = 44;

/// Escribe las frases en la primera franja libre debajo de `puntos` (las
/// fichas en pantalla), o encima si abajo no hay; sin puntos, al pie del
/// tablero. `filas` es el rango de filas del tablero y `ocupadas`, lo que no
/// se puede tapar.
fn dibujar_explicacion(
    frame: &mut Frame<'_>,
    frases: &[&FraseVisible],
    puntos: &[(u16, u16)],
    filas: (u16, u16),
    ocupadas: &std::collections::BTreeSet<(u16, u16)>,
) {
    let a = frame.area();
    let ancho = ANCHO_EXPLICACION.min(a.width.saturating_sub(4)).max(8);
    let lineas: Vec<(String, Color)> = frases
        .iter()
        .flat_map(|f| {
            let color = match f.aliado {
                Some(true) => Color::LightCyan,
                Some(false) => Color::LightYellow,
                None => Color::White,
            };
            crate::campamento::envolver(&f.texto, usize::from(ancho - 2))
                .into_iter()
                .map(move |l| (l, color))
        })
        .filter(|(l, _)| !l.trim().is_empty())
        .collect();
    let Some(largo) = lineas
        .iter()
        .map(|(l, _)| l.chars().count() as u16 + 2)
        .max()
    else {
        return;
    };
    let n = lineas.len() as u16;
    let (arriba, abajo) = filas;
    let centro = match (
        puntos.iter().map(|p| p.0).min(),
        puntos.iter().map(|p| p.0).max(),
    ) {
        (Some(x0), Some(x1)) => (x0 + x1) / 2 + 1,
        _ => a.width / 2,
    };
    let x0 = centro
        .saturating_sub(largo / 2)
        .min(a.width.saturating_sub(largo + 1))
        .max(1);
    let libre = |fila: u16| {
        fila >= arriba
            && fila + n <= abajo
            && (fila..fila + n).all(|y| (x0..x0 + largo).all(|x| !ocupadas.contains(&(x, y))))
    };
    let (y0, y1) = match (
        puntos.iter().map(|p| p.1).min(),
        puntos.iter().map(|p| p.1).max(),
    ) {
        (Some(y0), Some(y1)) => (y0, y1),
        _ => (abajo, abajo),
    };
    let fila = (y1 + 1..abajo)
        .find(|&f| libre(f))
        .or_else(|| (arriba..y0.saturating_sub(n)).rev().find(|&f| libre(f)))
        .unwrap_or_else(|| (y1 + 1).min(abajo.saturating_sub(n)).max(arriba));
    for (k, (linea, color)) in lineas.into_iter().enumerate() {
        let y = fila + k as u16;
        if y >= a.height {
            break;
        }
        let area = Rect::new(x0, y, largo.min(a.width.saturating_sub(x0)), 1);
        frame.render_widget(Clear, area);
        frame.render_widget(
            Paragraph::new(format!(" {linea} ")).style(Style::default().fg(color).bg(Color::Reset)),
            area,
        );
    }
}

/// Punta de flecha en la dirección del paso.
fn punta(paso: (i32, i32), ascii: bool) -> &'static str {
    match (paso.0.signum(), paso.1.signum(), ascii) {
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
    }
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

/// Pisos de cada altura, oscuro y claro para el cuadriculado: cada altura
/// tiene su color, y cuanto más alta, más clara. Así se distinguen las
/// terrazas de una ladera aunque se vean de arriba.
type Rgb = (u8, u8, u8);
const PISOS: [(Rgb, Rgb); 8] = [
    ((18, 26, 36), (25, 35, 46)),
    ((24, 34, 25), (33, 44, 31)),
    ((40, 34, 20), (50, 43, 27)),
    ((38, 24, 36), (48, 32, 46)),
    ((20, 40, 40), (28, 51, 51)),
    ((44, 28, 22), (55, 37, 30)),
    ((36, 40, 20), (46, 51, 27)),
    ((32, 26, 48), (42, 35, 60)),
];

/// El fondo de un piso en sombra.
fn oscurecer(c: Color) -> Color {
    match c {
        Color::Rgb(r, g, b) => Color::Rgb(r / 2, g / 2, b / 2),
        otro => otro,
    }
}

/// El fondo del piso en la altura `z`.
fn color_piso(z: u16, claro: bool) -> Color {
    let (oscuro, luz) = PISOS[usize::from(z) % PISOS.len()];
    let (r, g, b) = if claro { luz } else { oscuro };
    Color::Rgb(r, g, b)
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
    let salto_activo = salto_activo(v, presentacion.momento);
    let por_abrir = puertas_por_abrir(v, presentacion.momento);
    // La parte baja de una ficha que ocupa la superficie del agua queda
    // sumergida. El torso se sigue dibujando en la fila superior.
    let nadando = |f: &FichaEncuentro| {
        v.celdas
            .get(usize::from((f.z * v.alto + f.y) * v.ancho + f.x))
            .is_some_and(|t| matches!(t, TerrenoEncuentro::Agua(_)))
    };
    // La decisión se ofrece cuando terminó de verse el pulso que la trajo.
    let decision = v
        .decision
        .as_ref()
        .filter(|_| presentacion.momento == Momento::Resto);
    // En el foco de un efecto se ven solo sus protagonistas; el anuncio del
    // pulso ya pasó y sus rótulos no se dibujan.
    let foco_efecto: Option<Vec<usize>> = match presentacion.momento {
        Momento::Efecto { desde, hasta, .. } => Some(
            v.efectos
                .get(desde..hasta)
                .unwrap_or_default()
                .iter()
                .flat_map(|e| {
                    let (sufre, causa) = e.protagonistas();
                    std::iter::once(sufre).chain(causa)
                })
                .collect(),
        ),
        _ => None,
    };
    let anuncio = presentacion.foco && foco_efecto.is_none();
    let foco_encuadre: Option<&[usize]> = foco_efecto.as_deref().or_else(|| {
        v.encuadre
            .as_ref()
            .filter(|e| anuncio && !e.foco.is_empty())
            .map(|e| e.foco.as_slice())
    });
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
            "{} · {} · {} · ronda {} · {} · z≤{} {}",
            if v.recuperacion {
                "RECUPERAR"
            } else if v.rescate {
                "RESCATE"
            } else {
                "ATAQUE"
            },
            etiqueta_escenario(v.tipo),
            if v.franja == "anochecer" {
                format!("al {}", v.franja)
            } else {
                format!("de {}", v.franja)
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
    let orilla = crate::agua::distancias_a_orilla(v);
    // Composición de fondo a frente; Z solo desempata dentro de una fila física.
    for y in 0..v.alto {
        for z in 0..=corte.min(v.altura.saturating_sub(1)) {
            for x in ox..ox + ancho {
                let fila = 2 + i32::from(y) - oy - i32::from(z);
                let sx = izquierda + (x - ox) * 2;
                let t = match v.celdas[usize::from((z * v.alto + y) * v.ancho + x)] {
                    TerrenoEncuentro::PuertaAbierta if por_abrir.contains(&(x, y, z)) => {
                        TerrenoEncuentro::PuertaCerrada
                    }
                    t => t,
                };
                let color = if z % 2 == 0 { Color::Cyan } else { Color::Blue };
                // Adornos y puertas: su carácter del catálogo sobre el piso,
                // en el orden de atrás hacia adelante, así lo de adelante los
                // tapa (contrato 15, 4.15).
                let adorno = match t {
                    TerrenoEncuentro::PuertaAbierta | TerrenoEncuentro::PuertaCerrada => Some(
                        clave_puerta(v, x, y, z, t == TerrenoEncuentro::PuertaAbierta),
                    ),
                    _ => v.adornos.get(&(x, y, z)).map(|c| {
                        if *c == "fogata" && presentacion.paso % 2 == 1 {
                            "fogataTitila".to_owned()
                        } else {
                            (*c).to_owned()
                        }
                    }),
                };
                // El bloqueo de un adorno (un obstáculo encima o debajo) no se
                // dibuja como bloque sólido: lo muestra el dibujo del adorno.
                // El adorno va en la casilla de arriba (sobre el obstáculo
                // bajo) o en la de abajo (tronco sembrado con el adorno encima).
                if t == TerrenoEncuentro::Obstaculo
                    && ((z > 0 && v.adornos.contains_key(&(x, y, z - 1)))
                        || v.adornos.contains_key(&(x, y, z)))
                {
                    continue;
                }
                if let Some(clave) = adorno {
                    // La fila de abajo cae en la fila de la casilla; cada una
                    // hacia arriba es un nivel más y no pasa el corte.
                    let dibujo = dibujo_adorno(&clave);
                    let gris = apagada(x, y);
                    for (k, filas_glifos) in dibujo.filas.iter().enumerate() {
                        let f = fila - k as i32;
                        // En el techo del mapa no hay corte: el dibujo sigue.
                        if z as usize + k > usize::from(corte) && corte < v.altura.saturating_sub(1)
                        {
                            break;
                        }
                        if f < 2 || f >= i32::from(2 + alto) {
                            continue;
                        }
                        for (dx, glifo) in filas_glifos.iter().enumerate() {
                            let Some(g) = glifo else { continue };
                            let cx = i32::from(sx) + dx as i32 - dibujo.ancla as i32;
                            if cx < 0 {
                                continue;
                            }
                            let celda = (cx as u16, f as u16);
                            desconocidos.remove(&celda);
                            propietarios.insert(celda, (false, None));
                            if let Some(c) = frame.buffer_mut().cell_mut(celda) {
                                c.set_symbol(&g.caracter).set_fg(if gris {
                                    Color::Rgb(70, 70, 70)
                                } else {
                                    color_adorno(&g.color)
                                });
                                if let Some(fondo) = g.fondo.as_deref().filter(|_| !gris) {
                                    c.set_bg(color_adorno(fondo));
                                }
                            }
                        }
                    }
                    continue;
                }
                // Bajo agua honda (tres o más) el fondo no se ve.
                if solido(t) && crate::agua::agua_encima(v, x, y, z, corte) >= 3 {
                    continue;
                }
                if let TerrenoEncuentro::Agua(_) = t {
                    // El fondo ya se dibujó como cualquier piso. El agua pone
                    // sus caracteres en la fila de su superficie, la misma
                    // para cualquier profundidad. La honda no deja ver su
                    // propio fondo: negro donde iría. Lo de detrás se ve.
                    let Some(s) =
                        crate::agua::superficie(v, r, &orilla, (x, y, z), corte, presentacion.paso)
                    else {
                        continue;
                    };
                    let honda = s.profundidad >= 3;
                    let superficie = fila - i32::from(s.profundidad - 1);
                    let filas = if honda {
                        vec![fila, superficie]
                    } else {
                        vec![superficie]
                    };
                    let frente = if apagada(x, y) {
                        Color::Rgb(60, 60, 60)
                    } else if s.real <= 1 {
                        Color::Cyan
                    } else if s.agua == Agua::Estancada {
                        Color::Rgb(110, 140, 90)
                    } else {
                        s.color.unwrap_or(Color::Blue)
                    };
                    for fila in filas {
                        if fila < 2 || fila >= i32::from(2 + alto) {
                            continue;
                        }
                        for dx in 0..2 {
                            let celda = (sx + dx, fila as u16);
                            desconocidos.remove(&celda);
                            propietarios.insert(celda, (false, None));
                            if let Some(c) = frame.buffer_mut().cell_mut(celda) {
                                if fila == superficie {
                                    c.set_symbol(&s.glifos[usize::from(dx)]).set_fg(frente);
                                } else {
                                    c.set_symbol(" ").set_bg(Color::Reset);
                                }
                            }
                        }
                    }
                    continue;
                }
                let (glifo, mut fondo) = match t {
                    TerrenoEncuentro::Aire
                    | TerrenoEncuentro::Vacio
                    | TerrenoEncuentro::Agua(_) => {
                        continue;
                    }
                    TerrenoEncuentro::Desconocido => (" ", Color::Reset),
                    TerrenoEncuentro::Suelo
                    | TerrenoEncuentro::Muro
                    | TerrenoEncuentro::Obstaculo => apariencia_solido(v, x, y, z, corte),
                    TerrenoEncuentro::PuertaAbierta => ("/", Color::Reset),
                    TerrenoEncuentro::PuertaCerrada => ("+", Color::DarkGray),
                    TerrenoEncuentro::Indefinido => (";", Color::Reset),
                };
                let piso = t == TerrenoEncuentro::Suelo && glifo == ".";
                // La sombra oscurece el piso y lo trama. Lo que cae encima
                // (sangre, agua, fichas) reemplaza la trama y deja solo el
                // fondo oscurecido.
                let sombra = piso && suelo_en_sombra(v, x, y, z);
                let mut color = color;
                if piso {
                    fondo = color_piso(z, (x + y) % 2 == 1);
                    if sombra {
                        fondo = oscurecer(fondo);
                        color = Color::Rgb(0, 0, 0);
                    }
                }
                let trama = if r.ascii { ":" } else { "░" };
                let superior = solido(t) && z < corte && matches!(glifo, "." | "+");
                // En el corte se ve una sección plana; las caras inferiores dan volumen.
                let seccion = solido(t) && z == corte.min(v.altura.saturating_sub(1));
                // El borde de lo conocido se ve en corte, como el borde del mapa.
                let frente_vacio = y + 1 == v.alto
                    || matches!(
                        v.celdas
                            .get(usize::from((z * v.alto + y + 1) * v.ancho + x)),
                        Some(
                            TerrenoEncuentro::Aire
                                | TerrenoEncuentro::Vacio
                                | TerrenoEncuentro::Agua(_)
                                | TerrenoEncuentro::Desconocido
                        )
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
                        if sombra {
                            [trama, trama]
                        } else if piso {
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
                        // Lo que queda a la vista es lo último que se dibuja:
                        // lo conocido de adelante tapa lo desconocido de atrás
                        // (la roca debajo de un palacio, por ejemplo). Lo
                        // desconocido no borra terreno ya visto detrás: no se
                        // sabe qué hay ahí. Sí oculta fichas, que delatarían.
                        if t == TerrenoEncuentro::Desconocido
                            && propietarios.get(&(sx + dx, sy)) == Some(&(false, None))
                        {
                            continue;
                        }
                        if t == TerrenoEncuentro::Desconocido {
                            desconocidos.insert((sx + dx, sy));
                        } else {
                            desconocidos.remove(&(sx + dx, sy));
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
                if salto_activo.is_some_and(|(id, ..)| id == f.id)
                    || f.salio
                    || f.transportado
                    || (z == f.z && nadando(f))
                    || f.y != y
                    || f.x < ox
                    || f.x >= ox + ancho
                {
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
                    // Las piernas: dos trazos de alto completo.
                    if r.ascii { '^' } else { 'Λ' }
                } else if f.rescatado {
                    '@'
                } else {
                    letra_de(f)
                };
                let (color, color_lado) = if (f.postura == PosturaFicha::Huye
                    || f.postura == PosturaFicha::Derribado
                    || f.dormido)
                    && f.golpes < 2
                {
                    (Color::Gray, Color::Gray)
                } else if f.golpes > 0 {
                    (Color::LightRed, Color::LightRed)
                } else if let Some((letra, resto)) = colores_propios(f) {
                    // Las piernas van en el principal, como lo de al lado.
                    (if torso { letra } else { resto }, resto)
                } else if f.aliado {
                    (Color::Cyan, Color::Cyan)
                } else {
                    (Color::Yellow, Color::Yellow)
                };
                // Los personajes van en negrita para que no se vean
                // transparentes; los que quedan fuera del foco, apagados.
                let (color, color_lado, modificador) = match (foco_encuadre, foco_episodio) {
                    (Some(foco), _) if !foco.contains(&f.id) => {
                        (Color::DarkGray, Color::DarkGray, Modifier::empty())
                    }
                    (None, Some(foco)) if !foco.contains(&f.id) => {
                        (Color::DarkGray, Color::DarkGray, Modifier::empty())
                    }
                    _ => (color, color_lado, Modifier::BOLD),
                };
                let negrita = Style::default().add_modifier(modificador);
                let (columna_letra, columna_lado) = columnas(f);
                propietarios.insert(
                    (izquierda + (f.x - ox) * 2 + columna_letra, fila as u16),
                    (false, Some(f.id)),
                );
                frame.buffer_mut()[(izquierda + (f.x - ox) * 2 + columna_letra, fila as u16)]
                    .set_char(glifo)
                    .set_fg(color)
                    .set_style(Style::default().add_modifier(modificador));
                if torso && let Some(acierto) = f.impacto {
                    let sx = izquierda + (f.x - ox) * 2 + columna_lado;
                    frame.buffer_mut()[(sx, fila as u16)]
                        .set_symbol(if acierto { "*" } else { "-" })
                        .set_fg(color_lado)
                        .set_style(negrita);
                    propietarios.insert((sx, fila as u16), (false, Some(f.id)));
                } else if torso && f.postura == PosturaFicha::Derribado && f.golpes < 2 {
                    // Derribado en el piso (contrato 17).
                    let sx = izquierda + (f.x - ox) * 2 + columna_lado;
                    frame.buffer_mut()[(sx, fila as u16)]
                        .set_symbol("v")
                        .set_fg(Color::Gray);
                    propietarios.insert((sx, fila as u16), (false, Some(f.id)));
                } else if torso && f.postura == PosturaFicha::Busca && f.golpes < 2 {
                    // Busca a los rivales que todavía no ubicó.
                    let sx = izquierda + (f.x - ox) * 2 + columna_lado;
                    frame.buffer_mut()[(sx, fila as u16)]
                        .set_symbol("?")
                        .set_fg(Color::LightYellow)
                        .set_style(Style::default().add_modifier(Modifier::BOLD));
                    propietarios.insert((sx, fila as u16), (false, Some(f.id)));
                } else if torso && f.dormido && f.golpes < 2 {
                    // Duerme en su cama (contrato 15, 4.17).
                    let sx = izquierda + (f.x - ox) * 2 + columna_lado;
                    frame.buffer_mut()[(sx, fila as u16)]
                        .set_symbol(if (presentacion.paso / 4) % 2 == 0 {
                            "Z"
                        } else {
                            "z"
                        })
                        .set_fg(Color::Gray);
                    propietarios.insert((sx, fila as u16), (false, Some(f.id)));
                } else if torso && let Some(m) = f.mira.filter(|_| f.golpes < 2) {
                    // Hacia dónde mira quien vigila sin cono (4.17).
                    let sx = izquierda + (f.x - ox) * 2 + columna_lado;
                    frame.buffer_mut()[(sx, fila as u16)]
                        .set_symbol(flecha(m, r.ascii))
                        .set_fg(Color::Yellow);
                    propietarios.insert((sx, fila as u16), (false, Some(f.id)));
                } else if torso && f.distraido && f.golpes < 2 {
                    // Un guardia distraído: mira a otro lado o se apartó.
                    let sx = izquierda + (f.x - ox) * 2 + columna_lado;
                    frame.buffer_mut()[(sx, fila as u16)]
                        .set_symbol("~")
                        .set_fg(Color::LightCyan);
                    propietarios.insert((sx, fila as u16), (false, Some(f.id)));
                } else if let Some(pieza) = pieza_al_lado(f, torso, r.ascii) {
                    // Sin acción que mostrar, lo peligroso que lleva: la
                    // lanza arriba y abajo, el escudo abajo.
                    let sx = izquierda + (f.x - ox) * 2 + columna_lado;
                    frame.buffer_mut()[(sx, fila as u16)]
                        .set_symbol(pieza)
                        .set_fg(color_lado)
                        .set_style(negrita);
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
    // Lo que va en la casilla vecina, si está libre; si no, no se ve.
    // Tranquila, el escudo del lado opuesto a la lanza, como brazos a los
    // costados. Lista para pelear, el arma más allá del escudo, hacia el
    // rival. En alerta el escudo va abajo y no hay nada en la vecina.
    let tope = izquierda + ancho * 2;
    for f in v.fichas.iter().filter(|f| {
        f.golpes < 2
            && f.escudo.is_some()
            && f.guardia != GuardiaFicha::Alerta
            && f.postura != PosturaFicha::Derribado
    }) {
        if f.x < ox || f.x >= ox + ancho || f.z + 1 > corte {
            continue;
        }
        let fila = 2 + i32::from(f.y) - oy - i32::from(f.z + 1);
        if fila < 2 || fila >= i32::from(2 + alto) {
            continue;
        }
        let (sx, fila) = (izquierda + (f.x - ox) * 2 + columnas(f).0, fila as u16);
        if propietarios.get(&(sx, fila)) != Some(&(false, Some(f.id))) {
            continue;
        }
        // Del color y la negrita de la letra; con colores propios, el
        // principal.
        let (color, modificador) = {
            let letra = &frame.buffer_mut()[(sx, fila)];
            (letra.fg, letra.modifier)
        };
        let color = match colores_propios(f) {
            Some((letra, resto)) if color == letra => resto,
            _ => color,
        };
        let libre = |p: &std::collections::BTreeMap<(u16, u16), (bool, Option<usize>)>, x: i32| {
            x >= i32::from(izquierda)
                && x < i32::from(tope)
                && !matches!(p.get(&(x as u16, fila)), Some((_, Some(_))))
        };
        let izquierda_rival = a_la_izquierda(f);
        let (arma, x) = if f.guardia == GuardiaFicha::Pelea {
            let Some(arma) = arma_lista(f, r.ascii) else {
                continue;
            };
            (
                arma,
                if izquierda_rival {
                    i32::from(sx) - 2
                } else {
                    i32::from(sx) + 2
                },
            )
        } else {
            let Some(e) = f.escudo else { continue };
            (
                glifo_escudo(e, r.ascii),
                if izquierda_rival {
                    i32::from(sx) + 1
                } else {
                    i32::from(sx) - 1
                },
            )
        };
        if libre(&propietarios, x) {
            frame.buffer_mut()[(x as u16, fila)]
                .set_symbol(arma)
                .set_fg(color)
                .set_style(Style::default().add_modifier(modificador));
            propietarios.insert((x as u16, fila), (false, Some(f.id)));
        }
    }
    for f in &v.fichas {
        if salto_activo.is_some_and(|(id, ..)| id == f.id)
            || f.salio
            || f.transportado
            || f.z > corte
            || f.x < ox
            || f.x >= ox + ancho
        {
            continue;
        }
        let z = (f.z + u16::from(f.golpes < 2)).min(corte);
        let fila = 2 + i32::from(f.y) - oy - i32::from(z);
        if fila < 2 || fila >= i32::from(2 + alto) {
            continue;
        }
        let punto = (izquierda + (f.x - ox) * 2 + columnas(f).0, fila as u16);
        if propietarios.get(&punto) == Some(&(false, None)) && !desconocidos.contains(&punto) {
            let letra = if f.golpes >= 3 {
                '%'
            } else if f.golpes == 2 {
                'x'
            } else {
                letra_de(f)
            };
            frame.buffer_mut()[punto]
                .set_char(letra)
                .set_fg(Color::Rgb(0, 0, 0))
                .set_bg(match colores_propios(f) {
                    Some((letra, _)) => letra,
                    None if f.aliado => Color::Cyan,
                    None => Color::Yellow,
                });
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
    // Sangre en el piso, junto a la casilla: no tapa a nadie.
    let en_piso = |x: u16, y: u16, z: u16| -> Option<(u16, u16)> {
        if z > corte || x < ox || x >= ox + ancho {
            return None;
        }
        let fila = 2 + i32::from(y) - oy - i32::from(z);
        (fila >= 2 && fila < i32::from(2 + alto))
            .then(|| (izquierda + (x - ox) * 2 + 1, fila as u16))
            .filter(|p| !desconocidos.contains(p))
    };
    if let Some((id, desde, hasta, avance)) = salto_activo
        && let Some(f) = v.fichas.iter().find(|f| f.id == id)
    {
        if let (Some((sx0, sy0)), Some((sx1, sy1))) = (
            en_pantalla(desde.0, desde.1, desde.2),
            en_pantalla(hasta.0, hasta.1, hasta.2),
        ) {
            let (x, y) = punto_salto((sx0, sy0), (sx1, sy1), avance);
            if !desconocidos.contains(&(x, y))
                && let Some(c) = frame.buffer_mut().cell_mut((x, y))
            {
                c.set_char(letra_de(f))
                    .set_fg(match colores_propios(f) {
                        Some((letra, _)) => letra,
                        None if f.aliado => Color::Cyan,
                        None => Color::Yellow,
                    })
                    .set_style(Style::default().add_modifier(Modifier::BOLD));
                propietarios.insert((x, y), (false, Some(id)));
            }
        }
    }
    // Qué efectos ya pasaron, cuál está en foco y en qué fotograma: el
    // golpe, lo que vuela y lo que queda.
    let (pasados, en_curso) = match presentacion.momento {
        Momento::Encuadre => (0, None),
        Momento::Efecto {
            desde,
            hasta,
            avance,
        } => (
            desde,
            Some((desde..hasta, ((avance.max(0.0) * 3.0) as u8).min(2))),
        ),
        Momento::Resto => (v.efectos.len(), None),
    };
    let mut manchas: Vec<((u16, u16, u16), bool)> =
        v.manchas.iter().map(|m| (m.en, m.grande)).collect();
    let caidos = v.efectos.iter().enumerate().filter(|(k, _)| {
        *k < pasados
            || en_curso
                .as_ref()
                .is_some_and(|(r, f)| r.contains(k) && *f == 2)
    });
    for (_, e) in caidos {
        if let ClaseEfecto::Herida {
            en,
            sangre,
            gravedad,
            ..
        } = e.clase
        {
            manchas.push((sangre, false));
            if gravedad != GravedadHerida::Herida {
                manchas.push((en, gravedad == GravedadHerida::Muerte));
            }
        }
    }
    for (en, grande) in manchas {
        if let Some(p) = en_piso(en.0, en.1, en.2)
            && !matches!(propietarios.get(&p), Some((_, Some(_))))
        {
            let celda = &mut frame.buffer_mut()[p];
            if grande {
                celda.set_char(';').set_fg(Color::Rgb(170, 0, 0));
                celda.set_bg(Color::Rgb(50, 0, 0));
            } else if celda.symbol() != ";" {
                celda.set_char(',').set_fg(Color::Rgb(150, 0, 0));
            }
        }
    }
    // Cuánto va de la animación en foco, para la chispa del choque.
    let avance = match presentacion.momento {
        Momento::Efecto { avance, .. } => avance,
        _ => 0.0,
    };
    let mut carteles: Vec<((u16, u16), &str, Color)> = vec![];
    for (indice, fotograma) in en_curso
        .into_iter()
        .flat_map(|(r, fotograma)| r.map(move |k| (k, fotograma)))
    {
        let Some(e) = v.efectos.get(indice) else {
            continue;
        };
        // Quien lo causó, resaltado en blanco.
        if let (_, Some(causa)) = e.protagonistas()
            && let Some(f) = v.fichas.iter().find(|f| f.id == causa)
            && let Some(p) = en_pantalla(f.x, f.y, f.z)
            && let Some(c) = frame.buffer_mut().cell_mut(p)
        {
            c.set_style(
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::White)
                    .add_modifier(Modifier::BOLD),
            );
        }
        match e.clase {
            // La chispa del choque (diseño de la carga, 4.13): el carácter y
            // el fondo de cada casilla cambian por la paleta, cada una desde
            // un color distinto, y al terminar la animación se apaga.
            ClaseEfecto::Choque { ref fichas } if avance < 1.0 => {
                let brillo = brillo_chispa(avance);
                for (k, &(_, en)) in fichas.iter().enumerate() {
                    let color = color_de_chispa(k, fichas.len());
                    let Some((sx, sy)) = en_pantalla(en.0, en.1, en.2) else {
                        continue;
                    };
                    // La casilla entera: el carácter y su mitad derecha.
                    let (fondo, letra) = color_chispa(color, brillo);
                    for x in [sx.saturating_sub(1), sx] {
                        if let Some(c) = frame.buffer_mut().cell_mut((x, sy)) {
                            c.set_style(
                                Style::default()
                                    .fg(letra)
                                    .bg(fondo)
                                    .add_modifier(Modifier::BOLD),
                            );
                        }
                    }
                    // Chispitas que saltan a las casillas de alrededor, cada
                    // casilla hacia otros lados.
                    let Some(glifo) = chispita(avance, r.ascii) else {
                        continue;
                    };
                    for d in 0..3 {
                        let (dx, dy) = RUMBOS_CHISPA[(k * 3 + d * 3) % RUMBOS_CHISPA.len()];
                        let (Some(x), Some(y)) =
                            (en.0.checked_add_signed(dx), en.1.checked_add_signed(dy))
                        else {
                            continue;
                        };
                        let Some(p) = en_pantalla(x, y, en.2) else {
                            continue;
                        };
                        if matches!(propietarios.get(&p), Some((_, Some(_)))) {
                            continue;
                        }
                        if let Some(c) = frame.buffer_mut().cell_mut(p) {
                            c.set_symbol(glifo).set_style(
                                Style::default()
                                    .fg(color_chispa(color, 1.0 - avance).1)
                                    .add_modifier(Modifier::BOLD),
                            );
                        }
                    }
                }
            }
            ClaseEfecto::Choque { .. } => {}
            // El vuelo, de una punta a la otra de la línea.
            ClaseEfecto::Tiro {
                desde, hasta, arma, ..
            } if avance < 1.0 => {
                let (dx, dy) = (
                    i32::from(hasta.0) - i32::from(desde.0),
                    i32::from(hasta.1) - i32::from(desde.1),
                );
                let t = f64::from(avance.clamp(0.0, 1.0));
                let x = (f64::from(desde.0) + f64::from(dx) * t).round() as u16;
                let y = (f64::from(desde.1) + f64::from(dy) * t).round() as u16;
                let z = if t < 0.5 { desde.2 } else { hasta.2 };
                let hacia = (dx.signum() as i8, dy.signum() as i8);
                if let Some(p) = en_pantalla(x, y, z)
                    && !matches!(propietarios.get(&p), Some((_, Some(_))))
                    && let Some(c) = frame.buffer_mut().cell_mut(p)
                {
                    c.set_symbol(glifo_vuelo(arma, hacia, r.ascii)).set_style(
                        Style::default()
                            .fg(Color::White)
                            .add_modifier(Modifier::BOLD),
                    );
                }
            }
            ClaseEfecto::Tiro { .. } => {}
            ClaseEfecto::Herida { en, sangre, .. } => match fotograma {
                0 => {
                    if let Some((sx, sy)) = en_pantalla(en.0, en.1, en.2) {
                        if let Some(c) = frame.buffer_mut().cell_mut((sx, sy)) {
                            c.set_bg(Color::Red);
                        }
                        if let Some(c) = frame.buffer_mut().cell_mut((sx + 1, sy)) {
                            c.set_symbol("*").set_style(
                                Style::default()
                                    .fg(Color::White)
                                    .add_modifier(Modifier::BOLD),
                            );
                        }
                    }
                }
                1 => {
                    let vuelo = if sangre == en {
                        en_pantalla(en.0, en.1, en.2)
                            .map(|(sx, sy)| (sx + 1, sy.saturating_sub(1).max(2)))
                    } else {
                        en_pantalla(sangre.0, sangre.1, sangre.2).map(|(sx, sy)| {
                            let ocupada = matches!(propietarios.get(&(sx, sy)), Some((_, Some(_))));
                            (if ocupada { sx + 1 } else { sx }, sy)
                        })
                    };
                    if let Some(c) = vuelo.and_then(|p| frame.buffer_mut().cell_mut(p)) {
                        c.set_symbol("'").set_style(
                            Style::default()
                                .fg(Color::LightRed)
                                .add_modifier(Modifier::BOLD),
                        );
                    }
                }
                _ => {}
            },
            // La ficha animada ya se dibujó en su posición interpolada antes
            // de los efectos, para que no aparezca de golpe en el destino.
            ClaseEfecto::Salto { .. } => {}
            // Quien trepa se ve en su casilla de la pared; no hay más dibujo.
            ClaseEfecto::Trepa { .. } => {}
            ClaseEfecto::Nado { desde, hasta, .. } => {
                let punto = if fotograma == 0 { desde } else { hasta };
                if let Some((sx, sy)) = en_pantalla(punto.0, punto.1, punto.2)
                    && !matches!(propietarios.get(&(sx, sy)), Some((_, Some(_))))
                    && let Some(c) = frame.buffer_mut().cell_mut((sx, sy))
                {
                    c.set_symbol(if r.ascii { "~" } else { "≈" }).set_style(
                        Style::default()
                            .fg(Color::LightCyan)
                            .add_modifier(Modifier::BOLD),
                    );
                }
            }
            ClaseEfecto::Empuje { desde, hasta, .. } => {
                if let Some((sx, sy)) = en_pantalla(desde.0, desde.1, desde.2) {
                    let paso = (
                        i32::from(hasta.0) - i32::from(desde.0),
                        i32::from(hasta.1) - i32::from(desde.1),
                    );
                    let marca = match fotograma {
                        0 => Some(((sx, sy), punta(paso, r.ascii), Color::White)),
                        1 => Some(((sx + 1, sy), if r.ascii { "." } else { "·" }, Color::Gray)),
                        _ => None,
                    };
                    if let Some((punto, glifo, color)) = marca
                        && !matches!(propietarios.get(&punto), Some((_, Some(_))))
                        && let Some(c) = frame.buffer_mut().cell_mut(punto)
                    {
                        c.set_symbol(glifo)
                            .set_style(Style::default().fg(color).add_modifier(Modifier::BOLD));
                    }
                }
            }
            ClaseEfecto::Levanta { en, .. } => {
                if let Some((sx, sy)) = en_pantalla(en.0, en.1, en.2) {
                    if let Some(c) = frame.buffer_mut().cell_mut((sx + 1, sy)) {
                        c.set_symbol("+").set_style(
                            Style::default()
                                .fg(Color::LightGreen)
                                .add_modifier(Modifier::BOLD),
                        );
                    }
                    carteles.push(((sx, sy), "¡Arriba!", Color::LightGreen));
                }
            }
            ClaseEfecto::Libera { en, .. } => {
                if let Some((sx, sy)) = en_pantalla(en.0, en.1, en.2) {
                    // Las ataduras, el corte y los pedazos que caen.
                    let (glifo, color) = match fotograma {
                        0 => ("#", Color::Yellow),
                        1 => ("/", Color::White),
                        _ => ("'", Color::DarkGray),
                    };
                    if let Some(c) = frame.buffer_mut().cell_mut((sx + 1, sy)) {
                        c.set_symbol(glifo)
                            .set_style(Style::default().fg(color).add_modifier(Modifier::BOLD));
                    }
                    carteles.push(((sx, sy), "¡Libre!", Color::LightGreen));
                }
            }
            ClaseEfecto::Oye { en, .. } => {
                if let Some((sx, sy)) = en_pantalla(en.0, en.1, en.2) {
                    if let Some(c) = frame.buffer_mut().cell_mut((sx + 1, sy)) {
                        c.set_symbol("?").set_style(
                            Style::default()
                                .fg(Color::LightYellow)
                                .add_modifier(Modifier::BOLD),
                        );
                    }
                    if fotograma > 0 {
                        carteles.push(((sx, sy), "¿?", Color::LightYellow));
                    }
                }
            }
            ClaseEfecto::Alarma { en, .. } => {
                if let Some((sx, sy)) = en_pantalla(en.0, en.1, en.2) {
                    if let Some(c) = frame.buffer_mut().cell_mut((sx + 1, sy)) {
                        c.set_symbol("!").set_style(
                            Style::default()
                                .fg(if fotograma == 1 {
                                    Color::White
                                } else {
                                    Color::LightRed
                                })
                                .add_modifier(Modifier::BOLD),
                        );
                    }
                    carteles.push(((sx, sy), "¡Alarma!", Color::LightRed));
                }
            }
            ClaseEfecto::Grito { en, .. } => {
                if let Some((sx, sy)) = en_pantalla(en.0, en.1, en.2) {
                    carteles.push(((sx, sy), "¡Intrusos!", Color::LightRed));
                }
            }
            ClaseEfecto::Sigilo { en, .. } => {
                if let Some((sx, sy)) = en_pantalla(en.0, en.1, en.2) {
                    carteles.push(((sx, sy), "Shh…", Color::Gray));
                }
            }
            ClaseEfecto::Pisada { en, oida, .. } => {
                if let Some((sx, sy)) = en_pantalla(en.0, en.1, en.2) {
                    if oida {
                        if let Some(c) = frame.buffer_mut().cell_mut((sx + 1, sy)) {
                            c.set_symbol("!").set_style(
                                Style::default()
                                    .fg(Color::LightRed)
                                    .add_modifier(Modifier::BOLD),
                            );
                        }
                        carteles.push(((sx, sy), "¡Lo oyó!", Color::LightRed));
                    } else {
                        carteles.push(((sx, sy), "Nada", Color::Gray));
                    }
                }
            }
            // En la primera versión, solo el cartel; la marca del golpe ya
            // está en la ficha (contrato 18, §7).
            ClaseEfecto::Escudo { en, roto, .. } => {
                if let Some((sx, sy)) = en_pantalla(en.0, en.1, en.2) {
                    if roto {
                        carteles.push(((sx, sy), "¡Se rompe!", Color::LightYellow));
                    } else {
                        carteles.push(((sx, sy), "¡Bloquea!", Color::White));
                    }
                }
            }
            ClaseEfecto::Salvado { en, .. } => {
                if let Some((sx, sy)) = en_pantalla(en.0, en.1, en.2) {
                    carteles.push(((sx, sy), "¡Salvado!", Color::LightCyan));
                }
            }
            ClaseEfecto::IntentoPuerta { en, .. } => {
                if let Some((sx, sy)) = en_pantalla(en.0, en.1, en.2) {
                    carteles.push(((sx, sy), "…", Color::Gray));
                }
            }
            ClaseEfecto::PuertaCede {
                en,
                accion,
                abierta,
                ..
            } => {
                if let Some((sx, sy)) = en_pantalla(en.0, en.1, en.2) {
                    let (texto, color) = match (accion, abierta) {
                        (AccionPuerta::Ganzua, true) => ("¡Clic!", Color::LightGreen),
                        (AccionPuerta::Ganzua, false) => ("No cede", Color::Gray),
                        (AccionPuerta::Golpe, true) => ("¡Crac!", Color::LightYellow),
                        (AccionPuerta::Golpe, false) => ("¡Pum!", Color::White),
                    };
                    carteles.push(((sx, sy), texto, color));
                }
            }
        }
    }
    for ((sx, sy), texto, color) in carteles {
        let largo = texto.chars().count() as u16 + 2;
        let x0 = sx
            .saturating_sub(largo / 2)
            .min(a.width.saturating_sub(largo + 1))
            .max(1);
        let fila = if sy > 2 { sy - 1 } else { sy + 1 };
        frame.render_widget(
            Paragraph::new(format!(" {texto} ")).style(
                Style::default()
                    .fg(Color::Black)
                    .bg(color)
                    .add_modifier(Modifier::BOLD),
            ),
            Rect::new(x0, fila, largo.min(a.width.saturating_sub(x0)), 1),
        );
    }
    if let Some(e) = v
        .encuadre
        .as_ref()
        .filter(|_| anuncio && foco_encuadre.is_some())
    {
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
                        ClaseIndicacion::Contracarga => Color::LightYellow,
                        ClaseIndicacion::Rescate => Color::LightGreen,
                        ClaseIndicacion::Linea => Color::LightCyan,
                    };
                    // Una flecha en cada casilla de la ruta, hacia donde va.
                    // Las casillas repetidas (esperar un pulso en el camino
                    // de la carrera) no tienen dirección: se saltean.
                    let mut ruta = ruta.clone();
                    ruta.dedup();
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
                            (
                                if ocupada((sx, sy)) { sx + 1 } else { sx },
                                punta(paso, r.ascii),
                            )
                        } else {
                            (sx + 1, punta(paso, r.ascii))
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
    // Lo que vigilan los guardias mientras el grupo se infiltra: un tinte en
    // el piso, debajo de lo que haya.
    for &(x, y, z) in &v.vigiladas {
        if z > corte || x < ox || x >= ox + ancho {
            continue;
        }
        let fila = 2 + i32::from(y) - oy - i32::from(z);
        if fila < 2 || fila >= i32::from(2 + alto) {
            continue;
        }
        for dx in 0..2 {
            let punto = (izquierda + (x - ox) * 2 + dx, fila as u16);
            if desconocidos.contains(&punto) {
                continue;
            }
            if let Some(c) = frame.buffer_mut().cell_mut(punto) {
                c.set_bg(Color::Rgb(60, 50, 0));
            }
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
    // Lo que pasa, debajo de quienes lo protagonizan: en el foco de un efecto,
    // su frase; en el anuncio, las del encuadre. Sin fondo y en el color de
    // cada bando, para leerlo con calma sin competir con los rótulos.
    let explicacion: Option<(Vec<&FraseVisible>, Vec<usize>)> = match presentacion.momento {
        Momento::Efecto { desde, hasta, .. } => {
            let efectos = v.efectos.get(desde..hasta).unwrap_or_default();
            Some((
                efectos.iter().map(|e| &e.frase).collect(),
                efectos
                    .iter()
                    .flat_map(|e| {
                        let (sufre, causa) = e.protagonistas();
                        std::iter::once(sufre).chain(causa)
                    })
                    .collect(),
            ))
        }
        _ if anuncio && !v.finalizado => v
            .encuadre
            .as_ref()
            .map(|e| (e.frases.iter().collect(), e.foco.clone())),
        _ => None,
    };
    if let Some((frases, ids)) = explicacion {
        let puntos: Vec<(u16, u16)> = v
            .fichas
            .iter()
            .filter(|f| ids.contains(&f.id))
            .filter_map(|f| en_pantalla(f.x, f.y, f.z))
            .collect();
        // Ni las fichas (con la columna de su marca) ni los rótulos y
        // carteles se tapan.
        let mut ocupadas: std::collections::BTreeSet<(u16, u16)> = propietarios
            .iter()
            .filter(|(_, (_, id))| id.is_some())
            .flat_map(|(&(x, y), _)| [(x, y), (x + 1, y)])
            .collect();
        let b = frame.buffer_mut();
        for y in b.area.top()..b.area.bottom() {
            for x in b.area.left()..b.area.right() {
                if matches!(
                    b[(x, y)].bg,
                    Color::LightCyan | Color::LightYellow | Color::LightGreen
                ) {
                    ocupadas.insert((x, y));
                }
            }
        }
        dibujar_explicacion(frame, &frases, &puntos, (2, pie), &ocupadas);
    }
    // Abajo queda solo el objetivo: lo que pasa se lee junto a la acción.
    let texto = v.texto.clone();
    frame.render_widget(
        Paragraph::new(match decision {
            None => texto,
            Some(d) => format!(
                "{}\n{}",
                d.texto,
                d.opciones
                    .iter()
                    .enumerate()
                    .map(|(i, o)| format!("{}) {o}", i + 1))
                    .collect::<Vec<_>>()
                    .join(" · ")
            ),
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
    } else if let Some(d) = decision {
        &format!(
            "Decisión: 1-{} elegir · Enter: {} · D detalles · Q salir",
            d.opciones.len(),
            d.opciones.get(d.por_defecto).map_or("", String::as_str)
        )
    } else {
        "Enter/Espacio pausa · +/- velocidad · S omitir · T peligro · D detalles · Q salir"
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
    use ratatui::{Terminal, backend::TestBackend};
    #[test]
    fn el_sirviente_se_ve_con_s_y_quien_pelea_con_e() {
        let grupo = fixture().fichas[0].clone();
        assert_eq!(letra_de(&grupo), 'A');
        let guardia = FichaEncuentro {
            aliado: false,
            ..grupo.clone()
        };
        assert_eq!(letra_de(&guardia), 'E');
        let caballero = FichaEncuentro {
            letra: 'C',
            ..guardia.clone()
        };
        assert_eq!(letra_de(&caballero), 'C');
        let sirviente = FichaEncuentro {
            presente: true,
            gente: false,
            dormido: false,
            mira: None,
            ..guardia
        };
        assert_eq!(letra_de(&sirviente), 's');
    }
    fn fixture() -> VistaEncuentro {
        VistaEncuentro {
            franja: "tarde",
            adornos: Default::default(),
            escaleras: vec![],
            recuperacion: false,
            objeto: None,
            rescate: false,
            tipo: TipoEscenario {
                terreno: Terreno::Descampado,
                asentamiento: Asentamiento::Ninguno,
            },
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
            }],
            texto: "El grupo entra en combate.".into(),
            detalle: vec![],
            ronda: 1,
            finalizado: false,
            decision: None,
            retirando: false,
            encuadre: None,
            foco_episodio: vec![],
            comportamientos: vec![],
            peligro: vec![],
            vigiladas: vec![],
            efectos: vec![],
            manchas: vec![],
            anunciado: false,
            ritmo: Default::default(),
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
            frases: vec![frase(Some(true), "Prueba carga.")],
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
        // Una duda solo se detiene a que se lea; decidir, más.
        v.encuadre = Some(encuadre(TipoEncuadre::Duda));
        let duda = pausa_encuadre(&v, INTERVALO_BASE);
        v.encuadre = Some(encuadre(TipoEncuadre::Comportamiento));
        assert!(Duration::ZERO < duda && duda < pausa_encuadre(&v, INTERVALO_BASE));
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
                        momento: Momento::Resto,
                        paso: 0,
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
    /// El cono de un guardia se pinta sobre el piso aunque detrás haya roca
    /// sin descubrir que cae en el mismo punto de la pantalla, como debajo
    /// de un palacio con subsuelo.
    #[test]
    fn el_cono_se_ve_sobre_piso_con_roca_desconocida_debajo() {
        let mut v = fixture();
        let capa = 9 * 9;
        v.celdas[..capa].fill(TerrenoEncuentro::Desconocido);
        v.celdas[capa..2 * capa].fill(TerrenoEncuentro::Suelo);
        v.celdas[2 * capa..].fill(TerrenoEncuentro::Aire);
        v.fichas[0].z = 2;
        v.vigiladas = vec![(4, 6, 2)];
        let tinte = Color::Rgb(60, 50, 0);
        let pantalla = pantalla_con(&v, Momento::Resto);
        assert!(
            pantalla
                .iter()
                .flatten()
                .any(|(_, _, fondo)| *fondo == tinte),
            "el cono no se pintó"
        );
    }
    /// Pantalla con la vista de prueba en un momento de la animación.
    fn pantalla_con(v: &VistaEncuentro, momento: Momento) -> Vec<Vec<(String, Color, Color)>> {
        let recursos = RecursosVisuales::cargar(
            &std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/terminal"),
        )
        .unwrap();
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 30)).unwrap();
        terminal
            .draw(|f| {
                dibujar_con(
                    f,
                    v,
                    &recursos,
                    false,
                    false,
                    CamaraEncuentro {
                        corte: 2,
                        manual: true,
                        centro: None,
                    },
                    PresentacionEncuentro {
                        foco: momento == Momento::Encuadre,
                        momento,
                        ..Default::default()
                    },
                )
            })
            .unwrap();
        let b = terminal.backend().buffer();
        (0..b.area.height)
            .map(|y| {
                (0..b.area.width)
                    .map(|x| {
                        let c = &b[(x, y)];
                        (c.symbol().to_owned(), c.fg, c.bg)
                    })
                    .collect()
            })
            .collect()
    }
    fn frase(aliado: Option<bool>, texto: &str) -> FraseVisible {
        FraseVisible {
            aliado,
            texto: texto.into(),
        }
    }
    /// Vista de prueba con un rival en (3,4) que hiere a la ficha de (4,4).
    fn herida() -> VistaEncuentro {
        use desert_tiger_app::GravedadHerida;
        let mut v = fixture();
        v.fichas.push(FichaEncuentro {
            id: 1,
            impacto: None,
            nombre: "Rival".into(),
            x: 3,
            aliado: false,
            golpes: 0,
            ..v.fichas[0].clone()
        });
        v.efectos = vec![EfectoVisible {
            clase: ClaseEfecto::Herida {
                herido: 0,
                atacante: Some(1),
                en: (4, 4, 1),
                sangre: (5, 4, 1),
                gravedad: GravedadHerida::Herida,
            },
            frase: frase(Some(false), "Rival hiere a Kazir."),
        }];
        v
    }
    type Pantalla = Vec<Vec<(String, Color, Color)>>;
    fn contar(p: &Pantalla, f: &dyn Fn(&(String, Color, Color)) -> bool) -> usize {
        p.iter().flatten().filter(|c| f(c)).count()
    }
    #[test]
    fn la_chispa_del_choque_cambia_de_color_y_se_apaga() {
        let mut v = herida();
        v.efectos = vec![EfectoVisible {
            clase: ClaseEfecto::Choque {
                fichas: vec![(0, (4, 4, 1)), (1, (3, 4, 1))],
            },
            frase: frase(None, "¡Chocan!"),
        }];
        let en = |avance| Momento::Efecto {
            desde: 0,
            hasta: 1,
            avance,
        };
        // Los colores de la paleta que hay de fondo, en el orden de la paleta.
        // El fondo de la casilla de la primera ficha (4,4).
        let fondo = |avance| {
            let p = pantalla_con(&v, en(avance));
            p.iter()
                .flatten()
                .filter_map(|c| match c.2 {
                    Color::Rgb(r, g, b) => Some(u32::from(r) + u32::from(g) + u32::from(b)),
                    _ => None,
                })
                .max()
                .unwrap_or(0)
        };
        // Se enciende de a poco, llega a su pico y se apaga.
        let (inicio, pico, final_) = (fondo(0.0), fondo(0.1), fondo(0.95));
        assert!(inicio < pico && final_ < pico, "{inicio} {pico} {final_}");
        assert!(pico > 600, "{pico}");
        // Saltan chispitas a las casillas de alrededor.
        let salto = pantalla_con(&v, en(0.2));
        assert!(contar(&salto, &|c| c.0 == "*") >= 3);
        // Va primero, apenas dejan de moverse, antes del anuncio.
        assert!(matches!(
            momento(&v, Duration::ZERO, INTERVALO_BASE),
            Momento::Efecto {
                desde: 0,
                hasta: 1,
                ..
            }
        ));
        // Terminada la animación, no queda nada de la paleta.
        let apagada = pantalla_con(&v, en(1.2));
        assert!(
            !apagada
                .iter()
                .flatten()
                .any(|c| CHISPA.contains(&c.2) || CHISPA_CALMA.contains(&c.2))
        );
        // Solo 2 o 3 llamativas; las demás, calmas.
        let llamativas = |n| {
            (0..n)
                .filter(|k| CHISPA.contains(&color_de_chispa(*k, n)))
                .count()
        };
        assert_eq!((llamativas(2), llamativas(5), llamativas(8)), (2, 2, 3));
    }

    #[test]
    fn la_herida_destella_la_sangre_vuela_y_queda_en_el_piso() {
        let mut v = herida();
        // Una herida detiene el tablero, aunque el encuadre sea un choque.
        assert!(pausa_encuadre(&v, INTERVALO_BASE) > Duration::ZERO);
        let en = |avance| Momento::Efecto {
            desde: 0,
            hasta: 1,
            avance,
        };
        let golpe = pantalla_con(&v, en(0.1));
        assert_eq!(contar(&golpe, &|c| c.2 == Color::Red), 1, "destello");
        // Quien hirió, resaltado en blanco.
        assert_eq!(contar(&golpe, &|c| c.0 == "E" && c.2 == Color::White), 1);
        assert_eq!(contar(&golpe, &|c| c.0 == ","), 0);
        let vuelo = pantalla_con(&v, en(0.5));
        assert_eq!(contar(&vuelo, &|c| c.0 == "'" && c.1 == Color::LightRed), 1);
        let piso = pantalla_con(&v, en(1.0));
        assert_eq!(
            contar(&piso, &|c| c.0 == "," && c.1 == Color::Rgb(150, 0, 0)),
            1
        );
        assert_eq!(contar(&piso, &|c| c.0 == "'"), 0);
        // Pasado el foco, la sangre queda y nadie sigue resaltado.
        let resto = pantalla_con(&v, Momento::Resto);
        assert_eq!(contar(&resto, &|c| c.0 == ","), 1);
        assert_eq!(contar(&resto, &|c| c.2 == Color::White), 0);
        // Al pulso siguiente la mancha viene en la vista y no detiene nada.
        v.efectos.clear();
        v.manchas = vec![desert_tiger_app::ManchaVisible {
            en: (5, 4, 1),
            grande: false,
        }];
        assert_eq!(pausa_encuadre(&v, INTERVALO_BASE), Duration::ZERO);
        assert_eq!(
            contar(&pantalla_con(&v, Momento::Resto), &|c| c.0 == ","),
            1
        );
    }
    #[test]
    fn el_nado_no_detiene_el_pulso() {
        let mut v = fixture();
        v.efectos = vec![EfectoVisible {
            clase: ClaseEfecto::Nado {
                nadador: 0,
                desde: (4, 4, 1),
                hasta: (5, 4, 3),
            },
            frase: frase(Some(true), "Prueba nada."),
        }];
        assert_eq!(pausa_encuadre(&v, INTERVALO_BASE), Duration::ZERO);
        assert_eq!(momento(&v, Duration::ZERO, INTERVALO_BASE), Momento::Resto);
    }
    #[test]
    fn primero_el_anuncio_y_despues_cada_efecto_en_su_foco() {
        use desert_tiger_app::{EncuadreEncuentro, ImportanciaEncuadre, RotuloVisible};
        let mut v = herida();
        let segundo = EfectoVisible {
            clase: ClaseEfecto::Empuje {
                empujado: 0,
                por: 1,
                desde: (4, 4, 1),
                hasta: (5, 4, 1),
            },
            frase: frase(Some(false), "Rival hace ceder a Kazir."),
        };
        v.efectos.push(segundo);
        v.encuadre = Some(EncuadreEncuentro {
            tipo: TipoEncuadre::Comportamiento,
            importancia: ImportanciaEncuadre::Alta,
            foco: vec![1],
            frases: vec![frase(Some(false), "Acometen.")],
            rotulos: vec![RotuloVisible {
                aliado: false,
                texto: "¡Acometen!".into(),
                x: 3,
                y: 4,
                z: 1,
            }],
            indicaciones: vec![],
        });
        let ms = Duration::from_millis;
        let i = INTERVALO_BASE;
        // Leer alarga un poco cada pausa.
        let (anunciar, herir) = (anuncio(&v), foco_efecto(&v.efectos[0]));
        assert!(anunciar > 1600 && herir > ANIMACION_EFECTO + 500);
        assert_eq!(momento(&v, ms(0), i), Momento::Encuadre);
        assert!(matches!(
            momento(&v, ms(anunciar + 100), i),
            Momento::Efecto { desde: 0, .. }
        ));
        assert!(matches!(
            momento(&v, ms(anunciar + herir + 100), i),
            Momento::Efecto { desde: 1, .. }
        ));
        assert_eq!(momento(&v, pausa_encuadre(&v, i), i), Momento::Resto);
        // En el choque de una carga: un instante quieto y los golpes juntos.
        let mut choque = v.clone();
        choque.ritmo = RitmoPulso::Choque;
        assert_eq!(momento(&choque, ms(anunciar + 100), i), Momento::Encuadre);
        assert!(matches!(
            momento(&choque, ms(anunciar + QUIETO_CHOQUE + 100), i),
            Momento::Efecto { desde: 0, hasta, .. } if hasta == choque.efectos.len()
        ));
        assert!(pausa_encuadre(&choque, i) < pausa_encuadre(&v, i));
        // Si ya se anunció en la vista anterior del pulso, se va directo a
        // los efectos.
        let mut siguiente = v.clone();
        siguiente.anunciado = true;
        assert!(matches!(
            momento(&siguiente, ms(0), i),
            Momento::Efecto { desde: 0, .. }
        ));
        // A doble velocidad todo dura la mitad.
        assert_eq!(pausa_encuadre(&v, i / 2) * 2, pausa_encuadre(&v, i));
        let texto = |p: &Pantalla| -> String { p.iter().flatten().map(|c| c.0.clone()).collect() };
        // El anuncio no lleva efectos encima.
        let anuncio = pantalla_con(&v, Momento::Encuadre);
        assert!(texto(&anuncio).contains("¡Acometen!"));
        // Lo que explica va junto a la acción, sin fondo y en el color del
        // bando; abajo queda solo el objetivo.
        assert!(texto(&anuncio).contains("Acometen. "));
        assert_eq!(
            contar(&anuncio, &|c| c.0 == "."
                && c.1 == Color::LightYellow
                && c.2 == Color::Reset),
            1
        );
        assert!(!texto(&pantalla_con(&v, Momento::Resto)).contains("Acometen. "));
        assert_eq!(contar(&anuncio, &|c| c.2 == Color::Red || c.0 == ","), 0);
        // El foco de la herida no lleva el rótulo del anuncio.
        let foco = pantalla_con(
            &v,
            Momento::Efecto {
                desde: 0,
                hasta: 1,
                avance: 0.1,
            },
        );
        assert!(!texto(&foco).contains("¡Acometen!"));
        assert!(texto(&foco).contains("Rival hiere a Kazir."));
        assert_eq!(contar(&foco, &|c| c.2 == Color::Red), 1);
        // En el foco del empuje, la sangre de la herida ya está en el piso.
        let empuje = pantalla_con(
            &v,
            Momento::Efecto {
                desde: 1,
                hasta: 2,
                avance: 0.1,
            },
        );
        assert_eq!(contar(&empuje, &|c| c.0 == ","), 1);
        assert_eq!(contar(&empuje, &|c| c.2 == Color::Red), 0);
    }
    #[test]
    fn el_salto_se_dibuja_en_arco() {
        let mut v = herida();
        v.efectos = vec![EfectoVisible {
            clase: ClaseEfecto::Salto {
                saltador: 0,
                desde: (4, 4, 1),
                hasta: (7, 4, 1),
                al_agua: false,
            },
            frase: frase(Some(true), "Kazir salta sobre el hueco."),
        }];
        // La posición se interpola, no salta entre solo tres casillas.
        assert_ne!(
            punto_salto((0, 10), (12, 10), 0.25),
            punto_salto((0, 10), (12, 10), 0.5)
        );
        // A mitad de la animación, el arco marca el medio levantado.
        let medio = pantalla_con(
            &v,
            Momento::Efecto {
                desde: 0,
                hasta: 1,
                avance: 0.5,
            },
        );
        assert_eq!(
            contar(&medio, &|c| c.0 == "A" && c.1 == Color::Cyan),
            1,
            "sin ficha animada en el arco de salto"
        );
    }
    #[test]
    fn liberar_al_cautivo_tiene_su_momento() {
        let mut v = fixture();
        v.efectos = vec![EfectoVisible {
            clase: ClaseEfecto::Libera {
                por: 0,
                liberado: 1,
                en: (4, 4, 1),
            },
            frase: frase(Some(true), "Kazir corta las ataduras de Tamin."),
        }];
        assert!(foco_efecto(&v.efectos[0]) > ANIMACION_EFECTO + 600);
        let texto: String = pantalla_con(
            &v,
            Momento::Efecto {
                desde: 0,
                hasta: 1,
                avance: 0.0,
            },
        )
        .iter()
        .flatten()
        .map(|c| c.0.clone())
        .collect();
        assert!(texto.contains("¡Libre!"));
        assert!(texto.contains("corta las ataduras de Tamin."));
    }
    #[test]
    fn levantar_a_un_caido_se_anuncia() {
        let mut v = fixture();
        v.efectos = vec![EfectoVisible {
            clase: ClaseEfecto::Levanta {
                por: 0,
                caido: 1,
                en: (4, 4, 1),
                aliado: true,
            },
            frase: frase(Some(true), "Kazir levanta a Nadin."),
        }];
        let texto: String = pantalla_con(
            &v,
            Momento::Efecto {
                desde: 0,
                hasta: 1,
                avance: 0.0,
            },
        )
        .iter()
        .flatten()
        .map(|c| c.0.clone())
        .collect();
        assert!(texto.contains("¡Arriba!"));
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
            frases: vec![frase(Some(true), "Juntos.")],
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
                        momento: Momento::Resto,
                        paso: 0,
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
        assert_eq!(buffer[(49, 7)].symbol(), "Λ");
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
    fn sombra_tramada_y_longitud_independiente_del_corte() {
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
            assert_eq!(terminal.backend().buffer()[(35, 8)].symbol(), "░");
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
        let piernas = buscar(&cuerpo, "Λ");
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
        assert_eq!(terminal.backend().buffer().content[piernas].symbol(), "Λ");
        assert_eq!(
            terminal.backend().buffer().content[piernas].bg,
            Color::Rgb(9, 13, 18)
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
        assert_eq!(buscar(terminal.backend().buffer(), "Λ"), piernas);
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
        v.decision = Some(desert_tiger_app::DecisionVisible {
            texto: "Quedan adentro, caídos: Nadine.".into(),
            opciones: vec!["Volver por ellos".into(), "Irse sin ellos".into()],
            por_defecto: 0,
        });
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
        assert!(texto.contains("1) Volver por ellos"));
        assert!(texto.contains("2) Irse sin ellos"));
        assert!(texto.contains("Enter: Volver por ellos"));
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
        let tipo = |terreno, asentamiento| TipoEscenario {
            terreno,
            asentamiento,
        };
        for (escenario, nombre) in [
            (tipo(Terreno::Bosque, Asentamiento::Ninguno), "bosque"),
            (tipo(Terreno::Ladera, Asentamiento::Ninguno), "ladera"),
            (tipo(Terreno::Costa, Asentamiento::Ninguno), "costa"),
            (tipo(Terreno::Calles, Asentamiento::Ninguno), "calles"),
            (tipo(Terreno::Calles, Asentamiento::Palacio), "palacio"),
            (
                tipo(Terreno::Ladera, Asentamiento::Campamento),
                "campamento en ladera",
            ),
        ] {
            v.tipo = escenario;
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

/// Nombre del escenario para el encabezado: el asentamiento si hay, si no el
/// terreno (contrato 15, 4.12).
fn etiqueta_escenario(tipo: TipoEscenario) -> String {
    let terreno = match tipo.terreno {
        Terreno::Calles => "calles",
        Terreno::Bosque => "bosque",
        Terreno::Ladera => "ladera",
        Terreno::Costa => "costa",
        Terreno::Pantano => "pantano",
        Terreno::Ribera => "ribera",
        Terreno::Descampado => "descampado",
    };
    match tipo.asentamiento {
        Asentamiento::Ninguno => terreno.into(),
        Asentamiento::Palacio => "palacio".into(),
        Asentamiento::GranPuerto => "gran puerto".into(),
        Asentamiento::Campamento => format!("campamento en {terreno}"),
        Asentamiento::Fuerte => format!("fuerte en {terreno}"),
    }
}
