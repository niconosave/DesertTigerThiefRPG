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
