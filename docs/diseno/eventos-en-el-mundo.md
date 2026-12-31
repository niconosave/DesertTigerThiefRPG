# Eventos en el mundo, motivos y asedios

Estado: **en curso** (2026-12-31). Hechos los pasos 1 y 2 de §10: los momentos y el evento en el mundo. Es el diseño de cómo la guerra entre
Zarabad y Nuris ocurre sola, y de cómo la vive el jugador sea quien sea. Lo marcado
*(agregado mío)* es propuesta del asistente. Las definiciones de cada pieza están en
[las piezas del juego](../piezas-del-juego.md).

## 1. Para qué es

Al agregar el asalto a Nuris desde los barcos aparecieron dos eventos narrativos que
cambiaban lo mismo. Hubo que ponerlos en días distintos para que no se pisaran. El usuario
vio el problema de fondo: **el sitio de Nuris no existe para el juego**, solo existen los
textos que lo cuentan.

**La guerra tiene que funcionar en todos estos casos:**

1. El jugador no participa: está lejos o no le interesa.
2. Está del lado de Zarabad.
3. Está del lado de Nuris.
4. Es el gobernante de Zarabad.
5. Es el gobernante de Nuris.
6. Es alguien de afuera que justo estaba ahí.

## 2. Lo que quedó establecido

Decisiones del usuario. Las aceptó por ahora; pueden cambiar al probarlas.

### 2.1. El evento en el mundo

1. **Es un elemento del juego**, distinto del evento narrativo. Es algo que está
   ocurriendo, lo vea alguien o no.
2. **Lo crea el juego durante la partida**, cuando alguien hace algo que dura. Una vez
   creado, queda.
3. **Puede tener relaciones**, como cualquier elemento. Por ejemplo, que un personaje
   *luchó en* tal guerra.
4. **Se puede interactuar con él:** el jugador puede llegar mientras ocurre y meterse.
5. **La lista es corta.** Es para lo que dura: una guerra, un asedio, talar un bosque. Un
   ataque o un robo pasan rápido y no crean ninguno.

### 2.2. La cadena: motivo, acción y reacción

- **Motivo:** hace que alguien actúe.
- **Acción:** la acción general.
- **Reacción:** un evento narrativo que se agarra de la acción, sin importar quién la hizo.

Si el personaje es un NPC, el motivo lo pone a actuar. Si es el del jugador, lo ve como un
mensaje: lo puede motivar o darle una pista. La acción la decide él.

Los motivos los escribimos nosotros. Pueden dar solo el primer paso o cada paso importante.

**No hay «hechos».** Los eventos narrativos reaccionan a la acción, y lo que queda para
después lo recuerdan las relaciones, como hasta ahora (`matado por`, `salvado por`).

### 2.3. El evento narrativo se agarra de la acción, como una garrapata

Así fue pensado desde el principio. Las acciones generales tienen consecuencias generales.
Cuando la historia pide algo que escapa a esa lógica, un evento narrativo:

- **suma** cambios a los que la acción hace; o
- **se pone en su lugar**, y la acción no hace los suyos.

### 2.4. El asedio

1. **Es una acción general** que puede tomar cualquiera, sea del jugador o no.
2. **La acción lo empieza; lo que dura es un evento en el mundo.**
3. **Avanza por tramos,** igual para el jugador y para un NPC.
4. **En cada tramo deciden los que participan.** No hay un resultado por defecto.
5. **Si muere el que lo lleva, fracasa.** Más adelante se agregan otras posibilidades.
6. **La primera versión es simple y se hace rápido:** un menú con información y alguna
   decisión. Más adelante la reemplaza un sistema robusto.

### 2.5. Viajar, dar órdenes y pelear

- **Los NPC viajan con el mismo sistema que el jugador.** Hace falta también una acción de
  viajar para los actores colectivos, simple.
- **Dar una orden es una acción general.** Quien la recibe la obedece, salvo que un evento
  narrativo lo complique.
