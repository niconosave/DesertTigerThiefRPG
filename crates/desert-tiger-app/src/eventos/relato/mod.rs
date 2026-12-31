//! Los eventos escritos como un cuento: archivos `.evento` (diseño «formato de
//! los eventos»). `lector` arma el bloque, `frases` entiende las condiciones y
//! los cambios, y `ejecutar` lo recorre.
mod ejecutar;
mod frases;
mod lector;
mod nombres;
#[cfg(test)]
mod pruebas;

pub(crate) use ejecutar::{Estado, Memoria, Parada};
pub(crate) use lector::leer_todos;
pub(crate) use nombres::Nombres;

use desert_tiger_core::acciones::intervenciones::ClasePunto;
use desert_tiger_core::{Caracteristica, ExtremoRelacion, Fecha, TipoRelacion};

/// A quién o a qué se refiere una frase.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Ref {
    Fijo(ExtremoRelacion),
    /// Un papel del bloque; el 0 es el protagonista.
    Papel(usize),
    Jugador,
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
pub(super) enum Unidad {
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
    En(Ref, Ref),
    Grupo(Ref, Ref),
    Encabeza(Ref),
    Preso(Ref),
    EsJugador(Ref),
    Anotado(String),
    Contador(String, Comparacion, i64),
    YaPaso(String),
    Pasaron(i64, Unidad, String),
    Antes(Fecha),
    Despues(Fecha),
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
    Anotar { mundo: bool, nota: String },
    Borrar(String),
    Sumar { mundo: bool, nota: String, n: i64 },
    Caracteristica(Ref, Caracteristica, bool),
    Relacion(TipoRelacion, Ref, Ref, Option<String>, bool),
    Apresar(Ref, Ref),
    Esclavizar(Ref, Ref),
    Liberar(Ref),
    Conocer(Ref, Ref),
    Llevar(Ref, Ref),
    Matar(Ref, Ref),
    Unir(Ref, Ref),
    DejarGrupo(Ref),
    Aparecer(Ref, Ref),
    GrupoEntra(Ref, Ref),
    GrupoSale(Ref, Ref),
    Entrar(Ref, Ref),
    Salir(Ref, Ref),
    Encabezar(Ref, Ref),
}
#[derive(Clone, Debug)]
pub(super) enum Parte {
    Fija(String),
    Nombre(Ref),
}
pub(super) type Texto = Vec<Parte>;
#[derive(Clone, Debug)]
pub(super) struct Opcion {
    pub texto: Texto,
    pub si: Option<Condicion>,
    pub inicio: usize,
}
/// El bloque es una lista de instrucciones con saltos.
#[derive(Clone, Debug)]
pub(super) enum Instruccion {
    Escena(usize),
    Decir(Option<Ref>, Texto),
    /// La línea, para que el error diga dónde.
    Cambio(Cambio, usize),
    SiNo(Condicion, usize),
    Saltar(usize),
    /// Salta a otra escena: abandona las repeticiones en curso.
    IrA(usize),
    Opciones(Vec<Opcion>),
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
}
#[derive(Clone, Debug)]
pub(crate) struct Bloque {
    pub titulo: String,
    pub archivo: String,
    pub cuando: Cuando,
    pub primero: bool,
    pub se_repite: bool,
    pub(super) papeles: Vec<Busqueda>,
    /// Los papeles y los huecos de «para cada».
    pub(super) huecos: usize,
    pub(super) si: Condicion,
    pub(super) escenas: Vec<String>,
    pub(super) codigo: Vec<Instruccion>,
}
