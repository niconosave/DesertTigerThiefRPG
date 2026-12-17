//! La lectura del rival (PLAN-2026-089, punto 0): qué cree el grupo que está
//! haciendo cada rival, solo con lo que observa. No mira planes ni estados
//! internos del rival; por eso puede equivocarse.
//!
//! - Memoria corta: las últimas posiciones en que el grupo vio a cada rival,
//!   y si el rival pudo verlos (lo tuvo cerca y de frente, estuvo en
//!   contacto u oyó una alarma).
//! - Interpretación por hipótesis de destino: cada paso visto se mide por el
//!   camino (no en línea recta) hacia el grupo. Un rodeo corto no cambia la
//!   lectura; ir en dirección contraria sí.
use super::*;

/// Cuántas posiciones vistas se recuerdan por rival.
const MEMORIA_VISTAS: usize = 8;
/// Pulsos sin verlo para que la lectura pase a desconocida.
const OLVIDO: u64 = 4;
/// Ventana, en pulsos, para juzgar hacia dónde va.
pub(in crate::encuentros) const VENTANA: u64 = 6;
/// Eficiencia mínima (avance por el camino / pulsos) para afirmar que viene
/// o que huye.
const EFICIENCIA: f32 = 0.34;
/// Pulsos quieto para dejar de dudar y leer que se atrinchera.
const ATRINCHERADO: u64 = 6;
/// Pulsos quieto para leer que no se mueve.
const QUIETO: u64 = 3;

/// La lectura de los rivales: parte de la mente del grupo (capa 4). Se
/// actualiza al cierre del pulso con lo que el grupo percibe; los planes la
/// consultan como un hecho, y cada uno decide qué hacer con ella.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(in crate::encuentros) struct LecturaRivales {
    /// Lo que el grupo recuerda de cada rival.
    pub(in crate::encuentros) observados: BTreeMap<IdFicha, Observado>,
    /// Lo que el grupo cree que hace cada rival, con su seguridad.
    lecturas: BTreeMap<IdFicha, (Lectura, u8)>,
    /// El grupo oyó una alarma en este combate.
    alarma_oida: bool,
    /// Último pulso en que el grupo vio caer a un rival.
    caida_rival_vista: Option<u64>,
    /// Último pulso en que el grupo oyó una alarma.
    pub(in crate::encuentros) alarma_pulso: Option<u64>,
    /// Pasos por camino del grupo al rival más cercano que tiene a la
    /// vista o vio hace poco (el que no lee como desconocido).
    pub(in crate::encuentros) cercania: Option<u32>,
}

/// Lo que el grupo recuerda de un rival.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Observado {
    /// (pulso, posición) de las últimas veces que se lo vio, de la más vieja
    /// a la más reciente.
    pub vistas: Vec<(u64, Posicion)>,
    /// El grupo supone que el rival sabe de él.
    pub sabe: bool,
}

/// Qué cree el grupo que hace un rival.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum Lectura {
    /// Sigue su rutina: no hay señales de que sepa del grupo.
    Ronda,
    /// Sabe y va hacia el grupo, aunque sea dando un rodeo.
    Viene,
    /// Sabe y se queda: en su puesto o donde está.
    SeAtrinchera,
    /// En contacto con alguien del grupo.
    Pelea,
    /// Sabe y se aleja del grupo.
    Huye,
    /// Sabe y está quieto hace poco: aguanta o está por venir. Ambigua.
    Quieto,
    /// Sabe y se aleja sin que el grupo haya abatido a nadie: un rodeo, va
    /// a avisar o huye. Ambigua.
    SeAleja,
    /// Sabe, se mueve, y ningún destino explica bien lo que hace.
    Dudosa,
    /// Hace rato que no se lo ve.
    Desconocido,
}

