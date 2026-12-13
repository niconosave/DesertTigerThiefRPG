# Encuentros: generación de escenarios por tipo

| Campo | Valor |
|---|---|
| Estado | Acordado con el usuario; palacio y campamento revisados (2026-12-09) |
| Versión | 0.5 |
| Fecha | 2026-12-09 |
| Alcance | Cómo se elige, construye y puebla el escenario de un encuentro a partir del mundo |
| Técnica | [Contrato 15](../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md) y [hoja de ruta](../planes/generacion-de-escenarios.md) |
| Prepara | [Escenarios volumétricos modulares](../tecnica/componentes/29-escenarios-volumetricos-modulares.md) |

## 1. Problema

El combate ya es genérico: los comportamientos, los planes, el mapa de peligro,
el temple y la vigilancia deciden según la geometría y las fichas, sin
preguntar en qué escenario están. La generación de escenarios no lo es:

- **Qué escenario se usa** se elige a mano para cada objetivo. Miraz pelea en
  un palacio y Zahrim en un salón de dos alturas, aunque Nuris y Zarabad
  tienen exactamente las mismas características.
- **A quién se puede atacar, rescatar o robar** está en una lista escrita a
  mano. Un personaje nuevo, o uno que se mudó, no se puede atacar hasta que
  alguien lo agregue.
- **Quién defiende** también está en una lista por objetivo. Se descarta a
  los ausentes y a los muertos, pero no se mira quién más está ahí.
- **La forma de cada lugar** está dibujada con coordenadas fijas. El azar casi
  no participa.
- **Los puestos de guardia** existen solo en el palacio y el campamento. En los
  demás escenarios los defensores empiezan despiertos y no hay infiltración:
  por eso en Zarabad te ven venir.
- **La entrada, el blanco y los defensores** van siempre a las mismas
  casillas. Los defensores se ponen en fila, y si no entran el escenario no se
  genera (le pasa a DosAlturas con tres defensores).
- **Lo que el grupo conoce del lugar al empezar** depende del escenario, no de
  lo que se ve desde la entrada.
- **No hay semilla por lugar**: con un generador más variado, el mismo lugar
  cambiaría en cada ataque.
- **Los eventos de Gorun** piden puntos con nombre que solo existen en un
  escenario fijo.

## 2. Principios

1. **Por tipo, nunca por lugar ni por personaje.** El generador no sabe que
   existen Nuris o Miraz. Sabe qué es una ciudad, qué es gobernar y qué es un
   guardia. Que la receta del palacio ponga hoy una puerta siempre en el mismo
   lugar está bien. Que lo haga solo para un lugar no.
2. **Solo información oficial.** El generador usa lo que está en los archivos
   de contenido y el jugador puede ver en el juego (por ejemplo, en el menú de
   acampar): las características del lugar, las relaciones y las
   características de los actores. No hay datos escondidos que armen el lugar
   desde atrás, ni campos pensados solo para el generador («este lugar tiene
   palacio»). El mundo no es una fachada: lo que se ve es lo que lo explica.
3. **Los hechos son de la ficción; las consecuencias las deduce el juego.** Las
   relaciones dicen cosas reales de la ficción (`Gobierna`, `GuardiaDe`,
   `Sirviente`), no reglas mecánicas (`fuerteContra`). Qué implican para el
   encuentro lo decide una lógica propia del juego, que va a ir creciendo con
   reglas nuevas.
4. **Cualquier lugar puede generar un escenario.** Si un personaje se muda, lo
   mueve un evento narrativo o un diseñador lo cambia de lugar, el ataque sigue
   funcionando.
5. **Modificable sin tocar código.** Quien crea un personaje, un tesoro o un
   lugar nuevo solo edita archivos de contenido, y el juego tiene que saber
   usarlo: atacarlo, robarlo, rescatarlo y generar su escenario, sin listas
   aparte.
