//! Lo que comparten los planes sigilosos que van hacia algo (`Infiltrarse`,
//! `Emboscar` y `Salir` en silencio): medir si avanzan, esperar la
//! oportunidad y, si no hay paso oculto, ofrecer la decisión; y el puesto:
//! el lugar donde el grupo entero espera sin ser visto, sea el mirador o el
//! lugar desde donde carga.
//!
//! **Avance.** Cada pulso se mide si el grupo se acercó a la meta del plan:
//! lo que vinieron a buscar (`Infiltrarse`), el mirador (`Emboscar`), el
//! objetivo (escabulléndose), el lugar para cargar (arrimándose) o la
//! salida (`Salir`). Hasta conocer lo buscado exploran, y la meta es la
//! frontera hacia donde va cada explorador (la conserva hasta descubrirla).
//! Avanza si el más cercano de ellos queda a menos pasos de la meta que nunca
//! antes en el plan, o si explorando cambiaron de frontera porque
//! descubrieron la anterior (la meta se vuelve a medir desde ahí). Así, si para seguir explorando hay que pasar por la
//! vista de un guardia, también se espera la oportunidad y decide el jugador.
//!
//! **Esperar la oportunidad.** Mientras no avanzan siguen sus rutas
//! sigilosas, que ya esperan a que pase una ronda. El plazo es una vuelta de
//! la ronda más larga que ven: las rutinas se repiten, así que otra vuelta no
//! trae nada nuevo. Sin rondas, `ESPERA_MINIMA`: se arriman lo más que pueden
//! y ahí deciden. Si alguno de los que ven no tiene disciplina, puede
//! distraerse: esperan dos vueltas y al menos `ESPERA_INDISCIPLINA` pulsos.
//! Vencido el plazo, no hay paso oculto.
use super::super::combate::{Decision, Efecto};
use super::super::*;
use super::Cambio;

/// Cuánto se aleja del centro el lugar de cada uno: el grupo espera junto.
const RADIO_PUESTO: u16 = 2;
/// Pulsos sin avanzar para dar por perdido el paso oculto, aunque no haya
/// rondas que esperar.
const ESPERA_MINIMA: u16 = 4;
/// Pulsos que se espera, al menos, a que un guardia sin disciplina se
/// distraiga.
const ESPERA_INDISCIPLINA: u16 = 30;

impl Encuentro {
    /// Mide el avance de los planes sigilosos activos del grupo, al final
    /// del pulso.
    pub(crate) fn medir_avance(&mut self) {
        let medidas: Vec<(IdPlan, Option<u16>, Vec<Posicion>, Vec<IdFicha>, bool)> = self
            .direccion
            .planes
            .iter()
            .filter(|p| p.estado == EstadoPlan::Activo && self.mide_avance(p))
            .map(|p| {
                let (metas, explorando) = self.metas_sigilosas(p);
                let frontera = if explorando { metas.clone() } else { vec![] };
                let camino = self.camino_a(metas, p);
                let bloquean = camino
                    .as_deref()
                    .map(|c| self.vigias_del_camino(c))
                    .unwrap_or_default();
                let pasos = camino.map(|c| (c.len() - 1) as u16);
                // Arrimándose, avanza mientras alguno va hacia su casilla de
                // la línea, aunque el líder ya esté en la suya (4.12).
                let se_arriman = p.tiene(Consigna::Arrimarse)
                    && p.arrime.as_ref().is_some_and(|a| self.se_arriman(a));
                (p.id, pasos, frontera, bloquean, se_arriman)
            })
            .collect();
        for (id, pasos, frontera, bloquean, se_arriman) in medidas {
            let Some(p) = self.direccion.planes.iter_mut().find(|p| p.id == id) else {
                continue;
            };
            let a = &mut p.avance;
            a.bloquean = bloquean;
            match pasos {
                _ if se_arriman => a.quietos = 0,
                Some(d) if a.frontera != frontera || a.mejor.is_none_or(|m| d < m) => {
                    a.mejor = Some(d);
                    a.quietos = 0;
                    a.frontera = frontera;
                }
                Some(_) => a.quietos = a.quietos.saturating_add(1),
                // Sin camino oculto hasta la meta también se espera a que
                // se abra uno: el plazo sigue corriendo.
                None => {
                    a.mejor = None;
                    a.frontera = vec![];
                    a.quietos = a.quietos.saturating_add(1);
                }
            }
        }
    }

