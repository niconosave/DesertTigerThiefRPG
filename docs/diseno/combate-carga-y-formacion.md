# Combate: la carga y la formación

| Campo | Valor |
|---|---|
| Estado | Diseño aceptado por el usuario (2026-12-21). Etapa 1 hecha (sección 7.2). La 4.9 es una propuesta, sin código |
| Plan | [PLAN-2026-093](../planes/pendientes/2026-12-21-93-combate-carga-formacion-y-evacuacion.md), etapas 1 a 4 |
| Modifica | [Comportamientos, peligro y temple](./combate-comportamientos-peligro-y-temple.md): «Al caído», «Apoyo mutuo» y «Carga pareja» |

## 1. Qué se busca

- **La carga es un solo hecho.** Todos corren, chocan a la vez y se ve si
  salió bien o mal. No es una fila de gente que llega de a uno.
- **El grupo llega junto y pelea junto**, sin que eso mande siempre: es un
  criterio entre otros.
- **Sirve en el desorden.** Dos líneas enfrentadas es el caso fácil. Tiene que
  andar con enemigos sueltos, pasillos, puertas y gente que llega de otro lado.

### Lo que pasa hoy

Medido en 84 partidas grabadas (7 casos, 12 semillas), sin contar la que se
traba:

| Medida | Hoy |
|---|---|
| Cargas en las que el primero llega solo | 29 de 46 |
| … y lo hieren antes de que llegue otro | 10 |
| … y cae antes de que llegue otro | 6 |
| Cargadores que nunca llegan al enemigo | cerca de 1 de cada 10 |
| Con un compañero al lado en la pelea suelta | 65 % |
| Con un compañero al lado en la línea cerrada | 98 % |

Hay además una traba: los que esperan al más lento pueden quedar esperándose
entre sí. En un caso, los dos bandos pasaron más de 100 pulsos a dos pasos.

## 2. El bono por tener compañeros al lado

**Regla.** Quien recibe un golpe suma +1 a su defensa por cada compañero que
tiene al lado, hasta +2.

- «Al lado» incluye las diagonales. Una esquina de pared entre los dos lo corta.
- Cuenta el compañero que está en pie, pelea y no carga a nadie.
- Vale contra **cualquier ataque**: el golpe común, la reacción, el impulso de
  una carga y el que toma desprevenido.
- El compañero tiene que saber del atacante. Un guardia distraído no protege a
  otro distraído.
- Vale igual para los dos bandos.

**Corrige dos cosas de la regla actual:**

1. Hoy cuenta al compañero que toca **al atacante**, no al que está al lado del
   atacado. En el 27 % de los golpes, el atacado tenía a alguien al lado y no
   recibió nada.
2. Hoy el bono solo evita que te **empujen**: la cuenta que decide si un golpe
   **hiere** lo ignora. Pasa a contar en las dos.

En una pelea pareja queda así:

| Compañeros al lado | Le aciertan | Lo hieren |
|---|---|---|
| Ninguno | 55 % | 30 % |
| Uno | 50 % | 25 % |
| Dos o más | 45 % | 20 % |

## 3. Una sola forma de elegir casilla

Hoy tres funciones distintas eligen dónde ataca cada uno, y solo una mira a los
compañeros. Queda una sola, que juzga **al grupo entero y no a cada persona**.

### 3.1 La pregunta

Para una ubicación posible del grupo, el juego calcula:

> **Valor = golpes que esperamos dar − golpes que esperamos recibir**, en el
> choque y en la ronda siguiente.

Usa las reglas reales, con el bono de la sección 2. Se calcula dos veces: si los
rivales se quedan donde están y si vienen, con los mismos pasos que nosotros.
**Vale el peor de los dos.** Así no elige un lugar que solo sirve si el enemigo
no reacciona.

De esa cuenta salen los criterios que hablamos, sin una regla para cada uno:

- **Varios contra el mismo enemigo:** dan varios golpes y reciben uno.
- **No separarse:** perder a los compañeros de al lado es perder el bono.
- **No quedar expuesto:** cada enemigo que te alcanza resta.
- **Enemigos sueltos:** conviene ir todos a uno, porque los demás no llegan.

### 3.2 Qué elige en cada situación

Lo probé en una maqueta aparte, con fichas iguales y hasta 4 pasos. `A` a `D`
son los nuestros, `e` los enemigos y `#` las paredes. A la izquierda, antes; a
la derecha, el lugar elegido.

**Cuatro contra dos.** Choque de frente, hombro con hombro.

```text
....ee.....        ....ee.....
...........   →    ...ABCD....
...........        ...........
....ABCD...        ...........
```

**Enemigos en dos lados.** Los tres contra el que está solo, lejos de los otros.

