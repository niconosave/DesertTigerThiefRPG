//! La lectura de los tiros (contrato 23, §10.1 y §10.8): lo que se tiran
//! los dos bandos por pulso, cada uno donde lo pone la cuenta que pregunta.
//!
//! Va aparte del peligro: el mapa de peligro dice dónde llegan a pegar los
//! rivales, y esta lectura, cuánto se hieren tirando. La línea es la real,
//! con la misma regla que el tiro (`linea_libre_con`, `cobertura_con`), sobre
//! lo que tapa y cubre cada casilla (`LineasDeTiro`).
use super::*;

/// La lectura de los tiros de un evaluador.
pub(super) struct Tiros {
    lineas: std::sync::Arc<crate::encuentros::vigilancia::LineasDeTiro>,
    /// Los que pueden tirar, de los dos bandos: sus fichas y si son de los
    /// nuestros.
    tiradores: Vec<(IdFicha, bool)>,
    /// `le_tiran` de las casillas ya preguntadas: las rutas preguntan
    /// muchas veces por las mismas.
    preguntadas: std::cell::RefCell<BTreeMap<usize, bool>>,
}

impl Tiros {
    /// La lectura, si alguien que pelea puede tirar; si no, nada.
    pub(super) fn de(enc: &Encuentro, aliado: bool) -> Option<Self> {
        let tiradores: Vec<(IdFicha, bool)> = enc
            .fichas
            .iter()
            .filter(|f| f.pelea() && f.equipo.distancia.is_some() && f.equipo.municion() > 0)
            .map(|f| (f.id, f.aliado == aliado))
            .collect();
        (!tiradores.is_empty()).then(|| Self {
            lineas: enc.lineas_de_tiro(),
            tiradores,
            preguntadas: Default::default(),
        })
    }
}

impl Evaluador {
    /// Dónde está cada uno que pelea, de los dos bandos: lo que dice
    /// `donde` o, si no figura, su casilla de hoy. Los nuestros primero.
    fn parados(
        &self,
        donde: &BTreeMap<IdFicha, usize>,
    ) -> (Vec<(IdFicha, usize)>, Vec<(IdFicha, usize)>) {
        let nuestros = self
            .miembros
            .iter()
            .filter(|(id, _, _)| self.pelean.contains_key(id))
            .filter_map(|(id, _, _)| {
                Some((*id, donde.get(id).copied().or_else(|| self.origen(*id))?))
            })
            .collect();
        let rivales = self
            .fuentes
            .iter()
            .filter(|(id, _)| self.pelean.contains_key(id))
            .map(|(id, s)| (*id, donde.get(id).copied().unwrap_or(*s)))
            .collect();
        (nuestros, rivales)
    }

    /// Lo que tiramos menos lo que nos tiran en un pulso, en milésimos de
    /// herida, con cada uno donde dice `donde`. `quedan` es la munición de
    /// cada tirador, y se gasta.
    ///
    /// Cada uno que puede tirar le tira al rival al que más hiere: en su
    /// alcance, con la línea libre, y sin uno de sus compañeros pegado al
    /// blanco, porque ahí no tira por miedo. Quien tiene un rival pegado no
    /// tira.
    fn tiros_del_pulso(
        &self,
        donde: &BTreeMap<IdFicha, usize>,
        corren: &BTreeSet<IdFicha>,
        quedan: &mut BTreeMap<IdFicha, u8>,
    ) -> i64 {
        let Some(tiros) = &self.tiros else {
            return 0;
        };
        let (nuestros, rivales) = self.parados(donde);
        let mut valor = 0;
        for &(id, nuestro) in &tiros.tiradores {
            let (suyos, blancos) = if nuestro {
                (&nuestros, &rivales)
            } else {
                (&rivales, &nuestros)
            };
            let (Some(&(_, c)), Some(tirador)) =
                (suyos.iter().find(|(s, _)| *s == id), self.pelean.get(&id))
            else {
                continue;
            };
            let (Some(alcance), Some(resto)) = (tirador.alcance_tiro(), quedan.get(&id).copied())
            else {
                continue;
            };
            let contactos = &self.base.contactos;
            if resto == 0
                || !tirador.atento()
                || corren.contains(&id)
                || blancos.iter().any(|(_, b)| contactos[c].contains(b))
            {
                continue;
            }
            let desde = self.base.posiciones[c];
            let mejor = blancos
                .iter()
                .filter(|(_, b)| {
                    !suyos
                        .iter()
                        .any(|(s, q)| *s != id && contactos[*b].contains(q))
                })
                .filter_map(|(b, cb)| {
                    let hasta = self.base.posiciones[*cb];
                    let llega = Encuentro::distancia_tiro(desde, hasta) <= alcance
                        && tiros.lineas.libre(desde, hasta);
                    let blanco = self.pelean.get(b).filter(|_| llega)?;
                    Some(tirador.hiere_tirando(blanco, tiros.lineas.cobertura(desde, hasta)))
                })
                .max()
                .unwrap_or(0);
            if mejor > 0 {
                quedan.insert(id, resto - 1);
                valor += if nuestro { mejor } else { -mejor };
            }
        }
        valor
    }

