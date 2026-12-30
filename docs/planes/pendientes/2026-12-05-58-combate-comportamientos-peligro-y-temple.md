# Plan: comportamientos que deciden y combate táctico en el campamento

| Campo | Valor |
|---|---|
| ID | PLAN-2026-058 |
| Estado | En curso: bloques 1 a 6 implementados; falta la prueba jugable del bloque 7 |
| Creado | 2026-12-05 |
| Actualizado | 2026-12-06 |

## Resultado buscado

Los planes de todos los encuentros eligen comportamientos que coordinan a uno
o a varios actores y proponen sus acciones. Los encuentros existentes se
juegan igual que antes.

Sobre esa base, atacar a Kazir en su campamento muestra un combate que se
entiende y se puede contar. Cada bando elige comportamientos de combate
(Juntos, Cargar, Al caído, Por el jefe) que leen el mapa de peligro y las
notas del barranco. Los golpes hacen ceder además de herir. El temple produce
dudas visibles y, tras un combate largo, el quiebre de un bando entero. Cada
momento importante se presenta con un encuadre y una pausa.

## Referencias

- Mecánicas: [Combate: comportamientos, mapa de peligro y temple](../../diseno/combate-comportamientos-peligro-y-temple.md).
- Contrato técnico: [13 — Comportamientos como unidad de decisión, mapa de peligro y temple](../../tecnica/acciones/13-combate-comportamientos-peligro-y-temple.md).
- Base vigente: [contrato 12](../../tecnica/acciones/12-base-espacial-y-planes-encuentros.md)
  y [planes 052 a 057](../base-espacial-y-planes-encuentros.md).
