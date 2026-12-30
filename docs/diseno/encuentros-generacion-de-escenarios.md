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

### 3.5 ter La gente de la calle (pendiente, PLAN-2026-077)

Pedida por el usuario el 2026-12-14, mientras se revisaba el barrio nuevo.
En las calles hoy solo están los que tienen que ver con la pelea (3.5), y
una ciudad sin nadie se siente vacía. Se suma **gente que anda por ahí**:
genéricos sin nombre, como los guardias y sirvientes de 3.5 bis, que solo
existen durante el encuentro y no dejan rastro en el mundo.

Esta sección y 3.5 quater se hacen juntas en el PLAN-2026-077. Antes la
gente iba a ir en el 078. El usuario las juntó el 2026-12-14 porque no se
puede probar la vigilancia con razón sin gente en la calle ni guardia de
la ciudad. Primero va la gente con la guardia, y después la regla de las
razones para todos.

- **Quiénes son.** Cada uno tiene un oficio, según el barrio y el lugar.
  En el tablero se ve una letra; el oficio se lee en su nombre («Aguatero
  2») y en el comentario de la pelea («la aguatera sale corriendo»). La
  lista de oficios es contenido, como el catálogo de adornos, para cambiarla
  sin tocar código:
  - barrio viejo: vecinos, aguateros, vendedores ambulantes, mendigos y
    artesanos;
  - barrio nuevo: sirvientes que hacen mandados, vecinos que pasean,
    jardineros, comerciantes y sus clientes;
  - junto al agua: pescadores en el muelle, cargadores en el puerto y
    marineros;
  - con `mercado`: vendedores en sus puestos y compradores.
- **Cuántos.** Pocos, porque cada ficha hace más lento el combate: de 4 a 6
  en el barrio viejo y de 3 a 5 en el nuevo, más 2 o 3 con `mercado` y 1 o
  2 junto al agua, a pleno día. La hora del día los cambia (3.5 quinquies). Si no entran todas las fichas (son 32 como mucho), son
  los primeros que se descartan.
- **Dónde.** En las calles de los dos barrios (la calle, la plaza, la
  placita y el agua, nunca adentro de una casa o de un jardín), y además
  (pedido del usuario el 2026-12-14):
  - **en el gran puerto, trabajadores:** estibadores, cargadores, marineros
    y escribientes de la aduana, que van y vienen entre los barcos, los
    depósitos y la aduana. Como el recinto es un lugar donde el grupo no
    debería estar, ellos sí dan la alarma al verlo;
  - **en el fuerte, soldados:** además de los guardias en sus puestos, la
    tropa que no está de guardia, en las barracas, el patio y la cocina.
    Pelean si hay alarma.
  La franja de calle del palacio puede sumarse después.
- **Qué hacen.** La mayoría camina de un lugar a otro de la calle, ida y
  vuelta, como la tarea de un sirviente pero más larga. Algunos se quedan
  en un lugar, mirando alrededor: el vendedor en su puesto, el mendigo en
  una esquina, el pescador en el muelle. Empiezan repartidos, lejos de la
  entrada del grupo.
- **Ver no alarma en la calle.** En un palacio, un sirviente que ve a un
  desconocido da la alarma. En la calle, ver pasar a alguien no le llama la
  atención a nadie. La gente de la calle sigue la regla de 3.5 quater: sin
  una razón, no da la alarma por ver al grupo, y el grupo no necesita
  esconderse de ella.
- **La violencia sí.** Quien ve un golpe o a alguien caer, o oye un grito de
  alarma, se asusta: grita y se aleja de la pelea hasta salir del tablero,
  como un sirviente que huye. Su grito es un grito más, y los guardias que
  lo oyen se enteran (confirmado por el usuario el 2026-12-14). Así,
  pelear a la vista de la gente es más peligroso, sobre todo en el barrio
  nuevo: el barrio nuevo sale cuando el jefe tiene fortuna regular o
  grande, con 5 a 8 guardias, y el viejo cuando tiene poca, con 0 a 2.
- **La guardia de la ciudad** (confirmada por el usuario el 2026-12-14). Guardias genéricos
  de quien gobierna el lugar, que patrullan las calles de a dos: de 0 a 2
  en el barrio viejo y de 2 a 4 en el nuevo. No molestan a nadie que no les
  dé una razón (3.5 quater). Si ven violencia o oyen un grito, van a la
  pelea y pelean contra el grupo; si lo capturan, lo capturan en nombre de
  quien gobierna.
- **Nadie los ataca**, como a los presentes, pero ocupan su casilla: una
  calle con gente puede trabar el paso, también cuando todos huyen.
- **Más adelante, una IA de la gente.** En una época sin policía, la gente
  no siempre huye de un crimen. Según el lugar y quiénes sean, algunos se
  quedan mirando, otros se juntan para hacer justicia por mano propia y
  otros van a buscar a la guardia de la ciudad. Un testigo puede reconocer
  después al grupo. Cuando exista la hora del día, de noche habrá menos
  gente. Todo eso queda para después: por ahora alcanza con el
  comportamiento simple de arriba.

**Propuesta del plan 077, aprobada por el usuario (2026-12-14).** Precisa lo de arriba;
el detalle técnico está en el contrato 15, 4.16.

