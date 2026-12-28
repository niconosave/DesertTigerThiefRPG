//! Campamento (diseño, 4.2): un recinto nivelado en el centro de un mapa
//! grande de cualquier terreno salvo las calles. Si el jefe es estratega,
//! lo rodea un barranco o un foso que se cruza por puentes; si no, el
//! recinto está sobre una loma un nivel más alta, a la que se sube por
//! barrancas. Hay dos o tres pasos. Adentro, la fogata con el lugar del
//! jefe, la tienda del jefe con el tesoro, el corral de los prisioneros y
//! tiendas que tapan la vista.
//!
//! Se dibuja con la entrada al oeste y el corral hacia el oeste o el este,
//! según la semilla:
//!
//! ```text
//!   ladera ~~~~~~~~~~~~~~~~~~~~~~~~~~ ladera
//!          ~  ##  ##  ##       ##  ~
//!          =  ######               ~
//!   E      ~  #C   .  #   ##.##    =
//!          ~  ######  H   #T #     ~
//!          ~  ##  ##       ##  ##  ~
//!          ~~~~~~~~~~~~==~~~~~~~~~~~
//! ```
//!
//! (`~` barranco, `=` paso, `#` fogata en el centro, tiendas y muros.) Al
//! final se orienta al azar.
use super::super::super::*;
use super::super::Uso;
use super::super::plano::{Plano, Punto, Zona};
use super::super::tipo::{Ambiente, Terreno};
use super::calles::{entre, salida};
use super::fondo::{ALTURA, Casilla, Fondo, alrededor};
use super::ladera::DESNIVEL;
use super::{bosque, costa, descampado, ladera, pantano, ribera};

const ANCHO: (u16, u16) = (46, 52);
const ALTO: (u16, u16) = (30, 32);
const ANCHO_RECINTO: (u16, u16) = (19, 21);
const ALTO_RECINTO: (u16, u16) = (15, 16);
/// Casillas libres junto al barranco, para rodear todo lo de adentro hasta
/// cualquier paso.
const BORDE: u16 = 2;
/// Ancho de la barrera: lo que mide cada puente o abertura.
const BARRANCO: u16 = 2;
/// Cuántos niveles baja el zanjón: se cruza bajando y trepando.
const HONDO: u16 = 2;
/// Pasos hacia afuera del recinto hasta donde sigue el terreno: la barrera
/// y las dos casillas de la rampa que puede seguir al puente.
const ALREDEDOR: u16 = BARRANCO + 2;
/// Casillas libres entre la fogata y la tienda del jefe o el corral.
const CLARO: u16 = 3;

/// Un lado del recinto.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Lado {
    Oeste,
    Este,
    Norte,
    Sur,
}

/// El recinto, sus medidas y el lado del corral.
struct Recinto {
    zona: Zona,
    /// Donde va la fogata, cerca del centro.
    cx: u16,
    cy: u16,
    /// Si el corral va al este: todo lo de adentro se refleja.
    reflejado: bool,
}

impl Recinto {
    /// Casilla del borde del recinto en `lado`, en la posición `u` a lo largo
    /// del borde, corrida `d` casillas hacia afuera.
    fn afuera(&self, lado: Lado, u: u16, d: u16) -> (u16, u16) {
        let z = self.zona;
        match lado {
            Lado::Oeste => (z.x0 - d, u),
            Lado::Este => (z.x1 + d, u),
            Lado::Norte => (u, z.y0 - d),
            Lado::Sur => (u, z.y1 + d),
        }
    }
    /// Las posiciones a lo largo de un lado.
    fn largo(&self, lado: Lado) -> (u16, u16) {
        let z = self.zona;
        match lado {
            Lado::Oeste | Lado::Este => (z.y0, z.y1),
            Lado::Norte | Lado::Sur => (z.x0, z.x1),
        }
    }
    /// `x` con el corral del lado que le tocó.
    fn x(&self, x: u16) -> u16 {
        if self.reflejado {
            self.zona.x0 + self.zona.x1 - x
        } else {
            x
        }
    }
    fn zona(&self, x0: u16, y0: u16, x1: u16, y1: u16) -> Zona {
        let (a, b) = (self.x(x0), self.x(x1));
        Zona::nueva(a.min(b), y0, a.max(b), y1)
    }
}

