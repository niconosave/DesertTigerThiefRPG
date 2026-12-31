//! Generación de encuentros: la receta deja un plano, y el resto lo puebla,
//! lo arma y lo valida sin saber qué receta lo hizo (contrato 15).
mod amueblar;
pub(crate) mod analisis;
mod batalla;
mod colocacion;
mod de_prueba;
mod forzado;
pub(crate) mod horario;
pub mod mision;
mod participantes;
mod plano;
#[cfg(test)]
mod pruebas;
mod recetas;
pub mod tipo;
mod vocabulario;

use super::*;
use crate::azar::{AzarDerivado, mezclar};
pub(crate) use amueblar::Uso;
pub use batalla::Batalla;
pub use de_prueba::{CombateDePrueba, Inicio, combates_de_prueba, combates_extra_de_prueba};
pub use forzado::{EscenarioForzado, escenarios_de_desarrollo};
pub use mision::{
    Franja, HORA_DE_LLEGADA, Mision, SituacionMision, misiones_posibles, responsable,
};
use plano::{Plano, Punto};
use recetas::Receta;
#[cfg(test)]
pub(crate) use recetas::barrio::Barrio;
#[cfg(test)]
pub(crate) use recetas::calles::Frente;
#[cfg(test)]
pub(crate) use recetas::{MapaPrueba, Receta as RecetaDePrueba};
use std::sync::Arc;
pub use tipo::{Ambiente, Asentamiento, Terreno, TipoEscenario, ambientacion, deducir_tipo};
pub use vocabulario::claves_de_caracteristicas;

/// Intentos de una receta antes de rendirse.
const INTENTOS_GENERACION: u8 = 8;

/// Todo lo que la cadena necesita saber antes de construir.
struct Pedido<'a> {
    mundo: &'a Mundo,
    /// Las clases de personaje: dan el equipo de cada uno.
    clases: &'a Arc<ClasesPersonaje>,
    grupo: &'a [IdActor],
    mision: Mision,
    /// Quien manda a los defensores, si está.
    jefe: Option<IdActor>,
    /// Los que pelean además del objetivo: actores y guardias genéricos.
    defensores: Vec<Identidad>,
    /// La guardia personal del jefe, entre los defensores.
    escoltas: BTreeSet<IdActor>,
    /// Los que estaban y no pelean: los sirvientes.
    presentes: Vec<Identidad>,
    tipo: TipoEscenario,
    ambiente: BTreeSet<Ambiente>,
    receta: Receta,
    /// La hora del encuentro (contrato 15, 4.17).
    hora: u8,
    /// Los guardias de la ciudad pelean del lado del grupo, y nadie está de
    /// paso.
    batalla: bool,
}

/// La defensa del campamento la elige quien lo manda: si es estratega, hizo
/// cavar alrededor; si no, acamparon en un lugar elevado (diseño, 4.2).
fn defensa(mundo: &Mundo, situacion: &SituacionMision) -> recetas::campamento::Defensa {
    let estratega = mision::responsable(mundo, situacion)
        .and_then(|a| mundo.actor(a))
        .is_some_and(|a| a.caracteristicas().any(|c| c.como_str() == "estratega"));
    if estratega {
        recetas::campamento::Defensa::Cavada
    } else {
        recetas::campamento::Defensa::Elevada
    }
}

/// El blanco de la misión es gente del mar y el lugar tiene dónde amarrar.
fn del_mar_con_amarre(mundo: &Mundo, situacion: &SituacionMision) -> bool {
    let blanco = match situacion.mision {
        Mision::Matar(a) | Mision::Rescatar(a) => mundo.actor(a),
        _ => None,
    };
    let del_mar = blanco.is_some_and(|a| {
        a.caracteristicas()
            .any(|c| vocabulario::GENTE_DEL_MAR.contains(&c.como_str()))
    });
    del_mar && recetas::calles::Amarre::de(&tipo::ambientacion(mundo, situacion.lugar)).amarra()
}

