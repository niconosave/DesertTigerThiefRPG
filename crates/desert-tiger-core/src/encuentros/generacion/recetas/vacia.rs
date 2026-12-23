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
            Obstaculo::Ninguno | Obstaculo::Escalera => self.ancho / 2,
        }
    }

    /// La altura a la que se para una ficha en la columna `x`.
    pub(crate) fn pie(self, x: u16) -> u16 {
        if self.obstaculo == Obstaculo::Escalera && x >= self.umbral() {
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
        let medio = self.medio();
        let entrada = Posicion {
            x: 0,
            y: medio,
            z: 1,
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