    /// Los planes que van sin ser vistos hacia una meta: infiltrarse,
    /// emboscar y salir en silencio.
    pub(crate) fn mide_avance(&self, plan: &PlanLocal) -> bool {
        match plan.tipo {
            TipoPlan::Infiltrarse | TipoPlan::Emboscar => true,
            TipoPlan::Salir => self.grupo_en_silencio(),
            _ => false,
        }
    }

    /// Dónde quiere llegar el plan sin ser visto: una casilla, o mientras
    /// explora, la frontera hacia donde va cada explorador (y entonces dice
    /// que la meta cambia al avanzar, como en el camino de infiltración).
    /// Vacío si no hay a dónde ir.
    fn metas_sigilosas(&self, plan: &PlanLocal) -> (Vec<Posicion>, bool) {
        if plan.tipo == TipoPlan::Salir {
            return (vec![self.entrada], false);
        }
        let miembros = self.capaces_del_plan(plan);
        let buscado = || {
            if !self.objetivo_conocido() {
                return None;
            }
            match &self.botin {
                Some(b) => Some(b.posicion),
                None => self.indice_objetivo().map(|j| self.fichas[j].posicion),
            }
        };
        let explorando = || -> (Vec<Posicion>, bool) {
            let destinos = miembros
                .iter()
                .filter_map(|id| {
                    let d = self.direccion(*id)?;
                    let b = self.comportamiento(d.id)?;
                    (b.tipo == TipoComportamiento::Explorar)
                        .then(|| b.destinos.get(id).copied())
                        .flatten()
                })
                .collect();
            (destinos, true)
        };
        // Infiltrándose o emboscando por un camino elegido, la meta es su primera casilla;
        // si alguien ya está sobre la cadena, la última (contrato 20, §11.10).
        // Como la frontera al explorar: si cambia, el avance se mide de nuevo
        // desde ahí.
        let camino = plan
            .tipo
            .usa_caminos()
            .then(|| plan.ingreso.elegido.and_then(|id| self.camino(id)))
            .flatten();
        if let Some(c) = camino
            && !plan.tiene(Consigna::Arrimarse)
        {
            let sobre = miembros.iter().any(|id| {
                self.ficha(*id)
                    .is_some_and(|f| c.casillas.contains(&f.posicion))
            });
            let meta = if sobre {
                c.casillas.last()
            } else {
                c.casillas.first()
            };
            (meta.copied().into_iter().collect(), true)
        } else if plan.tiene(Consigna::Arrimarse) {
            (plan.puesto.into_iter().collect(), false)
        } else if plan.tipo == TipoPlan::Emboscar && !plan.tiene(Consigna::Escabullirse) {
            match plan.puesto.or_else(buscado) {
                Some(m) => (vec![m], false),
                None => explorando(),
            }
        } else {
            match buscado() {
                Some(m) => (vec![m], false),
                None => explorando(),
            }
        }
    }