```text
.....e.......        ....Ce.......
.............   →    ....AB.......
............e        ............e
...........e.        ...........e.
....ABC......        .............
```

**Una puerta.** Entra uno y los otros dos lo cubren en diagonal.

```text
.....e.....        .....e.....
#####.#####        #####A#####
...........   →    ....BC.....
...........        ...........
....ABC....        ...........
```

**Tres contra tres, de frente.** Dos atacan la punta de la línea y el tercero
los cubre.

```text
....eee....        ....eee....
...........   →    ......AB...
...........        .....C.....
...........        ...........
....ABC....        ...........
```

**Tres contra cinco en campo abierto.** La mejor ubicación da un valor
negativo: esa carga no conviene.

La maqueta muestra que el criterio es sensato. No prueba que ande en los mapas
reales, con fichas distintas y obstáculos; eso se mide en la etapa 2.

### 3.3 Quién va a cada casilla

Elegidas las casillas, se reparten de modo que el grupo camine lo menos posible.
Así los caminos no se cruzan, y el de adelante toma la casilla más lejana y le
abre lugar al de atrás.

En un paso angosto esto vale aunque el de atrás pegue mejor: si no puede llegar a
su puesto sin pasar por donde se queda un compañero, se cambian los puestos.

### 3.4 Dónde se usa

- **Al cargar o contracargar:** para todo el grupo a la vez.
- **Al ubicarse para cargar** (secciones 4.1 y 5).
- **En la pelea suelta:** para quien está libre, con los demás donde están.
  Quien ya está trabado se queda y golpea, como hoy.
- **En «Por el jefe» y en la persecución:** la misma cuenta. «Por el jefe» solo
  admite las casillas junto al jefe, y quien no entra lo cubre.

La línea de «Resistir» no cambia. Quién usa cada cosa, en la sección 7.

## 4. La carga

Son tres pasos: **ubicarse, correr y chocar.** Solo se espera en el primero.

### 4.1 Ubicarse

Es el momento de prepararse, **antes** de lanzar la carga. Reemplaza a formar la
línea: cada uno va por su camino hasta un lugar desde donde su carrera alcance,
a 4 pasos o menos de un buen lugar para atacar. Quien llega primero espera ahí a
los demás.

La forma de línea no hace falta. Existía para que nadie llegara solo y recibiera
todos los golpes, y con la carrera los golpes empiezan cuando terminó de correr
el grupo. Además, 461 de los 705 pulsos en línea se iban en formarla.

### 4.2 Cuándo se lanzan

**Cuando esperar un pulso más ya no mejora la carga.** En cada pulso se compara
el valor de lanzarse ahora con el de lanzarse en el siguiente:

- si todavía hay compañeros por ubicarse, esperan;
- si ya están todos los que pueden, se lanzan;
- en un pasillo donde solo entra uno, esperar no suma a nadie: se lanzan
  igual, y nadie queda esperando para siempre.

**Desde que se lanzan, nadie espera a nadie.** Salen todos en el mismo pulso.

### 4.3 La carrera

1. **Dura hasta 4 pulsos**, un casillero por pulso. Los dos bandos se mueven a
   la vez, así que tienen los mismos pasos.
2. **Nadie golpea** a quienes participan, y ellos tampoco golpean. No hay
   reacciones.
3. **Quien queda pegado a un rival se planta**, y el rival también. No se puede
   pasar de largo a través de una línea, ni esquivar la carga con un paso
   atrás en el último momento.
4. **En cada pulso se vuelve a mirar** la ubicación, porque el enemigo también
   se mueve. Se parte del plan que ya tenían y solo cambia si aparece uno mejor.
5. **Termina** cuando todos están en su lugar, cuando nadie puede acercarse más
   o al cuarto pulso.

Participan los que cargan y los rivales que pueden alcanzarlos en esos pasos.
**Los que ya estaban peleando en otro lado siguen a los golpes:** la carrera no
congela el resto del mapa.

### 4.4 Qué hace el que recibe la carga

Decide en el mismo pulso en que se lanza la carga, con la misma cuenta del
valor:

- **contracarga**, si le conviene ir al encuentro: sale corriendo ya, sin
  ubicarse antes, con los que estén a distancia;
- **se cierra en línea** donde está o en un paso cercano, si le conviene más;
- **huye**, si ya estaba quebrado.

Un guardia que no se enteró sigue en lo suyo.

### 4.5 El choque

Al pulso siguiente **pegan todos a la vez**, los dos bandos. **Tiene impulso
quien corrió** en esa carrera. En una contracarga lo tienen los dos, así que no
le da ventaja a ninguno: decide cómo quedó parado cada uno. Ahí mismo se sabe
cómo salió:

