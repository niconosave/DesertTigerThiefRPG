# 19. Grafo de pasos: velocidad y un solo criterio

| Campo | Valor |
|---|---|
| Estado | Implementado (2026-12-26); desviaciones en el resultado del PLAN-2026-101 |
| Versión | 0.1 |
| Fecha | 2026-12-26 |
| Plan | [PLAN-2026-101](../../planes/pendientes/2026-12-26-101-lentitud-de-las-acrobacias.md) |
| Desarrolla | [Contrato 16](./16-combate-refactor-en-capas.md) §4.2 (el grafo de pasos) y [contrato 17](./17-acciones-acrobaticas.md) §6.5 (salto) |

## 1. Para qué es este documento

- Dice qué partes del código cambia el PLAN-2026-101 y cómo, paso por paso.
- Describe el código de alrededor, que no se toca pero en el que tienen que
  encajar los cambios.
- Fija las condiciones que no pueden romperse y cómo se comprueban.

**Cómo leerlo.** Los nombres entre `comillas` son referencias para ubicar el
código; la explicación no depende de ellos. Las rutas son relativas a
`crates/desert-tiger-core/src/encuentros/`, y los números de línea son los de
`a2518f9`.

**Fuera de este documento:**
- Acotar quién trepa y por dónde: es una mejora aparte, y por ahora no se usa
  (decisión del usuario del 2026-12-26). Este plan no agrega nada para ella.
- Los arreglos de la [revisión](./revision-acrobacias-2026-12-26.md): caer al
  agua, el botín desde el agua, el incapacitado que no se ve, y los límites de
  `Vecinos` (16) y `Pasos` (64).
- «El botín no flota», repetido en cuatro lugares (incoherencia C del plan).
- Las distancias de la lectura (`direccion/lectura.rs:385`) dicen «pulsos» y
  suman el costo de ruta. Queda anotado; no se toca.

## 2. El contexto: cómo está armado hoy

### 2.1 El terreno y quién lo responde

- **`Terreno`** (`mundo/terreno.rs:12`) es la forma de preguntar por el mapa:
  - qué hay en una casilla (`celda`);
  - si hay un obstáculo (`obstaculo_en`);
  - si hay una puerta cerrada (`puerta_cerrada_en`);
  - las escaleras que pasan por ahí (`conexiones_en`);
  - y el tamaño del mapa.
- **Lo responden tres:**
  - el `Encuentro` (`espacio.rs:782`): el mapa real;
  - la `Perspectiva` (`mundo/perspectiva.rs:161`): lo que sabe una mente.
    Para el grupo es su memoria, y lo que no vio es vacío (`Celda::Vacio`).
    Para los demás es el mapa real;
  - `TerrenoAgua`, solo en las pruebas de `terreno.rs`.
- **Las reglas de movimiento** son funciones de `mundo/terreno.rs`, escritas
  una sola vez para cualquier `Terreno`:
  - apoyos: `suelo` (79), `en_pared` (125), `en_superficie` (136), `apoyado`
    (146), `apoyado_transitable` (151);
  - cuerpo y paso: `celda_libre_perfil` (205), `esquinas_libres` (214),
    `obstaculo_en_perfil` (431), `transitable` (732), `transitable_abriendo`
    (692);
  - caminar: `vecinos` (571), `contactos` (617), `clase_paso` (660);
  - trepar: `transicion_trepa` (252), `trepadas` (272);
  - saltar: `transicion_salto` (300), `saltos` (335);
  - nadar: `transicion_nado` (161), `nadadas` (173);
  - clasificar un par: `es_trepa` (376), `es_salto` (383), `es_nado` (387);
  - todos juntos: `pasos` (667).
- Ninguna guarda nada: cada una vuelve a preguntar al `Terreno`. Por eso
  armar el grafo pregunta muchas veces lo mismo (causa 3 del plan).
- Ninguna regla mira columnas enteras: lo más lejos que mira una regla es la
  casilla de abajo, la de arriba y las vecinas. El salto, además, mira hasta 5
  casillas en línea recta. Eso define cuánto hay que recalcular en un
  rearmado parcial (§3, paso 7).

