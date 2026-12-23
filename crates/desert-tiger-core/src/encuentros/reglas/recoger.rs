//! Tomar el botín y cargar a un compañero caído (contrato 16, 4.5).
use super::super::*;

impl Encuentro {
    /// Toma el botín si nadie lo tiene y sigue adentro.
    pub(in super::super) fn tomar_objeto(
        &mut self,
        i: usize,
        antes: &[Ficha],
        intentos: &[Intento],
    ) {
        if matches!(intentos[i], Intento::TomarObjeto)
            && let Some(b) = &mut self.botin
            && b.portador.is_none()
            && !b.fuera
            && !self
                .fichas
                .iter()
                .any(|f| f.transportado_por == Some(antes[i].id))
        {
            b.portador = Some(self.fichas[i].id);
            self.sucesos
                .push(Suceso::ObjetoRecogido { por: antes[i].id });
        }
    }

    /// Carga a un compañero incapacitado: uno solo por vez.
    pub(in super::super) fn recoger(&mut self, i: usize, antes: &[Ficha], intentos: &[Intento]) {
        // Se carga a uno solo por vez.
        if let Intento::Recoger(j) = intentos[i]
            && self.fichas[j].golpes == 2
            && self.fichas[j].transportado_por.is_none()
            && !self.cargando(antes[i].id)
            && !self
                .botin
                .as_ref()
                .is_some_and(|b| !b.fuera && b.portador == Some(antes[i].id))
        {
            self.fichas[j].transportado_por = Some(self.fichas[i].id);
            self.sucesos.push(Suceso::Recogido {
                ficha: antes[j].id,
                por: antes[i].id,
            });
        }
    }
}
