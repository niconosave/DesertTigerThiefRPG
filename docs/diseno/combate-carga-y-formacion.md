# Combate: la carga y la formación

| Campo | Valor |
|---|---|
| Estado | Diseño aceptado por el usuario (2026-12-21). Hechas las etapas 1, 2 y 4, la carrera y la 4.9. La 4.10 está en código hasta su paso 3.6.4; la 4.11 es una propuesta, sin código (2026-12-22) |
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

> **4.10, punto 1 (propuesta):** los compañeros de al lado también bajan la
> chance de que te empujen: 25 %, 20 % y 15 %.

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
- **Al ubicarse para cargar** (secciones 4.1 y 5). *La 4.10 propone
  reemplazarlo por la simulación de la carga.*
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

> **4.10, punto 2 (propuesta):** «Ubicarse» rompe la línea y se arrima de más.
> Lo reemplaza un solo arrime que forma la línea de «Juntos» alrededor de un
> líder, al borde de la carrera.

### 4.2 Cuándo se lanzan

**Cuando esperar un pulso más ya no mejora la carga.** En cada pulso se compara
el valor de lanzarse ahora con el de lanzarse en el siguiente:

- si todavía hay compañeros por ubicarse, esperan;
- si ya están todos los que pueden, se lanzan;
- en un pasillo donde solo entra uno, esperar no suma a nadie: se lanzan
  igual, y nadie queda esperando para siempre.

**Desde que se lanzan, nadie espera a nadie.** Salen todos en el mismo pulso.

> **4.10, punto 2 (propuesta):** se lanzan cuando están en posición: el líder a
> 6 pulsos o menos del blanco y los demás formados.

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

> **4.10, punto 3 (propuesta):** el punto 4 se reemplaza. La carrera se calcula
> una sola vez, al lanzarse, y cada uno recorre su camino fijo.

### 4.4 Qué hace el que recibe la carga

Decide en el mismo pulso en que se lanza la carga, con la misma cuenta del
valor:

- **contracarga**, si le conviene ir al encuentro: sale corriendo ya, sin
  ubicarse antes, con los que estén a distancia;
- **se cierra en línea** donde está o en un paso cercano, si le conviene más;
- **huye**, si ya estaba quebrado.

Un guardia que no se enteró sigue en lo suyo.

> **4.10, punto 5 (propuesta):** contracargar y esperar en línea se comparan
> con la simulación de la carga y la cuenta del choque, no por proporción de
> gente.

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
9. **El impulso sigue fuera del valor** (sección 8; desde la 4.10, la cuenta de la carga simulada sí cuenta el empuje del impulso: ver 4.10, punto 5).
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
6. **El impulso sigue fuera del valor** (sección 8; desde la 4.10, la cuenta de la carga simulada sí cuenta el empuje del impulso: ver 4.10, punto 5).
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

### 4.10 La carga calculada una vez (propuesta, 2026-12-22)

Sale de la segunda prueba jugable: 10 partidas del 2026-12-21, después de la
4.9. Sin código hasta el visto bueno.

#### Lo que se vio

| Medida, en las 10 partidas | Valor |
|---|---|
| Empujes y heridas | 66 y 65 |
| Empujados que tenían un compañero al lado | 41: 21 lo conservan, 13 lo recuperan en 3 pulsos, 7 lo pierden y quedan pegados a un enemigo |
| Pulsos en que el bando está en línea de cara al enemigo | 13 % ubicándose para cargar; 72 % esperando en «Juntos» |
| Carreras que usan los 6 pulsos completos | 14 de 17 |

- **La línea bien formada es la de «Juntos», no la de «Ubicarse».** En
  «Ubicarse», cada uno camina hacia su propia casilla de ataque hasta quedar a
  6 pasos. Como cada uno tiene la suya, quedan a distancias distintas. En la
  partida `1797901090`, dos líneas perfectas enfrentadas quedaron torcidas a
  los dos pulsos de dar la orden de cargar.
- **Se arriman de más.** Cada pulso se vuelve a elegir la casilla de ataque de
  cada uno. Si cambia a una más lejana, el que ya estaba listo vuelve a
  avanzar. Nunca retroceden.
- **El arrime escondido termina pegado al enemigo.** El lugar para cargar en
  silencio (sección 5) es el de mejor valor, y ese valor cobra 150 por cada
  paso de camino hasta el enemigo: gana el más cercano. En `1797901347` quedó
  al lado de Kazir.
- **Durante la carrera también se recalcula todo:** la casilla de ataque de los
  que corren y la línea del que recibe. En `1797901254`, pulsos 83 a 86, Kazir
  va y vuelve entre dos casillas, y Ashur y Nadin se cambian de lugar en la
  línea cada pulso.
- **La 4.9 quedó a medias.** La cuenta decide si cargar, pero su línea final
  sale del reparto de la sección 3, no de la carga que después se corre. Y el
  que recibe elige entre contracargar o esperar con una cuenta más vieja, por
  proporción de gente, que no se compara con la de la 4.9.

#### Qué cambia

1. Los compañeros al lado también bajan la chance de que te empujen.
2. Un solo arrime, escondido o a la vista, que deja al grupo formado en línea
   alrededor de un líder, al borde de la carrera y no más cerca.
3. La carrera se calcula una sola vez, al lanzarse, para los dos bandos.
4. La cuenta de la 4.9 mide esa misma carga.
5. El que recibe compara sus opciones con la misma simulación y la misma
   cuenta.
6. Se puede cambiar de lugar con un civil.
7. Las flechas muestran la carga y la contracarga en dos colores.

#### 1. El empuje

Hoy un acierto justo (margen de 0 a 4) siempre empuja. Pasa a empujar solo si
el margen llega al número de compañeros que el atacado tiene al lado, hasta 2.
Si no llega, el atacado para el golpe, que cuenta como fallado.

En una pelea pareja:

| Compañeros al lado | Falla o lo para | Lo empujan | Lo hieren |
|---|---|---|---|
| Ninguno | 45 % | 25 % | 30 % |
| Uno | 55 % | 20 % | 25 % |
| Dos o más | 65 % | 15 % | 20 % |

«Al lado» es lo mismo que en el bono (sección 2): diagonales incluidas.

No cambia:
- adónde va el empujado (la casilla libre más lejos del atacante);
- que el acorralado, sin casilla adonde ir, quede herido;
- las reacciones: un acierto detiene;
- la herida con impulso, que también empuja.

La cuenta de la IA tampoco cambia, porque no cuenta los empujes.

#### 2. Un solo arrime

Hoy hay tres formas de acercarse antes de cargar:
- el lugar para cargar en silencio (sección 5);
- «Ubicarse» (4.1);
- con la orden de cargar desde lejos, ir como en la pelea suelta hasta que
  alguien esté a 8 pasos del contacto.

Quedan en una sola: **el arrime**.

**Cuándo hay arrime:**

- Con «Formar línea y cargar» (desde el mirador o sin paso oculto): escondido.
- Cuando se decide cargar en pleno combate, por la cuenta de la 4.9 o por la
  orden del jugador: a la vista.
- Si ya están en posición, no hay arrime: se lanzan.

**En posición para cargar:**

1. **El líder llega.** El líder es el que llega antes a una casilla de ataque
   del blanco, contando los desniveles. Tiene que llegar en 6 pulsos o menos,
   lo que dura la carrera.