6. **Sin construcción modular todavía.** Las recetas de este documento
   construyen el terreno directamente, con herramientas simples de dibujo. La
   construcción modular («una casa acá, una escalera allá») queda para
   después. Ahora solo se cuida que la receta sea una etapa separada, para que
   un día se pueda reemplazar sin tocar el resto.

## 3. Cómo se genera un escenario

```text
Situación ─► Tipo ─► Receta ─► Análisis ─► Participantes ─► Colocación ─► Validación
```

Cada etapa recibe lo que dejó la anterior sin conocer cómo trabajó. Así cada
una se puede mejorar sola.

### 3.1 Situación

Lo que se conoce antes de generar:

- el lugar del mundo donde está el grupo;
- el grupo del jugador;
- la misión y su blanco:
  - **matar** a un actor;
  - **rescatar** a un actor que es `PrisioneroDe` o `EsclavoDe` de alguien;
  - **robar** un objeto.

### 3.2 Tipo de escenario

El tipo se arma con dos capas que se combinan:

- **Terreno**: sale de las características del lugar.
- **Asentamiento**: sale de la misión, de quién es el blanco y de su relación
  con el lugar.

Así, un campamento en un bosque es un claro entre árboles y un campamento en
las lomas es un barranco entre rocas, sin una receta por combinación.

**Terreno.** Gana la primera regla que se cumple:

| Si el lugar es | Terreno |
|---|---|
| `civilizado` o `poblado` | Calles |
| `boscoso` | Bosque |
| `montanoso`, `empinado` o `elevado` | Ladera |
| `costero` o `maritimo` | Costa |
| `pantanoso` | Pantano |
| `fluvial` o `vado` | Ribera |
| Ninguna de las anteriores | Descampado |

El pantano va antes que la ribera porque la Marisma Verde es `pantanoso` y
también `fluvial`. Con el contenido actual, son ribera los tres ríos, el vado
de Tamrut y el Valle Fértil, y es pantano la Marisma Verde.

**Asentamiento.** Gana la primera regla que se cumple:

| Si | Asentamiento |
|---|---|
| El blanco o su custodio `Gobierna` el lugar, y el terreno es Calles | Palacio |
| El blanco o su custodio tiene gente propia en el lugar (guardias o sirvientes), y el terreno no es Calles | Campamento |
| Ninguna de las anteriores | Ninguno: se pelea en el terreno |

En un robo, el custodio del objeto se deduce como dice la sección 3.5. En un
rescate, el custodio es el captor.

Con el contenido actual:

| Misión | Hechos | Tipo |
|---|---|---|
| Matar a Miraz en Nuris | Nuris es `civilizado`; Miraz `Gobierna` Nuris | Calles + Palacio |
| Matar a Zahrim en Zarabad | Zarabad es `civilizado`; Zahrim `Gobierna` Zarabad | Calles + Palacio |
| Matar a Kazir en Lomas de Anir | Lomas de Anir es `arido, rocoso, elevado`; Kazir tiene a sus guardias ahí | Ladera + Campamento |
| Robar la copa en Nuris | Guardada en Nuris; la custodia quien gobierna Nuris | Calles + Palacio |
| Rescatar a Tamin | Prisionero de Kazir, en Lomas de Anir | Ladera + Campamento |

Las características que no deciden el tipo llegan igual a la receta como
**ambientación**: si los obstáculos son rocas, árboles o tiendas, cuántos hay,
si hay un muelle.

Las reglas forman una sola tabla. Agregar una regla es agregar una fila.

### 3.3 El mismo lugar se ve igual

El escenario de un lugar se genera siempre igual durante una partida, mientras
el tipo sea el mismo. Atacar a un mercader en Nuris en vez de al rey cambia el
tipo, y entonces se genera otro escenario del mismo lugar.

Quién está adentro, en cambio, se decide en cada ataque: el palacio es el
mismo, pero ese día el capitán puede estar o no (sección 3.5).

