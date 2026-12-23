# Combate en capas: diseño del refactor del encuentro

| Campo | Valor |
|---|---|
| Estado | Propuesta; pendiente de revisión externa y del visto bueno del usuario |
| Versión | 0.2 |
| Fecha | 2026-12-16 |
| Alcance | Cómo está armado por dentro el motor de encuentros (mundo, conocimiento, cálculo compartido y reglas del pulso) y cómo lo usa la inteligencia artificial. No cambia cómo se juega |
| Técnica | [Contrato 16](../tecnica/acciones/16-combate-refactor-en-capas.md) |
| Rama | `refactor/combate`, creada desde `feature/attack-n-rescue-actions` en `f66bb24` |
| Antecedentes | PLAN-2026-081, 082 y 083 (borradores del usuario, todavía fuera del repositorio) |

## 1. Problema

### 1.1 Lo que se mide

Con la gente real de la misión, el escenario «Calles, barrio ordenado, sin
agua» (48 × 59 × 16 casillas, 23 fichas, 298 elementos, 114 conexiones y 42
espacios) tarda entre 250 y 300 ms por pulso, con picos de más de 550 ms, y
entre 770 y 850 ms en generarse. El palacio, el barrio viejo y la ciudad con
río andan por valores parecidos.

En una copia de prueba, un filtro rápido (saltear las columnas del mapa que no
tienen elementos) bajó el pulso a unos 110 ms y la generación a unos 280 ms,
con resultados idénticos. Sirvió para saber dónde está el problema, pero es un
parche: alivia una de las cuatro causas de abajo y deja las otras tres.

### 1.2 Las cuatro causas

La lentitud no viene de una función mal escrita. Viene de cuatro decisiones de
base, y cada una hace que el costo crezca a medida que crece el juego.

1. **El mundo no sabe qué hay en cada casilla.** Para responder «¿hay un
   obstáculo acá?» se recorre la lista entera de elementos; para «¿en qué
   espacio cae esta casilla?», la lista de espacios; para «¿qué escalera sale
   de acá?», la lista de conexiones. Cada pregunta cuesta tanto como cosas
   tiene el escenario, y la inteligencia artificial (IA) hace cientos de miles
   por pulso: unas 870.000 sobre obstáculos y puertas y 127.000 sobre espacios.
   Un escenario con más cosas hace más cara cada pregunta, y uno más grande hace
   más preguntas: el costo crece por los dos lados. Viene del paso a escenarios
   3D (2026-11-25), que guardó las cosas en listas, sin un índice por casilla.

2. **El conocimiento se fabrica copiando el mundo.** Para que un personaje
   razone solo con lo que sabe, se arma una copia del encuentro entero, se
   reescriben sus 45.000 casillas con lo que el grupo recuerda y se sacan del
   tablero las fichas que no conoce. Se hace unas 8 veces por pulso. Con el
   filtro puesto, se lleva 47 de los 111 ms del pulso (el 42 %). Copiar en sí es
   barato (0,23 ms); lo caro es rearmar las casillas. Además, la copia casi
   siempre da lo mismo: todo el grupo comparte la memoria y los guardias
   conocen el lugar entero. Con más facciones o con visión por personaje, ese
   costo se multiplicaría por cada una.

3. **Todo se recalcula desde cero, varias veces por pulso.** El grafo de
   movimiento de cada bando se rearma unas 3 veces por pulso desde 10 lugares
   del código, y cada vez fabrica el conocimiento de nuevo. El mapa de peligro
   se vuelve a calcular en la app solo para dibujarlo (12 ms). La memoria del
   grupo recorre todas las casillas en cada pulso (12 ms). Las rutas se borran
   y se rehacen en cada pulso, y para elegir un solo paso se copia un mapa de
   rutas entero. Hay contadores pensados para no repetir cálculos
   (`revision_geometria` y `revision_conocimiento`), pero nada los usa.

4. **Estructuras lentas por costumbre.** Hay 53 mapas ordenados por posición
   (`BTreeMap` y `BTreeSet`), probablemente elegidos para que el resultado sea
   siempre el mismo con la misma semilla. Ese determinismo se puede tener con
   vectores indexados por casilla, que son mucho más rápidos.

### 1.3 Lo que no es un problema

- **No es código espagueti.** De los 66 campos del encuentro, solo 15 se tocan
  desde 5 archivos o más. Lo que sí hay son funciones muy largas: la que
  resuelve el pulso tiene unas 400 líneas, y hay otras de entre 160 y 235. Eso
  se ordena con la capa de reglas (sección 8).
- **Ver es barato.** En el palacio, los 237 conos de visión de un pulso cuestan
  unos 2 ms. La visión por personaje es viable; lo caro sería fabricar un
  conocimiento por personaje, que es justamente lo que este diseño elimina.
- **Las decisiones de juego no son problemas de arquitectura:** que haya dos
  bandos, o que en un pulso se pueda trepar un nivel, saltar o disparar.

### 1.4 Un error encontrado de paso

