//! Capa 6: la dirección (planes, comportamientos y papeles). PLAN-2026-090.
use super::*;

pub(super) mod carrera;
pub(super) mod combate;
pub(super) mod comportamientos;
pub(super) mod golpe;
pub(super) mod lectura;
pub(super) mod planes;
pub(super) mod postura;
pub(super) mod registro;
pub(super) mod reparto;
pub(super) mod seguimiento;
pub(super) mod temple;

/// El estado de la dirección, agrupado (PLAN-2026-090, 6.2b). Es un campo
/// de `Encuentro`: se copia y se descarta con él en cada avance.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Direccion {
    pub(in crate::encuentros) planes: Vec<PlanLocal>,
    pub(in crate::encuentros) direcciones: BTreeMap<IdFicha, DireccionFicha>,
    pub(in crate::encuentros) proximo_comportamiento: u16,
    pub(in crate::encuentros) limite_direccion: u16,
    pub(in crate::encuentros) transiciones_direccion: u16,
    pub(in crate::encuentros) comportamientos: BTreeMap<IdComportamiento, ComportamientoActivo>,
    pub(in crate::encuentros) memoria_planes: BTreeMap<IdPlan, MemoriaPlan>,
    /// Lo terminado no se copia en cada pulso (regla 6): el historial y las
    /// maniobras terminadas son listas compartidas.
    pub(in crate::encuentros) historial_direccion: registro::Lista<SucesoDireccion>,
    pub(in crate::encuentros) terminadas: registro::Lista<ComportamientoActivo>,
    /// Cómo quedó el encargo de cada uno en el último reparto (en espera,
    /// sin ruta): el plan lo lee.
    pub(in crate::encuentros) reparto: BTreeMap<IdFicha, reparto::EstadoEncargo>,
    /// Quien escolta y recibió un golpe sin devolverlo: lo devuelve antes de
    /// cumplir su encargo.
    pub(in crate::encuentros) por_devolver: BTreeSet<IdFicha>,
    /// Bandos en alerta.
    pub(in crate::encuentros) alerta: BTreeSet<bool>,
    /// Paso elegido para cada actor que avanza o espera en guardia.
    /// Movimientos tácticos planificados para el pulso.
    pub(in crate::encuentros) movimientos: BTreeMap<IdFicha, postura::Movimiento>,
    /// La casilla a la que eligió ir cada uno en el reparto del último pulso
    /// (los encargos `Ir`): a igual preferencia, la sostiene.
    pub(in crate::encuentros) destinos: BTreeMap<IdFicha, Posicion>,
    /// Dónde estaba cada ficha al empezar el pulso anterior: para ver quién
    /// se aleja de quién.
    pub(in crate::encuentros) previas: BTreeMap<IdFicha, Posicion>,
    pub(in crate::encuentros) decision_evacuacion: Vec<IdFicha>,
    /// Las puertas con llave que el jugador mandó dejar: para el grupo son
    /// una pared, aunque alguien pueda seguir intentando (puertas de calle,
    /// §9).
    pub(in crate::encuentros) puertas_descartadas: BTreeSet<IdElementoLocal>,
    /// Decisión que espera al jugador: el encuentro no avanza hasta que elija.
    pub(in crate::encuentros) oportunidad: Option<Oportunidad>,
    /// Temple por bando (aliado = true).
    pub(in crate::encuentros) temple: BTreeMap<bool, EstadoTemple>,
    /// Bandos que perdieron un compañero en el pulso anterior.
    pub(in crate::encuentros) caida_reciente: BTreeSet<bool>,
    /// Lo que el grupo vio vigilar, casilla por casilla: de ahí deduce la
    /// previsión.
    pub(in crate::encuentros) memoria_vigilancia: memoria_vigilancia::MemoriaVigilancia,
    /// El plan sigiloso que, sin encontrar paso con la memoria, recurre a
    /// simular a los guardias (el respaldo).
    pub(in crate::encuentros) respaldo_vigilancia: Option<IdPlan>,
    /// Lo que cada bando anotó de la amenaza (`[defensores, grupo]`): por
    /// dónde vino el rival y las salidas peligrosas.
    pub(in crate::encuentros) notas_amenaza: [amenaza::NotasAmenaza; 2],
    /// Mente del grupo (capa 4): lo que sabe de cada rival y cómo lo lee
    /// (ver `lectura.rs`).
    pub(in crate::encuentros) lectura: LecturaRivales,
    /// La carrera de una carga en curso, si la hay.
    pub(in crate::encuentros) carrera: Option<carrera::Carrera>,
}

impl Encuentro {
    /// Los planes de los dos bandos.
    pub fn planes(&self) -> &[PlanLocal] {
        &self.direccion.planes
    }
    /// Acceso para armar escenarios de prueba desde la app (antes `planes`
    /// era un campo público).
    #[doc(hidden)]
    pub fn planes_mut(&mut self) -> &mut Vec<PlanLocal> {
        &mut self.direccion.planes
    }
    /// La decisión que espera al jugador, si la hay.
    pub fn oportunidad(&self) -> Option<&Oportunidad> {
        self.direccion.oportunidad.as_ref()
    }
    /// Los caídos que no se pudieron sacar y esperan la decisión del jugador.
    pub fn decision_evacuacion(&self) -> &[IdFicha] {
        &self.direccion.decision_evacuacion
    }
}
