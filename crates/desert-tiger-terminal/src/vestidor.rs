//! La vista de prueba del equipo puesto (contrato 22, §9): los retratos del
//! grupo con cada armadura, casco, escudo y la lanza, para mirar y ajustar
//! sin pasar por un combate. Con ← y → se cambia; con q o Esc se sale.
use std::io::stdout;
use std::time::Duration;

use crossterm::event::{Event, KeyCode, KeyEventKind};
use desert_tiger_app::{Armadura, Casco, EquipoPuesto, PiezaEquipo, VistaMundo};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::widgets::{Block, Paragraph};

use crate::colores::EsquemaColores;
use crate::consulta_paleta::EntradaTerminal;
use crate::recursos::RecursosVisuales;
use crate::{ErrorTerminal, GuardiaTerminal, error_io};

fn pruebas() -> Vec<(&'static str, EquipoPuesto)> {
    use desert_tiger_app::Arma;
    use desert_tiger_app::Escudo;
    let con = |piezas: &[PiezaEquipo]| {
        let mut e = EquipoPuesto::default();
        for p in piezas {
            e.poner(*p);
        }
        e
    };
    let (a, c, e) = (
        PiezaEquipo::Armadura,
        PiezaEquipo::Casco,
        PiezaEquipo::Escudo,
    );
    let lanza = PiezaEquipo::Arma(Arma::Lanza);
    vec![
        ("Sin equipo", con(&[])),
        ("Malla", con(&[a(Armadura::Malla)])),
        ("Gambesón y malla", con(&[a(Armadura::GambesonMalla)])),
        ("Gambesón y escamas", con(&[a(Armadura::GambesonEscamas)])),
        ("Coraza", con(&[a(Armadura::Coraza)])),
        ("Casco abierto", con(&[c(Casco::Abierto)])),
        ("Casco cerrado", con(&[c(Casco::Cerrado)])),
        ("Escudo chico", con(&[e(Escudo::Chico)])),
        ("Escudo mediano", con(&[e(Escudo::Mediano)])),
        ("Escudo grande y lanza", con(&[e(Escudo::Grande), lanza])),
        ("Espada en la mano", con(&[PiezaEquipo::Arma(Arma::Espada)])),
        ("Hacha en la mano", con(&[PiezaEquipo::Arma(Arma::Hacha)])),
        (
            "Maza en la mano y escudo mediano",
            con(&[e(Escudo::Mediano), PiezaEquipo::Arma(Arma::Maza)]),
        ),
        // Las armas a distancia (contrato 23, §13).
        (
            "Arco corto y carcaj en la espalda",
            con(&[
                PiezaEquipo::Distancia(desert_tiger_app::ArmaDistancia::ArcoCorto),
                PiezaEquipo::Arma(Arma::Espada),
            ]),
        ),
        (
            "Jabalinas en la espalda y escudo chico",
            con(&[
                e(Escudo::Chico),
                PiezaEquipo::Distancia(desert_tiger_app::ArmaDistancia::Jabalinas),
            ]),
        ),
        (
            "Arco largo en la mano y su carcaj",
            con(&[
                PiezaEquipo::Distancia(desert_tiger_app::ArmaDistancia::ArcoLargo),
                PiezaEquipo::Arma(Arma::Espada),
            ]),
        ),
        (
            "Lanza y arco largo: el carcaj en la espalda",
            con(&[
                PiezaEquipo::Distancia(desert_tiger_app::ArmaDistancia::ArcoLargo),
                lanza,
            ]),
        ),
        (
            "Al hablar: arco corto, queda en la espalda",
            con(&[
                PiezaEquipo::Distancia(desert_tiger_app::ArmaDistancia::ArcoCorto),
                PiezaEquipo::Arma(Arma::Espada),
            ])
            .al_hablar(),
        ),
        (
            "Caballero: gambesón y malla, casco abierto, escudo mediano",
            con(&[
                a(Armadura::GambesonMalla),
                c(Casco::Abierto),
                e(Escudo::Mediano),
            ]),
        ),
        (
            "Pesado: coraza, casco cerrado, escudo grande y lanza",
            con(&[
                a(Armadura::Coraza),
                c(Casco::Cerrado),
                e(Escudo::Grande),
                lanza,
            ]),
        ),
        (
            "Al hablar: caballero, casco abierto en la mano, sin armas ni escudo",
            con(&[
                a(Armadura::GambesonMalla),
                c(Casco::Abierto),
                e(Escudo::Mediano),
                PiezaEquipo::Arma(Arma::Espada),
            ])
            .al_hablar(),
        ),
        (
            "Al hablar: pesado, casco cerrado en la mano, sin armas ni escudo",
            con(&[
                a(Armadura::Coraza),
                c(Casco::Cerrado),
                e(Escudo::Grande),
                lanza,
            ])
            .al_hablar(),
        ),
        (
            "Escamas, casco cerrado y lanza",
            con(&[a(Armadura::GambesonEscamas), c(Casco::Cerrado), lanza]),
        ),
    ]
}

