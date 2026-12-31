# Acciones acrobáticas en encuentros

| Campo | Valor |
|---|---|
| Estado | Borrador para revisión; adaptado al refactor de combate mergeado, con las reglas de trepar decididas por el usuario (2026-12-23) |
| Versión | 0.9 |
| Fecha | 2026-12-23 |
| Técnica | [Diseño técnico de acciones acrobáticas](../tecnica/acciones/17-acciones-acrobaticas.md) |
| Desarrollo | [Plan de trepar](../planes/pendientes/2026-12-23-95-trepar.md) |

## 1. Propósito

Agregar acciones que permitan a las fichas aprovechar la geometría vertical de
los escenarios de combate. La primera será **trepar**. Después se diseñarán
**nadar** y **saltar**, pero no se implementarán las tres al mismo tiempo.

El diseño debe tratar estas acciones como parte del sistema general de
movimiento y resolución por pulsos, no como excepciones dibujadas únicamente
en un escenario. Cada acción tiene que poder ser elegida, validada, resuelta,
registrada, mostrada y probada dentro de la misma jerarquía que el movimiento
normal.

## 2. Principios

1. **La geometría manda.** Una acción solo existe si el escenario ofrece una
   superficie, un destino y un espacio de llegada coherentes.
2. **La acción puede fallar.** Trepar no es teletransportarse a otro nivel: el
   intento tiene un resultado y el fallo puede producir una caída.
3. **La caída es un hecho del encuentro.** Aunque al principio solo se permita
   caer al piso, debe registrarse como una consecuencia general para que más
   adelante pueda ampliarse a agujeros, agua y otros niveles.
4. **Misma resolución para jugador y personajes no jugadores.** La diferencia
   está en quién propone la acción, no en reglas físicas distintas.
5. **Desarrollo incremental.** Primero se implementa y prueba trepar; nadar y
   saltar se incorporan después con sus propias decisiones y pruebas.
6. **Los caminos saben qué acción usan.** No basta con que la ficha sepa
   ejecutar trepar, saltar o nadar: los planes, comportamientos, mapas de
   ruta y mapa de peligro tienen que poder encontrar y valorar caminos que
   usen esas acciones. Si una ruta llega a un objetivo solo cruzando un
   agujero de techo en techo, nadando un río o trepando una pared, el
   planificador tiene que encontrar esa ruta y convertir su primer paso en
   la acción correcta.

## 3. Modelo común de una acción acrobática

Una acción acrobática tiene, como mínimo:

- una ficha que intenta realizarla;
- una posición de origen;
- una posición o región de destino;
- una condición geométrica que la habilita;
- un resultado exitoso;
- un resultado fallido, si corresponde;
- sucesos y presentación que explican lo ocurrido.

La acción se resuelve dentro de un pulso. La instantánea previa sigue siendo
la autoridad para decidir quién podía actuar, qué veía y qué casillas estaban
libres. El resultado no puede permitir que otra ficha ignore las consecuencias
del mismo pulso.

**Las diagonales cuentan como un paso igual que las direcciones verticales y
horizontales.** Esta misma lógica se aplica al caminar, al trepar, al caer y
al saltar: una transición diagonal —incluida una que cambia de nivel— no vale
más distancia que una recta. La distancia de un salto diagonal se mide con
este mismo criterio de pasos. Queda por detallar qué casillas intermedias
deben estar libres para que una diagonal no corte una esquina ocupada, pero
la distancia no se calcula con geometría euclidiana.

Los chequeos acrobáticos usan la misma forma simple que las demás acciones
del juego: **un dado de 20 caras**, sin modificadores por características por
ahora. Cada acción fija su dificultad y explicita qué ocurre según el margen
entre la tirada y esa dificultad. El gasto de tiempo todavía no está fijado y
no debe aparecer como una constante oculta durante la implementación.

También hay que distinguir dos clases de posición:

