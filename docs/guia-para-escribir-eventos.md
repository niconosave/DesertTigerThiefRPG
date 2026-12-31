# Guía para escribir eventos

Para diseñadores y para mods. No hace falta saber programar. Cada evento es un
archivo de texto terminado en `.evento`, dentro de `content/base/events/`. El
nombre del archivo va en minúsculas, sin espacios ni acentos:
`la_venta.evento`.

Si algo está mal escrito, el juego no arranca y dice en qué archivo, en qué línea
y qué quisiste decir.

## Un evento entero

```
# La carta

Cuando: termina una acción
Protagonista: Ashur
Papeles:
  mensajero: alguien que está en Zarabad y es navegante
Si: Ashur está en Zarabad

== Una carta sin firma ==
{mensajero} te espera en la puerta con un papel doblado.

mensajero: Me dijeron que se la diera a usted y a nadie más.

* Abrirla delante de él
  > anotar en el mundo: la carta fue leída
  -> Lo que decía
* Quemarla sin leer
  El papel tarda en prender.
  -> Fin

== Lo que decía ==
- Si: Nadin va en el grupo
  Nadin lee por encima de tu hombro y se queda callado.
- Si no:
  La leés dos veces.
-> Fin
```

## Antes de la primera escena

| Línea | Qué dice |
|---|---|
| `# Título` | El nombre del evento. Siempre es la primera línea. |
| `Cuando:` | Una fecha (`el 31 de enero de 2025`), un momento o lo que alguien hace (abajo). Obligatoria. |
| `Protagonista:` | A quién le pasa. Si falta, es el jugador. |
| `Papeles:` | Quién más participa, uno por línea y corridos. |
| `Si:` | Qué tiene que cumplirse. Puede haber varias; se cumplen todas. |
| `Primero: sí` | Va antes que los otros eventos del mismo momento. |
| `Se repite: sí` | Puede ocurrir más de una vez. |
| `Mientras:` | Si el evento espera un tiempo (abajo) y esto deja de cumplirse, se olvida. |

**Momentos:** puede elegir qué hacer · empieza un viaje · empieza un ataque ·
empieza un rescate · empieza un robo · viaja entre dos lugares · llega a destino ·
acampa · termina una acción · termina el turno de los demás · pasa el tiempo (es lo
mismo que el anterior) · alguien queda herido · alguien cae preso · alguien muere.

Con los tres últimos, el protagonista es quien cayó, sea el jugador o no. Si querés
que sea solo para uno, poné su nombre en `Protagonista:`.

**Lo que alguien hace.** El evento se agarra de una acción, la haga el jugador o un NPC:

| `Cuando:` | Ocurre |
|---|---|
| alguien está por viajar a Nuris | Antes de que empiece. |
| alguien viaja a Nuris | Cuando llegó, aunque haya salido semanas antes. |
| alguien no logra viajar a Nuris | Cuando el viaje terminó en otro lado. |

- Sirven `viajar a`, `atacar a`, `rescatar a`, `robar`, `acampar en` y los del asedio, más
  abajo. Por ahora los NPC solo viajan, asedian y cumplen órdenes.
- Cuando viaja una compañía, quien hace la acción es el que la encabeza: la flota de Dahran
  llega a Nuris con `Cuando: Dahran viaja a Nuris`.
- El protagonista es quien hace la acción. En lugar de «alguien» podés poner un nombre, o
  «el jugador». Si nombrás a quien la hace, con `Protagonista:` podés decir que le pasa a otro.
- Si no importa sobre quién o dónde: `alguien roba algo`, `alguien viaja a algún lugar`,
  `alguien rescata a alguien`.
- Sobre quién o dónde fue se llama `el objetivo`: `{objetivo}`, `Si: el objetivo es ladrón`.
- **`> la acción no ocurre`** pone el evento en su lugar. Sirve con «está por», salvo al
  acampar. Puede ir en una sola opción, y la otra deja que la acción siga.
- Si en medio de un viaje un evento cambia el grupo, apresa o mueve al jugador, el viaje se
  corta ahí.

**Papeles y protagonista** se llenan así:
- con un nombre: `Zulema`. Si dos se llaman igual, o si el nombre puede cambiar,
  sirve la clave de su archivo: `principe_perdido`;
