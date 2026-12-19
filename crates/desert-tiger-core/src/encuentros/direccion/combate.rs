//! Comportamientos de combate.
//!
//! Cada bando imagina sus comportamientos en orden de urgencia sobre el mapa
//! de peligro y elige el primero que encuentra su motivo. El comportamiento
//! elegido asigna papeles, tiene combustible y termina en un desenlace.
use super::peligro::MapaPeligro;
use super::postura::{Evaluador, Formacion};
use super::temple::desenlace_malo;
use super::*;
use std::cell::OnceCell;
use std::cmp::Reverse;

#[path = "maniobras/mod.rs"]
mod maniobras;

/// Por qué un bando eligió su comportamiento de combate.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MotivoComportamiento {
    PasoCercano {
        paso: IdPaso,
        propios: u8,
        rivales: u8,
    },
    Apertura {
        blanco: IdFicha,
    },
    Superioridad {
        propios: u8,
        rivales: u8,
    },
    CompaneroCaido {
        caido: IdFicha,
    },
    /// En inferioridad, lejos de todo paso: se cierran entre ellos.
    Cerrarse {
        propios: u8,
        rivales: u8,
    },
    /// El jugador mandó cargar porque nadie daba el primer paso.
    Orden,
    /// El rival huye o se retira.
    EnFuga,
    /// Ya pelean cuerpo a cuerpo: formar o cargar obligaría a soltarse.
    Trabados {
        propios: u8,
        rivales: u8,
    },
    JefeExpuesto {
        jefe: IdFicha,
    },
    Desesperacion {
        jefe: IdFicha,
    },
    /// La carga rival viene y conviene salirle al encuentro antes que
    /// recibirla quieta.
    Contracarga {
        propios: u8,
        rivales: u8,
    },
    /// El cautivo quedó libre y hay rivales a la vista.
    Liberado {
        rescatado: IdFicha,
    },
    /// Alguien del grupo tiene el botín y hay rivales a la vista.
    ConElBotin {
        portador: IdFicha,
    },
}

/// Etapas de una carga: se reúnen en línea, avanzan en bloque y acometen.
/// La persecución acomete desde el principio.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EtapaCarga {
    Reunion,
    Avance,
    Acometida,
}

/// Cómo terminó un comportamiento de combate.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DesenlaceComportamiento {
    LineaAguanta,
    LineaRota,
    Rodeados,
    Rompen,
    SeEstrellan,
    QuedaSolo(IdFicha),
    Salvado,
    LleganTarde,
    CaeOtro(IdFicha),
    JefeCae,
    JefeAguanta,
    Expuestos,
    Agotado,
}

/// Combustible de Juntos: una línea aguanta mientras el rival no la rompa.
const COMBUSTIBLE_JUNTOS: u8 = 12;
/// La pelea trabada dura lo que dure el contacto: no se agota.
const COMBUSTIBLE_PELEA: u8 = u8::MAX;
/// Al elegir dónde pelear, cada rival más encima de la casilla cuesta como
/// estos pasos de más; cada ventaja sobre el rival (herido, o ya trabado con
/// uno de los nuestros), como estos pasos de menos.
const PASOS_POR_RIVAL: u8 = 2;
const PASOS_POR_VENTAJA: u8 = 2;
/// Dos atacantes de `f` están en lados opuestos si hay más de un ángulo
/// recto entre ellos. Las dos diagonales del frente no son lados opuestos.
fn lados_opuestos(f: Posicion, a: Posicion, b: Posicion) -> bool {
    let d = |p: u16, q: u16| i32::from(p) - i32::from(q);
    d(a.x, f.x) * d(b.x, f.x) + d(a.y, f.y) * d(b.y, f.y) < 0
}
/// Pulsos sin que nadie tome la iniciativa para declarar inactividad.
const PULSOS_INACTIVIDAD: u8 = 4;
/// Pulsos máximos de aproximación de una carga o un asalto.
pub(in crate::encuentros) const ALCANCE_CARGA: u8 = 8;
/// Una carga acomete cuando alguien llega a una casilla de ataque en estos
/// pulsos: el último tramo se corre.
const ACOMETIDA: u8 = 2;
/// Combustible del choque, además de la aproximación (2 por pulso en contacto).
const CHOQUE_CARGA: u8 = 4;
const CHOQUE_ASALTO: u8 = 6;
/// Lo que vale el impulso en el primer choque, en centésimos: medio
/// combatiente. Quien lo recibe quieto cede aunque lo hieran.
const VENTAJA_IMPULSO: u32 = 50;
const RESCATE_AL_CAIDO: u8 = 6;
/// Un caído está en peligro si un rival puede alcanzarlo en este plazo; a
/// salvo, cuando el rival ya no puede.
const PELIGRO_CAIDO: u8 = 4;
/// La escolta dura lo que tarde en salir: el combustible no la termina.
const COMBUSTIBLE_ESCOLTA: u8 = u8::MAX;

/// Mapas de peligro calculados a demanda, uno por bando, durante un pulso.
pub(in crate::encuentros) struct Mapas<'a> {
    enc: &'a Encuentro,
    aliado: OnceCell<MapaPeligro<'a>>,
    rival: OnceCell<MapaPeligro<'a>>,
}
impl<'a> Mapas<'a> {
    pub(in crate::encuentros) fn nuevo(enc: &'a Encuentro) -> Self {
        Self {
            enc,
            aliado: OnceCell::new(),
            rival: OnceCell::new(),
        }
    }
    pub(in crate::encuentros) fn de(&self, aliado: bool) -> &MapaPeligro<'a> {
        let celda = if aliado { &self.aliado } else { &self.rival };
        celda.get_or_init(|| MapaPeligro::calcular(self.enc, aliado, &BTreeMap::new()))
    }
}

/// Lo que un comportamiento imagina antes de ejecutarse.
#[derive(Clone, Debug)]
pub(in crate::encuentros) struct Propuesta {
    pub(in crate::encuentros) tipo: TipoComportamiento,
    pub(in crate::encuentros) motivo: MotivoComportamiento,
    pub(in crate::encuentros) papeles: BTreeMap<IdFicha, Papel>,
    /// Duración del episodio: lo que el comportamiento necesita para hacer lo suyo.
    pub(in crate::encuentros) combustible: u8,
    /// Frente, si forma una línea.
    pub(in crate::encuentros) frente: Option<Frente>,
}

/// Datos para iniciar una instancia nueva de combate.
#[derive(Clone, Debug)]
pub(in crate::encuentros) struct InicioCombate {
    pub motivo: MotivoComportamiento,
    pub combustible: u8,
    pub respuesta: bool,
    pub respondida: Option<IdComportamiento>,
    pub frente: Option<Frente>,
}
/// Decisión de combate para un plan.
#[derive(Clone, Debug)]
/// Comportamiento que un plan usa en el pulso, con los papeles y, si empieza
/// un combate, cómo empieza.
pub(in crate::encuentros) struct Decision {
    pub tipo: TipoComportamiento,
    pub papeles: BTreeMap<IdFicha, Papel>,
    pub inicio: Option<InicioCombate>,
    /// Lo que la decisión deja escrito: se aplica en orden después de
    /// decidir (`aplicar_efectos`). Decidir no modifica el encuentro.
    pub efectos: Vec<Efecto>,
}

/// Un cambio que deja una decisión, aplicado por `coordinar_planes`.
#[derive(Clone, Debug)]
pub(in crate::encuentros) enum Efecto {
    Traza(Traza),
    /// La consigna del plan activo del grupo se cumplió.
    CumplirConsigna(Consigna),
    /// El comportamiento ya respondió al del rival.
    Respondida(IdComportamiento, Option<IdComportamiento>),
    /// El comportamiento vigente se abandona por otro.
    Interrumpir(IdComportamiento),
    /// El lugar al que el plan lleva al grupo (el mirador).
    Puesto(IdPlan, Option<Posicion>),
}

impl Encuentro {
    fn bando_del_plan(plan: &PlanLocal) -> bool {
        plan.tipo.del_grupo()
    }
    fn capaces_de(&self, aliado: bool) -> u8 {
        let n = self
            .fichas
            .iter()
            .filter(|f| f.aliado == aliado && f.pelea())
            .count();
        u8::try_from(n).unwrap_or(u8::MAX)
    }
    /// Rivales capaces que algún miembro capaz del bando observa.
    pub(in crate::encuentros) fn rivales_observados(&self, aliado: bool) -> Vec<&Ficha> {
        let miembros: Vec<_> = self
            .fichas
            .iter()
            .filter(|f| f.aliado == aliado && f.pelea())
            .collect();
        self.fichas
            .iter()
            .filter(|r| {
                r.aliado != aliado
                    && r.pelea()
                    && miembros
                        .iter()
                        .any(|m| self.participante_observable_por(m, r))
            })
            .collect()
    }
    /// Si el bando conoce a algún rival capaz: lo ve, o (el grupo) lo vio
    /// hace poco según su lectura.
    fn rivales_conocidos(&self, aliado: bool) -> bool {
        if !self.rivales_observados(aliado).is_empty() {
            return true;
        }
        aliado
            && self.fichas.iter().any(|r| {
                !r.aliado
                    && r.pelea()
                    && self
                        .lectura_de(r.id)
                        .is_some_and(|(l, _)| l != Lectura::Desconocido)
            })
    }
    /// Comportamiento de combate vigente del plan rival.
    fn combate_rival(&self, aliado: bool) -> Option<&ComportamientoActivo> {
        self.direccion
            .comportamientos
            .values()
            .filter(|b| {
                !b.terminado()
                    && b.tipo.es_combate()
                    && self
                        .direccion
                        .planes
                        .iter()
                        .any(|p| p.id == b.plan && Self::bando_del_plan(p) != aliado)
            })
            .max_by_key(|b| b.id)
    }
    pub(in crate::encuentros) fn indice_de(&self, id: IdFicha) -> Option<usize> {
        self.fichas.iter().position(|f| f.id == id)
    }
    fn rivales_en_contacto(&self, f: &Ficha) -> usize {
        self.fichas
            .iter()
            .filter(|r| r.aliado != f.aliado && r.pelea() && self.contacto(f.posicion, r.posicion))
            .count()
    }
    fn propios_en_contacto(&self, f: &Ficha) -> usize {
        self.fichas
            .iter()
            .filter(|o| {
                o.id != f.id
                    && o.aliado == f.aliado
                    && o.pelea()
                    && self.contacto(f.posicion, o.posicion)
            })
            .count()
    }
    pub(in crate::encuentros) fn impulso(&self, atacante: IdFicha) -> bool {
        self.direccion
            .direcciones
            .get(&atacante)
            .is_some_and(|d| matches!(d.papel, Papel::Carga { impulso: true, .. }))
    }
    fn borde(&self, p: Posicion) -> bool {
        p.x == 0 || p.y == 0 || p.x + 1 == self.ancho || p.y + 1 == self.alto
    }

