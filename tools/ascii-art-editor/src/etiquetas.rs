use crate::{
    escena::{Limites, Objeto, Techo},
    retrato::{Pincel, Rasgo},
};
use ratatui::layout::Rect;

#[derive(Clone, Copy, Eq, PartialEq)]
pub enum Control {
    Forma,
    Nariz,
    Estirar(Rasgo),
    Mover(Rasgo),
    Bigote,
    Barba,
    Ojos,
    Malla,
}

impl Control {
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Forma => " Forma ",
            Self::Nariz => " Nariz ",
            Self::Estirar(_) => " + ",
            Self::Mover(_) => " ↔ ",
            Self::Bigote => " Bigote ",
            Self::Barba => " Barba ",
            Self::Ojos => " Ojos ",
            Self::Malla => " Malla ",
        }
    }

    pub fn ayuda(self) -> &'static str {
        match self {
            Self::Forma => "Forma. Arrastrá la etiqueta para recorrer las variantes de la pieza.",
            Self::Nariz => "Nariz. Elegí el perfil o quitá la nariz.",
            Self::Bigote => "Bigote. Alterná entre sin bigote, mitad inferior y mitad superior.",
            Self::Barba => "Barba. Elegí la forma de la barba o quitala.",
            Self::Ojos => "Ojos. Cambiá el glifo de la pupila.",
            Self::Malla => "Malla. Poné o quitá la cofia.",
            Self::Estirar(Rasgo::Ojo) => "Mové el ojo dentro de la cara arrastrando este tirador.",
            Self::Estirar(_) => "Arrastrá este tirador para cambiar la forma del rasgo.",
            Self::Mover(_) => "Arrastrá este tirador para mover el rasgo.",
        }
    }

    pub fn variar(self, objeto: &mut Objeto, pasos: i32) {
        match (self, objeto) {
            (Self::Forma, Objeto::Casa(casa)) if pasos.rem_euclid(2) == 1 => {
                casa.techo = match casa.techo {
                    Techo::Plano => Techo::DosAguas,
                    Techo::DosAguas => Techo::Plano,
                };
            }
            (Self::Forma, Objeto::Retrato(pieza)) => pieza.variar_forma(pasos),
            (Self::Nariz, Objeto::Retrato(pieza)) if pieza.pincel == Pincel::Cabeza => {
                pieza.variar_nariz(pasos);
            }
            (Self::Ojos, Objeto::Retrato(pieza)) if pieza.pincel == Pincel::Cabeza => {
                pieza.variar_pupila(pasos);
            }

            (Self::Malla, Objeto::Retrato(pieza)) if pieza.admite_cofia() => {
                pieza.cofia = !pieza.cofia;
            }
            (Self::Bigote, Objeto::Retrato(pieza)) if pieza.pincel == Pincel::Cabeza => {
                pieza.variar_vello(Rasgo::Bigote, pasos);
            }
            (Self::Barba, Objeto::Retrato(pieza)) if pieza.pincel == Pincel::Cabeza => {
                pieza.variar_vello(Rasgo::Barba, pasos);
            }
            _ => {}
        }
    }
}

#[derive(Clone, Copy)]
pub struct Etiqueta {
    pub control: Control,
    pub ancla: Rect,
}

pub const MAX_ETIQUETAS: usize = 12;