- **También frente al palacio y al gran puerto.** Desde el paso 9b del
  plan 075, las calles de enfrente son un barrio, así que tienen gente
  como cualquier barrio.
- **Quiénes se quedan quietos:** en la calle, 1 de cada 4; en el mercado y
  junto al agua, la mitad. Los demás caminan.
- **Dónde empiezan.** Cada uno empieza lo más lejos que se pueda de la
  entrada del grupo y de los que ya se pusieron, a no menos de 10 pasos de
  la entrada. Quien camina va y viene hasta una casilla a unos 12 pasos.
  En el mercado, los quietos se paran junto a un puesto. Los del agua
  están a 2 casillas o menos de ella.
- **La guardia de la ciudad:**
  - Cuántas parejas: en el barrio viejo, una la mitad de las veces y si no,
    ninguna; en el nuevo, una, y la mitad de las veces dos.
  - Solo existe si alguien vivo gobierna el lugar o un lugar que lo abarca.
    Sirve al más cercano de ellos.
  - Son disciplinados.
  - Las rondas: la primera pareja recorre la más larga del barrio, entre
    las dos casillas de calle más alejadas entre sí; la segunda, otra que
    empieza lejos de la primera. El segundo de cada pareja acompaña al
    primero, a su lado o detrás.
  - Se llaman «Guardia de la ciudad N».
- **Descarte:** primero la gente, después la guardia de la ciudad, después
  los sirvientes del jefe y después sus guardias.
- **A quién se avisa.** Quien se entera va a avisar solo a los que pelean
  por el jefe, y la banda pasa a defender cuando todos ellos lo saben. La
  gente, los sirvientes y la guardia de la ciudad no cuentan; hoy un
  guardia puede ir a avisarle a un sirviente. Quien no se enteró sigue con
  lo suyo aunque su bando ya pelee.
- **La gente de la calle no va a ver los ruidos,** como una puerta o
  alguien liberado. Los guardias y los sirvientes siguen yendo, como hasta
  ahora.
- **El grupo no busca pelea con la guardia de la ciudad** mientras ella no
  se enteró.
- **En el tablero,** la gente se ve con `g`; la guardia de la ciudad, con
  `E`, como todo el que pelea.
- **En el gran puerto,** de 3 a 5 trabajadores van y vienen, como los
  sirvientes, entre los espacios del recinto: el malecón, los depósitos, la
  aduana y el astillero.
- **En el fuerte,** de 3 a 5 soldados fuera de guardia van y vienen entre
  las barracas, el patio y la cocina. No son disciplinados. Ven al grupo y
  dan la alarma como cualquiera en el fuerte, y pelean cuando se enteran.
  Se llaman «Soldado N».
- **Los oficios son contenido.** Cada oficio dice su nombre, en qué sitios
  anda (barrio viejo, barrio nuevo, mercado, agua o gran puerto) y si se
  queda quieto. El femenino es otra entrada («Aguatero», «Aguatera»). Así
  se agregan o se quitan oficios sin tocar código.

### 3.5 quater Vigilar con razón (pendiente, PLAN-2026-077)

Pedido por el usuario el 2026-12-14. Hoy todo encuentro empieza con los
defensores en sus puestos, mirando, y quien ve al grupo da la alarma. Eso
tiene sentido donde el grupo no debería estar, pero no en la calle: quien no
tiene motivo para esperar un ataque no está en guardia, y ver a un extraño
no le hace pensar que lo vienen a atacar.

- **La regla.** Ver al grupo da la alarma solo a quien tiene una razón para
  desconfiar de él. Sin razón, lo deja pasar. Vale para todos: guardias,
  sirvientes y la gente de la calle.
- **Las razones.** Alcanza con una:
  1. **El grupo está donde no debería.** Un palacio, un fuerte o un
     campamento, y en la ciudad una casa o un jardín ajenos. Ahí quien lo
     ve da la alarma, como hasta ahora.
  2. **Lo conocen como enemigo.** Alguien del grupo es `EnemigoDe` el jefe
     (el blanco, el custodio o el captor), o el jefe lo es de él: el jefe y
     su gente lo esperan y lo reconocen.
  3. **Es enemigo de quien gobierna el lugar.** Alguien del grupo es
     `EnemigoDe` quien `Gobierna` el lugar, o un lugar que lo abarca, como
     un reino. Lo reconoce la gente del gobernante, y también la guardia de
     la ciudad si existe.
  4. **Es un criminal buscado en el lugar.** No es una razón aparte: ser buscado es ser enemigo de quien gobierna, la razón 3
     (3.5 sexies, PLAN-2026-079).
- **Los actos siempre alarman.** Sin razón previa, lo que alarma es lo que
  el grupo hace: un golpe, alguien que cae, un robo, abrir el encierro de
  un prisionero. Se entera quien lo ve o quien oye el grito de alguien que
  lo vio. Desde ahí, los que se enteraron tienen razón para desconfiar del
  grupo.
- **Qué cambia en la calle.** Sin razón, nadie está en guardia: el grupo
  entra como cualquiera que pasa, sin esconderse, y puede acercarse al
  blanco. El ataque empieza con su primer golpe, por sorpresa: los que lo
  ven gritan y la gente del blanco se defiende. La pelea en la calle pasa a
  ser rápida y a la vista, y la gente que grita y huye la hace peligrosa.