    /// Lo que tiramos menos lo que nos tiran en `pulsos` pulsos, con cada
    /// uno en cada pulso donde dice `donde` (contrato 23, §10.8, punto 2).
    /// Los que `corren` no tiran.
    pub(super) fn tiros_durante(
        &self,
        pulsos: u8,
        corren: &BTreeSet<IdFicha>,
        donde: impl Fn(u8) -> BTreeMap<IdFicha, usize>,
    ) -> i64 {
        let Some(tiros) = &self.tiros else {
            return 0;
        };
        let _perfil = crate::perfil::medir("tiros_durante");
        let mut quedan: BTreeMap<IdFicha, u8> = tiros
            .tiradores
            .iter()
            .filter_map(|(id, _)| Some((*id, self.pelean.get(id)?.municion())))
            .collect();
        (0..pulsos.min(HORIZONTE_EXPOSICION))
            .map(|t| self.tiros_del_pulso(&donde(t), corren, &mut quedan))
            .sum()
    }

    /// Los rivales que hoy tienen a la casilla `c` en su alcance, desde donde
    /// están, y si a alguno le queda la línea libre (contrato 23, §10.8,
    /// punto 4): `(alguno en alcance, a alguno le llega)`.
    fn tiros_a(&self, c: usize) -> (bool, bool) {
        let Some(tiros) = &self.tiros else {
            return (false, false);
        };
        let hasta = self.base.posiciones[c];
        let mut en_alcance = false;
        for (id, _) in tiros.tiradores.iter().filter(|(_, nuestro)| !nuestro) {
            let Some((_, s)) = self.fuentes.iter().find(|(r, _)| r == id) else {
                continue;
            };
            let Some(t) = self
                .pelean
                .get(id)
                .filter(|t| t.atento() && t.municion() > 0)
            else {
                continue;
            };
            let desde = self.base.posiciones[*s];
            if t.alcance_tiro()
                .is_some_and(|a| Encuentro::distancia_tiro(desde, hasta) <= a)
            {
                en_alcance = true;
                if tiros.lineas.libre(desde, hasta) {
                    return (true, true);
                }
            }
        }
        (en_alcance, false)
    }

    /// Si a la casilla `c` le llega hoy el tiro de algún rival.
    pub(super) fn le_tiran(&self, c: usize) -> bool {
        let Some(tiros) = &self.tiros else {
            return false;
        };
        if let Some(&r) = tiros.preguntadas.borrow().get(&c) {
            return r;
        }
        let r = self.tiros_a(c).1;
        tiros.preguntadas.borrow_mut().insert(c, r);
        r
    }

    /// Si a la casilla `p` le llega hoy el tiro de algún rival: para el
    /// costo de los caminos (contrato 23, §10.8, punto 6).
    pub(in crate::encuentros) fn le_tiran_en(&self, p: Posicion) -> bool {
        self.base.indice.get(&p).is_some_and(|c| self.le_tiran(*c))
    }