    /// Repertorio de combate, para los planes que combaten (asaltar y
    /// defender). `None` deja la decisión al plan: todavía no hay combate.
    /// Si el bando tiene un combate que decidir: conoce rivales y está en
    /// alerta. El grupo pelea contra los rivales que conoce (los vio hace
    /// poco), no solo contra los que ve en este instante: si uno sale un
    /// momento de la vista, la carga no se deshace.
    pub(in crate::encuentros) fn hay_combate(&self, aliado: bool) -> bool {
        self.rivales_conocidos(aliado) && self.en_alerta(aliado)
    }
    /// Lo que el pulso consume antes de decidir el combate: la caída
    /// reciente (que se devuelve) y Resistir, que dura hasta que el rival se
    /// quiebra (la inactividad también lo termina, al responderla el
    /// jugador). `None` si no hay combate que decidir.
    pub(in crate::encuentros) fn preparar_combate(&mut self, plan: &PlanLocal) -> Option<bool> {
        let aliado = Self::bando_del_plan(plan);
        if !self.hay_combate(aliado) {
            return None;
        }
        let caida = self.direccion.caida_reciente.remove(&aliado);
        if aliado && self.temple(false).quebrado {
            self.cumplir_consigna(Consigna::Resistir);
        }
        Some(caida)
    }
    /// Repertorio de combate, una vez preparado (`preparar_combate`).
    pub(in crate::encuentros) fn decidir_combate(
        &self,
        plan: &PlanLocal,
        disponibles: &[IdFicha],
        caida: bool,
    ) -> Result<Decision, ErrorEncuentro> {
        let _perfil = crate::perfil::medir("decidir_combate");
        let aliado = Self::bando_del_plan(plan);
        let mut efectos = vec![];
        let vigente = self
            .instancia_vigente(plan.id)
            .filter(|b| b.tipo.es_combate())
            .cloned();
        let rival = self.combate_rival(aliado).map(|b| (b.id, b.inicio));
        let respuesta_pendiente = match (&vigente, rival) {
            (Some(v), Some((r, inicio))) => v.respondida != Some(r) && inicio >= v.inicio,
            _ => false,
        };
        // Las órdenes de atacar (cargar, ir por el jefe) se cumplen al
        // lanzarse; mientras tanto, el grupo vuelve a decidir cada pulso. Si
        // ya pelean cuerpo a cuerpo y la orden no puede cumplirse, se da por
        // cumplida después de decidir.
        let orden =
            aliado && (self.consigna(Consigna::Cargar) || self.consigna(Consigna::PorElJefe));
        // Trabados en la pelea, cada pulso se mira si apareció algo mejor:
        // un caído que levantar, el jefe a mano, un rival que se va.
        let peleando = vigente
            .as_ref()
            .is_some_and(|v| v.tipo == TipoComportamiento::Pelear);
        let momento = vigente.is_none() || respuesta_pendiente || caida || orden || peleando;
        if !momento {
            let v = vigente.ok_or("vigente ausente")?;
            return Ok(Decision {
                tipo: v.tipo,
                papeles: self.conservar_papeles(&v, disponibles),
                inicio: None,
                efectos,
            });
        }
        let mapa = MapaPeligro::calcular(self, aliado, &BTreeMap::new());
        let (evaluados, elegida) = self.elegir_maniobra(plan, disponibles, &mapa);
        let (urgencia_elegida, elegido) = match elegida {
            Some((u, p)) => (u, Some(p)),
            None => (u8::MAX, None),
        };
        let ordenado = elegido.as_ref().is_some_and(|p| {
            matches!(
                p.tipo,
                TipoComportamiento::Cargar | TipoComportamiento::PorElJefe
            )
        });
        if orden && !ordenado && self.grupo_en_contacto() {
            efectos.push(Efecto::CumplirConsigna(Consigna::Cargar));
            efectos.push(Efecto::CumplirConsigna(Consigna::PorElJefe));
        }
        let momento_texto = if orden {
            "orden de cargar"
        } else if vigente.is_none() {
            "sin combate vigente"
        } else if respuesta_pendiente {
            "responde a un comportamiento rival"
        } else if peleando {
            "sigue la pelea"
        } else {
            "caída reciente"
        };
        let traza = |elegido: TipoComportamiento, nuevo: bool| Traza::Decision {
            aliado,
            momento: momento_texto.into(),
            vigente: vigente.as_ref().map(|v| v.tipo),
            evaluados: evaluados.clone(),
            elegido,
            nuevo,
        };
        let respondida = rival.map(|(r, _)| r);
        if let Some(v) = &vigente {
            let cambia = match &elegido {
                Some(e) => {
                    e.tipo != v.tipo
                        && (v.fase == FaseComportamiento::Tension
                            || urgencia_elegida < maniobras::urgencia(v.tipo)
                            || !respuesta_pendiente)
                }
                None => !respuesta_pendiente,
            };
            if respuesta_pendiente {
                efectos.push(Efecto::Respondida(v.id, respondida));
            }
            if !cambia {
                efectos.push(Efecto::Traza(traza(v.tipo, false)));
                return Ok(Decision {
                    tipo: v.tipo,
                    papeles: self.conservar_papeles(v, disponibles),
                    inicio: None,
                    efectos,
                });
            }
            // El vigente se abandona por otro comportamiento.
            efectos.push(Efecto::Interrumpir(v.id));
        }
        let Some(propuesta) = elegido else {
            efectos.push(Efecto::Traza(traza(TipoComportamiento::Combatir, false)));
            return Ok(Decision {
                tipo: TipoComportamiento::Combatir,
                papeles: disponibles
                    .iter()
                    .map(|&id| (id, Papel::Combatiente))
                    .collect(),
                inicio: None,
                efectos,
            });
        };
        if orden && propuesta.tipo == TipoComportamiento::Cargar {
            efectos.push(Efecto::CumplirConsigna(Consigna::Cargar));
        }
        if orden && propuesta.tipo == TipoComportamiento::PorElJefe {
            efectos.push(Efecto::CumplirConsigna(Consigna::PorElJefe));
        }
        efectos.push(Efecto::Traza(traza(propuesta.tipo, true)));
        Ok(Decision {
            tipo: propuesta.tipo,
            papeles: propuesta.papeles,
            inicio: Some(InicioCombate {
                motivo: propuesta.motivo,
                combustible: propuesta.combustible,
                respuesta: respuesta_pendiente,
                respondida,
                frente: propuesta.frente,
            }),
            efectos,
        })
    }
    /// A quien el bando pone en el lugar más seguro de la línea: lo que el
    /// grupo vino a buscar, si ya es suyo; si no, su líder.
    pub(in crate::encuentros) fn resguardado(&self, aliado: bool) -> Option<IdFicha> {
        aliado
            .then(|| self.protegido().map(|(f, _)| f))
            .flatten()
            .or_else(|| self.lider(aliado))
    }
    /// Los de la línea que entran al contacto: todos menos lo que el grupo
    /// vino a buscar, que se queda en su lugar, detrás de los que acometen.
    fn acometen(&self, aliado: bool, linea: &[IdFicha]) -> Vec<IdFicha> {
        let protegido = aliado.then(|| self.protegido()).flatten().map(|(f, _)| f);
        let acometen: Vec<IdFicha> = linea
            .iter()
            .copied()
            .filter(|f| Some(*f) != protegido)
            .collect();
        if acometen.is_empty() {
            linea.to_vec()
        } else {
            acometen
        }
    }
    /// Lo que el grupo vino a buscar ya es suyo: el cautivo libre o quien
    /// lleva el botín. Es a quien hay que sacar.
    pub(in crate::encuentros) fn protegido(&self) -> Option<(IdFicha, MotivoComportamiento)> {
        let rescatado = self
            .objetivo
            .filter(|_| self.rescate)
            .and_then(|id| self.ficha(id))
            .filter(|r| !r.cautivo && !r.salio && !r.muerto())
            .map(|r| (r.id, MotivoComportamiento::Liberado { rescatado: r.id }));
        let portador = || {
            self.botin
                .as_ref()
                .and_then(|b| b.portador)
                .and_then(|id| self.ficha(id))
                .filter(|f| f.aliado && f.puede_actuar())
                .map(|f| (f.id, MotivoComportamiento::ConElBotin { portador: f.id }))
        };
        rescatado.or_else(portador)
    }
    fn conservar_papeles(
        &self,
        v: &ComportamientoActivo,
        disponibles: &[IdFicha],
    ) -> BTreeMap<IdFicha, Papel> {
        let _perfil = crate::perfil::medir("conservar_papeles");
        disponibles
            .iter()
            .map(|id| {
                (
                    *id,
                    v.papeles.get(id).copied().unwrap_or(Papel::Combatiente),
                )
            })
            .collect()
    }
    /// Completa una instancia de combate recién creada y anuncia su inicio.
    pub(in crate::encuentros) fn iniciar_combate(
        &mut self,
        id: IdComportamiento,
        plan: &PlanLocal,
        inicio: InicioCombate,
    ) {
        let aliado = Self::bando_del_plan(plan);
        let pulso = self.pulso;
        let Some(b) = self.direccion.comportamientos.get_mut(&id) else {
            return;
        };
        if b.motivo.is_some() {
            return;
        }
        b.motivo = Some(inicio.motivo);
        b.fase = FaseComportamiento::Tension;
        b.combustible = Some(inicio.combustible);
        b.respondida = inicio.respondida;
        b.inicio = pulso;
        b.frente = inicio.frente;
        let suceso = Suceso::ComportamientoIniciado {
            aliado,
            tipo: b.tipo,
            motivo: inicio.motivo,
            participantes: b.participantes.clone(),
            respuesta: inicio.respuesta,
        };
        self.sucesos.push(suceso);
    }

    // Imaginar: cada comportamiento busca su motivo sobre el mapa.

    /// Si la ficha está trabada: capaz y con un rival encima que ya pelea.
    /// Soltarse de él le costaría su reacción; de un guardia desprevenido,
    /// no.
    pub(in crate::encuentros) fn trabado(&self, id: IdFicha) -> bool {
        self.ficha(id).is_some_and(|f| {
            f.pelea()
                && self.fichas.iter().any(|r| {
                    r.aliado != f.aliado
                        && r.pelea()
                        && self.peleando(r)
                        && self.contacto(f.posicion, r.posicion)
                })
        })
    }
    /// Casilla de ataque que más rinde para quien está libre: la que alcanza
    /// antes, descontando cada ventaja sobre el rival de al lado (herido, o
    /// trabado con uno de los nuestros: sumarse lo deja en inferioridad y
    /// cubre al compañero) y sumando cada rival de más que la tiene encima.
    pub(in crate::encuentros) fn casilla_de_pelea(
        &self,
        evaluador: &Evaluador,
        id: IdFicha,
        tomadas: &BTreeSet<Posicion>,
    ) -> Option<Posicion> {
        let f = self.ficha(id)?;
        let llegadas = evaluador.llegadas_de(id);
        let ocupada = |q: Posicion| {
            self.fichas
                .iter()
                .any(|o| o.id != id && o.puede_actuar() && o.posicion == q)
        };
        evaluador
            .casillas_de_ataque()
            .into_iter()
            .filter(|(q, _)| !tomadas.contains(q) && !ocupada(*q))
            .filter_map(|(q, r)| {
                let t = *llegadas.get(&q)?;
                let r = self.ficha(r)?;
                let ventaja = u8::try_from(self.rivales_en_contacto(r))
                    .unwrap_or(u8::MAX)
                    .saturating_add(r.golpes);
                let encima = self
                    .fichas
                    .iter()
                    .filter(|o| o.aliado != f.aliado && o.pelea() && self.contacto(q, o.posicion))
                    .count();
                let exposicion = u8::try_from(encima.saturating_sub(1)).unwrap_or(u8::MAX);
                let costo = t
                    .saturating_add(exposicion.saturating_mul(PASOS_POR_RIVAL))
                    .saturating_sub(ventaja.saturating_mul(PASOS_POR_VENTAJA));
                Some((costo, t, q))
            })
            .min()
            .map(|(_, _, q)| q)
    }

    /// Etapa de una carga o persecución vigente, para la presentación.
    pub fn etapa_carga(&self, b: &ComportamientoActivo) -> Option<EtapaCarga> {
        if !matches!(
            b.tipo,
            TipoComportamiento::Cargar | TipoComportamiento::Perseguir
        ) {
            return None;
        }
        if b.papeles.values().any(|p| matches!(p, Papel::Carga { .. })) {
            return Some(EtapaCarga::Acometida);
        }
        let formados = b.papeles.iter().all(|(f, p)| match p {
            Papel::Linea(q) => self
                .ficha(*f)
                .is_none_or(|f| !f.puede_actuar() || distancia(f.posicion, *q) <= 1),
            _ => true,
        });
        Some(if formados {
            EtapaCarga::Avance
        } else {
            EtapaCarga::Reunion
        })
    }

    /// Camino que cada participante de una carga o persecución tiene en mente
    /// hasta su casilla de ataque, para mostrar la intención. Quien ya
    /// acomete muestra la ruta planificada del pulso; quien todavía forma la
    /// línea, el camino que tomaría si acometiera ahora.
    pub fn intencion_de_ataque(
        &self,
        b: &ComportamientoActivo,
    ) -> BTreeMap<IdFicha, Vec<Posicion>> {
        if !matches!(
            b.tipo,
            TipoComportamiento::Cargar | TipoComportamiento::Perseguir
        ) {
            return BTreeMap::new();
        }
        let actores: Vec<IdFicha> = b
            .papeles
            .keys()
            .copied()
            .filter(|f| self.ficha(*f).is_some_and(|f| f.puede_actuar()))
            .collect();
        let Some(aliado) = actores
            .first()
            .and_then(|f| self.ficha(*f))
            .map(|f| f.aliado)
        else {
            return BTreeMap::new();
        };
        let evaluador = Evaluador::nuevo(self, aliado);
        let acometen = self.acometen(aliado, &actores);
        let blanco = Self::blanco_de_carga(&evaluador, &acometen);
        let Ok((imaginados, _)) = Self::acometida(&evaluador, &acometen, &BTreeMap::new(), blanco)
        else {
            return BTreeMap::new();
        };
        let amenaza = evaluador.amenaza();
        actores
            .iter()
            .filter_map(|&f| {
                let planeada = self.ruta_planeada(f);
                if matches!(b.papeles.get(&f), Some(Papel::Carga { .. })) && !planeada.is_empty() {
                    return Some((f, planeada));
                }
                let Some(Papel::Carga { casilla, .. }) = imaginados.get(&f) else {
                    return None;
                };
                let m = evaluador.movimiento(f, &[*casilla], 0, &amenaza, &BTreeSet::new())?;
                (!m.ruta.is_empty()).then_some((f, m.ruta))
            })
            .collect()
    }

    /// Conduce una carga vigente, en pasos:
    /// 1. **Reunión.** Cada uno va a su lugar en la línea; nadie avanza
    ///    hasta que todos estén a un paso de su lugar.
    /// 2. **Avance.** Formados, la línea entera avanza una casilla. Si la
    ///    línea no entra adelante, se corta y sigue en columna.
    /// 3. **Acometida.** Cuando alguien llega a una casilla de ataque en
    ///    `ACOMETIDA` pulsos, cada uno elige la suya y entra con impulso.
    pub(in crate::encuentros) fn conducir_carga(&mut self, aliado: bool) {
        let Some(b) = self
            .combate_vigente(aliado)
            .filter(|b| b.tipo == TipoComportamiento::Cargar)
        else {
            return;
        };
        let (id, Some(frente)) = (b.id, b.frente) else {
            return;
        };
        let lineas: BTreeMap<IdFicha, Posicion> = b
            .papeles
            .iter()
            .filter(|(f, _)| self.ficha(**f).is_some_and(|f| f.puede_actuar()))
            .filter_map(|(f, p)| match p {
                Papel::Linea(q) => Some((*f, *q)),
                _ => None,
            })
            .collect();
        if lineas.is_empty() {
            return;
        }
        let mut actores: Vec<IdFicha> = lineas.keys().copied().collect();
        let evaluador = Evaluador::nuevo(self, aliado);
        let acometer = evaluador
            .llegada_al_contacto(&actores)
            .is_some_and(|t| t <= ACOMETIDA);
        let formados = lineas.iter().all(|(f, q)| {
            self.ficha(*f)
                .is_some_and(|f| distancia(f.posicion, *q) <= 1)
        });
        let lider = self.resguardado(aliado);
        let frente = evaluador.encarar(frente);
        // Formada, la línea avanza al frente siguiente. Si ahí no entra (un
        // paso angosto, una escalera), se corta y sigue en columna: cada uno
        // por su camino a su casilla de ataque.
        let adelante = formados
            .then(|| evaluador.adelantar(frente))
            .flatten()
            .map(|adelante| evaluador.formar(&actores, lider, adelante, None));
        // La línea de ahora o la de adelante; si ninguna se puede formar desde
        // donde están, también sigue en columna.
        let formacion = match adelante {
            Some(adelante) => adelante,
            None => evaluador.formar(&actores, lider, frente, None),
        };
        let en_columna = formacion.is_none();
        let (papeles, frente) = if acometer || en_columna {
            actores = self.acometen(aliado, &actores);
            let blanco = Self::blanco_de_carga(&evaluador, &actores);
            let Ok((papeles, _)) = Self::acometida(&evaluador, &actores, &BTreeMap::new(), blanco)
            else {
                return;
            };
            (papeles, frente)
        } else {
            let Some(formacion) = formacion else {
                return;
            };
            let papeles = formacion
                .casillas
                .iter()
                .map(|(f, q)| (*f, Papel::Linea(*q)))
                .collect();
            (papeles, formacion.frente)
        };
        if acometer {
            self.sucesos.push(Suceso::Acometida {
                aliado,
                participantes: actores,
            });
        }
        if let Some(b) = self.direccion.comportamientos.get_mut(&id) {
            b.frente = Some(frente);
            b.papeles.extend(papeles.iter().map(|(f, p)| (*f, *p)));
        }
        for (f, p) in papeles {
            if let Some(d) = self
                .direccion
                .direcciones
                .get_mut(&f)
                .filter(|d| d.id == id)
            {
                d.papel = p;
            }
        }
    }

    // Ejecución por papel.

