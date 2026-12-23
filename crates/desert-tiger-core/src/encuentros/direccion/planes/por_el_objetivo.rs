//! Por el objetivo (diseño de la carga, 7.4): va uno solo, el que tiene el
//! camino con menos ataques de oportunidad, y los demás se pegan a los
//! enemigos sueltos para que no puedan perseguirlo. Sus cambios y su
//! oportunidad son los de los planes abiertos.
use super::super::combate::{Decision, Efecto};
use super::super::*;

/// Lo que pesa un ataque de oportunidad frente a un paso de camino: entre
/// dos caminos, primero el de menos ataques y después el más corto.
const ATAQUE: u32 = 1000;
/// Ataques de oportunidad que puede arriesgar quien va, en todo el camino.
pub(in crate::encuentros) const ATAQUES_MAXIMOS: u8 = 1;

impl Encuentro {
    pub(super) fn decidir_por_el_objetivo(
        &self,
        plan: &PlanLocal,
        disponibles: &[IdFicha],
        reservados: &mut BTreeSet<IdFicha>,
    ) -> Decision {
        // Sin saber dónde está, o ya en mano, como hasta ahora: buscan, o
        // el plan pasa a salir.
        if !self.objetivo_conocido() || self.protegido().is_some() {
            return self.decidir_generico(plan, disponibles, reservados);
        }
        let mut generico = self.decidir_generico(plan, disponibles, reservados);
        let ida = self.ida(plan, disponibles);
        let rivales: Vec<&Ficha> = self.rivales_observados(true);
        // Enemigos sueltos: sin nadie de los nuestros al lado. Primero, el más
        // cercano al que va.
        let cerca_del_que_va = |r: &Ficha| {
            ida.elegido
                .and_then(|e| self.ficha(e))
                .map_or(0, |e| distancia(e.posicion, r.posicion))
        };
        let mut sueltos: Vec<&Ficha> = rivales
            .iter()
            .copied()
            .filter(|r| Some(r.id) != self.objetivo && self.propios_en_contacto_de(r, true) == 0)
            .collect();
        sueltos.sort_by_key(|r| (cerca_del_que_va(r), r.id));
        let mut libres: Vec<IdFicha> = disponibles
            .iter()
            .copied()
            .filter(|id| Some(*id) != ida.elegido && !self.trabado(*id))
            .filter(|id| self.ficha(*id).is_some_and(|f| f.puede_actuar()))
            .collect();
        let mut papeles = BTreeMap::new();
        for r in sueltos {
            let Some((k, _)) = libres
                .iter()
                .enumerate()
                .filter_map(|(k, id)| Some((k, distancia(self.ficha(*id)?.posicion, r.posicion))))
                .min_by_key(|(k, d)| (*d, *k))
            else {
                break;
            };
            papeles.insert(libres.remove(k), Papel::Retener { blanco: r.id });
        }
        for &id in disponibles {
            let papel = if Some(id) == ida.elegido {
                Papel::AlObjetivo
            } else if let Some(p) = papeles.get(&id) {
                *p
            } else if !rivales.is_empty() {
                // Pegado, golpea; libre y sin nadie suelto, se suma a la pelea.
                Papel::Pelea
            } else {
                // Sin enemigos a la vista, acompañan al que va.
                continue;
            };
            generico.papeles.insert(id, papel);
        }
        generico.efectos.push(Efecto::Ida(plan.id, ida));
        generico
    }

    /// Quién va: el elegido sigue mientras pueda; si no, el de menos ataques
    /// de oportunidad en el camino (uno como mucho) y, a igualdad, el de
    /// camino más corto. El que detuvieron no vuelve a ir mientras tenga a
    /// alguien pegado.
    fn ida(&self, plan: &PlanLocal, disponibles: &[IdFicha]) -> Ida {
        let puede = |id: IdFicha| {
            self.indice_de(id)
                .filter(|&i| {
                    let f = &self.fichas[i];
                    f.pelea() && !f.cautivo && !self.cargando(id)
                })
                .and_then(|i| self.camino_al_objetivo(i))
                .filter(|c| c.0 <= ATAQUES_MAXIMOS)
        };
        let mut ida = plan.ida;
        if let Some(e) = ida.elegido {
            // Lo detuvieron: no avanzó y tiene a alguien pegado.
            let detenido = self.trabado(e)
                && self
                    .ficha(e)
                    .is_some_and(|f| self.direccion.previas.get(&e) == Some(&f.posicion));
            if detenido {
                ida.detenido = Some(e);
            }
            if detenido || !disponibles.contains(&e) || puede(e).is_none() {
                ida.elegido = None;
            }
        }
        if ida.detenido.is_some_and(|d| !self.trabado(d)) {
            ida.detenido = None;
        }
        if ida.elegido.is_none() {
            ida.elegido = disponibles
                .iter()
                .copied()
                .filter(|id| Some(*id) != ida.detenido)
                .filter_map(|id| puede(id).map(|(a, costo, _)| ((a, costo, id), id)))
                .min()
                .map(|(_, id)| id);
        }
        ida
    }

    /// Dónde está lo que vinieron a buscar.
    pub(in crate::encuentros) fn lugar_del_objetivo(&self) -> Option<Posicion> {
        match (&self.botin, self.indice_objetivo()) {
            (Some(b), _) => Some(b.posicion),
            (None, Some(j)) => Some(self.fichas[j].posicion),
            (None, None) => None,
        }
    }

    /// El camino de `i` hasta lo que vinieron a buscar: los ataques de
    /// oportunidad que arriesga, el costo y el primer paso. Cuenta un ataque
    /// por cada enemigo que pelea pegado a cada casilla que deja, también la
    /// de partida; llegar al lado de uno no cuesta. Con los enemigos donde
    /// están ahora.
    pub(in crate::encuentros) fn camino_al_objetivo(
        &self,
        i: usize,
    ) -> Option<(u8, u32, Posicion)> {
        let f = &self.fichas[i];
        let lugar = self.lugar_del_objetivo()?;
        if self.contacto(f.posicion, lugar) {
            return Some((0, 0, f.posicion));
        }
        let atacantes: Vec<Posicion> = self
            .fichas
            .iter()
            .filter(|e| e.aliado != f.aliado && e.pelea() && self.peleando(e))
            .map(|e| e.posicion)
            .collect();
        let ataques =
            |p: Posicion| atacantes.iter().filter(|e| self.contacto(p, **e)).count() as u32;
        let meta = |q: Posicion| self.contacto(q, lugar);
        let (costo, _, primero) = self.ruta_hacia_con(
            i,
            |q| Some(if meta(q) { 0 } else { ATAQUE * ataques(q) }),
            meta,
        )?;
        let total = ataques(f.posicion) + costo / ATAQUE;
        Some((u8::try_from(total).unwrap_or(u8::MAX), costo, primero))
    }

    /// Cuántos del bando `aliado` están pegados a `r`.
    fn propios_en_contacto_de(&self, r: &Ficha, aliado: bool) -> usize {
        self.fichas
            .iter()
            .filter(|o| o.aliado == aliado && o.pelea() && self.contacto(o.posicion, r.posicion))
            .count()
    }
}
