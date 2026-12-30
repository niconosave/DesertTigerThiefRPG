#[cfg(feature = "audio")]
mod ambientes;
#[cfg(feature = "audio")]
mod combate;
mod configuracion;
#[cfg(feature = "audio")]
mod dispositivo;
#[cfg(feature = "audio")]
mod fogata;
#[cfg(feature = "audio")]
mod fuentes;
#[cfg(feature = "audio")]
mod motor;
mod paisaje;
#[cfg(feature = "audio")]
mod partitura;
#[cfg(feature = "audio")]
mod preparacion_musica;
#[cfg(feature = "audio")]
mod reproductor;
#[cfg(feature = "audio")]
mod riachuelo;
#[cfg(feature = "audio")]
mod transicion;

use configuracion::{
    ConfiguracionAmbientes, ConfiguracionAudio, ConfiguracionFogataAudio, ConfiguracionMusica,
};
use std::path::Path;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct AmbienteSonoro {
    pub exterior: bool,
    pub fogata: bool,
    pub rio: bool,
    pub mar: bool,
    pub bosque: bool,
}

impl AmbienteSonoro {
    pub(crate) const SILENCIO: Self = Self {
        exterior: false,
        fogata: false,
        rio: false,
        mar: false,
        bosque: false,
    };
    #[cfg(test)]
    const FOGATA: Self = Self {
        fogata: true,
        ..Self::SILENCIO
    };
    pub(crate) fn del_lugar(
        mundo: &desert_tiger_app::VistaMundo,
        lugar: desert_tiger_app::IdLugar,
        fogata: bool,
    ) -> Self {
        paisaje::seleccionar(mundo, lugar, fogata)
    }
    #[cfg(feature = "audio")]
    fn codigo(self) -> u8 {
        u8::from(self.fogata)
            | (u8::from(self.exterior) << 2)
            | (u8::from(self.rio) << 3)
            | (u8::from(self.mar) << 4)
            | (u8::from(self.bosque) << 5)
    }
}

/// Sonido breve del combate, disparado en su momento de foco. Los que llevan
/// voz dicen con qué garganta suenan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SonidoCombate {
    /// Dos hojas que chocan sin herir.
    Choque,
    /// Un corte y el quejido del herido.
    Herida(Timbre),
    /// Un corte, el gemido y el cuerpo que cae.
    Caida(Timbre),
    /// Un corte, el último aliento y el cuerpo que cae.
    Muerte(Timbre),
    /// Escudos que chocan, el gruñido de quien empuja y los pies que se
    /// arrastran.
    Empuje(Timbre),
    /// El esfuerzo de quien levanta a un caído.
    Levanta(Timbre),
    /// Cuero y metal: el equipo de muchos que se lanzan a la vez.
    Acometida,
    /// Una hoja que sierra las ataduras, el chasquido de la cuerda y el
    /// alivio del liberado.
    Libera(Timbre),
    /// Chapoteo breve de una ficha que nada, con burbujas.
    Nado,
    /// El impulso, el aire que corta quien salta y el golpe al caer.
    Salto(Timbre),
    /// El mismo salto, pero termina en un chapuzón.
    SaltoAlAgua(Timbre),
    /// Manos que se agarran a la pared y el esfuerzo de subir.
    Trepa(Timbre),
    /// El murmullo de un guardia que oyó algo y se pregunta qué fue.
    Oye(Timbre),
    /// El grito del guardia que descubre a un intruso, y el eco de otro.
    Alarma(Timbre),
    /// Las piezas de metal de la ganzúa que tantean y golpean el cerrojo.
    Ganzua,
    /// El aire que se junta y el gruñido de quien se prepara para un golpe
    /// pesado.
    Esfuerzo(Timbre),
    /// El pestillo que se suelta y las bisagras de la puerta que se abre.
    PuertaAbre,
    /// La madera que se parte y los pedazos que caen al piso.
    PuertaRota,
    /// El golpe fuerte y grave contra una puerta que aguanta.
    GolpeSordo,
    /// Una sílaba de quien habla en un diálogo (PLAN-2026-104).
    Habla(SilabaVoz),
}

