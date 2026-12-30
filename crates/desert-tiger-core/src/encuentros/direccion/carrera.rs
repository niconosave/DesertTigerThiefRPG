//! La carrera de una carga (diseño de la carga, 4.2 a 4.5): un estado del
//! encuentro que consultan los golpes y el movimiento.
//!
//! Ubicarse → correr → chocar. Mientras se ubican, cada uno va a un lugar
//! desde donde su carrera alcance; cuando esperar un pulso más ya no mejora
//! la carga, salen todos juntos. Durante la carrera nadie golpea a quienes
//! participan ni ellos golpean, y quien queda pegado a un rival se planta. Al
//! pulso siguiente de terminar, pegan todos a la vez.
use super::combate::EtapaCarga;
use super::postura::{CARRERA, Evaluador, Respuesta};
use super::*;

/// Una carrera en curso. Si los dos bandos cargan, es una sola, con el
/// mismo reloj para ambos.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::encuentros) struct Carrera {
    /// Pulsos ya corridos.
    pub pulsos: u8,
    /// Quienes corren, de los dos bandos.
    pub corren: BTreeSet<IdFicha>,
    /// Quienes corren y los rivales que pueden alcanzarlos: nadie los golpea
    /// ni golpean.
    pub participantes: BTreeSet<IdFicha>,
    /// Terminó de correr: este pulso es el del choque, sin restricciones.
    pub choque: bool,
    /// El camino de cada uno que corre, calculado al lanzarse (diseño de la
    /// carga, 4.10, punto 3): dónde está al final de cada pulso.
    pub caminos: BTreeMap<IdFicha, Vec<Posicion>>,
    /// Los que salieron a contestar una carga que ya corría.
    pub contracargan: BTreeSet<IdFicha>,
}

impl Encuentro {
    /// Si `ficha` corre en una contracarga, para la presentación.
    pub fn contracarga(&self, ficha: IdFicha) -> bool {
        self.direccion
            .carrera
            .as_ref()
            .is_some_and(|c| c.contracargan.contains(&ficha))
    }

    /// Quienes chocan: los participantes de la carrera en contacto con un
    /// rival que también participa, como estaban al empezar el pulso del
    /// choque, antes de los golpes (diseño de la carga, 4.13).
    pub(in crate::encuentros) fn chocan(&self, antes: &[Ficha]) -> Vec<IdFicha> {
        let Some(c) = self.direccion.carrera.as_ref() else {
            return vec![];
        };
        let en_pie: Vec<&Ficha> = antes
            .iter()
            .filter(|f| f.pelea() && c.participantes.contains(&f.id))
            .collect();
        en_pie
            .iter()
            .filter(|f| {
                en_pie
                    .iter()
                    .any(|r| r.aliado != f.aliado && self.contacto(f.posicion, r.posicion))
            })
            .map(|f| f.id)
            .collect()
    }

    /// Lo que le falta a `ficha` del camino que guardó al lanzarse.
    pub(in crate::encuentros) fn resto_del_camino(&self, ficha: IdFicha) -> Option<Vec<Posicion>> {
        let c = self.direccion.carrera.as_ref().filter(|c| !c.choque)?;
        let camino = c.caminos.get(&ficha)?;
        let p = self.ficha(ficha)?.posicion;
        let desde = camino.iter().rposition(|q| *q == p).map_or(0, |k| k + 1);
        Some(camino[desde..].to_vec())
    }

    /// La carrera de este pulso, para la presentación: `Correr` mientras
    /// corren, `Chocar` en el pulso del choque.
    pub fn etapa_carrera(&self) -> Option<EtapaCarga> {
        let c = self.direccion.carrera.as_ref()?;
        Some(if c.choque {
            EtapaCarga::Chocar
        } else {
            EtapaCarga::Correr
        })
    }
    /// Si la ficha participa de una carrera que todavía corre.
    /// Si corre en una carga: el que corre no tira (contrato 23, §5.1).
    pub(in crate::encuentros) fn corriendo(&self, id: IdFicha) -> bool {
        self.direccion
            .carrera
            .as_ref()
            .is_some_and(|c| !c.choque && c.corren.contains(&id))
    }
    pub(in crate::encuentros) fn en_carrera(&self, id: IdFicha) -> bool {
        self.direccion
            .carrera
            .as_ref()
            .is_some_and(|c| !c.choque && c.participantes.contains(&id))
    }
    /// Si el plan está en la carga en curso (diseño de la carga, 4.11):
    /// alguno de los suyos participa de la carrera y no es su momento de
    /// contestar (el pulso del lanzamiento, para quien no corre). Hasta que
    /// la carga termina, el plan no vuelve a decidir ni cambia.
    pub(in crate::encuentros) fn plan_en_la_carga(&self, plan: &PlanLocal) -> bool {
        self.direccion.carrera.as_ref().is_some_and(|c| {
            let participa = plan
                .participantes
                .iter()
                .any(|f| c.participantes.contains(f));
            let corre = plan.participantes.iter().any(|f| c.corren.contains(f));
            participa && (corre || c.pulsos > 0 || c.choque)
        })
    }
    /// Quien participa de la carrera y está pegado a un rival que también
    /// participa: no se mueve hasta el choque.
    pub(in crate::encuentros) fn plantado(&self, antes: &[Ficha], i: usize) -> bool {
        let f = &antes[i];
        self.en_carrera(f.id)
            && antes.iter().any(|r| {
                r.aliado != f.aliado
                    && r.pelea()
                    && self.en_carrera(r.id)
                    && self.contacto(f.posicion, r.posicion)
            })
    }

