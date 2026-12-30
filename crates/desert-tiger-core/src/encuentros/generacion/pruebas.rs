//! Pruebas de la deducción del tipo, del responsable y de `generar`
//! (contrato 15, 8.1 y 8.2).
use super::recetas::barrio::Barrio;
use super::recetas::campamento::Defensa;
use super::*;
use crate::{
    ActorInicial, Caracteristica, DatosInicialesMundo, Fecha, IdLugar, IdMapa, LugarInicial, Mes,
    ObjetoInicial, RelacionInicial, TipoRelacion, UbicacionActor,
};
use std::num::NonZeroUsize;

struct Lcg(u64);
impl FuenteAzar for Lcg {
    fn elegir_indice(&mut self, n: NonZeroUsize) -> Result<usize, crate::azar::ErrorFuenteAzar> {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        Ok(((self.0 >> 33) % n.get() as u64) as usize)
    }
}

fn actor(i: usize) -> IdActor {
    IdActor::desde_posicion(i).unwrap()
}
fn lugar(i: usize) -> IdLugar {
    IdLugar::desde_posicion(i).unwrap()
}
fn objeto() -> IdObjeto {
    IdObjeto::desde_posicion(0).unwrap()
}
fn rasgos(claves: &[&str]) -> Vec<Caracteristica> {
    claves
        .iter()
        .map(|c| Caracteristica::nueva((*c).into()).unwrap())
        .collect()
}

/// Mundo de prueba: el grupo (actores 0 y 1) y `n` actores más en el lugar 0;
/// los de `fuera` viven en el lugar 1. Hay un objeto guardado en el lugar 0,
/// salvo que alguien lo lleve.
struct Ficticio {
    lugar: Vec<&'static str>,
    n: usize,
    fuera: Vec<usize>,
    muertos: Vec<usize>,
    /// Características de cada actor, además de `muerto`.
    rasgos_actor: Vec<(usize, &'static str)>,
    /// Si el objeto es un tesoro.
    tesoro: bool,
    relaciones: Vec<(TipoRelacion, ExtremoRelacion, ExtremoRelacion)>,
    /// Objetos que pertenecen a un actor, con sus características. Están en
    /// el otro lugar: no son misiones.
    bienes: Vec<(usize, &'static [&'static str])>,
}
impl Ficticio {
    fn nuevo(lugar: &[&'static str], n: usize) -> Self {
        Self {
            lugar: lugar.to_vec(),
            n,
            fuera: vec![],
            muertos: vec![],
            rasgos_actor: vec![],
            tesoro: true,
            relaciones: vec![],
            bienes: vec![],
        }
    }
    fn bien(mut self, dueno: usize, claves: &'static [&'static str]) -> Self {
        self.bienes.push((dueno, claves));
        self
    }
    fn rasgo(mut self, i: usize, clave: &'static str) -> Self {
        self.rasgos_actor.push((i, clave));
        self
    }
    fn con(
        mut self,
        tipo: TipoRelacion,
        origen: ExtremoRelacion,
        destino: ExtremoRelacion,
    ) -> Self {
        self.relaciones.push((tipo, origen, destino));
        self
    }
    fn mundo(&self) -> Mundo {
        let total = 2 + self.n;
        let mut relaciones: Vec<_> = self
            .relaciones
            .iter()
            .map(|&(tipo, origen, destino)| RelacionInicial {
                mercancia: None,
                tipo,
                origen,
                destino,
            })
            .collect();
        let llevado = self
            .relaciones
            .iter()
            .any(|(tipo, ..)| *tipo == TipoRelacion::LlevadoPor);
        relaciones.extend((!llevado).then_some(RelacionInicial {
            mercancia: None,
            tipo: TipoRelacion::GuardadoEn,
            origen: ExtremoRelacion::Objeto(objeto()),
            destino: ExtremoRelacion::Lugar(lugar(0)),
        }));
        let bien = |k: usize| IdObjeto::desde_posicion(1 + k).unwrap();
        for (k, (dueno, _)) in self.bienes.iter().enumerate() {
            relaciones.push(RelacionInicial {
                mercancia: None,
                tipo: TipoRelacion::GuardadoEn,
                origen: ExtremoRelacion::Objeto(bien(k)),
                destino: ExtremoRelacion::Lugar(lugar(1)),
            });
            relaciones.push(RelacionInicial {
                mercancia: None,
                tipo: TipoRelacion::PerteneceA,
                origen: ExtremoRelacion::Objeto(bien(k)),
                destino: a(*dueno),
            });
        }
        let datos = DatosInicialesMundo {
            colectivos: vec![],
            mapa: IdMapa::desde_posicion(0).unwrap(),
            fecha: Fecha::nueva(2026, Mes::Enero, 1).unwrap(),
            lugares: vec![
                LugarInicial {
                    id: lugar(0),
                    caracteristicas: rasgos(&self.lugar),
                },
                LugarInicial {
                    id: lugar(1),
                    caracteristicas: vec![],
                },
            ],
            actores: (0..total)
                .map(|i| ActorInicial {
                    id: actor(i),
                    ubicacion: UbicacionActor::EnLugar(lugar(usize::from(self.fuera.contains(&i)))),
                    caracteristicas: {
                        let mut claves: Vec<&str> = self
                            .rasgos_actor
                            .iter()
                            .filter(|(j, _)| *j == i)
                            .map(|(_, c)| *c)
                            .collect();
                        if self.muertos.contains(&i) {
                            claves.push("muerto");
                        }
                        rasgos(&claves)
                    },
                })
                .collect(),
            actor_jugador: actor(0),
            companeros: vec![actor(1)],
            variables_globales: vec![],
            relaciones,
        };
        Mundo::nuevo_con_elementos(
            datos,
            0,
            std::iter::once(ObjetoInicial {
                id: objeto(),
                caracteristicas: if self.tesoro {
                    rasgos(&["tesoro"])
                } else {
                    vec![]
                },
            })
            .chain(
                self.bienes
                    .iter()
                    .enumerate()
                    .map(|(k, (_, claves))| ObjetoInicial {
                        id: bien(k),
                        caracteristicas: rasgos(claves),
                    }),
            )
            .collect(),
        )
        .unwrap()
    }
}

fn situacion(mision: Mision) -> SituacionMision {
    SituacionMision {
        lugar: lugar(0),
        grupo: vec![actor(0), actor(1)],
        mision,
        hora: crate::encuentros::HORA_DE_LLEGADA,
    }
}
fn a(i: usize) -> ExtremoRelacion {
    ExtremoRelacion::Actor(actor(i))
}

#[test]
fn terreno_por_fila_de_la_tabla() {
    for (claves, esperado) in vocabulario::TERRENOS {
        for clave in *claves {
            let m = Ficticio::nuevo(&[clave], 1).mundo();
            assert_eq!(tipo::deducir_terreno(&m, lugar(0)), *esperado, "{clave}");
        }
    }
    let m = Ficticio::nuevo(&[], 1).mundo();
    assert_eq!(tipo::deducir_terreno(&m, lugar(0)), Terreno::Descampado);
    // Una característica que el generador no conoce no tiene efecto.
    let m = Ficticio::nuevo(&["inventada"], 1).mundo();
    assert_eq!(tipo::deducir_terreno(&m, lugar(0)), Terreno::Descampado);
    // El pantano gana aunque el lugar también sea fluvial.
    let m = Ficticio::nuevo(&["fluvial", "pantanoso"], 1).mundo();
    assert_eq!(tipo::deducir_terreno(&m, lugar(0)), Terreno::Pantano);
}

#[test]
fn ambientacion_por_caracteristica() {
    for (claves, esperado) in vocabulario::AMBIENTES {
        for clave in *claves {
            let m = Ficticio::nuevo(&[clave], 1).mundo();
            assert_eq!(
                tipo::ambientacion(&m, lugar(0)),
                BTreeSet::from([*esperado]),
                "{clave}"
            );
        }
    }
    let m = Ficticio::nuevo(&["inventada"], 1).mundo();
    assert!(tipo::ambientacion(&m, lugar(0)).is_empty());
}

#[test]
fn asentamiento_por_fila_de_la_tabla() {
    let gobierna = |rasgos: &[&'static str]| {
        Ficticio::nuevo(rasgos, 1).con(
            TipoRelacion::Gobierna,
            a(2),
            ExtremoRelacion::Lugar(lugar(0)),
        )
    };
    let tipo_de =
        |f: &Ficticio| tipo::deducir_tipo(&f.mundo(), &situacion(Mision::Matar(actor(2))));
    // Gobierna una ciudad: palacio.
    let t = tipo_de(&gobierna(&["civilizado"]));
    assert_eq!(
        (t.terreno, t.asentamiento),
        (Terreno::Calles, Asentamiento::Palacio)
    );
    // Gobernar fuera de las calles no hace palacio.
    assert_eq!(
        tipo_de(&gobierna(&["boscoso"])).asentamiento,
        Asentamiento::Ninguno
    );
    // Gente propia en el lugar, fuera de las calles: campamento.
    let banda = |rasgos: &[&'static str]| {
        Ficticio::nuevo(rasgos, 2).con(TipoRelacion::Sirviente, a(3), a(2))
    };
    assert_eq!(
        tipo_de(&banda(&["elevado"])).asentamiento,
        Asentamiento::Campamento
    );
    assert_eq!(
        tipo_de(&banda(&["civilizado"])).asentamiento,
        Asentamiento::Ninguno
    );
    // La gente propia que está en otro lugar no cuenta.
    let mut lejos = banda(&["elevado"]);
    lejos.fuera = vec![3];
    assert_eq!(tipo_de(&lejos).asentamiento, Asentamiento::Ninguno);
    // Sin relación con nadie: se pelea en el terreno.
    assert_eq!(
        tipo_de(&Ficticio::nuevo(&["elevado"], 1)).asentamiento,
        Asentamiento::Ninguno
    );
}

#[test]
fn responsable_de_cada_mision() {
    let m = Ficticio::nuevo(&[], 2).mundo();
    assert_eq!(
        mision::responsable(&m, &situacion(Mision::Matar(actor(2)))),
        Some(actor(2))
    );
    let m = Ficticio::nuevo(&[], 2)
        .con(TipoRelacion::PrisioneroDe, a(2), a(3))
        .mundo();
    assert_eq!(
        mision::responsable(&m, &situacion(Mision::Rescatar(actor(2)))),
        Some(actor(3))
    );
    let m = Ficticio::nuevo(&[], 2)
        .con(TipoRelacion::EsclavoDe, a(2), a(3))
        .mundo();
    assert_eq!(
        mision::responsable(&m, &situacion(Mision::Rescatar(actor(2)))),
        Some(actor(3))
    );
    // El robo: quien lo lleva; si nadie, quien gobierna; si nadie, ninguno.
    let robar = situacion(Mision::Robar(objeto()));
    let m = Ficticio::nuevo(&[], 2)
        .con(
            TipoRelacion::LlevadoPor,
            ExtremoRelacion::Objeto(objeto()),
            a(3),
        )
        .mundo();
    assert_eq!(mision::responsable(&m, &robar), Some(actor(3)));
    let m = Ficticio::nuevo(&[], 2)
        .con(
            TipoRelacion::Gobierna,
            a(2),
            ExtremoRelacion::Lugar(lugar(0)),
        )
        .mundo();
    assert_eq!(mision::responsable(&m, &robar), Some(actor(2)));
    let m = Ficticio::nuevo(&[], 2).mundo();
    assert_eq!(mision::responsable(&m, &robar), None);
}

/// Siempre la misma opción (o la última, si no hay tantas).
struct Fija(usize);
impl FuenteAzar for Fija {
    fn elegir_indice(&mut self, n: NonZeroUsize) -> Result<usize, crate::azar::ErrorFuenteAzar> {
        Ok(self.0.min(n.get() - 1))
    }
}

#[test]
fn misiones_posibles_en_el_lugar() {
    // Actores 2 a 6: 2 vivo, 3 muerto, 4 prisionero, 5 esclavo, 6 en otro
    // lugar. El grupo (0 y 1) no es blanco; al prisionero se lo rescata, no
    // se lo mata.
    let mut f = Ficticio::nuevo(&[], 5)
        .con(TipoRelacion::PrisioneroDe, a(4), a(2))
        .con(TipoRelacion::EsclavoDe, a(5), a(2));
    f.muertos = vec![3];
    f.fuera = vec![6];
    let grupo = [actor(0), actor(1)];
    let m = f.mundo();
    assert_eq!(
        misiones_posibles(&m, &grupo),
        vec![
            Mision::Matar(actor(2)),
            Mision::Matar(actor(5)),
            Mision::Rescatar(actor(4)),
            Mision::Rescatar(actor(5)),
            Mision::Robar(objeto()),
        ]
    );
    // Sin `tesoro`, el objeto no se roba; si lo lleva el grupo, tampoco.
    let mut sin_tesoro = Ficticio::nuevo(&[], 1);
    sin_tesoro.tesoro = false;
    assert_eq!(
        misiones_posibles(&sin_tesoro.mundo(), &grupo),
        vec![Mision::Matar(actor(2))]
    );
    let llevado = Ficticio::nuevo(&[], 1)
        .con(
            TipoRelacion::LlevadoPor,
            ExtremoRelacion::Objeto(objeto()),
            a(1),
        )
        .mundo();
    assert_eq!(
        misiones_posibles(&llevado, &grupo),
        vec![Mision::Matar(actor(2))]
    );
}

#[test]
fn reglas_de_presencia() {
    use participantes::{Papel, Participante, deducir_participantes};
    // El jefe es 2. 3 es su guardia; 4, sirviente guerrero; 5, sirviente
    // navegante; 6, sirviente sin oficio; 7, sin relación; 8, guardia de
    // otro.
    let m = Ficticio::nuevo(&[], 7)
        .con(TipoRelacion::GuardiaDe, a(3), a(2))
        .con(TipoRelacion::Sirviente, a(4), a(2))
        .con(TipoRelacion::Sirviente, a(5), a(2))
        .con(TipoRelacion::Sirviente, a(6), a(2))
        .con(TipoRelacion::GuardiaDe, a(8), a(7))
        .rasgo(4, "guerrero")
        .rasgo(5, "navegante")
        .mundo();
    let s = situacion(Mision::Matar(actor(2)));
    // 3 es la guardia personal del jefe, salvo cuando él mismo es el jefe.
    let p = |actor_: usize, papel, jefe| Participante {
        identidad: Identidad::Actor(actor(actor_)),
        papel,
        jefe,
        escolta: actor_ == 3 && !jefe,
    };
    // Con el sorteo a favor, están los tres sirvientes.
    assert_eq!(
        deducir_participantes(&m, &s, &mut Fija(0)).unwrap(),
        vec![
            p(2, Papel::Defensor, true),
            p(3, Papel::Defensor, false),
            p(4, Papel::Defensor, false),
            p(5, Papel::Defensor, false),
            p(6, Papel::Presente, false),
        ]
    );
    // En contra, solo el jefe y su guardia.
    assert_eq!(
        deducir_participantes(&m, &s, &mut Fija(1)).unwrap(),
        vec![p(2, Papel::Defensor, true), p(3, Papel::Defensor, false)]
    );
    // En un rescate, el cautivo no es candidato y el captor es el jefe.
    let m = Ficticio::nuevo(&[], 2)
        .con(TipoRelacion::PrisioneroDe, a(2), a(3))
        .mundo();
    assert_eq!(
        deducir_participantes(&m, &situacion(Mision::Rescatar(actor(2))), &mut Fija(0)).unwrap(),
        vec![p(3, Papel::Defensor, true)]
    );
}

