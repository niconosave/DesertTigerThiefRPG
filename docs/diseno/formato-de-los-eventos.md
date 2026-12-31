# Eventos que se leen como un cuento

Estado: ~~propuesta, sin código~~ **el formato tiene el visto bueno**
(2026-12-30) y se está programando (§17). La tabla de las heridas y el cautiverio
(§20) es una propuesta y lo espera. Es la etapa 2 de
[eventos para un mundo que anda solo](./eventos-para-un-mundo-que-anda-solo.md)
(§4). La forma de escribir es toda propuesta del asistente; lo que ya decidió el
usuario está en §1 y en §14. Le gusta la sintaxis, con dudas sobre la lógica
compleja: la respuesta está en §15.

## 1. Lo que ya está decidido

- Una sola pieza, la **escena**. Un **bloque** es un conjunto de escenas
  conectadas: un evento suelto, un diálogo o un asedio.
- El archivo se lee como lenguaje humano, con ideas de *ink*, y lo puede editar
  alguien que no programa. Los eventos comunes no usan Lua.
- Lo que dice un evento tiene que estar respaldado por el mundo.
- El mismo evento sirve para el jugador y para un NPC. El NPC elige con un dado
  cargado.
- El jugador reconoce lo arriesgado leyendo el texto.
- Hay opciones que aparecen solo si se cumple algo: un objeto, una relación,
  alguien del grupo.
- Un bloque pasa de una sentada, como el viaje.
- Los cambios del mundo pasan por procesos armados por nosotros.
- ~~El primer bloque es el del cautiverio: hoy un jugador preso no tiene salida.~~
  Cambia en §14 y §16.

## 2. Cómo se ve

Un pedazo del bloque del cautiverio. Los textos son de muestra. **Sirve solo para
ver la forma de escribir:** como contenido quedó descartado (§14), porque
escaparse con un dado la primera noche es justo lo que el usuario no quiere.

```
# El cautiverio

Cuando: termina una acción
Protagonista: alguien preso
Papeles:
  captor: quien tiene preso al protagonista
Se repite: sí

== La primera noche ==
Dura: un día

Te atan las manos y te dejan contra una pared. {captor} te mira un rato
largo antes de hablar.

captor: No me servís muerto. Vivo, todavía no sé.

* Aflojar la soga despacio, cuando todos duerman.
  Dado: parejo
  Ayuda: el protagonista es ágil
  Ayuda: el protagonista es ladrón
  Complica: el protagonista está herido
  Sale bien -> La soga cede
  Sale mal -> Te oyen

* Tirarte encima del guardia a plena luz, con las manos atadas.
  Dado: desesperado
  Ayuda: el protagonista es fuerte
  Sale bien -> La soga cede
  Sale mal -> El golpe

* Ofrecer tu tesoro a cambio de la libertad.
  Si: el protagonista es dueño de un tesoro
  -> La oferta

* Bajar la cabeza y esperar.
  -> Los días pasan

== Te oyen ==
Una mano te agarra del pelo. Esta vez el nudo lo hace {captor}.

> anotar: ya intentó escapar
-> Los días pasan

== El golpe ==
Llegás a tocarlo. Después, el piso.

> el protagonista queda herido
> anotar: ya intentó escapar
-> Los días pasan

== La oferta ==
Elige: captor

captor: ¿Y dónde está ese tesoro?

* Aceptar el trato.
  Un NPC lo elige: casi siempre
  Menos: el captor es enemigo del protagonista
  -> El rescate
* Rechazarlo.
  Un NPC lo elige: a veces
  Más: anotado que ya intentó escapar
  -> Los días pasan

== La soga cede ==
Corrés sin mirar atrás hasta que dejás de oír los gritos.

> el protagonista se escapa
> el captor es enemigo del protagonista
-> Fin

== El rescate ==
{captor} corta la soga él mismo, sin apuro.

> el tesoro del protagonista pasa a ser del captor
> el protagonista queda libre
-> Fin

== Los días pasan ==
Dura: una semana

- Si: anotado que ya intentó escapar
  Ahora duermen dos guardias junto a tu puerta.
- Si no:
  Se acostumbran a verte. Vos también.
-> Fin
```

