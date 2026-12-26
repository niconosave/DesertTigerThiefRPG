# Plan: la lentitud que trajeron las acrobacias

| Campo | Valor |
|---|---|
| ID | PLAN-2026-101 |
| Estado | Implementado (2026-12-26): pasos 1 a 11 hechos; falta la prueba jugable |
| Creado | 2026-12-26 |
| Actualizado | 2026-12-26 |

## Resultado buscado

Que el pulso vuelva a estar cerca de lo que costaba antes de las acrobacias,
sin perder lo que las acrobacias hacen: trepar, saltar y nadar siguen
existiendo para las rutas, el peligro y las reglas. Y que todos los
recorridos del combate vean las mismas aristas con el mismo criterio.

## Referencias

- [Contrato 19, grafo de pasos: velocidad y un solo criterio](../../tecnica/acciones/19-grafo-de-pasos-velocidad-y-criterio.md):
  el diseño técnico de este plan. Dice qué código se toca en cada paso, y
  describe el código de alrededor.
- [Contrato 16, refactor en capas](../../tecnica/acciones/16-combate-refactor-en-capas.md),
  §4.2: el grafo de pasos es un caché de las reglas y no tiene reglas propias.
- [Contrato 17, acciones acrobáticas](../../tecnica/acciones/17-acciones-acrobaticas.md),
  §6.5.4 (la puerta del salto) y §6.5.8 (quién cuenta los saltos).
- [PLAN-2026-097](./2026-12-24-97-saltar.md), desviaciones: la puerta del
  salto se hizo comparando componentes del grafo.
- [PLAN-2026-100](./2026-12-26-100-integrar-acrobacias-y-equipamiento.md),
  resultado: la medición que mostró la lentitud.
- [Revisión del código de acrobacias](../../tecnica/acciones/revision-acrobacias-2026-12-26.md),
  puntos 5, 6, 8 y 9.

## Cómo se midió

- **Con qué:** `medicion_pulsos` en los 33 escenarios, con la feature
  `perfil`, que mide por etiquetas. Además, contadores y etiquetas temporales
  puestos en copias aparte del repo, que no quedan.
- **Contra qué:** `7445a8d` (el equipamiento, antes de unir) contra
  `a2518f9` (hoy).
- **Ruido:** la máquina estaba cargada mientras medía. Por eso, además de
  tiempos, cuento trabajo (casillas, aristas, consultas al terreno), que no
  depende de la carga.
- **Tiempos confiables:** la comparación final se hizo sin etiquetas, en
  cuatro escenarios, alternando las versiones y en dos vueltas. Las dos
  vueltas dieron lo mismo.
- **Experimentos:** para saber cuánto pesa cada causa, probé arreglos en una
  copia aparte. No son el código propuesto: son la forma más corta de medir.

## Lo que se mide hoy

Media por pulso, en milisegundos, sin etiquetas:

| Escenario | Antes | Hoy |
|---|---|---|
| Calles, barrio viejo, muelle, blanco al agua | 2,2 | 38,5 |
| Calles, barrio ordenado, puerto | 4,6 | 34,8 |
| Fuerte en descampado | 9,0 | 35,6 |
| Palacio, barrio ordenado, puerto | 5,4 | 13,0 |

En los 33 escenarios, la suma de las medias pasa de 144 a 927 ms, y la
generación de 1,5 a 4,8 segundos.

Lo que más sube, en tiempo total de los 33 escenarios con etiquetas (las
etiquetas se anidan: una puede contener a otra):

| Etiqueta | Antes | Hoy | Veces |
|---|---|---|---|
| Todo el pulso (`avanzar`) | 5,8 s | 37,0 s | igual |
| Armar el grafo de pasos | 0,8 s | 23,2 s | igual (387) |
| Percibir | 1,8 s | 18,9 s | igual |
| Reparto | 1,9 s | 10,6 s | igual |
| Mapa de peligro | 0,2 s | 8,1 s | igual |
| Consultas al terreno (`obstaculo_en`) | 7,3 millones | 202 millones | — |

El grafo se rearma la misma cantidad de veces que antes (cuando el grupo
descubre algo); lo que cambió es cuánto cuesta cada armado: de unos 2 ms a
unos 60.

## Las causas, de la que más pesa a la que menos

### 1. El grafo guarda saltos que nadie puede usar

**Qué pasa.**
- Para cada casilla, el grafo prueba 96 saltos posibles: 8 direcciones, 4
  distancias y 3 alturas. Cada prueba mira hasta 4 casillas intermedias.
- La puerta del salto (contrato 17 §6.5.4) pide que alguna intermedia no
  sea suelo. Eso pasa en todo borde: un desnivel, el agua, el aire al lado
  de una pared. Por eso aparecen saltos en casi todos lados.
- Después, cada búsqueda descarta el salto si el destino está en el mismo
  **sector** que el origen de la búsqueda. Llamo «sector» a las casillas que
  se tocan caminando, trepando o nadando, sin saltar; en el código se llaman
  componentes.

**Cuánto pesa** (contado en dos escenarios):

| | Blanco al agua | Fuerte |
|---|---|---|
| Aristas del grafo que son saltos | 66 % | 59 % |
| Saltos dentro de un mismo sector | 97,4 % | 100 % |
| Sectores en el mapa | 48 | 3 |
| Saltos desde el agua | 44 % | — |
| Saltos desde una pared | 35 % | 88 % |

- Buscar saltos se lleva el 75 % del armado del grafo.
- Todas las búsquedas recorren esas aristas y las descartan una por una.
- Hay recorridos que **no** las descartan, porque no tienen la puerta del
  sector (ver la incoherencia A).