2. **Los demás están formados,** cada uno en su casilla de la formación. Si en
   el último pulso ninguno de los que faltan se acercó a la suya, se lanzan
   igual: los que faltan corren desde donde están.
3. **Escondidos,** solo en el arrime escondido: todos en casillas donde nadie
   mira.

**Cómo se arriman:**

- **El líder y el blanco se eligen al empezar** y no cambian mientras sirvan.
  - El blanco, con «Formar línea y cargar», es el de siempre: el objetivo si
    está a la vista; si no, quien lo cuida.
  - En combate, el blanco es el que dio mejor la cuenta de la 4.9.
  - Si el líder cae o se queda sin camino, se elige otro.
- **El destino del líder** es la primera casilla de su camino desde la que
  llega al blanco en 6 pulsos o menos: el borde de la carrera, no la casilla
  de ataque.
  - Escondidos, por su camino escondido.
  - Se conserva mientras sirva. Si el blanco se aleja y el líder ya no llega,
    se busca otro destino; si se acerca, no.
- **Los demás forman alrededor del destino del líder** con la formación de
  «Juntos»: una línea de cara al blanco, con filas detrás si no entran y
  cortada por las paredes.
  - El líder va a la casilla del medio de la primera fila.
  - El jefe del grupo, como en «Juntos», va a la más segura de las demás.
- **Escondidos, la línea tiene que quedar donde nadie mira.**
  - Si alguna casilla está vigilada, se prueba con la casilla siguiente del
    camino del líder.
  - Si ninguna sirve, toman las casillas sin vigilancia más cercanas al
    destino del líder, como hace hoy el lugar para cargar.
- **Van todos a la vez,** cada uno a su casilla. El que llega espera. Se lanzan
  apenas están en posición.
- **Si los descubren** durante el arrime escondido, siguen con el mismo arrime
  a la vista. Si ya están en posición, se lanzan.
- **La orden de cargar desde lejos** también se arrima: ya no hace falta que
  alguien esté a 8 pasos del contacto para empezar.

Sin camino escondido siguen, como hoy, desde donde están después de esperar:
el arrime pasa a ser a la vista.

#### 3. La carrera, calculada una vez

**Cuándo se calcula.** En el pulso en que se lanzan, después de que el rival
eligió qué hacer: contracargar, esperar en línea o huir. Se calcula una vez,
para los dos bandos, y se guarda en la carrera. Ya no se vuelve a calcular en
cada pulso.

**El blanco, el líder y su camino.**

- Se prueban como blancos los enemigos a los que algún corredor llega dentro
  de la carrera, del más cercano al más lejano, hasta 3.
- Para cada blanco, el líder es el que llega antes a una casilla de ataque, y
  se simula la carga entera.
- Gana el blanco cuya simulación da mejor la cuenta del choque (3.1).
- El camino cuenta los desniveles: un paso que tarda dos pulsos, tarda dos
  pulsos.
- **En una contracarga,** el líder rival es el blanco. Recorre el mismo camino
  al revés y se encuentran en el medio.

**Los compañeros conservan su lado.**

- El rumbo del líder, en cada pulso, va hacia la casilla de su camino que está
  3 pasos más adelante, o hacia la última si quedan menos.
- «Derecha» e «izquierda» son respecto de ese rumbo. Así sirven también para
  líneas que no son paralelas al mapa.
- Al lanzarse, cada compañero pegado al líder anota su lugar respecto de él: de
  qué lado y a cuántas casillas, más adelante o más atrás. Los pegados a esos,
  respecto de ellos, y así en cadena.
- En cada pulso, el lugar de cada uno es el que anotó, puesto junto a donde
  está el líder y girado según su rumbo. Su camino no tiene límite de largo:
  hace lo que alcanza en la carrera.
- **Al final,** cada uno va a la casilla de ataque libre más cercana a su
  lugar. Se reparten de izquierda a derecha, en el orden en que venían.
- **Paredes y embudos.** Si el lugar de alguien es una pared o queda fuera del
  paso, va a la casilla libre más cercana sobre el rastro del líder. Entran
  detrás de él en el orden de la cadena: primero los más cercanos al líder.
- **En una contracarga,** los compañeros del líder rival hacen lo mismo de su
  lado, en espejo, y quedan enfrentados de a pares.
- **Quien no está en la cadena,** porque estaba separado del grupo, va primero a
  atacar a un enemigo, con la cuenta de la sección 3. Si no llega a ninguno,
  va a quedar al lado de los suyos.

**El que espera en línea.** Si el rival eligió esperar en línea, sus pasos
hasta sus casillas de la línea también se calculan una vez y quedan fijos.
«Juntos» no rearma la línea mientras su bando está en la carrera.

**Si el rival huye,** no se calcula nada de su lado. Los que cargan van a las
casillas calculadas y los que huyen se mueven como siempre. La carga da en el
vacío.

**La simulación** avanza pulso por pulso, con los dos bandos a la vez y sin
que dos queden en la misma casilla. Si la casilla siguiente de alguien está
tomada, espera ese pulso. El resultado es el camino de cada uno, pulso por
pulso.

**En cada pulso de la carrera,** cada uno da el paso siguiente de su camino. Lo
único que se mira es si esa casilla quedó ocupada por alguien que no está en
la simulación:

- si es un civil, se cambian de lugar (punto 6);
- si es otro, espera ese pulso. Si al siguiente sigue ocupada, se le busca otro
  camino solo a él, sin tocar los de los demás.

El resto de la carrera no cambia:
- nadie golpea hasta el choque;
- quien queda pegado a un rival se planta;
- termina cuando todos llegaron o quedaron plantados, cuando nadie avanzó o a
  los 6 pulsos;
- después del choque, pelea común.

#### 4. La cuenta de la 4.9 mide la misma carga

- **La línea final** pasa a ser la cuenta del choque (3.1) con las casillas en
  que termina cada uno según la simulación del punto 3, como si ya estuvieran
  en posición. Reemplaza al reparto de la sección 3.
- **Resistir en un paso angosto** se mide igual: la simulación de la carga
  rival contra nuestra línea en el paso, con la misma cuenta.

Lo demás de la 4.9 queda igual: si hace falta pelear, `ARROJO` y la comparación
con el paso.

#### 5. El que recibe la carga

Elige con la misma simulación y la misma cuenta, en milésimos de herida:

- **Contracargar:** la simulación de las dos cargas, que se encuentran en el
  medio.
- **Esperar en línea:** la simulación de la carga rival contra su línea.
- **Dónde formar la línea,** en el lugar o contra un paso cercano, se elige
  también con esta cuenta, en vez de la proporción de gente. Si no, la línea
  elegida podría rendir menos que otra y la comparación con contracargar
  saldría torcida. *Agregado al revisar el código.*
- **Huir,** como hoy: solo si ya está quebrado.

Contracarga si rinde más que la línea; a igual valor, espera en línea.

