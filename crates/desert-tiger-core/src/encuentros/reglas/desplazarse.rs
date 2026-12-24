//! Desplazamiento acrobático: trepar un nivel por pulso (contrato 17).
//!
//! Se resuelve al comienzo de la fase de movimiento, después de los golpes y
//! de las interacciones: quien fue detenido, cedido o incapacitado por la
//! fase de golpes no tira, y quien abrió, recogió, liberó o soltó ya consumió
//! su acción de este pulso. Los destinos confirmados (subir, aterrizar tras
//! caer, empujar a quien estaba debajo) vuelven como aspirantes para el
//! reparto simultáneo de `fase_movimiento`; nadie se posiciona a mano acá
//! salvo el que cae incapacitado/muerto o queda derribado, que no ocupa.
use super::super::mundo::terreno;
use super::super::*;
use std::collections::BTreeSet;

/// Dificultad del chequeo de trepada por nivel (d20, sin modificadores).
const DIFICULTAD_TREPAR: i16 = 3;
/// Fallos de trepada permitidos por ficha en todo el encuentro.
const MAX_FALLOS_TREPAR: u8 = 5;
/// Una caída de más de estos niveles aplica un golpe común.
const NIVELES_SIN_DANO: u16 = 4;

impl Encuentro {
    /// La casilla con suelo firme más alta en la misma columna que `desde`
    /// (incluida ella misma si ya está en suelo).
    fn suelo_bajo(&self, desde: Posicion) -> Posicion {
        let mut z = desde.z;
        loop {
            let p = Posicion { z, ..desde };
            if self.suelo(p) || z == 0 {
                return p;
            }
            z -= 1;
        }
    }

    /// Aplica el golpe por caída si corresponde y devuelve si hubo daño.
    fn dano_de_caida(&mut self, i: usize, altura: u16) -> bool {
        if altura <= NIVELES_SIN_DANO {
            return false;
        }
        let f = &mut self.fichas[i];
        f.golpes = (f.golpes + 1).min(3);
        true
    }

