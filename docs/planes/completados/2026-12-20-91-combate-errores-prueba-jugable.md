# Plan: combate, errores de la prueba jugable de la etapa 6

| Campo | Valor |
|---|---|
| ID | PLAN-2026-091 |
| Estado | Completado (2026-12-20) |
| Creado | 2026-12-20 |
| Actualizado | 2026-12-20 |

## Resultado buscado

Los siete errores tácticos que mostró la prueba jugable del 2026-12-19 dejan
de pasar, sin volver atrás en rendimiento ni en trabas. Es una etapa corta y
acotada: no se busca «mejorar la IA en general», solo estos casos.

## Referencias

- Plan anterior: [PLAN-2026-090](../completados/2026-12-17-90-combate-en-capas-etapa-6.md),
  sección «Errores de la prueba jugable» (el diagnóstico de cada error) y
  6.6 (el lugar como fortaleza).
- Diseño: [combate en capas](../../diseno/combate-refactor-en-capas.md),
  sección 17 (la dirección).
- Contrato: [16](../../tecnica/acciones/16-combate-refactor-en-capas.md),
  sección 4.9 (la capa de dirección).
- Registros de la prueba: `target/registros-combate`, encuentros del
  2026-12-19 (campamento: `1797732710-7`, `1797732993-10`; palacio:
  `1797734633-5`, `1797734691-9`).

## Criterio

- Una idea en común para varios errores antes que un arreglo por error
  (correcciones sin parches).
- Cada error se reproduce primero con una semilla de prueba (en el banco de
  capacidad o en una prueba chica) y se arregla después.
- Se juzgan las decisiones de la IA, con bandos iguales, no el balance.
- Rendimiento: la media por pulso no puede subir fuera del ruido.

## Los errores, agrupados por causa

### A. No miden cuántos rivales los alcanzan donde se paran (errores 1, 2 y 3)

Hoy el reparto elige casillas sin mirar la exposición: C se adelanta solo
contra tres, la escolta se para a una casilla de tres y el lugar para
resistir se elige sin mirar el camino.

**Propuesta: la exposición como dato del contexto.** Por casilla, cuántos
rivales la alcanzan en el próximo pulso (atacar o moverse y atacar). Sale
de la amenaza que cada grupo ya proyecta sobre el otro (etapa 5), así que no
hace falta recorrer el tablero de nuevo. Se usa en tres lugares:

1. **El reparto** penaliza las metas y los pasos donde lo alcanzan más
   rivales que compañeros tiene al lado. Aplica a todos los encargos salvo
   los de acometer (la carga acepta exponerse: para eso se forma antes).
2. **«Esperar» sostiene la línea.** Cuando «Juntos» termina con
   `LineaAguanta`, el grupo no queda en `Combatir` suelto: si el jugador
   elige esperar, la maniobra `Juntos` sigue con la misma línea y sin
   combustible que se acabe. `Combatiente` suelto queda solo para quien no
   tiene línea.
3. **La 6.6, el lugar para resistir:** la maniobra que forma elige el lugar
   entre los pasos angostos y las puntas de la amenaza, y descarta los
   lugares cuyo camino pasa por casillas expuestas.

La huida (error 3) no cambia de destino, porque la salida está donde está.
Cambia el camino: la escolta usa la penalización del punto 1 y rodea por el
lado más lejano.

### B. La carga no se forma antes de salir (errores 4 y 5)

**Propuesta: «Cargar» desde el acecho es formar y después acometer.** Hoy la
orden de cargar agrega la consigna `Arrimarse` y el grupo se acerca en fila.
Pasa a tener dos tiempos:

1. **Formar:** la maniobra `Cargar` en su etapa de reunión, a la distancia
   más corta posible fuera de la vista del rival, con el frente hacia él.
2. **Acometer:** cuando están todos en línea, o cuando los descubren (lo que
   pase primero), salen juntos. El acompasado de la 6.4 ya evita que uno
   llegue antes.

**El puesto de acecho no persigue al guardia de ronda.** Contra un blanco
que hace ronda, el puesto se elige sobre su recorrido conocido (lo que el
grupo anotó de sus pasadas, etapa 5) y se conserva mientras siga a salvo. Ya
no se recalcula contra la posición del momento.

### C. Buscar al objetivo cuando no se lo ve (errores 6 y 7)

