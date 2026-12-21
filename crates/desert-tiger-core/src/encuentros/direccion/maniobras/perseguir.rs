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
        // Conviene si se le puede ganar terreno: el que huye no se alejó en
        // el último pulso (al quebrarse, todavía están pegados; quien carga
        // a un caído va más lento).
        if self.la_fuga_se_aleja(aliado, disponibles) {
            return Err("el que huye se aleja".into());
        }
        let evaluador = Evaluador::nuevo(self, aliado);
        let aperturas = Self::aperturas(disponibles, &rivales, mapa);
        let (papeles, _) = Self::acometida(&evaluador, disponibles, &aperturas, None)?;
        Ok(Propuesta {
            tipo: TipoComportamiento::Perseguir,
            motivo: MotivoComportamiento::EnFuga,
            papeles,
            // Dura mientras gane terreno (ver `la_fuga_se_aleja`).
            combustible: COMBUSTIBLE_PERSECUCION,
            frente: None,
        })
    }
    /// Si el que huye se alejó de los perseguidores en el último pulso: la
    /// distancia más corta entre ellos y los rivales a la vista creció
    /// desde las posiciones del pulso anterior.
    pub(in crate::encuentros) fn la_fuga_se_aleja(
        &self,
        aliado: bool,
        perseguidores: &[IdFicha],
    ) -> bool {
        let rivales = self.rivales_observados(aliado);
        let separacion = |antes: bool| {
            let donde = |f: &Ficha| {
                if antes {
                    self.direccion
                        .previas
                        .get(&f.id)
                        .copied()
                        .unwrap_or(f.posicion)
                } else {
                    f.posicion
                }
            };
            perseguidores
                .iter()
                .filter_map(|id| self.ficha(*id))
                .flat_map(|p| rivales.iter().map(move |r| (p, *r)))
                .map(|(p, r)| distancia(donde(p), donde(r)))
                .min()
        };
        matches!((separacion(true), separacion(false)), (Some(a), Some(b)) if b > a)
    }
    /// Si el rival del bando huye (se quebró) o el grupo se retira.
    pub(in crate::encuentros) fn rival_en_fuga(&self, aliado: bool) -> bool {
        self.temple(!aliado).quebrado || (!aliado && self.retirandose())
    }
}
