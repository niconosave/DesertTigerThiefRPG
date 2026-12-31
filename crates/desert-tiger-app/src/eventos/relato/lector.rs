//! Lee un archivo `.evento`: arma el árbol por el margen de cada línea y lo
//! convierte en instrucciones.
use super::frases::{Lengua, fecha, suma, tiempo};
use super::nombres::{Nombres, normalizar, parecida};
use super::{
    Bandos, Bloque, Busqueda, Clase, Condicion, Cuando, GANAS, Hecho, Instruccion as I, Intento,
    Motivo, Opcion, Parte, Quien, RIESGOS, Ref, Texto,
};
use super::{Cambio, DeAccion, ParteAccion, Verbo};
use crate::eventos::decorado::{FONDOS, VESTUARIOS, Vestuario};
use desert_tiger_core::acciones::intervenciones::ClasePunto;
use desert_tiger_core::{Duracion, Fecha};
use std::collections::{BTreeMap, BTreeSet};

/// El error y su línea.
type R<A> = Result<A, (usize, String)>;

#[derive(Clone)]
struct Nodo {
    linea: usize,
    margen: usize,
    texto: String,
    /// Hay una línea en blanco antes.
    aparte: bool,
    hijos: Vec<Nodo>,
}
const PUNTOS: [(&str, ClasePunto); 11] = [
    ("puede elegir que hacer", ClasePunto::Disponible),
    ("empieza un viaje", ClasePunto::ViajarInicio),
    ("empieza un ataque", ClasePunto::AtacarInicio),
    ("empieza un rescate", ClasePunto::RescatarInicio),
    ("empieza un robo", ClasePunto::RecuperarInicio),
    ("viaja entre dos lugares", ClasePunto::EntreLugares),
    ("llega a destino", ClasePunto::RelatoLlegada),
    ("acampa", ClasePunto::AcamparInicio),
    ("termina una accion", ClasePunto::AccionTerminada),
    (
        "termina el turno de los demas",
        ClasePunto::FaseNpcTerminada,
    ),
    // El mismo momento, dicho de otra manera.
    ("pasa el tiempo", ClasePunto::FaseNpcTerminada),
];
/// Con lo que empieza una línea que no es parte de un párrafo.
const CLAVES: [&str; 9] = [
    "se ve", "tabla", "dado", "prueba", "combate", "elige", "dura", "fondo", "equipo",
];
fn es_clave(s: &str) -> bool {
    CLAVES.iter().any(|k| campo(s, k).is_some()) || equipo_de(s).is_some()
}
/// `Equipo de Nadin: malla, hacha`: de quién, y qué.
fn equipo_de(s: &str) -> Option<(String, &str)> {
    let (k, v) = s.split_once(':')?;
    let quien = normalizar(k).strip_prefix("equipo de ")?.to_owned();
    Some((quien, v.trim()))
}
/// Lo que el formato va a tener y el juego todavía no sabe hacer.
const FUTURO: [&str; 1] = ["dura:"];
const HECHOS: [(&str, Hecho); 3] = [
    ("alguien queda herido", Hecho::QuedaHerido),
    ("alguien cae preso", Hecho::CaePreso),
    ("alguien muere", Hecho::Muere),
];

fn arbol(lineas: Vec<Nodo>) -> Vec<Nodo> {
    let mut raices: Vec<Nodo> = Vec::new();
    let mut pila: Vec<Nodo> = Vec::new();
    fn cerrar(pila: &mut Vec<Nodo>, raices: &mut Vec<Nodo>, margen: usize) {
        while pila.last().is_some_and(|n| n.margen >= margen) {
            let Some(n) = pila.pop() else { return };
            match pila.last_mut() {
                Some(p) => p.hijos.push(n),
                None => raices.push(n),
            }
        }
    }
    for n in lineas {
        cerrar(&mut pila, &mut raices, n.margen);
        pila.push(n);
    }
    cerrar(&mut pila, &mut raices, 0);
    raices
}
fn lineas(texto: &str) -> Vec<Nodo> {
    let mut salida = Vec::new();
    let mut aparte = false;
    for (i, l) in texto.lines().enumerate() {
        let l = l.replace('\t', "    ");
        let t = l.trim();
        if t.is_empty() {
            aparte = true;
            continue;
        }
        if t.starts_with("//") {
            continue;
        }
        salida.push(Nodo {
            linea: i + 1,
            margen: l.len() - l.trim_start().len(),
            texto: t.to_owned(),
            aparte: std::mem::take(&mut aparte),
            hijos: vec![],
        });
    }
    salida
}
/// `Clave: valor`, si la línea empieza con esa clave.
fn campo<'a>(s: &'a str, clave: &str) -> Option<&'a str> {
    let (k, v) = s.split_once(':')?;
    (normalizar(k) == clave).then(|| v.trim())
}
fn titulo_escena(s: &str) -> Option<&str> {
    s.strip_prefix("==")?.strip_suffix("==").map(str::trim)
}
/// Las notas que el archivo anota: las del bloque y las del mundo.
fn notas(texto: &str) -> (BTreeSet<String>, BTreeSet<String>) {
    let (mut propias, mut mundo) = (BTreeSet::new(), BTreeSet::new());
    for l in texto.lines() {
        let Some(c) = cambio_escrito(l) else {
            continue;
        };
        let c = normalizar(c);
        if let Some(n) = c.strip_prefix("anotar: ") {
            propias.insert(n.to_owned());
        } else if let Some(n) = c.strip_prefix("anotar en el mundo: ") {
            mundo.insert(n.to_owned());
        } else if let Ok(Some((m, n, _))) = suma(&c) {
            if m { &mut mundo } else { &mut propias }.insert(n);
        }
    }
    (propias, mundo)
}
/// Los eventos en el mundo que los archivos empiezan, y cómo los terminan.
pub(crate) fn agregar_eventos(archivos: &[(String, String, String)], nombres: &mut Nombres) {
    let cambios = || {
        archivos
            .iter()
            .flat_map(|(_, _, t)| t.lines())
            .filter_map(cambio_escrito)
            .map(|c| c.trim().trim_end_matches('.'))
    };
    for c in cambios() {
        // Con el nombre de otra cosa no se confunde: «empieza» no es un cambio
        // que le pueda pasar.
        if let Some(n) = c.strip_suffix(" empieza")
            && matches!(nombres.buscar(&normalizar(n)), Ok(None))
        {
            nombres.agregar_evento(n);
        }
    }
    for c in cambios() {
        if let Some((n, como)) = c.split_once(" termina ")
            && let Some(e) = nombres.evento(&normalizar(n))
        {
            nombres.agregar_final(e, como.trim());
        }
    }
}
/// Lo que va después de `>`; también en «Sale mal: > anotar: …».
fn cambio_escrito(l: &str) -> Option<&str> {
    let l = l.trim();
    l.strip_prefix('>')
        .or_else(|| l.split_once(": >").map(|(_, c)| c))
}