    /// Si la casilla `c` está a cubierto: algún rival la tiene en su alcance,
    /// pero algo le tapa la línea. Estar fuera del alcance no es cubrirse.
    pub(super) fn a_cubierto(&self, c: usize) -> bool {
        self.tiros_a(c) == (true, false)
    }

    /// Lo antes que un tirador, nuestro o de ellos, puede tener a tiro a uno
    /// del otro bando: los pasos que le faltan para que quede en su alcance,
    /// con el nuestro y el rival (contrato 23, §10.8, punto 8). La línea no
    /// se mira: el que tira se puede correr.
    pub(super) fn tiro_mas_cercano(&self) -> Option<(u8, IdFicha, IdFicha)> {
        let tiros = self.tiros.as_ref()?;
        let (nuestros, rivales) = self.parados(&BTreeMap::new());
        tiros
            .tiradores
            .iter()
            .filter_map(|&(id, nuestro)| {
                let t = self
                    .pelean
                    .get(&id)
                    .filter(|t| t.atento() && t.municion() > 0)?;
                let alcance = t.alcance_tiro()?;
                let (suyos, blancos) = if nuestro {
                    (&nuestros, &rivales)
                } else {
                    (&rivales, &nuestros)
                };
                let (_, c) = suyos.iter().find(|(s, _)| *s == id)?;
                let desde = self.base.posiciones[*c];
                blancos
                    .iter()
                    .map(|(b, cb)| {
                        let d = Encuentro::distancia_tiro(desde, self.base.posiciones[*cb]);
                        let pasos = u8::try_from(d.saturating_sub(alcance)).unwrap_or(u8::MAX);
                        if nuestro {
                            (pasos, id, *b)
                        } else {
                            (pasos, *b, id)
                        }
                    })
                    .min()
            })
            .min()
    }

    /// El menor alcance de tiro de los `actores` que pueden tirar, si hay.
    pub(super) fn alcance_de_tiro(&self, actores: &[IdFicha]) -> Option<u16> {
        actores
            .iter()
            .filter_map(|id| self.pelean.get(id))
            .filter(|t| t.municion() > 0)
            .filter_map(|t| t.alcance_tiro())
            .min()
    }

    /// Si en el encuentro alguien que pelea puede tirar.
    pub(in crate::encuentros) fn hay_tiros(&self) -> bool {
        self.tiros.is_some()
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::encuentros::direccion::combate::pruebas::{campamento, ubicar};

    /// Lo que se tiran en un pulso, desde los guardias.
    fn un_pulso(e: &Encuentro) -> i64 {
        Evaluador::nuevo(e, false).tiros_durante(1, &BTreeSet::new(), |_| BTreeMap::new())
    }

    #[test]
    fn la_lectura_de_los_tiros() {
        // B3 con arco corto, a 4 casillas de G0.
        let mut e = campamento(2, 1, 0);
        ubicar(&mut e, &[(0, 8, 8), (1, 8, 9), (2, 28, 14), (3, 12, 8)]);
        let b = e.fichas.iter().position(|f| f.id.0 == 3).unwrap();
        e.fichas[b].equipo.distancia = Some(ArmaDistancia::ArcoCorto);
        assert!(un_pulso(&e) > 0);
        // Con un compañero suyo pegado a los dos, no les tira: el miedo a
        // herirlo.
        ubicar(&mut e, &[(2, 9, 8)]);
        assert_eq!(un_pulso(&e), 0);
        // Fuera de alcance, nada.
        ubicar(&mut e, &[(2, 28, 14), (3, 26, 8)]);
        assert_eq!(un_pulso(&e), 0);
        // Sin munición, nada.
        ubicar(&mut e, &[(3, 12, 8)]);
        e.fichas[b].equipo.municion_gastada = 12;
        assert_eq!(un_pulso(&e), 0);
    }
}
