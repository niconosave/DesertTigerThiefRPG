//! Desplazamiento acrobático: trepar, saltar sobre huecos y nadar (contrato 17).
//!
//! Se resuelve al comienzo de la fase de movimiento, después de los golpes y
//! de las interacciones: quien fue detenido, cedido o incapacitado por la
//! fase de golpes no tira, y quien abrió, recogió, liberó o soltó ya consumió
//! su acción de este pulso. Los destinos confirmados (subir, aterrizar tras
//! caer o saltar, empujar a quien estaba debajo) vuelven como aspirantes para
//! el reparto simultáneo de `fase_movimiento`; nadie se posiciona a mano acá
//! salvo el que cae incapacitado/muerto, el que se agarra o el que queda
//! derribado, que no ocupan.
use super::super::mundo::terreno;
use super::super::*;
use std::collections::BTreeSet;

/// Dificultad del chequeo de trepada por nivel (d20, sin modificadores).
pub(in crate::encuentros) const DIFICULTAD_TREPAR: i16 = 3;
/// Dificultad del salto según la distancia elegida (contrato 17 §6.5).
pub(in crate::encuentros) fn dificultad_salto(distancia: i16) -> i16 {
    match distancia {
        2 => 3,
        3 => 6,
        4 => 9,
        _ => 12,
    }
}
/// Una caída de más de estos niveles aplica un golpe común.
const NIVELES_SIN_DANO: u16 = 4;

impl Encuentro {
    /// La casilla con suelo firme más alta en la misma columna que `desde`
    /// (incluida ella misma si ya está en suelo).
    fn suelo_bajo(&self, desde: Posicion) -> Posicion {
        let mut z = desde.z;
        loop {
            let p = Posicion { z, ..desde };
            // Quien cae al agua queda en la superficie, nadando.
            if self.suelo(p) || terreno::en_superficie(self, p) || z == 0 {
                return p;
            }
            z -= 1;
        }
    }

    /// Aplica el golpe por caída de `desde` a `destino` si corresponde y
    /// devuelve si hubo daño. El agua amortigua: caer en ella no lastima.
    fn dano_de_caida(&mut self, i: usize, desde: Posicion, destino: Posicion) -> bool {
        let altura = desde.z - destino.z;
        if altura <= NIVELES_SIN_DANO || terreno::en_superficie(self, destino) {
            return false;
        }
        let f = &mut self.fichas[i];
        f.golpes = (f.golpes + 1).min(3);
        true
    }

    fn ocupada_por_capaz(&self, q: Posicion) -> bool {
        self.fichas
            .iter()
            .any(|f| f.puede_actuar() && f.posicion == q)
    }