| Resultado | Cuándo |
|---|---|
| **La carga rompe** | Un enemigo retrocede, cae o queda rodeado sin compañeros. |
| **La carga se estrella** | Hubo choque y nadie cedió. |
| **La carga da en el vacío** | Nadie llegó a tocar a un enemigo. |

Con eso la carga termina y sigue la pelea común. Quien no llegó entra como
libre, con la misma forma de elegir casilla.

### 4.6 Cómo se ve

- «¡Carga!» al lanzarse. Los pulsos de la carrera pasan rápido y sin pausas.
- Un instante quieto antes de los golpes.
- Los golpes del choque se muestran juntos, no uno por uno.
- Al final, una frase: «La carga abre un hueco» o «La carga se estrella».

### 4.7 Situaciones confusas

| Situación | Qué pasa |
|---|---|
| Los dos bandos cargan | Es una sola carrera, con el mismo reloj para ambos. |
| Llega un enemigo nuevo durante la carrera | Si toca a alguien, se planta y pega en el choque. |
| Un enemigo se cruza en el camino | Frena a quien toca. Los demás recalculan sin él. |
| El enemigo sale corriendo | La carga da en el vacío y se decide si perseguir. |
| Uno de los nuestros ya estaba trabado | Sigue peleando, y los demás van a ayudarlo. |
| No hay lugar para todos | Entran los que caben y el resto cubre, pegado a ellos. |
| Alguien protege al rescatado o lleva el tesoro | Se queda detrás, como hoy. |

### 4.8 Lo que no cambia por ahora

**Los motivos para cargar** siguen siendo los de hoy: orden, apertura,
superioridad o contracarga. El valor de cada carga se anota en el registro. Con
esos datos se verá si conviene que también decida **si** cargar.
La propuesta de la 4.9 lo cambia.

### 4.9 Decidir si cargar (hecho, 2026-12-21)

Pedido después de la primera prueba jugable (2026-12-21): cargas que salgan
desde más lejos, con una corrida que se vea.

#### Lo que se midió

Con la carrera de 4, 6 y 8 pasos, en las mismas 84 partidas:

| Medida | 4 pasos | 6 pasos | 8 pasos |
|---|---|---|---|
| Distancia al rival más cercano al lanzarse (mediana) | 4 | 4 | 4 |
| Cargadores que se lanzan a 5 o más | 27 % | 34 % | 37 % |
| Pulsos del lanzamiento al final de la carga | 4,0 | 5,0 | 6,1 |
| Distancia al rival cuando se decide cargar (mediana) | 3 | — | 3 |
| Se lanzan en el pulso de decidir o el siguiente | 59 de 101 | — | 68 de 83 |

Con más pasos, la IA ya sale apenas decide. **Lo que falta es decidir antes:**
cuando decide cargar, el rival ya está a unos 3 casilleros.

#### Por qué decide tarde

1. **Quien espera en línea no vuelve a pensar.** Una línea («Juntos») dura
   hasta que termina (unos 12 pulsos) o hasta que el rival hace algo nuevo.
   Mientras tanto no se pregunta si convendría cargar.
2. **El orden de la lista decide antes que la cuenta.** «Juntos» va antes que
   «Cargar» en el repertorio: si un bando no es más numeroso, siempre forma la
   línea primero.
3. **Con bandos iguales casi no hay motivo.** Sin una orden, la carga necesita
   una apertura (un enemigo suelto, que aparece cuando ya están cerca),
   superioridad o una contracarga.
4. **El valor anotado no compara con la alternativa.** Es lo que rinde atacar
   desde donde están, contra no hacer nada: en una pelea pareja da cerca de 0,
   menos el camino (150 por paso y por persona). Por eso sale casi siempre
   negativo (−500 a −2000 en las partidas). Dice cuánto rinde atacar, no si
   rinde más que esperar.

#### Segunda versión (propuesta vigente)

La decisión no pasa por la distancia. Pasa por dos preguntas: **si hace falta
pelear** para lograr lo que vinieron a hacer, y **si cargando hacen más daño del
que reciben**. La distancia solo dice cuándo se lanzan, como en la 4.2.

1. **La orden del jugador sigue mandando**, como hoy.
2. **¿Hace falta pelear?** No se arriesga daño que no hace falta.
   - **Quien ataca** (rescatar, robar, matar): hace falta si no hay forma de
     llegar a lo suyo sin pasar por los enemigos. Se mira con la misma cuenta de
     rutas de «Por el objetivo» (7.4): si hay una ruta con un ataque de
     oportunidad como mucho, no se carga; va uno, como en la 7.4. Si lo que
     vinieron a buscar es un enemigo y otros lo cuidan, hace falta.
   - **Quien defiende:** hace falta si, esperando, el rival logra lo suyo: llega
     a lo que vino a buscar o se va con eso sin pasar por ellos. Se mira con la
     misma cuenta, desde el lado del rival.
   - **Quien se va** no carga, salvo que le cierren la salida (como hoy, «Abrirse
     paso»).
   - Si no hace falta, el plan sigue con lo suyo: escabullirse, ir por el
     objetivo o salir.