**El empuje de la carga entra en la cuenta** (agregado 2026-12-22, con el
código). Heridas pueden hacer todos, también quien espera quieto. Pero la
herida de quien llega corriendo, en el primer choque, además empuja al herido
para atrás (`resolver_golpes`), y eso es lo que rompe una línea. Sin contarlo,
la cuenta veía igual recibir quieto que contracargar, y elegía esperar aunque
rindiera peor. Ahora cada herida esperada del primer choque, de quien corrió en
la simulación, vale además `EMPUJE`, media herida. En una contracarga lo tienen
los dos bandos; esperando quieto, solo el que llega. Reemplaza al premio fijo
de antes (`VENTAJA_IMPULSO`, medio combatiente para la contracarga).

Elige cuando elige hoy: cuando empieza la carga rival (puede responder a su
arrime) y otra vez en el pulso en que se lanza.

#### 6. Cambiar de lugar con un civil

Es una regla para todos: los dos bandos, en combate o no. Civil es quien no
pelea: sirvientes y gente de la calle. Un guardia desprevenido no es un civil.

- **Al planear un camino,** la casilla de un civil cuenta como 2 pasos en vez
  de cerrar el paso. Si hay un camino libre casi igual de corto, se prefiere;
  si atravesar al civil ahorra mucho, se lo atraviesa.
- **En los caminos escondidos,** pasar por un civil cuenta como ser visto.
- **El cambio dura un pulso,** como cualquier paso. El que avanza entra a la
  casilla del civil y el civil pasa a la que se dejó. Solo si el civil no se
  mueve ese pulso.
- **El civil ve a quien se cambia con él,** como hoy un guardia desprevenido ve
  al intruso con el que choca.
- **Entre compañeros no se agrega ningún cambio,** por el riesgo de que se
  cambien una y otra vez. Sigue lo de hoy: dos del mismo bando pueden
  intercambiar casillas si los dos se mueven a la vez.

Reemplaza el arreglo de la 4.9: hoy un civil cierra las llegadas y el alcance
de la carrera.

#### 7. Las flechas

- **En la carrera,** cada uno muestra lo que le falta de su camino fijo: la
  carga en un color y la contracarga en otro.
- **En el arrime,** cada uno muestra su camino hasta su casilla de la formación
  y la casilla, como la línea de «Juntos».

Es un paso aparte, después de la carrera.

#### 8. Los números

| Número | Por qué | Cómo se revisa |
|---|---|---|
| Rumbo hacia 3 casillas adelante | Con 1, el rumbo gira en cada zigzag del camino; con 3, sigue la dirección general. | Se mira en las partidas que el rumbo no salte. |
| Un civil cuenta como 2 pasos | Más caro que un paso libre, para preferir el rodeo corto. | Banco y partidas: que no se atraviesen civiles sin necesidad. |
| Hasta 3 blancos probados | Cada blanco es una simulación y una cuenta del choque. | Rendimiento. |
| El empuje de la carga vale media herida | Con 500 los tres cuadros de prueba salen iguales o mejor que con el premio fijo; con 1000 no mejora parejo. | Prueba jugable. |

#### 9. Qué pasa con cada pieza del código

Todo en `crates/desert-tiger-core/src/encuentros/`, salvo la presentación.

> **Faltaron piezas** (visto en el 3.6.4): las que deciden afuera de la maniobra,
> los motivos para revisar, la regla de cambio, los cambios de plan y el orden
> del pulso. Ver la 4.11.

**Golpes**

| Pieza | Dónde | Hoy | Qué pasa |
|---|---|---|---|
| `resolver_golpes` | `reglas/golpear.rs` | Un acierto justo siempre empuja. | Cambia: empuja si el margen llega a los compañeros del atacado (punto 1). |
| `bono_por_companeros` | `mod.rs` | Cuenta los de al lado. | Queda; también lo usa el empuje. |
| El valor del choque de la IA | `postura/choque.rs`; `acierto_relativo` en `postura.rs` | No cuenta empujes. | Queda. |

**Decidir la carga**

| Pieza | Dónde | Hoy | Qué pasa |
|---|---|---|---|
| `conviene_cargar` | `maniobras/cargar.rs` | Con la orden, exige llegar al contacto en 8 pulsos. Empieza con «Ubicarse». | Cambia: sin ese límite. Empieza con el arrime, o se lanza si ya están en posición. |
| `cuentas_de_carga` | `maniobras/cargar.rs` | Línea final con el reparto de la sección 3; el paso, con `valor_esperando`. | Cambia: las dos con la simulación (punto 4). |
| `linea_final` y `Busqueda::sin_camino` | `postura/choque.rs` | El choque en las casillas de `ubicar`, sin camino. | Desaparecen: los reemplaza el valor de la simulación. |
| `valor_esperando` | `postura/choque.rs` | El choque con el rival que viene según la búsqueda. | Cambia: la carga rival simulada contra la línea. |
| `llegada_al_contacto` | `postura/formacion.rs` | Solo para el límite de la orden. | Desaparece. `ALCANCE_CARGA` sigue en «¡A la cabeza!». |

**Antes de correr**

| Pieza | Dónde | Hoy | Qué pasa |
|---|---|---|---|
| `Papel::Ubicarse` y su encargo | `comportamientos.rs`, `reparto.rs` | Cada uno hacia su casilla de ataque hasta quedar a 6. | Desaparece: lo reemplaza un papel con su casilla de la formación. |
| `ubicacion` | `carrera.rs` | La casilla de ataque de cada uno, cada pulso. | Desaparece. |
| `seguir_carga` | `carrera.rs` | Recalcula y lanza cuando nadie se acerca. | Cambia: lleva el arrime a la vista y lanza cuando están en posición. |
| `lugar_para_cargar` | `planes/sigilo.rs` | El lugar de mejor valor, que es el más cercano. | Desaparece: lo reemplaza el arrime. |
| `valor_desde` | `postura/choque.rs` | Solo para elegir ese lugar. | Desaparece. |
| `a_distancia_de_carrera` | `postura/choque.rs` | Para elegir ese lugar. | Queda: la usa el arrime para el destino del líder. |
| `blancos_para_cargar` | `planes/sigilo.rs` | El orden de los blancos. | Queda: da el blanco del arrime escondido. |
| `cambio_arrimarse` | `planes/sigilo.rs` | Arrimados: todos a 2 casillas o menos del lugar. | Cambia: arrimados es estar en posición. |
| `en_el_puesto`, `casillas_del_puesto`, `casillas_alrededor`, `hay_lugar_en_el_puesto`, `mirador` | `planes/sigilo.rs`, `planes/emboscar.rs` | El mirador y el lugar para cargar. | Quedan: el mirador, y el respaldo de la formación escondida. |
| `al_puesto` | `planes/sigilo.rs` | Todos al centro del lugar. | Queda para el mirador. En el arrime, cada uno a su casilla. |
| `decidir_emboscar` y `decidir_infiltrarse` con «Arrimarse» | `planes/` | Llaman a `lugar_para_cargar`. | Cambian: llaman al arrime. |
| `metas_sigilosas` con «Arrimarse» | `planes/sigilo.rs` | El lugar. | Cambia: las casillas de la formación. |

**La formación**

| Pieza | Dónde | Hoy | Qué pasa |
|---|---|---|---|
| `formar`, `filas`, `encarar` | `postura/formacion.rs` | La línea de «Juntos». | Quedan; el arrime también las usa. |
| `asignar` | `postura/formacion.rs` | El jefe a la casilla más segura; los demás, para que el último llegue antes. | Cambia: en el arrime, el líder de la carga va al ancla. |
| `formacion` y `Formacion::proporcion` | `postura/formacion.rs` | Dónde formar, por proporción de gente. | Cambia: dónde formar se elige con la cuenta del choque (punto 5). |
| `seguir_juntos` | `maniobras/juntos.rs` | Rearma la línea cada pulso. | Cambia: no la rearma mientras su bando está en una carrera. |