- **Los NPC también van a atacar, rescatar y robar.** Pronto, no urgente. Una cuenta
  abstracta decide el resultado, sin simular el combate.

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

### 3.1. El motivo es un resorte con una traba

Idea del usuario (2026-12-31). El personaje ya quiere algo, desde el principio, y hay
condiciones que lo frenan. Cuando se cumplen, el resorte se suelta y el NPC se mueve.

- **Su ejemplo:** si la flota de Zarabad se hunde, Nuris tiene que atacar Zarabad enseguida.
  ¿Y por qué no lo hizo antes? Porque Miraz no se animaba mientras la flota la cuidaba.
- **Para qué sirve:** en las partidas moría alguien importante y la guerra se quedaba sin
  seguir. Con motivos bien ubicados, esa muerte suelta otra cosa.

### 3.2. Lo que se hizo (2026-12-31)

El usuario aprobó la propuesta. Se escribe con `Motivo de:`, `Si:`, `Espera:` y `Hace:`; está en
la [guía](../guia-para-escribir-eventos.md). Por ahora un motivo lleva a viajar, asediar o dar
una orden. Se mira cada día en que algo cambia, en orden de fecha.

- **Zahrim quiere Nuris.** Espera que sea septiembre y que Dahran esté con su Compañía.
- **Miraz quiere Zarabad.** Espera que Dahran muera o caiga preso. Si Sira la toma, gana la guerra.
- **Si el jugador es Zahrim o Miraz,** le llega el mensaje y decide él, con «Dar órdenes».

**Falta:**

- Una flota no se puede hundir: que Zarabad quede sin defensa es que falte Dahran.
- Quien ataca no compara fuerzas: mira si la flota está, si perdió y si tiene capitán.
- ~~El resto de la guerra sigue con fechas.~~ Hecho (§6.1).

## 4. Qué guarda un evento en el mundo *(agregado mío)*

- **Nombre:** «El sitio de Nuris».
- **Cuándo empezó y cuándo terminó,** o que sigue.
- **En qué momento va y cómo terminó,** en palabras.

Todo lo demás son relaciones:

| Relación | Ejemplo |
|---|---|
| ocurre en | el sitio ocurre en Nuris; la guerra no tiene un lugar solo |
| es parte de | el sitio es parte de la guerra |
| lo ordenó | Zahrim |
| lo lleva | Dahran |
| se defiende | Miraz |
| luchó en | Ashur, Yazid, Idris |

Con eso, un evento narrativo puede preguntar «hay un sitio en Nuris» o «Ashur luchó en la
guerra», y la crónica del final puede contarlo.

### 4.1. Lo que se hizo (2026-12-31)

- **La guerra del Mar del Viento existe.** Empieza el 1 de marzo con «El mar cerrado» y
  termina el 1 de diciembre, con la victoria de Zahrim o con una tregua.
- **Los eventos le preguntan a la guerra** si empezó, si sigue y cómo terminó. Antes miraban
  si ya había pasado cierta escena, o si Miraz y Zahrim eran enemigos.
- **Relaciones hechas:** *luchó en*, *ocurre en* y *es parte de*. El jugador, Dahran y
  Qasim quedan con *luchó en* si pelean por Nuris. Las de quién ordena, quién lleva y quién defiende van con el asedio.
- **Se ve** en la crónica del final y en las fichas.

**Falta, para los pasos siguientes:** en qué momento va, que se agrega con el asedio. Y si
Zahrim o Miraz mueren antes de diciembre, hoy nadie termina la guerra: queda abierta. Se
arregla en el paso 7, cuando quien hereda el gobierno herede también la guerra.

## 5. Asediar, en su versión simple *(agregado mío)*

**Quién puede:** el que lleva una compañía y está en un lugar que gobierna un enemigo suyo,
o de aquel a quien sirve.

### 5.1. Los tramos

Cada tramo dura unos diez días. Cada bando elige una cosa:

| El que ataca | El que defiende |
|---|---|
| Esperar | Resistir |
| Asaltar | Salir a pelear |
| Irse | Rendirse |

- **Si los dos esperan,** la ciudad se gasta: *provista*, después *con hambre*, después
  *agotada*.
- **Si alguno ataca,** hay pelea (§5.2).
- **Si el que ataca se va o el que defiende se rinde,** el asedio termina.

Por qué por tramos y no de una vez: hoy, al terminar una acción larga, los eventos con fecha
se revisan con el mundo como quedó al final. En un asedio de un mes, Zahrim podría morir el
día 10 y el juego enterarse cuando Nuris ya cayó.

### 5.2. La pelea

- **Si el jugador no está peleando,** se tira el mismo dado de los eventos: *seguro*,
  *parejo*, *arriesgado* o *desesperado*. Empieza parejo y cada cosa lo mueve un paso:
  - la ciudad con hambre o agotada, a favor del que ataca;
  - quién está de cada lado: un jefe fuerte, los guardias con nombre;
  - lo que pasó antes: si ardieron los muelles de Zarabad, hay menos barcos.
- **Si el jugador está peleando,** su combate decide cómo termina.

### 5.3. Cómo puede terminar, y sus consecuencias generales

| Final | Qué cambia |
|---|---|
| **La ciudad cayó** o **se rindió** | Gobierna quien ordenó el asedio. El gobernante anterior, si está ahí, queda preso. |
| **Resistió** | Los que atacaban vuelven a su puerto. Nada cambia de manos. |
| **Fracasó:** murió el que lo llevaba | Igual que si resistió. |

Que la ciudad cambie de manos es **un proceso**: está escrito en un solo lugar y sirve para
cualquier ciudad y cualquier causa. Lo particular lo agrega un evento narrativo: que Qasim
muera en la puerta, que Idris jure vengarse, la recompensa de Ashur.

### 5.4. Lo que se hizo (2026-12-31)

El usuario aprobó esta sección. Quedó en dos partes:

- **En el código,** lo que vale para cualquier asedio: quién puede empezarlo, los tramos de
  diez días, el gasto de la ciudad, cuándo termina y el proceso de la ciudad que cambia de
  manos. Al terminar sin éxito, los que asediaban se vuelven, viajando.
- **En un evento general que se puede editar,**
  [el asedio](../../content/base/events/generales/el_asedio.evento): qué puede elegir cada
  bando, con cuántas ganas lo elige un NPC, y el dado de la pelea. Si el que asedia o el que
  gobierna es el jugador, ese mismo evento le pregunta a él.

**Cambió respecto de la propuesta:**

- La ciudad se gasta por el tiempo que pasa, no solo cuando los dos esperan: *hambriento* a
  los 20 días y *agotado* a los 40. Son características del lugar, junto con *sitiado*.
- Si un asalto falla, el que asedia puede cansarse e irse.
- También termina si los dos gobernantes hacen un pacto.

**Los eventos se agarran** de que empieza, de cada tramo, de que la ciudad está por caer y de
cómo terminó. En los tres primeros pueden ponerse en su lugar. «El asalto desde los barcos»
reemplaza así lo que Dahran iba a decidir en ese tramo.

**La guerra lo usa:** Dahran llega y asedia Nuris. Nuris ya no cae siempre el 1 de octubre:
puede caer antes o después, rendirse o resistir. A Miraz preso lo lleva la flota a Zarabad.

**Falta:**

- ~~La orden la da un evento de la guerra y no Zahrim: es el paso 5.~~ Hecho (§10.2).
- El jugador todavía no puede decidir un asedio por su cuenta desde el menú: solo si un
  evento lo empieza.
- En la pelea no cuenta quién está de cada lado, ni caen heridos o muertos con nombre.
- El que está adentro puede salir de la ciudad como si nada (§7.7).

## 6. La guerra, paso a paso, sin el jugador *(agregado mío)*

Los pasos son los de hoy. Cambia que cada uno lo hace alguien.

