//! Amueblar (contrato 15, 4.15): después de la receta, cada espacio recibe
//! los adornos de su uso, y el terreno, las plantas de su bioma. Nada que
//! tape el paso va en un umbral, junto a uno, ni donde corte un camino.
use super::super::*;
use super::plano::Plano;
use super::tipo::{Ambiente, Terreno};

/// Para qué es un espacio: decide qué adornos lleva.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Uso {
    Casa,
    Calle,
    Plaza,
    Muelle,
    Astillero,
    Salon,
    Oficina,
    Archivo,
    Deposito,
    Barracas,
    /// Donde duerme el servicio de un palacio (contrato 15, 4.17).
    Servicio,
    Cocina,
    Armeria,
    Establo,
    Almacen,
    Aposentos,
    SalaDeArmas,
    SalaAlta,
    Campamento,
    Patio,
    /// El jardín de una casa del barrio nuevo.
    Jardin,
    /// La planta baja de una casa con tienda.
    Tienda,
    /// Afuera: plantas según el bioma.
    Terreno,
}

/// Un adorno de una tabla: uno cada `cada` casillas pisables (al menos
/// uno) y si va contra una pared.
type Pieza = (Adorno, usize, bool);

fn piezas(uso: Uso) -> &'static [Pieza] {
    use Adorno::*;
    match uso {
        Uso::Casa => &[
            (Cama, 40, true),
            (Mesa, 40, false),
            (Banco, 60, true),
            (Vasija, 20, true),
            (Estanteria, 60, true),
            (Brasero, 60, false),
            (Platos, 40, false),
            (Estera, 40, false),
        ],
        Uso::Calle => &[
            (Vasija, 40, true),
            (Farol, 60, true),
            (Saco, 90, true),
            (Piedras, 50, false),
        ],
        Uso::Plaza => &[
            (Farol, 40, false),
            (Vasija, 40, false),
            (Piedras, 60, false),
        ],
        Uso::Muelle => &[
            (Saco, 25, false),
            (Tonel, 30, false),
            (Anfora, 40, false),
            (Cajon, 40, false),
            (Red, 40, false),
            (Cuerda, 40, false),
        ],
        Uso::Astillero => &[
            (Madero, 20, false),
            (PiedraTallada, 30, false),
            (Tonel, 40, true),
        ],
        Uso::Salon => &[
            (Alfombra, 15, false),
            (Divan, 25, true),
            (Mesa, 30, false),
            (Brasero, 30, false),
            (Maceta, 25, true),
        ],
        Uso::Oficina => &[
            (Mesa, 15, false),
            (Balanza, 30, false),
            (Silla, 20, false),
            (Estanteria, 30, true),
        ],
        Uso::Archivo => &[(Estanteria, 6, true), (Cofre, 30, true)],
        Uso::Deposito => &[(Saco, 15, false), (Tonel, 20, false), (Cajon, 20, false)],
        Uso::Barracas => &[(Catre, 4, true), (Cofre, 20, true)],
        Uso::Servicio => &[(Estera, 6, false), (Cofre, 30, true)],
        Uso::Cocina => &[
            (Horno, 40, true),
            (Mesa, 30, false),
            (Vasija, 10, true),
            (Lena, 30, true),
        ],
        Uso::Armeria => &[(Armero, 6, true), (Banco, 30, false)],
        Uso::SalaDeArmas => &[(Armero, 12, true), (Banco, 30, false)],
        Uso::Establo => &[(Heno, 8, true), (Abrevadero, 20, true)],
        Uso::Almacen => &[(Saco, 8, false), (Tonel, 10, true), (Vasija, 10, true)],
        Uso::Aposentos => &[
            (Cama, 100, true),
            (Cofre, 100, true),
            (Alfombra, 100, false),
            (Mesa, 100, false),
        ],
        Uso::SalaAlta => &[(Mesa, 100, false), (Banco, 20, true)],
        Uso::Campamento => &[(Saco, 30, false), (Lena, 40, false), (Estera, 30, false)],
        Uso::Patio => &[(Lena, 60, true), (Tonel, 60, true), (Piedras, 40, false)],
        Uso::Tienda => &[
            (Mesa, 40, false),
            (Vasija, 15, true),
            (Saco, 20, false),
            (Anfora, 25, false),
            (Cajon, 25, false),
            (Balanza, 60, false),
            (Estanteria, 30, true),
        ],
        Uso::Jardin => &[
            (Flores, 12, false),
            (Pasto, 15, false),
            (Maceta, 40, true),
            (Frutal, 50, false),
            (Palmera, 80, false),
        ],
        Uso::Terreno => &[],
    }
}