**El que recibe**

| Pieza | Dónde | Hoy | Qué pasa |
|---|---|---|---|
| `contracarga_conviene` | `maniobras/juntos.rs` | Compara contracargar con formar, por proporción. | Cambia: compara con la simulación (punto 5). |
| `valor_contracarga` | `maniobras/juntos.rs` | Valor por proporción, en centésimos. | Desaparece. |
| `recibir_en_formacion` | `maniobras/juntos.rs` | La formación y su valor por proporción. | Cambia: devuelve la formación; el valor sale de la simulación. |

**La carrera**

| Pieza | Dónde | Hoy | Qué pasa |
|---|---|---|---|
| `lanzar` | `carrera.rs` | Lanza con las casillas recalculadas. | Cambia: después de que el rival eligió, simula y guarda los caminos. |
| `correr_un_pulso`, `plantado` | `carrera.rs`, `reglas/mod.rs` | Cuándo termina; plantarse. | Quedan. |
| `Tactica.puestos` y `Destinos::Ataque` | `reparto.rs` | La casilla de ataque de cada uno, cada pulso. | Cambia para los que corren: dan el paso siguiente de su camino. Después del choque, como hoy. |
| `ubicar_ataque` y `abrir_paso` | `postura/choque.rs` | Las casillas de ataque de todos a la vez. | Quedan para la pelea suelta, «¡A la cabeza!» y la persecución. En la carga, solo para quien no está en la cadena. |

**Caminos y movimiento**

| Pieza | Dónde | Hoy | Qué pasa |
|---|---|---|---|
| `recorrer_fisicas` | `espacio.rs` | Quien no es del bando cierra el paso. | Cambia: un civil cuesta un paso más (punto 6). |
| `rutas_sigilosas` | `vigilancia.rs` | Igual. | Cambia: un civil cuesta como ser visto. |
| `Evaluador::rutas`, `estorbos`, `ajenos` y las llegadas | `postura.rs` | Un civil cierra el paso (arreglo de la 4.9). | Cambia: un civil cuesta un paso más. |
| `casillas_de_ataque` | `postura.rs` | No se ataca desde la casilla de un civil. | Queda. |
| `ir_tactico` | `reparto.rs` | Espera si la casilla siguiente es de alguien que se queda. | Cambia: si es un civil, avanza. |
| `movimientos_permitidos` y `repartir_destinos` | `reglas/mover.rs` | Solo intercambian casillas los del mismo bando que se mueven a la vez. | Cambia: entrar a la casilla de un civil quieto lo pasa a la que se deja. |
| El choque con un guardia desprevenido | `reglas/mover.rs`, `vigilancia.rs` | El guardia ve al intruso. | Se usa igual para el civil. |

**Presentación**

| Pieza | Dónde | Hoy | Qué pasa |
|---|---|---|---|
| `intencion_de_ataque` | `combate.rs` | El camino imaginado a la casilla de ataque. | Cambia: en la carrera, el camino fijo. |
| `etapa_carga` | `combate.rs` | «Ubicarse». | Cambia: «Arrimarse». |
| `indicaciones` y «se ubican» | app, `sesion/encuadre.rs` | Las flechas de ataque, en un color. | Cambia: «se arriman»; la contracarga en otro color. |
| `ClaseIndicacion` | app `encuentro.rs`; terminal `encuentro.rs` | Ataque, rescate y línea. | Cambia: se suma la contracarga. |
| `Suceso::Acometida` | `mod.rs` | Anota la línea final. | Cambia: anota el valor de la simulación. |

#### 10. Pruebas

| Prueba | Qué pasa |
|---|---|
| `la_carga_se_ubica_corre_sin_golpes_y_siempre_termina` | Se adapta. En vez de «todos con el papel Ubicarse», que se lancen cuando están en posición. En vez de «se ve la intención antes de lanzarse», que al lanzarse cada uno tenga su camino fijo. Siguen: nadie golpea en la carrera y siempre termina. |
| `la_carga_ante_un_rival_firme_se_ubica` | Se adapta igual: después de decidir por la cuenta, se arriman. |
| `para_cargar_en_silencio_van_todos_al_mismo_lugar` | Se adapta: forman alrededor del líder sin ser vistos, y el líder queda al borde de la carrera. |
| `ante_una_carga_en_campo_abierto_contracargan_en_linea_sin_retroceder`, `contracarga_sobre_un_rival_adelantado` | Se revisan con la cuenta nueva del que recibe. Si cambia lo que eligen, se mira la partida antes de tocar la prueba. |
| Nueva | Con dos compañeros al lado, un acierto justo de margen 1 se para. |
| Nueva | En un pasillo de una casilla con un civil, el que pasa se cambia con él y el civil lo ve. |
| Nueva | Los caminos guardados al lanzarse son los que se recorren, salvo un bloqueo. |

#### 11. Cómo se comprueba

En las 96 partidas automáticas, el banco y el rendimiento, como en cada etapa.

| Medida | Hoy | Buscado |
|---|---|---|
| Empujes por cada herida | Cerca de 1 | Menos |
| Con un compañero al lado en la pelea | Se mide antes | Más |
| Pulsos del arrime en línea de cara al enemigo | 13 % («Ubicarse») | La mayoría |
| Distancia del líder al blanco al lanzarse | Se mide antes | Al borde de la carrera casi siempre |
| Cargadores que se lanzan a 5 o más | 39 % | La mitad o más |
| Caminos que cambian durante la carrera | Todos, cada pulso | Solo por un bloqueo |
| Idas y vueltas en la carrera, como la de Kazir | Hay | Ninguna |
| Cargas que dan en el vacío | 18 | Sin subir mucho |
| La cuenta acierta: cargas con línea final a favor que hirieron más de lo que recibieron | Sin medir | La mayoría |
| Banco: éxitos / capturas / retiradas / bloqueos | 38 / 35 / 18 / 2 | Sin bloqueos nuevos |
| Rendimiento | 175 y 177 ms | Dentro del 10 % |

#### 12. Riesgos

- **Cálculo.** La simulación se hace hasta 3 veces en cada decisión de la 4.9,
  que se repite cada pulso esperando en línea. Elegir dónde formar con la
  cuenta del choque suma una cuenta por cada lugar posible. Se mide primero.
- **Caminos fijos en un mundo que se mueve.** Si alguien de afuera se cruza
  seguido, los caminos se rehacen de a uno y podría volver el ir y venir. Se
  mide.
- **Atravesar civiles cambia caminos en todo el juego,** también en la
  infiltración: si el camino libre es muy largo, pueden preferir cruzar a un
  civil y que los vea. Se mira en el banco.
- **Formación escondida en lugares estrechos.** La línea puede no entrar sin
  ser vista; queda el respaldo de las casillas sin vigilancia más cercanas.
- **Menos empujes alargan las peleas.** Es lo buscado; se mira en el banco.

#### 13. Lo que no cambia

