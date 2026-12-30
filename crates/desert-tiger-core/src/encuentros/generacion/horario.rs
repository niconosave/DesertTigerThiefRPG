//! La hora del día (contrato 15, 4.17): qué parte de cada clase de genéricos
//! está en el lugar y qué parte de los que están duerme, por franja. Todo se
//! redondea sin azar.
use super::super::*;
use super::Uso;
use super::mision::Franja;

/// A quién se refiere una fila de la tabla.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Quienes {
    Gente(Sitio),
    Sirvientes,
    Soldados,
    Guardias,
}

impl Quienes {
    /// La fila de un genérico, si tiene una.
    pub(crate) fn de(identidad: Identidad) -> Option<Self> {
        match identidad {
            Identidad::Generico { clase, .. } => match clase {
                ClaseGenerico::Gente { sitio, .. } => Some(Self::Gente(sitio)),
                ClaseGenerico::Sirviente => Some(Self::Sirvientes),
                ClaseGenerico::Soldado => Some(Self::Soldados),
                ClaseGenerico::Guardia => Some(Self::Guardias),
                ClaseGenerico::GuardiaCiudad => None,
            },
            Identidad::Actor(_) => None,
        }
    }
}

/// Por franja (noche, madrugada, mañana, tarde, anochecer): qué parte está
/// y qué parte de los que están duerme, en por ciento.
type Fila = [(u8, u8); 5];

fn fila(quienes: Quienes) -> Fila {
    use Sitio::*;
    match quienes {
        Quienes::Gente(BarrioViejo) => [(100, 90), (100, 20), (40, 0), (40, 0), (100, 0)],
        Quienes::Gente(BarrioNuevo) => [(100, 90), (100, 20), (20, 0), (30, 0), (100, 0)],
        Quienes::Gente(Mercado) => [(0, 0), (0, 0), (100, 0), (60, 0), (0, 0)],
        Quienes::Gente(Agua) => [(0, 0), (100, 0), (60, 0), (30, 0), (60, 0)],
        Quienes::Gente(GranPuerto) => [(0, 0), (30, 0), (100, 0), (100, 0), (30, 0)],
        Quienes::Sirvientes => [(100, 70), (100, 20), (100, 0), (100, 0), (100, 0)],
        Quienes::Soldados => [(100, 80), (100, 20), (100, 0), (100, 0), (100, 0)],
        Quienes::Guardias => [(100, 40), (100, 20), (100, 0), (100, 0), (100, 0)],
    }
}

fn indice(franja: Franja) -> usize {
    Franja::TODAS
        .iter()
        .position(|f| *f == franja)
        .expect("franja")
}

/// La parte de `n`, redondeada hacia arriba desde la mitad.
fn parte(n: usize, por_ciento: u8) -> usize {
    (n * usize::from(por_ciento) + 50) / 100
}

/// Cuántos de `n` están en el lugar.
pub(crate) fn cuantos_estan(quienes: Quienes, franja: Franja, n: usize) -> usize {
    parte(n, fila(quienes)[indice(franja)].0)
}

/// Cuántos de los `n` que están duermen.
pub(crate) fn cuantos_duermen(quienes: Quienes, franja: Franja, n: usize) -> usize {
    parte(n, fila(quienes)[indice(franja)].1)
}

/// Si la gente de las casas duerme en esta franja: entonces las puertas de
/// calle tienen la llave echada (diseño de las puertas de calle, §3.2).
pub(crate) fn duerme_la_gente(franja: Franja) -> bool {
    [Sitio::BarrioViejo, Sitio::BarrioNuevo]
        .into_iter()
        .any(|s| fila(Quienes::Gente(s))[indice(franja)].1 > 0)
}

/// Si la guardia de la ciudad sale con el mínimo de parejas: de noche y de
/// madrugada.
pub(crate) fn guardia_minima(franja: Franja) -> bool {
    matches!(franja, Franja::Noche | Franja::Madrugada)
}

/// Dónde duerme cada uno: los usos de los espacios con sus camas, en orden
/// de preferencia. Si ninguno tiene una cama libre, cualquier cama del
/// asentamiento.
pub(crate) fn donde_duerme(quienes: Quienes) -> &'static [Uso] {
    match quienes {
        Quienes::Gente(_) => &[Uso::Casa],
        Quienes::Sirvientes => &[Uso::Servicio, Uso::Campamento],
        Quienes::Soldados | Quienes::Guardias => &[Uso::Barracas, Uso::Campamento],
    }
}
