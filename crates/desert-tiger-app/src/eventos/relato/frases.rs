//! La lista cerrada de frases: condiciones, cambios y búsquedas.
use super::nombres::{Nombres, normalizar, parecida};
use super::{
    Busqueda, Cambio, Clase, Comparacion, Condicion, Filtro, Mandado, Marcha, Otro, Parte, Ref,
    Texto, Unidad,
};
use super::{DeAccion, Verbo};
use desert_tiger_core::{
    Caracteristica, ExtremoRelacion, Fecha, FinAsedio, IdNombreEvento, Mes, TipoRelacion as T,
};
use std::collections::BTreeSet;

/// Cada relación con su frase. `@` es «o» u «a»; con `true` se lee al revés.
const RELACIONES: &[(&str, &[(T, bool)])] = &[
    ("desea", &[(T::Desea, false)]),
    ("debe", &[(T::Debe, false)]),
    ("necesita", &[(T::Necesita, false)]),
    ("es llamad@ a", &[(T::EsLlamadoA, false)]),
    ("gobierna", &[(T::Gobierna, false)]),
    ("es enemig@ de", &[(T::EnemigoDe, false)]),
    ("es amig@ de", &[(T::AmigoDe, false)]),
    ("tiene un pacto con", &[(T::PactoCon, false)]),
    ("es prisioner@ de", &[(T::PrisioneroDe, false)]),
    ("esta pres@ de", &[(T::PrisioneroDe, false)]),
    ("tiene pres@ a", &[(T::PrisioneroDe, true)]),
    ("fue liberad@ de", &[(T::LiberadoDe, false)]),
    ("fue salvad@ por", &[(T::SalvadoPor, false)]),
    ("salvo a", &[(T::SalvadoPor, true)]),
    ("tiene tratos con", &[(T::TratosCon, false)]),
    ("comercia con", &[(T::ComerciaCon, false)]),
    ("sirve a", &[(T::Sirviente, false)]),
    ("es guardia de", &[(T::GuardiaDe, false)]),
    ("pertenece a", &[(T::PerteneceA, false)]),
    ("es dueñ@ de", &[(T::PerteneceA, true)]),
    ("es esclav@ de", &[(T::EsclavoDe, false)]),
    ("es am@ de", &[(T::EsclavoDe, true)]),
    ("es hij@ de", &[(T::Padre, false), (T::Madre, false)]),
    ("es padre de", &[(T::Padre, true)]),
    ("es madre de", &[(T::Madre, true)]),
    ("fue matad@ por", &[(T::MatadoPor, false)]),
    ("mato a", &[(T::MatadoPor, true)]),
    ("fue herid@ por", &[(T::HeridoPor, false)]),
    ("hirio a", &[(T::HeridoPor, true)]),
    ("fue incendiad@ por", &[(T::IncendiadoPor, false)]),
    ("incendio a", &[(T::IncendiadoPor, true)]),
    ("incendio", &[(T::IncendiadoPor, true)]),
    ("le teme a", &[(T::LeTemeA, false)]),
    ("sigue la historia de", &[(T::SigueLaHistoriaDe, false)]),
    ("esta conectad@ con", &[(T::Conectado, false)]),
    ("abarca", &[(T::Abarca, false)]),
    ("es el origen de", &[(T::OrigenDe, false)]),
    ("es afluente de", &[(T::AfluenteDe, false)]),
    ("bloquea", &[(T::Bloquea, false)]),
    ("le vende a", &[(T::Vende, false)]),
    ("conoce", &[(T::Conoce, false)]),
    ("es herman@ de leche de", &[(T::HermanoDeLeche, false)]),
    ("ayuda por interes a", &[(T::AyudaInteresada, false)]),
    ("desconfia de", &[(T::DesconfiaDe, false)]),
    ("lucho en", &[(T::LuchoEn, false)]),
    ("ocurre en", &[(T::OcurreEn, false)]),
    ("es parte de", &[(T::ParteDe, false)]),
    ("fue ordenad@ por", &[(T::OrdenadoPor, false)]),
    ("fue llevad@ por", &[(T::ConducidoPor, false)]),
    ("fue defendid@ por", &[(T::DefendidoPor, false)]),
    ("lleva a", &[(T::LlevadoPor, true)]),
    ("lleva", &[(T::LlevadoPor, true)]),
];

pub(super) type R<A> = Result<A, String>;