### 3.4 Receta

Cada terreno y cada asentamiento tiene su receta (sección 4). La receta usa la
semilla del lugar para decidir tamaños, cantidades y posiciones dentro de los
límites de su tipo, y deja:

- el terreno en tres dimensiones;
- los elementos, como las puertas;
- los **espacios** con nombre (una sala, el campamento, la calle), las
  **conexiones** entre ellos y los **puntos con significado**: el lugar de
  honor (un trono, una fogata), donde se guarda un tesoro, donde se tiene a un
  prisionero.

Después, un **análisis** del terreno completa lo que la receta no dejó:

- los pasos angostos y sus rodeos;
- la salida del grupo, en el borde por donde entra;
- los **puestos de guardia y las rondas**, deducidos de la geometría y
  agrupados por **rol**: las entradas del lugar, junto al jefe, el tesoro y
  el calabozo. Cómo se reparten los guardias entre los roles está en 3.5 bis.
  Antes (hasta el plan 063) se llenaban los accesos del espacio del blanco y
  recién después los de afuera: con pocos guardias, todos quedaban junto al
  jefe y el resto del lugar, vacío;
- dónde está el blanco: el jefe en el lugar de honor, el tesoro donde se
  guarda, el prisionero en el lugar más resguardado.

Así, cualquier escenario con accesos permite infiltrarse. El campamento va a
tener centinelas en sus pasos y una ronda entre ellos sin que nadie la escriba
para ese campamento.

### 3.5 Participantes

Quién está en la pelea se deduce de los actores que están en el lugar y de su
relación con el blanco y su custodio. Cada uno recibe un **papel**:

| Papel | Qué hace en el encuentro |
|---|---|
| **Defensor** | Pelea para defender al blanco o al custodio. |
| **Presente** | Estaba ahí. No pelea: se aparta, se esconde o huye. |
| **Ausente** | No se agrega. |

Reglas iniciales. Son la lógica del principio 3, y van a crecer:

1. **El blanco** está siempre, si es un actor. **El custodio** (en un robo) y
   **el captor** (en un rescate) están si se encuentran en el lugar.
2. **`GuardiaDe` el blanco, el custodio o el captor**, en el lugar: está
   siempre, como defensor.
3. **`Sirviente` del blanco, el custodio o el captor**, en el lugar: **puede
   estar**. Se decide en cada ataque, por ahora la mitad de las veces. Si
   está:
   - con la característica `guerrero` o `navegante`, es defensor;
   - si no, es presente.
4. **Quien no tiene relación** con ellos queda ausente, aunque esté en el
   lugar. Un lugar puede ser una ciudad entera: solo entran los que tienen que
   ver con la pelea.

Ejemplo: un capitán `navegante` que es `Sirviente` del rey puede estar en el
palacio ese día o no; si está, defiende al rey. Una administradora que es
`Sirviente` del rey puede estar; si está, no pelea.

Las condiciones futuras se suman a esta lógica: alguien `cobarde` que no
defiende; alguien débil, o un niño, que es siempre presente; un `EnemigoDe`
que se alegra del ataque.

**Disciplina** (pedido del usuario, 2026-12-09). Los defensores no son
robots. Quien tiene la característica `disciplinado` (soldados, la guardia de
un palacio) cuida su puesto y cumple su ronda. Quien no la tiene (los
bandidos de un campamento) deambula, se distrae y mira para otro lado: su
rutina varía y deja huecos. Esos guardias están ahí horas seguidas, así que
la distracción dura un buen rato: mira hacia otro lado de 5 a 8 pulsos, o se
aparta de su puesto un buen rato y después vuelve. Esos huecos son las oportunidades que el grupo
espera antes de decidir que no hay paso oculto (contrato 14, «Sin paso
oculto»). Con disciplina, una vuelta de la ronda alcanza para saberlo; sin
ella, puede convenir esperar más.