    /// El camino más corto desde el más cercano de los miembros capaces
    /// hasta la meta más cercana, por el terreno que el grupo conoce: el que
    /// usa para elegir sus rutas. Por el terreno real, un camino desconocido
    /// más corto haría parecer que no avanzan mientras van por el que
    /// conocen. Empieza en el miembro y termina en la meta.
    fn camino_a(&self, metas: Vec<Posicion>, plan: &PlanLocal) -> Option<Vec<Posicion>> {
        let capaces = self.capaces_del_plan(plan);
        let escena = self.perspectiva_de(*capaces.first()?)?;
        let miembros: BTreeSet<Posicion> = capaces
            .iter()
            .filter_map(|id| self.ficha(*id).map(|f| f.posicion))
            .collect();
        // Hacia atrás desde las metas: cada casilla guarda la siguiente
        // hacia la meta.
        let mut hacia_meta: BTreeMap<Posicion, Option<Posicion>> =
            metas.iter().map(|m| (*m, None)).collect();
        let mut frontera = metas;
        // Los pasos de la cadena elegida también son camino.
        let cadena: Vec<Posicion> = plan
            .tipo
            .usa_caminos()
            .then(|| plan.ingreso.elegido.and_then(|id| self.camino(id)))
            .flatten()
            .map(|c| c.casillas.clone())
            .unwrap_or_default();
        let de_la_cadena = |a: Posicion| {
            cadena
                .iter()
                .position(|q| *q == a)
                .into_iter()
                .flat_map(|k| {
                    [k.checked_sub(1), Some(k + 1)]
                        .into_iter()
                        .flatten()
                        .filter_map(|j| cadena.get(j).copied())
                })
        };
        while !frontera.is_empty() {
            if let Some(&inicio) = frontera.iter().find(|p| miembros.contains(p)) {
                let mut camino = vec![inicio];
                while let Some(Some(siguiente)) = hacia_meta.get(camino.last()?) {
                    camino.push(*siguiente);
                }
                return Some(camino);
            }
            let mut nueva = vec![];
            for a in frontera {
                for b in escena.vecinos(a).into_iter().chain(de_la_cadena(a)) {
                    if let std::collections::btree_map::Entry::Vacant(v) = hacia_meta.entry(b) {
                        v.insert(Some(a));
                        nueva.push(b);
                    }
                }
            }
            frontera = nueva;
        }
        None
    }

    /// Los vigías que alguna vez vigilan alguna casilla del camino.
    fn vigias_del_camino(&self, camino: &[Posicion]) -> Vec<IdFicha> {
        self.vigilancia_por_vigia
            .iter()
            .filter(|(_, vigiladas)| camino.iter().any(|q| vigiladas.contains(q)))
            .map(|(id, _)| *id)
            .collect()
    }

    /// Los participantes del plan que pueden actuar y siguen adentro.
    pub(super) fn capaces_del_plan(&self, plan: &PlanLocal) -> Vec<IdFicha> {
        plan.participantes
            .iter()
            .copied()
            .filter(|id| {
                self.ficha(*id)
                    .is_some_and(|f| f.puede_actuar() && !f.salio)
            })
            .collect()
    }

    /// Una vuelta de la ronda más larga entre los vigías que vigilan el
    /// camino del plan (`Avance::bloquean`), o `ESPERA_MINIMA`. Si entre
    /// ellos hay alguno sin disciplina, vale la pena esperar más a que se
    /// distraiga: dos vueltas, y al menos `ESPERA_INDISCIPLINA`. Si nadie
    /// vigila el camino, esperar no abre el paso: `ESPERA_MINIMA`.
    pub(crate) fn plazo_de_espera(&self, plan: &PlanLocal) -> u16 {
        let bloquean: Vec<(&Ficha, &Vigia)> = plan
            .avance
            .bloquean
            .iter()
            .filter_map(|id| Some((self.ficha(*id)?, self.vigias.get(id)?)))
            .filter(|(f, _)| f.puede_actuar() && self.ficha_observable(f))
            .collect();
        let vuelta = bloquean
            .iter()
            .filter(|(_, v)| v.de_ronda())
            .map(|(_, v)| v.vuelta())
            .max()
            .unwrap_or(0);
        if bloquean.iter().any(|(f, _)| !f.disciplinado) {
            vuelta.saturating_mul(2).max(ESPERA_INDISCIPLINA)
        } else {
            vuelta.max(ESPERA_MINIMA)
        }
    }

    /// Diagnóstico (contrato 16, 4.8): el plazo que se da el grupo si está
    /// esperando su oportunidad, quieto, sin avanzar hacia la meta.
    pub fn espera_del_grupo(&self) -> Option<u16> {
        let plan = self.plan_activo(true)?;
        (self.esperando_oportunidad() && plan.avance.quietos > 0)
            .then(|| self.plazo_de_espera(plan))
    }

    /// El grupo espera escondido su oportunidad: su plan sigiloso tiene meta
    /// y, o no venció el plazo, o venció y todavía no se decidió qué hacer.
    /// No es un atasco: el plan mide su avance y, si no hay paso oculto, el
    /// jugador decide.
    pub(crate) fn esperando_oportunidad(&self) -> bool {
        self.plan_activo(true).is_some_and(|p| {
            self.mide_avance(p)
                && (!self.sin_paso_oculto(p) || !p.respondidas.contains(&Situacion::SinPasoOculto))
        })
    }

