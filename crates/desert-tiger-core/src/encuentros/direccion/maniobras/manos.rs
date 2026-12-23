//! El reparto de manos (diseño de la evacuación, 2): un solo lugar decide
//! quién carga a quién al salir o al retirarse.
use super::*;

impl Encuentro {
    /// A cada caído del grupo que sigue adentro, quien lo va a cargar. Cada
    /// uno lleva una sola cosa: quien ya carga a alguien lo sigue llevando y
    /// quien tiene el tesoro adentro no levanta a nadie. El rescatado no carga
    /// a nadie. Primero el rescatado, después el más cercano por ruta.
    pub(in crate::encuentros) fn reparto_de_manos(
        &self,
        disponibles: &[IdFicha],
        reservados: &BTreeSet<IdFicha>,
    ) -> BTreeMap<IdFicha, IdFicha> {
        let _perfil = crate::perfil::medir("reparto_de_manos");
        let rescatado = self
            .objetivo
            .filter(|_| self.rescate)
            .and_then(|id| self.ficha(id))
            .filter(|r| !r.cautivo && !r.salio)
            .map(|r| r.id);
        let tesoro = self
            .botin
            .as_ref()
            .filter(|b| !b.fuera)
            .and_then(|b| b.portador);
        let mut reparto = BTreeMap::new();
        // Lo que ya se lleva no se suelta.
        for c in &self.fichas {
            if let Some(p) = c.transportado_por
                && !c.salio
                && disponibles.contains(&p)
            {
                reparto.insert(p, c.id);
            }
        }
        let caidos: Vec<&Ficha> = self
            .fichas
            .iter()
            .filter(|h| {
                h.aliado
                    && !h.cautivo
                    && !h.salio
                    && h.golpes == 2
                    && h.transportado_por.is_none()
                    && !reservados.contains(&h.id)
                    && !self.abandonados_confirmados.contains(&h.id)
            })
            .collect();
        if caidos.is_empty() {
            return reparto;
        }
        // Lo que cuesta a cada libre llegar junto a cada caído.
        let mut pares = vec![];
        for &id in disponibles {
            let Some(i) = self.fichas.iter().position(|f| f.id == id) else {
                continue;
            };
            let f = &self.fichas[i];
            if !f.aliado
                || !f.puede_actuar()
                || Some(id) == rescatado
                || Some(id) == tesoro
                || reparto.contains_key(&id)
            {
                continue;
            }
            let rutas = self.mapa_rutas(i);
            for h in &caidos {
                if let Some(coste) = rutas
                    .iter()
                    .filter(|(p, _)| self.contacto(**p, h.posicion))
                    .map(|(_, (coste, _))| *coste)
                    .min()
                {
                    pares.push((Some(h.id) != rescatado, coste, id, h.id));
                }
            }
        }
        pares.sort();
        let mut cargados = BTreeSet::new();
        for (_, _, p, c) in pares {
            if !reparto.contains_key(&p) && !cargados.contains(&c) {
                reparto.insert(p, c);
                cargados.insert(c);
            }
        }
        reparto
    }
}
