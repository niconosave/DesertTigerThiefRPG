//! Encuadres del combate táctico: de los sucesos del pulso se elige un solo
//! momento, el más importante, y se redacta con los nombres de los Actores.
use crate::encuentro::{
    AccionPuerta, ClaseEfecto, ClaseIndicacion, ComportamientoVisible, EfectoVisible,
    EncuadreEncuentro, FraseVisible, GravedadHerida, GuardiaFicha, ImportanciaEncuadre,
    IndicacionVisible, ManchaVisible, PasoVisible, PosturaFicha, RotuloVisible, TipoEncuadre,
};
use desert_tiger_core::encuentros::Identidad;
use desert_tiger_core::encuentros::{
    Celda, ComportamientoActivo, DesenlaceComportamiento, Encuentro, EtapaCarga,
    FaseComportamiento, Ficha, IdFicha, MotivoComportamiento, Papel, Posicion, Suceso,
    TipoComportamiento,
};
use desert_tiger_core::encuentros::{Pieza, ResultadoGolpe};

/// Efectos del último pulso sobre el tablero. `antes` es la instantánea
/// previa: los golpes se ven donde estaban al darse.
///
/// - Quien perdió aguante sangra: la sangre salta en la dirección del golpe,
///   a la casilla vecina si se puede pisar, o cae a sus pies.
/// - Quien cede terreno deja la marca del empuje.
/// - Quien levanta a un compañero caído o libera al cautivo lo muestra.
///
/// - Quien recibe el golpe en el escudo, o se salva por una pieza del
///   equipo, lo muestra (contrato 18, §7).
///
/// Cada uno lleva la frase que lo cuenta, con los nombres: así se sabe quién
/// es cada letra. `pieza` da el nombre de una pieza por su clave, dentro de
/// una frase.
pub(super) fn efectos(
    m: &Encuentro,
    antes: &[Ficha],
    nombre: &dyn Fn(Identidad) -> String,
    pieza: &dyn Fn(&'static str) -> String,
) -> Vec<EfectoVisible> {
    let r = Redactor { m, nombre };
    let previa = |id: IdFicha| antes.iter().find(|f| f.id == id);
    let mut v = vec![];
    // El choque de una carga va primero: todos los que chocan a la vez.
    for s in &m.sucesos {
        if let Suceso::ChoqueDeCarga { fichas } = s {
            let fichas: Vec<(usize, (u16, u16, u16))> = fichas
                .iter()
                .filter_map(|id| Some((m.ficha(*id)?, previa(*id)?)))
                .filter(|(f, _)| m.ficha_observable(f))
                // Donde estaban al chocar, antes de los empujes.
                .map(|(f, a)| (usize::from(f.id.0), coordenadas(a.posicion)))
                .collect();
            if !fichas.is_empty() {
                let frase = r.frase(
                    None,
                    v.len(),
                    &[
                        "¡Chocan!".into(),
                        "¡Choque!".into(),
                        "¡Se estrellan las líneas!".into(),
                    ],
                );
                v.push(EfectoVisible {
                    clase: ClaseEfecto::Choque { fichas },
                    frase,
                });
            }
        }
    }
    // Los tiros, después del choque y antes de las heridas: vuelan juntos
    // (contrato 23, §8.2).
    for s in &m.sucesos {
        let Suceso::Golpe {
            atacante,
            blanco,
            forma,
            ..
        } = s
        else {
            continue;
        };
        let Some(arma) = forma.medio.tiro() else {
            continue;
        };
        if !r.observable(*atacante) && !r.observable(*blanco) {
            continue;
        }
        let (Some(t), Some(b)) = (previa(*atacante), previa(*blanco)) else {
            continue;
        };
        let (x, y) = (r.nombre_de(*blanco), r.nombre_de(*atacante));
        let frase = r.frase(
            m.ficha(*atacante).map(|f| f.aliado),
            v.len(),
            &[
                format!("{y} le tira a {x}."),
                format!("{y} tira hacia {x}."),
                format!("{y} apunta a {x} y tira."),
            ],
        );
        v.push(EfectoVisible {
            clase: ClaseEfecto::Tiro {
                tirador: usize::from(atacante.0),
                blanco: usize::from(blanco.0),
                desde: coordenadas(t.posicion),
                hasta: coordenadas(b.posicion),
                arma,
            },
            frase,
        });
    }
    for f in &m.fichas {
        let Some(a) = previa(f.id) else { continue };
        if f.golpes <= a.golpes || !m.ficha_observable(f) {
            continue;
        }
        let gravedad = match f.golpes {
            0 | 1 => GravedadHerida::Herida,
            2 => GravedadHerida::Caida,
            _ => GravedadHerida::Muerte,
        };
        let golpe = m.sucesos.iter().rev().find_map(|s| match s {
            Suceso::Golpe {
                atacante,
                blanco,
                resultado: ResultadoGolpe::Acierto,
                ..
            } if *blanco == f.id => previa(*atacante),
            // La sangre del desvío salta desde el que tiró.
            Suceso::Desvio {
                tirador, companero, ..
            } if *companero == f.id => previa(*tirador),
            _ => None,
        });
        let en = a.posicion;
        let sangre = golpe
            .map(|x| {
                (
                    (i32::from(en.x) - i32::from(x.posicion.x)).signum(),
                    (i32::from(en.y) - i32::from(x.posicion.y)).signum(),
                )
            })
            .filter(|d| *d != (0, 0))
            .and_then(|(dx, dy)| {
                m.vecinos_caminables(en).into_iter().find(|q| {
                    i32::from(q.x) - i32::from(en.x) == dx && i32::from(q.y) - i32::from(en.y) == dy
                })
            })
            .unwrap_or(en);
        let atacante = golpe.filter(|x| m.ficha(x.id).is_some_and(|x| m.ficha_observable(x)));
        let frase = r.herida(f, atacante, gravedad, v.len());
        v.push(EfectoVisible {
            clase: ClaseEfecto::Herida {
                herido: usize::from(f.id.0),
                atacante: atacante.map(|x| usize::from(x.id.0)),
                en: coordenadas(en),
                sangre: coordenadas(sangre),
                gravedad,
            },
            frase,
        });
    }
    for s in &m.sucesos {
        match s {
            Suceso::Golpe {
                atacante,
                blanco,
                resultado: resultado @ (ResultadoGolpe::EscudoDanado | ResultadoGolpe::EscudoRoto),
                ..
            } if r.observable(*blanco) => {
                let (Some(b), Some(en)) = (m.ficha(*blanco), previa(*blanco)) else {
                    continue;
                };
                let (x, y) = (r.nombre_de(*blanco), r.nombre_de(*atacante));
                let e = b
                    .equipo
                    .escudo
                    .map_or("escudo".into(), |e| pieza(e.clave()));
                let roto = *resultado == ResultadoGolpe::EscudoRoto;
                let variantes = if roto {
                    vec![
                        format!("{y} le rompe a {x} su {e}."),
                        format!("{y} le parte a {x} su {e}."),
                        format!("{x} se queda sin su {e}: {y} se lo rompió."),
                    ]
                } else {
                    vec![
                        format!("{x} frena con su {e} el golpe de {y}."),
                        format!("{y} le da a {x} en su {e}."),
                        format!("{x} aguanta el golpe de {y} con su {e}."),
                    ]
                };
                let frase = r.frase(m.ficha(*atacante).map(|f| f.aliado), v.len(), &variantes);
                v.push(EfectoVisible {
                    clase: ClaseEfecto::Escudo {
                        ficha: usize::from(blanco.0),
                        por: usize::from(atacante.0),
                        en: coordenadas(en.posicion),
                        roto,
                    },
                    frase,
                });
            }
            Suceso::Salvado {
                ficha,
                por,
                pieza: p,
                ..
            } if r.observable(*ficha) => {
                let Some(en) = previa(*ficha) else { continue };
                let (x, y) = (r.nombre_de(*ficha), r.nombre_de(*por));
                let n = pieza(match p {
                    Pieza::Casco(c) => c.clave(),
                    Pieza::Escudo(e) => e.clave(),
                });
                let frase = r.frase(
                    m.ficha(*por).map(|f| f.aliado),
                    v.len(),
                    &[
                        format!("{x} se salva gracias a su {n}."),
                        format!("Su {n} salva a {x} del golpe de {y}."),
                        format!("{y} le acierta a {x}, pero su {n} aguanta."),
                    ],
                );
                v.push(EfectoVisible {
                    clase: ClaseEfecto::Salvado {
                        ficha: usize::from(ficha.0),
                        por: usize::from(por.0),
                        en: coordenadas(en.posicion),
                    },
                    frase,
                });
            }
            Suceso::Cede {
                ficha,
                por,
                desde,
                hasta,
            } if m.ficha(*ficha).is_some_and(|f| m.ficha_observable(f)) => {
                let (x, y) = (r.nombre_de(*ficha), r.nombre_de(*por));
                let frase = r.frase(
                    m.ficha(*por).map(|f| f.aliado),
                    v.len(),
                    &[
                        format!("{x} retrocede ante {y}."),
                        format!("{y} hace ceder a {x}."),
                        format!("{x} pierde terreno frente a {y}."),
                    ],
                );
                v.push(EfectoVisible {
                    clase: ClaseEfecto::Empuje {
                        empujado: usize::from(ficha.0),
                        por: usize::from(por.0),
                        desde: coordenadas(*desde),
                        hasta: coordenadas(*hasta),
                    },
                    frase,
                });
            }
            Suceso::Salto {
                ficha,
                desde,
                hasta,
            } if m.ficha(*ficha).is_some_and(|f| m.ficha_observable(f)) => {
                let x = r.nombre_de(*ficha);
                let frase = r.frase(
                    m.ficha(*ficha).map(|f| f.aliado),
                    v.len(),
                    &[
                        format!("{x} salta sobre el hueco."),
                        format!("{x} salta por encima del vacío."),
                        format!("{x} se lanza sobre el hueco."),
                    ],
                );
                // Cae al agua si aterriza en la superficie: la casilla o la
                // de abajo son agua.
                let agua = |p: Posicion| matches!(m.terreno_recordado(p), Some(Celda::Agua(_)));
                let al_agua = agua(*hasta)
                    || (hasta.z > 0
                        && agua(Posicion {
                            z: hasta.z - 1,
                            ..*hasta
                        }));
                v.push(EfectoVisible {
                    clase: ClaseEfecto::Salto {
                        saltador: usize::from(ficha.0),
                        desde: coordenadas(*desde),
                        hasta: coordenadas(*hasta),
                        al_agua,
                    },
                    frase,
                });
            }
            Suceso::Trepa {
                ficha,
                desde,
                hasta,
            } if m.ficha(*ficha).is_some_and(|f| m.ficha_observable(f)) => {
                let x = r.nombre_de(*ficha);
                let variantes: Vec<String> = if hasta.z < desde.z {
                    vec![
                        format!("{x} baja por la pared."),
                        format!("{x} se descuelga por la pared."),
                    ]
                } else {
                    vec![
                        format!("{x} trepa por la pared."),
                        format!("{x} sigue trepando."),
                    ]
                };
                let frase = r.frase(m.ficha(*ficha).map(|f| f.aliado), v.len(), &variantes);
                v.push(EfectoVisible {
                    clase: ClaseEfecto::Trepa {
                        trepador: usize::from(ficha.0),
                        desde: coordenadas(*desde),
                        hasta: coordenadas(*hasta),
                    },
                    frase,
                });
            }
            Suceso::Nado {
                ficha,
                desde,
                hasta,
            } if m.ficha(*ficha).is_some_and(|f| m.ficha_observable(f)) => {
                let x = r.nombre_de(*ficha);
                // Nadando de verdad: la celda es agua y la de abajo también
                // (no hay suelo bajo los pies). Así la frase dice lo que pasó
                // en esta transición, no una variante al azar.
                let nadando = |p: Posicion| {
                    p.z > 0
                        && matches!(m.terreno_recordado(p), Some(Celda::Agua(_)))
                        && matches!(
                            m.terreno_recordado(Posicion { z: p.z - 1, ..p }),
                            Some(Celda::Agua(_))
                        )
                };
                let variantes: Vec<String> = match (nadando(*desde), nadando(*hasta)) {
                    (false, true) => vec![
                        format!("{x} entra en el agua."),
                        format!("{x} se mete en el agua."),
                    ],
                    (true, false) => vec![
                        format!("{x} sale del agua."),
                        format!("{x} llega a la orilla."),
                    ],
                    _ => vec![format!("{x} nada."), format!("{x} sigue nadando.")],
                };
                let frase = r.frase(m.ficha(*ficha).map(|f| f.aliado), v.len(), &variantes);
                v.push(EfectoVisible {
                    clase: ClaseEfecto::Nado {
                        nadador: usize::from(ficha.0),
                        desde: coordenadas(*desde),
                        hasta: coordenadas(*hasta),
                    },
                    frase,
                });
            }
            Suceso::Liberado { ficha, por } => {
                if let Some(l) = m.ficha(*ficha).filter(|f| m.ficha_observable(f)) {
                    let (y, c) = (r.nombre_de(*por), r.nombre_de(*ficha));
                    let frase = r.frase(
                        m.ficha(*por).map(|f| f.aliado),
                        v.len(),
                        &[
                            format!("{y} corta las ataduras de {c}."),
                            format!("{y} suelta a {c}: está libre."),
                            format!("{y} libera a {c}."),
                        ],
                    );
                    v.push(EfectoVisible {
                        clase: ClaseEfecto::Libera {
                            por: usize::from(por.0),
                            liberado: usize::from(ficha.0),
                            en: coordenadas(l.posicion),
                        },
                        frase,
                    });
                }
            }
            Suceso::Oye { guardia, ruido } => {
                if let Some(g) = m.ficha(*guardia).filter(|f| m.ficha_observable(f)) {
                    let n = r.nombre_de(*guardia);
                    let frase = r.frase(
                        Some(false),
                        v.len(),
                        &[
                            format!("{n} oye algo. Se da vuelta y va a mirar."),
                            format!("¿Qué fue eso? {n} deja su puesto para ver."),
                            format!("Un ruido. {n} se queda quieto, escuchando."),
                        ],
                    );
                    v.push(EfectoVisible {
                        clase: ClaseEfecto::Oye {
                            guardia: usize::from(guardia.0),
                            en: coordenadas(g.posicion),
                            hacia: coordenadas(*ruido),
                        },
                        frase,
                    });
                }
            }
            Suceso::Alarma { guardia, intruso } => {
                if let (Some(g), Some(i)) = (m.ficha(*guardia), m.ficha(*intruso)) {
                    let (n, x) = (r.nombre_de(*guardia), r.nombre_de(*intruso));
                    let frase = r.frase(
                        Some(false),
                        v.len(),
                        &[
                            format!("{n} ve a {x}."),
                            format!("¡Los descubrieron! {n} vio a {x}."),
                            format!("{n} se cruza con {x}."),
                        ],
                    );
                    v.push(EfectoVisible {
                        clase: ClaseEfecto::Alarma {
                            guardia: usize::from(guardia.0),
                            intruso: usize::from(intruso.0),
                            en: coordenadas(if m.ficha_observable(g) {
                                g.posicion
                            } else {
                                i.posicion
                            }),
                        },
                        frase,
                    });
                }
            }
            // El grito solo se muestra si se ve a quien grita: lo que
            // oyen los demás guardias queda en su lugar.
            Suceso::Grito { guardia, oyentes } => {
                if let Some(g) = m.ficha(*guardia).filter(|g| m.ficha_observable(g)) {
                    let n = r.nombre_de(*guardia);
                    let quienes = oyentes
                        .iter()
                        .filter(|o| r.observable(**o))
                        .map(|o| r.nombre_de(*o))
                        .collect::<Vec<_>>();
                    let oyen = match quienes.as_slice() {
                        [] => String::new(),
                        [uno] => format!(" {uno} lo oye."),
                        [resto @ .., ultimo] => {
                            format!(" {} y {ultimo} lo oyen.", resto.join(", "))
                        }
                    };
                    let frase = r.frase(
                        Some(false),
                        v.len(),
                        &[
                            format!("«¡Intrusos!», grita {n}.{oyen}"),
                            format!("{n} da la voz de alarma.{oyen}"),
                            format!("«¡A mí, a mí!», grita {n}.{oyen}"),
                        ],
                    );
                    v.push(EfectoVisible {
                        clase: ClaseEfecto::Grito {
                            guardia: usize::from(guardia.0),
                            en: coordenadas(g.posicion),
                        },
                        frase,
                    });
                }
            }
            // La pisada se cuenta en dos tiempos: primero el paso en
            // silencio, después si el guardia la oyó.
            Suceso::Pisada {
                ficha,
                guardia,
                oida,
            } => {
                if let (Some(f), Some(g)) = (m.ficha(*ficha), m.ficha(*guardia)) {
                    let (x, n) = (r.nombre_de(*ficha), r.nombre_de(*guardia));
                    let frase = r.frase(
                        Some(true),
                        v.len(),
                        &[
                            format!("{x} pasa en silencio junto a {n}…"),
                            format!("{x} contiene el aliento y se desliza detrás de {n}…"),
                            format!("{x} pisa con cuidado, pegado a {n}…"),
                        ],
                    );
                    v.push(EfectoVisible {
                        clase: ClaseEfecto::Sigilo {
                            ficha: usize::from(ficha.0),
                            guardia: usize::from(guardia.0),
                            en: coordenadas(f.posicion),
                        },
                        frase,
                    });
                    let resultado = if *oida {
                        vec![
                            format!("¡{n} oye la pisada y se da vuelta!"),
                            format!("Cruje el suelo: {n} se gira de golpe."),
                        ]
                    } else {
                        vec![
                            format!("{n} no oye nada."),
                            format!("{n} sigue mirando hacia otro lado."),
                        ]
                    };
                    let frase = r.frase(Some(false), v.len(), &resultado);
                    v.push(EfectoVisible {
                        clase: ClaseEfecto::Pisada {
                            ficha: usize::from(ficha.0),
                            guardia: usize::from(guardia.0),
                            en: coordenadas(g.posicion),
                            oida: *oida,
                        },
                        frase,
                    });
                }
            }
            // Forzar o derribar una puerta con llave se cuenta en dos
            // tiempos, como la pisada: primero el intento, sin saber si
            // cede; después, si se abrió.
            Suceso::CerraduraForzada { ficha, elemento }
            | Suceso::CerraduraResiste { ficha, elemento }
            | Suceso::GolpeAPuerta {
                ficha, elemento, ..
            } => {
                let puerta = m.elementos.iter().find(|e| e.id == *elemento);
                if let (Some(f), Some(p)) =
                    (m.ficha(*ficha).filter(|f| m.ficha_observable(f)), puerta)
                {
                    let x = r.nombre_de(*ficha);
                    let (accion, abierta) = match s {
                        Suceso::CerraduraForzada { .. } => (AccionPuerta::Ganzua, true),
                        Suceso::CerraduraResiste { .. } => (AccionPuerta::Ganzua, false),
                        Suceso::GolpeAPuerta { derribada, .. } => (AccionPuerta::Golpe, *derribada),
                        _ => unreachable!(),
                    };
                    let intento = match accion {
                        AccionPuerta::Ganzua => [
                            format!("{x} mete la ganzúa en la cerradura…"),
                            format!("{x} se agacha frente a la cerradura y tantea con la ganzúa…"),
                            format!("{x} trabaja la cerradura, pieza por pieza…"),
                        ],
                        AccionPuerta::Golpe => [
                            format!("{x} toma impulso frente a la puerta…"),
                            format!("{x} junta fuerzas y carga el hombro contra la puerta…"),
                            format!("{x} retrocede un paso y se prepara para el golpe…"),
                        ],
                    };
                    let frase = r.frase(Some(f.aliado), v.len(), &intento);
                    let en = coordenadas(p.posicion);
                    v.push(EfectoVisible {
                        clase: ClaseEfecto::IntentoPuerta {
                            ficha: usize::from(ficha.0),
                            en,
                            accion,
                        },
                        frase,
                    });
                    let resultado = match (accion, abierta) {
                        (AccionPuerta::Ganzua, true) => vec![
                            "¡Clic! La cerradura cede y la puerta se abre.".to_string(),
                            format!("La cerradura cede: {x} abre la puerta."),
                        ],
                        (AccionPuerta::Ganzua, false) => vec![
                            "La cerradura no cede.".to_string(),
                            format!("{x} no logra mover el pestillo."),
                        ],
                        (AccionPuerta::Golpe, true) => vec![
                            "¡Crac! La puerta se hace pedazos.".to_string(),
                            format!("¡{x} derriba la puerta!"),
                        ],
                        (AccionPuerta::Golpe, false) => vec![
                            "¡Pum! La puerta aguanta el golpe.".to_string(),
                            "La puerta tiembla, pero resiste.".to_string(),
                        ],
                    };
                    let frase = r.frase(Some(f.aliado), v.len(), &resultado);
                    v.push(EfectoVisible {
                        clase: ClaseEfecto::PuertaCede {
                            ficha: usize::from(ficha.0),
                            en,
                            accion,
                            abierta,
                        },
                        frase,
                    });
                }
            }
            Suceso::Recogido { ficha, por } => {
                if let Some(f) = m.ficha(*por).filter(|f| m.ficha_observable(f)) {
                    let (y, c) = (r.nombre_de(*por), r.nombre_de(*ficha));
                    let frase = r.frase(
                        Some(f.aliado),
                        v.len(),
                        &[
                            format!("{y} levanta a {c} del suelo."),
                            format!("{y} carga con {c}."),
                            format!("{y} no deja a {c} en el suelo."),
                        ],
                    );
                    v.push(EfectoVisible {
                        clase: ClaseEfecto::Levanta {
                            por: usize::from(por.0),
                            caido: usize::from(ficha.0),
                            en: coordenadas(f.posicion),
                            aliado: f.aliado,
                        },
                        frase,
                    });
                }
            }
            _ => {}
        }
    }
    v
}

/// Sangre que dejan en el piso los efectos de un pulso: una gota donde cae
/// y, si cayó o murió, también donde quedó el cuerpo.
pub(super) fn manchas(efectos: &[EfectoVisible]) -> Vec<ManchaVisible> {
    let mut v = vec![];
    for e in efectos {
        if let ClaseEfecto::Herida {
            en,
            sangre,
            gravedad,
            ..
        } = e.clase
        {
            v.push(ManchaVisible {
                en: sangre,
                grande: false,
            });
            if gravedad != GravedadHerida::Herida {
                v.push(ManchaVisible {
                    en,
                    grande: gravedad == GravedadHerida::Muerte,
                });
            }
        }
    }
    v
}

/// Elige el encuadre del último pulso; `rivales_vistos` indica si el grupo
/// ya había visto rivales. Heridas, caídas y empujes no se encuadran: cada
/// uno tiene su efecto, con su foco y su frase.
pub(super) fn encuadrar(
    m: &Encuentro,
    rivales_vistos: bool,
    nombre: &dyn Fn(Identidad) -> String,
) -> Option<EncuadreEncuentro> {
    let r = Redactor { m, nombre };
    let mut candidatos: Vec<EncuadreEncuentro> = vec![];
    let alerta_del_grupo = m
        .sucesos
        .iter()
        .any(|s| matches!(s, Suceso::Alerta { aliado: true, .. }));
    if !rivales_vistos && !alerta_del_grupo && m.grupo_observa_rivales() {
        let foco: Vec<_> = m
            .fichas
            .iter()
            .filter(|f| !f.aliado && f.puede_actuar() && m.ficha_observable(f))
            .map(|f| usize::from(f.id.0))
            .collect();
        let quien = r.sujeto(true);
        candidatos.push(r.encuadre(
            TipoEncuadre::Situacion,
            ImportanciaEncuadre::Alta,
            Some(true),
            foco,
            &[
                format!("{quien} divisa a los defensores."),
                format!("Hay gente esperando. {quien} los ve."),
                format!("{quien} descubre a los defensores al otro lado."),
            ],
        ));
    }
    for s in &m.sucesos {
        if let Some(e) = r.suceso(s) {
            candidatos.push(e);
        }
    }
    // Un episodio: quien decide y quien responde se muestran juntos, después
    // del cierre de lo anterior si lo hubo.
    if candidatos.iter().any(|c| es_episodio(c.tipo)) {
        return Some(unir_episodio(candidatos));
    }
    // El de mayor importancia; ante un empate, el primero.
    let mut elegido: Option<EncuadreEncuentro> = None;
    for c in candidatos {
        if elegido
            .as_ref()
            .is_none_or(|e| c.importancia > e.importancia)
        {
            elegido = Some(c);
        }
    }
    elegido
}

fn es_episodio(tipo: TipoEncuadre) -> bool {
    matches!(
        tipo,
        TipoEncuadre::Alerta | TipoEncuadre::Comportamiento | TipoEncuadre::Respuesta
    )
}

/// Une cierre, alerta, comportamiento y respuesta del pulso en un solo encuadre.
fn unir_episodio(candidatos: Vec<EncuadreEncuentro>) -> EncuadreEncuentro {
    let orden = |t: TipoEncuadre| match t {
        TipoEncuadre::Desenlace | TipoEncuadre::Quiebre => 0,
        TipoEncuadre::Alerta => 1,
        TipoEncuadre::Comportamiento => 2,
        TipoEncuadre::Respuesta => 3,
        _ => 4,
    };
    let mut partes: Vec<EncuadreEncuentro> = candidatos
        .into_iter()
        .filter(|c| orden(c.tipo) < 4)
        .collect();
    partes.sort_by_key(|c| orden(c.tipo));
    let tipo = partes
        .iter()
        .map(|c| c.tipo)
        .find(|t| es_episodio(*t))
        .unwrap_or(TipoEncuadre::Comportamiento);
    let mut unido = EncuadreEncuentro {
        tipo,
        importancia: ImportanciaEncuadre::Alta,
        foco: vec![],
        frases: vec![],
        rotulos: vec![],
        indicaciones: vec![],
    };
    for c in partes {
        unido.importancia = unido.importancia.max(c.importancia);
        for id in c.foco {
            if !unido.foco.contains(&id) {
                unido.foco.push(id);
            }
        }
        unido.frases.extend(c.frases);
        unido.rotulos.extend(c.rotulos);
        unido.indicaciones.extend(c.indicaciones);
    }
    unido
}

fn coordenadas(p: Posicion) -> (u16, u16, u16) {
    (p.x, p.y, p.z)
}

/// Quienes son objeto de un comportamiento: blancos, jefe asaltado, caído.
fn objetos(b: &ComportamientoActivo) -> Vec<IdFicha> {
    let mut v = vec![];
    for papel in b.papeles.values() {
        let id = match *papel {
            Papel::Carga { blanco, .. } => blanco,
            Papel::Asalto { jefe, .. } => jefe,
            Papel::Portador(caido) => caido,
            _ => continue,
        };
        if !v.contains(&id) {
            v.push(id);
        }
    }
    v
}

/// Fichas del episodio en curso: el comportamiento iniciado más reciente, su
/// objeto y el comportamiento rival que le responde o al que responde.
pub(super) fn foco_episodio(m: &Encuentro) -> Vec<usize> {
    let vigentes: Vec<&ComportamientoActivo> = [true, false]
        .into_iter()
        .filter_map(|a| m.combate_vigente(a))
        .filter(|b| b.tipo.es_combate())
        .collect();
    let Some(ultimo) = vigentes.iter().max_by_key(|b| b.inicio) else {
        return vec![];
    };
    let mut ids: Vec<IdFicha> = ultimo.participantes.clone();
    ids.extend(objetos(ultimo));
    for otro in &vigentes {
        if otro.id != ultimo.id
            && (otro.respondida == Some(ultimo.id) || ultimo.respondida == Some(otro.id))
        {
            ids.extend(otro.participantes.iter().copied());
            ids.extend(objetos(otro));
        }
    }
    let mut foco: Vec<usize> = vec![];
    for id in ids {
        if m.ficha(id).is_some_and(|f| m.ficha_observable(f)) && !foco.contains(&usize::from(id.0))
        {
            foco.push(usize::from(id.0));
        }
    }
    foco
}

/// Comportamiento y fase de cada bando para la línea fija. El del rival solo
/// aparece si alguno de sus participantes es observable.
pub(super) fn comportamientos_visibles(m: &Encuentro) -> Vec<ComportamientoVisible> {
    [true, false]
        .into_iter()
        .filter_map(|aliado| {
            let b = m.combate_vigente(aliado)?;
            let visible = aliado
                || b.participantes
                    .iter()
                    .filter_map(|id| m.ficha(*id))
                    .any(|f| m.ficha_observable(f));
            if !visible {
                return None;
            }
            let tension = b.fase != FaseComportamiento::Choque;
            let etapa = m.etapa_carga(b);
            let fase = match (b.tipo, tension) {
                (TipoComportamiento::Juntos, true) => "forman",
                (TipoComportamiento::Juntos, false) => "sostienen",
                (TipoComportamiento::Cargar, true) => match etapa {
                    Some(EtapaCarga::Arrimarse) => "se arriman",
                    Some(EtapaCarga::Correr) => "corren",
                    _ => "chocan",
                },
                (TipoComportamiento::Cargar, false) => "chocan",
                (TipoComportamiento::Perseguir, true) => "persiguen",
                (TipoComportamiento::Perseguir, false) => "los alcanzan",
                (TipoComportamiento::PorElJefe, true) => "se abren paso",
                (TipoComportamiento::PorElJefe, false) => "asaltan",
                (TipoComportamiento::Pelear, true) => "se acercan",
                (TipoComportamiento::Pelear, false) => "pelean",
                (TipoComportamiento::Escoltar, true) => "lo sacan",
                (TipoComportamiento::Escoltar, false) => "se abren paso",
                _ => "",
            };
            let paso = match (b.tipo, tension, etapa) {
                // La escolta no se queda: sigue corriendo aunque la alcancen.
                (TipoComportamiento::Escoltar, _, _) => PasoVisible::Carrera,
                (_, false, _) => PasoVisible::Quieto,
                (TipoComportamiento::Cargar, _, Some(EtapaCarga::Correr))
                | (TipoComportamiento::Perseguir, _, _) => PasoVisible::Carrera,
                (TipoComportamiento::Cargar, _, Some(EtapaCarga::Arrimarse)) => PasoVisible::Marcha,
                _ => PasoVisible::Quieto,
            };
            Some(ComportamientoVisible {
                aliado,
                nombre: nombre_comportamiento(b.tipo).into(),
                fase: fase.into(),
                paso,
            })
        })
        .collect()
}

pub(super) fn nombre_comportamiento(tipo: TipoComportamiento) -> &'static str {
    match tipo {
        TipoComportamiento::Juntos => "Juntos",
        TipoComportamiento::Cargar => "Cargar",
        TipoComportamiento::Perseguir => "Perseguir",
        TipoComportamiento::Escoltar => "Escoltar",
        TipoComportamiento::PorElJefe => "A la cabeza",
        TipoComportamiento::Pelear => "Pelear",
        TipoComportamiento::Huir => "Huir",
        _ => "Combatir",
    }
}

