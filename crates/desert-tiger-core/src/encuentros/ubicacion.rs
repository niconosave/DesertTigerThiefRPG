//! Ubicar a los rivales.
//!
//! Saber que hay enemigos no es saber dónde están. Cada ficha ubica a un
//! rival después de verlo un pulso entero: lo que ve al cierre de un pulso y
//! seguía viendo al cierre del anterior. Quien los ve venir de lejos ya los
//! ubicó cuando llegan; a quien lo sorprenden (lo encuentran de golpe, o se
//! entera por un grito) le lleva un pulso.
//!
//! - Nadie golpea a un rival que no ubicó (el pulso se le va en ubicarlo), y
//!   nadie se defiende de un atacante que no ubicó: el guardia desprevenido
//!   es el caso extremo.
//! - Moverse sí puede: hacia dónde ir lo decide el bando, que sabe del
//!   rival. (Probado: si el desorientado también perdía el movimiento, la
//!   escolta de un rescate se frenaba cada vez que aparecían sus
//!   perseguidores.)
//!
//! Antes del primer pulso lo que se ve ya está ubicado.
use super::*;

impl Encuentro {
    /// Rivales que la ficha ve ahora.
    fn rivales_a_la_vista(&self, f: &Ficha) -> BTreeSet<IdFicha> {
        self.fichas
            .iter()
            .filter(|r| {
                r.aliado != f.aliado
                    && !r.salio
                    && !r.muerto()
                    && self.participante_observable_por(f, r)
            })
            .map(|r| r.id)
            .collect()
    }
    /// Al cierre del pulso: cada ficha ubica a los rivales que sigue viendo
    /// desde el cierre anterior.
    pub(super) fn actualizar_ubicacion(&mut self) {
        let mut vistas = BTreeMap::new();
        let mut ubicados = BTreeMap::new();
        for f in &self.fichas {
            let ahora = self.rivales_a_la_vista(f);
            let antes = match &self.vistas {
                Some(v) => v.get(&f.id).cloned().unwrap_or_default(),
                None => ahora.clone(),
            };
            ubicados.insert(f.id, ahora.intersection(&antes).copied().collect());
            vistas.insert(f.id, ahora);
        }
        self.vistas = Some(vistas);
        self.ubicados = ubicados;
    }
    /// Si `ficha` ubicó a `rival`.
    pub fn ubicado(&self, ficha: IdFicha, rival: IdFicha) -> bool {
        match &self.vistas {
            None => self
                .ficha(ficha)
                .zip(self.ficha(rival))
                .is_some_and(|(f, r)| self.participante_observable_por(f, r)),
            Some(_) => self
                .ubicados
                .get(&ficha)
                .is_some_and(|u| u.contains(&rival)),
        }
    }
    /// Si la ficha ve rivales y todavía no ubicó a ninguno: los busca.
    pub(super) fn desorientado(&self, f: &Ficha) -> bool {
        let Some(vistas) = &self.vistas else {
            return false;
        };
        f.puede_actuar()
            && vistas.get(&f.id).is_some_and(|v| !v.is_empty())
            && self.ubicados.get(&f.id).is_none_or(BTreeSet::is_empty)
    }
}
