//! La boca al hablar (PLAN-2026-104). Recorre la frase por dentro, sin
//! mostrarla de a poco, y por cada letra elige un dibujo con algo de azar,
//! para que no sea un bucle. Es solo visual: no usa el azar de la partida.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use desert_tiger_app::FormaBoca;

/// Unas 12 letras por segundo.
pub(crate) const MS_POR_LETRA: u64 = 80;
/// Cada cuánto puede cambiar el dibujo.
const MS_POR_DIBUJO: u64 = 100;

/// Cuánto dura la frase dicha, en milisegundos.
pub(crate) fn duracion_ms(texto: &str) -> u64 {
    texto.chars().count() as u64 * MS_POR_LETRA
}

/// En qué dibujo va la boca: cambia cada `MS_POR_DIBUJO`.
pub(crate) fn paso_de(ms: u64) -> u64 {
    ms / MS_POR_DIBUJO
}

/// La boca a los `ms` de empezar la frase; `None` es la boca cerrada.
pub(crate) fn forma_boca(texto: &str, ms: u64, semilla: u64) -> Option<FormaBoca> {
    let paso = paso_de(ms);
    let letras: Vec<char> = texto.chars().collect();
    let i = usize::try_from(paso * MS_POR_DIBUJO / MS_POR_LETRA).ok()?;
    let letra = sin_tilde(*letras.get(i)?);
    if !letra.is_alphabetic() {
        return None;
    }
    let mut hash = DefaultHasher::new();
    (semilla, paso).hash(&mut hash);
    let azar = hash.finish() % 100;
    if grita(texto) && azar < 50 {
        return Some(FormaBoca::Abierta);
    }
    let fin_de_palabra = letras.get(i + 1).is_none_or(|c| !c.is_alphabetic());
    use FormaBoca::{Abierta, Dientes, U};
    Some(match letra {
        'u' => elegir(azar, [(85, U), (100, Abierta)]),
        'o' if fin_de_palabra => elegir(azar, [(80, U), (100, Abierta)]),
        'a' | 'e' | 'o' => elegir(azar, [(75, Abierta), (100, Dientes)]),
        's' | 'z' | 'c' | 't' | 'd' | 'i' => elegir(azar, [(80, Dientes), (90, Abierta), (100, U)]),
        _ => elegir(azar, [(34, Abierta), (67, Dientes), (100, U)]),
    })
}

fn elegir<const N: usize>(azar: u64, tramos: [(u64, FormaBoca); N]) -> FormaBoca {
    tramos
        .iter()
        .find(|(hasta, _)| azar < *hasta)
        .map_or(tramos[N - 1].1, |(_, forma)| *forma)
}

/// Alguien grita si la frase tiene «¡!» o está toda en mayúsculas.
pub(crate) fn grita(texto: &str) -> bool {
    let mut letras = texto.chars().filter(|c| c.is_alphabetic()).peekable();
    texto.contains(['!', '¡']) || (letras.peek().is_some() && letras.all(char::is_uppercase))
}

fn sin_tilde(c: char) -> char {
    match c.to_lowercase().next().unwrap_or(c) {
        'á' => 'a',
        'é' => 'e',
        'í' => 'i',
        'ó' => 'o',
        'ú' | 'ü' => 'u',
        otra => otra,
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn la_boca_sigue_el_texto_y_se_cierra_al_terminar() {
        // En el espacio entre palabras y después del final, cerrada.
        assert_eq!(forma_boca("ab cd", 200, 1), None);
        assert_eq!(forma_boca("ab cd", duracion_ms("ab cd"), 1), None);
        // En una letra, alguno de los dibujos; con «¡!», casi siempre abierta.
        assert!(forma_boca("ab cd", 0, 1).is_some());
        let abiertas = (0..40)
            .filter(|&p| forma_boca("¡Vamos ya!", 200, p) == Some(FormaBoca::Abierta))
            .count();
        assert!(abiertas > 20);
    }
}