**Propuesta.** El grafo arma primero los pasos de caminar, trepar y nadar, y
calcula los sectores. Después busca los saltos mirando antes el sector del
destino: solo prueba la regla si el destino está en otro sector, y solo
guarda esos.

**Medido en el experimento** (junto con la causa 2): todo el pulso pasa de
37,0 a 15,6 s; armar el grafo, de 23,2 a 5,8 s.

**Cambia un comportamiento.** Hoy, un salto dentro de un sector se usa si la
búsqueda empezó en *otro* sector: un atajo dentro del sector de destino. Con
la propuesta, ese salto no existe. ~~El control «no volver al sector de
origen» sigue en cada búsqueda y es barato.~~ Si ese control sigue en cada
búsqueda o no, lo dice la decisión 7. Ver la pregunta 1.

**Las pruebas no lo notan.** Con los experimentos de las causas 1, 2, 4 y 5,
las suites del núcleo y de la app dan las mismas fallas de base (núcleo 3 y
app 1), incluidas las pruebas de Tres travesías. La suite del núcleo, además,
tarda 27 segundos en vez de 43.

**Toca el contrato 16 §4.2.** Que un salto exista o no pasaría a depender de
los sectores, que solo conoce el grafo, así que el grafo tendría una regla
propia. La regla iría escrita en el contrato 17 §6.5.4, y el grafo solo la
aplicaría.

### 2. El mapa de peligro busca dos veces lo mismo

**Qué pasa.** Cada inundación del mapa de peligro, la primera vez que
encuentra un salto entre sectores, recorre todo lo que se alcanza sin saltar
desde su origen y lo guarda en un `BTreeSet`. Pero antes ya comparó los
sectores, y si son distintos el destino nunca está en ese conjunto. La
búsqueda no cambia nada. `recorrer_fisicas` hace bien lo mismo: solo busca
si no hay sectores (sin grafo).

**Cuánto pesa.** El 72 % del mapa de peligro en «blanco al agua» (1.491 de
2.077 ms). Corre una vez por inundación.

**Propuesta.** Hacerlo como `recorrer_fisicas`: la búsqueda solo como
respaldo, sin grafo. No cambia ningún resultado. Con la decisión 7, el
respaldo también sale: siempre hay grafo.

### 3. Armar el grafo repite las mismas preguntas al terreno

**Qué es el grafo.** Es la lista, armada de antemano, de los pasos que se
pueden dar desde cada casilla: a qué casillas se llega caminando, trepando,
saltando o nadando. Todas las búsquedas de la IA (rutas, peligro, salida) la
leen en vez de mirar el mapa cada vez. Se arma al empezar y de nuevo cada vez
que el grupo descubre algo.

**Qué pasa al armarlo.**
- Para saber si desde una casilla se puede trepar, el programa prueba las 18
  casillas a las que podría llegar (9 arriba y 9 abajo). Para nadar, prueba
  24. Cada una de esas pruebas vuelve a preguntar lo mismo de la casilla de
  partida: si hay suelo, pared o agua; si hay lugar para el cuerpo; si hay
  una puerta cerrada. Las respuestas son siempre las mismas, pero se
  preguntan 18 y 24 veces.
- Cada una de esas preguntas pasa por lo que el grupo recuerda del mapa, que
  es más lento que mirar el terreno: primero se fija si esa parte la vio.
- Antes de las acrobacias, por cada casilla se preguntaba poco (si hay suelo
  y cuáles son las 8 vecinas). Ahora, además, se pregunta en cada casilla de
  aire del mapa si está pegada a una pared.

Es como pedirle a un bibliotecario el mismo dato veinte veces seguidas, en vez
de anotarlo la primera vez.

**Cuánto pesa** (experimento, con la causa 1 resuelta, «blanco al agua»):
armar el grafo cuesta unos 17 ms por vez, contra 1,6 ms antes. Trepar se
lleva unos 6, nadar 5, caminar 2 y decidir si cada casilla es apoyada 2.

**Propuesta, en dos partes:**

- **3a. La tabla.** Antes de armar, se copia en una tabla simple lo que el
  grupo sabe de cada casilla (qué hay, si hay un obstáculo, si hay una puerta
  cerrada), una sola vez. Las pruebas de trepar, nadar y saltar preguntan a
  esa tabla, que contesta enseguida. Las reglas no cambian.
  - **Medido en el experimento:** armar el grafo baja de unos 17 a unos 7 ms
    por vez, la media por pulso baja entre un 15 y un 40 %, y los picos (los
    pulsos en que se rearma el grafo) bajan de unos 75 a unos 30 ms.
- **3b. Las marcas por casilla** (propuesta mía, no medida). En la misma
  pasada se anotan también las respuestas que se arman con esas preguntas: si
  la casilla está apoyada (suelo, pared o superficie del agua), si es
  superficie, si tiene lugar para el cuerpo. Las pruebas de trepar y nadar
  leen la marca en vez de volver a calcularla por cada vecina.
  - Calculo que el armado bajaría de unos 7 a unos 3 o 4 ms, cerca de lo que
    costaba antes con el doble de casillas. No lo medí.
  - Las reglas tienen que poder leer esas marcas: es el cambio más grande de
    esta parte, porque toca cómo están escritas las funciones de trepar y
    nadar, aunque no lo que deciden. Cómo hacerlo sin escribir dos veces las
    reglas está en el contrato 19, paso 3.

### 4. El mapa de peligro cubre mucho más mapa, y cada paso cuesta más