- `alguien que está en Nuris y es navegante`, `alguien preso` (solo vivos);
- `quien mató a Kazir`, `quien tiene preso a Tamin`;
- `el padre de Tamin`, `la madre de Ashur`, `el dueño de Cofre de Darun`;
- `un lugar que …`, `un objeto que …`;
- `el primero que haya entre`, y debajo, más corrida, una lista de las anteriores.

Si no hay nadie para un papel, el evento no ocurre. Si hay varios, va el primero.

## Dentro de una escena

| Se escribe | Quiere decir |
|---|---|
| `== Nombre ==` | Empieza una escena. |
| Texto | Narración. Una línea en blanco separa un momento del siguiente. |
| `Nadin: …` | Habla Nadin. Sirve también un papel. |
| `{captor}` | Escribe el nombre de ese papel. |
| `* …` | Una opción, en una sola línea. Lo que pasa va debajo, corrido. |
| `Si: …` debajo de una opción | La opción aparece solo si se cumple. |
| `-> Otra escena`, `-> Fin` | Cómo sigue. |
| `- Si: …`, `- Si no, pero: …`, `- Si no:` | Un camino u otro. Lo de cada uno va corrido. |
| `- Para cada persona que …:` | Lo de abajo le pasa a `esa persona`. También `lugar` y `objeto`. |
| `> …` | Un cambio. |
| `// …` | Una nota para vos; el juego no la lee. |

**Y, o, no.** `Nadin es ladrón o músico`, `Nadin no está herido y va en el
grupo`. Para mezclar «y» con «o» se usa una lista, más corrida que lo que pasa:

```
- Si todas:
    Nadin no está herido
    alguna:
      Nadin es ladrón
      Rashak va en el grupo
  Pasa esto.
```

También hay `Si alguna:` y `Si ninguna:`.

## Cómo se ve: el fondo y el equipo

Son dos indicaciones para la pantalla. No cambian nada del mundo.

**El fondo** tapa el mapa detrás de los personajes: `Fondo: negro`. Va en una línea,
debajo del nombre de la escena o entre dos textos, y dura hasta que cambia la escena.
Sin esa línea se ve el mapa.

| Fondo | Para qué |
|---|---|
| `negro` | Que cada uno se lo imagine. |
| `rojo` | Peligro, sangre. |
| `amanecer`, `atardecer`, `noche` | La hora del día, en un color suave. |
| `mar` | Oscuro, con el mar en una sola fila, como el horizonte. |
| `mar de día` | Una franja celeste sobre el horizonte, alguna nube y el sol arriba. |
| `mar al amanecer`, `mar al atardecer` | El sol en el horizonte; la luz se apaga al alejarse. |
| `mar de noche` | La luna y las estrellas, con su reflejo en el agua. |
| `ninguno` | Vuelve el mapa. |

**El equipo** es lo que llevan puesto los bustos: `Equipo: pesado`. Vale para el grupo
y para cualquiera que hable, menos los presos que no son del grupo. Dura hasta que se
cambie o termine el evento.

| Equipo | Cómo se ven |
|---|---|
| `pesado` | Armadura pesada, casco, escudo y un arma grande. El juego elige, distinto para cada uno. |
| `ligero` | Coraza, escudo chico y un arma corta. |
| `de combate` | Con lo que lleva su clase, listo para pelear. |
| `nada` | Sin nada puesto. |
| `como siempre` | Como si el evento no pidiera nada. |

Para alguien en especial se dice de quién: `Equipo de Nadin: nada`. También se pueden
nombrar las piezas: `Equipo de Nadin: malla, casco abierto y hacha`.

## Dados, tablas y tiempo

**Una tabla.** Los números los ve quien escribe, nunca el jugador. Tienen que estar
todos, del 1 al último.

```
Tabla: dado de 20
  Suma 2 si: el protagonista es curtido
  Resta 3 si: el protagonista está debilitado
  1: -> No despierta
  2 a 10:
    La fiebre no baja.
  11 a 20: -> Cicatriza
```

**Una prueba,** para lo que depende de quién lo intenta: derribar una puerta,
convencer a alguien, nadar en mar abierto. Es la que conviene usar casi siempre,
porque cuesta lo mismo en todos los eventos. La lista, con sus números, está en
[pruebas.txt](../content/base/pruebas.txt) y se puede editar.

