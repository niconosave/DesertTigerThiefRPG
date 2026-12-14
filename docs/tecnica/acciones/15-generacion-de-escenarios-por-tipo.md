# Generación de escenarios por tipo: contrato técnico

| Campo | Valor |
|---|---|
| Estado | Aprobado por el usuario (2026-12-09); etapas 1 a 4 implementadas |
| Versión | 0.3 |
| Fecha | 2026-12-09 |
| Diseño | [Encuentros: generación de escenarios por tipo](../../diseno/encuentros-generacion-de-escenarios.md) |
| Modifica | [Contrato 12](./12-base-espacial-y-planes-encuentros.md), sección 6 (generación y traducción de escenarios) |
| Plan | [Hoja de ruta de la generación de escenarios](../../planes/generacion-de-escenarios.md) |

## 1. Propósito y alcance

Este contrato traduce a Rust el [diseño de la generación por
tipo](../../diseno/encuentros-generacion-de-escenarios.md). Fija los módulos,
los tipos, la API entre el core y la app, los invariantes, los errores y cómo
se verifica cada cosa. No contiene pasos de implementación: esos están en la
[hoja de ruta](../../planes/generacion-de-escenarios.md).

**Incluye:**

- La deducción de misiones, del tipo de escenario y de los participantes a
  partir del `Mundo`.
- La semilla por lugar.
- La receta como etapa separada, con herramientas de dibujo.
- El análisis de vigilancia y la colocación.
- Los cambios de contenido (`GuardiaDe`, `guerrero`) y la eliminación de
  `encounters.ron`.
- El reemplazo de `Escenario` por `TipoEscenario` en el core, la app y la
  terminal.
- El retiro de las recetas actuales, que se guardan como referencia fuera del
  código.

**Excluye**, con su punto de extensión en la sección 10:

- la construcción modular del [doc 29](../componentes/29-escenarios-volumetricos-modulares.md);
- los requisitos de escenario pedidos por eventos narrativos;
- los personajes genéricos;
- el comportamiento en combate de los presentes, que se diseña aparte antes
  de la etapa 6.

Las formas concretas de cada receta nueva (sección 4 del diseño) se fijan en
el plan de la etapa 5, después de que el usuario las revise. Este contrato
solo define qué tiene que entregar una receta.

## 2. Responsabilidades

| Crate | Responsable de | No hace |
|---|---|---|
| `desert-tiger-core` | Deducir misiones, tipo, ambientación y participantes; construir, analizar, poblar y validar el escenario; producir el `Encuentro`. | No conoce claves de contenido, archivos ni textos de presentación. |
| `desert-tiger-app` | Guardar la semilla de la partida; derivar la semilla del lugar con su clave; ofrecer las misiones según el estado del jugador; armar la `Situacion`; presentar el tipo y los textos. | No decide el tipo, los participantes ni la geometría. |
| `desert-tiger-terminal` | Mostrar el nombre del tipo de escenario. | No interpreta el tipo para otra cosa. |

Ninguna de las tres capas puede tener ramas por un lugar, un actor o un objeto
concretos (invariante I1).

## 3. Módulos del core

`encuentros/generacion.rs` pasa a ser un directorio:

| Módulo | Contenido |
|---|---|
| `generacion/mod.rs` | `Encuentro::generar`: orquesta la cadena, los reintentos y la validación final. |
| `generacion/mision.rs` | `Situacion`, `Mision`, `misiones_posibles` y el responsable de cada misión. |
| `generacion/vocabulario.rs` | Las claves de características que el generador reconoce (sección 5). Es el único lugar del código con esas cadenas. |
| `generacion/tipo.rs` | `TipoEscenario`, `Terreno`, `Asentamiento`, `Ambiente`, y las tablas de deducción. |
| `generacion/plano.rs` | `Plano`, `Zona`, `Punto` y las herramientas de dibujo. |
| `generacion/recetas/` | Una receta por terreno y por asentamiento. `prueba.rs`, que solo se compila en las pruebas, tiene los mapas fijos de 8.3. |
| `generacion/analisis.rs` | `Analisis`: pasos, accesos, puestos, lugar del jefe y del blanco. |
| `generacion/participantes.rs` | `Papel`, `Participante` y las reglas de presencia. |
| `generacion/colocacion.rs` | Posiciones iniciales de cada ficha. |

`azar.rs` (en la raíz del core) suma un generador derivable (sección 4.3).

`vigilancia.rs` conserva `Puesto` y `apostar`. Pierde `puestos_de_guardia`,
que pasa a ser el resultado del análisis.

## 4. Tipos y API

### 4.1 Misión y situación

```rust
/// Lo que el grupo vino a hacer.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Mision {
    Matar(IdActor),
    Rescatar(IdActor),
    Robar(IdObjeto),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Situacion {
    pub lugar: IdLugar,
    /// El jugador y los integrantes vivos del grupo, en ese orden.
    pub grupo: Vec<IdActor>,
    pub mision: Mision,
}

/// Misiones que el mundo admite en el lugar del grupo, ordenadas.
pub fn misiones_posibles(mundo: &Mundo, grupo: &[IdActor]) -> Vec<Mision>;
```

`misiones_posibles` aplica las reglas de la sección 5 del diseño:

- `Matar(a)`: `a` está en el lugar, no está muerto y no es del grupo.
  Tampoco es prisionero (`PrisioneroDe`): a un prisionero se lo rescata
  (precisión de la etapa 4, como hacía la app).
- `Rescatar(a)`: además, `a` es `PrisioneroDe` o `EsclavoDe` de alguien.
- `Robar(o)`: `o` está en el lugar, tiene la característica `tesoro` y no lo
  lleva nadie del grupo.

Las condiciones del jugador (estar en un colectivo, cautivo, muerto o
incapacitado) siguen en la app, porque son del estado de la sesión.

**Estado tras la etapa 2.** El tipo se llama `SituacionMision`, porque
`encuentros::Situacion` ya existe y es la situación de los planes de
combate. `responsable` es público: la app lo usa para saber quién tiene al
cautivo en un rescate. `misiones_posibles` llega en la etapa 4.

El **responsable** de la misión es quien la defiende y manda:

| Misión | Responsable |
|---|---|
| `Matar(a)` | `a` |
| `Rescatar(a)` | El destino de la primera relación `PrisioneroDe` o `EsclavoDe` de `a`, por orden de id de relación |
| `Robar(o)` | Quien lleva `o` (`LlevadoPor`); si nadie, quien `Gobierna` el lugar (el de menor id si hay más de uno); si nadie, ninguno |

Después, el responsable sube a su **señor de la casa** (2026-12-13): mientras
sea origen de una relación `GuardiaDe` o `Sirviente` hacia un actor que está
en el lugar, pasa a ser ese actor (el de menor id si hay más de uno; se corta
si vuelve a uno ya visto). Al matar a alguien que no es el señor, manda el
señor (`lider_defensores`), como al robar o rescatar, y el objetivo es un
defensor más.

### 4.2 Tipo y ambientación

```rust
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Terreno { Calles, Bosque, Ladera, Costa, Pantano, Ribera, Descampado }

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
/// `GranPuerto`: plan 071, código 3 en `TipoEscenario::codigo`.
/// `Fuerte`: plan 072, código 4.
pub enum Asentamiento { Ninguno, Palacio, Campamento, GranPuerto, Fuerte }

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TipoEscenario {
    pub terreno: Terreno,
    pub asentamiento: Asentamiento,
}

/// Rasgos del lugar que no deciden el tipo, pero sí el aspecto.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Ambiente {
    Arido, Rocoso, Sombreado, RiscoEstrecho, Puerto, Mercado,
    /// Agua que se puede vadear: el vado de la ribera, más franjas en el pantano.
    AguasSomeras,
    Caudaloso,
    Fertil,
    /// Un río: lo usa el bosque, porque la ribera ya lo es.
    Fluvial,
    /// Plan 070: el lugar da al mar.
    Costero,
    /// Plan 070: una ciudad grande; tiene barrio ordenado y puerto.
    Ciudad,
    /// Plan 072: `fortificado`; el fuerte es más grande.
    Fortificado,
}

pub(crate) fn deducir_tipo(mundo: &Mundo, situacion: &Situacion) -> TipoEscenario;
pub(crate) fn ambientacion(mundo: &Mundo, lugar: IdLugar) -> BTreeSet<Ambiente>;
```

Las reglas son las tablas de la sección 3.2 del diseño, escritas como arreglos
de filas `(condición, resultado)` que se recorren en orden. Agregar una regla
es agregar una fila.

«Tiene gente propia en el lugar» quiere decir: algún actor del lugar es
`GuardiaDe` o `Sirviente` del responsable.

`TipoEscenario::codigo() -> u64` da un número fijo por combinación, escrito
explícitamente (no derivado del orden de las variantes), para que reordenar el
`enum` no cambie las semillas.

### 4.3 Semillas

```rust
// azar.rs
/// SplitMix64: reproducible, sin dependencias y estable entre versiones.
pub struct AzarDerivado { estado: u64 }
impl AzarDerivado { pub fn nuevo(semilla: u64) -> Self; }
impl FuenteAzar for AzarDerivado { /* elección uniforme por rechazo */ }

/// Combina dos valores en una semilla nueva (finalizador de SplitMix64).
pub fn mezclar(a: u64, b: u64) -> u64;
/// Huella estable de un texto (FNV-1a de 64 bits).
pub fn huella(texto: &str) -> u64;
```

- La `Partida` guarda `semilla: u64`: la de `ConfiguracionPartida` o, si no
  vino, la que se sacó del sistema.
- La app calcula `semilla_lugar = mezclar(semilla, huella(clave_lugar))` con la
  clave del lugar en el catálogo de claves. Usar la clave, y no el `IdLugar`,
  hace que agregar lugares al contenido no cambie los escenarios de los demás.
- El core calcula `mezclar(semilla_lugar, tipo.codigo())` y con eso crea el
  `AzarDerivado` del escenario.
- **Los participantes** usan otra fuente: la que la app crea en cada ataque,
  como hoy.

No se agrega ninguna dependencia: el core sigue sin dependencias externas.

### 4.4 Plano y herramientas de dibujo

La receta escribe sobre un `Plano`, que es todo lo que el escenario sabe antes
de tener participantes:

```rust
/// Rectángulo de la planta, con los extremos incluidos.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Zona { pub x0: u16, pub y0: u16, pub x1: u16, pub y1: u16 }

/// Lugares con significado que toda receta de asentamiento deja.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub(crate) enum Punto { Honor, Tesoro, Cautiverio }

pub(crate) struct Plano {
    pub ancho: u16,
    pub alto: u16,
    pub altura: u16,
    pub celdas: Vec<Celda>,
    pub elementos: Vec<ElementoLocal>,
    /// Espacios y conexiones; los pasos los completa el análisis.
    pub contexto: ContextoLocal,
    pub puntos: BTreeMap<Punto, Posicion>,
    /// Salida del grupo, en un borde.
    pub entrada: Posicion,
    pub espacio_entrada: IdEspacio,
    /// Espacio donde están el jefe y el blanco.
    pub espacio_blanco: IdEspacio,
}
```

Herramientas, como métodos de `Plano`:

| Método | Qué hace |
|---|---|
| `nuevo(ancho, alto, altura)` | Plano vacío dentro de `MAX_ANCHO`, `MAX_PROFUNDIDAD` y `MAX_ALTURA`. |
| `rellenar(zona, celda)` | Escribe la columna de cada casilla: `Suelo` en z 0; `Muro` de z 0 a 2; `Vacio` deja la columna vacía. Es la misma convención de hoy. |
| `dispersar(celda, zona, porcentaje, respetar, azar)` | Pone `celda` en un porcentaje de las casillas de `zona`, salteando las de `respetar`. |
| `espacio(nombre, zona) -> IdEspacio` | Registra un espacio. |
| `conexion(desde, hasta, recorrido) -> IdConexion` | Registra una conexión. |
| `muro_con_aberturas(linea, aberturas, separa) -> Vec<IdConexion>` | Un muro con huecos; cada hueco es una conexión entre los dos espacios de `separa`. |
| `puerta(conexion) -> IdElementoLocal` | Una `PuertaManual` cerrada sobre la conexión. |
| `plataforma(zona, z, apoyos)` | Suelo elevado y sus pilares. |
| `escalera(recorrido, separa) -> IdConexion` | Los escalones con su apoyo y la conexión vertical. |
| `punto(punto, posicion)` | Registra un `Punto`. |

