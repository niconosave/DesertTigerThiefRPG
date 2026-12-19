//! Encargos, reparto y ejecución única (PLAN-2026-090, 6.4).
//!
//! La maniobra le da a cada participante un encargo: una acción en el lugar
//! o las casillas a las que le sirve ir, con su preferencia. El reparto del
//! bando las atiende por clase de prioridad, sin repetir meta, y reserva el
//! próximo paso de cada uno (`V = 1`): nadie se mete en el paso reservado de
//! otro de más prioridad ni se cruza con él para quedarse en su lugar
//! (cruzarse para pasar sí: las reglas intercambian a los compañeros). Quien no consigue casilla queda
//! «en espera» y quien no tiene camino, «sin ruta»: el plan lo sabe.
//!
//! Por partes: en 6.4a pasan Escoltar y Evacuar; en 6.4b, las de combate
//! y los pasos en guardia; en 6.4c, las del grupo fuera de combate y
//! Combatir. El camino viejo decide antes y el reparto respeta sus pasos.
use super::combate::Mapas;
use super::peligro::MapaPeligro;
use super::postura::{Evaluador, Movimiento};
use super::*;

/// Riesgos de las rutas tácticas: los de la etapa 5.
use super::postura::{RIESGO_REPLIEGUE, RIESGO_RESCATE};
/// En una carga, cuántos pulsos antes que el más lento puede llegar alguien.
const LLEGADA_PAREJA: usize = 1;

/// Clase de prioridad del reparto: menor se atiende antes.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(in crate::encuentros) enum Clase {
    /// Quien su encargo deja en el lugar, o sigue por el camino viejo.
    Quieto,
    /// Lo que hay que sacar: el protegido y quien lleva a un caído.
    Sacar,
    /// Quien acomete: la carga, el asalto, la persecución, la pelea libre.
    Acometer,
    /// La línea que se forma, los que cubren y los pasos en guardia.
    Linea,
    /// La escolta.
    Escolta,
    /// Quien va a buscar algo, o solo se retira.
    Buscar,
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
    /// Ir por la ruta táctica (la de menor riesgo del evaluador) a uno de
    /// los destinos. Sin ruta, `respaldo`.
    Tactico {
        clase: Clase,
        destinos: Destinos,
        riesgo: u32,
        respaldo: Intento,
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
    /// Una casilla de ataque libre, cerca de la preferida; `jefe`, si debe
    /// ser junto a él (si no hay, cualquiera).
    Ataque {
        preferida: Posicion,
        jefe: Option<IdFicha>,
    },
    /// La casilla de ataque que más rinde para pelear.
    Pelea,
    /// El refugio de quien lleva a un caído.
    Refugio,
}

impl Encargo {
    fn clase(&self) -> Clase {
        match self {
            Encargo::Accion(_) => Clase::Quieto,
            Encargo::Ir { clase, .. } | Encargo::Tactico { clase, .. } => *clase,
            Encargo::Paso(_) => Clase::Linea,
        }
    }
    /// Cuántas casillas le sirven: va primero quien tiene menos.
    fn opciones(&self) -> usize {
        match self {
            Encargo::Accion(_) | Encargo::Paso(_) => 0,
            Encargo::Ir { casillas, .. } => casillas.len(),
            Encargo::Tactico { destinos, .. } => match destinos {
                Destinos::Fijas { casillas, .. } => casillas.len(),
                _ => 1,
            },
        }
    }
}

/// Lo táctico de un bando para el pulso: el evaluador, la amenaza, los pasos
/// en guardia y las casillas de ataque ya tomadas.
pub(in crate::encuentros) struct Tactica {
    evaluador: Evaluador,
    amenaza: Vec<u8>,
    guardia: BTreeMap<IdFicha, Posicion>,
    en_su_lugar: BTreeSet<Posicion>,
    tomadas: BTreeSet<Posicion>,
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
}

/// Preferencia de las casillas de respaldo: después de todas las primeras.
const RESPALDO: u32 = 1 << 16;

