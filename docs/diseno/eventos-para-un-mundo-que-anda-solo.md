# Eventos narrativos para un mundo que anda solo

Estado: **en discusión** (2026-12-30). Sin código. Primer paso del orden
acordado en [del simulador al juego](./del-simulador-al-juego.md), §10: primero
los eventos, después las acciones de la guerra y al final el contenido de la
zona. Lo marcado *(agregado mío)* es propuesta del asistente. Respuestas del
usuario en §6, §7 y §9. Las etapas de §4 y sus ajustes tienen el visto bueno
(§9).

## Reglas

Decisiones del usuario (2026-12-30) que valen para todo evento:

1. **Lo que dice un evento tiene que estar respaldado por algo del mundo.** Si
   el texto dice «te toman prisionero», el personaje queda preso; si dice que la
   ciudad arde, la ciudad queda incendiada. El texto puede sumar color (el
   viento, un olor), pero no anunciar una consecuencia que el mundo no tenga. El
   diseño general ya lo dice para las escenas (§3, «Situación o escena
   dramática»): la prosa nunca contradice el estado. El error de la captura (§6)
   rompe esta regla.
2. **Los eventos son archivos para diseñadores que no saben programar.** Sirven
   para hacer mods. Todo lo del evento está en su archivo, y una persona que no
   entiende de código tiene que poder leerlo y modificarlo.

## 1. Lo que planteó el usuario

### 1.1. La idea de partida

- Los eventos los escribe a mano un diseñador, que decide en cada caso qué pasa.
  Los cambios en el mundo los pide con Lua dentro del RON del evento, llamando a
  funciones prehechas: las simulaciones y las acciones generales.
- **Doble función.** El mismo evento sirve cuando el personaje que participa es
  del jugador y cuando no lo es. Si el jugador no juega como Ashur, el evento del
  rescate de Tamin salta para el NPC que lo rescata. Los eventos son, a la vez,
  **la capa de arriba de la IA de los NPC**.
- Si el jugador no está en el lugar, no ve la escena, pero los cambios se
  aplican igual.
- Cada acción hace pasar el tiempo, y al pasar el tiempo se revisan los eventos.
  Acampar también podría servir para dejar pasar el tiempo.

### 1.2. Respuestas a las observaciones (2026-12-30)

1. **Condiciones que el juego pueda leer.** De acuerdo. Si va a haber miles de
   eventos, hace falta revisarlos rápido por código; ejecutar cada uno tardaría
   muchísimo.
2. **Lo que le pasa a alguien y lo que alguien decide.** Es el tema que más le
   daba vueltas el usuario, sin saber cómo encararlo. Muchos eventos reaccionan
   a una acción del jugador. **Es el tema que más atención va a necesitar.**
3. **Cómo elige un NPC.** No hace falta simular todo en detalle: la imaginación
   del jugador construye la historia, y alcanza con estimularla. Muchas cosas
   pueden ser **tablas con un dado**: sale un número y pasa lo que dice la
   tabla. El jugador no sabe que es así; si se presenta bien, le parece real,
   aunque detrás haya una simulación muy simple.
4. **El ritmo.** Los eventos tienen fechas. Si el jugador hace diez acciones
   cortas en un día, los NPC no actúan diez veces: el algoritmo revisa los
   eventos de las fechas que pasaron durante la acción, y uno fuera de esa
   fecha no salta. El usuario no pensó a fondo el tema de las fechas, no está
   seguro de cómo funciona, y cree que hay que planificarlo mejor.
5. **Eventos que se repiten.** El usuario no los pensaba así. Los eventos son
   para cosas puntuales: la batalla de Platea, la coronación de Carlomagno, la
   caída de Roma. Para lo que se repite había pensado, sin anotarlo, en
   **comportamientos**. Un evento dice, por ejemplo, que John Willis se vuelve
   sheriff y ahora tiene el comportamiento de ajusticiar a Billy the Kid. Con una
   IA muy básica, el sheriff lo persigue por el mundo para tomarlo prisionero.
   Se podrían asignar comportamientos así de simples a distintos NPC. El usuario
   no está seguro de que sean necesarios: los ve como un extra y no son su
   prioridad, aunque quizás sean indispensables y no se dio cuenta.
6. **Cómo se entera el jugador.** Está indeciso entre varias formas:
   - eventos muy importantes que le hacen llegar la noticia;
   - rumores;
   - llegar al lugar y encontrar el cambio: un día va a una ciudad y la
     encuentra en cenizas, sin saber por qué;
   - un sistema de noticias para preguntar a los NPC qué saben de un lugar o de
     una persona, y que den un pequeño resumen.
7. **Combates sin nadie mirando.** Con tiempo se podrían sacar estadísticas de
   los combates y usarlas para resolver los de los NPC sin simularlos. Pero hay
   eventos que ocurren dentro del combate. Por ejemplo, alguien ve que le van a
   tirar una flecha a otro, se lanza y la intercepta con su cuerpo. Sin
   simulación, ¿saltó ese evento o no?
8. **La apertura.** El problema de que pregunte si el jugador es Ashur viene de
   que el sistema todavía está verde. Lo correcto: si el jugador es Ashur, ve
   los diálogos; si no lo es, no los ve, y solo se ejecuta el Lua en el que
   Rashak pasa al grupo de Ashur.