~~Es de muestra, no el bloque definitivo: falta, por ejemplo, que alguien del
grupo venga a buscarlo.~~

## 3. Las reglas de la escritura

| Se escribe | Quiere decir |
|---|---|
| `# Título` | El nombre del bloque. Un archivo, un bloque. |
| `Cuando:`, `Protagonista:`, `Papeles:`, `Si:` | Cuándo salta, a quién le pasa, quién más participa y qué tiene que cumplirse. |
| `== Nombre ==` | Empieza una escena. La primera es la del comienzo. |
| Texto común | Lo que se narra. |
| `Nadin: No confío en él.` | Alguien habla. Va su nombre o su papel. |
| `{captor}` | El nombre de quien ocupa ese papel. |
| `* Texto` | Una opción. Lo que va corrido debajo es de esa opción. |
| `-> Nombre` | Sigue en esa escena. `-> Fin` termina el bloque. |
| `- Si:` … `- Si no:` | Un camino que se elige solo, sin que el jugador lo vea. |
| `> frase` | Un cambio en el mundo. |
| `// nota` | Un comentario del que escribe. El juego lo ignora. |

**Las condiciones y los cambios son frases de una lista cerrada.** No se puede
escribir cualquier cosa: el juego entiende «el protagonista está herido» porque
esa frase está en la lista. La lista va en un documento con un ejemplo de cada
una. Cada característica y cada relación del mundo tiene su frase, así que al
agregar una característica nueva ya se puede usar en los eventos.

## 4. Las condiciones

- **sobre alguien, un lugar o un objeto:** cómo es (herido, ágil, incendiada);
- **sobre dos:** cualquier relación (es enemigo de, sirve a, gobierna, es dueño
  de);
- **dónde está** alguien o algo, y **quién lo lleva**;
- **quién va en el grupo**;
- **la fecha**, o cuánto pasó desde una escena: «pasaron 14 días desde La venta»;
- **lo que ya pasó:** «ya pasó La venta». El juego recuerda solo por qué escenas
  se pasó, sin que el autor tenga que anotarlo;
- **lo anotado en el bloque:** «anotado que ya intentó escapar».

Varias líneas `Si:` seguidas tienen que cumplirse todas. Para «una cosa o la
otra» se escribe `Si alguna:`.

**Lo anotado** nace y muere con el bloque. ~~Lo que tenga que durar más es una
característica, una relación o un objeto, y así se ve en las fichas.~~ También se
puede anotar en el mundo (§15.4).

## 5. El dado

Todo en palabras. Cuatro riesgos, de mejor a peor:

**seguro · parejo · arriesgado · desesperado**

- Cada `Ayuda:` que se cumple mejora un paso; cada `Complica:`, empeora uno.
- «Seguro» sale bien casi siempre, no siempre. Para que salga bien siempre, no
  se pone dado.
- El número detrás de cada palabra está en un solo lugar y vale para todos los
  eventos.
- **El jugador no ve la palabra.** El texto de la opción tiene que decirlo:
  «despacio, cuando todos duerman» contra «a plena luz, con las manos atadas».

## 6. El protagonista y los NPC

- **Si el protagonista es el jugador,** ve la escena y elige.
- **Si es un NPC,** el juego tira el dado y aplica los cambios sin mostrar nada.
  Cada opción puede decir `Un NPC lo elige: casi siempre / a veces / raro`, con
  `Más:` y `Menos:` que la mueven un paso. Si no dice nada, es «a veces».
- **`Elige:`** cambia quién decide en una escena. En «La oferta» decide el
  captor: si es un NPC, sale el dado; si algún día es el jugador, elige él.
- **Si el jugador está presente y no es el protagonista,** el texto escrito como
  «vos» no le sirve. La escena puede llevar una línea `Se ve:` contada desde
  afuera («{protagonista} corre hacia las dunas y nadie lo alcanza»). Sin esa
  línea, no se entera.