Abrir una puerta y pasar toma dos pulsos: moverse hacia una puerta cerrada se
convierte en abrirla. Las búsquedas no coinciden con eso:

- el mapa de peligro y la postura tratan la puerta cerrada como una pared;
- las rutas comunes le cuentan dos pasos (coincide);
- las rutas sigilosas le cuentan un costo de 14, pero un solo pulso de tiempo
  (no coincide).

Pasa porque cada búsqueda define sus propios costos. El diseño lo resuelve
poniendo el costo de cada paso en un solo lugar (sección 5.5), en una etapa
propia, porque cambia resultados (sección 11).

## 2. Qué se busca

El criterio es el del usuario: **el combate tiene que poder lograr más o menos
lo mismo que logra hoy**: los caminos, el mapa de peligro, pasar por el borde
del cono de visión, esperar el momento justo. A eso se suma:

1. **Rendimiento.** Pulso de 25 ms o menos en el peor escenario actual al
   terminar la etapa 3, con la meta de 10 ms al final; generación de 300 ms o
   menos. El Descampado no empeora.
2. **Que el costo no crezca con lo que viene:** más fichas, más facciones,
   visión por personaje, ciudades más grandes y mecánicas nuevas.
3. **Que la IA consulte en vez de analizar:** información táctica ya calculada
   en el mapa, como un paso defendible con sus rutas de huida o los momentos
   en que una puerta queda sin vigilar.
4. **Un código ordenado en capas,** donde cada regla tiene un solo lugar y cada
   capa usa solo las de abajo.
5. **Las mismas decisiones mientras se cambia la estructura:** en las etapas 1
   a 4, el combate da exactamente los mismos resultados que hoy, pulso a pulso.

## 3. Principios

1. **Capas con una sola dirección.** Cada capa usa solo las de abajo. El mundo
   no sabe que existe la IA; el contexto no sabe de planes.
2. **Cada regla en un solo lugar.** Qué casilla se puede pisar, qué pone en
   contacto a dos fichas, cuánto cuesta pasar una puerta: se define una vez y
   lo usan todos (las rutas, el peligro, la postura y la app).
3. **Saber no es copiar.** El conocimiento se consulta a través de una
   perspectiva que filtra el mundo. Nunca se fabrica un mundo nuevo para
   razonar.
4. **Calcular una vez y compartir.** Lo que varias piezas necesitan en un pulso
   se calcula una sola vez por bando y queda en una pizarra. La app dibuja lo
   mismo que usó la IA.
5. **Lo que no cambia se precalcula; lo que cambia se consulta en vivo.**
   Muros, escaleras, espacios, pasos angostos y techos que dominan se calculan
   al generar el escenario. Las puertas y las fichas se leen en el momento.
6. **Determinismo sin estructuras lentas.** Mismo resultado con la misma
   semilla, con vectores densos y desempates explícitos.
7. **Medir con la gente real.** Cada etapa se mide con los participantes reales
   de la misión, no con escenarios chicos de prueba.
8. **No cambiar el juego mientras se cambia la estructura.** Las etapas de
   estructura dan resultados idénticos. Los cambios de comportamiento (la
   puerta, el contexto nuevo) van en una etapa propia, medida y probada.

## 4. Las capas

| # | Capa | Qué es | Quién la cambia |
|---|---|---|---|
| 1 | Mundo | Lo que hay: terreno, puertas, obstáculos, espacios, conexiones y fichas. Con un índice por casilla, preguntar qué hay en una casilla cuesta lo mismo con 10 elementos que con 500 | Solo las reglas |
| 2 | Reglas | Lo que pasa cuando alguien actúa: una pieza por acción (moverse, abrir, golpear, recoger, liberar, soltar; más adelante, saltar, trepar, nadar y disparar) | El pulso, en fases fijas |
| 3 | Contexto | Lo que se puede saber del lugar y de la situación antes de necesitarlo: cómo se pasa de una casilla a otra, qué lugares hay y cómo se unen, los pasos angostos con sus rutas de huida, el calendario de las rondas. Son objetos que se citan entre sí | La generación, el comienzo del combate y cualquier cambio de estructura |
| 4 | Mentes | Lo que cada uno sabe: lo que percibe y recuerda cada bando (más adelante, cada personaje), consultado a través de una perspectiva | La percepción, al final del pulso |
| 5 | Pizarra | Lo que se calcula para decidir: peligro, rutas, vigilancia prevista y grafo de movimiento del bando. Una vez por bando y pulso; la comparten la IA y la app | Se rehace sola cuando cambia lo que usa |
| 6 | Dirección | Quién decide qué: planes, comportamientos y papeles. Más adelante, el director dramático | La IA y el jugador |

### 4.1 Relación con las tres capas pensadas por el usuario

El usuario había pensado tres capas: el mundo, el contexto y la IA. Este diseño
es el mismo esqueleto, más dividido:

- **Mundo** = capas 1 y 2: lo que hay y lo que pasa cuando alguien actúa.
- **Contexto** = capa 3.
- **IA** = capas 4, 5 y 6: lo que sabe, lo que calcula y lo que decide.

Las capas 4 y 5 se separan porque hoy la IA hace dos trabajos mezclados con la
decisión: **saber** (que hoy se fabrica copiando el mundo) y **calcular** (que
hoy se repite). Esos dos trabajos son, justamente, la mitad del tiempo del
pulso.

### 4.2 Diseños considerados

| Diseño | Qué propone | Por qué no alcanza solo |
|---|---|---|
| 1. Casillas rápidas | Índice por casilla, conocimiento sin copias y cálculo compartido | Es necesario, pero no da estructura para lo que viene. Es la base de este diseño (etapas 1 a 3) |
| 2. Puntos con nombre (como los waypoints de Counter-Strike) | La IA razona sobre una red de puntos etiquetados en vez de casillas | Es rápido y expresivo, pero pierde la precisión casilla por casilla que necesita el sigilo (pasar por el borde del cono). Acá los puntos son un nivel del contexto, encima de las casillas, no un reemplazo |
| 3. Capas (elegido) | 1 y 2 ordenados en capas, más la red de lugares, objetos de contexto que se citan entre sí, mentes por bando y reglas por acción | — |
| 4. Entidades y componentes (ECS) | Rehacer el motor con otra arquitectura | Reescribe todo y no resuelve ni el espacio ni el conocimiento |

## 5. El contexto

### 5.1 Qué es

El contexto es todo lo que se puede saber del lugar y de la situación antes de
necesitarlo. Se calcula una vez, y después la IA (o las reglas, la app o el
director) lo lee en vez de calcularlo en el momento.

Dos ideas lo ordenan:

- **Hechos, no órdenes.** El contexto dice «este paso tiene una casilla de
  ancho; desde su lado de adentro se huye por esta ruta; estas casillas lo ven;
  nadie lo vigila en los pulsos 5 a 9 de cada vuelta». Nunca dice «defendé acá,
  en línea». Las decisiones siguen saliendo de evaluar (el mapa de peligro, los
  comportamientos), como pide el combate emergente: el contexto les ahorra
  buscar y les da datos que hoy no tienen.
- **Objetos que se citan entre sí.** Cada cosa del contexto tiene un nombre
  propio (un identificador) y puede citar a otras. Un paso angosto conoce sus
  dos lados; cada lado conoce sus rutas de huida; cada ruta conoce su salida y
  los pasos que cruza. Seguir una cita es inmediato: no hay que buscar nada en
  el mapa. Es el ejemplo del usuario: la zona defendible ya trae su camino de
  huida.

### 5.2 Formas que puede tomar

No todo tiene forma de objeto. Según la pregunta que responde, cada dato tiene
una forma distinta:

| Forma | Qué guarda | Pregunta que responde al instante |
|---|---|---|
| Objetos que se citan | Pasos, lados, rutas, salidas, lugares | «¿Por dónde me voy si sostengo este paso?» |
| Campos | Un número por casilla, hacia un destino | «¿Hacia dónde queda la salida más cercana, y a cuántos pasos?» |
| Tablas por dirección | Ocho números por casilla, uno por dirección | «¿De qué lado me cubre esta pared?» |
| Calendarios | Lo que se repite en el tiempo, paso a paso | «¿Cuándo queda sin vigilar esta puerta?» |
| Red de lugares | Los espacios y lo que cuesta cruzarlos | «¿Por qué cuartos paso para llegar?», sin mirar casilla por casilla |

### 5.3 Cuándo se calcula

| Momento | Qué se calcula | Ejemplo |
|---|---|---|
| Al generar el escenario | Lo que depende solo de la forma del lugar | Pasos, lugares, salidas, rutas de huida |
| Al empezar el combate | Lo que depende de quién está, pero se repite mientras cada uno siga su rutina | El calendario de las rondas de los guardias |
| Cuando cambia algo | Solo lo afectado | Una puerta que se cierra cambia las rutas que la cruzan; un muro que cae, la forma del lugar |
| Cuando un bando aprende algo | La parte del contexto que ese bando puede usar | El grupo descubre un cuarto y suma sus salidas y sus pasos |

### 5.4 Quién sabe qué

El contexto se calcula sobre el lugar real, pero cada bando usa solo lo que
conoce:

- **Los defensores conocen su casa entera:** saben por dónde huir y dónde se
  frena al que entra.
- **El grupo usa lo que descubrió.** Un objeto que solo pasa por espacios
  conocidos (un paso, una ruta) se le habilita cuando los conoce todos. Lo que
  resume el lugar entero (un campo de distancias, qué puertas son críticas) se
  le calcula aparte, sobre lo que conoce, cada vez que aprende algo.

Así se respeta que saber no es copiar, y explorar gana valor de juego:
explorar revela el contexto.

### 5.5 Lo que puede contener

