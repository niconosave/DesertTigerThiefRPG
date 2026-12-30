//! Los combates de prueba (PLAN-2026-094; diseño de los combates de prueba,
//! 3.1 y 3.5): una partida que es solo la serie. Cada combate se juega con la
//! pantalla del encuentro de siempre, sobre su propio mundo falso; al
//! cerrarlo sigue el siguiente y al final queda la pantalla de resultados. No
//! hay relato ni consecuencias en la partida.
use super::ataque::AtaqueActivo;
use super::*;
use desert_tiger_core::encuentros::{
    CombateDePrueba, Desenlace, Encuentro, Suceso, TipoComportamiento, combates_de_prueba,
    combates_extra_de_prueba,
};

/// Pulsos seguidos sin progreso desde los que el combate cuenta como trabado.
const SIN_AVANCE: u8 = 30;

/// Lo que dejó un combate de prueba.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FilaCombatePrueba {
    pub nombre: String,
    pub resultado: String,
    pub pulsos: u64,
    /// Incapacitados o muertos de cada lado.
    pub caidos_grupo: u8,
    pub caidos_rivales: u8,
    pub cargas: u32,
    pub choques: u32,
    pub persecuciones: u32,
    /// Vacío si no se trabó.
    pub trabas: String,
}

#[derive(Clone, Default)]
struct Cuenta {
    cargas: u32,
    choques: u32,
    persecuciones: u32,
    sin_avance: u8,
    bloqueado: bool,
}

pub(super) struct Serie {
    combates: Vec<CombateDePrueba>,
    /// El que se está jugando.
    actual: usize,
    cuenta: Cuenta,
    filas: Vec<FilaCombatePrueba>,
}

impl Serie {
    /// Suma lo que pasó en el último pulso.
    pub(super) fn contar(&mut self, motor: &Encuentro) {
        let c = &mut self.cuenta;
        for s in &motor.sucesos {
            match s {
                Suceso::Acometida { .. } => c.cargas += 1,
                Suceso::ChoqueDeCarga { .. } => c.choques += 1,
                Suceso::ComportamientoIniciado {
                    tipo: TipoComportamiento::Perseguir,
                    ..
                } => c.persecuciones += 1,
                _ => {}
            }
        }
        c.sin_avance = c.sin_avance.max(motor.pulsos_sin_progreso());
        c.bloqueado |= motor.bloqueado;
    }
}

impl Partida {
    /// Una partida que es solo los combates de prueba cuyo nombre contiene
    /// `filtro` (todos, sin filtro). Arranca en el primero.
    pub fn combates_de_prueba(
        contenido: &ContenidoValidado,
        config: ConfiguracionPartida,
        filtro: Option<&str>,
    ) -> Result<Self, ErrorCrearPartida> {
        let filtro = filtro.map(str::to_lowercase);
        // Con filtro también se buscan los combates extra (fuera de la serie
        // automática); sin filtro, la serie de siempre, sin extras.
        let en_la_serie = combates_de_prueba().iter().copied();
        let combates: Vec<CombateDePrueba> = if filtro.is_some() {
            en_la_serie
                .chain(combates_extra_de_prueba().iter().copied())
                .filter(|c| {
                    c.nombre
                        .to_lowercase()
                        .contains(filtro.as_ref().unwrap().as_str())
                })
                .collect()
        } else {
            en_la_serie.collect()
        };
        if combates.is_empty() {
            return Err(error_crear(format!(
                "ningún combate de prueba se llama así: {}",
                filtro.unwrap_or_default()
            )));
        }
        let mut p = Self::nueva(contenido, config)?;
        p.eventos = Default::default();
        p.continuacion_evento = None;
        p.serie = Some(Serie {
            combates,
            actual: 0,
            cuenta: Cuenta::default(),
            filas: vec![],
        });
        p.empezar_combate_de_prueba();
        Ok(p)
    }

