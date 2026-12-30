//! Sonidos del combate, sintetizados en el momento: espadas que chocan,
//! cortes, quejidos, cuerpos que caen, pasos y el ruido del equipo. Cada
//! sonido es una suma de voces breves (ruido filtrado, parciales metálicos,
//! golpes graves y una voz con formantes) con su envolvente.
//!
//! Corre en el hilo de audio: las voces viven en un depósito de capacidad fija
//! y nunca se reserva memoria al sonar.

use super::fuentes::Azar;
use super::{PasoCombate, SilabaVoz, SonidoCombate, Timbre};
use std::f32::consts::{PI, TAU};

const VOCES: usize = 192;
/// Hombres cuyos pasos se oyen a la vez.
const CAMINANTES: usize = 6;
const VOLUMEN: f32 = 0.55;

/// Filtro bicuadrático (fórmulas de R. Bristow-Johnson).
#[derive(Clone, Copy, Default)]
struct Filtro {
    b: [f32; 3],
    a: [f32; 2],
    x: [f32; 2],
    y: [f32; 2],
}

#[derive(Clone, Copy)]
enum Clase {
    Banda,
    Bajos,
    Altos,
}

impl Filtro {
    fn nuevo(clase: Clase, hz: f32, q: f32, frecuencia: f32) -> Self {
        let mut f = Self::default();
        f.ajustar(clase, hz, q, frecuencia);
        f
    }
    fn ajustar(&mut self, clase: Clase, hz: f32, q: f32, frecuencia: f32) {
        let w = TAU * hz.clamp(20.0, frecuencia * 0.45) / frecuencia;
        let (s, c) = w.sin_cos();
        let alfa = s / (2.0 * q);
        let a0 = 1.0 + alfa;
        let b = match clase {
            Clase::Banda => [alfa, 0.0, -alfa],
            Clase::Bajos => [(1.0 - c) / 2.0, 1.0 - c, (1.0 - c) / 2.0],
            Clase::Altos => [(1.0 + c) / 2.0, -(1.0 + c), (1.0 + c) / 2.0],
        };
        self.b = b.map(|v| v / a0);
        self.a = [-2.0 * c / a0, (1.0 - alfa) / a0];
    }
    fn procesar(&mut self, x: f32) -> f32 {
        let y = self.b[0] * x + self.b[1] * self.x[0] + self.b[2] * self.x[1]
            - self.a[0] * self.y[0]
            - self.a[1] * self.y[1];
        self.x = [x, self.x[0]];
        self.y = [y, self.y[0]];
        y
    }
}

#[derive(Clone, Copy)]
enum Fuente {
    /// Ruido blanco; con `barrido`, el primer filtro va de una frecuencia a
    /// otra a lo largo de la voz.
    Ruido { barrido: Option<(f32, f32, f32)> },
    /// Parciales inarmónicos que se apagan cada uno a su ritmo: metal.
    Metal {
        fases: [f32; 5],
        pasos: [f32; 5],
        amplitudes: [f32; 5],
        caidas: [f32; 5],
    },
    /// Seno que baja de tono: el golpe sordo de un cuerpo o un escudo.
    Golpe { fase: f32, desde: f32, hasta: f32 },
    /// Impulsos sueltos a intervalos irregulares: granos de arena que crujen
    /// bajo el pie o el cuero que se tensa, según la densidad y el filtro.
    Granos {
        hasta: f32,
        media: f32,
        desorden: f32,
    },
    /// Pulsos de la garganta con aliento, por los formantes de la vocal.
    Garganta {
        fase: f32,
        desde: f32,
        hasta: f32,
        aliento: f32,
        /// 0 en una voz limpia; hacia 1, un gruñido: ciclos desparejos, un
        /// ciclo de cada dos más débil y el temblor rápido del ronquido.
        aspereza: f32,
        impar: bool,
        desvio: f32,
    },
}

/// Forma de la envolvente.
#[derive(Clone, Copy)]
enum Forma {
    /// Ataque breve y caída exponencial.
    Percusion,
    /// Sube y baja suave: un roce, un barrido.
    Campana,
    /// Se sostiene y se apaga al final: una voz.
    Sostenida,
}

#[derive(Clone, Copy)]
struct Voz {
    espera: u32,
    edad: u32,
    duracion: u32,
    amplitud: f32,
    forma: Forma,
    fuente: Fuente,
    filtros: [Filtro; 3],
    ganancias: [f32; 3],
    /// Cuántos filtros en paralelo (formantes) o en serie (el resto).
    usados: usize,
    paralelo: bool,
}

impl Voz {
    fn envolvente(&self) -> f32 {
        let u = self.edad as f32 / self.duracion.max(1) as f32;
        match self.forma {
            Forma::Percusion => {
                let ataque = 0.02;
                if u < ataque {
                    u / ataque
                } else {
                    let v = (u - ataque) / (1.0 - ataque);
                    (-5.0 * v).exp() * (1.0 - v)
                }
            }
            Forma::Campana => (PI * u).sin().powi(2),
            Forma::Sostenida => {
                let subida = (u / 0.08).min(1.0);
                let bajada = ((1.0 - u) / 0.35).min(1.0);
                subida * bajada * bajada
            }
        }
    }

