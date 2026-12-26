# Combate en capas: contrato técnico

| Campo | Valor |
|---|---|
| Estado | Propuesta; pendiente de revisión externa y del visto bueno del usuario |
| Versión | 0.2 |
| Fecha | 2026-12-16 |
| Diseño | [Combate en capas](../../diseno/combate-refactor-en-capas.md) |
| Modifica | [Contrato 12](./12-base-espacial-y-planes-encuentros.md) (consultas espaciales y conocimiento), [Contrato 13](./13-combate-comportamientos-peligro-y-temple.md) (mapa de peligro y evaluador) y [Contrato 15](./15-generacion-de-escenarios-por-tipo.md), 4.6 (el análisis pasa a alimentar el contexto) |
| Plan | PLAN-2026-084, a escribir después de aprobar este contrato |

## 1. Propósito y alcance

Este contrato traduce a Rust el [diseño en
capas](../../diseno/combate-refactor-en-capas.md). Fija los módulos, los tipos,
la API, los invariantes, la verificación de equivalencia y los puntos de
control de cada etapa. No contiene pasos de implementación: van en el
PLAN-2026-084, que se escribe después de aprobar este contrato.

**Incluye:**

- el índice por casilla del mundo y la separación entre estructura y estado
  (capa 1);
- el trait `Terreno` como única fuente de las reglas de movimiento, con dos
  implementaciones: el mundo real y la perspectiva de una mente;
- el grafo de pasos tipados (capa 3, nivel de casillas);
- las mentes y perspectivas que reemplazan a `escena_conocida_por` y a
  `ContextoNavegacion` (capa 4);
- la pizarra del pulso, compartida con la app (capa 5);
- el pulso por fases y las piezas por acción (capa 2);
- el contexto táctico como objetos que se citan entre sí (red de lugares,
  umbrales, campos de distancia, pasos angostos con sus lados y rutas de
  huida, calendario de vigilancia) y la corrección de la puerta (capa 3,
  etapa 5);
- las herramientas de verificación: perfil, huellas, equivalencia y
  escenarios de capacidad.

**Excluye**, con su punto de extensión en la sección 11:

- las mecánicas nuevas (saltar, trepar, nadar, disparar, armaduras, armas y
  técnicas);
- la migración de `Ficha::aliado: bool` a `Bando` (opcional, sección 12);
- el director dramático;
- cambios de contenido (Lua o RON): ninguna etapa los necesita;
- la terminal, salvo adaptar llamadas si cambia una firma pública.

## 2. Estado actual

Las rutas son relativas a `crates/desert-tiger-core/src/encuentros/`, salvo
que se indique otra cosa. Las mediciones son en release, con la gente real de
la misión, en «Calles, barrio ordenado, sin agua» (48 × 59 × 16 = 45.312
casillas, 23 fichas, 298 elementos, 114 conexiones y 42 espacios).

### 2.1 Consultas que recorren listas

| Consulta | Dónde | Recorre | Medido |
|---|---|---|---|
| `obstaculo_en` | `espacio.rs:183` | todos los elementos | junto con `puerta_cerrada_en`, unas 870.000 consultas por pulso sin filtro |
| `puerta_cerrada_en` | `espacio.rs:167` | todos los elementos | ídem |
| `espacio_en` | `mod.rs:960` | todos los espacios | unas 127.000 llamadas por pulso |
| `vecinos` | `espacio.rs:243` (bucle de conexiones en la línea 265) | todas las conexiones y sus recorridos | unas 28.800 llamadas por pulso |
| `conexion_abierta` | `mod.rs:983` | todos los elementos | — |
| `ficha(id)` | `mod.rs:1068` | todas las fichas | — |

Una sola llamada a `vecinos` recorre la lista de elementos hasta 40 veces: por
cada una de las 8 vecinas, `obstaculo_en_perfil` (dos `obstaculo_en`), y por
cada diagonal, `contacto` revisa dos esquinas con `obstaculo_en_perfil` y
`puerta_cerrada_en`.

Pulso medido: 252 a 304 ms (máximo, 557 a 663). Generación: 767 a 846 ms. Con
un filtro que saltea las columnas sin elementos (solo en una copia de
medición), 111 ms y 281 ms, con huellas idénticas en los cuatro escenarios
pesados.

### 2.2 Conocimiento fabricado

`escena_conocida_por` (`espacio.rs:417`) clona el encuentro y reescribe todas
las casillas a partir de `contexto_navegacion` (`conocimiento.rs:102`). La
llaman `mapa_rutas` (`espacio.rs:400`), `MapaPeligro::calcular`
(`peligro.rs:36`), `Evaluador::nuevo` (`postura.rs:152`) y el plan de sigilo
(`planes/sigilo.rs:134`). Medido: 7,9 copias por pulso y 47 ms de un pulso de
111 ms (con el filtro). El clon solo cuesta 0,23 ms; el resto es reescribir
las casillas.

Esta es la semántica que la perspectiva tiene que reproducir exactamente:

| Parte de la copia | Grupo (`aliado`) | Lugar |
|---|---|---|
| Terreno | `memoria_terreno`, o `Celda::Vacio` si no se recuerda; en las **columnas de umbral**, el terreno real | Real |
| Columnas de umbral | Para cada conexión conocida (toca un espacio descubierto) que no es salida, cada casilla `u` de su recorrido y cada `p ∈ {u} ∪ vecinos_reales(u)`: la columna `(p.x, p.y, z)` con `z ∈ p.z−1 ..= p.z+2` (con saturación), salvo que toda la columna esté en espacios descubiertos. `vecinos_reales` se calcula sobre el encuentro real, con el estado actual de las puertas | No cambian nada |
| Elementos | Los de `memoria_elementos`, en el orden de `elementos`, con el estado y la posición recordados | Reales |
| Conexiones (`contexto`) | Todas: la copia conserva `contexto` entero; las conocidas solo deciden las columnas de umbral | Todas |
| Fichas | Todas, con `salio = true` las que no cumplen `!salio && (aliado || ficha_observable(f))` | Todas, con `salio = true` las que no cumplen `!salio && participante_observable_por(observador, f)` |
| Resto del encuentro | Igual al real: espacios, `publicos`, `desconfian`, vigilancia prevista, planes, etc. | Igual |

Consecuencias:

- `participante_observable_por` (`conocimiento.rs:70`) depende del observador
  solo por su bando y por si está `enterado`. Por eso hay como mucho tres
  conocimientos distintos por pulso: **grupo**, **lugar enterado** y **lugar
  sin enterar**.
- `Evaluador::nuevo` y `MapaPeligro::calcular` usan el conocimiento de la
  primera ficha del bando que `pelea()`. Si no hay ninguna, usan el encuentro
  real sin filtrar (`unwrap_or_else(|| enc.clone())`): un cuarto caso,
  **real**.
- `mapa_rutas` devuelve un mapa vacío si no hay conocimiento (`espacio.rs:403`).

### 2.3 Recálculos

| Qué | Dónde | Medido |
|---|---|---|
| `Evaluador::nuevo` (grafo del bando; fabrica el conocimiento cada vez) | 10 llamadas de producción: `combate.rs:831`, `1083`, `1161`, `1237`, `1410` y `1464`; `postura.rs:816`, `833`, `927` y `1055` | 2,9 por pulso, unos 45 ms (se superpone con 2.2) |
| `MapaPeligro::calcular` fuera de `Mapas` | `combate.rs:314` y `1904` | — |
| Peligro para dibujar | `peligro_visible` (`combate.rs:1988`), llamado desde `desert-tiger-app/src/sesion/encuadre.rs:574` | unos 12 ms por llamada |
| `Mapas`, caché por bando que dura una sola decisión | `combate.rs:143`; se crea en `mod.rs:1453` y en cada llamada de `comportamientos.rs:224` | — |
| Memoria del grupo | `recordar_espacios` (`mod.rs:1046`) recorre todas las casillas y llama a `espacio_en` en cada una | unos 12 ms por pulso |
| Rutas | `rutas_decision.clear()` (`planes.rs:157`) en cada pulso; `mapa_rutas` desde 8 lugares (`resultado.rs:95` y `121`, `planes.rs:227`, `planes/vigilar.rs:43`, `comportamientos.rs:252` y `422`, `combate.rs:600` y `1612`); `comportamientos.rs:252` clona un mapa entero para elegir un paso | — |
| Capas vigiladas del sigilo | `mapa_rutas_sigilosas` (`vigilancia.rs:970`) arma `casillas × 17` booleanos en cada llamada | — |
| Revisiones | `revision_geometria` y `revision_conocimiento` (`mod.rs:134-135`) no las lee ninguna caché. `revision_geometria` mezcla estructura (`mod.rs:1255`) con estado de puertas (`espacio.rs:391`, `mod.rs:1584`) | — |

### 2.4 Puertas

`Mover` hacia una puerta cerrada se convierte en `Abrir` (`mod.rs:1477`): abrir
y pasar son dos pulsos. Las búsquedas no coinciden:

- las rutas físicas cobran 2 (`espacio.rs:491`);
- las sigilosas cobran `2 + COSTO_PUERTA_SIGILO` (14), pero avanzan una sola
  capa de tiempo (`vigilancia.rs:1023` y `1033-1037`);
- `vecinos_caminables` (`espacio.rs:296`) y `transitable` (`espacio.rs:304`),
  que usan el peligro y la postura, tratan la puerta cerrada como pared.

### 2.5 Orden y determinismo

- Hay 53 `BTreeMap` y `BTreeSet` con clave `Posicion` fuera de las pruebas, y
  ningún `HashMap`.
- `Posicion` deriva `Ord` en el orden de sus campos: x, después y, después z
  (`mod.rs:86`). Los recorridos de esos mapas y los desempates de las
  búsquedas (`BinaryHeap<Reverse((costo, Posicion))>`) dependen de ese orden.
- `celdas` usa el índice lineal `(z · alto + y) · ancho + x` (orden z, y, x),
  que también es el orden de `voxeles()` (`espacio.rs:17`).
- El orden de salida de `vecinos` decide el primer paso en los empates de
  costo: dy de −1 a 1, dx de −1 a 1, y después los pasos verticales en el orden
  de las conexiones (primero `k−1`, después `k+1`), sin repetir.

### 2.6 Otros datos

- `Encuentro` deriva `Clone, Debug, Eq, PartialEq` (`mod.rs:755`). `avanzar`
  (`mod.rs:1268`) y `aplicar_comandos` (`mod.rs:1103`) clonan un candidato
  como transacción.
- Los comandos `Voxel`, `Despejar` y `Reubicar` (`mod.rs:742`) cambian la
  estructura a mitad del encuentro.