### 2.2 El grafo de pasos

- **`GrafoPasos`** (`mundo/grafo.rs:16`) tiene, para cada casilla apoyada
  (suelo, pared o superficie del agua), la lista de pasos que se pueden dar
  desde ahí. Cada paso tiene:
  - la clase (`ClasePaso`): `Libre`, `Puerta`, `Trepar`, `Saltar(d)` o
    `Nadar`;
  - marcas: caminable, contacto, trepar, saltar, nadar.
- **Guarda además:**
  - tres conjuntos de casillas: apoyadas (`con_pasos`), transitables y
    transitables abriendo puertas;
  - el sector de cada casilla (`componentes`).
- **`construir`** (`grafo.rs:42`) va casilla por casilla:
  1. pregunta si está apoyada;
  2. agrega caminar (`vecinos`), trepar (`trepadas`), saltar (`saltos`, 96
     pruebas) y nadar (`nadadas`), en ese orden;
  3. no repite destinos: si un par ya está, gana la clase que llegó primero.
- **Después arma los sectores** uniendo todo lo que no es salto (con
  *union-find*). Cada paso une sus dos puntas, aunque solo se pueda dar en un
  sentido (ver la decisión 8).
- **Las consultas:**
  - `vecinos`, `contactos` y `caminables` (`filtrar`, 156) sacan las
    acrobacias;
  - `pasos` (179) copia todo a un `Pasos` de 64 lugares;
  - `componente` (188), `transitable` (199) y `transitable_abriendo` (193).
- **`vacio`** (137) es un grafo sin pasos. Solo se usa mientras se arma el
  grafo del grupo (la perspectiva provisoria, `perspectiva.rs:286`), para que
  las reglas lean la memoria sin un grafo a medio armar. Ninguna búsqueda
  corre sobre él.
- **El contrato 16 §4.2** dice que el grafo es un caché de las reglas y no
  tiene reglas propias. La decisión 1 del plan le agrega una, que se escribe
  en el contrato 17 §6.5.4.

### 2.3 Dos mentes, dos grafos, y cuándo se rearman

| Grafo | Quién lo usa | Se rearma cuando cambia | Dónde |
|---|---|---|---|
| Real | rivales, guardias, civiles; `perspectiva_real` | una puerta (`revision_geometria`) | `grafo_real`, `perspectiva.rs:308` |
| Del grupo | las fichas del grupo | una puerta, los espacios descubiertos o la versión de la memoria | `mente_del_grupo` y `calcular_mente_del_grupo`, `perspectiva.rs:258` y `283` |

- `perspectiva_de` (`perspectiva.rs:225`) elige la mente: el grupo usa su
  memoria y su grafo; los demás, el real. Cada llamada copia la lista de
  fichas.
- **Medido en los 33 escenarios:** 383 armados.
  - 66 son el primero de cada escenario (33 del real y 33 del grupo).
  - 47 rearmados del real, todos por puertas.
  - 270 rearmados del grupo: 47 por puertas, 100 por espacios descubiertos y
    123 por memoria.

### 2.4 La pizarra: lo que se guarda entre consultas

- **`Pizarra`** (`perspectiva.rs:372`) guarda:
  - los dos grafos, cada uno con su clave;
  - las rutas de cada ficha, con su `ClaveRutas` (`espacio.rs:15`). La clave
    tiene:
    - el grafo, comparado por identidad: tiene que ser el mismo objeto
      (`Arc::ptr_eq`, `espacio.rs:53`), no uno igual;
    - la casilla y el bando de la ficha, y si lleva el botín;
    - las fichas en pie, con sus fallos trepando y saltando;
    - el pulso, si el grupo va en sigilo;
  - los conos de vista (por revisión de geometría);
  - las rutinas de los guardias;
  - los campos de salida (por grafo, bando y versión de las notas);
  - los esqueletos de la postura (por grafo).
- **Consecuencia:** un grafo nuevo invalida rutas, campos de salida y
  esqueletos, aunque sea idéntico al anterior. Pasa en 13 de los 270
  rearmados del grupo.

