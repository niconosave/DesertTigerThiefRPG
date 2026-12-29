//! Cargar: ubicarse para la carrera sobre las aperturas del rival (la
//! carrera y el choque, en `direccion/carrera.rs`).
use super::*;
use crate::encuentros::direccion::planes::ATAQUES_MAXIMOS;
use crate::encuentros::direccion::postura::Respuesta;

/// Incentivo a favor de cargar (diseño 4.9), en milésimos de herida: un
/// décimo de herida, menos que un paso de camino. Sin él, dos bandos parejos
/// no cargan nunca.
const ARROJO: i64 = 100;

/// Las cuentas de si cargar (diseño 4.9), para un bando.
pub(in crate::encuentros) struct CuentasCarga {
    /// Por qué no hace falta pelear, si no hace falta.
    pub sin_necesidad: Option<&'static str>,
    /// Lo que rinde la carga simulada, cuando todos tocan al enemigo.
    pub linea_final: Option<i64>,
    /// Lo que rinde esperar en un paso angosto que el rival necesita
    /// cruzar, si el rival está alertado.
    pub paso: Option<i64>,
}

impl CuentasCarga {
    /// Cargan si hace falta pelear, la línea final con el incentivo da más
    /// de 0 y no rinde más resistir en el paso.
    pub(in crate::encuentros) fn cargar(&self) -> bool {
        self.sin_necesidad.is_none()
            && self
                .linea_final
                .is_some_and(|l| l + ARROJO > 0 && self.paso.is_none_or(|p| l + ARROJO > p))
    }
    /// Las cuentas, para el registro.
    pub(in crate::encuentros) fn texto(&self) -> String {
        if let Some(razon) = self.sin_necesidad {
            return format!("no hace falta pelear: {razon}");
        }
        let linea = self
            .linea_final
            .map_or("sin línea final".into(), |l| format!("línea final {l}"));
        match self.paso {
            Some(p) => format!("{linea}, paso {p}, arrojo {ARROJO}"),
            None => format!("{linea}, arrojo {ARROJO}"),
        }
    }
}

impl Encuentro {
    pub(in crate::encuentros) fn conviene_cargar(
        &self,
        plan: &PlanLocal,
        disponibles: &[IdFicha],
        mapa: &MapaPeligro,
    ) -> Result<Propuesta, String> {
        let _perfil = crate::perfil::medir("conviene_cargar");
        let aliado = Self::bando_del_plan(plan);
        let rivales: Vec<IdFicha> = self
            .rivales_observados(aliado)
            .iter()
            .map(|r| r.id)
            .collect();
        if rivales.is_empty() {
            return Err("sin rivales a la vista".into());
        }
        let aperturas = Self::aperturas(disponibles, &rivales, mapa);
        let orden = aliado && plan.tiene(Consigna::Cargar);
        let propios = self.capaces_de(aliado);
        let n_rivales = u8::try_from(rivales.len()).unwrap_or(u8::MAX);
        // Sin orden ni carga rival que contestar, decide la cuenta (4.9); los
        // motivos quedan como la explicación de lo que pesó.
        let contracarga = !orden && self.contracarga_conviene(aliado, disponibles);
        let linea = if orden || contracarga {
            None
        } else {
            let cuentas = self.cuentas_de_carga(plan, disponibles);
            if !cuentas.cargar() {
                return Err(cuentas.texto());
            }
            cuentas.linea_final
        };
        let motivo = if orden {
            MotivoComportamiento::Orden
        } else if contracarga {
            MotivoComportamiento::Contracarga {
                propios,
                rivales: n_rivales,
            }
        } else if let Some(&blanco) = aperturas.values().next() {
            MotivoComportamiento::Apertura { blanco }
        } else if propios > n_rivales {
            MotivoComportamiento::Superioridad {
                propios,
                rivales: n_rivales,
            }
        } else {
            MotivoComportamiento::LineaFinal {
                valor: linea.unwrap_or(0),
            }
        };
        // Primero se arriman (4.12): la línea al borde de la carrera. Lo
        // elegido se conserva: el de la carga vigente o el que trae el plan
        // desde el arrime escondido.
        let atacan = self.acometen(aliado, disponibles);
        let anterior = self
            .combate_vigente(aliado)
            .filter(|b| b.tipo == TipoComportamiento::Cargar)
            .and_then(|b| Self::arrime_de_papeles(&b.papeles))
            .or_else(|| plan.arrime.clone())
            .map(|a| Arrime {
                escondido: false,
                ..a
            });
        let blancos = self.blancos_del_arrime(aliado, &atacan, &aperturas);
        let arrime = self
            .arrime(aliado, &atacan, &blancos, anterior.as_ref(), false)
            .ok_or("nadie tiene desde dónde atacar")?;
        let papeles = Self::papeles_del_arrime(&arrime);
        Ok(Propuesta {
            tipo: TipoComportamiento::Cargar,
            motivo,
            papeles,
            // La carga no se agota: termina en su choque (`direccion/carrera.rs`).
            combustible: COMBUSTIBLE_CARGA,
            frente: None,
        })
    }
    /// Contra quién se arrima la carga, del primero al último: los aislados
    /// (las aperturas) y después los rivales a la vista, del más cercano al
    /// más lejano.
    pub(in crate::encuentros) fn blancos_del_arrime(
        &self,
        aliado: bool,
        atacan: &[IdFicha],
        aperturas: &BTreeMap<IdFicha, IdFicha>,
    ) -> Vec<IdFicha> {
        let propias: Vec<Posicion> = atacan
            .iter()
            .filter_map(|id| self.ficha(*id).map(|f| f.posicion))
            .collect();
        let mut rivales: Vec<(bool, u16, IdFicha)> = self
            .rivales_observados(aliado)
            .iter()
            .filter(|r| r.pelea())
            .filter_map(|r| {
                let d = propias.iter().map(|p| distancia(*p, r.posicion)).min()?;
                Some((!aperturas.values().any(|b| *b == r.id), d, r.id))
            })
            .collect();
        rivales.sort();
        rivales.into_iter().map(|(.., id)| id).collect()
    }