Nadie escribe «si el jugador es Ashur». Un evento que es solo de Ashur dice
`Protagonista: Ashur`, y si el jugador es otro, le pasa a Ashur igual.

## 7. El tiempo

Cada escena puede decir cuánto dura; si no lo dice, no pasa tiempo. Se suma lo de
las escenas por las que se pasó. Al terminar el bloque avanza la fecha y saltan
los eventos de esos días, igual que en el viaje.

## 8. Los cambios del mundo

Cada frase con `>` llama a un proceso. Con lo que ya existe se puede escribir:

- dar y quitar características, relaciones y objetos;
- mover a alguien o algo;
- apresar, liberar, esclavizar;
- sumar a un grupo y separar;
- entrar y salir de una compañía, y moverla.

**Hace falta uno nuevo: escaparse.** Hoy, el que deja de ser prisionero queda
«liberado por» su captor, y el que se escapó no fue liberado por nadie.

## 9. Los errores, en palabras

Al empezar, el juego revisa todos los archivos y, si algo está mal, lo dice así:

```
el_cautiverio.evento, línea 23, escena «La primera noche»:
  la opción sigue en «La soga sede», que no existe.
  ¿Quisiste decir «La soga cede»?
```

Revisa que:
- existan las escenas, los personajes, los lugares y los papeles que se nombran;
- cada frase de condición o de cambio esté en la lista;
- a toda escena se llegue desde alguna otra;
- siempre quede al menos una opción sin requisitos, para que nadie se trabe.

No puede revisar que el texto y los cambios digan lo mismo: si la prosa cuenta un
incendio y falta el `>`, eso lo tiene que ver quien escribe.

## 10. La apertura, reescrita

La escena de Zarabad, con los textos de hoy recortados:

```
# Ante las puertas de Zahrim

Cuando: el jugador puede elegir qué hacer
Protagonista: Ashur
Si: Ashur está en Zarabad
Si: Rashak va en el grupo de Ashur

== La advertencia ==
Rashak se adelanta hacia las puertas del palacio. Nadin te retiene un
instante, antes de que lo sigas.

Nadin: No confío en él, señor. Sería mejor irnos y dejarlo aquí.

* Seguir a Rashak hasta el rey.
  Un NPC lo elige: casi siempre
  -> La venta
* Rechazar la audiencia y alejarte.
  Un NPC lo elige: raro
  -> Por tu cuenta

== La venta ==
Rashak recibe una bolsa de manos del tesorero.

Zahrim: Yo ya he pagado.

> Rashak deja el grupo
> Ashur pasa a ser esclavo de Zahrim
> Nadin pasa a ser esclavo de Zahrim
> el grupo de Ashur entra en la compañía de Dahran
-> Fin
```

Las cuatro marcas que hoy guarda la apertura desaparecen: alcanza con mirar quién
va en el grupo, quién es esclavo de quién y cuánto pasó desde «La venta».

**Lo que cambia si el jugador no es Ashur:** hoy la apertura no ocurre. Con esto,
Rashak se suma a Ashur igual, y la venta ocurre si Ashur llega a Zarabad. Pero
todavía no hay nada que haga viajar a un NPC, así que por ahora se queda en la
costa. Eso llega con la etapa 3.

## 11. Qué pasa con lo que hay

| Pieza de hoy | Qué hace | Queda, cambia o desaparece |
|---|---|---|
| Pasos: viñeta, efectos, fin | Un evento es una cadena de pasos. | **Cambia:** pasan a ser escenas. |
| Puntos de activación | Trece momentos de las acciones del jugador. | **Queda,** con frases: «termina una acción», «el grupo llega a…». |
| Fecha fija | El evento salta ese día. | **Queda:** `Cuando: el 31 de enero de 2025`. |
| Quién lo ve (observación) | Se declara aparte. | **Cambia:** sale del protagonista y de `Se ve:`. |
| Prioridad | Ordena los que saltan juntos. | **Queda,** en palabras: `Primero: sí`. |
| Una vez por partida | Ningún evento se repite. | **Cambia:** sigue siendo lo normal, y `Se repite: sí` lo permite. |
| Variables del mundo | Marcas que comparten todos los eventos. | ~~**Desaparece** de los eventos comunes (§4).~~ **Queda** (§15.4). |
| La pantalla de los eventos | Retratos, texto y opciones. | **Queda** igual. |
| Lua en los eventos | Escribe el texto, las condiciones y los cambios. | **Queda** para las demostraciones y lo muy raro. ~~Los eventos nuevos no lo usan.~~ Un evento nuevo puede tener un pedazo en Lua (§15.6). |

