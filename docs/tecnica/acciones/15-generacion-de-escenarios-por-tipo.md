# Generación de escenarios por tipo

| Campo | Valor |
|---|---|
| Estado | Propuesto, pendiente de revisión del usuario |
| Versión | 0.1 |
| Fecha | 2026-12-09 |
| Modifica | [Contrato 12](./12-base-espacial-y-planes-encuentros.md) (sección 6, generación) y [`encounters.ron`](../../../content/base/encounters.ron), que desaparece |
| Prepara | [Escenarios volumétricos modulares](../componentes/29-escenarios-volumetricos-modulares.md) |

## 1. Problema

El combate ya es genérico: comportamientos, planes, mapa de peligro, temple y
vigilancia deciden según la geometría y las fichas, sin preguntar en qué
escenario están. La generación no lo es.

| Qué | Cómo está hoy | Dónde |
|---|---|---|
| Qué escenario se usa | Se elige a mano por objetivo: Miraz → `Palacio`, Zahrim → `DosAlturas`, Kazir → `Campamento`. Nuris y Zarabad tienen las mismas características, pero dan escenarios distintos. | `encounters.ron` |
| A quién se puede atacar, rescatar o robar | Solo a quien tenga una entrada escrita a mano en `encounters.ron`. | `sesion/ataque.rs` |
| Quién defiende | Una lista fija de claves por objetivo. El código descarta a los ausentes y a los muertos, pero no mira quién más está ahí. | `encounters.ron` |
| La forma del lugar | Una receta por variante de `Escenario`, con coordenadas fijas. El azar casi no participa. | `generacion.rs` |
| Puestos de guardia | Solo existen para Palacio y Campamento, con coordenadas y miradas fijas. En los demás escenarios no hay infiltración. | `puestos_de_guardia` |
| Si el combate empieza descubierto | Sí en todos los escenarios, salvo Recinto y Palacio. Por eso en Zarabad te ven venir. | `construir` |
| Entrada, objetivo, defensores | Entrada en (2,8), objetivo y botín en (27,8), defensores en fila desde (17,8). DosAlturas no genera con 3 defensores porque no entran en la fila. | `construir` |
| Semilla | Se sortea una nueva en cada ataque. No hay semilla por lugar. | `sesion/ataque.rs` |
| Anclajes de eventos | `brecha_norte` y `brecha_sur` solo existen en la receta de Recinto, para el evento de Gorun. | `gorun_contacto.ron` |

Este documento reemplaza todo eso por un generador que construye escenarios
**por tipo**, deducido de hechos oficiales del mundo.

## 2. Principios

1. **Por tipo, nunca por lugar ni por personaje.** El código no sabe que existe
   Nuris, ni Miraz. Sabe qué es una ciudad, qué es gobernar y qué es un
   guardia. Que un palacio ponga hoy una puerta siempre en el mismo lugar está
   bien. Que lo haga solo para un lugar no.
2. **Solo información oficial.** El generador lee lo que está en los RON y se
   muestra en el juego (por ejemplo, en el menú de acampar): las
   características del lugar, las relaciones y las características de los
   actores. No hay datos escondidos que armen el lugar desde atrás, ni campos
   de los RON pensados solo para el generador («este lugar tiene palacio»).
3. **Los hechos son de la ficción; las consecuencias las deduce el código.**
   Las relaciones dicen cosas reales de la ficción (`Gobierna`, `GuardiaDe`,
   `Sirviente`), no reglas mecánicas (`fuerteContra`). Qué implican para el
   combate lo decide una lógica en código, que es donde corresponde que esté
   fija y que irá creciendo con reglas nuevas.
4. **Cualquier lugar puede generar un escenario.** Si un personaje se mueve a
   otro lugar, o un diseñador lo cambia de lugar, el ataque sigue funcionando
   sin escribir código.
5. **Modificable sin tocar código.** El juego tiene que poder modificarse. Quien
   crea un personaje, un tesoro o un lugar nuevo solo edita archivos RON, y el
   código tiene que saber usarlo: atacarlo, robarlo, rescatarlo y generar su
   escenario, sin listas que haya que completar aparte.
6. **Sin módulos todavía.** Las recetas de este documento construyen el terreno
   directamente, con funciones simples de dibujo. La construcción modular del
   [doc 29](../componentes/29-escenarios-volumetricos-modulares.md) queda para
   después. Lo único que se cuida ahora es que la receta sea una etapa
   separada del resto de la cadena, para que el día de mañana se pueda
   reemplazar por una construcción modular sin tocar las demás etapas.

