//! La carga simulada (diseño de la carga, 4.10, punto 3): una sola cuenta
//! para saber cómo termina una carga, que usan la decisión de cargar (4.9),
//! el que la recibe y, al lanzarse, la carrera.
//!
//! 1. **El blanco.** Se prueban los enemigos a los que alguien llega antes,
//!    hasta `BLANCOS_PROBADOS`. Gana el que da mejor la cuenta del choque.
//! 2. **El líder** es el que llega antes a una casilla de ataque del blanco,
//!    contando los desniveles. En una contracarga, el blanco recorre el mismo
//!    camino al revés y se encuentran en el medio.
//! 3. **Los compañeros conservan su lado.** Los pegados al líder, en cadena,
//!    anotan dónde están respecto de él, medido según su rumbo (hacia la
//!    casilla de su camino `RUMBO_ADELANTE` pasos más adelante). En cada
//!    pulso van a ese lugar junto a donde está el líder. Si es una pared o
//!    está tomado, entran detrás de él, por su rastro, en el orden de la
//!    cadena. Quien no está en la cadena va a la casilla de ataque más
//!    cercana.
//! 4. **Pulso por pulso**, los dos bandos a la vez, sin que dos queden en la
//!    misma casilla. Quien queda pegado a un rival se planta.
//! 5. **Al final**, cada compañero va a la casilla de ataque libre más
//!    cercana a su lugar, de izquierda a derecha.
use super::formacion::rumbo;
use super::*;

/// El rumbo del líder mira hacia la casilla de su camino que está esta
/// cantidad de pasos más adelante: con 1, giraría en cada zigzag.
const RUMBO_ADELANTE: usize = 3;
/// Blancos que se prueban, del más cercano al más lejano.
const BLANCOS_PROBADOS: usize = 3;
/// Sin tope de carrera, pulsos que siguen después de que llega el líder para
/// que los demás alcancen su lugar.
const PULSOS_DE_MAS: usize = 4;
/// Distancia hasta la que alguien busca una casilla de ataque libre al final.
const ALCANCE_FINAL: u16 = 2;

/// Qué hace el que recibe la carga.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::encuentros) enum Respuesta {
    /// Se queda en las casillas dadas (donde está o en su línea).
    Quieto,
    /// Sale al encuentro: su líder es el blanco.
    Contracarga,
}

/// Cómo termina una carga simulada.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::encuentros) struct CargaSimulada {
    pub blanco: IdFicha,
    pub lider: IdFicha,
    /// Dónde está, al final de cada pulso, cada uno que se mueve.
    pub caminos: BTreeMap<IdFicha, Vec<Posicion>>,
    pub finales: BTreeMap<IdFicha, Posicion>,
    /// La cuenta del choque en las casillas finales, para los nuestros.
    pub valor: i64,
}

/// Cómo elige su casilla cada uno en la simulación.
#[derive(Clone)]
enum Guia {
    /// Sigue su camino, casilla por casilla.
    Lider { camino: Vec<usize>, paso: usize },
    /// Su lugar respecto del líder (`lider`, índice entre los que se mueven):
    /// adelante y al costado, según el rumbo; `rango` es su orden en la
    /// cadena.
    Lado {
        lider: usize,
        marco: (i32, i32),
        rango: usize,
    },
    /// Fuera de la cadena: hacia esa casilla.
    Suelto(usize),
}

#[derive(Clone)]
struct Marcha {
    id: IdFicha,
    /// Del bando que carga.
    carga: bool,
    casilla: usize,
    guia: Guia,
    espera: u8,
    plantado: bool,
    rumbo: (i32, i32),
    rastro: Vec<usize>,
}

/// Coordenadas de `o` en el marco del rumbo `f`: cuánto adelante y cuánto a
/// la izquierda (redondeado a la casilla).
fn en_marco(o: (i32, i32), f: (i32, i32)) -> (i32, i32) {
    let s = (-f.1, f.0);
    let ff = f.0 * f.0 + f.1 * f.1;
    let redondear = |n: i32| (2 * n + ff * n.signum()) / (2 * ff);
    (
        redondear(o.0 * f.0 + o.1 * f.1),
        redondear(o.0 * s.0 + o.1 * s.1),
    )
}

