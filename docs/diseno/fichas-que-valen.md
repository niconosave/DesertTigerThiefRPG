# Fichas que valen

Estado: **implementado** (2026-12-30), con los cambios de §7 y los detalles de §8. Es la etapa 1 de
[eventos para un mundo que anda solo](./eventos-para-un-mundo-que-anda-solo.md),
§4. Lo marcado *(agregado mío)* es propuesta del asistente.

## 1. Qué pide la etapa

Del documento de eventos, §4 y §8.3:
- **grupos para todos:** cada personaje puede hacer su propio grupo, y un
  personaje puede unirse a otro. Es lógica interna, no una relación, aunque puede
  ir junto con una;
- **el prisionero queda retenido de verdad;**
- **que un evento pueda dar y quitar objetos y relaciones.**

Todo bajo la primera regla de los eventos: **lo que dice un texto tiene que estar
respaldado por algo del mundo.**

## 2. Lo que hay hoy

Inventario de todo lo que decide sobre estos temas.

### 2.1. El grupo

- **Hay un solo grupo en el mundo:** los compañeros del jugador. El diseño
  general lo define así (§3, «Grupo»). El jugador no es integrante: lo encabeza
  siempre.
- **Sumarse:** el compañero tiene que estar vivo y en el mismo lugar que el
  jugador.
- **Separarse:** el compañero queda en un lugar.
- **Viajar:**
  - el jugador lleva a todo el grupo;
  - un integrante no puede viajar solo;
  - un NPC viaja siempre solo: no hay con quién llevarlo.
- **Los colectivos son otra cosa** (la compañía de Dahran): tienen líder y
  lugar, y el grupo del jugador entra y sale entero. Mientras está adentro, el
  jugador solo puede acampar y esperar órdenes.
- El código lee el grupo en unos cincuenta lugares, la mitad en el ataque.

### 2.2. La captura

**Al terminar un combate**, para cada aliado capturado se busca a alguien con
nombre y vivo que se lo quede, en este orden:
1. el que lo capturó;
2. si fue un guardia de la ciudad, el gobernante;
3. el jefe de los defensores;
4. cualquier enemigo con nombre que siga vivo.

- **Si lo encuentra**, el capturado queda prisionero de esa persona, en el lugar
  del combate. Los compañeros capturados se separan del grupo y quedan ahí.
- **Si no lo encuentra, no se guarda nada.** Pero el texto del final igual dice
  «Fulano queda cautivo». **Es el error que vio el usuario:** el texto anuncia
  algo que el mundo no tiene.

**Corrección a lo que dije antes:** cuando la captura se guarda, sí retiene. El
jugador prisionero solo puede acampar, y una prueba lo verifica.

**Pero nadie lo saca:**
- acampar no libera;
- ningún NPC rescata;
- no hay forma de escaparse.

Un jugador prisionero queda trabado para siempre.

**«Prisionero» existe dos veces:**
- la relación «prisionero de»;
- la característica «prisionero».

No andan juntas:
- Farid tiene las dos;
- Tamin, solo la relación;
- la captura pone solo la relación;
- el rescate quita las dos.

Con «esclavo» pasa lo mismo.

### 2.3. Lo que un evento puede cambiar hoy

| Sobre | Puede | No puede |
|---|---|---|
| Personas | Dar y quitar características. Trasladar a un NPC. Sumar y separar del grupo del jugador. Esclavizar. Hacer que conozca un lugar. Entrar y salir de colectivos. | Apresar ni liberar: eso solo lo hace el combate. |
| Objetos | **Moverlos:** que los lleve alguien, o dejarlos guardados en un lugar. *(Corrección: antes dije que no se podía dar un objeto. Sí se puede.)* | Cambiar el dueño. Darles o quitarles características. |
| Lugares | Nada. | Darles o quitarles características: una ciudad no puede quedar «incendiada». |
| Relaciones | Solo las de esclavizar y conocer un lugar. | Crear o quitar cualquier otra: gobierna, pertenece a, desea, debe, tiene tratos con, enemigo de… |

El que gobierna se lee en vivo cuando se arma un ataque. Si un evento pudiera
cambiar quién gobierna Zarabad, el palacio ya tendría otro dueño.

## 3. Propuesta *(agregado mío)*

### 3.1. Grupos para todos

- **Cada personaje puede encabezar un grupo**, y cada personaje está a lo sumo en
  un grupo.