- Límites validados (`espacio.rs:35-38` y `mod.rs:64-66`): 64 × 64 × 16
  casillas (65.536), 32 fichas, 512 elementos, 128 espacios y 256 conexiones.
- La app guarda el motor en `AtaqueActivo.motor: Encuentro`
  (`desert-tiger-app/src/sesion/ataque.rs:90`). Solo sus pruebas escriben
  campos de fichas directamente (`ataque.rs:1975` y `3103`).
- No hay hilos en el core ni en la app.
- La hipótesis de posiciones de `MapaPeligro::calcular` solo la usa una prueba
  (`peligro.rs:543`).

## 3. Capas y módulos

### 3.1 Dependencias

Cada capa puede usar las de abajo y ninguna de arriba:

| Módulo | Capa | Puede usar |
|---|---|---|
| `mundo` | 1 | — |
| `reglas` | 2 | `mundo` |
| `contexto` | 3 | `mundo` |
| `mentes` | 4 | `mundo`, `contexto` |
| `pizarra` | 5 | `mundo`, `contexto`, `mentes` |
| dirección (planes, comportamientos, combate, postura, temple, vigilancia) | 6 | todas |

El orquestador del pulso (`Encuentro::avanzar` y lo que hoy es `resolver`,
`mod.rs:1438`) queda fuera de las capas: las llama a todas, en orden (4.5).

### 3.2 Árbol de módulos (destino)

```text
encuentros/
  mod.rs             Encuentro (fachada pública), avanzar, aplicar_comandos
  pulso.rs           orquestador: las fases en orden (hoy resolver)
  mundo/
    mod.rs           Dimensiones, Casilla, Csr, Bits, Revisiones, Derivados
    indice.rs        IndiceMundo
    terreno.rs       trait Terreno; suelo, contacto, vecinos, transitable, puede_ocupar
    real.rs          MundoReal: Terreno sobre el encuentro y su índice
  reglas/
    mod.rs           validación y fases de golpes, interacciones y movimiento
    mover.rs, abrir.rs, golpear.rs, recoger.rs, liberar.rs, soltar.rs
  contexto/
    mod.rs           ContextoTactico
    pasos.rs         GrafoPasos, Paso, ClasePaso
    lugares.rs       Lugares, Umbrales (etapa 5)
    distancias.rs    CampoDistancias, Salida (etapa 5)
    fortaleza.rs     PasoAngosto, LadoDePaso, RutaDeHuida (etapa 5; absorbe notas.rs)
    rondas.rs        CalendarioVigilancia (etapa 5)
  mentes/
    mod.rs           Bando, ClaseMente, Mentes
    memoria.rs       MemoriaDensa
    perspectiva.rs   VistaTerreno, Perspectiva
  pizarra/
    mod.rs           Pizarra, Clave, modo de verificación
    peligro.rs       hoy peligro.rs
    evaluador.rs     hoy el Evaluador de postura.rs
    rutas.rs         MapaRutas; rutas físicas y sigilosas
    vigilancia.rs    VigilanciaDensa
  (dirección: planes/, planes.rs, comportamientos.rs, combate.rs, postura.rs,
   postura/, temple.rs, vigilancia.rs, seguimiento.rs y el resto)
```

Las etapas 1 a 4 crean los módulos nuevos y mueven solo lo que cambia. La
dirección no se reubica hasta la etapa 6.

El campo actual `Encuentro::contexto: ContextoLocal` guarda estructura
(espacios y conexiones), revisiones y notas tácticas. En las etapas 1 a 5
conserva su nombre; en la 6, la estructura pasa a `mundo`, las revisiones a
`Revisiones` y las notas al `ContextoTactico`, para que no haya dos cosas
llamadas «contexto».

## 4. Tipos y API

Las firmas son de referencia: fijan la responsabilidad, la semántica y el
costo. Los nombres de los ayudantes privados quedan a criterio de quien
implementa.

### 4.1 Capa 1: mundo

#### 4.1.1 Casillas

```rust
/// Índice lineal de una casilla, en el mismo orden que `celdas`:
/// (z · alto + y) · ancho + x. No implementa `Ord` a propósito: los
/// desempates siguen usando `Posicion` (2.5).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub(crate) struct Casilla(u32);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Dimensiones {
    pub ancho: u16,
    pub alto: u16,
    pub altura: u16,
}

impl Dimensiones {
    /// `None` fuera de límites.
    pub fn casilla(self, p: Posicion) -> Option<Casilla>;
    pub fn posicion(self, c: Casilla) -> Posicion;
    pub fn total(self) -> usize;
    /// Todas las casillas en el orden de `voxeles()` (z, y, x).
    pub fn todas(self) -> impl Iterator<Item = Casilla>;
    /// Todas las casillas en el orden de `Posicion` (x, y, z): para reemplazar
    /// el recorrido de un `BTreeMap<Posicion, _>` sin cambiar el orden.
    pub fn en_orden_de_posicion(self) -> impl Iterator<Item = Casilla>;
}

/// Listas por casilla en formato comprimido: las de `c` están en
/// `datos[inicio[c]..inicio[c + 1]]`.
pub(crate) struct Csr<T> {
    inicio: Vec<u32>,
    datos: Vec<T>,
}

/// Conjunto de casillas en bits.
pub(crate) struct Bits(Vec<u64>);
```

#### 4.1.2 Índice

```rust
pub(crate) const SIN: u16 = u16::MAX;

/// Lo que hay en cada casilla, derivado de la estructura. No guarda estado: el
/// estado de las puertas y las fichas se lee en vivo.
pub(crate) struct IndiceMundo {
    dims: Dimensiones,
    /// `Revisiones::estructura` con la que se construyó.
    revision: u64,
    /// Primer espacio, en el orden de `contexto.espacios`, que contiene la
    /// casilla, o `SIN`.
    espacio: Vec<u16>,
    /// Primer elemento `Obstaculo`, en el orden de `elementos`, que ocupa la
    /// casilla, o `SIN`.
    obstaculo: Vec<u16>,
    /// Puertas (`PuertaManual`) que ocupan la casilla, en el orden de
    /// `elementos`.
    puertas: Csr<u16>,
    /// Conexiones cuyo recorrido pasa por la casilla, con la posición en el
    /// recorrido, en el orden de `contexto.conexiones`.
    conexiones: Csr<(u16, u16)>,
    /// Posición en `elementos` de cada id.
    elemento_por_id: BTreeMap<IdElementoLocal, u16>,
}

impl IndiceMundo {
    /// O(casillas + Σ volumen de los espacios + Σ alto de los elementos +
    /// Σ largo de los recorridos).
    pub fn construir(enc: &Encuentro) -> Self;
    pub fn espacio(&self, c: Casilla) -> Option<u16>;
    pub fn obstaculo(&self, c: Casilla) -> Option<u16>;
    pub fn puertas(&self, c: Casilla) -> &[u16];
    pub fn conexiones(&self, c: Casilla) -> &[(u16, u16)];
    pub fn elemento(&self, id: IdElementoLocal) -> Option<u16>;
}
```

Semántica exacta respecto de hoy:

| Hoy | Con el índice |
|---|---|
| `espacio_en(p)`: el primero de `contexto.espacios` cuya caja contiene `p` | `indice.espacio(c)`; se construye recorriendo los espacios en orden y escribiendo solo donde todavía hay `SIN` |
| `obstaculo_en(p)`: el primer `Obstaculo` con `p.z ∈ [z, z + alto)` | `indice.obstaculo(c)`, construido igual |
| `puerta_cerrada_en(p)`: la primera `PuertaManual` cerrada con `p.z ∈ [z, z + alto)` | la primera de `indice.puertas(c)` cuyo estado actual es `Cerrada` |
| `conexion_abierta(c)`: sin control, o el elemento de control existe y está `Abierta` | `c.control.is_none_or(\|id\| indice.elemento(id).is_some_and(abierta))` |
| bucle de conexiones de `vecinos` | `indice.conexiones(c)`, en el mismo orden |

El índice se construye en `armar` (`generacion/mod.rs:575`), en
`desde_plano_de_prueba` (`generacion/mod.rs:696`) y después de cada cambio de
estructura (`aplicar_comandos`). Toda consulta comprueba con `debug_assert!`
que `revision == Revisiones::estructura`.

Para que el índice no quede viejo, `elementos` y la estructura de `contexto`
dejan de ser escribibles desde fuera del core: se leen con accesores
(`elementos() -> &[ElementoLocal]`) y se cambian solo con métodos que suben
la revisión. El estado de una puerta se cambia con un método que sube
`Revisiones::puertas` (hoy, `espacio.rs:391` y `mod.rs:1584`).

#### 4.1.3 Revisiones

```rust
/// Contadores que suben cuando cambia algo de lo que dependen los datos
/// derivados. Reemplazan a `revision_geometria` y `revision_conocimiento`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct Revisiones {
    /// `celdas`; alta, baja, posición, alto o clase de un elemento; espacios;
    /// conexiones.
    pub estructura: u64,
    /// El estado de alguna puerta.
    pub puertas: u64,
    /// Espacios descubiertos, memoria de terreno o de elementos, y quiénes
    /// están enterados.
    pub conocimiento: u64,
    /// Sube al entrar en cada fase del pulso y en cada método público que
    /// recibe `&mut self`.
    pub estado: u64,
}
```

#### 4.1.4 El trait `Terreno` y las reglas de movimiento

```rust
/// Lo que las reglas de movimiento necesitan saber del mundo. Lo implementan
/// el mundo real (4.1.5) y las perspectivas (4.3). Ninguna implementación
/// redefine las reglas: solo responde estas preguntas.
pub(crate) trait Terreno {
    fn dimensiones(&self) -> Dimensiones;
    /// `None` fuera de límites.
    fn celda(&self, p: Posicion) -> Option<Celda>;
    fn obstaculo_en(&self, p: Posicion) -> Option<IdElementoLocal>;
    fn puerta_cerrada_en(&self, p: Posicion) -> Option<IdElementoLocal>;
    /// Conexiones cuyo recorrido pasa por `p`, en el orden de
    /// `contexto.conexiones`, con la posición de `p` en el recorrido.
    fn conexiones_en(&self, p: Posicion) -> impl Iterator<Item = (&ConexionLocal, usize)>;
}
```

Las reglas son funciones genéricas de `mundo::terreno`. Son los métodos de hoy,
movidos sin cambiar su lógica (`self` pasa a ser `t: &impl Terreno`):

