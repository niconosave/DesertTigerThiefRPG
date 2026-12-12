# Plan: la guardia según la fortuna del jefe

| Campo | Valor |
|---|---|
| ID | PLAN-2026-068 |
| Estado | Completado |
| Creado | 2026-12-09 |
| Actualizado | 2026-12-12 |

## Resultado buscado

Los defensores de un lugar se reparten por **roles**: entradas, junto al jefe,
el tesoro y el calabozo. Un jefe con fortuna suma **guardias y sirvientes
genéricos**. Sale de la primera prueba jugable del palacio
([PLAN-2026-063](./2026-12-09-63-calles-y-palacio.md)): con tres guardias,
todos quedaban en la sala de honor, nadie cuidaba las entradas ni el calabozo,
y no se veía a nadie patrullar.

Se ejecuta antes del PLAN-2026-064. Los números 064 a 067 ya estaban
reservados en la [hoja de ruta](../generacion-de-escenarios.md).

Para el jugador:

- Al llegar al palacio de Nuris o de Zarabad hay centinelas en las entradas,
  rondas en el patio y las galerías, y sirvientes yendo y viniendo. Se ven sus
  conos desde temprano.
- Miraz tiene a Idris y Qasim a su lado; el tesoro y el calabozo tienen su
  propia guardia. Matar al rey, robarle o liberar a un prisionero son
  desafíos distintos.
- Un sirviente que ve al grupo da la alarma y huye; no pelea.
- En el campamento de Kazir, Nazur está a su lado y Hazek y Sufan cuidan los
  pasos del barranco.

## Referencias

