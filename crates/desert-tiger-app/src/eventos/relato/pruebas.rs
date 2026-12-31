use super::ejecutar::{Memoria, Parada};
use super::*;
use desert_tiger_core::{Mundo, OperacionMundo};

/// Saca los números en orden, y después siempre el más bajo.
struct Dados(Vec<usize>);
impl desert_tiger_core::azar::FuenteAzar for Dados {
    fn elegir_indice(
        &mut self,
        n: std::num::NonZeroUsize,
    ) -> Result<usize, desert_tiger_core::azar::ErrorFuenteAzar> {
        let x = if self.0.is_empty() {
            0
        } else {
            self.0.remove(0)
        };
        Ok(x.min(n.get() - 1))
    }
}
fn base() -> (crate::ContenidoValidado, Mundo) {
    let c = crate::cargar_contenido(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/base"),
    )
    .unwrap();
    let (mundo, _) = c.instanciar_estado().unwrap();
    (c, mundo)
}
fn leer(c: &crate::ContenidoValidado, texto: &str) -> Result<Bloque, String> {
    leer_todos(
        &[("prueba".into(), "prueba.evento".into(), texto.into())],
        &c.eventos().nombres,
    )
    .map(|mut b| b.remove(0).1)
}
fn cambiar(m: &mut Mundo, o: Vec<OperacionMundo>) -> Result<(), String> {
    m.preparar_operaciones(o)
        .map_err(|e| e.to_string())?
        .confirmar(m);
    Ok(())
}
/// Recorre el bloque eligiendo siempre la opción con ese texto, y devuelve todo
/// lo que se dijo.
fn recorrer(c: &crate::ContenidoValidado, m: &mut Mundo, texto: &str, elige: &str) -> Vec<String> {
    let b = leer(c, texto).unwrap();
    let mut memoria = Memoria::default();
    let mut azar = Dados(vec![]);
    let mut e = b.empezar("prueba", m, &mut memoria).expect("ocurre");
    let mut dicho = vec![];
    for _ in 0..50 {
        match b
            .seguir(
                &mut e,
                m,
                &mut memoria,
                &c.eventos().nombres,
                &mut azar,
                cambiar,
            )
            .unwrap()
        {
            Parada::Fin | Parada::Esperar(..) => return dicho,
            Parada::Combatir(p) => {
                dicho.push(format!("combate: {p:?}"));
                b.pelear(&mut e, true).unwrap();
            }
            Parada::Mostrar {
                momentos, opciones, ..
            } => {
                dicho.extend(momentos.into_iter().map(|m| m.texto));
                if !opciones.is_empty() {
                    dicho.extend(opciones.iter().map(|(_, t)| format!("* {t}")));
                    let (i, _) = opciones.iter().find(|(_, t)| t == elige).unwrap();
                    b.elegir(&mut e, *i).unwrap();
                }
            }
        }
    }
    panic!("no termina")
}