struct Lector<'a> {
    lengua: Lengua<'a>,
    escenas: Vec<String>,
    codigo: Vec<I>,
    huecos: usize,
    /// Los saltos, con la escena que nombran.
    usadas: BTreeSet<usize>,
    llamadas: BTreeSet<usize>,
    /// Quién elige en las próximas opciones.
    elige: Option<Ref>,
    /// Si en este momento de la partida puede empezar un combate.
    combate: bool,
    /// La línea de cada «ya pasó».
    pasadas: Vec<(usize, String)>,
}
impl Lector<'_> {
    fn condicion(&mut self, linea: usize, s: &str) -> R<Condicion> {
        let c = self.lengua.condicion(s, None).map_err(|e| (linea, e));
        self.pasadas
            .extend(self.lengua.escenas.drain(..).map(|e| (linea, e)));
        c
    }
    /// Una lista de condiciones, con otras listas adentro.
    fn lista(&mut self, nodos: &[&Nodo]) -> R<Vec<Condicion>> {
        nodos
            .iter()
            .map(|n| {
                let hijos: Vec<_> = n.hijos.iter().collect();
                match normalizar(&n.texto).as_str() {
                    "todas:" => Ok(Condicion::Todas(self.lista(&hijos)?)),
                    "alguna:" => Ok(Condicion::Alguna(self.lista(&hijos)?)),
                    "ninguna:" => Ok(Condicion::No(Box::new(Condicion::Alguna(
                        self.lista(&hijos)?,
                    )))),
                    _ if !hijos.is_empty() => Err((
                        hijos[0].linea,
                        "esto va corrido debajo de algo que no es una lista".into(),
                    )),
                    _ => self.condicion(n.linea, &n.texto),
                }
            })
            .collect()
    }
    /// `Si: …`, `Si todas:` y sus variantes. Devuelve la condición y lo que
    /// pasa si se cumple.
    fn si<'n>(&mut self, n: &'n Nodo, s: &str) -> R<Option<(Condicion, Vec<&'n Nodo>)>> {
        if let Some(c) = campo(s, "si").or_else(|| campo(s, "si no, pero")) {
            if c.is_empty() {
                return Err((n.linea, "falta la condición".into()));
            }
            return Ok(Some((
                self.condicion(n.linea, c)?,
                n.hijos.iter().collect(),
            )));
        }
        let clave = normalizar(s);
        let clave = clave
            .strip_prefix("si no, pero ")
            .map_or_else(|| clave.clone(), |r| format!("si {r}"));
        if !matches!(clave.as_str(), "si todas:" | "si alguna:" | "si ninguna:") {
            return Ok(None);
        }
        // Las condiciones van más corridas que lo que pasa.
        let minimo = n.hijos.iter().map(|h| h.margen).min().unwrap_or(0);
        let hay_cuerpo = n.hijos.iter().any(|h| h.margen > minimo);
        let (lista, cuerpo): (Vec<_>, Vec<_>) = n
            .hijos
            .iter()
            .partition(|h| !hay_cuerpo || h.margen > minimo);
        if lista.is_empty() {
            return Err((n.linea, "falta la lista de condiciones".into()));
        }
        let c = self.lista(&lista)?;
        Ok(Some((
            match clave.as_str() {
                "si todas:" => Condicion::Todas(c),
                "si alguna:" => Condicion::Alguna(c),
                _ => Condicion::No(Box::new(Condicion::Alguna(c))),
            },
            cuerpo,
        )))
    }
    fn escena(&self, linea: usize, nombre: &str) -> R<usize> {
        let buscada = normalizar(nombre);
        self.escenas
            .iter()
            .position(|e| normalizar(e) == buscada)
            .ok_or_else(|| {
                (
                    linea,
                    match parecida(nombre, &self.escenas) {
                        Some(p) => {
                            format!("no hay una escena «{nombre}». ¿Quisiste decir «{p}»?")
                        }
                        None => format!("no hay una escena «{nombre}»"),
                    },
                )
            })
    }
    /// Quién habla en `Nadin: …`, si es alguien.
    fn hablante<'t>(&self, n: &'t Nodo) -> R<Option<(Ref, &'t str)>> {
        let Some((quien, dicho)) = n.texto.split_once(':') else {
            return Ok(None);
        };
        let nombre = normalizar(quien);
        if let Some(r) = self.lengua.referencia(&nombre).map_err(|e| (n.linea, e))? {
            return Ok(Some((r, dicho.trim())));
        }
        // Un nombre mal escrito no puede pasar por narración.
        if quien.split_whitespace().count() <= 3
            && parecida(
                &nombre,
                self.lengua.nombres.todos().chain(&self.lengua.papeles),
            )
            .is_some()
        {
            return Err((n.linea, self.lengua.desconocido(quien)));
        }
        Ok(None)
    }
    /// Devuelve si después de esto se sigue de largo.
    fn cuerpo(&mut self, nodos: &[&Nodo]) -> R<bool> {
        let mut sigue = true;
        let mut i = 0;
        while let Some(n) = nodos.get(i) {
            if !sigue {
                return Err((
                    n.linea,
                    "a esto no se llega nunca: lo de arriba ya sigue en otra escena".into(),
                ));
            }
            let linea = n.linea;
            let plano = normalizar(&n.texto);
            if FUTURO.iter().any(|f| plano.starts_with(f)) {
                return Err((linea, "eso todavía no está en el juego".into()));
            }
            i += 1;
            if self.elige.is_some() && !n.texto.starts_with('*') {
                return Err((linea, "después de «Elige:» van las opciones".into()));
            }
            if let Some(quien) = campo(&n.texto, "elige") {
                self.sin_hijos(n)?;
                let quien_es = self
                    .lengua
                    .referencia(&normalizar(quien))
                    .map_err(|e| (linea, e))?;
                self.elige = Some(quien_es.ok_or((linea, self.lengua.desconocido(quien)))?);
            } else if let Some(t) = campo(&n.texto, "se ve") {
                self.sin_hijos(n)?;
                let mut texto = t.to_owned();
                self.parrafo(nodos, &mut i, &mut texto)?;
                let texto = self.lengua.texto(&texto).map_err(|e| (linea, e))?;
                self.codigo.push(I::SeVe(texto));
            } else if let Some(f) = campo(&n.texto, "fondo") {
                self.sin_hijos(n)?;
                let f = normalizar(f);
                let fondo = FONDOS.iter().find(|(k, _)| normalizar(k) == f).ok_or((
                    linea,
                    format!("el fondo puede ser: {}", FONDOS.map(|(k, _)| k).join(", ")),
                ))?;
                self.codigo.push(I::Fondo(fondo.1));
            } else if let Some(como) = campo(&n.texto, "equipo") {
                self.sin_hijos(n)?;
                let como = self.vestuario(linea, como)?;
                self.codigo.push(I::Equipo(None, como));
            } else if let Some((quien, como)) = equipo_de(&n.texto) {
                self.sin_hijos(n)?;
                let quien = self
                    .lengua
                    .referencia(&quien)
                    .map_err(|e| (linea, e))?
                    .ok_or_else(|| (linea, self.lengua.desconocido(&quien)))?;
                let como = self.vestuario(linea, como)?;
                self.codigo.push(I::Equipo(Some(quien), como));
            } else if let Some(caras) = plano.strip_prefix("tabla: dado de ") {
                sigue = self.tabla(n, caras)?;
            } else if let Some(riesgo) = campo(&n.texto, "dado") {
                self.sin_hijos(n)?;
                sigue = self.dado(linea, riesgo, nodos, &mut i)?;
            } else if let Some(cual) = campo(&n.texto, "prueba") {
                self.sin_hijos(n)?;
                sigue = self.prueba(linea, cual, nodos, &mut i)?;
            } else if let Some(contra) = campo(&n.texto, "combate") {
                self.sin_hijos(n)?;
                sigue = self.combate(linea, contra, nodos, &mut i)?;
            } else if let Some((d, cuanto)) = n
                .texto
                .strip_prefix("->")
                .and_then(|d| d.rsplit_once(", después de "))
            {
                self.sin_hijos(n)?;
                let e = self.escena(linea, d.trim())?;
                self.usadas.insert(e);
                let cuanto = normalizar(cuanto);
                let (n, unidad) = cuanto
                    .split_once(' ')
                    .ok_or((linea, "falta decir cuánto tiempo".to_owned()))?;
                let (n, unidad) = tiempo(n, unidad).map_err(|e| (linea, e))?;
                self.codigo.push(I::Despues(e, n, unidad));
                sigue = false;
            } else if let Some(d) = n.texto.strip_prefix("->") {
                self.sin_hijos(n)?;
                if normalizar(d) == "fin" {
                    self.codigo.push(I::Fin);
                } else {
                    let e = self.escena(linea, d.trim())?;
                    self.usadas.insert(e);
                    self.codigo.push(I::IrA(e));
                }
                sigue = false;
            } else if let Some(c) = n.texto.strip_prefix('>') {
                self.sin_hijos(n)?;
                if let Some(e) = campo(c, "hacer") {
                    let e = self.escena(linea, e)?;
                    self.usadas.insert(e);
                    self.llamadas.insert(e);
                    self.codigo.push(I::Hacer(e));
                } else {
                    let c = self.lengua.cambio(c).map_err(|e| (linea, e))?;
                    self.codigo.push(I::Cambio(c, linea));
                }
            } else if n.texto.starts_with('*') {
                let mut opciones = vec![*n];
                while let Some(o) = nodos.get(i).filter(|o| o.texto.starts_with('*')) {
                    opciones.push(o);
                    i += 1;
                }
                sigue = self.opciones(&opciones)?;
            } else if let Some(s) = n.texto.strip_prefix("- ").map(str::trim) {
                if let Some(r) = plano.strip_prefix("- para cada ") {
                    self.para_cada(n, r)?;
                } else {
                    let mut ramas = Vec::new();
                    while let Some(o) = nodos
                        .get(i)
                        .filter(|o| normalizar(&o.texto).starts_with("- si no"))
                    {
                        ramas.push(*o);
                        i += 1;
                    }
                    sigue = self.ramas(n, s, &ramas)?;
                }
            } else if ["si:", "si no", "si todas:", "si alguna:", "si ninguna:"]
                .iter()
                .any(|k| plano.starts_with(k) && plano.ends_with(':') | plano.starts_with("si:"))
            {
                return Err((linea, "falta el guion: se escribe «- Si: …»".into()));
            } else {
                self.sin_hijos(n)?;
                let (quien, mut texto) = match self.hablante(n)? {
                    Some((r, t)) => (Some(r), t.to_owned()),
                    None => (None, n.texto.clone()),
                };
                // El párrafo sigue hasta una línea en blanco.
                self.parrafo(nodos, &mut i, &mut texto)?;
                if texto.trim().is_empty() {
                    return Err((linea, "falta lo que dice".into()));
                }
                let texto = self.lengua.texto(&texto).map_err(|e| (linea, e))?;
                self.codigo.push(I::Decir(quien, texto));
            }
        }
        Ok(sigue)
    }
    fn parrafo(&self, nodos: &[&Nodo], i: &mut usize, texto: &mut String) -> R<()> {
        while let Some(o) = nodos.get(*i).filter(|o| {
            !o.aparte
                && !["->", ">", "*", "- "]
                    .iter()
                    .any(|p| o.texto.starts_with(p))
                && !es_clave(&o.texto)
        }) {
            if self.hablante(o)?.is_some() {
                break;
            }
            self.sin_hijos(o)?;
            texto.push(' ');
            texto.push_str(&o.texto);
            *i += 1;
        }
        Ok(())
    }
    /// «pesado», o las piezas una por una: «malla, casco abierto, hacha».
    fn vestuario(&self, linea: usize, s: &str) -> R<Option<Vestuario>> {
        let plano = normalizar(s);
        if let Some((_, v)) = VESTUARIOS.iter().find(|(k, _)| *k == plano) {
            return Ok(*v);
        }
        let nombres = self.lengua.nombres;
        let mut puesto = crate::EquipoPuesto::default();
        for p in plano.replace(" y ", ", ").split(',').map(str::trim) {
            puesto.poner(nombres.pieza(p).ok_or_else(|| {
                (
                    linea,
                    format!(
                        "no entiendo «{p}». El equipo puede ser {}, o piezas: {}",
                        VESTUARIOS.map(|(k, _)| k).join(", "),
                        nombres.piezas().collect::<Vec<_>>().join(", ")
                    ),
                )
            })?);
        }
        Ok(Some(Vestuario::Piezas(puesto)))
    }
    /// Lo que pasa después de los dos puntos: en la misma línea o debajo.
    fn resultado(&mut self, n: &Nodo, resto: &str) -> R<bool> {
        let junto = Nodo {
            linea: n.linea,
            margen: n.margen,
            texto: resto.trim().to_owned(),
            aparte: true,
            hijos: vec![],
        };
        let mut cuerpo: Vec<&Nodo> = n.hijos.iter().collect();
        if !junto.texto.is_empty() {
            cuerpo.insert(0, &junto);
        }
        if cuerpo.is_empty() {
            return Err((n.linea, "falta decir qué pasa en este caso".into()));
        }
        self.cuerpo(&cuerpo)
    }
    fn tabla(&mut self, n: &Nodo, caras: &str) -> R<bool> {
        let caras: i64 = caras
            .parse()
            .ok()
            .filter(|c| (2..=1000).contains(c))
            .ok_or((n.linea, "se escribe «Tabla: dado de 20»".to_owned()))?;
        let lugar = self.codigo.len();
        self.codigo.push(I::Fin);
        let (mut ajustes, mut filas, mut finales) = (vec![], vec![], vec![]);
        let mut proximo = 1;
        for h in &n.hijos {
            let (clave, resto) = h.texto.split_once(':').ok_or((
                h.linea,
                "en una tabla van «Suma 2 si: …», «Resta 2 si: …» y las filas: «1 a 3: …»"
                    .to_owned(),
            ))?;
            let clave = normalizar(clave);
            let palabras: Vec<&str> = clave.split(' ').collect();
            let numero = |s: &str| {
                s.parse::<i64>()
                    .map_err(|_| (h.linea, format!("«{s}» no es un número")))
            };
            let (desde, hasta) = match palabras[..] {
                [signo @ ("suma" | "resta"), cuanto, "si"] => {
                    let cuanto = numero(cuanto)?;
                    let c = self.condicion(h.linea, resto)?;
                    ajustes.push((if signo == "suma" { cuanto } else { -cuanto }, c));
                    continue;
                }
                [desde, "a", hasta] => (numero(desde)?, numero(hasta)?),
                [uno] => (numero(uno)?, numero(uno)?),
                _ => return Err((h.linea, format!("no entiendo «{}»", h.texto))),
            };
            if desde != proximo || hasta < desde {
                return Err((
                    h.linea,
                    format!("los números van en orden y sin saltear: acá sigue el {proximo}"),
                ));
            }
            proximo = hasta + 1;
            filas.push((hasta, self.codigo.len()));
            if self.resultado(h, resto)? {
                finales.push(self.codigo.len());
                self.codigo.push(I::Saltar(0));
            }
        }
        if proximo != caras + 1 {
            return Err((
                n.linea,
                format!("la tabla tiene que llegar justo hasta el {caras}"),
            ));
        }
        self.codigo[lugar] = I::Tabla(caras, ajustes, filas);
        self.cerrar(&finales);
        Ok(!finales.is_empty())
    }
    /// `Dado: parejo`, con lo que ayuda, lo que complica y los dos finales en
    /// las líneas que siguen.
    fn dado(&mut self, linea: usize, riesgo: &str, nodos: &[&Nodo], i: &mut usize) -> R<bool> {
        let riesgo = normalizar(riesgo);
        let riesgo = RIESGOS.iter().position(|(r, _)| *r == riesgo).ok_or((
            linea,
            format!(
                "el riesgo puede ser: {}",
                RIESGOS.map(|(r, _)| r).join(", ")
            ),
        ))?;
        let (mut ayuda, mut complica, mut bien, mut mal) = (vec![], vec![], None, None);
        while let Some(n) = nodos.get(*i) {
            let plano = normalizar(&n.texto);
            if let Some(c) = campo(&n.texto, "ayuda") {
                ayuda.push(self.condicion(n.linea, c)?);
            } else if let Some(c) = campo(&n.texto, "complica") {
                complica.push(self.condicion(n.linea, c)?);
            } else if plano.starts_with("sale bien") {
                bien = Some(self.un_final(nodos, i)?);
            } else if plano.starts_with("sale mal") {
                mal = Some(self.un_final(nodos, i)?);
            } else {
                break;
            }
            *i += 1;
        }
        let (Some(bien), Some(mal)) = (bien, mal) else {
            return Err((linea, "faltan «Sale bien» y «Sale mal»".into()));
        };
        self.dos_finales(&bien, &mal, |mal| I::Dado(riesgo, ayuda, complica, mal))
    }
    /// Qué prueba es, quién la hace y contra quién. `sigue` es la línea de
    /// abajo, que puede decir «La hace: Nadin».
    fn intento(&mut self, linea: usize, cual: &str, sigue: Option<&Nodo>) -> R<(Intento, bool)> {
        let plano = normalizar(cual);
        let pruebas = &self.lengua.nombres.pruebas;
        let (prueba, resto) = pruebas
            .iter()
            .filter_map(|p| Some((p, plano.strip_prefix(&p.nombre)?)))
            .filter(|(_, r)| r.is_empty() || r.starts_with(' '))
            .min_by_key(|(_, r)| r.len())
            .ok_or_else(|| {
                let nombres: Vec<_> = pruebas.iter().map(|p| p.nombre.clone()).collect();
                (
                    linea,
                    match parecida(cual, &nombres) {
                        Some(p) => {
                            format!("no hay una prueba «{cual}». ¿Quisiste decir «{p}»?")
                        }
                        None => format!(
                            "no hay una prueba «{cual}». Están en pruebas.txt: {}",
                            nombres.join(", ")
                        ),
                    },
                )
            })?;
        let resto = resto.trim();
        let otro = if resto.is_empty() {
            None
        } else {
            let nombre = ["a ", "con ", "contra "]
                .iter()
                .find_map(|p| resto.strip_prefix(p))
                .ok_or((linea, format!("no entiendo «{resto}»")))?;
            Some(
                self.lengua
                    .referencia(nombre)
                    .map_err(|e| (linea, e))?
                    .ok_or_else(|| (linea, self.lengua.desconocido(nombre)))?,
            )
        };
        if otro.is_some() != prueba.contra_otro {
            return Err((
                linea,
                if prueba.contra_otro {
                    format!("falta con quién: «{} … a Nadin»", prueba.nombre)
                } else {
                    format!("«{}» no se le hace a nadie", prueba.nombre)
                },
            ));
        }
        let mut quien = if prueba.el_mejor {
            Quien::ElMejor
        } else {
            Quien::Uno(Ref::Papel(0))
        };
        let dicho = sigue.and_then(|n| Some((n, campo(&n.texto, "la hace")?)));
        if let Some((n, r)) = dicho {
            self.sin_hijos(n)?;
            let r = normalizar(r);
            quien = if r == "el mejor de el grupo" {
                Quien::ElMejor
            } else {
                Quien::Uno(
                    self.lengua
                        .referencia(&r)
                        .map_err(|e| (n.linea, e))?
                        .ok_or_else(|| (n.linea, self.lengua.desconocido(&r)))?,
                )
            };
        }
        Ok((
            Intento {
                prueba: prueba.clone(),
                quien,
                otro,
                hueco: 0,
            },
            dicho.is_some(),
        ))
    }
    /// `Prueba: derribar una puerta`, y los dos finales en las líneas que
    /// siguen. En ellos, «quien la hizo» es quien la intentó.
    fn prueba(&mut self, linea: usize, cual: &str, nodos: &[&Nodo], i: &mut usize) -> R<bool> {
        let (mut intento, dicho) = self.intento(linea, cual, nodos.get(*i).copied())?;
        *i += usize::from(dicho);
        intento.hueco = self.huecos;
        self.huecos += 1;
        let (mut bien, mut mal) = (None, None);
        while let Some(n) = nodos.get(*i) {
            let plano = normalizar(&n.texto);
            if plano.starts_with("sale bien") {
                bien = Some(self.un_final(nodos, i)?);
            } else if plano.starts_with("sale mal") {
                mal = Some(self.un_final(nodos, i)?);
            } else {
                break;
            }
            *i += 1;
        }
        let (Some(bien), Some(mal)) = (bien, mal) else {
            return Err((linea, "faltan «Sale bien» y «Sale mal»".into()));
        };
        self.lengua.abiertos.push(("quien la hizo", intento.hueco));
        let sigue = self.dos_finales(&bien, &mal, |mal| I::Prueba(intento, mal));
        self.lengua.abiertos.pop();
        sigue
    }
    /// La línea de un final. Si dice algo ahí mismo, el párrafo sigue en las
    /// líneas de abajo, hasta una en blanco.
    fn un_final(&self, nodos: &[&Nodo], i: &mut usize) -> R<Nodo> {
        let mut n = nodos[*i].clone();
        let dicho = n.texto.split_once(": ").map_or("", |(_, r)| r).to_owned();
        if dicho.is_empty() || !n.hijos.is_empty() || dicho.starts_with(['>', '*', '-']) {
            return Ok(n);
        }
        while let Some(o) = nodos.get(*i + 1).filter(|o| {
            let plano = normalizar(&o.texto);
            !o.aparte
                && !["->", ">", "*", "- "]
                    .iter()
                    .any(|p| o.texto.starts_with(p))
                && !["sale ", "se gana", "se pierde"]
                    .iter()
                    .any(|p| plano.starts_with(p))
                && !es_clave(&o.texto)
        }) {
            if self.hablante(o)?.is_some() {
                break;
            }
            n.texto.push(' ');
            n.texto.push_str(&o.texto);
            *i += 1;
            if !o.hijos.is_empty() {
                // Lo que va corrido debajo es de todo el párrafo.
                n.hijos = o.hijos.clone();
                break;
            }
        }
        Ok(n)
    }
    /// Lo que se decide en `instruccion`: si sale bien sigue de largo; si no,
    /// salta a donde empieza el otro final.
    fn dos_finales(
        &mut self,
        bien: &Nodo,
        mal: &Nodo,
        instruccion: impl FnOnce(usize) -> I,
    ) -> R<bool> {
        fn resto(n: &Nodo) -> &str {
            let r = n.texto.splitn(3, ' ').nth(2).unwrap_or_default();
            r.strip_prefix(':').unwrap_or(r)
        }
        let lugar = self.codigo.len();
        self.codigo.push(I::Fin);
        let mut finales = vec![];
        let final_bien = self.resultado(bien, resto(bien))?;
        if final_bien {
            finales.push(self.codigo.len());
            self.codigo.push(I::Saltar(0));
        }
        self.codigo[lugar] = instruccion(self.codigo.len());
        if self.resultado(mal, resto(mal))? {
            finales.push(self.codigo.len());
            self.codigo.push(I::Saltar(0));
        }
        self.cerrar(&finales);
        Ok(!finales.is_empty())
    }
    /// «Dahran, Samir y 6 soldados»: los que tienen nombre, y cuántos no.
    fn bando(&self, linea: usize, s: &str, sin_nombre: [&str; 2]) -> R<(Vec<Ref>, u8)> {
        let (mut nombres, mut cuantos) = (vec![], 0);
        let s = s.replace(" y ", ", ");
        for parte in s.split(',').map(str::trim).filter(|p| !p.is_empty()) {
            let plano = normalizar(parte);
            if let Some((n, que)) = plano.split_once(' ')
                && sin_nombre.contains(&que)
            {
                cuantos = if matches!(n, "un" | "una") {
                    Some(1)
                } else {
                    n.parse().ok()
                }
                .filter(|n| (1..=10).contains(n))
                .ok_or((linea, format!("de 1 a 10 {}", sin_nombre[1])))?;
                continue;
            }
            nombres.push(
                self.lengua
                    .referencia(&plano)
                    .map_err(|e| (linea, e))?
                    .ok_or_else(|| (linea, self.lengua.desconocido(parte)))?,
            );
        }
        if nombres.len() > 5 {
            return Err((linea, "hasta cinco con nombre de cada lado".into()));
        }
        Ok((nombres, cuantos))
    }
    /// `Combate: contra Dahran y 6 soldados`, con los aliados y los dos finales
    /// en las líneas que siguen.
    fn combate(&mut self, linea: usize, contra: &str, nodos: &[&Nodo], i: &mut usize) -> R<bool> {
        if !self.combate {
            return Err((
                linea,
                "acá no puede haber un combate: el evento ocurre en medio de otra cosa".into(),
            ));
        }
        let contra = contra.strip_prefix("contra ").ok_or((
            linea,
            "se escribe «Combate: contra Dahran y 6 soldados»".to_owned(),
        ))?;
        let (enemigos, soldados) = self.bando(linea, contra, ["soldado", "soldados"])?;
        if enemigos.is_empty() {
            return Err((linea, "falta quién manda del otro lado, con nombre".into()));
        }
        let (mut aliados, mut guardias, mut bien, mut mal) = (vec![], 0, None, None);
        let mut a_muerte = false;
        while let Some(n) = nodos.get(*i) {
            let plano = normalizar(&n.texto);
            if let Some(a) = campo(&n.texto, "aliados") {
                (aliados, guardias) = self.bando(n.linea, a, ["guardia", "guardias"])?;
            } else if let Some(m) = campo(&n.texto, "a muerte") {
                a_muerte = match normalizar(m).as_str() {
                    "si" => true,
                    "no" => false,
                    _ => return Err((n.linea, "acá va «sí» o «no»".into())),
                };
            } else if plano.starts_with("se gana") {
                bien = Some(self.un_final(nodos, i)?);
            } else if plano.starts_with("se pierde") {
                mal = Some(self.un_final(nodos, i)?);
            } else {
                break;
            }
            *i += 1;
        }
        let (Some(bien), Some(mal)) = (bien, mal) else {
            return Err((linea, "faltan «Se gana» y «Se pierde»".into()));
        };
        let bandos = Bandos {
            enemigos,
            soldados,
            aliados,
            guardias,
            a_muerte,
        };
        self.dos_finales(&bien, &mal, |mal| I::Combate(bandos, mal))
    }
    /// «(porque sos ladrón)», «(Nadin)»: sale del primer requisito.
    fn razon(&self, c: &Condicion) -> Option<Texto> {
        match c {
            Condicion::Todas(c) => c.iter().find_map(|c| self.razon(c)),
            Condicion::Es(Ref::Papel(0) | Ref::Jugador, c) => {
                let verbo = match c.como_str() {
                    "herido" | "incapacitado" | "cansado" | "debilitado" => "estás",
                    _ => "sos",
                };
                Some(vec![Parte::Fija(format!(
                    "porque {verbo} {}",
                    self.lengua.nombres.rasgo(c)
                ))])
            }
            Condicion::Grupo(a, _) => Some(vec![Parte::Nombre(*a)]),
            _ => None,
        }
    }
    fn sin_hijos(&self, n: &Nodo) -> R<()> {
        match n.hijos.first() {
            Some(h) => Err((
                h.linea,
                "esta línea está más corrida que la de arriba, y no debería".into(),
            )),
            None => Ok(()),
        }
    }
    fn ramas(&mut self, primera: &Nodo, s: &str, otras: &[&Nodo]) -> R<bool> {
        let mut sigue = false;
        let mut finales = Vec::new();
        let mut hay_si_no = false;
        for (k, n) in std::iter::once(&primera).chain(otras).enumerate() {
            let s = if k == 0 {
                s
            } else {
                n.texto.trim_start_matches('-').trim()
            };
            if hay_si_no {
                return Err((n.linea, "después de «Si no:» no va otra rama".into()));
            }
            let (cuerpo, salto) = if normalizar(s) == "si no:" {
                if k == 0 {
                    return Err((n.linea, "«Si no:» va después de un «Si:»".into()));
                }
                hay_si_no = true;
                (n.hijos.iter().collect(), None)
            } else {
                if k == 0 && normalizar(s).starts_with("si no, pero") {
                    return Err((n.linea, "«Si no, pero:» va después de un «Si:»".into()));
                }
                let Some((c, cuerpo)) = self.si(n, s)? else {
                    return Err((
                        n.linea,
                        format!("no entiendo «{s}»; con guion van «Si: …» y «Para cada …:»"),
                    ));
                };
                self.codigo.push(I::SiNo(c, 0));
                (cuerpo, Some(self.codigo.len() - 1))
            };
            if cuerpo.is_empty() {
                return Err((n.linea, "falta decir qué pasa en este caso".into()));
            }
            if self.cuerpo(&cuerpo)? {
                sigue = true;
                finales.push(self.codigo.len());
                self.codigo.push(I::Saltar(0));
            }
            let aqui = self.codigo.len();
            if let Some(I::SiNo(_, d)) = salto.and_then(|p| self.codigo.get_mut(p)) {
                *d = aqui;
            }
        }
        self.cerrar(&finales);
        Ok(sigue || !hay_si_no)
    }
    fn cerrar(&mut self, saltos: &[usize]) {
        let aqui = self.codigo.len();
        for &p in saltos {
            if let I::Saltar(d) = &mut self.codigo[p] {
                *d = aqui;
            }
        }
    }
    fn opciones(&mut self, nodos: &[&Nodo]) -> R<bool> {
        let lugar = self.codigo.len();
        self.codigo.push(I::Fin);
        let quien = self.elige.take();
        let (mut opciones, mut finales, mut libre) = (Vec::new(), Vec::new(), false);
        for n in nodos {
            let texto = n.texto.trim_start_matches('*').trim();
            if texto.is_empty() {
                return Err((n.linea, "la opción no dice nada".into()));
            }
            let mut si = Vec::new();
            let mut cuerpo = Vec::new();
            let (mut mas, mut menos) = (vec![], vec![]);
            let (mut ganas, mut porque) = (2, None);
            for h in &n.hijos {
                if let Some(g) = campo(&h.texto, "un npc lo elige") {
                    ganas = ganas_de(h.linea, g)?;
                    continue;
                }
                if let Some(c) = campo(&h.texto, "mas") {
                    mas.push(self.condicion(h.linea, c)?);
                    continue;
                }
                if let Some(c) = campo(&h.texto, "menos") {
                    menos.push(self.condicion(h.linea, c)?);
                    continue;
                }
                if let Some(p) = campo(&h.texto, "porque") {
                    porque = Some(if normalizar(p) == "nada" {
                        vec![]
                    } else {
                        self.lengua.texto(p).map_err(|e| (h.linea, e))?
                    });
                    continue;
                }
                match self.si(h, &h.texto)? {
                    Some((_, resto)) if !resto.is_empty() => {
                        return Err((
                            h.linea,
                            "un «Si:» sin guion dice cuándo aparece la opción; para que pase algo, va con guion".into(),
                        ));
                    }
                    Some((c, _)) => si.push(c),
                    None => cuerpo.push(h),
                }
            }
            if cuerpo.is_empty() {
                return Err((n.linea, "falta decir qué pasa al elegir esta opción".into()));
            }
            // Una prueba que nadie puede hacer no se ofrece.
            if let Some(cual) = campo(&cuerpo[0].texto, "prueba") {
                let (intento, _) = self.intento(cuerpo[0].linea, cual, cuerpo.get(1).copied())?;
                if intento.prueba.solo.is_some() {
                    si.push(Condicion::Puede(Box::new(intento)));
                }
            }
            libre |= si.is_empty();
            let si = (!si.is_empty()).then_some(Condicion::Todas(si));
            let porque = porque
                .or_else(|| si.as_ref().and_then(|c| self.razon(c)))
                .filter(|p| !p.is_empty());
            opciones.push(Opcion {
                texto: self.lengua.texto(texto).map_err(|e| (n.linea, e))?,
                si,
                porque,
                ganas,
                mas,
                menos,
                inicio: self.codigo.len(),
            });
            if self.cuerpo(&cuerpo)? {
                finales.push(self.codigo.len());
                self.codigo.push(I::Saltar(0));
            }
        }
        if !libre {
            return Err((
                nodos[0].linea,
                "todas las opciones tienen requisitos; hace falta al menos una sin «Si:»".into(),
            ));
        }
        self.codigo[lugar] = I::Opciones(quien, opciones);
        self.cerrar(&finales);
        Ok(!finales.is_empty())
    }
    fn para_cada(&mut self, n: &Nodo, resto: &str) -> R<()> {
        let error = || {
            (
                n.linea,
                "se escribe «- Para cada persona que …:», o lugar, u objeto".to_owned(),
            )
        };
        let (clase, condicion) = resto
            .strip_suffix(':')
            .and_then(|r| r.split_once(" que "))
            .ok_or_else(error)?;
        let (clase, nombre) = match clase {
            "persona" => (Clase::Persona, "esa persona"),
            "lugar" => (Clase::Lugar, "ese lugar"),
            "objeto" => (Clase::Objeto, "ese objeto"),
            _ => return Err(error()),
        };
        let papel = self.huecos;
        self.huecos += 1;
        let filtro = self
            .lengua
            .filtro(condicion, clase, true, papel)
            .map_err(|e| (n.linea, e))?;
        self.pasadas
            .extend(self.lengua.escenas.drain(..).map(|e| (n.linea, e)));
        self.codigo.push(I::ParaCada(filtro));
        let vuelta = self.codigo.len();
        self.codigo.push(I::Siguiente(0));
        self.lengua.abiertos.push((nombre, papel));
        let hijos: Vec<_> = n.hijos.iter().collect();
        if hijos.is_empty() {
            return Err((n.linea, "falta decir qué pasa con cada uno".into()));
        }
        let sigue = self.cuerpo(&hijos);
        self.lengua.abiertos.pop();
        if sigue? {
            self.codigo.push(I::Saltar(vuelta));
        }
        self.codigo[vuelta] = I::Siguiente(self.codigo.len());
        Ok(())
    }
}

