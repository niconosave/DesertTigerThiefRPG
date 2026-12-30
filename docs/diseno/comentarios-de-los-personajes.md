# Los comentarios de los personajes

Estado: **en discusión** (2026-12-29). Sin código. Respuestas del usuario en
§9 y §10. Contrato técnico propuesto:
[contrato 24](../tecnica/acciones/24-comentarios-de-los-personajes.md).

## 1. Lo que pidió el usuario

- **Intercambios de comentarios** entre los personajes en la viñeta antes del
  combate. Es una oportunidad para que se muestren sus personalidades y sus
  relaciones. **No todo lo que dicen tiene que servir para el combate.**
- **Algo robusto**, porque los personajes tienen muchas relaciones:
  - **tablas de términos**: Nadin es el sirviente del príncipe, así que se
    refiere a él con cierta terminología. Los textos llevan huecos que buscan
    esos términos en las tablas;
  - **frases con condiciones**, y varias de esas condiciones pueden ser las
    relaciones entre los personajes;
  - las tablas **crecen** con cada relación que se agregue al juego.
- **Relaciones nuevas:**
  - **Ashur y Rashak** tienen un trato extraño: Rashak le prometió que lo iba
    a llevar y a ayudar, pero es un personaje turbio;
  - **Nadin y Ashur** son compañeros de guerra de mucho tiempo y se conocen.
    Había una costumbre: las familias nobles adoptaban chicos de la misma edad
    que sus hijos para que, al crecer juntos, fueran soldados leales. Como el
    chico era pobre, el beneficio era enorme. Nadin le es agradecido y leal, y
    son amigos, pero no puede expresarlo del todo abiertamente, porque son
    siervo y señor. Nadin puede estar contento de ir a la batalla con el
    príncipe: «no hay nada como un día de batalla».
- **La clase:** Nadin es caballero y Rashak es ladrón. A veces Nadin puede
  desaprobar lo que pasa; otras veces no es moral, sino gustos u opiniones
  encontradas, o cosas que le sorprenden o le parecen raras.
- **Los que hacen lo mismo de distinta manera:** el bandido, el ladrón y el
  hostigador. Cuando uno de ellos da su informe de espía, otro de esas clases
  puede criticarlo o comentar:
  - al **bandido**, todo el cuidado del ladrón espiando en la ciudad le parece
    molesto e innecesario;
  - al **ladrón**, la forma de espiar del bandido en el campo le parece tosca,
    sin gracia y tonta: «apenas si pudo ver algo»;
  - al **hostigador**, el ladrón que espía en la ciudad le parece que supone
    demasiado y que no sabe tanto de lo que pasa adentro del palacio.
- **La moralidad**, para después: acciones del líder que un personaje no puede
  soportar (un caballero no huiría del enemigo). No va ahora.
- **Las personalidades:** el usuario va a usar el sistema de colores de
  *Magic: The Gathering*. Primero los cinco, después las combinaciones de dos,
  donde hay una diferencia importante cuando los colores son opuestos,
  después las de tres, las de cuatro y la de cinco.
- **El orden:** primero las personalidades, después la clase, después las
  relaciones. La **raza** también (Nadin y Ashur son humanos; Rashak es un
  tigre). La **cultura**, más adelante.

## 2. Lo que hay hoy

**Las frases** (`content/base/preparacion.ron`). Cada una tiene un momento,
quién la dice (el espía, el líder, otro, el jugador o alguien con honor) y,
opcionalmente, una clase y una personalidad que tiene que tener quien la dice.
Entre las que se pueden decir, se elige una al azar. Los huecos son pocos: el
nombre del espía, la misión, el lugar, un camino y cuántos guardias.

- Hay **una frase por momento**, sin respuestas.
- Comentarios hay **cuatro**: dos sobre las entradas especiales (un ladrón y un
  bandido cautos) y dos sobre los guardias (un caballero y un guerrero pesado
  agresivos).

**Las personalidades** son tres: agresivo, cauto y ordenado.

| Personalidad | Qué decide hoy | Quién la tiene |
|---|---|---|
| Agresivo | Propone mandarse sin plan | Nadin, Samir, Gorun |
| Cauto | Tiene la idea de espiar; propone ir escondido | Rashak, Hazek, el cazador, Kazir, Miraz, Neshra, Sahmun, Zahrim |
| Ordenado | Nada, solo frases | Ashur, Dahran, Zulema |

