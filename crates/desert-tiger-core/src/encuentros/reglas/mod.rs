//! Capa 2: las reglas del pulso, una pieza por acción (contrato 16, 4.5).
mod abrir;
mod desplazarse;
pub(super) use desplazarse::{DIFICULTAD_TREPAR, dificultad_salto};
mod forzar;
pub(crate) mod golpear;
mod liberar;
pub(super) mod mover;
mod recoger;
mod soltar;
mod tirar;

use super::*;

impl Encuentro {
    /// Fase 4: lo propuesto se ajusta a lo que se puede hacer. Sin ubicar al
    /// blanco se espera, y mover hacia una puerta cerrada es abrirla.
    pub(super) fn validar_intentos(&mut self, antes: &[Ficha], intentos: &mut [Intento]) {
        let _perfil = crate::perfil::medir("fase validar_intentos");
        // Las puertas con llave que alguien ya intenta en este pulso: una
        // sola mano por puerta (diseño de las puertas de calle, §3.4).
        let mut intentadas: BTreeSet<IdElementoLocal> = intentos
            .iter()
            .filter_map(|x| match x {
                Intento::Forzar(p) | Intento::Derribar(p) => Some(*p),
                _ => None,
            })
            .collect();
        for (i, (intento, f)) in intentos.iter_mut().zip(antes).enumerate() {
            // Nadie golpea a quien no ubicó: ese pulso lo pasa ubicándolo.
            // Quien ve rivales y no ubicó a ninguno también busca, aunque
            // pueda moverse.
            let sin_ubicar = matches!(*intento, Intento::Atacar(j, _) | Intento::Tirar(j, _)
                if !self.ubicado(f.id, antes[j].id));
            if sin_ubicar {
                *intento = Intento::Esperar;
            }
            // El tiro, con su regla y su propia arma (contrato 23, §6.1).
            if let Intento::Tirar(j, forma) = *intento
                && !self.tiro_valido(antes, i, j, forma)
            {
                *intento = Intento::Esperar;
            }
            if sin_ubicar || self.desorientado(f) {
                self.sucesos.push(Suceso::Orientarse { ficha: f.id });
            }
            // El paso se juzga en el mapa real: la IA eligió con lo que
            // recuerda (decisión 9 del PLAN-2026-101). Si no se puede, espera.
            if !self.paso_posible(f.posicion, *intento) {
                *intento = Intento::Esperar;
            }
            // Una ruta sigilosa puede pedir quedarse: es esperar.
            if *intento == Intento::Mover(f.posicion) {
                *intento = Intento::Esperar;
            }
            // En una carrera, quien quedó pegado a un rival se planta hasta
            // el choque: no pasa de largo ni esquiva con un paso atrás.
            if matches!(*intento, Intento::Mover(_)) && self.plantado(antes, i) {
                *intento = Intento::Esperar;
            }
            if let Intento::Mover(p) = *intento
                && let Some(puerta) = self.puerta_cerrada_en(p)
            {
                // Con la llave echada, el grupo no la abre: ir hacia ella es
                // forzarla, si es cerrajero, o derribarla; uno solo por
                // puerta, los demás esperan (diseño de las puertas de calle,
                // §3.4).
                *intento = if f.aliado && self.llave_echada(puerta) {
                    if !intentadas.insert(puerta) {
                        Intento::Esperar
                    } else if f.cerrajero && f.fallos_forzando < MAX_FALLOS {
                        Intento::Forzar(puerta)
                    } else if f.fallos_derribando < MAX_FALLOS {
                        Intento::Derribar(puerta)
                    } else {
                        Intento::Esperar
                    }
                } else {
                    Intento::Abrir(puerta)
                };
            }
        }
    }

    /// Si el paso de la intención se puede dar desde `desde` en el mapa
    /// real; las intenciones que no son pasos valen siempre.
    fn paso_posible(&self, desde: Posicion, intento: Intento) -> bool {
        use super::mundo::terreno;
        match intento {
            Intento::Mover(p) => p == desde || terreno::vecinos(self, desde).contains(&p),
            Intento::Trepar(p) => terreno::es_trepa(self, desde, p),
            Intento::Saltar(p) => terreno::transicion_salto(self, desde, p),
            Intento::Nadar(p) => terreno::es_nado(self, desde, p),
            Intento::Ventana(p) => terreno::transicion_ventana(self, desde, p),
            _ => true,
        }
    }

    /// Fase 6: abrir, tomar el botín, liberar, recoger y soltar, actor por
    /// actor en el orden de `prioridad`.
    pub(super) fn fase_interacciones(
        &mut self,
        antes: &[Ficha],
        intentos: &[Intento],
        azar: &mut dyn FuenteAzar,
    ) -> Result<(), ErrorEncuentro> {
        let _perfil = crate::perfil::medir("fase fase_interacciones");
        for i in self.prioridad.clone() {
            if !self.fichas[i].puede_actuar() {
                continue;
            }
            self.abrir(i, antes, intentos);
            self.forzar(i, antes, intentos, azar)?;
            self.derribar(i, antes, intentos, azar)?;
            self.tomar_objeto(i, antes, intentos);
            self.liberar(i, antes, intentos);
            self.recoger(i, antes, intentos);
            self.soltar(i, antes, intentos);
        }
        Ok(())
    }
}