3. **¿Cargando hacen más daño del que reciben?** Se mira la **línea final**: cómo
   quedan todos los que cargan cuando ya tocaron al enemigo, en los puestos de la
   sección 3. Es la misma cuenta (heridas que se hacen menos las que se reciben,
   en el choque y la ronda siguiente, el peor caso de «se quedan» y «vienen»),
   **sin el costo del camino**: la carrera se corre a la vez y sin golpes. Un
   choque parejo da cerca de 0, no un número negativo como el que se anota hoy.
4. **¿Rinde más resistir en un paso angosto?** Solo si el enemigo ya está
   alertado (si no sabe de ellos, no va a venir) y si el paso está en el camino
   que el rival necesita para lograr lo suyo (un paso que puede rodear no
   sirve). Se cuenta con la misma regla: la línea en el paso y el rival que
   viene. Es la línea en un paso cercano que ya forma «Juntos».
5. **Qué se elige:**
   - Si resistir en el paso rinde más que la carga, resisten.
   - Si no, cargan cuando la línea final más un **incentivo** da más de 0.
   - **El incentivo** es un número chico y arbitrario a favor de cargar:
     `ARROJO`, 100 milésimos de herida (un décimo de herida, menos que un paso
     de camino). Esperar la ventaja es razonable (muchos jefes reales lo
     hacían), pero sin un empujón dos bandos parejos no cargan nunca. Vale para
     los dos bandos y reemplaza a la regla del empate de la primera redacción.
   - Si la carga da claramente menos, no cargan: esperan en línea. Si se
     estanca, al grupo el plan le ofrece la decisión al jugador, como hoy con la
     inactividad.
6. **Se vuelve a pensar en cada pulso** con rivales conocidos, también esperando
   en línea o en guardia. Si resulta caro, solo cuando algo cambia: alguien cae,
   aparece un rival o uno se mueve.
7. **La lista deja de decidir entre «Juntos» y «Cargar»:** decide la
   comparación. Quien recibe una carga elige igual (4.4): contracarga, resistir
   en un paso o cerrarse donde está.
8. **Los motivos** (apertura, superioridad, contracarga) quedan como la
   explicación que se muestra: cuál pesó más en la cuenta.
9. **El impulso sigue fuera del valor** (sección 8).
10. **El registro anota las cuentas** de cada decisión: si hacía falta pelear,
    la línea final de la carga y, si había, la del paso.
11. **La carrera pasa a 6 pasos.** Con la decisión tomada antes, se ubican a esa
    distancia y salen desde ahí. Con 8 aparecieron más pulsos sin progreso. Se
    vuelve a medir.

Usa la cuenta de rutas de la etapa 4 (7.4), así que se haría después de esa
etapa.

#### Cómo quedó (2026-12-21)

- `cuentas_de_carga` (en `maniobras/cargar.rs`) junta las tres preguntas: si
  hace falta pelear, la línea final (`Evaluador::linea_final`, sin camino) y
  el paso angosto (`valor_esperando`, con el rival que viene). Cargan si la
  línea final más `ARROJO` da más de 0 y más que el paso.
- «Juntos» y «Cargar» usan la misma cuenta: la línea solo se forma si hace
  falta pelear y la carga no rinde. Ante un ataque rival se elige como en la
  4.4. Esperando en línea, se vuelve a pensar cada pulso.
- En «Asaltar», sin maniobra y sin necesidad de pelear, el plan sigue con lo
  suyo (va al objetivo o sale).
- Motivo nuevo para la pantalla y el registro: «línea final», cuando no hay
  apertura ni superioridad.
- La carrera pasa a 6 pasos.
- **Un arreglo que hizo falta:** las llegadas no contaban a la gente que no
  pelea. Un vendedor en un pasillo de un casillero dejaba al grupo cargando
  37 veces seguidas contra el vacío. Ahora las llegadas y el alcance de la
  carrera no cruzan a nadie que no sea de los nuestros.

Medido en las 96 partidas (las 84 de antes más el caso de la 4.5):

| Medida | Antes | Ahora |
|---|---|---|
| Cargas lanzadas | 75 (+16 contracargas) | 98 (+23) |
| Cargadores que se lanzan a 5 o más | 27 % | 39 % |
| Pulsos del lanzamiento al final | 4,0 | 5,1 |
| Dan en el vacío | 20 | 18 |
| Banco: éxitos / capturas / retiradas / bloqueos | 44 / 31 / 16 / 1 | 38 / 35 / 18 / 2 |
| Rendimiento (suma de medias, 66 escenarios) | 175 y 166 ms | 175 y 177 ms |