**Orgulloso** va aparte: aguanta un poco más el miedo en el combate (Zahrim,
Miraz y Darun).

**Las relaciones entre personajes** que ya existen: sirviente, guardia de,
esclavo de, padre, madre, matado por, enemigo de, pacto con, tratos con,
prisionero de, liberado de y salvado por. En el grupo del jugador:

- Nadin es **sirviente** de Ashur.
- Rashak tiene **tratos con** Zahrim y con Neshra.
- Entre Ashur y Rashak, y entre Nadin y Rashak, **no hay nada**.

**Cómo se tratan en los eventos** de la apertura: Nadin le dice «señor» a
Ashur y le habla de usted; Ashur lo tutea («Estoy bien, Nadin»). Nadin
desconfía de Rashak desde el principio («No confío en él, señor»), y en
Zarabad Rashak los vende al servicio de Zahrim.

**La raza** es una característica: la gente tigre tiene `hombreTigre`; los
demás son humanos. **La cultura** no existe todavía.

## 3. Cómo se arma *(agregado mío)*

### 3.1. Los papeles

En cada comentario hay **papeles**: quién habla y de quién habla o a quién le
habla. Hoy hay cinco fijos (espía, líder, otro, jugador, con honor). Con esta
propuesta, el que habla y los demás papeles se buscan por condiciones: «uno
que sea bandido, cuando el espía es un ladrón».

### 3.2. Las condiciones

Una frase puede pedir cualquiera de estas cosas:

| Sobre qué | Ejemplos |
|---|---|
| El momento | después del planteo, después de que el espía cuenta los guardias, después de elegir el plan |
| El lugar | en la ciudad, en el campo |
| Lo que pasó | el espía encontró cómo llevarlos o no; eligieron ir escondidos, a la carga, sin plan |
| La personalidad de un papel | el que habla tiene rojo; el espía es azul |
| La clase de un papel | el que habla es bandido y el espía es ladrón |
| La raza de un papel | el que habla es un tigre y el líder es humano |
| Una relación entre dos papeles | el que habla es sirviente del líder |
| ~~Lo que ya se dijo en la escena~~ | ~~a este espía ya lo criticaron (§3.4)~~ |

### 3.3. Gana la más precisa

**Una frase sale solo si se cumplen todas sus condiciones**, a rajatabla, como
un `if` (aclaración del usuario, §9.1). Lo que sigue es solo para elegir entre
las que se cumplen todas.

Entre las frases que se pueden decir, **gana la que pide más condiciones**.
Entre las que piden lo mismo, se elige al azar. Así las tablas crecen sin
romper nada:

- una frase general («a uno con rojo le parece que hablan demasiado») sigue
  andando;
- una más precisa («Nadin, sirviente y hermano de leche del líder, contento de
  pelear») le gana cuando se dan sus condiciones.

Es la forma en que Valve armó los diálogos de *Left 4 Dead*, y se usa porque
aguanta miles de frases sin que se pisen.

### 3.4. Las respuestas

~~Una frase puede **dejar una marca**: «criticó al espía». Otra frase puede
pedir esa marca, y así se arma un **intercambio**: el bandido critica, el
ladrón le contesta.~~ Las marcas quedan para después (§9.2).

**El intercambio se escribe junto** *(agregado mío)*: un comentario y su
respuesta van en la misma entrada, cada línea con quién la dice, y las
condiciones son de toda la entrada. El bandido critica y el ladrón le
contesta. Dos o tres líneas, nada más.

### 3.5. Cuánto se habla

Si todos comentan todo, la escena se hace larga. Para que no pase:

- ~~los comentarios **pueden no salir**: cada oportunidad tiene una chance;~~
- ~~como mucho **tres intercambios** por escena (el número se ajusta jugando);~~
- ~~cada personaje dice **un comentario propio** como mucho, más las respuestas;~~
- una frase que salió **no se repite** en la reunión siguiente.

Las tres primeras las reemplaza la economía de comentarios del usuario (§3.9),
que vale para todo el juego.

### 3.6. Las tablas de términos

Los huecos de los textos buscan cómo llama el que habla a otro. Por ejemplo,
`{trato:líder}`:

| El que habla, respecto del otro | Cómo lo llama |
|---|---|
| Es su sirviente | «señor» |
| Le da una ayuda interesada (§5.2) | «príncipe», o lo que el usuario prefiera |
| No tienen nada | su nombre |

Después, la misma tabla puede mirar también la cultura o la personalidad.

### 3.7. Usted y vos

En castellano no alcanza con cambiar una palabra: Nadin le habla de usted a
Ashur, y Ashur lo trata de vos. El verbo cambia («¿Puede levantarse?» o «¿Podés
levantarte?»). Por eso la tabla también dice **cómo le habla**: de usted o de
vos. Una frase escrita de usted pide esa condición, y si hace falta se escribe
dos veces.

### 3.8. Dónde se puede comentar

En la reunión, sin tocar el orden de lo importante:

- después del planteo del líder;
- después de cada cosa que cuenta el espía;
- cuando alguien propone algo: la carga o mandarse sin plan;
- después de que el jugador elige el plan: el ordenado lo aprueba, al agresivo
  le gusta la carga, al caballero no le gusta ir escondido;
- en el montaje, sobre el equipo: «¿Con la malla? Vamos a sonar como
  campanas»;
- al anochecer.

Lo que hoy es `quien: "honor"` pasa a ser una condición más: «el que habla
tiene una clase con honor».

### 3.9. La economía de comentarios

Idea del usuario (§9.3). Los comentarios son **un género de todo el juego**:
los personajes van a comentar en muchos lugares, no solo antes del combate.
Para que el juego no se haga lento de tanto que hablan:

- Hay **una sola cuenta para todo el juego**: cuántos comentarios escuchó el
  jugador hace poco.
- Cada comentario la **sube**, y con el tiempo **baja**. Se piensa en
  **comentarios por minuto**.
- Si la cuenta está alta, el comentario **no se dice**, aunque se cumplan sus
  condiciones.

*(Agregado mío:)*

- **Solo cuentan los comentarios.** Lo que el jugador necesita saber (lo que
  cuenta el espía, las propuestas, las preguntas) se dice siempre y no suma.
- **Cada línea suma**: un intercambio de dos líneas cuenta dos.
- **Los minutos son reales**: si el jugador se queda leyendo, la cuenta baja
  igual. Cuántos por minuto se ajusta jugando.

## 4. Las personalidades: los colores

### 4.1. Los cinco

Como los describe *Magic*. El objetivo de cada color y cómo lo busca:

| Color | Qué busca y cómo | En la reunión *(agregado mío)* | Hoy |
|---|---|---|---|
| **Blanco** | La paz, con orden: reglas, deber, comunidad | Quiere un plan y que cada uno cumpla su parte; critica la improvisación | ordenado |
| **Azul** | La perfección, con conocimiento: pensar antes de actuar | Tiene la idea de espiar; pregunta lo que el espía no supo | parte de cauto |
| **Negro** | El poder, con oportunidad: interés propio, ambición | Busca la ventaja y el botín; también tiene la idea de espiar, para encontrar el punto débil | parte de cauto («busca oportunidades») |
| **Rojo** | La libertad, con acción: emoción, impulso | Es impaciente: propone mandarse sin plan; disfruta la pelea | agresivo |
| **Verde** | La armonía, con aceptación: instinto, costumbre, lo natural | Confía en el instinto y en lo de siempre; desconfía de las tretas | nada |

### 4.2. Los pares: aliados y opuestos

Los colores están en una rueda: blanco, azul, negro, rojo y verde. Los que
están al lado son **aliados** y se mezclan sin problema. Los que están
enfrentados son **opuestos**: un personaje con dos colores opuestos tiene una
**tensión adentro**, y eso da frases en las que se contradice o se contiene.

| Par | Tipo | Qué es |
|---|---|---|
| Blanco y azul | aliados | la ley, el orden pensado |
| Azul y negro | aliados | los secretos, la información como poder |
| Negro y rojo | aliados | el placer y el caos: hacer lo que uno quiere |
| Rojo y verde | aliados | la furia libre, lo salvaje |
| Verde y blanco | aliados | la comunidad: todos juntos |
| Blanco y negro | opuestos | la jerarquía y las deudas: la obligación como poder |
| Azul y rojo | opuestos | el ingenio: probar cosas |
| Negro y verde | opuestos | la supervivencia: la vida y la muerte como ciclo |
| Rojo y blanco | opuestos | la justicia en armas: el valor |
| Verde y azul | opuestos | mejorar lo natural: adaptarse |