**Qué pasa.**
- **Más casillas.** La inundación del peligro ahora sube por las paredes
  (trepar cuesta un pulso) y llega a los techos. Cada inundación recorre
  entre 4 y 6 veces más casillas que antes, y entre 4 y 9 veces más aristas.
  Es correcto según las reglas: trepar tiene dificultad 3 (90 % de acierto),
  así que un rival de verdad puede llegar por arriba.
- **Más caro cada paso.** Por cada arista hacia una pared o el agua, la
  inundación le pregunta al terreno si la casilla está apoyada y transitable
  (entre 345 y 780 mil veces por escenario). Pero esas aristas solo existen si
  eso es cierto: la pregunta siempre da sí.

| | Casillas por inundación | Aristas | Tiempo |
|---|---|---|---|
| Blanco al agua, antes | 362 | 1.626 | 0,13 ms |
| Blanco al agua, experimento | 2.037 | 14.500 | 2,8 ms |
| Fuerte, antes | 359 | 2.082 | 0,15 ms |
| Fuerte, experimento | 1.340 | 9.118 | 1,95 ms |

**Propuesta.**
- Sacar la pregunta repetida. No cambia ningún resultado.
- Que el peligro siga subiendo por las paredes (pregunta 4). Medí sin
  trepadas en el peligro: ahorra entre un 2 y un 13 % del pulso, no más.

### 5. Cada consulta de pasos copia 512 bytes

**Qué pasa.** `Perspectiva::pasos` devuelve una copia de los pasos de la
casilla en un arreglo fijo. Antes de las acrobacias tenía 16 lugares (128
bytes); ahora tiene 64 (512 bytes), para que entren los saltos. Se llama
entre 100 mil y 1,4 millones de veces por escenario: en cada casilla de cada
búsqueda.

**Propuesta.** Que devuelva los pasos prestados del grafo, sin copiar. El
arreglo de 64 queda solo para una casilla que no está en el grafo; en las
mediciones, eso no pasó nunca.

**Medido en el experimento** (junto con la causa 4): el mapa de peligro baja
de 3,2 a 2,2 s y las rutas físicas de 1,4 a 1,0 s, en el total de los 33
escenarios.

### 6. Menores

- **`agotado_desde`** en la postura: hace dos búsquedas lineales por arista
  antes de mirar la clase. Se llama hasta 3,8 millones de veces en el Fuerte,
  pero medido aparte queda dentro del ruido (1 a 3 %). Desaparece con el
  código muerto (incoherencia D).
- **El golpe que mira 27 casillas** en el peligro (`ataque`): 6 ms en todo el
  Fuerte. Queda.

### 7. Cada rearmado arma el grafo entero

**Qué pasa.** Cada vez que el grupo descubre algo, o que una puerta se abre o
se cierra, el grafo se arma entero de nuevo, aunque haya cambiado una parte
chica del mapa. Son los picos del pulso. Una puerta rearma los dos grafos:
el del grupo y el real.

**Cuánto cambia en cada rearmado** (33 escenarios, comparando una foto del
mapa en cada armado con la del anterior):
- **Del grupo, 270 rearmados:** en 13 no cambia nada (y el grafo sale
  idéntico); en 69 cambian de 1 a 5 casillas; en 61, de 6 a 20; en 75, de 21
  a 100; en 52, más de 100.
- **Del real, 47 rearmados** (puertas): cambian de 1 a 5 casillas, unas 2
  en promedio.
- **Lo que habría que recalcular**, contando lo que alcanza un salto desde
  cada cambio: el 17 % del grafo del grupo y el 6 % del real. En 209 de los
  257 rearmados del grupo con cambios, menos de un cuarto. Solo en 21, la
  mitad o más.

**Propuesta.** Guardar la foto con cada grafo y, al rearmar, recalcular solo
la zona de los cambios. Los sectores se recalculan enteros, porque un cambio
chico puede unir dos sectores lejanos; es rápido. Si no cambió nada, se usa
el mismo grafo, y lo que se guardó con él (rutas, campos de salida) sigue
valiendo. Si cambió mucho, o si un sector se partió, se arma entero como hoy.
El detalle está en el contrato 19, paso 7.

**Cuánto baja.** No lo calculé: se mide al hacerlo. Lo que sí se sabe es que
los rearmados chicos, que son la mayoría, recalculan una fracción del mapa.

## Incoherencias con el resto del combate

### A. Cuatro criterios para las mismas aristas

| Quién recorre | Qué aristas usa |
|---|---|
| Postura, choque, simulación, sigilo | Solo caminar: saca trepar, saltar y nadar |
| Mapa de peligro y rutas físicas | Todas, con la puerta del sector para los saltos |
| Campo de salida (`amenaza.rs`) | Todas, **sin** la puerta del sector, y el salto cuesta un pulso |
| Distancias de la lectura (`lectura.rs`) | Todas, sin la puerta del sector, con el costo de ruta |
| Análisis del escenario | Todas, como respaldo |

- La primera fila es una decisión por etapas (contrato 17 §6.3) y está
  escrita.
- Las filas tercera y cuarta no: el contrato 17 §6.5.8 dice que «peligro,
  amenaza y lectura sí cuentan los saltos», pero solo el peligro tiene la
  puerta del sector.
- En el campo de salida, un salto de 5 casillas cuesta 1 pulso dentro de un
  mismo sector. Las distancias a la salida quedan mucho más cortas cerca de
  cualquier desnivel. Eso afecta las retiradas.
- **Con la causa 1 resuelta, esto se arregla solo:** el salto dentro de un
  sector deja de existir, y todos los recorridos ven el mismo conjunto.
  **Casi:** las rutas y el peligro siguen con su control por búsqueda (ver H
  y la decisión 7).