## 2. Lo que hay hoy

Inventario de todo lo que decide sobre los eventos.

### 2.1. Los eventos escritos

Hay cuatro, los de la apertura del príncipe en `content/base/events/apertura/`.
Los de Gorun están aplazados en `content/demos/gorun/`. **Con tan pocos eventos,
ahora es el momento barato de cambiar el formato.**

### 2.2. Cómo está armado un evento

| Pieza | Qué hace hoy | Propuesta |
|---|---|---|
| Activación | En ciertos puntos de las acciones del jugador, o en una fecha fija. | **Cambia:** suma reaccionar a hechos (§3.3) ~~y ventanas de fechas (§3.5)~~. |
| Puntos | Trece momentos de las acciones del jugador: la partida disponible; el inicio de viajar, atacar, rescatar y recuperar; momentos del encuentro; entre lugares; la llegada; acampar; acción terminada; fase de los NPC terminada. Las acciones de los NPC no abren puntos. | **Queda** para lo que pasa adentro de una acción del jugador. |
| Observación | Quién ve la escena: el del punto, el que está en un lugar, el que está en un colectivo, o nadie. | **Queda.** |
| Prioridad | El de más prioridad va primero. | **Queda.** |
| Repetición | Solo «una vez por partida». | **Queda:** lo que se repite va por comportamientos (§3.8). |
| Filtros | Actor, lugar y objetivo del punto, declarados como datos. Son las únicas condiciones que el juego lee sin ejecutar Lua. | **Se generaliza** en las condiciones declaradas (§3.4). |
| Condición | Un texto de Lua libre. | **Cambia:** condiciones declaradas, con Lua solo para lo raro. |
| Viñeta | La presentación es Lua (narrar, decir); puede tener opciones. | **Cambia:** momentos declarados, con huecos para nombres como los comentarios. |
| Opciones | Clave, texto y paso siguiente. Las elige siempre el jugador. | **Cambia:** cada opción dice quién elige y cómo elige un NPC (§3.2). |
| Efectos | Lua que devuelve operaciones prehechas. | **Cambia:** efectos declarados, con Lua solo para lo raro. |
| Fin | Seguir, o interrumpir la acción del jugador. | **Queda.** |
| Encadenar | Un evento puede habilitar otro. | **Queda.** |

### 2.3. Lo que Lua puede preguntar y pedir

- **Preguntar:**
  - quién es el jugador y si está presente;
  - dónde está cada actor, colectivo u objeto;
  - quién lidera un colectivo y quiénes lo forman;
  - si hay una relación;
  - si alguien tiene una característica;
  - las variables globales y la fecha.
- **Pedir:**
  - agregar o quitar características;
  - registrar conocimiento;
  - fijar variables;
  - entrar y salir de colectivos, trasladarlos y cambiarles el líder;
  - sumar o separar compañeros del grupo;
  - esclavizar;
  - trasladar a un NPC.

### 2.4. Lo que está diseñado y no hecho

El [contrato de agenda](../tecnica/componentes/24-agenda-eventos-mundo.md)
diseña dos cosas que no están hechas:
- eventos que se revisan en la ronda de los NPC;
- eventos que piden una acción, solo viajar.

La ronda de los NPC hoy corre una vez por cada acción del jugador, y solo el
Cazador tiene conducta.

### 2.5. Dos huecos que aparecen con la doble función

- **Solo el jugador tiene grupo.** El diseño general define el grupo como los
  compañeros del jugador. Si Ashur es un NPC, Rashak no tiene a qué grupo
  sumarse. Hoy lo único parecido para un NPC es un colectivo con líder.
- **Las acciones de los NPC no dejan rastro que un evento pueda escuchar.** Un
  evento puede esperar el rescate de Tamin solo si lo rescata el jugador.

### 2.6. El modelo que ya funciona: las condiciones de los comentarios

Las frases de los comentarios se escriben con **papeles** (el espía, el líder,
el jugador, uno, otro) y **condiciones declaradas**, revisadas al cargar:
- tiene o no tiene una característica;
- tiene o no tiene un color;
- una relación entre papeles;
- con honor; de usted;
- en la ciudad o en el campo.

Gana la más precisa. Es la forma que se propone extender a los eventos.

## 3. Propuesta *(agregado mío, salvo lo que se cita del usuario)*

### 3.1. Los papeles del evento

Cada evento declara sus **papeles**, como los comentarios. Por ejemplo: el que
rescató, el rescatado, el padre. Un papel se llena de dos maneras:
- **con una clave fija:** Tamin, Bahir;
- **con alguien del hecho que lo disparó:** «el que rescató».

Uno de los papeles es el **protagonista**. De él depende la doble función:

- **El protagonista es el personaje del jugador.** Se muestra la escena y él
  elige en las opciones.
- **El protagonista es un NPC.** Se aplican los efectos, y las opciones las
  elige una tabla (§3.2). La escena la ve el jugador solo si está presente,
  según la observación de hoy, como testigo.

Ningún evento pregunta «¿el jugador es Ashur?». Los textos dicen «{nombre:el
que rescató}» y sirven para cualquiera.

