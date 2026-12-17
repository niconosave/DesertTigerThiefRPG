//! Liberar al cautivo (contrato 16, 4.5).
use super::super::*;

impl Encuentro {
    /// Libera al cautivo y lo suma a los planes de rescate y retirada.
    pub(in super::super) fn liberar(&mut self, i: usize, antes: &[Ficha], intentos: &[Intento]) {
        if matches!(intentos[i], Intento::Liberar)
            && self.rescate
            && self.fichas[self.indice_objetivo().unwrap()].cautivo
        {
            let objetivo = self.indice_objetivo().unwrap();
            self.fichas[objetivo].cautivo = false;
            let liberado = self.fichas[objetivo].id;
            for plan in &mut self.direccion.planes {
                if matches!(
                    plan.proposito,
                    PropositoPlan::Rescatar | PropositoPlan::Retirarse
                ) && !matches!(plan.estado, EstadoPlan::Cancelado | EstadoPlan::Cumplido)
                    && !plan.participantes.contains(&liberado)
                {
                    plan.participantes.push(liberado);
                }
            }
            self.sucesos.push(Suceso::Liberado {
                ficha: self.objetivo.unwrap(),
                por: antes[i].id,
            });
        }
    }
}
