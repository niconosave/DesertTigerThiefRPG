//! Notas tácticas del escenario: pasos y rodeos que el generador conoce.
use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct IdPaso(pub u16);

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PasoTactico {
    pub id: IdPaso,
    /// Casillas transitables que forman el paso, ordenadas por posición.
    pub casillas: Vec<Posicion>,
    /// Defensores necesarios para cerrarlo: casillas de entrada simultánea.
    pub ancho: u8,
    pub une: (IdEspacio, IdEspacio),
    /// Otros pasos que unen el mismo par de espacios.
    pub rodeos: Vec<IdPaso>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct IdCamino(pub u16);

/// Para qué sirve un camino de infiltración.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ParaQue {
    Entrar,
}

/// Quién reconoce un camino de infiltración: cualquiera, o solo quien
/// conoce las entradas especiales de ese lugar (contrato 21, §3.4).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Ojos {
    Aventurero,
    Especial,
}

/// Cuánto se espera que se vigile un camino, en palabras: es una tendencia
/// que la receta conoce por cómo armó el lugar, no una verdad.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Vigilancia {
    CasiNunca,
    Poco,
    AVeces,
}
impl Vigilancia {
    pub fn palabra(self) -> &'static str {
        match self {
            Vigilancia::CasiNunca => "casi nunca vigilado",
            Vigilancia::Poco => "poco vigilado",
            Vigilancia::AVeces => "vigilado a veces",
        }
    }
}

/// Un camino de infiltración: información de contexto que la receta anota
/// (contrato 20, §11.1).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CaminoDeInfiltracion {
    pub id: IdCamino,
    /// Para los registros: «ventana de los aposentos», «alcantarilla».
    pub nombre: String,
    /// El camino en orden, de afuera hacia adentro. Cada par seguido es un
    /// paso de las reglas.
    pub casillas: Vec<Posicion>,
    /// El espacio de la primera casilla, afuera del recinto.
    pub desde: IdEspacio,
    /// El espacio de la última, del recinto.
    pub hacia: IdEspacio,
    pub para: ParaQue,
    pub ojos: Ojos,
    pub vigilancia: Vigilancia,
}

/// Completa los rodeos: dos pasos son rodeo uno del otro si unen el mismo par.
pub(super) fn derivar_rodeos(pasos: &mut [PasoTactico]) {
    let pares: Vec<_> = pasos.iter().map(|p| (p.id, normalizar(p.une))).collect();
    for paso in pasos.iter_mut() {
        let par = normalizar(paso.une);
        paso.rodeos = pares
            .iter()
            .filter(|(id, otro)| *id != paso.id && *otro == par)
            .map(|(id, _)| *id)
            .collect();
    }
}
fn normalizar((a, b): (IdEspacio, IdEspacio)) -> (IdEspacio, IdEspacio) {
    (a.min(b), a.max(b))
}

impl Encuentro {
    pub fn camino(&self, id: IdCamino) -> Option<&CaminoDeInfiltracion> {
        self.contexto.caminos.iter().find(|c| c.id == id)
    }
    /// Los caminos de infiltración son válidos (contrato 20, §11.2).
    pub(super) fn validar_caminos(&self) -> Result<(), ErrorGeometria> {
        let mut ids = BTreeSet::new();
        let existe = |e: IdEspacio| self.contexto.espacios.iter().any(|x| x.id == e);
        for c in &self.contexto.caminos {
            let (Some(&primera), Some(&ultima)) = (c.casillas.first(), c.casillas.last()) else {
                return Err(ErrorGeometria::ReferenciaInvalida);
            };
            if !ids.insert(c.id)
                || c.casillas.len() < 2
                || !existe(c.desde)
                || !existe(c.hacia)
                || self.contexto.recinto.contains(&c.desde)
                || !self.contexto.recinto.contains(&c.hacia)
                || self.espacio_en(primera) != Some(c.desde)
                || self.espacio_en(ultima) != Some(c.hacia)
                || !self.suelo(primera)
                || !self.suelo(ultima)
                || (c.ojos == Ojos::Especial && c.vigilancia != Vigilancia::CasiNunca)
            {
                return Err(ErrorGeometria::ReferenciaInvalida);
            }
            // Cada par seguido es un paso de las reglas, con el mismo
            // criterio que las rutas (contrato 19).
            if c.casillas.windows(2).any(|par| {
                !super::mundo::terreno::pasos(self, par[0])
                    .iter()
                    .any(|(q, _)| *q == par[1])
            }) {
                return Err(ErrorGeometria::ReferenciaInvalida);
            }
        }
        Ok(())
    }
    pub fn paso(&self, id: IdPaso) -> Option<&PasoTactico> {
        self.contexto.pasos.iter().find(|p| p.id == id)
    }
    pub(super) fn validar_pasos(&self) -> Result<(), ErrorGeometria> {
        let mut ids = BTreeSet::new();
        for paso in &self.contexto.pasos {
            if !ids.insert(paso.id)
                || paso.casillas.is_empty()
                || paso.ancho == 0
                || usize::from(paso.ancho) > paso.casillas.len()
                || paso.une.0 == paso.une.1
            {
                return Err(ErrorGeometria::ReferenciaInvalida);
            }
            let existe = |e: IdEspacio| self.contexto.espacios.iter().any(|x| x.id == e);
            if !existe(paso.une.0) || !existe(paso.une.1) {
                return Err(ErrorGeometria::ReferenciaInvalida);
            }
            if paso
                .casillas
                .iter()
                .any(|&p| self.terreno(p).is_none() || !self.suelo(p))
            {
                return Err(ErrorGeometria::ReferenciaInvalida);
            }
        }
        for paso in &self.contexto.pasos {
            for rodeo in &paso.rodeos {
                let Some(otro) = self.paso(*rodeo) else {
                    return Err(ErrorGeometria::ReferenciaInvalida);
                };
                if otro.id == paso.id || normalizar(otro.une) != normalizar(paso.une) {
                    return Err(ErrorGeometria::ReferenciaInvalida);
                }
            }
        }
        Ok(())
    }
}
