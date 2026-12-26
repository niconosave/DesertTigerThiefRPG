# PLAN-2026-099: Palacio de las tres travesías (robo con trepar, saltar y nadar)

| Campo | Valor |
|---|---|
| Estado | Propuesto, pendiente de implementación |
| Fecha | 2026-12-26 |
| Relacionado | [PLAN-2026-098](../completados/2026-12-24-98-nadar.md), [PLAN-2026-097](./2026-12-24-97-saltar.md), [PLAN-2026-095](./2026-12-23-95-trepar.md) |

## Objetivo

Un solo escenario jugable de robo que exija las tres acrobacias en cadena —
trepar una pared, saltar un foso y nadar un canal profundo— para llegar al
tesoro, y que además resuelva el regreso con el botín conforme a la regla de
que el tesoro no flota.

No toca las reglas de ninguna acrobacia ni el equipamiento (PLAN-2026-096,
aparte). Reusa los escenarios extra de `--combates`.

## Geometría propuesta

Receta `Vacia` con un obstáculo nuevo, `TresTravesias`, de 44 × 12, con todo
el suelo firme a la misma cota de la superficie del agua (losa en `z=2`, las
fichas se paran en `z=3`), como en el escenario `Agua`:

| Zona (x) | Qué hay | Cómo se cruza |
|---|---|---|
| 0..7 | Patio de entrada | Caminar |
| 8 | Pared continua (muro en `z=3..5`, coronamiento en pie 6) | Trepar por la cara oeste y bajar por la este |
| 9..15 | Patio este | Caminar |
| 16 | Foso de una casilla (piso abajo en `z=0`, sin escalera) | Saltar de x=15 a x=17 (distancia 2) |
| 17..23 | Patio del canal | Caminar |
| 24 | Agua somera (profundidad 1) | Vadear |
| 25..27 | Agua profunda (profundidad 3, superficie en pie 3) | Nadar |
| 28 | Agua somera (profundidad 1) | Vadear |
| 29..43 | Cámara del tesoro | Caminar; el tesoro queda en x=32 y el defensor en el honor (x=43) |

El trayecto se hace en alerta: las rutas sigilosas no usan aristas de nado en
esta entrega, así que un robo en silencio no ejercitaría el cruce.

### El regreso con el botín

El canal no puede cruzarse dos veces nadando con el tesoro. Para que el
regreso sea resoluble sin romper esa regla, sobre el canal, en las filas del
norte (`y=9..11`), va un **puente seco**: losa en `z=3` (pie 4) de x=24 a 28,
con escalera de subida en el patio oeste (x=23) y de bajada en la cámara
(x=29).

- A la ida, nadar recto (3 casillas) cuesta menos que el rodeo al puente, así
  que la ruta elegida cruza nadando.
- A la vuelta, quien lleva el botín no puede usar aristas de nado y la ruta
  pasa por el puente. Quien no lleva el botín puede nadar o puentear.

Se descartó un canal simétrico sin puente: el portador quedaría sin ruta de
extracción y el robo sería irresoluble, no difícil.

### Espacios y colocación

- Un único espacio táctico para todo el tablero (como en `Agua`): si alguna
  zona quedara fuera de todo `Espacio`, la pizarra no la recuerda y la IA
  vuelve a quedarse sin ruta conocida.
- La salida es la entrada oeste, como en el resto de `Vacia`.
- El tesoro no usa la constante `ADENTRO` genérica: en `ubicar`, para este
  obstáculo, queda en x=32, ya cruzadas las tres travesías. El caído del robo
  va junto a él, como en el robo de evacuación.

## Combate de prueba

Extra seleccionable por filtro, fuera de la serie automática:

```text
cargo run -p desert-tiger-terminal --release -- --combates "Tres travesías"
```

- Nombre: «Tres travesías, robo, 3 contra 1, en alerta».
- `robo: true`, grupo de 3 desde el oeste, 1 defensor en el honor del este.

## Orden de implementación

1. `Obstaculo::TresTravesias` en `recetas/vacia.rs`: cota `pie=3` uniforme,
   pared, foso, canal somero/profundo/somero y puente con escaleras, en un
   único espacio táctico. Pruebas de geometría por zona.
2. El combate extra en `de_prueba.rs` y el tesoro en x=32 para este
   obstáculo.
3. Prueba de rutas físicas: siguiendo el primer paso desde la entrada hasta
   la cámara hay al menos una arista de cada tipo (`Trepar`, `Saltar`,
   `Nadar`), y con el botín en mano la ruta de vuelta a la salida no usa
   ninguna arista de nado.
4. Prueba de IA normal: en pulsos ordinarios aparecen propuestas de trepar,
   saltar y nadar, y el encuentro simulado termina extrayendo el botín por
   el puente (ningún `Suceso::Nado` del portador mientras lo lleva).
5. Verificación jugable por el usuario con el filtro de arriba.

## Fuera de este plan

- Equipamiento en las acrobacias (PLAN-2026-096).
- Corrientes, pelea en el agua y visibilidad de quien trepa o nada en sigilo.
- Convertir el escenario en una receta de partida: es un tablero de prueba
  determinista, igual que `Pared`, `Hueco` y `Agua`.