/// El desplazamiento de las coordenadas `(a, b)` en el marco del rumbo `f`.
fn desde_marco((a, b): (i32, i32), f: (i32, i32)) -> (i32, i32) {
    (a * f.0 - b * f.1, a * f.1 + b * f.0)
}

impl Evaluador {
    /// Nuestra carga con `actores`, contra los rivales donde están.
    pub(in crate::encuentros) fn simular_nuestra_carga(
        &self,
        actores: &[IdFicha],
        respuesta: Respuesta,
        limite: Option<u8>,
    ) -> Option<CargaSimulada> {
        let cargan: Vec<(IdFicha, usize)> = actores
            .iter()
            .filter(|id| self.pelean.contains_key(id))
            .filter_map(|id| Some((*id, self.origen(*id)?)))
            .collect();
        let reciben: Vec<(IdFicha, usize)> = self
            .fuentes
            .iter()
            .filter(|(id, _)| self.pelean.contains_key(id))
            .copied()
            .collect();
        self.simular_carga(&cargan, &reciben, true, respuesta, limite)
    }

    /// La carga de los rivales atentos contra los nuestros, que esperan en
    /// `lugares` (los demás, donde están) o salen al encuentro. Sin rivales
    /// que puedan cargar, la cuenta con todos quietos.
    pub(in crate::encuentros) fn recibir_carga(
        &self,
        lugares: &BTreeMap<IdFicha, Posicion>,
        respuesta: Respuesta,
    ) -> i64 {
        let _perfil = crate::perfil::medir("recibir_carga");
        let reciben: Vec<(IdFicha, usize)> = self
            .actuales
            .iter()
            .filter(|(id, _)| self.movil(**id) && self.pelean.contains_key(id))
            .filter_map(|(id, p)| {
                let p = lugares.get(id).unwrap_or(p);
                Some((*id, *self.base.indice.get(p)?))
            })
            .collect();
        let atentos: Vec<(IdFicha, usize)> = self
            .fuentes
            .iter()
            .filter(|(id, _)| self.pelean.get(id).is_some_and(|c| c.atento()))
            .copied()
            .collect();
        // Quien rinde más tirando no corre, como en `acometen`; si todos se
        // quedarían, corren todos (contrato 23, §9.1).
        let corren: Vec<(IdFicha, usize)> = atentos
            .iter()
            .copied()
            .filter(|(id, _)| !self.tiran.contains(id))
            .collect();
        let cargan = if corren.is_empty() { atentos } else { corren };
        // Sin carga, todos quietos: el choque donde están y los tiros de la
        // espera, hasta el horizonte (contrato 23, §10.8, punto 2).
        let quietos = || {
            let donde: BTreeMap<IdFicha, usize> = reciben.iter().copied().collect();
            self.valor_en(&donde, &BTreeMap::new(), &BTreeSet::new())
                + self.tiros_durante(HORIZONTE_EXPOSICION, &BTreeSet::new(), |_| donde.clone())
        };
        match self.simular_carga(&cargan, &reciben, false, respuesta, None) {
            None => quietos(),
            // Con tiros, el rival también puede quedarse tirando: vale lo
            // peor para nosotros.
            Some(s) if self.hay_tiros() => s.valor.min(quietos()),
            Some(s) => s.valor,
        }
    }