impl Encuentro {
    /// Si la ficha `i` va por encargos: su maniobra ya pasó (6.4a, 6.4b y
    /// 6.4c: todas las del grupo) y nada del camino viejo se le adelanta
    /// (una puerta en curso, soltar a quien no debe cargar).
    fn por_encargos(&self, i: usize) -> bool {
        let f = &self.fichas[i];
        if !f.puede_actuar() || self.interacciones_puerta.contains_key(&f.id) {
            return false;
        }
        let Some((plan, papel)) = self.papel_de(i) else {
            return false;
        };
        if self.cargando(f.id) && !matches!(papel, Papel::Portador(_) | Papel::Evacuado) {
            return false;
        }
        let tipo = self
            .direccion(f.id)
            .filter(|d| d.plan == plan)
            .and_then(|d| self.comportamiento(d.id))
            .map(|b| b.tipo);
        let Some(p) = self.direccion.planes.iter().find(|p| p.id == plan) else {
            return false;
        };
        match tipo {
            Some(TipoComportamiento::Escoltar) => f.aliado,
            Some(TipoComportamiento::Evacuar) | None
                if f.aliado
                    && p.tipo.evacua()
                    && matches!(papel, Papel::Evacuado | Papel::Portador(_)) =>
            {
                true
            }
            // Las de combate (la huida, en 6.4d).
            Some(t) if t.es_combate() => papel != Papel::Huida,
            _ if matches!(
                papel,
                Papel::Linea(_) | Papel::Carga { .. } | Papel::Cubridor(_) | Papel::Asalto { .. }
            ) =>
            {
                true
            }
            // Las del grupo fuera de combate: explorar, ir al objetivo, el
            // mirador, arrimarse y el acecho (6.4c).
            _ if f.aliado
                && !p.tipo.evacua()
                && matches!(
                    papel,
                    Papel::Explorador
                        | Papel::Recuperador
                        | Papel::Apostado(_)
                        | Papel::Acecho { .. }
                        | Papel::Espera
                ) =>
            {
                true
            }
            // Combatir, con los pasos en guardia del bando en alerta (o, sin
            // alerta, los defensores que esperan).
            _ => {
                f.pelea()
                    && !p.tipo.evacua()
                    && p.tipo != TipoPlan::Vigilar
                    && papel == Papel::Combatiente
            }
        }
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

    /// Quiénes van por encargos este pulso.
    pub(in crate::encuentros) fn en_reparto(&self) -> BTreeSet<usize> {
        (0..self.fichas.len())
            .filter(|&i| self.por_encargos(i))
            .collect()
    }

    /// Lo táctico del bando, si alguno de los suyos lo necesita.
    fn tactica(&self, aliado: bool, miembros: &[usize], en_guardia: bool) -> Option<Tactica> {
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
                    Papel::Recuperador | Papel::Apostado(_) | Papel::Acecho { .. } | Papel::Espera,
                ) => combate(i),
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
            evaluador.pasos_en_guardia(&guardia_ids, aliado)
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
                    Papel::Linea(q) | Papel::Cubridor(q) if q == f.posicion => Some(q),
                    _ => None,
                }
            })
            .collect();
        Some(Tactica {
            evaluador,
            amenaza,
            guardia,
            en_su_lugar,
            tomadas: BTreeSet::new(),
        })
    }

    /// Reparte los encargos de `propios`, bando por bando. `viejos` son los
    /// intentos ya decididos por el camino viejo: su paso queda reservado.
    pub(in crate::encuentros) fn repartir(
        &self,
        propios: &BTreeSet<usize>,
        viejos: &[Option<Intento>],
        mapas: &Mapas,
    ) -> Reparto {
        let _perfil = crate::perfil::medir("reparto");
        let mut reparto = Reparto::default();
        let en_guardia = self.bandos_en_guardia();
        for aliado in [true, false] {
            let miembros: Vec<usize> = propios
                .iter()
                .copied()
                .filter(|&i| self.fichas[i].aliado == aliado)
                .collect();
            if !miembros.is_empty() {
                let tactica = self.tactica(aliado, &miembros, en_guardia.contains(&aliado));
                self.repartir_bando(&miembros, tactica, viejos, mapas, &mut reparto);
            }
        }
        reparto
    }

    fn repartir_bando(
        &self,
        miembros: &[usize],
        mut tactica: Option<Tactica>,
        viejos: &[Option<Intento>],
        mapas: &Mapas,
        reparto: &mut Reparto,
    ) {
        let aliado = self.fichas[miembros[0]].aliado;
        // Lo que nadie del reparto puede tomar: el paso de los del bando que
        // siguen por el camino viejo.
        let mut reservadas: BTreeSet<Posicion> = BTreeSet::new();
        let mut pasos: BTreeMap<Posicion, Posicion> = BTreeMap::new();
        for (i, f) in self.fichas.iter().enumerate() {
            if f.aliado != aliado || !f.puede_actuar() || miembros.contains(&i) {
                continue;
            }
            if let Some(Intento::Mover(q)) = viejos.get(i).copied().flatten() {
                reservadas.insert(q);
                pasos.insert(f.posicion, q);
            }
        }
        let mut metas: BTreeSet<Posicion> = BTreeSet::new();
        // El protegido va primero (clase Sacar) y la escolta usa su paso.
        let mut pendientes: Vec<usize> = miembros.to_vec();
        let mut hechos: BTreeMap<IdFicha, Posicion> = BTreeMap::new();
        while !pendientes.is_empty() {
            // Los encargos se piden en orden, porque la escolta depende del
            // paso ya reservado del protegido.
            let mut encargos: Vec<(usize, Encargo)> = pendientes
                .iter()
                .map(|&i| (i, self.encargo(i, &hechos, mapas, tactica.as_ref())))
                .collect();
            encargos.sort_by_key(|(i, e)| (e.clase(), e.opciones(), self.fichas[*i].id));
            let clase = encargos[0].1.clase();
            let mut acometen: Vec<IdFicha> = vec![];
            for (i, encargo) in encargos.into_iter().filter(|(_, e)| e.clase() == clase) {
                let f = &self.fichas[i];
                let (intento, estado) = match encargo {
                    Encargo::Accion(intento) => (intento, EstadoEncargo::Asignado),
                    Encargo::Ir {
                        casillas, respaldo, ..
                    } => self.ir(i, &casillas, respaldo, &reservadas, &metas, &pasos),
                    Encargo::Paso(m) => {
                        let intento = self
                            .atacar_en_contacto(i)
                            .or_else(|| m.siguiente().map(Intento::Mover))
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
                            continue;
                        };
                        let (m, intento, estado) =
                            self.ir_tactico(i, &destinos, riesgo, respaldo, t, &reservadas, &pasos);
                        if let Some(m) = m {
                            if matches!(destinos, Destinos::Ataque { .. } | Destinos::Pelea) {
                                t.tomadas.insert(m.destino);
                            }
                            reparto.movimientos.insert(f.id, m);
                        }
                        if clase == Clase::Acometer {
                            acometen.push(f.id);
                        }
                        match a_mano {
                            Some(golpe) => (golpe, EstadoEncargo::Asignado),
                            None => (intento, estado),
                        }
                    }
                };
                // Se reserva el paso de quien se mueve; el lugar de quien se
                // queda no se reserva.
                let destino = match intento {
                    Intento::Mover(q) => {
                        pasos.insert(f.posicion, q);
                        reservadas.insert(q);
                        q
                    }
                    _ => f.posicion,
                };
                if let Some(meta) = self.meta_elegida(i, &intento) {
                    metas.insert(meta);
                }
                hechos.insert(f.id, destino);
                reparto.intentos.insert(i, intento);
                reparto.estados.insert(f.id, estado);
                pendientes.retain(|&j| j != i);
            }
            // La carga es una acción conjunta: nadie llega antes que el más
            // lento; el que va adelantado aguarda y libera su paso.
            for id in self.acompasar_carga(&acometen, &reparto.movimientos) {
                if let Some(m) = reparto.movimientos.get_mut(&id) {
                    m.espera = true;
                }
                let Some(i) = self.indice_de(id) else {
                    continue;
                };
                if let Some(Intento::Mover(q)) = reparto.intentos.get(&i).copied() {
                    reservadas.remove(&q);
                    pasos.remove(&self.fichas[i].posicion);
                    hechos.insert(id, self.fichas[i].posicion);
                    reparto.intentos.insert(i, Intento::Esperar);
                }
            }
        }
    }

    /// La carga es una acción conjunta: quienes cargan quieren golpear a la
    /// vez, así que nadie llega más de `LLEGADA_PAREJA` pulsos antes que el
    /// más lento. Los que van adelantados aguardan en su ruta, salvo que
    /// estén parados en la ruta de otro que carga: le abren el camino. Quien
    /// está trabado por alguien que no carga no marca el ritmo. Devuelve
    /// quiénes aguardan.
    fn acompasar_carga(
        &self,
        acometen: &[IdFicha],
        movimientos: &BTreeMap<IdFicha, Movimiento>,
    ) -> Vec<IdFicha> {
        let en_marcha: Vec<(IdFicha, Posicion, &Movimiento)> = acometen
            .iter()
            .filter(|id| {
                self.direccion(**id)
                    .filter(|d| matches!(d.papel, Papel::Carga { .. }))
                    .and_then(|d| self.comportamiento(d.id))
                    .is_some_and(|b| b.tipo == TipoComportamiento::Cargar)
            })
            .filter_map(|id| Some((*id, self.ficha(*id)?.posicion, movimientos.get(id)?)))
            .filter(|(_, _, m)| !m.ruta.is_empty())
            .collect();
        let posiciones: BTreeSet<Posicion> = en_marcha.iter().map(|(_, p, _)| *p).collect();
        let trabado = |m: &Movimiento| {
            let siguiente = m.ruta[0];
            !posiciones.contains(&siguiente)
                && self
                    .fichas
                    .iter()
                    .any(|o| o.puede_actuar() && o.posicion == siguiente)
        };
        let Some(mas_lento) = en_marcha
            .iter()
            .filter(|(_, _, m)| !trabado(m))
            .map(|(_, _, m)| m.ruta.len())
            .max()
        else {
            return vec![];
        };
        let abre_camino = |id: IdFicha, p: Posicion| {
            en_marcha
                .iter()
                .any(|(otro, _, m)| *otro != id && m.ruta.contains(&p))
        };
        en_marcha
            .iter()
            .filter(|(id, p, m)| m.ruta.len() + LLEGADA_PAREJA < mas_lento && !abre_camino(*id, *p))
            .map(|(id, _, _)| *id)
            .collect()
    }

    /// La ruta táctica de un encargo. Con `V = 1`, si el primer paso pisa uno
    /// reservado o se cruza con un compañero, se busca un desvío solo para
    /// ese paso; si no hay, espera.
    #[allow(clippy::too_many_arguments)]
    fn ir_tactico(
        &self,
        i: usize,
        destinos: &Destinos,
        riesgo: u32,
        respaldo: Intento,
        t: &Tactica,
        reservadas: &BTreeSet<Posicion>,
        pasos: &BTreeMap<Posicion, Posicion>,
    ) -> (Option<Movimiento>, Intento, EstadoEncargo) {
        let f = &self.fichas[i];
        let ev = &t.evaluador;
        let ruta = |rodear: &BTreeSet<Posicion>| -> Option<Movimiento> {
            match destinos {
                Destinos::Refugio => ev.refugio(f.id, &t.amenaza),
                Destinos::Fijas { casillas, .. } => {
                    ev.movimiento(f.id, casillas, riesgo, &t.amenaza, rodear)
                }
                Destinos::Ataque { preferida, jefe } => {
                    let casilla = match jefe {
                        Some(jefe) => ev
                            .casilla_de_ataque(f.id, *preferida, |r| r == *jefe, Some(&t.tomadas))
                            .or_else(|| {
                                ev.casilla_de_ataque(f.id, *preferida, |_| true, Some(&t.tomadas))
                            })
                            .or_else(|| {
                                ev.casilla_de_ataque(f.id, *preferida, |r| r == *jefe, None)
                            }),
                        None => ev
                            .casilla_de_ataque(f.id, *preferida, |_| true, Some(&t.tomadas))
                            .or_else(|| ev.casilla_de_ataque(f.id, *preferida, |_| true, None)),
                    }?;
                    ev.movimiento(f.id, &[casilla], riesgo, &t.amenaza, rodear)
                }
                Destinos::Pelea => {
                    let casilla = self.casilla_de_pelea(ev, f.id, &t.tomadas)?;
                    ev.movimiento(f.id, &[casilla], riesgo, &t.amenaza, rodear)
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
        // Cruzarse con un compañero está bien para pasar, no para quedarse
        // en su lugar (dos que se cambian de lugar sin avanzar).
        let choca = |q: Posicion, destino: Posicion| {
            reservadas.contains(&q) || (pasos.get(&q) == Some(&f.posicion) && destino == q)
        };
        if let Some(&q) = m.ruta.first()
            && choca(q, m.destino)
        {
            let mut desvio = rodear.clone();
            desvio.insert(q);
            match ruta(&desvio).filter(|d| d.ruta.first().is_none_or(|&r| !choca(r, d.destino))) {
                Some(d) => m = d,
                None => return (Some(m), Intento::Esperar, EstadoEncargo::EnEspera),
            }
        }
        let ocupada = |q: Posicion| {
            self.fichas
                .iter()
                .any(|o| o.id != f.id && o.puede_actuar() && o.posicion == q)
        };
        let intento = match m.siguiente() {
            Some(q) if !ocupada(q) => Intento::Mover(q),
            Some(_) => return (Some(m), Intento::Esperar, EstadoEncargo::EnEspera),
            None => Intento::Esperar,
        };
        (Some(m), intento, EstadoEncargo::Asignado)
    }

    /// La meta tomada es el lugar de quien ya llegó y se queda: evita que
    /// otro lo elija como lugar final. El paso de quien se mueve se reserva
    /// aparte; la salida se comparte, porque quien llega se va.
    fn meta_elegida(&self, i: usize, intento: &Intento) -> Option<Posicion> {
        let q = self.fichas[i].posicion;
        (*intento == Intento::Esperar && q != self.entrada).then_some(q)
    }

    /// La mejor casilla aceptable a la que se llega sin pisar un paso
    /// reservado ni cruzarse; de ella, el primer paso.
    fn ir(
        &self,
        i: usize,
        casillas: &BTreeMap<Posicion, u32>,
        respaldo: Intento,
        reservadas: &BTreeSet<Posicion>,
        metas: &BTreeSet<Posicion>,
        pasos: &BTreeMap<Posicion, Posicion>,
    ) -> (Intento, EstadoEncargo) {
        let f = &self.fichas[i];
        let ocupada = |q: Posicion| {
            self.fichas
                .iter()
                .any(|o| o.id != f.id && o.puede_actuar() && o.posicion == q)
        };
        // Quedarse ya es aceptable.
        let aqui = casillas.get(&f.posicion).copied();
        let mut mejor: Option<((u32, u32, Posicion), Posicion)> = aqui
            .filter(|_| !metas.contains(&f.posicion))
            .map(|pref| ((pref, 0, f.posicion), f.posicion));
        let mut alguna = aqui.is_some();
        let tope = casillas.values().copied().min().unwrap_or(0);
        self.recorrer_rutas(i, |p, coste, primero| {
            if mejor.is_some_and(|((pref, _, _), _)| pref <= tope) {
                // Ya tiene una de las preferidas, la más cercana.
                return true;
            }
            let Some(&pref) = casillas.get(&p) else {
                return false;
            };
            alguna = true;
            // Cruzarse con un compañero de más prioridad está bien para
            // pasar, no para quedarse en su lugar.
            let cruce = pasos.get(&primero) == Some(&f.posicion) && p == primero;
            if metas.contains(&p) || ocupada(p) || reservadas.contains(&primero) || cruce {
                return false;
            }
            let clave = (pref, coste, p);
            if mejor.is_none_or(|(m, _)| clave < m) {
                mejor = Some((clave, primero));
            }
            false
        });
        match mejor {
            Some((_, q)) if q == f.posicion => (Intento::Esperar, EstadoEncargo::Asignado),
            Some((_, q)) => (Intento::Mover(q), EstadoEncargo::Asignado),
            None if alguna => (respaldo, EstadoEncargo::EnEspera),
            None => (respaldo, EstadoEncargo::SinRuta),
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
        let papel = self.papel_de(i).map(|(_, p)| p);
        let tipo = self
            .direccion(f.id)
            .and_then(|d| self.comportamiento(d.id))
            .map(|b| b.tipo);
        // La reacción: quien combate (no el protegido) devuelve el golpe que
        // recibió sin devolver, antes de cumplir su encargo.
        if tipo.is_some_and(TipoComportamiento::es_combate)
            && papel != Some(Papel::Evacuado)
            && self.direccion.por_devolver.contains(&f.id)
            && let Some(golpe) = self.atacar_en_contacto(i)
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
            (_, Some(Papel::Espera)) => Encargo::Accion(Intento::Esperar),
            (_, Some(Papel::Apostado(q))) => self.encargo_ir_a(i, q, Clase::Linea),
            (_, Some(Papel::Acecho { blanco, casilla })) => {
                let a_mano = self.fichas.iter().position(|b| {
                    b.id == blanco && b.pelea() && self.contacto(f.posicion, b.posicion)
                });
                match a_mano {
                    Some(j) => Encargo::Accion(Intento::Atacar(j)),
                    None => self.encargo_ir_a(i, casilla, Clase::Acometer),
                }
            }
            (_, Some(Papel::Recuperador)) => self.encargo_recuperar(i, mapas),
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
        let en_contacto = self.atacar_en_contacto(i);
        let combatir = || self.comportamiento_combatir(i, &self.siguiente_de(i));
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
                    espera: false,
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
            Papel::Linea(q) | Papel::Cubridor(q) => con_golpe(
                tactico(
                    Clase::Linea,
                    Destinos::Fijas {
                        casillas: vec![q],
                        rodear: true,
                    },
                    RIESGO_REPLIEGUE,
                    Intento::Esperar,
                ),
                en_contacto,
            ),
            Papel::Carga {
                blanco, casilla, ..
            } => {
                // Contra el blanco si está al lado; si no, contra quien esté.
                if let Some(j) = self
                    .indice_de(blanco)
                    .filter(|&j| self.fichas[j].pelea() && !self.cargando(f.id))
                    .filter(|&j| self.contacto(f.posicion, self.fichas[j].posicion))
                {
                    return Encargo::Accion(Intento::Atacar(j));
                }
                con_golpe(
                    tactico(
                        Clase::Acometer,
                        Destinos::Ataque {
                            preferida: casilla,
                            jefe: None,
                        },
                        0,
                        combatir(),
                    ),
                    en_contacto,
                )
            }
            Papel::Asalto { jefe, casilla } => {
                let Some(j) = self.indice_de(jefe).filter(|&j| self.fichas[j].pelea()) else {
                    return self.encargo_combatir(i, mapas);
                };
                if self.contacto(f.posicion, self.fichas[j].posicion) && en_contacto.is_some() {
                    return Encargo::Accion(Intento::Atacar(j));
                }
                con_golpe(
                    tactico(
                        Clase::Acometer,
                        Destinos::Ataque {
                            preferida: casilla,
                            jefe: Some(jefe),
                        },
                        0,
                        Intento::Esperar,
                    ),
                    en_contacto,
                )
            }
            // Trabado, se queda peleando; libre, va adonde más rinde.
            Papel::Pelea => match self.golpe_de_pelea(i) {
                Some(golpe) => Encargo::Accion(golpe),
                None if self.trabado(f.id) => self.encargo_combatir(i, mapas),
                None => tactico(Clase::Acometer, Destinos::Pelea, 0, combatir()),
            },
            Papel::Portador(caido) => {
                let Some(j) = self.indice_de(caido) else {
                    return Encargo::Accion(en_contacto.unwrap_or(Intento::Esperar));
                };
                let c = &self.fichas[j];
                if c.transportado_por == Some(f.id) {
                    // Lo lleva hacia el refugio.
                    return tactico(Clase::Sacar, Destinos::Refugio, 0, Intento::Esperar);
                }
                if c.golpes != 2 || c.transportado_por.is_some() {
                    return Encargo::Accion(en_contacto.unwrap_or(Intento::Esperar));
                }
                if self.contacto(f.posicion, c.posicion)
                    && self.sin_rivales_encima(f.posicion, f.aliado)
                {
                    return Encargo::Accion(Intento::Recoger(j));
                }
                let Some(t) = tactica else {
                    return Encargo::Accion(en_contacto.unwrap_or(Intento::Esperar));
                };
                let libres: Vec<Posicion> = t
                    .evaluador
                    .contactos_de(c.posicion)
                    .into_iter()
                    .filter(|q| self.sin_rivales_encima(*q, f.aliado))
                    .collect();
                con_golpe(
                    tactico(
                        Clase::Sacar,
                        Destinos::Fijas {
                            casillas: libres,
                            rodear: false,
                        },
                        RIESGO_RESCATE,
                        Intento::Esperar,
                    ),
                    en_contacto,
                )
            }
            // Sin rivales a la vista, quien explora sigue explorando; si no
            // queda nada por explorar, va por el objetivo o combate.
            Papel::Explorador => self.encargo_explorar(i).unwrap_or_else(|| {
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

    /// Ir a una casilla fija (el lugar junto al mirador, el de la línea que
    /// se arrima, el del acecho) y esperar ahí.
    fn encargo_ir_a(&self, i: usize, q: Posicion, clase: Clase) -> Encargo {
        if self.fichas[i].posicion == q {
            return Encargo::Accion(Intento::Esperar);
        }
        Encargo::Ir {
            clase,
            casillas: BTreeMap::from([(q, 0)]),
            respaldo: Intento::Esperar,
        }
    }

    /// Explorar: a la frontera que ya tenía elegida (o la más cercana) y,
    /// si está tomada, a otra. `None` si no queda nada por explorar.
    fn encargo_explorar(&self, i: usize) -> Option<Encargo> {
        let f = &self.fichas[i];
        if self.objetivo_conocido() || !f.aliado {
            return None;
        }
        let elegida = self.frontera_exploracion(i)?;
        let mut casillas: BTreeMap<Posicion, u32> = self
            .frontera()
            .into_iter()
            .filter(|&(_, p)| p != f.posicion)
            .map(|(_, p)| (p, 1))
            .collect();
        casillas.insert(elegida, 0);
        Some(Encargo::Ir {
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
        if let Some(golpe) = self.atacar_en_contacto(i) {
            return Encargo::Accion(golpe);
        }
        Encargo::Ir {
            clase: Clase::Buscar,
            casillas: Self::junto_a(mapas.de(f.aliado), posicion, 0),
            respaldo: Intento::Esperar,
        }
    }

    /// Combatir: golpear al rival más cercano a la vista si está a mano; si
    /// no, ir junto a él. Sin nadie a la vista, el grupo explora.
    fn encargo_combatir(&self, i: usize, mapas: &Mapas) -> Encargo {
        let f = &self.fichas[i];
        let Some(j) = self.blanco_de_combate(i) else {
            return self
                .encargo_explorar(i)
                .unwrap_or(Encargo::Accion(Intento::Esperar));
        };
        let blanco = self.fichas[j].posicion;
        if self.contacto(f.posicion, blanco) {
            return Encargo::Accion(Intento::Atacar(j));
        }
        Encargo::Ir {
            clase: Clase::Acometer,
            casillas: Self::junto_a(mapas.de(f.aliado), blanco, 0),
            respaldo: Intento::Esperar,
        }
    }

    /// El primer paso hacia `meta` (o junto a ella) por las rutas propias,
    /// sin pisar a nadie: lo que usa el combate genérico.
    pub(in crate::encuentros) fn siguiente_de(
        &self,
        i: usize,
    ) -> impl Fn(Posicion, bool) -> Option<Posicion> + '_ {
        move |meta, adyacente| {
            self.ruta_hacia(i, |p| {
                !self
                    .fichas
                    .iter()
                    .any(|otra| otra.puede_actuar() && otra.posicion == p)
                    && if adyacente {
                        self.contacto(p, meta)
                    } else {
                        p == meta
                    }
            })
            .map(|(_, _, primero)| primero)
        }
    }

    /// Evacuar: recoger al caído que le toca, o ir a la salida y salir.
    fn encargo_evacuar(&self, i: usize, mapas: &Mapas) -> Encargo {
        let f = &self.fichas[i];
        let respaldo = self.atacar_en_contacto(i).unwrap_or(Intento::Esperar);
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
                            .is_none_or(|d| matches!(d.papel, Papel::Portador(id) if id == p.id))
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
        if f.posicion == self.entrada {
            return Encargo::Accion(Intento::Salir);
        }
        let saca = self.cargando(f.id) || self.protegido().is_some_and(|(p, _)| p == f.id);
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
        let respaldo = self.atacar_en_contacto(i).unwrap_or(Intento::Esperar);
        let mapa = mapas.de(f.aliado);
        if !self.contacto(f.posicion, protegido.posicion) {
            return Encargo::Ir {
                clase: Clase::Escolta,
                casillas: Self::junto_a(mapa, protegido.posicion, 0),
                respaldo,
            };
        }
        // El protegido ya reservó su paso; si no va por encargos, se toma
        // el de sus rutas.
        let destino = hechos.get(&protegido.id).copied().unwrap_or_else(|| {
            self.fichas
                .iter()
                .position(|o| o.id == protegido.id)
                .map(|j| self.mapa_rutas(j))
                .and_then(|rutas| rutas.get(&self.entrada).map(|(_, primero)| *primero))
                .unwrap_or(protegido.posicion)
        });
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
            clase: Clase::Escolta,
            casillas,
            respaldo,
        }
    }
}
