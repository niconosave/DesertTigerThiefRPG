//! Soltar a quien se carga (contrato 16, 4.5).
use super::super::*;

impl Encuentro {
    /// Suelta a quien carga.
    pub(in super::super) fn soltar(&mut self, i: usize, antes: &[Ficha], intentos: &[Intento]) {
        if matches!(intentos[i], Intento::Soltar) {
            let por = antes[i].id;
            for f in &mut self.fichas {
                if f.transportado_por == Some(por) {
                    f.transportado_por = None;
                    self.sucesos.push(Suceso::Soltado { ficha: f.id, por });
                }
            }
        }
    }
}
