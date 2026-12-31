//! Una batalla que provoca un evento: el evento queda abierto mientras se
//! pelea y sigue según quién ganó.
use super::ataque::{AtaqueActivo, grupo_de_ataque, vista};
use super::*;
use crate::eventos::relato::Pelea;
use desert_tiger_core::azar::{huella, mezclar};
use desert_tiger_core::encuentros::{Batalla, Desenlace, Encuentro};

impl Partida {
    pub(super) fn iniciar_batalla(&mut self, pelea: &Pelea) -> Result<(), String> {
        let semilla = self
            .azar
            .elegir_indice(NonZeroUsize::new(u32::MAX as usize).ok_or("azar sin caras")?)
            .map_err(|e| e.to_string())? as u64;
        let lugar = self.mundo.ubicacion_grupo();
        let clave = self
            .contenido
            .claves()
            .clave_lugar(lugar)
            .ok_or("lugar sin clave")?;
        let mut motor = Encuentro::batalla(
            &self.mundo,
            &self.contenido.clases().nucleo,
            &Batalla {
                lugar,
                grupo: grupo_de_ataque(&self.mundo),
                aliados: pelea.aliados.clone(),
                guardias: pelea.guardias,
                jefe: pelea.jefe,
                otros: pelea.otros.clone(),
                soldados: pelea.soldados,
                a_muerte: pelea.a_muerte,
                hora: self.hora_del_ataque(),
            },
            mezclar(self.semilla, huella(clave)),
            &mut AzarChaCha(ChaCha12Rng::seed_from_u64(semilla)),
        )
        .map_err(|e| e.to_string())?;
        motor.invulnerables = self.invulnerables;
        self.ordinal = self.ordinal.checked_add(1).ok_or("IDs agotados")?;
        let activo = AtaqueActivo::nuevo(
            self.ordinal,
            motor,
            ChaCha12Rng::seed_from_u64(semilla ^ 0x6261_7461_6c6c_61),
            None,
            &self.contenido,
        );
        self.vista = VistaSesion::Encuentro(vista(&activo, &self.contenido, &self.mundo));
        self.ataque = Some(activo);
        Ok(())
    }
    /// La batalla terminó: el evento sigue. No pasa el tiempo.
    pub(super) fn cerrar_batalla(&mut self) -> Result<(), String> {
        let activo = self.ataque.take().ok_or("batalla ausente")?;
        let gano = activo.motor.desenlace == Some(Desenlace::Exito);
        self.hubo_batalla = true;
        self.eventos
            .combate_terminado(gano, self.contenido.eventos())?;
        self.conducir_eventos()
    }
}
#[cfg(test)]
mod pruebas {
    use super::super::*;
    use desert_tiger_core::encuentros::Desenlace;
    use desert_tiger_core::{ExtremoRelacion, Mes, TipoRelacion};

