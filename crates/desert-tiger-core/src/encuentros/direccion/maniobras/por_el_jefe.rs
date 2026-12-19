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
        if aliado && self.consigna(Consigna::Cargar) {
            return Err("hay orden de cargar".into());
        }
        if aliado && self.consigna(Consigna::Resistir) && !self.consigna(Consigna::PorElJefe) {
            return Err("resisten en su lugar".into());
        }
        let observado = self.rivales_observados(aliado).iter().any(|r| r.id == jefe);
        if !observado {
            return Err("el jefe rival no está a la vista".into());
        }
        let ordenado = aliado && self.consigna(Consigna::PorElJefe);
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
        // Primero las casillas junto al jefe; quien no entra, cubre contra otro.
        let mut reparto =
            Self::repartir_casillas(&evaluador, &libres, &BTreeMap::new(), |r| r == jefe);
        let resto: Vec<IdFicha> = libres
            .iter()
            .copied()
            .filter(|f| !reparto.contains_key(f))
            .collect();
        let tomadas: BTreeSet<Posicion> = reparto.values().map(|(q, _, _)| *q).collect();
        for (f, v) in Self::repartir_casillas(&evaluador, &resto, &BTreeMap::new(), |_| true) {
            if !tomadas.contains(&v.0) {
                reparto.insert(f, v);
            }
        }
        if reparto.is_empty() {
            return Err("ninguna casilla de ataque alcanzable junto al jefe".into());
        }
        let llegada = reparto.values().map(|(_, _, t)| *t).max().unwrap_or(0);
        let papeles = disponibles
            .iter()
            .map(|&f| {
                if !libres.contains(&f) {
                    return Some((f, Papel::Combatiente));
                }
                let casilla = reparto
                    .get(&f)
                    .map(|(q, _, _)| *q)
                    .or_else(|| self.ficha(f).map(|x| x.posicion))?;
                Some((f, Papel::Asalto { jefe, casilla }))
            })
            .collect::<Option<_>>()
            .ok_or("participante ausente")?;
        Ok(Propuesta {
            tipo: TipoComportamiento::PorElJefe,
            motivo,
            papeles,
            combustible: llegada.min(ALCANCE_CARGA).saturating_add(CHOQUE_ASALTO),
            frente: None,
        })
    }
}
