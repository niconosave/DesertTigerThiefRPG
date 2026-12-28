//! Las opciones del grupo y las partes del globo del plan (contrato 21, §5).
use super::*;

/// Cómo va el grupo (§5.1).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Como {
    /// El camino básico: no se elige, es lo que pasa si nadie propone otra
    /// cosa.
    #[default]
    Basico,
    /// Ir escondido: como ladrón, o como asesino si vinieron a matar.
    Escondido,
    Retirarse,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum OpcionArmadura {
    #[default]
    ComoSiempre,
    Pesada,
    Ligera,
    Ninguna,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum OpcionArmas {
    #[default]
    ComoSiempre,
    Livianas,
    Grandes,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum OpcionMazas {
    #[default]
    DeSiempre,
    Mazas,
    Hachas,
}

/// Lo que eligió el jugador en el globo. Por defecto, todo como siempre.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Eleccion {
    pub como: Como,
    /// Por dónde, si van escondidos.
    pub camino: Option<IdCamino>,
    pub armadura: OpcionArmadura,
    pub armas: OpcionArmas,
    pub mazas: OpcionMazas,
}

/// Las partes del globo (§5.2).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Parte {
    Como,
    PorDonde,
    Armadura,
    Armas,
    Mazas,
}

/// Lo que se le ofrece al jugador.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Opciones {
    /// Quién propone ir escondido, si alguien lo propone.
    pub escondido: Option<IdFicha>,
    /// Quién propone mandarse sin plan, si alguien lo propone.
    pub sin_plan: Option<IdFicha>,
    pub armaduras: Vec<OpcionArmadura>,
    pub armas: Vec<OpcionArmas>,
    pub mazas: Vec<OpcionMazas>,
    pub caminos: Vec<IdCamino>,
}

impl Opciones {
    /// Las opciones de una parte con lo elegido hasta ahora.
    pub fn como(&self) -> Vec<Como> {
        let mut v = vec![Como::Basico];
        if self.escondido.is_some() {
            v.push(Como::Escondido);
        }
        v.push(Como::Retirarse);
        v
    }
    /// Las partes que aparecen con esta elección: una que deja de tener
    /// sentido sale, y vuelve si cambia lo que la pedía.
    pub fn partes(&self, eleccion: &Eleccion) -> Vec<Parte> {
        let mut v = vec![Parte::Como];
        if eleccion.como == Como::Retirarse {
            return v;
        }
        if eleccion.como == Como::Escondido && self.caminos.len() > 1 {
            v.push(Parte::PorDonde);
        }
        if self.armaduras.len() > 1 {
            v.push(Parte::Armadura);
        }
        if self.armas.len() > 1 {
            v.push(Parte::Armas);
        }
        if self.mazas.len() > 1 {
            v.push(Parte::Mazas);
        }
        v
    }
}

impl Encuentro {
    fn integrantes(&self) -> impl Iterator<Item = &Ficha> {
        self.fichas
            .iter()
            .filter(|f| f.aliado && !f.cautivo && f.puede_actuar())
    }
    /// Si alguien del grupo cambia algo con esta elección.
    fn cambia_algo(&self, eleccion: &Eleccion) -> bool {
        self.integrantes()
            .any(|f| self.equipo_elegido(f, eleccion) != f.equipo)
    }
    /// La armadura más pesada del grupo con esta elección.
    pub fn nivel_armadura(&self, eleccion: &Eleccion) -> NivelArmadura {
        self.integrantes()
            .map(|f| NivelArmadura::de(self.equipo_elegido(f, eleccion).armadura))
            .max()
            .unwrap_or(NivelArmadura::Ninguna)
    }
    /// Lo que se ofrece después del reconocimiento (§5), con la armadura
    /// más pesada con la que el grupo llega sin que lo vean (`None`: con la
    /// alarma dada).
    pub fn opciones(&self, sin_alarma: Option<NivelArmadura>) -> Opciones {
        let pasó = sin_alarma.is_some();
        let escondido = self
            .integrantes()
            .find(|f| f.personalidad.cauto || self.conoce_el_lugar(f))
            .filter(|_| pasó)
            .map(|f| f.id);
        let sin_plan = self
            .integrantes()
            .find(|f| f.personalidad.agresivo)
            .map(|f| f.id);
        let base = Eleccion::default();
        let cumple = |e: &Eleccion| sin_alarma.is_none_or(|n| self.nivel_armadura(e) <= n);
        let armaduras = [
            OpcionArmadura::ComoSiempre,
            OpcionArmadura::Pesada,
            OpcionArmadura::Ligera,
            OpcionArmadura::Ninguna,
        ]
        .into_iter()
        .filter(|&a| {
            let e = Eleccion {
                armadura: a,
                ..base
            };
            cumple(&e) && (a == OpcionArmadura::ComoSiempre || self.cambia_algo(&e))
        })
        .collect::<Vec<_>>();
        let armas = [
            OpcionArmas::ComoSiempre,
            OpcionArmas::Livianas,
            OpcionArmas::Grandes,
        ]
        .into_iter()
        .filter(|&a| {
            a == OpcionArmas::ComoSiempre || self.cambia_algo(&Eleccion { armas: a, ..base })
        })
        .collect();
        let mazas = [
            OpcionMazas::DeSiempre,
            OpcionMazas::Mazas,
            OpcionMazas::Hachas,
        ]
        .into_iter()
        .filter(|&m| {
            m == OpcionMazas::DeSiempre || self.cambia_algo(&Eleccion { mazas: m, ..base })
        })
        .collect();
        Opciones {
            escondido,
            sin_plan,
            armaduras,
            armas,
            mazas,
            caminos: self.caminos_conocidos().map(|c| c.id).collect(),
        }
    }
}