    fn muestra(&mut self, azar: &mut Azar, frecuencia: f32) -> Option<f32> {
        if self.espera > 0 {
            self.espera -= 1;
            return Some(0.0);
        }
        if self.edad >= self.duracion {
            return None;
        }
        let u = self.edad as f32 / self.duracion.max(1) as f32;
        let blanco = |azar: &mut Azar| (azar.unidad() as f32) * 2.0 - 1.0;
        let x = match &mut self.fuente {
            Fuente::Ruido { barrido } => {
                if let Some((desde, hasta, q)) = *barrido
                    && self.edad.is_multiple_of(32)
                {
                    let hz = desde * (hasta / desde).powf(u);
                    self.filtros[0].ajustar(Clase::Banda, hz, q, frecuencia);
                }
                blanco(azar)
            }
            Fuente::Metal {
                fases,
                pasos,
                amplitudes,
                caidas,
            } => {
                let mut suma = 0.0;
                for k in 0..5 {
                    suma += fases[k].sin() * amplitudes[k];
                    fases[k] = (fases[k] + pasos[k]) % TAU;
                    amplitudes[k] *= caidas[k];
                }
                suma
            }
            Fuente::Golpe { fase, desde, hasta } => {
                let hz = *desde * (*hasta / *desde).powf(u);
                *fase = (*fase + TAU * hz / frecuencia) % TAU;
                fase.sin()
            }
            Fuente::Granos {
                hasta,
                media,
                desorden,
            } => {
                *hasta -= 1.0;
                if *hasta > 0.0 {
                    0.0
                } else {
                    *hasta += (*media * (1.0 + blanco(azar) * *desorden)).max(1.0);
                    blanco(azar)
                }
            }
            Fuente::Garganta {
                fase,
                desde,
                hasta,
                aliento,
                aspereza,
                impar,
                desvio,
            } => {
                // Un temblor leve en el tono hace que suene a garganta.
                let t = self.edad as f32 / frecuencia;
                let temblor = 1.0 + 0.015 * (TAU * 5.5 * t).sin();
                let hz = (*desde + (*hasta - *desde) * u) * temblor * *desvio;
                *fase += hz / frecuencia;
                if *fase >= 1.0 {
                    *fase -= 1.0;
                    *impar = !*impar;
                    *desvio = 1.0 + *aspereza * 0.07 * blanco(azar);
                }
                let ciclo = if *impar { 1.0 - *aspereza * 0.55 } else { 1.0 };
                let pulso = (1.0 - 2.0 * *fase) * ciclo;
                let ronquido = 1.0 - *aspereza * 0.5 * (0.5 + 0.5 * (TAU * 27.0 * t).sin());
                (pulso * (1.0 - *aliento) + blanco(azar) * *aliento) * ronquido
            }
        };
        let y = if self.usados == 0 {
            x
        } else if self.paralelo {
            (0..self.usados)
                .map(|k| self.filtros[k].procesar(x) * self.ganancias[k])
                .sum()
        } else {
            (0..self.usados).fold(x, |v, k| self.filtros[k].procesar(v)) * self.ganancias[0]
        };
        let salida = y * self.amplitud * self.envolvente();
        self.edad += 1;
        Some(salida)
    }
}

/// Cómo suena una garganta: los quejidos son los mismos, pero cada pueblo
/// los dice con la suya.
#[derive(Clone, Copy)]
struct Laringe {
    /// Multiplica el tono de la voz.
    tono: f32,
    /// Multiplica los formantes: un tracto más largo los baja.
    formantes: f32,
    /// Ancho de los formantes (menos, más abiertos y roncos).
    q: f32,
    aspereza: f32,
    /// Aire que se suma al de cada quejido.
    aliento: f32,
    /// Multiplica la duración.
    largo: f32,
    /// Multiplica el volumen: lo grave se oye menos.
    fuerza: f32,
}

impl Laringe {
    fn de(timbre: Timbre) -> Self {
        match timbre {
            Timbre::Humano => Self {
                tono: 1.0,
                formantes: 1.0,
                q: 8.0,
                aspereza: 0.0,
                aliento: 0.0,
                largo: 1.0,
                fuerza: 1.0,
            },
            // Cabeza de tigre: garganta grande y grave que gruñe en vez de
            // quejarse.
            Timbre::Tigre => Self {
                tono: 0.55,
                formantes: 0.7,
                q: 5.0,
                aspereza: 0.85,
                aliento: 0.15,
                largo: 1.3,
                fuerza: 1.4,
            },
        }
    }
}

/// Vocales de los quejidos: primeros tres formantes en Hz.
const VOCAL_A: [f32; 3] = [750.0, 1150.0, 2500.0];
const VOCAL_O: [f32; 3] = [500.0, 900.0, 2400.0];
const VOCAL_U: [f32; 3] = [400.0, 850.0, 2300.0];
const VOCAL_NEUTRA: [f32; 3] = [600.0, 1250.0, 2500.0];
/// La boca con los dientes apretados suena a «e».
const VOCAL_E: [f32; 3] = [530.0, 1850.0, 2500.0];

/// Un hombre que camina o corre con su propio compás.
#[derive(Clone, Copy, Default)]
struct Caminante {
    corre: bool,
    hasta: u32,
    periodo: u32,
}

pub(super) struct GeneradorCombate {
    voces: Vec<Voz>,
    azar: Azar,
    frecuencia: f32,
    paso: PasoCombate,
    caminantes: [Caminante; CAMINANTES],
    andando: usize,
}

impl GeneradorCombate {
    pub(super) fn nuevo(frecuencia: u32, semilla: u64) -> Self {
        Self {
            voces: Vec::with_capacity(VOCES),
            azar: Azar(semilla),
            frecuencia: frecuencia as f32,
            paso: PasoCombate::default(),
            caminantes: [Caminante::default(); CAMINANTES],
            andando: 0,
        }
    }

    pub(super) fn en_silencio(&self) -> bool {
        self.voces.is_empty() && self.paso.quieto()
    }

    /// Corta todo de inmediato (cierre).
    pub(super) fn callar(&mut self) {
        self.voces.clear();
        self.pasos(PasoCombate::default());
    }

    /// Uno por cada ficha que se mueve, hasta `CAMINANTES`: los que corren
    /// primero. Cada uno lleva un compás parecido pero no igual al de los
    /// otros, así varios juntos suenan a gente andando y no a un metrónomo.
    /// Quien sigue andando al mismo ritmo conserva su compás.
    pub(super) fn pasos(&mut self, paso: PasoCombate) {
        if paso == self.paso {
            return;
        }
        self.paso = paso;
        let corren = usize::from(paso.corren).min(CAMINANTES);
        let andando = (corren + usize::from(paso.marchan)).min(CAMINANTES);
        for k in 0..andando {
            let corre = k < corren;
            if k < self.andando && self.caminantes[k].corre == corre {
                continue;
            }
            let (corto, largo) = if corre {
                (290.0, 340.0)
            } else {
                (520.0, 620.0)
            };
            let ms = self.azar.rango(corto, largo);
            let fase = self.azar.rango(0.0, ms);
            self.caminantes[k] = Caminante {
                corre,
                hasta: self.ms(fase),
                periodo: self.ms(ms),
            };
        }
        self.andando = andando;
    }

    pub(super) fn siguiente(&mut self) -> f32 {
        for k in 0..self.andando {
            if self.caminantes[k].hasta > 0 {
                self.caminantes[k].hasta -= 1;
                continue;
            }
            self.pisada(0, self.caminantes[k].corre);
            // Ningún paso dura exactamente lo mismo que el anterior.
            let periodo = self.caminantes[k].periodo as f32;
            let desvio = self.azar.rango(0.96, 1.04);
            self.caminantes[k].hasta = (periodo * desvio) as u32;
        }
        let mut suma = 0.0;
        let (azar, frecuencia) = (&mut self.azar, self.frecuencia);
        self.voces
            .retain_mut(|v| match v.muestra(azar, frecuencia) {
                Some(x) => {
                    suma += x;
                    true
                }
                None => false,
            });
        suma * VOLUMEN
    }