## 12. Las partes

~~Cada una con su commit:~~ Reemplazadas por las de §17.

1. **Leer el formato**, revisar los errores y reescribir la apertura. Si el
   jugador es Ashur, tiene que verse igual que hoy.
2. **El dado, las opciones con requisitos y los NPC que eligen.** La apertura
   funciona con otro protagonista.
3. **Los bloques:** lo anotado, los caminos que se eligen solos, el tiempo, los
   que se repiten y escaparse. Con eso se escribe el cautiverio entero.

## 13. ~~Para decidir~~ Respondido en §14

1. **¿El riesgo se muestra?** Propongo que no (§5), como dijiste. Si al probar
   resulta injusto, mostrar la palabra es un cambio chico.
2. **¿Se dice por qué aparece una opción especial?** Propongo que sí, con una
   aclaración corta al lado: «(porque sos ladrón)», «(Nadin)». El jugador ve que lo
   que juntó le abrió una puerta.
3. **¿Qué salidas tiene el cautiverio?** En la muestra hay dos, escaparse y pagar.
   Propongo sumar que alguien del grupo venga a buscarlo y que el captor lo
   venda como esclavo.

## 14. Respuesta del usuario (2026-12-30)

- **El riesgo no se muestra** por ahora. Más adelante el jugador va a tener
  ciertas pistas.
- **Decir por qué aparece una opción especial:** sí, si se puede hacer.
- **El cautiverio no es una mecánica.** Escapar tiene que ser un evento
  significativo. Quien fue tomado prisionero, por ejemplo, no tendría dinero para
  pagar. Lo que el usuario prefiere:
  - el jugador queda varado en la prisión, y eso es un suceso importante de la
    historia;
  - quizás pasan los años, el personaje pierde la esperanza y ve cómo el mundo
    sigue sin él, sin poder jugar;
  - en tal año, tal personaje, familiar o amigo del príncipe, lo va a rescatar.
    Eso emociona por todo lo que hubo que esperar.
- **Con las heridas pasa lo mismo.** Duran, y a propósito nunca hubo forma de
  sanarlas: sanar tenía que ser un suceso dramático.
- **Regla: lo que es mecánico carece de significado.** No hay nada dramático en
  apretar un botón y tomar una poción.
- **El problema abierto.** No se pueden prever con eventos todas las situaciones,
  así que alguna forma mecánica va a hacer falta. Pero no puede estar fácilmente
  disponible ni llegar enseguida. El usuario todavía no sabe cómo hacerlo.
- **El formato:** le gusta la sintaxis. Su duda es que no ve cómo escribir una
  lógica más compleja: una tabla de posibilidades en vez de «sale bien o sale
  mal», y muchos si, si no, y, o. Por eso había pedido Lua. Su plan era usar los
  eventos como los de *RPG Maker*, que se arman con pseudocódigo.

## 15. La lógica completa *(agregado mío)*

La duda era justa: la primera versión solo mostraba lo simple. Los atajos de §3
a §5 quedan para lo común, y debajo hay una lógica como la de *RPG Maker*.

### 15.1. Si, si no

Un `Si:` puede ir en cualquier parte de una escena. Lo que va corrido debajo es lo
que pasa si se cumple: texto, cambios, opciones, saltos y otros `Si:`, sin límite
de profundidad.

```
- Si: Zahrim gobierna Zarabad
  - Si: el protagonista es enemigo de Zahrim
    Los guardias cruzan las lanzas.
    -> La puerta cerrada
  - Si no, pero: Nadin va en el grupo
    Nadin: Déjeme hablar a mí, señor.
    > anotar: habló Nadin
  - Si no:
    Nadie te mira dos veces.
- Si no:
  La puerta está abierta y no hay nadie que la cuide.
```