    /// Aterrizaje forzoso de una caída (de trepada o de salto) en `destino`:
    /// libre → aspirante; ocupado por alguien capaz que no se va → un solo
    /// empuje a una vecina libre ya repartida como libre, o derribado ahí.
    #[allow(clippy::too_many_arguments)]
    fn aterrizar(
        &mut self,
        i: usize,
        desde: Posicion,
        destino: Posicion,
        antes: &[Ficha],
        base: &[(usize, Posicion)],
        reservados: &BTreeSet<Posicion>,
        aspirantes: &mut Vec<(usize, Posicion)>,
        caidas: &mut Vec<(usize, Posicion)>,
    ) {
        let ocupante = self
            .fichas
            .iter()
            .position(|f| f.id != self.fichas[i].id && f.puede_actuar() && f.posicion == destino);
        let Some(j) = ocupante else {
            aspirantes.push((i, destino));
            caidas.push((i, destino));
            return;
        };
        // Si el ocupante ya se va por su propio aspirante, no hace falta empujar.
        if base.iter().any(|(k, p)| *k == j && *p != destino) {
            aspirantes.push((i, destino));
            caidas.push((i, destino));
            return;
        }
        // Un solo empuje, sin cadena: a una vecina libre ya no reservada ni
        // destino de otro aspirante, en el orden de la cesión por golpe.
        let hueco = self
            .vecinos_caminables(self.fichas[j].posicion)
            .into_iter()
            .filter(|&q| {
                q != destino
                    && !reservados.contains(&q)
                    && !base.iter().any(|(_, p)| *p == q)
                    && !aspirantes.iter().any(|(_, p)| *p == q)
                    && !self.ocupada_por_capaz(q)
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

    /// Resuelve las trepadas y saltos propuestos este pulso.
    ///
    /// Devuelve `(aspirantes, caidas_forzosas, trepas_logradas, saltos_logrados,
    /// nados_logrados, ventanas_logradas)`:
    /// los aspirantes entran al reparto de `fase_movimiento`; las caídas
    /// forzosas son los aterrizajes tras un fallo (si el reparto los niega, el
    /// que cae queda derribado ahí); las logradas se anuncian solo si el
    /// reparto las permite.
    #[allow(clippy::type_complexity)]
    pub(in super::super) fn resolver_desplazamientos(
        &mut self,
        antes: &[Ficha],
        intentos: &[Intento],
        golpes: &ResultadoGolpes,
        azar: &mut dyn FuenteAzar,
        base: &[(usize, Posicion)],
        reservados: &BTreeSet<Posicion>,
    ) -> Result<
        (
            Vec<(usize, Posicion)>,
            Vec<(usize, Posicion)>,
            Vec<(usize, Posicion, Posicion)>,
            Vec<(usize, Posicion, Posicion)>,
            Vec<(usize, Posicion, Posicion)>,
            Vec<(usize, Posicion, Posicion)>,
        ),
        ErrorEncuentro,
    > {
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
        let mut trepas: Vec<(usize, Posicion, Posicion)> = vec![];
        let mut saltos: Vec<(usize, Posicion, Posicion)> = vec![];
        let mut nados: Vec<(usize, Posicion, Posicion)> = vec![];
        let mut ventanas: Vec<(usize, Posicion, Posicion)> = vec![];
        for &i in &self.prioridad.clone() {
            let desde = self.fichas[i].posicion;
            // Incapacitado (o muerto) colgado de la pared: cae sin tirar.
            // Parado en el piso junto a un muro no está colgado.
            if !self.suelo(desde)
                && terreno::en_pared(self, desde)
                && self.fichas[i].golpes >= 2
                && !self.fichas[i].salio
            {
                let destino = self.suelo_bajo(desde);
                let dano = self.dano_de_caida(i, desde, destino);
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
            match intentos[i] {
                Intento::Saltar(destino_intentado) => {
                    if detenidos.contains(&i)
                        || cedidos.contains(&i)
                        || !self.fichas[i].puede_actuar()
                    {
                        continue;
                    }
                    if self.cargando(self.fichas[i].id)
                        || self.fichas[i].fallos_saltando >= MAX_FALLOS
                    {
                        continue;
                    }
                    let dx = i32::from(destino_intentado.x) - i32::from(desde.x);
                    let dy = i32::from(destino_intentado.y) - i32::from(desde.y);
                    let dist = dx.abs().max(dy.abs());
                    if dist == 0 {
                        continue;
                    }
                    let dificultad =
                        dificultad_salto(dist as i16) + self.fichas[i].penalidad_acrobacia();
                    let dado = sortear(azar, 20)? as i16 + 1;
                    if dado >= dificultad {
                        aspirantes.push((i, destino_intentado));
                        saltos.push((i, desde, destino_intentado));
                        continue;
                    }
                    // Fallo: solo esta tirada hecha y fallada suma al tope.
                    self.fichas[i].fallos_saltando =
                        (self.fichas[i].fallos_saltando + 1).min(u8::MAX);
                    let alcance = (dist - i32::from(dificultad - dado)).max(0);
                    if alcance == 0 {
                        self.sucesos.push(Suceso::Caida {
                            ficha: antes[i].id,
                            desde,
                            hasta: desde,
                            dano: false,
                        });
                        continue;
                    }
                    let sx = dx.signum();
                    let sy = dy.signum();
                    let pos_k = Posicion {
                        x: (i32::from(desde.x) + sx * alcance) as u16,
                        y: (i32::from(desde.y) + sy * alcance) as u16,
                        z: if alcance == dist {
                            destino_intentado.z
                        } else {
                            desde.z
                        },
                    };
                    // Agarre: sin segunda tirada, si la casilla de alcance es
                    // pared utilizable y está libre.
                    if alcance < dist
                        && !self.suelo(pos_k)
                        && terreno::en_pared(self, pos_k)
                        && !self.ocupada_por_capaz(pos_k)
                    {
                        self.fichas[i].posicion = pos_k;
                        self.sucesos.push(Suceso::Agarrado {
                            ficha: antes[i].id,
                            en: pos_k,
                        });
                        continue;
                    }
                    let destino = self.suelo_bajo(pos_k);
                    let dano = self.dano_de_caida(i, pos_k, destino);
                    self.sucesos.push(Suceso::Caida {
                        ficha: antes[i].id,
                        desde: pos_k,
                        hasta: destino,
                        dano,
                    });
                    if self.fichas[i].golpes >= 2 {
                        self.fichas[i].posicion = destino;
                        self.fichas[i].derribado = false;
                        continue;
                    }
                    self.aterrizar(
                        i,
                        pos_k,
                        destino,
                        antes,
                        base,
                        reservados,
                        &mut aspirantes,
                        &mut caidas,
                    );
                }
                Intento::Trepar(destino_intentado) => {
                    if detenidos.contains(&i)
                        || cedidos.contains(&i)
                        || !self.fichas[i].puede_actuar()
                    {
                        continue;
                    }
                    if self.cargando(self.fichas[i].id)
                        || (self.fichas[i].fallos_trepando >= MAX_FALLOS
                            && destino_intentado.z >= desde.z)
                        || !self.fichas[i].trepa_con_su_equipo()
                    {
                        continue;
                    }
                    let dado = sortear(azar, 20)? as i16 + 1;
                    if dado >= DIFICULTAD_TREPAR + self.fichas[i].penalidad_acrobacia() {
                        aspirantes.push((i, destino_intentado));
                        trepas.push((i, desde, destino_intentado));
                        continue;
                    }
                    // Fallo: solo esta tirada hecha y fallada suma al tope.
                    self.fichas[i].fallos_trepando =
                        (self.fichas[i].fallos_trepando + 1).min(u8::MAX);
                    let destino = self.suelo_bajo(desde);
                    let dano = self.dano_de_caida(i, desde, destino);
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
                    self.aterrizar(
                        i,
                        desde,
                        destino,
                        antes,
                        base,
                        reservados,
                        &mut aspirantes,
                        &mut caidas,
                    );
                }
                Intento::Nadar(destino) => {
                    if detenidos.contains(&i)
                        || cedidos.contains(&i)
                        || !self.fichas[i].puede_actuar()
                        || self
                            .botin
                            .as_ref()
                            .is_some_and(|b| b.portador == Some(self.fichas[i].id))
                    {
                        continue;
                    }
                    aspirantes.push((i, destino));
                    nados.push((i, desde, destino));
                }
                // Por la ventana se pasa sin tirada, como un salto que
                // siempre aterriza. Quien carga a alguien no se cuelga: pasa
                // solo con piso de los dos lados (contrato 20, §11.6).
                Intento::Ventana(destino) => {
                    if detenidos.contains(&i)
                        || cedidos.contains(&i)
                        || !self.fichas[i].puede_actuar()
                        || (self.cargando(self.fichas[i].id)
                            && !(self.suelo(desde) && self.suelo(destino)))
                    {
                        continue;
                    }
                    aspirantes.push((i, destino));
                    ventanas.push((i, desde, destino));
                }
                _ => {}
            }
        }
        Ok((aspirantes, caidas, trepas, saltos, nados, ventanas))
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