### 4.3. Tres, cuatro y cinco

- **De tres**: un color con sus dos aliados, o un color con sus dos opuestos.
- **De cuatro**: se definen por el que les falta.
- **El de cinco**: todos.

Propuesta *(agregado mío)*: la personalidad es **un conjunto de colores**,
de uno a cinco, así que las combinaciones de tres, cuatro y cinco andan desde
el principio. Para empezar, el contenido usa uno o dos.

### 4.4. Los nombres en el juego

Los nombres de las combinaciones (las cofradías y los clanes de *Magic*) son de
*Magic*. Los usamos en el diseño como referencia, pero **en el juego van
palabras nuestras**, como pide la regla de palabras y no números *(agregado
mío)*. Confirmado por el usuario: términos coloquiales (§4.8).

### 4.5. Lo que cambia

- **Agresivo** pasa a **rojo**: propone mandarse sin plan.
- **Ordenado** pasa a **blanco**.
- **Cauto** pasa a **azul o negro**: la idea de espiar la tiene alguien azul o
  negro, o alguien que conoce el lugar. Ir escondido lo propone el mismo.
- **Orgulloso**, ver la duda de §8.

Para los tres del grupo *(agregado mío; el usuario decide)*:

| Personaje | Hoy | Colores | Por qué |
|---|---|---|---|
| Ashur | ordenado, caballero | blanco | el heredero que quiere recuperar el trono: orden y deber |
| Nadin | agresivo, caballero | rojo y blanco | le gusta pelear (rojo) y es leal (blanco). Son opuestos: quiere decir lo que siente y se contiene, como pide la relación con Ashur |
| Rashak | cauto, ladrón | azul y negro | el par de los espías: piensa antes de actuar (azul) y busca su propio interés (negro) |

### 4.6. La rueda del usuario

El usuario reinterpretó la rueda con términos que le parece que funcionan
mejor (§9.5). Los leí de su imagen; si algo quedó mal ubicado, se corrige.

| Color | En la rueda |
|---|---|
| Blanco | Ethos |
| Azul | Logos |
| Negro | Ego |
| Rojo | Pathos |
| Verde | Eros |

Los aliados, por el borde de la rueda:

| Par | En la rueda |
|---|---|
| Ethos y Logos (blanco y azul) | orden |
| Logos y Ego (azul y negro) | dominación |
| Ego y Pathos (negro y rojo) | independencia |
| Pathos y Eros (rojo y verde) | libertad |
| Eros y Ethos (verde y blanco) | jerarquía |

Los opuestos, por adentro: cada uno tira para su lado.

| Opuestos | Uno quiere | El otro quiere |
|---|---|---|
| Ethos y Pathos (blanco y rojo) | seguridad | libertad |
| Ethos y Ego (blanco y negro) | el grupo; lo moral | el individuo; lo amoral |
| Eros y Logos (verde y azul) | instinto | lógica |
| Logos y Pathos (azul y rojo) | estudio | acción |
| Eros y Ego (verde y negro) | armonía | supremacía |

La rueda está dentro de un círculo marcado «cosmos / individuo». Para los
términos valen estos; la tabla de §4.2 queda como referencia de *Magic*.

### 4.7. Lo que sirve del artículo

El usuario pasó el artículo de Duncan Sabien, *The MTG Color Wheel*. Le parece
que en algunas categorías está equivocado (§9.5). Para escribir las frases
sirve esto *(agregado mío)*:

| Color | La pregunta que se hace | Cuando se pone difícil |
|---|---|---|
| Blanco | ¿Qué es lo correcto? | se aferra más a las reglas |
| Azul | ¿Qué tiene más sentido? | se traba en los detalles |
| Negro | ¿Qué me conviene a mí? | todo es un trato; no soporta deberle nada a nadie |
| Rojo | ¿Qué tengo ganas de hacer? | se desespera o explota |
| Verde | ¿Cómo se hace esto normalmente? | se entrega |

### 4.8. Los nombres para el jugador

