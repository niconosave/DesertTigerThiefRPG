//! `--cronica [semilla] [personaje]`: juega una partida entera eligiendo al azar, sin
//! pantalla, y escribe lo que pasó. Sirve para leer qué historias salen.
use crate::ErrorTerminal;
use desert_tiger_app::{
    AccionDisponible, AccionPreparacion, ConfiguracionPartida, IntencionFrontend as I,
    MomentoPreparacion, Partida, VistaSesion as V, escribir_cronica,
};

/// La partida se corta si en estos años no terminó.
const ANIOS: u16 = 3;

/// Un azar propio, para no gastar el de la partida.
struct Dado(u64);
impl Dado {
    fn tirar(&mut self, caras: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((x ^ (x >> 31)) % caras.max(1) as u64) as usize
    }
}
pub(crate) fn ejecutar(semilla: Option<&str>, quien: Option<&str>) -> Result<(), ErrorTerminal> {
    let semilla = match semilla {
        Some(s) => s
            .parse()
            .map_err(|_| ErrorTerminal("--cronica lleva un número".into()))?,
        None => std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(1, |d| d.as_secs() % 100_000),
    };
    let contenido = desert_tiger_app::cargar_contenido(std::path::Path::new("content/base"))
        .map_err(|e| ErrorTerminal(format!("contenido: {e}")))?;
    let partida = jugar_sola(&contenido, semilla, quien)?;
    println!("Partida {semilla}\n");
    println!("{}\n", escribir_cronica(&partida.cronica()));
    match partida.vista() {
        V::Fin(f) => println!("{}\n\n{}", f.titulo, f.texto),
        _ => println!("Pasaron {ANIOS} años y la historia no terminó."),
    }
    Ok(())
}
fn jugar_sola(
    contenido: &desert_tiger_app::ContenidoValidado,
    semilla: u64,
    quien: Option<&str>,
) -> Result<Partida, ErrorTerminal> {
    let config = ConfiguracionPartida {
        semilla: Some(semilla),
    };
    let mut p = match quien {
        Some(k) => {
            let actor = contenido
                .claves_actores()
                .find(|(_, clave)| *clave == k)
                .map(|(a, _)| a)
                .ok_or_else(|| ErrorTerminal(format!("no hay un personaje «{k}»")))?;
            Partida::nueva_como(contenido, config, actor)
        }
        None => Partida::nueva(contenido, config),
    }
    .map_err(|e| ErrorTerminal(format!("partida: {e}")))?;
    let mut dado = Dado(semilla);
    let limite = p.fecha_actual().anio() + ANIOS;
    // Los días que le quedan de espera, y los pasos del combate en curso.
    let (mut espera, mut pasos) = (None, 0);
    loop {
        let vista = p.vista();
        if !matches!(vista, V::Encuentro(_)) {
            pasos = 0;
        }
        let i = match vista {
            V::Fin(_) => return Ok(p),
            V::Fatal(f) => return Err(ErrorTerminal(f.mensaje)),
            V::PresentandoEvento(v) => I::ContinuarEvento { presentacion: v.id },
            V::EsperandoDecisionEvento(v) => I::ResponderEvento {
                presentacion: v.id,
                opcion: v.opciones[dado.tirar(v.opciones.len())].id,
            },
            V::PresentandoAccion(v) => I::ContinuarPresentacion { fragmento: v.id },
            V::EsperandoDecision(v) => I::ResponderDecision {
                decision: v.id,
                opcion: v.opciones[dado.tirar(v.opciones.len())].id,
            },
            V::ProcesandoCierre { token } => I::ContinuarCierre { token },
            V::Preparacion(v) => I::Preparar {
                id: v.id,
                paso: v.paso,
                accion: match v.momento {
                    MomentoPreparacion::Pregunta { .. } => AccionPreparacion::Responder(false),
                    _ => AccionPreparacion::Avanzar,
                },
            },
            V::Encuentro(v) => {
                pasos += 1;
                let (id, paso) = (v.id, v.paso);
                if v.finalizado {
                    I::CerrarEncuentro { id, paso }
                } else if let Some(d) = v.decision {
                    // Si no avanza, se va.
                    let opcion = d
                        .opciones
                        .iter()
                        .position(|o| pasos > 400 && o == "Retirarse")
                        .unwrap_or(d.por_defecto);
                    I::ElegirEncuentro { id, paso, opcion }
                } else if pasos > 5000 {
                    return Err(ErrorTerminal("un combate no termina".into()));
                } else {
                    I::AvanzarEncuentro { id, paso }
                }
            }
            V::Acampando(_) | V::Disponible(_) if p.fecha_actual().anio() >= limite => {
                return Ok(p);
            }
            V::Acampando(v) if v.puede_ordenar && dado.tirar(8) == 0 => {
                I::DarOrdenes { campamento: v.id }
            }
            V::Acampando(v) if v.puede_esperar_ordenes && espera.is_none() => {
                espera = Some(5 + dado.tirar(25));
                I::EsperarOrdenes { campamento: v.id }
            }
            V::Acampando(v) => I::AbandonarCampamento { campamento: v.id },
            V::EsperandoOrdenes(v) if espera.is_none_or(|e| e == 0) => {
                I::CancelarEspera { espera: v.id }
            }
            V::EsperandoOrdenes(v) => {
                espera = espera.map(|e| e - 1);
                I::AvanzarEspera {
                    espera: v.id,
                    intervalo: v.intervalo,
                }
            }
            V::Disponible(m) => {
                let accion = elegir_accion(&m.acciones, &mut dado);
                // El que lleva una compañía espera hasta que llega.
                espera = matches!(accion, I::ComenzarViaje { .. }).then_some(40);
                accion
            }
            V::ResultadosCombates(_) => return Ok(p),
        };
        p.procesar(i)
            .map_err(|e| ErrorTerminal(format!("la partida sola se trabó: {e:?}")))?;
    }
}
/// Sobre todo viaja y espera; a veces se mete en problemas.
fn elegir_accion(acciones: &[AccionDisponible], dado: &mut Dado) -> I {
    let suerte = dado.tirar(100);
    for a in acciones {
        match a {
            AccionDisponible::Viajar { destinos } if suerte < 55 && !destinos.is_empty() => {
                return I::ComenzarViaje {
                    destino: destinos[dado.tirar(destinos.len())],
                };
            }
            AccionDisponible::Rescatar { objetivos }
                if (55..75).contains(&suerte) && !objetivos.is_empty() =>
            {
                return I::ComenzarRescate {
                    objetivo: objetivos[dado.tirar(objetivos.len())].actor,
                };
            }
            AccionDisponible::Recuperar { objetivos }
                if (75..80).contains(&suerte) && !objetivos.is_empty() =>
            {
                return I::ComenzarRecuperacion {
                    objetivo: objetivos[dado.tirar(objetivos.len())].objeto,
                };
            }
            AccionDisponible::Atacar { objetivos }
                if (80..83).contains(&suerte) && !objetivos.is_empty() =>
            {
                return I::ComenzarAtaque {
                    objetivo: objetivos[dado.tirar(objetivos.len())].actor,
                };
            }
            _ => {}
        }
    }
    I::ComenzarCampamento
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Una partida entera al azar no se traba, y su crónica va en orden.
    #[test]
    fn una_partida_sola_deja_su_cronica() {
        let raiz = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/base");
        let contenido = desert_tiger_app::cargar_contenido(&raiz).unwrap();
        // En la 9 y la 16 un rescate no terminaba: quedaban atrapados arriba.
        for semilla in [9, 16] {
            jugar_sola(&contenido, semilla, None).unwrap();
        }
        let p = jugar_sola(&contenido, 38, None).unwrap();
        let c = p.cronica();
        assert!(c.len() > 5);
        assert!(c.windows(2).all(|e| e[0].fecha <= e[1].fecha));
    }
}