- **Unirse:** el que se suma tiene que estar vivo, libre y en el mismo lugar que
  el que encabeza.
- **Viajar:** el que encabeza lleva a su grupo, sea el jugador o un NPC. Un
  integrante no viaja solo.
- **El grupo del jugador es el grupo que encabeza su personaje.** Todo lo que
  hoy dice «el grupo» pasa a decir «el grupo del jugador», y funciona igual que
  ahora.
- **Si el que encabeza muere o cae preso, el grupo se deshace:** cada uno queda
  donde está. Es un placeholder.
- **El jugador puede ir en el grupo de un NPC** (decisión del usuario, §7). Si
  juega como Nadin, va en el grupo de Ashur. Funciona como el colectivo: el
  jugador solo puede acampar y, desde ahí, esperar órdenes; el tiempo pasa hasta
  que el que encabeza se mueve.
- **Una relación puede acompañar al grupo** (sirviente de, guardia de, tiene
  tratos con), pero no es el grupo. Unirse no crea ninguna relación sola; si
  hace falta, el evento la agrega.
- **Los colectivos quedan como están.**

### 3.2. El prisionero, de verdad

- **Una sola verdad: la relación.** «Prisionero de» y «esclavo de» son lo que
  vale. Las características «prisionero» y «esclavo» desaparecen. Donde haga
  falta mostrarlas, se leen de la relación. Farid pierde la característica y
  conserva la relación.
- ~~**Sin captor no hay cautivo.** Si no queda nadie con nombre vivo, el texto
  dice lo que pasa de verdad: «Fulano queda tendido en el lugar; nadie se lo
  lleva». Queda herido donde cayó, libre.~~ **Sin captor, muere** (decisión del
  usuario, §7): si no queda nadie con nombre vivo que se lo lleve, el capturado
  se da por muerto. Una solución mejor, más adelante.
- **Retenido**, sea jugador o NPC:
  - no viaja;
  - no se suma a un grupo;
  - no lo traslada un evento, salvo que lo libere o lo cambie de captor.

  Para el jugador, ya es así: solo puede acampar.
- **Las salidas.** Hoy la única es que lo rescaten en un combate. Propuesta:
  - **en esta etapa**, los efectos «apresar» y «liberar» para los eventos;
  - **en la etapa 2**, el primer bloque que se escribe es el del cautiverio:
    escaparse con un dado, pagar el rescate con un tesoro, que lo vendan (como
    a Ashur en la apertura), que lo rescaten.

  Mientras tanto, el jugador prisionero sigue trabado como hoy: lo resuelve una
  parte que todavía falta, y no conviene emparcharlo antes.

### 3.3. Efectos para cambiar las fichas

| Efecto | Hoy | Propuesta |
|---|---|---|
| Dar o quitar una característica | Solo a personas. | **Cambia:** también a lugares y objetos. «Zarabad, incendiada». |
| Dar un objeto a alguien, o dejarlo en un lugar | Existe. | **Queda.** |
| Cambiar el dueño de un objeto | No existe. | **Nuevo**, como una relación más (abajo). |
| Crear o quitar una relación | Solo esclavizar y conocer. | **Nuevo**, para las relaciones sin reglas propias. |
| Apresar y liberar | Solo el combate. | **Nuevo** para los eventos, con las reglas de §3.2. |
| Sumar a un grupo y separar | Solo el grupo del jugador. | **Cambia:** a cualquier grupo, con las reglas de §3.1. |

**Relaciones sin reglas propias.** Se crean y se quitan con un solo efecto:
- gobierna, pertenece a;
- desea, debe, necesita, es llamado a;
- enemigo de, pacto con, tiene tratos con, comercia con, vende;
- sirviente de, guardia de;
- ayuda interesada, desconfía de, hermano de leche.

**Relaciones con reglas.** Van por su propio efecto:
- **dónde está algo** (guardado en, llevado por), con el efecto de mover;
- **el cautiverio** (prisionero de, esclavo de, liberado de, salvado por), con
  apresar, liberar y esclavizar;
- **conocer un lugar**, con su efecto de hoy;
- **la familia** (padre, madre) y **la geografía** (conectado, abarca, nace en,
  afluente de, bloquea): fijas, ningún evento las cambia.

Si un evento intenta crear una de estas con el efecto general, el juego lo
rechaza al cargar y dice cuál usar.