    pub(super) fn sonar(&mut self, sonido: SonidoCombate) {
        match sonido {
            SonidoCombate::Habla(s) => self.silaba(s),
            SonidoCombate::Choque => {
                // Dos hojas que se encuentran, con un desfase mínimo.
                let demora = self.azar.rango(0.0, 120.0);
                let demora = self.ms(demora);
                let tono = self.azar.rango(1100.0, 1600.0);
                self.metal(demora, tono, 0.32, 0.9);
                let (segunda, otra) = (demora + self.ms(6.0), tono * self.azar.rango(1.05, 1.12));
                self.metal(segunda, otra, 0.2, 0.6);
                self.ruido(
                    demora,
                    25.0,
                    0.35,
                    Forma::Percusion,
                    &[(Clase::Altos, 3500.0, 0.7)],
                );
            }
            SonidoCombate::Herida(t) => {
                let l = Laringe::de(t);
                self.corte(0);
                let d = self.ms(150.0);
                self.bufido(d, t, 0.3);
                let tono = self.azar.rango(125.0, 165.0);
                self.garganta(d, 280.0, tono, tono * 0.8, 0.15, VOCAL_NEUTRA, 0.5, l);
            }
            SonidoCombate::Caida(t) => {
                let l = Laringe::de(t);
                self.corte(0);
                let d = self.ms(160.0);
                self.bufido(d, t, 0.3);
                let tono = self.azar.rango(150.0, 190.0);
                self.garganta(d, 850.0, tono, tono * 0.6, 0.25, VOCAL_A, 0.45, l);
                self.cuerpo(self.ms(750.0 * l.largo));
            }
            SonidoCombate::Muerte(t) => {
                let l = Laringe::de(t);
                self.corte(0);
                let d = self.ms(160.0);
                let tono = self.azar.rango(115.0, 135.0);
                self.garganta(d, 1400.0, tono, tono * 0.5, 0.5, VOCAL_O, 0.38, l);
                self.cuerpo(self.ms(950.0 * l.largo));
            }
            SonidoCombate::Empuje(t) => {
                let l = Laringe::de(t);
                // Escudo contra escudo, el gruñido y los pies que se arrastran.
                self.golpe(0, 90.0, 130.0, 75.0, 0.6);
                let madera = self.azar.rango(200.0, 260.0);
                self.voz_metal(0, madera, [1.0, 2.3, 3.9, 5.1, 6.7], 0.08, 0.25);
                let tono = self.azar.rango(110.0, 140.0);
                let d = self.ms(20.0);
                self.garganta(d, 170.0, tono, tono * 0.85, 0.3, VOCAL_U, 0.35, l);
                self.ruido(
                    self.ms(40.0),
                    320.0,
                    0.3,
                    Forma::Campana,
                    &[(Clase::Altos, 200.0, 0.7), (Clase::Bajos, 1200.0, 0.7)],
                );
            }
            SonidoCombate::Levanta(t) => {
                let l = Laringe::de(t);
                // El esfuerzo de cargar a alguien y el roce de la ropa.
                let tono = self.azar.rango(100.0, 115.0);
                self.garganta(0, 480.0, tono, tono * 1.35, 0.3, VOCAL_U, 0.35, l);
                self.ruido(
                    self.ms(60.0),
                    550.0,
                    0.12,
                    Forma::Campana,
                    &[(Clase::Banda, 2500.0, 0.8)],
                );
            }
            SonidoCombate::Libera(t) => {
                let l = Laringe::de(t);
                // Tres pasadas de la hoja por la cuerda.
                for k in 0..3 {
                    let d = self.ms(130.0 * k as f32);
                    let (desde, hasta) = if k % 2 == 0 {
                        (1800.0, 3400.0)
                    } else {
                        (3400.0, 1800.0)
                    };
                    let mut sierra = self.voz(
                        d,
                        110.0,
                        0.22,
                        Forma::Campana,
                        Fuente::Ruido {
                            barrido: Some((desde, hasta, 2.0)),
                        },
                    );
                    sierra.filtros[0] = Filtro::nuevo(Clase::Banda, desde, 2.0, self.frecuencia);
                    sierra.usados = 1;
                    self.agregar(sierra);
                }
                // La cuerda que cede.
                let chasquido = self.ms(400.0);
                self.ruido(
                    chasquido,
                    35.0,
                    0.45,
                    Forma::Percusion,
                    &[(Clase::Altos, 1500.0, 0.7)],
                );
                self.golpe(chasquido, 40.0, 220.0, 120.0, 0.3);
                // Y el aire que suelta el que estaba atado.
                let tono = self.azar.rango(115.0, 135.0);
                let d = self.ms(520.0);
                self.garganta(d, 600.0, tono * 1.1, tono * 0.75, 0.6, VOCAL_A, 0.3, l);
            }
            SonidoCombate::Nado => {
                // Una brazada por pulso: el pulso dura lo que una brazada.
                self.brazada(0, 1.3, 1.0);
            }
            SonidoCombate::Salto(t) => {
                self.impulso(t);
                // Cae en suelo firme: el golpe de los pies y el polvo.
                let caida = self.ms(330.0);
                self.golpe(caida, 110.0, 120.0, 60.0, 0.5);
                self.ruido(
                    caida,
                    90.0,
                    0.22,
                    Forma::Percusion,
                    &[(Clase::Banda, 1400.0, 0.7)],
                );
            }
            SonidoCombate::SaltoAlAgua(t) => {
                self.impulso(t);
                // El chapuzón: una brazada más fuerte y larga, con el cuerpo
                // que golpea el agua.
                let caida = self.ms(330.0);
                self.brazada(caida, 1.0, 1.6);
                self.golpe(caida, 140.0, 85.0, 45.0, 0.3);
            }
            SonidoCombate::Trepa(t) => {
                // Sin voz, solo las manos: dos que se agarran a la piedra, una
                // tras otra, con un roce áspero y un golpecito seco. La gente tigre clava las garras:
                // el roce es más agudo y rasga.
                let (roce, q) = match t {
                    Timbre::Tigre => (4200.0, 1.4),
                    Timbre::Humano => (2200.0, 0.9),
                };
                for k in 0..2 {
                    let tarda = 200.0 * k as f32 + self.azar.rango(0.0, 30.0);
                    let d = self.ms(tarda);
                    let hz = roce * self.azar.rango(0.9, 1.1);
                    self.granos(
                        d,
                        130.0,
                        2.5,
                        0.8,
                        0.5,
                        Forma::Campana,
                        &[(Clase::Banda, hz, q)],
                    );
                    self.golpe(d + self.ms(100.0), 30.0, 380.0, 220.0, 0.18);
                }
            }
            SonidoCombate::Oye(t) => {
                let l = Laringe::de(t);
                // Un "¿mm?" bajo, con la boca cerrada, que sube al final.
                let tono = self.azar.rango(105.0, 120.0);
                self.garganta(0, 420.0, tono, tono * 1.4, 0.15, VOCAL_U, 0.22, l);
            }
            SonidoCombate::Alarma(t) => {
                let l = Laringe::de(t);
                // "¡Eh!": un grito que sube y se corta, y el de otro que
                // responde a lo lejos.
                let tono = self.azar.rango(170.0, 200.0);
                self.garganta(0, 380.0, tono, tono * 1.3, 0.35, VOCAL_A, 0.7, l);
                let d = self.ms(450.0);
                self.garganta(d, 520.0, tono * 1.25, tono * 0.9, 0.4, VOCAL_A, 0.45, l);
                let eco = self.ms(900.0);
                let otro = self.azar.rango(140.0, 165.0);
                self.garganta(eco, 450.0, otro, otro * 1.2, 0.4, VOCAL_O, 0.25, l);
            }
            SonidoCombate::Ganzua => {
                // Dos piezas finas de metal que tantean dentro del cerrojo:
                // golpecitos agudos y desparejos, a veces de a dos, con el
                // roce de la punta contra las guardas.
                let mut t = self.azar.rango(0.0, 40.0);
                while t < 950.0 {
                    let d = self.ms(t);
                    let tono = self.azar.rango(3200.0, 6400.0);
                    let vida = self.azar.rango(0.008, 0.025);
                    let amplitud = self.azar.rango(0.15, 0.35);
                    self.voz_metal(d, tono, [1.0, 1.73, 2.41, 3.6, 4.9], vida, amplitud);
                    if self.azar.unidad() < 0.35 {
                        let otra = self.azar.rango(2600.0, 4200.0);
                        let tras = self.azar.rango(12.0, 28.0);
                        let d2 = d + self.ms(tras);
                        self.voz_metal(
                            d2,
                            otra,
                            [1.0, 1.73, 2.41, 3.6, 4.9],
                            0.015,
                            amplitud * 0.7,
                        );
                    }
                    if self.azar.unidad() < 0.25 {
                        let roce = self.azar.rango(4500.0, 7000.0);
                        let largo = self.azar.rango(40.0, 90.0);
                        self.granos(
                            d,
                            largo,
                            1.5,
                            0.8,
                            0.25,
                            Forma::Campana,
                            &[(Clase::Banda, roce, 2.0)],
                        );
                    }
                    t += self.azar.rango(45.0, 140.0);
                }
            }
            SonidoCombate::Esfuerzo(t) => {
                let l = Laringe::de(t);
                // Toma aire por la nariz y lo aguanta, apretando: un «mmmh»
                // grave y tenso que crece, y lo suelta de golpe: «¡hah!».
                self.ruido(
                    0,
                    280.0,
                    0.12,
                    Forma::Campana,
                    &[(Clase::Banda, 1400.0, 0.9)],
                );
                let tono = self.azar.rango(95.0, 110.0);
                let d = self.ms(300.0);
                self.garganta(d, 520.0, tono, tono * 1.25, 0.2, VOCAL_U, 0.32, l);
                self.bufido(self.ms(820.0), t, 0.25);
                let suelta = self.ms(830.0);
                self.garganta(suelta, 220.0, tono * 1.5, tono * 1.1, 0.5, VOCAL_A, 0.45, l);
            }
            SonidoCombate::PuertaAbre => {
                // El pestillo que se suelta y la puerta que gira despacio,
                // con el quejido de las bisagras.
                self.voz_metal(0, 2400.0, [1.0, 2.76, 5.4, 8.9, 13.3], 0.04, 0.3);
                self.golpe(0, 30.0, 400.0, 250.0, 0.2);
                let d = self.ms(120.0);
                let tono = self.azar.rango(550.0, 800.0);
                let (lento, rapido) = (self.azar.rango(9.0, 14.0), self.azar.rango(6.0, 9.0));
                self.granos(
                    d,
                    650.0,
                    lento,
                    0.3,
                    20.0,
                    Forma::Campana,
                    &[(Clase::Banda, tono, 4.0), (Clase::Bajos, 2500.0, 0.7)],
                );
                self.granos(
                    d + self.ms(200.0),
                    400.0,
                    rapido,
                    0.3,
                    12.0,
                    Forma::Campana,
                    &[(Clase::Banda, tono * 1.4, 4.0), (Clase::Bajos, 3000.0, 0.7)],
                );
            }
            SonidoCombate::PuertaRota => {
                // El golpe que la parte: grave, con el crujido seco de la
                // madera que se astilla.
                self.golpe(0, 260.0, 85.0, 38.0, 0.95);
                self.ruido(
                    0,
                    40.0,
                    0.6,
                    Forma::Percusion,
                    &[(Clase::Altos, 1800.0, 0.7)],
                );
                self.ruido(
                    0,
                    300.0,
                    0.45,
                    Forma::Percusion,
                    &[(Clase::Bajos, 900.0, 0.7)],
                );
                self.crujido(self.ms(20.0), 180.0, 0.6);
                // La hoja que da contra el piso y los pedazos que caen y
                // rebotan, cada uno con su tono de madera.
                let piso = self.azar.rango(320.0, 420.0);
                let piso = self.ms(piso);
                self.golpe(piso, 180.0, 70.0, 40.0, 0.6);
                self.ruido(
                    piso,
                    220.0,
                    0.25,
                    Forma::Percusion,
                    &[(Clase::Bajos, 600.0, 0.7)],
                );
                for _ in 0..6 {
                    let d = self.azar.rango(150.0, 1000.0);
                    let d = self.ms(d);
                    let tono = self.azar.rango(260.0, 620.0);
                    let amplitud = self.azar.rango(0.08, 0.22);
                    self.voz_metal(d, tono, [1.0, 2.3, 3.9, 5.1, 6.7], 0.07, amplitud);
                    self.golpe(d, 35.0, tono * 0.4, tono * 0.25, amplitud);
                }
            }
            SonidoCombate::GolpeSordo => {
                // Un solo golpe fuerte y grave, y la puerta que retumba.
                self.golpe(0, 280.0, 75.0, 36.0, 1.0);
                self.ruido(
                    0,
                    320.0,
                    0.4,
                    Forma::Percusion,
                    &[(Clase::Bajos, 450.0, 0.7)],
                );
                let madera = self.azar.rango(130.0, 170.0);
                self.voz_metal(0, madera, [1.0, 2.3, 3.9, 5.1, 6.7], 0.3, 0.22);
            }
            SonidoCombate::Acometida => {
                // El cuero se tensa al arrancar y la tropa sale a la carrera:
                // los pasos se apuran y cada uno sacude el equipo.
                for _ in 0..3 {
                    let d = self.azar.rango(0.0, 180.0);
                    let largo = self.azar.rango(180.0, 320.0);
                    self.crujido(self.ms(d), largo, 0.5);
                }
                let mut t = 150.0;
                for k in 0..12 {
                    self.pisada(self.ms(t), true);
                    let apuro = 230.0 - 13.0 * k as f32;
                    t += apuro * self.azar.rango(0.6, 1.1);
                }
            }
        }
    }