/// Una sílaba: la voz de quien habla, cómo tiene la boca y si grita.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SilabaVoz {
    pub(crate) voz: desert_tiger_app::VozActor,
    pub(crate) forma: desert_tiger_app::FormaBoca,
    pub(crate) grita: bool,
}

/// Garganta de quien se queja o hace fuerza.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Timbre {
    #[default]
    Humano,
    /// Gente tigre: gruñe y bufa.
    Tigre,
}

impl SonidoCombate {
    /// Clase en los bits bajos; el timbre, en el alto del primer byte. Una
    /// sílaba lleva además su voz, su variación, la boca y el grito.
    #[cfg(feature = "audio")]
    fn codigo(self) -> u32 {
        if let Self::Habla(s) = self {
            use desert_tiger_app::{FormaBoca, VozBase};
            let base = VozBase::TODAS
                .iter()
                .position(|(_, v)| *v == s.voz.base)
                .unwrap_or(0) as u32;
            let forma = match s.forma {
                FormaBoca::Abierta => 0,
                FormaBoca::Dientes => 1,
                FormaBoca::U => 2,
            };
            return 19
                | (base << 8)
                | (u32::from(s.voz.variacion) << 16)
                | (forma << 24)
                | (u32::from(s.grita) << 26);
        }
        let (clase, timbre) = match self {
            Self::Choque => (0, Timbre::Humano),
            Self::Herida(t) => (1, t),
            Self::Caida(t) => (2, t),
            Self::Muerte(t) => (3, t),
            Self::Empuje(t) => (4, t),
            Self::Levanta(t) => (5, t),
            Self::Acometida => (6, Timbre::Humano),
            Self::Libera(t) => (7, t),
            Self::Oye(t) => (8, t),
            Self::Alarma(t) => (9, t),
            Self::Nado => (10, Timbre::Humano),
            Self::Salto(t) => (11, t),
            Self::SaltoAlAgua(t) => (12, t),
            Self::Trepa(t) => (13, t),
            Self::Ganzua => (14, Timbre::Humano),
            Self::Esfuerzo(t) => (15, t),
            Self::PuertaAbre => (16, Timbre::Humano),
            Self::PuertaRota => (17, Timbre::Humano),
            Self::GolpeSordo => (18, Timbre::Humano),
            Self::Habla(_) => unreachable!(),
        };
        clase | if timbre == Timbre::Tigre { 0x80 } else { 0 }
    }
    #[cfg(feature = "audio")]
    fn desde(codigo: u32) -> Option<Self> {
        if codigo & 0x7f == 19 {
            use desert_tiger_app::{FormaBoca, VozActor, VozBase};
            return Some(Self::Habla(SilabaVoz {
                voz: VozActor {
                    base: VozBase::TODAS.get((codigo >> 8 & 0xff) as usize)?.1,
                    variacion: (codigo >> 16 & 0xff) as u8,
                },
                forma: match codigo >> 24 & 0b11 {
                    0 => FormaBoca::Abierta,
                    1 => FormaBoca::Dientes,
                    _ => FormaBoca::U,
                },
                grita: codigo >> 26 & 1 == 1,
            }));
        }
        let codigo = codigo as u8;
        let t = if codigo & 0x80 != 0 {
            Timbre::Tigre
        } else {
            Timbre::Humano
        };
        Some(match codigo & 0x7f {
            0 => Self::Choque,
            1 => Self::Herida(t),
            2 => Self::Caida(t),
            3 => Self::Muerte(t),
            4 => Self::Empuje(t),
            5 => Self::Levanta(t),
            6 => Self::Acometida,
            7 => Self::Libera(t),
            8 => Self::Oye(t),
            9 => Self::Alarma(t),
            10 => Self::Nado,
            11 => Self::Salto(t),
            12 => Self::SaltoAlAgua(t),
            13 => Self::Trepa(t),
            14 => Self::Ganzua,
            15 => Self::Esfuerzo(t),
            16 => Self::PuertaAbre,
            17 => Self::PuertaRota,
            18 => Self::GolpeSordo,
            _ => return None,
        })
    }
}

