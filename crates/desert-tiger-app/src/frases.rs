//! Las frases de la preparación antes del combate (contrato 21, §9) y los
//! términos con que se tratan los personajes (contrato 24, §4 y §5). Viven
//! en `preparacion.ron` y `terminos.ron`, para cambiarlas sin tocar el
//! código. Cada entrada tiene condiciones que se cumplen todas, a
//! rajatabla, y líneas con quién las dice.
use desert_tiger_core::encuentros::{Color, Personalidad};
use desert_tiger_core::{IdActor, TipoRelacion};
use serde::Deserialize;

/// Los momentos que existen. Una frase con otro momento es un error del
/// contenido.
pub(crate) const MOMENTOS: &[&str] = &[
    "planteo",
    "espiaVolvio",
    "vigias.si",
    "vigias.no",
    "meterAlGrupo.si",
    "meterAlGrupo.no",
    "formaDeEntrar.si",
    "entradas.no",
    "entradaEspecial.si",
    "guardias.si",
    "guardias.no",
    "rondas.si",
    "puertaConLlave.si",
    "objetivo.si",
    "objetivo.no",
    "pista.requisito",
    "pista.puertaConLlave",
    "hora",
    "hora.aviso",
    "hora.pregunta",
    "carga",
    "sinPlan",
    "sinPlan.pregunta",
    "globo.basico",
    "globo.escondido",
    "globo.carga",
    "globo.retirarse",
    "globo.porDonde",
    "globo.armadura.comoSiempre",
    "globo.armadura.pesada",
    "globo.armadura.ligera",
    "globo.armadura.ninguna",
    "globo.armas.comoSiempre",
    "globo.armas.livianas",
    "globo.armas.grandes",
    "globo.mazas.deSiempre",
    "globo.mazas.mazas",
    "globo.mazas.hachas",
    "globo.distancia.comoSiempre",
    "globo.distancia.con",
    "retirarse.pregunta",
];

/// Los momentos que solo tienen comentarios (contrato 24, §6): después de
/// que el jugador dice el plan, y después de que anochece.
pub(crate) const MOMENTOS_DE_COMENTARIOS: &[&str] =
    &["plan.directo", "plan.escondido", "plan.carga", "anochece"];

/// Un papel: quién dice una línea o de quién habla una condición.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Papel {
    Espia,
    Lider,
    /// El personaje del jugador: sus líneas van en su globo.
    Jugador,
    /// Alguien del grupo que no es el espía, ni el líder, ni el jugador.
    /// `Uno` y `Otro` son siempre personas distintas.
    Uno,
    Otro,
    /// En los términos: el que habla y a quién.
    Habla,
    A,
}

impl Papel {
    fn de(nombre: &str, en_terminos: bool) -> Result<Self, String> {
        match (nombre, en_terminos) {
            ("espia", false) => Ok(Self::Espia),
            ("lider", false) => Ok(Self::Lider),
            ("jugador", false) => Ok(Self::Jugador),
            ("uno", false) => Ok(Self::Uno),
            ("otro", false) => Ok(Self::Otro),
            ("habla", true) => Ok(Self::Habla),
            ("a", true) => Ok(Self::A),
            (_, false) => Err(format!(
                "papel «{nombre}»: es espia, lider, jugador, uno u otro"
            )),
            (_, true) => Err(format!("papel «{nombre}»: es habla o a")),
        }
    }
}

/// Una condición (contrato 24, §4.3).
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Condicion {
    Tiene(Papel, String),
    NoTiene(Papel, String),
    Color(Papel, Color),
    /// Que su personalidad no tenga ese color.
    SinColor(Papel, Color),
    Relacion(Papel, TipoRelacion, Papel),
    ConHonor(Papel),
    DeUsted(Papel, Papel),
    EnLaCiudad,
    EnElCampo,
}

impl Condicion {
    fn papeles(&self) -> Vec<Papel> {
        match self {
            Self::Tiene(p, _)
            | Self::NoTiene(p, _)
            | Self::Color(p, _)
            | Self::SinColor(p, _)
            | Self::ConHonor(p) => {
                vec![*p]
            }
            Self::Relacion(a, _, b) | Self::DeUsted(a, b) => vec![*a, *b],
            Self::EnLaCiudad | Self::EnElCampo => vec![],
        }
    }
}

