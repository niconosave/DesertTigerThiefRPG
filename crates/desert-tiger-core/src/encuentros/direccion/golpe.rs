//! Cómo golpear (contrato 18, §4.1): a quién lo eligió ya la IA; acá elige
//! con qué arma y si va a la persona o al escudo, con las preguntas que le
//! responden las reglas (`equipo.rs`).
use super::super::*;
use crate::encuentros::equipo::{
    self, Encaro, caras_escudo, caras_herida, golpes_para_incapacitar, golpes_para_romper,
};

/// Intentos promedio, como fracción `golpes · 20 / caras` sin el 20: se
/// comparan cruzando, sin flotantes. `None` si con esas caras no se llega.
#[derive(Clone, Copy, Debug)]
pub(in crate::encuentros) struct Costo {
    pub num: u64,
    pub den: u64,
}

impl Costo {
    fn de(golpes: u8, caras: u8) -> Option<Self> {
        match (golpes, caras) {
            (0, _) => Some(Self { num: 0, den: 1 }),
            (_, 0) => None,
            (g, c) => Some(Self {
                num: u64::from(g),
                den: u64::from(c),
            }),
        }
    }
    fn mas(self, otro: Self) -> Self {
        Self {
            num: self.num * otro.den + otro.num * self.den,
            den: self.den * otro.den,
        }
    }
    /// `self` cuesta menos que `otro`.
    fn menor(self, otro: Self) -> bool {
        self.num * otro.den < otro.num * self.den
    }
    fn igual(self, otro: Self) -> bool {
        self.num * otro.den == otro.num * self.den
    }
}

/// Con qué conviene en un tramo: el de menor costo; en empate, el de más
/// heridas y después el que viene antes (la principal).
fn mejor(medios: &[Medio], costo: impl Fn(Medio) -> Option<Costo>) -> Option<(Medio, Costo)> {
    let mut elegida: Option<(Medio, Costo)> = None;
    for &a in medios {
        let Some(c) = costo(a) else { continue };
        let gana = match elegida {
            None => true,
            Some((b, d)) => c.menor(d) || (c.igual(d) && equipo::heridas(a) > equipo::heridas(b)),
        };
        if gana {
            elegida = Some((a, c));
        }
    }
    elegida
}

/// Los golpes con unas armas de mano. Sin ninguna, no hay camino que
/// cueste: se pega con la mano vacía.
pub(in crate::encuentros) fn a_mano(armas: &[Arma]) -> Vec<Medio> {
    armas.iter().map(|&a| Medio::Arma(a)).collect()
}

/// Elige cómo golpear con `armas` (la principal primero): el camino con
/// menos intentos promedio para dejarlo fuera de combate, directo o
/// rompiendo antes el escudo. En empate, la persona. El casco no cuenta.
pub(in crate::encuentros) fn elegir_golpe(e: &Encaro, armas: &[Arma]) -> FormaDeGolpe {
    elegir(e, &a_mano(armas)).0
}

/// La forma elegida con `medios` (golpes o tiros) y lo que cuesta su
/// camino, en intentos sobre caras; `None` si ningún camino llega.
pub(in crate::encuentros) fn elegir(e: &Encaro, medios: &[Medio]) -> (FormaDeGolpe, Option<Costo>) {
    let defensor = e.defensor;
    let directo = mejor(medios, |a| {
        Costo::de(
            golpes_para_incapacitar(&defensor, a),
            caras_herida(e, a, true),
        )
    });
    let a_la_persona = |medio| FormaDeGolpe {
        medio,
        al_escudo: false,
    };
    let persona = |d: Option<(Medio, Costo)>| {
        (
            a_la_persona(
                d.map(|(a, _)| a)
                    .or(medios.first().copied())
                    .unwrap_or(Medio::Desarmado),
            ),
            d.map(|(_, c)| c),
        )
    };
    if !equipo::escudo_en_juego(e) {
        return persona(directo);
    }
    // Solo va al escudo lo que puede dañarlo.
    let romper = mejor(medios, |a| {
        equipo::dano_escudo(a)?;
        Costo::de(golpes_para_romper(&defensor.equipo, a), caras_escudo(a))
    });
    let despues = mejor(medios, |a| {
        Costo::de(
            golpes_para_incapacitar(&defensor, a),
            caras_herida(e, a, false),
        )
    });
    let por_el_escudo = romper.zip(despues).map(|((a, c), (_, d))| (a, c.mas(d)));
    let al_escudo = |medio, c| {
        (
            FormaDeGolpe {
                medio,
                al_escudo: true,
            },
            Some(c),
        )
    };
    match (directo, por_el_escudo) {
        (Some((_, c)), Some((a, d))) if d.menor(c) => al_escudo(a, d),
        (None, Some((a, d))) => al_escudo(a, d),
        (d, _) => persona(d),
    }
}