fn ganas_de(linea: usize, g: &str) -> R<usize> {
    let g = normalizar(g);
    GANAS.iter().position(|(k, _)| *k == g).ok_or((
        linea,
        format!("puede ser: {}", GANAS.map(|(g, _)| g).join(", ")),
    ))
}
/// El primer día en que una condición de fecha puede empezar a cumplirse.
fn dias_de(c: &Condicion, dias: &mut Vec<Fecha>) {
    match c {
        Condicion::Todas(c) | Condicion::Alguna(c) => c.iter().for_each(|c| dias_de(c, dias)),
        Condicion::No(c) => match &**c {
            Condicion::Antes(f) => dias.push(*f),
            c => dias_de(c, dias),
        },
        Condicion::Despues(f) => dias.extend(f.sumar(Duracion::desde_dias(1)).ok()),
        _ => {}
    }
}
struct Leido {
    clave: String,
    bloque: Bloque,
    pasadas: Vec<(usize, String)>,
}
fn leer(
    archivo: &str,
    texto: &str,
    nombres: &Nombres,
    legibles: &BTreeSet<String>,
) -> R<(Bloque, Vec<(usize, String)>)> {
    let raices = arbol(lineas(texto));
    let titulo = raices
        .first()
        .and_then(|n| n.texto.strip_prefix("# "))
        .ok_or((1, "la primera línea es el título: «# El cautiverio»".into()))?
        .trim()
        .to_owned();
    let primera = raices
        .iter()
        .position(|n| titulo_escena(&n.texto).is_some())
        .ok_or((1, "no hay ninguna escena: «== Nombre ==»".to_owned()))?;
    let (cabecera, cuerpo) = raices[1..].split_at(primera - 1);

    let mut l = Lector {
        lengua: Lengua {
            nombres,
            papeles: vec!["protagonista".into()],
            abiertos: vec![],
            notas: legibles,
            escenas: vec![],
        },
        escenas: vec![],
        codigo: vec![],
        huecos: 0,
        usadas: BTreeSet::new(),
        llamadas: BTreeSet::new(),
        elige: None,
        combate: false,
        pasadas: vec![],
    };
    // La cabecera.
    let (mut cuando, mut primero, mut se_repite) = (None, false, false);
    let mut hay_protagonista = false;
    // El «Cuando:» ya dice quién hace la acción.
    let mut nombrado = None;
    let mut papeles = vec![Busqueda::Fija(Ref::Jugador)];
    let mut condiciones = Vec::new();
    let mut mientras = Vec::new();
    let mut esperas = Vec::new();
    let mut hace = None;
    let (mut ganas, mut mas, mut menos) = (None, vec![], vec![]);
    for n in cabecera {
        // «Espera alguna:» es una lista como la de «Si alguna:».
        let lista = normalizar(&n.texto)
            .strip_prefix("espera ")
            .filter(|r| r.ends_with(':'))
            .map(|r| format!("si {r}"));
        let espera = lista.map(|texto| Nodo { texto, ..n.clone() });
        if espera.is_some() {
            esperas.push(n.linea);
        }
        let n = espera.as_ref().unwrap_or(n);
        let v = |k: &str| campo(&n.texto, k);
        let si_o_no = |v: &str| match normalizar(v).as_str() {
            "si" => Ok(true),
            "no" => Ok(false),
            _ => Err((n.linea, "acá va «sí» o «no»".to_owned())),
        };
        if let Some(c) = v("mientras") {
            mientras.push(l.condicion(n.linea, c)?);
        } else if let Some(c) = v("cuando") {
            let entera = normalizar(c);
            let c = entera.clone();
            let c = c.strip_prefix("el jugador ").unwrap_or(&c);
            cuando = Some(if let Some(f) = fecha(c) {
                Cuando::Fecha(f)
            } else if let Some((_, h)) = HECHOS.iter().find(|(k, _)| *k == c) {
                Cuando::Hecho(*h)
            } else if let Some((_, p)) = PUNTOS.iter().find(|(k, _)| *k == c) {
                Cuando::Punto(*p)
            } else if let Some((quien, a)) = l
                .lengua
                .accion(&entera, papeles.len())
                .map_err(|e| (n.linea, e))?
            {
                nombrado = quien;
                papeles.push(Busqueda::Fija(Ref::Jugador));
                l.lengua.papeles.push("objetivo".into());
                Cuando::Accion(a)
            } else {
                return Err((
                    n.linea,
                    format!(
                        "no conozco ese momento. Puede ser una fecha («el 31 de enero de 2025»), una acción («alguien rescata a Tamin», «alguien está por viajar a Nuris») o uno de estos: {}, {}",
                        HECHOS.map(|(k, _)| k).join(", "),
                        PUNTOS.map(|(k, _)| k).join(", ")
                    ),
                ));
            });
        } else if let Some(p) = v("motivo de") {
            if cuando.is_some() {
                return Err((
                    n.linea,
                    "un motivo no lleva «Cuando:»: lleva «Espera:»".into(),
                ));
            }
            cuando = Some(Cuando::Motivo);
            papeles[0] = l.lengua.busqueda(p, 0).map_err(|e| (n.linea, e))?;
            hay_protagonista = true;
        } else if let Some(c) = v("espera") {
            esperas.push(n.linea);
            condiciones.push(l.condicion(n.linea, c)?);
        } else if let Some(c) = v("hace") {
            let cambio = l
                .lengua
                .cambio(&format!("el protagonista {c}"))
                .map_err(|e| (n.linea, e))?;
            if !matches!(
                cambio,
                Cambio::Viajar(..) | Cambio::Asediar(..) | Cambio::Ordenar(..)
            ) {
                return Err((
                    n.linea,
                    "un motivo lleva a viajar, asediar o dar una orden: «Hace: viaja a Nuris», «Hace: le ordena a Dahran volver»".into(),
                ));
            }
            hace = Some((cambio, n.linea));
        } else if let Some(g) = v("un npc lo hace") {
            ganas = Some((ganas_de(n.linea, g)?, n.linea));
        } else if let Some(c) = v("mas") {
            mas.push(l.condicion(n.linea, c)?);
        } else if let Some(c) = v("menos") {
            menos.push(l.condicion(n.linea, c)?);
        } else if let Some(p) = v("protagonista") {
            papeles[0] = l.lengua.busqueda(p, 0).map_err(|e| (n.linea, e))?;
            hay_protagonista = true;
        } else if v("papeles").is_some() {
            for h in &n.hijos {
                let (nombre, quien) = h
                    .texto
                    .split_once(':')
                    .ok_or((h.linea, "se escribe «captor: quien …»".to_owned()))?;
                let nombre = normalizar(nombre);
                let papel = papeles.len();
                if l.lengua
                    .referencia(&nombre)
                    .map_err(|e| (h.linea, e))?
                    .is_some()
                {
                    return Err((h.linea, format!("ya hay algo que se llama «{nombre}»")));
                }
                papeles.push(if normalizar(quien) == "el primero que haya entre" {
                    if h.hijos.is_empty() {
                        return Err((h.linea, "falta la lista de a quién buscar".into()));
                    }
                    Busqueda::Primero(
                        h.hijos
                            .iter()
                            .map(|b| l.lengua.busqueda(&b.texto, papel).map_err(|e| (b.linea, e)))
                            .collect::<R<_>>()?,
                    )
                } else {
                    l.lengua.busqueda(quien, papel).map_err(|e| (h.linea, e))?
                });
                l.lengua.papeles.push(nombre);
            }
        } else if let Some(r) = v("se repite") {
            se_repite = si_o_no(r)?;
        } else if let Some(r) = v("primero") {
            primero = si_o_no(r)?;
        } else if let Some((c, resto)) = l.si(n, &n.texto)? {
            if !resto.is_empty() {
                return Err((
                    n.linea,
                    "acá arriba el «Si:» solo dice cuándo ocurre".into(),
                ));
            }
            condiciones.push(c);
        } else {
            return Err((
                n.linea,
                format!(
                    "no entiendo «{}». Antes de la primera escena van Cuando, Protagonista, Papeles, Si, Mientras, Primero y Se repite; en un motivo, Motivo de, Espera, Hace, Un NPC lo hace, Más y Menos",
                    n.texto
                ),
            ));
        }
        l.pasadas
            .extend(l.lengua.escenas.drain(..).map(|e| (n.linea, e)));
    }
    let mut cuando = cuando.ok_or((1, "falta «Cuando: …»".to_owned()))?;
    let motivo = if matches!(cuando, Cuando::Motivo) {
        if let Some((cambio, linea)) = &hace {
            // El NPC lo hace antes de que se cuente; al jugador solo se le cuenta.
            let npc = Condicion::No(Box::new(Condicion::EsJugador(Ref::Papel(0))));
            l.codigo.push(I::SiNo(npc, 2));
            l.codigo.push(I::Cambio(cambio.clone(), *linea));
        }
        let mut dias = vec![];
        condiciones.iter().for_each(|c| dias_de(c, &mut dias));
        Some(Motivo {
            hace: hace.map(|h| h.0),
            ganas: ganas.map_or(GANAS.len() - 1, |g| g.0),
            mas,
            menos,
            dias,
        })
    } else {
        let suelta = esperas
            .first()
            .copied()
            .or(hace.map(|h| h.1))
            .or(ganas.map(|g| g.1));
        if let Some(linea) = suelta {
            return Err((linea, "eso va en un motivo: «Motivo de: Zahrim»".into()));
        }
        None
    };
    // Con los dos, uno la hace y al otro le pasa.
    if let (Some(quien), Cuando::Accion(a)) = (nombrado, &mut cuando) {
        if hay_protagonista {
            a.quien = Some(quien);
        } else {
            papeles[0] = Busqueda::Fija(quien);
        }
    }
    // Un viaje o un ataque a medio hacer no se pueden cortar con una batalla.
    l.combate = match cuando {
        Cuando::Fecha(_) | Cuando::Hecho(_) | Cuando::Motivo => true,
        Cuando::Accion(DeAccion { parte, .. }) => parte != ParteAccion::PorHacer,
        Cuando::Punto(p) => matches!(
            p,
            ClasePunto::Disponible | ClasePunto::AccionTerminada | ClasePunto::FaseNpcTerminada
        ),
    };
    if matches!(cuando, Cuando::Hecho(_) | Cuando::Accion(_))
        && !hay_protagonista
        && nombrado.is_none()
    {
        // A quien le pasó, sea quien sea.
        papeles[0] = Busqueda::Que(super::Filtro {
            clase: Clase::Persona,
            papel: 0,
            condicion: Condicion::Todas(vec![]),
            vivos: !matches!(cuando, Cuando::Hecho(Hecho::Muere)),
        });
    }
    l.huecos = papeles.len();

    // Las escenas: primero los nombres, para poder saltar hacia adelante.
    let mut partes: Vec<(&Nodo, Vec<&Nodo>)> = Vec::new();
    for n in cuerpo {
        if let Some(t) = titulo_escena(&n.texto) {
            if l.escenas.iter().any(|e| normalizar(e) == normalizar(t)) || normalizar(t) == "fin" {
                return Err((n.linea, format!("ya hay una escena «{t}»")));
            }
            l.escenas.push(t.to_owned());
            partes.push((n, n.hijos.iter().collect()));
        } else if let Some((_, c)) = partes.last_mut() {
            c.push(n);
        }
    }
    let mut inicios = Vec::new();
    let mut cortadas = Vec::new();
    for (i, (n, cuerpo)) in partes.iter().enumerate() {
        inicios.push(l.codigo.len());
        l.codigo.push(I::Escena(i));
        if cuerpo.first().is_some_and(|c| c.texto.starts_with('*')) {
            return Err((
                cuerpo[0].linea,
                "antes de las opciones hace falta un texto".into(),
            ));
        }
        if l.cuerpo(cuerpo)? {
            cortadas.push((i, n.linea));
        }
        l.codigo.push(I::FinEscena);
    }
    for (i, linea) in cortadas {
        if !l.llamadas.contains(&i) {
            return Err((
                linea,
                format!(
                    "la escena «{}» no dice cómo sigue: falta «-> Otra escena» o «-> Fin»",
                    l.escenas[i]
                ),
            ));
        }
    }
    if let Some(i) = (1..l.escenas.len()).find(|i| !l.usadas.contains(i)) {
        return Err((
            partes[i].0.linea,
            format!(
                "a la escena «{}» no se llega desde ninguna otra",
                l.escenas[i]
            ),
        ));
    }
    let por_hacer = match cuando {
        Cuando::Accion(a) => {
            a.parte == ParteAccion::EnCurso
                || a.parte == ParteAccion::PorHacer && a.verbo != Verbo::Acampar
        }
        Cuando::Punto(p) => p.permite_interrumpir(),
        _ => false,
    };
    for ins in &l.codigo {
        let I::Cambio(c, linea) = ins else {
            continue;
        };
        if matches!(c, Cambio::Impedir) && !por_hacer {
            return Err((
                *linea,
                "acá no hay ninguna acción por empezar: sirve con «alguien está por…»".into(),
            ));
        }
        if matches!(cuando, Cuando::Punto(ClasePunto::RelatoLlegada))
            && matches!(
                c,
                Cambio::Unir(..)
                    | Cambio::DejarGrupo(_)
                    | Cambio::GrupoEntra(..)
                    | Cambio::GrupoSale(..)
                    | Cambio::Entrar(..)
                    | Cambio::Salir(..)
                    | Cambio::Apresar(..)
                    | Cambio::Esclavizar(..)
                    | Cambio::Rescatar(..)
                    | Cambio::Llevar(..)
                    | Cambio::Seguir(_)
            )
        {
            return Err((
                *linea,
                "mientras llega, el viaje no terminó y el grupo no puede cambiar. Usá «Cuando: termina una acción» o «Cuando: el jugador viaja a …»".into(),
            ));
        }
    }
    for ins in &mut l.codigo {
        if let I::IrA(e) | I::Hacer(e) | I::Despues(e, ..) = ins {
            *e = inicios[*e];
        }
    }
    Ok((
        Bloque {
            titulo,
            archivo: archivo.to_owned(),
            cuando,
            primero,
            se_repite,
            motivo,
            papeles,
            huecos: l.huecos,
            si: Condicion::Todas(condiciones),
            mientras: Condicion::Todas(mientras),
            escenas: l.escenas,
            codigo: l.codigo,
        },
        l.pasadas,
    ))
}