### 3.2. Lo que le pasa a alguien y lo que decide

Dentro de un evento hay dos clases de pasos:

- **Lo que pasa.** Lo capturan, lo venden, incendian su ciudad. Se aplica igual
  sea quien sea. Son los efectos.
- **Lo que alguien decide.** Cada decisión dice **quién elige**, con un papel:
  - si ese papel es el jugador, ve las opciones y elige;
  - si es un NPC, se tira una **tabla con dado** (la idea del usuario, §1.2).
    Cada opción tiene un peso, y puede tener condiciones que lo cambian: por
    personalidad, por relaciones, por características. El NPC no elige al azar
    puro: elige con lo que el autor escribió sobre una persona así.

Ejemplo, con la sintaxis solo ilustrativa:

```ron
(
    clave: "tamin_cuenta_su_captura",
    reacciona_a: Rescate(rescatado: "tamin"),
    papeles: {"rescatador": DelHecho("quien"), "tamin": Actor("tamin")},
    protagonista: "rescatador",
    pasos: [
        Vigneta(clave: "relato", momentos: [
            Decir("tamin", "Me agarraron en las lomas con la madera de mi padre…"),
        ], siguiente: "pide"),
        Decision(clave: "pide", elige: "rescatador", opciones: [
            (texto: "Llevarlo con su padre", siguiente: "llevar",
             npc: (peso: 3, mas: [(Color("rescatador", Blanco), 2)])),
            (texto: "Dejarlo seguir su camino", siguiente: "fin",
             npc: (peso: 1)),
        ]),
        Efectos(clave: "llevar", efectos: [Trasladar("tamin", "nuris")],
                siguiente: "fin"),
    ],
)
```

Si lo rescata el jugador, ve la escena y elige. Si lo rescata Samir como NPC,
la tabla elige casi siempre «llevarlo con su padre», y Tamin aparece en Nuris.

### 3.3. Reaccionar a hechos

Es la respuesta al tema que más atención necesita.

- **Toda acción general deja un hecho al terminar**, la haga el jugador o un
  NPC. El hecho dice qué fue (rescate, robo, ataque, conquista, incendio,
  captura, muerte, llegada), quién lo hizo, a quién o a qué, dónde, cuándo y
  cómo salió.
- **Un evento declara a qué hechos reacciona**: `Rescate(rescatado: "tamin")`,
  `Conquista(lugar: "zarabad")`. El juego guarda los eventos ordenados por
  hecho: cuando se conquista Zarabad, va directo a los que esperan eso, sin
  revisar los otros miles.
- **Los hechos quedan registrados.** El registro es la memoria del mundo:
  - los eventos pueden preguntar «¿ardió Zarabad durante la guerra?»;
  - las noticias salen de ahí (§3.6);
  - el final lee el camino (del simulador al juego, §9.3).
- **Los puntos siguen** para lo que tiene que pasar adentro de una acción del
  jugador, por ejemplo antes de que empiece un combate.

### 3.4. Condiciones y efectos declarados

- **Condiciones**, como datos, sobre los papeles:
  - las de los comentarios: tiene o no tiene, color o sin color, relación;
  - y las del mundo:
    - está en tal lugar;
    - gobierna tal lugar;
    - vivo o muerto;
    - variable;
    - ocurrió tal hecho, antes o después de tal otro;
    - desde o hasta tal fecha.
- **Efectos**, como datos: las operaciones de §2.3, más las que traigan las
  acciones nuevas. Un efecto también puede **pedir una acción general** a un NPC,
  que se resuelve con las mismas reglas que para el jugador.
- **Lua queda para lo raro**, y el evento queda marcado como «tiene Lua», para
  que la revisión sepa que ahí no puede ver todo.
- **Revisión al cargar:** una clave mal escrita, un papel que no existe o una
  relación desconocida frenan el juego al empezar, con el nombre del archivo.
- **El gráfico** que pidió el usuario sale de estos datos sin ejecutar nada.
  Para cada evento muestra:
  - a qué reacciona;
  - qué pregunta;
  - qué cambia.
  Con eso se ven los conflictos (dos eventos que cambian lo mismo) y los huecos
  (hechos a los que no reacciona nadie).

### 3.5. Las fechas

**Cómo funciona hoy.** Un evento puede tener una fecha fija. Cuando termina una
acción del jugador, se revisan en orden todas las fechas que quedaron entre el
comienzo y el final de esa acción. Si el jugador viaja del 1 al 20 de marzo, salta
un evento del 10 de marzo. Su condición se mira en ese momento:
- si se cumple, salta;
- si no se cumple, **se pierde para siempre**, aunque después se cumpla.
Que el jugador no esté presente no hace falsa la condición.

El usuario tiene razón: lo que va por fecha va al ritmo del calendario, no al de
las acciones del jugador. El problema de ritmo solo aparece en lo que no tiene
fecha: hoy la conducta del Cazador, mañana los comportamientos.

**Propuesta:**
- ~~**Ventana de fechas:** «entre marzo y junio de 2025». Se revisa en cada cierre
  dentro de la ventana, y salta la primera vez que se cumple la condición. Si
  la ventana termina sin que se cumpla, se pierde. Para historia como la de
  Platea, la ventana puede ser de un día, como hoy.~~ Descartada por el usuario
  (§6): no se ve qué se gana.
