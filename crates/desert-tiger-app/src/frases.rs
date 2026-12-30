//! Las frases de la preparación antes del combate (contrato 21, §9). Viven
//! en `preparacion.ron`, para cambiarlas sin tocar el código.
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
    "comentario.entradaEspecial",
    "comentario.guardias",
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

/// Quién dice la frase.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Quien {
    Espia,
    Lider,
    /// Otro del grupo: ni el espía ni el líder.
    Otro,
    /// El personaje del jugador: los pedazos del globo y las pistas.
    Jugador,
    /// Alguien del grupo con honor que no es el jugador (contrato 21, §15.4).
    Honor,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FraseDto {
    momento: String,
    quien: String,
    #[serde(default)]
    clase: Option<String>,
    #[serde(default)]
    personalidad: Option<String>,
    texto: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FrasesDto {
    frases: Vec<FraseDto>,
}

#[derive(Clone, Debug)]
pub(crate) struct Frase {
    pub momento: String,
    pub quien: Quien,
    pub clase: Option<String>,
    pub personalidad: Option<String>,
    pub texto: String,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct CatalogoFrases {
    frases: Vec<Frase>,
}

impl CatalogoFrases {
    pub(crate) fn de_texto(texto: &str) -> Result<Self, String> {
        let dto: FrasesDto = ron::Options::default()
            .with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME)
            .from_str(texto)
            .map_err(|e| format!("preparacion.ron: {e}"))?;
        let mut frases = Vec::with_capacity(dto.frases.len());
        for f in dto.frases {
            let error = |d: &str| format!("preparacion.ron: frase {:?}: {d}", f.texto);
            if !MOMENTOS.contains(&f.momento.as_str()) {
                return Err(error("momento desconocido"));
            }
            let quien = match f.quien.as_str() {
                "espia" => Quien::Espia,
                "lider" => Quien::Lider,
                "otro" => Quien::Otro,
                "jugador" => Quien::Jugador,
                "honor" => Quien::Honor,
                _ => return Err(error("quien es espia, lider, otro, jugador u honor")),
            };
            let texto = crate::contenido::validar_texto_presentacion(&f.texto, false, true)
                .map_err(|e| error(&e))?;
            frases.push(Frase {
                momento: f.momento,
                quien,
                clase: f.clase,
                personalidad: f.personalidad,
                texto,
            });
        }
        Ok(Self { frases })
    }
    /// Que cada personalidad nombrada esté en la tabla (contrato 24, §2.1).
    pub(crate) fn revisar_personalidades(
        &self,
        existe: impl Fn(&str) -> bool,
    ) -> Result<(), String> {
        match self
            .frases
            .iter()
            .find(|f| f.personalidad.as_deref().is_some_and(|p| !existe(p)))
        {
            Some(f) => Err(format!(
                "preparacion.ron: frase {:?}: personalidad desconocida",
                f.texto
            )),
            None => Ok(()),
        }
    }
    /// Las frases de un momento.
    pub(crate) fn de(&self, momento: &str) -> impl Iterator<Item = &Frase> {
        self.frases.iter().filter(move |f| f.momento == momento)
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