**Salir también es esperar** (2026-12-09, plan 063). Con lo buscado en la
mano y sin alarma, el grupo sale como entró: escondido, esperando el hueco.
Si no lo hay, el jugador decide salir a la carrera o esperar otra vuelta.

### 3.5 bis La guardia del jefe: fortuna, roles y genéricos (2026-12-09)

Pedido del usuario tras la primera prueba del palacio: con tres guardias,
todos quedaban en la sala de honor. Nadie cuidaba las entradas, no se veía a
nadie patrullar, y matar al rey o robarle tenían la misma defensa por
casualidad. Quien tiene un palacio y poca gente no llena un solo puesto: pone
alguien en cada cosa que le importa.

**Roles.** La guardia de un jefe tiene hasta cuatro roles, en este orden:

1. **Entradas**: un centinela en cada entrada al asentamiento (en el
   palacio, la puerta principal, el acceso de servicio y la alcantarilla; en
   un campamento, sus pasos). Cuando todas tienen el suyo, los siguientes
   hacen **rondas** por los lugares de paso entre las entradas y el interior
   (el patio, las galerías): son los que se ven patrullar.
2. **Guardaespaldas**: junto al jefe, en los accesos a su sala.
3. **Tesoro**: en los accesos al lugar del tesoro, si el jefe tiene uno.
4. **Calabozo**: en los accesos al lugar de los prisioneros, si el jefe
   tiene prisioneros en el lugar. Hasta ahora nadie cuidaba el calabozo y
   rescatar salía siempre bien.

**Reparto.** Los guardias se reparten de a uno, como quien reparte cartas:
cada guardia va al rol que tiene menos gente; si empatan, al primero en el
orden. Con tres guardias en un palacio con tesoro y sin prisioneros: uno en
la entrada principal, uno junto al jefe y uno en el tesoro. Con cuatro, el
cuarto va a la segunda entrada. Con más, cada rol recibe más ayuda.

El reparto no depende de la misión: el jefe no sabe si vienen a matarlo, a
robarle o a liberar a un prisionero.

**La guardia personal, siempre junto al jefe.** Un actor con nombre que es
`GuardiaDe` el jefe (Idris y Qasim, de Miraz) es su guardaespaldas: está
siempre a su lado, aunque otros roles queden sin nadie. Cuenta en el rol de
guardaespaldas para el reparto, así que los demás van primero a los otros
roles.

**Los demás defensores se reparten.** Los genéricos y los que defienden sin
ser su guardia personal (un `Sirviente` con `guerrero` o `navegante`) entran
al reparto por roles. Un jefe sin guardia personal que quiere centinelas en
sus entradas necesita gente así: es lo que hace la banda de Kazir.

**Genéricos.** Además de su gente con nombre, un jefe con fortuna tiene
**guardias y sirvientes genéricos**, sin nombre, que el escenario crea y que
solo existen durante el encuentro. No se agregan al mundo: matarlos o
noquearlos no deja rastro fuera del encuentro.

- **Cuántos** depende de la fortuna del jefe:

  | Fortuna | Guardias | Sirvientes |
  |---|---|---|
  | Sin tesoro | 0 | 0 |
  | Modesta | 2 | 2 |
  | Regular | 5 | 5 |
  | Gran fortuna | 8 | 8 |

  No es realista (un palacio de verdad tendría muchos más): es lo que hace
  entretenido el juego.
- **La fortuna sale de su tesoro.** Un tesoro es un objeto que
  `PerteneceA` el jefe (relación nueva, de objeto a actor), como el «Tesoro
  de Miraz». Su tamaño es una característica del objeto: `modesto`, `grande`
  o `enorme`, que dan fortuna modesta, regular o gran fortuna. Un tesoro sin
  tamaño cuenta como modesto. Si tiene varios, cuenta el más grande. Lo que
  vale cada tamaño es una convención del juego, no una cuenta de monedas.