- **Suelo firme:** la casilla normal donde una ficha puede pararse con apoyo
  debajo. Sigue siendo el criterio para la entrada, el botín, los pasos
  tácticos, la colocación inicial y los comandos de autor.
- **Apoyado:** suelo firme, posición pegada a una pared o posición en la
  superficie del agua. Describe dónde puede estar una ficha durante una
  travesía, sin convertir automáticamente esa casilla en suelo normal.

Las posiciones intermedias de trepar y nadar son apoyadas, no suelo firme.
Por eso no se resuelve ensanchando globalmente el concepto de suelo: las
consultas de autoría siguen exigiendo suelo firme, mientras que las rutas y
la ocupación durante el encuentro pueden usar las posiciones apoyadas que
cada acción habilita.

El orden del pulso también forma parte del diseño. Las intenciones se
proponen desde la instantánea previa; después se resuelven los golpes y las
reacciones y luego las interacciones (abrir, recoger, liberar, soltar). Solo
entonces, al comenzar el movimiento, se tiran los chequeos de trepar o saltar
de las fichas que no fueron detenidas ni incapacitadas ni consumieron su
acción en una interacción, y sus destinos entran en el reparto simultáneo de
casillas. Una ficha detenida por una reacción no consume su tirada de
desplazamiento. Un fallo de desplazamiento tampoco cuenta como progreso: si
contara, ocultaría el bloqueo y la IA repetiría la misma ruta sin que el
sistema ofreciera una decisión.

## 4. Trepar

### 4.1. Situación inicial

La ficha está junto a una pared o superficie vertical escalable. Por encima de
ella existen niveles superiores de la misma pared continua. Estando en la
pared, la ficha puede seguir trepando hasta alcanzar **la parte superior de
la pared**, desde donde puede pasar al techo, al piso superior o a la
superficie superior que la geometría ofrezca.

**Toda pared se puede trepar** (decisión del usuario, 2026-12-23): el muro y
lo sólido (`Celda::Muro` y `Celda::Solido`), siempre que sean continuos. No
se trepan las puertas ni los demás elementos, ni los adornos, aunque sean
altos; los adornos podrán sumarse más adelante. Por ahora no hay otras
excepciones.

### 4.2. Ascenso por niveles y destino

Trepar avanza **un nivel por chequeo**. Una pared de tres niveles de alto
exige tres chequeos seguidos para llegar a su parte superior: cada éxito
sube un nivel y deja a la ficha pegada a la pared en ese nivel intermedio; no
hace falta que exista una casilla de piso normal en cada nivel intermedio.

El destino final de una trepa completa es la parte superior de la pared o una
casilla inmediatamente posterior donde la ficha pueda terminar de pie. Ahora
también vale trepar hasta arriba de un piso: el borde de un piso sobre un muro
o sobre la tierra se agarra, y se termina de pie encima (PLAN-2026-102, 2026-12-27), [contrato 20](../tecnica/acciones/20-caminos-de-infiltracion.md), §11.8. Debe
existir en cada paso:

- continuidad de la pared entre el nivel actual y el siguiente;
- espacio libre para el cuerpo de la ficha junto a la pared;
- ausencia de una puerta, obstáculo o ficha que impida ocupar la posición;
- en el último paso, una llegada superior válida.

Las posiciones intermedias pegadas a la pared no son casillas de suelo
normal, sino posiciones **apoyadas** (sección 3). El resolver tiene que saber
ocuparlas, mostrarlas y decidir qué puede hacer una ficha desde ahí en el
pulso siguiente. La validación del encuentro debe aceptarlas como estados
entre pulsos, sin aceptarlas por eso como entrada, botín ni casillas de
colocación inicial.

### 4.3. Chequeo y dificultad

Cada nivel trepado requiere un chequeo simple de un dado de 20 caras. La
dificultad elegida es **3**: sin modificadores, cada nivel se logra con una
tirada de 3 o más, es decir, un 90 % de probabilidad. Tres niveles seguidos
tienen entonces una probabilidad de éxito total de
`0,9 × 0,9 × 0,9 = 72,9 %`, el valor alcanzable más cercano al 75 % buscado
con un d20 entero.

