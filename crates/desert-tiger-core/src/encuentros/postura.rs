//! Postura: cuánto expone al bando una disposición imaginada y qué casillas lo
//! exponen menos.
//!
//! No hay formaciones programadas. El frente, el círculo o la línea en un paso
//! salen de buscar la disposición donde menos enemigos distintos pueden atacar
//! pronto a cada actor, con los aliados vecinos frenando al rival con su zona
//! de control.
use super::*;
use std::collections::VecDeque;

/// Horizonte, en pulsos, de los ataques que cuentan para la exposición.
pub(super) const HORIZONTE_EXPOSICION: u8 = 24;
/// Un bando entra en alerta si un enemigo puede atacarlo dentro de este plazo.
pub(super) const HORIZONTE_ALERTA: u8 = 12;
/// Ventana de simultaneidad: los ataques que llegan dentro de estos pulsos
/// desde el primero cuentan como un ataque conjunto.
const VENTANA_SIMULTANEA: u8 = 4;

/// Valor de un ataque que llega `retraso` pulsos después del primero. Lo que
/// pesa es cuántos pueden atacar juntos, no la distancia: alejarse corre todos
/// los tiempos por igual y no cierra ningún flanco.
fn valor_ataque(retraso: u8) -> u32 {
    u32::from(VENTANA_SIMULTANEA.saturating_add(1).saturating_sub(retraso))
}
/// Distancia máxima, en pulsos, de las casillas que se consideran para una
/// disposición.
pub(super) const ALCANCE_DISPOSICION: u8 = 7;
/// Peso del acercamiento frente a la exposición del defensor en guardia.
const AVANCE_DEFENSOR: u32 = 2;
/// Cuánto puede adelantarse un atacante al más rezagado del frente.
const TOLERANCIA_FRENTE: u8 = 1;

const SIN_LLEGADA: u8 = u8::MAX;

/// Grafo de casillas transitables del bando y sus actores, para evaluar
/// muchas disposiciones sin clonar el encuentro.
pub(super) struct Evaluador {
    posiciones: Vec<Posicion>,
    indice: BTreeMap<Posicion, usize>,
    /// Casillas a las que se puede dar un paso.
    pasos: Vec<Vec<usize>>,
    /// Casillas en contacto cuerpo a cuerpo.
    contactos: Vec<Vec<usize>>,
    /// Posiciones de los enemigos capaces y observados.
    fuentes: Vec<(IdFicha, usize)>,
    /// Actores propios: identidad, peso y si pueden moverse.
    miembros: Vec<(IdFicha, u32, bool)>,
    actuales: BTreeMap<IdFicha, Posicion>,
}

impl Evaluador {
    pub(super) fn nuevo(enc: &Encuentro, aliado: bool) -> Self {
        let propios: Vec<&Ficha> = enc
            .fichas
            .iter()
            .filter(|f| f.aliado == aliado && f.puede_actuar())
            .collect();
        let escena = propios
            .first()
            .and_then(|f| enc.escena_conocida_por(f.id))
            .unwrap_or_else(|| enc.clone());
        let posiciones: Vec<Posicion> = escena
            .voxeles()
            .map(|(p, _)| p)
            .filter(|p| escena.transitable(*p))
            .collect();
        let indice: BTreeMap<Posicion, usize> = posiciones
            .iter()
            .enumerate()
            .map(|(i, p)| (*p, i))
            .collect();
        let pasos = posiciones
            .iter()
            .map(|p| {
                escena
                    .vecinos_caminables(*p)
                    .into_iter()
                    .filter_map(|q| indice.get(&q).copied())
                    .collect()
            })
            .collect();
        let contactos = posiciones
            .iter()
            .map(|p| {
                escena
                    .vecinos(*p)
                    .into_iter()
                    .filter_map(|q| indice.get(&q).copied())
                    .collect()
            })
            .collect();
        let fuentes = enc
            .fichas
            .iter()
            .filter(|r| {
                r.aliado != aliado
                    && r.puede_actuar()
                    && propios
                        .iter()
                        .any(|m| enc.participante_observable_por(m, r))
            })
            .filter_map(|r| indice.get(&r.posicion).map(|i| (r.id, *i)))
            .collect();
        let lider = enc.lider(aliado);
        let miembros = enc
            .fichas
            .iter()
            .filter(|f| f.aliado == aliado && !f.cautivo && !f.salio && !f.muerto())
            .filter(|f| f.transportado_por.is_none())
            .map(|f| {
                let peso = if f.golpes >= 2 {
                    3
                } else {
                    2 + u32::from(lider == Some(f.id)) + u32::from(f.golpes == 1)
                };
                (f.id, peso, f.puede_actuar())
            })
            .collect();
        let actuales = enc
            .fichas
            .iter()
            .filter(|f| f.aliado == aliado)
            .map(|f| (f.id, f.posicion))
            .collect();
        Self {
            posiciones,
            indice,
            pasos,
            contactos,
            fuentes,
            miembros,
            actuales,
        }
    }