/// Qué barrio de la ciudad toca: primero lo que el lugar tiene, después a
/// quién se ataca (diseño, 4.1, «Primero el lugar»). El nuevo solo existe en
/// una `ciudad`; la gente del mar vive junto al amarre, en el viejo, aunque
/// tenga dinero. Las reglas van en orden: gana la primera que se cumple.
fn barrio(mundo: &Mundo, situacion: &SituacionMision) -> recetas::barrio::Barrio {
    use participantes::Fortuna;
    use recetas::barrio::Barrio;
    let ciudad = tipo::ambientacion(mundo, situacion.lugar).contains(&Ambiente::Ciudad);
    let fortuna = mision::responsable(mundo, situacion)
        .map_or(Fortuna::Ninguna, |r| participantes::fortuna(mundo, r));
    let reglas: &[(bool, Barrio)] = &[
        (del_mar_con_amarre(mundo, situacion), Barrio::Viejo),
        (ciudad && fortuna >= Fortuna::Regular, Barrio::Ordenado),
    ];
    reglas
        .iter()
        .find(|(cumple, _)| *cumple)
        .map_or(Barrio::Viejo, |(_, b)| *b)
}

/// Dónde espera el blanco en las calles: la gente del mar, junto al amarre
/// si el lugar lo tiene; los demás, en la plaza (diseño, 4.1, «Ciudad»).
fn frente(mundo: &Mundo, situacion: &SituacionMision) -> recetas::calles::Frente {
    if del_mar_con_amarre(mundo, situacion) {
        recetas::calles::Frente::Agua
    } else {
        recetas::calles::Frente::Plaza
    }
}

/// Dónde espera el responsable en el gran puerto, según su oficio (diseño,
/// 4.2, «Gran puerto»).
fn puesto(mundo: &Mundo, situacion: &SituacionMision) -> recetas::gran_puerto::Puesto {
    use recetas::gran_puerto::Puesto;
    let tiene = |clave: &str| {
        mision::responsable(mundo, situacion)
            .and_then(|r| mundo.actor(r))
            .is_some_and(|a| a.caracteristicas().any(|c| c.como_str() == clave))
    };
    if vocabulario::GENTE_DEL_MAR.iter().any(|c| tiene(c)) {
        Puesto::Barco
    } else if tiene(vocabulario::ESTIBADOR) {
        Puesto::Carga
    } else {
        Puesto::Aduana
    }
}

impl Encuentro {
    /// Genera el encuentro de una misión en el lugar del grupo. El terreno
    /// sale de la semilla del lugar; quién está y el resto del azar, de
    /// `azar`.
    pub fn generar(
        mundo: &Mundo,
        clases: &Arc<ClasesPersonaje>,
        situacion: &SituacionMision,
        semilla_lugar: u64,
        azar: &mut dyn FuenteAzar,
    ) -> Result<Self, ErrorEncuentro> {
        Self::generar_forzado(mundo, clases, situacion, semilla_lugar, None, azar)
    }

