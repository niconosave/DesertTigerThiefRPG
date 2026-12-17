//! Postura: cómo le iría al bando el choque con una disposición imaginada y
//! qué casillas le convienen.
//!
//! La guardia busca la disposición con el mejor intercambio de golpes cuando
//! el rival llega: los golpes que recibimos contra los que devolvemos. Cada
//! rival toma el lugar de ataque que alcanza primero, con los nuestros
//! frenándolo con su zona de control; cada uno de los nuestros golpea una vez
//! si toca a algún atacante. La formación de Juntos, en cambio, sigue pasos
//! simples (ver `formacion`).
//!
//! También planifica los movimientos tácticos del pulso: cada actor con un
//! destino recibe una ruta que evita las casillas que el rival alcanza antes
//! de que el actor pase por ellas. El movimiento, la evaluación de un
//! repliegue y la flecha que ve el jugador salen de esa misma ruta.
use super::*;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

mod formacion;
pub(in crate::encuentros) use formacion::Formacion;

/// Horizonte, en pulsos, de las llegadas rivales que se calculan para el
/// intercambio.
pub(in crate::encuentros) const HORIZONTE_EXPOSICION: u8 = 24;
/// Un bando entra en alerta si un enemigo puede atacarlo dentro de este plazo.
pub(in crate::encuentros) const HORIZONTE_ALERTA: u8 = 12;
/// Ventana del choque: los golpes que llegan dentro de estos pulsos desde el
/// primer choque del bando cuentan como un mismo choque.
const VENTANA_SIMULTANEA: u8 = 4;

/// Golpes que llegan dentro de este plazo desde el primer choque del bando
/// son inminentes: pesan más.
const HORIZONTE_CHOQUE: u8 = 3;

/// Valor de un golpe, dado o recibido, `adelanto` pulsos después del primer
/// choque del bando. Lo que llega fuera de la ventana no es parte del choque.
/// Lo inminente pesa más, porque quien queda primero en el camino de una
/// carga la recibe antes que los suyos. El tiempo es relativo: alejarse todos
/// juntos corre todos los tiempos por igual y no cambia nada.
fn valor_choque(adelanto: u8) -> i64 {
    if adelanto > VENTANA_SIMULTANEA {
        return 0;
    }
    i64::from(VENTANA_SIMULTANEA + 1 - adelanto)
        + i64::from(HORIZONTE_CHOQUE.saturating_add(1).saturating_sub(adelanto))
}
/// Valor de un golpe que devolvemos, frente al peso de los nuestros (2 para
/// un actor sano): un intercambio parejo queda cerca de cero.
const PESO_REPLICA: i64 = 2;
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
/// Cuántos pulsos más que hasta la casilla de ataque más cercana vale la
/// pena caminar por una libre; más que eso es un rodeo.
const RODEO_MAXIMO: u8 = 3;
/// En una carga, cuántos pulsos antes que el más lento puede llegar alguien.
const LLEGADA_PAREJA: usize = 1;

/// Ruta planificada para el pulso: hacia dónde va un actor y por dónde.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::encuentros) struct Movimiento {
    /// Casilla de partida al planificar.
    pub desde: Posicion,
    pub destino: Posicion,
    /// Casillas a recorrer, sin la de partida. Vacía si se queda.
    pub ruta: Vec<Posicion>,
    /// Este pulso aguarda en su lugar sin abandonar la ruta (en una carga,
    /// para no llegar antes que los demás).
    pub espera: bool,
}
impl Movimiento {
    /// Casilla a la que avanza este pulso, si avanza.
    pub fn siguiente(&self) -> Option<Posicion> {
        if self.espera {
            None
        } else {
            self.ruta.first().copied()
        }
    }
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
pub(in crate::encuentros) const ALCANCE_DISPOSICION: u8 = 7;
/// Peso del acercamiento frente al intercambio del defensor en guardia.
const AVANCE_DEFENSOR: u32 = 2;
/// Cuánto puede adelantarse un atacante al más rezagado del frente.
const TOLERANCIA_FRENTE: u8 = 1;

const SIN_LLEGADA: u8 = u8::MAX;

/// Posición de cada casilla en `Evaluador::posiciones`, en una tabla densa
/// por casilla: se consulta como el `BTreeMap` que reemplaza.
pub(in crate::encuentros) struct IndicePosiciones {
    dims: super::mundo::Dimensiones,
    tabla: Vec<usize>,
}

impl IndicePosiciones {
    fn nuevo(dims: super::mundo::Dimensiones, posiciones: &[Posicion]) -> Self {
        let mut tabla = vec![usize::MAX; dims.total()];
        for (i, p) in posiciones.iter().enumerate() {
            if let Some(c) = dims.casilla(*p) {
                tabla[c.indice()] = i;
            }
        }
        Self { dims, tabla }
    }