    /// Si cargar (diseño 4.9): si hace falta pelear, cuánto rinde la línea
    /// final y, si el rival está alertado, cuánto rinde esperarlo en un paso
    /// angosto que necesita cruzar.
    pub(in crate::encuentros) fn cuentas_de_carga(
        &self,
        plan: &PlanLocal,
        disponibles: &[IdFicha],
    ) -> CuentasCarga {
        let _perfil = crate::perfil::medir("cuentas_de_carga");
        let aliado = Self::bando_del_plan(plan);
        let sin_necesidad = self.sin_necesidad_de_pelear(plan);
        if sin_necesidad.is_some() {
            return CuentasCarga {
                sin_necesidad,
                linea_final: None,
                paso: None,
            };
        }
        let evaluador = Evaluador::nuevo(self, aliado);
        // La misma carga que se correría, simulada (diseño 4.10, punto 4).
        let linea_final = evaluador
            .simular_nuestra_carga(&self.acometen(aliado, disponibles), Respuesta::Quieto, None)
            .map(|s| s.valor);
        let paso = if self.en_alerta(!aliado) {
            self.recibir_en_formacion(aliado, disponibles)
                .filter(|(f, _)| f.paso.is_some())
                .filter(|(f, _)| self.paso_en_su_camino(aliado, &f.casillas))
                .map(|(_, valor)| valor)
        } else {
            None
        };
        CuentasCarga {
            sin_necesidad,
            linea_final,
            paso,
        }
    }