    pub(in crate::encuentros) fn proponer_combate(
        &self,
        i: usize,
        papel: Papel,
        siguiente: &impl Fn(Posicion, bool) -> Option<Posicion>,
        mapas: &Mapas,
    ) -> Intento {
        let f = &self.fichas[i];
        let en_contacto = self.atacar_en_contacto(i);
        let ocupada = |p: Posicion| {
            self.fichas
                .iter()
                .any(|o| o.id != f.id && o.puede_actuar() && o.posicion == p)
        };
        // Siguiente casilla del movimiento planificado para el pulso.
        let paso = self
            .direccion
            .movimientos
            .get(&f.id)
            .and_then(postura::Movimiento::siguiente)
            .filter(|p| !ocupada(*p));
        let avanzar = || paso.map(Intento::Mover).unwrap_or(Intento::Esperar);
        match papel {
            Papel::Linea(_) | Papel::Cubridor(_) => en_contacto.unwrap_or_else(avanzar),
            Papel::Carga { blanco, .. } => {
                // Contra el blanco si está al lado; si no, contra quien esté.
                if let Some(j) = self
                    .indice_de(blanco)
                    .filter(|&j| self.fichas[j].pelea() && !self.cargando(f.id))
                    .filter(|&j| self.contacto(f.posicion, self.fichas[j].posicion))
                {
                    return Intento::Atacar(j);
                }
                if let Some(atacar) = en_contacto {
                    return atacar;
                }
                if !self.direccion.movimientos.contains_key(&f.id) {
                    return self.comportamiento_combatir(i, siguiente);
                }
                avanzar()
            }
            Papel::Portador(caido) => {
                let Some(j) = self.indice_de(caido) else {
                    return en_contacto.unwrap_or(Intento::Esperar);
                };
                let c = &self.fichas[j];
                if c.transportado_por == Some(f.id) {
                    // Lo lleva hacia el refugio planificado.
                    return avanzar();
                }
                if c.golpes != 2 || c.transportado_por.is_some() {
                    return en_contacto.unwrap_or(Intento::Esperar);
                }
                if self.contacto(f.posicion, c.posicion)
                    && self.sin_rivales_encima(f.posicion, f.aliado)
                {
                    return Intento::Recoger(j);
                }
                en_contacto.unwrap_or_else(avanzar)
            }
            Papel::Pelea => {
                if let Some(golpe) = self.golpe_de_pelea(i) {
                    return golpe;
                }
                if !self.direccion.movimientos.contains_key(&f.id) {
                    return self.comportamiento_combatir(i, siguiente);
                }
                avanzar()
            }
            Papel::Asalto { jefe, .. } => {
                let Some(j) = self.indice_de(jefe).filter(|&j| self.fichas[j].pelea()) else {
                    return self.comportamiento_combatir(i, siguiente);
                };
                if self.contacto(f.posicion, self.fichas[j].posicion) && en_contacto.is_some() {
                    return Intento::Atacar(j);
                }
                en_contacto.unwrap_or_else(avanzar)
            }
            Papel::Huida => {
                if self.borde(f.posicion) {
                    return Intento::Huir;
                }
                // Cuesta abajo por el campo de salida: entre los pasos que
                // acercan al borde, el que más se aleja del rival (o, si no
                // se lo ve, de por donde vino).
                let mapa = mapas.de(f.aliado);
                let paso = self.campo_salida(f.id).and_then(|campo| {
                    let aqui = campo.distancia(f.posicion);
                    let vista = self.perspectiva_de(f.id)?;
                    vista
                        .pasos(f.posicion)
                        .iter()
                        .map(|&(b, _)| b)
                        .filter(|&b| campo.distancia(b) < aqui && !ocupada(b))
                        .min_by_key(|&b| {
                            (
                                std::cmp::Reverse(mapa.llegada_rival(b).unwrap_or(u8::MAX)),
                                std::cmp::Reverse(self.lejos_de_las_entradas(f.aliado, b)),
                                campo.distancia(b),
                                b,
                            )
                        })
                });
                // Sin paso que baje (tapado), el borde libre más cercano.
                paso.or_else(|| {
                    self.ruta_hacia(i, |p| self.borde(p) && !ocupada(p))
                        .map(|(_, _, primero)| primero)
                })
                .map(Intento::Mover)
                .or(en_contacto)
                .unwrap_or(Intento::Esperar)
            }
            _ => self.comportamiento_combatir(i, siguiente),
        }
    }

    // Registro: fases, combustible y desenlaces al final del pulso.

    pub(in crate::encuentros) fn registrar_combate(&mut self, antes: &[Ficha]) {
        self.anotar_amenaza(antes);
        for (a, f) in antes.iter().zip(&self.fichas) {
            if a.golpes < 2 && f.golpes >= 2 && !f.cautivo {
                self.direccion.caida_reciente.insert(f.aliado);
            }
        }
        let ids: Vec<IdComportamiento> = self
            .direccion
            .comportamientos
            .values()
            .filter(|b| b.tipo.es_combate() && !b.terminado() && b.motivo.is_some())
            .map(|b| b.id)
            .collect();
        for id in ids {
            self.registrar_instancia_combate(id, antes);
        }
    }
    fn registrar_instancia_combate(&mut self, id: IdComportamiento, antes: &[Ficha]) {
        let Some(b) = self.direccion.comportamientos.get(&id).cloned() else {
            return;
        };
        let Some(plan) = self
            .direccion
            .planes
            .iter()
            .find(|p| p.id == b.plan)
            .cloned()
        else {
            return;
        };
        let aliado = Self::bando_del_plan(&plan);
        let capaces: Vec<&Ficha> = b
            .participantes
            .iter()
            .filter_map(|id| self.ficha(*id))
            .filter(|f| f.pelea())
            .collect();
        let contacto = capaces.iter().any(|f| self.rivales_en_contacto(f) > 0);
        let mut papeles = b.papeles.clone();
        // El impulso de una carga vale hasta su primer ataque resuelto.
        for s in &self.sucesos {
            if let Suceso::Golpe {
                atacante,
                reaccion: false,
                ..
            } = s
                && let Some(Papel::Carga { impulso, .. }) = papeles.get_mut(atacante)
            {
                *impulso = false;
            }
        }
        // La escolta devuelve el golpe que recibió sin devolver: es una
        // reacción de quien escolta, cualquiera sea su papel el pulso que
        // viene (al que le toca cargar a un caído, también).
        let mut por_devolver: Vec<(IdFicha, bool)> = vec![];
        if b.tipo == TipoComportamiento::Escoltar {
            for id in papeles.keys() {
                let golpeado = self
                    .sucesos
                    .iter()
                    .any(|s| matches!(s, Suceso::Golpe { blanco, .. } if blanco == id));
                let golpeo = self
                    .sucesos
                    .iter()
                    .any(|s| matches!(s, Suceso::Golpe { atacante, .. } if atacante == id));
                por_devolver.push((*id, golpeado && !golpeo));
            }
        }
        for (id, papel) in papeles.iter_mut() {
            if let Papel::Escolta { devolver } = papel {
                // También la reacción de quien lo retuvo al despegarse.
                let golpeado = self
                    .sucesos
                    .iter()
                    .any(|s| matches!(s, Suceso::Golpe { blanco, .. } if blanco == id));
                let golpeo = self
                    .sucesos
                    .iter()
                    .any(|s| matches!(s, Suceso::Golpe { atacante, .. } if atacante == id));
                *devolver = golpeado && !golpeo;
            }
        }
        // Fase.
        let choque = match b.tipo {
            TipoComportamiento::Juntos => {
                contacto
                    || b.papeles.values().all(|p| match p {
                        Papel::Linea(q) => capaces.iter().any(|f| f.posicion == *q),
                        _ => true,
                    })
            }
            TipoComportamiento::Cargar
            | TipoComportamiento::Perseguir
            | TipoComportamiento::Pelear
            | TipoComportamiento::Escoltar => contacto,
            TipoComportamiento::AlCaido => b.papeles.iter().any(|(f, p)| match p {
                Papel::Portador(c) => self.ficha(*c).is_some_and(|c| {
                    c.transportado_por == Some(*f)
                        || self
                            .ficha(*f)
                            .is_some_and(|f| self.contacto(f.posicion, c.posicion))
                }),
                _ => false,
            }),
            TipoComportamiento::PorElJefe => self.lider(!aliado).is_some_and(|jefe| {
                self.ficha(jefe).is_some_and(|j| {
                    capaces
                        .iter()
                        .any(|f| self.contacto(f.posicion, j.posicion))
                })
            }),
            _ => false,
        };
        let mut sucesos = vec![];
        let fase = if b.fase == FaseComportamiento::Tension && choque {
            sucesos.push(Suceso::FaseComportamiento {
                aliado,
                tipo: b.tipo,
                fase: FaseComportamiento::Choque,
            });
            FaseComportamiento::Choque
        } else {
            b.fase
        };
        // Combustible. El choque dura lo suyo aunque la aproximación se haya
        // alargado: al chocar, al menos lo del choque.
        let consumo = if contacto { 2 } else { 1 };
        let piso = if fase == FaseComportamiento::Choque && b.fase != FaseComportamiento::Choque {
            match b.tipo {
                TipoComportamiento::Cargar | TipoComportamiento::Perseguir => CHOQUE_CARGA,
                TipoComportamiento::PorElJefe => CHOQUE_ASALTO,
                _ => 0,
            }
        } else {
            0
        };
        let combustible = b.combustible.unwrap_or(0).saturating_sub(consumo).max(piso);
        // Un desenlace de situación necesita al menos un pulso ejecutado: lo
        // que ya ocurría al iniciar es el motivo, no su resultado.
        let gracia = b.inicio == self.pulso;
        let desenlace = self
            .desenlace_combate(&b, &papeles, aliado, antes)
            .filter(|d| {
                !gracia
                    || !matches!(
                        d,
                        DesenlaceComportamiento::Expuestos
                            | DesenlaceComportamiento::LineaRota
                            | DesenlaceComportamiento::Rodeados
                            | DesenlaceComportamiento::LleganTarde
                    )
            })
            .or_else(|| {
                (combustible == 0).then_some(match b.tipo {
                    TipoComportamiento::Juntos => DesenlaceComportamiento::LineaAguanta,
                    TipoComportamiento::PorElJefe => DesenlaceComportamiento::JefeAguanta,
                    _ => DesenlaceComportamiento::Agotado,
                })
            });
        for (f, debe) in por_devolver {
            if debe {
                self.direccion.por_devolver.insert(f);
            } else {
                self.direccion.por_devolver.remove(&f);
            }
        }
        if let Some(b) = self.direccion.comportamientos.get_mut(&id) {
            b.papeles = papeles;
            b.fase = fase;
            b.combustible = Some(combustible);
            b.desenlace = desenlace;
        }
        self.sucesos.extend(sucesos);
        if let Some(d) = desenlace {
            self.sucesos.push(Suceso::DesenlaceComportamiento {
                aliado,
                tipo: b.tipo,
                desenlace: d,
            });
            let estado = if desenlace_malo(d)
                || matches!(
                    d,
                    DesenlaceComportamiento::Agotado | DesenlaceComportamiento::JefeAguanta
                ) {
                EstadoComportamiento::Interrumpido
            } else {
                EstadoComportamiento::Cumplido
            };
            self.cambiar_comportamiento(id, estado, None);
        }
    }
    fn desenlace_combate(
        &self,
        b: &ComportamientoActivo,
        papeles: &BTreeMap<IdFicha, Papel>,
        aliado: bool,
        antes: &[Ficha],
    ) -> Option<DesenlaceComportamiento> {
        let capaces: Vec<&Ficha> = b
            .participantes
            .iter()
            .filter_map(|id| self.ficha(*id))
            .filter(|f| f.pelea())
            .collect();
        let rivales: Vec<&Ficha> = self
            .fichas
            .iter()
            .filter(|r| r.aliado != aliado && r.pelea())
            .collect();
        let cayo = |id: IdFicha| {
            self.indice_de(id)
                .is_some_and(|i| antes[i].golpes < 2 && self.fichas[i].golpes >= 2)
        };
        match b.tipo {
            TipoComportamiento::Juntos => {
                // La línea se rompe si un rival ocupa uno de sus lugares, si
                // cae uno de los que la forman o si ya no se puede formar
                // desde donde están (quedó sin frente).
                let rota = b.frente.is_none()
                    || papeles.iter().any(|(id, p)| match p {
                        Papel::Linea(q) => cayo(*id) || rivales.iter().any(|r| r.posicion == *q),
                        _ => false,
                    });
                if rota {
                    return Some(DesenlaceComportamiento::LineaRota);
                }
                // Rodeados: alguien de la línea recibe por dos lados opuestos.
                let rodeados = capaces.iter().any(|f| {
                    let encima: Vec<Posicion> = rivales
                        .iter()
                        .filter(|r| self.contacto(f.posicion, r.posicion))
                        .map(|r| r.posicion)
                        .collect();
                    encima
                        .iter()
                        .any(|a| encima.iter().any(|b| lados_opuestos(f.posicion, *a, *b)))
                });
                rodeados.then_some(DesenlaceComportamiento::Rodeados)
            }
            TipoComportamiento::Cargar | TipoComportamiento::Perseguir => {
                let blancos: BTreeSet<IdFicha> = papeles
                    .values()
                    .filter_map(|p| match p {
                        Papel::Carga { blanco, .. } => Some(*blanco),
                        _ => None,
                    })
                    .collect();
                if let Some(f) = capaces
                    .iter()
                    .find(|f| self.rivales_en_contacto(f) >= 2 && self.propios_en_contacto(f) == 0)
                {
                    return Some(DesenlaceComportamiento::QuedaSolo(f.id));
                }
                // La carga se resuelve cuando todos usaron su impulso.
                let todos_usaron = papeles
                    .iter()
                    .filter(|(f, _)| capaces.iter().any(|c| c.id == **f))
                    .all(|(_, p)| matches!(p, Papel::Carga { impulso: false, .. }));
                if !todos_usaron || capaces.is_empty() {
                    return None;
                }
                let cedio = b.resultados.iter().chain(&self.sucesos).any(|s| {
                    matches!(s, Suceso::Cede { ficha, por, .. }
                        if blancos.contains(ficha) && b.participantes.contains(por))
                });
                let cayo_en_carga = b.resultados.iter().chain(&self.sucesos).any(|s| {
                    matches!(s, Suceso::Herida { blanco, atacante }
                        if blancos.contains(blanco)
                            && b.participantes.contains(atacante)
                            && self.ficha(*blanco).is_some_and(|x| x.golpes >= 2))
                });
                let rodeado = blancos.iter().filter_map(|id| self.ficha(*id)).any(|r| {
                    r.pelea()
                        && capaces
                            .iter()
                            .filter(|f| self.contacto(f.posicion, r.posicion))
                            .count()
                            >= 2
                        && self.propios_en_contacto(r) == 0
                });
                if cedio || cayo_en_carga || blancos.iter().any(|id| cayo(*id)) || rodeado {
                    Some(DesenlaceComportamiento::Rompen)
                } else {
                    Some(DesenlaceComportamiento::SeEstrellan)
                }
            }
            TipoComportamiento::AlCaido => {
                let (portador, caido) = papeles.iter().find_map(|(f, p)| match p {
                    Papel::Portador(c) => Some((*f, *c)),
                    _ => None,
                })?;
                let c = self.ficha(caido)?;
                let p = self.ficha(portador)?;
                if !p.puede_actuar() {
                    return Some(DesenlaceComportamiento::CaeOtro(portador));
                }
                if c.transportado_por == Some(portador) {
                    let mapa = MapaPeligro::calcular(self, aliado, &BTreeMap::new());
                    return mapa
                        .llegada_rival(p.posicion)
                        .is_none_or(|t| t > PELIGRO_CAIDO)
                        .then_some(DesenlaceComportamiento::Salvado);
                }
                let tomado = c
                    .transportado_por
                    .is_some_and(|t| self.ficha(t).is_some_and(|t| t.aliado != aliado));
                let alcanzado = c.transportado_por.is_none()
                    && rivales
                        .iter()
                        .any(|r| self.contacto(r.posicion, c.posicion))
                    && !capaces
                        .iter()
                        .any(|f| self.contacto(f.posicion, c.posicion));
                (c.muerto() || tomado || alcanzado).then_some(DesenlaceComportamiento::LleganTarde)
            }
            TipoComportamiento::Escoltar => {
                let r = self.objetivo.and_then(|id| self.ficha(id))?;
                if r.salio {
                    Some(DesenlaceComportamiento::Salvado)
                } else if r.muerto() {
                    Some(DesenlaceComportamiento::LleganTarde)
                } else {
                    None
                }
            }
            TipoComportamiento::PorElJefe => {
                let jefe = self.lider(!aliado).and_then(|j| self.ficha(j))?;
                if jefe.golpes >= 2 {
                    return Some(DesenlaceComportamiento::JefeCae);
                }
                let expuestos = capaces
                    .iter()
                    .filter(|f| self.rivales_en_contacto(f) >= 2)
                    .count();
                (!capaces.is_empty() && expuestos * 2 >= capaces.len())
                    .then_some(DesenlaceComportamiento::Expuestos)
            }
            _ => None,
        }
    }

