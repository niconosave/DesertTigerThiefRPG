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
| El lugar es `fortaleza`, y el blanco o su custodio `Gobierna` el lugar o tiene gente propia en él (PLAN-2026-072) | Fuerte |
| El blanco o su custodio `Gobierna` el lugar, y el terreno es Calles | Palacio |
| El lugar es `granPuerto`, el terreno es Calles, y el blanco o su custodio trabaja en el puerto: `navegante`, `pescador`, `aduanero` o `estibador` (PLAN-2026-071) | Gran puerto |
| El blanco o su custodio tiene gente propia en el lugar (guardias o sirvientes), y el terreno no es Calles | Campamento |
| Ninguna de las anteriores | Ninguno: se pelea en el terreno |

En un robo, el custodio del objeto se deduce como dice la sección 3.5. En un
rescate, el custodio es el captor.

**El señor de la casa** (pedido del usuario, 2026-12-13). Las reglas no miran
solo al blanco, sino a la casa a la que pertenece. Si el blanco, el captor o
el custodio es guardia o sirviente de alguien que está en el lugar, se sube
por esas relaciones hasta quien no sirve a nadie ahí, y las reglas miran a
ese señor. Así, atacar al guardaespaldas de un jefe de bandidos lleva al
campamento del jefe, con el jefe y toda su gente; atacar a un sirviente de
quien gobierna la ciudad lleva al palacio. Nadie aparece solo, y no se puede
ir eliminando a los guardaespaldas de a uno antes de atacar al jefe. Vale
igual para el palacio, el campamento, el gran puerto y el fuerte.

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
| **Calles** | Un pedazo de una ciudad chica que creció sin plan: un barrio viejo o uno ordenado, con casas que tienen interior y una plaza. | El barrio, las casas, el ancho de las calles, dónde queda la plaza. | `puerto` o `muelle`: un borde de agua con plataformas de madera. `mercado`: puestos en la plaza. Las características inclinan el barrio (ver «Ciudad»). |
| **Bosque** | Troncos dispersos con claros. | Densidad, posición de los claros, sendas entre los árboles. | `sombreado`: más denso. `fluvial`: un río lo atraviesa, como el de la ribera. |
| **Ladera** | Dos o tres alturas separadas por desniveles, con rampas o escalones naturales, y rocas. | Cantidad de niveles, dónde están las rampas, rocas. | `riscoEstrecho`: pasos de una casilla. `rocoso`: más rocas. |
| **Costa** | Mucha agua en un borde, que se hace honda de a poco; arena y rocas bajas. | Forma de la orilla, rocas (a veces ninguna), entrantes de agua. | `muelle`: un muelle que entra al agua. `rocoso`: más rocas. |
| **Ribera** | Un río con sus orillas. Sin vado, corre a lo largo de un borde y la otra orilla queda fuera del mapa. Con vado, cruza el mapa de borde a borde: el vado es el único paso, y el grupo entra por la orilla opuesta al blanco. | Recorrido y recodos del río, dónde queda el vado. | `vado` o `aguasSomeras`: hay vado. `caudaloso`: más ancho. Árboles en las orillas y alguno suelto más lejos, sin llegar a ser un bosque. `fertil`: más árboles. `arido`, `arenoso` o `desierto`: casi ninguno. |
| **Pantano** | Islotes de tierra firme entre aguas estancadas, unidos por franjas angostas. | Cantidad y tamaño de los islotes, cuáles se unen y por dónde. | `aguasSomeras`: más franjas entre los islotes. |
| **Descampado** | Abierto, con pocos obstáculos. | Obstáculos sueltos. | `arido`: arena. `rocoso`: rocas. |

**Ciudad.** Las calles son un pedazo de un asentamiento que creció sin plan.
Revisado por el usuario el 2026-12-13.

- **El tamaño** es una característica del lugar, un sustantivo que se ve:
  `pueblo`, `villa`, `ciudadela` (una ciudad chica) o `ciudad` (una grande,
  pero no una metrópolis). Sin ninguna, se toma como ciudadela.
- **El barrio viejo** está en todos: es donde empezó el asentamiento, con
  casas que cada uno levantó donde quiso. Las calles son lo que quedó entre
  ellas: callejuelas angostas y chuecas que forman un laberinto, con alguna
  plazoleta.
