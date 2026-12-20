//! Formación: pasos simples para que un bando reciba al rival.
//!
//! 1. **De dónde viene el enemigo.** El rumbo, en ocho direcciones, desde el
//!    ancla hacia el centro de los rivales a la vista.
//! 2. **La formación.** Una línea perpendicular a ese rumbo, centrada en el
//!    ancla, con lugar para tantos como rivales haya más uno. Quien no entra
//!    forma otra fila detrás. Las paredes cortan la línea. Si alguno no puede
//!    llegar a su casilla sin pasar por encima de otro, no hay formación.
//! 3. **Dónde.** En el lugar del grupo o contra un paso angosto. El paso
//!    sirve si se llega antes que el rival; se elige el lugar donde pelean
//!    más de los nuestros por cada rival que puede pelear.
//!
//! El jefe ocupa la casilla más segura de la formación: la que tiene menos
//! lugares de ataque alrededor. Los demás van a la casilla que alcanzan
//! antes, de modo que el último llegue lo antes posible.
use super::*;

/// Cuánto puede retroceder la línea, en casillas, para formarse a tiempo.
const RETROCESO_MAXIMO: i32 = 2;

/// Una formación concreta: dónde va cada uno y cómo sería el choque.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::encuentros) struct Formacion {
    pub frente: Frente,
    /// Paso angosto contra el que se forma, si lo hay.
    pub paso: Option<IdPaso>,
    pub casillas: BTreeMap<IdFicha, Posicion>,
    /// Los nuestros que tocan algún lugar de ataque del primer choque.
    pub propios_en_choque: u32,
    /// Los rivales que caben en esos lugares.
    pub rivales_en_choque: u32,
    /// Lugares de ataque del más expuesto de la línea: cuántos pueden
    /// rodearlo. Contra una pared o en una puerta, menos.
    pub flanco: u32,
    /// Pulsos que sobran para formarse antes de que el rival llegue al
    /// contacto. Negativo si no se llega a tiempo.
    pub margen: i32,
    /// Pulsos que tarda el último en llegar a su casilla.
    pub llegada: u8,
}

impl Formacion {
    /// Los nuestros que pelean por cada rival que pelea, en centésimos.
    pub fn proporcion(&self) -> u32 {
        100 * self.propios_en_choque / self.rivales_en_choque.max(1)
    }
}

/// Rumbo en ocho direcciones del vector `(vx, vy)`.
fn rumbo(vx: f32, vy: f32) -> Option<(i32, i32)> {
    let signo = |v: f32| if v > 0.0 { 1 } else { -1 };
    let dx = if 2.0 * vx.abs() >= vy.abs() && vx != 0.0 {
        signo(vx)
    } else {
        0
    };
    let dy = if 2.0 * vy.abs() >= vx.abs() && vy != 0.0 {
        signo(vy)
    } else {
        0
    };
    (dx, dy).ne(&(0, 0)).then_some((dx, dy))
}

/// El rumbo que conserva una línea formada: solo gira si el nuevo forma un
/// ángulo recto o más con el que tenía.
fn mantener_rumbo(viejo: (i32, i32), nuevo: (i32, i32)) -> (i32, i32) {
    if viejo.0 * nuevo.0 + viejo.1 * nuevo.1 > 0 {
        viejo
    } else {
        nuevo
    }
}

impl Evaluador {
    /// Paso 1: rumbo desde `desde` hacia el centro de los rivales a la vista.
    pub(in crate::encuentros) fn rumbo_rival(&self, desde: Posicion) -> Option<(i32, i32)> {
        let n = self.fuentes.len() as f32;
        if n == 0.0 {
            return None;
        }
        let (sx, sy) = self.fuentes.iter().fold((0.0, 0.0), |(sx, sy), (_, s)| {
            let p = self.base.posiciones[*s];
            (sx + f32::from(p.x), sy + f32::from(p.y))
        });
        rumbo(sx / n - f32::from(desde.x), sy / n - f32::from(desde.y))
    }