| Función | Hoy |
|---|---|
| `suelo(t, p) -> bool` | `espacio.rs:156` |
| `obstaculo_en_perfil(t, p) -> Option<IdElementoLocal>` | `espacio.rs:196` |
| `contacto(t, a, b) -> bool` | `espacio.rs:205` |
| `transicion_vertical(t, a, b) -> bool` | `espacio.rs:231` |
| `vecinos(t, p) -> Vecinos` | `espacio.rs:243` |
| `contactos(t, p) -> Vecinos` | `espacio.rs:289` |
| `vecinos_caminables(t, p) -> Vecinos` | `espacio.rs:296` |
| `transitable(t, p) -> bool` | `espacio.rs:304` |
| `puede_ocupar(t, fichas, p, excluir)` | `espacio.rs:314`; además recibe las fichas que ve quien pregunta |

`Vecinos` es un búfer fijo de hasta 16 posiciones (8 en el plano y 8
verticales, porque `transicion_vertical` solo admite cambios ortogonales de un
nivel) que se lee como `&[Posicion]`; no reserva memoria. Conserva el orden de
2.5.

Los métodos actuales de `Encuentro` (`suelo`, `vecinos`, `contacto`, etc.)
quedan como envoltorios finos que llaman a estas funciones con el mundo real,
para que sus llamadores no cambien en la etapa 1.

#### 4.1.5 Mundo real

```rust
/// El mundo tal como es: índice más estado vivo de las puertas.
#[derive(Clone, Copy)]
pub(crate) struct MundoReal<'a> {
    enc: &'a Encuentro,
    indice: &'a IndiceMundo,
}

impl Terreno for MundoReal<'_> { /* índice + estado vivo */ }

impl Encuentro {
    pub(crate) fn real(&self) -> MundoReal<'_>;
}
```

#### 4.1.6 Datos derivados dentro del encuentro

```rust
/// Datos derivados del encuentro: el índice y la pizarra. No son parte de su
/// identidad: dos encuentros con el mismo estado son iguales aunque uno tenga
/// la caché llena y el otro vacía.
#[derive(Clone, Default)]
pub(crate) struct Derivados {
    indice: Arc<IndiceMundo>,
    grafo_real: Arc<GrafoPasos>,
    pizarra: RefCell<Pizarra>,
}

impl PartialEq for Derivados {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}
impl Eq for Derivados {}
impl fmt::Debug for Derivados { /* "Derivados { .. }" */ }
```

`Encuentro` gana un campo `derivados: Derivados` y sigue derivando
`Clone, Debug, Eq, PartialEq`. Clonar el encuentro copia punteros (`Arc`) y la
tabla de la pizarra, no los datos.

### 4.2 Capa 3, nivel de casillas: el grafo de pasos

```rust
/// Cómo se pasa de una casilla a la vecina.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ClasePaso {
    /// Ortogonal, en el mismo nivel.
    Recto,
    /// Diagonal, en el mismo nivel. Vale si en ninguna de las dos esquinas hay
    /// una puerta cerrada: eso se mira en vivo. El resto de `contacto` (suelo y
    /// obstáculos en las esquinas) se comprobó al construir.
    Diagonal { esquinas: [Casilla; 2] },
    /// Escalón de una conexión (`transicion_vertical`).
    Vertical { conexion: u16 },
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Paso {
    pub hacia: Casilla,
    pub clase: ClasePaso,
}

/// Los pasos de cada casilla, en el orden de `vecinos`. Es un caché de
/// `terreno::vecinos` para un `Terreno` dado: se construye con las reglas de
/// 4.1.4 y no tiene reglas propias.
///
/// Nota (PLAN-2026-101): la única regla propia es la de sectores del salto
/// (contrato 17 §6.5.4); el grafo la aplica, las reglas del pulso no.
pub(crate) struct GrafoPasos {
    /// Pasos de las casillas donde vale `suelo`; las demás se calculan en el
    /// momento con las mismas reglas.
    pasos: Csr<Paso>,
    con_pasos: Bits,
}

impl GrafoPasos {
    pub fn construir(t: &impl Terreno) -> Self;
    /// Igual que `terreno::vecinos(t, p)` con el estado actual de las puertas.
    pub fn vecinos(&self, t: &impl Terreno, p: Posicion) -> Vecinos;
    /// Igual que `terreno::contactos`: los pasos `Recto` y `Diagonal` válidos.
    pub fn contactos(&self, t: &impl Terreno, p: Posicion) -> Vecinos;
    /// Igual que `terreno::vecinos_caminables`.
    pub fn caminables(&self, t: &impl Terreno, p: Posicion) -> Vecinos;
}
```

Equivalencia: los pasos guardados son los que pasan todas las comprobaciones
de `vecinos` que no dependen del estado de las puertas. Lo único dinámico de
`vecinos` es la puerta cerrada en las esquinas de una diagonal; eso queda en
`ClasePaso::Diagonal` y se mira en cada consulta.

Hay un grafo real, guardado en `Derivados`, que vale mientras no cambie la
estructura. Lo usan el mundo real y las mentes del lugar, cuyo terreno y cuyos
elementos son los reales. El grafo del grupo se construye sobre su perspectiva
y vive en la pizarra (4.4).

En la etapa 5, cada `ClasePaso` gana su costo en un solo lugar (4.6.4).

### 4.3 Capa 4: mentes y perspectivas

```rust
/// Un bando: quienes comparten un conocimiento. Puede haber muchos; por
/// defecto, dos. Se pueden crear a mitad del encuentro (sección 12).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub(crate) struct Bando(pub u16);

impl Bando {
    pub const GRUPO: Bando = Bando(0);
    pub const LUGAR: Bando = Bando(1);
}

/// Las clases de conocimiento distintas que existen hoy (2.2).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub(crate) enum ClaseMente {
    /// Todo el grupo comparte su memoria.
    Grupo,
    /// Defensores enterados del grupo.
    LugarEnterado,
    /// Defensores que no saben del grupo.
    LugarSinEnterar,
    /// Sin filtro: el peligro y el evaluador de un bando sin nadie que pelee.
    Real,
}

impl Encuentro {
    /// La clase de una ficha, con la misma regla que `contexto_navegacion`.
    pub(crate) fn clase_mente(&self, id: IdFicha) -> Option<ClaseMente>;
}
```

#### 4.3.1 Memoria densa

```rust
/// La memoria del grupo. Reemplaza a `memoria_terreno` (un `BTreeMap`) y
/// encapsula `memoria_elementos` y `espacios_descubiertos`. Es estado: forma
/// parte de la identidad del encuentro.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct MemoriaDensa {
    /// Terreno recordado por casilla; `None` = nunca visto.
    terreno: Vec<Option<Celda>>,
    elementos: BTreeMap<IdElementoLocal, ElementoLocal>,
    descubiertos: BTreeSet<IdEspacio>,
}

impl MemoriaDensa {
    pub fn terreno(&self, c: Casilla) -> Option<Celda>;
    /// `recordar_espacios` (`mod.rs:1046`) sin recorrer todo el mapa: recorre
    /// la caja de cada espacio pedido y escribe donde `indice.espacio(c)`
    /// pertenece al conjunto. Es la misma semántica, porque hoy se filtra por
    /// `espacio_en`, que da el primero que contiene.
    pub fn recordar_espacios(&mut self, mundo: MundoReal, espacios: &BTreeSet<IdEspacio>) -> bool;
    pub fn recordar_elemento(&mut self, e: &ElementoLocal) -> bool;
    pub fn descubrir(&mut self, espacio: IdEspacio) -> bool;
}
```

Los métodos que escriben devuelven si algo cambió de verdad. El encuentro sube
`Revisiones::conocimiento` solo en ese caso. La API pública que usa la app
(`terreno_recordado`, `terreno_descubierto`, `elementos_recordados`) conserva
sus firmas.

#### 4.3.2 Vista del terreno y perspectiva

```rust
/// Lo que una mente sabe del terreno, calculado una vez por clave (4.4).
pub(crate) struct VistaTerreno {
    clase: ClaseMente,
    /// Casillas donde el grupo ve el terreno real aunque no lo recuerde
    /// (columnas de umbral, 2.2). Vacío para el lugar y para `Real`.
    umbrales: Bits,
    /// Elementos recordados por casilla, según su posición recordada:
    /// pares (casilla, índice en `elementos`) ordenados por casilla y, dentro
    /// de cada casilla, por el orden de `elementos`. Solo para el grupo.
    recordados: Vec<(Casilla, u16)>,
}

/// El mundo consultado por una mente. No copia nada.
#[derive(Clone)]
pub(crate) struct Perspectiva<'a> {
    real: MundoReal<'a>,
    vista: Arc<VistaTerreno>,
    memoria: &'a MemoriaDensa,
    /// Fichas conocidas, por índice en `fichas` (hay como mucho 32).
    conocidas: u32,
}

impl Terreno for Perspectiva<'_> { /* tabla de abajo */ }

impl<'a> Perspectiva<'a> {
    pub fn conoce(&self, i: usize) -> bool;
    /// Solo las conocidas, en el orden de `fichas`, con su índice.
    pub fn fichas(&self) -> impl Iterator<Item = (usize, &'a Ficha)>;
    /// `None` si no la conoce.
    pub fn ficha(&self, id: IdFicha) -> Option<&'a Ficha>;
}

impl Encuentro {
    pub(crate) fn perspectiva(&self, clase: ClaseMente) -> Perspectiva<'_>;
    /// `None` donde hoy `escena_conocida_por` devuelve `None`.
    pub(crate) fn perspectiva_de(&self, id: IdFicha) -> Option<Perspectiva<'_>>;
}
```

Semántica, consulta por consulta (es la de 2.2):

| Consulta | Grupo | Lugar (enterado o no) y `Real` |
|---|---|---|
| `celda(p)` | Si `p` está en `umbrales`, la real; si no, la memoria o `Vacio`. `None` fuera de límites | La real |
| `obstaculo_en(p)` | El primero de `recordados` en `p` cuyo elemento recordado es `Obstaculo` | El real |
| `puerta_cerrada_en(p)` | El primero de `recordados` en `p` cuyo elemento recordado es una `PuertaManual` cerrada | El real (estado vivo) |
| `conexiones_en(p)` | Todas, como el real | Todas |
| Fichas | Las de `contexto_navegacion(..).participantes()` | Lugar: las de `participante_observable_por`; las dos clases del lugar difieren solo en esto. `Real`: todas |
| Espacios, `publicos`, `desconfian`, vigilancia prevista | Los del encuentro (no se consultan por la perspectiva) | Ídem |

Las fichas desconocidas no existen para la perspectiva. Hoy esas fichas siguen
en la copia, con `salio = true`, y los consumidores las filtran con
`puede_actuar()` o `pelea()`, que dan falso con `salio`. Si algún consumidor
lee de ellas otra cosa, la prueba de equivalencia de la etapa 2 lo detecta, y
ese consumidor pasa a recorrer las fichas reales preguntando
`perspectiva.conoce(i)`.

