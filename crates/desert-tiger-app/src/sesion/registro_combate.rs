//! Registro de desarrollo de un encuentro: un bloque de texto por pulso, con
//! el tablero completo y las razones de cada decisión. Es omnisciente: sirve
//! para analizar combates, no para el jugador.
use crate::encuentro::{EncuadreEncuentro, IndicacionVisible};
use desert_tiger_core::encuentros::{
    Celda, ClaseDistraccion, ClaseElemento, Encuentro, FaseComportamiento, Ficha, IdElementoLocal,
    IdFicha, MAX_FALLOS, MotivoComportamiento, Papel, Posicion, Suceso, Traza,
};
use desert_tiger_core::encuentros::{Identidad, Pieza, ResultadoGolpe};
use std::fmt::Write;

type Nombre<'a> = &'a dyn Fn(Identidad) -> String;

/// Letra de una ficha en el mapa: mayúscula para el grupo, minúscula para el rival.
fn letra(f: &Ficha) -> char {
    let base = if f.aliado { b'A' } else { b'a' };
    char::from(base + (f.id.0 % 26) as u8)
}

fn etiqueta(m: &Encuentro, id: IdFicha, nombre: Nombre) -> String {
    m.ficha(id)
        .map(|f| format!("{}:{}", letra(f), nombre(f.identidad)))
        .unwrap_or_else(|| format!("#{}", id.0))
}

/// Cabecera del registro al iniciar el encuentro.
pub(super) fn cabecera(m: &Encuentro, objetivo: &str, nombre: Nombre) -> String {
    let mut s = String::new();
    let _ = writeln!(
        s,
        "# Encuentro contra {objetivo} · {:?} con {:?}",
        m.tipo.terreno, m.tipo.asentamiento
    );
    let _ = writeln!(
        s,
        "Leyenda: A-Z grupo, a-z rival (letra = id), x incapacitado, % muerto, \
         # roca o muro, ~ vacío, . suelo, = paso táctico."
    );
    for paso in &m.contexto.pasos {
        let casillas: Vec<_> = paso
            .casillas
            .iter()
            .map(|p| format!("({},{})", p.x, p.y))
            .collect();
        let _ = writeln!(
            s,
            "Paso {:?}: {} ancho {}",
            paso.id,
            casillas.join(" "),
            paso.ancho
        );
    }
    for f in &m.fichas {
        let _ = writeln!(
            s,
            "  {} #{} {} · {} · ataque {} defensa {}{}",
            letra(f),
            f.id.0,
            nombre(f.identidad),
            if f.aliado { "grupo" } else { "rival" },
            f.ataque,
            f.defensa,
            if m.lider(f.aliado) == Some(f.id) {
                " · líder"
            } else {
                ""
            }
        );
        if let Some(v) = m.vigia(f.id) {
            let _ = writeln!(
                s,
                "    vigía {} · mira hacia {:?}",
                if v.de_ronda() { "de ronda" } else { "fijo" },
                v.mirada
            );
        }
    }
    if m.infiltrandose() {
        let _ = writeln!(
            s,
            "Se entra en silencio: la vigilancia sigue hasta la alarma."
        );
    }
    s.push_str(&mapa(m));
    s
}