- La decisión de la 4.9: si hace falta pelear, `ARROJO` y el paso angosto.
- «Escabullirse».
- «Por el objetivo» con uno solo (7.4).
- La opción de cargar cuando se roba.
- La carga que da en el vacío si el blanco huye.
- Los primeros en llegar esperan a los demás.
- La carrera de 6 pasos.
- La pelea después del choque y la persecución.

Para después: mantener la formación como recurso de cualquier plan, también en
la pelea. El arrime es su primer uso.

### 4.11 La carga en curso: los dos bandos hasta el final (propuesta, 2026-12-22)

#### Lo que se vio

En el 3.6.4 el grupo se lanzó, la banda contracargó y, en ese mismo pulso, el
grupo volvió a decidir y se quedó formando. La banda corrió su camino fijo hacia
un lugar vacío. Antes no se notaba porque cada pulso se recalculaba la carrera y
la banda lo perseguía igual.

En el banco aparece otro caso del mismo problema: el grupo pasa a «Retirada»
mientras corre una carga de la banda. Los suyos siguen dentro de la carrera, no
pueden golpear ni ser golpeados y quedan plantados junto al rival. El pulso los
cuenta como sin dirección.

#### Por qué pasó

La decisión está en cuatro niveles:

1. **El plan** de cada bando: hay uno activo, y cambia en `revisar_planes`, al
   abrir y al cerrar el pulso. Ahí funciona la máquina de estados, porque ningún
   otro plan se metió.
2. **El repertorio de combate** (`decidir_combate`), dentro del plan: elige
   entre cinco maniobras cuando hay un motivo para revisar.
3. **La maniobra**, con sus etapas y los papeles de cada uno.
4. **Las reglas,** que valen para todos: golpes, movimiento y la carrera.

Las etapas de la carga (ubicarse, correr y chocar, 7.5) existen en el código,
pero solo para la pantalla (`etapa_carga`). Ningún lugar que decide las
consulta:

- **La regla de cambio del repertorio:** mientras la maniobra no tocó al rival
  (etapa «Tensión»), cualquier otra puede reemplazarla. Una carga corriendo está
  en Tensión.
- **Los motivos para revisar:** «el rival empezó otro comportamiento» no sabía
  de la carrera; solo lo sabía «el rival se lanza». La contracarga de la banda
  contó como comportamiento nuevo para el grupo, que ya corría.
- **Los cambios de plan:** quiebre, objetivo en mano, rival disperso, «Resistir»
  a «Asaltar», «Defender» a «Huir», y lo que elige el jugador. Pueden llegar en
  plena carrera: el plan se suspende, pero la carrera sigue reteniendo a los
  suyos.
- **Sin rivales a la vista** el plan deja el combate y toma su parte genérica:
  la carga se abandona a mitad de carrera.
- **Los desenlaces:** la carga ya espera al choque (`desenlace_del_choque`),
  pero la línea del que la recibe puede terminar antes, y entonces ese bando
  vuelve a decidir.

#### Por qué la carrera está afuera de los planes, y se queda ahí

Se buscó si había una razón. Hay tres:

1. **Es de los dos bandos a la vez:** una sola carrera, con el mismo reloj (4.7).
   Ningún plan es dueño de los dos bandos.
2. **Es una regla** (7.2): los golpes y el movimiento la consultan para todos,
   también para los rivales al alcance que no corren.
3. **Los lanzamientos van al abrir el pulso.** Los planes deciden en orden,
   primero el grupo y después la banda. Si cada plan se lanzara al decidir, el
   grupo, que ya decidió, contestaría un pulso tarde al lanzamiento de la banda.
   Lanzando al abrir el pulso, los dos bandos contestan en el mismo pulso (4.4).

Llevar la carrera adentro del plan traería de vuelta el punto 3. Se queda como
está. Lo que falta es que los niveles que deciden la tengan en cuenta.

#### Resolver toda la carga en un pulso (descartada)

Se pensó resolver la carga entera en un pulso y mostrarla en la pantalla como si
durara varios. Se descarta. Choca con lo que el juego hace pulso a pulso:

- el resto del mapa sigue moviéndose;
- la percepción: las alarmas, los civiles que ven pasar;
- los enemigos que se suman al tocar a alguien que corre;
- las decisiones que se le ofrecen al jugador.

Además, la simulación es una estimación: la carrera real mira cada pulso si una
casilla está tapada. Las maniobras ya duran varios pulsos (la línea, la
persecución, la pelea), y el código está hecho para eso.

#### La propuesta

1. **La carga en curso es un estado de los dos bandos a la vez.** Empieza cuando
   alguien se lanza y termina cuando los dos bandos ya no tienen nada que hacer
   en ella (punto 6). Ese estado ya existe: es la carrera. Un plan está «en la carga» si alguno de los suyos participa de ella,
   porque corre o porque es un rival al alcance.

   No se guarda una etapa aparte en la maniobra: habría que mantenerla igual a
   la carrera, y dos fuentes de lo mismo terminan diciendo cosas distintas. Se
   lee siempre de la carrera, con una sola consulta junto a `etapa_carga`.
2. **El que recibe contesta una sola vez,** en el pulso en que lo alcanzan, como
   hoy (4.4): contracarga, línea o huida si ya estaba quebrado. Es el motivo «el
   rival se lanza», que queda.
3. **Mientras dura, ningún plan de los dos bandos vuelve a decidir:** conserva su
   comportamiento y sus papeles. Va en un solo lugar, donde cada plan decide en
   el pulso (`decidir_plan`), para todos los tipos de plan. Así queda cubierto
   también el caso sin rivales a la vista. Las maniobras siguen solas: los
   caminos guardados, la línea fija.
4. **Tampoco cambian los planes:** los cambios de plan y las decisiones que se le
   ofrecen al jugador esperan a que termine la carga. Son como mucho 6 pulsos y
   el del final, y coincide con la 4.6: la carrera pasa rápido y sin pausas.
5. **Ningún comportamiento de los dos bandos termina en medio:** sus desenlaces
   se miran al final de la carga.
6. **El final no depende del resultado, sino de que los dos terminen.** Cada uno
   hace su parte dentro de la carga: el que carga intenta llegar, y el que la
   recibe contracarga, espera en su línea o huye. Huir también es parte de la
   carga: se mueve dentro de ella, con sus pasos, no como quiere. Un participante
   todavía tiene algo que hacer si:
   - corre y le queda camino, sin estar plantado (esperar un pulso porque la
     casilla está tapada también es tener algo que hacer);
   - huye y todavía puede alejarse.

   Quien espera en su línea no tiene nada más que hacer: aguanta. La carga
   termina cuando ningún participante de los dos bandos tiene algo que hacer, o
   al llegar al límite de 6 pulsos, que es el combustible de la carga. Si un
   bando termina antes, espera al otro.

   Termine como termine, hay un último pulso: quienes quedaron en contacto pegan
   todos a la vez (4.5). Si nadie quedó en contacto, ese pulso no tiene golpes y
   la carga dio en el vacío.
7. **Los dos se liberan juntos,** al cerrar ese último pulso. La carrera se borra
   ahí y no al abrir el pulso siguiente, como hoy: así el pulso siguiente
   empieza con todo libre, también los cambios de plan que esperaban.
8. **Se borra** la corrección del 3.6.4 en los motivos para revisar
   (`corriendo`): la reemplaza el punto 3.

