# Plan: combate en capas, etapa 0 — herramientas de medición y huellas

| Campo | Valor |
|---|---|
| ID | PLAN-2026-084 |
| Estado | Pendiente del visto bueno del usuario |
| Creado | 2026-12-16 |
| Actualizado | 2026-12-16 |

## Resultado buscado

La rama `refactor/combate` tiene con qué medir y con qué comprobar que el
refactor no cambia el juego, antes de tocar el motor:

- el tiempo de generación y de cada pulso, con la gente real de la misión,
  desglosado por fase;
- una huella por pulso y una referencia grabada con el motor de hoy, contra la
  que se comparan las etapas 1 a 4;
- un registro de las esperas del grupo en el sigilo, para comprobar la
  hipótesis de las esperas largas.

El juego no cambia.

## Referencias

- Contrato: [16, sección 4.8](../../tecnica/acciones/16-combate-refactor-en-capas.md#48-herramientas-de-verificación),
  secciones 8.4 (presupuestos) y 9 (puntos de control).
- Diseño: [combate en capas, secciones 11 y 12](../../diseno/combate-refactor-en-capas.md).

## Alcance

### Incluido

- La feature `perfil` del core: medir por etiqueta, contar e informar; sin
  costo si está apagada.
- Etiquetas de `perfil` en las fases del pulso y en las consultas caras de
  2.1 a 2.3 del contrato.
- `huella_pulso`, en el core.
- La prueba `medicion_pulsos` de la app (`#[ignore]`), con `ESCENARIOS`,
  `PULSOS` y `SEMILLA`.
- La prueba `huellas_combate` de la app (`#[ignore]`): graba la referencia si no
  existe y, si existe, compara pulso a pulso e informa el primer pulso distinto.
- La referencia en `crates/desert-tiger-app/tests/datos/huellas-combate.txt`.
- El diagnóstico de esperas: por espera del grupo, cuántos pulsos duró y cómo
  terminó.
- La medición de la línea base, anotada en este plan.

### No incluido

- Cualquier cambio en el motor o en las decisiones (etapas 1 en adelante).
- La parte del diagnóstico que usa el calendario de vigilancia (etapa 5).

## Precondiciones

- Diseño y contrato 16 en la rama (`ba20df8`).
- Visto bueno del usuario a este plan.

## Pasos

1. [ ] Feature `perfil` en `desert-tiger-core`: guarda de tiempo, contador e
       informe, todo en un módulo propio.
2. [ ] Etiquetas en las fases de `resolver` y en `escena_conocida_por`,
       `Evaluador::nuevo`, `MapaPeligro::calcular`, `mapa_rutas*`,
       `prever_vigilancia`, `recordar_terreno` y las consultas de 2.1.
3. [ ] `huella_pulso`, como la define 4.8.
4. [ ] `medicion_pulsos` en la app.
5. [ ] `huellas_combate` en la app, y grabar la referencia: cuatro escenarios
       pesados, el Descampado y los de desarrollo, 3 semillas, 60 pulsos o
       hasta el desenlace. Si tarda demasiado, se reduce a los pesados y el
       Descampado, y se anota.
6. [ ] Diagnóstico de esperas, informado por `medicion_pulsos`.
7. [ ] Correr dos veces `huellas_combate`: la segunda tiene que coincidir
       (determinismo).
8. [ ] Medir la línea base y anotarla en «Resultado de la implementación».

## Verificación

- [ ] `cargo test --release` pasa en el core y en la app, con y sin `perfil`.
- [ ] `huellas_combate` coincide consigo misma en una segunda corrida.
- [ ] La línea base medida está dentro de lo que dice el contrato (2.1), o se
      explica la diferencia.
- [ ] Se rearman los binarios de release y debug.
- [ ] Se cumplieron los controles y la definición de terminado de
      `docs/metodologia-desarrollo.md`.

## Riesgos y decisiones operativas

- Grabar la referencia puede tardar varios minutos con el motor de hoy: se
  corre en segundo plano.
- Si `Debug` de algún tipo de la huella no es estable entre corridas, se
  excluye ese campo y se anota.
- Revisión externa: el usuario decidió empezar sin esperarla. Esta etapa no
  toca el motor, así que no compromete nada si la revisión pide cambios.

## Resultado de la implementación

> Completar antes de mover a `completados/`.
