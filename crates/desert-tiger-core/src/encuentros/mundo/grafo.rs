//! Capa 3, nivel de casillas: el grafo de pasos (contrato 16, 4.2). Es un
//! caché de `terreno::vecinos` para un `Terreno` dado: se arma con las mismas
//! reglas y no tiene reglas propias. Depende solo del terreno, los elementos
//! y el estado de las puertas que ve la mente; no de las fichas.
use super::super::{Posicion, distancia};
use super::Dimensiones;
use super::terreno::{self, ClasePaso, Terreno, Vecinos};

const CAMINABLE: u8 = 1;
const CONTACTO: u8 = 2;
const TREPAR: u8 = 4;
const SALTAR: u8 = 8;
const NADAR: u8 = 16;

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct GrafoPasos {
    dims: Dimensiones,
    /// Casillas con `suelo`: solo esas tienen sus pasos guardados.
    con_pasos: Vec<u64>,
    /// Casillas donde se puede parar un actor (`transitable`).
    transitables: Vec<u64>,
    /// Casillas donde se puede parar abriendo las puertas
    /// (`transitable_abriendo`).
    abriendo: Vec<u64>,
    /// Pasos de la casilla `c` en `pasos[inicio[c]..inicio[c + 1]]`, en el
    /// orden de `vecinos` más las trepadas, con su clase y si son caminables
    /// y si ponen en contacto. Las trepadas llevan la marca `TREPAR` y no
    /// aparecen en `vecinos`/`contactos`/`caminables`.
    inicio: Vec<u32>,
    pasos: Vec<(Posicion, ClasePaso)>,
    /// Marcas de cada paso, en paralelo con `pasos` (caminable, contacto,
    /// trepar, saltar, nadar): `pasos` se presta sin copiar.
    marcas: Vec<u8>,
    /// Componente de conectividad caminable (sin saltos) de cada casilla:
    /// la raíz de su conjunto en el grafo de pasos no-salto. La puerta de
    /// hueco del salto compara componentes en vez de buscar cada vez.
    componentes: Vec<u32>,
}

fn bit(v: &[u64], i: usize) -> bool {
    v[i / 64] >> (i % 64) & 1 == 1
}

impl GrafoPasos {
    pub(crate) fn construir(t: &impl Terreno) -> Self {
        let _perfil = crate::perfil::medir("GrafoPasos::construir");
        let tabla = TablaTerreno::de(t);
        Self::armar(&tabla)
    }

