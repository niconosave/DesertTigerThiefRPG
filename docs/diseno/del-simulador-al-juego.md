# Del simulador al juego

Estado: **en discusión** (2026-12-30). Sin código. Primer borrador: el
inventario de lo que hay, lo que falta y los caminos posibles. Lo marcado
*(agregado mío)* es propuesta del asistente, no pedido del usuario. Respuestas
del usuario en §8; lo que se desprende, en §9; observaciones sobre los
eventos como capa de la IA, en §10.

## 1. Lo que planteó el usuario

- **El diagnóstico.** Todavía no hay un juego. Uno se mueve por todo el mapa y
  no pasa nada. Se pueden escribir muchos eventos e historias, pero no hay a
  través de qué cambiarían, salvo los combates, y los combates no tocan ningún
  otro sistema.
- **Lo que no busca.** Subir de nivel y comprar equipo como en otros RPG: es
  perseguir dopamina, ver números que suben. En muchos RPG la parte del juego
  tiene poco que ver con la historia: si un truco destrabara la parte siguiente
  de la historia, no cambiaría nada. Por eso se disfrutan igual mirándolos en
  YouTube.
- **La forma de trabajo.** Hace falta concentrarse en lo más importante del
  juego, y no en el combate. Para avanzar rápido, armar **sistemas provisorios
  simples** que después se reemplazan por los de verdad.
- **El ejemplo.** Un juego de la guerra civil entre Julio César y Pompeyo. Toda
  mecánica que tendría ese juego, la tiene que tener el nuestro; solo cambian el
  escenario y los personajes. Ese juego tendría:
  - un mapa de estrategia como el de *Rome: Total War*, dividido en provincias y
    lugares, con ejércitos como piezas, y sistemas simulados de cómo navega un
    barco o cómo funciona una economía;
  - momentos de diálogo: César habla con sus generales, surgen discusiones y
    oportunidades;
  - un general que se manda solo porque ve una oportunidad;
  - imprevistos, como un ejército que se divide;
  - una guerra que los lleva a otro territorio y los mete en un conflicto
    ajeno, como la guerra entre Cleopatra y el faraón por el trono;
  - unidades que no son genéricas: tienen nombre y apellido, y unas se llevan
    bien y otras mal;
  - personalidades, historias y relaciones que llevan a los personajes a actuar
    sin una orden directa del jugador. Una unidad terca no quiere retirarse: a
    veces eso la hace resistir el avance enemigo y a veces la hace desobedecer
    al general que intentaba una maniobra;
  - comentarios sobre lo que pasa: un ataque sale mal y un general lo comenta, o
    un aliado se pasa de bando por eso;
  - con todo eso crece una relación entre el jugador y esas piezas;
  - nada pasa en el vacío: todo va hacia un fin (quién se queda con Roma), y todo
    se evalúa a través de ese fin.
- **La escala.** El jugador va a poder jugar como cualquier personaje del mundo,
  por ejemplo Nadin. Algunos personajes serán generales con ejércitos, y habrá un
  combate de ejércitos aparte, con grandes masas de guerreros en vez de
  personajes sueltos. Nadie queda fijo en un papel: un ladrón puede terminar de
  general y un general de mendigo.

## 2. Criterio para lo que sigue *(agregado mío)*

Sale de las palabras del usuario y sirve para juzgar cada pieza provisoria:

1. **Lo que hace el jugador cambia lo que pasa después.** Si un resultado se
   puede saltear sin que nada cambie, esa pieza no es juego todavía.
2. **El mundo anda solo.** Si el jugador no hace nada, la guerra igual avanza y
   termina. Si juega con otro personaje, la historia del príncipe igual ocurre a
   su alrededor.
3. **Tosco pero conectado.** Una pieza provisoria vale si alimenta a las demás,
   aunque sea simple. Una pieza muy trabajada que no toca a ninguna otra no
   ayuda ahora.

## 3. Lo que ya hay

### 3.1. La historia ya tiene su Roma y su Cleopatra

Lo más importante del inventario: el ejemplo de César calza casi exacto con lo
que ya está escrito.

- **La Roma: el trono del Drâa.** Ashur es el heredero; su tío mató al rey y le
  usurpó el trono. Los borradores
  [del reino del Drâa](../contenido/borradores/reino-del-draa.md) y de
  [vínculos de la familia real](../contenido/borradores/vinculos-familia-real.md)
  ya piensan qué quiere el usurpador en el sur: reconocimiento, negarle apoyos
  al príncipe, rutas, conocimiento, aliados. También cómo lo busca: influencia,
  no invasión, al modo de la guerra del Peloponeso
  ([poblar el oeste, §7](../contenido/borradores/poblacion-del-oeste.md)).
  Además ya está pensado
  ([drama y mitos, §2 y §3](../contenido/borradores/drama-y-mitos.md)):
  - la época es finita, y termina aunque el jugador no logre su propósito;
  - hay varios cierres posibles;
  - la muerte del príncipe no tiene por qué terminar la historia.
  El usurpador todavía no tiene nombre.
