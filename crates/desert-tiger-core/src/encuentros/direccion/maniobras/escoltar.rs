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
        // Sin rivales, la salida es la genérica.
        if self.rivales_observados(aliado).is_empty() || !self.en_alerta(aliado) {
            return None;
        }
        let vigente = self
            .instancia_vigente(plan.id)
            .filter(|b| b.tipo == TipoComportamiento::Escoltar)
            .cloned();
        // Quién carga a quién sale del reparto de manos.
        let portadores = self.reparto_de_manos(disponibles, &BTreeSet::new());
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