    /// El armado sobre la tabla (contrato 19, paso 2): primero caminar,
    /// trepar y nadar; después los sectores con los pasos que tienen vuelta;
    /// por último los saltos, solo hacia otro sector (contrato 17 §6.5.4).
    fn armar(t: &impl Terreno) -> Self {
        let dims = t.dimensiones();
        let total = dims.total();
        let mut con_pasos = vec![0u64; total.div_ceil(64)];
        let mut transitables = vec![0u64; total.div_ceil(64)];
        let mut abriendo = vec![0u64; total.div_ceil(64)];
        // Pasos sin salto de cada casilla: caminar y trepar en
        // `locales[ini[c]..medio[c]]`, nadar en `locales[medio[c]..ini[c + 1]]`.
        let mut ini: Vec<u32> = Vec::with_capacity(total + 1);
        let mut medio: Vec<u32> = Vec::with_capacity(total);
        let mut locales: Vec<(Posicion, ClasePaso, u8)> = Vec::new();
        for c in 0..total {
            let p = dims.posicion(super::Casilla(c as u32));
            ini.push(locales.len() as u32);
            if !terreno::apoyado(t, p) {
                medio.push(locales.len() as u32);
                continue;
            }
            con_pasos[c / 64] |= 1 << (c % 64);
            if terreno::transitable(t, p) {
                transitables[c / 64] |= 1 << (c % 64);
            }
            if terreno::transitable_abriendo(t, p) {
                abriendo[c / 64] |= 1 << (c % 64);
            }
            let desde = locales.len();
            for q in terreno::vecinos(t, p) {
                let mut marcas = 0;
                if t.puerta_cerrada_en(q).is_none() {
                    marcas |= CAMINABLE;
                }
                if terreno::contacto(t, p, q) {
                    marcas |= CONTACTO;
                }
                locales.push((q, terreno::clase_paso(t, q), marcas));
            }
            for q in terreno::trepadas(t, p) {
                if !locales[desde..].iter().any(|(d, _, _)| *d == q) {
                    locales.push((q, ClasePaso::Trepar, TREPAR));
                }
            }
            medio.push(locales.len() as u32);
            for q in terreno::nadadas(t, p) {
                if !locales[desde..].iter().any(|(d, _, _)| *d == q) {
                    locales.push((q, ClasePaso::Nadar, NADAR));
                }
            }
        }
        ini.push(locales.len() as u32);
        // Sectores: casillas entre las que se va y se vuelve sin saltar. Un
        // paso de un solo sentido no une (decisión 8 del PLAN-2026-101).
        let mut padre: Vec<u32> = (0..total as u32).collect();
        fn raiz(padre: &mut [u32], mut x: u32) -> u32 {
            while padre[x as usize] != x {
                let r = padre[x as usize];
                padre[x as usize] = padre[r as usize];
                x = r;
            }
            x
        }
        for c in 0..total {
            let pc = dims.posicion(super::Casilla(c as u32));
            for &(q, _, _) in &locales[ini[c] as usize..ini[c + 1] as usize] {
                let Some(qc) = dims.casilla(q) else {
                    continue;
                };
                let j = qc.indice();
                if j < c {
                    // El par ya se miró desde `j` si tiene vuelta.
                    continue;
                }
                let vuelta = locales[ini[j] as usize..ini[j + 1] as usize]
                    .iter()
                    .any(|(r, _, _)| *r == pc);
                if vuelta {
                    let (ra, rb) = (raiz(&mut padre, c as u32), raiz(&mut padre, j as u32));
                    if ra != rb {
                        padre[rb as usize] = ra;
                    }
                }
            }
        }
        let componentes: Vec<u32> = (0..total as u32).map(|i| raiz(&mut padre, i)).collect();
        // Lista final, en el orden de siempre: caminar, trepar, saltar, nadar.
        let mut inicio = Vec::with_capacity(total + 1);
        let mut pasos = Vec::with_capacity(locales.len());
        let mut marcas = Vec::with_capacity(locales.len());
        for c in 0..total {
            inicio.push(pasos.len() as u32);
            if !bit(&con_pasos, c) {
                continue;
            }
            let p = dims.posicion(super::Casilla(c as u32));
            for &(q, clase, m) in &locales[ini[c] as usize..medio[c] as usize] {
                pasos.push((q, clase));
                marcas.push(m);
            }
            // Desde la superficie del agua no se salta: ahorra las 96 pruebas.
            if !terreno::en_superficie(t, p) {
                for q in terreno::destinos_de_salto(dims, p) {
                    let Some(qc) = dims.casilla(q) else {
                        continue;
                    };
                    let j = qc.indice();
                    if bit(&con_pasos, j)
                        && componentes[j] != componentes[c]
                        && terreno::transicion_salto(t, p, q)
                    {
                        pasos.push((q, ClasePaso::Saltar(distancia(p, q) as u8)));
                        marcas.push(SALTAR);
                    }
                }
            }
            for &(q, clase, m) in &locales[medio[c] as usize..ini[c + 1] as usize] {
                pasos.push((q, clase));
                marcas.push(m);
            }
        }
        inicio.push(pasos.len() as u32);
        Self {
            dims,
            con_pasos,
            transitables,
            abriendo,
            inicio,
            pasos,
            marcas,
            componentes,
        }
    }

    /// Sin pasos guardados: toda consulta cae en las reglas.
    pub(crate) fn vacio(dims: Dimensiones) -> Self {
        let total = dims.total();
        Self {
            dims,
            con_pasos: vec![0; total.div_ceil(64)],
            transitables: vec![0; total.div_ceil(64)],
            abriendo: vec![0; total.div_ceil(64)],
            inicio: vec![0; total + 1],
            pasos: Vec::new(),
            marcas: Vec::new(),
            componentes: vec![u32::MAX; total],
        }
    }

