//! Análisis del escenario (contrato 15, sección 4.6): desde dónde se vigila,
//! dónde espera el jefe y dónde se guarda lo que se viene a buscar. Corre
//! sobre el encuentro recién armado para usar sus reglas de movimiento, pero
//! solo lee la geometría: no mira a los participantes.
use super::super::vigilancia::Puesto;
use super::super::*;
use std::collections::VecDeque;

/// Un acceso es angosto si tiene hasta estas casillas de ancho.
const ANCHO_ANGOSTO: usize = 2;
/// Pasos hacia adentro del espacio a los que se para un centinela.
const PASOS_CENTINELA: i32 = 2;

pub(super) struct Analisis {
    /// Los accesos angostos, con sus rodeos.
    pub pasos: Vec<PasoTactico>,
    /// Puestos en orden de prioridad; el primero es el del jefe.
    pub puestos: Vec<Puesto>,
    /// Donde espera el jefe: el lugar de honor.
    pub lugar_jefe: Posicion,
    /// Dónde va el tesoro o el cautivo.
    pub lugar_resguardado: Posicion,
}

/// Casillas de un espacio en contacto con un espacio más lejano del blanco.
struct Acceso {
    /// Ordenadas por posición: en una frontera recta, de una punta a la otra.
    casillas: Vec<Posicion>,
    /// Las casillas de afuera en contacto con el acceso: el hueco mismo, si
    /// el muro es del espacio de afuera. Son las casillas del paso táctico.
    afuera: Vec<Posicion>,
    /// Dirección hacia adentro del espacio, desde la casilla de afuera.
    adentro: (i32, i32),
    /// El espacio más lejano con el que está en contacto.
    hacia: IdEspacio,
    /// Lo que se camina desde la entrada hasta la casilla más cercana.
    distancia: u32,
}

impl Acceso {
    fn angosto(&self) -> bool {
        self.casillas.len() <= ANCHO_ANGOSTO
    }
    /// La casilla del medio.
    fn centro(&self) -> Posicion {
        self.casillas[(self.casillas.len() - 1) / 2]
    }
}

fn mover(p: Posicion, d: (i32, i32), pasos: i32) -> Option<Posicion> {
    let x = i32::from(p.x) + d.0 * pasos;
    let y = i32::from(p.y) + d.1 * pasos;
    Some(Posicion {
        x: u16::try_from(x).ok()?,
        y: u16::try_from(y).ok()?,
        z: p.z,
    })
}

fn mirada(desde: Posicion, hacia: Posicion) -> (i8, i8) {
    (
        (i32::from(hacia.x) - i32::from(desde.x)).signum() as i8,
        (i32::from(hacia.y) - i32::from(desde.y)).signum() as i8,
    )
}

impl Encuentro {
    /// Casilla donde se puede parar alguien, con o sin puertas cerradas: una
    /// puerta no impide vigilar el paso que cierra.
    fn pisable(&self, p: Posicion) -> bool {
        self.suelo(p) && self.obstaculo_en_perfil(p).is_none()
    }

    /// Las casillas a las que se llega caminando desde la entrada, por
    /// espacio.
    fn por_espacio(
        &self,
        caminado: &BTreeMap<Posicion, u32>,
    ) -> BTreeMap<IdEspacio, Vec<Posicion>> {
        let mut r: BTreeMap<IdEspacio, Vec<Posicion>> = BTreeMap::new();
        for p in caminado.keys() {
            if let Some(e) = self.espacio_en(*p) {
                r.entry(e).or_default().push(*p);
            }
        }
        r
    }

    /// Lo que se camina desde la entrada hasta cada casilla alcanzable.
    fn distancias_desde_la_entrada(&self) -> BTreeMap<Posicion, u32> {
        let mut d = BTreeMap::from([(self.entrada, 0)]);
        let mut cola = VecDeque::from([self.entrada]);
        while let Some(a) = cola.pop_front() {
            let siguiente = d[&a] + 1;
            for b in self.vecinos(a) {
                if let std::collections::btree_map::Entry::Vacant(e) = d.entry(b) {
                    e.insert(siguiente);
                    cola.push_back(b);
                }
            }
        }
        d
    }