- **Fecha relativa a un hecho:** «catorce días después de la venta». Hoy se hace
  guardando el día en una variable; con el registro de hechos se escribe
  directo.

### 3.6. Las noticias

Toma las ideas del usuario en orden de simpleza:

1. **Llegar y encontrar el cambio.** Funciona solo: la ciudad incendiada tiene
   la característica, y la llegada lo muestra.
2. **La noticia del hecho.** Cada evento importante puede llevar una noticia de
   una línea, con dónde se sabe (un lugar, una región, todos) y desde cuándo. El
   placeholder: al llegar a un lugar, se muestran las noticias de lo que pasó ahí
   o se supo ahí desde la última visita. Así el que llega a la ciudad en cenizas
   puede enterarse de por qué, o no, según la noticia.
3. **Rumores y preguntar a los NPC**, después. Leen el mismo registro de hechos.

### 3.7. Combates sin nadie mirando

- **Placeholder:** una tabla por tipo de choque, inclinada por lo que lleva cada
  bando. Las estadísticas reales de los combates la reemplazan después.
- **Los eventos de adentro del combate.** Un evento como el de interceptar la
  flecha podría declarar su versión de lejos: una chance de que ocurra cuando
  nadie mira, con las mismas condiciones (alguien con ese deber, de esa
  personalidad, en ese combate). Si sale, deja el mismo hecho («Nadin murió
  salvando a Ashur»), y el resto del mundo reacciona igual que si se hubiera
  visto.

### 3.8. Los comportamientos

Opinión pedida por el usuario: **para el primer corte no parecen
indispensables.** La guerra puede avanzar con:
- eventos con fecha ~~y ventana~~;
- tablas con dado;
- reacciones a hechos.

Un evento del tipo «la campaña de primavera» tira una tabla y pide acciones.
El usuario también nota que podrían ser indispensables. La prueba de dejar
correr el mundo (§3.9) lo va a mostrar: si la guerra se siente como un guion
fijo, faltan comportamientos.

Ya hay una semilla: la conducta en Lua de los actores, que hoy solo usa el
Cazador. Es un comportamiento primitivo. Un comportamiento asignado por un
evento sería eso, prendido y apagado por eventos. El combate ya usa la palabra
«comportamiento» para otra cosa (cargar, resistir); habrá que ver si conviene
otro nombre.

### 3.9. Dejar pasar el tiempo y la crónica

- **Para el jugador:** acampar o esperar deja pasar el tiempo.
- **Para probar:** un modo sin pantalla que espera hasta una fecha o hasta el
  criterio de fin y escribe la crónica: los hechos y las noticias, en orden.
  Con varias semillas se ve qué finales salen y qué eventos no saltan nunca. Es
  el mismo juego, no un sistema aparte.

### 3.10. La apertura, reescrita

Es la prueba de la doble función. Los papeles son Ashur, Nadin y Rashak.
- **Si el jugador es Ashur,** todo se ve igual que hoy.
- **Si no lo es,** no se muestra nada: Rashak se suma a los compañeros de Ashur
  y la venta ocurre cuando llegan a Zarabad.

Para eso hace falta el primer hueco de §2.5: los compañeros de un NPC.
Placeholder: un colectivo liderado por Ashur, o una relación «acompaña a».

## 4. Etapas propuestas

~~Cada una con su plan y su commit:~~

1. ~~**Papeles, condiciones y efectos declarados**, con la revisión al cargar. Se
   reescriben los cuatro eventos de la apertura y todo se ve igual que hoy.~~
2. ~~**Hechos.** Las acciones, del jugador y de los NPC, dejan hechos, y los
   eventos reaccionan a ellos.~~
3. ~~**Doble función.**~~
   - ~~el protagonista;~~
   - ~~las decisiones con tabla para los NPC;~~
   - ~~los compañeros de un NPC;~~
   - ~~la apertura funciona con otro protagonista.~~
4. ~~**Fechas** con ventana y relativas a un hecho.~~
5. ~~**Noticias**, con el placeholder de la llegada.~~
6. ~~**La crónica** sin pantalla.~~

~~**Después:**~~
- ~~el gráfico de los eventos;~~
- ~~los combates en resumen con estadísticas;~~
- ~~los comportamientos, si la crónica muestra que faltan.~~

Reemplazadas por las de abajo, con el visto bueno del usuario (§7): primero lo
importante funcionando de punta a punta. Cada etapa con su plan y su commit. Los
ajustes marcados *(ajuste propuesto)* salen de §8; el usuario los aprobó, salvo el
de la riqueza (§9).

1. **Que las fichas valgan** — **hecha** (2026-12-30,
   [fichas que valen](./fichas-que-valen.md)):
   - grupos para todos;
   - el prisionero queda retenido de verdad;
   - ~~la riqueza en palabras~~ ~~la riqueza como una característica más
     *(ajuste propuesto)*~~ la riqueza ya está armada como objeto (§9); alcanza
     con que un evento pueda darla y quitarla, que es el punto siguiente;
   - que un evento pueda dar y quitar objetos y relaciones *(ajuste
     propuesto)*.