Se buscó en el código qué calcula hoy la IA en el momento, una y otra vez, y
qué preguntas responde mal porque le falta un dato. De ahí salen cuatro
familias. Cada objeto dice qué cálculo de hoy reemplaza o qué permite.

**Moverse**

| Objeto | Qué es | Qué reemplaza o permite |
|---|---|---|
| Pasos tipados | Cómo se pasa de cada casilla a sus vecinas, con tipo (recto, diagonal, escalón, puerta; más adelante, trepar, saltar, nadar), costo y requisito | Las reglas de paso repartidas en varias funciones, y el error de la puerta (1.4) |
| Red de lugares | Los espacios, sus conexiones y lo que cuesta cruzar cada uno de una conexión a otra | Rutas largas sin recorrer todo el mapa, y búsquedas finas solo en el corredor |
| Umbrales | Para cada conexión, las casillas por donde se entra a un espacio desde el otro | Hoy la exploración los recalcula en cada decisión; también sirven para armar el conocimiento del grupo |
| Campos de distancia | Para cada destino fijo (las salidas, la entrada, el lugar de lo que se busca), la distancia desde cada casilla | El siguiente paso hacia la salida más cercana, con 8 consultas. Hoy, para huir, se recorre y se copia un mapa de rutas entero; y para medir si el sigilo avanza se hace una búsqueda nueva en cada pulso |

**El lugar como fortaleza**

| Objeto | Qué es | Qué reemplaza o permite |
|---|---|---|
| Pasos angostos con sus lados | El paso que ya existe, más cuál es su lado de adentro (hacia lo que se defiende) y cuál el de afuera, y las casillas pegadas a cada lado | El generador ya calcula el lado de adentro para poner centinelas, pero no lo guarda |
| Rutas de huida | Desde cada lugar, y desde cada lado de cada paso, las rutas hasta las salidas, con los pasos que cruzan | El ejemplo del usuario: quien sostiene un paso sabe por dónde irse |
| Pasos críticos | Las conexiones que, si se cortan, dejan aislada una parte del lugar | «Si cerramos esta puerta, no llegan al tesoro»; «si nos cortan este puente, quedamos encerrados» |
| Callejones sin salida | Lugares con una sola salida | Huir hacia uno es una trampa; acorralar ahí al rival, una oportunidad |
| Cadena de repliegue | Desde cada paso, el siguiente paso defendible hacia adentro | Retiradas ordenadas, y su contrario: perseguir para que el rival no se reagrupe (uno de los giros de Platea) |

Hoy la formación prueba uno por uno todos los pasos angostos del escenario
para ver si le conviene formar contra alguno. Con la red de lugares, prueba
solo los que tiene cerca.

**Ver y ser visto**

| Objeto | Qué es | Qué reemplaza o permite |
|---|---|---|
| Cobertura por dirección | Para cada casilla donde se puede estar y cada una de las 8 direcciones: hasta dónde se ve y si hay una pared o un obstáculo de ese lado | Esconderse del cono según hacia dónde mira el guardia, esperar detrás de una esquina y, más adelante, cubrirse de disparos. Es chico: 8 números por casilla |
| Miradores | Casillas con mucha vista y lugar para varios alrededor | Hoy el plan de emboscada revisa una por una todas las casillas a las que llega. Con candidatos ya marcados, elige entre pocos, según el objetivo y los guardias |
| Altura | Cuánto más alta está una casilla que lo que ve | Para el combate a distancia, más adelante |

**El tiempo de los guardias**

Es lo que el usuario más valora de la IA: pasar justo por el borde del cono de
un guardia que se mueve.

| Objeto | Qué es | Qué reemplaza o permite |
|---|---|---|
| Calendario de vigilancia | La ronda de cada guardia ya es un ciclo fijo de pasos. Al empezar el combate se calcula su cono en cada paso del ciclo y, para cada casilla, quién la mira y en qué momentos | Hoy, en cada pulso, se simula a los guardias hacia adelante y se recalculan sus conos |
| Ventanas de paso | Para cada paso o conexión, los momentos del ciclo en que se lo puede cruzar sin ser visto, contando lo que se tarda en cruzarlo y las puertas que algún guardia oiría | Saber de entrada si hay paso oculto, y cuándo |
| Escondites | Casillas que ninguna ronda mira nunca | Hoy se recalculan en cada pulso |

Las ventanas apuntan a la falla que vio el usuario: «a veces esperan mucho rato
y fallan». Hoy, cuando el grupo no avanza, espera una vuelta entera de la ronda
más larga (o al menos 30 pulsos, si hay un guardia sin disciplina) antes de
concluir que no hay paso oculto. Además, su búsqueda mira solo 16 pulsos hacia
adelante; más allá, solo evita lo que se vigila siempre, y eso puede hacerle
contar con una ventana demasiado corta para cruzar. Es una hipótesis: se
comprueba midiendo, antes de cambiar nada.

**Relaciones y relato**

