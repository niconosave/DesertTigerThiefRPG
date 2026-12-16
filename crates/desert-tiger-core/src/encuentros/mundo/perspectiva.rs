//! Capa 4: el mundo consultado por una mente (contrato 16, 4.3). Reemplaza a
//! las copias de `escena_conocida_por`: no copia el terreno ni los elementos.
use super::super::{
    Celda, ClaseElemento, ConexionLocal, ElementoLocal, Encuentro, EstadoPuerta, Ficha,
    IdElementoLocal, IdFicha, ImpedimentoOcupacion, Posicion,
};
use super::Dimensiones;
use super::indice::TablaElementos;
use super::terreno::{self, Terreno, Vecinos};
use std::collections::BTreeMap;
use std::sync::Arc;

/// Lo que el grupo sabe del terreno además de su memoria (contrato 16, 2.2).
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

    pub(crate) fn ficha(&self, id: IdFicha) -> Option<&Ficha> {
        self.fichas.iter().find(|f| f.id == id)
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
        terreno::vecinos(self, p)
    }
    pub(crate) fn contactos(&self, p: Posicion) -> Vecinos {
        terreno::contactos(self, p)
    }
    pub(crate) fn vecinos_caminables(&self, p: Posicion) -> Vecinos {
        terreno::vecinos_caminables(self, p)
    }
    pub(crate) fn contacto(&self, a: Posicion, b: Posicion) -> bool {
        terreno::contacto(self, a, b)
    }
    pub(crate) fn transitable(&self, p: Posicion) -> bool {
        terreno::transitable(self, p)
    }
    pub(crate) fn puede_ocupar(
        &self,
        p: Posicion,
        excluir: Option<IdFicha>,
    ) -> Result<(), ImpedimentoOcupacion> {
        terreno::puede_ocupar(self, &self.fichas, p, excluir)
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
            Some(v) => self.recordado_en(v, p, |e| matches!(e.clase, ClaseElemento::Obstaculo)),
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
                )
            }),
        }
    }

    fn conexiones_en(&self, p: Posicion) -> impl Iterator<Item = (&ConexionLocal, usize)> {
        Terreno::conexiones_en(self.enc, p)
    }
}

impl Encuentro {
    /// El mundo real, con todas las fichas tal como están.
    pub(crate) fn perspectiva_real(&self) -> Perspectiva<'_> {
        Perspectiva {
            enc: self,
            dims: self.indice_mundo().dims,
            vista: None,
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
        let vista = propio.then(|| Arc::new(self.vista_del_grupo(dims)));
        Some(Perspectiva {
            enc: self,
            dims,
            vista,
            fichas,
        })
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