    // Consultas públicas para la presentación.

    /// Comportamiento de combate vigente del bando (`true`: el grupo).
    /// Si algún miembro capaz del grupo está en contacto con un rival capaz.
    pub(in crate::encuentros) fn grupo_en_contacto(&self) -> bool {
        self.fichas
            .iter()
            .any(|f| f.aliado && f.pelea() && self.rivales_en_contacto(f) > 0)
    }
    /// Inactividad: Asaltar lleva `PULSOS_INACTIVIDAD` pulsos sin avanzar
    /// (ver `medir_asaltar`): el grupo conoce a algún rival, no se le acercó
    /// y no lee a nadie viniendo. No importa si el rival está en alerta: lo
    /// que cuenta es lo que ve el grupo. Le toca decidir al jugador.
    pub(in crate::encuentros) fn inactividad(&self) -> bool {
        self.desenlace.is_none()
            && self.plan_activo(true).is_some_and(|p| {
                p.tipo == TipoPlan::Asaltar && p.avance.quietos >= u16::from(PULSOS_INACTIVIDAD)
            })
            && !self.grupo_en_contacto()
            && !self.temple(true).quebrado
            && !self.temple(false).quebrado
    }
    pub fn combate_vigente(&self, aliado: bool) -> Option<&ComportamientoActivo> {
        self.combate_rival(!aliado)
    }
    /// Si algún miembro capaz del grupo observa a un rival capaz.
    pub fn grupo_observa_rivales(&self) -> bool {
        !self.rivales_observados(true).is_empty()
    }
    /// Si la ficha huye: su bando se quebró y sigue en el tablero.
    pub fn huyendo(&self, ficha: IdFicha) -> bool {
        self.ficha(ficha)
            .is_some_and(|f| !f.salio && f.pelea() && self.temple(f.aliado).quebrado)
    }
    /// Si no queda ningún defensor capaz en el tablero y el objetivo huyó o se lo
    /// llevaron, el
    /// grupo se retira y el resultado marca la dispersión del rival.
    pub(in crate::encuentros) fn comprobar_dispersion(&mut self) {
        if self.rival_disperso || self.retirandose() {
            return;
        }
        let quedan = self.fichas.iter().any(|f| !f.aliado && f.pelea());
        let objetivo_vivo = self
            .indice_objetivo()
            .map(|i| &self.fichas[i])
            // El objetivo sigue libre: en pie o sacado del tablero por los suyos.
            .is_some_and(|o| !o.muerto() && !o.cautivo && (o.golpes < 2 || o.salio));
        // El plan del grupo decide retirarse ante el rival disperso.
        if !quedan && objetivo_vivo && self.temple(false).quebrado {
            self.rival_disperso = true;
        }
    }
}

#[cfg(test)]
pub(in crate::encuentros) mod pruebas {
    use super::*;
    use crate::{
        ActorInicial, Caracteristica, DatosInicialesMundo, Fecha, IdLugar, IdMapa, LugarInicial,
        Mes, UbicacionActor,
    };
    /// Generador congruencial reproducible para partidas de prueba.
    pub(crate) struct Semilla(pub u64);
    impl FuenteAzar for Semilla {
        fn elegir_indice(
            &mut self,
            n: NonZeroUsize,
        ) -> Result<usize, crate::azar::ErrorFuenteAzar> {
            self.0 = self
                .0
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            Ok(((self.0 >> 33) as usize) % n.get())
        }
    }
    pub(crate) fn actor(i: usize) -> IdActor {
        IdActor::desde_posicion(i).unwrap()
    }
    /// Mundo con `grupo` atacantes, el objetivo y `defensores`.
    pub(crate) fn mundo(grupo: usize, defensores: usize, rasgos: &[(usize, &str)]) -> Mundo {
        Mundo::nuevo(datos_mundo(grupo, defensores, rasgos)).unwrap()
    }
    pub(crate) fn datos_mundo(
        grupo: usize,
        defensores: usize,
        rasgos: &[(usize, &str)],
    ) -> DatosInicialesMundo {
        let lugar = IdLugar::desde_posicion(0).unwrap();
        DatosInicialesMundo {
            colectivos: vec![],
            mapa: IdMapa::desde_posicion(0).unwrap(),
            fecha: Fecha::nueva(2026, Mes::Enero, 1).unwrap(),
            lugares: vec![LugarInicial {
                id: lugar,
                caracteristicas: vec![],
            }],
            actores: (0..grupo + 1 + defensores)
                .map(|i| ActorInicial {
                    id: actor(i),
                    ubicacion: UbicacionActor::EnLugar(lugar),
                    // Los defensores cumplen su rutina: las pruebas exactas
                    // no dependen de sus distracciones.
                    caracteristicas: rasgos
                        .iter()
                        .filter(|(k, _)| *k == i)
                        .map(|(_, r)| *r)
                        .chain((i >= grupo).then_some("disciplinado"))
                        .map(|r| Caracteristica::nueva(r.into()).unwrap())
                        .collect(),
                })
                .collect(),
            actor_jugador: actor(0),
            companeros: (1..grupo.max(2)).map(actor).collect(),
            variables_globales: vec![],
            relaciones: vec![],
        }
    }
    /// Rescate táctico en el campamento con la alarma ya dada: el combate.
    pub(crate) fn rescate_campamento(grupo: usize, guardias: usize, semilla: u64) -> Encuentro {
        let mut e = rescate_infiltrado(grupo, guardias, semilla);
        e.alarma_general();
        // Con la alarma, el grupo asalta y los guardias defienden.
        e.revisar_planes(false).unwrap();
        e
    }
    /// Rescate táctico en el campamento, entrando en silencio: el cautivo es
    /// `actor(grupo)` y su captor, el primero de los `guardias`.
    pub(crate) fn rescate_infiltrado(grupo: usize, guardias: usize, semilla: u64) -> Encuentro {
        let m = mundo(grupo, guardias, &[(0, "fuerte"), (grupo + 1, "fuerte")]);
        let g: Vec<_> = (0..grupo).map(actor).collect();
        let d: Vec<_> = (grupo + 1..grupo + 1 + guardias).map(actor).collect();
        Encuentro::fijo_rescate(
            &m,
            &g,
            actor(grupo),
            Some(actor(grupo + 1)),
            &d,
            &mut Semilla(semilla),
            RecetaDePrueba::Prueba(MapaPrueba::CAMPAMENTO),
        )
        .unwrap()
    }
    /// Ataque al jefe del campamento, entrando en silencio: el objetivo es
    /// el primero de los `guardias`.
    pub(crate) fn ataque_emboscado(grupo: usize, guardias: usize, semilla: u64) -> Encuentro {
        let m = mundo(grupo, guardias, &[(0, "fuerte"), (grupo, "fuerte")]);
        let g: Vec<_> = (0..grupo).map(actor).collect();
        let d: Vec<_> = (grupo + 1..grupo + 1 + guardias).map(actor).collect();
        Encuentro::fijo_matar(
            &m,
            &g,
            actor(grupo),
            &d,
            &mut Semilla(semilla),
            RecetaDePrueba::Prueba(MapaPrueba::CAMPAMENTO),
        )
        .unwrap()
    }
    /// Campamento con la alarma ya dada: el combate, sin infiltración.
    pub(crate) fn campamento(grupo: usize, defensores: usize, semilla: u64) -> Encuentro {
        campamento_con_pasos(grupo, defensores, semilla, [3, 12])
    }
    /// El campamento con la primera fila de cada paso del barranco.
    pub(crate) fn campamento_con_pasos(
        grupo: usize,
        defensores: usize,
        semilla: u64,
        pasos: [u16; 2],
    ) -> Encuentro {
        let m = mundo(grupo, defensores, &[(0, "fuerte"), (grupo, "fuerte")]);
        let g: Vec<_> = (0..grupo).map(actor).collect();
        let d: Vec<_> = (grupo + 1..grupo + 1 + defensores).map(actor).collect();
        let mut e = Encuentro::fijo_matar(
            &m,
            &g,
            actor(grupo),
            &d,
            &mut Semilla(semilla),
            RecetaDePrueba::Prueba(MapaPrueba::Campamento { pasos }),
        )
        .unwrap();
        e.alarma_general();
        // Con la alarma, el grupo asalta y los guardias defienden.
        e.revisar_planes(false).unwrap();
        e
    }
    fn nombre(e: &Encuentro, id: IdFicha) -> String {
        let f = e.ficha(id).unwrap();
        let lado = if f.aliado { "G" } else { "B" };
        format!("{lado}{}", id.0)
    }
    /// Juega el encuentro y devuelve la crónica de sucesos relevantes.
    pub(crate) fn jugar(e: &mut Encuentro, semilla: u64, limite: usize) -> Vec<String> {
        let mut azar = Semilla(semilla ^ 0x9e37);
        let mut cronica = vec![];
        // El límite cuenta pulsos: responder una decisión no consume uno.
        let fin = e.pulso + limite as u64;
        while e.pulso < fin {
            if e.desenlace.is_some() {
                break;
            }
            if !e.direccion.decision_evacuacion.is_empty() {
                e.responder_evacuacion(true).unwrap();
                continue;
            }
            // Ante cualquier otra decisión, el jugador deja decidir al plan.
            if let Some(o) = &e.direccion.oportunidad {
                e.elegir(o.por_defecto()).unwrap();
                continue;
            }
            let previo = e.clone();
            if let Err(err) = e.avanzar(&mut azar) {
                let mut c = previo.clone();
                let _ = c.resolver(&mut Semilla(0));
                panic!(
                    "{err:?}\nfichas: {:#?}\nevacuados {:?} capturas {:?}",
                    previo.fichas, previo.evacuados, previo.capturas
                );
            }
            for s in &e.sucesos {
                let linea = match s {
                    Suceso::ComportamientoIniciado {
                        aliado,
                        tipo,
                        motivo,
                        respuesta,
                        ..
                    } => Some(format!(
                        "{} inicia {tipo:?} ({motivo:?}){}",
                        if *aliado { "Grupo" } else { "Banda" },
                        if *respuesta { " en respuesta" } else { "" }
                    )),
                    Suceso::FaseComportamiento { aliado, tipo, fase } => Some(format!(
                        "{} {tipo:?} → {fase:?}",
                        if *aliado { "Grupo" } else { "Banda" }
                    )),
                    Suceso::DesenlaceComportamiento {
                        aliado,
                        tipo,
                        desenlace,
                    } => Some(format!(
                        "{} {tipo:?} termina: {desenlace:?}",
                        if *aliado { "Grupo" } else { "Banda" }
                    )),
                    Suceso::Cede { ficha, por, .. } => Some(format!(
                        "{} cede ante {}",
                        nombre(e, *ficha),
                        nombre(e, *por)
                    )),
                    Suceso::Herida { atacante, blanco } => Some(format!(
                        "{} hiere a {}",
                        nombre(e, *atacante),
                        nombre(e, *blanco)
                    )),
                    Suceso::Duda { ficha } => Some(format!("{} duda", nombre(e, *ficha))),
                    Suceso::Quiebre { aliado } => Some(format!(
                        "QUIEBRE {}",
                        if *aliado { "Grupo" } else { "Banda" }
                    )),
                    Suceso::Huyo { ficha } => Some(format!("{} huye", nombre(e, *ficha))),
                    Suceso::Liberado { ficha, por } => Some(format!(
                        "{} libera a {}",
                        nombre(e, *por),
                        nombre(e, *ficha)
                    )),
                    Suceso::Recogido { ficha, por } => Some(format!(
                        "{} levanta a {}",
                        nombre(e, *por),
                        nombre(e, *ficha)
                    )),
                    Suceso::ObjetoRecogido { por } => {
                        Some(format!("{} toma el botín", nombre(e, *por)))
                    }
                    Suceso::PuertaCambiada { por, estado, .. } => {
                        Some(format!("{} deja la puerta {estado:?}", nombre(e, *por)))
                    }
                    Suceso::Oye { guardia, ruido } => Some(format!(
                        "{} oye algo en ({}, {})",
                        nombre(e, *guardia),
                        ruido.x,
                        ruido.y
                    )),
                    Suceso::Distraccion { guardia, clase } => {
                        Some(format!("{} se distrae ({clase:?})", nombre(e, *guardia)))
                    }
                    Suceso::Alarma { guardia, intruso } => Some(format!(
                        "ALARMA: {} descubre a {}",
                        nombre(e, *guardia),
                        nombre(e, *intruso)
                    )),
                    _ => None,
                };
                if let Some(l) = linea {
                    cronica.push(format!("{:>3}: {l}", e.pulso));
                }
            }
        }
        cronica.push(format!(
            "fin: {:?} en {} pulsos, disperso {}",
            e.desenlace, e.pulso, e.rival_disperso
        ));
        cronica
    }

    #[test]
    #[ignore = "diagnóstico: imprime crónicas de combate"]
    fn diagnostico_cronicas_del_campamento() {
        for (grupo, defensores, semilla) in
            (0..6).map(|s| (3, 3, s)).chain((0..6).map(|s| (4, 2, s)))
        {
            let mut e = campamento(grupo, defensores, semilla);
            println!("--- {grupo} contra {} semilla {semilla}", defensores + 1);
            for l in jugar(&mut e, semilla, 300) {
                println!("{l}");
            }
            if e.desenlace.is_none() {
                for f in &e.fichas {
                    println!(
                        "  {} pos {:?} golpes {} salio {} cautivo {} transp {:?} dir {:?}",
                        nombre(&e, f.id),
                        f.posicion,
                        f.golpes,
                        f.salio,
                        f.cautivo,
                        f.transportado_por,
                        e.direccion(f.id)
                    );
                }
                println!("  planes {:#?}", e.direccion.planes);
                println!("  objetivo {:?} retirando {}", e.objetivo, e.retirandose());
            }
        }
    }

