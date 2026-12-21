# Combate: la carga y la formación

| Campo | Valor |
|---|---|
| Estado | Propuesta, sin código (2026-12-21) |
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
reales, con fichas distintas y obstáculos; eso se mide en la etapa 1.

### 3.3 Quién va a cada casilla

Elegidas las casillas, se reparten de modo que el grupo camine lo menos posible.
Así los caminos no se cruzan, y el de adelante toma la casilla más lejana y le
abre lugar al de atrás.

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

> En discusión (2026-12-21).

### 7.1 El problema

El juego ya tiene una máquina de estados: el **plan** del grupo (infiltrarse,
emboscar, asaltar, salir, retirarse). Hay uno solo activo y al cambiar se apaga
el anterior. Pero estas decisiones quedaron **afuera** de ella:

- «Por el objetivo», «Resistir», «Cargar» y «Por el jefe» son marcas que se
  agregan al plan Asaltar. Puede haber varias a la vez y se consultan en 26
  lugares de 13 archivos. Ahí es donde se pisan.
- «Cargar» y «Por el jefe» existen dos veces: como marca y como maniobra.
- Con «Por el objetivo» activo, elegir «Cargar» no hace nada, según el código.

### 7.2 La propuesta: un plan por grupo, una tarea por persona

**1. El plan dice qué busca el grupo. Hay uno solo.** «Resistir» y «Por el
objetivo» pasan a ser planes, como los demás. Elegir una opción es cambiar de
plan, y las marcas compartidas desaparecen.

**2. El plan le da una tarea a cada persona. Tiene una sola.** Dos personas
pueden hacer cosas distintas a la vez; una persona, nunca dos.

| Tarea | Con qué decide | ¿Pesa estar juntos? |
|---|---|---|
| **Golpear** | No se mueve. Elige a cuál de los que tiene pegados. | No hace falta: no se mueve. |
| **Sumarse a la pelea** | La cuenta del valor, contando a los que pelean. | Sí, como un criterio más. |
| **Ir al objetivo** | El camino. | No. |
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
| **Por el objetivo** | Con camino, va. Sin camino, se suma a la pelea. | Objetivo en mano → Salir. Quebrados → Retirada. |

Dos excepciones: durante la carrera nadie golpea, y al salir o retirarse sí se
despegan (ver [la evacuación](./encuentros-evacuacion.md)).

### 7.4 «Por el objetivo», paso a paso

En cada pulso:

1. Los que están pegados golpean. De paso, retienen a sus rivales.
2. Entre los libres, el plan mira quién tiene un camino al objetivo donde no lo
   alcancen dos o más enemigos.
3. **Si nadie está pegado, van todos los que puedan. Si alguien pelea, va uno
   solo**, el que llega antes, y los demás libres ayudan.
4. Quien fue elegido sigue yendo mientras tenga camino, aunque otro quede un
   poco más cerca. Así no van y vienen.
5. Si lo alcanzan, pasa a golpear como cualquiera, y va el siguiente que pueda.

Es lo más común cuando hay contacto: en 11 partidas viejas con esa orden, de los
124 pulsos con alguien pegado a un enemigo, en 122 había también alguien libre.

Si el objetivo es una persona a matar, van todos los libres que tengan camino,
porque para abatirla hacen falta varios golpes.

### 7.5 La carga dentro de Asaltar

Los tres pasos de la sección 4 son estados, siempre en ese orden:

```text
  Ubicarse ──► Correr ──► Chocar ──► Pelear
      │           ▲
      └───────────┘  si el enemigo se lanza primero: contracargan
```

Un pulso está en uno solo de esos estados. Después del choque, los que quedaron
pegados golpean y los libres se suman, como en cualquier pelea.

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
| Bono hasta +2 | Uno por cada costado. Sin tope, ocho guardias juntos serían casi imposibles de golpear. | Acordado. |
| Carrera de 4 pulsos | Hoy llegaría en ese plazo el 63 % de los que cargan, con todos yendo a un mismo enemigo. | Se mide de nuevo después de la etapa 1. |
| Dos rondas en el valor | Con una sola, no pesa que un enemigo caiga y deje de pegar. | Banco de pruebas. |

El impulso no entra en el valor: al contarlo en la maqueta, algunos se separaban
del grupo para pegar primero.

## 9. Riesgos

- **Tiempo de cálculo.** La maqueta prueba todas las ubicaciones; el juego no
  puede. Partirá de una buena y la mejorará de a un cambio. Es lo primero que se
  mide, sobre todo con ocho guardias cargando.
- **Cargas que no encuentran a nadie.** Si pasa seguido, revisar cuándo se lanzan.
- **El grupo puede volverse más cauto.** El bono también protege a los enemigos.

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
| Tareas | `Papel` (`direccion/comportamientos.rs`) | Se conserva; se agrega ir al objetivo con camino. |
| Presentación | `encuadre.rs` (app) y `encuentro.rs` (terminal) | Ritmo de la carrera y golpes juntos. |
