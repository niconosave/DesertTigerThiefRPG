//! Combates de prueba (PLAN-2026-094; diseño de los combates de prueba, 3):
//! unos pocos combates armados de antemano para mirar cómo pelea la IA. Cada
//! uno dice su lugar, cuántos hay de cada lado, si empiezan en alerta y dónde
//! empiezan. Se arman con un mundo falso de iguales, sin el contenido, y no
//! salen en la partida.
use super::recetas::vacia::{Obstaculo, Vacia};
use super::*;
use crate::{
    ActorInicial, Caracteristica, DatosInicialesMundo, ExtremoRelacion, Fecha, IdLugar, IdMapa,
    IdObjeto, LugarInicial, Mes, ObjetoInicial, RelacionInicial, TipoRelacion, UbicacionActor,
};

/// Cómo empieza el combate.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Inicio {
    /// Los dos bandos saben del otro: nadie se infiltra.
    Alerta,
    /// Los rivales vigilan y el grupo entra en silencio.
    Silencio,
}

/// Dónde se pelea.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Lugar {
    Vacio(Vacia),
    /// Un escenario del menú de desarrollo, por su nombre, con los
    /// defensores que salen del mundo falso y su vigilancia.
    Forzado(&'static str),
}

/// Un combate de prueba.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CombateDePrueba {
    pub nombre: &'static str,
    lugar: Lugar,
    /// Cuántos hay en el grupo y entre los rivales; en un escenario de
    /// siempre (`rivales` 0), los rivales salen del mundo.
    pub grupo: u8,
    pub rivales: u8,
    pub inicio: Inicio,
    /// Los rivales empiezan repartidos por su mitad, sin formación; si no,
    /// cada bando empieza junto.
    rivales_dispersos: bool,
    /// Columnas entre el frente de un bando y el del otro.
    separacion: u16,
    /// Robar un tesoro en vez de matar al jefe: el tesoro queda adelante del
    /// grupo, con uno del grupo caído al lado (diseño, 3.4, combate 10).
    robo: bool,
    /// La clase de personaje de cada bando, por su clave; sin ella, la de
    /// quien no tiene otra (persona).
    clase_grupo: Option<&'static str>,
    clase_rivales: Option<&'static str>,
    /// Quiénes de cada bando llevan un arma a distancia, sobre el equipo de
    /// su clase: las pruebas no tocan las clases del contenido (contrato
    /// 23, §12).
    tiran_grupo: Option<Tiradores>,
    tiran_rivales: Option<Tiradores>,
}

/// Los primeros `cuantos` que pelean de un bando, con `arma`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Tiradores {
    cuantos: u8,
    arma: ArmaDistancia,
}

const CHICO: Vacia = Vacia {
    ancho: 40,
    alto: 24,
    obstaculo: Obstaculo::Ninguno,
};
const GRANDE: Vacia = Vacia {
    ancho: 48,
    alto: 32,
    obstaculo: Obstaculo::Ninguno,
};
const PASOS: Vacia = Vacia {
    obstaculo: Obstaculo::Pasos,
    ..GRANDE
};
const ESCALERA: Vacia = Vacia {
    obstaculo: Obstaculo::Escalera,
    ..CHICO
};
const TRES_TRAVESIAS: Vacia = Vacia {
    ancho: 48,
    alto: 28,
    obstaculo: Obstaculo::TresTravesias,
};
/// Cerca: a unos pocos pulsos, sin tiempo de sobra para acomodarse.
const CERCA: u16 = 16;
/// Lejos: los rivales en el otro extremo; hay tiempo para acomodarse.
const LEJOS: u16 = 38;
/// En la escalera: cada bando a unas ocho casillas de su punta.
const POR_LA_ESCALERA: u16 = 26;

const fn combate(
    nombre: &'static str,
    vacia: Vacia,
    grupo: u8,
    rivales: u8,
    inicio: Inicio,
    rivales_dispersos: bool,
) -> CombateDePrueba {
    CombateDePrueba {
        nombre,
        lugar: Lugar::Vacio(vacia),
        grupo,
        rivales,
        inicio,
        rivales_dispersos,
        separacion: CERCA,
        robo: false,
        clase_grupo: None,
        clase_rivales: None,
        tiran_grupo: None,
        tiran_rivales: None,
    }
}

