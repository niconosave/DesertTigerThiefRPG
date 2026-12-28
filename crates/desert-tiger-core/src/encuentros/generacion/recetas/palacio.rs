//! Palacio dentro de las calles (diseño, 4.2): un patio expuesto rodeado por
//! dos alas con galerías, la sala de honor del otro lado del patio, tres
//! entradas (principal, servicio y alcantarilla) y tres niveles (subsuelo,
//! planta baja y primer piso).
//!
//! Se dibuja con la entrada al oeste y el palacio contra el borde este:
//!
//! ```text
//!   agua (si es puerto)
//!   calle norte ............................. (alcantarilla debajo)
//!   manzanas  avenida  ┌ ala norte ──────┬─────────┐
//!   y plaza            │ galería ········│         │
//!                      vestíbulo  patio  │  honor  │
//!                      │ galería ········│         │
//!                      └ ala sur ────────┴─────────┘
//!   calle sur ................................
//! ```
//!
//! El subsuelo queda debajo de la primera sala del ala norte; reflejar el
//! plano lo pasa al sur. Al final se orienta al azar.
use super::super::super::*;
use super::super::Uso;
use super::super::plano::{Plano, Punto, Zona};
use super::super::tipo::Ambiente;
use super::barrio::Barrio;
use super::calles::{self, Amarre, entre};
use super::{nuevo, viejo};

/// Filas de agua del amarre, al norte.
const AGUA: (u16, u16) = (11, 13);

/// Lo mismo que las calles: las casas del barrio tienen pisos y terraza.
const ALTURA: u16 = crate::encuentros::MAX_ALTURA;
/// Losa de la planta baja y de la calle: el subsuelo camina en z 1.
const NIVEL: u16 = 3;
/// Donde se para una ficha en la planta baja.
const BAJA: u16 = NIVEL + 1;
/// Losa del primer piso; se camina en z 7.
const ALTO: u16 = NIVEL + 3;
/// Tope de los muros de dos pisos.
const TECHO: u16 = ALTO + 2;
/// Tope de los muros de un piso.
const DINTEL: u16 = NIVEL + 2;
/// Filas de calle alrededor del palacio y columnas de la avenida.
const CALLE: u16 = 3;
const VESTIBULO: u16 = 3;
/// La franja del barrio, al oeste de la avenida (plan 075, paso 9b): el
/// viejo, de callejuelas; el nuevo, la calle del borde y una manzana.
const ANCHO_VIEJO: (u16, u16) = (20, 26);
const ANCHO_NUEVO: (u16, u16) = (25, 31);
const FONDO_ALA: (u16, u16) = (4, 5);
const ANCHO_PATIO: (u16, u16) = (8, 12);
const ALTO_PATIO: (u16, u16) = (5, 7);
const FONDO_HONOR: (u16, u16) = (5, 6);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Lado {
    Norte,
    Sur,
}
impl Lado {
    fn otro(self) -> Self {
        match self {
            Self::Norte => Self::Sur,
            Self::Sur => Self::Norte,
        }
    }
}

/// Medidas del palacio en el dibujo canónico.
struct Medidas {
    /// Muros exteriores norte y sur.
    y0: u16,
    y1: u16,
    fondo_ala: u16,
    /// Fila del medio del patio.
    medio: u16,
}
impl Medidas {
    /// Fila `k` del ala desde su muro exterior (1 es la pegada al muro).
    fn fila(&self, lado: Lado, k: u16) -> u16 {
        match lado {
            Lado::Norte => self.y0 + k,
            Lado::Sur => self.y1 - k,
        }
    }
    fn muro_exterior(&self, lado: Lado) -> u16 {
        self.fila(lado, 0)
    }
    /// Muro entre el ala y la galería.
    fn muro_galeria(&self, lado: Lado) -> u16 {
        self.fila(lado, self.fondo_ala + 1)
    }
    /// Filas del ala, muros incluidos, de menor a mayor.
    fn filas_ala(&self, lado: Lado) -> (u16, u16) {
        let (a, b) = (self.muro_exterior(lado), self.muro_galeria(lado));
        (a.min(b), a.max(b))
    }
    /// Filas interiores del ala.
    fn interior_ala(&self, lado: Lado) -> (u16, u16) {
        let (a, b) = self.filas_ala(lado);
        (a + 1, b - 1)
    }
    /// Del vestíbulo y el patio: entre los dos muros de galería.
    fn filas_centro(&self) -> (u16, u16) {
        (
            self.muro_galeria(Lado::Norte) + 1,
            self.muro_galeria(Lado::Sur) - 1,
        )
    }
}