### 2.5 Quién recorre los pasos

Doce lugares del núcleo leen `pasos()`:

| Lugar | Para qué | Qué pasos usa hoy | Costo |
|---|---|---|---|
| `espacio.rs:717`, `recorrer_fisicas` | rutas de cada ficha | todos, salvo: trepar o saltar con 5 fallos, nadar con el botín, saltar al sector de origen | costo de ruta, más un extra |
| `espacio.rs:742` (dentro del anterior) | respaldo sin sectores: nunca corre, porque siempre hay grafo | sin saltos | — |
| `peligro.rs:315`, `inundar` | mapa de peligro | todos, salvo saltar al sector de origen | pulsos |
| `peligro.rs:330` (dentro del anterior) | la búsqueda repetida (causa 2) | sin saltos | — |
| `peligro.rs:222`, `alcanzan_pronto` | quién puede golpear cada casilla el próximo pulso | los de un pulso, pero para solo en suelo: no en pared ni en agua | — |
| `amenaza.rs:172`, `campo_salida` | distancia a la salida | todos, sin control de sector | pulsos |
| `direccion/lectura.rs:400`, `distancias_por_camino` | la lectura del rival | todos, sin control | costo de ruta |
| `generacion/analisis.rs:200`, `distancias_trepando` | análisis del escenario (respaldo) | todos, sin control | uno por paso |
| `direccion/postura.rs:253`, esqueleto | postura | solo caminar, y solo entre casillas de suelo | — |
| `vigilancia.rs:1200`, sigilo | rutas sigilosas | solo caminar (las ramas de las otras clases nunca corren) | — |
| `direccion/reparto.rs:1174` | retirada: pasos que acercan a la salida | todos | — |
| `mundo/perspectiva.rs:119` | la consulta misma, para las demás | — | — |

### 2.6 De la ruta a la intención

- **Las búsquedas entregan**, para cada casilla, el costo y la primera
  casilla del camino (`MapaRutas`, `espacio.rs:9`; `ruta_hacia`,
  `recorrer_rutas`). No dicen cómo se llega a esa primera casilla.
- **`intento_hacia`** (`espacio.rs:362`) lo averigua de nuevo con las reglas
  sobre el mapa real. Pregunta, en orden: ¿es trepar (`es_trepa`)?, ¿saltar
  (`es_salto`)?, ¿nadar (`es_nado`)? Si nada de eso, caminar.
- **`intento_hacia_ficha`** (`espacio.rs:376`) hace lo mismo, y si la ficha
  lleva el botín y el paso es nadar, espera.
- **Lo llaman:**
  - cinco lugares del reparto (`direccion/reparto.rs:609, 617, 764, 901 y
    1203`);
  - dos pruebas de Tres travesías (`generacion/de_prueba.rs:837, 846 y 865`).
- **Arman pasos de caminar sin pasar por ahí:** el sigilo
  (`vigilancia.rs:1333`) y la carrera (`direccion/reparto.rs:800`). Los dos
  eligen entre vecinas caminables.
- **Medido en los 33 escenarios:** de 12.863 pasos convertidos, en los 12.863
  la clase que guarda el grafo de la ficha es la misma que calcula
  `intento_hacia`.

### 2.7 Las reglas del pulso

- **Fase 4, `validar_intentos`** (`reglas/mod.rs:15`):
  - sin ubicar al blanco, se espera;
  - moverse a donde ya está es esperar;
  - el que quedó plantado espera;
  - caminar hacia una puerta cerrada es abrirla.
  - **No mira si el paso se puede dar.**
- **Fase 7, `fase_movimiento`** (`reglas/mover.rs:6`) y
  `resolver_desplazamientos` (`reglas/desplazarse.rs`):
  - nadar: revisa `es_nado` en el mapa real (`desplazarse.rs:329`);
  - trepar: tirada (dificultad 3) y tope de fallos; **no revisa que sea una
    trepada**;
  - saltar: tirada por distancia y tope; **no revisa la trayectoria**;
  - caminar: reparte los destinos entre los que se mueven; **no revisa que sea
    una vecina**.