Las herramientas no se adaptan a lo que ya hay: la receta es responsable de no
pisarse. La validación final detecta lo que quede mal.

Cada herramienta se agrega con la primera receta que la usa. Las recetas
actuales no necesitan `dispersar` (el recinto conserva su propio sorteo de
muros, para no cambiar el orden en que saca del azar).

**Transitorio.** Mientras existan las recetas actuales, `Plano` lleva también
`referencias: Vec<(String, Posicion)>` con los nombres de hoy (`brecha_norte`,
`paso_sur`, `puesto_jefe`, …), que el encuentro sigue exponiendo a Lua. Se van
con esas recetas.

**Estado tras la etapa 1.** `Plano` existe con `referencias` y un segundo campo
transitorio, `conocidos: BTreeSet<IdEspacio>`: los espacios que el grupo conoce
al empezar, que la etapa 3 reemplaza por lo que se ve desde la entrada.
`espacio_entrada` y `espacio_blanco` llegan con el análisis (etapa 3), y
`Punto` solo tiene `Honor` hasta que una receta deje los demás. Las
herramientas implementadas son `nuevo`, `rellenar`, `espacio`, `conexion`,
`plataforma`, `escalera` y `punto`, más `poner` para escribir una sola celda;
`muro_con_aberturas`, `puerta` y `dispersar` se agregan con la primera receta
que las use, porque las recetas actuales numeran sus conexiones a mano.

**Niveles (etapa 5).** Para que haya subsuelo, el plano tiene un **nivel
del suelo**: la z de la losa sobre la que se camina en la calle.

```rust
pub(crate) struct Plano {
    // …
    /// z de la losa de la planta baja; 0 si no hay nada debajo.
    pub nivel: u16,
}
```

- `nuevo(ancho, alto, altura)` deja `nivel` en 0, como hoy, y
  `con_subsuelo(nivel)` lo sube. Con `nivel` mayor que 0, todo lo que está
  debajo es tierra maciza (`Suelo`) hasta que se excava.
- `rellenar` escribe relativo a `nivel`: `Suelo` llena la columna de z 0 a
  `nivel`; `Muro` va de z 0 a `nivel + 2`. Con `nivel` 0 es la convención de
  siempre.
- Un nivel caminable necesita su losa y dos celdas de aire encima, así que
  entre dos losas hay tres z. El palacio usa `nivel` 3: el canal y el
  calabozo caminan en z 1, la planta baja en z 4 y el primer piso en z 7,
  con `altura` 10.

Herramientas nuevas, que se agregan con la receta que las usa:

| Método | Qué hace |
|---|---|
| `con_subsuelo(nivel)` | Sube el nivel del suelo y llena de tierra lo que queda debajo. |
| `excavar(zona, piso)` | Vacía la columna entre `piso` y `nivel`: deja la losa en `piso`, aire encima y la losa de `nivel` como techo. |
| `levantar(zona, hasta)` | Muro desde el suelo de la zona hasta la z `hasta`, para las paredes de más de un piso. |
| `espacio_entre(nombre, zona, z0, z1)` | Como `espacio`, pero solo entre esas alturas, para espacios apilados (un ala y su primer piso, el calabozo debajo). `espacio` sigue ocupando toda la altura. |
| `muro_con_aberturas` y `puerta` | Los de la tabla de arriba, con la primera receta que los usa. |

El movimiento, la vista y el análisis ya trabajan por posición en tres
dimensiones: las escaleras son conexiones, y la vista no cruza de un nivel a
otro. Por eso un guardia en el primer piso no ve el patio. Ver entre niveles
(una galería que mira hacia abajo) queda fuera del alcance de la etapa 5.

**Estado tras el plan 063.** Precisiones de la implementación
(`generacion/plano.rs`):

- Lo que queda debajo de la losa es **roca** (`Solido(Piedra)`), no `Suelo`:
  es opaca, y así nadie ve a través de la tierra hacia el calabozo o el canal.
- `rellenar` con `Suelo` deja la roca debajo, la losa en `nivel` y aire hasta
  `nivel + 2`; con `Muro` llena de z 0 a `nivel + 2`; cualquier otra celda deja
  aire.
- `muro_con_aberturas(linea, hasta, aberturas, separa)` recibe también la
  altura del muro. Cada abertura deja la losa, dos celdas de aire y el dintel
  encima. `puerta` solo acepta una conexión de una casilla.
- `escalera` vacía el hueco de cada escalón (de su z a z + 2) antes de poner
  el apoyo, para poder bajar a través de una losa.
- **Orientación.** Las recetas se dibujan en una orientación canónica, con la
  entrada al oeste, y al final `orientar(azar)` elige una de las ocho
  (`girar` un cuarto de vuelta y `reflejar`). Mueve celdas, elementos,
  espacios, conexiones, puntos y entrada juntos. Así la entrada cae en
  cualquier borde sin que cada receta lo resuelva.
- **El muro es del espacio de afuera.** Cada muro, con sus aberturas y
  puertas, pertenece al espacio más cercano a la entrada. Ver una puerta no
  descubre la sala de atrás: se la descubre al cruzarla o al verla por el
  hueco abierto. Es una convención de las recetas y del análisis.

**Alturas al aire libre (plan 064).** La ladera tiene terrazas a distintas
alturas sin nada encima ni debajo:

| Método | Qué hace |
|---|---|
| `rellenar_sobre(zona, celda, piso)` | Como `rellenar`, pero con la losa en `piso` en vez de en `nivel`: `Suelo` deja roca debajo, la losa en `piso` y dos celdas de aire; `Muro` llena de z 0 a `piso + 2`. `rellenar(zona, celda)` es `rellenar_sobre(zona, celda, nivel)`. |

- Las alturas se separan por **desniveles de dos z**: de una terraza a la
  vecina no se pasa caminando. Se cruza por **rampas**, que son `escalera`
  de tres casillas (abajo, el escalón y arriba).
- `nivelar(nivel)` fija el nivel del suelo sin escribir celdas
  (`con_subsuelo` la usa y además llena de roca). Un asentamiento sobre una
  ladera lo usa con la altura de su recinto, para que `rellenar`, `levantar`
  y `muro_con_aberturas` dibujen sobre su suelo. La ladera de alrededor se
  dibuja antes con `rellenar_sobre`.
- `sembrar(zona, porcentaje, respetar, azar)` elige las casillas que
  `dispersar` rellena; la ladera la usa para poner cada roca sobre su
  altura.

**Plan 069: agua.** El agua es una celda propia, con su clase:

```rust
pub enum Celda { Aire, Suelo, Muro, Solido(MaterialLocal), Vacio, Agua(Agua) }

pub enum Agua { Mar, Rio(Rumbo), Estancada }
/// Hacia dónde corre un río.
pub enum Rumbo { Norte, Sur, Este, Oeste }
```

- Una columna de agua es el fondo (`Suelo`) y encima las celdas `Agua`, tantas
  como su profundidad.
- **Dónde se para una ficha.** Sobre una celda sólida, con la casilla de la
  ficha en `Aire` o `Agua` y la de encima en `Aire`. Así se camina con
  profundidad 1 y no con 2, porque el agua tapa la cabeza.
- El agua no tapa la vista ni la luz.
- `Plano::inundar(zona, fondo, profundidad, agua)` deja la losa en `fondo` y
  `profundidad` celdas de agua encima. Con agua honda, el fondo queda por
  debajo de la tierra, así que en esos mapas la tierra se dibuja una casilla
  más arriba (`Fondo::losa`). La superficie del agua queda a la altura de los
  pies en la tierra.
- `girar` y `reflejar` giran también el `Rumbo` de los ríos.

### 4.5 Recetas

```rust
pub(crate) fn construir(
    tipo: TipoEscenario,
    ambiente: &BTreeSet<Ambiente>,
    azar: &mut dyn FuenteAzar,
) -> Result<Plano, ErrorEncuentro>;
```

- Una receta no recibe la misión ni los participantes. El plano de un lugar
  depende solo de `(tipo, ambiente, semilla)` (invariante I2).
- Toda receta de asentamiento deja los tres `Punto`. Las recetas de terreno sin
  asentamiento dejan al menos `Honor`, que es donde va el blanco.
- **Hasta la etapa 5**, `construir` usa las recetas actuales (`legado.rs`)
  según esta tabla. El descampado no tiene ninguna parecida, así que estrena
  su receta nueva en la etapa 2, con la forma de la sección 4.1 del diseño. Es
  la primera receta que usa `dispersar`.

| Tipo | Receta |
|---|---|
| Descampado + Ninguno | Descampado (nueva) |

  El recinto y DosAlturas no corresponden a ningún tipo: desde la etapa 2 solo
  los usan las pruebas.

  **Estado tras la etapa 2.** Las recetas actuales se identifican con
  `RecetaLegado`, y `Receta` es `Legado(RecetaLegado)` o `Descampado`. Los
  puestos de guardia de cada receta actual están en `legado.rs`, junto a su
  receta; el descampado no tiene puestos. `deducir_tipo` y `ambientacion` son
  públicos, porque la app y sus pruebas los usan. Mientras exista la
  colocación transitoria, el plano depende de los participantes: la receta
  deja sus casillas libres. El descampado mide 31 × 17 por esa misma razón, y
  `dispersar` recibe las zonas que no puede tocar.
- **Desde la etapa 5**, cada terreno tiene su receta, y el asentamiento se
  dibuja encima: el palacio en el lado opuesto a la entrada, el campamento en
  el centro del mapa (diseño 4.2). La etapa se hace en cuatro planes, por lo
  que se juega:

| Plan | Recetas nuevas | Lugares que cambian |
|---|---|---|
| 063 | Calles y palacio | Nuris, Zarabad |
| 064 | Ladera y campamento; mapas grandes en la terminal | Lomas de Anir (Kazir, Tamin) |
| 065 | Bosque, costa, ribera y pantano, cada uno con su campamento | Los que el mundo tenga de esos terrenos |
| 066 | Ninguna: se borran las recetas actuales | — |

  Mientras tanto, `Receta` suma una variante por receta nueva, y la tabla de
  arriba pierde la fila que cada plan reemplaza. En el plan 066 las recetas
  actuales salen del código, y las pruebas pasan a mapas fijos de prueba
  (sección 8.3). Antes de
  borrarlas se guardan como referencia en
  `docs/referencia/escenarios-viejos/`: `legado.rs` tal como quedó y un
  dibujo en texto de cada mapa. Fuera de los crates no se compilan, así que
  el juego no puede usarlas.
