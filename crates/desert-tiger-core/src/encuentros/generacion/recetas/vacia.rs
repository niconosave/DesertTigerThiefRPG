//! La receta vacía: un solo espacio de suelo, sin nada, del tamaño que pida
//! el combate de prueba (diseño de los combates de prueba, 3.3). No se usa en
//! la partida. La entrada del grupo queda en el borde oeste. Puede llevar un
//! obstáculo: un muro de lado a lado con pasos angostos, o dos alturas unidas
//! solo por una escalera.
use super::super::super::*;
use super::super::plano::{Plano, Punto, Zona};

const ALTURA: u16 = 10;
/// La losa de la mitad alta, con la escalera.
const LOSA_ALTA: u16 = 4;

/// Lo que corta el espacio vacío.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Obstaculo {
    Ninguno,
    /// Un muro de lado a lado, cerca del grupo, con tres pasos angostos.
    Pasos,
    /// La mitad de los rivales, más alta; se sube solo por la escalera del
    /// medio.
    Escalera,
    /// Una pared continua de tres niveles de lado a lado, sin escalera: solo
    /// se cruza trepando (contrato 17).
    Pared,
    /// Dos losas a la misma altura separadas por un foso de una casilla, con
    /// piso abajo del foso: solo se cruza saltando (contrato 17).
    Hueco,
    /// Una franja de agua profunda: se cruza nadando por su superficie.
    Agua,
}

/// El tamaño del espacio vacío y lo que lo corta.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Vacia {
    pub ancho: u16,
    pub alto: u16,
    pub obstaculo: Obstaculo,
}

impl Vacia {
    /// La fila del medio, donde quedan la entrada y el lugar de honor.
    pub(crate) fn medio(self) -> u16 {
        self.alto / 2
    }

    /// La columna que separa la mitad del grupo de la de los rivales: el
    /// muro de los pasos, o el borde de la mitad alta.
    pub(crate) fn umbral(self) -> u16 {
        match self.obstaculo {
            Obstaculo::Pasos => self.ancho * 3 / 10,
            Obstaculo::Ninguno
            | Obstaculo::Escalera
            | Obstaculo::Pared
            | Obstaculo::Hueco
            | Obstaculo::Agua => {
                self.ancho / 2
            }
        }
    }

    /// La altura a la que se para una ficha en la columna `x`.
    pub(crate) fn pie(self, x: u16) -> u16 {
        if self.obstaculo == Obstaculo::Agua {
            2
        } else if self.obstaculo == Obstaculo::Escalera && x >= self.umbral() {
            LOSA_ALTA + 1
        } else if self.obstaculo == Obstaculo::Hueco && x != self.umbral() {
            // Sobre la losa alta (pies en z 4); el foso se pisa abajo (z 1).
            LOSA_ALTA
        } else {
            1
        }
    }