- **Los guardias genéricos** pelean como cualquier defensor. En un palacio
  son `disciplinados`; en un campamento, no. Si un genérico captura al
  grupo, lo captura en nombre del jefe: para el mundo, el captor es el jefe.
- **Los sirvientes genéricos** van a sus tareas por el lugar, repartidos en
  distintos espacios: van y vienen entre su espacio y uno vecino. No pelean.
  Si ven al grupo gritan y dan la alarma como un guardia, y después huyen o
  se esconden. Son ojos de más, no espadas.

Los sirvientes con nombre que no pelean (los presentes de 3.5) se comportan
igual que los genéricos.

**Custodio de un objeto.** Lo custodia quien lo lleva (`LlevadoPor`); si nadie
lo lleva, quien gobierna el lugar. Si nadie lo gobierna, el objeto no tiene
custodio y solo lo defienden los guardias que haya.

### 3.6 Colocación

Cada participante va a un lugar según su papel:

- **El jefe** (el blanco que se ataca, el custodio o el captor) va al lugar de
  honor.
- **Los defensores** van a los puestos y rondas de su rol, según el reparto
  de 3.5 bis. Los guardaespaldas con nombre, junto al jefe.
- **Los presentes**, con nombre o genéricos, van a sus tareas, cada uno en un
  espacio distinto.
- **El grupo** va a la salida.

Si no entran todos, cada uno va a la casilla libre más cercana a su lugar.

**No siempre hay con qué.** La disposición no siempre es la mejor: a veces no
hay gente para todos los puestos, o no hay un lugar bien resguardado para el
tesoro o el prisionero. Los puestos que nadie cubre y un lugar resguardado
que no lo es tanto también dan oportunidades.

Al empezar, el grupo conoce el espacio de la entrada y lo que se ve desde ahí.
El resto lo descubre mirando, como ya pasa durante el encuentro.

### 3.7 Validación

Se comprueba que:

- hay recorrido entre la salida, el blanco y todos los participantes;
- la misión se puede cumplir: el tesoro y el prisionero están en lugares
  alcanzables;
- hay lugar para todos.

Si algo falla, la receta vuelve a intentar con la misma semilla del lugar, que
sigue dando más azar. Así el resultado sigue siendo el mismo en toda la
partida.

## 4. Las recetas de cada tipo

> El usuario revisó el palacio y el campamento el 2026-12-09. Las formas de
> los terrenos siguen como se propusieron y se revisan jugándolas al terminar
> cada plan.

Las recetas buscan ser **reconocibles y variables**. Cada tipo tiene una
estructura fija (un palacio siempre tiene su patio y su sala de honor), y la semilla
varía el resto: tamaños, cantidades, posición de los accesos y orientación.
La entrada del grupo puede quedar en cualquier borde.

### 4.1 Terrenos

| Terreno | Forma | Varía con la semilla | Ambientación |
|---|---|---|---|
| **Calles** | Manzanas (bloques de casas) separadas por calles y callejones, con una plaza. | Cantidad y tamaño de las manzanas, ancho de las calles, dónde queda la plaza. | `puerto` o `muelle`: un borde de agua con muelle. `mercado`: puestos en la plaza. |
| **Bosque** | Troncos dispersos con claros. | Densidad, posición de los claros, sendas entre los árboles. | `sombreado`: más denso. `fluvial`: un río lo atraviesa, como el de la ribera. |
| **Ladera** | Dos o tres alturas separadas por desniveles, con rampas o escalones naturales, y rocas. | Cantidad de niveles, dónde están las rampas, rocas. | `riscoEstrecho`: pasos de una casilla. `rocoso`: más rocas. |
| **Costa** | Mucha agua en un borde, que se hace honda de a poco; arena y rocas bajas. | Forma de la orilla, rocas (a veces ninguna), entrantes de agua. | `muelle`: un muelle que entra al agua. `rocoso`: más rocas. |
| **Ribera** | Un río con sus orillas. Sin vado, corre a lo largo de un borde y la otra orilla queda fuera del mapa. Con vado, cruza el mapa de borde a borde: el vado es el único paso, y el grupo entra por la orilla opuesta al blanco. | Recorrido y recodos del río, dónde queda el vado. | `vado` o `aguasSomeras`: hay vado. `caudaloso`: más ancho. Árboles en las orillas y alguno suelto más lejos, sin llegar a ser un bosque. `fertil`: más árboles. `arido`, `arenoso` o `desierto`: casi ninguno. |
| **Pantano** | Islotes de tierra firme entre aguas estancadas, unidos por franjas angostas. | Cantidad y tamaño de los islotes, cuáles se unen y por dónde. | `aguasSomeras`: más franjas entre los islotes. |
| **Descampado** | Abierto, con pocos obstáculos. | Obstáculos sueltos. | `arido`: arena. `rocoso`: rocas. |