- **Lo que toda receta nueva garantiza**, y las pruebas comprueban para
  muchas semillas:
  - el plano pasa la validación, y los `Punto` del tipo se alcanzan
    caminando desde la entrada;
  - un asentamiento tiene al menos dos accesos al espacio del blanco desde la
    entrada; el palacio, tres entradas distintas desde la calle (principal,
    servicio y alcantarilla);
  - las mismas `(tipo, ambiente, semilla)` dan el mismo plano.

  **Estado tras el plan 063.** `Receta` suma `Calles` y `Palacio`
  (`recetas/calles.rs` y `recetas/palacio.rs`); cualquier asentamiento sobre
  calles que no sea palacio usa las calles. Las recetas `Ciudad` y `Palacio`
  de `legado.rs` quedan para las pruebas hasta el plan 066, que las
  reemplaza por los mapas de prueba (8.3).

  - **Calles.** Mapa de 36 a 44 × 22 a 28. Manzanas macizas de 4 a 7
    casillas separadas por calles de 1 a 3; la plaza es una manzana de la
    mitad del fondo, con `Honor` en el centro. Con `puerto` o `muelle`, una
    franja de agua y un malecón en un borde; con `mercado`, puestos en la
    plaza. La entrada queda en la calle más cercana al medio del borde de
    entrada, y la orientación la lleva a cualquier borde.
  - **Palacio.** Sobre las calles, con `nivel` 3 y `altura` 10. Muro
    exterior; vestíbulo detrás de la puerta principal; patio abierto que el
    vestíbulo cruza por tres huecos; columnas; dos alas con galerías y de una
    a tres salas, la última de una de ellas es la cámara del tesoro (con
    puerta); sala de honor al fondo del patio. Puerta principal y acceso de
    servicio con `PuertaManual`. La reja de la alcantarilla (con puerta) da a
    un canal en z 1, y el canal al calabozo, que sube a la planta baja.
    Primer piso sobre un ala, con una escalera desde la primera sala del ala
    y otra hasta la sala de honor. `Tesoro` va en la cámara o en el primer
    piso, según la semilla; `Cautiverio`, en el calabozo.
  - Las pruebas recorren 48 semillas por cada combinación de ambientes:
    validez, puntos alcanzables, la entrada en distintos bordes, más de un
    camino a `Honor`; en el palacio, además, que se llegue a `Honor`
    quitando cualquiera de las tres entradas, que haya un camino que no pisa
    el patio, casillas caminables en los tres niveles y que se pueda bajar
    del primer piso quitando cualquiera de sus escaleras.

  **Plan 064.** `Receta` suma `Ladera` y `Campamento` (`recetas/ladera.rs`
  y `recetas/campamento.rs`). «Ladera + Campamento» usa el campamento nuevo;
  los campamentos de los demás terrenos siguen con la receta legada hasta el
  plan 065.

  - **Ladera.** Mapa de 36 a 44 × 22 a 28 y `altura` 8. Dos o tres alturas
    (losas en z 0, 2 y 4) en franjas de borde irregular. La semilla decide
    si suben hacia el fondo, bajan o corren de costado respecto de la
    entrada. Cada borde entre alturas tiene de dos a tres rampas, de dos
    casillas de ancho, o de una con `riscoEstrecho`. Rocas sueltas, el doble
    con `rocoso`. La entrada está en el medio del borde oeste, y `Honor` al
    fondo, del lado opuesto, sobre la altura que caiga ahí. Dos espacios,
    como en las calles: la mitad de la entrada y la del fondo. Las alturas
    no son espacios, porque sus bordes no son rectos. Cada tramo de la
    línea entre las dos mitades es una conexión, y cada rampa también.
  - **Campamento.** Una ladera de 46 a 52 × 30 a 32 con un recinto de 19 a
    21 × 15 a 16 en el centro, nivelado a la altura que cae en su centro
    (`nivelar`). Con
    tres alturas, el centro cae en la del medio, así que afuera nada queda
    a más de dos z del recinto.
    - Un **barranco** sin fondo de dos casillas rodea el recinto.
    - De dos a tres **pasos**, en lados distintos: un puente de dos
      casillas sobre el barranco, de dos de ancho, o de una con
      `riscoEstrecho`. Si la ladera del otro lado está a otra altura, el
      puente sigue en una rampa.
    - Adentro, dejando libres las dos casillas junto al barranco para
      rodear todo hasta cualquier paso:
      - la **fogata**, una casilla maciza cerca del centro, con `Honor` al
        lado y tres casillas libres hasta el corral y la tienda del jefe;
      - la **tienda del jefe**, hueca, con una abertura hacia la fogata y
        `Tesoro` adentro, en una mitad;
      - el **corral**, con una abertura hacia el centro y `Cautiverio`
        adentro, en la otra punta;
      - **tiendas macizas** de 2 × 2 que tapan la vista.
    - Espacios: la tienda del jefe, el corral y el recinto son el
      asentamiento; el resto del mapa, barranco y puentes incluidos, es la
      ladera.
  - Pruebas de la ladera: validez, `Honor` alcanzable, caminables en cada
    altura, `Honor` alcanzable quitando cualquier rampa, rampas de una
    casilla con `riscoEstrecho`, entrada en distintos bordes, mismo plano
    con la misma semilla.
  - Pruebas del campamento: validez, los tres `Punto` alcanzables, `Honor`
    alcanzable quitando cualquier paso, todo camino a `Honor` cruza un paso,
    el corral más lejos de la fogata que la tienda del jefe, mismo plano con
    la misma semilla.

  **Plan 065.** Cada terreno tiene su receta, y el campamento se dibuja
  sobre cualquiera de ellos salvo las calles. Todas las recetas de terreno
  arman primero un **fondo** (`recetas/fondo.rs`): la altura del piso de
  cada casilla o un hueco (agua o barranco), los obstáculos (rocas, troncos)
  y las rampas. Después lo dibujan. El campamento pide el fondo de su
  terreno con la zona del centro libre, lo modifica y lo dibuja.

  - **Bosque** (36 a 44 × 22 a 28). Troncos de una casilla, de 12 cada cien
    casillas, 20 con `sombreado`. Tiene de dos a cuatro claros sin troncos y
    una o dos sendas libres que cruzan desde el borde de la entrada hasta el
    del fondo. Con `fluvial`, antes de los troncos se traza el río de la
    ribera, con su vado si hay `aguasSomeras`.
  - **Costa** (36 a 44 × 30 a 34). Agua a lo largo de un borde lateral, con
    una orilla irregular de 8 a 12 casillas de fondo y una o dos entradas de
    agua. Rocas sueltas y bajas (de una casilla de alto), de ninguna a 4
    cada cien casillas, el doble con `rocoso`. Sin árboles. Con `muelle` o `puerto`, un
    muelle de una casilla que entra en el agua.
  - **Ribera** (36 a 44 × 22 a 28). Un río de 3 a 4 casillas, de 5 a 7 con
    `caudaloso`.
    - Sin vado, corre a lo largo de un borde lateral.
    - Con `vado` o `aguasSomeras`, cruza el mapa entre la entrada y el
      fondo, y el vado, de tierra y 2 o 3 casillas de ancho, es el único
      paso.
    - Troncos en las orillas (a 3 casillas del agua o menos), salvo frente
      al vado: 8 cada cien casillas, 14 con `fertil` y 1 en tierra árida
      (`Arido`). En el resto del mapa, troncos sueltos: 2 cada cien, 3 con
      `fertil` y ninguno en tierra árida.
  - **Pantano** (36 a 44 × 22 a 28). Agua, con islotes de tierra firme
    unidos por franjas de una casilla. El islote de la entrada está en su
    borde, y el del blanco al fondo. Los islotes se unen en cadena hasta
    alcanzarse todos, y con `aguasSomeras` se suman franjas de más.
  - En el bosque, la costa, la ribera y el pantano hay dos espacios, como en
    la ladera, y `Honor` va al fondo, sobre tierra.
  - **Campamento** sobre cualquier terreno que no sea calles. La barrera
    ocupa el mismo anillo de dos casillas alrededor del recinto y depende
    de la defensa, `Receta::Campamento(Terreno, Defensa)`. La defensa sale
    del responsable de la misión (el dueño del campamento): `Cavada` si
    tiene la característica `estratega`, `Elevada` si no.
    - `Cavada`: si hay río (`Fluvial`, o el terreno es la ribera), fuera de
      la ladera, un foso de agua honda y estancada, con un arroyo de agua
      baja (profundidad 1) que sale del agua más cercana del terreno, el
      río, y zigzaguea hasta el foso, corriendo hacia él. El foso tiene
      profundidad 2: no se cruza a pie; si no, un barranco. Los pasos son puentes secos.
    - `Elevada`: el anillo es tierra a la altura del centro y el recinto,
      una loma un nivel más alta. Cada carril de un paso es una escalera de
      dos escalones (la barranca) del anillo al borde del recinto; el anillo
      es del espacio de afuera.
    - No hay cerco: la maleza vuelve con las plantas (plan 073).

    En la costa y la ribera, el agua del terreno no entra en la zona del
    campamento: el río corre a lo largo de un borde. En el pantano, la zona
    del campamento es un islote más.

  **Plan 072.** El fuerte, `recetas/fuerte.rs`.

  - **Regla:** la primera de todas. `Asentamiento::Fuerte` si el lugar
    tiene `fortaleza` (`vocabulario::FORTALEZA`) y el responsable lo
    gobierna o tiene gente propia ahí. Reemplaza al palacio y al campamento.
    Va en `Receta::Fuerte(Terreno)`, sobre cualquier terreno; en las calles
    usa el descampado.
  - **Medidas:** mapa de 56 a 58 × 42 a 46; recinto de 40 a 42 × 28 a 30,
    centrado. Con `fortificado` (`Ambiente::Fortificado`) suman 6 × 4 los
    dos. Altura `MAX_ALTURA`.
  - **Terreno:** el `trazar` del terreno evitando el recinto más un glacis
    de 4, que queda nivelado a la altura del centro y sin obstáculos.
  - **Muralla:** 2 casillas de grueso, maciza hasta la losa + 2, con el
    camino de ronda encima (losa + 3) y almenas cada dos casillas en el
    borde de afuera. Se sube por dos escaleras desde el patio, junto a la
    muralla norte y la sur.
  - **Torres:** de 4 × 4, sobresalen 2 de la muralla, con parapeto de 2 de
    alto donde sobresalen: en las esquinas, dos al norte, dos al sur, una
    al este y dos a los lados de la puerta.
  - **Puerta:** en el medio del oeste, un pasillo de una fila que cruza la
    muralla y las torres, techado; una `PuertaManual` afuera y otra adentro.
  - **Poterna:** una casilla de hueco en la muralla este, lejos de su torre,
    con una `PuertaManual` afuera.
  - **Calabozo:** en la base de una torre del norte, con una
    `PuertaManual` al patio; ahí el punto de cautiverio.
  - **Edificios del patio:** de un piso, de a dos contra la muralla norte y
    contra la sur, cada uno con una puerta abierta al patio: barracas y
    cocina de un lado, armería y establo del otro (al azar cuál).
  - **Ciudadela:** un bloque de 14 a 16 × 12 a 14 contra el fondo del
    patio, medido desde su esquina noroeste (`kx0`, `ky0`) hasta (`kx1`,
    `ky1`), con la cara oeste hacia el patio. Pisos: planta baja (losa),
    primer piso (losa + 3, a la altura del camino de ronda) y último piso
    (losa + 6). Se levanta macizo hasta losa + 9 y los cuartos se cavan.
    - **Antetorre**, columnas `kx0` a `kx0 + 4` (la última es el muro
      común): maciza hasta el primer piso; encima, en losa + 6, la azotea
      de tiro, con almenas en el borde oeste, norte y sur.
      - Primer piso: el zaguán, de una casilla, entra por una
        `PuertaManual` en (`kx0`, `ky0 + 2`), dobla al sur por `kx0 + 1` y
        al este por la fila `ky1 - 2`, hasta una `PuertaManual` en
        (`kx0 + 4`, `ky1 - 2`). La galería de tiro, en `kx0 + 3`, de
        `ky0 + 3` a `ky1 - 4`, corre junto al zaguán, separada por un
        antepecho en `kx0 + 2` (muro al pie, aire a la altura de la
        cabeza). Se entra a ella desde la sala de armas, por (`kx0 + 4`,
        `ky0 + 3`).
    - **Torres de flanqueo:** dos de 4 × 4 en las esquinas oeste, que
      sobresalen 2 hacia afuera, macizas hasta losa + 6, con almenas en el
      borde de afuera. Se pisan desde la azotea de tiro.
    - **Escalera de entrada:** 4 escalones en `kx0 - 1`, de `ky0 + 5` a
      `ky0 + 2`, sobre un macizo; es su propio espacio.
    - **Torre del homenaje**, columnas `kx0 + 4` a `kx1`:
      - Planta baja: el almacén con la cisterna. Una poterna trasera
        (`PuertaManual`) en la cara este, en la fila de la poterna de la
        muralla (acotada al bloque).
      - Primer piso: la sala de armas (filas `ky0 + 3` al fondo). La
        escalera principal sube por `kx1 - 1`, de `ky1 - 2` a `ky1 - 5`.
      - Escalera escondida, en la fila `ky0 + 1`, cerrada a la sala de
        armas por un muro en `ky0 + 2`: un tramo de la planta baja al
        primer piso (`kx0 + 5` a `kx0 + 8`) y otro al último (`kx0 + 9` a
        `kx0 + 12`), que llega a los aposentos.
      - Último piso: la sala alta (filas `ky0 + 6` al fondo), con un paso a
        la azotea de tiro por la pared oeste. Los aposentos del general
        (filas `ky0 + 1` a `ky0 + 4`, desde `kx0 + 9`), tras una
        `PuertaManual` en la fila `ky0 + 5`. La cámara del tesoro
        (`kx0 + 5` a `kx0 + 7`), tras una `PuertaManual` desde los
        aposentos.
      - Techo: almenas sobre el borde si entran en la altura; sin acceso.
  - **Puntos:** el honor en el centro de los aposentos; el tesoro en la
    cámara.
  - **Espacios:** el blanco son los aposentos; el asentamiento, todo salvo
    el terreno de afuera.

  **Plan 071.** El gran puerto, `recetas/gran_puerto.rs`.

  - **Regla:** después del palacio y antes del campamento.
    `Asentamiento::GranPuerto` si el lugar tiene `granPuerto`, el terreno es
    Calles y el responsable tiene un oficio de `GENTE_DEL_MAR` (`navegante`,
    `pescador`) o de `OFICIOS_DEL_PUERTO` (`aduanero`, `estibador`). Las
    claves viven en `vocabulario.rs`.
  - **Puesto:** `enum Puesto { Barco, Carga, Aduana }`, de `puesto` en
    `generacion/mod.rs` según el oficio del responsable: gente del mar,
    `Barco`; `estibador`, `Carga`; los demás, `Aduana`. Va en
    `Receta::GranPuerto(Puesto)`.
  - **Medidas**, de oeste a este: franja de barrio de 12 a 15, edificios de
    11 a 13, malecón de 7 a 9 y muelles de 15 a 18; alto de 38 a 42. Nivel
    3, altura 10.
  - **Agua:** de mar, de profundidad 3, con la superficie un nivel por
    debajo del malecón; ocupa todo lo que está al este del malecón, salvo
    los muelles y el astillero.
  - **Barrio:** `levantar` con `Barrio::Viejo` en la franja, reservando la
    calle de los carros (4 filas, hasta el portón), un callejón de 2 a lo
    largo del muro y la entrada.
  - **Recinto:** el muro (alto hasta `TECHO`) de borde a borde a lo largo
    de la franja, con el portón: dos conexiones de una casilla, cada una con `PuertaManual`,
    hacia el zaguán de la aduana.
  - **Aduana:** 12 filas centradas en el portón. El zaguán (2 filas) la
    cruza del portón al malecón. Al norte, oficinas y archivo; el archivo
    tiene una puerta al malecón. Encima (`plataforma` en `ALTO`), la terraza
    y el despacho del jefe, cerrado por un muro solo en el piso de arriba,
    con una puerta a la terraza. Se sube de las oficinas a la terraza y del
    archivo al despacho. Al sur, calabozo y cámara de lo
    decomisado, cada uno con una puerta cerrada al zaguán.
  - **Depósitos:** uno al norte y otro al sur de la aduana, de muros altos,
    con un portón de 2 casillas abierto al malecón. Adentro, columnas de
    pilas (muro hasta `DINTEL`) cada 2 casillas, cortadas en la fila del
    medio. Uno, al azar, tiene la puerta de atrás (con `PuertaManual`) al
    callejón; uno, al azar, tiene entrepiso en `ALTO`, con dos escaleras en
    esquinas opuestas.
  - **Muelles:** de 2 a 3, de piedra (tierra), de 3 de ancho, que entran en
    el agua hasta 2 casillas del borde. Cada uno tiene un barco al costado:
    un casco de muro de 2 × 6 a 8, de la altura de una ficha y una más,
    sobre el agua, desde la superficie. Hay una grúa de 2 × 2 en el borde
    del malecón junto a cada muelle.
  - **Alcantarilla:** una escalera en el callejón baja a un canal en z 1
    que cruza bajo el muro y el depósito sur, y otra escalera sube al
    malecón.
  - **Astillero:** las últimas 9 filas, desde el malecón hasta 5 casillas
    dentro del agua (tierra rellenada). Muros altos, un portón de 3 al
    malecón y un barco de 2 de ancho sobre calzas. Del lado del agua, el
    varadero: 4 carriles de escalera que bajan del piso del galpón hasta un
    nivel por debajo de la superficie (espacio `varadero`).
  - **Pilas sueltas:** de 5 a 8 en el malecón, de una casilla de alto, lejos
    de la salida del zaguán.
  - **Puntos:** honor según el puesto (en el primer muelle, junto al barco;
    en el malecón, frente al zaguán; o en el despacho del jefe, arriba). El tesoro va en
    la cámara y el cautiverio, en el calabozo.
  - **Espacios:** `calles` (con el muro) y `malecón` (todo lo que no es un
    edificio) son los de afuera. El asentamiento es todo menos las calles y
    las casas del barrio.
  - **Menú de desarrollo:** tres escenarios forzados, uno por puesto.
  - **Contenido:** `granPuerto` en Naram, Til Azur, Talassia y Dar Nazir;
    `aduanero`, `estibador` y `granPuerto` en `caracteristicas.ron`.

  **Plan 070.** Las calles pasan a ser la ciudad. Los barrios viven en
  `recetas/barrio.rs`; `calles.rs` arma la ciudad y el amarre, que también
  usa el palacio.

  - **Tamaño:** las características `pueblo`, `villa`, `ciudadela` y
    `ciudad`. Solo `ciudad` se lee: da `Ambiente::Ciudad`. Las demás son
    para el que juega.
  - **Ambientes nuevos:** `Costero` (`costero`, `maritimo`) y `Ciudad`. No
    cambian el terreno: `civilizado` o `poblado` sigue ganando.
  - **Barrio:** `enum Barrio { Viejo, Ordenado }`. Lo decide una tabla de
    reglas en `generacion/mod.rs`, como las del tipo: `Ordenado` si hay
    `Ciudad` y el responsable tiene fortuna `Regular` o `Grande`; si no,
    `Viejo`. Va en `Receta::Calles(Barrio, Frente)` y
    `Receta::Palacio(Barrio)`. Las semillas no cambian con el barrio.
  - **Frente:** `enum Frente { Plaza, Agua }`, de `frente` en
    `generacion/mod.rs`: `Agua` si el blanco de `Matar` o `Rescatar` tiene
    `navegante` o `pescador`. Con `Agua` y amarre, la plaza toca la orilla,
    el punto de honor queda en la orilla frente a ella y el amarre centra
    ahí su pieza principal. Sin amarre, `Agua` no cambia nada.
  - **Amarre:** `enum Amarre { Ninguno, Muelle, Puerto }`. Sale del ambiente
    dentro de la receta (`Amarre::de`). Con `Costero` o `Fluvial` hay
    amarre: `Puerto` con `Ciudad`, `Muelle` sin ella. El agua es de mar con
    `Costero` y de río si no.
  - **Barrio viejo:** las casas son rectángulos de 4 a 7 × 4 a 6. Se colocan
    de a una, al azar, con 300 intentos. Entre casa y casa quedan 1 casilla,
    o 2 con probabilidad 1 de 3. Antes se reservan la plaza (de 5 a 7 × 4 a
    6, en la mitad del este), la entrada y un cruce que pasa el umbral de la
    plaza lejos de ella, para que la plaza tenga dos accesos. Al final, la
    calle es lo que se alcanza desde la entrada, y lo que no se alcanza se
    vuelve muro.
  - **Barrio ordenado:** franjas de manzanas de 6 a 10, separadas por calles
    de 2 o 3 casillas (sin callejones de 1). Cada franja corre sus cortes 0
    a 2 casillas, así que las calles no quedan alineadas. Cada manzana se
    parte en hasta 2 × 2 casas, que comparten paredes.
  - **Casa:** muro perimetral de una casilla, sin techo. Si el interior mide
    5 o más de largo, un tabique lo parte en dos piezas, con un hueco de
    paso. La puerta va en una pared que no es esquina y da a la calle. Es
    una conexión entre la calle y la casa; con probabilidad 3 de 4 lleva
    `PuertaManual`. Una casa con interior de menos de 2 × 2, o sin calle
    al lado, queda maciza. Cada casa es un espacio propio fuera del
    `asentamiento`.
  - **Análisis:** las casas son callejones sin salida: no están en ningún
    camino de la entrada al blanco, así que sus puertas no son pasos
    tácticos ni puestos de entrada.
  - **Accesos a la plaza:** al menos 2, o uno solo de 3 o más de ancho.
  - **Agua del amarre:** en el borde norte, agua hundida de profundidad 2.
    En las calles son de 4 a 6 filas; en el palacio, 3.
    - `Muelle`: 2 filas de orilla. Hay de 2 a 4 plataformas de 1 o 2 de
      ancho y de 2 a 5 de largo, con más de 3 columnas entre una y otra. El
      tablero es suelo al nivel de la orilla.
    - `Puerto`: 3 filas de malecón de tierra a lo largo de todo el borde.
      De 2 a 3 espigones de tierra de 3 de ancho entran en el agua hasta
      dejar una fila libre, con al menos 4 casillas de agua entre uno y
      otro. Cada uno tiene una grúa (muro) en una esquina de la punta y, si
      cabe, un barco: un casco de muro de 2 de ancho y hasta 4 de largo,
      pegado a un costado, a la altura de la orilla y una más, sobre el
      agua. Una calle de 3 de ancho sale del malecón hacia la ciudad.
    - La primera plataforma o espigón va en la columna `principal`: la de
      la calle del puerto, o la del blanco con `Frente::Agua`; en el
      palacio, una al azar del lado del barrio. Las demás, al azar.
    - Las columnas cerca del umbral de la plaza quedan sin plataformas ni
      espigones.
  - **Palacio:** el barrio va en la mitad de la entrada, con la plaza
    pegada al frente y el amarre que le toque.
  - **Contenido:** cada lugar `poblado` lleva su tamaño, y `costero` o
    `fluvial` si da al mar o a un río.

  **Escenario forzado (menú de desarrollo).** `generacion/forzado.rs`
  tiene una lista fija de `EscenarioForzado { nombre, receta, agua }`
  (`escenarios_de_desarrollo()`): cada receta y, en las calles y el
  palacio, cada barrio, frente y amarre. `Encuentro::generar_forzado`
  recibe uno opcional: su receta reemplaza a la deducida y su agua cambia
  `Costero`, `Fluvial` y `Ciudad` del ambiente. La semilla del lugar se
  mezcla con un sorteo del azar del ataque, así cada ataque dibuja otro
  terreno. Los participantes salen de la misión, como siempre.
  `Encuentro::generar` es `generar_forzado` sin escenario. La partida
  guarda el elegido (`escenario_forzado`, `cambiar_escenario_forzado`) y
  la terminal lo ofrece en el menú de desarrollo (`E`, `←`/`→`).

  **Plan 069.** El fondo de cada casilla es tierra con su altura, agua con
  su profundidad y su clase, o un hueco (el barranco):

  - Todas las recetas que tienen agua la ponen con `inundar`; ninguna usa ya
    el hueco para el agua.
  - El vado de la ribera, las franjas de más del pantano y el arroyo del
    foso son agua de profundidad 1.
  - La costa baja de a poco: de 2 a 4 casillas de profundidad 1 desde la
    orilla, 3 de profundidad 2 y después profundidad 3.
  - El río, las aguas del pantano y el foso tienen profundidad 2.
  - El puerto de las calles sigue siendo un hueco: lo rehace la ciudad
    (PLAN-2026-070).
  - El río corre hacia un lado: a lo largo de su recorrido, al azar entre
    los dos sentidos.
  - `Casilla::Agua { profundidad, agua, hundida }`. Con `hundida`, la
    superficie queda un nivel por debajo de la tierra: el río, el vado, el
    arroyo y el foso. El mar y el pantano no.
  - `Fondo::bajadas`: pares (orilla, agua baja hundida). Cada uno se dibuja
    como una conexión de dos escalones, sin tocar celdas; se saltea si la
    orilla tiene un obstáculo. El vado de la ribera tiene una en cada
    orilla de cada fila; el arroyo, un vado a mitad de su cauce con una
    bajada desde cada orilla.