- Antecedente descartado: el prototipo de amenaza, cobertura y apertura del
  2026-12-04, respaldado según la
  [sección 1 del contrato 13](../../tecnica/acciones/13-combate-comportamientos-peligro-y-temple.md#punto-de-partida).

## Alcance

### Incluido

- Sustitución del modelo de comportamientos en todos los encuentros, sin
  cambiar sus reglas.
- Notas tácticas `Paso` y `Rodeo`, y la corrección de los espacios del
  campamento.
- Mapa de peligro con tiempos, freno por zona de control y capacidad.
- Los cuatro comportamientos de combate, con decisión, respuesta, combustible
  y desenlaces.
- Resultados de golpe del perfil: ceder, impulso, acorralado.
- Temple: chequeos, cadena de dudas, quiebre, huida de defensores.
- Encuadres en la vista, pausas por importancia, línea de comportamientos,
  postura y capa de desarrollo del peligro.

### No incluido

- Aplicar el perfil táctico a otros escenarios, a Rescatar o a Robar.
- Atención, sorpresa, Emboscada, Desafío, Yo los detengo, Retirada voluntaria.
- Desviaciones por Características, derribar, desarmar, rendirse.
- Decisiones del jugador durante el combate, retratos y recuadros de impacto.
- Reformular el golpe como la acción particular `Atacar`, con las mismas
  reglas dentro y fuera del combate. Es deuda técnica registrada en la
  [sección 10 del contrato 13](../../tecnica/acciones/13-combate-comportamientos-peligro-y-temple.md#deuda-técnica-registrada-el-golpe-como-acción-particular).

## Precondiciones

- El usuario aprueba el diseño de mecánicas y el contrato 13, incluida la
  decisión provisional sobre la huida del rival.
- El código parte de `070cec1`, sin el prototipo descartado (ya revertido en
  el árbol de trabajo).
- **Pruebas de la app en verde.** Cumplida el 2026-12-05 como cambio
  separado: fallaban 27 pruebas de `desert-tiger-app` por deriva del
  contenido (inicio en Costa Ámbar con eventos de apertura, un lugar nuevo al
  principio de la lista que corrió los identificadores, nombres, arte y
  relaciones nuevas). Las pruebas de sesión usan ahora la partida clásica sin
  apertura, igual que las de eventos.

## Pasos

Cada bloque deja el juego compilando y los encuentros existentes funcionando.
Desde el bloque 5 el ataque al campamento ya se juega con comportamientos de
combate.

1. [x] **Comportamientos que deciden.** Reemplazar `RolEncuentro` y
   `Cometido` por `TipoComportamiento` y `Papel`. Hacer que el plan elija el
   comportamiento y asigne papeles, que `elegir` proponga desde el papel y
   que el seguimiento acepte instancias de varios participantes. Traducir los
   cinco genéricos desde las funciones actuales sin cambiar su lógica.
   Eliminar `preparar_comportamientos`. Adaptar las consultas de las pruebas
   de dirección según la sección 3 del contrato.
2. [x] **Notas del campamento.** Agregar `PasoTactico` al contexto, su
   validación y la generación de los dos pasos del barranco. Corregir
   espacios y conexiones del campamento. Actualizar la prueba del ciclo 3 y
   comprobar el rescate de Tamin.
3. [x] **Mapa de peligro.** Agregar `escena_conocida_por` en `espacio` y el
   módulo `peligro` con inundación, capacidad, desborde, inundación propia y
   consultas. Pruebas puras con disposiciones pequeñas.
4. [x] **Golpes y temple del perfil.** Agregar `PerfilCombate`, los
   resultados de golpe con ceder, el módulo `temple` con cadena y quiebre,
   el comportamiento `Huir` y la marca `rival_disperso`. Activar el perfil
   desde la sesión al atacar en el campamento. En este bloque los planes
   todavía usan `Combatir`.
5. [x] **Comportamientos de combate.** Agregar el módulo `combate`: momentos
   de decisión, elección por urgencia, respuesta, combustible, ejecución por
   papel y desenlaces. Ajustar los valores iniciales con partidas
   reproducibles por semilla.
6. [x] **Encuadres y terminal.** Agregar los sucesos nuevos a la vista,
   seleccionar y redactar encuadres, y agregar pausas, foco, línea de
   comportamientos, postura y la capa `T` en la terminal.
7. [ ] **Prueba jugable y documentación.** Jugar el ataque, registrar lo
   observado, ajustar valores y actualizar diseño y contrato con el resultado
   real. Marcar como sustituidas las secciones del contrato 12 que
   corresponda.

## Verificación

- [x] Bloque 1: `cargo test -q -p desert-tiger-core encuentros --lib` y
      `cargo test -q -p desert-tiger-app sesion::ataque --lib`, con los
      mismos resultados que antes del cambio.
- [x] Bloque 2: `cargo test -q -p desert-tiger-core ciclo3_campamento --lib`,
      `cargo test -q -p desert-tiger-core notas_tacticas --lib` y
      `cargo test -q -p desert-tiger-app rescate --lib`.
- [x] Bloque 3: `cargo test -q -p desert-tiger-core peligro --lib`.
- [x] Bloque 4: `cargo test -q -p desert-tiger-core temple --lib`,
      `cargo test -q -p desert-tiger-core golpe_perfil --lib` y
      `cargo test -q -p desert-tiger-core encuentros --lib`.
- [x] Bloque 5: `cargo test -q -p desert-tiger-core combate --lib` y
      `cargo test -q -p desert-tiger-app ciclo3_bandidos_campamento --lib`.
- [x] Bloque 6: `cargo test -q -p desert-tiger-app encuadre --lib` y
      `cargo test -q -p desert-tiger-terminal encuadre`.
- [ ] Al cerrar: `cargo fmt --all -- --check` y
      `cargo clippy --workspace --all-targets -- -D warnings`. Ampliar a
      la suite completa solo si el usuario lo acuerda.
- [ ] Prueba jugable de regresión: jugar un ataque a Gorun y el rescate de
      Tamin después del bloque 1, para confirmar que se ven igual.
- [ ] Prueba jugable del combate: atacar a Kazir varias veces. Registrar si
      los defensores ocupan un paso, si una carga se estrella y otra rompe, si
      aparece Al caído, si se ve una duda antes de una herida y si el jugador
      puede contar el combate en tres o cuatro frases. Una prueba automática
      no sustituye esta revisión.
- [ ] Se cumplieron los controles y la definición de terminado de
      `docs/metodologia-desarrollo.md`.

## Riesgos y decisiones operativas

- **Regresiones del bloque 1.** Es el bloque más delicado porque toca la
  dirección de todos los encuentros. Se traduce cada función genérica sin
  cambiar su lógica y se compara contra las pruebas existentes antes de
  seguir. Si un resultado cambia, se corrige en el mismo bloque.
- **Ajuste de valores.** Combustibles, umbral de temple y margen de herida
  pueden producir combates demasiado largos o cortos. Se ajustan en los
  bloques 5 y 7 con partidas reproducibles por semilla, y los valores
  finales se registran en el contrato.
- **Regresiones del perfil.** El perfil está aislado. Si un cambio en código
  compartido (resolver, generación) altera otro encuentro, se corrige en el
  mismo bloque.

## Resultado de la implementación

> Completar antes de mover a `completados/`.

- **Fecha de finalización:** pendiente. El código de los bloques 1 a 6 quedó
  terminado el 2026-12-06.
- **Resultado:**
  - Todos los encuentros deciden con comportamientos y papeles.
  - El ataque al campamento de Kazir usa el perfil táctico: notas del
    barranco, mapa de peligro, los cuatro comportamientos de combate, golpes
    que hacen ceder, temple con dudas y quiebre, y huida y dispersión del
    rival.
  - La sesión elige y redacta un encuadre por pulso. La terminal pausa según
    su importancia, resalta el foco, muestra la línea de comportamientos y la
    postura, y alterna la capa de peligro con `T`.
- **Verificaciones ejecutadas (2026-12-06):**
  - Núcleo: `cargo test -q -p desert-tiger-core --lib encuentros`, 76
    pruebas en verde, más el diagnóstico ignorado. Incluye las pruebas de
    verificación de la sección 11 del contrato 13: elección, ciclo, Cargar,
    golpes, temple, quiebre y perfil.
  - App: `cargo test -q -p desert-tiger-app --lib sesion::ataque`, 19 en
    verde, incluidas `encuadre_atacar_a_kazir_encuadra_sin_fichas_ocultas` y
    `ciclo3_bandidos_campamento_abierto_termina_y_no_libera_cautivo`. Antes,
    la suite de la app había dado 118 en verde tras el bloque 4.
  - Terminal: `cargo test -q -p desert-tiger-terminal --lib encuentro`, 13 en
    verde, incluida
    `encuadre_pausa_por_importancia_omision_y_capa_de_peligro`.
  - `cargo fmt --all -- --check` en verde.
  - `cargo clippy --workspace --all-targets -- -D warnings`: sin avisos en el
    código de este plan. Quedan avisos previos, ajenos al plan y de una
    versión nueva de clippy: `items_after_test_module` en
    `core/src/modelo.rs`, `too_many_arguments` en
    `dibujar_retratos_dialogo` y `manual_range_contains` en dos pruebas de
    `terminal/src/encuentro.rs`.
  - No se corrió la suite completa.
  - Prueba previa en rojo, ajena al plan:
    `acciones::viajar::pruebas::recorrer_todos_los_medios_sin_desfase`
    (`Rechazo(SinRuta)`). Ya fallaba antes, por los transportes en barco
    de `ab6f805`.
- **Desviaciones respecto del plan:**
  - Registradas en la sección 12 del contrato 13 y en la sección 13 del
    diseño.
  - Las pruebas del campamento en la app confirman el abandono cuando el
    pulso espera una decisión de evacuación. Esa espera es un resultado
    legítimo del combate, no un bloqueo.
- **Segunda iteración (2026-12-06):** después de la prueba jugable se
  implementó la sección 14 del diseño: alerta, pasos en guardia con frente
  parejo, Juntos por exposición, casillas de ataque en Cargar y Por el jefe,
  combustible por episodio, y episodios visuales con rótulos, flechas y
  mapa atenuado. El detalle está en la sección 13 del contrato 13.
- **Trabajo posterior:**
  - Prueba jugable del usuario y ajuste de valores.
  - Medir el ritmo en `release`.
  - Deuda técnica del golpe como acción particular.
