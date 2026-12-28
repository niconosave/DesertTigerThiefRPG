//! Lo que el grupo descubre y recuerda, y quién observa a quién.
use super::*;

/// Adónde lleva un espacio, como lo sabe el grupo (contrato 20, §11.3).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum AdondeLleva {
    Recinto,
    CallePrincipal,
    Publico,
    Privado,
}

impl Encuentro {
    /// Si alguien del grupo conoce las entradas especiales del lugar: el
    /// ladrón en uno civilizado; el hostigador o el bandido en el campo
    /// (contrato 21, §3.4).
    pub(super) fn calcular_conoce_especiales(&self) -> bool {
        let conocen = self.clases.conocen_especiales(self.civilizado);
        self.fichas.iter().any(|f| {
            f.aliado && !f.cautivo && f.clase_personaje.is_some_and(|c| conocen.contains(&c))
        })
    }
    pub fn conoce_especiales(&self) -> bool {
        self.conoce_especiales
    }
    /// Los caminos para entrar que el grupo conoce: los que empiezan en un
    /// espacio descubierto; los de ladrón, solo con un ladrón en el grupo.
    pub fn caminos_conocidos(&self) -> impl Iterator<Item = &CaminoDeInfiltracion> {
        self.contexto.caminos.iter().filter(|c| {
            c.para == ParaQue::Entrar
                && self.espacios_descubiertos.contains(&c.desde)
                && match c.ojos {
                    Ojos::Aventurero => true,
                    // Lo de oídas no muestra sus entradas especiales, salvo
                    // las que adelantó el espía (contrato 21, §4).
                    Ojos::Especial => {
                        self.conoce_especiales
                            && (!self.espacios_de_oidas.contains(&c.desde)
                                || self.caminos_adelantados.contains(&c.id))
                    }
                }
        })
    }
    /// La puerta del camino que el grupo recuerda con la llave echada, si
    /// hay una (contrato 20, §11.3).
    pub fn con_llave(&self, camino: &CaminoDeInfiltracion) -> Option<IdElementoLocal> {
        self.memoria_elementos
            .values()
            .find(|e| {
                matches!(
                    e.clase,
                    ClaseElemento::PuertaManual {
                        estado: EstadoPuerta::Cerrada,
                        cerradura: Some(Cerradura { echada: true, .. }),
                        ..
                    }
                ) && camino.casillas.iter().any(|q| {
                    q.x == e.posicion.x && q.y == e.posicion.y && q.z.abs_diff(e.posicion.z) < 2
                })
            })
            .map(|e| e.id)
    }
    /// El camino de infiltración que usa el plan de la ficha, si hay uno
    /// elegido (contrato 20, §11.10).
    pub(super) fn camino_en_uso(&self, ficha: IdFicha) -> Option<&CaminoDeInfiltracion> {
        let f = self.ficha(ficha)?;
        let plan = self.plan_vigente(f)?;
        if !plan.tipo.usa_caminos() {
            return None;
        }
        self.camino(plan.ingreso.elegido?)
    }
    /// Dónde está un elemento, como lo recuerda el grupo.
    pub(super) fn posicion_recordada(&self, id: IdElementoLocal) -> Option<Posicion> {
        self.memoria_elementos
            .values()
            .find(|e| e.id == id)
            .map(|e| e.posicion)
    }
    /// Adónde lleva un espacio, aunque todavía no se haya descubierto: es
    /// información de contexto.
    pub fn adonde_lleva(&self, espacio: IdEspacio) -> AdondeLleva {
        if self.contexto.recinto.contains(&espacio) {
            AdondeLleva::Recinto
        } else if self.contexto.calles_principales.contains(&espacio) {
            AdondeLleva::CallePrincipal
        } else if self.publicos.contains(&espacio) {
            AdondeLleva::Publico
        } else {
            AdondeLleva::Privado
        }
    }
    /// El grupo descubre las salas que tiene a la vista: mira alrededor
    /// hasta donde ve un guardia y a través de las aberturas, sin que los
    /// muros ni las puertas cerradas lo dejen ver más allá.
    pub(super) fn asomarse(&mut self) {
        let mut nuevos = BTreeSet::new();
        for f in self.fichas.iter().filter(|f| f.aliado && f.puede_actuar()) {
            let p = f.posicion;
            let alcance = vigilancia::ALCANCE_VISTA;
            for y in p.y.saturating_sub(alcance)..=(p.y + alcance).min(self.alto - 1) {
                for x in p.x.saturating_sub(alcance)..=(p.x + alcance).min(self.ancho - 1) {
                    let q = Posicion { x, y, z: p.z };
                    let Some(espacio) = self.espacio_en(q) else {
                        continue;
                    };
                    if (!self.espacios_descubiertos.contains(&espacio)
                        || self.espacios_de_oidas.contains(&espacio))
                        && !nuevos.contains(&espacio)
                        && self.suelo(q)
                        && self.a_la_vista(p, q)
                    {
                        nuevos.insert(espacio);
                    }
                }
            }
        }
        // Lo que se descubre de lejos, se ve: su terreno queda en la memoria
        // como está ahora, aunque no se lo siga observando.
        self.recordar_espacios(&nuevos);
        for e in nuevos {
            // Lo que el espía contó de lejos, ahora el grupo lo ve.
            let de_oidas = self.espacios_de_oidas.remove(&e);
            if self.espacios_descubiertos.insert(e) {
                self.contexto.revision_conocimiento += 1;
                self.descubierta = true;
            } else if de_oidas {
                self.contexto.revision_conocimiento += 1;
            }
        }
    }
    pub fn elementos_recordados(&self) -> impl Iterator<Item = &ElementoLocal> {
        self.memoria_elementos.values()
    }
    pub fn punto_observable(&self, p: Posicion) -> bool {
        self.espacio_en(p)
            .is_some_and(|id| self.espacio_observable(id))
    }

    pub(super) fn participante_observable_por(&self, observador: &Ficha, blanco: &Ficha) -> bool {
        if blanco.salio {
            return false;
        }
        if observador.aliado == blanco.aliado {
            return true;
        }
        if observador.aliado {
            return self.ficha_observable(blanco);
        }
        // Un guardia que no vio al grupo ni oyó el grito de un compañero no
        // sabe de él.
        if !self.enterado(observador.id) {
            return false;
        }
        // Lo que está pegado se ve, aunque sea otro espacio.
        if self.contacto(observador.posicion, blanco.posicion) {
            return true;
        }
        let Some(destino) = self.espacio_en(blanco.posicion) else {
            return false;
        };
        self.fichas
            .iter()
            .filter(|a| !a.aliado && !a.salio && !a.muerto())
            .filter_map(|a| self.espacio_en(a.posicion))
            .any(|origen| {
                origen == destino
                    || self.conexiones_desde(origen).any(|c| {
                        !c.salida
                            && self.conexion_abierta(c)
                            && (c.desde == destino || c.hasta == destino)
                    })
            })
    }
}