- **Hoy eso no rompe nada**, porque la IA solo propone pasos de su grafo.
  Medido: de 12.863 pasos propuestos en los 33 escenarios, los 12.863 se
  podían dar en el mapa real (12.345 caminando, 336 trepando, 164 saltando y
  18 nadando).
- **Pero si la memoria del grupo no coincide con el mapa real**, un paso
  imposible pasaría. Lo que el grupo no vio no da problema: en su memoria es
  vacío, y por ahí no hay pasos. El problema es lo que cambió sin que lo
  viera. Por ejemplo (por lectura, no lo vi pasar):
  - el grupo recuerda abierta una puerta que un guardia cerró, y planea un
    salto que pasa por ella;
  - `intento_hacia` mira el mapa real: con la puerta cerrada no es un salto,
    ni trepar, ni nadar, así que lo convierte en «caminar»;
  - caminar no se revisa: la ficha aparece en el destino del salto, hasta
    cinco casillas más allá, del otro lado de la puerta.
  - Ver la decisión 9.

### 2.8 Herramientas de medición y control

- **Feature `perfil`:** etiquetas de tiempo (`perfil::medir`) y contadores
  (`perfil::contar`).
- **`medicion_pulsos`:** prueba ignorada de la app, con `ESCENARIOS`
  (`todos` o una lista), `PULSOS`, `SEMILLA` y `PICOS`.
- **Feature `verificar_pizarra`** (`perspectiva.rs:297`): una vez por pulso,
  recalcula lo guardado y lo compara.
- **El banco `capacidad_combate`:** siempre sin `GRABAR`.

## 3. Los cambios, paso por paso

Los pasos son los del plan. Cada uno se cierra con un commit.

### Paso 1. La regla del salto en el contrato 17

**Qué cambia.** El contrato 17 §6.5.4 pasa a decir que un salto existe solo
si:
- cumple la trayectoria y el hueco, como hoy;
- no sale de la superficie del agua (decisión 2); sí puede llegar al agua;
- puede salir de una pared en la que uno está agarrado (decisión 3), como
  hoy;
- cae en otro sector que el de su origen (decisión 1). Un sector es, con la
  decisión 8, el conjunto de casillas entre las que se va y se vuelve sin
  saltar.

**Quién aplica qué:**
- Las reglas del pulso aplican la trayectoria, el hueco y el agua.
- El sector lo aplica solo el grafo: decide qué saltos tiene la IA como
  opción.
- El contrato 16 §4.2 gana una nota: el grafo aplica esta regla del contrato
  17, y es la única regla que no está en `terreno.rs`.
- El contrato 17 §6.5.8 se reescribe: postura y sigilo siguen caminando; las
  demás búsquedas usan los saltos del grafo, sin control propio (decisión 7).

### Paso 2. El grafo: la tabla, los sectores y los saltos entre sectores

**La tabla (causa 3a).**
- **Qué es:** un tipo nuevo, `TablaTerreno` (nombre provisorio), en
  `mundo/grafo.rs` o en un archivo propio. Copia, de cada casilla, `celda`,
  `obstaculo_en` y `puerta_cerrada_en` del terreno con que se arma: el
  `Encuentro` para el grafo real, o la perspectiva provisoria para el del
  grupo.
- **Cómo se usa:** la tabla responde como un `Terreno` más; las escaleras se
  las pide al terreno de origen. `construir` arma la tabla y aplica las
  reglas sobre ella.
- **Qué no cambia:** las reglas. Siguen siendo las mismas funciones; solo
  cambia a quién le preguntan.
- **Medido en el experimento:** armar baja de unos 17 a unos 7 ms por vez.

**El orden del armado:**
1. Por casilla: si está apoyada, si es transitable, si es transitable
   abriendo; y los pasos de caminar, trepar y nadar.
2. Los sectores (*union-find*) con esos pasos. Con la decisión 8, solo con
   los que tienen vuelta.
3. Por casilla, los saltos: para cada destino posible, primero se mira si
   está en otro sector; solo entonces se prueba `transicion_salto`. Se guardan
   los que pasan.
