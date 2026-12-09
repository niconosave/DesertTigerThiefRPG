//! El plano: todo lo que el escenario sabe antes de tener participantes, y
//! las herramientas de dibujo con que lo escribe una receta (contrato 15,
//! sección 4.4).
use super::super::*;

/// Rectángulo de la planta, con los extremos incluidos.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Zona {
    pub x0: u16,
    pub y0: u16,
    pub x1: u16,
    pub y1: u16,
}
impl Zona {
    pub(crate) fn nueva(x0: u16, y0: u16, x1: u16, y1: u16) -> Self {
        Self { x0, y0, x1, y1 }
    }
    pub(crate) fn casilla(x: u16, y: u16) -> Self {
        Self::nueva(x, y, x, y)
    }
    pub(crate) fn contiene(self, x: u16, y: u16) -> bool {
        (self.x0..=self.x1).contains(&x) && (self.y0..=self.y1).contains(&y)
    }
}

/// Lugares con significado que deja la receta.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub(crate) enum Punto {
    Honor,
}

/// Alto de la columna que escribe `rellenar`: suelo en z 0 y muro de z 0 a 2.
const ALTO_COLUMNA: u16 = 3;

#[derive(Clone, Debug)]
pub(crate) struct Plano {
    pub ancho: u16,
    pub alto: u16,
    pub altura: u16,
    pub celdas: Vec<Celda>,
    pub elementos: Vec<ElementoLocal>,
    /// Espacios y conexiones; los pasos los completa el análisis.
    pub contexto: ContextoLocal,
    pub puntos: BTreeMap<Punto, Posicion>,
    /// Salida del grupo, en un borde.
    pub entrada: Posicion,
    /// Espacio donde está la entrada: lo único que el grupo conoce al llegar.
    pub espacio_entrada: IdEspacio,
    /// Espacio donde están el jefe y el blanco.
    pub espacio_blanco: IdEspacio,
    /// Transitorio: los nombres que hoy se exponen a Lua. Se van con las
    /// recetas actuales.
    pub referencias: Vec<(String, Posicion)>,
}

impl Plano {
    /// Plano vacío: todo aire.
    pub(crate) fn nuevo(ancho: u16, alto: u16, altura: u16) -> Result<Self, ErrorEncuentro> {
        if !(1..=MAX_ANCHO).contains(&ancho)
            || !(1..=MAX_PROFUNDIDAD).contains(&alto)
            || !(ALTO_COLUMNA..=MAX_ALTURA).contains(&altura)
        {
            return Err("plano fuera de los límites".into());
        }
        Ok(Self {
            ancho,
            alto,
            altura,
            celdas: vec![Celda::Aire; usize::from(ancho) * usize::from(alto) * usize::from(altura)],
            elementos: vec![],
            contexto: ContextoLocal::default(),
            puntos: BTreeMap::new(),
            entrada: Posicion { x: 0, y: 0, z: 1 },
            espacio_entrada: IdEspacio(0),
            espacio_blanco: IdEspacio(0),
            referencias: vec![],
        })
    }

    fn indice(&self, p: Posicion) -> Option<usize> {
        (p.x < self.ancho && p.y < self.alto && p.z < self.altura).then(|| {
            (usize::from(p.z) * usize::from(self.alto) + usize::from(p.y)) * usize::from(self.ancho)
                + usize::from(p.x)
        })
    }

    #[cfg(test)]
    pub(crate) fn celda(&self, p: Posicion) -> Option<Celda> {
        self.indice(p).map(|i| self.celdas[i])
    }

    /// Escribe una sola celda; fuera del plano no hace nada.
    pub(crate) fn poner(&mut self, p: Posicion, celda: Celda) {
        if let Some(i) = self.indice(p) {
            self.celdas[i] = celda;
        }
    }

    /// Escribe la columna de cada casilla de la zona: `Suelo` en z 0;
    /// `Muro` (o un sólido) de z 0 a 2; `Vacio` o `Aire` la deja vacía.
    pub(crate) fn rellenar(&mut self, zona: Zona, celda: Celda) {
        for y in zona.y0..=zona.y1.min(self.alto.saturating_sub(1)) {
            for x in zona.x0..=zona.x1.min(self.ancho.saturating_sub(1)) {
                for z in 0..ALTO_COLUMNA {
                    let valor = match celda {
                        Celda::Suelo if z == 0 => Celda::Suelo,
                        Celda::Muro | Celda::Solido(_) => Celda::Muro,
                        _ => Celda::Aire,
                    };
                    self.poner(Posicion { x, y, z }, valor);
                }
            }
        }
    }