No se llegó a la mitad lanzándose desde 5 o más. Los 2 bloqueos son los
mismos que la referencia del banco. No se midió todavía si la cuenta acierta
(cargas con línea final a favor que hirieron más de lo que recibieron).

#### Cómo se comprueba

| Medida | Hoy | Buscado |
|---|---|---|
| Distancia al rival al decidir cargar (mediana) | 3 | Más lejos: sale de la cuenta, no de un número fijo |
| Cargadores que se lanzan a 5 o más | 27 % | La mitad o más |
| La cuenta acierta: cargas con línea final a favor que en el choque hicieron más heridas de las que recibieron | Sin medir | La mayoría |
| Cargas sin necesidad (había ruta al objetivo), sin contar las órdenes | Sin medir | Ninguna |
| Cargas que dan en el vacío | 20 de 89 | Sin subir mucho |
| Banco | Sin bloqueos nuevos | Igual |
| Rendimiento | — | Dentro del 10 % |

#### Riesgos

- **Desde lejos el rival la ve venir:** puede contracargar o cerrarse. Es parte
  del juego, pero puede subir «da en el vacío».
- **Con bandos iguales en campo abierto, la cuenta da cerca de 0.** Decide el
  incentivo. Si cargan demasiado o demasiado poco, se ajusta ese número.
- **Saber qué necesita el rival** (para defender y para el paso angosto) es una
  lectura de su objetivo. Los defensores la tienen: saben qué cuidan. El grupo
  sabe lo que vino a buscar.
- **Más cálculo:** una cuenta de rutas y hasta dos de valor por bando en cada
  pulso. Se mide primero.

#### Primera versión (descartada, 2026-12-21)

> Descartada por el usuario: decidía mirando la distancia y comparaba con
> esperar en cualquier lugar. La segunda versión decide por el daño de la línea
> final y por si hace falta pelear, y compara con resistir en un paso angosto.

1. **Una pregunta con dos respuestas, en la misma cuenta.** En cada pulso en que
   el rival está al alcance de una carga (alguno de los nuestros llega a un buen
   lugar de ataque en lo que dura la carrera más dos pasos), el bando compara:
   - **Cargar:** lo que rinde atacar desde los puestos que alcanza la carrera,
     con la cuenta de la sección 3 (el peor caso de «se quedan» y «vienen»). Los
     pasos de la carrera no cuestan: se corren a la vez y sin golpes. Los de
     ubicarse, sí.
   - **Esperar:** lo que rinde quedarse donde está, o en la línea que formaría,
     y que el rival venga. La misma cuenta, sin camino.
   Carga si cargar rinde más que esperar por más de `MEJORA_MINIMA`.
2. **A igual valor, carga quien vino a atacar.** El que asalta tiene que ir; el
   que defiende puede esperar. Así dos bandos parejos no se quedan mirando.
3. **Se vuelve a pensar en cada pulso**, también esperando en línea o en
   guardia, pero solo con el rival al alcance de una carga: lejos no se calcula
   nada.
4. **La lista deja de decidir entre «Juntos» y «Cargar».** Decide la
   comparación. «Juntos» queda como la forma de esperar, y la contracarga sigue
   como en la 4.4.
5. **La orden del jugador sigue mandando**, como hoy. Los motivos (apertura,
   superioridad, contracarga) quedan como la explicación que se muestra: cuál
   pesó más en la cuenta.
6. **El impulso sigue fuera del valor** (sección 8).
7. **El registro anota las dos cuentas** cada vez que se decide: cargar contra
   esperar.
8. **La carrera pasa a 6 pasos.** Con 8 aparecieron más pulsos sin progreso;
   con decisiones desde más lejos, 6 debería alcanzar. Se vuelve a medir.

##### Cómo se comprobaba

| Medida | Hoy | Buscado |
|---|---|---|
| Distancia al rival al decidir cargar (mediana) | 3 | 5 o más |
| Cargadores que se lanzan a 5 o más | 27 % | La mitad o más |
| Cargas que dan en el vacío | 20 de 89 | Sin subir mucho |
| Banco | Sin bloqueos nuevos | Igual |
| Rendimiento | — | Dentro del 10 % (se piensa en más pulsos) |

##### Riesgos que tenía

- **Desde lejos el rival la ve venir:** puede contracargar o cerrarse. Es parte
  del juego, pero puede subir «da en el vacío».
- **El grupo carga más por su cuenta.** Hoy ya lo hace con una apertura o
  superioridad; con la propuesta, también cuando rinde más que esperar. El
  jugador lo sigue pudiendo frenar con otra orden.
- **Más cálculo:** dos cuentas por bando en cada pulso con el rival cerca. Se
  mide primero.

