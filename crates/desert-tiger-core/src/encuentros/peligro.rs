//! Mapa de peligro de un bando: tiempos de llegada rival y propia, frenados
//! por la zona de control, con capacidad, brechas y desborde.
//!
//! Es una instantánea pura: se calcula durante la decisión de un pulso y no se
//! guarda en el `Encuentro`.
use super::mundo::perspectiva::Perspectiva;
use super::*;
use std::collections::VecDeque;

/// Llegadas en pulsos, saturadas, de una fuente: tabla densa por casilla y
/// la lista de las alcanzadas. Se consulta como el `BTreeMap` que reemplaza.
#[derive(Clone, Debug, Default)]
pub(super) struct Tiempos {
    dims: Option<mundo::Dimensiones>,
    /// `SIN_TIEMPO` donde no se alcanza.
    tabla: Vec<u16>,
    alcanzadas: Vec<(Posicion, u8)>,
}

const SIN_TIEMPO: u16 = u16::MAX;

impl Tiempos {
    fn nuevo(dims: mundo::Dimensiones) -> Self {
        Self {
            dims: Some(dims),
            tabla: vec![SIN_TIEMPO; dims.total()],
            alcanzadas: Vec::new(),
        }
    }
    fn lugar(&self, p: &Posicion) -> Option<usize> {
        Some(self.dims?.casilla(*p)?.indice())
    }
    fn insertar(&mut self, p: Posicion, t: u8) {
        if let Some(i) = self.lugar(&p) {
            self.tabla[i] = u16::from(t);
            self.alcanzadas.push((p, t));
        }
    }
    #[cfg(test)]
    pub(super) fn get(&self, p: &Posicion) -> Option<&u8> {
        let i = self.lugar(p)?;
        (self.tabla[i] != SIN_TIEMPO).then(|| {
            &self
                .alcanzadas
                .iter()
                .find(|(q, _)| q == p)
                .expect("alcanzada sin entrada")
                .1
        })
    }
    pub(super) fn tiempo(&self, p: &Posicion) -> Option<u8> {
        let i = self.lugar(p)?;
        (self.tabla[i] != SIN_TIEMPO).then_some(self.tabla[i] as u8)
    }
    pub(super) fn contains_key(&self, p: &Posicion) -> bool {
        self.lugar(p).is_some_and(|i| self.tabla[i] != SIN_TIEMPO)
    }
    /// En el orden en que se alcanzaron.
    fn iter(&self) -> impl Iterator<Item = (Posicion, u8)> + '_ {
        self.alcanzadas.iter().copied()
    }
}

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
pub(super) struct MapaPeligro<'a> {
    escena: Perspectiva<'a>,
    casillas: Casillas,
    /// Llegada de cada fuente rival para pararse en cada casilla.
    alcance_rival: BTreeMap<IdFicha, Tiempos>,
    /// Casillas controladas por fichas rivales capaces y observadas.
    control_rival: BTreeSet<Posicion>,
    fuentes: Vec<IdFicha>,
    propios: Vec<IdFicha>,
}

impl<'a> MapaPeligro<'a> {
    pub(super) fn calcular(
        enc: &'a Encuentro,
        bando_aliado: bool,
        hipotesis: &BTreeMap<IdFicha, Posicion>,
    ) -> Self {
        let _perfil = crate::perfil::medir("peligro::calcular");
        let miembros: Vec<&Ficha> = enc
            .fichas
            .iter()
            .filter(|f| f.aliado == bando_aliado && f.pelea())
            .collect();
        // El conocimiento es del bando: el grupo comparte su memoria y los
        // defensores conocen su campamento entero.
        let escena = miembros
            .first()
            .and_then(|f| enc.perspectiva_de(f.id))
            .unwrap_or_else(|| enc.perspectiva_real())
            .con_posiciones(hipotesis);
        let fuentes: Vec<IdFicha> = enc
            .fichas
            .iter()
            .filter(|r| {
                r.aliado != bando_aliado
                    && r.pelea()
                    && miembros
                        .iter()
                        .any(|m| enc.participante_observable_por(m, r))
            })
            .map(|r| r.id)
            .collect();
        let propios: Vec<IdFicha> = miembros.iter().map(|f| f.id).collect();
        let escena_dims = mundo::terreno::Terreno::dimensiones(&escena);
        let mut mapa = Self {
            escena,
            casillas: Casillas::nuevo(escena_dims),
            alcance_rival: BTreeMap::new(),
            control_rival: BTreeSet::new(),
            fuentes,
            propios,
        };
        mapa.construir();
        mapa.casillas.ordenar();
        mapa
    }

