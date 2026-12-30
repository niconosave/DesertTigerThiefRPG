# La preparación antes del combate

Estado: **en discusión** (2026-12-27). Propuesta en §4–§6, corregida en §8 a §12;
lo que queda abierto, en §9. Quién propone, el espía y el vigía: propuesta en
§27 (2026-12-29).

## 1. Lo que dijo el usuario

- Es una viñeta al principio del combate.
- El escenario ya está generado, pero antes de mostrárselo al jugador aparece
  esta viñeta.
- En ella el jugador ve cómo los personajes se preparan: eligen el equipo,
  hacen planes para el ataque y tienen sus discusiones.
- El jugador puede tomar decisiones en ese momento.

Lo dicho antes (2026-12-24 y 2026-12-26), en el
[diseño de caminos, §12.1](caminos-de-infiltracion.md#121-la-reunión-antes-del-combate):
el grupo mira por dónde entrar, discute qué camino es más peligroso o mejor, le
pregunta al jugador y recién ahí empieza. «Para cuando ellos empiecen va a
tener sentido de que conozcan cierta información del lugar.»

## 2. Lo que ya existe y se toca con esto

Solo como punto de partida; falta decidir qué queda, qué cambia y qué
desaparece.

- Lo que el grupo sabe al empezar: el recinto, las calles principales y los
  caminos que conoce, cada uno con su palabra (diseño de caminos, §12.1).
- La elección de camino que hoy hace solo el plan es la misma que el jugador
  podría hacer acá (diseño de caminos, §12.1).
- El equipo: hoy cada personaje lleva el de su clase
  ([equipamiento de combate](equipamiento-de-combate.md)).
- Las decisiones del jugador dentro del combate (oportunidades que ofrece el
  plan, como la puerta que no cede).

## 3. Lo que explicó el usuario (2026-12-27)

- Lo que la IA ya usa (el equipo, los caminos, los planes) deja de ser
  invisible: el jugador lo puede analizar en la viñeta y, **cuando exista la
  posibilidad**, elegir. No hace falta que sepa todo desde el principio.
- Si la IA evalúa caminos, el camino que elige el jugador recibe un bono grande
  de valoración, así la IA lo prefiere.
- La viñeta da información del lugar: si hay muchos o pocos guardias, qué
  armamento tienen, cuántas formas de entrar hay.
- Algunos personajes, por sus características o su rol, ya conocen el lugar, o
  son exploradores que lo investigaron antes y juntaron información extra. Esa
  información está en la viñeta **y también cuando empieza el combate**.
- Con eso visto, el jugador decide un plan y el equipamiento.
- Cada clase tiene un equipo por defecto y además **equipo opcional**. El
  jugador puede cambiar piezas (escudos chicos en vez de grandes) o no llevar
  algunas. Se decide **por clase**, no para todos igual.
- Un explorador podría ver que van a entrar por una puerta y proponer llevar
  equipo especial para eso.
- Lo que se ve: una mesa dibujada con el equipo encima (escudos, espadas…) y
  los retratos de los personajes a un costado. Al confirmar, el equipo
  desaparece de la mesa uno por uno y aparece sobre los retratos, como en el
  mapa: el escudo y la lanza arriba del retrato y las flechas detrás del
  personaje.
- Al principio habrá pocas opciones y poco equipo, pero van a crecer: se tiene
  que poder sumar elementos nuevos con facilidad.

## 4. Lo que la IA usa hoy y si se puede elegir

Revisé el código. Esto es todo lo que hoy decide algo antes o al empezar el
combate:

| Qué | Cómo lo decide hoy | ¿Se puede elegir? |
|---|---|---|
| **El plan para entrar** | Si no hay guardias apostados, el grupo **asalta** (entra abiertamente). Si los hay, va escondido. Si vino a atacar a alguien, **embosca** (se acerca sin que lo vean a un lugar desde donde ve al objetivo). Si vino a buscar algo o a alguien, **se infiltra** (llega sin que lo vean). | Sí, entre esos tres. Los otros planes (resistir, ir por el objetivo, salir, retirarse) se deciden dentro del combate. |
| **El camino de infiltración** | Entre los que el grupo conoce: primero los que se pasan en silencio, después los de puerta para derribar; entre esos, el menos vigilado y, entre iguales, el más cercano. Lo elige una vez; si no sale, elige otro. | Sí. |
| **Quién abre una puerta con llave** | El cerrajero más cercano; sin cerrajero, el que mejor derriba. | Se podría, pero no lo propongo para el inicio. |
| **El equipo** | Fijo por clase: arma principal, arma secundaria, escudo, casco y armadura (`clases.ron`). Lo único que el equipo cambia fuera de la pelea es que la maza ayuda a derribar. | Hoy no: hay que agregar el equipo opcional por clase. |
| **Lo que el grupo sabe del lugar** | A qué recinto vino, adónde lleva cada puerta que ve, las calles principales y los caminos de infiltración de los lugares que ve. Los de ladrón, solo con un ladrón. **No sabe nada de los guardias** hasta que los ve. | No se elige: se muestra. La información nueva (guardias, armamento, cuántas entradas) hay que agregarla. |

Sobre el bono del camino: la IA elige el camino ordenando por silencio,
vigilancia y cercanía, no sumando puntos. El equivalente natural del bono
grande *(agregado mío)* es que **el camino del jugador va primero en ese
orden**. Si después no se puede pasar (nadie puede abrir la puerta, lo ven),
la IA vuelve a elegir como siempre. Es la misma idea: la IA lo prefiere, pero
no se traba con él.

## 5. Propuesta: tres clases de cosas en la viñeta

### 5.1. Información

Lo que el grupo sabe del lugar. **Es una sola cosa**: lo que se muestra en la
viñeta es lo mismo con lo que el grupo empieza el combate, como pediste.

- **Lo que se sabe siempre:** lo de hoy (§4).
- **Lo que suma un personaje:** cada pieza de información sale de una
  característica de alguien del grupo. Ejemplos tuyos: «conoce el lugar» o
  «explorador». Así se suman fuentes nuevas sin tocar la viñeta: una
  característica nueva trae su información.
- **Qué información puede haber:** cuántos guardias (en palabras: «pocos»,
  «muchos»), qué armamento tienen, cuántas formas de entrar y cuáles, si hay
  puertas con llave en esos caminos.

### 5.2. Decisiones del plan

- **Cómo entrar:** asaltar, infiltrarse o emboscar, solo los que tienen
  sentido ahí (por ejemplo, emboscar solo si vinieron a atacar a alguien).
- **Por qué camino:** solo los que el grupo conoce.

La IA ya elige todo esto sola. ~~En la viñeta el jugador ve **lo que la IA
eligió** y lo puede cambiar *(agregado mío)*. Si no toca nada, pasa lo de hoy.~~
Corregido en §8.1: el jugador no cambia cualquier cosa; elige entre lo que
proponen los personajes.
Lo que elige queda como una **orden del jugador** que el plan lee cuando
decide, igual que las decisiones de adentro del combate. Así cada plan sigue
decidiendo con su propia lógica.

Cada decisión la ofrece el plan que corresponde, como en el combate. Una
decisión nueva (por ejemplo, quién abre la puerta) es una opción más que
ofrece un plan; la viñeta las muestra todas de la misma forma.

### 5.3. Equipo

- ~~Cada clase tiene, en `clases.ron`, su equipo por defecto (lo de hoy) y,
  **por cada lugar** (arma principal, secundaria, escudo, casco, armadura), una
  lista de **opciones**, que incluye «nada» cuando se pueda dejar.~~ Corregido
  en §8.5: el equipo opcional es limitado.
- El jugador elige **por clase**. Todos los de esa clase llevan lo elegido.
- Una pieza nueva (un arco, una ganzúa, una palanca) es una línea más en
  `equipamiento.ron`, su dibujo y sus reglas. La viñeta la muestra sin
  cambios.
- ~~Lo del explorador que propone equipo especial para una puerta encaja como
  una **sugerencia** que se muestra junto al equipo *(agregado mío)*. No hace
  falta para empezar.~~ Queda para el futuro (§8): hoy no hace falta equipo para
  abrir y hay un solo tipo de cerradura.

### 5.4. Por qué así

Las tres partes son listas que se arman con lo que ya tiene el juego: la
información con las características del grupo, las decisiones con los planes
y el equipo con el contenido. La viñeta solo las dibuja. Por eso crecer es
agregar entradas, no rehacer la viñeta.

## 6. El orden de la viñeta

Propuesta *(agregado mío)*:

1. **La información:** el grupo cuenta lo que sabe del lugar.
2. **El plan:** cómo entrar y por qué camino.
3. **El equipo:** la mesa con lo que hay y los retratos al costado. El jugador
   elige por clase.
4. **El reparto:** el equipo va pasando de la mesa a los retratos, uno por uno.
5. Empieza el combate con lo elegido.

Va en ese orden porque el plan depende de lo que se sabe, y el equipo depende
del plan (por ejemplo, una puerta para derribar pide una maza).

## 7. Preguntas abiertas (respondidas en §8)

1. **¿Cómo ve el jugador los caminos?** Todavía no vio el escenario. Pueden
   aparecer en palabras («por detrás del corral»), en un dibujo chico del lugar
   o en el mapa mismo, que se muestra un momento.
2. **¿La información de un explorador es siempre cierta?** O puede
   equivocarse («pocos guardias» y había muchos).
3. **¿El equipo opcional es ilimitado?** Por ahora sería ilimitado: el grupo
   tiene lo que su clase permite. O, más adelante, lo que el grupo tiene
   guardado.
4. **Las discusiones:** ¿las imaginás como frases de los personajes sobre cada
   decisión (uno propone, otro duda), o como algo más?

## 8. Segunda vuelta (2026-12-27)

Respuestas del usuario:

- **Lo que es sentido común no se da a elegir**: sería meterse demasiado con
  la IA. Los planes que se eligen son del tipo «por la izquierda o por la
  derecha, por adelante o por atrás».
- **Personalidades:** características nuevas, por ejemplo quien prefiere el
  ataque frontal y no quiere infiltrarse, y quien prefiere lo opuesto.
- **La discusión:** en pantalla, los retratos. El **líder** presenta la
  situación y el plan por defecto (el que hoy siempre se usa). Después, según
  las personalidades del grupo, otros proponen otras opciones, y quien no está
  de acuerdo critica. Los diálogos los escribimos nosotros, fijos en el juego, y
  aparecen si están los personajes con esas personalidades. Al final el jugador
  elige entre los planes propuestos.
- **El conocimiento:** por defecto es poco, y un grupo que sabe poco tiene poco
  para discutir. Saben más si alguien conoce el lugar, tiene tratos con los
  involucrados (el objetivo) o es explorador. Se supone que antes de la
  discusión fueron a mirar sin que los vieran. Qué averiguan depende de sus
  características, y cada cosa es **una acción con un chequeo**. Por ahora lo
  averiguado es siempre cierto.
- **El equipo para abrir puertas**, para el futuro. El diseño tiene que dejar
  sumar elementos así.
- **El orden** de §6 queda.
- **Los caminos se explican con diálogos** cortos, escritos pensando en que
  después llevan ilustraciones, como alguien que dibuja arriba de un mapa.
- **El equipo opcional es limitado:** sale de todo el equipo que tienen los
  personajes según su clase.
- **Las discusiones**, por ahora, solo lo de arriba.

### 8.1. Qué se puede elegir sin romper la IA

Revisé el código para cada cosa.

**Asaltar o ir escondido: se puede, con poco riesgo.** Hoy el grupo empieza
asaltando, y si hay guardias apostados pasa a ir escondido: a emboscar si vino
a atacar a alguien, a infiltrarse si vino a llevarse algo. Pero ya hay un caso
en que el grupo asalta **con guardias que todavía no lo vieron**: cuando nadie
desconfía de ellos y lo que buscan no está en un lugar privado. Y en el combate
el grupo ya pasa de ir escondido a asaltar cuando lo descubren. O sea, la IA ya
sabe jugar las dos cosas con los mismos guardias. Elegir una u otra en la
viñeta es fijar con qué empieza, no un estado nuevo.

**Emboscar o infiltrarse: no se elige.** Depende de a qué vinieron (atacar a
alguien o llevarse algo). Es sentido común.

**Por la izquierda o por la derecha: se puede, pero solo yendo escondido.**
Eso, en el juego, son los **caminos de infiltración**: la receta arma varios por
lugar, y el grupo elige uno (§4). Poner primero el elegido es un cambio chico y
la IA no se traba: si no se puede pasar, elige otro como hoy.

**Quién abre la puerta, cómo se forma el grupo, etc.: no se elige.** Es sentido
común, lo decide la IA.

### 8.2. Ambigüedades y cosas que no encajan

**A. Asaltar no tiene «por dónde».** Cuando asaltan, el grupo va por el camino
más corto al objetivo; no usa los caminos de infiltración. Un plan como
«asaltamos por la puerta de atrás» hoy no existe. Se puede agregar (asaltar
entrando por una puerta o un camino elegido), pero es una pieza nueva del
asalto, no algo que ya está. ¿Hace falta para la primera versión, o al principio
el asalto es uno solo y lo de «izquierda o derecha» es solo para ir escondido?

**B. Sin conocimiento casi no hay caminos para elegir.** El grupo conoce un
camino solo si ya vio el lugar donde empieza. Al empezar, solo vio la entrada
del escenario. Así que, sin nadie que conozca el lugar o lo explore, casi
nunca hay caminos para discutir. Encaja con lo que dijiste («un grupo que sabe
poco tiene poco para discutir»), pero conviene confirmarlo: en la mayoría de los
combates de hoy la discusión sería solo «asaltar o ir escondido», y eso solo si
alguien tiene la personalidad que lo propone.

**C. El plan por defecto sale de cosas que el grupo no sabe.** Hoy el grupo va
escondido si **hay** guardias apostados, aunque no los haya visto. Si el líder
presenta ese plan, presenta algo que se decidió con información que el grupo no
tiene. Dos salidas:
  1. Dejarlo así: la IA puede ver lo de adentro cuando conviene (ya lo
     aceptaste para otras cosas), y el líder dice algo general («mejor entrar
     sin que nos vean»).
  2. Que el plan por defecto salga de lo que saben, y entonces sin información
     de los guardias el líder propone siempre lo mismo.

Recomiendo la 1: no cambia nada de la IA de hoy.

**D. La información tiene que servirle también a la IA.** Pediste que lo
averiguado esté en la viñeta y también en el combate. En el código, el grupo
recuerda tres cosas que se pueden llenar de antemano:
  - **los lugares que conoce**: al sumar uno, conoce los caminos que empiezan
    ahí;
  - **los guardias que vio y sus rondas**: la IA ya los usa para elegir por
    dónde pasar sin que la vean;
  - **las puertas y lo que tienen**, por ejemplo si están con llave.

  Lo que la IA no usa: **cuántos guardias hay** y **qué armas tienen**. Eso
  sería solo para el jugador, y es cierto. ¿Te parece bien que algunas cosas
  averiguadas cambien lo que hace la IA y otras solo se muestren?

**E. Los chequeos de averiguar.** Cada cosa es una acción con chequeo. Falta
saber:
  - si el jugador elige qué averiguar, o lo hacen solos según quién va;
  - si fallar solo significa no saber, o puede tener un costo (por ejemplo,
    que los vean y los guardias empiecen alertas).

  Recomiendo, para empezar, que lo hagan solos y que fallar sea solo no saber.

**F. Las personalidades.** Ya hay características que se parecen: «astuto»
(busca oportunidades y sabe ocultar sus intenciones) y «calculador» (sopesa
ventajas y riesgos). Para preferir el ataque frontal no hay ninguna. ¿Hacemos
características nuevas solo para esto, o usamos alguna de las que ya están?

**G. El equipo limitado y la elección por clase chocan.** Si el equipo sale de
lo que trae cada uno según su clase, y en el grupo hay un solo guerrero pesado,
hay un solo escudo grande. Si dos caballeros lo quieren, no alcanza, pero la
elección es por clase. Además falta saber si cualquiera puede usar cualquier
pieza (un ladrón con escudo grande). Opciones:
  1. **Elegir por persona**, con lo que hay en la mesa.
  2. **Elegir por clase**, y si no alcanza, lo recibe el primero, y los demás
     siguen con lo suyo.
  3. **Cada clase con su propio equipo opcional**, sin compartir con otras
     clases: limitado a lo que esa clase sabe usar.

  ¿Cuál se acerca a lo que pensaste?

**H. Los diálogos con ilustraciones después** *(agregado mío)*. Para que
después se pueda dibujar sobre un mapa, cada frase debería saber **de qué
lugar habla**: un camino, una puerta, el recinto. Así, cuando agreguemos la
ilustración, la frase ya dice qué marcar. Hoy solo se mostraría el texto.

**I. En qué momento se elige.** El escenario se genera completo (con su plan
por defecto) y la viñeta va antes del primer pulso. Lo que elige el jugador se
aplica ahí, antes de empezar. No hay que cambiar cómo se genera el escenario.

## 9. Tercera vuelta (2026-12-27)

### 9.1. Los planes: de frente o escondido

- Se presentan **dos planes**: **de frente** (asaltar) y **escondido** (el que
  corresponda: infiltrarse o emboscar). Con eso alcanza la primera versión.
  «Asaltar por un lado elegido» no hace falta.
- **Los caminos (izquierda, derecha, atrás) van después.** Los diálogos se
  escriben para poder sumarlos más tarde. Idea del usuario para entonces: según
  lo que responde el jugador se le presentan caminos, y lo elegido queda como
  **información de contexto** que la IA prefiere al moverse.

**El rodeo que se ve hoy no es el asalto.** Revisé el código. Cuando hay
guardias apostados, el grupo casi nunca asalta: va escondido (infiltrarse o
emboscar). Eso es lo que da los rodeos largos para pasar desapercibido y
pegarse al objetivo. El asalto **ya va derecho sin esconderse**: no busca
rutas sin ser visto ni se cuida de los guardias. Así que «ir de frente, por
honor» es el asalto de hoy elegido desde el principio.

**Gritar para dar la alarma** (idea del usuario, opción para agregar). Yendo de
frente, al acercarse, el grupo grita para que los enemigos tengan tiempo de
formar filas. Encaja como una variante del plan de frente que se ofrece en la
viñeta: «de frente, avisando». Es una pieza nueva chica: al llegar a cierta
distancia, el grupo da la alarma él mismo, con su cartel y su sonido. *(Agregado
mío: la distancia del grito no está definida.)* ¿Entra en la primera versión o
queda para después?

### 9.2. La información: se muestra solo si la consiguieron

Lo que pidió el usuario, y cómo encaja:

- Lo que el líder dice del plan por defecto es general y poco preciso («mejor
  entrar sin que nos vean»), porque sale de algo que el grupo no sabe.
- La información concreta (si hay guardias, cuántos, cómo están armados) solo
  existe si alguien la consiguió. Si la tienen, se muestra; si no, no aparece.

**La relación con el código.** Hoy hay dos cosas separadas:

1. **Lo que hay de verdad** en el escenario: los guardias, dónde están, sus
   rondas, sus armas. La IA del grupo lo usa solo para decidir el plan de
   entrada (§8.2, C).
2. **Lo que el grupo sabe**: lo que ya vio. Con eso se mueve en el combate.

Espiar es **pasar cosas de la 1 a la 2 antes de empezar**, como si ya las
hubieran visto. La viñeta muestra solo lo que está en la 2. Lo que no
consiguieron sigue en la 1: existe pero no lo saben.

**Qué se puede averiguar, y a quién le sirve** (respuesta al punto 2). Lo
marcado con «IA» cambia lo que hace el grupo en el combate. Lo demás es solo
para el jugador, y es cierto:

| Información | Le sirve a | Cómo se dice |
|---|---|---|
| Si hay guardias y cuántos | jugador | «Hay pocos guardias», «hay muchos» |
| Cómo están armados y protegidos | jugador | «Llevan lanzas y escudos grandes», «armadura pesada» |
| Dónde están los guardias fijos y por dónde hacen la ronda | IA y jugador | La IA ya los usa para pasar sin que la vean |
| Cuántas formas de entrar hay | IA y jugador | Conocer el lugar donde empieza un camino lo vuelve conocido |
| Si una puerta está con llave | IA y jugador | La IA ya lo usa al elegir camino y quién abre |

Con la información de los guardias, el jugador puede ir preparado con su
equipo, o decidir que son demasiados.

### 9.3. Espiar: la acción

- Lo hace **solo el más hábil** del grupo, sin preguntarle al jugador.
- Hay que armar la acción **espiar** (en inglés, *scout*): escabullirse hasta
  donde se ve al enemigo sin que lo vean.
- **Un chequeo por cada información** de la tabla. Si sale bien, la
  consiguen; si sale mal, no. Fallar no tiene otro costo.
- Falta definir *(agregado mío, para decidir)*:
  - qué característica hace a alguien hábil para espiar: hoy ninguna. Hay
    «ladrón» (que ya da los caminos de ladrón) y «montaraz», pero ninguna de
    explorador;
  - si el chequeo es igual para todas las informaciones o algunas son más
    difíciles (por ejemplo, contar los guardias más fácil que ver sus
    rondas).
- **Conocer el lugar** o **tener tratos con el objetivo** son otras fuentes,
  que dan información sin espiar. No están definidas todavía.

### 9.4. Las ilustraciones

Son un poco del mapa mostrado de forma simple. Cada frase guarda de qué lugar
habla (§8.2, H) para mostrar ese pedazo.

### 9.5. Cuándo pasa

Confirmado: primero se genera el escenario con su receta, después la viñeta, y
al terminar la viñeta se aplica lo elegido. Recién ahí se muestra el escenario
con las fichas.

### 9.6. Las personalidades

- Se usan las características que ya existen, y se agregan nuevas donde haga
  falta.
- **No todo es personalidad.** Un guerrero puede querer ir de frente por honor,
  sea agresivo o no. Las frases se activan por **características** en general
  (clase, rasgos de personalidad, oficio), y hay que cuidar que sean
  coherentes con el personaje que las dice.

### 9.7. El equipo: cada uno con lo suyo

- **No se comparte.** Cada uno decide si lleva o no lo que ya es suyo. El
  jugador elige por clase.
- Por eso tampoco pasa que alguien termine con algo ajeno a su clase, aunque
  cualquiera podría usar cualquier pieza.
- Lo que más importa decidir, cuando existan esas reglas:
  - **armadura pesada**: no se va a poder nadar;
  - **lanza**: no se va a poder trepar;
  - **escudo mediano o grande**: no se va a poder trepar;
  - muchas de esas piezas también van a molestar para saltar.
- Esas reglas no existen todavía (están en mejoras futuras: «acotar las
  trepadas» y «la lentitud del equipo pesado»). El código tiene que quedar listo
  para sumarlas fácil. Propuesta *(agregado mío)*: que cada pieza diga en el
  contenido qué impide (nadar, trepar, saltar), y las reglas lo lean de ahí. Una
  pieza nueva, o una regla nueva, es una línea en el contenido.

## 10. Cuarta vuelta: rehacer la base (2026-12-27)

El usuario pidió tomarse más tiempo: varias piezas quedaron forzadas. Lo que
pidió:

- **Lo que se le presenta al jugador es un rol, no un detalle de la IA.** Si se
  siente un bárbaro, que su grupo se lance abiertamente; si se siente un ladrón
  furtivo, que vaya escondido. Las opciones se diseñan juntas, y conviene que
  lo que se ve sea **fiel al código**, aunque haga falta cambiar un poco el
  código. «Izquierda o derecha» no hace tanta diferencia.
- **Espiar es descubrir, igual que caminando.** Si el espía hace bien su
  chequeo, esas cosas quedan descubiertas, como cuando el grupo camina y las
  ve.
- **Algo simple, de batidor**, no de espionaje.
- **Sabor distinto según el oficio:**
  - **el guerrero que sabe explorar:** sabe poner vigías y acercarse sin que lo
    vean. Puede llevar al grupo hasta el enemigo sin dar la alarma, si el grupo
    no es muy grande;
  - **el ladrón**, más hábil en la ciudad: ojo para los guardias, las puertas,
    por dónde meterse en una casa o un palacio, cómo se reparten las
    habitaciones y qué horarios son buenos. Podría proponer la hora del ataque;
  - **el bandido**, más hábil en el campo;
  - y cosas que deduce cualquiera acostumbrado a pelear (por ejemplo, que para
    entrar a un palacio conviene saltar una pared antes que la puerta), y que
    alguien sin ese oficio no elegiría.
- **La alarma al empezar.** Hoy los defensores nunca saben al principio que
  viene alguien, y eso no es realista. Lo normal, en el campo, es que estén
  alertas desde el principio: un extraño que se acerca, y más si es un
  bandido, despierta sospechas. Solo no lo están si están muy distraídos, si no
  tienen experiencia en la guerra, o si los atacantes son muy hábiles para
  acercarse (y no son demasiados). En la ciudad es distinto.
- **Las discusiones:** el batidor, el ladrón y el bandido saben de esto, pero
  distinto, y se critican entre ellos. Para que no se repita siempre lo mismo,
  cada frase pide **una clase (u oficio) y además una personalidad**: así sale
  de vez en cuando.
- **Pocas características.** Una característica tiene que ser una capacidad
  que sirve en muchas situaciones (como «fuerte»), no una llave para una sola
  puerta. Reusar las que hay, o renombrar una para que sea la síntesis.
- Todo esto (características, oficios, acciones) tiene que servir también en
  otras partes del juego, por ejemplo al viajar por el mapa.
- **Los planes**: que el jugador se haga una idea de dónde se mete y decida cómo
  encarar.
- **El equipo**: por un lado es dramatización (se ve de qué es capaz cada
  clase); por otro, el jugador se adapta: ligeros para ser acrobáticos si se
  infiltran, mazas si esperan armaduras pesadas.

### 10.1. La palabra

En castellano, *scout* es **batidor** (el que se adelanta a reconocer el
terreno) o **explorador**. Lo que hace es **reconocer** o **hacer un
reconocimiento**. *(Agregado mío:)* en la frontera medieval de Castilla, el
**adalid** era el guía que llevaba a una partida por tierra enemiga sin que la
vieran; es justo la segunda habilidad (llevar al grupo hasta el enemigo).

El juego ya usa «**explorador**» al viajar: da la ruta rápida (`viajar/
propuestas.rs`). Propongo que esa sea la característica del batidor, con las
dos cosas: reconocer y guiar. Así sirve en el viaje y en el combate.

### 10.2. Lo que ya existe y puede servir

| Característica | Dónde se usa hoy | Podría servir para |
|---|---|---|
| Ladrón (clase) | Conoce los caminos de ladrón | Reconocer en la ciudad: guardias, puertas, entradas, horarios |
| Cerrajero | Forzar cerraduras | Ver qué cerradura tiene una puerta (cuando haya varias) |
| Explorador | Ruta rápida al viajar (aunque todavía no está escrita en las características) | Reconocer en el campo y guiar al grupo sin ser visto |
| Montaraz | Rutas por la montaña al viajar | ¿Juntarla con explorador? |
| Rastreador | Ninguna regla todavía | ¿Juntarla con explorador? |
| Cazador | Ninguna regla en el combate | Acercarse sin ser visto en el campo |
| Guerrero | Rasgo de quien sabe pelear | Lo que deduce cualquiera acostumbrado a pelear; ir de frente por honor |
| Disciplinado | Los guardias que no se distraen | Defensores difíciles de sorprender |
| Estratega | El jefe del campamento hace cavar un foso | Defensores que ponen vigías alrededor |
| Astuto, calculador, orgulloso, severo | Solo descripción | Personalidades para las frases |

El bandido: hoy Rashak es «ladrón» y «cerrajero». ¿«Bandido» es una
combinación (ladrón y explorador) o una característica propia?

### 10.3. Cómo encaja: una sola idea, «lo que saben»

Esto resuelve lo forzado de §9.2:

1. **Reconocer = descubrir.** El espía, con su chequeo, descubre cosas igual
   que si el grupo hubiera caminado y las hubiera visto: lugares (y los caminos
   que empiezan ahí), guardias (dónde están, sus rondas, cómo están armados),
   puertas (si tienen llave). Todo eso ya existe en el código: es lo que el
   grupo recuerda.
2. **La viñeta cuenta lo que saben.** No hay una lista aparte: el líder y los
   demás hablan de lo que está descubierto. «Vi cinco guardias con escudos
   grandes» sale de los guardias descubiertos. Si el chequeo falló, no hay qué
   contar.
3. **El combate empieza con eso.** La IA usa lo descubierto como siempre. Lo
   que la IA no usa (cuántos y cómo armados) le sirve al jugador para elegir
   el equipo.

Es fiel al código, y no hace falta nada nuevo salvo la acción de reconocer.

### 10.4. La alarma al empezar

Es un cambio de los escenarios, no solo de la viñeta. Propuesta para
discutir:

- **En la ciudad**: como hoy, empiezan tranquilos.
- **En el campo**: empiezan **alertas**, salvo que el grupo llegue sin que lo
  vean. Eso es un chequeo del **guía** (el mejor explorador), contra los
  defensores: más difícil si el grupo es grande, si los defensores son
  disciplinados o si su jefe es estratega (pone vigías); más fácil si están
  distraídos o no saben de guerra.
- **Ir de frente avisando** (§9.1) encaja acá: el grupo elige no esconderse y
  los defensores forman filas.

### 10.5. Los planes como rol

Propuesta: las opciones son pocas, cada una un rol, y cada una es un plan real
del código:

| Lo que ve el jugador | En el código |
|---|---|
| **De frente**: nos lanzamos al ataque | Asaltar |
| **De frente, avisando**: que formen filas | Asaltar, dando la alarma al acercarse |
| **Escondidos**: nos metemos sin que nos vean | Infiltrarse o emboscar, según a qué vinieron |

Más adelante: la hora (§10.6) y los caminos.

### 10.6. La hora del ataque

Idea del usuario: el ladrón propone una hora mejor en vez de la de siempre.
Esto choca con el orden de §9.5: la hora cambia el escenario (quién duerme,
qué puertas tienen llave), y el escenario se genera **antes** de la viñeta.
Opciones:

1. Si se elige otra hora, se vuelve a generar el escenario con esa hora
   (mismo lugar y gente) antes de seguir.
2. La hora se elige antes, en otra parte del juego, y la viñeta solo la
   comenta.

Hay que decidir. Ya figura en mejoras futuras («elegir la hora»).

### 10.7. Lo que está establecido

- El orden de la viñeta (§6) y en qué momento se aplica lo elegido (§9.5).
- Los planes como rol, fieles al código: de frente o escondidos (§10.5).
- Reconocer es descubrir, y la viñeta cuenta lo descubierto (§10.3).
- El reconocimiento lo hace el más hábil, solo, con un chequeo por cosa; si
  falla, no la sabe.
- El equipo: cada uno con lo suyo, elegido por clase (§9.7).
- Las frases: fijas, escritas por nosotros, cada una pide oficio y
  personalidad.
- Pocas características, que sirvan en muchas situaciones.

### 10.8. Lo que falta organizar

1. **Las características** del batidor, el ladrón y el bandido: cuáles se
   reusan, cuáles se juntan, cuáles se renombran (§10.2).
2. **Qué descubre cada oficio** al reconocer (qué cosas, con qué chequeo).
3. **La alarma al empezar** en el campo (§10.4).
4. **La hora** (§10.6).
5. **Las frases**: qué situaciones tienen frases, y con qué oficio y
   personalidad.

## 11. Quinta vuelta (2026-12-27)

### 11.1. Respuestas del usuario

- **El nombre.** «Explorador» le suena a quien viaja a tierras nuevas y dibuja
  el mapa. Lo que tiene en mente es el guerrero que se adelanta al ejército, a
  caballo y con equipo liviano, a ver cuánto ve del enemigo; los de los dos
  bandos se cruzan y pelean para que el otro no sepa dónde están. «Hostigador»
  no sirve: solo dice que tiran dardos. «Batidor» le suena español, pero se
  puede usar. Está indeciso y abierto a argumentos.
- **Los planes como rol, reinterpretados:**
  - **Asaltar**: no dar vueltas ni hacer planes; ir por el camino más rápido y
    pegarle a quien se cruce. Sin cuidado de avisar, y sin consideración por el
    otro: no importa si es honorable.
  - **De frente, avisando**: una redada a caballo, a la carga, pasando por
    arriba de lo que se cruce.
  - **Escondidos, como ladrón**: pasar desapercibido, entrar y salir sin ser
    descubierto.
  - **Escondidos, como asesino**: esconderse para hacer daño desde las sombras;
    al guardia despistado lo matan ahí mismo, y no se van hasta hacer un
    desastre. El usuario nota que se parecen a infiltrarse y emboscar.
  - Más adelante, otros: hacerse pasar por otros y, adentro, hacer estragos.
    Quizás con planes nuevos.
- **La alarma**: el espía hace un chequeo; si sale bien, encontró cómo meter al
  grupo sin que lo vean, y eso se le ofrece al jugador como opción. Si falla,
  no. Acercarse solo a espiar es una cosa; meter a un grupo de guerreros, otra.
  Si no, el combate empieza con los enemigos ya alertas.
- **Quien cuenta lo averiguado es el que reconoció.**
- **Juntar montaraz y rastreador en una sola**: sí.
- **La hora**: volver a generar el mismo escenario, con la misma semilla y otra
  hora. Ejemplo: el espía vuelve, cuenta que son muchos y bien armados; el
  jugador se asusta; el espía propone otra hora; el jugador acepta. Se genera
  de nuevo, el espía vuelve a reconocer y cuenta de nuevo. Esta vez no se
  ofrece otra hora: van o se retiran. Ahora sabe que esos guardias peligrosos
  duermen, pero no sabe todo, y hay lugar para el miedo.
- **Las frases**: el usuario arma los conceptos y la lógica; yo escribo cada
  frase.
- **Las clases:**
  - **Bandido** (clase nueva): del campo, a caballo, poca armadura, espada,
    escudo y casco. El bárbaro de las razias.
  - **Ladrón**: de la ciudad. Amenaza con cuchillo en un callejón, roba
    bolsillos, se mete en las casas de los ricos.
  - **Explorador no es una clase**: es un interés. El que vive en el monte o el
    bosque con su tribu, en carpas, caza, tiene arco y flechas, no usa casco ni
    armadura, y guía caravanas porque conoce el terreno. Eso sería una clase
    aparte, quizás **salvaje**; dentro de la tribu, unos son más guerreros y
    otros más exploradores.

### 11.2. Sobre los nombres

Argumentos *(agregados míos)*:

- **Para la clase del monte: «montaraz».** Es la palabra castellana para quien
  anda y vive en los montes, y es menos despectiva que «salvaje». Ya existe
  como característica (rutas por la montaña al viajar). Si la volvemos clase,
  esas rutas salen de la clase, y la característica desaparece.
- **Para la habilidad de reconocer: «baqueano».** Es bien latinoamericano: el
  que conoce el terreno, sus caminos y atajos, y guía. Es lo del montaraz que
  guía caravanas, y no confunde con el que dibuja mapas. Contra: no dice nada
  de la guerra.
- **Para el guerrero que se adelanta: «batidor».** Es el término militar
  exacto: el que va delante batiendo el campo para reconocerlo. En la Edad
  Media se decía también **corredores**. Contra: suena español.
- **«Adalid»** era el guía de las partidas que entraban en tierra enemiga. Hoy
  se entiende como «líder», así que confunde.

Recomiendo: **montaraz** para la clase, y **una sola característica** para
reconocer y guiar sin ser visto. Para ella, «batidor» si queremos el sabor de
guerra, o «baqueano» si queremos el sabor del terreno. El resto del sabor lo
dan las clases (§11.4).

### 11.3. Los planes como rol: cómo encaja en el código

| Rol | En el código hoy | Qué falta |
|---|---|---|
| **Asaltar**: al primero que se cruce | Asaltar | Nada |
| **A la carga, avisando** | Asaltar | El grito que da la alarma (y la carga a caballo, cuando haya caballos) |
| **Como ladrón**: entrar y salir sin ser visto | Infiltrarse | Nada |
| **Como asesino**: daño desde las sombras | Emboscar se parece: se acerca escondido a un lugar desde donde ve al objetivo y desde ahí se escabulle o carga | Emboscar hoy va por **el** objetivo. «Matar al guardia despistado al paso» y «no irse hasta hacer un desastre» no existen |

**Un problema:** hoy infiltrarse o emboscar no se elige: sale de a qué vinieron
(llevarse algo o atacar a alguien). Si el jugador elige «como asesino» para
llevarse un botín, hay que ver qué significa: ¿matan al paso y después se
llevan el botín? Recomiendo, para la primera versión, ofrecer **solo el
escondido que corresponde** a la misión, con el nombre del rol que le
corresponde, y dejar el otro para cuando hagamos esas piezas.

### 11.4. La hora: tiene sentido, con dos cuidados

La idea funciona, y el orden es bueno: la segunda vez no hay otra hora, así
que la decisión pesa. Dos cosas a tener en cuenta:

1. ~~**La misma semilla no garantiza el mismo lugar.**~~ Corregido en §12.4: el
   lugar sale igual; solo puede cambiar dónde se pone la gente. Al cambiar la hora cambia
   quién duerme y qué puertas tienen llave. Si eso hace que el azar se use
   distinto durante la generación, después puede cambiar también dónde se pone
   la gente. Hay que asegurar que el lugar y la gente salgan iguales y que solo
   cambie lo que depende de la hora. Es trabajo del código, y se puede probar.
2. **El segundo reconocimiento puede salir peor que el primero.** El espía tira
   de nuevo y puede no ver lo que ya había visto. Propuesta: lo que no depende
   de la hora (los lugares, los caminos, cómo están armados) **se conserva** del
   primer reconocimiento; se tira de nuevo solo lo que cambia con la hora
   (quién está despierto, dónde, las rondas, las puertas con llave).

### 11.5. La alarma al empezar: qué falta

Lo que hay que organizar es poco:

- **Dónde rige**: «en el campo» hay que traducirlo a los escenarios que hay
  (campamento, fuerte, descampado sí; palacio y gran puerto, en la ciudad, no).
- **Cómo empiezan alertas**: el código ya sabe empezar con la alarma dada (lo
  usan los combates de prueba). Es reusar eso.

Lo demás ya está dicho.

### 11.6. Propuesta: el espía

**Quién.** Uno solo, elegido solo: el de **mejor bono** para el lugar. El bono
sale de:

- **la clase, según el terreno**: el ladrón, en la ciudad; el bandido y el
  montaraz, en el campo;
- ~~**la característica de reconocer** (batidor o baqueano), en cualquier lado.~~
  Descartada en §12.1: no hay característica de reconocer; lo dan los oficios.

Entre iguales, el líder elige *(agregado mío: el primero del grupo)*. Si nadie
tiene bono, igual va uno, con menos chances. Así un grupo sin espía sabe poco,
como pediste.

**Qué averigua.** Cada cosa es un chequeo. Si sale bien, se descubre como si la
hubieran visto. Para el sabor de cada oficio, algunas cosas solo las intenta
quien tiene el oficio:

| Qué | Quién lo intenta | Qué se descubre |
|---|---|---|
| Los guardias: cuántos y cómo están armados | cualquiera | Los guardias que se ven desde afuera |
| Por dónde hacen la ronda | cualquiera | Las rondas de esos guardias |
| Las formas de entrar | cualquiera | Los lugares donde empiezan los caminos de aventurero |
| Las entradas de ladrón | ladrón | Los caminos de ladrón ~~(hoy ya los conoce si va un ladrón)~~ (con un chequeo, §21.5) |
| Las puertas con llave | ladrón | Si las puertas de esos caminos tienen llave |
| Una hora mejor | ~~ladrón~~ el espía (§21.6) | Propone otra hora (§11.4) |
| Cómo meter al grupo sin que lo vean | bandido, montaraz o quien tenga la característica de reconocer, en el campo | La opción de empezar sin alarma (§11.5) |

**Cuándo.** Al empezar la viñeta, antes de que hablen. Después el espía cuenta
lo que vio.

**Fuera de la viñeta** *(agregado mío)*: la misma acción podría servir al viajar
(por ejemplo, ver si hay alguien en el camino), por eso conviene armarla como
una acción del juego, no solo de la viñeta.

**Para decidir:**

1. ¿La tabla de qué averigua cada oficio va bien? ¿Falta o sobra algo?
2. ¿La dificultad es la misma para todo, o algunas cosas son más difíciles
   (por ejemplo, las rondas más que contar guardias)?
3. ¿El tamaño del grupo pesa solo en «meter al grupo», o también en otras?

## 12. Sexta vuelta (2026-12-28)

### 12.1. Las clases y el explorador

Decisión del usuario:

- La clase es como un oficio, y un oficio trae también **cómo se equipa**. El
  que se adelanta al ejército lleva poca carga y jabalinas; si lo pasan a
  legionario, le dan escudo pesado.
- **Dos clases nuevas:**
  - **Hostigador**: guerrero ligero que se adelanta al ejército.
  - **Bandido**: del campo, a caballo, poca armadura, espada, escudo y casco.
- **Explorador no es clase**: no trae equipo propio. Es quien viaja mucho por
  tierras salvajes y sabe sobrevivir y orientarse. Es una **característica**,
  que se suma a cualquier clase. Junta montaraz y rastreador (§11.1).
- **No hay una «característica de reconocer».** Reconocer es una habilidad que
  ya traen los oficios, cada uno a su manera: ladrón, bandido y hostigador la
  tienen, como varios oficios de una obra saben construir, cada uno con lo
  suyo.
- El explorador sirve más para viajar que para espiar: ayuda poco al
  reconocer. Bandido y hostigador rinden igual.

La clase del monte (el «salvaje» de §11.1) queda sin decidir *(agregado mío:
no se habló más de ella)*.

**Para decidir:** el hostigador va con jabalinas, y las armas a distancia van
después de la viñeta. Mientras tanto, ¿con qué equipo va? *(Propuesta mía:
espada, escudo chico y sin armadura; las jabalinas se suman cuando existan.)*

### 12.2. Los planes como rol

- **Asaltar**: como hoy.
- **A la carga**: empieza con el enemigo ya **alerta**. No se cuidaron de que
  los vieran venir. No hace falta el grito: es empezar con la alarma dada.
- **Como ladrón**: infiltrarse.
- **Como asesino**: emboscar.
- **Se ofrecen solo las opciones que tienen sentido**: si vinieron a robar un
  botín, no se ofrece ir como asesino.

### 12.3. Campo o ciudad

Como antes: si el lugar tiene la característica de civilizado, es ciudad; si
no, es campo.

### 12.4. La hora y la semilla

Revisé el código. **La forma del lugar no depende de la hora**: el plano sale
de la semilla, y la hora se usa después. Lo que cambia con la hora:

- **cuánta gente está**: el azar se sortea igual, para no moverlo, y se suman
  solo los que están a esa hora;
- **quién duerme**;
- **qué puertas tienen llave**.

Lo que **puede** cambiar es **dónde se pone la gente**: si a otra hora hay
menos, el azar que sobra cae distinto al ubicar a los que siguen. Se puede
arreglar con un azar aparte para cada uno, como ya se hizo con los adornos. La
idea del usuario (§11.1) funciona.

### 12.5. El reconocimiento

**Quién y con qué bono:**

- **Ladrón, bandido y hostigador** tienen bono. *(Propuesta mía, de lo dicho:
  el ladrón, más en la ciudad; el bandido y el hostigador, más en el campo.)*
- **El explorador** suma poco.
- **Los demás**: chequeo difícil. Casi nunca averiguan nada; el grupo llega como
  hoy.

**Lo que pesa:** el tamaño del grupo, y sobre todo el **equipo pesado que hace
ruido al caminar**, más que nada las armaduras.

**Empezar sin alarma:**

- **En la ciudad** es muy fácil: ~~solo falla con un 1 en el dado. Con un 1,
  los guardias ya están alertas desde el principio.~~ siempre sale bien (§26.2).
- **En el campo** lo normal es que estén alertas, salvo que alguien encuentre
  cómo meter al grupo sin que lo vean (§11.1).

**Lo que averigua el bandido y el hostigador.** Al usuario le falta qué hacen
ellos: tendrían ideas de cómo asaltar una fortaleza o un campamento, como los
comandos que se meten en la base enemiga, o como en una guarida de montaña.
Propuesta *(agregado mío, para discutir)*, con cosas que el código ya tiene o
casi:

| Qué | Quién | Qué se descubre |
|---|---|---|
| Por dónde se entra sin pasar por la puerta | bandido, hostigador | Los caminos de aventurero del campamento y el fuerte: cruzar el foso, subir la barranca, trepar el muro |
| Dónde está el jefe o lo que buscan | bandido, hostigador | El lugar del objetivo (la tienda del jefe, la torre) |
| Dónde miran los vigías | bandido, hostigador | Los guardias fijos de afuera y hacia dónde miran |
| Cómo meter al grupo sin que lo vean | bandido, hostigador; explorador, con menos bono | Empezar sin alarma en el campo |

Y lo del ladrón queda como en §11.6: entradas de ladrón, puertas con llave y
una hora mejor.

### 12.6. Respuestas (2026-12-28)

- La tabla de §12.5 sirve, pero **no es del bandido y el hostigador**: es lo que
  se averigua **cuando se ataca un lugar del campo**. La del ladrón (§11.6), la
  de la ciudad.
- El ladrón rinde más en la ciudad; el bandido y el hostigador, en el campo.
- **Equipo de las clases nuevas**: hostigador y bandido, espada, escudo chico y
  coraza. *(Agregado mío: al bandido el usuario le había puesto casco en §11.1;
  falta confirmar si lo lleva.)* Más adelante, armas y armaduras propias para
  las dos (anotado en mejoras futuras).

## 13. Los planes como rol: buscar los que faltan

El plan se elige **después** de que el espía cuenta lo que vio. Con eso, el
jugador decide cómo encarar. El objetivo: si el jugador quiere jugar un rol
(el ladrón sigiloso, el bárbaro), el juego le da las herramientas para
hacerlo. Para eso hay que entender qué son esos roles, mirando películas,
novelas, poemas épicos.

### 13.1. Lo que ya está

| Rol | La escena típica | En el juego |
|---|---|---|
| **El bárbaro** | Entran rompiendo, al primero que se cruza | Asaltar |
| **La razia** | La carga a caballo, avisada, pasando por arriba | Asaltar con el enemigo alerta |
| **El ladrón** | Entrar y salir sin que nadie se entere | Infiltrarse |
| **El asesino** | La muerte que sale de las sombras | Emboscar |

### 13.2. Roles que se podrían sumar

Propuestas mías, para discutir. Para cada una, qué pide del juego y qué hay
hoy.

**Con piezas que ya existen o casi:**

1. **La distracción.** Unos hacen ruido o fingen un ataque por la puerta
   principal y, mientras los guardias van para allá, los otros entran por
   atrás. Es la escena clásica de los golpes en equipo. *Hoy*: los guardias ya
   van a investigar los ruidos. *Falta*: partir al grupo en dos, con un plan
   para cada parte.
2. **El que entra solo.** El ladrón se mete solo y los demás esperan afuera,
   listos para cubrir la huida. *Hoy*: está propuesto como «mandar a uno a
   colarse». *Falta*: el plan de la parte que espera.
3. **Atraerlos a la trampa.** Unos provocan a los defensores y huyen hacia un
   paso angosto, donde el resto espera formado. Es la escena de los pocos
   contra muchos en un desfiladero. *Hoy*: existe «resistir» (hacerse fuertes
   en un lugar fácil de defender). *Falta*: la provocación, y que los
   defensores salgan a perseguir. Esto último ya está en la deuda («los
   defensores no salen a buscar al grupo»).
4. **El golpe de noche.** Atacar mientras duermen. *Hoy*: la hora ya cambia
   quién duerme, y el ladrón puede proponer otra hora (§11.4). Más que un plan,
   es una condición que se suma a cualquiera de los otros.

**Con piezas nuevas:**

5. **El disfraz.** Pasar por otros (mercaderes, músicos, guardias, un
   prisionero que traen) y, una vez adentro, actuar. Es el caballo de Troya.
   *Hoy*: los guardias ya distinguen si **desconfían** del grupo o no, y si no
   desconfían, el grupo puede caminar a la vista. *Falta*: el disfraz como
   decisión, y qué lo delata.
6. **El soborno o el hombre de adentro.** Alguien de adentro deja una puerta
   abierta o mira para otro lado. *Falta*: casi todo; tocaría las relaciones con
   la gente del lugar.
7. **El desafío.** El campeón del grupo desafía al jefe a un duelo, delante de
   todos. Es la escena de los poemas épicos. *Falta*: el duelo y que los
   defensores lo respeten (o no).
8. **El incendio.** Prender fuego y atacar en la confusión. *Falta*: el fuego,
   que es un sistema grande.
9. **Soltar a los cautivos.** Liberar a los prisioneros o esclavos para que se
   rebelen y hagan el caos. *Falta*: que los liberados actúen por su cuenta.

### 13.3. Cómo encaja en la viñeta

Cada rol se ofrece solo si tiene sentido (la misión, lo que saben, quién va).
Por ejemplo: la distracción, solo si conocen al menos dos entradas; el que
entra solo, solo con un ladrón; la trampa, solo si conocen un paso angosto. Así
lo que averiguó el espía abre o cierra planes, y la información importa.

### 13.4. Respuestas (2026-12-28)

- **Los cuatro de §13.1 son los de la primera versión.** Clasificarlos así le da
  una **emoción** a la situación: con los diálogos, el jugador se hace una idea
  del tono, como en una película.
- **Los de §13.2 quedan para después** (anotados en mejoras futuras): casi todos
  piden desarrollo.
- **Elegir el camino.** Si elige infiltrarse, que pueda elegir por dónde: subir
  por una pared, entrar por la alcantarilla. Quizás también en la carga y otros.
- **Monstruos.** Variantes si atacan a un monstruo: la cueva de un trol, de un
  dragón.

### 13.5. Elegir el camino: cuánto se puede

**Yendo escondido (ladrón o asesino): se puede, y es de lo más fiel al
código.** Los caminos de infiltración ya existen, armados por cada receta, y
cada uno ya tiene nombre y una palabra de cuánto se vigila (diseño de caminos,
§10). Por ejemplo, en el palacio: «la ventana de los aposentos, poco vigilada»
o «la alcantarilla, casi nunca vigilada». Eso es casi el diálogo: «Podemos
trepar a la ventana de los aposentos; la miran poco». Y cada camino es un lugar
del mapa, así que la ilustración sabe qué marcar (§9.4).

- Se ofrecen **solo los que el grupo conoce**: los que vio el espía, o los de
  ladrón si va un ladrón. Un grupo que no reconoció nada tiene poco que elegir,
  como quería el usuario.
- Lo elegido **va primero** cuando la IA elige camino (§4). Si no sale, la IA
  elige otro, como hoy.
- Lo que propone cada personaje puede salir de su oficio: el ladrón, la
  alcantarilla; el hostigador, trepar el muro.

**En la carga o el asalto: se puede, con una pieza nueva.** Hoy el asalto va por
el camino más corto y no usa caminos. Para que el jugador elija «cargamos por
la puerta de atrás», el asalto tendría que ir primero hasta esa entrada y
después seguir como siempre. Es una pieza chica del asalto, y las entradas ya
las conoce el grupo (las puertas del recinto). Propongo dejarla para una
segunda versión.

### 13.6. Monstruos: cuánto se puede

Casi todo es nuevo: hoy no hay monstruos que peleen (solo la característica
«ogro»), ni una receta de cueva, ni el comportamiento de una bestia. Pero **los
cuatro roles sirven igual**, con otra emoción:

| Rol | Contra un monstruo |
|---|---|
| El bárbaro | Entrar a la cueva y pelearle |
| La razia | Desafiarlo a gritos para que salga |
| El ladrón | Robarle el tesoro sin despertarlo |
| El asesino | Esperarlo escondidos y caerle encima |

O sea: la viñeta no necesita nada distinto. Cuando existan los monstruos y su
cueva, alcanza con sus frases y sus caminos. Ideas propias de monstruos, para
más adelante *(agregado mío)*: sacarlo con humo, atraerlo con un cebo, entrar
mientras duerme.

### 13.7. La forma general

Todo lo que elige el jugador en la viñeta es lo mismo: **una opción que ofrece
un plan, si tiene sentido con lo que saben**. El rol, el camino, la hora.
Sumar una opción nueva (la entrada del asalto, el humo para el monstruo) es
sumar una opción a un plan, con sus frases. La viñeta no cambia.

## 14. El alcance de la primera versión (2026-12-28)

Decisión del usuario:

- **Los cuatro roles** de §13.1, y nada más.
- **Yendo escondido** (ladrón o asesino), el jugador puede elegir entre muchas
  opciones: los caminos que conocen (§13.5).
- **Asaltar y la carga no ofrecen nada que no exista**: ni la entrada elegida,
  ni piezas nuevas.
- **Monstruos**: la diferencia es el encuadre de la escena, no la acción. Queda
  como idea (mejoras futuras).

Dónde va el esfuerzo:

1. **Los diálogos.** Ejemplo del usuario: atacan un campamento; el espía es un
   hostigador o un bandido. Si va un ladrón, critica, porque tiene otra
   opinión.
2. **El código para elegir entre lo que se averiguó**, y para que la IA siga lo
   elegido cuando empieza el ataque.

### 14.1. Lo que todavía no vimos *(agregado mío)*

No traban el equipo; se pueden ver después:

- **Retirarse desde la viñeta.** En el ejemplo de la hora (§11.1) el jugador
  puede irse sin atacar. ¿Se ofrece siempre, o solo después de cambiar la hora?
- **Empezar sin alarma en el campo** (§11.5): si el espía encontró cómo meter al
  grupo, ¿es una opción aparte, o va junto con elegir ir escondido?
- **Cómo elige el jugador en pantalla**: una lista de opciones como las de
  adentro del combate, o algo propio de la viñeta.

## 15. El equipo

### 15.1. Lo que hay y lo ya decidido

- Cada clase tiene cinco lugares: arma principal, arma secundaria, escudo,
  casco y armadura (`clases.ron`). Las piezas: espada, hacha, maza y lanza;
  escudo chico, mediano y grande; casco abierto y cerrado; coraza, malla,
  gambesón y malla, gambesón y escamas.
- **Cada uno con lo suyo** (§9.7): se decide **llevar o dejar** lo que trae su
  clase. No se comparte. Se elige **por clase**.
- Para qué sirve: dramatizar (se ve de qué es capaz cada clase) y adaptarse
  (ligeros para las acrobacias, mazas contra armaduras pesadas).
- Lo que va a importar: la armadura pesada no deja nadar; la lanza y el escudo
  mediano o grande no dejan trepar, y molestan para saltar. Esas reglas no
  existen todavía. Lo que sí entra en este diseño: **la armadura hace ruido y
  pesa en el chequeo de meter al grupo sin que lo vean** (§12.5).
- Lo que se ve: la mesa con el equipo, los retratos al costado, y el reparto
  de la mesa a los retratos al terminar (§3).

### 15.2. Preguntas para empezar

1. **Si deja el arma principal**: por ejemplo, el caballero deja la lanza.
   ¿Pelea con la secundaria (la espada) como principal? *(Propuesta mía: sí.)*
2. **¿Se puede dejar todo?** Ir sin armas, por ejemplo, para el disfraz de más
   adelante. *(Propuesta mía: sí, salvo que cada clase diga lo contrario.)*
3. **¿Con qué arranca la mesa?** Con lo que lleva cada clase puesto, para que
   el jugador saque; o vacía, para que el jugador ponga. *(Propuesta mía: con
   todo puesto, así no elegir nada es lo de hoy.)*
4. **¿Alguien sugiere?** Por ejemplo, si van escondidos, el ladrón dice «vamos
   ligeros». Encajaría con los diálogos.

## 16. Respuestas sobre lo pendiente y el equipo (2026-12-28)

### 16.1. Lo que faltaba (§14.1)

- **Retirarse se ofrece siempre.** Al final de las decisiones se le pregunta al
  jugador si está seguro; si dice que no, se cancela.
- **Empezar sin alarma es una opción aparte**: el espía puede encontrar cómo
  meter al grupo, y aun así el jugador no querer ir escondido.
- **Nada de menús.** La viñeta se ve como un **diálogo entre los personajes**,
  no como el menú de un juego. A veces puede haber una lista, pero poco.

### 16.2. El equipo

- **Los diálogos hablan como si las reglas ya existieran**: que con lanza no se
  trepa, que la armadura hace ruido, que no se nada con armadura pesada. Las
  reglas se suman después. También más adelante: **dejar el equipo en el piso**
  para trepar.
- **Arma principal y secundaria.** Si deja la principal, usa la secundaria,
  salvo que tome una de las armas opcionales de su clase. Cada clase tiene
  **equipo por defecto y equipo opcional**.
  - Revisé el código: el usuario tenía razón. En cada golpe la IA elige, entre
    las armas que llegan, la que más le conviene; la principal solo gana en
    los empates. Para el equipo, son dos armas que lleva, y listo. La única
    regla que las distingue es que la lanza no va de secundaria.
- **Ir sin armas es válido**, aunque raro en este género (Beowulf). Más
  adelante habrá pelea a mano limpia.
- **La mesa** arranca con una pila con todo el equipo por defecto y opcional de
  todas las clases del grupo. En la discusión salen las decisiones; a medida
  que se deciden, las piezas dejan la mesa y aparecen en los retratos. Como el
  montaje de las películas de acción en que el héroe prepara su equipo.
- **Las decisiones vienen con los datos.** No es una lista: el jugador asiente
  o niega. Ejemplo: el espía dice que vio guardias con armadura pesada; sobre
  el personaje del jugador aparece un **globo de pensamiento**: «¿Llevamos mazas
  y escudos pesados para enfrentar a un enemigo tan fuerte?». Sí o no.
- **El orden importa.** Ejemplo: primero se cuentan las entradas que piden
  acrobacia (trepar un muro, nadar un río); después, que vieron guardias bien
  acorazados, u ogros. Con los dos datos juntos, el dilema: **¿ir ligeros para
  las acrobacias, o cargados para el enemigo peligroso?** Hay que encontrar el
  orden de los datos y de las decisiones que dé esa **sinergia dramática**.

## 17. Propuesta: el orden dramático

Propuesta mía, para discutir.

### 17.1. La idea: cada dato tira para un lado

Cada dato que cuenta el espía **pide algo** del equipo:

| El dato | Lo que pide |
|---|---|
| Una entrada para trepar o saltar (un muro, una barranca, una ventana) | **Ir ligero**: sin lanza, sin escudo mediano o grande |
| Una entrada para nadar (el foso, un río) | **Ir ligero**: sin armadura pesada |
| Muchos vigías, o que hay que pasar sin que los vean | **Ir callado**: sin armadura que haga ruido |
| Guardias con armadura pesada | **Ir con mazas** (pegan mejor contra la armadura) |
| Muchos guardias, o enemigos temibles (ogros) | **Ir protegido**: escudos y armadura |
| Una puerta con llave en el camino | **Alguien que la abra** (un cerrajero; o que la derribe, con maza) |

Cuando dos datos tiran **para lados opuestos** (ligero contra protegido), sale
un **dilema**. Cuando un dato tira solo, sale una **propuesta** simple: «¿Vamos
ligeros?».

Así no hay que escribir cada dilema a mano: salen de los datos que se
consiguieron. Y como cada dato depende de lo que averiguó el espía, cada
reunión es distinta.

### 17.2. El orden: como el relato del espía

El espía cuenta lo que vio **en el orden en que lo vio**, de afuera hacia
adentro, como el relato de su viaje. Ese orden ya arma la tensión:

1. **El líder plantea**: a qué vinieron, a dónde, a qué hora. Dice el plan por
   defecto en palabras vagas («habría que entrar sin que nos vean»).
2. **El espía vuelve** y cuenta:
   1. **Los alrededores**: si hay vigías afuera, y si encontró cómo meter al
      grupo sin que los vean. → *Decisión*: ¿lo intentamos? (§16.1, aparte de
      ir escondidos).
   2. **Las entradas**: los caminos que encontró y qué piden (trepar, nadar,
      una puerta con llave). Acá el ladrón y el bandido o el hostigador pueden
      discutir, si están los dos.
   3. **Los enemigos**: cuántos, cómo armados, si hay algo temible. → *El
      dilema del equipo*: ahora que se sabe qué piden las entradas y qué piden
      los enemigos.
   4. **El objetivo**: dónde está lo que buscan.
   5. **La hora** (si va un ladrón): «si volvemos de noche, la mitad duerme».
      → *Decisión*: ¿esperamos? Si sí, se vuelve a generar y se repite el paso
      2 (§11.4).
3. **El plan**: el líder propone el suyo, otros proponen los de su gusto
   (según oficio y personalidad), y alguien critica. → *Decisión*: el rol. Si
   es ir escondido, cuál de las entradas.
4. **El montaje del equipo**: lo que se decidió pasa de la mesa a los
   retratos, uno por uno. Lo que nadie tocó, va como siempre.
5. **La última pregunta**: «¿Seguros?». Sí, empieza el combate. No, se
   retiran.

~~**Por qué el dilema del equipo va antes del plan:** porque es lo que da miedo.
El jugador ya eligió ir ligero o cargado cuando elige por dónde entrar, y su
elección pesa: si eligió ir cargado y después quiere trepar el muro, ese es su
problema (y más adelante, dejarán la lanza al pie del muro). Si el equipo fuera
después del plan, sería una consecuencia obvia, sin dilema.~~
Reemplazado en §18: las decisiones se toman todas juntas, en el plan del
líder.

**Si el espía no averiguó casi nada**, el paso 2 es corto («no pude acercarme»),
no hay dilema, y el plan se discute a ciegas. Eso también es dramático: van
sin saber.

### 17.3. Por clase

~~Las decisiones del equipo se hablan **por clase**: «¿Los caballeros dejan las
lanzas?». Si hay varias clases afectadas, se pregunta una vez por cada una, o
una sola para todas cuando piden lo mismo («¿Vamos todos ligeros?»).
*(Agregado mío: falta decidir cuál.)*~~
Decidido en §18.3: reglas generales.

### 17.4. Preguntas

1. **¿Quién es «el personaje del jugador»** que tiene el globo de pensamiento?
   ¿El líder del grupo?
2. **¿El dilema del equipo antes del plan** (como propongo), o después?
3. **¿Una pregunta por clase, o una para todos** cuando piden lo mismo?
4. **¿La tabla de §17.1** va bien, o falta o sobra algún tirón?

## 18. El plan en el globo de pensamiento (2026-12-28)

### 18.1. La idea del usuario

En vez de decidir pregunta por pregunta, **al final**, cuando ya se contaron
los datos, el jugador arma **un plan de varias partes**:

- Sobre la cabeza de su personaje aparece un **globo de pensamiento** con el
  plan escrito como un texto. Por ejemplo: «Vamos a llevar equipo ligero,
  porque así vamos a poder movernos con facilidad, y vamos a entrar nadando
  por el río».
- Cada parte del texto es una elección. Con **arriba y abajo** el jugador pasa
  de una parte a otra, y la parte elegida se ve **en negrita**. Con
  **izquierda y derecha** cambia lo que dice esa parte.
- El texto está escrito para que **parezca** que las partes se conectan y
  aluden a lo que se contó antes. Pero no tienen por qué estar condicionadas:
  el jugador elige entre opciones, y el texto lo hace sonar como un plan.
- Con **Enter**, el texto pasa a ser lo que **dice** su personaje.

Esto reemplaza las decisiones de a una de §17.2. Los datos se cuentan sin
interrupciones, y todo se decide junto.

### 18.2. Qué me parece y qué tan fácil es

Me parece muy buena: es un diálogo y no un menú, y el plan se lee como una
decisión del personaje. **No es difícil de hacer.** Las partes:

- **El texto con huecos**: cada parte es una lista de opciones, cada opción con
  su pedazo de texto. Es simple.
- **El texto que une** («porque así vamos a poder…»): puede variar según la
  opción y según lo que se contó antes. Lo difícil acá no es el código, es
  **escribir** los pedazos para que siempre suenen bien juntos en castellano,
  en cualquier combinación. Eso lo cuido yo al escribir las frases.
- **Partes que aparecen y desaparecen** *(agregado mío)*: «por dónde
  entramos» solo tiene sentido si van escondidos. Si el jugador elige ir de
  frente, esa parte se va del texto, y vuelve si cambia de idea.
- **Dibujarlo**: el globo, el texto partido en renglones y la negrita. Es
  trabajo de la pantalla, sin nada raro.

Lo que no puede ir en el globo *(agregado mío)*: **la hora**. Cambiar la hora
vuelve a generar el escenario y el espía vuelve a reconocer (§11.4). Por eso se
decide antes, cuando ~~el ladrón~~ el espía (§21.6) la propone, con un sí o un no. Es la única
decisión que queda en medio del relato.

### 18.3. Las partes del plan

Propuesta *(agregado mío)*, con lo decidido hasta ahora. Cada parte aparece
solo si tiene sentido:

| Parte | Opciones | Cuándo aparece |
|---|---|---|
| **Cómo** | los roles que tienen sentido (§12.2), y **retirarse** | Siempre |
| **Por dónde** | las entradas que conocen | Si van escondidos y conocen más de una |
| ~~**Sin que nos vean llegar**~~ | ~~sí o no~~ | ~~Si el espía encontró cómo meter al grupo en el campo~~ (queda dentro de «Cómo», §21.2) |
| ~~**Cuánto equipo**~~ | ~~como siempre, ligeros, bien protegidos~~ | ~~Siempre~~ (reemplazada en §21.7) |
| ~~**Con qué armas**~~ | ~~las de siempre, con mazas~~ | ~~Si alguna clase tiene maza para elegir~~ (reemplazada en §21.7) |

**El equipo va por reglas generales**, como eligió el usuario: el jugador dice
«ligeros» y **cada clase se acomoda como pueda** con lo suyo. Si pide mazas y una
clase no tiene, esa clase no lleva. Lo de persona por persona encajaría si
hubiera roles en el combate (el que aguanta, el que pega), y hoy no los hay.

~~Cómo se acomoda cada clase *(agregado mío)*:~~ Reemplazado por las
categorías de §21.7.

- ~~**Ligeros**: deja la lanza, el escudo mediano o grande y la armadura pesada,
  si tiene opciones más livianas.~~
- ~~**Bien protegidos**: toma el escudo y la armadura más pesados de sus opciones.~~
- ~~**Con mazas**: toma la maza, si la tiene entre sus opciones.~~

**Retirarse**: si el jugador elige retirarse y aprieta Enter, se le pregunta
si está seguro. Si dice que no, vuelve al globo. *(Agregado mío: así leí
«se cancela» de §16.1; si querías decir otra cosa, se corrige.)*

### 18.4. El personaje del jugador

- Hoy el líder del grupo y el personaje del jugador son siempre el mismo: el
  globo va sobre el líder.
- Si algún día el jugador va en el grupo de otro, no ve el globo: solo escucha
  lo que dice el líder. Tiene sentido. Ese caso hoy no existe en el combate, así
  que queda para cuando exista.

### 18.5. Lo confirmado

- La tabla de lo que pide cada dato (§17.1) va bien. Ahora sirve para escribir
  el texto que une las partes: «ligeros, porque vamos a trepar el muro».

## 19. Respuestas (2026-12-28)

- **Pistas en el globo durante el relato.** Mientras alguien cuenta lo que
  vio, sobre el personaje del jugador aparece un globo con lo que piensa, como
  pista: «si fuéramos ligeros sería más fácil movernos», «esos enemigos van a
  necesitar armas pesadas». Salen de lo que pide cada dato (§17.1).
- **Retirarse** cancela el ataque: vuelven al mapa como estaban y pasa un día.
- **Las discusiones van durante el relato, antes del globo del plan.** Cuando
  se cuenta un dato, otros comentan. Ejemplo: el espía dice que cree que puede
  meter al grupo en silencio; un guerrero honorable, o alguien que se tira al
  peligro, dice «no, mejor de frente».
- **No todas las opciones están siempre.** Es un juego de rol: si nadie en el
  grupo tiene la clase o la personalidad para querer ir de frente, esa opción
  no aparece. Así los personajes no hacen cosas fuera de su personalidad.
- Las partes del plan de §18.3 quedan.

## 20. Revisión de coherencia (2026-12-28)

Revisé el diseño entero. Encontré estas contradicciones y ambigüedades, de la
más importante a la menos.

### 20.1. El ruido de la armadura se tira antes de elegir el equipo

**Contradicción.** El chequeo de meter al grupo sin que lo vean pesa más con
armadura que hace ruido (§12.5). Pero ese chequeo está en el relato del espía,
y el equipo se elige **después**, en el globo del plan.

~~**Propuesta:** el espía no tira por el grupo; cuenta que **encontró una forma**
(«creo que puedo llevarlos sin que nos vean»). El chequeo de llevar al grupo se
tira **al final**, con el equipo y el tamaño del grupo ya elegidos. Si falla,
el combate empieza con la alarma dada. Así, ir ligeros de verdad ayuda a llegar
sin que los vean, y el jugador lo sabe por la pista del globo.~~ Reemplazada
por la idea del usuario: el requisito (§21.1).

### 20.2. En el campo, ir escondido sin el espía no sirve

**Contradicción.** En el campo los defensores empiezan alertas, salvo que el
espía meta al grupo (§11.5). Pero si empiezan alertas, ir escondido (como
ladrón o como asesino) no tiene sentido: ya los esperan.

**Propuesta:** en el campo, «escondidos» aparece **solo si el espía encontró la
forma** de llevarlos. ~~Y la parte «sin que nos vean llegar» se junta con ese rol:
escondidos ya implica llegar sin que los vean. Lo que sí queda aparte (§16.1):
**de frente, pero llegando sin que nos vean**, para caerles por sorpresa.~~
Corregido en §21.2: sin el espía no hay ninguna opción sin alarma.

### 20.3. En el campo, asaltar y la carga dan lo mismo

**Ambigüedad.** La carga es «empezar con el enemigo alerta» (§12.2). Pero en el
campo, sin el espía, el enemigo **ya** empieza alerta. Entonces asaltar y la
carga son iguales, salvo que asaltar vaya con «sin que nos vean llegar».

~~**Propuesta:** dejarlo así, y que la diferencia sea esa: **asaltar puede ir por
sorpresa; la carga nunca** (avisan). En la ciudad la diferencia se nota más,
porque ahí lo normal es llegar sin que los vean.~~ Resuelto en §21.2.

### 20.4. El plan por defecto y el filtro por personalidad

**Ambigüedad.** El líder presenta el plan por defecto (§8), y las opciones se
filtran por quién está en el grupo (§19). ¿El plan por defecto también se
filtra?

Además, el plan por defecto de hoy es «escondidos si hay guardias». Con la
alarma en el campo (§20.2), eso ya no sirve en el campo.

**Propuesta:**

- El plan por defecto **siempre está**, porque lo propone el líder. Así nunca
  queda el globo sin opciones.
- ~~El plan por defecto pasa a ser: **en el campo**, escondidos si el espía
  encontró la forma; si no, asaltar. **En la ciudad**, como hoy.~~ Ajustado
  en §21.3.
- Las otras opciones necesitan alguien que las proponga, según clase y
  personalidad.

### 20.5. Ir escondido cuando no hay guardias

~~**Ambigüedad.** Hoy, sin guardias apostados, el grupo asalta. Si el jugador
eligiera ir escondido sin guardias, no hay de quién esconderse, y el juego no
está armado para eso.~~

~~**Propuesta:** sin guardias apostados, no se ofrece ir escondido. La IA puede
saberlo aunque el grupo no (§8.2, C).~~ Me equivoqué (§21.4).

### 20.6. Las entradas de ladrón no dependen de que el ladrón espíe

**Ambigüedad.** En la tabla del espía, «las entradas de ladrón» las intenta
solo el ladrón (§11.6). Pero en el código, el grupo conoce los caminos de
ladrón de un lugar con solo tener un ladrón en el grupo, aunque no haya ido a
espiar. Y en el campo el espía va a ser el bandido o el hostigador, no el
ladrón.

~~**Propuesta:** dejarlo como en el código. El espía descubre **los lugares**; si
en el grupo hay un ladrón, al conocer un lugar el grupo conoce también sus
entradas de ladrón. Es el ladrón el que lo **dice** en la discusión.~~
Corregido en §21.5: es con chequeo.

### 20.7. Quién propone la hora

**Ambigüedad.** La hora la propone el ladrón (§11.6), pero el ladrón no siempre
es el espía. ~~Propuesta: la propone **cualquier ladrón del grupo**, como
comentario durante el relato, haya espiado o no.~~ La propone el espía (§21.6).

### 20.8. «Ligeros»: ¿dejar o cambiar?

**Ambigüedad.** «Ligeros» puede ser **dejar** piezas (sin lanza, sin escudo) o
**cambiarlas** por otras de las opcionales (escudo chico en vez de grande). Y
el equipo opcional de cada clase todavía no está definido: sin él, «bien
protegidos» y «con mazas» casi no cambian nada.

~~**Propuesta:** ligeros es **cambiar por lo más liviano que tenga, y si no tiene,
dejarlo**.~~ Reemplazado por las categorías de §21.7. El equipo opcional de
cada clase hay que definirlo en el contenido antes de que estas reglas hagan
algo. Es una lista corta para cada clase.

### 20.9. Lo que se decide en la viñeta y todavía no existe

No es una contradicción, pero hay que tenerlo presente. Los diálogos hablan
como si ya valieran reglas que no existen (§16.2): con lanza no se trepa, con
armadura no se nada. Hasta que existan, ir ligeros solo cambia el ruido (si se
acepta §20.1) y lo que se ve en el tablero. El jugador puede elegir ir cargado
por el muro, y en el juego trepar igual. Queda así hasta que se sumen esas
reglas.

## 21. Respuestas a la revisión (2026-12-28)

### 21.1. El ruido de la armadura: un requisito

Idea del usuario, en lugar de §20.1. El dado del espía ya se tiró, y se sabe
qué número salió. Con ese número se puede preguntar: **¿alcanzaría para pasar
el chequeo si el grupo fuera con armadura pesada? ¿Y con ligera? ¿Y sin
armadura?** De ahí salen tres casos:

- **Alcanza aun con armadura pesada.** El espía dice que los puede llevar sin
  que los vean, sin condiciones.
- **Alcanza solo con algo más liviano.** Es un **requisito**: «los puedo
  llevar sin que nos vean, pero solo si vamos con armadura ligera» (o «sin
  armadura», según lo que alcance).
- **No alcanza ni sin armadura.** El espía no pasó el chequeo (§21.2).

Qué me parece: **muy buena**. El jugador sabe antes de elegir qué le pide cada
cosa, sin decidir a ciegas. Y es fácil de hacer: el chequeo es el número del
dado más los bonos contra la dificultad; se guarda el número del dado y se
hace la cuenta con cada armadura.

Detalles *(agregado mío)*:

- **En la ciudad**, el chequeo ~~solo falla con un 1 (§12.5)~~ siempre sale bien
  (§26.2), así que la armadura no cambia nada: el requisito solo aparece **en
  el campo**.
- **En el globo del plan**: si el plan elegido empieza sin alarma y hay
  requisito, la parte de la armadura muestra solo lo que lo cumple. Si el
  jugador elige la carga, se muestran todas.
- **En el segundo reconocimiento** (otra hora, §11.4) el espía tira de nuevo,
  y el requisito puede cambiar.
- Cuenta **solo la armadura**: los cascos no molestan (§21.7).

### 21.2. Sin el espía, solo la carga

Lo que el usuario quería desde antes, y no quedó claro en §20.2:

- **Todas las opciones que empiezan sin alarma** necesitan que el espía haya
  pasado el chequeo: asaltar sin alarma, como ladrón y como asesino.
- **Si el espía no pasa**, queda una sola opción: **la carga**, con la alarma
  dada (y retirarse, que está siempre). El espía lo dice en el relato: «ya nos
  van a estar esperando».
- **Si el espía pasa**, el jugador elige entre ~~ir de frente con la alarma dada
  (la carga), asaltar sin alarma, o ir escondido~~ el camino básico (asaltar sin
  alarma) y lo que alguien proponga (§25.2).

Con esto se resuelve §20.3: **asaltar empieza sin alarma; la carga, con la
alarma dada.** La parte «sin que nos vean llegar» sale del globo: queda dentro
de «Cómo».

~~La regla es la misma en la ciudad, porque ahí también hay chequeo (§12.5): lo
único distinto es que solo falla con un 1.~~ En la ciudad no hay chequeo: siempre
se empieza sin alarma (§26.2).

### 21.3. El plan por defecto

Va con lo que pensaba el usuario. Ajustado con §21.2 *(agregado mío)*:

- ~~**Si el espía no pasó**, la carga.~~ Cambiado en §27.4: decide el
  chequeo del vigía.
- **Si pasó**, ~~el de hoy: asaltar, o escondido si alguno desconfía del grupo o
  si lo que buscan está en lo privado~~ asaltar sin alarma (§25.2, para
  confirmar).

### 21.4. Ir escondido sin guardias: me equivoqué

El usuario preguntó por qué dije que el juego no está armado para eso, con el
ejemplo del mercader, que empieza distraído y sin alarma. Revisé el código y
**el usuario tiene razón**. Para el juego, cualquiera que está en su puesto
cuenta como vigía, también el mercader solo: empieza tranquilo, se distrae, y
el grupo puede acercarse escondido. §20.5 queda tachado.

### 21.5. Las entradas de ladrón: con chequeo

Corrección del usuario. Tener un ladrón no hace que el grupo conozca las
entradas de ladrón: le da **la oportunidad de un chequeo**. Si sale bien, el
ladrón descubre la entrada. Sin ladrón, no hay chequeo y nunca la descubren.

En el código hoy **no hay chequeo**: con un ladrón en el grupo, el grupo conoce
todas las entradas de ladrón de los lugares que conoce. Para la regla del
usuario, el grupo tiene que recordar cuáles encontró.

~~Dos cosas para definir *(agregado mío)*:~~ Respondidas en §22.1.

1. ~~**Si el espía no es el ladrón** (en el campo espía el bandido o el
   hostigador): el ladrón del grupo tira igual por las entradas de ladrón de
   los lugares que descubrió el espía. Así leí «solo por tener un ladrón».~~
2. ~~**Durante el combate**: cuando el grupo descubre un lugar nuevo
   caminando, el ladrón tira en ese momento por sus entradas. Propuesta: sí,
   la misma regla, para que la viñeta y el combate anden igual.~~

### 21.6. La hora la propone el espía

Quien haya espiado, en el campo o en la ciudad. Corregido en §11.6 y §18.2.

### 21.7. El equipo en categorías

Cada tipo de equipo sigue su propia lógica, así que va en categorías:

- **Armadura: pesada, ligera o ninguna.** Los cascos no cuentan, porque no
  molestan. Decide si hacen ruido al meterse (el requisito de §21.1) y, más
  adelante, si pueden nadar o trepar.
- **Armas: livianas o pesadas.** El escudo mediano o grande y la lanza son
  pesados: con ellos, más adelante, no se trepa ni se nada.
- **Mazas o hachas.** Las mazas, contra enemigos con buenas armaduras; las
  hachas, contra enemigos con buenos escudos.

El usuario define el equipo opcional de cada clase en el próximo mensaje.
*(Agregado mío: también hace falta decir cuáles de las cuatro armaduras son
pesadas y cuáles ligeras: coraza, malla, gambesón y malla, gambesón y
escamas.)* Respondido en §22.3.

Las partes del globo que cambian (§18.3) *(agregado mío; las opciones exactas
se ajustan cuando esté el equipo opcional)*:

| Parte | Opciones | Cuándo aparece |
|---|---|---|
| **Armadura** | como siempre, pesada, ligera, ninguna | Siempre, con el requisito de §21.1 |
| **Armas** | como siempre, livianas, pesadas | Siempre |
| **Mazas o hachas** | las de siempre, mazas, hachas | Si alguna clase tiene alguna para elegir |

Queda de §20.8 *(agregado mío)*: si una clase no tiene nada propio en la
categoría elegida, deja la pieza. Así el requisito siempre se puede cumplir.

Revisé el código: **las mazas y las hachas ya cambian algo en el combate**. La
maza pasa mejor que la espada los gambesones, y el hacha rompe los escudos más
rápido.

### 21.8. Las reglas que faltan: ¿ahora o después?

El usuario pensaba sumarlas después, y pregunta si conviene ahora. **No hace
falta ahora.** La viñeta funciona sin ellas, y lo que se elige ya tiene efecto:

- **la armadura**, en el requisito del espía y en cuánto protege al pelear;
- **las mazas y las hachas**, al pelear.

Lo que no va a tener efecto hasta que estén las reglas: **las armas livianas**
y la armadura para **nadar o trepar**. Hasta entonces, ir con armas livianas
solo cuesta (menos defensa) y no da nada. Para probar la viñeta alcanza.

## 22. Respuestas (2026-12-28)

### 22.1. Las entradas de ladrón: el espía y el combate

- **Los chequeos son de la acción de espiar.** En el combate, cuando el grupo
  descubre un lugar caminando, no se tira nada.
- Una precisión sobre el código de hoy: el grupo **no** empieza conociendo todas
  las entradas de ladrón. Con un ladrón en el grupo, conoce las que empiezan en
  los lugares que ve desde donde arranca, y las demás las va viendo al caminar.

~~Cómo encaja *(agregado mío, para confirmar)*: las entradas de ladrón se conocen
de dos maneras:~~ Mal entendido: mezclé el código de hoy con la regla del
usuario. Corregido en §23.1.

1. ~~**Con los ojos del ladrón del grupo**, sin tirar: las que empiezan en un
   lugar que el grupo vio por sí mismo, al empezar o caminando. Es lo de hoy.~~
2. ~~**Por el espía, si es ladrón**, con su chequeo: las de los lugares que el
   espía vio de lejos.~~

~~Si el espía no es ladrón, el grupo sabe dónde quedan los lugares que vio el
espía, pero sus entradas de ladrón no: las ve el ladrón del grupo cuando llega.
Así el cambio **no le saca nada al combate de hoy**: el espía solo suma.~~

### 22.2. Las armas grandes

Las armas pesadas son **la lanza y los escudos mediano y grande**. La razón es
**el tamaño, no el peso**: hay que llevarlos en la mano todo el tiempo, no se
cuelgan del cinturón. La maza y el hacha pesan, pero no son grandes: van en la
otra categoría (§21.7).

### 22.3. Las armaduras

Para nadar, trepar y el ruido, **la única armadura ligera es la coraza**. La
malla, el gambesón y malla, y el gambesón y escamas son pesadas. Los cascos no
cuentan.

### 22.4. Los dos asaltos

Confirmado: asaltar con la alarma dada es la carga. ~~Al jugador se le presentan
dos:~~ Corregido en §25.2: ninguno de los dos se elige; es el camino básico.

- ~~**Asaltar sin alarma al principio**: depende del espía.~~
- ~~**Asaltar con la alarma al principio** (la carga): **siempre está**.~~

~~Como la carga siempre está, no pasa por el filtro de personalidad de §19. El
filtro queda para las otras opciones.~~

### 22.5. El espía

- **Cualquiera puede ser el espía.** La clase da bono: el ladrón, más en la
  ciudad; el hostigador y el bandido, más en el campo.
- **Algunas cosas solo las puede chequear un ladrón** (la tabla de §11.6). Si el
  espía no es ladrón, ni siquiera tira por ellas. El ladrón del grupo que no
  espió tampoco tira.

Falta definir *(agregado mío)*: el campamento y el fuerte, que están en el
campo, también tienen entradas de ladrón («por detrás del corral», «la
poterna»). La tabla del ladrón es la de la ciudad. ¿Si el espía es un ladrón en
el campo, tira también por las entradas de ladrón? ~~Propuesta: sí, la fila de
las entradas de ladrón vale en cualquier lugar.~~ Respondido en §23.3: en el
campo no hay entradas de ladrón.

### 22.6. Las personalidades de las discusiones (propuesta)

Regla del usuario: **pocas, y que no se pisen** (no «audaz» y «agresivo» a la
vez), para que no se vuelvan llaves.

Lo que hay hoy en el contenido:

| Personalidad | Qué dice | Qué hace hoy | Quién la tiene |
|---|---|---|---|
| Orgulloso | Da importancia a su posición y al reconocimiento | En el combate aguanta un poco más el miedo | Zahrim, Miraz, Darun |
| Calculador | Sopesa las ventajas y los riesgos | Nada | Zahrim, Miraz, Neshra |
| Astuto | Busca oportunidades y sabe ocultar sus intenciones | Nada | Sahmun, Kazir |
| Severo | Exige disciplina y juzga con dureza las faltas | Nada | Dahran |
| Riguroso | Da importancia a cumplir los acuerdos | Nada | Zulema |

(«Disciplinado» y «guerrero» no son personalidades: una es de los guardias que
no se distraen, la otra dice que sabe pelear.)

~~**Propuesta** *(agregado mío)*: **tres, una por cada lado de la discusión**, todas
de las que ya existen:~~ Reemplazada en §23.2.

| Personalidad | Para qué lado tira | Ejemplo |
|---|---|---|
| ~~**Orgulloso**~~ | ~~De frente: la carga o asaltar~~ | ~~«No vamos a entrar escondidos como ladrones.»~~ |
| ~~**Astuto**~~ | ~~Escondido: como ladrón o como asesino~~ | ~~«Si entramos por la poterna, ni se enteran.»~~ |
| ~~**Calculador**~~ | ~~Lo que menos arriesga: ir como pide el espía, o retirarse~~ | ~~«Son demasiados. Mejor volvemos otro día.»~~ |

- ~~**Severo y riguroso** quedan afuera de la viñeta: no tiran para ningún lado
  del plan.~~
- ~~**El que se tira al peligro** (§19) no tiene personalidad hoy. Propuesta: no
  sumarla; para el lado de frente alcanza con orgulloso.~~

### 22.7. Lo que falta del usuario: el equipo opcional

Es lo que el usuario dijo que iba a definir. El equipo por defecto de cada
clase, con las categorías de §21.7 y §22.2–22.3:

| Clase | Armas | Escudo | Casco | Armadura |
|---|---|---|---|---|
| Caballero | lanza (grande) y espada | mediano (grande) | abierto | gambesón y malla (pesada) |
| Guerrero ligero | lanza (grande) y espada | mediano (grande) | abierto | coraza (ligera) |
| Guerrero pesado | lanza (grande) y maza | grande (grande) | abierto | coraza (ligera) |
| Guardia de ciudad | espada | chico | abierto | coraza (ligera) |
| Ladrón | espada | chico | — | — |
| Persona | espada | — | — | — |
| Hostigador (nueva) | espada | chico | — | coraza (ligera) |
| Bandido (nueva) | espada | chico | ¿? (§12.6) | coraza (ligera) |

## 23. Respuestas (2026-12-28)

### 23.1. El ladrón: la regla, de nuevo y bien

Me había confundido mezclando cómo anda hoy el código con la regla del usuario.
La regla:

- **Tener un ladrón no alcanza.** Las cosas de la tabla que son «solo ladrón»
  (§11.6: las entradas de ladrón, las puertas con llave) se conocen **solo si el
  espía es un ladrón y pasa el chequeo** de cada una.
- **Si el espía no es ladrón, no hay chequeo**: esas cosas no se pueden
  descubrir ~~de ninguna manera~~ antes del combate (§24.1).
- Las demás filas de la tabla las puede chequear **cualquier espía**.
- **En el combate no se tira nada.** ~~Lo que el grupo sabe de entradas de
  ladrón es lo que averiguó el espía. *(Agregado mío, como consecuencia: al
  caminar no aparecen solas.)*~~ Corregido en §24.1: sigue como hoy.

~~Lo que cambia en el código: hoy, con un ladrón en el grupo, las entradas de
ladrón de los lugares que el grupo ve se conocen solas, sin tirar. Esa parte
**se va**, y la reemplaza el chequeo del espía. *(Agregado mío: el cambio se
hace junto con la viñeta, no antes. Si no, los combates de hoy, que no tienen
espía, se quedarían sin entradas de ladrón.)*~~ Mal entendido (§24.1).

### 23.2. Las personalidades

Respuesta del usuario a §22.6:

- **Orgulloso no es ir de frente**: un ladrón también puede estar orgulloso de
  lo bien que roba. Queda como está, fuera de la viñeta.
- **Agresivo**: el que quiere ir siempre de frente. Es directo, no le gustan
  las complicaciones.
- **Cauto**: el que quiere ir siempre con sigilo.
- **Astuto y calculador** se parecen demasiado: van a ser una sola.
- **Severo y riguroso** también: se juntan en **ordenado**.
- Falta una tercera predilección para el combate.

Propuestas *(agregado mío)*:

- **Astuto y calculador se juntan en cauto.** Si se juntaran en otra
  personalidad, esa y cauto se pisarían: las dos sopesan riesgos y prefieren
  que no los vean. Cauto también es el que propone retirarse cuando el riesgo
  es demasiado: «son demasiados, mejor volvemos otro día».
- **La tercera, ordenado** (la que propuso el usuario al juntar severo y
  riguroso): **quiere un plan y que cada uno cumpla su parte**. En la viñeta,
  apoya el plan del líder y las condiciones del espía, y protesta si se
  improvisa. En el combate, más adelante, pelea en su lugar, junto a los suyos,
  sin salir a perseguir solo (encaja con la formación pendiente). No se pisa con
  agresivo y cauto: esas dos dicen **por dónde** ir; ordenado, **cómo** se va.
- Otra posible, si hiciera falta: **protector**, el que cuida a los suyos. En la
  viñeta pide ir bien protegidos; en el combate va a ayudar al caído y lo saca
  (el acarreo ya existe). No la sumaría ahora.

Qué cambia en el contenido, cuando se haga: Zahrim, Miraz y Neshra
(calculador) y Sahmun y Kazir (astuto) pasan a cauto. Dahran (severo) y Zulema
(riguroso) pasan a ordenado.

### 23.3. El campamento y el fuerte: entradas de hostigador

El usuario: en el campo **no hay entradas de ladrón**; podría haber **entradas
de hostigador**.

Hoy en el código hay dos entradas de ladrón en el campo:

- **Por detrás del corral**, en el campamento. Salió de un ejemplo del usuario
  (regla 24 de caminos de infiltración): con un ladrón, el grupo encuentra un
  camino por atrás del campamento, por donde no lo ven, hasta el rehén.
- **La poterna**, en el fuerte. Fue agregado mío: la puerta chica y escondida
  de atrás, el punto débil de la ciudadela.

**Propuesta:** las dos pasan a ser **entradas de hostigador**. Son justo lo que
sabe ver quien asalta campamentos y fortalezas: el lado de atrás que no miran
los centinelas y la puerta chica que nadie vigila. Funcionan igual que las de
ladrón: solo si el espía es hostigador o bandido, y pasa el chequeo. Entradas
de hostigador nuevas, mejor pensarlas mirando los planos del campamento y del
fuerte, cuando se arme esa parte.

## 24. Respuestas y lo que falta (2026-12-28)

### 24.1. El chequeo del espía solo adelanta

Aclaración del usuario: el chequeo **no decide si el grupo puede saber algo
alguna vez**. Decide solo **si empieza sabiéndolo**. Adelanta el momento en que
lo consigue.

- En el combate sigue **como hoy**: si en el grupo hay quien conoce las entradas
  especiales del lugar (§24.4), las ve a medida que el grupo descubre los
  lugares, sin tirar.
- El espía que las conoce puede **adelantarlas**: con su chequeo, el grupo las
  sabe desde el principio.
- El espía que no las conoce no puede adelantarlas.
- Así el grupo **nunca pierde nada** de lo que hoy sabe en el combate.

En el código *(agregado mío)*: los lugares que un espía que no las conoce vio de
lejos se suman a lo que el grupo sabe, pero sus entradas especiales no. Esas
las ve el que las conoce cuando el grupo llega a verlas por sí mismo.

### 24.2. Mandarse sin plan

Idea del usuario: el jugador puede elegir **no armar un plan** y mandarse sin
prepararse mucho. Al **ordenado** no le gusta y propone un plan más detallado;
el **agresivo** propone mandarse sin planear mucho. Es una elección **antes**
del globo del plan.

Cómo encaja *(agregado mío)*:

- **Cuándo**: al terminar el relato, antes del globo. Con la misma forma que la
  hora: un globo con un sí o un no («¿armamos un plan, o nos mandamos así?»).
- **Si se mandan sin plan**: no hay globo. Van con el plan por defecto (§21.3)
  y el equipo de siempre.
- **El precio**: si el espía puso un requisito (§21.1) y el equipo de siempre no
  lo cumple, empiezan con la alarma dada.
- ~~**Siempre se puede elegir**, como retirarse: es una decisión del líder.~~
  Corregido en §25.2: lo propone un agresivo.

### 24.3. Las personalidades

- **Astuto y calculador se juntan en cauto**: confirmado.
- **Por ahora, tres**: agresivo, cauto y ordenado. A protector le gusta al usuario,
  pero queda para más adelante.
- **Van a hacer falta más**, porque las personalidades se van a usar para todo
  tipo de cosas. Y no todas tienen que servir para un plan: algunas son solo
  para darle sabor al juego, para que un personaje comente o se queje. Anotado
  en mejoras futuras.

**Quién propone cada opción** *(agregado mío, para confirmar)*. Es lo que pide
el filtro de §19, ahora que están las personalidades:

Reemplazada por la tabla de §25.2.

| Opción | Cuándo aparece |
|---|---|
| ~~La carga~~ | ~~Siempre (§22.4)~~ |
| ~~Retirarse~~ | ~~Siempre~~ |
| ~~Mandarse sin plan~~ | ~~Siempre. La empuja el agresivo; la critica el ordenado~~ |
| ~~Asaltar sin alarma~~ | ~~Si el espía pasó, y es el plan por defecto o hay alguien agresivo~~ |
| ~~Escondido (ladrón o asesino)~~ | ~~Si el espía pasó, y es el plan por defecto, o hay alguien cauto, o alguien que conoce las entradas especiales del lugar~~ |

### 24.4. Las entradas especiales, según el lugar

Decisión del usuario:

- «Por detrás del corral» y «la poterna» **dejan de ser de ladrón**: pasan al
  hostigador y al bandido.
- Los nombres no son del ladrón ni del hostigador: son **las entradas
  especiales** de cada lugar (de palacio, de campamento, de fuerte, y así).
- Una tabla dice quién conoce las de cada lugar:

| Lugares | Quién conoce sus entradas especiales |
|---|---|
| Palacio, gran puerto y los demás lugares civilizados | Ladrón |
| Campamento, fuerte y los demás lugares del campo | Hostigador y bandido |

*(Agregado mío:)* la misma tabla puede decir **quién tiene más bono al espiar**
cada lugar, porque es el mismo reparto (§22.5). Una sola tabla para las dos
cosas.

### 24.5. Lo que falta

Revisé el diseño otra vez. Lo que falta antes de hacer el plan de trabajo:

1. **El equipo opcional de cada clase** (§22.7), y si el bandido lleva casco.
   Sin eso, las partes del equipo del globo solo pueden dejar piezas. Es lo
   único que falta del usuario y traba una parte.
2. **Quién propone cada opción** (§24.3), para confirmar.
3. **La mesa y las piezas: ¿quién las dibuja?** *(agregado mío)* Si las dibuja el
   usuario, hace falta el dibujo; si no, se puede arrancar con una mesa simple
   y cambiarla después.

Lo que no hace falta decidir ahora; va en el plan de trabajo *(agregado mío)*:

- **Los números de los chequeos** (dificultad y bonos). En el juego se dicen con
  palabras; se ajustan jugando.
- **Las frases**: en el plan va una primera tanda para que el usuario la
  corrija.
- **Un grupo de prueba con personalidades**: el grupo del principio (el
  príncipe, que es caballero, y el sirviente) no tiene ninguna, así que no
  discutiría nunca. Para probar, se les ponen personalidades y clases a los de
  la Costa Ámbar.
- **Los cambios de contenido**: las clases hostigador y bandido; el
  explorador, que junta a montaraz y rastreador; agresivo, cauto (astuto y
  calculador) y ordenado (severo y riguroso).

## 25. El equipo opcional y quién propone (2026-12-28)

### 25.1. El equipo opcional

Decisión del usuario:

| Clase | Por defecto | Opcional |
|---|---|---|
| Caballero | espada, escudo mediano, casco abierto, gambesón y malla | **lanza**, maza, hacha, casco cerrado, malla |
| Bandido | espada, escudo chico, coraza | hacha |
| Ladrón | espada, escudo chico | maza, escudo mediano |

- **La lanza deja de ser del equipo por defecto** y pasa a ser opcional.

Falta *(agregado mío)*:

- Las clases que no están: **guerrero ligero, guerrero pesado, guardia de
  ciudad, hostigador y persona**.
- **¿La lanza sale del equipo por defecto solo en el caballero, o en todas?** El
  guerrero ligero y el guerrero pesado también la llevan por defecto.
- **¿El bandido lleva casco?** (§12.6.)

Una consecuencia *(agregado mío)*: el caballero no tiene ninguna armadura ligera
entre sus opciones (la malla también es pesada, §22.3). Si el espía pide ir con
armadura ligera, el caballero va sin armadura (§21.7).

### 25.2. Quién propone: el camino básico

Regla del usuario:

- **El camino básico no se elige.** ~~Sale del espía: si pasó el chequeo, es el
  **asalto sin alarma**; si no, el **ataque con la alarma dada**. La carga no es
  una opción para el jugador.~~ Cambiado en §27: es el asalto sin alarma, y el
  chequeo del vigía decide si los ven venir; la carga es una opción si alguien
  con honor la propone.
- **Los caminos especiales o distintos necesitan que alguien los proponga.** Si
  nadie propone nada, el grupo toma el camino básico. Son los personajes los
  que proponen el plan.
- **El personaje del jugador cuenta.** Si es agresivo, eso alcanza para que
  aparezca lo que propone un agresivo.
- **Mandarse sin plan** lo propone un agresivo.
- **Ir escondido** necesita, además, que el espía haya pasado: si falla, el
  cauto no tiene nada que proponer.

| Opción | Cuándo aparece |
|---|---|
| El camino básico | Siempre, sin elegirlo: sin alarma si el espía pasó, con la alarma dada si no |
| Retirarse | Siempre |
| Mandarse sin plan | Si hay alguien agresivo |
| Escondido (como ladrón o como asesino) | Si el espía pasó, y hay alguien cauto o alguien que conoce las entradas especiales del lugar |

**Lo que cambia en el juego de hoy** *(agregado mío, para confirmar)*: hoy el
grupo va escondido **solo**, sin que nadie lo proponga, si alguno de los de
adentro desconfía del grupo o si lo que buscan está en un lugar privado (así
pasa en el robo del palacio). Con esta regla, eso deja de pasar solo: sin alguien
que lo proponga, asaltan. Coincide con lo que el usuario pidió en la regla 24
de caminos de infiltración: un grupo de guerreros no busca infiltrarse, se
acerca lo más posible y se manda al combate.

### 25.3. La mesa y los dibujos del equipo

- **La mesa se dibuja con el código.**
- **Los dibujos del equipo van en archivos de arte ASCII** del editor, como los
  adornos. Hago una primera versión y el usuario los puede cambiar con el
  editor.
- **Los cascos necesitan dos dibujos**: uno para la cabeza de un tigre y otro
  para la de un hombre.

### 25.4. Lo que se improvisa en el plan de trabajo

El usuario deja para que lo arme yo: los números de los chequeos, la primera
tanda de frases, los cambios de contenido, el grupo de prueba, y **asignarles
personalidades a los personajes**.

## 26. Lo último que faltaba (2026-12-28)

### 26.1. El equipo opcional, completo

| Clase | Por defecto | Opcional |
|---|---|---|
| Caballero | espada, escudo mediano, casco abierto, gambesón y malla | lanza, maza, hacha, casco cerrado, malla, coraza |
| Guerrero ligero | lanza y espada, escudo mediano, casco abierto, coraza | hacha |
| Guerrero pesado | lanza y maza, escudo grande, casco abierto, coraza | ~~maza~~, hacha, escudo mediano |
| Guardia de ciudad | espada, escudo chico, casco abierto, coraza | escudo grande, lanza, maza |
| Ladrón | espada, escudo chico | maza, escudo mediano |
| Hostigador | espada, escudo chico, coraza | lanza |
| Bandido | espada, escudo chico, coraza (sin casco) | hacha |
| Persona | espada | nada |

- La lanza deja de ser por defecto **solo en el caballero**. El guerrero ligero
  y el pesado la conservan.
- El caballero suma la coraza entre sus opcionales: así puede ir con armadura
  ligera.
- *(Agregado mío:)* el usuario le puso la maza como opcional al guerrero
  pesado, pero ya la lleva por defecto de secundaria. Queda tachada.

### 26.2. En la ciudad siempre se empieza sin alarma

Aclaración del usuario: en un lugar civilizado el chequeo para empezar sin la
alarma **siempre sale bien**. Ya no falla con un 1 (§12.5). Lo que cambia con la
regla de §25.2 (si nadie propone, asaltan) solo puede terminar en un ataque
con la alarma dada en el campo.

Queda una duda *(agregado mío)*: en la ciudad, el camino básico empieza sin
alarma, pero no es ir escondido; el grupo entra a la vista, y los guardias dan
la alarma cuando lo ven. Hoy, en el robo del palacio, el grupo va escondido
solo. Está en el contrato 21, §8.1, como decisión abierta.

### 26.3. Lo que improviso yo

Lo que el usuario me dejó: los números de los chequeos, las frases, el
contenido, el grupo de prueba y las personalidades de los personajes. Va en el
[contrato 21](../tecnica/acciones/21-preparacion-antes-del-combate.md) (§3, §9 y
§12) y en el
[PLAN-2026-103](../planes/completados/2026-12-28-103-preparacion-antes-del-combate.md).

## 27. Quién propone, el espía y el vigía (2026-12-29)

Estado: **propuesta, sin código**.

### 27.1. Lo que encontró el usuario

Eligió «vamos directo» y el grupo fue escondido. ~~Revisé el código: el **asalto
sin alarma** (§21.3, §22.4, §25.2) **nunca se programó**. Al armar el lugar, si
hay guardias en su puesto, el plan del grupo pasa de asaltar a colarse o a
emboscar, y el camino básico no lo vuelve a asaltar. Mandarse sin plan da lo
mismo, porque va con el camino básico.~~ Me equivoqué: el usuario aclaró que eso
estaba bien. El espía pasó y el combate empezó sin alarma, que es el asalto sin
alarma; cómo se mueve el grupo en el tablero no cambia. Lo que faltaba es que
alguien proponga cada cosa, el vigía y poder elegir la carga.

### 27.2. La regla: alguien lo tiene que proponer

Regla del usuario: **no alcanza con que algo sea posible; alguien lo tiene que
proponer.** Es un juego de rol. El jugador sabe cosas que vienen de todo tipo de
lugares, pero los personajes trabajan con lo que saben ellos.

- **El combate por defecto es el asalto sin dar la alarma.** Es lo que hacen los
  personajes si nadie propone otra cosa: no espían, no se esconden y no dan la
  alarma. Van derecho y a la vista (§26.2).
- **El personaje del jugador cuenta** para proponer, como en §25.2.
- **El agresivo es impaciente**, nada más: no tiene nada que ver con
  esconderse o no. Propone mandarse sin plan (§24.2), y eso solo quiere decir
  que no hay globo: van con el combate por defecto y el equipo de siempre.
- **Mostrarse al enemigo pide una razón de honor**, no una personalidad: una
  razón cultural para avanzar al ataque a la vista. Hoy sale de la clase: el
  caballero, el guerrero ligero y el guerrero pesado, que tienen un honor que
  mantener. Más adelante también de ciertas culturas.

| Qué | Quién lo propone | Cómo aparece |
|---|---|---|
| El combate por defecto | Nadie: es lo que hacen | Siempre |
| Espiar | Alguien cauto (§24.3: el astuto) o alguien que conoce el lugar | Sin pregunta: el espía va solo (§27.3) |
| Ir a la carga | Un caballero o un guerrero, ligero o pesado | Una opción del globo (§27.5) |
| Ir escondido | Alguien cauto o que conoce el lugar, y el espía encontró la forma | Una opción del globo, como hoy |
| Mandarse sin plan | Alguien agresivo | La pregunta antes del globo, como hoy |
| Retirarse | Nadie | Siempre |

### 27.3. El espía

- **La idea y el que va son cosas distintas.** Ser cauto o conocer el lugar es
  la condición para que **a alguien se le ocurra** espiar. El que va es **el más
  capaz**, aunque no sea a quien se le ocurrió. Un bandido agresivo puede ser
  el mejor espía del grupo, pero si nadie tiene la idea, no va.
- **La capacidad viene del oficio, no de la personalidad.** Ser cauto no hace a
  nadie mejor espía. Hoy ya es así: el bono sale de la clase (§22.5) y de ser
  explorador.
- **Si nadie tiene la idea, no se espía.** No hay relato del espía: el grupo va
  con lo que sabe.
- **Si el espía encuentra cómo llevar a todos**, le da al grupo un bono contra
  el vigía (§27.4). El bono vale solo si el grupo va con la armadura que pidió
  el espía o con una más liviana. Si van más cargados, lo pierden.
- **Si no encuentra la forma**, no hay bono. Ya no es la alarma segura, como
  decía §21.3: decide el vigía.

### 27.4. El vigía

Una acción nueva: **vigilar**. La hace el bando atacado.

- **Cuándo**: al empezar el ataque, se tira el chequeo del vigía. Si sale bien,
  vieron venir al grupo y el combate empieza con la alarma dada. Si sale mal,
  es el asalto sin alarma.
- **Con el bono del espía, el vigía falla solo**, sin tirar.
- **Sin el bono**, tira normal. Un grupo que no espió, o cuyo espía no encontró
  la forma, todavía puede llegar sin que lo vean si los vigías están
  distraídos. Pero lo más probable es que los vean.
- **Cualquiera puede vigilar**, como cualquiera puede espiar. Algunos tienen
  más bono, y **por la clase, no por la personalidad**: el bandido, el guerrero
  ligero, el guerrero pesado y el cazador; y el hostigador (§27.9).
- **Tira el mejor vigía** del bando atacado, como el espía es el mejor del
  grupo *(agregado mío, aprobado)*.
- **Lo que le hace más fácil ver al grupo** son las mismas cosas que le hacen
  más difícil al espía: que el grupo sea grande y que vaya con armadura pesada.
  **De noche le cuesta más** *(agregado mío, aprobado)*.
- **La regla no depende de qué bando es el del jugador.** Más adelante el grupo
  del jugador puede ser el que defiende: el vigía va a ser uno de los suyos, y
  el espía, uno del rival.
- Los números los improviso yo en el contrato, como los del espía (§25.4).

Lo que reemplaza: hoy, en el campo, sin espía o con un espía que no encontró la
forma, la alarma es segura. En la ciudad no hay alarma nunca (§26.2). Con esta
regla, en el campo todo pasa por el chequeo del vigía. En la ciudad nadie
vigila y el chequeo falla solo (§27.9).

### 27.5. La carga

- **Una opción del globo**, que aparece si en el grupo hay un caballero o un
  guerrero, ligero o pesado. Puede ser el personaje del jugador.
- **Da la alarma siempre**: los defensores saben desde el principio. El
  combate por defecto, en cambio, depende del vigía.
- **Quién lo dice**: si el que tiene honor no es el personaje del jugador, lo
  dice durante el relato («no, mejor de frente», §19). Si el único con honor
  es el personaje del jugador, nadie lo dice, pero la opción aparece igual.

### 27.6. La escena

- **Empieza con el espía ya de vuelta.** Antes hubo una conversación que no se
  ve: al cauto se le ocurrió mandar a alguien a mirar, el líder le pidió al
  más capaz que fuera, y el espía fue y volvió. Cuando el jugador ve la escena
  ya pasó un rato, y el espía le cuenta al líder lo que vio. La primera frase
  la dice el líder y deja entender eso *(agregado mío)*: «{espia}, volviste.
  ¿Qué viste?». Reemplaza a «{espia}, andá a ver qué hay».
- **Sin espía**, la escena es el planteo del líder y el globo. «Nadie puede
  acercarse a mirar. Vamos a ciegas.» ~~queda~~ se borra *(agregado mío)*: si a
  nadie se le ocurrió espiar, nadie lo nota.
- **La noche.** Cuando el espía propone volver de noche, aclara que va a tener
  que ir a mirar de nuevo, porque de noche no sabe quién va a estar dónde, y
  que pueden perder la oportunidad. Así el jugador entiende que elegir la
  noche es repetir todo y que puede salir peor. El juego ya lo hace (de noche
  se espía de nuevo); falta que el espía lo diga.
- **La transición a la noche.** Si el líder elige la noche, la pantalla se
  oscurece y se vuelve a aclarar, para que se entienda que pasó el tiempo.
  Después el espía cuenta de nuevo.
- **El orden de los diálogos**: al usuario a veces le suena raro cómo se
  encadenan las frases. Lo reviso con el orden nuevo de la escena.

### 27.7. Los comentarios entre oficios

**Para después** (2026-12-29): el usuario tiene ideas para estos comentarios.

De lo hablado en §10 y §19 («el batidor, el ladrón y el bandido saben de
esto, pero distinto, y se critican entre ellos»; cada frase pide una clase y
una personalidad para que salga de vez en cuando) entró muy poco: cuatro
comentarios, dos de las entradas especiales y dos de los guardias.

La propuesta es sumar comentarios después de cada cosa que cuenta el espía:
uno del oficio (el ladrón, el bandido o el hostigador que no espió, desde lo
suyo) y uno de personalidad. El que tiene honor también comenta cuando el
espía encontró cómo llevar a todos (§27.5). Algunos ejemplos *(agregado mío;
la primera tanda de frases la improviso yo, §25.4, y el usuario la cambia)*:

| Después de | Quién | Ejemplo |
|---|---|---|
| El ladrón cuenta cómo llegar sin que los vean | Un bandido | «Mucha pared y mucho techo. Yo prefiero el monte.» |
| El bandido cuenta los vigías | Un ladrón | «¿Y las puertas? Nadie miró las puertas.» |
| El espía cuenta los guardias | Un hostigador | «Desde lejos se cuentan mejor.» |
| El espía encontró cómo llevar a todos | Un caballero o un guerrero | «No vinimos a escondernos. Mejor de frente.» |

### 27.8. Lo que queda tachado y las dudas

- §21.3: «si el espía no pasó, la carga» se cambia por el chequeo del vigía.
- §25.2: el camino básico ya no sale solo del espía, también del vigía.

~~Dudas *(agregado mío)*:~~ Respondidas en §27.9.

1. ~~**La ciudad.** El usuario dijo que en la ciudad no hay vigías, porque va
   gente caminando por la calle y no se sabe quién es enemigo, y también que
   cualquiera puede vigilar. ¿En la ciudad nadie tira y se empieza siempre sin
   alarma (§26.2 queda), o tira el vigía con un castigo grande?~~
2. ~~**El hostigador.** Espía bien en el campo (§22.5). ¿También es buen vigía, o
   solo el bandido, los guerreros y el cazador?~~

### 27.9. Respuestas (2026-12-29)

- **En la ciudad vigilar es imposible.** La gente camina por la calle y no hay
  forma de saber si alguien viene a atacar, y menos desde lejos. El usuario me
  dejó elegir cómo ponerlo en el código: que nadie tire y el chequeo falle
  solo, o que tire alguien con un castigo enorme. Elijo **que nadie tire y
  falle solo** *(agregado mío)*: es lo mismo que pasa hoy (§26.2 queda) y no
  hace falta inventar un número que casi nunca sale.
- **El hostigador** es buen vigía y buen espía **en el campo**. Los que vigilan
  con bono, en el campo: el bandido, el hostigador, el guerrero ligero, el
  guerrero pesado y el cazador.