/// Las plantas del terreno según el bioma.
fn plantas(terreno: Terreno, ambiente: &BTreeSet<Ambiente>) -> Vec<Pieza> {
    use Adorno::*;
    let mut v: Vec<Pieza> = match terreno {
        Terreno::Bosque => vec![
            (Helecho, 20, false),
            (Arbusto, 50, false),
            (Tronco, 80, false),
            (Frutal, 120, false),
            (Acacia, 200, false),
        ],
        Terreno::Pantano => vec![(Junco, 20, false), (Cana, 30, false)],
        Terreno::Ribera => vec![(Junco, 30, false), (Papiro, 40, false), (Cana, 60, false)],
        Terreno::Costa => vec![(Mata, 60, false), (Caracola, 50, false)],
        _ => vec![],
    };
    if ambiente.contains(&Ambiente::Arido) {
        v.extend([(Mata, 40, false), (Cardo, 60, false), (Acacia, 200, false)]);
        if ambiente.contains(&Ambiente::Fluvial) || ambiente.contains(&Ambiente::Costero) {
            v.push((Palmera, 150, false));
        }
    }
    if ambiente.contains(&Ambiente::Fertil) {
        v.extend([
            (Pasto, 15, false),
            (Flores, 40, false),
            (Arbusto, 60, false),
            (Frutal, 150, false),
        ]);
    }
    if ambiente.contains(&Ambiente::Rocoso) {
        v.push((Piedras, 25, false));
    }
    if v.is_empty() {
        v.extend([(Pasto, 40, false), (Mata, 60, false)]);
    }
    v
}

/// Una casilla donde se para una ficha: aire, con apoyo debajo y aire para
/// la cabeza.
fn pisable(p: &Plano, q: Posicion) -> bool {
    q.z > 0
        && p.celda(q) == Some(Celda::Aire)
        && p.celda(Posicion { z: q.z + 1, ..q }) == Some(Celda::Aire)
        && matches!(
            p.celda(Posicion { z: q.z - 1, ..q }),
            Some(Celda::Suelo | Celda::Muro | Celda::Solido(_))
        )
}

fn espacio_de(p: &Plano, q: Posicion) -> Option<IdEspacio> {
    p.contexto
        .espacios
        .iter()
        .find(|e| {
            (e.min.x..=e.max.x).contains(&q.x)
                && (e.min.y..=e.max.y).contains(&q.y)
                && (e.min.z..=e.max.z).contains(&q.z)
        })
        .map(|e| e.id)
}

/// Las ocho casillas de alrededor, a la misma altura.
fn alrededor(q: Posicion) -> impl Iterator<Item = Posicion> {
    (-1i32..=1)
        .flat_map(move |dy| (-1i32..=1).map(move |dx| (dx, dy)))
        .filter(|&d| d != (0, 0))
        .filter_map(move |(dx, dy)| {
            let x = u16::try_from(i32::from(q.x) + dx).ok()?;
            let y = u16::try_from(i32::from(q.y) + dy).ok()?;
            Some(Posicion { x, y, ..q })
        })
}

