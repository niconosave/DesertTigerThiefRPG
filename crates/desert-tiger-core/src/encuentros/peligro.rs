//! Mapa de peligro de un bando: tiempos de llegada rival y propia, frenados
//! por la zona de control, con capacidad, brechas y desborde.
//!
//! Es una instantánea pura: se calcula durante la decisión de un pulso y no se
//! guarda en el `Encuentro`.
use super::*;
use std::collections::VecDeque;

/// Llegadas en pulsos, saturadas.
type Tiempos = BTreeMap<Posicion, u8>;

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(super) struct CasillaPeligro {
    /// Llegada para atacar esta casilla, por fuente rival.
    pub rivales: BTreeMap<IdFicha, u8>,
    /// Llegada para pararse en esta casilla, por ficha propia.
    pub propios: BTreeMap<IdFicha, u8>,
    pub controlada_por: BTreeSet<IdFicha>,
    pub brecha: bool,
    pub desborde: bool,
}

#[derive(Clone, Debug)]
pub(super) struct MapaPeligro {
    escena: Encuentro,
    casillas: BTreeMap<Posicion, CasillaPeligro>,
    /// Llegada de cada fuente rival para pararse en cada casilla.
    alcance_rival: BTreeMap<IdFicha, Tiempos>,
    /// Casillas controladas por fichas rivales capaces y observadas.
    control_rival: BTreeSet<Posicion>,
    fuentes: Vec<IdFicha>,
    propios: Vec<IdFicha>,
}

impl MapaPeligro {
    pub(super) fn calcular(
        enc: &Encuentro,
        bando_aliado: bool,
        hipotesis: &BTreeMap<IdFicha, Posicion>,
    ) -> Self {
        let miembros: Vec<&Ficha> = enc
            .fichas
            .iter()
            .filter(|f| f.aliado == bando_aliado && f.puede_actuar())
            .collect();
        // El conocimiento es del bando: el grupo comparte su memoria y los
        // defensores conocen su campamento entero.
        let mut escena = miembros
            .first()
            .and_then(|f| enc.escena_conocida_por(f.id))
            .unwrap_or_else(|| enc.clone());
        for f in &mut escena.fichas {
            if let Some(p) = hipotesis.get(&f.id) {
                f.posicion = *p;
            }
        }
        let fuentes: Vec<IdFicha> = enc
            .fichas
            .iter()
            .filter(|r| {
                r.aliado != bando_aliado
                    && r.puede_actuar()
                    && miembros
                        .iter()
                        .any(|m| enc.participante_observable_por(m, r))
            })
            .map(|r| r.id)
            .collect();
        let propios: Vec<IdFicha> = miembros.iter().map(|f| f.id).collect();
        let mut mapa = Self {
            escena,
            casillas: BTreeMap::new(),
            alcance_rival: BTreeMap::new(),
            control_rival: BTreeSet::new(),
            fuentes,
            propios,
        };
        mapa.construir();
        mapa
    }

    fn posicion(&self, id: IdFicha) -> Option<Posicion> {
        self.escena.ficha(id).map(|f| f.posicion)
    }
    fn casilla(&mut self, p: Posicion) -> &mut CasillaPeligro {
        self.casillas.entry(p).or_default()
    }

