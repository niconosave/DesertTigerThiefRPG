//! Fuerte (diseño, 4.2, «Fuerte»): en el centro del terreno del lugar, con un
//! glacis despejado alrededor, una muralla gruesa con camino de ronda y
//! torres, una puerta entre dos torres con su pasillo, una poterna atrás y,
//! adentro, el patio, las barracas, la cocina, la armería, el establo y la
//! ciudadela: un reducto de tres pisos con un solo acceso, armado para que
//! el invasor pase de a uno por donde lo esperan.
//!
//! Se dibuja con la entrada al oeste y la puerta mirándola:
//!
//! ```text
//!            ▣═══════▣════════▣═════▣
//!            ║ barracas cocina ┌─────┐║
//!       ▣▣   ║                /│ G   │║
//!   E   ══ puerta  patio       │     │ poterna
//!       ▣▣   ║                 │     │║
//!            ║ armería establo └─────┘║
//!            ▣═══════▣════════▣═════▣
//! ```
//!
//! (`▣` torres, `═ ║` muralla, `/` la escalera de la ciudadela, `G` los
//! aposentos del general, en el último piso.) Al final se orienta al azar.
use super::super::super::*;
use super::super::Uso;
use super::super::plano::{Plano, Punto, Zona};
use super::super::tipo::{Ambiente, Terreno};
use super::calles::{entre, salida};
use super::campamento::nombre;
use super::fondo::Casilla;
use super::{bosque, costa, descampado, ladera, pantano, ribera};

const ANCHO: (u16, u16) = (56, 58);
const ALTO: (u16, u16) = (42, 46);
const ANCHO_RECINTO: (u16, u16) = (40, 42);
const ALTO_RECINTO: (u16, u16) = (28, 30);
/// Lo que suma al recinto un lugar `fortificado`.
const MAS_GRANDE: (u16, u16) = (6, 4);
/// Glacis: casillas despejadas y niveladas alrededor de la muralla.
const GLACIS: u16 = 4;
/// Lo que sobresalen las torres de la muralla.
const SALIENTE: u16 = 2;
/// Base de la ciudadela.
const ANCHO_CIUDADELA: (u16, u16) = (14, 16);
const ALTO_CIUDADELA: (u16, u16) = (12, 14);
/// Pisos de la ciudadela; encima, la azotea.
const PISOS: u16 = 3;
/// Altura del plano.
const ALTURA: u16 = MAX_ALTURA;

/// Muro en las alturas `z0..=z1` de cada casilla de la zona.
fn macizo(p: &mut Plano, zona: Zona, z0: u16, z1: u16) {
    for y in zona.y0..=zona.y1 {
        for x in zona.x0..=zona.x1 {
            for z in z0..=z1 {
                p.poner(Posicion { x, y, z }, Celda::Muro);
            }
        }
    }
}

/// Vacía una casilla de muro a la altura de la planta baja: losa abajo y
/// dos de aire para pasar.
fn hueco(p: &mut Plano, x: u16, y: u16) {
    let losa = p.nivel;
    p.poner(Posicion { x, y, z: losa }, Celda::Suelo);
    for z in losa + 1..=losa + 2 {
        p.poner(Posicion { x, y, z }, Celda::Aire);
    }
}