La dificultad 2 daría un 95 % por nivel y un 85,7 % en tres niveles, demasiado
seguro para el objetivo propuesto. Por eso la regla general de trepar queda
en dificultad 3 por nivel, igual para todos los actores por ahora.

Si el chequeo de un nivel tiene éxito, la ficha sube ese nivel. Si es el
último nivel de la pared, llega a su parte superior. El encuentro registra
cada ascenso y la vista puede mostrar el desplazamiento vertical como una
acción distinta de caminar.

La acción debe respetar la ocupación simultánea y las reacciones del combate.
**Se sube un nivel por pulso.** Una pared de tres niveles lleva tres pulsos,
con un chequeo en cada uno.

**Al que trepa se le puede pegar, y él también puede pegar**, mientras estén
a distancia de golpe: estar pegado a la pared no protege.

Esa distancia es un **cubo alrededor de la ficha**, no el cuadrado del mismo
nivel: hoy vale una casilla en cada eje, así que alcanza a las vecinas del
mismo nivel y a las de un nivel más arriba o más abajo, también en diagonal,
sin cortar esquinas. Vale para cualquier pareja de fichas, trepe una o no:
alguien parado en un piso puede pegarle a un enemigo un nivel más arriba a
una casilla de distancia.

El cubo de golpe **no es el contacto** que ya usa el juego para recoger,
abrir, apoyar una defensa, formarse o percibir. Esas nociones no se amplían:
una lanza de alcance 2 no pondrá a su portador «en contacto» a dos casillas
para recoger algo o apoyar una formación. Solo deciden ataques intencionales
y reacciones quién está en el cubo de quién, consultando el alcance del arma
(hoy 1 para todos; con equipamiento, el del arma equipada).

**Un herido puede trepar.** Mientras carga a alguien, no.

**Dejar el origen para trepar provoca las mismas reacciones que dejarlo
caminando.**

### 4.4. Resultado fallido y caída

Si el chequeo de un nivel falla, la ficha se cae desde la altura que tenía
al comenzar ese nivel. En el primer alcance solo se admite una caída al piso
directamente inferior o al suelo válido previsto por el escenario. No se
implementan todavía:

- agujeros;
- caída a otro nivel sin piso;
- ~~caída al agua;~~ (hecho el 2026-12-26: quien cae al agua queda en la
  superficie, nadando, y el agua amortigua: nunca se lastima);
- caída fuera del escenario;
- agarrarse durante la caída al fallar trepando;
- encadenar una segunda acción durante la caída.

**Caer hace daño solo si la caída es de más de 4 niveles, y ese daño es un
golpe común.** Es exactamente la misma consecuencia que recibir un golpe
acertado: suma un golpe, se persiste igual y puede matar. Con 4 niveles o
menos no hay daño. Con más: sana → herida, herida → incapacitada e
incapacitada → muerta. No es un chequeo de ataque ni lleva defensa: es el
mismo daño de un golpe aplicado por la caída.

**Un tope de ~~cinco~~ tres fallos por acción.** ~~Cada ficha puede fallar hasta cinco
veces trepando en todo el encuentro; después del quinto fallo ya no trepa.~~
~~Cada ficha puede fallar hasta cinco veces seguidas; después del quinto fallo
seguido ya no trepa.~~ Cada ficha puede fallar hasta tres veces seguidas;
después del tercer fallo seguido ya no trepa (tres en vez de cinco desde que la
cuenta es de fallos seguidos, decidido con el usuario el 2026-12-26). La cuenta vuelve a cero cuando la ficha logra moverse
sin fallar: caminar, nadar, trepar o saltar bien (decidido con el usuario el
2026-12-26: con la cuenta de todo el encuentro, una ficha quedó atrapada en
lo alto de un muro del que solo se bajaba trepando). **Para bajar no hay tope**
*(agregado del asistente, 2026-12-31)*: aun así quedaban atrapados arriba, y si
fallan al bajar, caen. El
tope es aparte para cada acrobacia: saltar tendrá el suyo, y agotar uno no
gasta el otro. No depende de la pared ni del lugar: es un límite duro para
que nadie se quede trepando y cayendo, o saltando, decenas de veces. Es lo
más simple mientras la IA no sepa juzgar cuándo insistió demasiado.