### 4.6 Análisis

```rust
pub(crate) struct Analisis {
    pub pasos: Vec<PasoTactico>,
    /// Puestos en orden de prioridad; el primero es el del jefe.
    pub puestos: Vec<Puesto>,
    pub lugar_jefe: Posicion,
    /// Dónde va el tesoro o el cautivo.
    pub lugar_resguardado: Posicion,
}

pub(crate) fn analizar(plano: &Plano) -> Result<Analisis, ErrorEncuentro>;
```

El análisis solo lee el `Plano`; no sabe qué receta lo hizo.

1. **Espacios por cercanía al blanco.** Se ordenan los espacios por distancia
   al `espacio_blanco` en el grafo de conexiones, sin contar la salida.
2. **Accesos de un espacio.** Las casillas transitables del espacio que están
   en contacto con una casilla transitable de un espacio más lejano. Cada
   componente conexa es un acceso, con su ancho.
3. **Puestos**, en este orden:
   1. el jefe, en `Honor` (o, si falta, en la casilla del espacio del blanco
      más lejana de la entrada), mirando hacia el acceso más cercano a la
      entrada;
   2. por cada acceso del espacio del blanco, del más cercano a la entrada al
      más lejano:
      - si es angosto (ancho 2 o menos), un puesto fijo en la casilla del
        espacio a dos pasos del acceso, mirando hacia el acceso;
      - si es ancho, una ronda entre sus dos puntas, una casilla hacia adentro;
   3. si el espacio tiene dos o más accesos angostos, una ronda entre los dos
      primeros puestos;
   4. lo mismo para el espacio siguiente en distancia, y así hasta la entrada,
      sin incluir el espacio de la entrada.
