# Combate en capas: diseño del refactor del encuentro

| Campo | Valor |
|---|---|
| Estado | Propuesta; pendiente de revisión externa y del visto bueno del usuario |
| Versión | 0.1 |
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
poniendo el costo de cada paso en un solo lugar (sección 5.1), en una etapa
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
   en el mapa, incluidas las sinergias entre lugares.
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
| 3 | Contexto | Lo que el lugar significa tácticamente, ya calculado: cómo se pasa de una casilla a otra y a qué costo, qué lugares hay y cómo se unen, qué puntos tienen un papel (paso angosto, techo que domina, salida) y cómo se combinan entre sí | La generación y cualquier cambio de estructura |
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
| 3. Capas (elegido) | 1 y 2 ordenados en capas, más lugares, relaciones entre puntos, mentes por bando y reglas por acción | — |
| 4. Entidades y componentes (ECS) | Rehacer el motor con otra arquitectura | Reescribe todo y no resuelve ni el espacio ni el conocimiento |

## 5. El contexto

Es la capa que hoy casi no existe y la que más va a crecer después. Tiene
cuatro niveles; cada uno se apoya en el de abajo.

### 5.1 Casillas: pasos con tipo, costo y requisito

Para cada casilla donde se puede estar, la lista de pasos posibles hacia sus
vecinas. Cada paso tiene:

- **tipo:** caminar recto, en diagonal, subir o bajar un escalón, cruzar una
  puerta; más adelante, trepar, saltar, nadar o dejarse caer;
- **costo:** en pulsos y en riesgo (un salto puede fallar);
- **requisito:** lo que pide (la puerta, estar abierta o abrirla; trepar, una
  habilidad o una cuerda; nadar, saber nadar).

Hoy esas reglas están repartidas en varias funciones, y cada búsqueda les suma
sus propios costos; así apareció el error de la puerta (1.4). Con pasos
tipados, la regla «este paso existe y cuesta tanto» está en un solo lugar. Cada
búsqueda decide cuánto le importa cada tipo según quién se mueve, pero no
inventa pasos ni costos.

Lo que no cambia (muros, escaleras) se calcula al generar. Lo que cambia (si
una puerta está cerrada) queda guardado como condición del paso y se mira en
el momento.

### 5.2 Lugares: espacios y conexiones

Los espacios (cuartos, calles, patios, techos) y sus conexiones (puertas,
escaleras, huecos) ya existen, pero hoy se consultan recorriendo listas. Con el
índice, «¿en qué lugar estoy?» es inmediato, y los lugares forman un grafo
chico sobre el que se razona de lejos: «para ir del patio al depósito hay que
pasar por la cocina o por el techo».

Eso es lo que permite ciudades grandes: la ruta se piensa primero por lugares,
y la búsqueda casilla por casilla se hace solo en el corredor que indica esa
ruta.

### 5.3 Puntos: lugares con un papel

Son casillas, o grupos de casillas, con un papel táctico, calculados al generar
el escenario:

- **paso angosto** (ya existe: `PasoTactico`, con su ancho, los espacios que
  une y sus rodeos; la formación ya lo usa);
- **puesto de guardia, lugar del jefe y lugar resguardado** (ya existen en el
  análisis del generador);
- **mirador o techo que domina:** una casilla alta que ve una zona (hoy se
  calcula al vuelo, en el plan de emboscada);
- **cobertura:** una casilla donde un muro o un objeto corta la vista desde una
  dirección;
- **espera:** un lugar donde esperar a que pase la vigilancia sin quedar a la
  vista;
- **salida y punto de retirada;**
- **escondite:** fuera de los conos de siempre.

### 5.4 Relaciones: las sinergias

Lo que hace valioso al contexto es cómo se combinan los puntos. Cada relación
une dos puntos y dice qué permiten juntos:

| Relación | Ejemplo |
|---|---|
| **domina** | Desde el techo T se ve el paso angosto P y se le puede disparar |
| **retiene** | En el paso P, de una casilla de ancho, una persona frena a varias |
| **rodeo** | El paso P2 lleva al mismo lugar que P1 (ya existe como `rodeos`) |
| **flanquea** | Mientras unos fijan al enemigo en P1, otros llegan por el rodeo P2 |
| **cubre** | Desde el punto A se protege la salida S |
| **embosca** | El punto de espera E está fuera de la vista y junto a un paso por donde el enemigo tiene que pasar |
| **retirada** | Una cadena de puntos para retroceder ganando tiempo |

El ejemplo del usuario combina dos: un arquero en el techo T, que **domina** el
paso P, mientras otro **retiene** a los enemigos en P. El que retiene tapona el
paso, y el arquero tira sobre los que se amontonan.

La escena de película («huyan, yo los detengo») también es una combinación: un
paso que **retiene**, cerca de una salida que alguien **cubre**. El director
dramático va a poder buscarla en el contexto, en vez de descubrirla analizando
el mapa.

La IA no descubre estas combinaciones en cada pulso: las consulta. Un
comportamiento «retener el paso» busca pasos que retienen y que cubren una
salida; uno «tirar desde arriba» busca puntos que dominan el lugar donde está
el enemigo. El análisis se hace una vez, al generar, y está acotado: hay un
máximo de puntos y de relaciones por espacio, para que en una ciudad grande no
se dispare el costo.

Qué clases de puntos y de relaciones hacen falta se va a descubrir jugando. La
estructura permite sumar una clase nueva sin tocar el resto. La etapa 5 trae
las primeras, que reemplazan lo que hoy se calcula al vuelo (el mirador, los
pasos); las demás se agregan cuando el juego las pida.

### 5.5 Cuándo se actualiza

El contexto se calcula al generar el escenario. Si la estructura cambia a mitad
del encuentro (hoy, con los comandos que cambian el terreno), se recalcula. Las
puertas no son estructura: un paso por una puerta guarda la puerta como
condición, y su estado se mira en el momento.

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
pasa a ser parte del contexto; el determinismo y las semillas.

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
| 5. Contexto táctico | Corrección de la puerta, lugares para rutas largas, búsquedas acotadas, puntos y relaciones | Cambian a propósito | 10 ms o menos |
| 6. Limpieza | Retirar lo que quedó sin uso, ordenar módulos y actualizar contratos | Idénticos a la 5 | — |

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

## 15. Decisiones a confirmar

1. **Facciones.** ¿La migración completa de «grupo o lugar» a bandos entra en
   este refactor? Propuesta: las mentes y la pizarra se ordenan por bando desde
   la etapa 2; cambiar el dato de cada ficha queda como etapa opcional, después
   de la 6.
2. **Tolerancias de la etapa 5.** Propuesta: con 20 semillas por escenario de
   capacidad, ninguna métrica empeora en más de 2 semillas respecto de la etapa
   4, y el tiempo hasta el objetivo no crece más del 10 %.
3. **La puerta.** Propuesta: se corrige al principio de la etapa 5, sola y
   medida, antes del resto del contexto táctico.
