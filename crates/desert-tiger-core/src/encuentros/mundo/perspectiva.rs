//! Capa 4: el mundo consultado por una mente (contrato 16, 4.3). Reemplaza a
//! las copias de `escena_conocida_por`: no copia el terreno ni los elementos.
use super::super::{
    Celda, ClaseElemento, ConexionLocal, ElementoLocal, Encuentro, EstadoPuerta, Ficha,
    IdElementoLocal, IdFicha, Posicion,
};
use super::Dimensiones;
use super::grafo::GrafoPasos;
use super::indice::TablaElementos;
use super::terreno::{self, Terreno, Vecinos};
use std::collections::BTreeMap;
use std::sync::Arc;

/// Lo que el grupo sabe del terreno además de su memoria (contrato 16, 2.2).
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct VistaTerreno {
    /// Casillas donde el grupo ve el terreno real aunque no lo recuerde: las
    /// columnas de umbral. Un bit por casilla.
    umbrales: Vec<u64>,
    /// Elementos recordados, en el orden de `elementos`, con el estado y la
    /// posición recordados.
    elementos: Vec<ElementoLocal>,
    tabla: TablaElementos,
}

impl VistaTerreno {
    #[inline]
    fn umbral(&self, i: usize) -> bool {
        self.umbrales[i / 64] >> (i % 64) & 1 == 1
    }
}

/// El mundo consultado por una mente. El terreno y los elementos se leen del
/// encuentro real o de la memoria del grupo; las fichas son las del
/// encuentro, con las desconocidas fuera del tablero (`salio`), igual que en
/// la copia que reemplaza.
#[derive(Clone)]
pub(crate) struct Perspectiva<'a> {
    enc: &'a Encuentro,
    dims: Dimensiones,
    /// `None`: el terreno y los elementos reales (el lugar y `Real`).
    vista: Option<Arc<VistaTerreno>>,
    /// Los pasos de cada casilla con suelo, guardados en la pizarra.
    grafo: Arc<GrafoPasos>,
    fichas: Vec<Ficha>,
}

impl std::fmt::Debug for Perspectiva<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Perspectiva")
            .field("grupo", &self.vista.is_some())
            .finish_non_exhaustive()
    }
}

impl<'a> Perspectiva<'a> {
    pub(crate) fn fichas(&self) -> &[Ficha] {
        &self.fichas
    }

    /// El grafo de pasos con que se busca en esta perspectiva.
    pub(crate) fn grafo(&self) -> &Arc<GrafoPasos> {
        &self.grafo
    }

    pub(crate) fn ficha(&self, id: IdFicha) -> Option<&Ficha> {
        self.fichas.iter().find(|f| f.id == id)
    }

    /// Si esa ficha lleva el botín en el encuentro real (el botín no flota:
    /// sus rutas no pueden incluir aristas de nado).
    pub(crate) fn es_portador(&self, id: IdFicha) -> bool {
        self.enc
            .botin
            .as_ref()
            .is_some_and(|b| b.portador == Some(id))
    }

    /// Cambia la posición de las fichas nombradas: la hipótesis de
    /// `MapaPeligro::calcular`.
    pub(crate) fn con_posiciones(mut self, hipotesis: &BTreeMap<IdFicha, Posicion>) -> Self {
        for f in &mut self.fichas {
            if let Some(p) = hipotesis.get(&f.id) {
                f.posicion = *p;
            }
        }
        self
    }

