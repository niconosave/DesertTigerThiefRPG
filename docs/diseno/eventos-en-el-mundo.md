# Eventos en el mundo, motivos y asedios

Estado: **en discusión** (2026-12-31). Sin código. Reúne lo que se habló a partir del
sitio de Nuris. Lo marcado *(agregado mío)* es propuesta del asistente. Las definiciones de
cada pieza están en [las piezas del juego](../piezas-del-juego.md).

## 1. De dónde salió

Al agregar el asalto a Nuris desde los barcos aparecieron dos eventos narrativos que
cambiaban lo mismo. Para que no se pisaran hubo que ponerlos en días distintos. El usuario
vio el problema de fondo: **el sitio de Nuris no existe para el juego.** Solo existen los
textos que lo cuentan.

De ahí salieron otras preguntas suyas:

- ¿Cómo se resuelve el asedio si el jugador está en la otra punta del mapa?
- ¿Qué pasa si el jugador es quien tendría que asediar, y no se le ocurre?
- ¿Qué evento narrativo le salta a un extranjero que justo está en Nuris?
- Si un evento narrativo reacciona a la acción del personaje, ¿cómo puede ser también lo
  que lo hace actuar cuando es un NPC?

## 2. Lo que quedó establecido

El usuario lo aceptó por ahora; puede cambiar al probarlo.

### 2.1. El evento en el mundo

1. **Es un elemento del juego**, distinto del evento narrativo. Es algo que está
   ocurriendo, lo vea alguien o no.
2. **Lo crea el juego durante la partida**, cuando alguien hace algo que dura. Una vez
   creado, queda.
3. **Puede tener relaciones**, como cualquier elemento. Por ejemplo, que un personaje
   *luchó en* tal guerra.
4. **Se puede interactuar con él:** el jugador puede llegar mientras ocurre y meterse.
5. **Sirve para más que el asedio:** la guerra, talar un bosque.
6. El nombre lo eligió el usuario, en lugar de «campaña».

### 2.2. La cadena: motivo, acción, hecho y reacción

- **Motivo:** hace que alguien actúe.
- **Acción:** la acción general.
- **Hecho:** lo que quedó al terminar.
- **Reacción:** el evento narrativo que responde, sin importar quién hizo la acción.

Así ningún evento narrativo ordena y reacciona a la vez, que era la contradicción.

- **Si el personaje es un NPC,** el motivo lo pone a actuar.
- **Si es el del jugador,** ve el motivo como un mensaje. Lo puede motivar o darle una
  pista de qué hacer. La acción la decide él.

Los motivos los escribimos nosotros. Pueden dar solo el primer paso o cada paso importante.

### 2.3. El asedio

1. **Asediar es una acción general** que puede tomar cualquiera, sea del jugador o no.
2. **La acción empieza el asedio; lo que dura es un evento en el mundo.**
3. **Avanza por tramos,** igual para el jugador y para un NPC: pasa un tiempo, el mundo se
   mueve, y se vuelve a decidir. Reemplaza la idea de resolverlo de una sentada y calcular
   el tiempo al final.
4. **En cada tramo deciden los que participan.** No hay un resultado por defecto.
5. **Los eventos narrativos son maneras de verlo.** Muestran el asedio según el papel que
   tiene el jugador en él.
6. ~~**Los cambios los hace el asedio, una sola vez.** Todo puede pasar el mismo día.~~
   El asedio hace los cambios generales, una sola vez. Un evento narrativo puede sumarle
   otros o ponerse en su lugar (§2.5). Todo puede pasar el mismo día.
7. **Si muere el que lo lleva, el asedio fracasa.** Más adelante se agregan otras
   posibilidades.
8. **La primera versión es simple y se hace rápido:** para el jugador, un menú con
   información y alguna decisión. No se repite lo del combate. Más adelante la reemplaza un
   sistema robusto.

Por qué por tramos: hoy, al terminar una acción larga, los eventos con fecha se revisan con
el mundo como quedó al final. En un asedio de un mes, Zahrim podría morir el día 10 y el
juego enterarse cuando Nuris ya cayó.

### 2.4. Los viajes

Los NPC viajan con el mismo sistema que el jugador. Nadie se teletransporta. Hace falta
también una acción de viajar para los actores colectivos, simple como el asedio.

### 2.5. El evento narrativo se agarra de la acción, como una garrapata

Lo recordó el usuario: así fue pensado desde el principio. Las acciones generales tienen
consecuencias generales. Cuando la historia pide algo más complejo, que escapa a esa lógica,
un evento narrativo se agarra de la acción y:

- **suma** cambios a lo que la acción hace; o
- **se pone en su lugar**, y la acción no hace los suyos.

Vale para la acción de cualquiera, no solo para las del jugador.

### 2.6. Dar órdenes