- **Qué no cambia.** Un ataque en un palacio, un fuerte o un campamento
  sigue como hasta ahora, porque el grupo no debería estar ahí (razón 1).
  Adentro de una casa de la ciudad, igual.
- **El grupo sabe** si alguien tiene razón para vigilarlo: conoce sus
  enemistades y sabe dónde está. Si nadie la tiene, no se esconde.
- **Más adelante:**
  - **Criminales por lugar** (PLAN-2026-079). En la antigüedad ser criminal
    no es algo universal: quien comete un crimen en una ciudad, y lo ven,
    pasa a ser buscado ahí, no en todas partes. Ver 3.5 sexies.
  - **Disfraces y apariencias.** Un actor disfrazado, o que aparenta ser
    otro, no da las razones 2 a 4, y hasta podría entrar donde no debería:
    por ejemplo, pasar por trabajador del gran puerto. Hasta entonces, el
    recinto del gran puerto es como el palacio (decidido por el usuario el
    2026-12-14).
  - **Sospechar por lo que se ve.** Un guardia que ve a alguien con un arma
    en la mano acercarse a su señor se pone en guardia aunque no lo
    conozca.

**Propuesta del plan 077, aprobada por el usuario (2026-12-14).** Precisa lo de arriba;
el detalle técnico está en el contrato 15, 4.16.

- **Lugar público y lugar privado.**
  - Son públicos las calles, las plazas, las placitas y el amarre de un
    barrio, si no son parte de un asentamiento.
  - Todo lo demás es privado: el palacio, el fuerte, el campamento, el
    recinto del gran puerto, las casas, los jardines y los patios.
  - También es privado todo el terreno fuera de una ciudad. Por eso, ahí no
    cambia nada.
- **Frente al palacio y al gran puerto, la calle es calle.** Los centinelas
  de la puerta no dan la alarma por ver pasar al grupo, pero sí al verlo
  entrar. Si tienen razón 2 o 3, la dan también al verlo pasar.
- **Quién tiene la razón 2 y quién la 3.**
  - La razón 2 la tiene la gente del jefe: sus guardias, sus sirvientes y
    sus genéricos.
  - La razón 3 la tiene la guardia de la ciudad.
  - Si el jefe es quien gobierna, su gente tiene las dos.
  - La gente de la calle no tiene ninguna de las dos: solo da la alarma al
    ver al grupo en un lugar privado.
- **Qué es un acto:** un golpe entre el grupo y los otros, una herida,
  recoger lo que se vino a buscar o liberar a un cautivo. Se entera quien ve
  la casilla donde pasó.
- **La pisada también necesita razón.** Oír pasar a alguien pegado no
  alarma en la calle a quien no tiene razón.
- **Qué hace el grupo con lo que sabe.**
  - Se esconde solo de quien daría la alarma al verlo, y donde la daría.
  - Entra abiertamente cuando se cumplen las dos cosas: nadie tiene razón 2
    ni 3, y el blanco y lo que viene a buscar están en un lugar público.
  - Si no, se infiltra o embosca, como hasta ahora.

### 3.5 quinquies La hora del día (PLAN-2026-080)

Pedida por el usuario el 2026-12-14. Quien ataca a alguien en un lugar con
mucha gente tiene el buen sentido de elegir la hora: de noche, cuando la
gente duerme, o cuando está lejos, trabajando. Por eso el tablero no se
llena siempre de gente, y el encuentro tiene una **hora del día**.

- **La hora** es parte de la situación del encuentro, como el lugar.
  Primero se toma la hora en que llega el grupo; más adelante el jugador
  podrá elegir cuándo atacar.
- **Lo que dice la receta.** Cada receta trae, para los genéricos de su
  escenario, qué pasa a lo largo del día, por franjas (madrugada, mañana,
  tarde, anochecer, noche). Son dos valores por franja:
  - **cuántos están:** la parte de los extras que está en el lugar. El
    resto no está: se fue a trabajar, a comprar o a su casa, y no se pone;
  - **cuántos duermen:** de los que están, la parte que duerme.
- **Ejemplos:**
  - **calles:** de día hay poca gente, porque muchos están trabajando (en
    el barrio nuevo, menos todavía). De noche están todos, pero durmiendo
    en sus casas. Hay mucha gente despierta en la calle en dos franjas
    cortas: al amanecer, antes de ir a trabajar, y al anochecer (usuario,
    2026-12-15);
  - **palacio:** la gente trabaja ahí mismo, así que está más o menos igual
    todo el día; de noche, la mayoría de los sirvientes duerme;
  - **gran puerto:** mucha gente de día y casi nadie de noche;
  - **fuerte y campamento:** casi todos siempre; de noche duerme la tropa.
- **Dormir no es desaparecer.** Quien duerme está en una cama (o una
  estera, o un catre) de su lugar: un sirviente en su cuarto, un soldado en
  la barraca, un vecino en su casa. No ve. Se despierta con un grito, con
  ruido cerca o si lo tocan, y después actúa como despierto.
- **Los guardias van aparte: se turnan.** Siempre hay guardias de guardia,
  también de noche, en sus puestos y sus rondas. De noche son menos y el
  resto duerme en su lugar: algunos guardias también pueden estar dormidos
  en una cama. Lo mismo la guardia de la ciudad, que patrulla las calles
  también de noche.
