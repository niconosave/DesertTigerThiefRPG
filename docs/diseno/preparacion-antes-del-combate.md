# La preparación antes del combate

Estado: **en discusión** (2026-12-27). Propuesta en §4–§6, corregida en §8;
ambigüedades abiertas en §8.2.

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
