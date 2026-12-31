//! Lee un archivo `.evento`: arma el árbol por el margen de cada línea y lo
//! convierte en instrucciones.
use super::frases::{Lengua, fecha, suma};
use super::nombres::{Nombres, normalizar, parecida};
use super::{Bloque, Busqueda, Clase, Condicion, Cuando, Instruccion as I, Opcion, Ref};
use desert_tiger_core::acciones::intervenciones::ClasePunto;
use std::collections::{BTreeMap, BTreeSet};

/// El error y su línea.
type R<A> = Result<A, (usize, String)>;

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
/// Lo que el formato va a tener y el juego todavía no sabe hacer.
const FUTURO: [&str; 9] = [
    "dado:",
    "tabla:",
    "elige:",
    "dura:",
    "se ve:",
    "un npc lo elige:",
    "ayuda:",
    "complica:",
    "porque:",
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
        let Some(c) = l.trim().strip_prefix('>') else {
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

struct Lector<'a> {
    lengua: Lengua<'a>,
    escenas: Vec<String>,
    codigo: Vec<I>,
    huecos: usize,
    /// Los saltos, con la escena que nombran.
    usadas: BTreeSet<usize>,
    llamadas: BTreeSet<usize>,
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
            if let Some(d) = n.texto.strip_prefix("->") {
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
                while let Some(o) = nodos.get(i).filter(|o| {
                    !o.aparte
                        && !["->", ">", "*", "- "]
                            .iter()
                            .any(|p| o.texto.starts_with(p))
                }) {
                    if self.hablante(o)?.is_some() {
                        break;
                    }
                    self.sin_hijos(o)?;
                    texto.push(' ');
                    texto.push_str(&o.texto);
                    i += 1;
                }
                if texto.trim().is_empty() {
                    return Err((linea, "falta lo que dice".into()));
                }
                let texto = self.lengua.texto(&texto).map_err(|e| (linea, e))?;
                self.codigo.push(I::Decir(quien, texto));
            }
        }
        Ok(sigue)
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
        self.codigo.push(I::Opciones(vec![]));
        let (mut opciones, mut finales, mut libre) = (Vec::new(), Vec::new(), false);
        for n in nodos {
            let texto = n.texto.trim_start_matches('*').trim();
            if texto.is_empty() {
                return Err((n.linea, "la opción no dice nada".into()));
            }
            let mut si = Vec::new();
            let mut cuerpo = Vec::new();
            for h in &n.hijos {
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
            libre |= si.is_empty();
            opciones.push(Opcion {
                texto: self.lengua.texto(texto).map_err(|e| (n.linea, e))?,
                si: (!si.is_empty()).then_some(Condicion::Todas(si)),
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
        self.codigo[lugar] = I::Opciones(opciones);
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
        pasadas: vec![],
    };
    // La cabecera.
    let (mut cuando, mut primero, mut se_repite) = (None, false, false);
    let mut papeles = vec![Busqueda::Fija(Ref::Jugador)];
    let mut condiciones = Vec::new();
    for n in cabecera {
        let v = |k: &str| campo(&n.texto, k);
        let si_o_no = |v: &str| match normalizar(v).as_str() {
            "si" => Ok(true),
            "no" => Ok(false),
            _ => Err((n.linea, "acá va «sí» o «no»".to_owned())),
        };
        if let Some(c) = v("cuando") {
            let c = normalizar(c);
            let c = c.strip_prefix("el jugador ").unwrap_or(&c);
            cuando = Some(if let Some(f) = fecha(c) {
                Cuando::Fecha(f)
            } else if let Some((_, p)) = PUNTOS.iter().find(|(k, _)| *k == c) {
                Cuando::Punto(*p)
            } else {
                return Err((
                    n.linea,
                    format!(
                        "no conozco ese momento. Puede ser una fecha («el 31 de enero de 2025») o uno de estos: {}",
                        PUNTOS.map(|(k, _)| k).join(", ")
                    ),
                ));
            });
        } else if let Some(p) = v("protagonista") {
            papeles[0] = l.lengua.busqueda(p, 0).map_err(|e| (n.linea, e))?;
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
                    "no entiendo «{}». Antes de la primera escena van Cuando, Protagonista, Papeles, Si, Primero y Se repite",
                    n.texto
                ),
            ));
        }
        l.pasadas
            .extend(l.lengua.escenas.drain(..).map(|e| (n.linea, e)));
    }
    let cuando = cuando.ok_or((1, "falta «Cuando: …»".to_owned()))?;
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
    for ins in &mut l.codigo {
        if let I::IrA(e) | I::Hacer(e) = ins {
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
            papeles,
            huecos: l.huecos,
            si: Condicion::Todas(condiciones),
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