    /// Por qué no hace falta pelear, si no hace falta. Quien ataca no pelea
    /// si tiene un camino a lo suyo con un ataque de oportunidad como mucho
    /// (7.4), salvo que vengan a matar a alguien que otros cuidan; quien ya
    /// lo tiene, se va. Quien defiende pelea si, esperando, el rival lo logra.
    pub(in crate::encuentros) fn sin_necesidad_de_pelear(
        &self,
        plan: &PlanLocal,
    ) -> Option<&'static str> {
        let aliado = Self::bando_del_plan(plan);
        let lo_tienen = self.protegido().is_some();
        if !aliado {
            return (!lo_tienen && !self.camino_libre_al_objetivo())
                .then_some("el rival no llega a lo suyo");
        }
        if plan.tiene(Consigna::AbrirsePaso) {
            return None;
        }
        if lo_tienen {
            return Some("ya lo tienen: se van");
        }
        if !self.objetivo_conocido() || (self.mision_de_matar() && self.objetivo_custodiado()) {
            return None;
        }
        self.camino_libre_al_objetivo()
            .then_some("hay un camino al objetivo")
    }

    /// Si alguno del grupo llega a lo que vino a buscar con un ataque de
    /// oportunidad como mucho.
    fn camino_libre_al_objetivo(&self) -> bool {
        self.fichas.iter().enumerate().any(|(i, f)| {
            f.aliado
                && f.pelea()
                && !f.cautivo
                && self
                    .camino_al_objetivo(i)
                    .is_some_and(|c| c.0 <= ATAQUES_MAXIMOS)
        })
    }

    /// Si a quien vinieron a matar lo cuida otro: un rival que pelea, pegado.
    fn objetivo_custodiado(&self) -> bool {
        let Some(j) = self.indice_objetivo() else {
            return false;
        };
        let objetivo = &self.fichas[j];
        self.fichas.iter().any(|f| {
            f.id != objetivo.id
                && f.aliado == objetivo.aliado
                && f.pelea()
                && self.contacto(f.posicion, objetivo.posicion)
        })
    }

    /// Si la línea en `casillas` cierra el camino del rival a lo suyo: a lo
    /// que el grupo vino a buscar, o al resguardado del grupo.
    fn paso_en_su_camino(&self, aliado: bool, casillas: &BTreeMap<IdFicha, Posicion>) -> bool {
        let meta = if aliado {
            self.resguardado(true)
                .and_then(|f| self.ficha(f))
                .map(|f| f.posicion)
        } else if self.protegido().is_none() {
            self.lugar_del_objetivo()
        } else {
            None
        };
        let Some(meta) = meta else {
            return false;
        };
        let cerradas: BTreeSet<Posicion> = casillas.values().copied().collect();
        let rivales: Vec<usize> = (0..self.fichas.len())
            .filter(|&i| {
                let f = &self.fichas[i];
                f.aliado != aliado && f.pelea() && f.puede_actuar()
            })
            .collect();
        !rivales.is_empty()
            && rivales.iter().all(|&i| {
                self.ruta_hacia_con(
                    i,
                    |q| (!cerradas.contains(&q)).then_some(0),
                    |q| self.contacto(q, meta),
                )
                .is_none()
            })
    }

    /// Para cada uno, el rival al que llega antes que su apoyo, si lo hay.
    pub(in crate::encuentros) fn aperturas(
        disponibles: &[IdFicha],
        rivales: &[IdFicha],
        mapa: &MapaPeligro,
    ) -> BTreeMap<IdFicha, IdFicha> {
        disponibles
            .iter()
            .filter_map(|&f| {
                rivales
                    .iter()
                    .filter_map(|&r| {
                        let q = mapa.apertura(f, r)?;
                        Some((mapa.llegada_propia(f, q)?, r))
                    })
                    .min()
                    .map(|(_, r)| (f, r))
            })
            .collect()
    }
    /// Papeles de quienes entran al contacto, con impulso: cada uno contra el
    /// rival de su puesto. Los puestos se vuelven a elegir cada pulso, en el
    /// reparto (`Encuentro::puestos_de_ataque`).
    pub(in crate::encuentros) fn papeles_de_ataque(
        &self,
        evaluador: &Evaluador,
        actores: &[IdFicha],
    ) -> Result<BTreeMap<IdFicha, Papel>, String> {
        let puestos = self.puestos_de_ataque(evaluador, actores, None);
        actores
            .iter()
            .map(|f| {
                let blanco = puestos
                    .get(f)
                    .ok_or("sin casilla de ataque para un participante")?
                    .blanco;
                Ok((
                    *f,
                    Papel::Carga {
                        blanco,
                        impulso: true,
                    },
                ))
            })
            .collect()
    }
    /// Dónde ataca cada uno este pulso (ver `postura/choque.rs`), partiendo
    /// de adonde iban.
    pub(in crate::encuentros) fn puestos_de_ataque(
        &self,
        evaluador: &Evaluador,
        actores: &[IdFicha],
        foco: Option<IdFicha>,
    ) -> BTreeMap<IdFicha, Puesto> {
        // Quien se queda tirando no busca puesto: tira desde su lugar
        // (contrato 23, §9.1).
        let actores: Vec<IdFicha> = actores
            .iter()
            .copied()
            .filter(|f| !self.indice_de(*f).is_some_and(|i| self.se_queda_tirando(i)))
            .collect();
        evaluador.ubicar_ataque(&actores, foco, |f| {
            self.direccion.movimientos.get(&f).map(|m| m.destino)
        })
    }
}