    fn rango(&self, p: Posicion) -> Option<std::ops::Range<usize>> {
        let c = self.dims.casilla(p)?.indice();
        bit(&self.con_pasos, c).then(|| self.inicio[c] as usize..self.inicio[c + 1] as usize)
    }

    fn filtrar(&self, p: Posicion, marca: u8) -> Option<Vecinos> {
        let rango = self.rango(p)?;
        let mut r = Vecinos::nuevo();
        for (&(q, _), &m) in self.pasos[rango.clone()].iter().zip(&self.marcas[rango]) {
            if m & (TREPAR | SALTAR | NADAR) == 0 && m & marca == marca {
                r.agregar(q);
            }
        }
        Some(r)
    }

    /// Igual que `terreno::vecinos`; `None` si la casilla no tiene suelo.
    pub(crate) fn vecinos(&self, p: Posicion) -> Option<Vecinos> {
        self.filtrar(p, 0)
    }
    /// Igual que `terreno::contactos`.
    pub(crate) fn contactos(&self, p: Posicion) -> Option<Vecinos> {
        self.filtrar(p, CONTACTO)
    }
    /// Igual que `terreno::vecinos_caminables`.
    pub(crate) fn caminables(&self, p: Posicion) -> Option<Vecinos> {
        self.filtrar(p, CAMINABLE)
    }
    /// Igual que `terreno::pasos`, con la clase de cada paso, prestados sin
    /// copiar; `None` si la casilla no tiene pasos guardados.
    pub(crate) fn pasos(&self, p: Posicion) -> Option<&[(Posicion, ClasePaso)]> {
        self.rango(p).map(|r| &self.pasos[r])
    }
    /// La clase del paso de `desde` a `hasta`, si el grafo lo tiene. Hay uno
    /// solo por par de casillas: el que usó la búsqueda (contrato 19, paso 6).
    pub(crate) fn clase(&self, desde: Posicion, hasta: Posicion) -> Option<ClasePaso> {
        self.pasos(desde)?
            .iter()
            .find(|(q, _)| *q == hasta)
            .map(|(_, c)| *c)
    }
    /// Igual que `terreno::transitable_abriendo`.
    pub(crate) fn transitable_abriendo(&self, p: Posicion) -> bool {
        self.dims
            .casilla(p)
            .is_some_and(|c| bit(&self.abriendo, c.indice()))
    }
    /// Igual que `terreno::transitable`: sin suelo, o fuera, no lo es.
    pub(crate) fn transitable(&self, p: Posicion) -> bool {
        self.dims
            .casilla(p)
            .is_some_and(|c| bit(&self.transitables, c.indice()))
    }
}

/// El terreno copiado a tablas planas una vez por armado (contrato 19, pasos
/// 2 y 3): las reglas le preguntan a la tabla y no a la memoria o al
/// encuentro, y las marcas de cada casilla se calculan una sola vez. Las
/// escaleras se las pide al terreno de origen.
pub(crate) struct TablaTerreno<'t, T: Terreno> {
    origen: &'t T,
    dims: Dimensiones,
    casillas: Vec<Casillero>,
    marcas: Vec<u8>,
}

type Casillero = (
    Option<super::super::Celda>,
    Option<super::super::IdElementoLocal>,
    Option<super::super::IdElementoLocal>,
);

const M_SUELO: u8 = 1;
const M_PARED: u8 = 2;
const M_SUPERFICIE: u8 = 4;
const M_APOYADO_TRANSITABLE: u8 = 8;
const M_LIBRE_PERFIL: u8 = 16;

/// La tabla sin marcas: con ella se calculan las marcas, con las reglas.
struct TablaCruda<'a, 't, T: Terreno> {
    origen: &'t T,
    dims: Dimensiones,
    casillas: &'a [Casillero],
}

