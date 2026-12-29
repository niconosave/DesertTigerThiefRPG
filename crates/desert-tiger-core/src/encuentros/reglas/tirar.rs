//! El tiro con un arma a distancia (contrato 23, §5): si se puede tirar, a
//! quiénes pone en riesgo y qué cubre al blanco. La IA elige con estas
//! mismas preguntas.
use super::super::*;
use crate::encuentros::equipo::{self, Encaro, Lado};
use crate::encuentros::vigilancia::cobertura_con;

impl Encuentro {
    /// La distancia de un tiro: la mayor diferencia en los tres ejes, como
    /// el cubo de golpe.
    pub(in crate::encuentros) fn distancia_tiro(a: Posicion, b: Posicion) -> u16 {
        distancia(a, b).max(u16::from(a.z.abs_diff(b.z)))
    }

    /// Si `i` le puede tirar a `j` con lo que hay en `fichas`.
    pub(in crate::encuentros) fn puede_tirar(&self, fichas: &[Ficha], i: usize, j: usize) -> bool {
        let (f, t) = (&fichas[i], &fichas[j]);
        let Some(arma) = f.equipo.distancia else {
            return false;
        };
        // El que tira: ya pelea, no carga a nadie, no corre, tiene con qué y
        // ningún rival pegado.
        f.pelea()
            && self.peleando(f)
            && !fichas.iter().any(|c| c.transportado_por == Some(f.id))
            && !self.corriendo(f.id)
            && f.equipo.municion() > 0
            && !fichas.iter().any(|r| {
                r.aliado != f.aliado && r.pelea() && self.contacto(r.posicion, f.posicion)
            })
            // El blanco: un rival que pelea o está en el piso, ubicado, al
            // alcance y con la línea libre. La gente no tapa el tiro.
            && t.aliado != f.aliado
            && (t.pelea() || t.derribado)
            && self.ubicado(f.id, t.id)
            && Self::distancia_tiro(f.posicion, t.posicion) <= arma.alcance()
            && self.linea_libre(f.posicion, t.posicion)
    }

    /// El intento de tiro sigue en pie al resolverse: la regla, con su
    /// propia arma, y al escudo solo lo que puede dañarlo.
    pub(super) fn tiro_valido(
        &self,
        fichas: &[Ficha],
        i: usize,
        j: usize,
        forma: FormaDeGolpe,
    ) -> bool {
        self.puede_tirar(fichas, i, j)
            && forma.medio.tiro() == fichas[i].equipo.distancia
            && (!forma.al_escudo || equipo::dano_escudo(forma.medio).is_some())
    }

    /// Los compañeros de `i` pegados a `j`: el desvío los puede herir, y por
    /// eso la IA no tira (contrato 23, §5.2). También el que está en el
    /// piso y el cautivo.
    pub(in crate::encuentros) fn companeros_pegados(
        &self,
        fichas: &[Ficha],
        i: usize,
        j: usize,
    ) -> Vec<usize> {
        (0..fichas.len())
            .filter(|&k| {
                let c = &fichas[k];
                k != i
                    && c.aliado == fichas[i].aliado
                    && !c.salio
                    && c.golpes < 3
                    && self.contacto(c.posicion, fichas[j].posicion)
            })
            .collect()
    }

    /// Lo que cubre a quien está en `hasta` de un tiro desde `desde` (§5.3).
    pub(in crate::encuentros) fn cobertura(&self, desde: Posicion, hasta: Posicion) -> Cobertura {
        cobertura_con(desde, hasta, |q| self.cubre_en(q))
    }

    /// Lo que cubre una casilla puesta delante del blanco: la aspillera,
    /// un mueble o un obstáculo bajo.
    pub(in crate::encuentros) fn cubre_en(&self, q: Posicion) -> Cobertura {
        match self.adornos.get(&q) {
            Some(Adorno::Aspillera) => Cobertura::Aspillera,
            Some(a) if a.porte() == Porte::Mueble => Cobertura::Mueble,
            _ if self.obstaculo_en_perfil(q).is_some() => Cobertura::Mueble,
            _ => Cobertura::Ninguna,
        }
    }
}