    /// La carga de `cargan` contra `reciben` (cada uno con su casilla), con
    /// la respuesta dada. `cargan_nuestros`: si los que cargan son de este
    /// bando; si no, el valor sigue siendo el nuestro y el blanco es el que
    /// más les conviene a ellos. Con `limite`, la carrera dura eso; sin él,
    /// se simula hasta que todos llegan, como si ya estuvieran en posición.
    pub(in crate::encuentros) fn simular_carga(
        &self,
        cargan: &[(IdFicha, usize)],
        reciben: &[(IdFicha, usize)],
        cargan_nuestros: bool,
        respuesta: Respuesta,
        limite: Option<u8>,
    ) -> Option<CargaSimulada> {
        let _perfil = crate::perfil::medir("simular_carga");
        if cargan.is_empty() || reciben.is_empty() {
            return None;
        }
        let tomadas: BTreeSet<usize> = reciben.iter().map(|(_, c)| *c).collect();
        let arboles: Vec<(Vec<u8>, Vec<usize>)> = cargan
            .iter()
            .map(|(_, c)| self.arbol(*c, &tomadas))
            .collect();
        let ataques: Vec<Vec<usize>> = reciben
            .iter()
            .map(|(_, c)| {
                self.base.contactos[*c]
                    .iter()
                    .copied()
                    .filter(|q| !tomadas.contains(q))
                    .collect()
            })
            .collect();
        let mut blancos: Vec<(u8, usize)> = (0..reciben.len())
            .filter_map(|j| {
                let t = arboles
                    .iter()
                    .flat_map(|(t, _)| ataques[j].iter().map(|q| t[*q]))
                    .min()?;
                (t != SIN_LLEGADA && limite.is_none_or(|l| t <= l)).then_some((t, j))
            })
            .collect();
        blancos.sort();
        blancos.truncate(BLANCOS_PROBADOS);
        let mut mejor: Option<CargaSimulada> = None;
        for (_, j) in blancos {
            let Some(s) = self.simular_contra(
                cargan,
                reciben,
                j,
                &arboles,
                &ataques[j],
                cargan_nuestros,
                respuesta,
                limite,
            ) else {
                continue;
            };
            let gana = mejor.as_ref().is_none_or(|m| {
                if cargan_nuestros {
                    s.valor > m.valor
                } else {
                    s.valor < m.valor
                }
            });
            if gana {
                mejor = Some(s);
            }
        }
        mejor
    }

    /// La carga contra el blanco `reciben[j]`.
    #[allow(clippy::too_many_arguments)]
    fn simular_contra(
        &self,
        cargan: &[(IdFicha, usize)],
        reciben: &[(IdFicha, usize)],
        j: usize,
        arboles: &[(Vec<u8>, Vec<usize>)],
        ataque: &[usize],
        cargan_nuestros: bool,
        respuesta: Respuesta,
        limite: Option<u8>,
    ) -> Option<CargaSimulada> {
        let (k, meta) = (0..cargan.len())
            .flat_map(|k| ataque.iter().map(move |&q| (arboles[k].0[q], k, q)))
            .filter(|(t, ..)| *t != SIN_LLEGADA)
            .min()
            .map(|(_, k, q)| (k, q))?;
        let camino = reconstruir(&arboles[k].1, cargan[k].1, meta);
        let (ida, vuelta) = if respuesta == Respuesta::Contracarga {
            let medio = camino.len().div_ceil(2);
            let vuelta: Vec<usize> = camino[medio..].iter().rev().copied().collect();
            (camino[..medio].to_vec(), vuelta)
        } else {
            (camino, vec![])
        };
        let mut marchas = self.columna(cargan, k, ida, true);
        if respuesta == Respuesta::Contracarga {
            marchas.extend(self.columna(reciben, j, vuelta, false));
        }
        let quietos: Vec<usize> = if respuesta == Respuesta::Contracarga {
            vec![]
        } else {
            reciben.iter().map(|(_, c)| *c).collect()
        };
        let largo = match &marchas[0].guia {
            Guia::Lider { camino, .. } => self.pulsos_de(cargan[k].1, camino),
            _ => 0,
        };
        let pulsos = limite.map_or(largo + PULSOS_DE_MAS, usize::from);
        let mut caminos: BTreeMap<IdFicha, Vec<Posicion>> = BTreeMap::new();
        for _ in 0..pulsos {
            self.un_pulso(&mut marchas, &quietos);
            for m in &marchas {
                caminos
                    .entry(m.id)
                    .or_default()
                    .push(self.base.posiciones[m.casilla]);
            }
        }
        self.al_final(&mut marchas, &quietos, &mut caminos);
        let mut de_a = BTreeMap::new();
        let mut de_b: BTreeMap<IdFicha, usize> = reciben.iter().copied().collect();
        for m in &marchas {
            if m.carga {
                de_a.insert(m.id, m.casilla);
            } else {
                de_b.insert(m.id, m.casilla);
            }
        }
        // Llegan con impulso los que corrieron: en una contracarga, los dos
        // bandos.
        let corrieron: BTreeSet<IdFicha> = marchas.iter().map(|m| m.id).collect();
        let choque = if cargan_nuestros {
            self.valor_en(&de_a, &de_b, &corrieron)
        } else {
            self.valor_en(&de_b, &de_a, &corrieron)
        };
        // Los tiros mientras corren, pulso por pulso, hasta el choque; los
        // que corren no tiran (contrato 23, §10.8, punto 2).
        let partida: BTreeMap<IdFicha, usize> = cargan.iter().chain(reciben).copied().collect();
        let tiros = self.tiros_durante(u8::try_from(pulsos).unwrap_or(u8::MAX), &corrieron, |t| {
            let mut donde = partida.clone();
            for (id, camino) in &caminos {
                let p = camino.get(usize::from(t)).or(camino.last());
                if let Some(c) = p.and_then(|p| self.base.indice.get(p)) {
                    donde.insert(*id, *c);
                }
            }
            donde
        });
        let valor = choque + tiros;
        let finales = de_a
            .iter()
            .chain(&de_b)
            .map(|(id, c)| (*id, self.base.posiciones[*c]))
            .collect();
        Some(CargaSimulada {
            blanco: reciben[j].0,
            lider: cargan[k].0,
            caminos,
            finales,
            valor,
        })
    }