**Los efectos pasan por procesos** (idea del usuario, §7.1): un evento no hace
cambios sueltos sino que llama a un proceso armado por nosotros, y así lo que se
puede cambiar en el mundo queda controlado. Los efectos de esta tabla son los
procesos más chicos; los grandes (destruir una ciudad) se arman sobre ellos.

**En esta etapa los efectos nuevos se piden desde Lua**, como los de hoy. La
etapa 2 los pasa al formato legible, sin Lua. Hacerlos ahora deja la etapa 2
solo con el formato.

### 3.4. Lo que se ve

- **La ficha del personaje** ya muestra sus relaciones («Prisionero de:
  Dahran»). Suma su grupo:
  - «Va con: Ashur», si es integrante;
  - «Lo acompañan: Nadin, Rashak», si lo encabeza.
- **El final del combate** dice solo lo que quedó en el mundo (§3.2).

## 4. Pruebas críticas

- Un NPC que encabeza un grupo viaja con todo su grupo.
- Captura sin nadie con nombre vivo: el texto no dice «cautivo» y el capturado
  queda libre.
- Captura con captor: el prisionero no viaja ni se suma a un grupo.
- Los efectos nuevos:
  - una característica en un lugar;
  - crear y quitar una relación sin reglas;
  - rechazar una relación con reglas;
  - cambiar el dueño de un objeto;
  - apresar y liberar.
- Las pruebas de hoy del grupo, del ataque y de la apertura siguen pasando.

## 5. Sub-etapas

Cada una con su commit:

1. **Grupos para todos** (§3.1), con la ficha (§3.4). **Hecha** (2026-12-30).
2. **El prisionero de verdad** (§3.2), con el texto del final del combate.
   **Hecha** (2026-12-30).
3. **Los efectos nuevos** (§3.3). **Hecha** (2026-12-30).

## 6. ~~Preguntas abiertas~~ Respondidas en §7

1. **¿El jugador puede unirse al grupo de un NPC?** Recomiendo que todavía no.
   Mientras los NPC no decidan adónde viajar, el jugador quedaría quieto
   esperando. Por ahora el jugador siempre encabeza el suyo. Cuando lleguen las
   acciones de los NPC, funciona como el colectivo: acampar y esperar.
2. **Captura sin captor:** ¿queda tendido y libre (§3.2)? ¿O se lo lleva el que
   gobierna el lugar, aunque no haya estado en el combate?
3. **¿Se borran las características «prisionero» y «esclavo»** y queda solo la
   relación?

## 7. Respuesta del usuario (2026-12-30)

### 7.1. Procesos y simulaciones

Ideas del proyecto anterior del usuario, que no estaban escritas en este:

- **Además de las acciones generales y particulares, hay procesos.** Los puede
  llamar una acción general o un evento narrativo. En vez de hacer cambios
  sueltos en el mundo, se llama a un proceso que se encarga de todo. Si alguien
  destruye una ciudad, el proceso busca todo lo que está adentro y queda
  destruido, y lo cambia. El mismo proceso sirve si la ciudad cayó por un asedio
  o si en un evento vino un dragón y la quemó: el texto cuenta lo del dragón,
  pero para el juego no hay diferencia. También el clima: llega el invierno, el
  proceso encuentra los lugares que quedan nevados y les cambia las
  características, y mueve a los animales que migran.
- **Los procesos controlan cómo se puede cambiar el mundo.** Si todo cambio pasa
  por procesos armados por nosotros, sabemos que nada se modificó de forma
  indebida. Muchos de los efectos de §3.3 deberían ser procesos que los eventos
  llaman.
- **Las simulaciones son otra cosa.** Manejan, de forma abstracta, muchas
  acciones que no se juegan una por una. Como en los manuales de *Dungeons &
  Dragons*: el director de juego busca la tabla, sigue la regla, tira un dado, y
  eso cambia el mundo. El comercio de las ciudades puede ser un dado en una
  tabla, en vez de NPC comerciantes comprando y vendiendo. Nadie las provoca: ni
  una persona ni un evento. **Son cíclicas: pasan todo el tiempo.** Otro
  ejemplo, los rumores: en vez de que un personaje cuente un rumor, se tira la
  tabla y dice hasta dónde llega.

### 7.2. Respuestas

