//! Postura: cuánto expone al bando una disposición imaginada y qué casillas lo
//! exponen menos.
//!
//! No hay formaciones programadas. El frente, el círculo o la línea en un paso
//! salen de buscar la disposición donde menos enemigos distintos pueden atacar
//! pronto a cada actor, con los aliados vecinos frenando al rival con su zona
//! de control.
//!
//! También planifica los movimientos tácticos del pulso: cada actor con un
//! destino recibe una ruta que evita las casillas que el rival alcanza antes
//! de que el actor pase por ellas. El movimiento, la evaluación de un
//! repliegue y la flecha que ve el jugador salen de esa misma ruta.
use super::*;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

/// Horizonte, en pulsos, de los ataques que cuentan para la exposición.
pub(super) const HORIZONTE_EXPOSICION: u8 = 24;
/// Un bando entra en alerta si un enemigo puede atacarlo dentro de este plazo.
pub(super) const HORIZONTE_ALERTA: u8 = 12;
/// Ventana de simultaneidad: los ataques que llegan dentro de estos pulsos
/// desde el primero cuentan como un ataque conjunto.
const VENTANA_SIMULTANEA: u8 = 4;

/// Ataques que llegan dentro de este plazo son inminentes: pesan más.
const HORIZONTE_CHOQUE: u8 = 3;

/// Valor de un ataque que llega en `t` pulsos, `retraso` después del primero.
/// Pesa sobre todo cuántos pueden atacar juntos: alejarse corre todos los
/// tiempos por igual y no cierra ningún flanco. Lo inminente suma, porque
/// quien queda primero en el camino de una carga la recibe antes que nadie.
fn valor_ataque(t: u8, retraso: u8) -> u32 {
    u32::from(VENTANA_SIMULTANEA.saturating_add(1).saturating_sub(retraso))
        + u32::from(HORIZONTE_CHOQUE.saturating_add(1).saturating_sub(t))
}
/// Aciertos sobre 20 de un ataque parejo (dado + 0 ≥ 10 + 0).
const ACIERTO_BASE: u32 = 11;
/// Chance relativa de acertar (en vigésimos) contra un blanco con `apoyo`
/// compañeros que también tocan al atacante: cada uno suma 1 a su defensa.
fn acierto_relativo(apoyo: u32) -> u32 {
    ACIERTO_BASE.saturating_sub(apoyo).max(1)
}
/// Costo extra de pasar por una casilla que el rival alcanza antes o a la vez.
const RIESGO_REPLIEGUE: u32 = 6;
const RIESGO_RESCATE: u32 = 3;
/// Costo de cada reacción que provoca salir de una casilla en contacto con
/// un rival: quien se aleja de un enemigo pegado recibe su golpe.
const RIESGO_REACCION: u32 = 10;
/// Peso, por pulso, del margen que deja un refugio antes de que llegue el rival.
const PESO_MARGEN: u32 = 2;
/// Costo extra de pasar por la casilla de un aliado: se puede, porque se
/// mueve, pero si hay un rodeo libre conviene tomarlo.
const COSTO_ALIADO: u32 = 2;
/// Pasadas de reajuste de una disposición.
const PASADAS_DISPOSICION: usize = 3;

/// Seguimiento de la distancia entre bandos: la menor separación (pasos hasta
/// el choque) desde el último acercamiento y los pulsos sin acortarla.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Medicion {
    pub menor: u8,
    pub pulsos: u8,
}
impl Default for Medicion {
    fn default() -> Self {
        Self {
            menor: SIN_LLEGADA,
            pulsos: 0,
        }
    }
}

/// Ruta planificada para el pulso: hacia dónde va un actor y por dónde.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Movimiento {
    /// Casilla de partida al planificar.
    pub desde: Posicion,
    pub destino: Posicion,
    /// Casillas a recorrer, sin la de partida. Vacía si se queda.
    pub ruta: Vec<Posicion>,
}

