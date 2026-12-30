# Plan: combate en capas, etapa 2 — perspectivas en lugar de copias

| Campo | Valor |
|---|---|
| ID | PLAN-2026-086 |
| Estado | Completado |
| Creado | 2026-12-16 |
| Actualizado | 2026-12-16 |

## Resultado buscado

Las mentes consultan el mundo a través de una perspectiva, sin clonar el
encuentro ni reescribir sus casillas. Se retiran `escena_conocida_por` y
`ContextoNavegacion`. El juego no cambia: huellas idénticas a la referencia.

## Referencias

- Contrato: [16, secciones 2.2 y 4.3](../../tecnica/acciones/16-combate-refactor-en-capas.md),
  puntos de control (9) y presupuestos (8.4).
- Plan anterior: PLAN-2026-085 (etapa 1).

## Pasos

1. [x] `TablaElementos`: obstáculos y puertas por casilla para cualquier lista
       de elementos (la real o la recordada). El índice del mundo la usa.
2. [x] Memoria densa del terreno: `memoria_terreno` pasa a un vector por
       casilla; `recordar_espacios` recorre las cajas de los espacios pedidos
       en lugar de todo el mapa.
3. [x] `Perspectiva` (`mundo::perspectiva`), que implementa `Terreno`. Grupo:
       memoria, columnas de umbral (bits) y elementos recordados. Lugar y
       real: el mundo real.
4. [x] Equivalencia de la perspectiva contra la copia, en todas las casillas y
       para cada ficha, en los 30 escenarios de desarrollo.
5. [x] Consumidores pasados a la perspectiva: rutas físicas y sigilosas,
       `Evaluador::nuevo`, `MapaPeligro` (ahora `MapaPeligro<'a>`) y los pasos
       a la meta del plan de sigilo.
6. [x] `escena_conocida_por`, `ContextoNavegacion` y la equivalencia temporal
       de la perspectiva, retirados.
7. [x] Huellas idénticas.

## Resultado de la implementación

Hecho el 2026-12-16.

- Las fichas de la perspectiva son una copia de las del encuentro (hasta 32),
  con las desconocidas marcadas como salidas: exactamente lo que veían los
  consumidores en la copia. El contrato proponía una máscara de bits; la
  copia es igual de barata y no obliga a revisar cada consumidor.
- La vista del grupo se arma en cada `perspectiva_de` (de 0,1 a 0,5 ms). Se
  guarda en caché con la pizarra (etapa 3), junto con `ClaseMente`.
- Solo el terreno de la memoria quedó denso. Los elementos recordados y los
  espacios descubiertos siguen como estaban: no aparecen en la medición.
- Durante la migración, las huellas detectaron una diferencia: en las rutas
  sigilosas, las fichas bloqueadas se seguían leyendo del encuentro real. Se
  corrigió.
- Dos pruebas del core se ajustaron. Una cambia las conexiones a mano y ahora
  avisa con `estructura_cambiada()`. Otra calcula los vecinos antes de mover
  las fichas, porque el mapa de peligro ahora toma prestado el encuentro.
- **Sigue postergado: el grafo de pasos (4.2).** El presupuesto 2 se cumple
  sin él. Se hace en la etapa 3, donde la pizarra lo guarda por mente.

Medición (`--release`, semilla 7, 40 pulsos; media por pulso):

| Escenario | Generación | Pulso medio | Máximo | Etapa 1 (media / máximo) |
|---|---|---|---|---|
| Calles, barrio ordenado, sin agua | 165-179 ms | 35 ms | 75-82 ms | 76 / 155-181 ms |
| Calles, barrio viejo, río y mar, puerto | 61 ms | 27 ms | 34-37 ms | 60 / 118 ms |
| Palacio, barrio ordenado, puerto | 74 ms | 20 ms | 26-27 ms | 42 / 54 ms |
| Gran puerto, blanco en la aduana | 104-109 ms | 7 ms | 12-14 ms | 23 / 47 ms |
| Descampado | 15 ms | 14 ms | 65 ms | 23 / 109 ms |

Presupuesto 2 (≤ 45 ms, máximo ≤ 90 ms): cumplido. Lo que más cuesta ahora:
`Evaluador::nuevo` (de 2 a 2,5 veces por pulso), `prever_vigilancia` (hasta
18 ms por pulso en el barrio viejo) y `MapaPeligro::calcular` (cerca de 38 ms
cada vez en las Calles). Todo eso es para la pizarra de la etapa 3.

Pruebas: las mismas 7 del core y 1 de la app que ya fallaban antes del
refactor; ninguna nueva.
