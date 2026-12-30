//! Las fichas y dónde empieza cada una según su papel (contrato 15, 4.8):
//! el grupo junto a la entrada, el jefe en el lugar de honor y los demás
//! defensores cerca de él, hasta que `apostar` los lleva a sus puestos. El
//! cautivo va al lugar resguardado (`ajustar_a_la_mision`). Nadie toca el
//! terreno: cada uno va a una casilla libre donde se pueda parar.
use super::super::*;
use super::vocabulario::{AGRESIVO, CAUTO, DISCIPLINADO, EXPLORADOR, ORDENADO};
use std::collections::VecDeque;

/// Las fichas del grupo, del objetivo, de los defensores y de los presentes,
/// en ese orden y todas en `en`, hasta que `colocar_por_papel` las reparte.
/// Un guardia genérico es `disciplinado` si `disciplina` (en un palacio).
pub(super) fn fichas(
    mundo: &Mundo,
    grupo: &[IdActor],
    objetivo: Option<IdActor>,
    defensores: &[Identidad],
    presentes: &[Identidad],
    clases: &ClasesPersonaje,
    disciplina: bool,
    en: Posicion,
) -> Result<Vec<Ficha>, ErrorEncuentro> {
    let primer_presente = grupo.len() + usize::from(objetivo.is_some()) + defensores.len();
    let mut fichas = Vec::new();
    let mut vistos = BTreeSet::new();
    for (i, identidad) in grupo
        .iter()
        .chain(objetivo.iter())
        .copied()
        .map(Identidad::Actor)
        .chain(defensores.iter().copied())
        .chain(presentes.iter().copied())
        .enumerate()
    {
        if !vistos.insert(identidad) {
            return Err("Actor repetido en el encuentro".into());
        }
        let id = IdFicha(u16::try_from(i).map_err(|_| "demasiadas fichas")?);
        let aliado = i < grupo.len();
        let presente = i >= primer_presente;
        fichas.push(match identidad {
            Identidad::Actor(actor) => Ficha {
                presente,
                ..ficha_de_actor(mundo, clases, actor, id, aliado, en)?
            },
            Identidad::Generico { clase, .. } => {
                // El que no pelea no tiene clase ni equipo (contrato 18).
                let clase_personaje = clases.de_generico(clase);
                Ficha {
                    id,
                    cautivo: false,
                    identidad,
                    posicion: en,
                    aliado,
                    golpes: 0,
                    ataque: 0,
                    defensa: 0,
                    orgulloso: false,
                    disciplinado: (disciplina && clase == ClaseGenerico::Guardia)
                        || clase == ClaseGenerico::GuardiaCiudad,
                    salio: false,
                    transportado_por: None,
                    // La guardia de la ciudad y los soldados, hasta que se
                    // enteran (4.16).
                    presente: presente
                        || matches!(clase, ClaseGenerico::GuardiaCiudad | ClaseGenerico::Soldado),
                    dormido: false,
                    derribado: false,
                    fallos_trepando: 0,
                    fallos_saltando: 0,
                    cerrajero: false,
                    fuerte: false,
                    fallos_forzando: 0,
                    fallos_derribando: 0,
                    personalidad: Personalidad::default(),
                    explorador: false,
                    equipo: clase_personaje
                        .map(|c| clases.equipo(c))
                        .unwrap_or_default(),
                    clase_personaje,
                }
            }
        });
    }
    Ok(fichas)
}

/// La ficha de un actor del lugar, con sus heridas y sus características.
fn ficha_de_actor(
    mundo: &Mundo,
    clases: &ClasesPersonaje,
    actor: IdActor,
    id: IdFicha,
    aliado: bool,
    en: Posicion,
) -> Result<Ficha, ErrorEncuentro> {
    let a = mundo.actor(actor).ok_or("Actor inexistente")?;
    if mundo.ubicacion_actor(actor) != Some(mundo.ubicacion_grupo()) {
        return Err("participante fuera del Lugar".into());
    }
    let tiene = |c: &str| a.caracteristicas().any(|v| v.como_str() == c);
    if tiene("muerto") {
        return Err("participante muerto".into());
    }
    // La clase de sus características, o la de quien no tiene otra.
    let clase = clases.de_actor(a.caracteristicas())?;
    Ok(Ficha {
        id,
        cautivo: false,
        identidad: Identidad::Actor(actor),
        posicion: en,
        aliado,
        golpes: if tiene("incapacitado") {
            2
        } else if tiene("herido") {
            1
        } else {
            0
        },
        ataque: if tiene("fuerte") { 2 } else { 0 },
        defensa: if tiene("agil") { 2 } else { 0 },
        orgulloso: tiene("orgulloso"),
        disciplinado: tiene(DISCIPLINADO),
        salio: false,
        transportado_por: None,
        presente: false,
        dormido: false,
        derribado: false,
        fallos_trepando: 0,
        fallos_saltando: 0,
        cerrajero: tiene("cerrajero"),
        fuerte: tiene("fuerte"),
        fallos_forzando: 0,
        fallos_derribando: 0,
        personalidad: Personalidad {
            agresivo: tiene(AGRESIVO),
            cauto: tiene(CAUTO),
            ordenado: tiene(ORDENADO),
        },
        explorador: tiene(EXPLORADOR),
        equipo: clases.equipo(clase),
        clase_personaje: Some(clase),
    })
}