    fn ms(&self, ms: f32) -> u32 {
        (ms.max(0.0) * self.frecuencia / 1000.0) as u32
    }

    fn agregar(&mut self, voz: Voz) {
        if self.voces.len() < VOCES {
            self.voces.push(voz);
        }
    }

    fn voz(&self, espera: u32, ms: f32, amplitud: f32, forma: Forma, fuente: Fuente) -> Voz {
        Voz {
            espera,
            edad: 0,
            duracion: self.ms(ms).max(1),
            amplitud,
            forma,
            fuente,
            filtros: [Filtro::default(); 3],
            ganancias: [1.0; 3],
            usados: 0,
            paralelo: false,
        }
    }

    /// Ruido por filtros en serie.
    fn ruido(
        &mut self,
        espera: u32,
        ms: f32,
        amplitud: f32,
        forma: Forma,
        filtros: &[(Clase, f32, f32)],
    ) {
        let mut v = self.voz(espera, ms, amplitud, forma, Fuente::Ruido { barrido: None });
        for (k, &(clase, hz, q)) in filtros.iter().take(3).enumerate() {
            v.filtros[k] = Filtro::nuevo(clase, hz, q, self.frecuencia);
        }
        v.usados = filtros.len().min(3);
        // El pasabanda de Bristow-Johnson tiene ganancia uno en el centro.
        self.agregar(v);
    }

