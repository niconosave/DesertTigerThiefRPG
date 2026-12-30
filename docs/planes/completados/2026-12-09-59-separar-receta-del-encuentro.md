# Plan: separar la receta del resto de la generación

| Campo | Valor |
|---|---|
| ID | PLAN-2026-059 |
| Estado | Completado |
| Creado | 2026-12-09 |
| Actualizado | 2026-12-09 |

## Resultado buscado

La construcción de un encuentro queda dividida en una **receta**, que solo deja
el terreno en un `Plano`, y el resto (colocación, planes, vigilancia,
validación), que usa el plano sin saber qué receta lo hizo. Es la etapa 1 de la
[hoja de ruta](../generacion-de-escenarios.md).

Para el jugador no cambia nada: los ocho escenarios actuales salen idénticos,
casilla por casilla, con las mismas semillas.

## Referencias

- [Contrato 15](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md):
  - [sección 3, módulos](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md#3-módulos-del-core);
  - [4.4, plano y herramientas](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md#44-plano-y-herramientas-de-dibujo);
  - [4.5, recetas](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md#45-recetas);
  - [4.8, colocación transitoria](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md#48-colocación);
  - [8.3, regresión del combate](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md#83-regresión-del-combate).
- [Diseño de la generación por tipo](../../diseno/encuentros-generacion-de-escenarios.md), principio 6.

## Alcance

### Incluido

- `encuentros/generacion.rs` pasa a ser el directorio `encuentros/generacion/`,
  con `mod.rs`, `plano.rs`, `recetas/legado.rs` y `colocacion.rs`.
- `Plano`, `Zona`, `Punto` y las herramientas que usan las recetas actuales.
- Las ocho recetas actuales como `RecetaLegado`, que solo construyen terreno,
  espacios, conexiones, elementos, puntos y referencias.
- La colocación actual, movida sin cambios.
- Una prueba de huellas que fija el resultado actual.

### No incluido

- `TipoEscenario`, la semilla por lugar y cualquier cambio en `encounters.ron`
  (etapa 2).
- El análisis de vigilancia: `puestos_de_guardia` queda como está (etapa 3).
- Cambios en la app o la terminal.
- La herramienta `dispersar` y cualquier receta nueva (etapa 5).

## Precondiciones

- El usuario aprobó el contrato 15.
- El árbol de trabajo está limpio, salvo `durdraw.log` y `zahrim.dur`, que no
  se tocan.

## Pasos

1. [x] **Prueba de huellas, antes de mover código.** En las pruebas del core,
   una prueba que genere cada receta actual con 16 semillas, por cada
   constructor que la admite (`nuevo_con_escenario`, `nuevo_rescate`,
   `nuevo_recuperacion`), con los mundos de prueba que ya existen. Calcula una
   huella FNV-1a de `format!("{:?}", encuentro)` y la compara con valores
   fijos, anotados al correrla sobre el código actual. Tiene que pasar sin
   cambios al final del plan.
2. [x] **Directorio `generacion/`.** Mover `generacion.rs` a
   `generacion/mod.rs` sin cambios y comprobar que todo compila y pasa.
3. [x] **`plano.rs`.** `Zona`, `Punto`, `Plano` y las herramientas `nuevo`,
   `rellenar`, `espacio`, `conexion`, `muro_con_aberturas`, `puerta`,
   `plataforma`, `escalera` y `punto`, con la convención de columnas de hoy
   (suelo en z 0; muro de z 0 a 2). Más el campo transitorio `referencias`.
4. [x] **`recetas/legado.rs`.** `RecetaLegado` con las ocho recetas y
   `construir_legado(receta, azar) -> Result<Plano, ErrorEncuentro>`. Mueve de
   `construir_receta` todo lo que es terreno: la planta, el volumen, los
   espacios y conexiones, la puerta del palacio, la plataforma y la escalera de
   DosAlturas, y las referencias. Cada receta deja el punto `Honor` donde hoy
   va el objetivo. Los sorteos se hacen en el mismo orden que hoy.
5. [x] **`colocacion.rs`.** Mover el armado de fichas actual: posiciones por
   índice, la grilla del campamento, la casilla del objetivo, la plataforma de
   DosAlturas y el suelo que se limpia debajo de cada ficha. Mover también la
   casilla del botín de `nuevo_recuperacion`.
6. [x] **`construir` usa la cadena.** En cada intento: `construir_legado` →
   colocación → sorteo de `prioridad` → armado del `Encuentro` → validación de
   geometría y recorridos, como hoy. Fuera de `legado.rs` y `colocacion.rs` no
   queda ninguna pregunta por el escenario, salvo `puestos_de_guardia`.
7. [x] **Pruebas de las herramientas:** columnas de `rellenar`; las conexiones
   que registra `muro_con_aberturas`; la puerta cerrada atada a su conexión;
   una plataforma con escalera que pasa `validar_geometria`.
8. [x] **Documentación.** En el contrato 12, sección 6, una nota de que el
   contrato 15 la va reemplazando. En el contrato 15, la estructura real de
   módulos si cambió algo. En la hoja de ruta, el estado de la etapa 1.

## Verificación

- [x] La prueba de huellas pasa con los valores anotados en el paso 1.
- [x] `cargo test -p desert-tiger-core`: los mismos resultados que antes del
      plan (hoy, todo pasa salvo `recorrer_todos_los_medios_sin_desfase`, que
      ya fallaba).
- [x] `cargo test -p desert-tiger-app`: todo pasa.
- [x] `cargo clippy -p desert-tiger-core --all-targets` sin advertencias y
      `cargo fmt` aplicado.
- [x] No hace falta prueba manual: el plan no cambia nada visible, y la prueba
      de huellas lo demuestra.
- [x] Se cumplieron los controles y la definición de terminado de
      [la metodología](../../metodologia-desarrollo.md).

## Riesgos y decisiones operativas

- **Identidad exacta.** La huella compara el `Debug` completo del encuentro,
  incluido el orden de espacios, conexiones y elementos. Donde una herramienta
  no pueda reproducir ese orden, la receta actual escribe esa parte
  directamente, como hoy: son recetas que se van en la etapa 5, y no vale la
  pena forzar las herramientas por ellas.
- **Orden de los sorteos.** Si cambia, cambian las huellas y los desenlaces de
  las pruebas del combate. Ante una huella distinta, se busca la diferencia; no
  se actualizan los valores.
- **Formato.** `cargo fmt` también reformatea `crates/desert-tiger-app/src/contenido.rs`,
  que este plan no toca: hay que restaurarlo después de formatear.
- **Gorun.** Sus eventos piden `brecha_norte` y `brecha_sur`. Las referencias
  transitorias del plano las conservan.

Esta sección no puede crear reglas de juego ni decisiones técnicas. Si durante
la ejecución aparece una, se actualiza y aprueba primero su documento canónico;
el plan solo registra el enlace y el efecto sobre el trabajo.

## Resultado de la implementación

- Fecha de finalización: 2026-12-09
- Resultado: `encuentros/generacion/` con `mod.rs` (intentos, armado y
  validación), `plano.rs` (`Plano`, `Zona`, `Punto` y herramientas),
  `recetas/legado.rs` (las ocho recetas actuales sobre el plano) y
  `colocacion.rs` (fichas y botín). Fuera de la receta y la colocación, solo
  `puestos_de_guardia` pregunta por el escenario.
- Verificaciones ejecutadas:
  - `huellas_de_las_recetas_actuales`: 8 escenarios × 3 constructores × 16
    semillas × 0, 1 y 3 defensores; los valores anotados antes de mover código
    pasan sin cambios.
  - `cargo test -p desert-tiger-core`: 201 pasan, 7 ignoradas; falla solo
    `recorrer_todos_los_medios_sin_desfase`, como antes del plan (antes: 198
    pasaban; las 3 nuevas son las de las herramientas).
  - `cargo test -p desert-tiger-app`: 121 pasan.
  - `cargo clippy -p desert-tiger-core --all-targets`: sin advertencias en el
    código del plan (queda una anterior en `modelo.rs`). `cargo fmt` aplicado.
- Desviaciones respecto del plan:
  - `muro_con_aberturas` y `puerta` no se implementaron: las recetas actuales
    numeran sus conexiones a mano, así que no las usan, y el contrato 15 (4.4)
    pide agregar cada herramienta con la primera receta que la use. Se sumó
    `poner`, para escribir una sola celda.
  - `Plano` lleva un segundo campo transitorio, `conocidos`, para que la regla
    de qué conoce el grupo al empezar salga de la receta y no del armado.
  - La casilla del botín pasó a la cadena: `construir` recibe el objeto y
    `colocar_botin` lo pone en el punto `Honor`.
  - La prueba de huellas suma tamaños de defensa (0, 1 y 3) a las 16 semillas.
  - Al limpiar la casilla de una ficha, la colocación solo toca columnas que
    no se pueden pisar; así respeta la escalera de DosAlturas, que ahora se
    dibuja antes de colocar.
- Trabajo posterior: [PLAN-2026-060](../generacion-de-escenarios.md), tipo y semilla del lugar.