Por dentro, colores; al jugador, **términos coloquiales** (usuario, §9.5).
Propuesta *(agregado mío)*: cada personalidad (cada combinación) tiene su
nombre. Se nombran a medida que se les asignan a los personajes, no todas de
una vez. ~~Mientras una no tiene nombre, se muestra con las palabras de sus
colores («recto e impulsivo»).~~ Cambiado en §10.2: un personaje puede tener
más de una personalidad.

| Personalidad | Nombre *(agregado mío)* |
|---|---|
| Blanco (Ashur) | recto |
| Azul | reflexivo |
| Negro | ambicioso |
| Rojo | impulsivo |
| Verde | instintivo |
| Rojo y blanco (Nadin) | valiente |
| Azul y negro (Rashak) | astuto |

### 4.9. Para qué sirven los colores *(agregado mío)*

Pregunta del usuario (§9.6):

- **Que se note en lo que dicen.** Las frases piden colores, y se escriben
  desde la pregunta de cada color (§4.7).
- **Las tensiones de los opuestos.** Un personaje con colores opuestos se
  contradice o se contiene: Nadin quiere festejar la pelea (libertad) y se
  frena por su lugar de sirviente (seguridad, el deber).
- **Quién propone qué en la reunión**, como hoy, pero con colores: la idea de
  espiar, el azul o el negro; mandarse sin plan, el rojo; criticar la
  improvisación, el blanco.
- **Más adelante**: el campamento, los eventos y la moralidad (qué no soporta
  cada uno del líder). Nada de esto va ahora.
- **El combate no cambia.** Las personalidades de hoy tampoco lo tocan; solo
  orgulloso, que no es una personalidad (§9.6).

## 5. Lo que se agrega al mundo *(agregado mío)*

### 5.1. Hermano de leche: Nadin respecto de Ashur

Para la costumbre que contó el usuario hay un nombre viejo: **hermano de
leche**. Es el chico que crió la misma nodriza junto al hijo de una casa
noble. En el mundo árabe es un lazo reconocido, y encaja con el juego. Otra
opción es «hermano de crianza».

Junto con **sirviente**, da lo que pidió el usuario: le es leal y agradecido,
son amigos, pero le habla de usted y le dice «señor». Las frases muestran el
cariño adentro de la formalidad.

Si después hace falta una para los que pelearon juntos sin criarse juntos
(«compañeros de armas»), se suma aparte.

### 5.2. Ayuda interesada: Rashak respecto de Ashur

Rashak le prometió llevarlo y ayudarlo, pero por su propio interés. **Ayuda
interesada** dice las dos cosas: hay una promesa y hay algo turbio. Va con lo
que Rashak ya tiene: desea hacer fortuna.

Más adelante, cuando Rashak los vende en Zarabad, el evento puede cambiar la
relación. No va ahora.

### 5.3. Desconfía de: Nadin respecto de Rashak

En la apertura, Nadin dice «No confío en él, señor». Con esta relación, Nadin
puede criticar lo que dice Rashak. La puede poner el contenido desde el
principio, o el evento.

Los archivos de estos tres personajes los está editando el usuario: cuando se
programe, solo se tocan las líneas de las relaciones, y se pregunta antes.

## 6. Ejemplos para la reunión

Son ejemplos, para ver cómo suena. La primera tanda la escribo yo y el usuario
la cambia (como en la preparación, §25.4).

### 6.1. Por la personalidad *(agregado mío)*

| Cuándo | Quién | Frase |
|---|---|---|
| Alguien propone mandarse sin plan | uno blanco | «Sin plan, cada uno va a hacer lo que quiera.» |
| El espía no supo algo | uno azul | «¿Y no viste nada más? Así vamos medio a ciegas.» |
| El espía sabe dónde está lo que buscan | uno negro | «¿Y qué más hay para llevarse?» |
| Después del planteo | uno rojo | «¿Para qué tanta charla? Ya quiero que empiece.» |

### 6.2. Por la clase

Las tres primeras son la idea del usuario; las palabras, mías.

- **El ladrón espió en la ciudad; comenta un bandido:**
  - Bandido: «Tanta vuelta para mirar una pared. En el campo ya estaríamos
    adentro.»
  - Ladrón: «En el campo no hay paredes. Por eso no sabés mirarlas.»
- **El bandido espió en el campo; comenta un ladrón:**
  - Ladrón: «Con tanto ruido, me extraña que hayas visto algo.»
  - Bandido: «Vi lo que hacía falta. El resto lo veo con la espada.»