    fn construir(&mut self) {
        // 1. Control propio.
        let mut control: BTreeMap<Posicion, BTreeSet<IdFicha>> = BTreeMap::new();
        for &id in &self.propios {
            let Some(p) = self.posicion(id) else { continue };
            for q in self.escena.vecinos(p) {
                control.entry(q).or_default().insert(id);
            }
        }
        for (q, fichas) in &control {
            self.casilla(*q).controlada_por = fichas.clone();
        }
        for &id in &self.fuentes {
            let Some(p) = self.posicion(id) else { continue };
            self.control_rival.extend(self.escena.vecinos(p));
        }
        // 2. Inundación rival con freno en todo el control.
        let freno: BTreeSet<Posicion> = control.keys().copied().collect();
        let mut primera: BTreeMap<IdFicha, Tiempos> = BTreeMap::new();
        for &s in &self.fuentes {
            primera.insert(s, self.inundar(s, &freno, false));
        }
        // 4. Capacidad: frente emparejado con defensores distintos.
        let mut frente: Vec<(u8, Posicion)> = control
            .keys()
            .filter_map(|q| {
                primera
                    .values()
                    .filter_map(|t| t.get(q).copied())
                    .min()
                    .map(|t| (t, *q))
            })
            .collect();
        frente.sort();
        let mut pareja_de_ficha: BTreeMap<IdFicha, Posicion> = BTreeMap::new();
        for &(_, q) in &frente {
            let mut visitadas = BTreeSet::new();
            aumentar(q, &control, &mut pareja_de_ficha, &mut visitadas);
        }
        let emparejadas: BTreeSet<Posicion> = pareja_de_ficha.values().copied().collect();
        let brechas: BTreeSet<Posicion> = frente
            .iter()
            .map(|(_, q)| *q)
            .filter(|q| !emparejadas.contains(q))
            .collect();
        for q in &brechas {
            self.casilla(*q).brecha = true;
        }
        // 5. Desborde: las brechas dejan de frenar, y un defensor ya ocupado con
        // su casilla del frente no frena en ninguna otra.
        let ocupados: BTreeSet<IdFicha> = pareja_de_ficha.keys().copied().collect();
        let freno_final: BTreeSet<Posicion> = control
            .iter()
            .filter(|(q, fichas)| {
                emparejadas.contains(q) || fichas.iter().any(|f| !ocupados.contains(f))
            })
            .map(|(q, _)| *q)
            .collect();
        for &s in &self.fuentes.clone() {
            let tiempos = if brechas.is_empty() {
                primera.remove(&s).unwrap_or_default()
            } else {
                let segunda = self.inundar(s, &freno_final, false);
                let antes = &primera[&s];
                for q in segunda.keys() {
                    if !antes.contains_key(q) {
                        self.casilla(*q).desborde = true;
                    }
                }
                segunda
            };
            // 3. Llegada para atacar cada casilla.
            for (&q, &t) in &tiempos {
                for p in self.escena.vecinos(q) {
                    let entrada = self.casilla(p).rivales.entry(s).or_insert(u8::MAX);
                    *entrada = (*entrada).min(t);
                }
            }
            self.alcance_rival.insert(s, tiempos);
        }
        // 6. Inundación propia, frenada por el control rival.
        let freno_rival = self.control_rival.clone();
        for &id in &self.propios.clone() {
            let tiempos = self.inundar(id, &freno_rival, true);
            for (q, t) in tiempos {
                self.casilla(q).propios.insert(id, t);
            }
        }
    }

    /// Recorrido en anchura con costo 1 desde la ficha `origen`.
    fn inundar(&self, origen: IdFicha, freno: &BTreeSet<Posicion>, propio: bool) -> Tiempos {
        let Some(ficha) = self.escena.ficha(origen) else {
            return Tiempos::new();
        };
        let lado = ficha.aliado;
        let inicio = ficha.posicion;
        let mut tiempos = Tiempos::from([(inicio, 0)]);
        let mut cola = VecDeque::from([inicio]);
        while let Some(a) = cola.pop_front() {
            let t = tiempos[&a];
            // El origen controlado también queda trabado; el propio puede salir.
            if freno.contains(&a) && (a != inicio || !propio) {
                continue;
            }
            for b in self.escena.vecinos_caminables(a) {
                if tiempos.contains_key(&b) {
                    continue;
                }
                match self.escena.puede_ocupar(b, Some(origen)) {
                    Ok(()) => {}
                    // Los compañeros de la fuente se mueven: no la detienen.
                    Err(ImpedimentoOcupacion::Ficha(otra))
                        if self.escena.ficha(otra).is_some_and(|f| f.aliado == lado) => {}
                    Err(_) => continue,
                }
                tiempos.insert(b, t.saturating_add(1));
                cola.push_back(b);
            }
        }
        tiempos
    }

    // Consultas.