La hipótesis de posiciones de `MapaPeligro::calcular` (solo la usa la prueba de
`peligro.rs:543`) queda como una capa opcional de la perspectiva que cambia la
posición de las fichas nombradas. No pasa por la pizarra.

Todos los consumidores de 2.2 pasan a recibir una perspectiva. Esta es la API
mínima que necesitan, según lo que hoy le preguntan a la copia:

| Consumidor | Consultas |
|---|---|
| `peligro.rs` | `contactos`, `ficha`, `puede_ocupar`, `vecinos`, `vecinos_caminables` |
| `Evaluador::nuevo` | `transitable`, `vecinos_caminables`, `contactos`, recorrido de casillas, fichas |
| `planes/sigilo.rs:134` | `vecinos` |
| Rutas físicas (`espacio.rs:465`) | `vecinos`, `contacto`, `puerta_cerrada_en`, fichas |
| Rutas sigilosas (`vigilancia.rs:970`) | Lo anterior, más `espacio_en`, `privada`, `publicos`, `desconfian`, `puertas_oidas`, la vigilancia prevista y las dimensiones, que se leen del encuentro |

#### 4.3.3 Lectura del rival (etapa 5)

`encuentros/lectura.rs`. Estado en `Encuentro::lectura: LecturaRivales`
(mente del grupo), actualizado al cierre del pulso por
`registrar_observaciones`, después de `actualizar_ubicacion`.

```rust
pub struct Observado { pub vistas: Vec<(u64, Posicion)>, pub sabe: bool }

pub enum Lectura {
    Ronda, Viene, SeAtrinchera, Pelea, Huye,
    Quieto,   // ambigua: SeAtrinchera o Viene
    SeAleja,  // ambigua: Viene (rodeo) o Huye
    Dudosa, Desconocido,
}
impl Lectura {
    pub fn posibles(self) -> &'static [Lectura];
    pub fn asumida(self) -> Lectura;
}

impl Encuentro {
    pub fn lectura_de(&self, rival: IdFicha) -> Option<(Lectura, u8)>; // y seguridad
    pub fn lectura_del_bando(&self) -> Option<Lectura>;
}
```

- Memoria: 8 vistas por rival. *Sabe* si lo tuvo cerca y de frente, estuvo
  en contacto, oyó una alarma (de grito en grito entre los rivales
  recordados) o, al verlo, está alarmado.
- Reglas, en orden: contacto → *pelea*; no sabe → *ronda*; se desplazó 2
  casillas o más en 2 pulsos → *viene*, o si se aleja, *huye* (si el grupo ya
  abatió a alguno de ellos) o *se aleja*; quieto 3 pulsos → *quieto*, y 6 o
  más → *se atrinchera*; si no, la ventana de 6 pulsos por el camino real.
  Sin verlo 4 pulsos → *desconocido*.
- Costo: 0,6 ms por pulso en los escenarios pesados.
- Medición: prueba ignorada `acierto_lectura` (temporal, etapa 6).

#### 4.3.4 Inactividad medida por Asaltar (etapa 5)

Reemplaza la condición del contrato 13, §24. Se quitan `postura::Medicion`,
`Encuentro::medicion` y `actualizar_medicion`.

- `LecturaRivales::cercania`: pasos por camino del grupo al rival más
  cercano que no lee como `Desconocido`. Sale del mismo cálculo de
  distancias de la lectura, sin costo aparte.
- `Encuentro::medir_asaltar(antes)` (antes `medir_resistir`), al cierre del
  pulso: con Asaltar activo, `avance.quietos` vuelve a 0 si hay contacto, si
  el grupo lee a alguien `Viene`, si `cercania` baja de `avance.mejor` o si
  algún miembro capaz del grupo se movió; si no, suma 1. Sin rivales
  conocidos queda en 0. También lleva el plazo de Resistir (`sin_venir`).
- `inactividad()`: Asaltar activo con `quietos ≥ PULSOS_INACTIVIDAD` (4), sin
  contacto y sin quiebre. Ya no exige que los bandos estén en alerta.
- `Avance::esperas`: cuenta las veces que se eligió `Esperar` ante la
  inactividad; vuelve a 0 cuando el plan avanza de verdad (contacto, alguien
  viene o se acercan). Con una espera, la oferta queda en `Cargar`
  (por defecto) o `Retirarse`.
- Elegir `Cargar` ante la inactividad pone al grupo en alerta.
- `reabrir` vuelve a 0 `mejor` y `quietos` de los planes Asaltar.
- Prueba quitada: `inactividad_sin_verse_tambien_se_ofrece` (ese caso lo
  cubre el plazo de Resistir).

#### 4.3.5 La carga sigue a los rivales conocidos (etapa 5)

- `decidir_combate` entra al combate del grupo si ve a algún rival o lo
  conoce por la lectura (`rivales_conocidos`: lectura distinta de
  `Desconocido`). Antes, si el rival salía un momento de la vista, la carga
  se interrumpía y empezaba otra desde cero.
- `Evaluador::nuevo` (grupo): las fuentes incluyen a los rivales conocidos
  que no están a la vista, en la última posición donde se los vio.
- `Evaluador::estorbos`: casillas con gente en pie que no pelea
  (`presente`). Las rutas no las pisan y no sirven de casilla de ataque.
  Antes el planificador les asignaba esa casilla a todos y nadie podía
  entrar: la carga se agotaba quieta.
- Reacción (`fase_golpes`): solo contra quien pelea, como los ataques
  intencionales.

### 4.4 Capa 5: la pizarra

#### 4.4.1 Claves y entradas

```rust
/// Con qué se calculó una entrada. Una entrada vale si su clave es igual a la
/// clave actual de lo que usa.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Clave {
    pub estructura: u64,
    pub puertas: u64,
    pub conocimiento: u64,
    pub estado: u64,
    /// Lo que la entrada lee además, resumido con FNV-1a (por ejemplo, si el
    /// grupo va en silencio). Cero si no lee nada más.
    pub extra: u64,
}

pub(crate) struct Entrada<T> {
    clave: Clave,
    valor: Arc<T>,
}

#[derive(Clone, Default)]
pub(crate) struct Pizarra {
    vistas: BTreeMap<ClaseMente, Entrada<VistaTerreno>>,
    grafo_grupo: Option<Entrada<GrafoPasos>>,
    evaluadores: BTreeMap<Bando, Entrada<Evaluador>>,
    peligro: BTreeMap<Bando, Entrada<MapaPeligro>>,
    rutas: BTreeMap<IdFicha, Entrada<MapaRutas>>,
    vigilancia: Option<Entrada<VigilanciaDensa>>,
}
```

| Entrada | Por | Su clave usa | Reemplaza |
|---|---|---|---|
| `vistas` | `ClaseMente` | estructura, puertas, conocimiento | La parte de terreno de `contexto_navegacion` y `escena_conocida_por` |
| `grafo_grupo` | — | estructura, puertas, conocimiento | — (el lugar usa el grafo real) |
| `evaluadores` | `Bando` | estructura, puertas, conocimiento, estado | Las 10 llamadas a `Evaluador::nuevo` |
| `peligro` | `Bando` | estructura, puertas, conocimiento, estado | `Mapas`, las llamadas sueltas a `MapaPeligro::calcular` y `peligro_visible` |
| `rutas` | `IdFicha` | estructura, puertas, conocimiento, estado y, en `extra`, si el grupo va en silencio | `mapa_rutas` |
| `vigilancia` | — | estado | Las capas `vigilada` de cada `mapa_rutas_sigilosas` |

Las fichas conocidas (`Perspectiva::conocidas`) no se guardan: cuestan una
consulta de observabilidad por ficha y se calculan al pedir la perspectiva.

La pizarra nace en la etapa 2 con la entrada `vistas` y suma el resto en la 3.
En la etapa 5 se suman las entradas del contexto que dependen del bando: los
campos de distancia y los pasos críticos del grupo y las ventanas de paso
(4.6.2).

#### 4.4.2 API y préstamos

```rust
impl Encuentro {
    pub(crate) fn grafo(&self, clase: ClaseMente) -> Arc<GrafoPasos>;
    pub(crate) fn evaluador(&self, bando: Bando) -> Arc<Evaluador>;
    pub(crate) fn peligro(&self, bando: Bando) -> Arc<MapaPeligro>;
    pub(crate) fn rutas(&self, ficha: usize) -> Arc<MapaRutas>;
    pub(crate) fn vigilancia_densa(&self) -> Arc<VigilanciaDensa>;
}
```

Todas reciben `&self`, porque las decisiones de hoy se toman con `&self`. Por
eso la pizarra vive en una `RefCell`. La regla es: **nunca se calcula con un
préstamo de la `RefCell` tomado**. Se mira la entrada, se suelta el préstamo,
se calcula (lo que puede pedir otras entradas) y se vuelve a tomar el préstamo
para guardar. Así no hay pánicos por préstamos anidados.

Las entradas no guardan referencias al encuentro: guardan datos propios o
`Arc` de otras entradas. Si una consulta posterior necesita el terreno, recibe
la perspectiva como parámetro. Mientras una entrada vale, el estado de las
puertas que vio no cambió (su clave incluye `puertas` y `conocimiento`), así
que puede guardar su adyacencia ya resuelta.

#### 4.4.3 Fotos

Lo que hoy se guarda en el encuentro como foto de un momento sigue siendo una
foto, no una entrada que se recalcula con el estado nuevo:

- `rutas_decision` (las rutas al decidir) pasa a ser
  `BTreeMap<IdFicha, Arc<MapaRutas>>` y se sigue llenando en
  `coordinar_planes`;
- `vigilancia_prevista`, `vigilancia_siempre`, `vigilancia_alguna_vez` y
  `puertas_oidas` se siguen calculando una vez por pulso en
  `prever_vigilancia` (`vigilancia.rs:867`), que además arma la
  `VigilanciaDensa`;
- `movimientos` sigue siendo el plan de movimientos del pulso.

#### 4.4.4 Mapa de rutas

```rust
/// Rutas de una ficha: costo y primer paso hasta cada casilla alcanzada.
/// Reemplaza a `BTreeMap<Posicion, (u32, Posicion)>`.
pub(crate) struct MapaRutas {
    origen: Posicion,
    /// Ordenadas por `Posicion`, como el `BTreeMap` de hoy.
    alcanzadas: Vec<(Posicion, u32, Posicion)>,
}

impl MapaRutas {
    /// Búsqueda binaria.
    pub fn get(&self, p: Posicion) -> Option<(u32, Posicion)>;
    /// En el orden de `Posicion`.
    pub fn iter(&self) -> impl Iterator<Item = (Posicion, u32, Posicion)> + '_;
    pub fn len(&self) -> usize;
}
```