/// Cómo se defiende el campamento: lo decide su jefe (diseño, 4.2).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Defensa {
    /// El jefe es estratega: hicieron cavar alrededor.
    Cavada,
    /// Eligieron un lugar elevado y acamparon arriba.
    Elevada,
}

/// Lo que rodea el recinto (diseño, 4.2).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Barrera {
    /// Un barranco: se cruza por puentes.
    Barranco,
    /// Un foso de agua honda, lleno por un arroyo: se cruza por puentes.
    Foso,
    /// El recinto está un nivel más alto; se sube por barrancas.
    Loma,
}

/// El campamento sobre `terreno`, que no puede ser calles.
pub(crate) fn construir(
    terreno: Terreno,
    defensa: Defensa,
    ambiente: &BTreeSet<Ambiente>,
    azar: &mut dyn FuenteAzar,
) -> Result<Plano, ErrorEncuentro> {
    // Un río que el terreno no trae agranda el tablero.
    let (dx, dy) = if terreno == Terreno::Bosque {
        ribera::crecimiento(ambiente, true)
    } else {
        (0, 0)
    };
    let ancho = entre(azar, ANCHO)? + dx;
    let alto = entre(azar, ALTO)? + dy;
    let (rw, rh) = (entre(azar, ANCHO_RECINTO)?, entre(azar, ALTO_RECINTO)?);
    let (x0, y0) = ((ancho - rw) / 2, (alto - rh) / 2);
    let zona = Zona::nueva(x0, y0, x0 + rw - 1, y0 + rh - 1);
    let recinto = Recinto {
        zona,
        // Pasando el borde, el corral y su claro.
        cx: zona.x0 + BORDE + 5 + CLARO,
        cy: (zona.y0 + zona.y1) / 2,
        reflejado: sortear(azar, 2)? == 1,
    };
    let barranco = Zona::nueva(
        zona.x0 - BARRANCO,
        zona.y0 - BARRANCO,
        zona.x1 + BARRANCO,
        zona.y1 + BARRANCO,
    );
    let ocupado = Zona::nueva(
        zona.x0 - ALREDEDOR,
        zona.y0 - ALREDEDOR,
        zona.x1 + ALREDEDOR,
        zona.y1 + ALREDEDOR,
    );

    // El terreno, con el anillo alrededor del recinto nivelado a la altura
    // del centro, y la barrera.
    let trazar = match terreno {
        Terreno::Ladera => ladera::trazar,
        Terreno::Bosque => bosque::trazar,
        Terreno::Costa => costa::trazar,
        Terreno::Ribera => ribera::trazar,
        Terreno::Pantano => pantano::trazar,
        Terreno::Descampado => descampado::trazar,
        Terreno::Calles => return Err("campamento en las calles".into()),
    };
    // Sin un río cerca no hay de dónde sacar agua para un foso.
    let rio = terreno == Terreno::Ribera || ambiente.contains(&Ambiente::Fluvial);
    let barrera = match defensa {
        Defensa::Elevada => Barrera::Loma,
        Defensa::Cavada if rio && terreno != Terreno::Ladera => Barrera::Foso,
        Defensa::Cavada => Barrera::Barranco,
    };
    let mut trazado = trazar(ancho, alto, ambiente, Some(ocupado), azar)?;
    let piso = trazado
        .piso(recinto.cx, recinto.cy)
        .ok_or("recinto sobre un hueco")?;
    trazado.despejar(ocupado);
    match barrera {
        Barrera::Barranco => trazado.poner(barranco, Casilla::Hueco { piso, hondo: HONDO }),
        Barrera::Foso => {
            trazado.poner(
                barranco,
                Casilla::Agua {
                    profundidad: 2,
                    agua: Agua::Estancada,
                    hundida: true,
                },
            );
            arroyo(&mut trazado, barranco, azar)?;
        }
        Barrera::Loma => trazado.poner(barranco, Casilla::Tierra(piso)),
    }
    // La loma sube el recinto un nivel sobre el anillo.
    let arriba = piso + u16::from(barrera == Barrera::Loma);
    trazado.poner(zona, Casilla::Tierra(arriba));
    let pasos = elegir_pasos(&recinto, &trazado, piso, azar)?;
    trazado.despejar(alrededor(0, alto / 2, 2));

    let mut p = Plano::nuevo(ancho, alto, ALTURA)?;
    let (cx, cy) = (recinto.cx, recinto.cy);
    // La fogata tiene tres casillas libres a cada lado: es donde se pelea
    // por el jefe.
    let tienda_jefe = recinto.zona(cx + 1 + CLARO, cy - 1, cx + 2 + CLARO, cy);
    let corral = recinto.zona(zona.x0 + BORDE + 1, cy - 1, zona.x0 + BORDE + 3, cy + 1);
    let tienda = p.espacio("tienda del jefe", tienda_jefe);
    let id_corral = p.espacio("corral", corral);
    let id_recinto = p.espacio("campamento", zona);
    let id_ladera = p.espacio(nombre(terreno), Zona::nueva(0, 0, ancho - 1, alto - 1));
    trazado.dibujar(&mut p, |_, _| id_ladera);
    let entrada = trazado.pie(0, alto / 2).ok_or("entrada sobre un hueco")?;

    // Adentro, sobre el suelo del recinto.
    let losa = trazado.losa(arriba);
    p.nivelar(losa)?;
    let en = |(x, y): (u16, u16)| Posicion { x, y, z: losa + 1 };
    let fogata = (recinto.x(cx), cy);
    p.adorno(en(fogata), Adorno::Fogata);
    cercar(
        &mut p,
        tienda_jefe,
        (recinto.x(cx + CLARO), cy),
        (id_recinto, tienda),
    );
    cercar(
        &mut p,
        corral,
        (recinto.x(zona.x0 + BORDE + 4), cy),
        (id_recinto, id_corral),
    );
    tiendas(&mut p, &recinto, azar)?;

    let lugares_de_paso: Vec<(Lado, u16)> = pasos.clone();
    for (lado, u) in pasos {
        puente(
            &mut p,
            &recinto,
            &trazado,
            piso,
            barrera,
            lado,
            u,
            (id_ladera, id_recinto),
        );
    }

    caminos(
        &mut p,
        &recinto,
        barrera,
        &lugares_de_paso,
        (id_ladera, id_recinto, id_corral),
        azar,
    )?;

    salida(&mut p, id_ladera, entrada);
    let honor = en((fogata.0, cy + 1));
    p.entrada = entrada;
    p.punto(Punto::Honor, honor);
    p.punto(Punto::Tesoro, en((recinto.x(cx + 2 + CLARO), cy - 1)));
    p.punto(Punto::Cautiverio, en((recinto.x(zona.x0 + BORDE + 1), cy)));
    p.referencias = vec![("entrada".into(), entrada), ("objetivo".into(), honor)];
    p.espacio_entrada = id_ladera;
    p.espacio_blanco = id_recinto;
    p.asentamiento = BTreeSet::from([tienda, id_corral, id_recinto]);
    p.uso(id_recinto, Uso::Campamento);
    p.uso(tienda, Uso::Aposentos);
    p.orientar(azar)?;
    Ok(p)
}

