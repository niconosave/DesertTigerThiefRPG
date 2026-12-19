//! Pelear: los trabados golpean y los libres van a las casillas de ataque.
use super::*;

impl Encuentro {
    /// Pelear: alguien ya está trabado con un rival. Formar una línea o
    /// reunirse para cargar obligaría a soltarse y comerse las reacciones,
    /// así que se sigue peleando: el trabado golpea al rival a mano que más
    /// rinde (`golpe_de_pelea`) y el libre va a la casilla de ataque que más
    /// rinde (`casilla_de_pelea`).
    pub(in crate::encuentros) fn conviene_pelear(
        &self,
        plan: &PlanLocal,
        disponibles: &[IdFicha],
        _mapa: &MapaPeligro,
    ) -> Result<Propuesta, String> {
        let aliado = Self::bando_del_plan(plan);
        // La pelea empieza cuando alguien queda trabado y sigue mientras el
        // rival esté a un paso: un empujón que los separa no la termina.
        let sigue = self
            .instancia_vigente(plan.id)
            .is_some_and(|v| v.tipo == TipoComportamiento::Pelear)
            && disponibles.iter().any(|&f| self.a_un_paso(f));
        if !sigue && !disponibles.iter().any(|&f| self.trabado(f)) {
            return Err("nadie está trabado".into());
        }
        // Una carga o una línea que ya chocó es su propia pelea: termina con
        // su desenlace.
        if let Some(v) = self
            .instancia_vigente(plan.id)
            .filter(|v| v.tipo != TipoComportamiento::Pelear && v.tipo.es_combate())
            .filter(|v| v.fase == FaseComportamiento::Choque)
        {
            return Err(format!("ya chocan en {:?}", v.tipo));
        }
        let propios = self.capaces_de(aliado);
        let rivales = u8::try_from(self.rivales_observados(aliado).len()).unwrap_or(u8::MAX);
        Ok(Propuesta {
            tipo: TipoComportamiento::Pelear,
            motivo: MotivoComportamiento::Trabados { propios, rivales },
            papeles: disponibles.iter().map(|&f| (f, Papel::Pelea)).collect(),
            combustible: COMBUSTIBLE_PELEA,
            frente: None,
        })
    }
    /// Si la ficha tiene a un paso del contacto a un rival que ya pelea.
    pub(in crate::encuentros) fn a_un_paso(&self, id: IdFicha) -> bool {
        self.ficha(id).is_some_and(|f| {
            f.pelea()
                && self.fichas.iter().any(|r| {
                    r.aliado != f.aliado
                        && r.pelea()
                        && self.peleando(r)
                        && distancia(f.posicion, r.posicion) <= 2
                })
        })
    }
    /// Golpe de quien está trabado: al rival a mano más herido; entre iguales,
    /// al que más de los nuestros tiene encima y menos de los suyos al lado.
    pub(in crate::encuentros) fn golpe_de_pelea(&self, i: usize) -> Option<Intento> {
        self.atacar_en_contacto(i)?;
        let f = &self.fichas[i];
        self.fichas
            .iter()
            .enumerate()
            .filter(|(_, r)| {
                r.aliado != f.aliado && r.pelea() && self.contacto(f.posicion, r.posicion)
            })
            .min_by_key(|(j, r)| {
                (
                    Reverse(r.golpes),
                    Reverse(self.rivales_en_contacto(r)),
                    self.propios_en_contacto(r),
                    *j,
                )
            })
            .map(|(j, _)| Intento::Atacar(j))
    }
}