impl Lectura {
    /// Lo que puede estar pasando según esta lectura: una sola cosa si es
    /// clara, dos si es ambigua; nada si no se sabe.
    pub fn posibles(self) -> &'static [Lectura] {
        match self {
            Lectura::Quieto => &[Lectura::SeAtrinchera, Lectura::Viene],
            Lectura::SeAleja => &[Lectura::Viene, Lectura::Huye],
            Lectura::Dudosa | Lectura::Desconocido => &[],
            Lectura::Ronda => &[Lectura::Ronda],
            Lectura::Viene => &[Lectura::Viene],
            Lectura::SeAtrinchera => &[Lectura::SeAtrinchera],
            Lectura::Pelea => &[Lectura::Pelea],
            Lectura::Huye => &[Lectura::Huye],
        }
    }
    /// Lo que el grupo supone si tiene que elegir una.
    pub fn asumida(self) -> Lectura {
        match self {
            Lectura::Quieto => Lectura::SeAtrinchera,
            Lectura::SeAleja => Lectura::Viene,
            l => l,
        }
    }
}

impl Encuentro {
    /// Al cierre del pulso: anota lo que el grupo ve de cada rival y vuelve a
    /// leerlos.
    pub(in crate::encuentros) fn registrar_observaciones(&mut self) {
        let _perfil = crate::perfil::medir("registrar_observaciones");
        let miembros: Vec<&Ficha> = self
            .fichas
            .iter()
            .filter(|f| f.aliado && f.puede_actuar())
            .collect();
        if miembros.is_empty() {
            return;
        }
        let alarmas: Vec<Posicion> = self
            .sucesos
            .iter()
            .filter_map(|s| match s {
                Suceso::Alarma { guardia, .. } => self.ficha(*guardia).map(|g| g.posicion),
                _ => None,
            })
            .collect();
        let mut nuevas: Vec<(IdFicha, Option<Posicion>, bool)> = vec![];
        for r in self.fichas.iter().filter(|r| !r.aliado && !r.presente) {
            let visto = !r.salio && !r.muerto() && self.ficha_observable(r);
            let mirada = self.vigias.get(&r.id).map(|v| v.mirada);
            let pudo_ver = visto
                && r.puede_actuar()
                && miembros.iter().any(|m| {
                    self.contacto(r.posicion, m.posicion)
                        || match mirada {
                            Some(mirada) => self.ve(r.posicion, mirada, m.posicion),
                            None => distancia(r.posicion, m.posicion) <= vigilancia::ALCANCE_VISTA,
                        }
                });
            // Una alarma la oye quien estaba cerca de donde sonó, según lo
            // último que el grupo sabe de él.
            let ultima = self
                .direccion
                .lectura
                .observados
                .get(&r.id)
                .and_then(|o| o.vistas.last().map(|v| v.1));
            let oyo = ultima.or(visto.then_some(r.posicion)).is_some_and(|p| {
                alarmas
                    .iter()
                    .any(|a| distancia(*a, p) <= vigilancia::ALCANCE_GRITO as u16)
            });
            // Al verlo, se nota si está alarmado: la cara, los movimientos
            // bruscos. Eso no se adivina por los pasos.
            let alarmado = visto && r.puede_actuar() && self.enterado(r.id);
            nuevas.push((
                r.id,
                visto.then_some(r.posicion),
                pudo_ver || oyo || alarmado,
            ));
        }
        let pulso = self.pulso;
        // Un rival que el grupo vio de pie y ahora ve caído.
        let cayo = self.fichas.iter().any(|r| {
            !r.aliado
                && !r.presente
                && !r.salio
                && !r.puede_actuar()
                && self.ficha_observable(r)
                && self
                    .direccion
                    .lectura
                    .observados
                    .get(&r.id)
                    .and_then(|o| o.vistas.last())
                    .is_some_and(|v| {
                        v.0 + 1 >= pulso
                            && self
                                .direccion
                                .lectura
                                .lecturas
                                .get(&r.id)
                                .is_some_and(|l| l.0 != Lectura::Desconocido)
                    })
        });
        if cayo {
            self.direccion.lectura.caida_rival_vista = Some(pulso);
        }
        for (id, vista, sabe) in nuevas {
            let o = self.direccion.lectura.observados.entry(id).or_default();
            if let Some(p) = vista {
                o.vistas.push((pulso, p));
                if o.vistas.len() > MEMORIA_VISTAS {
                    o.vistas.remove(0);
                }
            }
            o.sabe |= sabe;
        }
        if !alarmas.is_empty() {
            self.direccion.lectura.alarma_pulso = Some(pulso);
        }
        // La alarma pasa de grito en grito: quien estaba al alcance del grito
        // de otro que sabía, también sabe (según lo último que se vio de
        // cada uno).
        if !alarmas.is_empty() || self.direccion.lectura.alarma_oida {
            self.direccion.lectura.alarma_oida = true;
            loop {
                let saben: Vec<Posicion> = self
                    .direccion
                    .lectura
                    .observados
                    .values()
                    .filter(|o| o.sabe)
                    .filter_map(|o| o.vistas.last().map(|v| v.1))
                    .chain(alarmas.iter().copied())
                    .collect();
                let mut cambio = false;
                for o in self
                    .direccion
                    .lectura
                    .observados
                    .values_mut()
                    .filter(|o| !o.sabe)
                {
                    if o.vistas.last().is_some_and(|v| {
                        saben
                            .iter()
                            .any(|s| distancia(*s, v.1) <= vigilancia::ALCANCE_GRITO as u16)
                    }) {
                        o.sabe = true;
                        cambio = true;
                    }
                }
                if !cambio {
                    break;
                }
            }
        }
        let (lecturas, cercania) = self.leer_rivales();
        self.direccion.lectura.lecturas = lecturas;
        self.direccion.lectura.cercania = cercania;
    }