/// Muros alrededor de `interior`, con una abertura en `abertura`, que es una
/// conexión entre los espacios de `separa`.
fn cercar(p: &mut Plano, interior: Zona, abertura: (u16, u16), separa: (IdEspacio, IdEspacio)) {
    let (x0, y0, x1, y1) = (
        interior.x0 - 1,
        interior.y0 - 1,
        interior.x1 + 1,
        interior.y1 + 1,
    );
    let hasta = p.nivel + 2;
    for linea in [
        Zona::nueva(x0, y0, x1, y0),
        Zona::nueva(x0, y1, x1, y1),
        Zona::nueva(x0, y0, x0, y1),
        Zona::nueva(x1, y0, x1, y1),
    ] {
        let hueco = Zona::casilla(abertura.0, abertura.1);
        let aberturas: &[Zona] = if linea.contiene(abertura.0, abertura.1) {
            &[hueco]
        } else {
            &[]
        };
        p.muro_con_aberturas(linea, hasta, aberturas, separa);
    }
}

/// De dos a cuatro tiendas macizas de 2 × 2, en las franjas de arriba y de
/// abajo del recinto. Dejan libre el borde y una fila hasta el corral y la
/// tienda del jefe.
fn tiendas(p: &mut Plano, r: &Recinto, azar: &mut dyn FuenteAzar) -> Result<(), ErrorEncuentro> {
    let z = r.zona;
    let mut lugares: Vec<(u16, u16)> = [z.y0 + BORDE, z.y1 - BORDE - 1]
        .into_iter()
        .flat_map(|y| (z.x0 + BORDE..z.x1 - BORDE).step_by(3).map(move |x| (x, y)))
        .collect();
    let cuantas = 2 + sortear(azar, 3)?;
    for _ in 0..cuantas.min(lugares.len()) {
        let (x, y) = lugares.remove(sortear(azar, lugares.len())?);
        p.rellenar(Zona::nueva(x, y, x + 1, y + 1), Celda::Muro);
    }
    Ok(())
}