    /// Registra un espacio que ocupa la zona en toda la altura.
    pub(crate) fn espacio(&mut self, nombre: &str, zona: Zona) -> IdEspacio {
        let id = IdEspacio(self.contexto.espacios.len() as u16);
        self.contexto.espacios.push(EspacioLocal {
            id,
            nombre: nombre.into(),
            min: Posicion {
                x: zona.x0,
                y: zona.y0,
                z: 0,
            },
            max: Posicion {
                x: zona.x1,
                y: zona.y1,
                z: self.altura - 1,
            },
        });
        id
    }

    /// Registra una conexión con el número siguiente.
    pub(crate) fn conexion(
        &mut self,
        desde: IdEspacio,
        hasta: IdEspacio,
        recorrido: Vec<Posicion>,
    ) -> IdConexion {
        let id = IdConexion(self.contexto.conexiones.len() as u16);
        self.contexto.conexiones.push(ConexionLocal {
            id,
            desde,
            hasta,
            recorrido,
            control: None,
            salida: false,
        });
        id
    }

    /// Suelo elevado en `z` sobre la zona, sostenido por pilares de muro
    /// desde el suelo hasta debajo de la plataforma.
    pub(crate) fn plataforma(&mut self, zona: Zona, z: u16, apoyos: &[(u16, u16)]) {
        for y in zona.y0..=zona.y1 {
            for x in zona.x0..=zona.x1 {
                self.poner(Posicion { x, y, z }, Celda::Suelo);
            }
        }
        for &(x, y) in apoyos {
            for altura in 1..z {
                self.poner(Posicion { x, y, z: altura }, Celda::Muro);
            }
        }
    }

    /// Escalones: cada posición del recorrido es donde se para una ficha, y
    /// su apoyo es el suelo justo debajo. Registra la conexión entre los dos
    /// espacios que separa.
    pub(crate) fn escalera(
        &mut self,
        recorrido: Vec<Posicion>,
        separa: (IdEspacio, IdEspacio),
    ) -> IdConexion {
        for p in &recorrido {
            if let Some(z) = p.z.checked_sub(1) {
                self.poner(Posicion { z, ..*p }, Celda::Suelo);
            }
        }
        self.conexion(separa.0, separa.1, recorrido)
    }

    /// Pone `celda` en `porcentaje` de cada cien casillas de la zona,
    /// recorridas por filas, salteando las de `respetar`.
    pub(crate) fn dispersar(
        &mut self,
        celda: Celda,
        zona: Zona,
        porcentaje: usize,
        respetar: &[Zona],
        azar: &mut dyn FuenteAzar,
    ) -> Result<(), ErrorEncuentro> {
        for y in zona.y0..=zona.y1 {
            for x in zona.x0..=zona.x1 {
                if respetar.iter().any(|r| r.contiene(x, y)) {
                    continue;
                }
                if sortear(azar, 100)? < porcentaje {
                    self.rellenar(Zona::casilla(x, y), celda);
                }
            }
        }
        Ok(())
    }