Un **fallo** es únicamente esto: se tiró el chequeo de la acrobacia y la
tirada dio menos que la dificultad. No cuenta como fallo que una reacción
detenga a la ficha antes de tirar, que una interacción consuma su acción, que
el destino esté ocupado al repartir, ni que la ruta no exista.

**Un incapacitado no puede estar en la pared.** Si lo dejan incapacitado
mientras trepa, cae, con las mismas reglas de la caída —incluido que esa
caída, si es de más de 4 niveles, le aplica otro golpe y puede matarlo—.

La caída debe ser una consecuencia real del estado, no solo un texto. La ficha
termina en la posición inferior válida y se registra un suceso de caída.

**Si cae sobre alguien, lo empuja una sola vez, sin cadena.** Si la casilla de
aterrizaje está ocupada por una ficha capaz de estar parada, se busca para esa
ficha una casilla vecina libre donde pueda estar parada (suelo firme, sin otra
ficha capaz ocupándola ni reservada en el mismo reparto). Si aparece, el
ocupante se mueve ahí y el que cayó aterriza en su lugar. Si no aparece
ninguna, **nadie se mueve** y el que cayó no aterriza parado: queda
**derribado** en esa casilla. Si la caída deja incapacitado o muerto al que
cae, no empuja a nadie: no ocupa la casilla.

**El estado derribado** es un estado del encuentro, no una herida: no suma
golpes ni pasa al Mundo. La ficha queda en el piso sin ocupar su casilla —
otros pueden estar parados en ella—, no puede actuar ni reaccionar, pero sí
puede ser atacada ahí. No se la puede capturar mientras está solo derribada:
la captura exige que esté incapacitada. Cuando en su casilla ya no queda
ninguna ficha ocupándola, se levanta al cerrar ese pulso y actúa desde el
siguiente. Si mientras tanto queda incapacitada o muere, el derribado se
reemplaza por el estado normal correspondiente.

**Un derribado no termina el encuentro**, aunque sea el último del grupo que
podía actuar, porque todavía puede levantarse. Si hay rivales, lo atacan en
el piso, y cuando quede incapacitado lo pueden capturar como a cualquiera. Si
no hay rivales, nadie lo ataca y se levanta.

### 4.5. Preguntas de regla todavía abiertas

- ¿Puede una ficha trepar mientras está bajo amenaza cuerpo a cuerpo?
- ¿Qué puede hacer una ficha pegada a la pared además de seguir subiendo:
  bajar, soltarse, atacar o esperar?

## 5. Caerse y agarrarse como capacidades comunes

El sistema debe introducir desde trepar la noción de caída, porque saltar,
nadar y otras acciones futuras también van a necesitarla. Pero no hace falta
resolver todos los tipos de caída en la primera implementación.

Una caída tiene una causa y un destino posible:

```text
Fallo de una acción
├── trepar falla → caída al piso inferior         (primera entrega)
├── saltar falla a mitad del recorrido
│   ├── pared al lado → intento de agarrarse       (salvarse)
│   └── sin agarre → caída                         (desarrollo posterior)
└── otras causas futuras → agujero, agua, borde…
```

En la primera implementación solo se usa `fallo de trepar → piso inferior`.
Las demás ramas se diseñan ahora para no cerrar caminos, pero se implementan
con saltar y nadar, no escondidas dentro del plan de trepar.