- **Es una acción general.** Zahrim la usa para mandar a Dahran a asediar Nuris. Alguien la
  hace, así que un evento narrativo se le puede agarrar.
- **Quien recibe la orden, la obedece.** Si es un NPC, desobedece solo cuando un evento
  narrativo complica las cosas.

### 2.7. Los NPC que atacan, rescatan y roban

Hace falta, pero no es urgente. No se simula el combate entero: una cuenta abstracta decide
el resultado.

## 3. ¿El motivo es un elemento? *(agregado mío)*

**No: es una variante del evento narrativo.** El diseño general pone la condición para crear
un elemento nuevo: que necesite identidad propia, que siga existiendo y que pueda ser
relacionado.

- **El evento en el mundo las cumple:** la guerra tiene nombre, dura, y alguien luchó en ella.
- **El motivo no:** aparece, alguien actúa o no, y se terminó. Nadie se relaciona con él.
- **Lo que sí perdura ya es un elemento:** el concepto que el personaje desea o debe. Zahrim
  *desea* controlar la salida del Mar del Viento. El motivo es el momento en que ese deseo
  se vuelve una acción.

Además se escribe casi igual que un evento narrativo: tiene fecha o condiciones, un
personaje y un texto. Le falta decir qué acción hace. Un ejemplo, con la forma solo para
ilustrar:

```
# Los barcos están listos
Cuando: el 1 de septiembre de 2025
Motivo de: Zahrim
Si: Zahrim desea Controlar la salida comercial del Mar del Viento
Si: Miraz gobierna Nuris

Dahran: Los barcos están listos. Falta que digas adónde.

Hace: asediar Nuris
Un NPC lo hace: casi siempre
```

Si Zahrim es un NPC, casi siempre asedia. Si es el del jugador, Dahran le habla y ahí
termina: el jugador verá qué hace.

## 4. Qué guarda un evento en el mundo *(agregado mío)*

- **Nombre:** «El sitio de Nuris».
- **Cuándo empezó y cuándo terminó,** o que sigue.
- **En qué momento va,** en palabras: el puerto cerrado, el asalto, terminado.
- **Cómo terminó,** en palabras.

Todo lo demás son relaciones:

| Relación | Ejemplo |
|---|---|
| ocurre en | el sitio ocurre en Nuris; la guerra no tiene un lugar solo |
| es parte de | el sitio es parte de la guerra |
| lo ordenó | Zahrim |
| lo lleva adelante | Dahran |
| se defiende de | Miraz |
| luchó en | Ashur, Yazid, Idris |

Con eso, un evento narrativo puede preguntar «hay un sitio en Nuris» o «Ashur luchó en la
guerra», y al final de la partida la crónica puede contarlo.

~~**Cuándo se crea uno:** cuando dura, o cuando más adelante alguien podría recordarlo. Un robo
común no lo necesita.~~ Ver §8.

## 5. El sitio de Nuris, visto por cinco personajes *(agregado mío)*

La guerra ya existe: empezó cuando Zahrim cerró el mar. Llega septiembre.

| El jugador es | Qué vive |
|---|---|
| **Zahrim** | Dahran le dice que los barcos están listos. Si no ordena nada, no hay sitio. |
| **Dahran** | Le llega la orden. Si la cumple, viaja a Nuris y empieza el sitio. En cada tramo elige: asaltar, esperar o irse. |
| **Miraz** | Ve llegar los barcos. En cada tramo elige: resistir, rendirse o salir a pelear. |
| **Ashur, esclavo en la flota** | Las escenas de los barcos, escritas para alguien en su situación, hasta la recompensa. |
| **Un extranjero que estaba en Nuris** | Las escenas de cualquiera que quedó encerrado: ayudar, esconderse o tratar de salir. Miraz no le deja la corona, como podría pasar hoy. |
| **Alguien lejos** | Nada. Zahrim, Dahran y Miraz deciden solos, y un dado inclinado por lo que tiene cada bando dice cómo sale. Después le llega la noticia. |

**Cómo se elige la escena:** primero una escrita para ese personaje; si no hay, una para su
papel; si tampoco hay, un resumen corto.

**Consecuencia:** Nuris puede salvarse sin que el jugador haga nada. Hoy, si nadie
interviene, cae siempre el 1 de octubre. El evento de diciembre ya contempla los dos casos.

## 6. Lo que falta decidir

1. ~~**Mandar a otro.** ¿Ordenar es una acción general aparte?~~ Sí (§2.6).
2. ~~**Si muere quien lo lleva adelante.**~~ El asedio fracasa (§2.3).
3. **Cuánto pesa el jugador.** *(Agregado mío: si pelea en el asalto, su combate decide cómo
   termina, aunque sea menos realista.)*
4. **Qué puede hacer quien llega a un evento en el mundo ajeno,** además de lo que le ofrezca
   un evento narrativo: sumarse, ayudar, estorbar.