/// Las dos salas de un ala.
struct Ala {
    primera: IdEspacio,
    segunda: IdEspacio,
}

fn en(x: u16, y: u16, z: u16) -> Posicion {
    Posicion { x, y, z }
}

/// El barrio que se levantó al oeste, para conectarlo al final.
enum Levantado {
    Viejo(viejo::Viejo),
    Nuevo(nuevo::Nuevo),
}

pub(crate) fn construir(
    barrio: Barrio,
    ambiente: &BTreeSet<Ambiente>,
    azar: &mut dyn FuenteAzar,
) -> Result<Plano, ErrorEncuentro> {
    // Medidas.
    let ancho_manzanas = entre(
        azar,
        match barrio {
            Barrio::Viejo => ANCHO_VIEJO,
            Barrio::Ordenado => ANCHO_NUEVO,
        },
    )?;
    let fondo_ala = entre(azar, FONDO_ALA)?;
    let ancho_patio = entre(azar, ANCHO_PATIO)?;
    let alto_patio = entre(azar, ALTO_PATIO)?;
    let fondo_honor = entre(azar, FONDO_HONOR)?;
    let amarre = Amarre::de(ambiente);
    let agua = if amarre == Amarre::Ninguno {
        0
    } else {
        entre(azar, AGUA)?
    };
    let x0 = ancho_manzanas + CALLE;
    let xa = x0 + VESTIBULO + 2;
    let xb = xa + ancho_patio - 1;
    let x1 = xb + fondo_honor + 2;
    let y0 = agua + CALLE;
    let y1 = y0 + 2 * fondo_ala + alto_patio + 7;
    let (ancho, alto) = (x1 + 1, y1 + CALLE + 1);
    // La primera sala de cada ala va de la pared oeste hasta `division`; deja
    // lugar a las escaleras y a la segunda sala.
    let division = entre(azar, (x0 + 8, xb - 4))?;
    let m = Medidas {
        y0,
        y1,
        fondo_ala,
        medio: (y0 + fondo_ala + 2 + y1 - fondo_ala - 2) / 2,
    };
    let lado_alto = if sortear(azar, 2)? == 0 {
        Lado::Norte
    } else {
        Lado::Sur
    };
    let lado_servicio = if sortear(azar, 2)? == 0 {
        Lado::Norte
    } else {
        Lado::Sur
    };
    let tesoro_arriba = sortear(azar, 2)? == 0;
    // Sin el tesoro arriba, la segunda sala del ala sin primer piso es la
    // cámara del tesoro: solo se entra desde la sala de honor.
    let camara = (!tesoro_arriba).then_some(lado_alto.otro());
    // Donde se duerme (contrato 15, 4.17): el cuarto del servicio es la
    // segunda sala del ala sin cámara del tesoro; el cuerpo de guardia, la
    // primera de la otra.
    let lado_cuarto = camara.map_or(Lado::Sur, Lado::otro);

    let mut p = Plano::nuevo(ancho, alto, ALTURA)?;
    p.con_subsuelo(NIVEL)?;
    p.rellenar(Zona::nueva(0, 0, ancho - 1, alto - 1), Celda::Suelo);

    // Calles: manzanas al oeste, la avenida frente al palacio y una calle a
    // cada lado; con puerto, el agua al norte.
    let (pc0, pc1) = m.filas_centro();
    let frente = x0 - CALLE - 1;
    // El barrio llega hasta el palacio: la avenida es su plaza (viejo) o la
    // calle de enfrente de su hilera del este (nuevo). Con agua, queda una
    // calle junto a la orilla.
    let plaza = Zona::nueva(frente + 1, pc0, x0 - 1, pc1);
    let tierra = Zona::nueva(0, if agua > 0 { y0 } else { 0 }, x0 - 1, alto - 1);
    // La avenida va de punta a punta: lleva a las calles del norte y del
    // sur del palacio.
    let avenida = Zona::nueva(frente + 1, tierra.y0, x0 - 1, tierra.y1);
    let primer_espacio = p.contexto.espacios.len();
    let barrio_ = match barrio {
        Barrio::Viejo => Levantado::Viejo(viejo::levantar(
            &mut p,
            tierra,
            (0, m.medio),
            (1, 1),
            false,
            None,
            &|_, _| false,
            None,
            false,
            Some(avenida),
            azar,
        )?),
        Barrio::Ordenado => Levantado::Nuevo(nuevo::levantar(
            &mut p,
            tierra,
            false,
            false,
            ambiente.contains(&Ambiente::Fertil),
            Some((frente, m.medio)),
            None,
            azar,
        )?),
    };
    let del_barrio = primer_espacio..p.contexto.espacios.len();
    if ambiente.contains(&Ambiente::Mercado) {
        calles::mercado(&mut p, plaza, en(x0 - 1, m.medio, BAJA), None);
    }
    if agua > 0 {
        // El amarre principal, frente al barrio y lejos del palacio.
        let principal = entre(azar, (2, (ancho_manzanas / 2).max(2)))?;
        calles::amarre(&mut p, amarre, agua, ambiente, principal, &[x0 + 1], azar)?;
    }

    // Espacios. Cada muro, con sus huecos, es del espacio de afuera (el más
    // cercano a la entrada): ver una puerta no muestra lo que hay detrás.
    let todo = ALTURA - 1;
    let (i0n, i1n) = m.interior_ala(Lado::Norte);
    let calle = p.espacio_entre("calles", Zona::nueva(0, 0, x0, alto - 1), NIVEL, todo);
    let calle_norte = p.espacio_entre("calle norte", Zona::nueva(x0 + 1, 0, x1, y0), NIVEL, todo);
    let calle_sur = p.espacio_entre(
        "calle sur",
        Zona::nueva(x0 + 1, y1, x1, alto - 1),
        NIVEL,
        todo,
    );
    let alcantarilla = p.espacio_entre(
        "alcantarilla",
        Zona::nueva(x0 + 1, y0 - 2, x0 + 7, y0),
        0,
        NIVEL - 1,
    );
    let subsuelo = p.espacio_entre(
        "calabozo",
        Zona::nueva(x0 + 1, i0n, division - 1, i1n),
        0,
        NIVEL - 1,
    );
    let vestibulo = p.espacio_entre(
        "vestíbulo",
        Zona::nueva(x0 + 1, pc0 - 1, xa - 1, pc1 + 1),
        NIVEL,
        TECHO,
    );
    let patio = p.espacio_entre(
        "patio",
        Zona::nueva(xa, pc0 - 1, xb + 1, pc1 + 1),
        NIVEL,
        TECHO,
    );
    let honor = p.espacio_entre(
        "sala de honor",
        Zona::nueva(xb + 2, y0 + 1, x1, y1 - 1),
        NIVEL,
        TECHO,
    );
    let ala = |p: &mut Plano, lado: Lado| {
        let (f0, f1) = m.interior_ala(lado);
        let tope = if lado == lado_alto { DINTEL } else { TECHO };
        let nombre = |n: &str| match lado {
            Lado::Norte => format!("{n} del ala norte"),
            Lado::Sur => format!("{n} del ala sur"),
        };
        let guardia = lado != lado_cuarto;
        let primera = p.espacio_entre(
            &if guardia {
                "cuerpo de guardia".to_owned()
            } else {
                nombre("primera sala")
            },
            Zona::nueva(x0 + 1, f0, division, f1),
            NIVEL,
            tope,
        );
        let zona = Zona::nueva(division + 1, f0, xb + 1, f1);
        let segunda = if camara == Some(lado) {
            p.espacio_entre("cámara del tesoro", zona, NIVEL, tope)
        } else if lado == lado_cuarto {
            p.espacio_entre("cuarto del servicio", zona, NIVEL, tope)
        } else {
            p.espacio_entre(&nombre("segunda sala"), zona, NIVEL, tope)
        };
        p.uso(primera, if guardia { Uso::Barracas } else { Uso::Salon });
        if camara != Some(lado) {
            p.uso(
                segunda,
                if lado == lado_cuarto {
                    Uso::Servicio
                } else {
                    Uso::Salon
                },
            );
        }
        Ala { primera, segunda }
    };
    let norte = ala(&mut p, Lado::Norte);
    let sur = ala(&mut p, Lado::Sur);
    // Encima del techo, aparte del palacio: quien sube ahí no está adentro.
    let techo = p.espacio_entre(
        "techo del palacio",
        Zona::nueva(x0 + 1, y0 + 1, x1, y1 - 1),
        TECHO + 1,
        todo,
    );
    let de = |lado: Lado| if lado == Lado::Norte { &norte } else { &sur };
    let (fa0, fa1) = m.interior_ala(lado_alto);
    let alto_ala = p.espacio_entre(
        "aposentos del señor",
        Zona::nueva(x0 + 1, fa0, xb + 1, fa1),
        ALTO,
        TECHO,
    );

    // Las calles se tocan en la avenida.
    for (lado, filas) in [
        (calle_norte, (y0 - CALLE, y0 - 1)),
        (calle_sur, (y1 + 1, y1 + CALLE)),
    ] {
        let recorrido = (filas.0..=filas.1).map(|y| en(x0 + 1, y, BAJA)).collect();
        p.conexion(calle, lado, recorrido);
    }

    // Muros exteriores, de dos pisos. La puerta principal mira a la avenida;
    // el servicio da a una calle lateral.
    p.levantar(Zona::nueva(x0, y0, x1, y0), TECHO);
    p.levantar(Zona::nueva(x0, y1, x1, y1), TECHO);
    p.levantar(Zona::nueva(x0, y0, x0, y1), TECHO);
    p.levantar(Zona::nueva(x1, y0, x1, y1), TECHO);
    let principal = Zona::casilla(x0, m.medio);
    let [puerta] = p.muro_con_aberturas(principal, TECHO, &[principal], (calle, vestibulo))[..]
    else {
        unreachable!("un hueco, una conexión");
    };
    p.puerta_de(puerta, TipoPuerta::Calle)?;
    let servicio_sala = if camara == Some(lado_servicio) || sortear(azar, 2)? == 0 {
        (de(lado_servicio).primera, division - 1)
    } else {
        (de(lado_servicio).segunda, (division + xb) / 2)
    };
    let servicio = Zona::casilla(servicio_sala.1, m.muro_exterior(lado_servicio));
    let calle_servicio = match lado_servicio {
        Lado::Norte => calle_norte,
        Lado::Sur => calle_sur,
    };
    let [puerta] = p.muro_con_aberturas(
        servicio,
        TECHO,
        &[servicio],
        (calle_servicio, servicio_sala.0),
    )[..] else {
        unreachable!("un hueco, una conexión");
    };
    p.puerta_de(puerta, TipoPuerta::Calle)?;

    // Alas: el muro de la galería con una puerta por sala, salvo la cámara;
    // la división entre salas, con paso salvo a la cámara; y la puerta del
    // vestíbulo a la primera sala.
    for lado in [Lado::Norte, Lado::Sur] {
        let sala = de(lado);
        let galeria = m.muro_galeria(lado);
        let linea = Zona::nueva(x0, galeria, xb, galeria);
        p.levantar(linea, TECHO);
        let al_vestibulo = Zona::casilla(x0 + 2, galeria);
        p.muro_con_aberturas(
            al_vestibulo,
            TECHO,
            &[al_vestibulo],
            (sala.primera, vestibulo),
        );
        let al_patio = Zona::casilla((xa + division) / 2, galeria);
        p.muro_con_aberturas(al_patio, TECHO, &[al_patio], (sala.primera, patio));
        let (i0, i1) = m.interior_ala(lado);
        let division_linea = Zona::nueva(division, i0, division, i1);
        p.levantar(division_linea, DINTEL);
        if camara != Some(lado) {
            let segunda = Zona::casilla((division + xb).div_ceil(2), galeria);
            p.muro_con_aberturas(segunda, TECHO, &[segunda], (sala.segunda, patio));
            let paso = Zona::casilla(division, m.fila(lado, 3));
            p.muro_con_aberturas(paso, DINTEL, &[paso], (sala.primera, sala.segunda));
        }
    }

    // Vestíbulo y patio: el muro entre los dos tiene un paso ancho en el
    // medio y uno en cada galería. Las columnas de las galerías tapan a
    // medias la vista del patio.
    let linea = Zona::nueva(xa - 1, pc0, xa - 1, pc1);
    p.muro_con_aberturas(
        linea,
        DINTEL,
        &[
            Zona::casilla(xa - 1, pc0),
            Zona::nueva(xa - 1, m.medio, xa - 1, m.medio + 1),
            Zona::casilla(xa - 1, pc1),
        ],
        (vestibulo, patio),
    );
    for x in (xa + 1..xb).step_by(2) {
        for y in [pc0 + 1, pc1 - 1] {
            p.levantar(Zona::casilla(x, y), DINTEL);
        }
    }

    // Sala de honor: de frente desde el patio, y desde la segunda sala de
    // cada ala. La puerta de la cámara se cierra.
    let linea = Zona::nueva(xb + 1, y0, xb + 1, y1);
    p.levantar(linea, TECHO);
    let frente = Zona::nueva(xb + 1, m.medio, xb + 1, m.medio + 1);
    p.muro_con_aberturas(frente, TECHO, &[frente], (patio, honor));
    for lado in [Lado::Norte, Lado::Sur] {
        let puerta = Zona::casilla(xb + 1, m.fila(lado, 3));
        let [c] = p.muro_con_aberturas(puerta, TECHO, &[puerta], (de(lado).segunda, honor))[..]
        else {
            unreachable!("un hueco, una conexión");
        };
        if camara == Some(lado) {
            p.puerta(c)?;
        }
    }

    // Subsuelo: el calabozo bajo la primera sala del ala norte, la
    // alcantarilla bajo la calle norte y una reja bajo el muro entre los dos.
    let (i0, i1) = m.interior_ala(Lado::Norte);
    p.excavar(Zona::nueva(x0 + 1, i0, division - 1, i1), 0);
    p.excavar(Zona::nueva(x0 + 1, y0 - 2, x0 + 7, y0 - 1), 0);
    p.excavar(Zona::casilla(x0 + 2, y0), 0);
    let reja = p.conexion(alcantarilla, subsuelo, vec![en(x0 + 2, y0, 1)]);
    let reja = p.puerta(reja)?;
    p.cerradura(reja, TipoCerradura::DeGuardas)?;

    // Primer piso sobre un ala.
    let (i0, i1) = m.interior_ala(lado_alto);
    p.plataforma(Zona::nueva(x0 + 1, i0, xb, i1), ALTO, &[]);

    // El techo: una losa sobre los muros, como la terraza de las casas, que
    // tapa todo salvo el patio, abierto entre las columnas de las galerías.
    // Quien trepa hasta arriba de un muro queda parado encima.
    let abierto = Zona::nueva(xa, pc0 + 2, xb, pc1 - 2);
    for y in y0..=y1 {
        for x in x0..=x1 {
            if !abierto.contiene(x, y) {
                p.poner(en(x, y, TECHO + 1), Celda::Suelo);
            }
        }
    }

    // Escaleras: de la calle a la alcantarilla, del calabozo a la planta
    // baja, y dos al primer piso (desde la primera sala y hasta la sala de
    // honor), para que subir no sea quedar encerrado.
    let fila = y0 - 2;
    p.escalera(
        (0..4).map(|k| en(x0 + 4 + k, fila, BAJA - k)).collect(),
        (calle_norte, alcantarilla),
    );
    let fila = m.fila(Lado::Norte, 2);
    p.escalera(
        (0..4).map(|k| en(x0 + 3 + k, fila, 1 + k)).collect(),
        (subsuelo, norte.primera),
    );
    let fila = m.fila(lado_alto, 1);
    p.escalera(
        (0..4).map(|k| en(x0 + 1 + k, fila, BAJA + k)).collect(),
        (de(lado_alto).primera, alto_ala),
    );
    p.escalera(
        (0..4).map(|k| en(xb + k, fila, ALTO + 1 - k)).collect(),
        (alto_ala, honor),
    );

    // Caminos de infiltración (contrato 20, §11.12). La alcantarilla, de
    // ladrón: la escalera desde la calle norte, el canal, la reja y el
    // calabozo.
    let mut cadena: Vec<_> = (0..4).map(|k| en(x0 + 4 + k, y0 - 2, BAJA - k)).collect();
    // Debajo de la escalera no se pasa: el canal va por la otra fila.
    cadena.extend((2..=7).rev().map(|k| en(x0 + k, y0 - 1, 1)));
    cadena.extend([en(x0 + 2, y0, 1), en(x0 + 2, y0 + 1, 1)]);
    p.contexto.caminos.push(CaminoDeInfiltracion {
        id: IdCamino(0),
        nombre: "alcantarilla".into(),
        casillas: cadena,
        desde: calle_norte,
        hacia: subsuelo,
        para: ParaQue::Entrar,
        ojos: Ojos::Especial,
        vigilancia: Vigilancia::CasiNunca,
    });
    // De una a tres ventanas en la fachada del primer piso, lejos de las dos
    // escaleras. Cada una es un camino de aventurero: se trepa desde la calle
    // y se pasa a los aposentos.
    let (fachada, afuera, calle_alta) = match lado_alto {
        Lado::Norte => (y0, y0 - 1, calle_norte),
        Lado::Sur => (y1, y1 + 1, calle_sur),
    };
    let adentro = m.fila(lado_alto, 1);
    let mut libres: Vec<u16> = (x0 + 6..=xb - 2).collect();
    let cuantas = entre(azar, (1, 3))?;
    for _ in 0..cuantas {
        if libres.is_empty() {
            break;
        }
        let x = libres[sortear(azar, libres.len())?];
        libres.retain(|&o| o.abs_diff(x) > 1);
        p.ventana(en(x, fachada, ALTO + 1));
        let cerca_del_servicio = lado_servicio == lado_alto && x.abs_diff(servicio_sala.1) <= 3;
        let mut cadena: Vec<_> = (BAJA..=ALTO + 1).map(|z| en(x, afuera, z)).collect();
        cadena.push(en(x, adentro, ALTO + 1));
        p.contexto.caminos.push(CaminoDeInfiltracion {
            id: IdCamino(p.contexto.caminos.len() as u16),
            nombre: "ventana de los aposentos".into(),
            casillas: cadena,
            desde: calle_alta,
            hacia: alto_ala,
            para: ParaQue::Entrar,
            ojos: Ojos::Aventurero,
            vigilancia: if cerca_del_servicio {
                Vigilancia::AVeces
            } else {
                Vigilancia::Poco
            },
        });
    }

    // Lugares con significado.
    let lugar_honor = en(x1 - 2, m.medio, BAJA);
    p.punto(Punto::Honor, lugar_honor);
    p.punto(
        Punto::Cautiverio,
        en(division - 1, m.fila(Lado::Norte, fondo_ala), 1),
    );
    let tesoro = match camara {
        Some(lado) => en(division + 1, m.fila(lado, 1), BAJA),
        None => en((division + xb) / 2, m.fila(lado_alto, fondo_ala), ALTO + 1),
    };
    p.punto(Punto::Tesoro, tesoro);

    // La entrada, en el borde oeste, a la altura de la puerta principal.
    let entrada = en(0, m.medio, BAJA);
    match barrio_ {
        Levantado::Viejo(b) => viejo::conectar(&mut p, b, azar)?,
        Levantado::Nuevo(b) => nuevo::conectar(&mut p, b, azar)?,
    }
    calles::salida(&mut p, calle, entrada);
    p.entrada = entrada;
    p.referencias = vec![
        ("entrada".into(), entrada),
        ("objetivo".into(), lugar_honor),
    ];
    p.espacio_entrada = calle;
    p.espacio_blanco = honor;
    // El palacio es todo lo que no es calle, alcantarilla ni casa del barrio.
    p.asentamiento = (0..p.contexto.espacios.len() as u16)
        .map(IdEspacio)
        .filter(|e| ![calle, calle_norte, calle_sur, alcantarilla, techo].contains(e))
        .filter(|e| !del_barrio.contains(&usize::from(e.0)))
        .collect();
    for calle in [calle, calle_norte, calle_sur] {
        p.uso(calle, Uso::Calle);
        p.contexto.calles_principales.insert(calle);
    }
    for sala in [vestibulo, honor] {
        p.uso(sala, Uso::Salon);
    }
    p.uso(alto_ala, Uso::Aposentos);
    p.uso(patio, Uso::Patio);
    p.orientar(azar)?;
    Ok(p)
}