| | Motivo | Acción | Qué queda | Hoy |
|---|---|---|---|---|
| 1 | **Zahrim** quiere controlar la salida del Mar del Viento, y Miraz le contesta que el mar no es de nadie | Declarar la guerra | Empieza **la guerra**, un evento en el mundo | «El mar cerrado» |
| 2 | **Miraz** necesita que los barcos de Nuris pasen | Le ordena a Sira quemar los muelles; la Escolta de Nuris viaja e incendia | Zarabad queda incendiada | «El fuego en los muelles» |
| 3 | **Zahrim** encuentra las cartas de Sahmun | Ninguna: es solo un evento narrativo | Sahmun queda preso | «El consejero» |
| 4 | **Zahrim:** los barcos están listos | Le ordena a Dahran asediar Nuris; la Compañía viaja por las Aguas de Nuris | Empieza **el sitio**, parte de la guerra | «Los barcos frente a Nuris» |
| 5 | En cada tramo deciden **Dahran** y **Miraz** | Esperar, asaltar, resistir, rendirse | El sitio termina de alguna de las formas de §5.3 | «El asalto a Nuris» |
| 6 | **Los dos,** según cómo terminó el sitio | Zahrim hace matar a Miraz, o los dos firman la paz | Termina **la guerra** | «El último invierno» |

**Lo que se gana:** cada paso depende del anterior. Si Sira muere antes, no arden los
muelles. Si Zarabad no ardió, Dahran llega con más barcos. Si Dahran desobedece, no hay
sitio. Nuris puede salvarse sin que el jugador haga nada; hoy, si nadie interviene, cae
siempre el 1 de octubre.

**Si alguien falta:** hoy ya hay eventos para Zarabad sin rey y Nuris sin gobernante. Siguen
sirviendo: el que hereda el gobierno hereda la guerra, y decide con sus propios motivos.

### 6.1. Lo que se hizo (2026-12-31)

El usuario aprobó rehacerla con motivos. Son de quien gobierne cada ciudad, no de una persona.

| Quién | Quiere | Qué lo frena |
|---|---|---|
| Zarabad | Declarar la guerra | La respuesta de Nuris, a fines de febrero |
| Nuris | Quemar los muelles | Que las barcas estén listas |
| Zarabad | Tomar Nuris | Septiembre, y que la flota esté en el puerto con quien la lleve |
| Nuris | Tomar Zarabad | Que la flota no esté, haya perdido o se quede sin Dahran |
| Zarabad | Una tregua | Haber perdido el sitio, o el invierno |
| Nuris | Una tregua | Que Zahrim haya muerto, o el invierno |
| Quien tenga las dos | Terminar la guerra | Tener a Miraz adelante, o que no quede nadie |

- **Incendiar es una orden más:** Sira viaja, prende el fuego y vuelve.
- **La tregua la contesta el otro,** que puede romper la carta.
- **Si el jugador gobierna,** declarar la guerra, ofrecer la tregua, contestarla y matar a Miraz se
  le preguntan. El sitio y el fuego los manda él con «Dar órdenes».
- **Si mueren Zahrim y Dahran,** gobierna Yazid.

**Falta:** las esperas que son una fecha (la respuesta, las barcas, los barcos) todavía no dependen
de nada que pase en el mundo; «El consejero» sigue con fecha; un gobernante preso no tiene quien
lo reemplace; y no se jugó cada caso de §7 a mano.

## 7. La misma guerra, según quién es el jugador *(agregado mío)*

La cadena de §6 no cambia. **Solo cambia quién decide un paso y qué se ve.**

### 7.1. No participa

- **Decide:** nadie nuevo. La guerra ocurre como en §6.
- **Ve:** las noticias cuando llega a un lugar con gente, y los cambios al llegar: los
  muelles quemados, otro gobernante.
- **Puede meterse** en cualquier momento, yendo a donde pasa algo.

### 7.2. Zahrim, gobernante de Zarabad

