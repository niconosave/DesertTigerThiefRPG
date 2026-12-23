//! El arrime (diseño de la carga, 4.10 punto 2 y 4.12): antes de lanzarse,
//! el grupo forma su línea alrededor de un líder, al borde de la carrera y no
//! más cerca. Una sola cuenta, escondida o a la vista.
use super::super::postura::{Evaluador, rumbo};
use super::*;
use crate::encuentros::vigilancia::COSTO_VISTO;

impl Encuentro {
    /// El arrime de `miembros` contra el primero de `blancos` que sirva.
    /// Lo que ya se eligió (`anterior`) se conserva mientras sirva: el
    /// blanco y el líder mientras estén en pie, el destino mientras el líder
    /// llegue desde ahí, y las casillas mientras sean los mismos.
    pub(in crate::encuentros) fn arrime(
        &self,
        aliado: bool,
        miembros: &[IdFicha],
        blancos: &[IdFicha],
        anterior: Option<&Arrime>,
        escondido: bool,
    ) -> Option<Arrime> {
        let _perfil = crate::perfil::medir("arrime");
        if miembros.is_empty() {
            return None;
        }
        let evaluador = Evaluador::nuevo(self, aliado);
        let en_pie = |id: IdFicha| self.ficha(id).is_some_and(|f| f.pelea());
        if let Some(a) = anterior
            .filter(|a| en_pie(a.blanco) && miembros.contains(&a.lider) && a.escondido == escondido)
        {
            let blanco = self.ficha(a.blanco)?.posicion;
            let carrera = evaluador.a_distancia_de_carrera(blanco);
            if carrera.contains_key(&a.destino) && (!escondido || self.a_salvo(a.destino)) {
                let mismos = a.casillas.len() == miembros.len()
                    && miembros.iter().all(|f| a.casillas.contains_key(f));
                if mismos {
                    return Some(a.clone());
                }
                return Some(self.formar_arrime(
                    &evaluador, aliado, miembros, a.blanco, a.lider, a.destino, escondido,
                ));
            }
        }
        blancos.iter().filter(|b| en_pie(**b)).find_map(|&blanco| {
            let posicion = self.ficha(blanco)?.posicion;
            let carrera = evaluador.a_distancia_de_carrera(posicion);
            let (lider, destino) =
                self.lider_del_arrime(&evaluador, miembros, &carrera, escondido)?;
            Some(self.formar_arrime(
                &evaluador, aliado, miembros, blanco, lider, destino, escondido,
            ))
        })
    }

    /// El que llega antes a distancia de carrera, y la casilla donde llega:
    /// la primera de su camino desde la que alcanza al blanco. Escondidos,
    /// por donde nadie mira.
    fn lider_del_arrime(
        &self,
        evaluador: &Evaluador,
        miembros: &[IdFicha],
        carrera: &BTreeMap<Posicion, u8>,
        escondido: bool,
    ) -> Option<(IdFicha, Posicion)> {
        miembros
            .iter()
            .filter_map(|&id| {
                let llegadas: BTreeMap<Posicion, u32> = if escondido {
                    let rutas = self.mapa_rutas(self.indice_de(id)?);
                    carrera
                        .keys()
                        .filter(|q| self.a_salvo(**q))
                        .filter_map(|q| {
                            let (coste, _) = rutas.get(q)?;
                            (*coste < COSTO_VISTO).then_some((*q, *coste))
                        })
                        .collect()
                } else {
                    let llegadas = evaluador.llegadas_de(id);
                    carrera
                        .keys()
                        .filter_map(|q| Some((*q, u32::from(*llegadas.get(q)?))))
                        .collect()
                };
                // A igual llegada, la más lejana del blanco: el borde.
                llegadas
                    .into_iter()
                    .min_by_key(|(q, t)| (*t, Reverse(carrera[q]), *q))
                    .map(|(q, t)| (t, id, q))
            })
            .min()
            .map(|(_, id, q)| (id, q))
    }

