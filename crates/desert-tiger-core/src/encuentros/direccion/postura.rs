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

mod choque;
mod formacion;
mod simulacion;
pub(in crate::encuentros) use choque::{CARRERA, Puesto};
pub(in crate::encuentros) use formacion::{Formacion, rumbo};
pub(in crate::encuentros) use simulacion::Respuesta;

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
/// Chance relativa de acertar (en vigésimos) contra un blanco con
/// `companeros` al lado: el bono de `Encuentro::bono_por_companeros`.
fn acierto_relativo(companeros: usize) -> i64 {
    i64::from(ACIERTO_BASE) - companeros.min(BONO_JUNTOS_MAXIMO) as i64
}
/// Costo extra de pasar por una casilla que el rival alcanza antes o a la vez.
pub(in crate::encuentros) const RIESGO_REPLIEGUE: u32 = 6;
/// Costo de cada reacción que provoca salir de una casilla en contacto con
/// un rival: quien se aleja de un enemigo pegado recibe su golpe.
const RIESGO_REACCION: u32 = 10;
/// Costo extra de pasar por la casilla de un aliado: se puede, porque se
/// mueve, pero si hay un rodeo libre conviene tomarlo.
const COSTO_ALIADO: u32 = 2;
/// Cuántos pulsos más que hasta la casilla de ataque más cercana vale la
/// pena caminar por una libre; más que eso es un rodeo.
const RODEO_MAXIMO: u8 = 3;

/// Ruta planificada para el pulso: hacia dónde va un actor y por dónde.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::encuentros) struct Movimiento {
    /// Casilla de partida al planificar.
    pub desde: Posicion,
    pub destino: Posicion,
    /// Casillas a recorrer, sin la de partida. Vacía si se queda.
    pub ruta: Vec<Posicion>,
}
impl Movimiento {
    /// Casilla a la que avanza este pulso, si avanza.
    pub fn siguiente(&self) -> Option<Posicion> {
        self.ruta.first().copied()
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

/// Lo que le cuesta a quien se cuida pararse en cada casilla de un camino.
pub(in crate::encuentros) type Exponerse<'a> = Option<&'a dyn Fn(Posicion) -> u32>;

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
    /// El alcance del golpe de cada uno de `fuentes`, en el mismo orden
    /// (contrato 18, §6.2).
    alcance_fuentes: Vec<u8>,
    /// Actores propios: identidad, peso y si pueden moverse.
    miembros: Vec<(IdFicha, u32, bool)>,
    /// Casillas con gente en pie que no pelea (la calle, sirvientes): no
    /// sirven para atacar desde ahí, y cruzarlas cuesta un paso más.
    estorbos: BTreeSet<usize>,
    actuales: BTreeMap<IdFicha, Posicion>,
    /// Los de los dos bandos que pelean, con lo que cuenta en un golpe.
    pelean: BTreeMap<IdFicha, choque::Combatiente>,
    /// Llegadas de cada ficha, calculadas una vez por evaluador.
    llegadas: std::cell::RefCell<BTreeMap<IdFicha, std::rc::Rc<BTreeMap<Posicion, u8>>>>,
    /// Fallos trepando de cada ficha: al llegar a cinco, sus rutas pierden las
    /// trepadas (contrato 17).
    fallos_trepando: BTreeMap<IdFicha, u8>,
    /// Fallos saltando de cada ficha, con su propia cuenta (contrato 17 §6.5).
    fallos_saltando: BTreeMap<IdFicha, u8>,
}

/// Las casillas transitables del lugar conocido, con sus pasos y contactos.
pub(crate) struct EsqueletoEvaluador {
    posiciones: Vec<Posicion>,
    indice: IndicePosiciones,
    /// Casillas a las que se puede dar un paso, con la clase del paso (de ahí
    /// salen sus pulsos y su costo de ruta).
    pasos: Vec<Vec<(usize, super::mundo::terreno::ClasePaso)>>,
    /// Casillas en contacto cuerpo a cuerpo.
    contactos: Vec<Vec<usize>>,
    /// Casillas a dos a las que llega una lanza (contrato 18, §6.3). Vacías
    /// si en el encuentro nadie que pelea lleva lanza.
    a_dos: Vec<Vec<usize>>,
}

impl EsqueletoEvaluador {
    /// Las casillas a dos de `c`; ninguna si nadie lleva lanza.
    fn a_dos(&self, c: usize) -> &[usize] {
        self.a_dos.get(c).map_or(&[], Vec::as_slice)
    }

