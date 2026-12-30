//! Gran puerto dentro de las calles (diseño, 4.2, «Gran puerto»): una franja
//! de barrio viejo con la calle de los carros, el muro del recinto con su
//! portón, la aduana y los depósitos contra el muro, el malecón, los muelles
//! de piedra con barcos sobre las dársenas y el astillero con su varadero.
//!
//! Se dibuja con la entrada al oeste y el mar al este:
//!
//! ```text
//!   barrio  callejón │ depósito norte │ m  |=== muelle ======
//!   viejo            │────────────────│ a  |~~ barco ~~~~~~~
//!   ==carros==  portón zaguán ─────── │ l  |~~~~~~~~~~~~~~~~
//!                    │ aduana         │ e  |=== muelle ======
//!                    │ depósito sur   │ c  |~~~~~~~~~~~~~~~~
//!        alcantarilla por debajo ───> │ ó  ┌ astillero ┐ rampa ~~
//!                    │                │ n  └───────────┘ ~~~~~~~
//! ```
//!
//! Al final se orienta al azar.
use super::super::super::*;
use super::super::Uso;
use super::super::plano::{Plano, Punto, Zona};
use super::calles::{self, entre};
use super::viejo;

/// Dónde espera el blanco, según su oficio (diseño, 4.2).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Puesto {
    /// La gente del mar: en el muelle, junto a su barco.
    Barco,
    /// El estibador: en la zona de carga del malecón.
    Carga,
    /// El aduanero, y quien no tiene un oficio del puerto: en la sala del
    /// jefe de aduana.
    Aduana,
}

/// Lo mismo que las calles: las casas del barrio tienen pisos y terraza.
const ALTURA: u16 = crate::encuentros::MAX_ALTURA;
/// Losa de la planta baja: deja lugar abajo para las dársenas hondas y la
/// alcantarilla.
const NIVEL: u16 = 3;
/// Donde se para una ficha en la planta baja.
const BAJA: u16 = NIVEL + 1;
/// Losa de la terraza y de los entrepisos.
const ALTO: u16 = NIVEL + 3;
/// Tope del muro del recinto, de los depósitos y del despacho.
const TECHO: u16 = ALTO + 2;
/// Tope de los muros de un piso.
const DINTEL: u16 = NIVEL + 2;
/// Medidas: la franja de barrio, los edificios contra el muro, el malecón y
/// la zona de muelles.
/// Ancho del barrio viejo, callejón incluido (plan 075, paso 9b).
const FRANJA: (u16, u16) = (18, 22);
const EDIFICIOS: (u16, u16) = (11, 13);
const MALECON: (u16, u16) = (7, 9);
const MUELLES: (u16, u16) = (15, 18);
const ALTO_MAPA: (u16, u16) = (38, 42);
/// Filas del astillero, muros incluidos, contra el borde sur.
const ASTILLERO: u16 = 9;
/// Cuántos muelles de piedra entran en el agua.
const CUANTOS_MUELLES: (u16, u16) = (2, 3);
/// Largo de un barco.
const LARGO_BARCO: (u16, u16) = (6, 8);
/// Pilas de carga sueltas en el malecón.
const PILAS: (u16, u16) = (6, 10);

fn en(x: u16, y: u16, z: u16) -> Posicion {
    Posicion { x, y, z }
}

/// Un depósito: sus filas, muros incluidos.
struct Deposito {
    y0: u16,
    y1: u16,
}

/// Muro solo en el piso de arriba: de la losa alta hasta el tope.
fn muro_alto(p: &mut Plano, zona: Zona) {
    for y in zona.y0..=zona.y1 {
        for x in zona.x0..=zona.x1 {
            for z in ALTO + 1..=TECHO {
                p.poner(en(x, y, z), Celda::Muro);
            }
        }
    }
}