- **El barrio ordenado** solo existe en una `ciudad`: cuando hubo dinero, la
  ciudad se extendió hacia otro lado, con casas mejores y calles anchas por
  donde pasan los carros, entre manzanas que no son todas iguales.
- **Cuál barrio toca lo decide el contexto**, no el lugar: quien tiene
  dinero vive en el barrio ordenado, y actuar ahí es más peligroso. Marineros,
  piratas, ladrones y gente pobre andan por el barrio viejo. En una ciudad,
  el encuentro pasa en el barrio ordenado si el responsable tiene fortuna
  regular o grande; si no, en el viejo. Más adelante, misiones especiales
  con un plan complejo podrán pedir uno u otro.
- Todo lo que queda entre las casas se conecta con la entrada: no hay
  patios encerrados sin salida.
- **Las casas tienen interior:** una o dos piezas, con una puerta a la calle.
  La mayoría de las puertas están cerradas. Adentro se puede pelear o
  esconderse; por ahora están vacías (los muebles llegan con el plan 073).
  No tienen techo ni piso alto todavía.
- **La plaza** está en la mitad del fondo. En el barrio viejo es más chica y
  menos regular.
- **El agua:** todo asentamiento junto al mar (`costero`) o a un río
  (`fluvial`) tiene dónde amarrar un barco, en un borde que da al agua
  hundida.
  - Un pueblo, una villa o una ciudadela tienen un **muelle**: planchas de
    madera puestas así nomás, de distintos largos, donde se pudo.
  - Una ciudad tiene un **puerto**: un malecón con espigones que entran
    en el agua, cada uno con un barco amarrado al costado y una grúa en la
    punta, y una calle ancha por donde pasa la carga, que llega a un
    espigón.
  - **La gente del mar espera junto al agua:** si el blanco es `navegante`
    o `pescador` y hay amarre, la plaza se abre sobre la orilla y el blanco
    está en ella, frente a un espigón o una plancha.
  - El gran puerto es otro asentamiento (PLAN-2026-071).
- **La muralla** (`fortificado`) no aparece en el tablero por ahora.

**Ciudad con relieve (pendiente, PLAN-2026-075).** Pedida por el usuario el
2026-12-13, después de probar la ciudad. Se hace al final del proceso, cuando
ya estén los muebles (PLAN-2026-073). Lo de arriba sigue valiendo hasta
entonces.

- **Por qué:** las casas son tan chicas que casi no se puede pelear adentro,
  y la ciudad es plana: no hay escaleras, pisos altos ni terrazas. Se busca
  más formas de moverse por un mismo tablero sin agrandarlo de más: simular
  un tablero grande cuesta, así que se agranda solo lo necesario.

- **Barrio viejo:**
  - **Calles primero.** Se trazan antes las calles y los callejones, y las
    casas llenan los espacios que quedan entre ellos. Las calles son
    chuecas: cambian de rumbo, y algunas veces, pocas, corren en diagonal.
  - **Menos casas, más grandes y pegadas.** Hay menos casas para que cada
    una sea más grande, y muchas comparten paredes, así que se pierde poco
    lugar. Cada casa tiene un par de habitaciones, y algunas, más de una
    entrada.
  - **Pisos y terrazas.** Algunas casas tienen varios pisos. Los techos son
    terrazas, y muchas casas tienen una escalera para subir a la suya. Como
    las casas están pegadas, desde una terraza se puede caminar a lo largo
    de varias casas. Más adelante, cuando haya trepar y saltar, alguien
    hábil podrá recorrer casi todo el tablero por los techos.
  - **Relieve.** El asentamiento empezó cerca de lugares de difícil acceso,
    por seguridad. El barrio viejo puede estar en varios niveles, hasta 3
    por lo común: partes barranca arriba o sobre un risco. A esas partes se
    sube por escaleras y accesos chuecos, con varios giros, porque la gente
    los armó adaptándose a un terreno que no era parejo.
  - **Agua.** La orilla no es una línea recta: dobla en una esquina del
    tablero, en L, o hace zigzag con varios giros. Hay casas construidas
    justo sobre la orilla, y algunas tienen parte sostenida por pilotes
    sobre el agua. El muelle toma casi toda la costa y rodea esas casas, con
    salidas sobre pilotes: columnas clavadas hasta el fondo que sostienen
    una plataforma sobre el agua.

