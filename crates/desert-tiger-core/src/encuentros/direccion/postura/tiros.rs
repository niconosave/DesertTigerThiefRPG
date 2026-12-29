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
        let mut quedan: BTreeMap<IdFicha, u8> = tiros
            .tiradores
            .iter()
            .filter_map(|(id, _)| Some((*id, self.pelean.get(id)?.municion())))
            .collect();
        (0..pulsos.min(HORIZONTE_EXPOSICION))
            .map(|t| self.tiros_del_pulso(&donde(t), corren, &mut quedan))
            .sum()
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