La búsqueda conserva exactamente lo de hoy (`espacio.rs:465` y
`vigilancia.rs:970`):

- la cola `BinaryHeap<Reverse((costo, Posicion))>` (en el sigilo, con la capa
  de tiempo);
- descartar las entradas viejas de la cola;
- mejorar solo si el costo es estrictamente menor;
- el primer paso es `b` si `a` es el origen, y el de `a` si no;
- los vecinos en el orden de 2.5;
- las casillas bloqueadas (rivales y compañeros trabados en combate) y los
  costos actuales.

Durante la búsqueda se usan tablas densas por casilla, reutilizadas entre
búsquedas. El resultado guardado es compacto.

`comportamientos.rs:252` deja de clonar un mapa: comparte el `Arc`.

#### 4.4.5 Vigilancia densa

```rust
/// Casillas vigiladas en cada capa de tiempo del sigilo: `HORIZONTE_SIGILO`
/// capas previstas y una última que es «siempre». Es exactamente el vector
/// `vigilada` de `vigilancia.rs:980`, armado una vez por pulso.
pub(crate) struct VigilanciaDensa {
    capas: Vec<Bits>,
}
```

#### 4.4.6 Evaluador y mapa de peligro

- **`Evaluador`** (`postura.rs:137`). Se construye una vez por bando y clave,
  a partir del grafo de la mente. `posiciones` conserva el orden de
  `voxeles()`, e `indice` pasa a ser una tabla densa por casilla. Todos sus
  métodos ya reciben `&self`, así que se comparte con `Arc`.
- **`MapaPeligro`** (`peligro.rs:24`). Deja de guardar `escena: Encuentro` y
  guarda su propia adyacencia (4.4.2). Sus consultas públicas no cambian. En
  la etapa 6 se revisan, una por una, las que ninguna decisión lee. Son
  candidatas `llegada_apoyo` (`peligro.rs:232`), `atacantes_simultaneos`
  (`252`), `brechas` (`270`; la app dibuja la brecha por casilla),
  `alcanza_por_desborde` (`278`) y `controlada` (`282`).

### 4.5 Capa 2: fases del pulso y piezas por acción

El orquestador (`pulso.rs`) llama a las fases en el mismo orden que hoy
(`mod.rs:1438-1836`):

| # | Fase | Hoy | Destino |
|---|---|---|---|
| 1 | Apertura | Sube `pulso` y registra `sucesos_pendientes` | `pulso.rs` |
| 2 | Planes | `coordinar_planes` (`planes.rs:152`) | dirección |
| 3 | Decisión | `elegir_con` con `Mapas` (`mod.rs:1453`); pasa a la pizarra | dirección |
| 4 | Validación | Sin ubicación, esperar; `Mover` hacia una puerta cerrada, `Abrir` (`mod.rs:1477`) | `reglas/mod.rs` |
| 5 | Golpes | Ataques, reacciones y `resolver_golpes` | `reglas/golpear.rs` |
| 6 | Interacciones | Abrir, tomar un objeto, liberar, recoger y soltar | `reglas/abrir.rs`, `recoger.rs`, `liberar.rs`, `soltar.rs` |
| 7 | Movimiento | Aspirantes, `repartir_destinos` y `movimientos_permitidos` | `reglas/mover.rs` |
| 8 | Cierre físico | `cerrar_puertas_del_pulso` y cargados | `reglas/abrir.rs`, `reglas/mover.rs` |
| 9 | Percepción | `asomarse`, `vigilar`, `actualizar_ubicacion` y `recordar_terreno` | `mentes` (asomarse, recordar) y dirección (vigilar) |
| 10 | Conclusión | `evaluar_conclusion`, `medir_avance`, `revisar_planes`, bloqueos, `ofrecer_oportunidad` y `registrar_direccion` | dirección y `pulso.rs` |

Reglas de la división:

- **Una acción es un módulo de `reglas/`** con su validación (función pura
  sobre `&Encuentro`) y su resolución (tiradas, efectos y sucesos sobre
  `&mut Encuentro`). Si mueve, también aporta su `ClasePaso`.
- **Las fases colectivas** (golpes y movimiento) resuelven a todos los actores
  juntos, como hoy, y llaman a las piezas en el orden de `prioridad` de hoy.
- **El orden del azar es parte de la equivalencia:** las fases y las piezas
  consumen `FuenteAzar` en el mismo orden que hoy.
- **`Revisiones::estado` sube al entrar en cada fase.** Una optimización que no
  la suba en una fase que no escribe lo que lee una entrada se valida con
  `verificar_pizarra` (4.8).

### 4.6 Capa 3 completa (etapa 5): el contexto como objetos que se citan

#### 4.6.1 Modelo

El contexto guarda **hechos, no órdenes** (diseño, 5.1). Cada clase de objeto
tiene su tipo de id (un índice en su vector), y los objetos se citan por id.
Seguir una cita es O(1), y nada se busca recorriendo el mapa.

```rust
/// Conjunto de espacios (hoy hay como mucho 128; con `Bits` no hay techo).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct ConjuntoEspacios(Bits);

/// Todo lo que se sabe del lugar antes de necesitarlo.
pub(crate) struct ContextoTactico {
    /// `Revisiones::estructura` con la que se calculó la parte geométrica.
    revision_estructura: u64,
    /// Revisión de las rutinas de los guardias con la que se calculó el calendario.
    revision_rondas: u64,
    // Al generar (geometría).
    pub lugares: Lugares,
    /// Uno por conexión, en el orden de `contexto.conexiones`.
    pub umbrales: Vec<Umbrales>,
    pub salidas: Vec<Salida>,
    /// Uno por destino fijo (`Destino`), sobre el lugar real.
    pub campos: Vec<CampoDistancias>,
    pub pasos: Vec<PasoAngosto>,
    pub rutas: Vec<RutaDeHuida>,
    // Al empezar el combate (rutinas).
    pub calendario: CalendarioVigilancia,
}
```

Cada objeto que un bando puede conocer o no declara los espacios que hace
falta haber descubierto para usarlo (`requiere: ConjuntoEspacios`).

#### 4.6.2 Cuándo se calcula y quién lo usa

| Parte | Se calcula | Se invalida con |
|---|---|---|
| Geometría: `lugares`, `umbrales`, `salidas`, `campos`, `pasos`, `rutas` | En `armar`, después del análisis | `Revisiones::estructura` |
| `calendario` | Al empezar el combate, con las rutinas de `apostar` (`vigilancia.rs:346`) | Un cambio de rutina, y las puertas (los conos dependen de la línea de vista) |
| Condiciones vivas (puertas en un paso o en una ruta) | Nunca: se miran en cada consulta | — |

Reglas de conocimiento (diseño, 5.4):

- `ClaseMente::Lugar*` y `Real` usan todo el contexto: los defensores conocen
  su casa.
- `ClaseMente::Grupo` usa un objeto solo si `requiere` está incluido en sus
  espacios descubiertos (`Perspectiva::conoce_espacios(&ConjuntoEspacios)`).
- Lo que resume el lugar entero (un campo de distancias, los pasos críticos)
  no se puede filtrar así. Para el grupo se calcula sobre su perspectiva y vive
  en la pizarra, con `conocimiento` en la clave.
- Las ventanas de paso dependen de qué guardias conoce el grupo (hoy,
  `prever_vigilancia` usa solo los que `ficha_observable`). Por eso se derivan
  del calendario en la pizarra, con ese conjunto en `Clave::extra`.

#### 4.6.3 Primeros objetos

Cada objeto indica qué cálculo de hoy reemplaza. Las firmas son de referencia.

**Moverse**

```rust
/// La red de espacios: rutas largas y búsquedas acotadas.
pub(crate) struct Lugares {
    /// Por espacio: sus conexiones, en el orden de `contexto.conexiones`.
    conexiones: Vec<Vec<u16>>,
    /// Por espacio: lo que cuesta cruzarlo de una conexión a otra, medido con
    /// el grafo de pasos.
    cruces: Vec<Vec<(u16, u16, u32)>>,
    /// Espacios con una sola conexión: callejones sin salida.
    callejones: ConjuntoEspacios,
    /// Conexiones que, si se cortan, aíslan una parte (puentes del grafo,
    /// algoritmo de Tarjan).
    criticas: Bits,
}

impl Lugares {
    /// Ruta de espacios. Determinista: desempata por id de conexión.
    pub fn ruta(
        &self,
        desde: IdEspacio,
        hasta: IdEspacio,
        puede: impl Fn(&ConexionLocal) -> bool,
    ) -> Option<Vec<u16>>;
    /// Las casillas de los espacios de la ruta, más un margen: la búsqueda fina
    /// se hace solo ahí.
    pub fn corredor(&self, ruta: &[u16], margen: u16) -> Bits;
}

/// Por dónde se entra a cada espacio de una conexión. Reemplaza el cálculo de
/// `frontera` (`comportamientos.rs:466`), que hoy se repite en cada decisión de
/// exploración, y da los umbrales del conocimiento del grupo (2.2).
pub(crate) struct Umbrales {
    pub conexion: IdConexion,
    /// Casillas con suelo del espacio `desde` en el recorrido o vecinas a él.
    /// Las que dependen de una puerta en una esquina guardan esa condición,
    /// como `ClasePaso::Diagonal`.
    pub del_desde: Vec<Posicion>,
    pub del_hasta: Vec<Posicion>,
}

pub(crate) enum Destino {
    Salidas,
    Entrada,
    Resguardo,
}

/// Distancia en pasos desde cada casilla hasta un destino fijo, sobre el
/// lugar real (es de los defensores; la del grupo va en la pizarra).
pub(crate) struct CampoDistancias {
    pub hacia: Destino,
    /// `u16::MAX` si no llega.
    distancias: Vec<u16>,
}

impl CampoDistancias {
    pub fn distancia(&self, c: Casilla) -> Option<u16>;
    /// La vecina que más acerca, desempatando por `Posicion`.
    pub fn siguiente(&self, grafo: &GrafoPasos, t: &impl Terreno, p: Posicion) -> Option<Posicion>;
}
```

Reemplazos de los campos:

- la huida de los defensores (`combate.rs:1603-1625`), que hoy clona un mapa
  de rutas y lo recorre entero buscando el borde;
- la medida de avance del sigilo (`pasos_a`, `planes/sigilo.rs:132`), que hoy
  hace una búsqueda nueva en cada pulso. En este caso va en la pizarra, porque
  usa lo que el grupo conoce;