## 3. La cadena de generación

```text
Situación ─► Tipo ─► Semilla ─► Receta ─► Análisis ─► Participantes ─► Colocación ─► Validación
```

Cada etapa recibe lo que dejó la anterior y no conoce cómo trabajó. Así cada
una se puede mejorar sola.

### 3.1 Situación

Lo que se conoce antes de generar:

- El lugar del mundo donde está el grupo.
- El grupo del jugador.
- La misión y su blanco:
  - **Matar** a un actor.
  - **Rescatar** a un actor que es `PrisioneroDe` o `EsclavoDe` alguien.
  - **Robar** un objeto.

### 3.2 Tipo de escenario

El tipo se arma en dos capas, que se combinan:

- **Terreno.** Sale de las características del lugar.
- **Asentamiento.** Sale de la situación: quién es el atacado y qué relación
  tiene con el lugar.

Así, un campamento en un bosque es un claro entre árboles, y un campamento en
las lomas es un barranco entre rocas, sin escribir una receta por
combinación.

**Terreno**, en orden de prioridad (gana la primera regla que aplica):

| Regla | Terreno |
|---|---|
| `civilizado` o `poblado` | Calles |
| `boscoso` | Bosque |
| `montanoso`, `empinado` o `elevado` | Ladera |
| `costero` o `maritimo` | Costa |
| Ninguna de las anteriores | Descampado |

**Asentamiento**:

| Regla | Asentamiento |
|---|---|
| El blanco o su custodio `Gobierna` el lugar, y el terreno es Calles | Palacio |
| El blanco o su custodio tiene gente propia en el lugar (sirvientes o guardias), y el terreno no es Calles | Campamento |
| Ninguna de las anteriores | Ninguno: se pelea en el terreno abierto |

Para el robo, el custodio del objeto se deduce en la sección 3.6. Para el
rescate, el custodio es el captor (`PrisioneroDe`/`EsclavoDe`).

Con el contenido actual:

| Ataque | Hechos | Tipo |
|---|---|---|
| Miraz en Nuris | `civilizado`; Miraz `Gobierna` Nuris | Calles + Palacio |
| Zahrim en Zarabad | `civilizado`; Zahrim `Gobierna` Zarabad | Calles + Palacio |
| Kazir en Lomas de Anir | `arido, rocoso, elevado`; tiene guardias en el lugar | Ladera + Campamento |
| Robar la copa en Nuris | Guardada en Nuris; su custodio es quien gobierna Nuris | Calles + Palacio |
| Rescatar a Tamin | Prisionero de Kazir, en Lomas de Anir | Ladera + Campamento |

Las características que no deciden el tipo (por ejemplo `arido` o `rocoso`)
igual llegan a la receta como **ambientación**: deciden si los obstáculos son
rocas, árboles o tiendas, y cuántos hay.

Las reglas viven en una tabla en código, en un solo lugar
(`encuentros/generacion/tipo.rs`). Agregar una regla es agregar una fila.

### 3.3 Semilla del lugar

La semilla de generación se deriva de la semilla de la partida, el lugar y el
tipo. El mismo lugar, atacado de la misma forma, se ve igual durante toda la
partida. Con otro tipo (por ejemplo, atacar a un mercader en Nuris en vez de al
rey) se genera otro escenario del mismo lugar.

La semilla de los **participantes** es otra: se sortea en cada ataque. El
palacio es el mismo, pero quién está adentro ese día puede cambiar (sección
3.6).

### 3.4 Receta

Cada terreno y cada asentamiento tiene su receta (sección 4). La receta
construye el escenario directamente, como hoy, pero en forma procedural: usa la
semilla para decidir tamaños, cantidades y posiciones dentro de los límites de
su tipo, en vez de coordenadas fijas.

Para no repetir loops de pared por pared, las recetas comparten funciones
simples de dibujo:

| Función | Qué hace |
|---|---|
| `rellenar(zona, celda)` | Pinta suelo, muro, vacío o agua en un rectángulo. |
| `dispersar(celda, densidad, zona)` | Rocas, troncos o tiendas sueltos según la semilla, sin tapar los recorridos que la receta reservó. |
| `muro_con_aberturas(línea, aberturas)` | Un muro con huecos; cada hueco queda registrado como conexión. |
| `puerta(abertura)` | Una puerta manual sobre una abertura. |
| `plataforma(zona, altura)` y `escalera(desde, hasta)` | Una superficie elevada con apoyos, y la escalera como conexión vertical. |
| `espacio(nombre, zona)` y `anclaje(nombre, posición)` | Registran un espacio con nombre y un lugar con significado («lugar de honor», «fogata», «tesoro»). |

