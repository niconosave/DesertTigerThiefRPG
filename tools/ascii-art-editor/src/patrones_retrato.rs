use super::{Forma, TIGRE};

// Recortes tomados de los .dur de referencia (principe, bandit, man, zahrim, woman).
// Cada par codifica el tono frontal y el fondo de una celda de Durdraw.

pub const BUSTOS: &[Forma] = &[
    Forma {
        nombre: "Remera",
        glifos: &[
            "                  ",
            "                  ",
            "        ██▒░░     ",
            " ▄▄████████▓▓███  ",
            " ████████████████ ",
            " ████████████████ ",
        ],
        tonos: &[
            b"                                    ",
            b"                                    ",
            b"                e8e8e5e5e5          ",
            b"  28282828282878e8e8e6e5e5782828    ",
            b"  28282828282878787878787878282828  ",
            b"  28282816282828282828282828282828  ",
        ],
    },
    Forma {
        nombre: "Busto de mujer",
        glifos: &[
            "                  ",
            "          █▄▄     ",
            "          ▓░░     ",
            "    ▄██████▓███▄  ",
            "    ██▀███▀▀███▓  ",
            "    ████████████  ",
        ],
        tonos: &[
            b"                                    ",
            b"                    e8j8j8          ",
            b"                    e5e5e5          ",
            b"        384835554848e5e548485528    ",
            b"        484821354848515148484821    ",
            b"        484821484848484848484848    ",
        ],
    },
    Forma {
        nombre: "Cuello de cota de malla",
        glifos: &[
            "       ███        ",
            "       ███        ",
            "       ██████     ",
            " ▄▄█████████████  ",
            " ████████████████ ",
            " ████████████████ ",
        ],
        tonos: &[
            b"              971897                ",
            b"              189718                ",
            b"              971897189718          ",
            b"  282828287897189718971897187828    ",
            b"  28282828787878787878787878782828  ",
            b"  28282828282828282828282828282828  ",
        ],
    },
    Forma {
        nombre: "Busto de Zahrim",
        glifos: &[
            "                    ",
            "                    ",
            "        ▄█████▄     ",
            " ███▀▀▀▀▀▄▀▀▀▀▀████ ",
            "█████████▄▀▀▀▀▀▄████",
            "████████████████████",
        ],
        tonos: &[
            b"                                        ",
            b"                                        ",
            b"                68687868686868          ",
            b"  58d8d8f4f4f4f4f8f6f2f2f2f2f2f8d8d8d8  ",
            b"58d8d8d8d8d8d8d82828f8f8f8f8f82827d8d8d8",
            b"58d8d8d8d8d8d8d8d8272778f8g8282727d8d8d8",
        ],
    },
];

pub const CARAS: &[Forma] = &[
    Forma {
        nombre: "Rostro humano",
        glifos: &[
            "            ",
            "            ",
            "   ▄█████▄  ",
            "   █████▄█  ",
            "   ███████  ",
            "   ▝██████  ",
            "    ██████  ",
        ],
        tonos: &[
            b"                        ",
            b"                        ",
            b"      e8e8e8e8e8e8e8    ",
            b"      e8e8e8e8e8e5e8    ",
            b"      e8e8e8e8e8e8e8    ",
            b"      e8e8e8e8e8e8e8    ",
            b"        e8e8e8e8e8e8    ",
        ],
    },
    TIGRE,
    Forma {
        nombre: "Rostro de mujer",
        glifos: &[
            "            ",
            "            ",
            "    █████▄  ",
            "   ███████  ",
            "   ███████  ",
            "    ██████  ",
            "     ▀▀▀▀▀  ",
        ],
        tonos: &[
            b"                        ",
            b"                        ",
            b"        e8e8e8e8e8e8    ",
            b"      e8e8e8e8e8e8e8    ",
            b"      e8e8e8e8e8e8e8    ",
            b"        e8e8e8e8e8e8    ",
            b"          e8e8e8e8e8    ",
        ],
    },
    Forma {
        nombre: "Cabeza de Zahrim",
        glifos: &[
            "  ▐█▄█       ",
            " ▐██▀▄█▀▄▄▄  ",
            " █▀▄█████▄█▀█",
            "██▄▀█▄███▀███",
            "█▌▀██▀▀▀▀▄██ ",
            "██▄▀▀▀▀▀▀█▄█ ",
        ],
        tonos: &[
            b"    18176718              ",
            b"  1818787716g816161878    ",
            b"  181617178888888816681616",
            b"18161616161717881787g8g888",
            b"181616167816161617178888  ",
            b"181616761616161717881788  ",
        ],
    },
];

pub const PELOS: &[Forma] = &[
    Forma {
        nombre: "Corto suelto",
        glifos: &[
            " ▄▄▄▄▄▄  ",
            "██████▀▄▄",
            "█▀▄▀    ▀",
            "▐▀       ",
            " ▀       ",
            "  ▄      ",
        ],
        tonos: &[
            b"  787878f8f8f8    ",
            b"78f6f6f6f6f6f6f6f8",
            b"78f6f6f6        f8",
            b"78f6              ",
            b"  f6              ",
            b"    f6            ",
        ],
    },
    Forma {
        nombre: "Largo de mujer",
        glifos: &[
            "    ▄▓░░▒▓▓▄ ",
            "   ▄▒░▒▒▓▀ ▓ ",
            "   ▓▓▒▓▀   ▓ ",
            "  ▄▓▒▓▓      ",
            "  ▓▓▒▓▓      ",
            "  ▓▒▓▒▓  ▓▓  ",
            "     ▒▓  ▓▓  ",
            "     ▒▓  ▓▓  ",
        ],
        tonos: &[
            b"        1811111111111118  ",
            b"      18111111111115  11  ",
            b"      1111111115      11  ",
            b"    1811111111            ",
            b"    1111111111            ",
            b"    1111111111    1111    ",
            b"          1111    1111    ",
            b"          1111    1111    ",
        ],
    },
    Forma {
        nombre: "Corto de mujer",
        glifos: &[
            " ▒░█▓░░▒▓▓▄",
            "▓░▓▒░▒▒▓▀ ▓",
            " ▓█▓▒▓▀    ",
            "   ███     ",
            "    █      ",
        ],
        tonos: &[
            b"  11111111111111111118",
            b"111111111111111115  11",
            b"  111111111115        ",
            b"      111111          ",
            b"        11            ",
        ],
    },
];

pub const SOMBREROS: &[Forma] = &[
    Forma {
        nombre: "Turbante",
        glifos: &[
            "  ██████████",
            "▐███████████",
            "▐███████████",
            " █████      ",
        ],
        tonos: &[
            b"    88g8g8g8g8g8g888g888",
            b"88g8g8g8g8g8g8g88898g888",
            b"9888g8g8g888889868688898",
            b"  9888888818            ",
        ],
    },
    Forma {
        nombre: "Corona de Zahrim",
        glifos: &["█▄█▄█▄█"],
        tonos: &[b"78f8f8f8f8f8g8"],
    },
];
