//! Encargos, reparto y ejecución única (PLAN-2026-090, 6.4).
//!
//! La maniobra le da a cada participante un encargo: una acción en el lugar,
//! uno de unos pasos al lado, o las casillas a las que le sirve ir, con su
//! preferencia. El reparto del bando las atiende por clase de prioridad, sin
//! repetir meta, y reserva el próximo paso de cada uno (`V = 1`): nadie se
//! mete en el paso reservado de otro de más prioridad ni se cruza con uno de
//! su misma clase (cruzarse con uno de otra clase, para pasar, sí: las
//! reglas intercambian a los compañeros). Quien no consigue casilla queda «en espera» y quien no
//! tiene camino, «sin ruta»: el plan lo sabe.
//!
//! Todos los que pueden actuar deciden por aquí (desde 6.4d); la rutina de
//! los guardias va con la prioridad más baja.
use super::combate::Mapas;
use super::peligro::MapaPeligro;
use super::postura::{Evaluador, Exponerse, Movimiento, Puesto};
use super::*;

/// Riesgos de las rutas tácticas: los de la etapa 5.
use super::postura::RIESGO_REPLIEGUE;

/// Clase de prioridad del reparto: menor se atiende antes.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(in crate::encuentros) enum Clase {
    /// Quien su encargo deja en el lugar.
    Quieto,
    /// Lo que hay que sacar: el protegido y quien lleva a un caído.
    Sacar,
    /// Quien está en el próximo paso del protegido: se aparta antes de que
    /// los demás elijan lugar.
    AbrirPaso,
    /// Quien acomete: la carga, el asalto, la persecución, la pelea libre.
    Acometer,
    /// La línea que se forma, los que cubren y los pasos en guardia.
    Linea,
    /// La escolta.
    Escolta,
    /// Quien va a buscar algo, o solo se retira.
    Buscar,
    /// La rutina de quien vigila sin saber del grupo: la prioridad más baja.
    Rutina,
}

/// Lo que la maniobra le encarga a un participante.
#[derive(Clone, Debug)]
pub(in crate::encuentros) enum Encargo {
    /// Una acción en el lugar (salir, recoger, golpear, esperar).
    Accion(Intento),
    /// Ir a una de estas casillas, con su preferencia (menor es mejor). Se
    /// elige por preferencia y después por llegada. Sin casilla ni camino,
    /// `respaldo` es lo que hace en el lugar.
    Ir {
        clase: Clase,
        casillas: BTreeMap<Posicion, u32>,
        respaldo: Intento,
    },
    /// Un paso, de estos en orden de preferencia, al lado de donde está (la
    /// rutina, la huida). Si ninguno está libre, `respaldo`.
    Pasos {
        clase: Clase,
        opciones: Vec<Posicion>,
        respaldo: Intento,
    },
    /// Ir por la ruta táctica (la de menor riesgo del evaluador) a uno de
    /// los destinos. Sin ruta, `respaldo`; si es `None`, combatir.
    Tactico {
        clase: Clase,
        destinos: Destinos,
        riesgo: u32,
        respaldo: Option<Intento>,
        /// Si tiene un rival a mano, lo golpea este pulso; su lugar y su
        /// ruta quedan anotados igual.
        a_mano: Option<Intento>,
    },
    /// Un paso ya decidido por el bando (los pasos en guardia).
    Paso(Movimiento),
}

/// Adónde va un encargo táctico.
#[derive(Clone, Debug)]
pub(in crate::encuentros) enum Destinos {
    /// Una de estas casillas; `rodear` son lugares de la línea ya ocupados
    /// por quien está en el suyo.
    Fijas {
        casillas: Vec<Posicion>,
        rodear: bool,
    },
    /// Su puesto de ataque (`Tactica::puestos`).
    Ataque,
}

impl Clase {
    /// Si la casilla a la que va es un lugar donde quedarse, que nadie más
    /// elige en el pulso (ver `Reparto::tomados`).
    fn toma_lugar(self) -> bool {
        matches!(
            self,
            Clase::AbrirPaso | Clase::Acometer | Clase::Linea | Clase::Escolta
        )
    }
}

impl Encargo {
    fn clase(&self) -> Clase {
        match self {
            Encargo::Accion(_) => Clase::Quieto,
            Encargo::Ir { clase, .. }
            | Encargo::Tactico { clase, .. }
            | Encargo::Pasos { clase, .. } => *clase,
            Encargo::Paso(_) => Clase::Linea,
        }
    }
    /// Cuántas casillas le sirven: va primero quien tiene menos.
    fn opciones(&self) -> usize {
        match self {
            Encargo::Accion(_) | Encargo::Paso(_) => 0,
            Encargo::Ir { casillas, .. } => casillas.len(),
            Encargo::Pasos { opciones, .. } => opciones.len(),
            Encargo::Tactico { destinos, .. } => match destinos {
                Destinos::Fijas { casillas, .. } => casillas.len(),
                _ => 1,
            },
        }
    }
}

/// Lo táctico de un bando para el pulso: el evaluador, la amenaza, los pasos
/// en guardia y el puesto de cada uno de los que atacan.
pub(in crate::encuentros) struct Tactica {
    evaluador: Evaluador,
    amenaza: Vec<u8>,
    guardia: BTreeMap<IdFicha, Posicion>,
    en_su_lugar: BTreeSet<Posicion>,
    puestos: BTreeMap<IdFicha, Puesto>,
}

/// Cómo quedó el encargo en el reparto.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::encuentros) enum EstadoEncargo {
    Asignado,
    /// Ninguna casilla aceptable estaba libre: espera en el lugar.
    EnEspera,
    /// No hay camino a ninguna casilla aceptable.
    SinRuta,
}

/// El resultado del reparto de un pulso.
#[derive(Debug, Default)]
pub(in crate::encuentros) struct Reparto {
    pub(in crate::encuentros) intentos: BTreeMap<usize, Intento>,
    pub(in crate::encuentros) estados: BTreeMap<IdFicha, EstadoEncargo>,
    /// La ruta asignada a cada uno, para sostenerla y mostrarla.
    pub(in crate::encuentros) movimientos: BTreeMap<IdFicha, Movimiento>,
    /// La casilla a la que eligió ir cada uno con un `Ir`.
    pub(in crate::encuentros) destinos: BTreeMap<IdFicha, Posicion>,
    /// De esas, las que tomó como lugar donde quedarse: el de la línea o el
    /// puesto, el de quien acomete o escolta (los lados de alguien). Nadie
    /// más las elige en el pulso. Adonde se va a buscar o a sacar a alguien
    /// (la frontera, la salida) es una meta de paso y se comparte.
    tomados: BTreeMap<IdFicha, Posicion>,
}

/// Lo que el reparto de un bando ya repartió en el pulso.
#[derive(Clone, Default)]
struct Reservas {
    /// Los pasos reservados (adónde).
    reservadas: BTreeSet<Posicion>,
    /// De dónde sale cada paso reservado, y adónde va.
    pasos: BTreeMap<Posicion, Posicion>,
    /// El lugar de quien llegó y se queda: nadie lo elige como lugar final.
    metas: BTreeSet<Posicion>,
    /// El lugar de quien ya decidió quedarse: tapa un primer paso.
    quietos: BTreeSet<Posicion>,
    /// Las casillas que ya tomó alguien al elegir entre varios lugares
    /// (`Reparto::tomados`): nadie más las elige como lugar final.
    elegidas: BTreeSet<Posicion>,
    /// Al empezar cada clase: los pasos reservados por las anteriores y de
    /// dónde salen.
    previas: BTreeSet<Posicion>,
    anteriores: BTreeSet<Posicion>,
}