#[test]
fn un_combate_con_los_que_estan_y_errores_claros() {
    let (c, mut m) = base();
    let texto = |cuando: &str, contra: &str| {
        format!(
            "# Prueba\n\nCuando: {cuando}\nProtagonista: el jugador\n\n== Uno ==\nHola.\n\nCombate: contra {contra}\nAliados: Nadin, Idris y 4 guardias\nSe gana -> Dos\nSe pierde: Perdiste.\n-> Fin\n\n== Dos ==\nGanaste.\n-> Fin\n"
        )
    };
    let disponible = "el jugador puede elegir qué hacer";
    // Idris está en Nuris, y Zahrim también está lejos: no hay contra quién.
    let dicho = recorrer(&c, &mut m, &texto(disponible, "Zahrim y 3 soldados"), "");
    assert_eq!(dicho, ["Hola.", "Ganaste."]);
    let zarabad = c.claves().lugar_por_clave("zarabad").unwrap();
    m.trasladar(m.actor_jugador(), zarabad).unwrap();
    let dicho = recorrer(&c, &mut m, &texto(disponible, "Zahrim y 3 soldados"), "");
    assert!(dicho[1].starts_with("combate") && dicho[1].contains("soldados: 3"));
    assert!(dicho[1].contains("guardias: 4") && dicho[2] == "Ganaste.");
    for (cuando, contra, dice) in [
        (disponible, "Zarim y 3 soldados", "Zahrim"),
        (disponible, "3 soldados", "falta quién manda"),
        (disponible, "Zahrim y 30 soldados", "de 1 a 10"),
        ("viaja entre dos lugares", "Zahrim", "en medio de otra cosa"),
    ] {
        let e = leer(&c, &texto(cuando, contra)).unwrap_err();
        assert!(e.contains(dice), "{e}");
    }
}
#[test]
fn la_logica_completa_condiciones_contadores_repeticion_y_reuso() {
    let (c, mut m) = base();
    let dicho = recorrer(
        &c,
        &mut m,
        r"# Prueba
Cuando: termina una acción
Protagonista: Ashur
Papeles:
  carcelero: quien tiene preso a Tamin
  padre: el padre de Tamin

== Uno ==
{carcelero} y {padre}.

- Si: Nadin es músico o ladrón
  Nunca.
- Si no:
  Tampoco.
-> Dos

== Dos ==
> sumar 1 a vueltas
> hacer: Eco
- Si: vueltas es 3 o más
  -> Tres
-> Dos

== Eco ==
Eco.

== Tres ==
- Si todas:
    Nadin no está herido
    alguna:
      Nadin es ladrón
      Nadin va en el grupo
      anotado que nada
  Adentro.
- Si no:
  Afuera.

¿Y ahora?

* Con requisito
  Si: Nadin es ladrón
  -> Fin
* Seguir
  > anotar: nada
  Elegido.
- Si: anotado que nada
  Anotado.
-> Fin
",
        "Seguir",
    );
    assert_eq!(
        dicho,
        [
            "Kazir y Bahir.",
            "Nunca.",
            "Eco.",
            "Eco.",
            "Eco.",
            "Adentro.",
            "¿Y ahora?",
            "* Seguir",
            "Elegido.",
            "Anotado."
        ]
    );
}

#[test]
fn encuentra_a_muchos_y_a_quien_mato_a_alguien() {
    let (c, mut m) = base();
    let claves = c.claves();
    let nuris = claves.lugar_por_clave("nuris").unwrap();
    let dicho = recorrer(
        &c,
        &mut m,
        "# Prueba
Cuando: termina una acción
Protagonista: Ashur

== Uno ==
> Samir mata a Kazir
- Para cada persona que está en Nuris y no es Miraz:
  > esa persona queda presa de Zahrim
- Para cada persona que mató a Kazir:
  Fue {esa persona}.
-> Fin
",
        "",
    );
    assert_eq!(dicho, ["Fue Samir."]);
    let en_nuris: Vec<_> = m
        .actores()
        .iter()
        .filter(|a| m.ubicacion_actor(a.id()) == Some(nuris))
        .collect();
    assert!(en_nuris.len() > 1);
    let miraz = claves.actor_por_clave("miraz").unwrap();
    assert!(
        en_nuris
            .iter()
            .all(|a| m.preso(a.id()) != (a.id() == miraz))
    );
}