```
* Romper el cepo de Nadin.
  Prueba: derribar una puerta
  Sale bien: {quien la hizo} lo arranca de la madera.
  Sale mal -> El agua sube
* Hablar con el contramaestre.
  Prueba: convencer a Dahran
  La hace: Nadin
  Sale bien -> Juntos
  Sale mal -> Separados
```

- Se tira un dado de 20 y se suma lo que diga la lista: ser fuerte, llevar una
  maza, ser amigo del otro.
- La hace el protagonista o el mejor del grupo, según la prueba. Con `La hace:`
  se cambia; también puede ser `el mejor del grupo`.
- Lo que se dice en `Sale bien:` o `Sale mal:` puede seguir en la línea de abajo. Lo que
  va después de una línea en blanco pasa en los dos casos. Lo que va corrido debajo, solo
  en ese.
- Si lo primero que pasa al elegir una opción es una prueba que nadie puede hacer
  (forzar una cerradura sin un cerrajero), la opción no aparece.
- A un preso o a un esclavo no le suma ni le resta lo que llevaba encima.

**Un dado,** para lo que es pura suerte. El riesgo es `seguro`, `parejo`,
`arriesgado` o `desesperado`: sale bien 90, 50, 30 o 10 veces de cada 100. Cada
`Ayuda:` que se cumple lo mejora un paso, y cada `Complica:` lo empeora uno. Las
líneas van una debajo de la otra, sin correr.

```
* Aflojar la soga despacio, cuando todos duerman.
  Dado: parejo
  Ayuda: el protagonista es ladrón
  Complica: el protagonista está herido
  Sale bien -> La soga cede
  Sale mal -> Te oyen
```

**Esperar.** `-> Un año, después de 7 meses` sigue en esa escena cuando pase ese
tiempo. Mientras tanto el juego continúa. Sirven días, semanas, meses y años.

## Un combate

El evento lleva al tablero y sigue según quién gana:

```
Combate: contra Dahran y 8 soldados
Aliados: Idris, Qasim y 6 guardias
Se gana -> La última hora de Miraz
Se pierde -> El muelle perdido
```

- El primero que se nombra es el que manda. Si cae, o si no queda nadie de su lado,
  se gana.
- Se pierde si cae todo el grupo del jugador, si se retira, o si no tiene por dónde
  escapar.
- `Aliados:` es opcional. Al grupo del jugador no hace falta nombrarlo.
- `A muerte: sí` es opcional: enfrente no toman prisioneros. Si se pierde, mueren
  todos los que no llegaron a escapar.
- Solo pelean los que están en ese lugar, vivos, libres y en pie. Si no hay nadie
  contra quien pelear, se gana.
- Los soldados y los guardias no tienen nombre: hasta 10 de cada lado.
- Lo que pasa en el tablero queda en el mundo: heridos, muertos y presos. Pelear acá
  no es un crimen para quien gobierna.
- Si no le pasa al jugador, se define a suerte, sin mostrarse.
- No sirve en un evento que ocurre en medio de un viaje, ni al empezar una acción.

Hay uno entero en
[la defensa de Nuris](../content/base/events/guerra/la_defensa_de_nuris.evento), y uno
a muerte en
[lo que vuelve del agua](../content/base/events/finales/lo_que_vuelve_del_agua.evento).

## Cuando no le pasa al jugador

El evento ocurre igual, sin mostrarse.

- **`Se ve: …`** es lo que ve el jugador si está en el mismo lugar. Va contado
  desde afuera: `Se ve: {protagonista} se pone de pie.`
- **`Elige: captor`**, al empezar la escena, dice quién decide. Si falta, decide el
  protagonista.
- **`Un NPC lo elige:`**, debajo de una opción: `nunca`, `raro`, `a veces` o
  `casi siempre`. Si falta, es `a veces`. `Más: …` y `Menos: …` llevan una condición
  y lo mueven un paso.

## Por qué aparece una opción

Si la opción tiene un `Si:` sobre cómo es el protagonista o sobre quién va en el
grupo, el juego agrega solo «(porque sos ladrón)» o «(Nadin)». `Porque: …` pone otra
razón, y `Porque: nada` no muestra ninguna.

## Lo que se puede preguntar

Con el nombre de una persona, un lugar, un objeto o un papel adelante. Todas
aceptan «no».

- **Cómo es:** `es ladrón`, `está herido`. Cualquier característica de
  `caracteristicas.ron`.