pub fn distribuir(
    objeto: &Objeto,
    Limites { x, y, ancho, alto }: Limites,
    espacio: Rect,
    lienzo: Rect,
    origen: (u16, u16),
) -> [Option<Etiqueta>; MAX_ETIQUETAS] {
    if matches!(objeto, Objeto::Retrato(pieza) if pieza.es_arte_importado()) {
        return [None; MAX_ETIQUETAS];
    }
    let region = Rect::new(origen.0, origen.1, lienzo.width, lienzo.height);
    let visible = Rect::new(x, y.max(0) as u16, ancho, alto).intersection(region);
    if visible.is_empty() {
        return [None; MAX_ETIQUETAS];
    }
    let x = visible.x - origen.0 + lienzo.x;
    let y = visible.y - origen.1 + lienzo.y;
    let ancho_etiqueta = Control::Forma.nombre().len() as u16;
    let centro_x = (x + visible.width / 2).saturating_sub(ancho_etiqueta / 2);
    let derecha = x + visible.width + 3;
    let izquierda = x.checked_sub(ancho_etiqueta + 3);
    let abajo = y + visible.height + 1;
    let arriba = y.checked_sub(2);

    let ancho_grupo = Control::Bigote.nombre().len() as u16 + 6;
    let etiqueta = |control: Control, x: u16, y: u16| {
        let ancho = control.nombre().chars().count() as u16;
        Etiqueta {
            control,
            ancla: Rect::new(
                x.clamp(espacio.x, espacio.right() - ancho),
                y.clamp(espacio.y, espacio.bottom() - 1),
                ancho,
                1,
            ),
        }
    };
    let cabe_derecha = derecha + ancho_grupo <= espacio.right();
    let forma = etiqueta(
        Control::Forma,
        centro_x,
        if abajo < espacio.bottom() {
            abajo
        } else {
            arriba.unwrap_or(espacio.y)
        },
    );
    let mut etiquetas = [None; MAX_ETIQUETAS];
    etiquetas[0] = Some(forma);
    if let Objeto::Retrato(pieza) = objeto
        && pieza.tiene_rasgos_editables()
    {
        let medio = y + visible.height / 2;
        let (lado, fila) = if cabe_derecha {
            (derecha, medio)
        } else if let Some(izquierda) = izquierda
            .and_then(|x| x.checked_sub(ancho_grupo - ancho_etiqueta))
            .filter(|&x| x >= espacio.x)
        {
            (izquierda, medio)
        } else {
            (espacio.right() - ancho_grupo, medio)
        };
        let nariz = etiqueta(Control::Nariz, lado, fila);
        let estirar = Some(etiqueta(
            Control::Estirar(Rasgo::Nariz),
            nariz.ancla.right(),
            fila,
        ));
        let mover_nariz = estirar
            .map(|tirador| etiqueta(Control::Mover(Rasgo::Nariz), tirador.ancla.right(), fila));
        let ancho_ojos =
            (Control::Ojos.nombre().len() + Control::Estirar(Rasgo::Ojo).nombre().len()) as u16;
        let lado_ojos = lado.min(espacio.right() - ancho_ojos);
        let grupo_ojos = [
            fila.saturating_sub(2),
            fila + 2,
            fila.saturating_sub(1),
            fila + 1,
        ]
        .into_iter()
        .chain(espacio.y..espacio.bottom())
        .find_map(|y| {
            let ojo = etiqueta(Control::Ojos, lado_ojos, y);
            let tirador = etiqueta(Control::Estirar(Rasgo::Ojo), ojo.ancla.right(), y);
            let grupo = Rect::new(ojo.ancla.x, ojo.ancla.y, ancho_ojos, 1);
            (!grupo.intersects(nariz.ancla)
                && !grupo.intersects(forma.ancla)
                && estirar.is_none_or(|otro| !grupo.intersects(otro.ancla))
                && mover_nariz.is_none_or(|otro| !grupo.intersects(otro.ancla)))
            .then_some((ojo, tirador))
        });
        let (ojos, ajustar_ojo) =
            grupo_ojos.map_or((None, None), |(ojo, tirador)| (Some(ojo), Some(tirador)));
        let malla = if !pieza.admite_cofia() {
            None
        } else {
            let alternativas = [
                fila.saturating_sub(4),
                fila + 4,
                fila + 1,
                fila.saturating_sub(1),
            ]
            .into_iter()
            .map(|y| etiqueta(Control::Malla, lado, y))
            .chain((espacio.y..espacio.bottom()).map(|y| etiqueta(Control::Malla, espacio.x, y)));
            alternativas.into_iter().find(|malla| {
                !malla.ancla.intersects(nariz.ancla)
                    && !malla.ancla.intersects(forma.ancla)
                    && ojos.is_none_or(|ojo| !malla.ancla.intersects(ojo.ancla))
                    && estirar.is_none_or(|tirador| !malla.ancla.intersects(tirador.ancla))
                    && ajustar_ojo.is_none_or(|tirador| !malla.ancla.intersects(tirador.ancla))
                    && mover_nariz.is_none_or(|tirador| !malla.ancla.intersects(tirador.ancla))
            })
        };
        etiquetas[..5].copy_from_slice(&[Some(forma), Some(nariz), estirar, ojos, malla]);
        etiquetas[9] = ajustar_ojo;
        etiquetas[10] = mover_nariz;
        for (indice, control, rasgo, preferida) in [
            (5, Control::Bigote, Rasgo::Bigote, fila + 1),
            (7, Control::Barba, Rasgo::Barba, fila + 3),
        ] {
            let ancho_grupo = (control.nombre().len() + Control::Estirar(rasgo).nombre().len())
                as u16
                + if rasgo == Rasgo::Bigote { 3 } else { 0 };
            let lado = lado.min(espacio.right() - ancho_grupo);
            let disponible = |x, y| {
                let grupo = Rect::new(x, y, ancho_grupo, 1);
                espacio.contains(ratatui::layout::Position::new(x, y))
                    && etiquetas
                        .iter()
                        .flatten()
                        .all(|otra| !grupo.intersects(otra.ancla))
            };
            let filas = std::iter::once(preferida).chain(espacio.y..espacio.bottom());
            let posicion = [lado, espacio.x]
                .into_iter()
                .find_map(|x| filas.clone().find(|&y| disponible(x, y)).map(|y| (x, y)));
            if let Some((x, y)) = posicion {
                let rasgo_etiqueta = etiqueta(control, x, y);
                etiquetas[indice] = Some(rasgo_etiqueta);
                etiquetas[indice + 1] = Some(etiqueta(
                    Control::Estirar(rasgo),
                    rasgo_etiqueta.ancla.right(),
                    y,
                ));
                if rasgo == Rasgo::Bigote {
                    etiquetas[11] = Some(etiqueta(Control::Mover(rasgo), x + ancho_grupo - 3, y));
                }
            }
        }
    }
    etiquetas
}