    /// Pasó el plazo sin que el grupo avanzara: no hay paso oculto.
    /// Con la memoria se espera un plazo; si no alcanza, se recurre a
    /// simular a los guardias (el respaldo) y se espera otro.
    pub(super) fn sin_paso_oculto(&self, plan: &PlanLocal) -> bool {
        self.direccion.respaldo_vigilancia == Some(plan.id)
            && plan.avance.quietos >= self.plazo_de_espera(plan).saturating_mul(2)
    }

    /// Venció el plazo de observar: el paso es confuso.
    pub(crate) fn paso_confuso(&self, plan: &PlanLocal) -> bool {
        plan.avance.quietos >= self.plazo_de_espera(plan)
    }

    /// Sin paso oculto, el jugador decide: formar línea y cargar, ir a la
    /// carrera o retirarse.
    pub(super) fn ofrecer_sin_paso(&self) -> Cambio {
        Cambio {
            hacia: TipoPlan::Asaltar,
            motivo: MotivoCambioPlan::SinPasoOculto,
            consignas: vec![],
            ofrecido: Some((
                Situacion::SinPasoOculto,
                vec![Opcion::Cargar, Opcion::PorElObjetivo, Opcion::Retirarse],
            )),
        }
    }

    /// Arrimándose ya decidieron cargar: cargan en posición (4.12), en cuanto
    /// los vean o cuando ya no pueden arrimarse más sin ser vistos.
    pub(super) fn cambio_arrimarse(&self, plan: &PlanLocal) -> Option<Cambio> {
        let motivo = if self.alarma {
            MotivoCambioPlan::Descubiertos
        } else if plan
            .arrime
            .as_ref()
            .is_some_and(|a| self.listos_para_cargar(a))
        {
            MotivoCambioPlan::Arrimados
        } else if self.sin_paso_oculto(plan) {
            MotivoCambioPlan::SinPasoOculto
        } else {
            return None;
        };
        Some(Cambio {
            hacia: TipoPlan::Asaltar,
            motivo,
            ofrecido: None,
            consignas: vec![Consigna::Cargar],
        })
    }

    /// Todos al puesto, a esperar; sin puesto, donde están.
    pub(super) fn al_puesto(
        puesto: Option<Posicion>,
        disponibles: &[IdFicha],
    ) -> BTreeMap<IdFicha, Papel> {
        let papel = puesto.map_or(Papel::Espera, |centro| Papel::Apostado { centro });
        disponibles.iter().map(|id| (*id, papel)).collect()
    }

    /// Contra quién se carga, del primero al último: el objetivo, si es un
    /// rival a la vista; si no, los rivales a la vista del más cercano al
    /// objetivo (quien lo cubre) al más lejano. Sin objetivo conocido, del
    /// más cercano al grupo. Depende de lo que se busca y no de dónde está
    /// el grupo en cada pulso: el lugar no salta de un guardia a otro
    /// mientras el grupo se arrima.
    fn blancos_para_cargar(&self, miembros: &[IdFicha]) -> Vec<Posicion> {
        let referencia = match &self.botin {
            Some(b) => Some(b.posicion),
            None => self.indice_objetivo().map(|j| self.fichas[j].posicion),
        }
        .filter(|_| self.objetivo_conocido());
        let Some(referencia) = referencia else {
            return self.por_cercania(miembros);
        };
        let mut rivales: Vec<(u16, Posicion)> = self
            .rivales_observados(true)
            .iter()
            .map(|r| (distancia(r.posicion, referencia), r.posicion))
            .collect();
        rivales.sort();
        rivales.into_iter().map(|(_, p)| p).collect()
    }