#[derive(Deserialize)]
pub(crate) enum ColorDto {
    Blanco,
    Azul,
    Negro,
    Rojo,
    Verde,
}

impl ColorDto {
    pub(crate) fn color(&self) -> Color {
        match self {
            Self::Blanco => Color::Blanco,
            Self::Azul => Color::Azul,
            Self::Negro => Color::Negro,
            Self::Rojo => Color::Rojo,
            Self::Verde => Color::Verde,
        }
    }
}

#[derive(Deserialize)]
enum CondicionDto {
    Tiene(String, String),
    NoTiene(String, String),
    Color(String, ColorDto),
    SinColor(String, ColorDto),
    Relacion(String, String, String),
    ConHonor(String),
    DeUsted(String, String),
    EnLaCiudad,
    EnElCampo,
}

impl CondicionDto {
    fn validar(self, en_terminos: bool) -> Result<Condicion, String> {
        let p = |n: &str| Papel::de(n, en_terminos);
        Ok(match self {
            Self::Tiene(a, c) => Condicion::Tiene(p(&a)?, c),
            Self::NoTiene(a, c) => Condicion::NoTiene(p(&a)?, c),
            Self::Color(a, c) => Condicion::Color(p(&a)?, c.color()),
            Self::SinColor(a, c) => Condicion::SinColor(p(&a)?, c.color()),
            Self::Relacion(a, t, b) => Condicion::Relacion(
                p(&a)?,
                TipoRelacion::por_nombre(&t).ok_or(format!("relación «{t}» desconocida"))?,
                p(&b)?,
            ),
            Self::ConHonor(a) => Condicion::ConHonor(p(&a)?),
            Self::DeUsted(_, _) if en_terminos => {
                return Err("DeUsted no va en los términos".into());
            }
            Self::DeUsted(a, b) => Condicion::DeUsted(p(&a)?, p(&b)?),
            Self::EnLaCiudad => Condicion::EnLaCiudad,
            Self::EnElCampo => Condicion::EnElCampo,
        })
    }
}