4. La lista final de cada casilla queda en el orden de hoy: caminar, trepar,
   saltar, nadar.

**Por qué el orden importa.** Las búsquedas desempatan por el orden en que
encuentran los pasos. Si cambia el orden, pueden cambiar caminos de igual
costo y, con ellos, los desenlaces del banco. Conservarlo deja los cambios de
comportamiento solo donde las decisiones lo piden.

**No se salta desde el agua (decisión 2).** Va en `transicion_salto`
(`terreno.rs:300`): si el origen es superficie del agua, no hay salto. Como
es una regla, vale para el grafo y para cualquiera que la consulte.

**Medido en el experimento** (sectores y saltos entre sectores, más la causa
2): todo el pulso pasa de 37,0 a 15,6 s en los 33 escenarios; armar el grafo,
de 23,2 a 5,8 s.

### Paso 3. Las marcas por casilla (causa 3b)

**Qué cambia.**
- En la misma pasada de la tabla se calculan, una vez por casilla, las
  respuestas que hoy se recalculan por cada vecina:
  - suelo, en pared, en superficie;
  - apoyada y apoyada transitable;
  - lugar para el cuerpo (`celda_libre_perfil`);
  - transitable y transitable abriendo.
- Las reglas de trepar, nadar y saltar leen esas marcas en vez de
  recalcularlas.

**Cómo, sin escribir dos veces las reglas** (propuesta mía):
- El trait `Terreno` gana una pregunta por cada marca, con una respuesta por
  defecto que calcula la regla como hoy.
- El `Encuentro` y la `Perspectiva` usan la respuesta por defecto.
- La tabla contesta con la marca guardada.
- Las reglas pasan a preguntar por el trait (`t.apoyado(p)`) en vez de
  llamar a la función directa (`apoyado(t, p)`).
- Cada marca se calcula con la regla de siempre, sobre la tabla, en orden:
  primero las que solo miran casillas, después las que miran otras marcas.

**Qué no cambia:** lo que deciden las reglas.

**Cuidado:** la marca guardada tiene que valer lo mismo que la regla. Se
comprueba con el grafo: armado con marcas tiene que dar idéntico al armado
sin marcas. Eso se prueba en una copia aparte durante el paso; no queda como
prueba.

### Paso 4. Los pasos prestados, sin copiar

**Qué cambia.**
- `GrafoPasos` agrega una consulta que devuelve los pasos de una casilla
  prestados, sin copiarlos.
- `Perspectiva::pasos` (`perspectiva.rs:117`) devuelve una de dos:
  - prestados, si la casilla está en el grafo;
  - calculados con `terreno::pasos`, si no está. En las mediciones no pasó
    nunca.
- Los once lugares que la usan (§2.5) se leen igual: una lista de pares
  (casilla, clase).
- Hoy el grafo guarda tríos (casilla, clase, marcas). Hay dos formas de
  prestarlos como pares: guardar aparte la lista de pares, como en el
  experimento, o que la consulta devuelva los tríos y cada lugar lea los dos
  primeros. Se elige al implementar, por lo que cueste en memoria.

**Medido en el experimento** (junto con la causa 4): en el total de los 33
escenarios, el mapa de peligro baja de 3,2 a 2,2 s y las rutas físicas, de
1,4 a 1,0 s.

### Paso 5. Un solo criterio en las búsquedas (decisión 7) y el peligro

**Qué cambia:**
- **`recorrer_fisicas`** (`espacio.rs:660`): sale el control «no saltar al
  sector de origen» y su búsqueda de respaldo. Quedan los controles propios de
  la ficha: los cinco fallos y el botín.
- **`inundar`** (`peligro.rs:260`):
  - sale el control de sector y la búsqueda repetida
    (`alcanzables_sin_salto`, la causa 2);
  - sale la pregunta al terreno por cada paso (`apoyado_transitable`, línea
    357; la causa 4). Siempre da sí, porque todo destino de un paso del grafo
    es transitable abriendo o apoyado transitable (§4, condición 5).