/// La serie, en el orden del diseño (3.4).
const COMBATES: &[CombateDePrueba] = &[
    combate(
        "Vacío, 3 contra 3, en alerta",
        CHICO,
        3,
        3,
        Inicio::Alerta,
        false,
    ),
    combate(
        "Vacío, 3 contra 3, sin alerta",
        CHICO,
        3,
        3,
        Inicio::Silencio,
        false,
    ),
    combate(
        "Vacío, 8 contra 8, en alerta",
        GRANDE,
        8,
        8,
        Inicio::Alerta,
        false,
    ),
    combate(
        "Vacío, 8 contra 8, sin alerta",
        GRANDE,
        8,
        8,
        Inicio::Silencio,
        false,
    ),
    combate(
        "Vacío, 3 contra 3, rivales dispersos, en alerta",
        CHICO,
        3,
        3,
        Inicio::Alerta,
        true,
    ),
    combate(
        "Vacío, 3 contra 5, en alerta",
        CHICO,
        3,
        5,
        Inicio::Alerta,
        false,
    ),
    CombateDePrueba {
        separacion: LEJOS,
        ..combate(
            "Pasos angostos, 3 contra 7, en alerta, lejos",
            PASOS,
            3,
            7,
            Inicio::Alerta,
            false,
        )
    },
    CombateDePrueba {
        separacion: POR_LA_ESCALERA,
        ..combate(
            "Escalera, 4 contra 4, en alerta",
            ESCALERA,
            4,
            4,
            Inicio::Alerta,
            false,
        )
    },
    CombateDePrueba {
        nombre: "Palacio, 4 contra los suyos, sin alerta",
        lugar: Lugar::Forzado("Palacio, barrio viejo, sin agua"),
        grupo: 4,
        rivales: 0,
        inicio: Inicio::Silencio,
        rivales_dispersos: false,
        separacion: 0,
        robo: false,
        clase_grupo: None,
        clase_rivales: None,
        tiran_grupo: None,
        tiran_rivales: None,
    },
    CombateDePrueba {
        separacion: LEJOS,
        robo: true,
        ..combate(
            "Evacuación: robo en el vacío, 4 contra 4, en alerta, lejos",
            GRANDE,
            4,
            4,
            Inicio::Alerta,
            false,
        )
    },
    CombateDePrueba {
        clase_grupo: Some("caballero"),
        clase_rivales: Some("persona"),
        ..combate(
            "Clases: caballeros contra personas, 4 contra 4, en alerta",
            CHICO,
            4,
            4,
            Inicio::Alerta,
            false,
        )
    },
    CombateDePrueba {
        clase_grupo: Some("guerreroLigero"),
        clase_rivales: Some("guerreroPesado"),
        ..combate(
            "Clases: guerreros ligeros contra pesados, 4 contra 4, en alerta",
            CHICO,
            4,
            4,
            Inicio::Alerta,
            false,
        )
    },
    CombateDePrueba {
        clase_grupo: Some("guardiaDeCiudad"),
        clase_rivales: Some("ladron"),
        ..combate(
            "Clases: guardias de ciudad contra ladrones, 4 contra 4, en alerta",
            CHICO,
            4,
            4,
            Inicio::Alerta,
            false,
        )
    },
    CombateDePrueba {
        tiran_grupo: Some(Tiradores {
            cuantos: 2,
            arma: ArmaDistancia::ArcoCorto,
        }),
        tiran_rivales: Some(Tiradores {
            cuantos: 2,
            arma: ArmaDistancia::ArcoCorto,
        }),
        ..combate(
            "Tiros: arcos cortos en el vacío, 4 contra 4, en alerta, a tiro",
            GRANDE,
            4,
            4,
            Inicio::Alerta,
            false,
        )
    },
    // Los de la etapa 3 (contrato 23, §10.8): bandos iguales salvo las
    // armas a distancia.
    CombateDePrueba {
        separacion: LEJOS,
        tiran_grupo: Some(Tiradores {
            cuantos: 2,
            arma: ArmaDistancia::ArcoCorto,
        }),
        tiran_rivales: Some(Tiradores {
            cuantos: 2,
            arma: ArmaDistancia::ArcoCorto,
        }),
        ..combate(
            "Tiros: arcos cortos en el vacío, 4 contra 4, en alerta, lejos",
            GRANDE,
            4,
            4,
            Inicio::Alerta,
            false,
        )
    },
    CombateDePrueba {
        separacion: LEJOS,
        tiran_grupo: Some(Tiradores {
            cuantos: 2,
            arma: ArmaDistancia::ArcoCorto,
        }),
        ..combate(
            "Tiros: línea con dos arqueros contra una línea, 4 contra 4, en alerta, lejos",
            GRANDE,
            4,
            4,
            Inicio::Alerta,
            false,
        )
    },
    CombateDePrueba {
        separacion: LEJOS,
        tiran_rivales: Some(Tiradores {
            cuantos: 4,
            arma: ArmaDistancia::ArcoCorto,
        }),
        ..combate(
            "Tiros: una línea contra cuatro arqueros, 4 contra 4, en alerta, lejos",
            GRANDE,
            4,
            4,
            Inicio::Alerta,
            false,
        )
    },
    CombateDePrueba {
        clase_grupo: Some("hostigador"),
        clase_rivales: Some("guardiaDeCiudad"),
        tiran_grupo: Some(Tiradores {
            cuantos: 4,
            arma: ArmaDistancia::Jabalinas,
        }),
        ..combate(
            "Tiros: hostigadores con jabalinas contra guardias, 4 contra 4, en alerta",
            GRANDE,
            4,
            4,
            Inicio::Alerta,
            false,
        )
    },
];

/// Los combates de prueba, en orden.
pub fn combates_de_prueba() -> &'static [CombateDePrueba] {
    COMBATES
}

/// Combates de prueba jugables a mano por filtro, fuera de la serie automática:
/// no los juega `la_serie_llega_a_los_resultados`.
const COMBATES_EXTRA: &[CombateDePrueba] = &[CombateDePrueba {
    separacion: 0,
    robo: true,
    ..combate(
        "Tres travesías, robo, 3 contra 1, en alerta",
        TRES_TRAVESIAS,
        3,
        1,
        Inicio::Alerta,
        false,
    )
}];

/// Los combates extra, seleccionables por filtro en la terminal.
pub fn combates_extra_de_prueba() -> &'static [CombateDePrueba] {
    COMBATES_EXTRA
}

/// Lo que el tesoro de la evacuación está adelante del grupo: el viaje
/// de ida y vuelta le da tiempo a los rivales de llegar.
const ADENTRO: u16 = 16;

/// Distancia mínima entre dos rivales dispersos.
const SEPARACION_DISPERSOS: u16 = 5;

fn tesoro() -> IdObjeto {
    IdObjeto::desde_posicion(0).expect("id de objeto de prueba")
}

fn actor(i: usize) -> IdActor {
    IdActor::desde_posicion(i).expect("id de actor de prueba")
}