    /// Casilla transitable a `k` pasos de `p` en la dirección `d`.
    fn desplazar(&self, p: Posicion, (dx, dy): (i32, i32), k: i32) -> Option<usize> {
        let x = u16::try_from(i32::from(p.x) + dx * k).ok()?;
        let y = u16::try_from(i32::from(p.y) + dy * k).ok()?;
        self.base.indice.get(&Posicion { x, y, z: p.z }).copied()
    }

    /// Casillas donde no se puede formar: rivales y caídos de los nuestros.
    fn ocupadas(&self) -> BTreeSet<usize> {
        let caidos = self
            .miembros
            .iter()
            .filter(|(_, _, movil)| !movil)
            .filter_map(|(id, _, _)| self.origen(*id));
        self.fuentes.iter().map(|(_, s)| *s).chain(caidos).collect()
    }

    /// Paso 2: las casillas de la formación, primero la primera fila del
    /// centro hacia las puntas, después las filas de atrás. Cada casilla
    /// lleva su número de fila. `None` si no entran todos.
    fn filas(
        &self,
        ancla: Posicion,
        rumbo: (i32, i32),
        n: usize,
        ancho: usize,
    ) -> Option<Vec<(usize, u8)>> {
        let ocupadas = self.ocupadas();
        let lado = (-rumbo.1, rumbo.0);
        let mut casillas: Vec<(usize, u8)> = vec![];
        for fila in 0..n {
            if casillas.len() >= n {
                break;
            }
            let base = self
                .desplazar(ancla, rumbo, -(fila as i32))
                .filter(|c| !ocupadas.contains(c))?;
            let quiere = ancho.min(n - casillas.len());
            let mut linea = vec![base];
            let mut abierto = [true, true];
            let mut k = 1;
            while linea.len() < quiere && abierto.iter().any(|a| *a) {
                for (i, signo) in [1, -1].into_iter().enumerate() {
                    if linea.len() >= quiere || !abierto[i] {
                        continue;
                    }
                    match self.desplazar(self.base.posiciones[base], lado, signo * k) {
                        Some(c) if !ocupadas.contains(&c) => linea.push(c),
                        _ => abierto[i] = false,
                    }
                }
                k += 1;
            }
            casillas.extend(linea.into_iter().map(|c| (c, fila as u8)));
        }
        (casillas.len() >= n).then_some(casillas)
    }

    /// Lugares de ataque del primer choque frente a las casillas dadas: los
    /// que el rival alcanza dentro de la ventana del choque, con nuestra zona
    /// de control frenándolo. Devuelve cuándo llega al contacto y los lugares.
    fn lugares_de_ataque(&self, casillas: &[usize], actores: &[IdFicha]) -> (u8, Vec<usize>) {
        let disposicion: Vec<(IdFicha, Posicion)> = actores
            .iter()
            .zip(casillas)
            .map(|(id, c)| (*id, self.base.posiciones[*c]))
            .collect();
        let llegadas = self.llegadas_rivales(&disposicion, HORIZONTE_EXPOSICION);
        let propias: BTreeSet<usize> = casillas.iter().copied().collect();
        let candidatos: BTreeSet<usize> = casillas
            .iter()
            .flat_map(|c| self.base.contactos[*c].iter().copied())
            .filter(|c| !propias.contains(c))
            .collect();
        let tiempo = |c: usize| llegadas.iter().map(|t| t[c]).min().unwrap_or(SIN_LLEGADA);
        let primero = candidatos
            .iter()
            .map(|c| tiempo(*c))
            .min()
            .unwrap_or(SIN_LLEGADA);
        if primero == SIN_LLEGADA {
            return (SIN_LLEGADA, vec![]);
        }
        let lugares = candidatos
            .into_iter()
            .filter(|c| tiempo(*c) <= primero.saturating_add(VENTANA_SIMULTANEA))
            .collect();
        (primero, lugares)
    }