- **Le llega:** la carta de Miraz; las cartas de Sahmun; Dahran, que le dice que los barcos
  están listos.
- **Decide:** declarar la guerra, ordenar el sitio, y cuándo. También firmar la paz.
- **Si no hace nada:** no hay sitio. Miraz sigue con sus propios motivos: puede quemarle los
  muelles o proponerle la paz.
- **Durante el sitio** está en Zarabad y le llegan noticias de Dahran. Puede ordenarle que
  asalte o que vuelva, o ir él.

### 7.3. Dahran, el capitán

- **Le llega:** la orden de Zahrim.
- **Decide:** si la cumple. En el sitio, qué hacer en cada tramo.
- **Si no la cumple:** no hay sitio, y Zahrim lo va a notar. Lo que haga es un evento
  narrativo.

### 7.4. Ashur, u otro que va en la flota de Zarabad

- **Le llega:** nada que decidir sobre la guerra. Viaja con la Compañía y espera órdenes.
- **Ve:** en cada momento del sitio, una escena desde los barcos. Las que ya están escritas
  se agarran de ahí: la víspera, el asalto, la recompensa de Zahrim.
- **Decide:** en el asalto, pelear, cuidarse o cambiar de bando. Si pelea, su combate decide.

### 7.5. Miraz, gobernante de Nuris

- **Le llega:** que cerraron el mar; que Sira espera órdenes; que llegan los barcos.
- **Decide:** quemar los muelles o no. En el sitio, qué hacer en cada tramo. Aceptar o no la
  paz.
- **Si no hace nada:** resiste, y la ciudad se va gastando.

### 7.6. Alguien que defiende Nuris

Un guardia como Idris, o Ashur si vino a ayudar.

- **Le llega:** el pedido de Miraz, cuando empieza el sitio.
- **Ve:** cada momento desde el muelle.
- **Decide:** pelear o no. Si pelea, su combate decide.
- **La corona de Miraz** queda para quien tenga motivos para recibirla. Hoy se la da a
  cualquiera que gane.

### 7.7. Alguien de afuera que quedó encerrado

- **Le llega:** que nadie puede salir por el puerto.
- **Decide:** ayudar a la ciudad, esconderse, escapar o pasarse al otro lado.
- **Ve:** escenas generales, para cualquiera en esa situación.

### 7.8. Cómo se elige lo que ve

En cada momento del asedio, el juego busca en este orden y muestra lo primero que encuentra:

1. una escena escrita para ese personaje;
2. una escena para su papel: el que ordena, el que lleva el asedio, el que gobierna la
   ciudad, el que pelea de un lado o del otro, el que quedó encerrado;
3. el menú simple del asedio, si tiene algo que decidir;
4. nada, si no está ahí.

**Por qué no se pisan:** hay un solo asedio, los momentos son suyos y en cada uno se muestra
una sola escena principal. Todo puede pasar el mismo día. Otros eventos narrativos pueden
sumar cambios, pero uno solo puede ponerse en lugar de lo que el asedio iba a hacer.

## 8. Los momentos: ¿es robusto lo que hay?

El usuario dudaba del código que hace que un evento narrativo suceda en distintos momentos.
Se revisó el 2026-12-31, leyéndolo y con una prueba temporal.

**Lo que está bien**
- Los momentos de un viaje saltan y en el orden correcto: empieza, entre dos lugares, llega,
  termina la acción, pasa el tiempo.
- Los cambios de cada paso se hacen enteros o no se hacen.
- Pasan las 44 pruebas de eventos.

**Lo que no alcanza**