#[test]
fn a_lo_sumo_32_fichas_descartando_primero_a_los_posibles() {
    use participantes::deducir_participantes;
    // El jefe (2), 28 guardias (3 a 30) y 4 sirvientes guerreros (31 a 34):
    // con el grupo de dos caben 30.
    let mut f = Ficticio::nuevo(&[], 33);
    for g in 3..=30 {
        f = f.con(TipoRelacion::GuardiaDe, a(g), a(2));
    }
    for s in 31..=34 {
        f = f
            .con(TipoRelacion::Sirviente, a(s), a(2))
            .rasgo(s, "guerrero");
    }
    let m = f.mundo();
    let ps = deducir_participantes(&m, &situacion(Mision::Matar(actor(2))), &mut Fija(0)).unwrap();
    assert_eq!(ps.len(), 30);
    // Quedan el jefe, los 28 guardias y el sirviente de menor id.
    assert_eq!(
        ps.last().map(|p| p.identidad),
        Some(Identidad::Actor(actor(31)))
    );
    let e = Encuentro::generar(
        &m,
        &ClasesPersonaje::de_prueba(),
        &situacion(Mision::Matar(actor(2))),
        0,
        &mut Fija(0),
    )
    .unwrap();
    assert_eq!(e.fichas.len(), 32);
}

#[test]
fn la_fortuna_sale_del_tesoro_mas_grande_del_jefe() {
    use participantes::{Fortuna, fortuna};
    let de = |bienes: &[&'static [&'static str]]| {
        let f = bienes
            .iter()
            .fold(Ficticio::nuevo(&[], 2), |f, claves| f.bien(2, claves));
        fortuna(&f.mundo(), actor(2))
    };
    assert_eq!(de(&[]), Fortuna::Ninguna);
    // Un objeto que no es tesoro no cuenta.
    assert_eq!(de(&[&["grande"]]), Fortuna::Ninguna);
    assert_eq!(de(&[&["tesoro"]]), Fortuna::Modesta);
    assert_eq!(de(&[&["tesoro", "modesto"]]), Fortuna::Modesta);
    assert_eq!(de(&[&["tesoro", "grande"]]), Fortuna::Regular);
    assert_eq!(de(&[&["tesoro", "enorme"]]), Fortuna::Grande);
    assert_eq!(
        de(&[
            &["tesoro", "modesto"],
            &["tesoro", "enorme"],
            &["tesoro", "grande"]
        ]),
        Fortuna::Grande
    );
    // El tesoro de otro no es del jefe.
    let otro = Ficticio::nuevo(&[], 2)
        .bien(3, &["tesoro", "enorme"])
        .mundo();
    assert_eq!(fortuna(&otro, actor(2)), Fortuna::Ninguna);
}

#[test]
fn la_fortuna_paga_guardias_y_sirvientes_genericos() {
    use participantes::{Papel, deducir_participantes};
    let genericos = |claves: &'static [&'static str], azar: usize| {
        let m = Ficticio::nuevo(&[], 2)
            .con(TipoRelacion::GuardiaDe, a(3), a(2))
            .bien(2, claves)
            .mundo();
        let ps = deducir_participantes(&m, &situacion(Mision::Matar(actor(2))), &mut Fija(azar))
            .unwrap();
        let cuenta = |clase, papel| {
            ps.iter()
                .filter(|p| {
                    matches!(p.identidad, Identidad::Generico { clase: c, .. } if c == clase)
                        && p.papel == papel
                })
                .count()
        };
        (
            cuenta(ClaseGenerico::Guardia, Papel::Defensor),
            cuenta(ClaseGenerico::Sirviente, Papel::Presente),
            ps,
        )
    };
    assert_eq!(genericos(&["grande"], 0).0, 0);
    let (g, s, ps) = genericos(&["tesoro"], 0);
    assert_eq!((g, s), (2, 2));
    // Van después de los actores, numerados desde 1.
    assert_eq!(ps[0].identidad, Identidad::Actor(actor(2)));
    assert_eq!(ps[1].identidad, Identidad::Actor(actor(3)));
    assert_eq!(
        ps[2].identidad,
        Identidad::Generico {
            clase: ClaseGenerico::Guardia,
            numero: 1
        }
    );
    assert_eq!(genericos(&["tesoro", "grande"], 0).0, 5);
    let (g, s, _) = genericos(&["tesoro", "enorme"], 0);
    assert_eq!((g, s), (8, 8));
    // Un jefe muerto no le paga a nadie.
    let mut f = Ficticio::nuevo(&[], 2).bien(2, &["tesoro", "enorme"]);
    f.muertos = vec![2];
    let robo = deducir_participantes(
        &f.mundo(),
        &situacion(Mision::Robar(objeto())),
        &mut Fija(0),
    );
    assert!(robo.unwrap().is_empty());
    // No dependen del sorteo de los sirvientes con nombre.
    assert_eq!(genericos(&["tesoro", "enorme"], 1).0, 8);
    // La misma semilla da los mismos participantes.
    let m = Ficticio::nuevo(&[], 4)
        .con(TipoRelacion::Sirviente, a(3), a(2))
        .con(TipoRelacion::Sirviente, a(4), a(2))
        .bien(2, &["tesoro", "grande"])
        .mundo();
    let s = situacion(Mision::Matar(actor(2)));
    for semilla in 0..8 {
        assert_eq!(
            deducir_participantes(&m, &s, &mut Lcg(semilla)).unwrap(),
            deducir_participantes(&m, &s, &mut Lcg(semilla)).unwrap()
        );
    }
}

#[test]
fn el_limite_de_32_descarta_primero_a_los_genericos() {
    use participantes::deducir_participantes;
    // El jefe (2), 22 guardias (3 a 24) y una gran fortuna: 8 guardias y 8
    // sirvientes genéricos. Con el grupo de dos caben 30: se van los 8
    // sirvientes y 1 guardia genérico.
    let mut f = Ficticio::nuevo(&[], 23).bien(2, &["tesoro", "enorme"]);
    for g in 3..=24 {
        f = f.con(TipoRelacion::GuardiaDe, a(g), a(2));
    }
    let ps = deducir_participantes(
        &f.mundo(),
        &situacion(Mision::Matar(actor(2))),
        &mut Fija(0),
    )
    .unwrap();
    assert_eq!(ps.len(), 30);
    assert!(ps.iter().all(|p| !matches!(
        p.identidad,
        Identidad::Generico {
            clase: ClaseGenerico::Sirviente,
            ..
        }
    )));
    assert_eq!(
        ps.last().map(|p| p.identidad),
        Some(Identidad::Generico {
            clase: ClaseGenerico::Guardia,
            numero: 7
        })
    );
}

#[test]
fn los_guardias_genericos_pelean_y_los_sirvientes_no() {
    for (rasgos_lugar, disciplinados) in [(&["civilizado"][..], true), (&[][..], false)] {
        let m = Ficticio::nuevo(rasgos_lugar, 1)
            .con(
                TipoRelacion::Gobierna,
                a(2),
                ExtremoRelacion::Lugar(lugar(0)),
            )
            .bien(2, &["tesoro"])
            .mundo();
        let e = Encuentro::generar(
            &m,
            &ClasesPersonaje::de_prueba(),
            &situacion(Mision::Matar(actor(2))),
            0,
            &mut Fija(0),
        )
        .unwrap();
        let (sirvientes, guardias): (Vec<_>, Vec<_>) = e
            .fichas
            .iter()
            .filter(|f| f.actor().is_none() && !f.de_la_calle())
            .partition(|f| f.presente);
        // Dos guardias que pelean y dos sirvientes que no.
        assert_eq!(
            (guardias.len(), sirvientes.len()),
            (2, 2),
            "{rasgos_lugar:?}"
        );
        assert!(guardias.iter().all(|f| !f.aliado && f.pelea()));
        assert!(
            sirvientes
                .iter()
                .all(|f| !f.aliado && f.puede_actuar() && !f.pelea())
        );
        assert!(
            guardias.iter().all(|f| f.disciplinado == disciplinados),
            "{rasgos_lugar:?} {:?}",
            e.tipo
        );
    }
}

/// El palacio de 2, que gobierna una ciudad, con un tesoro guardado.
fn palacio() -> Ficticio {
    Ficticio::nuevo(&["civilizado"], 3).con(
        TipoRelacion::Gobierna,
        a(2),
        ExtremoRelacion::Lugar(lugar(0)),
    )
}

/// El espacio donde empieza cada defensor, por nombre.
fn espacios_de_los_defensores(e: &Encuentro) -> Vec<(Identidad, String)> {
    e.fichas
        .iter()
        .filter(|f| !f.aliado && !f.cautivo && !f.de_la_calle())
        .map(|f| {
            let espacio = e.espacio_en(f.posicion).unwrap();
            (
                f.identidad,
                e.contexto.espacios[usize::from(espacio.0)].nombre.clone(),
            )
        })
        .collect()
}

#[test]
fn la_guardia_personal_esta_junto_al_jefe_aunque_falten_centinelas() {
    let m = palacio().con(TipoRelacion::GuardiaDe, a(3), a(2)).mundo();
    for semilla in 0..4 {
        let e = Encuentro::generar(
            &m,
            &ClasesPersonaje::de_prueba(),
            &situacion(Mision::Matar(actor(2))),
            semilla,
            &mut Fija(0),
        )
        .unwrap();
        let espacios = espacios_de_los_defensores(&e);
        assert!(
            espacios.iter().all(|(_, n)| n == "sala de honor"),
            "{espacios:?}"
        );
    }
}

#[test]
fn el_calabozo_se_vigila_solo_si_hay_prisioneros() {
    // Cinco guardias genéricos: con prisioneros, el cuarto va al calabozo;
    // sin ellos, nadie.
    for prisionero in [false, true] {
        let mut f = palacio().bien(2, &["tesoro", "grande"]);
        if prisionero {
            f = f.con(TipoRelacion::PrisioneroDe, a(4), a(2));
        }
        let m = f.mundo();
        for semilla in 0..4 {
            let e = Encuentro::generar(
                &m,
                &ClasesPersonaje::de_prueba(),
                &situacion(Mision::Matar(actor(2))),
                semilla,
                &mut Fija(0),
            )
            .unwrap();
            let en_el_calabozo = espacios_de_los_defensores(&e)
                .iter()
                .filter(|(i, n)| {
                    matches!(
                        i,
                        Identidad::Generico {
                            clase: ClaseGenerico::Guardia,
                            ..
                        }
                    ) && n == "calabozo"
                })
                .count();
            assert_eq!(en_el_calabozo, usize::from(prisionero), "semilla {semilla}");
        }
    }
}

#[test]
fn el_reparto_no_depende_de_la_mision() {
    // Un prisionero (4) y el tesoro del lugar: se puede matar, robar y
    // rescatar en el mismo palacio.
    let m = palacio()
        .con(TipoRelacion::PrisioneroDe, a(4), a(2))
        .bien(2, &["tesoro", "grande"])
        .mundo();
    for semilla in 0..3 {
        let puestos = |mision| {
            let e = Encuentro::generar(
                &m,
                &ClasesPersonaje::de_prueba(),
                &situacion(mision),
                semilla,
                &mut Fija(0),
            )
            .unwrap();
            let mut ps: Vec<(Identidad, Posicion)> = e
                .fichas
                .iter()
                .filter(|f| !f.aliado && !f.cautivo)
                // Los sirvientes no: donde empieza a trabajar uno le deja
                // lugar a lo que se guarda, y eso sí depende de la misión.
                .filter(|f| {
                    !matches!(
                        f.identidad,
                        Identidad::Generico {
                            clase: ClaseGenerico::Sirviente,
                            ..
                        }
                    )
                })
                .filter_map(|f| Some((f.identidad, e.vigia(f.id)?.rutina()[0].en)))
                .collect();
            ps.sort();
            ps
        };
        let matar = puestos(Mision::Matar(actor(2)));
        assert_eq!(matar, puestos(Mision::Robar(objeto())), "semilla {semilla}");
        assert_eq!(
            matar,
            puestos(Mision::Rescatar(actor(4))),
            "semilla {semilla}"
        );
    }
}

#[test]
fn generar_valida_la_mision() {
    let mut f = Ficticio::nuevo(&[], 2);
    f.fuera = vec![2];
    f.muertos = vec![3];
    let m = f.mundo();
    let generar = |mision| {
        Encuentro::generar(
            &m,
            &ClasesPersonaje::de_prueba(),
            &situacion(mision),
            1,
            &mut Lcg(0),
        )
    };
    let detalle = |r: Result<Encuentro, ErrorEncuentro>| match r {
        Err(ErrorEncuentro::ReferenciaInvalida { detalle, .. }) => detalle,
        otro => panic!("{otro:?}"),
    };
    assert_eq!(
        detalle(generar(Mision::Matar(actor(2)))),
        "blanco fuera del lugar"
    );
    assert_eq!(detalle(generar(Mision::Matar(actor(3)))), "blanco muerto");
    assert_eq!(
        detalle(generar(Mision::Matar(actor(1)))),
        "blanco del grupo"
    );
    let m = Ficticio::nuevo(&[], 2).mundo();
    let r = Encuentro::generar(
        &m,
        &ClasesPersonaje::de_prueba(),
        &situacion(Mision::Rescatar(actor(2))),
        1,
        &mut Lcg(0),
    );
    assert_eq!(detalle(r), "cautivo sin captor");
}

#[test]
fn el_mismo_lugar_da_el_mismo_terreno() {
    for rasgos in [&["civilizado"][..], &["boscoso"], &["rocoso"], &[]] {
        let m = Ficticio::nuevo(rasgos, 3)
            .con(
                TipoRelacion::Gobierna,
                a(2),
                ExtremoRelacion::Lugar(lugar(0)),
            )
            .con(TipoRelacion::GuardiaDe, a(3), a(2))
            .con(TipoRelacion::GuardiaDe, a(4), a(2))
            .mundo();
        let s = situacion(Mision::Matar(actor(2)));
        let uno =
            Encuentro::generar(&m, &ClasesPersonaje::de_prueba(), &s, 77, &mut Lcg(1)).unwrap();
        let otro =
            Encuentro::generar(&m, &ClasesPersonaje::de_prueba(), &s, 77, &mut Lcg(9)).unwrap();
        assert_eq!(uno.celdas, otro.celdas, "{rasgos:?}");
        assert_eq!(uno.contexto, otro.contexto, "{rasgos:?}");
        assert_eq!(uno.tipo, tipo::deducir_tipo(&m, &s));
    }
    // En el descampado, otra semilla de lugar da otra disposición.
    let m = Ficticio::nuevo(&[], 1).mundo();
    let s = situacion(Mision::Matar(actor(2)));
    let primero = Encuentro::generar(&m, &ClasesPersonaje::de_prueba(), &s, 0, &mut Lcg(0))
        .unwrap()
        .celdas;
    assert!((1..8).any(|semilla| {
        Encuentro::generar(&m, &ClasesPersonaje::de_prueba(), &s, semilla, &mut Lcg(0))
            .unwrap()
            .celdas
            != primero
    }));
}

/// En el descampado no hay gente propia (si la hubiera, sería un
/// campamento): pelea el jefe solo, si está.
#[test]
fn el_descampado_se_genera_con_cualquier_semilla() {
    for rasgos in [&[][..], &["rocoso"], &["arido"]] {
        let m = Ficticio::nuevo(rasgos, 4)
            .con(TipoRelacion::PrisioneroDe, a(2), a(3))
            .mundo();
        for semilla in 0..64 {
            for mision in [
                Mision::Matar(actor(2)),
                Mision::Rescatar(actor(2)),
                Mision::Robar(objeto()),
            ] {
                let e = Encuentro::generar(
                    &m,
                    &ClasesPersonaje::de_prueba(),
                    &situacion(mision),
                    semilla,
                    &mut Lcg(semilla),
                )
                .unwrap_or_else(|e| panic!("{rasgos:?} {semilla} {mision:?}: {e:?}"));
                assert_eq!(e.tipo.terreno, Terreno::Descampado);
                assert_eq!(e.tipo.asentamiento, Asentamiento::Ninguno);
                assert_eq!(e.validar_geometria(), Ok(()));
            }
        }
    }
}

