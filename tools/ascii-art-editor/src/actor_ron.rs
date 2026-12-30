use std::{
    collections::BTreeMap,
    fs, io,
    ops::Range,
    path::{Path, PathBuf},
};

use ron::value::RawValue;
use serde::{Deserialize, Deserializer, Serialize};
use unicode_width::UnicodeWidthChar;

use crate::{
    ansi::Arte,
    color::{Estilo, Rgb},
    escena::{Destino, Escena, MAX_LADO, Objeto, guardar_texto},
    retrato::{PiezaRetrato, Pincel},
};

const ESTILO_NEUTRO: Estilo = Estilo::nuevo(Rgb(182, 184, 184), None);

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct OrigenActor {
    pub ruta: PathBuf,
    documento: String,
}

#[derive(Deserialize)]
struct Actor<'a> {
    clave: String,
    nombre: String,
    #[serde(borrow)]
    retrato: &'a RawValue,
}

#[derive(Deserialize)]
struct Retrato<'a> {
    #[serde(borrow)]
    paleta: &'a RawValue,
    #[serde(borrow)]
    base: Base<'a>,
    #[serde(borrow, default, deserialize_with = "campo_presente")]
    partes_del_cuerpo: Option<&'a RawValue>,
}

#[derive(Deserialize)]
struct Base<'a> {
    #[serde(borrow)]
    arte: &'a RawValue,
    #[serde(borrow, default, deserialize_with = "campo_presente")]
    estilos: Option<&'a RawValue>,
}

fn campo_presente<'de, D>(d: D) -> Result<Option<&'de RawValue>, D::Error>
where
    D: Deserializer<'de>,
{
    <&RawValue>::deserialize(d).map(Some)
}

#[derive(Deserialize, Serialize)]
struct ColorRon {
    frente: String,
    fondo: Option<String>,
}

#[derive(Serialize)]
struct Grafico {
    arte: String,
    estilos: Option<String>,
}

#[derive(Serialize)]
struct ActorNuevo {
    clave: String,
    nombre: String,
    biografia: String,
    ubicacion_inicial: UbicacionInicial,
    caracteristicas: Vec<String>,
    relaciones: Vec<()>,
    retrato: Option<Box<RawValue>>,
    politica: Politica,
}

#[derive(Serialize)]
enum UbicacionInicial {
    FueraDelEscenario,
}

#[derive(Serialize)]
enum Politica {
    Ninguna,
}

pub fn es_ron(ruta: &Path) -> bool {
    ruta.extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("ron"))
}

pub fn parece_actor(texto: &str) -> bool {
    ron::from_str::<Actor<'_>>(texto).is_ok()
}

pub fn abrir(ruta: &Path, documento: String) -> io::Result<Escena> {
    validar_documento(&documento, ruta)?;
    let actor = leer_actor(&documento)?;
    let retrato: Option<Retrato<'_>> = leer_raw(actor.retrato)?;
    let mut escena = if let Some(retrato) = retrato {
        let paleta = leer_paleta(retrato.paleta)?;
        let glifos = leer_arte(retrato.base.arte)?;
        let estilos: Option<String> = retrato.base.estilos.map(leer_raw).transpose()?.flatten();
        let estilos = estilos.as_deref().map(filas);
        if estilos.as_ref().is_some_and(|estilos| {
            estilos.len() != glifos.len()
                || estilos.iter().zip(&glifos).any(|(s, g)| s.len() != g.len())
        }) {
            return Err(invalido(
                "La matriz de estilos del actor no coincide con el retrato.",
            ));
        }
        let mut celdas = Vec::with_capacity(glifos.len());
        for (y, fila) in glifos.into_iter().enumerate() {
            let mut celdas_fila = Vec::with_capacity(fila.len());
            for (x, glifo) in fila.into_iter().enumerate() {
                let estilo = if let Some(estilos) = &estilos {
                    let codigo = estilos[y][x];
                    *paleta.get(&codigo).ok_or_else(|| {
                        invalido(format!("Estilo de retrato sin declarar: {codigo:?}."))
                    })?
                } else {
                    ESTILO_NEUTRO
                };
                celdas_fila.push((glifo, estilo));
            }
            celdas.push(celdas_fila);
        }
        let arte = Arte { filas: celdas };
        let (ancho, alto) = arte.medidas();
        let mut escena = Escena::nueva(ancho, alto, Destino::Retrato)?;
        escena.objetos.push(crate::escena::Objeto::Retrato(
            PiezaRetrato::desde_retrato_actor(arte),
        ));
        escena
    } else {
        Escena::nueva(24, 14, Destino::Retrato)?
    };
    escena.origen_actor = Some(OrigenActor {
        ruta: ruta.to_owned(),
        documento,
    });
    Ok(escena)
}