/// El arroyo que llena el foso: agua baja de una casilla que sale del agua
/// más cercana (el río) y zigzaguea hasta el foso, corriendo hacia él. Sin
/// agua en el terreno, sale del borde norte o sur.
fn arroyo(
    trazado: &mut Fondo,
    foso: Zona,
    azar: &mut dyn FuenteAzar,
) -> Result<(), ErrorEncuentro> {
    let (cx, cy) = ((foso.x0 + foso.x1) / 2, (foso.y0 + foso.y1) / 2);
    let distancia = |(x, y): (u16, u16)| x.abs_diff(cx) + y.abs_diff(cy);
    let mut fuentes = vec![];
    for y in 0..trazado.alto {
        for x in 0..trazado.ancho {
            if !foso.contiene(x, y) && matches!(trazado.casilla(x, y), Casilla::Agua { .. }) {
                fuentes.push((x, y));
            }
        }
    }
    let fuente = match fuentes.into_iter().min_by_key(|&q| distancia(q)) {
        Some(q) => q,
        None => {
            let x = entre(azar, (foso.x0 + 2, foso.x1 - 2))?;
            if sortear(azar, 2)? == 0 {
                (x, 0)
            } else {
                (x, trazado.alto - 1)
            }
        }
    };
    // Desde la fuente hacia el foso, un paso por vez en x o en y; cada
    // casilla corre en el sentido del paso.
    let (mut x, mut y) = fuente;
    let mut cauce = vec![];
    while !foso.contiene(x, y) {
        let hacia_x = x.clamp(foso.x0, foso.x1) != x;
        let hacia_y = y.clamp(foso.y0, foso.y1) != y;
        let en_x = hacia_x && (!hacia_y || sortear(azar, 2)? == 0);
        let rumbo = if en_x {
            if x < foso.x0 {
                x += 1;
                Rumbo::Este
            } else {
                x -= 1;
                Rumbo::Oeste
            }
        } else if y < foso.y0 {
            y += 1;
            Rumbo::Sur
        } else {
            y -= 1;
            Rumbo::Norte
        };
        if !foso.contiene(x, y) && !matches!(trazado.casilla(x, y), Casilla::Agua { .. }) {
            trazado.poner(
                Zona::casilla(x, y),
                Casilla::Agua {
                    profundidad: 1,
                    agua: Agua::Rio(rumbo),
                    hundida: true,
                },
            );
            cauce.push((x, y, rumbo));
        }
    }
    // Un vado a mitad del arroyo, con una bajada desde cada orilla.
    if let Some(&(x, y, rumbo)) = cauce.get(cauce.len() / 2) {
        let orillas = match rumbo {
            Rumbo::Norte | Rumbo::Sur => [(x.wrapping_sub(1), y), (x + 1, y)],
            Rumbo::Este | Rumbo::Oeste => [(x, y.wrapping_sub(1)), (x, y + 1)],
        };
        for orilla in orillas {
            if orilla.0 < trazado.ancho
                && orilla.1 < trazado.alto
                && trazado.piso(orilla.0, orilla.1).is_some()
            {
                trazado.bajadas.push((orilla, (x, y)));
            }
        }
    }
    Ok(())
}