    /// Hoja de metal: parciales inarmónicos de una barra libre.
    fn metal(&mut self, espera: u32, tono: f32, amplitud: f32, segundos: f32) {
        let ms = segundos * 1000.0;
        let parciales = [1.0, 2.76, 5.40, 8.93, 13.34];
        let mut caidas = [0.0; 5];
        let mut pasos = [0.0; 5];
        let mut fases = [0.0; 5];
        for k in 0..5 {
            let vida = segundos / (1.0 + k as f32 * 0.9);
            caidas[k] = (-6.9 / (vida * self.frecuencia)).exp();
            pasos[k] = TAU * tono * parciales[k] / self.frecuencia;
            fases[k] = self.azar.rango(0.0, TAU);
        }
        let v = self.voz(
            espera,
            ms,
            amplitud,
            Forma::Percusion,
            Fuente::Metal {
                fases,
                pasos,
                amplitudes: [1.0, 0.6, 0.45, 0.3, 0.2],
                caidas,
            },
        );
        self.agregar(v);
    }

    /// Metal pequeño o madera: parciales dados, vida corta.
    fn voz_metal(
        &mut self,
        espera: u32,
        tono: f32,
        parciales: [f32; 5],
        segundos: f32,
        amplitud: f32,
    ) {
        let mut caidas = [0.0; 5];
        let mut pasos = [0.0; 5];
        for k in 0..5 {
            let vida = segundos / (1.0 + k as f32 * 0.6);
            caidas[k] = (-6.9 / (vida * self.frecuencia)).exp();
            pasos[k] = TAU * tono * parciales[k] / self.frecuencia;
        }
        let v = self.voz(
            espera,
            segundos * 1000.0,
            amplitud,
            Forma::Percusion,
            Fuente::Metal {
                fases: [0.0; 5],
                pasos,
                amplitudes: [1.0, 0.5, 0.35, 0.2, 0.1],
                caidas,
            },
        );
        self.agregar(v);
    }

    fn golpe(&mut self, espera: u32, ms: f32, desde: f32, hasta: f32, amplitud: f32) {
        let v = self.voz(
            espera,
            ms,
            amplitud,
            Forma::Percusion,
            Fuente::Golpe {
                fase: 0.0,
                desde,
                hasta,
            },
        );
        self.agregar(v);
    }

    #[allow(clippy::too_many_arguments)]
    fn garganta(
        &mut self,
        espera: u32,
        ms: f32,
        desde: f32,
        hasta: f32,
        aliento: f32,
        vocal: [f32; 3],
        amplitud: f32,
        l: Laringe,
    ) {
        let mut v = self.voz(
            espera,
            ms * l.largo,
            amplitud * l.fuerza,
            Forma::Sostenida,
            Fuente::Garganta {
                fase: 0.0,
                desde: desde * l.tono,
                hasta: hasta * l.tono,
                aliento: (aliento + l.aliento).min(0.9),
                aspereza: l.aspereza,
                impar: false,
                desvio: 1.0,
            },
        );
        v.filtros =
            vocal.map(|hz| Filtro::nuevo(Clase::Banda, hz * l.formantes, l.q, self.frecuencia));
        // Los formantes angostos dejan pasar poca energía: se compensa.
        v.ganancias = [3.0, 1.8, 0.75];
        v.usados = 3;
        v.paralelo = true;
        self.agregar(v);
    }