El **agarre de pared** es una consecuencia intermedia: la ficha no llega a
destino ni cae al suelo, queda agarrada. Todavía hay que definir si en el
pulso siguiente puede trepar hasta arriba, volver a bajar o soltarse. Por eso
agarrarse no puede ser solo un texto: necesita un estado o una posición
intermedia que el resolver sepa ocupar y que los planes sepan tratar.

## 6. Saltar

### 6.1. Situación inicial y medición de la distancia

La ficha puede saltar **por encima de un agujero**. El ejemplo guía es una
ficha parada en el techo de una casa, con otra casa a 2 casilleros de
distancia: el salto salva la separación entre ambos techos en vez de exigir
una ruta caminable continua.

La distancia se mide desde la **casilla de origen** hasta la **casilla de
aterrizaje**:

```text
x:          0           1           2
        origen       agujero    otro lado
        └────────── distancia de salto: 2 ──────────┘
                    casillas intermedias: 1
```

Por lo tanto, un agujero de 1 casillero de ancho exige un salto de distancia
**2**: la ficha despega desde la casilla en la que está parada, sobrevuela la
única casilla del agujero y aterriza en la siguiente. Un paso a una casilla
vecina —distancia 1— sigue siendo movimiento normal, no un salto.

Con este criterio, un salto máximo de 5 casilleros significa llegar a una
casilla situada a 5 pasos desde el origen, con 4 casillas intermedias en el
recorrido. Un salto diagonal de 3 casilleros también mide 3 pasos: se
desplaza en diagonal casilla a casilla del mismo modo en que un movimiento
diagonal normal cuenta un paso por casilla. Todavía queda por decidir la
diferencia de altura permitida, pero la medición por pasos queda fijada por
el ejemplo anterior y por la regla común de diagonales.

### 6.2. Un solo chequeo para todo el salto

Al intentar saltar se hace **un solo chequeo**. No se tira una vez por
casilla ni una vez por tramo: el resultado de esa única tirada, y en
particular qué tan por debajo de la dificultad quedó, determina hasta qué
punto del recorrido llega la ficha.

Por ahora **ningún actor tiene características que indiquen qué tan bueno es
saltando**. Todo el mundo comparte el mismo alcance nominal máximo propuesto:
**5 casilleros**. Si el chequeo sale bien, la ficha puede completar un salto
de 5; si quiere hacer un salto más corto, la tirada es más fácil. La
dificultad crece, entonces, con la distancia al destino elegido, no con una
habilidad distinta por personaje.

La dificultad crece con la distancia elegida, en una tabla simple alrededor
de la referencia de 3 casilleros (dificultad 6, 75 % exacto):

| Distancia | Dificultad | Éxito |
|---|---|---|
| 2 | 3 | 90 % |
| 3 | 6 | 75 % |
| 4 | 9 | 60 % |
| 5 | 12 | 45 % |

El margen de fallo se convierte en alcance así: si la tirada no llega a la
dificultad, el alcance es la distancia elegida menos lo que faltó
(`distancia − (dificultad − tirada)`, mínimo 0). Queda establecido:

- un único chequeo por intento de salto;
- la distancia elegida fija la dificultad;
- si el chequeo alcanza lo necesario, la ficha aterriza en el destino;
- si queda por debajo, el margen de fallo indica cuántas casillas antes del
  destino termina el recorrido y, por tanto, dónde empieza la caída;
- no hay modificadores por características en la primera versión.

Si el chequeo sale muy bien en un salto corto, la ficha aterriza donde
apuntó: el exceso no tiene por qué empujarla más lejos del destino elegido.
Que un gran resultado habilite incluso un destino más lejano dentro del mismo
intento es una variante posible, pero no debe confundirse con el caso base.

### 6.3. Trayectoria y destino

Un salto no es un paso a una vecina: tiene origen, **casillas intermedias del
recorrido** y destino. El destino debe ser una casilla donde la ficha pueda
aterrizar de pie. Las casillas intermedias pueden ser aire sobre un agujero;
no hace falta que sean caminables, pero sí que el recorrido no choque contra
una pared, un obstáculo o un techo más alto que bloquee el paso.

