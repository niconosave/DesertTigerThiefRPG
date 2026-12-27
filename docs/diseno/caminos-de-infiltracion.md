# Caminos de infiltración y lo que el grupo sabe del lugar

| Campo | Valor |
|---|---|
| Estado | Las versiones 0.1 y 0.2 están aprobadas por el usuario (2026-12-26), con la dificultad de la cerradura cambiada por tipos. Los agregados de la 0.3 también están aprobados |
| Versión | 0.3: derribar puertas y tipos de cerradura (0.2: caminos de infiltración, puertas con llave y cerrajero, aspillera, vista en varios niveles y caminos según quién va en el grupo) |
| Fecha | 2026-12-26 |
| Técnica | [Contrato 20, caminos de infiltración](../tecnica/acciones/20-caminos-de-infiltracion.md) |
| Desarrollo | [PLAN-2026-102](../planes/pendientes/2026-12-26-102-caminos-de-infiltracion.md) |
| Desarrolla | La información contextual ([base, §8](./encuentros-espacio-planes-y-sistemas.md#8-información-contextual)), las recetas ([escenarios, §4.2](./encuentros-generacion-de-escenarios.md#42-asentamientos)) y la IA de las acrobacias ([acrobacias, §8](./acciones-acrobaticas.md#8-la-inteligencia-artificial-tiene-que-saber-usar-las-acciones)) |

## 1. Para qué es

Para que infiltrarse sea interesante. El grupo tiene que poder entrar
trepando una fachada, metiéndose por una ventana, nadando un foso o bajando
por la alcantarilla. Y tiene que elegir por dónde con lo que sabe del lugar y
con lo que saben hacer sus personajes.

En la prueba del 2026-12-26 pasó lo contrario:

- en sigilo, nadie trepó, saltó ni nadó;
- en el palacio, lo primero que hizo el grupo fue entrar a todas las casas;
- cada vez que entraron por la alcantarilla, alguien los estaba esperando.

Las causas, con el código revisado, están en el
[contrato 20, §3](../tecnica/acciones/20-caminos-de-infiltracion.md#3-por-qué-hoy-no-se-trepa-en-sigilo).

**Sobre el nombre.** La versión 0.1 hablaba de «entradas escondidas». El
usuario lo corrigió: «no es que hay entradas escondidas, es que hay caminos de
infiltración que son identificables para gente que tiene ojos de aventurero o
ojos de ladrón». La palabra «escondido» queda para los elementos escondidos de
verdad, que vienen más adelante (§12.2) *(agregado mío)*.

## 2. Las reglas del usuario

Tal cual las dijo el usuario (2026-12-26):

1. **La información de contexto es lo que entienden los personajes.** «Lo que
   estamos haciendo es una especie de resumen en el cual la forma en que
   manejamos las mecánicas del juego está representando la capacidad de los
   personajes para entender su entorno.»
2. **Marca tendencias, no verdades.** «Los flags simplemente marcan las
   tendencias de ciertos lugares, no una información que va a ser verdadera
   el 100% de las veces.»
3. **Primero los caminos de infiltración.** «Que el algoritmo de la
   inteligencia artificial que se infiltra busque estos flags primero antes de
   intentar encontrar otros caminos normales.»
4. **Para ojos de aventurero y para ojos de ladrón.** Los que ve cualquiera:
   «cualquier persona común y corriente puede identificar que se puede escalar
   por un muro». Los de ladrón: lugares «que solo van a poder ver personas con
   la característica ladrón». Y después: «usemos la clase».
5. **Los de ladrón se prefieren.** «Si el grupo puede ver los flags de
   infiltración de ladrones, van a preferir esos a los otros.»
6. **Se elige entre los conocidos.** «Ellos conozcan algunos de estos flags y
   elijan uno entre esos, no simplemente el que esté más cerca, porque quizás
   el que esté más cerca no es tan bueno como los otros.»
7. **Se conocen como cualquier información de contexto.** «Se van a conocer
   de la misma manera que cualquier información de contexto.»
8. **Ordenada por lo que importa.** «¿No podríamos tener alguna forma de
   ordenar la información que sea fácil de navegar las búsquedas según qué
   tan relevantes les sean?»
9. **La calle principal.** «Podríamos dar una información de que hay una
   calle principal y esa calle principal se conecta con el palacio. Así,
   cuando los personajes están revisando entre todas las puertas, ya saben
   que hay algunas puertas que están conectadas al palacio o a la calle
   principal y no tienen por qué ir una por la más cercana. Ahora, esto no
   quiere decir que tengan que saber todo. […] Lo que yo esperaría es que esa
   exploración suceda informada por la información contextual.»
10. **La alcantarilla es de ladrón.** «La entrada de la alcantarilla es algo
    bastante raro. Pensaría que tiene que ser una de esas entradas que son
    conocidas por un ladrón.»
11. **La alcantarilla no puede estar siempre vigilada.** «Me llama la
    atención que en el palacio tengan la alcantarilla tan bien vigilada.
    Quizás hasta esto tenga que hacer retoques en la receta de los distintos
    escenarios.»
12. **Se ve a quien trepa o nada.** «Se puede ver de igual forma a alguien que
    está trepando o nadando. No se vuelven invisibles al nadar.»
13. **Por la ventana, sin tirada.** «Para introducirse por una ventana no se
    hace un chequeo de trepar.»
14. **Con sentido común.** «Yo no quisiera que todos los escenarios se
    volvieran en una cosa que tiene un diseño extraño […] pero quizás haya
    algún que otro lugar donde introducir esas cosas.»
15. **La alarma al trepar, si es fácil.** «Ver a alguien trepando la pared del
    palacio dé una alarma. Pero no quiero hacer esto ahora, si nos va a
    costar. Solo si fuera fácil de hacer.»

Y en las dos vueltas siguientes (2026-12-26):

16. **Caminos, para ojos de aventurero o de ladrón.** «No es que hay entradas
    escondidas, es que hay caminos de infiltración que son identificables
    para gente que tiene ojos de aventurero o ojos de ladrón.»
17. **La alcantarilla, con llave.** «Si no hay ningún prisionero, entonces
    encuentro raro que pondrían tanto esfuerzo en vigilar algo de esa forma,
    por donde casi nadie pensaría en entrar. Se me ocurre que si hubiera un
    palacio donde tuvieran algo así, lo que harían normalmente es tener una
    puerta cerrada con llave que dé a la alcantarilla.» Y: «Ya no estaría el
    lugar vigilado de una manera extraña, pero al mismo tiempo no sería una
    cosa tan fácil como entrar y pasar de largo porque no hay nadie
    vigilando.»
18. **Forzar la cerradura es un chequeo.** «Simplemente armaríamos un
    chequeo. Sería una acción particular que para una persona normal sería
    dificilísimo. Pero para un ladrón sería más fácil. Y lo que podríamos
    hacer es darle a la puerta una dificultad. Que describa qué tan difícil de
    forzar es la cerradura. Entonces es cuestión de que ellos intenten abrir
    la puerta, hagan el chequeo. Si el chequeo sale bien, se abre la puerta,
    si no, no.»
19. **Cerrajero es una característica.** «En vez de que dependa de la clase
    de ladrón, podríamos crear una característica que se llame cerrajero, y
    eso es lo que le daría la capacidad al ladrón de poder intentar abrir la
    puerta que está cerrada.»
20. **Tres fallos y otro camino.** «Al igual que como pasa con la acción de
    trepar, si falla 3 veces dejan de intentar entrar por ahí y van por otro
    lado.»
21. **Trepar hasta un techo.** «Quisiera que se pueda trepar hasta un techo.»
22. **La aspillera.** «Si eso solía ser una ventana, entonces es también
    convertirlo en otro objeto de otro tipo y con eso lo arreglamos. Igual los
    fuertes pueden tener ventanas. Claro que en una muralla están armadas de
    tal forma de que son muy chicas para que alguien entre. Por lo tanto, lo
    que podríamos tener es un nuevo tipo de ventana que está armado de tal
    forma que le permite a alguien disparar flechas a través de él. Pero es
    demasiado angosto para que entre una persona.»
23. **Ver en varios niveles, si no pesa.** «¿Crees que ralentizaría mucho
    todo si les damos la capacidad de ver en varios niveles? Si no resultara
    ser muy pesado para nosotros en el procesamiento que ellos puedan ver en
    más niveles, pongámosle la capacidad para que vean más.»
24. **Según quién va en el grupo.** «Que nosotros armemos las flags de los
    contextos de los escenarios para que según los personajes que estén en el
    grupo del jugador se manejen de una forma distinta. Entonces, si el grupo
    va a rescatar a un prisionero a un campamento y los personajes del grupo
    son guerreros, entonces ellos no van a buscar infiltrarse mucho más que
    simplemente acercarse lo más posible y mandarse al combate. En cambio, si
    el grupo tuviera un ladrón, ellos van a saber identificar un camino que
    vaya por la parte de atrás del campamento, por donde no los vean, que sepa
    acercarse hasta el rehén desde un ángulo que no sea muy encontrable por
    los guardias. Entonces la forma en que armemos estos flags van a crear
    caminos prehechos que van a ser elegidos por los personajes según sus
    capacidades.»

Y en la vuelta siguiente (2026-12-26):

25. **Derribar la puerta.** «Que también esté la posibilidad de intentar
    derribar la puerta. Se me ocurre que sea una acción particular que haga un
    chequeo que normalmente tiene una dificultad alta pero no imposible, y que
    con cada intento genera un ruido que funciona igual que cuando alguien da
    la alarma. Y lo que provoca no es que un guardia de repente sabe que hay
    un enemigo cerca, sino que al escuchar el ruido mira en esa dirección para
    ver si está sucediendo algo. Quizás hasta lo puede ir a investigar.»
26. **Fuerte y maza dan bono.** «Si un personaje tuviera la característica
    fuerte, entonces tendría más chance de derribarla, tendría un bono. Y si
    tuviera una masa, también tendría un bono. No es necesario que nosotros
    establezcamos que ataca la puerta con la masa. Con aplicar el bono es
    suficiente. Se sobreentiende que estaría usando la masa.» Es la maza del
    equipo de combate.
27. **El carcelero, solo con prisionero.** «Si hay un prisionero, entonces el
    carcelero va a estar. Si no hay un prisionero, no va a estar.»
28. **Tipos de cerradura, uno por ahora.** «Preferiría, en vez de tener las
    opciones de cerradura sencilla, buena y muy buena, nombres particulares
    para tipos de cerraduras. Cerraduras de tipo pestillo, de llave con
    cilindro o con doble cilindro, de combinación, de guardas». Y: «Ahora creo
    que esto es un poco mucho para esta etapa inicial. Entonces se me ocurre
    que podemos elegir una sola de estas categorías y más adelante agregamos
    más. Lo que vamos a hacer es darles más conocimientos al ladrón. Entonces
    un ladrón con más conocimientos va a saber enfrentarse a esos otros tipos
    de cerraduras.»

**Aprobado por el usuario** (2026-12-26): explorar sin entrar a las casas
cuando el grupo sabe a qué recinto vino, y elegir el camino por una palabra de
qué tan vigilado suele estar
([contrato 20, §9](../tecnica/acciones/20-caminos-de-infiltracion.md#9-decisiones-abiertas),
puntos 6 y 7). Después, las quince propuestas de la versión 0.1: «Lo que yo
vi lo apruebo». Y las once de la 0.2: «Todo lo demás me parece bien», salvo
la dificultad en palabras, que pasa a tipos de cerradura (regla 28).

Lo que sigue marca con *(agregado mío)* lo que no dijo el usuario. La lista
completa de esos agregados está en §13.

## 3. Lo que el grupo sabe del lugar

El grupo no ve todo. Sabe tres cosas, como información de contexto:

1. **A qué recinto vino.** El recinto es el palacio, el fuerte, el
   campamento o el recinto del gran puerto: el lugar de quien manda ahí. Si
   el escenario no tiene recinto, como un descampado, esto no cambia nada.
2. **Adónde lleva cada puerta que ve** *(agregado mío, para la regla 9)*.
   Cuando el grupo ve una puerta o la boca de una calle, sabe si lleva al
   recinto, a una calle principal o a un lugar privado, como una casa. No
   sabe qué hay adentro: eso lo descubre al asomarse.
3. **Los caminos de infiltración que empiezan en lugares que ya vio** (regla
   7). Los de ojos de aventurero, siempre. Los de ojos de ladrón, solo si
   alguien del grupo es de la clase Ladrón. De cada camino sabe también qué
   hace falta para pasarlo: si cruza una puerta con llave, ~~un cerrajero~~
   forzarla con un cerrajero o derribarla (§6).

**Las calles principales** son las que llegan al recinto. Las marca la
receta, porque es la que sabe cómo armó el lugar. En el palacio, la avenida de
enfrente y las dos calles de los costados, la del norte y la del sur. Las
callejuelas del barrio y la avenida son, para el juego, una sola calle, la de
la entrada. Por eso la diferencia se nota en las puertas: las que dan a las
calles de los costados o al palacio importan; las de las casas, no.

En el gran puerto todo afuera es una sola calle, y en el fuerte y el
campamento no hay calles: lo de afuera es el terreno. Ahí no hace falta
marcar nada.

## 4. Explorar con lo que sabe

Cuando el grupo no conoce ningún camino que le sirva, explora. Ya está
aprobado que, si sabe a qué recinto vino, no entra a las casas ni a otros
lugares privados que no son del recinto.

Entre lo que queda, el orden es este *(agregado mío, para las reglas 8 y 9)*:

- **Desde afuera del recinto:**
  1. las calles principales, porque ahí empiezan los caminos;
  2. el recinto, por sus puertas: son los caminos normales;
  3. los demás lugares públicos, como un muelle.
- **Desde adentro del recinto:** primero el recinto, y después lo demás.

En cada paso del orden, va a lo más cercano.

## 5. Según quién va en el grupo

Regla 24. Los caminos los arma la receta, por tipo de lugar (§10). Son
caminos prehechos: el grupo no los calcula, elige entre los que conoce y puede
pasar. Lo que cambia según quién va:

- **Qué caminos conoce.** Los de ojos de aventurero, cualquiera. Los de ojos
  de ladrón, solo con alguien de la clase Ladrón.
- **Por cuáles puede pasar, y cómo.** ~~Una puerta con llave, solo con un
  cerrajero (§6).~~ Una puerta con llave se fuerza en silencio, si hay un
  cerrajero, o se derriba con ruido, y derribar es más fácil para alguien
  fuerte o con maza (§6).

El ejemplo del usuario, un rescate en el campamento:

- **Si son todos guerreros**, conocen los caminos de aventurero: cruzar el
  foso nadando o subir la barranca de la loma, lejos de los pasos. Del otro
  lado van hacia el rehén por el medio del campamento. Se acercan sin que los
  vean mientras pueden, y cuando los ven empieza la pelea. Si ya no hay paso
  sin que los vean, el jugador decide, como hoy, si van igual.
- **Si va un ladrón**, conoce además el camino «por detrás del corral»
  (§10.3). Rodea el campamento por afuera, lejos de los pasos que miran los
  centinelas, cruza la barrera detrás del corral y trepa el cerco por atrás.
  Llega al rehén sin pasar por el medio del campamento.

## 6. Puertas con llave: forzar o derribar

Reglas 17 a 20, 25, 26 y 28.

### 6.1. La puerta con llave

- **La puerta con llave.** Algunas puertas tienen la llave echada. Para el
  grupo no se abren como las demás: hay que forzar la cerradura o derribar la
  puerta.
- ~~**La dificultad, en palabras** *(agregado mío)*. Cada cerradura dice qué
  tan difícil es de forzar: «cerradura sencilla», «cerradura buena» o
  «cerradura muy buena». Los números van en el contrato.~~ El usuario
  prefirió tipos de cerradura (regla 28).
- **El tipo de cerradura** (regla 28). Por ahora hay uno solo, la **cerradura
  de guardas** *(elección mía: es la más antigua de la lista, la de los
  palacios y las fortalezas, y la que se abre con ganzúa)*. Para un cerrajero
  sale una vez de cada dos *(agregado mío)*. Los otros tipos, y los
  conocimientos del ladrón para enfrentarlos, vienen después (§12.4).
- **Los del lugar tienen la llave** *(agregado mío; aprobado)*. Para ellos es
  una puerta como cualquiera.
- **Dónde hay en esta versión.** La reja de la alcantarilla del palacio
  (regla 17). Y una reja nueva donde la alcantarilla del gran puerto sube al
  malecón *(agregado mío, aprobado: la regla dice «normalmente»)*. Las dos
  tienen cerradura ~~buena y sencilla~~ de guardas.

### 6.2. Forzar la cerradura

- **Quién puede intentarlo.** Solo quien tiene la característica
  «cerrajero» (regla 19). No depende de la clase: puede haber un ladrón que no
  sea cerrajero, o un cerrajero que no sea ladrón. Es *lectura mía*, aprobada,
  que quien no es cerrajero no lo intenta: «le daría la capacidad… de poder
  intentar». Quien no es cerrajero puede derribar la puerta (§6.3).
- **El chequeo** (regla 18). Cada intento es una tirada contra la dificultad
  de la cerradura, y lleva un pulso, como cada trepada. Si sale bien, la
  puerta se abre. Si no, sigue cerrada.
- **Tres fallos** (regla 20). Con tres fallos seguidos, el grupo deja ese
  camino y va por otro, igual que al trepar.
- **El ruido** *(agregado mío; aprobado)*. Forzar no hace ruido. Cuando la
  puerta se abre, suena como cualquier puerta que se abre: la oyen los
  guardias que hoy la oirían.

### 6.3. Derribar la puerta

- **Quién puede intentarlo.** Cualquiera (regla 25). La dificultad es alta,
  pero no imposible: sale una vez de cada cinco *(número mío)*.
- **Los bonos** (regla 26). Ser fuerte da un bono, y llevar una maza da otro.
  Con uno de los dos, sale dos veces de cada cinco; con los dos, tres de cada
  cinco *(números míos)*. La característica «fuerte» ya existe, y su
  descripción dice: «cada acción determina si considera esta cualidad». La
  maza ya es un arma del equipo: la lleva el guerrero pesado.
- **El ruido de cada golpe** (regla 25). Cada intento, salga o no, se oye
  hasta donde llega el grito de alarma de un guardia. Quien lo oye no se
  entera de que hay un enemigo: se vuelve hacia el ruido, va a mirar, mira
  alrededor y, si no ve a nadie, vuelve a su rutina. Es lo que hoy ya hace un
  guardia cuando oye una puerta. *Lectura mía*: como un grito, el golpe
  despierta a quien duerme a ese alcance.
- **Tres fallos** *(agregado mío)*. Como al trepar y al forzar: con tres
  fallos seguidos, el grupo deja ese camino.
- **La puerta derribada** *(agregado mío)*. Queda abierta para siempre: ya no
  se puede cerrar ni trabar.
- **Golpear cuando no hay nadie cerca** *(agregado mío)*. Hoy, cuando el
  grupo va en silencio, evita abrir una puerta que oiría un guardia: lo toma
  como quedar a su vista, porque el guardia viene a mirar. El golpe se toma
  igual, con el alcance del grito. Así, el grupo espera a que el guardia se
  aleje antes de golpear, como espera para cruzar delante de él.

### 6.4. Quién abre y qué camino se elige

- **Quién abre** *(agregado mío)*. Si el plan tiene un cerrajero que puede
  actuar, la fuerza él, en silencio. Si no, la derriba el más apto: el de más
  bono y, entre iguales, el más cercano. Es lo que ya hacen los chequeos del
  viaje, que eligen al más apto. Los demás esperan detrás.
- **Primero en silencio** *(agregado mío)*. Al elegir, primero van los caminos
  que se pasan sin ruido: sin puerta con llave, o con una que se fuerza.
  Después, los que hay que derribar. Es una excepción a propósito a la regla
  5: un camino de ladrón que hay que derribar queda detrás de uno de
  aventurero que se pasa en silencio, porque golpear una reja delata más que
  trepar una pared.
- ~~**Solo con un cerrajero** *(agregado mío)*. El grupo elige un camino con
  llave solo si tiene un cerrajero que puede actuar.~~ Con derribar,
  cualquier grupo puede pasar una puerta con llave.
- **Fuera del camino elegido** *(agregado mío; aprobado)*, una puerta con
  llave es para el grupo como una pared, y no la intenta.

### 6.5. En el contenido

Cerrajero es una característica nueva del catálogo. Hoy nadie la tiene. Para
la prueba jugable, el usuario elige a quién dársela, como la clase Ladrón.
«Fuerte» y la maza ya existen.

## 7. Entrar por un camino de infiltración

### 7.1. Qué es

Un camino de infiltración va de afuera hacia adentro del recinto por donde,
según cómo está armado el lugar, se vigila poco. Puede trepar, meterse por
una ventana, saltar, nadar, forzar una puerta con llave o simplemente
caminar, como la alcantarilla.

Marca una tendencia, no una verdad (regla 2). La receta lo pone donde espera
poca vigilancia, pero no calcula qué van a hacer los guardias: a veces uno va
a mirar justo ahí.

Cada camino trae una palabra de qué tan vigilado suele estar:

- «a veces vigilado»;
- «poco vigilado»;
- «casi nunca vigilado»: los de ojos de ladrón son siempre así.

### 7.2. Elegir

El grupo elige, entre los que conoce y puede pasar, el menos vigilado y, entre
iguales, el más cercano. Con un ladrón, si conoce uno de ladrón, elige ese;
sin ladrón, elige peor, porque no los conoce. Así se cumplen las reglas 5 y 6.

**Elige una vez** *(agregado mío)*. Decide con lo que sabe en ese momento y
no cambia de idea en el camino. Si ese camino no sale, elige otro con lo que
sepa entonces, que puede ser más.

### 7.3. Pasar

- Cada uno va al comienzo del camino y pasa cuando le toca: uno detrás de
  otro, sin separarse a propósito.
- En sigilo se trepa, se salta y se nada solo sobre el camino elegido. En el
  resto, el grupo sigue caminando como hoy.
- Cada trepada y cada salto tienen su tirada, como siempre. La ventana no
  (regla 13).
- En una puerta con llave, el cerrajero la fuerza o, si no hay, el más apto
  la derriba, y los demás esperan detrás (§6.4).

### 7.4. Si no sale

Se descarta el camino y se prueba el siguiente en dos casos:

- si vence la espera: por ejemplo, una ronda que no se va;
- si alguien que todavía no pasó ya no puede: tres fallos seguidos trepando,
  saltando, forzando la cerradura o derribando la puerta.

**Si el grupo queda partido** *(agregado mío)*, los que ya pasaron siguen con
el plan adentro, y los demás van a otro camino. Pasa poco: trepar un nivel
falla una vez de cada diez, y fallar tres seguidas es mucho más raro.

Sin caminos para probar, el grupo sigue por los caminos normales. Recién ahí
puede llegar «sin paso oculto», y el jugador decide como hoy.

## 8. Lo que ven y hacen los guardias

### 8.1. Ver en varios niveles

Reglas 12 y 23. Hoy cada uno ve solo a su misma altura. El usuario pidió que
vean en varios niveles, si no resulta pesado:

- desde el camino de ronda se ve el terreno de enfrente;
- desde la loma del campamento se ve el anillo de abajo;
- desde la calle se ve a quien trepa una fachada de esa calle;
- desde un puente se ve a quien nada en el foso, si lo tiene adelante;
- nadie ve a través de un piso ni de un muro: desde el patio no se ve a quien
  trepa el muro por afuera.

Vale para todos los que miran, no solo para los guardias: el grupo también ve
así a un guardia que trepa.

**Cómo se decide** *(agregado mío)*. Primero se prueba y se mide. Si el pulso
medio sube menos de un 15 % en el palacio, el fuerte y el gran puerto, queda.
Si sube más, la medición vuelve al usuario, y mientras tanto queda la forma
más simple, que ya estaba en la versión 0.1: quien está colgado de una pared
o nadando se ve como si estuviera parado al pie de la pared o en la orilla, y
un guardia lo ve si, a su propia altura, ve esa misma columna.

**Descubrir lugares, a la propia altura** *(agregado mío)*. Lo que cambia es
ver a las personas. El grupo sigue descubriendo los lugares mirando a su
propia altura, como hoy: es lo que más se calcula y no hace falta para esta
regla.

### 8.2. La alarma

Hoy, que un guardia vea al grupo da la alarma si desconfía de quiénes son, o
si los ve en un lugar privado. Adentro del recinto, verlos ya alcanza. Por
eso quien entra saltando y cae adentro no necesita una regla propia.

Quien trepa la fachada del palacio está sobre la calle, que es pública. Para
la regla 15 queda la versión fácil, que el usuario no objetó: **ver a alguien
colgado de una pared da la alarma, también sobre la calle**. Vale para
cualquier pared de la ciudad. Hacerlo solo para el palacio cuesta más, porque
el juego no sabe de quién es cada pared.

### 8.3. La guardia no se para en los caminos de ladrón

*(Agregado mío, para las reglas 10 y 11; aprobado.)* Hoy los guardias se
reparten como cartas. Los primeros van a las entradas del recinto, que son
todas las que se caminan. En el palacio, la reja entre la alcantarilla y el
calabozo cuenta como una de ellas. En un rescate, además, el carcelero cuida
todos los accesos del calabozo, y la reja es uno. Por eso siempre había
alguien.

La propuesta: **ningún guardia se queda fijo en la puerta, la reja o la
escalera por donde un camino de ladrón cruza al recinto**. Las rondas pueden
pasar. ~~Y el carcelero sigue en su calabozo.~~

**El carcelero sí** *(agregado mío, lectura de la regla 17; el usuario lo
confirmó con la regla 27)*. El usuario encuentra raro vigilar la alcantarilla
«si no hay ningún prisionero». Con un prisionero, cuidar el calabozo tiene
sentido: en un rescate, el carcelero sigue cuidando todos sus accesos, también
la reja. Sin prisionero no hay carcelero, como hoy. La palabra del camino no
cambia, porque es una tendencia (regla 2): el grupo lo ve al llegar, espera
y, si el carcelero no se va, prueba otro camino o pelea.

## 9. La ventana y la aspillera

Regla 13:

- trepar la fachada hasta la ventana es trepar, con su tirada en cada nivel;
- meterse por la ventana es un paso sin tirada: de la pared de afuera al piso
  de adentro, o al revés, y no puede fallar;
- caminando, por una ventana se sigue sin pasar.

Como es una regla, vale para todas las ventanas, no solo para las de los
caminos de infiltración. En sigilo se usa solo en el camino elegido; después
de la alarma, cualquiera puede meterse o escaparse por una ventana. Quien no
puede trepar, como quien carga a alguien, pasa solo si hay piso de los dos
lados.

**La aspillera** (regla 22). En la ciudadela del fuerte, la galería de tiro
está separada del zaguán por aspilleras, que su diseño describe como «un
antepecho que deja tirar pero no pasar». Hoy están hechas con el mismo objeto
que las ventanas, así que la regla nueva las dejaría pasar. ~~Pasa a ser un
adorno propio, que se ve igual y no deja pasar.~~ Pasa a ser lo que pidió el
usuario: un tipo nuevo de ventana, angosta, por la que se ve, y más adelante
se podrá tirar flechas, pero no entra una persona.

**Se ve distinta** *(agregado mío)*. Para que el jugador sepa que por ahí no
se pasa, la aspillera tiene su propio carácter, por ejemplo «┊» en cian, al
lado del «░» de la ventana. Se puede cambiar en el archivo de adornos.

## 10. Catálogo: los caminos de cada receta

Solo donde la receta ya tiene, con sentido común, ese tipo de lugar (regla
14). Nada se construye solo para que haya un camino. Si el plano de una
semilla no lo da, no hay.

Un criterio para repartir *(agregado mío, a partir de la regla 4)*: es para
ojos de ladrón si algo de adentro tapa la vista de los guardias, o si hace
falta saber cómo funciona el lugar. Es para ojos de aventurero si es lo que se
le ocurre a cualquiera: un muro, una ventana, cruzar un foso lejos del puente.

Todos los números de abajo son los de las reglas de hoy. Trepar un nivel sale
nueve veces de cada diez; un salto de tres casillas, tres de cada cuatro; uno
de cuatro, seis de cada diez. Caer de cuatro niveles o menos no lastima.

### 10.1. Palacio

| Camino | Ojos | Palabra | Cómo es | Entrega |
|---|---|---|---|---|
| Ventana de los aposentos | De aventurero | Poco vigilado; a veces, si queda cerca de la puerta de servicio | Su diseño ya preveía ventanas en la fachada del primer piso. Se trepan tres niveles desde una calle de costado, sin lastimarse si se cae, y se entra a los aposentos. De ahí, una escalera baja a la sala de honor, y a veces el tesoro está arriba | Primera |
| Alcantarilla | De ladrón (regla 10) | Casi nunca vigilado | Ya existe. Se baja desde la calle del costado, se camina por el canal y se fuerza o se derriba la reja, que tiene llave: cerradura ~~buena~~ de guardas (§6). Del otro lado está el calabozo. Su escalera sube, tres veces de cada cuatro, al cuerpo de guardia, donde de noche duermen los guardias. En un rescate, el carcelero cuida la reja (§8.3) | Primera |
| Muro del ala de un piso | De aventurero *(agregado mío)* | Poco vigilado | Del otro lado, el ala sin primer piso. Se trepa el muro por afuera y se baja trepando por adentro a una sala. Es alto, pero de ningún punto se cae más de cuatro niveles. Si el tesoro no está arriba, una de esas salas es la cámara del tesoro, que por dentro solo se abre desde la sala de honor | Segunda |
| Del techo de la casa de enfrente | De ladrón (ejemplo del usuario) | Casi nunca vigilado | Se sube a la terraza de una casa de dos pisos, por su escalera o trepando (regla 21), se salta la avenida hasta el tope del muro del palacio y se baja trepando al primer piso. El salto es de cuatro casillas: si falla, cae a la avenida y se lastima. Solo si hay una casa así frente al ala del primer piso | Segunda |

Las ventanas van solo en la fachada del primer piso que da a la calle de
costado, lejos de las dos escaleras de adentro. La semilla elige cuántas, de
una a tres *(agregado mío)*.

### 10.2. Fuerte

| Camino | Ojos | Palabra | Cómo es | Entrega |
|---|---|---|---|---|
| Tramo de muralla | De aventurero | A veces vigilado: por arriba caminan los guardias | Su diseño ya decía «más adelante, escalar la muralla será otra forma de entrar». Se trepa por afuera, lejos de las torres y de la puerta, y se entra al camino de ronda por el hueco entre dos almenas | Primera, con el arreglo de trepar (§11) |
| La poterna | De ladrón *(agregado mío)* | Casi nunca vigilado | Ya existe, y su diseño la llama «chica y escondida». Queda frente a la poterna trasera de la ciudadela, que es su punto débil a propósito | Primera |
| Muralla con un edificio detrás | De ladrón *(agregado mío)* | Casi nunca vigilado | Donde las barracas, la cocina, la armería o el establo están pegados a la muralla. Desde el camino de ronda se baja sobre la pared del edificio y adentro, sin bajar por las escaleras, que se ven desde el patio | Segunda |

### 10.3. Campamento

| Camino | Ojos | Palabra | Cómo es | Entrega |
|---|---|---|---|---|
| Cruzar el foso nadando | De aventurero | Poco vigilado | Lejos de los puentes, que es donde miran los centinelas | Primera |
| Subir la barranca de la loma | De aventurero | Poco vigilado | Lejos de los pasos: un solo nivel | Primera, con el arreglo de trepar (§11) |
| Por detrás del corral | De ladrón (ejemplo del usuario, regla 24) | Casi nunca vigilado | El corral de los prisioneros está contra la barrera, en un extremo del campamento, y su puerta da a la fogata. Se rodea el campamento por afuera, por donde no miran los centinelas de los pasos, se cruza la barrera detrás del corral (nadando el foso o trepando la barranca de la loma) y se trepa el cerco por atrás, que tiene dos niveles. Se llega al rehén sin pasar por el medio del campamento. Solo si ningún paso queda cerca *(la forma es agregado mío)* | Primera *(agregado mío)* |
| Saltar el barranco | De aventurero | Poco vigilado | Mide dos casillas: es un salto de tres | Después: primero hay que ver qué pasa al caer al fondo (§11) |
| Detrás de una tienda | De ladrón *(agregado mío)* | Casi nunca vigilado | El tramo de la barrera que una tienda tapa desde la fogata. La receta sabe dónde puso cada tienda | Segunda |

Su diseño ya decía «más adelante, trepar, saltar o nadar podrían abrir otros
caminos». Cuando la barrera es el barranco, que queda para después, «por
detrás del corral» tampoco se pone en la primera entrega.

### 10.4. Gran puerto

| Camino | Ojos | Palabra | Cómo es | Entrega |
|---|---|---|---|---|
| Alcantarilla | De ladrón (regla 10) | Casi nunca vigilado | Ya existe. Baja del callejón, pasa por debajo del muro y de un depósito, y sube al malecón, que es el lugar expuesto. Donde sube, una reja con llave: cerradura ~~sencilla~~ de guardas (§6) *(agregado mío; aprobado)* | Primera |
| Muro de un depósito | De aventurero | Poco vigilado | Todo el muro tiene edificios pegados por dentro. Lejos del portón, se trepa y se baja al depósito: al entrepiso, si tiene, o entre las pilas de carga | Primera |
| Muro de la terraza de la aduana | De aventurero *(agregado mío)* | A veces vigilado: está junto al portón y la terraza mira al malecón | Se trepa y se baja a la terraza del primer piso, al lado del despacho del jefe de aduana. Su diseño puso al aduanero arriba «para que haya que subir» | Primera |
| Nadar desde afuera | — | — | Hoy el agua no llega a afuera del muro, que va de borde a borde. Su diseño lo dejó para más adelante | Después |

**La alcantarilla deja de ser del recinto** *(agregado mío; aprobado)*. Hoy,
en el gran puerto, la alcantarilla cuenta como parte del recinto, y en el
palacio no. Si fuera del recinto, el grupo la exploraría como un camino
normal, sin ladrón. Queda como en el palacio: es de la ciudad.

### 10.5. Primera entrega

La primera entrega es lo que alcanza para probar el palacio, y después las
demás recetas con lo más simple de cada una:

- el palacio: las ventanas y la alcantarilla, con su reja con llave;
- el gran puerto: la alcantarilla, con su reja con llave, y los dos muros;
- el fuerte: la poterna y el tramo de muralla;
- el campamento: el foso, la loma y por detrás del corral.

Lo demás queda para una segunda entrega, después de la prueba jugable.

## 11. Problemas encontrados al revisar el código

1. **No se puede trepar hasta arriba de un techo ni del camino de ronda.** La
   regla de trepar solo agarra muros que llegan hasta arriba. Si el tope es
   un piso, como el techo de una casa, el camino de ronda sobre la muralla o
   la loma del campamento, nadie puede subir. El diseño de acrobacias ya dice
   que desde la parte superior de la pared «puede pasar al techo». En la
   prueba, las trepadas fueron todas a tapias y cercos bajos. **Propuesta**
   *(agregado mío; el usuario lo pidió después, regla 21)*: el borde de un
   piso que está sobre un muro o sobre la tierra se agarra como la pared.
   Hace falta para la muralla del fuerte y la loma. Suma lugares para trepar
   en todos lados, así que se mide la lentitud antes de seguir.
2. **El barranco del campamento no tiene fondo.** Es aire hasta abajo de
   todo. Quien cae ahí, por un salto fallido, quedaría sin piso ni pared,
   sin poder moverse. Hay que verificarlo con una prueba. Si es así, se
   propone el arreglo en su documento antes de usar el barranco como camino.
3. **Desde arriba no se ve lo de abajo.** Un centinela en el camino de ronda
   no ve a quien cruza el terreno despejado frente a la muralla, y en la loma
   del campamento no se ve el anillo de abajo. ~~Es un límite de hoy y queda
   para un plan propio.~~ Lo resuelve la vista en varios niveles (§8.1), si
   la medición la deja.
4. Los dos de antes siguen anotados: el guardia incapacitado que «se cae» en
   cada pulso ([revisión de acrobacias, hallazgo 11](../tecnica/acciones/revision-acrobacias-2026-12-26.md))
   y el grupo trabado en la ciudad
   ([contrato 14, §9](../tecnica/acciones/14-planes-con-logica-propia-y-decisiones.md#9-errores-registrados-para-mirar-después)).

## 12. Más adelante

### 12.1. La reunión antes del combate

La idea del usuario, para después: antes del combate, el grupo se reúne,
elige qué equipo lleva y arma un plan. Mira por dónde entrar, discute qué
camino es más peligroso o mejor, le pregunta al jugador y recién ahí empieza.
«Para cuando ellos empiecen va a tener sentido de que conozcan cierta
información del lugar. Pero eso va a venir para después.»

Este diseño la deja preparada. Lo que el grupo sabe al empezar (el recinto,
las calles principales y los caminos que conoce, cada uno con su palabra) es
lo que la reunión le mostraría al jugador. La elección que hoy hace el plan
solo es la misma que el jugador podría hacer ahí.

### 12.2. Elementos escondidos

La idea del usuario, para un desarrollo futuro: «Vamos a inventar elementos
escondidos. Cosas como pasajes ocultos, puertas ocultas, tanto para pasar a
través de paredes, ¿no? Una pared que tiene una puerta que está disfrazada y
que parece una pared, como en el piso. Es una compuerta del piso que está
oculta. Y las habilidades del ladrón van a ser necesarias para poder descubrir
esas cosas ocultas. Pero eso lo vamos a ver después.»

No entra en este plan.

### 12.3. Por los techos

La idea del usuario, para después: «los grupos podrían incluso moverse por los
techos y saltar de un techo a otro si estuvieran, por ejemplo, huyendo de una
persecución de los guardias. Les sería más fácil evadirlos, porque si los
guardias no son tan buenos para trepar como ellos, podrían escapar más
fácilmente.»

Trepar hasta un techo (§11, punto 1) es el primer paso. Hoy todos trepan
igual de bien, así que guardias peores para trepar piden un diseño propio
*(nota mía)*.

### 12.4. Más tipos de cerradura

La idea del usuario, para después (regla 28): cerraduras de pestillo, de llave
con cilindro o con doble cilindro, de combinación y de guardas, y «darles más
conocimientos al ladrón. Entonces un ladrón con más conocimientos va a saber
enfrentarse a esos otros tipos de cerraduras». Esta versión trae solo la de
guardas.

## 13. Lo que agregué, para aprobar

**Versión 0.1, aprobadas por el usuario** (2026-12-26: «Lo que yo vi lo
apruebo»):

1. **Adónde lleva cada puerta** (§3): la forma de la regla 9. El grupo sabe
   si una puerta lleva al recinto, a una calle principal o a un lugar
   privado, sin saber qué hay adentro.
2. **El orden de explorar** (§4): desde afuera, primero las calles
   principales; desde adentro, primero el recinto.
3. **Elegir una vez** (§7.2): no cambia de idea en el camino.
4. **El grupo partido** (§7.4): los que pasaron siguen; los demás van a otro
   camino.
5. **La guardia no se para en los caminos de ladrón** (§8.3). Cambia en un
   rescate: el carcelero sí (punto 7 de abajo).
6. ~~**El antepecho del fuerte, adorno propio** (§7).~~ Lo reemplaza la
   aspillera que pidió el usuario (regla 22, §9).
7. **El criterio para repartir los de aventurero y los de ladrón** (§10).
8. **Cuántas ventanas y dónde** (§10.1).
9. **Muro del ala de un piso**, en el palacio (§10.1).
10. **La poterna, de ladrón** (§10.2).
11. **Muralla con un edificio detrás**, en el fuerte (§10.2).
12. **Detrás de una tienda**, en el campamento (§10.3).
13. **Muro de la terraza de la aduana**, en el gran puerto (§10.4).
14. **La alcantarilla del gran puerto, fuera del recinto** (§10.4).
15. **Trepar hasta arriba de un techo** (§11, punto 1). El usuario lo pidió
    (regla 21).

**Versión 0.2, aprobadas por el usuario** (2026-12-26: «Todo lo demás me
parece bien»), salvo la primera:

1. ~~**La dificultad en tres palabras**: cerradura sencilla, buena o muy
   buena (§6).~~ La reemplazan los tipos de cerradura (regla 28).
2. **Solo el cerrajero lo intenta**: es mi lectura de las reglas 18 y 19
   (§6.2).
3. **Los del lugar tienen la llave** (§6.1).
4. **Forzar no hace ruido**; abrir suena como cualquier puerta (§6.2).
5. ~~**Un camino con llave, solo con un cerrajero** que puede actuar.~~ Con
   derribar, cualquier grupo puede pasarlo (§6.4). Fuera del camino elegido,
   una puerta con llave es para el grupo como una pared.
6. **La reja con llave del gran puerto**~~, y qué cerradura tiene cada
   reja~~ (§6.1 y §10.4).
7. **El carcelero sigue en la reja en un rescate** (§8.3). El usuario lo
   confirmó (regla 27).
8. **Cómo se decide la vista en varios niveles**: se mide, con el 15 % como
   límite, y la forma simple queda de respaldo (§8.1).
9. **El grupo descubre los lugares a su propia altura** (§8.1).
10. **La aspillera se ve distinta de la ventana** (§9).
11. **Por detrás del corral**: cómo se arma y que vaya en la primera entrega
    (§10.3).

**Versión 0.3, aprobadas por el usuario** (2026-12-26, «Esto me parece bien»; ocho):

1. **La cerradura de guardas** es el primer tipo, y para un cerrajero sale
   una vez de cada dos (§6.1).
2. **Los números de derribar**: sale una vez de cada cinco; dos, con fuerte o
   con maza; tres, con las dos (§6.3).
3. **Derribar también se deja con tres fallos seguidos** (§6.3).
4. **El golpe despierta a quien duerme** a su alcance, como un grito (§6.3).
5. **La puerta derribada queda abierta para siempre** (§6.3).
6. **Quién abre**: el cerrajero fuerza; si no hay, derriba el más apto
   (§6.4).
7. **Primero en silencio**: los caminos que hay que derribar van después,
   aunque sean de ladrón (§6.4).
8. **Golpear cuando no hay nadie cerca**: el grupo espera a que el guardia se
   aleje antes de golpear (§6.3).

El resto del catálogo ya estaba en el contrato 20, o lo preveían los
diseños de cada receta. Las palabras de vigilancia de cada camino también
son mías, con el criterio ya aprobado.