- **Barrio nuevo:**
  - **Calles ordenadas, pero no en cuadrícula.** La cuadrícula perfecta es
    una rareza histórica: la usaban los romanos en sus campamentos y la
    copiaron algunos arquitectos españoles en las colonias. Las calles del
    barrio nuevo son más rectas, anchas y pavimentadas que las del viejo,
    pero no del todo parejas.
  - **Casas grandes y sueltas.** Tienen varias habitaciones, quizás un
    primer piso y un jardín, y no comparten paredes. Pueden tener varias
    entradas: una grande, con dos puertas una al lado de la otra, y una
    chica en otro lado, por donde entran y salen los sirvientes.
  - **Más difícil de asaltar.** Está armado para que los soldados no se
    pierdan: sin callejones ni casas amontonadas, los guardias ven y
    alcanzan al ladrón. Robar o asaltar ahí es más difícil, y es más fácil
    que te atrapen.
  - **Relieve.** Puede tener algunos cambios de nivel, con partes más altas
    y más bajas unidas por escaleras, pero menos que el barrio viejo: la
    gente se mudó ahí buscando lugares más amplios y lindos.
  - **Agua.** No tiene el puerto de los mercaderes: la gente con dinero no
    quiere vivir donde los marineros cargan y descargan. Tiene un
    amarradero para los barcos de los ricos: una calle de piedras apiladas
    que entra en el mar, con barcos amarrados uno al lado del otro a lo
    largo. Suele tener un varadero para reparar barcos: una barranca que
    baja al agua, por donde suben el barco con sogas, con escaleras a los
    costados. Si en cambio tiene un muelle, es chico, recto y ordenado.

- **Barcos:** por ahora son cascos sobre el agua a los que no se puede
  subir. Más adelante serán barcos dibujados.

- **Lo que tiene el asentamiento y lo que entra en el tablero** (decidido
  el 2026-12-13). Las reglas del lugar siguen igual: una `ciudad` tiene un
  puerto y lo demás tiene un muelle, y que haya un puerto no impide que otra
  gente arme muelles en otra parte. Lo que se vuelve más complejo es decidir
  qué parte del asentamiento entra en el tablero del combate. Si el combate
  tiene que pasar en el puerto, la semilla lo lleva al barrio viejo, donde
  está el puerto. El barrio nuevo nunca tiene el puerto de los mercaderes.

- **El gran puerto** (PLAN-2026-071) tiene su propio escenario, como el
  palacio. Pegados a él hay edificios de aduana, depósitos para grandes
  cargas de mercadería y una calle muy ancha por donde entran y salen los
  carros cargados. Todo eso está bien construido: prolijo, recto y con mucha
  técnica. Alrededor, en cambio, hay barrio viejo, porque la gente con
  dinero no quiere vivir al lado del gran puerto.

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

**Gran puerto (PLAN-2026-071).** Va dentro de las calles, como el palacio:
el grupo llega por el barrio viejo y el puerto ocupa el resto del tablero,
contra el agua. Revisado por el usuario el 2026-12-13.

- **Dónde hay.** Solo en las grandes ciudades de comercio, que llevan la
  característica `granPuerto`: Naram, Til Azur, Talassia y Dar Nazir. Las
  demás ciudades con agua tienen el puerto de las calles.
- **Cuándo pasa adentro.** Cuando el blanco o su custodio trabaja en el
  puerto: gente del mar (`navegante`, `pescador`) o del puerto mismo
  (`aduanero`, `estibador`, características nuevas). Si el blanco gobierna
  el lugar, gana el palacio.
- **Afuera, barrio viejo.** La gente con dinero no quiere vivir al lado del
  gran puerto, así que lo que rodea el recinto es barrio viejo: una franja
  de callejuelas del lado de la entrada del grupo.
- **La calle de los carros.** Una calle muy ancha y recta, por donde entran
  y salen los carros cargados, cruza el barrio viejo y llega al portón.