pub(crate) fn construir(
    puesto: Puesto,
    azar: &mut dyn FuenteAzar,
) -> Result<Plano, ErrorEncuentro> {
    // Medidas, de oeste a este.
    let xm = entre(azar, FRANJA)?;
    let xq = xm + entre(azar, EDIFICIOS)?;
    let xd = xq + entre(azar, MALECON)?;
    let ancho = xd + entre(azar, MUELLES)?;
    let alto = entre(azar, ALTO_MAPA)?;
    let medio = alto / 2;
    // La aduana, centrada en el portón; el zaguán, en las filas medio - 1 y
    // medio; las dos mitades de la aduana, de tres filas cada una.
    let (ya0, ya1) = (medio - 6, medio + 5);
    let xdiv = xm + 6;
    let norte = Deposito { y0: 0, y1: ya0 };
    let sur = Deposito {
        y0: ya1,
        y1: alto - 1,
    };
    let atras_norte = sortear(azar, 2)? == 0;
    let entrepiso_norte = sortear(azar, 2)? == 0;
    // El astillero, al sur del malecón, se adentra en el agua; su rampa baja
    // a la dársena.
    let yh = alto - ASTILLERO;
    let (x0h, x1h) = (xq + 2, xd + 5);
    let (r0, r1) = (yh + 2, yh + 5);

    let mut p = Plano::nuevo(ancho, alto, ALTURA)?;
    p.con_subsuelo(NIVEL)?;
    p.rellenar(Zona::nueva(0, 0, ancho - 1, alto - 1), Celda::Suelo);

    // Las dársenas: agua honda, con la superficie un nivel por debajo del
    // malecón, como un muelle de verdad.
    p.inundar(
        Zona::nueva(xd, 0, ancho - 1, alto - 1),
        NIVEL - 3,
        3,
        Agua::Mar,
    );
    p.rellenar(Zona::nueva(xd, yh, x1h, alto - 1), Celda::Suelo);

    // La calle de los carros hace de plaza: las callejuelas llegan a ella.
    // El callejón queda fuera de la tierra del barrio.
    let primer_espacio = p.contexto.espacios.len();
    let barrio_ = viejo::levantar(
        &mut p,
        Zona::nueva(0, 0, xm - 3, alto - 1),
        (0, medio),
        (1, 1),
        false,
        None,
        &|_, _| false,
        None,
        false,
        Some(Zona::nueva(0, medio - 2, xm - 3, medio + 1)),
        azar,
    )?;
    let del_barrio = primer_espacio..p.contexto.espacios.len();

    // Muelles de piedra que entran en el agua, con un barco amarrado al
    // costado sur de cada uno, al norte del astillero.
    let cuantos = entre(azar, CUANTOS_MUELLES)?;
    let mut muelles = vec![];
    for i in 1..=cuantos {
        let y = i * (yh - 3) / (cuantos + 1);
        p.rellenar(Zona::nueva(xd, y, ancho - 3, y + 2), Celda::Suelo);
        let largo = entre(azar, LARGO_BARCO)?.min(ancho - 4 - xd);
        if y + 5 < yh {
            for x in xd + 1..xd + 1 + largo {
                for yb in y + 3..=y + 4 {
                    for z in NIVEL..=BAJA + 1 {
                        p.poner(en(x, yb, z), Celda::Muro);
                    }
                }
            }
            // El mástil, con la vela recogida encima.
            let m = en(xd + 1 + largo / 2, y + 3, BAJA + 2);
            p.adorno(m, Adorno::Mastil);
        }
        muelles.push((y, largo));
    }
    // Grúas grandes en el borde del malecón, junto a los muelles.
    for &(y, _) in &muelles {
        if y >= 3 {
            p.rellenar(Zona::nueva(xd - 2, y - 2, xd - 1, y - 1), Celda::Muro);
        }
    }

    // Espacios. Las calles se quedan con el muro del recinto; el malecón, con
    // todo lo que no es de un edificio.
    let todo = ALTURA - 1;
    let calles = p.espacio_entre("calles", Zona::nueva(0, 0, xm, alto - 1), NIVEL, todo);
    // La alcantarilla corre bajo el depósito sur, del callejón al malecón.
    // Termina en una reja; del otro lado, el pie de la escalera que sube al
    // malecón ya es del puerto (contrato 20, §11.12).
    let rt = ya1 + 3;
    let alcantarilla = p.espacio_entre(
        "alcantarilla",
        Zona::nueva(xm - 1, ya1, xq - 1, rt + 3),
        0,
        NIVEL - 1,
    );
    let pie = p.espacio_entre(
        "pie de la escalera del malecón",
        Zona::nueva(xq, rt, xq + 1, rt + 3),
        0,
        NIVEL - 1,
    );
    let despacho = p.espacio_entre(
        "despacho del jefe de aduana",
        Zona::nueva(xdiv, ya0, xq - 1, medio - 2),
        ALTO,
        todo,
    );
    let terraza = p.espacio_entre(
        "terraza de la aduana",
        Zona::nueva(xm + 1, ya0, xq - 1, medio - 2),
        ALTO,
        todo,
    );
    let zaguan = p.espacio_entre(
        "zaguán de la aduana",
        Zona::nueva(xm + 1, medio - 2, xq - 1, medio + 1),
        NIVEL,
        todo,
    );
    let oficinas = p.espacio_entre(
        "oficinas de la aduana",
        Zona::nueva(xm + 1, ya0, xdiv, medio - 3),
        NIVEL,
        DINTEL,
    );
    let archivo = p.espacio_entre(
        "archivo de la aduana",
        Zona::nueva(xdiv + 1, ya0, xq - 2, medio - 3),
        NIVEL,
        DINTEL,
    );
    let calabozo = p.espacio_entre(
        "calabozo",
        Zona::nueva(xm + 1, medio + 2, xdiv, ya1 - 1),
        NIVEL,
        todo,
    );
    let camara = p.espacio_entre(
        "cámara de lo decomisado",
        Zona::nueva(xdiv + 1, medio + 2, xq - 2, ya1 - 1),
        NIVEL,
        todo,
    );
    let mut depositos = vec![];
    for (d, nombre, con_entrepiso) in [
        (&norte, "norte", entrepiso_norte),
        (&sur, "sur", !entrepiso_norte),
    ] {
        let interior = Zona::nueva(xm + 1, d.y0 + 1, xq - 2, d.y1 - 1);
        let arriba = con_entrepiso.then(|| {
            p.espacio_entre(
                &format!("entrepiso del depósito {nombre}"),
                interior,
                ALTO,
                todo,
            )
        });
        let tope = if con_entrepiso { DINTEL } else { todo };
        let abajo = p.espacio_entre(
            &format!("depósito {nombre}"),
            Zona::nueva(xm + 1, d.y0, xq - 2, d.y1 - 1),
            NIVEL,
            tope,
        );
        p.uso(abajo, Uso::Deposito);
        depositos.push((d, abajo, arriba));
    }
    let varadero = p.espacio_entre("varadero", Zona::nueva(x1h, r0, x1h + 2, r1), 0, todo);
    let astillero = p.espacio_entre(
        "astillero",
        Zona::nueva(x0h + 1, yh + 1, x1h - 1, alto - 2),
        NIVEL,
        todo,
    );
    let malecon = p.espacio_entre(
        "malecón",
        Zona::nueva(xm + 1, 0, ancho - 1, alto - 1),
        NIVEL,
        todo,
    );

    // El muro del recinto, de borde a borde, con el portón de dos hojas al
    // final de la calle de los carros.
    p.levantar(Zona::nueva(xm, 0, xm, alto - 1), TECHO);
    for y in [medio - 1, medio] {
        let hoja = Zona::casilla(xm, y);
        let [c] = p.muro_con_aberturas(hoja, TECHO, &[hoja], (calles, zaguan))[..] else {
            unreachable!("un hueco, una conexión");
        };
        p.puerta_de(c, TipoPuerta::Calle)?;
    }

    // Los depósitos: muros altos, un portón ancho al malecón, hileras de
    // pilas que tapan la vista y, en uno, la puerta de atrás al callejón.
    for (i, (d, abajo, arriba)) in depositos.iter().enumerate() {
        let (d0, d1) = (d.y0, d.y1);
        p.levantar(Zona::nueva(xm, d0, xq - 1, d0), TECHO);
        p.levantar(Zona::nueva(xm, d1, xq - 1, d1), TECHO);
        p.levantar(Zona::nueva(xq - 1, d0, xq - 1, d1), TECHO);
        let m = (d0 + d1) / 2;
        let porton = Zona::nueva(xq - 1, m - 1, xq - 1, m);
        p.muro_con_aberturas(porton, TECHO, &[porton], (*abajo, malecon));
        if (i == 0) == atras_norte {
            let atras = Zona::casilla(xm, m);
            let [c] = p.muro_con_aberturas(atras, TECHO, &[atras], (calles, *abajo))[..] else {
                unreachable!("un hueco, una conexión");
            };
            p.puerta_de(c, TipoPuerta::Calle)?;
        }
        for x in (xm + 3..=xq - 4).step_by(2) {
            for y in d0 + 2..=d1 - 2 {
                if y != m {
                    p.levantar(Zona::casilla(x, y), DINTEL);
                }
            }
        }
        if let Some(arriba) = arriba {
            p.plataforma(Zona::nueva(xm + 1, d0 + 1, xq - 2, d1 - 1), ALTO, &[]);
            p.escalera(
                (0..4).map(|k| en(xm + 1 + k, d0 + 1, BAJA + k)).collect(),
                (*abajo, *arriba),
            );
            p.escalera(
                (0..4).map(|k| en(xq - 2 - k, d1 - 1, BAJA + k)).collect(),
                (*abajo, *arriba),
            );
        }
    }

    // La aduana: el zaguán la cruza del portón al malecón; al norte, las
    // oficinas y el archivo, con la terraza y el despacho del jefe encima; al
    // sur, el calabozo y la cámara, cerrados.
    p.levantar(Zona::nueva(xq - 1, ya0, xq - 1, ya1), DINTEL);
    p.levantar(Zona::nueva(xdiv, ya0, xdiv, medio - 2), DINTEL);
    p.levantar(Zona::nueva(xdiv, medio + 1, xdiv, ya1), DINTEL);
    let salida = Zona::nueva(xq - 1, medio - 1, xq - 1, medio);
    p.muro_con_aberturas(salida, DINTEL, &[salida], (zaguan, malecon));
    let al_norte = Zona::casilla(xm + 2, medio - 2);
    p.muro_con_aberturas(
        Zona::nueva(xm + 1, medio - 2, xq - 1, medio - 2),
        DINTEL,
        &[al_norte],
        (zaguan, oficinas),
    );
    let entre_salas = Zona::casilla(xdiv, medio - 4);
    p.muro_con_aberturas(entre_salas, DINTEL, &[entre_salas], (oficinas, archivo));
    let al_malecon = Zona::casilla(xq - 1, ya0 + 2);
    p.muro_con_aberturas(al_malecon, DINTEL, &[al_malecon], (archivo, malecon));
    p.levantar(Zona::nueva(xm + 1, medio + 1, xq - 1, medio + 1), DINTEL);
    for (x, cuarto) in [(xm + 2, calabozo), (xq - 3, camara)] {
        let hueco = Zona::casilla(x, medio + 1);
        let [c] = p.muro_con_aberturas(hueco, DINTEL, &[hueco], (zaguan, cuarto))[..] else {
            unreachable!("un hueco, una conexión");
        };
        p.puerta(c)?;
    }
    p.plataforma(Zona::nueva(xm + 1, ya0 + 1, xq - 2, medio - 3), ALTO, &[]);
    // El despacho, cerrado arriba sobre el archivo, con una puerta a la
    // terraza. Se sube a la terraza desde las oficinas y al despacho desde el
    // archivo.
    muro_alto(&mut p, Zona::nueva(xdiv, ya0, xq - 1, ya0));
    muro_alto(&mut p, Zona::nueva(xdiv, medio - 2, xq - 1, medio - 2));
    muro_alto(&mut p, Zona::nueva(xq - 1, ya0, xq - 1, medio - 2));
    muro_alto(&mut p, Zona::nueva(xdiv, ya0, xdiv, medio - 2));
    let puerta_despacho = en(xdiv, medio - 3, ALTO + 1);
    for z in ALTO + 1..=TECHO {
        p.poner(
            Posicion {
                z,
                ..puerta_despacho
            },
            Celda::Aire,
        );
    }
    p.conexion(terraza, despacho, vec![puerta_despacho]);
    p.escalera(
        (0..4).map(|k| en(xm + 1 + k, ya0 + 1, BAJA + k)).collect(),
        (oficinas, terraza),
    );
    p.escalera(
        (0..4).map(|k| en(xq - 2 - k, ya0 + 1, BAJA + k)).collect(),
        (archivo, despacho),
    );

    // La alcantarilla: baja por una escalera en el callejón, cruza bajo el
    // muro y el depósito sur y sube al malecón.
    p.excavar(Zona::nueva(xm - 1, rt, xq + 1, rt), 0);
    p.escalera(
        (0..4).map(|k| en(xm - 1, ya1 + k, BAJA - k)).collect(),
        (calles, alcantarilla),
    );
    let reja = p.conexion(alcantarilla, pie, vec![en(xq, rt, 1)]);
    let reja = p.puerta(reja)?;
    p.cerradura(reja, TipoCerradura::DeGuardas)?;
    p.escalera(
        (0..4).map(|k| en(xq + 1, rt + k, 1 + k)).collect(),
        (pie, malecon),
    );

    // Caminos de infiltración (contrato 20, §11.12). La alcantarilla, de
    // ladrón: del callejón, por el canal y la reja, al malecón.
    let mut cadena: Vec<Posicion> = (0..4).map(|k| en(xm - 1, ya1 + k, BAJA - k)).collect();
    cadena.extend((xm..=xq + 1).map(|x| en(x, rt, 1)));
    cadena.extend((1..4).map(|k| en(xq + 1, rt + k, 1 + k)));
    p.contexto.caminos.push(CaminoDeInfiltracion {
        id: IdCamino(0),
        nombre: "alcantarilla".into(),
        casillas: cadena,
        desde: calles,
        hacia: malecon,
        para: ParaQue::Entrar,
        ojos: Ojos::Especial,
        vigilancia: Vigilancia::CasiNunca,
    });
    // Los dos muros, de aventurero: desde el callejón se trepa el muro del
    // recinto hasta arriba y se baja del otro lado, a un depósito o a la
    // terraza de la aduana.
    let muro = |p: &mut Plano, nombre: &str, y: u16, abajo: u16, hacia, vigilancia| {
        let mut cadena: Vec<Posicion> = (BAJA..=TECHO).map(|z| en(xm - 1, y, z)).collect();
        cadena.push(en(xm, y, TECHO + 1));
        cadena.extend((abajo..=TECHO).rev().map(|z| en(xm + 1, y, z)));
        let id = IdCamino(p.contexto.caminos.len() as u16);
        p.contexto.caminos.push(CaminoDeInfiltracion {
            id,
            nombre: nombre.into(),
            casillas: cadena,
            desde: calles,
            hacia,
            para: ParaQue::Entrar,
            ojos: Ojos::Aventurero,
            vigilancia,
        });
    };
    // El depósito: lejos de su puerta de atrás, de las escaleras del
    // entrepiso, si tiene, y de la boca de la alcantarilla en el callejón.
    let (d, abajo, arriba) = depositos[usize::from(sortear(azar, 2)? == 0)];
    let m = (d.y0 + d.y1) / 2;
    let filas: Vec<u16> = (d.y0 + 3..=d.y1 - 3)
        .filter(|y| y.abs_diff(m) > 2 && !(ya1..=rt + 1).contains(y))
        .collect();
    if !filas.is_empty() {
        let y = filas[sortear(azar, filas.len())?];
        let (hasta, piso) = match arriba {
            Some(a) => (a, ALTO + 1),
            None => (abajo, BAJA),
        };
        muro(
            &mut p,
            "muro del depósito",
            y,
            piso,
            hasta,
            Vigilancia::Poco,
        );
    }
    // La terraza, junto al portón: lejos de la escalera de las oficinas.
    let filas: Vec<u16> = (ya0 + 2..=medio - 3).collect();
    if !filas.is_empty() {
        let y = filas[sortear(azar, filas.len())?];
        muro(
            &mut p,
            "muro de la terraza",
            y,
            ALTO + 1,
            terraza,
            Vigilancia::AVeces,
        );
    }

    // El astillero: un galpón grande con un portón al malecón, un barco
    // sobre calzas y, del lado del agua, la rampa del varadero, que baja por
    // debajo de la superficie.
    p.levantar(Zona::nueva(x0h, yh, x0h, alto - 1), TECHO);
    p.levantar(Zona::nueva(x0h, alto - 1, x1h, alto - 1), TECHO);
    let porton = Zona::nueva(x0h + 2, yh, x0h + 4, yh);
    p.muro_con_aberturas(
        Zona::nueva(x0h, yh, x1h, yh),
        TECHO,
        &[porton],
        (malecon, astillero),
    );
    for y in yh..alto {
        if !(r0..=r1).contains(&y) {
            p.levantar(Zona::casilla(x1h, y), TECHO);
        }
    }
    for x in x0h + 2..=x1h - 2 {
        for y in r0 + 1..=r0 + 2 {
            for z in BAJA..=BAJA + 1 {
                p.poner(en(x, y, z), Celda::Muro);
            }
        }
    }
    for y in r0..=r1 {
        p.escalera(
            vec![
                en(x1h - 1, y, BAJA),
                en(x1h, y, NIVEL),
                en(x1h + 1, y, NIVEL - 1),
            ],
            (astillero, varadero),
        );
    }

    // Pilas de carga sueltas en el malecón: tapan a medias, lejos de la
    // salida del zaguán, de la alcantarilla y del borde.
    let mut libres: Vec<(u16, u16)> = (xq + 3..xd - 2)
        .flat_map(|x| (1..yh - 1).map(move |y| (x, y)))
        .filter(|&(_, y)| y.abs_diff(medio) > 2)
        .collect();
    for _ in 0..entre(azar, PILAS)? {
        if libres.is_empty() {
            break;
        }
        let (x, y) = libres.remove(sortear(azar, libres.len())?);
        p.poner(en(x, y, BAJA), Celda::Muro);
        libres.retain(|&(a, b)| a.abs_diff(x) > 1 || b.abs_diff(y) > 1);
    }

    // Lugares con significado: el honor según el puesto, el tesoro en la
    // cámara y el prisionero en el calabozo.
    let (honor, blanco) = match puesto {
        Puesto::Barco => {
            let (y, largo) = muelles[0];
            (en(xd + 1 + largo / 2, y + 2, BAJA), malecon)
        }
        Puesto::Carga => (en(xq + 1, medio, BAJA), malecon),
        Puesto::Aduana => (en(xq - 3, medio - 3, ALTO + 1), despacho),
    };
    p.punto(Punto::Honor, honor);
    p.punto(Punto::Tesoro, en(xq - 3, ya1 - 1, BAJA));
    p.punto(Punto::Cautiverio, en(xm + 2, ya1 - 1, BAJA));

    // La entrada, en el borde oeste, sobre la calle de los carros.
    let entrada = en(0, medio, BAJA);
    viejo::conectar(&mut p, barrio_, azar)?;
    calles::salida(&mut p, calles, entrada);
    p.entrada = entrada;
    p.referencias = vec![("entrada".into(), entrada), ("objetivo".into(), honor)];
    p.espacio_entrada = calles;
    p.espacio_blanco = blanco;
    // El puerto es todo lo que no es calle, alcantarilla ni casa del barrio.
    p.asentamiento = (0..p.contexto.espacios.len() as u16)
        .map(IdEspacio)
        .filter(|e| ![calles, alcantarilla].contains(e))
        .filter(|e| !del_barrio.contains(&usize::from(e.0)))
        .collect();
    p.uso(calles, Uso::Calle);
    // La calle de los carros llega al portón.
    p.contexto.calles_principales.insert(calles);
    p.uso(oficinas, Uso::Oficina);
    p.uso(despacho, Uso::Oficina);
    p.uso(archivo, Uso::Archivo);
    p.uso(malecon, Uso::Muelle);
    p.uso(astillero, Uso::Astillero);
    p.orientar(azar)?;
    Ok(p)
}