5. **Cómo viaja un NPC día a día.** *(Agregado mío: lugar por lugar, con su fecha en cada uno.
   Así siempre está en algún lugar y se lo puede cruzar.)*
6. **Qué es un hecho.** Propuesta en §8.
7. **Si el jugador es quien recibe la orden.** *(Agregado mío: le llega como un mensaje y él
   decide, igual que un motivo.)*

## 7. Un orden posible *(agregado mío)*

~~Los viajes de los NPC y de los colectivos, el evento en el mundo, los motivos, asediar.~~
El usuario pidió empezar por lo más básico, de lo que depende lo demás (2026-12-31):

| | Qué | De qué depende |
|---|---|---|
| 1 | **El evento en el mundo** como elemento (§9) | De nada |
| 2 | **Viajar,** para los NPC y los colectivos, con sus días | De nada |
| 3 | **Asediar,** simple, con los momentos de los que se agarran los eventos narrativos | 1 y 2 |
| 4 | **Dar órdenes** | 2 y 3: tiene que haber algo que ordenar |
| 5 | **Los motivos** | 3 y 4 |
| 6 | **Nuris rehecho** con todo lo anterior, en lugar de las fechas y las frases de hoy | 1 a 5 |

**Después:** los NPC que atacan, rescatan y roban (§2.7), y el
[revisor de choques entre eventos](../pendientes/mejoras-futuras.md).

## 8. ¿El hecho es un elemento? *(agregado mío)*

**Sí, pero no uno nuevo: un hecho es un evento en el mundo que ya terminó.** El sitio de
Nuris dura un mes, el rescate de Tamin dura una noche. Los dos ocurrieron en un lugar y una
fecha, con ciertas personas, y terminaron de alguna manera.

### 8.1. Cómo es hoy

**El juego no sabe qué pasó: lo adivina.** Compara cómo está el mundo con cómo estaba. Así
funcionan la crónica y los tres hechos a los que se puede reaccionar (herido, preso, muerto).
Ve que Ashur está herido, pero no que lo hirieron en el sitio de Nuris.

Lo que se recuerda está en dos lugares, y a los dos les falta algo:

- **Las relaciones,** como `matado por`, `herido por` o `salvado por`. Dicen quién y a quién,
  pero no cuándo, dónde ni en qué ocasión.
- **`ya pasó …`,** que recuerda qué escena se leyó, no qué ocurrió.

### 8.2. Cómo sería

Cada acción general dice si deja un evento en el mundo:

| Deja uno | Cuándo aparece |
|---|---|
| Asedio, guerra | Al empezar, y cambia mientras dura |
| Ataque, rescate, robo, incendio | Al terminar, ya cerrado |
| Viajar, acampar | No dejan ninguno: nadie los recuerda |

Las relaciones de siempre quedan. `Samir mató a Kazir` sigue siendo cierto; se suma que los
dos estuvieron en la misma batalla.

La cadena queda **motivo → acción → evento en el mundo → reacción**, sin una pieza de más.

### 8.3. De qué se agarra un evento narrativo

| Momento | Para qué |
|---|---|
| Antes de que la acción empiece | Complicarla o impedirla |
| Mientras dura | Mostrar el asedio, dar decisiones |
| Al terminar, antes de los cambios | Sumar cambios o ponerse en su lugar (§2.5) |
| Después | Reaccionar a lo que pasó, incluso meses más tarde |

Hoy un evento narrativo ya puede agarrarse al empezar un viaje, un ataque, un rescate o un
robo, y al terminar una acción. Faltan dos cosas: que valga también para las acciones de los
NPC, y que pueda ponerse en lugar de lo que la acción iba a hacer.

## 9. El primer paso: el evento en el mundo *(agregado mío)*

Lo mínimo para que exista y se pueda usar:

1. **El elemento,** con lo de §4: nombre, qué es (guerra, batalla, rescate, robo), cuándo
   empezó, cuándo terminó, en qué momento va y cómo terminó.
2. **Sus relaciones,** las indispensables: ocurre en, es parte de, lo empezó, participó en.
   «Luchó en» es participar en una guerra o una batalla.
3. **Quién lo crea:**
   - atacar, rescatar y robar, al terminar;
   - un evento narrativo, con una frase. Sirve para que la guerra exista desde ya: la
     empieza «El mar cerrado» y la termina «El último invierno».
4. **Qué pueden preguntar los eventos narrativos:** si está ocurriendo, si terminó y cómo, y
   quién participó.
5. **Dónde se ve:** en las fichas del campamento, como los conceptos, siguiendo las
   relaciones de un personaje; y en la crónica del final.

**Se da por hecho cuando** el jugador roba un tesoro, encuentra ese robo en su ficha, y un
evento narrativo puede mencionarlo; y cuando la guerra empieza, dura y termina sin que el
jugador haga nada.
