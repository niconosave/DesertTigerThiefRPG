//! Con quién se juega: se pregunta antes de que empiece la partida.
use super::*;
use desert_tiger_core::{LoteOperaciones, OperacionMundo};

impl Partida {
    /// Una partida que primero pregunta con quién jugar.
    pub fn nueva_eligiendo(
        contenido: &ContenidoValidado,
        config: ConfiguracionPartida,
    ) -> Result<Self, ErrorCrearPartida> {
        if contenido.jugables().is_empty() {
            return Self::nueva(contenido, config);
        }
        let mut p = Self::preparada(contenido, config)?;
        p.eligiendo = true;
        let id = p.eventos.nueva_presentacion().map_err(error_crear)?;
        let opciones = contenido
            .jugables()
            .iter()
            .map(|(_, dice)| dice.clone())
            .collect();
        let donde = (p.mundo.ubicacion_grupo(), p.mundo.fecha());
        p.vista = VistaSesion::EsperandoDecisionEvento(VistaEvento::pregunta(
            id,
            "Una partida nueva",
            "¿Quién sos?".into(),
            opciones,
            donde,
        ));
        Ok(p)
    }
    /// Una partida con ese personaje.
    pub fn nueva_como(
        contenido: &ContenidoValidado,
        config: ConfiguracionPartida,
        actor: IdActor,
    ) -> Result<Self, ErrorCrearPartida> {
        let mut p = Self::preparada(contenido, config)?;
        p.jugar_como(actor).map_err(error_crear)?;
        p.empezar();
        Ok(p)
    }
    fn preparada(
        contenido: &ContenidoValidado,
        config: ConfiguracionPartida,
    ) -> Result<Self, ErrorCrearPartida> {
        let semilla = Self::semilla_de(config)?;
        let azar = Box::new(AzarChaCha(ChaCha12Rng::seed_from_u64(semilla)));
        Self::sin_empezar(contenido, azar, semilla)
    }
    pub(super) fn responder_personaje(
        &mut self,
        opcion: usize,
    ) -> Result<VistaSesion, ErrorIntencion> {
        let actor = self
            .contenido
            .jugables()
            .get(opcion)
            .ok_or(ErrorIntencion::OpcionNoVigente)?
            .0;
        self.eligiendo = false;
        match self.jugar_como(actor) {
            Ok(()) => self.empezar(),
            Err(e) => self.fatal(CodigoFatalSesion::EstadoInconsistente, e),
        }
        Ok(self.vista())
    }
    pub(super) fn jugar_como(&mut self, actor: IdActor) -> Result<(), String> {
        if actor != self.mundo.actor_jugador() {
            self.mundo
                .aplicar_lote(LoteOperaciones::uno(OperacionMundo::CambiarJugador {
                    actor,
                }))
                .map_err(|e| e.to_string())?;
        }
        // Del mapa conoce lo que ve desde donde está.
        let centro = self
            .contenido
            .presentacion()
            .lugar(self.mundo.ubicacion_grupo())
            .and_then(|l| l.coordenada_central())
            .ok_or("ese personaje no está en el mapa")?;
        self.vision = VisionMapa::nueva(&self.mapa);
        self.vision.observar(&self.mapa, centro);
        self.mundo_visible =
            proyectar_mundo(&self.mundo, &self.mapa, &self.contenido, &self.vision, None)?;
        self.vista = VistaSesion::Disponible(self.mundo_visible.clone());
        Ok(())
    }
}
