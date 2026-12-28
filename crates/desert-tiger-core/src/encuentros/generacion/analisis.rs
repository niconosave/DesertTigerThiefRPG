//! Análisis del escenario (contrato 15, 4.6 y 4.14): los puestos de cada rol
//! de la guardia, dónde espera el jefe y dónde se guarda lo que se viene a
//! buscar. Corre sobre el encuentro recién armado para usar sus reglas de
//! movimiento, pero solo lee la geometría: no mira a los participantes, y
//! ningún puesto depende de la misión.
use super::super::vigilancia::{ClaseRol, LugaresDeGente, Puesto, Rol};
use super::super::*;
use super::plano::Punto;
use std::collections::VecDeque;

/// Un acceso es angosto si tiene hasta estas casillas de ancho.
const ANCHO_ANGOSTO: usize = 2;
/// Pasos hacia adentro del espacio a los que se para un centinela.
const PASOS_CENTINELA: i32 = 2;
/// Puestos de presentes como mucho: tantos como fichas puede haber.
const MAXIMO_PRESENTES: usize = 32;

/// Lo que activa los roles que no siempre están (contrato 15, 4.14).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) struct Custodia {
    /// El jefe tiene fortuna o hay en el lugar un objeto con `tesoro`.
    pub tesoro: bool,
    /// Algún actor del lugar es `PrisioneroDe` o `EsclavoDe` el jefe.
    pub prisioneros: bool,
}

/// Una cama del plano: dónde, el uso de su espacio y si es del asentamiento
/// (contrato 15, 4.17).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Cama {
    pub en: Posicion,
    pub uso: Option<super::Uso>,
    pub del_asentamiento: bool,
}

/// Lo que la receta marcó en el plano y el análisis necesita.
pub(super) struct Marcas<'a> {
    pub espacio_entrada: IdEspacio,
    pub espacio_blanco: IdEspacio,
    pub puntos: &'a BTreeMap<Punto, Posicion>,
    pub asentamiento: &'a BTreeSet<IdEspacio>,
    /// Dónde va lo que se viene a buscar, si la receta le dejó lugar.
    pub resguardo: Option<Posicion>,
    /// Los espacios públicos: calles, plazas y amarre fuera del
    /// asentamiento (contrato 15, 4.16).
    pub publicos: &'a BTreeSet<IdEspacio>,
    /// Los puestos del mercado, si hay.
    pub puestos_de_mercado: &'a [Posicion],
    /// Donde para la tropa fuera de guardia: barracas, patio y cocina
    /// (contrato 15, 4.16.3).
    pub de_la_tropa: &'a BTreeSet<IdEspacio>,
    /// Las camas, para los que duermen (contrato 15, 4.17).
    pub camas: &'a [Cama],
}

/// Separación entre los inicios de la gente: más no hace falta, y
/// buscar más lejos los manda a los bordes.
const SEPARACION_GENTE: u16 = 8;
/// Casillas del borde del tablero que las rondas de la ciudad no pisan.
const BORDE_RONDA: u16 = 4;
/// Ningún inicio de la gente queda más cerca de la entrada (caminando).
const LEJOS_DE_LA_ENTRADA: u32 = 10;
/// Inicios de cada lugar: tantos como su máximo de gente.
const INICIOS: (usize, usize, usize) = (6, 3, 2);
/// Lo que camina cada uno, ida, en la calle, el mercado y junto al agua.
const PASEO: (u32, u32, u32) = (12, 5, 8);