    /// Un «bla» corto con la voz del que habla (PLAN-2026-104): la voz de
    /// base da el tono y la garganta; la variación propia la corre un poco.
    fn silaba(&mut self, s: SilabaVoz) {
        use desert_tiger_app::{FormaBoca, VozBase as V};
        // Tono en Hz, formantes, aspereza (gruñido) y aliento.
        let (tono, formantes, aspereza, aliento) = match s.voz.base {
            V::HombreGrave => (100.0, 0.92, 0.1, 0.1),
            V::HombreMedio => (125.0, 1.0, 0.0, 0.1),
            V::HombreAgudo => (160.0, 1.05, 0.0, 0.1),
            V::MujerGrave => (185.0, 1.12, 0.0, 0.2),
            V::MujerAguda => (235.0, 1.18, 0.0, 0.2),
            V::TigreGrave => (80.0, 0.75, 0.6, 0.15),
            V::TigreRonco => (95.0, 0.8, 0.85, 0.25),
            V::TigresaGrave => (150.0, 0.9, 0.45, 0.2),
            V::TigresaAguda => (190.0, 0.98, 0.35, 0.2),
            V::Ogro => (65.0, 0.65, 0.6, 0.1),
            V::Nino => (280.0, 1.25, 0.0, 0.15),
        };
        // Hasta un 12 % de tono y un 6 % de formantes, según el personaje.
        let v = s.voz.variacion;
        let corrimiento = |bits: u8| f32::from(bits) / 15.0 * 2.0 - 1.0;
        let grito = if s.grita { 1.25 } else { 1.0 };
        // Lo grave se oye menos: se compensa.
        let fuerza = grito * (125.0_f32 / tono).sqrt().max(1.0);
        let tono = tono * (1.0 + 0.12 * corrimiento(v & 0x0f)) * grito;
        let l = Laringe {
            tono: 1.0,
            formantes: formantes * (1.0 + 0.06 * corrimiento(v >> 4)),
            q: 6.0,
            aspereza,
            aliento,
            largo: 1.0,
            fuerza,
        };
        let vocal = match s.forma {
            FormaBoca::Abierta => VOCAL_A,
            FormaBoca::Dientes => VOCAL_E,
            FormaBoca::U => VOCAL_U,
        };
        let desde = tono * self.azar.rango(0.94, 1.08);
        let hasta = desde * self.azar.rango(0.9, 1.05);
        let ms = self.azar.rango(60.0, 85.0);
        self.garganta(0, ms, desde, hasta, 0.0, vocal, 0.5, l);
    }

    /// El aire que sale entre los colmillos antes del gruñido; la gente sin
    /// colmillos no bufa.
    fn bufido(&mut self, espera: u32, timbre: Timbre, amplitud: f32) {
        if timbre != Timbre::Tigre {
            return;
        }
        let tono = self.azar.rango(2200.0, 3200.0);
        self.ruido(
            espera.saturating_sub(self.ms(60.0)),
            160.0,
            amplitud,
            Forma::Campana,
            &[(Clase::Banda, tono, 0.8)],
        );
    }

    /// Hoja que corta el aire y da en la carne.
    fn corte(&mut self, espera: u32) {
        let mut silbido = self.voz(
            espera,
            140.0,
            0.45,
            Forma::Campana,
            Fuente::Ruido {
                barrido: Some((3200.0, 700.0, 1.5)),
            },
        );
        silbido.filtros[0] = Filtro::nuevo(Clase::Banda, 3200.0, 1.5, self.frecuencia);
        silbido.usados = 1;
        self.agregar(silbido);
        let impacto = espera + self.ms(110.0);
        self.ruido(
            impacto,
            70.0,
            0.55,
            Forma::Percusion,
            &[(Clase::Bajos, 900.0, 0.7)],
        );
        self.golpe(impacto, 90.0, 140.0, 60.0, 0.6);
    }

    /// Un cuerpo que cae: golpe grave y el polvo que se levanta.
    fn cuerpo(&mut self, espera: u32) {
        self.golpe(espera, 200.0, 90.0, 45.0, 0.7);
        self.ruido(
            espera,
            260.0,
            0.25,
            Forma::Percusion,
            &[(Clase::Bajos, 500.0, 0.7)],
        );
    }

    /// Una brazada, imitando una grabación de referencia: casi sin graves,
    /// fuerte en los medios (500 a 2000 Hz); crece durante la mayor parte
    /// del pulso, como una ola chica, y al llegar arriba cae rápido y deja
    /// una cola larga y despareja. Por dentro es despareja: muchos pedacitos de ruido, cada
    /// uno con su tono y su volumen, que le dan lo áspero y lo líquido.
    fn brazada(&mut self, espera: u32, fuerza: f32, largo: f32) {
        let subida = 230.0 * largo;
        // El agua que el brazo va empujando, cada vez más fuerte.
        let mut t = 0.0;
        while t < subida {
            let crece = t / subida;
            let amplitud =
                fuerza * 0.7 * (0.05 + 0.95 * crece * crece * crece) * self.azar.rango(0.5, 1.0);
            let largo_pedazo = self.azar.rango(25.0, 55.0);
            let tono = self.azar.rango(500.0, 1500.0);
            let d = espera + self.ms(t);
            self.ruido(
                d,
                largo_pedazo,
                amplitud,
                Forma::Campana,
                &[(Clase::Banda, tono, 1.6), (Clase::Bajos, 2500.0, 0.7)],
            );
            t += self.azar.rango(10.0, 22.0);
        }
        // Arriba: el brazo sale y el agua cae.
        let pico = espera + self.ms(subida);
        self.ruido(
            pico,
            120.0 * largo,
            fuerza * 0.45,
            Forma::Percusion,
            &[(Clase::Altos, 450.0, 0.7), (Clase::Bajos, 1600.0, 0.7)],
        );
        // El agua sigue moviéndose: una cola larga que baja despareja, con
        // repuntes. En la referencia está 8 dB abajo a los 75 ms, unos 20 a
        // los 150, unos 29 a los 300, y queda un rumor a unos 35 dB hasta la
        // brazada siguiente.
        let cola = 650.0 * largo;
        let mut t = 20.0;
        while t < cola {
            let mut db = -33.0 * (1.0 - (-t / (170.0 * largo)).exp()) + self.azar.rango(-6.0, 3.0);
            if self.azar.rango(0.0, 1.0) < 0.15 {
                db += 8.0;
            }
            // Un repunte nunca supera a la brazada misma.
            let amplitud = fuerza * 0.6 * 10f32.powf(db.min(-4.0) / 20.0);
            let largo_pedazo = self.azar.rango(40.0, 90.0);
            let tono = self.azar.rango(600.0, 2000.0);
            let d = pico + self.ms(t);
            self.ruido(
                d,
                largo_pedazo,
                amplitud,
                Forma::Campana,
                &[(Clase::Banda, tono, 1.6), (Clase::Bajos, 3000.0, 0.7)],
            );
            t += self.azar.rango(25.0, 45.0);
        }
    }