#[test]
fn los_errores_dicen_donde_y_que() {
    let (c, _) = base();
    let cabeza = "# Prueba\nCuando: termina una acción\nProtagonista: Ashur\n\n== Uno ==\n";
    for (cuerpo, esperado) in [
        (
            "Hola.\n-> Doz\n\n== Dos ==\nChau.\n-> Fin",
            "línea 7: no hay una escena «Doz». ¿Quisiste decir «Dos»?",
        ),
        ("Hola.", "no dice cómo sigue"),
        (
            "Hola.\n-> Fin\n\n== Dos ==\nChau.\n-> Fin",
            "no se llega desde ninguna otra",
        ),
        ("Nadim: Hola.\n-> Fin", "¿Quisiste decir «Nadin»?"),
        (
            "- Si: Nadin es ladrom\n  Hola.\n-> Fin",
            "¿Quisiste decir «ladron»?",
        ),
        (
            "- Si: Nadin es ladrón o músico y ágil\n  Hola.\n-> Fin",
            "mezcla «y» con «o»",
        ),
        (
            "- Si: anotado que mintió\n  Hola.\n-> Fin",
            "nadie anota «mintio»",
        ),
        (
            "- Si: ya pasó La vemta\n  Hola.\n-> Fin",
            "no hay una escena",
        ),
        (
            "Hola.\n* Una\n  Si: Nadin es ladrón\n  -> Fin",
            "al menos una sin «Si:»",
        ),
        ("> Nadin queda herrido\n-> Fin", "¿Quisiste decir «herido»?"),
        ("Dura: un día\n-> Fin", "todavía no está"),
        (
            "Tabla: dado de 6\n  1 a 2: Uno.\n  4 a 6: Dos.\n-> Fin",
            "acá sigue el 3",
        ),
        (
            "Tabla: dado de 6\n  1 a 5: Uno.\n-> Fin",
            "justo hasta el 6",
        ),
    ] {
        let e = leer(&c, &format!("{cabeza}{cuerpo}\n")).unwrap_err();
        assert!(e.starts_with("prueba.evento, línea "), "{e}");
        assert!(e.contains(esperado), "{cuerpo:?}: {e}");
    }
}

/// La guía para escribir eventos solo promete frases que existen.
#[test]
fn la_guia_solo_tiene_frases_que_el_juego_entiende() {
    let (c, _) = base();
    let guia = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../docs/guia-para-escribir-eventos.md"),
    )
    .unwrap();
    // El evento entero del comienzo.
    let ejemplo = guia.split("```").nth(1).unwrap();
    leer(&c, ejemplo.trim_start()).unwrap();
    // Los cambios sueltos.
    let mut cambios = 0;
    for f in guia
        .split('`')
        .filter_map(|f| f.strip_prefix("> "))
        .filter(|f| !f.starts_with('…'))
    {
        let texto = format!(
            "# P\nCuando: termina una acción\n\n== Uno ==\n> anotar: mintió\n> {f}\n-> Fin\n\n== Otra escena ==\nHola.\n-> Fin\n"
        );
        let texto = if f.starts_with("hacer") {
            texto
        } else {
            texto.replace("\n\n== Otra escena ==\nHola.\n-> Fin", "")
        };
        let texto = if f == "la acción no ocurre" {
            texto.replace("termina una acción", "alguien está por viajar a Nuris")
        } else {
            texto
        };
        leer(&c, &texto).unwrap_or_else(|e| panic!("{f}: {e}"));
        cambios += 1;
    }
    assert!(cambios > 20);
    // Las filas de lo que alguien hace.
    let filas = guia.lines().filter_map(|l| l.strip_prefix("| alguien "));
    for f in filas.filter_map(|l| l.split(" |").next()) {
        let texto = format!("# P\nCuando: alguien {f}\n\n== Uno ==\n{{objetivo}}.\n-> Fin\n");
        leer(&c, &texto).unwrap_or_else(|e| panic!("{f}: {e}"));
    }
    // Las preguntas, con alguien adelante y con lo que les falta detrás.
    let preguntas = guia
        .split("## Lo que se puede preguntar")
        .nth(1)
        .unwrap()
        .split("Sin nadie adelante")
        .next()
        .unwrap();
    let mut leidas = 0;
    for f in preguntas
        .split('`')
        .skip(1)
        .step_by(2)
        .filter(|f| !f.contains('.'))
    {
        let sirve = ["Nadin", "Zarabad", "Copa de las Dos Mareas"].iter().any(|a| {
            ["", " Nadin", " Nuris", " proteger_al_principe"].iter().any(|b| {
                leer(
                    &c,
                    &format!("# P\nCuando: termina una acción\nSi: {a} {f}{b}\n\n== Uno ==\nHola.\n-> Fin\n"),
                )
                .is_ok()
            })
        });
        assert!(sirve, "{f}");
        leidas += 1;
    }
    assert!(leidas > 40, "{leidas}");
}