pub(crate) struct Analisis {
    /// Los accesos angostos, con sus rodeos.
    pub pasos: Vec<PasoTactico>,
    /// El puesto del jefe, en el lugar de honor.
    pub puesto_jefe: Puesto,
    /// Los roles activos, en el orden del reparto.
    pub roles: Vec<Rol>,
    /// Dónde trabaja cada presente, en el orden en que se reparten.
    pub presentes: Vec<Puesto>,
    /// Dónde trabajan los soldados fuera de guardia (contrato 15, 4.16.3).
    pub tropa: Vec<Puesto>,
    /// Las camas, para los que duermen (contrato 15, 4.17).
    pub camas: Vec<Cama>,
    /// Dónde anda la gente de la calle.
    pub gente: LugaresDeGente,
    /// Una ronda por pareja de la guardia de la ciudad, como mucho dos.
    pub rondas_de_ciudad: Vec<Puesto>,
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
    /// Hacia afuera del espacio, por el acceso.
    fn afuera_mirada(&self) -> (i8, i8) {
        (-self.adentro.0 as i8, -self.adentro.1 as i8)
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

    /// Casilla donde alguien puede empezar parado: pisable y sin una puerta
    /// cerrada encima. Las rondas pasan por las puertas; nadie arranca en
    /// una.
    fn parable(&self, p: Posicion) -> bool {
        self.pisable(p)
            && self.puerta_cerrada_en(p).is_none()
            && self
                .puerta_cerrada_en(Posicion { z: p.z + 1, ..p })
                .is_none()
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
        self.distancias_desde(self.entrada)
    }

    /// Lo que se camina desde `origen` hasta cada casilla alcanzable.
    fn distancias_desde(&self, origen: Posicion) -> BTreeMap<Posicion, u32> {
        let mut d = BTreeMap::from([(origen, 0)]);
        let mut cola = VecDeque::from([origen]);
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

    /// Como `distancias_desde`, pero por las aristas tipadas (incluye trepar):
    /// solo se usa de respaldo cuando el blanco no tiene dónde guardar lo
    /// valioso caminando, para que un acceso solo por trepada sea válido.
    fn distancias_trepando(&self, origen: Posicion) -> BTreeMap<Posicion, u32> {
        let vista = self.perspectiva_real();
        let mut d = BTreeMap::from([(origen, 0)]);
        let mut cola = VecDeque::from([origen]);
        while let Some(a) = cola.pop_front() {
            let siguiente = d[&a] + 1;
            for (b, _) in vista.pasos(a).iter() {
                let b = *b;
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
    /// Nadie se para sobre una puerta cerrada: si el acceso es una puerta y
    /// detrás empieza otro espacio (la habitación de una casa), el puesto
    /// pasa a la primera casilla de adentro.
    fn hacia_adentro(&self, desde: Posicion, d: (i32, i32), pasos: i32) -> Posicion {
        let espacio = self.espacio_en(desde);
        let mut mejor = desde;
        for k in 1..=pasos {
            match mover(desde, d, k) {
                Some(p) if self.espacio_en(p) == espacio && self.pisable(p) => mejor = p,
                _ => break,
            }
        }
        if !self.parable(mejor) {
            for k in 1..=pasos.max(1) {
                match mover(desde, d, k) {
                    Some(p) if self.parable(p) => return p,
                    Some(p) if self.pisable(p) => {}
                    _ => break,
                }
            }
            // Si adentro no hay dónde pararse, al lado de la puerta o
            // afuera, frente a ella.
            let (a, b) = (d.1, -d.0);
            for e in [(a, b), (-a, -b), (-d.0, -d.1)] {
                if let Some(p) = mover(desde, e, 1).filter(|p| self.parable(*p)) {
                    return p;
                }
            }
        }
        mejor
    }

    pub(super) fn analizar(
        &self,
        marcas: &Marcas,
        custodia: Custodia,
    ) -> Result<Analisis, ErrorEncuentro> {
        let espacio_blanco = marcas.espacio_blanco;
        let caminado = self.distancias_desde_la_entrada();
        let cercania = self.distancias_al_blanco(espacio_blanco);
        let por_espacio = self.por_espacio(&caminado);
        let casillas = |e: IdEspacio| por_espacio.get(&e).map_or(&[][..], Vec::as_slice);
        let lejos = |p: &Posicion| caminado.get(p).copied();
        // Del blanco hacia afuera: las casillas alcanzables, de la más lejana
        // de la entrada a la más cercana.
        let mut del_blanco = casillas(espacio_blanco).to_vec();
        del_blanco.sort_by_key(|p| (std::cmp::Reverse(lejos(p)), *p));
        let lugar_jefe = match marcas.puntos.get(&Punto::Honor) {
            Some(&h) if self.espacio_en(h) == Some(espacio_blanco) && self.pisable(h) => h,
            _ => match del_blanco.first() {
                Some(&h) => h,
                None => *self
                    .distancias_trepando(self.entrada)
                    .keys()
                    .filter(|p| self.espacio_en(**p) == Some(espacio_blanco) && self.pisable(**p))
                    .max_by_key(|p| (*p,))
                    .ok_or("el blanco no tiene dónde pararse")?,
            },
        };
        let pasos = self.pasos_tacticos(marcas.espacio_entrada, &cercania, &caminado, &casillas);

        // El jefe mira hacia el acceso del blanco por donde se llega antes.
        let accesos_blanco = self.accesos(
            espacio_blanco,
            &cercania,
            &caminado,
            casillas(espacio_blanco),
        );
        let hacia = accesos_blanco.first().map_or(self.entrada, Acceso::centro);
        let puesto_jefe = Puesto {
            puntos: vec![lugar_jefe],
            mirada: mirada(lugar_jefe, hacia),
        };

        let mut ocupadas = BTreeSet::from([lugar_jefe]);
        let mut roles = vec![];
        // Nadie queda fijo en el cruce de un camino de ladrón, salvo el
        // carcelero, que cuida todo el calabozo (contrato 20, §11.2).
        let cruces = self.cruces_de_ladron();
        let ninguno = BTreeSet::new();
        if !marcas.asentamiento.is_empty() {
            let puestos = self.puestos_de_entradas(
                marcas,
                lugar_jefe,
                &caminado,
                &casillas,
                &cruces,
                &mut ocupadas,
            );
            if !puestos.is_empty() {
                roles.push(Rol {
                    clase: ClaseRol::Entradas,
                    puestos,
                });
            }
        }
        // Los guardaespaldas que sobran se paran junto al jefe al apostarse.
        roles.push(Rol {
            clase: ClaseRol::Guardaespaldas,
            puestos: self.puestos_de_accesos(
                espacio_blanco,
                &caminado,
                &casillas,
                &cruces,
                &mut ocupadas,
            ),
        });
        for (clase, punto, activo) in [
            (ClaseRol::Tesoro, Punto::Tesoro, custodia.tesoro),
            (ClaseRol::Calabozo, Punto::Cautiverio, custodia.prisioneros),
        ] {
            let Some(espacio) = marcas.puntos.get(&punto).and_then(|p| self.espacio_en(*p)) else {
                continue;
            };
            let evitar = if clase == ClaseRol::Calabozo {
                &ninguno
            } else {
                &cruces
            };
            if activo {
                roles.push(Rol {
                    clase,
                    puestos: self.puestos_de_accesos(
                        espacio,
                        &caminado,
                        &casillas,
                        evitar,
                        &mut ocupadas,
                    ),
                });
            }
        }

        // Lo valioso va donde la receta lo guarda (`Tesoro`, `Cautiverio`);
        // si no lo marcó, cerca del jefe, donde lo tenga a la vista sin
        // tenerlo encima: lejos del borde y de las caídas, atado a una roca o
        // un tronco si hay uno a mano.
        let libre = |p: &Posicion| {
            !ocupadas.contains(p)
                && !roles
                    .iter()
                    .flat_map(|r| &r.puestos)
                    .any(|q| q.puntos.contains(p))
        };
        let lugar_resguardado = marcas
            .resguardo
            .filter(|p| lejos(p).is_some() && libre(p))
            .or_else(|| self.junto_al_jefe(lugar_jefe, &del_blanco, &libre, &lejos))
            .or_else(|| del_blanco.iter().copied().find(libre))
            .or_else(|| {
                // Respaldo para un blanco solo alcanzable trepando: lo que se
                // guarda puede ir a cualquier casilla de su espacio a la que
                // se llega por una arista tipada.
                let trepando = self.distancias_trepando(self.entrada);
                trepando
                    .keys()
                    .filter(|p| self.espacio_en(**p) == Some(espacio_blanco) && libre(p))
                    .min_by_key(|p| (*p,))
                    .copied()
            })
            .ok_or("el blanco no tiene dónde guardar")?;
        ocupadas.extend(
            roles
                .iter()
                .flat_map(|r| r.puestos.iter().map(|p| p.puntos[0])),
        );
        ocupadas.insert(lugar_resguardado);
        let presentes = self.puestos_de_presentes(marcas, None, &caminado, &casillas, &ocupadas);
        // La tropa no pisa las tareas de los presentes.
        ocupadas.extend(presentes.iter().flat_map(|p| p.puntos.iter().copied()));
        let tropa = if marcas.de_la_tropa.is_empty() {
            vec![]
        } else {
            self.puestos_de_presentes(
                marcas,
                Some(marcas.de_la_tropa),
                &caminado,
                &casillas,
                &ocupadas,
            )
        };
        let publicas: Vec<Posicion> = marcas
            .publicos
            .iter()
            .flat_map(|e| casillas(*e).iter().copied())
            .filter(|p| self.parable(*p) && !ocupadas.contains(p))
            .collect();
        let gente = self.lugares_de_gente(marcas, &caminado, &publicas);
        // Las rondas no van pegadas al borde del tablero.
        let adentro: Vec<Posicion> = publicas
            .iter()
            .copied()
            .filter(|p| {
                p.x >= BORDE_RONDA
                    && p.y >= BORDE_RONDA
                    && p.x + BORDE_RONDA < self.ancho
                    && p.y + BORDE_RONDA < self.alto
            })
            .collect();
        let rondas_de_ciudad = self.rondas_de_ciudad(
            &caminado,
            if adentro.is_empty() {
                &publicas
            } else {
                &adentro
            },
        );
        Ok(Analisis {
            pasos,
            puesto_jefe,
            roles,
            presentes,
            tropa,
            camas: marcas.camas.to_vec(),
            gente,
            rondas_de_ciudad,
            lugar_jefe,
            lugar_resguardado,
        })
    }

    /// Dónde se deja lo valioso sin un lugar marcado: de 2 a 4 casillas del
    /// jefe, a su altura, sin borde ni caída alrededor. Primero junto a algo
    /// macizo donde atarlo; después a 3 casillas; después lo más lejos de la
    /// entrada.
    fn junto_al_jefe(
        &self,
        jefe: Posicion,
        del_blanco: &[Posicion],
        libre: &impl Fn(&Posicion) -> bool,
        lejos: &impl Fn(&Posicion) -> Option<u32>,
    ) -> Option<Posicion> {
        let vecinos = |p: Posicion| {
            [(-1, 0), (1, 0), (0, -1), (0, 1)]
                .into_iter()
                .map(move |d| mover(p, d, 1))
        };
        let maciza = |q: Posicion| matches!(self.terreno(q), Some(Celda::Muro | Celda::Solido(_)));
        del_blanco
            .iter()
            .copied()
            .filter(|p| libre(p) && p.z.abs_diff(jefe.z) <= 1)
            .filter_map(|p| {
                let d = p.x.abs_diff(jefe.x).max(p.y.abs_diff(jefe.y));
                if !(2..=4).contains(&d) {
                    return None;
                }
                // Ni en el borde del mapa ni junto a una caída o al agua.
                let firme = vecinos(p).all(|q| q.is_some_and(|q| self.pisable(q) || maciza(q)));
                if !firme {
                    return None;
                }
                let atado = vecinos(p).flatten().any(maciza);
                Some(((!atado, d.abs_diff(3), std::cmp::Reverse(lejos(&p))), p))
            })
            .min_by_key(|&(clave, p)| (clave, p))
            .map(|(_, p)| p)
    }

    /// Los accesos angostos de cada espacio, con sus rodeos.
    fn pasos_tacticos<'c>(
        &self,
        espacio_entrada: IdEspacio,
        cercania: &BTreeMap<IdEspacio, u32>,
        caminado: &BTreeMap<Posicion, u32>,
        casillas: &impl Fn(IdEspacio) -> &'c [Posicion],
    ) -> Vec<PasoTactico> {
        let mut espacios: Vec<IdEspacio> = cercania
            .keys()
            .copied()
            .filter(|e| *e != espacio_entrada)
            .collect();
        espacios.sort_by_key(|e| (cercania[e], *e));
        let mut pasos = vec![];
        for espacio in espacios {
            for acceso in self.accesos(espacio, cercania, caminado, casillas(espacio)) {
                if acceso.angosto() {
                    pasos.push(PasoTactico {
                        id: IdPaso(pasos.len() as u16),
                        casillas: acceso.afuera.clone(),
                        ancho: acceso.afuera.len().min(usize::from(u8::MAX)) as u8,
                        une: (espacio, acceso.hacia),
                        rodeos: vec![],
                    });
                }
            }
        }
        notas::derivar_rodeos(&mut pasos);
        pasos
    }

    /// Los accesos de `espacio` hacia cualquier vecino, del más cercano a la
    /// entrada al más lejano.
    fn accesos_de<'c>(
        &self,
        espacio: IdEspacio,
        caminado: &BTreeMap<Posicion, u32>,
        casillas: &impl Fn(IdEspacio) -> &'c [Posicion],
    ) -> Vec<Acceso> {
        let cercania = self.distancias_al_blanco(espacio);
        self.accesos(espacio, &cercania, caminado, casillas(espacio))
    }

    /// Las casillas donde un camino de ladrón pasa de afuera al recinto
    /// (contrato 20, §11.2): el par seguido de la cadena que cruza.
    fn cruces_de_ladron(&self) -> BTreeSet<Posicion> {
        let recinto = |p: Posicion| {
            self.espacio_en(p)
                .is_some_and(|e| self.contexto.recinto.contains(&e))
        };
        self.contexto
            .caminos
            .iter()
            .filter(|c| c.ojos == Ojos::Especial)
            .flat_map(|c| c.casillas.windows(2))
            .filter(|par| !recinto(par[0]) && recinto(par[1]))
            .flat_map(|par| [par[0], par[1]])
            .collect()
    }

    /// Un puesto por acceso de `espacio`: un centinela si es angosto, una
    /// ronda entre las puntas si es ancho. Las casillas tomadas por otro
    /// puesto se saltean, y también los accesos que tocan `evitar`.
    fn puestos_de_accesos<'c>(
        &self,
        espacio: IdEspacio,
        caminado: &BTreeMap<Posicion, u32>,
        casillas: &impl Fn(IdEspacio) -> &'c [Posicion],
        evitar: &BTreeSet<Posicion>,
        ocupadas: &mut BTreeSet<Posicion>,
    ) -> Vec<Puesto> {
        let mut puestos = vec![];
        for acceso in self
            .accesos_de(espacio, caminado, casillas)
            .into_iter()
            .filter(|a| !a.casillas.iter().any(|c| evitar.contains(c)))
        {
            let afuera = acceso.afuera_mirada();
            if acceso.angosto() {
                let p = self.hacia_adentro(acceso.centro(), acceso.adentro, PASOS_CENTINELA);
                if ocupadas.insert(p) {
                    puestos.push(Puesto {
                        puntos: vec![p],
                        mirada: afuera,
                    });
                }
            } else {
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
        puestos
    }

    /// Dónde trabajan los presentes (contrato 15, 4.14): cada uno en un
    /// espacio distinto del asentamiento (sin asentamiento, del plano), sin
    /// contar el de la entrada ni el del jefe, de los más cercanos a la
    /// entrada del grupo a los más lejanos; si sobran, se vuelve a empezar.
    /// Empiezan en la casilla libre más lejana de los accesos y van y vienen
    /// hasta la casilla más cercana del vecino de menor id. Con `solo`,
    /// únicamente en esos espacios (la tropa, 4.16.3).
    fn puestos_de_presentes<'c>(
        &self,
        marcas: &Marcas,
        solo: Option<&BTreeSet<IdEspacio>>,
        caminado: &BTreeMap<Posicion, u32>,
        casillas: &impl Fn(IdEspacio) -> &'c [Posicion],
        ocupadas: &BTreeSet<Posicion>,
    ) -> Vec<Puesto> {
        let todos: Vec<IdEspacio> = if let Some(solo) = solo {
            solo.iter().copied().collect()
        } else if marcas.asentamiento.is_empty() {
            (0..self.contexto.espacios.len() as u16)
                .map(IdEspacio)
                .collect()
        } else {
            marcas.asentamiento.iter().copied().collect()
        };
        let mut espacios: Vec<IdEspacio> = todos
            .into_iter()
            .filter(|e| *e != marcas.espacio_entrada && *e != marcas.espacio_blanco)
            .filter(|e| !casillas(*e).is_empty())
            .collect();
        if espacios.is_empty() {
            espacios.push(marcas.espacio_blanco);
        }
        let cerca = |e: &IdEspacio| {
            casillas(*e)
                .iter()
                .filter_map(|p| caminado.get(p))
                .min()
                .copied()
                .unwrap_or(u32::MAX)
        };
        espacios.sort_by_key(|e| (cerca(e), *e));
        // Por espacio: sus casillas libres, de la más lejana de los accesos
        // a la más cercana, y la casilla del vecino adonde va.
        let tareas: Vec<(Vec<Posicion>, Option<Posicion>)> = espacios
            .iter()
            .map(|&e| {
                let accesos = self.accesos_de(e, caminado, casillas);
                let centros: Vec<Posicion> = accesos.iter().map(Acceso::centro).collect();
                let lejos_de_accesos =
                    |p: &Posicion| centros.iter().map(|c| distancia(*p, *c)).min().unwrap_or(0);
                let mut libres: Vec<Posicion> = casillas(e)
                    .iter()
                    .copied()
                    .filter(|p| self.parable(*p) && !ocupadas.contains(p))
                    .collect();
                libres.sort_by_key(|p| (std::cmp::Reverse(lejos_de_accesos(p)), *p));
                let vecino = accesos.iter().map(|a| a.hacia).min();
                let destino = vecino.zip(libres.first()).and_then(|(v, desde)| {
                    casillas(v)
                        .iter()
                        .copied()
                        .filter(|p| self.parable(*p) && !ocupadas.contains(p))
                        .min_by_key(|p| (distancia(*desde, *p), *p))
                });
                (libres, destino)
            })
            .collect();
        let mut puestos = vec![];
        for vuelta in 0..MAXIMO_PRESENTES {
            let mut alguno = false;
            for (libres, destino) in &tareas {
                let Some(&inicio) = libres.get(vuelta) else {
                    continue;
                };
                alguno = true;
                let puntos: Vec<Posicion> = std::iter::once(inicio).chain(*destino).collect();
                puestos.push(Puesto {
                    mirada: mirada(inicio, puntos[puntos.len() - 1]),
                    puntos,
                });
                if puestos.len() == MAXIMO_PRESENTES {
                    return puestos;
                }
            }
            if !alguno {
                break;
            }
        }
        puestos
    }

    /// Dónde anda la gente (contrato 15, 4.16): los inicios, de a uno, en
    /// la candidata más lejana de la entrada y de los ya elegidos, y el
    /// destino a `PASEO` pasos caminando.
    fn lugares_de_gente(
        &self,
        marcas: &Marcas,
        caminado: &BTreeMap<Posicion, u32>,
        publicas: &[Posicion],
    ) -> LugaresDeGente {
        let lejos = |p: &Posicion| caminado.get(p).is_some_and(|d| *d >= LEJOS_DE_LA_ENTRADA);
        let junto_a_un_puesto = |p: &Posicion| {
            marcas
                .puestos_de_mercado
                .iter()
                .any(|q| q.z == p.z && distancia(*p, *q) == 1)
        };
        let agua_cerca = |p: &Posicion| {
            (-2i32..=2).any(|dx| {
                (-2i32..=2).any(|dy| {
                    (0..=2).any(|dz| {
                        let (x, y) = (i32::from(p.x) + dx, i32::from(p.y) + dy);
                        x >= 0
                            && y >= 0
                            && p.z >= dz
                            && matches!(
                                self.terreno(Posicion {
                                    x: x as u16,
                                    y: y as u16,
                                    z: p.z - dz,
                                }),
                                Some(Celda::Agua(_))
                            )
                    })
                })
            })
        };
        let mercado: Vec<Posicion> = publicas
            .iter()
            .copied()
            .filter(|p| lejos(p) && junto_a_un_puesto(p))
            .collect();
        let agua: Vec<Posicion> = publicas
            .iter()
            .copied()
            .filter(|p| lejos(p) && agua_cerca(p))
            .collect();
        let calle: Vec<Posicion> = publicas
            .iter()
            .copied()
            .filter(|p| lejos(p) && !junto_a_un_puesto(p))
            .collect();
        // Repartidos por el barrio, lo más cerca del centro que se pueda.
        let centro = Posicion {
            x: self.ancho / 2,
            y: self.alto / 2,
            z: 0,
        };
        let mut elegidos: Vec<Posicion> = vec![];
        let mut puestos = |candidatas: &[Posicion], cuantos: usize, paseo: u32| {
            let mut r = vec![];
            for _ in 0..cuantos {
                let Some(inicio) = candidatas
                    .iter()
                    .copied()
                    .filter(|p| !elegidos.contains(p))
                    .max_by_key(|p| {
                        let cerca = elegidos
                            .iter()
                            .map(|q| distancia(*p, *q))
                            .min()
                            .unwrap_or(u16::MAX)
                            .min(SEPARACION_GENTE);
                        (cerca, std::cmp::Reverse((distancia(*p, centro), *p)))
                    })
                else {
                    break;
                };
                elegidos.push(inicio);
                let desde = self.distancias_desde(inicio);
                let destino = candidatas
                    .iter()
                    .copied()
                    .filter(|p| *p != inicio)
                    .filter_map(|p| desde.get(&p).map(|d| (d.abs_diff(paseo), p)))
                    .min()
                    .map_or(inicio, |(_, p)| p);
                r.push(Puesto {
                    mirada: mirada(inicio, destino),
                    puntos: vec![inicio, destino],
                });
            }
            r
        };
        LugaresDeGente {
            mercado: puestos(&mercado, INICIOS.1, PASEO.1),
            agua: puestos(&agua, INICIOS.2, PASEO.2),
            calle: puestos(&calle, INICIOS.0, PASEO.0),
        }
    }

    /// Las rondas de la guardia de la ciudad (contrato 15, 4.16): la
    /// primera, de la casilla pública más lejana de la entrada a la más
    /// lejana de esa; la segunda, de la más lejana de las dos puntas de la
    /// primera a la más lejana de esa.
    fn rondas_de_ciudad(
        &self,
        caminado: &BTreeMap<Posicion, u32>,
        publicas: &[Posicion],
    ) -> Vec<Puesto> {
        let mas_lejana = |desde: &[&BTreeMap<Posicion, u32>]| {
            publicas
                .iter()
                .copied()
                .filter_map(|p| {
                    desde
                        .iter()
                        .map(|d| d.get(&p).copied())
                        .min()
                        .flatten()
                        .map(|d| (d, std::cmp::Reverse(p)))
                })
                .max()
                .map(|(_, std::cmp::Reverse(p))| p)
        };
        let ronda = |a: Posicion, b: Posicion| Puesto {
            mirada: mirada(a, b),
            puntos: vec![a, b],
        };
        let Some(a) = mas_lejana(&[caminado]) else {
            return vec![];
        };
        let desde_a = self.distancias_desde(a);
        let Some(b) = mas_lejana(&[&desde_a]) else {
            return vec![];
        };
        let desde_b = self.distancias_desde(b);
        let mut rondas = vec![ronda(a, b)];
        if let Some(c) = mas_lejana(&[&desde_a, &desde_b]) {
            let desde_c = self.distancias_desde(c);
            if let Some(d) = mas_lejana(&[&desde_c]) {
                rondas.push(ronda(c, d));
            }
        }
        rondas
    }

    /// Los puestos del rol `Entradas`: un centinela por entrada del
    /// asentamiento, de la más cercana al jefe a la más lejana; una ronda por
    /// espacio de paso; y otra vuelta de centinelas junto a los primeros.
    fn puestos_de_entradas<'c>(
        &self,
        marcas: &Marcas,
        lugar_jefe: Posicion,
        caminado: &BTreeMap<Posicion, u32>,
        casillas: &impl Fn(IdEspacio) -> &'c [Posicion],
        cruces: &BTreeSet<Posicion>,
        ocupadas: &mut BTreeSet<Posicion>,
    ) -> Vec<Puesto> {
        let asentamiento = marcas.asentamiento;
        let desde_jefe = self.distancias_desde(lugar_jefe);
        let cerca_de = |d: &BTreeMap<Posicion, u32>, cs: &[Posicion]| {
            cs.iter()
                .filter_map(|p| d.get(p))
                .min()
                .copied()
                .unwrap_or(u32::MAX)
        };
        // (distancia al jefe, casilla, mirada)
        let mut entradas = vec![];
        // (distancia a la entrada del grupo, espacio, puntas)
        let mut de_paso = vec![];
        for &espacio in asentamiento {
            let accesos = self.accesos_de(espacio, caminado, casillas);
            for acceso in accesos
                .iter()
                .filter(|a| !asentamiento.contains(&a.hacia))
                .filter(|a| !a.casillas.iter().any(|c| cruces.contains(c)))
            {
                let p = self.hacia_adentro(acceso.centro(), acceso.adentro, PASOS_CENTINELA);
                entradas.push((
                    cerca_de(&desde_jefe, &acceso.casillas),
                    p,
                    acceso.afuera_mirada(),
                ));
            }
            if espacio != marcas.espacio_blanco && accesos.len() >= 3 {
                let centros: Vec<Posicion> = accesos
                    .iter()
                    .map(|a| self.hacia_adentro(a.centro(), a.adentro, 1))
                    .collect();
                de_paso.push((
                    cerca_de(caminado, casillas(espacio)),
                    espacio,
                    puntas(&centros),
                ));
            }
        }
        entradas.sort();
        de_paso.sort();
        let mut puestos = vec![];
        let mut centinelas = vec![];
        for (_, p, mirada) in entradas {
            if ocupadas.insert(p) {
                centinelas.push((p, mirada));
                puestos.push(Puesto {
                    puntos: vec![p],
                    mirada,
                });
            }
        }
        for (_, _, (a, b)) in de_paso {
            if a != b && ocupadas.insert(a) {
                puestos.push(Puesto {
                    puntos: vec![a, b],
                    mirada: mirada(a, b),
                });
            }
        }
        for (p, m) in centinelas {
            let costado = [
                (i32::from(m.1), -i32::from(m.0)),
                (-i32::from(m.1), i32::from(m.0)),
            ];
            let junto = costado
                .into_iter()
                .filter_map(|d| mover(p, d, 1))
                .find(|q| {
                    self.espacio_en(*q) == self.espacio_en(p)
                        && self.pisable(*q)
                        && !ocupadas.contains(q)
                });
            if let Some(q) = junto {
                ocupadas.insert(q);
                puestos.push(Puesto {
                    puntos: vec![q],
                    mirada: m,
                });
            }
        }
        puestos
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