    /// Lee a cada rival recordado, y mide qué tan cerca está el grupo del
    /// más cercano que conoce.
    fn leer_rivales(&self) -> (BTreeMap<IdFicha, (Lectura, u8)>, Option<u32>) {
        let _perfil = crate::perfil::medir("leer_rivales");
        let Some(escena) = self
            .fichas
            .iter()
            .find(|f| f.aliado && f.puede_actuar())
            .and_then(|f| self.perspectiva_de(f.id))
        else {
            return (BTreeMap::new(), None);
        };
        let origenes: Vec<Posicion> = self
            .fichas
            .iter()
            .filter(|f| f.aliado && f.puede_actuar())
            .map(|f| f.posicion)
            .collect();
        let al_grupo = distancias_por_camino(&escena, &origenes);
        let lecturas: BTreeMap<IdFicha, (Lectura, u8)> = self
            .direccion
            .lectura
            .observados
            .iter()
            .map(|(id, o)| (*id, self.leer(*id, o, &al_grupo)))
            .collect();
        let cercania = lecturas
            .iter()
            .filter(|(_, (l, _))| *l != Lectura::Desconocido)
            .filter_map(|(id, _)| self.direccion.lectura.observados[id].vistas.last())
            .filter_map(|(_, p)| al_grupo.get(p).copied())
            .min();
        (lecturas, cercania)
    }