2. **Eventos simples como datos** — propuesta en
   [formato de los eventos](./formato-de-los-eventos.md) (2026-12-30):
   - texto, opciones con requisitos, tirada con riesgo legible y efectos sobre
     las fichas;
   - el protagonista, y los pesos para cuando elige un NPC;
   - la apertura reescrita;
   - sin Lua y legibles para un diseñador (§8.2) *(ajuste propuesto)*, con un
     formato de texto que se lea como lenguaje humano, con ideas de *ink*
     (decisión del usuario, §9);
   - varias escenas conectadas en un bloque, con sus propias marcas (§8.1)
     *(ajuste propuesto)*.
3. **El reloj de la guerra** — **primera versión hecha** (2026-12-30, §10):
   - ~~eventos con fecha y tablas para los dos gobernantes~~ eventos que pasan
     sí o sí en ciertas fechas, y así la guerra avanza como la escribimos
     (decisión del usuario, §7);
   - que las acciones disparen eventos.
4. **El criterio de fin y el epílogo** — **primera versión hecha** (2026-12-30,
   §11).
5. **La crónica sin pantalla**, para probar.
6. **Escribir muchos eventos simples para la zona, y jugar.** Entre ellos, un
   asedio y un diálogo largo, para probar los bloques *(ajuste propuesto)*.

**Después:**
- los eventos robustos: noticias, el registro completo de hechos, el gráfico;
- la guerra por condiciones en vez de fechas: relaciones, estado de las
  ciudades, su dinero (idea del usuario, §7);
- los combates en resumen con estadísticas;
- los comportamientos;
- las acciones de gobierno;
- ~~bloques que duran días mientras el mundo sigue (§8.1) *(agregado mío)*;~~
  ya resuelto como el viaje (§9);
- ~~un formato de texto propio para los eventos, si el RON resulta pesado para
  escribir (§8.2) *(agregado mío)*.~~ Pasa a la etapa 2 (§9).

El combate detallado queda disponible, pero como algo raro: la mayoría de los
choques se resuelven dentro de un evento, con dado.

## 5. Preguntas abiertas

Pueden quedar abiertas para descubrirlas probando.

1. ~~Un evento con fecha cuya condición es falsa, ¿se pierde para siempre como
   hoy, o espera dentro de su ventana?~~ Sin ventanas (§6).
2. Los compañeros de un NPC protagonista: ¿un colectivo con líder, o una
   relación nueva?
3. Los eventos de adentro del combate cuando nadie mira: ¿sirve la versión de
   lejos con una chance (§3.7)?

## 6. Respuesta del usuario (2026-12-30)

- **Sin ventanas de fechas:** no se ve qué se ganaría.
- Le gustan los papeles y el protagonista, los hechos, y las condiciones y los
  efectos escritos como datos. Pero tiene dudas y no da el visto bueno hasta
  resolverlas.
- **La versión de lejos** le parece bien; pensaba algo parecido. Lo que se
  arma se parece mucho a *Crusader Kings 2*, donde la mayor parte del juego es
  eso, con mecánicas muy simples.
- **Las inspiraciones son los roguelike**, como *Faster Than Light*, y
  *Crusader Kings*. Sus mecánicas son muy simples, y la diversión está en los
  eventos que saltan de golpe: casi solo texto, sin una simulación real detrás,
  con unos dados y una tabla.
- **El combate.** Simularlo con tanta precisión no era necesario: esos juegos
  logran lo mismo con un texto que tira dados. El usuario está contento con el
  resultado, pero se dio cuenta de que puede volver al juego aburrido. La
  simulación del combate tiene que ser algo que pase **muy rara vez**, y el
  mismo criterio vale para el resto. No llenar el juego de elementos que lo
  vuelvan confuso y disperso, ni que el jugador se pierda en detalles. Al
  concentrarse en el combate se perdió de vista lo principal.
- **La base sólida son tres cosas:**
  1. **El mapa**, con fichas, objetos, personajes y lugares: lo que existe en
     ese momento. En *FTL* son puntos de paso generados y una nave con recursos,
     tripulación y equipo.
  2. **Los eventos**, escritos a mano y muchas veces simples. El texto describe
     situaciones complejas, de drama, historia y cultura, pero en el juego es
     solo texto, un frente sin simulación detrás. Y funciona.
  3. **Las acciones de los NPC.** En *Crusader Kings* una IA maneja a los
     gobernantes y a veces sorprende: alguien sin consecuencia durante años hace
     de golpe una fechoría importante y se vuelve un obstáculo. En *FTL* no hay
     IA: hay un límite de tiempo, una flota enemiga que se acerca cada turno, y
     todo lo demás es pasivo. Los piratas dejan de existir después del combate;
     los planetas no tienen economía. Cada evento cambia alguna ficha del juego
     y le suma un texto que cuenta por qué.
- **Elecciones justas.** Para saber qué opción es arriesgada, el jugador tiene
  que leer el texto. Hay correlación entre el número al azar y el peligro o el
  beneficio, así que el jugador sabe cuándo elige lo seguro y cuándo se
  arriesga.
- **Opciones que aparecen por condiciones.** Si un tripulante es de la misma
  especie que los alienígenas del evento, aparece la opción de mandarlo a
  negociar.