/// Mapa omnisciente del nivel donde están las fichas.
fn mapa(m: &Encuentro) -> String {
    let z = m
        .fichas
        .iter()
        .find(|f| !f.salio)
        .map(|f| f.posicion.z)
        .unwrap_or(1);
    let pasos: Vec<Posicion> = m
        .contexto
        .pasos
        .iter()
        .flat_map(|p| p.casillas.iter().copied())
        .collect();
    let mut s = String::new();
    let decenas: String = (0..m.ancho)
        .map(|x| char::from(b'0' + (x / 10 % 10) as u8))
        .collect();
    let unidades: String = (0..m.ancho)
        .map(|x| char::from(b'0' + (x % 10) as u8))
        .collect();
    let _ = writeln!(s, "    {decenas}\n    {unidades}");
    for y in 0..m.alto {
        let fila: String = (0..m.ancho)
            .map(|x| {
                let p = Posicion { x, y, z };
                let ficha = m
                    .fichas
                    .iter()
                    .filter(|f| !f.salio && f.transportado_por.is_none() && f.posicion == p)
                    .max_by_key(|f| f.puede_actuar());
                if let Some(f) = ficha {
                    return if f.golpes >= 3 {
                        '%'
                    } else if f.golpes == 2 {
                        'x'
                    } else {
                        letra(f)
                    };
                }
                let encima = m.terreno(p);
                let debajo = z
                    .checked_sub(1)
                    .and_then(|zz| m.terreno(Posicion { z: zz, ..p }));
                match (encima, debajo) {
                    (Some(Celda::Muro | Celda::Solido(_)), _) => '#',
                    (Some(Celda::Agua(_)), _) => '≈',
                    // Sin suelo debajo: vacío.
                    (_, Some(Celda::Vacio | Celda::Aire)) | (Some(Celda::Vacio), _) => '~',
                    _ if pasos.contains(&p) => '=',
                    _ => '.',
                }
            })
            .collect();
        let _ = writeln!(s, "{y:>3} {fila}");
    }
    s
}

fn papel(m: &Encuentro, p: Papel, nombre: Nombre) -> String {
    let e = |id| etiqueta(m, id, nombre);
    match p {
        Papel::Portador(c) => format!("Portador de {}", e(c)),
        Papel::Linea(q) => format!("Línea en ({},{})", q.x, q.y),
        Papel::Carga { blanco, impulso } => format!(
            "Carga sobre {}{}",
            e(blanco),
            if impulso { " (con impulso)" } else { "" }
        ),
        Papel::Asalto { jefe } => format!("Asalto a {}", e(jefe)),
        otro => format!("{otro:?}"),
    }
}

fn motivo(m: &Encuentro, mo: MotivoComportamiento, nombre: Nombre) -> String {
    let e = |id| etiqueta(m, id, nombre);
    match mo {
        MotivoComportamiento::PasoCercano {
            paso,
            propios,
            rivales,
        } => format!("paso {paso:?}, {propios} contra {rivales}"),
        MotivoComportamiento::Apertura { blanco } => format!("apertura sobre {}", e(blanco)),
        MotivoComportamiento::Superioridad { propios, rivales } => {
            format!("superioridad {propios} contra {rivales}")
        }
        MotivoComportamiento::Cerrarse { propios, rivales } => {
            format!("se cierran, {propios} contra {rivales}")
        }
        MotivoComportamiento::Orden => "orden del jugador".into(),
        MotivoComportamiento::EnFuga => "el rival huye o se retira".into(),
        MotivoComportamiento::Trabados { propios, rivales } => {
            format!("trabados, {propios} contra {rivales}")
        }
        MotivoComportamiento::JefeExpuesto { jefe } => format!("jefe expuesto {}", e(jefe)),
        MotivoComportamiento::Desesperacion { jefe } => format!("desesperación, jefe {}", e(jefe)),
        MotivoComportamiento::Contracarga { propios, rivales } => {
            format!("contracarga, {propios} contra {rivales}")
        }
        MotivoComportamiento::LineaFinal { valor } => format!("línea final {valor}"),
        MotivoComportamiento::Liberado { rescatado } => format!("{} liberado", e(rescatado)),
        MotivoComportamiento::ConElBotin { portador } => format!("{} lleva el botín", e(portador)),
    }
}

/// El tipo de cerradura de la puerta, para el registro.
fn cerradura(m: &Encuentro, elemento: IdElementoLocal) -> String {
    m.elementos
        .iter()
        .find(|el| el.id == elemento)
        .and_then(|el| match &el.clase {
            ClaseElemento::PuertaManual {
                cerradura: Some(c), ..
            } => Some(format!(" ({})", c.tipo.nombre())),
            _ => None,
        })
        .unwrap_or_default()
}

fn bando(aliado: bool) -> &'static str {
    if aliado { "Grupo" } else { "Banda" }
}