    /// El arranque de un salto: los pies que empujan, el aire que corta
    /// quien vuela (un «fiuu» que sube y baja) y el «¡epa!» del esfuerzo.
    fn impulso(&mut self, t: Timbre) {
        let l = Laringe::de(t);
        self.golpe(0, 60.0, 150.0, 90.0, 0.3);
        for (k, (desde, hasta)) in [(700.0, 1900.0), (1900.0, 800.0)].into_iter().enumerate() {
            let d = self.ms(40.0 + 140.0 * k as f32);
            let mut aire = self.voz(
                d,
                150.0,
                0.2,
                Forma::Campana,
                Fuente::Ruido {
                    barrido: Some((desde, hasta, 1.5)),
                },
            );
            aire.filtros[0] = Filtro::nuevo(Clase::Banda, desde, 1.5, self.frecuencia);
            aire.usados = 1;
            self.agregar(aire);
        }
        self.bufido(self.ms(30.0), t, 0.2);
        let tono = self.azar.rango(105.0, 125.0);
        self.garganta(
            self.ms(20.0),
            260.0,
            tono,
            tono * 1.15,
            0.45,
            VOCAL_U,
            0.26,
            l,
        );
    }

    /// Impulsos sueltos por filtros en serie.
    #[allow(clippy::too_many_arguments)]
    fn granos(
        &mut self,
        espera: u32,
        ms: f32,
        cada_ms: f32,
        desorden: f32,
        amplitud: f32,
        forma: Forma,
        filtros: &[(Clase, f32, f32)],
    ) {
        let media = cada_ms * self.frecuencia / 1000.0;
        let fuente = Fuente::Granos {
            hasta: self.azar.rango(0.0, media.max(1.0)),
            media,
            desorden,
        };
        let mut v = self.voz(espera, ms, amplitud, forma, fuente);
        for (k, &(clase, hz, q)) in filtros.iter().take(3).enumerate() {
            v.filtros[k] = Filtro::nuevo(clase, hz, q, self.frecuencia);
        }
        v.usados = filtros.len().min(3);
        self.agregar(v);
    }

    /// Un pie en la arena: el talón la hunde, la planta la hace crujir al
    /// rodar y el peso suena sordo. Corriendo, el golpe sacude el equipo.
    fn pisada(&mut self, espera: u32, carrera: bool) {
        let fuerza = if carrera {
            self.azar.rango(0.8, 1.0)
        } else {
            self.azar.rango(0.45, 0.6)
        };
        let (talon, rodar, planta) = if carrera {
            (45.0, 20.0, 70.0)
        } else {
            (60.0, 45.0, 120.0)
        };
        self.granos(
            espera,
            talon,
            0.12,
            1.0,
            fuerza * 1.6,
            Forma::Percusion,
            &[(Clase::Altos, 300.0, 0.7), (Clase::Bajos, 3200.0, 0.7)],
        );
        let tono = self.azar.rango(1400.0, 2400.0);
        self.granos(
            espera + self.ms(rodar),
            planta,
            0.45,
            1.0,
            fuerza * 1.2,
            Forma::Campana,
            &[(Clase::Banda, tono, 0.9)],
        );
        self.golpe(espera, 45.0, 75.0, 45.0, fuerza * 0.35);
        if carrera && self.azar.unidad() < 0.6 {
            let d = self.azar.rango(8.0, 35.0);
            self.equipo(espera + self.ms(d), fuerza);
        }
    }

    /// Hebillas, anillas y vainas que rebotan juntas después del golpe.
    fn equipo(&mut self, espera: u32, fuerza: f32) {
        let golpes = 2 + (self.azar.unidad() * 3.0) as usize;
        for _ in 0..golpes {
            let d = self.azar.rango(0.0, 45.0);
            let d = espera + self.ms(d);
            let tono = self.azar.rango(2800.0, 6000.0);
            let vida = self.azar.rango(0.012, 0.03);
            let amplitud = fuerza * self.azar.rango(0.05, 0.11);
            self.voz_metal(d, tono, [1.0, 1.73, 2.41, 3.6, 4.9], vida, amplitud);
        }
    }