1. **Puertas en la infiltración (error 6).** El explorador que tiene una
   puerta cerrada en su camino la abre si nadie la ve abrirse, en vez de
   esperar. Hay que confirmar con la semilla por qué esperaba: si la puerta
   se descartaba por ruido o por la vista de un guardia, se corrige el
   motivo. Los que se intercambian sin fin detrás se resuelven solos al
   abrirse el paso. Además, se agrega un detector: una pareja que se
   intercambia más de 4 pulsos seguidos cuenta como «idas y vueltas» en el
   banco.
2. **«Por el objetivo» sin ubicarlo (error 7).** Hoy quien no conoce al
   objetivo queda como `Explorador`, cada uno por su lado. La propuesta: la
   búsqueda la reparte el plan. Exploran juntos (el grupo no se separa más
   de unas casillas), en el orden de los lugares sin ver, y los pisos sin
   ver (el sótano) cuentan como lugares. Quien ve a un guardia no se queda
   mirándolo: lo anota y sigue con el grupo.

   Esto toca lo anotado en «Huidas y pistas del objetivo»: las pistas
   vendrán después. Por ahora solo se busca que no se separen y que no se
   olviden de los pisos.

## Reproducción (paso 1, 2026-12-20)

`SEMILLAS=20 cargo test --release -p desert-tiger-app errores_prueba_jugable
-- --ignored --nocapture`. Juega siete casos respondiendo las decisiones como
el usuario (defenderse y esperar; liberado, resistir y retirarse; por el
objetivo; emboscar y cargar contra un guardia o contra Kazir, que hace ronda).
Bandos iguales, 300 pulsos.

| Detector | Qué cuenta | Dónde aparece (20 semillas) |
|---|---|---|
| 1-3 expuesto solo | un miembro del grupo, fuera de una carga, se mueve a donde lo alcanzan al menos dos rivales y más que compañeros tiene al lado | todos los casos; 9 semillas en el campamento con «esperar» |
| 4 carga que queda sola | la carga del grupo termina en `QuedaSolo` | calles contra Kazir (3 semillas), palacio contra el guardia (1) |
| 5 puesto que cambia | el puesto de acecho de alguien cambia 5 pulsos seguidos | palacio contra Kazir (5 semillas) |
| 6 intercambios | dos compañeros se cambian de lugar 4 pulsos seguidos | campamento semilla 10, palacio contra Kazir semilla 7 |
| 7 grupo partido | exploradores a más de 8 casillas (u otro piso) durante 10 pulsos | rescate en el palacio (13 semillas), emboscadas (8 a 17) |

Por los registros, el error 3 (huida) es un caso del detector 1-3, y el 1
(el lugar para resistir) también, por el camino. El detector 7 todavía no
distingue explorar repartidos a propósito de separarse; se revisa con las
semillas en el paso 6. Repetir una partida jugada no se puede con solo la
semilla del encuentro (depende del mundo y del azar de la partida), así que la
reproducción usa estos casos.

## Paso 2: la exposición en el reparto (2026-12-20)

**Lo hecho.** La exposición no se precalcula: el reparto la mide en el momento
(`reparto.rs`, `exposicion`), con los rivales que pelean a 2 casillas o menos
(dan un paso y golpean) y los compañeros pegados. Una casilla está expuesta si
la alcanzan al menos dos rivales y más que compañeros tiene al lado más uno.
Quien no acepta exponerse:

- no elige como lugar final una casilla expuesta (`ir`);
- no da un primer paso expuesto: estando expuesto, solo pasa a una casilla
  que alcancen menos rivales, o los mismos pero más lejos del más cercano;
  la ruta táctica busca un desvío y, si no hay, espera;
- al evacuar, no va por un caído al que no se llega sin exponerse: sale.

Aceptan exponerse: las maniobras que van a buscar el combate (cargar,
perseguir, por el jefe) en todas sus etapas, pelear y al caído, quien acomete
solo (asalto, acecho), la orden de cargar del jugador (aunque no se pueda
formar) y quien no pelea. Del lado de la defensa solo cuentan los rivales
enterados: un guardia que no sabe del grupo no golpea.

«Esperar» y la escolta no necesitaron nada propio: el combatiente suelto ya
no avanza solo contra la línea, y la escolta no se para donde la alcanzan
varios.

**Desviaciones.** No es un dato del contexto: medirla en el momento es barato
(pocas fichas) y no hizo falta.

**Resultados.**

- Reproducción: el error 1-3 baja de 9 semillas a 3 en el campamento con
  «esperar», y de 6 a 1 en el de resistir y retirarse. Lo que queda en las
  emboscadas coincide con la carga que queda sola (error 4, paso 4).