    /// El evento de la defensa de Nuris, con la batalla jugada, hasta donde
    /// termina. Devuelve la partida cuando ya no queda nada que mostrar.
    fn defender_nuris(semilla: u64) -> (Partida, bool) {
        let c = crate::cargar_contenido(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/base"),
        )
        .unwrap();
        let mut p = Partida::nueva(
            &c,
            ConfiguracionPartida {
                semilla: Some(semilla),
            },
        )
        .unwrap();
        let nuris = c.claves().lugar_por_clave("nuris").unwrap();
        let octubre = Fecha::nueva(2025, Mes::Octubre, 1).unwrap();
        let mut gano = None;
        for _ in 0..200_000 {
            let i = match p.vista() {
                VistaSesion::PresentandoEvento(v) => {
                    IntencionFrontend::ContinuarEvento { presentacion: v.id }
                }
                VistaSesion::EsperandoDecisionEvento(v) => IntencionFrontend::ResponderEvento {
                    presentacion: v.id,
                    opcion: v.opciones[0].id,
                },
                VistaSesion::ProcesandoCierre { token } => {
                    IntencionFrontend::ContinuarCierre { token }
                }
                VistaSesion::Acampando(v) => {
                    IntencionFrontend::AbandonarCampamento { campamento: v.id }
                }
                VistaSesion::Encuentro(v) => {
                    let (id, paso) = (v.id, v.paso);
                    if v.finalizado {
                        let motor = &p.ataque.as_ref().unwrap().motor;
                        assert!(motor.batalla.is_some());
                        gano = Some(motor.desenlace == Some(Desenlace::Exito));
                        IntencionFrontend::CerrarEncuentro { id, paso }
                    } else if let Some(d) = v.decision {
                        IntencionFrontend::ElegirEncuentro {
                            id,
                            paso,
                            opcion: d.por_defecto,
                        }
                    } else {
                        IntencionFrontend::AvanzarEncuentro { id, paso }
                    }
                }
                VistaSesion::Disponible(_) if gano.is_some() => return (p, gano.unwrap()),
                VistaSesion::Fin(_) => return (p, gano.unwrap()),
                VistaSesion::Disponible(_) => {
                    assert!(p.mundo.fecha() < octubre, "nadie pidió ayuda");
                    if p.mundo.ubicacion_grupo() != nuris {
                        p.mundo.trasladar(p.mundo.actor_jugador(), nuris).unwrap();
                    }
                    IntencionFrontend::ComenzarCampamento
                }
                otra => panic!("{otra:?}"),
            };
            p.procesar(i).unwrap();
        }
        panic!("no termina")
    }
    /// Si se gana, Miraz deja la ciudad y termina la partida; si se pierde,
    /// sigue con lo que la batalla dejó.
    #[test]
    fn defender_nuris_da_la_corona() {
        let (mut ganadas, mut perdidas) = (0, 0);
        for semilla in 0..12 {
            let (p, gano) = defender_nuris(semilla);
            let miraz = p.contenido.claves().actor_por_clave("miraz").unwrap();
            let nuris = p.contenido.claves().lugar_por_clave("nuris").unwrap();
            let jugador = p.mundo.actor_jugador();
            let gobierna = |a| {
                p.mundo.relaciones().iter().any(|r| {
                    r.tipo() == TipoRelacion::Gobierna
                        && r.extremos()
                            == (ExtremoRelacion::Actor(a), ExtremoRelacion::Lugar(nuris))
                })
            };
            assert_eq!(gobierna(jugador), gano);
            assert_eq!(gobierna(miraz), !gano);
            let fin = match p.vista() {
                VistaSesion::Fin(f) => Some(f),
                _ => None,
            };
            println!(
                "{semilla}: ganó {gano}, {}",
                fin.as_ref().map_or("sigue", |f| &f.titulo)
            );
            if gano {
                assert!(fin.unwrap().gana);
                ganadas += 1;
            } else {
                assert!(fin.is_none_or(|f| !f.gana));
                perdidas += 1;
            }
            if ganadas > 0 && perdidas > 0 {
                return;
            }
        }
        panic!("siempre lo mismo: {ganadas} ganadas, {perdidas} perdidas");
    }
    /// Perder: el Ahogado mata a Ashur, la historia sigue con Nadin, y si
    /// Nadin pierde la pelea a muerte, la partida termina.
    fn servir_a_zahrim(semilla: u64) -> bool {
        let c = crate::cargar_contenido(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/base"),
        )
        .unwrap();
        let semilla = Some(semilla);
        let mut p = Partida::nueva(&c, ConfiguracionPartida { semilla }).unwrap();
        let actor = |k| c.claves().actor_por_clave(k).unwrap();
        let (ashur, nadin) = (actor("principe_perdido"), actor("sirviente"));
        // Sin Farid preso no hay batalla en el mar: el servicio llega al final.
        let farid = c.claves().actor_por_clave("farid").unwrap();
        p.mundo
            .aplicar_lote(desert_tiger_core::LoteOperaciones::uno(
                desert_tiger_core::OperacionMundo::Liberar {
                    actor: farid,
                    escapa: true,
                },
            ))
            .unwrap();
        let tiene = |p: &Partida, a, que| {
            let a = p.mundo.actor(a).unwrap();
            a.caracteristicas().any(|c| c.como_str() == que)
        };
        let zarabad = c.claves().lugar_por_clave("zarabad").unwrap();
        let (mut gano, mut llego, mut trabada) = (None, false, false);
        for _ in 0..200_000 {
            let i = match p.vista() {
                VistaSesion::PresentandoEvento(v) => {
                    IntencionFrontend::ContinuarEvento { presentacion: v.id }
                }
                VistaSesion::EsperandoDecisionEvento(v) => IntencionFrontend::ResponderEvento {
                    presentacion: v.id,
                    // Decir quién es: así se entera el tío.
                    opcion: v
                        .opciones
                        .iter()
                        .find(|o| o.texto.contains("No sabés") || o.texto.contains("Soy Ashur"))
                        .unwrap_or(&v.opciones[0])
                        .id,
                },
                VistaSesion::ProcesandoCierre { token } => {
                    IntencionFrontend::ContinuarCierre { token }
                }
                VistaSesion::Acampando(v)
                    if gano.is_some() || v.libre && semilla.unwrap() % 2 == 0 =>
                {
                    IntencionFrontend::AbandonarCampamento { campamento: v.id }
                }
                VistaSesion::Acampando(v) => IntencionFrontend::EsperarOrdenes { campamento: v.id },
                VistaSesion::EsperandoOrdenes(v) if gano.is_some() => {
                    IntencionFrontend::CancelarEspera { espera: v.id }
                }
                VistaSesion::EsperandoOrdenes(v) => IntencionFrontend::AvanzarEspera {
                    espera: v.id,
                    intervalo: v.intervalo,
                },
                VistaSesion::Encuentro(v) => {
                    let (id, paso) = (v.id, v.paso);
                    if v.finalizado {
                        assert_eq!(p.mundo.actor_jugador(), nadin);
                        let motor = &p.ataque.as_ref().unwrap().motor;
                        gano = Some(motor.desenlace == Some(Desenlace::Exito));
                        IntencionFrontend::CerrarEncuentro { id, paso }
                    } else if let Some(d) = v.decision {
                        IntencionFrontend::ElegirEncuentro {
                            id,
                            paso,
                            // Si se quedan esperándose, Nadin se retira.
                            opcion: match d.opciones.iter().position(|o| o == "Retirarse") {
                                Some(i) if std::mem::replace(&mut trabada, true) => i,
                                _ => d.por_defecto,
                            },
                        }
                    } else {
                        IntencionFrontend::AvanzarEncuentro { id, paso }
                    }
                }
                VistaSesion::Fin(f) => {
                    assert!(!f.gana && tiene(&p, ashur, "muerto") && tiene(&p, nadin, "muerto"));
                    assert_eq!(gano, Some(false));
                    return false;
                }
                VistaSesion::Disponible(_) if gano.is_some() => {
                    let gano = gano.unwrap();
                    assert_eq!(gano, tiene(&p, actor("el_ahogado"), "muerto"));
                    assert!(!tiene(&p, nadin, "muerto"));
                    return true;
                }
                VistaSesion::Disponible(_) => {
                    if !std::mem::replace(&mut llego, true) {
                        p.mundo.trasladar(p.mundo.actor_jugador(), zarabad).unwrap();
                    }
                    assert!(p.mundo.fecha() < Fecha::nueva(2025, Mes::Junio, 1).unwrap());
                    IntencionFrontend::ComenzarCampamento
                }
                otra => panic!("{otra:?}"),
            };
            p.procesar(i).unwrap();
        }
        panic!("no termina")
    }
    /// El sitio de Nuris desde los barcos: Ashur sirve, se queda en la flota
    /// al bajar los demás y espera hasta que llega la guerra.
    fn asaltar_nuris(semilla: u64) -> bool {
        let c = crate::cargar_contenido(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/base"),
        )
        .unwrap();
        let semilla = Some(semilla);
        let mut p = Partida::nueva(&c, ConfiguracionPartida { semilla }).unwrap();
        let actor = |k| c.claves().actor_por_clave(k).unwrap();
        let (miraz, zahrim) = (actor("miraz"), actor("zahrim"));
        // Sin Farid preso no hay batalla en el mar.
        p.mundo
            .aplicar_lote(desert_tiger_core::LoteOperaciones::uno(
                desert_tiger_core::OperacionMundo::Liberar {
                    actor: actor("farid"),
                    escapa: true,
                },
            ))
            .unwrap();
        let zarabad = c.claves().lugar_por_clave("zarabad").unwrap();
        let (mut gano, mut llego, mut trabada) = (None, false, false);
        for _ in 0..200_000 {
            let i = match p.vista() {
                VistaSesion::PresentandoEvento(v) => {
                    IntencionFrontend::ContinuarEvento { presentacion: v.id }
                }
                VistaSesion::EsperandoDecisionEvento(v) => IntencionFrontend::ResponderEvento {
                    presentacion: v.id,
                    opcion: v
                        .opciones
                        .iter()
                        .find(|o| o.texto.contains("Quedarte en la flota"))
                        .unwrap_or(&v.opciones[0])
                        .id,
                },
                VistaSesion::ProcesandoCierre { token } => {
                    IntencionFrontend::ContinuarCierre { token }
                }
                VistaSesion::Encuentro(v) => {
                    let (id, paso) = (v.id, v.paso);
                    if v.finalizado {
                        let motor = &p.ataque.as_ref().unwrap().motor;
                        assert!(motor.batalla.is_some());
                        gano = Some(motor.desenlace == Some(Desenlace::Exito));
                        IntencionFrontend::CerrarEncuentro { id, paso }
                    } else if let Some(d) = v.decision {
                        IntencionFrontend::ElegirEncuentro {
                            id,
                            paso,
                            opcion: match d.opciones.iter().position(|o| o == "Retirarse") {
                                Some(i) if std::mem::replace(&mut trabada, true) => i,
                                _ => d.por_defecto,
                            },
                        }
                    } else {
                        IntencionFrontend::AvanzarEncuentro { id, paso }
                    }
                }
                _ if gano.is_some() => {
                    let gano = gano.unwrap();
                    let jugador = p.mundo.actor_jugador();
                    let es = |tipo, a, b| {
                        p.mundo.relaciones().iter().any(|r| {
                            r.tipo() == tipo
                                && r.extremos()
                                    == (ExtremoRelacion::Actor(a), ExtremoRelacion::Actor(b))
                        })
                    };
                    assert_eq!(es(TipoRelacion::PrisioneroDe, miraz, zahrim), gano);
                    if gano {
                        assert!(!es(TipoRelacion::EsclavoDe, jugador, zahrim));
                        assert_eq!(p.mundo.colectivo_de(jugador), None);
                    }
                    return gano;
                }
                VistaSesion::Acampando(v) => {
                    assert!(p.mundo.fecha() < Fecha::nueva(2025, Mes::Octubre, 1).unwrap());
                    IntencionFrontend::EsperarOrdenes { campamento: v.id }
                }
                VistaSesion::EsperandoOrdenes(v) => IntencionFrontend::AvanzarEspera {
                    espera: v.id,
                    intervalo: v.intervalo,
                },
                VistaSesion::Disponible(_) => {
                    if !std::mem::replace(&mut llego, true) {
                        p.mundo.trasladar(p.mundo.actor_jugador(), zarabad).unwrap();
                    }
                    IntencionFrontend::ComenzarCampamento
                }
                otra => panic!("{otra:?}"),
            };
            p.procesar(i).unwrap();
        }
        panic!("no termina")
    }
    #[test]
    fn asaltar_nuris_desde_los_barcos_da_la_libertad() {
        let ganadas = (0..12)
            .filter(|&s| {
                let g = asaltar_nuris(s);
                println!("{s}: ganó {g}");
                g
            })
            .count();
        assert!((1..12).contains(&ganadas), "{ganadas} de 12");
    }
    #[test]
    fn el_ahogado_mata_a_ashur_y_despues_puede_matar_a_nadin() {
        let vive = (0..20).filter(|&s| servir_a_zahrim(s)).count();
        println!("Nadin sigue con vida en {vive} de 20");
        assert!(vive < 10);
    }
}