impl CombateDePrueba {
    /// El mundo falso: el grupo y el jefe rival son actores sin rasgos, todos
    /// iguales, en un único lugar. Los demás rivales son genéricos.
    pub fn mundo(&self) -> Result<Mundo, ErrorEncuentro> {
        let lugar = IdLugar::desde_posicion(0).map_err(|_| "lugar de prueba")?;
        let grupo = usize::from(self.grupo);
        let datos = DatosInicialesMundo {
            colectivos: vec![],
            mapa: IdMapa::desde_posicion(0).map_err(|_| "mapa de prueba")?,
            fecha: Fecha::nueva(2026, Mes::Enero, 1).map_err(|_| "fecha de prueba")?,
            lugares: vec![LugarInicial {
                id: lugar,
                caracteristicas: vec![],
            }],
            actores: (0..=grupo)
                .map(|i| ActorInicial {
                    id: actor(i),
                    ubicacion: UbicacionActor::EnLugar(lugar),
                    caracteristicas: vec![],
                })
                .collect(),
            actor_jugador: actor(0),
            companeros: (1..grupo).map(actor).collect(),
            variables_globales: vec![],
            relaciones: if self.robo {
                vec![RelacionInicial {
                    mercancia: None,
                    tipo: TipoRelacion::GuardadoEn,
                    origen: ExtremoRelacion::Objeto(tesoro()),
                    destino: ExtremoRelacion::Lugar(lugar),
                }]
            } else {
                vec![]
            },
        };
        let objetos = if self.robo {
            vec![ObjetoInicial {
                id: tesoro(),
                caracteristicas: vec![
                    Caracteristica::nueva("tesoro".into()).map_err(|_| "rasgo de prueba")?,
                ],
            }]
        } else {
            vec![]
        };
        Mundo::nuevo_con_elementos(datos, 0, objetos).map_err(|_| "mundo de prueba".into())
    }

    /// El jefe rival: el actor que sigue al grupo.
    pub fn jefe_rival(&self) -> IdActor {
        actor(usize::from(self.grupo))
    }

    /// Arma el encuentro sobre `mundo`, que tiene que ser el de
    /// [`CombateDePrueba::mundo`]. La misión es matar al jefe rival.
    pub fn encuentro(
        &self,
        mundo: &Mundo,
        clases: &Arc<ClasesPersonaje>,
        azar: &mut dyn FuenteAzar,
    ) -> Result<Encuentro, ErrorEncuentro> {
        let mut e = match self.lugar {
            Lugar::Vacio(vacia) => self.en_vacio(vacia, mundo, clases, azar)?,
            Lugar::Forzado(nombre) => self.forzado(nombre, mundo, clases, azar)?,
        };
        self.fijar_clases(&mut e)?;
        Ok(e)
    }

    /// Cada bando con su clase: los que pelean del grupo con la del grupo, y
    /// los rivales con la de los rivales. Los que no pelean no cambian.
    fn fijar_clases(&self, e: &mut Encuentro) -> Result<(), ErrorEncuentro> {
        let clases = Arc::clone(e.clases());
        let id = |clave: Option<&str>| match clave {
            None => Ok(clases.sin_clase()),
            Some(c) => clases
                .por_clave(c)
                .ok_or(ErrorEncuentro::from("clase de prueba inexistente")),
        };
        let (grupo, rivales) = (id(self.clase_grupo)?, id(self.clase_rivales)?);
        let (mut tiran_grupo, mut tiran_rivales) = (0, 0);
        for f in e.fichas.iter_mut().filter(|f| f.clase_personaje.is_some()) {
            let clase = if f.aliado { grupo } else { rivales };
            f.clase_personaje = Some(clase);
            f.equipo = clases.equipo(clase);
            let (tiradores, dados) = if f.aliado {
                (self.tiran_grupo, &mut tiran_grupo)
            } else {
                (self.tiran_rivales, &mut tiran_rivales)
            };
            if let Some(t) = tiradores.filter(|t| *dados < t.cuantos) {
                f.equipo.distancia = Some(t.arma);
                *dados += 1;
            }
        }
        Ok(())
    }

    fn en_vacio(
        &self,
        vacia: Vacia,
        mundo: &Mundo,
        clases: &Arc<ClasesPersonaje>,
        azar: &mut dyn FuenteAzar,
    ) -> Result<Encuentro, ErrorEncuentro> {
        let receta = Receta::Vacia(vacia);
        let grupo: Vec<IdActor> = (0..usize::from(self.grupo)).map(actor).collect();
        let jefe = self.jefe_rival();
        // Al robar, el jefe es un defensor más; al matar, va aparte.
        let defensores = self
            .robo
            .then_some(Identidad::Actor(jefe))
            .into_iter()
            .chain((1..self.rivales).map(|numero| Identidad::Generico {
                clase: ClaseGenerico::Guardia,
                numero,
            }))
            .collect();
        let pedido = Pedido {
            mundo,
            clases,
            grupo: &grupo,
            mision: if self.robo {
                Mision::Robar(tesoro())
            } else {
                Mision::Matar(jefe)
            },
            jefe: Some(jefe),
            defensores,
            escoltas: BTreeSet::new(),
            presentes: vec![],
            tipo: receta.tipo(),
            ambiente: BTreeSet::new(),
            receta,
            hora: mision::HORA_DE_LLEGADA,
            batalla: false,
        };
        let mut e = Encuentro::construir(&pedido, azar, None)?;
        self.ubicar(&mut e, vacia, azar)?;
        match self.inicio {
            Inicio::Alerta => e.abrir_combate(),
            Inicio::Silencio => {
                let hacia = Posicion {
                    x: 0,
                    y: vacia.medio(),
                    z: 1,
                };
                e.vigilar_hacia(hacia);
            }
        }
        e.recordar_terreno();
        e.registrar_direccion(false);
        Ok(e)
    }

    /// Un escenario de siempre sobre el mundo falso, sin tocar a nadie: los
    /// defensores y la vigilancia salen como en la partida.
    fn forzado(
        &self,
        nombre: &str,
        mundo: &Mundo,
        clases: &Arc<ClasesPersonaje>,
        azar: &mut dyn FuenteAzar,
    ) -> Result<Encuentro, ErrorEncuentro> {
        let escenario = super::escenarios_de_desarrollo()
            .iter()
            .find(|e| e.nombre == nombre)
            .ok_or("escenario de prueba desconocido")?;
        let situacion = SituacionMision {
            lugar: IdLugar::desde_posicion(0).map_err(|_| "lugar de prueba")?,
            grupo: (0..usize::from(self.grupo)).map(actor).collect(),
            mision: Mision::Matar(self.jefe_rival()),
            hora: mision::HORA_DE_LLEGADA,
        };
        let semilla = sortear(azar, usize::MAX)? as u64;
        let mut e =
            Encuentro::generar_forzado(mundo, clases, &situacion, semilla, Some(escenario), azar)?;
        if self.inicio == Inicio::Alerta {
            e.abrir_combate();
            e.registrar_direccion(false);
        }
        Ok(e)
    }