    /// Arma el combate actual de la serie, o la pantalla de resultados si ya
    /// no quedan.
    fn empezar_combate_de_prueba(&mut self) {
        let Some(serie) = &mut self.serie else {
            return;
        };
        let Some(combate) = serie.combates.get(serie.actual).copied() else {
            self.ataque = None;
            self.vista = VistaSesion::ResultadosCombates(serie.filas.clone());
            return;
        };
        serie.cuenta = Cuenta::default();
        let semilla = desert_tiger_core::azar::mezclar(self.semilla, serie.actual as u64);
        let armado = combate.mundo().and_then(|mundo| {
            let mut azar = AzarChaCha(ChaCha12Rng::seed_from_u64(semilla));
            combate
                .encuentro(&mundo, &self.contenido.clases().nucleo, &mut azar)
                .map(|e| (mundo, e))
        });
        let (mundo, mut motor) = match armado {
            Ok(a) => a,
            Err(e) => {
                self.fatal(CodigoFatalSesion::Motor, format!("{}: {e}", combate.nombre));
                return;
            }
        };
        motor.invulnerables = self.invulnerables;
        self.mundo = mundo;
        self.ordinal += 1;
        let azar = ChaCha12Rng::seed_from_u64(semilla ^ 0x617461717565);
        let activo = AtaqueActivo::nuevo(self.ordinal, motor, azar, None, &self.contenido);
        self.vista = VistaSesion::Encuentro(ataque::vista(&activo, &self.contenido, &self.mundo));
        self.ataque = Some(activo);
    }

    /// Anota el combate que terminó y pasa al siguiente.
    pub(super) fn cerrar_combate_de_prueba(&mut self) {
        let (Some(serie), Some(a)) = (&mut self.serie, &self.ataque) else {
            return;
        };
        let motor = &a.motor;
        let caidos = |aliado: bool| {
            motor
                .fichas
                .iter()
                .filter(|f| f.aliado == aliado && f.golpes >= 2)
                .count() as u8
        };
        let c = &serie.cuenta;
        let trabas = if c.bloqueado {
            "se trabó".to_owned()
        } else if c.sin_avance >= SIN_AVANCE {
            format!("{} pulsos sin avance", c.sin_avance)
        } else {
            String::new()
        };
        serie.filas.push(FilaCombatePrueba {
            nombre: serie.combates[serie.actual].nombre.to_owned(),
            resultado: match motor.desenlace {
                Some(Desenlace::Exito) => "Victoria",
                Some(Desenlace::Retirada) => "Retirada",
                Some(Desenlace::Captura { .. }) => "Captura",
                Some(Desenlace::Derrota) => "Derrota",
                None => "Sin terminar",
            }
            .to_owned(),
            pulsos: motor.pulso,
            caidos_grupo: caidos(true),
            caidos_rivales: caidos(false),
            cargas: c.cargas,
            choques: c.choques,
            persecuciones: c.persecuciones,
            trabas,
        });
        serie.actual += 1;
        self.empezar_combate_de_prueba();
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// La serie se juega entera, con las opciones por defecto, y termina en
    /// la pantalla de resultados con una fila por combate.
    #[test]
    fn la_serie_llega_a_los_resultados() {
        let c = crate::cargar_contenido(std::path::Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../content/base"
        )))
        .unwrap();
        let mut p =
            Partida::combates_de_prueba(&c, ConfiguracionPartida { semilla: Some(1) }, None)
                .unwrap();
        for _ in 0..40_000 {
            let i = match p.vista() {
                VistaSesion::ResultadosCombates(filas) => {
                    assert_eq!(filas.len(), combates_de_prueba().len());
                    return;
                }
                VistaSesion::Encuentro(v) if v.finalizado => IntencionFrontend::CerrarEncuentro {
                    id: v.id,
                    paso: v.paso,
                },
                VistaSesion::Encuentro(v) => match &v.decision {
                    Some(d) => IntencionFrontend::ElegirEncuentro {
                        id: v.id,
                        paso: v.paso,
                        opcion: d.por_defecto,
                    },
                    None => IntencionFrontend::AvanzarEncuentro {
                        id: v.id,
                        paso: v.paso,
                    },
                },
                VistaSesion::Fatal(f) => panic!("{}", f.mensaje),
                _ => panic!("vista inesperada en la serie"),
            };
            p.procesar(i).unwrap();
        }
        panic!("la serie no terminó");
    }

    #[test]
    fn el_filtro_encuentra_el_combate_extra_del_palacio() {
        let c = crate::cargar_contenido(std::path::Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../content/base"
        )))
        .unwrap();
        let p = Partida::combates_de_prueba(
            &c,
            ConfiguracionPartida { semilla: Some(1) },
            Some("Tres travesías"),
        )
        .unwrap();
        let serie = p.serie.as_ref().expect("serie de prueba");
        assert_eq!(serie.combates.len(), 1);
        assert!(serie.combates[0].nombre.contains("Tres travesías"));
        assert!(matches!(p.vista(), VistaSesion::Encuentro(_)));
    }
}