    /// Todas las casillas, en el orden de `voxeles()` (z, y, x).
    pub(crate) fn voxeles(&self) -> impl Iterator<Item = Posicion> + use<'a> {
        let d = self.dims;
        (0..d.altura).flat_map(move |z| {
            (0..d.alto).flat_map(move |y| (0..d.ancho).map(move |x| Posicion { x, y, z }))
        })
    }

    pub(crate) fn vecinos(&self, p: Posicion) -> Vecinos {
        self.grafo
            .vecinos(p)
            .unwrap_or_else(|| terreno::vecinos(self, p))
    }
    pub(crate) fn contactos(&self, p: Posicion) -> Vecinos {
        self.grafo
            .contactos(p)
            .unwrap_or_else(|| terreno::contactos(self, p))
    }
    /// Las casillas a dos a las que llega una lanza: la regla directa, porque
    /// se pregunta por pocas casillas (contrato 18, §6.3).
    pub(crate) fn a_dos(&self, p: Posicion) -> Vecinos {
        terreno::a_dos(self, p)
    }
    pub(crate) fn contacto(&self, a: Posicion, b: Posicion) -> bool {
        terreno::contacto(self, a, b)
    }
    /// Vecinas con los pulsos del paso (`ClasePaso::pulsos`).
    pub(crate) fn pasos(&self, p: Posicion) -> PasosVista<'_> {
        match self.grafo.pasos(p) {
            Some(l) => PasosVista::Prestados(l),
            None => PasosVista::Propios(terreno::pasos(self, p)),
        }
    }
    pub(crate) fn transitable_abriendo(&self, p: Posicion) -> bool {
        self.grafo.transitable_abriendo(p)
    }

    fn recordado_en(
        &self,
        v: &VistaTerreno,
        p: Posicion,
        f: impl Fn(&ElementoLocal) -> bool,
    ) -> Option<IdElementoLocal> {
        match self.dims.casilla(p) {
            Some(c) => {
                let obstaculo = v.tabla.obstaculo(c).map(usize::from);
                std::iter::once(obstaculo)
                    .flatten()
                    .chain(v.tabla.puertas(c).iter().map(|&i| usize::from(i)))
                    .map(|i| &v.elementos[i])
                    .find(|e| f(e))
                    .map(|e| e.id)
            }
            // Fuera del tablero, como la copia: recorre la lista.
            None => v
                .elementos
                .iter()
                .find(|e| {
                    f(e) && e.posicion.x == p.x
                        && e.posicion.y == p.y
                        && p.z >= e.posicion.z
                        && p.z - e.posicion.z < e.alto
                })
                .map(|e| e.id),
        }
    }
}

fn con_llave_echada(e: &ElementoLocal) -> bool {
    matches!(
        e.clase,
        ClaseElemento::PuertaManual {
            estado: EstadoPuerta::Cerrada,
            cerradura: Some(crate::encuentros::Cerradura { echada: true, .. }),
            ..
        }
    )
}

impl Terreno for Perspectiva<'_> {
    fn dimensiones(&self) -> Dimensiones {
        self.dims
    }

    #[inline]
    fn celda(&self, p: Posicion) -> Option<Celda> {
        let Some(v) = &self.vista else {
            return self.enc.terreno(p);
        };
        let c = self.dims.casilla(p)?.indice();
        Some(if v.umbral(c) {
            self.enc.celdas[c]
        } else {
            self.enc
                .memoria_terreno
                .get(c)
                .copied()
                .flatten()
                .unwrap_or(Celda::Vacio)
        })
    }

    fn obstaculo_en(&self, p: Posicion) -> Option<IdElementoLocal> {
        match &self.vista {
            None => self.enc.obstaculo_en(p),
            // Para el grupo, una puerta con la llave echada es una puerta
            // más mientras alguien pueda forzarla o derribarla: ir hacia ella
            // es intentarlo (diseño de las puertas de calle, §3.4). Sin
            // nadie, es una pared.
            Some(v) => self.recordado_en(v, p, |e| {
                matches!(e.clase, ClaseElemento::Obstaculo)
                    || (con_llave_echada(e) && !self.enc.grupo_la_abre(e.id))
            }),
        }
    }

    fn puerta_cerrada_en(&self, p: Posicion) -> Option<IdElementoLocal> {
        match &self.vista {
            None => self.enc.puerta_cerrada_en(p),
            Some(v) => self.recordado_en(v, p, |e| {
                matches!(
                    e.clase,
                    ClaseElemento::PuertaManual {
                        estado: EstadoPuerta::Cerrada,
                        ..
                    }
                ) && (!con_llave_echada(e) || self.enc.grupo_la_abre(e.id))
            }),
        }
    }

    fn conexiones_en(&self, p: Posicion) -> impl Iterator<Item = (&ConexionLocal, usize)> {
        Terreno::conexiones_en(self.enc, p)
    }
    fn ventana_en(&self, p: Posicion) -> bool {
        Terreno::ventana_en(self.enc, p)
    }
    fn con_llave_en(&self, p: Posicion) -> bool {
        match &self.vista {
            None => false,
            Some(v) => self.recordado_en(v, p, con_llave_echada).is_some(),
        }
    }
}

