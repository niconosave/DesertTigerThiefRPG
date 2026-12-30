# Plan: combate en capas, etapa 4 — el pulso en fases y las acciones en piezas

| Campo | Valor |
|---|---|
| ID | PLAN-2026-088 |
| Estado | Completado |
| Creado | 2026-12-16 |
| Actualizado | 2026-12-16 |

## Resultado buscado

`resolver` deja de ser una función de 400 líneas: un orquestador llama a las
fases en el mismo orden que antes, y cada acción vive en su propio módulo de
reglas. Sumar una acción nueva (saltar, trepar, nadar, disparar) es sumar una
pieza. El juego no cambia: huellas idénticas, con el azar consumido en el
mismo orden.

## Referencias

- Contrato: [16, sección 4.5](../../tecnica/acciones/16-combate-refactor-en-capas.md).
- Plan anterior: PLAN-2026-087 (etapa 3).

## Pasos

1. [x] `pulso.rs`: el orquestador y las fases de apertura, registro de lo
       propuesto, percepción y conclusión.
2. [x] `reglas/mod.rs`: validación de intentos (fase 4) y fase de
       interacciones (6), que llama a las piezas actor por actor en el orden
       de `prioridad`.
3. [x] Una pieza por acción: `reglas/abrir.rs`, `recoger.rs` (tomar el botín
       y cargar a un caído), `liberar.rs` y `soltar.rs`.
4. [x] `reglas/golpear.rs`: la fase de golpes y `resolver_golpes`.
5. [x] `reglas/mover.rs`: la fase de movimiento (huir, salir y pasos),
       `repartir_destinos`, `movimientos_permitidos`, y el arrastre de los
       cargados y del botín.
6. [x] Huellas idénticas.

## Resultado de la implementación

Hecho el 2026-12-16. El cuerpo de `resolver` se cortó con un script por sus
propias marcas, sin reescribir a mano.

Fases de `resolver`, en orden: apertura, planes, decisión, validación (y
registro de lo propuesto), golpes, interacciones, movimiento, cierre físico
(puertas que se cierran, cargados y botín), percepción y conclusión.

Diferencias con el contrato:

- `Revisiones::estado` no se agregó: la pizarra de la etapa 3 no guarda nada
  que dependa del estado de las fichas (PLAN-2026-087).
- `cerrar_puertas_del_pulso` sigue en `puertas.rs`, junto con el resto de las
  puertas. Las rutas sigilosas y la percepción quedan donde estaban:
  pertenecen a la dirección y a las mentes, no a las reglas.
- `ClasePaso` por acción llega con el costo de cada paso, en la etapa 5.

Medición (`--release`, semilla 7, 40 pulsos; media / máximo): Calles
ordenadas, 12 / 26 ms; barrio viejo, 20 / 24 ms; Palacio, 17 / 23 ms; Gran
puerto, 5 / 10 ms; Descampado, 5 / 16 ms. Igual que la etapa 3 (presupuesto
4: dentro del 5 %).

Pruebas: las mismas 7 del core y 1 de la app que ya fallaban antes del
refactor; ninguna nueva.