    /// Resuelve las trepadas propuestas este pulso.
    ///
    /// Devuelve `(aspirantes, caidas_forzosas, trepas_logradas)`: los
    /// aspirantes entran al reparto de `fase_movimiento`; las caídas forzosas
    /// son los aterrizajes tras un fallo (si el reparto los niega, el que cae
    /// queda derribado ahí); las trepas logradas se anuncian solo si el
    /// reparto las permite.
    pub(in super::super) fn resolver_trepadas(
        &mut self,
        antes: &[Ficha],
        intentos: &[Intento],
        golpes: &ResultadoGolpes,
        azar: &mut dyn FuenteAzar,
        base: &[(usize, Posicion)],
        reservados: &BTreeSet<Posicion>,
    ) -> Result<(Vec<(usize, Posicion)>, Vec<(usize, Posicion)>, Vec<(usize, Posicion, Posicion)>), ErrorEncuentro> {
        let (detenidos, cedidos, _) = golpes;
        // Quien quedó incapacitado o muerto ya no está derribado: manda el
        // estado normal de golpes.
        for f in &mut self.fichas {
            if f.golpes >= 2 {
                f.derribado = false;
            }
        }
        let mut aspirantes: Vec<(usize, Posicion)> = vec![];
        let mut caidas: Vec<(usize, Posicion)> = vec![];
        let mut logradas: Vec<(usize, Posicion, Posicion)> = vec![];
        for &i in &self.prioridad.clone() {
            let desde = self.fichas[i].posicion;
            // Incapacitado (o muerto) en la pared: cae sin tirar.
            if terreno::en_pared(self, desde) && self.fichas[i].golpes >= 2 && !self.fichas[i].salio {
                let destino = self.suelo_bajo(desde);
                let altura = desde.z - destino.z;
                let dano = self.dano_de_caida(i, altura);
                self.sucesos.push(Suceso::Caida {
                    ficha: antes[i].id,
                    desde,
                    hasta: destino,
                    dano,
                });
                self.fichas[i].posicion = destino;
                self.fichas[i].derribado = false;
                continue;
            }
            let Intento::Trepar(destino_intentado) = intentos[i] else {
                continue;
            };
            if detenidos.contains(&i) || cedidos.contains(&i) || !self.fichas[i].puede_actuar() {
                continue;
            }
            if self.cargando(self.fichas[i].id) || self.fichas[i].fallos_trepando >= MAX_FALLOS_TREPAR {
                continue;
            }
            let dado = sortear(azar, 20)? as i16 + 1;
            if dado >= DIFICULTAD_TREPAR {
                aspirantes.push((i, destino_intentado));
                logradas.push((i, desde, destino_intentado));
                continue;
            }
            // Fallo: solo esta tirada hecha y fallada suma al tope.
            self.fichas[i].fallos_trepando =
                (self.fichas[i].fallos_trepando + 1).min(u8::MAX);
            let destino = self.suelo_bajo(desde);
            let altura = desde.z - destino.z;
            let dano = self.dano_de_caida(i, altura);
            self.sucesos.push(Suceso::Caida {
                ficha: antes[i].id,
                desde,
                hasta: destino,
                dano,
            });
            if self.fichas[i].golpes >= 2 {
                // Incapacitado o muerto por la caída: no ocupa ni empuja.
                self.fichas[i].posicion = destino;
                self.fichas[i].derribado = false;
                continue;
            }
            if destino == desde {
                continue;
            }
            // ¿Hay alguien capaz parado en el destino?
            let ocupante = self.fichas.iter().position(|f| {
                f.id != self.fichas[i].id && f.puede_actuar() && f.posicion == destino
            });
            let Some(j) = ocupante else {
                aspirantes.push((i, destino));
                caidas.push((i, destino));
                continue;
            };
            // Si el ocupante ya se va por su propio aspirante, no hace falta empujar.
            if base.iter().any(|(k, p)| *k == j && *p != destino) {
                aspirantes.push((i, destino));
                caidas.push((i, destino));
                continue;
            }
            // Un solo empuje, sin cadena: a una vecina libre ya no reservada ni
            // destino de otro aspirante, en el orden de la cesión por golpe.
            let ocupada_por_capaz = |q: Posicion, fichas: &[Ficha]| {
                fichas
                    .iter()
                    .any(|f| f.puede_actuar() && f.posicion == q)
            };
            let hueco = self
                .vecinos_caminables(self.fichas[j].posicion)
                .into_iter()
                .filter(|&q| {
                    q != destino
                        && !reservados.contains(&q)
                        && !base.iter().any(|(_, p)| *p == q)
                        && !aspirantes.iter().any(|(_, p)| *p == q)
                        && !ocupada_por_capaz(q, &self.fichas)
                })
                .max_by_key(|q| (distancia(*q, desde), std::cmp::Reverse(*q)));
            match hueco {
                Some(q) => {
                    self.sucesos.push(Suceso::Cede {
                        ficha: self.fichas[j].id,
                        por: antes[i].id,
                        desde: self.fichas[j].posicion,
                        hasta: q,
                    });
                    aspirantes.push((j, q));
                    aspirantes.push((i, destino));
                    caidas.push((i, destino));
                }
                None => {
                    // Nadie se mueve en el empuje: el que cayó queda derribado ahí.
                    self.fichas[i].posicion = destino;
                    self.fichas[i].derribado = true;
                    self.sucesos.push(Suceso::Derribado {
                        ficha: antes[i].id,
                        en: destino,
                    });
                }
            }
        }
        Ok((aspirantes, caidas, logradas))
    }

    /// Levanta a los derribados cuya casilla ya no ocupa ninguna ficha capaz.
    /// Se llama al cerrar la fase de movimiento: actúan desde el pulso
    /// siguiente.
    pub(super) fn levantar_derribados(&mut self) {
        for idx in 0..self.fichas.len() {
            if !self.fichas[idx].derribado || self.fichas[idx].golpes >= 2 {
                continue;
            }
            let p = self.fichas[idx].posicion;
            let ocupado = self.fichas.iter().enumerate().any(|(k, f)| {
                k != idx
                    && f.puede_actuar()
                    && f.posicion.x == p.x
                    && f.posicion.y == p.y
                    && f.posicion.z.abs_diff(p.z) < 2
            });
            if !ocupado {
                self.fichas[idx].derribado = false;
            }
        }
    }
}