/// Bloque del último pulso. `antes` es la instantánea previa al pulso.
pub(super) fn pulso(
    m: &Encuentro,
    antes: &[Ficha],
    encuadre: Option<&EncuadreEncuentro>,
    nombre: Nombre,
) -> String {
    let e = |id| etiqueta(m, id, nombre);
    let mut s = String::new();
    let _ = writeln!(s, "\n── Pulso {} ──", m.pulso);
    s.push_str(&mapa(m));
    // Decisiones.
    for t in &m.traza {
        if let Traza::Decision {
            aliado,
            momento,
            vigente,
            evaluados,
            elegido,
            nuevo,
        } = t
        {
            let _ = writeln!(
                s,
                "Decisión {} ({momento}; vigente {}):",
                bando(*aliado),
                vigente
                    .map(|v| format!("{v:?}"))
                    .unwrap_or("ninguno".into())
            );
            for (tipo, r) in evaluados {
                match r {
                    Ok(mo) => {
                        let _ = writeln!(s, "  ✓ {tipo:?}: {}", motivo(m, *mo, nombre));
                    }
                    Err(razon) => {
                        let _ = writeln!(s, "  ✗ {tipo:?}: {razon}");
                    }
                }
            }
            let _ = writeln!(
                s,
                "  → {} {elegido:?}",
                if *nuevo { "inicia" } else { "conserva" }
            );
        }
    }
    // Comportamientos de combate vigentes.
    for aliado in [true, false] {
        if let Some(b) = m.combate_vigente(aliado) {
            let _ = writeln!(
                s,
                "{} {:?} · {} · combustible {}{}{} · motivo {}",
                bando(aliado),
                b.tipo,
                match b.fase {
                    FaseComportamiento::Tension => "tensión",
                    FaseComportamiento::Choque => "choque",
                    FaseComportamiento::Unica => "única",
                },
                b.combustible.unwrap_or(0),
                m.etapa_carga(b)
                    .map(|e| format!(" · {e:?}"))
                    .unwrap_or_default(),
                b.frente
                    .map(|f| format!(
                        " · frente ({},{}) rumbo {:?}",
                        f.ancla.x, f.ancla.y, f.rumbo
                    ))
                    .unwrap_or_default(),
                b.motivo
                    .map(|mo| motivo(m, mo, nombre))
                    .unwrap_or_else(|| "-".into())
            );
        }
    }
    // Fichas: estado, papel y propuesta.
    let propuestas: Vec<(IdFicha, Papel, &str)> = m
        .traza
        .iter()
        .filter_map(|t| match t {
            Traza::Propuesta {
                ficha,
                papel,
                intento,
            } => Some((*ficha, *papel, intento.as_str())),
            _ => None,
        })
        .collect();
    for (a, f) in antes.iter().zip(&m.fichas) {
        if a.salio {
            continue;
        }
        let estado = if f.golpes >= 3 {
            "muerto".to_owned()
        } else if f.golpes == 2 {
            "incapacitado".to_owned()
        } else {
            format!("golpes {}", f.golpes)
        };
        let mut extra = vec![];
        if m.huyendo(f.id) {
            extra.push("huye".to_owned());
        }
        if f.salio {
            extra.push("salió".to_owned());
        }
        if let Some(t) = f.transportado_por {
            extra.push(format!("llevado por {}", e(t)));
        }
        let tipo = m
            .direccion(f.id)
            .and_then(|d| m.comportamiento(d.id))
            .map(|b| format!("{:?}", b.tipo));
        let propuesta = propuestas
            .iter()
            .find(|(id, _, _)| *id == f.id)
            .map(|(_, p, i)| {
                format!(
                    " · {} / {} → {i}",
                    tipo.as_deref().unwrap_or("?"),
                    papel(m, *p, nombre)
                )
            })
            .unwrap_or_default();
        let movido = if a.posicion != f.posicion {
            format!(
                " (desde {},{},{})",
                a.posicion.x, a.posicion.y, a.posicion.z
            )
        } else {
            String::new()
        };
        let _ = writeln!(
            s,
            "  {} ({},{},{}){movido} {estado}{}{propuesta}",
            e(f.id),
            f.posicion.x,
            f.posicion.y,
            f.posicion.z,
            if extra.is_empty() {
                String::new()
            } else {
                format!(" [{}]", extra.join(", "))
            }
        );
    }
    // Golpes y temple.
    for t in &m.traza {
        match t {
            Traza::Golpe {
                atacante,
                blanco,
                dado,
                margen,
                companeros,
                reaccion,
                desprevenido,
                forma,
                proteccion,
                salvaciones,
                distancia,
                cobertura,
                resultado,
            } => {
                let _ = writeln!(
                    s,
                    "{} {} → {}{}{} con {}{}{}: d20 {dado}, margen {margen:+}{}{}{}{} · {resultado}",
                    if distancia.is_some() { "Tiro" } else { "Golpe" },
                    e(*atacante),
                    e(*blanco),
                    if *reaccion { " (reacción)" } else { "" },
                    if *desprevenido { " (desprevenido)" } else { "" },
                    forma.medio.clave().unwrap_or("las manos"),
                    distancia.map_or(String::new(), |d| format!(" a {d} casillas")),
                    if forma.al_escudo { ", al escudo" } else { "" },
                    match cobertura {
                        desert_tiger_core::encuentros::Cobertura::Ninguna => "",
                        desert_tiger_core::encuentros::Cobertura::Mueble =>
                            ", cubierto por un mueble +3",
                        desert_tiger_core::encuentros::Cobertura::Aspillera =>
                            ", cubierto por la aspillera +6",
                    },
                    if *companeros > 0 {
                        format!(", con compañeros al lado +{companeros}")
                    } else {
                        String::new()
                    },
                    if *proteccion > 0 {
                        format!(", armadura +{proteccion}")
                    } else {
                        String::new()
                    },
                    if *salvaciones > 0 {
                        format!(", {salvaciones} salvación(es)")
                    } else {
                        String::new()
                    }
                );
            }
            Traza::Desvio {
                tirador,
                blanco,
                companero,
                dado,
                hiere,
            } => {
                let _ = writeln!(
                    s,
                    "Desvío {} → {} (desde {}): d20 {dado} · {}",
                    e(*tirador),
                    e(*companero),
                    e(*blanco),
                    if *hiere { "hiere" } else { "no hiere" }
                );
            }
            Traza::Temple {
                ficha,
                hecho,
                umbral,
                dado,
                supera,
            } => {
                let _ = writeln!(
                    s,
                    "Temple {} por {hecho}: d20 {dado} contra {umbral} · {}",
                    e(*ficha),
                    if *supera { "aguanta" } else { "duda" }
                );
            }
            _ => {}
        }
    }
    // Sucesos con peso narrativo.
    for su in &m.sucesos {
        let linea = match su {
            Suceso::ComportamientoIniciado {
                aliado,
                tipo,
                motivo: mo,
                respuesta,
                ..
            } => Some(format!(
                "{} inicia {tipo:?} por {}{}",
                bando(*aliado),
                motivo(m, *mo, nombre),
                if *respuesta { " (respuesta)" } else { "" }
            )),
            Suceso::Acometida {
                aliado,
                participantes,
                valor,
                contracarga,
            } => Some(format!(
                "{} se lanza a la {} (valor {}): {}",
                bando(*aliado),
                if *contracarga { "contracarga" } else { "carga" },
                valor.map_or("—".into(), |v| v.to_string()),
                participantes
                    .iter()
                    .map(|f| etiqueta(m, *f, nombre))
                    .collect::<Vec<_>>()
                    .join(", ")
            )),
            Suceso::FaseComportamiento { aliado, tipo, fase } => {
                Some(format!("{} {tipo:?} pasa a {fase:?}", bando(*aliado)))
            }
            Suceso::DesenlaceComportamiento {
                aliado,
                tipo,
                desenlace,
            } => Some(format!(
                "{} {tipo:?} termina: {desenlace:?}",
                bando(*aliado)
            )),
            Suceso::Cede {
                ficha,
                por,
                desde,
                hasta,
            } => Some(format!(
                "{} cede ante {}: ({},{}) → ({},{})",
                e(*ficha),
                e(*por),
                desde.x,
                desde.y,
                hasta.x,
                hasta.y
            )),
            Suceso::Herida { atacante, blanco } => {
                Some(format!("{} hiere a {}", e(*atacante), e(*blanco)))
            }
            Suceso::Golpe {
                atacante,
                blanco,
                resultado: resultado @ (ResultadoGolpe::EscudoDanado | ResultadoGolpe::EscudoRoto),
                ..
            } => Some(format!(
                "{} {} el escudo de {}",
                e(*atacante),
                if *resultado == ResultadoGolpe::EscudoRoto {
                    "rompe"
                } else {
                    "daña"
                },
                e(*blanco)
            )),
            Suceso::Salvado {
                ficha,
                por,
                pieza,
                medio,
            } => Some(format!(
                "{} se salva del {} de {} por {}",
                e(*ficha),
                if matches!(medio, desert_tiger_core::encuentros::Medio::Tiro(_)) {
                    "tiro"
                } else {
                    "golpe"
                },
                e(*por),
                match pieza {
                    Pieza::Casco(c) => c.clave(),
                    Pieza::Escudo(x) => x.clave(),
                }
            )),
            Suceso::Duda { ficha } => Some(format!("{} duda", e(*ficha))),
            Suceso::Quiebre { aliado } => Some(format!("QUIEBRE {}", bando(*aliado))),
            Suceso::Alerta {
                aliado,
                ficha,
                rival,
            } => Some(format!(
                "ALERTA {}: {} ve a {}",
                bando(*aliado),
                e(*ficha),
                e(*rival)
            )),
            Suceso::Huyo { ficha } => Some(format!("{} huye del tablero", e(*ficha))),
            Suceso::Trepa {
                ficha,
                desde,
                hasta,
            } => Some(format!(
                "{} trepa ({},{},{}) → ({},{},{})",
                e(*ficha),
                desde.x,
                desde.y,
                desde.z,
                hasta.x,
                hasta.y,
                hasta.z
            )),
            Suceso::Salto {
                ficha,
                desde,
                hasta,
            } => Some(format!(
                "{} salta ({},{},{}) → ({},{},{})",
                e(*ficha),
                desde.x,
                desde.y,
                desde.z,
                hasta.x,
                hasta.y,
                hasta.z
            )),
            Suceso::Agarrado { ficha, en } => Some(format!(
                "{} se agarra de la pared en ({},{},{})",
                e(*ficha),
                en.x,
                en.y,
                en.z
            )),
            Suceso::Caida {
                ficha,
                desde,
                hasta,
                dano,
            } => Some(format!(
                "{} se cae ({},{},{}) → ({},{},{}){}",
                e(*ficha),
                desde.x,
                desde.y,
                desde.z,
                hasta.x,
                hasta.y,
                hasta.z,
                if *dano { " y se hiere" } else { "" }
            )),
            Suceso::Derribado { ficha, en } => Some(format!(
                "{} queda derribado en ({},{},{})",
                e(*ficha),
                en.x,
                en.y,
                en.z
            )),
            Suceso::Recogido { ficha, por } => Some(format!("{} recoge a {}", e(*por), e(*ficha))),
            Suceso::Soltado { ficha, por } => {
                Some(format!("{} deja en el suelo a {}", e(*por), e(*ficha)))
            }
            Suceso::Liberado { ficha, por } => Some(format!("{} libera a {}", e(*por), e(*ficha))),
            Suceso::ObjetoRecogido { por } => Some(format!("{} toma el objeto", e(*por))),
            Suceso::PuertaCambiada { por, estado, .. } => {
                Some(format!("{} deja la puerta {estado:?}", e(*por)))
            }
            // Los caminos de infiltración (contrato 20, §11.11).
            Suceso::Ventana {
                ficha,
                desde,
                hasta,
            } => Some(format!(
                "{} pasa por la ventana ({},{},{}) → ({},{},{})",
                e(*ficha),
                desde.x,
                desde.y,
                desde.z,
                hasta.x,
                hasta.y,
                hasta.z
            )),
            Suceso::CerraduraForzada { ficha, elemento } => Some(format!(
                "{} forzó la puerta{}",
                e(*ficha),
                cerradura(m, *elemento)
            )),
            Suceso::CerraduraResiste { ficha, elemento } => Some(format!(
                "{} fuerza la puerta{}: no cede, {} de {MAX_FALLOS}",
                e(*ficha),
                cerradura(m, *elemento),
                m.ficha(*ficha).map_or(0, |f| f.fallos_forzando)
            )),
            Suceso::GolpeAPuerta {
                ficha,
                elemento,
                derribada: true,
            } => Some(format!(
                "{} derribó la puerta{}",
                e(*ficha),
                cerradura(m, *elemento)
            )),
            Suceso::GolpeAPuerta {
                ficha, elemento, ..
            } => Some(format!(
                "{} golpea la puerta{}: no cede, {} de {MAX_FALLOS}",
                e(*ficha),
                cerradura(m, *elemento),
                m.ficha(*ficha).map_or(0, |f| f.fallos_derribando)
            )),
            Suceso::Oye { guardia, ruido } => Some(format!(
                "{} oye algo en ({},{}) y va a mirar",
                e(*guardia),
                ruido.x,
                ruido.y
            )),
            Suceso::Distraccion { guardia, clase } => Some(match clase {
                ClaseDistraccion::Mira => format!("{} se distrae mirando a otro lado", e(*guardia)),
                ClaseDistraccion::SeAparta => format!("{} se aparta de su puesto", e(*guardia)),
            }),
            Suceso::CambioPlan {
                aliado,
                desde,
                hacia,
                origen,
            } => Some(format!(
                "{} pasa de {desde:?} a {hacia:?} ({origen:?})",
                bando(*aliado)
            )),
            Suceso::Eleccion { situacion, opcion } => {
                let quien = if m.jugador_decide() {
                    "El jugador"
                } else {
                    "Con el jugador caído, el grupo"
                };
                Some(format!("{quien} elige {opcion:?} ante {situacion:?}"))
            }
            Suceso::Orientarse { ficha } => {
                Some(format!("{} busca dónde están los rivales", e(*ficha)))
            }
            Suceso::Choque { guardia, intruso } => Some(format!(
                "CHOQUE: {} tropieza con {}",
                e(*guardia),
                e(*intruso)
            )),
            Suceso::Alarma { guardia, intruso } => Some(format!(
                "ALARMA: {} descubre a {}",
                e(*guardia),
                e(*intruso)
            )),
            Suceso::Pisada {
                ficha,
                guardia,
                oida,
            } => Some(format!(
                "PISADA: {} pasa pegado a {}: {}",
                e(*ficha),
                e(*guardia),
                if *oida { "la oye" } else { "no la oye" }
            )),
            Suceso::Grito { guardia, oyentes } => Some(format!(
                "GRITO: {} grita; se enteran {}",
                e(*guardia),
                oyentes.iter().map(|o| e(*o)).collect::<Vec<_>>().join(", ")
            )),
            _ => None,
        };
        if let Some(l) = linea {
            let _ = writeln!(s, "* {l}");
        }
    }
    for (a, f) in antes.iter().zip(&m.fichas) {
        if a.golpes < 2 && f.golpes >= 2 {
            let _ = writeln!(s, "* {} cae", e(f.id));
        }
    }
    if let Some(en) = encuadre {
        let _ = writeln!(
            s,
            "Encuadre [{:?} · {:?}]: {} (foco {:?})",
            en.importancia,
            en.tipo,
            en.texto(),
            en.foco
        );
        for r in &en.rotulos {
            let _ = writeln!(
                s,
                "  rótulo {} «{}» en ({},{})",
                bando(r.aliado),
                r.texto,
                r.x,
                r.y
            );
        }
        if !en.indicaciones.is_empty() {
            let marcas: Vec<String> = en
                .indicaciones
                .iter()
                .map(|i| match i {
                    IndicacionVisible::Flecha { clase, ruta } => format!(
                        "{clase:?} {}",
                        ruta.iter()
                            .map(|p| format!("({},{})", p.0, p.1))
                            .collect::<Vec<_>>()
                            .join("→")
                    ),
                    IndicacionVisible::Casilla { clase, en } => {
                        format!("{clase:?} [{},{}]", en.0, en.1)
                    }
                })
                .collect();
            let _ = writeln!(s, "  indicaciones: {}", marcas.join(", "));
        }
    }
    let plan = |aliado| {
        m.plan_activo(aliado).map_or("ninguno".to_owned(), |p| {
            if p.consignas.is_empty() {
                format!("{:?}", p.tipo)
            } else {
                format!("{:?} {:?}", p.tipo, p.consignas)
            }
        })
    };
    let _ = writeln!(s, "Planes: Grupo {} · Banda {}", plan(true), plan(false));
    // El camino de infiltración del plan: el elegido, con su palabra, y los
    // descartados.
    if let Some(p) = m.plan_activo(true)
        && (p.ingreso.elegido.is_some() || !p.ingreso.descartados.is_empty())
    {
        let nombre_camino = |id| m.camino(id).map_or("?".to_owned(), |c| c.nombre.clone());
        let mut linea = match p.ingreso.elegido.and_then(|id| m.camino(id)) {
            Some(c) => format!("Camino: va a {} ({})", c.nombre, c.vigilancia.palabra()),
            None => "Camino: ninguno".to_owned(),
        };
        if let Some(a) = p.ingreso.abre {
            linea.push_str(&format!(" · abre {}", e(a)));
        }
        if !p.ingreso.descartados.is_empty() {
            let d: Vec<String> = p
                .ingreso
                .descartados
                .iter()
                .map(|id| nombre_camino(*id))
                .collect();
            linea.push_str(&format!(" · descartados: {}", d.join(", ")));
        }
        let _ = writeln!(s, "{linea}");
    }
    if let Some(o) = m.oportunidad() {
        let _ = writeln!(
            s,
            "DECISIÓN pendiente: {:?} · opciones {:?}",
            o.situacion, o.opciones
        );
    }
    if let Some(d) = m.desenlace {
        let _ = writeln!(s, "FIN: {d:?} · rival disperso {}", m.rival_disperso);
    }
    s
}