/// Recorre un evento del juego con esos dados, dejando pasar el tiempo que pida,
/// y devuelve lo que se vio.
fn vivir(c: &crate::ContenidoValidado, m: &mut Mundo, k: &str, dados: Vec<usize>) -> Vec<String> {
    let b = c.eventos().eventos[k].relato.as_ref().unwrap();
    let mut memoria = Memoria::default();
    let mut azar = Dados(dados);
    let mut dicho = vec![];
    let antes = c.instanciar_estado().unwrap().0;
    memoria.mirar_hechos(&antes);
    memoria.mirar_hechos(m);
    let Some(mut e) = b.empezar(k, m, &mut memoria) else {
        return dicho;
    };
    for _ in 0..200 {
        match b
            .seguir(
                &mut e,
                m,
                &mut memoria,
                &c.eventos().nombres,
                &mut azar,
                cambiar,
            )
            .unwrap_or_else(|e| panic!("{k}: {e}"))
        {
            Parada::Fin => return dicho,
            Parada::Esperar(n, unidad) => {
                memoria.esperar(k.into(), e, m.fecha(), n, unidad);
                e = (0..26 * 12)
                    .find_map(|_| {
                        m.avanzar_fecha(desert_tiger_core::Duracion::desde_dias(30))
                            .unwrap();
                        memoria.despertar(m, |_| Some(b))
                    })
                    .expect("el evento se despierta")
                    .1;
            }
            Parada::Mostrar { momentos, .. } => dicho.extend(momentos.into_iter().map(|m| m.texto)),
            Parada::Combatir(_) => b.pelear(&mut e, true).unwrap(),
        }
    }
    panic!("no termina")
}
fn es(m: &Mundo, a: desert_tiger_core::IdActor, que: &str) -> bool {
    m.actor(a)
        .unwrap()
        .caracteristicas()
        .any(|c| c.como_str() == que)
}

/// A cualquiera que caiga, con cualquier resultado, le pasa algo que termina y
/// que deja el mundo entero.
#[test]
fn la_herida_y_el_cautiverio_le_pasan_a_cualquiera() {
    let (c, base) = base();
    let captor = c.claves().actor_por_clave("miraz").unwrap();
    let otro = c.claves().actor_por_clave("zahrim").unwrap();
    let con = |m: &mut Mundo, actor, que: &str| {
        cambiar(
            m,
            vec![OperacionMundo::AnadirCaracteristicaActor {
                actor,
                caracteristica: desert_tiger_core::Caracteristica::nueva(que.into()).unwrap(),
            }],
        )
        .unwrap();
    };
    for a in base.actores().iter().map(|a| a.id()) {
        // El curtido suma en la tabla: los números de abajo son los de los demás.
        if es(&base, a, "muerto") || es(&base, a, "curtido") || base.ubicacion_actor(a).is_none() {
            continue;
        }
        let culpable = if a == captor { otro } else { captor };
        for dado in 0..20 {
            for marca in 0..if dado == 8 { 12 } else { 1 } {
                let mut m = base.clone();
                con(&mut m, a, "herido");
                con(&mut m, a, "incapacitado");
                cambiar(
                    &mut m,
                    vec![OperacionMundo::CrearRelacion {
                        tipo: desert_tiger_core::TipoRelacion::HeridoPor,
                        origen: desert_tiger_core::ExtremoRelacion::Actor(a),
                        destino: desert_tiger_core::ExtremoRelacion::Actor(culpable),
                        mercancia: None,
                    }],
                )
                .unwrap();
                let dados = vec![dado, if dado == 8 { marca } else { 19 }];
                let dicho = vivir(&c, &mut m, "la_herida", dados);
                let mal = es(&m, a, "herido") || es(&m, a, "incapacitado");
                assert!(es(&m, a, "muerto") || !mal, "{dado}");
                assert_eq!(es(&m, a, "muerto"), dado <= 3, "{dado}");
                assert!(a != base.actor_jugador() || !dicho.is_empty());
            }
            if base.preso(a) {
                continue;
            }
            let mut m = base.clone();
            cambiar(
                &mut m,
                vec![OperacionMundo::RegistrarCautiverio {
                    actor: a,
                    captor: culpable,
                }],
            )
            .unwrap();
            vivir(&c, &mut m, "el_cautiverio", vec![dado]);
            assert!(!m.preso(a) || es(&m, a, "muerto"), "{dado}");
        }
    }
}