    /// Cada bando en su lado: el grupo junto al oeste, mirando al este; los
    /// rivales juntos enfrente, a `separacion` columnas, o dispersos por su
    /// mitad.
    fn ubicar(
        &self,
        e: &mut Encuentro,
        vacia: Vacia,
        azar: &mut dyn FuenteAzar,
    ) -> Result<(), ErrorEncuentro> {
        let medio = vacia.medio();
        let frente_grupo = 4;
        let grupo: Vec<usize> = (0..e.fichas.len())
            .filter(|&i| e.fichas[i].aliado)
            .collect();
        let rivales: Vec<usize> = (0..e.fichas.len())
            .filter(|&i| !e.fichas[i].aliado)
            .collect();
        if vacia.obstaculo == Obstaculo::TresTravesias {
            // El palacio-isla: el grupo en la esquina suroeste de la orilla,
            // el defensor dentro del salón y el tesoro en su plataforma.
            let en_grupo = [(2, 25, 3), (3, 25, 3), (2, 24, 3)];
            for (k, &i) in grupo.iter().enumerate() {
                let (x, y, z) = en_grupo[k % en_grupo.len()];
                e.fichas[i].posicion = Posicion { x, y, z };
            }
            // El defensor espera en la orilla este, ya herido de un golpe: si
            // el combate ocurriera dentro del palacio, un caído propio no
            // podría salir (quien carga no trepa ni salta) y el robo se
            // trabaría sin solución.
            let en_rivales = [(44, 27, 3), (45, 26, 3), (45, 25, 3)];
            for (k, &i) in rivales.iter().enumerate() {
                let (x, y, z) = en_rivales[k % en_rivales.len()];
                e.fichas[i].posicion = Posicion { x, y, z };
                e.fichas[i].golpes = 1;
            }
            if self.robo {
                if let Some(b) = &mut e.botin {
                    b.posicion = Posicion { x: 32, y: 12, z: 4 };
                }
                // El caído espera en la orilla, no junto al tesoro: quien lo
                // carga no puede saltar ni trepar, y dentro del palacio eso
                // lo dejaría atrapado en la plataforma sin salida.
            }
            return Ok(());
        }
        for (k, p) in bloque(grupo.len(), frente_grupo, medio, -1)
            .into_iter()
            .enumerate()
        {
            e.fichas[grupo[k]].posicion = Posicion {
                z: vacia.pie(p.x),
                ..p
            };
        }
        let frente_rival = frente_grupo + self.separacion;
        let casillas = if self.rivales_dispersos {
            dispersos(rivales.len(), vacia, azar)?
        } else {
            bloque(rivales.len(), frente_rival, medio, 1)
        };
        if self.robo {
            // El tesoro, `ADENTRO` casillas adelante del grupo; el caído, el
            // último del grupo, al lado.
            let en = Posicion {
                x: frente_grupo + ADENTRO,
                y: medio,
                z: vacia.pie(frente_grupo + ADENTRO),
            };
            if let Some(b) = &mut e.botin {
                b.posicion = en;
            }
            let caido = *grupo.last().ok_or("grupo vacío")?;
            e.fichas[caido].posicion = Posicion { x: en.x + 1, ..en };
            e.fichas[caido].golpes = 2;
        }
        for (k, p) in casillas.into_iter().enumerate() {
            e.fichas[rivales[k]].posicion = Posicion {
                z: vacia.pie(p.x),
                ..p
            };
        }
        Ok(())
    }
}

/// `n` casillas juntas: columnas de hasta cuatro filas centradas en `medio`,
/// la primera en `frente` y las demás hacia `atras` (-1 al oeste, 1 al este).
fn bloque(n: usize, frente: u16, medio: u16, atras: i32) -> Vec<Posicion> {
    let filas = if n <= 4 { n } else { n.div_ceil(2) };
    (0..n)
        .map(|k| {
            let (columna, fila) = (k / filas, k % filas);
            let x = i32::from(frente) + atras * columna as i32;
            let y = i32::from(medio) - (filas as i32) / 2 + fila as i32;
            Posicion {
                x: x as u16,
                y: y as u16,
                z: 1,
            }
        })
        .collect()
}