- **`alcanzan_pronto`** (`peligro.rs:173`): para donde para `inundar`, también
  en pared y en el agua. Hoy solo para en suelo (`transitable_abriendo`,
  línea 202), aunque su comentario dice que usa las mismas reglas de paso que
  `inundar`. Queda solo el control de quién ocupa la casilla.

**Qué no cambia:**
- El golpe de 27 casillas del peligro.
- `campo_salida`, `distancias_por_camino` y `distancias_trepando`: ya usan
  todos los pasos sin control. Con el paso 2 dejan de ver saltos dentro de un
  sector.

**Cambios de comportamiento** (los que pide la decisión 7):
- Una ruta puede saltar a otro sector y volver a saltar al de origen, si es
  más corto. Hoy, en rutas y peligro no puede; en salida y lectura sí.
- Un rival que puede llegar al lado tuyo trepando o nadando un pulso cuenta
  como que «golpea pronto».

### Paso 6. El primer paso con su tipo (decisión 5) y las reglas que lo revisan (decisión 9)

**El tipo sale del grafo:**
- `GrafoPasos` gana una consulta: la clase del paso de una casilla a otra, si
  existe. Busca en la lista de la casilla de origen, que tiene pocas
  decenas de pasos.
- **Por qué alcanza con preguntarle al grafo** (propuesta mía): el grafo
  guarda un solo paso por cada par de casillas (§4, condición 6), y es el
  mismo grafo con el que buscó la ficha. La clase que devuelve es la del
  paso que usó la búsqueda. No hace falta que las búsquedas carguen el tipo:
  `MapaRutas` y sus usuarios no cambian.
- **`intento_hacia`** (`espacio.rs:362`) recibe el grafo de la ficha y
  convierte la clase: `Trepar`, `Saltar`, `Nadar`; y `Libre` o `Puerta` es
  caminar. Si el paso no está en el grafo, caminar (las reglas lo revisan).
- **Para no copiar las fichas en cada conversión**, una consulta nueva da el
  grafo de una ficha sin armar su perspectiva entera (`grafo_de`, nombre
  provisorio). La usa también `perspectiva_de`.
- **`intento_hacia_ficha`**: igual que hoy, con el botín.
- **Los que lo llaman** no cambian. Las pruebas de Tres travesías
  (`de_prueba.rs:846` y `865`) pasan el grafo.
- **`es_trepa`, `es_salto` y `es_nado`** dejan de usarse para decidir.
  Quedan para las reglas.

**Las reglas revisan el paso en el mapa real (decisión 9):**
- En la fase 4 (`validar_intentos`, `reglas/mod.rs:15`), antes de convertir
  la puerta cerrada en abrir:
  - caminar: la casilla tiene que estar en los `vecinos` reales (incluye
    puertas y escaleras);
  - trepar: `es_trepa` en el mapa real;
  - saltar: `transicion_salto` en el mapa real (trayectoria, hueco, no desde
    el agua);
  - nadar: `es_nado` en el mapa real. Pasa de la fase 7
    (`desplazarse.rs:329`) a la 4, para que las cuatro estén en un lugar.
- Si el paso no se puede dar, la ficha espera.
- **Costo:** una pregunta por ficha y por pulso, la del tipo elegido, sobre
  las dos casillas del paso. No se recalcula ningún camino. Hoy
  `intento_hacia` hace hasta tres (trepar, saltar, nadar) por cada paso.
- **Medido:** hoy no pasa nunca en los 33 escenarios (§2.7). Es una red: no
  cambia nada de lo que se ve.
- **Por qué va con la decisión 5:** con el tipo sacado del grafo, en el
  ejemplo de la puerta (§2.7) la ficha tiraría el salto y lo lograría a
  través de la puerta cerrada, porque saltar tampoco se revisa. La única
  mirada al mapa real, que hoy está en `intento_hacia`, se va; esta la
  reemplaza en el lugar que le corresponde, las reglas.

### Paso 7. Rearmar solo lo que cambió

**Lo medido** (33 escenarios, comparando una foto del mapa en cada armado
contra la del armado anterior):

