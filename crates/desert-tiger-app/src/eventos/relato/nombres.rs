use super::prueba::Prueba;
use desert_tiger_core::encuentros::PiezaEquipo;
use desert_tiger_core::{Caracteristica, ExtremoRelacion};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// Cómo se llama cada cosa del mundo, para leer y para escribir.
#[derive(Debug, Default)]
pub(crate) struct Nombres {
    por_nombre: BTreeMap<String, BTreeSet<ExtremoRelacion>>,
    nombres: BTreeMap<ExtremoRelacion, String>,
    caracteristicas: BTreeMap<String, String>,
    /// El nombre de cada característica, por su clave.
    rasgos: BTreeMap<String, String>,
    /// Las clases que llevan cada pieza del equipo.
    equipo: BTreeMap<String, Vec<Caracteristica>>,
    /// Las piezas del equipo, por su nombre.
    piezas: BTreeMap<String, PiezaEquipo>,
    pub(super) pruebas: Vec<Arc<Prueba>>,
}
/// Minúsculas, sin acentos, con un solo espacio y sin «al» ni «del».
pub(super) fn normalizar(s: &str) -> String {
    let plano: String = s
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' | 'ü' => 'u',
            c => c,
        })
        .collect();
    let palabras: Vec<&str> = plano
        .trim()
        .trim_end_matches('.')
        .split_whitespace()
        .flat_map(|p| match p {
            "al" => vec!["a", "el"],
            "del" => vec!["de", "el"],
            p => vec![p],
        })
        .collect();
    palabras.join(" ")
}
fn sin_articulo(s: &str) -> &str {
    ["el ", "la ", "los ", "las "]
        .iter()
        .find_map(|a| s.strip_prefix(a))
        .unwrap_or(s)
}
/// La más parecida, si se parece lo bastante para ser un error al escribir.
pub(super) fn parecida<'a>(
    s: &str,
    opciones: impl IntoIterator<Item = &'a String>,
) -> Option<&'a str> {
    let objetivo = normalizar(s);
    let maximo = (objetivo.chars().count() / 4).clamp(1, 3);
    opciones
        .into_iter()
        .map(|o| (distancia(&objetivo, &normalizar(o)), o.as_str()))
        .filter(|(d, _)| *d <= maximo)
        .min()
        .map(|(_, o)| o)
}
fn distancia(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut fila: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut diagonal = fila[0];
        fila[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let nuevo = (diagonal + usize::from(x != *y))
                .min(fila[j] + 1)
                .min(fila[j + 1] + 1);
            diagonal = std::mem::replace(&mut fila[j + 1], nuevo);
        }
    }
    fila[b.len()]
}
impl Nombres {
    pub fn agregar(&mut self, id: ExtremoRelacion, clave: Option<&str>, nombre: &str) {
        for k in clave.into_iter().chain([nombre]) {
            self.por_nombre
                .entry(sin_articulo(&normalizar(k)).to_owned())
                .or_default()
                .insert(id);
        }
        self.nombres.insert(id, nombre.to_owned());
    }
    pub fn agregar_caracteristica(&mut self, clave: &str, nombre: &str) {
        self.rasgos.insert(clave.to_owned(), nombre.to_lowercase());
        for k in [clave, nombre] {
            self.caracteristicas
                .insert(normalizar(k).replace(' ', ""), clave.to_owned());
        }
    }
    /// `nombre` es el de la pieza: «Escudo grande».
    pub fn agregar_equipo(&mut self, nombre: &str, clases: Vec<Caracteristica>) {
        self.equipo.insert(normalizar(nombre), clases);
    }
    pub fn agregar_pieza(&mut self, nombre: &str, pieza: PiezaEquipo) {
        self.piezas.insert(normalizar(nombre), pieza);
    }
    pub(super) fn pieza(&self, s: &str) -> Option<PiezaEquipo> {
        self.piezas.get(s).copied()
    }
    pub(super) fn piezas(&self) -> impl Iterator<Item = &str> {
        self.piezas.keys().map(String::as_str)
    }
    /// «una maza», «cuchillos arrojadizos»: quiénes lo llevan.
    pub(super) fn con_equipo(&self, s: &str) -> Option<&Vec<Caracteristica>> {
        let s = s
            .strip_prefix("un ")
            .or_else(|| s.strip_prefix("una "))
            .unwrap_or(s);
        self.equipo.get(s)
    }
    /// Las pruebas de `pruebas.txt`. Va al final: nombran todo lo demás.
    pub fn agregar_pruebas(&mut self, texto: &str) -> Result<(), String> {
        self.pruebas = super::prueba::leer(texto, self)?;
        Ok(())
    }
    pub fn rasgo<'a>(&'a self, c: &'a Caracteristica) -> &'a str {
        self.rasgos
            .get(c.como_str())
            .map_or(c.como_str(), String::as_str)
    }
    pub fn nombre(&self, id: ExtremoRelacion) -> &str {
        self.nombres.get(&id).map_or("alguien", String::as_str)
    }
    pub fn todos(&self) -> impl Iterator<Item = &String> {
        self.nombres.values()
    }
    pub fn todas_las_caracteristicas(&self) -> impl Iterator<Item = &String> {
        self.caracteristicas.keys()
    }
    /// `s`, ya normalizada. Hay error si dos cosas se llaman igual.
    pub fn buscar(&self, s: &str) -> Result<Option<ExtremoRelacion>, String> {
        let Some(ids) = self.por_nombre.get(sin_articulo(s)) else {
            return Ok(None);
        };
        if ids.len() > 1 {
            return Err(format!(
                "hay más de uno que se llama «{s}»; escribí su clave"
            ));
        }
        Ok(ids.first().copied())
    }
    /// La característica con ese nombre o esa clave, también en femenino.
    pub fn caracteristica(&self, s: &str) -> Option<Caracteristica> {
        let junta = s.replace(' ', "");
        let sin_a = junta.strip_suffix('a');
        let clave = [
            Some(junta.clone()),
            sin_a.map(|r| format!("{r}o")),
            sin_a.map(str::to_owned),
        ]
        .into_iter()
        .flatten()
        .find_map(|k| self.caracteristicas.get(&k))?;
        Caracteristica::nueva(clave.clone()).ok()
    }
}