/// La preparación antes del combate, después de la cabecera (contrato 21):
/// las tiradas del espía y lo elegido.
pub(super) fn preparacion(
    r: Option<&desert_tiger_core::encuentros::preparacion::Reconocimiento>,
    eleccion: &desert_tiger_core::encuentros::preparacion::Eleccion,
    llegada: Option<desert_tiger_core::encuentros::preparacion::Llegada>,
) -> String {
    let mut s = String::from("Preparación:\n");
    match r {
        None => s.push_str("  sin espía\n"),
        Some(r) => {
            let _ = writeln!(s, "  espía #{}", r.espia.0);
            for t in &r.tiradas {
                let _ = writeln!(
                    s,
                    "  {:?}: {} + {} {}",
                    t.dato,
                    t.dado,
                    t.bono,
                    if t.logrado { "logrado" } else { "fallado" }
                );
            }
            let _ = writeln!(
                s,
                "  sin alarma con: {:?}; hora propuesta: {:?}",
                r.sin_alarma, r.hora_propuesta
            );
        }
    }
    let _ = writeln!(s, "  elegido: {eleccion:?}");
    if let Some(l) = llegada {
        let _ = writeln!(
            s,
            "  llegada: {l:?} · {}",
            if l.con_alarma() {
                "con alarma"
            } else {
                "sin alarma"
            }
        );
    }
    s
}