- **La Cleopatra: la guerra de los dos puertos.** Zarabad y Nuris se disputan el
  comercio del Mar del Viento. Ya está pensada como «una contienda de golpes y
  contragolpes que ofrezca trabajo, riesgos y oportunidades al recién llegado»,
  sin vencedor elegido
  ([apertura en Sahran, §1](../contenido/borradores/sahran-apertura-y-personajes.md)).
  La apertura jugable ya mete a Ashur ahí: Rashak lo vende a Zahrim y termina
  sirviendo en la compañía de Dahran. Pero la guerra misma no se simula: «no se
  simulan combates, recompensas o victorias contra Nuris»
  ([eventos de la apertura](../../content/base/events/README.md)).

### 3.2. Las personas ya traen sus conflictos

Lo que ya está cargado en las fichas sirve tal cual para que los personajes
actúen por su cuenta:

| Persona | Lo que ya tiene | Lo que podría hacer sola *(agregado mío)* |
|---|---|---|
| Samir | Impulsivo; quiere liberar a su hermano Farid; salvó a Dahran de un naufragio. | Ir solo por Farid si nadie lo ayuda. |
| Dahran | Recto; custodia a Farid; le debe la vida a Samir; debe proteger a su tripulación. | Ceder a Farid, o no, según lo que pase. |
| Sahmun | Consejero de Zahrim con un pacto secreto de información con Miraz. | Pasarle a Nuris los planes de Zarabad. |
| Rashak | Ayuda al príncipe por interés; quiere hacer fortuna. | Cambiar de lado cuando le conviene; ya lo hace al venderlo. |
| Neshra | Comercia con los dos puertos y quiere seguir así. | Llevar sus cargamentos al puerto que va ganando. |
| Zahrim y Miraz | Enemigos; cada uno con lo que desea y lo que necesita. | Las jugadas de la guerra. |
| Zulema | Recta; necesita guerreros para los convoyes de Nuris. | Contratar al que llegue, también al jugador. |
| Kazir | Tiene a Tamin, hijo de Bahir, para cobrar un rescate. | Cobrar el rescate o deshacerse del cautivo. |
| Rima | Esclava de Zahrim; quiere su libertad y una casa de comidas en Shahraz. | Ayudar a alguien de adentro del palacio. |

### 3.3. Los sistemas

| Sistema | Qué hace hoy | Qué le falta para el juego |
|---|---|---|
| Viajar, también por mar | Recorrer el mapa con sus viñetas. | Que en el camino pasen cosas de la guerra. |
| Acampar y las fichas | Mirar personajes, relaciones y conceptos. | Nada urgente. |
| Atacar, rescatar y robar | Encuentros completos, con la IA de los dos bandos. | Que el resultado le importe a alguien. |
| Resultados de los encuentros | Quedan muertes, heridas, capturas, liberaciones, «salvado por» y el tesoro robado. | Nadie los lee: ninguna persona ni ningún bando reacciona. |
| Eventos narrativos | Escenas escritas con condiciones, opciones y efectos. Se activan en puntos fijos del juego o en una fecha. | La agenda completa del [contrato de agenda](../tecnica/componentes/24-agenda-eventos-mundo.md) está a medias. |
| La ronda de los NPC | Corre después de cada acción del jugador. | Solo el Cazador tiene conducta, y es un viaje de prueba. Los demás no hacen nada. |
| Colectivos | La compañía de Dahran, con líder, se mueve por eventos. Se puede esperar órdenes. | Que los colectivos sean piezas de la guerra. |
| Personalidades y comentarios | Eligen quién habla y qué dice en la reunión antes del combate, con su economía. | No cambian lo que hace nadie, ni en el combate ni en el mapa. |
| El protagonista | Solo Ashur. Los eventos de la apertura piden que el jugador sea Ashur. | Poder empezar como otro personaje. |

### 3.4. Lo que los documentos dejaron afuera a propósito

El [diseño general, §11](../diseno-general.md) deja fuera del alcance, entre
otras cosas:

- los bandos y las relaciones que cambian durante la partida;
- los conflictos internos y las opiniones del grupo;
- crear variables durante la partida;
- la victoria, la derrota y el final;
- el comportamiento avanzado de los NPC.

Es casi exactamente lo que pide el ejemplo de César. Este documento propone
empezar a traerlo.