### B. El tipo del primer paso se decide dos veces

**Qué pasa.**
- Cuando la IA decide adónde ir, busca el camino en el grafo. El grafo ya
  sabe de qué tipo es cada paso: «de acá a la casilla de arriba es trepar».
- Pero la búsqueda solo entrega a qué casilla ir primero, no cómo se llega.
- Después, otra parte del programa (`intento_hacia`) toma esa casilla y vuelve
  a averiguar si para llegar hay que caminar, trepar, saltar o nadar. Para
  eso aplica de nuevo las reglas, y esta vez mirando el mapa real, no lo que
  recuerda el grupo.

**Por qué importa.** Es la misma decisión tomada dos veces, en dos lugares y
con dos fuentes. Hoy las dos coinciden, pero por casualidad del orden, no
porque sea la misma decisión. Un ejemplo de la revisión (punto 8): el paso de
la superficie del foso a la pared que sube del agua cumple a la vez la regla
de nadar y la de trepar. Las dos partes preguntan primero por trepar, así que
las dos dicen «trepar». Si un día se cambia el orden en una sola de ellas, la
ficha planearía trepar (con tirada) y terminaría nadando (sin tirada), o al
revés.

**Propuesta.** ~~Que la búsqueda entregue la casilla y el tipo de paso juntos,
y la segunda parte use ese tipo tal cual.~~ Que la segunda parte le pregunte
el tipo al grafo con que buscó la ficha. Alcanza, porque el grafo guarda un
solo paso por par de casillas, y es el que usó la búsqueda; así las
búsquedas no cambian (contrato 19, paso 6). No cambia lo que hace el juego
hoy: solo deja una sola decisión. No es lentitud; es coherencia.

**Medido:** en los 33 escenarios, en los 12.863 pasos convertidos, el tipo
que guarda el grafo es el mismo que calcula hoy `intento_hacia`.

### C. «El botín no flota» en cuatro lugares

Ya está en la revisión (punto 2). Con la causa 1 no cambia. Lo nombro porque
es el mismo patrón: una regla de quién puede usar qué arista, repetida en
cada recorrido en vez de estar en un solo lugar.

### D. Código muerto

- **Postura:** tres filtros de trepar, saltar y nadar sobre aristas que el
  esqueleto ya sacó, `agotado_desde`, y los dos mapas de fallos que arma cada
  `Evaluador::nuevo`. Nunca descartan nada.
- **Sigilo** (`vigilancia.rs`): ramas para trepar, saltar y nadar después de
  un filtro que las saca.
- `Encuentro::apoyado` y `terreno::clase_entre`: los dos avisos.

### E. Saltar desde el agua y desde una pared

- El grafo tiene saltos desde la superficie del agua, hacia el agua y desde
  una pared. En «blanco al agua», el 44 % de los saltos sale del agua; en el
  Fuerte, el 88 % sale de una pared.
- El contrato 17 no decía si se puede saltar nadando, ni saltar desde una
  pared en la que uno está agarrado.
- **Decidido (2026-12-26):** «Se puede saltar hacia el agua, no desde el
  agua.» y «Sí se puede saltar desde una pared en la que uno está agarrado.»
  Cambia la regla del salto: el origen no puede ser la superficie del agua.

### F. Pasos de un solo sentido y los sectores (segunda revisión)

- **Para qué sirve un sector.** Para una sola cosa: decidir si un salto
  existe. Por la decisión 1, se salta solo adonde no se llega sin saltar. El
  sector junta las casillas que se tocan sin saltar. Hoy cuenta cualquier
  paso, aunque solo se pueda dar en un sentido.
- **Hay pasos así** (medido): el 2 % de los pasos sin salto, en los 33
  escenarios. Son de dos clases:
  - **102.526 salen de una casilla donde nadie se puede parar**, porque tiene
    un obstáculo (un barril, un mueble). El grafo igual les guarda pasos de
    salida. Nadie los usa, pero unen sectores.
  - **15.918 van de una pared a un suelo del mismo nivel.** Colgado de la
    pared, se pasa caminando a la cornisa de al lado; desde la cornisa no se
    vuelve caminando a colgarse ahí. Estos sí se usan: son parte de las
    reglas de trepar (contrato 17 §6.5.5: del agarre se sale «volver a suelo
    por un paso caminable si existe»).
- **El problema:** un paso de un solo sentido junta en un mismo sector sus
  dos lados. Entonces el salto de vuelta se descarta, «porque se llega sin
  saltar», aunque en esa dirección no se llega.
  - **Ejemplo:** colgada de la pared, la ficha pasa a la cornisa. Si para
    volver desde la cornisa la única forma es un salto, hoy ese salto no
    existe: la ficha se queda sin ese camino de vuelta.
- **Cuánto pasa:** 494 saltos de vuelta descartados, de 167 mil entre
  sectores (0,3 %), sumando todos los armados de los 33 escenarios. 474 son
  por los pasos de pared a cornisa y 20, por las casillas con obstáculo. Ya
  pasa hoy, con el control por búsqueda; con la causa 1 quedaría fijo en el
  grafo.
- **Fácil de ida, con tirada de vuelta.** Por lo que vi en las reglas, bajar
  trepando lleva la misma tirada que subir, y saltar hacia abajo la misma que
  hacia arriba (depende solo de la distancia). El único caso de «se va sin
  tirada y se vuelve con tirada» son estos pasos de pared a cornisa: volver es
  trepando o saltando.
- Ver la decisión 8.

