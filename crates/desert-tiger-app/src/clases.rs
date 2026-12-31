//! Las clases de personaje y los nombres del equipo (contrato 18, §3.4).
//! Viven en el contenido (`clases.ron` y `equipamiento.ron`): las piezas son
//! las del código, y el contenido les pone nombre y arma las clases.
use std::sync::Arc;

use desert_tiger_core::Caracteristica;
use desert_tiger_core::encuentros::{
    Arma, ArmaDistancia, Armadura, Casco, ClasePersonaje, ClasesDeParticipantes, ClasesPersonaje,
    Color, EntradasEspeciales, Equipo, Escudo, IdClasePersonaje, Personalidad, PiezaEquipo,
    TipoPersonalidad,
};
use serde::Deserialize;
use unicode_width::UnicodeWidthChar;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PiezaDto {
    clave: String,
    nombre: String,
}

/// Un arma a distancia: su nombre, el tiro con su artículo y la munición
/// (contrato 23, §11.1).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DistanciaDto {
    clave: String,
    nombre: String,
    proyectil: String,
    municion: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EquipamientoDto {
    armas: Vec<PiezaDto>,
    a_distancia: Vec<DistanciaDto>,
    escudos: Vec<PiezaDto>,
    cascos: Vec<PiezaDto>,
    armaduras: Vec<PiezaDto>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ClaseDto {
    clave: String,
    nombre: String,
    #[serde(default)]
    descripcion: Option<String>,
    letra: String,
    #[serde(default)]
    principal: Option<String>,
    #[serde(default)]
    secundaria: Option<String>,
    /// El arma a distancia (contrato 23, §11.2).
    #[serde(default)]
    distancia: Option<String>,
    #[serde(default)]
    escudo: Option<String>,
    #[serde(default)]
    cabeza: Option<String>,
    #[serde(default)]
    cuerpo: Option<String>,
    /// Lo que puede llevar además (contrato 21, §6.1).
    #[serde(default)]
    opcional: Vec<String>,
}

/// Qué clases conocen las entradas especiales de cada lugar (contrato 21,
/// §3.4).
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct EspecialesDto {
    #[serde(default)]
    civilizados: Vec<String>,
    #[serde(default)]
    campo: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct ParticipantesDto {
    guardia: String,
    guardia_ciudad: String,
    soldado: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ClasesDto {
    clases: Vec<ClaseDto>,
    sin_clase: String,
    #[serde(default)]
    entradas_especiales: EspecialesDto,
    participantes: ParticipantesDto,
    /// Las clases que vigilan bien y las que tienen honor (contrato 21, §15).
    #[serde(default)]
    vigias: Vec<String>,
    #[serde(default)]
    honor: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PersonalidadDto {
    clave: String,
    colores: Vec<crate::frases::ColorDto>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PersonalidadesDto {
    personalidades: Vec<PersonalidadDto>,
}

/// Lo que la presentación sabe de una clase; se busca por su
/// `IdClasePersonaje`, en el mismo orden que las del núcleo.
#[derive(Clone, Debug)]
pub(crate) struct PresentacionClase {
    pub(crate) clave: String,
    pub(crate) nombre: String,
    pub(crate) descripcion: Option<String>,
    pub(crate) letra: char,
}

/// Las clases para el núcleo y para la presentación, y el nombre de cada
/// pieza del equipo.
#[derive(Clone, Debug)]
pub(crate) struct CatalogoClases {
    pub(crate) nucleo: Arc<ClasesPersonaje>,
    pub(crate) presentacion: Vec<PresentacionClase>,
    nombres_piezas: Vec<(&'static str, String)>,
    /// El tiro y la munición de cada arma a distancia, en palabras.
    palabras_tiro: Vec<(ArmaDistancia, String, String)>,
}

impl Default for CatalogoClases {
    /// Sin los archivos: una sola clase, persona, con espada.
    fn default() -> Self {
        let id = IdClasePersonaje(0);
        let persona = ClasePersonaje {
            clave: Caracteristica::nueva("persona".into()).expect("clave válida"),
            equipo: Equipo {
                principal: Some(Arma::Espada),
                ..Equipo::default()
            },
            opcional: vec![],
        };
        let nucleo = ClasesPersonaje::nuevas(
            vec![persona],
            ClasesDeParticipantes {
                sin_clase: id,
                guardia: id,
                guardia_ciudad: id,
                soldado: id,
            },
            EntradasEspeciales::default(),
        )
        .expect("clases por defecto");
        Self {
            nucleo: Arc::new(nucleo),
            presentacion: vec![PresentacionClase {
                clave: "persona".into(),
                nombre: "Persona".into(),
                descripcion: None,
                letra: 'E',
            }],
            nombres_piezas: Vec::new(),
            palabras_tiro: Vec::new(),
        }
    }
}

impl CatalogoClases {
    /// Lee y valida los dos archivos (contrato 18, §3.4). El error dice qué
    /// archivo y qué clave.
    pub(crate) fn de_textos(equipamiento: &str, clases: &str) -> Result<Self, String> {
        let (nombres_piezas, palabras_tiro) = nombres_de_piezas(equipamiento)?;
        let dto: ClasesDto = ron::Options::default()
            .with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME)
            .from_str(clases)
            .map_err(|e| format!("clases.ron: {e}"))?;
        let mut nucleo = Vec::with_capacity(dto.clases.len());
        let mut presentacion = Vec::with_capacity(dto.clases.len());
        for c in dto.clases {
            let error = |detalle: &str| format!("clases.ron: clase {}: {detalle}", c.clave);
            let clave =
                Caracteristica::nueva(c.clave.clone()).map_err(|e| error(&e.to_string()))?;
            if presentacion
                .iter()
                .any(|p: &PresentacionClase| p.clave == c.clave)
            {
                return Err(error("clave duplicada"));
            }
            let nombre = crate::contenido::validar_texto_presentacion(&c.nombre, false, true)
                .map_err(|e| error(&e))?;
            let descripcion = c
                .descripcion
                .as_deref()
                .map(|d| crate::contenido::validar_texto_presentacion(d, true, true))
                .transpose()
                .map_err(|e| error(&e))?;
            let letra = letra_valida(&c.letra).ok_or_else(|| {
                error("la letra tiene que ser una sola letra de una columna, y no x, s ni g")
            })?;
            let arma = |valor: &Option<String>, lugar: &str| {
                valor
                    .as_deref()
                    .map(|v| {
                        Arma::TODAS
                            .into_iter()
                            .find(|a| a.clave() == v)
                            .ok_or_else(|| {
                                if ArmaDistancia::TODAS.iter().any(|a| a.clave() == v) {
                                    error(&format!(
                                        "{lugar}: «{v}» es un arma a distancia: va en distancia"
                                    ))
                                } else {
                                    error(&format!("{lugar}: «{v}» no es un arma"))
                                }
                            })
                    })
                    .transpose()
            };
            let principal = arma(&c.principal, "principal")?;
            let secundaria = arma(&c.secundaria, "secundaria")?;
            if secundaria == Some(Arma::Lanza) {
                return Err(error("la lanza no va de secundaria"));
            }
            let distancia = buscar(&c.distancia, &ArmaDistancia::TODAS, ArmaDistancia::clave)
                .map_err(|v| error(&format!("distancia: «{v}» no es un arma a distancia")))?;
            let escudo = buscar(&c.escudo, &Escudo::TODOS, Escudo::clave)
                .map_err(|v| error(&format!("escudo: «{v}» no es un escudo")))?;
            let casco = buscar(&c.cabeza, &Casco::TODOS, Casco::clave)
                .map_err(|v| error(&format!("cabeza: «{v}» no es un casco")))?;
            let armadura = buscar(&c.cuerpo, &Armadura::TODAS, Armadura::clave)
                .map_err(|v| error(&format!("cuerpo: «{v}» no es una armadura")))?;
            let opcional = c
                .opcional
                .iter()
                .map(|v| match pieza(v) {
                    None => Err(error(&format!("opcional: «{v}» no es una pieza"))),
                    Some(p) => Ok(p),
                })
                .collect::<Result<Vec<_>, _>>()?;
            nucleo.push(ClasePersonaje {
                opcional,
                clave,
                equipo: Equipo {
                    principal,
                    secundaria,
                    escudo,
                    casco,
                    armadura,
                    heridas_escudo: 0,
                    distancia,
                    municion_gastada: 0,
                },
            });
            presentacion.push(PresentacionClase {
                clave: c.clave,
                nombre,
                descripcion,
                letra,
            });
        }
        let id = |clave: &str, campo: &str| {
            presentacion
                .iter()
                .position(|p| p.clave == clave)
                .and_then(|i| u8::try_from(i).ok())
                .map(IdClasePersonaje)
                .ok_or_else(|| format!("clases.ron: {campo}: «{clave}» no es una clase"))
        };
        let participantes = ClasesDeParticipantes {
            sin_clase: id(&dto.sin_clase, "sin_clase")?,
            guardia: id(&dto.participantes.guardia, "guardia")?,
            guardia_ciudad: id(&dto.participantes.guardia_ciudad, "guardiaCiudad")?,
            soldado: id(&dto.participantes.soldado, "soldado")?,
        };
        let lista = |claves: &[String], campo: &str| {
            claves
                .iter()
                .map(|c| id(c, campo))
                .collect::<Result<Vec<_>, _>>()
        };
        let especiales = EntradasEspeciales {
            civilizados: lista(&dto.entradas_especiales.civilizados, "civilizados")?,
            campo: lista(&dto.entradas_especiales.campo, "campo")?,
        };
        let vigias = lista(&dto.vigias, "vigias")?;
        let honor = lista(&dto.honor, "honor")?;
        let nucleo = ClasesPersonaje::nuevas(nucleo, participantes, especiales)
            .and_then(|c| c.con_vigias_y_honor(vigias, honor))
            .map_err(|e| format!("clases.ron: {e}"))?;
        Ok(Self {
            nucleo: Arc::new(nucleo),
            presentacion,
            nombres_piezas,
            palabras_tiro,
        })
    }
    /// Suma las personalidades de `personalidades.ron` (contrato 24, §2.1).
    pub(crate) fn con_personalidades(&mut self, texto: &str) -> Result<(), String> {
        let error = |e: String| format!("personalidades.ron: {e}");
        let dto: PersonalidadesDto = ron::from_str(texto).map_err(|e| error(e.to_string()))?;
        let tipos = dto
            .personalidades
            .into_iter()
            .map(|p| {
                let colores: Vec<Color> = p.colores.iter().map(|c| c.color()).collect();
                Ok(TipoPersonalidad {
                    clave: Caracteristica::nueva(p.clave).map_err(|e| e.to_string())?,
                    colores: Personalidad::de(&colores),
                })
            })
            .collect::<Result<Vec<_>, String>>()
            .map_err(error)?;
        let nucleo = (*self.nucleo)
            .clone()
            .con_personalidades(tipos)
            .map_err(error)?;
        self.nucleo = Arc::new(nucleo);
        Ok(())
    }
    /// Lo que se tira, con su artículo: «una flecha». Sin archivo, la clave.
    pub(crate) fn proyectil(&self, arma: ArmaDistancia) -> &str {
        self.palabras_tiro
            .iter()
            .find(|(a, ..)| *a == arma)
            .map_or(arma.clave(), |(_, p, _)| p.as_str())
    }
    /// La munición en palabras: «flechas». Sin archivo, la clave.
    pub(crate) fn municion(&self, arma: ArmaDistancia) -> &str {
        self.palabras_tiro
            .iter()
            .find(|(a, ..)| *a == arma)
            .map_or(arma.clave(), |(.., m)| m.as_str())
    }
    /// Qué clases llevan cada pieza, por su nombre, para los eventos: «lleva
    /// una maza». También los grupos: un escudo, un arco, armadura ligera o
    /// pesada.
    pub(crate) fn quienes_llevan(&self) -> Vec<(String, Vec<Caracteristica>)> {
        use desert_tiger_core::encuentros::preparacion::NivelArmadura;
        let clases = |lleva: &dyn Fn(&Equipo) -> bool| {
            (0..)
                .map_while(|i| self.nucleo.clase(IdClasePersonaje(i)))
                .filter(|c| lleva(&c.equipo))
                .map(|c| c.clave.clone())
                .collect::<Vec<_>>()
        };
        let mut salida: Vec<_> = self
            .nombres_piezas
            .iter()
            .filter_map(|(clave, nombre)| {
                let p = pieza(clave)?;
                Some((nombre.clone(), clases(&|e| lleva(e, p))))
            })
            .collect();
        let arco = |e: &Equipo| e.distancia.is_some_and(|d| d.dos_manos());
        salida.push(("escudo".into(), clases(&|e| e.escudo.is_some())));
        salida.push(("arco".into(), clases(&arco)));
        for (nombre, nivel) in [
            ("armadura ligera", NivelArmadura::Ligera),
            ("armadura pesada", NivelArmadura::Pesada),
        ] {
            salida.push((
                nombre.into(),
                clases(&|e| NivelArmadura::de(e.armadura) == nivel),
            ));
        }
        salida
    }
    /// Las piezas del equipo, con su nombre.
    pub(crate) fn piezas(&self) -> impl Iterator<Item = (&str, PiezaEquipo)> {
        self.nombres_piezas
            .iter()
            .filter_map(|(clave, nombre)| Some((nombre.as_str(), pieza(clave)?)))
    }
    /// El nombre de una pieza por su clave; sin archivo, la clave.
    pub(crate) fn nombre_pieza<'a>(&'a self, clave: &'a str) -> &'a str {
        self.nombres_piezas
            .iter()
            .find(|(c, _)| *c == clave)
            .map_or(clave, |(_, n)| n.as_str())
    }
}

fn lleva(e: &Equipo, p: PiezaEquipo) -> bool {
    match p {
        PiezaEquipo::Arma(a) => e.armas().any(|x| x == a),
        PiezaEquipo::Distancia(d) => e.distancia == Some(d),
        PiezaEquipo::Escudo(x) => e.escudo == Some(x),
        PiezaEquipo::Casco(x) => e.casco == Some(x),
        PiezaEquipo::Armadura(x) => e.armadura == Some(x),
    }
}
/// Una pieza de cualquier tipo por su clave.
fn pieza(clave: &str) -> Option<PiezaEquipo> {
    let de = |c: &str| c == clave;
    Arma::TODAS
        .into_iter()
        .find(|p| de(p.clave()))
        .map(PiezaEquipo::Arma)
        .or_else(|| {
            ArmaDistancia::TODAS
                .into_iter()
                .find(|p| de(p.clave()))
                .map(PiezaEquipo::Distancia)
        })
        .or_else(|| {
            Escudo::TODOS
                .into_iter()
                .find(|p| de(p.clave()))
                .map(PiezaEquipo::Escudo)
        })
        .or_else(|| {
            Casco::TODOS
                .into_iter()
                .find(|p| de(p.clave()))
                .map(PiezaEquipo::Casco)
        })
        .or_else(|| {
            Armadura::TODAS
                .into_iter()
                .find(|p| de(p.clave()))
                .map(PiezaEquipo::Armadura)
        })
}

/// Busca una pieza por su clave; el error devuelve la clave desconocida.
fn buscar<T: Copy>(
    valor: &Option<String>,
    todas: &[T],
    clave: fn(T) -> &'static str,
) -> Result<Option<T>, String> {
    valor
        .as_deref()
        .map(|v| {
            todas
                .iter()
                .copied()
                .find(|p| clave(*p) == v)
                .ok_or_else(|| v.to_owned())
        })
        .transpose()
}

/// Una letra de cualquier lengua, de una columna, que no diga ya otra cosa
/// en el tablero.
fn letra_valida(texto: &str) -> Option<char> {
    let mut chars = texto.chars();
    let c = chars.next()?;
    (chars.next().is_none()
        && c.is_alphabetic()
        && UnicodeWidthChar::width(c) == Some(1)
        && !matches!(c, 'x' | 's' | 'g'))
    .then_some(c)
}

/// Cada pieza del código con su nombre, y ninguna clave de más.
type PalabrasTiro = Vec<(ArmaDistancia, String, String)>;

/// Cada pieza del código con su nombre, y ninguna clave de más; de las
/// armas a distancia, además, el tiro y la munición.
fn nombres_de_piezas(texto: &str) -> Result<(Vec<(&'static str, String)>, PalabrasTiro), String> {
    let dto: EquipamientoDto =
        ron::from_str(texto).map_err(|e| format!("equipamiento.ron: {e}"))?;
    let mut palabras = Vec::new();
    let mut a_distancia = Vec::new();
    for d in dto.a_distancia {
        let palabra = |valor: &str| {
            crate::contenido::validar_texto_presentacion(valor, false, true)
                .map_err(|e| format!("equipamiento.ron: {}: {e}", d.clave))
        };
        if let Some(arma) = ArmaDistancia::TODAS
            .into_iter()
            .find(|a| a.clave() == d.clave)
        {
            palabras.push((arma, palabra(&d.proyectil)?, palabra(&d.municion)?));
        }
        a_distancia.push(PiezaDto {
            clave: d.clave,
            nombre: d.nombre,
        });
    }
    let grupos: [(&str, Vec<PiezaDto>, Vec<&'static str>); 5] = [
        ("armas", dto.armas, Arma::TODAS.map(Arma::clave).to_vec()),
        (
            "a_distancia",
            a_distancia,
            ArmaDistancia::TODAS.map(ArmaDistancia::clave).to_vec(),
        ),
        (
            "escudos",
            dto.escudos,
            Escudo::TODOS.map(Escudo::clave).to_vec(),
        ),
        (
            "cascos",
            dto.cascos,
            Casco::TODOS.map(Casco::clave).to_vec(),
        ),
        (
            "armaduras",
            dto.armaduras,
            Armadura::TODAS.map(Armadura::clave).to_vec(),
        ),
    ];
    let mut nombres = Vec::new();
    for (grupo, piezas, claves) in grupos {
        for p in &piezas {
            let Some(clave) = claves.iter().find(|c| **c == p.clave) else {
                return Err(format!(
                    "equipamiento.ron: {grupo}: «{}» no es una pieza del juego",
                    p.clave
                ));
            };
            if nombres.iter().any(|(c, _)| c == clave) {
                return Err(format!("equipamiento.ron: {grupo}: «{clave}» repetida"));
            }
            let nombre = crate::contenido::validar_texto_presentacion(&p.nombre, false, true)
                .map_err(|e| format!("equipamiento.ron: {clave}: {e}"))?;
            nombres.push((*clave, nombre));
        }
        if let Some(falta) = claves
            .iter()
            .find(|c| !nombres.iter().any(|(n, _)| n == *c))
        {
            return Err(format!("equipamiento.ron: {grupo}: falta «{falta}»"));
        }
    }
    Ok((nombres, palabras))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_contenido_base_carga_y_las_seguridades_rechazan() {
        let raiz = concat!(env!("CARGO_MANIFEST_DIR"), "/../../content/base/");
        let equipamiento = std::fs::read_to_string(format!("{raiz}equipamiento.ron")).unwrap();
        let clases = std::fs::read_to_string(format!("{raiz}clases.ron")).unwrap();
        let c = CatalogoClases::de_textos(&equipamiento, &clases).unwrap();
        assert_eq!(c.presentacion.len(), 10);
        assert_eq!(c.nombre_pieza("gambesonMalla"), "Gambesón y malla");
        let mal = |de: &str, a: &str| {
            assert!(CatalogoClases::de_textos(&equipamiento, &clases.replacen(de, a, 1)).is_err());
        };
        mal("secundaria: \"maza\"", "secundaria: \"lanza\"");
        mal("letra: \"C\"", "letra: \"x\"");
        mal("letra: \"C\"", "letra: \"7\"");
        mal("escudo: \"escudoChico\"", "escudo: \"coraza\"");
        mal("sin_clase: \"persona\"", "sin_clase: \"nadie\"");
        mal("clave: \"ladron\"", "clave: \"persona\"");
        assert!(
            CatalogoClases::de_textos(&equipamiento.replace("\"hacha\"", "\"pico\""), &clases)
                .is_err()
        );
        // Las armas a distancia (contrato 23, §11).
        assert_eq!(c.proyectil(ArmaDistancia::ArcoCorto), "una flecha");
        assert_eq!(c.municion(ArmaDistancia::Jabalinas), "jabalinas");
        let maza = "secundaria: \"maza\"";
        let con_arco = CatalogoClases::de_textos(
            &equipamiento,
            &clases.replacen(maza, "secundaria: \"maza\", distancia: \"arcoCorto\"", 1),
        )
        .unwrap();
        assert!((0..8).any(|i| {
            con_arco
                .nucleo
                .clase(IdClasePersonaje(i))
                .is_some_and(|c| c.equipo.distancia == Some(ArmaDistancia::ArcoCorto))
        }));
        mal(maza, "secundaria: \"jabalinas\"");
        mal(maza, "secundaria: \"maza\", distancia: \"espada\"");
        assert!(
            CatalogoClases::de_textos(
                &equipamiento.replace("\"arcoLargo\"", "\"ballesta\""),
                &clases
            )
            .is_err()
        );
    }
}
