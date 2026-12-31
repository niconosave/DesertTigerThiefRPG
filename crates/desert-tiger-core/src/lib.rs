//! Reglas y estado reglado de Desert Tiger Thief RPG.

pub mod acciones;
pub mod azar;
mod calendario;
pub mod encuentros;
mod modelo;
pub mod perfil;

pub use calendario::{
    Duracion, ErrorCalendario, Fecha, FraccionDia, InstanteAccion, Mes, TiempoAccion,
    proyectar_tiempo,
};
pub use modelo::{
    Actor, ActorInicial, CambioConfirmado, CambiosConfirmados, Caracteristica, ClaveVariableGlobal,
    DatosInicialesMundo, ErrorCaracteristica, ErrorClaveVariableGlobal, ErrorConstruirMundo,
    ErrorConsultaRelacion, ErrorConsultaVariableGlobal, ErrorIdentificador, ErrorOperacionMundo,
    ErrorTraslado, ExtremoRelacion, Grupo, IdActor, IdConcepto, IdLugar, IdMapa, IdRelacion,
    LoteOperaciones, Lugar, LugarInicial, MAX_BYTES_CARACTERISTICA,
    MAX_BYTES_CLAVE_VARIABLE_GLOBAL, Mundo, MundoPreparado, OperacionMundo, Relacion,
    RelacionInicial, TipoRelacion, TipoVariableGlobal, TrasladoConfirmado, ValorVariableGlobal,
    VariableGlobalInicial,
};

pub use modelo::{HermanoDerivado, Progenitores, UbicacionActor};

pub use modelo::{ActorColectivo, ColectivoInicial, IdColectivo};

pub use modelo::{IdObjeto, Objeto, ObjetoInicial};

pub use modelo::{Asedio, FinAsedio, cambiar_de_manos};
pub use modelo::{Encargo, Orden, PasoOrden};
pub use modelo::{EtapaViaje, PasoViaje, Viaje};

pub use modelo::{EventoMundo, FinEvento, IdEvento, IdNombreEvento};