Las citas entre objetos permiten combinaciones como la del arquero en el techo
que cubre a quien sostiene un paso, o la escena de «huyan, yo los detengo» (un
paso que una persona puede sostener, con una ruta de huida para los demás). No
se desarrollan ahora: la estructura las admite y se suman cuando el juego las
pida. Lo mismo vale para lo que pueda necesitar el director dramático.

### 5.6 Lo que no conviene precalcular

- **Todo lo que se ve desde cada casilla.** Ver ya es barato (2 ms por pulso en
  el palacio), y guardarlo ocuparía mucha memoria sin acelerar nada que
  importe.
- **La distancia entre todas las casillas.** Serían 45.000 por 45.000 números.
  Alcanza con la jerarquía: lugares para lo lejano, casillas para lo cercano.
- **El peligro y las rutas de cada ficha.** Dependen de dónde está cada uno en
  ese pulso: van en la pizarra (sección 7), no en el contexto.

### 5.7 Cómo se elige qué entra

Un objeto entra al contexto si cumple al menos una de estas condiciones:

1. reemplaza un cálculo que la medición muestra caro o repetido;
2. responde una pregunta que la IA hoy responde mal o tarde, como las ventanas;
3. lo necesita una mecánica nueva, como la cobertura para disparar.

Además, entra con su costo medido (tiempo al generar y memoria), con un máximo
por lugar para que una ciudad grande no lo dispare, y con al menos un
consumidor. Lo que nadie consulta no se calcula.

## 6. Las mentes: saber sin copiar

Hoy hay, en la práctica, tres clases de conocimiento:

- **el del grupo,** que comparten todos sus miembros: el terreno que recuerdan,
  las puertas como las vieron y los guardias que tienen a la vista;
- **el de los defensores enterados:** conocen el lugar entero y ven al grupo
  cuando está en un espacio unido al suyo;
- **el de los defensores que no se enteraron:** conocen el lugar, pero no saben
  del grupo.

La copia del mundo se hace por personaje, pero su contenido depende solo de la
clase. Por eso se repite.

El diseño reemplaza la copia por dos cosas:

- una **mente** por bando, que guarda lo que percibe y recuerda en estructuras
  densas (un valor por casilla);
- una **perspectiva:** un objeto liviano que responde las mismas preguntas que
  el mundo («¿qué hay en esta casilla?», «¿hay una puerta cerrada?», «¿quién
  está acá?»), pero filtradas por lo que sabe la mente. No copia nada.

Todas las piezas que hoy reciben una copia (rutas, peligro, postura y sigilo)
pasan a recibir una perspectiva.

**Facciones.** Hoy cada ficha es del grupo o del lugar. Las mentes y la
pizarra se ordenan por bando desde el principio, así que sumar religiones,
reinos o hermandades no cambia la estructura: cada facción presente es una
mente más. El costo crece con la cantidad de facciones en el escenario, no con
la cantidad de fichas por casillas.

**La lectura del rival** (agregada en la etapa 5, PLAN-2026-089). Además del
terreno, la mente del grupo guarda lo que sabe de cada rival y cómo lo lee:
dónde lo vio en los últimos pulsos, si cree que sabe del grupo y qué cree
que hace (*ronda*, *viene*, *quieto*, *se atrinchera*, *pelea*, *se aleja*,
*huye*, *dudosa* o *desconocido*). Algunas lecturas son ambiguas a propósito:
*quieto* es «aguanta o está por venir», y el grupo elige qué suponer. Se lee
con lo que el grupo observa y el contexto (la alarma, si abatieron a alguno
de ellos, el camino real), no con el plan del rival; la única excepción,
aprobada por el usuario, es la actitud: al ver a un guardia, se nota si está
alarmado. Puede equivocarse, y eso es buscado. Es un hecho para los planes,
no una orden: cada plan decide qué hacer con ella. Si en la práctica el
grupo se equivoca demasiado, se le pasa el estado interno del rival.

**Visión por personaje.** El negro y gris de lo que vio cada uno. La mente de
un personaje suma a la de su bando lo que vio él (o le resta lo que no le
contaron). Como ver es barato y la perspectiva no copia, el costo es
proporcional a lo que ve cada uno, no al tamaño del escenario.

## 7. La pizarra del pulso

Antes de decidir, cada bando calcula lo que necesita, como mucho una vez: su
mapa de peligro, su grafo de movimiento, las rutas de sus miembros y, para el
grupo que se infiltra, la vigilancia prevista. Todo queda en una pizarra que
leen los planes, los comportamientos, la postura y la app (para dibujar el
peligro y los conos). Si no cambió nada de lo que usa una entrada, esa entrada
no se recalcula.

Lo caro se acota a lo que importa: las rutas, al corredor de lugares hacia el
destino; el peligro, al radio por donde los enemigos pueden llegar en unos
pocos pulsos. Así, una ciudad más grande no hace más lento el pulso.

El director dramático, cuando exista, va a leer la misma pizarra: dónde está el
peligro, quién está acorralado, qué punto permite una retención heroica.

## 8. Las reglas: una pieza por acción