### 15.2. Y, o, no

Dentro de una línea se usan «y», «o» y «no»:

```
- Si: el protagonista es ladrón o cerrajero
- Si: Nadin va en el grupo y no está herido
```

«Y» y «o» no se mezclan en una misma línea, porque al leerla no se sabe cuál va
primero. Para mezclarlos se hace una lista, y una lista puede ir adentro de otra:

```
- Si todas:
    el protagonista no está herido
    alguna:
      el protagonista es ladrón
      Rashak va en el grupo
      ya pasó La noche de las llaves
  La cerradura no te dura nada.
```

### 15.3. Tablas

Como las de los manuales de *Dungeons & Dragons*. Cada fila puede llevar texto,
cambios, un `Si:`, otra tabla o un salto.

```
Tabla: dado de 10
  Suma 2 si: Nadin va en el grupo
  Resta 3 si: el protagonista está herido
  1 a 2:
    La fiebre no baja.
    -> La peor noche
  3 a 6:
    Pasa la noche. Nada más que eso.
  7 a 9:
    Alguien dejó agua junto a la puerta.
    > anotar: alguien ayuda
  10:
    -> La visita
```

- Un resultado por debajo de la tabla cuenta como la primera fila, y uno por
  encima, como la última.
- Si a la tabla le falta un número o lo repite, el juego lo avisa al empezar.
- Acá sí hay números: los ve quien escribe, nunca el jugador.
- `Dado: parejo` con «sale bien» y «sale mal» es un atajo para una tabla de dos
  filas.

### 15.4. Anotar y contar

- `> anotar: habló Nadin` es una marca del bloque.
- `> sumar 1 a sospecha`, y después `Si: sospecha es 3 o más`, es un contador del
  bloque.
- `> anotar en el mundo: …` y `> sumar 1 en el mundo a …` valen para todos los
  eventos y duran toda la partida.

En §4 había sacado las marcas del mundo, y era un límite de más. Cuando algo pueda
ser una característica o una relación, conviene eso, porque se ve en las fichas.

### 15.5. Repetir y reusar

- **Repetir:** se salta con `->` a una escena anterior.
- **Reusar:** `> hacer: La guardia revisa` pasa por esa escena y vuelve. Puede
  estar en otro archivo, y así muchos eventos comparten el mismo pedazo.

### 15.6. Lua, para lo que no entre

Donde va un `Si:` o un cambio se puede poner un pedazo de Lua. El resto del
evento sigue en el formato común. El juego no puede revisar lo que hay adentro, y
el archivo queda marcado para que se sepa.

### 15.7. Comparado con *RPG Maker*

| *RPG Maker* | Acá |
|---|---|
| Mostrar texto | Texto común, o `Nadin: …` |
| Mostrar opciones | `* …` |
| Condición y «si no» (*Conditional Branch*) | `- Si:`, `- Si no, pero:`, `- Si no:` |
| Interruptores (*Switches*) | `> anotar en el mundo: …` |
| Interruptores propios del evento (*Self Switches*) | `> anotar: …` |
| Variables | `> sumar 1 a …` |
| Variable al azar con varias condiciones | `Tabla:` |
| Etiqueta y salto (*Label*, *Jump to Label*) | `== Escena ==`, `-> Escena` |
| Evento común (*Common Event*) | `> hacer: …` |
| Páginas del evento, cada una con su condición | Varios archivos con su `Cuando:` y su `Si:`, o un `Si:` al principio |
| Mover, sumar al grupo, dar un objeto | `> …` |
| Script | Un pedazo de Lua |

### 15.8. Por qué aparece una opción

Se puede hacer. Cada condición de la lista tiene una segunda forma, corta: «el
protagonista es ladrón» se muestra «(porque sos ladrón)»; «Nadin va en el grupo»,
«(Nadin)». El juego la pone sola. Si hay varias condiciones o la frase queda mal,
el autor escribe la suya con `Porque:`, y con `Porque: nada` no se muestra.