La trayectoria es una **recta en una de las ocho direcciones horizontales**,
con diferencia de altura total de a lo sumo un nivel (−1, 0 o +1): las
casillas intermedias van a la altura del origen y el último paso sube o baja
al nivel del destino. No hay trayectorias en L. La distancia es la de pasos
del destino (la diagonal cuenta igual que la recta), con el destino a lo
sumo 5 casilleros.

### 6.4. Fallo a mitad del recorrido

Si el chequeo no alcanza, la ficha **no vuelve mágicamente al origen**: llega
hasta donde alcanzó su tirada y desde ahí cae. Cuanto peor sea la tirada,
más lejos del destino —y más cerca del origen— se produce la caída. Ese es
el sentido narrativo y mecánico de usar el margen del chequeo, no solo su
resultado binario.

Si en ese punto hay una pared al lado, la ficha **se agarra de la pared** y
no cae: no hay una segunda tirada, el único chequeo del salto ya determinó el
alcance. Queda agarrada en esa casilla apoyada y desde ahí puede trepar,
volver o dejarse caer en los pulsos siguientes por las rutas normales. Si no
hay pared agarrable, la ficha cae. El destino de esa caída es el problema de
la sección 5: en la entrega de salto habrá que decidir si puede caer al
agujero entre casas, a una calle inferior o al agua, según la geometría.

Esto acopla saltar con trepar: agarrarse de una pared deja a la ficha en una
situación desde la que trepar hacia arriba —o dejarse caer— es la salida
natural. El diseño de trepar no debe prohibir ese estado intermedio para
siempre; solo no lo implementa en su primera entrega.

### 6.5. Preguntas todavía abiertas

- Qué hace una ficha agarrada en el pulso siguiente además de trepar, volver
  o dejarse caer por las rutas normales.
- Qué ocurre si el destino se ocupa durante el mismo pulso (se resuelve por el
  reparto de destinos y el derribado, como en trepar).

## 7. Nadar

### 7.1. Situación inicial

Nadar es moverse **por la superficie del agua**. No es caminar con el agua a
la cintura —eso ya lo permite el movimiento normal sobre agua baja— ni
sumergirse: la ficha queda en la superficie y se desplaza de casilla en
casilla de agua como quien nada, no como quien pisa el fondo.

La acción se habilita según la profundidad y la geometría real del agua del
escenario (`Celda::Agua` y su fondo), no convirtiendo toda el agua en suelo.
La posición de nado es la superficie: la última casilla de agua de la columna
con aire encima. Cuando el agua tiene solo una casilla de profundidad, esa
posición coincide con el vadeo normal; con más profundidad, es una posición
apoyada distinta del suelo firme.

**Nadar no necesita chequeo: todo el mundo puede nadar.** Por ahora no hay
características que distingan a un buen nadador de uno malo, del mismo modo
que todavía no hay modificadores para saltar. Esto no elimina las demás
condiciones generales —estar cautivo o incapacitado—. Una ficha viva sí puede
transportar a otra ficha viva mientras nada, como rescate; el tesoro no se puede
transportar por agua porque no flota. Solo
significa que el acto de nadar en sí no se tira.

### 7.2. Entrar, nadar y salir

El recorrido completo tiene tres momentos que el diseño debe cubrir:

1. **Entrar al agua** desde una orilla, un muelle o un borde, sin quedar
   atrapado entre agua caminable y agua profunda.
2. **Nadar en superficie** entre casillas de agua, ocupando la superficie de
   cada una. Hay que decidir qué altura ocupa la ficha, si puede ser
   alcanzada cuerpo a cuerpo y si otra ficha puede nadar en la misma casilla.
3. **Salir del agua** a una casilla con apoyo, sin que la salida exija
   trepar salvo que la geometría lo requiera de verdad.

### 7.3. Preguntas todavía abiertas

