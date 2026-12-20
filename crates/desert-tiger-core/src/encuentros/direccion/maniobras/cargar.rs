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
        // bloque y acomete al llegar cerca (`conducir_carga`).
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
    /// Contra quién va una carga: el rival al que la línea llega primero.
    /// La carga entera va contra él; así, varios caen sobre uno antes de que
    /// sus compañeros lleguen.
    pub(in crate::encuentros) fn blanco_de_carga(
        evaluador: &Evaluador,
        actores: &[IdFicha],
    ) -> Option<IdFicha> {
        let llegadas: Vec<_> = actores.iter().map(|f| evaluador.llegadas_de(*f)).collect();
        evaluador
            .casillas_de_ataque()
            .into_iter()
            .filter_map(|(q, r)| {
                Some((
                    llegadas.iter().filter_map(|l| l.get(&q)).min()?.to_owned(),
                    r,
                ))
            })
            .min()
            .map(|(_, r)| r)
    }
    /// Acometida: cada uno a una casilla de ataque propia, con impulso. Con
    /// `blanco`, primero las casillas junto a él y quien no entra, contra
    /// otro. Quien no tiene casilla propia va hacia la más cercana y espera
    /// a que se libere un lugar. Devuelve también cuándo llega el último que
    /// tiene lugar.
    pub(in crate::encuentros) fn acometida(
        evaluador: &Evaluador,
        disponibles: &[IdFicha],
        aperturas: &BTreeMap<IdFicha, IdFicha>,
        blanco: Option<IdFicha>,
    ) -> Result<(BTreeMap<IdFicha, Papel>, u8), String> {
        let reparto = match blanco {
            None => Self::repartir_casillas(evaluador, disponibles, aperturas, |_| true),
            Some(b) => {
                let mut reparto =
                    Self::repartir_casillas(evaluador, disponibles, aperturas, |r| r == b);
                let resto: Vec<IdFicha> = disponibles
                    .iter()
                    .copied()
                    .filter(|f| !reparto.contains_key(f))
                    .collect();
                let tomadas: BTreeSet<Posicion> = reparto.values().map(|(q, _, _)| *q).collect();
                for (f, v) in Self::repartir_casillas(evaluador, &resto, aperturas, |_| true) {
                    if !tomadas.contains(&v.0) {
                        reparto.insert(f, v);
                    }
                }
                reparto
            }
        };
        let llegada = reparto
            .values()
            .map(|(_, _, t)| *t)
            .filter(|t| *t <= ALCANCE_CARGA)
            .max()
            .unwrap_or(0);
        let mut papeles = BTreeMap::new();
        for &f in disponibles {
            let (casilla, blanco) = match reparto.get(&f) {
                Some((q, r, _)) => (*q, *r),
                None => {
                    let llegadas = evaluador.llegadas_de(f);
                    evaluador
                        .casillas_de_ataque()
                        .into_iter()
                        .filter_map(|(q, r)| llegadas.get(&q).map(|t| (*t, q, r)))
                        .min()
                        .map(|(_, q, r)| (q, r))
                        .ok_or("sin casilla de ataque para un participante")?
                }
            };
            papeles.insert(
                f,
                Papel::Carga {
                    blanco,
                    casilla,
                    impulso: true,
                },
            );
        }
        Ok((papeles, llegada))
    }
    /// Reparte casillas de ataque entre los actores, sin repetir, según quién
    /// llega antes. Cada actor prefiere las casillas junto a su blanco
    /// preferido. Devuelve casilla, enemigo y llegada de cada actor ubicado.
    pub(in crate::encuentros) fn repartir_casillas(
        evaluador: &Evaluador,
        actores: &[IdFicha],
        preferidos: &BTreeMap<IdFicha, IdFicha>,
        admite: impl Fn(IdFicha) -> bool,
    ) -> BTreeMap<IdFicha, (Posicion, IdFicha, u8)> {
        let casillas: Vec<(Posicion, IdFicha)> = evaluador
            .casillas_de_ataque()
            .into_iter()
            .filter(|(_, r)| admite(*r))
            .collect();
        let mut pares = vec![];
        for &f in actores {
            let llegadas = evaluador.llegadas_de(f);
            for &(q, r) in &casillas {
                let Some(&t) = llegadas.get(&q) else { continue };
                let desvio = u8::from(preferidos.get(&f).is_some_and(|p| *p != r));
                pares.push((t.saturating_add(desvio), t, f, q, r));
            }
        }
        pares.sort();
        let mut reparto = BTreeMap::new();
        let mut tomadas = BTreeSet::new();
        for (_, t, f, q, r) in pares {
            if reparto.contains_key(&f) || tomadas.contains(&q) {
                continue;
            }
            tomadas.insert(q);
            reparto.insert(f, (q, r, t));
        }
        reparto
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
            let blanco = Self::blanco_de_carga(&evaluador, &actores);
            let Ok((papeles, _)) = Self::acometida(&evaluador, &actores, &BTreeMap::new(), blanco)
            else {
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
