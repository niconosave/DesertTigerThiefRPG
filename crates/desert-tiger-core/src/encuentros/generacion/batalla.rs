//! Una batalla que provoca un evento: dos bandos en las calles del lugar, ya
//! enfrentados. Del lado del grupo pelean también actores y guardias de la
//! ciudad; enfrente, un jefe con sus soldados. Se gana cuando cae el jefe o
//! no queda nadie que pelee por él: el campo es del grupo y nadie tiene que
//! salir por la entrada.
use super::recetas::barrio::Barrio;
use super::recetas::calles::Frente;
use super::*;
use crate::IdLugar;

/// Quiénes pelean.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Batalla {
    pub lugar: IdLugar,
    /// El grupo del jugador, con él primero.
    pub grupo: Vec<IdActor>,
    /// Los que se le suman y tienen nombre.
    pub aliados: Vec<IdActor>,
    /// Guardias de la ciudad, sin nombre, del lado del grupo.
    pub guardias: u8,
    /// El que manda enfrente.
    pub jefe: IdActor,
    /// Los que pelean con él y tienen nombre.
    pub otros: Vec<IdActor>,
    pub soldados: u8,
    /// Los que caen, si se pierde, mueren.
    pub a_muerte: bool,
    pub hora: u8,
}

impl Encuentro {
    pub fn batalla(
        mundo: &Mundo,
        clases: &Arc<ClasesPersonaje>,
        batalla: &Batalla,
        semilla_lugar: u64,
        azar: &mut dyn FuenteAzar,
    ) -> Result<Self, ErrorEncuentro> {
        let ambiente = tipo::ambientacion(mundo, batalla.lugar);
        let agua = ambiente.contains(&Ambiente::Muelle) || ambiente.contains(&Ambiente::Puerto);
        let receta = if tipo::civilizado(mundo, batalla.lugar) {
            let frente = if agua { Frente::Agua } else { Frente::Plaza };
            Receta::Calles(Barrio::Viejo, frente)
        } else {
            Receta::Descampado
        };
        let genericos =
            |clase, cuantos| (1..=cuantos).map(move |numero| Identidad::Generico { clase, numero });
        let de_su_lado = [batalla.grupo.clone(), batalla.aliados.clone()].concat();
        let pedido = Pedido {
            mundo,
            clases,
            grupo: &de_su_lado,
            mision: Mision::Matar(batalla.jefe),
            jefe: Some(batalla.jefe),
            defensores: batalla
                .otros
                .iter()
                .copied()
                .map(Identidad::Actor)
                .chain(genericos(ClaseGenerico::Soldado, batalla.soldados))
                .chain(genericos(ClaseGenerico::GuardiaCiudad, batalla.guardias))
                .collect(),
            escoltas: BTreeSet::new(),
            presentes: vec![],
            tipo: receta.tipo(),
            ambiente,
            receta,
            hora: batalla.hora,
            batalla: true,
        };
        let mut azar_lugar = AzarDerivado::nuevo(mezclar(semilla_lugar, 0x6261_7461));
        let mut e = Self::construir(&pedido, &mut azar_lugar, Some(azar))?;
        // Es una guerra: pelear acá no es un crimen contra quien gobierna.
        e.gobernante = None;
        e.desconfian.clear();
        e.batalla = Some(batalla.grupo.len());
        e.a_muerte = batalla.a_muerte;
        e.abrir_combate();
        e.recordar_terreno();
        e.registrar_direccion(false);
        Ok(e)
    }

    /// Cayó el jefe de enfrente, o ya no queda quien pelee por él.
    pub(crate) fn batalla_ganada(&self) -> bool {
        self.batalla.is_some()
            && (self
                .indice_objetivo()
                .is_some_and(|i| self.fichas[i].golpes >= 2)
                || !self.fichas.iter().any(|f| !f.aliado && f.sigue_en_pie()))
    }
}