- Quiere eventos robustos como los que se están diseñando, pero **primero lo
  importante armado y funcionando**; lo otro puede venir después.
- **Grupos para todos.** El hueco es importante y hay que arreglarlo. Los
  colectivos no son lo mismo que un grupo. Cada personaje puede hacer su propio
  grupo, y un personaje puede unirse a otro. No es una relación sino lógica
  interna del código, aunque puede ir junto con una relación.
- **Un error de hoy:** a veces el jugador pierde un combate, sale el mensaje
  «te toman prisionero», y al volver al mapa no es prisionero.
- Las etapas le gustan, pero pide la opinión del asistente sobre todo esto
  antes de cambiarlas.

## 7. Segunda respuesta del usuario (2026-12-30)

- **La mayor parte del juego podría pasar por eventos narrativos.** El usuario
  cree que estuvo demasiado enfocado en los detalles. Ya vio juegos armados así:
  - *King of Dragon Pass*;
  - *Sorcery!* 1 a 4, un juego casual para teléfonos: un mapa, algunos objetos,
    y a medida que se juega saltan pequeños eventos con un texto, una
    ilustración y cuatro opciones. Eso es todo el juego.
- **No alcanza con eventos sueltos.** Hacen falta **conflictos narrativos,
  procesos narrativos** y otras configuraciones por pensar:
  - **Un asedio**, como un libro de «Elige tu propia aventura»: empieza con un
    texto y unas opciones; cada opción lleva a otro texto con opciones, y así
    varias veces. Todo el asedio son unos cincuenta eventos escritos a mano,
    conectados por una lógica que el jugador no ve. Cuando salta, no es un
    evento que pasa una vez: es un conjunto de eventos que vienen en bloque,
    organizados en un sistema.
  - **Diálogos** armados igual: una charla o una discusión con un personaje,
    quizás única y muy particular. Por ejemplo, una discusión existencial con un
    personaje al terminar un asedio importante por la historia o por las
    relaciones.
- **Lo que queda para después** le parece bien; pensaba lo mismo.
- **Las fichas.** Todos los eventos tienen condiciones, y **las condiciones son
  la parte más importante del juego.** Dependen sobre todo de relaciones,
  personajes y objetos. A lo largo del mundo, el personaje del jugador gana y
  pierde características, relaciones, objetos (seguramente mágicos) y personajes
  que entran en su grupo. Puede volverse gobernador de una ciudad, o una especie
  de Robin Hood. Cada suceso cambia lo que es la base de su personaje, y de eso,
  más que de ninguna otra cosa, depende lo que pase al final.
- **Por qué:** el juego imita las historias mitológicas, donde lo más
  insignificante puede tener una consecuencia enorme. En la historia del
  Minotauro, el héroe logra lo que logra gracias a un hilo para no perderse en
  el laberinto (Teseo y el hilo de Ariadna; el dictado decía Perseo). En un
  juego de la guerra civil de Julio César un hilo no tendría consecuencia: esa
  historia es de resolver un problema mecánico. Este juego no es de optimizar
  el ataque hasta tener el poder para derrocar al villano. Esas cosas también
  son parte de la historia, como la espada del rey Arturo, pero una entre
  varias.
- **Regla:** lo que dice un evento tiene que estar respaldado por algo
  (ver «Reglas», arriba). El usuario pidió anotarla como regla importante.
- **Archivos para diseñadores:** los eventos se pensaron como archivos que un
  diseñador que no sabe de código pueda modificar para hacer mods. Todo en el
  archivo, editable y fácil de leer para alguien que no entiende de código.
- **Las etapas** de la opinión del asistente le parecen bien (§4).
- **La guerra, por ahora, con fechas fijas.** Eventos que pasan sí o sí en
  ciertas fechas, y la guerra avanza como se nos ocurra. Es crudo, pero
  funciona. Más adelante, eventos que se lanzan por condiciones sobre las
  relaciones y el estado del mundo, como el dinero de una ciudad. Algunas cosas
  conviene hacerlas así ahora y descartarlas cuando haya algo mejor.
- **Quiere pronto un juego que funcione**, con los elementos básicos listos.
- **El combate:** de acuerdo con dejarlo como algo raro, por lo menos por ahora.

## 8. Lo que se desprende *(agregado mío)*

### 8.1. Una sola pieza, la escena, y los bloques

- **No hacen falta varios sistemas.** La pieza es una: la **escena**. Tiene un
  texto (y una ilustración), opciones con requisitos, a veces una tirada, sus
  efectos y a dónde sigue. Los pasos de hoy (viñeta, efectos, fin, con su
  «siguiente») ya son casi eso.
- **Un bloque es un conjunto de escenas conectadas, en un mismo archivo:**
  - un evento suelto es un bloque de una escena;
  - un diálogo es un bloque donde cada opción es una respuesta;
  - un asedio es un bloque de cincuenta escenas.
  *King of Dragon Pass* lo hace así en sus búsquedas heroicas: largas cadenas de
  escenas escritas a mano, donde una respuesta equivocada puede arruinar todo.