/// Dos o tres pasos en lados distintos, cada uno donde la ladera de enfrente
/// está a la altura del recinto o a un desnivel, y pareja por dos casillas
/// para la rampa.
fn elegir_pasos(
    r: &Recinto,
    trazado: &Fondo,
    piso: u16,
    azar: &mut dyn FuenteAzar,
) -> Result<Vec<(Lado, u16)>, ErrorEncuentro> {
    let mut lados = vec![Lado::Oeste, Lado::Este, Lado::Norte, Lado::Sur];
    let cuantos = 2 + sortear(azar, 2)?;
    let mut pasos = vec![];
    while pasos.len() < cuantos && !lados.is_empty() {
        let lado = lados.remove(sortear(azar, lados.len())?);
        let (desde, hasta) = r.largo(lado);
        let lugares: Vec<u16> = (desde + 2..=hasta - 1 - trazado.carril)
            .filter(|&u| {
                (u..u + trazado.carril).all(|u| {
                    let piso_en = |d| {
                        let (x, y) = r.afuera(lado, u, d);
                        trazado.piso(x, y)
                    };
                    let (cerca, lejos) = (piso_en(BARRANCO + 1), piso_en(BARRANCO + 2));
                    cerca == lejos && cerca.is_some_and(|q| q.abs_diff(piso) <= DESNIVEL)
                })
            })
            .collect();
        if !lugares.is_empty() {
            pasos.push((lado, lugares[sortear(azar, lugares.len())?]));
        }
    }
    if pasos.len() < 2 {
        return Err("campamento con menos de dos pasos".into());
    }
    Ok(pasos)
}

/// Un paso de `carril` casillas de ancho: un puente sobre el hueco o, en la
/// loma, el anillo con una barranca que sube al recinto. Si el terreno de
/// enfrente está a otra altura, cada carril sigue en una rampa.
#[allow(clippy::too_many_arguments)]
fn puente(
    p: &mut Plano,
    r: &Recinto,
    trazado: &Fondo,
    piso: u16,
    barrera: Barrera,
    lado: Lado,
    u: u16,
    separa: (IdEspacio, IdEspacio),
) {
    let en = |(x, y): (u16, u16), z: u16| Posicion { x, y, z };
    // La losa del anillo; la del recinto es una más en la loma.
    let losa = trazado.losa(piso);
    let mut recorrido = vec![];
    for (k, u) in (u..u + trazado.carril).enumerate() {
        let mut carril: Vec<Posicion> = (1..=BARRANCO)
            .rev()
            .map(|d| en(r.afuera(lado, u, d), losa + 1))
            .collect();
        if barrera == Barrera::Loma {
            // La barranca: del anillo al borde del recinto, un nivel arriba.
            p.escalera(
                vec![
                    en(r.afuera(lado, u, 1), losa + 1),
                    en(r.afuera(lado, u, 0), losa + 2),
                ],
                (separa.0, separa.1),
            );
        } else {
            // El tablero, seco por encima.
            for q in &carril {
                p.poner(Posicion { z: losa, ..*q }, Celda::Suelo);
                p.poner(*q, Celda::Aire);
            }
        }
        let enfrente = r.afuera(lado, u, BARRANCO + 1);
        let otro = trazado.losa(trazado.piso(enfrente.0, enfrente.1).unwrap_or(piso));
        if otro != losa {
            // Un escalón a mitad del desnivel y la ladera.
            let medio = (losa + otro) / 2 + 1;
            p.escalera(
                vec![
                    carril[0],
                    en(enfrente, medio),
                    en(r.afuera(lado, u, BARRANCO + 2), otro + 1),
                ],
                (separa.0, separa.0),
            );
        }
        if k % 2 == 1 {
            carril.reverse();
        }
        recorrido.extend(carril);
    }
    // En la loma, el anillo es del terreno de afuera: lo que separa es la
    // barranca. Sobre el hueco o el agua, el puente.
    if barrera != Barrera::Loma {
        p.conexion(separa.0, separa.1, recorrido);
    }
}

/// La casilla más alta de la columna donde se puede estar parado.
fn pie(p: &Plano, (x, y): (u16, u16)) -> Option<Posicion> {
    (0..p.altura)
        .rev()
        .map(|z| Posicion { x, y, z })
        .find(|q| mundo::terreno::suelo(p, *q))
}