- **El recinto, cerrado.** Un muro rodea el puerto por el lado de la
  ciudad. Todo lo de adentro está bien construido: prolijo, recto y con
  mucha técnica, de ladrillo o adoquín. Como el palacio, tiene **varias
  formas de entrar**, cada una por otro lado:
  - el **portón**, grande y de dos hojas, al final de la calle de los
    carros, controlado por la aduana;
  - la **puerta de atrás de un depósito**, chica, que da a un callejón del
    barrio viejo;
  - la **alcantarilla**: una escalera en el callejón baja a un canal que
    pasa por debajo del muro y de un depósito y sube al malecón.
  El muro va de borde a borde: no hay forma de rodearlo por la orilla
  (revisado por el usuario el 2026-12-13). Más adelante, nadar podrá ser
  otra entrada.
- **La aduana**, pegada al portón: oficinas, un archivo, una
  cámara para lo decomisado y un calabozo para quien no paga o contrabandea.
  Tiene un primer piso con una terraza que mira al malecón y el **despacho
  del jefe**, cerrado, con una puerta a la terraza. Se sube a la terraza
  desde las oficinas y al despacho desde el archivo de abajo (revisado por
  el usuario el 2026-12-13: el aduanero espera arriba, para que haya que
  subir).
- **Los depósitos**: dos o tres naves grandes para las cargas de
  mercadería, con portones anchos hacia el malecón y una puerta chica atrás.
  Adentro, pilas de fardos, cajas y ánforas en hileras que tapan la vista, y
  un entrepiso de madera al que se sube por escalera.
- **El malecón**: amplio, adoquinado y recto, a lo largo de las dársenas,
  un nivel por encima del agua, como un muelle de verdad: los barcos flotan
  al costado, a su altura.
  Es el lugar **expuesto**, como el patio del palacio: desde él se ve casi
  todo. Lo cortan pilas de carga sueltas, que tapan a medias, y grúas
  grandes.
- **Las dársenas**: el agua entra en el recinto en una o dos dársenas
  rectas, bordeadas por muelles de piedra. El agua es honda, para barcos
  grandes, que están amarrados a lo largo de los muelles. Por ahora son
  cascos a los que no se sube. El agua ocupa todo el lado del mar: estar
  rodeado de agua es parte de sentirse en el puerto.
- **El astillero**: un galpón grande en un extremo del malecón, con un
  barco adentro sobre calzas, un portón al malecón y, del lado del agua, el
  **varadero**: una rampa algo más ancha que un barco, que baja desde el
  piso del galpón hasta por debajo de la superficie. Por ahí suben los
  barcos con sogas para repararlos y los devuelven al agua.
- **Dónde está el blanco** (lugar de honor), según su oficio:
  - gente del mar: en el muelle, junto a su barco;
  - estibador: en la zona de carga del malecón;
  - aduanero: en el despacho del jefe de aduana, en el primer piso.
- **El tesoro**: en la cámara de lo decomisado o en un depósito cerrado.
  **Los prisioneros**: en el calabozo de la aduana.
- **Tamaño**: grande, como el campamento (cerca de 52 × 40), con un malecón
  ancho entre los edificios y el agua. La terminal lo recorre con su
  cámara.
- La semilla varía de qué lado del portón queda la aduana, cuántos
  depósitos hay y dónde, cuántas dársenas y de qué forma, dónde están las
  grúas y las pilas de carga, y qué depósito tiene la puerta de atrás.

**Fuerte (PLAN-2026-072).** Un lugar preparado para resistir a un ejército.
Revisado por el usuario el 2026-12-13.

- **Dónde hay.** En los lugares con la característica `fortaleza`, que no es
  lo mismo que `fortificado` (un lugar con muralla). Todavía no hay ninguno
  en el mapa: el usuario los va a agregar en lugares de importancia
  geopolítica. Hasta entonces se prueba con el menú de desarrollo.
- **Cuándo pasa adentro.** Si el blanco o su custodio gobierna el lugar o
  tiene gente propia en él. En un lugar con `fortaleza`, el fuerte reemplaza
  al palacio y al campamento.
- **Sobre su terreno.** Como el campamento, el fuerte está en el centro de
  un mapa grande y alrededor queda el terreno del lugar, sin calles: por
  ejemplo, una ladera rocosa. El grupo llega desde un borde. Frente a la
  muralla, el terreno está despejado: no hay dónde esconderse al acercarse.
- **La muralla** es gruesa, de dos casillas, y alta. Arriba corre el
  **camino de ronda**, por donde caminan los guardias y desde donde se ve
  lejos. Se sube por escaleras desde el patio.
- **Las torres** sobresalen de la muralla, en las esquinas y a lo largo de
  los lados. Son más altas que la muralla y se entra a ellas desde el
  camino de ronda.
