use std::{fmt::Write as _, fs, io, path::Path};

use serde::{Deserialize, Serialize};

use crate::{
    color::{Estilo, Rgb},
    escena::{Lienzo, MAX_LADO},
};

pub fn es_ansi(ruta: &Path) -> bool {
    ruta.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("ans") || ext.eq_ignore_ascii_case("ansi"))
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Arte {
    pub filas: Vec<Vec<(char, Estilo)>>,
}

impl Arte {
    pub fn vacio(ancho: u16, alto: u16) -> Self {
        Self {
            filas: vec![vec![(' ', PREDETERMINADO); usize::from(ancho)]; usize::from(alto)],
        }
    }

    pub fn leer(ruta: &Path) -> io::Result<Self> {
        if fs::metadata(ruta)?.len() > 4 * 1024 * 1024 {
            return Err(invalido("El archivo ANSI supera 4 MiB."));
        }
        let datos = fs::read(ruta)?;
        let arte = datos
            .get(datos.len().saturating_sub(128)..)
            .filter(|pie| pie.starts_with(b"SAUCE00"))
            .and_then(|_| datos.iter().position(|&b| b == 0x1a))
            .map_or(datos.as_slice(), |fin| &datos[..fin]);
        match std::str::from_utf8(arte) {
            Ok(texto) => Self::interpretar(texto),
            Err(_) => {
                let cp437: Vec<_> = CP437.chars().collect();
                let texto: String = arte
                    .iter()
                    .map(|&b| {
                        if b < 128 {
                            char::from(b)
                        } else {
                            cp437[usize::from(b - 128)]
                        }
                    })
                    .collect();
                Self::interpretar(&texto)
            }
        }
    }

    pub fn medidas(&self) -> (u16, u16) {
        (
            self.filas.first().map_or(0, |fila| fila.len()) as u16,
            self.filas.len() as u16,
        )
    }

    pub fn valido(&self) -> bool {
        let (ancho, alto) = self.medidas();
        (1..=MAX_LADO).contains(&ancho)
            && (1..=MAX_LADO).contains(&alto)
            && self.filas.len() == usize::from(alto)
            && self.filas.iter().all(|fila| {
                fila.len() == usize::from(ancho) && fila.iter().all(|(c, _)| !c.is_control())
            })
    }

    fn interpretar(texto: &str) -> io::Result<Self> {
        let mut caracteres = texto
            .strip_prefix('\u{feff}')
            .unwrap_or(texto)
            .chars()
            .peekable();
        let mut filas = vec![Vec::new()];
        let mut estilo = PREDETERMINADO;
        while let Some(c) = caracteres.next() {
            match c {
                '\x1b' => {
                    if caracteres.next() != Some('[') {
                        return Err(invalido("Se esperaba una secuencia de color ANSI."));
                    }
                    let mut parametros = String::new();
                    let mut cerrada = false;
                    for c in caracteres.by_ref() {
                        if c == 'm' {
                            aplicar_sgr(&mut estilo, &parametros)?;
                            cerrada = true;
                            break;
                        }
                        if !(c.is_ascii_digit() || c == ';') || parametros.len() >= 128 {
                            return Err(invalido(
                                "El archivo usa controles ANSI distintos de los de color.",
                            ));
                        }
                        parametros.push(c);
                    }
                    if !cerrada {
                        return Err(invalido("La secuencia de color ANSI está incompleta."));
                    }
                }
                '\r' if caracteres.peek() == Some(&'\n') => {}
                '\n' if caracteres.peek().is_none() => break,
                '\n' => {
                    if filas.len() >= usize::from(MAX_LADO) {
                        return Err(invalido("La forma ANSI es demasiado alta."));
                    }
                    filas.push(Vec::new());
                }
                c if c.is_control() => {
                    return Err(invalido("El archivo contiene un carácter de control."));
                }
                c => {
                    let fila = filas.last_mut().unwrap();
                    if fila.len() >= usize::from(MAX_LADO) {
                        return Err(invalido("La forma ANSI es demasiado ancha."));
                    }
                    fila.push((c, estilo));
                }
            }
        }
        let ancho = filas.iter().map(Vec::len).max().unwrap_or(0);
        if ancho == 0 {
            return Err(invalido("La forma ANSI está vacía."));
        }
        for fila in &mut filas {
            fila.resize(ancho, (' ', PREDETERMINADO));
        }
        Ok(Self { filas })
    }
}