    /// Como `generar`, pero con el escenario elegido en el menú de
    /// desarrollo, si hay: su receta y su agua reemplazan a las deducidas, y
    /// el terreno cambia en cada ataque.
    pub fn generar_forzado(
        mundo: &Mundo,
        clases: &Arc<ClasesPersonaje>,
        situacion: &SituacionMision,
        semilla_lugar: u64,
        forzado: Option<&EscenarioForzado>,
        azar: &mut dyn FuenteAzar,
    ) -> Result<Self, ErrorEncuentro> {
        validar_mision(mundo, situacion)?;
        if matches!(situacion.mision, Mision::Rescatar(_))
            && mision::responsable(mundo, situacion).is_none()
        {
            return Err(ErrorEncuentro::ReferenciaInvalida {
                referencia: blanco(situacion.mision),
                detalle: "cautivo sin captor",
            });
        }
        let receta = forzado.map_or_else(
            || {
                Receta::de(
                    tipo::deducir_tipo(mundo, situacion),
                    defensa(mundo, situacion),
                    barrio(mundo, situacion),
                    frente(mundo, situacion),
                    puesto(mundo, situacion),
                )
            },
            |f| f.receta,
        );
        let tipo =
            forzado.map_or_else(|| tipo::deducir_tipo(mundo, situacion), |f| f.receta.tipo());
        let ambiente = tipo::ambientacion(mundo, situacion.lugar);
        let ambiente = forzado.map_or(ambiente.clone(), |f| f.ambiente(ambiente));
        let semilla_lugar = match forzado {
            Some(_) => mezclar(semilla_lugar, sortear(azar, usize::MAX)? as u64),
            None => semilla_lugar,
        };
        // Al matar, el jefe es el propio objetivo, que va aparte.
        let participantes = participantes::deducir_participantes_en(
            mundo,
            situacion,
            Some((receta, &ambiente)),
            azar,
        )?;
        let jefe = participantes
            .iter()
            .find(|p| p.jefe)
            .and_then(|p| p.identidad.actor());
        // También si es alguien que no pelea: un sirviente, por ejemplo.
        let es_el_objetivo = |p: &participantes::Participante| {
            matches!(situacion.mision, Mision::Matar(a) if Identidad::Actor(a) == p.identidad)
        };
        let defensores: Vec<Identidad> = participantes
            .iter()
            .filter(|p| p.papel == participantes::Papel::Defensor && !es_el_objetivo(p))
            .map(|p| p.identidad)
            .collect();
        let escoltas = participantes
            .iter()
            .filter(|p| p.escolta)
            .filter_map(|p| p.identidad.actor())
            .collect();
        let presentes = participantes
            .iter()
            .filter(|p| p.papel == participantes::Papel::Presente && !es_el_objetivo(p))
            .map(|p| p.identidad)
            .collect();
        let pedido = Pedido {
            mundo,
            clases,
            grupo: &situacion.grupo,
            mision: situacion.mision,
            jefe,
            defensores,
            escoltas,
            presentes,
            tipo,
            ambiente,
            receta,
            hora: situacion.hora,
            batalla: false,
        };
        let mut azar_lugar = AzarDerivado::nuevo(mezclar(semilla_lugar, tipo.codigo()));
        Self::construir(&pedido, &mut azar_lugar, Some(azar))
    }