pub fn exportar(escena: &Escena, ruta: &Path) -> io::Result<OrigenActor> {
    if !es_ron(ruta) || escena.destino != Destino::Retrato {
        return Err(invalido(
            "Para exportar un actor, usá un lienzo de retrato y un archivo .ron.",
        ));
    }
    if !escena.tiene_dibujo() {
        return Err(invalido(
            "Dibujá o agregá una pieza antes de exportar el retrato.",
        ));
    }
    let destino = match fs::read_to_string(ruta) {
        Ok(texto) => Some(texto),
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => return Err(e),
    };
    let contenido = if let Some(documento) = destino.as_deref().or_else(|| {
        escena
            .origen_actor
            .as_ref()
            .map(|origen| origen.documento.as_str())
    }) {
        validar_documento(documento, ruta)?;
        actualizar(documento, escena)?
    } else {
        crear_actor(ruta, escena)?
    };
    validar_documento(&contenido, ruta)?;
    guardar_texto(ruta, &contenido)?;
    Ok(OrigenActor {
        ruta: ruta.to_owned(),
        documento: contenido,
    })
}

pub fn es_destino_actor(ruta: &Path) -> bool {
    if !es_ron(ruta)
        || ruta
            .file_name()
            .is_some_and(|n| n.to_string_lossy().ends_with(".ascii.ron"))
    {
        return false;
    }
    fs::read_to_string(ruta).is_ok_and(|texto| parece_actor(&texto))
}

fn actualizar(documento: &str, escena: &Escena) -> io::Result<String> {
    let actor = leer_actor(documento)?;
    let retrato: Option<Retrato<'_>> = leer_raw(actor.retrato)?;
    let mut cambios = Vec::new();
    if let Some(retrato) = retrato {
        let paleta = leer_paleta(retrato.paleta)?;
        let anterior = leer_arte(retrato.base.arte)?;
        // Mantener el tamaño anterior como mínimo conserva los anclajes de las capas.
        let dimensiones = (anterior[0].len() as u16, anterior.len() as u16);
        let anteriores: Option<String> = retrato.base.estilos.map(leer_raw).transpose()?.flatten();
        let anteriores = anteriores.as_deref().map(filas);
        let (base, nuevos) = construir_grafico(
            escena,
            &paleta,
            dimensiones,
            anteriores.as_deref().map(|e| (anterior.as_slice(), e)),
        )?;
        cambios.push((
            rango(documento, retrato.base.arte),
            bloque_grafico(&base.arte),
        ));
        let nuevas = (
            escena.ancho.max(dimensiones.0) as usize,
            escena.alto.max(dimensiones.1) as usize,
        );
        // Con piezas que traen marcas, el editor arma las partes del cuerpo
        // (docs/partes-del-cuerpo.md): reemplaza las que había o las agrega.
        let de_las_piezas = partes_de_las_piezas(escena);
        if let Some(grilla) = &de_las_piezas {
            let bloque = format!("Some({})", bloque_grafico(&texto_partes(grilla, nuevas)));
            if let Some(valor) = retrato.partes_del_cuerpo {
                cambios.push((rango(documento, valor), bloque));
            } else {
                let todo = rango(documento, actor.retrato);
                let cierre = documento[..todo.end]
                    .strip_suffix("))")
                    .map(str::len)
                    .ok_or_else(|| invalido("El retrato del actor debe ser Some((...))."))?;
                let antes = documento[..cierre].trim_end().len();
                let coma = if documento[..antes].ends_with(',') {
                    ""
                } else {
                    ","
                };
                cambios.push((
                    antes..cierre,
                    format!(
                        "{coma}\n{COMENTARIO_PARTES}        partes_del_cuerpo: {bloque},\n    "
                    ),
                ));
            }
        }
        // Si no, las partes las marcó el diseñador: no se tocan. Solo si el
        // dibujo creció (crece hacia la derecha y hacia abajo), la grilla se
        // completa con «.» para seguir coincidiendo con el arte.
        if de_las_piezas.is_none()
            && let Some(valor) = retrato.partes_del_cuerpo
            && nuevas != (dimensiones.0 as usize, dimensiones.1 as usize)
            && let Some(texto) = leer_raw::<Option<String>>(valor)?
        {
            let mut grilla = filas(&texto);
            grilla.resize(nuevas.1, Vec::new());
            let texto = grilla
                .into_iter()
                .map(|mut fila| {
                    fila.resize(nuevas.0, '.');
                    fila.into_iter().collect::<String>()
                })
                .collect::<Vec<_>>()
                .join("\n");
            cambios.push((
                rango(documento, valor),
                format!("Some({})", bloque_grafico(&texto)),
            ));
        }
        let estilos = bloque_estilos(&base);
        if let Some(original) = retrato.base.estilos {
            cambios.push((rango(documento, original), estilos));
        } else {
            let justo_despues = rango(documento, retrato.base.arte).end;
            cambios.push((
                justo_despues..justo_despues,
                format!(",\n            estilos: {estilos}"),
            ));
        }
        if !nuevos.is_empty() {
            let mapa = rango(documento, retrato.paleta);
            if documento.as_bytes()[mapa.start] != b'{' {
                return Err(invalido("La paleta del actor debe ser un mapa RON."));
            }
            let mut entradas = String::new();
            for (clave, estilo) in nuevos {
                let clave = ron::to_string(&clave).map_err(invalido)?;
                let estilo = ron::to_string(&estilo).map_err(invalido)?;
                entradas.push_str(&format!("\n            {clave}: {estilo},"));
            }
            let inicio = mapa.start + 1;
            cambios.push((inicio..inicio, entradas));
        }
    } else {
        let (base, paleta) = construir_grafico(escena, &BTreeMap::new(), (0, 0), None)?;
        let nuevo = format!("Some({})", retrato_nuevo(&base, &paleta, escena)?);
        cambios.push((rango(documento, actor.retrato), nuevo));
    }
    let mut salida = documento.to_owned();
    cambios.sort_by_key(|(rango, _)| (rango.start, rango.end));
    for (rango, valor) in cambios.into_iter().rev() {
        salida.replace_range(rango, &valor);
    }
    leer_actor(&salida)?;
    Ok(salida)
}