impl Reservas {
    fn nueva_clase(&mut self) {
        self.previas = self.reservadas.clone();
        self.anteriores = self.pasos.keys().copied().collect();
    }
    /// Si quien está en `desde` no puede dar el primer paso a `q`: es un
    /// paso reservado, el lugar de quien se queda, o cruzarse con uno de su
    /// misma clase. Entre los de una misma clase cambiarse de lugar no
    /// adelanta al grupo (quedan las mismas casillas ocupadas), y repetido es
    /// ir y venir sin fin; cruzarse con uno de otra clase, para pasar, sí.
    fn tapa(&self, desde: Posicion, q: Posicion) -> bool {
        self.reservadas.contains(&q)
            || self.quietos.contains(&q)
            || (self.pasos.get(&q) == Some(&desde) && !self.anteriores.contains(&q))
    }
    /// Si quien está en `q` ya reservó irse.
    fn se_va(&self, q: Posicion) -> bool {
        self.pasos.contains_key(&q)
    }
}

/// Preferencia de las casillas de respaldo: después de todas las primeras.
const RESPALDO: u32 = 1 << 16;

/// Lo que cuesta en un camino, por cada rival de más, pararse donde lo
/// alcanzan varios (como un repliegue bajo amenaza).
const PESO_EXPOSICION: u32 = RIESGO_REPLIEGUE;

/// Lo que cuesta en un camino pasar por una casilla a la que le llega el
/// tiro de un rival: menos que pararse donde lo alcanzan varios.
const PESO_TIRO: u32 = 2;

/// El peligro inmediato de un bando en el pulso (PLAN-2026-092, A): cuántos
/// rivales pueden golpear cada casilla el próximo pulso, con las mismas
/// llegadas del mapa de peligro (su primer pulso), y dónde están los compañeros que pelean.
/// Se arma una vez por bando y pulso (`Mapas::inmediato`). Del lado del
/// grupo, solo cuentan los guardias que ya saben de él: uno que no sabe no
/// golpea el próximo pulso.
#[derive(Default)]
pub(in crate::encuentros) struct PeligroInmediato {
    rivales: BTreeMap<Posicion, u8>,
    aliados: Vec<(IdFicha, Posicion)>,
}

impl PeligroInmediato {
    pub(in crate::encuentros) fn calcular(enc: &Encuentro, aliado: bool) -> Self {
        let _perfil = crate::perfil::medir("peligro_inmediato");
        let cuenta = |id: IdFicha| !aliado || enc.enterado(id);
        let hay = enc
            .fichas
            .iter()
            .any(|r| r.aliado != aliado && r.puede_actuar() && r.pelea() && cuenta(r.id));
        if !hay {
            return Self::default();
        }
        Self {
            rivales: MapaPeligro::alcanzan_pronto(enc, aliado, cuenta),
            aliados: enc
                .fichas
                .iter()
                .filter(|o| o.aliado == aliado && o.puede_actuar() && o.pelea())
                .map(|o| (o.id, o.posicion))
                .collect(),
        }
    }
    /// Si alguna casilla queda donde la alcanzan varios.
    fn hay(&self) -> bool {
        self.rivales.values().any(|n| *n >= 2)
    }
    /// Cuántos rivales de más alcanzan a `id` parado en `q`: los que pasan
    /// de uno más que los compañeros que tendría al lado. Cero si lo alcanza
    /// uno solo, o si tiene con quién repartirlos.
    fn exceso(&self, id: IdFicha, q: Posicion) -> u32 {
        let rivales = u32::from(self.rivales.get(&q).copied().unwrap_or(0));
        if rivales < 2 {
            return 0;
        }
        let aliados = self
            .aliados
            .iter()
            .filter(|(o, p)| {
                *o != id && p.z == q.z && p.x.abs_diff(q.x) <= 1 && p.y.abs_diff(q.y) <= 1
            })
            .count();
        rivales.saturating_sub(u32::try_from(aliados).unwrap_or(u32::MAX).saturating_add(1))
    }
}