No son módulos: no se adaptan a lo que ya hay, no tienen conectores ni
resuelven choques entre sí. Son atajos para escribir recetas, y la receta es
responsable de usarlos sin pisarse.

La receta entrega el escenario con tres cosas, que es lo que recibe el resto de
la cadena:

- **Tiles** 3D.
- **Elementos**: hoy, puertas.
- **Contexto**: espacios, conexiones y anclajes.

### 3.5 Análisis

Después de la receta, un análisis recorre el escenario y completa el contexto que la
receta no dejó:

- **Navegación**: superficies, conexiones y alturas.
- **Pasos angostos**, con su ancho y sus rodeos (ya existe: `notas`).
- **La salida del grupo**, en el borde por donde entran.
- **Puestos de guardia y rondas**, deducidos de la geometría, no del tipo:
  - un puesto fijo mirando cada acceso al espacio del blanco, desde adentro;
  - una ronda entre dos accesos del mismo espacio, si hay más de uno;
  - el lugar del jefe en el anclaje de honor (trono, fogata, tesoro), o junto
    al blanco si no lo hay.

  Así cualquier escenario con accesos vigilables permite infiltrarse: un
  campamento tendrá centinelas en sus pasos y rondas entre ellos, sin que
  nadie los escriba para ese campamento.
- **Dónde va el blanco**: el objeto robado en el anclaje de tesoro, el
  prisionero en el lugar más resguardado, el atacado en el anclaje de honor.

Si en el futuro llegan los módulos, cada uno podrá aportar su propio contexto
(una escalera sabe que es una escalera) y el análisis solo completará lo que
falte.

### 3.6 Participantes

Quién está en la pelea se deduce de los actores que están en el lugar y de sus
relaciones con el blanco. Cada participante recibe un **rol de presencia**:

| Rol | Qué hace en el encuentro |
|---|---|
| **Defensor** | Pelea para defender al blanco o al custodio. |
| **Presente** | Estaba ahí. No pelea: se aparta, se esconde o huye. |
| **Ausente** | No se agrega. |

Reglas iniciales. Son la lógica en código del principio 3, y van a crecer:

1. **El blanco** está siempre (si es un actor). En un robo o un rescate, el
   **custodio** también está.
2. **`GuardiaDe` el blanco o el custodio**, en el lugar → siempre está, como
   defensor.
3. **`Sirviente` del blanco o del custodio**, en el lugar → **puede estar**:
   se sortea con la semilla del ataque. Si está:
   - con la característica `guerrero` o `navegante` → defensor;
   - si no → presente.
4. **Quien no tiene relación** con el blanco ni con el custodio → ausente,
   aunque esté en el lugar. Un lugar puede ser una ciudad entera: solo entran
   los que tienen que ver con la pelea.

Ejemplo: un capitán `navegante` que es `Sirviente` del rey puede estar en el
palacio ese día o no; si está, defiende al rey. Una administradora que es
`Sirviente` del rey puede estar; si está, no pelea.

Las condiciones futuras se suman a esta lógica: alguien `cobarde` que no
defiende, alguien débil o un niño que siempre es presente, un `EnemigoDe` que
se alegra del ataque.

**Custodio de un objeto.** El objeto `GuardadoEn` el lugar lo custodia quien lo
lleva (`LlevadoPor`), y si nadie lo lleva, quien gobierna el lugar. Si nadie lo
gobierna, el objeto está en el escenario sin custodio y lo defienden solo los
guardias que haya.

### 3.7 Colocación

Cada participante va a un lugar según su rol:

- **El jefe** (el blanco atacado, el custodio o el captor), al anclaje de
  honor.
- **Los defensores**, a los puestos y rondas del análisis, primero los más
  cercanos al blanco. Los que sobran, cerca del jefe.
- **Los presentes**, en lugares de su espacio lejos de los accesos.
- **El grupo**, en la salida.

Si no entran todos, se colocan en las casillas libres más cercanas a su lugar
ideal, en vez de fallar (lo que hoy le pasa a DosAlturas con 3 defensores).

### 3.8 Validación

Se comprueba:

- que hay recorrido entre la salida y el blanco, y entre todos los
  participantes;
- que la misión se puede cumplir: el objeto está en un lugar alcanzable, el
  prisionero también;
- que hay lugar para todos.

Si algo falla, se prueba de nuevo derivando otra semilla del mismo lugar, con
un máximo de intentos (como hoy, ocho). Como la semilla es derivada, el
resultado sigue siendo el mismo en toda la partida.