- las distancias del análisis (`distancias_desde_la_entrada`,
  `generacion/analisis.rs:171`).

**El lugar como fortaleza**

```rust
/// Hoy `PasoTactico` (`notas.rs:8`), más lo que el análisis ya calcula y no
/// guarda (`Acceso::adentro`, `generacion/analisis.rs:93`).
pub(crate) struct PasoAngosto {
    pub id: IdPaso,
    pub casillas: Vec<Posicion>,
    pub ancho: u8,
    pub une: (IdEspacio, IdEspacio),
    pub rodeos: Vec<IdPaso>,
    /// `[adentro, afuera]`, respecto del lugar de lo que se busca.
    pub lados: [LadoDePaso; 2],
    /// Cortarlo aísla una parte del lugar.
    pub critico: bool,
    pub requiere: ConjuntoEspacios,
}

pub(crate) struct LadoDePaso {
    pub espacio: IdEspacio,
    /// Casillas pegadas al paso, de este lado.
    pub frente: Vec<Posicion>,
    /// Rutas de huida desde este lado, de la más corta a la más larga.
    pub huidas: Vec<IdRuta>,
    /// El siguiente paso angosto de este lado, hacia adentro: el repliegue.
    pub repliegue: Option<IdPaso>,
}

pub(crate) struct RutaDeHuida {
    pub id: IdRuta,
    pub desde: IdEspacio,
    pub hasta: IdSalida,
    /// En orden.
    pub conexiones: Vec<IdConexion>,
    /// Los pasos angostos que cruza.
    pub pasos: Vec<IdPaso>,
    pub largo: u32,
    pub requiere: ConjuntoEspacios,
}

pub(crate) struct Salida {
    pub id: IdSalida,
    /// Casillas del borde o de la conexión de salida.
    pub casillas: Vec<Posicion>,
    pub espacio: IdEspacio,
}
```

La formación (`postura/formacion.rs:375`) hoy prueba todos los
`contexto.pasos` del escenario (`combate.rs:1083-1087`). Con `Lugares`, prueba
solo los pasos de los espacios cercanos. Eso cambia resultados: va en la etapa
5.

**El tiempo de los guardias**

```rust
/// Los conos de las rutinas, calculados una vez. La rutina ya es un ciclo fijo
/// (`Vigia::rutina`, `vigilancia.rs:76`).
pub(crate) struct CalendarioVigilancia {
    /// Por guardia: el cono en cada paso de su rutina, filtrado como en
    /// `prever_vigilancia` (privado o desconfía).
    conos: BTreeMap<IdFicha, Vec<Vec<Casilla>>>,
    /// Por casilla: (guardia, paso) que la miran.
    por_casilla: Csr<(u8, u16)>,
}

/// Cuándo se puede cruzar un paso sin ser visto (vive en la pizarra: depende
/// de qué guardias conoce el grupo).
pub(crate) struct VentanaDePaso {
    pub conexion: IdConexion,
    /// Mínimo común múltiplo de las rondas que lo miran, hasta `MAX_CICLO`.
    pub ciclo: u16,
    /// Momentos del ciclo en que se puede empezar a cruzarlo sin ser visto ni
    /// oído, contando lo que se tarda en cruzarlo.
    pub libres: Bits,
    pub vigilantes: Vec<IdFicha>,
    /// Si el ciclo se cortó en `MAX_CICLO`.
    pub aproximada: bool,
}
```

- `prever_vigilancia` (`vigilancia.rs:867`) deja de simular a los guardias
  que siguen su rutina: lee el calendario desde su paso actual. A los que
  están desviados los sigue simulando como hoy, hasta que vuelven a su
  rutina. Con los mismos conos, el resultado es idéntico.
- Los escondites (casillas que ninguna rutina mira nunca) y
  `vigilancia_alguna_vez` salen del calendario, sin simular.
- Las ventanas responden de entrada lo que hoy averigua `plazo_de_espera`
  (`planes/sigilo.rs:171`) esperando una vuelta entera (o al menos
  `ESPERA_INDISCIPLINA` pulsos): si hay paso oculto, y cuándo. Su uso en
  las decisiones cambia resultados y es de la etapa 5. Antes se mide la
  hipótesis del diseño (5.5) con el diagnóstico de esperas (4.8).

**Más adelante, con sus mecánicas**

- **Cobertura por dirección:** `[u8; 8]` por casilla donde se puede estar
  (hasta dónde se ve y si hay pared en cada dirección). Va con el disparo a
  distancia o cuando el sigilo la necesite.
- **Miradores:** candidatos con vista y lugar para varios. Reemplaza el
  recorrido de todas las casillas de `mirador` (`planes/emboscar.rs:190`).
- **Altura**, relaciones entre objetos (domina, cubre) y lo que pida el
  director: como citas nuevas, siguiendo 4.6.7.

#### 4.6.4 Corrección de la puerta

Es lo primero de la etapa 5, sola y medida. Cruzar una puerta cerrada cuesta
dos pulsos (abrir y pasar) en todas las búsquedas: las rutas físicas, las
sigilosas (dos capas de tiempo, más el costo de ser oído si corresponde), el
peligro y la postura. El costo vive en un solo lugar:

```rust
impl ClasePaso {
    /// Pulsos que cuesta el paso, dado el estado vivo de su destino.
    pub fn pulsos(&self, puerta_cerrada: bool) -> u32;
}
```

#### 4.6.5 Cotas y costo

- Rutas de huida: como mucho `MAX_HUIDAS` por espacio y por lado de paso, las
  más cortas que no comparten la primera conexión.
- Campos: uno por `Destino` fijo. Los campos por espacio o hacia destinos que
  se mueven se piden a la pizarra cuando hacen falta.
- Ventanas: ciclo de `MAX_CICLO` momentos como mucho.
- Al generar, todo el contexto del escenario más grande se calcula en 100 ms o
  menos y ocupa 4 MB o menos. Las constantes se fijan en el plan, midiendo.

#### 4.6.6 Lo que no se precalcula

- La vista completa de cada casilla: ver ya cuesta unos 2 ms por pulso en el
  palacio (2.1), y guardarla ocuparía mucha memoria.
- Las distancias entre todas las casillas: alcanza con `Lugares` y las
  búsquedas acotadas.
- El peligro y las rutas de cada ficha: dependen del pulso; son de la pizarra.

Cómo quedó Moverse (5.5, 2026-12-17):

- Un solo recorrido físico (`recorrer_fisicas`) sobre el grafo de pasos,
  con tablas por casilla y las casillas bloqueadas armadas una vez. Saca las
  casillas en orden de (costo, posición) y cada una queda fija al salir de
  la cola.
- `mapa_rutas(i)`: el mapa entero de una ficha, guardado en la pizarra con
  su clave (grafo, fichas y pulso si va en silencio) y prestado como `Arc`.
  Ya no se calcula por adelantado para cada ficha disponible.
- `recorrer_rutas(i, visitar)` y `ruta_hacia(i, meta)`: consultas que cortan
  al encontrar lo que buscan. Si el mapa está en la pizarra lo recorren en el
  mismo orden. Las usan el movimiento hacia una meta y la huida al borde:
  esta última corta al dar con un borde que tiene la mejor llegada rival
  posible entre los bordes transitables.
- `CampoDistancias` y `Lugares` no hicieron falta: con las búsquedas
  acotadas, las rutas pasaron a costar unos 2 ms por pulso en el fuerte.

Las otras familias (detalle en el plan 089):

- **El tiempo de los guardias** no usa `CalendarioVigilancia` ni
  `VentanaDePaso`: lo reemplaza `memoria_vigilancia.rs` (tramos por casilla
  y su lectura), con `simular_vigilancia` como respaldo. Los conos se
  guardan en la pizarra por (casilla, mirada) y revisión de geometría.
- **La amenaza entre grupos** reemplaza al mapa de peligro (contrato 13,
  sección 5): vías acotadas al contacto, frente y campo de salida
  (`amenaza.rs`, guardado en la pizarra por grafo, bando y versión de las
  notas).
- **El esqueleto del evaluador** (casillas, pasos y contactos) se guarda en
  la pizarra por grafo.
- **El lugar como fortaleza** (`PasoAngosto`, `LadoDePaso`, `RutaDeHuida`)
  pasa a la etapa 6.

#### 4.6.7 Cómo se suma una clase nueva

1. Un tipo de id y un vector en `ContextoTactico`, con orden determinista.
2. El momento en que se calcula y la revisión que lo invalida (4.6.2).
3. `requiere`, o, si resume el lugar entero, su versión del grupo en la
   pizarra.
4. Las condiciones vivas (puertas), que se miran en cada consulta y nunca se
   dan por cumplidas al calcular.
5. Su cota (4.6.5) y su costo medido al generar.
6. Al menos un consumidor. Lo que nadie consulta no se calcula.

### 4.9 Capa 6: la dirección (etapa 6)

Vive en `encuentros/direccion/`. Cada pulso, por bando:

1. **Plan** (`planes/`): elige qué busca el bando y los cambios de plan
   (`planes/cambios.rs`). Ofrece las decisiones del jugador.
2. **Maniobra** (`maniobras/`): `Cargar`, `Juntos`, `Pelear`, `Perseguir`,
   `AlCaido`, `PorElJefe`, `Escoltar`. Lee la pizarra y el contexto y le da
   a cada participante un encargo.
3. **Encargo** (`reparto.rs`): `Accion` (en el lugar), `Paso` o `Pasos`
   (al lado), `Ir` (casillas a las que le sirve ir) o `Tactico` (ruta del
   evaluador de postura), con su preferencia.
4. **Reparto** (`repartir_bando`): atiende por clase de prioridad (`Quieto`,
   `Sacar`, `AbrirPaso`, `Acometer`, `Linea`, `Escolta`, `Buscar`,
   `Rutina`). Sin repetir meta, reserva el próximo paso de cada uno
   (`Reservas`, `V = 1`). La carga se acompasa: quien llegaría antes espera,
   y la clase se reparte de nuevo sin él. Una pasada final hace que los
   encargos flexibles que dan contra alguien quieto vuelvan a decidir. Quien
   no consigue casilla queda «en espera» y quien no tiene camino, «sin ruta»;
   el plan lo sabe.
5. **Ejecución**: el reparto devuelve una acción por ficha; las reglas
   (capa 2) la resuelven. Los compañeros se intercambian si los dos se
   mueven; quien se queda tapa. Un guardia que choca con un intruso que no
   vio lo descubre (`Suceso::Choque`).

Invariante: ninguna ficha que puede actuar decide fuera del reparto.

### 4.7 App y terminal

- `peligro_visible()` (`combate.rs:1988`) lee `peligro(Bando::Grupo)` de la
  pizarra, sin recalcular. `encuadre.rs:574` no cambia.
