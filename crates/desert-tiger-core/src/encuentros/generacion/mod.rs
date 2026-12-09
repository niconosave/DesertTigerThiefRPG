//! Generación de encuentros: la receta deja un plano, y el resto lo puebla,
//! lo arma y lo valida sin saber qué receta lo hizo (contrato 15).
mod colocacion;
mod plano;
mod recetas;

use super::vigilancia::Puesto;
use super::*;
use plano::{Plano, Punto};

/// Intentos de una receta antes de rendirse.
const INTENTOS_GENERACION: u8 = 8;

impl Encuentro {
    pub(super) fn construir(
        mundo: &Mundo,
        grupo: &[IdActor],
        objetivo: Option<IdActor>,
        defensores: &[IdActor],
        botin: Option<IdObjeto>,
        azar: &mut dyn FuenteAzar,
        escenario: Escenario,
    ) -> Result<Self, ErrorEncuentro> {
        let mut ultimo = ErrorEncuentro::from("sin receta válida");
        for _ in 0..INTENTOS_GENERACION {
            match Self::intentar(mundo, grupo, objetivo, defensores, botin, azar, escenario) {
                Ok(e) => return Ok(e),
                Err(error) => ultimo = error,
            }
        }
        Err(ErrorEncuentro::GeneracionAgotada {
            intentos: INTENTOS_GENERACION,
            ultimo: Box::new(ultimo),
        })
    }

    fn intentar(
        mundo: &Mundo,
        grupo: &[IdActor],
        objetivo: Option<IdActor>,
        defensores: &[IdActor],
        botin: Option<IdObjeto>,
        azar: &mut dyn FuenteAzar,
        escenario: Escenario,
    ) -> Result<Self, ErrorEncuentro> {
        if grupo.is_empty()
            || grupo.len() + defensores.len() + usize::from(objetivo.is_some()) > 32
            || objetivo.is_some_and(|o| grupo.contains(&o))
        {
            return Err("participantes inválidos".into());
        }
        let mut plano = recetas::legado::construir_legado(escenario, azar)?;
        let fichas =
            colocacion::colocar_legado(&mut plano, mundo, grupo, objetivo, defensores, escenario)?;
        let mut prioridad = (0..fichas.len()).collect::<Vec<_>>();
        for i in (1..prioridad.len()).rev() {
            let j = sortear(azar, i + 1)?;
            prioridad.swap(i, j);
        }
        let honor = plano.puntos.get(&Punto::Honor).copied();
        let objetivo = objetivo.map(|_| fichas[grupo.len()].id);
        let mut encuentro = Self::armar(
            mundo.ubicacion_grupo(),
            plano,
            fichas,
            prioridad,
            objetivo,
            escenario,
        );
        encuentro
            .validar_geometria()
            .map_err(ErrorEncuentro::Geometria)?;
        let mut prueba = encuentro.clone();
        for f in &mut prueba.fichas {
            f.salio = true;
        }
        let rutas = prueba.mapa_rutas_fisicas(0);
        if encuentro
            .fichas
            .iter()
            .any(|f| !rutas.contains_key(&f.posicion))
        {
            return Err("receta sin recorrido entre participantes".into());
        }
        encuentro.recordar_terreno();
        encuentro.registrar_direccion(false);
        if let Some(objeto) = botin {
            let posicion = honor.ok_or("receta sin lugar de honor")?;
            colocacion::colocar_botin(&mut encuentro, mundo, objeto, posicion)?;
        }
        Ok(encuentro)
    }