    /// Al abrir la dirección del pulso: la carrera avanza un pulso o pasa al
    /// choque, y el choque del pulso anterior la termina. Después, se lanzan
    /// las cargas que ya no ganan nada esperando.
    pub(in crate::encuentros) fn avanzar_carrera(&mut self) {
        if self.direccion.carrera.is_some() {
            self.correr_un_pulso();
        }
        for aliado in [true, false] {
            self.seguir_carga(aliado, true);
        }
    }
    fn correr_un_pulso(&mut self) {
        let Some(mut c) = self.direccion.carrera.take() else {
            return;
        };
        c.pulsos = c.pulsos.saturating_add(1);
        // Un enemigo nuevo que toca a alguien de la carrera se planta y pega
        // en el choque: también participa.
        let nuevos: Vec<IdFicha> = self
            .fichas
            .iter()
            .filter(|f| f.pelea() && !c.participantes.contains(&f.id) && self.enterado(f.id))
            .filter(|f| {
                self.fichas.iter().any(|r| {
                    r.aliado != f.aliado
                        && c.participantes.contains(&r.id)
                        && self.contacto(f.posicion, r.posicion)
                })
            })
            .map(|f| f.id)
            .collect();
        c.participantes.extend(nuevos);
        let pegado = |f: &Ficha| {
            self.fichas.iter().any(|r| {
                r.aliado != f.aliado
                    && r.pelea()
                    && c.participantes.contains(&r.id)
                    && self.contacto(f.posicion, r.posicion)
            })
        };
        // Termina cuando ningún participante de los dos bandos tiene algo que
        // hacer (4.11), o al límite. Quien corre tiene algo que hacer si le
        // queda camino guardado y no está plantado; sin camino, si avanzó en
        // el último pulso. Los demás (quien huye), si se movieron; quien
        // aguanta en su línea no tiene nada que hacer.
        let se_movio = |f: &Ficha| self.direccion.previas.get(&f.id) != Some(&f.posicion);
        let algo_que_hacer = |f: &Ficha| {
            if !f.puede_actuar() || pegado(f) {
                return false;
            }
            if !c.corren.contains(&f.id) {
                return se_movio(f);
            }
            match c.caminos.get(&f.id) {
                Some(camino) => camino
                    .iter()
                    .rposition(|q| *q == f.posicion)
                    .map_or(true, |k| camino[k + 1..].iter().any(|q| *q != f.posicion)),
                None => se_movio(f),
            }
        };
        let quedan = c
            .participantes
            .iter()
            .filter_map(|id| self.ficha(*id))
            .any(algo_que_hacer);
        c.choque = !quedan || c.pulsos >= CARRERA;
        self.direccion.carrera = Some(c);
    }

    /// Conduce la carga del bando mientras se arriman (diseño de la carga,
    /// 4.12): cada uno va a su casilla de la línea; quien llegó espera. Se
    /// lanzan cuando están en posición, cuando ninguno de los que faltan se
    /// acercó en el último pulso o cuando el rival ya corre hacia ellos.
    /// `al_empezar`: al abrir el pulso se decide lanzarse; después de que
    /// los planes decidieron, solo se suma a una carrera rival (la
    /// contracarga sale ya).
    pub(in crate::encuentros) fn seguir_carga(&mut self, aliado: bool, al_empezar: bool) {
        let Some(b) = self
            .combate_vigente(aliado)
            .filter(|b| b.tipo == TipoComportamiento::Cargar)
        else {
            return;
        };
        let Some(anterior) = Self::arrime_de_papeles(&b.papeles) else {
            return;
        };
        let actores: Vec<IdFicha> = b
            .papeles
            .iter()
            .filter(|(f, p)| {
                matches!(p, Papel::Arrime { .. })
                    && self.ficha(**f).is_some_and(|f| f.puede_actuar())
            })
            .map(|(f, _)| *f)
            .collect();
        if actores.is_empty() {
            return;
        }
        let id = b.id;
        let rival_corre = self.direccion.carrera.as_ref().is_some_and(|c| {
            !c.choque
                && c.corren
                    .iter()
                    .any(|r| self.ficha(*r).is_some_and(|r| r.aliado != aliado))
        });
        // Lo que decidieron los planes ya trae su arrime: después de
        // decidir, solo cuenta sumarse a la carrera del rival.
        if !al_empezar && !rival_corre {
            return;
        }
        let blancos = self.blancos_del_arrime(aliado, &actores, &BTreeMap::new());
        let arrime = self
            .arrime(aliado, &actores, &blancos, Some(&anterior), false)
            .unwrap_or(anterior);
        // Nadie espera para siempre: si ya nadie se acerca, salen.
        if rival_corre || self.listos_para_cargar(&arrime) {
            let evaluador = Evaluador::nuevo(self, aliado);
            self.lanzar(id, aliado, &evaluador, &actores, rival_corre);
            return;
        }
        self.poner_papeles(id, Self::papeles_del_arrime(&arrime));
    }