### G. Las reglas no revisan el paso en el mapa real (segunda revisión)

- **Qué pasa.** Las reglas del pulso revisan que nadar se pueda (en el mapa
  real), pero no revisan caminar, trepar ni saltar: confían en lo que
  propone la IA. La única mirada al mapa real está en `intento_hacia`, y solo
  para elegir el tipo; si el mapa real no deja, termina en «caminar».
- **Hoy no pasa:** de 12.863 pasos propuestos en los 33 escenarios, los
  12.863 se podían dar en el mapa real.
- **Pero podría** si el grupo recuerda algo que cambió sin que lo viera. Por
  ejemplo (por lectura, no lo vi pasar): el grupo recuerda abierta una puerta
  que un guardia cerró, y planea un salto que pasa por ella. `intento_hacia`
  ve que con la puerta cerrada no es un salto y lo convierte en «caminar».
  Caminar no se revisa: la ficha aparece del otro lado de la puerta, hasta
  cinco casillas más allá.
- **Con la decisión 5 empeora:** el tipo sale del grafo, la ficha tira el
  salto y, como saltar tampoco se revisa, pasa la puerta cerrada.
- Ver la decisión 9.

### H. Las búsquedas todavía tienen criterios distintos (segunda revisión)

- **El control por búsqueda.** Con la causa 1, el grafo solo tiene saltos
  entre sectores. Pero las rutas y el peligro agregan un control más: no
  saltar de vuelta al sector donde empezó la búsqueda. La salida y la
  lectura no lo tienen.
- **«Golpea pronto».** El mapa de peligro cuenta que un rival llega trepando
  o nadando. Pero la parte que calcula quién puede golpear cada casilla el
  próximo pulso (`alcanzan_pronto`) solo lo deja pararse en suelo, aunque
  su comentario dice que usa las mismas reglas de paso que el mapa.
- Ver la decisión 7.

## Inventario

| Pieza | Queda, cambia o desaparece |
|---|---|
| `GrafoPasos::construir` | **Cambia**: tabla del terreno; primero caminar, trepar y nadar; sectores; después los saltos entre sectores |
| `terreno::transicion_salto`, `saltos` | **Cambia** la regla: no se salta desde la superficie del agua. El grafo ya no llama a `saltos`: prueba solo los destinos de otro sector |
| Las marcas por casilla (causa 3b) | **Nuevas**; las reglas de trepar y nadar las leen |
| `Terreno` (el trait) | **Cambia**: una pregunta por cada marca, con la regla de hoy como respuesta por defecto |
| `terreno::trepadas`, `nadadas` y sus transiciones | **Quedan** |
| La tabla del terreno para armar | **Nueva**; con el rearmado parcial, se guarda con cada grafo |
| `GrafoPasos::pasos`, `Perspectiva::pasos` | **Cambian**: prestan los pasos sin copiar |
| `GrafoPasos`: la clase de un paso | **Nueva** (decisión 5) |
| `terreno::Pasos` (64 lugares) | **Queda** solo para una casilla fuera del grafo |
| Peligro: `alcanzables_sin_salto` | ~~**Cambia**: solo sin grafo, como en `recorrer_fisicas`~~ **Desaparece**, con el control de sector (decisión 7) |
| Peligro: la pregunta de `apoyado_transitable` por arista | **Desaparece** |
| Peligro: `alcanzan_pronto` | **Cambia**: para donde para la inundación (decisión 7) |
| Peligro: el golpe de 27 casillas | **Queda** |
| `recorrer_fisicas` | ~~**Queda**~~ **Cambia**: sin el control de sector ni su búsqueda de respaldo (decisión 7) |
| Campo de salida, distancias de la lectura, análisis | **Quedan**; dejan de ver saltos dentro de un sector |
| `intento_hacia`, `intento_hacia_ficha` | **Cambian**: el tipo sale del grafo de la ficha (decisión 5) |
| El grafo de una ficha sin armar su perspectiva | **Nuevo**, para no copiar las fichas en cada conversión |
| `es_trepa`, `es_salto`, `es_nado` | **Quedan**, solo para las reglas |
| `validar_intentos` (fase 4 de las reglas) | **Cambia**: revisa el paso en el mapa real (decisión 9) |
| La revisión de nadar en `desplazarse.rs` | **Se muda** a la fase 4, con las otras tres |
| Postura: filtros acrobáticos, `agotado_desde`, mapas de fallos | **Desaparecen** |
| Sigilo: ramas acrobáticas | **Desaparecen** |
| `Encuentro::apoyado`, `terreno::clase_entre` | **Desaparecen** |
| Rearmar el grafo cuando el grupo descubre algo | ~~**Queda**: no cambió con las acrobacias~~ **Cambia**: rearma solo la zona de los cambios (causa 7) |

## Lo que se puede esperar

Media por pulso en milisegundos, sin etiquetas, cuatro escenarios, dos
vueltas alternadas:

| Escenario | Antes | Hoy | Causas 1, 2, 4 y 5 | Más sin trepar en el peligro |
|---|---|---|---|---|
| Blanco al agua | 2,2 | 38,5 | 7,5 | 6,9 |
| Calles ordenado, puerto | 4,6 | 34,8 | 13,2 | 13,0 |
| Fuerte en descampado | 9,0 | 35,6 | 18,6 | 16,2 |
| Palacio ordenado, puerto | 5,4 | 13,0 | 7,2 | 7,1 |

- La tabla del terreno (causa 3a) baja la media entre un 15 y un 40 % más.
  Lo medí con etiquetas puestas, así que el número exacto sin etiquetas
  todavía no lo tengo. Las marcas por casilla (3b) no las medí.