    /// Cuero que se tensa: frote a tirones, más lento que la arena.
    fn crujido(&mut self, espera: u32, ms: f32, amplitud: f32) {
        let cada = self.azar.rango(6.0, 11.0);
        let tono = self.azar.rango(500.0, 900.0);
        self.granos(
            espera,
            ms,
            cada,
            0.35,
            // Un impulso solo apenas excita el filtro angosto: se compensa.
            amplitud * 80.0,
            Forma::Campana,
            &[(Clase::Banda, tono, 3.0), (Clase::Bajos, 2500.0, 0.7)],
        );
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    const TODOS: [SonidoCombate; 33] = [
        SonidoCombate::Habla(SilabaVoz {
            voz: desert_tiger_app::VozActor {
                base: desert_tiger_app::VozBase::HombreMedio,
                variacion: 0,
            },
            forma: desert_tiger_app::FormaBoca::Abierta,
            grita: false,
        }),
        SonidoCombate::Habla(SilabaVoz {
            voz: desert_tiger_app::VozActor {
                base: desert_tiger_app::VozBase::TigreRonco,
                variacion: 0xff,
            },
            forma: desert_tiger_app::FormaBoca::U,
            grita: true,
        }),
        SonidoCombate::Ganzua,
        SonidoCombate::Esfuerzo(Timbre::Humano),
        SonidoCombate::Esfuerzo(Timbre::Tigre),
        SonidoCombate::PuertaAbre,
        SonidoCombate::PuertaRota,
        SonidoCombate::GolpeSordo,
        SonidoCombate::Oye(Timbre::Humano),
        SonidoCombate::Oye(Timbre::Tigre),
        SonidoCombate::Alarma(Timbre::Humano),
        SonidoCombate::Alarma(Timbre::Tigre),
        SonidoCombate::Choque,
        SonidoCombate::Herida(Timbre::Humano),
        SonidoCombate::Caida(Timbre::Humano),
        SonidoCombate::Muerte(Timbre::Humano),
        SonidoCombate::Empuje(Timbre::Humano),
        SonidoCombate::Levanta(Timbre::Humano),
        SonidoCombate::Herida(Timbre::Tigre),
        SonidoCombate::Caida(Timbre::Tigre),
        SonidoCombate::Muerte(Timbre::Tigre),
        SonidoCombate::Empuje(Timbre::Tigre),
        SonidoCombate::Levanta(Timbre::Tigre),
        SonidoCombate::Libera(Timbre::Humano),
        SonidoCombate::Libera(Timbre::Tigre),
        SonidoCombate::Acometida,
        SonidoCombate::Nado,
        SonidoCombate::Salto(Timbre::Humano),
        SonidoCombate::Salto(Timbre::Tigre),
        SonidoCombate::SaltoAlAgua(Timbre::Humano),
        SonidoCombate::SaltoAlAgua(Timbre::Tigre),
        SonidoCombate::Trepa(Timbre::Humano),
        SonidoCombate::Trepa(Timbre::Tigre),
    ];

    fn energia(g: &mut GeneradorCombate, muestras: usize) -> f64 {
        (0..muestras)
            .map(|_| {
                let x = g.siguiente();
                assert!(x.is_finite() && x.abs() < 4.0, "{x}");
                f64::from(x).powi(2)
            })
            .sum()
    }

    #[test]
    fn cada_sonido_suena_acotado_y_termina() {
        for frecuencia in [8000, 44100, 48000] {
            for s in TODOS {
                let mut g = GeneradorCombate::nuevo(frecuencia, 7);
                g.sonar(s);
                assert!(
                    energia(&mut g, frecuencia as usize * 3) > 1e-3,
                    "{s:?} mudo"
                );
                assert!(g.en_silencio(), "{s:?} no termina");
            }
        }
    }

    #[test]
    fn los_pasos_suenan_mientras_se_marcha_y_callan_al_parar() {
        let mut g = GeneradorCombate::nuevo(48000, 3);
        let andar = |marchan, corren| PasoCombate { marchan, corren };
        g.pasos(andar(1, 0));
        let uno = energia(&mut g, 48000);
        g.pasos(andar(4, 0));
        let marcha = energia(&mut g, 48000);
        g.pasos(andar(0, 4));
        let carrera = energia(&mut g, 48000);
        assert!(uno > 1e-4 && marcha > uno && carrera > marcha);
        g.pasos(andar(0, 0));
        energia(&mut g, 48000);
        assert!(g.en_silencio());
    }

    /// Graba cada sonido en un WAV para escucharlo aparte:
    /// `DT_SONIDOS=carpeta cargo test -p desert-tiger-terminal grabar_sonidos_de_combate -- --ignored`
    #[test]
    #[ignore = "herramienta: escribe archivos de sonido"]
    fn grabar_sonidos_de_combate() {
        let carpeta = std::env::var("DT_SONIDOS")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|_| std::env::temp_dir().join("dt-sonidos-combate"));
        std::fs::create_dir_all(&carpeta).unwrap();
        let frecuencia = 48000;
        let mut tomas: Vec<(String, Vec<f32>)> = vec![];
        for s in TODOS {
            let mut g = GeneradorCombate::nuevo(frecuencia, 11);
            // Tres veces, para oír la variación.
            let mut m = vec![];
            for _ in 0..3 {
                g.sonar(s);
                m.extend((0..frecuencia as usize * 2).map(|_| g.siguiente()));
            }
            let nombre = format!("{s:?}")
                .to_lowercase()
                .replace('(', "-")
                .replace(')', "");
            tomas.push((nombre, m));
        }
        for (nombre, marchan, corren) in [
            ("uno-camina", 1, 0),
            ("uno-corre", 0, 1),
            ("marcha", 4, 0),
            ("carrera", 0, 6),
        ] {
            let mut g = GeneradorCombate::nuevo(frecuencia, 5);
            g.pasos(PasoCombate { marchan, corren });
            let m = (0..frecuencia as usize * 4)
                .map(|_| g.siguiente())
                .collect();
            tomas.push((format!("pasos-{nombre}"), m));
        }
        for (nombre, m) in tomas {
            escribir_wav(&carpeta, &nombre, frecuencia, m);
        }
    }

    fn escribir_wav(carpeta: &std::path::Path, nombre: &str, frecuencia: u32, m: Vec<f32>) {
        let mut wav = vec![];
        let datos = (m.len() * 2) as u32;
        wav.extend(b"RIFF");
        wav.extend((36 + datos).to_le_bytes());
        wav.extend(b"WAVEfmt ");
        wav.extend(16u32.to_le_bytes());
        wav.extend(1u16.to_le_bytes());
        wav.extend(1u16.to_le_bytes());
        wav.extend(frecuencia.to_le_bytes());
        wav.extend((frecuencia * 2).to_le_bytes());
        wav.extend(2u16.to_le_bytes());
        wav.extend(16u16.to_le_bytes());
        wav.extend(b"data");
        wav.extend(datos.to_le_bytes());
        for x in m {
            let x = 0.8 * (x / 0.8).tanh();
            wav.extend(((x * 32767.0) as i16).to_le_bytes());
        }
        let archivo = carpeta.join(format!("{nombre}.wav"));
        std::fs::write(&archivo, wav).unwrap();
        println!("{}", archivo.display());
    }

    /// Graba una frase con cada voz de base, con dos variaciones, para
    /// escucharlas aparte (PLAN-2026-104):
    /// `DT_SONIDOS=carpeta cargo test -p desert-tiger-terminal grabar_voces -- --ignored`
    #[test]
    #[ignore = "herramienta: escribe archivos de sonido"]
    fn grabar_voces() {
        let carpeta = std::env::var("DT_SONIDOS")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|_| std::env::temp_dir().join("dt-voces"));
        std::fs::create_dir_all(&carpeta).unwrap();
        let frecuencia = 48000;
        let frase = "Esto no me gusta nada. ¡Vamos ahora!";
        for (clave, base) in desert_tiger_app::VozBase::TODAS {
            for variacion in [0x00, 0xff] {
                let mut g = GeneradorCombate::nuevo(frecuencia, 3);
                let mut m = vec![];
                let mut ms = 0;
                while ms < crate::boca::duracion_ms(frase) + 500 {
                    if let Some(forma) = crate::boca::forma_boca(frase, ms, 1) {
                        g.sonar(SonidoCombate::Habla(SilabaVoz {
                            voz: desert_tiger_app::VozActor { base, variacion },
                            forma,
                            grita: false,
                        }));
                    }
                    m.extend((0..frecuencia as usize / 10).map(|_| g.siguiente()));
                    ms += 100;
                }
                escribir_wav(&carpeta, &format!("voz-{clave}-{variacion}"), frecuencia, m);
            }
        }
    }

    #[test]
    fn muchos_sonidos_juntos_no_reservan_mas_voces() {
        let mut g = GeneradorCombate::nuevo(48000, 1);
        for _ in 0..20 {
            for s in TODOS {
                g.sonar(s);
            }
        }
        assert_eq!(g.voces.capacity(), VOCES);
        assert!(g.voces.len() <= VOCES);
        // Un montón así satura (nunca pasa en juego): solo se pide que no
        // se rompa.
        for _ in 0..48000 * 3 {
            assert!(g.siguiente().is_finite());
        }
        assert!(g.en_silencio());
    }
}