    pub(super) fn llegada_rival(&self, p: Posicion) -> Option<u8> {
        self.casillas
            .get(&p)
            .and_then(|c| c.rivales.values().copied().min())
    }
    /// Llegada rival sin contar a `excluir`.
    pub(super) fn llegada_rival_sin(&self, p: Posicion, excluir: IdFicha) -> Option<u8> {
        self.casillas.get(&p).and_then(|c| {
            c.rivales
                .iter()
                .filter(|(id, _)| **id != excluir)
                .map(|(_, t)| *t)
                .min()
        })
    }
    /// Menor llegada propia a `p` o a una casilla en contacto, sin contar a `excluir`.
    /// Consulta del contrato que ningún comportamiento usa todavía.
    #[allow(dead_code)]
    pub(super) fn llegada_apoyo(&self, p: Posicion, excluir: Option<IdFicha>) -> Option<u8> {
        let mut candidatas = self.escena.vecinos(p);
        candidatas.push(p);
        candidatas
            .iter()
            .filter_map(|q| self.casillas.get(q))
            .flat_map(|c| c.propios.iter())
            .filter(|(id, _)| Some(**id) != excluir)
            .map(|(_, t)| *t)
            .min()
    }
    /// Llegada de una ficha propia para pararse en `p`.
    pub(super) fn llegada_propia(&self, ficha: IdFicha, p: Posicion) -> Option<u8> {
        self.casillas
            .get(&p)
            .and_then(|c| c.propios.get(&ficha).copied())
    }
    /// Vecinas de `p` en contacto que alguna fuente rival alcanza en el horizonte,
    /// limitadas a la cantidad de fuentes distintas que las alcanzan.
    #[cfg(test)]
    pub(super) fn atacantes_simultaneos(&self, p: Posicion, horizonte: u8) -> u8 {
        let mut casillas = 0u8;
        let mut fuentes = BTreeSet::new();
        for q in self.escena.vecinos(p) {
            let llegan: Vec<_> = self
                .alcance_rival
                .iter()
                .filter(|(_, t)| t.get(&q).is_some_and(|t| *t <= horizonte))
                .map(|(id, _)| *id)
                .collect();
            if !llegan.is_empty() {
                casillas += 1;
                fuentes.extend(llegan);
            }
        }
        casillas.min(u8::try_from(fuentes.len()).unwrap_or(u8::MAX))
    }
    #[cfg(test)]
    pub(super) fn brechas(&self) -> Vec<Posicion> {
        self.casillas
            .iter()
            .filter(|(_, c)| c.brecha)
            .map(|(p, _)| *p)
            .collect()
    }
    pub(super) fn alcanza_por_desborde(&self, p: Posicion) -> bool {
        self.casillas.get(&p).is_some_and(|c| c.desborde)
    }
    #[cfg(test)]
    pub(super) fn controlada(&self, p: Posicion) -> bool {
        self.casillas
            .get(&p)
            .is_some_and(|c| !c.controlada_por.is_empty())
    }
    /// Casilla en contacto con `blanco` a la que `ficha` llega antes que
    /// cualquier apoyo de `blanco`.
    pub(super) fn apertura(&self, ficha: IdFicha, blanco: IdFicha) -> Option<Posicion> {
        let destino = self.posicion(blanco)?;
        self.escena
            .vecinos(destino)
            .into_iter()
            .filter_map(|q| {
                let propia = self.llegada_propia(ficha, q)?;
                let apoyo = self.llegada_rival_sin(q, blanco).unwrap_or(u8::MAX);
                (propia < apoyo).then_some((propia, q))
            })
            .min()
            .map(|(_, q)| q)
    }
    /// Primer paso de una ruta que minimiza `pasos + 4 × casillas de control
    /// rival atravesadas`, hasta una casilla que cumpla `meta`.
    #[cfg(test)]
    pub(super) fn ruta_con_riesgo(
        &self,
        ficha: IdFicha,
        meta: impl Fn(Posicion) -> bool,
    ) -> Option<Posicion> {
        use std::cmp::Reverse;
        use std::collections::BinaryHeap;
        let origen = self.posicion(ficha)?;
        if meta(origen) {
            return None;
        }
        let lado = self.escena.ficha(ficha)?.aliado;
        let mut costes: BTreeMap<Posicion, (u32, Posicion)> =
            BTreeMap::from([(origen, (0, origen))]);
        let mut cola = BinaryHeap::from([Reverse((0u32, origen))]);
        while let Some(Reverse((coste, a))) = cola.pop() {
            if costes[&a].0 != coste {
                continue;
            }
            if a != origen && meta(a) {
                return Some(costes[&a].1);
            }
            for b in self.escena.vecinos_caminables(a) {
                match self.escena.puede_ocupar(b, Some(ficha)) {
                    Ok(()) => {}
                    Err(ImpedimentoOcupacion::Ficha(otra))
                        if self.escena.ficha(otra).is_some_and(|f| f.aliado == lado)
                            && !meta(b) => {}
                    Err(_) => continue,
                }
                let riesgo = if self.control_rival.contains(&b) {
                    4
                } else {
                    0
                };
                let nuevo = coste + 1 + riesgo;
                if costes.get(&b).is_some_and(|&(previo, _)| previo <= nuevo) {
                    continue;
                }
                let primero = if a == origen { b } else { costes[&a].1 };
                costes.insert(b, (nuevo, primero));
                cola.push(Reverse((nuevo, b)));
            }
        }
        None
    }
    pub(super) fn vecinos(&self, p: Posicion) -> Vec<Posicion> {
        self.escena.vecinos(p)
    }
    /// Casillas observables con su llegada rival mínima y la marca de brecha.
    pub(super) fn resumen(&self) -> impl Iterator<Item = (Posicion, Option<u8>, bool)> + '_ {
        self.casillas
            .iter()
            .map(|(p, c)| (*p, c.rivales.values().copied().min(), c.brecha))
    }
}

