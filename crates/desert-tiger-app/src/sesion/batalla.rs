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
}