pub(crate) fn construir(
    terreno: Terreno,
    ambiente: &BTreeSet<Ambiente>,
    azar: &mut dyn FuenteAzar,
) -> Result<Plano, ErrorEncuentro> {
    let grande = ambiente.contains(&Ambiente::Fortificado);
    let (mas_x, mas_y) = if grande { MAS_GRANDE } else { (0, 0) };
    let ancho = entre(azar, ANCHO)? + mas_x;
    let alto = entre(azar, ALTO)? + mas_y;
    let rw = entre(azar, ANCHO_RECINTO)? + mas_x;
    let rh = entre(azar, ALTO_RECINTO)? + mas_y;
    let (x0, y0) = ((ancho - rw) / 2, (alto - rh) / 2);
    let (x1, y1) = (x0 + rw - 1, y0 + rh - 1);
    let cy = (y0 + y1) / 2;
    let recinto = Zona::nueva(x0, y0, x1, y1);
    let ocupado = Zona::nueva(x0 - GLACIS, y0 - GLACIS, x1 + GLACIS, y1 + GLACIS);

    // Torres en el medio de cada lado: dos al norte y al sur, una al este;
    // la poterna, en el este, lejos de esa torre.
    let torre_norte = entre(azar, (x0 + 8, x0 + 12))?;
    let (zw, zh) = (entre(azar, ANCHO_CIUDADELA)?, entre(azar, ALTO_CIUDADELA)?);
    let base = Zona::nueva(x1 - 4 - zw, cy - zh / 2, x1 - 5, cy - zh / 2 + zh - 1);
    let calabozo_x = entre(azar, (base.x0 + 2, base.x1 - 4))?;
    let torre_sur = (
        entre(azar, (x0 + 8, x0 + 12))?,
        entre(azar, (base.x0 + 2, base.x1 - 4))?,
    );
    let torre_este = entre(azar, (y0 + 5, y1 - 8))?;
    let poternas: Vec<u16> = (y0 + 4..=y1 - 4)
        .filter(|y| y.abs_diff(torre_este + 1) > 3)
        .collect();
    let poterna = poternas[sortear(azar, poternas.len())?];
    let cuarteles_arriba = sortear(azar, 2)? == 0;

    // El terreno, con el glacis nivelado y sin obstáculos.
    let trazar = match terreno {
        Terreno::Ladera => ladera::trazar,
        Terreno::Bosque => bosque::trazar,
        Terreno::Costa => costa::trazar,
        Terreno::Ribera => ribera::trazar,
        Terreno::Pantano => pantano::trazar,
        Terreno::Descampado | Terreno::Calles => descampado::trazar,
    };
    let mut trazado = trazar(ancho, alto, ambiente, Some(ocupado), azar)?;
    let piso = trazado
        .piso((x0 + x1) / 2, cy)
        .ok_or("fuerte sobre un hueco")?;
    trazado.despejar(ocupado);
    trazado.poner(ocupado, Casilla::Tierra(piso));
    trazado.despejar(super::fondo::alrededor(0, alto / 2, 2));

    let mut p = Plano::nuevo(ancho, alto, ALTURA)?;
    let losa = trazado.losa(piso);
    // Alturas: la planta baja se camina en `b`; el camino de ronda, sobre la
    // losa `ronda`; cada piso de la ciudadela, tres más arriba.
    let b = losa + 1;
    let ronda = losa + 3;
    let piso_losa = |k: u16| losa + 3 * k;
    let todo = ALTURA - 1;
    if piso_losa(PISOS) >= ALTURA {
        return Err("fuerte más alto que el plano".into());
    }
    let (kx0, ky0, kx1, ky1) = (base.x0, base.y0, base.x1, base.y1);
    let k = Zona::nueva;

    // Espacios, de los más cerrados a los más abiertos: el primero que se
    // registra gana donde se pisan.
    let piso = |p: &mut Plano, nombre: &str, zona: Zona, n: u16| {
        p.espacio_entre(nombre, zona, piso_losa(n), piso_losa(n) + 2)
    };
    let l2 = |p: &mut Plano, nombre: &str, zona: Zona| piso(p, nombre, zona, 2);
    let aposentos = l2(
        &mut p,
        "aposentos del general",
        k(kx0 + 9, ky0 + 1, kx1 - 1, ky0 + 5),
    );
    let camara = l2(
        &mut p,
        "cámara del tesoro",
        k(kx0 + 5, ky0 + 1, kx0 + 8, ky0 + 4),
    );
    let sala_alta = l2(&mut p, "sala alta", k(kx0 + 4, ky0 + 6, kx1 - 1, ky1 - 1));
    let escondida = piso(
        &mut p,
        "escalera escondida",
        k(kx0 + 5, ky0 + 1, kx0 + 12, ky0 + 1),
        1,
    );
    let galeria = piso(
        &mut p,
        "galería de tiro",
        k(kx0 + 2, ky0 + 3, kx0 + 3, ky1 - 3),
        1,
    );
    let zaguan = piso(
        &mut p,
        "zaguán de la ciudadela",
        k(kx0, ky0 + 2, kx0 + 3, ky1 - 2),
        1,
    );
    let armas = piso(
        &mut p,
        "sala de armas",
        k(kx0 + 4, ky0 + 3, kx1 - 1, ky1 - 1),
        1,
    );
    let almacen = piso(
        &mut p,
        "almacén y cisterna",
        k(kx0 + 5, ky0 + 1, kx1, ky1 - 1),
        0,
    );
    let acceso = p.espacio_entre(
        "escalera de la ciudadela",
        k(kx0 - 1, ky0 + 2, kx0 - 1, ky0 + 5),
        losa,
        todo,
    );
    let azotea_id = p.espacio_entre(
        "azotea de tiro",
        k(kx0 - 2, ky0 - 2, kx0 + 3, ky1 + 2),
        piso_losa(2),
        todo,
    );
    let calabozo = p.espacio_entre(
        "calabozo",
        Zona::nueva(calabozo_x + 1, y0 - 1, calabozo_x + 2, y0 + 1),
        losa,
        losa + 2,
    );
    let pasillo = p.espacio_entre(
        "pasillo de la puerta",
        Zona::nueva(x0 - SALIENTE, cy, x0 + 1, cy),
        losa,
        losa + 2,
    );
    let poterna_id = p.espacio_entre(
        "poterna",
        Zona::nueva(x1 - 1, poterna, x1, poterna),
        losa,
        losa + 2,
    );
    // Los edificios del patio, de a dos contra la muralla norte y la sur,
    // con un paso libre hasta las torres de la ciudadela.
    let (fila_norte, fila_sur) = (y0 + 2, y1 - 6);
    let (fila_barracas, fila_armeria) = if cuarteles_arriba {
        (fila_norte, fila_sur)
    } else {
        (fila_sur, fila_norte)
    };
    let medio = (x0 + 8 + kx0 - 4) / 2;
    let edificios_zonas = [
        (
            "barracas",
            Zona::nueva(x0 + 8, fila_barracas, medio - 1, fila_barracas + 4),
        ),
        (
            "cocina",
            Zona::nueva(medio + 1, fila_barracas, kx0 - 4, fila_barracas + 4),
        ),
        (
            "armería",
            Zona::nueva(x0 + 8, fila_armeria, medio - 1, fila_armeria + 4),
        ),
        (
            "establo",
            Zona::nueva(medio + 1, fila_armeria, kx0 - 4, fila_armeria + 4),
        ),
    ];
    let edificios: Vec<(Zona, IdEspacio)> = edificios_zonas
        .iter()
        .map(|&(nombre, zona)| (zona, p.espacio_entre(nombre, zona, losa, losa + 2)))
        .collect();
    let camino = p.espacio_entre(
        "camino de ronda",
        Zona::nueva(x0 - SALIENTE, y0 - SALIENTE, x1 + SALIENTE, y1 + SALIENTE),
        ronda,
        todo,
    );
    let patio = p.espacio_entre(
        "patio",
        Zona::nueva(x0 + 2, y0 + 2, x1 - 2, y1 - 2),
        losa,
        losa + 2,
    );
    let afuera = p.espacio(nombre(terreno), Zona::nueva(0, 0, ancho - 1, alto - 1));
    trazado.dibujar(&mut p, |_, _| afuera);
    let entrada = trazado.pie(0, alto / 2).ok_or("entrada sobre un hueco")?;
    p.nivelar(losa)?;
    let en = |x: u16, y: u16, z: u16| Posicion { x, y, z };

    // La muralla: dos casillas de grueso, con el camino de ronda encima y
    // almenas en el borde de afuera.
    let lados = [
        Zona::nueva(x0, y0, x1, y0 + 1),
        Zona::nueva(x0, y1 - 1, x1, y1),
        Zona::nueva(x0, y0, x0 + 1, y1),
        Zona::nueva(x1 - 1, y0, x1, y1),
    ];
    for lado in lados {
        p.levantar(lado, losa + 2);
        p.plataforma(lado, ronda, &[]);
    }
    for x in (x0..=x1).step_by(2) {
        for y in [y0, y1] {
            p.poner(en(x, y, ronda + 1), Celda::Muro);
        }
    }
    for y in (y0..=y1).step_by(2) {
        for x in [x0, x1] {
            p.poner(en(x, y, ronda + 1), Celda::Muro);
        }
    }

    // Las torres: macizas hasta el camino de ronda, con parapeto alto donde
    // sobresalen.
    let mut torres = vec![
        Zona::nueva(x0 - SALIENTE, y0 - SALIENTE, x0 + 1, y0 + 1),
        Zona::nueva(x1 - 1, y0 - SALIENTE, x1 + SALIENTE, y0 + 1),
        Zona::nueva(x0 - SALIENTE, y1 - 1, x0 + 1, y1 + SALIENTE),
        Zona::nueva(x1 - 1, y1 - 1, x1 + SALIENTE, y1 + SALIENTE),
        // Las dos de la puerta.
        Zona::nueva(x0 - SALIENTE, cy - 4, x0 + 1, cy - 1),
        Zona::nueva(x0 - SALIENTE, cy + 1, x0 + 1, cy + 4),
        Zona::nueva(torre_norte, y0 - SALIENTE, torre_norte + 3, y0 + 1),
        Zona::nueva(calabozo_x, y0 - SALIENTE, calabozo_x + 3, y0 + 1),
        Zona::nueva(torre_sur.0, y1 - 1, torre_sur.0 + 3, y1 + SALIENTE),
        Zona::nueva(torre_sur.1, y1 - 1, torre_sur.1 + 3, y1 + SALIENTE),
        Zona::nueva(x1 - 1, torre_este, x1 + SALIENTE, torre_este + 3),
    ];
    // Sobre el pasillo de la puerta, el techo une las dos torres.
    torres.push(Zona::nueva(x0 - SALIENTE, cy, x0 - 1, cy));
    for (i, &t) in torres.iter().enumerate() {
        let techo = i == torres.len() - 1;
        if !techo {
            p.levantar(t, losa + 2);
        }
        p.plataforma(t, ronda, &[]);
        if techo {
            continue;
        }
        for y in t.y0..=t.y1 {
            for x in t.x0..=t.x1 {
                let afuera_del_muro = !recinto.contiene(x, y);
                let borde = x == t.x0 || x == t.x1 || y == t.y0 || y == t.y1;
                if afuera_del_muro && borde {
                    macizo(&mut p, Zona::casilla(x, y), ronda + 1, ronda + 2);
                }
            }
        }
    }

    // La puerta: un pasillo entre las dos torres que atraviesa la muralla,
    // con una puerta afuera y otra adentro.
    for x in x0 - SALIENTE..=x0 + 1 {
        hueco(&mut p, x, cy);
    }
    let afuera_puerta = p.conexion(afuera, pasillo, vec![en(x0 - SALIENTE, cy, b)]);
    p.puerta_de(afuera_puerta, TipoPuerta::Reforzada)?;
    let adentro_puerta = p.conexion(pasillo, patio, vec![en(x0 + 1, cy, b)]);
    p.puerta(adentro_puerta)?;

    // La poterna: una puerta chica atrás, cerrada.
    hueco(&mut p, x1, poterna);
    hueco(&mut p, x1 - 1, poterna);
    let fuera = p.conexion(afuera, poterna_id, vec![en(x1, poterna, b)]);
    p.puerta_de(fuera, TipoPuerta::Reforzada)?;
    p.conexion(poterna_id, patio, vec![en(x1 - 1, poterna, b)]);

    // El calabozo, en la base de una torre del norte: se entra por la
    // muralla, con una puerta cerrada. La torre lo cierra por los otros
    // tres lados.
    for y in y0 - 1..=y0 {
        for x in calabozo_x + 1..=calabozo_x + 2 {
            hueco(&mut p, x, y);
        }
    }
    hueco(&mut p, calabozo_x + 1, y0 + 1);
    let reja = p.conexion(patio, calabozo, vec![en(calabozo_x + 1, y0 + 1, b)]);
    p.puerta(reja)?;

    // Escaleras al camino de ronda, junto a la muralla norte y sur.
    for fila in [y0 + 2, y1 - 2] {
        p.escalera(
            (0..4).map(|k| en(x0 + 3 + k, fila, b + k)).collect(),
            (patio, camino),
        );
    }

    // Los edificios del patio: muros de un piso, una puerta al patio.
    for &(zona, espacio) in &edificios {
        let hacia_patio = if zona.y0 == fila_norte {
            zona.y1
        } else {
            zona.y0
        };
        let puerta = Zona::casilla((zona.x0 + zona.x1) / 2, hacia_patio);
        for linea in [
            Zona::nueva(zona.x0, zona.y0, zona.x1, zona.y0),
            Zona::nueva(zona.x0, zona.y1, zona.x1, zona.y1),
            Zona::nueva(zona.x0, zona.y0, zona.x0, zona.y1),
            Zona::nueva(zona.x1, zona.y0, zona.x1, zona.y1),
        ] {
            let huecos: &[Zona] = if linea.contiene(puerta.x0, puerta.y0) {
                &[puerta]
            } else {
                &[]
            };
            p.muro_con_aberturas(linea, losa + 2, huecos, (patio, espacio));
        }
    }

    // La ciudadela: un bloque macizo hasta el techo de la torre del
    // homenaje, con los cuartos cavados piso por piso.
    p.levantar(base, piso_losa(PISOS));
    let cavar = |p: &mut Plano, zona: Zona, n: u16| {
        let z = piso_losa(n);
        for y in zona.y0..=zona.y1 {
            for x in zona.x0..=zona.x1 {
                p.poner(en(x, y, z), Celda::Suelo);
                p.poner(en(x, y, z + 1), Celda::Aire);
                p.poner(en(x, y, z + 2), Celda::Aire);
            }
        }
    };
    let (p1, p2, azotea) = (piso_losa(1) + 1, piso_losa(2) + 1, piso_losa(2));
    // La antetorre llega hasta su azotea; las torres de flanqueo, también.
    let antetorre = k(kx0, ky0, kx0 + 3, ky1);
    for z in azotea + 1..=piso_losa(PISOS) {
        for y in antetorre.y0..=antetorre.y1 {
            for x in antetorre.x0..=antetorre.x1 {
                p.poner(en(x, y, z), Celda::Aire);
            }
        }
    }
    p.levantar(k(kx0 - 2, ky0 - 2, kx0 + 1, ky0 + 1), azotea);
    p.levantar(k(kx0 - 2, ky1 - 1, kx0 + 1, ky1 + 2), azotea);

    // Primer piso de la antetorre: el zaguán, que dobla dos veces, junto a
    // la galería de tiro, separada por un antepecho.
    cavar(&mut p, k(kx0, ky0 + 2, kx0 + 1, ky0 + 2), 1);
    cavar(&mut p, k(kx0 + 1, ky0 + 3, kx0 + 1, ky1 - 2), 1);
    cavar(&mut p, k(kx0 + 2, ky1 - 2, kx0 + 4, ky1 - 2), 1);
    cavar(&mut p, k(kx0 + 2, ky0 + 3, kx0 + 3, ky1 - 4), 1);
    cavar(&mut p, Zona::casilla(kx0 + 4, ky0 + 3), 1);
    for y in ky0 + 3..=ky1 - 4 {
        p.aspillera(en(kx0 + 2, y, p1));
    }
    let portal = p.conexion(acceso, zaguan, vec![en(kx0, ky0 + 2, p1)]);
    p.puerta(portal)?;
    let reja = p.conexion(zaguan, armas, vec![en(kx0 + 4, ky1 - 2, p1)]);
    p.puerta(reja)?;
    p.conexion(galeria, armas, vec![en(kx0 + 4, ky0 + 3, p1)]);

    // La torre del homenaje. Planta baja: el almacén y la cisterna, con la
    // poterna trasera frente a la de la muralla.
    cavar(&mut p, k(kx0 + 5, ky0 + 1, kx1 - 1, ky1 - 1), 0);
    let trasera = poterna.clamp(ky0 + 1, ky1 - 1);
    cavar(&mut p, Zona::casilla(kx1, trasera), 0);
    let salida_trasera = p.conexion(patio, almacen, vec![en(kx1, trasera, b)]);
    p.puerta(salida_trasera)?;
    // Primer piso: la sala de armas.
    cavar(&mut p, k(kx0 + 5, ky0 + 3, kx1 - 1, ky1 - 1), 1);
    // Último piso: la sala alta, con paso a la azotea; los aposentos y la
    // cámara del tesoro detrás.
    cavar(&mut p, k(kx0 + 5, ky0 + 6, kx1 - 1, ky1 - 1), 2);
    cavar(&mut p, Zona::casilla(kx0 + 4, ky0 + 7), 2);
    p.conexion(sala_alta, azotea_id, vec![en(kx0 + 4, ky0 + 7, p2)]);
    cavar(&mut p, k(kx0 + 9, ky0 + 1, kx1 - 1, ky0 + 4), 2);
    cavar(&mut p, Zona::casilla(kx0 + 10, ky0 + 5), 2);
    let alcoba = p.conexion(sala_alta, aposentos, vec![en(kx0 + 10, ky0 + 5, p2)]);
    p.puerta(alcoba)?;
    cavar(&mut p, k(kx0 + 5, ky0 + 1, kx0 + 7, ky0 + 4), 2);
    cavar(&mut p, Zona::casilla(kx0 + 8, ky0 + 3), 2);
    let cofre = p.conexion(aposentos, camara, vec![en(kx0 + 8, ky0 + 3, p2)]);
    p.puerta(cofre)?;

    // Almenas: en el borde de la azotea de tiro y de las torres, y sobre el
    // techo de la torre del homenaje si entran en la altura.
    let mut almenas = vec![];
    for y in ky0 - 2..=ky1 + 2 {
        for x in kx0 - 2..=kx0 + 3 {
            let pisable = |x: u16, y: u16| {
                p.celda(en(x, y, azotea)) == Some(Celda::Muro)
                    && p.celda(en(x, y, azotea + 1)) == Some(Celda::Aire)
            };
            let borde = [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]
                .iter()
                .any(|&(a, c)| p.celda(en(a, c, azotea)) == Some(Celda::Aire));
            if pisable(x, y) && borde && (x + y) % 2 == 0 {
                almenas.push(en(x, y, azotea + 1));
            }
        }
    }
    let techo = piso_losa(PISOS) + 1;
    if techo < ALTURA {
        for y in ky0..=ky1 {
            for x in kx0 + 4..=kx1 {
                let borde = x == kx0 + 4 || x == kx1 || y == ky0 || y == ky1;
                if borde && (x + y) % 2 == 0 {
                    almenas.push(en(x, y, techo));
                }
            }
        }
    }
    for q in almenas {
        p.poner(q, Celda::Muro);
    }

    // Las escaleras. La de entrada sube pegada al frente, sobre un macizo;
    // la principal, angosta, de la sala de armas a la sala alta; la
    // escondida va por el muro, de los aposentos al almacén, sin pasar por
    // la sala de armas.
    for i in 0..3u16 {
        macizo(&mut p, Zona::casilla(kx0 - 1, ky0 + 4 - i), b, b + i);
    }
    p.escalera(
        (0..4).map(|i| en(kx0 - 1, ky0 + 5 - i, b + i)).collect(),
        (patio, acceso),
    );
    p.escalera(
        (0..4).map(|i| en(kx1 - 1, ky1 - 2 - i, p1 + i)).collect(),
        (armas, sala_alta),
    );
    p.escalera(
        (0..4).map(|i| en(kx0 + 5 + i, ky0 + 1, b + i)).collect(),
        (almacen, escondida),
    );
    p.escalera(
        (0..4).map(|i| en(kx0 + 9 + i, ky0 + 1, p1 + i)).collect(),
        (escondida, aposentos),
    );

    // Caminos de infiltración (contrato 20, §11.12). La poterna, de ladrón:
    // del glacis al patio, por su pasillo.
    p.contexto.caminos.push(CaminoDeInfiltracion {
        id: IdCamino(0),
        nombre: "poterna".into(),
        casillas: (x1 - 2..=x1 + 1).rev().map(|x| en(x, poterna, b)).collect(),
        desde: afuera,
        hacia: patio,
        para: ParaQue::Entrar,
        ojos: Ojos::Especial,
        vigilancia: Vigilancia::CasiNunca,
    });
    // El tramo de muralla, de aventurero: se trepa la cara de afuera, lejos
    // de las torres y de la puerta, y se entra al camino de ronda por el
    // hueco entre dos almenas.
    let al_norte = sortear(azar, 2)? == 0;
    let (cara, afuera_fila, adentro_fila) = if al_norte {
        (y0, y0 - 1, y0 + 1)
    } else {
        (y1, y1 + 1, y1 - 1)
    };
    let lejos = |x: u16| {
        torres
            .iter()
            .filter(|t| (t.y0..=t.y1).contains(&cara))
            .all(|t| x + 3 <= t.x0 || x >= t.x1 + 3)
    };
    let tramos: Vec<u16> = (x0 + 4..=x1 - 4)
        .filter(|x| (x - x0) % 2 == 1 && lejos(*x))
        .collect();
    if !tramos.is_empty() {
        let x = tramos[sortear(azar, tramos.len())?];
        let mut cadena: Vec<Posicion> = (b..=ronda).map(|z| en(x, afuera_fila, z)).collect();
        cadena.push(en(x, cara, ronda + 1));
        cadena.push(en(x, adentro_fila, ronda + 1));
        p.contexto.caminos.push(CaminoDeInfiltracion {
            id: IdCamino(1),
            nombre: "tramo de muralla".into(),
            casillas: cadena,
            desde: afuera,
            hacia: camino,
            para: ParaQue::Entrar,
            ojos: Ojos::Aventurero,
            vigilancia: Vigilancia::AVeces,
        });
    }

    // Lugares con significado.
    salida(&mut p, afuera, entrada);
    let honor = en((kx0 + 9 + kx1 - 1) / 2, ky0 + 3, p2);
    p.entrada = entrada;
    p.punto(Punto::Honor, honor);
    p.punto(Punto::Tesoro, en(kx0 + 6, ky0 + 2, p2));
    p.punto(Punto::Cautiverio, en(calabozo_x + 1, y0 - 1, b));
    p.referencias = vec![("entrada".into(), entrada), ("objetivo".into(), honor)];
    p.espacio_entrada = afuera;
    p.espacio_blanco = aposentos;
    p.asentamiento = (0..p.contexto.espacios.len() as u16)
        .map(IdEspacio)
        .filter(|e| *e != afuera)
        .collect();
    p.uso(patio, Uso::Patio);
    for (&(_, espacio), uso) in
        edificios
            .iter()
            .zip([Uso::Barracas, Uso::Cocina, Uso::Armeria, Uso::Establo])
    {
        p.uso(espacio, uso);
    }
    p.uso(armas, Uso::SalaDeArmas);
    p.uso(sala_alta, Uso::SalaAlta);
    p.uso(aposentos, Uso::Aposentos);
    p.uso(almacen, Uso::Almacen);
    p.orientar(azar)?;
    Ok(p)
}
