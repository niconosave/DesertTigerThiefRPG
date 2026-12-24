//! Golpes: ataques y reacciones, resueltos todos juntos (contrato 16, 4.5).
use super::super::*;

impl Encuentro {
    pub(in super::super) fn fase_golpes(
        &mut self,
        antes: &[Ficha],
        intentos: &[Intento],
        azar: &mut dyn FuenteAzar,
    ) -> Result<ResultadoGolpes, ErrorEncuentro> {
        let _perfil = crate::perfil::medir("fase fase_golpes");
        // Quien carga a alguien no puede golpear, ni por intención ni al
        // reaccionar. En una carrera, nadie golpea a quienes participan ni
        // ellos golpean (diseño de la carga, 4.3); a quien no se enteró sí:
        // ese guardia sigue en lo suyo y no participa.
        let libre = |i: usize| {
            antes[i].pelea()
                && !antes
                    .iter()
                    .any(|c| c.transportado_por == Some(antes[i].id))
        };
        let puede_golpear = |i: usize| libre(i) && !self.en_carrera(antes[i].id);
        let mut golpes: BTreeMap<(usize, usize), bool> = BTreeMap::new();
        for (i, intento) in intentos.iter().enumerate() {
            if let Intento::Atacar(j) = *intento
                && libre(i)
                && !self.en_carrera(antes[j].id)
                && (!self.en_carrera(antes[i].id) || !self.enterado(antes[j].id))
            {
                golpes.insert((i, j), false);
            }
        }
        // Una reacción por defensor y pulso. Toda salida amenazada cuenta, incluso dentro del alcance.
        // Solo reacciona quien ya está peleando, contra quien ubicó y que
        // pelea: a la gente que no pelea (sirvientes, la calle) no se la
        // golpea al pasar, igual que no se la ataca a propósito.
        for &i in &self.prioridad {
            if !puede_golpear(i) || !self.peleando(&antes[i]) {
                continue;
            }
            if let Some(j) = self.prioridad.iter().copied().find(|&j| {
                antes[i].aliado != antes[j].aliado
                    && antes[j].pelea()
                    && !self.en_carrera(antes[j].id)
                    && matches!(
                        intentos[j],
                        Intento::Mover(_)
                            | Intento::Trepar(_)
                            | Intento::Saltar(_)
                            | Intento::Nadar(_)
                            | Intento::Salir
                            | Intento::Huir
                    )
                    && (self.contacto(antes[i].posicion, antes[j].posicion)
                        || self.a_alcance(antes[i].posicion, antes[j].posicion))
                    && self.ubicado(antes[i].id, antes[j].id)
            }) {
                golpes.insert((i, j), true);
            }
        }
        self.resolver_golpes(antes, golpes, azar)
    }

    /// Resuelve los golpes del pulso desde la instantánea `antes`. Devuelve las
    /// fichas detenidas por una reacción, las que cedieron y las casillas
    /// reservadas por los ceses.
    pub(in super::super) fn resolver_golpes(
        &mut self,
        antes: &[Ficha],
        golpes: BTreeMap<(usize, usize), bool>,
        azar: &mut dyn FuenteAzar,
    ) -> Result<GolpesResueltos, ErrorEncuentro> {
        let mut danos = vec![0u8; antes.len()];
        let mut detenidos = BTreeSet::new();
        // (blanco, atacante, ya herido por este golpe)
        let mut ceses: Vec<(usize, usize, bool)> = vec![];
        for ((i, j), reaccion) in golpes {
            let dado = (sortear(azar, 20)? + 1) as i16;
            let penalidad = if antes[i].golpes > 0 { 2 } else { 0 };
            // Nadie se defiende de quien no ubicó: el golpe lo toma
            // desprevenido, sin defensa propia. Un guardia que no se enteró
            // no ubicó a nadie. Los compañeros de al lado que sí ubicaron al
            // atacante lo cubren igual, contra el acierto y contra la herida.
            let desprevenido = !self.ubicado(antes[j].id, antes[i].id);
            let defensa = if desprevenido { 0 } else { antes[j].defensa };
            let companeros = self.bono_por_companeros(antes, j, i);
            let margen = dado + antes[i].ataque - penalidad - (10 + defensa + companeros);
            // Un acierto justo que no llega a los compañeros de al lado del
            // atacado no lo empuja: lo para, y cuenta como fallado (diseño de
            // la carga, 4.10). Las reacciones no cambian.
            let parado = !reaccion && (0..5).contains(&margen) && margen < companeros;
            let acierto =
                antes[j].golpes == 2 || dado == 20 || (dado != 1 && margen >= 0 && !parado);
            self.sucesos.push(Suceso::Golpe {
                atacante: antes[i].id,
                blanco: antes[j].id,
                acierto,
                reaccion,
            });
            let herida = (dado == 20 || margen >= 5 || antes[j].golpes == 2)
                && !self.invulnerable(&antes[j]);
            let resultado = match (acierto, reaccion, herida) {
                (false, ..) => "falla",
                (true, true, true) => "detiene e hiere",
                (true, true, false) => "detiene",
                (true, false, true) if self.impulso(antes[i].id) => "hiere con impulso",
                (true, false, true) => "hiere",
                (true, false, false) => "acierto justo",
            };
            self.traza.push(Traza::Golpe {
                atacante: antes[i].id,
                blanco: antes[j].id,
                dado,
                margen,
                companeros,
                reaccion,
                desprevenido,
                resultado,
            });
            if !acierto {
                continue;
            }
            // Un acierto justo hace ceder; uno amplio hiere.
            if herida {
                danos[j] = danos[j].saturating_add(1);
                self.sucesos.push(Suceso::Herida {
                    atacante: antes[i].id,
                    blanco: antes[j].id,
                });
            }
            if reaccion {
                detenidos.insert(j);
            } else if !herida || self.impulso(antes[i].id) {
                ceses.push((j, i, herida));
            }
        }
        // Se aplican todos los golpes calculados desde la instantánea: muerte mutua posible.
        for (i, dano) in danos.into_iter().enumerate() {
            self.fichas[i].golpes = self.fichas[i].golpes.saturating_add(dano).min(3);
        }
        let mut cedidos = BTreeSet::new();
        let mut reservados = BTreeSet::new();
        for (j, i, herido) in ceses {
            if cedidos.contains(&j) || !self.fichas[j].puede_actuar() {
                continue;
            }
            let desde = self.fichas[j].posicion;
            let hasta = self
                .vecinos_caminables(desde)
                .into_iter()
                .filter(|q| {
                    !reservados.contains(q)
                        && self.obstaculo_en_perfil(*q).is_none()
                        && !self
                            .fichas
                            .iter()
                            .any(|f| f.puede_actuar() && f.posicion == *q)
                })
                .max_by_key(|q| (distancia(*q, antes[i].posicion), std::cmp::Reverse(*q)));
            match hasta {
                Some(hasta) => {
                    reservados.insert(hasta);
                    cedidos.insert(j);
                    self.fichas[j].posicion = hasta;
                    self.sucesos.push(Suceso::Cede {
                        ficha: antes[j].id,
                        por: antes[i].id,
                        desde,
                        hasta,
                    });
                }
                // Acorralado: sin casilla para ceder, el golpe hiere.
                None if !herido && !self.invulnerable(&antes[j]) => {
                    self.fichas[j].golpes = self.fichas[j].golpes.saturating_add(1).min(3);
                    self.sucesos.push(Suceso::Herida {
                        atacante: antes[i].id,
                        blanco: antes[j].id,
                    });
                }
                None => {}
            }
        }
        Ok((detenidos, cedidos, reservados))
    }
}