fn rotulo_comportamiento(tipo: TipoComportamiento) -> &'static str {
    match tipo {
        TipoComportamiento::Juntos => "¡Juntos!",
        TipoComportamiento::Cargar => "¡Carga!",
        TipoComportamiento::Perseguir => "¡A por ellos!",
        TipoComportamiento::Escoltar => "¡Sáquenlo!",
        TipoComportamiento::PorElJefe => "¡A la cabeza!",
        TipoComportamiento::Pelear => "¡Duro con ellos!",
        TipoComportamiento::Huir => "¡Huyen!",
        _ => "¡Combate!",
    }
}

pub(super) fn postura(m: &Encuentro, f: &Ficha) -> PosturaFicha {
    if f.derribado {
        PosturaFicha::Derribado
    } else if m.huyendo(f.id) {
        PosturaFicha::Huye
    } else if m
        .sucesos
        .iter()
        .any(|s| matches!(s, Suceso::Orientarse { ficha } if *ficha == f.id))
    {
        PosturaFicha::Busca
    } else {
        PosturaFicha::Firme
    }
}

/// Cómo lleva las armas y hacia qué rival. Listo para pelear: su bando
/// carga, persigue, asalta, pelea o escolta, o tiene un rival a dos casillas
/// o menos. En alerta: su bando ya está en combate (por ejemplo, formando).
/// Tranquilo: sin combate, huyendo o caído.
pub(super) fn guardia(m: &Encuentro, f: &Ficha) -> (GuardiaFicha, Option<(i8, i8)>) {
    let cerca = m
        .fichas
        .iter()
        .filter(|r| r.aliado != f.aliado && r.golpes < 2 && !r.salio && m.ficha_observable(r))
        .map(|r| {
            let (dx, dy) = (
                i32::from(r.posicion.x) - i32::from(f.posicion.x),
                i32::from(r.posicion.y) - i32::from(f.posicion.y),
            );
            // También el nivel: el rival arriba en la pared no está a mano.
            let dz = i32::from(r.posicion.z) - i32::from(f.posicion.z);
            (
                dx.abs().max(dy.abs()).max(dz.abs()),
                (dx.signum() as i8, dy.signum() as i8),
            )
        })
        .min_by_key(|(d, _)| *d);
    if f.golpes >= 2 || m.huyendo(f.id) {
        return (GuardiaFicha::Tranquilo, None);
    }
    let combate = m
        .combate_vigente(f.aliado)
        .filter(|b| b.participantes.contains(&f.id));
    let guardia = match combate.map(|b| b.tipo) {
        _ if cerca.is_some_and(|(d, _)| d <= 2) => GuardiaFicha::Pelea,
        Some(
            TipoComportamiento::Cargar
            | TipoComportamiento::Perseguir
            | TipoComportamiento::PorElJefe
            | TipoComportamiento::Pelear
            | TipoComportamiento::Escoltar,
        ) => GuardiaFicha::Pelea,
        Some(_) => GuardiaFicha::Alerta,
        None => GuardiaFicha::Tranquilo,
    };
    (guardia, cerca.map(|(_, h)| h))
}