fn crear_actor(ruta: &Path, escena: &Escena) -> io::Result<String> {
    let nombre = ruta
        .file_stem()
        .and_then(|nombre| nombre.to_str())
        .filter(|nombre| clave_valida(nombre))
        .ok_or_else(|| {
            invalido("Usá un nombre como guardia_del_puerto.ron para un actor nuevo.")
        })?;
    let (base, paleta) = construir_grafico(escena, &BTreeMap::new(), (0, 0), None)?;
    let actor = ActorNuevo {
        clave: nombre.to_owned(),
        nombre: nombre.replace('_', " "),
        biografia: String::new(),
        ubicacion_inicial: UbicacionInicial::FueraDelEscenario,
        caracteristicas: Vec::new(),
        relaciones: Vec::new(),
        retrato: Some(
            RawValue::from_boxed_ron(retrato_nuevo(&base, &paleta, escena)?.into_boxed_str())
                .map_err(invalido)?,
        ),
        politica: Politica::Ninguna,
    };
    let mut texto = serializar_ron(&actor)?;
    texto.push('\n');
    Ok(texto)
}

fn clave_valida(clave: &str) -> bool {
    clave.len() <= 64
        && clave.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
        && clave.split('_').all(|parte| {
            !parte.is_empty()
                && parte
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}

/// Las partes del cuerpo armadas con las marcas de las piezas, de atrás
/// hacia adelante (docs/partes-del-cuerpo.md). `None` si ningún busto ni
/// cabeza trae marcas.
pub(crate) fn partes_de_las_piezas(escena: &Escena) -> Option<Vec<Vec<char>>> {
    let (ancho, alto) = (escena.ancho, escena.alto);
    let mut grilla = vec![vec!['.'; usize::from(ancho)]; usize::from(alto)];
    let mut alguna = false;
    for objeto in &escena.objetos {
        let Objeto::Retrato(pieza) = objeto else {
            continue;
        };
        match pieza.pincel {
            Pincel::Busto | Pincel::Cabeza => {
                let Some(partes) = pieza.partes() else {
                    continue;
                };
                alguna = true;
                // Donde dibuja sin marca, tapa lo de atrás.
                let visibles = objeto.celdas_visibles(ancho, alto);
                for y in 0..alto {
                    for x in 0..ancho {
                        let (ox, oy) = objeto.celda_original(x, y);
                        let celda = &mut grilla[usize::from(y)][usize::from(x)];
                        if let Some(letra) = partes.letra(ox, oy) {
                            *celda = letra;
                        } else if visibles.contains(&(x, y)) {
                            *celda = '.';
                        }
                    }
                }
            }
            // Lo que está encima del equipo no se marca.
            Pincel::Sombrero => {
                for (x, y) in objeto.celdas_visibles(ancho, alto) {
                    grilla[usize::from(y)][usize::from(x)] = '.';
                }
            }
            // El casco va encima del pelo; los ojos son parte de la cara.
            Pincel::Pelo | Pincel::Ojos => {}
        }
    }
    alguna.then_some(grilla)
}

/// La grilla como texto, del tamaño del arte: lo que sobra se completa con
/// «.».
fn texto_partes(grilla: &[Vec<char>], (ancho, alto): (usize, usize)) -> String {
    (0..alto)
        .map(|y| {
            (0..ancho)
                .map(|x| grilla.get(y).and_then(|f| f.get(x)).copied().unwrap_or('.'))
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// El comentario que explica las letras, como en los actores hechos a mano.
const COMENTARIO_PARTES: &str =
    "        // Las partes del cuerpo: dónde puede ir el equipo. Las arma el editor
        // con las marcas de cada pieza (tools/ascii-art-editor/docs/
        // partes-del-cuerpo.md); se pueden corregir a mano.
        //   .  ninguna          A  arriba de la cabeza   O  costado de la cabeza
        //   C  cara             M  mejillas              U  cuello
        //   P  pecho            D  brazo derecho         I  brazo izquierdo
        //   V  visera           N  nuca                  T  lo que sale de la nuca
        //   E  extensión de arriba                       R  crin
";

fn construir_grafico(
    escena: &Escena,
    paleta: &BTreeMap<char, Estilo>,
    minimo: (u16, u16),
    anteriores: Option<(&[Vec<char>], &[Vec<char>])>,
) -> io::Result<(Grafico, BTreeMap<char, ColorRon>)> {
    let lienzo = escena.rasterizar();
    let mut claves = BTreeMap::new();
    for (&clave, &estilo) in paleta {
        claves.entry(estilo).or_insert(clave);
    }
    let mut disponibles = crate::escena::codigos_paleta()
        .chain(''..='')
        .chain('󰀀'..='󿿽')
        .filter(|clave| !paleta.contains_key(clave) && clave.width() == Some(1));
    let mut nuevos = BTreeMap::new();
    let mut arte = String::new();
    let mut estilos = String::new();
    for y in 0..escena.alto.max(minimo.1) {
        if y != 0 {
            arte.push('\n');
            estilos.push('\n');
        }
        for x in 0..escena.ancho.max(minimo.0) {
            let (glifo, estilo) = if x < escena.ancho && y < escena.alto {
                let celda = lienzo.celda(x, y).para_arte();
                (celda.glifo, celda.estilo)
            } else {
                (' ', ESTILO_NEUTRO)
            };
            if glifo.is_control() || glifo.width() != Some(1) {
                return Err(invalido(format!(
                    "Glifo no admitido en ({x}, {y}): {glifo:?}."
                )));
            }
            // Si el carácter no cambió, se escribe como estaba: su letra y su
            // estilo. Así el archivo no cambia sin motivo. No cambió si se ve
            // igual (un espacio con fondo se guarda como un bloque lleno: es
            // lo mismo) o si era y sigue siendo un espacio sin fondo.
            let anterior = anteriores.and_then(|(glifos, letras)| {
                let (y, x) = (y as usize, x as usize);
                let letra = *letras.get(y)?.get(x)?;
                Some((*glifos.get(y)?.get(x)?, letra, *paleta.get(&letra)?))
            });
            if let Some((glifo_anterior, letra, estilo_anterior)) = anterior {
                let antes = crate::escena::Celda {
                    glifo: glifo_anterior,
                    estilo: estilo_anterior,
                }
                .para_arte();
                let igual = antes.glifo == glifo && antes.estilo == estilo;
                let vacio = glifo == ' '
                    && estilo.fondo.is_none()
                    && glifo_anterior == ' '
                    && estilo_anterior.fondo.is_none();
                if igual || vacio {
                    arte.push(glifo_anterior);
                    estilos.push(letra);
                    continue;
                }
            }
            arte.push(glifo);
            let clave = match claves.entry(estilo) {
                std::collections::btree_map::Entry::Occupied(entrada) => *entrada.get(),
                std::collections::btree_map::Entry::Vacant(entrada) => {
                    let clave = disponibles
                        .next()
                        .ok_or_else(|| invalido("Demasiados estilos en la paleta del retrato."))?;
                    nuevos.insert(
                        clave,
                        ColorRon {
                            frente: estilo.frente_ron(),
                            fondo: estilo.fondo_ron(),
                        },
                    );
                    *entrada.insert(clave)
                }
            };
            estilos.push(clave);
        }
    }
    Ok((
        Grafico {
            arte,
            estilos: Some(estilos),
        },
        nuevos,
    ))
}

fn leer_actor(texto: &str) -> io::Result<Actor<'_>> {
    let actor: Actor<'_> = ron::from_str(texto)
        .map_err(|e| invalido(format!("El destino no es un actor RON: {e}")))?;
    if actor.clave.is_empty() || actor.nombre.is_empty() {
        return Err(invalido("El actor debe tener clave y nombre."));
    }
    Ok(actor)
}

fn leer_raw<'a, T: Deserialize<'a>>(valor: &'a RawValue) -> io::Result<T> {
    valor.into_rust().map_err(invalido)
}

fn bloque_grafico(texto: &str) -> String {
    let mut marcas = "#".to_owned();
    while texto.contains(&format!("\"{marcas}")) {
        marcas.push('#');
    }
    format!("r{marcas}\"\n{texto}\n\"{marcas}")
}

fn bloque_estilos(base: &Grafico) -> String {
    base.estilos.as_deref().map_or_else(
        || "None".into(),
        |texto| format!("Some({})", bloque_grafico(texto)),
    )
}

fn retrato_nuevo(
    base: &Grafico,
    paleta: &BTreeMap<char, ColorRon>,
    escena: &Escena,
) -> io::Result<String> {
    let mut texto = String::from("(\n        paleta: {\n");
    for (clave, estilo) in paleta {
        let clave = ron::to_string(clave).map_err(invalido)?;
        let estilo = ron::to_string(estilo).map_err(invalido)?;
        texto.push_str(&format!("            {clave}: {estilo},\n"));
    }
    texto.push_str(&format!(
        "        }},\n        base: (\n            arte: {},\n            estilos: {},\n        ),\n",
        bloque_grafico(&base.arte),
        bloque_estilos(base),
    ));
    if let Some(grilla) = partes_de_las_piezas(escena) {
        let medidas = (usize::from(escena.ancho), usize::from(escena.alto));
        texto.push_str(&format!(
            "{COMENTARIO_PARTES}        partes_del_cuerpo: Some({}),\n",
            bloque_grafico(&texto_partes(&grilla, medidas))
        ));
    }
    texto.push_str("    )");
    Ok(texto)
}

fn serializar_ron(valor: &impl Serialize) -> io::Result<String> {
    ron::ser::to_string_pretty(
        valor,
        ron::ser::PrettyConfig::default().escape_strings(false),
    )
    .map_err(invalido)
}

fn rango(documento: &str, valor: &RawValue) -> Range<usize> {
    let valor = valor.trim().get_ron();
    let comienzo = valor.as_ptr() as usize - documento.as_ptr() as usize;
    comienzo..comienzo + valor.len()
}

fn filas(texto: &str) -> Vec<Vec<char>> {
    let normalizado = texto
        .strip_prefix("\r\n")
        .or_else(|| texto.strip_prefix('\n'))
        .unwrap_or(texto);
    normalizado
        .lines()
        .map(|fila| fila.chars().collect())
        .collect()
}

fn leer_arte(valor: &RawValue) -> io::Result<Vec<Vec<char>>> {
    let texto: String = leer_raw(valor)?;
    let arte = filas(&texto);
    let ancho = arte.first().map_or(0, Vec::len);
    if ancho == 0
        || ancho > usize::from(MAX_LADO)
        || arte.len() > usize::from(MAX_LADO)
        || arte.iter().any(|fila| {
            fila.len() != ancho || fila.iter().any(|c| c.is_control() || c.width() != Some(1))
        })
    {
        return Err(invalido(
            "El retrato debe tener una cuadrícula válida de hasta 200 × 200.",
        ));
    }
    Ok(arte)
}

fn leer_paleta(valor: &RawValue) -> io::Result<BTreeMap<char, Estilo>> {
    leer_raw::<BTreeMap<char, ColorRon>>(valor)?
        .into_iter()
        .map(|(clave, estilo)| {
            let frente = leer_color(&estilo.frente)?;
            let fondo = estilo.fondo.as_deref().map(leer_color).transpose()?;
            let terminal = |nombre: &str| {
                crate::color::ColorTerminal::TODOS
                    .into_iter()
                    .chain([crate::color::ColorTerminal::Reset])
                    .find(|c| c.nombre() == nombre)
            };
            Ok((
                clave,
                Estilo {
                    terminal_frente: terminal(&estilo.frente),
                    terminal_fondo: estilo.fondo.as_deref().and_then(terminal),
                    ..Estilo::nuevo(frente, fondo)
                },
            ))
        })
        .collect()
}

fn leer_color(color: &str) -> io::Result<Rgb> {
    if let Some(c) = crate::color::ColorTerminal::TODOS
        .into_iter()
        .chain([crate::color::ColorTerminal::Reset])
        .find(|c| c.nombre() == color)
    {
        return Ok(c.rgb());
    }
    let rgb = match color {
        "grisMuyOscuro" => Rgb(32, 32, 32),
        _ => {
            return (color.len() == 7 && color.starts_with('#'))
                .then(|| Rgb::leer(color))
                .flatten()
                .ok_or_else(|| invalido(format!("Color de retrato desconocido: {color}.")));
        }
    };
    Ok(rgb)
}

fn invalido(error: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, error.to_string())
}

fn validar_documento(documento: &str, ruta: &Path) -> io::Result<()> {
    desert_tiger_app::validar_documento_actor(documento, ruta).map_err(|e| {
        invalido(format!(
            "El archivo no tiene un formato de actor válido. {e}"
        ))
    })
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::escena::Tinta;
    use desert_tiger_app::{ColorRetrato, cargar_retrato};

    const PRINCIPE: &str = include_str!("../../../content/base/actors/principe_perdido.ron");
    const ZAHRIM: &str = include_str!("../../../content/base/actors/zahrim.ron");
    const LUGAR: &str = include_str!("../../../content/base/places/tazar.ron");

    /// Los retratos del grupo se abren y se guardan sin cambios: se
    /// conservan las caras, el parpadeo, la boca, las partes del cuerpo y el
    /// color «reset».
    #[test]
    fn abre_y_guarda_los_retratos_del_grupo_sin_perder_nada() {
        let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/base/actors");
        let carpeta = std::env::temp_dir().join(format!("editor-grupo-{}", std::process::id()));
        fs::create_dir_all(&carpeta).unwrap();
        for nombre in ["bandido.ron", "sirviente.ron", "principe_perdido.ron"] {
            let original = fs::read_to_string(raiz.join(nombre)).unwrap();
            let escena = abrir(&raiz.join(nombre), original.clone()).unwrap();
            let destino = carpeta.join(nombre);
            fs::write(&destino, &original).unwrap();
            let guardado = exportar(&escena, &destino).unwrap().documento;
            for campo in [
                "partes_del_cuerpo",
                "parpadeo",
                "boca",
                "rostro",
                "\"reset\"",
            ] {
                assert_eq!(
                    guardado.contains(campo),
                    original.contains(campo),
                    "{nombre}: {campo}"
                );
            }
            assert_eq!(
                guardado, original,
                "{nombre} cambió al guardarlo sin tocarlo"
            );
        }
        let _ = fs::remove_dir_all(&carpeta);
    }

    /// Si el dibujo crece, las partes del cuerpo marcadas quedan como
    /// estaban y la grilla se completa con «.».
    #[test]
    fn las_partes_del_cuerpo_quedan_si_el_dibujo_crece() {
        let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/base/actors");
        let original = fs::read_to_string(raiz.join("bandido.ron")).unwrap();
        let mut escena = abrir(&raiz.join("bandido.ron"), original.clone()).unwrap();
        escena.ancho += 2;
        escena.alto += 1;
        let carpeta = std::env::temp_dir().join(format!("editor-crece-{}", std::process::id()));
        fs::create_dir_all(&carpeta).unwrap();
        let destino = carpeta.join("bandido.ron");
        fs::write(&destino, &original).unwrap();
        let guardado = exportar(&escena, &destino).unwrap().documento;
        let _ = fs::remove_dir_all(&carpeta);
        let grilla = |texto: &str| {
            let inicio = texto.find("partes_del_cuerpo: Some(r#\"\n").unwrap() + 28;
            let fin = inicio + texto[inicio..].find("\n\"#").unwrap();
            texto[inicio..fin]
                .lines()
                .map(str::to_owned)
                .collect::<Vec<_>>()
        };
        let (antes, despues) = (grilla(&original), grilla(&guardado));
        assert_eq!(despues.len(), antes.len() + 1);
        for (fila, nueva) in antes.iter().zip(&despues) {
            assert_eq!(*nueva, format!("{fila}.."));
        }
        assert_eq!(despues.last().unwrap(), &".".repeat(antes[0].len() + 2));
    }

    #[test]
    fn conserva_colores_de_terminal_y_rgb_como_estilos_distintos() {
        use crate::color::ColorTerminal;
        let mut escena = abrir(Path::new("principe_perdido.ron"), PRINCIPE.into()).unwrap();
        escena.pintar_glifo_lienzo(
            0,
            0,
            '@',
            Tinta {
                frente: Some(ColorTerminal::Rojo.rgb()),
                fondo: Some(ColorTerminal::Rojo.rgb()),
                terminal_frente: Some(ColorTerminal::Rojo),
                ..Tinta::default()
            },
        );
        let resultado = actualizar(PRINCIPE, &escena).unwrap();
        let escena = abrir(Path::new("principe_perdido.ron"), resultado).unwrap();
        let estilo = escena.rasterizar().celda(0, 0).estilo;
        assert_eq!(estilo.frente_terminal(), ratatui::style::Color::Red);
        assert_eq!(
            estilo.fondo_terminal(),
            ratatui::style::Color::Rgb(128, 0, 0)
        );
    }

    fn probar_con_carpeta(prueba: &str, f: impl FnOnce(&Path)) {
        let carpeta =
            std::env::temp_dir().join(format!("editor-actor-{prueba}-{}", std::process::id()));
        fs::create_dir_all(&carpeta).unwrap();
        f(&carpeta);
        fs::remove_dir_all(carpeta).unwrap();
    }

    fn leer_en_el_juego(archivo: &Path, texto: &str) -> desert_tiger_app::RetratoActor {
        let actor = leer_actor(texto).unwrap();
        let retrato: Option<&RawValue> = leer_raw(actor.retrato).unwrap();
        fs::write(archivo, retrato.unwrap().get_ron()).unwrap();
        cargar_retrato(archivo).unwrap()
    }

    #[test]
    fn conserva_el_actor_destino_y_las_capas_del_juego_al_reemplazar_la_base() {
        probar_con_carpeta("existente", |carpeta| {
            let archivo = carpeta.join("principe_perdido.ron");
            let origen = carpeta.join("zahrim.ron");
            let prueba = carpeta.join("retrato.ron");
            let anterior = leer_en_el_juego(&prueba, PRINCIPE);
            let documento = PRINCIPE.replace(
                "nombre: \"Ashur\",",
                "nombre: \"Ashur\", // Cambio posterior externo",
            );
            fs::write(&archivo, &documento).unwrap();
            let mut escena = abrir(&origen, ZAHRIM.into()).unwrap();
            escena.pintar_glifo_lienzo(
                0,
                0,
                '◆',
                Tinta {
                    frente: Some(Rgb(43, 91, 123)),
                    fondo: Some(Rgb(7, 15, 31)),
                    sin_fondo: false,
                    ..Tinta::default()
                },
            );
            exportar(&escena, &archivo).unwrap();

            let resultado = fs::read_to_string(&archivo).unwrap();
            assert!(resultado.starts_with(documento.split_once("retrato:").unwrap().0));
            assert_eq!(
                resultado.split_once("rostro:").unwrap().1,
                documento.split_once("rostro:").unwrap().1
            );
            let despues = leer_en_el_juego(&prueba, &resultado);
            assert_eq!(anterior.rostro(), despues.rostro());
            assert_eq!(anterior.parpadeo(), despues.parpadeo());
            assert_eq!(anterior.base().ancho(), despues.base().ancho());
            let primera = despues.base().celdas()[0];
            assert_eq!(primera.glifo, '◆');
            let estilo = primera.estilo.unwrap();
            assert_eq!(estilo.frente, ColorRetrato::Rgb(43, 91, 123));
            assert_eq!(estilo.fondo, Some(ColorRetrato::Rgb(7, 15, 31)));
            let abierta = abrir(&archivo, resultado).unwrap();
            assert_eq!(
                abierta.rasterizar().celda(0, 0).estilo.frente,
                Rgb(43, 91, 123)
            );
        });
    }

    #[test]
    fn copia_el_actor_de_origen_al_exportar_un_proyecto_reabierto() {
        probar_con_carpeta("copia", |carpeta| {
            let origen = carpeta.join("principe_perdido.ron");
            let proyecto = carpeta.join("prueba.ascii.ron");
            let copia = carpeta.join("copia.ron");
            let mut escena = abrir(&origen, PRINCIPE.into()).unwrap();
            escena.pintar_glifo_lienzo(0, 0, 'Z', Tinta::default());
            escena.guardar(&proyecto).unwrap();
            exportar(&Escena::leer(&proyecto).unwrap(), &copia).unwrap();
            let resultado = fs::read_to_string(&copia).unwrap();
            assert_eq!(leer_actor(&resultado).unwrap().clave, "principe_perdido");
            assert_eq!(
                resultado.split_once("rostro:").unwrap().1,
                PRINCIPE.split_once("rostro:").unwrap().1
            );
            assert_eq!(
                abrir(&copia, resultado)
                    .unwrap()
                    .rasterizar()
                    .celda(0, 0)
                    .glifo,
                'Z'
            );
            assert!(!origen.exists());
        });
    }

    #[test]
    fn genera_un_actor_nuevo_y_rechaza_un_destino_que_no_es_actor() {
        probar_con_carpeta("nuevo", |carpeta| {
            let archivo = carpeta.join("guardia_del_puerto.ron");
            let mut escena = Escena::nueva(3, 2, Destino::Retrato).unwrap();
            escena.pintar_glifo_lienzo(2, 1, '@', Tinta::default());
            exportar(&escena, &archivo).unwrap();
            let resultado = fs::read_to_string(&archivo).unwrap();
            assert_eq!(leer_actor(&resultado).unwrap().clave, "guardia_del_puerto");
            assert!(resultado.contains("caracteristicas: []"));
            assert!(resultado.contains("relaciones: []"));
            assert!(resultado.contains("ubicacion_inicial: FueraDelEscenario"));
            assert!(resultado.contains("arte: r#\"\n   \n  @\n\"#"));
            assert!(resultado.contains("estilos: Some(r#\"\n"));
            assert!(
                resultado
                    .lines()
                    .any(|linea| linea.contains("frente:") && linea.contains("fondo:"))
            );
            let retrato = leer_en_el_juego(&carpeta.join("retrato.ron"), &resultado);
            assert_eq!(retrato.base().celdas()[5].glifo, '@');
            assert!(retrato.rostro().is_none());
            assert!(retrato.parpadeo().is_none());

            fs::write(&archivo, "(mapa: \"mapa_inicial\")").unwrap();
            assert!(exportar(&escena, &archivo).is_err());
            assert_eq!(
                fs::read_to_string(&archivo).unwrap(),
                "(mapa: \"mapa_inicial\")"
            );
        });
    }

    #[test]
    fn rechaza_lugares_y_actores_invalidos_preservando_el_destino() {
        probar_con_carpeta("validacion", |carpeta| {
            let ruta = carpeta.join("destino.ron");
            let escena = abrir(&ruta, ZAHRIM.into()).unwrap();
            let sin_campos = r#"(clave: "incompleto", nombre: "Incompleto", retrato: None)"#;
            let invalido = PRINCIPE.replace("intervalo_ms: 5000", "intervalo_ms: 1");
            // Asegura que el caso usa un actor cuya animación fue invalidada.
            assert_ne!(invalido, PRINCIPE);
            for documento in [LUGAR, sin_campos, &invalido] {
                fs::write(&ruta, documento).unwrap();
                let error = crate::Editor::leer_escena(&ruta).unwrap_err();
                assert!(error.to_string().contains("formato de actor válido"));
                assert!(exportar(&escena, &ruta).is_err());
                assert_eq!(fs::read_to_string(&ruta).unwrap(), documento);
            }
        });
    }
}

#[cfg(test)]
mod pruebas_partes {
    use super::*;

    fn grilla(piezas: &str) -> Option<Vec<Vec<char>>> {
        let receta = format!(r#"{{"ancho":30,"alto":16,"piezas":[{piezas}]}}"#);
        partes_de_las_piezas(&crate::receta::interpretar(&receta).unwrap())
    }
    fn cuantas(g: &[Vec<char>], letra: char) -> usize {
        g.iter().flatten().filter(|c| **c == letra).count()
    }

    /// docs/partes-del-cuerpo.md: las marcas acompañan el tamaño de la
    /// pieza; el sombrero borra lo que tapa y el pelo no; un retrato de
    /// actor no trae marcas.
    #[test]
    fn las_partes_salen_de_las_piezas() {
        let busto = r#"{"pincel":"Busto","forma":"capa-de-piel","x":3,"y":10}"#;
        let cabeza = r#"{"pincel":"Cabeza","forma":"tigre","x":6,"y":5}"#;
        let normal = grilla(&format!("{busto},{cabeza}")).unwrap();
        assert!(cuantas(&normal, 'C') > 0 && cuantas(&normal, 'P') > 0);
        let ancha = grilla(&format!(
            r#"{busto},{{"pincel":"Cabeza","forma":"tigre","x":6,"y":5,"ancho":20}}"#
        ))
        .unwrap();
        assert!(cuantas(&ancha, 'C') > cuantas(&normal, 'C'));
        let con_pelo = grilla(&format!(
            r#"{busto},{cabeza},{{"pincel":"Pelo","forma":"corto-suelto","x":7,"y":4}}"#
        ))
        .unwrap();
        assert_eq!(con_pelo, normal);
        let con_turbante = grilla(&format!(
            r#"{busto},{cabeza},{{"pincel":"Sombrero","forma":"turbante","x":6,"y":4}}"#
        ))
        .unwrap();
        assert!(cuantas(&con_turbante, 'A') < cuantas(&normal, 'A'));
        let actor = abrir(
            Path::new("x.ron"),
            fs::read_to_string(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../content/base/actors/sirviente.ron"
            ))
            .unwrap(),
        )
        .unwrap();
        assert_eq!(partes_de_las_piezas(&actor), None);
    }
}