/// Camino de aumento de Kuhn: intenta dar a la casilla `q` una ficha propia.
fn aumentar(
    q: Posicion,
    control: &BTreeMap<Posicion, BTreeSet<IdFicha>>,
    pareja_de_ficha: &mut BTreeMap<IdFicha, Posicion>,
    visitadas: &mut BTreeSet<IdFicha>,
) -> bool {
    let Some(candidatas) = control.get(&q) else {
        return false;
    };
    for &f in candidatas {
        if !visitadas.insert(f) {
            continue;
        }
        let libre = match pareja_de_ficha.get(&f).copied() {
            None => true,
            Some(otra) => aumentar(otra, control, pareja_de_ficha, visitadas),
        };
        if libre {
            pareja_de_ficha.insert(f, q);
            return true;
        }
    }
    false
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::{
        ActorInicial, DatosInicialesMundo, Fecha, IdLugar, IdMapa, LugarInicial, Mes,
        UbicacionActor,
    };
    struct Dado;
    impl FuenteAzar for Dado {
        fn elegir_indice(
            &mut self,
            _: NonZeroUsize,
        ) -> Result<usize, crate::azar::ErrorFuenteAzar> {
            Ok(0)
        }
    }
    fn actor(i: usize) -> IdActor {
        IdActor::desde_posicion(i).unwrap()
    }
    /// Campo abierto de 31 × 17, todo visible, con `grupo` atacantes y
    /// `defensores` defensores (el primero es el objetivo).
    fn campo(grupo: usize, defensores: usize) -> Encuentro {
        let n = grupo + defensores;
        let lugar = IdLugar::desde_posicion(0).unwrap();
        let mundo = Mundo::nuevo(DatosInicialesMundo {
            colectivos: vec![],
            mapa: IdMapa::desde_posicion(0).unwrap(),
            fecha: Fecha::nueva(2026, Mes::Enero, 1).unwrap(),
            lugares: vec![LugarInicial {
                id: lugar,
                caracteristicas: vec![],
            }],
            actores: (0..n)
                .map(|i| ActorInicial {
                    id: actor(i),
                    ubicacion: UbicacionActor::EnLugar(lugar),
                    caracteristicas: vec![],
                })
                .collect(),
            actor_jugador: actor(0),
            companeros: (1..grupo.max(2)).map(actor).collect(),
            variables_globales: vec![],
            relaciones: vec![],
        })
        .unwrap();
        let grupo_ids: Vec<_> = (0..grupo).map(actor).collect();
        let defensores_ids: Vec<_> = (grupo + 1..n).map(actor).collect();
        let mut e = Encuentro::nuevo_con_escenario(
            &mundo,
            &grupo_ids,
            actor(grupo),
            &defensores_ids,
            &mut Dado,
            Escenario::Playa,
        )
        .unwrap();
        let (ancho, alto) = (e.ancho, e.alto);
        for z in 0..e.altura {
            for y in 0..alto {
                for x in 0..ancho {
                    let i = usize::from((z * alto + y) * ancho + x);
                    e.celdas[i] = if z == 0 { Celda::Suelo } else { Celda::Aire };
                }
            }
        }
        e.elementos.clear();
        e.contexto.espacios.truncate(1);
        e.contexto.espacios[0].max.x = ancho - 1;
        e.contexto.conexiones.retain(|c| c.salida);
        e.contexto.pasos.clear();
        e.espacios_descubiertos = BTreeSet::from([IdEspacio(0)]);
        // Fichas fuera del tablero hasta ubicarlas.
        for (k, f) in e.fichas.iter_mut().enumerate() {
            f.posicion = Posicion {
                x: k as u16,
                y: 0,
                z: 1,
            };
        }
        e.recordar_terreno();
        e
    }
    fn muro(e: &mut Encuentro, x: u16, y: u16) {
        for z in 0..=2 {
            let i = usize::from((z * e.alto + y) * e.ancho + x);
            e.celdas[i] = Celda::Muro;
        }
    }
    fn p(x: u16, y: u16) -> Posicion {
        Posicion { x, y, z: 1 }
    }
    /// Muro vertical en x = 10 con un hueco en las filas indicadas.
    fn pared_con_hueco(e: &mut Encuentro, hueco: std::ops::RangeInclusive<u16>) {
        for y in 0..e.alto {
            if !hueco.contains(&y) {
                muro(e, 10, y);
            }
        }
        e.recordar_terreno();
    }
    fn ubicar(e: &mut Encuentro, i: usize, x: u16, y: u16) {
        e.fichas[i].posicion = p(x, y);
    }
    /// Los defensores leen el tablero (bando `false`); el grupo es la fuente.
    fn mapa_defensores(e: &Encuentro) -> MapaPeligro {
        MapaPeligro::calcular(e, false, &BTreeMap::new())
    }

    #[test]
    fn peligro_freno_pasillo_de_ancho_uno() {
        // 1 atacante, objetivo y 1 defensor.
        let mut e = campo(1, 2);
        pared_con_hueco(&mut e, 8..=8);
        ubicar(&mut e, 0, 2, 8);
        ubicar(&mut e, 1, 28, 2); // objetivo, lejos
        ubicar(&mut e, 2, 11, 8); // defensor detrás del hueco
        let m = mapa_defensores(&e);
        assert!(m.brechas().is_empty());
        for y in 0..e.alto {
            for x in 12..e.ancho {
                assert!(!m.alcanza_por_desborde(p(x, y)));
                let alcanzada = m.alcance_rival.values().any(|t| t.contains_key(&p(x, y)));
                assert!(!alcanzada, "({x},{y}) no debería alcanzarse");
            }
        }
        // El hueco se alcanza y desde él se ataca al defensor.
        assert_eq!(m.llegada_rival(p(11, 8)), Some(8));
    }

    #[test]
    fn peligro_capacidad_pasillo_de_ancho_tres() {
        let mut e = campo(1, 2);
        pared_con_hueco(&mut e, 7..=9);
        ubicar(&mut e, 0, 2, 8);
        ubicar(&mut e, 1, 28, 2);
        ubicar(&mut e, 2, 11, 8);
        let m = mapa_defensores(&e);
        assert_eq!(m.brechas().len(), 2);
        assert!(m.alcanza_por_desborde(p(15, 8)));
        assert!(m.llegada_rival(p(15, 8)).is_some());
    }

    #[test]
    fn peligro_campo_abierto_un_defensor() {
        // 8 atacantes alrededor, a distancia.
        let mut e = campo(8, 2);
        let lugares = [
            (5, 3),
            (15, 1),
            (25, 3),
            (27, 8),
            (25, 13),
            (15, 15),
            (5, 13),
            (3, 8),
        ];
        for (i, (x, y)) in lugares.into_iter().enumerate() {
            ubicar(&mut e, i, x, y);
        }
        ubicar(&mut e, 8, 29, 1); // objetivo
        ubicar(&mut e, 9, 15, 8); // defensor solo
        let m = mapa_defensores(&e);
        assert_eq!(m.atacantes_simultaneos(p(15, 8), 20), 8);
        // Un solo defensor cierra una de las ocho casillas: el resto son brechas.
        let anillo = m
            .brechas()
            .into_iter()
            .filter(|q| distancia(*q, p(15, 8)) == 1)
            .count();
        assert_eq!(anillo, 7);
        // Con un solo atacante, el límite por fuentes distintas manda.
        let mut solo = campo(1, 2);
        ubicar(&mut solo, 0, 3, 8);
        ubicar(&mut solo, 1, 29, 1);
        ubicar(&mut solo, 2, 15, 8);
        assert_eq!(
            mapa_defensores(&solo).atacantes_simultaneos(p(15, 8), 20),
            1
        );
    }

    #[test]
    fn peligro_tiempos_coinciden_con_pasos_y_la_hipotesis_no_muta() {
        let mut e = campo(1, 2);
        ubicar(&mut e, 0, 2, 8);
        ubicar(&mut e, 1, 28, 2);
        ubicar(&mut e, 2, 20, 8);
        let antes = e.clone();
        let m = mapa_defensores(&e);
        let rutas = e.mapa_rutas_fisicas(0);
        let atacante = e.fichas[0].id;
        for (q, (coste, _)) in rutas.iter().filter(|(q, _)| q.x < 17) {
            assert_eq!(
                m.alcance_rival[&atacante].get(q).map(|t| u32::from(*t)),
                Some(*coste),
                "{q:?}"
            );
        }
        let defensor = e.fichas[2].id;
        let hipotesis = BTreeMap::from([(defensor, p(10, 8))]);
        let imaginado = MapaPeligro::calcular(&e, false, &hipotesis);
        assert_eq!(e, antes);
        assert!(imaginado.controlada(p(9, 8)));
        assert!(!m.controlada(p(9, 8)));
    }

    #[test]
    fn peligro_fuente_oculta_no_proyecta() {
        let mut e = campo(1, 2);
        ubicar(&mut e, 0, 2, 8);
        ubicar(&mut e, 1, 28, 2);
        ubicar(&mut e, 2, 25, 8);
        // El grupo lee el tablero; el defensor queda en un espacio sin descubrir.
        e.contexto.espacios[0].max.x = 15;
        e.contexto.espacios.push(EspacioLocal {
            id: IdEspacio(1),
            nombre: "oculto".into(),
            min: Posicion { x: 16, y: 0, z: 0 },
            max: Posicion {
                x: e.ancho - 1,
                y: e.alto - 1,
                z: e.altura - 1,
            },
        });
        let m = MapaPeligro::calcular(&e, true, &BTreeMap::new());
        assert!(m.fuentes.is_empty());
        assert_eq!(m.llegada_rival(p(3, 8)), None);
        e.espacios_descubiertos.insert(IdEspacio(1));
        e.contexto.conexiones.push(ConexionLocal {
            id: IdConexion(5),
            desde: IdEspacio(0),
            hasta: IdEspacio(1),
            recorrido: vec![p(15, 8)],
            control: None,
            salida: false,
        });
        e.recordar_terreno();
        let visible = MapaPeligro::calcular(&e, true, &BTreeMap::new());
        assert_eq!(visible.fuentes.len(), 2);
    }

    #[test]
    fn peligro_apertura_y_ruta_con_riesgo() {
        let mut e = campo(1, 3);
        ubicar(&mut e, 0, 5, 8);
        ubicar(&mut e, 1, 9, 8); // jefe rival, cerca
        ubicar(&mut e, 2, 25, 8); // compañero del jefe, lejos
        ubicar(&mut e, 3, 26, 9);
        let grupo = MapaPeligro::calcular(&e, true, &BTreeMap::new());
        let atacante = e.fichas[0].id;
        let jefe = e.fichas[1].id;
        assert!(grupo.apertura(atacante, jefe).is_some());
        // Con el apoyo pegado al jefe ya no hay apertura.
        ubicar(&mut e, 2, 10, 7);
        ubicar(&mut e, 3, 10, 9);
        let cerrado = MapaPeligro::calcular(&e, true, &BTreeMap::new());
        assert!(cerrado.apertura(atacante, jefe).is_none());
        let destino = e.fichas[1].posicion;
        let primero = cerrado
            .ruta_con_riesgo(atacante, |q| cerrado.escena.contacto(q, destino))
            .unwrap();
        assert_eq!(distancia(primero, e.fichas[0].posicion), 1);
    }
}