const PREDETERMINADO: Estilo = Estilo::nuevo(Rgb(182, 184, 184), None);
const CP437: &str = "ÇüéâäàåçêëèïîìÄÅÉæÆôöòûùÿÖÜ¢£¥₧ƒáíóúñÑªº¿⌐¬½¼¡«»░▒▓│┤╡╢╖╕╣║╗╝╜╛┐└┴┬├─┼╞╟╚╔╩╦╠═╬╧╨╤╥╙╘╒╓╫╪┘┌█▄▌▐▀αßΓπΣσµτΦΘΩδ∞φε∩≡±≥≤⌠⌡÷≈°∙·√ⁿ²■\u{a0}";
const PALETA_ANSI: [Rgb; 16] = [
    Rgb(0, 0, 0),
    Rgb(128, 0, 0),
    Rgb(0, 128, 0),
    Rgb(128, 128, 0),
    Rgb(0, 0, 128),
    Rgb(128, 0, 128),
    Rgb(0, 128, 128),
    Rgb(192, 192, 192),
    Rgb(128, 128, 128),
    Rgb(255, 0, 0),
    Rgb(0, 255, 0),
    Rgb(255, 255, 0),
    Rgb(0, 0, 255),
    Rgb(255, 0, 255),
    Rgb(0, 255, 255),
    Rgb(255, 255, 255),
];

pub(crate) fn color_indexado(indice: u8) -> Rgb {
    match indice {
        0..=15 => PALETA_ANSI[usize::from(indice)],
        16..=231 => {
            let c = indice - 16;
            let nivel = |n| [0, 95, 135, 175, 215, 255][usize::from(n)];
            Rgb(nivel(c / 36), nivel(c / 6 % 6), nivel(c % 6))
        }
        _ => {
            let gris = 8 + (indice - 232) * 10;
            Rgb(gris, gris, gris)
        }
    }
}

fn aplicar_sgr(estilo: &mut Estilo, texto: &str) -> io::Result<()> {
    let partes: Vec<_> = texto.split(';').collect();
    let mut partes = partes.into_iter();
    let numero = |s: Option<&str>| {
        s.unwrap_or("")
            .parse::<u8>()
            .map_err(|_| invalido("Color ANSI inválido."))
    };
    while let Some(parte) = partes.next() {
        match if parte.is_empty() {
            0
        } else {
            numero(Some(parte))?
        } {
            0 => *estilo = PREDETERMINADO,
            39 => {
                estilo.frente = PREDETERMINADO.frente;
                estilo.terminal_frente = None;
            }
            49 => {
                estilo.fondo = None;
                estilo.terminal_fondo = None;
            }
            codigo @ (38 | 48) => {
                let (color, indice) = match numero(partes.next())? {
                    2 => (
                        Rgb(
                            numero(partes.next())?,
                            numero(partes.next())?,
                            numero(partes.next())?,
                        ),
                        None,
                    ),
                    5 => {
                        let indice = numero(partes.next())?;
                        (color_indexado(indice), Some(indice))
                    }
                    _ => return Err(invalido("Modo de color ANSI inválido.")),
                };
                aplicar_color(estilo, codigo == 48, color, indice);
            }
            codigo @ (30..=37 | 40..=47 | 90..=97 | 100..=107) => {
                let indice = codigo % 10 + if codigo >= 90 { 8 } else { 0 };
                aplicar_color(
                    estilo,
                    matches!(codigo, 40..=47 | 100..=107),
                    color_indexado(indice),
                    Some(indice),
                );
            }
            _ => {} // Los atributos como negrita no alteran los colores de la plantilla.
        }
    }
    Ok(())
}

fn aplicar_color(estilo: &mut Estilo, fondo: bool, color: Rgb, indice: Option<u8>) {
    let referencia = indice.and_then(|i| {
        crate::color::ColorTerminal::TODOS
            .get(usize::from(i))
            .copied()
    });
    if fondo {
        estilo.fondo = Some(color);
        estilo.terminal_fondo = referencia;
    } else {
        estilo.frente = color;
        estilo.terminal_frente = referencia;
    }
}

fn invalido(mensaje: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, mensaje)
}

pub fn escribir(ruta: &Path, lienzo: &Lienzo, alto: u16) -> io::Result<()> {
    let mut salida = String::new();
    for y in 0..alto {
        let mut anterior = None;
        for x in 0..lienzo.ancho() {
            let celda = lienzo.celda(x, y);
            if anterior != Some(celda.estilo) {
                let estilo = celda.estilo;
                if let Some(color) = estilo.terminal_frente {
                    write!(&mut salida, "\x1b[38;5;{}", color as u8).unwrap();
                } else {
                    let Rgb(r, g, b) = estilo.frente;
                    write!(&mut salida, "\x1b[38;2;{r};{g};{b}").unwrap();
                }
                if let Some(color) = estilo.terminal_fondo {
                    write!(&mut salida, ";48;5;{}m", color as u8).unwrap();
                } else if let Some(Rgb(r, g, b)) = estilo.fondo {
                    write!(&mut salida, ";48;2;{r};{g};{b}m").unwrap();
                } else {
                    salida.push_str(";49m");
                }
                anterior = Some(celda.estilo);
            }
            salida.push(celda.glifo);
        }
        salida.push_str("\x1b[0m\n");
    }
    crate::escena::guardar_texto(ruta, &salida)
}