| | Rearmados del grupo | Rearmados del real |
|---|---|---|
| Total | 270 | 47 (puertas) |
| No cambia ninguna casilla | 13 | 0 |
| Cambian de 1 a 5 casillas | 69 | 47 |
| De 6 a 20 | 61 | — |
| De 21 a 100 | 75 | — |
| Más de 100 | 52 | — |

Cuánto del grafo habría que recalcular (las casillas con pasos a 6 o menos en
horizontal y 2 o menos en vertical de un cambio):

| | Del grupo | Del real |
|---|---|---|
| En total | 17 % | 6 % |
| Menos del 10 % | 62 rearmados | 45 |
| Del 10 al 25 % | 147 | 2 |
| Del 25 al 50 % | 27 | — |
| La mitad o más | 21 | — |

- En los 13 rearmados sin cambios, el grafo sale idéntico: la foto (qué hay,
  obstáculo, puerta) tiene todo lo que el grafo usa. En ningún caso la foto
  quedó igual y el grafo cambió.
- Una puerta cambia de 1 a 5 casillas, unas 2 en promedio; hoy rearma los
  dos grafos enteros.

**Qué se guarda:** con cada grafo, en la pizarra, su tabla (la foto del
paso 2).

**Al rearmar:**
1. Se arma la tabla nueva: una pasada por todas las casillas.
2. Se compara con la vieja: salen las casillas cambiadas.
3. **Ninguna cambió:** se reusa el mismo grafo, el mismo objeto. Las rutas,
   los campos de salida y los esqueletos guardados siguen valiendo (pero ver
   §4, condición 9).
4. **Cambió más de un cuarto de las casillas con pasos** (umbral a ajustar
   midiendo), o un sector se partió (punto 7): armado entero, como hoy.
5. **La zona:** las casillas a 6 o menos en horizontal y 2 o menos en
   vertical de un cambio. Sale de lo que miran las reglas: el salto más largo
   es de 5, más una casilla de las marcas; y en vertical, la casilla de abajo
   y la de arriba del destino. El número exacto se fija al implementar,
   leyendo cada regla, y lo controla la prueba de igualdad.
6. En la zona se recalculan las marcas y los pasos de caminar, trepar y
   nadar. Fuera de la zona se copian.
7. **Los sectores se recalculan enteros**, porque un cambio chico puede unir
   dos sectores lejanos. Es rápido. Después se compara con los viejos:
   - **si dos sectores se unieron**, los saltos entre ellos sobran y se
     borran. Para eso se filtran todos los saltos con los sectores nuevos;
   - **si un sector se partió**, habría saltos nuevos entre sus partes que
     antes ni se probaban. Se arma entero. Por lo que dice el código, partir
     un sector requiere descubrir un obstáculo que corte un paso (las puertas
     cerradas siguen uniendo); se cuenta al implementar.
8. Los saltos de la zona se buscan de nuevo, con los sectores nuevos.
9. La lista final queda en el orden de siempre (paso 2).

**Qué se espera:** el rearmado de las puertas y los rearmados chicos del
grupo cuestan una fracción del armado entero; los 21 grandes siguen enteros.
Cuánto bajan los picos se mide en este paso; no lo calculé.

### Paso 8. Código muerto

- **Postura** (`direccion/postura.rs`):
  - los mapas de fallos de `Evaluador::nuevo` (169, 171, 397 a 405);
  - `agotado_desde` (416);
  - los filtros de trepar, saltar y nadar sobre pasos que el esqueleto ya
    sacó (462, 750 a 756 y 900).
- **Sigilo** (`vigilancia.rs`): las ramas de trepar, saltar y nadar
  (1225 a 1235), después de un filtro que ya las saca (1207 a 1209).
- **Avisos del compilador:** `Encuentro::apoyado` (`espacio.rs:345`) y
  `terreno::clase_entre` (`terreno.rs:361`).
- **Las búsquedas de respaldo** que salen en el paso 5.

### Pasos 9 a 11. Pruebas, medición y documentos

Ver §5 y el plan.

## 4. Condiciones que no pueden romperse

1. **Las reglas de `terreno.rs` deciden igual que hoy**, salvo «no se salta
   desde el agua».