- El rearmado parcial (causa 7) baja sobre todo los picos. No lo medí.
- Con todo, calculo que el pulso quedaría entre 1,3 y 2,5 veces lo de antes.
  Lo que no se va es lo que las acrobacias agregan de verdad: entre un 45 y
  un 80 % más casillas en el grafo (paredes y agua), y un peligro que llega
  por arriba. Eso es lo que acota la sección siguiente.

## Después de este plan: acotar quién trepa y por dónde

**Mejora aparte; por ahora no se usa.** Del usuario (2026-12-26): «Mi idea ni
siquiera está completamente pensada, así que habría que ir armándola. En ese
caso me parece bien que la pongamos como una mejora aparte. Y por ahora no la
usemos.»

Idea del usuario (2026-12-26), tal cual: «actores que tengan equipamiento muy
pesado o que les ocupan las manos no puedan trepar. Y también vamos a hacer
que no toda superficie sea trepable. Al hacer eso, no vamos a tener que
esperar de todos los oponentes que lleguen trepando al ataque.» Y para el
código: «un flag interno […] para que podamos saltearnos calcular estas cosas
para esos personajes y solo tengamos que calcular las trepadas por ciertos
lugares que están flagueados».

**Mi opinión: es importante, y es la mejora más grande que queda.** Lo que
queda de lentitud después de este plan viene casi todo de las paredes: son
entre el 23 y el 31 % de las casillas del grafo, y por ellas el peligro sube a
los techos. Acotar las trepadas ataca eso de dos maneras:

- **Por dónde (la superficie).** Una pared que no se trepa no aporta casillas
  ni pasos al grafo: no hay que armarlas, ni recorrerlas en las búsquedas, ni
  inundarlas en el peligro. Sería una marca más por casilla (3b), del terreno,
  junto con el resto de la regla de trepar. En el extremo, sin ninguna pared
  trepable, el costo volvería casi a lo de antes de las acrobacias; cuánto se
  gana depende de cuántas paredes queden trepables.
- **Quién (el actor).** Para un rival que no puede trepar, el peligro y sus
  rutas saltean las trepadas. Esto ya existe a medias: quien falló cinco veces
  trepando ya no trepa en sus rutas. Pero el mapa de peligro hoy no lo mira:
  un rival que ya no puede trepar igual «llega trepando» en el peligro. Así
  que, además de ahorrar, corrige una incoherencia. Sin trepadas en el
  peligro medí entre un 2 y un 13 % del pulso; con las paredes acotadas,
  menos, porque quedan menos trepadas que saltear.

**Por qué va en un plan aparte.** Son reglas de juego nuevas: qué equipo
impide trepar y qué superficies se trepan. Se definen primero en el diseño,
probando, y después se implementan. ~~Este plan deja preparado el lugar: la
marca «trepable» entra con las otras marcas por casilla.~~ Este plan no
agrega nada para esto.

## Después de este plan: caminos de ida sin vuelta, como elección del jugador

Idea del usuario (2026-12-26), tal cual: «Yo personalmente lo que quisiera es
que esto se le presente al jugador como una elección, si quiere tomar ese
riesgo. Lo que sí podríamos hacer es separar esos casos, quizás hasta sin
calcularlos, y que queden como una opción. Más adelante podríamos agregar un
desarrollo donde esos caminos se le presentan al jugador. He estado pensando
que el jugador tiene muy poco input en los combates, y que quizás en un
futuro podamos agregar alguna forma de que puedan tener herramientas para
planificar las estrategias. Y quizás esos caminos que involucran sectores que
tienen ida pero no tienen vuelta podrían ser parte de eso.»

Va en un plan aparte, como la de acotar las trepadas: es diseño nuevo, que se
arma probando. Este plan no la implementa. Con la forma A de la decisión 8,
los caminos de ida sin vuelta quedan como hoy, y el grafo arma los sectores
sabiendo qué pasos no tienen vuelta: es la base para encontrarlos después.

## ~~Otra idea más grande, sin analizar~~

- ~~**Rearmar solo lo que cambió del grafo** (propuesta mía). Hoy, cada vez que
  el grupo descubre un espacio, el grafo se arma entero de nuevo: son los
  picos del pulso. Se podría rearmar solo la zona descubierta. No lo analicé:
  descubrir una zona puede unir dos sectores, y entonces cambian los saltos
  en todo el mapa. Lo anoto para después de medir este plan.~~
- Analizada y aprobada: es la causa 7 y el paso 7.

## Decisiones

Respuestas del usuario (2026-12-26):

1. **El salto solo existe entre sectores distintos:** «sí acepto tu
   propuesta». Se escribe en el contrato 17 §6.5.4, y el grafo la aplica
   (contrato 16 §4.2).
2. **Saltar y el agua:** «Se puede saltar hacia el agua, no desde el agua.»
3. **Saltar desde una pared:** «Sí se puede saltar desde una pared en la que
   uno está agarrado.»
4. **El peligro con trepadas:** «Sí va a seguir contando que un rival pueda
   llegar trepando», acotado después por quién trepa y por dónde (sección
   anterior), que es una mejora aparte y por ahora no se usa.
5. **El tipo del primer paso (B):** «estamos realizando en dos lugares
   distintos un cálculo igual o parecido. En ese caso sí nos convendría no
   hacer la misma cosa dos veces. Así que eso sí quiero que lo arreglemos.»
