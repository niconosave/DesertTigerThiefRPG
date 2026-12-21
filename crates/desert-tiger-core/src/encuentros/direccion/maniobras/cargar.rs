//! Cargar: ubicarse para la carrera sobre las aperturas del rival (la
//! carrera y el choque, en `direccion/carrera.rs`).
use super::*;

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
        let evaluador = Evaluador::nuevo(self, aliado);
        // Una carga solo tiene sentido si alguien llega pronto al contacto;
        // ordenada desde más lejos, la orden espera mientras se acercan.
        let orden = aliado && plan.tiene(Consigna::Cargar);
        evaluador
            .llegada_al_contacto(disponibles)
            .filter(|t| *t <= ALCANCE_CARGA)
            .ok_or(format!("nadie llega al contacto en {ALCANCE_CARGA} pulsos"))?;
        let propios = self.capaces_de(aliado);
        let n_rivales = u8::try_from(rivales.len()).unwrap_or(u8::MAX);
        let motivo = if orden {
            MotivoComportamiento::Orden
        } else if let Some(&blanco) = aperturas.values().next() {
            MotivoComportamiento::Apertura { blanco }
        } else if propios > n_rivales {
            MotivoComportamiento::Superioridad {
                propios,
                rivales: n_rivales,
            }
        } else if self.contracarga_conviene(aliado, disponibles, mapa) {
            MotivoComportamiento::Contracarga {
                propios,
                rivales: n_rivales,
            }
        } else {
            return Err(format!(
                "sin apertura ni superioridad ({propios} contra {n_rivales})"
            ));
        };
        // Primero se ubican: cada uno va a un lugar desde donde su carrera
        // alcance; se lanzan juntos (`seguir_carga`).
        let ubicacion = self.ubicacion(aliado, &evaluador, disponibles);
        if ubicacion.is_empty() {
            return Err("nadie tiene desde dónde atacar".into());
        }
        let papeles = ubicacion
            .into_iter()
            .map(|(f, (puesto, listo))| {
                (
                    f,
                    Papel::Ubicarse {
                        blanco: puesto.blanco,
                        listo,
                    },
                )
            })
            .collect();
        Ok(Propuesta {
            tipo: TipoComportamiento::Cargar,
            motivo,
            papeles,
            // La carga no se agota: termina en su choque (`direccion/carrera.rs`).
            combustible: COMBUSTIBLE_CARGA,
            frente: None,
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
        evaluador.ubicar_ataque(actores, foco, |f| {
            self.direccion.movimientos.get(&f).map(|m| m.destino)
        })
    }
}
