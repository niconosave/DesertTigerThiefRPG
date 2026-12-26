# Diseño: palacio de las tres travesías

| Campo | Valor |
|---|---|
| Estado | Implementado (2026-12-26), pendiente de verificación jugable |
| Plan de implementación | [PLAN-2026-099](../planes/pendientes/2026-12-26-99-palacio-tres-travesias.md) |
| Alcance | Un escenario de robo, muy básico, que reemplaza a los tres escenarios separados de trepar (`Pared`), saltar (`Hueco`) y nadar (`Agua`) |

## 1. La idea

Un palacio mínimo —un salón rodeado de murallas, sin puertas caminables— está
construido en una isla en medio de un foso de agua profunda. El grupo empieza
en la orilla exterior, cruza el agua nadando, trepa las murallas para entrar
y salta dentro del salón hasta la plataforma del tesoro. A la vuelta, quien
lleva el botín no puede nadar, así que sale por el otro lado del palacio y
regresa caminando por la orilla exterior.

El recorrido **gira**: se entra por el sur y se sale por el norte. No es una
recta de izquierda a derecha, porque trepar un muro que corre de norte a sur
se ve en pantalla como una columna completamente vertical y cuesta leerlo.
Los muros importantes del recorrido (sur y norte) corren de este a oeste: su
cara se ve como una banda horizontal y quien trepa avanza filas hacia arriba
en la vista oblicua, que se lee bien.

## 2. El foso

- Agua profunda (3 niveles, superficie a la misma cota que la orilla) todo
  alrededor de la isla, con **6 casillas de ancho** en los lados sur, oeste y
  este.
- 6 casillas son deliberadas: el salto llega como máximo a 5 casillas de
  origen a destino, así que el foso **no se puede saltar**. Solo se cruza
  nadando.
- En el lado norte el foso tiene 4 filas, pero una calzada de tierra lo cruza
  por la esquina noroeste: es el camino de regreso a pie, no una entrada.

## 3. El palacio

Un salón rectangular, sin subdivisiones ni puertas:

- **Muro sur, bajo** (2 niveles de trepada): es la entrada natural, justo
  enfrente de la orilla sur. Se trepa desde la superficie del agua.
- **Muro norte, medio** (3 niveles): la salida, sobre la calzada.
- **Muro oeste, alto** (4 niveles) y **muro este, muy alto** (4 niveles y un
  foso más ancho enfrente): existen para que no todas las caras sean iguales
  y para que la ruta barata sea la del sur. Ningún muro tiene una abertura
  caminable.

Las alturas distintas hacen que trepar no sea siempre lo mismo: la cara sur
cuesta 2 chequeos por paso; las otras, más, con más riesgo de caída.

## 4. La plataforma del tesoro

En la esquina noreste del salón, una plataforma elevada (un nivel más que el
piso) guarda el tesoro. Entre el piso y la plataforma hay un hueco de una
casilla con el fondo 3 niveles abajo: **solo se llega saltando**. El salto
corre de oeste a este, en horizontal en pantalla, y aterriza un nivel arriba.

## 5. El recorrido completo

```text
                         tierra norte
              ┌── calzada ──┐
   tierra     │  foso (4)   │        tierra
   oeste  ~~  │   ┌──────────────┐   derecha  ~~
          ~~  │   │   PALACIO    │   ~~
          ~~  │   │          ┌───┼─ plataforma (tesoro)
   tierra     │   └──────────────┘   tierra
   suroeste   └── foso sur (6) ──┘
       ● entrada          ▲ trepar muro sur (2)
```

1. **Acercarse** caminando por la orilla suroeste hasta la costa sur.
2. **Nadar** las 6 casillas del foso sur, en superficie.
3. **Trepar** el muro sur (2 niveles) y bajar por la cara interior.
4. Caminar por el salón hasta el hueco de la plataforma.
5. **Saltar** el hueco y aterrizar en la plataforma; recoger el tesoro.
6. Saltar de vuelta y cruzar el salón hasta el muro norte.
7. **Trepar** el muro norte (3 niveles) y bajar a la calzada.
8. Caminar por la orilla exterior (norte y oeste) hasta la entrada.

El defensor de la prueba espera en la orilla este, ya herido de un golpe, y
el caído del robo queda en la orilla de entrada: si el combate ocurriera
dentro del salón, un caído propio no podría salir, porque quien carga a otro
no puede trepar ni saltar, y el robo se trabaría sin solución.

El paso 8 es la razón de la calzada: quien lleva el botín no puede nadar con
él, pero puede trepar un muro. La vuelta es larga a propósito, para que a la
ida la ruta elegida sea la corta (nadar + trepar el muro bajo) y a la vuelta,
la única posible con el tesoro.

## 6. Coordenadas (tablero de 48 × 28)

`x` crece hacia el este, `y` hacia el sur, `pie` es la altura de la ficha.
Todo el suelo firme tiene losa en `z=2` (pie 3), y la superficie del agua
profunda también queda en pie 3.

| Zona | Casillas |
|---|---|
| Orilla exterior (oeste, norte, este, sur) | Marco de tierra alrededor del foso; la entrada del grupo en (2, 25) |
| Foso | Anillo de agua profunda: oeste `x=10..17`, este `x=37..42`, sur `y=21..26`, norte `y=4..7` |
| Calzada norte | Tierra en `x=18..28, y=4..7`, entre la orilla norte y el muro norte |
| Isla del palacio | Piso en `x=18..36, y=8..20` (losa `z=2`) |
| Muro sur | `y=20`, muro en `z=3..4` (trepada de 2) |
| Muro norte | `y=8`, muro en `z=3..5` (trepada de 3) |
| Muro oeste | `x=18`, muro en `z=3..6` (trepada de 4) |
| Muro este | `x=36`, muro en `z=3..6` (trepada de 4) |
| Hueco de la plataforma | `x=28, y=11..14` sin piso (fondo en `z=0`); la plataforma no toca ningún muro |
| Plataforma del tesoro | Piso en `z=3` (pie 4) en `x=29..33, y=11..14`; tesoro en (32, 12) |

El tablero entero es **un único espacio táctico**: si una zona quedara fuera
de todo `Espacio`, la pizarra de la IA no la recordaría y las rutas conocidas
no cruzarían el foso (la lección del escenario `Agua`).

## 7. Lo que este escenario no es

- No es una receta de partida: es un tablero de prueba determinista, como
  `Pared`, `Hueco` y `Agua`, pensado para mirar de punta a punta un robo con
  las tres acrobacias.
- No incluye equipamiento (PLAN-2026-096), corrientes ni pelea en el agua.
- No obliga a cada ficha a hacer las tres cosas: obliga al **recorrido** —a
  la ida se nada y se trepa, y en el salón se salta—, que es lo que se quiere
  ver funcionando junto en una sola partida.