/// Cuánto de dejarlo fuera de combate hace cada intento, con lo que
/// salvan sus piezas; 0 si no hay camino.
fn rinde(e: &Encaro, medios: &[Medio]) -> f64 {
    let (forma, Some(costo)) = elegir(e, medios) else {
        return 0.0;
    };
    let pasa: f64 = equipo::caras_salvacion(e, forma.medio)
        .map(|c| f64::from(20 - c) / 20.0)
        .product();
    costo.den as f64 / (20.0 * costo.num.max(1) as f64) * pasa
}

impl Encuentro {
    /// Cómo golpea `i` a `j` en `fichas`: con qué arma y adónde.
    pub(in crate::encuentros) fn como_golpear(
        &self,
        fichas: &[Ficha],
        i: usize,
        j: usize,
    ) -> FormaDeGolpe {
        // Solo las armas que llegan a `j` (§5).
        let (a, b) = (fichas[i].posicion, fichas[j].posicion);
        let armas: Vec<Arma> = fichas[i]
            .equipo
            .armas()
            .filter(|&arma| self.llega(a, b, Some(arma)))
            .collect();
        elegir_golpe(&self.encaro(fichas, i, j), &armas)
    }

    /// Si `i` le llega a pegar a `j` en `fichas` con alguna de sus armas.
    pub(in crate::encuentros) fn alcanza(&self, fichas: &[Ficha], i: usize, j: usize) -> bool {
        let (a, b) = (fichas[i].posicion, fichas[j].posicion);
        self.contacto(a, b)
            || (Self::alcance_golpe(&fichas[i]) >= 2
                && fichas[i]
                    .equipo
                    .armas()
                    .any(|arma| self.llega(a, b, Some(arma))))
    }

    /// El intento de atacar a `j`, con la forma que elige la IA.
    pub(in crate::encuentros) fn atacar(&self, i: usize, j: usize) -> Intento {
        Intento::Atacar(j, self.como_golpear(&self.fichas, i, j))
    }

    /// Si a `i` le rinde más quedarse tirando que ir a pelear (contrato 23,
    /// §9.1): lo que hiere al mejor blanco en la ventana de una carrera,
    /// tirando o a mano después de llegar.
    pub(in crate::encuentros) fn se_queda_tirando(&self, i: usize) -> bool {
        let Some(Intento::Tirar(j, forma)) = self.tiro_desde_el_lugar(i) else {
            return false;
        };
        let f = &self.fichas[i];
        let ventana = u32::from(super::postura::CARRERA);
        let mut encaro = self.encaro(&self.fichas, i, j);
        encaro.cobertura = self.cobertura(f.posicion, self.fichas[j].posicion);
        let tiros = ventana.min(u32::from(f.equipo.municion()));
        let tirar = rinde(&encaro, &[forma.medio]) * f64::from(tiros);
        let mano = self.encaro(&self.fichas, i, j);
        let armas: Vec<Arma> = f.equipo.armas().collect();
        let alcance = u32::from(Self::alcance_golpe(f));
        let pasos =
            u32::from(distancia(f.posicion, self.fichas[j].posicion)).saturating_sub(alcance);
        let pelear = rinde(&mano, &a_mano(&armas)) * f64::from(ventana.saturating_sub(pasos));
        tirar >= pelear
    }