- **El ladrón espió en la ciudad; comenta un hostigador:**
  - Hostigador: «Sabés cómo es la puerta. Lo de adentro te lo estás
    imaginando.»
  - Ladrón: «Me lo imagino bien. Por eso sigo vivo.»
- **El ladrón cuenta una entrada especial de la ciudad; comenta un
  caballero** *(agregado mío)*:
  - Caballero: «¿Por las cloacas? ¿Como las ratas?»
  - Ladrón: «Las ratas siempre salen vivas.»
- **Eligieron ir escondidos; comenta un caballero o un guerrero** *(agregado
  mío)*:
  - Caballero: «Escondidos. Como ladrones.»
  - Un ladrón, si hay: «Como ladrones que vuelven vivos.»

### 6.3. Por las relaciones *(agregado mío)*

- **Nadin, hermano de leche y sirviente de Ashur, cuando hay pelea:**
  - Nadin: «¡No hay nada como un día de batalla! ¿No es cierto, Ash...?
    Señor.»
  - Ashur: «Como siempre, Nadin.»

  Casi se le escapa el nombre y se corrige: es la amistad que no puede decir
  en voz alta.
- **Nadin desconfía de Rashak, que espió y encontró cómo llevarlos:**
  - Nadin: «Si Rashak dice que es seguro, yo miraría dos veces, señor.»
  - Rashak: «Mirá todas las veces que quieras. Igual vas a entrar por donde
    te digo.»
- **Rashak, ayuda interesada, cuando el espía pasó:**
  - Rashak: «Le dije que conmigo no le iba a faltar nada, príncipe. Después
    hablamos de lo mío.»

### 6.4. Por la raza *(agregado mío)*

- **Un tigre, cuando los humanos van con armadura pesada:**
  - Rashak: «Con tanto hierro encima, a ustedes los humanos los oye
    cualquiera.»

## 7. Para después

- **La moralidad** (usuario): lo que un personaje no soporta del líder.
- **La cultura** (usuario).
- **Que se acuerden de lo que pasó**: que la venta en Zarabad cambie lo que
  Nadin y Ashur dicen de Rashak.
- **Otros lugares** donde usar lo mismo: el campamento, los viajes, el combate.

## 8. Dudas

Respondidas en §9.6.

1. **Orgulloso**: hoy va aparte y sirve en el combate. ¿Queda así, o pasa a
   salir de los colores?
2. **Los nombres de las relaciones nuevas**: hermano de leche, ayuda interesada
   y desconfía de. ¿Van, o preferís otros?
3. **Los colores de Ashur, Nadin y Rashak** (§4.5): ¿así, o los cambiás?
4. **Desde dónde empezar**: el usuario propuso primero las personalidades,
   después la clase y después las relaciones. Mi propuesta es programar de una
   vez el sistema de §3, que sirve para las tres, y llenar las frases en ese
   orden.

## 9. Respuestas (2026-12-29)

### 9.1. Las condiciones, a rajatabla

Aclaración del usuario: si una frase tiene condiciones, se tienen que cumplir
a rajatabla, como un `if`. No puede pasar que una frase pida que el que habla
sea amigo del otro, le haya salvado la vida y sea astuto, y que la diga alguien
que es amigo y astuto pero no le salvó la vida.

Así está pensado (§3.3): una frase sale solo si se cumplen **todas** sus
condiciones. «La más precisa» es solo para elegir entre las que se cumplen
todas.

**¿Hace falta un sistema, o alcanza con un `if` en el código?** *(respuesta
mía)* Cada condición es un `if`. La diferencia es dónde se escribe:

- **En el código**: cada frase nueva es un cambio en el código, y las frases
  quedan lejos de sus condiciones.
- **En el archivo de las frases**, al lado de cada frase, como hoy la clase y
  la personalidad en `preparacion.ron`: el código tiene un `if` por cada tipo
  de condición (la clase, la relación, la raza…), no uno por frase. Agregar
  una frase es escribirla con sus condiciones, sin tocar el código.

Para que las tablas crezcan con las relaciones, conviene lo segundo. Es poco
más que lo que ya hay: se suman tipos de condición a los dos que existen.

### 9.2. Las marcas, para después

Las marcas de los intercambios (§3.4) no hacen falta por ahora. Quedan como
mejora futura. Los intercambios se escriben juntos.