    /// Los de un bando que se mueven: el líder (`k`) con su camino y los
    /// demás según la cadena de pegados a él.
    fn columna(
        &self,
        miembros: &[(IdFicha, usize)],
        k: usize,
        camino: Vec<usize>,
        carga: bool,
    ) -> Vec<Marcha> {
        let origen = miembros[k].1;
        let adelante = camino
            .get(RUMBO_ADELANTE.min(camino.len()).saturating_sub(1))
            .copied()
            .unwrap_or(origen);
        let rumbo0 = self.rumbo_entre(origen, adelante).unwrap_or((1, 0));
        let lider = Marcha {
            id: miembros[k].0,
            carga,
            casilla: origen,
            guia: Guia::Lider { camino, paso: 0 },
            espera: 0,
            plantado: false,
            rumbo: rumbo0,
            rastro: vec![origen],
        };
        // La cadena de pegados, en el orden en que se alcanzan.
        let mut en_cadena = vec![k];
        let mut i = 0;
        while i < en_cadena.len() {
            let c = miembros[en_cadena[i]].1;
            for (o, (_, q)) in miembros.iter().enumerate() {
                if !en_cadena.contains(&o) && self.base.contactos[c].contains(q) {
                    en_cadena.push(o);
                }
            }
            i += 1;
        }
        let p0 = self.base.posiciones[origen];
        let base = 0;
        let mut marchas = vec![lider];
        for (rango, &o) in en_cadena.iter().enumerate().skip(1) {
            let q = self.base.posiciones[miembros[o].1];
            let o_rel = (
                i32::from(q.x) - i32::from(p0.x),
                i32::from(q.y) - i32::from(p0.y),
            );
            marchas.push(self.marcha(
                miembros[o],
                carga,
                Guia::Lado {
                    lider: base,
                    marco: en_marco(o_rel, rumbo0),
                    rango,
                },
            ));
        }
        for (o, m) in miembros.iter().enumerate() {
            if !en_cadena.contains(&o) {
                let meta = self.ataque_mas_cercano(m.1, miembros);
                marchas.push(self.marcha(*m, carga, Guia::Suelto(meta)));
            }
        }
        marchas
    }

    fn marcha(&self, (id, casilla): (IdFicha, usize), carga: bool, guia: Guia) -> Marcha {
        Marcha {
            id,
            carga,
            casilla,
            guia,
            espera: 0,
            plantado: false,
            rumbo: (1, 0),
            rastro: vec![casilla],
        }
    }