1. **El jugador sí puede unirse al grupo de un NPC.** Si juega como Nadin, va en
   el grupo del príncipe. La forma ya existe en la demostración: cuando el
   príncipe es esclavizado en Zarabad, el grupo del jugador entra en un actor
   colectivo (la tripulación de la marina), y el jugador acampa y espera
   órdenes mientras el que controla el colectivo decide adónde van. Un colectivo
   no es un actor individual (son ejércitos, muchedumbres, jaurías), pero la
   misma interfaz sirve cuando el jugador va en el grupo de otro. Se hizo así
   con el colectivo para que el jugador no pierda su grupo: Nadin sigue en el
   grupo del príncipe, y el grupo entero está adentro del colectivo.
2. **Captura sin captor:** presentárselo a una autoridad o inventar un captor
   genérico no cierra (un genérico nunca haría nada). Por ahora, **el capturado
   se da por muerto**; más adelante, algo mejor.
3. **Se borran las características «prisionero» y «esclavo»**: queda solo la
   relación.
4. **Visto bueno** para las tres partes.

## 8. Cómo quedó (2026-12-30)

- **Sumarse a alguien que va con otro es sumarse a ese grupo.** Pregunta del
  usuario: ¿qué pasa si un evento suma a un NPC al grupo del jugador, y el
  jugador va en el grupo de otro? El NPC entra al grupo en el que va el jugador,
  que encabeza el otro. Si el NPC es justo el que lo encabeza, no cambia nada:
  ya van juntos.
- ~~**Queda sin resolver** *(agregado mío)*: quien ya encabeza un grupo no puede
  sumarse a otro, y el juego lo rechaza. Falta decidir si los suyos van con él y
  si los recupera al irse. Mientras tanto, el evento tiene que separarlos antes.~~
  Resuelto en §9.
- **Un preso** no viaja, no va en ningún grupo y tiene un solo captor: si lo
  apresa otro, cambia de manos. Un evento no puede apresar al jugador ni
  sumarlo al grupo de otro en medio de un viaje, salvo que lo interrumpa.
- **Un gobernante muerto en el combate ya no puede quedarse con los
  capturados.** Antes se lo elegía igual.
- ~~**Características de lugares.** Un evento no puede dar ni quitar «puerto»,
  «acuático», «región» ni «fuera del mapa»: las rutas se calculan una sola vez,
  al empezar la partida. El proceso que destruya un puerto va a necesitar que se
  puedan recalcular.~~
- ~~**«Vende» no la cambia un evento**, por lo mismo: de ella salen los pasajes en
  barco. En §3.3 figuraba entre las libres.~~ Sin esos límites desde §9.
  «Matado por» sí se puede crear.
- **Los errores salen al jugar, no al cargar.** Mientras los efectos se pidan
  desde Lua, el juego no puede revisarlos antes. Eso llega con el formato de la
  etapa 2.
- **Los efectos son procesos chicos.** Todavía no hay ninguno grande, como
  destruir una ciudad.

## 9. Segunda respuesta del usuario (2026-12-30), implementada

- **Apresado en.** Un prisionero puede ir con su captor o estar en una prisión:
  ser prisionero de alguien no quiere decir que esa persona lo lleve consigo.
  Alcanza con una relación nueva, «apresado en». Ocupa el lugar de «guardado en»
  mientras está preso. Al apresarlo queda donde estaba; un evento lo muda a otro
  lugar o hace que alguien se lo lleve; al liberarlo, vuelve a ser «guardado
  en».
- **Relaciones y mecánicas.** Para un NPC preso alcanza con las relaciones, porque
  no tiene iniciativa. El único peligro es un evento que lo mueva o que dé por
  hecho que puede actuar. Las mecánicas (no poder viajar) importan solo para el
  jugador.
- **Quien va con los suyos y se suma a otro grupo los lleva con él.** No debería
  pasar normalmente, pero negarlo dejaría a los personajes donde el diseñador
  no espera. Quien iba en el grupo de otro lo deja.
  - *(agregado mío)* Quedan todos en el grupo nuevo: si después él se va, los
    suyos no lo siguen solos, el evento tiene que separarlos también.
- **Sin límites sobre las rutas.** Los puertos, las conexiones y lo que las
  ciudades venden pueden cambiar por un evento. Cuando cambian, se calculan de
  nuevo las rutas y los barcos y caravanas que decoran el mapa.
  - *(agregado mío)* Lo único que se sigue rechazando es lo que dejaría el mapa
    sin sentido, por ejemplo conectar por mar un lugar que no tiene posición en
    el mapa.
- **A largo plazo**, el mundo entero puede cambiar: anotado en
  [mejoras futuras](../pendientes/mejoras-futuras.md).
