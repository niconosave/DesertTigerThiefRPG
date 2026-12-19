//! Lo terminado de la dirección: el historial y las maniobras terminadas
//! (PLAN-2026-090, regla 6). No se copia en cada pulso: es una lista
//! compartida, que al copiar el encuentro solo suma una referencia y a la que
//! cada pulso agrega al final.
use std::fmt;
use std::sync::Arc;

struct Nodo<T> {
    valor: T,
    previo: Option<Arc<Nodo<T>>>,
}

/// Lista que solo crece al final. Copiarla cuesta una referencia.
pub(in crate::encuentros) struct Lista<T> {
    ultimo: Option<Arc<Nodo<T>>>,
    largo: usize,
}

impl<T> Lista<T> {
    pub(in crate::encuentros) fn nueva() -> Self {
        Self {
            ultimo: None,
            largo: 0,
        }
    }
    pub(in crate::encuentros) fn agregar(&mut self, valor: T) {
        let previo = self.ultimo.take();
        self.ultimo = Some(Arc::new(Nodo { valor, previo }));
        self.largo += 1;
    }
    /// Del último al primero.
    pub(in crate::encuentros) fn recientes(&self) -> impl Iterator<Item = &T> {
        let mut nodo = self.ultimo.as_deref();
        std::iter::from_fn(move || {
            let n = nodo?;
            nodo = n.previo.as_deref();
            Some(&n.valor)
        })
    }
    /// Del primero al último.
    pub(in crate::encuentros) fn en_orden(&self) -> Vec<&T> {
        let mut v: Vec<&T> = self.recientes().collect();
        v.reverse();
        v
    }
}

impl<T> Clone for Lista<T> {
    fn clone(&self) -> Self {
        Self {
            ultimo: self.ultimo.clone(),
            largo: self.largo,
        }
    }
}

impl<T: PartialEq> PartialEq for Lista<T> {
    fn eq(&self, otra: &Self) -> bool {
        self.largo == otra.largo && self.recientes().eq(otra.recientes())
    }
}
impl<T: Eq> Eq for Lista<T> {}

impl<T: fmt::Debug> fmt::Debug for Lista<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.en_orden()).finish()
    }
}

impl<T> Drop for Lista<T> {
    /// Suelta la cadena sin recursión, para que una lista larga no agote la
    /// pila.
    fn drop(&mut self) {
        let mut nodo = self.ultimo.take();
        while let Some(n) = nodo {
            match Arc::try_unwrap(n) {
                Ok(mut n) => nodo = n.previo.take(),
                Err(_) => break,
            }
        }
    }
}