**Agua.** El agua tiene fondo y una profundidad: cuántas casillas de agua hay
sobre el fondo.

- Con **profundidad 1**, el agua llega a la cintura y se camina por ella, sin
  otro efecto por ahora.
- Con **profundidad 2 o más**, tapa la cabeza y no se pasa. Hasta que haya
  reglas para nadar es una barrera, como un barranco, pero no tapa la vista.
- Son agua baja el vado de la ribera, las franjas de más del pantano
  (`aguasSomeras`), la playa de la costa, que baja de a poco, y el arroyo que
  llena el foso de un campamento.
- Son hondos el río, el mar adentro, las aguas del pantano y el foso de
  un campamento. El puerto de las calles llega con la ciudad (PLAN-2026-070).
- El agua es **de mar**, **de río**, que corre hacia un lado, o **estancada**,
  la del pantano. Eso cambia cómo se ve, no cómo se juega.
- El río, su vado, el arroyo y el foso están **hundidos**: su superficie
  queda un nivel por debajo de la tierra de la orilla (revisado por el
  usuario el 2026-12-13). Como solo se cambia de nivel por escaleras, cada
  vado tiene una **bajada** de un escalón desde cada orilla: un barranco
  chico, que se ve como un triángulo. El arroyo tiene un vado a mitad de
  camino. El mar y el pantano quedan al ras de la tierra.

### 4.2 Asentamientos

**Palacio.** Va dentro de las calles: el grupo entra por la calle y el palacio
ocupa el lado opuesto. Revisado por el usuario el 2026-12-09.

- Un edificio con muro exterior alrededor de un **patio abierto**. El patio es
  el centro del palacio y un lugar **expuesto**: desde él se ve casi todo, y
  quien quiere llegar a la sala de honor tiene que cruzarlo o rodearlo.
- Alrededor del patio, las **alas**: salas de un lado y del otro, con
  **galerías de columnas** que dan al patio. Las columnas tapan a medias, así
  que rodear el patio por la galería es más lento pero menos visto que
  cruzarlo.
- La **sala de honor**, del lado del patio opuesto a la puerta principal, con
  el lugar del jefe. Llegan a ella **varios caminos**: de frente por el patio,
  por cada ala y por el piso de arriba.
- **Varias direcciones para entrar**, cada una por otro lado del palacio:
  - la **puerta principal**, con puerta, hacia la calle por donde llega el
    grupo;
  - un **acceso de servicio**, con puerta, en un costado, que da a un ala
    (las cocinas, los depósitos);
  - la **alcantarilla**: una reja en la calle baja a un canal que corre por
    debajo y sube al subsuelo del palacio.
- **Tres niveles**:
  - la **planta baja**, con el patio, las alas y la sala de honor;
  - un **primer piso** sobre las alas, con **al menos dos escaleras** en
    lugares distintos (desde un ala, desde otra ala o hasta la sala de
    honor). Subir no puede ser una trampa: si cortan una escalera, queda la
    otra. Más adelante se va a poder bajar con una cuerda por una ventana;
  - un **subsuelo**, debajo de un ala, con el **calabozo** (donde se tiene
    a los prisioneros) y la salida de la alcantarilla. Se sube a la planta
    baja por una escalera.