Hay también un principio que conviene conservar. Las reacciones de los
personajes se escriben, no salen de una medida de lealtad o de gratitud. Un
rescate no da gratitud automática
([diseño general, «Evento narrativo»](../diseno-general.md);
[drama y mitos, §2](../contenido/borradores/drama-y-mitos.md)). La §5.1
propone cómo hacer que los personajes actúen solos sin romperlo.

## 4. Pieza por pieza

Para cada pieza del juego de César: lo que hay, lo que falta y el placeholder
más simple. Los placeholders son todos *(agregado mío)*.

### 4.1. El fin y cómo se mide

- **Hay:** el trono del Drâa y la guerra de los dos puertos, como historia.
- **Falta:** el estado de cada conflicto. Hoy no hay forma de saber quién va
  ganando.
- **Placeholder: el mapa es el marcador.** Cada lugar importante está con un
  bando: lo gobierna, le paga o comercia por su puerto. El estado de la guerra
  se lee de ahí, como las provincias de *Total War*, y no de un contador
  escondido. Se muestra en palabras: «Zarabad domina el paso», «parejo», «Nuris
  gana terreno». El fin se evalúa con esos mismos hechos.

### 4.2. Las piezas que se mueven solas

- **Hay:** la ronda de los NPC, la agenda por puntos y por fecha, y los
  colectivos con líder.
- **Falta:** que los líderes jueguen.
- **Placeholder: una jugada por ronda.** Zahrim y Miraz eligen, de una lista
  corta, una jugada según lo que desean y necesitan y según cómo va la guerra:
  - mandar la compañía a atacar barcos;
  - escoltar un convoy;
  - presionar a un vecino;
  - contratar guerreros;
  - ofrecer un trato.
  Después se puede sumar el usurpador con sus enviados.

### 4.3. Las batallas donde no está el jugador

- **Hay:** el encuentro completo, que solo pasa si el jugador está.
- **Falta:** que una jugada tenga resultado aunque el jugador esté lejos.
- **Placeholder: el mismo hecho con dos niveles de detalle.** Si el jugador está
  lejos, se resuelve en resumen, con una tirada al azar inclinada por lo que
  tiene cada bando, y le llega como noticia. Si está ahí, es un encuentro de
  verdad. Así funciona *Total War*, donde una batalla se resuelve sola o se
  pelea. El combate que ya armamos pasa a ser el acercamiento máximo. El
  combate de ejércitos va a ser un nivel intermedio, y reemplaza a la tirada
  cuando hay ejércitos.

### 4.4. Las consecuencias

- **Hay:** los resultados de los encuentros quedan en el mundo.
- **Falta:** un lugar donde queden los hechos para que otros los lean. El
  borrador de finales ya lo anticipaba: «Habrá que conservar los hechos
  relevantes»
  ([conceptos y finales, §4](../contenido/borradores/conceptos-relaciones-y-finales.md)).
- **Placeholder: un registro de hechos.** Cada hecho dice qué pasó, quién,
  dónde y cuándo: «el grupo atacó el convoy de Nuris y perdió», «Tamin fue
  rescatado», «robaron la copa». Las jugadas, las reacciones y los finales
  preguntan por esos hechos.

### 4.5. Personajes que actúan sin una orden

- **Hay:** personalidades por colores, relaciones, deseos y deberes. También
  frases con condiciones que ya eligen qué dice cada uno.
- **Falta:** que eso cambie lo que hacen.
- **Placeholder:** ~~reacciones con condiciones (ver §5.1)~~ eventos
  narrativos escritos que reaccionan a los hechos (§8.7). Dos lugares donde
  probarlo:
  - **En el mapa.** Samir es impulsivo y quiere liberar a Farid. Si el grupo
    tarda, se va solo a buscarlo. Eso da un rescate que sale bien o una captura
    más, y cualquiera de los dos es un hecho nuevo. Es el general que se manda
    solo.
  - **En el combate.** El plan da una orden, como retirarse, y una persona así
    en una situación así no la cumple: el terco que resiste o que desobedece.
    Hoy la personalidad no cambia nada adentro del combate.
- El ejército que se divide es otra reacción: alguien sale del colectivo, y esa
  operación ya existe.

### 4.6. Comentarios que dejan huella y el que se pasa de bando

- **Hay:** los comentarios, y en pendientes, las marcas en los intercambios.
- **Falta:** que un comentario o un hecho cambie una relación.
- **Placeholder:** ~~la misma reacción con condiciones~~ un evento narrativo
  (§8.7), cuyo efecto es cambiar una relación: empezar a desconfiar, dejar el grupo, pasarse al otro bando. Rashak
  es el primer candidato: ya está escrito como ayuda interesada.

### 4.7. La relación del jugador con sus piezas

