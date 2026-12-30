//! La economía de comentarios (contrato 24, §7): cuánto hablaron los
//! personajes hace poco, para todo el juego. Los comentarios suman; las
//! frases de la reunión no. Pasado el límite, cada comentario se juega al
//! azar, cada vez más difícil, para que se callen de a poco.
use std::collections::VecDeque;
use std::time::Instant;

/// Hasta acá, los comentarios salen siempre.
pub(crate) const LIMITE: f64 = 8.0;
/// Cuánto baja la cuenta por minuto real.
pub(crate) const BAJA_POR_MINUTO: f64 = 2.0;
/// Pasarse por esto o más: no sale nunca.
const EXCESO_MAXIMO: usize = 8;
/// Cuántas entradas dichas se recuerdan, para no repetirlas.
const RECORDADAS: usize = 20;

#[derive(Debug)]
pub(crate) struct Economia {
    inicio: Instant,
    cuenta: f64,
    /// Cuándo se bajó la cuenta por última vez, en milisegundos desde
    /// `inicio`.
    ultima: u64,
    recientes: VecDeque<usize>,
}

impl Default for Economia {
    fn default() -> Self {
        Self {
            inicio: Instant::now(),
            cuenta: 0.0,
            ultima: 0,
            recientes: VecDeque::new(),
        }
    }
}

impl Economia {
    /// El reloj real, en milisegundos desde que empezó la partida.
    pub(crate) fn ahora(&self) -> u64 {
        u64::try_from(self.inicio.elapsed().as_millis()).unwrap_or(u64::MAX)
    }
    /// Las entradas de comentarios dichas hace poco.
    pub(crate) fn recientes(&self) -> &VecDeque<usize> {
        &self.recientes
    }
    /// Si sale el comentario `entrada`, de `lineas` líneas, a la hora
    /// `ahora`. Si sale, lo cuenta y lo recuerda; si no, nada cambia.
    /// `azar(n)` elige entre 0 y n − 1.
    pub(crate) fn hablar(
        &mut self,
        entrada: usize,
        lineas: usize,
        ahora: u64,
        azar: impl FnOnce(usize) -> Option<usize>,
    ) -> bool {
        let minutos = ahora.saturating_sub(self.ultima) as f64 / 60_000.0;
        self.cuenta = (self.cuenta - minutos * BAJA_POR_MINUTO).max(0.0);
        self.ultima = self.ultima.max(ahora);
        let total = self.cuenta + lineas as f64;
        if total > LIMITE {
            let exceso = (total - LIMITE).ceil() as usize;
            if exceso >= EXCESO_MAXIMO {
                return false;
            }
            // Sale con probabilidad (8 − exceso) / 8.
            match azar(EXCESO_MAXIMO) {
                Some(tiro) if tiro < EXCESO_MAXIMO - exceso => {}
                _ => return false,
            }
        }
        self.cuenta = total;
        self.recientes.push_back(entrada);
        if self.recientes.len() > RECORDADAS {
            self.recientes.pop_front();
        }
        true
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Contrato 24, §7: hasta el límite sale siempre; pasándose por 8, nunca;
    /// con cuatro minutos callados, vuelve a salir.
    #[test]
    fn la_economia_acumula_y_se_calla_de_a_poco() {
        let mut e = Economia::default();
        let sale_siempre = |_: usize| Some(EXCESO_MAXIMO - 1);
        let nunca_falla = |_: usize| Some(0);
        for i in 0..4 {
            assert!(e.hablar(i, 2, 0, sale_siempre));
        }
        // Pasado el límite, depende del tiro.
        assert!(!e.hablar(9, 1, 0, |_| Some(EXCESO_MAXIMO - 1)));
        assert!(e.hablar(9, 1, 0, nunca_falla));
        // 9 + 7 = 16: se pasa por 8, no sale ni con el mejor tiro.
        assert!(!e.hablar(10, 7, 0, nunca_falla));
        // Cuatro minutos y medio: la cuenta vuelve a cero.
        assert!(e.hablar(11, 8, 270_000, sale_siempre));
        assert_eq!(e.recientes().len(), 6);
    }
}
