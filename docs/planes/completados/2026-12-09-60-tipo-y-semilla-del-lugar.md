# Plan: tipo de escenario y semilla del lugar

| Campo | Valor |
|---|---|
| ID | PLAN-2026-060 |
| Estado | Completado |
| Creado | 2026-12-09 |
| Actualizado | 2026-12-09 |

## Resultado buscado

El escenario de un ataque deja de elegirse por objetivo: se deduce del lugar y
de la misión (`TipoEscenario`), y su forma sale de una semilla propia del
lugar, así que el mismo lugar se ve igual durante toda la partida. Es la etapa
2 de la [hoja de ruta](../generacion-de-escenarios.md).

Para el jugador:

- Zarabad pasa a ser un palacio, como Nuris.
- Los descampados tienen su propia receta.
- Gorun pelea en la playa de la Costa Ámbar, sin sus eventos.
- Los textos de presentación hablan del tipo de lugar.

## Referencias

- [Contrato 15](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md):
  - [4.1, misión y situación](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md#41-misión-y-situación)
    (solo `Mision`, `Situacion` y el responsable; `misiones_posibles` es de la
    etapa 4);
  - [4.2, tipo y ambientación](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md#42-tipo-y-ambientación);
  - [4.3, semillas](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md#43-semillas);
  - [4.5, recetas y tabla de correspondencia](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md#45-recetas);
  - [4.9, `generar`](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md#49-encuentrogenerar),
    con la lista transitoria de defensores;
  - [4.10 a 4.12, encuentro, app y terminal](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md#410-cambios-en-encuentro);
  - [5.1, vocabulario](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md#51-vocabulario-reconocido);
  - [8.3, escenarios fijos de prueba](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md#83-regresión-del-combate).
- [Diseño](../../diseno/encuentros-generacion-de-escenarios.md), secciones 3.2,
  3.3 y 4.1 (descampado).
- Plan anterior: [PLAN-2026-059](../completados/2026-12-09-59-separar-receta-del-encuentro.md).

## Alcance

### Incluido

- Core: `Mision`, `Situacion`, responsable, `Terreno`, `Asentamiento`,
  `TipoEscenario` (con `codigo()`), `Ambiente`, `deducir_tipo`,
  `ambientacion`, `vocabulario.rs`, `AzarDerivado`, `mezclar`, `huella`.
- Core: `Encuentro::generar(mundo, situacion, semilla_lugar, defensores, azar)`.
  Desaparecen `Escenario`, `nuevo`, `nuevo_con_escenario`, `nuevo_rescate` y
  `nuevo_recuperacion`; `Encuentro` pasa a tener `tipo`.
- Core: la receta nueva del descampado y la herramienta `dispersar`.
- Core: `RecetaLegado` como identificador de las recetas actuales, la tabla
  de correspondencia de 4.5 y los puestos de guardia de cada receta actual
  (salen de `Encuentro` y quedan junto a su receta hasta la etapa 3).
- Core, pruebas: `encuentro_fijo(receta, …)` para las pruebas que necesitan
  una receta exacta; la prueba de huellas pasa a usarlo con los mismos
  valores.
- App: `Partida` guarda su semilla; semilla del lugar con su clave;
  `crear_ataque_local` arma la `Situacion` y llama a `generar`; textos de
  presentación por terreno y asentamiento; `VistaEncuentro.tipo`; registro de
  combate.
- Contenido: `encounters.ron` pierde el campo `escenario`. Los eventos de
  Gorun pasan a `content/demos/gorun/`.
- Terminal: la etiqueta del escenario sale del tipo.

### No incluido

- El análisis de vigilancia, la regla de qué conoce el grupo al empezar y el
  fin de las referencias viejas (etapa 3).
- `misiones_posibles`, la deducción de participantes, `GuardiaDe`, `guerrero`
  y el borrado de `encounters.ron` (etapa 4).
- Las demás recetas nuevas (etapa 5).

## Precondiciones

- PLAN-2026-059 completado y comiteado.
- El árbol de trabajo está limpio, salvo `durdraw.log` y `zahrim.dur`, que no
  se tocan.

## Pasos

1. [x] **Semillas.** En `azar.rs`: `AzarDerivado` (SplitMix64, elección
   uniforme por rechazo), `mezclar` y `huella` (FNV-1a de 64 bits), con
   pruebas de valores fijos.
2. [x] **Misión, vocabulario y tipo.** `generacion/mision.rs` (`Mision`,
   `Situacion`, `responsable`), `generacion/vocabulario.rs` y
   `generacion/tipo.rs` (tablas de 4.2 como filas, `codigo()` explícito,
   `ambientacion`). Pruebas: una por fila de cada tabla, con mundos mínimos,
   y una característica no reconocida.
3. [x] **Recetas por tipo.** `RecetaLegado` y la tabla de 4.5 en
   `recetas/mod.rs`, con `construir(tipo, ambiente, azar)`. Los puestos de
   `puestos_de_guardia` pasan a `legado.rs` como función de la receta. La
   colocación transitoria recibe la receta en vez del escenario.
4. [x] **Descampado.** `Plano::dispersar` y `recetas/descampado.rs`: 31 × 17
   (para que la colocación transitoria siga sirviendo), suelo abierto, la
   entrada al oeste y el lugar de honor al este, rocas sueltas con más
   densidad si el lugar es `rocoso`, sin tocar la franja de entrada ni las
   casillas de la colocación. Dos espacios, conexión entre ellos y salida
   como en las recetas actuales.
5. [x] **`generar`.** Valida la misión (sección 7 del contrato), deduce tipo y
   ambientación, crea el `AzarDerivado` con `mezclar(semilla_lugar,
   codigo)`, y en cada intento construye, coloca, arma, valida y aposta los
   puestos de la receta. El sorteo de `prioridad` usa el azar del ataque. El
   jefe es el responsable, si está entre los defensores o es el blanco.
   `Encuentro.escenario` pasa a `tipo`.
6. [x] **Pruebas del core.** `encuentro_fijo` reemplaza a los constructores en
   las pruebas. La prueba de huellas lo usa y conserva sus valores. Pruebas
   nuevas: mismo lugar y semilla dan el mismo plano aunque cambie el azar del
   ataque; el descampado se genera con 64 semillas, con 0, 1 y 3 defensores.
7. [x] **App.** `Partida.semilla` (`con_azar` la recibe); semilla del lugar con
   la clave del catálogo; `crear_ataque_local` con `Situacion` y la lista de
   defensores de `encounters.ron`; `EscenarioConfigurado` y el campo
   `escenario` desaparecen; textos por terreno y asentamiento; `VistaEncuentro`
   y el registro de combate muestran el tipo; se reexportan `TipoEscenario`,
   `Terreno` y `Asentamiento`.
8. [x] **Contenido y Gorun.** Sacar `escenario` de `encounters.ron`. Mover los
   eventos de Gorun a `content/demos/gorun/events/encuentros/`, con un README
   que explica por qué están aplazados, y adaptar las pruebas que los usaban.
9. [x] **Terminal.** Etiqueta por tipo (4.12) y pruebas que dependían del
   escenario configurado.
10. [x] **Pruebas de la app (8.4 del contrato, lo que aplica a esta etapa).**
    Nuris y Zarabad dan Calles + Palacio; Lomas de Anir da Ladera +
    Campamento; la Marisma Verde da Pantano; el vado de Tamrut da Ribera con
    `AguasSomeras`; la misma partida y el mismo lugar dan el mismo terreno en
    dos ataques seguidos.
11. [x] **Documentación.** Contrato 15 con lo que haya cambiado; hoja de ruta
    con el estado; resultado de este plan.

## Verificación

- [x] La prueba de huellas pasa con los valores de PLAN-2026-059.
- [x] `cargo test -p desert-tiger-core`, `-p desert-tiger-app` y
      `-p desert-tiger-terminal`: todo pasa salvo
      `recorrer_todos_los_medios_sin_desfase`, que ya fallaba (ver el
      resultado: hay otras fallas previas).
- [x] `cargo clippy --all-targets` sin advertencias nuevas y `cargo fmt`
      aplicado.
- [x] Barrido de escenarios (prueba ignorada) con todos los tipos que tienen
      receta, comparado con el de la etapa anterior (hecho con los barridos
      de las etapas 3 y 4).
- [x] Prueba manual del usuario (probada por el usuario el 2026-12-09 hasta donde da el reparto actual; no encontró problemas salvo el rescate de una esclava (Rima), corregido en PLAN-2026-062): atacar a Zahrim (palacio), a Kazir
      (campamento) y a Gorun (playa, sin eventos); atacar dos veces el mismo
      lugar y ver el mismo terreno.
- [x] Se cumplieron los controles y la definición de terminado de
      [la metodología](../../metodologia-desarrollo.md).

## Riesgos y decisiones operativas

- **«Gente propia» sin `GuardiaDe`.** La relación llega en la etapa 4; hasta
  entonces la regla de asentamiento solo encuentra `Sirviente`. Con el
  contenido actual da el mismo resultado: la banda de Kazir es hoy
  `Sirviente` de Kazir.
- **Cambio de los desenlaces en Zarabad.** Pasar de DosAlturas a palacio
  cambia el combate de Zahrim. Es el cambio buscado; el barrido lo muestra.
- **Pruebas atadas a un escenario.** Muchas pruebas del core y de la terminal
  eligen un escenario exacto; pasan a `encuentro_fijo` o a cambiar el lugar
  del grupo, sin cambiar lo que prueban.
- **Formato.** Después de `cargo fmt`, restaurar
  `crates/desert-tiger-app/src/contenido.rs` si el plan no lo tocó.

Esta sección no puede crear reglas de juego ni decisiones técnicas. Si durante
la ejecución aparece una, se actualiza y aprueba primero su documento canónico;
el plan solo registra el enlace y el efecto sobre el trabajo.

## Resultado de la implementación

- Fecha de finalización: 2026-12-09.
- Resultado: el escenario se deduce del lugar y la misión (`TipoEscenario`,
  tablas de 4.2), con una semilla por lugar que sale de la semilla de la
  partida y la clave del lugar. Zarabad da Calles + Palacio, Lomas de Anir
  Ladera + Campamento, la Costa Ámbar Costa, la Marisma Verde Pantano y el
  vado de Tamrut Ribera. El descampado tiene su receta (31 × 17, rocas
  sueltas con `dispersar`). `Escenario` y los constructores viejos
  desaparecieron; `encounters.ron` ya no elige escenario. Los eventos de Gorun
  están en `content/demos/gorun/`.
- Verificaciones ejecutadas:
  - `cargo test -p desert-tiger-core`: 212 pasan; falla
    `recorrer_todos_los_medios_sin_desfase`, que ya fallaba.
  - `cargo test -p desert-tiger-app`: 121 pasan; falla
    `la_sangre_vuela_en_el_impacto_y_queda_en_el_piso`. Es un error previo: en
    el código de PLAN-2026-059 la misma prueba falla con las semillas 4 y 5.
    Hay un cuadro de impacto que muestra la ficha ya movida. Queda sin
    corregir, a decisión del usuario.
  - `cargo test -p desert-tiger-terminal`: 141 pasan; fallan 39, exactamente
    las mismas que fallaban antes del plan (arte, música, campamento y
    render, ajenas a los encuentros).
  - La prueba de huellas pasa: las recetas actuales salen idénticas.
  - `cargo clippy --all-targets`: sin advertencias nuevas. `cargo fmt`
    aplicado.
- Desviaciones respecto del plan:
  - `Situacion` se llama `SituacionMision` (choca con la situación de los
    planes de combate). Contrato 15, 4.1.
  - `encuentro_fijo` es `Encuentro::fijo` con ayudantes por misión
    (`fijo_matar`, `fijo_rescate`, `fijo_robo`). Contrato 15, 8.3.
  - No existía un barrido de escenarios entre tipos para comparar; en su
    lugar quedan la prueba de huellas, la del descampado con 64 semillas y
    tres cantidades de defensores, y la prueba manual.
  - Pruebas de la terminal y de la app que dependían de un escenario
    configurado ahora consiguen el tipo con el contenido: la de integración
    hace que Miraz gobierne una Costa Ámbar `civilizado` para tener palacio;
    las de Gorun copian la demo y cambian las referencias por casillas de la
    costa. La prueba de rescate de la terminal dejó de mirar la escalera y la
    plataforma de DosAlturas; vuelven con la galería del palacio en la
    etapa 5.
- Trabajo posterior: [PLAN-2026-061](../generacion-de-escenarios.md), vigilancia sacada del terreno.
