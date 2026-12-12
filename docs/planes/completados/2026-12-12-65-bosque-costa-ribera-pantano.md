# Plan: bosque, costa, ribera y pantano

| Campo | Valor |
|---|---|
| ID | PLAN-2026-065 |
| Estado | Completado |
| Creado | 2026-12-12 |
| Actualizado | 2026-12-12 |

## Resultado buscado

Cada terreno tiene su receta: bosque, costa, ribera y pantano. El
campamento se puede armar sobre cualquier terreno que no sea calles, con la
barrera que corresponde: barranco, agua, maleza o empalizada. Es el plan 5c
de la [hoja de ruta](../generacion-de-escenarios.md). Con esto, ningún lugar
del juego usa las recetas viejas.

## Referencias

- [Diseño, 4.1 y 4.2](../../diseno/encuentros-generacion-de-escenarios.md#41-terrenos).
- [Contrato 15, 4.5, «Plan 065»](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md#45-recetas).
- Plan anterior: [PLAN-2026-064](./2026-12-12-64-ladera-y-campamento.md).

## Alcance

### Incluido

- El fondo común (`recetas/fondo.rs`), que la ladera pasa a usar.
- Las recetas del bosque, la costa, la ribera y el pantano.
- El campamento sobre cualquier terreno, con su barrera.
- `Receta::de` sin filas legadas.

### No incluido

- Agua que se nada o se vadea con reglas propias: el agua es un hueco,
  como el puerto de las calles.
- Revisar la IA en estos terrenos: se prueba jugando, y lo que se trabe se
  ve con el combate (decisión del usuario, 2026-12-12).
- Borrar `legado.rs` (plan 066).

## Precondiciones

- PLAN-2026-064 completado.

## Pasos

1. [x] Contrato: formas y medidas (4.5, «Plan 065»).
2. [x] Fondo común; la ladera lo usa.
3. [x] Bosque, costa, ribera y pantano.
4. [x] Campamento sobre cualquier terreno.
5. [x] `Receta::de` y pruebas básicas: cada receta se genera con muchas
   semillas, el plano es válido y sus `Punto` se alcanzan.
6. [x] Prueba jugable: el usuario cambia las características de la Costa
   Ámbar para probar cada terreno.

## Verificación

- [x] `cargo test` en el core y la app sin fallas nuevas.
- [x] `cargo clippy` sin advertencias nuevas.
- [x] Prueba jugable del usuario.
- [x] Se cumplieron los controles y la definición de terminado de
      `docs/metodologia-desarrollo.md`.

## Avance

- 2026-12-12: pasos 2 a 5 hechos. Las pruebas de generación del core pasan
  (37), con una nueva que genera los cuatro terrenos y los campamentos sobre
  bosque, costa, ribera, pantano y descampado con 24 semillas y 4 ambientes.
- La fusión con `develop` dejó duplicados que no compilaban: la variante
  `ColorRetrato::Rgb` en `contenido.rs` y su rama en `dibujo_caracteres.rs`.
  Se sacaron las copias viejas.
- Las pruebas de Gorun en `sesion/ataque.rs` usaban coordenadas fijas de la
  playa vieja: ahora buscan roca, agua y suelo libre en el plano generado.
- Falla que trae `develop`, sin tocar:
  `acampar_consulta_estado_actual_y_relaciones_sin_consumir_azar` espera que
  el cazador no tenga retrato, y `develop` le dio uno.

- 2026-12-12, tras la prueba jugable (paso 6 hecho, salió bien), se
  ajustaron árboles y rocas (diseño 4.1 y contrato 4.5):
  - La costa siembra de ninguna a 4 rocas cada cien casillas, y puede salir
    limpia.
  - La ribera tiene árboles en las orillas, como el bosque, más con
    `fertil` y casi ninguno en tierra árida.
  - `arenoso` y `desierto` cuentan como árido.
  - Un bosque `fluvial` tiene el río de la ribera, como la Senda de Tamrut.
- El agua con profundidad, pedida en la misma prueba, va en el
  [PLAN-2026-069](../pendientes/2026-12-12-69-agua-con-profundidad.md).

## Riesgos y decisiones operativas

- Las semillas de la ladera cambian al pasar al fondo común: los mismos
  lugares se ven distintos que en el plan 064.

Esta sección no puede crear reglas de juego ni decisiones técnicas. Si durante
la ejecución aparece una, se actualiza y aprueba primero su documento canónico;
el plan solo registra el enlace y el efecto sobre el trabajo.

## Resultado de la implementación

Completado el 2026-12-12.

- Cada terreno tiene su receta sobre un fondo común: bosque con claros,
  sendas y río si es `fluvial`; costa con orilla irregular, entradas de agua,
  muelle y a veces sin rocas; ribera con el río por un borde o cruzando con
  vado y árboles en las orillas; pantano de islotes unidos por franjas.
- El campamento se arma sobre cualquier terreno salvo calles, rodeado de un
  hueco con puentes o de un cerco con aberturas.
- El usuario lo probó cambiando las características de la Costa Ámbar, y le
  gustó que cada terreno se sienta distinto. Sus pedidos de esa prueba
  (árboles y rocas) se hicieron en el plan; el agua con profundidad quedó
  para el PLAN-2026-069.
- Fallas que no son del plan: `recorrer_todos_los_medios_sin_desfase` en el
  core, y en la app la del retrato del cazador que trajo `develop`.