- **Hay:** los comentarios.
- **Falta:** memoria. Que los personajes se acuerden de lo que vivieron juntos.
- **Placeholder:** comentarios con condiciones sobre el registro de hechos: «como
  en Nuris…». Esta relación no se construye como un sistema aparte: sale de las
  piezas anteriores.

### 4.8. Economía y barcos

- **Hay:** pasajes por mar y la guerra pensada como una disputa comercial. No
  hay dinero en ninguna parte del juego.
- **Falta:** que el comercio mueva la guerra.
- **Placeholder: el comercio de cada puerto, en palabras.** Puede estar
  próspero, apretado o ahogado. Los ataques y los convoyes lo mueven. Un puerto
  ahogado no puede pagar guerreros: su compañía se achica y sus aliados se
  alejan. Neshra pone una cara a esa economía: lleva sus cargamentos por el
  puerto que va ganando.

### 4.9. Ejércitos

- **Hay:** los colectivos.
- **Falta:** tamaño y fuerza.
- **Placeholder:** un colectivo con tamaño y calidad en palabras, que es lo que
  inclina la tirada de §4.3. El combate de ejércitos queda para después.

### 4.10. El papel no es fijo

- **Hay:** relaciones como gobernar, servir a, ser esclavo de o ser prisionero
  de, y la operación que cambia al líder de un colectivo.
- **Idea:** el papel de un personaje no es una clase, son sus relaciones. Ser
  general es liderar un colectivo; ser esclavo es «esclavo de»; ser mendigo es
  no tener nada de eso. Los eventos y los resultados ya cambian relaciones, así
  que subir o caer ya cabe en lo que existe: falta escribir los hechos que lo
  producen.

### 4.11. Jugar como otro

- **Hay:** un solo protagonista, y una apertura escrita para él.
- **Falta:**
  - elegir con quién empezar;
  - aperturas por protagonista;
  - que la historia de Ashur ocurra aunque el jugador no sea Ashur.
- **Placeholder:** al empezar, elegir entre unos pocos personajes, por ejemplo
  Ashur, Samir o Zulema. Jugar como Zulema en Nuris es la mejor prueba de que el
  mundo anda solo: Rashak igual tendría que vender a Ashur, y la guerra igual
  tendría que llegar a Nuris.

### 4.12. El final

- **Hay:** la idea de una época finita y de finales escritos que leen los hechos.
- **Falta:** el cierre.
- **Placeholder:** ~~la guerra de los dos puertos termina cuando un puerto queda
  ahogado o al llegar a una fecha. Después, un epílogo para cada personaje con
  nombre, elegido con condiciones sobre los hechos y las relaciones.~~
  Reemplazado por la respuesta del usuario: el juego termina cuando se cumple un
  criterio, y se evalúa al protagonista contra lo que desea y debe (§8.3 y
  §8.4).

## 5. Ideas que salen de juntar todo *(agregado mío)*

### 5.1. Una sola herramienta: entradas con condiciones

**Reemplazada en parte (§8.7).** Las reacciones son eventos narrativos
escritos como una escena de teatro, con muchas condiciones. Las frases con
condiciones quedan para los comentarios.

Las frases de los comentarios ya funcionan así:
- piden colores de personalidad, relaciones y circunstancias;
- gana la más precisa;
- tienen economía y no se repiten.

La misma forma puede escribir cuatro cosas:
- **comentarios:** lo que alguien dice;
- ~~**reacciones:** lo que alguien hace por su cuenta, como irse, ir solo,
  desobedecer o cambiar una relación;~~
- ~~**jugadas de los líderes:** qué hace un gobernante así en una guerra así;~~
- ~~**epílogos:** qué fue de cada uno.~~

Esto respeta el principio de §3.4. Nadie actúa por un número de lealtad: actúa
porque alguien escribió qué hace una persona así en una situación así. Lo que
cambia es que la situación sale de los hechos del mundo y no de un guion fijo.
Por eso las combinaciones son muchas aunque las entradas sean pocas.

### 5.2. Tres acercamientos para un mismo hecho

Un mismo choque se puede ver de tres maneras:
1. **De lejos:** una noticia, resuelta con una tirada.
2. **De cerca, con ejércitos:** el combate de ejércitos, que vendrá.
3. **En el lugar:** el encuentro que ya tenemos.

El placeholder de hoy es el primero. Cada sistema nuevo reemplaza a uno de
estos niveles sin cambiar a los demás.

### 5.3. La información como arma

Sahmun tiene un pacto secreto con Miraz. Si el jugador sirve a Zarabad, sus
planes pueden llegar a Nuris. Los encuentros ya saben de guardias alertados:
un plan filtrado significa defensores esperando. Descubrir al espía pasa a ser
una historia con consecuencias en el combate.

### 5.4. Los cautivos como piezas de la guerra