/// Lee todos los archivos juntos: un evento puede preguntar por las notas y las
/// escenas de otro. Recibe la clave, el nombre del archivo y el texto.
pub(crate) fn leer_todos(
    archivos: &[(String, String, String)],
    nombres: &Nombres,
) -> Result<Vec<(String, Bloque)>, String> {
    let error =
        |archivo: &str, (linea, e): (usize, String)| format!("{archivo}, línea {linea}: {e}");
    let por_archivo: Vec<_> = archivos.iter().map(|(_, _, t)| notas(t)).collect();
    let mundo: BTreeSet<String> = por_archivo.iter().flat_map(|(_, m)| m.clone()).collect();
    let mut leidos = Vec::new();
    for ((clave, archivo, texto), (propias, _)) in archivos.iter().zip(&por_archivo) {
        let legibles = propias.union(&mundo).cloned().collect();
        let (bloque, pasadas) =
            leer(archivo, texto, nombres, &legibles).map_err(|e| error(archivo, e))?;
        leidos.push(Leido {
            clave: clave.clone(),
            bloque,
            pasadas,
        });
    }
    // Las escenas de todos, por su nombre solo y con el del bloque.
    let mut veces: BTreeMap<String, usize> = BTreeMap::new();
    let mut escritas = Vec::new();
    for l in &leidos {
        for e in &l.bloque.escenas {
            for k in super::ejecutar::claves_de_escena(&l.bloque.titulo, e) {
                *veces.entry(k).or_default() += 1;
            }
            escritas.push(e.clone());
        }
    }
    for l in &leidos {
        for (linea, e) in &l.pasadas {
            let problema = match veces.get(e) {
                Some(1) => continue,
                Some(_) => format!(
                    "hay más de una escena «{e}»; escribí también el bloque: «Bloque / {e}»"
                ),
                None => match parecida(e, &escritas) {
                    Some(p) => format!("no hay una escena «{e}». ¿Quisiste decir «{p}»?"),
                    None => format!("no hay una escena «{e}»"),
                },
            };
            return Err(error(&l.bloque.archivo, (*linea, problema)));
        }
    }
    Ok(leidos.into_iter().map(|l| (l.clave, l.bloque)).collect())
}