    /// Las casillas a dos de cada casilla, con la regla. Si una casilla deja
    /// pasar el golpe se le pregunta al terreno una sola vez.
    fn armar_a_dos(
        escena: &super::mundo::perspectiva::Perspectiva,
        posiciones: &[Posicion],
        indice: &IndicePosiciones,
    ) -> Vec<Vec<usize>> {
        let dims = super::mundo::terreno::Terreno::dimensiones(escena);
        // Por casilla: 0 sin preguntar, 1 corta el golpe, 2 lo deja pasar.
        let mut marcas = vec![0u8; dims.total()];
        posiciones
            .iter()
            .map(|p| {
                let pasa = |m: Posicion| {
                    let Some(c) = dims.casilla(m) else {
                        return false;
                    };
                    let marca = &mut marcas[c.indice()];
                    if *marca == 0 {
                        *marca = 1 + u8::from(super::mundo::terreno::deja_pasar_golpe(escena, m));
                    }
                    *marca == 2
                };
                super::mundo::terreno::a_dos_con(escena, *p, pasa, |q| indice.get(&q).is_some())
                    .into_iter()
                    .filter_map(|q| indice.get(&q).copied())
                    .collect()
            })
            .collect()
    }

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
        // Solo suelo firme: la postura de formación no trepa ni salta en esta
        // entrega; quien cruza por acrobacia se mueve por las rutas de
        // decisión (contrato 17 §6.3).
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
                    .filter_map(|(q, clase)| {
                        if matches!(
                            clase,
                                super::mundo::terreno::ClasePaso::Trepar
                                | super::mundo::terreno::ClasePaso::Saltar(_)
                                | super::mundo::terreno::ClasePaso::Nadar
                        ) {
                            None
                        } else {
                            indice.get(q).map(|&i| (i, *clase))
                        }
                    })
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
        // Solo con lanceros: el equipo se reparte al empezar el encuentro.
        let con_lanza = enc
            .fichas
            .iter()
            .any(|f| f.pelea() && Encuentro::alcance_golpe(f) >= 2);
        let a_dos = if con_lanza {
            Self::armar_a_dos(escena, &posiciones, &indice)
        } else {
            Vec::new()
        };
        let e = std::sync::Arc::new(Self {
            posiciones,
            indice,
            pasos,
            contactos,
            a_dos,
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
        let fuentes: Vec<(IdFicha, usize)> = enc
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
        let alcance_fuentes = fuentes
            .iter()
            .map(|(id, _)| enc.ficha(*id).map_or(1, Encuentro::alcance_golpe))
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
            alcance_fuentes,
            miembros,
            actuales,
            pelean: enc
                .fichas
                .iter()
                .filter(|f| f.pelea())
                .map(|f| (f.id, choque::Combatiente::de(enc, f)))
                .collect(),
            llegadas: Default::default(),
            fallos_trepando: enc
                .fichas
                .iter()
                .map(|f| (f.id, f.fallos_trepando))
                .collect(),
            fallos_saltando: enc
                .fichas
                .iter()
                .map(|f| (f.id, f.fallos_saltando))
                .collect(),
        }
    }

    pub(in crate::encuentros) fn hay_rivales(&self) -> bool {
        !self.fuentes.is_empty()
    }