## 5. El lugar desde donde cargar en silencio

Hoy cada uno toma la casilla más barata alrededor del enemigo, y así se separaron
dos y uno. Pasa a elegirse **un lugar para todo el grupo**:

- es el mismo «ubicarse» de 4.1, con una condición más: que todos lleguen sin
  ser vistos;
- entre los lugares posibles, el que da la mejor carga según la sección 3; si
  empatan, el más cercano;
- a distancia de carrera: hasta 4 pasos en vez de 2, más lejos del guardia. No
  hace falta que las casillas sean vecinas.

**Para saber qué vigila un guardia se usa su rutina real.** Hoy, una casilla que
miró de paso queda marcada como vigilada siempre. Por eso falló el lugar elegido
contra el mercader.

La rutina dice **qué** casillas vigila cada guardia que el grupo vio. **Cuándo**
las vigila lo sigue deduciendo de lo que observó: conocer también los tiempos
exactos es lo que se descartó en el PLAN-2026-089, porque se escabullían con una
precisión que no es natural.

Si no ven a ningún enemigo, o no hay un lugar al que lleguen todos sin ser vistos,
cargan desde donde están.

## 6. Los caídos en plena pelea

**Mientras hay combate, nadie levanta a un caído**, en ninguno de los dos
bandos. Se retira la maniobra «Al caído». De 18 veces que el grupo levantó a
alguien peleando, en 15 lo dejó en el suelo antes de 10 pulsos.

Al salir o retirarse sí se los llevan: ver
[la evacuación](./encuentros-evacuacion.md).

### Para retomar después

Se guarda como tema propio, porque sus partes dependen unas de otras:

- **El drama de «¡Al caído!».** Que el grito vuelva con algo que valga la pena:
  rodearlo y no dejar que se acerquen.
- **Que el enemigo remate.** Son pocas líneas, pero cambia mucho el juego. Un
  caído con un enemigo libre al lado muere en un pulso, para siempre, cuando hoy
  termina capturado. Si es tu personaje se acaba la partida, porque todavía no
  hay sucesión.
- **Que el enemigo se lo lleve.** Falta definir quién lo carga, adónde y cómo se
  lo rescata en el camino.

Sin la respuesta del grupo, las dos últimas solo lo perjudican. Por eso no
entran ahora.

## 7. Que las lógicas no se pisen

### 7.1 El problema

El juego ya tiene una máquina de estados: el **plan** del grupo (infiltrarse,
emboscar, asaltar, salir, retirarse). Hay uno solo activo y al cambiar se apaga
el anterior. Pero estas decisiones quedaron **afuera** de ella:

- «Por el objetivo», «Resistir», «Cargar» y «Por el jefe» son marcas que se
  agregan al plan Asaltar. Puede haber varias a la vez y se consultan en 26
  lugares de 13 archivos. Ahí es donde se pisan.
- «Cargar» y «Por el jefe» existen dos veces: como marca y como maniobra.
- Con «Por el objetivo» activo, elegir «Cargar» no hace nada, según el código.

### 7.2 Un plan por grupo, una tarea por persona

**1. El plan dice qué busca el grupo. Hay uno solo.** «Resistir» y «Por el
objetivo» pasan a ser planes, como los demás. Elegir una opción es cambiar de
plan, y las marcas compartidas desaparecen.

**2. El plan le da una tarea a cada persona. Tiene una sola.** Dos personas
pueden hacer cosas distintas a la vez; una persona, nunca dos.

| Tarea | Con qué decide | ¿Pesa estar juntos? |
|---|---|---|
| **Golpear** | No se mueve. Elige a cuál de los que tiene pegados. | No hace falta: no se mueve. |
| **Sumarse a la pelea** | La cuenta del valor, contando a los que pelean. | Sí, como un criterio más. |
| **Ir al objetivo** | La ruta, arriesgando como mucho un ataque de oportunidad (7.4). Lo hace uno solo. | No. |
| **Cargar** | La cuenta del valor, para todos los que cargan. | Sí, como un criterio más. |
| **Formar la línea** | La línea. | Sí, es su razón de ser. |

**3. Las reglas valen para todos y no conocen los planes:** el bono, la carrera,
los golpes.

### 7.3 Quien está pegado a un enemigo, golpea

En los planes de combate, **el plan solo decide qué hacen los que están libres.**
Moverse estando pegado cuesta un golpe, así que quien está pegado se queda y
golpea, con cualquier plan. Eso deja muy poco que combinar:

| Plan | El que está libre | Termina |
|---|---|---|
| **Asaltar** | Carga con los demás; si ya hay pelea, se suma. | Objetivo en mano → Salir. Quebrados → Retirada. |
| **Resistir** | Va a su lugar en la línea. | Se rompe la línea o no viene nadie → Asaltar. |
| **Por el objetivo** | Uno va al objetivo. Los demás se pegan a los enemigos sueltos. | Objetivo en mano → Salir. Quebrados → Retirada. |