    /// Un pulso de la simulación. Los índices de líder en `Guia::Lado` son
    /// relativos al primero de cada bando en `marchas`.
    fn un_pulso(&self, marchas: &mut [Marcha], quietos: &[usize]) {
        let primero_b = marchas.iter().position(|m| !m.carga);
        for i in 0..marchas.len() {
            let m = marchas[i].clone();
            if m.plantado {
                continue;
            }
            if m.espera > 0 {
                marchas[i].espera -= 1;
                continue;
            }
            let ocupada = |marchas: &[Marcha], c: usize| {
                quietos.contains(&c)
                    || marchas
                        .iter()
                        .enumerate()
                        .any(|(o, x)| o != i && x.casilla == c)
            };
            let destino = match &m.guia {
                Guia::Lider { camino, paso } => camino.get(*paso).copied(),
                Guia::Lado {
                    lider,
                    marco,
                    rango,
                } => {
                    let l = if m.carga {
                        *lider
                    } else {
                        primero_b.unwrap_or(0) + lider
                    };
                    let jefe = &marchas[l];
                    let (dx, dy) = desde_marco(*marco, jefe.rumbo);
                    let lugar = self
                        .desplazada(jefe.casilla, dx, dy)
                        .filter(|c| !ocupada(marchas, *c));
                    lugar.or_else(|| {
                        let r = &jefe.rastro;
                        r.get(r.len().saturating_sub(1 + rango)).copied()
                    })
                }
                Guia::Suelto(meta) => Some(*meta),
            };
            let Some(destino) = destino.filter(|d| *d != m.casilla) else {
                continue;
            };
            let paso = match &m.guia {
                Guia::Lider { .. } => {
                    Some(destino).filter(|d| self.base.pasos[m.casilla].iter().any(|(b, _)| b == d))
                }
                _ => {
                    let lejos = distancia(
                        self.base.posiciones[m.casilla],
                        self.base.posiciones[destino],
                    );
                    self.base.pasos[m.casilla]
                        .iter()
                        .map(|(b, _)| *b)
                        .filter(|b| {
                            distancia(self.base.posiciones[*b], self.base.posiciones[destino])
                                < lejos
                        })
                        .min_by_key(|b| {
                            (
                                distancia(self.base.posiciones[*b], self.base.posiciones[destino]),
                                *b,
                            )
                        })
                }
            };
            let Some(b) = paso.filter(|b| !ocupada(marchas, *b)) else {
                continue;
            };
            let n = self.base.pasos[m.casilla]
                .iter()
                .find(|(q, _)| *q == b)
                .map_or(1, |(_, clase)| clase.pulsos())
                + self.civil(b);
            let x = &mut marchas[i];
            x.casilla = b;
            x.espera = n.saturating_sub(1);
            x.rastro.push(b);
            if let Guia::Lider { camino, paso } = &mut x.guia {
                *paso += 1;
                let adelante = camino
                    .get((*paso + RUMBO_ADELANTE).min(camino.len()).saturating_sub(1))
                    .copied()
                    .unwrap_or(b);
                if let Some(r) = self.rumbo_entre(b, adelante) {
                    x.rumbo = r;
                }
            }
        }
        // Quien queda pegado a uno del otro bando se planta.
        let contrarios: Vec<(bool, usize)> = marchas
            .iter()
            .map(|m| (m.carga, m.casilla))
            .chain(quietos.iter().map(|c| (false, *c)))
            .collect();
        for m in marchas.iter_mut() {
            if contrarios
                .iter()
                .any(|(carga, c)| *carga != m.carga && self.base.contactos[m.casilla].contains(c))
            {
                m.plantado = true;
            }
        }
    }

    /// Al final, cada compañero que no quedó pegado va a la casilla de ataque
    /// libre más cercana, de izquierda a derecha según su lado.
    fn al_final(
        &self,
        marchas: &mut [Marcha],
        quietos: &[usize],
        caminos: &mut BTreeMap<IdFicha, Vec<Posicion>>,
    ) {
        let mut orden: Vec<usize> = (0..marchas.len())
            .filter(|&i| !marchas[i].plantado && !matches!(marchas[i].guia, Guia::Lider { .. }))
            .collect();
        orden.sort_by_key(|&i| match marchas[i].guia {
            Guia::Lado { marco, .. } => (0, -marco.1),
            _ => (1, 0),
        });
        for i in orden {
            let carga = marchas[i].carga;
            let contrarios: Vec<usize> = marchas
                .iter()
                .filter(|m| m.carga != carga)
                .map(|m| m.casilla)
                .chain(quietos.iter().copied().filter(|_| carga))
                .collect();
            let tomadas: BTreeSet<usize> = marchas
                .iter()
                .map(|m| m.casilla)
                .chain(quietos.iter().copied())
                .collect();
            let aqui = self.base.posiciones[marchas[i].casilla];
            let mejor = contrarios
                .iter()
                .flat_map(|c| self.base.contactos[*c].iter().copied())
                .filter(|q| !tomadas.contains(q))
                .filter(|q| distancia(aqui, self.base.posiciones[*q]) <= ALCANCE_FINAL)
                .min_by_key(|q| (distancia(aqui, self.base.posiciones[*q]), *q));
            if let Some(q) = mejor {
                let camino = caminos.entry(marchas[i].id).or_default();
                // A dos casillas, el camino pasa por una intermedia libre:
                // cada posición del camino es un paso que se puede dar.
                if distancia(aqui, self.base.posiciones[q]) > 1
                    && let Some(&(m, _)) = self.base.pasos[marchas[i].casilla]
                        .iter()
                        .filter(|(m, _)| !tomadas.contains(m))
                        .find(|(m, _)| self.base.pasos[*m].iter().any(|(r, _)| *r == q))
                {
                    camino.push(self.base.posiciones[m]);
                }
                marchas[i].casilla = q;
                marchas[i].plantado = true;
                camino.push(self.base.posiciones[q]);
            }
        }
    }