    #[inline]
    pub(in crate::encuentros) fn get(&self, p: &Posicion) -> Option<&usize> {
        let i = self.tabla.get(self.dims.casilla(*p)?.indice())?;
        (*i != usize::MAX).then_some(i)
    }
}

impl std::ops::Index<&Posicion> for IndicePosiciones {
    type Output = usize;
    fn index(&self, p: &Posicion) -> &usize {
        self.get(p).expect("casilla fuera del evaluador")
    }
}

/// Grafo de casillas transitables del bando y sus actores, para evaluar
/// muchas disposiciones sin clonar el encuentro.
pub(in crate::encuentros) struct Evaluador {
    /// Lo que depende solo del lugar conocido: se guarda en la pizarra por
    /// grafo y se comparte entre evaluadores.
    base: std::sync::Arc<EsqueletoEvaluador>,
    /// Posiciones de los enemigos capaces y observados.
    fuentes: Vec<(IdFicha, usize)>,
    /// Actores propios: identidad, peso y si pueden moverse.
    miembros: Vec<(IdFicha, u32, bool)>,
    /// Casillas con gente en pie que no pelea (la calle, sirvientes): no
    /// se las puede pisar ni sirven para atacar desde ahí; se las rodea.
    estorbos: BTreeSet<usize>,
    actuales: BTreeMap<IdFicha, Posicion>,
    /// Llegadas de cada ficha, calculadas una vez por evaluador.
    llegadas: std::cell::RefCell<BTreeMap<IdFicha, std::rc::Rc<BTreeMap<Posicion, u8>>>>,
}

/// Las casillas transitables del lugar conocido, con sus pasos y contactos.
pub(crate) struct EsqueletoEvaluador {
    posiciones: Vec<Posicion>,
    indice: IndicePosiciones,
    /// Casillas a las que se puede dar un paso, con sus pulsos
    /// (`ClasePaso::pulsos`).
    pasos: Vec<Vec<(usize, u8)>>,
    /// Casillas en contacto cuerpo a cuerpo.
    contactos: Vec<Vec<usize>>,
}

impl EsqueletoEvaluador {
    fn de(
        enc: &Encuentro,
        escena: &super::mundo::perspectiva::Perspectiva,
    ) -> std::sync::Arc<Self> {
        let grafo = std::sync::Arc::clone(escena.grafo());
        if let Some((_, e)) = enc
            .derivados
            .pizarra
            .borrow()
            .esqueletos
            .iter()
            .find(|(g, _)| std::sync::Arc::ptr_eq(g, &grafo))
        {
            return std::sync::Arc::clone(e);
        }
        let _perfil = crate::perfil::medir("EsqueletoEvaluador");
        let posiciones: Vec<Posicion> = escena
            .voxeles()
            .filter(|p| escena.transitable_abriendo(*p))
            .collect();
        let indice = IndicePosiciones::nuevo(enc.indice_mundo().dims, &posiciones);
        let pasos = posiciones
            .iter()
            .map(|p| {
                escena
                    .pasos(*p)
                    .iter()
                    .filter_map(|(q, n)| indice.get(q).map(|&i| (i, *n)))
                    .collect()
            })
            .collect();
        let contactos = posiciones
            .iter()
            .map(|p| {
                escena
                    .contactos(*p)
                    .into_iter()
                    .filter_map(|q| indice.get(&q).copied())
                    .collect()
            })
            .collect();
        let e = std::sync::Arc::new(Self {
            posiciones,
            indice,
            pasos,
            contactos,
        });
        let mut pizarra = enc.derivados.pizarra.borrow_mut();
        // Uno por bando alcanza; se descartan los de grafos viejos.
        if pizarra.esqueletos.len() >= 4 {
            pizarra.esqueletos.remove(0);
        }
        pizarra.esqueletos.push((grafo, std::sync::Arc::clone(&e)));
        e
    }
}

impl Evaluador {
    pub(in crate::encuentros) fn nuevo(enc: &Encuentro, aliado: bool) -> Self {
        let _perfil = crate::perfil::medir("Evaluador::nuevo");
        let propios: Vec<&Ficha> = enc
            .fichas
            .iter()
            .filter(|f| f.aliado == aliado && f.pelea())
            .collect();
        let escena = propios
            .first()
            .and_then(|f| enc.perspectiva_de(f.id))
            .unwrap_or_else(|| enc.perspectiva_real());
        let base = EsqueletoEvaluador::de(enc, &escena);
        let indice = &base.indice;
        // Los rivales a la vista, donde están. El grupo, además, los que
        // vio hace poco (su lectura no es desconocida), donde los vio por
        // última vez: si uno sale un momento de la vista, no se lo olvida.
        let fuentes = enc
            .fichas
            .iter()
            .filter(|r| r.aliado != aliado && r.pelea())
            .filter_map(|r| {
                let posicion = if propios
                    .iter()
                    .any(|m| enc.participante_observable_por(m, r))
                {
                    r.posicion
                } else if aliado
                    && enc
                        .lectura_de(r.id)
                        .is_some_and(|(l, _)| l != super::Lectura::Desconocido)
                {
                    enc.direccion
                        .lectura
                        .observados
                        .get(&r.id)?
                        .vistas
                        .last()?
                        .1
                } else {
                    return None;
                };
                indice.get(&posicion).map(|i| (r.id, *i))
            })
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
        let estorbos = enc
            .fichas
            .iter()
            .filter(|f| f.puede_actuar() && f.presente)
            .filter_map(|f| indice.get(&f.posicion).copied())
            .collect();
        Self {
            estorbos,
            base,
            fuentes,
            miembros,
            actuales,
            llegadas: Default::default(),
        }
    }