#[test]
fn nadin_encuentra_a_ashur() {
    let (c, mut m) = base();
    let ashur = c.claves().actor_por_clave("principe_perdido").unwrap();
    let nadin = c.claves().actor_por_clave("sirviente").unwrap();
    let captor = c.claves().actor_por_clave("miraz").unwrap();
    cambiar(
        &mut m,
        vec![OperacionMundo::RegistrarCautiverio {
            actor: ashur,
            captor,
        }],
    )
    .unwrap();
    let dicho = vivir(&c, &mut m, "nadin_no_dejo_de_buscar", vec![]);
    assert_eq!(dicho.len(), 5, "{dicho:?}");
    assert!(!m.preso(ashur));
    assert_eq!(m.lider_de(nadin), Some(ashur));
}

#[test]
fn los_dados_las_tablas_y_lo_que_eligen_los_demas() {
    let (c, _) = base();
    let probar = |cuerpo: &str, dados: Vec<usize>, elige: &str| {
        let (_, mut m) = base();
        let texto = format!("# Prueba\nCuando: termina una acción\n\n== Uno ==\n{cuerpo}");
        let b = leer(&c, &texto).unwrap();
        let mut memoria = Memoria::default();
        let mut azar = Dados(dados);
        let mut e = b.empezar("prueba", &m, &mut memoria).unwrap();
        let mut dicho = vec![];
        loop {
            match b
                .seguir(
                    &mut e,
                    &mut m,
                    &mut memoria,
                    &c.eventos().nombres,
                    &mut azar,
                    cambiar,
                )
                .unwrap()
            {
                Parada::Mostrar {
                    momentos, opciones, ..
                } => {
                    dicho.extend(momentos.into_iter().map(|m| m.texto));
                    dicho.extend(opciones.iter().map(|(_, t)| format!("* {t}")));
                    if let Some((i, _)) = opciones.iter().find(|(_, t)| t.starts_with(elige)) {
                        b.elegir(&mut e, *i).unwrap();
                    }
                }
                _ => return dicho.join("|"),
            }
        }
    };
    // El nombre de la escena termina donde empieza otra condición.
    let paso = "- Si: ya pasó Uno y Nadin está vivo
  Las dos.
- Si: ya pasó Uno y Nadin está en un lugar civilizado
  Tampoco.
-> Fin
";
    assert_eq!(probar(paso, vec![], ""), "Las dos.");
    let tabla = "Tabla: dado de 6
  Resta 2 si: Nadin está vivo
  1 a 3: Bajo.
  4: Medio.
  5 a 6: Alto.
-> Fin
";
    assert_eq!(probar(tabla, vec![0], ""), "Bajo.");
    assert_eq!(probar(tabla, vec![4], ""), "Bajo.");
    assert_eq!(probar(tabla, vec![5], ""), "Medio.");
    let dado = "Dado: parejo
Ayuda: Nadin está vivo
Sale bien:
  Bien.
Sale mal:
  Mal.
-> Fin
";
    assert_eq!(probar(dado, vec![89], ""), "Bien.");
    assert_eq!(probar(dado, vec![90], ""), "Mal.");
    let npc = "Elige: Nadin
* Irse
  Un NPC lo elige: nunca
  Se fue.
* Quedarse
  Se quedó.
-> Fin
";
    assert_eq!(probar(npc, vec![0], ""), "Se quedó.");
    let porque = "¿Y?
* Abrir la cerradura
  Si: Nadin va en el grupo
  Te ayuda.
* Nada
  Seguís.
-> Fin
";
    assert_eq!(
        probar(porque, vec![], "Nada"),
        "¿Y?|* Abrir la cerradura (Nadin)|* Nada|Seguís."
    );
}