Farid, Tamin y, más adelante, la princesa. Rescatarlos, canjearlos o
abandonarlos mueve relaciones y bandos. El rescate ya existe; falta que alguien
reaccione a él. Por ejemplo, que Dahran pierda a su prisionero y lo sepa
Zahrim.

### 5.5. Referencias que se parecen a lo pedido

- *Total War*: el mapa por provincias y las batallas que se resuelven solas o
  se pelean.
- *King of Dragon Pass*: consejeros con nombre y personalidad que opinan y
  discuten cada decisión, sobre eventos escritos. Es lo más parecido a «César
  habla con sus generales».
- *Crusader Kings*: personajes con rasgos que actúan por su cuenta y cambian de
  lado. Ahí se mide con números de opinión; acá se reemplazarían por relaciones
  y condiciones.

## 6. Un camino posible: la guerra de los dos puertos primero *(agregado mío)*

**Por qué esa guerra:**
- ya tiene todo: dos líderes con deseos y necesidades, una compañía, cautivos,
  un espía, un aliado interesado, una comerciante entre los dos y lugares;
- la apertura ya mete a Ashur ahí;
- es chica;
- sirve de laboratorio: lo que funcione ahí se reusa para el trono del Drâa,
  que todavía necesita más historia (empezando por el nombre del usurpador).

**Pasos, cada uno provisorio:**
1. **Quién está con quién.** Los lugares del norte, cada uno con su bando, y el
   comercio de cada puerto en palabras (§4.1 y §4.8).
2. **El registro de hechos**, con los resultados de los encuentros adentro
   (§4.4).
3. **Las jugadas.** Zahrim y Miraz juegan en la ronda de los NPC. De lejos se
   resuelve en resumen; si el jugador está, es un encuentro (§4.2 y §4.3).
4. **Las reacciones.** Las entradas con condiciones que además hacen algo:
   cambiar una relación, irse del grupo o salir solo (§4.5, §4.6 y §5.1).
5. **El cierre.** La guerra termina y hay epílogos (§4.12).
6. **La prueba.**
   - Una partida sin hacer nada: la guerra igual tiene que terminar.
   - Dos partidas distintas: tienen que terminar distinto por lo que hizo el
     jugador.
   - Si se llega, una partida como otro personaje del norte (§4.11).

**Queda para después:**
- el combate de ejércitos;
- una economía detallada;
- el dinero;
- el trono del Drâa como conflicto jugable;
- la población completa de 200 a 300 personas.

## 7. Preguntas abiertas

Respondidas por el usuario en §8.

Todas pueden quedar abiertas: los placeholders funcionan sin responderlas, y se
pueden ir descubriendo al probar.

1. ¿Cómo puede terminar la guerra de los dos puertos? El borrador no eligió
   vencedor. El placeholder propone que termine cuando se ahoga el comercio de
   uno de los dos.
2. ¿La época termina en una fecha, por un hecho, o por las dos cosas?
3. ¿Con qué personajes se podría empezar primero?
4. ¿El jugador maneja dinero? Rashak quiere hacer fortuna, Rima quiere abrir una
   casa de comidas y Zahrim paga por guerreros. Por ahora la propuesta no lo
   usa.
5. ¿Sirve que «actuar sin una orden» se escriba con reacciones con condiciones,
   en vez de una medida de lealtad (§5.1)?

## 8. Respuestas del usuario (2026-12-30)

### 8.1. La zona como un juego dentro del juego

- La historia completa del juego todavía no está armada. La del conflicto entre
  Nuris y Zarabad es más fácil de armar: es un problema más chico.
- Se puede tratar como **un juego dentro del juego**, o un escenario dentro del
  escenario. La metodología que sirva ahí se usa después para el resto del
  juego. Esa era también la idea inicial del usuario.
- **Por qué Rashak.** En un mundo abierto el jugador puede quedar perdido y
  desorientado. Rashak lo lleva a esa zona: no queda atrapado, pero de golpe
  tiene enfrente relaciones, conflictos, drama y emociones, juntos en un lugar
  geográfico chico.
- Lo que hay que discernir ahora: qué elementos hacen falta para que esa zona
  funcione como un juego, del tipo de juego que quiere el usuario.

### 8.2. Muchos finales para la guerra

- Varios finales: en unos gana Nuris, en otros gana Zarabad, y cada uno puede
  ganar o perder de distintas formas.
- **El camino y el desenlace son cosas distintas.** Lo que pasa en el medio
  cambia cómo se lee el final. Zarabad gana la guerra, pero en el camino la
  ciudad fue incendiada y quedó destruida: ganaron, ¿a qué precio? En otra
  partida gana sin que la incendien. El mismo hecho final se ve distinto según lo
  que pasó antes.
