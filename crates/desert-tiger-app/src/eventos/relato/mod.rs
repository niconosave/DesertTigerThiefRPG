//! Los eventos escritos como un cuento: archivos `.evento` (diseño «formato de
//! los eventos»). `lector` arma el bloque, `frases` entiende las condiciones y
//! los cambios, y `ejecutar` lo recorre.
mod caminos;
mod ejecutar;
mod frases;
mod lector;
mod nombres;
mod prueba;
#[cfg(test)]
mod pruebas;

pub(crate) use caminos::recorrer;
pub(crate) use ejecutar::{Desenlace, Estado, Memoria, Parada, Pelea};
pub(crate) use lector::{agregar_eventos, leer_todos};
pub(crate) use nombres::Nombres;

use super::decorado::{FondoEvento, Vestuario};
use desert_tiger_core::acciones::intervenciones::ClasePunto;
use desert_tiger_core::{
    Caracteristica, ExtremoRelacion, Fecha, FinAsedio, IdNombreEvento, TipoRelacion,
};

/// A quién o a qué se refiere una frase.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Ref {
    Fijo(ExtremoRelacion),
    /// Un papel del bloque; el 0 es el protagonista.
    Papel(usize),
    Jugador,
    /// Un evento en el mundo, por su nombre: puede no haber empezado.
    Evento(IdNombreEvento),
}
/// Lo que se puede ordenar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mandado {
    Viajar(Ref),
    Asediar(Ref),
    Incendiar(Ref),
    Volver,
}
/// En qué anda un evento en el mundo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Marcha {
    Empezo,
    Sigue,
    /// Con el final normalizado, solo si terminó así.
    Termino(Option<String>),
}
/// El otro lado de una relación: alguien, o cualquiera que sea así.
#[derive(Clone, Debug)]
pub(super) enum Otro {
    Uno(Ref),
    Alguno(Vec<Caracteristica>),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Comparacion {
    Igual,
    OMas,
    OMenos,
}
#[derive(Clone, Copy, Debug)]
pub(crate) enum Unidad {
    Dias,
    Semanas,
    Meses,
    Anios,
}
#[derive(Clone, Debug)]
pub(super) enum Condicion {
    Todas(Vec<Condicion>),
    Alguna(Vec<Condicion>),
    No(Box<Condicion>),
    Es(Ref, Caracteristica),
    /// «es Miraz»: son el mismo.
    Mismo(Ref, Ref),
    /// Con `true`, la relación va del otro hacia este.
    Relacion(Ref, Vec<(TipoRelacion, bool)>, Otro),
    Hermano(Ref, Ref),
    En(Ref, Otro),
    Grupo(Ref, Ref),
    Encabeza(Ref),
    /// Lleva esa compañía.
    Lleva(Ref, Ref),
    Preso(Ref),
    /// Está haciendo un viaje; con el lugar, hacia ahí.
    EnCamino(Ref, Option<Ref>),
    /// Le ordenaron algo y no terminó de cumplirlo.
    ConOrden(Ref, Option<Mandado>),
    EsJugador(Ref),
    Anotado(String),
    Contador(String, Comparacion, i64),
    YaPaso(String),
    Pasaron(i64, Unidad, String),
    /// Hay quien pueda intentar esa prueba.
    Puede(Box<Intento>),
    Antes(Fecha),
    Despues(Fecha),
    Evento(IdNombreEvento, Marcha),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Clase {
    Persona,
    Lugar,
    Objeto,
}
#[derive(Clone, Debug)]
pub(super) struct Filtro {
    pub clase: Clase,
    pub papel: usize,
    pub condicion: Condicion,
    /// Deja afuera a los muertos.
    pub vivos: bool,
}
/// Cómo se llena un papel.
#[derive(Clone, Debug)]
pub(super) enum Busqueda {
    Fija(Ref),
    Primero(Vec<Busqueda>),
    Que(Filtro),
}
#[derive(Clone, Debug)]
pub(super) enum Cambio {
    Anotar {
        mundo: bool,
        nota: String,
    },
    Borrar(String),
    Sumar {
        mundo: bool,
        nota: String,
        n: i64,
    },
    Caracteristica(Ref, Caracteristica, bool),
    /// Alguien le hace algo a otro: queda así, y queda quién fue.
    Hacer(Ref, Ref, &'static str, TipoRelacion),
    Relacion(TipoRelacion, Ref, Ref, Option<String>, bool),
    Apresar(Ref, Ref),
    Esclavizar(Ref, Ref),
    /// Con `true`, se escapó: nadie lo liberó.
    Liberar(Ref, bool),
    Rescatar(Ref, Ref),
    Conocer(Ref, Ref),
    Llevar(Ref, Ref),
    Unir(Ref, Ref),
    DejarGrupo(Ref),
    Aparecer(Ref, Ref),
    /// Empieza un viaje, con sus días.
    Viajar(Ref, Ref),
    /// Una orden: de quién, a quién y qué.
    Ordenar(Ref, Ref, Mandado),
    /// Empieza un asedio.
    Asediar(Ref, Ref),
    /// Cómo termina el que lleva esa persona, o el que sufre ese lugar.
    DecidirAsedio(Ref, FinAsedio),
    /// Un lugar cambia de manos, con todo lo que implica.
    CambiarDeManos(Ref, Ref),
    GrupoEntra(Ref, Ref),
    GrupoSale(Ref, Ref),
    Entrar(Ref, Ref),
    Salir(Ref, Ref),
    Encabezar(Ref, Ref),
    /// Un evento en el mundo.
    EmpezarEvento(IdNombreEvento),
    TerminarEvento(IdNombreEvento, Option<String>),
    /// La partida sigue con otro personaje.
    Seguir(Ref),
    /// La acción que estaba por empezar no ocurre.
    Impedir,
    /// La partida termina; con `true`, el jugador ganó.
    Terminar(bool),
}
#[derive(Clone, Debug)]
pub(super) enum Parte {
    Fija(String),
    Nombre(Ref),
    /// Lo que le ordenaron al protagonista: «asediar Nuris».
    Orden,
}
pub(super) type Texto = Vec<Parte>;
#[derive(Clone, Debug)]
pub(super) struct Opcion {
    pub texto: Texto,
    pub si: Option<Condicion>,
    /// Por qué aparece, si tiene un requisito.
    pub porque: Option<Texto>,
    /// Con cuántas ganas la elige un NPC, y lo que las mueve un paso.
    pub ganas: usize,
    pub mas: Vec<Condicion>,
    pub menos: Vec<Condicion>,
    pub inicio: usize,
}
/// Quiénes pelean en un combate, además del grupo del protagonista.
#[derive(Clone, Debug)]
pub(super) struct Bandos {
    /// El primero que pueda pelear es el que manda.
    pub enemigos: Vec<Ref>,
    pub soldados: u8,
    pub aliados: Vec<Ref>,
    pub guardias: u8,
    /// Los que caen, si se pierde, mueren.
    pub a_muerte: bool,
}
/// Quién intenta una prueba.
#[derive(Clone, Copy, Debug)]
pub(super) enum Quien {
    /// El que mejor la hace, entre los que van en el grupo del protagonista.
    ElMejor,
    Uno(Ref),
}
#[derive(Clone, Debug)]
pub(super) struct Intento {
    pub prueba: std::sync::Arc<prueba::Prueba>,
    pub quien: Quien,
    pub otro: Option<Ref>,
    /// Dónde queda anotado quién la hizo.
    pub hueco: usize,
}
/// El bloque es una lista de instrucciones con saltos.
#[derive(Clone, Debug)]
pub(super) enum Instruccion {
    Escena(usize),
    Decir(Option<Ref>, Texto),
    /// Hasta que cambie la escena.
    Fondo(Option<FondoEvento>),
    /// De quién, o de todos; hasta que cambie o termine el evento.
    Equipo(Option<Ref>, Option<Vestuario>),
    /// La línea, para que el error diga dónde.
    Cambio(Cambio, usize),
    SiNo(Condicion, usize),
    Saltar(usize),
    /// Salta a otra escena: abandona las repeticiones en curso.
    IrA(usize),
    /// Quién elige, si no es el protagonista.
    Opciones(Option<Ref>, Vec<Opcion>),
    /// Lo que ve el jugador si está ahí y le pasa a otro.
    SeVe(Texto),
    /// Las caras, lo que suma o resta, y hasta qué número llega cada fila.
    Tabla(i64, Vec<(i64, Condicion)>, Vec<(i64, usize)>),
    /// El riesgo, lo que ayuda, lo que complica y a dónde va si sale mal.
    Dado(usize, Vec<Condicion>, Vec<Condicion>, usize),
    /// La misma prueba en todos los eventos, y a dónde va si sale mal.
    Prueba(Intento, usize),
    /// Los dos bandos, y a dónde va si se pierde.
    Combate(Bandos, usize),
    /// Sigue en esa escena cuando pase ese tiempo.
    Despues(usize, i64, Unidad),
    ParaCada(Filtro),
    Siguiente(usize),
    Hacer(usize),
    FinEscena,
    Fin,
}
#[derive(Clone, Copy, Debug)]
pub(crate) enum Cuando {
    Punto(ClasePunto),
    Fecha(Fecha),
    Hecho(Hecho),
    Accion(DeAccion),
    /// Es un motivo: cuando se suelta la traba.
    Motivo,
}
/// La acción que un evento espera, la haga quien la haga. El protagonista es el
/// que la hace.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DeAccion {
    pub(super) verbo: Verbo,
    pub(super) parte: ParteAccion,
    /// Sobre quién, qué cosa o en qué lugar; sin él, cualquiera.
    pub(super) objetivo: Option<Ref>,
    /// Quién la hace, si el protagonista es otro.
    pub(super) quien: Option<Ref>,
    /// El papel que guarda sobre quién fue.
    pub(super) papel: usize,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Verbo {
    Viajar,
    Atacar,
    Rescatar,
    Robar,
    Acampar,
    Asediar,
    /// La ciudad cae: el final de un asedio.
    Tomar,
    Incendiar,
    /// Cumplir una orden.
    Cumplir,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ParteAccion {
    /// Todavía no empezó: se puede impedir.
    PorHacer,
    /// Dura, y hay que decidir cómo sigue: solo un asedio.
    EnCurso,
    Lograda,
    Fallida,
}
impl DeAccion {
    pub fn punto(&self) -> ClasePunto {
        match self.parte {
            ParteAccion::PorHacer => {}
            ParteAccion::EnCurso => return ClasePunto::AsediarTramo,
            ParteAccion::Lograda | ParteAccion::Fallida => return ClasePunto::AccionTerminada,
        }
        match self.verbo {
            Verbo::Viajar => ClasePunto::ViajarInicio,
            Verbo::Atacar => ClasePunto::AtacarInicio,
            Verbo::Rescatar => ClasePunto::RescatarInicio,
            Verbo::Robar => ClasePunto::RecuperarInicio,
            Verbo::Acampar => ClasePunto::AcamparInicio,
            Verbo::Asediar => ClasePunto::AsediarInicio,
            Verbo::Tomar => ClasePunto::TomarInicio,
            Verbo::Incendiar => ClasePunto::IncendiarInicio,
            Verbo::Cumplir => ClasePunto::OrdenRecibida,
        }
    }
}
/// Lo que le pasa a alguien y un evento puede esperar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Hecho {
    QuedaHerido,
    CaePreso,
    Muere,
}
/// De mejor a peor, con las veces de cada cien que sale bien. El jugador no ve
/// ni la palabra ni el número.
pub(super) const RIESGOS: [(&str, usize); 4] = [
    ("seguro", 90),
    ("parejo", 50),
    ("arriesgado", 30),
    ("desesperado", 10),
];
/// Con cuántas ganas elige un NPC.
pub(super) const GANAS: [(&str, usize); 4] = [
    ("nunca", 0),
    ("raro", 1),
    ("a veces", 4),
    ("casi siempre", 16),
];
/// Lo que alguien quiere hacer. Las condiciones del bloque lo tienen frenado;
/// cuando se cumplen, un NPC lo hace, y al jugador solo se le dice.
#[derive(Clone, Debug)]
pub(crate) struct Motivo {
    /// Sin esto, lo cuenta la escena, que también le pregunta al jugador.
    pub(super) hace: Option<Cambio>,
    /// Con cuántas ganas, y lo que las mueve un paso.
    pub(super) ganas: usize,
    pub(super) mas: Vec<Condicion>,
    pub(super) menos: Vec<Condicion>,
    /// Los días en que una condición de fecha puede soltarlo.
    pub dias: Vec<Fecha>,
}
/// Cuántas veces de cada cien se anima, según sus ganas. Si no, lo vuelve a
/// pensar a los días.
pub(super) const ANIMO: [usize; 4] = [0, 15, 50, 90];
pub(super) const DIAS_PARA_PENSAR: u32 = 10;
#[derive(Clone, Debug)]
pub(crate) struct Bloque {
    pub titulo: String,
    pub archivo: String,
    pub cuando: Cuando,
    pub primero: bool,
    pub se_repite: bool,
    pub motivo: Option<Motivo>,
    pub(super) papeles: Vec<Busqueda>,
    /// Los papeles y los huecos de «para cada».
    pub(super) huecos: usize,
    pub(super) si: Condicion,
    /// Lo que espera un tiempo se olvida si esto deja de cumplirse.
    pub(super) mientras: Condicion,
    pub(super) escenas: Vec<String>,
    pub(super) codigo: Vec<Instruccion>,
}
