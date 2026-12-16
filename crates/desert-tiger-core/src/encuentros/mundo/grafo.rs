//! Capa 3, nivel de casillas: el grafo de pasos (contrato 16, 4.2). Es un
//! caché de `terreno::vecinos` para un `Terreno` dado: se arma con las mismas
//! reglas y no tiene reglas propias. Depende solo del terreno, los elementos
//! y el estado de las puertas que ve la mente; no de las fichas.
use super::super::Posicion;
use super::Dimensiones;
use super::terreno::{self, Pasos, Terreno, Vecinos};

const CAMINABLE: u8 = 1;
const CONTACTO: u8 = 2;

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
    /// orden de `vecinos`, con si son caminables y si ponen en contacto.
    inicio: Vec<u32>,
    pasos: Vec<(Posicion, u8)>,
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
                    if !terreno::suelo(t, p) {
                        continue;
                    }
                    con_pasos[i / 64] |= 1 << (i % 64);
                    if terreno::transitable(t, p) {
                        transitables[i / 64] |= 1 << (i % 64);
                    }
                    if terreno::transitable_abriendo(t, p) {
                        abriendo[i / 64] |= 1 << (i % 64);
                    }
                    for q in terreno::vecinos(t, p) {
                        let mut marcas = 0;
                        if t.puerta_cerrada_en(q).is_none() {
                            marcas |= CAMINABLE;
                        }
                        if terreno::contacto(t, p, q) {
                            marcas |= CONTACTO;
                        }
                        pasos.push((q, marcas));
                    }
                }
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
        }
    }

    fn pasos_de(&self, p: Posicion) -> Option<&[(Posicion, u8)]> {
        let c = self.dims.casilla(p)?.indice();
        bit(&self.con_pasos, c)
            .then(|| &self.pasos[self.inicio[c] as usize..self.inicio[c + 1] as usize])
    }

    fn filtrar(&self, p: Posicion, marca: u8) -> Option<Vecinos> {
        let mut r = Vecinos::nuevo();
        for &(q, m) in self.pasos_de(p)? {
            if m & marca == marca {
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
    /// Igual que `terreno::pasos`: lo que no es caminable es una puerta
    /// cerrada.
    pub(crate) fn pasos(&self, p: Posicion) -> Option<Pasos> {
        let mut r = Pasos::nuevo();
        for &(q, m) in self.pasos_de(p)? {
            r.agregar(q, if m & CAMINABLE == CAMINABLE { 1 } else { 2 });
        }
        Some(r)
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
