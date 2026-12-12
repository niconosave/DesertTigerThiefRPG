# Plan: ladera y campamento

| Campo | Valor |
|---|---|
| ID | PLAN-2026-064 |
| Estado | Completado |
| Creado | 2026-12-12 |
| Actualizado | 2026-12-12 |

## Resultado buscado

Las Lomas de Anir dejan los escenarios viejos y estrenan dos recetas nuevas:
la **ladera** y el **campamento** encima de ella. Es el segundo plan de la
etapa 5 de la [hoja de ruta](../generacion-de-escenarios.md) (5b).

Para el jugador:

- La ladera tiene **dos o tres alturas** separadas por desniveles. Se sube y
  se baja por **rampas**, y hay rocas sueltas. Cada lugar se ve distinto
  según su semilla, y siempre igual durante la partida.
- El campamento de Kazir queda **en el centro** de un mapa más grande que el
  de los demás lugares. El grupo puede entrar por **cualquier borde**, así
  que se llega al campamento por distintos lados.
- Un **barranco** rodea el campamento y se cruza por **dos o tres pasos**.
  Con `riscoEstrecho`, los pasos son de una casilla.
- Adentro hay **tiendas** que tapan la vista, la **fogata** (el lugar del
  jefe), la **tienda del jefe** con el tesoro y un **corral** apartado de la
  fogata, donde está Tamin.
- La guardia sale sola de la geometría, como en el palacio: centinelas en
  los pasos y rondas entre ellos. Ninguna regla está escrita para este
  campamento.
- La terminal muestra y recorre bien estos mapas grandes.

## Referencias

