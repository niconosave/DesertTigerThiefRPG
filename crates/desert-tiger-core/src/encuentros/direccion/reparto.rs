//! Encargos, reparto y ejecución única (PLAN-2026-090, 6.4).
//!
//! La maniobra le da a cada participante un encargo: una acción en el lugar
//! o las casillas a las que le sirve ir, con su preferencia. El reparto del
//! bando las atiende por clase de prioridad, sin repetir meta, y reserva el
//! próximo paso de cada uno (`V = 1`): nadie se mete en el paso reservado de
//! otro de más prioridad ni se cruza con él. Quien no consigue casilla queda
//! «en espera» y quien no tiene camino, «sin ruta»: el plan lo sabe.
//!
//! Por partes: en 6.4a pasan Escoltar y Evacuar. Los del bando que siguen
//! por el camino viejo entran al reparto como quietos.
use super::combate::Mapas;
use super::peligro::MapaPeligro;
use super::*;

/// Clase de prioridad del reparto: menor se atiende antes.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(in crate::encuentros) enum Clase {
    /// Quien su encargo deja en el lugar, o sigue por el camino viejo.
    Quieto,
    /// Lo que hay que sacar: el protegido y quien lleva a un caído.
    Sacar,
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
}

impl Encargo {
    fn clase(&self) -> Clase {
        match self {
            Encargo::Accion(_) => Clase::Quieto,
            Encargo::Ir { clase, .. } => *clase,
        }
    }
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
}

/// Preferencia de las casillas de respaldo: después de todas las primeras.
const RESPALDO: u32 = 1 << 16;

impl Encuentro {
    /// Si la ficha `i` va por encargos: su maniobra ya pasó (6.4a: Escoltar
    /// y Evacuar) y nada del camino viejo se le adelanta (una puerta en
    /// curso, soltar a quien no debe cargar).
    fn por_encargos(&self, i: usize) -> bool {
        let f = &self.fichas[i];
        if !f.aliado || !f.puede_actuar() || self.interacciones_puerta.contains_key(&f.id) {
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
        match tipo {
            Some(TipoComportamiento::Escoltar) => true,
            // El movimiento táctico planificado se adelanta a la evacuación,
            // como en el camino viejo, hasta que 6.4b lo retire.
            Some(TipoComportamiento::Evacuar) | None => {
                !self.direccion.movimientos.contains_key(&f.id)
                    && matches!(papel, Papel::Evacuado | Papel::Portador(_))
                    && self
                        .direccion
                        .planes
                        .iter()
                        .any(|p| p.id == plan && p.tipo.evacua())
            }
            _ => false,
        }
    }

    /// Reparte los encargos del grupo y devuelve el intento de cada uno.
    /// Quiénes van por encargos este pulso.
    pub(in crate::encuentros) fn en_reparto(&self) -> BTreeSet<usize> {
        (0..self.fichas.len())
            .filter(|&i| self.por_encargos(i))
            .collect()
    }

    /// Reparte los encargos de `propios`. `viejos` son los intentos ya
    /// decididos por el camino viejo: su paso queda reservado.
    pub(in crate::encuentros) fn repartir(
        &self,
        propios: &BTreeSet<usize>,
        viejos: &[Option<Intento>],
        mapas: &Mapas,
    ) -> Reparto {
        let _perfil = crate::perfil::medir("reparto");
        let mut reparto = Reparto::default();
        if propios.is_empty() {
            return reparto;
        }
        // Lo que nadie del reparto puede tomar: el paso de los del bando que
        // siguen por el camino viejo.
        let mut reservadas: BTreeSet<Posicion> = BTreeSet::new();
        let mut pasos: BTreeMap<Posicion, Posicion> = BTreeMap::new();
        for (i, f) in self.fichas.iter().enumerate() {
            if !f.aliado || !f.puede_actuar() || propios.contains(&i) {
                continue;
            }
            if let Some(Intento::Mover(q)) = viejos.get(i).copied().flatten() {
                reservadas.insert(q);
                pasos.insert(f.posicion, q);
            }
        }
        let mut metas: BTreeSet<Posicion> = BTreeSet::new();
        // El protegido va primero (clase Sacar) y la escolta usa su paso.
        let mut pendientes: Vec<usize> = propios.iter().copied().collect();
        let mut hechos: BTreeMap<IdFicha, Posicion> = BTreeMap::new();
        while !pendientes.is_empty() {
            // Los encargos se piden en orden, porque la escolta depende del
            // paso ya reservado del protegido.
            let mut encargos: Vec<(usize, Encargo)> = pendientes
                .iter()
                .map(|&i| (i, self.encargo(i, &hechos, mapas)))
                .collect();
            encargos.sort_by_key(|(i, e)| {
                let n = match e {
                    Encargo::Accion(_) => 0,
                    Encargo::Ir { casillas, .. } => casillas.len(),
                };
                (e.clase(), n, self.fichas[*i].id)
            });
            let clase = encargos[0].1.clase();
            for (i, encargo) in encargos.into_iter().filter(|(_, e)| e.clase() == clase) {
                let f = &self.fichas[i];
                let (intento, estado) = match encargo {
                    Encargo::Accion(intento) => (intento, EstadoEncargo::Asignado),
                    Encargo::Ir {
                        casillas, respaldo, ..
                    } => self.ir(i, &casillas, respaldo, &reservadas, &metas, &pasos),
                };
                // Se reserva el paso de quien se mueve; quien se queda no
                // tapa a nadie: las reglas dejan que un compañero pase por
                // su lugar intercambiándose.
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
        }
        reparto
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
            // No cruzarse con un compañero de más prioridad.
            let cruce = pasos.get(&primero) == Some(&f.posicion);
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

    /// El encargo de la ficha `i`, según su maniobra (6.4a: Escoltar y
    /// Evacuar). `hechos` son los pasos ya reservados en el pulso.
    fn encargo(&self, i: usize, hechos: &BTreeMap<IdFicha, Posicion>, mapas: &Mapas) -> Encargo {
        let f = &self.fichas[i];
        let papel = self.papel_de(i).map(|(_, p)| p);
        let escoltando = self
            .direccion(f.id)
            .and_then(|d| self.comportamiento(d.id))
            .is_some_and(|b| b.tipo == TipoComportamiento::Escoltar);
        // La reacción: quien escolta (no el protegido) devuelve el golpe que
        // recibió sin devolver, antes de cumplir su encargo.
        if escoltando
            && papel != Some(Papel::Evacuado)
            && self.direccion.por_devolver.contains(&f.id)
            && let Some(golpe) = self.atacar_en_contacto(i)
        {
            return Encargo::Accion(golpe);
        }
        match papel {
            Some(Papel::Escolta { .. }) => self.encargo_escolta(i, hechos, mapas),
            _ => self.encargo_evacuar(i, mapas),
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
        let Some(r) = self.objetivo.and_then(|id| self.ficha(id)) else {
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