/// Cuántos se mueven en el tablero, caminando o corriendo.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct PasoCombate {
    pub(crate) marchan: u8,
    pub(crate) corren: u8,
}

impl PasoCombate {
    /// Tope de lo que se transmite: más que esto ya suena a tropa.
    const TOPE: u8 = 7;

    #[cfg_attr(not(feature = "audio"), allow(dead_code))]
    pub(crate) fn quieto(self) -> bool {
        self.marchan == 0 && self.corren == 0
    }

    #[cfg_attr(not(feature = "audio"), allow(dead_code))]
    fn codigo(self) -> u8 {
        self.marchan.min(Self::TOPE) | (self.corren.min(Self::TOPE) << 3)
    }

    #[cfg_attr(not(feature = "audio"), allow(dead_code))]
    fn desde(codigo: u8) -> Self {
        Self {
            marchan: codigo & Self::TOPE,
            corren: (codigo >> 3) & Self::TOPE,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(feature = "audio"), allow(dead_code))]
pub(crate) enum AvisoAudio {
    SinDispositivo,
    Configuracion,
    Creacion,
    Arranque,
    Flujo,
    MuestraNoFinita,
    Musica,
}

impl AvisoAudio {
    pub(crate) fn mensaje(self) -> &'static str {
        match self {
            Self::Musica => "Música no disponible. Los demás sonidos continúan.",
            _ => "Audio no disponible. El juego continúa sin sonido.",
        }
    }
}

pub(crate) struct PreparacionAudio {
    config: Option<ConfiguracionAudio>,
}

pub(crate) fn preparar(habilitado: bool, raiz: &Path) -> Result<PreparacionAudio, String> {
    let config = if habilitado && cfg!(feature = "audio") {
        Some(ConfiguracionAudio {
            fogata: ConfiguracionFogataAudio::cargar(&raiz.join("fogata.ron"))?,
            ambientes: ConfiguracionAmbientes::cargar(&raiz.join("ambientes.ron"))?,
            musica: ConfiguracionMusica::cargar(&raiz.join("musica"))?,
        })
    } else {
        None
    };
    Ok(PreparacionAudio { config })
}

#[derive(Default)]
pub(crate) struct ControlAudio {
    #[cfg(feature = "audio")]
    salida: Option<dispositivo::SalidaAudio>,
    #[cfg(feature = "audio")]
    preparacion_musica: Option<preparacion_musica::TrabajoMusica>,
    #[cfg(feature = "audio")]
    repertorio: Option<preparacion_musica::RepertorioCompartido>,
    aviso: Option<AvisoAudio>,
    ambiente: AmbienteSonoro,
    ajustes_musica: Option<crate::musica_campamento::AgendaMusica>,
}

impl ControlAudio {
    pub(crate) fn iniciar(preparacion: PreparacionAudio) -> Self {
        #[cfg(feature = "audio")]
        if let Some(mut config) = preparacion.config {
            let ajustes = (config.musica.volumen > 0.0).then_some(config.musica.agenda);
            let repertorio = config.musica.piezas.clone();
            let pendientes = std::mem::take(&mut config.musica.pendientes);
            let mut control = Self::desde_apertura(dispositivo::SalidaAudio::abrir(config));
            control.ajustes_musica = ajustes;
            control.repertorio = Some(repertorio.clone());
            if control.salida.is_some() && ajustes.is_some() && !pendientes.is_empty() {
                match preparacion_musica::TrabajoMusica::iniciar(pendientes, repertorio) {
                    Ok(trabajo) => control.preparacion_musica = Some(trabajo),
                    Err(_) => control.aviso = Some(AvisoAudio::Musica),
                }
            }
            return control;
        }
        #[cfg(not(feature = "audio"))]
        let _ = preparacion.config;
        Self::default()
    }