/// Lo que hay que saber para entender una frase.
pub(super) struct Lengua<'a> {
    pub nombres: &'a Nombres,
    /// El nombre normalizado de cada papel, sin artículo; el 0 es el
    /// protagonista.
    pub papeles: Vec<String>,
    /// Los «para cada» abiertos: «esa persona» y el hueco que ocupa.
    pub abiertos: Vec<(&'static str, usize)>,
    /// Las notas que este bloque puede leer: las suyas y las del mundo.
    pub notas: &'a BTreeSet<String>,
    /// Las escenas nombradas por «ya pasó»; se revisan al final.
    pub escenas: Vec<String>,
}
/// Lo que queda después de la frase, si empieza con ella.
fn tras<'a>(s: &'a str, frase: &str) -> Option<&'a str> {
    let resto = s.strip_prefix(frase)?;
    if resto.is_empty() {
        Some(resto)
    } else {
        resto.strip_prefix(' ')
    }
}
fn tras_variante<'a>(s: &'a str, frase: &str) -> Option<&'a str> {
    tras(s, &frase.replace('@', "o")).or_else(|| tras(s, &frase.replace('@', "a")))
}
fn relacion(s: &str) -> Option<(&'static [(T, bool)], &str)> {
    RELACIONES
        .iter()
        .filter_map(|(f, t)| tras_variante(s, f).map(|r| (*t, r)))
        .filter(|(_, r)| !r.is_empty())
        .min_by_key(|(_, r)| r.len())
}
/// Corta por esa palabra; «o más» y «o menos» no cuentan.
fn cortar(s: &str, palabra: &str) -> Vec<String> {
    let mut partes = vec![String::new()];
    let palabras: Vec<&str> = s.split(' ').collect();
    for (i, p) in palabras.iter().enumerate() {
        let suelta = matches!(palabras.get(i + 1), Some(&"mas" | &"menos"));
        if *p == palabra && !suelta && !partes[partes.len() - 1].is_empty() {
            partes.push(String::new());
        } else if let Some(u) = partes.last_mut() {
            if !u.is_empty() {
                u.push(' ');
            }
            u.push_str(p);
        }
    }
    partes
}
pub(super) fn fecha(s: &str) -> Option<Fecha> {
    const MESES: [&str; 12] = [
        "enero",
        "febrero",
        "marzo",
        "abril",
        "mayo",
        "junio",
        "julio",
        "agosto",
        "septiembre",
        "octubre",
        "noviembre",
        "diciembre",
    ];
    let partes: Vec<&str> = s.strip_prefix("el ").unwrap_or(s).split(' ').collect();
    let [dia, "de", mes, "de", anio] = partes[..] else {
        return None;
    };
    let mes = MESES.iter().position(|m| *m == mes)? + 1;
    Fecha::nueva(
        anio.parse().ok()?,
        Mes::desde_numero(u8::try_from(mes).ok()?).ok()?,
        dia.parse().ok()?,
    )
    .ok()
}
impl Lengua<'_> {
    pub fn referencia(&self, s: &str) -> R<Option<Ref>> {
        let sin = s
            .strip_prefix("el ")
            .or_else(|| s.strip_prefix("la "))
            .unwrap_or(s);
        if let Some((_, i)) = self.abiertos.iter().rev().find(|(n, _)| *n == s) {
            return Ok(Some(Ref::Papel(*i)));
        }
        if let Some(i) = self.papeles.iter().position(|p| p == sin) {
            return Ok(Some(Ref::Papel(i)));
        }
        if sin == "jugador" {
            return Ok(Some(Ref::Jugador));
        }
        if let Some(e) = self.nombres.evento(s) {
            return Ok(Some(Ref::Evento(e)));
        }
        Ok(self.nombres.buscar(s)?.map(Ref::Fijo))
    }
    fn exigir(&self, s: &str) -> R<Ref> {
        self.referencia(s)?.ok_or_else(|| self.desconocido(s))
    }
    pub fn desconocido(&self, s: &str) -> String {
        match parecida(s, self.nombres.todos().chain(&self.papeles)) {
            Some(p) => format!("no conozco a «{s}». ¿Quisiste decir «{p}»?"),
            None => format!("no conozco a «{s}»"),
        }
    }
    fn sujeto<A>(&self, s: &str, f: impl Fn(Ref, &str) -> R<Option<A>>) -> R<Option<A>> {
        // El nombre más largo que sirva: «Compañía de Dahran» antes que
        // «Compañía».
        for (i, _) in s.rmatch_indices(' ') {
            if let Some(r) = self.referencia(&s[..i])?
                && let Some(a) = f(r, &s[i + 1..])?
            {
                return Ok(Some(a));
            }
        }
        Ok(None)
    }
    fn caracteristicas(&self, s: &str) -> Option<Vec<Caracteristica>> {
        if let Some(c) = self.nombres.caracteristica(s) {
            return Some(vec![c]);
        }
        s.split(' ')
            .map(|p| self.nombres.caracteristica(p))
            .collect()
    }
    fn otro(&self, s: &str) -> R<Otro> {
        if let Some(r) = self.referencia(s)? {
            return Ok(Otro::Uno(r));
        }
        if let Some(c) = tras(s, "un")
            .or_else(|| tras(s, "una"))
            .and_then(|r| self.caracteristicas(r))
        {
            return Ok(Otro::Alguno(c));
        }
        Err(self.desconocido(s))
    }

    /// Una condición escrita en una línea. `sujeto`, para las búsquedas:
    /// «alguien que está en Nuris».
    pub fn condicion(&mut self, s: &str, sujeto: Option<Ref>) -> R<Condicion> {
        let s = normalizar(s);
        // Entera primero: un nombre puede llevar una «y» adentro.
        let escenas = self.escenas.len();
        let error = match self.simple(&s, sujeto) {
            // «ya pasó La venta y Nadin es ladrón»: la escena termina antes, si
            // lo que sigue se entiende solo.
            Ok(Some(c))
                if match &c {
                    Condicion::No(c) => matches!(**c, Condicion::YaPaso(_)),
                    c => matches!(c, Condicion::YaPaso(_) | Condicion::Pasaron(..)),
                } && self.sigue_otra(&s, sujeto) =>
            {
                self.escenas.truncate(escenas);
                None
            }
            Ok(Some(c)) => return Ok(c),
            Ok(None) => None,
            Err(e) => Some(e),
        };
        let (o, y) = (cortar(&s, "o"), cortar(&s, "y"));
        if o.len() > 1 && y.len() > 1 {
            return Err(format!(
                "«{s}» mezcla «y» con «o»; separalas en una lista, con «Si todas:» y «alguna:»"
            ));
        }
        let (partes, alguna) = if o.len() > 1 { (o, true) } else { (y, false) };
        if partes.len() == 1 {
            return Err(error.unwrap_or_else(|| self.no_entiendo(&s)));
        }
        let mut condiciones = Vec::new();
        let mut actual = sujeto;
        let mut verbo = None;
        for p in partes {
            // Lo que no se repite viene de la parte anterior: «es ladrón o
            // cerrajero».
            let mut c = self.simple(&p, actual)?;
            if c.is_none()
                && let Some(v) = verbo
            {
                c = self.simple(&format!("{v} {p}"), actual)?;
            }
            condiciones.push(c.ok_or_else(|| self.no_entiendo(&p))?);
            if let Some((r, resto)) = self.sujeto(&p, |r, resto| {
                Ok(self
                    .predicado(r, resto)?
                    .is_some()
                    .then(|| (r, resto.to_owned())))
            })? {
                actual = Some(r);
                verbo = Self::verbo(&resto);
            } else {
                verbo = Self::verbo(&p).or(verbo);
            }
        }
        Ok(if alguna {
            Condicion::Alguna(condiciones)
        } else {
            Condicion::Todas(condiciones)
        })
    }
    fn sigue_otra(&mut self, s: &str, sujeto: Option<Ref>) -> bool {
        let escenas = self.escenas.len();
        let sigue = ["y", "o"].into_iter().any(|corte| {
            let partes = cortar(s, corte);
            partes.len() > 1
                && partes[1..]
                    .iter()
                    .all(|p| matches!(self.simple(p, sujeto), Ok(Some(_))))
        });
        self.escenas.truncate(escenas);
        sigue
    }
    fn verbo(s: &str) -> Option<&'static str> {
        let s = s.strip_prefix("no ").unwrap_or(s);
        ["es", "esta"].into_iter().find(|v| tras(s, v).is_some())
    }
    fn no_entiendo(&self, s: &str) -> String {
        // ¿Está bien el nombre y mal lo demás?
        let ultima = s.rsplit(' ').next().unwrap_or(s);
        match parecida(ultima, self.nombres.todas_las_caracteristicas()) {
            Some(p) if self.nombres.caracteristica(ultima).is_none() => {
                format!("no entiendo «{s}». ¿Quisiste decir «{p}»?")
            }
            _ => format!("no entiendo «{s}»"),
        }
    }
    fn simple(&mut self, s: &str, heredado: Option<Ref>) -> R<Option<Condicion>> {
        if let Some(e) = tras(s, "todavia no paso") {
            self.escenas.push(e.to_owned());
            return Ok(Some(Condicion::No(Box::new(Condicion::YaPaso(
                e.to_owned(),
            )))));
        }
        if let Some(e) = tras(s, "ya paso") {
            self.escenas.push(e.to_owned());
            return Ok(Some(Condicion::YaPaso(e.to_owned())));
        }
        if let Some(r) = tras(s, "pasaron").or_else(|| tras(s, "paso"))
            && let Some((cuanto, e)) = r.split_once(" desde ")
            && let Some((n, unidad)) = cuanto.split_once(' ')
        {
            let (n, unidad) = tiempo(n, unidad)?;
            self.escenas.push(e.to_owned());
            return Ok(Some(Condicion::Pasaron(n, unidad, e.to_owned())));
        }
        for (negada, r) in [(false, tras(s, "anotado")), (true, tras(s, "no anotado"))] {
            if let Some(r) = r {
                let nota = tras(r, "que").unwrap_or(r);
                if !self.notas.contains(nota) {
                    // Puede ser «anotado que X y Z»: se corta afuera.
                    if cortar(nota, "y").len() > 1 || cortar(nota, "o").len() > 1 {
                        return Ok(None);
                    }
                    return Err(match parecida(nota, self.notas) {
                        Some(p) => {
                            format!("nadie anota «{nota}». ¿Quisiste decir «{p}»?")
                        }
                        None => format!("nadie anota «{nota}»"),
                    });
                }
                let c = Condicion::Anotado(nota.to_owned());
                return Ok(Some(if negada {
                    Condicion::No(Box::new(c))
                } else {
                    c
                }));
            }
        }
        if let Some(f) = tras(s, "es antes de").and_then(fecha) {
            return Ok(Some(Condicion::Antes(f)));
        }
        if let Some(f) = tras(s, "es despues de").and_then(fecha) {
            return Ok(Some(Condicion::Despues(f)));
        }
        if let Some((nota, n)) = s.rsplit_once(" es ") {
            let (n, comparacion) = if let Some(n) = n.strip_suffix(" o mas") {
                (n, Comparacion::OMas)
            } else if let Some(n) = n.strip_suffix(" o menos") {
                (n, Comparacion::OMenos)
            } else {
                (n, Comparacion::Igual)
            };
            if let Ok(n) = n.parse() {
                if !self.notas.contains(nota) {
                    return Err(format!("nadie le suma nada a «{nota}»"));
                }
                return Ok(Some(Condicion::Contador(nota.to_owned(), comparacion, n)));
            }
        }
        if let Some(c) = self.sujeto(s, |r, resto| self.predicado(r, resto))? {
            return Ok(Some(c));
        }
        match heredado {
            Some(r) => self.predicado(r, s),
            None => Ok(None),
        }
    }
    /// «empezó», «sigue», «terminó», «terminó con una tregua».
    fn marcha(&self, e: IdNombreEvento, s: &str) -> R<Option<Marcha>> {
        Ok(Some(match s {
            "empezo" => Marcha::Empezo,
            "sigue" => Marcha::Sigue,
            "termino" => Marcha::Termino(None),
            s => {
                let Some(como) = tras(s, "termino") else {
                    return Ok(None);
                };
                if self.nombres.finales(e).all(|(k, _)| k != como) {
                    // Puede ser «terminó y Miraz está vivo»: se corta afuera.
                    if cortar(como, "y").len() > 1 || como.starts_with(['y', 'o']) {
                        return Ok(None);
                    }
                    let nombre = self.nombres.evento_en_frase(e);
                    return Err(match parecida(como, self.nombres.finales(e).map(|f| f.1)) {
                        Some(p) => {
                            format!("{nombre} nunca termina «{como}». ¿Quisiste decir «{p}»?")
                        }
                        None => format!("{nombre} nunca termina «{como}»"),
                    });
                }
                Marcha::Termino(Some(como.to_owned()))
            }
        }))
    }
    fn predicado(&self, a: Ref, s: &str) -> R<Option<Condicion>> {
        if let Some(r) = tras(s, "no") {
            return Ok(self.predicado(a, r)?.map(|c| Condicion::No(Box::new(c))));
        }
        if let Ref::Evento(e) = a
            && let Some(m) = self.marcha(e, s)?
        {
            return Ok(Some(Condicion::Evento(e, m)));
        }
        let muerto = || {
            Caracteristica::nueva("muerto".into())
                .map(|c| Condicion::Es(a, c))
                .map_err(|e| e.to_string())
        };
        match s {
            "esta vivo" | "esta viva" => return Ok(Some(Condicion::No(Box::new(muerto()?)))),
            "esta muerto" | "esta muerta" => return Ok(Some(muerto()?)),
            "esta preso" | "esta presa" => return Ok(Some(Condicion::Preso(a))),
            "esta libre" => {
                return Ok(Some(Condicion::No(Box::new(Condicion::Preso(a)))));
            }
            "es el jugador" | "es la jugadora" => return Ok(Some(Condicion::EsJugador(a))),
            "va en el grupo" => return Ok(Some(Condicion::Grupo(a, Ref::Papel(0)))),
            _ if s.starts_with("encabeza la ") => {
                let c = self.compania(&s["encabeza ".len()..])?;
                return Ok(Some(Condicion::Lleva(a, c)));
            }
            "encabeza un grupo" => return Ok(Some(Condicion::Encabeza(a))),
            _ => {}
        }
        if let Some(r) = tras(s, "va en el grupo de").or_else(|| tras(s, "va con")) {
            return Ok(Some(Condicion::Grupo(a, self.exigir(r)?)));
        }
        if let Some(clases) = tras(s, "lleva").and_then(|r| self.nombres.con_equipo(r)) {
            // A un preso y a un esclavo les sacaron lo que llevaban.
            let sin_nada = Condicion::Alguna(vec![
                Condicion::Preso(a),
                Condicion::Relacion(a, vec![(T::EsclavoDe, false)], Otro::Alguno(vec![])),
            ]);
            return Ok(Some(Condicion::Todas(vec![
                Condicion::No(Box::new(sin_nada)),
                Condicion::Alguna(clases.iter().map(|c| Condicion::Es(a, c.clone())).collect()),
            ])));
        }
        // «es guardia de ciudad» es una clase, no una relación.
        if let Some(c) = tras(s, "es").and_then(|r| self.nombres.caracteristica(r)) {
            return Ok(Some(Condicion::Es(a, c)));
        }
        if let Some((tipos, r)) = relacion(s) {
            return Ok(Some(Condicion::Relacion(a, tipos.to_vec(), self.otro(r)?)));
        }
        if let Some(r) = tras_variante(s, "es herman@ de") {
            return Ok(Some(Condicion::Hermano(a, self.exigir(r)?)));
        }
        if s == "tiene una orden" {
            return Ok(Some(Condicion::ConOrden(a, None)));
        }
        if let Some(r) = tras(s, "tiene orden de") {
            return Ok(self.mandado(r)?.map(|m| Condicion::ConOrden(a, Some(m))));
        }
        if let Some(r) = tras(s, "esta en camino") {
            let a_donde = match tras(r, "a") {
                Some(l) => Some(self.exigir(l)?),
                None if r.is_empty() => None,
                None => return Ok(None),
            };
            return Ok(Some(Condicion::EnCamino(a, a_donde)));
        }
        if let Some(r) = tras(s, "esta en") {
            // «en un lugar civilizado»: cualquiera que sea así.
            if let Some(c) = tras(r, "un lugar").and_then(|r| self.caracteristicas(r)) {
                return Ok(Some(Condicion::En(a, Otro::Alguno(c))));
            }
            return Ok(Some(Condicion::En(a, Otro::Uno(self.exigir(r)?))));
        }
        for v in ["es", "esta"] {
            if let Some(r) = tras(s, v) {
                let r = tras(r, "un").or_else(|| tras(r, "una")).unwrap_or(r);
                if let Some(c) = self.caracteristicas(r) {
                    let mut c: Vec<_> = c.into_iter().map(|c| Condicion::Es(a, c)).collect();
                    return Ok(if c.len() == 1 {
                        c.pop()
                    } else {
                        Some(Condicion::Todas(c))
                    });
                }
            }
        }
        if let Some(b) = tras(s, "es") {
            return Ok(self.referencia(b)?.map(|b| Condicion::Mismo(a, b)));
        }
        Ok(None)
    }

    /// «Zulema», «quien mató a Fafnir», «alguien que está en Nuris».
    pub fn busqueda(&mut self, s: &str, papel: usize) -> R<Busqueda> {
        let s = normalizar(s);
        if let Some(r) = self.referencia(&s)? {
            if r == Ref::Papel(papel) {
                return Err("un papel no puede buscarse a sí mismo".into());
            }
            return Ok(Busqueda::Fija(r));
        }
        for (frase, clase, vivos) in [
            ("alguien que", Clase::Persona, true),
            ("quien", Clase::Persona, false),
            ("el que", Clase::Persona, false),
            ("la que", Clase::Persona, false),
            ("un lugar que", Clase::Lugar, false),
            ("el lugar que", Clase::Lugar, false),
            ("un objeto que", Clase::Objeto, false),
            ("el objeto que", Clase::Objeto, false),
        ] {
            if let Some(r) = tras(&s, frase) {
                return self.filtro(r, clase, vivos, papel).map(Busqueda::Que);
            }
        }
        if let Some(r) = tras(&s, "alguien") {
            return self
                .filtro(&format!("esta {r}"), Clase::Persona, true, papel)
                .map(Busqueda::Que);
        }
        for (frase, predicado) in [
            ("el padre de", "es padre de"),
            ("la madre de", "es madre de"),
            ("el dueño de", "es dueño de"),
            ("la dueña de", "es dueña de"),
        ] {
            if let Some(r) = tras(&s, frase) {
                return self
                    .filtro(&format!("{predicado} {r}"), Clase::Persona, false, papel)
                    .map(Busqueda::Que);
            }
        }
        Err(self.desconocido(&s))
    }
    pub fn filtro(&mut self, s: &str, clase: Clase, vivos: bool, papel: usize) -> R<Filtro> {
        let condicion = self.condicion(s, Some(Ref::Papel(papel)))?;
        let menciona = s
            .split(' ')
            .any(|p| matches!(p, "muerto" | "muerta" | "matado" | "matada"));
        Ok(Filtro {
            clase,
            papel,
            condicion,
            vivos: vivos && !menciona,
        })
    }

    /// «alguien rescata a Tamin», «Miraz está por viajar a Zarabad», «alguien no
    /// logra robar Cofre de Darun». Devuelve quién, si dice alguien en
    /// particular, y qué hace. `papel` es dónde queda sobre quién fue.
    pub fn accion(&self, s: &str, papel: usize) -> R<Option<(Option<Ref>, DeAccion)>> {
        use super::ParteAccion::{EnCurso, Fallida, Lograda, PorHacer};
        // «no cumple» primero: la otra está adentro.
        for (frase, parte) in [
            (" recibe una orden", PorHacer),
            (" no cumple una orden", Fallida),
            (" cumple una orden", Lograda),
        ] {
            let Some((quien, resto)) = s.split_once(frase) else {
                continue;
            };
            let objetivo = match resto {
                "" | " de alguien" => None,
                r => Some(
                    self.exigir(tras(r.trim(), "de").ok_or("se escribe «recibe una orden de …»")?)?,
                ),
            };
            let quien = match quien {
                "alguien" => None,
                q => Some(self.exigir(q)?),
            };
            let verbo = Verbo::Cumplir;
            return Ok(Some((
                quien,
                DeAccion {
                    verbo,
                    parte,
                    objetivo,
                    quien: None,
                    papel,
                },
            )));
        }
        for (hecho, infinitivo, verbo) in [
            ("viaja a", "viajar a", Verbo::Viajar),
            ("llega a", "llegar a", Verbo::Viajar),
            ("viaja", "viajar", Verbo::Viajar),
            ("ataca a", "atacar a", Verbo::Atacar),
            ("ataca", "atacar", Verbo::Atacar),
            ("rescata a", "rescatar a", Verbo::Rescatar),
            ("rescata", "rescatar", Verbo::Rescatar),
            ("roba", "robar", Verbo::Robar),
            ("acampa en", "acampar en", Verbo::Acampar),
            ("acampa", "acampar", Verbo::Acampar),
            ("asedia", "asediar", Verbo::Asediar),
            ("toma", "tomar", Verbo::Tomar),
            ("incendia", "incendiar", Verbo::Incendiar),
        ] {
            for (frase, parte) in [
                (format!(" esta por {infinitivo}"), PorHacer),
                (format!(" no logra {infinitivo}"), Fallida),
                (" sigue asediando".to_owned(), EnCurso),
                (format!(" {hecho}"), Lograda),
            ] {
                if (verbo == Verbo::Asediar && parte == Fallida)
                    || (verbo != Verbo::Asediar && parte == EnCurso)
                {
                    continue;
                }
                let Some(i) = s.find(&frase) else {
                    continue;
                };
                let (quien, resto) = (&s[..i], &s[i + frase.len()..]);
                if !resto.is_empty() && !resto.starts_with(' ') {
                    continue;
                }
                let quien = match quien {
                    "alguien" => None,
                    q => Some(self.exigir(q)?),
                };
                let objetivo = match resto.trim() {
                    "" | "alguien" | "algo" | "algun lugar" => None,
                    r => Some(self.exigir(r)?),
                };
                let sirve = match (verbo, objetivo) {
                    (
                        Verbo::Viajar
                        | Verbo::Acampar
                        | Verbo::Asediar
                        | Verbo::Tomar
                        | Verbo::Incendiar,
                        Some(Ref::Fijo(o)),
                    ) => {
                        matches!(o, ExtremoRelacion::Lugar(_))
                    }
                    (Verbo::Robar, Some(Ref::Fijo(o))) => matches!(o, ExtremoRelacion::Objeto(_)),
                    (
                        Verbo::Robar
                        | Verbo::Viajar
                        | Verbo::Acampar
                        | Verbo::Asediar
                        | Verbo::Tomar
                        | Verbo::Incendiar,
                        Some(_),
                    ) => false,
                    (_, Some(Ref::Evento(_))) => false,
                    (_, Some(Ref::Fijo(o))) => matches!(o, ExtremoRelacion::Actor(_)),
                    _ => true,
                };
                if !sirve {
                    return Err(format!("«{}»: eso no se puede {infinitivo}", resto.trim()));
                }
                return Ok(Some((
                    quien,
                    DeAccion {
                        verbo,
                        parte,
                        objetivo,
                        quien: None,
                        papel,
                    },
                )));
            }
        }
        Ok(None)
    }

    /// Lo que va después de `>`.
    pub fn cambio(&mut self, original: &str) -> R<Cambio> {
        let s = normalizar(original);
        for (frase, mundo) in [("anotar:", false), ("anotar en el mundo:", true)] {
            if let Some(nota) = tras(&s, frase) {
                return Ok(Cambio::Anotar {
                    mundo,
                    nota: nota.to_owned(),
                });
            }
        }
        if let Some(nota) = tras(&s, "borrar:") {
            if !self.notas.contains(nota) {
                return Err(format!("nadie anota «{nota}»"));
            }
            return Ok(Cambio::Borrar(nota.to_owned()));
        }
        if let Some((mundo, nota, n)) = suma(&s)? {
            return Ok(Cambio::Sumar { mundo, nota, n });
        }
        match s.as_str() {
            "la accion no ocurre" => return Ok(Cambio::Impedir),
            "la historia termina" => return Ok(Cambio::Terminar(false)),
            "el jugador gana" | "el jugador gano" => return Ok(Cambio::Terminar(true)),
            _ => {}
        }
        if let Some(r) = tras(&s, "la historia sigue con") {
            return Ok(Cambio::Seguir(self.exigir(r)?));
        }
        if let Some(r) = tras(&s, "el grupo de") {
            for (medio, entra) in [(" entra en ", true), (" sale de ", false)] {
                if let Some((a, b)) = r.split_once(medio) {
                    let (a, b) = (self.exigir(a)?, self.compania(b)?);
                    return Ok(if entra {
                        Cambio::GrupoEntra(a, b)
                    } else {
                        Cambio::GrupoSale(a, b)
                    });
                }
            }
        }
        self.sujeto(&s, |a, resto| self.cambio_de(a, resto))?
            .ok_or_else(|| {
                let primera = s.split(' ').next().unwrap_or(&s);
                match self.referencia(primera) {
                    Ok(None) if parecida(primera, self.nombres.todos()).is_some() => {
                        self.desconocido(primera)
                    }
                    _ => self.no_entiendo(&s),
                }
            })
    }
    /// «viajar a Nuris», «asediar Nuris», «volver».
    fn mandado(&self, s: &str) -> R<Option<Mandado>> {
        if s == "volver" {
            return Ok(Some(Mandado::Volver));
        }
        for (frase, crear) in [
            ("viajar a", Mandado::Viajar as fn(Ref) -> Mandado),
            ("asediar a", Mandado::Asediar),
            ("asediar", Mandado::Asediar),
            ("incendiar", Mandado::Incendiar),
        ] {
            if let Some(l) = tras(s, frase) {
                let r = self.exigir(l)?;
                if !matches!(r, Ref::Fijo(ExtremoRelacion::Lugar(_)) | Ref::Papel(_)) {
                    return Err(format!("«{l}» no es un lugar"));
                }
                return Ok(Some(crear(r)));
            }
        }
        Ok(None)
    }
    fn compania(&self, s: &str) -> R<Ref> {
        match self.exigir(s)? {
            r @ (Ref::Fijo(ExtremoRelacion::Colectivo(_)) | Ref::Papel(_)) => Ok(r),
            _ => Err(format!("«{s}» no es una compañía")),
        }
    }
    fn cambio_de(&self, a: Ref, s: &str) -> R<Option<Cambio>> {
        if let Ref::Evento(e) = a {
            if s == "empieza" {
                return Ok(Some(Cambio::EmpezarEvento(e)));
            }
            if let Some(como) = tras(s, "termina") {
                let como = self.nombres.finales(e).find(|(k, _)| *k == como);
                return Ok(Some(Cambio::TerminarEvento(e, como.map(|c| c.1.clone()))));
            }
        }
        // «ya no es», «deja de ser», «pasa a ser» y «queda» dicen lo mismo que
        // la condición, con el cambio.
        let (s, crear) = if let Some(r) = tras(s, "ya no") {
            (r.to_owned(), false)
        } else if let Some(r) = tras(s, "deja de ser") {
            (format!("es {r}"), false)
        } else if let Some(r) = tras(s, "deja de estar") {
            (format!("esta {r}"), false)
        } else if let Some(r) = tras(s, "pasa a ser") {
            (format!("es {r}"), true)
        } else if let Some(r) = tras(s, "queda") {
            (format!("esta {r}"), true)
        } else {
            (s.to_owned(), true)
        };
        let s = s.as_str();
        if matches!(s, "esta libre") && crear || matches!(s, "esta preso" | "esta presa") && !crear
        {
            return Ok(Some(Cambio::Liberar(a, false)));
        }
        if crear {
            if s == "se escapa" {
                return Ok(Some(Cambio::Liberar(a, true)));
            }
            for (frase, queda, tipo) in [
                ("mata a", "muerto", T::MatadoPor),
                ("hiere a", "herido", T::HeridoPor),
                ("incendia a", "incendiado", T::IncendiadoPor),
                ("incendia", "incendiado", T::IncendiadoPor),
            ] {
                if let Some(b) = tras(s, frase) {
                    return Ok(Some(Cambio::Hacer(a, self.exigir(b)?, queda, tipo)));
                }
            }
            if let Some(b) = tras(s, "rescata a") {
                return Ok(Some(Cambio::Rescatar(a, self.exigir(b)?)));
            }
            if s == "deja el grupo" {
                return Ok(Some(Cambio::DejarGrupo(a)));
            }
            if let Some(b) = tras(s, "se suma a el grupo de") {
                return Ok(Some(Cambio::Unir(a, self.exigir(b)?)));
            }
            if s == "se suma a el grupo" {
                return Ok(Some(Cambio::Unir(a, Ref::Papel(0))));
            }
            if let Some(b) = tras(s, "viaja a") {
                let destino = self.exigir(b)?;
                let sirve = matches!(
                    destino,
                    Ref::Fijo(ExtremoRelacion::Lugar(_)) | Ref::Papel(_)
                ) && matches!(
                    a,
                    Ref::Fijo(ExtremoRelacion::Actor(_) | ExtremoRelacion::Colectivo(_))
                        | Ref::Papel(_)
                );
                if !sirve {
                    return Err(format!(
                        "«{s}»: viaja una persona o una compañía, a un lugar; el viaje del \
                         jugador lo decide él"
                    ));
                }
                return Ok(Some(Cambio::Viajar(a, destino)));
            }
            if let Some(r) = tras(s, "le ordena a") {
                for corte in [" viajar a ", " asediar ", " incendiar ", " volver"] {
                    if let Some(i) = r.find(corte)
                        && let Some(m) = self.mandado(&r[i + 1..])?
                    {
                        return Ok(Some(Cambio::Ordenar(a, self.exigir(&r[..i])?, m)));
                    }
                }
                return Err(
                    "se puede ordenar «viajar a …», «asediar …», «incendiar …» o «volver»".into(),
                );
            }
            if let Some(b) = tras(s, "asedia") {
                return Ok(Some(Cambio::Asediar(a, self.exigir(b)?)));
            }
            if let Some(b) = tras(s, "cae en manos de") {
                return Ok(Some(Cambio::CambiarDeManos(a, self.exigir(b)?)));
            }
            for (frase, fin) in [
                ("cae", FinAsedio::Tomada),
                ("se rinde", FinAsedio::Rendida),
                ("levanta el asedio", FinAsedio::Resiste),
            ] {
                if s == frase {
                    return Ok(Some(Cambio::DecidirAsedio(a, fin)));
                }
            }
            if let Some(b) = tras(s, "aparece en").or_else(|| tras(s, "aparece junto a")) {
                return Ok(Some(Cambio::Aparecer(a, self.exigir(b)?)));
            }
            if let Some(b) = tras(s, "se lleva a").or_else(|| tras(s, "se lleva")) {
                return Ok(Some(Cambio::Llevar(a, self.exigir(b)?)));
            }
            if let Some(b) = tras(s, "entra en") {
                return Ok(Some(Cambio::Entrar(a, self.compania(b)?)));
            }
            if let Some(b) = tras(s, "sale de") {
                return Ok(Some(Cambio::Salir(a, self.compania(b)?)));
            }
            if let Some(b) = tras(s, "encabeza") {
                return Ok(Some(Cambio::Encabezar(a, self.compania(b)?)));
            }
        }
        // «Zarabad le vende cerveza a Nuris».
        if let Some(r) = tras(s, "le vende")
            && let Some((m, b)) = r.split_once(" a ")
            && !m.is_empty()
        {
            let b = self.exigir(b)?;
            return Ok(Some(Cambio::Relacion(
                T::Vende,
                a,
                b,
                Some(m.to_owned()),
                crear,
            )));
        }
        if let Some((tipos, r)) = relacion(s) {
            let Otro::Uno(b) = self.otro(r)? else {
                return Err(format!("hay que decir cuál: «{r}»"));
            };
            let &[(tipo, inversa)] = tipos else {
                return Err(format!("«{s}»: eso no cambia durante la partida"));
            };
            let (o, d) = if inversa { (b, a) } else { (a, b) };
            return Ok(Some(match (tipo, crear) {
                (T::PrisioneroDe, true) => Cambio::Apresar(o, d),
                (T::EsclavoDe, true) => Cambio::Esclavizar(o, d),
                (T::PrisioneroDe | T::EsclavoDe, false) => Cambio::Liberar(o, false),
                (T::Conoce, true) => Cambio::Conocer(o, d),
                (T::LlevadoPor, true) => Cambio::Llevar(d, o),
                (T::Vende, true) => {
                    return Err("falta decir qué vende: «Zarabad le vende cerveza a Nuris»".into());
                }
                (t, _) if t.cambia_por_evento() => Cambio::Relacion(t, o, d, None, crear),
                _ => return Err(format!("«{s}»: eso un evento no lo puede cambiar")),
            }));
        }
        for v in ["es", "esta"] {
            if let Some(r) = tras(s, v)
                && let Some(c) = self.nombres.caracteristica(r)
            {
                return Ok(Some(Cambio::Caracteristica(a, c, crear)));
            }
        }
        Ok(None)
    }

    /// Un texto con `{nombres}`.
    pub fn texto(&self, s: &str) -> R<Texto> {
        let mut partes = Vec::new();
        let mut resto = s;
        while let Some(i) = resto.find('{') {
            let fin = resto[i..].find('}').ok_or("falta cerrar una llave «}»")? + i;
            if i > 0 {
                partes.push(Parte::Fija(resto[..i].to_owned()));
            }
            partes.push(match normalizar(&resto[i + 1..fin]).as_str() {
                "la orden" => Parte::Orden,
                nombre => Parte::Nombre(self.exigir(nombre)?),
            });
            resto = &resto[fin + 1..];
        }
        if !resto.is_empty() {
            partes.push(Parte::Fija(resto.to_owned()));
        }
        Ok(partes)
    }
}
/// «20 días», «un mes».
pub(super) fn tiempo(n: &str, unidad: &str) -> R<(i64, Unidad)> {
    let n = if matches!(n, "un" | "una") {
        1
    } else {
        n.parse().map_err(|_| format!("«{n}» no es un número"))?
    };
    let unidad = match unidad {
        "dia" | "dias" => Unidad::Dias,
        "semana" | "semanas" => Unidad::Semanas,
        "mes" | "meses" => Unidad::Meses,
        "año" | "años" => Unidad::Anios,
        _ => return Err(format!("«{unidad}» no es una medida de tiempo")),
    };
    Ok((n, unidad))
}
/// `sumar 1 a sospecha`, `restar 2 en el mundo a sospecha`.
pub(super) fn suma(s: &str) -> R<Option<(bool, String, i64)>> {
    let (r, signo) = if let Some(r) = tras(s, "sumar") {
        (r, 1)
    } else if let Some(r) = tras(s, "restar") {
        (r, -1)
    } else {
        return Ok(None);
    };
    let (n, r) = r.split_once(' ').ok_or("falta decir a qué se suma")?;
    let n: i32 = n.parse().map_err(|_| format!("«{n}» no es un número"))?;
    let (mundo, r) = match tras(r, "en el mundo") {
        Some(r) => (true, r),
        None => (false, r),
    };
    let nota = tras(r, "a").ok_or("se escribe «sumar 1 a …»")?;
    Ok(Some((mundo, nota.to_owned(), signo * i64::from(n))))
}