#### Los cinco agujeros, uno por uno

1. **La regla de cambio del repertorio.** No se llega a ella: el plan conserva lo
   que tenía antes de consultar el repertorio. Antes del lanzamiento, en el
   arrime, sigue valiendo como hoy.
2. **Los motivos para revisar.** Tampoco se llega a ellos. Queda un solo
   momento, el de contestar, y los dos bandos lo tienen a tiempo en todos los
   casos:

   | Caso | Qué pasa en el pulso del lanzamiento |
   |---|---|
   | El grupo carga | Se lanza al abrir el pulso. La banda decide después y contesta. Si contracarga, se suma a la carrera al terminar de decidir los planes, en el mismo pulso. |
   | La banda carga | Se lanza al abrir el pulso, antes de que decida cualquier plan. El grupo decide primero, pero ya ve la carrera, y contesta. |
   | Los dos se lanzan a la vez | El segundo sale como contracarga, al abrir el pulso. Los dos corren, ninguno tiene que contestar. |

   Desde el pulso siguiente, los dos están en la carga. Un enemigo nuevo que toca
   a alguien que corre se suma a la carrera, como hoy (4.7). Su plan queda en la
   carga sin contestar: está plantado y pega en el último pulso.
3. **Los cambios de plan y las decisiones del jugador.** Esperan, en los dos
   lugares donde se revisan los planes, al abrir y al cerrar el pulso. Al abrir
   el pulso del lanzamiento todavía no hay carga, así que no espera nada.

   **El quiebre en plena carga es raro.** El temple se pone a prueba cuando
   alguien cae, cae el líder, lo hieren o un comportamiento termina mal.
   Durante la carga nadie golpea a quienes participan y ningún comportamiento
   termina. Quedan dos casos posibles:
   - alguien del mismo bando que pelea en otro lado, lejos de la carrera;
   - un guardia que no se enteró, golpeado por uno que corre a su lado (3.4).

   **La regla del final de la carga tiene prioridad** (decidido por el usuario,
   2026-12-22): hasta que la carga termina, cada uno sigue con lo que decidió.
   El que carga sigue cargando, el que huye sigue huyendo y el que contracarga
   sigue contracargando. Un quiebre solo cuenta al final.
4. **Sin rivales a la vista.** Lo que se decide al lanzarse se hace (decidido
   por el usuario, 2026-12-22): cada uno recorre el camino guardado, vea o no
   al rival. Si el rival baja una escalera y sale de la vista, el que carga
   sigue por su camino. El plan conserva lo que tenía antes de mirar si hay
   combate.
5. **La línea que termina antes.** Ningún comportamiento termina en medio
   (punto 5).

#### El diseño del código

1. **Una consulta, en `direccion/carrera.rs`:** `plan_en_la_carga(plan)`. Es
   verdadera si hay carrera, alguno de los participantes del plan está en ella,
   y no es el momento de contestar. El momento de contestar es el pulso del
   lanzamiento (`pulsos == 0`) para un plan que no tiene a nadie corriendo.
2. **`decidir_plan`** (`direccion/planes.rs`): si el plan está en la carga y
   tiene un comportamiento vigente, devuelve ese comportamiento con sus papeles
   y sin efectos. No llama a la decisión de su tipo.
3. **`revisar_planes`** (`direccion/planes/cambios.rs`): saltea los planes en la
   carga, al abrir y al cerrar el pulso. Las decisiones ofrecidas salen de ahí,
   así que también esperan. La decisión de evacuar (`pulso.rs`) no se ofrece
   mientras haya carrera.
4. **`registrar_instancia_combate`** (`direccion/combate.rs`): si el plan del
   comportamiento está en la carga, no calcula el desenlace. La etapa y el
   combustible siguen como hoy.
5. **El final, en `correr_un_pulso`:** termina si se cumple alguna de estas
   tres condiciones:
   - ningún participante tiene algo que hacer: ninguno de los que corren tiene
     camino guardado por delante sin estar plantado, y ningún otro
     participante se movió en el último pulso (quien huye se mueve, quien
     aguanta en la línea no);
   - el que corre perdió su camino y no avanzó;
   - se llega a `CARRERA` pulsos.

   Al terminar se marca el último pulso (`choque`), como hoy.
6. **Borrar la carrera al cerrar el último pulso** (`pulso.rs`, en
   `concluir_pulso`): después de `registrar_combate` y antes de
   `revisar_planes`. `avanzar_carrera` ya no la borra al abrir.
7. **Se borra** `corriendo` en los motivos de `decidir_combate`.
8. **Quedan como están:** `seguir_juntos`, que sigue fija mientras el rival
   corre, y `desenlace_del_choque`, que espera el último pulso.

Las pruebas: una en la que, con carga y contracarga, ninguno de los dos cambia
de comportamiento hasta el último pulso y los dos deciden al siguiente; y otra
con un quiebre forzado en plena carrera, en la que el plan cambia recién al
final.

#### Qué pasa con cada pieza del código

En el orden del pulso. Todo en `crates/desert-tiger-core/src/encuentros/`, salvo
la presentación.

| Pieza | Dónde | Hoy, durante una carga | Qué pasa |
|---|---|---|---|
| `revisar_planes`, al abrir el pulso | `direccion/planes/cambios.rs` | Cambia el plan aunque su bando esté en la carga. | Cambia: espera (punto 4). |
| `avanzar_carrera`: el reloj y los lanzamientos | `direccion/carrera.rs` | Antes de que decidan los planes. | Queda (las tres razones de arriba). |
| El final de la carrera (`correr_un_pulso`) | `direccion/carrera.rs` | Termina cuando ninguno de los que corren puede avanzar o al sexto pulso; se borra al abrir el pulso siguiente. | Cambia: termina cuando ningún participante de los dos bandos tiene algo que hacer, o al límite; se borra al cerrar el último pulso (puntos 6 y 7). |
| `decidir_plan`, para cada plan | `direccion/planes.rs` | Cada plan decide en cada pulso. | Cambia: en la carga conserva lo que tenía (punto 3). Es el único lugar nuevo. |
| `decidir_asaltar` y `decidir_defender`, con `hay_combate` | `direccion/planes/asaltar.rs`, `defender.rs` | Sin rivales a la vista, pasa a la parte genérica. | Queda; en la carga ya no se llega. |
| Los motivos para revisar (`momento`) | `direccion/combate.rs` | Siete motivos; dos saben de la carrera: «el rival se lanza» y `corriendo`. | Cambia: `corriendo` se borra; «el rival se lanza» queda como el momento de contestar (punto 2). |
| La regla de cambio (`cambia`) | `direccion/combate.rs` | En Tensión cualquier maniobra reemplaza a la vigente. | Queda; en la carga no se llega. |
| El repertorio y sus urgencias | `direccion/maniobras/mod.rs` | — | Queda. |
| `conviene_cargar` y la contracarga | `direccion/maniobras/cargar.rs`, `juntos.rs` | — | Queda. |
| `seguir_juntos` | `direccion/maniobras/juntos.rs` | No gira si el rival corre (3.6.4). | Queda; usa la misma consulta. |
| `seguir_carga` después de los planes: sumarse como contracarga | `direccion/carrera.rs` | — | Queda. |
| `seguir_camino` y los papeles de la carga en el reparto | `direccion/reparto.rs` | — | Queda. |
| Golpes y movimiento en la carrera (`en_carrera`, `plantado`), el impulso | `reglas/` | — | Queda. |
| `registrar_combate`: etapa, combustible y desenlace | `direccion/combate.rs` | La carga espera al choque; la línea del que recibe puede terminar antes. | Cambia: en la carga ningún comportamiento termina (punto 5). |
| `desenlace_del_choque` | `direccion/combate.rs` | Mira la carrera por su cuenta. | Queda; usa la misma consulta. |
| El temple y el quiebre | `direccion/temple.rs` | — | Queda; el cambio de plan que provoca espera (punto 4). |
| `revisar_planes`, al cerrar el pulso: decisiones del jugador | `direccion/planes/cambios.rs` | Puede pausar en plena carrera. | Cambia: espera (punto 4). |
| La decisión de evacuar | `pulso.rs`, `resultado.rs` | Puede ofrecerse en plena carrera. | Cambia: espera (punto 4). |
| `sin_progreso` y `estancado` | `pulso.rs` | Retirada con los suyos plantados: estancado. | Queda; el caso desaparece con el punto 4. |
| `etapa_carga` | `direccion/combate.rs` | Solo para la pantalla. | Queda; a su lado va la consulta del punto 1. |
| Las flechas (`intencion_de_ataque`) y el destino registrado | `direccion/combate.rs`, `comportamientos.rs` | Quien sigue su camino guardado no tiene movimiento del reparto: la flecha muestra un camino imaginado. | Cambia en el 3.6.7 (flechas): se muestran los caminos guardados. |
| La pantalla: «se ubican», «corren», «¡Carga!» | app, `sesion/encuadre.rs`, `registro_combate.rs` | — | Queda. |

