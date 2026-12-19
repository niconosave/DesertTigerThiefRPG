//! Escoltar: el protegido va a la salida y los demás lo rodean.
use super::*;

impl Encuentro {
    /// Con lo que vinieron a buscar en su poder, y rivales a la vista y en
    /// alerta, el grupo lo escolta: el rescatado o el portador del botín (o
    /// quien carga al rescatado, si no puede caminar) va a la salida y los
    /// demás lo rodean. Sin rivales, la salida es la genérica.
    pub(in crate::encuentros) fn decidir_escolta(
        &self,
        plan: &PlanLocal,
        disponibles: &[IdFicha],
    ) -> Option<Decision> {
        let aliado = Self::bando_del_plan(plan);
        if !aliado {
            return None;
        }
        let (rescatado, motivo) = self.protegido()?;
        // Sin rivales, la salida es la genérica; si el jugador eligió
        // auxiliar a un caído aunque el protegido quede sin custodio, también.
        if self.rivales_observados(aliado).is_empty()
            || !self.en_alerta(aliado)
            || self.direccion.soltar_custodio
        {
            return None;
        }
        let vigente = self
            .instancia_vigente(plan.id)
            .filter(|b| b.tipo == TipoComportamiento::Escoltar)
            .cloned();
        // Nadie sale dejando a un caído: cada uno que no puede caminar (el
        // rescatado incluido, primero) lo carga quien ya lo lleva o el más
        // cercano. Pero el protegido nunca queda solo: el escolta más cercano
        // a él no se suelta para cargar a otro; si no queda quién, el caído
        // se decide al salir (la evacuación incompleta).
        let mut portadores: BTreeMap<IdFicha, IdFicha> = BTreeMap::new();
        let mut caidos: Vec<&Ficha> = self
            .fichas
            .iter()
            .filter(|c| c.aliado && !c.cautivo && c.golpes == 2 && !c.salio)
            .collect();
        caidos.sort_by_key(|c| c.id != rescatado);
        let mut custodio: Option<IdFicha> = None;
        for c in caidos {
            if c.id != rescatado && custodio.is_none() {
                let junto_a = self.ficha(rescatado).map(|r| r.posicion);
                custodio = junto_a.and_then(|q| {
                    disponibles
                        .iter()
                        .filter(|&&f| f != rescatado && !portadores.contains_key(&f))
                        .filter_map(|&f| Some((distancia(self.ficha(f)?.posicion, q), f)))
                        .min()
                        .map(|(_, f)| f)
                });
            }
            let libre = |f: &IdFicha| {
                *f != rescatado && !portadores.contains_key(f) && Some(*f) != custodio
            };
            let portador = c
                .transportado_por
                .filter(|p| disponibles.contains(p) && libre(p))
                .or_else(|| {
                    disponibles
                        .iter()
                        .filter(|f| libre(f))
                        .filter_map(|&f| Some((distancia(self.ficha(f)?.posicion, c.posicion), f)))
                        .min()
                        .map(|(_, f)| f)
                });
            if let Some(p) = portador {
                portadores.insert(p, c.id);
            }
        }
        let papeles: BTreeMap<IdFicha, Papel> = disponibles
            .iter()
            .map(|&f| {
                let papel = if f == rescatado {
                    Papel::Evacuado
                } else if let Some(&c) = portadores.get(&f) {
                    Papel::Portador(c)
                } else {
                    match vigente.as_ref().and_then(|v| v.papeles.get(&f)) {
                        Some(&p @ Papel::Escolta { .. }) => p,
                        _ => Papel::Escolta { devolver: false },
                    }
                };
                (f, papel)
            })
            .collect();
        if vigente.is_some() {
            return Some(Decision {
                tipo: TipoComportamiento::Escoltar,
                papeles,
                inicio: None,
                efectos: vec![],
            });
        }
        let traza = Traza::Decision {
            aliado,
            momento: "con lo que vinieron a buscar".into(),
            vigente: None,
            evaluados: vec![],
            elegido: TipoComportamiento::Escoltar,
            nuevo: true,
        };
        Some(Decision {
            tipo: TipoComportamiento::Escoltar,
            papeles,
            inicio: Some(InicioCombate {
                motivo,
                combustible: COMBUSTIBLE_ESCOLTA,
                respuesta: false,
                respondida: None,
                frente: None,
            }),
            efectos: vec![Efecto::Traza(traza)],
        })
    }
}