- **Vida y libertad:** `está vivo`, `está muerto`, `está preso`, `está libre`.
- **Quién es:** `es el jugador`, `es Miraz`.
- **Dónde está:** `está en Zarabad`. Sirve con una región o una compañía. También
  `está en un lugar civilizado`, con cualquier característica.
- **Si está viajando:** `está en camino`, `está en camino a Nuris`. Con el jugador, solo
  si va en una compañía que viaja.
- **Las compañías:** `encabeza la Compañía de Dahran`.
- **El grupo:** `va en el grupo` (el del protagonista), `va en el grupo de Ashur`,
  `encabeza un grupo`.
- **Familia:** `es hijo de`, `es padre de`, `es madre de`, `es hermano de`,
  `es hermano de leche de`.
- **Trato:** `es amigo de`, `es enemigo de`, `tiene un pacto con`, `tiene tratos con`, `sirve a`,
  `es guardia de`, `desconfía de`, `ayuda por interés a`, `le teme a`.
- **Cautiverio:** `es prisionero de`, `tiene preso a`, `es esclavo de`,
  `es amo de`, `fue liberado de`, `fue salvado por`, `salvó a`.
- **Muerte y daño:** `mató a`, `fue matado por`, `hirió a`, `fue herido por`,
  `incendió`, `fue incendiado por`. También valen para lugares y cosas incendiadas.
- **Quién queda:** `sigue la historia de`.
- **Lugares y cosas:** `gobierna`, `conoce`, `comercia con`, `es dueño de`,
  `pertenece a`, `lleva a`, `es dueño de un tesoro`.
- **Entre lugares:** `le vende a`, `está conectado con`, `abarca`, `bloquea`,
  `es afluente de`, `es el origen de`.
- **Deseos y deberes:** `desea`, `debe`, `necesita`, `es llamado a`.

Sin nadie adelante:

- `ya pasó La venta`, `todavía no pasó La venta`,
  `pasaron 14 días desde La venta` (días, semanas, meses, años). Vale para escenas de otros archivos; si hay dos con el mismo nombre,
  `Bloque / La venta`.
- `es antes del 3 de marzo de 2025`, `es después del 3 de marzo de 2025`.
- `anotado que mintió`, `sospecha es 3 o más`, `sospecha es 2 o menos`.

También se pregunta por el equipo: «Nadin lleva una maza», «el protagonista lleva
un escudo», «lleva armadura pesada».

## Lo que se puede cambiar

- **Cómo es:** `> Nadin queda herido`, `> Nadin ya no está herido`,
  `> Zarabad deja de ser puerto`.
- **Relaciones:** `> Ashur pasa a ser enemigo de Zahrim`,
  `> Darun ya no gobierna Azraván`, `> Zarabad le vende cerveza a Nuris`.
- **Cautiverio:** `> Nadin queda preso de Zahrim`,
  `> Nadin pasa a ser esclavo de Zahrim`, `> Nadin queda libre`,
  `> Ashur se escapa`, `> Nadin rescata a Ashur`.
- **Muerte y daño:** `> Samir mata a Kazir`, `> Samir hiere a Kazir`,
  `> Miraz incendia Zarabad`. Queda anotado quién fue.
- **Viajar:** `> la Compañía de Dahran viaja a Nuris`, `> Rima viaja a Shahraz`. Sale ese día y va
  lugar por lugar, con lo que tarda; lo que pasa al llegar va en otro evento. Una compañía va
  por mar si hay agua hasta ahí. Si muere quien la lleva, o si a quien viaja lo apresan o lo
  mueven, el viaje se corta donde esté. Si es el jugador, llega en el acto.
- **Mover en el acto:** para acomodar a alguien dentro de una escena, no para cruzar el mapa.
  `> Tamin aparece en Nuris`, `> Nadin aparece junto a Ashur`, `> Zahrim se lleva a Tamin`,
  `> Ashur se lleva Copa de las Dos Mareas`.
- **Grupo:** `> Rashak se suma al grupo de Ashur`, `> Rashak deja el grupo`.
- **Compañías:** `> el grupo de Ashur entra en la Compañía de Dahran`, `sale de`,
  `> Nadin encabeza la Compañía de Dahran`.
- **Conocer un lugar:** `> Ashur conoce Nuris`.
- **Anotar:** `> anotar: mintió`, `> sumar 1 a sospecha`, `> restar 1 a sospecha`,
  `> borrar: mintió`. Se olvida al terminar el evento. Con `en el mundo` dura toda
  la partida: `> anotar en el mundo: mintió`, `> sumar 1 en el mundo a fama`.
