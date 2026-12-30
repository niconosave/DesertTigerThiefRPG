# Plan: combate en capas, etapa 1 — el mundo con índice

| Campo | Valor |
|---|---|
| ID | PLAN-2026-085 |
| Estado | Completado |
| Creado | 2026-12-16 |
| Actualizado | 2026-12-16 |

## Resultado buscado

Las consultas del mundo dejan de recorrer listas: un índice por casilla
responde qué espacio, obstáculo, puertas y conexiones hay en cada una. Las
reglas de movimiento pasan a ser funciones genéricas sobre el trait `Terreno`.
El juego no cambia: huellas idénticas a la referencia de la etapa 0.

## Referencias

- Contrato: [16, secciones 4.1 y 4.2](../../tecnica/acciones/16-combate-refactor-en-capas.md),
  puntos de control (9) y presupuestos (8.4).
- Plan anterior: PLAN-2026-084 (etapa 0).

## Pasos

1. [x] Módulo `encuentros::mundo`: `Casilla`, `Dimensiones`, `Csr`.
2. [x] `IndiceMundo` (espacio, obstáculo, puertas y conexiones por casilla),
       guardado en `Derivados` dentro del encuentro, que no cuenta para la
       igualdad ni para `Debug`.
3. [x] `espacio_en`, `obstaculo_en`, `puerta_cerrada_en` y el bucle de
       conexiones de `vecinos` leen el índice. Las versiones por lista quedan
       para posiciones fuera del tablero y para la equivalencia.
4. [x] Trait `Terreno` y reglas genéricas en `mundo::terreno`, con el búfer
       fijo `Vecinos`. Los métodos de `Encuentro` quedan como envoltorios.
5. [x] Equivalencia del índice (`equivalencia_del_indice`, app, `#[ignore]`):
       los 30 escenarios de desarrollo, al generar y cada 5 pulsos.
6. [x] Huellas idénticas a la referencia.

## Resultado de la implementación

Hecho el 2026-12-16.

- El índice se arma en la primera consulta y se descarta con
  `estructura_cambiada()` cuando cambian elementos, espacios o conexiones. Hoy
  eso solo pasa en `escena_conocida_por`, que reescribe los elementos con los
  recordados y arma su propio índice. Los comandos solo cambian `celdas` y
  posiciones, que el índice no guarda. Seis pruebas del core que modifican el
  escenario a mano llaman a `estructura_cambiada()`.
- `Terreno` se implementa sobre `Encuentro`; `MundoReal` llega con las
  perspectivas (etapa 2).
- **Postergado: el grafo de pasos real (4.2).** Casi todas las búsquedas
  corren sobre las copias de `escena_conocida_por`, cuyo terreno difiere del
  real: un grafo del mundo real casi no se usaría, y armarlo por copia (de 3 a
  8 por pulso) costaría más de lo que ahorra. Se hace en la etapa 2, cuando
  las copias se reemplazan por perspectivas.
- `escena_conocida_por` arma un índice por copia: de 0,3 a 0,4 ms por pulso.

Medición (`--release`, semilla 7, 40 pulsos; media por pulso):

| Escenario | Generación | Pulso medio | Máximo | Etapa 0 (media / máximo / generación) |
|---|---|---|---|---|
| Calles, barrio ordenado, sin agua | 185 ms | 76 ms | 155-181 ms | 246 / 562 / 840 ms |
| Calles, barrio viejo, río y mar, puerto | 100 ms | 60 ms | 118 ms | — |
| Palacio, barrio ordenado, puerto | 88 ms | 42 ms | 54 ms | 63 / 75 / 299 ms |
| Gran puerto, blanco en la aduana | 110 ms | 23 ms | 47 ms | 34 / 51 / 262 ms |
| Descampado | 15 ms | 23 ms | 109 ms | 27 / 132 / 17 ms |

Presupuesto 1 (≤ 90 ms, máximo ≤ 180 ms, generación ≤ 300 ms): cumplido. El
máximo de las Calles queda en el borde (155 a 181 ms según la corrida).

Pruebas: las mismas 7 del core y 1 de la app que ya fallaban antes del
refactor siguen fallando; ninguna nueva.