    /// Encuentro de prueba sobre una receta actual, sin deducir nada: el
    /// mismo azar dibuja el terreno y sortea la prioridad, como antes de la
    /// etapa 2 (contrato 15, 8.3).
    #[cfg(test)]
    fn fijo(
        mundo: &Mundo,
        grupo: &[IdActor],
        mision: Mision,
        jefe: Option<IdActor>,
        defensores: &[IdActor],
        azar: &mut dyn FuenteAzar,
        receta: Receta,
    ) -> Result<Self, ErrorEncuentro> {
        let pedido = Pedido {
            mundo,
            clases: &ClasesPersonaje::de_prueba(),
            grupo,
            mision,
            jefe,
            defensores: defensores.iter().copied().map(Identidad::Actor).collect(),
            // Las pruebas fijas no tienen guardia personal ni presentes.
            escoltas: BTreeSet::new(),
            presentes: vec![],
            tipo: receta.tipo(),
            ambiente: BTreeSet::new(),
            receta,
            hora: mision::HORA_DE_LLEGADA,
            batalla: false,
        };
        // Con guardias apostados, las pruebas fijas van escondidas, como
        // antes de la preparación (contrato 21, §8.1).
        let mut e = Self::construir(&pedido, azar, None)?;
        if !e.vigias.is_empty() {
            e.ir_escondido();
        }
        Ok(e)
    }
    /// Combate abierto en el recinto, para las pruebas de las mecánicas del
    /// combate: los guardias se apostan como en cualquier encuentro, pero la
    /// alarma ya está dada, así que todos saben del grupo y nadie se infiltra.
    #[cfg(test)]
    pub(crate) fn nuevo_de_prueba(
        mundo: &Mundo,
        grupo: &[IdActor],
        objetivo: IdActor,
        defensores: &[IdActor],
        azar: &mut dyn FuenteAzar,
    ) -> Result<Self, ErrorEncuentro> {
        let mut e = Self::fijo_matar(
            mundo,
            grupo,
            objetivo,
            defensores,
            azar,
            MapaPrueba::Recinto,
        )?;
        e.abrir_combate();
        Ok(e)
    }
    #[cfg(test)]
    pub(crate) fn fijo_matar(
        mundo: &Mundo,
        grupo: &[IdActor],
        objetivo: IdActor,
        defensores: &[IdActor],
        azar: &mut dyn FuenteAzar,
        receta: impl Into<Receta>,
    ) -> Result<Self, ErrorEncuentro> {
        let mision = Mision::Matar(objetivo);
        Self::fijo(
            mundo,
            grupo,
            mision,
            Some(objetivo),
            defensores,
            azar,
            receta.into(),
        )
    }
    /// Rescate de `cautivo`; si entre los guardias está su `captor`, él los
    /// manda.
    #[cfg(test)]
    pub(crate) fn fijo_rescate(
        mundo: &Mundo,
        grupo: &[IdActor],
        cautivo: IdActor,
        captor: Option<IdActor>,
        guardias: &[IdActor],
        azar: &mut dyn FuenteAzar,
        receta: impl Into<Receta>,
    ) -> Result<Self, ErrorEncuentro> {
        let mision = Mision::Rescatar(cautivo);
        Self::fijo(mundo, grupo, mision, captor, guardias, azar, receta.into())
    }
    /// Robo de `objeto`; si entre los guardias está su `custodio`, él los
    /// manda.
    #[cfg(test)]
    pub(crate) fn fijo_robo(
        mundo: &Mundo,
        grupo: &[IdActor],
        objeto: IdObjeto,
        custodio: Option<IdActor>,
        guardias: &[IdActor],
        azar: &mut dyn FuenteAzar,
        receta: impl Into<Receta>,
    ) -> Result<Self, ErrorEncuentro> {
        if mundo.objeto(objeto).is_none()
            || mundo.ubicacion_objeto(objeto) != Some(mundo.ubicacion_grupo())
        {
            return Err(ErrorEncuentro::ReferenciaInvalida {
                referencia: ExtremoRelacion::Objeto(objeto),
                detalle: "objeto fuera del lugar",
            });
        }
        let mision = Mision::Robar(objeto);
        Self::fijo(
            mundo,
            grupo,
            mision,
            custodio,
            guardias,
            azar,
            receta.into(),
        )
    }

    /// Intenta la receta hasta que un plano sirva, y después ajusta el
    /// encuentro a la misión y aposta a los guardias. Sin `azar_ataque`, el
    /// azar del lugar sortea también la prioridad.
    fn construir(
        pedido: &Pedido,
        azar_lugar: &mut dyn FuenteAzar,
        mut azar_ataque: Option<&mut dyn FuenteAzar>,
    ) -> Result<Self, ErrorEncuentro> {
        let mut ultimo = ErrorEncuentro::from("sin receta válida");
        for _ in 0..INTENTOS_GENERACION {
            let ataque: Option<&mut dyn FuenteAzar> = match azar_ataque {
                Some(ref mut azar) => Some(&mut **azar),
                None => None,
            };
            match Self::intentar(pedido, &mut *azar_lugar, ataque) {
                Ok(e) => return Ok(e),
                Err(error) => ultimo = error,
            }
        }
        Err(ErrorEncuentro::GeneracionAgotada {
            intentos: INTENTOS_GENERACION,
            ultimo: Box::new(ultimo),
        })
    }

