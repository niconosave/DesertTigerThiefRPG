//! Forzar o derribar una puerta con la llave echada (contrato 20, §11.7).
use super::super::*;

impl Encuentro {
    /// La puerta tiene la llave echada.
    pub(crate) fn llave_echada(&self, id: IdElementoLocal) -> bool {
        self.elementos.iter().any(|e| {
            e.id == id
                && matches!(
                    e.clase,
                    ClaseElemento::PuertaManual {
                        estado: EstadoPuerta::Cerrada,
                        cerradura: Some(Cerradura { echada: true, .. }),
                        ..
                    }
                )
        })
    }

    /// La puerta con llave a la que apunta la intención, si está pegada a
    /// quien la intenta.
    fn puerta_con_llave_al_alcance(&self, i: usize, antes: &[Ficha], id: IdElementoLocal) -> bool {
        self.llave_echada(id)
            && self
                .elementos
                .iter()
                .any(|e| e.id == id && self.contacto(antes[i].posicion, e.posicion))
    }

    /// Si el grupo todavía puede abrir una puerta con llave: alguien que no
    /// agotó sus intentos de forzar (siendo cerrajero) o de derribar. Sin
    /// nadie, para el grupo es una pared. Solo cambia con los fallos, que
    /// mueven la revisión de la geometría al agotarse.
    pub(crate) fn grupo_abre_con_llave(&self) -> bool {
        self.fichas.iter().any(|f| f.aliado && f.abre_con_llave())
    }

    /// Si para el grupo esa puerta con llave se puede abrir: alguien tiene
    /// intentos y el jugador no mandó dejarla.
    pub(crate) fn grupo_la_abre(&self, puerta: IdElementoLocal) -> bool {
        self.grupo_abre_con_llave() && !self.direccion.puertas_descartadas.contains(&puerta)
    }

    /// Lo que suma al derribar: ser fuerte y llevar una maza.
    pub(crate) fn bono_derribar(f: &Ficha) -> usize {
        usize::from(f.fuerte) * BONO_DERRIBAR
            + usize::from(f.equipo.armas().any(|a| a == Arma::Maza)) * BONO_DERRIBAR
    }

    /// Fuerza la cerradura, si es cerrajero: con la tirada de trepar contra
    /// el umbral del tipo. Si sale, la puerta se abre, y suena como
    /// cualquier puerta que se abre.
    pub(in super::super) fn forzar(
        &mut self,
        i: usize,
        antes: &[Ficha],
        intentos: &[Intento],
        azar: &mut dyn FuenteAzar,
    ) -> Result<(), ErrorEncuentro> {
        let Intento::Forzar(id) = intentos[i] else {
            return Ok(());
        };
        if !antes[i].cerrajero
            || self.fichas[i].fallos_forzando >= MAX_FALLOS
            || !self.puerta_con_llave_al_alcance(i, antes, id)
        {
            return Ok(());
        }
        let ficha = antes[i].id;
        let Some(ElementoLocal {
            clase:
                ClaseElemento::PuertaManual {
                    estado,
                    cerradura: Some(cerradura),
                    ..
                },
            ..
        }) = self.elementos.iter_mut().find(|e| e.id == id)
        else {
            return Ok(());
        };
        let dado = sortear(azar, 20)? + 1;
        if dado >= cerradura.tipo.umbral() {
            cerradura.echada = false;
            *estado = EstadoPuerta::Abierta;
            self.contexto.revision_geometria += 1;
            self.fichas[i].fallos_forzando = 0;
            self.sucesos.push(Suceso::CerraduraForzada {
                ficha,
                elemento: id,
            });
            self.sucesos.push(Suceso::PuertaCambiada {
                elemento: id,
                por: ficha,
                estado: EstadoPuerta::Abierta,
            });
        } else {
            self.fichas[i].fallos_forzando = self.fichas[i].fallos_forzando.saturating_add(1);
            if self.fichas[i].fallos_forzando >= MAX_FALLOS {
                self.contexto.revision_geometria += 1;
            }
            self.sucesos.push(Suceso::CerraduraResiste {
                ficha,
                elemento: id,
            });
        }
        Ok(())
    }

    /// Golpea la puerta para derribarla: cualquiera, con bono por fuerte y
    /// por maza. Salga o no, el golpe se oye (`vigilancia.rs`). La puerta
    /// derribada queda abierta para siempre.
    pub(in super::super) fn derribar(
        &mut self,
        i: usize,
        antes: &[Ficha],
        intentos: &[Intento],
        azar: &mut dyn FuenteAzar,
    ) -> Result<(), ErrorEncuentro> {
        let Intento::Derribar(id) = intentos[i] else {
            return Ok(());
        };
        if self.fichas[i].fallos_derribando >= MAX_FALLOS
            || !self.puerta_con_llave_al_alcance(i, antes, id)
        {
            return Ok(());
        }
        let ficha = antes[i].id;
        let dado = (sortear(azar, 20)? + 1 + Self::bono_derribar(&antes[i])).min(20);
        let reforzada = self.elementos.iter().any(|e| {
            e.id == id
                && matches!(
                    e.clase,
                    ClaseElemento::PuertaManual {
                        tipo: TipoPuerta::Reforzada,
                        ..
                    }
                )
        });
        let umbral = if reforzada {
            UMBRAL_DERRIBAR_REFORZADA
        } else {
            UMBRAL_DERRIBAR
        };
        let derribada = dado >= umbral;
        if derribada {
            if let Some(ElementoLocal {
                clase:
                    ClaseElemento::PuertaManual {
                        estado,
                        cerradura,
                        derribada,
                        ..
                    },
                ..
            }) = self.elementos.iter_mut().find(|e| e.id == id)
            {
                *estado = EstadoPuerta::Abierta;
                *cerradura = None;
                *derribada = true;
            }
            self.contexto.revision_geometria += 1;
            self.fichas[i].fallos_derribando = 0;
        } else {
            self.fichas[i].fallos_derribando = self.fichas[i].fallos_derribando.saturating_add(1);
            if self.fichas[i].fallos_derribando >= MAX_FALLOS {
                self.contexto.revision_geometria += 1;
            }
        }
        self.sucesos.push(Suceso::GolpeAPuerta {
            ficha,
            elemento: id,
            derribada,
        });
        Ok(())
    }
}
