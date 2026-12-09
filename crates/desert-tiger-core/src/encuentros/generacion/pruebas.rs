//! Pruebas de la deducción del tipo, del responsable y de `generar`
//! (contrato 15, 8.1 y 8.2).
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
        }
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
            vec![ObjetoInicial {
                id: objeto(),
                caracteristicas: if self.tesoro {
                    rasgos(&["tesoro"])
                } else {
                    vec![]
                },
            }],
        )
        .unwrap()
    }
}

fn situacion(mision: Mision) -> SituacionMision {
    SituacionMision {
        lugar: lugar(0),
        grupo: vec![actor(0), actor(1)],
        mision,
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
    let p = |actor_: usize, papel, jefe| Participante {
        actor: actor(actor_),
        papel,
        jefe,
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
    assert_eq!(ps.last().map(|p| p.actor), Some(actor(31)));
    let e = Encuentro::generar(&m, &situacion(Mision::Matar(actor(2))), 0, &mut Fija(0)).unwrap();
    assert_eq!(e.fichas.len(), 32);
}

#[test]
fn generar_valida_la_mision() {
    let mut f = Ficticio::nuevo(&[], 2);
    f.fuera = vec![2];
    f.muertos = vec![3];
    let m = f.mundo();
    let generar = |mision| Encuentro::generar(&m, &situacion(mision), 1, &mut Lcg(0));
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
    let r = Encuentro::generar(&m, &situacion(Mision::Rescatar(actor(2))), 1, &mut Lcg(0));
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
        let uno = Encuentro::generar(&m, &s, 77, &mut Lcg(1)).unwrap();
        let otro = Encuentro::generar(&m, &s, 77, &mut Lcg(9)).unwrap();
        assert_eq!(uno.celdas, otro.celdas, "{rasgos:?}");
        assert_eq!(uno.contexto, otro.contexto, "{rasgos:?}");
        assert_eq!(uno.tipo, tipo::deducir_tipo(&m, &s));
    }
    // En el descampado, otra semilla de lugar da otra disposición.
    let m = Ficticio::nuevo(&[], 1).mundo();
    let s = situacion(Mision::Matar(actor(2)));
    let primero = Encuentro::generar(&m, &s, 0, &mut Lcg(0)).unwrap().celdas;
    assert!((1..8).any(|semilla| {
        Encuentro::generar(&m, &s, semilla, &mut Lcg(0))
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
                let e = Encuentro::generar(&m, &situacion(mision), semilla, &mut Lcg(semilla))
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
fn el_campamento_tiene_centinelas_en_los_pasos_y_una_ronda() {
    let m = Ficticio::nuevo(&[], 6).mundo();
    let defensores: Vec<_> = (3..6).map(actor).collect();
    for semilla in 0..8 {
        let e = Encuentro::fijo_matar(
            &m,
            &[actor(0), actor(1)],
            actor(2),
            &defensores,
            &mut Lcg(semilla),
            RecetaLegado::Campamento,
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
        // El jefe junto al fuego, mirando hacia el oeste; un centinela a dos
        // pasos de cada hueco, mirándolo; y una ronda por detrás de los dos.
        let a = apostados(&e);
        assert_eq!(a.len(), 4, "semilla {semilla}");
        assert_eq!((a[0].0, a[0].1, a[0].2.0), ((27, 8), false, -1));
        assert_eq!(a[1], ((23, norte), false, (-1, 0)));
        assert_eq!(a[2], ((23, sur), false, (-1, 0)));
        assert_eq!((a[3].0, a[3].1), ((24, norte), true));
    }
}

#[test]
fn el_palacio_vigila_cada_puerta_de_cada_sala() {
    let m = Ficticio::nuevo(&[], 8).mundo();
    let defensores: Vec<_> = (3..9).map(actor).collect();
    let e = Encuentro::fijo_matar(
        &m,
        &[actor(0), actor(1)],
        actor(2),
        &defensores,
        &mut Lcg(0),
        RecetaLegado::Palacio,
    )
    .unwrap();
    let puestos: Vec<_> = apostados(&e).into_iter().map(|(p, r, _)| (p, r)).collect();
    assert_eq!(
        puestos,
        vec![
            // Salón del objetivo: el jefe, el arco, la puerta lateral y una
            // ronda entre los dos.
            ((27, 8), false),
            ((24, 8), false),
            ((24, 2), false),
            ((25, 8), true),
            // Sala intermedia: la puerta principal, el pasillo de servicio y
            // una ronda.
            ((14, 8), false),
            ((14, 14), false),
            ((15, 8), true),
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
        RecetaLegado::Recinto,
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
                        let e = Encuentro::generar(&m, &s, semilla, &mut Lcg(semilla))
                            .unwrap_or_else(|e| {
                                panic!("{rasgos:?} {gobierna} {semilla} {n} {mision:?}: {e:?}")
                            });
                        let guardias = e.fichas.iter().filter(|f| !f.aliado).count();
                        assert_eq!(guardias, n + 1, "el jefe y sus guardias");
                        // En las recetas de hoy, el blanco está en el último
                        // espacio.
                        let blanco = IdEspacio(e.contexto.espacios.len() as u16 - 1);
                        let accesos = e.accesos_del_blanco(blanco);
                        let en_el_blanco = apostados(&e)
                            .iter()
                            .filter(|((x, y), ..)| {
                                e.espacio_en(Posicion { x: *x, y: *y, z: 1 }) == Some(blanco)
                            })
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
