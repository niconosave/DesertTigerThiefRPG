//! AlCaido: ir a levantar a un compañero caído en peligro.
use super::*;

impl Encuentro {
    pub(in crate::encuentros) fn conviene_al_caido(
        &self,
        plan: &PlanLocal,
        disponibles: &[IdFicha],
        mapa: &MapaPeligro,
    ) -> Result<Propuesta, String> {
        let _perfil = crate::perfil::medir("conviene_al_caido");
        let aliado = Self::bando_del_plan(plan);
        if self.capaces_de(aliado) < 2 || disponibles.len() < 2 {
            return Err("menos de dos capaces".into());
        }
        let (llegada, caido, portador) = self
            .fichas
            .iter()
            .filter(|c| {
                c.aliado == aliado
                    && !c.cautivo
                    && c.golpes == 2
                    && !c.salio
                    && !c.muerto()
                    && c.transportado_por.is_none()
            })
            .filter_map(|c| {
                let rival = mapa.llegada_rival(c.posicion).unwrap_or(u8::MAX);
                if rival > PELIGRO_CAIDO {
                    return None;
                }
                // Solo se lo levanta desde una casilla sin rivales encima: si
                // no, alejarse con él provoca sus reacciones.
                // Ni quien ya lleva a alguien, ni quien está trabado: soltarse
                // de su rival le costaría las reacciones.
                let (propia, portador) = disponibles
                    .iter()
                    .filter(|&&f| !self.cargando(f) && !self.trabado(f))
                    .filter_map(|&f| {
                        mapa.contactos(c.posicion)
                            .into_iter()
                            .filter(|q| self.sin_rivales_encima(*q, aliado))
                            .filter_map(|q| mapa.llegada_propia(f, q))
                            .min()
                            .map(|t| (t, f))
                    })
                    .min()?;
                (propia <= rival.saturating_add(1)).then_some((propia, c.id, portador))
            })
            .min()
            .ok_or("ningún caído en peligro alcanzable antes que el rival")?;
        let posicion = self.ficha(caido).ok_or("caído ausente")?.posicion;
        let mut casillas: Vec<_> = mapa
            .vecinos(posicion)
            .into_iter()
            .map(|q| (mapa.llegada_rival(q).unwrap_or(u8::MAX), q))
            .collect();
        casillas.sort();
        let mut papeles = BTreeMap::from([(portador, Papel::Portador(caido))]);
        for (k, &f) in disponibles.iter().filter(|f| **f != portador).enumerate() {
            let destino = casillas
                .get(k)
                .or_else(|| casillas.first())
                .map(|(_, q)| *q)
                .unwrap_or(posicion);
            papeles.insert(f, Papel::Cubridor(destino));
        }
        Ok(Propuesta {
            tipo: TipoComportamiento::AlCaido,
            motivo: MotivoComportamiento::CompaneroCaido { caido },
            papeles,
            combustible: llegada.saturating_add(RESCATE_AL_CAIDO),
            frente: None,
        })
    }
}