/// Un guardia apostado: (x, y) del primer paso de su rutina, si hace ronda y
/// hacia dónde mira.
type Apostado = ((u16, u16), bool, (i8, i8));

fn apostados(e: &Encuentro) -> Vec<Apostado> {
    e.fichas
        .iter()
        .filter_map(|f| {
            let v = e.vigia(f.id)?;
            let p = v.rutina()[0].en;
            Some(((p.x, p.y), v.de_ronda(), v.mirada))
        })
        .collect()
}

#[test]
fn el_campamento_tiene_centinelas_en_los_pasos_y_un_guardaespaldas() {
    let m = Ficticio::nuevo(&[], 6).mundo();
    let defensores: Vec<_> = (3..6).map(actor).collect();
    for semilla in 0..8 {
        let e = Encuentro::fijo_matar(
            &m,
            &[actor(0), actor(1)],
            actor(2),
            &defensores,
            &mut Lcg(semilla),
            RecetaDePrueba::Prueba(MapaPrueba::CAMPAMENTO),
        )
        .unwrap();
        // Los pasos son los dos huecos del barranco, rodeo uno del otro.
        let pasos = &e.contexto.pasos;
        assert_eq!(pasos.len(), 2);
        assert!(
            pasos
                .iter()
                .all(|p| p.ancho == 2 && p.casillas.iter().all(|c| c.x == 20))
        );
        assert_eq!(pasos[0].rodeos, vec![pasos[1].id]);
        let (norte, sur) = (pasos[0].casillas[0].y, pasos[1].casillas[0].y);
        // El jefe junto al fuego, mirando hacia el oeste. Los tres guardias
        // se reparten de a uno: un centinela a dos pasos del primer hueco,
        // mirándolo; un guardaespaldas junto al jefe, mirando como él
        // (los huecos son también los accesos del campamento, y ya tienen
        // centinela); y otro centinela en el segundo hueco.
        let a = apostados(&e);
        assert_eq!(a.len(), 4, "semilla {semilla}");
        assert_eq!((a[0].0, a[0].1, a[0].2.0), ((27, 8), false, -1));
        assert_eq!(a[1], ((23, norte), false, (-1, 0)));
        let junto = a[2].0;
        assert_eq!(
            (
                27u16.abs_diff(junto.0).max(8u16.abs_diff(junto.1)),
                a[2].1,
                a[2].2
            ),
            (1, false, a[0].2)
        );
        assert_eq!(a[3], ((23, sur), false, (-1, 0)));
    }
}

#[test]
fn el_palacio_reparte_la_guardia_por_roles() {
    let m = Ficticio::nuevo(&[], 8).mundo();
    let defensores: Vec<_> = (3..9).map(actor).collect();
    let e = Encuentro::fijo_matar(
        &m,
        &[actor(0), actor(1)],
        actor(2),
        &defensores,
        &mut Lcg(0),
        RecetaDePrueba::Prueba(MapaPrueba::Palacio),
    )
    .unwrap();
    let puestos: Vec<_> = apostados(&e).into_iter().map(|(p, r, _)| (p, r)).collect();
    assert_eq!(
        puestos,
        vec![
            // El jefe, en el salón del objetivo.
            ((27, 8), false),
            // De a uno, entradas y guardaespaldas: la puerta principal, el
            // arco, el pasillo de servicio, la puerta lateral, la ronda de la
            // sala intermedia (espacio de paso) y uno junto al jefe.
            ((14, 8), false),
            ((24, 8), false),
            ((14, 14), false),
            ((24, 2), false),
            ((13, 14), true),
            ((26, 9), false),
        ]
    );
    // Los pasos son las cuatro aberturas, con su rodeo en la misma pared.
    let mut huecos: Vec<_> = e
        .contexto
        .pasos
        .iter()
        .map(|p| (p.casillas[0].x, p.casillas[0].y, p.rodeos.len()))
        .collect();
    huecos.sort();
    assert_eq!(
        huecos,
        vec![(11, 8, 1), (11, 14, 1), (21, 2, 1), (21, 8, 1)]
    );
}

#[test]
fn al_llegar_el_grupo_conoce_solo_lo_que_ve() {
    let m = Ficticio::nuevo(&[], 3).mundo();
    let mut e = Encuentro::fijo_matar(
        &m,
        &[actor(0), actor(1)],
        actor(2),
        &[actor(3)],
        &mut Lcg(0),
        RecetaDePrueba::Prueba(MapaPrueba::Recinto),
    )
    .unwrap();
    assert_eq!(e.espacios_descubiertos, BTreeSet::from([IdEspacio(0)]));
    assert!(!e.descubierta);
    // Asomado a la brecha, ve el otro lado.
    e.fichas[0].posicion = Posicion { x: 14, y: 8, z: 1 };
    e.asomarse();
    assert!(e.espacios_descubiertos.contains(&IdEspacio(1)));
}

