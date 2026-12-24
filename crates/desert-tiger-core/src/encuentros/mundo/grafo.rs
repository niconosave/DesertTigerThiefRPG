//! Capa 3, nivel de casillas: el grafo de pasos (contrato 16, 4.2). Es un
//! caché de `terreno::vecinos` para un `Terreno` dado: se arma con las mismas
//! reglas y no tiene reglas propias. Depende solo del terreno, los elementos
//! y el estado de las puertas que ve la mente; no de las fichas.
use super::super::{Posicion, distancia};
use super::Dimensiones;
use super::terreno::{self, ClasePaso, Pasos, Terreno, Vecinos};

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
    pasos: Vec<(Posicion, ClasePaso, u8)>,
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
        let dims = t.dimensiones();
        let total = dims.total();
        let mut con_pasos = vec![0u64; total.div_ceil(64)];
        let mut transitables = vec![0u64; total.div_ceil(64)];
        let mut abriendo = vec![0u64; total.div_ceil(64)];
        let mut inicio = Vec::with_capacity(total + 1);
        let mut pasos = Vec::new();
        for z in 0..dims.altura {
            for y in 0..dims.alto {
                for x in 0..dims.ancho {
                    let p = Posicion { x, y, z };
                    let i = inicio.len();
                    inicio.push(pasos.len() as u32);
                    if !terreno::apoyado(t, p) {
                        continue;
                    }
                    con_pasos[i / 64] |= 1 << (i % 64);
                    if terreno::transitable(t, p) {
                        transitables[i / 64] |= 1 << (i % 64);
                    }
                    if terreno::transitable_abriendo(t, p) {
                        abriendo[i / 64] |= 1 << (i % 64);
                    }
                    let desde = pasos.len();
                    for q in terreno::vecinos(t, p) {
                        let mut marcas = 0;
                        if t.puerta_cerrada_en(q).is_none() {
                            marcas |= CAMINABLE;
                        }
                        if terreno::contacto(t, p, q) {
                            marcas |= CONTACTO;
                        }
                        pasos.push((q, terreno::clase_paso(t, q), marcas));
                    }
                    for q in terreno::trepadas(t, p) {
                        if !pasos[desde..].iter().any(|(d, _, _)| *d == q) {
                            pasos.push((q, ClasePaso::Trepar, TREPAR));
                        }
                    }
                    for q in terreno::saltos(t, p) {
                        if !pasos[desde..].iter().any(|(d, _, _)| *d == q) {
                            pasos.push((q, ClasePaso::Saltar(distancia(p, q) as u8), SALTAR));
                        }
                    }
                    for q in terreno::nadadas(t, p) {
                        if !pasos[desde..].iter().any(|(d, _, _)| *d == q) {
                            pasos.push((q, ClasePaso::Nadar, NADAR));
                        }
                    }
                }
            }
        }
        inicio.push(pasos.len() as u32);
        // Componentes del grafo sin saltos (caminar, puertas y trepadas
        // cuentan como conexión; el salto es justamente lo que cruza entre
        // componentes).
        let mut padre: Vec<u32> = (0..total as u32).collect();
        fn raiz(padre: &mut [u32], mut x: u32) -> u32 {
            while padre[x as usize] != x {
                let r = padre[x as usize];
                padre[x as usize] = padre[r as usize];
                x = r;
            }
            x
        }
        for (c, ventana) in inicio.windows(2).enumerate() {
            for &(q, clase, _) in &pasos[ventana[0] as usize..ventana[1] as usize] {
                if matches!(clase, ClasePaso::Saltar(_)) {
                    continue;
                }
                if let Some(qc) = dims.casilla(q) {
                    let (ra, rb) = (raiz(&mut padre, c as u32), raiz(&mut padre, qc.indice() as u32));
                    if ra != rb {
                        padre[rb as usize] = ra;
                    }
                }
            }
        }
        let componentes: Vec<u32> = (0..total as u32)
            .map(|i| raiz(&mut padre, i))
            .collect();
        Self {
            dims,
            con_pasos,
            transitables,
            abriendo,
            inicio,
            pasos,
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
            componentes: vec![u32::MAX; total],
        }
    }

    fn pasos_de(&self, p: Posicion) -> Option<&[(Posicion, ClasePaso, u8)]> {
        let c = self.dims.casilla(p)?.indice();
        bit(&self.con_pasos, c)
            .then(|| &self.pasos[self.inicio[c] as usize..self.inicio[c + 1] as usize])
    }

    fn filtrar(&self, p: Posicion, marca: u8) -> Option<Vecinos> {
        let mut r = Vecinos::nuevo();
        for &(q, _, m) in self.pasos_de(p)? {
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
    /// Igual que `terreno::pasos`, con la clase de cada paso (incluye trepadas).
    pub(crate) fn pasos(&self, p: Posicion) -> Option<Pasos> {
        let mut r = Pasos::nuevo();
        for &(q, clase, _) in self.pasos_de(p)? {
            r.agregar(q, clase);
        }
        Some(r)
    }
    /// Componente caminable de `p` en este grafo (sin saltos); `None` si el
    /// grafo está vacío (sin construir).
    pub(crate) fn componente(&self, p: Posicion) -> Option<u32> {
        let c = self.componentes.get(self.dims.casilla(p)?.indice())?;
        (*c != u32::MAX).then_some(*c)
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