/// `n` casillas al azar en la mitad este, lejos unas de otras.
fn dispersos(
    n: usize,
    vacia: Vacia,
    azar: &mut dyn FuenteAzar,
) -> Result<Vec<Posicion>, ErrorEncuentro> {
    let desde = vacia.ancho / 2 + 2;
    let (ancho, alto) = (vacia.ancho - 1 - desde, vacia.alto - 2);
    let mut elegidas: Vec<Posicion> = vec![];
    for _ in 0..n * 200 {
        if elegidas.len() == n {
            break;
        }
        let p = Posicion {
            x: desde + sortear(azar, usize::from(ancho))? as u16,
            y: 1 + sortear(azar, usize::from(alto))? as u16,
            z: 1,
        };
        if elegidas
            .iter()
            .all(|q| distancia(*q, p) >= SEPARACION_DISPERSOS)
        {
            elegidas.push(p);
        }
    }
    if elegidas.len() < n {
        return Err("no hay lugar para los dispersos".into());
    }
    Ok(elegidas)
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::encuentros::mundo::terreno::Terreno;
    use std::num::NonZeroUsize;

    struct Lcg(u64);
    impl FuenteAzar for Lcg {
        fn elegir_indice(
            &mut self,
            n: NonZeroUsize,
        ) -> Result<usize, crate::azar::ErrorFuenteAzar> {
            self.0 = self
                .0
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            Ok(((self.0 >> 33) % n.get() as u64) as usize)
        }
    }

    /// Azar fijo: siempre el mismo índice (dado = índice + 1).
    struct Secuencia(usize);
    impl FuenteAzar for Secuencia {
        fn elegir_indice(
            &mut self,
            n: NonZeroUsize,
        ) -> Result<usize, crate::azar::ErrorFuenteAzar> {
            Ok(self.0.min(n.get() - 1))
        }
    }

    fn combate_tres() -> CombateDePrueba {
        CombateDePrueba {
            nombre: "Tres travesías de prueba",
            lugar: Lugar::Vacio(TRES_TRAVESIAS),
            grupo: 3,
            rivales: 1,
            inicio: Inicio::Alerta,
            rivales_dispersos: false,
            separacion: 0,
            robo: true,
            clase_grupo: None,
            clase_rivales: None,
            tiran_grupo: None,
            tiran_rivales: None,
        }
    }

    fn tres_encuentro() -> Encuentro {
        let c = combate_tres();
        let mundo = c.mundo().unwrap();
        let mut azar = Lcg(7);
        c.encuentro(&mundo, &ClasesPersonaje::de_prueba(), &mut azar)
            .unwrap()
    }

    fn resolver_trepada(
        e: &mut Encuentro,
        ficha: usize,
        desde: Posicion,
        destino: Posicion,
        dado: usize,
    ) -> (Vec<(usize, Posicion)>, Vec<(usize, Posicion)>) {
        e.fichas[ficha].posicion = desde;
        let antes = e.fichas.clone();
        let mut intentos = vec![Intento::Esperar; antes.len()];
        intentos[ficha] = Intento::Trepar(destino);
        let (aspirantes, caidas, _, _, _, _) = e
            .resolver_desplazamientos(
                &antes,
                &intentos,
                &Default::default(),
                &mut Secuencia(dado),
                &[],
                &BTreeSet::new(),
            )
            .unwrap();
        (aspirantes, caidas)
    }

    #[test]
    fn trepar_tirada_3_sube_y_2_cae_sin_dano() {
        let mut e = tres_encuentro();
        e.fichas[1].posicion = Posicion { x: 22, y: 18, z: 3 };
        e.fichas[2].posicion = Posicion { x: 24, y: 18, z: 3 };
        // d20 = 3: sube al primer apoyo del muro sur.
        let (aspirantes, _) = resolver_trepada(
            &mut e,
            0,
            Posicion { x: 22, y: 19, z: 3 },
            Posicion { x: 22, y: 20, z: 4 },
            2,
        );
        assert!(
            aspirantes
                .iter()
                .any(|(i, p)| *i == 0 && *p == Posicion { x: 22, y: 20, z: 4 })
        );
        assert_eq!(e.fichas[0].fallos_trepando, 0);
        // d20 = 2: no sube, suma un fallo y no se hiere (cae en el mismo suelo).
        let (aspirantes, _) = resolver_trepada(
            &mut e,
            0,
            Posicion { x: 22, y: 19, z: 3 },
            Posicion { x: 22, y: 20, z: 4 },
            1,
        );
        assert!(!aspirantes.iter().any(|(i, _)| *i == 0));
        assert_eq!(e.fichas[0].fallos_trepando, 1);
        assert_eq!(e.fichas[0].golpes, 0);
    }

    #[test]
    fn con_lanza_no_trepa_y_la_malla_lo_hace_mas_dificil() {
        let desde = Posicion { x: 22, y: 19, z: 3 };
        let hasta = Posicion { x: 22, y: 20, z: 4 };
        let preparar = || {
            let mut e = tres_encuentro();
            e.fichas[1].posicion = Posicion { x: 22, y: 18, z: 3 };
            e.fichas[2].posicion = Posicion { x: 24, y: 18, z: 3 };
            e
        };
        // Con la lanza en la mano ni lo intenta: no tira ni suma fallos.
        let mut e = preparar();
        e.fichas[0].equipo.principal = Some(crate::encuentros::Arma::Lanza);
        let (aspirantes, _) = resolver_trepada(&mut e, 0, desde, hasta, 19);
        assert!(!aspirantes.iter().any(|(i, _)| *i == 0));
        assert_eq!(e.fichas[0].fallos_trepando, 0);
        // Con malla, el 3 que alcanzaba sin armadura ahora falla.
        let mut e = preparar();
        e.fichas[0].equipo.armadura = Some(crate::encuentros::Armadura::Malla);
        let (aspirantes, _) = resolver_trepada(&mut e, 0, desde, hasta, 2);
        assert!(!aspirantes.iter().any(|(i, _)| *i == 0));
        assert_eq!(e.fichas[0].fallos_trepando, 1);
    }

    /// Una pared de tres niveles plantada en el salón (x=23), para repetir
    /// las pruebas de resolver contra la geometría de TresTravesias.
    fn pared_local(e: &mut Encuentro) {
        for y in 12..=16 {
            for z in 3..=5 {
                let i = usize::from((z * e.alto + y) * e.ancho + 23);
                e.celdas[i] = Celda::Muro;
            }
        }
        e.estructura_cambiada();
        e.recordar_terreno();
    }

    #[test]
    fn caer_de_la_pared_al_foso_queda_nadando_sin_dano() {
        // El caso de una partida: falla la trepada del muro sur sobre el foso
        // y caía al fondo, dentro del suelo, sin pasos para salir.
        let mut e = tres_encuentro();
        e.fichas[1].posicion = Posicion { x: 22, y: 18, z: 3 };
        e.fichas[2].posicion = Posicion { x: 20, y: 18, z: 3 };
        let (aspirantes, caidas) = resolver_trepada(
            &mut e,
            0,
            Posicion { x: 24, y: 21, z: 4 },
            Posicion { x: 24, y: 20, z: 5 },
            1,
        );
        let superficie = Posicion { x: 24, y: 21, z: 3 };
        assert!(
            aspirantes
                .iter()
                .chain(&caidas)
                .any(|(i, p)| *i == 0 && *p == superficie),
            "{aspirantes:?} {caidas:?}"
        );
        assert_eq!(e.fichas[0].golpes, 0);
    }

    #[test]
    fn caida_alta_mata_al_incapacitado() {
        let mut e = tres_encuentro();
        pared_local(&mut e);
        // La pared se alarga a mano hasta z=8 en esa columna.
        for z in 6..=8 {
            let i = usize::from((z * e.alto + 14) * e.ancho + 23);
            e.celdas[i] = Celda::Muro;
        }
        e.estructura_cambiada();
        e.recordar_terreno();
        e.fichas[1].posicion = Posicion { x: 22, y: 18, z: 3 };
        e.fichas[2].posicion = Posicion { x: 24, y: 18, z: 3 };
        e.fichas[0].posicion = Posicion { x: 22, y: 14, z: 8 };
        e.fichas[0].golpes = 2;
        let antes = e.fichas.clone();
        let intentos = vec![Intento::Esperar; antes.len()];
        e.resolver_desplazamientos(
            &antes,
            &intentos,
            &Default::default(),
            &mut Secuencia(19),
            &[],
            &BTreeSet::new(),
        )
        .unwrap();
        assert_eq!(e.fichas[0].posicion, Posicion { x: 22, y: 14, z: 3 });
        assert_eq!(
            e.fichas[0].golpes, 3,
            "la caída alta aplica un golpe común y puede matar"
        );
        assert!(
            e.sucesos
                .iter()
                .any(|s| matches!(s, Suceso::Caida { dano: true, .. }))
        );
    }

    #[test]
    fn incapacitado_en_el_piso_junto_a_la_pared_no_se_cae() {
        // Hallazgo 11 de la revisión de acrobacias: «se cae» en cada pulso
        // a la misma casilla.
        let mut e = tres_encuentro();
        pared_local(&mut e);
        e.fichas[1].posicion = Posicion { x: 22, y: 18, z: 3 };
        e.fichas[2].posicion = Posicion { x: 24, y: 18, z: 3 };
        e.fichas[0].posicion = Posicion { x: 22, y: 14, z: 3 };
        e.fichas[0].golpes = 2;
        let antes = e.fichas.clone();
        let intentos = vec![Intento::Esperar; antes.len()];
        e.resolver_desplazamientos(
            &antes,
            &intentos,
            &Default::default(),
            &mut Secuencia(19),
            &[],
            &BTreeSet::new(),
        )
        .unwrap();
        assert_eq!(e.fichas[0].posicion, Posicion { x: 22, y: 14, z: 3 });
        assert!(!e.sucesos.iter().any(|s| matches!(s, Suceso::Caida { .. })));
    }

    #[test]
    fn caer_sobre_alguien_empuja_una_sola_vez_o_derriba() {
        // Con hueco: empuja al ocupante y el que cae aterriza como aspirante.
        let mut e = tres_encuentro();
        pared_local(&mut e);
        e.fichas[1].posicion = Posicion { x: 22, y: 14, z: 3 };
        e.fichas[2].posicion = Posicion { x: 24, y: 18, z: 3 };
        let (aspirantes, _) = resolver_trepada(
            &mut e,
            0,
            Posicion { x: 22, y: 14, z: 5 },
            Posicion { x: 23, y: 14, z: 6 },
            0,
        );
        assert!(aspirantes.iter().any(|(i, _)| *i == 0));
        assert!(aspirantes.iter().any(|(i, _)| *i == 1));
        assert!(e.sucesos.iter().any(|s| matches!(s, Suceso::Cede { .. })));
        assert!(!e.fichas[0].derribado);

        // Sin hueco alrededor del ocupante: nadie se mueve y queda derribado.
        let mut e = tres_encuentro();
        pared_local(&mut e);
        for (x, y) in [(21, 13), (21, 14), (21, 15), (22, 13), (22, 15)] {
            let i = usize::from((3 * e.alto + y) * e.ancho + x);
            e.celdas[i] = Celda::Muro;
        }
        e.estructura_cambiada();
        e.recordar_terreno();
        e.fichas[1].posicion = Posicion { x: 22, y: 14, z: 3 };
        e.fichas[2].posicion = Posicion { x: 24, y: 18, z: 3 };
        let (aspirantes, _) = resolver_trepada(
            &mut e,
            0,
            Posicion { x: 22, y: 14, z: 5 },
            Posicion { x: 23, y: 14, z: 6 },
            0,
        );
        assert!(!aspirantes.iter().any(|(i, _)| *i == 0));
        assert!(e.fichas[0].derribado);
        assert_eq!(e.fichas[0].posicion, Posicion { x: 22, y: 14, z: 3 });
        assert!(
            e.sucesos
                .iter()
                .any(|s| matches!(s, Suceso::Derribado { .. }))
        );
    }

    /// Rearmar solo la zona que cambió da el mismo grafo que armarlo entero
    /// (contrato 19, paso 7); sin cambios, es el mismo.
    #[test]
    fn el_rearmado_parcial_da_el_armado_entero() {
        use crate::encuentros::mundo::grafo::{GrafoPasos, Rearmado};
        let mut e = tres_encuentro();
        let viejo = GrafoPasos::construir(&e);
        assert!(matches!(viejo.rearmar(&e), Rearmado::Igual));
        // Una pared nueva al lado de la que se trepa.
        let (x, y, z) = (21u16, 14u16, 3u16);
        let i = usize::from((z * e.alto + y) * e.ancho + x);
        e.celdas[i] = Celda::Muro;
        e.estructura_cambiada();
        let Rearmado::Nuevo(nuevo) = viejo.rearmar(&e) else {
            panic!("cambió una casilla y el grafo quedó igual");
        };
        assert!(nuevo == GrafoPasos::construir(&e));
    }

    /// Las reglas juzgan el paso en el mapa real (decisión 9 del
    /// PLAN-2026-101): caminar a una casilla que no es vecina es esperar.
    #[test]
    fn un_paso_imposible_en_el_mapa_real_se_espera() {
        let mut e = tres_encuentro();
        let antes = e.fichas.clone();
        let desde = antes[0].posicion;
        let lejos = Posicion {
            x: desde.x + 3,
            ..desde
        };
        let mut intentos = vec![Intento::Esperar; antes.len()];
        intentos[0] = Intento::Mover(lejos);
        e.validar_intentos(&antes, &mut intentos);
        assert_eq!(intentos[0], Intento::Esperar);
    }

    #[test]
    fn el_cubo_de_golpe_no_es_el_contacto() {
        let e = tres_encuentro();
        let piso = Posicion { x: 22, y: 20, z: 5 };
        let pared = Posicion { x: 22, y: 20, z: 4 };
        assert!(e.a_alcance(piso, pared));
        assert!(!e.contacto(piso, pared));
        assert!(!e.a_alcance(piso, Posicion { x: 24, y: 20, z: 5 }));
        // Con equipo: la espada le pega al de la pared; la lanza llega a dos
        // solo en el mismo nivel, no dos niveles más abajo.
        use crate::encuentros::equipo::Arma;
        assert!(e.llega(piso, pared, Some(Arma::Espada)));
        assert!(!e.llega(piso, Posicion { z: 3, ..piso }, Some(Arma::Lanza)));
    }

    #[test]
    fn la_entrada_al_foso_nada_y_el_botin_no() {
        let mut e = tres_encuentro();
        e.fichas[0].posicion = Posicion { x: 22, y: 27, z: 3 };
        let antes = e.fichas.clone();
        let mut intentos = vec![Intento::Esperar; antes.len()];
        intentos[0] = Intento::Nadar(Posicion { x: 22, y: 26, z: 3 });
        let (_, _, _, _, nados, _) = e
            .resolver_desplazamientos(
                &antes,
                &intentos,
                &Default::default(),
                &mut Secuencia(19),
                &[],
                &BTreeSet::new(),
            )
            .unwrap();
        assert_eq!(
            nados,
            vec![(0, antes[0].posicion, Posicion { x: 22, y: 26, z: 3 })]
        );
        if let Some(b) = &mut e.botin {
            b.portador = Some(e.fichas[0].id);
            b.posicion = e.fichas[0].posicion;
        }
        assert_eq!(
            e.intento_hacia_ficha(0, Posicion { x: 22, y: 26, z: 3 }),
            Intento::Esperar
        );
        // Y la ruta de vuelta del portador ni siquiera propone nadar.
        let rutas = e.mapa_rutas_fisicas(0);
        let (_, primero) = rutas
            .get(&Posicion { x: 2, y: 25, z: 3 })
            .expect("ruta del portador a la salida");
        assert!(!matches!(
            Encuentro::intento_hacia(&e.grafo_real(), e.fichas[0].posicion, *primero),
            Intento::Nadar(_)
        ));
    }

    /// Sigue la ruta física paso a paso y clasifica cada primer paso.
    fn seguir_ruta(e: &mut Encuentro, ficha: usize, objetivo: Posicion) -> Vec<&'static str> {
        let mut tipos = vec![];
        let mut actual = e.fichas[ficha].posicion;
        for _ in 0..300 {
            if actual == objetivo {
                return tipos;
            }
            e.fichas[ficha].posicion = actual;
            let rutas = e.mapa_rutas_fisicas(ficha);
            let Some((_, primero)) = rutas.get(&objetivo) else {
                panic!("sin ruta hasta {objetivo:?} desde {actual:?}");
            };
            let primero = *primero;
            tipos.push(
                match Encuentro::intento_hacia(&e.grafo_real(), actual, primero) {
                    Intento::Trepar(_) => "trepar",
                    Intento::Saltar(_) => "saltar",
                    Intento::Nadar(_) => "nadar",
                    _ => "mover",
                },
            );
            actual = primero;
        }
        panic!("la ruta hasta {objetivo:?} no termina");
    }

    #[test]
    fn las_rutas_del_palacio_nadan_trepan_y_saltan_en_orden() {
        let mut e = tres_encuentro();
        // Junto al tesoro: las rutas no entran en la casilla del botín.
        let plataforma = Posicion { x: 31, y: 12, z: 4 };
        let ida = seguir_ruta(&mut e, 0, plataforma);
        let pos = |t: &str| ida.iter().position(|x| *x == t).unwrap_or(usize::MAX);
        assert!(
            pos("nadar") < pos("trepar") && pos("trepar") < pos("saltar"),
            "orden de travesías: {ida:?}"
        );
        // Con el botín, la vuelta sale por el norte sin nadar.
        e.fichas[0].posicion = plataforma;
        if let Some(b) = &mut e.botin {
            b.portador = Some(e.fichas[0].id);
            b.posicion = plataforma;
        }
        let vuelta = seguir_ruta(&mut e, 0, Posicion { x: 2, y: 25, z: 3 });
        assert!(!vuelta.contains(&"nadar"), "vuelta con botín: {vuelta:?}");
        assert!(vuelta.contains(&"trepar"), "vuelta con botín: {vuelta:?}");
    }

    #[test]
    fn el_robo_del_palacio_se_completa_y_el_portador_no_nada() {
        let c = combate_tres();
        let mundo = c.mundo().unwrap();
        // Azar común, no siempre el dado máximo: trepar y saltar fallan a
        // veces y la ruta se replantea, como en una partida.
        let mut azar = Lcg(7);
        let mut e = c
            .encuentro(&mundo, &ClasesPersonaje::de_prueba(), &mut azar)
            .unwrap();
        let (mut trepo, mut salto, mut nado) = (false, false, false);
        let mut nado_con_botin = false;
        for _ in 0..800 {
            if e.desenlace.is_some() {
                break;
            }
            if let Some(op) = e.direccion.oportunidad.clone() {
                let _ = e.elegir(op.por_defecto());
                continue;
            }
            if e.avanzar(&mut azar).is_err() {
                break;
            }
            let portador = e.botin.as_ref().and_then(|b| b.portador);
            for s in &e.sucesos {
                match s {
                    Suceso::Trepa { .. } => trepo = true,
                    Suceso::Salto { .. } => salto = true,
                    Suceso::Nado { ficha, .. } => {
                        nado = true;
                        if portador == Some(*ficha) {
                            nado_con_botin = true;
                        }
                    }
                    _ => {}
                }
            }
        }
        assert!(
            trepo && salto && nado,
            "trepa={trepo} salta={salto} nada={nado}; pos={:?}",
            e.fichas.iter().map(|f| f.posicion).collect::<Vec<_>>()
        );
        assert!(!nado_con_botin, "el portador nadó con el botín");
        assert!(
            e.botin.as_ref().is_some_and(|b| b.fuera),
            "el botín no llegó a la salida; desenlace={:?} pos={:?}",
            e.desenlace,
            e.fichas.iter().map(|f| f.posicion).collect::<Vec<_>>()
        );
    }

    fn resolver_salto(
        e: &mut Encuentro,
        ficha: usize,
        desde: Posicion,
        destino: Posicion,
        dado: usize,
    ) -> Vec<(usize, Posicion)> {
        e.fichas[ficha].posicion = desde;
        let antes = e.fichas.clone();
        let mut intentos = vec![Intento::Esperar; antes.len()];
        intentos[ficha] = Intento::Saltar(destino);
        let (aspirantes, _, _, _, _, _) = e
            .resolver_desplazamientos(
                &antes,
                &intentos,
                &Default::default(),
                &mut Secuencia(dado),
                &[],
                &BTreeSet::new(),
            )
            .unwrap();
        aspirantes
    }

    #[test]
    fn salto_d2_tirada_3_llega_y_2_cae_al_foso() {
        // d20 = 3 alcanza la dificultad de distancia 2: aterriza en la plataforma.
        let mut e = tres_encuentro();
        let aspirantes = resolver_salto(
            &mut e,
            0,
            Posicion { x: 27, y: 12, z: 3 },
            Posicion { x: 29, y: 12, z: 4 },
            2,
        );
        assert!(
            aspirantes
                .iter()
                .any(|(i, p)| *i == 0 && *p == Posicion { x: 29, y: 12, z: 4 })
        );
        assert_eq!(e.fichas[0].fallos_saltando, 0);
        // d20 = 2: falta 1, alcance 1 sobre el hueco y cae a su piso sin daño.
        let mut e = tres_encuentro();
        let aspirantes = resolver_salto(
            &mut e,
            0,
            Posicion { x: 27, y: 12, z: 3 },
            Posicion { x: 29, y: 12, z: 4 },
            1,
        );
        assert!(
            aspirantes
                .iter()
                .any(|(i, p)| *i == 0 && *p == Posicion { x: 28, y: 12, z: 1 })
        );
        assert_eq!(e.fichas[0].fallos_saltando, 1);
        assert_eq!(e.fichas[0].golpes, 0);
    }

    #[test]
    fn salto_corto_junto_a_la_pared_se_agarra() {
        let mut e = tres_encuentro();
        pared_local(&mut e);
        e.fichas[1].posicion = Posicion { x: 22, y: 18, z: 3 };
        e.fichas[2].posicion = Posicion { x: 24, y: 18, z: 3 };
        // Desde la cara oeste de la pared local (z = 5) salta al este: con
        // d20 = 5 el alcance 2 queda pegado a la cara este y se agarra.
        let aspirantes = resolver_salto(
            &mut e,
            0,
            Posicion { x: 22, y: 14, z: 5 },
            Posicion { x: 25, y: 14, z: 5 },
            4,
        );
        assert!(!aspirantes.iter().any(|(i, _)| *i == 0));
        assert_eq!(e.fichas[0].posicion, Posicion { x: 24, y: 14, z: 5 });
        assert!(
            e.sucesos
                .iter()
                .any(|s| matches!(s, Suceso::Agarrado { .. }))
        );
        assert_eq!(e.fichas[0].fallos_saltando, 1);
    }

    /// Cada combate se arma con los suyos donde corresponde y juega unos
    /// pulsos sin error. Los que piden clases del contenido los juega la
    /// serie de la app, que lo carga.
    #[test]
    fn cada_combate_se_arma_y_juega() {
        let clases = ClasesPersonaje::de_prueba();
        let conocida = |c: Option<&str>| c.is_none_or(|c| clases.por_clave(c).is_some());
        for c in combates_de_prueba()
            .iter()
            .filter(|c| conocida(c.clase_grupo) && conocida(c.clase_rivales))
        {
            let mundo = c.mundo().unwrap();
            let mut azar = Lcg(7);
            let mut e = c
                .encuentro(&mundo, &clases, &mut azar)
                .unwrap_or_else(|e| panic!("{}: {e:?}", c.nombre));
            let aliados = e.fichas.iter().filter(|f| f.aliado).count();
            assert_eq!(aliados, usize::from(c.grupo), "{}", c.nombre);
            if c.rivales > 0 {
                assert_eq!(
                    e.fichas.len() - aliados,
                    usize::from(c.rivales),
                    "{}",
                    c.nombre
                );
            }
            let silencio = !e.sin_enterarse().is_empty();
            assert_eq!(silencio, c.inicio == Inicio::Silencio, "{}", c.nombre);
            for _ in 0..5 {
                if e.desenlace.is_some()
                    || !e.direccion.decision_evacuacion.is_empty()
                    || e.direccion.oportunidad.is_some()
                {
                    break;
                }
                e.avanzar(&mut azar).unwrap();
            }
        }
    }
}