- El **tesoro** se guarda en una cámara apartada: junto a la sala de honor
  o en el primer piso.
- La semilla varía de qué lado quedan el servicio y la alcantarilla, cuántas
  salas tiene cada ala, el tamaño del patio, qué ala tiene el primer piso y
  dónde está la cámara del tesoro.
- **Preparado para más adelante**: el muro exterior y las fachadas del
  primer piso son donde se va a poder **escalar** y **entrar por ventanas**
  cuando existan esas reglas. Hasta entonces no hay ventanas ni se trepa.

Un palacio **no es un pasillo**: las salas no van en fila de la entrada al
fondo, y cada entrada abre caminos distintos hasta la sala de honor.

**Campamento.** Va en cualquier terreno que no sea calles. Revisado por el
usuario el 2026-12-09.

- Está **en el centro** de un mapa más grande que el resto (cerca de
  48 × 30), y el terreno lo rodea por todos lados. La entrada del grupo puede
  quedar en cualquier borde: se llega desde varios lados.
- La **defensa la elige el jefe** del campamento (revisado por el usuario
  el 2026-12-13). Se cruza por **dos o tres pasos**:
  - Si el jefe tiene la característica `estratega`, hizo **cavar**
    alrededor: un **foso** si el lugar tiene un río (`fluvial`, o es una
    ribera), lleno por un arroyo zigzagueante de agua baja que sale del
    río; el foso es hondo y no se cruza a pie, el arroyo sí; si no, o en la ladera, un **barranco** hondo. Se
    cruzan por puentes.
  - Si no, acamparon en un **lugar elevado**: el recinto está sobre una
    loma un nivel más alta que el terreno de alrededor, y se sube por
    barrancas. No hay cerco: cuando haya plantas, la loma tendrá matorrales
    alrededor, como una muralla baja.
  - Más adelante, trepar, saltar o nadar podrían abrir otros caminos.
- Adentro, **tiendas** y una **fogata**, que es el lugar de honor.
- Un **corral** apartado de la fogata, donde se tiene a los prisioneros.

**Ninguno.** Se pelea en el terreno. El blanco está del lado opuesto a la
entrada, en un lugar que elige el análisis: un claro, una roca alta.

### 4.3 Tamaño

Cada receta elige el tamaño entre un mínimo y un máximo, con la semilla del
lugar. Hoy todo mide 31 × 17; deja de ser obligatorio. El campamento usa
mapas más grandes (cerca de 48 × 30) y la terminal los recorre con su cámara.

El escenario no depende de la misión ni de quién está: un palacio tiene
siempre su sala de honor, su lugar para el tesoro y su lugar para prisioneros,
y un campamento siempre tiene su corral. La misión solo decide quién va a cada
lugar. Así, el mismo lugar se ve igual aunque cambie quién está adentro.

## 5. Qué cambia para el jugador y el contenido

- **Se puede atacar, rescatar o robar a cualquiera:**
  - **matar**: cualquier actor vivo del lugar que no esté en el grupo;
  - **rescatar**: cualquier actor del lugar que sea `PrisioneroDe` o
    `EsclavoDe` de alguien y no esté en el grupo;
  - **robar**: cualquier objeto del lugar con la característica `tesoro` que
    no lleve el grupo.

  La lista de encuentros escrita a mano desaparece.