/// Nodo de una búsqueda de rutas: costo acumulado, pulsos y casilla previa.
#[derive(Clone, Copy)]
struct Nodo {
    costo: u32,
    tiempo: u8,
    previo: usize,
}
const SIN_NODO: Nodo = Nodo {
    costo: u32::MAX,
    tiempo: SIN_LLEGADA,
    previo: usize::MAX,
};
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
            // Cada lugar de ataque: cuándo llega el rival y cuántos de los
            // nuestros, además del actor, lo tocan (su apoyo en defensa).
            let mut lugares: Vec<(u8, u32)> = vec![];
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
                    let apoyo = self.contactos[c]
                        .iter()
                        .filter(|q| **q != i && ocupadas.contains(q))
                        .count();
                    lugares.push((t, u32::try_from(apoyo).unwrap_or(u32::MAX)));
                    fuentes.extend(llegan.iter().map(|(k, _)| *k));
                }
            }
            // El rival elige los lugares que primero alcanza y, entre ellos,
            // los menos apoyados.
            lugares.sort();
            lugares.truncate(fuentes.len());
            let primero = lugares.first().map(|(t, _)| *t).unwrap_or(0);
            let urgencia: u32 = lugares
                .iter()
                .map(|(t, apoyo)| valor_ataque(*t, t - primero) * acierto_relativo(*apoyo))
                .sum();
            total += urgencia * self.peso(*id);
        }
        total / ACIERTO_BASE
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

    /// Cuándo puede un rival estar en contacto con cada casilla, frente a la
    /// disposición actual del bando.
    fn amenaza(&self) -> Vec<u8> {
        let llegadas = self.llegadas_rivales(&self.actual(), SIN_LLEGADA - 1);
        (0..self.posiciones.len())
            .map(|c| {
                std::iter::once(c)
                    .chain(self.contactos[c].iter().copied())
                    .flat_map(|q| llegadas.iter().map(move |t| t[q]))
                    .min()
                    .unwrap_or(SIN_LLEGADA)
            })
            .collect()
    }

    /// Rutas desde `origen` hasta `limite` pulsos: cada paso cuesta 1 y
    /// `riesgo` más si el rival puede estar en contacto con esa casilla cuando
    /// el actor llega. Salir de la casilla de partida cuesta una reacción por
    /// cada rival pegado. No se cruzan casillas de enemigos.
    fn rutas(&self, origen: usize, riesgo: u32, amenaza: &[u8], limite: u8) -> Vec<Nodo> {
        let rivales: BTreeSet<usize> = self.fuentes.iter().map(|(_, s)| *s).collect();
        let aliados: BTreeSet<usize> = self
            .actuales
            .iter()
            .filter(|(id, _)| self.movil(**id))
            .filter_map(|(_, p)| self.indice.get(p).copied())
            .filter(|c| *c != origen)
            .collect();
        let reacciones = u32::try_from(
            self.contactos[origen]
                .iter()
                .filter(|c| rivales.contains(c))
                .count(),
        )
        .unwrap_or(u32::MAX);
        let mut nodos = vec![SIN_NODO; self.posiciones.len()];
        nodos[origen] = Nodo {
            costo: 0,
            tiempo: 0,
            previo: origen,
        };
        let mut cola = BinaryHeap::from([Reverse((0u32, origen))]);
        while let Some(Reverse((costo, a))) = cola.pop() {
            if costo > nodos[a].costo || nodos[a].tiempo >= limite {
                continue;
            }
            let tiempo = nodos[a].tiempo + 1;
            for &b in &self.pasos[a] {
                if rivales.contains(&b) {
                    continue;
                }
                let salida = if a == origen {
                    RIESGO_REACCION * reacciones
                } else {
                    0
                };
                let costo_b = costo
                    + 1
                    + salida
                    + if amenaza[b] <= tiempo { riesgo } else { 0 }
                    + if aliados.contains(&b) {
                        COSTO_ALIADO
                    } else {
                        0
                    };
                if costo_b < nodos[b].costo {
                    nodos[b] = Nodo {
                        costo: costo_b,
                        tiempo,
                        previo: a,
                    };
                    cola.push(Reverse((costo_b, b)));
                }
            }
        }
        nodos
    }

    /// Casillas desde la partida (excluida) hasta `destino`.
    fn camino(&self, nodos: &[Nodo], destino: usize) -> Vec<Posicion> {
        if nodos[destino].costo == u32::MAX {
            return vec![];
        }
        let mut camino = vec![];
        let mut c = destino;
        while nodos[c].previo != c {
            camino.push(self.posiciones[c]);
            c = nodos[c].previo;
        }
        camino.reverse();
        camino
    }

    fn origen(&self, id: IdFicha) -> Option<usize> {
        self.actuales
            .get(&id)
            .and_then(|p| self.indice.get(p).copied())
    }

    /// Busca la disposición de menor costo para los actores indicados: la
    /// exposición del conjunto más el trayecto de cada uno, que encarece
    /// pasar cerca del rival. Solo cuentan las casillas a las que cada uno
    /// llega antes de que el rival pueda alcanzarlas. Ubica de a uno, del más valioso al menos, y
    /// después cada actor vuelve a elegir sabiendo dónde quedaron los demás.
    pub(super) fn disposicion(&self, actores: &[IdFicha]) -> Option<BTreeMap<IdFicha, Posicion>> {
        let amenaza = self.amenaza();
        let mut orden: Vec<IdFicha> = actores.to_vec();
        orden.sort_by_key(|id| (Reverse(self.peso(*id)), *id));
        let trayectos: Vec<Vec<Nodo>> = orden
            .iter()
            .map(|id| {
                self.origen(*id)
                    .map(|o| self.rutas(o, RIESGO_REPLIEGUE, &amenaza, ALCANCE_DISPOSICION))
            })
            .collect::<Option<_>>()?;
        // Los que no se mueven (caídos) siguen donde están.
        let fijos: Vec<(IdFicha, Posicion)> = self
            .miembros
            .iter()
            .filter(|(id, _, movil)| !movil && !actores.contains(id))
            .filter_map(|(id, _, _)| self.actuales.get(id).map(|p| (*id, *p)))
            .collect();
        let mut elegidas: Vec<Option<usize>> = vec![None; orden.len()];
        let elegir = |k: usize, elegidas: &[Option<usize>]| -> Option<usize> {
            let mut base: Vec<(IdFicha, Posicion)> = fijos.clone();
            base.extend(
                elegidas
                    .iter()
                    .enumerate()
                    .filter(|(j, _)| *j != k)
                    .filter_map(|(j, c)| c.map(|c| (orden[j], self.posiciones[c]))),
            );
            let tomadas: BTreeSet<usize> = elegidas
                .iter()
                .enumerate()
                .filter(|(j, _)| *j != k)
                .filter_map(|(_, c)| *c)
                .collect();
            let mut mejor: Option<(u32, usize)> = None;
            let origen = self.origen(orden[k]);
            for (c, nodo) in trayectos[k].iter().enumerate() {
                // Solo sirve una casilla a la que se llega antes de que el
                // rival pueda alcanzarla; quedarse siempre es posible.
                let a_tiempo = Some(c) == origen || nodo.tiempo < amenaza[c];
                if nodo.costo == u32::MAX || tomadas.contains(&c) || !a_tiempo {
                    continue;
                }
                base.push((orden[k], self.posiciones[c]));
                let costo = self.exposicion(&base) + nodo.costo;
                base.pop();
                if mejor.is_none_or(|(m, mc)| (costo, c) < (m, mc)) {
                    mejor = Some((costo, c));
                }
            }
            mejor.map(|(_, c)| c)
        };
        for k in 0..orden.len() {
            elegidas[k] = Some(elegir(k, &elegidas)?);
        }
        for _ in 0..PASADAS_DISPOSICION {
            let mut cambio = false;
            for k in 0..orden.len() {
                let c = elegir(k, &elegidas)?;
                if elegidas[k] != Some(c) {
                    elegidas[k] = Some(c);
                    cambio = true;
                }
            }
            if !cambio {
                break;
            }
        }
        Some(
            orden
                .iter()
                .zip(elegidas)
                .filter_map(|(id, c)| c.map(|c| (*id, self.posiciones[c])))
                .collect(),
        )
    }

    /// Casillas libres en contacto con algún enemigo, con el enemigo. Una
    /// casilla ocupada por un aliado no está libre.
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

    /// Casilla de ataque para `ficha`: la preferida si sigue libre junto a un
    /// enemigo admitido, si no la que alcanza antes. Ignora las `tomadas` por
    /// otros y las ocupadas por aliados.
    fn casilla_de_ataque(
        &self,
        ficha: IdFicha,
        preferida: Posicion,
        admite: impl Fn(IdFicha) -> bool,
        tomadas: &BTreeSet<Posicion>,
    ) -> Option<Posicion> {
        let propia = self.actuales.get(&ficha).copied();
        let ocupadas: BTreeSet<Posicion> = self
            .actuales
            .iter()
            .filter(|(id, _)| **id != ficha && self.movil(**id))
            .map(|(_, p)| *p)
            .collect();
        let libres: Vec<Posicion> = self
            .casillas_de_ataque()
            .into_iter()
            .filter(|(q, r)| {
                admite(*r) && !tomadas.contains(q) && (Some(*q) == propia || !ocupadas.contains(q))
            })
            .map(|(q, _)| q)
            .collect();
        if libres.contains(&preferida) {
            return Some(preferida);
        }
        let llegadas = self.llegadas_de(ficha);
        libres
            .into_iter()
            .filter_map(|q| llegadas.get(&q).map(|t| (*t, distancia(q, preferida), q)))
            .min()
            .map(|(_, _, q)| q)
    }

    /// Movimiento de `ficha` hacia el más barato de los `destinos`, por la
    /// ruta de menor riesgo.
    fn movimiento(
        &self,
        ficha: IdFicha,
        destinos: &[Posicion],
        riesgo: u32,
        amenaza: &[u8],
    ) -> Option<Movimiento> {
        let origen = self.origen(ficha)?;
        let nodos = self.rutas(origen, riesgo, amenaza, SIN_LLEGADA - 1);
        let (_, d) = destinos
            .iter()
            .filter_map(|q| self.indice.get(q).copied())
            .filter(|d| nodos[*d].costo != u32::MAX)
            .map(|d| (nodos[d].costo, d))
            .min()?;
        Some(Movimiento {
            desde: self.posiciones[origen],
            destino: self.posiciones[d],
            ruta: self.camino(&nodos, d),
        })
    }

    /// Refugio para quien lleva a un caído: la casilla alcanzable más lejos
    /// del alcance rival (detrás de los suyos, el rival tarda más), pesado
    /// contra el trayecto. El riesgo de ser alcanzado en el camino ya está en
    /// el costo de la ruta.
    fn refugio(&self, ficha: IdFicha, amenaza: &[u8]) -> Option<Movimiento> {
        let origen = self.origen(ficha)?;
        let nodos = self.rutas(origen, RIESGO_REPLIEGUE, amenaza, ALCANCE_DISPOSICION);
        let (_, d) = nodos
            .iter()
            .enumerate()
            .filter(|(_, n)| n.costo != u32::MAX)
            .map(|(c, n)| {
                let falta = u32::from(HORIZONTE_ALERTA - amenaza[c].min(HORIZONTE_ALERTA));
                (n.costo + PESO_MARGEN * falta, c)
            })
            .min()?;
        Some(Movimiento {
            desde: self.posiciones[origen],
            destino: self.posiciones[d],
            ruta: self.camino(&nodos, d),
        })
    }

    /// Casillas en contacto con `p`.
    fn contactos_de(&self, p: Posicion) -> Vec<Posicion> {
        self.indice
            .get(&p)
            .map(|i| {
                self.contactos[*i]
                    .iter()
                    .map(|c| self.posiciones[*c])
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Pasos que tarda `ficha` en llegar a cada casilla, sin cruzar enemigos.
    pub(super) fn llegadas_de(&self, ficha: IdFicha) -> BTreeMap<Posicion, u8> {
        let rivales: BTreeSet<usize> = self.fuentes.iter().map(|(_, s)| *s).collect();
        let Some(origen) = self.origen(ficha) else {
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
    /// Mide cuánto le falta a la banda para chocar con el grupo y cuenta los
    /// pulsos en que nadie acortó esa distancia: la base del empate.
    pub(super) fn actualizar_medicion(&mut self) {
        let separacion = Evaluador::nuevo(self, true)
            .amenaza_mas_cercana()
            .map_or(SIN_LLEGADA, |(t, _, _)| t);
        let m = &mut self.medicion;
        if separacion < m.menor {
            m.menor = separacion;
            m.pulsos = 0;
        } else {
            m.pulsos = m.pulsos.saturating_add(1);
        }
    }
    /// Si ningún rival capaz está en contacto con `q`: desde ahí se puede
    /// actuar y volver a moverse sin provocar reacciones.
    pub(super) fn sin_rivales_encima(&self, q: Posicion, aliado: bool) -> bool {
        !self
            .fichas
            .iter()
            .any(|r| r.aliado != aliado && r.puede_actuar() && self.contacto(q, r.posicion))
    }
    /// Ruta que le queda a `ficha` en el movimiento planificado del pulso.
    /// Vacía si la ficha salió de su ruta (por ejemplo, porque cedió).
    pub fn ruta_planeada(&self, ficha: IdFicha) -> Vec<Posicion> {
        let (Some(m), Some(f)) = (self.movimientos.get(&ficha), self.ficha(ficha)) else {
            return vec![];
        };
        if f.posicion == m.desde {
            return m.ruta.clone();
        }
        match m.ruta.iter().position(|p| *p == f.posicion) {
            Some(k) => m.ruta[k + 1..].to_vec(),
            None => vec![],
        }
    }

    /// Movimientos tácticos del pulso, después de repartir papeles.
    ///
    /// - Quien tiene papel genérico de combate avanza o espera en guardia: el
    ///   bando en alerta busca no exponerse; los defensores sin alerta esperan.
    /// - Quien tiene un destino en un comportamiento de combate (línea,
    ///   cobertura, casilla de ataque, caído a recoger) recibe la ruta de
    ///   menor riesgo hasta él. Las casillas de ataque no se repiten.
    pub(super) fn planificar_movimientos(&mut self) {
        self.movimientos.clear();
        for aliado in [true, false] {
            let capaces: Vec<(IdFicha, Posicion, Papel, bool)> = self
                .fichas
                .iter()
                .filter(|f| f.aliado == aliado && f.puede_actuar())
                .filter_map(|f| {
                    let d = self.direcciones.get(&f.id)?;
                    let plan = self.planes.iter().find(|p| p.id == d.plan)?;
                    if self.plan_en_salida(plan) {
                        return None;
                    }
                    let combate = self
                        .comportamiento(d.id)
                        .is_some_and(|b| b.tipo.es_combate());
                    Some((f.id, f.posicion, d.papel, combate))
                })
                .collect();
            let guardia: Vec<IdFicha> = capaces
                .iter()
                .filter(|(_, _, papel, combate)| {
                    !combate && matches!(papel, Papel::Combatiente | Papel::Explorador)
                })
                .map(|(id, _, _, _)| *id)
                .collect();
            if !self.alerta.contains(&aliado) {
                if !aliado {
                    for (id, posicion, _, _) in &capaces {
                        if guardia.contains(id) {
                            self.movimientos.insert(
                                *id,
                                Movimiento {
                                    desde: *posicion,
                                    destino: *posicion,
                                    ruta: vec![],
                                },
                            );
                        }
                    }
                }
                continue;
            }
            let evaluador = Evaluador::nuevo(self, aliado);
            if !evaluador.hay_rivales() {
                continue;
            }
            for (id, paso) in evaluador.pasos_en_guardia(&guardia, aliado) {
                let Some(desde) = self.ficha(id).map(|f| f.posicion) else {
                    continue;
                };
                self.movimientos.insert(
                    id,
                    Movimiento {
                        desde,
                        destino: paso,
                        ruta: if desde == paso { vec![] } else { vec![paso] },
                    },
                );
            }
            let amenaza = evaluador.amenaza();
            let mut tomadas = BTreeSet::new();
            for &(id, _, papel, combate) in &capaces {
                if !combate {
                    continue;
                }
                let destino = match papel {
                    Papel::Linea(q) | Papel::Cubridor(q) => Some((vec![q], RIESGO_REPLIEGUE)),
                    Papel::Carga { casilla, .. } => evaluador
                        .casilla_de_ataque(id, casilla, |_| true, &tomadas)
                        .map(|q| (vec![q], 0)),
                    Papel::Asalto { jefe, casilla } => evaluador
                        .casilla_de_ataque(id, casilla, |r| r == jefe, &tomadas)
                        .or_else(|| evaluador.casilla_de_ataque(id, casilla, |_| true, &tomadas))
                        .map(|q| (vec![q], 0)),
                    Papel::Portador(caido) if !self.cargando(id) => self.ficha(caido).map(|c| {
                        let libres = evaluador
                            .contactos_de(c.posicion)
                            .into_iter()
                            .filter(|q| self.sin_rivales_encima(*q, aliado))
                            .collect();
                        (libres, RIESGO_RESCATE)
                    }),
                    Papel::Portador(_) => {
                        if let Some(m) = evaluador.refugio(id, &amenaza) {
                            self.movimientos.insert(id, m);
                        }
                        None
                    }
                    _ => None,
                };
                let Some((destinos, riesgo)) = destino else {
                    continue;
                };
                if let Some(m) = evaluador.movimiento(id, &destinos, riesgo, &amenaza) {
                    if matches!(papel, Papel::Carga { .. } | Papel::Asalto { .. }) {
                        tomadas.insert(m.destino);
                    }
                    self.movimientos.insert(id, m);
                }
            }
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::super::IdEspacio;
    use super::super::combate::pruebas::{campamento, ubicar};
    use super::*;

    fn posicion(e: &Encuentro, id: u16) -> Posicion {
        e.fichas.iter().find(|f| f.id.0 == id).unwrap().posicion
    }
    fn costo_de_retroceder(e: &Encuentro) -> u32 {
        let ev = Evaluador::nuevo(e, true);
        let amenaza = ev.amenaza();
        let origen = ev.origen(IdFicha(0)).unwrap();
        let nodos = ev.rutas(origen, 0, &amenaza, 3);
        let atras = Posicion {
            x: posicion(e, 0).x - 1,
            ..posicion(e, 0)
        };
        nodos[ev.indice[&atras]].costo
    }
    #[test]
    fn salir_del_contacto_cuesta_una_reaccion_por_rival() {
        let mut e = campamento(3, 1, 0);
        e.espacios_descubiertos.insert(IdEspacio(1));
        ubicar(&mut e, &[(0, 9, 8), (4, 10, 8), (3, 14, 12)]);
        assert_eq!(costo_de_retroceder(&e), 1 + RIESGO_REACCION);
        // Sin nadie pegado, el mismo paso cuesta solo el paso.
        ubicar(&mut e, &[(4, 13, 8)]);
        assert_eq!(costo_de_retroceder(&e), 1);
    }
    #[test]
    fn refugio_aleja_al_portador_del_rival() {
        let mut e = campamento(3, 1, 0);
        e.espacios_descubiertos.insert(IdEspacio(1));
        ubicar(&mut e, &[(0, 9, 8), (4, 12, 8), (3, 14, 12)]);
        let ev = Evaluador::nuevo(&e, true);
        let amenaza = ev.amenaza();
        let m = ev.refugio(IdFicha(0), &amenaza).unwrap();
        let antes = amenaza[ev.indice[&m.desde]];
        let despues = amenaza[ev.indice[&m.destino]];
        assert!(
            despues > antes,
            "el refugio deja más margen: {antes} -> {despues} en {:?}",
            m.destino
        );
    }
}