    #[cfg(feature = "audio")]
    fn desde_apertura(apertura: Result<dispositivo::SalidaAudio, AvisoAudio>) -> Self {
        let mut control = Self::default();
        match apertura {
            Ok(salida) => control.salida = Some(salida),
            Err(aviso) => control.aviso = Some(aviso),
        }
        control
    }

    pub(crate) fn actualizar(&mut self, ambiente: AmbienteSonoro) {
        #[cfg(feature = "audio")]
        {
            if let Some(fallo) = self.salida.as_ref().and_then(|s| s.fallo()) {
                self.salida = None;
                self.preparacion_musica = None;
                self.aviso = Some(fallo);
            }
            if let Some(trabajo) = &mut self.preparacion_musica
                && let Some(Err(_)) = trabajo.revisar()
            {
                self.aviso = Some(AvisoAudio::Musica);
            }
            if self.ambiente != ambiente
                && let Some(salida) = &self.salida
            {
                salida.ordenar(ambiente.codigo());
            }
        }
        self.ambiente = ambiente;
    }

    pub(crate) fn tomar_aviso(&mut self) -> Option<AvisoAudio> {
        self.aviso.take()
    }

    pub(crate) fn ajustes_musica(&self) -> Option<crate::musica_campamento::AgendaMusica> {
        #[cfg(feature = "audio")]
        {
            self.salida.as_ref()?;
            let repertorio = self.repertorio.as_ref()?.get()?.as_ref().ok()?;
            repertorio.audible.then_some(self.ajustes_musica?)
        }
        #[cfg(not(feature = "audio"))]
        {
            self.ajustes_musica
        }
    }

    pub(crate) fn disponible(&self) -> bool {
        #[cfg(feature = "audio")]
        {
            self.salida.is_some()
        }
        #[cfg(not(feature = "audio"))]
        {
            false
        }
    }

    pub(crate) fn solicitar_musica(&self, evento: u32) {
        #[cfg(feature = "audio")]
        if let Some(salida) = &self.salida {
            salida.solicitar_musica(evento);
        }
        #[cfg(not(feature = "audio"))]
        let _ = evento;
    }

    pub(crate) fn sonar(&self, sonido: SonidoCombate) {
        #[cfg(feature = "audio")]
        if let Some(salida) = &self.salida {
            salida.sonar(sonido.codigo());
        }
        #[cfg(not(feature = "audio"))]
        let _ = sonido;
    }

    pub(crate) fn pasos(&self, paso: PasoCombate) {
        #[cfg(feature = "audio")]
        if let Some(salida) = &self.salida {
            salida.pasos(paso.codigo());
        }
        #[cfg(not(feature = "audio"))]
        let _ = paso;
    }

    pub(crate) fn estado_musica(&self) -> Option<crate::musica_campamento::ProgresoMusica> {
        #[cfg(feature = "audio")]
        {
            self.salida.as_ref().and_then(|s| s.estado_musica())
        }
        #[cfg(not(feature = "audio"))]
        {
            None
        }
    }

    pub(crate) fn cerrar(&mut self) {
        #[cfg(feature = "audio")]
        {
            self.preparacion_musica = None;
        }
        #[cfg(feature = "audio")]
        if let Some(salida) = self.salida.take() {
            salida.cerrar();
        }
        self.ambiente = AmbienteSonoro::SILENCIO;
        self.ajustes_musica = None;
    }
}

#[cfg(feature = "audio")]
pub(crate) fn previsualizar(entrada: &Path, salida: &Path) -> Result<f64, String> {
    partitura::previsualizar(entrada, salida)
}

