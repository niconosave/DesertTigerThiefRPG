//! Vigilar: cada guardia sostiene su puesto o su ronda e investiga los ruidos
//! que oye (`vigilancia`). Quien descubre al grupo, o se entera por el grito
//! de un compañero, reacciona por su cuenta: si nadie lo oiría gritar, va a
//! avisar al más cercano al que sabe llegar; si no, pelea. La banda defiende en conjunto recién cuando todos
//! saben del grupo: hasta entonces, la sorpresa juega para los intrusos.
use super::super::combate::Decision;
use super::super::*;
use super::Cambio;

impl Encuentro {
    pub(super) fn decidir_vigilar(&self, disponibles: &[IdFicha]) -> Decision {
        let sin_enterarse = self.por_avisar();
        Decision {
            tipo: TipoComportamiento::Vigilar,
            papeles: disponibles
                .iter()
                .map(|&id| (id, self.papel_de_guardia(id, &sin_enterarse)))
                .collect(),
            inicio: None,
            efectos: vec![],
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
        let Some(i) = self.indice_de(id) else {
            return Papel::Espera;
        };
        let f = &self.fichas[i];
        // La guardia de la ciudad no va a avisar: va a la pelea.
        if f.de_la_ciudad() {
            return Papel::Combatiente;
        }
        // Si quedan compañeros sin avisar y ninguno lo oiría, va hacia el
        // más cercano al que sabe llegar hasta que lo oiga. Si no sabe
        // llegar a ninguno, pelea.
        if !sin_enterarse.is_empty() && self.al_alcance_del_grito(f.posicion).is_empty() {
            let rutas = self.mapa_rutas(i);
            let cercano = sin_enterarse
                .iter()
                .filter_map(|c| {
                    let destino = self.ficha(*c)?.posicion;
                    rutas
                        .iter()
                        .filter(|(p, _)| self.contacto(**p, destino))
                        .map(|(_, (coste, _))| (*coste, *c))
                        .min()
                })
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
        (self.alarma && self.por_avisar().is_empty()).then_some(Cambio {
            hacia: TipoPlan::Defender,
            motivo: MotivoCambioPlan::TodosAvisados,
            consignas: vec![],
            ofrecido: None,
        })
    }
}