## 4. Las recetas de cada tipo

Las recetas buscan ser **reconocibles y variables**. Cada tipo tiene una
estructura fija (un palacio siempre tiene salas encadenadas) y lo demás lo
varía la semilla: tamaños, cantidad, posición de accesos y orientación. La
entrada del grupo puede quedar en cualquier borde; la receta construye todo
en coordenadas relativas a la entrada.

### 4.1 Terrenos

| Terreno | Forma | Varía con la semilla | Ambientación |
|---|---|---|---|
| **Calles** | Manzanas (bloques de casas) separadas por calles y callejones, con una plaza. | Cantidad y tamaño de manzanas, ancho de calles, ubicación de la plaza. | `puerto`/`muelle` → un borde de agua con muelle. `mercado` → puestos en la plaza (obstáculos bajos). |
| **Bosque** | Troncos dispersos con claros. | Densidad, posición de los claros, sendas entre árboles. | `sombreado` → más denso. |
| **Ladera** | Terreno en dos o tres alturas, separadas por desniveles, con rampas o escaleras naturales y rocas. Absorbe a la actual `Montana`. | Cantidad de niveles, dónde están las rampas, rocas. | `riscoEstrecho` → pasos de una casilla. `rocoso` → más rocas. |
| **Costa** | Agua en un borde, arena, rocas. | Forma de la orilla, rocas, entrantes de agua. | `muelle` → un muelle que entra al agua. |
| **Descampado** | Abierto, con pocos obstáculos. | Obstáculos sueltos. | `arido` → arena; `rocoso` → rocas. |

### 4.2 Asentamientos

**Palacio.** Va dentro del terreno Calles: el grupo entra por la calle y el
palacio ocupa el lado opuesto.

- Un edificio con un muro exterior y **dos a cuatro salas** encadenadas: la
  primera es el acceso y la última es la sala de honor, con el anclaje del
  jefe y, si hay robo, el del tesoro.
- **Puerta principal** con puerta manual, y un **acceso de servicio** por
  otro lado.
- Entre salas, aberturas o puertas, a veces más de una. Así puede haber
  rodeos.
- **Columnas** en las salas grandes, que tapan la vista.
- A veces una **galería elevada** con escalera en la sala de honor. Esto
  reemplaza a `DosAlturas`: las dos alturas pasan a ser una variante del
  palacio, no un tipo aparte.

**Campamento.** Va dentro de cualquier terreno que no sea Calles.

- Una **barrera** (barranco en ladera, empalizada en descampado, maleza en
  bosque, agua en costa) que rodea el campamento y se cruza por **uno a tres
  pasos**.
- Adentro, **tiendas** (obstáculos pequeños) y una **fogata** con el anclaje
  de honor.
- Si hay prisionero, un **corral** apartado de la fogata.

Con el análisis de la sección 3.5, los pasos tendrán centinelas y habrá rondas
entre ellos. Es lo que hoy tiene el campamento escrito a mano.

**Ninguno.** Se pelea en el terreno. El blanco está en el lado opuesto a la
entrada, cerca de un anclaje elegido por el análisis (un claro, una roca
alta).

### 4.3 Tamaño

El tamaño del escenario lo elige la receta, entre un mínimo y un máximo por tipo,
según la cantidad de participantes. Hoy todo mide 31×17, y eso deja de ser
obligatorio.

## 5. Qué desaparece

- **`encounters.ron`.** Se deducen:
  - **Atacar**: cualquier actor vivo del lugar que no esté en el grupo.
  - **Rescatar**: cualquier actor del lugar que sea `PrisioneroDe` o
    `EsclavoDe` de alguien, y que no esté en el grupo.
  - **Robar**: cualquier objeto del lugar con la característica `tesoro` que
    no lleve el grupo.
- **`Escenario` como enum de recetas por nombre** (`Recinto`, `Palacio`,
  `DosAlturas`, ...). Lo reemplaza el par terreno + asentamiento.
- **`puestos_de_guardia` por escenario.** Los puestos salen del análisis.
- **`descubierta` por escenario.** Todos los encuentros empiezan con los
  defensores en sus puestos y sin alarma. Si hay puestos, el grupo se infiltra;
  si no, entra abiertamente (la regla de hoy, decisión 3 del doc 14).
- **Coordenadas fijas** de entrada, blanco y defensores.
- **Los textos de presentación por escenario** en `sesion/ataque.rs`. Pasan a
  armarse por terreno y asentamiento («Te preparás para entrar en un palacio»
  + la ambientación).