- **Más adelante:** la luz (de noche se ve menos lejos, y los faroles y las
  fogatas alumbran), y que el jugador elija la hora o espere a la hora
  indicada.

**Propuesta del plan 080, aprobada por el usuario (2026-12-15).** El
detalle está en el [plan](../planes/completados/2026-12-15-80-hora-del-dia.md)
y, al implementarse, en el contrato 15, 4.17.

- **Por ahora el grupo llega siempre de tarde, a las 15.** La hora 0 es la
  medianoche. En el menú de desarrollo se puede elegir la franja.
- **Las franjas:** noche (21 a 5), madrugada (5 a 7), mañana (7 a 12),
  tarde (12 a 18) y anochecer (18 a 21).
- **Una tabla por receta**, con qué parte de cada clase está y qué parte
  duerme en cada franja. Se redondea sin azar.
- **Dormir:** en una cama libre de su lugar (los vecinos, en las casas de
  su barrio); sin cama, no se pone. No ve. Se despierta con un grito, con
  ruido cerca o si alguien pasa pegado.
- **Los guardias se turnan:** queda despierto al menos uno por rol. La
  guardia de la ciudad, de noche, sale con el mínimo de parejas.
- **Los actores con nombre** siguen como hoy, siempre despiertos.
- **Primero que funcione.** No se deja afuera nada por la lentitud: eso se
  revisa después (usuario, 2026-12-15).

### 3.5 sexies Criminales por lugar (PLAN-2026-079)

Pedido por el usuario el 2026-12-14. En una época antigua, ser criminal no
es universal: quien comete un crimen en un lugar, y lo ven, pasa a ser
buscado en ese lugar, no en todas partes.

Es una versión simple, para tirar (usuario, 2026-12-15). Más adelante habrá
moralidades distintas según las culturas, y reinos y otras organizaciones
políticas más complejas, y esto se rehará. Hoy lo único que hay para
trabajar es la enemistad con quien gobierna un lugar.

**Propuesta del plan 079, aprobada por el usuario (2026-12-15).** El
detalle está en el [plan](../planes/completados/2026-12-15-79-criminales-por-lugar.md).

- **Ser buscado es ser enemigo de quien gobierna.** No hay una razón 4
  aparte: el crimen lleva a la razón 3.
- **Crimen:** cualquiera de los actos que ya alarman (un golpe, una herida,
  un robo, una liberación), contra quien sea.
- **Testigo:** alguien que no es del grupo, se enteró del grupo durante el
  encuentro y terminó vivo. Si nadie se enteró, o murieron todos los que se
  enteraron, el crimen no se sabe.
- **Quién busca:** quien gobierna el lugar, o el lugar más cercano que lo
  abarca. Si nadie gobierna, o si quien gobierna muere en ese mismo
  encuentro, nadie busca al grupo.
- **Al cerrar el encuentro:** si hubo un crimen y queda un testigo, cada
  integrante del grupo que sigue vivo pasa a ser `EnemigoDe` quien gobierna.
  El texto de cierre lo dice, y se ve en la ficha.
- **Después:** en ese lugar, la guardia de la ciudad da la alarma apenas ve
  al grupo, y el grupo se esconde de ella. La gente de la calle sigue sin
  reconocer a nadie.
- **No se olvida:** no se paga ni se perdona, por ahora.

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

**Primero el lugar, después a quién se ataca (decidido por el usuario el
2026-12-14, PLAN-2026-075, paso 9).** Pedido por el usuario el 2026-12-14: el escenario tiene que
corresponder a lo que hay en el lugar. Si una ciudadela no tiene puerto, no
aparece un puerto aunque el blanco sea marinero; si un pueblo tiene un vecino
rico, no por eso aparece un barrio nuevo. Se decide en dos pasos:

1. **Qué hay en el lugar.** Sale solo de las características del lugar, sin
   mirar a quién se ataca:
   - **Barrios:** todo asentamiento tiene barrio viejo. Solo una `ciudad`
     tiene, además, barrio nuevo. Un `pueblo`, una `villa` o una
     `ciudadela`, no.
   - **Amarre:** solo si el lugar lo dice. Con `puerto`, un puerto con
     malecón y espigones; con `muelle` (y sin `puerto`), un muelle de
     planchas. Un lugar `costero` o `fluvial` sin ninguno de los dos tiene
     la orilla, pero nadie amarra ahí: no hay espigones ni planchas.
     Hasta el 2026-12-14 el amarre salía de `costero` o `fluvial` y del
     tamaño, y se dibujaba aunque el lugar no lo tuviera. La orilla sin
     amarre la aprobó el usuario.
   - **Gran puerto:** solo con `granPuerto`. **Fuerte:** solo con
     `fortaleza`. **Palacio:** solo donde alguien `Gobierna` el lugar.
     **Mercado:** solo con `mercado`.
   - **Los lugares muy chicos no tienen gobernante** (decidido por el
     usuario el 2026-12-14). En el campo, quien gobierna una villa agrícola
     suele tener una casona enorme; en un lugar muy pobre, vive como los
     demás. Algo intermedio, como una casa grande, pide más desarrollo: por
     ahora el contenido no le pone gobernante a un `pueblo`, y el palacio
     sale donde haya alguien que gobierne. Más adelante habrá algo mejor.