    /// Pulsos que tarda `ficha` en llegar a cada casilla sin atravesar a los
    /// demás `actores`: la casilla de uno se puede ocupar cuando se corra,
    /// pero no se pasa por encima. Tampoco se cruzan enemigos ni se pasa
    /// pegado a ellos (PLAN-2026-091): a una casilla en contacto con un rival
    /// se puede llegar, pero no seguir de largo. La de partida no frena.
    fn llegadas_entre(&self, ficha: IdFicha, actores: &[IdFicha]) -> BTreeMap<Posicion, u8> {
        let rivales: BTreeSet<usize> = self.fuentes.iter().map(|(_, s)| *s).collect();
        let Some(origen) = self.origen(ficha) else {
            return BTreeMap::new();
        };
        let mut freno: BTreeSet<usize> = actores
            .iter()
            .filter(|id| **id != ficha)
            .filter_map(|id| self.origen(*id))
            .collect();
        freno.extend(
            rivales
                .iter()
                .flat_map(|r| self.base.contactos[*r].iter().copied())
                .filter(|c| *c != origen),
        );
        self.inundar(origen, &rivales, &freno, SIN_LLEGADA - 1)
            .into_iter()
            .enumerate()
            .filter(|(_, t)| *t != SIN_LLEGADA)
            .map(|(c, t)| (self.base.posiciones[c], t))
            .collect()
    }

    /// Reparte las casillas: el jefe a la más segura; los demás, de modo que
    /// el último en llegar tarde lo menos posible.
    fn asignar(
        &self,
        actores: &[IdFicha],
        lider: Option<IdFicha>,
        casillas: &[(usize, u8)],
        exposicion: &[usize],
    ) -> (BTreeMap<IdFicha, Posicion>, u8) {
        let llegadas: BTreeMap<IdFicha, BTreeMap<Posicion, u8>> = actores
            .iter()
            .map(|id| (*id, self.llegadas_entre(*id, actores)))
            .collect();
        let tiempo = |id: IdFicha, k: usize| {
            llegadas[&id]
                .get(&self.base.posiciones[casillas[k].0])
                .copied()
                .unwrap_or(SIN_LLEGADA)
        };
        let mut libres: BTreeSet<usize> = (0..casillas.len()).collect();
        let mut reparto: Vec<(IdFicha, usize)> = vec![];
        if let Some(jefe) = lider.filter(|l| actores.contains(l)) {
            let segura = (0..casillas.len())
                .min_by_key(|k| (exposicion[*k], Reverse(casillas[*k].1), *k))
                .unwrap_or(0);
            libres.remove(&segura);
            reparto.push((jefe, segura));
        }
        let mut pares: Vec<(u8, usize, IdFicha)> = actores
            .iter()
            .filter(|id| Some(**id) != lider)
            .flat_map(|id| libres.iter().map(move |k| (*id, *k)))
            .map(|(id, k)| (tiempo(id, k), k, id))
            .collect();
        pares.sort();
        for (_, k, id) in pares {
            if libres.contains(&k) && reparto.iter().all(|(r, _)| *r != id) {
                libres.remove(&k);
                reparto.push((id, k));
            }
        }
        // Intercambios entre dos que acortan la llegada del más tardío.
        let jefe_fijo = usize::from(lider.is_some_and(|l| actores.contains(&l)));
        let mut cambio = true;
        while cambio {
            cambio = false;
            for i in jefe_fijo..reparto.len() {
                for j in i + 1..reparto.len() {
                    let ((a, ka), (b, kb)) = (reparto[i], reparto[j]);
                    let antes = (
                        tiempo(a, ka).max(tiempo(b, kb)),
                        u16::from(tiempo(a, ka)) + u16::from(tiempo(b, kb)),
                    );
                    let despues = (
                        tiempo(a, kb).max(tiempo(b, ka)),
                        u16::from(tiempo(a, kb)) + u16::from(tiempo(b, ka)),
                    );
                    if despues < antes {
                        reparto[i].1 = kb;
                        reparto[j].1 = ka;
                        cambio = true;
                    }
                }
            }
        }
        let llegada = reparto
            .iter()
            .map(|(id, k)| tiempo(*id, *k))
            .max()
            .unwrap_or(0);
        let casillas = reparto
            .into_iter()
            .map(|(id, k)| (id, self.base.posiciones[casillas[k].0]))
            .collect();
        (casillas, llegada)
    }