## 16. El cautiverio y las heridas *(agregado mío)*

### 16.1. Lo que hay hoy

- **Preso:** el jugador solo puede acampar, un día por vez. No hay nada que lo
  saque de ahí.
- **Herido:** entra a cada combate con un golpe ya recibido~~, para siempre~~.
- **Incapacitado** (dos golpes): solo puede acampar, igual que el preso~~, y tampoco
  hay nada que lo recupere. **También queda trabado.**~~
- **Corrección (2026-12-30):** estaba mal. Acampar un día entero baja la herida un
  paso a todo el grupo: el incapacitado queda herido, y el herido, sano. Existe
  desde el primer ataque (2026-11-19) y el usuario no lo sabía. Es justo la cura
  mecánica que no quiere: **propongo sacarla cuando entre la tabla de §20**, no
  antes, porque el incapacitado quedaría trabado.

### 16.2. Esperar

El preso no recibe opciones para escapar: **espera**. Ya existe la pantalla de
esperar órdenes, donde los días pasan solos, los eventos saltan en su fecha y el
jugador puede cortar cuando quiera. Se usa la misma, más rápida para que un año no
sea eterno. Así ve pasar el mundo desde la celda.

En el camino saltan escenas cortas que no resuelven nada: el primer invierno, una
noticia de la guerra, un guardia nuevo que no sabe quién es.

### 16.3. El rescate escrito para alguien

Es el que imaginó el usuario. Nadie más que Ashur lo recibe:

```
# La que no dejó de buscar

Cuando: pasaron 4 años desde que Ashur cayó preso
Protagonista: Ashur
Papeles:
  madre: la madre de Ashur
Si: madre está viva
```

### 16.4. Para lo que no se puede prever: eventos escritos por papel

Es mi respuesta al problema abierto. En vez de un botón, **una red de eventos que
no nombran a nadie**: dicen «alguien que lo quiere», y el juego busca quién hay.

```
# Alguien vino

Cuando: pasaron 6 años desde que el protagonista cayó preso
Protagonista: alguien preso
Papeles:
  visitante: el primero que haya, vivo y libre, entre
    un familiar del protagonista
    alguien que iba en su grupo
    alguien que le debe algo
```

- **No es un botón.** El jugador no puede pedirlo ni saber cuándo llega.
- **Tarda.** Los eventos escritos para alguien van primero. Estos llegan años
  después, solo si no hubo otro.
- **Significa algo distinto cada vez**, porque depende de a quién ayudó el jugador
  y a quién perdió. Si viene alguien a quien liberó hace años, la historia la
  armó él.
- **Cuesta algo:** los años perdidos, una deuda con el que vino, o su vida.
- **Si no queda nadie que lo quiera, no viene nadie.** Muere en la prisión, y es
  uno de los finales. Así nunca queda trabado.

Unos pocos eventos así cubren todos los casos.

**Las heridas, igual.** Cada tanto, si alguien lleva mucho tiempo herido, salta un
evento por papel: uno del grupo que es herbalista, alguien que lo hospeda, un
enemigo que se compadece. No hay lugar ni objeto que cure a pedido. Para el
incapacitado conviene que tarde menos, porque mientras tanto no puede hacer nada.

### 16.5. Lo que hace falta en el juego

- recordar desde cuándo alguien está preso, herido o incapacitado: hoy no se
  guarda;
- papeles que se llenan buscando entre varios, en orden;
- que el preso y el incapacitado puedan esperar en la pantalla que ya existe.

## 17. Las partes, de nuevo

Cada una con su commit:

1. **Leer el formato con toda su lógica** (§15), revisar los errores y reescribir
   la apertura. Si el jugador es Ashur, se ve igual que hoy. **Hecha**
   (2026-12-30), con las búsquedas y «para cada» de §19. Lo que se puede escribir
   está en la [guía para escribir eventos](../guia-para-escribir-eventos.md).
   - Quedó afuera: las tablas (parte 2), los pedazos de Lua (§15.6), `hacer` con
     una escena de otro archivo (§15.5) y que un evento interrumpa un viaje o un
     ataque.
   - Si el protagonista no es el jugador, los eventos sin opciones ya ocurren sin
     mostrarse; los que tienen opciones esperan el dado de la parte 2.
