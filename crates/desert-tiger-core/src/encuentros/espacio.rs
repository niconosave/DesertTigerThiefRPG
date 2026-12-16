//! Geometría, ocupación y navegación del escenario local.
use super::*;
use mundo::terreno::{self, Terreno};
#[cfg(test)]
thread_local! {pub(super) static BUSQUEDAS_PRUEBA: std::cell::Cell<usize> = const {std::cell::Cell::new(0)};}

impl Encuentro {
    pub fn terreno(&self, p: Posicion) -> Option<Celda> {
        if p.x >= self.ancho || p.y >= self.alto || p.z >= self.altura {
            None
        } else {
            self.celdas
                .get(usize::from(((p.z * self.alto + p.y) * self.ancho) + p.x))
                .copied()
        }
    }

    pub fn voxeles(&self) -> impl Iterator<Item = (Posicion, Celda)> + '_ {
        (0..self.altura).flat_map(move |z| {
            (0..self.alto).flat_map(move |y| {
                (0..self.ancho).filter_map(move |x| {
                    let p = Posicion { x, y, z };
                    self.terreno(p).map(|v| (p, v))
                })
            })
        })
    }

    pub fn validar_geometria(&self) -> Result<(), ErrorGeometria> {
        use ErrorGeometria::*;
        if !(1..=MAX_ANCHO).contains(&self.ancho)
            || !(1..=MAX_PROFUNDIDAD).contains(&self.alto)
            || !(1..=MAX_ALTURA).contains(&self.altura)
            || self.celdas.len()
                != usize::from(self.ancho) * usize::from(self.alto) * usize::from(self.altura)
            || self.fichas.len() > 32
            || self.elementos.len() > 512
            || self.contexto.espacios.len() > 128
            || self.contexto.conexiones.len() > 256
        {
            return Err(VolumenInvalido);
        }
        if !self.suelo(self.entrada) {
            return Err(PerfilNoCabe(self.entrada));
        }
        let mut ids = BTreeSet::new();
        let mut ocupados = BTreeSet::new();
        for f in &self.fichas {
            if !ids.insert(f.id)
                || f.transportado_por
                    .is_some_and(|id| id == f.id || self.ficha(id).is_none())
            {
                return Err(ReferenciaInvalida);
            }
            if f.salio || f.transportado_por.is_some() {
                continue;
            }
            if !self.suelo(f.posicion) {
                return Err(PerfilNoCabe(f.posicion));
            }
            if f.puede_actuar() {
                for z in f.posicion.z..=f.posicion.z + 1 {
                    let p = Posicion { z, ..f.posicion };
                    if self.puerta_cerrada_en(p).is_some()
                        || self.obstaculo_en(p).is_some()
                        || !ocupados.insert(p)
                    {
                        return Err(VolumenOcupado(f.id));
                    }
                }
            }
        }
        // El transporte es una relación dirigida: sus cadenas no pueden cerrarse.
        for ficha in &self.fichas {
            let mut vistos = BTreeSet::new();
            let mut actual = Some(ficha.id);
            while let Some(id) = actual {
                if !vistos.insert(id) {
                    return Err(ReferenciaInvalida);
                }
                actual = self.ficha(id).ok_or(ReferenciaInvalida)?.transportado_por;
            }
        }
        let espacios: BTreeSet<_> = self.contexto.espacios.iter().map(|e| e.id).collect();
        let conexiones: BTreeSet<_> = self.contexto.conexiones.iter().map(|c| c.id).collect();
        let elementos: BTreeSet<_> = self.elementos.iter().map(|e| e.id).collect();
        if espacios.len() != self.contexto.espacios.len()
            || conexiones.len() != self.contexto.conexiones.len()
            || elementos.len() != self.elementos.len()
            || self.contexto.espacios.iter().any(|e| {
                self.terreno(e.min).is_none()
                    || self.terreno(e.max).is_none()
                    || e.min.x > e.max.x
                    || e.min.y > e.max.y
                    || e.min.z > e.max.z
            })
            || self.elementos.iter().any(|e| {
                e.alto == 0
                    || e.envolvente().is_none()
                    || (matches!(e.clase, ClaseElemento::PresenciaProbable) == e.definido)
                    || self.terreno(e.posicion).is_none()
                    || e.posicion.z.saturating_add(e.alto) > self.altura
                    || match e.clase {
                        ClaseElemento::PuertaManual { conexion, .. } => {
                            e.alto != 2
                                || !self.suelo(e.posicion)
                                || !self.contexto.conexiones.iter().any(|c| {
                                    c.id == conexion
                                        && c.control == Some(e.id)
                                        && c.recorrido.contains(&e.posicion)
                                })
                        }
                        _ => false,
                    }
            })
            || self.objetivo.is_some_and(|id| !ids.contains(&id))
            || self.botin.as_ref().is_some_and(|b| {
                !b.fuera
                    && b.portador.is_none()
                    && (!self.suelo(b.posicion) || self.obstaculo_en_perfil(b.posicion).is_some())
            })
            || self
                .botin
                .as_ref()
                .and_then(|b| b.portador)
                .is_some_and(|id| !ids.contains(&id))
            || self
                .referencias
                .values()
                .any(|&p| self.terreno(p).is_none())
            || self.contexto.conexiones.iter().any(|c| {
                !espacios.contains(&c.desde)
                    || !espacios.contains(&c.hasta)
                    || c.control.is_some_and(|id| {
                        !self.elementos.iter().any(|e| {
                            e.id == id
                                && matches!(e.clase,
                                ClaseElemento::PuertaManual { conexion, .. } if conexion == c.id)
                        })
                    })
                    || c.recorrido.is_empty()
                    || c.recorrido.iter().any(|&p| !self.suelo(p))
                    || c.recorrido.windows(2).any(|p| {
                        if p[0].z == p[1].z {
                            !self.contacto(p[0], p[1])
                        } else {
                            !self.transicion_vertical(p[0], p[1])
                        }
                    })
            })
        {
            return Err(ReferenciaInvalida);
        }
        self.validar_pasos()
    }

    pub(super) fn suelo(&self, p: Posicion) -> bool {
        terreno::suelo(self, p)
    }

    pub(super) fn puerta_cerrada_en(&self, p: Posicion) -> Option<IdElementoLocal> {
        crate::perfil::contar("puerta_cerrada_en");
        let indice = self.indice_mundo();
        let Some(c) = indice.dims.casilla(p) else {
            return self.puerta_cerrada_en_por_lista(p);
        };
        indice.puertas(c).iter().find_map(|&i| {
            let e = &self.elementos[usize::from(i)];
            matches!(
                e.clase,
                ClaseElemento::PuertaManual {
                    estado: EstadoPuerta::Cerrada,
                    ..
                }
            )
            .then_some(e.id)
        })
    }

    /// Equivalencia del índice (contrato 16, 4.8; temporal, etapa 1): en
    /// todas las casillas, el índice responde lo mismo que las listas.
    pub fn verificar_indice(&self) -> Result<(), String> {
        let indice = self.indice_mundo();
        for (p, _) in self.voxeles() {
            let c = indice.dims.casilla(p).ok_or("casilla fuera del índice")?;
            if self.espacio_en(p) != self.espacio_en_por_lista(p) {
                return Err(format!("espacio_en en {p:?}"));
            }
            if self.obstaculo_en(p) != self.obstaculo_en_por_lista(p) {
                return Err(format!("obstaculo_en en {p:?}"));
            }
            if self.puerta_cerrada_en(p) != self.puerta_cerrada_en_por_lista(p) {
                return Err(format!("puerta_cerrada_en en {p:?}"));
            }
            let por_lista: Vec<(u16, u16)> = self
                .contexto
                .conexiones
                .iter()
                .enumerate()
                .filter_map(|(i, con)| {
                    let k = con.recorrido.iter().position(|q| *q == p)?;
                    Some((i as u16, k as u16))
                })
                .collect();
            if indice.conexiones(c) != por_lista.as_slice() {
                return Err(format!("conexiones en {p:?}"));
            }
        }
        Ok(())
    }

    pub(super) fn puerta_cerrada_en_por_lista(&self, p: Posicion) -> Option<IdElementoLocal> {
        self.elementos.iter().find_map(|e| match e.clase {
            ClaseElemento::PuertaManual {
                estado: EstadoPuerta::Cerrada,
                ..
            } if e.posicion.x == p.x
                && e.posicion.y == p.y
                && p.z >= e.posicion.z
                && p.z < e.posicion.z + e.alto =>
            {
                Some(e.id)
            }
            _ => None,
        })
    }

    pub(super) fn obstaculo_en(&self, p: Posicion) -> Option<IdElementoLocal> {
        crate::perfil::contar("obstaculo_en");
        let indice = self.indice_mundo();
        match indice.dims.casilla(p) {
            Some(c) => indice
                .obstaculo(c)
                .map(|i| self.elementos[usize::from(i)].id),
            None => self.obstaculo_en_por_lista(p),
        }
    }

    pub(super) fn obstaculo_en_por_lista(&self, p: Posicion) -> Option<IdElementoLocal> {
        self.elementos
            .iter()
            .find(|e| {
                matches!(e.clase, ClaseElemento::Obstaculo)
                    && e.posicion.x == p.x
                    && e.posicion.y == p.y
                    && p.z >= e.posicion.z
                    && p.z - e.posicion.z < e.alto
            })
            .map(|e| e.id)
    }

    pub(super) fn obstaculo_en_perfil(&self, p: Posicion) -> Option<IdElementoLocal> {
        terreno::obstaculo_en_perfil(self, p)
    }

    pub(super) fn contacto(&self, a: Posicion, b: Posicion) -> bool {
        terreno::contacto(self, a, b)
    }

    pub fn contacto_hostil(&self) -> bool {
        self.fichas.iter().any(|a| {
            a.pelea()
                && self.fichas.iter().any(|b| {
                    b.pelea() && a.aliado != b.aliado && self.contacto(a.posicion, b.posicion)
                })
        })
    }

    pub(super) fn transicion_vertical(&self, a: Posicion, b: Posicion) -> bool {
        terreno::transicion_vertical(self, a, b)
    }

    pub(super) fn vecinos(&self, p: Posicion) -> terreno::Vecinos {
        terreno::vecinos(self, p)
    }

    /// Vecinas en contacto: desde ellas se golpea o se recoge.
    pub(super) fn contactos(&self, p: Posicion) -> terreno::Vecinos {
        terreno::contactos(self, p)
    }

    pub fn vecinos_caminables(&self, p: Posicion) -> Vec<Posicion> {
        terreno::vecinos_caminables(self, p).to_vec()
    }

    /// Casilla donde un actor puede pararse, sin contar a otros actores.
    pub(super) fn transitable(&self, p: Posicion) -> bool {
        terreno::transitable(self, p)
    }

    pub fn puede_ocupar(
        &self,
        p: Posicion,
        excluir: Option<IdFicha>,
    ) -> Result<(), ImpedimentoOcupacion> {
        if self.terreno(p).is_none() {
            return Err(ImpedimentoOcupacion::FueraDeLimites);
        }
        if !self.suelo(p) {
            return Err(ImpedimentoOcupacion::SinApoyoOAltura);
        }
        if let Some(id) = self.obstaculo_en_perfil(p) {
            return Err(ImpedimentoOcupacion::Obstaculo(id));
        }
        if let Some(id) = self
            .puerta_cerrada_en(p)
            .or_else(|| self.puerta_cerrada_en(Posicion { z: p.z + 1, ..p }))
        {
            return Err(ImpedimentoOcupacion::PuertaCerrada(id));
        }
        if let Some(f) = self.fichas.iter().find(|f| {
            Some(f.id) != excluir
                && f.puede_actuar()
                && f.posicion.x == p.x
                && f.posicion.y == p.y
                && f.posicion.z.abs_diff(p.z) < 2
        }) {
            return Err(ImpedimentoOcupacion::Ficha(f.id));
        }
        Ok(())
    }

    pub fn cambiar_puerta(
        &mut self,
        id: IdElementoLocal,
        estado_nuevo: EstadoPuerta,
        por: usize,
    ) -> Result<(), ErrorEncuentro> {
        if por >= self.fichas.len() || !self.fichas[por].puede_actuar() {
            return Err("participante no disponible".into());
        }
        let pos = self
            .elementos
            .iter()
            .find(|e| e.id == id)
            .ok_or("elemento inexistente")?
            .posicion;
        if !self.contacto(self.fichas[por].posicion, pos) {
            return Err("contacto bloqueado".into());
        }
        let elemento = self
            .elementos
            .iter_mut()
            .find(|e| e.id == id)
            .ok_or("elemento inexistente")?;
        if distancia(self.fichas[por].posicion, elemento.posicion) != 1
            || self.fichas[por].posicion.z != elemento.posicion.z
        {
            return Err("elemento fuera de alcance".into());
        }
        let ClaseElemento::PuertaManual { estado, .. } = &mut elemento.clase else {
            return Err("elemento no es puerta".into());
        };
        if *estado == estado_nuevo {
            return Err("sin cambio".into());
        }
        if estado_nuevo == EstadoPuerta::Cerrada
            && self.fichas.iter().any(|f| {
                f.puede_actuar()
                    && f.posicion.x == elemento.posicion.x
                    && f.posicion.y == elemento.posicion.y
                    && f.posicion.z.abs_diff(elemento.posicion.z) < 2
            })
        {
            return Err("vano ocupado".into());
        }
        *estado = estado_nuevo;
        self.contexto.revision_geometria += 1;
        self.sucesos.push(Suceso::PuertaCambiada {
            elemento: id,
            por: self.fichas[por].id,
            estado: estado_nuevo,
        });
        Ok(())
    }

    pub(super) fn mapa_rutas(&self, desde: usize) -> BTreeMap<Posicion, (u32, Posicion)> {
        let _perfil = crate::perfil::medir("mapa_rutas");
        #[cfg(test)]
        BUSQUEDAS_PRUEBA.with(|n| n.set(n.get() + 1));
        match self.escena_conocida_por(self.fichas[desde].id) {
            // Mientras el grupo va en silencio (infiltrándose, emboscando o
            // saliendo sin que nadie sepa de él), sus rutas evitan lo que
            // vigilarán los guardias.
            Some(escena) if self.grupo_en_silencio() && self.fichas[desde].aliado => {
                escena.mapa_rutas_sigilosas(desde)
            }
            Some(escena) => escena.mapa_rutas_fisicas(desde),
            None => BTreeMap::new(),
        }
    }

    /// Copia del escenario limitada a lo que conoce el participante: terreno,
    /// elementos y presencias. Las fichas desconocidas quedan fuera del tablero.
    pub(super) fn escena_conocida_por(&self, participante: IdFicha) -> Option<Encuentro> {
        let _perfil = crate::perfil::medir("escena_conocida_por");
        let conocido = self.contexto_navegacion(participante).ok()?;
        let mut escena = self.clone();
        for (p, _) in self.voxeles() {
            let i = usize::from((p.z * self.alto + p.y) * self.ancho + p.x);
            escena.celdas[i] = conocido.voxel(p).unwrap_or(Celda::Vacio);
        }
        // Solo se autoriza el primer paso por un umbral conocido: no el cuarto
        // entero. El umbral mismo se conoce con su apoyo: en una escalera
        // entre espacios apilados, el escalón de arriba se apoya en el
        // espacio de abajo.
        for c in conocido.conexiones().iter().filter(|c| !c.salida) {
            for umbral in &c.recorrido {
                for p in std::iter::once(*umbral).chain(self.vecinos(*umbral)) {
                    // Con el apoyo y las dos de encima: subir un escalón pide
                    // ver que arriba del de abajo queda lugar, aunque eso ya
                    // sea el piso de arriba.
                    let columna = p.z.saturating_sub(1)..=p.z.saturating_add(2);
                    if columna
                        .clone()
                        .all(|z| self.terreno_descubierto(Posicion { z, ..p }))
                    {
                        continue;
                    }
                    for z in columna {
                        let q = Posicion { z, ..p };
                        if let Some(v) = self.terreno(q) {
                            let i = usize::from((q.z * self.alto + q.y) * self.ancho + q.x);
                            escena.celdas[i] = v;
                        }
                    }
                }
            }
        }
        escena.elementos = self
            .elementos
            .iter()
            .filter_map(|e| conocido.elemento(e.id).cloned())
            .collect();
        escena.estructura_cambiada();
        // Conservar índices privados pero eliminar influencia de presencias desconocidas.
        for f in &mut escena.fichas {
            if !conocido.participantes().contains(&f.id) {
                f.salio = true;
            }
        }
        Some(escena)
    }

    pub(super) fn mapa_rutas_fisicas(&self, desde: usize) -> BTreeMap<Posicion, (u32, Posicion)> {
        let _perfil = crate::perfil::medir("mapa_rutas_fisicas");
        use std::cmp::Reverse;
        use std::collections::BinaryHeap;
        let ficha = &self.fichas[desde];
        let origen = ficha.posicion;
        let mut rutas = BTreeMap::from([(origen, (0, origen))]);
        let mut cola = BinaryHeap::from([Reverse((0, origen))]);
        while let Some(Reverse((coste, a))) = cola.pop() {
            if rutas[&a].0 != coste {
                continue;
            }
            for b in self.vecinos(a) {
                if self.fichas.iter().any(|f| {
                    f.id != ficha.id
                        && f.puede_actuar()
                        && f.posicion == b
                        && (f.aliado != ficha.aliado
                            || self.fichas.iter().any(|enemigo| {
                                enemigo.puede_actuar()
                                    && enemigo.aliado != f.aliado
                                    && self.contacto(f.posicion, enemigo.posicion)
                            }))
                }) {
                    continue;
                }
                let nuevo = coste
                    + if self.puerta_cerrada_en(b).is_some() {
                        2
                    } else {
                        1
                    };
                if rutas.get(&b).is_some_and(|&(previo, _)| previo <= nuevo) {
                    continue;
                }
                let primero = if a == origen { b } else { rutas[&a].1 };
                rutas.insert(b, (nuevo, primero));
                cola.push(Reverse((nuevo, b)));
            }
        }
        rutas
    }
}

/// El mundo real: el encuentro con su índice y el estado vivo de las puertas
/// (contrato 16, 4.1.5).
impl Terreno for Encuentro {
    fn dimensiones(&self) -> mundo::Dimensiones {
        self.indice_mundo().dims
    }
    fn celda(&self, p: Posicion) -> Option<Celda> {
        self.terreno(p)
    }
    fn obstaculo_en(&self, p: Posicion) -> Option<IdElementoLocal> {
        Encuentro::obstaculo_en(self, p)
    }
    fn puerta_cerrada_en(&self, p: Posicion) -> Option<IdElementoLocal> {
        Encuentro::puerta_cerrada_en(self, p)
    }
    fn conexiones_en(&self, p: Posicion) -> impl Iterator<Item = (&ConexionLocal, usize)> {
        let indice = self.indice_mundo();
        let en_casilla: &[(u16, u16)] = match indice.dims.casilla(p) {
            Some(c) => indice.conexiones(c),
            None => &[],
        };
        en_casilla
            .iter()
            .map(|&(i, k)| (&self.contexto.conexiones[usize::from(i)], usize::from(k)))
    }
}