- Qué profundidades exigen nadar y cuáles se vadean. **Decidido** por el
  PLAN-2026-098: profundidad 1 se vadea; profundidad 2 o más se nada en la
  superficie de la columna.
- Si la corriente de un río afecta el desplazamiento o lo impide.
- Si se puede pelear, recoger o agarrar nadando. Transportar una ficha viva sí
  está permitido; transportar el tesoro no (eso ya rige).
- Cansancio, ahogamiento o límite de tiempo en el agua. Si existen, no pueden
  introducir un chequeo de nado que contradiga la regla anterior sin una
  decisión de diseño nueva.
- Visibilidad y ruido de quien nada, y reacciones al entrar o salir. La
  presentación quedó resuelta con el PLAN-2026-098: se ve la parte superior
  fuera del agua, suena un chapoteo sin pisadas y nadar una casilla no
  detiene el pulso. Siguen abiertas las reacciones de los guardias.
- Qué ocurre al nadar si el destino se ocupa o la salida se cierra.

Nadar no se implementa junto con trepar. Su modelo de posiciones en la
superficie del agua sí debe contemplarse desde el diseño espacial, para no
obligar más tarde a reescribir `suelo()` dos veces.

## 8. La inteligencia artificial tiene que saber usar las acciones

Esto es parte del desarrollo de cada acción, no un agregado opcional.

Hoy los actores no se mueven casilla a casilla por decisión humana directa:
los planes eligen comportamientos, los comportamientos asignan papeles y el
sistema busca rutas sobre el mapa (`mapa_rutas`, mapa de peligro, rutas de
postura y de vigilancia). Si una ruta no puede expresar «este paso es un
salto», el planificador nunca va a proponerlo, aunque el resolver sepa
ejecutarlo.

Por eso cada acción acrobática debe entregarse con su parte de planificación:

1. **Transiciones tipadas.** La ruta debe saber si un paso es caminar, trepar,
   saltar, nadar o una conexión vertical existente. Dos posiciones pueden ser
   la misma arista de ruta y exigir acciones totalmente distintas.
2. **Costo y riesgo por transición.** Cada acción puede costar pulsos,
   exponer a reacciones o fallar. El coste de una ruta no puede ser solo
   «cantidad de casillas» si un salto arriesga una caída y un vado no. En un
   salto, el riesgo depende de la distancia elegida: saltar 2 casilleros para
   salvar un agujero de 1 no es encubrirse tras el mismo riesgo que saltar
   los 5 máximos. El planificador tiene que valorar esa dificultad y la
   consecuencia de quedar corto sobre el hueco, no tratar todo salto como un
   paso seguro ni como imposible.
3. **Conocimiento.** Todas las rutas se calculan sobre la escena que conoce
   quien las usa: una trepa, un salto o una salida del agua sobre geometría
   no descubierta no puede aparecer como camino conocido. El mapa de peligro
   y la postura deben usar esas mismas aristas tipadas para no subestimar la
   llegada de un rival que trepa, nada o salta; los guardias en rutina, en
   cambio, siguen caminando por sus puestos (ver exclusiones abajo).
4. **Conversión a intención.** Al ejecutar el primer paso de una ruta, el
   reparto de encargos debe proponer la `Intento` correspondiente, no un
   `Mover` genérico que el resolver interprete como caminar. Las maniobras y
   los planes siguen sin saber locomoción: solo cambian los productores del
   primer paso (rutas de decisión, ruta táctica de postura y, si se habilita,
   el camino congelado de una carga).
5. **Replanificación tras el fallo.** Si el salto falla, la ficha cae o se
   agarra, la ruta anterior ya no vale: el siguiente pulso se replantea
   desde la posición real, con la ficha agarrada, en el agua o en el suelo.
   Un fallo no cuenta como progreso. Para no repetir la misma acrobacia una y
   otra vez alcanza con el tope de ~~cinco~~ tres fallos seguidos de cada acción por ficha
   ~~en el encuentro~~ (§4.4): después del ~~quinto~~ tercero, la ficha ya no intenta esa
   acción.