## 6. Cambios de contenido

| Cambio | Para qué |
|---|---|
| Nueva relación `GuardiaDe` (actor → actor) | Distinguir al guardia del sirviente. |
| Nueva característica `guerrero` | Que un sirviente defienda aunque no sea guardia. |
| Guardia Idris y Guardia Qasim: `Sirviente` → `GuardiaDe` Miraz | Hoy lo de «guardia» solo está en el nombre del archivo. |
| Nazur, Hazek y Sufan: `Sirviente` → `GuardiaDe` Kazir | Son la banda de Kazir: están siempre con él y pelean por él. |
| Gorun y su evento | Se conservan, pero el evento `gorun_contacto` se desactiva: pide anclajes de un escenario fijo. Se traduce cuando el generador esté armado. Gorun queda como un actor más, que se puede atacar como cualquiera. |

Con el contenido actual, el resultado esperado:

| Ataque | Defensores | Presentes posibles |
|---|---|---|
| Miraz | Idris, Qasim | Zulema (administradora) |
| Zahrim | Dahran, si está en Zarabad (es `navegante`) | Sahmun (adivino) |
| Kazir | Nazur, Hazek, Sufan | — |

## 7. Etapas de implementación

Cada etapa deja el juego jugable y los tests pasando.

1. **Receta como etapa separada.** Se separa la receta del resto de
   `construir` (participantes, planes, puestos) y se crean las funciones de
   dibujo de 3.4. Las recetas actuales se reescriben con ellas. El resultado es
   el mismo terreno de hoy. Esta etapa solo mueve código.
2. **Tipo y semilla.** Se reemplaza `Escenario` por terreno + asentamiento,
   deducido con las reglas de 3.2, y se deriva la semilla del lugar. Se borra
   la elección de escenario de `encounters.ron`.
3. **Análisis.** Puestos, rondas, salida y lugar del blanco salen del análisis.
   Se borran `puestos_de_guardia` y `descubierta` por escenario. Zarabad
   empieza sin alarma.
4. **Participantes.** Deducción y colocación por rol (3.6 y 3.7), con
   `GuardiaDe` y `guerrero` en el contenido (sección 6). Se borra `encounters.ron` y se
   desactiva el evento de Gorun. Al principio, los presentes se tratan como
   ausentes.
5. **Recetas nuevas.** Las recetas de la sección 4, con variación por semilla.
   Desaparecen `Recinto`, `DosAlturas` y `Montana` como recetas.
6. **Presentes.** Soporte en el combate para quien no pelea: no ataca, se
   aparta o huye, no cuenta como rival. Es el primer paso hacia los terceros y
   las facciones.

**Tests.** Los tests que dependen de coordenadas fijas (`paso_norte`,
`brecha_norte`, la fila de defensores) se reemplazan por propiedades que se
comprueban sobre muchas semillas: el escenario se genera, hay recorridos, la
misión se puede cumplir, hay puestos donde hay accesos, la misma semilla da el
mismo escenario. Los tests de combate que necesitan una situación exacta arman
su propio terreno con las funciones de dibujo.

## 8. Fuera de alcance

Quedan previstos en el diseño, pero no se implementan ahora:

- **Construcción modular** del doc 29: módulos que se adaptan entre sí, con
  conectores y resolución de choques. Reemplazaría el interior de las recetas
  (3.4), sin cambiar las demás etapas de la cadena.
- **Eventos Lua que piden elementos del escenario.** Se enchufarían como
  requisitos antes de la receta, expresados como roles («un acceso
  alternativo al espacio del blanco»), nunca como coordenadas.
- **Personajes genéricos** sin nombre (guardias de relleno). Se enchufarían en
  la deducción de participantes.
- Pisos interiores de las casas de las calles, techos, saltos y escalada.

## 9. Riesgos

- **Variación que rompe el combate.** Un escenario nuevo puede dejar a la IA
  sin opciones (como pasó con la escalera de DosAlturas). Cada receta nueva se
  prueba con el barrido de escenarios en varias semillas antes de darla por
  buena.
- **Reglas de participantes que dan peleas absurdas.** Por ejemplo, ningún
  defensor porque la banda no salió sorteada. Es un resultado válido de la
  ficción, pero el barrido debe mostrar cuántas veces pasa, para decidir si
  ajustar las reglas o el contenido.
- **Cambio de semilla entre versiones.** La semilla del lugar es estable dentro
  de una versión de las recetas. Una partida guardada con una versión anterior
  puede ver otro escenario después de actualizar; es aceptable.