#### Qué no cambia

- El arrime: antes de lanzarse, el plan todavía puede cambiar de idea.
- Las maniobras de los que pelean en otro lado: siguen con su papel, y las
  reglas les aplican como hasta ahora.
- Las reglas de la carrera (4.3) y el choque (4.5).

#### Cómo se comprueba

| Qué | Cómo |
|---|---|
| Nadie vuelve a decidir en la carga | Una prueba con una carga y su contracarga: ninguno de los dos cambia de comportamiento hasta el final, y los dos deciden en el pulso siguiente. |
| El final espera a los dos | Una prueba con una carga contra un bando que huye: la carga sigue mientras el que huye todavía se aleja. |
| Los cambios de plan esperan | Una prueba con un quiebre en plena carrera: el plan cambia al final de la carga. |
| Las trabas | Banco y partidas: sin «Retirada» con los suyos plantados en una carrera. |
| Rendimiento | `medicion_pulsos`: no decidir durante la carga debería costar menos. |

#### Riesgos

- **Un bando quebrado en plena carga sigue hasta el final,** hasta 7 pulsos más.
  Es raro (agujero 3).
- **Los de ese bando que pelean en otro lado** no empiezan nada nuevo durante
  la carga: siguen con su papel.

### 4.12 El arrime: el diseño del código (propuesta, 2026-12-22)

Es el punto 2 de la 4.10, «Un solo arrime». Aquella propuesta se escribió
antes de la 4.11. Acá se revisa contra el código de hoy y se dice dónde va
cada parte.

#### Lo que hay hoy

Hay dos acercamientos, uno detrás del otro.

1. **El arrime escondido es del plan.** Con «Formar línea y cargar», Emboscar
   e Infiltrarse llevan la consigna `Arrimarse`. Su comportamiento es
   «Acechar», con todos `Apostado` al centro de `lugar_para_cargar`, que es el
   lugar más cercano al enemigo.
   - El plan cambia a Asaltar con la orden de cargar (`cambio_arrimarse`)
     cuando están todos a 2 casillas del centro, cuando los descubren o
     cuando no hay paso oculto.
2. **Después, la carga se acerca otra vez.** En Asaltar, `conviene_cargar`
   exige con la orden que alguien llegue al contacto en 8 pulsos. Arranca
   con «Ubicarse»: cada uno camina a su casilla de ataque hasta quedar a 6.
   - `seguir_carga` vuelve a calcular esas casillas en cada pulso y lanza
     cuando nadie se acerca o cuando el rival corre.

Por eso el grupo llega al lugar escondido y, ya a la vista, se vuelve a
arrimar y se tuerce.

#### La propuesta

**1. Una sola cuenta del arrime, en `direccion/maniobras/arrime.rs`.**

Se llama `arrime(aliado, miembros, anterior, escondido)` y devuelve:
- el blanco;
- el líder;
- el destino del líder;
- la casilla de cada uno.

Sigue la 4.10:
- **Blanco:** el de `blancos_para_cargar` con la orden y, en combate, el de
  la cuenta de la 4.9.
- **Líder:** el que llega antes a una casilla de ataque del blanco.
- **Destino:** la primera casilla de su camino desde la que llega en 6
  pulsos (`a_distancia_de_carrera`).
- **Línea:** sale de `formar` con el ancla en el destino y de cara al blanco.
  `asignar` pone al líder en el ancla.
- **Escondido:** el camino del líder es el escondido, y la línea solo usa
  casillas donde nadie mira. Si no entra, se corre a la casilla siguiente
  del camino.
- **Lo anterior se conserva mientras sirva.** El blanco y el líder siguen
  mientras estén en pie y con camino. El destino sigue mientras el líder
  llegue desde ahí.

**2. Una consulta: `en_posicion(arrime)`.**
- El líder está en su destino.
- Cada uno de los demás está en su casilla, o en el último pulso ninguno de
  los que faltan se acercó.
- Escondidos, todos están donde nadie mira.

**3. Lo que ya se eligió se guarda en el plan.**
- Es un campo nuevo, `arrime`, al lado de `puesto`. Lo guarda la emboscada
  y también Asaltar.
- Al pasar de Emboscar o Infiltrarse a Asaltar, el cambio lo lleva como lleva
  las consignas. Así se cumple «si los descubren, siguen con el mismo arrime
  a la vista».
- Pertenece a un bando y a su plan. No va con la carrera, que es de los dos.

**4. Escondido, sigue en el plan.**
- `decidir_emboscar` y `decidir_infiltrarse` con `Arrimarse` llaman a
  `arrime(…, escondido)`. Cada uno recibe un papel nuevo con su casilla:
  `Papel::Arrime { blanco, casilla }`.
- `cambio_arrimarse` pasa a Asaltar con la orden en tres casos:
  - cuando están en posición (motivo `Arrimados`);
  - cuando los descubren;
  - cuando no queda línea escondida (`SinPasoOculto`).
- Se borra `lugar_para_cargar`. `en_el_puesto` y `al_puesto` quedan solo
  para el mirador.

**5. A la vista, es la carga.**
- `conviene_cargar` ya no exige el contacto en 8 pulsos (se borra
  `ALCANCE_CARGA`). Propone «Cargar» con `Papel::Arrime`, desde el arrime que
  trae el plan o uno nuevo.
- Si ya están en posición, se lanza en ese mismo pulso: el que viene del
  arrime escondido no se acerca dos veces.
- `seguir_carga` lleva el arrime. Lanza cuando están en posición o cuando el
  rival corre, que es la contracarga de hoy.