- **Reusar:** `> hacer: Otra escena` pasa por esa escena y vuelve.

## Lo que ocurre en el mundo y dura: una guerra, un sitio

Es un **evento en el mundo**: existe aunque el jugador no lo vea. Se crea con el nombre que
le pongas, y desde ahí cualquier evento puede nombrarlo.

- **Empezarlo:** `> la guerra del Mar del Viento empieza`. Si ya está ocurriendo, no hace nada.
- **Terminarlo:** `> la guerra del Mar del Viento termina`, o diciendo cómo:
  `> la guerra del Mar del Viento termina con una tregua`.
- **Preguntar:** «la guerra del Mar del Viento empezó», «sigue», «terminó» o «terminó con una
  tregua». El final tiene que estar escrito igual en algún evento; si no, avisa al cargar.
- **Quién estuvo:** `> Dahran luchó en la guerra del Mar del Viento`. También hay `ocurre en`,
  con un lugar, y `es parte de`, con otro evento en el mundo. Solo se puede si ya empezó: en
  un evento que puede ocurrir antes, preguntalo primero.
- **En un texto:** `{la guerra del Mar del Viento}`.

La crónica anota cuándo empieza y cuándo termina, y tiene su ficha. La lista es corta: solo
para lo que dura. Un ataque o un robo no llevan uno.

## Terminar la partida, o seguir con otro

Lo decide quien escribe:

- `> el jugador gana` termina la partida ganada.
- `> la historia termina` la termina sin ganar.
- `> la historia sigue con Nadin` hace que el jugador pase a ser Nadin. Tiene que
  estar vivo y en el mapa.

El título del evento es el título del final. Lo que falte de la escena se muestra
antes, y después viene el epílogo, que el juego arma solo con lo que pasó: qué fue
de cada uno y quién gobierna cada ciudad.

Si el personaje del jugador muere y ningún evento hace seguir la historia, la
partida termina. Quién puede seguirlo lo dice una relación, en la ficha de esa
persona o en un evento: `> Nadin sigue la historia de Ashur`,
`> Nadin ya no sigue la historia de Ashur`. No se ve en la ficha del juego. El evento que la usa es
[alguien sigue la historia](../content/base/events/finales/alguien_sigue_la_historia.evento),
y no nombra a nadie.

## Probar los caminos

Un evento con muchas ramas se puede jugar miles de veces al azar, para ver a qué
escenas se llega, cuáles casi no salen y cómo queda el mundo:

```
cargo run --release --bin desert-tiger-terminal -- --caminos a_bordo el_banco 2000
```

`a_bordo` es un archivo de [content/caminos](../content/caminos): un evento que solo
deja el mundo listo para empezar. Detrás van los eventos, en orden, por el nombre de su
archivo. Los combates se definen a suerte.

## Un asedio

El que encabeza una compañía asedia la ciudad donde está: `> Dahran asedia Nuris`. Lo hace en
nombre de aquel a quien sirve. Desde ahí avanza solo, cada diez días, con las reglas de
[el asedio](../content/base/events/generales/el_asedio.evento), que se pueden editar.

| `Cuando:` | Ocurre |
|---|---|
| Dahran está por asediar Nuris | Antes de que empiece. |
| Dahran asedia Nuris | Cuando empezó. |
| Dahran sigue asediando Nuris | Cada diez días, cuando hay que decidir. |
| Dahran está por tomar Nuris | La ciudad está por cambiar de manos. |
| Dahran toma Nuris | Cayó o se rindió. |
| Dahran no logra tomar Nuris | Terminó sin tomarla. |

- **Ponerse en su lugar:** `> la acción no ocurre`, en los que dicen «está por» y en «sigue
  asediando». Para llegar antes que las reglas generales, el evento lleva `Primero: sí`.
- **Cómo termina:** `> Nuris cae`, `> Nuris se rinde`, `> Dahran levanta el asedio`. Los cambios
  vienen después, cuando termina el evento.
- **Una ciudad que cambia de manos en el acto,** haya asedio o no:
  `> Nuris cae en manos de Zahrim`. El que gobernaba queda preso si está ahí.