2. **El dado, las tablas, las opciones especiales con su porqué y los NPC que
   eligen.** La apertura funciona con otro protagonista. **Hecha** (2026-12-30).
   - Quedó afuera: `Dura:` (§7). Para que pase tiempo entre escenas está
     «después de».
3. **Esperar y los eventos por papel** (§16), con unos pocos de muestra: el
   rescate de la madre, uno por papel para el preso, uno para las heridas y el
   final en la prisión.

## 18. Segunda respuesta del usuario (2026-12-30)

- **El formato:** está contento con lo que vio, y para lo que no vio confía en el
  criterio del asistente.
- **Papeles que el juego tiene que encontrar.** Muchas veces el que escribe no sabe
  quién va a estar. El evento usa un papel y el juego busca quién lo ocupa. También
  puede hacer falta:
  - **una referencia que nadie conoce de antemano:** «la persona que mató al
    dragón Fafnir»;
  - **cambiar muchas cosas sin nombrarlas:** «todas las personas en la ciudad de
    Nuris son apresadas».
  Hacen falta en el juego muchas funciones que encuentren información y
  referencias para que los eventos las usen.
- **Los eventos genéricos** le gustan pero no lo convencen: un evento genérico
  tiene un significado genérico. No se opone, porque un poco es mejor que nada.
- **El gran problema:** lo que se repite necesita soluciones que se repitan, y eso
  le quita importancia. Si estar herido o preso se resuelve fácil, no pesa.
- **Por qué el juego es corto y sin vuelta atrás.** Se termina en unas pocas
  horas, y así las cosas pueden salir muy mal: el jugador solo perdió un par de
  horas.
- **Dos ideas para resolverlo:**
  1. los eventos genéricos no son infinitos. Llega un momento en que ser herido o
     capturado ya no tiene arreglo;
  2. una **tabla como la de *Mordheim***. Ahí la banda es la misma entre combates.
     Al que cae se le tira después en una tabla, con dos dados de 6 leídos como un
     número de dos cifras: puede recuperarse, quedar con una secuela (rengo, ciego)
     o, en los peores casos, morir. Lo mismo para el prisionero: puede escaparse, o
     pueden pasar 10 años.
- **Lo mejor de esa tabla:** los personajes juntaban secuelas y se volvían únicos.
  A veces una secuela era beneficiosa.

## 19. Encontrar a quién *(agregado mío)*

Un papel se llena con una **búsqueda**~~, y una búsqueda se puede usar en cualquier
lugar donde va un nombre~~. En el resto del evento se usa el papel.

```
Papeles:
  matador: quien mató a Fafnir
  carcelero: quien tiene preso al protagonista
  viejo amigo: alguien que está en Nuris y es navegante
```

Para muchos a la vez, `Para cada`:

```
- Para cada persona que está en Nuris y no es guerrero:
  > esa persona queda presa de Zahrim
```

- Las búsquedas salen de lo mismo que las condiciones: cómo es, dónde está y con
  quién tiene una relación. No hay una función por pregunta: toda relación se
  puede preguntar de los dos lados.
- **Si no hay nadie** para un papel, el evento no salta.
- **Si hay varios,** va el primero que cumple, siempre en el mismo orden; cuando
  exista el dado de los eventos (parte 2) se podrá pedir uno al azar.
- **El límite:** solo se encuentra lo que quedó en el mundo. «Quien mató a
  Fafnir» funciona porque la muerte deja la relación «matado por». «Quien incendió
  Zarabad» necesita que el incendio deje algo parecido.

## 20. La tabla de las heridas y del cautiverio *(aprobada y hecha, 2026-12-30: §21)*

Tomo la segunda idea del usuario, y resuelve también la primera.

### 20.1. Es un evento más

La tabla se escribe en un archivo con el formato de siempre. No hace falta otro
sistema, y cada fila puede llevar a una escena, no solo a un resultado.

