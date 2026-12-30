use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Style},
    text::Line,
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
};

const GUIA: &[(&str, &str)] = &[
    ("Atajos", "N muestra esta guía. ↑/↓ desplazan el texto."),
    (
        "",
        "F2 nuevo · F3 pinceles · X capas · C color · ? ayuda de un control",
    ),
    (
        "",
        "1–4 ranuras · Espacio coloca · Q/Supr borra",
    ),
    (
        "",
        "Tab/Mayús+Tab selecciona · RePág/AvPág ordenan · Esc cancela o sale",
    ),
    (
        "",
        "Flechas/WASD mueven la pieza o recorren la cuadrícula del pincel.",
    ),
    (
        "",
        "−/+ ancho · [/] alto · T forma · B color o techo · V ventanas",
    ),
    ("", "Ctrl+Z deshace · Ctrl+Mayús+Z rehace"),
    (
        "",
        "Ctrl+A abre · Ctrl+G guarda · Ctrl+E exporta a ANSI · Ctrl+Mayús+E escribe el retrato en un actor .ron",
    ),
    (
        "",
        "F activa el gotero de glifo en los modos con color; con PincelSombra o PincelArrastre no hace nada.",
    ),
    (
        "Objetos y capas",
        "Cada pieza tiene un dibujo base y capas de glifos, color y sombra. Los retoques acompañan a la pieza al moverla o cambiarle el tamaño.",
    ),
    (
        "",
        "Arrastrá las esquinas para ajustar el tamaño. En piezas chicas, usá el botón derecho. Las etiquetas de la cabeza modifican sus rasgos.",
    ),
    (
        "Pinceles",
        "Cian · Puntero selecciona y mueve. Verde · Busto, Cabeza y otros pinceles crean piezas con Espacio. Amarillo · Los pinceles de edición dibujan o retocan.",
    ),
    (
        "",
        "Elegí una ranura y hacé clic en el pincel para asignarlo. En pinceles de retoque, Mayús+clic selecciona una pieza. El botón derecho borra retoques.",
    ),
    (
        "Color",
        "Clic izquierdo elige el color del glifo. Clic derecho elige el fondo. Tab recorre la paleta, los deslizadores RGB y el campo hexadecimal.",
    ),
    (
        "",
        "Espacio cambia el canal cuando el panel tiene el foco. E activa el gotero. Hacé clic en el lienzo para tomar la muestra. R elige Sin fondo.",
    ),
    (
        "Glifos",
        "Unicode y ASCII eligen el carácter. Color elige su tinta. Los glifos rojos son dingbats. Su ancho o apariencia puede variar según la fuente.",
    ),
    (
        "",
        "PincelGlifo retoca la pieza seleccionada. Glifos dibuja en la capa superior del lienzo. PincelArrastre toma los colores del primer clic y los aplica al arrastrar.",
    ),
    (
        "Sombra",
        "Ajustá intensidad y forma en el panel. En modo Fijo, el izquierdo fija la sombra y el derecho la borra. En Incremental, el izquierdo suma y el derecho resta.",
    ),
    (
        "Retratos del juego",
        "Ctrl+A abre actores .ron, proyectos y ANSI. Ctrl+Mayús+E escribe el retrato en un actor .ron: actualiza uno existente o crea su ficha si el archivo no existe. Al actualizar, se conservan la ficha, las expresiones y el parpadeo.",
    ),
    (
        "",
        "Guardá como .ascii.ron para mantener las capas editables. Al abrir un archivo, la vista previa muestra su arte.",
    ),
    (
        "Acerca de",
        "GitHub · @niconosave    Desarrollo asistido por Codex",
    ),
];

pub fn desplazar(inicio: u16, paso: i16) -> u16 {
    inicio
        .saturating_add_signed(paso)
        .min(GUIA.len() as u16 - 1)
}

pub fn dibujar(f: &mut Frame<'_>, inicio: u16, mantener: bool) {
    let pantalla = f.area();
    let ancho = pantalla.width.saturating_sub(2).min(86);
    let alto = pantalla.height.saturating_sub(2).min(36);
    let area = Rect::new(
        pantalla.x + (pantalla.width - ancho) / 2,
        pantalla.y + (pantalla.height - alto) / 2,
        ancho,
        alto,
    );
    if ancho < 4 || alto < 4 {
        return;
    }
    let pie = if mantener {
        " ↑/↓ desplazar · Soltá N para cerrar "
    } else {
        " ↑/↓ desplazar · N o Esc cierra "
    };
    let marco = Block::default()
        .borders(Borders::ALL)
        .title(" Guía del editor ")
        .title_bottom(pie);
    let interior = marco.inner(area);
    f.render_widget(Clear, area);
    f.render_widget(marco, area);
    let mut lineas = Vec::new();
    for &(titulo, texto) in GUIA.iter().skip(usize::from(inicio)) {
        if !titulo.is_empty() {
            if !lineas.is_empty() {
                lineas.push(Line::raw(""));
            }
            lineas.push(Line::styled(titulo, Style::default().fg(Color::LightCyan)));
        }
        lineas.push(Line::raw(texto));
    }
    f.render_widget(Paragraph::new(lineas).wrap(Wrap { trim: true }), interior);
}