    #[test]
    #[ignore = "diagnóstico: imprime crónicas de rescates"]
    fn diagnostico_cronicas_del_rescate() {
        for (grupo, guardias, semilla) in (0..5).map(|s| (3, 3, s)).chain((0..5).map(|s| (3, 1, s)))
        {
            let mut e = rescate_campamento(grupo, guardias, semilla);
            println!("--- {grupo} contra {guardias}, semilla {semilla}");
            for l in jugar(&mut e, semilla, 300) {
                println!("{l}");
            }
        }
    }

    #[test]
    #[ignore = "diagnóstico: balance del rescate 3 contra 4 con varias semillas"]
    fn diagnostico_balance_del_rescate() {
        let mut resumen = BTreeMap::new();
        let (mut contracargas, mut cae_lider, mut cae_jefe) = (0, 0, 0);
        let semillas = 30;
        for semilla in 0..semillas {
            let mut e = rescate_campamento(3, 4, semilla);
            // Como en la partida: dos fuertes y ágiles, uno fuerte; entre los
            // guardias, uno fuerte que no es el jefe.
            for (i, f) in e.fichas.iter_mut().enumerate() {
                (f.ataque, f.defensa) = match (f.aliado, i) {
                    (true, 0 | 1) => (2, 2),
                    (true, 2) => (2, 0),
                    (false, 6) => (2, 0),
                    _ => (0, 0),
                };
            }
            let cronica = jugar(&mut e, semilla, 400);
            contracargas += usize::from(cronica.iter().any(|l| l.contains("Contracarga")));
            cae_lider += usize::from(e.fichas[0].golpes >= 2);
            let jefe = e.lider(false).and_then(|j| e.ficha(j)).unwrap();
            cae_jefe += usize::from(jefe.golpes >= 2);
            *resumen.entry(format!("{:?}", e.desenlace)).or_insert(0) += 1;
        }
        println!("{semillas} rescates 3 contra 4: {resumen:?}");
        println!(
            "con contracarga {contracargas} · cae el líder {cae_lider} · cae el jefe rival {cae_jefe}"
        );
    }

    /// Rescate con el cautivo ya liberado, el grupo a su lado y los guardias
    /// a pocos pasos, todos en alerta.
    fn rescatado_entre_guardias(semilla: u64) -> Encuentro {
        let mut e = rescate_campamento(3, 2, semilla);
        let j = e.indice_objetivo().unwrap();
        // El cautivo, en medio del campamento: con lugar detrás para los
        // guardias.
        let c = Posicion { x: 25, y: 8, z: 1 };
        e.fichas[j].posicion = c;
        e.fichas[j].cautivo = false;
        let liberado = e.fichas[j].id;
        for plan in &mut e.direccion.planes {
            if plan.proposito == PropositoPlan::Rescatar && !plan.participantes.contains(&liberado)
            {
                plan.participantes.push(liberado);
            }
        }
        e.espacios_descubiertos.insert(IdEspacio(1));
        e.recordar_terreno();
        // Los vecinos dependen del terreno, no de las fichas: se calculan
        // antes de moverlas.
        let mapa = MapaPeligro::calcular(&e, true, &BTreeMap::new());
        let vecinos = mapa.vecinos(c);
        let lejos: Vec<Posicion> = mapa
            .vecinos(c)
            .into_iter()
            .flat_map(|q| mapa.vecinos(q))
            .flat_map(|q| mapa.vecinos(q))
            .filter(|q| distancia(*q, c) == 3 && distancia(*q, e.entrada) > distancia(c, e.entrada))
            .collect();
        drop(mapa);
        for (k, q) in vecinos.iter().take(3).enumerate() {
            e.fichas[k].posicion = *q;
        }
        let guardias: Vec<usize> = (0..e.fichas.len())
            .filter(|&i| !e.fichas[i].aliado)
            .collect();
        for (k, i) in guardias.into_iter().enumerate() {
            e.fichas[i].posicion = lejos[k * 2 % lejos.len()];
        }
        e.direccion.alerta.insert(true);
        e.direccion.alerta.insert(false);
        e
    }

    /// El rescatado libre con los guardias entre él y la salida.
    fn rescatado_rodeado(semilla: u64) -> Encuentro {
        let mut e = rescatado_entre_guardias(semilla);
        let c = e.ficha(e.objetivo.unwrap()).unwrap().posicion;
        let mapa = MapaPeligro::calcular(&e, true, &BTreeMap::new());
        let ocupadas: Vec<Posicion> = e.fichas.iter().map(|f| f.posicion).collect();
        let cerca: Vec<Posicion> = mapa
            .vecinos(c)
            .into_iter()
            .flat_map(|q| mapa.vecinos(q))
            .flat_map(|q| mapa.vecinos(q))
            .filter(|q| {
                distancia(*q, c) == 3
                    && distancia(*q, e.entrada) < distancia(c, e.entrada)
                    && !ocupadas.contains(q)
            })
            .collect();
        let guardias: Vec<usize> = (0..e.fichas.len())
            .filter(|&i| !e.fichas[i].aliado)
            .collect();
        for (k, i) in guardias.into_iter().enumerate() {
            e.fichas[i].posicion = cerca[k * 2 % cerca.len()];
        }
        e
    }
    #[test]
    fn rodeados_abrirse_paso_carga_con_el_rescatado_resguardado() {
        let mut e = rescatado_rodeado(0);
        let rescatado = e.objetivo.unwrap();
        coordinar(&mut e);
        assert_eq!(plan_del_grupo(&e), TipoPlan::Salir);
        assert_eq!(tipo_de(&e, true), Some(TipoComportamiento::Escoltar));
        salen_corriendo(&mut e);
        // Los guardias les ganan el camino a la salida: el plan lo ofrece.
        assert_eq!(ofrecida(&mut e), Some(Situacion::Rodeados));
        e.elegir(Opcion::AbrirsePaso).unwrap();
        assert_eq!(plan_del_grupo(&e), TipoPlan::Asaltar);
        assert!(e.consigna(Consigna::AbrirsePaso));
        // Pelean en vez de salir. Los guardias están cerca, así que acometen
        // todos menos el rescatado, que se queda en su lugar de la línea.
        coordinar(&mut e);
        let b = combate_de(&e, true).unwrap();
        assert_eq!(b.tipo, TipoComportamiento::Cargar, "{:?}", e.traza);
        assert_eq!(b.motivo, Some(MotivoComportamiento::Orden));
        for (f, p) in &b.papeles {
            if *f == rescatado {
                assert!(matches!(p, Papel::Linea(_)), "{:?}", b.papeles);
            } else {
                assert!(matches!(p, Papel::Carga { .. }), "{:?}", b.papeles);
            }
        }
        // La consigna sigue en pie después del choque: no vuelven a escoltar.
        e.pulso += 1;
        coordinar(&mut e);
        assert_eq!(plan_del_grupo(&e), TipoPlan::Asaltar);
        assert_ne!(tipo_de(&e, true), Some(TipoComportamiento::Escoltar));
        // Quebrado el rival, el camino está abierto: lo sacan.
        e.direccion.temple.entry(false).or_default().quebrado = true;
        e.pulso += 1;
        coordinar(&mut e);
        assert_eq!(plan_del_grupo(&e), TipoPlan::Salir);
        assert_eq!(tipo_de(&e, true), Some(TipoComportamiento::Escoltar));
        // Ya respondieron: no se vuelve a ofrecer.
        assert_ne!(ofrecida(&mut e), Some(Situacion::Rodeados));
    }
    #[test]
    fn rodeados_seguir_saliendo_no_se_vuelve_a_ofrecer() {
        let mut e = rescatado_rodeado(0);
        coordinar(&mut e);
        salen_corriendo(&mut e);
        assert_eq!(ofrecida(&mut e), Some(Situacion::Rodeados));
        e.elegir(Opcion::SeguirSaliendo).unwrap();
        assert!(e.direccion.oportunidad.is_none());
        coordinar(&mut e);
        assert_eq!(plan_del_grupo(&e), TipoPlan::Salir);
        assert_eq!(tipo_de(&e, true), Some(TipoComportamiento::Escoltar));
        assert_eq!(ofrecida(&mut e), None);
    }
    #[test]
    fn rodeados_no_se_ofrece_con_la_salida_libre() {
        let mut e = rescatado_entre_guardias(0);
        coordinar(&mut e);
        assert_eq!(plan_del_grupo(&e), TipoPlan::Salir);
        salen_corriendo(&mut e);
        assert_eq!(ofrecida(&mut e), None);
    }
    #[test]
    fn la_escolta_rodea_al_rescatado_devuelve_golpes_y_lo_saca() {
        let mut devoluciones = 0;
        // La 1: un escolta cae, lo cargan y antes devuelve los golpes.
        for semilla in [0, 1] {
            let mut e = rescatado_entre_guardias(semilla);
            let rescatado = e.objetivo.unwrap();
            let mut azar = Semilla(semilla);
            let mut escoltaron = false;
            for _ in 0..80 {
                if e.desenlace.is_some() {
                    break;
                }
                if !e.direccion.decision_evacuacion.is_empty() {
                    e.responder_evacuacion(true).unwrap();
                    continue;
                }
                // Liberado con la alarma dada: salen corriendo.
                if let Some(o) = &e.direccion.oportunidad {
                    e.elegir(o.por_defecto()).unwrap();
                    continue;
                }
                // Quien quedó por devolver un golpe y tiene al agresor encima
                // le pega este pulso.
                let deben: Vec<IdFicha> = combate_de(&e, true)
                    .filter(|b| b.tipo == TipoComportamiento::Escoltar)
                    .map(|b| {
                        b.papeles
                            .iter()
                            .filter(|(f, p)| {
                                matches!(p, Papel::Escolta { devolver: true })
                                    && e.ficha(**f).is_some_and(|f| {
                                        f.puede_actuar() && e.rivales_en_contacto(f) > 0
                                    })
                            })
                            .map(|(f, _)| *f)
                            .collect()
                    })
                    .unwrap_or_default();
                e.avanzar(&mut azar).unwrap();
                for f in deben {
                    assert!(
                        hay(
                            &e,
                            |s| matches!(s, Suceso::Golpe { atacante, .. } if *atacante == f)
                        ),
                        "semilla {semilla}: {f:?} no devolvió el golpe"
                    );
                    devoluciones += 1;
                }
                let Some(b) =
                    combate_de(&e, true).filter(|b| b.tipo == TipoComportamiento::Escoltar)
                else {
                    continue;
                };
                escoltaron = true;
                // Alguien de la escolta está siempre junto al protegido.
                let r = e.ficha(rescatado).unwrap();
                let protegido = r.transportado_por.and_then(|p| e.ficha(p)).unwrap_or(r);
                if !protegido.salio {
                    assert!(
                        b.papeles
                            .iter()
                            .any(|(f, p)| matches!(p, Papel::Escolta { .. })
                                && e.ficha(*f).is_some_and(|f| f.puede_actuar()
                                    && e.contacto(f.posicion, protegido.posicion))),
                        "semilla {semilla}, pulso {}: el protegido quedó solo",
                        e.pulso
                    );
                }
            }
            assert!(escoltaron, "semilla {semilla}: no hubo escolta");
            assert_eq!(e.desenlace, Some(Desenlace::Exito), "semilla {semilla}");
            assert!(e.rescatado_fuera());
        }
        assert!(devoluciones > 0, "nadie tuvo que devolver un golpe");
    }

    /// Azar que devuelve una secuencia fija de índices y luego `resto`.
    pub(crate) struct Secuencia(std::collections::VecDeque<usize>, usize);
    impl Secuencia {
        pub(crate) fn nueva(v: &[usize], resto: usize) -> Self {
            Self(v.iter().copied().collect(), resto)
        }
    }
    impl FuenteAzar for Secuencia {
        fn elegir_indice(
            &mut self,
            n: NonZeroUsize,
        ) -> Result<usize, crate::azar::ErrorFuenteAzar> {
            Ok(self.0.pop_front().unwrap_or(self.1).min(n.get() - 1))
        }
    }
    fn p(x: u16, y: u16) -> Posicion {
        Posicion { x, y, z: 1 }
    }
    /// Ubica las fichas indicadas y actualiza el terreno recordado.
    pub(in crate::encuentros) fn ubicar(e: &mut Encuentro, posiciones: &[(u16, u16, u16)]) {
        for &(id, x, y) in posiciones {
            let f = e.fichas.iter_mut().find(|f| f.id.0 == id).unwrap();
            f.posicion = p(x, y);
        }
        e.recordar_terreno();
    }
    /// El grupo, a pocos pasos del paso norte: ambos bandos entran en alerta.
    fn acercar_grupo(e: &mut Encuentro) {
        e.espacios_descubiertos.insert(IdEspacio(1));
        let norte = e.contexto.pasos[0].casillas[0].y;
        ubicar(e, &[(0, 13, norte), (1, 13, norte + 1), (2, 14, norte)]);
    }
    fn coordinar(e: &mut Encuentro) {
        e.direccion.transiciones_direccion = 0;
        e.sucesos.clear();
        e.coordinar_planes().unwrap();
    }
    /// Lo que el plan del grupo le ofrecería al jugador al terminar el pulso.
    /// Liberado el cautivo con la alarma dada, el plan pregunta primero si
    /// se hacen fuertes o salen corriendo: salen corriendo.
    fn salen_corriendo(e: &mut Encuentro) {
        assert_eq!(ofrecida(e), Some(Situacion::Liberado));
        e.elegir(Opcion::SeguirSaliendo).unwrap();
    }
    fn ofrecida(e: &mut Encuentro) -> Option<Situacion> {
        e.direccion.oportunidad = None;
        e.revisar_planes(true).unwrap();
        e.ofrecer_oportunidad();
        e.direccion
            .oportunidad
            .as_ref()
            .map(|o| o.situacion.clone())
    }
    fn plan_del_grupo(e: &Encuentro) -> TipoPlan {
        e.plan_activo(true).unwrap().tipo
    }
    fn combate_de(e: &Encuentro, aliado: bool) -> Option<&ComportamientoActivo> {
        let plan = e.plan_activo(aliado)?.id;
        e.instancia_vigente(plan)
    }
    fn tipo_de(e: &Encuentro, aliado: bool) -> Option<TipoComportamiento> {
        combate_de(e, aliado).map(|b| b.tipo)
    }
    fn indice(e: &Encuentro, id: u16) -> usize {
        e.fichas.iter().position(|f| f.id.0 == id).unwrap()
    }
    fn hay(e: &Encuentro, f: impl Fn(&Suceso) -> bool) -> bool {
        e.sucesos.iter().any(f)
    }

    // Elección.