    pub(crate) fn punto(&mut self, punto: Punto, posicion: Posicion) {
        self.puntos.insert(punto, posicion);
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn rellenar_escribe_columnas() {
        let mut p = Plano::nuevo(4, 3, 5).unwrap();
        p.rellenar(Zona::nueva(0, 0, 3, 2), Celda::Suelo);
        p.rellenar(Zona::casilla(1, 1), Celda::Muro);
        p.rellenar(Zona::casilla(2, 1), Celda::Vacio);
        let en = |p: &Plano, x, y, z| p.celda(Posicion { x, y, z }).unwrap();
        assert_eq!(en(&p, 0, 0, 0), Celda::Suelo);
        assert_eq!(en(&p, 0, 0, 1), Celda::Aire);
        assert!((0..3).all(|z| en(&p, 1, 1, z) == Celda::Muro));
        assert_eq!(en(&p, 1, 1, 3), Celda::Aire);
        assert!((0..5).all(|z| en(&p, 2, 1, z) == Celda::Aire));
        // Volver a rellenar con suelo limpia el muro de toda la columna.
        p.rellenar(Zona::casilla(1, 1), Celda::Suelo);
        assert_eq!(en(&p, 1, 1, 0), Celda::Suelo);
        assert!((1..3).all(|z| en(&p, 1, 1, z) == Celda::Aire));
    }

    #[test]
    fn dispersar_respeta_zonas_y_porcentaje() {
        struct Siempre(usize);
        impl FuenteAzar for Siempre {
            fn elegir_indice(
                &mut self,
                _: std::num::NonZeroUsize,
            ) -> Result<usize, crate::azar::ErrorFuenteAzar> {
                Ok(self.0)
            }
        }
        let mut p = Plano::nuevo(6, 4, 4).unwrap();
        p.rellenar(Zona::nueva(0, 0, 5, 3), Celda::Suelo);
        let libre = Zona::nueva(0, 1, 5, 1);
        p.dispersar(
            Celda::Muro,
            Zona::nueva(0, 0, 5, 3),
            10,
            &[libre],
            &mut Siempre(5),
        )
        .unwrap();
        let muro = |p: &Plano, x, y| p.celda(Posicion { x, y, z: 0 }) == Some(Celda::Muro);
        assert!(muro(&p, 0, 0) && muro(&p, 5, 3));
        assert!((0..6).all(|x| !muro(&p, x, 1)));
        // Con un sorteo por encima del porcentaje no pone nada.
        let mut q = Plano::nuevo(6, 4, 4).unwrap();
        q.rellenar(Zona::nueva(0, 0, 5, 3), Celda::Suelo);
        q.dispersar(
            Celda::Muro,
            Zona::nueva(0, 0, 5, 3),
            10,
            &[],
            &mut Siempre(10),
        )
        .unwrap();
        assert!(!muro(&q, 0, 0));
    }

    #[test]
    fn espacios_y_conexiones_se_numeran_en_orden() {
        let mut p = Plano::nuevo(10, 5, 4).unwrap();
        let a = p.espacio("a", Zona::nueva(0, 0, 4, 4));
        let b = p.espacio("b", Zona::nueva(5, 0, 9, 4));
        assert_eq!((a, b), (IdEspacio(0), IdEspacio(1)));
        assert_eq!(p.contexto.espacios[1].max, Posicion { x: 9, y: 4, z: 3 });
        let c = p.conexion(a, b, vec![Posicion { x: 5, y: 2, z: 1 }]);
        assert_eq!(c, IdConexion(0));
        assert_eq!(p.contexto.conexiones[0].desde, a);
    }

    #[test]
    fn plataforma_con_escalera_es_geometria_valida() {
        let mut p = Plano::nuevo(12, 7, 8).unwrap();
        p.rellenar(Zona::nueva(0, 0, 11, 6), Celda::Suelo);
        let abajo = p.espacio("abajo", Zona::nueva(0, 0, 5, 6));
        let arriba = p.espacio("arriba", Zona::nueva(6, 0, 11, 6));
        p.plataforma(
            Zona::nueva(6, 1, 10, 5),
            3,
            &[(6, 1), (10, 1), (6, 5), (10, 5)],
        );
        let escalera = p.escalera(
            vec![
                Posicion { x: 3, y: 3, z: 1 },
                Posicion { x: 4, y: 3, z: 2 },
                Posicion { x: 5, y: 3, z: 3 },
                Posicion { x: 6, y: 3, z: 4 },
            ],
            (abajo, arriba),
        );
        assert_eq!(p.celda(Posicion { x: 5, y: 3, z: 2 }), Some(Celda::Suelo));
        assert_eq!(p.celda(Posicion { x: 6, y: 1, z: 2 }), Some(Celda::Muro));
        assert_eq!(p.contexto.conexiones[0].id, escalera);
        let encuentro = Encuentro::desde_plano_de_prueba(p);
        assert_eq!(encuentro.validar_geometria(), Ok(()));
    }
}
