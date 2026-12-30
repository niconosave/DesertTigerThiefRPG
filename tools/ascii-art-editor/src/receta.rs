use std::{fs, io, path::Path};

use serde::Deserialize;

use crate::{
    color::{ColorTerminal, Rgb},
    escena::{Destino, Escena, Objeto},
    retrato::Pincel,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Receta {
    ancho: u16,
    alto: u16,
    piezas: Vec<Pieza>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Pieza {
    pincel: Pincel,
    forma: String,
    x: u16,
    y: u16,
    ancho: Option<u16>,
    alto: Option<u16>,
    color: Option<String>,
    cuello: Option<String>,
    #[serde(default)]
    sombras: Vec<Sombra>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Sombra {
    x: u16,
    y: u16,
    ancho: Option<u16>,
    alto: Option<u16>,
    intensidad: u8,
}

pub fn componer(entrada: &Path, salida: &Path) -> io::Result<()> {
    let receta = fs::read_to_string(entrada)?;
    if !salida.to_string_lossy().ends_with(".ascii.ron") {
        return Err(crate::argumento(
            "La salida de la receta debe terminar en .ascii.ron.",
        ));
    }
    match fs::symlink_metadata(salida) {
        Ok(_) => {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "El proyecto de salida ya existe.",
            ));
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    interpretar(&receta)?.guardar(salida)
}

pub(crate) fn interpretar(texto: &str) -> io::Result<Escena> {
    let receta: Receta =
        serde_json::from_str(texto).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    let mut escena = Escena::nueva(receta.ancho, receta.alto, Destino::Retrato)?;
    for (i, datos) in receta.piezas.into_iter().enumerate() {
        let pieza = colocar(&escena, datos)
            .map_err(|e| io::Error::new(e.kind(), format!("Pieza {}: {e}", i + 1)))?;
        escena.objetos.push(pieza);
    }
    if escena.objetos.is_empty() {
        return Err(crate::argumento(
            "La receta debe incluir al menos una pieza.",
        ));
    }
    Ok(escena)
}

fn colocar(escena: &Escena, datos: Pieza) -> io::Result<Objeto> {
    let Objeto::Retrato(mut pieza) = escena.pincel_retrato(datos.pincel) else {
        unreachable!()
    };
    pieza.elegir_forma_archivo(&datos.forma)?;
    let nativo = pieza.medidas_forma();
    let ancho = datos.ancho.unwrap_or(nativo.0);
    let alto = datos.alto.unwrap_or(nativo.1);
    if !entra(datos.x, ancho, escena.ancho) || !entra(datos.y, alto, escena.alto) {
        return Err(crate::argumento("La pieza debe caber en el lienzo."));
    }
    (pieza.x, pieza.y, pieza.ancho, pieza.alto) = (datos.x, datos.y as i16, ancho, alto);
    if let Some(nombre) = datos.color {
        let (rgb, referencia) = color(&nombre)?;
        pieza.color_personalizado = Some(rgb);
        pieza.colores_terminal[0] = referencia;
    }
    if let Some(nombre) = datos.cuello {
        if datos.pincel != Pincel::Busto {
            return Err(crate::argumento(
                "El canal cuello corresponde al pincel Busto.",
            ));
        }
        let (rgb, referencia) = color(&nombre)?;
        pieza.color_cuello = Some(rgb);
        pieza.colores_terminal[1] = referencia;
    }
    let mut objeto = Objeto::Retrato(pieza);
    for sombra in datos.sombras {
        let w = sombra.ancho.unwrap_or(1);
        let h = sombra.alto.unwrap_or(1);
        if sombra.intensidad > 100 || !entra(sombra.x, w, ancho) || !entra(sombra.y, h, alto) {
            return Err(crate::argumento(
                "La sombra debe caber en la pieza y tener intensidad de 0 a 100.",
            ));
        }
        for y in sombra.y..sombra.y + h {
            for x in sombra.x..sombra.x + w {
                let origen = objeto.celda_original(datos.x + x, datos.y + y);
                objeto.sombrear(origen, sombra.intensidad);
            }
        }
    }
    Ok(objeto)
}

fn entra(inicio: u16, medida: u16, limite: u16) -> bool {
    medida > 0 && inicio.checked_add(medida).is_some_and(|fin| fin <= limite)
}

fn color(nombre: &str) -> io::Result<(Rgb, Option<ColorTerminal>)> {
    if let Some(referencia) = ColorTerminal::TODOS
        .into_iter()
        .find(|c| c.nombre() == nombre)
    {
        return Ok((referencia.rgb(), Some(referencia)));
    }
    Rgb::leer(nombre)
        .map(|rgb| (rgb, None))
        .ok_or_else(|| crate::argumento(&format!("Color desconocido: {nombre}.")))
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::color::ColorTerminal;

    #[test]
    fn compone_piezas_por_identificador_y_valida_las_sombras() {
        let texto = r#"{
            "ancho":24,"alto":14,
            "piezas":[
                {"pincel":"Busto","forma":"remera","x":3,"y":8,"color":"rojo",
                 "sombras":[{"x":3,"y":5,"intensidad":100}]},
                {"pincel":"Cabeza","forma":"humano","x":6,"y":1}
            ]
        }"#;
        let escena = interpretar(texto).unwrap();
        assert_eq!(escena.objetos.len(), 2);
        let Objeto::Retrato(busto) = &escena.objetos[0] else {
            unreachable!()
        };
        assert_eq!(busto.colores_terminal[0], Some(ColorTerminal::Rojo));
        assert_eq!(busto.sombras.get(&(3, 5)), Some(&100));
        assert!(interpretar(&texto.replace("100", "101")).is_err());
        assert!(interpretar(&texto.replace("remera", "inexistente")).is_err());
    }
}