    #[test]
    fn combate_eleccion_juntos_con_defensores_en_inferioridad_junto_a_un_paso() {
        // Tres atacantes en la orilla; el jefe y un defensor en el campamento.
        let mut e = campamento(3, 1, 0);
        e.fichas[3].posicion = p(27, 8);
        e.fichas[4].posicion = p(23, 4);
        acercar_grupo(&mut e);
        coordinar(&mut e);
        let b = combate_de(&e, false).unwrap();
        assert_eq!(b.tipo, TipoComportamiento::Juntos);
        assert!(matches!(
            b.motivo,
            Some(MotivoComportamiento::PasoCercano {
                propios: 2,
                rivales: 3,
                ..
            })
        ));
        assert!(b.papeles.values().any(|p| matches!(p, Papel::Linea(_))));
    }
    #[test]
    fn combate_eleccion_cargar_ante_una_apertura() {
        // Un defensor aislado en la orilla, lejos de su jefe.
        let mut e = campamento(3, 1, 0);
        ubicar(&mut e, &[(4, 7, 9)]);
        coordinar(&mut e);
        let b = combate_de(&e, true).unwrap();
        assert_eq!(b.tipo, TipoComportamiento::Cargar);
        assert_eq!(
            b.motivo,
            Some(MotivoComportamiento::Apertura { blanco: IdFicha(4) })
        );
        // Cada participante tiene un lugar propio: en la línea si todavía se
        // reúnen, o junto al rival si ya acometen.
        let casillas: Vec<Posicion> = b
            .papeles
            .values()
            .filter_map(|p| match p {
                Papel::Carga { casilla, .. } | Papel::Linea(casilla) => Some(*casilla),
                _ => None,
            })
            .collect();
        assert_eq!(casillas.len(), 3);
        assert_eq!(casillas.iter().collect::<BTreeSet<_>>().len(), 3);
    }

    #[test]
    fn cargar_impide_atacar_y_sin_papel_de_rescate_se_suelta() {
        let mut e = campamento(3, 1, 0);
        let (jefe, portador) = (indice(&e, 3), indice(&e, 4));
        e.fichas[jefe].golpes = 2;
        e.fichas[jefe].transportado_por = Some(IdFicha(4));
        ubicar(&mut e, &[(4, 10, 8), (3, 10, 8), (0, 11, 8)]);
        // Con un rival al lado, quien carga no tiene ataque posible.
        assert!(e.atacar_en_contacto(portador).is_none());
        e.direccion.alerta.extend([true, false]);
        coordinar(&mut e);
        assert!(!matches!(
            e.papel_de(portador),
            Some((_, Papel::Portador(_)))
        ));
        assert_eq!(e.intento_de(portador), Intento::Soltar);
    }

    // Carga pareja.

    #[test]
    fn la_carga_se_reune_y_llega_en_bloque() {
        // Un defensor ya cerca del grupo y el resto lejos: antes, el
        // adelantado llegaba primero y lo bajaban.
        let mut e = campamento(2, 3, 0);
        e.espacios_descubiertos.insert(IdEspacio(1));
        let norte = e.contexto.pasos[0].casillas[0].y;
        ubicar(
            &mut e,
            &[
                (0, 16, norte),
                (1, 16, norte + 1),
                (3, 22, norte),
                (2, 27, 8),
                (4, 27, 9),
                (5, 28, 8),
            ],
        );
        e.direccion.alerta.extend([true, false]);
        coordinar(&mut e);
        let b = combate_de(&e, false).unwrap();
        assert_eq!(b.tipo, TipoComportamiento::Cargar);
        // Primero se reúnen: todos con un lugar en la línea.
        assert!(
            b.papeles.values().all(|p| matches!(p, Papel::Linea(_))),
            "{:?}",
            b.papeles
        );
        // Pero ya se ve la intención: el camino de cada uno hasta el grupo.
        let intencion = e.intencion_de_ataque(b);
        assert_eq!(intencion.len(), b.papeles.len(), "{intencion:?}");
        // Cuando el primero de la banda toca al grupo, los demás llegan con él.
        let banda = [2, 3, 4, 5].map(IdFicha);
        let mut azar = Semilla(7);
        let mut acometida = false;
        for _ in 0..40 {
            e.avanzar(&mut azar).unwrap();
            acometida |= e
                .sucesos
                .iter()
                .any(|s| matches!(s, Suceso::Acometida { aliado: false, .. }));
            let cerca = |f: &Ficha| {
                e.fichas
                    .iter()
                    .filter(|o| o.aliado && o.puede_actuar())
                    .map(|o| distancia(o.posicion, f.posicion))
                    .min()
                    .unwrap_or(u16::MAX)
            };
            let distancias: Vec<u16> = banda
                .iter()
                .filter_map(|id| e.ficha(*id))
                .filter(|f| f.puede_actuar())
                .map(cerca)
                .collect();
            if distancias.contains(&1) {
                assert!(
                    distancias.iter().filter(|d| **d <= 2).count() >= 3,
                    "llegan de a uno: {distancias:?}"
                );
                assert!(acometida, "llegan sin anunciar la acometida");
                return;
            }
        }
        panic!("la carga nunca llega");
    }

    // Persecución.

    /// Papeles de acometida del comportamiento vigente del bando.
    fn acometen(e: &Encuentro, aliado: bool) -> bool {
        combate_de(e, aliado)
            .unwrap()
            .papeles
            .values()
            .all(|p| matches!(p, Papel::Carga { impulso: true, .. }))
    }

    #[test]
    fn el_grupo_persigue_a_la_banda_quebrada_sin_formarse() {
        let mut e = campamento(3, 3, 0);
        e.espacios_descubiertos.insert(IdEspacio(1));
        ubicar(&mut e, &[(0, 14, 1), (1, 14, 0), (2, 14, 2)]);
        ubicar(&mut e, &[(3, 22, 3), (4, 23, 4), (5, 22, 5), (6, 23, 6)]);
        e.direccion.alerta.extend([true, false]);
        e.direccion.temple.entry(false).or_default().quebrado = true;
        coordinar(&mut e);
        let b = combate_de(&e, true).unwrap();
        assert_eq!(b.tipo, TipoComportamiento::Perseguir);
        assert_eq!(b.motivo, Some(MotivoComportamiento::EnFuga));
        // Sin reunión: cada uno sale directo, con impulso, y nadie espera.
        assert!(acometen(&e, true), "{:?}", b.papeles);
        for id in [0, 1, 2] {
            assert!(!e.direccion.movimientos[&IdFicha(id)].espera);
        }
    }

    #[test]
    fn la_banda_persigue_al_grupo_que_se_retira() {
        let mut e = campamento(3, 3, 0);
        e.espacios_descubiertos.insert(IdEspacio(1));
        ubicar(&mut e, &[(0, 14, 1), (1, 14, 0), (2, 14, 2)]);
        ubicar(&mut e, &[(3, 20, 4), (4, 21, 4), (5, 21, 5), (6, 21, 3)]);
        e.direccion.alerta.extend([true, false]);
        e.reconsiderar(true);
        coordinar(&mut e);
        assert_eq!(tipo_de(&e, false), Some(TipoComportamiento::Perseguir));
        assert!(acometen(&e, false));
    }

    #[test]
    fn la_carga_ante_un_rival_firme_se_forma() {
        // El mismo cuadro sin retirada: la banda no persigue, carga, y
        // antes de acometer se reúne en línea.
        let mut e = campamento(3, 3, 0);
        e.espacios_descubiertos.insert(IdEspacio(1));
        ubicar(&mut e, &[(0, 12, 1), (1, 12, 0), (2, 12, 2)]);
        ubicar(&mut e, &[(3, 20, 4), (4, 21, 4), (5, 21, 5), (6, 21, 3)]);
        e.direccion.alerta.extend([true, false]);
        coordinar(&mut e);
        assert_eq!(tipo_de(&e, false), Some(TipoComportamiento::Cargar));
        assert!(
            combate_de(&e, false)
                .unwrap()
                .papeles
                .values()
                .all(|p| matches!(p, Papel::Linea(_)))
        );
    }

    #[test]
    fn ante_una_carga_en_campo_abierto_contracargan_en_linea_sin_retroceder() {
        // Pulso 26 de una prueba jugable: el grupo frente a la banda, que
        // inicia una carga. Con Rashak adelantado en (18,1), el Juntos lo
        // dejaba de pantalla o mandaba a todos 4 o 5 casillas atrás. Sin
        // paso angosto, recibir quietos la carga rinde menos que salirle al
        // encuentro: el grupo contracarga, formado en línea.
        let mut e = campamento(3, 3, 0);
        e.espacios_descubiertos.insert(IdEspacio(1));
        let grupo = [(0, 15, 1), (1, 16, 0), (2, 18, 1)];
        ubicar(&mut e, &grupo);
        ubicar(&mut e, &[(3, 19, 3), (4, 20, 4), (5, 18, 4), (6, 18, 3)]);
        e.direccion.alerta.extend([true, false]);
        coordinar(&mut e);
        e.pulso += 1;
        coordinar(&mut e);
        assert_eq!(tipo_de(&e, true), Some(TipoComportamiento::Cargar));
        assert!(matches!(
            combate_de(&e, true).unwrap().motivo,
            Some(MotivoComportamiento::Contracarga { .. })
        ));
        let destinos: Vec<Posicion> = grupo
            .iter()
            .map(|(id, _, _)| e.direccion.movimientos[&IdFicha(*id)].destino)
            .collect();
        for ((id, x, _), d) in grupo.iter().zip(&destinos) {
            assert!(x - d.x.min(*x) <= 2, "{id} retrocede de x={x} a {d:?}");
        }
        // La banda ya está encima: nadie queda suelto, los tres acometen con
        // impulso.
        let papeles = &combate_de(&e, true).unwrap().papeles;
        assert_eq!(papeles.len(), 3);
        assert!(
            papeles
                .values()
                .all(|p| matches!(p, Papel::Carga { impulso: true, .. })),
            "{papeles:?}"
        );
    }

    /// Casillas de la línea de un Juntos del grupo.
    fn linea(e: &Encuentro) -> BTreeMap<IdFicha, Posicion> {
        combate_de(e, true)
            .unwrap()
            .papeles
            .iter()
            .filter_map(|(f, p)| match p {
                Papel::Linea(q) => Some((*f, *q)),
                _ => None,
            })
            .collect()
    }
    /// Una línea de tres: cada uno toca a otro y el del medio toca a los dos.
    fn medio_de_la_linea(linea: &BTreeMap<IdFicha, Posicion>) -> IdFicha {
        for (f, q) in linea {
            assert!(
                linea.iter().any(|(o, r)| o != f && distancia(*q, *r) == 1),
                "{f:?} queda suelto en {linea:?}"
            );
        }
        *linea
            .iter()
            .find(|(f, q)| {
                linea
                    .iter()
                    .filter(|(o, r)| o != f && distancia(**q, **r) == 1)
                    .count()
                    == 2
            })
            .unwrap()
            .0
    }

    #[test]
    fn juntos_se_reacomoda_cuando_la_carga_se_compromete() {
        // Pulso 22 de una prueba jugable: Sufan y Hazek le pegan a Nadin y
        // Rashak quedó suelto, sin tocar a nadie. La carga ya chocó: no trae
        // impulso, y recibirla en formación rinde lo mismo que contracargar.
        let mut e = campamento(3, 3, 0);
        e.espacios_descubiertos.insert(IdEspacio(1));
        ubicar(&mut e, &[(0, 15, 1), (1, 16, 0), (2, 18, 1)]);
        ubicar(&mut e, &[(3, 19, 3), (4, 20, 4), (5, 18, 4), (6, 18, 3)]);
        e.direccion.alerta.extend([true, false]);
        coordinar(&mut e);
        for b in e.direccion.comportamientos.values_mut() {
            b.fase = FaseComportamiento::Choque;
        }
        e.pulso += 1;
        coordinar(&mut e);
        assert_eq!(tipo_de(&e, true), Some(TipoComportamiento::Juntos));
        let ancla = combate_de(&e, true).unwrap().frente.map(|f| f.ancla);
        ubicar(
            &mut e,
            &[
                (0, 17, 0),
                (1, 17, 1),
                (2, 15, 2),
                (3, 17, 3),
                (6, 17, 2),
                (5, 18, 2),
                (4, 20, 4),
            ],
        );
        e.pulso += 1;
        coordinar(&mut e);
        assert_eq!(tipo_de(&e, true), Some(TipoComportamiento::Juntos));
        // La línea gira hacia la banda sobre la misma ancla: nadie queda
        // suelto y el jefe va al medio.
        assert_eq!(combate_de(&e, true).unwrap().frente.map(|f| f.ancla), ancla);
        let linea = linea(&e);
        assert_eq!(medio_de_la_linea(&linea), IdFicha(0), "{linea:?}");
        for (f, q) in &linea {
            assert_eq!(e.direccion.movimientos[f].destino, *q);
        }
    }