pub(crate) fn amueblar(
    p: &mut Plano,
    terreno: Terreno,
    ambiente: &BTreeSet<Ambiente>,
    azar: &mut dyn FuenteAzar,
) -> Result<(), ErrorEncuentro> {
    // Lo que no se toca: los umbrales y lo de alrededor, la entrada, los
    // puntos donde van las fichas, los caminos de infiltración (contrato
    // 20, §11.2) y los dos lados de cada ventana, que se pasa (§11.6): quien
    // no vio adentro cuenta con que se puede.
    let mut reservadas: BTreeSet<Posicion> = BTreeSet::new();
    let umbrales = p
        .contexto
        .conexiones
        .iter()
        .flat_map(|c| c.recorrido.iter().copied())
        .chain(
            p.contexto
                .caminos
                .iter()
                .flat_map(|c| c.casillas.iter().copied()),
        )
        .chain([p.entrada])
        .chain(p.puntos.values().copied())
        .chain(
            p.adornos
                .iter()
                .filter(|(_, a)| *a == Adorno::Ventana)
                .map(|(q, _)| *q),
        )
        .collect::<Vec<_>>();
    for q in umbrales {
        reservadas.insert(q);
        reservadas.extend(alrededor(q));
    }
    let mut usos = p.usos.clone();
    for e in &p.contexto.espacios {
        if !p.asentamiento.contains(&e.id) && !usos.iter().any(|(id, _)| *id == e.id) {
            usos.push((e.id, Uso::Terreno));
        }
    }
    for (espacio, uso) in usos {
        let Some(e) = p
            .contexto
            .espacios
            .iter()
            .find(|e| e.id == espacio)
            .cloned()
        else {
            continue;
        };
        let lista = match uso {
            Uso::Terreno => plantas(terreno, ambiente),
            _ => piezas(uso).to_vec(),
        };
        let mut casillas = vec![];
        for z in e.min.z..=e.max.z.min(p.altura - 2) {
            for y in e.min.y..=e.max.y.min(p.alto - 1) {
                for x in e.min.x..=e.max.x.min(p.ancho - 1) {
                    let q = Posicion { x, y, z };
                    if !reservadas.contains(&q)
                        && pisable(p, q)
                        && espacio_de(p, q) == Some(espacio)
                    {
                        casillas.push(q);
                    }
                }
            }
        }
        let area = casillas.len();
        // Los muebles no llenan el cuarto: a lo sumo un tercio.
        let mut tapan = 0;
        for (adorno, cada, pared) in lista {
            for _ in 0..area.div_ceil(cada) {
                let tapa = adorno.tapa_paso();
                if tapa && (tapan + 1) * 3 > area {
                    break;
                }
                let posibles: Vec<Posicion> = casillas
                    .iter()
                    .copied()
                    .filter(|&q| !p.adornos.iter().any(|(a, _)| *a == q))
                    .filter(|&q| !pared || junto_a_muro(p, q))
                    .filter(|&q| !tapa || no_corta(p, q))
                    .collect();
                if posibles.is_empty() {
                    break;
                }
                let q = posibles[sortear(azar, posibles.len())?];
                p.adornos.push((q, adorno));
                tapan += usize::from(tapa);
            }
        }
    }
    // Lo que va al final, donde no quedó otro adorno.
    for (q, adorno) in std::mem::take(&mut p.al_final) {
        if !p.adornos.iter().any(|(a, _)| *a == q) {
            p.adornos.push((q, adorno));
        }
    }
    Ok(())
}

fn junto_a_muro(p: &Plano, q: Posicion) -> bool {
    alrededor(q)
        .filter(|c| c.x == q.x || c.y == q.y)
        .any(|c| matches!(p.celda(c), Some(Celda::Muro | Celda::Solido(_))))
}

/// Si tapar `q` deja conectadas entre sí, por los costados, todas las
/// casillas libres de alrededor: así no corta ningún camino.
fn no_corta(p: &Plano, q: Posicion) -> bool {
    let libre =
        |c: Posicion| pisable(p, c) && !p.adornos.iter().any(|(a, ad)| *a == c && ad.tapa_paso());
    let libres: Vec<Posicion> = alrededor(q).filter(|&c| libre(c)).collect();
    let Some(&primera) = libres.first() else {
        return false;
    };
    let mut vistas = vec![primera];
    let mut pila = vec![primera];
    while let Some(a) = pila.pop() {
        for &b in &libres {
            let lado = a.x.abs_diff(b.x) + a.y.abs_diff(b.y) == 1;
            if lado && !vistas.contains(&b) {
                vistas.push(b);
                pila.push(b);
            }
        }
    }
    vistas.len() == libres.len()
}