impl Encuentro {
    /// Reparte las fichas según su papel. El cautivo ya está en su lugar.
    pub(super) fn colocar_por_papel(
        &mut self,
        espacio_entrada: IdEspacio,
        lugar_jefe: Posicion,
    ) -> Result<(), ErrorEncuentro> {
        let mut ocupadas: BTreeSet<Posicion> = self
            .fichas
            .iter()
            .filter(|f| f.cautivo)
            .map(|f| f.posicion)
            .collect();
        let grupo: Vec<usize> = (0..self.fichas.len())
            .filter(|&i| self.fichas[i].aliado && !self.fichas[i].cautivo)
            .collect();
        let casillas = self.libres_desde(self.entrada, grupo.len(), &ocupadas, |e, p| {
            e.espacio_en(p) == Some(espacio_entrada)
        });
        if casillas.len() < grupo.len() {
            return Err("no hay lugar para el grupo en la entrada".into());
        }
        for (i, p) in grupo.into_iter().zip(casillas) {
            self.fichas[i].posicion = p;
            ocupadas.insert(p);
        }
        // El jefe primero, en el lugar de honor; los demás, cerca de él.
        let jefe = self.lider_defensores;
        let mut defensores: Vec<usize> = (0..self.fichas.len())
            .filter(|&i| !self.fichas[i].aliado)
            .collect();
        defensores.sort_by_key(|&i| (Some(self.fichas[i].id) != jefe, i));
        let casillas = self.libres_desde(lugar_jefe, defensores.len(), &ocupadas, |_, _| true);
        if casillas.len() < defensores.len() {
            return Err("no hay lugar para los defensores".into());
        }
        for (i, p) in defensores.into_iter().zip(casillas) {
            self.fichas[i].posicion = p;
        }
        Ok(())
    }

    /// Hasta `cuantas` casillas libres donde pararse, de la más cercana a
    /// `desde` por recorrido a la más lejana, entre las que cumplen `admite`.
    fn libres_desde(
        &self,
        desde: Posicion,
        cuantas: usize,
        ocupadas: &BTreeSet<Posicion>,
        admite: impl Fn(&Self, Posicion) -> bool,
    ) -> Vec<Posicion> {
        let mut libres = vec![];
        let mut vistas = BTreeSet::from([desde]);
        let mut cola = VecDeque::from([desde]);
        while let Some(a) = cola.pop_front() {
            if libres.len() == cuantas {
                break;
            }
            if self.transitable(a) && !ocupadas.contains(&a) && admite(self, a) {
                libres.push(a);
            }
            for b in self.vecinos_caminables(a) {
                if vistas.insert(b) {
                    cola.push_back(b);
                }
            }
        }
        libres
    }
}

/// El objeto que se viene a robar, en `posicion`, con suelo debajo.
pub(super) fn colocar_botin(
    encuentro: &mut Encuentro,
    mundo: &Mundo,
    objeto: IdObjeto,
    posicion: Posicion,
) -> Result<(), ErrorEncuentro> {
    if posicion.x < encuentro.ancho && posicion.y < encuentro.alto {
        encuentro.celdas[usize::from(posicion.y * encuentro.ancho + posicion.x)] = Celda::Suelo;
    }
    encuentro.botin = Some(Botin {
        ubicacion_inicial: mundo
            .destino_ubicacion(ExtremoRelacion::Objeto(objeto))
            .ok_or("objeto sin ubicación")?,
        objeto,
        posicion,
        portador: None,
        fuera: false,
    });
    Ok(())
}
