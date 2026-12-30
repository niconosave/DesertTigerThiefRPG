//! El espía (contrato 21, §3 y §4): quién va, qué averigua y cómo queda en
//! lo que sabe el grupo.
use super::*;

/// Contra qué se tira cada dato: d20 más el bono (§3.2).
pub const DIFICULTAD: i16 = 16;
/// La hora que propone el espía: de noche, cuando duerme casi todo el mundo.
pub const HORA_DE_NOCHE: u8 = 2;

const BONO_CONOCE: i16 = 7;
const BONO_OFICIO: i16 = 3;
const BONO_EXPLORADOR: i16 = 2;
/// El vigía (contrato 21, §15.2): hay vigías, su oficio y la noche.
const VIGIA_BASE: i16 = 4;
const VIGIA_OFICIO: i16 = 3;
const VIGIA_NOCHE: i16 = -4;

/// Cuánta armadura lleva el grupo, de la más liviana a la más pesada
/// (§3.5): la coraza es ligera; las demás, pesadas.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum NivelArmadura {
    Ninguna,
    Ligera,
    Pesada,
}

impl NivelArmadura {
    pub const TODOS: [Self; 3] = [Self::Ninguna, Self::Ligera, Self::Pesada];
    pub fn de(armadura: Option<Armadura>) -> Self {
        match armadura {
            None => Self::Ninguna,
            Some(Armadura::Coraza) => Self::Ligera,
            Some(_) => Self::Pesada,
        }
    }
    fn penalidad(self) -> i16 {
        match self {
            Self::Ninguna => 0,
            Self::Ligera => 1,
            Self::Pesada => 4,
        }
    }
}

/// Lo que el espía intenta averiguar (§3.3).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Dato {
    /// Dónde empieza un camino de aventurero.
    FormaDeEntrar(IdCamino),
    /// Una entrada especial: solo quien conoce el lugar.
    EntradaEspecial(IdCamino),
    /// Los guardias apostados en lo que se conoce.
    Guardias,
    /// Lo que vigilan esos guardias en una vuelta de su ronda.
    Rondas,
    /// Si una puerta de un camino conocido tiene la llave echada: el ladrón.
    PuertaConLlave(IdElementoLocal),
    /// Dónde está el jefe o lo que buscan.
    Objetivo,
    /// Los vigías de afuera y hacia dónde miran.
    Vigias,
    /// Meter al grupo sin que lo vean, en el campo.
    MeterAlGrupo,
    /// Una hora mejor.
    HoraMejor,
}

/// Una tirada del espía, para el relato y el registro.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Tirada {
    pub dato: Dato,
    pub dado: i16,
    pub bono: i16,
    pub logrado: bool,
}

/// El chequeo del vigía (contrato 21, §15.2).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Vigia {
    pub vigia: IdFicha,
    pub dado: i16,
    pub bono: i16,
    pub vieron: bool,
}

/// Por qué el combate empieza con la alarma o sin ella.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Llegada {
    /// Fueron a la carga: con la alarma.
    Carga,
    /// En la ciudad nadie vigila: sin alarma.
    Ciudad,
    /// El espía los llevó por donde nadie mira: sin alarma.
    ConElEspia,
    /// No quedaba nadie para vigilar: sin alarma.
    SinVigias,
    /// Tiró el vigía.
    Vigia(Vigia),
}

impl Llegada {
    pub fn con_alarma(self) -> bool {
        match self {
            Self::Carga => true,
            Self::Vigia(v) => v.vieron,
            _ => false,
        }
    }
}

/// Lo que volvió contando el espía.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Reconocimiento {
    pub espia: IdFicha,
    pub tiradas: Vec<Tirada>,
    /// La armadura más pesada con la que el grupo llega sin que lo vean;
    /// `None`, con la alarma dada. En un lugar civilizado, siempre `Pesada`.
    pub sin_alarma: Option<NivelArmadura>,
    /// La hora que propone el espía, si propone otra.
    pub hora_propuesta: Option<u8>,
}

/// Si con este dado y este bono se mete al grupo de `integrantes` con esa
/// armadura (§3.5).
pub fn alcanza(dado: i16, bono: i16, integrantes: usize, armadura: NivelArmadura) -> bool {
    let tamano = integrantes.saturating_sub(1) as i16;
    dado + bono - tamano - armadura.penalidad() >= DIFICULTAD
}