/// El jugador se entera de la fiebre de los suyos, no de la de sus enemigos.
#[test]
fn la_fiebre_se_ve_solo_en_el_grupo() {
    let (c, base) = base();
    for (k, visible) in [("sirviente", true), ("samir", false)] {
        let mut m = base.clone();
        let actor = c.claves().actor_por_clave(k).unwrap();
        cambiar(
            &mut m,
            vec![OperacionMundo::AnadirCaracteristicaActor {
                actor,
                caracteristica: desert_tiger_core::Caracteristica::nueva("herido".into()).unwrap(),
            }],
        )
        .unwrap();
        assert_eq!(
            !vivir(&c, &mut m, "la_herida", vec![12]).is_empty(),
            visible
        );
    }
}

#[test]
fn una_prueba_cuesta_lo_mismo_en_un_evento_que_en_el_tablero() {
    let (c, _) = base();
    let pruebas = &c.eventos().nombres.pruebas;
    for (nombre, dificultad) in desert_tiger_core::encuentros::dificultades_del_tablero() {
        let p = pruebas.iter().find(|p| p.nombre == nombre).expect(nombre);
        assert_eq!(p.dificultad, dificultad, "{nombre}");
    }
}
#[test]
fn las_pruebas_miran_a_quien_las_hace() {
    let (c, mut m) = base();
    let evento = |prueba: &str| {
        format!(
            "# Prueba\nCuando: termina una acción\nProtagonista: Ashur\n\n== Uno ==\nHola.\n\n* Probar\n  Prueba: {prueba}\n  Sale bien: Bien, {{quien la hizo}}.\n  Sale mal: Mal, {{quien la hizo}}.\n  -> Fin\n* Nada\n  -> Fin\n"
        )
    };
    let actor = |k: &str| c.claves().actor_por_clave(k).unwrap();
    let (ashur, nadin) = (actor("principe_perdido"), actor("sirviente"));
    let nombre = |a| {
        c.eventos()
            .nombres
            .nombre(ExtremoRelacion::Actor(a))
            .to_owned()
    };
    // El dado más bajo que alcanza.
    let hace_falta = |m: &Mundo, prueba: &str| {
        let b = leer(&c, &evento(prueba)).unwrap();
        for dado in 0..20 {
            let mut m = m.clone();
            let mut memoria = Memoria::default();
            let mut azar = Dados(vec![dado]);
            let mut e = b.empezar("prueba", &m, &mut memoria).unwrap();
            loop {
                match b
                    .seguir(
                        &mut e,
                        &mut m,
                        &mut memoria,
                        &c.eventos().nombres,
                        &mut azar,
                        cambiar,
                    )
                    .unwrap()
                {
                    Parada::Mostrar {
                        momentos, opciones, ..
                    } => {
                        if let Some((_, quien)) =
                            momentos.iter().find_map(|m| m.texto.split_once("Bien, "))
                        {
                            return Some((dado + 1, quien.trim_end_matches('.').to_owned()));
                        }
                        if let Some((i, _)) = opciones.first() {
                            if opciones.len() == 1 {
                                return None;
                            }
                            b.elegir(&mut e, *i).unwrap();
                        }
                    }
                    _ => break,
                }
            }
        }
        None
    };
    let poner = |m: &mut Mundo, a, que: &str| {
        cambiar(
            m,
            vec![OperacionMundo::AnadirCaracteristicaActor {
                actor: a,
                caracteristica: Caracteristica::nueva(que.into()).unwrap(),
            }],
        )
        .unwrap();
    };
    assert_eq!(
        hace_falta(&m, "derribar una puerta"),
        Some((17, nombre(ashur)))
    );
    // Nadin es músico, y nadie es cerrajero: esa opción no aparece.
    assert_eq!(
        hace_falta(&m, "animar con música"),
        Some((8, nombre(nadin)))
    );
    assert_eq!(hace_falta(&m, "forzar una cerradura"), None);
    poner(&mut m, nadin, "fuerte");
    assert_eq!(
        hace_falta(&m, "derribar una puerta"),
        Some((13, nombre(nadin)))
    );
    // Ashur es caballero, con escudo; Dahran es fuerte.
    assert_eq!(
        hace_falta(&m, "pelear mano a mano con Dahran"),
        Some((9, nombre(ashur)))
    );
    // A un esclavo le sacaron el escudo.
    let mut esclavo = m.clone();
    cambiar(
        &mut esclavo,
        vec![OperacionMundo::RegistrarEsclavitud {
            actor: ashur,
            amo: actor("zahrim"),
        }],
    )
    .unwrap();
    assert_eq!(
        hace_falta(&esclavo, "pelear mano a mano con Dahran"),
        Some((11, nombre(ashur)))
    );
    assert_eq!(
        hace_falta(&m, "convencer a Dahran"),
        Some((11, nombre(ashur)))
    );
    cambiar(
        &mut m,
        vec![OperacionMundo::CrearRelacion {
            tipo: TipoRelacion::AmigoDe,
            origen: ExtremoRelacion::Actor(actor("dahran")),
            destino: ExtremoRelacion::Actor(ashur),
            mercancia: None,
        }],
    )
    .unwrap();
    assert_eq!(
        hace_falta(&m, "convencer a Dahran"),
        Some((7, nombre(ashur)))
    );
    for (prueba, dice) in [
        ("derribar una puert", "derribar una puerta"),
        ("convencer", "falta con quién"),
        ("trepar a Dahran", "no se le hace a nadie"),
    ] {
        let e = leer(&c, &evento(prueba)).unwrap_err();
        assert!(e.contains(dice), "{e}");
    }
}