| Problema | Consecuencia |
|---|---|
| El evento no sabe de qué acción se agarró | «Termina una acción» no dice cuál, ni quién la hizo, ni a quién, ni cómo salió. No se puede escribir «cuando alguien rescata a Tamin». |
| Solo se abren con las acciones del jugador | Un NPC puede viajar y ningún evento se entera. |
| Se puede sumar, pero no reemplazar | Lo que la acción iba a hacer, lo hace igual. |
| Al terminar un viaje, la fecha todavía es la de salida | En la prueba, llegó el 5 de febrero y el evento creía que era 31 de enero. |
| Un evento que cambia el grupo en medio de un viaje **termina el juego con un error** | Debería avisar al cargar el archivo, no cortar la partida. |

**Arreglado el mismo día,** menos una parte: ver §8.2.

**Conclusión:** la base sirve y no hay que rehacerla, pero todavía no soporta este diseño.
Reaccionar a la acción depende de los dos primeros puntos.

### 8.1. Lo que hace falta *(agregado mío)*

Que cada momento diga siempre lo mismo: **qué acción, quién la hace, sobre quién o dónde, en
qué punto va y cómo salió.** Igual para el jugador y para un NPC. Entonces se podría
escribir, con la forma solo para ilustrar:

```
Cuando: alguien rescata a Tamin
Cuando: empieza un asedio en Nuris
Cuando: está por caer Nuris
En lugar de: lo que haría el asedio
```

Los puntos de cada acción serían cuatro: antes de empezar, mientras dura, al terminar pero
antes de los cambios, y después. El tercero es el que permite reemplazar.

### 8.2. Lo que se hizo (2026-12-31)

- **El evento sabe qué acción fue, quién la hizo, sobre quién o dónde, y si se logró.** Se
  escribe `Cuando: alguien rescata a Tamin`, `alguien está por viajar a Nuris` o `alguien no
  logra robar algo`. Sirve para viajar, atacar, rescatar, robar y acampar.
- **Vale para los NPC.** Por ahora solo viajan.
- **Se pone en lugar de la acción** con `> la acción no ocurre`, antes de que empiece.
- **La fecha** ya es la del final cuando la acción termina.
- **Cambiar el grupo en medio de un viaje** lo corta ahí, sin error.

**Queda para el asedio:** ponerse en lugar de los cambios *al terminar*. En las acciones de
hoy los cambios ocurren durante el combate mismo, así que al final ya no hay nada que
reemplazar. El asedio se arma con ese momento desde el principio.

Cómo se escribe: [guía para escribir eventos](../guia-para-escribir-eventos.md).

## 9. Lo que falta decidir

1. **Declarar la guerra y firmar la paz.** *(Agregado mío: serían acciones generales, muy
   simples, para quien gobierna. Así la guerra la empieza alguien.)*
2. **Cuánto pesa el jugador.** *(Agregado mío: si pelea, su combate decide, aunque sea menos
   realista.)*
3. ~~**Si el jugador es quien recibe la orden.**~~ Decidido (2026-12-31): le llega como un mensaje
   y él decide.
4. ~~**Cómo viaja un NPC día a día.**~~ Decidido (2026-12-31): lugar por lugar, con su fecha en
   cada uno. Así siempre está en algún lugar y se lo puede cruzar.
5. **Qué puede hacer cualquiera que llega a un asedio ajeno.** *(Agregado mío: para empezar,
   sumarse a un bando o tratar de pasar.)*

## 10. El orden

El usuario pidió empezar por lo más básico, de lo que depende lo demás. El detalle es
*(agregado mío)*:

| | Qué | Por qué en ese lugar |
|---|---|---|
| 1 | ~~**Los momentos** (§8)~~ Hecho (§8.2) | Todo lo que reacciona a una acción depende de esto. |
| 2 | ~~**El evento en el mundo** (§4), probado con la guerra~~ Hecho (§4.1) | El asedio va a ser uno, y las relaciones apuntan a él. |
| 3 | ~~**Viajar,** para los NPC y los colectivos, con sus días~~ Hecho (§10.1) | La flota tiene que poder llegar. |
| 4 | ~~**Asediar** (§5), con el proceso de la ciudad que cambia de manos~~ Hecho (§5.4) | Usa los tres anteriores. |
| 5 | ~~**Dar órdenes**~~ Hecho (§10.2) | Tiene que haber algo que ordenar. |
| 6 | ~~**Los motivos**~~ Hecho (§3.2) | Tiene que haber acciones que pedir. |
| 7 | ~~**La guerra rehecha** (§6 y §7), en lugar de las fechas y las frases de hoy~~ Hecho (§6.1) | Usa todo. |