    pub(super) fn hay_rivales(&self) -> bool {
        !self.fuentes.is_empty()
    }

    /// Recorrido en anchura sobre el grafo de pasos, hasta `limite` pulsos.
    /// `bloqueadas` no se pueden pisar; desde `freno` no se sigue avanzando.
    fn inundar(
        &self,
        origen: usize,
        bloqueadas: &BTreeSet<usize>,
        freno: &BTreeSet<usize>,
        limite: u8,
    ) -> Vec<u8> {
        let mut tiempos = vec![SIN_LLEGADA; self.posiciones.len()];
        tiempos[origen] = 0;
        let mut cola = VecDeque::from([origen]);
        while let Some(a) = cola.pop_front() {
            let t = tiempos[a];
            if t >= limite || freno.contains(&a) {
                continue;
            }
            for &b in &self.pasos[a] {
                if tiempos[b] != SIN_LLEGADA || bloqueadas.contains(&b) {
                    continue;
                }
                tiempos[b] = t + 1;
                cola.push_back(b);
            }
        }
        tiempos
    }

    /// Llegadas de cada enemigo a cada casilla frente a la disposición dada.
    fn llegadas_rivales(&self, disposicion: &[(IdFicha, Posicion)], limite: u8) -> Vec<Vec<u8>> {
        let capaces: Vec<usize> = disposicion
            .iter()
            .filter(|(id, _)| self.movil(*id))
            .filter_map(|(_, p)| self.indice.get(p).copied())
            .collect();
        let bloqueadas: BTreeSet<usize> = capaces.iter().copied().collect();
        let freno: BTreeSet<usize> = capaces
            .iter()
            .flat_map(|i| self.contactos[*i].iter().copied())
            .collect();
        self.fuentes
            .iter()
            .map(|(_, s)| self.inundar(*s, &bloqueadas, &freno, limite))
            .collect()
    }

    fn movil(&self, id: IdFicha) -> bool {
        self.miembros.iter().any(|(m, _, movil)| *m == id && *movil)
    }
    fn peso(&self, id: IdFicha) -> u32 {
        self.miembros
            .iter()
            .find(|(m, _, _)| *m == id)
            .map(|(_, p, _)| *p)
            .unwrap_or(0)
    }

    /// Exposición de una disposición: por cada actor, la urgencia de los
    /// ataques que puede recibir de enemigos distintos, ponderada por lo que
    /// vale protegerlo. Los actores que no figuran no cuentan.
    pub(super) fn exposicion(&self, disposicion: &[(IdFicha, Posicion)]) -> u32 {
        let llegadas = self.llegadas_rivales(disposicion, HORIZONTE_EXPOSICION);
        let ocupadas: BTreeSet<usize> = disposicion
            .iter()
            .filter(|(id, _)| self.movil(*id))
            .filter_map(|(_, p)| self.indice.get(p).copied())
            .collect();
        let mut total = 0;
        for (id, p) in disposicion {
            let Some(&i) = self.indice.get(p) else {
                continue;
            };
            let mut tiempos: Vec<u8> = vec![];
            let mut fuentes = BTreeSet::new();
            for &c in &self.contactos[i] {
                if ocupadas.contains(&c) {
                    continue;
                }
                let llegan: Vec<(usize, u8)> = llegadas
                    .iter()
                    .enumerate()
                    .filter(|(_, t)| t[c] <= HORIZONTE_EXPOSICION)
                    .map(|(k, t)| (k, t[c]))
                    .collect();
                if let Some(t) = llegan.iter().map(|(_, t)| *t).min() {
                    tiempos.push(t);
                    fuentes.extend(llegan.iter().map(|(k, _)| *k));
                }
            }
            tiempos.sort();
            tiempos.truncate(fuentes.len());
            let primero = tiempos.first().copied().unwrap_or(0);
            let urgencia: u32 = tiempos.iter().map(|t| valor_ataque(t - primero)).sum();
            total += urgencia * self.peso(*id);
        }
        total
    }