fn condiciones(si: Vec<CondicionDto>, en_terminos: bool) -> Result<Vec<Condicion>, String> {
    si.into_iter().map(|c| c.validar(en_terminos)).collect()
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EntradaDto {
    momento: String,
    #[serde(default)]
    si: Vec<CondicionDto>,
    lineas: Vec<(String, String)>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FrasesDto {
    frases: Vec<EntradaDto>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TratoDto {
    #[serde(default)]
    si: Vec<CondicionDto>,
    texto: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RegistroDto {
    #[serde(default)]
    si: Vec<CondicionDto>,
    usted: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TerminosDto {
    #[serde(default)]
    tratos: Vec<TratoDto>,
    #[serde(default)]
    registros: Vec<RegistroDto>,
}

/// Una línea: quién la dice y qué dice.
#[derive(Clone, Debug)]
pub(crate) struct Linea {
    pub quien: Papel,
    pub texto: String,
}

/// Una entrada: sus condiciones y sus líneas, que se dicen en orden.
#[derive(Clone, Debug)]
pub(crate) struct Entrada {
    pub momento: String,
    /// Un comentario (de la carpeta `comentarios/`), no una frase de la
    /// reunión: cuenta en la economía.
    pub comentario: bool,
    pub si: Vec<Condicion>,
    pub lineas: Vec<Linea>,
}

impl Entrada {
    fn usa(&self, papel: Papel) -> bool {
        self.lineas.iter().any(|l| l.quien == papel)
            || self.si.iter().any(|c| c.papeles().contains(&papel))
            || self.lineas.iter().any(|l| {
                huecos_con_papel(&l.texto)
                    .iter()
                    .any(|(_, p)| Papel::de(p, false).ok() == Some(papel))
            })
    }
}

/// Lo que se sabe de cada uno para las condiciones.
pub(crate) trait Hechos {
    fn tiene(&self, a: IdActor, clave: &str) -> bool;
    fn colores(&self, a: IdActor) -> Personalidad;
    /// Si `de` tiene esa relación con `a`, o al revés si es simétrica.
    fn relacion(&self, de: IdActor, tipo: TipoRelacion, a: IdActor) -> bool;
    fn honor(&self, a: IdActor) -> bool;
    fn en_la_ciudad(&self) -> bool;
}

/// Quién es quién en la escena. `libres`: los del grupo que no son el espía,
/// ni el líder, ni el jugador, en orden.
#[derive(Clone, Debug)]
pub(crate) struct Elenco {
    pub espia: Option<IdActor>,
    pub lider: Option<IdActor>,
    pub jugador: IdActor,
    pub libres: Vec<IdActor>,
}

/// A quién le tocó cada papel.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct Reparto {
    espia: Option<IdActor>,
    lider: Option<IdActor>,
    jugador: Option<IdActor>,
    uno: Option<IdActor>,
    otro: Option<IdActor>,
    habla: Option<IdActor>,
    a: Option<IdActor>,
}

impl Reparto {
    pub(crate) fn de(&self, papel: Papel) -> Option<IdActor> {
        match papel {
            Papel::Espia => self.espia,
            Papel::Lider => self.lider,
            Papel::Jugador => self.jugador,
            Papel::Uno => self.uno,
            Papel::Otro => self.otro,
            Papel::Habla => self.habla,
            Papel::A => self.a,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct CatalogoFrases {
    entradas: Vec<Entrada>,
    tratos: Vec<(Vec<Condicion>, String)>,
    registros: Vec<(Vec<Condicion>, bool)>,
}

/// Los huecos `{nombre:papel}` y `{trato:papel}` de un texto.
fn huecos_con_papel(texto: &str) -> Vec<(&str, &str)> {
    let mut v = vec![];
    let mut resto = texto;
    while let Some(i) = resto.find('{') {
        resto = &resto[i + 1..];
        let Some(j) = resto.find('}') else { break };
        if let Some((k, p)) = resto[..j].split_once(':') {
            v.push((k, p));
        }
        resto = &resto[j + 1..];
    }
    v
}

impl CatalogoFrases {
    pub(crate) fn de_texto(texto: &str) -> Result<Self, String> {
        Ok(Self {
            entradas: Self::leer("preparacion.ron", texto, false)?,
            ..Self::default()
        })
    }
    /// Suma los comentarios de un archivo de `comentarios/` (contrato 24,
    /// §4.6).
    pub(crate) fn con_comentarios(&mut self, archivo: &str, texto: &str) -> Result<(), String> {
        let nuevas = Self::leer(&format!("comentarios/{archivo}"), texto, true)?;
        self.entradas.extend(nuevas);
        Ok(())
    }
    fn leer(archivo: &str, texto: &str, comentario: bool) -> Result<Vec<Entrada>, String> {
        let dto: FrasesDto = ron::Options::default()
            .with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME)
            .from_str(texto)
            .map_err(|e| format!("{archivo}: {e}"))?;
        let mut entradas = Vec::with_capacity(dto.frases.len());
        for f in dto.frases {
            let primera = f.lineas.first().map(|l| l.1.clone()).unwrap_or_default();
            let error = |d: &str| format!("{archivo}: frase {primera:?}: {d}");
            let momento_valido = MOMENTOS.contains(&f.momento.as_str())
                || (comentario && MOMENTOS_DE_COMENTARIOS.contains(&f.momento.as_str()));
            if !momento_valido {
                return Err(error("momento desconocido"));
            }
            if f.lineas.is_empty() {
                return Err(error("sin líneas"));
            }
            let si = condiciones(f.si, false).map_err(|e| error(&e))?;
            let mut lineas = Vec::with_capacity(f.lineas.len());
            for (quien, texto) in f.lineas {
                let quien = Papel::de(&quien, false).map_err(|e| error(&e))?;
                for (k, p) in huecos_con_papel(&texto) {
                    if !["nombre", "trato"].contains(&k) {
                        return Err(error(&format!("hueco «{k}:{p}»: es nombre o trato")));
                    }
                    Papel::de(p, false).map_err(|e| error(&e))?;
                }
                let texto = crate::contenido::validar_texto_presentacion(&texto, false, true)
                    .map_err(|e| error(&e))?;
                lineas.push(Linea { quien, texto });
            }
            entradas.push(Entrada {
                momento: f.momento,
                comentario,
                si,
                lineas,
            });
        }
        Ok(entradas)
    }
    /// Suma los tratos y los registros de `terminos.ron` (contrato 24, §5).
    pub(crate) fn con_terminos(&mut self, texto: &str) -> Result<(), String> {
        let error = |e: String| format!("terminos.ron: {e}");
        let dto: TerminosDto = ron::from_str(texto).map_err(|e| error(e.to_string()))?;
        for t in dto.tratos {
            let texto = crate::contenido::validar_texto_presentacion(&t.texto, false, true)
                .map_err(error)?;
            self.tratos
                .push((condiciones(t.si, true).map_err(error)?, texto));
        }
        for r in dto.registros {
            self.registros
                .push((condiciones(r.si, true).map_err(error)?, r.usted));
        }
        Ok(())
    }
    /// Que cada característica nombrada exista (contrato 24, §4.3).
    pub(crate) fn revisar_claves(&self, existe: impl Fn(&str) -> bool) -> Result<(), String> {
        let todas = self
            .entradas
            .iter()
            .map(|e| (&e.si, e.lineas[0].texto.as_str()))
            .chain(self.tratos.iter().map(|(si, t)| (si, t.as_str())))
            .chain(self.registros.iter().map(|(si, _)| (si, "un registro")));
        for (si, texto) in todas {
            for c in si {
                if let Condicion::Tiene(_, k) | Condicion::NoTiene(_, k) = c
                    && !existe(k)
                {
                    return Err(format!("frase {texto:?}: característica «{k}» desconocida"));
                }
            }
        }
        Ok(())
    }
    /// El texto de la primera línea de la primera entrada del momento: para
    /// los pedazos del globo y las preguntas del jugador.
    pub(crate) fn texto_de(&self, momento: &str) -> Option<&str> {
        self.entradas
            .iter()
            .find(|e| e.momento == momento && !e.comentario)
            .map(|e| e.lineas[0].texto.as_str())
    }
    /// Si se cumplen todas, a rajatabla.
    fn cumple(&self, si: &[Condicion], r: &Reparto, h: &impl Hechos) -> bool {
        si.iter().all(|c| {
            let de = |p: &Papel| r.de(*p);
            match c {
                Condicion::Tiene(p, k) => de(p).is_some_and(|a| h.tiene(a, k)),
                Condicion::NoTiene(p, k) => de(p).is_some_and(|a| !h.tiene(a, k)),
                Condicion::Color(p, color) => de(p).is_some_and(|a| h.colores(a).tiene(*color)),
                Condicion::SinColor(p, color) => de(p).is_some_and(|a| !h.colores(a).tiene(*color)),
                Condicion::Relacion(p, t, q) => match (de(p), de(q)) {
                    (Some(a), Some(b)) => h.relacion(a, *t, b),
                    _ => false,
                },
                Condicion::ConHonor(p) => de(p).is_some_and(|a| h.honor(a)),
                Condicion::DeUsted(p, q) => match (de(p), de(q)) {
                    (Some(a), Some(b)) => self.usted(a, b, h),
                    _ => false,
                },
                Condicion::EnLaCiudad => h.en_la_ciudad(),
                Condicion::EnElCampo => !h.en_la_ciudad(),
            }
        })
    }
    /// El primer reparto con el que la entrada se cumple, si hay.
    fn reparto(&self, e: &Entrada, elenco: &Elenco, h: &impl Hechos) -> Option<Reparto> {
        let base = Reparto {
            espia: elenco.espia,
            lider: elenco.lider,
            jugador: Some(elenco.jugador),
            ..Reparto::default()
        };
        if (e.usa(Papel::Espia) && base.espia.is_none())
            || (e.usa(Papel::Lider) && base.lider.is_none())
        {
            return None;
        }
        let libres: Vec<Option<IdActor>> = elenco.libres.iter().copied().map(Some).collect();
        let nadie = [None];
        let unos: &[Option<IdActor>] = if e.usa(Papel::Uno) { &libres } else { &nadie };
        let otros: &[Option<IdActor>] = if e.usa(Papel::Otro) { &libres } else { &nadie };
        unos.iter()
            .flat_map(|uno| otros.iter().map(move |otro| (*uno, *otro)))
            .filter(|(uno, otro)| uno.is_none() || uno != otro)
            .map(|(uno, otro)| Reparto { uno, otro, ..base })
            .find(|r| self.cumple(&e.si, r, h))
    }
    /// La entrada del momento que se dice (contrato 24, §4.4): entre las que
    /// se cumplen, las de más condiciones; entre esas, una al azar.
    pub(crate) fn elegir(
        &self,
        momento: &str,
        elenco: &Elenco,
        h: &impl Hechos,
        azar: impl FnOnce(usize) -> Option<usize>,
    ) -> Option<(&Entrada, Reparto)> {
        self.elegir_entre(momento, elenco, h, |_, e| !e.comentario, azar)
            .map(|(_, e, r)| (e, r))
    }
    /// Lo mismo, entre los comentarios no dichos hace poco (§4.4); con el
    /// número de la entrada, para recordarla.
    pub(crate) fn elegir_comentario(
        &self,
        momento: &str,
        elenco: &Elenco,
        h: &impl Hechos,
        recientes: &std::collections::VecDeque<usize>,
        azar: impl FnOnce(usize) -> Option<usize>,
    ) -> Option<(usize, &Entrada, Reparto)> {
        self.elegir_entre(
            momento,
            elenco,
            h,
            |i, e| e.comentario && !recientes.contains(&i),
            azar,
        )
    }
    fn elegir_entre(
        &self,
        momento: &str,
        elenco: &Elenco,
        h: &impl Hechos,
        cuales: impl Fn(usize, &Entrada) -> bool,
        azar: impl FnOnce(usize) -> Option<usize>,
    ) -> Option<(usize, &Entrada, Reparto)> {
        let posibles: Vec<(usize, &Entrada, Reparto)> = self
            .entradas
            .iter()
            .enumerate()
            .filter(|(i, e)| e.momento == momento && cuales(*i, e))
            .filter_map(|(i, e)| self.reparto(e, elenco, h).map(|r| (i, e, r)))
            .collect();
        let mas = posibles.iter().map(|(_, e, _)| e.si.len()).max()?;
        let mejores: Vec<_> = posibles
            .into_iter()
            .filter(|(_, e, _)| e.si.len() == mas)
            .collect();
        let i = azar(mejores.len())?;
        mejores.get(i).copied()
    }
    /// Entre los términos que se cumplen, el de más condiciones.
    fn termino<'t, T>(
        terminos: &'t [(Vec<Condicion>, T)],
        cumple: impl Fn(&[Condicion]) -> bool,
    ) -> Option<&'t T> {
        terminos
            .iter()
            .filter(|(si, _)| cumple(si))
            .max_by_key(|(si, _)| si.len())
            .map(|(_, t)| t)
    }
    fn entre(habla: IdActor, a: IdActor) -> Reparto {
        Reparto {
            habla: Some(habla),
            a: Some(a),
            ..Reparto::default()
        }
    }
    /// Cómo llama `habla` a `a` (§5.1); `None`: por su nombre.
    pub(crate) fn trato(&self, habla: IdActor, a: IdActor, h: &impl Hechos) -> Option<&str> {
        let r = Self::entre(habla, a);
        Self::termino(&self.tratos, |si| self.cumple(si, &r, h)).map(String::as_str)
    }
    /// Si `habla` le habla de usted a `a` (§5.2); si nada dice, de vos.
    pub(crate) fn usted(&self, habla: IdActor, a: IdActor, h: &impl Hechos) -> bool {
        let r = Self::entre(habla, a);
        Self::termino(&self.registros, |si| self.cumple(si, &r, h)).is_some_and(|u| *u)
    }
}

/// Reemplaza los huecos `{nombre}` del texto.
pub(crate) fn llenar(texto: &str, huecos: &[(&str, &str)]) -> String {
    let mut s = texto.to_owned();
    for (k, v) in huecos {
        s = s.replace(&format!("{{{k}}}"), v);
    }
    s
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Tres del grupo: 0 es el jugador y líder, ladrón; 1 es el espía,
    /// bandido y rojo; 2 es caballero y sirviente del jugador.
    struct H;
    fn id(i: usize) -> IdActor {
        IdActor::desde_posicion(i).unwrap()
    }
    impl Hechos for H {
        fn tiene(&self, a: IdActor, clave: &str) -> bool {
            let claves: &[&str] = match a {
                a if a == id(0) => &["ladron"],
                a if a == id(1) => &["bandido"],
                _ => &["caballero"],
            };
            claves.contains(&clave)
        }
        fn colores(&self, a: IdActor) -> Personalidad {
            if a == id(1) {
                Personalidad::de(&[Color::Rojo])
            } else {
                Personalidad::default()
            }
        }
        fn relacion(&self, de: IdActor, tipo: TipoRelacion, a: IdActor) -> bool {
            tipo == TipoRelacion::Sirviente && de == id(2) && a == id(0)
        }
        fn honor(&self, a: IdActor) -> bool {
            a == id(2)
        }
        fn en_la_ciudad(&self) -> bool {
            true
        }
    }
    fn elenco() -> Elenco {
        Elenco {
            espia: Some(id(1)),
            lider: Some(id(0)),
            jugador: id(0),
            libres: vec![id(2)],
        }
    }
    fn catalogo(frases: &str) -> CatalogoFrases {
        let mut c = CatalogoFrases::de_texto(&format!("(frases: [{frases}])")).unwrap();
        c.con_terminos(
            r#"(tratos: [(si: [Relacion("habla", "Sirviente", "a")], texto: "señor")],
                registros: [(si: [Relacion("habla", "Sirviente", "a")], usted: true)])"#,
        )
        .unwrap();
        c
    }
    fn dicho(c: &CatalogoFrases) -> Option<String> {
        c.elegir("planteo", &elenco(), &H, |_| Some(0))
            .map(|(e, _)| e.lineas[0].texto.clone())
    }

    /// Contrato 24, §4.3 y §4.4: las condiciones se cumplen todas o la
    /// entrada no sale; entre las que salen, la de más condiciones.
    #[test]
    fn a_rajatabla_y_la_mas_precisa() {
        let c = catalogo(
            r#"(momento: "planteo", si: [Tiene("uno", "caballero"), EnElCampo], lineas: [("uno", "nunca")]),
               (momento: "planteo", si: [Tiene("uno", "ladron")], lineas: [("uno", "nunca")]),
               (momento: "planteo", lineas: [("lider", "cualquiera")])"#,
        );
        assert_eq!(dicho(&c).as_deref(), Some("cualquiera"));
        let c = catalogo(
            r#"(momento: "planteo", lineas: [("lider", "cualquiera")]),
               (momento: "planteo", si: [Color("espia", Rojo), Tiene("espia", "bandido")], lineas: [("espia", "precisa")]),
               (momento: "planteo", si: [Color("espia", Rojo)], lineas: [("espia", "a medias")])"#,
        );
        assert_eq!(dicho(&c).as_deref(), Some("precisa"));
        // Sin ese color: el espía es rojo, así que no la dice.
        let c = catalogo(
            r#"(momento: "planteo", lineas: [("lider", "cualquiera")]),
               (momento: "planteo", si: [SinColor("espia", Rojo)], lineas: [("espia", "nunca")])"#,
        );
        assert_eq!(dicho(&c).as_deref(), Some("cualquiera"));
        // Uno y otro son personas distintas: con un solo libre, no sale.
        let c = catalogo(r#"(momento: "planteo", lineas: [("uno", "a"), ("otro", "b")])"#);
        assert_eq!(dicho(&c), None);
        // El trato y el registro, por la relación.
        let c = catalogo(
            r#"(momento: "planteo", si: [ConHonor("uno"), DeUsted("uno", "lider")], lineas: [("uno", "{trato:lider}")])"#,
        );
        let (_, r) = c.elegir("planteo", &elenco(), &H, |_| Some(0)).unwrap();
        assert_eq!(r.de(Papel::Uno), Some(id(2)));
        assert_eq!(c.trato(id(2), id(0), &H), Some("señor"));
        assert_eq!(c.trato(id(1), id(0), &H), None);
    }

    /// Contrato 24, §4.3: lo que se nombra se revisa al cargar.
    #[test]
    fn los_nombres_se_revisan() {
        let mal = |f: &str| CatalogoFrases::de_texto(&format!("(frases: [{f}])")).is_err();
        assert!(mal(r#"(momento: "planteo", lineas: [("nadie", "x")])"#));
        assert!(mal(r#"(momento: "nada", lineas: [("lider", "x")])"#));
        assert!(mal(
            r#"(momento: "planteo", si: [Relacion("uno", "Amigo", "lider")], lineas: [("uno", "x")])"#
        ));
        assert!(mal(
            r#"(momento: "planteo", lineas: [("uno", "{nombre:nadie}")])"#
        ));
        let c = catalogo(
            r#"(momento: "planteo", si: [Tiene("uno", "inventada")], lineas: [("uno", "x")])"#,
        );
        assert!(c.revisar_claves(|k| k == "ladron").is_err());
    }
}