    /// Paso 1 sobre una línea ya formada: vuelve a mirar de dónde viene el
    /// rival desde el ancla y gira solo si viene de otro lado.
    pub(in crate::encuentros) fn encarar(&self, frente: Frente) -> Frente {
        let rumbo = self
            .rumbo_rival(frente.ancla)
            .map_or(frente.rumbo, |nuevo| mantener_rumbo(frente.rumbo, nuevo));
        Frente { rumbo, ..frente }
    }

    /// Paso 2 sobre un frente dado: la línea y cómo sería el choque.
    pub(in crate::encuentros) fn formar(
        &self,
        actores: &[IdFicha],
        lider: Option<IdFicha>,
        frente: Frente,
        paso: Option<IdPaso>,
    ) -> Option<Formacion> {
        let Frente { ancla, rumbo } = frente;
        let ancho = self.fuentes.len() + 1;
        let casillas = self.filas(ancla, rumbo, actores.len(), ancho)?;
        let solo: Vec<usize> = casillas.iter().map(|(c, _)| *c).collect();
        let (contacto, lugares) = self.lugares_de_ataque(&solo, actores);
        let exposicion: Vec<usize> = solo
            .iter()
            .map(|c| {
                lugares
                    .iter()
                    .filter(|l| self.base.contactos[*c].contains(l))
                    .count()
            })
            .collect();
        let (casillas, llegada) = self.asignar(actores, lider, &casillas, &exposicion);
        // Si alguno no puede llegar a su casilla sin pasar por encima de otro
        // (una línea cortada por un hueco de una casilla, con uno parado en
        // el hueco), no es una formación.
        if llegada == SIN_LLEGADA {
            return None;
        }
        Some(Formacion {
            frente,
            paso,
            casillas,
            propios_en_choque: exposicion.iter().filter(|e| **e > 0).count() as u32,
            rivales_en_choque: lugares.len().min(self.fuentes.len()) as u32,
            flanco: exposicion.iter().copied().max().unwrap_or(0) as u32,
            margen: i32::from(contacto) - i32::from(llegada),
            llegada,
        })
    }

    /// Casilla transitable más cercana al centro de los actores.
    fn centro(&self, actores: &[IdFicha]) -> Option<Posicion> {
        let ps: Vec<Posicion> = actores
            .iter()
            .filter_map(|id| self.actuales.get(id).copied())
            .collect();
        let n = ps.len() as f32;
        let (cx, cy) = ps.iter().fold((0.0, 0.0), |(x, y), p| {
            (x + f32::from(p.x), y + f32::from(p.y))
        });
        let (cx, cy) = (cx / n, cy / n);
        let z = ps.first()?.z;
        let ocupadas = self.ocupadas();
        self.base
            .posiciones
            .iter()
            .enumerate()
            .filter(|(c, p)| p.z == z && !ocupadas.contains(c))
            .min_by(|(_, a), (_, b)| {
                let d =
                    |p: &Posicion| (f32::from(p.x) - cx).powi(2) + (f32::from(p.y) - cy).powi(2);
                d(a).total_cmp(&d(b))
            })
            .map(|(_, p)| *p)
    }

    /// Formación en el lugar del grupo, de cara al rival. Si no llega a
    /// formarse antes del contacto, retrocede hasta `RETROCESO_MAXIMO`
    /// casillas; si ni así, la que deja más margen.
    pub(in crate::encuentros) fn formacion_en_el_lugar(
        &self,
        actores: &[IdFicha],
        lider: Option<IdFicha>,
    ) -> Option<Formacion> {
        let centro = self.centro(actores)?;
        let rumbo = self.rumbo_rival(centro)?;
        (0..=RETROCESO_MAXIMO)
            .filter_map(|atras| {
                let ancla = self.base.posiciones[self.desplazar(centro, rumbo, -atras)?];
                self.formar(actores, lider, Frente { ancla, rumbo }, None)
            })
            .reduce(|mejor, f| {
                if mejor.margen < 0 && f.margen > mejor.margen {
                    f
                } else {
                    mejor
                }
            })
    }