    /// El tiro de quien se queda en su lugar (contrato 23, §7): al rival
    /// que puede, sin un compañero pegado (el miedo a herirlo), al que menos
    /// tiros cuesta dejar fuera de combate; en empate, el más herido.
    pub(in crate::encuentros) fn tiro_desde_el_lugar(&self, i: usize) -> Option<Intento> {
        let arma = self.fichas[i].equipo.distancia?;
        let mut mejor: Option<(usize, FormaDeGolpe, Costo)> = None;
        for j in 0..self.fichas.len() {
            if !self.puede_tirar(&self.fichas, i, j)
                || !self.companeros_pegados(&self.fichas, i, j).is_empty()
            {
                continue;
            }
            let mut encaro = self.encaro(&self.fichas, i, j);
            encaro.cobertura = self.cobertura(self.fichas[i].posicion, self.fichas[j].posicion);
            let (forma, Some(costo)) = elegir(&encaro, &[Medio::Tiro(arma)]) else {
                continue;
            };
            let gana = match mejor {
                None => true,
                Some((k, _, c)) => {
                    costo.menor(c)
                        || (costo.igual(c) && self.fichas[j].golpes > self.fichas[k].golpes)
                }
            };
            if gana {
                mejor = Some((j, forma, costo));
            }
        }
        mejor.map(|(j, forma, _)| Intento::Tirar(j, forma))
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::encuentros::equipo::Lado;

    fn encaro(atacante: Equipo, defensor: Equipo) -> Encaro {
        let lado = |equipo| Lado {
            ataque: 0,
            defensa: 0,
            golpes: 0,
            equipo,
            con_el_arco: false,
        };
        Encaro {
            atacante: lado(atacante),
            defensor: lado(defensor),
            companeros: 0,
            desprevenido: false,
            cobertura: Cobertura::Ninguna,
        }
    }

    /// La tabla del diseño (§6): escudo mediano, sin rasgos, sano.
    #[test]
    fn elige_el_camino_mas_corto_como_la_tabla_del_diseno() {
        let con = |arma| Equipo {
            principal: Some(arma),
            ..Equipo::default()
        };
        let defensor = |armadura| Equipo {
            principal: Some(Arma::Espada),
            escudo: Some(Escudo::Mediano),
            armadura,
            ..Equipo::default()
        };
        let al_escudo = |arma, armadura| {
            elegir_golpe(&encaro(con(arma), defensor(armadura)), &[arma]).al_escudo
        };
        assert!(!al_escudo(Arma::Lanza, None));
        assert!(al_escudo(Arma::Lanza, Some(Armadura::Coraza)));
        assert!(al_escudo(Arma::Hacha, Some(Armadura::Coraza)));
        assert!(al_escudo(Arma::Hacha, Some(Armadura::Malla)));
        assert!(!al_escudo(Arma::Maza, Some(Armadura::Coraza)));
        assert!(al_escudo(Arma::Maza, Some(Armadura::GambesonMalla)));
        assert!(!al_escudo(Arma::Espada, None));
        // Escudo grande, sin armadura: la lanza va a la persona.
        let grande = Equipo {
            escudo: Some(Escudo::Grande),
            ..defensor(None)
        };
        assert!(!elegir_golpe(&encaro(con(Arma::Lanza), grande), &[Arma::Lanza]).al_escudo);
        // Con dos armas, cada tramo usa la mejor; contra el incapacitado no
        // hay escudo en juego.
        let mut e = encaro(con(Arma::Lanza), defensor(Some(Armadura::Coraza)));
        e.defensor.golpes = 2;
        let forma = elegir_golpe(&e, &[Arma::Lanza, Arma::Espada]);
        assert!(!forma.al_escudo);
        // Contra el desprevenido tampoco.
        let mut e = encaro(con(Arma::Lanza), defensor(Some(Armadura::Coraza)));
        e.desprevenido = true;
        assert!(!elegir_golpe(&e, &[Arma::Lanza]).al_escudo);
        // Desarmado.
        let forma = elegir_golpe(&encaro(Equipo::default(), defensor(None)), &[]);
        assert_eq!(forma.medio, Medio::Desarmado);
    }
}
