//! Juega eventos encadenados muchas veces, eligiendo al azar, y cuenta por dónde
//! pasó: qué escenas salen, cuáles no salen nunca y cómo queda el mundo.
use super::ejecutar::{Memoria, Parada};
use super::{Bloque, leer_todos};
use crate::ContenidoValidado;
use desert_tiger_core::acciones::intervenciones::{ClasePunto, ContextoIntervencion};
use desert_tiger_core::acciones::planear_viaje_simple;
use desert_tiger_core::azar::{ErrorFuenteAzar, FuenteAzar};
use desert_tiger_core::{
    Duracion, ExtremoRelacion, FraccionDia, InstanteAccion, Mundo, OperacionMundo, PasoOrden,
    TipoRelacion as T,
};
use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroUsize;

/// Días que se espera a que empiece el evento que sigue.
const ESPERA: u32 = 60;

struct Azar(u64);
impl FuenteAzar for Azar {
    fn elegir_indice(&mut self, n: NonZeroUsize) -> Result<usize, ErrorFuenteAzar> {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        Ok(((x ^ (x >> 31)) % n.get() as u64) as usize)
    }
}
fn cambiar(m: &mut Mundo, o: Vec<OperacionMundo>) -> Result<(), String> {
    m.preparar_operaciones(o)
        .map_err(|e| e.to_string())?
        .confirmar(m);
    Ok(())
}
/// Un día más, y lo que estaba esperando ese día.
fn pasar_un_dia(
    c: &ContenidoValidado,
    m: &mut Mundo,
    memoria: &mut Memoria,
    azar: &mut Azar,
) -> Result<(), String> {
    m.avanzar_fecha(Duracion::desde_dias(1))
        .map_err(|e| e.to_string())?;
    // Acá nadie pelea ni se pierde: todos viajan por el camino corto.
    let hoy = |fecha| InstanteAccion {
        fecha,
        fraccion: FraccionDia::CERO,
    };
    let salen: Vec<_> = m
        .viajes()
        .filter(|v| !v.partio())
        .map(|v| (v.viajero(), v.destino(), v.desde()))
        .collect();
    for (quien, destino, desde) in salen {
        let etapas = planear_viaje_simple(m, quien, destino, hoy(desde))
            .ok_or("alguien viaja a un lugar sin camino")?;
        m.partir(quien, etapas);
    }
    while m.avanzar_viajes(hoy(m.fecha())).is_some() {}
    seguir_asedios(m)?;
    let eventos = &c.eventos().eventos;
    let bloque = |k: &str| eventos.get(k).and_then(|e| e.relato.as_ref());
    while let Some((k, e)) = memoria.despertar(m, bloque) {
        let b = bloque(&k).ok_or("el que esperaba no está")?;
        jugar(c, b, &k, e, m, memoria, azar)?;
    }
    Ok(())
}
/// Los asedios avanzan solos: acá nadie decide por ellos.
fn seguir_asedios(m: &mut Mundo) -> Result<(), String> {
    let ordenes: Vec<_> = m.ordenes().map(|o| (o.a(), o.recibida())).collect();
    for (a, recibida) in ordenes {
        if recibida {
            m.aceptar_orden(a);
        }
        let hoy = m.fecha();
        match m.seguir_orden(a, hoy).map_err(|e| e.to_string())? {
            PasoOrden::Fin(_) => m.olvidar_orden(a),
            PasoOrden::PorIncendiar(l) => m.incendiar(a, l).map_err(|e| e.to_string())?,
            PasoOrden::Cambio | PasoOrden::Nada => {}
        }
    }
    let asedios: Vec<_> = m.asedios().cloned().collect();
    for a in asedios {
        let c = a.colectivo();
        if let Some(fin) = m.fin_de_asedio(c) {
            m.terminar_asedio(c, fin, m.fecha())
        } else if !a.empezo() {
            m.empezar_asedio(c)
        } else if a.proximo().is_some_and(|f| f <= m.fecha()) {
            m.pasar_tramo(c)
        } else {
            Ok(())
        }
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}
/// Si el evento espera un asedio, los momentos de los que hay.
fn empezar(b: &Bloque, clave: &str, m: &Mundo, memoria: &mut Memoria) -> Option<super::Estado> {
    m.asedios()
        .filter(|a| a.empezo())
        .find_map(|a| {
            let ctx = ContextoIntervencion {
                clase: ClasePunto::AsediarTramo,
                actor: a.quien(),
                accion: Some("asediar"),
                objetivo: Some(ExtremoRelacion::Lugar(a.lugar())),
                lugar: a.lugar(),
                participantes: vec![],
                instante: InstanteAccion {
                    fecha: m.fecha(),
                    fraccion: FraccionDia::CERO,
                },
                logrado: None,
            };
            b.empezar_en(&ctx, m, memoria)
        })
        .or_else(|| b.empezar(clave, m, memoria))
}
fn jugar(
    c: &ContenidoValidado,
    b: &Bloque,
    clave: &str,
    mut e: super::Estado,
    m: &mut Mundo,
    memoria: &mut Memoria,
    azar: &mut Azar,
) -> Result<(), String> {
    for _ in 0..1000 {
        let nombres = &c.eventos().nombres;
        match b.seguir(&mut e, m, memoria, nombres, azar, cambiar)? {
            Parada::Fin => return Ok(()),
            Parada::Esperar(n, unidad) => {
                memoria.esperar(clave.into(), e, m.fecha(), n, unidad);
                return Ok(());
            }
            Parada::Combatir(_) => {
                let gano = tirar(azar, 2)? == 0;
                b.pelear(&mut e, gano)?;
            }
            Parada::Mostrar { opciones, .. } => {
                if !opciones.is_empty() {
                    let i = tirar(azar, opciones.len())?;
                    b.elegir(&mut e, opciones[i].0)?;
                }
            }
        }
    }
    Err(format!("«{}» no termina", b.titulo))
}
fn tirar(azar: &mut Azar, n: usize) -> Result<usize, String> {
    azar.elegir_indice(NonZeroUsize::new(n).ok_or("sin opciones")?)
        .map_err(|e| format!("{e:?}"))
}

/// `preparacion` es un evento que deja el mundo listo; después vienen los
/// demás, por su clave y en ese orden.
pub(crate) fn recorrer(
    c: &ContenidoValidado,
    preparacion: &str,
    claves: &[&str],
    veces: u32,
) -> Result<String, String> {
    let nombres = &c.eventos().nombres;
    let previo = leer_todos(
        &[(
            "preparacion".into(),
            "la preparación".into(),
            preparacion.into(),
        )],
        nombres,
    )?
    .remove(0)
    .1;
    let bloques = claves
        .iter()
        .map(|k| {
            let b = c.eventos().eventos.get(*k).and_then(|e| e.relato.as_ref());
            Ok((*k, b.ok_or_else(|| format!("no hay un evento «{k}»"))?))
        })
        .collect::<Result<Vec<_>, String>>()?;
    let (inicial, _) = c.instanciar_estado().map_err(|e| e.to_string())?;
    let vinculos = |m: &Mundo| -> BTreeSet<_> {
        m.relaciones()
            .iter()
            .filter(|r| {
                matches!(
                    r.tipo(),
                    T::AmigoDe | T::EnemigoDe | T::DesconfiaDe | T::EsclavoDe | T::PrisioneroDe
                )
            })
            .map(|r| {
                let (a, b) = r.extremos();
                let (a, b) = if r.tipo().es_simetrica() && b < a {
                    (b, a)
                } else {
                    (a, b)
                };
                (r.tipo(), a, b)
            })
            .collect()
    };
    let mut empezo = vec![0u32; bloques.len()];
    let mut escenas: BTreeMap<(usize, usize), u32> = BTreeMap::new();
    let mut quedo: BTreeMap<String, u32> = BTreeMap::new();
    for semilla in 0..veces {
        let error = |e: String| format!("partida {semilla}: {e}");
        let mut m = inicial.clone();
        let mut memoria = Memoria::default();
        let mut azar = Azar(u64::from(semilla) << 32);
        let e = previo
            .empezar("preparacion", &m, &mut memoria)
            .ok_or("la preparación no puede empezar")?;
        jugar(
            c,
            &previo,
            "preparacion",
            e,
            &mut m,
            &mut memoria,
            &mut azar,
        )
        .map_err(error)?;
        let antes = vinculos(&m);
        for (i, (k, b)) in bloques.iter().enumerate() {
            for _ in 0..ESPERA {
                pasar_un_dia(c, &mut m, &mut memoria, &mut azar).map_err(error)?;
                if let Some(e) = empezar(b, k, &m, &mut memoria) {
                    empezo[i] += 1;
                    jugar(c, b, k, e, &mut m, &mut memoria, &mut azar).map_err(error)?;
                    break;
                }
            }
        }
        // Lo que quedó esperando, para que también se vea.
        for _ in 0..ESPERA {
            pasar_un_dia(c, &mut m, &mut memoria, &mut azar).map_err(error)?;
        }
        // Cómo queda.
        for n in memoria.notas_puestas() {
            *quedo.entry(n.to_owned()).or_default() += 1;
        }
        let ahora = vinculos(&m);
        for (signo, a, b) in [("", &ahora, &antes), ("ya no: ", &antes, &ahora)] {
            for (t, x, y) in a.difference(b) {
                let que = match t {
                    T::AmigoDe => "es amigo de",
                    T::EnemigoDe => "es enemigo de",
                    T::DesconfiaDe => "desconfía de",
                    T::EsclavoDe => "es esclavo de",
                    _ => "está preso de",
                };
                let frase = format!("{signo}{} {que} {}", nombres.nombre(*x), nombres.nombre(*y));
                *quedo.entry(frase).or_default() += 1;
            }
        }
        for a in m.actores() {
            let muerto = |m: &Mundo| {
                m.actor(a.id())
                    .is_some_and(|a| a.caracteristicas().any(|c| c.como_str() == "muerto"))
            };
            if muerto(&m) && !muerto(&inicial) {
                let quien = nombres.nombre(ExtremoRelacion::Actor(a.id()));
                *quedo.entry(format!("murió {quien}")).or_default() += 1;
            }
        }
        for (i, (_, b)) in bloques.iter().enumerate() {
            for (j, e) in b.escenas.iter().enumerate() {
                if memoria.vio(&b.titulo, e) {
                    *escenas.entry((i, j)).or_default() += 1;
                }
            }
        }
    }
    let parte = |n: u32| {
        let p = f64::from(n) * 100.0 / f64::from(veces.max(1));
        format!("{p:5.1} %")
    };
    let mut salida = vec![format!("{veces} partidas, eligiendo al azar.")];
    for (i, (_, b)) in bloques.iter().enumerate() {
        salida.push(format!("\n{} — empieza en {}", b.titulo, parte(empezo[i])));
        let mut nunca = vec![];
        for (j, e) in b.escenas.iter().enumerate() {
            match escenas.get(&(i, j)) {
                Some(&n) => salida.push(format!("  {}  {e}", parte(n))),
                None => nunca.push(e.as_str()),
            }
        }
        if !nunca.is_empty() {
            salida.push(format!("  No se llegó nunca a: {}", nunca.join(", ")));
        }
    }
    salida.push("\nCómo queda".into());
    let mut quedo: Vec<_> = quedo.into_iter().collect();
    quedo.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    salida.extend(
        quedo
            .iter()
            .map(|(que, n)| format!("  {}  {que}", parte(*n))),
    );
    Ok(salida.join("\n"))
}