/// El grafo para `t`, rearmado desde `previo` si lo hay: el mismo objeto si
/// nada cambió, así lo guardado con él en la pizarra sigue valiendo.
fn rearmado(previo: Option<&Arc<GrafoPasos>>, t: &impl Terreno) -> Arc<GrafoPasos> {
    let Some(previo) = previo else {
        return Arc::new(GrafoPasos::construir(t));
    };
    let grafo = match previo.rearmar(t) {
        super::grafo::Rearmado::Igual => Arc::clone(previo),
        super::grafo::Rearmado::Nuevo(g) => Arc::new(g),
    };
    #[cfg(feature = "verificar_pizarra")]
    assert!(
        *grafo == GrafoPasos::construir(t),
        "pizarra: el rearmado parcial no da el armado entero"
    );
    grafo
}

impl Encuentro {
    /// El mundo real, con todas las fichas tal como están.
    pub(crate) fn perspectiva_real(&self) -> Perspectiva<'_> {
        Perspectiva {
            enc: self,
            dims: self.indice_mundo().dims,
            vista: None,
            grafo: self.grafo_real(),
            fichas: self.fichas.clone(),
        }
    }

    /// Lo que conoce el participante: para el grupo, su memoria y las
    /// columnas de umbral; para el lugar, el terreno real. `None` si no existe.
    pub(crate) fn perspectiva_de(&self, participante: IdFicha) -> Option<Perspectiva<'_>> {
        let _perfil = crate::perfil::medir("perspectiva_de");
        let ficha = self.ficha(participante)?;
        let propio = ficha.aliado;
        let mut fichas = self.fichas.clone();
        for f in &mut fichas {
            let conocida = !f.salio
                && if propio {
                    f.aliado == ficha.aliado || self.ficha_observable(f)
                } else {
                    self.participante_observable_por(ficha, f)
                };
            if !conocida {
                f.salio = true;
            }
        }
        let dims = self.indice_mundo().dims;
        let (vista, grafo) = if propio {
            let (vista, grafo) = self.mente_del_grupo();
            (Some(vista), grafo)
        } else {
            (None, self.grafo_real())
        };
        Some(Perspectiva {
            enc: self,
            dims,
            vista,
            grafo,
            fichas,
        })
    }

    /// El grafo con que busca el participante, sin armar su perspectiva
    /// entera: el del grupo para los suyos, el real para los demás.
    pub(crate) fn grafo_de(&self, participante: IdFicha) -> Option<Arc<GrafoPasos>> {
        let ficha = self.ficha(participante)?;
        Some(if ficha.aliado {
            self.mente_del_grupo().1
        } else {
            self.grafo_real()
        })
    }

    /// La vista y el grafo del grupo, de la pizarra o recién calculados.
    fn mente_del_grupo(&self) -> (Arc<VistaTerreno>, Arc<GrafoPasos>) {
        let clave = (
            self.contexto.revision_geometria,
            self.espacios_descubiertos.len(),
            self.version_memoria,
        );
        let guardada = self.derivados.pizarra.borrow().grupo.clone();
        if let Some((k, vista, grafo)) = &guardada
            && *k == clave
        {
            #[cfg(feature = "verificar_pizarra")]
            if self.verificar_una_vez_por_pulso(1) {
                let (v2, g2) = self.calcular_mente_del_grupo();
                assert!(**vista == *v2, "pizarra: vista del grupo vieja");
                assert!(**grafo == *g2, "pizarra: grafo del grupo viejo");
            }
            return (Arc::clone(vista), Arc::clone(grafo));
        }
        // Nunca se calcula con el préstamo tomado (contrato 16, 4.4.2). El
        // grafo se rearma desde el anterior: solo la zona que cambió.
        let previo = guardada.map(|(_, _, g)| g);
        let (vista, grafo) = self.calcular_mente_del_grupo_desde(previo.as_ref());
        self.derivados.pizarra.borrow_mut().grupo =
            Some((clave, Arc::clone(&vista), Arc::clone(&grafo)));
        (vista, grafo)
    }

    #[cfg(feature = "verificar_pizarra")]
    fn calcular_mente_del_grupo(&self) -> (Arc<VistaTerreno>, Arc<GrafoPasos>) {
        self.calcular_mente_del_grupo_desde(None)
    }

    fn calcular_mente_del_grupo_desde(
        &self,
        previo: Option<&Arc<GrafoPasos>>,
    ) -> (Arc<VistaTerreno>, Arc<GrafoPasos>) {
        let dims = self.indice_mundo().dims;
        let vista = Arc::new(self.vista_del_grupo(dims));
        let provisoria = Perspectiva {
            enc: self,
            dims,
            vista: Some(Arc::clone(&vista)),
            grafo: Arc::new(GrafoPasos::vacio(dims)),
            fichas: Vec::new(),
        };
        let grafo = rearmado(previo, &provisoria);
        (vista, grafo)
    }

    /// Con `verificar_pizarra`: si la entrada todavía no se comprobó en este
    /// pulso. Comprobar en cada acierto sería recalcular miles de veces.
    #[cfg(feature = "verificar_pizarra")]
    fn verificar_una_vez_por_pulso(&self, entrada: usize) -> bool {
        let mut p = self.derivados.pizarra.borrow_mut();
        let toca = p.verificada[entrada] != Some(self.pulso);
        p.verificada[entrada] = Some(self.pulso);
        toca
    }

    /// El grafo del mundo real: lo usan el lugar, `Real` y el encuentro.
    pub(crate) fn grafo_real(&self) -> Arc<GrafoPasos> {
        let clave = self.contexto.revision_geometria;
        let guardado = self.derivados.pizarra.borrow().real.clone();
        if let Some((k, grafo)) = &guardado
            && *k == clave
        {
            #[cfg(feature = "verificar_pizarra")]
            if self.verificar_una_vez_por_pulso(0) {
                assert!(
                    **grafo == GrafoPasos::construir(self),
                    "pizarra: grafo real viejo"
                );
            }
            return Arc::clone(grafo);
        }
        let grafo = rearmado(guardado.map(|(_, g)| g).as_ref(), self);
        self.derivados.pizarra.borrow_mut().real = Some((clave, Arc::clone(&grafo)));
        grafo
    }

    fn vista_del_grupo(&self, dims: Dimensiones) -> VistaTerreno {
        let mut umbrales = vec![0u64; dims.total().div_ceil(64)];
        // Solo se autoriza el primer paso por un umbral conocido: no el
        // cuarto entero. El umbral mismo se conoce con su apoyo y las dos
        // casillas de encima.
        for c in self.contexto.conexiones.iter().filter(|c| {
            !c.salida
                && (self.espacios_descubiertos.contains(&c.desde)
                    || self.espacios_descubiertos.contains(&c.hasta))
        }) {
            for umbral in &c.recorrido {
                for p in std::iter::once(*umbral).chain(self.vecinos(*umbral)) {
                    let columna = p.z.saturating_sub(1)..=p.z.saturating_add(2);
                    if columna
                        .clone()
                        .all(|z| self.terreno_descubierto(Posicion { z, ..p }))
                    {
                        continue;
                    }
                    for z in columna {
                        if let Some(q) = dims.casilla(Posicion { z, ..p }) {
                            umbrales[q.indice() / 64] |= 1 << (q.indice() % 64);
                        }
                    }
                }
            }
        }
        let elementos: Vec<ElementoLocal> = self
            .elementos
            .iter()
            .filter_map(|e| self.memoria_elementos.get(&e.id).cloned())
            .collect();
        let tabla = TablaElementos::construir(dims, &elementos);
        VistaTerreno {
            umbrales,
            elementos,
            tabla,
        }
    }
}