    /// La lectura de un rival y su seguridad (0 a 100).
    fn leer(
        &self,
        id: IdFicha,
        o: &Observado,
        al_grupo: &BTreeMap<Posicion, u32>,
    ) -> (Lectura, u8) {
        let Some(&(ultimo, donde)) = o.vistas.last() else {
            return (Lectura::Desconocido, 0);
        };
        // Un caído no hace nada: no hay qué leer.
        if self
            .ficha(id)
            .is_some_and(|r| !r.puede_actuar() && !r.salio)
            && ultimo == self.pulso
        {
            return (Lectura::Desconocido, 0);
        }
        if self.pulso.saturating_sub(ultimo) > OLVIDO {
            return (Lectura::Desconocido, 0);
        }
        let en_contacto = self.ficha(id).is_some_and(|r| {
            ultimo == self.pulso
                && self
                    .fichas
                    .iter()
                    .any(|m| m.aliado && m.puede_actuar() && self.contacto(r.posicion, m.posicion))
        });
        if en_contacto {
            return (Lectura::Pelea, 100);
        }
        if !o.sabe {
            return (Lectura::Ronda, 100);
        }
        let recientes: Vec<(u64, Posicion)> = o
            .vistas
            .iter()
            .copied()
            .filter(|(t, _)| ultimo - t <= VENTANA)
            .collect();
        // Con la alarma dada, un rival que sabe y se pone en movimiento lo
        // más probable es que venga: no hace falta adivinarlo paso a paso.
        // Alejarse solo se lee como huida si el grupo acaba de abatir a uno
        // de los suyos (ahí es cuando el miedo los quiebra); si no, es un
        // rodeo o va a avisar a alguien.
        let caida_reciente = self.direccion.lectura.caida_rival_vista.is_some();
        let corto = recientes.iter().find(|(t, _)| ultimo - t <= 2).copied();
        let se_mueve = corto.is_some_and(|(t, p)| t < ultimo && distancia(p, donde) >= 2);
        let alejandose =
            |desde: Posicion, pulsos: u64| match (al_grupo.get(&desde), al_grupo.get(&donde)) {
                (Some(&d0), Some(&d1)) => {
                    (d1 as f32 - d0 as f32) / pulsos.max(1) as f32 >= EFICIENCIA
                }
                _ => false,
            };
        if se_mueve {
            let (t, p) = corto.expect("se mueve");
            return if !alejandose(p, ultimo - t) {
                (Lectura::Viene, 80)
            } else if caida_reciente {
                (Lectura::Huye, 80)
            } else {
                (Lectura::SeAleja, 0)
            };
        }
        // Quieto: en los últimos pulsos no se apartó más de una casilla.
        let quieto = recientes
            .iter()
            .filter(|(t, _)| ultimo - t <= QUIETO)
            .all(|(_, p)| distancia(*p, donde) <= 1);
        if quieto {
            // Mucho tiempo quieto es atrincherarse; poco, no se sabe.
            let quieto_desde = o
                .vistas
                .iter()
                .rev()
                .take_while(|(_, p)| distancia(*p, donde) <= 1)
                .last()
                .map_or(ultimo, |v| v.0);
            return if ultimo - quieto_desde >= ATRINCHERADO {
                (Lectura::SeAtrinchera, 100)
            } else {
                (Lectura::Quieto, 50)
            };
        }
        // Se mueve despacio: lo decide la ventana larga, por el camino.
        let (desde_t, desde) = recientes[0];
        if ultimo - desde_t < 2 {
            return (Lectura::Dudosa, 0);
        }
        if alejandose(desde, ultimo - desde_t) {
            return if caida_reciente {
                (Lectura::Huye, 50)
            } else {
                (Lectura::SeAleja, 0)
            };
        }
        (Lectura::Viene, 50)
    }

    /// Lo que el grupo cree de un rival.
    pub fn lectura_de(&self, rival: IdFicha) -> Option<(Lectura, u8)> {
        self.direccion.lectura.lecturas.get(&rival).copied()
    }

    /// La lectura que más se repite entre los rivales vistos hace poco.
    pub fn lectura_del_bando(&self) -> Option<Lectura> {
        let mut cuenta: BTreeMap<Lectura, usize> = BTreeMap::new();
        for (l, _) in self.direccion.lectura.lecturas.values() {
            if *l != Lectura::Desconocido {
                *cuenta.entry(*l).or_default() += 1;
            }
        }
        cuenta
            .into_iter()
            .max_by_key(|(l, n)| (*n, std::cmp::Reverse(*l)))
            .map(|(l, _)| l)
    }
}

/// Pulsos por el camino desde las casillas más cercanas de `origenes` a cada
/// casilla, sobre el terreno que conoce el grupo (una puerta cuesta 2).
pub(in crate::encuentros) fn distancias_por_camino(
    escena: &mundo::perspectiva::Perspectiva<'_>,
    origenes: &[Posicion],
) -> BTreeMap<Posicion, u32> {
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;
    let mut d: BTreeMap<Posicion, u32> = origenes.iter().map(|p| (*p, 0)).collect();
    let mut cola: BinaryHeap<Reverse<(u32, Posicion)>> =
        origenes.iter().map(|p| Reverse((0, *p))).collect();
    while let Some(Reverse((c, a))) = cola.pop() {
        if d.get(&a).is_some_and(|&v| v < c) {
            continue;
        }
        for &(b, n) in escena.pasos(a).iter() {
            let nuevo = c + u32::from(n);
            if d.get(&b).is_none_or(|&v| v > nuevo) {
                d.insert(b, nuevo);
                cola.push(Reverse((nuevo, b)));
            }
        }
    }
    d
}