2. **Dónde pasa, según a quién se ataca.** De lo que hay, se elige con
   reglas en orden; gana la primera que se cumple:
   1. Quien manda en una `fortaleza`, o tiene ahí a su gente: el fuerte.
   2. Quien gobierna el lugar: el palacio.
   3. La gente del mar o del puerto (`navegante`, `pescador`, `aduanero`,
      `estibador`), donde hay gran puerto: adentro del gran puerto.
   4. La gente del mar, donde hay amarre: el barrio viejo, con la plaza
      abierta sobre el agua, aunque tenga dinero. Los marineros viven
      donde trabajan.
   5. Quien tiene fortuna regular o grande, donde hay barrio nuevo: el
      barrio nuevo.
   6. Los demás: el barrio viejo, con la plaza en el medio.
   - Lo que el lugar no tiene no se elige: si la regla pide algo que no
     hay, se pasa a la siguiente.
   - Más adelante, misiones especiales podrán pedir un lugar en
     particular (un barrio, el puerto), siempre que el lugar lo tenga.

**Ciudad con relieve (PLAN-2026-075, implementado).** Pedida por el
usuario el 2026-12-13, después de probar la ciudad. Donde contradice lo de
arriba, manda esto. Las medidas están en el contrato 15, 4.5.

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
    los armó adaptándose a un terreno que no era parejo. Un nivel de
    terreno mide lo mismo que un piso: algunas casas pegadas a un risco
    tienen la terraza a la altura de la calle de arriba.
  - **Techos que piden destreza** (decidido por el usuario el 2026-12-14).
    Las casas pegadas forman hileras cortas: dentro de una hilera, las
    terrazas a la misma altura se caminan de corrido, porque las casas
    comparten paredes. Entre una hilera y otra hay un pasaje angosto o una
    diferencia de altura. Hoy eso corta el camino; cuando haya trepar y
    saltar, recorrer el barrio por los techos va a ser cosa de un grupo con
    buena acrobacia, no de cualquiera.
  - **Agua.** La orilla no es una línea recta: el barrio viejo se levantó
    en rocas y riscos que daban defensa, y su costa es igual de despareja.
    Dobla en una esquina del tablero, en L, o hace zigzag con varios giros;
    el tablero se agranda lo necesario para que entre esa forma. También
    puede ser al revés (decidido por el usuario el 2026-12-14): una bahía
    en una esquina, con el barrio en L alrededor del agua, de modo que de
    una orilla se ve la otra. Hay casas construidas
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
  - **Calles empedradas** (pedido del usuario el 2026-12-14, después de
    probar la segunda versión). Las calles y las plazas son de piedra, y se
    nota que es un barrio rico: el barrio viejo sigue con calles de tierra.
    En el tablero, un **cordón** marca el límite de la calle: una línea en
    todo su borde, donde toca una casa, un jardín o una tapia (decidido
    por el usuario el 2026-12-14). Así se ve por dónde va la calle aunque
    las casas no la encierren del todo. El cuadriculado del piso, que dice
    la altura, no se toca, y no hace falta un material de piso nuevo
    (quedan para más adelante). Es solo dibujo: el cordón se pisa y no
    tapa nada.
  - **Manzanas a la manera de Atenas** (pedido del usuario el 2026-12-14,
    después de probar la segunda versión, con un mapa de Atenas como
    referencia). Como en el barrio viejo, primero se trazan las calles y
    después se llena todo lo que queda.
    - Las casas van una al lado de la otra, pero sin compartir paredes:
      entre una casa y la de al lado queda un pasillo angosto que lleva al
      fondo.
    - Cada manzana tiene dos hileras de lotes, espalda con espalda, y cada
      hilera da a su calle.
    - La casa va adelante, sobre la calle. Más o menos la mitad de los
      lotes tiene jardín en el fondo; en los demás la casa ocupa casi todo
      el lote (ver Jardines).
    - Desde la calle se ve una fila de fachadas casi seguida. Los jardines
      se descubren al meterse por un pasillo o al cruzar una casa.
    - En los bordes del tablero, las manzanas quedan cortadas: se ve una
      sola hilera, con los jardines contra el borde.
    - **Por qué:** en la segunda versión cada casa tenía jardín de todos
      los lados. Entre una casa y otra quedaban varias casillas abiertas y
      todo el piso era igual, así que no se veía por dónde iban las calles,
      y el barrio parecía un descampado con casas. La primera versión era
      peor: una sola casa en el medio de cada manzana.
  - **Casas sueltas, de todos los tamaños.** En el barrio nuevo viven
    ricos y no tan ricos: hay casas chicas, medianas y casonas. Las casas
    tienen varias habitaciones y a veces un primer piso. Tienen dos
    entradas: una grande, con dos puertas una al lado de la otra, que da a
    la calle, y una chica que da al jardín, por donde entran y salen los
    sirvientes. Las casas no cambian desde la segunda versión (el usuario
    quedó conforme con ellas): cambia dónde van y dónde queda su jardín.
  - **Casonas** (decidido por el usuario el 2026-12-14: tienen que
    seguir). Todo barrio nuevo tiene al menos una. La casona cruza la
    manzana: su lote va de una calle a la de enfrente, con la casa sobre una
    y, detrás, el jardín más grande del barrio, que llega hasta la otra.
    Tiene dos pisos, y muchas veces tapia o pileta.
  - **Jardines.** Quedan en el fondo del lote y miden más o menos lo mismo
    que la casa, con plantas y árboles.
    - Solo más o menos la mitad de las casas tiene jardín (decidido por el
      usuario el 2026-12-14, después de probar la tercera vuelta). En las
      demás, la casa se alarga hacia el fondo con una construcción baja
      (un cuarto de servicio, un depósito o un taller) y le queda, a lo
      sumo, un patio chico. Las casonas tienen siempre jardín.
    - **Por qué:** con un jardín en cada lote había tanto verde que no se
      veía dónde terminaba un terreno y empezaba la calle. Aunque viva gente
      con recursos, sigue siendo una ciudad, muchas veces amurallada, donde
      el lugar se agota rápido; aun así, la gente se las arreglaba para
      tener un jardín.
    - Entre un jardín y el vecino hay un cerco bajo, que corta el paso pero
      no la vista. A cada jardín se entra por su pasillo o por su casa.
    - Algunos, más seguido los de las casonas, tienen tapia: un muro alto
      que tampoco deja ver, y el pasillo cerrado con una puerta (decidido
      por el usuario el 2026-12-14).
  - **Pileta.** Algunas casas grandes tienen una pileta en el jardín. A
    veces es honda y corta el paso; a veces es baja y se cruza con el agua
    a la cintura (decidido por el usuario el 2026-12-14).
  - **Plazas grandes y chicas** (decidido por el usuario el 2026-12-14).
    - La plaza grande ocupa parte de una manzana, de calle a calle. Tiene
      una fuente en el medio y bancos alrededor, y lo demás de su manzana
      son casas con tienda que dan a ella. Con `mercado`, también tiene
      puestos.
    - Las plazas chicas, o placitas, son huecos que quedan entre las
      casas: en el medio de una hilera, entre dos lotes, o en una esquina.
      Tienen una fuente chica o un árbol, y bancos. No son raras: hay de 1
      a 3 en cada barrio.
  - **Lo que pagó la ciudad:** el empedrado, las fuentes y los bancos de
    las plazas, y en las calles anchas, árboles en hilera y faroles en las
    esquinas.
  - **Comercio.** La gente con dinero no va a comprar al barrio viejo.
    Algunas casas que dan a la plaza, o a las calles que llegan a ella, son
    tiendas: abajo la tienda, abierta a la calle, con su toldo y su cartel,
    y arriba la vivienda. Con `mercado`, la plaza también tiene puestos.
  - **Tamaño** (2026-12-14). El barrio nuevo ocupa más tierra que el viejo:
    muchos lotes tienen jardín, así que la misma cantidad de casas
    necesita más lugar. Hasta la segunda versión los dos tenían
    la misma tierra. El viejo se veía más grande porque está lleno de casas
    y porque su agua en L le suma columnas al tablero. Un tablero más
    grande cuesta más de simular: si se nota, se achica.
  - **Más difícil de asaltar.** Está armado para que los soldados no se
    pierdan: las calles son anchas y rectas, sin callejones, y desde ellas
    los guardias ven lejos y alcanzan al ladrón. Robar o asaltar ahí es más
    difícil, y es más fácil que te atrapen. Lo que queda escondido son los
    jardines, detrás de las casas, y más todavía los tapiados: son el lugar
    donde esconderse dentro de un barrio que vigila bien.
  - **Más adelante:** casas con patio interior (la casa alrededor de un
    patio abierto, muy del desierto), una galería techada con columnas y
    tiendas en un lado de la plaza, y materiales de piso (el empedrado, la
    madera del muelle, la piedra del malecón), cada uno con su dibujo.
  - **Relieve.** Puede tener algunos cambios de nivel, con partes más altas
    y más bajas unidas por escaleras, pero menos que el barrio viejo: la
    gente se mudó ahí buscando lugares más amplios y lindos. La barranca
    pasa por el fondo de una manzana, entre sus dos hileras: los jardines
    de una quedan abajo y los de la otra, arriba.
  - **Agua.** No tiene el puerto de los mercaderes: la gente con dinero no
    quiere vivir donde los marineros cargan y descargan. Tiene un
    amarradero para los barcos de los ricos: una calle de piedras apiladas
    que entra en el mar, con barcos amarrados uno al lado del otro a lo
    largo. Suele tener un varadero para reparar barcos: una barranca que
    baja al agua, por donde suben el barco con sogas, con escaleras a los
    costados. Si en cambio tiene un muelle, es chico, recto y ordenado. La
    costa es más pareja que la del barrio viejo: recta o con un giro suave.