4. **Lugar resguardado**: `Tesoro` en un robo y `Cautiverio` en un rescate; si
   falta, la casilla del espacio del blanco más lejana de la entrada distinta
   del lugar del jefe.
5. **Pasos tácticos**: los accesos angostos, con `notas::derivar_rodeos`.

Con la receta actual del campamento, el resultado esperado es: el jefe junto a
la fogata, un centinela en cada paso del barranco y una ronda entre ellos. Es
la vigilancia que hoy está escrita a mano.

**Estado tras la etapa 3.** Precisiones de la implementación
(`generacion/analisis.rs`):

- El análisis corre sobre el encuentro recién armado, para usar sus reglas de
  movimiento (suelo, vecinos, escaleras), y solo lee la geometría. Por eso va
  después de la colocación transitoria; la etapa 4 puede volver al orden de
  4.9.
- Solo cuentan las casillas a las que se llega caminando desde la entrada:
  así no aparecen puestos arriba de los muros.
- El contacto entre espacios es en cruz, y una puerta no corta un acceso.
- El centinela de un acceso angosto se para en línea recta desde la casilla
  del medio del acceso, hasta dos pasos hacia adentro sin salir del espacio.
- La ronda entre dos pasos angostos va por detrás de los centinelas, un paso
  más adentro, para no empezar sobre la casilla de uno de ellos.
- Las casillas de un paso táctico son las de afuera en contacto con el
  acceso: el hueco mismo cuando el muro es del espacio de afuera, como en las
  recetas actuales. Es lo que el combate ya usaba para cerrar un paso.
- El lugar resguardado tampoco coincide con ningún puesto.
- `Analisis` no guarda `lugar_jefe`: es el primer puesto.
- **Desde el plan 063** el lugar resguardado sale del `Punto` (`Tesoro` en un
  robo, `Cautiverio` en un rescate) cuando la receta lo deja, se alcanza y
  está libre; si no, se usa la regla de antes. `analizar` lo recibe como
  `resguardo: Option<Posicion>`.
- **Desde el plan 074**, sin `Punto`, lo valioso queda cerca del jefe y no en
  la casilla más lejana (revisado por el usuario el 2026-12-13: lo quieren
  vigilado, no pegado ni en una esquina). Se elige, entre las casillas libres
  del espacio del blanco, a la altura del jefe (un nivel de diferencia como
  mucho) y a 2 a 4 casillas de él, sin borde del mapa ni caída o agua al
  lado: primero junto a algo macizo (una roca o un tronco donde atarlo),
  después lo más cerca de 3 casillas, después lo más lejos de la entrada. Si
  ninguna cumple, se usa la casilla libre más lejana, como antes.
- Quien no tiene puesto vigila donde lo dejó la colocación; si un puesto quedó
  sobre su casilla, desde la libre más cercana (transitorio hasta la
  colocación por papel de la etapa 4).

### 4.7 Participantes

```rust
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Papel { Defensor, Presente }

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Participante {
    pub actor: IdActor,
    pub papel: Papel,
    /// El responsable de la misión.
    pub jefe: bool,
}

pub(crate) fn deducir_participantes(
    mundo: &Mundo,
    situacion: &Situacion,
    azar: &mut dyn FuenteAzar,
) -> Result<Vec<Participante>, ErrorEncuentro>;
```

- Los candidatos son los actores vivos del lugar que no son del grupo, en orden
  de `IdActor`, para que el sorteo sea reproducible.
- Cada candidato pasa por una lista ordenada de **reglas de presencia**. La
  primera que decide, gana:

```rust
enum Presencia { Siempre(Papel), Posible(Papel), Ausente }
type ReglaPresencia = fn(&ContextoPresencia, IdActor) -> Option<Presencia>;
const REGLAS: &[ReglaPresencia] = &[es_responsable, es_guardia, es_sirviente];
```

| Regla | Decide |
|---|---|
| `es_responsable` | El responsable, si está en el lugar: `Siempre(Defensor)`, con `jefe = true`. |
| `es_guardia` | `GuardiaDe` el responsable: `Siempre(Defensor)`. |
| `es_sirviente` | `Sirviente` del responsable: `Posible(Defensor)` si tiene `guerrero` o `navegante`; si no, `Posible(Presente)`. |
| Ninguna regla decide | `Ausente`. |

- `Posible` se sortea con `PRESENCIA_SIRVIENTE = (1, 2)`: una de cada dos.
- En un rescate, el cautivo no es candidato: es una ficha del grupo, cautiva,
  como hoy.
- En `Matar`, el blanco es el propio responsable.
- Desde el plan 068, los `Presente` entran al encuentro como fichas que no
  pelean (4.14). Antes no se agregaban.
- El total de fichas sigue limitado a 32. Si los candidatos superan el límite,
  se descartan primero los `Posible` y después los de mayor `IdActor`.

Una regla nueva (alguien `cobarde`, un niño, un `EnemigoDe`) es una función
más en `REGLAS`.

### 4.8 Colocación

```rust
pub(crate) fn colocar(
    plano: &Plano,
    analisis: &Analisis,
    situacion: &Situacion,
    participantes: &[Participante],
    mundo: &Mundo,
) -> Result<Vec<Ficha>, ErrorEncuentro>;
```

- **El grupo**, en las casillas libres más cercanas a `plano.entrada`, dentro
  del espacio de la entrada, por distancia de recorrido.
- **El cautivo** (en un rescate), en `lugar_resguardado`.
- **El jefe**, en `lugar_jefe`.
- **Los demás defensores**, en las casillas libres más cercanas al jefe.
  Después, `apostar(&analisis.puestos)` los lleva a sus puestos y arma sus
  rondas, como hoy.
- **Los presentes** (desde el plan 068), en casillas de su espacio lejos de
  los accesos (4.14).
- Si una casilla está ocupada o no es transitable, se usa la libre más
  cercana por recorrido. Si no queda ninguna, es un error del intento.

Las estadísticas de cada ficha (`fuerte`, `agil`, `herido`, `incapacitado`,
`orgulloso`) se calculan como hoy.

**Transitorio.** Hasta la etapa 4 se conserva la colocación actual (el grupo en
columna junto a la entrada, los defensores en fila o en la grilla del
campamento, la plataforma de DosAlturas), movida a `colocacion.rs` sin cambios.
Así las etapas 1 a 3 no cambian dónde empieza nadie.

**Estado tras la etapa 4.** La colocación transitoria se borró (también el
caso especial de DosAlturas). `colocacion::fichas` arma todas las fichas en la
entrada y `Encuentro::colocar_por_papel` las reparte después del análisis:
el grupo por recorrido desde la entrada dentro de su espacio; el jefe
(`lider_defensores`) en `lugar_jefe`; los demás en las libres más cercanas a
él por recorrido. La casilla del cautivo cuenta como ocupada. Las huellas del
terreno de las pruebas no cambiaron.

### 4.9 `Encuentro::generar`

```rust
impl Encuentro {
    pub fn generar(
        mundo: &Mundo,
        situacion: &Situacion,
        semilla_lugar: u64,
        azar: &mut dyn FuenteAzar,
    ) -> Result<Self, ErrorEncuentro>;
}
```

Orden:

1. Validar la misión contra el mundo (sección 7).
2. `deducir_tipo` y `ambientacion`.
3. `deducir_participantes` con `azar`.
4. Crear `AzarDerivado` con `mezclar(semilla_lugar, tipo.codigo())`.
5. Hasta `INTENTOS_GENERACION = 8` veces, sacando siempre de ese mismo
   generador: `construir` → `analizar` → `colocar` → armar el `Encuentro` →
   `apostar` → validar. El primer intento válido gana.
6. Si ninguno es válido: `GeneracionAgotada`.

El encuentro armado conoce al principio solo el espacio de la entrada, y se
ejecuta `asomarse` para que el grupo descubra lo que ve desde ahí. Desaparece
la regla por escenario de `descubierta` y `espacios_descubiertos`.

El sorteo de `prioridad` de las fichas usa `azar`, no el generador del lugar.

**Estado tras la etapa 3.** El orden implementado es: receta → colocación
transitoria → armado → análisis → tesoro y cautivo al lugar resguardado →
ajuste a la misión → `apostar` → `asomarse` → validación (geometría y
recorridos). Validar después de apostar hace que DosAlturas con tres
defensores, que antes fallaba porque la colocación vieja los ponía en un muro,
ahora salga.

**Transitorio.** En las etapas 2 y 3, `generar` recibe además la lista de
defensores que hoy da `encounters.ron`, en lugar de deducirlos. La etapa 4 quita
ese parámetro.

**Estado tras la etapa 4.** `generar` ya no recibe defensores: los deduce
(al matar, el blanco no se cuenta entre los defensores; el jefe es el
participante marcado como tal). El orden de cada intento es: receta → fichas
en la entrada → armado → análisis → tesoro y cautivo al lugar resguardado →
ajuste a la misión → colocación por papel → `apostar` → `asomarse` →
validación.

Los planes iniciales se arman como hoy: `Asaltar` y `Defender`, que `apostar`
cambia a `Infiltrarse`/`Emboscar` y `Vigilar` si hay puestos.

### 4.10 Cambios en `Encuentro`

| Antes | Después |
|---|---|
| `pub escenario: Escenario` | `pub tipo: TipoEscenario` |
| `pub enum Escenario` | Desaparece |
| `nuevo`, `nuevo_con_escenario`, `nuevo_rescate`, `nuevo_recuperacion` | Desaparecen; los reemplaza `generar` |
| `puestos_de_guardia()` | Desaparece; los puestos vienen del análisis |
| `referencias` | Se llena con los `Punto` del plano, con los nombres `"entrada"`, `"honor"`, `"tesoro"` y `"cautiverio"` |
| `lider_defensores` | El participante con `jefe = true` |

`encuentro:referencia(nombre)` sigue existiendo para Lua, con esos nombres.
Los nombres viejos (`brecha_norte`, `paso_sur`, …) desaparecen junto con las
recetas actuales.

### 4.11 Integración en la app

- **`Partida`** suma `semilla: u64`. `con_azar` la recibe como parámetro.
- **Misiones ofrecidas.** `objetivos`, `objetivos_rescate` y
  `objetivos_objeto` filtran `misiones_posibles` por tipo de misión, después de
  las condiciones del jugador que ya tienen.
- **Inicio.** `crear_ataque_local` recibe una `Mision`, arma la `Situacion`,
  calcula la semilla del lugar (sección 4.3) y llama a `Encuentro::generar` con
  el azar del ataque, como hoy. `captor_rescate` sale de `lider_defensores`.
