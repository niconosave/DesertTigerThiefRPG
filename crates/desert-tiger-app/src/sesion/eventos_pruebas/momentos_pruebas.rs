//! Los momentos de una acción: qué fue, quién la hizo y cómo salió, la haga el
//! jugador o un NPC.
use super::*;

/// Una partida con esos eventos, y lo que se mostró al ir a un lugar.
fn contar(p: &mut Partida) -> Vec<String> {
    contar_mirando(p, |_| {})
}
fn contar_mirando(p: &mut Partida, opcion: impl Fn(&str)) -> Vec<String> {
    let mut dicho = vec![];
    for _ in 0..500 {
        match p.vista() {
            VistaSesion::Disponible(_) => return dicho,
            VistaSesion::PresentandoEvento(v) => dicho.push(v.texto),
            VistaSesion::EsperandoDecisionEvento(v) => {
                v.opciones.iter().for_each(|o| opcion(&o.texto));
            }
            _ => {}
        }
        seguir(p, 0);
    }
    panic!("no termina")
}
fn con_eventos(eventos: &[&str], prepara: impl Fn(&Path)) -> (Fixture, Partida) {
    let f = Fixture::nuevo();
    prepara(&f.0);
    for (i, e) in eventos.iter().enumerate() {
        std::fs::write(f.0.join("events").join(format!("e{i}.evento")), e).unwrap();
    }
    let mut p = f.partida();
    contar(&mut p);
    (f, p)
}
fn lugar(p: &Partida, k: &str) -> IdLugar {
    p.contenido.claves().lugar_por_clave(k).unwrap()
}
fn ir(p: &mut Partida, k: &str) -> Vec<String> {
    let destino = lugar(p, k);
    p.procesar(IntencionFrontend::ComenzarViaje { destino })
        .unwrap();
    contar(p)
}
fn evento(cuando: &str, cuerpo: &str) -> String {
    format!(
        "# P\nCuando: {cuando}\n\n== Uno {} ==\n{cuerpo}\n-> Fin\n",
        cuando.len()
    )
}