/// Un camino de infiltración en línea recta del terreno de afuera hasta
/// `hasta`, por la fila o la columna de `u` en `lado`: la cadena la arman las
/// reglas del terreno dentro de esa línea. Si no hay, no se pone.
#[allow(clippy::too_many_arguments)]
fn en_linea(
    p: &mut Plano,
    r: &Recinto,
    lado: Lado,
    u: u16,
    hasta: (u16, u16),
    nombre: &str,
    (desde, hacia): (IdEspacio, IdEspacio),
    ojos: Ojos,
    vigilancia: Vigilancia,
) {
    let inicio = r.afuera(lado, u, ALREDEDOR);
    let linea = |q: Posicion| match lado {
        Lado::Oeste | Lado::Este => q.y == u,
        Lado::Norte | Lado::Sur => q.x == u,
    };
    let Some(desde_pie) = pie(p, inicio) else {
        return;
    };
    let Some(casillas) = p.cadena(desde_pie, |q| (q.x, q.y) == hasta, linea) else {
        return;
    };
    let id = IdCamino(p.contexto.caminos.len() as u16);
    p.contexto.caminos.push(CaminoDeInfiltracion {
        id,
        nombre: nombre.into(),
        casillas,
        desde,
        hacia,
        para: ParaQue::Entrar,
        ojos,
        vigilancia,
    });
}

/// Los caminos de infiltración del campamento (contrato 20, §11.12): con el
/// foso, nadarlo; con la loma, trepar la barranca, los dos lejos de los
/// pasos; con el zanjón, bajar y trepar del otro lado, también lejos; y por
/// detrás del corral, si ningún paso lo ve, salvo con el zanjón.
fn caminos(
    p: &mut Plano,
    r: &Recinto,
    barrera: Barrera,
    pasos: &[(Lado, u16)],
    (afuera, campamento, corral): (IdEspacio, IdEspacio, IdEspacio),
    azar: &mut dyn FuenteAzar,
) -> Result<(), ErrorEncuentro> {
    // Lejos de los pasos: en otro lado, o a más de cuatro casillas.
    let mut lugares = vec![];
    for lado in [Lado::Oeste, Lado::Este, Lado::Norte, Lado::Sur] {
        let (a, b) = r.largo(lado);
        for u in a + 2..=b - 2 {
            if pasos
                .iter()
                .all(|&(l, pu)| l != lado || u.abs_diff(pu) > 4 + BARRANCO)
            {
                lugares.push((lado, u));
            }
        }
    }
    if !lugares.is_empty() {
        let (lado, u) = lugares[sortear(azar, lugares.len())?];
        let (nombre, hasta) = match barrera {
            Barrera::Foso => ("foso", r.afuera(lado, u, 0)),
            Barrera::Barranco => ("zanjón", r.afuera(lado, u, 0)),
            _ => ("loma", r.afuera(lado, u, 0)),
        };
        en_linea(
            p,
            r,
            lado,
            u,
            hasta,
            nombre,
            (afuera, campamento),
            Ojos::Aventurero,
            Vigilancia::Poco,
        );
    }
    // Por detrás del corral (ejemplo del usuario): el corral está contra la
    // barrera; se la cruza frente al cerco y se trepa el cerco por atrás.
    let lado = if r.reflejado { Lado::Este } else { Lado::Oeste };
    let cruce = r.afuera(lado, r.cy, 1);
    // Con el zanjón no (contrato 20, §11.12).
    let ve_un_paso = barrera == Barrera::Barranco
        || pasos.iter().any(|&(l, u)| {
            let q = r.afuera(l, u, 1);
            q.0.abs_diff(cruce.0).max(q.1.abs_diff(cruce.1)) <= vigilancia::ALCANCE_VISTA
        });
    if !ve_un_paso {
        let adentro = (r.x(r.zona.x0 + BORDE + 1), r.cy);
        en_linea(
            p,
            r,
            lado,
            r.cy,
            adentro,
            "por detrás del corral",
            (afuera, corral),
            Ojos::Especial,
            Vigilancia::CasiNunca,
        );
    }
    Ok(())
}

/// El nombre del terreno de afuera.
pub(super) fn nombre(terreno: Terreno) -> &'static str {
    match terreno {
        Terreno::Ladera => "ladera",
        Terreno::Bosque => "bosque",
        Terreno::Costa => "costa",
        Terreno::Ribera => "ribera",
        Terreno::Pantano => "pantano",
        Terreno::Descampado | Terreno::Calles => "descampado",
    }
}
