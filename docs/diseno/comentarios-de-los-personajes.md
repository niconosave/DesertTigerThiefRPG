# Los comentarios de los personajes

Estado: **en discusión** (2026-12-29). Sin código.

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
| Lo que ya se dijo en la escena | a este espía ya lo criticaron (§3.4) |

### 3.3. Gana la más precisa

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

Una frase puede **dejar una marca**: «criticó al espía». Otra frase puede
pedir esa marca, y así se arma un **intercambio**: el bandido critica, el
ladrón le contesta. Dos o tres líneas, nada más.

### 3.5. Cuánto se habla

Si todos comentan todo, la escena se hace larga. Para que no pase:

- los comentarios **pueden no salir**: cada oportunidad tiene una chance;
- como mucho **tres intercambios** por escena (el número se ajusta jugando);
- cada personaje dice **un comentario propio** como mucho, más las respuestas;
- una frase que salió **no se repite** en la reunión siguiente.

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
mío)*.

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

1. **Orgulloso**: hoy va aparte y sirve en el combate. ¿Queda así, o pasa a
   salir de los colores?
2. **Los nombres de las relaciones nuevas**: hermano de leche, ayuda interesada
   y desconfía de. ¿Van, o preferís otros?
3. **Los colores de Ashur, Nadin y Rashak** (§4.5): ¿así, o los cambiás?
4. **Desde dónde empezar**: el usuario propuso primero las personalidades,
   después la clase y después las relaciones. Mi propuesta es programar de una
   vez el sistema de §3, que sirve para las tres, y llenar las frases en ese
   orden.
