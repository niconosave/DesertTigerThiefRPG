//! Las fichas y dónde empieza cada una según su papel (contrato 15, 4.8):
//! el grupo junto a la entrada, el jefe en el lugar de honor y los demás
//! defensores cerca de él, hasta que `apostar` los lleva a sus puestos. El
//! cautivo va al lugar resguardado (`ajustar_a_la_mision`). Nadie toca el
//! terreno: cada uno va a una casilla libre donde se pueda parar.
use super::super::*;
use super::vocabulario::DISCIPLINADO;
use std::collections::VecDeque;

/// Las fichas del grupo, del objetivo y de los defensores, en ese orden y
/// todas en `en`, hasta que `colocar_por_papel` las reparte.
pub(super) fn fichas(
    mundo: &Mundo,
    grupo: &[IdActor],
    objetivo: Option<IdActor>,
    defensores: &[IdActor],
    en: Posicion,
) -> Result<Vec<Ficha>, ErrorEncuentro> {
    let mut fichas = Vec::new();
    let mut vistos = BTreeSet::new();
    for (i, actor) in grupo
        .iter()
        .chain(objetivo.iter())
        .chain(defensores)
        .copied()
        .enumerate()
    {
        if !vistos.insert(actor) {
            return Err("Actor repetido en el encuentro".into());
        }
        let a = mundo.actor(actor).ok_or("Actor inexistente")?;
        if mundo.ubicacion_actor(actor) != Some(mundo.ubicacion_grupo()) {
            return Err("participante fuera del Lugar".into());
        }
        let tiene = |c: &str| a.caracteristicas().any(|v| v.como_str() == c);
        if tiene("muerto") {
            return Err("participante muerto".into());
        }
        fichas.push(Ficha {
            id: IdFicha(u16::try_from(i).map_err(|_| "demasiadas fichas")?),
            cautivo: false,
            actor,
            posicion: en,
            aliado: i < grupo.len(),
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
        });
    }
    Ok(fichas)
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
