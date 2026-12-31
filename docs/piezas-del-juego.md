# Las piezas del juego

Estado: **primera versión, para revisar** (2026-12-31). La pidió el usuario para tener
una memoria sólida de lo que forma el juego, y no buscar atajos en el código cuando ya
hay una pieza para eso. Lo marcado *(agregado mío)* es propuesta del asistente.

Es un resumen corto. El detalle de cada pieza está en el
[diseño general](./diseno-general.md) y en los documentos enlazados. Si una definición
cambia, se cambia en los dos lados.

## 1. La regla

**Antes de agregar algo, se busca qué pieza de esta lista lo hace.**

1. Si la pieza existe, se usa.
2. Si existe pero le falta algo, se le agrega a la pieza.
3. Si no hay ninguna, se habla antes de inventar otra.
4. Si por apuro se toma un atajo, se anota en §6 con la pieza que lo va a reemplazar.

El ejemplo del usuario: para que un NPC cambie de lugar está la acción general de viajar.
Moverlo a mano, como si se teletransportara, es un atajo.

## 2. Lo que existe en el mundo: los elementos

Un elemento tiene nombre propio, sigue existiendo mientras pasa el tiempo y **puede tener
relaciones**. Si algo no necesita esas tres cosas, no es un elemento.

| Elemento | Qué es | Ejemplo |
|---|---|---|
| **Lugar** | Un sitio del mundo donde se puede estar. | Nuris, el Mar del Viento |
| **Actor** (individual) | Una persona o criatura. Siempre está en un lugar. | Ashur, Miraz |
| **Actor colectivo** | Muchos juntos con una identidad: un ejército, una caravana, una jauría. Puede tener líder y llevar actores adentro. | La Compañía de Dahran |
| **Objeto** | Una cosa que se puede tener, guardar, robar o dar. La riqueza es un objeto. | El tesoro de Miraz |
| **Concepto** | Una idea que a alguien le importa. No está en ningún lugar, no cambia ni termina. | Recuperar el trono |
| **Evento en el mundo** | Algo que ocurre y dura: empieza, avanza y termina. Lo crea el juego durante la partida y queda para siempre. La lista es corta: un ataque o un robo no crean ninguno. ([diseño](./diseno/eventos-en-el-mundo.md)). | La guerra, el sitio de Nuris |

Dos piezas acompañan a los elementos:

- **Característica.** Una palabra que dice cómo es algo: `fuerte`, `herido`, `incendiado`.
- **Relación.** Une dos elementos y dice qué tiene que ver uno con otro: Zahrim *gobierna*
  Zarabad, Qasim *es guardia de* Miraz, Zahrim *desea* controlar la salida al mar.

El **grupo** no es un elemento ni una relación: es quién viaja con quién. Cualquier actor
puede encabezar uno.

## 3. Lo que hace que algo cambie

| Pieza | Quién la provoca | Qué es | Ejemplo |
|---|---|---|---|
| **Acción general** | Un actor que quiere algo, sea del jugador o no | Un proyecto humano completo. Las reglas son las mismas para todos. | Viajar, atacar, rescatar, asediar, dar una orden |
| **Acción particular** | Una acción general | Un esfuerzo concreto, que puede salir bien o mal. | Navegar, buscar comida, trepar |
| **Proceso** | Una acción general o un evento narrativo | Todos los cambios que algo implica, hechos juntos y de una vez. Lo armamos nosotros. | Que una ciudad cambie de manos, que llegue el invierno |
| **Simulación** | Nadie: se repite sola con el tiempo | Muchas cosas chicas resumidas en una tabla y un dado. | El comercio, los rumores |

Cómo distinguirlas:

- ¿Alguien lo decidió? Es una **acción general**.
- ¿Es un paso dentro de lo que alguien está haciendo? Es una **acción particular**.
- ¿Son las consecuencias, sin importar quién las causó? Es un **proceso**. La ciudad
  destruida es la misma si fue un asedio o un dragón.
- ¿Pasa todo el tiempo y no hace falta saber quién? Es una **simulación**.

## 4. Lo que cuenta la historia

- **Evento narrativo.** Un momento escrito por una persona: textos, diálogos, decisiones.
  Tiene condiciones para aparecer. Puede ser para cualquiera o para un solo personaje.
- **Motivo.** Un evento narrativo que da ganas de actuar. A un NPC lo pone en marcha; al
  jugador le llega como un mensaje, una pista de lo que podría hacer. *(Agregado mío: que
  sea una variante del evento narrativo y no un elemento; la razón está en el
  [diseño](./diseno/eventos-en-el-mundo.md), §3.)*

**Evento narrativo** y **evento en el mundo** no son lo mismo, y conviene escribir siempre
el nombre completo. El primero es un texto que se le muestra al jugador. El segundo es algo
que está pasando, lo vea alguien o no.

## 5. Las reglas que las unen

1. **Lo que dice un texto tiene que ser cierto en el mundo.** El texto puede sumar color,
   nunca inventar una consecuencia.