Hay tres excepciones:

- **«Por el objetivo»:** el elegido para ir puede despegarse (7.4).
- **Salir o retirarse:** se despegan (ver
  [la evacuación](./encuentros-evacuacion.md)).
- **La carrera de una carga:** nadie golpea hasta el choque.

### 7.4 «Por el objetivo»: va uno y los demás retienen

**Va uno solo: el que tiene el camino con menos riesgo.** Los demás se pegan a
los enemigos para que no puedan perseguirlo.

Se había acordado que fueran todos los que tuvieran ruta. Se descartó: los
enemigos quedaban libres, volvían a acercarse y golpeaban a cada uno que
intentaba seguir, pulso tras pulso.

#### Quién puede ir

Puede ir quien llega caminando, sin atravesar paredes, muebles ni enemigos, y
**arriesgando como mucho un ataque de oportunidad en todo el camino.**

- Cada enemigo pegado al casillero **que dejás** puede golpearte: cuenta uno por
  cada enemigo.
- Llegar al lado de un enemigo no cuesta nada. Cuesta moverse de ahí.
- El enemigo que ya tenés pegado también cuenta.

| Situación | Ataques | ¿Puede ir? |
|---|---|---|
| Libre, con el camino despejado | 0 | Sí |
| Libre, y tiene que pasar junto a un enemigo (un casillero) | 1 | Sí |
| Pegado a un enemigo, con el resto despejado | 1 | Sí |
| Libre, y tiene que pasar entre dos enemigos | 2 | No |
| Pegado a un enemigo, y tiene que pasar junto a otro | 2 | No |
| Pegado a dos enemigos | 2 | No |

Se cuenta con los enemigos donde están en ese momento, sin adivinar adónde irán.

#### A quién se elige

De los que pueden, va el que arriesga menos ataques. A igualdad, el de camino más
corto. Si nadie puede, todos pelean y se vuelve a mirar en el pulso siguiente.

**El elegido no se cambia en el camino.** Deja de ir solo si llega, si lo
detienen, si cae o si se queda sin ruta. Recién ahí se elige de nuevo. Un ataque
de oportunidad que acierta detiene, como hoy: el detenido pelea, y puede volver a
ser elegido **cuando ya no tenga a nadie pegado.**

#### Qué hacen los demás

- **El que está pegado a un enemigo, golpea.** Así ya lo está reteniendo.
- **El que está libre va a pegarse a un enemigo suelto,** uno que no tenga a
  nadie al lado. Primero, al que esté más cerca del que va. Cada uno a un enemigo
  distinto.
- **Si no quedan enemigos sueltos,** los libres se suman a la pelea.
- **Si no hay enemigos a los que retener,** acompañan al que va.

Es la tarea «Sumarse a la pelea» con otra prioridad: en Asaltar conviene
juntarse contra uno; acá, que no quede ninguno suelto. No hace falta una cuenta
nueva.

**Retener funciona con las reglas que ya existen:** el enemigo que quiera irse
detrás del que va recibe un ataque de oportunidad, y si acierta queda detenido.

#### Detalles

- **Los que retienen no esperan ni corren** como en una carga. Van y se pegan.
- **El personaje del jugador** puede ser el elegido, como cualquiera.
- **Sirve igual para matar, robar o rescatar.** Si el objetivo es una persona a
  matar, al llegar la golpean a ella primero. Hoy, en esas misiones, la opción le
  ordena a Asaltar ir «Por el jefe»; esa orden desaparece.
- **«¡A la cabeza!» es otra cosa.** Es la maniobra que un grupo decide solo en
  medio de un asalto: los que están libres van por el líder rival cuando queda
  expuesto o cuando están desesperados. Es la actual «Por el jefe» con otro
  nombre en pantalla, para no confundirla con el plan. También la usan los
  guardias.
- **Si todavía no saben dónde está**, el elegido busca por dónde seguir con el
  mismo criterio.
- **Con el objetivo en mano**, el grupo entero pasa al plan Salir.

### 7.5 La carga dentro de Asaltar

Los tres pasos de la sección 4 son estados, siempre en ese orden:

```text
  Ubicarse ──► Correr ──► Chocar ──► Pelear
      │           ▲
      └───────────┘  si el enemigo se lanza primero: contracargan
```

El grupo está en uno solo de esos estados. Después del choque, los que quedaron
pegados golpean y los libres se suman, como en cualquier pelea.

«Cargar» no es un plan aparte, sino una maniobra de Asaltar. Si el jugador la
elige con otro plan activo, el grupo pasa a Asaltar.