struct Redactor<'a> {
    m: &'a Encuentro,
    nombre: &'a dyn Fn(Identidad) -> String,
}
impl Redactor<'_> {
    fn nombre_de(&self, id: IdFicha) -> String {
        self.m
            .ficha(id)
            .map(|f| (self.nombre)(f.identidad))
            .unwrap_or_else(|| "Alguien".into())
    }
    fn observable(&self, id: IdFicha) -> bool {
        self.m.ficha(id).is_some_and(|f| self.m.ficha_observable(f))
    }
    fn alguno_observable(&self, ids: &[IdFicha]) -> bool {
        ids.iter().any(|id| self.observable(*id))
    }
    fn foco(&self, ids: &[IdFicha]) -> Vec<usize> {
        ids.iter()
            .filter(|id| self.observable(**id))
            .map(|id| usize::from(id.0))
            .collect()
    }
    /// Nombre que encabeza a un bando: su líder si es visible y está en pie,
    /// si no el primero visible y capaz.
    fn sujeto(&self, aliado: bool) -> String {
        let capaz_visible =
            |f: &Ficha| f.aliado == aliado && f.puede_actuar() && self.m.ficha_observable(f);
        self.m
            .lider(aliado)
            .and_then(|id| self.m.ficha(id))
            .filter(|f| capaz_visible(f))
            .or_else(|| self.m.fichas.iter().find(|f| capaz_visible(f)))
            .map(|f| (self.nombre)(f.identidad))
            .unwrap_or_else(|| {
                if aliado {
                    "El grupo".into()
                } else {
                    "Los defensores".into()
                }
            })
    }
    /// Sujeto de un comportamiento: el primer participante observable.
    fn sujeto_de(&self, aliado: bool, participantes: &[IdFicha]) -> String {
        let lider = self.m.lider(aliado).filter(|l| participantes.contains(l));
        lider
            .into_iter()
            .chain(participantes.iter().copied())
            .find(|id| self.observable(*id))
            .map(|id| self.nombre_de(id))
            .unwrap_or_else(|| self.sujeto(aliado))
    }
    /// Una de las variantes, elegida por el pulso; `orden` separa las de un
    /// mismo pulso para que no digan todas lo mismo.
    fn frase(&self, aliado: Option<bool>, orden: usize, variantes: &[String]) -> FraseVisible {
        let n = variantes.len().max(1) as u64;
        let texto = variantes
            .get(((self.m.pulso + orden as u64) % n) as usize)
            .cloned()
            .unwrap_or_default();
        FraseVisible { aliado, texto }
    }
    /// La herida, la caída o la muerte, contada desde quien golpea si se lo
    /// ve y si no desde quien la sufre.
    fn herida(
        &self,
        f: &Ficha,
        atacante: Option<&Ficha>,
        gravedad: GravedadHerida,
        orden: usize,
    ) -> FraseVisible {
        let x = self.nombre_de(f.id);
        let Some(a) = atacante else {
            let variantes = match gravedad {
                GravedadHerida::Herida => {
                    vec![format!("{x} recibe una herida."), format!("{x} sangra.")]
                }
                GravedadHerida::Caida => vec![
                    format!("{x} cae."),
                    format!("{x} se desploma."),
                    format!("{x} queda en el suelo."),
                ],
                GravedadHerida::Muerte => {
                    vec![format!("{x} muere."), format!("{x} cae y ya no se mueve.")]
                }
            };
            return self.frase(Some(f.aliado), orden, &variantes);
        };
        let y = self.nombre_de(a.id);
        let variantes = match gravedad {
            GravedadHerida::Herida => vec![
                format!("{y} hiere a {x}."),
                format!("{x} recibe un golpe de {y}."),
                format!("{y} encuentra un hueco y {x} sangra."),
            ],
            GravedadHerida::Caida => vec![
                format!("{y} derriba a {x}."),
                format!("{x} cae bajo el golpe de {y}."),
            ],
            GravedadHerida::Muerte => vec![
                format!("{y} mata a {x}."),
                format!("{x} cae ante {y} y ya no se mueve."),
            ],
        };
        self.frase(Some(a.aliado), orden, &variantes)
    }
    fn encuadre(
        &self,
        tipo: TipoEncuadre,
        importancia: ImportanciaEncuadre,
        aliado: Option<bool>,
        foco: Vec<usize>,
        variantes: &[String],
    ) -> EncuadreEncuentro {
        EncuadreEncuentro {
            tipo,
            importancia,
            foco,
            frases: vec![self.frase(aliado, 0, variantes)],
            rotulos: vec![],
            indicaciones: vec![],
        }
    }
    /// Rótulo junto al actor que encabeza a los participantes observables.
    fn rotulo(
        &self,
        aliado: bool,
        participantes: &[IdFicha],
        texto: &str,
    ) -> Option<RotuloVisible> {
        let lider = self.m.lider(aliado).filter(|l| participantes.contains(l));
        let f = lider
            .into_iter()
            .chain(participantes.iter().copied())
            .filter_map(|id| self.m.ficha(id))
            .find(|f| f.puede_actuar() && self.m.ficha_observable(f))?;
        Some(RotuloVisible {
            aliado,
            texto: texto.into(),
            x: f.posicion.x,
            y: f.posicion.y,
            z: f.posicion.z,
        })
    }
    /// Flechas por la ruta planificada de cada participante observable y las
    /// casillas de línea que van a ocupar. En una carga o persecución, la
    /// flecha es la intención: el camino de cada uno hasta su casilla de
    /// ataque, aunque primero se forme la línea.
    fn indicaciones(&self, b: &ComportamientoActivo) -> Vec<IndicacionVisible> {
        let mut v = vec![];
        let intencion = self.m.intencion_de_ataque(b);
        for (id, papel) in &b.papeles {
            let Some(f) = self.m.ficha(*id) else { continue };
            if !f.puede_actuar() || !self.m.ficha_observable(f) {
                continue;
            }
            let clase = match papel {
                Papel::Carga { .. } | Papel::Asalto { .. } => ClaseIndicacion::Ataque,
                Papel::Portador(_) => ClaseIndicacion::Rescate,
                Papel::Linea(_) | Papel::Arrime { .. } => ClaseIndicacion::Linea,
                _ => continue,
            };
            let (clase, camino) = match intencion.get(id) {
                Some(camino) if self.m.contracarga(*id) => {
                    (ClaseIndicacion::Contracarga, camino.clone())
                }
                Some(camino) if matches!(papel, Papel::Arrime { .. }) => {
                    (ClaseIndicacion::Linea, camino.clone())
                }
                Some(camino) => (ClaseIndicacion::Ataque, camino.clone()),
                None => (clase, self.m.ruta_planeada(*id)),
            };
            let ruta: Vec<(u16, u16, u16)> = std::iter::once(f.posicion)
                .chain(camino)
                .map(coordenadas)
                .collect();
            if ruta.len() > 1 {
                v.push(IndicacionVisible::Flecha { clase, ruta });
            }
            if let Papel::Linea(q) | Papel::Arrime { casilla: q, .. } = *papel {
                v.push(IndicacionVisible::Casilla {
                    clase: ClaseIndicacion::Linea,
                    en: coordenadas(q),
                });
            }
        }
        v
    }
    fn suceso(&self, s: &Suceso) -> Option<EncuadreEncuentro> {
        match s {
            Suceso::ComportamientoIniciado {
                aliado,
                tipo,
                motivo,
                participantes,
                respuesta,
            } => {
                if !self.alguno_observable(participantes) {
                    return None;
                }
                let a = self.sujeto_de(*aliado, participantes);
                let mut variantes = self.inicio(&a, *tipo, *motivo);
                if *respuesta {
                    for v in &mut variantes {
                        *v = format!("En respuesta, {}", minuscula_inicial(v, &a));
                    }
                }
                let mut foco = self.foco(participantes);
                if let MotivoComportamiento::Apertura { blanco: x }
                | MotivoComportamiento::JefeExpuesto { jefe: x }
                | MotivoComportamiento::Desesperacion { jefe: x } = motivo
                    && self.observable(*x)
                {
                    foco.push(usize::from(x.0));
                }
                let instancia = self.m.combate_vigente(*aliado).filter(|b| b.tipo == *tipo);
                if let Some(b) = instancia {
                    for x in objetos(b) {
                        if self.observable(x) && !foco.contains(&usize::from(x.0)) {
                            foco.push(usize::from(x.0));
                        }
                    }
                }
                let mut e = self.encuadre(
                    if *respuesta {
                        TipoEncuadre::Respuesta
                    } else {
                        TipoEncuadre::Comportamiento
                    },
                    ImportanciaEncuadre::Alta,
                    Some(*aliado),
                    foco,
                    &variantes,
                );
                e.rotulos
                    .extend(self.rotulo(*aliado, participantes, rotulo_comportamiento(*tipo)));
                if let Some(b) = instancia {
                    e.indicaciones = self.indicaciones(b);
                }
                Some(e)
            }
            Suceso::Acometida {
                aliado,
                participantes,
                contracarga,
                ..
            } => {
                if !self.alguno_observable(participantes) {
                    return None;
                }
                let a = self.sujeto_de(*aliado, participantes);
                let variantes = if *contracarga {
                    [
                        format!("¡Contracarga! {a} y los suyos salen a su encuentro."),
                        format!("{a} y los suyos no esperan: corren al choque."),
                        format!("¡Contracarga! {a} y los suyos van de frente."),
                    ]
                } else {
                    [
                        format!("¡Carga! {a} y los suyos se lanzan."),
                        format!("¡Ahora! {a} y los suyos salen corriendo al choque."),
                        format!("¡Carga! {a} y los suyos van todos a la vez."),
                    ]
                };
                let rotulo = if *contracarga {
                    "¡Contracarga!"
                } else {
                    "¡Carga!"
                };
                let mut e = self.encuadre(
                    TipoEncuadre::Comportamiento,
                    ImportanciaEncuadre::Alta,
                    Some(*aliado),
                    self.foco(participantes),
                    &variantes,
                );
                e.rotulos
                    .extend(self.rotulo(*aliado, participantes, rotulo));
                if let Some(b) = self
                    .m
                    .combate_vigente(*aliado)
                    .filter(|b| b.tipo == TipoComportamiento::Cargar)
                {
                    e.indicaciones = self.indicaciones(b);
                }
                Some(e)
            }
            Suceso::Alerta {
                aliado,
                ficha,
                rival,
            } => {
                if !self.observable(*ficha) || !self.observable(*rival) {
                    return None;
                }
                let (x, r) = (self.nombre_de(*ficha), self.nombre_de(*rival));
                let variantes = if *aliado {
                    vec![
                        format!("{x} ve venir a {r}."),
                        format!("{x} levanta la mano: ahí está {r}."),
                        format!("{x} se detiene. {r} está cerca."),
                    ]
                } else {
                    vec![
                        format!("{x} da la voz: vienen."),
                        format!("{x} señala a {r}. Los defensores se aprestan."),
                        format!("{x} los ve llegar."),
                    ]
                };
                let mut e = self.encuadre(
                    TipoEncuadre::Alerta,
                    ImportanciaEncuadre::Alta,
                    Some(*aliado),
                    vec![usize::from(ficha.0), usize::from(rival.0)],
                    &variantes,
                );
                e.rotulos
                    .extend(self.rotulo(*aliado, &[*ficha], "¡Atentos!"));
                Some(e)
            }
            Suceso::DesenlaceComportamiento {
                aliado,
                tipo,
                desenlace,
            } => {
                let participantes: Vec<IdFicha> = self
                    .m
                    .fichas
                    .iter()
                    .filter(|f| f.aliado == *aliado)
                    .map(|f| f.id)
                    .collect();
                if !self.alguno_observable(&participantes) {
                    return None;
                }
                let variantes = self.desenlace(*aliado, *tipo, *desenlace);
                Some(self.encuadre(
                    TipoEncuadre::Desenlace,
                    ImportanciaEncuadre::Remate,
                    Some(*aliado),
                    vec![],
                    &variantes,
                ))
            }
            Suceso::Duda { ficha } => {
                if !self.observable(*ficha) {
                    return None;
                }
                let x = self.nombre_de(*ficha);
                Some(self.encuadre(
                    TipoEncuadre::Duda,
                    ImportanciaEncuadre::Media,
                    self.m.ficha(*ficha).map(|f| f.aliado),
                    vec![usize::from(ficha.0)],
                    &[
                        format!("{x} duda."),
                        format!("{x} mira hacia atrás."),
                        format!("A {x} le tiembla el arma."),
                    ],
                ))
            }
            Suceso::Quiebre { aliado } => {
                let variantes: Vec<String> = if *aliado {
                    vec![
                        "El grupo se quiebra: cada uno busca la salida.".into(),
                        "Nadie quiere seguir. El grupo retrocede.".into(),
                    ]
                } else {
                    vec![
                        "Los defensores se quiebran y huyen.".into(),
                        "La defensa rompe filas: escapan.".into(),
                        "Se acabó para ellos. Los defensores corren.".into(),
                    ]
                };
                Some(self.encuadre(
                    TipoEncuadre::Quiebre,
                    ImportanciaEncuadre::Remate,
                    Some(*aliado),
                    vec![],
                    &variantes,
                ))
            }
            _ => None,
        }
    }
    fn inicio(
        &self,
        a: &str,
        tipo: TipoComportamiento,
        motivo: MotivoComportamiento,
    ) -> Vec<String> {
        match (tipo, motivo) {
            (TipoComportamiento::Juntos, MotivoComportamiento::PasoCercano { .. }) => vec![
                format!("{a} y los suyos cierran el paso."),
                format!("{a} reúne a los suyos en el paso, hombro con hombro."),
                format!("Los de {a} se plantan juntos en el paso."),
            ],
            (TipoComportamiento::Juntos, _) => vec![
                format!("{a} y los suyos se cierran, espalda con espalda."),
                format!("{a} llama a los suyos: ¡juntos!"),
                format!("Los de {a} se apiñan y esperan."),
            ],
            (TipoComportamiento::Cargar, MotivoComportamiento::Apertura { blanco }) => {
                let b = self.nombre_de(blanco);
                vec![
                    format!("{a} ve a {b} descubierto y se lanza."),
                    format!("{b} quedó sin cobertura: {a} carga."),
                    format!("{a} no lo piensa: va por {b}."),
                ]
            }
            (TipoComportamiento::Cargar, MotivoComportamiento::Orden) => vec![
                format!("¡A la carga! {a} y los suyos rompen la espera."),
                format!("Basta de medirse: {a} manda cargar."),
                format!("{a} da la orden y el grupo se lanza."),
            ],
            (TipoComportamiento::Cargar, MotivoComportamiento::Contracarga { .. }) => vec![
                format!("{a} no espera la carga: sale a su encuentro."),
                format!("Quietos los arrollan. {a} manda salirles al paso."),
                format!("{a} y los suyos responden la carga con otra."),
            ],
            (TipoComportamiento::Cargar, MotivoComportamiento::LineaFinal { .. }) => vec![
                format!("{a} mide al rival y decide no esperar: cargan."),
                format!("Si hay que pelear, mejor golpear primero: {a} manda cargar."),
                format!("{a} y los suyos se preparan para lanzarse."),
            ],
            (TipoComportamiento::Perseguir, _) => vec![
                format!("{a} ve que se van: ¡a por ellos!"),
                format!("{a} y los suyos se lanzan detrás de los que huyen."),
                format!("No hay que dejarlos ir: {a} sale a perseguirlos."),
            ],
            (TipoComportamiento::Cargar, _) => vec![
                format!("{a} y los suyos son más: cargan."),
                format!("Con el número a favor, {a} manda cargar."),
            ],
            (TipoComportamiento::PorElJefe, MotivoComportamiento::Desesperacion { jefe }) => {
                let j = self.nombre_de(jefe);
                vec![
                    format!("Sin otra salida, {a} y los suyos van por {j}."),
                    format!("Todo o nada: {a} busca a {j}."),
                ]
            }
            (TipoComportamiento::PorElJefe, MotivoComportamiento::JefeExpuesto { jefe }) => {
                let j = self.nombre_de(jefe);
                vec![
                    format!("{a} ve un hueco hasta {j}."),
                    format!("{j} quedó expuesto. {a} y los suyos van por él."),
                    format!("Si cae {j}, caen todos. {a} lo sabe."),
                ]
            }
            (TipoComportamiento::Pelear, _) => vec![
                format!("{a} y los suyos ya están encima: se pelea donde se está."),
                format!("Nadie se suelta: {a} y los suyos siguen peleando."),
                format!("Cuerpo a cuerpo, {a} y los suyos buscan el hueco."),
            ],
            (TipoComportamiento::Escoltar, MotivoComportamiento::Liberado { rescatado }) => {
                let r = self.nombre_de(rescatado);
                vec![
                    format!("{a} y los suyos rodean a {r} y buscan la salida."),
                    format!("Con {r} en el medio, {a} se abre camino hacia afuera."),
                    format!("¡Ya lo tienen! Ahora hay que sacar a {r} de ahí."),
                ]
            }
            (TipoComportamiento::Escoltar, MotivoComportamiento::ConElBotin { portador }) => {
                let p = self.nombre_de(portador);
                vec![
                    format!("{p} tiene el botín. {a} y los suyos lo rodean y buscan la salida."),
                    format!("Con {p} y el botín en el medio, {a} se abre camino hacia afuera."),
                    "¡Ya es suyo! Ahora hay que sacarlo de ahí.".to_string(),
                ]
            }
            (t, _) => vec![format!("{a}: {}.", nombre_comportamiento(t))],
        }
    }
    fn desenlace(
        &self,
        aliado: bool,
        tipo: TipoComportamiento,
        d: DesenlaceComportamiento,
    ) -> Vec<String> {
        let jefe = || {
            self.m
                .lider(!aliado)
                .map(|j| self.nombre_de(j))
                .unwrap_or_else(|| "el jefe".into())
        };
        let s = |v: &[&str]| v.iter().map(|x| (*x).to_owned()).collect::<Vec<_>>();
        match d {
            DesenlaceComportamiento::LineaAguanta => {
                s(&["La línea aguanta.", "El paso sigue cerrado."])
            }
            DesenlaceComportamiento::LineaRota => {
                s(&["La línea se rompe.", "Alguien pasa la línea y se deshace."])
            }
            DesenlaceComportamiento::Rodeados => s(&[
                "Los atacan por dos lados.",
                "Llegan por detrás: la línea queda rodeada.",
            ]),
            DesenlaceComportamiento::Rompen => {
                s(&["La carga abre un hueco.", "La carga rompe la defensa."])
            }
            DesenlaceComportamiento::SeEstrellan => {
                s(&["La carga se estrella.", "La carga choca y no pasa."])
            }
            DesenlaceComportamiento::EnElVacio => {
                s(&["La carga da en el vacío.", "La carga no encuentra a nadie."])
            }
            DesenlaceComportamiento::QuedaSolo(f) => {
                let x = self.nombre_de(f);
                vec![
                    format!("{x} queda solo en la carga."),
                    format!("{x} se adelantó demasiado y queda solo."),
                ]
            }
            DesenlaceComportamiento::Salvado => s(&["Lo ponen a salvo.", "Lo sacan del alcance."]),
            DesenlaceComportamiento::LleganTarde => s(&["Llegan tarde.", "No llegan a tiempo."]),
            DesenlaceComportamiento::JefeCae => {
                let j = jefe();
                vec![format!("¡Cae {j}!"), format!("{j} se desploma.")]
            }
            DesenlaceComportamiento::JefeAguanta => {
                let j = jefe();
                vec![
                    format!("{j} aguanta el asalto."),
                    format!("El asalto sobre {j} se disuelve."),
                ]
            }
            DesenlaceComportamiento::Expuestos => s(&[
                "Quedan expuestos y el asalto se deshace.",
                "Rodeados en el asalto, retroceden.",
            ]),
            DesenlaceComportamiento::Agotado => match tipo {
                TipoComportamiento::Cargar => {
                    s(&["La carga pierde el empuje.", "El impulso se agota."])
                }
                TipoComportamiento::Perseguir => {
                    s(&["Los pierden de vista.", "Dejan de perseguirlos."])
                }
                _ => s(&["Se les acaba el empuje.", "No pueden sostenerlo más."]),
            },
        }
    }
}

/// Pasa a minúscula la inicial de una variante, salvo que empiece con un nombre.
fn minuscula_inicial(v: &str, nombre: &str) -> String {
    if v.starts_with(nombre) {
        return v.to_owned();
    }
    let mut c = v.chars();
    match c.next() {
        Some('¡') => v.to_owned(),
        Some(p) => p.to_lowercase().chain(c).collect(),
        None => String::new(),
    }
}
