//! Cargar: la acometida sobre las aperturas del rival.
use super::*;

impl Encuentro {
    pub(in crate::encuentros) fn conviene_cargar(
        &self,
        plan: &PlanLocal,
        disponibles: &[IdFicha],
        mapa: &MapaPeligro,
    ) -> Result<Propuesta, String> {
        let _perfil = crate::perfil::medir("conviene_cargar");
        let aliado = Self::bando_del_plan(plan);
        let rivales: Vec<IdFicha> = self
            .rivales_observados(aliado)
            .iter()
            .map(|r| r.id)
            .collect();
        if rivales.is_empty() {
            return Err("sin rivales a la vista".into());
        }
        let aperturas = Self::aperturas(disponibles, &rivales, mapa);
        let evaluador = Evaluador::nuevo(self, aliado);
        // Una carga solo tiene sentido si alguien llega pronto al contacto;
        // ordenada desde más lejos, la orden espera mientras se acercan.
        let orden = aliado && plan.tiene(Consigna::Cargar);
        let contacto = evaluador
            .llegada_al_contacto(disponibles)
            .filter(|t| *t <= ALCANCE_CARGA)
            .ok_or(format!("nadie llega al contacto en {ALCANCE_CARGA} pulsos"))?;
        let propios = self.capaces_de(aliado);
        let n_rivales = u8::try_from(rivales.len()).unwrap_or(u8::MAX);
        let motivo = if orden {
            MotivoComportamiento::Orden
        } else if let Some(&blanco) = aperturas.values().next() {
            MotivoComportamiento::Apertura { blanco }
        } else if propios > n_rivales {
            MotivoComportamiento::Superioridad {
                propios,
                rivales: n_rivales,
            }
        } else if self.contracarga_conviene(aliado, disponibles, mapa) {
            MotivoComportamiento::Contracarga {
                propios,
                rivales: n_rivales,
            }
        } else {
            return Err(format!(
                "sin apertura ni superioridad ({propios} contra {n_rivales})"
            ));
        };
        // Primero se reúnen en línea de cara al rival; la línea avanza en
        // bloque y acomete al llegar cerca (`seguir_carga`).
        let formacion = evaluador
            .formacion_en_el_lugar(disponibles, self.resguardado(aliado))
            .ok_or("no hay lugar para formar la línea")?;
        let papeles = formacion
            .casillas
            .iter()
            .map(|(f, q)| (*f, Papel::Linea(*q)))
            .collect();
        Ok(Propuesta {
            tipo: TipoComportamiento::Cargar,
            motivo,
            papeles,
            combustible: formacion
                .llegada
                .saturating_add(
                    evaluador
                        .camino_al_rival(formacion.frente.ancla)
                        .unwrap_or(contacto),
                )
                .saturating_add(CHOQUE_CARGA),
            frente: Some(formacion.frente),
        })
    }
    /// Para cada uno, el rival al que llega antes que su apoyo, si lo hay.
    pub(in crate::encuentros) fn aperturas(
        disponibles: &[IdFicha],
        rivales: &[IdFicha],
        mapa: &MapaPeligro,
    ) -> BTreeMap<IdFicha, IdFicha> {
        disponibles
            .iter()
            .filter_map(|&f| {
                rivales
                    .iter()
                    .filter_map(|&r| {
                        let q = mapa.apertura(f, r)?;
                        Some((mapa.llegada_propia(f, q)?, r))
                    })
                    .min()
                    .map(|(_, r)| (f, r))
            })
            .collect()
    }
    /// Papeles de quienes entran al contacto, con impulso: cada uno contra el
    /// rival de su puesto. Los puestos se vuelven a elegir cada pulso, en el
    /// reparto (`Encuentro::puestos_de_ataque`).
    pub(in crate::encuentros) fn papeles_de_ataque(
        &self,
        evaluador: &Evaluador,
        actores: &[IdFicha],
    ) -> Result<BTreeMap<IdFicha, Papel>, String> {
        let puestos = self.puestos_de_ataque(evaluador, actores, None);
        actores
            .iter()
            .map(|f| {
                let blanco = puestos
                    .get(f)
                    .ok_or("sin casilla de ataque para un participante")?
                    .blanco;
                Ok((
                    *f,
                    Papel::Carga {
                        blanco,
                        impulso: true,
                    },
                ))
            })
            .collect()
    }
    /// Dónde ataca cada uno este pulso (ver `postura/choque.rs`), partiendo
    /// de adonde iban.
    pub(in crate::encuentros) fn puestos_de_ataque(
        &self,
        evaluador: &Evaluador,
        actores: &[IdFicha],
        foco: Option<IdFicha>,
    ) -> BTreeMap<IdFicha, Puesto> {
        evaluador.ubicar_ataque(actores, foco, |f| {
            self.direccion.movimientos.get(&f).map(|m| m.destino)
        })
    }
    /// Conduce una carga vigente, en pasos:
    /// 1. **Reunión.** Cada uno va a su lugar en la línea; nadie avanza
    ///    hasta que todos estén a un paso de su lugar.
    /// 2. **Avance.** Formados, la línea entera avanza una casilla. Si la
    ///    línea no entra adelante, se corta y sigue en columna.
    /// 3. **Acometida.** Formada la línea, cuando alguien llega a una
    ///    casilla de ataque en `ACOMETIDA` pulsos, cada uno elige la suya y
    ///    entra con impulso.
    pub(in crate::encuentros) fn seguir_carga(&mut self, aliado: bool) {
        let Some(b) = self
            .combate_vigente(aliado)
            .filter(|b| b.tipo == TipoComportamiento::Cargar)
        else {
            return;
        };
        let (id, Some(frente)) = (b.id, b.frente) else {
            return;
        };
        let lineas: BTreeMap<IdFicha, Posicion> = b
            .papeles
            .iter()
            .filter(|(f, _)| self.ficha(**f).is_some_and(|f| f.puede_actuar()))
            .filter_map(|(f, p)| match p {
                Papel::Linea(q) => Some((*f, *q)),
                _ => None,
            })
            .collect();
        if lineas.is_empty() {
            return;
        }
        let mut actores: Vec<IdFicha> = lineas.keys().copied().collect();
        let evaluador = Evaluador::nuevo(self, aliado);
        let formados = lineas.iter().all(|(f, q)| {
            self.ficha(*f)
                .is_some_and(|f| distancia(f.posicion, *q) <= 1)
        });
        // Solo la línea formada acomete: si uno todavía viene de lejos, los
        // demás lo esperan en su lugar aunque el rival esté cerca. Basta con
        // que cada uno esté a dos pasos de su lugar (llega en la acometida);
        // con el rival ya encima no hay espera que valga.
        let arrimados = lineas.iter().all(|(f, q)| {
            self.ficha(*f)
                .is_some_and(|f| distancia(f.posicion, *q) <= 2)
        });
        let contacto = evaluador.llegada_al_contacto(&actores);
        let acometer = contacto.is_some_and(|t| t == 0 || (arrimados && t <= ACOMETIDA));
        let lider = self.resguardado(aliado);
        let frente = evaluador.encarar(frente);
        // Formada, la línea avanza al frente siguiente. Si ahí no entra (un
        // paso angosto, una escalera), se corta y sigue en columna: cada uno
        // por su camino a su casilla de ataque.
        let adelante = formados
            .then(|| evaluador.adelantar(frente))
            .flatten()
            .map(|adelante| evaluador.formar(&actores, lider, adelante, None));
        // La línea de ahora o la de adelante; si ninguna se puede formar desde
        // donde están, también sigue en columna.
        let formacion = match adelante {
            Some(adelante) => adelante,
            None => evaluador.formar(&actores, lider, frente, None),
        };
        let en_columna = formacion.is_none();
        let (papeles, frente) = if acometer || en_columna {
            actores = self.acometen(aliado, &actores);
            let Ok(papeles) = self.papeles_de_ataque(&evaluador, &actores) else {
                return;
            };
            (papeles, frente)
        } else {
            let Some(formacion) = formacion else {
                return;
            };
            let papeles = formacion
                .casillas
                .iter()
                .map(|(f, q)| (*f, Papel::Linea(*q)))
                .collect();
            (papeles, formacion.frente)
        };
        if acometer {
            self.sucesos.push(Suceso::Acometida {
                aliado,
                participantes: actores,
            });
        }
        if let Some(b) = self.direccion.comportamientos.get_mut(&id) {
            b.frente = Some(frente);
            b.papeles.extend(papeles.iter().map(|(f, p)| (*f, *p)));
        }
        for (f, p) in papeles {
            if let Some(d) = self
                .direccion
                .direcciones
                .get_mut(&f)
                .filter(|d| d.id == id)
            {
                d.papel = p;
            }
        }
    }
}