impl Encuentro {
    /// Sin espía: en un lugar civilizado no hay alarma al empezar; en el
    /// campo, sí.
    pub fn sin_alarma_a_ciegas(&self) -> Option<NivelArmadura> {
        self.civilizado.then_some(NivelArmadura::Pesada)
    }
    /// A quién se le ocurre espiar: alguien azul o negro, o que conoce el
    /// lugar (contrato 21, §15.1; contrato 24, §2.4).
    pub fn idea_de_espiar(&self) -> Option<IdFicha> {
        self.grupo_que_espia()
            .find(|f| f.quiere_saber_antes() || self.conoce_el_lugar(f))
            .map(|f| f.id)
    }
    /// El bono de una ficha para vigilar, en el campo.
    fn bono_vigia(&self, f: &Ficha) -> i16 {
        VIGIA_BASE
            + if f
                .clase_personaje
                .is_some_and(|c| self.clases.vigila_bien(c))
            {
                VIGIA_OFICIO
            } else {
                0
            }
    }
    /// El chequeo del mejor vigía del bando atacado contra el grupo como va
    /// ahora (contrato 21, §15.2). `None` si no queda nadie que vigile.
    pub fn chequeo_del_vigia(
        &self,
        azar: &mut dyn FuenteAzar,
    ) -> Result<Option<Vigia>, ErrorEncuentro> {
        let mut mejor: Option<(&Ficha, i16)> = None;
        for f in self
            .fichas
            .iter()
            .filter(|f| !f.aliado && !f.cautivo && f.puede_actuar())
        {
            let b = self.bono_vigia(f);
            if mejor.is_none_or(|(_, m)| b > m) {
                mejor = Some((f, b));
            }
        }
        let Some((f, oficio)) = mejor else {
            return Ok(None);
        };
        let integrantes = self.grupo_que_espia().count();
        let armadura = self.nivel_armadura(&Eleccion::default());
        let noche = if Franja::de_hora(self.hora) == Franja::Noche {
            VIGIA_NOCHE
        } else {
            0
        };
        let bono = oficio + integrantes.saturating_sub(1) as i16 + armadura.penalidad() + noche;
        let dado = (sortear(azar, 20)? + 1) as i16;
        Ok(Some(Vigia {
            vigia: f.id,
            dado,
            bono,
            vieron: dado + bono >= DIFICULTAD,
        }))
    }
    fn grupo_que_espia(&self) -> impl Iterator<Item = &Ficha> {
        self.fichas
            .iter()
            .filter(|f| f.aliado && !f.cautivo && f.puede_actuar())
    }
    /// El bono de una ficha para espiar este lugar (§3.1).
    pub fn bono_espia(&self, f: &Ficha) -> i16 {
        let Some(clase) = f.clase_personaje else {
            return 0;
        };
        let oficio = if self
            .clases
            .conocen_especiales(self.civilizado)
            .contains(&clase)
        {
            BONO_CONOCE
        } else if self
            .clases
            .conocen_especiales(!self.civilizado)
            .contains(&clase)
        {
            BONO_OFICIO
        } else {
            0
        };
        oficio + if f.explorador { BONO_EXPLORADOR } else { 0 }
    }
    /// Si la ficha conoce las entradas especiales de este lugar.
    pub fn conoce_el_lugar(&self, f: &Ficha) -> bool {
        f.clase_personaje
            .is_some_and(|c| self.clases.conocen_especiales(self.civilizado).contains(&c))
    }
    fn es_ladron(&self, f: &Ficha) -> bool {
        f.clase_personaje.is_some_and(|c| {
            self.clases
                .clase(c)
                .is_some_and(|k| k.clave.como_str() == "ladron")
        })
    }
    /// El espía: el de más bono; entre iguales, el primero del grupo.
    pub fn elegir_espia(&self) -> Option<IdFicha> {
        let mut mejor: Option<(&Ficha, i16)> = None;
        for f in self.grupo_que_espia() {
            let b = self.bono_espia(f);
            if mejor.is_none_or(|(_, m)| b > m) {
                mejor = Some((f, b));
            }
        }
        mejor.map(|(f, _)| f.id)
    }
    /// Lo que el espía sabe del lugar: se suma como de oídas.
    fn contar_de_oidas(&mut self, espacio: IdEspacio) {
        if self.espacios_descubiertos.insert(espacio) {
            self.espacios_de_oidas.insert(espacio);
            self.recordar_espacios(&BTreeSet::from([espacio]));
            self.contexto.revision_conocimiento += 1;
        }
    }
    /// Anota en la memoria de la vigilancia lo que vigila cada guardia en
    /// estos pasos, como si el grupo lo hubiera visto.
    fn anotar_vigilancia(&mut self, pasos: Vec<(IdFicha, Vec<PasoVigia>)>) {
        let conos: Vec<(IdFicha, Vec<Posicion>)> = pasos
            .into_iter()
            .map(|(id, pasos)| {
                let mut cono: Vec<Posicion> = pasos
                    .iter()
                    .flat_map(|p| self.cono(p.en, p.mirada))
                    .collect();
                cono.sort();
                cono.dedup();
                (id, cono)
            })
            .collect();
        let pulso = self.pulso;
        self.direccion
            .memoria_vigilancia
            .anotar(pulso, conos.iter().map(|(id, c)| (*id, &c[..])));
    }
    /// El espía reconoce el lugar y lo que averigua queda en lo que sabe el
    /// grupo (§3 y §4). Sin nadie que pueda ir, no hay reconocimiento.
    /// Sin reconocimiento, en un lugar civilizado tampoco hay alarma.
    pub fn reconocer(
        &mut self,
        azar: &mut dyn FuenteAzar,
    ) -> Result<Option<Reconocimiento>, ErrorEncuentro> {
        self.reconocer_con(azar, None)
    }
    /// El segundo reconocimiento, con el escenario ya generado a la otra
    /// hora (§7): las formas de entrar y las entradas especiales quedan con
    /// el resultado que tuvieron; lo demás se tira de nuevo, y no hay otra
    /// propuesta de hora.
    pub fn reconocer_de_nuevo(
        &mut self,
        azar: &mut dyn FuenteAzar,
        anterior: &Reconocimiento,
    ) -> Result<Option<Reconocimiento>, ErrorEncuentro> {
        self.reconocer_con(azar, Some(&anterior.tiradas))
    }
    fn reconocer_con(
        &mut self,
        azar: &mut dyn FuenteAzar,
        previas: Option<&[Tirada]>,
    ) -> Result<Option<Reconocimiento>, ErrorEncuentro> {
        if self.idea_de_espiar().is_none() {
            return Ok(None);
        }
        let Some(espia) = self.elegir_espia() else {
            return Ok(None);
        };
        let f = self.ficha(espia).expect("el espía es del grupo").clone();
        let bono = self.bono_espia(&f);
        let conoce = self.conoce_el_lugar(&f);
        let ladron = self.es_ladron(&f);
        let integrantes = self.grupo_que_espia().count();
        let mut tiradas = vec![];
        let mut tirar = |dato: Dato, extra: i16| -> Result<Tirada, ErrorEncuentro> {
            let no_cambia = matches!(dato, Dato::FormaDeEntrar(_) | Dato::EntradaEspecial(_));
            if let Some(t) = previas
                .filter(|_| no_cambia)
                .and_then(|p| p.iter().find(|t| t.dato == dato))
            {
                tiradas.push(*t);
                return Ok(*t);
            }
            let dado = (sortear(azar, 20)? + 1) as i16;
            let t = Tirada {
                dato,
                dado,
                bono,
                logrado: dado + bono + extra >= DIFICULTAD,
            };
            tiradas.push(t);
            Ok(t)
        };
        // Lo que suma lugares: las formas de entrar y las especiales.
        let caminos: Vec<(IdCamino, Ojos, IdEspacio)> = self
            .contexto
            .caminos
            .iter()
            .filter(|c| c.para == ParaQue::Entrar && !self.espacios_descubiertos.contains(&c.desde))
            .map(|c| (c.id, c.ojos, c.desde))
            .collect();
        for (id, ojos, desde) in caminos {
            match ojos {
                Ojos::Aventurero => {
                    if tirar(Dato::FormaDeEntrar(id), 0)?.logrado {
                        self.contar_de_oidas(desde);
                    }
                }
                Ojos::Especial if conoce => {
                    if tirar(Dato::EntradaEspecial(id), 0)?.logrado {
                        self.contar_de_oidas(desde);
                        self.caminos_adelantados.insert(id);
                    }
                }
                Ojos::Especial => {}
            }
        }
        if !self.civilizado
            && tirar(Dato::Objetivo, 0)?.logrado
            && let Some(e) = self.lugar_del_objetivo().and_then(|p| self.espacio_en(p))
        {
            self.contar_de_oidas(e);
        }
        // Lo que se ve desde lo conocido: (guardia, dónde mira ahora, su
        // rutina, si es un puesto fijo afuera del recinto).
        let apostados: Vec<(IdFicha, PasoVigia, Vec<PasoVigia>, bool)> = self
            .vigias
            .iter()
            .filter_map(|(id, v)| {
                let g = self.ficha(*id)?;
                let espacio = self.espacio_en(g.posicion)?;
                let afuera = !self.contexto.recinto.contains(&espacio);
                let visto = self.espacios_descubiertos.contains(&espacio);
                let ahora = PasoVigia {
                    en: g.posicion,
                    mirada: v.mirada,
                };
                (visto || afuera).then(|| {
                    (
                        *id,
                        ahora,
                        v.rutina().to_vec(),
                        afuera && v.rutina().len() == 1,
                    )
                })
            })
            .collect();
        if self.civilizado {
            if tirar(Dato::Guardias, 0)?.logrado {
                let ahora = apostados
                    .iter()
                    .map(|(id, a, ..)| (*id, vec![*a]))
                    .collect();
                self.anotar_vigilancia(ahora);
                if tirar(Dato::Rondas, 0)?.logrado {
                    let rondas = apostados
                        .iter()
                        .map(|(id, _, r, _)| (*id, r.clone()))
                        .collect();
                    self.anotar_vigilancia(rondas);
                }
            }
        } else if tirar(Dato::Vigias, 0)?.logrado {
            let fijos = apostados
                .iter()
                .filter(|(.., fijo_afuera)| *fijo_afuera)
                .map(|(id, a, ..)| (*id, vec![*a]))
                .collect();
            self.anotar_vigilancia(fijos);
        }
        // Las puertas con llave de los caminos que el grupo conoce: el
        // ladrón.
        if ladron {
            let puertas: Vec<ElementoLocal> = self
                .elementos
                .iter()
                .filter(|e| {
                    matches!(
                        e.clase,
                        ClaseElemento::PuertaManual {
                            cerradura: Some(_),
                            ..
                        }
                    ) && !self.memoria_elementos.contains_key(&e.id)
                        && self.caminos_conocidos().any(|c| {
                            c.casillas.iter().any(|q| {
                                q.x == e.posicion.x
                                    && q.y == e.posicion.y
                                    && q.z.abs_diff(e.posicion.z) < 2
                            })
                        })
                })
                .cloned()
                .collect();
            for p in puertas {
                if tirar(Dato::PuertaConLlave(p.id), 0)?.logrado {
                    self.memoria_elementos.insert(p.id, p);
                    self.contexto.revision_geometria += 1;
                }
            }
        }
        // Meter al grupo, en el campo: el dado queda para el requisito.
        let sin_alarma = if self.civilizado {
            Some(NivelArmadura::Pesada)
        } else {
            let t = tirar(Dato::MeterAlGrupo, -DIFICULTAD)?;
            NivelArmadura::TODOS
                .into_iter()
                .rev()
                .find(|&n| alcanza(t.dado, bono, integrantes, n))
        };
        let hora_propuesta = if previas.is_none()
            && Franja::de_hora(self.hora) != Franja::Noche
            && tirar(Dato::HoraMejor, 0)?.logrado
        {
            Some(HORA_DE_NOCHE)
        } else {
            None
        };
        // La tirada de meter al grupo no se cuenta como lograda o no: lo dice
        // el requisito.
        if let Some(t) = tiradas.iter_mut().find(|t| t.dato == Dato::MeterAlGrupo) {
            t.logrado = sin_alarma.is_some();
        }
        self.contexto.revision_conocimiento += 1;
        Ok(Some(Reconocimiento {
            espia,
            tiradas,
            sin_alarma,
            hora_propuesta,
        }))
    }
}