    /// Distancia de cada espacio al del blanco en el grafo de conexiones,
    /// sin contar la salida.
    fn distancias_al_blanco(&self, blanco: IdEspacio) -> BTreeMap<IdEspacio, u32> {
        let mut d = BTreeMap::from([(blanco, 0)]);
        let mut cola = VecDeque::from([blanco]);
        while let Some(a) = cola.pop_front() {
            let siguiente = d[&a] + 1;
            for c in &self.contexto.conexiones {
                if c.salida || c.desde == c.hasta {
                    continue;
                }
                let otro = if c.desde == a {
                    c.hasta
                } else if c.hasta == a {
                    c.desde
                } else {
                    continue;
                };
                if let std::collections::btree_map::Entry::Vacant(e) = d.entry(otro) {
                    e.insert(siguiente);
                    cola.push_back(otro);
                }
            }
        }
        d
    }

    /// Los accesos de un espacio, del más cercano a la entrada al más lejano.
    fn accesos(
        &self,
        espacio: IdEspacio,
        cercania: &BTreeMap<IdEspacio, u32>,
        caminado: &BTreeMap<Posicion, u32>,
        casillas: &[Posicion],
    ) -> Vec<Acceso> {
        let propia = cercania[&espacio];
        // Cada casilla de contacto, con su dirección hacia adentro y el
        // espacio de afuera.
        let mut contacto: BTreeMap<Posicion, ((i32, i32), IdEspacio)> = BTreeMap::new();
        let mut de_afuera: BTreeMap<Posicion, BTreeSet<Posicion>> = BTreeMap::new();
        for &q in casillas {
            for r in self.vecinos(q) {
                let (dx, dy) = (
                    i32::from(q.x) - i32::from(r.x),
                    i32::from(q.y) - i32::from(r.y),
                );
                if dx.abs() + dy.abs() != 1 {
                    continue;
                }
                let Some(otro) = self.espacio_en(r).filter(|_| caminado.contains_key(&r)) else {
                    continue;
                };
                if cercania.get(&otro).is_some_and(|&d| d > propia) {
                    contacto.entry(q).or_insert(((dx, dy), otro));
                    de_afuera.entry(q).or_default().insert(r);
                }
            }
        }
        // Cada componente conexa es un acceso.
        let mut accesos = vec![];
        let mut pendientes: BTreeSet<Posicion> = contacto.keys().copied().collect();
        while let Some(inicio) = pendientes.pop_first() {
            let mut casillas = vec![inicio];
            let mut cola = VecDeque::from([inicio]);
            while let Some(a) = cola.pop_front() {
                for d in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    if let Some(b) = mover(a, d, 1)
                        && pendientes.remove(&b)
                    {
                        casillas.push(b);
                        cola.push_back(b);
                    }
                }
            }
            casillas.sort();
            let centro = casillas[(casillas.len() - 1) / 2];
            let (adentro, hacia) = contacto[&centro];
            let distancia = casillas
                .iter()
                .filter_map(|p| caminado.get(p))
                .min()
                .copied()
                .unwrap_or(u32::MAX);
            let afuera: BTreeSet<Posicion> = casillas
                .iter()
                .flat_map(|q| de_afuera[q].iter().copied())
                .collect();
            accesos.push(Acceso {
                afuera: afuera.into_iter().collect(),
                casillas,
                adentro,
                hacia,
                distancia,
            });
        }
        accesos.sort_by_key(|a| (a.distancia, a.casillas[0]));
        accesos
    }

    /// La casilla más adentro, hasta `pasos`, a la que se llega derecho desde
    /// el acceso sin salir del espacio.
    fn hacia_adentro(&self, desde: Posicion, d: (i32, i32), pasos: i32) -> Posicion {
        let espacio = self.espacio_en(desde);
        let mut mejor = desde;
        for k in 1..=pasos {
            match mover(desde, d, k) {
                Some(p) if self.espacio_en(p) == espacio && self.pisable(p) => mejor = p,
                _ => break,
            }
        }
        mejor
    }

    pub(super) fn analizar(
        &self,
        espacio_entrada: IdEspacio,
        espacio_blanco: IdEspacio,
        honor: Option<Posicion>,
    ) -> Result<Analisis, ErrorEncuentro> {
        let caminado = self.distancias_desde_la_entrada();
        let cercania = self.distancias_al_blanco(espacio_blanco);
        let por_espacio = self.por_espacio(&caminado);
        let casillas = |e: IdEspacio| por_espacio.get(&e).map_or(&[][..], Vec::as_slice);
        let lejos = |p: &Posicion| caminado.get(p).copied();
        // Del blanco hacia afuera: las casillas alcanzables, de la más lejana
        // de la entrada a la más cercana.
        let mut del_blanco = casillas(espacio_blanco).to_vec();
        del_blanco.sort_by_key(|p| (std::cmp::Reverse(lejos(p)), *p));
        let lugar_jefe = match honor {
            Some(h) if self.espacio_en(h) == Some(espacio_blanco) && self.pisable(h) => h,
            _ => *del_blanco
                .first()
                .ok_or("el blanco no tiene dónde pararse")?,
        };

        let mut espacios: Vec<IdEspacio> = cercania
            .keys()
            .copied()
            .filter(|e| *e != espacio_entrada)
            .collect();
        espacios.sort_by_key(|e| (cercania[e], *e));

        let mut puestos = vec![];
        let mut ocupadas = BTreeSet::from([lugar_jefe]);
        let mut pasos = vec![];
        for espacio in espacios {
            let accesos = self.accesos(espacio, &cercania, &caminado, casillas(espacio));
            if espacio == espacio_blanco {
                // El jefe mira hacia el acceso por donde se llega antes.
                let hacia = accesos.first().map_or(self.entrada, Acceso::centro);
                puestos.push(Puesto {
                    puntos: vec![lugar_jefe],
                    mirada: mirada(lugar_jefe, hacia),
                });
            }
            // Detrás de cada centinela: de ahí a ahí va la ronda entre pasos.
            let mut detras = vec![];
            for acceso in &accesos {
                let afuera = (-acceso.adentro.0, -acceso.adentro.1);
                let afuera = (afuera.0 as i8, afuera.1 as i8);
                if acceso.angosto() {
                    let p = self.hacia_adentro(acceso.centro(), acceso.adentro, PASOS_CENTINELA);
                    pasos.push(PasoTactico {
                        id: IdPaso(pasos.len() as u16),
                        casillas: acceso.afuera.clone(),
                        ancho: acceso.afuera.len().min(usize::from(u8::MAX)) as u8,
                        une: (espacio, acceso.hacia),
                        rodeos: vec![],
                    });
                    if ocupadas.insert(p) {
                        detras.push(self.hacia_adentro(
                            acceso.centro(),
                            acceso.adentro,
                            PASOS_CENTINELA + 1,
                        ));
                        puestos.push(Puesto {
                            puntos: vec![p],
                            mirada: afuera,
                        });
                    }
                } else {
                    // Una ronda entre las dos puntas, una casilla hacia adentro.
                    let (a, b) = puntas(&acceso.casillas);
                    let a = self.hacia_adentro(a, acceso.adentro, 1);
                    let b = self.hacia_adentro(b, acceso.adentro, 1);
                    if a != b && ocupadas.insert(a) {
                        puestos.push(Puesto {
                            puntos: vec![a, b],
                            mirada: afuera,
                        });
                    }
                }
            }
            // Con dos o más pasos angostos, alguien va y viene entre los dos
            // primeros centinelas, por detrás de ellos.
            if let [a, b, ..] = detras[..]
                && a != b
                && !ocupadas.contains(&a)
                && ocupadas.insert(a)
            {
                puestos.push(Puesto {
                    puntos: vec![a, b],
                    mirada: mirada(a, b),
                });
            }
        }
        notas::derivar_rodeos(&mut pasos);

        // Lo valioso, lo más lejos posible de la entrada, donde no haya
        // nadie apostado.
        let lugar_resguardado = del_blanco
            .iter()
            .copied()
            .find(|p| !ocupadas.contains(p) && !puestos.iter().any(|q| q.puntos.contains(p)))
            .ok_or("el blanco no tiene dónde guardar")?;
        Ok(Analisis {
            pasos,
            puestos,
            lugar_jefe,
            lugar_resguardado,
        })
    }
}

impl Encuentro {
    /// Cuántos accesos tiene el espacio del blanco, para las pruebas de I7.
    #[cfg(test)]
    pub(super) fn accesos_del_blanco(&self, blanco: IdEspacio) -> usize {
        let caminado = self.distancias_desde_la_entrada();
        let cercania = self.distancias_al_blanco(blanco);
        let por_espacio = self.por_espacio(&caminado);
        self.accesos(blanco, &cercania, &caminado, &por_espacio[&blanco])
            .len()
    }
}

/// Las dos casillas más alejadas entre sí.
fn puntas(casillas: &[Posicion]) -> (Posicion, Posicion) {
    let mut mejor = (casillas[0], casillas[0]);
    let mut lejos = 0;
    for (i, &a) in casillas.iter().enumerate() {
        for &b in &casillas[i + 1..] {
            let d = distancia(a, b);
            if d > lejos {
                lejos = d;
                mejor = (a, b);
            }
        }
    }
    mejor
}
