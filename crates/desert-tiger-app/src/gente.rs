//! Los oficios de la gente de la calle (contrato 15, 4.16): cada uno con su
//! nombre, los sitios donde anda y si se queda quieto. Vive en el contenido
//! (`gente.ron`) para agregar o quitar oficios sin tocar código.
use desert_tiger_core::encuentros::Sitio;
use serde::Deserialize;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
enum SitioDto {
    BarrioViejo,
    BarrioNuevo,
    Mercado,
    Agua,
    GranPuerto,
}

impl SitioDto {
    fn sitio(self) -> Sitio {
        match self {
            Self::BarrioViejo => Sitio::BarrioViejo,
            Self::BarrioNuevo => Sitio::BarrioNuevo,
            Self::Mercado => Sitio::Mercado,
            Self::Agua => Sitio::Agua,
            Self::GranPuerto => Sitio::GranPuerto,
        }
    }
}

#[derive(Debug, Deserialize)]
struct Oficio {
    nombre: String,
    sitios: Vec<SitioDto>,
    quieto: bool,
}

/// Los oficios, en el orden del archivo.
#[derive(Clone, Debug, Default)]
pub struct CatalogoGente {
    oficios: Vec<(String, Vec<Sitio>, bool)>,
}

impl CatalogoGente {
    /// Lee y valida la lista (I10): cada oficio con nombre y algún sitio, y
    /// al menos uno para cada sitio, quieto y caminando, salvo el gran
    /// puerto, que solo necesita uno caminando.
    pub fn de_texto(texto: &str) -> Result<Self, String> {
        let lista: Vec<Oficio> = ron::from_str(texto).map_err(|e| format!("gente.ron: {e}"))?;
        let mut c = Self::default();
        for o in lista {
            if o.nombre.trim().is_empty() || o.sitios.is_empty() {
                return Err("gente.ron: oficio sin nombre o sin sitios".into());
            }
            c.oficios.push((
                o.nombre,
                o.sitios.into_iter().map(SitioDto::sitio).collect(),
                o.quieto,
            ));
        }
        for sitio in [
            Sitio::BarrioViejo,
            Sitio::BarrioNuevo,
            Sitio::Mercado,
            Sitio::Agua,
            Sitio::GranPuerto,
        ] {
            for quieto in [false, true] {
                if sitio == Sitio::GranPuerto && quieto {
                    continue;
                }
                if c.de(sitio, quieto).next().is_none() {
                    return Err(format!(
                        "gente.ron: falta un oficio para {sitio:?} {}",
                        if quieto { "quieto" } else { "caminando" }
                    ));
                }
            }
        }
        Ok(c)
    }

    fn de(&self, sitio: Sitio, quieto: bool) -> impl Iterator<Item = &str> {
        self.oficios
            .iter()
            .filter(move |(_, s, q)| *q == quieto && s.contains(&sitio))
            .map(|(n, ..)| n.as_str())
    }

    /// El oficio de la persona `numero` (desde 1) de ese sitio.
    pub fn nombre(&self, sitio: Sitio, quieto: bool, numero: u8) -> Option<&str> {
        let lista: Vec<&str> = self.de(sitio, quieto).collect();
        (!lista.is_empty()).then(|| lista[(usize::from(numero).max(1) - 1) % lista.len()])
    }
}
