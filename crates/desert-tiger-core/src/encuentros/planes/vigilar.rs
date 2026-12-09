//! Vigilar: cada guardia sostiene su puesto o su ronda e investiga los ruidos
//! que oye (`vigilancia`). Quien descubre al grupo, o se entera por el grito
//! de un compañero, reacciona por su cuenta: si nadie lo oiría gritar, va a
//! avisar; si no, pelea. La banda defiende en conjunto recién cuando todos
//! saben del grupo: hasta entonces, la sorpresa juega para los intrusos.
use super::super::combate::Decision;
use super::super::*;
use super::Cambio;

impl Encuentro {
    pub(super) fn decidir_vigilar(&self, disponibles: &[IdFicha]) -> Decision {
        let sin_enterarse = self.sin_enterarse();
        Decision {
            tipo: TipoComportamiento::Vigilar,
            papeles: disponibles
                .iter()
                .map(|&id| (id, self.papel_de_guardia(id, &sin_enterarse)))
                .collect(),
            inicio: None,
        }
    }
    /// Lo que hace cada guardia según lo que sabe.
    fn papel_de_guardia(&self, id: IdFicha, sin_enterarse: &[IdFicha]) -> Papel {
        if !self.enterado(id) {
            return if self.vigia(id).is_some() {
                Papel::Vigia
            } else {
                Papel::Espera
            };
        }
        let Some(f) = self.ficha(id) else {
            return Papel::Espera;
        };
        // Si quedan compañeros sin avisar y ninguno lo oiría, va hacia el
        // más cercano hasta que lo oiga.
        if !sin_enterarse.is_empty() && self.al_alcance_del_grito(f.posicion).is_empty() {
            let cercano = sin_enterarse
                .iter()
                .filter_map(|c| Some((distancia(f.posicion, self.ficha(*c)?.posicion), *c)))
                .min()
                .map(|(_, c)| c);
            if let Some(c) = cercano {
                return Papel::Avisar(c);
            }
        }
        Papel::Combatiente
    }
    /// Con todos enterados, la banda deja la vigilancia y defiende junta.
    pub(super) fn cambio_vigilar(&self) -> Option<Cambio> {
        (self.alarma && self.sin_enterarse().is_empty()).then_some(Cambio {
            hacia: TipoPlan::Defender,
            motivo: MotivoCambioPlan::TodosAvisados,
            consignas: vec![],
            ofrecido: None,
        })
    }
}