    /// La línea de «Juntos» con el ancla en el destino del líder, de cara al
    /// blanco: el líder en el ancla y el jefe del bando en la más segura de
    /// las demás. Escondidos, si alguna casilla queda a la vista, las sin
    /// vigilancia más cercanas al destino.
    #[allow(clippy::too_many_arguments)]
    fn formar_arrime(
        &self,
        evaluador: &Evaluador,
        aliado: bool,
        miembros: &[IdFicha],
        blanco: IdFicha,
        lider: IdFicha,
        destino: Posicion,
        escondido: bool,
    ) -> Arrime {
        let jefe = self.lider(aliado).filter(|j| *j != lider);
        // Escondidos, cada uno tiene que llegar a su casilla sin que lo vean.
        let rutas: BTreeMap<IdFicha, _> = if escondido {
            miembros
                .iter()
                .filter_map(|id| Some((*id, self.mapa_rutas(self.indice_de(*id)?))))
                .collect()
        } else {
            BTreeMap::new()
        };
        let llega = |id: IdFicha, q: Posicion| {
            !escondido
                || (self.a_salvo(q)
                    && rutas
                        .get(&id)
                        .and_then(|r| r.get(&q))
                        .is_some_and(|(coste, _)| *coste < COSTO_VISTO))
        };
        let hacia = self.ficha(blanco).map(|b| b.posicion);
        let formada = hacia
            .and_then(|b| {
                rumbo(
                    f32::from(b.x) - f32::from(destino.x),
                    f32::from(b.y) - f32::from(destino.y),
                )
            })
            .and_then(|r| {
                evaluador.formar(
                    miembros,
                    jefe,
                    Frente {
                        ancla: destino,
                        rumbo: r,
                    },
                    None,
                )
            })
            .map(|f| f.casillas)
            .filter(|c| c.iter().all(|(id, q)| llega(*id, *q) || llega(lider, *q)));
        let mut casillas = formada.unwrap_or_else(|| {
            // Las casillas más cercanas al destino a las que llega cada uno.
            let lugares = self.casillas_alrededor(destino, |q| !escondido || self.a_salvo(q));
            let mut casillas = BTreeMap::from([(lider, destino)]);
            for f in miembros.iter().filter(|f| **f != lider) {
                let libre = lugares
                    .iter()
                    .find(|q| llega(*f, **q) && !casillas.values().any(|o| o == *q));
                if let Some(q) = libre {
                    casillas.insert(*f, *q);
                }
            }
            casillas
        });
        // El líder, en el ancla.
        if let Some((&otro, _)) = casillas.iter().find(|(_, q)| **q == destino)
            && otro != lider
            && let Some(&suya) = casillas.get(&lider)
        {
            casillas.insert(otro, suya);
        }
        casillas.insert(lider, destino);
        Arrime {
            blanco,
            lider,
            destino,
            casillas,
            escondido,
        }
    }

    /// En posición para cargar: el líder en su destino y los demás en sus
    /// casillas; escondidos, nadie a la vista. Quien no puede actuar no
    /// cuenta.
    pub(in crate::encuentros) fn en_posicion(&self, arrime: &Arrime) -> bool {
        arrime.casillas.iter().all(|(id, q)| {
            self.ficha(*id).is_none_or(|f| {
                !f.puede_actuar() || (f.posicion == *q && (!arrime.escondido || self.a_salvo(*q)))
            })
        })
    }

    /// Si alguno de los que faltan se movió en el último pulso: va hacia su
    /// casilla, aunque dé un rodeo.
    pub(in crate::encuentros) fn se_arriman(&self, arrime: &Arrime) -> bool {
        arrime.casillas.iter().any(|(id, q)| {
            self.ficha(*id).is_some_and(|f| {
                f.puede_actuar()
                    && f.posicion != *q
                    && !self.trabado(*id)
                    && self
                        .direccion
                        .previas
                        .get(id)
                        .is_some_and(|p| *p != f.posicion)
            })
        })
    }

    /// Listos para lanzarse: en posición, o ya nadie se acerca más.
    pub(in crate::encuentros) fn listos_para_cargar(&self, arrime: &Arrime) -> bool {
        self.en_posicion(arrime) || !self.se_arriman(arrime)
    }

    /// Los papeles de un arrime.
    pub(in crate::encuentros) fn papeles_del_arrime(arrime: &Arrime) -> BTreeMap<IdFicha, Papel> {
        arrime
            .casillas
            .iter()
            .map(|(f, q)| {
                (
                    *f,
                    Papel::Arrime {
                        blanco: arrime.blanco,
                        casilla: *q,
                        lider: *f == arrime.lider,
                        escondido: arrime.escondido,
                    },
                )
            })
            .collect()
    }

    /// El arrime que llevan los papeles de un comportamiento, si lo llevan.
    pub(in crate::encuentros) fn arrime_de_papeles(
        papeles: &BTreeMap<IdFicha, Papel>,
    ) -> Option<Arrime> {
        let mut arrime: Option<Arrime> = None;
        let mut casillas = BTreeMap::new();
        for (f, p) in papeles {
            if let Papel::Arrime {
                blanco,
                casilla,
                lider,
                escondido,
            } = *p
            {
                casillas.insert(*f, casilla);
                if lider {
                    arrime = Some(Arrime {
                        blanco,
                        lider: *f,
                        destino: casilla,
                        casillas: BTreeMap::new(),
                        escondido,
                    });
                }
            }
        }
        arrime.map(|a| Arrime { casillas, ..a })
    }
}