/// Lo que se calcula una vez y se reusa mientras valga su clave (contrato 16,
/// 4.4). Cada entrada guarda la clave con la que se calculó.
#[derive(Clone, Default)]
pub(crate) struct Pizarra {
    /// Clave: revisión de las puertas.
    real: Option<(u64, Arc<GrafoPasos>)>,
    /// Clave: revisión de las puertas, espacios descubiertos y versión de la
    /// memoria.
    grupo: Option<((u64, usize, u64), Arc<VistaTerreno>, Arc<GrafoPasos>)>,
    /// Rutas físicas de cada ficha, con la clave con que se buscaron
    /// (`espacio::ClaveRutas`): se prestan sin copiar mientras valgan.
    pub(crate) rutas: BTreeMap<
        IdFicha,
        (
            super::super::espacio::ClaveRutas,
            Arc<super::super::espacio::MapaRutas>,
        ),
    >,
    /// Conos de vista por (casilla, mirada), con la revisión de geometría.
    pub(crate) conos: Option<(u64, BTreeMap<(Posicion, (i8, i8)), Arc<[Posicion]>>)>,
    /// Lo que vigila cada guardia en una vuelta entera de su rutina, con la
    /// clave con que se calculó.
    pub(crate) rutinas: BTreeMap<
        IdFicha,
        (
            super::super::vigilancia::ClaveRutina,
            Arc<std::collections::BTreeSet<Posicion>>,
        ),
    >,
    /// Campos de salida por grafo, bando y versión de sus notas.
    pub(crate) campos_salida: Vec<super::super::amenaza::CampoGuardado>,
    /// Esqueletos del evaluador de postura, por grafo.
    pub(crate) esqueletos: Vec<(
        Arc<GrafoPasos>,
        Arc<super::super::postura::EsqueletoEvaluador>,
    )>,
    /// Lo que tapa y cubre cada casilla para los tiros, con la revisión de
    /// geometría (contrato 23, §10.8).
    pub(crate) lineas_de_tiro: Option<(u64, Arc<super::super::vigilancia::LineasDeTiro>)>,
    /// Las formaciones para recibir al rival ya calculadas, con la foto del
    /// encuentro con que se calcularon: en un mismo pulso varias maniobras
    /// preguntan lo mismo.
    pub(in crate::encuentros) formaciones: Vec<(
        super::super::postura::ClaveFormacion,
        Option<(super::super::postura::Formacion, i64)>,
    )>,
    /// Último pulso en que se comprobó cada entrada (real, grupo).
    #[cfg(feature = "verificar_pizarra")]
    verificada: [Option<u64>; 2],
}

/// Los pasos de una casilla: prestados del grafo, o calculados con las reglas
/// si la casilla no está en él (contrato 19, paso 4).
pub(crate) enum PasosVista<'a> {
    Prestados(&'a [(Posicion, terreno::ClasePaso)]),
    Propios(terreno::Pasos),
}

impl std::ops::Deref for PasosVista<'_> {
    type Target = [(Posicion, terreno::ClasePaso)];
    fn deref(&self) -> &Self::Target {
        match self {
            PasosVista::Prestados(l) => l,
            PasosVista::Propios(p) => p,
        }
    }
}