- Diseño:
  - [4.1, terrenos (ladera)](../../diseno/encuentros-generacion-de-escenarios.md#41-terrenos);
  - [4.2, asentamientos (campamento)](../../diseno/encuentros-generacion-de-escenarios.md#42-asentamientos),
    revisado por el usuario el 2026-12-09;
  - [4.3, tamaño](../../diseno/encuentros-generacion-de-escenarios.md#43-tamaño).
- [Contrato 15](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md):
  - [4.4, plano y herramientas](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md#44-plano-y-herramientas-de-dibujo);
  - [4.5, recetas y garantías](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md#45-recetas);
  - [4.6, análisis](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md#46-análisis);
  - [4.14, la guardia del jefe](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md#414-la-guardia-del-jefe-fortuna-roles-y-genéricos-plan-068);
  - [8, pruebas](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md#8-pruebas-y-aceptación).
- Planes anteriores:
  [PLAN-2026-063](../completados/2026-12-09-63-calles-y-palacio.md) y
  [PLAN-2026-068](../completados/2026-12-09-68-guardia-segun-la-fortuna.md).

## Alcance

### Incluido

- **Plano.** Una herramienta para alturas al aire libre:
  `rellenar_sobre(zona, celda, piso)`, que es `rellenar` con la losa en
  `piso`. Los desniveles entre terrazas se cruzan solo por rampas, que son
  conexiones (`escalera`), como ya hace el movimiento.
- **Receta de la ladera** (`recetas/ladera.rs`), para «Ladera + Ninguno»:
  - mapa de 36 a 44 × 22 a 28, como las calles;
  - dos o tres alturas en franjas de borde irregular, con dos z de desnivel
    entre una y otra;
  - de dos a tres rampas por desnivel, en lugares distintos; con
    `riscoEstrecho`, de una casilla de ancho, y si no, de dos;
  - rocas sueltas con `dispersar`; con `rocoso`, el doble;
  - dos espacios, como en las calles: la mitad de la entrada y la del fondo
    (las alturas no son espacios porque sus bordes no son rectos); cada
    rampa es una conexión;
  - `Honor` en la altura más lejana a la entrada («una roca alta», diseño
    4.2, Ninguno);
  - la semilla decide si las alturas suben hacia el fondo, bajan o corren de
    costado respecto de la entrada, y al final `orientar` lleva la entrada a
    cualquier borde.
- **Receta del campamento** (`recetas/campamento.rs`), dibujada sobre la
  ladera:
  - mapa de 46 a 52 × 30 a 32;
  - un recinto en el centro, nivelado a la altura que cae en su centro;
  - un barranco alrededor, de dos casillas de ancho y sin fondo, con dos o
    tres pasos en lados distintos del recinto, de dos casillas, o de una con
    `riscoEstrecho`;
  - adentro, tiendas macizas que tapan la vista, la fogata en el medio (una
    casilla maciza, con `Honor` al lado), la tienda del jefe (hueca, con una
    abertura y `Tesoro` adentro) y el corral con una abertura, del lado
    opuesto a la fogata, con `Cautiverio`;
  - espacios: el recinto, la tienda del jefe y el corral son el
    asentamiento; la ladera de afuera es un solo espacio, y cada paso es una
    conexión entre la ladera y el recinto;
  - la entrada del grupo, en el medio de un borde: el campamento queda a la
    misma distancia de los cuatro, y la orientación elige cuál.
- **Variación por semilla:**
  - cantidad, forma y sentido de las alturas, y dónde están las rampas;
  - cantidad y lado de los pasos;
  - cantidad y lugar de las tiendas;
  - de qué lado quedan la tienda del jefe y el corral;
  - las rocas.
- `Receta` suma `Ladera` y `Campamento`. Las filas «Ladera + Ninguno» y
  «Ladera + Campamento» de la tabla de 4.5 pasan a las recetas nuevas. Los
  campamentos de los demás terrenos siguen con la receta legada hasta el
  plan 065.
- **Terminal.** Revisar con las Lomas de Anir que la cámara siga al grupo en
  un mapa de 52 × 32, que el corte por altura muestre bien las terrazas y
  que se distinga el barranco. Ajustar solo lo que la revisión pida.
- **Diagnóstico.** El barrido de infiltraciones suma los campamentos nuevos
  (matar a Kazir, rescatar a Tamin y robar) con muchas semillas.

### No incluido

- Saltar el barranco, trepar los desniveles o bajar por ellos sin rampa: no
  hay reglas para eso (diseño 6).
- Una fogata como elemento propio, con luz o que se pueda apagar: por ahora
  es una casilla maciza.
- Cambiar qué se ve desde una altura hacia otra: se revisa jugando, y si
  hace falta una regla se decide aparte.
- Bosque, costa, ribera y pantano, y sus campamentos (plan 065).
- Borrar `Montana` y `Campamento` de `legado.rs`: las pruebas las siguen
  usando hasta el plan 066.

## Precondiciones

- PLAN-2026-063 y PLAN-2026-068 completados y probados por el usuario.
- Campamento revisado por el usuario el 2026-12-09 (diseño 4.2).
- [x] **Aprobación del usuario de las decisiones de este plan** (2026-12-12) que el diseño no
  fija: la herramienta para levantar el suelo, el desnivel de dos z, los tamaños, la
  fogata maciza, la tienda del jefe con el tesoro y el barranco de dos
  casillas. Al aprobarse, se pasan al contrato 15 (4.4 y 4.5) antes de
  programar.

## Pasos

1. [x] **Contrato.** Pasar a 4.4 la herramienta `rellenar_sobre` y a 4.5
   las dos recetas con sus medidas, como quedaron aprobadas (2026-12-12).
2. [x] **Terrazas en el plano.**
   - `rellenar_sobre(zona, celda, piso)`.
   - Pruebas unitarias:
     - se camina sobre la terraza y no se sube a ella sin rampa;
     - con una `escalera` de rampa entre dos terrazas, se sube y se baja.
3. [x] **Receta de la ladera.**
   - Alturas, rampas, rocas, espacios y `Honor`.
   - Pruebas para muchas semillas y cada combinación de `riscoEstrecho` y
     `rocoso`:
     - el plano es válido y `Honor` se alcanza desde la entrada;
     - hay casillas caminables en cada altura;
     - quitando cualquier rampa, se sigue llegando a `Honor`;
     - con `riscoEstrecho`, las rampas son de una casilla;
     - la entrada cae en distintos bordes según la semilla;
     - la misma semilla da el mismo plano.
4. [x] **Receta del campamento.**
   - Recinto nivelado, barranco, pasos, tiendas, fogata, tienda del jefe,
     corral y los tres `Punto`.
   - Pruebas para muchas semillas:
     - el plano es válido y los tres `Punto` se alcanzan;
     - quitando cualquier paso, se sigue llegando a `Honor` (son pasos
       distintos);
     - todo camino de la entrada a `Honor` cruza un paso;
     - el recinto queda en el centro: la distancia de la entrada a `Honor`
       varía poco entre orientaciones;
     - `Cautiverio` está más lejos de `Honor` que la fogata de la tienda del
       jefe;
     - la misma semilla da el mismo plano.
5. [x] **Conectar.**
   - `Receta::de` usa las recetas nuevas.
   - Revisar con las Lomas de Anir que el análisis deje centinelas en los
     pasos, a Kazir junto a la fogata y a Tamin en el corral, con Hazek,
     Nazur y Sufan repartidos según la fortuna (contrato, 4.14).
   - Las pruebas de la app que usan las Lomas de Anir siguen pasando.
6. [x] **Terminal.** La revisión de los mapas grandes, con sus ajustes si
   hacen falta.
7. [x] **Diagnóstico.** El barrido de infiltraciones con los campamentos
   nuevos: matar, rescatar y robar, sin bloqueos.
8. [x] **Documentación.** «Estado tras el plan 064» en el contrato 15, la
   hoja de ruta y los README de planes.

## Verificación

- [x] `cargo test` en el core y la app (salvo la falla conocida
      `recorrer_todos_los_medios_sin_desfase`); en la terminal, ninguna
      falla nueva.
- [x] `cargo clippy` sin advertencias nuevas.
- [x] Ningún diagnóstico de las Lomas de Anir termina en «no consigue
      avanzar».
- [x] Prueba jugable del usuario: atacar a Kazir y rescatar a Tamin
      entrando desde distintos bordes.
- [x] Se cumplieron los controles y la definición de terminado de
      `docs/metodologia-desarrollo.md`.

## Riesgos y decisiones operativas

- **Alturas y vista.** Con dos z de desnivel, desde arriba puede verse
  mucho más que desde abajo. Si eso desarma el sigilo, se consulta antes de
  cambiar nada.
- **Mapas grandes y lentitud.** Un mapa de 52 × 32 tiene el doble de
  casillas que los de hoy. Los barridos se miden en `--release`; si un pulso
  se vuelve notablemente más lento, se anota en la nota de lentitud
  pendiente y no se optimiza en este plan.
- **Rondas largas.** Con los pasos lejos entre sí, una ronda puede tardar
  mucho en volver. Se mira en el barrido y en la prueba jugable.

Esta sección no puede crear reglas de juego ni decisiones técnicas. Si durante
la ejecución aparece una, se actualiza y aprueba primero su documento canónico;
el plan solo registra el enlace y el efecto sobre el trabajo.

## Avance

- **Pasos 2 a 5 (2026-12-12).**
  - `rellenar_sobre`, `nivelar` y `sembrar` en el plano.
  - `recetas/ladera.rs`: `trazar` decide alturas y rampas, y
    `Trazado::dibujar` las escribe.
  - `recetas/campamento.rs` dibuja sobre ese trazado.
  - `Receta::de` usa las dos recetas para la ladera.
  - Pruebas: las de la terraza, la ladera y el campamento, con 48 semillas
    por ambiente. Las de la app y las de Kazir pasan.
- **Cambio de medidas.** El primer recinto dejaba la fogata en un pasillo
  de una casilla entre el corral y la tienda, y una columna de una casilla
  entre el corral y el barranco. El grupo se trababa ahí. Ahora el borde
  interior tiene dos casillas libres, la fogata tres hasta cada lado, el
  recinto mide 19 a 21 × 15 a 16 y el mapa 30 a 32 de alto (contrato 15,
  4.5).
- **Paso 7.** Con Kazir y Tamin (`diagnostico_palacio_real`, 6 semillas):
  - Kazir: 4 éxitos y 2 capturas; Tamin: 4 rescates y 2 capturas, sin
    bloqueos;
  - Kazir queda junto a la fogata y un bandido de centinela en un paso.
  - `barrido_campamento` (grupo débil, como `barrido_palacio`): sobre 72
    casos, uno se bloquea (rescatar, «por el objetivo», semilla 2) y otro no
    termina (robar, «por el objetivo», semilla 3). Por pedido del usuario,
    los bloqueos de la IA no se persiguen en este plan: quedan para cuando
    se revise el combate.
- **Paso 6 (terminal).** La cámara ya seguía a la ficha. En la prueba
  jugable, el usuario notó que no se distinguían las alturas de la ladera:
  el piso alternaba dos colores según la altura fuera par o impar, y las
  tres alturas son pares. Ahora cada altura tiene su color, más claro cuanto
  más alta, con el cuadriculado (contrato 15, 4.12).

## Resultado de la implementación

- Fecha de finalización: 2026-12-12.
- Resultado: recetas `Ladera` y `Campamento`, con `rellenar_sobre`,
  `nivelar` y `sembrar` en el plano. Las Lomas de Anir usan el campamento
  nuevo. En la terminal, el piso tiene un color por altura.
- Verificaciones ejecutadas: las del avance (arriba) y la prueba jugable
  del usuario, que atacó a Kazir, rescató a Tamin y probó la ladera sola
  moviendo a Gorun al Monte Tazir, sin guardarlo en el contenido.
- Desviaciones respecto del plan: la ladera usa dos espacios rectangulares y
  no uno por altura; el recinto es más grande (borde libre de dos casillas
  y claro alrededor de la fogata). Por pedido del usuario no se persiguieron
  los dos casos trabados de `barrido_campamento`.
- Trabajo posterior: PLAN-2026-065 (bosque, costa, ribera y pantano).