    fn intentar<'a>(
        pedido: &Pedido,
        azar_lugar: &'a mut dyn FuenteAzar,
        azar_ataque: Option<&'a mut dyn FuenteAzar>,
    ) -> Result<Self, ErrorEncuentro> {
        let Pedido {
            mundo,
            grupo,
            ref defensores,
            ..
        } = *pedido;
        let (objetivo, botin) = match pedido.mision {
            Mision::Matar(a) | Mision::Rescatar(a) => (Some(a), None),
            Mision::Robar(o) => (None, Some(o)),
        };
        if grupo.is_empty()
            || grupo.len()
                + defensores.len()
                + pedido.presentes.len()
                + usize::from(objetivo.is_some())
                > 32
            || objetivo.is_some_and(|o| grupo.contains(&o))
        {
            return Err("participantes inválidos".into());
        }
        let mut plano = pedido.receta.construir(&pedido.ambiente, azar_lugar)?;
        // Los adornos tienen su propio azar: no mueven lo que ya se dibujó.
        let mut azar_adornos = AzarDerivado::nuevo(sortear(azar_lugar, usize::MAX)? as u64);
        amueblar::amueblar(
            &mut plano,
            pedido.tipo.terreno,
            &pedido.ambiente,
            &mut azar_adornos,
        )?;
        if horario::duerme_la_gente(Franja::de_hora(pedido.hora)) {
            plano.echar_llaves();
        }
        let disciplina = pedido.tipo.asentamiento == Asentamiento::Palacio;
        let mut fichas = colocacion::fichas(
            mundo,
            grupo,
            objetivo,
            defensores,
            &pedido.presentes,
            pedido.clases,
            disciplina,
            plano.entrada,
        )?;
        if pedido.batalla {
            for f in &mut fichas {
                f.presente = false;
                f.aliado |= f.de_la_ciudad();
            }
        }
        let azar = match azar_ataque {
            Some(azar) => azar,
            None => azar_lugar,
        };
        let mut prioridad = (0..fichas.len()).collect::<Vec<_>>();
        for i in (1..prioridad.len()).rev() {
            let j = sortear(azar, i + 1)?;
            prioridad.swap(i, j);
        }
        // Lo que se vino a buscar, si la receta le dejó su lugar.
        let resguardo = match pedido.mision {
            Mision::Matar(_) => None,
            Mision::Robar(_) => plano.puntos.get(&Punto::Tesoro).copied(),
            Mision::Rescatar(_) => plano.puntos.get(&Punto::Cautiverio).copied(),
        };
        let espacio_entrada = plano.espacio_entrada;
        let (espacio_blanco, puntos, asentamiento) = (
            plano.espacio_blanco,
            plano.puntos.clone(),
            plano.asentamiento.clone(),
        );
        // Públicos: calles, plazas y amarre fuera del asentamiento (contrato
        // 15, 4.16).
        let publicos: BTreeSet<IdEspacio> = plano
            .usos
            .iter()
            .filter(|(e, uso)| {
                matches!(uso, Uso::Calle | Uso::Plaza | Uso::Muelle) && !asentamiento.contains(e)
            })
            .map(|(e, _)| *e)
            .collect();
        let puestos_de_mercado = plano.puestos_de_mercado.clone();
        // Las camas, con el uso de su espacio y si son del asentamiento
        // (contrato 15, 4.17).
        let camas: Vec<analisis::Cama> = plano
            .adornos
            .iter()
            .filter_map(|&(p, adorno)| {
                let espacio = plano.espacio_en(p);
                let uso = espacio.and_then(|e| {
                    plano
                        .usos
                        .iter()
                        .find(|(u, _)| *u == e)
                        .map(|(_, uso)| *uso)
                });
                let es_cama = matches!(adorno, Adorno::Cama | Adorno::Catre | Adorno::Estera)
                    || (adorno == Adorno::Saco && uso == Some(Uso::Campamento));
                es_cama.then(|| analisis::Cama {
                    en: p,
                    uso,
                    del_asentamiento: espacio.is_some_and(|e| asentamiento.contains(&e)),
                })
            })
            .collect();
        let de_la_tropa: BTreeSet<IdEspacio> = plano
            .usos
            .iter()
            .filter(|(_, uso)| matches!(uso, Uso::Barracas | Uso::Patio | Uso::Cocina))
            .map(|(e, _)| *e)
            .collect();
        let objetivo = objetivo.map(|_| fichas[grupo.len()].id);
        let mut encuentro = Self::armar(
            mundo.ubicacion_grupo(),
            plano,
            fichas,
            prioridad,
            objetivo,
            pedido.tipo,
            Arc::clone(pedido.clases),
        );
        let marcas = analisis::Marcas {
            espacio_entrada,
            espacio_blanco,
            puntos: &puntos,
            asentamiento: &asentamiento,
            resguardo,
            publicos: &publicos,
            puestos_de_mercado: &puestos_de_mercado,
            de_la_tropa: &de_la_tropa,
            camas: &camas,
        };
        let custodia = participantes::custodia(mundo, mundo.ubicacion_grupo(), pedido.jefe);
        let analisis = encuentro.analizar(&marcas, custodia)?;
        encuentro.contexto.pasos = analisis.pasos.clone();
        if let Some(objeto) = botin {
            colocacion::colocar_botin(&mut encuentro, mundo, objeto, analisis.lugar_resguardado)?;
        }
        encuentro.ajustar_a_la_mision(pedido, analisis.lugar_resguardado);
        let gobernantes = mision::gobernantes(mundo, mundo.ubicacion_grupo());
        encuentro.gobernante = gobernantes.first().copied();
        encuentro.hora = pedido.hora;
        encuentro.desconfian = desconfian(&encuentro, pedido, &gobernantes);
        encuentro.publicos = publicos;
        encuentro.civilizado = tipo::civilizado(mundo, mundo.ubicacion_grupo());
        encuentro.conoce_especiales = encuentro.calcular_conoce_especiales();
        encuentro.colocar_por_papel(espacio_entrada, analisis.lugar_jefe)?;
        encuentro.recordar_terreno();
        encuentro.registrar_direccion(false);
        let escoltas: BTreeSet<IdFicha> = encuentro
            .fichas
            .iter()
            .filter(|f| !f.aliado && f.actor().is_some_and(|a| pedido.escoltas.contains(&a)))
            .map(|f| f.id)
            .collect();
        encuentro.apostar(&analisis, &escoltas);
        encuentro.asomarse();
        encuentro.recordar_terreno();
        encuentro.validar_armado()?;
        Ok(encuentro)
    }

    /// La geometría es válida y todos los participantes se pueden alcanzar
    /// caminando.
    fn validar_armado(&self) -> Result<(), ErrorEncuentro> {
        self.validar_geometria()
            .map_err(ErrorEncuentro::Geometria)?;
        let mut prueba = self.clone();
        for f in &mut prueba.fichas {
            f.salio = true;
        }
        let rutas = prueba.mapa_rutas_fisicas(0);
        if self.fichas.iter().any(|f| !rutas.contains_key(&f.posicion)) {
            return Err("receta sin recorrido entre participantes".into());
        }
        Ok(())
    }

    /// Lo que cambia según la misión, una vez armado: el cautivo pasa al
    /// grupo y espera en el lugar resguardado, y el jefe manda.
    fn ajustar_a_la_mision(&mut self, pedido: &Pedido, resguardado: Posicion) {
        if let Mision::Rescatar(_) = pedido.mision {
            self.rescate = true;
            self.direccion.planes[0].proposito = PropositoPlan::Rescatar;
            if let Some(m) = self
                .direccion
                .memoria_planes
                .get_mut(&self.direccion.planes[0].id)
            {
                m.proposito_inicial = PropositoPlan::Rescatar;
            }
            if let Some(cautivo) = self.objetivo {
                for plan in self.direccion.planes.iter_mut().skip(1) {
                    plan.participantes.retain(|id| *id != cautivo);
                }
            }
            if let Some(i) = self.indice_objetivo() {
                self.fichas[i].aliado = true;
                self.fichas[i].cautivo = true;
                self.fichas[i].posicion = resguardado;
            }
        }
        // Al matar al jefe, el objetivo manda; al matar a uno de los suyos,
        // manda el jefe, como al robar o rescatar.
        if !matches!(pedido.mision, Mision::Matar(a) if Some(a) == pedido.jefe) {
            self.lider_defensores = pedido.jefe.and_then(|c| {
                self.fichas
                    .iter()
                    .find(|f| !f.aliado && f.actor() == Some(c))
                    .map(|f| f.id)
            });
        }
    }

    /// Arma el encuentro con el plano y las fichas ya colocadas.
    fn armar(
        lugar: crate::IdLugar,
        plano: Plano,
        fichas: Vec<Ficha>,
        prioridad: Vec<usize>,
        objetivo: Option<IdFicha>,
        tipo: TipoEscenario,
        clases: Arc<ClasesPersonaje>,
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
        // Lo que tapa el paso es un obstáculo más (contrato 15, 4.15).
        let mut elementos = plano.elementos;
        // Las camas no: se acuesta alguien en ellas (4.17).
        for &(posicion, adorno) in &plano.adornos {
            if adorno.tapa_paso() && !matches!(adorno, Adorno::Cama | Adorno::Catre) {
                elementos.push(ElementoLocal {
                    id: IdElementoLocal(elementos.len() as u16),
                    clase: ClaseElemento::Obstaculo,
                    posicion,
                    alto: if adorno.porte() == Porte::Alto { 2 } else { 1 },
                    definido: true,
                });
            }
        }
        Self {
            lugar,
            botin: None,
            rescate: false,
            tipo,
            referencias: plano.referencias.into_iter().collect(),
            ancho: plano.ancho,
            alto: plano.alto,
            altura: plano.altura,
            celdas: plano.celdas,
            elementos,
            adornos: plano.adornos.into_iter().collect(),
            contexto: plano.contexto,
            interacciones_puerta: BTreeMap::new(),
            puertas_inicio: BTreeMap::new(),
            derivados: Derivados::default(),
            objetivo,
            // Al atacar a alguien, él manda a los suyos.
            lider_defensores: objetivo,
            clases,
            gobernante: None,
            hora: mision::HORA_DE_LLEGADA,
            publicos: BTreeSet::new(),
            conoce_especiales: false,
            civilizado: false,
            desconfian: BTreeSet::new(),
            fichas,
            entrada: plano.entrada,
            pulso: 0,
            descubierta: false,
            // Al llegar, el grupo conoce solo donde entra; lo demás lo ve
            // al asomarse.
            espacios_descubiertos: BTreeSet::from([plano.espacio_entrada]),
            espacios_de_oidas: BTreeSet::new(),
            caminos_adelantados: BTreeSet::new(),
            camino_preferido: None,
            memoria_terreno: Vec::new(),
            version_memoria: 0,
            memoria_elementos: BTreeMap::new(),
            sucesos: vec![],
            traza: vec![],
            desenlace: None,
            capturas: BTreeMap::new(),
            resultado: None,
            sucesos_pendientes: Vec::new(),
            tapados: Vec::new(),
            abandonados_confirmados: BTreeSet::new(),
            vuelven_por: BTreeSet::new(),
            evacuados: BTreeMap::new(),
            prioridad,
            sin_progreso: 0,
            bloqueado: false,
            invulnerables: false,
            batalla: None,
            a_muerte: false,
            rival_disperso: false,
            vigias: BTreeMap::new(),
            alarma: false,
            enterados: BTreeSet::new(),
            vistas: None,
            ubicados: BTreeMap::new(),
            vigilancia_prevista: vec![],
            vigilancia_siempre: BTreeSet::new(),
            vigilancia_por_vigia: Vec::new(),
            puertas_oidas: BTreeSet::new(),
            hubo_acto: false,
            direccion: direccion::Direccion {
                planes,
                direcciones: BTreeMap::new(),
                proximo_comportamiento: 0,
                limite_direccion: 128,
                transiciones_direccion: 0,
                comportamientos: BTreeMap::new(),
                memoria_planes: BTreeMap::new(),
                historial_direccion: direccion::registro::Lista::nueva(),
                terminadas: direccion::registro::Lista::nueva(),
                reparto: BTreeMap::new(),
                por_devolver: BTreeSet::new(),
                alerta: BTreeSet::new(),
                movimientos: BTreeMap::new(),
                destinos: BTreeMap::new(),
                previas: BTreeMap::new(),
                decision_evacuacion: Vec::new(),
                puertas_descartadas: BTreeSet::new(),
                oportunidad: None,
                temple: BTreeMap::from([
                    (true, EstadoTemple::default()),
                    (false, EstadoTemple::default()),
                ]),
                caida_reciente: BTreeSet::new(),
                lectura: Default::default(),
                carrera: None,
                memoria_vigilancia: Default::default(),
                respaldo_vigilancia: None,
                notas_amenaza: Default::default(),
            },
        }
    }

    /// Encuentro sin fichas sobre un plano dibujado en una prueba.
    #[cfg(test)]
    pub(super) fn desde_plano_de_prueba(plano: Plano) -> Self {
        let lugar = crate::IdLugar::desde_posicion(0).expect("lugar de prueba");
        Self::armar(
            lugar,
            plano,
            vec![],
            vec![],
            None,
            MapaPrueba::Recinto.tipo(),
            ClasesPersonaje::de_prueba(),
        )
    }
}