6. **Hasta dónde:** «Mi instinto es llegar hasta todo donde podamos». Entran
   las marcas por casilla (3b), que quedaba como opcional. Y sobre la causa
   3: «definitivamente quisiera que atendiéramos a eso y lo arreglásemos.»
   Sobre el rearmado parcial: «me gusta tu idea de rearmar solo parte del
   grafo cuando el grupo descubre algo. Si eso baja los picos, para mí es muy
   buena noticia.»

De la segunda revisión (propuestas mías):

7. **Un solo criterio para los saltos en todas las búsquedas** (H).
   **Decidido (2026-12-26):** «Estoy de acuerdo que tiene que haber un
   criterio igual para todos.»
   - **Propuesta:** sacar el control «no saltar de vuelta al sector de origen»
     de las rutas y del peligro, y que «golpea pronto» deje pararse donde lo
     deja el mapa de peligro: también en pared y en el agua.
   - **Ejemplo:** un ladrón en un techo puede saltar a una plataforma más
     baja y, desde ahí, saltar a otra parte del mismo techo, si así llega
     antes. Hoy, para sus rutas, ese segundo salto no existe; para calcular
     la salida, sí.
   - **Qué cambia en el juego:** ese caso, y que un guardia que puede subir
     por la pared hasta tu lado en un pulso cuente como amenaza inmediata
     (sale de la decisión 4).
   - **Recomiendo que sí:** es lo que pide el resultado buscado de este plan,
     y además ahorra.
8. **Sectores de ida y vuelta** (F). **Decidido (2026-12-26), la forma A:**
   «ahora entiendo mucho mejor. Y en cuanto a tu propuesta, prefiero la
   primera propuesta. Con categoría A.»
   - **Propuesta:** para armar los sectores, contar solo los pasos que tienen
     vuelta.
   - **No saca ningún paso ni ningún camino.** Los pasos de un solo sentido
     siguen en el grafo y se siguen usando. Cambia solo cómo se arman los
     sectores, que sirven únicamente para decidir si un salto existe.
   - **Qué cambia en el juego:** vuelven los saltos de vuelta que hoy se
     descartan (los 494 de F). Donde hoy no hay camino de vuelta, aparece
     uno: un salto, con su tirada.
   - **Lo que planteó el usuario**, tal cual: «van a haber situaciones en las
     cuales los actores descienden desde un lugar alto para adentrarse en un
     lugar, y es mucho más fácil descender que subir. Para subir hay que
     hacer chequeos. Puede que ellos después no logren volver tan
     fácilmente. Yo personalmente lo que quisiera es que esto se le presente
     al jugador como una elección, si quiere tomar ese riesgo.» Y: «podríamos
     quitar esas opciones ahora y agregarlas más tarde.» La elección del
     jugador va como mejora aparte (sección «Después de este plan»).
   - **Dos formas de seguir:**
     - **A.** La propuesta como está. Los caminos de ida sin vuelta quedan
       como hoy (la IA los puede tomar), y la elección del jugador se hace en
       la mejora aparte. Con los sectores de ida y vuelta, el grafo ya sabe
       qué pasos no tienen vuelta: es la base para encontrarlos después.
     - ~~**B.** Además, sacar ahora del grafo los 15.918 pasos de pared a
       cornisa, para que la IA no los tome hasta que exista la elección.
       Cambia una regla de trepar (contrato 17 §6.5.5): quien queda agarrado
       a una pared después de un salto fallido ya no puede pasar a la cornisa
       de al lado, y puede quedar trabado. Y no alcanza para los otros casos
       de ida sin vuelta que pueda haber, que se encuentran recién con la
       mejora aparte.~~ Descartada.
   - **Recomiendo A:** no cambia reglas de trepar ahora y deja la elección
     del jugador entera para cuando se diseñe.
9. **Las reglas revisan el paso en el mapa real** (G). **Decidido
   (2026-12-26):** «teniendo en cuenta lo que vos me explicás, entonces me
   parece bien.»
   - **Propuesta:** que las reglas del pulso, al empezar, revisen en el mapa
     real que el paso se pueda dar: caminar, trepar, saltar y nadar. Si no se
     puede, la ficha espera.
   - **No es hacer lo mismo dos veces:** la IA decide con lo que recuerda; las
     reglas juzgan con lo que hay. Son dos preguntas distintas: «¿qué quiero
     hacer?» y «¿se puede?». Hoy la segunda no la hace nadie para caminar,
     trepar ni saltar.
   - **Qué cambia en el juego:** hoy nada, porque no pasa en los 33
     escenarios. Es una red.
   - **La duda del usuario**, tal cual: «si lo que está haciendo la
     inteligencia artificial es analizar la información de los caminos que
     tiene, eso me parece bien. Es solo si tuviera que volverlos a calcular,
     en el caso que me molestaría.»
   - **No se recalcula ningún camino.** Las reglas miran solo el paso que
     cada ficha va a dar en ese pulso: dos casillas y una regla. Hoy
     `intento_hacia` ya hace hasta tres de esas preguntas por paso
     (¿trepar?, ¿saltar?, ¿nadar?) sobre el mapa real; con las decisiones 5
     y 9 queda una sola, la del tipo elegido. Es menos trabajo que hoy. En los
     33 escenarios son unos 12.900 pasos en total, contra millones de
     lecturas de pasos en las búsquedas.
   - **Recomiendo que sí:** con la decisión 5 hace falta, como se ve en G.

## Pasos

1. [x] **Puerta del salto en el contrato 17 §6.5.4 y §6.5.8**, según las
   decisiones 1 a 3, 7 y 8; nota en el contrato 16 §4.2.