### 7.6 Por qué esta forma

- **Entra en lo que ya hay.** El plan único y la tarea por persona existen en el
  código. «Por el jefe» ya reparte así: los libres van por el jefe y los
  trabados pelean.
- **Cada plan y cada tarea quedan en su archivo.** Agregar uno no obliga a
  revisar los otros.
- **Se puede hacer primero y comprobar.** Pasar las marcas a planes no debería
  cambiar ninguna partida, salvo la orden que hoy no hace nada.

La alternativa era una sola cuenta con todos los criterios mezclados, cada uno
con su peso. Se descarta: al tocar un peso cambia todo lo demás, y no se puede
saber por qué alguien hizo algo.

## 8. Los números elegidos

| Número | Por qué | Cómo se revisa |
|---|---|---|
| Un ataque de oportunidad en el camino al objetivo | Con cero, a veces no podría ir nadie. | Se mide cuántos llegan y cuántos caen. Si caen demasiados, se busca un criterio menos riesgoso. |
| Bono hasta +2 | Uno por cada costado. Sin tope, ocho guardias juntos serían casi imposibles de golpear. | Acordado. |
| Carrera de 4 pulsos | Hoy llegaría en ese plazo el 63 % de los que cargan, con todos yendo a un mismo enemigo. | Se mide de nuevo después de la etapa 2. |
| Dos rondas en el valor | Con una sola, no pesa que un enemigo caiga y deje de pegar. | Banco de pruebas. |

El impulso no entra en el valor: al contarlo en la maqueta, algunos se separaban
del grupo para pegar primero.

## 9. Riesgos

- **Tiempo de cálculo.** La maqueta prueba todas las ubicaciones; el juego no
  puede. Partirá de una buena y la mejorará de a un cambio. Es lo primero que se
  mide, sobre todo con ocho guardias cargando.
- **Cargas que no encuentran a nadie.** Si pasa seguido, revisar cuándo se lanzan.
- **El grupo puede volverse más cauto.** El bono también protege a los enemigos.
- **Puede no alcanzar la gente para retener a todos.** En 11 partidas viejas con
  «Por el objetivo», en 199 de 290 pulsos con enemigos cerca (69 %) había
  compañeros libres para todos los enemigos sueltos. En el resto, alguno habría
  podido perseguir al que va. Son partidas jugadas con la lógica de hoy: sirven de
  orientación, no de pronóstico.
- **Los que retienen se separan,** y pierden el bono por estar juntos. Es el
  precio de esta orden.

## 10. Dónde toca el código

Todo en `crates/desert-tiger-core/src/encuentros/`, salvo la presentación.

| Parte | Hoy | Cambio |
|---|---|---|
| Bono | `mod.rs`, `apoyo_en_defensa`; `reglas/golpear.rs`, `margen` | Contar a los de al lado del atacado, tope 2, también en el margen. |
| Bono, en la IA | `direccion/postura.rs`, `intercambio` y `acierto_relativo` | La misma regla. |
| Elegir casilla | `blanco_de_carga`, `acometida` y `repartir_casillas` (`maniobras/cargar.rs`); `casilla_de_pelea` (`combate.rs`); `casilla_de_ataque` (`postura.rs`) | Se reemplazan por una sola. |
| Espera | `acompasar_carga` y su segunda pasada (`reparto.rs`), `LLEGADA_PAREJA` | Se borran. |
| Línea de la carga | `seguir_carga` y sus pasos (reunión, avance, columna), `adelantar`, `ACOMETIDA`, `CHOQUE_CARGA` | Se borran; los reemplazan 4.1, 4.2 y 4.5. La línea queda solo en `juntos.rs`. |
| Carrera | No existe | Un estado del encuentro que consultan los golpes y el movimiento. |
| Lugar para cargar | `planes/sigilo.rs`, `lugar_para_cargar` y `arrimados`; `memoria_vigilancia.rs`, `leer` | Lugar de grupo y rutina real. |
| Caídos | `maniobras/al_caido.rs` | Sale del repertorio. |
| Planes | `Consigna` y sus 26 consultas; `planes/asaltar.rs`; `planes/oportunidades.rs` | «Resistir» y «Por el objetivo» pasan a `TipoPlan`. Las marcas que quedan son pasos propios de un plan. |
| Tareas | `Papel` (`direccion/comportamientos.rs`) | Se conserva; el plan guarda quién es el elegido para ir al objetivo. |
| Ruta al objetivo | `rutas` (`direccion/postura.rs`) cuenta las reacciones solo al dejar la casilla de partida | Contarlas en todo el camino, con tope de una. |
| Presentación | `encuadre.rs` (app) y `encuentro.rs` (terminal) | Ritmo de la carrera y golpes juntos. |