    /// Disposición actual de todos los actores propios.
    fn actual(&self) -> Vec<(IdFicha, Posicion)> {
        self.miembros
            .iter()
            .filter_map(|(id, _, _)| self.actuales.get(id).map(|p| (*id, *p)))
            .collect()
    }

    /// Menor llegada de un enemigo a atacar a algún actor propio, y quién.
    pub(super) fn amenaza_mas_cercana(&self) -> Option<(u8, IdFicha, IdFicha)> {
        let disposicion = self.actual();
        let llegadas = self.llegadas_rivales(&[], HORIZONTE_ALERTA);
        let mut mejor = None;
        for (id, p) in &disposicion {
            if !self.movil(*id) {
                continue;
            }
            let Some(&i) = self.indice.get(p) else {
                continue;
            };
            for (k, t) in llegadas.iter().enumerate() {
                let llegada = std::iter::once(i)
                    .chain(self.contactos[i].iter().copied())
                    .map(|c| t[c])
                    .min()
                    .unwrap_or(SIN_LLEGADA);
                if llegada <= HORIZONTE_ALERTA && mejor.is_none_or(|(m, _, _)| llegada < m) {
                    mejor = Some((llegada, *id, self.fuentes[k].0));
                }
            }
        }
        mejor
    }

    /// Distancia en pasos desde cada casilla hasta el contacto con algún enemigo.
    fn distancia_al_contacto(&self, ocupadas: &BTreeSet<usize>) -> Vec<u8> {
        let mut tiempos = vec![SIN_LLEGADA; self.posiciones.len()];
        let mut cola = VecDeque::new();
        for (_, s) in &self.fuentes {
            for &c in &self.contactos[*s] {
                if tiempos[c] == SIN_LLEGADA {
                    tiempos[c] = 0;
                    cola.push_back(c);
                }
            }
        }
        while let Some(a) = cola.pop_front() {
            let t = tiempos[a];
            for &b in &self.pasos[a] {
                if tiempos[b] != SIN_LLEGADA || ocupadas.contains(&b) {
                    continue;
                }
                tiempos[b] = t.saturating_add(1);
                cola.push_back(b);
            }
        }
        tiempos
    }