- Otros finales posibles:
  - una tercera fuerza los invade y los dos se alían contra el enemigo común;
  - la tercera fuerza los conquista enseguida, sin darles tiempo;
  - el príncipe se hace con el trono de una de las ciudades y conquista la otra,
    y las dos quedan en sus manos.

### 8.3. Cómo termina el juego: un criterio

- Las épocas terminan como las que inventan los historiadores, con finales
  arbitrarios y discutidos: el fin de la Edad Media, la caída del Imperio
  Romano, que en realidad nunca cayó. Se busca un hecho que marque el final.
- El juego hace lo mismo. En algún momento se detiene y le muestra al jugador
  una ventana: «el juego terminó, esto es lo que pasó».
- **Una función con un criterio.** Cuando el criterio se cumple, el juego
  termina. Ciertos hechos cumplen el criterio. Por ejemplo:
  - termina la guerra entre Nuris y Zarabad;
  - muere el personaje del jugador, y se pierde;
  - el jugador decide no participar más de la guerra: se enamora, se escapa con
    su amante a una isla lejana, construye una casa y viven felices.
- **El mundo sigue sin el jugador.** Con el paso del tiempo los personajes
  actúan solos. Si el jugador acampa y deja pasar el tiempo, los gobernantes de
  Zarabad y Nuris actúan por su cuenta y uno termina ganando la guerra. Entonces
  aparece el mensaje de que ganó, con un párrafo como: «y el príncipe no tuvo
  nada que ver con eso; no tuvo ninguna posibilidad de hacerse con el trono y fue
  olvidado por la historia».
- **Al terminar, el juego evalúa al personaje del jugador** frente a la
  condición de fin. Si no tiene ninguna relación que cumpla los criterios para
  ganar, le explica que perdió su oportunidad y que después nunca más la tuvo.
  También cuenta qué fue de él según lo que encuentre. Por ejemplo, si tiene
  riquezas, se volvió terrateniente o comerciante; si no, se volvió vagabundo.

### 8.4. Desea y Debe son las condiciones de victoria

- Cada personaje tiene su criterio para ganar. Para eso están las relaciones
  Desea y Debe: le dan al jugador las condiciones de victoria y de derrota.
- Eso pide sistemas que simulen esas cosas. Por ejemplo, Rima quiere abrir su
  casa de comidas, pero en el juego no hay mecánicas para empezar un negocio.
  Algo hay que armar para que pueda hacerlo.

### 8.5. Con quién empezar a jugar

- Los más fáciles son los personajes de **mucha agencia**, que pueden tomar
  decisiones por su cuenta. Los sirvientes y los esclavos difícilmente se
  separan de eso; sus vidas las controlan sobre todo grandes hechos que no
  pueden cambiar.
- Lo más obvio: los personajes que participan de la historia del príncipe, para
  ver la misma historia desde otro punto de vista. Hasta se podría jugar como los
  villanos.
- Otros fáciles: los gobernantes de Nuris y Zarabad. Eso pide mecánicas para
  gobernar: simular cómo funciona una ciudad y poder llevarla adelante.
- **Para eso están las acciones generales y particulares.** El que juega como el
  gobernante de Zarabad necesita acciones de ese papel, por ejemplo pasar una
  ley. Si no lo juega nadie, ese NPC actúa con **esas mismas acciones**. Así el
  jugador sabe que el personaje no hace trampa: trabaja con las mismas
  limitaciones que el jugador.
- Las simulaciones y las acciones siempre funcionan igual y siguen las reglas.
  Por ellas cambia el estado del mapa. Si se conquista una ciudad, hay una
  acción general de conquistar; si se la incendia, una acción general de
  incendiar una ciudad.

### 8.6. El dinero, suelto

El juego maneja dinero, pero no estricto como un simulador tipo SimCity:
suelto, a través de las relaciones, como que una ciudad le vende a otra. Hoy
esas relaciones no se usan; hay que armar los sistemas para que sí se usen.

### 8.7. Las reacciones son eventos narrativos

- Si las acciones provocaran reacciones fijadas por reglas mecánicas, los
  personajes serían como robots que siempre hacen lo mismo. Para eso el usuario
  inventó el **evento narrativo**.
- Cada reacción la escribe una persona, como un guion de teatro. Por ejemplo, un
  evento dice que si tal persona conquista Zarabad, una dice tal cosa, otra dice
  tal otra, alguien es hecho prisionero y va al calabozo, y alguien es coronado
  rey. Un mismo tipo de hecho puede dar cosas muy distintas. Se arma una
  **historia dinámica con pedacitos de historia**, cada uno con muchas
  condiciones.