- **Lo que un bloque necesita y hoy no hay:**
  - **marcas propias**, que el jugador no ve: «la muralla tiene una brecha»,
    «le mentiste a Zulema». Hoy existen las variables del mundo, pero son de
    todos; las del bloque nacen y mueren con él;
  - **caminos que se eligen solos por condiciones:** «si hay brecha, sigue por
    acá; si no, por allá»;
  - **la salida al mundo:** al terminar, el bloque deja sus efectos (la ciudad
    cae, alguien muere, alguien se une al grupo), y lo demás se olvida.
- **Para el primer corte, el bloque pasa de una sentada**, como el libro de
  elegir. ~~Un asedio que dura semanas mientras el mundo sigue andando es otra
  cosa: queda para después.~~ El usuario ya lo resolvió así para el viaje (§9):
  se anota la fecha de comienzo y la de final, y al terminar se revisan los
  eventos de todo ese tiempo. ~~Un asedio de semanas funciona igual.~~
  Desde el 2026-12-31 un asedio avanza por tramos
  ([eventos en el mundo](./eventos-en-el-mundo.md), §2.3).
- *(agregado mío)* Para eso el bloque tiene que saber cuánto tiempo pasa: lo
  declara el bloque entero, o cada escena suma el suyo.

### 8.2. Archivos que lea un diseñador

- **Los eventos comunes, sin Lua.** Condiciones y efectos escritos como datos
  con nombres en castellano (§3.4). Lua queda solo para lo muy raro, marcado.
- **Errores en palabras.** Al cargar, si un archivo tiene una clave mal
  escrita, el juego dice qué archivo, qué escena y qué está mal.
- **El formato.** El RON se lee, pero tiene paréntesis y comillas por todos
  lados. El estudio que hizo *Sorcery!* (inkle) creó un formato de texto para
  escribir historias con ramas y condiciones pensado para escritores, llamado
  *ink*. ~~Propuesta: empezar con RON sin Lua, ordenado para que se lea como un
  guion, y después ver si conviene un formato de texto propio tomando ideas de
  ese. Pasar los eventos de un formato al otro es trabajo mecánico.~~ El usuario
  lo prefiere así, legible como lenguaje humano (§9).

### 8.3. Las fichas

La respuesta del usuario achica la lista que propuse:
- **características, relaciones, objetos y quién va en el grupo**, de los
  personajes y de los lugares;
- ~~la riqueza,~~ el gobierno de una ciudad o ser un Robin Hood **no son
  sistemas aparte**: son una característica o una relación más;
- **la riqueza es un objeto**, y ya estaba armada así (§9): un tesoro con su
  tamaño en palabras (modesto, grande), que pertenece a su dueño y está guardado
  en un lugar;
- vivo, herido, preso: también características y relaciones, que ya existen.

Los objetos ya existen en el mundo, con sus características y relaciones (el
cofre de Darun, la Copa de las Dos Mareas). El hilo de Ariadna cabe ahí.

**Lo que falta, revisando el código:**
- ~~**un evento no puede dar ni quitar un objeto**, ni crear o quitar una
  relación (salvo esclavizar). Sí puede dar y quitar características. Hacer
  gobernador al jugador o darle el hilo no se puede escribir hoy;~~ Corregido
  en [fichas que valen](./fichas-que-valen.md), §2.3: un evento sí puede darle
  un objeto a alguien. No puede cambiar el dueño, ni crear o quitar relaciones
  salvo esclavizar y conocer, ni cambiar las características de un lugar.
  Hacer gobernador al jugador no se puede escribir hoy;
- **el grupo para todos** (§2.5);
- **reglas que respalden lo que las fichas dicen:** hoy «preso» no retiene a
  nadie.

### 8.4. La guerra por fechas fijas

Ya existe: un evento con fecha fija salta al pasar esa fecha. Lo que falta es
que sus efectos puedan cambiar lo que la guerra cambia (quién gobierna, qué
ciudad arde, quién muere), y eso es el punto de §8.3.

## 9. Tercera respuesta del usuario (2026-12-30)

- **La riqueza ya estaba armada como objeto**, con una relación hacia el dueño.
  Como característica no existiría en ningún lado: no se podría robar ni
  gastar. Como objeto se encuentra igual de fácil: basta revisar las relaciones
  del dueño. En el contenido son los tesoros de Zahrim y de Miraz y el cofre de
  Darun: tienen la característica «tesoro», un tamaño (grande, modesto), a quién
  pertenecen y dónde están guardados.
- **El formato de los eventos:** si algo como *ink* puede hacer que los diseños
  se lean como lenguaje humano, el usuario lo prefiere definitivamente así. (El
  dictado decía «Include».)
- **El bloque de una sentada ya lo había pensado para el viaje.** Cuando el
  jugador viaja de un lugar a otro, todo pasa en bloque: se anota la fecha de
  comienzo y la de final, y justo al final se hace pasar el tiempo. En ese
  momento se revisa todo el tiempo transcurrido, para que salten los eventos de
  esas fechas. Así no hizo falta simular en tiempo real.
- **Todo lo demás le parece bien**: los otros ajustes de §4 y guardar los
  documentos en un commit.

## 10. El reloj de la guerra, primera versión (2026-12-30)

