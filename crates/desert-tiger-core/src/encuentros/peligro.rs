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
    #[cfg(test)]
    fn iter(&self) -> impl Iterator<Item = (Posicion, u8)> + '_ {
        self.alcanzadas.iter().copied()
    }
}

/// Pulsos que se sigue mirando después de tocar al otro grupo: lo que pasa
/// alrededor del contacto (levantar a un caído, escoltar, abrirse paso).
const MARGEN_AMENAZA: u8 = 5;
/// Más allá de esto, la amenaza no cuenta: está lejos.
const HORIZONTE_AMENAZA: u8 = super::postura::HORIZONTE_EXPOSICION;

/// Pulsos en que un rival se para junto a una casilla para golpearla el
/// próximo pulso: da un paso y golpea.
const ALCANCE_INMEDIATO: u8 = 1;

/// Una punta del frente: la casilla pegada a uno de los nuestros por donde
/// entraría un rival, y cuándo.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Punta {
    pub rival: IdFicha,
    pub casilla: Posicion,
    pub llegada: u8,
}

/// La amenaza entre grupos, leída por un bando (PLAN-2026-089): las vías por
/// las que cada rival llega a atacarnos y lo que tardan los nuestros en
/// llegar a ellos. Cada búsqueda para poco después de tocar al otro grupo:
/// mira entre los grupos y alrededor del contacto, no el tablero entero.
#[derive(Clone, Debug)]
pub(super) struct MapaPeligro<'a> {
    escena: Perspectiva<'a>,
    /// Llegada de cada rival para pararse en cada casilla de su vía.
    /// Con el alcance de su golpe (contrato 18, §6.2).
    alcance_rival: Vec<(IdFicha, Tiempos, u8)>,
    /// Llegada de cada ficha propia para pararse en cada casilla.
    alcance_propio: Vec<(IdFicha, Tiempos)>,
    /// Las puntas de las vías de ataque.
    frente: Vec<Punta>,
    fuentes: Vec<IdFicha>,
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
        let mut mapa = Self {
            escena,
            alcance_rival: Vec::new(),
            alcance_propio: Vec::new(),
            frente: Vec::new(),
            fuentes,
        };
        // El control de cada bando: las casillas pegadas a sus fichas. Frena
        // al otro y es la meta de sus vías.
        let control = |ids: &[IdFicha], m: &Self| -> BTreeSet<Posicion> {
            ids.iter()
                .filter_map(|id| m.posicion(*id))
                .flat_map(|p| m.escena.contactos(p))
                .collect()
        };
        let propio = control(&propios, &mapa);
        let rival = control(&mapa.fuentes, &mapa);
        for &s in &mapa.fuentes.clone() {
            let (tiempos, puntas) = mapa.inundar(s, &propio, false);
            mapa.frente
                .extend(puntas.into_iter().map(|(casilla, llegada)| Punta {
                    rival: s,
                    casilla,
                    llegada,
                }));
            let alcance = enc.ficha(s).map_or(1, Encuentro::alcance_golpe);
            mapa.alcance_rival.push((s, tiempos, alcance));
        }
        for &id in &propios {
            let (tiempos, _) = mapa.inundar(id, &rival, true);
            mapa.alcance_propio.push((id, tiempos));
        }
        mapa
    }

    /// Cuántos rivales del bando `bando_aliado` (de los que ve y `cuenta`)
    /// pueden golpear cada casilla el próximo pulso: los que en
    /// `ALCANCE_INMEDIATO` pulsos se paran en contacto con ella. Es el
    /// primer pulso de `inundar`, con sus mismas reglas de paso, sin armar el
    /// mapa entero: alcanza con eso y se pide en cada pulso.
    pub(super) fn alcanzan_pronto(
        enc: &Encuentro,
        bando_aliado: bool,
        cuenta: impl Fn(IdFicha) -> bool,
    ) -> BTreeMap<Posicion, u8> {
        let mut capa: BTreeMap<Posicion, u8> = BTreeMap::new();
        let miembros: Vec<&Ficha> = enc
            .fichas
            .iter()
            .filter(|f| f.aliado == bando_aliado && f.pelea())
            .collect();
        let Some(escena) = miembros.first().and_then(|f| enc.perspectiva_de(f.id)) else {
            return capa;
        };
        let fuentes = enc.fichas.iter().filter(|r| {
            r.aliado != bando_aliado
                && r.pelea()
                && cuenta(r.id)
                && miembros
                    .iter()
                    .any(|m| enc.participante_observable_por(m, r))
        });
        for r in fuentes {
            let Some(inicio) = escena.ficha(r.id).map(|f| f.posicion) else {
                continue;
            };
            // `puede_ocupar` de `inundar`: el terreno y la primera ficha
            // capaz (no la fuente) que ocupa la columna.
            let libre = |b: Posicion| {
                escena.transitable_abriendo(b)
                    && escena
                        .fichas()
                        .iter()
                        .filter(|f| f.id != r.id && f.puede_actuar())
                        .find(|f| {
                            f.posicion.x == b.x
                                && f.posicion.y == b.y
                                && f.posicion.z.abs_diff(b.z) < 2
                        })
                        .is_none_or(|f| f.aliado == r.aliado)
            };
            // Como en `inundar`, quien ya está en el control del bando (pegado
            // a uno de los suyos) queda trabado: golpea desde donde está.
            let trabado = miembros.iter().filter_map(|m| escena.ficha(m.id)).any(|m| {
                escena
                    .contactos(m.posicion)
                    .into_iter()
                    .any(|c| c == inicio)
            });
            let pasos = escena.pasos(inicio);
            let paradas = std::iter::once(inicio).chain(
                pasos
                    .iter()
                    .filter(|_| !trabado)
                    .filter(|&&(b, clase)| clase.pulsos() <= ALCANCE_INMEDIATO && libre(b))
                    .map(|&(b, _)| b),
            );
            // Desde cada parada pega en contacto o, con lanza, a dos.
            let lancero = Encuentro::alcance_golpe(r) >= 2;
            let golpea: BTreeSet<Posicion> = paradas
                .flat_map(|a| {
                    let a_dos = if lancero {
                        escena.a_dos(a)
                    } else {
                        mundo::terreno::Vecinos::nuevo()
                    };
                    escena.contactos(a).into_iter().chain(a_dos)
                })
                .collect();
            for q in golpea {
                let n = capa.entry(q).or_insert(0);
                *n = n.saturating_add(1);
            }
        }
        capa
    }

    fn posicion(&self, id: IdFicha) -> Option<Posicion> {
        self.escena.ficha(id).map(|f| f.posicion)
    }

    /// Llegadas desde la ficha `origen`, contando cada paso con sus pulsos
    /// (`ClasePaso::pulsos`): una puerta cerrada se abre y se pasa en dos.
    /// `meta` es el control del otro bando: frena y es adonde va la vía. La
    /// búsqueda sigue `MARGEN_AMENAZA` pulsos después de tocar la meta, o
    /// hasta `HORIZONTE_AMENAZA` si no la toca. Devuelve también las puntas:
    /// las casillas de la meta tocadas primero.
    fn inundar(
        &self,
        origen: IdFicha,
        meta: &BTreeSet<Posicion>,
        propio: bool,
    ) -> (Tiempos, Vec<(Posicion, u8)>) {
        let Some(ficha) = self.escena.ficha(origen) else {
            return Default::default();
        };
        let lado = ficha.aliado;
        let inicio = ficha.posicion;
        let dims = mundo::terreno::Terreno::dimensiones(&self.escena);
        let mut tiempos = Tiempos::nuevo(dims);
        let mut puntas = Vec::new();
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
        let mut limite = HORIZONTE_AMENAZA;
        // Un salto solo cuenta hacia destinos que no se alcanzan sin saltar
        // desde esta fuente (contrato 17 §6.5): si caminando se llega, el
        // salto no es un atajo de llegada. Perezoso, como en las rutas físicas.
        let mut alcanzables_sin_salto: Option<std::collections::BTreeSet<Posicion>> = None;
        // Los pasos cuestan 1 o 2: una cola por pulso de llegada alcanza.
        let mut colas: [VecDeque<Posicion>; 3] = Default::default();
        colas[0].push_back(inicio);
        let mut t = 0u8;
        while t <= limite && colas.iter().any(|c| !c.is_empty()) {
            let actual = usize::from(t % 3);
            while let Some(a) = colas[actual].pop_front() {
                if tiempos.contains_key(&a) {
                    continue;
                }
                tiempos.insertar(a, t);
                // El origen controlado también queda trabado; el propio puede salir.
                if meta.contains(&a) && (a != inicio || !propio) {
                    if puntas.is_empty() || puntas.iter().all(|(_, u)| *u == t) {
                        puntas.push((a, t));
                        limite = limite.min(t.saturating_add(MARGEN_AMENAZA));
                    }
                    continue;
                }
                for &(b, clase) in self.escena.pasos(a).iter() {
                    if matches!(clase, mundo::terreno::ClasePaso::Saltar(_))
                        && match (self.escena.componente(inicio), self.escena.componente(b)) {
                            (Some(co), Some(cd)) => co == cd,
                            _ => false,
                        }
                    {
                        continue;
                    }
                    if matches!(clase, mundo::terreno::ClasePaso::Saltar(_)) {
                        let alcanzables =
                            alcanzables_sin_salto.get_or_insert_with(|| {
                                let mut vistos = std::collections::BTreeSet::from([inicio]);
                                let mut pila = vec![inicio];
                                while let Some(x) = pila.pop() {
                                    for &(bb, cc) in self.escena.pasos(x).iter() {
                                        if !matches!(cc, mundo::terreno::ClasePaso::Saltar(_))
                                            && (self.escena.transitable_abriendo(bb)
                                                || mundo::terreno::apoyado_transitable(
                                                    &self.escena,
                                                    bb,
                                                ))
                                            && vistos.insert(bb)
                                        {
                                            pila.push(bb);
                                        }
                                    }
                                }
                                vistos
                            });
                        if alcanzables.contains(&b) {
                            continue;
                        }
                    }
                    let pulsos = clase.pulsos();
                    if tiempos.contains_key(&b) {
                        continue;
                    }
                    // `puede_ocupar`: el terreno (transitable, abriendo) y la
                    // primera ficha que ocupa la columna. Los compañeros de la
                    // fuente se mueven: no la detienen.
                    if !self.escena.transitable_abriendo(b)
                        && !mundo::terreno::apoyado_transitable(&self.escena, b)
                    {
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
        (tiempos, puntas)
    }

    // Consultas.

    /// Lo que tarda un rival con `alcance` en poder pegar en `p`: en pararse en una
    /// casilla desde la que le llega: en el cubo de golpe (también un nivel
    /// arriba o abajo, trepe una ficha o no) o, con lanza, a dos.
    fn ataque(&self, alcance: u8, tiempos: &Tiempos, p: Posicion) -> Option<u8> {
        let a_dos = if alcance >= 2 {
            self.escena.a_dos(p)
        } else {
            mundo::terreno::Vecinos::nuevo()
        };
        let mut mejor: Option<u8> = a_dos.into_iter().filter_map(|q| tiempos.tiempo(&q)).min();
        for dz in -1i32..=1 {
            for dy in -1i32..=1 {
                for dx in -1i32..=1 {
                    let q = Posicion {
                        x: (i32::from(p.x) + dx) as u16,
                        y: (i32::from(p.y) + dy) as u16,
                        z: (i32::from(p.z) + dz) as u16,
                    };
                    if mundo::terreno::a_alcance_golpe(&self.escena, q, p, 1)
                        && let Some(t) = tiempos.tiempo(&q)
                    {
                        mejor = Some(mejor.map_or(t, |m: u8| m.min(t)));
                    }
                }
            }
        }
        mejor
    }
    pub(super) fn llegada_rival(&self, p: Posicion) -> Option<u8> {
        self.alcance_rival
            .iter()
            .filter_map(|(_, t, alcance)| self.ataque(*alcance, t, p))
            .min()
    }
    /// Llegada a `p` de los rivales que `cuenta`.
    pub(super) fn llegada_rival_de(
        &self,
        p: Posicion,
        cuenta: impl Fn(IdFicha) -> bool,
    ) -> Option<u8> {
        self.alcance_rival
            .iter()
            .filter(|(id, _, _)| cuenta(*id))
            .filter_map(|(_, t, alcance)| self.ataque(*alcance, t, p))
            .min()
    }
    /// Llegada rival sin contar a `excluir`.
    pub(super) fn llegada_rival_sin(&self, p: Posicion, excluir: IdFicha) -> Option<u8> {
        self.alcance_rival
            .iter()
            .filter(|(id, _, _)| *id != excluir)
            .filter_map(|(_, t, alcance)| self.ataque(*alcance, t, p))
            .min()
    }
    /// Llegada de una ficha propia para pararse en `p`.
    pub(super) fn llegada_propia(&self, ficha: IdFicha, p: Posicion) -> Option<u8> {
        self.alcance_propio
            .iter()
            .find(|(id, _)| *id == ficha)
            .and_then(|(_, t)| t.tiempo(&p))
    }
    /// Las puntas de las vías de ataque: por dónde entraría cada rival.
    /// Su consumidor (formar el frente) llega con la dirección, etapa 6.
    #[allow(dead_code)]
    pub(super) fn frente(&self) -> &[Punta] {
        &self.frente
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
    fn mapa_defensores(e: &Encuentro) -> MapaPeligro<'_> {
        MapaPeligro::calcular(e, false, &BTreeMap::new())
    }

    #[test]
    fn peligro_la_trepada_rodea_el_pasillo() {
        // 1 atacante, objetivo y 1 defensor. Antes de trepar, el defensor
        // detrás del hueco frenaba al atacante y nada de lo que estaba detrás
        // de él se alcanzaba. Con el contrato 17 la pared baja se trepa: el
        // atacante bordea la cara del muro junto al hueco y sale al este.
        let mut e = campo(1, 2);
        pared_con_hueco(&mut e, 8..=8);
        ubicar(&mut e, 0, 2, 8);
        ubicar(&mut e, 1, 28, 2); // objetivo, lejos
        ubicar(&mut e, 2, 11, 8); // defensor detrás del hueco
        let m = mapa_defensores(&e);
        // El hueco se alcanza y desde él se ataca al defensor: es la punta.
        assert_eq!(m.llegada_rival(p(11, 8)), Some(8));
        assert!(
            m.frente()
                .iter()
                .any(|q| q.casilla == p(10, 8) && q.llegada == 8)
        );
        // Y trepando junto al hueco llega al este del muro.
        assert!(
            m.alcance_rival
                .iter()
                .any(|(_, t, _)| t.contains_key(&p(12, 8))),
            "el este del muro debería alcanzarse trepando"
        );
    }

    #[test]
    fn el_campo_de_salida_baja_hacia_el_borde_mas_cercano() {
        let mut e = campo(1, 2);
        ubicar(&mut e, 0, 5, 8);
        let c = e.campo_salida(e.fichas[0].id).unwrap();
        assert_eq!(c.distancia(p(0, 8)), 0);
        assert!(c.distancia(p(1, 8)) < c.distancia(p(2, 8)));
        // Una herida cerca del borde oeste lo vuelve peligroso: se sale por otro.
        let mut antes = e.fichas.clone();
        ubicar(&mut e, 0, 1, 8);
        antes[0].posicion = p(1, 8);
        e.fichas[0].golpes += 1;
        e.anotar_amenaza(&antes);
        let c = e.campo_salida(e.fichas[0].id).unwrap();
        assert!(c.distancia(p(0, 8)) > 0);
    }

    #[test]
    fn la_via_para_poco_despues_del_contacto() {
        let mut e = campo(1, 2);
        ubicar(&mut e, 0, 2, 8);
        ubicar(&mut e, 1, 28, 2);
        ubicar(&mut e, 2, 10, 8);
        let m = mapa_defensores(&e);
        // Toca el control del defensor a los 7 pulsos; mira 5 más y para.
        assert_eq!(m.frente().iter().map(|q| q.llegada).min(), Some(7));
        let (_, t, _) = &m.alcance_rival[0];
        assert!(t.iter().all(|(_, u)| u <= 7 + MARGEN_AMENAZA));
        assert!(!t.contains_key(&p(28, 15)));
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
                m.alcance_rival
                    .iter()
                    .find(|(id, _, _)| *id == atacante)
                    .and_then(|(_, t, _)| t.get(q))
                    .map(|t| u32::from(*t)),
                Some(*coste),
                "{q:?}"
            );
        }
        let defensor = e.fichas[2].id;
        let hipotesis = BTreeMap::from([(defensor, p(10, 8))]);
        let imaginado = MapaPeligro::calcular(&e, false, &hipotesis);
        assert_eq!(e, antes);
        // Imaginando al defensor en (10, 8), la vía lo toca antes.
        let primera = |m: &MapaPeligro| m.frente().iter().map(|q| q.llegada).min();
        assert!(primera(&imaginado) < primera(&m));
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
