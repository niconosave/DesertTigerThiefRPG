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
    /// El palacio de las tres travesías (diseño 2026-12-26): un salón-isla
    /// rodeado de foso profundo, con muros de distinta altura y la plataforma
    /// del tesoro separada por un hueco. Reemplaza los tres obstáculos
    /// separados de trepar, saltar y nadar.
    TresTravesias,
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
            Obstaculo::Ninguno | Obstaculo::Escalera | Obstaculo::TresTravesias => {
                self.ancho / 2
            }
        }
    }

    /// La altura a la que se para una ficha en la columna `x`.
    pub(crate) fn pie(self, x: u16) -> u16 {
        if self.obstaculo == Obstaculo::TresTravesias {
            3
        } else if self.obstaculo == Obstaculo::Escalera && x >= self.umbral() {
            LOSA_ALTA + 1
        } else {
            1
        }
    }

    pub(crate) fn construir(self) -> Result<Plano, ErrorEncuentro> {
        let Vacia { ancho, alto, .. } = self;
        let mut p = Plano::nuevo(ancho, alto, ALTURA)?;
        let (x1, y1) = (ancho - 1, alto - 1);
        p.rellenar(Zona::nueva(0, 0, x1, y1), Celda::Suelo);
        if self.obstaculo == Obstaculo::TresTravesias {
            // Toda la tierra firme a la cota de la superficie del foso: losa
            // en z=2 y las fichas se paran en z=3.
            p.rellenar_sobre(Zona::nueva(0, 0, x1, y1), Celda::Suelo, 2);
        }
        let medio = self.medio();
        let entrada = if self.obstaculo == Obstaculo::TresTravesias {
            // Esquina suroeste de la orilla exterior.
            Posicion { x: 2, y: 25, z: 3 }
        } else {
            Posicion {
                x: 0,
                y: medio,
                z: self.pie(0),
            }
        };
        let honor = if self.obstaculo == Obstaculo::TresTravesias {
            // Dentro del salón, junto a la plataforma.
            Posicion { x: 35, y: 19, z: 3 }
        } else {
            Posicion {
                x: x1,
                y: medio,
                z: self.pie(x1),
            }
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
            Obstaculo::TresTravesias => {
                // Foso profundo (3 niveles) alrededor de la isla. El anillo
                // sur/oeste/este tiene 6 casillas: más que el salto máximo
                // (5), así que no se puede saltar por encima.
                p.inundar(
                    Zona::nueva(10, 4, 42, 26),
                    0,
                    3,
                    Agua::Estancada,
                );
                // La isla y la calzada norte no son agua: piso firme otra vez.
                p.rellenar_sobre(Zona::nueva(18, 8, 36, 20), Celda::Suelo, 2);
                p.rellenar_sobre(Zona::nueva(18, 4, 28, 7), Celda::Suelo, 2);
                // Plataforma del tesoro (piso un nivel arriba) y su hueco.
                for y in 11..=14 {
                    for x in 29..=33 {
                        p.poner(Posicion { x, y, z: 3 }, Celda::Suelo);
                    }
                    p.poner(Posicion { x: 28, y, z: 0 }, Celda::Suelo);
                    for z in 1..=3 {
                        p.poner(Posicion { x: 28, y, z }, Celda::Aire);
                    }
                }
                // Murallas sin abertura caminable, de alturas distintas:
                // sur 2 niveles, norte 3, oeste y este 4.
                for x in 18..=36 {
                    for z in 3..=4 {
                        p.poner(Posicion { x, y: 20, z }, Celda::Muro);
                    }
                    for z in 3..=5 {
                        p.poner(Posicion { x, y: 8, z }, Celda::Muro);
                    }
                }
                for y in 8..=20 {
                    for z in 3..=6 {
                        p.poner(Posicion { x: 18, y, z }, Celda::Muro);
                        p.poner(Posicion { x: 36, y, z }, Celda::Muro);
                    }
                }
                // Un solo espacio táctico: si el foso quedara fuera de todo
                // Espacio, la pizarra no lo recordaría y la IA no cruzaría.
                let espacio = p.espacio("palacio", Zona::nueva(0, 0, x1, y1));
                (espacio, espacio)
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
    fn el_palacio_tiene_foso_muros_y_plataforma() {
        let v = Vacia {
            ancho: 48,
            alto: 28,
            obstaculo: Obstaculo::TresTravesias,
        };
        let p = v.construir().unwrap();
        let agua = |x, y, z| p.celda(Posicion { x, y, z });
        // Foso profundo de 6 casillas en sur, oeste y este: no salta nadie.
        for y in 21..=26 {
            assert_eq!(agua(22, y, 3), Some(Celda::Agua(Agua::Estancada)), "foso sur y={y}");
            assert_eq!(agua(22, y, 1), Some(Celda::Agua(Agua::Estancada)), "fondo sur y={y}");
        }
        for x in 10..=17 {
            assert_eq!(agua(x, 14, 3), Some(Celda::Agua(Agua::Estancada)), "foso oeste x={x}");
        }
        for x in 37..=42 {
            assert_eq!(agua(x, 14, 3), Some(Celda::Agua(Agua::Estancada)), "foso este x={x}");
        }
        // Calzada norte: tierra firme entre la orilla norte y el muro norte.
        assert_eq!(agua(26, 5, 2), Some(Celda::Suelo));
        assert_eq!(agua(26, 5, 3), Some(Celda::Aire));
        // Murallas continuas de alturas distintas, sin abertura caminable.
        for x in 18..=36 {
            assert_eq!(agua(x, 20, 4), Some(Celda::Muro), "sur x={x}");
            assert_eq!(agua(x, 8, 5), Some(Celda::Muro), "norte x={x}");
        }
        for x in 19..=35 {
            assert_eq!(agua(x, 20, 5), Some(Celda::Aire), "corona sur x={x}");
            assert_eq!(agua(x, 8, 6), Some(Celda::Aire), "corona norte x={x}");
        }
        for y in 8..=20 {
            assert_eq!(agua(18, y, 6), Some(Celda::Muro), "oeste y={y}");
            assert_eq!(agua(36, y, 6), Some(Celda::Muro), "este y={y}");
        }
        // Plataforma del tesoro y su hueco.
        assert_eq!(agua(31, 12, 3), Some(Celda::Suelo));
        assert_eq!(agua(28, 12, 3), Some(Celda::Aire));
        assert_eq!(agua(28, 12, 0), Some(Celda::Suelo));
        assert_eq!(agua(27, 12, 2), Some(Celda::Suelo));
        // Piso del salón.
        assert_eq!(agua(25, 14, 2), Some(Celda::Suelo));
        assert_eq!(agua(25, 14, 3), Some(Celda::Aire));
    }
}