Hoy el pulso se resuelve en una sola función de unas 400 líneas que valida,
resuelve golpes, abre puertas, recoge objetos, mueve, cierra puertas, actualiza
la vista y la memoria y revisa si el encuentro terminó, todo mezclado. Sumar
saltar, trepar, nadar o disparar la haría crecer todavía más.

El diseño divide el pulso en fases fijas, en el mismo orden que hoy: decidir,
validar, golpes, interacciones, movimiento, percepción y cierre. Cada acción es
una pieza con la misma forma: cuándo se puede, cómo sale (la tirada) y qué
cambia. Las fases que resuelven a todos juntos (los golpes, el movimiento con
sus choques) siguen siendo colectivas; cada acción aporta su parte a la fase
que le toca.

Una acción nueva es una pieza nueva, más su tipo de paso en el contexto si
mueve (trepar, saltar) o su relación si usa una línea de tiro (disparar).

## 9. Cómo entra lo que viene

| Qué | Dónde entra |
|---|---|
| Saltar | Un tipo de paso con distancia y riesgo (contexto) y una regla con tirada y consecuencia si falla (caer, lastimarse). La IA lo ve como un paso con riesgo |
| Trepar | Un paso vertical con requisito (habilidad o cuerda), de un nivel por pulso. Las rutas lo usan según quién se mueve |
| Nadar | Un paso por agua profunda, con requisito o costo. Hoy el agua hasta la cintura ya se camina |
| Disparar a distancia | Una regla (línea de tiro, distancia, cobertura), la amenaza a distancia en la pizarra («desde dónde y cuándo me pueden pegar») y las relaciones «domina» y «cubre» |
| Armaduras, armas y técnicas | Datos de las fichas que leen las reglas; la IA los evalúa a través del peligro |
| Religiones, reinos y hermandades | Una mente y un mapa de peligro por facción presente |
| Visión por personaje | Una mente personal sobre la del bando |
| Director dramático | Lee el contexto y la pizarra, y decide episodios sin tocar las reglas. No se diseña acá: la estructura le deja la información a mano |
| Ciudades grandes | Lugares para lo lejano y casillas solo en el corredor; análisis acotado |

## 10. Qué se conserva, qué cambia y qué se retira

**Se conserva:** el juego entero (reglas, tiradas, comportamientos, planes,
temple, vigilancia, generador y contenido); los planes y los comportamientos
como conceptos; el análisis del generador (pasos tácticos, puestos, roles), que
pasa a ser parte del contexto junto con lo que hoy calcula y no guarda (el
lado de adentro de cada acceso, las distancias); el determinismo y las
semillas.

**Cambia:** cómo se consulta el mundo (índice por casilla), cómo se consulta el
conocimiento (perspectiva en vez de copia), dónde vive el cálculo compartido
(la pizarra), cómo se resuelve el pulso (fases y piezas) y de dónde dibuja la
app (de la pizarra, sin recalcular).

**Se retira:** la copia del mundo para razonar (`escena_conocida_por`); las
construcciones repetidas del grafo del bando y del mapa de peligro; los
contadores de revisión que nadie usa, reemplazados por otros que sí se usan; y
los datos del mapa de peligro que ninguna decisión lee, después de revisarlos
uno por uno.

## 11. Etapas

Cada etapa deja el juego funcionando y se puede comparar con la anterior. La
rama vieja queda intacta para comparar.

| Etapa | Qué hace | Resultados | Meta de pulso |
|---|---|---|---|
| 0. Herramientas | Medición por fase con la gente real, huella de cada pulso y referencia grabada con el motor de hoy | Sin cambios | Línea base |
| 1. Mundo | Índice por casilla y pasos tipados (contexto de casillas) | Idénticos | 90 ms o menos; generación de 300 ms o menos |
| 2. Mentes | Perspectivas en vez de copias; memoria densa | Idénticos | 45 ms o menos |
| 3. Pizarra | Cada cálculo, una vez por bando y pulso; la app dibuja de la pizarra | Idénticos | 25 ms o menos; dibujo del peligro, 5 ms o menos |
| 4. Reglas | El pulso en fases y piezas por acción | Idénticos | Sin pérdida |
| 5. Contexto táctico | Primero, la corrección de la puerta. Después, el contexto por familias: moverse, el tiempo de los guardias y el lugar como fortaleza, en el orden que indique la medición | Cambian a propósito | 10 ms o menos |
| 6. Dirección | La dirección nueva: plan → maniobra → encargos → reparto del bando → ejecución (PLAN-2026-090) | Se conservan las capacidades; cambian a propósito | 10 ms o menos |
| 7. Limpieza | Retirar lo que quedó sin uso, ordenar módulos y actualizar contratos | Idénticos a la 6 | — |

## 12. Verificación

- **Etapas 1 a 4: huellas idénticas.** Cada pulso deja una huella: un número
  que resume todo lo que pasó (dónde quedó cada ficha, los sucesos, el
  desenlace, las decisiones ofrecidas y qué hizo la IA). La etapa 0 graba las
  huellas del motor actual en varios escenarios y semillas; cada etapa
  siguiente tiene que dar exactamente las mismas. Se puede comprobar sin leer
  código.