### 9.3. La economía de comentarios

Idea del usuario: los comentarios son un género de todo el juego, y hay una
economía global, con una cantidad de comentarios por minuto. Se lleva un
número de cuántos comentarios escuchó el jugador hace poco, para que, aunque se
den las condiciones, los personajes no le tiren comentarios todo el tiempo.
Es global porque van a comentar en muchos lugares. Va en §3.9.

### 9.4. Sabor, no mecánica

Los comentarios son para darle sabor al juego; no tienen por qué ser una
mecánica.

### 9.5. Las personalidades

- Se usan los colores de *Magic*, pero al jugador se le muestran **términos
  coloquiales** que entienda. Va a encontrar distintas personalidades (§4.8).
- Las personalidades que propuse para cada color son las que el usuario había
  pensado.
- **El artículo** (Duncan Sabien, *The MTG Color Wheel*): al usuario le parece
  que en algunas categorías está equivocado, y que intenta explicar varias
  cosas para hacerlo más entendible. Según el usuario, los colores vienen de la
  alquimia china: es un sistema coherente por dentro, que clasifica las cosas
  del mundo a partir de la relación entre cinco elementos, y de ahí explica
  todo lo demás.
- **La rueda del usuario**, con sus términos: §4.6.

### 9.6. Las dudas de §8

1. **Orgulloso.** El usuario no lo recordaba como personalidad. Está en el
   juego como característica desde antes de la reunión: «da importancia a su
   posición y al reconocimiento que recibe», y en el combate aguanta un poco
   más el miedo (Zahrim, Miraz y Darun). En la preparación (§23.2) quedó fuera
   de la viñeta. **No es una personalidad ni un color**: queda como está
   *(agregado mío)*.
2. **Los nombres de las relaciones nuevas**: aprobados.
3. **Los colores de Ashur, Nadin y Rashak**: aprobados. Para qué sirven:
   §4.9.
4. **Programar de una vez el sistema de §3**: le resulta agradable; quería
   saber más de las condiciones (§9.1).

## 10. Respuestas (2026-12-29, segunda vuelta)

### 10.1. Las condiciones, en los archivos

Aprobado: las condiciones van en los archivos del contenido. Pueden ser uno o
varios archivos RON, y el diseñador puede agregar más cosas.

### 10.2. Los nombres de las personalidades

- **Ordenado pasa a llamarse recto**: le gusta el nombre. Las personalidades no
  se repiten: cualquier otro personaje que sea solo blanco tiene la
  característica recto.
- **Una aclaración mía**: en §4.8, reflexivo, ambicioso, impulsivo e instintivo
  no son de Ashur. Son los nombres de los otros colores solos, por si alguien
  los tiene. Ashur es solo recto. Se crean solo las personalidades que tiene
  alguien.
- **Nombrar todas las combinaciones es difícil** (¿cómo se llama rojo, verde y
  azul?). Idea del usuario: combinar personalidades, para que una persona
  tenga todos los colores que le queremos poner. Queda así: un personaje
  tiene una o más personalidades, sin repetir colores, y si la combinación
  entera tiene nombre, se usa ese
  ([contrato 24, §2.2](../tecnica/acciones/24-comentarios-de-los-personajes.md)).
- **Valiente no es agresivo**: alguien puede ser valiente y muy indirecto.
  Pero rojo y blanco sí se parece a valiente, y queda para Nadin. Agresivo,
  que era el rojo solo, pasa a **impulsivo**.
- Se sigue discutiendo mientras se trabaja.

## 11. Respuestas (2026-12-30)

- **Economía**: un máximo más alto, para que se acumule y haya ratos de mucha
  y de poca charla. Pasado el límite, un chequeo al azar, más difícil cuanto
  más se pasa, para que los comentarios bajen de a poco y no de golpe
  ([contrato 24, §7](../tecnica/acciones/24-comentarios-de-los-personajes.md)).
- **Cauto no es astuto.** Cauto no quiere correr riesgos, y menos sin buena
  información; no tiene por qué ser inteligente: **azul y negro**, y sigue
  llamándose cauto. Astuto es el inteligente, que entiende lo complicado y ve
  los detalles que a otros se les pasan: **azul solo**.
- Se trabaja en la rama del ataque y el rescate.
