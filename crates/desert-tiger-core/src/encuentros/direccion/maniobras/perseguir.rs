//! Perseguir: ir tras el rival que huye.
use super::*;

impl Encuentro {
    /// Persecución: el rival huye o se retira. No se forma: cada uno sale
    /// directo hacia su casilla de ataque, con impulso.
    pub(in crate::encuentros) fn conviene_perseguir(
        &self,
        plan: &PlanLocal,
        disponibles: &[IdFicha],
        mapa: &MapaPeligro,
    ) -> Result<Propuesta, String> {
        let aliado = Self::bando_del_plan(plan);
        if !self.rival_en_fuga(aliado) {
            return Err("el rival no huye ni se retira".into());
        }
        let rivales: Vec<IdFicha> = self
            .rivales_observados(aliado)
            .iter()
            .map(|r| r.id)
            .collect();
        if rivales.is_empty() {
            return Err("no se ve a nadie que perseguir".into());
        }
        let evaluador = Evaluador::nuevo(self, aliado);
        let aperturas = Self::aperturas(disponibles, &rivales, mapa);
        let (papeles, llegada) = Self::acometida(&evaluador, disponibles, &aperturas, None)?;
        Ok(Propuesta {
            tipo: TipoComportamiento::Perseguir,
            motivo: MotivoComportamiento::EnFuga,
            papeles,
            combustible: llegada
                .min(ALCANCE_CARGA)
                .saturating_add(ALCANCE_CARGA)
                .saturating_add(CHOQUE_CARGA),
            frente: None,
        })
    }
    /// Si el rival del bando huye (se quebró) o el grupo se retira.
    pub(in crate::encuentros) fn rival_en_fuga(&self, aliado: bool) -> bool {
        self.temple(!aliado).quebrado || (!aliado && self.retirandose())
    }
}