    /// Paso 3: dónde formar para recibir al rival. En el lugar del grupo o
    /// contra un paso angosto al que se llega antes que el rival. Gana la de
    /// mejor proporción; a igualdad, la que menos se deja rodear (el flanco
    /// más expuesto) y después la que se forma antes.
    pub(in crate::encuentros) fn formacion(
        &self,
        actores: &[IdFicha],
        lider: Option<IdFicha>,
        pasos: &[PasoTactico],
    ) -> Option<Formacion> {
        let en_el_lugar = self.formacion_en_el_lugar(actores, lider)?;
        let contra_pasos = pasos.iter().filter_map(|paso| {
            let medio = paso.casillas[paso.casillas.len() / 2];
            let rumbo = self.rumbo_rival(medio)?;
            let ancla = self.base.posiciones[self.desplazar(medio, rumbo, -1)?];
            self.formar(actores, lider, Frente { ancla, rumbo }, Some(paso.id))
                .filter(|f| f.margen >= 0 && f.llegada <= ALCANCE_DISPOSICION)
        });
        std::iter::once(en_el_lugar)
            .chain(contra_pasos)
            .min_by_key(|f| {
                (
                    Reverse(f.proporcion()),
                    f.flanco,
                    f.llegada,
                    f.paso.is_some(),
                )
            })
    }

    /// Frente una casilla más adelante por el camino hacia el rival: el
    /// ancla da el paso que más acerca al rival, de preferencia derecho.
    /// Por un vado o una puerta, la línea se corta y pasa en columna.
    pub(in crate::encuentros) fn adelantar(&self, frente: Frente) -> Option<Frente> {
        let llegadas = self.llegadas_rivales(&[], SIN_LLEGADA - 1);
        let tiempo = |c: usize| llegadas.iter().map(|t| t[c]).min().unwrap_or(SIN_LLEGADA);
        let a = *self.base.indice.get(&frente.ancla)?;
        let ocupadas = self.ocupadas();
        let derecho = self.desplazar(frente.ancla, frente.rumbo, 1);
        let siguiente = self.base.pasos[a]
            .iter()
            .map(|&(c, _)| c)
            .filter(|c| !ocupadas.contains(c) && tiempo(*c) < tiempo(a))
            .min_by_key(|c| (tiempo(*c), Some(*c) != derecho, *c))?;
        Some(Frente {
            ancla: self.base.posiciones[siguiente],
            ..frente
        })
    }

    /// Pasos desde `p` hasta el rival más cercano, por donde se camina.
    pub(in crate::encuentros) fn camino_al_rival(&self, p: Posicion) -> Option<u8> {
        let c = *self.base.indice.get(&p)?;
        self.llegadas_rivales(&[], SIN_LLEGADA - 1)
            .iter()
            .map(|t| t[c])
            .min()
            .filter(|t| *t != SIN_LLEGADA)
    }

    /// Pulsos que tarda el primero de `actores` en llegar a alguna casilla
    /// de ataque.
    pub(in crate::encuentros) fn llegada_al_contacto(&self, actores: &[IdFicha]) -> Option<u8> {
        let ataque: Vec<Posicion> = self
            .casillas_de_ataque()
            .into_iter()
            .map(|(q, _)| q)
            .collect();
        actores
            .iter()
            .filter_map(|id| {
                let llegadas = self.llegadas_de(*id);
                ataque.iter().filter_map(|q| llegadas.get(q).copied()).min()
            })
            .min()
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn rumbo_en_ocho_direcciones() {
        assert_eq!(rumbo(5.0, 0.5), Some((1, 0)));
        assert_eq!(rumbo(3.0, -3.0), Some((1, -1)));
        assert_eq!(rumbo(-0.5, 4.0), Some((0, 1)));
        assert_eq!(rumbo(0.0, 0.0), None);
    }

    #[test]
    fn la_linea_gira_solo_si_el_rival_viene_de_otro_lado() {
        // Un octante al costado: se queda como estaba.
        assert_eq!(mantener_rumbo((1, 0), (1, 1)), (1, 0));
        assert_eq!(mantener_rumbo((1, 1), (0, 1)), (1, 1));
        // Ángulo recto o más: gira.
        assert_eq!(mantener_rumbo((1, 0), (0, 1)), (0, 1));
        assert_eq!(mantener_rumbo((1, 0), (-1, 1)), (-1, 1));
    }
}