6. **Capacidad de cada ficha.** Por ahora no hay diferencias de habilidad:
   todo el mundo salta con el mismo alcance máximo y nadar no lleva chequeo.
   Aun así, las condiciones generales de la ficha —cautiva, transportada,
   incapacitada o cargando a otro— siguen decidiendo si puede ejecutar la
   transición que la ruta propone. No deben inventarse habilidades de nado o
   salto por personaje sin una decisión de diseño separada.

Los planes afectados son todos los que buscan rutas: infiltrarse, emboscar,
asaltar, salir, evacuar o retirarse, vigilar y defender, además de los
comportamientos genéricos de explorar, perseguir y socorrer a un caído.
Probar una acción solo con teletransporte manual de una ficha de prueba no
cuenta como implementarla.

Deliberadamente quedan fuera de esta extensión:

- **Los planes y papeles no cambian.** Siguen eligiendo destino; la ruta
  decide el medio.
- **El contacto no se toca; el alcance de golpe es otra consulta.** Hoy una
  escalera sí pone en contacto entre niveles y eso se mantiene para recoger,
  apoyar, formarse y percibir. El cubo de golpe (§4.3) solo decide ataques y
  reacciones: que una lanza llegue a dos casilleros no pone a su portador en
  contacto a dos casilleros para ningún otro sistema. Si un nadador pelea desde
  la superficie se decide con nadar, usando el mismo cubo.
- **La carga en carrera no gana acrobacias por accidente.** Sus caminos se
  congelan al lanzarse; permitir una trepada o un salto dentro de ese camino
  exige decidir cómo se simula el riesgo de fallo antes del choque.
- ~~**La postura de formación y el sigilo quedan caminables en esta entrega.**
  Trepar lo usan las rutas de decisión y el peligro; la formación táctica y
  las rutas sigilosas no trepan hasta resolver la visibilidad de quien está
  en la pared, para no volver invisible al trepador ni cambiar los puestos.~~
  **La formación queda caminable; el sigilo trepa, salta, nada y pasa por
  ventanas solo por el camino de infiltración que eligió su plan** (PLAN-2026-102, 2026-12-27). Quien
  está colgado de una pared se ve desde otro nivel y da la alarma, así el
  trepador no es invisible ([contrato 20](../tecnica/acciones/20-caminos-de-infiltracion.md), §5.1).
- **Las rutinas de guardia siguen caminando.** Un guardia en puesto no
  abandona su ronda trepando o nadando por iniciativa propia.
- **La generación sigue colocando fichas solo en suelo firme.** Que una
  posición apoyada sea alcanzable durante el encuentro no significa que sea
  un lugar válido para nacer una ficha, la entrada o el botín.
- **La validación de escenarios usa las trepadas; las capturas al cerrar,
  no** (decisión del usuario, 2026-12-23). Un escenario al que solo se llega
  trepando es válido, pero un defensor no captura a nadie si tiene que
  trepar para llegar. El capturado siempre está incapacitado, y por eso en
  suelo firme: un incapacitado no puede estar en la pared.

También hay una consecuencia de escenario que debe reconocerse: como toda
pared continua es trepable y toda agua profunda es nadable,
algunas defensas actuales dejan de ser absolutas, y se acepta. Las recetas y sus pruebas
deben revisarse con ese conocimiento antes de dar por buena la integración,
en vez de descubrirlo después como un cambio de equilibrio accidental.

## 9. Criterio de diseño terminado

El diseño general estará suficientemente definido cuando pueda responder sin
ambigüedad cuándo se ofrece cada acción, qué posición alcanza, cómo se resuelve
el éxito, cómo se resuelve el fallo —incluida la caída a mitad de un salto y el
agarre de pared—, qué sucesos ve el jugador, qué datos quedan solo en el
encuentro, cómo prueba cada resultado sin azar de generación y cómo lo
descubren los planificadores de rutas.