#[test]
fn un_evento_sabe_que_accion_fue_quien_la_hizo_y_sobre_que() {
    let (_f, mut p) = con_eventos(
        &[
            &evento(
                "alguien está por viajar a Valle del Drâa",
                "Sale {protagonista}.",
            ),
            &evento(
                "alguien viaja a algún lugar",
                "- Si: es después del 31 de enero de 2025\n  {protagonista} llegó a {objetivo}, y el tiempo ya pasó.\n- Si no:\n  La fecha es la vieja.",
            ),
            &evento("alguien viaja a Nuris", "Mal: no era Nuris."),
            &evento("alguien no logra viajar a Valle del Drâa", "Mal: llegó."),
            &evento("alguien acampa", "Mal: no acampó."),
            &evento("Nadin viaja a Valle del Drâa", "Mal: no fue Nadin."),
        ],
        |_| {},
    );
    let dicho = ir(&mut p, "valle_fertil");
    assert_eq!(
        dicho,
        [
            "Sale Ashur.",
            "Ashur llegó a Valle del Drâa, y el tiempo ya pasó."
        ]
    );
}
#[test]
fn un_evento_se_pone_en_lugar_de_la_accion() {
    let (_f, mut p) = con_eventos(
        &[&evento(
            "el jugador está por viajar a Valle del Drâa",
            "Mejor no.\n\n> la acción no ocurre\n> Nadin deja el grupo",
        )],
        |_| {},
    );
    let (antes, fecha) = (p.mundo.ubicacion_grupo(), p.mundo.fecha());
    assert_eq!(ir(&mut p, "valle_fertil"), ["Mejor no."]);
    assert_eq!((p.mundo.ubicacion_grupo(), p.mundo.fecha()), (antes, fecha));
    // Ocurre una vez: la próxima, viaja.
    ir(&mut p, "valle_fertil");
    assert_eq!(p.mundo.ubicacion_grupo(), lugar(&p, "valle_fertil"));
}
#[test]
fn cambiar_el_grupo_en_medio_de_un_viaje_lo_corta_sin_error() {
    let (_f, mut p) = con_eventos(
        &[
            &evento(
                "viaja entre dos lugares",
                "Nadin se va.\n\n> Nadin deja el grupo",
            ),
            &evento("alguien viaja a algún lugar", "Mal: no llegó."),
            &evento(
                "alguien no logra viajar a algún lugar",
                "Quedó a mitad de camino.",
            ),
        ],
        |_| {},
    );
    let nadin = p.contenido.claves().actor_por_clave("sirviente").unwrap();
    let (salida, destino) = (p.mundo.ubicacion_grupo(), lugar(&p, "nuris"));
    let dicho = ir(&mut p, "nuris");
    assert_eq!(dicho, ["Nadin se va.", "Quedó a mitad de camino."]);
    assert!(p.mundo.lider_de(nadin).is_none());
    let quedo = p.mundo.ubicacion_grupo();
    assert!(quedo != salida && quedo != destino);
}
struct Primera;
impl FuenteAzar for Primera {
    fn elegir_indice(&mut self, _: NonZeroUsize) -> Result<usize, ErrorFuenteAzar> {
        Ok(0)
    }
}
/// El Cazador decide siempre ir a la zona árida.
fn cazador_viajero(raiz: &Path) {
    let ruta = raiz.join("actors/cazador.ron");
    let t = std::fs::read_to_string(&ruta).unwrap();
    let i = t.find("politica: Lua(").unwrap();
    let fin = i + t[i..].find("\"#").unwrap();
    let nuevo = format!(
        "{}politica: Lua(r#\"return acciones.viajar('zona_arida'){}",
        &t[..i],
        &t[fin..]
    );
    std::fs::write(ruta, nuevo).unwrap();
}
fn acampar(p: &mut Partida) -> Vec<String> {
    p.procesar(IntencionFrontend::ComenzarCampamento).unwrap();
    while !matches!(p.vista(), VistaSesion::Acampando(_)) {
        seguir(p, 0);
    }
    let VistaSesion::Acampando(c) = p.vista() else {
        panic!()
    };
    p.procesar(IntencionFrontend::AbandonarCampamento { campamento: c.id })
        .unwrap();
    contar(p)
}
#[test]
fn un_evento_se_agarra_de_lo_que_hace_un_npc() {
    let cuerpo = "Nadie lo ve.\n\n> Cazador Amigable queda herido";
    let herido = |p: &Partida, k: &str| {
        let a = p.contenido.claves().actor_por_clave(k).unwrap();
        let a = p.mundo.actor(a).unwrap();
        a.caracteristicas().any(|c| c.como_str() == "herido")
    };
    let esta = |p: &Partida| {
        let a = p.contenido.claves().actor_por_clave("cazador").unwrap();
        p.mundo.ubicacion_actor(a).unwrap()
    };
    // Reacciona a si llegó o no, sin mostrarle nada al jugador. El que espera
    // lo mismo del jugador no se entera.
    for (llega, cuando) in [
        (true, "alguien viaja a Hamada Roja"),
        (false, "alguien no logra viajar a Hamada Roja"),
    ] {
        let (f, _) = con_eventos(
            &[
                &evento(cuando, cuerpo),
                &evento("el jugador viaja a Hamada Roja", "> Nadin queda herido"),
            ],
            cazador_viajero,
        );
        // Con la última opción de cada decisión se vuelve; con la primera, no.
        let azar: Box<dyn FuenteAzar> = if llega {
            Box::new(Primera)
        } else {
            Box::new(Favorable)
        };
        let mut p = Partida::con_azar(&f.contenido(), azar, 0).unwrap();
        contar(&mut p);
        // Sale, y llega días después.
        let salida = esta(&p);
        acampar(&mut p);
        assert_eq!(esta(&p), salida);
        assert!(!herido(&p, "cazador"));
        for _ in 0..40 {
            if herido(&p, "cazador") {
                break;
            }
            acampar(&mut p);
        }
        assert_eq!(esta(&p) == lugar(&p, "zona_arida"), llega);
        assert!(herido(&p, "cazador") && !herido(&p, "sirviente"));
    }

    // Y puede impedirlo.
    let (_f, mut p) = con_eventos(
        &[&evento(
            "Cazador Amigable está por viajar a Hamada Roja",
            "> la acción no ocurre\n> Cazador Amigable queda herido",
        )],
        cazador_viajero,
    );
    let antes = esta(&p);
    acampar(&mut p);
    assert!(herido(&p, "cazador"));
    assert_eq!(esta(&p), antes);
}
#[test]
fn los_errores_de_los_momentos_se_dicen_al_cargar() {
    for (cuando, cuerpo, dice) in [
        ("alguien rescata a Nuris", "Hola.", "no se puede"),
        ("alguien roba Tamin", "Hola.", "no se puede"),
        ("alguien viaja a Nurix", "Hola.", "no conozco"),
        ("alguien viaja a Nuris", "> la acción no ocurre", "está por"),
        (
            "llega a destino",
            "> Nadin deja el grupo",
            "el viaje no terminó",
        ),
    ] {
        let f = Fixture::nuevo();
        std::fs::write(f.0.join("events/e.evento"), evento(cuando, cuerpo)).unwrap();
        let e = format!("{:?}", crate::cargar_contenido(&f.0).err().expect(cuando));
        assert!(e.contains(dice), "{cuando}: {e}");
    }
}
/// Con las compañías, que las pruebas clásicas sacan.
fn con_companias(p: &Path) {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/base");
    copiar(&base.join("collectives"), &p.join("collectives"));
    for e in std::fs::read_dir(base.join("actors")).unwrap() {
        let ruta = e.unwrap().path();
        let texto = std::fs::read_to_string(&ruta).unwrap();
        if texto.contains("EnColectivo(") {
            let destino = p.join("actors").join(ruta.file_name().unwrap());
            std::fs::write(destino, texto).unwrap();
        }
    }
    let mundo = p.join("world.ron");
    let texto = std::fs::read_to_string(&mundo).unwrap().replacen(
        "(",
        "(colectivos: [\"compania_dahran\", \"escolta_nuris\"],",
        1,
    );
    std::fs::write(mundo, texto).unwrap();
}
/// La Compañía de Dahran sale hacia Nuris. Si `muere`, Dahran muere en el mar.
fn viaje_de_la_compania(muere: bool) {
    let (_f, mut p) = con_eventos(
        &[
            &evento("acampa", "> la Compañía de Dahran viaja a Nuris"),
            &evento(
                "termina el turno de los demás",
                "- Si: Dahran está en camino a Nuris\n  Va en camino.\n- Si no:\n  No salió.",
            ),
            &evento("Dahran viaja a Nuris", "> Nadin queda herido"),
        ],
        con_companias,
    );
    let compania = |p: &Partida| {
        let c = p.contenido.claves().colectivo_por_clave("compania_dahran");
        p.mundo.colectivo(c.unwrap()).unwrap().lugar()
    };
    let mut lugares = vec![compania(&p)];
    let mut dias = 0;
    let mut dicho = vec![];
    while compania(&p) != lugar(&p, "nuris") && dias < 60 {
        dicho.extend(acampar(&mut p));
        dias += 1;
        if lugares.last() != Some(&compania(&p)) {
            lugares.push(compania(&p));
            if muere && lugares.len() == 2 {
                let actor = p.contenido.claves().actor_por_clave("dahran").unwrap();
                let caracteristica =
                    desert_tiger_core::Caracteristica::nueva("muerto".into()).unwrap();
                p.mundo
                    .aplicar_lote(desert_tiger_core::LoteOperaciones::uno(
                        desert_tiger_core::OperacionMundo::AnadirCaracteristicaActor {
                            actor,
                            caracteristica,
                        },
                    ))
                    .unwrap();
            }
        }
    }
    let c = p.contenido.claves().colectivo_por_clave("compania_dahran");
    let c = desert_tiger_core::ExtremoRelacion::Colectivo(c.unwrap());
    assert!(p.mundo.viaje(c).is_none());
    if muere {
        assert_eq!(lugares, ["zarabad", "aguas_de_nuris"].map(|k| lugar(&p, k)));
        return;
    }
    assert_eq!(
        lugares,
        ["zarabad", "aguas_de_nuris", "nuris"].map(|k| lugar(&p, k))
    );
    assert!((3..12).contains(&dias), "{dias}");
    assert!(dicho.iter().any(|t| t == "Va en camino."), "{dicho:?}");
    // La reacción a la llegada.
    let nadin = p.contenido.claves().actor_por_clave("sirviente").unwrap();
    let nadin = p.mundo.actor(nadin).unwrap();
    assert!(nadin.caracteristicas().any(|c| c.como_str() == "herido"));
}
/// Una compañía va por el mar, lugar por lugar, y tarda días.
#[test]
fn una_compania_viaja_con_sus_dias_y_no_sigue_sin_quien_la_lleve() {
    viaje_de_la_compania(false);
    viaje_de_la_compania(true);
}
/// Una acción larga no desordena lo que pasa mientras tanto: sale en una cita,
/// llega, y la cita siguiente ya la encuentra ahí.
#[test]
fn en_un_salto_largo_las_citas_y_los_viajes_van_en_orden() {
    let (_f, mut p) = con_eventos(
        &[
            &evento(
                "el 1 de marzo de 2025",
                "> la Compañía de Dahran viaja a Nuris",
            ),
            &evento("Dahran viaja a Nuris", "> Nadin queda herido"),
            &evento(
                "el 10 de marzo de 2025",
                "- Si: la Compañía de Dahran está en Nuris y Nadin está herido\n  Ya está.\n- Si no:\n  Mal: todavía no llegó.",
            ),
        ],
        con_companias,
    );
    assert_eq!(pasar(&mut p, 90, |_| {}), ["Ya está."]);
}
/// La Compañía de Dahran llega a Nuris y la asedia, con las reglas de siempre.
fn asediar(mas: &[&str], prepara: impl Fn(&mut Partida)) -> (Fixture, Partida, Vec<String>) {
    asediar_mirando(mas, prepara, |_| {})
}
/// También mira las opciones que le dan al jugador.
fn asediar_mirando(
    mas: &[&str],
    prepara: impl Fn(&mut Partida),
    opcion: impl Fn(&str),
) -> (Fixture, Partida, Vec<String>) {
    let reglas = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../content/base/events/generales/el_asedio.evento"),
    )
    .unwrap();
    let orden = evento(
        "el 1 de marzo de 2025",
        "> la Compañía de Dahran aparece en Nuris\n> Dahran asedia Nuris",
    );
    let mut eventos = vec![reglas.as_str(), orden.as_str()];
    eventos.extend(mas);
    let (f, mut p) = con_eventos(&eventos, con_companias);
    prepara(&mut p);
    let dicho = pasar(&mut p, 60, opcion);
    (f, p, dicho)
}
/// Pasan los días de una vez.
fn pasar(p: &mut Partida, dias: u32, opcion: impl Fn(&str)) -> Vec<String> {
    p.inicio = InstanteAccion {
        fecha: p.mundo.fecha(),
        fraccion: p.resto,
    };
    crate::tiempo::confirmar(
        &mut p.mundo,
        &mut p.resto,
        desert_tiger_core::TiempoAccion {
            duracion: Duracion::desde_dias(dias),
            fraccion: FraccionDia::CERO,
        },
    )
    .unwrap();
    p.empezar_turno_npc().unwrap();
    contar_mirando(p, opcion)
}
fn sitio(p: &Partida) -> desert_tiger_core::EventoMundo {
    let e = p.mundo.eventos();
    assert_eq!(e.len(), 1);
    e[0].clone()
}
fn gobernante(p: &Partida) -> Vec<IdActor> {
    p.mundo.gobernantes(lugar(p, "nuris")).collect()
}
fn jugar_como(p: &mut Partida, k: &str) {
    let actor = p.contenido.claves().actor_por_clave(k).unwrap();
    p.mundo
        .aplicar_lote(desert_tiger_core::LoteOperaciones::uno(
            desert_tiger_core::OperacionMundo::CambiarJugador { actor },
        ))
        .unwrap();
}
fn esta_sitiada(p: &Partida) -> bool {
    p.mundo
        .lugar(lugar(p, "nuris"))
        .unwrap()
        .caracteristicas()
        .any(|c| matches!(c.como_str(), "sitiado" | "hambriento" | "agotado"))
}
/// Cae: la ciudad cambia de manos entera, una sola vez, y los eventos se enteran.
#[test]
fn un_asedio_que_cae_cambia_la_ciudad_de_manos() {
    let cae = evento(
        "alguien sigue asediando Nuris",
        "> la acción no ocurre\n> Nuris cae",
    )
    .replace("Cuando:", "Primero: sí\nCuando:");
    let toma = evento("Dahran toma Nuris", "> Nadin queda herido");
    let (_f, p, _) = asediar(&[&cae, &toma], |_| {});
    let actor = |k: &str| p.contenido.claves().actor_por_clave(k).unwrap();
    assert_eq!(gobernante(&p), [actor("zahrim")]);
    assert_eq!(p.mundo.captor_de(actor("miraz")), Some(actor("zahrim")));
    let fin = sitio(&p).fin().unwrap().clone();
    assert_eq!(fin.como.as_deref(), Some("con la caída de la ciudad"));
    // A los diez días, aunque se mire después.
    assert_eq!((fin.fecha.mes().numero(), fin.fecha.dia()), (3, 11));
    assert!(!esta_sitiada(&p));
    assert!(p.mundo.asedios().next().is_none());
    let nadin = p.mundo.actor(actor("sirviente")).unwrap();
    assert!(nadin.caracteristicas().any(|c| c.como_str() == "herido"));
}
/// Un evento se pone en el lugar de la caída, y la muerte del que lo lleva lo
/// termina: en los dos casos Nuris no cambia de manos.
#[test]
fn un_asedio_fracasa_si_falta_quien_lo_lleva_o_si_un_evento_lo_impide() {
    let cae = evento(
        "alguien sigue asediando Nuris",
        "> la acción no ocurre\n> Nuris cae",
    )
    .replace("Cuando:", "Primero: sí\nCuando:");
    let impide = evento("alguien está por tomar Nuris", "> la acción no ocurre");
    let muere = evento("el 5 de marzo de 2025", "> Nadin mata a Dahran");
    for mas in [vec![cae.as_str(), &impide], vec![muere.as_str()]] {
        let (_f, p, _) = asediar(&mas, |_| {});
        let miraz = p.contenido.claves().actor_por_clave("miraz").unwrap();
        assert_eq!(gobernante(&p), [miraz]);
        assert!(!p.mundo.preso(miraz));
        let sitio = sitio(&p);
        assert_eq!(
            sitio.fin().unwrap().como.as_deref(),
            Some("sin tomar la ciudad")
        );
        assert!(!esta_sitiada(&p));
    }
}
/// El que lleva el asedio, o el que gobierna la ciudad, puede ser el jugador:
/// las mismas reglas le preguntan a él.
#[test]
fn el_jugador_decide_en_un_asedio_de_los_dos_lados() {
    for (quien, suya, ajena) in [
        ("dahran", "Asaltar la ciudad", "Rendir la ciudad"),
        ("miraz", "Rendir la ciudad", "Asaltar la ciudad"),
    ] {
        let opciones = std::cell::RefCell::new(vec![]);
        let (_f, _p, dicho) = asediar_mirando(
            &[],
            |p| jugar_como(p, quien),
            |o| opciones.borrow_mut().push(o.to_owned()),
        );
        let opciones = opciones.into_inner();
        assert!(opciones.iter().any(|o| o == suya), "{quien}: {dicho:?}");
        assert!(opciones.iter().all(|o| o != ajena), "{quien}: {opciones:?}");
    }
    // Lejos, no se entera de nada.
    let (_f, _p, dicho) = asediar(&[], |_| {});
    assert!(dicho.is_empty(), "{dicho:?}");
}
/// Zahrim le ordena a Dahran asediar Nuris, con las reglas de siempre.
fn ordenar(
    mas: &[&str],
    prepara: impl Fn(&mut Partida),
    dias: u32,
) -> (Fixture, Partida, Vec<String>) {
    let orden = evento(
        "el 1 de marzo de 2025",
        "> Zahrim le ordena a Dahran asediar Nuris",
    );
    let mut eventos = vec![orden.as_str()];
    eventos.extend(mas);
    let (f, mut p) = con_eventos(&eventos, con_companias);
    prepara(&mut p);
    let dicho = pasar(&mut p, dias, |_| {});
    (f, p, dicho)
}
/// Quien la recibe viaja, asedia en nombre del que ordena, y vuelve si se lo
/// mandan. Una sola vez cada cosa.
#[test]
fn una_orden_se_cumple_con_las_acciones_de_siempre() {
    let (_f, p, _) = ordenar(&[], |_| {}, 80);
    let actor = |k: &str| p.contenido.claves().actor_por_clave(k).unwrap();
    let asedio = p.mundo.asedios().next().expect("asedia");
    assert_eq!(asedio.quien(), actor("dahran"));
    assert_eq!(asedio.ordena(), actor("zahrim"));
    assert!(p.mundo.orden_de(actor("dahran")).is_none());

    let cumple = evento("Dahran cumple una orden de Zahrim", "> Nadin queda herido");
    let vuelve = evento(
        "el 1 de abril de 2025",
        "> Zahrim le ordena a Dahran volver",
    );
    let (_f, p, _) = ordenar(&[&cumple, &vuelve], |_| {}, 120);
    let actor = |k: &str| p.contenido.claves().actor_por_clave(k).unwrap();
    assert!(p.mundo.asedios().next().is_none());
    assert_eq!(
        sitio(&p).fin().unwrap().como.as_deref(),
        Some("sin tomar la ciudad")
    );
    assert_eq!(
        p.mundo.ubicacion_actor(actor("dahran")),
        p.mundo.ubicacion_actor(actor("zahrim"))
    );
    let nadin = p.mundo.actor(actor("sirviente")).unwrap();
    assert!(nadin.caracteristicas().any(|c| c.como_str() == "herido"));
}
/// Un evento hace que no la cumpla, o que el asedio no empiece: la orden se
/// termina y nadie se queda insistiendo.
#[test]
fn una_orden_no_se_cumple_si_un_evento_lo_impide() {
    for cuando in [
        "Dahran recibe una orden de Zahrim",
        "Dahran está por asediar Nuris",
    ] {
        let impide = evento(cuando, "> la acción no ocurre");
        let no = evento(
            "Dahran no cumple una orden de Zahrim",
            "> Nadin queda herido",
        );
        let (_f, p, _) = ordenar(&[&impide, &no], |_| {}, 80);
        let actor = |k: &str| p.contenido.claves().actor_por_clave(k).unwrap();
        assert!(p.mundo.eventos().is_empty(), "{cuando}");
        assert!(p.mundo.ordenes().next().is_none(), "{cuando}");
        let nadin = p.mundo.actor(actor("sirviente")).unwrap();
        assert!(
            nadin.caracteristicas().any(|c| c.como_str() == "herido"),
            "{cuando}"
        );
    }
}
/// Al jugador le llega como un mensaje, y la compañía sale solo si acepta.
#[test]
fn el_jugador_decide_si_cumple_una_orden() {
    let regla = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../content/base/events/generales/la_orden.evento"),
    )
    .unwrap();
    let rechaza = regla.replace(
        "* Obedecer",
        "* Después\n  > la acción no ocurre\n  -> Fin\n* Obedecer",
    );
    for (regla, cumple) in [(&regla, true), (&rechaza, false)] {
        let (_f, p, dicho) = ordenar(&[regla], |p| jugar_como(p, "dahran"), 80);
        assert!(dicho.iter().any(|d| d == "Se hará.") == cumple, "{dicho:?}");
        assert_eq!(p.mundo.asedios().next().is_some(), cumple, "{dicho:?}");
    }
}
/// Acampa, da una orden y levanta el campamento.
fn elegir(p: &mut Partida, elecciones: &[&str]) {
    let camp = match p.vista() {
        VistaSesion::Acampando(v) => v,
        _ => match p.procesar(IntencionFrontend::ComenzarCampamento).unwrap() {
            VistaSesion::Acampando(v) => v,
            v => panic!("{v:?}"),
        },
    };
    assert!(camp.puede_ordenar);
    p.procesar(IntencionFrontend::DarOrdenes {
        campamento: camp.id,
    })
    .unwrap();
    for e in elecciones {
        // Puede estar en otra página.
        for _ in 0..20 {
            let VistaSesion::EsperandoDecisionEvento(v) = p.vista() else {
                panic!("{:?}", p.vista())
            };
            let hay = |que: &str| v.opciones.iter().find(|o| o.texto.contains(que));
            let esta = hay(e);
            let opcion = esta
                .or_else(|| hay("Ver más"))
                .unwrap_or_else(|| panic!("{e}: {:?}", v.opciones));
            p.procesar(IntencionFrontend::ResponderEvento {
                presentacion: v.id,
                opcion: opcion.id,
            })
            .unwrap();
            if esta.is_some() {
                break;
            }
        }
    }
    let VistaSesion::Acampando(v) = p.vista() else {
        panic!("{:?}", p.vista())
    };
    p.procesar(IntencionFrontend::AbandonarCampamento { campamento: v.id })
        .unwrap();
    contar(p);
}
/// Desde el campamento: a quién, qué y dónde. El que estaba en el grupo se va,
/// cumple, y al volver se suma otra vez.
#[test]
fn el_jugador_da_ordenes_desde_el_campamento() {
    let (_f, mut p) = con_eventos(&[], con_companias);
    let nadin = p.contenido.claves().actor_por_clave("sirviente").unwrap();
    elegir(&mut p, &["A nadie"]);
    let destino = lugar(&p, "azravan");
    let nombre = p
        .contenido
        .eventos()
        .nombres
        .nombre(desert_tiger_core::ExtremoRelacion::Lugar(destino))
        .to_owned();
    elegir(&mut p, &["Nadin", "Viajar", &nombre, "Seguir"]);
    assert!(p.mundo.lider_de(nadin).is_none());
    pasar(&mut p, 120, |_| {});
    assert_eq!(p.mundo.ubicacion_actor(nadin), Some(destino));
    elegir(&mut p, &["Nadin", "Volver", "Seguir"]);
    pasar(&mut p, 120, |_| {});
    assert_eq!(p.mundo.lider_de(nadin), Some(p.mundo.actor_jugador()));
}
fn motivo(de: &str, espera: &str, hace: &str, mas: &str) -> String {
    format!(
        "# M\nMotivo de: {de}\nEspera: {espera}\nHace: {hace}\n{mas}\n\n== Suelto ==\nYa podés.\n-> Fin\n"
    )
}
/// La traba se suelta sola: ese día, o cuando pasa lo que esperaba. Antes no
/// hace nada, y después lo hace una sola vez.
#[test]
fn un_motivo_espera_y_se_suelta() {
    let quiere = |espera| motivo("Miraz", espera, "le ordena a Sira asediar Zarabad", "");
    let muere = evento("el 5 de marzo de 2025", "> Nadin mata a Dahran");
    for (espera, dia) in [
        ("Dahran está muerto", Some((3, 5))),
        ("es después del 9 de marzo de 2025", Some((3, 10))),
        ("Zahrim está muerto", None),
    ] {
        let orden = evento(
            "Sira recibe una orden de Miraz",
            "> sumar 1 en el mundo a ordenes",
        );
        let (_f, mut p) = con_eventos(&[&quiere(espera), &muere, &orden], con_companias);
        pasar(&mut p, 70, |_| {});
        let sitio = p.mundo.asedios().next();
        assert_eq!(sitio.is_some(), dia.is_some(), "{espera}");
        let Some((mes, dia)) = dia else { continue };
        // Sale ese día, y llega antes de que pase un mes.
        let desde = sitio.unwrap().desde();
        let salida = Fecha::nueva(2025, desert_tiger_core::Mes::Marzo, dia).unwrap();
        assert_eq!(mes, 3);
        assert!(desde > salida, "{espera}: {desde:?}");
        assert!(desde < salida.sumar(Duracion::desde_dias(30)).unwrap());
        assert_eq!(p.mundo.eventos().len(), 1);
    }
}
/// Si el motivo es del jugador, se lo dicen y nada más.
#[test]
fn el_motivo_del_jugador_es_solo_un_mensaje() {
    let quiere = motivo(
        "Zahrim",
        "es después del 9 de marzo de 2025",
        "le ordena a Dahran asediar Nuris",
        "",
    );
    for (quien, dice) in [("zahrim", vec!["Ya podés."]), ("miraz", vec![])] {
        let (_f, mut p) = con_eventos(&[&quiere], con_companias);
        jugar_como(&mut p, quien);
        assert_eq!(pasar(&mut p, 70, |_| {}), dice);
        assert_eq!(p.mundo.asedios().next().is_none(), quien == "zahrim");
    }
}
/// Cuántas ganas tiene cambia lo que hace; y no se intenta lo que no se puede.
#[test]
fn un_motivo_sin_ganas_o_imposible_no_ocurre() {
    let espera = "es después del 9 de marzo de 2025";
    let orden = "le ordena a Dahran asediar Nuris";
    for (quiere, ocurre) in [
        (
            motivo("Zahrim", espera, orden, "Un NPC lo hace: nunca"),
            false,
        ),
        (
            motivo(
                "Zahrim",
                espera,
                orden,
                "Un NPC lo hace: nunca\nMás: Zahrim está vivo\nMás: Miraz está vivo\nMás: Dahran está vivo",
            ),
            true,
        ),
        // Dahran no sirve a Miraz.
        (motivo("Miraz", espera, orden, ""), false),
    ] {
        let (_f, mut p) = con_eventos(&[&quiere], con_companias);
        pasar(&mut p, 9, |_| {});
        for _ in 0..12 {
            pasar(&mut p, 10, |_| {});
        }
        assert_eq!(!p.mundo.eventos().is_empty(), ocurre, "{quiere}");
    }
}
/// El fuego es una orden más: llega, lo prende en nombre del que mandó, y un
/// evento puede impedirlo. Una orden que no se puede dar no hace nada.
#[test]
fn incendiar_es_una_orden_que_se_puede_impedir() {
    let manda = evento(
        "el 1 de marzo de 2025",
        "> Miraz le ordena a Sira incendiar Zarabad\n> Miraz le ordena a Dahran volver",
    );
    let vuelve = evento(
        "Sira incendia Zarabad",
        "> Nadin queda herido\n> Miraz le ordena a Sira volver",
    );
    let impide = evento(
        "alguien está por incendiar Zarabad",
        "> la acción no ocurre",
    );
    for impedido in [false, true] {
        let mut eventos = vec![manda.as_str(), &vuelve];
        if impedido {
            eventos.push(&impide);
        }
        let (_f, mut p) = con_eventos(&eventos, con_companias);
        pasar(&mut p, 120, |_| {});
        let actor = |k: &str| p.contenido.claves().actor_por_clave(k).unwrap();
        let ardio = p.mundo.relaciones().iter().any(|r| {
            r.tipo() == desert_tiger_core::TipoRelacion::IncendiadoPor
                && r.extremos().1 == desert_tiger_core::ExtremoRelacion::Actor(actor("miraz"))
        });
        assert_eq!(ardio, !impedido);
        let nadin = p.mundo.actor(actor("sirviente")).unwrap();
        assert_eq!(
            nadin.caracteristicas().any(|c| c.como_str() == "herido"),
            !impedido
        );
        assert!(p.mundo.ordenes().next().is_none());
        let sira = p.mundo.ubicacion_actor(actor("sira")).unwrap();
        assert_eq!(sira == lugar(&p, "nuris"), !impedido);
    }
}
/// El motivo es de quien gobierna: si gobierna otro, es suyo. Sin «Hace:», lo
/// que pasa está en la escena, y al jugador se lo pregunta.
#[test]
fn un_motivo_es_de_quien_gobierna_y_puede_preguntar() {
    let quiere = "# M\nMotivo de: quien gobierna Nuris\nSi: el protagonista está vivo\nEspera alguna:\n  es después del 9 de marzo de 2025\n  Zahrim está muerto\n\n== Una ==\nHola, {protagonista}.\n\n* Sí\n  Un NPC lo elige: casi siempre\n  > el protagonista hiere a Nadin\n  -> Fin\n* No\n  Un NPC lo elige: nunca\n  > el protagonista hiere a Zahrim\n  -> Fin\n";
    let muere = evento(
        "el 1 de marzo de 2025",
        "> Zahrim mata a Miraz\n> Miraz ya no gobierna Nuris\n> Zulema gobierna Nuris",
    );
    for jugador in [false, true] {
        let (_f, mut p) = con_eventos(&[quiere, &muere], con_companias);
        if jugador {
            jugar_como(&mut p, "zulema");
        }
        let vistas = std::cell::RefCell::new(vec![]);
        pasar(&mut p, 60, |o| vistas.borrow_mut().push(o.to_owned()));
        assert_eq!(vistas.into_inner().is_empty(), !jugador);
        let zulema = p.contenido.claves().actor_por_clave("zulema").unwrap();
        assert!(p.mundo.relaciones().iter().any(|r| {
            r.tipo() == desert_tiger_core::TipoRelacion::HeridoPor
                && r.extremos().1 == desert_tiger_core::ExtremoRelacion::Actor(zulema)
        }));
    }
}
/// El que encabeza una compañía la lleva: navega con sus días, y asedia en
/// nombre de aquel a quien sirve.
#[test]
fn el_jugador_lleva_su_compania_y_asedia() {
    let (_f, mut p) = con_eventos(&[], con_companias);
    let actor = |p: &Partida, k: &str| p.contenido.claves().actor_por_clave(k).unwrap();
    let (dahran, zahrim) = (actor(&p, "dahran"), actor(&p, "zahrim"));
    p.jugar_como(dahran).unwrap();
    let nuris = lugar(&p, "nuris");
    let flota = p.mundo.colectivo_de(dahran).unwrap();
    // Su ficha lo dice: no es uno más de los que van.
    let ficha = crate::fichas::proyectar(
        &p.mundo,
        &p.contenido,
        desert_tiger_core::ExtremoRelacion::Actor(dahran),
    );
    let ficha = format!("{:?}", ficha.unwrap());
    assert!(ficha.contains("Encabeza: Compañía de Dahran"), "{ficha}");
    assert!(!ficha.contains("Incorporado a"));
    let sale = p.mundo.fecha();
    ir(&mut p, "nuris");
    assert_eq!(p.mundo.colectivo(flota).unwrap().lugar(), nuris);
    assert_eq!(p.mundo.ubicacion_actor(dahran), Some(nuris));
    assert!(p.mundo.fecha() > sale);
    let nombre = p
        .contenido
        .eventos()
        .nombres
        .nombre(desert_tiger_core::ExtremoRelacion::Lugar(nuris))
        .to_owned();
    elegir(&mut p, &["tu compañía", "Asediar", &nombre, "Seguir"]);
    pasar(&mut p, 2, |_| {});
    let asedio = p.mundo.asedios().next().unwrap();
    assert_eq!((asedio.lugar(), asedio.ordena()), (nuris, zahrim));
    assert!(esta_sitiada(&p));
}
/// Se pregunta quién ser antes de empezar, y la partida arranca con ese.
#[test]
fn se_elige_con_quien_jugar() {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/base");
    let contenido = crate::cargar_contenido(&base).unwrap();
    let config = ConfiguracionPartida { semilla: Some(1) };
    let mut p = Partida::nueva_eligiendo(&contenido, config).unwrap();
    let VistaSesion::EsperandoDecisionEvento(v) = p.vista() else {
        panic!("{:?}", p.vista())
    };
    let opcion = v.opciones.iter().find(|o| o.texto.contains("Dahran"));
    p.procesar(IntencionFrontend::ResponderEvento {
        presentacion: v.id,
        opcion: opcion.unwrap().id,
    })
    .unwrap();
    let dahran = p.contenido.claves().actor_por_clave("dahran").unwrap();
    assert_eq!(p.mundo.actor_jugador(), dahran);
    contar(&mut p);
}