    /// Arrimándose escondidos para cargar (diseño de la carga, 4.12): cada
    /// uno hacia su casilla de la línea, por donde nadie mira. El destino del
    /// líder queda como el puesto del plan, la meta de su avance. Sin línea
    /// escondida, esperan donde están.
    pub(super) fn decidir_arrimarse(&self, plan: &PlanLocal, disponibles: &[IdFicha]) -> Decision {
        let blancos: Vec<IdFicha> = self
            .blancos_para_cargar(disponibles)
            .into_iter()
            .filter_map(|q| {
                self.fichas
                    .iter()
                    .find(|r| !r.aliado && r.pelea() && r.posicion == q)
                    .map(|r| r.id)
            })
            .collect();
        let arrime = self.arrime(true, disponibles, &blancos, plan.arrime.as_ref(), true);
        let papeles = match &arrime {
            Some(a) => Self::papeles_del_arrime(a),
            None => Self::al_puesto(None, disponibles),
        };
        Decision {
            tipo: TipoComportamiento::Acechar,
            papeles,
            inicio: None,
            efectos: vec![
                Efecto::Puesto(plan.id, arrime.as_ref().map(|a| a.destino)),
                Efecto::Arrime(plan.id, arrime),
            ],
        }
    }

    /// Los enemigos a la vista, del más cercano a los miembros al más lejano.
    pub(super) fn por_cercania(&self, miembros: &[IdFicha]) -> Vec<Posicion> {
        let propias: Vec<Posicion> = miembros
            .iter()
            .filter_map(|id| self.ficha(*id).map(|f| f.posicion))
            .collect();
        let mut rivales: Vec<(u16, Posicion)> = self
            .rivales_observados(true)
            .iter()
            .filter_map(|r| {
                let d = propias.iter().map(|p| distancia(*p, r.posicion)).min()?;
                Some((d, r.posicion))
            })
            .collect();
        rivales.sort();
        rivales.into_iter().map(|(_, p)| p).collect()
    }

    /// Todos los que pueden actuar están juntos en el puesto del plan: a no
    /// más de `RADIO_PUESTO` de él y donde nadie vigila. Cuál casilla ocupa
    /// cada uno no importa: en un pasillo, el último no siempre llega a la
    /// suya.
    pub(super) fn en_el_puesto(&self, plan: &PlanLocal) -> bool {
        let miembros = self.capaces_del_plan(plan);
        let Some(puesto) = plan
            .puesto
            .filter(|p| self.hay_lugar_en_el_puesto(*p, &miembros))
        else {
            return false;
        };
        !miembros.is_empty()
            && miembros.iter().all(|id| {
                self.ficha(*id).is_some_and(|f| {
                    distancia(f.posicion, puesto) <= RADIO_PUESTO && self.a_salvo(f.posicion)
                })
            })
    }

    /// Si en el puesto hay casillas que nadie vigila para todos.
    pub(super) fn hay_lugar_en_el_puesto(&self, puesto: Posicion, miembros: &[IdFicha]) -> bool {
        self.a_salvo(puesto)
            && self.transitable(puesto)
            && self.casillas_del_puesto(puesto).len() >= miembros.len()
    }

    /// Las casillas de un puesto: las que nadie vigila alrededor de `centro`,
    /// de la más cercana a la más lejana.
    pub(in crate::encuentros) fn casillas_del_puesto(&self, centro: Posicion) -> Vec<Posicion> {
        self.casillas_alrededor(centro, |q| self.a_salvo(q))
    }

    /// Las casillas alrededor de `centro`, hasta `RADIO_PUESTO`, a las que
    /// se llega caminando desde él, transitables, que cumplen `admite` y sin
    /// rivales encima: de la más cercana a la más lejana. Quién toma cuál lo
    /// decide el reparto.
    pub(in crate::encuentros) fn casillas_alrededor(
        &self,
        centro: Posicion,
        admite: impl Fn(Posicion) -> bool,
    ) -> Vec<Posicion> {
        let libre = |q: Posicion| {
            self.transitable(q)
                && admite(q)
                && !self
                    .fichas
                    .iter()
                    .any(|r| !r.aliado && r.puede_actuar() && r.posicion == q)
        };
        let mut casillas: Vec<Posicion> = vec![];
        let mut visto = BTreeSet::from([centro]);
        let mut frontera = vec![centro];
        if libre(centro) {
            casillas.push(centro);
        }
        while !frontera.is_empty() {
            let mut siguiente = vec![];
            for a in frontera {
                for b in self.vecinos_caminables(a) {
                    if distancia(centro, b) <= RADIO_PUESTO && visto.insert(b) {
                        siguiente.push(b);
                        if libre(b) {
                            casillas.push(b);
                        }
                    }
                }
            }
            frontera = siguiente;
        }
        casillas
    }
}
