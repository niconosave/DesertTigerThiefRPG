# Plan: combate en capas, etapa 3 — pizarra, grafo de pasos y tablas densas

| Campo | Valor |
|---|---|
| ID | PLAN-2026-087 |
| Estado | Completado |
| Creado | 2026-12-16 |
| Actualizado | 2026-12-16 |

## Resultado buscado

Lo que se repite pulso tras pulso se calcula una vez y se reusa mientras vale.
El evaluador y el mapa de peligro dejan de usar `BTreeMap` por casilla. El
juego no cambia: huellas idénticas a la referencia, con y sin
`verificar_pizarra`.

## Referencias

- Contrato: [16, secciones 4.2 y 4.4](../../tecnica/acciones/16-combate-refactor-en-capas.md),
  puntos de control (9) y presupuestos (8.4).
- Plan anterior: PLAN-2026-086 (etapa 2).

## Decisión tomada al medir

Antes de armar la pizarra se midió cuántas construcciones de
`Evaluador::nuevo` y `MapaPeligro::calcular` se repiten con el mismo estado
dentro de un pulso: ninguna en las Calles y 0,4 por pulso en el Descampado.
Guardar evaluadores, mapas de peligro y rutas por estado, como proponía el
contrato, casi no ahorraría: entre una construcción y la siguiente se movió
alguien.

Lo que sí se repite es la parte que depende solo del terreno que conoce cada
mente: qué casillas son transitables y cuáles son sus vecinas. No cambia
cuando se mueven las fichas. La pizarra guarda eso.

## Pasos

1. [x] `GrafoPasos` (`mundo::grafo`): por cada casilla con suelo, sus pasos
       en el orden de `vecinos`, con si son caminables y si ponen en contacto;
       y las transitables. Se arma con las reglas de `mundo::terreno`.
2. [x] `Pizarra` en `Derivados`, con dos entradas:
       - el grafo real (clave: `revision_geometria`, que sube con cada
         cambio de puerta);
       - la vista y el grafo del grupo (clave: `revision_geometria`, cantidad
         de espacios descubiertos y `version_memoria`, un contador nuevo que
         sube solo cuando la memoria cambia de verdad).

       Los cambios de estructura (`estructura_cambiada`, que ahora también
       llaman los comandos que tocan `celdas`) vacían la pizarra.
3. [x] La perspectiva y los envoltorios del encuentro (`vecinos`,
       `vecinos_caminables`, `transitable`) leen del grafo; las casillas sin
       suelo caen en las reglas.
4. [x] Feature `verificar_pizarra` (core y app): en cada acierto recalcula y
       compara, una vez por entrada y por pulso. Hacerlo en cada acierto sería
       recalcular miles de veces por pulso.
5. [x] `Evaluador`: el índice de posiciones pasa a una tabla densa por casilla.
6. [x] `MapaPeligro`: las llegadas de cada fuente (`Tiempos`) y las casillas
       anotadas pasan a tablas densas. Se recorren en el orden de `Posicion`,
       como antes. La inundación consulta `transitable` y la primera ficha de
       la columna, que es lo que mira `puede_ocupar`.
7. [x] `medicion_pulsos` también mide `peligro_visible`, fuera del tiempo del
       pulso.
8. [x] Huellas idénticas, con y sin `verificar_pizarra`.
9. [x] Prueba jugable del usuario (2026-12-16): Calles ordenadas y viejas, campamento, fuerte, costa, ribera y pantano, con el combate a 3 y a 10 veces la velocidad; todo fluido.

## Resultado de la implementación

Hecho el 2026-12-16.

Diferencias con el contrato:

- La pizarra tiene solo las entradas que la medición justifica: el grafo real
  y la vista y el grafo del grupo. No guarda evaluadores, mapas de peligro,
  rutas ni vigilancia. `Mapas` (caché de una decisión) queda como estaba.
- `Revisiones` y `ClaseMente` no hicieron falta: las claves usan la revisión
  de puertas, que ya existía, y el contador nuevo de la memoria.
- Las fichas de la perspectiva siguen siendo una copia (ver PLAN-2026-086).

Medición (`--release`, semilla 7, 40 pulsos; media por pulso):

| Escenario | Generación | Pulso medio | Máximo | `peligro_visible` | Etapa 2 (media / máximo) |
|---|---|---|---|---|---|
| Calles, barrio ordenado, sin agua | 97 ms | 12 ms | 26 ms | 0,6 ms | 35 / 75-82 ms |
| Calles, barrio viejo, río y mar, puerto | 51 ms | 20 ms | 26 ms | 0,3 ms | 27 / 34-37 ms |
| Palacio, barrio ordenado, puerto | 36 ms | 17 ms | 32 ms | 0,4 ms | 20 / 26-27 ms |
| Gran puerto, blanco en la aduana | 78 ms | 5 ms | 12 ms | 0,2 ms | 7 / 12-14 ms |
| Descampado | 7 ms | 6 ms | 18 ms | 0,6 ms | 14 / 65 ms |

Presupuesto 3 (≤ 25 ms, máximo ≤ 50 ms, `peligro_visible` ≤ 5 ms): cumplido.
Lo que más cuesta ahora es `prever_vigilancia`: 17 ms por pulso en el barrio
viejo y 12 ms en el Palacio, casi todo el pulso. Es el próximo blanco
(presupuesto 5: ≤ 10 ms).

Pruebas: las mismas 7 del core y 1 de la app que ya fallaban antes del
refactor; ninguna nueva. El core pasa igual con `verificar_pizarra`.