    /// Decisiones del grupo registradas en la traza.
    fn decisiones_del_grupo(e: &Encuentro) -> Vec<&Vec<Evaluacion>> {
        e.traza
            .iter()
            .filter_map(|t| match t {
                Traza::Decision {
                    aliado: true,
                    evaluados,
                    ..
                } => Some(evaluados),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn contracarga_sobre_un_rival_adelantado() {
        // La banda carga 4 contra 3, pero Nazur va muy adelante: los tres del
        // grupo lo alcanzan antes que sus compañeros.
        let mut e = campamento(3, 3, 0);
        e.espacios_descubiertos.insert(IdEspacio(1));
        ubicar(&mut e, &[(0, 14, 1), (1, 14, 0), (2, 14, 2)]);
        ubicar(&mut e, &[(4, 17, 1), (3, 23, 3), (5, 24, 4), (6, 23, 5)]);
        e.direccion.alerta.extend([true, false]);
        for _ in 0..2 {
            coordinar(&mut e);
            e.pulso += 1;
        }
        assert_eq!(tipo_de(&e, false), Some(TipoComportamiento::Cargar));
        assert_eq!(tipo_de(&e, true), Some(TipoComportamiento::Cargar));
        let respuesta = decisiones_del_grupo(&e).pop().unwrap();
        assert!(
            respuesta
                .iter()
                .any(|(t, r)| *t == TipoComportamiento::Juntos
                    && matches!(r, Err(m) if m.contains("contracargar"))),
            "{respuesta:?}"
        );
    }

    #[test]
    fn juntos_cierra_el_paso_con_el_jefe_en_el_lugar_mas_seguro() {
        // La banda carga desde la otra orilla y el grupo llega antes al vado:
        // forma en su boca, de este lado.
        let mut e = campamento_con_pasos(3, 3, 0, [4, 11]);
        e.espacios_descubiertos.insert(IdEspacio(1));
        let vado = e.contexto.pasos[0].casillas.clone();
        let norte = vado[0].y;
        ubicar(
            &mut e,
            &[(0, 17, norte), (1, 17, norte + 1), (2, 16, norte)],
        );
        ubicar(
            &mut e,
            &[
                (3, 24, norte),
                (4, 24, norte + 1),
                (5, 25, norte),
                (6, 25, norte + 1),
            ],
        );
        e.direccion.alerta.extend([true, false]);
        for _ in 0..2 {
            coordinar(&mut e);
            e.pulso += 1;
        }
        assert_eq!(tipo_de(&e, true), Some(TipoComportamiento::Juntos));
        assert!(matches!(
            combate_de(&e, true).unwrap().motivo,
            Some(MotivoComportamiento::PasoCercano { .. })
        ));
        let linea = linea(&e);
        assert!(linea.values().all(|q| q.x == 19), "{linea:?}");
        medio_de_la_linea(&linea);
        // Cada casilla del vado queda tocada por al menos dos de los
        // nuestros, y el jefe está donde solo una casilla del vado lo alcanza.
        for v in &vado {
            assert!(linea.values().filter(|q| distancia(**q, *v) == 1).count() >= 2);
        }
        let jefe = linea[&IdFicha(0)];
        assert_eq!(vado.iter().filter(|v| distancia(jefe, **v) == 1).count(), 1);
    }

    #[test]
    fn rodeado_solo_por_lados_opuestos() {
        let f = p(19, 5);
        // Las dos diagonales del frente: no.
        assert!(!lados_opuestos(f, p(20, 4), p(20, 6)));
        // Frente y costado: no.
        assert!(!lados_opuestos(f, p(20, 5), p(19, 6)));
        // Frente y espalda, o diagonales cruzadas: sí.
        assert!(lados_opuestos(f, p(20, 5), p(18, 5)));
        assert!(lados_opuestos(f, p(20, 4), p(18, 6)));
        assert!(lados_opuestos(f, p(20, 4), p(18, 5)));
    }

    #[test]
    fn la_carga_no_va_y_viene_por_una_casilla_tapada() {
        // Prueba jugable: la banda quebrada junto al vado norte y el grupo
        // cargando. La casilla de Rashak, al costado de Sufan, solo se
        // alcanzaba por el vado sur; cuando Sufan se corría, cambiaba al
        // norte. Rashak iba y venía, y los demás lo esperaban.
        let semilla = (0..40)
            .find(|s| {
                let e = campamento(3, 3, *s);
                e.contexto.pasos[0].casillas[0].y == 3
            })
            .unwrap();
        let mut e = campamento(3, 3, semilla);
        e.espacios_descubiertos.insert(IdEspacio(1));
        let kazir = indice(&e, 3);
        e.fichas[kazir].golpes = 2;
        let nazur = indice(&e, 4);
        e.fichas[nazur].salio = true;
        ubicar(
            &mut e,
            &[
                (0, 14, 0),
                (1, 14, 1),
                (2, 14, 2),
                (3, 15, 2),
                (4, 30, 16),
                (5, 21, 3),
                (6, 21, 4),
            ],
        );
        e.direccion.alerta.extend([true, false]);
        e.direccion.temple.entry(false).or_default().quebrado = true;
        coordinar(&mut e);
        let rashak = &e.direccion.movimientos[&IdFicha(2)];
        assert!(rashak.ruta.len() <= 8, "Rashak da un rodeo: {rashak:?}");
        // En pulsos reales, el grupo llega al contacto en pocos pulsos, o la
        // banda, que está a tres pasos del borde, alcanza a escaparse.
        jugar(&mut e, semilla, 12);
        assert!(
            e.desenlace.is_some()
                || e.grupo_en_contacto()
                || e.fichas
                    .iter()
                    .filter(|f| !f.aliado && f.golpes < 2)
                    .all(|f| f.salio),
            "{:?}",
            e.fichas
                .iter()
                .map(|f| (f.id, f.posicion))
                .collect::<Vec<_>>()
        );
    }

    // Apoyo mutuo.

    #[test]
    fn apoyo_cuenta_companeros_que_tocan_al_atacante() {
        let mut e = campamento(3, 1, 0);
        let (blanco, atacante) = (indice(&e, 0), indice(&e, 4));
        // En medio de la fila: los dos costados tocan al atacante.
        ubicar(&mut e, &[(0, 9, 8), (4, 10, 8), (1, 10, 7), (2, 10, 9)]);
        assert_eq!(e.apoyo_en_defensa(&e.fichas, blanco, atacante), 2);
        // En la punta: un solo compañero lo toca.
        ubicar(&mut e, &[(2, 7, 8)]);
        assert_eq!(e.apoyo_en_defensa(&e.fichas, blanco, atacante), 1);
        // Separados: ninguno.
        ubicar(&mut e, &[(1, 6, 8)]);
        assert_eq!(e.apoyo_en_defensa(&e.fichas, blanco, atacante), 0);
        // Quien carga un cuerpo no cubre a nadie.
        ubicar(&mut e, &[(1, 10, 7)]);
        let cargado = indice(&e, 2);
        e.fichas[cargado].transportado_por = Some(IdFicha(1));
        e.fichas[cargado].golpes = 2;
        assert_eq!(e.apoyo_en_defensa(&e.fichas, blanco, atacante), 0);
    }

    // Inactividad.

    fn medir(e: &mut Encuentro, pulsos: u8) {
        for _ in 0..pulsos {
            let antes = e.fichas.clone();
            e.registrar_observaciones();
            e.medir_asaltar(&antes);
        }
    }
    #[test]
    fn inactividad_cuando_nadie_acorta_la_distancia() {
        let mut e = campamento(3, 1, 0);
        acercar_grupo(&mut e);
        e.direccion.alerta.extend([true, false]);
        // La primera medición fija la distancia; después nadie la acorta.
        medir(&mut e, PULSOS_INACTIVIDAD);
        assert!(!e.inactividad());
        medir(&mut e, 1);
        assert!(e.inactividad());
        // El plan lo ofrece; esperar reinicia la cuenta.
        assert_eq!(ofrecida(&mut e), Some(Situacion::Inactividad));
        e.elegir(Opcion::Esperar).unwrap();
        assert!(!e.inactividad());
        // Si alguien se acerca, se mide de nuevo desde ahí.
        medir(&mut e, PULSOS_INACTIVIDAD);
        let norte = e.contexto.pasos[0].casillas[0].y;
        ubicar(&mut e, &[(0, 15, norte)]);
        medir(&mut e, 1);
        assert!(!e.inactividad());
    }
    #[test]
    fn inactividad_despues_de_un_choque_se_mide_de_nuevo() {
        let mut e = campamento(3, 1, 0);
        acercar_grupo(&mut e);
        e.direccion.alerta.extend([true, false]);
        medir(&mut e, 1);
        // Choque: un defensor pegado a Ashur.
        let norte = e.contexto.pasos[0].casillas[0].y;
        ubicar(&mut e, &[(4, 13, norte - 1)]);
        medir(&mut e, 1);
        let quietos = |e: &Encuentro| e.plan_activo(true).unwrap().avance.quietos;
        assert_eq!(quietos(&e), 0, "hubo contacto");
        // Se separan y nadie vuelve a acercarse.
        ubicar(&mut e, &[(4, 24, 8)]);
        medir(&mut e, PULSOS_INACTIVIDAD + 1);
        assert!(e.inactividad());
    }
    #[test]
    fn inactividad_la_orden_de_cargar_lanza_al_grupo() {
        let mut e = campamento(3, 1, 0);
        acercar_grupo(&mut e);
        e.direccion.alerta.extend([true, false]);
        medir(&mut e, PULSOS_INACTIVIDAD + 1);
        assert_eq!(ofrecida(&mut e), Some(Situacion::Inactividad));
        e.elegir(Opcion::Cargar).unwrap();
        assert!(!e.inactividad());
        coordinar(&mut e);
        let b = combate_de(&e, true).unwrap();
        assert_eq!(b.tipo, TipoComportamiento::Cargar);
        assert_eq!(b.motivo, Some(MotivoComportamiento::Orden));
        assert!(!e.consigna(Consigna::Cargar), "la orden se cumplió");
    }
    #[test]
    fn inactividad_la_orden_no_carga_desde_demasiado_lejos() {
        let mut e = campamento(3, 1, 0);
        e.espacios_descubiertos.insert(IdEspacio(1));
        ubicar(&mut e, &[(0, 3, 8), (1, 3, 9), (2, 3, 7)]);
        e.direccion.alerta.extend([true, false]);
        let plan = e.plan_activo(true).unwrap().id;
        e.direccion
            .planes
            .iter_mut()
            .find(|p| p.id == plan)
            .unwrap()
            .consignas
            .push(Consigna::Cargar);
        coordinar(&mut e);
        assert_ne!(tipo_de(&e, true), Some(TipoComportamiento::Cargar));
        assert!(
            e.consigna(Consigna::Cargar),
            "la orden sigue en pie mientras se acercan"
        );
    }

    // Postura.

    #[test]
    fn postura_alerta_cuando_el_rival_puede_atacar_pronto() {
        let mut e = campamento(3, 1, 0);
        coordinar(&mut e);
        // Desde la orilla lejana nadie está en alerta y nadie decide combate.
        assert!(!e.en_alerta(true) && !e.en_alerta(false));
        assert!(!hay(&e, |s| matches!(s, Suceso::Alerta { .. })));
        acercar_grupo(&mut e);
        e.pulso += 1;
        coordinar(&mut e);
        assert!(e.en_alerta(true) && e.en_alerta(false));
        assert!(hay(&e, |s| matches!(
            s,
            Suceso::Alerta { aliado: true, .. }
        )));
    }
    #[test]
    fn postura_el_frente_avanza_parejo() {
        // El grupo en fila hacia el paso: el de adelante espera al de atrás.
        let mut e = campamento(3, 1, 0);
        e.espacios_descubiertos.insert(IdEspacio(1));
        ubicar(&mut e, &[(0, 12, 1), (1, 10, 1), (2, 8, 1)]);
        e.direccion.alerta.insert(true);
        coordinar(&mut e);
        assert_eq!(tipo_de(&e, true), Some(TipoComportamiento::Combatir));
        let paso = |id| e.direccion.movimientos[&IdFicha(id)].destino;
        let (delante, detras) = (paso(0), paso(2));
        assert!(
            delante.x <= 12,
            "el de adelante no se adelanta: {delante:?}"
        );
        assert!(detras.x > 8, "el de atrás avanza: {detras:?}");
    }
    #[test]
    fn postura_defensores_sin_alerta_esperan() {
        let mut e = campamento(3, 1, 0);
        coordinar(&mut e);
        for f in e.fichas.iter().filter(|f| !f.aliado) {
            let m = &e.direccion.movimientos[&f.id];
            assert!(m.ruta.is_empty() && m.destino == f.posicion);
        }
    }
    #[test]
    fn combate_eleccion_al_caido_sin_peligro_no_se_rescata() {
        let mut e = campamento(3, 1, 0);
        e.fichas[1].golpes = 2;
        ubicar(&mut e, &[(0, 5, 8), (1, 6, 8), (2, 5, 9), (4, 14, 8)]);
        e.direccion.alerta.insert(true);
        coordinar(&mut e);
        assert_ne!(tipo_de(&e, true), Some(TipoComportamiento::AlCaido));
    }
    #[test]
    fn combate_eleccion_al_caido_alcanzable() {
        let mut e = campamento(3, 1, 0);
        e.fichas[1].golpes = 2;
        ubicar(&mut e, &[(0, 5, 8), (1, 6, 8), (2, 5, 9), (4, 9, 8)]);
        coordinar(&mut e);
        let b = combate_de(&e, true).unwrap();
        assert_eq!(b.tipo, TipoComportamiento::AlCaido);
        assert!(
            b.papeles
                .values()
                .any(|p| *p == Papel::Portador(IdFicha(1)))
        );
    }
    #[test]
    fn combate_eleccion_por_el_jefe_con_apertura_sobre_el_jefe() {
        let mut e = campamento(3, 1, 0);
        ubicar(&mut e, &[(3, 10, 8), (4, 27, 2)]);
        coordinar(&mut e);
        let b = combate_de(&e, true).unwrap();
        assert_eq!(b.tipo, TipoComportamiento::PorElJefe);
        assert_eq!(
            b.motivo,
            Some(MotivoComportamiento::JefeExpuesto { jefe: IdFicha(3) })
        );
    }
    #[test]
    fn combate_eleccion_combatir_sin_motivo() {
        // Igualdad numérica, rivales juntos y nadie caído.
        let mut e = campamento(2, 1, 0);
        ubicar(&mut e, &[(0, 4, 8), (1, 4, 9), (2, 14, 8), (3, 14, 9)]);
        coordinar(&mut e);
        assert_eq!(tipo_de(&e, true), Some(TipoComportamiento::Combatir));
    }

    // Ciclo.

    #[test]
    fn combate_ciclo_el_combustible_agota_el_comportamiento() {
        let mut e = campamento(3, 1, 0);
        acercar_grupo(&mut e);
        coordinar(&mut e);
        let id = combate_de(&e, false).unwrap().id;
        assert_eq!(e.comportamiento(id).unwrap().combustible, Some(12));
        e.direccion
            .comportamientos
            .get_mut(&id)
            .unwrap()
            .combustible = Some(1);
        let antes = e.fichas.clone();
        e.registrar_combate(&antes);
        let b = e.comportamiento(id).unwrap();
        assert_eq!(b.desenlace, Some(DesenlaceComportamiento::LineaAguanta));
        assert!(b.terminado());
    }
    #[test]
    fn combate_ciclo_la_respuesta_ocurre_una_vez_por_comportamiento_rival() {
        // Los defensores forman Juntos antes de ver venir a nadie cerca.
        let mut e = campamento(3, 1, 0);
        // Los defensores ya están alerta; el grupo todavía no ve peligro.
        e.direccion.alerta.insert(false);
        coordinar(&mut e);
        let juntos = combate_de(&e, false).unwrap().id;
        // El grupo, ya dentro de alcance, carga.
        e.espacios_descubiertos.insert(IdEspacio(1));
        let norte = e.contexto.pasos[0].casillas[0].y;
        ubicar(
            &mut e,
            &[(0, 15, norte), (1, 15, norte + 1), (2, 16, norte)],
        );
        e.pulso += 1;
        coordinar(&mut e);
        let carga = combate_de(&e, true).unwrap().clone();
        assert_eq!(carga.tipo, TipoComportamiento::Cargar);
        // Los defensores respondieron a esa carga: la marcan como respondida.
        let respuesta = combate_de(&e, false).unwrap().clone();
        assert_eq!(respuesta.respondida, Some(carga.id));
        let iniciados = |e: &Encuentro| {
            e.sucesos
                .iter()
                .filter(|s| matches!(s, Suceso::ComportamientoIniciado { aliado: false, .. }))
                .count()
        };
        let _ = juntos;
        // En el pulso siguiente no vuelven a responder a la misma carga.
        e.pulso += 1;
        coordinar(&mut e);
        assert_eq!(iniciados(&e), 0);
        assert_eq!(combate_de(&e, false).unwrap().id, respuesta.id);
    }
    // Golpes.

    /// G0 (fuerte, ataque 2) junto a B3 en la orilla; el resto lejos.
    fn duelo() -> Encuentro {
        let mut e = campamento(2, 1, 0);
        ubicar(&mut e, &[(0, 8, 8), (1, 2, 14), (2, 28, 14), (3, 9, 8)]);
        e
    }
    fn golpear(
        e: &mut Encuentro,
        reaccion: bool,
        dado: usize,
    ) -> (BTreeSet<usize>, BTreeSet<usize>) {
        let antes = e.fichas.clone();
        let golpes = BTreeMap::from([((indice(e, 0), indice(e, 3)), reaccion)]);
        e.sucesos.clear();
        let (detenidos, cedidos, _) = e
            .resolver_golpes(&antes, golpes, &mut Secuencia::nueva(&[dado], 0))
            .unwrap();
        (detenidos, cedidos)
    }
    #[test]
    fn golpe_perfil_acierto_justo_hace_ceder() {
        let mut e = duelo();
        // d20 = 9: 9 + 2 contra 10, margen 1.
        let (_, cedidos) = golpear(&mut e, false, 8);
        assert!(cedidos.contains(&indice(&e, 3)));
        assert_eq!(e.fichas[indice(&e, 3)].golpes, 0);
        assert_eq!(distancia(e.fichas[indice(&e, 3)].posicion, p(8, 8)), 2);
        assert!(hay(&e, |s| matches!(
            s,
            Suceso::Cede {
                ficha: IdFicha(3),
                ..
            }
        )));
        assert!(!hay(&e, |s| matches!(s, Suceso::Herida { .. })));
    }
    #[test]
    fn golpe_perfil_acorralado_hiere() {
        let mut e = duelo();
        // B3 en la esquina, rodeado por G0, G1 y el jefe.
        ubicar(&mut e, &[(3, 0, 0), (0, 1, 1), (1, 1, 0), (2, 0, 1)]);
        let (_, cedidos) = golpear(&mut e, false, 8);
        assert!(cedidos.is_empty());
        assert_eq!(e.fichas[indice(&e, 3)].golpes, 1);
        assert!(hay(&e, |s| matches!(
            s,
            Suceso::Herida {
                blanco: IdFicha(3),
                ..
            }
        )));
    }
    #[test]
    fn golpe_perfil_margen_amplio_hiere_sin_ceder() {
        let mut e = duelo();
        // d20 = 15: margen 7.
        let (_, cedidos) = golpear(&mut e, false, 14);
        assert!(cedidos.is_empty());
        assert_eq!(e.fichas[indice(&e, 3)].golpes, 1);
        assert_eq!(e.fichas[indice(&e, 3)].posicion, p(9, 8));
    }
    #[test]
    fn golpe_perfil_reaccion_detiene_sin_herir() {
        let mut e = duelo();
        let (detenidos, cedidos) = golpear(&mut e, true, 8);
        assert!(detenidos.contains(&indice(&e, 3)));
        assert!(cedidos.is_empty());
        assert_eq!(e.fichas[indice(&e, 3)].golpes, 0);
    }
    #[test]
    fn golpe_perfil_el_primer_golpe_con_impulso_hiere_y_hace_ceder() {
        let mut e = duelo();
        e.direccion.direcciones.insert(
            IdFicha(0),
            DireccionFicha {
                id: IdComportamiento(0),
                plan: IdPlan(0),
                papel: Papel::Carga {
                    blanco: IdFicha(3),
                    casilla: e.fichas[indice(&e, 0)].posicion,
                    impulso: true,
                },
                bloqueo: None,
                accion: None,
            },
        );
        let (_, cedidos) = golpear(&mut e, false, 14);
        assert!(cedidos.contains(&indice(&e, 3)));
        assert_eq!(e.fichas[indice(&e, 3)].golpes, 1);
    }

    #[test]
    fn golpe_con_el_grupo_invulnerable_no_hiere_al_grupo() {
        let mut e = duelo();
        e.invulnerables = true;
        // Un 20 natural de B3 contra G0 haría una herida: solo lo hace ceder.
        let antes = e.fichas.clone();
        let golpes = BTreeMap::from([((indice(&e, 3), indice(&e, 0)), false)]);
        e.resolver_golpes(&antes, golpes, &mut Secuencia::nueva(&[19], 0))
            .unwrap();
        assert_eq!(e.fichas[indice(&e, 0)].golpes, 0);
        assert!(!hay(&e, |s| matches!(s, Suceso::Herida { .. })));
        // Acorralado tampoco: sin lugar para ceder, el golpe no hiere.
        ubicar(&mut e, &[(0, 0, 0), (3, 1, 1), (1, 1, 0), (2, 0, 1)]);
        let antes = e.fichas.clone();
        let golpes = BTreeMap::from([((indice(&e, 3), indice(&e, 0)), false)]);
        e.resolver_golpes(&antes, golpes, &mut Secuencia::nueva(&[8], 0))
            .unwrap();
        assert_eq!(e.fichas[indice(&e, 0)].golpes, 0);
        // Los rivales sí siguen recibiendo heridas.
        golpear(&mut e, false, 14);
        assert_eq!(e.fichas[indice(&e, 3)].golpes, 1);
    }

    // Temple.

    /// Campamento con tres defensores además del jefe; B3 acaba de caer.
    fn caida() -> (Encuentro, Vec<Ficha>) {
        let mut e = campamento(1, 3, 0);
        let mut antes = e.fichas.clone();
        antes[indice(&e, 3)].golpes = 1;
        let i = indice(&e, 3);
        e.fichas[i].golpes = 2;
        e.sucesos.clear();
        (e, antes)
    }
    fn dudas(e: &Encuentro) -> usize {
        e.sucesos
            .iter()
            .filter(|s| matches!(s, Suceso::Duda { .. }))
            .count()
    }
    #[test]
    fn temple_el_fallo_propaga_la_cadena() {
        let (mut e, antes) = caida();
        // Falla el testigo, falla el siguiente y el tercero aguanta.
        e.procesar_temple(&antes, &mut Secuencia::nueva(&[19, 19], 0))
            .unwrap();
        assert_eq!(dudas(&e), 2);
        assert!(!e.temple(false).quebrado);
        assert_eq!(e.temple(false).hechos_graves, 1);
    }
    #[test]
    fn temple_la_duda_no_perdura_despues_de_la_cadena() {
        let (mut e, antes) = caida();
        e.procesar_temple(&antes, &mut Secuencia::nueva(&[19, 19], 0))
            .unwrap();
        // El bando se sobrepuso: el hecho siguiente vuelve a chequear a los
        // mismos, pero con el desgaste acumulado.
        e.sucesos.clear();
        e.procesar_temple(&antes, &mut Secuencia::nueva(&[19, 19], 0))
            .unwrap();
        assert_eq!(dudas(&e), 2);
        assert!(!e.temple(false).quebrado);
        assert_eq!(e.temple(false).hechos_graves, 2);
    }
    #[test]
    fn temple_todos_fallan_y_el_bando_se_quiebra() {
        let (mut e, antes) = caida();
        e.procesar_temple(&antes, &mut Secuencia::nueva(&[], 19))
            .unwrap();
        assert!(e.temple(false).quebrado);
        assert!(hay(&e, |s| *s == Suceso::Quiebre { aliado: false }));
    }
    #[test]
    fn temple_un_exito_corta_la_cadena() {
        let (mut e, antes) = caida();
        let mut azar = Secuencia::nueva(&[0], 19);
        e.procesar_temple(&antes, &mut azar).unwrap();
        assert_eq!(dudas(&e), 0);
        // Solo chequeó el testigo: el resto de la secuencia sigue intacta.
        assert!(azar.0.is_empty());
        assert_eq!(e.sucesos.len(), 0);
    }

    // Quiebre.

    #[test]
    fn quiebre_los_defensores_huyen_y_el_rival_queda_disperso() {
        let mut e = campamento(2, 2, 0);
        ubicar(&mut e, &[(2, 28, 8), (3, 28, 4), (4, 28, 12)]);
        e.direccion.temple.insert(
            false,
            EstadoTemple {
                hechos_graves: 3,
                quebrado: true,
            },
        );
        let cronica = jugar(&mut e, 0, 200);
        assert!(cronica.iter().any(|l| l.contains("huye")), "{cronica:#?}");
        assert!(e.rival_disperso, "{cronica:#?}");
        assert_eq!(e.desenlace, Some(Desenlace::Retirada));
        assert!(e.fichas.iter().filter(|f| !f.aliado).all(|f| f.salio));
    }
    #[test]
    fn quiebre_los_atacantes_inician_la_retirada() {
        let mut e = campamento(3, 2, 0);
        e.direccion.temple.insert(
            true,
            EstadoTemple {
                hechos_graves: 3,
                quebrado: true,
            },
        );
        e.reconsiderar(true);
        let cronica = jugar(&mut e, 0, 200);
        assert_eq!(e.desenlace, Some(Desenlace::Retirada), "{cronica:#?}");
        assert!(!e.rival_disperso);
    }

    /// Juega un ataque emboscado hasta que el plan ofrece decidir desde el
    /// mirador. Ninguna otra decisión debería aparecer antes.
    fn hasta_el_mirador(semilla: u64) -> Encuentro {
        let mut e = ataque_emboscado(3, 3, semilla);
        assert_eq!(plan_del_grupo(&e), TipoPlan::Emboscar);
        assert_eq!(e.plan_activo(false).unwrap().tipo, TipoPlan::Vigilar);
        let mut azar = Semilla(semilla ^ 0x9e37);
        for _ in 0..100 {
            if let Some(o) = &e.direccion.oportunidad {
                assert_eq!(o.situacion, Situacion::EnPosicion, "pulso {}", e.pulso);
                return e;
            }
            e.avanzar(&mut azar).unwrap();
        }
        panic!("nunca llegaron al mirador");
    }
    #[test]
    fn emboscada_llega_al_mirador_sin_ser_vista_y_lejos_de_los_guardias() {
        for semilla in 0..3 {
            let e = hasta_el_mirador(semilla);
            assert!(!e.alarma && e.guardia_tranquila());
            let o = e.direccion.oportunidad.as_ref().unwrap();
            assert_eq!(o.opciones, vec![Opcion::Escabullirse, Opcion::Cargar]);
            // Ven al objetivo, nadie vigila el mirador y los guardias fijos
            // no lo tienen a su alcance (la ronda va y viene).
            let mirador = e.plan_activo(true).unwrap().puesto.unwrap();
            let jefe = e.ficha(e.objetivo.unwrap()).unwrap().posicion;
            assert!(e.linea_libre(mirador, jefe));
            assert!(!e.vigilancia_prevista.iter().any(|v| v.contains(&mirador)));
            for g in e.fichas.iter().filter(|f| !f.aliado) {
                if e.vigia(g.id).is_some_and(|v| v.de_ronda()) {
                    continue;
                }
                assert!(distancia(mirador, g.posicion) > super::super::vigilancia::ALCANCE_VISTA);
            }
        }
    }
    #[test]
    fn escabullirse_sigue_emboscando_y_sin_paso_oculto_van_por_el_jefe() {
        let mut e = hasta_el_mirador(0);
        e.elegir(Opcion::Escabullirse).unwrap();
        // No es un cambio de plan: siguen emboscando, ahora hacia el jefe.
        assert_eq!(plan_del_grupo(&e), TipoPlan::Emboscar);
        assert!(e.consigna(Consigna::Escabullirse));
        let jefe = e.objetivo.unwrap();
        let mut azar = Semilla(3);
        e.avanzar(&mut azar).unwrap();
        assert!(e.fichas.iter().filter(|f| f.aliado).all(|f| matches!(
            e.direccion(f.id).map(|d| d.papel),
            Some(Papel::Acecho { blanco, .. }) if blanco == jefe
        )));
        // El guardaespaldas junto al jefe vigila el acercamiento: sin paso
        // oculto, el jugador decide ir por el jefe igual.
        for _ in 0..40 {
            if e.alarma {
                break;
            }
            if let Some(o) = e.direccion.oportunidad.clone() {
                assert_eq!(o.situacion, Situacion::SinPasoOculto);
                e.elegir(Opcion::PorElObjetivo).unwrap();
            }
            e.avanzar(&mut azar).unwrap();
        }
        assert!(e.alarma);
        // La alarma no vuelve a preguntar: se lanzan sobre el jefe.
        e.revisar_planes(true).unwrap();
        assert!(e.direccion.oportunidad.is_none());
        assert_eq!(plan_del_grupo(&e), TipoPlan::Asaltar);
    }
    #[test]
    fn formar_linea_y_cargar_desde_el_mirador_por_orden() {
        let mut e = hasta_el_mirador(0);
        e.elegir(Opcion::Cargar).unwrap();
        // Primero se arriman sin ser vistos: siguen emboscando.
        assert_eq!(plan_del_grupo(&e), TipoPlan::Emboscar);
        let mut azar = Semilla(1);
        for _ in 0..40 {
            e.avanzar(&mut azar).unwrap();
            if let Some(b) = combate_de(&e, true).filter(|b| b.tipo.es_combate()) {
                // Ya cerca (o descubiertos), cargan por la orden del jugador.
                assert_eq!(plan_del_grupo(&e), TipoPlan::Asaltar);
                assert_eq!(b.tipo, TipoComportamiento::Cargar);
                assert_eq!(b.motivo, Some(MotivoComportamiento::Orden));
                return;
            }
        }
        panic!("no llegaron a cargar");
    }
    #[test]
    #[ignore = "diagnóstico: cómo terminan las emboscadas según la elección"]
    fn diagnostico_emboscadas() {
        for opcion in [Opcion::Escabullirse, Opcion::Cargar] {
            for semilla in 0..20 {
                let mut e = ataque_emboscado(3, 3, semilla);
                let mut azar = Semilla(semilla ^ 0x9e37);
                let fin = e.pulso + 300;
                let mut alarma = None;
                while e.pulso < fin && e.desenlace.is_none() {
                    if let Some(o) = e.direccion.oportunidad.clone() {
                        let op = if o.situacion == Situacion::EnPosicion {
                            opcion
                        } else if o.situacion.repetible() && o.opciones.contains(&Opcion::Abandonar)
                        {
                            Opcion::Abandonar
                        } else {
                            o.por_defecto()
                        };
                        e.elegir(op).unwrap();
                        continue;
                    }
                    e.avanzar(&mut azar).unwrap();
                    if e.alarma && alarma.is_none() {
                        let cerca = e.ficha(e.objetivo.unwrap()).map(|j| {
                            e.fichas
                                .iter()
                                .filter(|f| f.aliado)
                                .map(|f| distancia(f.posicion, j.posicion))
                                .min()
                                .unwrap_or(0)
                        });
                        alarma = Some((e.pulso, cerca));
                    }
                }
                // La alarma: en qué pulso y a qué distancia del objetivo.
                println!(
                    "{opcion:?} semilla {semilla}: alarma {alarma:?} fin {:?} pulso {}",
                    e.desenlace, e.pulso
                );
            }
        }
    }
}
