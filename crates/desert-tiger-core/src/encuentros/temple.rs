//! Temple: chequeos de moral, cadena de dudas y quiebre de un bando.
//!
//! No hay chequeos hasta que ocurre un hecho grave. Un fallo es una duda y
//! obliga a chequear a sus compañeros; si todo el bando duda, se quiebra. La
//! duda existe solo dentro de la cadena de ese hecho: si el bando no se quiebra,
//! se sobrepone y no queda nada. Lo que se acumula es el desgaste (hechos
//! graves y heridas), que vuelve más peligroso cada chequeo siguiente.
use super::*;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct EstadoTemple {
    pub hechos_graves: u8,
    pub quebrado: bool,
}

pub(super) const UMBRAL_BASE: i16 = 17;

/// Hecho que obliga a chequear, con quiénes chequean primero.
#[derive(Clone, Debug, Eq, PartialEq)]
struct HechoGrave {
    aliado: bool,
    primeros: Vec<IdFicha>,
    /// Suma al acumulado del bando. Las heridas obligan a chequear sin sumar.
    acumula: bool,
    descripcion: String,
}

impl Encuentro {
    pub fn activar_perfil_tactico(&mut self) {
        self.perfil = PerfilCombate::Tactico;
        self.temple = BTreeMap::from([
            (true, EstadoTemple::default()),
            (false, EstadoTemple::default()),
        ]);
    }
    pub fn temple(&self, aliado: bool) -> EstadoTemple {
        self.temple.get(&aliado).copied().unwrap_or_default()
    }
    /// Líder de un bando: el actor jugador para el grupo; para los
    /// defensores, quien los manda, si lo hay. Sin líder, nada lo protege ni
    /// se va por él.
    pub fn lider(&self, aliado: bool) -> Option<IdFicha> {
        if aliado {
            self.fichas
                .iter()
                .find(|f| f.aliado && !f.cautivo)
                .map(|f| f.id)
        } else {
            self.lider_defensores
        }
    }
    fn capaces(&self, aliado: bool) -> impl Iterator<Item = &Ficha> {
        self.fichas
            .iter()
            .filter(move |f| f.aliado == aliado && f.puede_actuar())
    }
    /// Umbral de temple de una ficha; el chequeo se supera con `d20 ≤ umbral`.
    pub(super) fn umbral_temple(&self, f: &Ficha) -> i16 {
        let mut umbral = UMBRAL_BASE;
        if f.golpes >= 1 {
            umbral -= 2;
        }
        umbral -= i16::from(self.temple(f.aliado).hechos_graves.min(6));
        let propios = self.capaces(f.aliado).count();
        let rivales = self
            .capaces(!f.aliado)
            .filter(|r| self.participante_observable_por(f, r))
            .count();
        if rivales > propios {
            umbral -= 2;
        }
        if let Some(lider) = self.lider(f.aliado).and_then(|id| self.ficha(id)) {
            if lider.golpes >= 2 {
                umbral -= 4;
            } else if lider.id != f.id
                && lider.puede_actuar()
                && distancia(lider.posicion, f.posicion) <= 2
            {
                umbral += 2;
            }
        }
        if f.orgulloso {
            umbral += 1;
        }
        umbral.clamp(2, 19)
    }
    fn chequear(
        &mut self,
        f: &Ficha,
        hecho: &str,
        azar: &mut dyn FuenteAzar,
    ) -> Result<bool, ErrorEncuentro> {
        let dado = (sortear(azar, 20)? + 1) as i16;
        let umbral = self.umbral_temple(f);
        self.traza.push(Traza::Temple {
            ficha: f.id,
            hecho: hecho.to_owned(),
            umbral,
            dado,
            supera: dado <= umbral,
        });
        Ok(dado <= umbral)
    }
    fn indice(&self, id: IdFicha) -> Option<usize> {
        self.fichas.iter().position(|f| f.id == id)
    }
    /// Hechos graves del pulso, en orden de prioridad física.
    fn hechos_graves(&self, antes: &[Ficha]) -> Vec<HechoGrave> {
        let mut caidas = vec![];
        let mut lideres = vec![];
        for (a, f) in antes.iter().zip(&self.fichas) {
            if a.golpes >= 2 || f.golpes < 2 || f.cautivo {
                continue;
            }
            if self.lider(f.aliado) == Some(f.id) {
                let mut todos: Vec<_> = self
                    .prioridad
                    .iter()
                    .map(|&i| &self.fichas[i])
                    .filter(|o| o.aliado == f.aliado && o.puede_actuar())
                    .map(|o| o.id)
                    .collect();
                todos.dedup();
                lideres.push(HechoGrave {
                    aliado: f.aliado,
                    primeros: todos,
                    acumula: true,
                    descripcion: format!("cae el líder #{}", f.id.0),
                });
            } else if let Some(testigo) = self
                .capaces(f.aliado)
                .filter(|o| self.participante_observable_por(o, f))
                .min_by_key(|o| (distancia(o.posicion, f.posicion), o.id))
            {
                caidas.push(HechoGrave {
                    aliado: f.aliado,
                    primeros: vec![testigo.id],
                    acumula: true,
                    descripcion: format!("cae #{}", f.id.0),
                });
            }
        }
        let mut desenlaces = vec![];
        let mut heridas = vec![];
        for s in &self.sucesos {
            match s {
                Suceso::DesenlaceComportamiento {
                    aliado, desenlace, ..
                } if desenlace_malo(*desenlace) => {
                    if let Some(f) = self.mas_expuesto(*aliado) {
                        desenlaces.push(HechoGrave {
                            aliado: *aliado,
                            primeros: vec![f],
                            acumula: true,
                            descripcion: format!("desenlace {desenlace:?}"),
                        });
                    }
                }
                Suceso::Herida { blanco, .. } => {
                    if let Some(f) = self.ficha(*blanco).filter(|f| f.puede_actuar()) {
                        heridas.push(HechoGrave {
                            aliado: f.aliado,
                            primeros: vec![f.id],
                            acumula: false,
                            descripcion: format!("herida de #{}", f.id.0),
                        });
                    }
                }
                _ => {}
            }
        }
        caidas
            .into_iter()
            .chain(lideres)
            .chain(desenlaces)
            .chain(heridas)
            .collect()
    }
    /// Participante capaz del bando con más rivales en contacto.
    fn mas_expuesto(&self, aliado: bool) -> Option<IdFicha> {
        self.capaces(aliado)
            .max_by_key(|f| {
                let rivales = self
                    .capaces(!aliado)
                    .filter(|r| self.contacto(f.posicion, r.posicion))
                    .count();
                (rivales, f.golpes, std::cmp::Reverse(f.id))
            })
            .map(|f| f.id)
    }
    /// Recorre los hechos graves del pulso: cada uno es una cadena de
    /// chequeos que puede quebrar al bando.
    pub(super) fn procesar_temple(
        &mut self,
        antes: &[Ficha],
        azar: &mut dyn FuenteAzar,
    ) -> Result<(), ErrorEncuentro> {
        for hecho in self.hechos_graves(antes) {
            let estado = self.temple.entry(hecho.aliado).or_default();
            if estado.quebrado {
                continue;
            }
            if hecho.acumula {
                estado.hechos_graves = estado.hechos_graves.saturating_add(1);
            }
            let mut chequeados = BTreeSet::new();
            let mut dudan = BTreeSet::new();
            let mut cola: std::collections::VecDeque<IdFicha> = hecho.primeros.clone().into();
            while let Some(id) = cola.pop_front() {
                if !chequeados.insert(id) {
                    continue;
                }
                let Some(f) = self.indice(id).map(|i| self.fichas[i].clone()) else {
                    continue;
                };
                if !f.puede_actuar() || self.chequear(&f, &hecho.descripcion, azar)? {
                    continue;
                }
                dudan.insert(id);
                self.sucesos.push(Suceso::Duda { ficha: id });
                let companeros: Vec<_> = self
                    .prioridad
                    .iter()
                    .map(|&i| &self.fichas[i])
                    .filter(|o| {
                        o.aliado == f.aliado
                            && o.puede_actuar()
                            && !chequeados.contains(&o.id)
                            && self.participante_observable_por(o, &f)
                    })
                    .map(|o| o.id)
                    .collect();
                cola.extend(companeros);
            }
            let todos_dudan = {
                let mut capaces = self.capaces(hecho.aliado).peekable();
                capaces.peek().is_some() && capaces.all(|f| dudan.contains(&f.id))
            };
            if todos_dudan {
                self.quebrar(hecho.aliado);
            }
        }
        Ok(())
    }
    fn quebrar(&mut self, aliado: bool) {
        let estado = self.temple.entry(aliado).or_default();
        if estado.quebrado {
            return;
        }
        estado.quebrado = true;
        self.sucesos.push(Suceso::Quiebre { aliado });
        if aliado {
            self.reconsiderar(true);
        }
    }
}

pub(super) fn desenlace_malo(d: DesenlaceComportamiento) -> bool {
    matches!(
        d,
        DesenlaceComportamiento::LineaRota
            | DesenlaceComportamiento::Rodeados
            | DesenlaceComportamiento::SeEstrellan
            | DesenlaceComportamiento::QuedaSolo(_)
            | DesenlaceComportamiento::LleganTarde
            | DesenlaceComportamiento::CaeOtro(_)
            | DesenlaceComportamiento::Expuestos
    )
}