/// Los capítulos de «La guerra de otros»: se llega a todas las escenas, y
/// ninguna partida se traba.
#[test]
fn se_llega_a_todas_las_escenas_de_la_guerra_de_otros() {
    let (c, _) = base();
    let preparacion = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../content/caminos/a_bordo.evento"),
    )
    .unwrap();
    let cuenta = caminos::recorrer(
        &c,
        &preparacion,
        &["el_banco", "la_cubierta", "las_velas"],
        5000,
    )
    .unwrap();
    assert_eq!(cuenta.matches("empieza en 100.0 %").count(), 3, "{cuenta}");
    assert!(!cuenta.contains("No se llegó nunca"), "{cuenta}");
}

#[test]
fn lo_que_se_dice_en_un_final_no_se_parte() {
    let (c, mut m) = base();
    let dicho = recorrer(
        &c,
        &mut m,
        "# Prueba\nCuando: termina una acción\nProtagonista: Ashur\n\n== Uno ==\nPrueba: trepar\nSale bien -> Dos\nSale mal: Te caés desde\nmuy arriba.\n  -> Dos\n\n== Dos ==\nFin.\n-> Fin\n",
        "",
    );
    assert_eq!(dicho, ["Te caés desde muy arriba.", "Fin."]);
}

/// El fondo dura una escena y el equipo sigue; lo pedido para uno manda sobre
/// lo pedido para todos.
#[test]
fn el_fondo_dura_una_escena_y_el_equipo_todo_el_evento() {
    use crate::eventos::FondoEvento;
    use crate::eventos::decorado::Vestuario;
    let (c, mut m) = base();
    let b = leer(
        &c,
        "# P\nCuando: termina una acción\nProtagonista: Ashur\n\n== Uno ==\nFondo: rojo\nEquipo: pesado\nEquipo de Nadin: malla, casco abierto y hacha\nHola.\n-> Dos\n\n== Dos ==\nChau.\nEquipo: como siempre\n\nOtra vez.\n-> Fin\n",
    )
    .unwrap();
    let mut memoria = Memoria::default();
    let mut e = b.empezar("p", &m, &mut memoria).unwrap();
    let mut vistos = vec![];
    while let Parada::Mostrar { momentos, .. } = b
        .seguir(
            &mut e,
            &mut m,
            &mut memoria,
            &c.eventos().nombres,
            &mut Dados(vec![]),
            |_, _| Ok(()),
        )
        .unwrap()
    {
        vistos.extend(momentos.into_iter().map(|m| m.decorado));
    }
    assert_eq!(vistos.len(), 3);
    assert_eq!(vistos[0].fondo, Some(FondoEvento::Rojo));
    assert_eq!(vistos[1].fondo, None);
    let nadin = c.claves().actor_por_clave("sirviente").unwrap();
    let ashur = m.actor_jugador();
    let nada = crate::EquipoPuesto::default();
    for d in &vistos[..2] {
        assert_eq!(d.equipo, Some(Vestuario::Pesado));
        let puesto = d.puesto(nadin, nada, true).unwrap();
        assert_eq!(puesto.armadura, Some(crate::Armadura::Malla));
        let puesto = d.puesto(ashur, nada, true).unwrap();
        assert!(puesto.casco.is_some() && puesto.escudo.is_some() && puesto.en_la_mano.is_some());
        // El preso que no es del grupo no se arma.
        assert_eq!(d.puesto(ashur, nada, false), None);
    }
    assert_eq!(vistos[2].puesto(nadin, nada, true), None);
    for malo in [
        "Fondo: verde",
        "Equipo: pesadísimo",
        "Equipo de Nadie: nada",
    ] {
        let texto =
            format!("# P\nCuando: termina una acción\n\n== Uno ==\n{malo}\nHola.\n-> Fin\n");
        assert!(leer(&c, &texto).is_err(), "{malo}");
    }
}