- **Barcos:** por ahora son cascos sobre el agua a los que no se puede
  subir. Más adelante serán barcos dibujados.

- **Lo que tiene el asentamiento y lo que entra en el tablero** (decidido
  el 2026-12-13). Las reglas del lugar siguen igual: una `ciudad` tiene un
  puerto y lo demás tiene un muelle, y que haya un puerto no impide que otra
  gente arme muelles en otra parte. Lo que se vuelve más complejo es decidir
  qué parte del asentamiento entra en el tablero del combate. Si el combate
  tiene que pasar en el puerto, la semilla lo lleva al barrio viejo, donde
  está el puerto. El barrio nuevo nunca tiene el puerto de los mercaderes.

**Río en la ciudad (PLAN-2026-076, implementado).** Pedido por el usuario el
2026-12-14, mientras se hacía la ciudad con relieve.

- **El río cruza el barrio.** En un lugar `fluvial`, el río no corre por un
  borde: atraviesa el asentamiento de un borde a otro, y el barrio se
  levanta a los dos lados.
- **Desembocadura.** Un lugar puede ser `costero` y `fluvial` a la vez: el
  río cruza la ciudad y desemboca en el mar, que conserva su orilla (la
  quebrada del barrio viejo, la pareja del nuevo).
- **Puentes.** Las calles cruzan el río por puentes, y las dos orillas
  siempre quedan unidas.