    /// Un paso de cada actor indicado. Se decide en orden y cada uno cuenta con
    /// los pasos ya elegidos por los anteriores.
    ///
    /// El atacante siempre progresa hacia el contacto y la exposición elige
    /// entre las casillas que progresan; nadie se adelanta más de
    /// `TOLERANCIA_FRENTE` al más rezagado que puede avanzar, así que el frente
    /// sale de avanzar parejo. El defensor combina no exponerse con acercarse.
    pub(super) fn pasos_en_guardia(
        &self,
        actores: &[IdFicha],
        atacante: bool,
    ) -> BTreeMap<IdFicha, Posicion> {
        let rivales: BTreeSet<usize> = self.fuentes.iter().map(|(_, s)| *s).collect();
        let distancia = self.distancia_al_contacto(&rivales);
        let mut disposicion = self.actual();
        let indice_de = |id: IdFicha, d: &[(IdFicha, Posicion)]| {
            d.iter()
                .find(|(m, _)| *m == id)
                .and_then(|(_, p)| self.indice.get(p).copied())
        };
        // Ritmo del frente: la distancia del más rezagado que puede avanzar.
        let ocupadas_al_inicio: BTreeSet<usize> = disposicion
            .iter()
            .filter(|(m, _)| self.movil(*m))
            .filter_map(|(_, p)| self.indice.get(p).copied())
            .chain(rivales.iter().copied())
            .collect();
        let retaguardia = actores
            .iter()
            .filter_map(|id| indice_de(*id, &disposicion))
            .filter(|&o| {
                distancia[o] != SIN_LLEGADA
                    && self.pasos[o]
                        .iter()
                        .any(|&c| distancia[c] < distancia[o] && !ocupadas_al_inicio.contains(&c))
            })
            .map(|o| distancia[o])
            .max();
        let mut elegidos = BTreeMap::new();
        for &id in actores {
            let Some(k) = disposicion.iter().position(|(m, _)| *m == id) else {
                continue;
            };
            let Some(&origen) = self.indice.get(&disposicion[k].1) else {
                continue;
            };
            let ocupadas: BTreeSet<usize> = disposicion
                .iter()
                .filter(|(m, _)| *m != id && self.movil(*m))
                .filter_map(|(_, p)| self.indice.get(p).copied())
                .chain(rivales.iter().copied())
                .collect();
            let d = distancia[origen];
            let libres: Vec<usize> = std::iter::once(origen)
                .chain(
                    self.pasos[origen]
                        .iter()
                        .copied()
                        .filter(|c| !ocupadas.contains(c)),
                )
                .collect();
            let candidatas: Vec<usize> = if atacante && d != SIN_LLEGADA {
                let avanza = retaguardia.is_none_or(|r| d.saturating_add(TOLERANCIA_FRENTE) >= r);
                let progresan: Vec<usize> = libres
                    .iter()
                    .copied()
                    .filter(|&c| distancia[c] < d)
                    .collect();
                if avanza && !progresan.is_empty() {
                    progresan
                } else {
                    // Espera o se acomoda de costado, a la misma distancia.
                    libres.into_iter().filter(|&c| distancia[c] == d).collect()
                }
            } else {
                libres
            };
            let mut mejor: Option<(u32, usize)> = None;
            for c in candidatas {
                disposicion[k].1 = self.posiciones[c];
                let mut costo = self.exposicion(&disposicion);
                if !atacante {
                    costo += AVANCE_DEFENSOR * u32::from(distancia[c].min(40));
                }
                if mejor.is_none_or(|(m, _)| costo < m) {
                    mejor = Some((costo, c));
                }
            }
            let destino = mejor.map(|(_, c)| c).unwrap_or(origen);
            disposicion[k].1 = self.posiciones[destino];
            elegidos.insert(id, self.posiciones[destino]);
        }
        elegidos
    }

    /// Busca la disposición de menor exposición para los actores indicados,
    /// entre casillas a las que cada uno llega antes que los enemigos. Ubica a
    /// los actores de a uno, del más valioso al menos, y cada uno elige la
    /// casilla que menos expone al conjunto ya ubicado.
    pub(super) fn disposicion(&self, actores: &[IdFicha]) -> Option<BTreeMap<IdFicha, Posicion>> {
        let rivales: BTreeSet<usize> = self.fuentes.iter().map(|(_, s)| *s).collect();
        // Llegada rival a cada casilla sin freno propio: hay que llegar antes.
        let sueltas = self.llegadas_rivales(&[], SIN_LLEGADA - 1);
        let rival_en = |c: usize| sueltas.iter().map(|t| t[c]).min().unwrap_or(SIN_LLEGADA);
        let mut orden: Vec<IdFicha> = actores.to_vec();
        orden.sort_by_key(|id| (std::cmp::Reverse(self.peso(*id)), *id));
        // Los actores que no se mueven (caídos) siguen donde están.
        let mut ubicados: Vec<(IdFicha, Posicion)> = self
            .miembros
            .iter()
            .filter(|(id, _, movil)| !movil && !actores.contains(id))
            .filter_map(|(id, _, _)| self.actuales.get(id).map(|p| (*id, *p)))
            .collect();
        let mut tomadas = BTreeSet::new();
        for id in orden {
            let origen = *self.indice.get(self.actuales.get(&id)?)?;
            let propias = self.inundar(origen, &rivales, &BTreeSet::new(), ALCANCE_DISPOSICION);
            let mut mejor: Option<(u32, u8, usize)> = None;
            for (c, &t) in propias.iter().enumerate() {
                if t == SIN_LLEGADA || tomadas.contains(&c) || (c != origen && t >= rival_en(c)) {
                    continue;
                }
                ubicados.push((id, self.posiciones[c]));
                let costo = self.exposicion(&ubicados);
                ubicados.pop();
                let clave = (costo, t, c);
                if mejor.is_none_or(|m| clave < m) {
                    mejor = Some(clave);
                }
            }
            let (_, _, c) = mejor?;
            tomadas.insert(c);
            ubicados.push((id, self.posiciones[c]));
        }
        Some(
            ubicados
                .into_iter()
                .filter(|(id, _)| actores.contains(id))
                .collect(),
        )
    }