- Las demás lecturas de la app (`ficha_observable`, `terreno`, `espacio_en`,
  `enterado`, `vigia`, `terreno_recordado`, `terreno_descubierto`,
  `casillas_vigiladas`, `vecinos_caminables`, `voxeles`, `punto_observable`,
  `elementos_recordados`, `direccion` y `comportamiento`) conservan sus
  firmas.
- Si `elementos` deja de ser un campo público (4.1.2), la app lo lee con un
  accesor. Las dos escrituras directas de fichas en las pruebas de la app
  (`ataque.rs:1975` y `3103`) pasan por `ficha_mut`, que sube
  `Revisiones::estado`.
- La terminal solo cambia si cambia una firma que usa.

### 4.8 Herramientas de verificación

Son de la etapa 0, salvo que se indique otra cosa.

- **`perfil`, feature del core.** `perfil::medir("fase")` devuelve una guarda
  que acumula el tiempo con esa etiqueta; `perfil::contar("consulta")` cuenta;
  `perfil::informe()` devuelve el resumen. Sin la feature no cuesta nada.
- **`medicion_pulsos`, prueba de la app con `#[ignore]`.** Variables de
  entorno: `ESCENARIOS` (nombres de `generacion/forzado.rs:238`), `PULSOS`
  (40 por defecto) y `SEMILLA`. Por escenario, informa el tiempo de
  generación, la mediana, el percentil 90 y el máximo del pulso y, con
  `perfil`, el desglose por fase. Usa la gente real de la misión
  (`partida_con_semilla`, `ataque.rs:1297`).
- **Diagnóstico de esperas.** En los escenarios de sigilo, por cada espera del
  grupo: cuántos pulsos duró y cómo terminó (con paso o sin paso oculto). En
  la etapa 5, con el calendario, suma si en el ciclo de las rondas había una
  ventana suficiente para cruzar. Sirve para confirmar o descartar la hipótesis
  del diseño (5.5) antes de cambiar las decisiones.
- **`huella_pulso(&Encuentro) -> u64`.** FNV-1a de 64 bits (base
  `0xcbf29ce484222325`, primo `0x100000001b3`) sobre, en este orden:
  - `pulso`, en little-endian;
  - el `Debug` de cada ficha, en orden;
  - el `Debug` de los sucesos del pulso, del desenlace y de la oportunidad;
  - para cada ficha, el `Debug` de `direccion(id)` y `comportamiento(id)`.

  Esos tipos no cambian en las etapas 1 a 4. Si hiciera falta cambiar uno, la
  referencia se vuelve a grabar con el motor anterior en el mismo commit.
- **Referencia de huellas.** Se graba al terminar la etapa 0, con el motor sin
  cambios: los cuatro escenarios pesados, el Descampado y todos los escenarios
  de desarrollo, con 3 semillas y 60 pulsos (o hasta el desenlace). Se
  versiona en la rama mientras dure la migración (propuesta:
  `crates/desert-tiger-app/tests/datos/huellas-combate.txt`) y se borra en la
  etapa 6.
- **Equivalencia de la perspectiva** (temporal, etapa 2). En cada pulso de las
  corridas de huellas y para cada clase de mente presente, compara la
  perspectiva con `escena_conocida_por` en todas las casillas: `celda`,
  `obstaculo_en`, `puerta_cerrada_en`, `vecinos`, `contactos`, `transitable` y
  las fichas que `puede_actuar()`. Se borra junto con `escena_conocida_por`.
- **Equivalencia del índice** (temporal, etapa 1). Compara `espacio_en`,
  `obstaculo_en`, `puerta_cerrada_en` y `vecinos` contra las versiones por
  listas, en todas las casillas de los escenarios de desarrollo.
- **`verificar_pizarra`, feature del core** (etapas 3 en adelante). En cada
  acierto de la pizarra, recalcula y compara. Si difieren, entra en pánico con
  el nombre de la entrada y las dos claves.

## 5. Contenido

Ninguna etapa cambia contenido Lua ni RON. Los puntos y las relaciones de la
etapa 5 se deducen de la geometría, no de datos escritos para el generador
(principio 2 del [diseño de
escenarios](../../diseno/encuentros-generacion-de-escenarios.md)).

## 6. Invariantes

1. **Capas.** Cada módulo usa solo los de su fila en 3.1. Se verifica con los
   `use` de cada módulo.
2. **Una sola fuente de reglas de movimiento.** Solo `mundo::terreno` define
   `suelo`, `contacto`, `vecinos`, `transitable` y `puede_ocupar`.
   `GrafoPasos` es un caché de esas funciones. Desde la etapa 5, el costo de
   cada `ClasePaso` se define solo en `contexto::pasos`.
3. **Sin copias para razonar.** Ningún código de las capas 3 a 6 llama a
   `Encuentro::clone`. `Clone` queda para las transacciones de `avanzar` y
   `aplicar_comandos` y para la app.
4. **Determinismo.** Misma semilla, mismas huellas. No se usan `HashMap` ni
   `HashSet` con `RandomState` en la lógica. Los desempates son explícitos:
   por `Posicion` (x, y, z) y después por índice de ficha.
5. **Orden del azar.** En las etapas 1 a 4, las fases y las piezas consumen
   `FuenteAzar` en el mismo orden que hoy.
6. **Equivalencia.** En las etapas 1 a 4, las huellas son idénticas a la
   referencia en todos los escenarios y semillas.
7. **Índice al día.** En toda consulta, `IndiceMundo::revision ==
   Revisiones::estructura` (`debug_assert!`).
8. **Pizarra transparente.** Con `verificar_pizarra`, todo acierto coincide con
   un cálculo nuevo.
9. **Derivados fuera de la identidad.** `Derivados` no participa del
   `PartialEq` ni del `Debug` del encuentro.
10. **La app no calcula.** Lo que dibuja sale de la pizarra.
11. **Contexto acotado.** Se respetan las cotas y el costo de 4.6.5, y toda
    clase de objeto cumple 4.6.7.
12. **Sin préstamos anidados.** La pizarra nunca calcula con su `RefCell`
    prestada.

### 4.10 Ajustes del plan 091 (2026-12-20)

Sobre la capa 6, sin cambiar sus límites:

- `reparto.rs`: `Exposicion` (rivales a dos casillas, enterados, contra
  compañeros pegados) y `acepta_exponerse`; quien no la acepta descarta metas
  y pasos expuestos. `Reservas::tapa` prohíbe cruzarse con uno de la misma
  clase. `encargo_explorar` limita, fuera de `Infiltrarse` y `Emboscar`, a
  fronteras a menos de `CERCA_DEL_LIDER` (8) del primero que explora.
- `postura/formacion.rs`: `llegadas_entre` frena en las casillas pegadas a
  un rival; `Formacion::flanco` desempata a igual proporción.
- `maniobras/cargar.rs`: `seguir_carga` acomete con todos a dos pasos o
  menos de su lugar en la línea, o con el rival en contacto.
- `planes/sigilo.rs`: el lugar para arrimarse queda en `PlanLocal::puesto`
  mientras haya un enemigo a cuatro casillas; `lugares_alrededor` deja a cada
  uno la casilla que ya tenía.

### 4.11 Ajustes del plan 092 (2026-12-21)

Reemplazan parte de 4.10. No cambian los límites de la capa 6:

- `reparto.rs`: `PeligroInmediato` reemplaza a `Exposicion`. Se arma una vez
  por bando y pulso, a pedido, en `Mapas::inmediato`. Las rutas suman
  `PESO_EXPOSICION` por cada rival de más; no quedan vetos al primer paso.
  `acepta_exponerse` decide si hay ese costo.
- `reparto.rs`: `Direccion::destinos` guarda la casilla elegida en el pulso
  anterior. A igual preferencia, `ir` la sostiene mientras siga en el conjunto.
  Una casilla donde alguien se queda no la elige nadie más
  (`Clase::toma_lugar`).
- `planes/sigilo.rs`: `Papel::Apostado` y `Papel::Acecho` llevan el centro o el
  blanco, no la casilla. `lugar_para_cargar` no guarda memoria; se retiran las
  de 4.10.
- `Encuentro::busqueda` arma los equipos y sus zonas una vez por pulso. Se
  retira `CERCA_DEL_LIDER`.
- Un aliado con el encargo `EnEspera` no cuenta como «sin ruta».
- `maniobras/perseguir.rs`: `la_fuga_se_aleja` decide si se propone y si
  termina, con `Direccion::previas`. `COMBUSTIBLE_PERSECUCION` no la agota.
  *Retirado en 4.12.*

### 4.12 Ajustes del plan 093 (2026-12-23)

Diseños: [la carga y la formación](../../diseno/combate-carga-y-formacion.md)
y [la evacuación](../../diseno/encuentros-evacuacion.md). No cambian los
límites de la capa 6:

- **Planes en vez de órdenes.** Las órdenes del jugador son planes. Se borró
  la consigna `PorElJefe`: «Por el objetivo» es el plan `PorElObjetivo`
  (`Ida`: va uno, el de menos riesgo; los demás, `Papel::Retener`). La
  maniobra del bando sigue como `TipoComportamiento::PorElJefe`
  («¡A la cabeza!»).
- **El grupo junto.** Bono por compañeros al lado, hasta +2. Una sola forma de
  elegir casilla de ataque para la carga y la pelea. Nadie levanta a un caído
  en plena pelea.
- **La carga** (`maniobras/arrime.rs`, `maniobras/cargar.rs`,
  `direccion/carrera.rs`):
  - `Arrime` (blanco, líder, destino, casillas, escondido) se guarda en
    `PlanLocal::arrime` y pasa de un plan a otro; `Papel::Arrime` reemplaza a
    `Papel::Ubicarse`. Se lanzan con `listos_para_cargar`.
  - `Carrera` guarda al lanzarse `caminos` y `contracargan`: los dos bandos
    corren por caminos fijos hasta el choque (6 pasos como mucho).
  - Mientras dura, nadie vuelve a decidir (`plan_en_la_carga`); los dos
    bandos se sueltan juntos.
  - Al chocar se registra `Suceso::ChoqueDeCarga`; la app reconoce así el
    pulso del choque y muestra la chispa con los golpes.
  - Se borraron `lugar_para_cargar`, `valor_desde`, `con_los_nuestros_en` y
    `llegada_al_contacto`.