- **Las entradas:**
  - la **puerta principal**, una sola, entre dos torres, con un pasillo que
    atraviesa la muralla y dos puertas, una afuera y otra adentro;
  - una **poterna**: una puerta chica y escondida en otro lado de la
    muralla, cerrada, que atraviesa el muro por un pasillo angosto.
  - Más adelante, escalar la muralla será otra forma de entrar.
- **Adentro:**
  - un **patio** abierto detrás de la puerta, que se ve desde el camino de
    ronda;
  - contra la muralla, lo de todos los días: las **barracas** donde
    duermen los soldados, la **cocina**, la **armería** y el **establo**;
  - la **ciudadela**: el reducto interior, adonde se repliegan los
    defensores si cae la muralla. Revisada dos veces con el usuario el
    2026-12-13: primero era un zigurat, que es un templo; después, un
    bloque con cuartos que no se defendía bien. Tiene dos cuerpos:
    adelante, la **antetorre**, de un piso sobre un zócalo macizo, con la
    azotea de tiro encima; atrás, la **torre del homenaje**, de tres pisos
    y más alta. Sigue cinco reglas:
    1. **Lo que se ataca está bajo tiro.** Dos torres salientes en las
       esquinas del frente cubren la escalera de entrada y las caras de la
       ciudadela: desde ahí se le tira a quien quiera dañar o trepar sus
       muros. La cara de atrás, a tres casillas de la muralla, la cubre el
       camino de ronda. La azotea de tiro queda más alta que la muralla:
       si la muralla cae, desde ahí se tira al camino de ronda y al patio.
    2. **El que entra pasa por donde lo esperan.** Hay un solo acceso, y es
       elevado: una escalera pegada al frente, entre las dos torres, sube
       a la puerta del primer piso. Detrás, un zaguán angosto que dobla
       dos veces corre junto a una **galería de tiro**, separado de ella
       por aspilleras: un antepecho que deja tirar pero no pasar. A la
       galería se entra desde adentro, no desde el zaguán.
    3. **Cada posición que se pierde queda bajo la siguiente.** El zaguán
       termina en una puerta a la **sala de armas**. De ahí, una escalera
       angosta, que uno solo puede sostener, sube al último piso: la
       **sala alta**, los **aposentos del general** y, detrás de ellos, la
       **cámara del tesoro**. Desde la sala alta se sale a la azotea de
       tiro y a las torres.
    4. **El último refugio no es una trampa.** Tiene sus provisiones, su
       agua y una salida. Desde los aposentos, una escalera escondida en el
       muro baja, sin pasar por la sala de armas, al **almacén con la
       cisterna** de la planta baja y a una **poterna trasera**, frente a
       la poterna de la muralla. No se los puede encerrar arriba para que
       se mueran de hambre ni ahogarlos con humo, porque pueden irse. Como
       toda poterna, es un punto débil: chica, escondida y cerrada.
    5. **Nada valioso al alcance de la entrada.** Desde el zaguán y la sala
       de armas no se baja a ningún lado: las provisiones, el agua y el
       tesoro quedan detrás de la última línea. Ningún cuarto al que solo
       se llega desde arriba sirve de refugio.
    - Cada cuarto tiene su uso; no hay cuartos vacíos. Que los defensores
      se replieguen solos de una posición a otra es cosa de los asedios,
      que todavía no existen: el lugar está armado para eso, nada más.
- **Dónde está cada uno:** el blanco, en los aposentos del general; el
  tesoro, en la cámara detrás de los aposentos; los prisioneros, en un
  calabozo en la base de una torre de la muralla.
- **Estilo:** sumerio o asirio, de ladrillo y adobe, aunque comparte rasgos
  con el castillo medieval.
- **Más grande si además es `fortificado`:** murallas más anchas y un
  recinto más grande y complejo.
- **Tamaño:** grande, como el campamento o más (cerca de 56 × 44). La
  terminal lo recorre con su cámara.
- La semilla varía de qué lado quedan la puerta y la poterna, cuántas
  torres hay en cada lado, las medidas de la ciudadela y dónde van las
  barracas y los demás edificios.
- **Fuera del plan:** los asedios, la IA de la defensa y escalar.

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

### 4.4 Adornos (PLAN-2026-073)