- Banco: las peores trabas son las mismas de antes (35, 43, 37). Fuera de
  tolerancia, el costo de la prudencia: más pulsos sin progreso (cortos) y a
  la vista, y algo más lento al objetivo (campamento 59 → 68, descampado
  40 → 46). En el camino aparecieron y se corrigieron: los civiles frenados
  por la regla, tapando a la carga (102 pulsos); los guardias sin enterarse
  contados como amenaza (bloqueos en el fuerte); la reunión de la carga
  frenada; la orden de cargar sin lugar para formar (81 pulsos).
- Rendimiento: igual (medias de 10 ms o menos; el fuerte, 8,8 ms).
- Pruebas: core con 4 fallas, todas de antes (también
  `diagonales_sin_cortar_esquinas_y_movimiento_de_ambos_bandos`, que ya
  fallaba en `c464a28` y no es de la IA); app con la 1 de antes.

La prueba de reproducción suma `BANCO=escenario;misión;lugar`,
`REGISTRAR=semilla` y `CASO=...` para escribir registros, y el detector «sin
progreso 30 pulsos».

## Paso 3: el lugar para resistir (2026-12-20)

La formación ya elegía entre formar en el lugar y formar contra un paso
angosto al que se llega antes que el rival (`postura/formacion.rs`). Faltaban
dos cosas:

- **El camino.** Las llegadas de cada uno a su casilla solo evitaban pasar
  por encima de un rival. Ahora las casillas pegadas a un rival frenan: se
  puede llegar a ellas pero no seguir de largo (la de partida no frena). Una
  formación a la que solo se llega pasando al lado del enemigo queda sin
  llegada y no se elige.
- **Que no los rodeen.** En una puerta pelean uno contra uno y en campo
  abierto tres contra tres: la proporción empataba y ganaba la que se forma
  antes, casi siempre en el lugar. Se suma `flanco`, los lugares de ataque
  del más expuesto de la línea; a igual proporción gana la que menos se deja
  rodear.

No hizo falta usar las puntas de la amenaza: los pasos angostos y el flanco
alcanzaron.

**Resultados.** En el banco, las formaciones contra un paso pasan de 27 a 36
(entre los dos bandos); en la reproducción del campamento, las del grupo, de
2 a 4. Las líneas que aguantan, se rompen o quedan rodeadas quedan parejas
(185/52/2 contra 183/54/2). Sin trabas nuevas; lo fuera de tolerancia es lo
del paso 2. Rendimiento igual dentro del ruido (alternando con el commit
anterior, el fuerte en descampado da 9,0 a 9,6 ms antes y 9,3 a 10,6 ahora,
con la generación, que no se tocó, igual de corrida). Pruebas: las fallas de
antes.

La reproducción suma cuántas veces el grupo se cierra contra un paso y en el
lugar. El detector 1-3 también cuenta a quien queda expuesto por ceder ante
un golpe, no por decisión: se tiene en cuenta al leerlo.

## Paso 4: la carga formada y el lugar que se sostiene (2026-12-20)

Los registros mostraron que la carga en dos tiempos ya existía (el grupo se
arrima y la maniobra `Cargar` se reúne en línea antes de acometer), pero se
rompía en dos lugares, y que el puesto que cambia no era el mirador:

- **La línea acomete formada** (`maniobras/cargar.rs`). Bastaba con que
  *uno* llegara al contacto en dos pulsos para que todos acometieran, aunque
  otro viniera de lejos: ese salía solo contra varios. Ahora acometen cuando
  cada uno está a dos pasos o menos de su lugar en la línea; con el rival ya
  en contacto, igual.
- **El lugar para arrimarse se conserva** (`planes/sigilo.rs`). Tras elegir
  «cargar», el lugar se recalculaba en cada pulso contra el enemigo más
  cercano del momento: si ese guardia caminaba (en el caso de Kazir, Nazur
  apartándose de su puesto), el grupo iba y venía detrás de él. Ahora el
  lugar elegido queda en `PlanLocal::puesto` y se conserva mientras quede un
  enemigo a un salto de la línea, también cuando no había lugar a salvo y se
  usó el último recurso.
- **Cada uno conserva su casilla** (`lugares_alrededor`, para el mirador,
  el arrimarse y el acecho). Con las mismas casillas, el reparto por cercanía
  las cambiaba entre compañeros a medida que se movían: dos se pasaban la
  casilla de un lado al otro sin llegar nunca.

La propuesta de medir el mirador contra la ronda conocida se probó y se
descartó: en el caso reproducido Kazir es un guardia fijo y el mirador no era
lo que cambiaba.

