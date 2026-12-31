//! Las pruebas de `pruebas.txt`: derribar una puerta cuesta lo mismo en
//! cualquier evento, y lo mismo que en el tablero.
use super::frases::Lengua;
use super::nombres::{Nombres, normalizar};
use super::{Condicion, Ref};
use std::collections::BTreeSet;
use std::sync::Arc;

#[derive(Debug)]
pub(crate) struct Prueba {
    /// Normalizado.
    pub(super) nombre: String,
    /// Con el dado de 20 y lo que suma, sale si da esto o más.
    pub(super) dificultad: i64,
    /// La hace el mejor del grupo, si el evento no dice otra cosa.
    pub(super) el_mejor: bool,
    /// Se le hace a alguien: «convencer a Yazid».
    pub(super) contra_otro: bool,
    /// Sin esto no se puede ni intentar.
    pub(super) solo: Option<Condicion>,
    pub(super) ajustes: Vec<(i64, Condicion)>,
}

pub(super) fn leer(texto: &str, nombres: &Nombres) -> Result<Vec<Arc<Prueba>>, String> {
    let sin_notas = BTreeSet::new();
    let mut lengua = Lengua {
        nombres,
        papeles: vec!["quien la hace".into(), "otro".into()],
        abiertos: vec![],
        notas: &sin_notas,
        escenas: vec![],
    };
    let mut pruebas: Vec<Prueba> = vec![];
    for (i, l) in texto.lines().enumerate() {
        let error = |e: String| format!("pruebas.txt, línea {}: {e}", i + 1);
        let l = l.trim();
        if l.is_empty() || l.starts_with("//") {
            continue;
        }
        if let Some(n) = l.strip_prefix("# ") {
            let nombre = normalizar(n);
            if pruebas.iter().any(|p| p.nombre == nombre) {
                return Err(error(format!("ya hay una prueba «{n}»")));
            }
            pruebas.push(Prueba {
                nombre,
                dificultad: 0,
                el_mejor: false,
                contra_otro: false,
                solo: None,
                ajustes: vec![],
            });
            continue;
        }
        let p = pruebas
            .last_mut()
            .ok_or_else(|| error("antes va el nombre: «# Derribar una puerta»".into()))?;
        let (clave, valor) = l.split_once(':').ok_or_else(|| {
            error(format!(
                "no entiendo «{l}». Van «Dificultad: 17», «La hace: el mejor del grupo», «Solo si: …», «Suma 4 si: …» y «Resta 4 si: …»"
            ))
        })?;
        let valor = valor.trim();
        let clave = normalizar(clave);
        let palabras: Vec<&str> = clave.split(' ').collect();
        let mut condicion = |v: &str| {
            let c = lengua.condicion(v, Some(Ref::Papel(0))).map_err(error)?;
            Ok::<_, String>((c, format!(" {} ", normalizar(v)).contains(" el otro ")))
        };
        match palabras[..] {
            ["dificultad"] => {
                p.dificultad = valor
                    .parse()
                    .ok()
                    .filter(|d| (2..=30).contains(d))
                    .ok_or_else(|| error("la dificultad es un número de 2 a 30".into()))?;
            }
            ["la", "hace"] => {
                p.el_mejor = match normalizar(valor).as_str() {
                    "el mejor de el grupo" => true,
                    "el protagonista" => false,
                    _ => {
                        return Err(error(
                            "puede ser «el mejor del grupo» o «el protagonista»".into(),
                        ));
                    }
                };
            }
            ["se", "le", "hace", "a"] if normalizar(valor) == "otro" => p.contra_otro = true,
            ["solo", "si"] => p.solo = Some(condicion(valor)?.0),
            [signo @ ("suma" | "resta"), n, "si"] => {
                let n: i64 = n
                    .parse()
                    .map_err(|_| error(format!("«{n}» no es un número")))?;
                let (c, otro) = condicion(valor)?;
                if otro && !p.contra_otro {
                    return Err(error("falta arriba «Se le hace a: otro»".into()));
                }
                p.ajustes.push((if signo == "suma" { n } else { -n }, c));
            }
            _ => return Err(error(format!("no entiendo «{l}»"))),
        }
    }
    if let Some(p) = pruebas.iter().find(|p| p.dificultad == 0) {
        return Err(format!(
            "pruebas.txt: a «{}» le falta la dificultad",
            p.nombre
        ));
    }
    Ok(pruebas.into_iter().map(Arc::new).collect())
}
