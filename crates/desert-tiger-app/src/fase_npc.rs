use crate::contenido::CatalogoClaves;
use crate::lua::{
    ClaseErrorLua, ErrorPoliticaLua, EtapaLua, PoliticaLuaValidada, ResultadoPoliticaLua,
    evaluar_politica,
};
use desert_tiger_core::acciones::{
    self, CatalogoRumbos, ContextoAccion, ErrorMotor, PasoAccion, RechazoAccion, RespuestaDecision,
    SolicitudAccion, SolicitudDecision,
};
use desert_tiger_core::azar::FuenteAzar;
use desert_tiger_core::{
    CambioConfirmado, EtapaViaje, ExtremoRelacion, IdActor, IdLugar, InstanteAccion, Mundo,
    OperacionMundo, TiempoAccion, proyectar_tiempo,
};
use std::num::NonZeroUsize;

#[derive(Clone, Debug, Eq, PartialEq, Default)]
pub struct ResumenNpc {
    entradas: Vec<EntradaResumenNpc>,
    cronologias: Vec<CronologiaNpc>,
}
impl ResumenNpc {
    pub fn entradas(&self) -> &[EntradaResumenNpc] {
        &self.entradas
    }
    pub fn cronologias(&self) -> &[CronologiaNpc] {
        &self.cronologias
    }
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CronologiaNpc {
    pub actor: IdActor,
    pub escenas: usize,
    pub decisiones_automaticas: usize,
    pub tiempo: TiempoAccion,
    pub tiempo_visible: String,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EntradaResumenNpc {
    ViajeCompletado {
        actor: IdActor,
        destino: IdLugar,
    },
    ViajeInterrumpido {
        actor: IdActor,
        lugar: IdLugar,
    },
    SolicitudViajeRechazada {
        actor: IdActor,
        destino: IdLugar,
        causa: RechazoAccion,
    },
    ErrorPolitica {
        diagnostico: DiagnosticoPoliticaNpc,
    },
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EtapaFalloPoliticaNpc {
    Preparacion,
    Ejecucion,
    ConversionRespuesta,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CodigoFalloPoliticaNpc {
    LimiteInstrucciones,
    LimiteMemoria,
    ArgumentoInvalido,
    ClaveVariableGlobalInvalida,
    VariableGlobalInexistente,
    TipoVariableGlobalIncorrecto,
    CaracteristicaInvalida,
    ClaveLugarInvalida,
    LugarInexistente,
    RespuestaInvalida,
    Ejecucion,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DiagnosticoPoliticaNpc {
    pub actor: IdActor,
    pub clave_actor: String,
    pub archivo_relativo: String,
    pub etapa: EtapaFalloPoliticaNpc,
    pub codigo: CodigoFalloPoliticaNpc,
    pub linea: Option<u32>,
    pub detalle: String,
}
#[derive(Debug)]
pub(crate) struct FalloFaseNpc(pub String);

/// Las conductas, en el orden en que actúan.
pub(crate) fn en_orden(politicas: &[PoliticaLuaValidada]) -> Vec<&PoliticaLuaValidada> {
    let mut politicas: Vec<_> = politicas.iter().collect();
    politicas.sort_by_key(|p| p.actor());
    politicas
}
/// Si es un NPC que decide por su cuenta: vivo, libre, en un lugar, sin ir con
/// otro y sin estar viajando.
pub(crate) fn puede_actuar(mundo: &Mundo, actor: IdActor) -> bool {
    actor != mundo.actor_jugador()
        && mundo.lider_de(actor).is_none()
        && !mundo.preso(actor)
        && mundo.viaje(ExtremoRelacion::Actor(actor)).is_none()
        && mundo.orden_de(actor).is_none()
        && mundo.actor(actor).is_some_and(|a| {
            matches!(a.ubicacion(), desert_tiger_core::UbicacionActor::EnLugar(_))
                && !a.caracteristicas().any(|c| c.como_str() == "muerto")
        })
}
/// Qué quiere hacer, si puede hacer algo.
pub(crate) fn decidir(
    mundo: &Mundo,
    politica: &PoliticaLuaValidada,
    claves: &CatalogoClaves,
    resumen: &mut ResumenNpc,
) -> Result<Option<SolicitudAccion>, FalloFaseNpc> {
    if !puede_actuar(mundo, politica.actor()) {
        return Ok(None);
    }
    match evaluar_politica(politica, mundo, claves) {
        Ok(ResultadoPoliticaLua::Ninguna) => Ok(None),
        Ok(ResultadoPoliticaLua::Solicitud(s)) => Ok(Some(s)),
        Err(e)
            if e.etapa != EtapaLua::Validacion
                && !matches!(
                    e.clase,
                    ClaseErrorLua::Sintaxis | ClaseErrorLua::Infraestructura
                ) =>
        {
            resumen.entradas.push(EntradaResumenNpc::ErrorPolitica {
                diagnostico: diagnostico(e),
            });
            Ok(None)
        }
        Err(e) => Err(FalloFaseNpc(format!("política Lua inválida: {e:?}"))),
    }
}
/// Lo que hace en su viaje, con las mismas reglas que el jugador: lo resuelve
/// entero y devuelve cada cambio con su fecha. Nada, si no pudo ni empezar.
pub(crate) fn planear(
    mundo: &Mundo,
    solicitud: SolicitudAccion,
    rumbos: &CatalogoRumbos,
    inicio: InstanteAccion,
    azar: &mut dyn FuenteAzar,
    resumen: &mut ResumenNpc,
) -> Result<Option<Vec<EtapaViaje>>, FalloFaseNpc> {
    let SolicitudAccion::Viajar { actor, destino } = solicitud;
    let mundo = &mut mundo.clone();
    let contexto = ContextoAccion { inicio, rumbos };
    let iniciado = match acciones::iniciar(mundo, solicitud, &contexto, azar) {
        Ok(v) => v,
        Err(ErrorMotor::Rechazo(causa)) => {
            resumen
                .entradas
                .push(EntradaResumenNpc::SolicitudViajeRechazada {
                    actor,
                    destino,
                    causa,
                });
            return Ok(None);
        }
        Err(e) => return Err(FalloFaseNpc(e.to_string())),
    };
    let mut ejecucion = iniciado.ejecucion;
    let mut paso = iniciado.paso;
    let mut etapas = vec![];
    let mut escenas = 0;
    let mut decisiones = 0;
    let fin = loop {
        if let PasoAccion::Escena(r) | PasoAccion::Decision(SolicitudDecision { escena: r, .. }) =
            &paso
            && !r.cambios.is_empty()
        {
            etapas.push(EtapaViaje {
                cuando: r.instante,
                operaciones: r.cambios.iter().filter_map(|c| repetir(actor, c)).collect(),
            });
        }
        paso = match paso {
            PasoAccion::Escena(r) => {
                escenas += 1;
                acciones::avanzar(mundo, &mut ejecucion, r.id, &contexto, azar)
                    .map_err(|e| FalloFaseNpc(e.to_string()))?
            }
            PasoAccion::Decision(d) => {
                decisiones += 1;
                let n = NonZeroUsize::new(d.opciones.len())
                    .ok_or_else(|| FalloFaseNpc("decisión vacía".into()))?;
                let i = azar
                    .elegir_indice(n)
                    .map_err(|_| FalloFaseNpc("azar NPC fallido".into()))?;
                let opcion = *d
                    .opciones
                    .get(i)
                    .ok_or_else(|| FalloFaseNpc("índice NPC inválido".into()))?;
                acciones::responder(
                    mundo,
                    &mut ejecucion,
                    RespuestaDecision {
                        paso: d.escena.id,
                        opcion,
                    },
                    &contexto,
                    azar,
                )
                .map_err(|e| FalloFaseNpc(e.to_string()))?
            }
            PasoAccion::Finalizada(f) => break f,
        };
    };
    etapas.push(EtapaViaje {
        cuando: proyectar_tiempo(inicio, fin.tiempo).map_err(|e| FalloFaseNpc(e.to_string()))?,
        operaciones: vec![],
    });
    resumen.cronologias.push(CronologiaNpc {
        actor,
        escenas,
        decisiones_automaticas: decisiones,
        tiempo: fin.tiempo,
        tiempo_visible: crate::tiempo::formatear(fin.tiempo),
    });
    Ok(Some(etapas))
}
/// El mismo cambio, para hacerlo cuando le llegue el día.
fn repetir(viajero: IdActor, c: &CambioConfirmado) -> Option<OperacionMundo> {
    Some(match c.clone() {
        CambioConfirmado::ActoresTrasladados { destino, .. } => OperacionMundo::Trasladar {
            actor: viajero,
            destino,
        },
        CambioConfirmado::CaracteristicaActorAnadida {
            actor,
            caracteristica,
        } => OperacionMundo::AnadirCaracteristicaActor {
            actor,
            caracteristica,
        },
        CambioConfirmado::CaracteristicaActorQuitada {
            actor,
            caracteristica,
        } => OperacionMundo::QuitarCaracteristicaActor {
            actor,
            caracteristica,
        },
        CambioConfirmado::CompaneroSeparado { actor, lugar } => {
            OperacionMundo::SepararCompanero { actor, lugar }
        }
        CambioConfirmado::ConocimientoRegistrado { actor, lugar } => {
            OperacionMundo::RegistrarConocimiento { actor, lugar }
        }
        _ => return None,
    })
}
impl ResumenNpc {
    /// El viaje de un actor terminó.
    pub(crate) fn termino(&mut self, mundo: &Mundo, actor: IdActor, destino: IdLugar, llego: bool) {
        let Some(lugar) = mundo.ubicacion_actor(actor) else {
            return;
        };
        self.entradas.push(if llego {
            EntradaResumenNpc::ViajeCompletado { actor, destino }
        } else {
            EntradaResumenNpc::ViajeInterrumpido { actor, lugar }
        });
    }
}
fn diagnostico(e: ErrorPoliticaLua) -> DiagnosticoPoliticaNpc {
    let etapa = match e.etapa {
        EtapaLua::Preparacion => EtapaFalloPoliticaNpc::Preparacion,
        EtapaLua::ConversionRespuesta => EtapaFalloPoliticaNpc::ConversionRespuesta,
        _ => EtapaFalloPoliticaNpc::Ejecucion,
    };
    let codigo = match e.clase {
        ClaseErrorLua::LimiteInstrucciones => CodigoFalloPoliticaNpc::LimiteInstrucciones,
        ClaseErrorLua::LimiteMemoria => CodigoFalloPoliticaNpc::LimiteMemoria,
        ClaseErrorLua::ArgumentoInvalido => CodigoFalloPoliticaNpc::ArgumentoInvalido,
        ClaseErrorLua::ClaveVariableGlobalInvalida => {
            CodigoFalloPoliticaNpc::ClaveVariableGlobalInvalida
        }
        ClaseErrorLua::VariableGlobalInexistente => {
            CodigoFalloPoliticaNpc::VariableGlobalInexistente
        }
        ClaseErrorLua::TipoVariableGlobalIncorrecto => {
            CodigoFalloPoliticaNpc::TipoVariableGlobalIncorrecto
        }
        ClaseErrorLua::CaracteristicaInvalida => CodigoFalloPoliticaNpc::CaracteristicaInvalida,
        ClaseErrorLua::ClaveLugarInvalida => CodigoFalloPoliticaNpc::ClaveLugarInvalida,
        ClaseErrorLua::LugarInexistente => CodigoFalloPoliticaNpc::LugarInexistente,
        ClaseErrorLua::RespuestaInvalida => CodigoFalloPoliticaNpc::RespuestaInvalida,
        _ => CodigoFalloPoliticaNpc::Ejecucion,
    };
    DiagnosticoPoliticaNpc {
        actor: e.actor,
        clave_actor: e.clave_actor,
        archivo_relativo: e.archivo_relativo.to_string_lossy().into_owned(),
        etapa,
        codigo,
        linea: e.linea,
        detalle: e.detalle,
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    /// El turno entero, sin eventos.
    fn ejecutar_fase_npc(
        mundo: &mut Mundo,
        politicas: &[PoliticaLuaValidada],
        claves: &CatalogoClaves,
        rumbos: &CatalogoRumbos,
        inicio: InstanteAccion,
        azar: &mut dyn FuenteAzar,
    ) -> Result<Option<ResumenNpc>, FalloFaseNpc> {
        let mut resumen = ResumenNpc::default();
        for p in en_orden(politicas) {
            if let Some(s) = decidir(mundo, p, claves, &mut resumen)? {
                let SolicitudAccion::Viajar { actor, destino } = s;
                let viajero = ExtremoRelacion::Actor(actor);
                mundo
                    .aplicar_lote(desert_tiger_core::LoteOperaciones::uno(
                        OperacionMundo::EmprenderViaje {
                            viajero,
                            destino,
                            desde: inicio.fecha,
                        },
                    ))
                    .unwrap();
                if let Some(e) = planear(mundo, s, rumbos, inicio, azar, &mut resumen)? {
                    mundo.partir(viajero, e);
                }
            }
        }
        // Pasa un año: todos terminan.
        let hasta = InstanteAccion {
            fecha: inicio
                .fecha
                .sumar(desert_tiger_core::Duracion::desde_dias(365))
                .unwrap(),
            ..inicio
        };
        while let Some(p) = mundo.avanzar_viajes(hasta) {
            if let (Some(llego), ExtremoRelacion::Actor(a)) = (p.fin, p.viajero) {
                resumen.termino(mundo, a, p.destino, llego);
            }
        }
        Ok((!resumen.entradas.is_empty()).then_some(resumen))
    }
    #[test]
    fn actor_externo_vivo_omite_lua_incluso_en_una_llamada_directa() {
        struct SinAzar;
        impl FuenteAzar for SinAzar {
            fn elegir_indice(
                &mut self,
                _: NonZeroUsize,
            ) -> Result<usize, desert_tiger_core::azar::ErrorFuenteAzar> {
                panic!("un externo no puede consumir azar")
            }
        }
        let c = crate::cargar_contenido(
            &std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../content/base"),
        )
        .unwrap();
        let (mut mundo, _) = c.instanciar_estado().unwrap();
        let actor = IdActor::desde_posicion(8).unwrap();
        assert!(mundo.actor(actor).unwrap().lugar_directo().is_none());
        assert!(
            !mundo
                .actor(actor)
                .unwrap()
                .caracteristicas()
                .any(|c| c.como_str() == "muerto")
        );
        let politica = crate::lua::validar_politica(
            actor,
            "hermano_del_rey".into(),
            "actors/hermano_del_rey.ron".into(),
            "error('esta política no debe ejecutarse')".into(),
        )
        .unwrap();
        assert!(matches!(
            evaluar_politica(&politica, &mundo, c.claves()).unwrap(),
            ResultadoPoliticaLua::Ninguna
        ));
        let rumbos = crate::contexto_viaje::construir(&mundo, c.presentacion()).unwrap();
        let inicio = InstanteAccion {
            fecha: mundo.fecha(),
            fraccion: desert_tiger_core::FraccionDia::CERO,
        };
        assert!(
            ejecutar_fase_npc(
                &mut mundo,
                &[politica],
                c.claves(),
                &rumbos,
                inicio,
                &mut SinAzar
            )
            .unwrap()
            .is_none()
        );
    }
    struct Maximo;
    impl FuenteAzar for Maximo {
        fn elegir_indice(
            &mut self,
            n: NonZeroUsize,
        ) -> Result<usize, desert_tiger_core::azar::ErrorFuenteAzar> {
            Ok(n.get() - 1)
        }
    }
    #[test]
    fn cero_y_varios_npc_incluido_un_companero_separado() {
        let c = crate::cargar_contenido(
            &std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../content/base"),
        )
        .unwrap();
        let (mut mundo, _) = c.instanciar_estado().unwrap();
        let sirviente = IdActor::desde_posicion(3).unwrap();
        let cazador = IdActor::desde_posicion(2).unwrap();
        let lugar = mundo.ubicacion_actor(sirviente).unwrap();
        mundo
            .aplicar_lote(desert_tiger_core::LoteOperaciones::uno(
                desert_tiger_core::OperacionMundo::SepararCompanero {
                    actor: sirviente,
                    lugar,
                },
            ))
            .unwrap();
        let r = crate::contexto_viaje::construir(&mundo, c.presentacion()).unwrap();
        let inicio = InstanteAccion {
            fecha: mundo.fecha(),
            fraccion: desert_tiger_core::FraccionDia::CERO,
        };
        let mut azar = Maximo;
        assert!(
            ejecutar_fase_npc(&mut mundo, &[], c.claves(), &r, inicio, &mut azar)
                .unwrap()
                .is_none()
        );
        let politicas = vec![
            crate::lua::validar_politica(
                sirviente,
                "sirviente".into(),
                "actors/sirviente.ron".into(),
                "return acciones.viajar('valle_fertil')".into(),
            )
            .unwrap(),
            crate::lua::validar_politica(
                cazador,
                "cazador".into(),
                "actors/cazador.ron".into(),
                "return acciones.viajar('zona_arida')".into(),
            )
            .unwrap(),
        ];
        let resumen = ejecutar_fase_npc(&mut mundo, &politicas, c.claves(), &r, inicio, &mut azar)
            .unwrap()
            .unwrap();
        assert_eq!(resumen.entradas().len(), 2);
        assert_eq!(resumen.cronologias().len(), 2);
        assert_eq!(mundo.fecha(), inicio.fecha);
        assert!(
            resumen
                .cronologias()
                .iter()
                .all(|c| c.escenas + c.decisiones_automaticas > 0)
        );
    }
}