impl Encuentro {
    /// Lo que le cuesta a la ficha `i` pararse en cada casilla, por los
    /// rivales de más que la alcanzarían; `None` si se cuida y no hay
    /// ninguna casilla así (los caminos siguen por el mapa de siempre).
    fn costo_de_exponerse<'m>(
        &self,
        i: usize,
        mapas: &'m Mapas,
    ) -> Option<impl Fn(Posicion) -> u32 + 'm> {
        if self.acepta_exponerse(i) {
            return None;
        }
        let capa = mapas.inmediato(self.fichas[i].aliado);
        let id = self.fichas[i].id;
        capa.hay()
            .then_some(move |q: Posicion| PESO_EXPOSICION * capa.exceso(id, q))
    }

    /// Si la ficha `i` quedaría parada donde la alcanzan varios rivales.
    fn expuesta(&self, i: usize, q: Posicion, mapas: &Mapas) -> bool {
        let f = &self.fichas[i];
        mapas.inmediato(f.aliado).exceso(f.id, q) > 0
    }

    /// Quien acepta exponerse: el que está en una maniobra que va a buscar
    /// el combate (en todas sus etapas, también la reunión), el que
    /// pelea y el que acomete solo (asalto, acecho). Los demás no se paran
    /// donde los alcanzan varios. Quien no pelea (la gente de la
    /// calle) no cuenta: nadie va por él. Con la orden de cargar, todos.
    fn acepta_exponerse(&self, i: usize) -> bool {
        let f = &self.fichas[i];
        if !f.pelea() {
            return true;
        }
        // La orden de cargar del jugador: aunque no se pueda formar, van.
        if self
            .plan_vigente(f)
            .is_some_and(|p| p.tiene(Consigna::Cargar))
        {
            return true;
        }
        let maniobra = self
            .direccion(f.id)
            .and_then(|d| self.comportamiento(d.id))
            .is_some_and(|b| b.tipo.es_ofensivo() || b.tipo == TipoComportamiento::Pelear);
        maniobra
            || matches!(
                self.papel_de(i).map(|(_, p)| p),
                Some(
                    Papel::Carga { .. }
                        | Papel::Asalto { .. }
                        | Papel::Acecho { .. }
                        | Papel::Retener { .. }
                        | Papel::AlObjetivo
                        | Papel::Pelea
                )
            )
    }

    /// Los bandos cuyos combatientes sin maniobra de combate avanzan o
    /// esperan en guardia: en alerta, con rivales a la vista; los defensores
    /// sin alerta, siempre (esperan).
    fn bandos_en_guardia(&self) -> BTreeSet<bool> {
        [true, false]
            .into_iter()
            .filter(|&aliado| {
                if self.direccion.alerta.contains(&aliado) {
                    Evaluador::nuevo(self, aliado).hay_rivales()
                } else {
                    !aliado
                }
            })
            .collect()
    }

    /// Lo táctico del bando, si alguno de los suyos lo necesita.
    fn tactica(
        &self,
        aliado: bool,
        miembros: &[usize],
        en_guardia: bool,
        mapas: &Mapas,
    ) -> Option<Tactica> {
        let combate = |i: usize| {
            self.direccion(self.fichas[i].id)
                .and_then(|d| self.comportamiento(d.id))
                .is_some_and(|b| b.tipo.es_combate())
        };
        // Lo táctico hace falta para las de combate (salvo la escolta) y los
        // pasos en guardia; fuera de combate, el grupo va por sus rutas.
        let tactico = miembros
            .iter()
            .any(|&i| match self.papel_de(i).map(|(_, p)| p) {
                Some(Papel::Evacuado | Papel::Escolta { .. }) => self.cargando(self.fichas[i].id),
                Some(Papel::Combatiente | Papel::Explorador) => en_guardia || combate(i),
                Some(
                    Papel::Recuperador
                    | Papel::AlObjetivo
                    | Papel::Retener { .. }
                    | Papel::Apostado { .. }
                    | Papel::Arrime {
                        escondido: true, ..
                    }
                    | Papel::Acecho { .. }
                    | Papel::Espera
                    | Papel::Vigia
                    | Papel::Avisar(_)
                    | Papel::Huida,
                )
                | None => combate(i),
                _ => true,
            });
        if !tactico {
            return None;
        }
        let evaluador = Evaluador::nuevo(self, aliado);
        let amenaza = evaluador.amenaza();
        let guardia_ids: Vec<IdFicha> = miembros
            .iter()
            .filter(|&&i| {
                !combate(i)
                    && matches!(
                        self.papel_de(i).map(|(_, p)| p),
                        Some(Papel::Combatiente | Papel::Explorador)
                    )
            })
            .map(|&i| self.fichas[i].id)
            .collect();
        let guardia = if !en_guardia {
            BTreeMap::new()
        } else if !self.direccion.alerta.contains(&aliado) {
            guardia_ids
                .iter()
                .filter_map(|id| Some((*id, self.ficha(*id)?.posicion)))
                .collect()
        } else if evaluador.hay_rivales() {
            // Quien se cuida no da un paso en guardia adonde lo alcanzan
            // más rivales que donde está.
            let exceso = |id: IdFicha, p: Posicion| {
                self.indice_de(id)
                    .filter(|&i| !self.acepta_exponerse(i))
                    .map_or(0, |_| mapas.inmediato(aliado).exceso(id, p))
            };
            evaluador.pasos_en_guardia(&guardia_ids, aliado, exceso)
        } else {
            BTreeMap::new()
        };
        // Quien ya está en su lugar de la línea no se corre: los demás lo
        // rodean, no le pasan por encima.
        let en_su_lugar = miembros
            .iter()
            .filter(|&&i| combate(i))
            .filter_map(|&i| {
                let f = &self.fichas[i];
                match self.papel_de(i)?.1 {
                    Papel::Linea(q) if q == f.posicion => Some(q),
                    _ => None,
                }
            })
            .collect();
        // Todos los que atacan eligen su puesto a la vez.
        let atacan: Vec<(IdFicha, Papel)> = miembros
            .iter()
            .filter_map(|&i| Some((self.fichas[i].id, self.papel_de(i)?.1)))
            .filter(|(_, p)| matches!(p, Papel::Carga { .. } | Papel::Asalto { .. } | Papel::Pelea))
            .collect();
        let foco = atacan.iter().find_map(|(_, p)| match p {
            Papel::Asalto { jefe } => Some(*jefe),
            _ => None,
        });
        let ids: Vec<IdFicha> = atacan.iter().map(|(id, _)| *id).collect();
        let puestos = self.puestos_de_ataque(&evaluador, &ids, foco);
        Some(Tactica {
            evaluador,
            amenaza,
            guardia,
            en_su_lugar,
            puestos,
        })
    }

    /// Reparte los encargos de todos los que pueden actuar, bando por bando.
    pub(in crate::encuentros) fn repartir(&self, mapas: &Mapas) -> Reparto {
        let _perfil = crate::perfil::medir("reparto");
        let mut reparto = Reparto::default();
        let en_guardia = self.bandos_en_guardia();
        for aliado in [true, false] {
            let miembros: Vec<usize> = (0..self.fichas.len())
                .filter(|&i| self.fichas[i].aliado == aliado && self.fichas[i].puede_actuar())
                .collect();
            if !miembros.is_empty() {
                let tactica = self.tactica(aliado, &miembros, en_guardia.contains(&aliado), mapas);
                self.repartir_bando(&miembros, tactica, mapas, &mut reparto);
            }
        }
        reparto
    }

    fn repartir_bando(
        &self,
        miembros: &[usize],
        mut tactica: Option<Tactica>,
        mapas: &Mapas,
        reparto: &mut Reparto,
    ) {
        let mut r = Reservas::default();
        // El protegido va primero (clase Sacar) y la escolta usa su paso.
        let mut pendientes: Vec<usize> = miembros.to_vec();
        let mut hechos: BTreeMap<IdFicha, Posicion> = BTreeMap::new();
        // Quienes van a algún lado y podrían elegir otro paso.
        let mut flexibles: BTreeSet<usize> = BTreeSet::new();
        while !pendientes.is_empty() {
            // Los encargos se piden en orden, porque la escolta depende del
            // paso ya reservado del protegido.
            let mut encargos: Vec<(usize, Encargo)> = pendientes
                .iter()
                .map(|&i| (i, self.encargo(i, &hechos, mapas, tactica.as_ref())))
                .collect();
            encargos.sort_by_key(|(i, e)| (e.clase(), e.opciones(), self.fichas[*i].id));
            let clase = encargos[0].1.clase();
            r.nueva_clase();
            let de_la_clase: Vec<(usize, Encargo)> = encargos
                .into_iter()
                .filter(|(_, e)| e.clase() == clase)
                .collect();
            for (i, encargo) in &de_la_clase {
                if Self::flexible(encargo) {
                    flexibles.insert(*i);
                }
                pendientes.retain(|j| j != i);
            }
            for (i, encargo) in &de_la_clase {
                let (intento, estado) =
                    self.decidir(*i, encargo.clone(), &r, &mut tactica, mapas, reparto);
                self.asentar(*i, intento, estado, &mut r, &mut hechos, reparto);
            }
            // Quien reservó un paso al lugar de alguien que después decidió
            // quedarse vuelve a decidir, sabiéndolo; hasta que ningún paso
            // reservado dé contra uno que se queda.
            for _ in 0..miembros.len() {
                let chocan: Vec<usize> = flexibles
                    .iter()
                    .copied()
                    .filter(|i| {
                        matches!(
                            reparto.intentos.get(i),
                            Some(Intento::Mover(q))
                            | Some(Intento::Trepar(q))
                            | Some(Intento::Nadar(q))
                            | Some(Intento::Ventana(q)) if r.quietos.contains(q)
                        )
                    })
                    .collect();
                if chocan.is_empty() {
                    break;
                }
                for i in chocan {
                    if let Some(
                        Intento::Mover(q)
                        | Intento::Trepar(q)
                        | Intento::Nadar(q)
                        | Intento::Ventana(q),
                    ) = reparto.intentos.get(&i).copied()
                    {
                        r.reservadas.remove(&q);
                        r.pasos.remove(&self.fichas[i].posicion);
                    }
                    if let Some(d) = reparto.tomados.remove(&self.fichas[i].id) {
                        r.elegidas.remove(&d);
                    }
                    let encargo = self.encargo(i, &hechos, mapas, tactica.as_ref());
                    let (intento, estado) =
                        self.decidir(i, encargo, &r, &mut tactica, mapas, reparto);
                    self.asentar(i, intento, estado, &mut r, &mut hechos, reparto);
                }
            }
        }
    }

    /// Si el encargo va a algún lado por un camino que podría cambiar (no la
    /// rutina, cuyos choques resuelven las reglas).
    fn flexible(encargo: &Encargo) -> bool {
        match encargo {
            Encargo::Ir { .. } | Encargo::Tactico { .. } => true,
            Encargo::Pasos { clase, .. } => *clase != Clase::Rutina,
            Encargo::Accion(_) | Encargo::Paso(_) => false,
        }
    }

    /// El intento de la ficha `i` para su encargo, con lo ya repartido.
    #[allow(clippy::too_many_arguments)]
    /// El intento de un encargo. Quien se queda en su lugar con un arma a
    /// distancia, tira (contrato 23, §7): es lo que hace quedarse con ella.
    fn decidir(
        &self,
        i: usize,
        encargo: Encargo,
        r: &Reservas,
        tactica: &mut Option<Tactica>,
        mapas: &Mapas,
        reparto: &mut Reparto,
    ) -> (Intento, EstadoEncargo) {
        let (intento, estado) = self.decidir_encargo(i, encargo, r, tactica, mapas, reparto);
        let se_queda = match intento {
            Intento::Esperar => true,
            Intento::Mover(p) => p == self.fichas[i].posicion,
            _ => false,
        };
        match self.tiro_desde_el_lugar(i).filter(|_| se_queda) {
            Some(tiro) => (tiro, estado),
            None => (intento, estado),
        }
    }

    fn decidir_encargo(
        &self,
        i: usize,
        encargo: Encargo,
        r: &Reservas,
        tactica: &mut Option<Tactica>,
        mapas: &Mapas,
        reparto: &mut Reparto,
    ) -> (Intento, EstadoEncargo) {
        let f = &self.fichas[i];
        let clase = encargo.clase();
        match encargo {
            Encargo::Accion(intento) => (intento, EstadoEncargo::Asignado),
            Encargo::Ir {
                casillas, respaldo, ..
            } => self.ir(i, clase, &casillas, respaldo, r, mapas, reparto),
            Encargo::Pasos {
                clase: clase_pasos,
                opciones,
                respaldo,
            } => {
                // Un paso suelto no es una meta: no se mete en uno
                // reservado ni en el lugar de quien se queda (cruzarse para
                // pasar está bien). En la rutina solo se respetan los pasos
                // de las clases de más prioridad: entre los que siguen su
                // ronda, los choques los resuelven las reglas.
                let rutina = clase_pasos == Clase::Rutina;
                let reservada = |q: Posicion| {
                    if rutina {
                        r.previas.contains(&q)
                    } else {
                        r.reservadas.contains(&q) || r.quietos.contains(&q)
                    }
                };
                let ocupada = |q: Posicion| {
                    !rutina
                        && !r.se_va(q)
                        && self
                            .fichas
                            .iter()
                            .any(|o| o.id != f.id && o.puede_actuar() && o.posicion == q)
                };
                // De los libres, el que menos lo expone y, a igualdad, el
                // preferido; quedarse también es una opción: si todos lo
                // exponen más que donde está, no da el paso. Colgado de una
                // pared no: ahí no se espera (contrato 20, §8).
                let costo = self.costo_de_exponerse(i, mapas).filter(|_| !rutina);
                let expone = |q: Posicion| costo.as_ref().map_or(0, |c| c(q));
                let aqui = expone(f.posicion);
                let colgado =
                    !self.suelo(f.posicion) && super::mundo::terreno::en_pared(self, f.posicion);
                match opciones
                    .iter()
                    .enumerate()
                    .filter(|&(_, &q)| !reservada(q) && !ocupada(q))
                    .map(|(k, &q)| ((expone(q), k), q))
                    .min()
                {
                    Some(((e, _), q)) if e == 0 || e < aqui || colgado => {
                        (self.intento_hacia_ficha(i, q), EstadoEncargo::Asignado)
                    }
                    _ => (respaldo, EstadoEncargo::EnEspera),
                }
            }
            Encargo::Paso(m) => {
                let intento = self
                    .atacar_al_alcance(i)
                    .or_else(|| m.siguiente().map(|q| self.intento_hacia_ficha(i, q)))
                    .unwrap_or(Intento::Esperar);
                reparto.movimientos.insert(f.id, m);
                (intento, EstadoEncargo::Asignado)
            }
            Encargo::Tactico {
                destinos,
                riesgo,
                respaldo,
                a_mano,
                ..
            } => {
                let Some(t) = tactica.as_mut() else {
                    return (
                        a_mano.or(respaldo).unwrap_or(Intento::Esperar),
                        EstadoEncargo::SinRuta,
                    );
                };
                let (m, intento, estado) = self.ir_tactico(
                    i,
                    &destinos,
                    riesgo,
                    respaldo.unwrap_or(Intento::Esperar),
                    t,
                    r,
                    mapas,
                );
                // Sin ruta táctica, quien acomete combate como puede.
                let (intento, estado) = match (estado, respaldo) {
                    (EstadoEncargo::SinRuta, None) => match self.encargo_combatir(i, mapas) {
                        Encargo::Accion(x) => (x, EstadoEncargo::Asignado),
                        Encargo::Ir {
                            clase,
                            casillas,
                            respaldo,
                        } => self.ir(i, clase, &casillas, respaldo, r, mapas, reparto),
                        _ => (intento, estado),
                    },
                    _ => (intento, estado),
                };
                if let Some(m) = m {
                    reparto.movimientos.insert(f.id, m);
                }
                match a_mano {
                    Some(golpe) => (golpe, EstadoEncargo::Asignado),
                    None => (intento, estado),
                }
            }
        }
    }

    /// Anota lo decidido: se reserva el paso de quien se mueve; el lugar de
    /// quien se queda tapa solo un primer paso.
    fn asentar(
        &self,
        i: usize,
        intento: Intento,
        estado: EstadoEncargo,
        r: &mut Reservas,
        hechos: &mut BTreeMap<IdFicha, Posicion>,
        reparto: &mut Reparto,
    ) {
        let f = &self.fichas[i];
        let destino = match intento {
            Intento::Mover(q) | Intento::Trepar(q) | Intento::Nadar(q) | Intento::Ventana(q) => {
                r.pasos.insert(f.posicion, q);
                r.reservadas.insert(q);
                q
            }
            // Un civil quieto no tapa: se lo cruza cambiándose de lugar.
            _ => {
                if !f.presente {
                    r.quietos.insert(f.posicion);
                }
                f.posicion
            }
        };
        if let Some(meta) = self.meta_elegida(i, &intento) {
            r.metas.insert(meta);
        }
        if let Some(d) = reparto.tomados.get(&f.id) {
            r.elegidas.insert(*d);
        }
        hechos.insert(f.id, destino);
        reparto.intentos.insert(i, intento);
        reparto.estados.insert(f.id, estado);
    }

    /// La ruta táctica de un encargo, con lo que le cuesta exponerse si se
    /// cuida. Con `V = 1`, si el primer paso pisa uno reservado o se cruza
    /// con un compañero, se busca un desvío solo para ese paso; si no hay,
    /// espera.
    #[allow(clippy::too_many_arguments)]
    fn ir_tactico(
        &self,
        i: usize,
        destinos: &Destinos,
        riesgo: u32,
        respaldo: Intento,
        t: &Tactica,
        r: &Reservas,
        mapas: &Mapas,
    ) -> (Option<Movimiento>, Intento, EstadoEncargo) {
        let f = &self.fichas[i];
        let ev = &t.evaluador;
        let costo = self.costo_de_exponerse(i, mapas);
        // Los caminos prefieren ir por donde no les tiran (contrato 23,
        // §10.8, punto 6).
        let con_tiros = |q: Posicion| {
            costo.as_ref().map_or(0, |c| c(q)) + if ev.le_tiran_en(q) { PESO_TIRO } else { 0 }
        };
        let exponerse: Exponerse = if ev.hay_tiros() {
            Some(&con_tiros)
        } else {
            costo.as_ref().map(|c| c as &dyn Fn(Posicion) -> u32)
        };
        let ruta = |rodear: &BTreeSet<Posicion>| -> Option<Movimiento> {
            match destinos {
                Destinos::Fijas { casillas, .. } => {
                    ev.movimiento(f.id, casillas, riesgo, &t.amenaza, rodear, exponerse)
                }
                Destinos::Ataque => {
                    let casilla = t.puestos.get(&f.id)?.casilla;
                    ev.movimiento(f.id, &[casilla], riesgo, &t.amenaza, rodear, exponerse)
                }
            }
        };
        let rodear = match destinos {
            Destinos::Fijas { rodear: true, .. } => t.en_su_lugar.clone(),
            _ => BTreeSet::new(),
        };
        let Some(mut m) = ruta(&rodear) else {
            return (None, respaldo, EstadoEncargo::SinRuta);
        };
        // Un primer paso tapado se desvía.
        let choca = |q: Posicion| r.tapa(f.posicion, q);
        if let Some(&q) = m.ruta.first()
            && choca(q)
        {
            let mut desvio = rodear.clone();
            desvio.insert(q);
            match ruta(&desvio).filter(|d| d.ruta.first().is_none_or(|&r| !choca(r))) {
                Some(d) => m = d,
                None => return (Some(m), Intento::Esperar, EstadoEncargo::EnEspera),
            }
        }
        // Ocupada por quien se queda (quien ya reservó su paso, se va). Con
        // un civil se cambian de lugar (diseño de la carga, 4.10).
        let ocupada = |q: Posicion| {
            !r.se_va(q)
                && self
                    .fichas
                    .iter()
                    .any(|o| o.id != f.id && o.puede_actuar() && !o.presente && o.posicion == q)
        };
        let intento = match m.siguiente() {
            Some(q) if !ocupada(q) => self.intento_hacia_ficha(i, q),
            Some(_) => return (Some(m), Intento::Esperar, EstadoEncargo::EnEspera),
            None => Intento::Esperar,
        };
        (Some(m), intento, EstadoEncargo::Asignado)
    }

    /// Quien corre en una carrera sigue el camino calculado al lanzarse
    /// (diseño de la carga, 4.10, punto 3): solo se mira si la casilla
    /// siguiente está tapada. Con un civil se cambian de lugar; si la tapa
    /// otro, espera un pulso, y si sigue tapada (o se salió del camino),
    /// busca un camino nuevo, solo él (`None`).
    fn seguir_camino(&self, i: usize) -> Option<Intento> {
        let f = &self.fichas[i];
        if !self.en_carrera(f.id) {
            return None;
        }
        let camino = self.direccion.carrera.as_ref()?.caminos.get(&f.id)?;
        let desde = match camino.iter().rposition(|q| *q == f.posicion) {
            Some(k) => k + 1,
            None if camino
                .first()
                .is_some_and(|q| distancia(*q, f.posicion) <= 1) =>
            {
                0
            }
            None => return None,
        };
        let Some(&q) = camino[desde..].iter().find(|q| **q != f.posicion) else {
            return Some(Intento::Esperar);
        };
        let tapada = self
            .fichas
            .iter()
            .any(|o| o.id != f.id && o.puede_actuar() && !o.presente && o.posicion == q);
        if !tapada {
            return Some(Intento::Mover(q));
        }
        let espero = self.direccion.previas.get(&f.id) == Some(&f.posicion);
        (!espero).then_some(Intento::Esperar)
    }

    /// La meta tomada es el lugar de quien ya llegó y se queda: evita que
    /// otro lo elija como lugar final. El paso de quien se mueve se reserva
    /// aparte; la salida se comparte, porque quien llega se va.
    fn meta_elegida(&self, i: usize, intento: &Intento) -> Option<Posicion> {
        let q = self.fichas[i].posicion;
        (*intento == Intento::Esperar && q != self.entrada).then_some(q)
    }

    /// La mejor casilla aceptable a la que se llega sin pisar un paso
    /// reservado ni cruzarse; de ella, el primer paso. Nadie elige una que
    /// ya eligió otro en el pulso, y a igual preferencia se sostiene la que
    /// eligió en el pulso anterior: con casillas parejas, quien elige por
    /// cercanía las cambia con un compañero a medida que se mueven y ninguno
    /// llega. Quien se cuida no elige quedar donde lo alcanzan varios rivales
    /// (salvo que ya esté ahí), y su camino cuesta lo que lo expone: el
    /// primer paso ya sale de un camino que evita pararse donde lo alcanzan.
    #[allow(clippy::too_many_arguments)]
    fn ir(
        &self,
        i: usize,
        clase: Clase,
        casillas: &BTreeMap<Posicion, u32>,
        respaldo: Intento,
        r: &Reservas,
        mapas: &Mapas,
        reparto: &mut Reparto,
    ) -> (Intento, EstadoEncargo) {
        let f = &self.fichas[i];
        let costo = self.costo_de_exponerse(i, mapas);
        let expuesta =
            |p: Posicion| costo.is_some() && p != f.posicion && self.expuesta(i, p, mapas);
        // Ocupada por quien se queda (quien ya reservó su paso, se va).
        let ocupada = |q: Posicion| {
            !r.se_va(q)
                && self
                    .fichas
                    .iter()
                    .any(|o| o.id != f.id && o.puede_actuar() && o.posicion == q)
        };
        let previa = self
            .direccion
            .destinos
            .get(&f.id)
            .copied()
            .filter(|d| casillas.contains_key(d));
        let otra = |p: Posicion| u8::from(previa.is_some_and(|d| d != p));
        // Quedarse ya es aceptable.
        let aqui = casillas.get(&f.posicion).copied();
        type Clave = (u32, u8, u32, Posicion);
        let mut mejor: Option<(Clave, Posicion)> = aqui
            .filter(|_| !r.metas.contains(&f.posicion))
            .map(|pref| ((pref, otra(f.posicion), 0, f.posicion), f.posicion));
        let mut alguna = aqui.is_some();
        let tope = casillas.values().copied().min().unwrap_or(0);
        let mut previa_vista = previa.is_none_or(|d| d == f.posicion);
        let visitar = |p: Posicion, coste: u32, primero: Posicion| {
            // Ya tiene una de las preferidas, la más cercana (o la que
            // sostiene).
            if mejor.is_some_and(|((pref, o, _, _), _)| pref <= tope && (o == 0 || previa_vista)) {
                return true;
            }
            let Some(&pref) = casillas.get(&p) else {
                return false;
            };
            alguna = true;
            previa_vista |= previa == Some(p);
            if r.metas.contains(&p)
                || r.elegidas.contains(&p)
                || ocupada(p)
                || r.tapa(f.posicion, primero)
                || expuesta(p)
            {
                return false;
            }
            let clave = (pref, otra(p), coste, p);
            if mejor.is_none_or(|(m, _)| clave < m) {
                mejor = Some((clave, primero));
            }
            false
        };
        match &costo {
            Some(c) => self.recorrer_rutas_con(i, |q| Some(c(q)), visitar),
            None => self.recorrer_rutas(i, visitar),
        }
        match mejor {
            Some(((.., destino), q)) => {
                reparto.destinos.insert(f.id, destino);
                if clase.toma_lugar() {
                    reparto.tomados.insert(f.id, destino);
                } else {
                    reparto.tomados.remove(&f.id);
                }
                let intento = if q == f.posicion {
                    Intento::Esperar
                } else {
                    self.intento_hacia_ficha(i, q)
                };
                (intento, EstadoEncargo::Asignado)
            }
            None => {
                // Quien espera porque por ahora no puede avanzar sigue
                // comprometido con su destino; lo pierde si ya no hay ruta.
                reparto.tomados.remove(&f.id);
                let estado = if alguna {
                    if let Some(d) = previa {
                        reparto.destinos.insert(f.id, d);
                    }
                    EstadoEncargo::EnEspera
                } else {
                    reparto.destinos.remove(&f.id);
                    EstadoEncargo::SinRuta
                };
                (respaldo, estado)
            }
        }
    }

    /// El encargo de la ficha `i`, según su maniobra. `hechos` son los pasos
    /// ya reservados en el pulso.
    fn encargo(
        &self,
        i: usize,
        hechos: &BTreeMap<IdFicha, Posicion>,
        mapas: &Mapas,
        tactica: Option<&Tactica>,
    ) -> Encargo {
        let f = &self.fichas[i];
        let Some((plan, papel)) = self.papel_de(i) else {
            return Encargo::Accion(Intento::Esperar);
        };
        // La puerta que está abriendo o cerrando, la termina.
        if let Some((plan_puerta, puerta, estado)) = self.interacciones_puerta.get(&f.id)
            && self.direccion(f.id).is_some_and(|d| d.plan == *plan_puerta)
        {
            return Encargo::Accion(match estado {
                EstadoPuerta::Abierta => Intento::Abrir(*puerta),
                EstadoPuerta::Cerrada => Intento::Cerrar(*puerta),
            });
        }
        // Cargar a alguien solo tiene sentido en un papel que lo lleva.
        if self.cargando(f.id) && !matches!(papel, Papel::Portador(_) | Papel::Evacuado) {
            return Encargo::Accion(Intento::Soltar);
        }
        let tipo = self
            .direccion(f.id)
            .filter(|d| d.plan == plan)
            .and_then(|d| self.comportamiento(d.id))
            .map(|b| b.tipo);
        let papel = Some(papel);
        // La reacción: quien combate (no el protegido) devuelve el golpe que
        // recibió sin devolver, antes de cumplir su encargo.
        if tipo.is_some_and(TipoComportamiento::es_combate)
            && papel != Some(Papel::Evacuado)
            && self.direccion.por_devolver.contains(&f.id)
            && let Some(golpe) = self.atacar_al_alcance(i)
        {
            return Encargo::Accion(golpe);
        }
        let evacua = matches!(papel, Some(Papel::Evacuado | Papel::Portador(_)))
            && matches!(tipo, Some(TipoComportamiento::Evacuar) | None);
        match (tipo, papel) {
            (Some(TipoComportamiento::Escoltar), Some(Papel::Escolta { .. })) => {
                self.encargo_escolta(i, hechos, mapas)
            }
            (Some(TipoComportamiento::Escoltar), _) => self.encargo_evacuar(i, mapas),
            _ if evacua && f.aliado => self.encargo_evacuar(i, mapas),
            (_, Some(Papel::Ingreso(camino))) => self.encargo_camino(i, plan, camino),
            (_, Some(Papel::Espera)) => Encargo::Accion(Intento::Esperar),
            (_, Some(Papel::Vigia)) => self.encargo_rutina(i),
            (_, Some(Papel::Huida)) => self.encargo_huida(i, mapas),
            (_, Some(Papel::Avisar(c))) => match self.ficha(c) {
                Some(c) => Encargo::Ir {
                    clase: Clase::Buscar,
                    casillas: Self::junto_a(mapas.de(f.aliado), c.posicion, 0),
                    respaldo: Intento::Esperar,
                },
                None => Encargo::Accion(Intento::Esperar),
            },
            (_, Some(Papel::Apostado { centro })) => Encargo::Ir {
                clase: Clase::Linea,
                casillas: Self::cerca_de(centro, self.casillas_del_puesto(centro)),
                respaldo: Intento::Esperar,
            },
            (_, Some(Papel::Arrime { casilla, .. })) => Encargo::Ir {
                clase: Clase::Linea,
                casillas: BTreeMap::from([(casilla, 0)]),
                respaldo: Intento::Esperar,
            },
            (_, Some(Papel::Acecho { blanco })) => {
                let Some(j) = self.indice_de(blanco).filter(|&j| self.fichas[j].pelea()) else {
                    return Encargo::Accion(Intento::Esperar);
                };
                let b = self.fichas[j].posicion;
                if self.alcanza(&self.fichas, i, j) {
                    return Encargo::Accion(self.atacar(i, j));
                }
                Encargo::Ir {
                    clase: Clase::Acometer,
                    casillas: Self::cerca_de(b, self.casillas_alrededor(b, |_| true)),
                    respaldo: Intento::Esperar,
                }
            }
            (_, Some(Papel::Recuperador)) => self.encargo_recuperar(i, mapas),
            (_, Some(Papel::AlObjetivo)) => self.encargo_al_objetivo(i),
            (_, Some(Papel::Retener { blanco })) => match self.golpe_de_pelea(i) {
                Some(golpe) => Encargo::Accion(golpe),
                None => match self.ficha(blanco).filter(|b| b.pelea()) {
                    Some(b) => Encargo::Ir {
                        clase: Clase::Acometer,
                        casillas: Self::junto_a(mapas.de(f.aliado), b.posicion, 0),
                        respaldo: Intento::Esperar,
                    },
                    None => self.encargo_combatir(i, mapas),
                },
            },
            (_, Some(papel)) => self.encargo_combate(i, papel, tactica, mapas),
            _ => Encargo::Accion(Intento::Esperar),
        }
    }

    /// Las de combate y los pasos en guardia: golpear a mano, o ir por la
    /// ruta táctica a su lugar en la línea, su casilla de ataque o el caído.
    fn encargo_combate(
        &self,
        i: usize,
        papel: Papel,
        tactica: Option<&Tactica>,
        mapas: &Mapas,
    ) -> Encargo {
        let f = &self.fichas[i];
        let en_contacto = self.atacar_al_alcance(i);
        let combate = self
            .direccion(f.id)
            .and_then(|d| self.comportamiento(d.id))
            .is_some_and(|b| b.tipo.es_combate());
        if !combate {
            // Pasos en guardia del bando.
            if let Some(&paso) = tactica.and_then(|t| t.guardia.get(&f.id)) {
                return Encargo::Paso(Movimiento {
                    desde: f.posicion,
                    destino: paso,
                    ruta: if paso == f.posicion {
                        vec![]
                    } else {
                        vec![paso]
                    },
                });
            }
        }
        let tactico = |clase, destinos, riesgo, respaldo| Encargo::Tactico {
            clase,
            destinos,
            riesgo,
            respaldo,
            a_mano: None,
        };
        let con_golpe = |e: Encargo, golpe: Option<Intento>| match e {
            Encargo::Tactico {
                clase,
                destinos,
                riesgo,
                respaldo,
                ..
            } => Encargo::Tactico {
                clase,
                destinos,
                riesgo,
                respaldo,
                a_mano: golpe,
            },
            otro => otro,
        };
        match papel {
            Papel::Linea(q) => con_golpe(
                tactico(
                    Clase::Linea,
                    Destinos::Fijas {
                        casillas: vec![q],
                        rodear: true,
                    },
                    RIESGO_REPLIEGUE,
                    Some(Intento::Esperar),
                ),
                en_contacto,
            ),
            Papel::Asalto { jefe } => {
                let Some(j) = self.indice_de(jefe).filter(|&j| self.fichas[j].pelea()) else {
                    return self.encargo_combatir(i, mapas);
                };
                if self.alcanza(&self.fichas, i, j) && en_contacto.is_some() {
                    return Encargo::Accion(self.atacar(i, j));
                }
                con_golpe(
                    tactico(Clase::Acometer, Destinos::Ataque, 0, Some(Intento::Esperar)),
                    en_contacto,
                )
            }
            // Arrimándose (4.12): trabado, pelea; en su casilla, espera a los
            // demás; si no, va hacia ella.
            Papel::Arrime { casilla, .. } => match self.golpe_de_pelea(i) {
                Some(golpe) if self.trabado(f.id) => Encargo::Accion(golpe),
                _ if f.posicion == casilla => Encargo::Accion(Intento::Esperar),
                _ => tactico(
                    Clase::Linea,
                    Destinos::Fijas {
                        casillas: vec![casilla],
                        rodear: true,
                    },
                    0,
                    Some(Intento::Esperar),
                ),
            },
            // Trabado, se queda peleando; libre, va a su puesto.
            Papel::Carga { .. } | Papel::Pelea => match self.golpe_de_pelea(i) {
                Some(golpe) => Encargo::Accion(golpe),
                None if self.trabado(f.id) => self.encargo_combatir(i, mapas),
                None => self
                    .seguir_camino(i)
                    .map(Encargo::Accion)
                    .unwrap_or_else(|| tactico(Clase::Acometer, Destinos::Ataque, 0, None)),
            },
            // Sin rivales a la vista, quien explora sigue explorando; si no
            // queda nada por explorar, va por el objetivo o combate.
            Papel::Explorador => self.encargo_explorar(i, mapas).unwrap_or_else(|| {
                let rescate = self.plan_vigente(f).is_some_and(|p| {
                    matches!(
                        p.proposito,
                        PropositoPlan::Rescatar | PropositoPlan::Recuperar
                    )
                });
                if rescate && f.aliado {
                    self.encargo_recuperar(i, mapas)
                } else {
                    self.encargo_combatir(i, mapas)
                }
            }),
            _ => self.encargo_combatir(i, mapas),
        }
    }

    /// La rutina de quien vigila sin saber del grupo: su próximo paso.
    fn encargo_rutina(&self, i: usize) -> Encargo {
        match self.intento_vigia(i) {
            Some(Intento::Mover(q)) => Encargo::Pasos {
                clase: Clase::Rutina,
                opciones: vec![q],
                respaldo: Intento::Esperar,
            },
            otro => Encargo::Accion(otro.unwrap_or(Intento::Esperar)),
        }
    }

    /// Huir: en el borde, irse; si no, cuesta abajo por el campo de salida.
    /// Entre los pasos que acercan al borde, primero el que más se aleja del
    /// rival (o, si no se lo ve, de por donde vino). Sin paso que baje, el
    /// borde libre más cercano.
    fn encargo_huida(&self, i: usize, mapas: &Mapas) -> Encargo {
        let f = &self.fichas[i];
        if self.borde(f.posicion) {
            return Encargo::Accion(Intento::Huir);
        }
        let en_contacto = self.atacar_al_alcance(i).unwrap_or(Intento::Esperar);
        let mapa = mapas.de(f.aliado);
        let mut opciones: Vec<Posicion> = vec![];
        if let Some(campo) = self.campo_salida(f.id)
            && let Some(vista) = self.perspectiva_de(f.id)
        {
            let aqui = campo.distancia(f.posicion);
            let mut bajan: Vec<_> = vista
                .pasos(f.posicion)
                .iter()
                .map(|&(b, _)| b)
                .filter(|&b| campo.distancia(b) < aqui)
                .map(|b| {
                    (
                        (
                            std::cmp::Reverse(mapa.llegada_rival(b).unwrap_or(u8::MAX)),
                            std::cmp::Reverse(self.lejos_de_las_entradas(f.aliado, b)),
                            campo.distancia(b),
                            b,
                        ),
                        b,
                    )
                })
                .collect();
            bajan.sort();
            opciones = bajan.into_iter().map(|(_, b)| b).collect();
        }
        let libre = |p: Posicion| {
            !self
                .fichas
                .iter()
                .any(|o| o.id != f.id && o.puede_actuar() && o.posicion == p)
        };
        if !opciones.iter().any(|&b| libre(b)) {
            // Tapado: hacia el borde libre más cercano.
            return Encargo::Accion(
                self.ruta_hacia(i, |p| self.borde(p) && libre(p))
                    .map(|(_, _, primero)| self.intento_hacia_ficha(i, primero))
                    .unwrap_or(en_contacto),
            );
        }
        Encargo::Pasos {
            clase: Clase::Buscar,
            opciones,
            respaldo: en_contacto,
        }
    }

    /// Las casillas de un puesto con su preferencia: más cerca del centro,
    /// mejor. Las que están a la misma distancia empatan: las reparte la
    /// llegada de cada uno y quien ya iba a una la sostiene.
    fn cerca_de(centro: Posicion, casillas: Vec<Posicion>) -> BTreeMap<Posicion, u32> {
        casillas
            .into_iter()
            .map(|q| (q, u32::from(distancia(q, centro))))
            .collect()
    }

    /// Explorar: a las casillas de frontera de la zona de su equipo (ver
    /// `Encuentro::busqueda`). Quien ya iba a una la sostiene (el
    /// compromiso del reparto). `None` si no queda nada por explorar.
    fn encargo_explorar(&self, i: usize, mapas: &Mapas) -> Option<Encargo> {
        let f = &self.fichas[i];
        if self.objetivo_conocido() || !f.aliado {
            return None;
        }
        let casillas: BTreeMap<Posicion, u32> = mapas
            .busqueda()
            .get(&f.id)?
            .iter()
            .filter(|&(&p, _)| p != f.posicion)
            .map(|(&p, &c)| (p, c))
            .collect();
        (!casillas.is_empty()).then_some(Encargo::Ir {
            clase: Clase::Buscar,
            casillas,
            respaldo: Intento::Esperar,
        })
    }

    /// Ir al objetivo: liberarlo o tomarlo al llegar; en el camino, golpear
    /// a quien quede pegado.
    fn encargo_recuperar(&self, i: usize, mapas: &Mapas) -> Encargo {
        let f = &self.fichas[i];
        let posicion = match (&self.botin, self.indice_objetivo()) {
            (Some(b), _) => b.posicion,
            (None, Some(j)) => self.fichas[j].posicion,
            (None, None) => return Encargo::Accion(Intento::Esperar),
        };
        if self.contacto(f.posicion, posicion) {
            return Encargo::Accion(if self.botin.is_some() {
                Intento::TomarObjeto
            } else {
                Intento::Liberar
            });
        }
        if let Some(golpe) = self.atacar_al_alcance(i) {
            return Encargo::Accion(golpe);
        }
        Encargo::Ir {
            clase: Clase::Buscar,
            casillas: Self::junto_a(mapas.de(f.aliado), posicion, 0),
            respaldo: Intento::Esperar,
        }
    }

    /// «Por el objetivo», quien va: al llegar, lo toma o lo libera; si no,
    /// da el primer paso del camino con menos ataques de oportunidad. No se
    /// queda a pelear con quien tenga pegado.
    fn encargo_al_objetivo(&self, i: usize) -> Encargo {
        let f = &self.fichas[i];
        let Some(lugar) = self.lugar_del_objetivo() else {
            return Encargo::Accion(Intento::Esperar);
        };
        // A quien vinieron a matar, lo golpean primero, en cuanto le llegan;
        // tomar y liberar siguen pidiendo el contacto.
        if self.mision_de_matar() {
            if let Some(j) = self.indice_objetivo()
                && self.alcanza(&self.fichas, i, j)
            {
                return Encargo::Accion(self.atacar(i, j));
            }
        } else if self.contacto(f.posicion, lugar) {
            return Encargo::Accion(if self.botin.is_some() {
                Intento::TomarObjeto
            } else {
                Intento::Liberar
            });
        }
        match self.camino_al_objetivo(i) {
            Some((_, _, primero)) => Encargo::Pasos {
                clase: Clase::Buscar,
                opciones: vec![primero],
                respaldo: Intento::Esperar,
            },
            None => Encargo::Accion(Intento::Esperar),
        }
    }

    /// Combatir: golpear al rival más cercano a la vista si está a mano; si
    /// no, ir junto a él. Sin nadie a la vista, el grupo explora.
    fn encargo_combatir(&self, i: usize, mapas: &Mapas) -> Encargo {
        let f = &self.fichas[i];
        let Some(j) = self.blanco_de_combate(i) else {
            return self
                .encargo_explorar(i, mapas)
                .unwrap_or(Encargo::Accion(Intento::Esperar));
        };
        let blanco = self.fichas[j].posicion;
        if self.alcanza(&self.fichas, i, j) {
            return Encargo::Accion(self.atacar(i, j));
        }
        Encargo::Ir {
            clase: Clase::Acometer,
            casillas: Self::junto_a(mapas.de(f.aliado), blanco, 0),
            respaldo: Intento::Esperar,
        }
    }

    /// Evacuar: recoger al caído que le dio el reparto de manos, o ir a la
    /// salida y salir. Quien no tiene a quién llevar mientras otro va por un
    /// caído espera junto a la salida, sin ocuparla.
    /// Por el camino de infiltración elegido (contrato 20, §11.10): cada uno
    /// a la casilla más adelantada de la cadena a la que llega. Si cruza una
    /// puerta con llave, el que abre va al pie y la fuerza o la derriba; los
    /// demás esperan detrás, porque para ellos la puerta es una pared.
    fn encargo_camino(&self, i: usize, plan: IdPlan, camino: IdCamino) -> Encargo {
        let f = &self.fichas[i];
        let Some(c) = self.camino(camino) else {
            return Encargo::Accion(Intento::Esperar);
        };
        let abre = self
            .direccion
            .planes
            .iter()
            .find(|p| p.id == plan)
            .and_then(|p| p.ingreso.abre);
        // La puerta con llave de la cadena y su pie, la casilla de antes.
        let cerrada = self.con_llave(c).and_then(|puerta| {
            let en = self.posicion_recordada(puerta)?;
            let k = c
                .casillas
                .iter()
                .position(|q| q.x == en.x && q.y == en.y && q.z.abs_diff(en.z) < 2)?;
            Some((puerta, en, k.saturating_sub(1)))
        });
        if let Some((puerta, en, pie)) = cerrada {
            if abre == Some(f.id) {
                if self.contacto(f.posicion, en) {
                    return Encargo::Accion(if f.cerrajero && f.fallos_forzando < MAX_FALLOS {
                        Intento::Forzar(puerta)
                    } else {
                        Intento::Derribar(puerta)
                    });
                }
                return Encargo::Ir {
                    clase: Clase::Buscar,
                    casillas: BTreeMap::from([(c.casillas[pie], 0)]),
                    respaldo: Intento::Esperar,
                };
            }
        }
        // Los demás, hasta antes del pie mientras la puerta siga cerrada: el
        // pie es del que abre.
        let hasta = cerrada.map_or(c.casillas.len(), |(.., pie)| pie);
        Encargo::Ir {
            clase: Clase::Buscar,
            casillas: c.casillas[..hasta]
                .iter()
                .enumerate()
                .map(|(k, q)| (*q, (hasta - k) as u32))
                .collect(),
            respaldo: Intento::Esperar,
        }
    }

    fn encargo_evacuar(&self, i: usize, mapas: &Mapas) -> Encargo {
        let f = &self.fichas[i];
        let respaldo = self.atacar_al_alcance(i).unwrap_or(Intento::Esperar);
        // Un caído al que no se llega sin pararse donde alcanzan varios
        // rivales se deja: quien evacúa sale. El camino no pisa ninguna
        // casilla así.
        let a_salvo = |p: Posicion| {
            if self.contacto(f.posicion, p) {
                return true;
            }
            let junto: Vec<Posicion> = mapas.de(true).contactos(p).into_iter().collect();
            let libre = |q: Posicion| (!self.expuesta(i, q, mapas)).then_some(0);
            self.ruta_hacia_con(i, libre, |q| junto.contains(&q))
                .is_some()
        };
        if !self.cargando(f.id)
            && let Some((j, herido)) = self
                .fichas
                .iter()
                .enumerate()
                .filter(|(_, p)| {
                    p.aliado
                        && !p.cautivo
                        && p.golpes == 2
                        && !p.salio
                        && p.transportado_por.is_none()
                        && self
                            .direccion(f.id)
                            .is_some_and(|d| matches!(d.papel, Papel::Portador(id) if id == p.id))
                        && a_salvo(p.posicion)
                })
                .min_by_key(|(_, p)| distancia(f.posicion, p.posicion))
        {
            if self.contacto(f.posicion, herido.posicion) {
                return Encargo::Accion(Intento::Recoger(j));
            }
            let casillas = Self::junto_a(mapas.de(true), herido.posicion, 0);
            if !casillas.is_empty() {
                return Encargo::Ir {
                    clase: Clase::Sacar,
                    casillas,
                    respaldo,
                };
            }
        }
        let saca = self.cargando(f.id) || self.protegido().is_some_and(|(p, _)| p == f.id);
        // Espera si otro va por un caído que nadie lleva todavía.
        let espera = !saca
            && self.fichas.iter().any(|g| {
                g.id != f.id
                    && g.aliado
                    && g.puede_actuar()
                    && self.direccion(g.id).is_some_and(|d| {
                        matches!(d.papel, Papel::Portador(c)
                            if self.ficha(c).is_some_and(|h| h.transportado_por.is_none()))
                    })
            });
        if espera {
            let mut casillas = Self::junto_a(mapas.de(true), self.entrada, 0);
            casillas.remove(&self.entrada);
            if casillas.contains_key(&f.posicion) {
                return Encargo::Accion(respaldo);
            }
            if !casillas.is_empty() {
                return Encargo::Ir {
                    clase: Clase::Buscar,
                    casillas,
                    respaldo,
                };
            }
        }
        if f.posicion == self.entrada {
            return Encargo::Accion(Intento::Salir);
        }
        Encargo::Ir {
            clase: if saca { Clase::Sacar } else { Clase::Buscar },
            casillas: BTreeMap::from([(self.entrada, 0)]),
            respaldo,
        }
    }

    /// Las casillas transitables en contacto con `p`, con preferencia `pref`.
    fn junto_a(mapa: &MapaPeligro, p: Posicion, pref: u32) -> BTreeMap<Posicion, u32> {
        mapa.contactos(p).into_iter().map(|q| (q, pref)).collect()
    }

    /// Escolta: devuelve el golpe recibido; si no, va junto al protegido y,
    /// a su lado, a una casilla junto a su próximo paso, del lado de donde
    /// vienen los rivales, sin pisar la salida ni su paso.
    fn encargo_escolta(
        &self,
        i: usize,
        hechos: &BTreeMap<IdFicha, Posicion>,
        mapas: &Mapas,
    ) -> Encargo {
        let f = &self.fichas[i];
        // El protegido: el rescatado o quien lleva el botín.
        let Some(r) = self.protegido().and_then(|(id, _)| self.ficha(id)) else {
            return self.encargo_evacuar(i, mapas);
        };
        let protegido = r.transportado_por.and_then(|p| self.ficha(p)).unwrap_or(r);
        if r.salio || protegido.salio {
            return self.encargo_evacuar(i, mapas);
        }
        let respaldo = self.atacar_al_alcance(i).unwrap_or(Intento::Esperar);
        let mapa = mapas.de(f.aliado);
        // El protegido ya reservó su paso; si no, se toma el de sus rutas.
        let destino = hechos.get(&protegido.id).copied().unwrap_or_else(|| {
            self.fichas
                .iter()
                .position(|o| o.id == protegido.id)
                .map(|j| self.mapa_rutas(j))
                .and_then(|rutas| rutas.get(&self.entrada).map(|(_, primero)| *primero))
                .unwrap_or(protegido.posicion)
        });
        // Lejos, junto a su próximo paso.
        if !self.contacto(f.posicion, protegido.posicion) {
            let mut casillas = Self::junto_a(mapa, destino, 0);
            casillas.remove(&destino);
            return Encargo::Ir {
                clase: Clase::Escolta,
                casillas,
                respaldo,
            };
        }
        let mut casillas: BTreeMap<Posicion, u32> = std::iter::once(f.posicion)
            .chain(mapa.vecinos(f.posicion))
            .filter(|&q| q != self.entrada && q != destino && self.contacto(q, destino))
            .map(|q| (q, u32::from(mapa.llegada_rival(q).unwrap_or(u8::MAX))))
            .collect();
        for (q, pref) in Self::junto_a(mapa, destino, RESPALDO) {
            casillas.entry(q).or_insert(pref);
        }
        casillas.remove(&destino);
        Encargo::Ir {
            clase: if f.posicion == destino {
                Clase::AbrirPaso
            } else {
                Clase::Escolta
            },
            casillas,
            respaldo,
        }
    }
}