    /// Pulsos que tarda en recorrer `camino` desde `origen`.
    fn pulsos_de(&self, origen: usize, camino: &[usize]) -> usize {
        let mut a = origen;
        let mut total = 0;
        for &b in camino {
            total += usize::from(
                self.base.pasos[a]
                    .iter()
                    .find(|(q, _)| *q == b)
                    .map_or(1, |(_, clase)| clase.pulsos())
                    + self.civil(b),
            );
            a = b;
        }
        total
    }

    /// La casilla de ataque libre más cercana para quien está en `c`.
    fn ataque_mas_cercano(&self, c: usize, miembros: &[(IdFicha, usize)]) -> usize {
        let nuestras: BTreeSet<usize> = miembros.iter().map(|(_, q)| *q).collect();
        let contrarios: Vec<usize> = self
            .fuentes
            .iter()
            .map(|(_, s)| *s)
            .chain(
                self.actuales
                    .values()
                    .filter_map(|p| self.base.indice.get(p).copied()),
            )
            .filter(|s| !nuestras.contains(s))
            .collect();
        let aqui = self.base.posiciones[c];
        contrarios
            .iter()
            .flat_map(|s| self.base.contactos[*s].iter().copied())
            .min_by_key(|q| (distancia(aqui, self.base.posiciones[*q]), *q))
            .unwrap_or(c)
    }

    /// El rumbo, en ocho direcciones, de `a` hacia `b`.
    fn rumbo_entre(&self, a: usize, b: usize) -> Option<(i32, i32)> {
        let (p, q) = (self.base.posiciones[a], self.base.posiciones[b]);
        rumbo(
            f32::from(q.x) - f32::from(p.x),
            f32::from(q.y) - f32::from(p.y),
        )
    }

    /// La casilla transitable desplazada `(dx, dy)` de `c`.
    fn desplazada(&self, c: usize, dx: i32, dy: i32) -> Option<usize> {
        let p = self.base.posiciones[c];
        let x = u16::try_from(i32::from(p.x) + dx).ok()?;
        let y = u16::try_from(i32::from(p.y) + dy).ok()?;
        self.base.indice.get(&Posicion { x, y, z: p.z }).copied()
    }

    /// Pulsos hasta cada casilla desde `origen` y la casilla previa en el
    /// camino, sin pasar por `bloqueadas`; un civil cuesta un paso más.
    fn arbol(&self, origen: usize, bloqueadas: &BTreeSet<usize>) -> (Vec<u8>, Vec<usize>) {
        let n = self.base.posiciones.len();
        let mut tiempos = vec![SIN_LLEGADA; n];
        let mut previo = vec![usize::MAX; n];
        tiempos[origen] = 0;
        previo[origen] = origen;
        let mut cola = BinaryHeap::from([Reverse((0u8, origen))]);
        while let Some(Reverse((t, a))) = cola.pop() {
            if t != tiempos[a] {
                continue;
            }
            for &(b, clase) in &self.base.pasos[a] {
                let tb = t.saturating_add(clase.pulsos() + self.civil(b));
                if tb >= SIN_LLEGADA || tiempos[b] <= tb || bloqueadas.contains(&b) {
                    continue;
                }
                tiempos[b] = tb;
                previo[b] = a;
                cola.push(Reverse((tb, b)));
            }
        }
        (tiempos, previo)
    }
}

/// Las casillas del camino de `origen` a `meta` (sin la de partida).
fn reconstruir(previo: &[usize], origen: usize, meta: usize) -> Vec<usize> {
    let mut camino = vec![];
    let mut c = meta;
    while c != origen && previo[c] != usize::MAX {
        camino.push(c);
        c = previo[c];
    }
    camino.reverse();
    camino
}