- Ejemplo: el jugador lleva al príncipe con un ejército y conquista una ciudad
  solo porque se le ocurrió. Normalmente no pasaría nada, y eso sería un problema
  para el juego. Varios eventos narrativos reaccionan a la conquista de esa
  ciudad en particular. Revisan quién la conquistó, si había guerra entre Nuris
  y Zarabad, y otras cosas; según lo que encuentran, se ejecutan.
- **Eventos específicos, para que no se pisen.** Si llegaran a pisarse, los
  cambios que hace uno impiden que salten los otros. Varios eventos sí pueden
  reaccionar a una misma cosa. Es trabajo del diseñador que no haya conflictos
  incompatibles en la historia.
- **Más adelante:** un programa que genere un gráfico con todos los eventos
  narrativos y sus condiciones, para ver cómo se relacionan y si algo entra en
  conflicto, porque van a ser muchísimos.

### 8.8. Los eventos como capa de arriba de la IA

- Los eventos los escribe a mano un diseñador que decide qué pasa en cada caso.
  Pide cambios en el mundo con código Lua en el RON del evento, que llama a
  funciones prehechas: las simulaciones y las acciones generales.
- **Doble función.** Un evento sirve cuando el personaje que participa es del
  jugador y cuando no lo es.
- Cada acción del jugador hace pasar el tiempo, y al pasar el tiempo se revisa
  si tiene que saltar algún evento. Para la prueba de dejar correr el mundo
  alcanza con viajar por todo el mapa: pasa el tiempo y saltan los eventos.
- Todo lo que hace el jugador y todo lugar adonde va puede disparar un evento:
  alguien que conoce decide decirle o hacerle algo. Ejemplo: el jugador rescata
  a Tamin, y un evento estaba esperando ese rescate. Tamin cuenta cómo terminó
  capturado y le pide ayuda, y el Lua del evento puede presentarle una decisión:
  ayudarlo o no. El evento cambia las cosas para el jugador.
- Si el jugador no juega como Ashur, ese mismo evento salta para el NPC: es el
  NPC el que va a rescatar a Tamin. Los eventos que se arman para que el juego
  sea interesante funcionan a la vez como **una capa de arriba de la IA de los
  NPC**.
- Si se piensa al gobernante de Zarabad como un personaje de jugador y se le
  escriben eventos para gobernar y llevar la guerra contra Nuris, esos eventos
  saltan aunque el jugador juegue como Ashur y deje pasar el tiempo.
- Si el jugador no está en el lugar, no ve el diálogo ni la escena, pero el Lua
  del evento igual hace los cambios en el mundo.
- El usuario no está seguro de que la idea sea del todo robusta, y teme que el
  sistema de eventos todavía no lo sea. Pide observaciones y críticas.

## 9. Lo que se desprende *(agregado mío)*

1. **El trabajo principal son las acciones de cada papel.** Si el NPC usa las
   mismas acciones que el jugador, poder jugar con cualquiera depende de que
   existan las acciones de su papel. La zona necesita primero las acciones de la
   guerra: atacar barcos, escoltar un convoy, conquistar, incendiar, aliarse,
   contratar guerreros. Pasar una ley y llevar una ciudad pueden venir después.
2. **Qué hace el NPC con esas acciones.** Hace falta una forma de que el
   gobernante elija qué acción emprender, según lo que desea y necesita y según
   la situación. Las conductas Lua de los NPC ya existen (hoy solo la del
   Cazador), y la agenda ya corre después de cada acción del jugador.
3. **La historia del camino.** Para que «ganó Zarabad» se lea distinto si la
   ciudad ardió, el final tiene que poder preguntar qué pasó antes:
   - lo que sigue siendo cierto queda en el mundo: la ciudad tiene la
     característica «incendiada»;
   - lo que ya pasó queda en las marcas que dejan los eventos (hoy, por ejemplo,
     `vendidoEnZarabad`) y en el registro de los eventos ocurridos.
4. **Desea y Debe como condiciones.** El borrador de finales decía que un
   Concepto «no sabe comprobar por sí mismo si se ha cumplido». Para evaluar al
   protagonista al final, cada Concepto podría tener escrito cuándo se cumple.
   Por ejemplo, «recuperar el trono» se cumple si Ashur gobierna Ur Eshan. Se
   escribe una vez y lo leen el final, los eventos y los comentarios. Esto
   cambia esa decisión anterior.
5. ~~**La riqueza, en palabras.** Para el final «terrateniente o vagabundo» basta
   una riqueza en palabras (pobre, acomodado, rico) que muevan las acciones: el
   botín, la paga, las ventas entre ciudades.~~ La riqueza ya está armada como
   objeto: un tesoro que pertenece a su dueño, que se puede robar y gastar (ver
   [eventos para un mundo que anda solo](./eventos-para-un-mundo-que-anda-solo.md),
   §9).