- **Barrio viejo:** el río zigzaguea, con orillas desparejas, y los
  puentes son angostos, de tablas o de piedra, hechos así nomás donde la
  gente los necesitó, sin alinearse con las calles. Las orillas tienen
  muelles chicos y casas sobre pilotes, como la costa.
- **Barrio nuevo:** el río corre más derecho, entre orillas prolijas de
  piedra, y los puentes son anchos y rectos, alineados con las calles.
- **Relieve.** El río corre por lo más bajo: no atraviesa una meseta, o la
  corta en un barranco.
- Sobre esto va después el **gran puerto de río** (Esh Kadur, Ur Eshan).

**Propuesta del plan 076, aprobada por el usuario (2026-12-15).** El detalle
está en el [plan](../planes/completados/2026-12-15-76-rio-en-la-ciudad.md).

- **Solo en las calles,** barrio viejo y nuevo. El palacio, el gran puerto y
  el fuerte no cambian.
- **El río cruza de sur a norte, entre la entrada y la plaza:** para llegar
  al blanco hay que pasar por un puente. Es hondo; mide de 3 a 4 casillas, y
  de 5 a 7 si es `caudaloso` o si tiene amarre sin mar.
- **Sin mar,** entra por un borde y sale por el otro, y ya no hay agua en el
  borde norte. **Con mar,** el mar sigue al norte con su orilla, y el río
  desemboca en él (en la bahía, si la orilla es una bahía).
- **Barrio viejo:**
  - el río zigzaguea;
  - 2 o 3 puentes angostos, que se ponen primero, y las calles van hasta
    ellos;
  - las casas llegan hasta el agua;
  - si el río cruza una meseta, la corta en un barranco, y el puente que
    lo cruza es alto.
- **Barrio nuevo:**
  - el río toma el lugar de una calle de norte a sur y corre derecho, entre
    paseos de piedra;
  - cada calle de este a oeste lo cruza por un puente ancho y recto;
  - con río, no hay barranca.
- **Amarre sin mar:** pasarela de tablas o malecón de piedra a lo largo de
  la orilla, con barcos de costado. Con mar, el amarre sigue en la costa y
  la boca del río se cruza por un puente.
- **La gente del mar** espera junto al río si no hay mar. Los puentes se
  ven como las tablas del muelle hasta que haya materiales de piso.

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
- **El agua agregada agranda el tablero** (decidido por el usuario el
  2026-12-14). Cuando el lugar (`costero`, `fluvial`) le suma agua a un
  escenario que no la tiene por su terreno, el tablero crece lo que ocupa el
  agua: la tierra donde se juega mide lo mismo que sin agua. El agua de un
  borde, además, es más ancha que antes (de 8 a 10 casillas más), para que
  se vea como mar o río y no como una zanja. Los terrenos de agua (costa,
  ribera, pantano) ya se miden con su agua y no cambian.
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
- ~~**Preparado para más adelante**: el muro exterior y las fachadas del
  primer piso son donde se va a poder **escalar** y **entrar por ventanas**
  cuando existan esas reglas. Hasta entonces no hay ventanas ni se trepa.~~
- **Techo** (2026-12-27, pedido del usuario): una losa sobre los muros tapa
  todo el palacio salvo el patio. Quien trepa un muro queda parado encima, en
  «techo del palacio», que no es parte del recinto; antes no había techo y se
  bajaba adentro desde arriba del muro.
- **Caminos de infiltración** (PLAN-2026-102, 2026-12-27): de una a tres ventanas en la fachada del
  primer piso, a las que se llega trepando desde la calle; y la alcantarilla,
  de ladrón, con una reja con llave que se fuerza o se derriba
  ([contrato 20](../tecnica/acciones/20-caminos-de-infiltracion.md), §11.12).

Un palacio **no es un pasillo**: las salas no van en fila de la entrada al
fondo, y cada entrada abre caminos distintos hasta la sala de honor.

**Las calles alrededor del palacio y del gran puerto (aprobado por el
usuario el 2026-12-14, PLAN-2026-075, paso 9b, implementado).** Antes, los
dos armaban su barrio con las casitas de la ciudad plana, en una franja
angosta. Las casas nuevas
son más grandes y el barrio nuevo pide manzanas anchas, así que la franja
tiene que crecer y cada barrio adaptarse a ella.