2. **Los NPC juegan con las mismas acciones generales que el jugador.** No hacen trampa.
3. **Nada importante ocurre porque sí:** alguien lo decidió. La excepción son las
   simulaciones y los procesos de la naturaleza, como el invierno.
4. **Los cambios grandes pasan por un proceso**, así se hacen enteros y una sola vez.
5. **Un evento narrativo se agarra de una acción, como una garrapata.** La acción trae las
   consecuencias generales. El evento narrativo les suma otras o se pone en su lugar.
6. **La cadena es motivo → acción → reacción.** La reacción es un evento narrativo que se
   agarra de la acción, sin importar quién la hizo. No hay «hechos» guardados: lo que queda
   lo recuerdan las relaciones.

## 6. Cómo está hoy

Revisado en el código el 2026-12-31.

### 6.1. Las piezas

| Pieza | Estado |
|---|---|
| Lugares, actores, colectivos, objetos, conceptos, relaciones, características, grupo | Hechos. |
| Acciones generales | Hechas: viajar, acampar, atacar, rescatar, robar un tesoro, asediar, incendiar y dar órdenes. ~~Incendiar solo se hace por orden de otro.~~ El jugador que encabeza una compañía la lleva él: viaja, asedia e incendia con la misma orden, dada a sí mismo (2026-12-31). **Un NPC solo puede viajar, asediar y cumplir órdenes,** y las órdenes de los NPC salen de un motivo o de un evento narrativo. |
| Acciones de un colectivo | Hecha una: viajar, en versión simple. Va lugar por lugar, con sus días y sin incidentes. |
| Acciones particulares | Hechas para el viaje y para los encuentros. |
| Procesos | Uno grande: la ciudad que cambia de manos. Los demás son chicos: cada frase con `>` de un evento narrativo. |
| Simulaciones | Ninguna. |
| Eventos narrativos | Hechos. Se agarran de las acciones de cualquiera. Pueden sumar cambios o impedir la acción antes de que empiece. |
| Motivos | Hechos, para viajar, asediar, dar órdenes o lo que cuente una escena. Los siete de la guerra son de quien gobierne cada ciudad. La conducta del Cazador sigue aparte. |
| Eventos en el mundo | Hechos. La guerra entre Zarabad y Nuris, que la empieza y la termina un evento narrativo, y los asedios, que los lleva el juego. |

### 6.2. Los atajos que hay que reemplazar

| Atajo | Dónde | Lo reemplaza |
|---|---|---|
| Personas y barcos que se mueven con `> … aparece en …` | 19 veces, en 5 eventos: la apertura, el asalto y el traslado de presos | `> … viaja a …`, que ya existe, y el asedio |
| ~~El NPC que viaja llega en el acto, sin que pasen los días~~ | Reemplazado (2026-12-31) | Va lugar por lugar, con su fecha en cada uno |
| El viaje de una compañía no tiene incidentes, ni gasta comida | El viaje simple de los colectivos | El viaje completo, cuando haga falta |
| El jugador que encabeza un viaje ordenado por un evento llega en el acto | `> … viaja a …` con el jugador | Que lo haga él, con su propio viaje |
| ~~Nuris cambia de gobernante con frases sueltas, repetidas en dos eventos~~ | Reemplazado (2026-12-31) | El proceso de la ciudad que cambia de manos |
| ~~El sitio de Nuris existe solo como «ya pasó Los barcos frente a Nuris»~~ | Reemplazado (2026-12-31) | El asedio |
| ~~El asedio lo empieza un evento de la guerra~~ | Reemplazado (2026-12-31) | La orden de Zahrim |
| ~~La orden de Zahrim sale en una fecha fija~~ | Reemplazado (2026-12-31) | Su motivo, que igual espera a septiembre |
| Zarabad indefensa es que la flota no esté, haya perdido o no tenga a Dahran | «Zarabad sin barcos» | Mirar qué barcos y qué gente la defienden |
| Los guardias no apresan a su propio gobernante, pero igual lo pueden atacar | Jugar como Zahrim o Miraz y pelear en su ciudad | Que lo reconozcan y no peleen |
| Quien cumple una orden viaja sin incidentes ni gasto de comida | El viaje de una orden | El viaje completo, cuando un NPC sepa decidir en el camino |
| ~~Miraz incendia Zarabad con una frase~~ | Reemplazado (2026-12-31) | La orden de incendiar |
| Declarar la guerra y firmar la tregua son frases de una escena | Los motivos de la guerra | Acciones de quien gobierna, si hacen falta en un menú |
| Un combate entre NPC se decide a cara o cruz, sin mirar quién pelea | Los combates de los eventos narrativos | Una cuenta abstracta que mire lo que tiene cada bando |
| ~~Si el jugador fuera Zahrim o Dahran, la guerra la hace el evento por él~~ | Reemplazado (2026-12-31) | Los motivos |

`aparece en` puede seguir sirviendo para acomodar a alguien dentro de una escena. Deja de
servir para cruzar el mapa. *(Agregado mío.)*