- **Etapa 5: escenarios de capacidad.** Como el comportamiento cambia a
  propósito, no se compara contra huellas, sino contra lo que el combate tiene
  que lograr: llegar al objetivo sin ser visto en los escenarios de sigilo,
  rescatar, retirarse, no quedarse trabado esperando y pasar por el borde del
  cono. Se mide en un conjunto de semillas, con las tolerancias de la sección
  15. La línea de comparación es la etapa 4, que se comporta igual que hoy.
- **Mediciones** en cada etapa, con la gente real, en los escenarios más
  pesados (barrio ordenado, palacio, barrio viejo y río) y en el Descampado.
- **Prueba jugable** del usuario al terminar las etapas 3 y 5.
- **Revisión externa** de estos dos documentos antes del plan y de cualquier
  código.

## 13. Riesgos

| Riesgo | Mitigación |
|---|---|
| La perspectiva no reproduce exactamente la copia, que tiene detalles finos: las columnas alrededor de los umbrales, las puertas como se recordaron, las fichas desconocidas fuera del tablero | Durante la etapa 2, las dos versiones corren juntas en las pruebas y se comparan pregunta por pregunta |
| La pizarra usa datos viejos porque algo no avisó que cambió | Cada entrada declara de qué depende, y un modo de prueba recalcula siempre y compara |
| Cambiar los mapas ordenados por vectores cambia el orden en que se recorren y, con eso, los desempates | Los desempates se hacen explícitos; las huellas lo detectan |
| Es un cambio grande | Etapas cortas que dejan el juego andando; la rama vieja, intacta |
| El usuario no lee Rust | Revisión externa y un criterio (huellas idénticas) que se comprueba sin leer código |
| La etapa 5 puede romper lo que hoy anda bien (los caminos, el borde del cono) | Escenarios de capacidad y prueba jugable antes de aceptarla |
| Seguir cambiando el combate en la rama vieja mientras dura el refactor genera conflictos | Recomendación: mientras dure, el código nuevo del combate se escribe sobre esta rama, no sobre la vieja |

## 14. Relación con los planes 081, 082 y 083

- **081 (arreglos sobre lo existente):** sus mediciones y varios arreglos
  locales siguen valiendo. La pizarra absorbe algunos: no calcular el peligro si
  la capa está apagada y armar una vez por pulso las capas vigiladas del sigilo.
- **082 y 083 (refactor con contexto):** tienen la misma base que este diseño:
  contexto estático con índice denso, vistas del terreno sin copiar, cálculo
  compartido por pulso, memoria densa, búsquedas acotadas y el pulso por fases.
  Este diseño adopta esa base y agrega o cambia seis cosas:
  1. pasos con requisitos, para que trepar, saltar y nadar entren en el mismo
     lugar;
  2. la amenaza a distancia;
  3. mentes por bando, en vez de «grupo o lugar»;
  4. el nivel de puntos y relaciones (las sinergias);
  5. reglas por acción, no solo fases;
  6. medir con la gente real de la misión (el 083 medía con 8 fichas).

## 15. Decisiones confirmadas (2026-12-16)

1. **Bandos.** Desde la etapa 2, las mentes y la pizarra admiten cualquier
   cantidad de bandos; por defecto hay dos (grupo y lugar). Todos los miembros
   de un bando comparten un solo conocimiento (por ejemplo, el terreno que
   conocen). Un actor puede pasar de un bando a otro, y se pueden crear bandos
   a mitad del combate: así entra, más adelante, quien se rebela contra los
   suyos por un acto que no tolera. Las reglas de política y moral no se
   diseñan ahora.
2. **Tolerancias de la etapa 5.** 20 semillas por escenario de capacidad;
   ninguna métrica empeora en más de 2 respecto de la etapa 4, y el tiempo
   hasta el objetivo no crece más del 10 %. La cantidad de semillas se puede
   cambiar si trae problemas.
3. **La puerta** (1.4): abrir y pasar sigue tomando dos pulsos, porque una
   puerta abierta se cruza más rápido, como en la realidad. Lo que se corrige
   es que la IA lo cuente así en todos sus cálculos. Va al principio de la
   etapa 5, sola y medida.

## 16. Lo que cambió en la etapa 5 (2026-12-17)

Al hacer la etapa 5 apareció un error de diseño repetido, más grave que la
falta de contexto: **cálculos que recorren el tablero entero o simulan todo
de nuevo en cada pulso, aunque la decisión mire algo cercano**. Se corrigió
así, con el plan 089 como detalle:

- **Moverse:** las rutas de cada ficha se guardan en la pizarra y se prestan;
  las consultas de una meta (moverse hacia algo, huir) paran al encontrarla.
  `Lugares` no hizo falta.
