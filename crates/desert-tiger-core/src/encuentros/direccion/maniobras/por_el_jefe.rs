//! PorElJefe: la carga sobre el jefe rival.
use super::*;

impl Encuentro {
    pub(in crate::encuentros) fn conviene_por_el_jefe(
        &self,
        plan: &PlanLocal,
        disponibles: &[IdFicha],
        mapa: &MapaPeligro,
    ) -> Result<Propuesta, String> {
        let _perfil = crate::perfil::medir("conviene_por_el_jefe");
        let aliado = Self::bando_del_plan(plan);
        let jefe = self.lider(!aliado).ok_or("sin jefe rival")?;
        let observado = self.rivales_observados(aliado).iter().any(|r| r.id == jefe);
        if !observado {
            return Err("el jefe rival no está a la vista".into());
        }
        let ordenado = aliado && plan.tiene(Consigna::PorElJefe);
        // Sin orden, nadie se suelta de un rival para ir por el jefe: los
        // trabados siguen peleando donde están.
        let trabado = |f: &IdFicha| {
            self.ficha(*f)
                .is_some_and(|f| self.rivales_en_contacto(f) > 0)
        };
        let libres: Vec<IdFicha> = disponibles
            .iter()
            .copied()
            .filter(|f| ordenado || !trabado(f))
            .collect();
        if libres.is_empty() {
            return Err("todos están trabados en combate".into());
        }
        let motivo = if ordenado {
            MotivoComportamiento::Orden
        } else if libres.iter().any(|&f| mapa.apertura(f, jefe).is_some()) {
            MotivoComportamiento::JefeExpuesto { jefe }
        } else if self.capaces_de(aliado) < self.capaces_de(!aliado)
            && self.temple(aliado).hechos_graves >= 2
        {
            MotivoComportamiento::Desesperacion { jefe }
        } else {
            return Err("sin camino al jefe antes que su cobertura ni desesperación".into());
        };
        let evaluador = Evaluador::nuevo(self, aliado);
        // Los que entran atacan al jefe; quien no entra, los cubre.
        let puestos = self.puestos_de_ataque(&evaluador, &libres, Some(jefe));
        let llegada = puestos
            .iter()
            .filter_map(|(f, p)| evaluador.llegadas_de(*f).get(&p.casilla).copied())
            .max()
            .ok_or("ninguna casilla de ataque alcanzable junto al jefe")?;
        let papeles = disponibles
            .iter()
            .map(|&f| {
                let papel = if libres.contains(&f) {
                    Papel::Asalto { jefe }
                } else {
                    Papel::Combatiente
                };
                (f, papel)
            })
            .collect();
        Ok(Propuesta {
            tipo: TipoComportamiento::PorElJefe,
            motivo,
            papeles,
            combustible: llegada.min(ALCANCE_CARGA).saturating_add(CHOQUE_ASALTO),
            frente: None,
        })
    }
}
