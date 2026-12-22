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
        if disponibles.is_empty() {
            return Err("nadie para formar".into());
        }
        // Resistiendo se cierran en el mejor lugar que tengan, vengan o no a
        // buscarlos. Ante un ataque rival, eligen como en la 4.4. Si no,
        // decide la cuenta de la carga (4.9): forman si hace falta pelear y
        // cargar no rinde más.
        let resistir = plan.tipo == TipoPlan::Resistir;
        let atacados = self
            .combate_rival(aliado)
            .is_some_and(|r| r.tipo.es_ofensivo());
        if !resistir && !atacados {
            let cuentas = self.cuentas_de_carga(plan, disponibles);
            if cuentas.sin_necesidad.is_some() || cuentas.cargar() {
                return Err(cuentas.texto());
            }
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
    /// Juntos se mantiene de cara a lo que hace el rival ahora: cada pulso,
    /// con la misma ancla, se vuelve a mirar de dónde viene y se reparte la
    /// línea. El ancla no se mueve, así que la línea gira pero no retrocede;
    /// y solo gira si el rival viene de otro lado, no por un paso al costado.
    pub(in crate::encuentros) fn seguir_juntos(&mut self, aliado: bool) {
        let Some(b) = self
            .combate_vigente(aliado)
            .filter(|b| b.tipo == TipoComportamiento::Juntos)
        else {
            return;
        };
        let (id, Some(frente)) = (b.id, b.frente) else {
            return;
        };
        let paso = match b.motivo {
            Some(MotivoComportamiento::PasoCercano { paso, .. }) => Some(paso),
            _ => None,
        };
        let actores: Vec<IdFicha> = b
            .papeles
            .iter()
            .filter(|(f, p)| {
                matches!(p, Papel::Linea(_)) && self.ficha(**f).is_some_and(|f| f.puede_actuar())
            })
            .map(|(f, _)| *f)
            .collect();
        let lider = self.resguardado(aliado);
        let evaluador = Evaluador::nuevo(self, aliado);
        let frente = evaluador.encarar(frente);
        let formacion = evaluador.formar(&actores, lider, frente, paso);
        // Sin formación desde donde están (uno quedó en un hueco que los
        // demás tienen que cruzar), la línea está rota: queda sin frente.
        if let Some(b) = self.direccion.comportamientos.get_mut(&id) {
            b.frente = formacion.as_ref().map(|_| frente);
        }
        let Some(formacion) = formacion else {
            return;
        };
        for (f, q) in formacion.casillas {
            if let Some(b) = self.direccion.comportamientos.get_mut(&id) {
                b.papeles.insert(f, Papel::Linea(q));
            }
            if let Some(d) = self
                .direccion
                .direcciones
                .get_mut(&f)
                .filter(|d| d.id == id)
            {
                d.papel = Papel::Linea(q);
            }
        }
    }
}