- Diseño:
  [3.5 bis, la guardia del jefe](../../diseno/encuentros-generacion-de-escenarios.md#35-bis-la-guardia-del-jefe-fortuna-roles-y-genéricos-2026-12-09),
  3.4 (puestos por rol), 3.6 (colocación) y 5 (contenido). Acordado con el
  usuario el 2026-12-09.
- [Contrato 15](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md):
  4.6 (análisis), 4.7 (participantes), 4.8 (colocación) y 5 (contenido). Se
  actualizan en el paso 1, antes del código.
- [Contrato 14](../../tecnica/acciones/14-planes-con-logica-propia-y-decisiones.md):
  la alarma, guardia por guardia, que ahora también dan los sirvientes.

## Alcance

### Incluido

- **Contenido.**
  - Relación `PerteneceA`, de objeto a actor, en el core y en la app (DTO,
    validación y etiquetas de la ficha).
  - Características de objeto `modesto`, `grande` y `enorme`.
  - Objetos «Tesoro de Miraz» y «Tesoro de Zahrim»: `tesoro` y `grande`,
    `GuardadoEn` su ciudad y `PerteneceA` su jefe.
  - Hazek y Sufan pasan de `GuardiaDe` a `Sirviente` Kazir, con `guerrero`.
- **Fortuna y genéricos.** La fortuna del jefe sale de su tesoro más grande
  y da 0, 2, 5 u 8 guardias genéricos, y otros tantos sirvientes. Existen
  solo durante el encuentro.
- **Reparto por roles** en el análisis y la colocación:
  - la guardia personal (`GuardiaDe`), siempre junto al jefe;
  - los demás defensores, de a uno al rol con menos gente;
  - el reparto no depende de la misión.
- **Sirvientes** con nombre y genéricos: van y vienen entre su espacio y uno
  vecino, ven y gritan como un guardia, no pelean y huyen con la alarma. Es
  lo que la hoja de ruta llamaba etapa 6 (presentes).
- **Captura en nombre del jefe** cuando captura un genérico.
- **Terminal:** cómo se nombran y se ven los genéricos y los sirvientes.

### No incluido

- Robar un tesoro grande o enorme con reglas propias (peso, volumen): el
  «Tesoro de Miraz» se roba como la copa.
- Que la fortuna cambie con los robos (robarle el tesoro no le baja la
  guardia la próxima vez).
- Guardias genéricos que persistan en el mundo, se recluten o se paguen.
- Ladera, campamento nuevo y los demás terrenos (planes 064 y 065).

## Precondiciones

- Diseño 3.5 bis acordado con el usuario (2026-12-09).
- PLAN-2026-063 implementado. Su prueba jugable sigue abierta y se completa
  junto con la de este plan.

## Pasos

1. [x] **Contrato.** Escribir en el contrato 15 (y en el 14 lo de la alarma):
   - cómo se representa una ficha genérica, sin `IdActor`, y cómo se
     atribuye una captura al jefe;
   - cómo sabe el análisis cuáles son las **entradas del asentamiento**: la
     receta marca qué espacios son del asentamiento, y una entrada es una
     conexión desde afuera hacia uno de ellos;
   - los puestos de cada rol y el algoritmo de reparto;
   - el comportamiento de tareas de los sirvientes y su huida.
2. [x] **Contenido.** `PerteneceA`, las tres características, los dos tesoros
   y los bandidos de Kazir. Pruebas de carga y de la ficha.
3. [x] **Fortuna y participantes.** Deducir la fortuna y agregar los
   genéricos, respetando el límite de 32 fichas. Pruebas:
   - sin tesoro, ningún genérico;
   - cada tamaño da su cantidad;
   - con varios tesoros cuenta el más grande;
   - la misma semilla da los mismos participantes.
4. [x] **Reparto por roles.** Puestos de cada rol y reparto. Pruebas con
   planos de prueba:
   - con 3 guardias, uno por rol;
   - con 4, el cuarto en la segunda entrada;
   - la guardia personal, siempre junto al jefe;
   - el calabozo, solo si hay prisioneros;
   - el mismo reparto para matar, robar y rescatar.
5. [x] **Sirvientes.** Tareas, alarma y huida. Prueba: un sirviente que ve
   al grupo da la alarma y no ataca.
6. [x] **Captura en nombre del jefe** y consecuencias en el mundo.
7. [x] **Diagnóstico.**
   - `diagnostico_palacio_real` (app) mide, al llegar y durante el
     encuentro, cuántos guardias se ven y cuándo.
   - El barrido de infiltraciones y `barrido_palacio`. El barrido del palacio
     no puede seguir con 24 rescates de 24.
   - Si un desenlace es absurdo, se rediseña consultando, sin excepciones.
8. [x] **Terminal.** Nombres de los genéricos y su aspecto en el tablero.
9. [x] **Documentación.** Estado tras el plan en el contrato 15; hoja de ruta
   y README de pendientes.

## Verificación

- [x] `cargo test` en el core y la app: pasa todo, salvo las fallas que ya
      existían.
- [x] `cargo clippy` sin advertencias nuevas.
- [x] ~~Con el contenido real, ver un guardia o un sirviente antes de 20
      pulsos.~~ Se quitó el 2026-12-10: el usuario no lo considera
      necesario.
- [x] El campamento de Kazir conserva centinelas en los pasos cuando Hazek y
      Sufan están.
- [x] Ningún diagnóstico termina en «no consigue avanzar».
- [x] Prueba jugable del usuario, junto con la del PLAN-2026-063.
- [x] Se cumplieron los controles y la definición de terminado de
      `docs/metodologia-desarrollo.md`.

## Riesgos y decisiones operativas

- **Hazek y Sufan pueden no estar.** Como `Sirviente`, cada uno está una de
  cada dos veces (`PRESENCIA_SIRVIENTE`). Algunos ataques al campamento van a
  tener un paso sin centinela. Es la regla vigente; si en la prueba molesta,
  se revisa el diseño.
- **Fichas sin actor.** Hoy cada ficha tiene un `IdActor`, y los desenlaces
  (captura, muertes) lo usan. El paso 1 decide la forma antes de tocar
  código.
- **Muchas fichas.** Un palacio con gran fortuna suma 16 genéricos. Hay que
  medir el tiempo de los pulsos (rutas sigilosas y previsión de rondas) con
  el palacio lleno.
- **Más difícil.** Con 5 guardias más, robar y matar pueden volverse casi
  imposibles. Los barridos lo miden antes de la prueba jugable.

## Avance

- **Paso 2 (2026-12-09).** `PerteneceA` en el core (`(Objeto, Actor)`) y en
  la app (DTO, validación, Lua y ficha: «Pertenece a:» / «Posee:»). Los dos
  tesoros están en `world.ron`, así que también son objetivos de robo. Las
  pruebas que contaban un solo objeto o una sola misión de robo, y las que
  esperaban 4 bandidos fijos en el campamento (ahora entre 2 y 4), se
  ajustaron. Los tamaños entran al vocabulario del generador en el paso 3,
  con `Fortuna`.

- **Paso 3 (2026-12-09).** `Identidad` reemplaza a `Ficha::actor` (con
  `Ficha::actor() -> Option<IdActor>`). `Fortuna`, los genéricos y el
  descarte para el límite de 32 están en `participantes.rs`. Los guardias
  genéricos ya entran como defensores. Los sirvientes, con nombre y
  genéricos, se deducen pero todavía no entran: les falta el paso 5. Además:
  - Decisión nueva, ya escrita en el contrato: un jefe muerto no paga
    genéricos.
  - Ya están el nombre «Guardia N» / «Sirviente N» en la app y la captura en
    nombre del jefe (`Encuentro::captor_en_el_mundo`). Las consecuencias en
    el mundo saltean a los genéricos.
  - Queda roja `objetos_batalla_por_la_copa_cierra_con_resultado_real`: un
    guardia genérico con un puesto de la regla vieja descubre al grupo antes
    de que vea un cono. Se revisa con el reparto por roles (paso 4).

- **Paso 4 (2026-12-10).** `Plano::asentamiento` lo marcan el palacio y,
  en el legado, el campamento y el palacio (todo menos la entrada).
  `Analisis` da `puesto_jefe` y `roles`, y `apostar` reparte con
  `repartir`. Además:
  - Una ronda rodea las casillas de los que vigilan quietos. Sin eso, la
    ronda de la sala intermedia se trababa contra el centinela de la puerta
    principal.
  - La formación se descarta si alguno no puede llegar a su casilla. Una
    línea en diagonal a través de un arco dejaba a la banda trabada en una
    carga infinita (contrato 13).
  - Pruebas viejas que fijaban la colocación anterior ahora siguen la regla
    nueva:
    - el campamento ya no tiene ronda;
    - la emboscada termina en «sin paso oculto» por el guardaespaldas;
    - la prueba de los conos ahora comprueba que se ve el cono de cada
      guardia tranquilo a la vista.

## Resultado de la implementación

- Fecha de finalización: 2026-12-12.
- Resultado: la guardia se reparte por roles y crece con la fortuna del
  jefe; los sirvientes van a sus tareas, ven, dan la alarma y huyen;
  «hacerse fuertes» deja al grupo quieto y en alerta.
- Verificaciones ejecutadas: las del cierre (abajo).
- Desviaciones respecto del plan: el presente huye por el borde y no por
  la entrada más cercana del asentamiento (paso 5). Se quitó la
  verificación de ver a la guardia antes de 20 pulsos (decisión del
  usuario).
- Trabajo posterior: [PLAN-2026-064](./2026-12-12-64-ladera-y-campamento.md).

Notas de avance:

- **Paso 5 (2026-12-10).** Los presentes entran al encuentro.
  - `Ficha::presente` marca a quien no pelea. `Ficha::pelea()`
    (`puede_actuar() && !presente`) reemplaza a `puede_actuar()` donde se
    trata de pelear: rivales, combate, temple, peligro y postura. Para
    moverse, ver, ocupar y abrir puertas sigue `puede_actuar()`.
  - El análisis da un puesto por presente (`Analisis::presentes`) y
    `apostar` les arma la ronda.
  - Enterado o sin tarea, el presente pasa a `Huida` y sale por el borde. El
    contrato decía «a la entrada más cercana del asentamiento»; se
    simplificó al borde, porque `Huida` ya existe y hace eso.
  - Pruebas: `un_sirviente_que_ve_al_grupo_da_la_alarma_no_pelea_y_huye` y
    `los_guardias_genericos_pelean_y_los_sirvientes_no`; la de la copa
    cuenta 8 que pelean y 5 sirvientes.
  - Con los sirvientes cambió el azar del ataque a Miraz, y
    `ataque_sesion_episodio_completo_avanza_y_termina` se trabó. El jefe del
    grupo tenía su lugar en la línea justo en un hueco de una casilla, y los
    otros dos tenían los suyos del otro lado. `formar` daba la línea por
    buena, porque contaba con que los de atrás dieran la vuelta. La ruta, en
    cambio, atravesaba al jefe, y el de atrás esperaba a que se corriera.
    Además, una línea que ya no se podía rehacer conservaba los lugares
    viejos. Cambios (contrato 13, «Pasos» de la formación):
    - quien ya está en su lugar de la línea no se corre: los demás lo
      rodean;
    - si la línea no se puede volver a formar, en `Juntos` es `LineaRota` y
      en `Cargar` sigue en columna.
    Se probó, y se descartó, no dejar pasar a nadie por ninguna casilla de
    la línea: rechazaba las líneas de dos filas en un pasillo y rompía la
    escolta del rescate.
- **Paso 6 (2026-12-10).** La captura en nombre del jefe ya estaba desde el
  paso 3. Se agregó `un_generico_que_captura_captura_en_nombre_del_jefe`.
- **Paso 8 (2026-12-10).** `FichaEncuentro::presente`. En el tablero, `s`
  para el sirviente y `E` para quien pelea (`letra_de`, con su prueba). En
  la terminal fallan las mismas 39 pruebas que en `HEAD` (`FaseIncompatible`
  al arrancar la partida, anterior a este plan). La que cambió,
  `integracion_encuentros_3d_selector_pausa_omision_y_tamano`, se ajustó:
  - el grupo ahora entra a Nuris por la calle, así que las alturas de corte
    se miden desde la ficha en foco;
  - la alarma del sirviente trae una decisión, que corta la omisión
    (diseño: «hay que mirar»). Respondida, la prueba vuelve a omitir.
- **Paso 7 (2026-12-10), en curso.**
  - `barrido_palacio` ahora le da al jefe un tesoro `grande`, como el de
    Miraz (5 guardias y 5 sirvientes). Sin fortuna, sus 3 `GuardiaDe` iban
    siempre de guardaespaldas y nadie vigilaba el calabozo: por eso daba 24
    rescates de 24. Resultado con fortuna: rescatar 18 éxitos de 24; matar y
    robar, ningún éxito (capturas y alguna retirada). No hay bloqueos.
  - Corrección: un guardia enterado iba a avisar a un compañero al que no
    sabía llegar (uno en el piso de arriba) y esperaba para siempre; nadie
    pasaba a `Defender`. Ahora va a avisar al más cercano al que sabe llegar
    por su mapa de rutas, y si no sabe llegar a ninguno, pelea. Eso eliminó
    los 2 `BLOQUEO` y los 5 `NO TERMINA` del barrido y el `BLOQUEO` del
    barrido de infiltraciones.
  - `diagnostico_palacio_real`: no hay «no consigue avanzar». Rima se
    rescata 3 de 6 veces (antes, 6 de 6 sin ver nunca a un rival).
  - Queda abierto:
    - Dos casos sin final: Zahrim s=0 y Rima s=4. El simulador elegía
      «Hacerse fuertes» y nadie venía; el grupo exploraba en un pasillo sin
      avanzar. Decisión del usuario: hacerse fuerte es quedarse quieto
      esperando que ataquen. Se corrigió (contrato 13, sección 24): ahora
      llega la pregunta de la inactividad y los dos casos terminan en
      éxito. Queda pendiente la rotación de exploradores en pasillos en
      general, un defecto del movimiento que ya existía.
    - Se ve al primer rival recién en el paso 30–66. El usuario decidió que
      no hace falta verlo antes: se quitó de la verificación.
- **Cierre (2026-12-12).** Verificación:
  - pruebas del core y de la app en verde, salvo
    `recorrer_todos_los_medios_sin_desfase`; en la terminal, las mismas 39
    fallas que antes del plan;
  - clippy sin advertencias nuevas;
  - los centinelas del campamento se comprueban con la receta legada
    (`el_campamento_tiene_centinelas_en_los_pasos_y_un_guardaespaldas`).
    El campamento de Kazir se rehace en el PLAN-2026-064, que lo vuelve a
    verificar con el contenido real;
  - prueba jugable del usuario junto con la del 063. De ella salieron:
    «hacerse fuertes» se ofrece siempre que los descubren y deja al grupo
    quieto y en alerta; no hace falta ver a alguien antes de 20 pulsos.
  - Queda para más adelante: la rotación de exploradores en pasillos, la
    lentitud del combate y las pausas de los efectos de sigilo.