- **El tiempo de los guardias:** en vez de simular las rondas (que además
  le daba al grupo conocimiento perfecto de la rutina con solo ver a un
  guardia), el grupo anota por casilla cuándo la vio vigilada y deduce el
  patrón: periódico, libre o sin patrón (riesgoso). Observa antes de
  colarse. La simulación queda de respaldo para los pasos confusos.
- **La amenaza entre grupos:** el mapa de peligro inundaba el tablero desde
  cada ficha. Ahora cada grupo atiende la amenaza que el otro proyecta sobre
  él: las vías de ataque paran poco después del contacto y sus puntas forman
  el frente. La huida sigue un campo de salida calculado una vez por lugar
  conocido. Cada bando anota por dónde vino el rival y las salidas
  peligrosas.
- **El evaluador de postura** comparte su parte fija por grafo y acota sus
  rutas a los destinos.
- **El lugar como fortaleza** pasa a la etapa 6, con su consumidor.

Resultado: todos los escenarios pesados quedan con 10 ms o menos de media y
25 ms o menos de máximo por pulso.

## 17. La dirección (etapa 6, 2026-12-19)

La etapa 6 rehízo cómo decide cada bando, con el plan 090 como detalle. La
cadena quedó así:

**Bando → Plan → Maniobra → Encargo → Reparto del bando → Ejecución → Reglas.**

- **Plan.** Decide qué busca el bando (infiltrarse, asaltar, salir, vigilar,
  defender, huir) y cuándo pasa a otro plan. Ofrece las decisiones del
  jugador.
- **Maniobra.** Lo que hace el bando en el combate (cargar, juntos, pelear,
  perseguir, al caído, por el jefe, escoltar). Coordina: elige frente,
  líneas y blancos.
- **Encargo.** Lo que la maniobra le pide a cada uno: una acción en el lugar,
  unos pasos, o las casillas a las que le sirve ir, con su preferencia.
- **Reparto del bando.** Atiende los encargos por prioridad, sin repetir
  meta, y reserva el próximo paso de cada uno. Así no se tapan ni se cruzan
  entre compañeros. Todos los que pueden actuar pasan por acá, incluida la
  rutina de los guardias.
- **Ejecución y reglas.** Mueven, golpean y resuelven los choques, sin
  decidir nada.

Lo que se ganó: se acabaron las trabas largas entre compañeros y las
búsquedas de ruta por actor, y el rendimiento quedó igual o mejor.

Lo que falta: la prueba jugable del 2026-12-19 mostró siete errores tácticos
(dónde pararse, quién se expone solo, cargar desde una fila, el puesto de
acecho, la búsqueda del objetivo). Están anotados en el plan 090 y se
atienden en una etapa corta después.

## 18. Los errores de la prueba jugable (plan 091, 2026-12-20)

Los siete errores se atendieron por causa, cada uno con su semilla en la
prueba `errores_prueba_jugable`:

- **Dónde pararse.** Quien no acomete no se para donde lo alcanzan dos o
  más rivales y menos compañeros (la exposición). El lugar para resistir no
  se elige si para llegar hay que pasar pegado al rival, y entre lugares
  parejos gana el que menos se deja rodear.
- **La carga.** La línea acomete formada, salvo con el rival ya encima. El
  lugar desde donde se arriman para cargar se conserva aunque el guardia de
  al lado camine, y cada uno conserva su casilla.
- **Los que se intercambian.** Dos de la misma clase no se cruzan.
- **La búsqueda.** En silencio se reparten para cubrir más terreno; yendo
  abiertamente no se alejan del líder.

Lo que no se resolvió: las cargas que quedan solas cuando el grupo ya venía
partido por el terreno (una pared, una puerta tapada por la gente de la
calle), y algunas trabas al salir.

## 19. Rehacer sin parches (plan 092, 2026-12-21)

Tres arreglos del 091 corregían una mala decisión después de tomarla. Se
rehicieron para que la decisión salga bien desde el principio:

- **El peligro va dentro del camino.** Una casilla donde alcanzan varios
  rivales cuesta más, y las rutas la evitan solas. Antes se elegía un camino y
  después se vetaba el primer paso.
- **El lugar para cargar se ata al blanco.** El plan dice alrededor de quién
  arrimarse y el reparto da las casillas. Cada uno sostiene la que eligió, sin
  memorias aparte.
- **La búsqueda se hace en equipos.** En silencio, tantos equipos de dos o más
  como se pueda; yendo abiertamente, uno solo. Reemplaza a la distancia fija al
  líder.
- **Perseguir dura mientras se gana terreno.** Antes se agotaba por un número
  fijo y volvía a empezar. *Cambiado en el PLAN-2026-093 (2026-12-23):*
  alejarse no termina la persecución; dura mientras quede a quién perseguir.

La prueba jugable del 2026-12-21 mostró lo que sigue sin resolverse: el lugar
para cargar no mira si el grupo queda junto, los que cargan llegan de a uno y la
salida se puede trabar. Se atiende en el
[plan 093](../planes/completados/2026-12-21-93-combate-carga-formacion-y-evacuacion.md).
