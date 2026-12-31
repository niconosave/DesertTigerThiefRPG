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
6. **Los cambios los hace el asedio, una sola vez.** Todo puede pasar el mismo día.

Por qué por tramos: hoy, al terminar una acción larga, los eventos con fecha se revisan con
el mundo como quedó al final. En un asedio de un mes, Zahrim podría morir el día 10 y el
juego enterarse cuando Nuris ya cayó.

### 2.4. Los viajes

Los NPC viajan con el mismo sistema que el jugador. Nadie se teletransporta.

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

**Cuándo se crea uno:** cuando dura, o cuando más adelante alguien podría recordarlo. Un robo
común no lo necesita.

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

1. **Mandar a otro.** Zahrim no va a Nuris: manda a Dahran. ¿Ordenar es una acción general
   aparte, que le da un motivo al otro? *(Agregado mío: creo que sí. La orden sería el motivo
   de Dahran, y podría no cumplirla.)*
2. **Si muere quien lo lleva adelante.** ¿Sigue otro o se abandona? *(Agregado mío: sigue el
   que quede al mando de la compañía; si no hay nadie, se abandona.)*
3. **Cuánto pesa el jugador.** *(Agregado mío: si pelea en el asalto, su combate decide cómo
   termina, aunque sea menos realista.)*
4. **Qué puede hacer quien llega a un evento en el mundo ajeno,** además de lo que le ofrezca
   un evento narrativo: sumarse, ayudar, estorbar.
5. **Cómo viaja un NPC día a día.** *(Agregado mío: lugar por lugar, con su fecha en cada uno.
   Así siempre está en algún lugar y se lo puede cruzar.)*
6. **Qué hechos dejan las acciones.** Hoy solo hay tres: herido, preso, muerto. Faltan por lo
   menos rescatar, robar, conquistar y llegar a un lugar.

## 7. Un orden posible *(agregado mío)*

1. **Los viajes de los NPC y de los colectivos,** con sus días. Sin esto la flota no puede
   ir a Nuris.
2. **El evento en el mundo** como elemento, con sus relaciones. Se prueba con la guerra, que
   es lo más simple: empieza, dura y termina.
3. **Los motivos,** con los de Zahrim y Miraz en lugar de las fechas de hoy.
4. **Asediar,** con el sitio de Nuris, y los eventos narrativos actuales rehechos como
   maneras de verlo.

El [revisor de choques entre eventos](../pendientes/mejoras-futuras.md) queda para después:
con esto tiene mucho menos para mirar.
