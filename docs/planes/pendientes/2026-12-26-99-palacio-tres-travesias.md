# PLAN-2026-099: Palacio de las tres travesías (robo con trepar, saltar y nadar)

| Campo | Valor |
|---|---|
| Estado | Implementado (2026-12-26), pendiente de verificación jugable |
| Fecha | 2026-12-26 |
| Diseño | [Palacio de las tres travesías](../../diseno/escenario-palacio-tres-travesias.md) |
| Relacionado | [PLAN-2026-098](../completados/2026-12-24-98-nadar.md), [PLAN-2026-097](./2026-12-24-97-saltar.md), [PLAN-2026-095](./2026-12-23-95-trepar.md) |

## Objetivo

Un solo escenario jugable de robo que reemplace a los tres escenarios extra
separados (`Pared`, `Hueco`, `Agua`) y exija las tres acrobacias en un
recorrido que gira: nadar el foso sur, trepar el muro sur, saltar a la
plataforma del tesoro, y volver trepando el muro norte y caminando por la
orilla exterior (el botín no se puede nadar).

La geometría, las coordenadas exactas y las razones de cada altura están en
el diseño enlazado. Este plan solo fija el orden de trabajo y las pruebas.

## Orden de implementación

1. `Obstaculo::TresTravesias` en `recetas/vacia.rs` (48 × 28):
   - `pie = 3` en todo el tablero.
   - Anillo de foso profundo (3 niveles) de 6 casillas en sur, oeste y este;
     4 en el norte con la calzada de tierra en `x=18..28`.
   - Palacio en `x=18..36, y=8..20`: muro sur de 2 niveles, norte de 3,
     oeste y este de 4, sin ninguna abertura caminable.
   - Plataforma del tesoro (piso en `z=3`) separada por el hueco `x=29`.
   - Un único espacio táctico para todo el tablero.
   - Caso especial en `construir`/`ubicar`: la entrada es (2, 25) y el
     honor no manda; el defensor espera en la orilla este y el tesoro en (32, 12).
   - Pruebas de geometría por zona (ancho del foso, alturas de cada muro,
     hueco y plataforma, calzada).
2. El combate extra en `de_prueba.rs`: «Tres travesías, robo, 3 contra 1, en
   alerta», con `robo: true`. En alerta, porque las rutas sigilosas no nadan
   en esta entrega.
3. Prueba de rutas físicas: siguiendo el primer paso desde la entrada hasta
   la plataforma hay, en orden, `Nadar` (foso sur), `Trepar` (muro sur) y
   `Saltar` (hueco de la plataforma); y desde la plataforma, con el botín en
   mano, la ruta a la salida no usa ninguna arista de nado (sale por el muro
   norte y la calzada). El foso de 6 no se puede saltar: ningún salto de la
   ruta lo cruza.
4. Prueba de IA normal: en pulsos ordinarios aparecen propuestas/trazas de
   las tres acciones, y la simulación completa extrae el botín hasta la
   salida sin que el portador tenga ningún `Suceso::Nado` mientras lo lleva.
   Semilla determinista; si una tirada de trepar/saltar desvía el recorrido,
   se busca una semilla que complete el robo, no se fuerza ninguna intención.
5. `cargo check --workspace --release`, pruebas de `agua`/`trepar`/`saltar`
   existentes en verde, y verificación jugable del usuario con
   `--combates "Tres travesías"`.

## Fuera de este plan

- Equipamiento en las acrobacias: lo integra el [PLAN-2026-100](./2026-12-26-100-integrar-acrobacias-y-equipamiento.md).
- Corrientes, pelea en el agua y visibilidad de quien trepa o nada en sigilo.
- Los escenarios `Pared`, `Hueco` y `Agua` se retiraron al implementar este
  plan, junto con sus pruebas de escenario; las pruebas de resolver de cada
  acrobacia se adaptaron a la geometría del palacio.
