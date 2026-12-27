//! Abrir una puerta (contrato 16, 4.5).
use super::super::*;

impl Encuentro {
    /// Abre la puerta pedida si seguía cerrada al empezar el pulso y está a su alcance.
    pub(in super::super) fn abrir(&mut self, i: usize, antes: &[Ficha], intentos: &[Intento]) {
        let abrir = match intentos[i] {
            Intento::Abrir(id)
                if self.puertas_inicio.get(&id) == Some(&EstadoPuerta::Cerrada)
                    // Los del lugar tienen la llave; el grupo, no.
                    && !(antes[i].aliado && self.llave_echada(id))
                    && self
                        .elementos
                        .iter()
                        .any(|e| e.id == id && self.contacto(antes[i].posicion, e.posicion)) =>
            {
                Some(id)
            }
            _ => None,
        };
        if let Some(id) = abrir
            && let Some(elemento) = self.elementos.iter_mut().find(|e| e.id == id)
            && let ClaseElemento::PuertaManual { estado, .. } = &mut elemento.clase
            && *estado == EstadoPuerta::Cerrada
        {
            *estado = EstadoPuerta::Abierta;
            self.contexto.revision_geometria += 1;
            self.sucesos.push(Suceso::PuertaCambiada {
                elemento: id,
                por: antes[i].id,
                estado: EstadoPuerta::Abierta,
            });
        }
    }
}
