# Plan: combate, errores de la prueba jugable de la etapa 6

| Campo | Valor |
|---|---|
| ID | PLAN-2026-091 |
| Estado | En curso (aprobado el 2026-12-20) |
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

## Pasos

1. [x] Reproducir los siete errores con semillas (campamento y palacio) y
       sumarlas al banco si no están. Sin cambios de IA. (2026-12-20: prueba
       `errores_prueba_jugable` en `ataque.rs`, ignorada, con las respuestas
       del usuario y un detector por error; ver «Reproducción».)
2. [ ] A: la exposición en el contexto y su uso en el reparto; «esperar»
       sostiene la línea; la escolta rodea.
3. [ ] A: el lugar para resistir (la 6.6).
4. [ ] B: cargar desde el acecho en dos tiempos; el puesto sobre la ronda.
5. [ ] C: puertas en la infiltración y el detector de intercambios.
6. [ ] C: la búsqueda del objetivo repartida por el plan.
7. [ ] Cierre: banco (con visto bueno para regrabar), rendimiento, prueba
       jugable y documentos.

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

> Completar antes de mover a `completados/`.

- Fecha de finalización:
- Resultado:
- Verificaciones ejecutadas:
- Desviaciones respecto del plan:
- Trabajo posterior: la etapa 7 (limpieza).
