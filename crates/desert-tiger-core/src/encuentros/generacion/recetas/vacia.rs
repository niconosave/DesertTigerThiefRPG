//! La receta vacía: un solo espacio de suelo, sin nada, del tamaño que pida
//! el combate de prueba (diseño de los combates de prueba, 3.3). No se usa en
//! la partida. La entrada del grupo queda en el borde oeste.
use super::super::super::*;
use super::super::plano::{Plano, Punto, Zona};

const ALTURA: u16 = 8;

/// El tamaño del espacio vacío.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Vacia {
    pub ancho: u16,
    pub alto: u16,
}

impl Vacia {
    /// La fila del medio, donde quedan la entrada y el lugar de honor.
    pub(crate) fn medio(self) -> u16 {
        self.alto / 2
    }

    pub(crate) fn construir(self) -> Result<Plano, ErrorEncuentro> {
        let Vacia { ancho, alto } = self;
        let mut p = Plano::nuevo(ancho, alto, ALTURA)?;
        let (x1, y1) = (ancho - 1, alto - 1);
        p.rellenar(Zona::nueva(0, 0, x1, y1), Celda::Suelo);
        let entrada = Posicion {
            x: 0,
            y: self.medio(),
            z: 1,
        };
        let honor = Posicion { x: x1, ..entrada };
        // Dos mitades, la del grupo y la de los rivales, como en el
        // descampado.
        let umbral = ancho / 2;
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
