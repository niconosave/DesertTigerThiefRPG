# Plan: retiro de los escenarios viejos

| Campo | Valor |
|---|---|
| ID | PLAN-2026-066 |
| Estado | Completado |
| Creado | 2026-12-12 |
| Actualizado | 2026-12-12 |

## Resultado buscado

Las ocho recetas viejas, de coordenadas fijas, salen del código. Es el plan 5d
de la [hoja de ruta](../generacion-de-escenarios.md). Para el jugador no
cambia nada: ningún lugar las usaba desde el PLAN-2026-065.

## Referencias

- [Contrato 15, 4.5 y 8.3](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md#83-regresión-del-combate).
- Plan anterior: [PLAN-2026-065](./2026-12-12-65-bosque-costa-ribera-pantano.md).

## Alcance

### Incluido

- Guardar `legado.rs` y un dibujo de cada mapa en
  [`docs/referencia/escenarios-viejos/`](../../referencia/escenarios-viejos/README.md).
- Borrar `legado.rs` y `RecetaLegado`.
- Pasar las pruebas a mapas fijos de prueba.

### No incluido

- Quitar los nombres que se exponen a Lua (`referencias` del plano): las
  recetas nuevas también los dejan.

## Pasos

1. [x] Copia de referencia: `legado.rs` y la planta de los ocho mapas.
2. [x] Mapas de prueba en texto (`recetas/prueba.rs`, solo para las pruebas)
   con las mismas coordenadas: recinto, campamento, palacio y dos alturas.
3. [x] Las pruebas cambian la llamada; las que recorrían todas las recetas
   viejas usan las nuevas o los mapas de prueba.
4. [x] Se borra `legado.rs`.
5. [x] Contrato 15 (8.3) y hoja de ruta.

## Verificación

- [x] `cargo test` en el core y la app sin fallas nuevas.
- [x] `cargo clippy` sin advertencias nuevas.
- [x] Sin prueba jugable: el juego no cambia.

## Riesgos y decisiones operativas

- El usuario decidió (2026-12-12) que las pruebas no dibujen cada una su
  plano: se usan unos pocos mapas con nombre dibujados en texto, y se borran
  las pruebas que no son críticas y costaría mucho adaptar. Quedó en el
  contrato 15, 8.3.

## Resultado de la implementación

Completado el 2026-12-12.

- `MapaPrueba` tiene cuatro mapas. El campamento recibe las filas de sus dos
  pasos, que antes salían al azar: por defecto 3 y 12, y una prueba del
  combate usa 4 y 11, que eran los de su semilla.
- `Receta::Prueba(MapaPrueba)` y `Receta::tipo` existen solo en las pruebas;
  `fijo_matar`, `fijo_rescate` y `fijo_robo` reciben cualquier `Receta`.
- Pruebas borradas: `huellas_de_las_recetas_actuales` (la huella de las
  recetas de la etapa 1) y la de la emboscada en el bosque viejo, que en
  otro mapa no da la misma situación.
- Las pruebas de límites y bordes de la generación local quedan con los mapas
  de prueba: las recetas nuevas ya tienen su prueba con muchas semillas.
- Fallas que no son del plan: las mismas que el 065.