- **Se llama** «el sitio de Nuris», y se le pregunta como a la guerra: «el sitio de Nuris
  sigue», «terminó con la caída de la ciudad», «con la rendición de la ciudad» o «sin tomar la
  ciudad».
- **Cómo está la ciudad:** `Nuris está sitiado`, `hambriento`, `agotado`.

## Una orden

Alguien le encarga algo a quien está a su servicio: su criado, su guardia, su esclavo, y los de
ellos. La orden llega en el acto, aunque estén lejos.

| Se escribe | Qué hace el que la recibe |
|---|---|
| `> Zahrim le ordena a Dahran viajar a Nuris` | Va hasta ahí. |
| `> Zahrim le ordena a Dahran asediar Nuris` | Va, y al llegar empieza el asedio en nombre de Zahrim. Tiene que encabezar una compañía. |
| `> Miraz le ordena a Sira incendiar Zarabad` | Va, y le prende fuego en nombre de Miraz. También tiene que encabezar una compañía. |
| `> Zahrim le ordena a Dahran volver` | Va adonde está Zahrim. Si estaba asediando, el asedio termina. |

- **Una sola por persona:** la nueva reemplaza a la anterior.
- **Si no se puede dar,** no pasa nada: el otro no lo sirve, murió, está preso o no tiene con qué.

| Cuando | En qué momento |
|---|---|
| Dahran recibe una orden de Zahrim | Le llegó y todavía no hizo nada. Con `> la acción no ocurre`, no la cumple. |
| Dahran cumple una orden de Zahrim | Terminó. |
| Dahran no cumple una orden de Zahrim | No quiso, o algo se lo impidió. |

- Un fuego tiene sus momentos: `alguien está por incendiar Zarabad`, que se puede impedir, y
  `alguien incendia Zarabad`.
- Se pregunta con `Dahran tiene una orden` y `Dahran tiene orden de asediar Nuris`.
- En el texto, `{la orden}` dice lo que le mandaron: «Te manda {la orden}.»
- **Si le ordenan algo al jugador,** decide él: lo pregunta el evento general
  [la orden](../content/base/events/generales/la_orden.evento), que se puede editar.
- **Si el jugador tiene a alguien a su servicio,** al acampar aparece «Dar órdenes».

## Un motivo

Es lo que alguien ya quiere hacer, y todavía no hace porque algo lo frena. Funciona como un
resorte con una traba: el motivo está ahí desde el principio, y se suelta solo cuando se cumple
lo que espera.

```
# Zarabad sin barcos

Motivo de: Miraz
Si: la guerra del Mar del Viento sigue
Espera: Dahran está muerto o está preso
Hace: le ordena a Sira asediar Zarabad
Un NPC lo hace: casi siempre

== Nadie cuida Zarabad ==
Te lo cuentan dos veces: Dahran ya no está.

Se ve: Miraz manda llamar a Sira.
-> Fin
```

- **`Motivo de:`** quién lo quiere. Reemplaza a `Cuando:` y a `Protagonista:`. Conviene que sea de
  un puesto y no de una persona: `Motivo de: quien gobierna Nuris`. Si gobierna otro, lo hereda.
- **`Si:`** lo que hace que lo quiera. **`Espera:`** lo que lo frena. Puede haber varias de cada
  una, y se tienen que cumplir todas. Con `Espera alguna:` y una lista debajo, alcanza con una.
  El juego las mira igual; están separadas para que se
  entienda leyendo.
- **`Hace:`** la acción, sin repetir quién: `viaja a Nuris`, `asedia Nuris` o
  `le ordena a Dahran volver`. Para otra cosa, como declarar una guerra, no lleva `Hace:`: los
  cambios van en la escena, y si el jugador tiene que elegir, con opciones. Mientras no pueda hacerla, sigue esperando: si Dahran está muerto,
  Zahrim no le ordena nada.
- **`Un NPC lo hace:`** nunca, raro, a veces o casi siempre, con `Más:` y `Menos:` como en las
  opciones. Sin esto, casi siempre. Si no se anima, lo vuelve a pensar a los diez días.
- **Si es del jugador,** ve el texto de la escena y nada más. Lo que hace lo decide él.
- Se suelta una sola vez, salvo que diga `Se repite: sí`.

## Todavía no se puede

Cuánto dura una escena (`Dura:`) y pedazos de Lua. Están diseñados en [formato de los eventos](./diseno/formato-de-los-eventos.md).
