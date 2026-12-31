use super::*;
use desert_tiger_core::{LoteOperaciones, OperacionMundo};
fn nueva() -> Partida {
    let c = crate::cargar_contenido(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/base"),
    )
    .unwrap();
    Partida::nueva(&c, ConfiguracionPartida { semilla: Some(8) }).unwrap()
}
fn relatos(p: &mut Partida, opcion: usize) {
    for _ in 0..100 {
        let i = match p.vista() {
            VistaSesion::PresentandoEvento(v) => {
                IntencionFrontend::ContinuarEvento { presentacion: v.id }
            }
            VistaSesion::EsperandoDecisionEvento(v) => IntencionFrontend::ResponderEvento {
                presentacion: v.id,
                opcion: v.opciones[opcion].id,
            },
            VistaSesion::ProcesandoCierre { token } => IntencionFrontend::ContinuarCierre { token },
            VistaSesion::Fatal(f) => panic!("{}", f.mensaje),
            _ => return,
        };
        p.procesar(i).unwrap();
    }
    panic!("relato sin terminar")
}
fn llegada(p: &mut Partida, opcion: usize) {
    let ciudad = p.contenido.claves().lugar_por_clave("zarabad").unwrap();
    p.mundo.trasladar(p.mundo.actor_jugador(), ciudad).unwrap();
    p.abrir_eventos(
        p.contexto_sesion(ClasePunto::Disponible),
        eventos_partida::Continuacion::Disponible,
    )
    .unwrap();
    relatos(p, opcion);
}
fn esperar_dia(p: &mut Partida) {
    if matches!(p.vista(), VistaSesion::Disponible(_)) {
        p.procesar(IntencionFrontend::ComenzarCampamento).unwrap();
        relatos(p, 0);
    }
    // Después de una escena se vuelve al campamento.
    if let VistaSesion::Acampando(c) = p.vista() {
        p.procesar(IntencionFrontend::EsperarOrdenes { campamento: c.id })
            .unwrap();
    }
    let VistaSesion::EsperandoOrdenes(e) = p.vista() else {
        panic!()
    };
    p.procesar(IntencionFrontend::AvanzarEspera {
        espera: e.id,
        intervalo: e.intervalo,
    })
    .unwrap();
    relatos(p, 0);
}
#[test]
fn apertura_pruebas_naufragio_introduce_y_recluta_bandido_una_sola_vez() {
    let mut p = nueva();
    let bandido = p.contenido.claves().actor_por_clave("bandido").unwrap();
    assert!(!p.mundo.grupo().contiene(bandido));
    assert_eq!(p.mundo.grupo().integrantes().len(), 1);
    assert!(
        matches!(p.vista(),VistaSesion::PresentandoEvento(v) if v.evento=="naufragio_y_bandido")
    );
    let fecha = p.mundo.fecha();
    let mut externo = false;
    let mut incorporado = false;
    for _ in 0..30 {
        let VistaSesion::PresentandoEvento(v) = p.vista() else {
            break;
        };
        if v.hablante == Some(bandido) {
            if p.mundo.grupo().contiene(bandido) {
                incorporado = true;
            } else {
                externo = true;
            }
        }
        p.procesar(IntencionFrontend::ContinuarEvento { presentacion: v.id })
            .unwrap();
    }
    assert!(externo && incorporado);
    let rey = p.contenido.claves().actor_por_clave("zahrim").unwrap();
    let silueta = p.presentacion_actor(rey).unwrap();
    assert!(
        silueta
            .retrato
            .base()
            .celdas()
            .iter()
            .any(|c| c.glifo != ' ')
    );
    assert_eq!(p.mundo.fecha(), fecha);
    assert!(p.mundo.grupo().contiene(bandido));
    let ciudad = p.contenido.claves().lugar_por_clave("zarabad").unwrap();
    assert!(
        acciones::destinos_seleccionables_jugador(&p.mundo)
            .unwrap()
            .contains(&ciudad)
    );
    let grupo = p.mundo.grupo().integrantes().to_vec();
    p.abrir_eventos(
        p.contexto_sesion(ClasePunto::Disponible),
        eventos_partida::Continuacion::Disponible,
    )
    .unwrap();
    relatos(&mut p, 0);
    assert_eq!(p.mundo.grupo().integrantes(), grupo);
}
#[test]
fn apertura_pruebas_venta_servicio_y_permiso_de_tierra_sin_declarar_libertad() {
    let mut p = nueva();
    relatos(&mut p, 0);
    // Sin Farid preso no hay batalla en el mar: el servicio llega al final.
    let farid = p.contenido.claves().actor_por_clave("farid").unwrap();
    p.mundo
        .aplicar_lote(LoteOperaciones::uno(OperacionMundo::Liberar {
            actor: farid,
            escapa: true,
        }))
        .unwrap();
    llegada(&mut p, 0);
    assert!(p.mundo_visible.colectivo.is_some());
    assert_eq!(p.mundo_visible.acciones, vec![AccionDisponible::Acampar]);
    assert_eq!(p.mundo.grupo().integrantes().len(), 1);
    for k in ["principe_perdido", "sirviente"] {
        assert!(es_esclavo(
            &p,
            p.contenido.claves().actor_por_clave(k).unwrap()
        ));
    }
    for dia in 1..=14 {
        esperar_dia(&mut p);
        // El segundo día es «El banco»: al terminar, el tiempo no sigue solo.
        assert!(dia != 2 || matches!(p.vista(), VistaSesion::Acampando(_)));
    }
    assert!(matches!(p.vista(), VistaSesion::Disponible(_)));
    assert!(p.mundo_visible.colectivo.is_none());
    assert_eq!(
        p.mundo.ubicacion_grupo(),
        p.contenido.claves().lugar_por_clave("zarabad").unwrap()
    );
    assert!(es_esclavo(&p, p.mundo.actor_jugador()));
}
#[test]
fn apertura_pruebas_advertencia_permite_evitar_venta() {
    let mut p = nueva();
    relatos(&mut p, 0);
    llegada(&mut p, 1);
    assert!(p.mundo_visible.colectivo.is_none());
    assert!(!es_esclavo(&p, p.mundo.actor_jugador()));
    assert!(
        !p.mundo
            .grupo()
            .contiene(p.contenido.claves().actor_por_clave("bandido").unwrap())
    );
    assert!(
        p.mundo_visible
            .acciones
            .iter()
            .any(|a| matches!(a, AccionDisponible::Viajar { .. }))
    );
}
#[test]
fn apertura_pruebas_duracion_del_servicio_se_cuenta_desde_una_llegada_tardia() {
    let mut p = nueva();
    relatos(&mut p, 0);
    p.mundo.avanzar_fecha(Duracion::desde_dias(400)).unwrap();
    llegada(&mut p, 0);
    let fecha = p.mundo.fecha();
    for _ in 0..14 {
        esperar_dia(&mut p);
    }
    assert_eq!(
        p.mundo.fecha(),
        fecha.sumar(Duracion::desde_dias(14)).unwrap()
    );
    assert!(p.mundo_visible.colectivo.is_none());
}
#[test]
fn apertura_pruebas_reclutamiento_revierte_el_lote_y_no_duplica_companeros() {
    let mut p = nueva();
    let bandido = p.contenido.claves().actor_por_clave("bandido").unwrap();
    let antes = p.mundo.clone();
    assert!(
        p.mundo
            .aplicar_lote(
                LoteOperaciones::nuevo(vec![
                    OperacionMundo::IncorporarCompanero {
                        actor: bandido,
                        lider: p.mundo.actor_jugador()
                    },
                    OperacionMundo::IncorporarCompanero {
                        actor: desert_tiger_core::IdActor::desde_posicion(999).unwrap(),
                        lider: p.mundo.actor_jugador()
                    }
                ])
                .unwrap()
            )
            .is_err()
    );
    assert_eq!(p.mundo, antes);
    for _ in 0..2 {
        p.mundo
            .aplicar_lote(LoteOperaciones::uno(OperacionMundo::IncorporarCompanero {
                actor: bandido,
                lider: p.mundo.actor_jugador(),
            }))
            .unwrap();
    }
    assert_eq!(
        p.mundo
            .grupo()
            .integrantes()
            .iter()
            .filter(|&&a| a == bandido)
            .count(),
        1
    );
}