/// Quiénes tienen razón para desconfiar del grupo por quién es (contrato
/// 15, 4.16.2): los del lugar, si alguien del grupo es enemigo del jefe o
/// del blanco; la guardia de la ciudad (y la gente del jefe, si gobierna),
/// si es enemigo de quien gobierna.
fn desconfian(e: &Encuentro, pedido: &Pedido, gobernantes: &[IdActor]) -> BTreeSet<IdFicha> {
    let enemigo = |extremo: ExtremoRelacion| {
        mision::relaciones(pedido.mundo, extremo, crate::TipoRelacion::EnemigoDe).any(|r| {
            pedido.grupo.iter().any(|a| {
                let a = ExtremoRelacion::Actor(*a);
                r.origen() == a || r.destino() == a
            })
        })
    };
    let del_lugar = pedido
        .jefe
        .is_some_and(|j| enemigo(ExtremoRelacion::Actor(j)))
        || enemigo(blanco(pedido.mision));
    let de_quien_gobierna = gobernantes
        .iter()
        .any(|g| enemigo(ExtremoRelacion::Actor(*g)));
    let jefe_gobierna = pedido.jefe.is_some_and(|j| gobernantes.contains(&j));
    e.fichas
        .iter()
        .filter(|f| {
            !f.aliado
                && !matches!(
                    f.identidad,
                    Identidad::Generico {
                        clase: ClaseGenerico::Gente { .. },
                        ..
                    }
                )
        })
        .filter(|f| {
            if f.de_la_ciudad() {
                de_quien_gobierna
            } else {
                del_lugar || (jefe_gobierna && de_quien_gobierna)
            }
        })
        .map(|f| f.id)
        .collect()
}