impl<'t, T: Terreno> TablaTerreno<'t, T> {
    pub(crate) fn de(origen: &'t T) -> Self {
        let dims = origen.dimensiones();
        let casillas: Vec<Casillero> = (0..dims.total())
            .map(|c| {
                let p = dims.posicion(super::Casilla(c as u32));
                (
                    origen.celda(p),
                    origen.obstaculo_en(p),
                    origen.puerta_cerrada_en(p),
                )
            })
            .collect();
        let cruda = TablaCruda {
            origen,
            dims,
            casillas: &casillas,
        };
        let marcas = (0..dims.total())
            .map(|c| {
                let p = dims.posicion(super::Casilla(c as u32));
                let mut m = 0;
                for (marca, vale) in [
                    (M_SUELO, terreno::suelo_regla(&cruda, p)),
                    (M_PARED, terreno::en_pared_regla(&cruda, p)),
                    (M_SUPERFICIE, terreno::en_superficie_regla(&cruda, p)),
                    (
                        M_APOYADO_TRANSITABLE,
                        terreno::apoyado_transitable_regla(&cruda, p),
                    ),
                    (M_LIBRE_PERFIL, terreno::celda_libre_perfil_regla(&cruda, p)),
                ] {
                    if vale {
                        m |= marca;
                    }
                }
                m
            })
            .collect();
        Self {
            origen,
            dims,
            casillas,
            marcas,
        }
    }

    fn marca(&self, p: Posicion, marca: u8) -> bool {
        self.dims
            .casilla(p)
            .is_some_and(|c| self.marcas[c.indice()] & marca != 0)
    }
}

impl<T: Terreno> Terreno for TablaCruda<'_, '_, T> {
    fn dimensiones(&self) -> Dimensiones {
        self.dims
    }
    fn celda(&self, p: Posicion) -> Option<super::super::Celda> {
        self.dims
            .casilla(p)
            .and_then(|c| self.casillas[c.indice()].0)
    }
    fn obstaculo_en(&self, p: Posicion) -> Option<super::super::IdElementoLocal> {
        self.dims
            .casilla(p)
            .and_then(|c| self.casillas[c.indice()].1)
    }
    fn puerta_cerrada_en(&self, p: Posicion) -> Option<super::super::IdElementoLocal> {
        self.dims
            .casilla(p)
            .and_then(|c| self.casillas[c.indice()].2)
    }
    fn conexiones_en(
        &self,
        p: Posicion,
    ) -> impl Iterator<Item = (&super::super::ConexionLocal, usize)> {
        self.origen.conexiones_en(p)
    }
}

impl<T: Terreno> Terreno for TablaTerreno<'_, T> {
    fn dimensiones(&self) -> Dimensiones {
        self.dims
    }
    fn celda(&self, p: Posicion) -> Option<super::super::Celda> {
        self.dims
            .casilla(p)
            .and_then(|c| self.casillas[c.indice()].0)
    }
    fn obstaculo_en(&self, p: Posicion) -> Option<super::super::IdElementoLocal> {
        self.dims
            .casilla(p)
            .and_then(|c| self.casillas[c.indice()].1)
    }
    fn puerta_cerrada_en(&self, p: Posicion) -> Option<super::super::IdElementoLocal> {
        self.dims
            .casilla(p)
            .and_then(|c| self.casillas[c.indice()].2)
    }
    fn conexiones_en(
        &self,
        p: Posicion,
    ) -> impl Iterator<Item = (&super::super::ConexionLocal, usize)> {
        self.origen.conexiones_en(p)
    }
    fn es_suelo(&self, p: Posicion) -> bool {
        self.marca(p, M_SUELO)
    }
    fn es_pared(&self, p: Posicion) -> bool {
        self.marca(p, M_PARED)
    }
    fn es_superficie(&self, p: Posicion) -> bool {
        self.marca(p, M_SUPERFICIE)
    }
    fn es_apoyado_transitable(&self, p: Posicion) -> bool {
        self.marca(p, M_APOYADO_TRANSITABLE)
    }
    fn es_libre_perfil(&self, p: Posicion) -> bool {
        self.marca(p, M_LIBRE_PERFIL)
    }
}