/// I7 (contrato 15): con defensores además del jefe, cada acceso del espacio
/// del blanco tiene su puesto, hasta agotar los defensores. Para cada
/// terreno, con y sin gobierno (palacio en la ciudad), y cada misión. Los
/// guardias (`GuardiaDe` del actor 2) hacen de cualquier otro terreno un
/// campamento.
#[test]
fn un_puesto_por_acceso_del_blanco() {
    let terrenos: [&[&'static str]; 7] = [
        &["civilizado"],
        &["boscoso"],
        &["montanoso"],
        &["costero"],
        &["pantanoso"],
        &["fluvial"],
        &[],
    ];
    for rasgos in terrenos {
        for gobierna in [false, true] {
            // Sin defensores además del jefe, I7 no pide nada.
            for n in [1usize, 3] {
                let mut f = Ficticio::nuevo(rasgos, 6)
                    .con(TipoRelacion::PrisioneroDe, a(7), a(2))
                    .con(
                        TipoRelacion::LlevadoPor,
                        ExtremoRelacion::Objeto(objeto()),
                        a(2),
                    );
                if gobierna {
                    f = f.con(
                        TipoRelacion::Gobierna,
                        a(2),
                        ExtremoRelacion::Lugar(lugar(0)),
                    );
                }
                for g in 3..3 + n {
                    f = f.con(TipoRelacion::GuardiaDe, a(g), a(2));
                }
                let m = f.mundo();
                for semilla in 0..8 {
                    for mision in [
                        Mision::Matar(actor(2)),
                        Mision::Rescatar(actor(7)),
                        Mision::Robar(objeto()),
                    ] {
                        let s = situacion(mision);
                        let e = Encuentro::generar(
                            &m,
                            &ClasesPersonaje::de_prueba(),
                            &s,
                            semilla,
                            &mut Lcg(semilla),
                        )
                        .unwrap_or_else(|e| {
                            panic!("{rasgos:?} {gobierna} {semilla} {n} {mision:?}: {e:?}")
                        });
                        let guardias = e
                            .fichas
                            .iter()
                            .filter(|f| !f.aliado && !f.de_la_calle())
                            .count();
                        assert_eq!(guardias, n + 1, "el jefe y sus guardias");
                        // El blanco es el espacio del jefe, el actor 2.
                        let jefe = e
                            .fichas
                            .iter()
                            .find(|f| f.actor() == Some(actor(2)))
                            .unwrap();
                        let blanco = e.espacio_en(jefe.posicion).unwrap();
                        let accesos = e.accesos_del_blanco(blanco);
                        let en_el_blanco = e
                            .fichas
                            .iter()
                            .filter_map(|f| e.vigia(f.id))
                            .filter(|v| e.espacio_en(v.rutina()[0].en) == Some(blanco))
                            .count();
                        // Uno es el jefe; el resto cubre los accesos.
                        assert!(
                            en_el_blanco.saturating_sub(1)
                                >= accesos.min(guardias.saturating_sub(1)),
                            "{rasgos:?} {gobierna} {semilla} {n} {mision:?}: \
                             {en_el_blanco} en el blanco, {accesos} accesos, {guardias} guardias"
                        );
                    }
                }
            }
        }
    }
}

#[test]
#[ignore = "diagnóstico: cargo test -p desert-tiger-core dibujar_recetas -- --ignored --nocapture"]
fn dibujar_recetas() {
    let vista = |p: &plano::Plano| -> String {
        let mut t = String::new();
        for y in 0..p.alto {
            for x in 0..p.ancho {
                let arriba = (0..p.altura)
                    .rev()
                    .find_map(|z| match p.celdas_en(x, y, z) {
                        Some(Celda::Aire) | None => None,
                        Some(c) => Some((z, c)),
                    });
                let q = |z| Posicion { x, y, z };
                t.push(match arriba {
                    _ if p
                        .puntos
                        .get(&plano::Punto::Honor)
                        .is_some_and(|h| h.x == x && h.y == y) =>
                    {
                        'H'
                    }
                    _ if p.entrada.x == x && p.entrada.y == y => 'E',
                    Some((_, Celda::Agua(_))) => '~',
                    Some((_, Celda::Muro)) => '#',
                    Some((z, _))
                        if p.contexto
                            .conexiones
                            .iter()
                            .any(|c| c.recorrido.contains(&q(z + 1))) =>
                    {
                        '+'
                    }
                    Some(_) => '.',
                    None => ' ',
                });
            }
            t.push('\n');
        }
        t
    };
    let casos = [
        (
            "viejo puerto, blanco al agua",
            recetas::Receta::Calles(Barrio::Viejo, Frente::Agua),
            BTreeSet::from([Ambiente::Costero, Ambiente::Ciudad]),
        ),
        (
            "ordenado puerto",
            recetas::Receta::Calles(Barrio::Ordenado, Frente::Plaza),
            BTreeSet::from([Ambiente::Costero, Ambiente::Ciudad]),
        ),
        (
            "viejo muelle, blanco al agua",
            recetas::Receta::Calles(Barrio::Viejo, Frente::Agua),
            BTreeSet::from([Ambiente::Costero]),
        ),
        (
            "palacio puerto",
            recetas::Receta::Palacio(Barrio::Viejo),
            BTreeSet::from([Ambiente::Costero, Ambiente::Ciudad]),
        ),
    ];
    let casos = casos.into_iter().chain([
        (
            "gran puerto",
            recetas::Receta::GranPuerto(super::recetas::gran_puerto::Puesto::Barco),
            BTreeSet::new(),
        ),
        (
            "fuerte en descampado",
            recetas::Receta::Fuerte(Terreno::Descampado),
            BTreeSet::new(),
        ),
    ]);
    for (nombre, receta, ambiente) in casos {
        let p = receta.construir(&ambiente, &mut Lcg(3)).unwrap();
        println!("{nombre}\n{}", vista(&p));
    }
}

/// Casillas a las que se llega caminando desde `desde`, sin pisar `vedadas`.
fn alcanzables(e: &Encuentro, desde: Posicion, vedadas: &BTreeSet<Posicion>) -> BTreeSet<Posicion> {
    let mut vistos = BTreeSet::from([desde]);
    let mut cola = vec![desde];
    while let Some(q) = cola.pop() {
        for v in e.vecinos(q) {
            if !vedadas.contains(&v) && vistos.insert(v) {
                cola.push(v);
            }
        }
    }
    vistos
}

fn ambientes() -> [BTreeSet<Ambiente>; 4] {
    [
        BTreeSet::new(),
        BTreeSet::from([Ambiente::Costero]),
        BTreeSet::from([Ambiente::Fluvial, Ambiente::Mercado]),
        BTreeSet::from([Ambiente::Costero, Ambiente::Ciudad, Ambiente::Mercado]),
    ]
}

/// El borde donde queda la entrada: 0 oeste, 1 este, 2 norte, 3 sur.
fn borde(p: &plano::Plano) -> u8 {
    match p.entrada {
        q if q.x == 0 => 0,
        q if q.x == p.ancho - 1 => 1,
        q if q.y == 0 => 2,
        _ => 3,
    }
}

#[test]
fn las_calles_se_generan_con_cualquier_semilla() {
    let con_rio = [
        BTreeSet::from([Ambiente::Costero, Ambiente::Fluvial, Ambiente::Puerto]),
        BTreeSet::from([Ambiente::Fluvial, Ambiente::Muelle]),
    ];
    for ambiente in ambientes().into_iter().chain(con_rio) {
        let mut bordes = BTreeSet::new();
        for semilla in 0..48 {
            let barrio = [Barrio::Viejo, Barrio::Ordenado][semilla as usize % 2];
            let frente = [Frente::Plaza, Frente::Plaza, Frente::Agua][semilla as usize % 3];
            let p = recetas::Receta::Calles(barrio, frente)
                .construir(&ambiente, &mut Lcg(semilla))
                .unwrap_or_else(|e| panic!("{ambiente:?} {semilla}: {e:?}"));
            let otra = recetas::Receta::Calles(barrio, frente)
                .construir(&ambiente, &mut Lcg(semilla))
                .unwrap();
            assert_eq!(p.celdas, otra.celdas, "la misma semilla, el mismo plano");
            bordes.insert(borde(&p));
            // El río cruza de borde a borde, o llega al mar (plan 076).
            if ambiente.contains(&Ambiente::Fluvial) {
                let hay = |x: u16, y: u16, agua: fn(Agua) -> bool| {
                    (0..p.altura).any(|z| {
                        matches!(p.celda(Posicion { x, y, z }), Some(Celda::Agua(a)) if agua(a))
                    })
                };
                let rio = |x, y| hay(x, y, |a| matches!(a, Agua::Rio(_)));
                let (w, h) = (p.ancho, p.alto);
                let norte = (0..w).any(|x| rio(x, 0));
                let sur = (0..w).any(|x| rio(x, h - 1));
                let oeste = (0..h).any(|y| rio(0, y));
                let este = (0..h).any(|y| rio(w - 1, y));
                let al_mar = (1..w - 1).any(|x| {
                    (1..h - 1).any(|y| {
                        rio(x, y)
                            // Con las diagonales: los pilotes de la pasarela
                            // tapan casillas sueltas de la boca.
                            && (x - 1..=x + 1)
                                .any(|a| (y - 1..=y + 1).any(|b| hay(a, b, |a| a == Agua::Mar)))
                    })
                });
                let cruza = (norte && sur) || (oeste && este);
                let llega = (norte || sur || oeste || este) && al_mar;
                assert!(cruza || llega, "{ambiente:?} {semilla}: el río no cruza");
            }
            let honor = p.puntos[&plano::Punto::Honor];
            let (entrada, adentro, afuera) = (p.entrada, p.espacio_blanco, p.espacio_entrada);
            // Más de un camino a la plaza: dos accesos o uno ancho.
            let anchos: Vec<usize> = p
                .contexto
                .conexiones
                .iter()
                .filter(|c| (c.desde, c.hasta) == (afuera, adentro))
                .map(|c| c.recorrido.len())
                .collect();
            let accesos = if anchos.iter().any(|&a| a >= 3) {
                2
            } else {
                anchos.len()
            };
            let e = Encuentro::desde_plano_de_prueba(p);
            assert_eq!(e.validar_geometria(), Ok(()), "{ambiente:?} {semilla}");
            let alcanzadas = alcanzables(&e, entrada, &BTreeSet::new());
            assert!(
                alcanzadas.contains(&honor),
                "{ambiente:?} {semilla}: la plaza no se alcanza"
            );
            // En el barrio viejo se sube: a una terraza o a una meseta.
            assert!(
                barrio == Barrio::Ordenado || alcanzadas.iter().any(|q| q.z >= entrada.z + 3),
                "{ambiente:?} {semilla}: nada en alto se alcanza"
            );
            assert!(
                accesos >= 2,
                "{ambiente:?} {semilla}: {accesos} calles a la plaza"
            );
        }
        assert!(
            bordes.len() >= 3,
            "{ambiente:?}: la entrada siempre en {bordes:?}"
        );
    }
}

#[test]
fn el_palacio_tiene_tres_entradas_y_tres_niveles() {
    for ambiente in ambientes() {
        let mut bordes = BTreeSet::new();
        for semilla in 0..48 {
            let barrio = [Barrio::Viejo, Barrio::Ordenado][semilla as usize % 2];
            let p = recetas::Receta::Palacio(barrio)
                .construir(&ambiente, &mut Lcg(semilla))
                .unwrap_or_else(|e| panic!("{ambiente:?} {semilla}: {e:?}"));
            let otra = recetas::Receta::Palacio(barrio)
                .construir(&ambiente, &mut Lcg(semilla))
                .unwrap();
            assert_eq!(p.celdas, otra.celdas, "la misma semilla, el mismo plano");
            bordes.insert(borde(&p));
            let caso = format!("{ambiente:?} {semilla}");
            let punto = |k| p.puntos[&k];
            let (honor, tesoro, cautiverio) = (
                punto(plano::Punto::Honor),
                punto(plano::Punto::Tesoro),
                punto(plano::Punto::Cautiverio),
            );
            let nombre = |id: IdEspacio| p.contexto.espacios[usize::from(id.0)].nombre.clone();
            let calle = |id: IdEspacio| nombre(id).starts_with("calle");
            // Las entradas: lo que une una calle con otro lugar.
            let entradas: Vec<Vec<Posicion>> = p
                .contexto
                .conexiones
                .iter()
                .filter(|c| !c.salida && calle(c.desde) != calle(c.hasta))
                .filter(|c| {
                    [c.desde, c.hasta]
                        .iter()
                        .any(|e| p.asentamiento.contains(e) || nombre(*e) == "alcantarilla")
                })
                .map(|c| c.recorrido.clone())
                .collect();
            assert_eq!(
                entradas.len(),
                3,
                "{caso}: principal, servicio y alcantarilla"
            );
            let escaleras_arriba: Vec<Vec<Posicion>> = p
                .contexto
                .conexiones
                .iter()
                .filter(|c| {
                    nombre(c.desde) == "aposentos del señor"
                        || nombre(c.hasta) == "aposentos del señor"
                })
                .map(|c| c.recorrido.clone())
                .collect();
            let patio = p
                .contexto
                .espacios
                .iter()
                .find(|e| e.nombre == "patio")
                .cloned()
                .unwrap();
            let entrada = p.entrada;
            let e = Encuentro::desde_plano_de_prueba(p);
            assert_eq!(e.validar_geometria(), Ok(()), "{caso}");
            let nada = BTreeSet::new();
            let todo = alcanzables(&e, entrada, &nada);
            for q in [honor, tesoro, cautiverio] {
                assert!(todo.contains(&q), "{caso}: no se llega a {q:?}");
            }
            // Tres niveles, y el calabozo abajo.
            for z in [1, 4, 7] {
                assert!(todo.iter().any(|q| q.z == z), "{caso}: nada en z {z}");
            }
            assert_eq!(cautiverio.z, 1, "{caso}");
            // Son tres entradas distintas: sin cualquiera de ellas se sigue
            // llegando, y sin las tres no.
            for (i, cerrada) in entradas.iter().enumerate() {
                let vedadas = cerrada.iter().copied().collect();
                assert!(
                    alcanzables(&e, entrada, &vedadas).contains(&honor),
                    "{caso}: sin la entrada {i} no se llega"
                );
            }
            let todas = entradas.iter().flatten().copied().collect();
            assert!(!alcanzables(&e, entrada, &todas).contains(&honor), "{caso}");
            // Se llega a la sala de honor sin pisar el patio.
            let patio: BTreeSet<Posicion> = todo
                .iter()
                .copied()
                .filter(|q| e.espacio_en(*q).is_some_and(|id| id == patio.id))
                .collect();
            assert!(
                alcanzables(&e, entrada, &patio).contains(&honor),
                "{caso}: solo se llega cruzando el patio"
            );
            // El primer piso tiene dos escaleras: sin cualquiera de ellas se
            // sigue bajando.
            assert_eq!(escaleras_arriba.len(), 2, "{caso}");
            let arriba = *todo.iter().find(|q| q.z == 7).unwrap();
            for escalera in &escaleras_arriba {
                // Se veda el escalón del medio, que no es de ningún piso.
                let vedadas = BTreeSet::from([escalera[1], escalera[2]]);
                assert!(
                    alcanzables(&e, arriba, &vedadas).contains(&honor),
                    "{caso}: sin una escalera, el primer piso es una trampa"
                );
            }
        }
        assert!(
            bordes.len() >= 3,
            "{ambiente:?}: la entrada siempre en {bordes:?}"
        );
    }
}

/// El relieve visto desde arriba: la altura donde se para una ficha (0, 1
/// o 2), `/` en el escalón de una rampa, `#` roca o muro, `~` hueco.
fn relieve(p: &plano::Plano) -> String {
    let e = Encuentro::desde_plano_de_prueba(p.clone());
    let mut s = String::new();
    for y in 0..p.alto {
        for x in 0..p.ancho {
            let pie = (1..p.altura - 1)
                .rev()
                .map(|z| Posicion { x, y, z })
                .find(|q| e.suelo(*q));
            let punto = pie.and_then(|q| p.puntos.iter().find(|(_, v)| **v == q).map(|(k, _)| *k));
            let roca = pie.is_some_and(|q| p.celdas_en(x, y, q.z - 1) == Some(Celda::Muro));
            let agua = |z| matches!(p.celdas_en(x, y, z), Some(Celda::Agua(_)));
            let c = match (pie, punto) {
                _ if roca => '#',
                (Some(q), None) if agua(q.z) => ',',
                (None, _) if (0..p.altura).any(agua) => '≈',
                (Some(q), _) if q == p.entrada => 'E',
                (_, Some(plano::Punto::Honor)) => 'H',
                (_, Some(plano::Punto::Tesoro)) => 'T',
                (_, Some(plano::Punto::Cautiverio)) => 'C',
                (Some(q), _) if (q.z + p.nivel).is_multiple_of(2) => '/',
                (Some(q), _) => char::from(b'0' + ((q.z - 1) / 2) as u8),
                (None, _) if (0..p.altura).all(|z| p.celdas_en(x, y, z) == Some(Celda::Aire)) => {
                    '~'
                }
                (None, _) => '#',
            };
            s.push(c);
        }
        s.push('\n');
    }
    s
}

fn ambientes_ladera() -> [BTreeSet<Ambiente>; 4] {
    [
        BTreeSet::new(),
        BTreeSet::from([Ambiente::Rocoso]),
        BTreeSet::from([Ambiente::RiscoEstrecho]),
        BTreeSet::from([Ambiente::Rocoso, Ambiente::RiscoEstrecho]),
    ]
}

/// Los carriles de las rampas, agrupados por rampa: los recorridos que
/// cambian de altura, juntos si sus escalones se tocan.
fn rampas(p: &plano::Plano) -> Vec<Vec<Vec<Posicion>>> {
    let mut grupos: Vec<Vec<Vec<Posicion>>> = vec![];
    for c in &p.contexto.conexiones {
        if c.recorrido.windows(2).all(|w| w[0].z == w[1].z) {
            continue;
        }
        let medio = c.recorrido[1];
        let junto = grupos.iter_mut().find(|g| {
            g.iter()
                .any(|r| r[1].x.abs_diff(medio.x) <= 1 && r[1].y.abs_diff(medio.y) <= 1)
        });
        match junto {
            Some(g) => g.push(c.recorrido.clone()),
            None => grupos.push(vec![c.recorrido.clone()]),
        }
    }
    grupos
}

#[test]
#[ignore = "diagnóstico: cargo test -p desert-tiger-core dibujar_laderas -- --ignored --nocapture"]
fn dibujar_laderas() {
    for semilla in 0..4 {
        for receta in [
            recetas::Receta::Ladera,
            recetas::Receta::Bosque,
            recetas::Receta::Costa,
            recetas::Receta::Ribera,
            recetas::Receta::Pantano,
            recetas::Receta::Campamento(Terreno::Pantano, Defensa::Elevada),
            recetas::Receta::Campamento(Terreno::Descampado, Defensa::Elevada),
            recetas::Receta::Campamento(Terreno::Bosque, Defensa::Cavada),
        ] {
            let ambiente = BTreeSet::from([Ambiente::Fluvial, Ambiente::AguasSomeras]);
            let p = receta.construir(&ambiente, &mut Lcg(semilla)).unwrap();
            println!("{receta:?} {semilla}\n{}", relieve(&p));
        }
    }
}

#[test]
fn la_ladera_tiene_alturas_y_rampas_con_cualquier_semilla() {
    for ambiente in ambientes_ladera() {
        let mut bordes = BTreeSet::new();
        for semilla in 0..48 {
            let caso = format!("{ambiente:?} {semilla}");
            let p = recetas::Receta::Ladera
                .construir(&ambiente, &mut Lcg(semilla))
                .unwrap_or_else(|e| panic!("{caso}: {e:?}"));
            let otra = recetas::Receta::Ladera
                .construir(&ambiente, &mut Lcg(semilla))
                .unwrap();
            assert_eq!(p.celdas, otra.celdas, "la misma semilla, el mismo plano");
            bordes.insert(borde(&p));
            let honor = p.puntos[&plano::Punto::Honor];
            let entrada = p.entrada;
            let rampas = rampas(&p);
            let e = Encuentro::desde_plano_de_prueba(p);
            assert_eq!(e.validar_geometria(), Ok(()), "{caso}");
            let todo = alcanzables(&e, entrada, &BTreeSet::new());
            assert!(todo.contains(&honor), "{caso}: no se llega al blanco");
            // Se llega caminando a dos o tres alturas.
            let alturas: BTreeSet<u16> = todo.iter().map(|q| q.z).filter(|z| z % 2 == 1).collect();
            assert!(
                (2..=3).contains(&alturas.len()),
                "{caso}: alturas {alturas:?}"
            );
            // Sin cualquiera de las rampas se sigue llegando.
            assert!(
                rampas.len() >= 2 * (alturas.len() - 1),
                "{caso}: {} rampas",
                rampas.len()
            );
            for rampa in &rampas {
                let ancho = if ambiente.contains(&Ambiente::RiscoEstrecho) {
                    1
                } else {
                    2
                };
                assert_eq!(
                    rampa.len(),
                    ancho,
                    "{caso}: rampa de {} carriles",
                    rampa.len()
                );
                let vedadas = rampa.iter().map(|r| r[1]).collect();
                assert!(
                    alcanzables(&e, entrada, &vedadas).contains(&honor),
                    "{caso}: sin la rampa en {:?} no se llega",
                    rampa[0][1]
                );
            }
        }
        assert!(
            bordes.len() >= 3,
            "{ambiente:?}: la entrada siempre en {bordes:?}"
        );
    }
}

#[test]
fn el_campamento_tiene_barranco_pasos_fogata_tienda_y_corral() {
    for ambiente in ambientes_ladera() {
        let mut bordes = BTreeSet::new();
        for semilla in 0..48 {
            let caso = format!("{ambiente:?} {semilla}");
            let p = recetas::Receta::Campamento(Terreno::Ladera, Defensa::Cavada)
                .construir(&ambiente, &mut Lcg(semilla))
                .unwrap_or_else(|e| panic!("{caso}: {e:?}"));
            let otra = recetas::Receta::Campamento(Terreno::Ladera, Defensa::Cavada)
                .construir(&ambiente, &mut Lcg(semilla))
                .unwrap();
            assert_eq!(p.celdas, otra.celdas, "la misma semilla, el mismo plano");
            bordes.insert(borde(&p));
            let punto = |k| p.puntos[&k];
            let (honor, tesoro, cautiverio) = (
                punto(plano::Punto::Honor),
                punto(plano::Punto::Tesoro),
                punto(plano::Punto::Cautiverio),
            );
            let pasos: Vec<Vec<Posicion>> = p
                .contexto
                .conexiones
                .iter()
                .filter(|c| (c.desde, c.hasta) == (p.espacio_entrada, p.espacio_blanco))
                .map(|c| c.recorrido.clone())
                .collect();
            assert!(
                (2..=3).contains(&pasos.len()),
                "{caso}: {} pasos",
                pasos.len()
            );
            let carril = if ambiente.contains(&Ambiente::RiscoEstrecho) {
                1
            } else {
                2
            };
            for paso in &pasos {
                assert_eq!(paso.len(), 2 * carril, "{caso}: puente de {paso:?}");
            }
            let entrada = p.entrada;
            let e = Encuentro::desde_plano_de_prueba(p);
            assert_eq!(e.validar_geometria(), Ok(()), "{caso}");
            let nada = BTreeSet::new();
            let todo = alcanzables(&e, entrada, &nada);
            for q in [honor, tesoro, cautiverio] {
                assert!(todo.contains(&q), "{caso}: no se llega a {q:?}");
            }
            // Son pasos distintos: sin cualquiera se sigue llegando, y sin
            // ninguno no.
            for (i, cerrado) in pasos.iter().enumerate() {
                let vedadas = cerrado.iter().copied().collect();
                assert!(
                    alcanzables(&e, entrada, &vedadas).contains(&honor),
                    "{caso}: sin el paso {i} no se llega"
                );
            }
            let todos = pasos.iter().flatten().copied().collect();
            assert!(!alcanzables(&e, entrada, &todos).contains(&honor), "{caso}");
            // El corral, apartado de la fogata; la tienda del jefe, cerca.
            let lejos = |q: Posicion| q.x.abs_diff(honor.x).max(q.y.abs_diff(honor.y));
            assert!(lejos(cautiverio) > lejos(tesoro), "{caso}");
        }
        assert!(
            bordes.len() >= 3,
            "{ambiente:?}: la entrada siempre en {bordes:?}"
        );
    }
}

#[test]
fn los_terrenos_y_sus_campamentos_se_generan_con_cualquier_semilla() {
    use recetas::Receta as R;
    let ambientes = [
        BTreeSet::new(),
        BTreeSet::from([Ambiente::Sombreado, Ambiente::Rocoso, Ambiente::Puerto]),
        BTreeSet::from([Ambiente::AguasSomeras, Ambiente::Fertil]),
        BTreeSet::from([
            Ambiente::AguasSomeras,
            Ambiente::Caudaloso,
            Ambiente::Fertil,
            Ambiente::Fluvial,
        ]),
        BTreeSet::from([Ambiente::Fluvial, Ambiente::Arido]),
    ];
    let mut recetas = vec![R::Bosque, R::Costa, R::Ribera, R::Pantano];
    recetas.extend(
        [
            Terreno::Bosque,
            Terreno::Costa,
            Terreno::Ribera,
            Terreno::Pantano,
            Terreno::Descampado,
        ]
        .into_iter()
        .flat_map(|t| {
            [
                R::Campamento(t, Defensa::Cavada),
                R::Campamento(t, Defensa::Elevada),
            ]
        }),
    );
    for receta in recetas {
        for ambiente in &ambientes {
            for semilla in 0..24 {
                let caso = format!("{receta:?} {ambiente:?} {semilla}");
                let p = receta
                    .construir(ambiente, &mut Lcg(semilla))
                    .unwrap_or_else(|e| panic!("{caso}: {e:?}"));
                let (entrada, puntos) = (p.entrada, p.puntos.clone());
                let e = Encuentro::desde_plano_de_prueba(p);
                assert_eq!(e.validar_geometria(), Ok(()), "{caso}");
                let todo = alcanzables(&e, entrada, &BTreeSet::new());
                for (k, q) in puntos {
                    assert!(todo.contains(&q), "{caso}: no se llega a {k:?}");
                }
            }
        }
    }
}

/// Los caminos de infiltración del palacio (contrato 20, §11.12): ventanas
/// en la fachada, la alcantarilla de ladrón con su reja con llave, y nadie
/// fijo en la reja salvo el carcelero en un rescate (§11.2).
#[test]
fn el_palacio_tiene_ventanas_y_una_alcantarilla_de_ladron() {
    // Sin prisionero no hay carcelero (contrato 20, §1).
    let mundo = |prisionero: bool| {
        let mut f = Ficticio::nuevo(&["civilizado"], 8)
            .con(
                TipoRelacion::Gobierna,
                a(2),
                ExtremoRelacion::Lugar(lugar(0)),
            )
            .con(
                TipoRelacion::LlevadoPor,
                ExtremoRelacion::Objeto(objeto()),
                a(2),
            );
        if prisionero {
            f = f.con(TipoRelacion::PrisioneroDe, a(7), a(2));
        }
        for g in 3..6 {
            f = f.con(TipoRelacion::GuardiaDe, a(g), a(2));
        }
        f.bien(2, &["tesoro", "grande"]).mundo()
    };
    for mision in [Mision::Robar(objeto()), Mision::Rescatar(actor(7))] {
        let m = mundo(matches!(mision, Mision::Rescatar(_)));
        for s in 0..6u64 {
            let e = Encuentro::generar(
                &m,
                &ClasesPersonaje::de_prueba(),
                &situacion(mision),
                s,
                &mut Lcg(s),
            )
            .unwrap();
            let caso = format!("{mision:?} {s}");
            let caminos = &e.contexto.caminos;
            assert!(
                caminos
                    .iter()
                    .any(|c| c.nombre == "ventana de los aposentos"),
                "{caso}: al menos una ventana"
            );
            let cloaca = caminos
                .iter()
                .find(|c| c.nombre == "alcantarilla")
                .unwrap_or_else(|| panic!("{caso}: sin alcantarilla"));
            assert_eq!(cloaca.ojos, Ojos::Especial, "{caso}");
            assert!(
                e.elementos.iter().any(|el| matches!(
                    el.clase,
                    ClaseElemento::PuertaManual {
                        cerradura: Some(Cerradura { echada: true, .. }),
                        ..
                    }
                )),
                "{caso}: la reja tiene llave"
            );
            // La reja es la casilla donde la cadena entra al recinto.
            let reja = cloaca.casillas[cloaca.casillas.len() - 2];
            let junto_a_la_reja = e
                .fichas
                .iter()
                .filter_map(|f| e.vigia(f.id))
                .filter(|v| {
                    let p = v.rutina()[0].en;
                    !v.de_ronda()
                        && p.z.abs_diff(reja.z) <= 1
                        && p.x.abs_diff(reja.x).max(p.y.abs_diff(reja.y)) <= 3
                })
                .count();
            if matches!(mision, Mision::Robar(_)) {
                assert_eq!(junto_a_la_reja, 0, "{caso}: nadie fijo junto a la reja");
            }
        }
    }
}

/// Sabiendo a qué recinto vino, el grupo no explora las casas y va primero
/// a las calles principales (contrato 20, §11.9).
#[test]
fn explorar_el_palacio_no_entra_a_las_casas() {
    let m = palacio().bien(2, &["tesoro", "grande"]).mundo();
    for s in 0..6u64 {
        let mut e = Encuentro::generar(
            &m,
            &ClasesPersonaje::de_prueba(),
            &situacion(Mision::Matar(actor(2))),
            s,
            &mut Lcg(s),
        )
        .unwrap();
        assert!(!e.contexto.recinto.is_empty());
        let i = e.fichas.iter().position(|f| f.aliado).unwrap();
        // Con todo lo de afuera a la vista, también las casas.
        let afuera: Vec<IdEspacio> = e
            .contexto
            .espacios
            .iter()
            .map(|x| x.id)
            .filter(|x| !e.contexto.recinto.contains(x))
            .collect();
        let casas = afuera
            .iter()
            .filter(|x| e.adonde_lleva(**x) == AdondeLleva::Privado)
            .count();
        assert!(casas > 0, "semilla {s}: hay casas");
        let p = e.frontera_exploracion(i).expect("algo para explorar");
        let lleva = e.adonde_lleva(e.espacio_en(p).unwrap());
        assert_eq!(lleva, AdondeLleva::CallePrincipal, "semilla {s}");
        // Descubiertas las calles principales, sigue por el recinto.
        e.espacios_descubiertos
            .extend(e.contexto.calles_principales.clone());
        if let Some(p) = e.frontera_exploracion(i) {
            let lleva = e.adonde_lleva(e.espacio_en(p).unwrap());
            assert_ne!(lleva, AdondeLleva::Privado, "semilla {s}");
        }
    }
}

/// Juega una infiltración en el palacio hasta que alguien del grupo entra
/// al recinto, o hasta que algo la corta. Devuelve el encuentro, el pulso y
/// si había alarma al entrar.
fn infiltrar_palacio(
    s: u64,
    preparar: impl Fn(&mut Encuentro),
) -> (Encuentro, Option<(u64, bool)>, Vec<Suceso>) {
    let m = palacio().bien(2, &["tesoro", "grande"]).mundo();
    let mut e = Encuentro::generar(
        &m,
        &ClasesPersonaje::de_prueba(),
        &situacion(Mision::Robar(objeto())),
        s,
        &mut Lcg(s),
    )
    .unwrap();
    e.ir_escondido();
    preparar(&mut e);
    let mut azar = Lcg(s ^ 0x9e37);
    let mut sucesos = vec![];
    while e.pulso < 400 && e.desenlace.is_none() && !e.bloqueado {
        if e.direccion.oportunidad.is_some() || !e.direccion.decision_evacuacion.is_empty() {
            break;
        }
        e.avanzar(&mut azar).unwrap();
        sucesos.extend(e.sucesos.iter().cloned());
        if e.fichas
            .iter()
            .any(|f| f.aliado && !f.cautivo && e.en_el_recinto(f.posicion))
        {
            let alarma = e.alarma;
            return (e.clone(), Some((e.pulso, alarma)), sucesos);
        }
    }
    (e, None, sucesos)
}

/// Con una semilla fija, el grupo entra al palacio por un camino de
/// infiltración, sin alarma hasta estar adentro (contrato 20, §4.3).
#[test]
fn infiltrarse_en_el_palacio_entra_por_la_ventana() {
    let (e, entro, sucesos) = infiltrar_palacio(0, |_| {});
    let (_, alarma) = entro.expect("entra al recinto");
    assert!(!alarma, "sin alarma hasta estar adentro");
    assert!(
        sucesos.iter().any(|s| matches!(s, Suceso::Ventana { .. })),
        "pasó por la ventana"
    );
    let plan = e.plan_activo(true).unwrap();
    assert!(plan.ingreso.descartados.is_empty());
}

/// Sin ladrón no va a los caminos de ladrón; con ladrón y cerrajero, la
/// alcantarilla va primero; con ladrón y sin cerrajero, uno que se pasa en
/// silencio va antes que la reja que hay que derribar (contrato 20, §11.10).
#[test]
fn el_plan_elige_el_camino_segun_quien_va() {
    let m = palacio().bien(2, &["tesoro", "grande"]).mundo();
    let mut e = Encuentro::generar(
        &m,
        &ClasesPersonaje::de_prueba(),
        &situacion(Mision::Robar(objeto())),
        1,
        &mut Lcg(1),
    )
    .unwrap();
    e.espacios_descubiertos
        .extend(e.contexto.calles_principales.clone());
    e.recordar_espacios(&e.contexto.calles_principales.clone());
    let nombre = |e: &Encuentro, cerrajero: bool| {
        let mut e = e.clone();
        for f in e.fichas.iter_mut().filter(|f| f.aliado) {
            f.cerrajero = cerrajero;
        }
        let afuera: Vec<Ficha> = e.fichas.iter().filter(|f| f.aliado).cloned().collect();
        let afuera: Vec<&Ficha> = afuera.iter().collect();
        let id = e.elegir_camino(&afuera, &BTreeSet::new()).unwrap();
        e.camino(id).unwrap().nombre.clone()
    };
    assert!(e.caminos_conocidos().all(|c| c.ojos == Ojos::Aventurero));
    assert_eq!(nombre(&e, true), "ventana de los aposentos");
    e.conoce_especiales = true;
    assert!(e.caminos_conocidos().any(|c| c.ojos == Ojos::Especial));
    assert_eq!(nombre(&e, true), "alcantarilla");
    // La cerradura cuenta cuando el grupo vio la reja (§11.3).
    assert_eq!(nombre(&e, false), "alcantarilla");
    let reja = e
        .elementos
        .iter()
        .find(|el| {
            matches!(
                el.clase,
                ClaseElemento::PuertaManual {
                    cerradura: Some(_),
                    ..
                }
            )
        })
        .cloned()
        .unwrap();
    e.memoria_elementos.insert(reja.id, reja);
    assert_eq!(nombre(&e, true), "alcantarilla");
    assert_eq!(nombre(&e, false), "ventana de los aposentos");
}

/// Con un ladrón cerrajero, el grupo va por la alcantarilla y fuerza la
/// reja; sin ventanas a mano y sin cerrajero, la derriba (contrato 20, §5.4).
#[test]
fn por_la_alcantarilla_se_fuerza_o_se_derriba_la_reja() {
    for cerrajero in [true, false] {
        let (_, _, sucesos) = infiltrar_palacio(1, |e| {
            e.conoce_especiales = true;
            for f in e.fichas.iter_mut().filter(|f| f.aliado) {
                f.cerrajero = cerrajero;
            }
            // Sin ventanas: queda la reja.
            if !cerrajero {
                e.contexto.caminos.retain(|c| c.ojos == Ojos::Especial);
            }
        });
        // Forzar puede salir bien o no: lo que importa es que lo intenta.
        let forzo = sucesos.iter().any(|s| {
            matches!(
                s,
                Suceso::CerraduraForzada { .. } | Suceso::CerraduraResiste { .. }
            )
        });
        let golpeo = sucesos
            .iter()
            .any(|s| matches!(s, Suceso::GolpeAPuerta { .. }));
        assert_eq!(
            (forzo, golpeo),
            (cerrajero, !cerrajero),
            "cerrajero {cerrajero}"
        );
    }
}

/// Los caminos de infiltración del puerto, el fuerte y el campamento
/// (contrato 20, §11.12): se generan válidos y aparecen los de cada receta;
/// con el zanjón, el campamento no tiene el del corral.
#[test]
fn las_demas_recetas_tienen_sus_caminos() {
    use super::recetas::gran_puerto::Puesto;
    let fluvial = BTreeSet::from([Ambiente::Fluvial]);
    let nada = BTreeSet::new();
    let casos: [(recetas::Receta, &BTreeSet<Ambiente>, &[&str]); 5] = [
        (
            recetas::Receta::GranPuerto(Puesto::Aduana),
            &nada,
            &["alcantarilla", "muro del depósito", "muro de la terraza"],
        ),
        (
            recetas::Receta::Fuerte(Terreno::Descampado),
            &nada,
            &["poterna", "tramo de muralla"],
        ),
        (
            recetas::Receta::Campamento(Terreno::Ribera, Defensa::Cavada),
            &fluvial,
            &["foso", "por detrás del corral"],
        ),
        (
            recetas::Receta::Campamento(Terreno::Descampado, Defensa::Elevada),
            &nada,
            &["loma", "por detrás del corral"],
        ),
        (
            recetas::Receta::Campamento(Terreno::Descampado, Defensa::Cavada),
            &nada,
            &["zanjón"],
        ),
    ];
    for (receta, ambiente, esperados) in casos {
        let mut vistos: BTreeMap<String, u32> = BTreeMap::new();
        for s in 0..16u64 {
            let p = receta
                .construir(ambiente, &mut Lcg(s))
                .unwrap_or_else(|e| panic!("{receta:?} {s}: {e:?}"));
            for c in &p.contexto.caminos {
                *vistos.entry(c.nombre.clone()).or_default() += 1;
            }
            let e = Encuentro::desde_plano_de_prueba(p);
            assert_eq!(e.validar_geometria(), Ok(()), "{receta:?} {s}");
        }
        println!("{receta:?}: {vistos:?}");
        let nombres: BTreeSet<&str> = vistos.keys().map(String::as_str).collect();
        assert_eq!(
            nombres,
            esperados.iter().copied().collect(),
            "{receta:?}: {vistos:?}"
        );
    }
}

/// Cómo terminan los ataques al palacio nuevo, por misión y respuesta, y por
/// dónde pasó el grupo.
#[test]
#[ignore = "diagnóstico: cargo test --release -p desert-tiger-core barrido_palacio -- --ignored --nocapture"]
fn barrido_palacio() {
    let mut f = Ficticio::nuevo(&["civilizado", "puerto", "mercado"], 8)
        .con(
            TipoRelacion::Gobierna,
            a(2),
            ExtremoRelacion::Lugar(lugar(0)),
        )
        .con(TipoRelacion::PrisioneroDe, a(7), a(2))
        .con(
            TipoRelacion::LlevadoPor,
            ExtremoRelacion::Objeto(objeto()),
            a(2),
        );
    for g in 3..6 {
        f = f.con(TipoRelacion::GuardiaDe, a(g), a(2));
    }
    // Un tesoro grande, como el de Miraz: 5 guardias y 5 sirvientes.
    barrido(&f.bien(2, &["tesoro", "grande"]).mundo());
}

/// Cómo terminan los ataques al campamento nuevo, sobre una ladera como las
/// Lomas de Anir.
#[test]
#[ignore = "diagnóstico: cargo test --release -p desert-tiger-core barrido_campamento -- --ignored --nocapture"]
fn barrido_campamento() {
    let mut f = Ficticio::nuevo(&["arido", "rocoso", "elevado"], 8)
        .con(TipoRelacion::PrisioneroDe, a(7), a(2))
        .con(
            TipoRelacion::LlevadoPor,
            ExtremoRelacion::Objeto(objeto()),
            a(2),
        );
    for g in 3..6 {
        f = f.con(TipoRelacion::GuardiaDe, a(g), a(2));
    }
    barrido(&f.bien(2, &["tesoro"]).mundo());
}

/// Juega matar, rescatar y robar con cada respuesta y ocho semillas, y
/// resume cómo termina cada uno.
fn barrido(m: &Mundo) {
    let mut resumen: BTreeMap<String, u32> = BTreeMap::new();
    for mision in [
        Mision::Matar(actor(2)),
        Mision::Rescatar(actor(7)),
        Mision::Robar(objeto()),
    ] {
        for opcion in [Opcion::Cargar, Opcion::PorElObjetivo, Opcion::Defenderse] {
            for s in 0..8u64 {
                let mut e = Encuentro::generar(
                    m,
                    &ClasesPersonaje::de_prueba(),
                    &situacion(mision),
                    s,
                    &mut Lcg(s),
                )
                .unwrap();
                let mut azar = Lcg(s ^ 0x9e37);
                let mut niveles = BTreeSet::new();
                while e.pulso < 600 && e.desenlace.is_none() && !e.bloqueado {
                    if !e.direccion.decision_evacuacion.is_empty() {
                        e.responder_evacuacion(true).unwrap();
                        continue;
                    }
                    if let Some(o) = e.direccion.oportunidad.clone() {
                        if o.situacion == Situacion::SinAvance {
                            break;
                        }
                        let elegida = if o.opciones.contains(&opcion) {
                            opcion
                        } else {
                            o.por_defecto()
                        };
                        e.elegir(elegida).unwrap();
                        continue;
                    }
                    e.avanzar(&mut azar).unwrap();
                    for g in e.fichas.iter().filter(|g| g.aliado && !g.cautivo) {
                        niveles.insert(g.posicion.z);
                    }
                }
                let fin = match (
                    &e.desenlace,
                    e.bloqueado || e.direccion.oportunidad.is_some(),
                ) {
                    (Some(d), _) => format!("{d:?}"),
                    (None, true) => "BLOQUEO".to_owned(),
                    (None, false) => "NO TERMINA".to_owned(),
                };
                let tipo = match mision {
                    Mision::Matar(_) => "matar",
                    Mision::Rescatar(_) => "rescatar",
                    Mision::Robar(_) => "robar",
                };
                let grupo: Vec<_> = e
                    .fichas
                    .iter()
                    .filter(|g| g.aliado)
                    .map(|g| {
                        (
                            g.posicion.x,
                            g.posicion.y,
                            g.posicion.z,
                            e.espacio_en(g.posicion),
                        )
                    })
                    .collect();
                println!(
                    "{tipo} {opcion:?} s={s}: {fin} pulso={} niveles={niveles:?} plan={:?} {grupo:?}",
                    e.pulso,
                    e.plan_activo(true).map(|p| (p.tipo, p.bloqueo)),
                );
                *resumen.entry(format!("{tipo} {fin}")).or_default() += 1;
            }
        }
    }
    println!("{resumen:#?}");
}

#[test]
fn un_sirviente_que_ve_al_grupo_da_la_alarma_no_pelea_y_huye() {
    use super::super::combate::pruebas::{Semilla, jugar};
    let m = palacio().bien(2, &["tesoro"]).mundo();
    // Al anochecer, con toda la gente en la calle (contrato 15, 4.17).
    let s = SituacionMision {
        hora: 19,
        ..situacion(Mision::Matar(actor(2)))
    };
    let mut e = Encuentro::generar(&m, &ClasesPersonaje::de_prueba(), &s, 0, &mut Fija(0)).unwrap();
    let sirviente = e.fichas.iter().find(|f| f.presente).unwrap().id;
    assert!(
        e.vigia(sirviente).is_some(),
        "el sirviente vigila mientras trabaja"
    );
    let desde = e.ficha(sirviente).unwrap().posicion;
    // Uno del grupo, a la vista del sirviente, que se da vuelta hacia él.
    let ocupadas: BTreeSet<Posicion> = e.fichas.iter().map(|f| f.posicion).collect();
    let casillas: Vec<Posicion> = e
        .contexto
        .espacios
        .iter()
        .flat_map(|es| {
            (es.min.x..=es.max.x).flat_map(move |x| {
                (es.min.y..=es.max.y)
                    .flat_map(move |y| (es.min.z..=es.max.z).map(move |z| Posicion { x, y, z }))
            })
        })
        .filter(|q| !ocupadas.contains(q) && e.transitable(*q))
        .collect();
    let (mirada, visible) = [
        (1, 0),
        (-1, 0),
        (0, 1),
        (0, -1),
        (1, 1),
        (1, -1),
        (-1, 1),
        (-1, -1),
    ]
    .into_iter()
    .flat_map(|m| casillas.iter().map(move |q| (m, *q)))
    .filter(|(m, q)| e.ve(desde, *m, *q))
    .min_by_key(|(_, q)| distancia(desde, *q))
    .expect("el sirviente ve alguna casilla libre");
    e.vigias.get_mut(&sirviente).unwrap().mirada = mirada;
    let intruso = e.fichas.iter().position(|f| f.aliado).unwrap();
    e.fichas[intruso].posicion = visible;
    e.vigilar(&mut Semilla(0)).unwrap();
    assert!(e.alarma && e.enterado(sirviente));
    // Nadie lo ataca ni ataca a nadie, y se va del tablero.
    jugar(&mut e, 0, 200);
    let golpes_al_sirviente = e.sucesos.iter().any(|s| {
        matches!(*s, Suceso::Golpe { atacante, blanco, .. }
            if atacante == sirviente || blanco == sirviente)
    });
    assert!(!golpes_al_sirviente);
    let s = e.ficha(sirviente).unwrap();
    // Si el combate termina antes (el grupo cae), basta con que se aleje.
    let alejado = distancia(s.posicion, visible) > distancia(desde, visible);
    assert!((s.salio || alejado) && s.golpes == 0, "{:?}", s.posicion);
}

#[test]
fn un_generico_que_captura_captura_en_nombre_del_jefe() {
    let m = palacio().bien(2, &["tesoro"]).mundo();
    let e = Encuentro::generar(
        &m,
        &ClasesPersonaje::de_prueba(),
        &situacion(Mision::Matar(actor(2))),
        0,
        &mut Fija(0),
    )
    .unwrap();
    let guardia = e
        .fichas
        .iter()
        .find(|f| !f.presente && f.actor().is_none())
        .unwrap();
    assert_eq!(e.captor_en_el_mundo(guardia), Some(actor(2)));
    // Un actor captura en su propio nombre.
    let jefe = e
        .fichas
        .iter()
        .find(|f| f.actor() == Some(actor(2)))
        .unwrap();
    assert_eq!(e.captor_en_el_mundo(jefe), Some(actor(2)));
}

#[test]
fn sin_nadie_con_nombre_vivo_el_capturado_se_da_por_muerto() {
    let m = palacio().bien(2, &["tesoro"]).mundo();
    let e = Encuentro::generar(
        &m,
        &ClasesPersonaje::de_prueba(),
        &situacion(Mision::Matar(actor(2))),
        0,
        &mut Fija(0),
    )
    .unwrap();
    // El grupo cae entero, con un guardia sin nombre al lado.
    let caer = |jefe_vivo: bool| {
        let mut e = e.clone();
        for f in e.fichas.iter_mut() {
            if f.aliado {
                f.golpes = 2;
            } else if f.actor().is_some() && !jefe_vivo {
                f.golpes = 3;
            }
        }
        e.evaluar_conclusion().unwrap();
        e
    };
    let con_jefe = caer(true);
    assert!(!con_jefe.capturas.is_empty());
    let sin_jefe = caer(false);
    assert!(sin_jefe.capturas.is_empty());
    for id in con_jefe.capturas.keys() {
        assert!(sin_jefe.ficha(*id).unwrap().muerto());
        assert_eq!(
            sin_jefe.resultado.as_ref().unwrap().fichas[id],
            ResultadoFicha::Muerto
        );
    }
    assert_eq!(sin_jefe.desenlace, Some(Desenlace::Derrota));
}

#[test]
fn el_campamento_sin_estratega_esta_sobre_una_loma() {
    for semilla in 0..12 {
        let p = recetas::Receta::Campamento(Terreno::Descampado, Defensa::Elevada)
            .construir(&BTreeSet::new(), &mut Lcg(semilla))
            .unwrap();
        assert!(!p.celdas.contains(&Celda::Vacio), "{semilla}: sin barranco");
        assert_eq!(
            p.puntos[&plano::Punto::Honor].z,
            p.entrada.z + 1,
            "{semilla}"
        );
    }
}

#[test]
fn el_gran_puerto_se_genera_y_tiene_mas_de_una_entrada() {
    use super::recetas::gran_puerto::Puesto;
    for semilla in 0..24 {
        for puesto in [Puesto::Barco, Puesto::Carga, Puesto::Aduana] {
            let p = recetas::Receta::GranPuerto(puesto)
                .construir(&BTreeSet::new(), &mut Lcg(semilla))
                .unwrap_or_else(|e| panic!("{puesto:?} {semilla}: {e:?}"));
            let honor = p.puntos[&plano::Punto::Honor];
            let entrada = p.entrada;
            let e = Encuentro::desde_plano_de_prueba(p);
            assert_eq!(e.validar_geometria(), Ok(()), "{puesto:?} {semilla}");
            assert!(
                alcanzables(&e, entrada, &BTreeSet::new()).contains(&honor),
                "{puesto:?} {semilla}: no se llega al blanco"
            );
            // Sin el zaguán del portón, se llega igual: por la alcantarilla
            // o por el depósito.
            let zaguan: BTreeSet<Posicion> = (0..e.altura)
                .flat_map(|z| {
                    (0..e.alto).flat_map(move |y| (0..e.ancho).map(move |x| Posicion { x, y, z }))
                })
                .filter(|q| {
                    e.espacio_en(*q).is_some_and(|i| {
                        e.contexto.espacios[usize::from(i.0)].nombre == "zaguán de la aduana"
                    })
                })
                .collect();
            assert!(
                alcanzables(&e, entrada, &zaguan).contains(&honor),
                "{puesto:?} {semilla}: solo se entra por el portón"
            );
        }
    }
}

#[test]
fn el_fuerte_se_genera_y_tiene_poterna() {
    let ambientes = [BTreeSet::new(), BTreeSet::from([Ambiente::Fortificado])];
    for semilla in 0..12 {
        for terreno in [
            Terreno::Descampado,
            Terreno::Ladera,
            Terreno::Bosque,
            Terreno::Costa,
            Terreno::Ribera,
            Terreno::Pantano,
        ] {
            let ambiente = &ambientes[semilla as usize % 2];
            let p = recetas::Receta::Fuerte(terreno)
                .construir(ambiente, &mut Lcg(semilla))
                .unwrap_or_else(|e| panic!("{terreno:?} {semilla}: {e:?}"));
            let honor = p.puntos[&plano::Punto::Honor];
            let tesoro = p.puntos[&plano::Punto::Tesoro];
            let cautiverio = p.puntos[&plano::Punto::Cautiverio];
            let entrada = p.entrada;
            let e = Encuentro::desde_plano_de_prueba(p);
            assert_eq!(e.validar_geometria(), Ok(()), "{terreno:?} {semilla}");
            let todo = alcanzables(&e, entrada, &BTreeSet::new());
            for (que, punto) in [
                ("blanco", honor),
                ("tesoro", tesoro),
                ("calabozo", cautiverio),
            ] {
                assert!(
                    todo.contains(&punto),
                    "{terreno:?} {semilla}: no se llega al {que}"
                );
            }
            // Sin el pasillo de la puerta, se entra por la poterna.
            let pasillo: BTreeSet<Posicion> = (0..e.altura)
                .flat_map(|z| {
                    (0..e.alto).flat_map(move |y| (0..e.ancho).map(move |x| Posicion { x, y, z }))
                })
                .filter(|q| {
                    e.espacio_en(*q).is_some_and(|i| {
                        e.contexto.espacios[usize::from(i.0)].nombre == "pasillo de la puerta"
                    })
                })
                .collect();
            assert!(
                alcanzables(&e, entrada, &pasillo).contains(&honor),
                "{terreno:?} {semilla}: solo se entra por la puerta"
            );
        }
    }
}

#[test]
fn se_pelea_en_el_gran_puerto_si_el_blanco_trabaja_en_el_puerto() {
    let tipo = |lugar: &[&'static str], oficio: Option<&'static str>| {
        let mut f = Ficticio::nuevo(lugar, 3);
        if let Some(o) = oficio {
            f = f.rasgo(2, o);
        }
        deducir_tipo(&f.mundo(), &situacion(Mision::Matar(actor(2)))).asentamiento
    };
    let puerto = &["civilizado", "granPuerto"][..];
    assert_eq!(tipo(puerto, Some("navegante")), Asentamiento::GranPuerto);
    assert_eq!(tipo(puerto, Some("aduanero")), Asentamiento::GranPuerto);
    assert_eq!(tipo(puerto, None), Asentamiento::Ninguno);
    assert_eq!(
        tipo(&["civilizado"], Some("estibador")),
        Asentamiento::Ninguno
    );
}

/// Las calles de un lugar que gobierna el actor 3: el blanco es el 2.
fn calles_gobernadas(gobernante: bool) -> Mundo {
    let f = Ficticio::nuevo(&["civilizado"], 4);
    if gobernante {
        f.con(
            TipoRelacion::Gobierna,
            a(3),
            ExtremoRelacion::Lugar(lugar(0)),
        )
        .mundo()
    } else {
        f.mundo()
    }
}

fn cuenta_de_la_calle(e: &Encuentro) -> (usize, usize) {
    let gente = e
        .fichas
        .iter()
        .filter(|f| f.lugar_de_gente().is_some())
        .count();
    let guardia = e.fichas.iter().filter(|f| f.de_la_ciudad()).count();
    (gente, guardia)
}

#[test]
fn la_gente_sale_en_las_calles_y_la_guardia_solo_con_gobernante() {
    // Al anochecer está toda la gente (contrato 15, 4.17).
    let s = SituacionMision {
        hora: 19,
        ..situacion(Mision::Matar(actor(2)))
    };
    let mut con_guardia = false;
    for semilla in 0..6 {
        let e = Encuentro::generar(
            &calles_gobernadas(true),
            &ClasesPersonaje::de_prueba(),
            &s,
            0,
            &mut Lcg(semilla),
        )
        .unwrap();
        let (gente, guardia) = cuenta_de_la_calle(&e);
        assert!((4..=6).contains(&gente), "barrio viejo: {gente}");
        assert!(guardia == 0 || guardia == 2, "de a dos: {guardia}");
        con_guardia |= guardia == 2;
        let e = Encuentro::generar(
            &calles_gobernadas(false),
            &ClasesPersonaje::de_prueba(),
            &s,
            0,
            &mut Lcg(semilla),
        )
        .unwrap();
        assert_eq!(cuenta_de_la_calle(&e).1, 0, "sin gobernante no hay guardia");
    }
    assert!(con_guardia);
}

#[test]
fn la_gente_no_alarma_al_ver_y_si_al_ver_un_golpe_y_la_guardia_acude() {
    let s = situacion(Mision::Matar(actor(2)));
    let m = calles_gobernadas(true);
    let mut e = (0..20)
        .map(|semilla| {
            Encuentro::generar(&m, &ClasesPersonaje::de_prueba(), &s, 0, &mut Lcg(semilla)).unwrap()
        })
        .find(|e| cuenta_de_la_calle(e).1 > 0)
        .expect("alguna semilla con guardia de la ciudad");
    let g = e
        .fichas
        .iter()
        .find(|f| f.lugar_de_gente().is_some())
        .unwrap()
        .clone();
    let c = e.fichas.iter().find(|f| f.de_la_ciudad()).unwrap().id;
    // Solo vigilan la persona y el guardia de la ciudad, pegado a ella.
    e.vigias.retain(|id, _| *id == g.id || *id == c);
    let i_g = e.fichas.iter().position(|f| f.id == g.id).unwrap();
    e.fichas[i_g].disciplinado = true;
    let mirada = e.vigias[&g.id].mirada;
    let vecinas = e.vecinos_caminables(g.posicion);
    let delante = *vecinas
        .iter()
        .find(|q| e.ve(g.posicion, mirada, **q))
        .expect("una casilla a la vista");
    let al_lado = *vecinas.iter().find(|q| **q != delante).unwrap();
    let i_c = e.fichas.iter().position(|f| f.id == c).unwrap();
    e.fichas[i_c].posicion = al_lado;
    let intruso = e.fichas.iter().position(|f| f.aliado).unwrap();
    e.fichas[intruso].posicion = delante;
    let intruso = e.fichas[intruso].id;
    let mut azar = Fija(0);
    e.sucesos.clear();
    e.vigilar(&mut azar).unwrap();
    assert!(!e.enterado(g.id), "ver pasar al grupo no alarma");
    // De nuevo delante, por si la persona avanzó en su rutina.
    let g = e.fichas[i_g].clone();
    let mirada = e.vigias[&g.id].mirada;
    let delante = e
        .vecinos_caminables(g.posicion)
        .into_iter()
        .find(|q| e.ve(g.posicion, mirada, *q) && e.fichas.iter().all(|f| f.posicion != *q))
        .expect("una casilla a la vista");
    let i_intruso = e.fichas.iter().position(|f| f.id == intruso).unwrap();
    e.fichas[i_intruso].posicion = delante;
    e.sucesos.clear();
    e.sucesos.push(Suceso::Golpe {
        atacante: intruso,
        blanco: e.objetivo.unwrap(),
        reaccion: false,
        forma: FormaDeGolpe::principal(&Equipo::default()),
        resultado: ResultadoGolpe::Acierto,
    });
    e.vigilar(&mut azar).unwrap();
    assert!(e.enterado(g.id), "ver un golpe alarma");
    let plan = e.plan_vigente(&g).unwrap().clone();
    assert_eq!(
        e.papel_generico(&plan, e.ficha(g.id).unwrap()),
        Papel::Huida
    );
    assert!(e.enterado(c), "la guardia de la ciudad se entera");
    assert!(!e.ficha(c).unwrap().presente, "y pasa a pelear");
}

#[test]
fn en_la_calle_solo_desconfia_quien_tiene_razon() {
    let s = situacion(Mision::Matar(actor(2)));
    for enemigo in [false, true] {
        let mut f = Ficticio::nuevo(&["civilizado"], 4);
        if enemigo {
            f = f.con(TipoRelacion::EnemigoDe, a(0), a(2));
        }
        let mut e = Encuentro::generar(
            &f.mundo(),
            &ClasesPersonaje::de_prueba(),
            &s,
            0,
            &mut Lcg(1),
        )
        .unwrap();
        // El grupo ya no se esconde solo (contrato 21, §8.1).
        let esperado = TipoPlan::Asaltar;
        assert!(
            e.direccion.planes.iter().any(|p| p.tipo == esperado),
            "{enemigo}"
        );
        // El blanco ve al grupo en la calle: alarma solo si desconfía.
        let b = e.ficha(e.objetivo.unwrap()).unwrap().clone();
        e.vigias.retain(|id, _| *id == b.id);
        let i_b = e.fichas.iter().position(|f| f.id == b.id).unwrap();
        e.fichas[i_b].disciplinado = true;
        let i = e.fichas.iter().position(|f| f.aliado).unwrap();
        // Unos pulsos, por si la rutina le cambia la mirada.
        for _ in 0..4 {
            let b = e.fichas[i_b].clone();
            let mirada = e.vigias[&b.id].mirada;
            let delante = e
                .vecinos_caminables(b.posicion)
                .into_iter()
                .find(|q| e.ve(b.posicion, mirada, *q) && !e.privada(*q))
                .expect("una casilla pública a la vista");
            e.fichas[i].posicion = delante;
            e.sucesos.clear();
            e.vigilar(&mut Fija(0)).unwrap();
        }
        assert_eq!(e.enterado(b.id), enemigo);
    }
}

/// Pone al grupo a la vista de `id` en una casilla privada y vigila unos
/// pulsos: si da la alarma, se entera.
fn visto_en_lo_privado(e: &mut Encuentro, id: IdFicha) -> bool {
    e.vigias.retain(|v, _| *v == id);
    let i_v = e.fichas.iter().position(|f| f.id == id).unwrap();
    e.fichas[i_v].disciplinado = true;
    let i = e.fichas.iter().position(|f| f.aliado).unwrap();
    for _ in 0..4 {
        let v = e.fichas[i_v].clone();
        let mirada = e.vigias[&id].mirada;
        let Some(delante) = e.vecinos_caminables(v.posicion).into_iter().find(|q| {
            e.ve(v.posicion, mirada, *q)
                && e.privada(*q)
                && e.fichas.iter().all(|f| f.posicion != *q)
        }) else {
            continue;
        };
        e.fichas[i].posicion = delante;
        e.sucesos.clear();
        e.vigilar(&mut Fija(0)).unwrap();
    }
    e.enterado(id)
}

#[test]
fn trabajan_en_el_puerto_y_en_el_fuerte_y_ven_al_grupo() {
    let s = situacion(Mision::Matar(actor(2)));
    // El gran puerto: sus trabajadores tienen tareas y dan la alarma.
    let m = Ficticio::nuevo(&["civilizado", "granPuerto"], 3)
        .rasgo(2, "estibador")
        .mundo();
    let mut e = Encuentro::generar(&m, &ClasesPersonaje::de_prueba(), &s, 0, &mut Lcg(1)).unwrap();
    let trabajadores: Vec<IdFicha> = e
        .fichas
        .iter()
        .filter(|f| {
            matches!(
                f.identidad,
                Identidad::Generico {
                    clase: ClaseGenerico::Gente {
                        sitio: Sitio::GranPuerto,
                        ..
                    },
                    ..
                }
            )
        })
        .map(|f| f.id)
        .collect();
    assert!(
        (3..=5).contains(&trabajadores.len()),
        "{}",
        trabajadores.len()
    );
    assert!(trabajadores.iter().all(|id| e.vigias.contains_key(id)));
    assert!(
        visto_en_lo_privado(&mut e, trabajadores[0]),
        "el trabajador avisa"
    );
    // El fuerte: los soldados fuera de guardia no pelean hasta enterarse.
    let m = Ficticio::nuevo(&["fortaleza"], 3)
        .con(
            TipoRelacion::Gobierna,
            a(2),
            ExtremoRelacion::Lugar(lugar(0)),
        )
        .mundo();
    let mut e = Encuentro::generar(&m, &ClasesPersonaje::de_prueba(), &s, 0, &mut Lcg(1)).unwrap();
    let soldados: Vec<IdFicha> = e
        .fichas
        .iter()
        .filter(|f| f.soldado())
        .map(|f| f.id)
        .collect();
    assert!((3..=5).contains(&soldados.len()), "{}", soldados.len());
    assert!(
        soldados
            .iter()
            .all(|id| e.vigias.contains_key(id) && !e.ficha(*id).unwrap().pelea())
    );
    assert!(e.por_avisar().contains(&soldados[0]));
    assert!(visto_en_lo_privado(&mut e, soldados[0]));
    assert!(e.ficha(soldados[0]).unwrap().pelea(), "enterado, pelea");
}

#[test]
fn en_las_calles_la_gente_va_y_viene_y_de_noche_duerme_en_casa() {
    let m = calles_gobernadas(false);
    let a_la = |hora: u8| {
        let s = SituacionMision {
            hora,
            ..situacion(Mision::Matar(actor(2)))
        };
        Encuentro::generar(&m, &ClasesPersonaje::de_prueba(), &s, 0, &mut Lcg(1)).unwrap()
    };
    let gente = |e: &Encuentro| {
        e.fichas
            .iter()
            .filter(|f| f.lugar_de_gente().is_some() && !f.salio)
            .count()
    };
    assert!(
        gente(&a_la(HORA_DE_LLEGADA)) < gente(&a_la(19)),
        "de tarde, trabajan"
    );
    let e = a_la(1);
    let dormidos: Vec<&Ficha> = e.fichas.iter().filter(|f| f.dormido).collect();
    assert!(!dormidos.is_empty(), "de noche duermen");
    for f in dormidos {
        assert!(
            matches!(
                e.adornos.get(&f.posicion),
                Some(Adorno::Cama | Adorno::Estera)
            ),
            "en una cama"
        );
    }
}

#[test]
fn de_noche_el_sirviente_duerme_no_ve_y_lo_despierta_un_grito() {
    let m = palacio().bien(2, &["tesoro"]).mundo();
    let s = SituacionMision {
        hora: 1,
        ..situacion(Mision::Matar(actor(2)))
    };
    let mut e = Encuentro::generar(&m, &ClasesPersonaje::de_prueba(), &s, 0, &mut Fija(0)).unwrap();
    // Siempre queda algún guardia despierto.
    let despierto = e
        .fichas
        .iter()
        .find(|f| {
            matches!(
                f.identidad,
                Identidad::Generico {
                    clase: ClaseGenerico::Guardia,
                    ..
                }
            ) && !f.dormido
        })
        .expect("un guardia despierto")
        .id;
    let s = e
        .fichas
        .iter()
        .find(|f| f.dormido && f.presente && f.lugar_de_gente().is_none())
        .expect("un sirviente dormido")
        .clone();
    // Duerme en el cuarto del servicio.
    let cuarto = e.espacio_en(s.posicion).unwrap();
    assert_eq!(
        e.contexto.espacios[usize::from(cuarto.0)].nombre,
        "cuarto del servicio"
    );
    // El grupo, pegado a él: no lo ve.
    let i = e.fichas.iter().position(|f| f.aliado).unwrap();
    let al_lado = e
        .vecinos_caminables(s.posicion)
        .into_iter()
        .find(|q| e.fichas.iter().all(|f| f.posicion != *q))
        .unwrap();
    e.fichas[i].posicion = al_lado;
    e.vigilar(&mut Fija(0)).unwrap();
    assert!(e.ficha(s.id).unwrap().dormido && !e.enterado(s.id));
    // Un guardia que ya sabe grita a su lado: se despierta.
    e.fichas[i].posicion = e.entrada;
    let j = e.fichas.iter().position(|f| f.id == despierto).unwrap();
    e.fichas[j].posicion = al_lado;
    e.enterados.insert(despierto);
    e.vigilar(&mut Fija(0)).unwrap();
    assert!(!e.ficha(s.id).unwrap().dormido && e.enterado(s.id));
}

/// Emboscar en el fuerte, sin ladrón: elige el tramo de muralla, lo trepa
/// y entra sin alarma. Quien conoce el camino recuerda la pared que trepa
/// (contrato 20, §4.3 y §11.10).
#[test]
fn emboscar_en_el_fuerte_trepa_el_tramo_de_muralla() {
    let m = Ficticio::nuevo(&["fortaleza"], 3)
        .con(
            TipoRelacion::Gobierna,
            a(2),
            ExtremoRelacion::Lugar(lugar(0)),
        )
        .mundo();
    let s = situacion(Mision::Matar(actor(2)));
    let mut e = Encuentro::generar(&m, &ClasesPersonaje::de_prueba(), &s, 0, &mut Lcg(0)).unwrap();
    e.ir_escondido();
    let mut azar = Lcg(0x9e37);
    let mut trepo = false;
    while e.pulso < 120 && e.desenlace.is_none() && !e.bloqueado {
        e.avanzar(&mut azar).unwrap();
        assert_eq!(
            e.plan_activo(true).map(|p| p.tipo),
            Some(TipoPlan::Emboscar)
        );
        trepo |= e.sucesos.iter().any(|x| matches!(x, Suceso::Trepa { .. }));
        if let Some(f) = e
            .fichas
            .iter()
            .find(|f| f.aliado && e.en_el_recinto(f.posicion))
        {
            assert!(trepo && !e.alarma, "entra trepando y sin alarma");
            let espacio = e.espacio_en(f.posicion).unwrap();
            assert_eq!(
                e.contexto.espacios[usize::from(espacio.0)].nombre,
                "camino de ronda"
            );
            return;
        }
    }
    panic!("no entró");
}

/// Emboscar en el campamento elevado en ladera: el grupo entra por la loma
/// sin descartarla. Conoce las casillas del camino desde el principio,
/// aunque no descubra nada nuevo, y quien ya subió no vuelve a bajar hacia
/// el mirador (contrato 20, §11.10).
#[test]
fn emboscar_en_el_campamento_sube_por_la_loma() {
    let m = Ficticio::nuevo(&["fortaleza"], 3)
        .con(
            TipoRelacion::Gobierna,
            a(2),
            ExtremoRelacion::Lugar(lugar(0)),
        )
        .mundo();
    let s = situacion(Mision::Matar(actor(2)));
    let esc = super::escenarios_de_desarrollo()
        .iter()
        .find(|e| e.nombre == "Campamento elevado en ladera")
        .unwrap();
    let mut e = Encuentro::generar_forzado(
        &m,
        &ClasesPersonaje::de_prueba(),
        &s,
        1,
        Some(esc),
        &mut Lcg(1),
    )
    .unwrap();
    e.ir_escondido();
    let mut azar = Lcg(1 ^ 0x9e37);
    while e.pulso < 60 && e.desenlace.is_none() && !e.bloqueado {
        e.avanzar(&mut azar).unwrap();
        let plan = e.plan_activo(true).unwrap();
        assert_eq!(plan.tipo, TipoPlan::Emboscar);
        assert!(plan.ingreso.descartados.is_empty(), "no descarta la loma");
        if e.fichas
            .iter()
            .filter(|f| f.aliado && !f.cautivo)
            .all(|f| e.en_el_recinto(f.posicion))
        {
            assert!(!e.alarma);
            return;
        }
    }
    panic!("no entraron todos");
}

/// Mientras la gente duerme, las puertas de calle tienen la llave echada y
/// las de adentro no; de día, ninguna. El grupo, para llegar al blanco,
/// fuerza o derriba la de su casa (diseño de las puertas de calle, §3.2 y
/// §3.4).
#[test]
fn de_noche_las_puertas_de_calle_tienen_llave_y_el_grupo_las_abre() {
    let m = calles_gobernadas(false);
    let a_la = |hora: u8, s: u64| {
        let sit = SituacionMision {
            hora,
            ..situacion(Mision::Matar(actor(2)))
        };
        Encuentro::generar(&m, &ClasesPersonaje::de_prueba(), &sit, s, &mut Lcg(s)).unwrap()
    };
    let con_llave = |e: &Encuentro, tipo: TipoPuerta| {
        e.elementos
            .iter()
            .filter(|el| {
                matches!(
                    el.clase,
                    ClaseElemento::PuertaManual {
                        tipo: t,
                        cerradura: Some(Cerradura { echada: true, .. }),
                        ..
                    } if t == tipo
                )
            })
            .count()
    };
    let de_dia = a_la(HORA_DE_LLEGADA, 1);
    assert_eq!(
        con_llave(&de_dia, TipoPuerta::Calle),
        0,
        "de día, sin llave"
    );
    let mut intentos = 0;
    for s in 1..=4 {
        let mut e = a_la(1, s);
        assert!(con_llave(&e, TipoPuerta::Calle) > 0, "de noche, con llave");
        assert_eq!(con_llave(&e, TipoPuerta::Adentro), 0, "las de adentro, no");
        let mut azar = Lcg(s ^ 0x9e37);
        while e.pulso < 300 && e.desenlace.is_none() && !e.bloqueado {
            if e.direccion.oportunidad.is_some() || !e.direccion.decision_evacuacion.is_empty() {
                break;
            }
            e.avanzar(&mut azar).unwrap();
            if e.sucesos.iter().any(|x| {
                matches!(
                    x,
                    Suceso::CerraduraForzada { .. }
                        | Suceso::CerraduraResiste { .. }
                        | Suceso::GolpeAPuerta { .. }
                )
            }) {
                intentos += 1;
                break;
            }
        }
    }
    assert!(intentos > 0, "el grupo abre una puerta con llave");
}

/// Si la puerta con llave resiste todos los intentos de uno y hay otro
/// camino, el jugador elige; con «buscar otro camino», nadie vuelve a
/// intentar con esa puerta (diseño de las puertas de calle, §9).
#[test]
fn la_puerta_que_resiste_se_le_pregunta_al_jugador_si_hay_otro_camino() {
    let m = calles_gobernadas(false);
    let mut preguntas = 0;
    for s in 1..=8 {
        let sit = SituacionMision {
            hora: 1,
            ..situacion(Mision::Matar(actor(2)))
        };
        let mut e =
            Encuentro::generar(&m, &ClasesPersonaje::de_prueba(), &sit, s, &mut Lcg(s)).unwrap();
        // Nadie es cerrajero ni puede derribar más de una vez: el primer
        // golpe que no la derriba agota los intentos.
        for f in e.fichas.iter_mut().filter(|f| f.aliado) {
            f.cerrajero = false;
            f.fallos_derribando = MAX_FALLOS - 1;
        }
        let mut azar = Lcg(s ^ 0x9e37);
        while e.pulso < 200 && e.desenlace.is_none() && !e.bloqueado {
            if let Some(o) = e.direccion.oportunidad.clone() {
                let Situacion::PuertaResiste { puerta, .. } = o.situacion else {
                    break;
                };
                preguntas += 1;
                e.elegir(Opcion::OtroCamino).unwrap();
                for _ in 0..20 {
                    e.avanzar(&mut azar).unwrap();
                    assert!(
                        !e.sucesos.iter().any(|x| matches!(
                            x,
                            Suceso::GolpeAPuerta { elemento, .. } if *elemento == puerta
                        )),
                        "nadie vuelve a esa puerta"
                    );
                    if e.direccion.oportunidad.is_some() || e.desenlace.is_some() {
                        break;
                    }
                }
                break;
            }
            e.avanzar(&mut azar).unwrap();
        }
    }
    assert!(preguntas > 0, "alguna vez se pregunta");
}

/// Clases de prueba para el espía: una persona, un ladrón (conoce las
/// entradas de la ciudad) y un hostigador (las del campo).
fn clases_del_espia() -> std::sync::Arc<ClasesPersonaje> {
    let clase = |clave: &str| ClasePersonaje {
        clave: Caracteristica::nueva(clave.into()).unwrap(),
        equipo: Equipo::default(),
        opcional: vec![],
    };
    let id = IdClasePersonaje(0);
    std::sync::Arc::new(
        ClasesPersonaje::nuevas(
            vec![clase("persona"), clase("ladron"), clase("hostigador")],
            ClasesDeParticipantes {
                sin_clase: id,
                guardia: id,
                guardia_ciudad: id,
                soldado: id,
            },
            EntradasEspeciales {
                civilizados: vec![IdClasePersonaje(1)],
                campo: vec![IdClasePersonaje(2)],
            },
        )
        .unwrap(),
    )
}

/// El espía es quien conoce el lugar; con la misma semilla averigua lo mismo;
/// el ladrón conoce la alcantarilla del palacio y el hostigador no, y lo que
/// cuenta queda de oídas hasta que el grupo lo ve (contrato 21, §13, 1 y 3).
#[test]
fn el_espia_conoce_el_lugar_y_cuenta_de_oidas() {
    use crate::encuentros::preparacion::{NivelArmadura, alcanza};
    let m = palacio().bien(2, &["tesoro", "grande"]).mundo();
    let base = Encuentro::generar(
        &m,
        &clases_del_espia(),
        &situacion(Mision::Robar(objeto())),
        1,
        &mut Lcg(1),
    )
    .unwrap();
    let con = |clase: u8| {
        let mut e = base.clone();
        e.civilizado = true;
        let ultimo = e.fichas.iter().rposition(|f| f.aliado).unwrap();
        e.fichas[ultimo].clase_personaje = Some(IdClasePersonaje(clase));
        // A alguien se le tiene que ocurrir espiar (§15.1).
        e.fichas[ultimo].personalidad = Personalidad::de(&[Color::Azul, Color::Negro]);
        e.conoce_especiales = e.calcular_conoce_especiales();
        (e.fichas[ultimo].id, e)
    };
    let (ladron, mut e) = con(1);
    assert_eq!(e.elegir_espia(), Some(ladron));
    assert!(e.conoce_especiales());
    let r = e.reconocer(&mut Lcg(7)).unwrap().unwrap();
    let (_, mut otra) = con(1);
    assert_eq!(otra.reconocer(&mut Lcg(7)).unwrap(), Some(r.clone()));
    assert_eq!(
        r.sin_alarma,
        Some(NivelArmadura::Pesada),
        "en la ciudad no hay alarma"
    );
    let cloaca = e
        .contexto
        .caminos
        .iter()
        .find(|c| c.nombre == "alcantarilla")
        .unwrap()
        .clone();
    if e.caminos_adelantados.contains(&cloaca.id) {
        assert!(e.caminos_conocidos().any(|c| c.id == cloaca.id));
    } else if e.espacios_de_oidas.contains(&cloaca.desde) {
        assert!(
            e.caminos_conocidos().all(|c| c.id != cloaca.id),
            "de oídas no alcanza"
        );
    }
    // El hostigador no conoce las entradas de la ciudad: no las tira.
    let (_, mut h) = con(2);
    assert!(!h.conoce_especiales());
    let r = h.reconocer(&mut Lcg(7)).unwrap().unwrap();
    assert!(!r.tiradas.iter().any(|t| matches!(
        t.dato,
        crate::encuentros::preparacion::Dato::EntradaEspecial(_)
    )));
    // El requisito (§3.5): con el mismo dado, alcanza o no según la armadura.
    assert!(alcanza(15, 7, 4, NivelArmadura::Ninguna));
    assert!(alcanza(15, 7, 4, NivelArmadura::Ligera));
    assert!(!alcanza(15, 7, 4, NivelArmadura::Pesada));
    assert!(!alcanza(5, 7, 4, NivelArmadura::Ninguna));
}

/// Aplicar lo elegido: en la ciudad, sin alarma; escondidos, con el plan que
/// corresponde; si el espía no pasó, con la alarma dada (contrato 21, §13, 4).
#[test]
fn aplicar_la_preparacion() {
    use crate::encuentros::preparacion::{Como, Eleccion};
    let m = palacio().bien(2, &["tesoro", "grande"]).mundo();
    let mut base = Encuentro::generar(
        &m,
        &clases_del_espia(),
        &situacion(Mision::Robar(objeto())),
        1,
        &mut Lcg(1),
    )
    .unwrap();
    base.civilizado = true;
    let primero = base.fichas.iter().position(|f| f.aliado).unwrap();
    base.fichas[primero].personalidad = Personalidad::de(&[Color::Azul, Color::Negro]);
    let r = base.clone().reconocer(&mut Lcg(7)).unwrap().unwrap();
    let plan = |e: &Encuentro| {
        e.direccion
            .planes
            .iter()
            .find(|p| p.tipo.del_grupo())
            .unwrap()
            .tipo
    };
    let mut e = base.clone();
    e.aplicar_preparacion(&mut Lcg(3), r.sin_alarma, &Eleccion::default())
        .unwrap();
    assert!(!e.alarma);
    assert_eq!(
        plan(&e),
        TipoPlan::Asaltar,
        "el camino básico entra a la vista"
    );
    let mut e = base.clone();
    let escondido = Eleccion {
        como: Como::Escondido,
        ..Eleccion::default()
    };
    e.aplicar_preparacion(&mut Lcg(3), r.sin_alarma, &escondido)
        .unwrap();
    assert!(!e.alarma);
    assert_eq!(plan(&e), TipoPlan::Infiltrarse);
    // En la ciudad nadie vigila, aunque el espía no haya pasado (§15.2).
    let mut e = base.clone();
    e.aplicar_preparacion(&mut Lcg(3), None, &escondido)
        .unwrap();
    assert!(!e.alarma, "en la ciudad nadie vigila");
    // La carga da la alarma siempre (§15.4).
    let mut e = base.clone();
    let carga = Eleccion {
        como: Como::Carga,
        ..Eleccion::default()
    };
    e.aplicar_preparacion(&mut Lcg(3), r.sin_alarma, &carga)
        .unwrap();
    assert!(e.alarma, "la carga da la alarma");
    // En el campo, sin el bono del espía, tira el vigía.
    let mut e = base.clone();
    e.civilizado = false;
    let llegada = e
        .aplicar_preparacion(&mut Lcg(3), None, &Eleccion::default())
        .unwrap();
    assert!(matches!(
        llegada,
        Some(crate::encuentros::preparacion::Llegada::Vigia(_))
    ));
    assert_eq!(e.alarma, llegada.unwrap().con_alarma());
    // Nadie cauto ni que conozca el lugar: no hay espía.
    let mut e = base.clone();
    e.fichas[primero].personalidad = Personalidad::default();
    assert_eq!(e.reconocer(&mut Lcg(7)).unwrap(), None);
}

/// Cada opción del globo en el caballero y en el ladrón (contrato 21, §13, 5).
#[test]
fn el_equipo_de_cada_opcion() {
    use crate::encuentros::preparacion::{
        Eleccion, OpcionArmadura as A, OpcionArmas as W, OpcionMazas as M,
    };
    use Arma::*;
    let clase = |clave: &str, equipo: Equipo, opcional: Vec<PiezaEquipo>| ClasePersonaje {
        clave: Caracteristica::nueva(clave.into()).unwrap(),
        equipo,
        opcional,
    };
    let caballero = Equipo {
        principal: Some(Espada),
        escudo: Some(Escudo::Mediano),
        casco: Some(Casco::Abierto),
        armadura: Some(Armadura::GambesonMalla),
        ..Equipo::default()
    };
    let ladron = Equipo {
        principal: Some(Espada),
        escudo: Some(Escudo::Chico),
        ..Equipo::default()
    };
    let id = IdClasePersonaje(0);
    let clases = std::sync::Arc::new(
        ClasesPersonaje::nuevas(
            vec![
                clase("persona", Equipo::default(), vec![]),
                clase(
                    "caballero",
                    caballero,
                    vec![
                        PiezaEquipo::Arma(Lanza),
                        PiezaEquipo::Arma(Maza),
                        PiezaEquipo::Arma(Hacha),
                        PiezaEquipo::Casco(Casco::Cerrado),
                        PiezaEquipo::Armadura(Armadura::Malla),
                        PiezaEquipo::Armadura(Armadura::Coraza),
                    ],
                ),
                clase(
                    "ladron",
                    ladron,
                    vec![
                        PiezaEquipo::Arma(Maza),
                        PiezaEquipo::Escudo(Escudo::Mediano),
                    ],
                ),
            ],
            ClasesDeParticipantes {
                sin_clase: id,
                guardia: id,
                guardia_ciudad: id,
                soldado: id,
            },
            EntradasEspeciales::default(),
        )
        .unwrap(),
    );
    let m = palacio().bien(2, &["tesoro", "grande"]).mundo();
    let e = Encuentro::generar(
        &m,
        &clases,
        &situacion(Mision::Robar(objeto())),
        1,
        &mut Lcg(1),
    )
    .unwrap();
    let mut f = e.fichas.iter().find(|f| f.aliado).unwrap().clone();
    let q = |p: Option<Arma>, s: Option<Arma>, esc, casco, arm| Equipo {
        principal: p,
        secundaria: s,
        escudo: esc,
        casco,
        armadura: arm,
        ..Equipo::default()
    };
    let (med, chico, abierto) = (
        Some(Escudo::Mediano),
        Some(Escudo::Chico),
        Some(Casco::Abierto),
    );
    let gm = Some(Armadura::GambesonMalla);
    let base = Eleccion::default();
    let tabla = [
        (
            1,
            Eleccion {
                armadura: A::Pesada,
                ..base
            },
            q(Some(Espada), None, med, Some(Casco::Cerrado), gm),
        ),
        (
            1,
            Eleccion {
                armadura: A::Ligera,
                ..base
            },
            q(Some(Espada), None, med, abierto, Some(Armadura::Coraza)),
        ),
        (
            1,
            Eleccion {
                armadura: A::Ninguna,
                ..base
            },
            q(Some(Espada), None, med, abierto, None),
        ),
        (
            1,
            Eleccion {
                armas: W::Livianas,
                ..base
            },
            q(Some(Espada), None, None, abierto, gm),
        ),
        (
            1,
            Eleccion {
                armas: W::Grandes,
                ..base
            },
            q(Some(Lanza), Some(Espada), med, abierto, gm),
        ),
        (
            1,
            Eleccion {
                mazas: M::Mazas,
                ..base
            },
            q(Some(Espada), Some(Maza), med, abierto, gm),
        ),
        (
            1,
            Eleccion {
                mazas: M::Hachas,
                ..base
            },
            q(Some(Espada), Some(Hacha), med, abierto, gm),
        ),
        (
            2,
            Eleccion {
                armadura: A::Pesada,
                ..base
            },
            ladron,
        ),
        (
            2,
            Eleccion {
                armadura: A::Ligera,
                ..base
            },
            ladron,
        ),
        (
            2,
            Eleccion {
                armas: W::Livianas,
                ..base
            },
            ladron,
        ),
        (
            2,
            Eleccion {
                armas: W::Grandes,
                ..base
            },
            q(Some(Espada), None, med, None, None),
        ),
        (
            2,
            Eleccion {
                mazas: M::Mazas,
                ..base
            },
            q(Some(Espada), Some(Maza), chico, None, None),
        ),
        (
            2,
            Eleccion {
                mazas: M::Hachas,
                ..base
            },
            ladron,
        ),
    ];
    for (k, (c, eleccion, esperado)) in tabla.into_iter().enumerate() {
        f.clase_personaje = Some(IdClasePersonaje(c));
        f.equipo = if c == 1 { caballero } else { ladron };
        assert_eq!(e.equipo_elegido(&f, &eleccion), esperado, "fila {k}");
    }
}

/// Con otra hora, el mismo plano y la misma gente en su lugar: solo cambian
/// los que a esa hora no están o duermen (contrato 21, §13, 6).
#[test]
fn con_otra_hora_el_mismo_plano_y_la_misma_gente() {
    let mundos = [
        ("palacio", palacio().bien(2, &["tesoro", "grande"]).mundo()),
        ("calle", Ficticio::nuevo(&["civilizado"], 4).mundo()),
        (
            "fuerte",
            Ficticio::nuevo(&["fortaleza"], 3)
                .con(
                    TipoRelacion::Gobierna,
                    a(2),
                    ExtremoRelacion::Lugar(lugar(0)),
                )
                .mundo(),
        ),
    ];
    let mut con_menos = 0;
    for (nombre, m) in &mundos {
        let mision = if *nombre == "palacio" {
            Mision::Robar(objeto())
        } else {
            Mision::Matar(actor(2))
        };
        for s in 0..4u64 {
            let con = |hora: u8| {
                let mut sit = situacion(mision);
                sit.hora = hora;
                Encuentro::generar(m, &ClasesPersonaje::de_prueba(), &sit, s, &mut Lcg(s)).unwrap()
            };
            let (mut tarde, mut noche) = (con(crate::encuentros::HORA_DE_LLEGADA), con(2));
            // A alguien se le tiene que ocurrir espiar (contrato 21, §15.1).
            for e in [&mut tarde, &mut noche] {
                let primero = e.fichas.iter().position(|f| f.aliado).unwrap();
                e.fichas[primero].personalidad = Personalidad::de(&[Color::Azul, Color::Negro]);
            }
            let caso = format!("{nombre} {s}");
            // El segundo reconocimiento conserva las formas de entrar y no
            // propone otra hora.
            {
                use crate::encuentros::preparacion::Dato;
                let de_entrar = |r: &crate::encuentros::preparacion::Reconocimiento| {
                    r.tiradas
                        .iter()
                        .filter(|t| {
                            matches!(t.dato, Dato::FormaDeEntrar(_) | Dato::EntradaEspecial(_))
                        })
                        .copied()
                        .collect::<Vec<_>>()
                };
                let r1 = tarde.clone().reconocer(&mut Lcg(s)).unwrap().unwrap();
                let r2 = noche
                    .clone()
                    .reconocer_de_nuevo(&mut Lcg(s + 99), &r1)
                    .unwrap()
                    .unwrap();
                assert_eq!(de_entrar(&r1), de_entrar(&r2), "{caso}");
                assert!(r2.hora_propuesta.is_none(), "{caso}");
            }
            assert_eq!(
                tarde.contexto.espacios.len(),
                noche.contexto.espacios.len(),
                "{caso}"
            );
            assert_eq!(
                tarde
                    .contexto
                    .caminos
                    .iter()
                    .map(|c| &c.casillas)
                    .collect::<Vec<_>>(),
                noche
                    .contexto
                    .caminos
                    .iter()
                    .map(|c| &c.casillas)
                    .collect::<Vec<_>>(),
                "{caso}: el mismo plano"
            );
            let despiertos = |e: &Encuentro| e.fichas.iter().filter(|f| !f.dormido).count();
            con_menos += usize::from(despiertos(&noche) < despiertos(&tarde));
            for f in tarde.fichas.iter().filter(|f| !f.dormido) {
                if let Some(g) = noche
                    .fichas
                    .iter()
                    .find(|g| g.identidad == f.identidad && !g.dormido)
                {
                    assert_eq!(f.posicion, g.posicion, "{caso}: {:?}", f.identidad);
                }
            }
        }
    }
    assert!(con_menos > 0, "de noche hay menos gente despierta");
}