/// Suma al grupo a los demás personajes con mapa del cuerpo, para verlos.
pub(crate) fn con_todos(
    mut mundo: VistaMundo,
    contenido: &desert_tiger_app::ContenidoValidado,
) -> VistaMundo {
    for (id, _) in contenido.claves_actores() {
        let ya = mundo
            .companeros
            .iter()
            .chain(std::iter::once(&mundo.jugador))
            .any(|a| a.id == id);
        let Some((retrato, colores)) = contenido.retrato_y_colores(id) else {
            continue;
        };
        if ya || retrato.parte_del_cuerpo(0, 0).is_none() && !tiene_partes(&retrato) {
            continue;
        }
        let mut actor = mundo.jugador.clone();
        actor.id = id;
        actor.retrato = retrato;
        actor.colores = colores;
        actor.expresion = None;
        mundo.companeros.push(actor);
    }
    mundo
}

fn tiene_partes(r: &desert_tiger_app::RetratoActor) -> bool {
    let b = r.base();
    (0..b.alto()).any(|y| (0..b.ancho()).any(|x| r.parte_del_cuerpo(x, y).is_some()))
}

pub(crate) fn ejecutar(
    mundo: VistaMundo,
    mut recursos: RecursosVisuales,
    esquema: EsquemaColores,
    fondo_negro: bool,
) -> Result<(), ErrorTerminal> {
    let _guardia = GuardiaTerminal::entrar()?;
    let (mut paleta, mut entrada) = EntradaTerminal::consultar(esquema);
    paleta.forzar_fondo_negro(fondo_negro);
    recursos.paleta = paleta;
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout())).map_err(error_io)?;
    terminal.clear().map_err(error_io)?;
    let pruebas = pruebas();
    let mut actual = 0usize;
    let mut paso = 0usize;
    loop {
        let (nombre, puesto) = pruebas[actual];
        let vestidos: Vec<_> = mundo
            .companeros
            .iter()
            .chain(std::iter::once(&mundo.jugador))
            .map(|a| (a.id, puesto))
            .collect();
        terminal
            .draw(|frame| {
                let area = frame.area();
                frame.render_widget(
                    Block::default().style(Style::reset().bg(recursos.paleta.fondo_pantalla(None))),
                    area,
                );
                let titulo = format!(
                    "Vestidor {}/{}: {nombre}   (← → cambia, q sale)",
                    actual + 1,
                    pruebas.len()
                );
                frame.render_widget(
                    Paragraph::new(Line::from(titulo)),
                    Rect::new(area.x, area.y, area.width, 1),
                );
                let abajo = area.height.min(20);
                let zona = Rect::new(area.x + 2, area.y + 2, area.width.saturating_sub(2), abajo);
                crate::interfaz::dibujar_retratos_dialogo(
                    frame, zona, zona, &mundo, &recursos, paso, false, None, &vestidos,
                );
            })
            .map_err(error_io)?;
        if let Some(Event::Key(tecla)) =
            entrada.leer(Duration::from_millis(250)).map_err(error_io)?
        {
            if tecla.kind != KeyEventKind::Press {
                continue;
            }
            match tecla.code {
                KeyCode::Char('q') | KeyCode::Esc => return Ok(()),
                KeyCode::Right | KeyCode::Char(' ') => actual = (actual + 1) % pruebas.len(),
                KeyCode::Left => actual = (actual + pruebas.len() - 1) % pruebas.len(),
                _ => {}
            }
        } else {
            paso += 1;
        }
    }
}