2. [x] **Grafo:** tabla del terreno, pasos de caminar, trepar y nadar,
   sectores de ida y vuelta, y saltos solo entre sectores y nunca desde el
   agua. Medir.
3. [x] **Marcas por casilla** (causa 3b), y las reglas de trepar y nadar
   leyéndolas. Medir.
4. [x] **Pasos prestados** del grafo, sin copiar.
5. [x] **Un solo criterio** (decisión 7): sin el control de sector en las
   rutas y el peligro, sin la búsqueda repetida, sin la pregunta al terreno
   por arista, y «golpea pronto» como la inundación. Medir.
6. [x] **El primer paso con su tipo** (decisión 5), y las reglas que revisan
   el paso en el mapa real (decisión 9).
7. [x] **Rearmado parcial** (causa 7). Medir los picos.
8. [x] **Código muerto:** postura, sigilo, `apoyado`, `clase_entre` y las
   búsquedas de respaldo.
9. [x] **Pruebas:** las suites con las fallas de base; las de trepar, saltar
   y nadar en verde; las tres nuevas del contrato 19 §5.
10. [x] **Medición final:** `medicion_pulsos` en los 33 escenarios contra
    `7445a8d` y `a2518f9`, y el banco sin `GRABAR`. El banco tiene la
    referencia de antes de las acrobacias: si los desenlaces cambian, se
    habla antes de grabar una nueva.
11. [x] **Documentos:** contratos 16 §4.2, 17 §6.5 y 19, la revisión y este
    plan.

## Verificación

- [x] Compila sin avisos en `release` y en `debug`.
- [x] Núcleo 3, app 1 y terminal 39 fallas, las de base.
- [x] Las rutas de Tres travesías siguen nadando, trepando y saltando, en ese
      orden (prueba del plan 099).
- [x] El rearmado parcial da el mismo grafo que el armado entero (prueba y
      `verificar_pizarra`).
- [x] La media por pulso y los picos quedan anotados contra `7445a8d` y
      contra `a2518f9`.
- [x] Se cumplieron los controles y la definición de terminado de
      `docs/metodologia-desarrollo.md`.

## Riesgos y decisiones operativas

- **La medición tiene ruido** si la máquina está cargada: los tiempos se
  comparan alternando versiones, y se cuentan casillas y aristas.
- **Los arreglos de la revisión** (caer al agua, el botín desde el agua, el
  incapacitado que no se ve) tocan otras partes. Conviene hacerlos después de
  este plan, que cambia el grafo y las búsquedas, para no rehacerlos.
- **El rearmado parcial es lo más delicado** del plan: el contrato 19 §6
  dice cómo se controla.
- **`rustfmt`** archivo por archivo.

Esta sección no puede crear reglas de juego ni decisiones técnicas. Si durante
la ejecución aparece una, se actualiza y aprueba primero su documento canónico;
el plan solo registra el enlace y el efecto sobre el trabajo.

## Resultado de la implementación

> Completar antes de mover a `completados/`.

- Fecha de finalización: 2026-12-26.
- Resultado: en los 33 escenarios de `medicion_pulsos`, la suma de las medias
  por pulso bajó de 927 ms a 220 ms, la de los picos de unos 930 ms a 660 ms, y
  la generación de 4,8 s a 2,0 s. La referencia de antes de las acrobacias
  (`7445a8d`) suma 144 ms. Por paso: grafo con sectores 325, marcas 321,
  pasos prestados 283, un solo criterio 258, primer paso del grafo 240,
  rearmado parcial 225, código muerto 220.
- Verificaciones ejecutadas: `cargo build --release` y `cargo build` sin
  avisos propios (queda uno viejo en `tools/`); suites en `--release` con las
  fallas de base (núcleo 3, app 1, terminal 39); las tres pruebas nuevas
  (`se_salta_hacia_el_agua_y_no_desde_el_agua`,
  `un_paso_imposible_en_el_mapa_real_se_espera`,
  `el_rearmado_parcial_da_el_armado_entero`) y las de Tres travesías en verde;
  todas las suites y `medicion_pulsos` con `verificar_pizarra`. El banco
  `capacidad_combate` sin `GRABAR` queda fuera de tolerancia en seis
  escenarios (pulsos sin progreso, y a la vista en el Gran puerto), pero el
  código de antes del plan (`b68fc7d`) ya fallaba en los mismos con números
  parecidos: viene de las acrobacias contra una referencia anterior a ellas.
  No se grabó una referencia nueva.
- Desviaciones respecto del plan:
  - La prueba del rearmado parcial cambia una pared, no una puerta.
  - El rearmado vuelve al armado entero si cambia más de un octavo de las
    casillas o si la zona pasa de la mitad del mapa (el contrato decía un
    cuarto); la zona se agranda 6 casillas a los lados y 3 hacia arriba y
    abajo (el contrato decía 2).
  - La igualdad del grafo no compara la foto del terreno: un elemento puede
    cambiar sin cambiar los pasos, y `verificar_pizarra` daba falsos avisos.
  - Se quitaron `terreno::es_salto` y `Encuentro::es_trepa`, que quedaron sin
    uso al tomar el tipo del grafo.
  - Arreglo no previsto: la carrera terminaba con un paso de dos casillas que
    antes pasaba y ahora las reglas rechazan; la simulación de la postura
    inserta la casilla del medio.
- Trabajo posterior: decidir con el usuario si se graba una referencia nueva
  del banco con las acrobacias; los arreglos de la revisión (caer al agua, el
  botín desde el agua, el incapacitado que no se ve); acotar quién trepa y
  por dónde; los caminos de ida sin vuelta como elección del jugador.