impl Drop for ControlAudio {
    fn drop(&mut self) {
        self.cerrar();
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn deshabilitado_no_carga_recursos_ni_abre_dispositivo() {
        let preparacion = preparar(false, Path::new("/ruta/ausente")).unwrap();
        assert!(preparacion.config.is_none());
        let mut control = ControlAudio::iniciar(preparacion);
        control.actualizar(AmbienteSonoro::FOGATA);
        control.actualizar(AmbienteSonoro::FOGATA);
        assert!(control.tomar_aviso().is_none());
        control.cerrar();
        control.cerrar();
    }

    #[cfg(not(feature = "audio"))]
    #[test]
    fn compilacion_sin_audio_omite_recursos_aunque_esten_habilitados() {
        assert!(
            preparar(true, Path::new("/ruta/ausente"))
                .unwrap()
                .config
                .is_none()
        );
    }

    #[cfg(feature = "audio")]
    #[test]
    fn fallo_de_inicio_avisa_una_vez_y_no_reintenta() {
        for aviso in [
            AvisoAudio::SinDispositivo,
            AvisoAudio::Configuracion,
            AvisoAudio::Creacion,
            AvisoAudio::Arranque,
        ] {
            let mut control = ControlAudio::desde_apertura(Err(aviso));
            assert_eq!(control.tomar_aviso(), Some(aviso));
            for ambiente in [
                AmbienteSonoro::FOGATA,
                AmbienteSonoro::SILENCIO,
                AmbienteSonoro::FOGATA,
            ] {
                control.actualizar(ambiente);
                assert!(control.salida.is_none());
                assert!(control.tomar_aviso().is_none());
            }
            control.cerrar();
        }
        assert!(preparar(true, Path::new("/ruta/ausente")).is_err());
    }

    #[cfg(feature = "audio")]
    #[test]
    fn procesar_sonido_no_cambia_el_cierre_del_campamento_ni_el_viaje() {
        use desert_tiger_app::{
            AccionDisponible, ConfiguracionPartida, IntencionFrontend, Partida, VistaSesion,
            cargar_contenido,
        };
        let contenido =
            cargar_contenido(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/base"))
                .unwrap();
        let recorrer = |con_audio: bool| {
            let mut partida =
                Partida::nueva(&contenido, ConfiguracionPartida { semilla: Some(7) }).unwrap();
            let mut motor =
                motor::MotorAudio::nuevo(configuracion::fixture(0.25, 0.18, [8.0, 0.6]), 48000)
                    .unwrap();
            let campamento = match partida
                .procesar(IntencionFrontend::ComenzarCampamento)
                .unwrap()
            {
                VistaSesion::Acampando(c) => c,
                _ => panic!("campamento esperado"),
            };
            if con_audio {
                motor.ordenar(motor::FOGATA);
                for _ in 0..48000 {
                    motor.siguiente();
                }
                motor.ordenar(motor::SILENCIO);
                for _ in 0..12000 {
                    motor.siguiente();
                }
            }
            let mundo = match partida
                .procesar(IntencionFrontend::AbandonarCampamento {
                    campamento: campamento.id,
                })
                .unwrap()
            {
                VistaSesion::Disponible(m) => m,
                _ => panic!("mundo esperado"),
            };
            let destino = mundo
                .acciones
                .iter()
                .find_map(|a| match a {
                    AccionDisponible::Viajar { destinos } => destinos.first().copied(),
                    _ => None,
                })
                .unwrap();
            let mut actual = partida
                .procesar(IntencionFrontend::ComenzarViaje { destino })
                .unwrap();
            let mut vistas = vec![VistaSesion::Disponible(mundo)];
            for _ in 0..500 {
                vistas.push(actual.clone());
                actual = match actual {
                    VistaSesion::Disponible(_) => return vistas,
                    VistaSesion::PresentandoAccion(f) => partida
                        .procesar(IntencionFrontend::ContinuarPresentacion { fragmento: f.id })
                        .unwrap(),
                    VistaSesion::EsperandoDecision(d) => partida
                        .procesar(IntencionFrontend::ResponderDecision {
                            decision: d.id,
                            opcion: d.opciones[0].id,
                        })
                        .unwrap(),
                    _ => panic!("estado inesperado"),
                };
            }
            panic!("el viaje no terminó");
        };
        assert_eq!(recorrer(false), recorrer(true));
    }
}
