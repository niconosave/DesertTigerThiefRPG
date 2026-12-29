//! Golpes: ataques y reacciones, resueltos todos juntos (contrato 16, 4.5).
use super::super::*;
use crate::encuentros::equipo::{self, Encaro, Lado};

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
        // Los tiros van aparte, para que una reacción no los pise; la
        // carrera no los frena: el que corre ya no llegó acá (contrato 23,
        // §6.2). Quien tira con arco tiene las dos manos en el arco.
        let tiros: Vec<(usize, usize, FormaDeGolpe)> = intentos
            .iter()
            .enumerate()
            .filter_map(|(i, intento)| match *intento {
                Intento::Tirar(j, forma) if libre(i) => Some((i, j, forma)),
                _ => None,
            })
            .collect();
        let arco: BTreeSet<usize> = tiros
            .iter()
            .filter(|(_, _, f)| f.medio.tiro().is_some_and(|a| a.dos_manos()))
            .map(|&(i, ..)| i)
            .collect();
        let mut golpes: BTreeMap<(usize, usize), (bool, FormaDeGolpe)> = BTreeMap::new();
        for (i, intento) in intentos.iter().enumerate() {
            if let Intento::Atacar(j, forma) = *intento
                && libre(i)
                && !self.en_carrera(antes[j].id)
                && (!self.en_carrera(antes[i].id) || !self.enterado(antes[j].id))
            {
                golpes.insert((i, j), (false, forma));
            }
        }
        // Una reacción por defensor y pulso, contra quien se mueve dentro de su
        // cubo de golpe: con lanza, también a dos casillas (contrato 18, §5).
        // Solo reacciona quien ya está peleando, contra quien ubicó y que
        // pelea: a la gente que no pelea (sirvientes, la calle) no se la
        // golpea al pasar, igual que no se la ataca a propósito.
        for &i in &self.prioridad {
            if !puede_golpear(i) || !self.peleando(&antes[i]) || arco.contains(&i) {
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
                            | Intento::Ventana(_)
                            | Intento::Salir
                            | Intento::Huir
                    )
                    && self.alcanza(antes, i, j)
                    && self.ubicado(antes[i].id, antes[j].id)
            }) {
                // La reacción también elige cómo golpear.
                golpes.insert((i, j), (true, self.como_golpear(antes, i, j)));
            }
        }
        // Primero los golpes, con los dados de siempre; después los tiros.
        let resueltos = self.resolver_golpes(antes, golpes, &arco, azar)?;
        self.resolver_tiros(antes, &tiros, &arco, azar)?;
        Ok(resueltos)
    }

    /// El encaro de `i` contra `j` en la instantánea: los dos lados, los
    /// compañeros de `j` y si `j` no ubicó a `i`.
    pub(in super::super) fn encaro(&self, antes: &[Ficha], i: usize, j: usize) -> Encaro {
        Encaro {
            atacante: Lado::de(&antes[i]),
            defensor: Lado::de(&antes[j]),
            companeros: self.bono_por_companeros(antes, j, i),
            // Nadie se defiende de quien no ubicó: el golpe lo toma
            // desprevenido, sin defensa propia ni equipo. Un guardia que no
            // se enteró no ubicó a nadie. Los compañeros de al lado que sí
            // ubicaron al atacante lo cubren igual.
            desprevenido: !self.ubicado(antes[j].id, antes[i].id),
            // Solo el tiro mira la cobertura (contrato 23, §5.3).
            cobertura: Cobertura::Ninguna,
        }
    }

    /// Las tiradas de salvación de una herida, en orden, hasta que una
    /// llegue (contrato 18, §4.2). Sin piezas no se gasta azar. Devuelve si
    /// se salvó y cuántas tiradas hizo.
    pub(super) fn salvar(
        &mut self,
        encaro: &Encaro,
        medio: Medio,
        blanco: IdFicha,
        por: IdFicha,
        azar: &mut dyn FuenteAzar,
    ) -> Result<(bool, u8), ErrorEncuentro> {
        let mut tiradas = 0;
        for (pieza, numero) in equipo::salvaciones(encaro, medio) {
            tiradas += 1;
            if (sortear(azar, 20)? + 1) as i16 >= numero {
                self.sucesos.push(Suceso::Salvado {
                    ficha: blanco,
                    por,
                    pieza,
                    medio,
                });
                return Ok((true, tiradas));
            }
        }
        Ok((false, tiradas))
    }

    /// Un golpe o un tiro al escudo (contrato 18, §4.3): el d20 solo contra
    /// la tabla. `None` si no va al escudo, o si ya no está en juego y va a
    /// la persona; si no, si lo dañó. `distancia`, la de un tiro.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn golpe_al_escudo(
        &mut self,
        antes: &[Ficha],
        i: usize,
        j: usize,
        reaccion: bool,
        forma: FormaDeGolpe,
        dado: i16,
        encaro: &Encaro,
        danos_escudo: &mut [u8],
        distancia: Option<u16>,
    ) -> Option<bool> {
        let (umbral, heridas) = equipo::dano_escudo(forma.medio).filter(|_| forma.al_escudo)?;
        // Lo que ya tiene, más lo de este pulso: los golpes se aplican antes
        // que los tiros.
        if !equipo::escudo_en_juego(encaro)
            || self.fichas[j].equipo.heridas_escudo + danos_escudo[j] >= 2
        {
            return None;
        }
        let dana = equipo::dana_escudo(forma.medio, dado) && !self.invulnerable(&antes[j]);
        let resultado = if !dana {
            ResultadoGolpe::Fallo
        } else {
            danos_escudo[j] += heridas;
            if self.fichas[j].equipo.heridas_escudo + danos_escudo[j] >= 2 {
                ResultadoGolpe::EscudoRoto
            } else {
                ResultadoGolpe::EscudoDanado
            }
        };
        self.sucesos.push(Suceso::Golpe {
            atacante: antes[i].id,
            blanco: antes[j].id,
            reaccion,
            forma,
            resultado,
        });
        self.traza.push(Traza::Golpe {
            atacante: antes[i].id,
            blanco: antes[j].id,
            dado,
            margen: dado - umbral,
            companeros: encaro.companeros,
            reaccion,
            desprevenido: encaro.desprevenido,
            forma,
            proteccion: 0,
            salvaciones: 0,
            distancia,
            cobertura: encaro.cobertura,
            resultado: match resultado {
                ResultadoGolpe::Fallo => "falla al escudo",
                ResultadoGolpe::EscudoRoto => "rompe el escudo",
                _ => "daña el escudo",
            },
        });
        Some(dana)
    }

    /// Resuelve los golpes del pulso desde la instantánea `antes`. Devuelve las
    /// fichas detenidas por una reacción, las que cedieron y las casillas
    /// reservadas por los ceses.
    pub(in super::super) fn resolver_golpes(
        &mut self,
        antes: &[Ficha],
        golpes: BTreeMap<(usize, usize), (bool, FormaDeGolpe)>,
        arco: &BTreeSet<usize>,
        azar: &mut dyn FuenteAzar,
    ) -> Result<GolpesResueltos, ErrorEncuentro> {
        let mut danos = vec![0u8; antes.len()];
        let mut danos_escudo = vec![0u8; antes.len()];
        let mut detenidos = BTreeSet::new();
        // (blanco, atacante, ya herido por este golpe, encaro, arma)
        let mut ceses: Vec<(usize, usize, bool, Encaro, Medio)> = vec![];
        for ((i, j), (reaccion, forma)) in golpes {
            let dado = (sortear(azar, 20)? + 1) as i16;
            let mut encaro = self.encaro(antes, i, j);
            encaro.defensor.con_el_arco = arco.contains(&j);
            let (desprevenido, companeros) = (encaro.desprevenido, encaro.companeros);
            // Al escudo (§4.3): el d20 solo contra la tabla, sin empujón ni
            // desborde. Si ya no está en juego, el golpe va a la persona.
            if let Some(dana) = self.golpe_al_escudo(
                antes,
                i,
                j,
                reaccion,
                forma,
                dado,
                &encaro,
                &mut danos_escudo,
                None,
            ) {
                // La reacción que daña el escudo frena.
                if dana && reaccion {
                    detenidos.insert(j);
                }
                continue;
            }
            let forma = FormaDeGolpe {
                al_escudo: false,
                ..forma
            };
            let margen = dado - equipo::umbral_acierto(&encaro, forma.medio, true);
            let hiere = equipo::hiere(&encaro, forma.medio, true, dado);
            // Un acierto justo que no llega a los compañeros de al lado del
            // atacado no lo empuja: lo para, y cuenta como fallado (diseño de
            // la carga, 4.10). Las reacciones no cambian.
            let parado = !reaccion && margen >= 0 && !hiere && margen < companeros;
            let acierto = equipo::acierta(&encaro, forma.medio, true, dado) && !parado;
            self.sucesos.push(Suceso::Golpe {
                atacante: antes[i].id,
                blanco: antes[j].id,
                reaccion,
                forma,
                resultado: if acierto {
                    ResultadoGolpe::Acierto
                } else {
                    ResultadoGolpe::Fallo
                },
            });
            let mut herida = acierto && hiere && !self.invulnerable(&antes[j]);
            let mut salvaciones = 0;
            if herida {
                let (salvado, tiradas) =
                    self.salvar(&encaro, forma.medio, antes[j].id, antes[i].id, azar)?;
                herida = !salvado;
                salvaciones = tiradas;
            }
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
                forma,
                proteccion: if desprevenido {
                    0
                } else {
                    equipo::proteccion(forma.medio, antes[j].equipo.armadura)
                },
                salvaciones,
                distancia: None,
                cobertura: encaro.cobertura,
                resultado,
            });
            if !acierto {
                continue;
            }
            // Un acierto justo hace ceder; uno amplio hiere. Salvado, cuenta
            // como un acierto justo.
            if herida {
                danos[j] = danos[j].saturating_add(equipo::heridas(forma.medio));
                self.sucesos.push(Suceso::Herida {
                    atacante: antes[i].id,
                    blanco: antes[j].id,
                });
            }
            if reaccion {
                detenidos.insert(j);
            } else if !herida || self.impulso(antes[i].id) {
                ceses.push((j, i, herida, encaro, forma.medio));
            }
        }
        // Se aplican todos los golpes calculados desde la instantánea: muerte mutua posible.
        for (i, dano) in danos_escudo.into_iter().enumerate() {
            let e = &mut self.fichas[i].equipo;
            e.heridas_escudo = e.heridas_escudo.saturating_add(dano).min(2);
        }
        for (i, dano) in danos.into_iter().enumerate() {
            self.fichas[i].golpes = self.fichas[i].golpes.saturating_add(dano).min(3);
        }
        let mut cedidos = BTreeSet::new();
        let mut reservados = BTreeSet::new();
        for (j, i, herido, encaro, medio) in ceses {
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
                // Acorralado: sin casilla para ceder, el golpe hiere, con su
                // arma y su salvación.
                None if !herido
                    && !self.invulnerable(&antes[j])
                    && !self
                        .salvar(&encaro, medio, antes[j].id, antes[i].id, azar)?
                        .0 =>
                {
                    self.fichas[j].golpes = self.fichas[j]
                        .golpes
                        .saturating_add(equipo::heridas(medio))
                        .min(3);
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

/// Para las pruebas: cada golpe con la principal del que pega, a la persona.
#[cfg(test)]
pub(crate) fn con_principal(
    antes: &[Ficha],
    golpes: BTreeMap<(usize, usize), bool>,
) -> BTreeMap<(usize, usize), (bool, FormaDeGolpe)> {
    golpes
        .into_iter()
        .map(|((i, j), r)| ((i, j), (r, FormaDeGolpe::principal(&antes[i].equipo))))
        .collect()
}