    fn posicion(&self, id: IdFicha) -> Option<Posicion> {
        self.escena.ficha(id).map(|f| f.posicion)
    }
    fn casilla(&mut self, p: Posicion) -> &mut CasillaPeligro {
        self.casillas.entrada(p)
    }

    fn construir(&mut self) {
        // 1. Control propio.
        let mut control: BTreeMap<Posicion, BTreeSet<IdFicha>> = BTreeMap::new();
        for &id in &self.propios {
            let Some(p) = self.posicion(id) else { continue };
            for q in self.escena.contactos(p) {
                control.entry(q).or_default().insert(id);
            }
        }
        for (q, fichas) in &control {
            self.casilla(*q).controlada_por = fichas.clone();
        }
        for &id in &self.fuentes {
            let Some(p) = self.posicion(id) else { continue };
            self.control_rival.extend(self.escena.contactos(p));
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
                    .filter_map(|t| t.tiempo(q))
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
                let nuevas: Vec<Posicion> = segunda
                    .iter()
                    .map(|(q, _)| q)
                    .filter(|q| !antes.contains_key(q))
                    .collect();
                for q in nuevas {
                    self.casilla(q).desborde = true;
                }
                segunda
            };
            // 3. Llegada para atacar cada casilla.
            for (q, t) in tiempos.iter() {
                for p in self.escena.contactos(q) {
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
            for (q, t) in tiempos.iter() {
                self.casilla(q).propios.insert(id, t);
            }
        }
    }

    /// Llegadas desde la ficha `origen`, contando cada paso con sus pulsos
    /// (`ClasePaso::pulsos`): una puerta cerrada se abre y se pasa en dos.
    fn inundar(&self, origen: IdFicha, freno: &BTreeSet<Posicion>, propio: bool) -> Tiempos {
        let Some(ficha) = self.escena.ficha(origen) else {
            return Tiempos::default();
        };
        let lado = ficha.aliado;
        let inicio = ficha.posicion;
        let dims = mundo::terreno::Terreno::dimensiones(&self.escena);
        let mut tiempos = Tiempos::nuevo(dims);
        // Lo que `puede_ocupar` mira de las fichas: las capaces, salvo el
        // origen, en orden; agrupadas por columna para no recorrerlas todas
        // en cada paso.
        let ancho = usize::from(dims.ancho);
        let mut columnas: Vec<Vec<&Ficha>> = vec![Vec::new(); ancho * usize::from(dims.alto)];
        for f in self
            .escena
            .fichas()
            .iter()
            .filter(|f| f.id != origen && f.puede_actuar())
        {
            if let Some(c) =
                columnas.get_mut(usize::from(f.posicion.y) * ancho + usize::from(f.posicion.x))
            {
                c.push(f);
            }
        }
        // Los pasos cuestan 1 o 2: una cola por pulso de llegada alcanza.
        let mut colas: [VecDeque<Posicion>; 3] = Default::default();
        colas[0].push_back(inicio);
        let mut t = 0u8;
        while colas.iter().any(|c| !c.is_empty()) {
            let actual = usize::from(t % 3);
            while let Some(a) = colas[actual].pop_front() {
                if tiempos.contains_key(&a) {
                    continue;
                }
                tiempos.insertar(a, t);
                // El origen controlado también queda trabado; el propio puede salir.
                if freno.contains(&a) && (a != inicio || !propio) {
                    continue;
                }
                for &(b, pulsos) in self.escena.pasos(a).iter() {
                    if tiempos.contains_key(&b) {
                        continue;
                    }
                    // `puede_ocupar`: el terreno (transitable, abriendo) y la
                    // primera ficha que ocupa la columna. Los compañeros de la
                    // fuente se mueven: no la detienen.
                    if !self.escena.transitable_abriendo(b) {
                        continue;
                    }
                    let ocupante = columnas
                        .get(usize::from(b.y) * ancho + usize::from(b.x))
                        .and_then(|c| c.iter().find(|f| f.posicion.z.abs_diff(b.z) < 2));
                    if ocupante.is_some_and(|f| f.aliado != lado) {
                        continue;
                    }
                    if t.checked_add(pulsos).is_some() {
                        colas[usize::from((t + pulsos) % 3)].push_back(b);
                    }
                }
            }
            match t.checked_add(1) {
                Some(n) => t = n,
                None => break,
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
        let mut candidatas = self.escena.contactos(p).to_vec();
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
        for q in self.escena.contactos(p) {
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
            .map(|(p, _)| p)
            .collect()
    }
    #[cfg(test)]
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
            .contactos(destino)
            .into_iter()
            .filter_map(|q| {
                let propia = self.llegada_propia(ficha, q)?;
                let apoyo = self.llegada_rival_sin(q, blanco).unwrap_or(u8::MAX);
                (propia < apoyo).then_some((propia, q))
            })
            .min()
            .map(|(_, q)| q)
    }
    pub(super) fn vecinos(&self, p: Posicion) -> mundo::terreno::Vecinos {
        self.escena.vecinos(p)
    }
    pub(super) fn contactos(&self, p: Posicion) -> mundo::terreno::Vecinos {
        self.escena.contactos(p)
    }
    /// Casillas observables con su llegada rival mínima y la marca de brecha.
    pub(super) fn resumen(&self) -> impl Iterator<Item = (Posicion, Option<u8>, bool)> + '_ {
        self.casillas
            .iter()
            .map(|(p, c)| (p, c.rivales.values().copied().min(), c.brecha))
    }
}

/// Las casillas del mapa con algo anotado, en una tabla densa. Se recorren
/// en el orden de `Posicion`, como el `BTreeMap` que reemplaza.
#[derive(Clone, Debug)]
struct Casillas {
    dims: mundo::Dimensiones,
    /// Lugar de cada casilla en `datos`, o `u32::MAX`.
    lugar: Vec<u32>,
    datos: Vec<(Posicion, CasillaPeligro)>,
}

impl Casillas {
    fn nuevo(dims: mundo::Dimensiones) -> Self {
        Self {
            dims,
            lugar: vec![u32::MAX; dims.total()],
            datos: Vec::new(),
        }
    }
    fn entrada(&mut self, p: Posicion) -> &mut CasillaPeligro {
        let c = self
            .dims
            .casilla(p)
            .expect("casilla de peligro fuera del tablero")
            .indice();
        if self.lugar[c] == u32::MAX {
            self.lugar[c] = self.datos.len() as u32;
            self.datos.push((p, CasillaPeligro::default()));
        }
        &mut self.datos[self.lugar[c] as usize].1
    }
    /// Deja `datos` en el orden de `Posicion`.
    fn ordenar(&mut self) {
        self.datos.sort_by_key(|(p, _)| *p);
        for (i, (p, _)) in self.datos.iter().enumerate() {
            let c = self.dims.casilla(*p).expect("dentro").indice();
            self.lugar[c] = i as u32;
        }
    }
    fn get(&self, p: &Posicion) -> Option<&CasillaPeligro> {
        let c = self.dims.casilla(*p)?.indice();
        let i = *self.lugar.get(c)?;
        (i != u32::MAX).then(|| &self.datos[i as usize].1)
    }
    fn iter(&self) -> impl Iterator<Item = (Posicion, &CasillaPeligro)> + '_ {
        self.datos.iter().map(|(p, c)| (*p, c))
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
        let mut e = Encuentro::fijo_matar(
            &mundo,
            &grupo_ids,
            actor(grupo),
            &defensores_ids,
            &mut Dado,
            RecetaDePrueba::Costa,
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
        e.estructura_cambiada();
        e.espacios_descubiertos = BTreeSet::from([IdEspacio(0)]);
        e.abrir_combate();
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
        e.estructura_cambiada();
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
        e.estructura_cambiada();
        e.recordar_terreno();
        let visible = MapaPeligro::calcular(&e, true, &BTreeMap::new());
        assert_eq!(visible.fuentes.len(), 2);
    }

    #[test]
    fn peligro_apertura_sobre_el_jefe() {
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
    }
}
