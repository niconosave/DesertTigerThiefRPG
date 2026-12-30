# 20. Caminos de infiltración: entrar trepando, saltando, nadando, forzando una cerradura o derribando una puerta

| Campo | Valor |
|---|---|
| Estado | Las versiones 0.4 y 0.5 están aprobadas por el usuario (2026-12-26), con la dificultad de la cerradura cambiada por tipos. Los agregados de la 0.6 también están aprobados |
| Versión | 0.6: derribar puertas y tipos de cerradura (2026-12-26). La 0.5 trajo los caminos de infiltración, las puertas con llave y el cerrajero, la aspillera, la vista en varios niveles y los caminos según el grupo |
| Fecha | 2026-12-26 |
| Diseño | [Caminos de infiltración y lo que el grupo sabe del lugar](../../diseno/caminos-de-infiltracion.md) |
| Desarrollo | [PLAN-2026-102](../../planes/pendientes/2026-12-26-102-caminos-de-infiltracion.md) |
| Desarrolla | Información contextual ([diseño de la base, §8](../../diseno/encuentros-espacio-planes-y-sistemas.md#8-información-contextual)) y notas tácticas ([diseño del combate, §5](../../diseno/combate-comportamientos-peligro-y-temple.md#5-notas-tácticas-del-escenario); [contrato 13, §4](./13-combate-comportamientos-peligro-y-temple.md#4-notas-tácticas)) |
| Resuelve | Visibilidad en la pared y en el agua ([contrato 17, §6.4](./17-acciones-acrobaticas.md#64-todavía-abiertas)); pasar por una ventana ([diseño de escenarios, §4.4](../../diseno/encuentros-generacion-de-escenarios.md#44-adornos-plan-2026-073)) |

**Sobre el nombre.** Hasta la versión 0.4 este documento decía «entrada
escondida». El usuario lo corrigió (2026-12-26): «no es que hay entradas
escondidas, es que hay caminos de infiltración que son identificables para
gente que tiene ojos de aventurero o ojos de ladrón». En el texto tachado
queda el nombre viejo.

## 1. Para qué es este documento

En la prueba del 2026-12-26 el usuario robó la copa del palacio. Los
personajes casi no treparon ni saltaron: entraron por una puerta y los
vieron enseguida.

La idea del usuario, tal cual la dijo:

> «cuando se crea el escenario proceduralmente, nosotros introducir flags
> especiales de infiltración que indiquen que en algún lugar hay un lugar
> escalable donde no suelen verlo los guardias, que hay alguna ventana que
> está alejada de la vista… y que el algoritmo de la inteligencia artificial
> que se infiltra busque estos flags primero antes de intentar encontrar otros
> caminos normales… le estaríamos dejando servido en bandeja los caminos
> sigilosos, que simplemente lo que representa es la capacidad de los
> personajes de encontrar esos caminos. Luego va a ser trabajo de los
> personajes hacer bien los chequeos y lograr infiltrarse sin que nadie los
> vea.»

Aclaración del usuario: los «flags» son la **información contextual ubicada
en el mapa** que ya está en el diseño. Son pistas sobre posiciones o regiones,
que el generador deja sobre lo que construyó. Hoy existen los espacios, las
conexiones, las salidas y las notas tácticas Paso y Rodeo. El diseño ya
preveía tipos nuevos: «posición defendible, ocultamiento, escalada, saltos,
bordes peligrosos o rutas candidatas».

El límite que puso el usuario:

> «yo no quisiera que todos los escenarios se volvieran en una cosa que tiene
> un diseño extraño, armado especialmente para que puedan usar sus
> habilidades de acrobacias, pero que al hacer eso perdieran todo sentido
> común. Pero quizás haya algún que otro lugar donde introducir esas cosas.»

Reglas que el usuario agregó al responder (2026-12-26), tal cual:

- **Representan lo que entienden los personajes.** «La idea es que nosotros
  ponemos estos flags para no tener que calcular toda esa información. Lo que
  estamos haciendo es una especie de resumen en el cual la forma en que
  manejamos las mecánicas del juego está representando la capacidad de los
  personajes para entender su entorno.»
- **Caminos que solo ve un ladrón.** «Hagamos que cuando se arme el diseño
  de los lugares, ya en las recetas que arman los lugares, hayan lugares por
  donde no hay mucha visibilidad del lado de los guardias. Estos lugares van
  a ser marcados con flags que solo van a poder ver personas con la
  característica ladrón.» La idea de fondo: «gente que sea más habilidosa
  como ladrón sabría introducirse por lugares más complejos y difíciles de
  alcanzar, y gente que no es tan habilidosa no».
- **Marcan tendencias, no verdades.** «La idea no es que los flags tengan una
  representación completa y total de las cosas que hacen los guardias, sino
  que nosotros, al armar el escenario, tenemos una idea de cuáles van a ser
  las partes que estén mejor vigiladas y las partes que estén peor
  vigiladas, y las vamos a marcar. Pero eso no quiere decir que estos flags
  sean perfectos y nunca jamás puedan ser detectadas las personas que se
  ingresen por ahí. Los flags simplemente marcan las tendencias de ciertos
  lugares, no una información que va a ser verdadera el 100% de las veces.»
- **Los de ladrón se prefieren.** «Si el grupo puede ver los flags de
  infiltración de ladrones, van a preferir esos a los otros.»

Y en la vuelta siguiente (2026-12-26):

- **Ladrón es la clase.** «No me había dado cuenta que era una clase. En ese
  caso usemos la clase. […] No quiero agregar una característica que se
  llame ladrón.»
- **También hay caminos que ve cualquiera.** «Mi idea es que existan lugares
  que sean flags que sean fáciles de ver. Yo lo que pienso es que cualquier
  persona común y corriente puede identificar que se puede escalar por un
  muro y puede pensar que cuando alguien no está viendo y es de noche,
  entonces sería fácil introducirse. No necesitan tener un entrenamiento
  especial o una profesión especial para saber eso. Claro que no van a tener
  la habilidad de conocimiento de un ladrón con experiencia y por lo tanto no
  van a elegir tan bien, pero tampoco quiere decir eso que van a ser tan
  tontos que no pueden pensar en simplemente saltar por arriba de un muro.»
- **Información ordenada por lo que importa.** «¿No podríamos tener alguna
  forma de ordenar la información que sea fácil de navegar las búsquedas
  según qué tan relevantes les sean? […] Así no tienen que recorrer una lista
  de 100 ventanas y simplemente pueden encontrar las ventanas que son
  relevantes a la situación donde están.» Vale para toda la información de
  contexto, no solo la de infiltración. El ejemplo del usuario: «cada vez que
  empieza un combate en el palacio, lo primero que hacen los personajes es
  empezar a entrar en todas las casas a ver si hay algo adentro».
- **Elegir entre los que conocen, no el más cercano.** «En vez de que los
  personajes simplemente se dirijan a el flag de infiltración que esté más
  cercano, ellos conozcan algunos de estos flags y elijan uno entre esos, no
  simplemente el que esté más cerca, porque quizás el que esté más cerca no
  es tan bueno como los otros.»

Y en la tercera vuelta (2026-12-26), con las citas completas en el
[diseño, §2](../../diseno/caminos-de-infiltracion.md#2-las-reglas-del-usuario):

- **La calle principal.** «Podríamos dar una información de que hay una
  calle principal y esa calle principal se conecta con el palacio.» Sin saber
  todo: «lo que yo esperaría es que esa exploración suceda informada por la
  información contextual».
- **La alcantarilla es de ladrón.** «Pensaría que tiene que ser una de esas
  entradas que son conocidas por un ladrón.»
- **No puede estar siempre vigilada.** «Me llama la atención que en el
  palacio tengan la alcantarilla tan bien vigilada. Quizás hasta esto tenga
  que hacer retoques en la receta de los distintos escenarios.»
- **Formas interesantes de entrar.** «Quisiera que te tomes tu tiempo para ver
  todas las formas interesantes y divertidas que podríamos agregar en cómo se
  arman estos escenarios.» El catálogo está en el
  [diseño, §10](../../diseno/caminos-de-infiltracion.md#10-catálogo-los-caminos-de-cada-receta).
- **Para después, la reunión antes del combate**
  ([diseño, §12.1](../../diseno/caminos-de-infiltracion.md#121-la-reunión-antes-del-combate)).

Y en la cuarta y la quinta vuelta (2026-12-26), con las citas completas en el
diseño, §2, reglas 16 a 24:

- **Aprobado.** «Lo que yo vi lo apruebo»: la versión 0.4, con sus quince
  propuestas.
- **Caminos, no entradas escondidas** (arriba, «Sobre el nombre»).
- **La alcantarilla, con llave.** «Lo que harían normalmente es tener una
  puerta cerrada con llave que dé a la alcantarilla.» Forzarla es un
  chequeo contra la dificultad de la cerradura: «si el chequeo sale bien, se
  abre la puerta, si no, no». Lo puede intentar quien tiene la característica
  nueva **cerrajero**, no la clase: «eso es lo que le daría la capacidad al
  ladrón de poder intentar abrir la puerta que está cerrada». Y «al igual que
  como pasa con la acción de trepar, si falla 3 veces dejan de intentar
  entrar por ahí y van por otro lado».
- **Trepar hasta un techo.** «Quisiera que se pueda trepar hasta un techo.»
- **La aspillera.** «Un nuevo tipo de ventana que está armado de tal forma que
  le permite a alguien disparar flechas a través de él. Pero es demasiado
  angosto para que entre una persona.»
- **Ver en varios niveles, si no pesa.** «Si no resultara ser muy pesado para
  nosotros en el procesamiento que ellos puedan ver en más niveles,
  pongámosle la capacidad para que vean más.»
- **Según quién va en el grupo.** Con guerreros, en el campamento, «no van a
  buscar infiltrarse mucho más que simplemente acercarse lo más posible y
  mandarse al combate»; con un ladrón, «un camino que vaya por la parte de
  atrás del campamento, por donde no los vean». Y: «la forma en que armemos
  estos flags van a crear caminos prehechos que van a ser elegidos por los
  personajes según sus capacidades».
- **Para después:** los elementos escondidos y moverse por los techos
  ([diseño, §12.2 y §12.3](../../diseno/caminos-de-infiltracion.md#12-más-adelante)).

Y en la sexta vuelta (2026-12-26), con las citas completas en el diseño, §2,
reglas 25 a 28:

- **Aprobado.** «Todo lo demás me parece bien»: la versión 0.5, salvo la
  dificultad de la cerradura en palabras.
- **Derribar la puerta.** Un chequeo que «normalmente tiene una dificultad
  alta pero no imposible», y cada intento «genera un ruido que funciona igual
  que cuando alguien da la alarma». Quien lo oye no sabe que hay un enemigo:
  «mira en esa dirección para ver si está sucediendo algo. Quizás hasta lo
  puede ir a investigar». Ser fuerte y llevar una maza dan bono: «con aplicar
  el bono es suficiente».
- **El carcelero.** «Si hay un prisionero, entonces el carcelero va a estar.
  Si no hay un prisionero, no va a estar.»
- **Tipos de cerradura.** En vez de sencilla, buena y muy buena, «nombres
  particulares para tipos de cerraduras»: pestillo, llave con cilindro o con
  doble cilindro, combinación, guardas. Por ahora, uno solo: «más adelante
  agregamos más», con «más conocimientos al ladrón».

## 2. Lo que muestran los registros

Se revisaron los registros de la prueba (2026-12-26, 19:55 a 19:59): el robo
en el palacio, el campamento de Kazir, el rescate de Tamin, el mercader en la
costa, los descampados y Tres travesías.

- **En ninguno el grupo trepó, saltó ni nadó mientras iba en sigilo**
  (infiltrarse, emboscar o salir en silencio).
- Las acrobacias aparecen solo después de ser descubiertos o yendo a la
  carrera. En el palacio hubo seis trepadas, pero recién yendo a la carrera
  por el objetivo. En el campamento de Kazir y en Tres travesías, al asaltar
  o al salir.
- **El robo en el palacio** (217 pulsos):
  1. El grupo entró por el este de la ciudad, en (44,13).
  2. Recorrió casas y un callejón cerca de (36,11–14), y esperó entre los
     pulsos 13 y 20, a unas 16 columnas del palacio.
  3. En el pulso 20 llegó «sin paso oculto», y el jugador eligió ir por el
     objetivo.
  4. ~~Desde ahí treparon casas para acortar camino.~~ Desde ahí treparon
     tapias y cercos bajos, de uno o dos niveles, para acortar camino.
     Corregido al revisar el registro: ninguna trepada llegó a un techo (§3,
     punto 7).
  5. La alarma sonó cuando Tamin abrió la puerta de servicio, en (10,3), y
     lo oyó el Guardia 1.

No hacen falta más partidas para el diagnóstico, porque el código no deja
usar acrobacias en sigilo (§3). Las partidas en la Fortaleza van a servir
después, para ajustar dónde se ponen los caminos.

## 3. Por qué hoy no se trepa en sigilo

No es solo que los escenarios ofrezcan poco: tal como está armado el sigilo,
no puede usar acrobacias.

1. **Las rutas sigilosas no trepan, no saltan ni nadan.** Es a propósito.
   `rutas_sigilosas` (`vigilancia.rs`) saca esos pasos hasta decidir si se ve
   a quien está en la pared o en el agua (contrato 17, §6.4). La razón, según
   el diseño de acrobacias, §8: «para no volver invisible al trepador».
2. **Los guardias solo ven a su misma altura.** `ve`, `a_la_vista` y `cono`
   miran en un plano: alguien colgado de una pared, o nadando a otra altura,
   no se ve. Si hoy se permitiera trepar en sigilo, cada pared sería un camino
   invisible.
3. **Explorar solo va hacia puertas, aberturas y escaleras.** `frontera`
   elige las conexiones entre un espacio conocido y uno desconocido. Ni una
   ventana ni una pared para trepar son conexiones, así que el plan nunca va
   hacia ellas.
4. **Por las ventanas no se pasa, y el palacio no tiene.** La ventana es un
   adorno que no deja pasar (contrato 15, §4.15). El diseño del palacio dice:
   «el muro exterior y las fachadas del primer piso son donde se va a poder
   escalar y entrar por ventanas cuando existan esas reglas. Hasta entonces
   no hay ventanas ni se trepa».
5. **El avance del sigilo se mide caminando.** `medir_avance` y `camino_a`
   (`sigilo.rs`) recorren solo pasos de caminar. Un camino que pasa por una
   ventana parecería no avanzar, y el plan terminaría en «sin paso oculto».
6. **La guardia se para en la alcantarilla.** Los guardias se reparten como
   cartas (`generacion/analisis.rs`). Los primeros van a las entradas:
   `puestos_de_entradas` pone un centinela en cada acceso caminable entre un
   espacio del recinto y uno de afuera. En el palacio la alcantarilla no es
   del recinto, así que la reja entre ella y el calabozo es una de esas
   entradas. En un rescate, además, el carcelero (`puestos_de_accesos` del
   calabozo) cuida todos los accesos del calabozo, y la reja es uno. En el
   gran puerto la alcantarilla sí es del recinto, y el centinela va a la
   escalera del callejón.
7. **No se trepa hasta arriba de un piso.** Para trepar, la pared tiene que
   ser muro o tierra hasta arriba (`pared_que_sostiene` y
   `columna_pared_bajo`, `mundo/terreno.rs`). Si el tope es un piso, como el
   techo de una casa, el camino de ronda sobre la muralla del fuerte o la
   loma del campamento, nadie puede subir. El diseño de acrobacias, §4.1, ya
   dice que desde la parte superior de la pared se «puede pasar al techo».

## 4. La propuesta

### 4.1. La nota «camino de infiltración»

Un tipo nuevo de información contextual, como Paso y Rodeo:

| Nota | Qué dice |
|---|---|
| **Camino de infiltración** | Estas casillas forman un camino de afuera hacia adentro por donde, según cómo está armado el lugar, se vigila poco. |

Lo que guarda:

- las casillas en orden, desde donde empieza (afuera) hasta donde se llega
  (adentro);
- el espacio donde empieza y el espacio donde se llega;
- el recinto al que lleva y para qué sirve: entrar (§4.1 bis);
- para qué ojos es: de aventurero o de ladrón;
- qué tan vigilado suele estar, en palabras (§4.3) *(agregado mío)*;
- un nombre para los registros, por ejemplo «ventana de los aposentos» o
  «muralla norte» *(agregado mío)*.

Qué hace falta para pasarlo no se guarda aparte: sale de sus casillas. Si una
cruza una puerta con la llave echada, ~~hace falta un cerrajero~~ hay que
forzarla con un cerrajero o derribarla (§5.4).

Como toda nota, no ocupa lugar, no tapa y no se recoge. **No autoriza nada**:
cada trepada, salto, brazada o cerradura pasa por su regla y su tirada. Si
sirve en ese momento lo deciden las rutas sigilosas, que ya prevén qué van a
mirar los guardias. Es la división del diseño: la nota responde «¿dónde
buscar?», y lo que pasa con las fichas, «¿sirve ahora?».

**Marca una tendencia** (regla del usuario): la receta la pone donde, por cómo
armó el lugar, espera que haya poca vigilancia. No calcula lo que van a hacer
los guardias. A veces un guardia va a mirar justo ahí, y a quien entra lo van a
poder descubrir.

**Quién lo conoce** (regla del usuario: «de la misma manera que cualquier
información de contexto»). Hoy el grupo sabe de una puerta cuando descubrió el
espacio desde donde se cruza. Con un camino de infiltración pasa lo mismo: el
grupo lo conoce cuando descubrió el espacio donde empieza.

**Para ojos de aventurero y para ojos de ladrón** (reglas del usuario). Hay
dos clases de caminos:

- **De aventurero:** los ve cualquiera, como una puerta. Son los que se le
  ocurren a una persona común: un muro que se puede trepar, una ventana~~, la
  alcantarilla~~. La alcantarilla es de ladrón (regla del usuario, tercera
  vuelta).
- **De ladrón:** lugares por donde casi no se ve del lado de los guardias,
  más complejos o difíciles de alcanzar. El grupo los conoce solo si alguno de
  sus miembros es de la clase Ladrón, y los prefiere a los de aventurero. Que
  alcance con uno del grupo es lectura mía de «si el grupo puede ver los
  flags».

Sobre la clase:

- Es la clase «Ladrón» del catálogo de clases (`content/base/clases.ron`:
  espada y escudo chico). No se agrega ninguna característica nueva para
  esto: un personaje es ladrón si su archivo tiene esa clase, igual que hoy
  Ashur tiene «caballero». Cerrajero sí es una característica, pero para
  forzar cerraduras (§5.4), no para conocer caminos.
- Un personaje tiene una sola clase, así que Ashur no puede ser también
  ladrón.
- Hoy ningún personaje del contenido es ladrón. Para probar hay que ponerle
  la clase a alguien del grupo, y eso también le cambia el equipo.
- ~~Falta decidir si hay también entradas comunes o si todas son de ladrón
  (§9).~~ Decidido: hay de aventurero y de ladrón.

### 4.1 bis. La información, ordenada por lugar y para qué sirve

**El problema** (ejemplo del usuario): en el palacio, lo primero que hace el
grupo es entrar a todas las casas. Hoy, para explorar (`busqueda`,
`frontera`), el grupo junta todas las puertas que conoce hacia lugares que
no vio y va a la más cercana. No sabe que lo que importa es el palacio, así
que la casa de al lado le parece tan buena como el palacio, y está más cerca.

Para la computadora, revisar una lista de cien ventanas no es lento. El
problema es que el grupo no sabe cuáles le importan.

**Propuesta** *(agregado mío, a partir del pedido del usuario)*:

1. **Cada información de contexto dice a qué recinto pertenece y para qué
   sirve.** El recinto es lo que las recetas ya llaman «asentamiento»: el
   palacio, el fuerte, el campamento, el recinto del puerto. Hoy la receta lo
   arma para poner a los guardias y después se pierde: el encuentro pasa a
   guardarlo. Así, un camino de infiltración es «del palacio, para entrar».
   Más adelante, una ruta de escape sería «del palacio, para salir». Con los
   espacios y las puertas pasa lo mismo: un espacio es del palacio o no, y
   una puerta entre la calle y el palacio es una entrada del palacio.
2. **El grupo sabe a qué recinto vino.** Es información oficial, como la que
   usa el generador: la copa es del gobernante, y el palacio es de él. Es la
   primera de las pistas que el usuario dejó para más adelante (2026-12-17):
   que al atacar a alguien el grupo tenga información de dónde podría estar.
   Sin recinto, como en un descampado, todo sigue como hoy.
3. **El grupo busca por recinto y para qué.** Para entrar mira solo los
   caminos del recinto adonde vino, nunca las ventanas de las casas.
4. **Explorar no entra a las casas** cuando el grupo sabe a qué recinto vino.
   Explora las calles y lo que es del recinto, pero no los lugares privados
   que no son del recinto. ~~Lo demás sigue igual: entre lo que queda, va a lo
   más cercano.~~ Aprobado por el usuario (2026-12-26).
5. **Adónde lleva cada puerta, y el orden** *(agregado mío, para la calle
   principal del usuario; aprobado)*. El grupo sabe, de cada puerta o boca de
   calle que ve, si lleva al recinto, a una calle principal o a un lugar
   privado, sin saber qué hay adentro. La receta marca las calles
   principales: las que llegan al recinto. Desde afuera del recinto, el grupo
   explora primero las calles principales, después el recinto por sus
   puertas y después lo demás público. Desde adentro, primero el recinto. En
   cada paso, lo más cercano. Ver el
   [diseño, §3 y §4](../../diseno/caminos-de-infiltracion.md#3-lo-que-el-grupo-sabe-del-lugar).

### 4.2. Dónde lo deja cada receta

Solo donde la receta ya tiene, con sentido común, ese tipo de lugar. Nada se
construye solo para que haya un camino; donde el plano no lo da, no hay.

La lista de lugares es un agregado mío, que el usuario aprobó («cada
escenario va a tener flags listando dónde hay una ventana, dónde
infiltrarse»). Hay tres excepciones que no son mías: las ventanas del palacio,
que ya prevé su diseño, el techo de la casa vecina y el camino por detrás del
corral, que son ejemplos del usuario.

La receta elige el lugar con lo que sabe de su propio plano. Los puestos de la
guardia van a las entradas que se caminan (las puertas, los portones, los
puentes), cerca del jefe y del tesoro. Por eso, «lejos de las puertas» es su
idea de dónde se vigila menos.

| Receta | Camino de infiltración | Ojos | Qué hace falta |
|---|---|---|---|
| Palacio | Una ventana del primer piso que da a una calle lateral: trepar la fachada y entrar | De aventurero | Ventanas en las fachadas del primer piso (las prevé su diseño) y la regla de §5.2 |
| Palacio | La alcantarilla que ya existe, de la calle al subsuelo | ~~Común~~ De ladrón (regla del usuario) | ~~Nada nuevo: se camina~~ Se camina y se fuerza o se derriba la reja, que pasa a tener llave (§5.4). La guardia deja de pararse en la reja, salvo el carcelero en un rescate (§11.2) |
| Palacio en la ciudad | El techo de una casa vecina y el salto al palacio (ejemplo del usuario) | De ladrón | Solo si la calle y las alturas lo permiten. Se mide al implementar y no se fuerza |
| Fuerte | Un tramo de muralla lejos de las torres y de la puerta: trepar al camino de ronda | De aventurero | Nada nuevo en el plano |
| Campamento cavado | Un tramo del barranco o del foso lejos de los puentes: bajar y subir trepando, o cruzar nadando | De aventurero | Nada nuevo en el plano |
| Campamento elevado | Una barranca lejos de los pasos: trepar un nivel | De aventurero | Nada nuevo en el plano |
| Campamento | Por detrás del corral: cruzar la barrera detrás del corral y trepar su cerco (ejemplo del usuario) | De ladrón | Nada nuevo en el plano |
| ~~Gran puerto~~ | ~~La alcantarilla que ya existe, y un tramo del muro del recinto lejos del portón~~ | ~~Común~~ | ~~Nada nuevo en el plano~~ |
| Gran puerto | La alcantarilla que ya existe | De ladrón (regla del usuario) | Deja de ser parte del recinto, como en el palacio, y suma una reja con llave donde sube al malecón (§11.12) |
| Gran puerto | Un tramo del muro del recinto lejos del portón, que da a un depósito | De aventurero | Nada nuevo en el plano |

Qué es de aventurero y qué es de ladrón es un agregado mío, con el criterio
del usuario. De aventurero es lo que se le ocurre a cualquiera: un muro, una
ventana~~, una alcantarilla~~. De ladrón es lo que casi no se ve del lado de
los guardias, o cuesta más alcanzar. Los caminos de ladrón del fuerte, del
campamento y del puerto se definen al armar cada receta, con el mismo
criterio, y van al documento antes del código.

Las calles y los barrios sin recinto no llevan caminos de infiltración en
esta versión.

El catálogo completo, con los caminos que agregaron las versiones 0.4 y 0.5,
la palabra de cada uno y qué va en la primera entrega, está en el
[diseño, §10](../../diseno/caminos-de-infiltracion.md#10-catálogo-los-caminos-de-cada-receta).
Esta tabla queda como estaba, con las correcciones tachadas.

~~**Comprobación al generar** *(agregado mío)*. Después de apostar a los
guardias, una entrada escondida queda solo si ningún puesto fijo ve sus
casillas, con la regla de visibilidad de §5.1. Las rondas pueden pasar cerca:
así se entiende «donde no suelen verlo los guardias». El grupo espera a que
pase la ronda, como ya hace hoy.~~ Descartada: la nota marca una tendencia,
no lo que hacen los guardias (regla del usuario, §1). Si un guardia mira justo
ahí, las rutas sigilosas lo prevén: el grupo espera y, si no se abre el paso,
prueba otro camino (§4.3).

### 4.3. Cómo lo usa la IA que se infiltra

La regla del usuario: **la IA que se infiltra busca primero los caminos de
infiltración, antes de intentar los caminos normales.**

Para que funcione hacen falta cuatro detalles *(agregados míos)*:

1. **La meta.** Mientras el grupo no haya entrado por un camino de
   infiltración, la meta del plan Infiltrarse es el comienzo de un camino del
   recinto adonde vino. ~~Va a la conocida más cercana. Si conoce entradas de
   ladrón, va a la más cercana de esas (regla del usuario: las prefiere).~~
   Elige entre los que conoce, y no simplemente el más cercano (regla del
   usuario). Si todavía no conoce ninguno, explora (§4.1 bis), y en cuanto
   descubre el espacio donde empieza uno, lo suma a los que conoce. Del otro
   lado, el plan sigue como hoy: explora o va por el objetivo.

   **Cómo elige** *(agregado mío; aprobado)*. Cada camino trae de la receta
   una palabra de qué tan vigilado suele estar:

   - «a veces vigilado»;
   - «poco vigilado»;
   - «casi nunca vigilado».

   El grupo elige el menos vigilado de los que conoce y puede pasar y, entre
   iguales, el más cercano. Primero van los que se pasan en silencio, y
   después los que hay que derribar (§5.4) *(agregado mío, versión 0.6)*. Los
   de ladrón son siempre «casi nunca vigilado».
   Así se cumplen las dos reglas del usuario: con un ladrón, el grupo los
   prefiere; sin ladrón, elige peor, porque no los conoce. Como toda
   tendencia, la palabra no es una garantía (§4.1).

   **Según quién va en el grupo** (regla del usuario, quinta vuelta). Los
   caminos son prehechos: los arma la receta. Lo que cambia con el grupo es
   cuáles conoce (los de ladrón, solo con un ladrón) y cómo pasa (~~uno con
   llave, solo con un cerrajero que puede actuar~~ una puerta con llave, en
   silencio con un cerrajero o con ruido derribándola, más fácil para alguien
   fuerte o con maza, §5.4). El ejemplo
   del usuario, un rescate en el campamento: un grupo de guerreros cruza la
   barrera por un camino de aventurero y va hacia el rehén por el medio del
   campamento, hasta que lo ven; con un ladrón, entra por detrás del corral
   ([diseño, §5](../../diseno/caminos-de-infiltracion.md#5-según-quién-va-en-el-grupo)).

   **Elige una vez** *(agregado mío; aprobado)*: decide con lo que sabe en
   ese momento y no cambia de idea en el camino. Si ese no sale, elige otro
   con lo que sepa entonces.
2. **Acrobacias solo ahí.** En sigilo se trepa, se salta y se nada solo sobre
   las casillas del camino de infiltración que se está usando. En el resto,
   el sigilo sigue caminando como hoy. Así el grupo no trepa cualquier pared,
   y las rutas siguen siendo baratas. Lo mismo con las puertas con llave: el
   grupo solo fuerza o derriba la del camino elegido.
3. **El avance cuenta ese camino.** Medir el avance incluye los pasos del
   camino de infiltración.
4. **Si no sale, el siguiente.** El camino se descarta y se prueba el
   siguiente en dos casos: si vence la espera (una ronda que no se va) o si
   alguien del grupo ya no puede pasar (tres fallos seguidos trepando,
   saltando, forzando la cerradura o derribando la puerta). Sin caminos para
   probar, se sigue por
   los caminos normales. Recién ahí puede llegar «sin paso oculto».

   **Si el grupo queda partido** *(agregado mío; aprobado)*: los que ya
   entraron al recinto siguen con el plan adentro, y los demás van a otro
   camino.

El grupo pasa junto, uno detrás de otro: no se separa solo. Mandar a uno
solo a colarse sigue siendo una idea del usuario anotada para un plan propio.

### 4.4. Lo que no cambia

- Las rutinas de los guardias siguen caminando.
- Después de la alarma, las rutas son las de hoy, que ya trepan, saltan y
  nadan. Una puerta con llave sigue siendo, para el grupo, una pared (§5.4).
- ~~A quien camina por un techo se lo sigue viendo solo desde su misma
  altura.~~ Con la vista en varios niveles (§5.1, forma A), a quien camina
  por un techo se lo ve también desde otras alturas. Con la forma B, solo
  desde la suya.
- Emboscar y Salir en silencio no usan caminos de infiltración en esta
  versión.

## 5. Reglas que hacen falta

### 5.1. Visibilidad de quien está en la pared o en el agua

Hoy es invisible para quien está a otra altura.

**Decisión del usuario (2026-12-26):** «se puede ver de igual forma a alguien
que está trepando o nadando. No se vuelven invisibles al nadar».

**Pedido del usuario (cuarta vuelta):** «¿Crees que ralentizaría mucho todo si
les damos la capacidad de ver en varios niveles? Si no resultara ser muy
pesado para nosotros en el procesamiento que ellos puedan ver en más niveles,
pongámosle la capacidad para que vean más.»

**Forma A, en varios niveles** (la pedida; se prueba primero). Quien mira ve
lo que tiene en su cono aunque esté más arriba o más abajo, si ningún muro,
piso o puerta cerrada tapa la línea. Ejemplos:

- un centinela en el camino de ronda ve a quien cruza el terreno de
  enfrente, y también a quien trepa la muralla por afuera, si lo tiene
  adelante y una almena no lo tapa;
- desde la loma del campamento se ve el anillo de abajo;
- un guardia en la calle ve a quien trepa una fachada de esa calle;
- un guardia en un puente ve a quien nada en el foso, si lo tiene en su cono;
- un guardia en el patio no ve a quien trepa el muro por afuera, porque el
  muro está en el medio;
- nadie ve a través de un piso: desde la calle no se ve el primer piso por
  adentro, y al pie de un muro alto queda un ángulo muerto para quien está
  arriba.

**Forma B, la proyección** (la de la versión 0.4; queda de respaldo). Se lo ve
como si estuviera parado al pie de la pared o a la orilla. Un guardia lo ve
si, a su propia altura, ve esa misma columna. Ejemplos:

- un guardia en la calle ve a quien trepa una fachada de esa calle;
- un guardia en el patio no ve a quien trepa el muro por afuera, porque el
  muro está en el medio;
- un centinela en el camino de ronda ve a quien trepa la muralla por afuera,
  debajo de él, si mira hacia ese lado;
- un guardia en un puente ve a quien nada en el foso, si lo tiene en su cono.

Con la forma B, a quien camina más abajo no se lo ve (§8, punto 5).

**Cuánto costaría la forma A** (estimación, sin medir). Hoy un cono revisa un
cuadrado de 15 × 15 casillas a la altura de quien mira, y traza la línea
hasta las que caen en el cono. La forma A revisa las mismas columnas, pero en
cada una todas las alturas donde alguien puede estar: una sola en el
campamento y el descampado, dos o tres en el palacio, el fuerte y el puerto.
La línea tiene los mismos pasos. Un cono costaría entre dos y tres veces más
en los mapas con pisos, y casi lo mismo en los demás. Los conos se recuerdan
por casilla y mirada (`pizarra.conos`) y solo se vuelven a calcular cuando
cambia una puerta, así que el costo extra se paga sobre todo la primera vez.

En la última medición de la previsión (PLAN-2026-089, etapa 5), la vigilancia
costaba 1,5 de los 8,2 ms del pulso en el palacio y 0,7 de los 7,3 ms en las
calles. Si se triplicara, el pulso del palacio subiría de un 20 a un 35 % en
el peor caso; con los conos recordados debería ser bastante menos. Esos
números son de antes de las acrobacias, así que se vuelve a medir.

**Cómo se decide** *(agregado mío)*. Se implementa la forma A y se mide con
`medicion_pulsos` contra el commit anterior. Si el pulso medio sube menos de
un 15 % en el palacio, el fuerte y el gran puerto, queda. Si sube más, se
revierte, se implementa la forma B y la medición va al usuario.

**Descubrir lugares, a la propia altura** *(agregado mío)*. Con las dos
formas, el grupo sigue descubriendo espacios (`asomarse`) mirando a su propia
altura. Es lo que más casillas revisa en cada pulso, y la regla del usuario
habla de ver a las personas.

~~**Alternativa:** dejar la regla de hoy, en la que trepar o nadar esconde. No
se recomienda: el usuario quiere que los chequeos importen («hacer bien los
chequeos y lograr infiltrarse sin que nadie los vea»).~~ Descartada por el
usuario.

### 5.1 bis. La alarma al ver a alguien trepando

**Pedido del usuario:** «deberíamos hacer que ver a alguien trepando la pared
del palacio dé una alarma. Pero no quiero hacer esto ahora, si nos va a
costar. Solo si fuera fácil de hacer». También preguntó si ver a alguien
entrar saltando ya da la alarma, porque adentro del palacio verlos alcanza.

**Cómo funciona hoy la alarma** (`alarma_en`, `vigilancia.rs`). Un guardia
que ve al grupo da la alarma en dos casos:

- si tiene razones para desconfiar del grupo por quién es, como la enemistad
  con el gobernante: en ese caso, en cualquier lugar;
- si no, solo cuando lo ve en un lugar privado.

Públicos son solo las calles, las plazas y el amarre de la ciudad, fuera del
recinto. Por eso:

- **Adentro del palacio, a quien ven lo descubren.** Lo mismo en cualquier
  lugar del fuerte o del campamento, que no tienen lugares públicos. Entrar
  saltando no necesita una regla propia: al caer adentro, verlo ya da la
  alarma.
- **Quien trepa la fachada del palacio está sobre la calle**, porque la calle
  cuenta como pública hasta arriba. Una vez que se lo pueda ver (§5.1), verlo
  ahí no daría la alarma.

**Propuesta fácil** *(agregado mío; el usuario no la objetó)*: ver a alguien
colgado de una pared da la alarma, también sobre la calle. Es una condición
más en `alarma_en`. Vale para cualquier pared de la ciudad, también la de una
casa. Hacerlo solo para la pared del palacio cuesta más: hoy el juego no sabe
de quién es cada pared.

### 5.2. Pasar por una ventana

El diseño de escenarios ya dice: «Pasar trepando queda para cuando exista
escalar».

~~**Propuesta:** pasar por una ventana es un paso de trepar, con la misma
tirada. Va de la pared de afuera al piso de adentro, o al revés. Si la tirada
falla, la ficha se cae del lado en el que estaba. Caminando, por una ventana
se sigue sin pasar.~~

**Decisión del usuario (2026-12-26):** «para introducirse por una ventana no
se hace un chequeo de trepar». La razón: «no quiero que al intentar fallar
introducirse a la ventana se puedan caer, y tampoco quiero que se queden
trabados haciendo demasiados intentos». Entonces:

- trepar la fachada hasta la ventana sigue siendo trepar, con su tirada en
  cada nivel;
- meterse por la ventana es un paso sin tirada: va de la pared de afuera al
  piso de adentro, o al revés, y no puede fallar;
- caminando, por una ventana se sigue sin pasar.

La regla vale solo para el adorno Ventana. ~~El antepecho de la galería de
tiro del fuerte, que «deja tirar pero no pasar», hoy usa el mismo adorno
(`fuerte.rs`, `p.ventana`). Pasa a ser un adorno propio, que se ve igual y no
deja pasar *(agregado mío, obligado por la regla)*.~~

**La aspillera** (regla del usuario, cuarta vuelta). La galería de tiro del
fuerte está separada del zaguán por aspilleras, que el diseño de escenarios
describe como «un antepecho que deja tirar pero no pasar». Hoy usan el mismo
adorno que la ventana (`fuerte.rs`, `p.ventana`), así que la regla nueva las
dejaría pasar. Pasan a ser lo que pidió el usuario: «un nuevo tipo de ventana
que está armado de tal forma que le permite a alguien disparar flechas a
través de él. Pero es demasiado angosto para que entre una persona». Por la
aspillera se ve, como por la ventana, y no se pasa. Tirar flechas queda para
cuando haya armas a distancia. Tiene su propio carácter, para que se note que
no se pasa *(agregado mío)*.

### 5.3. Quién conoce los caminos de infiltración

~~**Propuesta (recomendada):** el grupo las conoce desde el comienzo. Es la
lectura literal de «servido en bandeja» y de «la capacidad de los personajes
de encontrar esos caminos».~~

~~**Alternativa:** el grupo conoce una entrada escondida recién cuando ve el
lugar donde empieza. Con esta regla, la IA no iría a buscarlas, porque
explorar solo va hacia las puertas. Podría pasar al lado sin usarlas nunca.~~

**Decisión del usuario (2026-12-26):** «se van a conocer de la misma manera
que cualquier información de contexto». Ver §4.1: el grupo conoce un camino
cuando descubrió el espacio donde empieza, igual que una puerta, ~~y los de
ladrón solo si alguien del grupo es ladrón~~ y las entradas especiales solo si
alguien del grupo conoce las de ese lugar (el ladrón en un lugar civilizado; el
hostigador o el bandido en el campo; ver el
[contrato 21, §4](./21-preparacion-antes-del-combate.md#4-lo-que-sabe-el-grupo)).
La preocupación de la alternativa
no aplica: el grupo descubre las calles y los alrededores del recinto
mientras explora, y en cuanto conoce un camino va hacia él (§4.3).

### 5.4. Puertas con llave: forzar o derribar

**Reglas del usuario** (cuarta y sexta vuelta, citas completas en el
[diseño, §2](../../diseno/caminos-de-infiltracion.md#2-las-reglas-del-usuario),
reglas 17 a 20, 25, 26 y 28): la alcantarilla tiene una puerta con llave;
forzarla es un chequeo contra la dificultad de la cerradura; si sale, se abre,
y si no, no; lo intenta quien tiene la característica cerrajero; con tres
fallos, el grupo va por otro lado. También se puede derribar la puerta: un
chequeo de dificultad alta pero no imposible, con bono por ser fuerte y por
llevar una maza; cada golpe hace un ruido que llega como el grito de alarma y
hace que los guardias vayan a mirar, sin enterarse. Las cerraduras tienen
tipos, y por ahora hay uno solo.

**La cerradura**

- Una puerta puede tener cerradura, con la llave echada o no. Sin cerradura, o
  ya forzada, es una puerta como hoy.
- ~~**La dificultad, en palabras** *(agregado mío)*: «cerradura sencilla»,
  «cerradura buena» o «cerradura muy buena». Los umbrales usan el dado de
  trepar y saltar (sale si el dado de 20 da el umbral o más): sencilla 6,
  que sale tres veces de cada cuatro; buena 11, una de cada dos; muy buena
  16, una de cada cuatro. Con tres intentos, la sencilla se abre casi
  siempre, la buena casi nueve veces de cada diez y la muy buena casi seis de
  cada diez.~~ Reemplazada por tipos (regla del usuario).
- **El tipo** (regla del usuario). Por ahora, uno: la **cerradura de guardas**
  *(elección mía, entre los del usuario: es la más antigua, la de los
  palacios y las fortalezas, y la que se abre con ganzúa)*. Su umbral, con el
  dado de trepar y saltar (sale si el dado de 20 da el umbral o más), es 11:
  una vez de cada dos y, con tres intentos, casi nueve de cada diez
  *(agregado mío)*. Los otros tipos, y los conocimientos del ladrón para
  enfrentarlos, quedan para después (§7).
- **La llave** *(agregado mío; aprobado)*. Los del lugar abren la puerta como
  cualquiera: tienen la llave. La cerradura frena solo al grupo.
- **Dónde hay en esta versión.** La reja de la alcantarilla del palacio y una
  reja nueva donde la alcantarilla del gran puerto sube al malecón
  *(agregado mío, aprobado: la regla dice «normalmente»)*. Las dos tienen
  cerradura ~~buena y sencilla~~ de guardas.

**Forzarla**

- **Quién.** Solo una ficha con la característica cerrajero. Es *lectura
  mía*, aprobada, de «le daría la capacidad… de poder intentar».
- **El intento.** Lleva un pulso, como una trepada. Si sale, la puerta se
  abre. Si no, sigue cerrada y no pasa nada más.
- **Tres fallos.** Los fallos seguidos se cuentan como al trepar: vuelven a
  cero al moverse. Con tres, esa ficha ya no la intenta, y el plan descarta
  el camino (§4.3).
- **El ruido** *(agregado mío; aprobado)*. Forzar no hace ruido. Cuando se
  abre, la puerta suena como cualquier puerta que se abre, y la oyen los
  guardias que hoy la oirían.

**Derribarla**

- **Quién.** Cualquiera (regla del usuario).
- **El umbral** *(números míos)*: 17, una vez de cada cinco. Ser fuerte suma
  4 al dado, y llevar una maza, otros 4, como el bono de «navegante» en los
  chequeos del viaje. Con uno de los dos, sale dos veces de cada cinco; con
  los dos, tres de cada cinco. Con tres intentos: la mitad de las veces, casi
  ocho de cada diez y más de nueve de cada diez.
- **El ruido de cada golpe** (regla del usuario). Salga o no, se oye hasta
  `ALCANCE_GRITO`, el alcance del grito de alarma, con la misma propagación
  que hoy usan los ruidos (`propagar_ruido`: las puertas cerradas lo
  amortiguan). Quien lo oye hace lo que hoy hace con una puerta (`oir`): se
  vuelve, va a mirar, mira alrededor y vuelve a su rutina. No se entera del
  grupo: eso pasa recién si lo ve. *Lectura mía*: como un grito, el golpe
  despierta a quien duerme dentro de ese alcance, no solo a los pocos pasos de
  `RUIDO_DESPIERTA`.
- **Tres fallos** *(agregado mío)*. Como al forzar: con tres seguidos, esa
  ficha ya no la intenta, y el plan descarta el camino.
- **La puerta derribada** *(agregado mío)*. Queda abierta para siempre: no se
  puede cerrar ni trabar.
- **Golpear cuando no hay nadie cerca** *(agregado mío)*. Las rutas sigilosas
  ya toman abrir una puerta que oiría un guardia como quedar a su vista. El
  golpe se toma igual, con el alcance del grito: el grupo espera a que el
  guardia se aleje antes de golpear (§11.7).

**Quién abre y qué camino se elige**

- **Quién abre** *(agregado mío)*. Si el plan tiene un cerrajero que puede
  actuar, fuerza él. Si no, derriba el más apto: el de más bono y, entre
  iguales, el más cercano, como `mas_apto` en los chequeos del viaje. Los
  demás esperan detrás.
- **Primero en silencio** *(agregado mío)*. El plan elige primero entre los
  caminos que se pasan sin ruido (sin puerta con llave, o con una que se
  fuerza) y después entre los que hay que derribar. Es una excepción a
  propósito a «los de ladrón se prefieren»: golpear una reja delata más que
  trepar una pared.
- **Las rutas del grupo** *(agregado mío; aprobado)*. Para el grupo, una
  puerta con la llave echada es una pared, salvo la del camino elegido. Así
  no la intenta explorando ni yendo a la carrera. ~~Y el plan no elige un
  camino con llave si no tiene un cerrajero que pueda actuar.~~ Con derribar,
  cualquier grupo puede pasar la del camino elegido.

**Son acciones del encuentro.** El juego ya tiene «acciones particulares» con
chequeos (`acciones/particulares/chequeos.rs`: andar, cabalgar, navegar,
provisiones y forrajeo), con una dificultad, un dado de 20 y bonos por
característica, y que eligen al más apto. Forzar y derribar usan esa misma
idea, pero como acciones del encuentro, por pulsos, igual que trepar: «al
igual que como pasa con la acción de trepar».

## 6. Inventario del código

En el orden del encuentro: generación, conocimiento, vista de los guardias,
plan, rutas y reglas.

| Pieza | Dónde | Qué pasa |
|---|---|---|
| Recetas | `generacion/recetas/palacio.rs`, `fuerte.rs`, `campamento.rs`, `gran_puerto.rs` | **Cambian:** anotan sus caminos de infiltración, para qué ojos es cada uno ([diseño, §10](../../diseno/caminos-de-infiltracion.md#10-catálogo-los-caminos-de-cada-receta)) y dónde esperan poca vigilancia. El palacio suma ventanas en las fachadas del primer piso, la llave de la reja y sus calles principales; el gran puerto saca la alcantarilla del recinto y le suma una reja con llave; el fuerte usa la aspillera (§11.12); el campamento suma el camino por detrás del corral |
| Ventana | `generacion/plano.rs` (`ventana`); adorno `Ventana` (`Porte::Mueble`) | **Cambia:** se pasa de la pared al piso sin tirada (§5.2); caminando sigue sin pasarse. ~~El antepecho del fuerte pasa a ser un adorno propio~~ La aspillera es un adorno nuevo (`adornos.rs`, `content/base/adornos.ron`) |
| Puertas | `mod.rs` (`ClaseElemento::PuertaManual`), `puertas.rs`, `reglas/mod.rs` (moverse contra una puerta cerrada la abre), `generacion/plano.rs` (`puerta`) | **Cambian:** la puerta puede tener cerradura, de un tipo, y quedar derribada. ~~Moverse contra una con la llave echada es forzarla, si es cerrajero~~ El que abre la fuerza o la derriba; los demás esperan (§11.7) |
| Fichas | `mod.rs` (`Ficha`), `generacion/colocacion.rs` (lee las características, como `orgulloso` y `disciplinado`) | **Cambian:** la ficha sabe si es cerrajera y si es fuerte, y cuenta sus fallos forzando y derribando, como trepando. La maza ya está en su equipo |
| Ruidos | `vigilancia.rs` (`propagar_ruido`, `oir`, los ruidos de cada pulso: hoy una puerta y una liberación) | **Cambian:** suman el golpe a una puerta, con el alcance del grito, que despierta a quien duerme en todo ese alcance (§11.7) |
| Características | `content/base/caracteristicas.ron` | **Cambia:** suma «cerrajero» |
| Lo que deja la receta | `Plano` (puntos, conexiones, `asentamiento`) | **Cambia:** guarda los caminos, con sus ojos y su palabra de vigilancia, las calles principales y las cerraduras. El giro y el reflejo (`transformar`) mueven las casillas de los caminos |
| Análisis | `generacion/analisis.rs` (roles, `accesos`, puestos) | ~~**Queda:** los puestos siguen en los accesos que se caminan. La receta cuenta con eso para elegir dónde se vigila menos~~ **Cambia:** ningún puesto fijo en el cruce de un camino de ladrón, salvo el carcelero (§11.2). Los demás puestos siguen en los accesos que se caminan, y la receta cuenta con eso |
| ~~Comprobación~~ | ~~`generacion/mod.rs`, después de `apostar`~~ | ~~**Nueva:** descarta las entradas escondidas que ve un puesto fijo~~ Descartada (§4.2) |
| Ladrón en el grupo | `generacion/mod.rs` y `colocacion.rs`, donde ya se lee la clase de cada personaje | **Cambia:** el encuentro guarda si alguien del grupo es de la clase Ladrón. El archivo de clases dice cuál es (`content/base/clases.ron`, `desert-tiger-app/src/clases.rs`, `equipo.rs`) |
| Validación | `validar_geometria` | **Cambia:** rechaza los caminos con casillas donde nadie puede estar, con espacios que no existen o con pasos que las reglas no dan (§11.2) |
| Contexto | `ContextoLocal` (junto a `pasos`) | **Cambia:** guarda el recinto (los espacios del asentamiento, que hoy se pierden al terminar de generar), las calles principales y los caminos de infiltración, cada uno con su recinto y para qué sirve |
| Conocimiento | `conocimiento.rs` (`asomarse`, `espacios_descubiertos`) | **Queda:** un camino se conoce cuando está descubierto el espacio donde empieza (§5.3). Se suma el filtro de ~~los de ladrón~~ las entradas especiales (contrato 21, §4), el grupo sabe a qué recinto vino (§4.1 bis) y adónde lleva cada puerta (§11.3). `asomarse` sigue mirando a su propia altura (§5.1) |
| Lo que recuerda el grupo | `mundo/perspectiva.rs` (las puertas recordadas) | **Cambia:** la cerradura va con la puerta recordada. Para las rutas del grupo, una puerta con la llave echada es una pared~~, salvo la del camino elegido~~ hasta que se abre (§11.7) |
| Vista de los guardias | `vigilancia.rs` (`ve`, `a_la_vista`, `cono`, la previsión y la memoria de lo visto) | **Cambian:** regla de §5.1. Forma A: `ve` y `cono` miran en varios niveles, y todo lo que usa `ve` la toma sin cambios. Forma B, si la A pesa: el cono suma las columnas de pared y de agua a la altura de quien mira, y los que miran fichas pasan a `ve_ficha` (§11.4) |
| Alarma | `vigilancia.rs` (`alarma_en`, `privada`) | **Cambia** ~~si se confirma §5.1 bis~~: colgado de una pared da la alarma también sobre la calle (§11.5) |
| Rutas sigilosas | `vigilancia.rs` (`rutas_sigilosas`) | **Desaparece** el filtro que saca trepar, saltar y nadar. **Cambia** por: esos pasos, y la puerta con llave, solo sobre el camino en uso |
| Elección de rutas | `espacio.rs` (`mapa_rutas`, `ClaveRutas`) | **Cambia:** la clave de las rutas guardadas incluye qué camino está en uso |
| Plan Infiltrarse | `direccion/planes/infiltrarse.rs` (`decidir_infiltrarse`, `cambio_infiltrarse`) | **Cambia:** primero el camino de infiltración (§4.3), entre los que puede pasar. Guarda en el plan el elegido y los descartados (`PlanLocal`, §11.10) |
| Reparto de encargos | `direccion/reparto.rs` (`encargo_explorar`) | **Cambia:** se suma el encargo de ir al camino (§11.10) |
| Explorar | `direccion/comportamientos.rs` (`tipo_generico`, `frontera_exploracion`, `busqueda`, `frontera`) | ~~**Queda:** sigue por puertas y aberturas, después de la entrada escondida~~ **Cambia:** si el grupo sabe a qué recinto vino, no entra a lugares privados que no son del recinto (§4.1 bis). ~~Lo demás queda: puertas y aberturas, la más cercana~~ Sigue por puertas y aberturas, con el orden de §4.1 bis, punto 5 (§11.9) |
| Avance y espera | `direccion/planes/sigilo.rs` (`metas_sigilosas`, `camino_a`, `medir_avance`, `plazo_de_espera`, `sin_paso_oculto`) | **Cambian:** la meta es el camino de infiltración, el avance cuenta sus pasos y, si vence la espera, se descarta y se prueba el siguiente |
| Trepar, saltar y nadar | `reglas/desplazarse.rs` | ~~**Quedan;**~~ **Cambian:** se suma el paso por la ventana, sin tirada; el borde de un piso sobre un muro o la tierra se agarra (§11.8, en `mundo/terreno.rs`); y el incapacitado junto a una pared deja de «caerse» (hallazgo 11 de la revisión) |
| Amueblar | `generacion/amueblar.rs` | **Cambia:** respeta las casillas de los caminos, como los umbrales |
| Rutinas de los guardias | `vigilancia.rs` | **Quedan** caminando |
| Emboscar y Salir en silencio | `direccion/planes/` | **Quedan** |
| Registros | `encuentro-*.log` | **Cambian:** nombran el camino al que va el grupo y cuentan los intentos de forzar y de derribar. La narración dice «pasa por la ventana», «fuerza la cerradura» y «golpea la puerta» (`desert-tiger-app/src/sesion/ataque.rs`) |

Al aprobarse, se actualizan con tachado el diseño de acrobacias (§8, «el
sigilo queda caminable»), el contrato 17 (§6.4), el contrato 15 (§4.15) y el
diseño de escenarios (el palacio «preparado para más adelante» y §6).
También el diseño de acrobacias, §4.2 (trepar hasta arriba de un piso), y el
diseño de escenarios, §4.4 (la ventana deja pasar, y la aspillera es un adorno
propio) y §4.2 (lo que el palacio, el fuerte y el campamento dejaban para «más
adelante», y la reja con llave de la alcantarilla).

## 7. Fuera de alcance

- Bajar con una cuerda por una ventana (el diseño del palacio lo deja para más
  adelante).
- Caminos de infiltración en calles y barrios sin recinto.
- ~~Ver a quien camina por un techo desde otra altura.~~ Entra con la forma A
  de la vista (§5.1); con la forma B, sigue afuera.
- Ruido al caerse.
- Mandar a uno solo a colarse (idea del usuario, plan propio).
- Que el jugador elija por cuál camino ir, o caminos de ida sin vuelta como
  elección (idea del usuario, plan aparte).
- Otras notas ordenadas por recinto, como las rutas de escape: el orden de
  §4.1 bis las prevé, pero no se hacen ahora.
- Salir en silencio por el camino por el que se entró, por ejemplo con el
  rehén. Hoy Salir en silencio no usa caminos (§4.4); en la prueba del
  campamento se va a ver si hace falta.
- Pistas más finas de dónde está el objetivo dentro del recinto.
- La reunión antes del combate (idea del usuario, para después:
  [diseño, §12.1](../../diseno/caminos-de-infiltracion.md#121-la-reunión-antes-del-combate)).
- Los elementos escondidos: pasajes, puertas disfrazadas de pared y
  compuertas en el piso, que un ladrón descubre (idea del usuario, para
  después: [diseño, §12.2](../../diseno/caminos-de-infiltracion.md#122-elementos-escondidos)).
- Moverse por los techos al huir, y guardias peores para trepar que el grupo
  (idea del usuario, para después:
  [diseño, §12.3](../../diseno/caminos-de-infiltracion.md#123-por-los-techos)).
- Tirar flechas por una aspillera: no hay armas a distancia.
- Los otros tipos de cerradura (pestillo, llave con cilindro o con doble
  cilindro, combinación) y los conocimientos del ladrón para enfrentarlos
  (idea del usuario, para después:
  [diseño, §12.4](../../diseno/caminos-de-infiltracion.md#124-más-tipos-de-cerradura)).
- Derribar fuera del camino elegido, por ejemplo al huir: ahí, una puerta con
  llave sigue siendo una pared para el grupo (§5.4).
- Puertas más o menos firmes para derribar: por ahora todas cuestan lo mismo.
- La segunda entrega del catálogo, después de la prueba jugable
  ([diseño, §10.5](../../diseno/caminos-de-infiltracion.md#105-primera-entrega)).
- Nadar hasta el gran puerto desde afuera: hoy el agua no llega afuera del
  muro.
- ~~Ver desde arriba lo de abajo (§8, punto 5).~~ Entra con la forma A
  (§5.1).

## 8. Problemas aparte encontrados en la revisión

1. **Guardias que «se caen» sin moverse.** Un guardia incapacitado en el piso,
   al lado de una pared, «se cae» de su casilla a la misma casilla en cada
   pulso. En el registro del palacio pasa 116 veces con el Guardia 1 y 89 con
   el Guardia 2. Causa y arreglo, sin código todavía: hallazgo 11 de la
   [revisión de acrobacias](./revision-acrobacias-2026-12-26.md).
2. **El grupo trabado en la ciudad** antes de llegar al palacio, entre los
   pulsos 13 y 20. Al usuario ya le pasó varias veces. Queda anotado para
   mirarlo después en el [contrato 14, §9](./14-planes-con-logica-propia-y-decisiones.md#9-errores-registrados-para-mirar-después).
3. **No se trepa hasta arriba de un piso** (§3, punto 7). Se arregla en este
   plan, porque la muralla del fuerte y la loma lo necesitan (§11.8), y el
   usuario lo pidió: «quisiera que se pueda trepar hasta un techo».
4. **El barranco del campamento no tiene fondo.** La receta lo llena de aire
   hasta z 0 (`Casilla::Hueco`, `rellenar_sobre(.., 0)`). En z 0 no hay piso
   (`suelo_regla` pide `z > 0`) ni pared, así que quien cae ahí, por un salto
   fallido, quedaría sin poder moverse. ~~A verificar con una prueba.~~ Si se
   confirma, el arreglo va a su documento antes de usar el barranco como
   camino. **Confirmado (2026-12-27, prueba `caer_al_barranco_del_campamento`):**
   en el campamento de la semilla 3, 152 columnas del barranco no tienen
   ningún lugar donde pararse, y desde el fondo no sale ningún paso: quien cae
   queda atrapado. ~~Por eso el campamento con barranco no tiene caminos de
   infiltración (§11.12); el arreglo queda pendiente con su documento.~~
   **Arreglado (2026-12-27, pedido del usuario: «el zanjón no debería ser tan
   profundo, sí debería tener un piso»):** el zanjón baja dos niveles y tiene
   tierra en el fondo; se cruza bajando y trepando del otro lado, y tiene su
   camino de infiltración, «zanjón», de aventurero. Por detrás del corral
   sigue sin ir con el zanjón. La prueba exploratoria se borró: el camino del
   zanjón, armado con los pasos reales en 16 semillas, ya muestra que se baja
   y se sale.
5. **Desde arriba no se ve lo de abajo.** `ve` pide la misma altura
   (`vigilancia.rs`, `q.z != desde.z`). Un centinela en el camino de ronda no
   ve a quien cruza el terreno despejado frente a la muralla, y en la loma
   del campamento no se ve el anillo de abajo. Con la forma B de §5.1 se ve a
   quien trepa, pero no a quien camina más abajo. ~~Queda para un plan
   propio.~~ Lo resuelve la forma A (§5.1), si la medición la deja.
6. **Encontrado al implementar el paso 10 (2026-12-27): quien carga a alguien
   planeaba trepadas.** Las reglas no dejan trepar ni saltar a quien carga a
   alguien, pero su ruta sí las usaba. Con más lugares para trepar, en una
   partida de prueba un portador quedó esperando para siempre al pie de una
   pared. **Arreglado:** la ruta de quien carga a alguien no trepa ni salta,
   ni se cuelga para pasar una ventana, como dicen las reglas
   (`espacio.rs`, `recorrer_fisicas`; la clave de las rutas guardadas suma si
   carga a alguien).
7. **Encontrado al implementar el paso 10: colgado de una pared, nadie le
   puede pegar.** El contacto entre alturas distintas es solo por escaleras
   (`terreno::contacto`), así que quien está colgado es intocable. En un
   campamento, el jefe que huía se colgó de la pared del corral y se quedó
   ahí: bajar lo exponía más, y el grupo no tenía desde dónde atacarlo.
   **Regla nueva** *(agregado mío, ~~a confirmar~~ confirmado por el usuario el 2026-12-27; si se complica, se vuelve a que espere, porque colgarse no pide chequeo)*: colgado de una pared no se
   espera; si hay un paso, se da (`reparto.rs`, los pasos sueltos). Pelear
   con alguien colgado queda para un diseño propio.
8. **Deuda técnica: el campo de salida supone que todo paso tiene vuelta.**
   `campo_salida` (`amenaza.rs`) busca desde los bordes con los pasos de cada
   casilla, como si se pudieran recorrer al revés. Un salto es de un solo
   sentido, así que puede marcar como cerca de la salida un lugar desde el
   que no se llega. Calcularlo con los pasos al revés, armados para todo el
   tablero, duplicó el tiempo por pulso, y se descartó por ahora.
9. **Un mueble detrás de la ventana trababa al grupo** (paso 15, rescate de
   Rima en Zarabad). Las ventanas de la planta baja de las casas se pasan
   desde el paso 8. Para sus rutas, el grupo cuenta con lo que recuerda, y
   adentro de una casa que no vio no sabe de muebles. Una ruta entraba por la
   ventana y el mapa real la rechazaba en cada pulso, porque detrás había un
   mueble: quien iba a cargar al herido quedaba quieto para siempre.
   Arreglado como los umbrales: `amueblar` deja libres los dos lados de cada
   ventana (confirmado por el usuario el 2026-12-27). Sigue abierto, para otro plan, que el grupo nunca se entera de lo
   que no ve: si otra cosa le cierra un paso que cree libre, puede pasar lo
   mismo.

10. **Segunda prueba jugable (2026-12-27): el grupo descartaba la loma del
    campamento sin haber fallado nada.** Dos causas, arregladas:
    - El grupo recordaba las casillas de los caminos solo al descubrir un
      espacio nuevo. En el campamento, el terreno de afuera ya se conoce al
      empezar, y la loma no estaba en su memoria: llegaba al pie y no veía
      cómo subir. Ahora las recuerda al empezar y en cada pulso
      (`recordar_terreno`).
    - En Emboscar, quien ya había subido volvía a bajar hacia el mirador y se
      cruzaba con el que subía. Ahora, mientras el grupo entra por un camino,
      Emboscar decide como Infiltrarse (los que entraron siguen adentro); con
      todos adentro, vuelve a emboscar.
    Prueba: `emboscar_en_el_campamento_sube_por_la_loma`. En 10 semillas del
    campamento elevado en ladera, ninguna descarta la loma (antes, todas).
11. **Deuda técnica: el avance no cuenta un rodeo** (segunda prueba
    jugable). Si para llegar al camino hay que rodear, la distancia no baja
    durante unos pulsos, vence la espera (4 pulsos) y el plan ofrece «sin paso
    oculto», aunque el grupo se esté moviendo. Pasó en 1 de 10 semillas del
    campamento. Vale para todos los planes sigilosos (`paso_confuso`,
    `plazo_de_espera`). No urgente. Revisado el 2026-12-27: contar como avance
    el solo moverse no sirve (el grupo podría ir y venir para siempre); queda
    en [deuda técnica](../../pendientes/deuda-tecnica.md).
12. **Ya conocido: el grupo trabado explorando la ciudad** antes de llegar al
    palacio (punto 2): volvió a pasar en la segunda prueba jugable. Va y
    viene entre calles hasta que se ofrece «sin paso oculto»; retirarse y
    volver lo arregla porque cambia la suerte. Sigue anotado en el contrato
    14, §9.
13. ~~**Pendiente de presentación:** forzar una cerradura y derribar una
    puerta se muestran con una línea de texto, sin pausa ni efecto propio,
    igual que trepar. Va con la etapa de presentación dramática.~~
    **Hecho (2026-12-27, pedido del usuario).** Se cuentan en dos tiempos,
    como el paso en silencio junto a un guardia:
    - **El intento** (`ClaseEfecto::IntentoPuerta`). Hay una pausa con la frase
      del intento y el cartel «…». Con la ganzúa suenan piezas finas de metal
      contra el cerrojo (`SonidoCombate::Ganzua`). Al derribar, se oye quien
      toma aire y se prepara para el golpe (`Esfuerzo`). Mientras tanto, la
      puerta se sigue viendo cerrada aunque ya se haya abierto
      (`puertas_por_abrir`).
    - **El resultado** (`PuertaCede`):
      - la cerradura cede: el pestillo y las bisagras (`PuertaAbre`);
      - la cerradura no cede: no suena;
      - la puerta se rompe: la madera que se parte y los pedazos que caen
        (`PuertaRota`);
      - la puerta aguanta: un solo golpe grave (`GolpeSordo`).

    *(Agregados míos: los carteles «¡Clic!», «No cede», «¡Crac!» y «¡Pum!».
    También el sonido de la puerta que se abre, porque no había ninguno; y
    que la cerradura que no cede no suene.)*

## 9. Decisiones abiertas

1. ~~Visibilidad en la pared y en el agua (§5.1).~~ Decidida: se los ve igual
   que a cualquiera.
2. ~~Pasar por una ventana (§5.2).~~ Decidida: sin tirada.
3. ~~Quién conoce las entradas escondidas (§5.3).~~ Decidida: como cualquier
   información de contexto, y los de ladrón solo con un ladrón en el grupo.
4. ~~**¿Hay entradas comunes además de las de ladrón?** Las dos lecturas que
   admite lo que dijo el usuario:~~
   - ~~**Dos clases.** Las comunes las ve cualquiera; las de ladrón, solo con
     un ladrón en el grupo, y se prefieren. Para repartirlas, propongo
     *(agregado mío)* usar lo que cuesta pasar, que es lo que dice «lugares
     más complejos y difíciles de alcanzar». Comunes: las que se caminan o se
     nadan, sin tiradas, como la alcantarilla o cruzar el foso nadando. De
     ladrón: las que se trepan o se saltan, como la ventana del palacio, la
     muralla del fuerte o el salto desde un techo.~~
   - ~~**Una sola clase.** Todas las entradas escondidas son de ladrón. Sin un
     ladrón, el grupo entra por los caminos de siempre, como hoy.~~

   ~~En las dos, un grupo sin ladrón no trepa en sigilo. Hoy ningún personaje
   tiene la característica (§4.1).~~

   Decidida: hay dos clases, para ojos de aventurero y para ojos de ladrón
   (§4.1). Se descartó repartir por lo que cuesta pasar: «cualquier persona
   común y corriente puede identificar que se puede escalar por un muro». Ser
   ladrón es tener la clase Ladrón del catálogo.
5. **La alarma al ver a alguien trepando** (§5.1 bis): queda la propuesta
   fácil, para cualquier pared de la ciudad. El usuario no la objetó; si la
   quiere solo para el palacio, o para después, se cambia.
6. ~~**La información ordenada por recinto y para qué sirve, y explorar sin
   entrar a las casas** (§4.1 bis): propuesta nueva, a aprobar.~~ Aprobada
   por el usuario (2026-12-26).
7. ~~**Cómo elige entre las entradas que conoce** (§4.3): propuesta nueva, a
   aprobar.~~ Aprobada por el usuario (2026-12-26).
8. ~~**Las propuestas nuevas de la versión 0.4:** son quince, y están juntas
   en el diseño, §11. A aprobar.~~ Aprobadas por el usuario (2026-12-26):
   «Lo que yo vi lo apruebo».
9. ~~**Las propuestas nuevas de la versión 0.5:** son once, y están juntas
   en el diseño, §13. A aprobar.~~ Aprobadas por el usuario (2026-12-26):
   «Todo lo demás me parece bien», salvo la dificultad en palabras, que pasa
   a tipos de cerradura.
10. **Las propuestas nuevas de la versión 0.6:** son ocho, y están juntas en
    el [diseño, §13](../../diseno/caminos-de-infiltracion.md#13-lo-que-agregué-para-aprobar).
    A aprobar.

## 10. Pruebas y criterios de aceptación

Solo las críticas:

- La visibilidad. Con la forma A: un centinela en el camino de ronda ve a
  quien cruza el terreno de enfrente, y uno en el patio no ve a quien trepa el
  muro por afuera. Con la forma B: un guardia en la calle ve a quien trepa la
  fachada de esa calle, y uno en el patio no ve a quien trepa el muro por
  afuera.
- La ventana: se pasa de la pared de afuera al piso de adentro sin tirada, y
  ~~el antepecho del fuerte~~ la aspillera no deja pasar. Una sola prueba, en
  un plano chico.
- Trepar hasta arriba de un piso: se sube al techo de una casa de un piso.
- La puerta con llave, en un plano chico: un cerrajero la abre cuando sale la
  tirada; quien no es cerrajero no la fuerza, pero la derriba cuando sale la
  suya, y queda abierta; cada golpe lo oye un guardia al alcance del grito,
  que va a mirar sin dar la alarma; con tres fallos seguidos, el plan
  descarta el camino; un guardia la abre como cualquier puerta.
- El palacio se genera con ~~al menos una entrada escondida en la mayoría de
  las semillas~~ ventanas en todas las semillas~~, y ninguna queda a la vista
  de un puesto fijo~~. La alcantarilla es de ladrón, su reja tiene llave y
  ningún guardia queda fijo en la reja~~, tampoco en un rescate~~, salvo el
  carcelero en un rescate.
- Con una semilla fija, una infiltración en el palacio entra por un camino de
  infiltración, sin alarma hasta estar adentro.
- Sin un ladrón en el grupo, el plan no va a los caminos de ladrón; con un
  ladrón, si conoce uno, lo elige. ~~Sin un cerrajero, no elige uno con
  llave.~~ Sin un cerrajero, uno con llave va después de los que se pasan en
  silencio, y lo derriba el más apto.
- Si sabe a qué recinto vino, el grupo no entra a explorar las casas, y desde
  afuera va primero a las calles principales.
- El giro y el reflejo mueven los caminos con el plano: se suma a la prueba
  que ya existe (`girar_y_reflejar_mueven_todo_junto`).
- El incapacitado junto a una pared no produce una caída (hallazgo 11).
- La validación de los caminos corre en cada generación, así que las pruebas
  de generación que ya existen la cubren: no hace falta una prueba aparte.
- La medición de pulsos y el banco de combate no empeoran respecto de hoy,
  salvo lo que se acepte para la vista (§5.1).
- Prueba jugable del usuario: robar en el palacio y en la Fortaleza, y
  también en el gran puerto, y rescatar en un campamento con guerreros solos
  y con un ladrón.

## 11. Diseño técnico

En el orden del encuentro: datos, generación, conocimiento, vista, alarma,
reglas, exploración, plan, registros y recetas.

### 11.1. Datos nuevos

**La nota**, `CaminoDeInfiltracion`, en `notas.rs`, junto a `PasoTactico`:

| Campo | Qué guarda |
|---|---|
| `id: IdCamino` | Su número, como `IdPaso` |
| `nombre: String` | Para los registros: «ventana de los aposentos», «alcantarilla», «poterna» |
| `casillas: Vec<Posicion>` | El camino en orden, de afuera hacia adentro. Cada par seguido es un paso de las reglas: caminar, puerta, trepar, saltar, nadar o ventana |
| `desde: IdEspacio` | El espacio de la primera casilla, afuera del recinto |
| `hacia: IdEspacio` | El espacio de la última, del recinto |
| `para: ParaQue` | `Entrar`. Más adelante, `Salir` para las rutas de escape |
| `ojos: Ojos` | `Aventurero` o `Ladron` |
| `vigilancia: Vigilancia` | `AVeces`, `Poco` o `CasiNunca`, en palabras para los registros |

**El contexto**, en `ContextoLocal` (`mod.rs`), junto a `pasos`:

- `recinto: BTreeSet<IdEspacio>`: lo que hoy es `Plano.asentamiento`, que se
  pierde al terminar de generar;
- `calles_principales: BTreeSet<IdEspacio>`;
- `caminos: Vec<CaminoDeInfiltracion>`.

**El plano**, en `Plano` (`generacion/plano.rs`): `caminos` y
`calles_principales`, que llena la receta. `transformar`, que usan `girar` y
`reflejar`, mueve las casillas de los caminos como mueve `puntos` y el
recorrido de las conexiones.

**El encuentro**: `ladron_en_el_grupo: bool`. Se calcula al generar, después
de `colocacion::fichas`: es verdad si alguna ficha aliada tiene la clase del
ladrón en `clase_personaje`.

**Las clases**: `ClasesPersonaje` (`equipo.rs`) suma
`ladron: Option<IdClasePersonaje>`. El archivo `content/base/clases.ron` dice
cuál es con una línea, `ladron: "ladron"`, junto a `sin_clase`, igual que ya
dice cuáles son las clases de los guardias en `participantes`. La lee
`desert-tiger-app/src/clases.rs`. Si falta, ninguna clase es la del ladrón.

**La cerradura**: `ClaseElemento::PuertaManual` suma
`cerradura: Option<Cerradura>` y `derribada: bool`. ~~Con `Cerradura {
dificultad: Dificultad, echada: bool }` y `Dificultad` igual a `Sencilla`,
`Buena` o `MuyBuena`.~~ `Cerradura { tipo: TipoCerradura, echada: bool }`, con
`TipoCerradura` igual a `DeGuardas` por ahora. Su nombre, «cerradura de
guardas», y su umbral, 11, salen del tipo, como cada arma da su clave en
`equipo.rs`. Va en la puerta, y no en una lista aparte, para que el grupo la
recuerde junto con la puerta: `mundo/perspectiva.rs` copia los elementos
recordados. `Plano::cerradura(puerta, tipo)` la pone, con la llave echada.
`transformar` no la toca, porque mueve la puerta.

**El cerrajero y el fuerte**: `content/base/caracteristicas.ron` suma
`(clave: "cerrajero", nombre: "Cerrajero", descripcion: "Sabe forzar
cerraduras: puede intentar abrir una puerta con la llave echada.")`. `Ficha`
suma `cerrajero: bool`, que `colocacion.rs` llena con `tiene("cerrajero")`,
como `orgulloso`, y `fallos_forzando: u8`, como `fallos_trepando`. Los
guardias genéricos no son cerrajeros. Para derribar, `Ficha` suma también
`fuerte: bool`, con `tiene("fuerte")`: hoy «fuerte» solo queda como
`ataque: 2`, y derribar no tiene que depender del ataque. La comprobación de
`mod.rs` que compara cada ficha con su personaje lo suma. Y
`fallos_derribando: u8`. La maza ya está en el equipo (`equipo.armas()`).

**El plan**: `PlanLocal` suma `ingreso`, con dos cosas:

- `elegido: Option<IdCamino>`: el camino que el plan está usando;
- `descartados: BTreeSet<IdCamino>`: los que ya no prueba.

No hace falta guardar quién pasó: pasó quien ya está en un espacio del
recinto.

**Las reglas**: `ClasePaso` (`mundo/terreno.rs`) suma `Ventana`, de un pulso.
`Intento` suma el paso por la ventana, `Forzar(IdElementoLocal)` y
`Derribar(IdElementoLocal)`. `Suceso` suma `Ventana { ficha, desde, hasta }`,
`CerraduraForzada { ficha, elemento }`, `CerraduraResiste { ficha, elemento }`
y `GolpeAPuerta { ficha, elemento, derribada: bool }`. `RechazoPuerta` suma
`ConLlave` y `Derribada`, para quien quiere cerrar una puerta derribada.

~~**El adorno**: `adornos.rs` suma `Antepecho`, de porte `Mueble`, como hoy la
ventana. `content/base/adornos.ron` suma su carácter y su color, los mismos de
la ventana, para que se vea igual. `Plano::antepecho` arma la casilla igual que
`Plano::ventana`, pero con este adorno.~~

**El adorno**: `adornos.rs` suma `Aspillera`, de porte `Mueble`, como hoy la
ventana: deja ver y no deja pasar. `content/base/adornos.ron` suma
`(clave: "aspillera", nombre: "Aspillera", caracter: "┊", color: "cian")`.
`Plano::aspillera` arma la casilla igual que `Plano::ventana`, pero con este
adorno.

### 11.2. Generación

En el orden de `generacion/mod.rs`:

1. **La receta** llena `caminos`, `calles_principales` y las cerraduras,
   además del `asentamiento` que ya llena (§11.12).
2. **Amueblar** (`amueblar.rs`) reserva las casillas de los caminos y las de
   alrededor, como hoy reserva los umbrales. Así ningún mueble ni planta tapa
   una ventana o el canal de la alcantarilla.
3. **Colocar las fichas**: después se calcula `ladron_en_el_grupo`.
4. **Armar el encuentro**: el recinto, las calles principales y los caminos
   pasan al contexto, como hoy pasan los pasos (`contexto.pasos =
   analisis.pasos`).
5. **El análisis** (`analisis.rs`): `puestos_de_entradas` y
   `puestos_de_accesos` saltean el acceso que contiene el cruce de un camino
   de ladrón. El cruce es el par de casillas seguidas de la cadena donde se
   pasa de un espacio que no es del recinto a uno que sí: la reja del
   palacio, el paso de la poterna, la reja de la alcantarilla al malecón. El
   filtro va en el reparto de puestos y no en `accesos`, para que lo demás que
   cuenta accesos, como las rondas de paso, no cambie. ~~Vale para todos los
   roles: entradas, guardaespaldas, tesoro y calabozo.~~ Vale para las
   entradas, los guardaespaldas y el tesoro. El carcelero (`puestos_de_accesos`
   del calabozo, que solo se reparte con prisioneros) sigue cuidando todos los
   accesos del calabozo, también la reja *(agregado mío, lectura de la regla
   del usuario: «si no hay ningún prisionero»)*.
6. **La validación**: `validar_caminos`, junto a `validar_pasos`
   (`notas.rs`), dentro de `validar_geometria`. Un camino es válido si:
   - su número no se repite y tiene al menos dos casillas;
   - `desde` y `hacia` existen, `desde` no es del recinto y `hacia` sí;
   - la primera casilla es de `desde` y la última de `hacia`, y en las dos se
     puede estar parado;
   - cada par seguido es un paso de las reglas: `terreno::pasos` de la
     primera da la segunda. Es el mismo criterio que usan las rutas
     (contrato 19). Una puerta con cerradura cuenta como puerta;
   - si es de ladrón, su palabra es `CasiNunca`.

   Si no, `ErrorGeometria::ReferenciaInvalida`, como las notas de hoy.

### 11.3. Conocimiento

- **`caminos_conocidos()`**, nueva, en `conocimiento.rs`: los caminos para
  entrar cuyo `desde` está en `espacios_descubiertos`; los de ladrón, solo
  con `ladron_en_el_grupo`. Se calcula con lo que ya se sabe: no hay memoria
  nueva. Como `espacios_descubiertos` solo crece, lo que se conoce también.
- **`adonde_lleva(espacio)`**, nueva: `Recinto`, `CallePrincipal`, `Publico`
  o `Privado`. Sale de `contexto.recinto`, de `calles_principales` y de
  `publicos`, que ya está en el encuentro. Es información de contexto: se usa
  también para los espacios todavía sin descubrir que asoman en la frontera.
- **`con_llave(camino)`**, nueva: la puerta de la cadena que tiene la llave
  echada, si hay una. Sale de las casillas del camino y de las puertas
  recordadas.
- `espacios_descubiertos` empieza como hoy, con el espacio de la entrada.

### 11.4. La vista

**Forma A, en varios niveles** (se implementa primero y se mide):

- **`ve(desde, mirada, q)`** deja de pedir `q.z == desde.z`. Pide:
  - que la diferencia de altura no pase de `ALCANCE_VISTA`, como la
    distancia de lado;
  - el cono de 90° visto desde arriba, como hoy;
  - la línea libre en tres dimensiones: `linea_libre_3d`, que además de lo
    que hoy tapa (`opaca`: muro, sólido, puerta cerrada o adorno alto) cuenta
    los pisos (`Celda::Suelo`) que la línea atraviesa. Así nadie ve a través
    de un piso, y al pie de un muro alto queda un ángulo muerto.
- **`cono(desde, mirada)`** recorre las mismas columnas que hoy y, en cada
  una, solo las alturas donde alguien puede estar: parado, colgado o nadando.
  Esas alturas se juntan una vez por mapa con las marcas del grafo
  (`M_SUELO`, `M_PARED` y `M_SUPERFICIE`). El caché de conos
  (`pizarra.conos`) no cambia de clave.
- **Todo lo que usa `ve`** pasa a ver en varios niveles sin cambios: la
  alarma por ver y por ruido, `pudo_ver` (`direccion/lectura.rs`),
  `diagnostico.rs`, la previsión, la memoria de vigilancia y, a través de las
  casillas vigiladas, las rutas sigilosas.
- **`a_la_vista`**, que solo usa `asomarse` para descubrir espacios, sigue a
  la propia altura *(agregado mío)*.

**Forma B, la proyección** (la de la versión 0.4; solo si la A pesa
demasiado):

- **`ve_ficha(desde, mirada, f)`**, nueva, en `vigilancia.rs`, junto a `ve`.
  Si `f` está colgada (en la pared y sin piso) o nadando, mira con `ve` la
  casilla de su misma columna a la altura `desde.z`. Si no, es `ve` como hoy.
- **Quién la usa**: todo lo que mira fichas, no casillas. La alarma por ver
  (`vigilancia.rs`), la alarma por ruido y por lo que se hace, `pudo_ver` en
  `direccion/lectura.rs`, lo que ve el grupo (`conocimiento.rs`) y
  `diagnostico.rs`. Los conos y la previsión miran casillas y siguen con `ve`.
- **La previsión** (`prever_vigilancia`): además de las casillas vigiladas,
  arma por pulso las **columnas vigiladas**, las que cada guardia ve a su
  propia altura. Solo cuenta las columnas donde alguien puede colgarse o
  nadar, que se juntan una vez por mapa con las marcas del grafo (`M_PARED`
  sin `M_SUELO`, y `M_SUPERFICIE`). El caché de conos (`pizarra.conos`) las
  guarda por guardia y postura. No se filtran por lugar privado: colgado se da
  la alarma en cualquier lado (§11.5).
- **Las rutas sigilosas**: una casilla de pared o de agua está vigilada en el
  pulso `t` si su columna lo está.

**La medición** (§5.1): la forma A, con `medicion_pulsos` contra el commit
anterior. Si el pulso medio sube menos de un 15 % en el palacio, el fuerte y
el gran puerto, queda. Si no, se revierte el commit, se implementa la B y los
números van al usuario.

### 11.5. La alarma

`alarma_en(f, p)`: a lo de hoy (`desconfian` o `privada(p)`) se suma
«`p` está en la pared y sin piso». Es la versión fácil de §5.1 bis.

### 11.6. La ventana y la aspillera

- **`transicion_ventana(t, a, b)`**, nueva, en `mundo/terreno.rs`, junto a
  `transicion_salto`:
  - `a` y `b` a la misma altura y a dos casillas en línea recta, sin diagonal;
  - en la casilla del medio, el adorno `Ventana`;
  - `a` y `b` con `apoyado_transitable`, y al menos una de las dos con piso.
- **`ventanas(t, p)`**: las cuatro direcciones.
- **`terreno::pasos`** suma las ventanas, con `ClasePaso::Ventana`. El grafo
  (`mundo/grafo.rs`) las toma de ahí, sin reglas propias (contrato 19).
- **Resolución** (`reglas/desplazarse.rs`), como un salto que siempre
  aterriza: sin tirada, ocupa el destino, las mismas reacciones, y deja
  `Suceso::Ventana`. Quien carga a alguien no se cuelga: pasa solo si hay
  piso de los dos lados.
- ~~**El antepecho**: el fuerte usa `Plano::antepecho` en la galería de tiro.
  Como su adorno no es `Ventana`, la regla no lo ve.~~
- **La aspillera**: el fuerte usa `Plano::aspillera` en la galería de tiro.
  Como su adorno no es `Ventana`, la regla no la ve.

### 11.7. Puertas con llave: forzar o derribar

- **Moverse contra la puerta** (`reglas/mod.rs`, donde hoy moverse contra una
  puerta cerrada pasa a `Abrir`). Si la puerta tiene la llave echada y quien
  se mueve es del grupo (`aliado`), ~~pasa a `Forzar` si es cerrajero y no
  llegó a `MAX_FALLOS` forzando; si no, a `Esperar`~~ pasa a `Esperar`. El que
  abre no se mueve contra ella: su comportamiento pide `Forzar` o `Derribar`
  (§11.10).

  Los del lugar la abren como hoy. Un `Abrir` del grupo sobre una puerta con
  la llave echada se rechaza con `RechazoPuerta::ConLlave`.
- **Forzar** (fase de puertas, `puertas.rs`, junto a `Abrir`). Pide contacto
  con la puerta, como abrir, ser cerrajero y no haber llegado a `MAX_FALLOS`
  forzando. La tirada es la de trepar: `sortear(azar, 20) + 1` contra el
  umbral del tipo (~~sencilla 6, buena 11, muy buena 16~~ de guardas, 11).
  - Si sale: `echada` pasa a falso, la puerta se abre con `cambiar_puerta`,
    queda `Suceso::CerraduraForzada` y `fallos_forzando` vuelve a cero. Al
    abrirse, la oyen los guardias que hoy oyen una puerta (`puertas_oidas`).
  - Si no: queda `Suceso::CerraduraResiste` y `fallos_forzando` suma uno.

  Forzar no hace ruido. Una cerradura forzada queda abierta: si después se
  cierra la puerta, se abre como cualquiera.
- **Derribar** (fase de puertas, junto a `Forzar`). Pide contacto con la
  puerta y no haber llegado a `MAX_FALLOS` derribando. La tirada es como la de
  los chequeos del viaje (`resolver_chequeo`): `sortear(azar, 20) + 1`, más 4
  si la ficha es `fuerte` y 4 si lleva una maza, con 20 como tope, contra 17.
  - Si sale: la puerta queda abierta y `derribada`, sin cerradura, queda
    `Suceso::GolpeAPuerta { derribada: true }` y `fallos_derribando` vuelve a
    cero. No suma el ruido de abrir una puerta: ya está el del golpe.
  - Si no: queda `Suceso::GolpeAPuerta { derribada: false }` y
    `fallos_derribando` suma uno.
  - Cerrar una puerta derribada se rechaza con `RechazoPuerta::Derribada`.
- **El ruido del golpe** (`vigilancia.rs`, en la lista de ruidos del pulso,
  junto a `PuertaCambiada` y `Liberado`). Cada `GolpeAPuerta` es un ruido en
  la puerta con alcance `ALCANCE_GRITO` (8 pasos, con `propagar_ruido`). Lo
  oye quien hoy oiría una puerta, y hace lo mismo: `oir` y `Suceso::Oye`. A
  diferencia de los demás ruidos, despierta a quien duerme en todo el alcance,
  no solo hasta `RUIDO_DESPIERTA` *(lectura mía)*. Nadie se entera del grupo
  por el golpe: recién si lo ve.
- **El tope**: `fallos_forzando` y `fallos_derribando` vuelven a cero al
  moverse sin fallar, como `fallos_trepando` (`reglas/mover.rs`). Con
  `MAX_FALLOS` (tres), esa ficha ya no lo intenta.
- **Las rutas del grupo** (`mundo/perspectiva.rs`): una puerta recordada con
  la llave echada es una pared~~, salvo la del camino elegido, que es una
  puerta cerrada como hoy~~, también la del camino elegido: el que abre va al
  pie de la puerta, sin cruzarla, y cuando la abre deja de tener la llave
  echada y las rutas pasan por ella como por cualquier puerta. Así no hace
  falta que la ruta sepa cuál es el camino elegido *(cambio al implementar,
  2026-12-27: el mismo resultado con menos piezas)*. Las rutas de los del
  lugar no cambian.
- **Las rutas sigilosas** tratan el golpe como hoy tratan abrir una puerta que
  un guardia oiría: «como quedar a su vista: viene a mirar». Es la misma
  cuenta (`puertas_oidas`), con el alcance del grito para la puerta que hay
  que derribar. Así el grupo espera a que el guardia se aleje antes de
  golpear *(agregado mío)*.

### 11.8. Trepar hasta arriba de un piso

Pedido del usuario: «quisiera que se pueda trepar hasta un techo».

- En `mundo/terreno.rs`, una función `agarrable(t, q)`: muro o sólido, como
  hoy, **o piso que está sobre un muro o un sólido**. La usan
  `pared_que_sostiene` y `columna_pared_bajo` en vez de `es_pared_celda`.
- **Qué cambia**: se sube al techo de las casas, al camino de ronda, a la
  loma y a las barrancas de la ciudad, y se sale trepando del barranco. Los
  pisos de adentro no cambian, porque abajo tienen aire.
- **El riesgo**: hay muchos más lugares para colgarse, y el grafo crece. Se
  mide con `medicion_pulsos` contra el commit anterior antes de seguir. Si
  empeora mucho, vuelve a este documento.
- Se actualizan el contrato 17 y el diseño de acrobacias, §4.2, con tachado.

### 11.9. Explorar

- **`busqueda()`** (`direccion/comportamientos.rs`): si el recinto no está
  vacío, quedan afuera las zonas `Privado`. `mas_cercana` ordena por rango,
  después por cercanía y después por número, en vez de solo por cercanía.
  - Desde afuera del recinto: `CallePrincipal` 0, `Recinto` 1, `Publico` 2.
  - Desde adentro: `Recinto` 0, `CallePrincipal` 1, `Publico` 2.
  - «Adentro» es que el primero del equipo está en un espacio del recinto.
  - `previa`, que sigue con la zona adonde ya iba el equipo, no cambia.
- **`frontera_exploracion(i)`**: el mismo filtro y el mismo orden.
- Sin recinto, todo como hoy.

### 11.10. El plan Infiltrarse

- **La lógica del plan**, en `direccion/planes/infiltrarse.rs`, en cada
  pulso y antes de elegir comportamientos:
  1. **Elegir.** Si no hay `elegido` y alguien del plan está afuera del
     recinto, elige entre `caminos_conocidos()` sin los descartados~~ y que el
     plan puede pasar: si `con_llave` da una puerta, hace falta un cerrajero
     del plan que pueda actuar y no haya llegado a `MAX_FALLOS` en ella. Entre
     esos,~~. Primero, los que se pasan en silencio: sin puerta con llave
     (`con_llave`), o con una que puede forzar un cerrajero del plan que puede
     actuar. Después, los que hay que derribar. Dentro de cada grupo, el de
     mejor palabra y, entre iguales, el que alcanza antes el más cercano de
     los de afuera (`mapa_rutas`). Queda en el registro.
  2. **Quién abre** *(agregado mío)*. Si el elegido cruza una puerta con
     llave, el plan nombra al que abre: el cerrajero más cercano que puede
     actuar o, si no hay, el de más bono para derribar (fuerte, maza) y, entre
     iguales, el más cercano, como `mas_apto`. Si deja de poder actuar, nombra
     a otro con la misma regla.
  3. **Descartar.** El elegido pasa a `descartados` si vence la espera
     (`plazo_de_espera`, `sigilo.rs`), o si alguien de afuera, sobre la cadena
     o al pie, llegó a `MAX_FALLOS` trepando, saltando, forzando o derribando.
     Después elige otro, con el paso 1. Recién sin caminos para probar, la
     espera vencida lleva a «sin paso oculto», como hoy.
  4. **Terminar.** Cuando todos los capaces del plan están en el recinto,
     `elegido` vuelve a vacío. `descartados` queda.
- **El comportamiento** (`tipo_generico`): si el plan tiene un camino
  elegido y la ficha está afuera del recinto, va al camino. Si no, como hoy:
  el objetivo o explorar.
- **El encargo** (`direccion/reparto.rs`): `encargo_camino`, junto a
  `encargo_explorar`. El destino es la primera casilla hasta que la ficha
  pisa una casilla de la cadena; desde ahí, la última. En una puerta con
  llave, ~~el que se mueve contra ella la fuerza (§11.7)~~ el que abre va al
  pie de la puerta y pide `Forzar` o `Derribar`, y los demás esperan detrás:
  para ellos, moverse contra la puerta es esperar (§11.7).
- **Las rutas sigilosas** (`rutas_sigilosas`, `vigilancia.rs`): hoy sacan
  trepar, saltar y nadar. Pasan a dejar esos pasos, los de la ventana y el de
  la puerta con llave, solo entre dos casillas seguidas del camino elegido,
  en los dos sentidos.
- **La clave de las rutas** (`ClaveRutas`, `espacio.rs`): `sigilo` suma el
  camino elegido. Se corrige su comentario, que todavía dice «cinco».
- **El avance** (`sigilo.rs`): `camino_a` suma a los vecinos de caminar los
  pasos de la cadena elegida. `metas_sigilosas` incluye su primera casilla,
  o la última si la ficha ya está sobre la cadena. `medir_avance` usa ese
  camino.

**Después de la primera prueba jugable (2026-12-27):**

- **Emboscar también usa los caminos** (pedido del usuario: «que emboscar
  también tuviera la capacidad de buscar y ubicar y utilizar estos flags de
  contexto»). Sigue siendo otro plan: mientras el objetivo está en el
  recinto, o no se sabe dónde, los de afuera entran primero por el camino
  elegido, con la misma lógica que Infiltrarse (`con_ingreso`); con el
  objetivo afuera, embosca como siempre. `TipoPlan::usa_caminos` dice qué
  planes los usan.
- **Quien conoce un camino recuerda por dónde pasa** (`recordar_caminos`):
  sus casillas y las de al lado, aunque sean de un espacio que no descubrió.
  Sin esto, en el fuerte el grupo no recordaba la muralla más arriba de la
  altura 2, la trepada no existía en su memoria y se iba a la puerta del
  frente; pasaba igual con Infiltrarse. En el palacio no se notaba porque la
  fachada es parte de la calle.

### 11.11. Registros y narración

- **El registro del encuentro** (`encuentro-*.log`): el plan dice «va a la
  ventana de los aposentos (poco vigilado)», «descarta la alcantarilla:
  venció la espera» y «Nadin entró por la ventana de los aposentos». Al
  forzar: «Nadin fuerza la reja (cerradura ~~buena~~ de guardas): no cede, 1
  de 3» y «Nadin forzó la reja». Al derribar: «Hazek golpea la reja: no cede,
  1 de 3», «Hazek derribó la reja» y «el Guardia 2 oye un golpe y va a
  mirar».
- **La narración** (`desert-tiger-app/src/sesion/ataque.rs`, `vista()`):
  `Suceso::Ventana` se cuenta como «X pasa por la ventana.»,
  `Suceso::CerraduraForzada` como «X fuerza la cerradura.»,
  `Suceso::CerraduraResiste` como «La cerradura no cede.» y
  `Suceso::GolpeAPuerta` como «X golpea la puerta.» o «X derriba la puerta.»,
  si se ven, igual que «X se cae.». En este plan no llevan sonido propio.

### 11.12. Recetas de la primera entrega

- **Palacio** (`recetas/palacio.rs`):
  - De una a tres ventanas en la fachada del primer piso: en la fila
    `muro_exterior(lado_alto)`, a la altura `ALTO + 1`, entre `x0 + 6` y
    `xb - 2`, lejos de las dos escaleras.
  - Por cada una, el camino «ventana de los aposentos»: de aventurero, poco
    vigilado, o a veces vigilado si queda a tres columnas o menos de la
    puerta de servicio. Su cadena: el piso de la calle al pie (`BAJA`), las
    casillas colgadas hasta `ALTO + 1` y la casilla de adentro.
  - La alcantarilla: de ladrón. Su cadena: la escalera desde la calle norte,
    el canal, la reja y el calabozo. La reja, con
    `p.cerradura(reja, ~~Buena~~ DeGuardas)`.
  - `calles_principales`: la calle de la entrada, la calle norte y la calle
    sur.
- **Gran puerto** (`recetas/gran_puerto.rs`):
  - La alcantarilla sale del `asentamiento`, como en el palacio, y es de
    ladrón: del callejón al malecón. Donde sube, la receta suma una reja: una
    conexión de una casilla entre el canal y el pie de la escalera del
    malecón, con puerta y `p.cerradura(reja, ~~Sencilla~~ DeGuardas)`. La
    cadena la cruza.
  - «Muro del depósito»: de aventurero, poco vigilado. Del callejón al pie, el
    muro hasta `TECHO + 1` y, adentro, el entrepiso (`ALTO + 1`) o el piso
    del depósito (`BAJA`).
  - «Muro de la terraza»: de aventurero, a veces vigilado. Igual, hasta la
    terraza de la aduana (`ALTO + 1`).
- **Fuerte** (`recetas/fuerte.rs`):
  - ~~`antepecho`~~ `aspillera` en vez de `ventana` en la galería de tiro.
  - La poterna: de ladrón, del terreno de afuera al patio, por el pasillo.
  - «Tramo de muralla»: de aventurero, a veces vigilado, lejos de las torres y
    de la puerta. Del terreno al pie, por la cara de afuera, hasta el hueco
    entre dos almenas. Necesita §11.8.
- **Campamento** (`recetas/campamento.rs`):
  - «Foso»: de aventurero, poco vigilado, solo con `Barrera::Foso`, lejos de
    los pasos. Nadando de una orilla a la otra.
  - «Loma»: de aventurero, poco vigilado, solo con `Barrera::Loma`, lejos de
    los pasos. Un nivel. Necesita §11.8.
  - «Por detrás del corral» (ejemplo del usuario): de ladrón, casi nunca
    vigilado, con `Barrera::Foso` o `Barrera::Loma`. El corral está contra la
    barrera, con su abertura hacia la fogata (`cercar`). La cadena: del
    terreno de afuera, cruzar la barrera en el tramo frente al lado del cerco
    que mira afuera (nadando o trepando un nivel), la franja libre de `BORDE`
    y el cerco de dos niveles, trepado por afuera y bajado por adentro, hasta
    una casilla del corral. Solo si ningún paso queda a `ALCANCE_VISTA` o
    menos de ese tramo. Con la loma necesita §11.8 *(la forma es agregado
    mío)*.

Cada receta comprueba lo que necesita en su propio plano (las alturas, que
haya lugar). Si la semilla no lo da, no pone ese camino. La validación
(§11.2) es la red de seguridad: si una receta arma mal una cadena, falla la
generación y lo agarran las pruebas.

### 11.13. Lo que se mide

`medicion_pulsos` en los 33 escenarios y el banco de combate (con
`env -u GRABAR`), antes y después de cada etapa que toca reglas o rutas: la
ventana, la puerta con llave (forzar y derribar), trepar hasta arriba de un
piso, la vista en
varios niveles (con su límite, §11.4) y las rutas sigilosas. Las recetas
cambian los mapas (ventanas en el palacio, la aspillera, las rejas), así que
se compara cada etapa contra el commit anterior.