- **Se eliminan** `encounters.ron`, `ConfigEncuentros`, `EscenarioConfigurado`,
  `ObjetivoConfigurado`, `RescateConfigurado`, `RecuperacionConfigurada` y
  `ContenidoValidado::encuentros`.
- **Textos.** Los textos de presentación de `vista` se eligen por `terreno` y
  `asentamiento`. La ambientación agrega detalle cuando corresponde.
- **`VistaEncuentro`** cambia `escenario: EscenarioEncuentro` por
  `tipo: TipoEscenario`, reexportado por la app.
- **El registro de combate** muestra el tipo en el encabezado.

### 4.12 Terminal

La etiqueta del escenario sale de `tipo`: el asentamiento si hay
(«palacio», «campamento en la ladera»), o el terreno si no («calles»,
«bosque»). Ningún otro cálculo de la terminal usa el tipo.

**Plan 064.** El piso de cada altura tiene su color, más claro cuanto más
alto, y conserva el cuadriculado. Antes alternaba dos colores según la
altura fuera par o impar, y las tres alturas de la ladera (z 0, 2 y 4) se
veían iguales.

**Plan 069: agua.** La app pasa el agua a la vista como
`TerrenoEncuentro::Agua(Agua)`. La terminal dibuja la superficie, que es la
celda de agua con aire encima:

- **Profundidad 1:** sin hundir, el agua está a la altura de los pies (la
  playa y el pantano); hundida, un nivel más abajo, y se baja por las
  bajadas. Se ve como arena mojada: el piso
  con su color y encima el carácter de agua en tono cian.
- **Profundidad 2:** el fondo está un nivel por debajo del piso y se ve, con
  su color de altura, bajo el carácter de agua.
- **Profundidad 3 o más:** el fondo no se ve: negro donde iría. El agua no
  tapa lo que tiene detrás; solo oculta su propio fondo.
- El carácter de agua va siempre en la fila de la superficie, para cualquier
  profundidad. El fondo, más abajo, aparece corrido hacia abajo por la vista
  oblicua.
- En el borde del mapa, el corte muestra los escalones del fondo. El borde
  de lo conocido se dibuja igual: lo desconocido de delante deja ver las
  caras, y nunca tapa terreno ya visto (sí tapa fichas).
- El agua se cuenta solo hasta el corte de altura: el agua que queda por
  encima no se dibuja.
- **Sombra:** el piso en sombra tiene su color de fondo oscurecido a la mitad
  y una trama negra (`░`, en ASCII `:`), para no confundirla con un error de
  dibujo. Lo que cae encima (sangre, agua, fichas) reemplaza la trama y deja
  solo el fondo oscurecido.
- **Primer patrón:** el mismo del mapa del mundo, con su animación: `agua`
  para el mar y el agua estancada, y `aguaRio` para el río. Cada casilla toma
  los dos caracteres de su posición en el patrón.
- **Segundo patrón:** está aparte, en `assets/terminal/agua.ron`, y reemplaza
  al primero en las casillas que elige un algoritmo según la posición y el
  tiempo.
  - En el mar, **olas**: crestas en líneas paralelas a la orilla que avanzan
    hacia ella y se deshacen.
  - En el río, **corriente**: trazos de dithering alargados en el sentido del
    `Rumbo`, que avanzan aguas abajo.
  - El agua estancada no tiene segundo patrón.

### 4.13 Disciplina

Agregado el 2026-12-09, a pedido del usuario después de probar la etapa 3
(diseño 3.5). Va en la etapa 4.

- `Ficha` suma `disciplinado: bool`, calculado como `orgulloso`: la
  característica `disciplinado` del actor.
- Un vigía **sin** disciplina, tranquilo (no se enteró del grupo ni está
  yendo a ver un ruido), en su rutina y sin otra distracción, empieza una
  distracción con `DISTRACCION = (1, 15)` en cada pulso. Se sortea en
  `vigilar`, con el azar del pulso, y solo para los indisciplinados: un
  escenario con todos disciplinados saca del azar lo mismo que antes. Mitad y
  mitad:
  - **Mira a otro lado**: durante `MIRAR_OTRO_LADO = 5..=8` pulsos mira hacia
    una de las direcciones que no se tocan con la de su rutina (la opuesta o
    las de los costados), sorteada. Después vuelve a mirar como antes.
  - **Se aparta**: elige al azar una casilla transitable y libre a
    `APARTARSE = 4..=8` pasos de recorrido de donde está, **hacia adentro**
    (ninguna más cerca de la entrada que su puesto), va hasta ella, se
    queda `MIRAR_OTRO_LADO` pulsos y vuelve. Usa el mismo desvío que cuando va
    a ver un ruido (`Vigia::desvio`); mientras camina mira hacia donde va. Si
    no hay adónde apartarse, mira a otro lado. Hacia adentro: deja el hueco y
    no sale al encuentro de quien llega (agregado al medir los combates contra
    Kazir: apartándose hacia cualquier lado, los bandidos se topaban con el
    grupo que entraba y la distracción jugaba en contra).
- Lo que ve un distraído es lo que cubre su cono en ese momento: un
  distraído también descubre al grupo.
- Oír un ruido corta la distracción, igual que corta la rutina.
- `Vigia::inquieto()` sigue diciendo solo si fue a ver un ruido.
- **Lo que prevé el grupo** (`prever_vigilancia`) no es lo que va a pasar,
  sino lo que puede esperar. Ve que el guardia mira para otro lado y cuenta
  con que siga así lo mínimo: hasta completar 5 pulsos desde que empezó.
  Del que se aparta, ve hacia dónde camina: cuenta con que llegue, se quede lo
  mínimo y vuelva. Si dura más, el grupo lo aprovecha al volver a mirar.
- **La espera antes de «sin paso oculto»** (contrato 14, 8): si entre los
  guardias que ve hay alguno sin disciplina, el plazo es el mayor entre dos
  vueltas de la ronda más larga y `ESPERA_INDISCIPLINA = 30` pulsos. Con
  todos disciplinados queda como está: una vuelta, o 4 pulsos sin rondas.
- `Suceso::Distraccion { guardia, clase }`, con `ClaseDistraccion::{Mira,
  SeAparta}`, al empezar. `Vigia::distraido()` dice si lo está.
- **Terminal**: un `~` sobre el guardia distraído, como el `?` del que oyó
  algo. Si tiene las dos marcas, gana el `?`.
- **Contenido**: `disciplinado` en `caracteristicas.ron`. Lo tienen los
  guardias del palacio (Idris y Qasim) y Dahran. Los bandidos de Kazir no lo
  tienen.
- **Pruebas**: un guardia sin disciplina, con una fuente de azar fija, se
  distrae de las dos maneras y vuelve a su rutina; un disciplinado no saca
  del azar; el grupo infiltrado cruza mientras el guardia mira a otro lado;
  el plazo de la espera con y sin indisciplinados. Las pruebas de combate
  que dependen de un guardia exacto le dan `disciplinado` en el mundo de
  prueba.

### 4.14 La guardia del jefe: fortuna, roles y genéricos (plan 068)