#[test]
fn orientacion_inicial_nombres_conocimientos_y_enlace_maritimo() {
    let mut p = nueva();
    relatos(&mut p, 0);
    let claves = p.contenido.claves();
    for (clave, nombre, lugares) in [
        ("bandido", "Rashak", &["shahraz", "zarabad"][..]),
        ("sirviente", "Nadin", &["ur_eshan"][..]),
        ("principe_perdido", "Ashur", &["ur_eshan"][..]),
    ] {
        let actor = claves.actor_por_clave(clave).unwrap();
        assert_eq!(
            p.contenido.presentacion().actor(actor).unwrap().nombre(),
            nombre
        );
        assert_eq!(
            p.mundo.lugares_conocidos(actor).unwrap(),
            lugares
                .iter()
                .map(|l| claves.lugar_por_clave(l).unwrap())
                .collect::<Vec<_>>()
                .as_slice()
        );
    }
    let ciudad = claves.lugar_por_clave("zarabad").unwrap();
    let mar = claves.lugar_por_clave("mar_del_viento").unwrap();
    assert!(p.mundo.lugares_conectados(ciudad).unwrap().contains(&mar));
    assert!(p.mundo.lugares_conectados(mar).unwrap().contains(&ciudad));
    assert!(
        p.mundo
            .lugares_conectados(mar)
            .unwrap()
            .contains(&claves.lugar_por_clave("shahraz").unwrap())
    );
}

