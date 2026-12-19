//! Juntos: formar una línea, o contracargar ante una carga.
use super::*;

impl Encuentro {
    pub(in crate::encuentros) fn conviene_juntos(
        &self,
        plan: &PlanLocal,
        disponibles: &[IdFicha],
        mapa: &MapaPeligro,
    ) -> Result<Propuesta, String> {
        let _perfil = crate::perfil::medir("conviene_juntos");
        let aliado = Self::bando_del_plan(plan);
        let propios = self.capaces_de(aliado);
        let rivales = u8::try_from(self.rivales_observados(aliado).len()).unwrap_or(u8::MAX);
        if aliado && (self.consigna(Consigna::Cargar) || self.consigna(Consigna::PorElJefe)) {
            return Err("hay orden de atacar".into());
        }
        // Con la orden de resistir se cierran en el mejor lugar que tengan,
        // vengan o no a buscarlos y aunque sean más.
        let resistir = aliado && self.consigna(Consigna::Resistir);
        if disponibles.is_empty() || (propios > rivales && !resistir) {
            return Err(format!(
                "no están en inferioridad ({propios} contra {rivales})"
            ));
        }
        if aliado
            && !resistir
            && !self
                .combate_rival(aliado)
                .is_some_and(|r| r.tipo.es_ofensivo())
        {
            return Err("el grupo solo se cierra contra una carga o un asalto".into());
        }
        let (formacion, formar) = self
            .recibir_en_formacion(aliado, disponibles)
            .ok_or("no hay lugar para formar la línea")?;
        if !resistir && self.contracarga_conviene(aliado, disponibles, mapa) {
            let contracarga = self.valor_contracarga(aliado, disponibles, mapa);
            return Err(format!(
                "contracargar rinde más ({contracarga} contra {formar} en formación)"
            ));
        }
        let motivo = match formacion.paso {
            Some(paso) => MotivoComportamiento::PasoCercano {
                paso,
                propios,
                rivales,
            },
            None => MotivoComportamiento::Cerrarse { propios, rivales },
        };
        Ok(Propuesta {
            tipo: TipoComportamiento::Juntos,
            motivo,
            papeles: formacion
                .casillas
                .into_iter()
                .map(|(f, q)| (f, Papel::Linea(q)))
                .collect(),
            combustible: COMBUSTIBLE_JUNTOS,
            frente: Some(formacion.frente),
        })
    }
    /// Si la carga rival todavía viene: aún no chocó, así que acometerá con
    /// impulso.
    pub(in crate::encuentros) fn rival_viene_con_impulso(&self, aliado: bool) -> bool {
        self.combate_rival(aliado).is_some_and(|r| {
            matches!(
                r.tipo,
                TipoComportamiento::Cargar | TipoComportamiento::Perseguir
            ) && r.fase != FaseComportamiento::Choque
        })
    }
    /// Recibir al rival en formación: dónde formar y cuánto vale, en
    /// centésimos. Vale el primer choque y el siguiente, cada uno por la
    /// proporción de la formación (`Formacion::proporcion`). Si el rival
    /// llega con impulso, el primer choque pierde `VENTAJA_IMPULSO`: quieto,
    /// la línea cede ante él.
    pub(in crate::encuentros) fn recibir_en_formacion(
        &self,
        aliado: bool,
        disponibles: &[IdFicha],
    ) -> Option<(Formacion, u32)> {
        let formacion = Evaluador::nuevo(self, aliado).formacion(
            disponibles,
            self.resguardado(aliado),
            &self.contexto.pasos,
        )?;
        let siguiente = formacion.proporcion();
        let primero = if self.rival_viene_con_impulso(aliado) {
            siguiente.saturating_sub(VENTAJA_IMPULSO)
        } else {
            siguiente
        };
        Some((formacion, primero + siguiente))
    }
    /// Valor de contracargar, en centésimos, comparable con
    /// `recibir_en_formacion`. Al salir al encuentro, el impulso queda
    /// parejo: el primer choque es todos contra todos, o `k` contra uno si
    /// `k ≥ 2` de los nuestros llegan a un rival adelantado antes que sus
    /// compañeros. El choque siguiente es en campo abierto, todos contra
    /// todos.
    pub(in crate::encuentros) fn valor_contracarga(
        &self,
        aliado: bool,
        disponibles: &[IdFicha],
        mapa: &MapaPeligro,
    ) -> u32 {
        let rivales = self.rivales_observados(aliado);
        let abierto = 100 * u32::from(self.capaces_de(aliado)) / (rivales.len() as u32).max(1);
        let k = rivales
            .iter()
            .map(|r| {
                disponibles
                    .iter()
                    .filter(|&&f| mapa.apertura(f, r.id).is_some())
                    .count() as u32
            })
            .max()
            .unwrap_or(0);
        let primero = if k >= 2 {
            (100 * k).max(abierto)
        } else {
            abierto
        };
        primero + abierto
    }
    /// Si conviene salir al encuentro de un ataque rival (carga, asalto o
    /// persecución) en vez de recibirlo en formación.
    pub(in crate::encuentros) fn contracarga_conviene(
        &self,
        aliado: bool,
        disponibles: &[IdFicha],
        mapa: &MapaPeligro,
    ) -> bool {
        self.combate_rival(aliado)
            .is_some_and(|r| r.tipo.es_ofensivo())
            && self
                .recibir_en_formacion(aliado, disponibles)
                .is_none_or(|(_, formar)| {
                    self.valor_contracarga(aliado, disponibles, mapa) > formar
                })
    }
}