**Resultados.** En la reproducción, el puesto que cambia (error 5) pasa de
27 veces en 5 semillas a 0; las cargas que quedan solas en las emboscadas,
de 9 a 6. Las que quedan son de un grupo que ya venía partido antes de la
carga (uno del otro lado de una pared, o trabado en una puerta detrás de
dos sirvientes): es el error 7, del paso 6. En el banco, las cargas que
terminan en `QuedaSolo` pasan de 26 a 18 y las que rompen al rival, de 35 a
44; las idas y vueltas del campamento bajan (peor racha de 9 a 3). Sin trabas
nuevas; lo fuera de tolerancia es lo de los pasos 2 y 3, más pulsos a la
vista en las calles ordenadas y la mediana hasta el objetivo del Gran puerto
(143 a 176, sobre dos o tres partidas que llegan). Rendimiento: medias de 10
ms o menos (el fuerte, 9,7). Pruebas: las fallas de antes. Dos pruebas de la
sesión cambiaron de desenlace (ahora el grupo termina capturado) y su ayuda
`cierre` no sabía cerrar un encuentro que todavía tenía algo por publicar:
se adaptó.

## Paso 5: los que se intercambian (2026-12-20)

En la semilla 10 del campamento, tres recuperadores esperan en fila: A, al
frente, aguarda un hueco en la vigilancia y B y C se cambian de casilla en
cada pulso. Ninguna ruta queda oculta y, por los tiempos de los guardias, ir
y volver entre las dos casillas le sale a cada uno lo mismo que esperar: el
que decide primero toma la del otro y el otro, la suya. El reparto ya
prohibía cruzarse con uno de la misma clase, pero solo para quedarse en su
lugar; ahora lo prohíbe siempre (`Reservas::tapa`): entre los de una misma
clase cambiarse de lugar no adelanta al grupo (quedan las mismas casillas
ocupadas). Cruzarse con uno de otra clase, para pasar, sigue permitido.

Se probó antes preferir esperar en el lugar a igual costo en las rutas
sigilosas: no lo resolvía (no era un empate) y se descartó.

**Puertas.** En las cinco primeras semillas del rescate en el palacio los
exploradores abren puertas durante la infiltración; la espera de A frente a
la puerta de la prueba jugable no se reproduce. En aquel registro venía con
B y C intercambiándose detrás, que es lo que se corrigió.

**Detector.** El banco ya cuenta los intercambios: «idas y vueltas» anota a
quien vuelve a la casilla de dos pulsos antes, y cada uno de la pareja lo
hace. La peor racha del campamento del paso 3 (9) era esto. No hizo falta
otro detector.

**Resultados.** En la reproducción los intercambios pasan de 3 a 0. En el
banco, sin trabas nuevas y lo fuera de tolerancia igual que en el paso 4.
Las rachas largas de idas y vueltas que quedan (35 en el robo del palacio,
semilla 6; 37 en el Gran puerto) son de un explorador solo cuyo destino
cambia entre dos casillas mientras los otros andan lejos: es el error 7,
del paso 6 (la reproducción acepta ahora la misión de robar, para verlo).
Rendimiento: medias de 9 ms o menos. Pruebas: las fallas de antes.

## Paso 6: la búsqueda sin partirse (2026-12-20)

Cada explorador elegía la frontera más cercana a él y, si estaba tomada,
otra: el grupo se repartía. Los pisos sin ver ya cuentan (una escalera es una
conexión más de la frontera), así que lo que faltaba era no separarse.

**Lo que se probó y se descartó.** Explorar detrás de un guía (una sola
frontera para todos, los demás a su alrededor) partía menos al grupo, pero:
trababa (en una fila el que esperaba tapaba al guía; al subir una escalera
los de abajo quedaban sin casilla) y, en silencio, buscar de a una frontera
tardaba tanto que los descubrían: en el banco, el rescate del palacio bajaba
de 13 éxitos a 4. Limitar a todos a 8 casillas del líder seguía bajándolo a 7.

**Lo que quedó** (`encargo_explorar`). En silencio (infiltrarse, emboscar)
repartirse cubre más terreno antes de que los vean, y se deja como estaba.
Yendo abiertamente (asaltar, que es donde cae «por el objetivo» aunque nadie
los haya visto), los demás solo eligen fronteras a menos de 8 casillas del
líder (el primero que explora); si no hay ninguna, la del líder, y si el
líder no tiene, la propia. Así es el error 7 de la prueba jugable.

**El detector 7** ahora cuenta solo fuera del sigilo y no toma como separados
a los que suben en fila una escalera (un piso de diferencia).