fn es_esclavo(p: &Partida, actor: desert_tiger_core::IdActor) -> bool {
    p.mundo.relaciones().iter().any(|r| {
        r.tipo() == desert_tiger_core::TipoRelacion::EsclavoDe
            && r.origen() == desert_tiger_core::ExtremoRelacion::Actor(actor)
            && r.destino()
                == desert_tiger_core::ExtremoRelacion::Actor(
                    p.contenido.claves().actor_por_clave("zahrim").unwrap(),
                )
    })
}

#[test]
fn dialogos_encadenan_momentos_y_rechazan_confirmaciones_vencidas() {
    let mut p = nueva();
    relatos(&mut p, 0);
    let ciudad = p.contenido.claves().lugar_por_clave("zarabad").unwrap();
    p.mundo.trasladar(p.mundo.actor_jugador(), ciudad).unwrap();
    p.abrir_eventos(
        p.contexto_sesion(ClasePunto::Disponible),
        eventos_partida::Continuacion::Disponible,
    )
    .unwrap();
    let VistaSesion::PresentandoEvento(primero) = p.vista() else {
        panic!("se esperaba narración")
    };
    assert_eq!(primero.total_momentos, 3);
    assert!(primero.hablante.is_none() && primero.opciones.is_empty());
    p.procesar(IntencionFrontend::ContinuarEvento {
        presentacion: primero.id,
    })
    .unwrap();
    let VistaSesion::PresentandoEvento(dialogo) = p.vista() else {
        panic!("se esperaba diálogo")
    };
    assert_eq!(
        dialogo.hablante,
        p.contenido.claves().actor_por_clave("sirviente")
    );
    assert_eq!(dialogo.momento, 1);
    assert!(dialogo.opciones.is_empty());
    assert!(
        p.procesar(IntencionFrontend::ContinuarEvento {
            presentacion: primero.id
        })
        .is_err()
    );
    let VistaSesion::PresentandoEvento(vigente) = p.vista() else {
        panic!()
    };
    assert_eq!(vigente.id, dialogo.id);
    p.procesar(IntencionFrontend::ContinuarEvento {
        presentacion: dialogo.id,
    })
    .unwrap();
    let VistaSesion::EsperandoDecisionEvento(final_) = p.vista() else {
        panic!("se esperaba decisión final")
    };
    assert!(final_.hablante.is_none());
    assert_eq!(final_.momento, 2);
    assert_eq!(final_.opciones.len(), 2);
    p.procesar(IntencionFrontend::ResponderEvento {
        presentacion: final_.id,
        opcion: final_.opciones[1].id,
    })
    .unwrap();
    relatos(&mut p, 0);
    assert!(!es_esclavo(&p, p.mundo.actor_jugador()));
}
/// La apertura es de Ashur; si el jugador es otro, le pasa a Ashur igual y la
/// partida sigue andando.
#[test]
fn apertura_pruebas_se_puede_jugar_con_otro() {
    for (n, k) in ["sirviente", "bandido", "samir", "zulema", "zahrim", "cazador"]
        .into_iter()
        .enumerate()
    {
        let dir = std::env::temp_dir().join(format!("dt-otro-{}-{k}", std::process::id()));
        eventos_pruebas::copiar(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/base"),
            &dir,
        );
        let world = dir.join("world.ron");
        let texto = std::fs::read_to_string(&world).unwrap().replace(
            "actor_jugador: \"principe_perdido\"",
            &format!("actor_jugador: \"{k}\""),
        );
        let i = texto.find("companeros_iniciales: [").unwrap() + 23;
        let f = i + texto[i..].find(']').unwrap();
        std::fs::write(&world, format!("{}{}", &texto[..i], &texto[f..])).unwrap();
        let c = crate::cargar_contenido(&dir).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        let semilla = Some(8 + n as u64);
        let mut p = Partida::nueva(&c, ConfiguracionPartida { semilla }).unwrap();
        let ashur = c.claves().actor_por_clave("principe_perdido").unwrap();
        assert_ne!(p.mundo.actor_jugador(), ashur);
        relatos(&mut p, 0);
        for _ in 0..60 {
            if !matches!(p.vista(), VistaSesion::Disponible(_)) {
                break;
            }
            if p.procesar(IntencionFrontend::ComenzarCampamento).is_err() {
                break;
            }
            relatos(&mut p, 0);
            if let VistaSesion::Acampando(v) = p.vista() {
                p.procesar(IntencionFrontend::AbandonarCampamento { campamento: v.id })
                    .unwrap();
            }
            relatos(&mut p, 0);
        }
        assert!(matches!(p.vista(), VistaSesion::Disponible(_)), "{k}");
        assert!(p.mundo.fecha().ordinal() >= c.instanciar_estado().unwrap().0.fecha().ordinal() + 60);
    }
}
/// Deja pasar el año acampando y junta lo que se vio.
fn pasar_el_anio(p: &mut Partida) -> Vec<String> {
    let mut visto = vec![];
    for _ in 0..200_000 {
        let i = match p.vista() {
            VistaSesion::PresentandoEvento(v) => {
                visto.push(format!("{:?} {}", v.fecha, v.texto));
                IntencionFrontend::ContinuarEvento { presentacion: v.id }
            }
            VistaSesion::EsperandoDecisionEvento(v) => IntencionFrontend::ResponderEvento {
                presentacion: v.id,
                opcion: v.opciones[0].id,
            },
            VistaSesion::ProcesandoCierre { token } => IntencionFrontend::ContinuarCierre { token },
            VistaSesion::Acampando(v) => {
                IntencionFrontend::AbandonarCampamento { campamento: v.id }
            }
            VistaSesion::Disponible(_) if p.mundo.fecha().anio() > 2025 => return visto,
            VistaSesion::Disponible(_) => IntencionFrontend::ComenzarCampamento,
            otra => panic!("{otra:?}"),
        };
        p.procesar(i).unwrap();
    }
    panic!("el año no termina")
}
/// La guerra pasa sola en sus fechas, y cambia si alguien falta.
#[test]
fn la_guerra_avanza_sola_y_depende_de_quien_vive() {
    use desert_tiger_core::{ExtremoRelacion as E, TipoRelacion as T};
    let relacion = |p: &Partida, a: E, t: T, b: E| {
        p.mundo
            .relaciones()
            .iter()
            .any(|r| r.tipo() == t && r.extremos() == (a, b))
    };
    for (muere, donde) in [
        (Some("dahran"), "shahraz"),
        (Some("zahrim"), "shahraz"),
        (None, "zarabad"),
    ] {
        let mut p = nueva();
        relatos(&mut p, 0);
        let contenido = p.contenido.clone();
        let claves = contenido.claves();
        let actor = |k: &str| E::Actor(claves.actor_por_clave(k).unwrap());
        let lugar = |k: &str| E::Lugar(claves.lugar_por_clave(k).unwrap());
        // El Ahogado no viene: acá solo importa la guerra.
        for k in muere.into_iter().chain(["el_ahogado"]) {
            p.mundo
                .aplicar_lote(LoteOperaciones::uno(
                    OperacionMundo::AnadirCaracteristicaActor {
                        actor: claves.actor_por_clave(k).unwrap(),
                        caracteristica: desert_tiger_core::Caracteristica::nueva("muerto".into())
                            .unwrap(),
                    },
                ))
                .unwrap();
        }
        // En Shahraz se entera por las noticias; en Zarabad, además, lo ve.
        p.mundo
            .trasladar(
                p.mundo.actor_jugador(),
                claves.lugar_por_clave(donde).unwrap(),
            )
            .unwrap();
        let visto = pasar_el_anio(&mut p);
        assert!(visto.len() >= 2 || muere == Some("zahrim"));
        let gobierna = |a, l| relacion(&p, actor(a), T::Gobierna, lugar(l));
        let ardio = relacion(&p, lugar("zarabad"), T::IncendiadoPor, actor("miraz"));
        let mato = relacion(&p, actor("miraz"), T::MatadoPor, actor("zahrim"));
        // Sin Dahran, Miraz no espera más: toma Zarabad, y no hace falta el fuego.
        assert_eq!(gobierna("miraz", "zarabad"), muere == Some("dahran"));
        assert_eq!(ardio, muere.is_none());
        assert!(!mato || muere.is_none());
        assert_eq!(gobierna("zahrim", "nuris"), muere.is_none());
        assert_eq!(gobierna("dahran", "zarabad"), muere == Some("zahrim"));
        assert_eq!(gobierna("zulema", "nuris"), muere == Some("miraz"));
    }
}
/// La partida termina cuando muere el jugador, salvo que alguien siga su
/// historia; y termina ganada cuando lo dice un evento.
#[test]
fn la_partida_termina_o_sigue_con_otro() {
    let muere = |p: &mut Partida, k: &str| {
        let claves = p.contenido.claves();
        let actor = claves.actor_por_clave(k).unwrap();
        let captor = claves.actor_por_clave("zahrim").unwrap();
        p.mundo
            .aplicar_lote(
                LoteOperaciones::nuevo(vec![
                    OperacionMundo::AnadirCaracteristicaActor {
                        actor,
                        caracteristica: desert_tiger_core::Caracteristica::nueva("muerto".into())
                            .unwrap(),
                    },
                    OperacionMundo::CrearRelacion {
                        tipo: desert_tiger_core::TipoRelacion::MatadoPor,
                        origen: desert_tiger_core::ExtremoRelacion::Actor(actor),
                        destino: desert_tiger_core::ExtremoRelacion::Actor(captor),
                        mercancia: None,
                    },
                ])
                .unwrap(),
            )
            .unwrap();
        p.abrir_eventos(
            p.contexto_sesion(ClasePunto::AccionTerminada),
            eventos_partida::Continuacion::Disponible,
        )
        .unwrap();
    };
    let fin = |p: &Partida| match p.vista() {
        VistaSesion::Fin(f) => f,
        otra => panic!("{otra:?}"),
    };
    // Sigue con Nadin, y después muere también: ahí termina.
    let mut p = nueva();
    relatos(&mut p, 0);
    let nadin = p.contenido.claves().actor_por_clave("sirviente").unwrap();
    let zahrim = p.contenido.claves().actor_por_clave("zahrim").unwrap();
    muere(&mut p, "principe_perdido");
    relatos(&mut p, 0);
    assert_eq!(p.mundo.actor_jugador(), nadin);
    assert!(matches!(p.vista(), VistaSesion::Disponible(_)));
    assert!(p.mundo.relaciones().iter().any(|r| {
        r.tipo() == desert_tiger_core::TipoRelacion::EnemigoDe
            && r.extremos()
                == (
                    desert_tiger_core::ExtremoRelacion::Actor(nadin),
                    desert_tiger_core::ExtremoRelacion::Actor(zahrim),
                )
    }));
    let dia = p.mundo.fecha();
    p.procesar(IntencionFrontend::ComenzarCampamento).unwrap();
    let VistaSesion::Acampando(v) = p.vista() else {
        panic!()
    };
    p.procesar(IntencionFrontend::AbandonarCampamento { campamento: v.id })
        .unwrap();
    relatos(&mut p, 0);
    assert!(p.mundo.fecha() > dia);
    muere(&mut p, "sirviente");
    relatos(&mut p, 0);
    assert!(!fin(&p).gana);
    assert!(p.procesar(IntencionFrontend::ComenzarCampamento).is_err());
    // El jugador deja que termine.
    let mut p = nueva();
    relatos(&mut p, 0);
    muere(&mut p, "principe_perdido");
    relatos(&mut p, 1);
    assert_eq!(fin(&p).titulo, "La muerte de Ashur");
    // Nadie sigue la historia.
    let mut p = nueva();
    relatos(&mut p, 0);
    p.mundo
        .aplicar_lote(LoteOperaciones::uno(
            OperacionMundo::AnadirCaracteristicaActor {
                actor: nadin,
                caracteristica: desert_tiger_core::Caracteristica::nueva("muerto".into()).unwrap(),
            },
        ))
        .unwrap();
    muere(&mut p, "principe_perdido");
    relatos(&mut p, 0);
    assert!(!fin(&p).gana);
    // Ganar: el tío muere.
    let mut p = nueva();
    relatos(&mut p, 0);
    muere(&mut p, "hermano_del_rey");
    relatos(&mut p, 0);
    assert!(fin(&p).gana);
}
/// Un evento corta la espera de quien deja pasar los días por su cuenta: al
/// terminar, decide el jugador.
#[test]
fn un_evento_corta_la_espera() {
    let mut p = nueva();
    relatos(&mut p, 0);
    let shahraz = p.contenido.claves().lugar_por_clave("shahraz").unwrap();
    p.mundo
        .trasladar(p.mundo.actor_jugador(), shahraz)
        .unwrap();
    p.procesar(IntencionFrontend::ComenzarCampamento).unwrap();
    relatos(&mut p, 0);
    let VistaSesion::Acampando(c) = p.vista() else {
        panic!()
    };
    p.procesar(IntencionFrontend::EsperarOrdenes { campamento: c.id })
        .unwrap();
    let mut mostro = false;
    for _ in 0..2_000 {
        let i = match p.vista() {
            VistaSesion::EsperandoOrdenes(e) => {
                assert!(!mostro, "la espera siguió después del evento");
                IntencionFrontend::AvanzarEspera {
                    espera: e.id,
                    intervalo: e.intervalo,
                }
            }
            VistaSesion::ProcesandoCierre { token } => IntencionFrontend::ContinuarCierre { token },
            VistaSesion::PresentandoEvento(v) => {
                mostro = true;
                IntencionFrontend::ContinuarEvento { presentacion: v.id }
            }
            VistaSesion::Acampando(_) => {
                assert!(mostro);
                return;
            }
            otra => panic!("{otra:?}"),
        };
        p.procesar(i).unwrap();
    }
    panic!("no pasó ningún evento");
}