#[test]
fn un_evento_en_el_mundo_empieza_termina_y_queda() {
    let (c, mut m) = base();
    let dicho = recorrer(
        &c,
        &mut m,
        "# Prueba
Cuando: termina una acción
Si: la guerra del Mar del Viento no empezó

== Uno ==
> la guerra del Mar del Viento empieza
// Otra vez no hace nada: ya está ocurriendo.
> la guerra del Mar del Viento empieza
> Zahrim luchó en la guerra del Mar del Viento
- Si: la guerra del Mar del Viento sigue y Zahrim luchó en la guerra del Mar del Viento
  Sigue {la guerra del Mar del Viento}.
> La guerra del Mar del Viento termina con una tregua
- Si: la guerra del Mar del Viento terminó con la victoria de Zarabad
  Ganó Zahrim.
- Si: la guerra del Mar del Viento terminó con una tregua y no sigue
  Hay tregua.
- Si: Zahrim luchó en la guerra del Mar del Viento
  Zahrim estuvo.
-> Fin
",
        "",
    );
    assert_eq!(
        dicho,
        [
            "Sigue la guerra del Mar del Viento.",
            "Hay tregua.",
            "Zahrim estuvo."
        ]
    );
    let [guerra] = m.eventos() else {
        panic!("{:?}", m.eventos())
    };
    let ficha = crate::fichas::proyectar(&m, &c, ExtremoRelacion::Evento(guerra.id())).unwrap();
    assert_eq!(ficha.nombre, "La guerra del Mar del Viento");
    assert!(ficha.biografia.unwrap().ends_with(", con una tregua."));
    assert_eq!(ficha.entradas.len(), 1);
    // Lo mal escrito se avisa al cargar.
    for (mal, aviso) in [
        ("terminó con una tregwa", "«con una tregua»"),
        ("está vivo y arde", "no entiendo"),
    ] {
        let e = leer(
            &c,
            &format!("# P\nCuando: termina una acción\nSi: la guerra del Mar del Viento {mal}\n\n== Uno ==\nHola.\n-> Fin\n"),
        )
        .unwrap_err();
        assert!(e.contains(aviso), "{e}");
    }
}