    pub(in crate::encuentros) fn hay_rivales(&self) -> bool {
        !self.fuentes.is_empty()
    }

    /// Llegadas sobre el grafo de pasos, cada uno con sus pulsos, hasta
    /// `limite` pulsos.
    /// `bloqueadas` no se pueden pisar; desde `freno` no se sigue avanzando.
    fn inundar(
        &self,
        origen: usize,
        bloqueadas: &BTreeSet<usize>,
        freno: &BTreeSet<usize>,
        limite: u8,
    ) -> Vec<u8> {
        let mut tiempos = vec![SIN_LLEGADA; self.base.posiciones.len()];
        tiempos[origen] = 0;
        let mut cola = BinaryHeap::from([Reverse((0u8, origen))]);
        while let Some(Reverse((t, a))) = cola.pop() {
            if t != tiempos[a] || t >= limite || freno.contains(&a) {
                continue;
            }
            for &(b, n) in &self.base.pasos[a] {
                let tb = t.saturating_add(n);
                if tb > limite || tiempos[b] <= tb || bloqueadas.contains(&b) {
                    continue;
                }
                tiempos[b] = tb;
                cola.push(Reverse((tb, b)));
            }
        }
        tiempos
    }

    /// Llegadas de cada enemigo a cada casilla frente a la disposición dada.
    fn llegadas_rivales(&self, disposicion: &[(IdFicha, Posicion)], limite: u8) -> Vec<Vec<u8>> {
        let capaces: Vec<usize> = disposicion
            .iter()
            .filter(|(id, _)| self.movil(*id))
            .filter_map(|(_, p)| self.base.indice.get(p).copied())
            .collect();
        let bloqueadas: BTreeSet<usize> = capaces.iter().copied().collect();
        let freno: BTreeSet<usize> = capaces
            .iter()
            .flat_map(|i| self.base.contactos[*i].iter().copied())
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

    /// Costo del choque con una disposición: los golpes que recibimos menos
    /// los que devolvemos, cuando el rival llega.
    ///
    /// - Cada rival toma el lugar de ataque libre que alcanza primero, como
    ///   elige su casilla una carga real.
    /// - Cada atacante golpea al más valioso de los que toca. Lo cubren los
    ///   demás de los nuestros que también lo tocan (apoyo en defensa).
    /// - Cada uno de los nuestros que toca a algún atacante golpea una vez, al
    ///   menos cubierto por los suyos.
    ///
    /// Uno adelantado que hace de pantalla recibe a varios y devuelve uno; en
    /// línea, cada atacante queda tocando a más de los nuestros.
    pub(in crate::encuentros) fn intercambio(&self, disposicion: &[(IdFicha, Posicion)]) -> i64 {
        let llegadas = self.llegadas_rivales(disposicion, HORIZONTE_EXPOSICION);
        let nuestros: Vec<(IdFicha, usize, bool)> = disposicion
            .iter()
            .filter_map(|(id, p)| Some((*id, *self.base.indice.get(p)?, self.movil(*id))))
            .collect();
        let ocupadas: BTreeSet<usize> = nuestros
            .iter()
            .filter(|(_, _, movil)| *movil)
            .map(|(_, i, _)| *i)
            .collect();
        // Lugares de ataque: casillas libres que tocan a alguno de los nuestros.
        let mut lugares: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for (k, (_, i, _)) in nuestros.iter().enumerate() {
            for &c in &self.base.contactos[*i] {
                if !ocupadas.contains(&c) {
                    lugares.entry(c).or_default().push(k);
                }
            }
        }
        let mut pares: Vec<(u8, usize, usize)> = vec![];
        for (r, t) in llegadas.iter().enumerate() {
            for &c in lugares.keys() {
                if t[c] <= HORIZONTE_EXPOSICION {
                    pares.push((t[c], r, c));
                }
            }
        }
        pares.sort();
        let mut puestos = BTreeSet::new();
        let mut atacados: BTreeMap<usize, u8> = BTreeMap::new();
        for (t, r, c) in pares {
            if !puestos.contains(&r) && !atacados.contains_key(&c) {
                puestos.insert(r);
                atacados.insert(c, t);
            }
        }
        let Some(choque) = atacados.values().copied().min() else {
            return 0;
        };
        let capaces = |c: usize| lugares[&c].iter().filter(|k| nuestros[**k].2).count();
        let mut recibido: i64 = 0;
        for (&c, &t) in &atacados {
            let peso = lugares[&c]
                .iter()
                .map(|k| self.peso(nuestros[*k].0))
                .max()
                .unwrap_or(0);
            // Si el blanco es uno de los capaces, los demás capaces lo cubren.
            let apoyo = capaces(c).saturating_sub(1);
            recibido += valor_choque(t - choque)
                * i64::from(peso)
                * i64::from(acierto_relativo(u32::try_from(apoyo).unwrap_or(u32::MAX)));
        }
        let mut devuelto: i64 = 0;
        for (_, i, movil) in &nuestros {
            if !movil {
                continue;
            }
            devuelto += self.base.contactos[*i]
                .iter()
                .filter_map(|c| {
                    let t = *atacados.get(c)?;
                    // Otros atacantes que tocan a la vez al blanco y a quien golpea.
                    let cobertura = self.base.contactos[*c]
                        .iter()
                        .filter(|q| atacados.contains_key(q) && self.base.contactos[*i].contains(q))
                        .count();
                    Some(
                        valor_choque(t - choque)
                            * PESO_REPLICA
                            * i64::from(acierto_relativo(
                                u32::try_from(cobertura).unwrap_or(u32::MAX),
                            )),
                    )
                })
                .max()
                .unwrap_or(0);
        }
        (recibido - devuelto) / i64::from(ACIERTO_BASE)
    }

    /// Disposición actual de todos los actores propios.
    fn actual(&self) -> Vec<(IdFicha, Posicion)> {
        self.miembros
            .iter()
            .filter_map(|(id, _, _)| self.actuales.get(id).map(|p| (*id, *p)))
            .collect()
    }

    /// Menor llegada de un enemigo a atacar a algún actor propio, y quién.
    pub(in crate::encuentros) fn amenaza_mas_cercana(&self) -> Option<(u8, IdFicha, IdFicha)> {
        let disposicion = self.actual();
        let llegadas = self.llegadas_rivales(&[], HORIZONTE_ALERTA);
        let mut mejor = None;
        for (id, p) in &disposicion {
            if !self.movil(*id) {
                continue;
            }
            let Some(&i) = self.base.indice.get(p) else {
                continue;
            };
            for (k, t) in llegadas.iter().enumerate() {
                let llegada = std::iter::once(i)
                    .chain(self.base.contactos[i].iter().copied())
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
        let mut tiempos = vec![SIN_LLEGADA; self.base.posiciones.len()];
        let mut cola = BinaryHeap::new();
        for (_, s) in &self.fuentes {
            for &c in &self.base.contactos[*s] {
                if tiempos[c] == SIN_LLEGADA {
                    tiempos[c] = 0;
                    cola.push(Reverse((0u8, c)));
                }
            }
        }
        while let Some(Reverse((t, a))) = cola.pop() {
            if t != tiempos[a] {
                continue;
            }
            for &(b, n) in &self.base.pasos[a] {
                let tb = t.saturating_add(n);
                if tiempos[b] <= tb || ocupadas.contains(&b) {
                    continue;
                }
                tiempos[b] = tb;
                cola.push(Reverse((tb, b)));
            }
        }
        tiempos
    }

    /// Un paso de cada actor indicado. Se decide en orden y cada uno cuenta con
    /// los pasos ya elegidos por los anteriores.
    ///
    /// El atacante siempre progresa hacia el contacto y el intercambio elige
    /// entre las casillas que progresan; nadie se adelanta más de
    /// `TOLERANCIA_FRENTE` al más rezagado que puede avanzar, así que el frente
    /// sale de avanzar parejo. El defensor combina no exponerse con acercarse.
    pub(in crate::encuentros) fn pasos_en_guardia(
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
                .and_then(|(_, p)| self.base.indice.get(p).copied())
        };
        // Ritmo del frente: la distancia del más rezagado que puede avanzar.
        let ocupadas_al_inicio: BTreeSet<usize> = disposicion
            .iter()
            .filter(|(m, _)| self.movil(*m))
            .filter_map(|(_, p)| self.base.indice.get(p).copied())
            .chain(rivales.iter().copied())
            .collect();
        let retaguardia = actores
            .iter()
            .filter_map(|id| indice_de(*id, &disposicion))
            .filter(|&o| {
                distancia[o] != SIN_LLEGADA
                    && self.base.pasos[o].iter().any(|&(c, _)| {
                        distancia[c] < distancia[o] && !ocupadas_al_inicio.contains(&c)
                    })
            })
            .map(|o| distancia[o])
            .max();
        let mut elegidos = BTreeMap::new();
        for &id in actores {
            let Some(k) = disposicion.iter().position(|(m, _)| *m == id) else {
                continue;
            };
            let Some(&origen) = self.base.indice.get(&disposicion[k].1) else {
                continue;
            };
            let ocupadas: BTreeSet<usize> = disposicion
                .iter()
                .filter(|(m, _)| *m != id && self.movil(*m))
                .filter_map(|(_, p)| self.base.indice.get(p).copied())
                .chain(rivales.iter().copied())
                .collect();
            let d = distancia[origen];
            let libres: Vec<usize> = std::iter::once(origen)
                .chain(
                    self.base.pasos[origen]
                        .iter()
                        .map(|&(c, _)| c)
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
            let mut mejor: Option<(i64, usize)> = None;
            for c in candidatas {
                disposicion[k].1 = self.base.posiciones[c];
                let mut costo = self.intercambio(&disposicion);
                if !atacante {
                    costo += i64::from(AVANCE_DEFENSOR * u32::from(distancia[c].min(40)));
                }
                if mejor.is_none_or(|(m, _)| costo < m) {
                    mejor = Some((costo, c));
                }
            }
            let destino = mejor.map(|(_, c)| c).unwrap_or(origen);
            disposicion[k].1 = self.base.posiciones[destino];
            elegidos.insert(id, self.base.posiciones[destino]);
        }
        elegidos
    }

    /// Cuándo puede un rival estar en contacto con cada casilla, frente a la
    /// disposición actual del bando.
    pub(in crate::encuentros) fn amenaza(&self) -> Vec<u8> {
        let llegadas = self.llegadas_rivales(&self.actual(), SIN_LLEGADA - 1);
        (0..self.base.posiciones.len())
            .map(|c| {
                std::iter::once(c)
                    .chain(self.base.contactos[c].iter().copied())
                    .flat_map(|q| llegadas.iter().map(move |t| t[q]))
                    .min()
                    .unwrap_or(SIN_LLEGADA)
            })
            .collect()
    }

    /// Rutas desde `origen` hasta `limite` pulsos: cada paso cuesta 1 y
    /// `riesgo` más si el rival puede estar en contacto con esa casilla cuando
    /// el actor llega. Salir de la casilla de partida cuesta una reacción por
    /// cada rival pegado. No se cruzan casillas de enemigos ni las de
    /// `rodear`: compañeros que ya no se van a correr.
    fn rutas(
        &self,
        origen: usize,
        riesgo: u32,
        amenaza: &[u8],
        limite: u8,
        rodear: &BTreeSet<Posicion>,
        destinos: Option<&[usize]>,
    ) -> Vec<Nodo> {
        // Con destinos, la búsqueda para cuando todos quedan fijos: lo que
        // sigue no cambia ni su costo ni su camino.
        let mut faltan: BTreeSet<usize> = destinos.into_iter().flatten().copied().collect();
        let rivales: BTreeSet<usize> = self
            .fuentes
            .iter()
            .map(|(_, s)| *s)
            .chain(
                rodear
                    .iter()
                    .filter_map(|q| self.base.indice.get(q).copied()),
            )
            .filter(|c| *c != origen)
            .collect();
        let aliados: BTreeSet<usize> = self
            .actuales
            .iter()
            .filter(|(id, _)| self.movil(**id))
            .filter_map(|(_, p)| self.base.indice.get(p).copied())
            .filter(|c| *c != origen)
            .collect();
        let reacciones = u32::try_from(
            self.base.contactos[origen]
                .iter()
                .filter(|c| rivales.contains(c))
                .count(),
        )
        .unwrap_or(u32::MAX);
        let mut nodos = vec![SIN_NODO; self.base.posiciones.len()];
        nodos[origen] = Nodo {
            costo: 0,
            tiempo: 0,
            previo: origen,
        };
        let mut cola = BinaryHeap::from([Reverse((0u32, origen))]);
        while let Some(Reverse((costo, a))) = cola.pop() {
            if costo > nodos[a].costo {
                continue;
            }
            if destinos.is_some() && faltan.remove(&a) && faltan.is_empty() {
                break;
            }
            if nodos[a].tiempo >= limite {
                continue;
            }
            for &(b, n) in &self.base.pasos[a] {
                let tiempo = nodos[a].tiempo.saturating_add(n);
                if rivales.contains(&b) || self.estorbos.contains(&b) {
                    continue;
                }
                let salida = if a == origen {
                    RIESGO_REACCION * reacciones
                } else {
                    0
                };
                let costo_b = costo
                    + u32::from(n)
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
            camino.push(self.base.posiciones[c]);
            c = nodos[c].previo;
        }
        camino.reverse();
        camino
    }

    fn origen(&self, id: IdFicha) -> Option<usize> {
        self.actuales
            .get(&id)
            .and_then(|p| self.base.indice.get(p).copied())
    }

    /// Casillas libres en contacto con algún enemigo, con el enemigo. Una
    /// casilla ocupada por un aliado no está libre.
    pub(in crate::encuentros) fn casillas_de_ataque(&self) -> Vec<(Posicion, IdFicha)> {
        let rivales: BTreeSet<usize> = self.fuentes.iter().map(|(_, s)| *s).collect();
        let mut v = vec![];
        for (id, s) in &self.fuentes {
            for &c in &self.base.contactos[*s] {
                if !rivales.contains(&c) && !self.estorbos.contains(&c) {
                    v.push((self.base.posiciones[c], *id));
                }
            }
        }
        v
    }

    /// Casilla de ataque para `ficha` junto a un enemigo admitido: la que
    /// alcanza antes; la preferida solo desempata.
    ///
    /// Con `tomadas`, solo cuentan las libres: ni tomadas por otros ni
    /// ocupadas por aliados. Y solo si no obligan a un rodeo: una casilla
    /// libre que se alcanza más de `RODEO_MAXIMO` pulsos después que la más
    /// cercana (libre o no) no sirve; mejor encolumnarse. Sin `tomadas`,
    /// cualquiera: quien no tiene lugar va hacia la más cercana y espera a
    /// que se libere.
    fn casilla_de_ataque(
        &self,
        ficha: IdFicha,
        preferida: Posicion,
        admite: impl Fn(IdFicha) -> bool,
        tomadas: Option<&BTreeSet<Posicion>>,
    ) -> Option<Posicion> {
        let propia = self.actuales.get(&ficha).copied();
        let ocupadas: BTreeSet<Posicion> = self
            .actuales
            .iter()
            .filter(|(id, _)| **id != ficha && self.movil(**id))
            .map(|(_, p)| *p)
            .collect();
        let libre = |q: &Posicion| {
            tomadas.is_none_or(|t| !t.contains(q) && (Some(*q) == propia || !ocupadas.contains(q)))
        };
        let llegadas = self.llegadas_de(ficha);
        let candidatas: Vec<(u8, u16, Posicion, bool)> = self
            .casillas_de_ataque()
            .into_iter()
            .filter(|(_, r)| admite(*r))
            .filter_map(|(q, _)| Some((*llegadas.get(&q)?, distancia(q, preferida), q, libre(&q))))
            .collect();
        let cercana = candidatas.iter().map(|(t, ..)| *t).min()?;
        candidatas
            .into_iter()
            .filter(|(t, _, _, libre)| *libre && *t <= cercana.saturating_add(RODEO_MAXIMO))
            .min()
            .map(|(_, _, q, _)| q)
    }

    /// Movimiento de `ficha` hacia el más barato de los `destinos`, por la
    /// ruta de menor riesgo.
    pub(in crate::encuentros) fn movimiento(
        &self,
        ficha: IdFicha,
        destinos: &[Posicion],
        riesgo: u32,
        amenaza: &[u8],
        rodear: &BTreeSet<Posicion>,
    ) -> Option<Movimiento> {
        let origen = self.origen(ficha)?;
        let metas: Vec<usize> = destinos
            .iter()
            .filter_map(|q| self.base.indice.get(q).copied())
            .collect();
        let nodos = self.rutas(
            origen,
            riesgo,
            amenaza,
            SIN_LLEGADA - 1,
            rodear,
            Some(&metas),
        );
        let (_, d) = metas
            .iter()
            .copied()
            .filter(|d| nodos[*d].costo != u32::MAX)
            .map(|d| (nodos[d].costo, d))
            .min()?;
        Some(Movimiento {
            desde: self.base.posiciones[origen],
            destino: self.base.posiciones[d],
            ruta: self.camino(&nodos, d),
            espera: false,
        })
    }

    /// Refugio para quien lleva a un caído: la casilla alcanzable más lejos
    /// del alcance rival (detrás de los suyos, el rival tarda más), pesado
    /// contra el trayecto. El riesgo de ser alcanzado en el camino ya está en
    /// el costo de la ruta.
    fn refugio(&self, ficha: IdFicha, amenaza: &[u8]) -> Option<Movimiento> {
        let origen = self.origen(ficha)?;
        let nodos = self.rutas(
            origen,
            RIESGO_REPLIEGUE,
            amenaza,
            ALCANCE_DISPOSICION,
            &BTreeSet::new(),
            None,
        );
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
            desde: self.base.posiciones[origen],
            destino: self.base.posiciones[d],
            ruta: self.camino(&nodos, d),
            espera: false,
        })
    }

    /// Casillas en contacto con `p`.
    fn contactos_de(&self, p: Posicion) -> Vec<Posicion> {
        self.base
            .indice
            .get(&p)
            .map(|i| {
                self.base.contactos[*i]
                    .iter()
                    .map(|c| self.base.posiciones[*c])
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Pasos que tarda `ficha` en llegar a cada casilla, sin cruzar enemigos.
    pub(in crate::encuentros) fn llegadas_de(
        &self,
        ficha: IdFicha,
    ) -> std::rc::Rc<BTreeMap<Posicion, u8>> {
        if let Some(l) = self.llegadas.borrow().get(&ficha) {
            return std::rc::Rc::clone(l);
        }
        let l = std::rc::Rc::new(self.calcular_llegadas(ficha));
        self.llegadas
            .borrow_mut()
            .insert(ficha, std::rc::Rc::clone(&l));
        l
    }

    fn calcular_llegadas(&self, ficha: IdFicha) -> BTreeMap<Posicion, u8> {
        let rivales: BTreeSet<usize> = self.fuentes.iter().map(|(_, s)| *s).collect();
        let Some(origen) = self.origen(ficha) else {
            return BTreeMap::new();
        };
        self.inundar(origen, &rivales, &BTreeSet::new(), SIN_LLEGADA - 1)
            .into_iter()
            .enumerate()
            .filter(|(_, t)| *t != SIN_LLEGADA)
            .map(|(c, t)| (self.base.posiciones[c], t))
            .collect()
    }
}

impl Encuentro {
    pub fn en_alerta(&self, aliado: bool) -> bool {
        self.direccion.alerta.contains(&aliado)
    }
    /// Un bando entra en alerta cuando un enemigo conocido puede atacar a uno
    /// de los suyos dentro del horizonte de alerta. La alerta no se pierde.
    pub(in crate::encuentros) fn actualizar_alerta(&mut self) {
        let _perfil = crate::perfil::medir("actualizar_alerta");
        for aliado in [true, false] {
            // En silencio nadie busca pelea: los guardias, hasta la alarma; el
            // grupo, mientras su plan busca no ser visto.
            let en_silencio = if aliado {
                self.grupo_en_silencio()
            } else {
                self.guardia_tranquila()
            };
            if en_silencio || self.direccion.alerta.contains(&aliado) {
                continue;
            }
            let evaluador = Evaluador::nuevo(self, aliado);
            if let Some((_, ficha, rival)) = evaluador.amenaza_mas_cercana() {
                self.direccion.alerta.insert(aliado);
                self.sucesos.push(Suceso::Alerta {
                    aliado,
                    ficha,
                    rival,
                });
            }
        }
    }
    /// Si ningún rival capaz está en contacto con `q`: desde ahí se puede
    /// actuar y volver a moverse sin provocar reacciones.
    pub(in crate::encuentros) fn sin_rivales_encima(&self, q: Posicion, aliado: bool) -> bool {
        !self
            .fichas
            .iter()
            .any(|r| r.aliado != aliado && r.pelea() && self.contacto(q, r.posicion))
    }
    /// Ruta que le queda a `ficha` en el movimiento planificado del pulso.
    /// Vacía si la ficha salió de su ruta (por ejemplo, porque cedió).
    pub fn ruta_planeada(&self, ficha: IdFicha) -> Vec<Posicion> {
        let (Some(m), Some(f)) = (self.direccion.movimientos.get(&ficha), self.ficha(ficha)) else {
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
    pub(in crate::encuentros) fn planificar_movimientos(&mut self) {
        let _perfil = crate::perfil::medir("planificar_movimientos");
        self.direccion.movimientos.clear();
        for aliado in [true, false] {
            self.reacomodar_juntos(aliado);
            self.conducir_carga(aliado);
            let capaces: Vec<(IdFicha, Posicion, Papel, bool)> = self
                .fichas
                .iter()
                .filter(|f| f.aliado == aliado && f.pelea())
                .filter_map(|f| {
                    let d = self.direccion.direcciones.get(&f.id)?;
                    let plan = self.direccion.planes.iter().find(|p| p.id == d.plan)?;
                    // Los planes que evacuan o vigilan no se mueven en guardia.
                    if plan.tipo.evacua() || plan.tipo == TipoPlan::Vigilar {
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
            if !self.direccion.alerta.contains(&aliado) {
                if !aliado {
                    for (id, posicion, _, _) in &capaces {
                        if guardia.contains(id) {
                            self.direccion.movimientos.insert(
                                *id,
                                Movimiento {
                                    desde: *posicion,
                                    destino: *posicion,
                                    ruta: vec![],
                                    espera: false,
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
                self.direccion.movimientos.insert(
                    id,
                    Movimiento {
                        desde,
                        destino: paso,
                        ruta: if desde == paso { vec![] } else { vec![paso] },
                        espera: false,
                    },
                );
            }
            let amenaza = evaluador.amenaza();
            let mut tomadas = BTreeSet::new();
            // Quien ya está en su lugar de la línea no se corre: los demás
            // lo rodean, no le pasan por encima.
            let en_su_lugar: BTreeSet<Posicion> = capaces
                .iter()
                .filter(|(_, p, papel, combate)| {
                    *combate && matches!(papel, Papel::Linea(q) | Papel::Cubridor(q) if q == p)
                })
                .map(|(_, p, _, _)| *p)
                .collect();
            for &(id, _, papel, combate) in &capaces {
                if !combate {
                    continue;
                }
                let destino = match papel {
                    Papel::Linea(q) | Papel::Cubridor(q) => Some((vec![q], RIESGO_REPLIEGUE)),
                    Papel::Carga { casilla, .. } => evaluador
                        .casilla_de_ataque(id, casilla, |_| true, Some(&tomadas))
                        .or_else(|| evaluador.casilla_de_ataque(id, casilla, |_| true, None))
                        .map(|q| (vec![q], 0)),
                    Papel::Asalto { jefe, casilla } => evaluador
                        .casilla_de_ataque(id, casilla, |r| r == jefe, Some(&tomadas))
                        .or_else(|| {
                            evaluador.casilla_de_ataque(id, casilla, |_| true, Some(&tomadas))
                        })
                        .or_else(|| evaluador.casilla_de_ataque(id, casilla, |r| r == jefe, None))
                        .map(|q| (vec![q], 0)),
                    // Trabado, se queda peleando; libre, va adonde más rinde.
                    Papel::Pelea if self.trabado(id) => None,
                    Papel::Pelea => self
                        .casilla_de_pelea(&evaluador, id, &tomadas)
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
                            self.direccion.movimientos.insert(id, m);
                        }
                        None
                    }
                    _ => None,
                };
                let Some((destinos, riesgo)) = destino else {
                    continue;
                };
                let rodear = if matches!(papel, Papel::Linea(_) | Papel::Cubridor(_)) {
                    &en_su_lugar
                } else {
                    &BTreeSet::new()
                };
                if let Some(m) = evaluador.movimiento(id, &destinos, riesgo, &amenaza, rodear) {
                    if matches!(
                        papel,
                        Papel::Carga { .. } | Papel::Asalto { .. } | Papel::Pelea
                    ) {
                        tomadas.insert(m.destino);
                    }
                    self.direccion.movimientos.insert(id, m);
                }
            }
            // En la persecución nadie espera a nadie: solo la carga acompasa.
            let cargan: Vec<IdFicha> = capaces
                .iter()
                .filter(|(id, _, papel, _)| {
                    matches!(papel, Papel::Carga { .. })
                        && self
                            .direccion(*id)
                            .and_then(|d| self.comportamiento(d.id))
                            .is_some_and(|b| b.tipo == TipoComportamiento::Cargar)
                })
                .map(|(id, _, _, _)| *id)
                .collect();
            self.acompasar_carga(&cargan);
        }
    }

    /// Juntos se mantiene de cara a lo que hace el rival ahora: cada pulso,
    /// con la misma ancla, se vuelve a mirar de dónde viene y se reparte la
    /// línea. El ancla no se mueve, así que la línea gira pero no retrocede;
    /// y solo gira si el rival viene de otro lado, no por un paso al costado.
    fn reacomodar_juntos(&mut self, aliado: bool) {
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

    /// La carga es una acción conjunta: quienes cargan quieren golpear a la
    /// vez, así que nadie llega más de `LLEGADA_PAREJA` pulsos antes que el
    /// más lento. Los que van adelantados aguardan en su ruta, salvo que estén
    /// parados en la ruta de otro que carga: le abren el camino. Quien está
    /// trabado por alguien que no carga no marca el ritmo.
    fn acompasar_carga(&mut self, cargan: &[IdFicha]) {
        let en_marcha: Vec<(IdFicha, Posicion, &Movimiento)> = cargan
            .iter()
            .filter_map(|id| {
                Some((
                    *id,
                    self.ficha(*id)?.posicion,
                    self.direccion.movimientos.get(id)?,
                ))
            })
            .filter(|(_, _, m)| !m.ruta.is_empty())
            .collect();
        let posiciones: BTreeSet<Posicion> = en_marcha.iter().map(|(_, p, _)| *p).collect();
        let trabado = |m: &Movimiento| {
            let siguiente = m.ruta[0];
            !posiciones.contains(&siguiente)
                && self
                    .fichas
                    .iter()
                    .any(|o| o.puede_actuar() && o.posicion == siguiente)
        };
        let Some(mas_lento) = en_marcha
            .iter()
            .filter(|(_, _, m)| !trabado(m))
            .map(|(_, _, m)| m.ruta.len())
            .max()
        else {
            return;
        };
        let abre_camino = |id: IdFicha, p: Posicion| {
            en_marcha
                .iter()
                .any(|(otro, _, m)| *otro != id && m.ruta.contains(&p))
        };
        let esperan: Vec<IdFicha> = en_marcha
            .iter()
            .filter(|(id, p, m)| m.ruta.len() + LLEGADA_PAREJA < mas_lento && !abre_camino(*id, *p))
            .map(|(id, _, _)| *id)
            .collect();
        for id in esperan {
            if let Some(m) = self.direccion.movimientos.get_mut(&id) {
                m.espera = true;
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
        let nodos = ev.rutas(origen, 0, &amenaza, 3, &BTreeSet::new(), None);
        let atras = Posicion {
            x: posicion(e, 0).x - 1,
            ..posicion(e, 0)
        };
        nodos[ev.base.indice[&atras]].costo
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
        let antes = amenaza[ev.base.indice[&m.desde]];
        let despues = amenaza[ev.base.indice[&m.destino]];
        assert!(
            despues > antes,
            "el refugio deja más margen: {antes} -> {despues} en {:?}",
            m.destino
        );
    }
}