impl Encuentro {
    /// Resuelve los tiros del pulso desde la instantánea `antes`, después de
    /// los golpes (contrato 23, §6.3). No empujan ni frenan; el que falla
    /// puede herir a un compañero pegado al blanco. Cada tiro gasta una.
    pub(super) fn resolver_tiros(
        &mut self,
        antes: &[Ficha],
        tiros: &[(usize, usize, FormaDeGolpe)],
        arco: &BTreeSet<usize>,
        azar: &mut dyn FuenteAzar,
    ) -> Result<(), ErrorEncuentro> {
        let mut danos = vec![0u8; antes.len()];
        let mut danos_escudo = vec![0u8; antes.len()];
        let mut gastada = vec![0u8; antes.len()];
        for &(i, j, forma) in tiros {
            gastada[i] += 1;
            let dado = (sortear(azar, 20)? + 1) as i16;
            let (desde, hasta) = (antes[i].posicion, antes[j].posicion);
            let distancia = Some(Self::distancia_tiro(desde, hasta));
            let mut encaro = self.encaro(antes, i, j);
            encaro.cobertura = self.cobertura(desde, hasta);
            encaro.defensor.con_el_arco = arco.contains(&j);
            // Al escudo, solo la jabalina; si pegó en el escudo, no se desvía.
            if self
                .golpe_al_escudo(
                    antes,
                    i,
                    j,
                    false,
                    forma,
                    dado,
                    &encaro,
                    &mut danos_escudo,
                    distancia,
                )
                .is_some()
            {
                continue;
            }
            let forma = FormaDeGolpe {
                al_escudo: false,
                ..forma
            };
            let medio = forma.medio;
            let acierto = equipo::acierta(&encaro, medio, true, dado);
            let hiere = equipo::hiere(&encaro, medio, true, dado);
            self.sucesos.push(Suceso::Golpe {
                atacante: antes[i].id,
                blanco: antes[j].id,
                reaccion: false,
                forma,
                resultado: if acierto {
                    ResultadoGolpe::Acierto
                } else {
                    ResultadoGolpe::Fallo
                },
            });
            let mut herida = acierto && hiere && !self.invulnerable(&antes[j]);
            let mut salvaciones = 0;
            if herida {
                let (salvado, tiradas) =
                    self.salvar(&encaro, medio, antes[j].id, antes[i].id, azar)?;
                herida = !salvado;
                salvaciones = tiradas;
            }
            self.traza.push(Traza::Golpe {
                atacante: antes[i].id,
                blanco: antes[j].id,
                dado,
                margen: dado - equipo::umbral_acierto(&encaro, medio, true),
                companeros: encaro.companeros,
                reaccion: false,
                desprevenido: encaro.desprevenido,
                forma,
                proteccion: if encaro.desprevenido {
                    0
                } else {
                    equipo::proteccion(medio, antes[j].equipo.armadura)
                },
                salvaciones,
                distancia,
                cobertura: encaro.cobertura,
                resultado: match (acierto, herida) {
                    (false, _) => "falla",
                    (true, true) => "hiere",
                    (true, false) => "llega sin herir",
                },
            });
            if herida {
                danos[j] = danos[j].saturating_add(equipo::heridas(medio));
                self.sucesos.push(Suceso::Herida {
                    atacante: antes[i].id,
                    blanco: antes[j].id,
                });
            }
            if acierto {
                continue;
            }
            // El desvío: a uno de los pegados, al azar, como a quien no lo
            // vio venir (diseño §4.5).
            let pegados = self.companeros_pegados(antes, i, j);
            if pegados.is_empty() {
                continue;
            }
            let k = pegados[sortear(azar, pegados.len())?];
            let dado = (sortear(azar, 20)? + 1) as i16;
            let mut defensor = Lado::de(&antes[k]);
            defensor.con_el_arco = arco.contains(&k);
            let desvio = Encaro {
                atacante: Lado::de(&antes[i]),
                defensor,
                companeros: 0,
                desprevenido: true,
                cobertura: Cobertura::Ninguna,
            };
            let hiere = equipo::hiere(&desvio, medio, true, dado) && !self.invulnerable(&antes[k]);
            self.traza.push(Traza::Desvio {
                tirador: antes[i].id,
                blanco: antes[j].id,
                companero: antes[k].id,
                dado,
                hiere,
            });
            if hiere {
                danos[k] = danos[k].saturating_add(equipo::heridas(medio));
                self.sucesos.push(Suceso::Desvio {
                    tirador: antes[i].id,
                    blanco: antes[j].id,
                    companero: antes[k].id,
                });
                self.sucesos.push(Suceso::Herida {
                    atacante: antes[i].id,
                    blanco: antes[k].id,
                });
            }
        }
        for (i, f) in self.fichas.iter_mut().enumerate() {
            let e = &mut f.equipo;
            e.heridas_escudo = e.heridas_escudo.saturating_add(danos_escudo[i]).min(2);
            e.municion_gastada = e.municion_gastada.saturating_add(gastada[i]);
            f.golpes = f.golpes.saturating_add(danos[i]).min(3);
        }
        Ok(())
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::encuentros::direccion::combate::pruebas::{Secuencia, campamento, ubicar};

    fn indice(e: &Encuentro, id: u16) -> usize {
        e.fichas.iter().position(|f| f.id.0 == id).unwrap()
    }
    /// G0 con cuchillos, a cuatro casillas de B3, sin rasgos.
    fn a_tiro() -> Encuentro {
        let mut e = campamento(2, 1, 0);
        ubicar(&mut e, &[(0, 8, 8), (1, 2, 14), (2, 28, 14), (3, 12, 8)]);
        for f in &mut e.fichas {
            f.ataque = 0;
            f.defensa = 0;
        }
        let a = indice(&e, 0);
        e.fichas[a].equipo.distancia = Some(ArmaDistancia::Cuchillos);
        e
    }

    #[test]
    fn la_regla_del_tiro() {
        let mut e = a_tiro();
        let (a, b) = (indice(&e, 0), indice(&e, 3));
        assert!(e.puede_tirar(&e.fichas, a, b));
        // Sin munición, no.
        e.fichas[a].equipo.municion_gastada = 3;
        assert!(!e.puede_tirar(&e.fichas, a, b));
        e.fichas[a].equipo.municion_gastada = 0;
        // Fuera de alcance, no.
        ubicar(&mut e, &[(3, 13, 8)]);
        assert!(!e.puede_tirar(&e.fichas, a, b));
        // Con el rival pegado, no se tira: se pelea.
        ubicar(&mut e, &[(3, 9, 8)]);
        assert!(!e.puede_tirar(&e.fichas, a, b));
    }

    #[test]
    fn el_tiro_gasta_no_empuja_y_el_que_falla_le_da_al_pegado() {
        let mut e = a_tiro();
        ubicar(&mut e, &[(1, 13, 8)]);
        let (a, b, c) = (indice(&e, 0), indice(&e, 3), indice(&e, 1));
        let antes = e.fichas.clone();
        let tiro = FormaDeGolpe {
            medio: Medio::Tiro(ArmaDistancia::Cuchillos),
            al_escudo: false,
        };
        e.sucesos.clear();
        // El 1 nunca llega; el desvío va al único pegado y sale 20.
        e.resolver_tiros(
            &antes,
            &[(a, b, tiro)],
            &BTreeSet::new(),
            &mut Secuencia::nueva(&[0, 0, 19], 0),
        )
        .unwrap();
        assert_eq!(e.fichas[a].equipo.municion(), 2);
        assert_eq!(e.fichas[b].golpes, 0);
        assert_eq!(e.fichas[b].posicion, antes[b].posicion);
        assert_eq!(e.fichas[c].golpes, 1);
        assert!(e.sucesos.iter().any(|s| matches!(s, Suceso::Desvio { .. })));
        // Un tiro que llega hiere sin mover al blanco.
        let antes = e.fichas.clone();
        e.resolver_tiros(
            &antes,
            &[(a, b, tiro)],
            &BTreeSet::new(),
            &mut Secuencia::nueva(&[19], 0),
        )
        .unwrap();
        assert_eq!(e.fichas[b].golpes, 1);
        assert_eq!(e.fichas[b].posicion, antes[b].posicion);
        assert_eq!(e.fichas[a].equipo.municion(), 1);
    }

    #[test]
    fn la_ia_tira_pero_no_al_que_tiene_pegado_a_un_companero() {
        let mut e = a_tiro();
        let (a, b) = (indice(&e, 0), indice(&e, 3));
        assert!(matches!(e.tiro_desde_el_lugar(a), Some(Intento::Tirar(j, _)) if j == b));
        ubicar(&mut e, &[(1, 13, 8)]);
        assert_eq!(e.tiro_desde_el_lugar(a), None);
    }

    #[test]
    fn se_queda_tirando_si_rinde_mas_que_ir_a_pelear() {
        let mut e = a_tiro();
        let (a, b, c) = (indice(&e, 0), indice(&e, 3), indice(&e, 1));
        // Con arco y el rival lejos, no llega a pelear: se queda tirando.
        e.fichas[a].equipo.distancia = Some(ArmaDistancia::ArcoCorto);
        ubicar(&mut e, &[(3, 20, 8)]);
        assert!(e.se_queda_tirando(a));
        // Y no corre en la carga.
        let (ga, gc) = (e.fichas[a].id, e.fichas[c].id);
        assert_eq!(e.acometen(true, &[ga, gc]), vec![gc]);
        // Sin munición, va a pelear.
        e.fichas[a].equipo.municion_gastada = 12;
        assert!(!e.se_queda_tirando(a));
        // Con tres cuchillos y el rival a dos pasos, rinde más pelear.
        let mut e = a_tiro();
        ubicar(&mut e, &[(3, 10, 8)]);
        assert!(e.puede_tirar(&e.fichas, a, b));
        assert!(!e.se_queda_tirando(a));
    }
}