- `lanzar` toma como corredores a los que tienen `Arrime`, igual que hoy con
  `Ubicarse`.
- Mientras se arriman, el plan todavía puede cambiar de idea. La 4.11 empieza
  en el lanzamiento.

**6. En el reparto, `Papel::Arrime`.**
- Trabado, pelea.
- En su casilla, espera.
- Si no, camina a su casilla. Escondido, por el camino escondido
  (`mapa_rutas`).

**7. Se borran** `Papel::Ubicarse`, `ubicacion` y `lugar_para_cargar`.

**8. Cambian de nombre** `EtapaCarga::Ubicarse` a `Arrimarse`, y «se ubican» a
«se arriman» en la pantalla.

#### Qué pasa con cada pieza

| Pieza | Dónde | Qué pasa |
|---|---|---|
| `lugar_para_cargar` | `planes/sigilo.rs` | Desaparece: lo reemplaza `arrime(…, escondido)`. |
| `blancos_para_cargar`, `por_cercania` | `planes/sigilo.rs` | Quedan: dan el blanco escondido. |
| `cambio_arrimarse` | `planes/sigilo.rs` | Cambia: «arrimados» es `en_posicion`; lleva el arrime a Asaltar. |
| `en_el_puesto`, `al_puesto`, `hay_lugar_en_el_puesto` | `planes/sigilo.rs` | Quedan para el mirador. |
| `decidir_emboscar`, `decidir_infiltrarse` con `Arrimarse` | `planes/` | Cambian: `Papel::Arrime` con la casilla de cada uno. |
| La meta del avance sigiloso con `Arrimarse` (`plan.puesto`) | `planes/sigilo.rs` | Cambia: el destino del líder. |
| `PlanLocal::arrime`, `Cambio` | `mod.rs`, `planes.rs` | Nuevo: guarda el arrime; el cambio lo pasa al plan nuevo. |
| `conviene_cargar` | `maniobras/cargar.rs` | Cambia: sin `ALCANCE_CARGA`; papeles del arrime. |
| `seguir_carga`, `ubicacion`, `lanzar` | `carrera.rs` | Cambian: lanza en posición; `ubicacion` desaparece. |
| `puestos_de_ataque` | `maniobras/cargar.rs` | Queda: lo usa la carrera al lanzarse. |
| `formar`, `filas`, `encarar`, `asignar` | `postura/formacion.rs` | Quedan; `asignar` recibe al líder para el ancla. |
| `a_distancia_de_carrera` | `postura/choque.rs` | Queda: da el destino. |
| `Papel::Ubicarse` en el reparto, `destino_propuesto`, `desenlace_del_choque`, `etapa_carga` | `reparto.rs`, `comportamientos.rs`, `combate.rs` | Pasan a `Papel::Arrime`. |
| «se ubican» | app, `sesion/encuadre.rs` | Cambia: «se arriman». |

#### Cómo se comprueba

- `la_carga_se_ubica_corre_sin_golpes_y_siempre_termina` se adapta como dice
  la 4.10: se lanzan en posición, y al lanzarse cada uno tiene su camino.
- Prueba nueva: con «Formar línea y cargar», el grupo llega escondido a su
  línea y se lanza en el pulso siguiente, sin volver a acercarse.
- Las pruebas de emboscada que miran `Apostado` o el puesto se adaptan con
  cambios mínimos.
- Banco, `errores_prueba_jugable` y `medicion_pulsos` contra el 3.6.5.

#### Riesgos

- **El destino del líder puede quedar lejos de un lugar escondido.** En ese
  caso, la línea escondida toma las casillas sin vigilancia más cercanas,
  como hoy.
- **La cuenta del arrime cuesta.** Usa `formar` y los caminos de todos. Se
  calcula al decidir y se conserva. Se rehace solo si deja de servir.

### 4.13 La chispa del choque (hecha, 2026-12-22)

Es solo presentación y no cambia ninguna decisión. Salió de la prueba jugable
del 3.6.8.

#### Lo que se vio

- Los golpes de la carga salen todos en el último pulso de la carrera, como se
  pidió.
- Pero cuando nadie hiere no se ve que hubo un choque. Un golpe fallado se
  marca con un `-` chico que casi no se nota.
- Con pocos actores, casi siempre todo el grupo le pega al mismo enemigo, y se
  ve un solo resaltado.

#### La propuesta

**Cuándo.** En el pulso del choque, el último de la carrera. Se muestra para
cada participante que quedó en contacto con un enemigo que también participa
de la carrera, aunque nadie haya herido.

**Cómo se ve.** Una chispa en la casilla de cada uno que choca, que se
enciende y se apaga.
- El color del carácter y el del fondo de la casilla van cambiando en cada
  fotograma.
- Usa una paleta de 8 colores llamativos y poco comunes para una chispa: cian,
  magenta, verde lima, violeta, azul eléctrico, rosa, amarillo y blanco.
- El fondo toma un color de la paleta y el carácter otro que contraste.
- Cada casilla empieza en un punto distinto de la paleta, para que no
  parpadeen todas iguales.
- Al final se apaga y la casilla vuelve a la normalidad.

**Cuándo en la pausa.** Va primero, antes de las heridas y los empujes de ese
pulso. Todas las casillas que chocan se encienden juntas, en el mismo
momento. Dura lo que una animación de efecto (900 ms a velocidad normal) más
un instante para mirarla.

**El texto.** Una frase corta del encuadre, como «¡Chocan!», que acompaña al
efecto.

#### Dónde va

| Pieza | Dónde | Qué |
|---|---|---|
| `chocan()` y `Suceso::ChoqueDeCarga` | core, `direccion/carrera.rs`, `pulso.rs` | Al cerrar el pulso del choque, antes de borrar la carrera, queda el suceso con los participantes que estaban en contacto con un rival de la carrera al empezar el pulso, antes de los golpes. (Hecho así porque al armar los efectos la carrera ya se borró, y después de los golpes algunos ya fueron empujados o cayeron.) |
| `ClaseEfecto::Choque { fichas }` | app, `encuentro.rs` | Nuevo efecto con las fichas y sus casillas. |
| La lista de efectos del pulso | app, `sesion/encuadre.rs` | En el pulso del choque, el efecto va primero. |
| El dibujo y la paleta | terminal, `encuentro.rs` | Los fotogramas de la chispa: carácter y fondo cambian por la paleta; el tiempo de foco del efecto. |

#### Cómo se comprueba

- Una prueba de la app: en el pulso del choque de una carga con contacto
  aparece el efecto, con los que chocan.
- Una prueba de la terminal: en dos momentos de la animación, la casilla
  muestra colores distintos, y al terminar vuelve a la normalidad.
- Se mira en el juego.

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

> **4.10, punto 2 (propuesta):** el lugar para cargar desaparece. Elegía el de
> mejor valor, y como el valor cobra cada paso de camino, ganaba el más
> cercano al enemigo. Lo reemplaza el arrime: el líder va al borde de la
> carrera y los demás forman a su alrededor donde nadie mira.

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

> **4.10 (propuesta):** «Ubicarse» pasa a ser «Arrimarse», y se saltea si ya
> están en posición.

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

> **Cambiado en la 4.10, punto 5:** en la carga simulada el grupo corre junto,
> así que ya nadie se separa para pegar primero. El empuje del impulso entra en
> la cuenta del choque.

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