- **Palacio:**
  - **Qué barrio.** Sale de las reglas de «Primero el lugar»: en una
    `ciudad`, quien gobierna tiene dinero y el palacio queda en el barrio
    nuevo; en una ciudadela o una villa, en el viejo. Hoy Zarabad y Nuris
    son ciudadelas: su palacio da a un barrio viejo.
  - **Más ancho.** La franja al oeste del palacio pasa de 12–16 a 20–26
    columnas con barrio viejo, y a una manzana entera (22–28) más la calle
    del borde con barrio nuevo. El tablero queda de 50 a 62 de ancho, por
    debajo del máximo de 64. El alto no cambia: lo marca el palacio.
  - **Barrio viejo.** La explanada frente al palacio hace de plaza: las
    callejuelas se trazan desde la entrada del grupo, al oeste, hasta la
    avenida. Las casas son las del barrio viejo de las calles, con
    habitaciones, pisos y terrazas, pero sin barranca: el suelo es uno solo,
    el del palacio.
  - **Barrio nuevo.** Como el alto no da para franjas de manzanas, la
    manzana gira: las hileras corren de norte a sur. Una da a la avenida,
    con las casas mirando al palacio; la otra, a la calle del borde oeste;
    los fondos, espalda con espalda en el medio. La calle por donde llega
    el grupo la corta en dos manzanas. La avenida y la explanada son la
    plaza, así que no hay placitas. El resto (casas, jardines a la mitad,
    tapias, cercos, cordón) es igual que en las calles. Cada manzana es
    corta (de norte a sur entra solo la mitad del palacio), así que no
    entra una casona: quedan unas pocas casas de cada lado.
  - **Agua.** Como ahora, al norte, con el amarre que tenga el lugar o la
    orilla sola.
- **Gran puerto:**
  - **Siempre barrio viejo**, como ya estaba decidido.
  - **Más ancho.** La franja pasa de 12–15 a 18–22 columnas, para que
    entren las casas con habitaciones. El tablero llega a 62 como mucho.
  - **La calle de los carros hace de plaza:** las callejuelas se trazan
    desde la entrada del grupo hasta ella. El callejón a lo largo del muro
    del recinto sigue.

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
  otra entrada. Caminos de infiltración (PLAN-2026-102, 2026-12-27): la alcantarilla, de ladrón, con
  una reja con llave al pie de la escalera del malecón; y dos tramos del muro
  para trepar, uno al depósito y otro a la terraza ([contrato 20](../tecnica/acciones/20-caminos-de-infiltracion.md), §11.12).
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
       toda poterna, es un punto débil: chica, escondida y cerrada. Caminos de
  infiltración (PLAN-2026-102, 2026-12-27): la poterna, de ladrón, y un tramo de muralla para
  trepar, lejos de las torres ([contrato 20](../tecnica/acciones/20-caminos-de-infiltracion.md), §11.12).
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
    río; el foso es hondo y no se cruza a pie, el arroyo sí; si no, o en la ladera, un **barranco** ~~hondo~~ (un zanjón de dos niveles, con piso, que se cruza bajando y trepando; 2026-12-27). Se
    cruzan por puentes.
  - Si no, acamparon en un **lugar elevado**: el recinto está sobre una
    loma un nivel más alta que el terreno de alrededor, y se sube por
    barrancas. No hay cerco: cuando haya plantas, la loma tendrá matorrales
    alrededor, como una muralla baja.
  - Caminos de infiltración (PLAN-2026-102, 2026-12-27): con foso, nadarlo; con loma, trepar la
    barranca, los dos lejos de los pasos; y, si ningún paso lo ve, por detrás
    del corral, de ladrón. ~~Con barranco, ninguno: quien cae al fondo queda
    atrapado~~ Con el zanjón (el barranco), bajar al fondo y trepar del otro
    lado, lejos de los pasos: el zanjón baja dos niveles y tiene piso
    (2026-12-27) ([contrato 20](../tecnica/acciones/20-caminos-de-infiltracion.md), §8, punto 4, y §11.12).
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
  tirar de un lado al otro, ~~pero no pasar, como las aspilleras. Pasar
  trepando queda para cuando exista escalar.~~ y se pasa por ella (PLAN-2026-102, 2026-12-27); la
  aspillera es un adorno aparte que no deja pasar. Hay ventanas en las casas que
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
  Con el PLAN-2026-077, solo vigila quien tiene una razón (3.5 quater): en
  la calle, sin razón, el grupo entra como cualquiera que pasa.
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
- Pisos y techos en las casas de las calles~~, saltos, escalada y ventanas.
  El palacio tiene pisos, pero se entra solo por sus puertas y su
  alcantarilla~~. Saltos, escalada y ventanas ya existen; el palacio se
  entra también por sus ventanas (PLAN-2026-102, 2026-12-27).

## 7. Decisiones a revisar

Tomadas para poder avanzar; el usuario puede cambiarlas:

- Un sirviente está presente **la mitad de las veces**.
- Las formas de los terrenos (sección 4.1).
- Los valores por hora de cada receta (3.5 quinquies) se ajustan
  probando.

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
- **Más fichas, combate más lento.** La gente de la calle suma fichas, y el
  pulso del combate ya es lento (pendiente de revisar). Por eso son pocos y
  son los primeros que se descartan.
- **Un barrio nuevo más grande, combate más lento.** El barrio nuevo pasa a
  tener casi el doble de tierra (PLAN-2026-075, tercera vuelta): cuesta más
  simular cada pulso, y el grupo camina más de la entrada a la plaza. Si se
  nota, se achican las manzanas o el alto de la tierra.