    pub(crate) fn construir(self) -> Result<Plano, ErrorEncuentro> {
        let Vacia { ancho, alto, .. } = self;
        let mut p = Plano::nuevo(ancho, alto, ALTURA)?;
        let (x1, y1) = (ancho - 1, alto - 1);
        p.rellenar(Zona::nueva(0, 0, x1, y1), Celda::Suelo);
        if self.obstaculo == Obstaculo::Agua {
            // La orilla está a la altura de la superficie: su losa queda en
            // z=1 y la ficha se para en z=2. El fondo queda dos niveles debajo
            // y la columna profunda ocupa z=1..2.
            p.rellenar_sobre(Zona::nueva(0, 0, x1, y1), Celda::Suelo, 1);
        }
        let medio = self.medio();
        let entrada = Posicion {
            x: 0,
            y: medio,
            z: self.pie(0),
        };
        let honor = Posicion {
            x: x1,
            y: medio,
            z: self.pie(x1),
        };
        let umbral = self.umbral();
        let (oeste, este) = match self.obstaculo {
            Obstaculo::Ninguno => {
                // Dos mitades, como en el descampado.
                let oeste = p.espacio("entrada", Zona::nueva(0, 0, umbral, y1));
                let este = p.espacio("objetivo", Zona::nueva(umbral + 1, 0, x1, y1));
                p.conexion(
                    oeste,
                    este,
                    vec![Posicion {
                        x: umbral,
                        ..entrada
                    }],
                );
                (oeste, este)
            }
            Obstaculo::Pasos => {
                let oeste = p.espacio("entrada", Zona::nueva(0, 0, umbral, y1));
                let este = p.espacio("objetivo", Zona::nueva(umbral + 1, 0, x1, y1));
                // Tres pasos: dos de dos casillas y uno de una.
                let pasos = [
                    Zona::nueva(umbral, alto / 5, umbral, alto / 5 + 1),
                    Zona::nueva(umbral, medio, umbral, medio + 1),
                    Zona::casilla(umbral, alto * 4 / 5),
                ];
                p.muro_con_aberturas(
                    Zona::nueva(umbral, 0, umbral, y1),
                    ALTURA - 1,
                    &pasos,
                    (oeste, este),
                );
                (oeste, este)
            }
            Obstaculo::Pared => {
                // Muro continuo de tres niveles de lado a lado. No hay conexión:
                // la única forma de cruzar es trepar pegado a la pared y bajar
                // del otro lado desde su parte superior.
                for y in 0..alto {
                    for z in 1..=3 {
                        p.poner(
                            Posicion {
                                x: umbral,
                                y,
                                z,
                            },
                            Celda::Muro,
                        );
                    }
                }
                // Un solo espacio: la visibilidad del otro lado de la pared al
                // trepar queda para el contrato 17 §6.4; acá el objetivo es la
                // geometría y la ruta.
                let oeste = p.espacio("entrada", Zona::nueva(0, 0, x1, y1));
                (oeste, oeste)
            }
            Obstaculo::Hueco => {
                // Losas a z = LOSA_ALTA - 1 a ambos lados; la columna del
                // umbral queda abierta hasta el piso del foso (z = 0).
                for x in 0..ancho {
                    if x != umbral {
                        for y in 0..alto {
                            p.poner(
                                Posicion {
                                    x,
                                    y,
                                    z: LOSA_ALTA - 1,
                                },
                                Celda::Suelo,
                            );
                        }
                    }
                }
                let oeste = p.espacio("entrada", Zona::nueva(0, 0, x1, y1));
                // Escalera al oeste de la losa: el grupo sube caminando hasta
                // el borde del hueco; el salto es solo para cruzar el foso.
                let recorrido: Vec<Posicion> = (0..=3)
                    .map(|k| Posicion {
                        x: umbral - 4 + k,
                        y: medio,
                        z: 1 + k,
                    })
                    .collect();
                p.escalera(recorrido, (oeste, oeste));
                (oeste, oeste)
            }
            Obstaculo::Escalera => {
                p.rellenar_sobre(Zona::nueva(umbral, 0, x1, y1), Celda::Suelo, LOSA_ALTA);
                let oeste = p.espacio("entrada", Zona::nueva(0, 0, umbral - 1, y1));
                let este = p.espacio("objetivo", Zona::nueva(umbral, 0, x1, y1));
                // Dos carriles, del pie en el suelo a la punta arriba (el
                // cambio de altura va solo por el recorrido); cada escalón
                // sube uno, y debajo es macizo para que nadie pase por abajo.
                for y in [medio - 1, medio] {
                    let recorrido: Vec<Posicion> = (0..=LOSA_ALTA)
                        .map(|k| Posicion {
                            x: umbral - LOSA_ALTA + k,
                            y,
                            z: 1 + k,
                        })
                        .collect();
                    for q in &recorrido {
                        for z in 1..q.z - 1 {
                            p.poner(Posicion { z, ..*q }, Celda::Muro);
                        }
                    }
                    p.escalera(recorrido, (oeste, este));
                }
                (oeste, este)
            }
            Obstaculo::Agua => {
                // Dos bandas someras hacen visible la entrada desde tierra y
                // dejan claro que la franja central es agua profunda. La
                // superficie profunda queda un nivel sobre la orilla: no se
                // baja por una escalera, se entra nadando en una transición.
                for x in [umbral - 2, umbral + 2] {
                    // Agua somera: el fondo queda en la losa de la costa y se
                    // puede vadear en z=2.
                    p.inundar(Zona::nueva(x, 0, x, y1), 1, 1, Agua::Estancada);
                }
                for x in umbral - 1..=umbral + 1 {
                    p.inundar(Zona::nueva(x, 0, x, y1), 0, 2, Agua::Estancada);
                }
                // El agua también pertenece al espacio táctico. La prueba es
                // un tablero abierto, así que un único espacio permite que la
                // pizarra recuerde la costa y el otro lado desde la entrada.
                let espacio = p.espacio("agua", Zona::nueva(0, 0, x1, y1));
                let oeste = espacio;
                let este = espacio;
                (oeste, este)
            }
        };
        let salida = p.conexion(oeste, oeste, vec![entrada]);
        if let Some(c) = p.contexto.conexiones.iter_mut().find(|c| c.id == salida) {
            c.salida = true;
        }
        p.entrada = entrada;
        p.punto(Punto::Honor, honor);
        p.referencias = vec![("entrada".into(), entrada), ("objetivo".into(), honor)];
        p.espacio_entrada = oeste;
        p.espacio_blanco = este;
        Ok(p)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_obstaculo_agua_deja_superficie_visible() {
        let v = Vacia {
            ancho: 20,
            alto: 10,
            obstaculo: Obstaculo::Agua,
        };
        let p = v.construir().unwrap();
        let x = v.umbral();
        assert_eq!(p.celda(Posicion { x, y: v.medio(), z: 1 }), Some(Celda::Agua(Agua::Estancada)));
        assert_eq!(p.celda(Posicion { x, y: v.medio(), z: 2 }), Some(Celda::Agua(Agua::Estancada)));
        assert_eq!(p.celda(Posicion { x, y: v.medio(), z: 3 }), Some(Celda::Aire));
        assert_eq!(p.celda(Posicion { x: 19, y: v.medio(), z: 1 }), Some(Celda::Suelo));
        assert_eq!(p.celda(Posicion { x: 19, y: v.medio(), z: 2 }), Some(Celda::Aire));
    }

    #[test]
    fn la_pared_es_continua_y_sin_conexion_caminable() {
        let v = Vacia {
            ancho: 20,
            alto: 10,
            obstaculo: Obstaculo::Pared,
        };
        let p = v.construir().unwrap();
        let x = v.umbral();
        for y in 0..v.alto {
            for z in 1..=3 {
                assert_eq!(
                    p.celda(Posicion { x, y, z }),
                    Some(Celda::Muro),
                    "pared en ({x},{y},{z})"
                );
            }
            assert_eq!(p.celda(Posicion { x, y, z: 4 }), Some(Celda::Aire));
        }
        // Ninguna conexión cruza de un espacio al otro: solo la salida.
        assert!(
            p.contexto
                .conexiones
                .iter()
                .all(|c| c.salida || c.desde == c.hasta)
        );
    }

    #[test]
    fn el_hueco_tiene_losas_y_foso() {
        let v = Vacia {
            ancho: 20,
            alto: 10,
            obstaculo: Obstaculo::Hueco,
        };
        let p = v.construir().unwrap();
        let x = v.umbral();
        // Losas a ambos lados en z = LOSA_ALTA - 1, hueco en el umbral.
        assert_eq!(p.celda(Posicion { x: x - 1, y: 5, z: 3 }), Some(Celda::Suelo));
        assert_eq!(p.celda(Posicion { x: x + 1, y: 5, z: 3 }), Some(Celda::Suelo));
        assert_eq!(p.celda(Posicion { x, y: 5, z: 3 }), Some(Celda::Aire));
        // Piso del foso abajo.
        assert_eq!(p.celda(Posicion { x, y: 5, z: 0 }), Some(Celda::Suelo));
        assert_eq!(v.pie(x - 1), 4);
        assert_eq!(v.pie(x), 1);
    }
}