2. **Lo que guarda el grafo es lo que dirían las reglas**, más la regla de
   sectores del contrato 17.
3. **El rearmado parcial da exactamente el mismo grafo que el armado
   entero.** `GrafoPasos` ya se puede comparar entero (`PartialEq`).
4. **El orden de los pasos de cada casilla** es caminar, trepar, saltar,
   nadar, como hoy.
5. **Todo destino de un paso del grafo es transitable abriendo o apoyado
   transitable.** Por lectura: caminar exige suelo y nada en el cuerpo
   (`vecinos`, `terreno.rs:571`), y trepar, saltar y nadar exigen apoyado
   transitable en el destino. Se controla con una aserción que solo corre en
   `debug`.
6. **Un par de casillas tiene un solo paso en el grafo**, con una sola clase.
7. **Una ficha solo da un paso que existe en el mapa real** (decisión 9).
8. **Las búsquedas no tienen reglas propias de saltos** (decisión 7). Solo
   las de la ficha: los fallos y el botín.
9. **Reusar el mismo grafo solo si la tabla no cambió.** Antes, se revisa que
   cada cosa guardada en la pizarra con el grafo como clave no lea de la
   memoria algo que la tabla no tenga, por ejemplo la posición recordada de
   un elemento. Si alguna lo hace, eso entra en su clave.

## 5. Pruebas y aceptación

**Lo que tiene que seguir igual:**
- Las suites con las fallas de base: núcleo 3, app 1 y terminal 39.
- Tres travesías (plan 099): las rutas nadan, trepan y saltan, en ese orden.
- Compila sin avisos en `release` y en `debug`.

**Pruebas nuevas, solo las críticas:**
- **No se salta desde el agua:** en las pruebas de `terreno.rs`, con
  `TerrenoAgua`: desde la superficie no hay salto; hacia el agua sí.
- **Rearmado parcial igual al entero:** en Tres travesías, abrir y cerrar una
  puerta y comparar el grafo real rearmado por partes con uno armado entero.
  Además, en el paso 7, `verificar_pizarra` compara cada rearmado parcial con
  un armado entero, y la suite del núcleo corre una vez con esa feature.
- **Un paso imposible se espera:** caminar hacia una casilla que no es
  vecina termina en esperar.

**Medición:**
- `medicion_pulsos` en los 33 escenarios después de los pasos 2, 3, 5 y 7,
  contra `a2518f9` (hoy) y `7445a8d` (antes de las acrobacias), alternando
  versiones. Los picos, con `PICOS`.
- El banco, sin `GRABAR`. Si cambian los desenlaces, se habla antes de grabar
  una referencia nueva.

## 6. Riesgos

- **Cambios de comportamiento:** las decisiones 2, 7 y 8 cambian qué saltos
  hay y cómo cuenta el peligro. Pueden cambiar desenlaces del banco. Se mira
  cada cambio antes de aceptarlo.
- **El rearmado parcial es lo más delicado:** si la zona queda corta, el
  grafo queda viejo en algún rincón. Lo cubren la prueba de igualdad, la
  verificación de la pizarra y el armado entero cuando cambia mucho.
- **Reusar el mismo grafo** puede dejar cosas guardadas viejas si alguna
  depende de algo fuera de la tabla (condición 9).
- **Las marcas** tienen que valer lo mismo que las reglas (paso 3).
- **Pruebas que arman intenciones a mano** (`direccion/combate.rs:2774` y
  `2851`) pueden chocar con la decisión 9 si mueven a una casilla que no es
  vecina. Se adaptan con el cambio mínimo.
- **`rustfmt`** archivo por archivo. Formatear `encuentros/mod.rs` reformatea
  `resultado.rs`, y eso se revierte.

## 7. Preguntas abiertas

Ninguna. Las decisiones 1 a 9 del plan están tomadas; la 8, con la forma A:
los pasos de un solo sentido quedan en el grafo como hoy, y solo dejan de
contar para armar los sectores. ~~Si la 8 sale con la forma B, el paso 2 suma
sacar del grafo los pasos de pared a cornisa, y el contrato 17 §6.5.5
cambia.~~