- **Todo encuentro con defensores empieza con ellos en sus puestos y sin
  alarma.** Si hay puestos, el grupo se infiltra; si no, entra abiertamente
  (decisión 3 del [doc 14](../tecnica/acciones/14-planes-con-logica-propia-y-decisiones.md#8-decisiones-tomadas-2026-12-08)).
- **Los textos de presentación** se arman por terreno y asentamiento («Te
  preparás para entrar en un palacio…»), con la ambientación del lugar.
- **Los ocho escenarios actuales dejan de usarse** cuando estén las recetas
  nuevas. Se guardan como referencia, fuera del código: el juego no los puede
  usar, pero sirven para inspirar recetas nuevas.

Cambios de contenido:

| Cambio | Para qué |
|---|---|
| Nueva relación `GuardiaDe` (de actor a actor) | Distinguir al guardia del sirviente. |
| Nueva característica `guerrero` | Que un sirviente defienda aunque no sea guardia. |
| Guardia Idris y Guardia Qasim pasan de `Sirviente` a `GuardiaDe` Miraz | Hoy lo de «guardia» solo está en el nombre del archivo. |
| Nazur, Hazek y Sufan pasan de `Sirviente` a `GuardiaDe` Kazir | Son la banda de Kazir: están siempre con él y pelean por él. |
| Nueva relación `PerteneceA` (de objeto a actor) y características `modesto`, `grande` y `enorme` para objetos (2026-12-09) | La fortuna del jefe, de la que salen sus guardias y sirvientes genéricos (3.5 bis). |
| Nuevos objetos «Tesoro de Miraz» y «Tesoro de Zahrim», `tesoro` y `grande`, que `PertenecenA` cada uno (2026-12-09) | Una fortuna regular: 5 guardias y 5 sirvientes genéricos en cada palacio. |
| Hazek y Sufan pasan de `GuardiaDe` a `Sirviente` Kazir, con `guerrero`; Nazur sigue siendo `GuardiaDe` (2026-12-09) | Nazur cuida a Kazir; Hazek y Sufan entran al reparto y cuidan los pasos del barranco. |
| Los eventos de Gorun se guardan fuera del juego base | Piden puntos de un escenario fijo. Se traducen cuando el generador esté armado. Gorun queda como un actor más, que se puede atacar como cualquiera. |

Resultado esperado con el contenido actual:

| Misión | Defensores | Presentes posibles |
|---|---|---|
| Matar a Miraz | Idris, Qasim | Zulema (administradora) |
| Matar a Zahrim | Dahran, si está en Zarabad (es `navegante`) | Sahmun (adivino) |
| Matar a Kazir | Nazur, Hazek, Sufan | — |

## 6. Fuera de alcance

Quedan previstos, pero no se hacen ahora:

- **La construcción modular** del doc 29: módulos que se adaptan entre sí, con
  conectores y resolución de choques. Reemplazaría el interior de las recetas
  sin cambiar las demás etapas.
- **Eventos narrativos que piden elementos del escenario.** Se sumarían como
  requisitos antes de la receta, expresados como papeles («un acceso
  alternativo al espacio del blanco»), nunca como coordenadas.
- Pisos y techos en las casas de las calles, saltos, escalada y ventanas. El
  palacio tiene pisos, pero se entra solo por sus puertas y su alcantarilla.

## 7. Decisiones a revisar

Tomadas para poder avanzar; el usuario puede cambiarlas:

- Un sirviente está presente **la mitad de las veces**.
- Las formas de los terrenos (sección 4.1).

## 8. Riesgos

- **Una variación que rompe el combate.** Un terreno nuevo puede dejar a la IA
  sin opciones, como pasó con la escalera de DosAlturas. Cada receta nueva se
  prueba en todos los tipos y muchas semillas antes de darla por buena.
- **Peleas absurdas por las reglas de participantes**, como un jefe sin nadie
  que lo defienda. Puede ser un resultado válido de la ficción, pero las
  pruebas tienen que mostrar cuántas veces pasa, para decidir si ajustar las
  reglas o el contenido.
- **El escenario de un lugar puede cambiar al actualizar el juego**, si cambia
  una receta. Dentro de una misma versión es siempre el mismo.