Pedido por el usuario el 2026-12-14. Los lugares no son cuartos vacíos:
tienen cosas que los decoran y que dicen qué es cada lugar. Con camas se ve
que es un dormitorio; con horno y vasijas, una cocina; con ropa tendida, un
barrio viejo; con sacos y toneles, un puerto. Casi todos los adornos son solo
dibujo; lo que cambian en el juego depende de su porte.

- **Porte:**
  - **del suelo:** se pisan y no tapan nada. Por ejemplo piedras, platos,
    alfombras, esteras, pasto, hojas o redes tendidas;
  - **mueble:** tapan el paso pero no la vista, así que sirven para
    cubrirse. Por ejemplo camas, mesas, sillas, bancos, cofres, vasijas
    grandes, toneles, sacos, braseros, hornos, abrevaderos, arbustos o
    faroles de pie;
  - **alto:** tapan el paso y la vista. Por ejemplo estanterías, armeros,
    palmeras, pilas altas de materiales o el mástil de un barco;
  - **de arriba:** están sobre las cabezas y no tapan nada. Por ejemplo la
    ropa tendida, la vela recogida, los toldos o los carteles colgados. Una
    ficha que pasa debajo se dibuja encima.
- **Ventana:** un hueco en la pared a la altura de la cabeza. Deja ver y
  tirar de un lado al otro, pero no pasar, como las aspilleras. Pasar
  trepando queda para cuando exista escalar. Hay ventanas en las casas que
  dan a la calle, en el palacio y en la aduana.
- **Puerta:** se dibuja según su forma y su material:
  - cerrada, una tabla del color de la madera, horizontal o vertical según
    la pared;
  - abierta, la hoja contra el marco;
  - los portones de dos hojas y las rejas o poternas se distinguen.
- **Fogata:** es un mueble; su llama titila.
- **Qué va dónde:**
  - **casas:** cama o esteras, mesa con platos, banco o sillas, vasijas,
    un estante y un brasero; ventanas a la calle;
  - **calles:** carteles en las tiendas, faroles, vasijas junto a las
    puertas. En el barrio viejo, ropa tendida de casa a casa. En la plaza,
    toldos sobre los puestos del mercado;
  - **puertos, muelles y el gran puerto:** sacos con cosecha, toneles,
    ánforas, cajones, redes, rollos de cuerda y, cerca del astillero,
    maderos y piedras talladas. Cada barco tiene un mástil con la vela
    recogida;
  - **palacio:** alfombras, divanes, mesas bajas, braseros y macetas;
  - **aduana:** mesas con balanzas, estantes en el archivo y cofres con lo
    decomisado;
  - **campamento:** la fogata, sacos, leña, esteras y armas apoyadas;
  - **fuerte:**
    - barracas: catres;
    - cocina: horno, mesa y vasijas;
    - armería y sala de armas: armeros;
    - establo: heno y abrevadero;
    - almacén: sacos, toneles y vasijas;
    - aposentos: cama, cofre, alfombra y mesa;
    - sala alta: una mesa larga.
- **Plantas según el bioma del lugar:**
  - árido: matas secas, cardos y acacias; palmeras junto al agua;
  - fértil: pasto, flores, arbustos y frutales;
  - bosque: helechos, arbustos y troncos caídos;
  - pantano: juncos y cañas;
  - ribera: juncos, papiros y cañas;
  - costa: matas de playa y caracolas;
  - rocoso: piedras sueltas.
  - Los árboles y las rocas grandes que ya hay siguen como están.
- **Sin tapar el paso:**
  - un adorno que tapa el paso no va en un umbral ni junto a uno;
  - no deja sin camino ninguna parte de un cuarto;
  - si no hay lugar, no se pone.
- **El mismo lugar, los mismos adornos:** salen de la semilla del lugar.
  Ponerlos no cambia el resto del dibujo.
- **El catálogo:** el carácter y el color de cada adorno, de las puertas y
  de las ventanas están en un archivo del contenido, que el usuario cambia
  sin tocar código. Son caracteres de un ancho, sin emojis. Lo que hace
  cada adorno, su porte, está en el código.
- **Fuera del plan:**
  - usar los muebles: revisarlos, esconderse adentro, romperlos o
    tomarlos;
  - la luz, la noche y que los faroles o las fogatas alumbren.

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