Es provisoria: el usuario pidió algo simple, para ver que las cosas funcionan y
usar los cambios de relaciones y características. Está en
`content/base/events/guerra/`, sin nada escrito en el código. Todo es de 2025
*(las fechas y los sucesos son propuesta del asistente)*:

| Fecha | Qué pasa | Qué cambia |
|---|---|---|
| 1 de marzo | Zahrim cierra el mar | Miraz es enemigo de Zahrim |
| 15 de abril | Arden los muelles de Zarabad | incendiado por Miraz, deja de ser puerto; Rima se escapa a Shahraz |
| 1 de julio | Descubren a Sahmun | pierde el pacto con Miraz, preso de Zahrim |
| 1 de septiembre | ~~Cae Nuris~~ Dahran sitia Nuris | la Compañía de Dahran está en Nuris |
| 1 de octubre | Cae Nuris, si nadie la salvó | la gobierna Zahrim; Miraz preso; Dahran mata a Qasim |
| 1 de diciembre | Termina la guerra | si Miraz está preso, Zahrim lo mata; si está libre y son enemigos, hay tregua |

- **Depende de quién queda.** Si falta alguien de esa fecha, no ocurre: sin Dahran,
  Nuris no cae y la guerra termina en tregua.
- **Reaccionan a una muerte:** si muere Zahrim, Dahran toma Zarabad; si muere quien
  gobierna Nuris, sigue Zulema.
- **Las noticias.** Lo que el jugador no vio se lo cuentan en cualquier lugar
  civilizado. Por ahora llegan el mismo día, sin importar la distancia.

## 11. El fin de la partida (2026-12-30)

Decisión del usuario:

- **La partida termina cuando muere el personaje,** por ahora. La idea de fondo es
  que otra persona, encontrada por sus relaciones, siga la misma historia. El
  criterio no está pensado.
- **Mientras tanto, los sucesores se designan a mano:** al príncipe lo puede seguir
  Nadin, o más adelante su hermana, que todavía no existe en el juego. Se marca con
  una relación, «sigue la historia de», y no nombrando a alguien en un evento. Más
  adelante se puede quitar y hacer un sistema más robusto.
- **Ganar no depende de la guerra.** Lo dicen ciertos eventos: varios en los que el
  príncipe recupera el trono, y otros que son un final aunque no lo recupere, como
  vencer a su tío. Es una decisión arbitraria del diseñador, como la de un director
  de cine.

Lo que se hizo: un evento puede decir «el jugador gana», «la historia termina» o «la
historia sigue con Nadin», y hay un epílogo con lo que fue de cada uno. En
`content/base/events/finales/` está ~~la muerte de Ashur, con la opción de seguir como
Nadin,~~ el evento que ofrece seguir con quien tenga esa relación con el muerto, sea
quien sea, y tres finales de muestra. Esos tres todavía no se alcanzan jugando: ningún
evento le da Ur Eshan a Ashur y el tío no está en el mapa.

**El primer final que se alcanza jugando** (pedido del usuario, 2026-12-30): ser rey
de Nuris. Durante septiembre, mientras dura el sitio, quien esté en Nuris puede
pelear por ella. Es un combate en el tablero, con Idris, Qasim y guardias de la
ciudad de su lado, contra Dahran y sus soldados. Si gana, le avisan que a Miraz lo
hirieron de muerte. Como no tiene herederos, le deja la corona al que salvó la
ciudad. Si pierde, el sitio sigue y Nuris cae el 1 de octubre.

**Un camino para perder** (pedido del usuario, 2026-12-31; desde la batalla del mar, el
Ahogado viene aunque Ashur ya sea libre). Si Ashur acepta servir a
Zahrim y a bordo se enteran de quién es, un mes después su tío le manda un espíritu maligno, el Ahogado, que lo mata.
El jugador puede seguir con Nadin, que jura venganza. A los tres días el Ahogado
vuelve por Nadin y hay una pelea a muerte: Nadin muere en unas 17 de cada 20. Si
muere, termina la partida. También puede correr, y el Ahogado vuelve a los diez días.
El monstruo, los plazos y los textos son *(agregado del asistente)* y provisorios.

**Para después** (usuario): que el príncipe, cuando es parte de la tripulación de
Dahran, participe de los eventos de la guerra.

## 12. La crónica (2026-12-31)

Idea del usuario: que al terminar la partida se muestre lo que pasó, casi como una
película, para grabar videos y subirlos a internet. Por ahora, algo simple.

- **Qué hay:** una lista por día, después del epílogo. Cuenta a dónde llega el
  jugador, qué decide en los eventos, quién se le suma o lo deja, y lo que cambia en
  el mundo: muertes, gobiernos, prisioneros, incendios, enemistades, pactos y los
  viajes de las compañías.
- **No se escribe en los eventos.** Sale de comparar el mundo con cómo estaba, así
  que todo lo que dice pasó de verdad.
- **Cada línea guarda la fecha y el lugar,** para poder mostrarla más adelante sobre
  el mapa.
- **Para leer crónicas sin jugar** *(agregado del asistente)*: el juego con
  `--cronica 38` juega solo una partida de tres años, eligiendo al azar, y la
  escribe. El número es la partida: el mismo número da siempre la misma. También
  sirve para encontrar fallas.