    /// Arma el encuentro con el plano y las fichas ya colocadas.
    fn armar(
        lugar: crate::IdLugar,
        plano: Plano,
        fichas: Vec<Ficha>,
        prioridad: Vec<usize>,
        objetivo: Option<IdFicha>,
        escenario: Escenario,
    ) -> Self {
        let proposito = if objetivo.is_some() {
            PropositoPlan::Atacar
        } else {
            PropositoPlan::Recuperar
        };
        // Sin guardias apostados, el grupo entra abiertamente; `apostar`
        // cambia a infiltración y vigilancia si los hay.
        let planes = vec![
            PlanLocal::inicial(
                IdPlan(0),
                TipoPlan::Asaltar,
                proposito,
                fichas.iter().filter(|f| f.aliado).map(|f| f.id).collect(),
            ),
            PlanLocal::inicial(
                IdPlan(2),
                TipoPlan::Defender,
                PropositoPlan::Atacar,
                fichas.iter().filter(|f| !f.aliado).map(|f| f.id).collect(),
            ),
        ];
        let descubierta = plano.conocidos.len() == plano.contexto.espacios.len();
        Self {
            lugar,
            botin: None,
            rescate: false,
            escenario,
            referencias: plano.referencias.into_iter().collect(),
            ancho: plano.ancho,
            alto: plano.alto,
            altura: plano.altura,
            celdas: plano.celdas,
            elementos: plano.elementos,
            contexto: plano.contexto,
            planes,
            interacciones_puerta: BTreeMap::new(),
            puertas_inicio: BTreeMap::new(),
            direcciones: BTreeMap::new(),
            rutas_decision: BTreeMap::new(),
            proximo_comportamiento: 0,
            limite_direccion: 128,
            transiciones_direccion: 0,
            comportamientos: BTreeMap::new(),
            memoria_planes: BTreeMap::new(),
            historial_direccion: vec![],
            objetivo,
            // Al atacar a alguien, él manda a los suyos.
            lider_defensores: objetivo,
            fichas,
            entrada: plano.entrada,
            pulso: 0,
            descubierta,
            espacios_descubiertos: plano.conocidos,
            memoria_terreno: BTreeMap::new(),
            memoria_elementos: BTreeMap::new(),
            sucesos: vec![],
            traza: vec![],
            alerta: BTreeSet::new(),
            movimientos: BTreeMap::new(),
            medicion: Default::default(),
            desenlace: None,
            capturas: BTreeMap::new(),
            resultado: None,
            decision_evacuacion: Vec::new(),
            oportunidad: None,
            sucesos_pendientes: Vec::new(),
            abandonados_confirmados: BTreeSet::new(),
            evacuados: BTreeMap::new(),
            prioridad,
            sin_progreso: 0,
            bloqueado: false,
            temple: BTreeMap::from([
                (true, EstadoTemple::default()),
                (false, EstadoTemple::default()),
            ]),
            rival_disperso: false,
            caida_reciente: BTreeSet::new(),
            vigias: BTreeMap::new(),
            alarma: false,
            enterados: BTreeSet::new(),
            vistas: None,
            ubicados: BTreeMap::new(),
            vigilancia_prevista: vec![],
        }
    }

    /// Encuentro sin fichas sobre un plano dibujado en una prueba.
    #[cfg(test)]
    pub(super) fn desde_plano_de_prueba(plano: Plano) -> Self {
        let lugar = crate::IdLugar::desde_posicion(0).expect("lugar de prueba");
        Self::armar(lugar, plano, vec![], vec![], None, Escenario::default())
    }

    /// Puestos de guardia del escenario, el del líder primero. Sin puestos
    /// no hay infiltración.
    pub(super) fn puestos_de_guardia(&self) -> Vec<Puesto> {
        let p = |x, y| Posicion { x, y, z: 1 };
        let fijo = |x, y, mirada| Puesto {
            puntos: vec![p(x, y)],
            mirada,
        };
        match self.escenario {
            Escenario::Palacio => vec![
                // Quien manda mira el arco desde el salón del tesoro.
                fijo(25, 9, (-1, 0)),
                // Un guardia cuida la puerta principal desde adentro.
                fijo(13, 9, (-1, 0)),
                // Otro recorre la sala intermedia de punta a punta.
                Puesto {
                    puntos: vec![p(17, 2), p(17, 14)],
                    mirada: (0, 1),
                },
            ],
            Escenario::Campamento => vec![
                // El jefe, junto al fuego, mira hacia el paso del sur.
                fijo(23, 10, (-1, 1)),
                // Un centinela va y viene vigilando el paso del norte.
                Puesto {
                    puntos: vec![p(22, 2), p(22, 8)],
                    mirada: (0, 1),
                },
                fijo(27, 11, (1, 0)),
                fijo(24, 3, (0, -1)),
            ],
            _ => vec![],
        }
    }
}