    /// Si la ficha que parte del índice `origen` ya agotó sus fallos de la
    /// acrobacia `clase`: sus búsquedas no usan esas aristas.
    fn agotado_desde(
        &self,
        origen: usize,
        clase: super::mundo::terreno::ClasePaso,
    ) -> bool {
        let id = self
            .fuentes
            .iter()
            .find(|(_, s)| *s == origen)
            .map(|(id, _)| *id)
            .or_else(|| {
                self.actuales
                    .iter()
                    .find(|(_, p)| self.base.indice.get(p).copied() == Some(origen))
                    .map(|(id, _)| *id)
            });
        let Some(id) = id else { return false };
        match clase {
            super::mundo::terreno::ClasePaso::Trepar => {
                self.fallos_trepando.get(&id).copied().unwrap_or(0) >= 5
            }
            super::mundo::terreno::ClasePaso::Saltar(_) => {
                self.fallos_saltando.get(&id).copied().unwrap_or(0) >= 5
            }
            _ => false,
        }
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
            for &(b, clase) in &self.base.pasos[a] {
                if self.agotado_desde(origen, clase) {
                    continue;
                }
                let tb = t.saturating_add(clase.pulsos() + self.civil(b));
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

    /// El alcance del golpe de `id`, de los que pelean.
    fn alcance(&self, id: IdFicha) -> u8 {
        self.pelean.get(&id).map_or(1, |c| c.alcance())
    }

    /// Las casillas en las que pega alguien con `alcance` parado en `c`: en
    /// contacto y, con lanza, a dos (contrato 18, §6.2).
    pub(super) fn golpea(&self, alcance: u8, c: usize) -> impl Iterator<Item = usize> + '_ {
        let a_dos: &[usize] = if alcance >= 2 {
            self.base.a_dos(c)
        } else {
            &[]
        };
        self.base.contactos[c].iter().chain(a_dos).copied()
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
    /// - Cada atacante golpea, de los que toca, a quien más daño espera
    ///   hacerle: pesa cuánto vale y cuántos compañeros tiene al lado.
    /// - Cada uno de los nuestros que toca a algún atacante golpea una vez, al
    ///   menos cubierto por los suyos.
    ///
    /// Uno adelantado que hace de pantalla recibe a varios y devuelve uno; en
    /// línea, cada uno tiene compañeros al lado.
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
        // Lugares de ataque: casillas libres desde las que se le pega a
        // alguno de los nuestros, con la distancia: 1 en contacto, 2 con
        // lanza (contrato 18, §6.2). Los de 2, solo si algún rival llega.
        let con_lanza = self.alcance_fuentes.iter().any(|a| *a >= 2);
        let mut lugares: BTreeMap<usize, Vec<(usize, u8)>> = BTreeMap::new();
        for (k, (_, i, _)) in nuestros.iter().enumerate() {
            let a_dos: &[usize] = if con_lanza { self.base.a_dos(*i) } else { &[] };
            let casillas = self.base.contactos[*i]
                .iter()
                .map(|c| (*c, 1))
                .chain(a_dos.iter().map(|c| (*c, 2)));
            for (c, d) in casillas {
                if !ocupadas.contains(&c) {
                    lugares.entry(c).or_default().push((k, d));
                }
            }
        }
        let mut pares: Vec<(u8, usize, usize)> = vec![];
        for (r, t) in llegadas.iter().enumerate() {
            let alcance = self.alcance_fuentes[r];
            for (&c, lista) in &lugares {
                if t[c] <= HORIZONTE_EXPOSICION && lista.iter().any(|(_, d)| *d <= alcance) {
                    pares.push((t[c], r, c));
                }
            }
        }
        pares.sort();
        let mut puestos = BTreeSet::new();
        // Casilla atacada: cuándo y qué rival.
        let mut atacados: BTreeMap<usize, (u8, usize)> = BTreeMap::new();
        for (t, r, c) in pares {
            if !puestos.contains(&r) && !atacados.contains_key(&c) {
                puestos.insert(r);
                atacados.insert(c, (t, r));
            }
        }
        let Some(choque) = atacados.values().map(|(t, _)| *t).min() else {
            return 0;
        };
        // Lo que espera recibir cada uno de los nuestros de un golpe.
        let expuesto: Vec<i64> = nuestros
            .iter()
            .map(|(id, i, _)| {
                let al_lado = self.base.contactos[*i]
                    .iter()
                    .filter(|q| ocupadas.contains(q))
                    .count();
                i64::from(self.peso(*id)) * acierto_relativo(al_lado)
            })
            .collect();
        let mut recibido: i64 = 0;
        for (&c, &(t, r)) in &atacados {
            let alcance = self.alcance_fuentes[r];
            let golpe = lugares[&c]
                .iter()
                .filter(|(_, d)| *d <= alcance)
                .map(|(k, _)| expuesto[*k])
                .max()
                .unwrap_or(0);
            recibido += valor_choque(t - choque) * golpe;
        }
        let mut devuelto: i64 = 0;
        for (id, i, movil) in &nuestros {
            if !movil {
                continue;
            }
            // Los nuestros devuelven el golpe donde les llega su arma.
            devuelto += self
                .golpea(self.alcance(*id), *i)
                .filter_map(|c| {
                    let (t, _) = *atacados.get(&c)?;
                    let al_lado = self.base.contactos[c]
                        .iter()
                        .filter(|q| atacados.contains_key(q))
                        .count();
                    Some(valor_choque(t - choque) * PESO_REPLICA * acierto_relativo(al_lado))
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
                    .chain(self.golpea(self.alcance_fuentes[k], i))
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
            for &(b, clase) in &self.base.pasos[a] {
                let tb = t.saturating_add(clase.pulsos());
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
        exceso: impl Fn(IdFicha, Posicion) -> u32,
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
                        .filter(|(_, clase)| {
                            !matches!(
                                clase,
                                super::mundo::terreno::ClasePaso::Trepar
                                    | super::mundo::terreno::ClasePaso::Saltar(_)
                                    | super::mundo::terreno::ClasePaso::Nadar
                            ) || (matches!(clase, super::mundo::terreno::ClasePaso::Trepar)
                                && self.fallos_trepando.get(&id).copied().unwrap_or(0) < 5)
                                || (matches!(clase, super::mundo::terreno::ClasePaso::Saltar(_))
                                    && self.fallos_saltando.get(&id).copied().unwrap_or(0) < 5)
                        })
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
            // Primero, no quedar donde lo alcanzan más rivales de los que
            // puede aguantar (`exceso`); si todo lo que avanza lo expone más
            // que donde está, se queda.
            let expone = |c: usize| exceso(id, self.base.posiciones[c]);
            let aqui = expone(origen);
            let candidatas = if candidatas.iter().all(|&c| expone(c) > aqui) {
                vec![origen]
            } else {
                candidatas
            };
            let mut mejor: Option<((u32, i64), usize)> = None;
            for c in candidatas {
                disposicion[k].1 = self.base.posiciones[c];
                let mut costo = self.intercambio(&disposicion);
                if !atacante {
                    costo += i64::from(AVANCE_DEFENSOR * u32::from(distancia[c].min(40)));
                }
                let clave = (expone(c), costo);
                if mejor.is_none_or(|(m, _)| clave < m) {
                    mejor = Some((clave, c));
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
                llegadas
                    .iter()
                    .zip(&self.alcance_fuentes)
                    .flat_map(|(t, alcance)| {
                        std::iter::once(c)
                            .chain(self.golpea(*alcance, c))
                            .map(|q| t[q])
                    })
                    .min()
                    .unwrap_or(SIN_LLEGADA)
            })
            .collect()
    }

    /// Rutas desde `origen` hasta `limite` pulsos: cada paso cuesta 1 y
    /// `riesgo` más si el rival puede estar en contacto con esa casilla cuando
    /// el actor llega. Salir de la casilla de partida cuesta una reacción por
    /// cada rival pegado. No se cruzan casillas de enemigos ni las de
    /// `rodear`: compañeros que ya no se van a correr. `exponerse` es lo que
    /// le cuesta a quien se cuida pararse en cada casilla, por los rivales
    /// de más que lo alcanzarían (ver `PeligroInmediato`).
    #[allow(clippy::too_many_arguments)]
    fn rutas(
        &self,
        origen: usize,
        riesgo: u32,
        amenaza: &[u8],
        limite: u8,
        rodear: &BTreeSet<Posicion>,
        destinos: Option<&[usize]>,
        exponerse: Exponerse,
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
        // Reacciona cada rival que le llega a la casilla de partida: pegado o,
        // con lanza, a dos.
        let reacciones = u32::try_from(
            self.fuentes
                .iter()
                .zip(&self.alcance_fuentes)
                .filter(|((_, s), alcance)| {
                    *s != origen && self.golpea(**alcance, *s).any(|c| c == origen)
                })
                .count()
                + self.base.contactos[origen]
                    .iter()
                    .filter(|c| rivales.contains(c) && !self.fuentes.iter().any(|(_, s)| s == *c))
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
            for &(b, clase) in &self.base.pasos[a] {
                if self.agotado_desde(origen, clase) {
                    continue;
                }
                let n = clase.pulsos();
                let tiempo = nodos[a].tiempo.saturating_add(n + self.civil(b));
                if rivales.contains(&b) {
                    continue;
                }
                let salida = if a == origen {
                    RIESGO_REACCION * reacciones
                } else {
                    0
                };
                let costo_b = costo
                    + clase.costo_ruta()
                    + u32::from(self.civil(b))
                    + salida
                    + if amenaza[b] <= tiempo { riesgo } else { 0 }
                    + if aliados.contains(&b) {
                        COSTO_ALIADO
                    } else {
                        0
                    }
                    + exponerse.map_or(0, |e| e(self.base.posiciones[b]));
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

    /// El índice de una casilla, si es transitable.
    pub(in crate::encuentros) fn indice_de(&self, p: Posicion) -> Option<usize> {
        self.base.indice.get(&p).copied()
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

    /// Movimiento de `ficha` hacia el más barato de los `destinos`, por la
    /// ruta de menor riesgo.
    pub(in crate::encuentros) fn movimiento(
        &self,
        ficha: IdFicha,
        destinos: &[Posicion],
        riesgo: u32,
        amenaza: &[u8],
        rodear: &BTreeSet<Posicion>,
        exponerse: Exponerse,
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
            exponerse,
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
        })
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

    /// Las casillas que los nuestros no pueden cruzar: las de los rivales. A
    /// un civil se lo cruza cambiándose de lugar, con un paso más
    /// (`civil`); los nuestros se corren entre ellos.
    pub(super) fn ajenos(&self) -> BTreeSet<usize> {
        self.fuentes.iter().map(|(_, s)| *s).collect()
    }
    /// El paso de más que cuesta cruzar la casilla `c` si hay un civil
    /// (diseño de la carga, 4.10): se cambian de lugar.
    pub(super) fn civil(&self, c: usize) -> u8 {
        u8::from(self.estorbos.contains(&c))
    }

    fn calcular_llegadas(&self, ficha: IdFicha) -> BTreeMap<Posicion, u8> {
        let Some(origen) = self.origen(ficha) else {
            return BTreeMap::new();
        };
        self.inundar(origen, &self.ajenos(), &BTreeSet::new(), SIN_LLEGADA - 1)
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
    /// La casilla a la que eligió ir `ficha` en el último reparto (los
    /// encargos `Ir`), si eligió alguna.
    pub fn destino_elegido(&self, ficha: IdFicha) -> Option<Posicion> {
        self.direccion.destinos.get(&ficha).copied()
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
        let nodos = ev.rutas(origen, 0, &amenaza, 3, &BTreeSet::new(), None, None);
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
}