**Después:** los NPC que atacan, rescatan y roban, y el
[revisor de choques entre eventos](../pendientes/mejoras-futuras.md).

**Cómo se prueba:** la crónica que juega sola, una vez por cada caso de §7. En todos: ningún
error, Nuris y Zarabad con un solo gobernante cada una, y la guerra termina.

### 10.1. Viajar: lo que se hizo (2026-12-31)

- **Los NPC y las compañías van lugar por lugar,** y cada tramo tiene su fecha. El NPC solo usa
  el mismo viaje que el jugador, con sus dados. La compañía usa uno más simple: por mar si
  puede, y sin incidentes en el camino.
- **La flota sale el 1 de septiembre, pasa por las Aguas de Nuris y llega el 5.** «Los barcos
  frente a Nuris» ocurre al llegar, no en una fecha fija. «El asalto a Nuris» necesita que la
  flota esté ahí: ya no la pone el evento.
- **El viaje se corta** si muere quien lo lleva, o si un evento lo apresa o lo mueve.
- **Todo ocurre en orden de fecha.** Si una acción del jugador dura dos meses, en ese tiempo la
  flota sale, llega y ataca, cada cosa después de la otra.
- **Los eventos** pueden mandar a alguien de viaje, preguntar si está en camino y agarrarse de
  su llegada.

**Falta, para los pasos siguientes:** cruzarse con alguien en el camino todavía no tiene nada
propio; a quien va por mar solo se lo cruza quien también navega. Quedan frases con `aparece en`
en las escenas del jugador a bordo y en el traslado de Miraz preso: las reemplaza el asedio.

### 10.2. Dar órdenes: lo que se hizo (2026-12-31)

El usuario aprobó la propuesta: viajar, asediar y volver; quien la recibe obedece, salvo que un
evento lo complique; el jugador decide si la cumple; llega en el acto, aunque estén lejos.

- **Le puede ordenar algo** a otro quien lo tiene a su servicio: criado, guardia, esclavo, y los de
  ellos. Los dos tienen que estar vivos y libres.
- **La cumple con las acciones de siempre:** viaja con sus días y asedia con sus reglas. El
  asedio es en nombre del que ordenó.
- **El jugador también ordena:** «Dar órdenes», al acampar. Elige a quién, qué y dónde. Si el otro
  iba en su grupo, se va; cuando vuelve, se suma otra vez.
- **La guerra lo usa:** el 1 de septiembre, Zahrim le ordena a Dahran asediar Nuris. Con la tregua
  le ordena volver.

**Falta:**

- El jugador no se entera de cómo salió lo que ordenó, salvo que un evento lo cuente.
- No cumplir una orden no tiene consecuencias.
- ~~Si el jugador es Zahrim, la orden de septiembre la da el evento por él.~~ Hecho: es un motivo
  (§3.2).

## 11. Descartado

Propuestas del asistente que el usuario no quiso, o que se reemplazaron.

- ~~**El hecho como elemento:** un hecho sería un evento en el mundo ya terminado, y también
  lo dejarían los ataques, los rescates y los robos.~~ El usuario prefiere no tener hechos,
  mantener corta la lista de eventos en el mundo y que los eventos narrativos reaccionen a la
  acción (2026-12-31). Lo aprobaría si algún día fuera necesario. Si llegara a serlo, el
  problema que resolvía es este: el juego compara cómo está el mundo con cómo estaba, así que
  ve que Ashur está herido, pero no en qué ocasión lo hirieron.
- ~~**Primer paso:** el evento en el mundo.~~ Va segundo: antes van los momentos (§10).
