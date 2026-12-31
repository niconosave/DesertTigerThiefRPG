use super::prueba::Prueba;
use desert_tiger_core::encuentros::PiezaEquipo;
use desert_tiger_core::{
    Caracteristica, Encargo, ExtremoRelacion, FinAsedio, IdLugar, IdNombreEvento, Mundo,
};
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
    /// Los eventos en el mundo que alguien puede empezar.
    eventos: Vec<NombreEvento>,
    /// Cómo se llama el asedio de cada lugar.
    sitios: BTreeMap<IdLugar, IdNombreEvento>,
}
#[derive(Debug)]
struct NombreEvento {
    /// Normalizado y sin artículo.
    clave: String,
    /// Para un título: «La guerra del Mar del Viento».
    nombre: String,
    /// Para el medio de una frase: «la guerra del Mar del Viento».
    en_frase: String,
    /// Cómo puede terminar: normalizado, y como está escrito.
    finales: BTreeMap<String, String>,
}
fn con_inicial(s: &str, f: impl Fn(char) -> String) -> String {
    let mut c = s.chars();
    c.next().map_or_else(String::new, |i| f(i) + c.as_str())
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
    /// Un evento en el mundo, con el nombre que le puso quien lo empieza.
    pub fn agregar_evento(&mut self, nombre: &str) {
        let normal = normalizar(nombre);
        if self.evento(&normal).is_some() {
            return;
        }
        let con_articulo = sin_articulo(&normal) != normal;
        self.eventos.push(NombreEvento {
            clave: sin_articulo(&normal).to_owned(),
            nombre: con_inicial(nombre, |c| c.to_uppercase().to_string()),
            en_frase: if con_articulo {
                con_inicial(nombre, |c| c.to_lowercase().to_string())
            } else {
                nombre.to_owned()
            },
            finales: BTreeMap::new(),
        });
    }
    /// El asedio de ese lugar: «El sitio de Nuris».
    pub fn agregar_sitio(&mut self, lugar: IdLugar, nombre: &str) {
        let nombre = format!("El sitio de {nombre}");
        self.agregar_evento(&nombre);
        let Some(id) = self.evento(&normalizar(&nombre)) else {
            return;
        };
        for fin in FinAsedio::TODOS {
            self.agregar_final(id, fin.como());
        }
        self.sitios.insert(lugar, id);
    }
    pub(super) fn sitio(&self, lugar: IdLugar) -> Option<IdNombreEvento> {
        self.sitios.get(&lugar).copied()
    }
    pub fn encargo_de_asediar(&self, lugar: IdLugar) -> Option<Encargo> {
        Some(Encargo::Asediar(lugar, self.sitio(lugar)?))
    }
    /// «asediar Nuris».
    pub fn encargo(&self, e: Encargo) -> String {
        let lugar = |l| self.nombre(ExtremoRelacion::Lugar(l));
        match e {
            Encargo::Viajar(l) => format!("viajar a {}", lugar(l)),
            Encargo::Asediar(l, _) => format!("asediar {}", lugar(l)),
            Encargo::Incendiar(l) => format!("incendiar {}", lugar(l)),
            Encargo::Volver => "volver".into(),
        }
    }
    /// Una forma en que ese evento puede terminar: «con una tregua».
    pub fn agregar_final(&mut self, evento: IdNombreEvento, como: &str) {
        if let Some(e) = evento.indice().and_then(|i| self.eventos.get_mut(i)) {
            e.finales.insert(normalizar(como), como.to_owned());
        }
    }
    /// `s`, ya normalizada.
    pub fn evento(&self, s: &str) -> Option<IdNombreEvento> {
        let s = sin_articulo(s);
        let i = self.eventos.iter().position(|e| e.clave == s)?;
        IdNombreEvento::desde_posicion(i).ok()
    }
    fn datos_evento(&self, id: IdNombreEvento) -> Option<&NombreEvento> {
        self.eventos.get(id.indice()?)
    }
    pub(super) fn finales(&self, id: IdNombreEvento) -> impl Iterator<Item = (&String, &String)> {
        self.datos_evento(id).into_iter().flat_map(|e| &e.finales)
    }
    pub fn nombre_evento(&self, id: IdNombreEvento) -> &str {
        self.datos_evento(id).map_or("algo", |e| &e.nombre)
    }
    pub fn evento_en_frase(&self, id: IdNombreEvento) -> &str {
        self.datos_evento(id).map_or("algo", |e| &e.en_frase)
    }
    /// Como `nombre`, también para un evento en el mundo que ya empezó.
    pub fn nombre_en<'a>(&'a self, mundo: &Mundo, id: ExtremoRelacion) -> &'a str {
        match id {
            ExtremoRelacion::Evento(e) => mundo
                .evento(e)
                .map_or("algo", |e| self.evento_en_frase(e.nombre())),
            id => self.nombre(id),
        }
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
        self.nombres
            .values()
            .chain(self.eventos.iter().map(|e| &e.nombre))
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
