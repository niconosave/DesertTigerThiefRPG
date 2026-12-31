use super::ejecutar::{Memoria, Parada};
use super::*;
use desert_tiger_core::{Mundo, OperacionMundo};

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
    let mut e = b.empezar(m, &memoria).expect("ocurre");
    let mut dicho = vec![];
    for _ in 0..50 {
        match b
            .seguir(&mut e, m, &mut memoria, &c.eventos().nombres, cambiar)
            .unwrap()
        {
            Parada::Fin => return dicho,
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
        ("Tabla: dado de 6\n-> Fin", "todavía no está"),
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
        leer(&c, &texto).unwrap_or_else(|e| panic!("{f}: {e}"));
        cambios += 1;
    }
    assert!(cambios > 20);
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