### 20.2. Las heridas

Después del combate, cada uno que terminó herido tira, sea del jugador o NPC. El
que quedó incapacitado tira con desventaja. De mejor a peor:

- **se recupera** y no queda nada;
- **se endurece:** sale mejor de lo que estaba;
- **una secuela:** rengo, tuerto, mano torpe, una cicatriz que asusta, miedo al que
  lo hirió, odio por el que lo hirió;
- **la herida no cierra:** sigue herido y vuelve a tirar más adelante;
- **muere.**

### 20.3. Por qué no le quita importancia

- **Cada tirada puede salir muy mal**, así que ser herido nunca es barato.
- ~~**No es infinito.** Cada secuela que ya tiene empeora la próxima tirada. El que
  sobrevivió a cinco combates es único, y está cerca del final.~~ (§21)
- **La secuela es lo que le da el significado.** Es una característica de la ficha,
  así que los eventos la pueden usar: al rengo se le cierran unas opciones y se le
  abren otras, y alguien puede reconocer la cicatriz. La tabla es mecánica; lo que
  deja se vuelve historia.

### 20.4. El cautiverio

Se tira **una sola vez**, al caer preso, y el jugador no ve el resultado: solo ve
pasar los días.

- se escapa enseguida;
- se escapa después de meses o años;
- lo venden como esclavo;
- pasan diez años;
- no sale nunca.

Mientras espera puede llegar un evento escrito para él, como el de la madre de
Ashur, y ese gana sobre la tabla. ~~Cada captura empeora la siguiente.~~

### 20.5. Los genéricos

Los de §16.4 quedan como algunas filas de estas tablas («alguien vino»), y cada
uno puede salir una sola vez por partida.

## 21. Tercera respuesta del usuario (2026-12-30) y lo que se hizo

- **«Quién incendió Zarabad» es una relación,** como «matado por»: se mira la
  ciudad y se encuentra a quién. Existen «incendiado por» y «herido por», y el
  combate ya anota quién hirió o mató a quién, si tiene nombre.
- **La tabla está bien, pero no toda secuela empeora la próxima tirada.** «Puede
  que la empeore, puede que no.»
- **Visto bueno** a las dos tablas y a que acampar no cure.

**Las heridas** (`events/generales/la_herida.evento`). Dado de 20: muere (1), la
herida no cierra y se vuelve a tirar a los 20 días (2 a 4), deja una marca (5 a 10),
cicatriza (11 a 18), sale más duro (19 y 20). Al que cayó fuera de combate se le
resta 3. De las marcas, solo «debilitado» empeora la próxima tirada; las otras son
rengo, tuerto, mano torpe, cicatriz temible, miedo a quien lo hirió y enemistad con
quien lo hirió. «Curtido» la mejora.

**El cautiverio** (`events/generales/el_cautiverio.evento`). Se tira una vez: se
escapa a los 2 días, a los 8 meses o a los 3 años; a los 2 meses lo venden; a los 10
años lo sueltan; a los 25 muere en la celda. El jugador no ve el resultado. En la
prisión, «Dejar pasar el tiempo» avanza de a un mes, y
`los_anios_en_la_celda.evento` cuenta algunos momentos.

**El rescate escrito para Ashur** (`events/apertura/nadin_no_dejo_de_buscar.evento`).
A los 4 años lo encuentra Nadin, si está vivo y libre. No es la madre, como decía
§16.3, porque hoy ella no está en el mapa.

**Todavía no:** las marcas no cambian el combate, solo sirven para los eventos. Y
faltan los eventos genéricos de §20.5.

## 22. Un combate dentro de un evento (2026-12-30)

Pedido del usuario: un evento que provoca un combate, suma aliados al grupo y sigue
según el resultado. Se escribe con `Combate:`, `Aliados:`, `Se gana` y `Se pierde`;
el detalle está en la [guía](../guia-para-escribir-eventos.md). El evento queda
abierto mientras se pelea, y no pasa el tiempo. Cuando termina, los heridos, los
presos y los muertos que dejó tienen sus eventos de siempre.