Diseño: [3.5 bis](../../diseno/encuentros-generacion-de-escenarios.md#35-bis-la-guardia-del-jefe-fortuna-roles-y-genéricos-2026-12-09).
Reemplaza el orden de puestos de 4.6 (paso 3) y la asignación de `apostar`
(«el k-ésimo defensor al k-ésimo puesto»).

**Identidad de una ficha.** `Ficha::actor: IdActor` pasa a ser
`Ficha::identidad: Identidad`:

```rust
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum ClaseGenerico { Guardia, Sirviente }

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Identidad {
    Actor(IdActor),
    /// Sin nombre; `numero` empieza en 1 dentro de cada clase.
    Generico { clase: ClaseGenerico, numero: u8 },
}

impl Ficha {
    pub fn actor(&self) -> Option<IdActor>;
    /// Puede actuar y pelea: no es un presente.
    pub fn pelea(&self) -> bool;
}
```

- `Ficha::presente: bool`: no pelea (un sirviente, con nombre o genérico).
- Todo lo que hoy busca **rivales** (blancos, contacto, peligro, temple,
  medición, inactividad, quiebre, «rival disperso», captura) usa `pelea()` en
  lugar de `puede_actuar()`. Nadie ataca a un presente ni lo cuenta como
  enemigo. El movimiento, la vista y las colisiones siguen con
  `puede_actuar()`: un presente ocupa su casilla.
- **El mundo no ve a los genéricos.** `ResultadoEncuentro::fichas` sigue
  contando todas las fichas (la contabilidad total no cambia), pero las
  consecuencias solo se aplican a las que tienen actor.
- **Captura en nombre del jefe.** `Desenlace::Captura { captor }`: si quien
  captura es genérico, el captor es el actor del jefe
  (`lider_defensores`); si tampoco lo hay, el primer defensor con actor; si
  no hay ninguno, el desenlace es `Derrota`.
- **App y terminal.** El nombre de un genérico es «Guardia N» o «Sirviente
  N». La voz y la ficha del personaje solo existen para los que tienen
  actor. `FichaEncuentro::presente` llega a la terminal. En el tablero, el
  que pelea se ve con `E` y el presente con `s` (plan 068).

**Fortuna** (`generacion/participantes.rs`):

```rust
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Fortuna { Ninguna, Modesta, Regular, Grande }
```

- Los tesoros del jefe son los objetos con `tesoro` que `PerteneceA` el
  responsable. El tamaño sale de sus características: `enorme` da `Grande`,
  `grande` da `Regular`, y `modesto` o ninguna dan `Modesta`. Cuenta el más
  grande. Sin tesoros, `Ninguna`.
- `GENERICOS: [(Fortuna, guardias, sirvientes)]` = Modesta 2+2, Regular
  5+5, Grande 8+8.
- Un jefe muerto no le paga a nadie: sin genéricos.
- Los genéricos se agregan después de los actores. El límite de 32 fichas
  se respeta descartando primero sirvientes genéricos, después guardias
  genéricos y por último, como hoy, los actores posibles.
- Los guardias genéricos tienen `disciplinado` si el asentamiento es
  `Palacio`. No tienen `fuerte` ni `agil`.
- `Participante::actor` pasa a ser `Participante::identidad`, y
  `Papel::Presente` entra al encuentro (fin del transitorio «hasta la etapa
  6»).

**Asentamiento en el plano.** `Plano::asentamiento: BTreeSet<IdEspacio>`:
los espacios del asentamiento, que marca la receta. El palacio marca todos
los suyos, subsuelo incluido; las recetas legadas del campamento y del
palacio, todos menos el de la entrada. Una **entrada** es una conexión (sin `salida`) entre un
espacio de afuera y uno del asentamiento. Sin asentamiento marcado no hay
entradas.

**Roles** (`generacion/analisis.rs`). `Analisis::puestos` pasa a ser
`Analisis::roles: Vec<Rol>`, en el orden del diseño, solo los activos:

```rust
pub(super) enum ClaseRol { Entradas, Guardaespaldas, Tesoro, Calabozo }
pub(super) struct Rol {
    pub clase: ClaseRol,
    /// En orden: el k-ésimo miembro del rol va al k-ésimo puesto.
    pub puestos: Vec<Puesto>,
}
```

- **Entradas.** Primero, un centinela por entrada, del lado del
  asentamiento, a dos pasos y mirando hacia afuera (la regla actual de un
  acceso angosto), de la entrada más cercana a `Honor` a la más lejana. Después, una ronda por
  cada **espacio de paso** del asentamiento (tres o más accesos), del más
  cercano a la entrada del grupo al más lejano, entre sus dos accesos más
  alejados entre sí. Si sobran, otra vuelta de centinelas junto a los
  primeros. Activo si hay entradas.
- **Guardaespaldas.** Los puestos actuales de los accesos del espacio de
  `Honor` (centinela si es angosto, ronda si es ancho), del más cercano a la
  entrada al más lejano. Si sobran, casillas libres junto al jefe, mirando
  como él. Siempre activo.
- **Tesoro.** Los mismos puestos, para el espacio de `Tesoro`. Activo si el
  plano tiene `Tesoro` y el jefe tiene fortuna o hay en el lugar un objeto
  con `tesoro`.
- **Calabozo.** Igual, para el espacio de `Cautiverio`. Activo si el plano
  tiene `Cautiverio` y algún actor del lugar es `PrisioneroDe` o `EsclavoDe`
  el jefe.
- Ningún rol depende de la misión: el `Analisis` recibe lo que activa los
  roles (`tesoro: bool`, `prisioneros: bool`), no la misión. El lugar
  resguardado sigue saliendo del `Punto` según la misión (4.6, paso 4), y no
  puede coincidir con ningún puesto.
- El puesto del jefe sigue siendo `Honor`, aparte de los roles.

**Reparto** (`vigilancia.rs`, `apostar`):

1. El jefe, a su puesto.
2. Los `GuardiaDe` el jefe (con actor), al rol `Guardaespaldas`, en orden de
   `IdActor`.
3. Los demás defensores (sirvientes que pelean, en orden de `IdActor`, y
   después los guardias genéricos por número), de a uno: cada uno al rol
   activo con menos miembros; si empatan, al primero en el orden.
4. Dentro de cada rol, el k-ésimo miembro toma el k-ésimo puesto. Sin
   puesto, a la casilla libre más cercana al jefe; un guardaespaldas mira
   como el jefe, y los demás hacia la entrada.
5. Una ronda rodea las casillas de los que vigilan quietos (centinelas, el
   jefe, los que no tienen puesto). Si no hay otro camino, pasa igual.

**Presentes** (sirvientes):

- **Colocación.** Cada presente va a un espacio distinto del asentamiento
  (sin asentamiento, de todo el plano), sin contar el de la entrada ni el de
  `Honor`. Se reparten de los espacios más cercanos a la entrada del grupo a
  los más lejanos, y si sobran presentes se vuelve a empezar. Empiezan en la
  casilla libre del espacio más lejana de sus accesos.
- **Tareas.** Su rutina es una ronda entre su casilla y la casilla más
  cercana de un espacio vecino, el de menor `IdEspacio`. Es un `Vigia` como
  el de un guardia: mira hacia donde camina, ve con el mismo cono y se
  entera igual. Los sirvientes genéricos no son disciplinados, así que se
  distraen (4.13).
- **Alarma.** Un presente que descubre al grupo grita, igual que un guardia
  (contrato 14, «la alarma se da gritando»). Un presente enterado no pelea:
  su papel pasa a `Huida`, el mismo de quien huye en combate. Va hacia el
  borde del tablero y al llegar sale del encuentro (`salio`). También huye
  un presente que se queda sin `Vigia` (sin tarea). El diseño hablaba de
  huir «a la entrada más cercana del asentamiento». Se simplificó al borde
  porque `Huida` ya existe y hace eso.
- **El grupo** no ataca presentes. Su ruta sigilosa evita sus conos igual
  que los de los guardias.

**Pruebas** (además de las del plan):

- `Fortuna` por tamaño, con varios tesoros y sin ninguno.
- El reparto con 3, 4 y 7 guardias en un plano de prueba con las cuatro
  clases de rol; la guardia personal junto al jefe aunque falten centinelas;
  el mismo reparto para matar, robar y rescatar en el mismo lugar.
- Un genérico que captura: el captor es el jefe.
- Un presente que ve al grupo da la alarma, nadie lo ataca y sale del
  tablero.

**Estado tras el plan 068.** Precisiones de la implementación:

- `Ficha::pelea()` (`puede_actuar() && !presente`) se usa donde se trata de
  pelear: rivales, combate, temple, peligro y postura. Para moverse, ver,
  ocupar casillas y abrir puertas sigue `puede_actuar()`.
- Los puestos de los presentes salen del análisis (`Analisis::presentes`) y
  `apostar` les arma la ronda.
- Un guardia enterado va a avisar al compañero más cercano al que sabe
  llegar por su mapa de rutas. Si no sabe llegar a ninguno, pelea. Antes
  esperaba para siempre a un compañero inalcanzable y la banda nunca pasaba
  a `Defender`.
- Cambios de combate que pidió el palacio lleno, en el contrato 13:
  formación (a quien ya está en su lugar se lo rodea; una línea que no se
  puede rehacer está rota o sigue en columna) y «hacerse fuertes» (alerta y
  espera en el lugar).
- Medido con `barrido_palacio` (jefe con tesoro `grande`: 5 guardias y 5
  sirvientes): rescatar 18 éxitos de 24; matar y robar sin éxitos (capturas
  y alguna retirada). Ningún bloqueo en ese barrido ni en el de
  infiltraciones.

### 4.15 Adornos (plan 073)

```rust
/// Qué tapa un adorno.
pub enum Porte {
    Suelo,  // se pisa, no tapa nada
    Mueble, // tapa el paso, no la vista
    Alto,   // tapa el paso y la vista
    Arriba, // sobre las cabezas, no tapa nada
}

/// La lista cerrada de adornos. `clave()` da su clave en el catálogo y
/// `porte()` su porte; las dos están escritas a mano.
pub enum Adorno { Cama, Catre, Estera, Mesa, Silla, Banco, Cofre, Vasija, Tonel, Saco, Brasero, Horno, Fogata, /* ... */ }

/// Para qué es un espacio: decide qué adornos lleva.
pub(crate) enum Uso { Casa, Calle, Plaza, Muelle, Malecon, Astillero, Salon, Oficina, Archivo, Deposito, Barracas, Cocina, Armeria, Establo, Almacen, Aposentos, SalaDeArmas, Campamento, Terreno }
```

- **Plano:**
  - `adornos: Vec<(Posicion, Adorno)>` y `usos: Vec<(IdEspacio, Uso)>`.
  - Herramientas: `adorno(posicion, adorno)` para los que pone la receta
    misma (el mástil y la vela de cada barco, la fogata del campamento, la
    ropa tendida, los carteles) y `uso(espacio, uso)`.
  - Los adornos de arriba van dos casillas sobre el pie, en el aire.
- **Ventana:** `ventana(posicion)` deja en la pared la casilla de la cabeza
  en aire, con muro al pie y encima, como el antepecho de la galería de
  tiro. Se anota en `ventanas` para el dibujo.
- **Amueblar:** después de la receta (ya orientada), un paso común recorre
  los usos y reparte los adornos de cada uno.
  - Tablas por uso: qué adornos van, cuántos según el tamaño del espacio,
    y cuáles van contra una pared (camas, estantes, armeros).
  - Las plantas van en los espacios `Terreno` y en las calles, según la
    ambientación: árido, fértil, bosque, pantano, ribera, costa o rocoso.
  - El azar es una fuente propia sacada de `semilla_lugar`, así que la
    receta saca lo mismo que antes (I2 se mantiene).
  - Un adorno `Mueble` o `Alto` no va en un umbral, ni junto a uno, ni
    donde corte el camino entre dos casillas pisables del espacio. Si no
    hay lugar, no se pone.
- **Encuentro:**
  - `adornos: BTreeMap<Posicion, Adorno>`.
  - `Mueble` y `Alto` no se pisan.
  - `Alto` también tapa la vista.
  - `Suelo` y `Arriba` no cambian nada.
- **Vista (app):**
  - Los adornos de los espacios conocidos, con su clave del catálogo.
  - Cada puerta, con su orientación (según la pared), su estado y su
    clase: puerta, hoja de portón o reja.
  - Las ventanas.
- **Catálogo:** `content/base/adornos.ron`, con `clave`, `nombre`,
  `caracter`, `color` y `fondo` opcional.
  - En lugar de carácter y color, una entrada puede llevar `dibujo`: un
    archivo `.ascii.ron` del editor en `content/base/adornos/`, con sus
    propios colores. El ancho es impar y el dibujo se apoya en el carácter
    del medio de la fila de abajo, sobre la primera columna de la casilla.
    Cada fila hacia arriba es un nivel más; las que pasan el corte no se
    dibujan. Las casillas vacías del dibujo son transparentes. Es solo
    visual: lo que bloquea lo decide el porte.
  - Hay una entrada por adorno, más las de la puerta: cerrada y abierta,
    cada una horizontal y vertical, y lo mismo para el portón y la reja.
  - También hay entradas para la ventana y el segundo carácter de la
    fogata.
  - La app lo carga; la terminal lo usa para dibujar.
- **Terminal:**
  - En cada casilla se dibuja primero la ficha, después el adorno de
    arriba y después el del suelo, mueble o alto.
  - La fogata alterna sus dos caracteres.
  - Lo de arriba se dibuja aunque esté sobre el corte.
- **Invariante I9:** toda clave de `Adorno` y de las puertas existe en
  `adornos.ron`, y su carácter ocupa un ancho o su dibujo existe, se lee y
  tiene ancho impar.

## 5. Contenido

### 5.1 Vocabulario reconocido

Estas son las únicas claves de contenido que el código del generador
reconoce. Todas viven en `generacion/vocabulario.rs`:

| Dónde | Claves | Para qué |
|---|---|---|
| Características del lugar | `civilizado`, `poblado`, `boscoso`, `montanoso`, `empinado`, `elevado`, `costero`, `maritimo`, `pantanoso`, `fluvial`, `vado` | Terreno |
| Características del lugar | `arido`, `arenoso`, `desierto`, `rocoso`, `sombreado`, `riscoEstrecho`, `puerto`, `muelle`, `mercado`, `vado`, `aguasSomeras`, `caudaloso`, `fertil`, `fluvial`, `fortificado` | Ambientación. `arenoso` y `desierto` cuentan como `Arido`. |
| Características del actor | `guerrero`, `navegante` | Defensor o presente |
| Características del actor | `disciplinado` | Si cumple siempre su rutina (4.13) |
| Características del actor | `muerto`, `incapacitado`, `herido`, `fuerte`, `agil`, `orgulloso` | Si participa y sus estadísticas (ya en uso) |
| Características del objeto | `tesoro` | Qué se puede robar |
| Características del objeto | `modesto`, `grande`, `enorme` | Tamaño de un tesoro: la fortuna del jefe (4.14) |
| Relaciones | `Gobierna`, `GuardiaDe`, `Sirviente`, `PrisioneroDe`, `EsclavoDe`, `LlevadoPor`, `PerteneceA` | Asentamiento, participantes, misiones, fortuna |

Una característica que el generador no reconoce no tiene efecto. Así, un
contenido modificado puede agregar características sin romper nada.

### 5.2 Relación `GuardiaDe`

- `TipoRelacion::GuardiaDe`, de actor a actor, no simétrica.
- En la app: variante del DTO, conversión, mensaje de extremos inválidos
  («esta relación exige dos Actores») y etiquetas de la ficha: «Guardia de:» y
  «Custodiado por:».

Válido, en `actors/guardia_idris.ron`:

```ron
relaciones: [
    (tipo: GuardiaDe, destino: Actor("miraz")),
],
```

Inválido (el destino no es un actor), rechazado al cargar:

```ron
(tipo: GuardiaDe, destino: Lugar("nuris")),
```

### 5.2 bis Relación `PerteneceA` (plan 068)

- `TipoRelacion::PerteneceA`, de objeto a actor, no simétrica: el objeto es
  del actor, esté donde esté.
- En la app: variante del DTO, conversión, mensaje de extremos inválidos
  («esta relación exige un Objeto y un Actor») y etiquetas de la ficha:
  «Pertenece a:» en el objeto y «Posee:» en el actor.

```ron
// objects/tesoro_miraz.ron
relaciones: [
    (tipo: GuardadoEn, destino: Lugar("nuris")),
    (tipo: PerteneceA, destino: Actor("miraz")),
],
```

### 5.3 Característica `guerrero`

Entrada nueva en `caracteristicas.ron`:

```ron
(clave: "guerrero", nombre: "Guerrero", descripcion: "Sabe pelear con armas y está dispuesto a hacerlo por los suyos."),
```

### 5.3 bis Característica `disciplinado`

```ron
(clave: "disciplinado", nombre: "Disciplinado", descripcion: "Cumple su guardia sin distraerse, por largas que sean las horas."),
```

### 5.4 Cambios en el contenido base

| Archivo | Cambio |
|---|---|
| `actors/guardia_idris.ron`, `actors/guardia_qasim.ron` | `Sirviente` → `GuardiaDe` Miraz |
| `actors/bandido_nazur.ron`, `actors/bandido_hazek.ron`, `actors/bandido_sufan.ron` | `Sirviente` → `GuardiaDe` Kazir |
| `caracteristicas.ron` | Se agregan `guerrero` y `disciplinado` |
| `actors/guardia_idris.ron`, `actors/guardia_qasim.ron`, `actors/dahran.ron` | Se agrega `disciplinado` |
| `encounters.ron` | Se elimina |
| `caracteristicas.ron` (plan 068) | Se agregan `modesto`, `grande` y `enorme` |
| `objects/tesoro_miraz.ron`, `objects/tesoro_zahrim.ron` (plan 068) | Nuevos: «Tesoro de Miraz» y «Tesoro de Zahrim», `tesoro` y `grande`, `GuardadoEn` su ciudad y `PerteneceA` su jefe |
| `actors/bandido_hazek.ron`, `actors/bandido_sufan.ron` (plan 068) | `GuardiaDe` → `Sirviente` Kazir, y se agrega `guerrero` |
| `events/encuentros/gorun_*.ron` | Se mueven a `content/demos/gorun/events/encuentros/`, con un README que explica por qué están aplazados. No se cargan en el juego base. |

### 5.5 Compatibilidad

- No hay compatibilidad con contenido viejo: mientras dure el desarrollo,
  nadie arma contenido aparte del base. `encounters.ron` se borra junto con
  su carga, sin chequeos especiales.
- `Sirviente` no cambia de significado. Quien era guardia y estaba marcado como
  sirviente sigue pudiendo defender si tiene `guerrero` o `navegante`.

## 6. Invariantes

| Id | Invariante |
|---|---|
| I1 | El código de generación no compara identificadores ni claves de lugares, actores u objetos concretos. Solo usa el vocabulario de la sección 5.1. |
| I2 | El plano depende solo de `(tipo, ambiente, semilla_lugar)`. La misión y los participantes no lo cambian. |
| I3 | Con la misma `Situacion`, el mismo mundo y las mismas semillas, `generar` da el mismo `Encuentro`. |
| I4 | Todo `Encuentro` que devuelve `generar` pasa `validar_geometria`, tiene recorrido entre la salida, el blanco y cada ficha, y su misión se puede cumplir. |
| I5 | Las etapas no se miran por dentro: la receta no ve participantes, el análisis no ve la receta, los participantes no ven la geometría. |
| I6 | Toda clave del vocabulario existe en el catálogo de características del contenido base. |
| I7 | Si hay defensores además del jefe y el espacio del blanco tiene accesos, hay al menos un puesto por acceso hasta agotar los defensores. |
| I8 | El core sigue sin dependencias externas; no hay `unwrap` ni `expect` fuera de las pruebas. |
| I9 | Toda clave de adorno y de puerta existe en `adornos.ron`, con un carácter de un ancho o un dibujo de ancho impar (4.15). |

## 7. Errores y validaciones

| Situación | Error |
|---|---|
| El blanco no está en el lugar, está muerto o es del grupo | `ReferenciaInvalida { referencia, detalle }` |
| `Rescatar` sin captor | `ReferenciaInvalida { detalle: "cautivo sin captor" }` |
| `Robar` de un objeto que no está en el lugar o que lleva el grupo | `ReferenciaInvalida` |
| Más de 32 fichas después de descartar | `ReglaInvalida("demasiados participantes")` (no debería ocurrir: el descarte lo evita) |
| Un intento deja geometría inválida, sin recorrido o sin lugar para alguien | Error del intento; se reintenta |
| Ocho intentos fallidos | `GeneracionAgotada { intentos: 8, ultimo }` |
| La fuente de azar falla | `Azar(…)` |

La app traduce los errores de `generar` a `ErrorIntencion::AccionRechazada`,
como hoy. Ningún error deja un encuentro a medias ni consume tiempo del mundo.

## 8. Pruebas y aceptación

### 8.1 Unitarias (core)

- `deducir_tipo`: una prueba por fila de cada tabla, con mundos mínimos.
- `ambientacion`: cada característica reconocida y una no reconocida.
- `misiones_posibles`: actor vivo, muerto, del grupo, cautivo, esclavo,
  objeto con y sin `tesoro`, objeto llevado por el grupo.
- Responsable: los tres casos, incluido el robo sin custodio.
- Reglas de presencia: guardia, sirviente guerrero, sirviente sin
  característica, sin relación; el sorteo con una fuente fija.
- `AzarDerivado`, `mezclar` y `huella`: valores de referencia fijos, para
  detectar cualquier cambio de semillas.
- Análisis sobre planos dibujados a mano: un acceso angosto, dos angostos (con
  ronda), uno ancho, dos espacios encadenados.

### 8.2 Propiedades (core)

Para cada combinación de terreno y asentamiento, cada misión y 64 semillas:

- `generar` devuelve un encuentro (I4);
- dos generaciones con la misma semilla dan el mismo plano (I2, I3), aunque
  cambie el azar de los participantes;
- se cumple I7.

### 8.3 Regresión del combate

En la etapa 1, las recetas producen exactamente el mismo terreno y sacan del
azar en el mismo orden que hoy, así que las pruebas del combate no cambian.

De la etapa 2 a la 4, las pruebas que necesitan una situación exacta usan las
recetas actuales como **escenarios fijos de prueba**:
`pruebas::encuentro_fijo(receta, mundo, grupo, mision, defensores, azar)`,
que se salta la deducción.

**Estado tras la etapa 2.** `encuentro_fijo` es `Encuentro::fijo`, privado,
y las pruebas lo usan a través de un ayudante por forma de encuentro:
`fijo_matar`, `fijo_rescate` y `fijo_robo`, más `nuevo_de_prueba` (matar en
el recinto).

**Estado tras la etapa 3.** Como todo escenario con defensores tiene
guardias, `nuevo_de_prueba` es el combate abierto de las pruebas de
mecánicas: llama a `abrir_combate`, que da la alarma y deja los planes
iniciales de un ataque sin guardias. La prueba de huellas fija solo el
terreno. Reciben los mismos argumentos que los constructores viejos más
la `RecetaLegado`, así que las pruebas del combate cambiaron solo la llamada.
En la etapa 5 se reducen a uno que recibe un `Plano`.

**Estado tras el plan 066.** Las recetas viejas salieron del código y su
copia está en `docs/referencia/escenarios-viejos/`. Las pruebas no dibujan un
plano propio cada una (decisión del usuario, 2026-12-12):

- Usan cuatro **mapas fijos de prueba** (`MapaPrueba` en `recetas/prueba.rs`,
  solo para las pruebas): `Recinto`, `Campamento { pasos }`, `Palacio` y
  `DosAlturas`. La planta está dibujada en texto, con las mismas coordenadas
  que tenían las recetas viejas; las del recinto y el campamento, que antes
  salían al azar, quedan fijas.
- `Receta::Prueba(MapaPrueba)` existe solo en las pruebas. Los ayudantes
  `fijo_*` reciben cualquier `Receta`, así que una prueba también puede usar
  una receta real con su azar.
- Las pruebas que recorrían todas las recetas viejas usan las nuevas o los
  mapas de prueba.
- Se borraron las pruebas atadas a un mapa viejo que no valía la pena
  adaptar: la huella de las recetas de la etapa 1 y la emboscada en el
  bosque viejo.

### 8.4 App y contenido

- I6: todas las claves del vocabulario existen en `caracteristicas.ron`.
- Las misiones del contenido base: matar a Miraz, Zahrim, Kazir y Gorun;
  rescatar a Tamin; robar la copa.
- Nuris y Zarabad dan Calles + Palacio; Lomas de Anir da Ladera + Campamento;
  la Marisma Verde da Pantano, aunque también es `fluvial`; el vado de Tamrut
  da Ribera con `AguasSomeras`.
- Un contenido de prueba con un actor y un tesoro nuevos, sin tocar código: se
  pueden atacar y robar (principio 5 del diseño).
- Mover a un actor a otro lugar cambia el escenario según el lugar nuevo.
- La misma partida y el mismo lugar dan el mismo terreno en dos ataques
  seguidos.
- Las pruebas que usaban los eventos de Gorun pasan a definir sus propios
  eventos de prueba, como ya hacen otras pruebas de eventos.

### 8.5 Diagnóstico

El barrido de escenarios (prueba ignorada) recorre todos los tipos con 0, 1 y 3
defensores y varias semillas, y resume desenlaces y bloqueos. Se corre antes de
dar por terminada cada etapa que cambie el terreno o la vigilancia.

### 8.6 Prueba manual

- Atacar a Miraz y a Zahrim: los dos en palacio, con guardias en sus puestos y
  sin alarma al empezar.
- Atacar a Kazir: centinelas en los pasos y una ronda. Desde la etapa 4, los
  bandidos se distraen (`~`) y el grupo aprovecha para pasar.
- Robar la copa y rescatar a Tamin.
- Atacar a Gorun: sin eventos, como un actor más.
- Desde la etapa 5: mapas más grandes que 31 × 17 se ven bien con la cámara
  del encuentro.

### 8.7 Relación entre contratos y verificación

| Contrato | Se verifica en |
|---|---|
| Tablas de tipo (4.2) | 8.1, 8.4 |
| Semillas (4.3) | 8.1 (valores fijos), 8.2, 8.4 |
| Recetas y plano (4.4, 4.5) | 8.2, 8.3 |
| Análisis (4.6) | 8.1, 8.2 (I7), 8.6 |
| Participantes (4.7) | 8.1, 8.4 |
| Disciplina (4.13) | 4.13 (pruebas), 8.6 |
| `generar` (4.9) | 8.2, 8.5 |
| Contenido (5) | 8.4 |
| Invariantes (6) | I1 por revisión; I2 a I7 en 8.2 y 8.4; I8 con `clippy` y la revisión |

## 9. Riesgos

- **Cambios de comportamiento del combate en la etapa 3.** Con puestos en todos
  los escenarios, todo ataque con guardias empieza infiltrándose. Puede cambiar
  mucho los desenlaces. El barrido lo mide antes de cerrar la etapa.
- **Acceso ancho en terrenos abiertos.** En las recetas actuales sin muros, la
  frontera entre espacios es una línea entera. La ronda la cubre, pero puede
  sentirse artificial; las recetas nuevas tienen que dejar accesos reconocibles.
- **Semillas que cambian sin querer.** Cualquier cambio en el orden en que una
  receta saca del azar cambia todos sus escenarios. Las pruebas con valores
  fijos lo detectan, y el plan de cada receta lo registra como cambio
  esperado.
- **Pruebas que pierden su escenario.** En la etapa 5, las pruebas que
  dependían de una geometría de las recetas actuales (la escalera de
  DosAlturas, las puertas del palacio) se reescriben sobre planos dibujados en
  la prueba. Podrían pasar sin probar lo mismo que antes: el plan de la etapa
  lista cada una con lo que probaba.

## 10. Puntos de extensión

| Extensión | Dónde se engancha |
|---|---|
| Construcción modular (doc 29) | Reemplaza el interior de las recetas. `Plano` es la interfaz: los módulos escribirían celdas, elementos, espacios, conexiones y puntos, y sumarían su propio contexto al análisis. |
| Requisitos de eventos narrativos | Un parámetro `requisitos` antes de `construir`, expresado como papeles («un acceso alternativo al espacio del blanco»). El análisis comprobaría que se cumplen. |
| Personajes genéricos | Una regla de presencia que crea actores temporales del encuentro. |
| Presentes en combate | Etapa 6, con su propio diseño: qué hace un presente, cómo lo ve la IA y cómo lo ve el jugador. |
| Reglas nuevas de presencia | Funciones nuevas en `REGLAS`. |
| Tipos nuevos | Filas nuevas en las tablas de 4.2 y una receta nueva. |

## 11. Preguntas bloqueantes

Ninguna para las etapas 1 a 5: el usuario revisó el palacio y el campamento
el 2026-12-09. La etapa 6 (presentes, plan 067) espera el diseño del
comportamiento de los presentes.