6. **Correr la época sin jugador.** Un modo de prueba, como el de los combates,
   que deje correr el mundo hasta que se cumpla el criterio de fin e imprima la
   crónica de lo que pasó. Con varias semillas se ve si la guerra termina, qué
   finales salen y qué eventos no saltan nunca. Sirve desde el primer
   placeholder, antes que el gráfico de los eventos.
7. **Que siempre pase algo.** Para el problema de «conquista y no pasa nada»:
   un evento genérico de poca prioridad por cada tipo de hecho
   importante, que salta solo si no saltó ninguno específico. La crónica de
   prueba muestra cuántas veces cayó en el genérico: ahí la historia está flaca,
   y ahí conviene escribir el próximo evento.

## 10. Observaciones sobre los eventos como capa de la IA *(agregado mío)*

El núcleo se sostiene: una sola capa escrita sirve para la historia y para la
IA, y el NPC juega sus propios eventos como lo haría un jugador. El contrato de
agenda ya separa lo que se ve (solo si el jugador está presente) de lo que cambia
(siempre). Para que sea robusto faltan estas piezas, de la más importante a la
menos:

1. **Condiciones y efectos que el juego pueda leer.** Hoy cada condición es un
   texto de Lua libre. El juego no puede saber qué lee ni qué cambia cada evento
   sin ejecutarlo. Una clave mal escrita se descubre recién cuando salta, y el
   gráfico de conflictos no se puede armar. Propuesta: declarar las condiciones
   y los efectos comunes como datos, igual que las condiciones de los
   comentarios, revisados al cargar. Lua queda para lo raro. Los efectos ya
   pasan por operaciones prehechas; solo hay que sacarlos del texto libre.
2. **Lo que le pasa a alguien y lo que alguien decide.**
   - Que lo capturen, que lo vendan o que incendien su ciudad vale igual para el
     jugador y para el NPC.
   - Una decisión, como ir a rescatar o atacar Nuris, no vale igual. Si el
     personaje es del jugador, el evento no puede decidir por él: tiene que
     convertirse en una propuesta o una pregunta. Si es NPC, el evento pide la
     acción.
   Hoy no hay forma de escribir «si lo maneja el jugador, preguntale; si no,
   hacelo». Cada evento necesita saber quién es su protagonista.
3. **Cómo elige un NPC dentro de un evento.** Si la escena tiene opciones
   (ayudar o no) y el protagonista es un NPC, alguien tiene que elegir. El autor
   tendría que escribir, para cada opción, qué tipo de persona la toma: por
   personalidad, por relaciones o con una chance. Si no, el NPC elige al azar y
   vuelven los robots.
4. **El ritmo del mundo, por calendario.** Hoy la ronda de los NPC pasa una vez
   por cada acción del jugador. Un viaje de un mes le da a Zahrim una sola
   jugada; diez acciones cortas en un día le dan diez. El ritmo de la guerra
   dependería de cómo juega el jugador. Las iniciativas de los gobernantes
   tendrían que ir por fecha. Lo que ya existe sirve: si el tiempo salta un
   mes, se revisan en orden todas las fechas que quedaron atrás.
5. **Eventos que se repiten.** La rutina de un gobernante (mandar un ataque cada
   tanto) pide eventos que se repiten. Hoy un evento salta una vez, en puntos
   fijos o en una fecha fija. Lo diseñado en el contrato de agenda (eventos en
   la ronda de los NPC y pedir una acción desde un evento, solo para viajar)
   todavía no está hecho.
6. **Cómo se entera el jugador.** Si el mundo cambia sin que el jugador lo vea,
   se siente arbitrario. Cada evento importante necesita una noticia corta que
   le llegue cuando está presente o cuando llega a un lugar donde se sabe.
7. **Los encuentros sin nadie mirando.** Si Samir rescata a Tamin como NPC,
   correr el combate completo a escondidas es lo más honesto, pero puede ser
   lento si son muchos. Hay que medirlo; si es lento, se resuelve en resumen
   (§4.3).
8. **La prueba es el mismo juego.** Viajar para que pase el tiempo sirve. La
   versión automática es el mismo recorrido sin pantalla, esperando en vez de
   viajar: prueba lo mismo y no es un sistema aparte.
9. **La apertura de hoy pregunta si el jugador es Ashur.** Habría que
   reescribirla para que pregunte por el mundo. Es el primer ejercicio de la
   doble función: si el jugador es Zulema, Rashak igual tiene que vender a
   Ashur.

**Sigue en** [eventos para un mundo que anda solo](./eventos-para-un-mundo-que-anda-solo.md):
las respuestas del usuario a estas observaciones (2026-12-30) y el diseño de los
eventos.
