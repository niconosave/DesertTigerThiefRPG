//! Perseguir: ir tras el rival que huye.
use super::*;

impl Encuentro {
    /// Persecución: el rival huye o se retira. No se forma: cada uno sale
    /// directo hacia su casilla de ataque, con impulso.
    pub(in crate::encuentros) fn conviene_perseguir(
        &self,
        plan: &PlanLocal,
        disponibles: &[IdFicha],
        _mapa: &MapaPeligro,
    ) -> Result<Propuesta, String> {
        let aliado = Self::bando_del_plan(plan);
        if !self.rival_en_fuga(aliado) {
            return Err("el rival no huye ni se retira".into());
        }
        if self.rivales_observados(aliado).is_empty() {
            return Err("no se ve a nadie que perseguir".into());
        }
        let evaluador = Evaluador::nuevo(self, aliado);
        let papeles = self.papeles_de_ataque(&evaluador, disponibles)?;
        Ok(Propuesta {
            tipo: TipoComportamiento::Perseguir,
            motivo: MotivoComportamiento::EnFuga,
            papeles,
            // Dura mientras quede a quién perseguir.
            combustible: COMBUSTIBLE_PERSECUCION,
            frente: None,
        })
    }
    /// Si el rival del bando huye (se quebró) o el grupo se retira.
    pub(in crate::encuentros) fn rival_en_fuga(&self, aliado: bool) -> bool {
        self.temple(!aliado).quebrado || (!aliado && self.retirandose())
    }
}