**Resultados.** Con el mismo detector, el grupo partido fuera del sigilo pasa
de 35 a 11 en la reproducción. En el banco, el rescate del palacio queda como
antes (12 éxitos); lo fuera de tolerancia es lo de los pasos anteriores, más
las calles del barrio viejo (asaltan abiertamente): éxitos de 7 a 4 y la
mediana hasta el objetivo de 117 a 134, con dos partidas trabadas (la 17 ya
lo estaba; la 11 se traba al salir, evacuando, sin explorar: otra traba que
aparece por cómo cambia la partida). Rendimiento: medias de 8 ms o menos.
Pruebas: las fallas de antes.

## Pasos

1. [x] Reproducir los siete errores con semillas (campamento y palacio) y
       sumarlas al banco si no están. Sin cambios de IA. (2026-12-20: prueba
       `errores_prueba_jugable` en `ataque.rs`, ignorada, con las respuestas
       del usuario y un detector por error; ver «Reproducción».)
2. [x] A: la exposición en el contexto y su uso en el reparto; «esperar»
       sostiene la línea; la escolta rodea. (2026-12-20, ver «Paso 2».)
3. [x] A: el lugar para resistir (la 6.6). (2026-12-20, ver «Paso 3».)
4. [x] B: cargar desde el acecho en dos tiempos; el puesto sobre la ronda.
       (2026-12-20, ver «Paso 4».)
5. [x] C: puertas en la infiltración y el detector de intercambios.
       (2026-12-20, ver «Paso 5».)
6. [x] C: la búsqueda del objetivo repartida por el plan.
       (2026-12-20, ver «Paso 6»: juntos fuera del sigilo.)
7. [x] Cierre: banco (con visto bueno para regrabar), rendimiento, prueba
       jugable y documentos. (2026-12-20: prueba jugable sin errores graves;
       referencia del banco regrabada en el paso 0 del PLAN-2026-092.)

Cada paso con su commit, banco y rendimiento.

## Verificación

- Las semillas del paso 1 dejan de mostrar el error.
- Banco de capacidad: sin trabas nuevas y sin bloqueos nuevos.
- Rendimiento (`medicion_pulsos`, todos los escenarios): la media no sube
  fuera del ruido.
- Prueba jugable del usuario: los mismos casos (rescate de Tamin en el
  campamento y en el palacio, atacar a Kazir).

## Riesgos

- **La exposición puede volver tímido al grupo.** Si nadie quiere pararse
  donde lo alcanzan, nadie pelea. Por eso no aplica a quien acomete y se
  compara contra cuántos compañeros tiene al lado, no contra cero.
- **Esperar fuera de la vista puede no existir** (descampado). Entonces la
  carga forma donde está, como hoy.
- **El paso C2 es el más grande.** Si crece, se parte o se deja para cuando
  existan las pistas.

## Resultado de la implementación

Terminado el 2026-12-20. La prueba jugable del usuario (rescate de Tamin en
el campamento y el palacio, atacar a Kazir) no mostró errores graves. La
referencia del banco se regrabó con este estado (paso 0 del
[PLAN-2026-092](../pendientes/2026-12-20-92-combate-sin-parches.md)). Frente a la de la
6.7, bajaron los éxitos en las calles ordenadas (14 a 9), el campamento (11 a
7), el fuerte (5 a 2) y la aduana del Gran puerto (3 a 0). El usuario lo
acepta por ahora, porque la diferencia no es grande, y lo vuelve a mirar
cuando lleguen las armas y los otros sistemas. Tres de los arreglos (pasos
2, 4 y 6) tienen algo de parche y se rehacen en el 092.

- Fecha de finalización: pendiente de la prueba jugable.
- Resultado (2026-12-20): pasos 1 a 6 hechos y commiteados. En la
  reproducción, expuestos solos en el campamento con «esperar» de 9 a 3
  semillas (paso 2); puesto que
  cambia de 27 a 0; intercambios de 3 a 0; grupo partido fuera del sigilo de
  35 a 11; cargas que quedan solas de 9 a 6 en las emboscadas.
- Verificaciones ejecutadas: banco de capacidad y medición de pulsos en cada
  paso (medias de 10 ms o menos); pruebas del core y de la app con las
  fallas de antes (core 4, app 1).
- Desviaciones respecto del plan: el puesto sobre la ronda no hizo falta (el
  que cambiaba era el lugar para arrimarse); las puertas no se reprodujeron;
  la búsqueda junta se limitó a fuera del sigilo (ver «Paso 6»).
- Trabajo posterior: la etapa 7 (limpieza); las cargas que quedan solas con
  el grupo ya partido por el terreno; la traba al salir de las calles
  (semillas 11 y 17 del banco).