    /// Casillas libres en contacto con algún enemigo, con el enemigo.
    pub(super) fn casillas_de_ataque(&self) -> Vec<(Posicion, IdFicha)> {
        let rivales: BTreeSet<usize> = self.fuentes.iter().map(|(_, s)| *s).collect();
        let mut v = vec![];
        for (id, s) in &self.fuentes {
            for &c in &self.contactos[*s] {
                if !rivales.contains(&c) {
                    v.push((self.posiciones[c], *id));
                }
            }
        }
        v
    }

    /// Pasos que tarda `ficha` en llegar a cada casilla, sin cruzar enemigos.
    pub(super) fn llegadas_de(&self, ficha: IdFicha) -> BTreeMap<Posicion, u8> {
        let rivales: BTreeSet<usize> = self.fuentes.iter().map(|(_, s)| *s).collect();
        let Some(&origen) = self.actuales.get(&ficha).and_then(|p| self.indice.get(p)) else {
            return BTreeMap::new();
        };
        self.inundar(origen, &rivales, &BTreeSet::new(), SIN_LLEGADA - 1)
            .into_iter()
            .enumerate()
            .filter(|(_, t)| *t != SIN_LLEGADA)
            .map(|(c, t)| (self.posiciones[c], t))
            .collect()
    }
}

impl Encuentro {
    pub fn en_alerta(&self, aliado: bool) -> bool {
        self.alerta.contains(&aliado)
    }
    /// Un bando entra en alerta cuando un enemigo conocido puede atacar a uno
    /// de los suyos dentro del horizonte de alerta. La alerta no se pierde.
    pub(super) fn actualizar_alerta(&mut self) {
        for aliado in [true, false] {
            if self.alerta.contains(&aliado) {
                continue;
            }
            let evaluador = Evaluador::nuevo(self, aliado);
            if let Some((_, ficha, rival)) = evaluador.amenaza_mas_cercana() {
                self.alerta.insert(aliado);
                self.sucesos.push(Suceso::Alerta {
                    aliado,
                    ficha,
                    rival,
                });
            }
        }
    }
    /// Pasos de quienes avanzan o esperan en guardia: los actores con papel
    /// genérico de combate. Un bando en alerta avanza buscando no exponerse;
    /// los defensores que todavía no están en alerta esperan.
    pub(super) fn calcular_pasos_guardia(&mut self) {
        self.pasos_guardia.clear();
        for aliado in [true, false] {
            let actores: Vec<IdFicha> = self
                .fichas
                .iter()
                .filter(|f| f.aliado == aliado && f.puede_actuar())
                .filter(|f| {
                    self.direcciones.get(&f.id).is_some_and(|d| {
                        matches!(d.papel, Papel::Combatiente | Papel::Explorador)
                            && self
                                .planes
                                .iter()
                                .find(|p| p.id == d.plan)
                                .is_some_and(|p| !self.plan_en_salida(p))
                    })
                })
                .map(|f| f.id)
                .collect();
            if actores.is_empty() {
                continue;
            }
            if !self.alerta.contains(&aliado) {
                if !aliado {
                    for id in actores {
                        if let Some(f) = self.ficha(id) {
                            self.pasos_guardia.insert(id, f.posicion);
                        }
                    }
                }
                continue;
            }
            let evaluador = Evaluador::nuevo(self, aliado);
            if !evaluador.hay_rivales() {
                continue;
            }
            let pasos = evaluador.pasos_en_guardia(&actores, aliado);
            self.pasos_guardia.extend(pasos);
        }
    }
}
