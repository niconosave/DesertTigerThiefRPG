//! Los momentos de una acción: qué fue, quién la hizo y cómo salió, la haga el
//! jugador o un NPC.
use super::*;

/// Una partida con esos eventos, y lo que se mostró al ir a un lugar.
fn contar(p: &mut Partida) -> Vec<String> {
    let mut dicho = vec![];
    for _ in 0..500 {
        match p.vista() {
            VistaSesion::Disponible(_) => return dicho,
            VistaSesion::PresentandoEvento(v) => dicho.push(v.texto),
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
        acampar(&mut p);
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
