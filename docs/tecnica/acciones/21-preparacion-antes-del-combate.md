# 21. Preparación antes del combate: el espía, la discusión y el plan del grupo

| Campo | Valor |
|---|---|
| Estado | ~~Aprobado por el usuario (2026-12-28), con las dos decisiones de §8 resueltas~~ Implementado (2026-12-28), probado por el usuario; quedan detalles por pedir |
| Versión | 0.1 |
| Fecha | 2026-12-28 |
| Diseño | [Preparación antes del combate](../../diseno/preparacion-antes-del-combate.md), §1 a §25 |
| Desarrollo | [PLAN-2026-103](../../planes/completados/2026-12-28-103-preparacion-antes-del-combate.md) |
| Desarrolla | La reunión antes del combate ([caminos de infiltración, §12.1](../../diseno/caminos-de-infiltracion.md#121-la-reunión-antes-del-combate); mejoras futuras, «Antes del combate») |
| Cambia | Quién conoce los caminos de infiltración ([contrato 20, §5.3](./20-caminos-de-infiltracion.md#53-quién-conoce-los-caminos-de-infiltración)); el plan inicial del grupo ([contrato 15](./15-generacion-de-escenarios-por-tipo.md), apostar); el equipo de las clases ([contrato 18](./18-equipamiento-de-combate.md)) |

## 1. Para qué es este documento

Antes de mostrar el tablero, el grupo se prepara. Uno sale a espiar el lugar y
vuelve con lo que averiguó. Lo cuenta, los demás comentan según su oficio y su
personalidad, y al final el jugador arma el plan en un globo de pensamiento
sobre su personaje. El equipo elegido pasa de una mesa a los retratos, y empieza
el combate con lo que se decidió.

Este documento junta las reglas que se decidieron en el diseño, vuelta por
vuelta, y dice cómo se hacen en el código. Cuando el diseño y este documento no
coinciden, vale el diseño hasta que el usuario apruebe este documento.

## 2. El orden de la viñeta

1. **Se genera el escenario**, como hoy (`crear_ataque_local`).
2. **El espía reconoce el lugar** (§3). Las tiradas salen de un azar propio,
   para no cambiar el del combate.
3. **Si el espía propone otra hora**, el jugador dice sí o no con un globo. Si
   dice que sí, se vuelve a generar el escenario con la misma semilla y la otra
   hora, y el espía reconoce de nuevo (§7). La segunda vez no hay otra
   propuesta de hora.
4. **El relato.** El espía cuenta lo que averiguó en el orden del diseño (§17.2,
   punto 2). Mientras cuenta:
   - otros comentan, si tienen la clase y la personalidad que pide la frase (§9);
   - sobre el personaje del jugador aparecen pistas en un globo, según lo que
     pide cada dato ([diseño, §17.1](../../diseno/preparacion-antes-del-combate.md#171-la-idea-cada-dato-tira-para-un-lado)).
5. **Mandarse sin plan.** Si hay alguien agresivo, lo propone, y el jugador dice
   sí o no con un globo. Si dice que sí, se salta el paso 6 y todo va por
   defecto.
6. **El globo del plan** (§5). Con Enter, el texto pasa a ser lo que dice el
   personaje del jugador.
7. **Retirarse**, si se eligió: se pide confirmación. Si se confirma, se
   cancela el ataque, el grupo vuelve al mapa como estaba y pasa un día. Si no,
   se vuelve al globo.
8. **El montaje del equipo**: las piezas elegidas dejan la mesa, una por una, y
   aparecen junto a los retratos (§10).
9. **Se aplica lo elegido** (§6), se abre la frontera narrativa «preparación»
   (`encuentro.antes_vineta`, como hoy) y aparece el tablero.

La frontera narrativa va **después** de la viñeta *(agregado mío)*. Si fuera
antes, cambiar la hora volvería a generar el escenario y perdería lo que el
evento hubiera hecho en él.

Los **combates de prueba** (`--combates`) no tienen viñeta, como hoy no tienen
relato.

## 3. El espía

### 3.1. Quién va

Va **uno solo**, elegido solo: el de **más bono** para el lugar. Entre iguales,
el primero del grupo (el jugador va primero). Puede ser el personaje del
jugador.

| Quién | Bono |
|---|---|
| El que conoce el lugar (§3.4): el ladrón en un lugar civilizado; el hostigador o el bandido en el campo | +7 |
| Otro oficio con bono: el ladrón en el campo; el hostigador o el bandido en un lugar civilizado | +3 |
| El explorador (característica), además del oficio | +2 |
| Los demás | 0 |

Los números son una propuesta mía y se ajustan jugando; en el juego se dicen con
palabras. Están elegidos para que, si en el grupo hay alguien que conoce el
lugar, sea él el espía: el mejor de los otros llega a +5.

**Campo o ciudad** sale de la característica `civilizado` del lugar.

### 3.2. El chequeo

Cada dato es **un chequeo**: d20 más el bono, contra **16**. Si sale bien, el
dato se descubre como si el grupo lo hubiera visto. Si sale mal, no se averigua
nada de ese dato.

**El chequeo solo adelanta** (diseño, §24.1). Decide si el grupo **empieza**
sabiendo algo, no si puede saberlo alguna vez. En el combate todo sigue como
hoy, sin tirar.

### 3.3. Qué averigua

**En un lugar civilizado:**

| Dato | Quién lo intenta | Cuántas tiradas | Qué se descubre |
|---|---|---|---|
| Las formas de entrar | cualquiera | una por camino de aventurero | El espacio donde empieza el camino |
| Las entradas especiales | solo quien conoce el lugar (§3.4) | una por camino especial | El espacio donde empieza y el camino (§4) |
| Los guardias: cuántos y cómo están armados | cualquiera | una | Los guardias apostados en los espacios conocidos después de las dos filas de arriba |
| Por dónde hacen la ronda | cualquiera | una | Lo que vigilan esos guardias en una vuelta de su ronda |
| Las puertas con llave | solo el ladrón | una por puerta de los caminos conocidos | Si tiene la llave echada |
| Una hora mejor | el espía | una | Propone otra hora (§7) |

**En el campo:**

| Dato | Quién lo intenta | Cuántas tiradas | Qué se descubre |
|---|---|---|---|
| Por dónde se entra sin pasar por la puerta | cualquiera | una por camino de aventurero | El espacio donde empieza el camino |
| Las entradas especiales | solo quien conoce el lugar | una por camino especial | El espacio donde empieza y el camino |
| Dónde está el jefe o lo que buscan | cualquiera | una | El espacio del objetivo |
| Dónde miran los vigías | cualquiera | una | Los guardias fijos de afuera del recinto y hacia dónde miran |
| Cómo meter al grupo sin que lo vean | cualquiera | una, con el dado guardado | Empezar sin alarma, y su requisito (§3.5) |
| Una hora mejor | el espía | una | Propone otra hora |

Se tira en el orden de las filas: primero lo que suma lugares y después lo que
se ve desde ellos.

### 3.4. Las entradas especiales, según el lugar

Lo que el contrato 20 llamaba «caminos para ojos de ladrón» pasan a ser **las
entradas especiales** de cada lugar (diseño, §24.4). Quién las conoce depende
del lugar:

| Lugares | Quién conoce sus entradas especiales |
|---|---|
| Civilizados (palacio, gran puerto…) | Ladrón |
| Del campo (campamento, fuerte…) | Hostigador y bandido |

Las cuatro que hay hoy: la alcantarilla del palacio y la del gran puerto (del
ladrón); la poterna del fuerte y «por detrás del corral» del campamento (pasan
al hostigador y al bandido).

### 3.5. Empezar sin alarma y el requisito

- **En un lugar civilizado, siempre** se empieza sin alarma. No se tira.
- **En el campo**, se empieza con la alarma dada, salvo que el espía pase el
  chequeo de meter al grupo. A ese chequeo le restan:
  - **el tamaño del grupo**: −1 por cada integrante además del espía;
  - **la armadura más ruidosa del grupo**: pesada −4, ligera −1, ninguna 0.

**El requisito** (diseño, §21.1). El número que salió en el dado se guarda. Con
ese número se pregunta si alcanza con cada armadura:

- si alcanza con armadura pesada, no hay requisito;
- si alcanza solo con ligera, o solo sin armadura, ese es el requisito;
- si no alcanza ni sin armadura, el espía no pasó.

Al aplicar lo elegido (§6), si la armadura del grupo es más pesada que el
requisito, se empieza con la alarma dada. En el globo eso no puede pasar (§5),
pero sí al mandarse sin plan.

## 4. Lo que sabe el grupo

Hoy (`conocimiento.rs`) un camino se conoce si está descubierto el espacio
donde empieza y, si es de ladrón, si hay un ladrón en el grupo. Cambia así:

- **Lo que el espía vio de lejos** se suma a los espacios descubiertos, pero se
  marca como **de oídas**. Cuando el grupo ve ese espacio por sí mismo
  (`asomarse`), deja de ser de oídas.
- **Una entrada especial se conoce** si en el grupo hay quien conoce las de ese
  lugar, y además:
  - el espacio donde empieza está descubierto y no es de oídas (como hoy); o
  - el espía la **adelantó** con su chequeo.
- Si el espía no conoce el lugar, el grupo sabe dónde quedan los espacios que
  vio, pero sus entradas especiales las ve el que las conoce cuando el grupo
  llega a verlas. Así, el grupo nunca pierde nada de lo que hoy sabe en el
  combate.
- Los guardias que vio el espía quedan en la memoria de la vigilancia, como si
  el grupo los hubiera visto. Sus rondas quedan como lo que vigilarían en una
  vuelta, calculado con la simulación que ya usa el respaldo de los planes
  sigilosos.
- Las puertas con llave que vio el ladrón quedan en la memoria de los
  elementos, con su cerradura, como si el grupo las hubiera visto.

## 5. Las opciones y el globo del plan

### 5.1. El camino básico y lo que se propone

Regla del usuario (diseño, §25.2): el camino básico no se elige; lo distinto
necesita que alguien lo proponga. El personaje del jugador cuenta como alguien.

| Opción | Cuándo aparece |
|---|---|
| **El camino básico** | Siempre, sin elegirlo. Sin alarma si el espía pasó (en un lugar civilizado, siempre); con la alarma dada si no |
| **Ir escondido** | Si el espía pasó, y hay alguien cauto o alguien que conoce las entradas especiales del lugar. Es «como ladrón» si vinieron a llevarse algo o a alguien, y «como asesino» si vinieron a matar |
| **Mandarse sin plan** | Si hay alguien agresivo. Se pregunta antes del globo |
| **Retirarse** | Siempre |

Ver la decisión abierta de §8: qué pasa hoy con el grupo que va escondido solo.

### 5.2. Las partes del globo

| Parte | Opciones | Cuándo aparece |
|---|---|---|
| **Cómo** | el camino básico, ir escondido si se ofrece, ir a la carga si se ofrece (§15.4), retirarse | Siempre |
| **Por dónde** | los caminos conocidos | Si van escondidos y conocen más de uno |
| **Armadura** | como siempre, pesada, ligera, ninguna | Si alguien del grupo puede cambiar algo. ~~Con requisito, solo las que lo cumplen~~ Todas (§15.3) |
| **Armas** | como siempre, livianas, grandes | Si alguien del grupo puede cambiar algo |
| **Mazas o hachas** | las de siempre, mazas, hachas | Si alguien del grupo tiene alguna entre sus opcionales |

Arriba y abajo pasan de una parte a otra, y la elegida se ve en negrita.
Izquierda y derecha cambian la opción. Una parte que deja de tener sentido sale
del texto, y vuelve si cambia lo que la pedía.

**El texto** se arma con un pedazo por opción y un texto que une las partes,
que puede aludir a lo que contó el espía («ligeros, porque vamos a trepar el
muro»). Los pedazos van en el contenido (§9).

## 6. Aplicar lo elegido

En este orden, sobre el encuentro ya generado:

1. **El equipo** de cada integrante, según las reglas de §6.1.
2. **La alarma**: ~~con la alarma dada si el espía falló, o si la armadura no
   cumple el requisito (§3.5)~~ la decide el vigía (§15.2). Es lo que ya hace
   `abrir_combate`.
3. **El plan del grupo**: `Asaltar` para el camino básico; `Infiltrarse` o
   `Emboscar` para ir escondido, según el propósito, como hoy decide `apostar`.
4. **El camino elegido**, si van escondidos: va primero en `elegir_camino`
   mientras no se descarte.
5. **Lo que averiguó el espía** queda en el conocimiento del grupo desde el
   reconocimiento (§4), así que acá no hay nada más que hacer.

### 6.1. El equipo

Cada clase se acomoda con **lo suyo**: lo que lleva por defecto y lo opcional
de su clase. Nadie le presta nada a nadie.

**El equipo de cada clase** (diseño, §25.1 y respuesta del 2026-12-28):

| Clase | Por defecto | Opcional |
|---|---|---|
| Caballero | espada, escudo mediano, casco abierto, gambesón y malla | lanza, maza, hacha, casco cerrado, malla, coraza |
| Guerrero ligero | lanza y espada, escudo mediano, casco abierto, coraza | hacha |
| Guerrero pesado | lanza y maza, escudo grande, casco abierto, coraza | hacha, escudo mediano |
| Guardia de ciudad | espada, escudo chico, casco abierto, coraza | escudo grande, lanza, maza |
| Ladrón | espada, escudo chico | maza, escudo mediano |
| Hostigador (nueva) | espada, escudo chico, coraza | lanza |
| Bandido (nueva) | espada, escudo chico, coraza | hacha |
| Persona | espada | nada |

El guerrero pesado ya lleva la maza por defecto, así que la maza no figura
entre sus opcionales.

**Las categorías** (diseño, §21.7, §22.2 y §22.3):

- **Armadura.** La coraza es la única ligera; la malla, el gambesón y malla, y
  el gambesón y escamas son pesadas. Los cascos no cuentan.
- **Armas grandes**: la lanza y los escudos mediano y grande. La razón es el
  tamaño: se llevan en la mano todo el tiempo.
- **Mazas o hachas.**

**Cómo se acomoda cada clase** *(agregado mío)*:

| Opción | Qué hace |
|---|---|
| Armadura pesada | La que lleva, si es pesada; si no, la primera pesada de sus opcionales; si no tiene ninguna, la que lleva. Ver §8 sobre el casco cerrado |
| Armadura ligera | La coraza, si la lleva o la tiene entre sus opcionales; si no, sin armadura |
| Sin armadura | Sin armadura |
| Armas livianas | Deja la lanza y el escudo mediano o grande. Si tiene escudo chico entre sus opciones, lo toma. Sin la lanza, la secundaria pasa a principal |
| Armas grandes | Toma la lanza y el escudo más grande de sus opciones, si los tiene |
| Mazas, o hachas | Toma la que se eligió, si la tiene entre sus opcionales. Va de secundaria si está libre; si no, reemplaza a la espada; si no lleva espada, a la secundaria |
| Como siempre | Lo que lleva por defecto |

Se aplican en el orden de la tabla. La lanza nunca va de secundaria, como hoy:
si toma la lanza, va de principal.

## 7. La hora

- **El dato «una hora mejor»**: si el ataque no es de noche y el espía pasa el
  chequeo, propone volver de noche, cuando duerme casi todo el mundo *(agregado
  mío)*. A esa hora también se echan las llaves; si el espía es ladrón, puede
  verlo.
- **Si el jugador acepta**, se vuelve a generar el escenario con la misma
  semilla del lugar, el mismo azar y la otra hora. No se mueve el reloj del
  mundo, como hoy la hora del ataque tampoco lo mueve.
- **El lugar sale igual** (diseño, §12.4). Lo que puede cambiar hoy es dónde se
  pone la gente, porque a otra hora hay menos y el azar que sobra cae distinto.
  Se arregla con **un azar aparte para cada uno**, como ya se hizo con los
  adornos.
- **El segundo reconocimiento** conserva lo que no depende de la hora: las
  formas de entrar y las entradas especiales, con el resultado que tuvieron. Se
  tira de nuevo lo que cambia con la hora: los guardias, las rondas, las puertas
  con llave, dónde está el objetivo y meter al grupo.

## 8. Decisiones abiertas

1. **El grupo que hoy va escondido solo.** Hoy, al generar, el plan pasa a
   `Infiltrarse` o `Emboscar` sin que nadie lo proponga, si alguno de los de
   adentro desconfía del grupo o si lo que buscan está en lo privado (así pasa
   en el robo del palacio). Con la regla de §5.1, eso deja de pasar solo: si
   nadie propone ir escondido, el grupo toma el camino básico. En un lugar
   civilizado, el camino básico empieza sin alarma, pero no es ir escondido:
   el grupo **entra a la vista**, y los guardias dan la alarma cuando lo ven.
   **Aprobado** (2026-12-28): deja de pasar solo. Con alguien cauto en el grupo
   (o quien conoce las entradas especiales), en la ciudad alcanza: el chequeo
   siempre sale bien y alguien lo propone. ~~Propuesta:~~ que deje de pasar solo, como dice la regla. Coincide con la
   regla 24 de caminos de infiltración: un grupo de guerreros no busca
   infiltrarse, se acerca y se manda.
2. **El casco cerrado del caballero.** Ninguna parte del globo elige cascos,
   porque no molestan. **Propuesta:** «armadura pesada» también toma el casco
   cerrado, si lo tiene entre sus opcionales. **Aprobado** (2026-12-28).

## 9. Las frases

Van en un archivo de contenido nuevo, `content/base/preparacion.ron`, para que
se puedan cambiar sin tocar el código. Cada frase tiene:

| Campo | Qué es |
|---|---|
| `momento` | Cuándo se dice: un dato del relato (con éxito o sin éxito), un comentario, una pista, la propuesta de la hora, la de mandarse sin plan, cada pedazo del globo |
| `quien` | El espía, el líder u otro del grupo |
| `clase` | Opcional: la clase que tiene que tener quien la dice |
| `personalidad` | Opcional: la personalidad que tiene que tener |
| `texto` | Con huecos como `{quien}`, `{camino}`, `{lugar}` |

Entre las que se pueden decir, se elige una al azar con el azar propio de la
viñeta. **Los comentarios** piden clase y personalidad, para que salgan pocas
veces. Las frases del relato y del globo no piden personalidad. La primera
tanda la escribo yo y el usuario la corrige.

## 10. Lo que se ve

- **El fondo** es el mapa con los retratos del grupo, como en los eventos.
- **Los parlamentos** ~~usan la banda de diálogo de los eventos~~ van como
  subtítulos (§10.1), con el foco en quien habla ([componente 28](../componentes/28-dialogos-eventos-narrativos.md#presentación-en-la-terminal)).
- **El globo de pensamiento** sale del retrato del personaje del jugador. Lo
  dibuja el código. Sirve para las pistas, para los sí o no y para el plan.
- **La mesa** la dibuja el código, en el medio, con la pila del equipo por
  defecto y opcional de todas las clases del grupo.
- **Los dibujos del equipo** van en archivos de arte ASCII del editor
  (`content/base/equipo/*.ascii.ron`), como los adornos, para que el usuario
  los pueda cambiar. Hago una primera versión.
- **Los cascos** tienen dos dibujos: para la cabeza de un tigre y para la de un
  hombre (`hombreTigre`).
- **El montaje**: al confirmar, cada pieza deja la mesa y aparece en la columna
  de su dueño, junto al retrato, como el escudo y la lanza en el tablero. Ponerla
  sobre el dibujo del retrato (el casco en la cabeza) queda para después: cada
  retrato es distinto.

### 10.1. Los diálogos como subtítulos

Pedido del usuario (2026-12-28): en vez de la caja negra con el texto adentro,
el diálogo aparece **como los subtítulos de una película**: flotando sobre la
imagen, en la parte de abajo de la pantalla, sin caja. Vale para todos los
diálogos (los eventos y esta viñeta). No es complicado: es cambiar cómo se
dibuja la banda de diálogo del componente 28 (sin fondo, texto centrado con
borde oscuro para que se lea sobre cualquier dibujo), sin tocar cómo avanza.

## 11. Inventario del código

En el orden de la viñeta: contenido, datos, reconocimiento, conocimiento,
opciones, aplicación, hora, sesión, pantalla y registros.

| Pieza | Dónde | Qué pasa |
|---|---|---|
| Clases | `content/base/clases.ron`, `desert-tiger-app/src/clases.rs`, `encuentros/equipo.rs` (`ClasePersonaje`, `ClasesPersonaje`) | **Cambian:** cada clase suma su lista de opcionales; el caballero deja la lanza por defecto; se suman el hostigador y el bandido. `ladron: "ladron"` se reemplaza por la tabla de quién conoce las entradas especiales (§3.4) |
| Características | `content/base/caracteristicas.ron` | **Cambian:** se suman agresivo, cauto, ordenado y explorador. Cauto reemplaza a astuto y calculador; ordenado, a severo y riguroso; explorador, a montaraz y rastreador. Orgulloso queda |
| Actores | `content/base/actors/*.ron` | **Cambian:** las personalidades nuevas (§12) y la clase bandido para la banda de Kazir |
| Viajar | `acciones/viajar/propuestas.rs` | **Cambia:** las rutas de montaña piden explorador en vez de montaraz. «Explorador» ya figuraba ahí sin existir en el contenido |
| Fichas | `encuentros/mod.rs` (`Ficha`), `generacion/colocacion.rs` | **Cambian:** la ficha sabe su personalidad (un conjunto chico, de copia barata) y si es exploradora |
| El lugar | `encuentros/mod.rs` (`Encuentro`), `generacion/mod.rs` | **Cambia:** el encuentro guarda si el lugar es civilizado |
| Ojos | `encuentros/notas.rs` (`Ojos`) | **Cambia:** `Ladron` pasa a `Especial` |
| Las recetas | `generacion/recetas/palacio.rs`, `gran_puerto.rs`, `fuerte.rs`, `campamento.rs` | **Cambian** solo de nombre: lo que era `Ojos::Ladron` es `Ojos::Especial`. Quién lo ve sale de la tabla |
| Ladrón en el grupo | `encuentros/conocimiento.rs` (`calcular_ladron_en_el_grupo`, `ladron_en_el_grupo`) | **Cambia:** pasa a «hay quien conoce las entradas especiales de este lugar» |
| Lo que sabe el grupo | `encuentros/conocimiento.rs` (`caminos_conocidos`, `asomarse`) | **Cambia:** los espacios de oídas y los caminos adelantados (§4) |
| Memoria de la vigilancia | `encuentros/memoria_vigilancia.rs` (`anotar`), `vigilancia.rs` (`simular_vigilancia`) | **Queda;** el reconocimiento la usa para anotar lo que vio el espía |
| El reconocimiento | `encuentros/preparacion/reconocimiento.rs` | **Nuevo** (§3) |
| Las opciones | `encuentros/preparacion/opciones.rs` | **Nuevo** (§5) |
| Aplicar lo elegido | `encuentros/preparacion/aplicar.rs` | **Nuevo** (§6) |
| El plan inicial | `encuentros/vigilancia.rs` (`apostar`, el cambio de `Asaltar` a `Infiltrarse` o `Emboscar`) | **Cambia** según la decisión de §8.1: el cambio sale de `apostar` y lo hace la aplicación de lo elegido |
| La alarma al empezar | `encuentros/vigilancia.rs` (`abrir_combate`) | **Queda;** se usa al aplicar lo elegido |
| Elegir el camino | `direccion/planes/infiltrarse.rs` (`elegir_camino`) | **Cambia:** el camino que eligió el jugador va primero, mientras no se descarte |
| El equipo | `encuentros/equipo.rs` (`Equipo`) | **Queda;** las reglas de §6.1 lo arman con lo de cada clase |
| La hora | `generacion/participantes.rs`, `generacion/mod.rs` | **Cambia:** un azar aparte para ubicar a cada uno (§7) |
| El ataque | `desert-tiger-app/src/sesion/ataque.rs` (`crear_ataque_local`, `AtaqueActivo`, `publicar_frontera_encuentro`) | **Cambia:** después de generar viene la viñeta; la frontera «preparación» se abre al terminarla |
| La sesión | `desert-tiger-app/src/sesion.rs` (`VistaSesion`, `IntencionFrontend`) | **Cambian:** una vista nueva para la viñeta y las intenciones para avanzar, mover el globo y confirmar |
| La viñeta | `desert-tiger-app/src/sesion/preparacion.rs` | **Nuevo:** el relato, los comentarios, las pistas, los globos y el montaje, como una lista de momentos |
| Las frases | `content/base/preparacion.ron` y su lector | **Nuevos** (§9) |
| Retirarse | `desert-tiger-app/src/sesion/ataque.rs` (`concluir_accion`) | **Cambia:** cerrar el ataque sin consecuencias y confirmar un día, por el mismo camino del cierre |
| Combates de prueba | `desert-tiger-app/src/sesion/ataque.rs` (`serie`) | **Quedan** sin viñeta |
| La pantalla | `desert-tiger-terminal/src/preparacion.rs`, usando `interfaz.rs` (retratos, banda de diálogo) | **Nuevo:** la mesa, el globo y el montaje. `interfaz.rs` ya es muy largo: lo nuevo va en un módulo propio |
| Dibujos del equipo | `content/base/equipo/*.ascii.ron`, leídos como los adornos (`desert-tiger-app/src/adornos.rs`) | **Nuevos** |
| Registros | `encuentro-*.log` (`sesion/registro_combate.rs`) | **Cambian:** la cabecera suma la preparación: el espía, cada tirada (dado, bono, dificultad, resultado), el requisito y lo elegido |

## 12. Contenido que cambia

**Personalidades** (el usuario me dejó asignarlas; diseño, §23.2 y §24.3):

| Actor | Antes | Después |
|---|---|---|
| Ashur, el príncipe (jugador) | — | ordenado |
| Nadin, el sirviente | — | ~~cauto~~ agresivo |
| Rashak, el pirata ladrón | — | ~~agresivo~~ cauto (es ladrón) |
| Samir | — | agresivo |
| Kazir | astuto | cauto |
| Hazek («prefiere intimidar antes de arriesgarse») | — | cauto, y clase bandido |
| Nazur, Sufan | — | clase bandido |
| Zahrim, Miraz | orgulloso, calculador | orgulloso, cauto |
| Neshra, Sahmun | calculador / astuto | cauto |
| Dahran | severo | ordenado |
| Zulema | riguroso | ordenado |
| Gorun | — | agresivo |
| El cazador | rastreador | explorador, cauto |

**El hostigador** no lo tiene nadie todavía. Para probar el espía en el campo,
el usuario elige a quién dárselo; sin él, espía el de más bono.

## 13. Pruebas

Solo las críticas:

1. **El reconocimiento**: con la misma semilla sale lo mismo; si en el grupo
   hay quien conoce el lugar, él es el espía.
2. **El requisito**: con un mismo dado, alcanza o no con cada armadura.
3. **Las entradas especiales**: el ladrón conoce las del palacio y no las del
   campamento; el hostigador, al revés. Lo de oídas no se conoce hasta verlo.
4. **Aplicar**: en el campo, con la alarma dada si el espía falló; en un lugar
   civilizado, sin alarma. Lo escondido, con el plan que corresponde.
5. **El equipo**: cada opción en el caballero y en el ladrón, en una sola tabla.
6. **La hora**: con otra hora, el mismo plano y la misma gente en su lugar.
7. **La sesión**: generar, relato, globo, confirmar y tablero; retirarse vuelve
   al mapa con un día más.

La viñeta corre una sola vez antes del combate, así que no cambia el tiempo de
los pulsos. Se mide igual al terminar, contra la base de hoy.

## 14. Fuera de alcance

- Los otros roles (diseño, §13.2), elegir la entrada de un asalto y los
  monstruos.
- Dejar el equipo en el piso para trepar, y las reglas de que con lanza no se
  trepa, con armadura no se nada y la armadura hace ruido en el combate.
- Ir sin armas a propósito: es válido, pero ninguna parte del globo lo ofrece
  todavía.
- Las armas a distancia.
- Las ilustraciones sobre el mapa mientras se cuenta.
- El casco sobre la cabeza del retrato (§10).
- El protector y las demás personalidades (mejoras futuras).
- Los planes cuando el jugador va en el grupo de otro.

## 15. Quién propone, el espía y el vigía (2026-12-29)

Del [diseño, §27](../../diseno/preparacion-antes-del-combate.md#27-quién-propone-el-espía-y-el-vigía-2026-12-29).
Aprobado por el usuario para programar sin plan de trabajo aparte. Cambia
§3.5, §5 y §6 donde dice abajo.

### 15.1. La idea de espiar

- El espía va **solo si a alguien se le ocurre**: alguien del grupo cauto o que
  conoce el lugar (§3.4). Puede ser el personaje del jugador.
- El que va sigue siendo **el de más bono** (§3.1), aunque no sea el que tuvo
  la idea.
- Sin la idea, no hay reconocimiento: ni relato ni requisito.

### 15.2. El vigía

Al aplicar lo elegido (§6, paso 2), en vez de «con la alarma si el espía
falló»:

1. **La carga** da la alarma siempre.
2. **En un lugar civilizado** nadie vigila: el chequeo falla solo (diseño,
   §27.9).
3. **Con el bono del espía** (pasó el chequeo de meter al grupo y la armadura
   cumple el requisito), el vigía falla solo.
4. **Si no**, tira el mejor vigía del bando atacado: d20 más su bono, contra 16
   (§3.2). Si sale bien, los vieron venir y se empieza con la alarma.

| A favor del vigía | Bono |
|---|---|
| Hay vigías (siempre, en el campo) | +4 |
| Su clase vigila bien: bandido, hostigador, guerrero ligero, guerrero pesado, cazador | +3 |
| Cada integrante del grupo además del primero | +1 |
| La armadura más ruidosa del grupo: pesada, ligera, ninguna | +4, +1, 0 |
| De noche | −4 |

Las mismas cuentas que el espía (§3.5), al revés. Con un grupo de cuatro con
coraza, un vigía sin oficio los ve 13 de cada 20 veces; uno con oficio, 16.
Vigila cualquiera del bando atacado que pueda actuar, sin importar de qué bando
es el jugador. Las clases que vigilan bien van en `clases.ron`, en `vigias`.

### 15.3. La armadura en el globo

Con el vigía, ir más cargado que el requisito ya no es la alarma segura: se
pierde el bono del espía. El globo **ofrece todas las armaduras**; ~~con
requisito, solo las que lo cumplen~~ (§5.2). La pista «si vamos muy cargados,
nos van a ver» queda.

### 15.4. La carga

- Una opción más de **Cómo** en el globo: **ir a la carga**. Aparece si en el
  grupo hay alguien con honor: hoy el caballero, el guerrero ligero y el
  guerrero pesado (`clases.ron`, `honor`).
- Da la alarma siempre; el plan del grupo queda como el camino básico.
- **La frase** (`carga`, `quien: "honor"`): la dice alguien del grupo con honor
  que no es el jugador, al terminar el relato (o después del planteo, sin
  espía). Si el único con honor es el personaje del jugador, nadie la dice y la
  opción aparece igual.

### 15.5. La escena

- **Con espía**, el líder abre con el espía ya de vuelta (`espiaVolvio`):
  «{espia}, volviste. ¿Qué viste?». Reemplaza a `espiaVa`.
- **Sin espía**, el planteo y el globo. `aCiegas` se borra.
- **La noche**: después de proponerla (`hora`), el espía avisa que va a tener
  que mirar de nuevo (`hora.aviso`).
- **La transición**: si el líder elige la noche, un momento nuevo,
  `Anochece`. La terminal oscurece la pantalla y la vuelve a aclarar en tres
  segundos; con Enter se sigue.
- Los comentarios entre oficios (diseño, §27.7) quedan para después: el
  usuario tiene ideas.