- **La evacuación** (`maniobras/manos.rs`, `reglas/mover.rs`,
  `resultado.rs`):
  - `reparto_de_manos` decide quién carga a quién para la escolta, Salir y
    Retirada; `encargo_evacuar` solo cumple el papel `Portador`.
  - Al salir se deja afuera la persona o el tesoro; el tesoro queda con
    `fuera` y conserva su `portador` (quien lo sacó). Quien no tiene a quién
    llevar espera junto a la salida si otro va por un caído. El rescatado
    sale aunque queden caídos. Cada uno lleva una sola cosa.
  - `de_cerca`: un enemigo enterado, con su bando en alerta, a `DE_CERCA`
    (10) pasos de la salida según el mapa de peligro. Con alguien en el
    borde, caídos adentro y enemigos de cerca, `pregunta_al_borde` abre la
    evacuación incompleta; «Volver» deja a los caídos en
    `Encuentro::vuelven_por`. Con el jugador caído y enemigos de cerca se
    elige «Abandonar».
  - Se borraron `salida_retenida`, el custodio y `soltar_custodio`.
- **La persecución.** Se retira `la_fuga_se_aleja`: termina cuando todos
  usaron su impulso, o cuando ya no queda a quién perseguir (cayeron,
  salieron o se perdieron de vista). Cubre (cuenta como impulso usado) solo
  quien se queda quieto en un puesto que no toca a nadie.

## 7. Errores y validaciones

- **Fuera de límites.** `Dimensiones::casilla` devuelve `None` y ninguna
  consulta entra en pánico, como hoy `terreno`.
- **Capacidad.** Si un escenario supera lo que el índice puede representar
  (más de 65.535 elementos, espacios o conexiones, o más de 2³² casillas),
  `armar` devuelve `ErrorGeometria::Capacidad`. Con los límites actuales
  (2.6), no pasa.
- **Revisión olvidada.** `verificar_pizarra` entra en pánico con el nombre de
  la entrada y las dos claves. Sin la feature, el error se ve como una huella
  distinta.
- **Ficha sin conocimiento.** Donde hoy `escena_conocida_por` da `None`,
  `perspectiva_de` también da `None`, y cada consumidor hace lo mismo que hoy:
  el evaluador y el peligro usan `ClaseMente::Real`, y `mapa_rutas` devuelve un
  mapa vacío.

## 8. Pruebas y aceptación

Siguiendo la regla del proyecto, solo hay pruebas mínimas y críticas. Las
pruebas existentes se adaptan con cambios mínimos.

### 8.1 Unitarias (core)

- `Casilla` ↔ `Posicion`, ida y vuelta, en los bordes de las dimensiones
  máximas.
- `vecinos`, en el mismo orden que hoy, en un plano chico con escalera y con
  una diagonal junto a una puerta cerrada.
- `MapaRutas::iter`, en el orden de `Posicion`.

### 8.2 Equivalencia (temporales)

- Etapa 1: el índice contra las listas (4.8).
- Etapa 2: la perspectiva contra la copia (4.8).
- Etapas 3 y 4: las corridas de huellas con y sin `verificar_pizarra`.

### 8.3 Regresión

- Huellas idénticas a la referencia, al cerrar cada etapa de la 1 a la 4.
- Las pruebas existentes del core y de la app pasan.

### 8.4 Rendimiento

Con `medicion_pulsos`, en release, en la máquina del usuario, con
`partida_con_semilla(42)` y 40 pulsos:

| Etapa | Pulso, peor de los cuatro pesados (mediana) | Máximo | Otros |
|---|---|---|---|
| 0 (hoy) | 252 a 304 ms | 557 a 663 ms | Generación, 767 a 846 ms |
| 1 | ≤ 90 ms | ≤ 180 ms | Generación ≤ 300 ms |
| 2 | ≤ 45 ms | ≤ 90 ms | — |
| 3 | ≤ 25 ms | ≤ 50 ms | `peligro_visible` ≤ 5 ms |
| 4 | Dentro del 5 % de la etapa 3 | — | — |
| 5 | ≤ 10 ms | ≤ 25 ms | — |

El Descampado no empeora más del 5 % en ninguna etapa.

### 8.5 Capacidad (etapa 5)

Los escenarios y las métricas se fijan en el plan, antes de empezar la etapa
5, con estas métricas como mínimo:

- llegar al objetivo sin alarma;
- rescate cumplido;
- retirada cumplida;
- pulsos hasta el objetivo;
- pulsos sin progreso;
- pulsos esperando una oportunidad, y esperas que terminan sin paso oculto;
- veces que el grupo queda a la vista.

La línea de comparación es la etapa 4. Las tolerancias son las de la sección
12.

### 8.6 Prueba manual

Prueba jugable del usuario al cerrar las etapas 3 y 5.

### 8.7 Relación entre el contrato y la verificación

| Contrato | Se verifica con |
|---|---|
| 4.1 Índice y `Terreno` | Equivalencia del índice y huellas (etapa 1) |
| 4.2 Grafo de pasos | Huellas (etapa 1) |
| 4.3 Perspectiva | Equivalencia de la perspectiva y huellas (etapa 2) |
| 4.4 Pizarra | `verificar_pizarra` y huellas (etapa 3) |
| 4.5 Fases y piezas | Huellas (etapa 4) |
| 4.6 Contexto táctico | Escenarios de capacidad y prueba jugable (etapa 5) |
| 6.1 Capas | Revisión de los `use` |
| 8.4 Presupuestos | `medicion_pulsos` |

## 9. Puntos de control de la migración

No son pasos de implementación (esos van en el plan), sino lo que tiene que
ser cierto para cerrar cada etapa:

| Etapa | Empieza con | Se cierra con |
|---|---|---|
| 0 | Este contrato aprobado | Herramientas en la rama; referencia de huellas grabada con el motor sin cambios; línea base medida |
| 1 | Etapa 0 | Índice, `Terreno`, reglas genéricas y grafo real; equivalencia del índice; huellas idénticas; presupuesto 1 |
| 2 | Etapa 1 | `Perspectiva` y `MemoriaDensa`; `escena_conocida_por` y `ContextoNavegacion` retirados; equivalencia de la perspectiva; huellas idénticas; presupuesto 2 |
| 3 | Etapa 2 | Pizarra completa; `Mapas` y las construcciones repetidas retirados; la app lee de la pizarra; huellas idénticas con y sin `verificar_pizarra`; presupuesto 3; prueba jugable |
| 4 | Etapa 3 | Pulso por fases y piezas por acción; huellas idénticas; presupuesto 4 |
| 5 | Etapa 4 y tolerancias confirmadas | Primero la puerta; después, el contexto por familias (moverse, el tiempo de los guardias y el lugar como fortaleza), en el orden que indique la medición. Escenarios de capacidad dentro de tolerancia; presupuesto 5; prueba jugable |
| 6 | Etapa 5 | Dirección nueva (PLAN-2026-090): pruebas de capacidad, detectores de trabas, banco dentro de tolerancia, presupuesto 5 y prueba jugable |
| 7 | Etapa 6 | Limpieza; contratos 12, 13 y 15 actualizados; referencia de huellas y pruebas temporales borradas |

## 10. Riesgos

| Riesgo | Mitigación |
|---|---|
| La perspectiva no es exacta. Sutilezas: las columnas de umbral usan los vecinos reales (dependen de las puertas reales), los elementos recordados pueden estar en otra posición que los reales (solo con comandos), las conexiones no se filtran y existe el caso `Real` | Equivalencia de la perspectiva consulta por consulta; la clave de `vistas` incluye `puertas` |
| Cambiar `BTreeMap` por vectores cambia el orden de recorrido | `Casilla` sin `Ord`; `en_orden_de_posicion`; huellas |
| El orden del azar cambia al dividir el pulso (etapa 4) | Invariante 5; huellas |
| Una entrada de la pizarra queda vieja | Claves explícitas; `estado` por fase; `verificar_pizarra` |
| Un préstamo anidado de la `RefCell` causa un pánico | Invariante 12 |
| Memoria: índice de unos 0,5 MB por encuentro y grafos de alrededor de 1 MB por mente | Aceptable con los límites actuales; se mide en la etapa 3 |
| `RefCell` hace que `Encuentro` no sea `Sync` | No hay hilos (2.6). Si hicieran falta, `OnceLock` o `Mutex` |
| El contexto crece con objetos que nadie usa | Toda clase nueva cumple 4.6.7: consumidor, cota y costo medido |
| Se sigue cambiando el combate en la rama vieja y se generan conflictos | Mientras dure la migración, lo nuevo del combate se implementa sobre esta rama |

## 11. Puntos de extensión

- **Pasos nuevos.** `ClasePaso::{Salto, Trepar, Nado, Caida}`, con un
  `PerfilMovimiento` de quien se mueve (habilidades, carga, heridas) y
  `costo(clase, perfil) -> Option<Costo>` en `contexto::pasos`. Las reglas van
  en `reglas/`.
- **Disparo.** `reglas/disparar.rs`; en la pizarra, una `AmenazaDistancia` por
  bando (desde qué casillas puede tirar un rival y en cuántos pulsos llega a
  ellas); en el contexto, la cobertura por dirección y la altura (4.6.3).
- **Facciones.** `Bando` gana variantes o ids, y `ClaseMente`, una clase por
  facción. La pizarra ya está ordenada por bando.
- **Visión por personaje.** Una `MemoriaDensa` por ficha sobre la de su bando
  y `ClaseMente::Personal(IdFicha)`.
- **Clases nuevas de contexto.** Relaciones entre objetos (domina, cubre),
  puntos de reagrupamiento y lo que pida el juego, siguiendo 4.6.7.
- **Director dramático.** Lee el `ContextoTactico` y la pizarra, y actúa a
  través de planes y comportamientos, nunca escribiendo el mundo directamente.
- **Ciudades grandes.** Los índices ya usan `u16` y `u32`; subir los límites de
  2.6 no cambia los tipos. Búsqueda jerárquica de lugares a casillas.

## 12. Preguntas bloqueantes

1. **Bandos** (confirmado 2026-12-16). `Bando` deja de ser un enum de dos
   valores: es un id (`Bando(u16)`), con `Bando::GRUPO` y `Bando::LUGAR` por
   defecto. Mentes y pizarra se indexan por `Bando`; un bando comparte una sola
   `MemoriaDensa`. Se puede crear un bando y mover una ficha a otro a mitad del
   encuentro (sube `Revisiones::conocimiento`). `Ficha::aliado` se conserva
   en las etapas 1 a 4 para las huellas; su reemplazo por `Bando` queda para
   después de la 6.
2. **Tolerancias** (confirmado): 20 semillas, como mucho 2 peores por métrica,
   tiempo hasta el objetivo +10 % como mucho; ajustable.
3. **Revisión externa.** El usuario pidió que alguien más revise este contrato
   antes de implementarlo. Sin esa revisión y sin su visto bueno, no se escribe
   el plan ni se toca código.