    /// Salen todos en el mismo pulso, con impulso; quien ya estaba trabado
    /// sigue peleando. Participan los que corren y los rivales que pueden
    /// alcanzarlos en esos pasos.
    fn lanzar(
        &mut self,
        id: IdComportamiento,
        aliado: bool,
        evaluador: &Evaluador,
        actores: &[IdFicha],
        contracarga: bool,
    ) {
        // Cada uno contra el rival de su puesto de ataque; quien no tiene
        // desde dónde atacar no corre.
        let atacan = self.acometen(aliado, actores);
        let ubicacion = self.puestos_de_ataque(evaluador, &atacan, None);
        let corren: BTreeSet<IdFicha> = ubicacion
            .keys()
            .copied()
            .filter(|f| !self.trabado(*f))
            .collect();
        // La carga se simula una vez. En una contracarga, contra la del
        // rival que ya corre: las dos se encuentran en el medio.
        let simulada = if contracarga {
            let casilla = |f: &IdFicha| {
                let p = self.ficha(*f)?.posicion;
                Some((*f, evaluador.indice_de(p)?))
            };
            let cargan: Vec<(IdFicha, usize)> = self
                .direccion
                .carrera
                .iter()
                .flat_map(|c| &c.corren)
                .filter(|r| self.ficha(**r).is_some_and(|r| r.aliado != aliado))
                .filter_map(casilla)
                .collect();
            let reciben: Vec<(IdFicha, usize)> = corren.iter().filter_map(casilla).collect();
            evaluador.simular_carga(
                &cargan,
                &reciben,
                false,
                Respuesta::Contracarga,
                Some(CARRERA),
            )
        } else {
            evaluador.simular_nuestra_carga(
                &corren.iter().copied().collect::<Vec<_>>(),
                Respuesta::Quieto,
                Some(CARRERA),
            )
        };
        let valor = simulada.as_ref().map(|s| s.valor);
        let alcance = u16::from(CARRERA) * 2 + 1;
        let rivales: Vec<IdFicha> = self
            .fichas
            .iter()
            .filter(|r| {
                r.aliado != aliado && r.pelea() && self.enterado(r.id) && !self.trabado(r.id)
            })
            .filter(|r| {
                corren
                    .iter()
                    .filter_map(|f| self.ficha(*f))
                    .any(|f| distancia(f.posicion, r.posicion) <= alcance)
            })
            .map(|r| r.id)
            .collect();
        // Quien no tiene desde dónde atacar entra a la pelea como libre.
        let sin_puesto: Vec<(IdFicha, Papel)> = self
            .direccion
            .comportamientos
            .get(&id)
            .into_iter()
            .flat_map(|b| &b.papeles)
            .filter(|(f, p)| matches!(p, Papel::Arrime { .. }) && !ubicacion.contains_key(f))
            .map(|(f, _)| (*f, Papel::Pelea))
            .collect();
        let papeles: BTreeMap<IdFicha, Papel> = sin_puesto
            .into_iter()
            .chain(ubicacion.iter().map(|(f, puesto)| {
                (
                    *f,
                    Papel::Carga {
                        blanco: puesto.blanco,
                        impulso: corren.contains(f),
                    },
                )
            }))
            .collect();
        self.poner_papeles(id, papeles);
        // El arrime ya se usó: la próxima carga se arrima de nuevo.
        for p in self
            .direccion
            .planes
            .iter_mut()
            .filter(|p| p.tipo.del_grupo() == aliado)
        {
            p.arrime = None;
        }
        if corren.is_empty() {
            return;
        }
        let c = self.direccion.carrera.get_or_insert_with(|| Carrera {
            pulsos: 0,
            corren: BTreeSet::new(),
            participantes: BTreeSet::new(),
            choque: false,
            caminos: BTreeMap::new(),
            contracargan: BTreeSet::new(),
        });
        if contracarga {
            c.contracargan.extend(corren.iter().copied());
        }
        if let Some(s) = simulada {
            c.caminos.extend(s.caminos);
        }
        c.corren.extend(corren.iter().copied());
        c.participantes.extend(corren.iter().copied());
        c.participantes.extend(rivales);
        self.sucesos.push(Suceso::Acometida {
            aliado,
            participantes: corren.into_iter().collect(),
            valor,
            contracarga,
        });
    }

    fn poner_papeles(&mut self, id: IdComportamiento, papeles: BTreeMap<IdFicha, Papel>) {
        for (f, p) in &papeles {
            if let Some(d) = self.direccion.direcciones.get_mut(f).filter(|d| d.id == id) {
                d.papel = *p;
            }
        }
        if let Some(b) = self.direccion.comportamientos.get_mut(&id) {
            b.papeles.extend(papeles);
        }
    }
}