/// El blanco de la misión como extremo del mundo.
fn blanco(mision: Mision) -> ExtremoRelacion {
    match mision {
        Mision::Matar(a) | Mision::Rescatar(a) => ExtremoRelacion::Actor(a),
        Mision::Robar(o) => ExtremoRelacion::Objeto(o),
    }
}

/// La misión tiene que poder cumplirse en el lugar del grupo (contrato 15,
/// sección 7).
fn validar_mision(mundo: &Mundo, situacion: &SituacionMision) -> Result<(), ErrorEncuentro> {
    let invalida = |detalle| ErrorEncuentro::ReferenciaInvalida {
        referencia: blanco(situacion.mision),
        detalle,
    };
    if situacion.lugar != mundo.ubicacion_grupo() {
        return Err(invalida("el grupo no está en el lugar"));
    }
    match situacion.mision {
        Mision::Matar(a) | Mision::Rescatar(a) => {
            let actor = mundo.actor(a).ok_or(invalida("actor inexistente"))?;
            if mundo.ubicacion_actor(a) != Some(situacion.lugar) {
                return Err(invalida("blanco fuera del lugar"));
            }
            if actor.caracteristicas().any(|c| c.como_str() == "muerto") {
                return Err(invalida("blanco muerto"));
            }
            if situacion.grupo.contains(&a) {
                return Err(invalida("blanco del grupo"));
            }
        }
        Mision::Robar(o) => {
            if mundo.objeto(o).is_none() || mundo.ubicacion_objeto(o) != Some(situacion.lugar) {
                return Err(invalida("objeto fuera del lugar"));
            }
        }
    }
    Ok(())
}
