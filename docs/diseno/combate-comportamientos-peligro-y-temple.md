# Combate: comportamientos, mapa de peligro y temple

| Campo | Valor |
|---|---|
| Estado | Implementado en código; pendiente de la prueba jugable |
| Versión | 0.3 |
| Fecha | 2026-12-06 |
| Alcance | Comportamientos como unidad de decisión de los planes; combate cuerpo a cuerpo en un Atacar genérico |
| Sustituye | El prototipo de amenaza, cobertura y apertura del 2026-12-04, descartado sin integrarse |

## 1. Experiencia buscada

El combate tiene que entenderse y emocionar sin que el jugador mueva cada
pieza. Las partidas son cortas y con muerte permanente: un combate dura poco,
lo decide casi todo la IA y el jugador lo mira como mira una escena.

Tres referencias fijan el tono:

- **Supercampeones de Famicom.** El partido corre en tiempo real, pero se
  organiza en jugadas. Cada una tiene una intención, un intento, una
  respuesta y un resultado, con tiempo para mirar e interpretar.
- **Kurosawa y el spaghetti western.** La tensión está en el momento previo:
  quién se planta, quién da un paso, quién duda. Los choques son breves y
  cambian la situación.
- **Las partidas editadas por youtubers.** Un comentario breve a tiempo
  convierte una unidad anónima en un personaje que se hace el vivo, se
  sacrifica o se asusta, sin agregar reglas.

### Sugerir, no simular

El jugador completa con su imaginación lo que el juego sugiere. Un
acompañante que renguea y se llama «padre» alcanza para que el jugador
sienta que lo protege. Del mismo modo, el combate no necesita simular el
duelo de miradas, la tensión antes de la carga ni el valor de un sacrificio.
Alcanza con que las piezas se comporten de una forma que lo sugiera y que un
texto breve lo nombre en el momento justo.

Por eso este diseño no agrega una unidad «enfrentamiento» a la simulación.
La estructura de tensión, choque y desenlace vive dentro de cada
comportamiento.

## 2. Plan, comportamiento y acción particular

Este diseño concreta la cadena que el
[diseño general](../diseno-general.md#plan-y-comportamiento-de-encuentro) y la
[base de encuentros](./encuentros-espacio-planes-y-sistemas.md#9-planes-genéricos-y-comportamientos)
ya establecen:

```text
Plan ──elige──► Comportamiento ──propone──► Acciones particulares
(propósito)     (intención acotada,          (moverse, atacar, recoger,
                 uno o varios actores)         abrir, salir…)
```

- El **plan** tiene un propósito (atacar, rescatar, oponerse, retirarse) y
  decide qué comportamiento conviene en cada momento.
- El **comportamiento** es una intención acotada que coordina a uno o a
  varios actores. Cada actor recibe un papel y lo lleva adelante a su manera.
  Por defecto un plan pone a todo su bando bajo un solo comportamiento.
- Las **acciones particulares** son lo que cada actor intenta en un pulso.
  La simulación decide si se concretan.

Una analogía sirve para pensarlo: el comportamiento es como una **carta de
Magic jugada sobre un tablero de ajedrez**. La carta dice qué se quiere hacer
(«cargar»), pero lo que efectivamente pasa depende de dónde están las piezas.

### Lo que cambia respecto de la base actual

Hasta ahora los comportamientos registraban lo que cada actor ya había
decidido hacer, y cada uno abarcaba a un solo actor. Desde este diseño **el
comportamiento es quien decide**: el plan lo elige, el comportamiento asigna
papeles y propone las acciones de sus participantes.

Los comportamientos genéricos existentes (acercarse, explorar, combatir,
actuar sobre el objetivo, auxiliar, evacuar, esperar) pasan a esta misma
forma y conservan lo que hacen hoy. Los comportamientos de combate de este
diseño se suman al repertorio.

## 3. Principios

1. **La IA elige comportamientos.** Los planes de los dos bandos los eligen
   según lo que ven en el tablero.
2. **El comportamiento es una intención humana.** Lo que importa es cómo la
   vive alguien («los protejo», «voy por el jefe»). Su utilidad táctica sale
   de ahí.
3. **El tablero decide cómo sale.** El mismo comportamiento da resultados
   distintos según dónde estén las piezas.
4. **Los dos bandos usan las mismas reglas y el mismo repertorio.**
5. **Herir es un resultado entre varios.** Ganar o ceder terreno, dudar y
   quebrarse cuentan tanto como una herida.
6. **Un combate puede terminar sin aniquilación.** El temple permite que un
   bando abandone la lucha.
7. **El ritmo sale de los comportamientos.** Cada comportamiento de combate se
   agota naturalmente, y ese momento es el corte de escena.

## 4. El tablero y el peligro

### Reglas existentes que se conservan

- Un actor amenaza las casillas con las que tiene contacto cuerpo a cuerpo,
  respetando muros, esquinas y alturas.
- Salir del contacto de un enemigo le da una oportunidad de atacar. Si
  acierta, el movimiento se detiene. Por eso dos actores en contacto
  **quedan trabados**: irse cuesta.
- Cada actor tiene una sola reacción por pulso.
- La simulación avanza en pulsos simultáneos.

### El mapa de peligro: una inundación con tiempos

Cada bando lee el tablero como una **inundación**. Desde cada enemigo que
conoce, la inundación se expande casilla por casilla por los caminos que ese
enemigo puede recorrer. Cada casilla guarda **cuántos pulsos tarda cada
enemigo en llegar a poder atacarla**. El mismo cálculo, hecho desde los
aliados, dice cuánto tarda el apoyo propio.

El peligro existe desde que se ve al enemigo, no desde que está al alcance.
Un grupo puede razonar: «si nos quedamos en lo abierto, en cuatro pulsos nos
rodean; si vamos al paso, que está a dos pulsos, los frenamos en la línea».

### La zona de control frena la inundación, hasta su capacidad

Cuando la inundación enemiga entra en una casilla que un aliado alcanza, se
detiene ahí: el enemigo puede llegar a esa casilla, pero no seguir más allá
sin trabarse o arriesgar el ataque de reacción.

Un defensor, sin embargo, frena a uno solo por pulso. Si un solo actor cubre
tres casillas de entrada, dos enemigos pueden pasar mientras él se ocupa del
primero. Por eso la inundación solo se detiene en las casillas que tienen un
defensor propio disponible. Las casillas de entrada que sobran son
**brechas**, y la inundación sigue de largo por ellas.

```text
Paso angosto (1 entrada, 1 defensor)      Pasillo de 3 (3 entradas, 1 defensor)

#############                             ###########
eeeeexA......                             eee x . . .
#############                             eee x A . .  ← dos entradas sin
                                          eee x . . .     defensor: brechas
La inundación se frena en x.              ###########
```

### Lo que se lee del mapa

| Lectura | Qué significa |
|---|---|
| **Atacantes simultáneos** | Desde cuántas casillas distintas alcanzadas por la inundación enemiga se puede atacar a un actor. En un paso angosto es 1; en campo abierto, hasta 8. |
| **Brecha** | La inundación enemiga llega a algo que el bando quiere proteger (la retaguardia, un caído, el jefe) sin ser frenada. |
| **Frente** | Las casillas donde la llegada enemiga y la propia se encuentran. |
| **Apertura** | Una casilla en contacto con un enemigo a la que llegamos antes que su apoyo. |

El mapa supone que cada enemigo puede ir a cualquier lado, pero cada uno
solo puede estar en un lugar. Las lecturas cuentan **enemigos distintos**, no
casillas sumadas, para que todo no parezca igual de peligroso. Cuánto riesgo
se acepta lo decide el comportamiento.

El mapa es una foto de las posibilidades. Para elegir una posición, el
comportamiento lo evalúa sobre las casillas a las que piensa ir, no sobre las
actuales.

## 5. Notas tácticas del escenario

Al generar el escenario, el generador deja **notas** sobre lo que construyó.
Amplían las pistas de información contextual de la
[base de encuentros](./encuentros-espacio-planes-y-sistemas.md#8-información-contextual):
no ocupan lugar, no bloquean y no se recogen.

| Nota | Qué dice |
|---|---|
| **Paso** | Estas casillas forman un paso entre dos espacios. Su **ancho** es la cantidad de defensores que hace falta para cerrarlo. |
| **Rodeo** | Otro paso une los mismos espacios. Cerrar uno no alcanza: el rival puede dar la vuelta. |

La división de trabajo es:

- **Las notas dicen qué ofrece el lugar.** Responden «¿dónde buscar?».
- **El mapa de peligro dice qué pasa ahora con las fichas.** Responde «¿sirve
  ahora?».

Una nota nunca autoriza una acción. Un paso puede estar ocupado o ya
desbordado; siempre se consulta el mapa. Las notas de bordes peligrosos,
alturas y direcciones se agregan cuando existan reglas que las usen.

## 6. Comportamientos

### Estructura

Cada comportamiento tiene:

- **Intención y motivo.** Lo que el bando quiere y el hecho del tablero que
  lo lleva a quererlo («somos menos y hay un paso cerca»).
- **Participantes y papeles.** Quiénes participan y qué hace cada uno.
- **Fases internas.** En los de combate: **tensión** (tomar posiciones,
  medirse), **choque** (el intento) y **desenlace** (cómo terminó). Son
  lógica del comportamiento, no sistemas nuevos.
- **Combustible.** Cuánto dura un comportamiento de combate. Se gasta con
  cada pulso y más rápido en contacto. Cuando se agota, el comportamiento
  termina aunque no haya llegado a su desenlace. Los genéricos no tienen
  combustible: duran mientras su cometido siga vigente.
- **Desenlaces reconocibles.** Cada comportamiento de combate tiene formas
  típicas de salir bien y de salir mal.

### Cuándo elige el plan

El plan de un bando elige un comportamiento de combate:

1. al empezar el combate, cuando ve por primera vez al enemigo;
2. cuando su comportamiento se agota o llega a su desenlace;
3. **en respuesta**, cuando el otro bando inicia un comportamiento nuevo;
4. cuando cae uno de los suyos.

La respuesta ocurre una sola vez por comportamiento rival, y solo si otro
comportamiento propio resulta claramente mejor que el actual. Así se evita el
ida y vuelta de cambios en cada pulso.

Los comportamientos genéricos se revisan en cada pulso, como hasta ahora: el
plan cambia de explorar a combatir, o de combatir a evacuar, en cuanto cambia
la situación.

### Cómo elige: imaginar los comportamientos

El plan le pregunta a cada comportamiento de combate qué haría y cuánto vale.
Cada uno busca su motivo en el tablero; si no lo encuentra, no se ofrece. Si
lo encuentra, imagina su ejecución (dónde se pararía cada uno) y la evalúa con
el mapa de peligro. Es lo que el diseño general llama «imaginar y elegir un
plan».

Si ninguno tiene motivo, el plan usa el comportamiento genérico de combatir.

## 7. Los cuatro comportamientos de combate de la primera prueba

### Juntos

> Hermandad. Resistir hombro con hombro.

- **Motivo:** el bando es menos, o igual, y hay un paso (o una posición) donde
  la inundación enemiga se frena y llegamos antes que ellos.
- **Ejecución:** cada participante ocupa una casilla de la línea, sin dejar
  entradas sin defensor. Si sobran participantes, quedan detrás como apoyo.
  Nadie persigue: atacan a quien entra a su alcance.
- **Tensión:** ocupar la línea mientras el rival se acerca.
- **Choque:** sostener la línea.
- **Desenlaces:**
  - *La línea aguanta*: el rival no pasa y su comportamiento se agota.
  - *Se rompe*: un enemigo atraviesa una brecha o cae un defensor y queda un
    hueco.
  - *Los rodean*: el rival llega por el rodeo.
- **Combustible:** largo.

### Cargar

> Audacia. El ímpetu como arma.

- **Motivo:** hay una apertura (llegamos a un enemigo antes que su apoyo) o
  el bando es localmente más numeroso.
- **Ejecución:** cada participante elige un blanco, prefiriendo las aperturas
  y repartiéndose para no dejar enemigos libres a su espalda.
- **Tensión:** si el rival también carga o se planta, primero se acercan
  hasta el borde de su alcance y **se miden** uno o dos pulsos antes de
  lanzarse.
- **Choque:** se lanzan juntos. El primer golpe que acierta cada uno tiene
  **impulso** y hace ceder al blanco.
- **Desenlaces:**
  - *Rompen*: el rival cede, cae o queda aislado.
  - *Se estrellan*: el rival aguanta y nadie cede.
  - *Uno queda solo*: un participante termina del otro lado, sin apoyo y con
    varios enemigos encima.
- **Combustible:** corto.

### Al caído

> Lealtad. A un compañero no se lo deja atrás.

- **Motivo:** un compañero está incapacitado (o herido y aislado) y los
  enemigos llegan a él antes, o casi al mismo tiempo, que el bando.
- **Ejecución:** uno o dos participantes van a buscarlo y lo cargan. Los
  demás se interponen entre el caído y los enemigos, en las casillas por
  donde llega la inundación. Después se repliegan con él hacia la
  retaguardia.
- **Tensión:** llegar a tiempo.
- **Choque:** recogerlo y sostener la cobertura.
- **Desenlaces:**
  - *Lo salvan*: lo sacan del alcance del enemigo.
  - *Llegan tarde*: el enemigo lo alcanza primero.
  - *Cae otro*: el rescatador también cae.
- **Combustible:** medio.

### Por el jefe

> Todo o nada. Si cae el jefe, caen todos.

- **Motivo:** hay un camino hacia el líder enemigo que llega antes que su
  cobertura, o la situación es desesperada y derribarlo puede quebrar al
  rival.
- **Ejecución:** todos buscan al líder enemigo por el camino donde menos los
  frena la zona de control, aunque eso los divida entre el paso y el rodeo.
  Solo atacan a otros si les cierran el camino.
- **Tensión:** abrirse camino.
- **Choque:** el asalto al jefe.
- **Desenlaces:**
  - *El jefe cae*: el bando rival tiene que chequear temple.
  - *El jefe aguanta*: el asalto se disuelve.
  - *Quedan expuestos*: el camino los dejó trabados y rodeados.
- **Combustible:** medio.

El **líder** de los defensores es el objetivo del ataque. El de los
atacantes es el actor jugador.

## 8. Resultados de un golpe

Herir deja de ser el único resultado. Cuando un golpe acierta:

| Situación | Resultado |
|---|---|
| Acierto amplio | **Herida**, como hasta ahora. |
| Acierto justo | El blanco **cede**: retrocede una casilla, alejándose del atacante. |
| Acierto justo, sin lugar para retroceder | **Herida**: el blanco está acorralado. |
| Golpe de carga con impulso | El blanco cede, y además se hiere si el acierto es amplio. |
| Ataque de reacción | El movimiento se detiene, y se hiere si el acierto es amplio. |

Ceder hace que un defensor pierda su casilla en la línea y que Juntos se
rompa sin que nadie esté herido. Las heridas siguen la escala existente:
herido, incapacitado y muerto.

## 9. Temple

Es el sistema de moral que la
[base de encuentros](./encuentros-espacio-planes-y-sistemas.md#progreso-y-repliegue)
dejó para diseñar junto con sus reglas.

### Cuándo se chequea

No se chequea temple hasta que pasa algo malo. Los hechos graves son:

- un compañero cae (incapacitado o muerto) a la vista;
- cae el líder del bando;
- el comportamiento de combate del bando termina en un desenlace malo;
- el propio actor recibe una herida.

### La cadena

El hecho grave hace chequear primero al más afectado: el herido, quien vio
caer al compañero desde más cerca o, si cae el líder, todo el bando.

- Si supera el chequeo, no pasa nada.
- Si falla, **duda** y obliga a chequear a cada compañero que lo vea. Cada
  actor chequea una sola vez por hecho.
- Si **todos** los actores capaces del bando dudan en esa cadena, el bando
  **se quiebra** y huye junto.

### La duda

La duda existe solo dentro de la cadena de chequeos de un hecho grave. Si el
bando no se quiebra, se sobrepone y no queda nada: nadie sigue dudando ni se
queda atrás. Se muestra como un momento («Sufan vacila»), no como un estado.

El combate no se vuelve más propenso a huir por acumular dudas. Cada momento
de miedo es una oportunidad para el desastre. Cuanto peor está el bando, más
cosas malas pasan, más chequeos hay y más difícil es superarlos por el
desgaste acumulado (heridas y hechos graves).

No existe la huida individual. Así se conserva a los compañeros del jugador
y se evita que un combate termine con cada uno corriendo por su lado.

### Probabilidad

Al principio del combate un chequeo se supera casi siempre, y que todo un
bando falle a la vez es muy raro. Se vuelve más probable con el desgaste:

- heridas propias;
- hechos graves acumulados por el bando durante el combate;
- inferioridad numérica visible;
- la pérdida del líder;
- menos compañeros en pie (con dos actores capaces, alcanza con que fallen
  dos).

La cercanía del líder propio ayuda a superarlo.

### El quiebre

- **Si se quiebran los atacantes**, el grupo inicia la retirada existente, con
  la evacuación de heridos y la decisión de abandono que ya tiene el juego.
- **Si se quiebran los defensores**, huyen hacia el borde del escenario más
  alejado de los atacantes y lo abandonan. Mientras huyen siguen provocando
  ataques de reacción.

> **Decisión provisional.** Si los defensores huyen todos y el objetivo
> sigue vivo, el encuentro termina con un desenlace nuevo, **huida del
> rival**: el grupo queda dueño del campo y el objetivo sobrevive y sigue en
> su lugar. Las heridas, muertes y capturas ya ocurridas se conservan.

## 10. Encuadres

Los momentos importantes de los comportamientos de combate se publican como
**encuadres**: datos neutrales que dicen qué está pasando, quién protagoniza y
cuánto importa. El backend no decide cómo se ven. La terminal los muestra con
texto, foco y pausas; otro frontend podría usar cámaras y animación.

### Momentos que se encuadran

| Momento | Ejemplo de texto |
|---|---|
| Situación inicial | «La banda de Kazir espera del otro lado del barranco». |
| Comportamiento iniciado, con su motivo | «Son más. Hazek, Nazur y Sufan cierran el paso, hombro con hombro». |
| Respuesta | «Ashur no busca el paso: va por Kazir». |
| Tensión | «Los dos grupos se miden en el borde del barranco». |
| Resultado de un choque | «Hazek cede un paso». «Nadin cae». |
| Desenlace del comportamiento | «La línea se rompe». «Llegaron tarde». |
| Duda | «Sufan vacila». |
| Quiebre | «La banda se dispersa». |

### Principios de montaje

Como la animación tiene sus principios, el montaje tiene los suyos. Estos
guían cómo cada frontend presenta los encuadres:

| Principio | Uso |
|---|---|
| **Anticipación** | El comportamiento se anuncia antes de que los actores se muevan. Su tensión es el momento de mirar. |
| **Plano de situación** | Al empezar se muestra el lugar y quién está, antes del conflicto. |
| **Reacción** | Una duda o una caída se muestran como reacción de quien la sufre o la ve. |
| **Puesta en escena** | Una sola cosa importante por vez. Si coinciden, se muestra la más importante. |
| **Pausa** | Después de un desenlace, un respiro antes del comportamiento siguiente. |
| **Remate** | El desenlace de un comportamiento y el quiebre tienen la pausa más larga. |

Las pausas de presentación no consumen pulsos. Lo que no forma parte de
ningún encuadre pasa rápido. El texto es breve, nombra a las personas y
sugiere sin explicar la regla.

## 11. Primera prueba jugable

Atacar a Kazir en su campamento. El escenario tiene un barranco que lo cruza
de norte a sur con dos pasos de ancho 2, y rocas en ambas orillas. Son dos
pasos y cada uno es rodeo del otro.

La prueba debería permitir observar:

- Los defensores, que son menos, ocupan un paso con Juntos antes de que el
  grupo llegue, y el grupo lee que hay un rodeo.
- Una carga que se estrella contra una línea completa y otra que rompe una
  línea con una brecha.
- Un compañero incapacitado que provoca Al caído, y si llegan a tiempo o no.
- Una duda visible antes de una herida, y un quiebre de bando al final de un
  combate largo.
- Que el jugador pueda contar después qué pasó en tres o cuatro frases, con
  nombres.

Las notas y el mapa de peligro pueden mostrarse con una ayuda visual de
desarrollo, para comprobarlos sin jugar el combate entero.

Los demás encuentros (Gorun, el rescate de Tamin, la copa, el palacio)
deben seguir jugándose igual que antes con los comportamientos genéricos.

## 12. Fuera de esta prueba

Quedan para ampliaciones posteriores:

- Atención y sorpresa, y el comportamiento **Emboscada**. Llegan con Rescatar
  y Robar.
- Los comportamientos **Desafío**, **Yo los detengo** y **Retirada
  voluntaria**.
- Actores que se apartan del comportamiento según sus Características: el
  impetuoso que carga antes, el leal que no abandona, el orgulloso que acepta
  un desafío.
- Derribar, desarmar, rendirse y capturar como resultados de un choque.
- Notas de bordes peligrosos, alturas, cobertura y direcciones.
- Decisiones del jugador durante el combate.
- Retratos o recuadros de impacto acompañando los encuadres.
- Aplicar los comportamientos de combate a Rescatar, Robar y los demás
  escenarios.

## 13. Ajustes al implementar

Al jugar partidas de diagnóstico, algunas reglas se precisaron. El detalle
técnico está en la
[sección 12 del contrato 13](../tecnica/acciones/13-combate-comportamientos-peligro-y-temple.md#12-resultado-de-la-implementación).

- **Juntos y el rodeo.** Al elegir dónde formar, la línea solo cuenta los
  huecos de frente. El rodeo no impide cerrar un paso: si el rival da la
  vuelta, la línea termina en *Los rodean*. Juntos no se elige si un rival ya
  cruzó a nuestro lado.
- **Cargar.** Solo se carga si alguien puede llegar al contacto antes de
  agotar el impulso. La carga se juzga entera: *Rompen* o *Se estrellan* se
  decide cuando ya golpearon todos los que tenían impulso.
- **Al caído.** No se acude a un caído que el rival ya tiene encima si nadie
  lo cubre: ahí ya es tarde.
- **Un pulso de gracia.** Lo que ya pasaba cuando un comportamiento empezó es
  su motivo, no su desenlace. *Expuestos*, *La línea se rompe*, *Los rodean* y
  *Llegan tarde* se juzgan desde el pulso siguiente.
- **Heridas y temple.** Una herida obliga a chequear temple a quien la
  recibe, pero no suma al desgaste acumulado del bando. Las caídas, el líder
  y los desenlaces malos sí suman.
- **Dispersión.** Si los defensores quebrados se llevan a su jefe caído
  fuera del campamento, el rival también queda disperso.


## 14. Segunda iteración: posición, contacto y episodios (propuesta)

> Propuesta del 2026-12-06, posterior a la primera prueba jugable. Pendiente
> de revisión del usuario.

### Lo que mostró la prueba

- Hasta tener un motivo de combate, cada actor camina por su ruta más corta.
  Todos eligen la misma ruta y avanzan **en fila**.
- El peligro se lee recién cuando hay un motivo, y para entonces el rival ya
  está a distancia de carga. No queda tiempo para acomodarse.
- Cargar asigna a cada actor un enemigo, pero no una casilla desde donde
  atacarlo. Si esa casilla está tapada, el actor espera atrás.
- El combustible se gasta caminando. La carga se agota justo al chocar.
- La pausa congela el tablero entero y luego todos se mueven de golpe. Se lee
  como un hipo, no como tensión.

### Principio: la forma sale de la evaluación

No hay formaciones programadas. Cada bando busca las casillas donde **menos
lo pueden atacar** sin dejar de hacer lo que quiere hacer. El frente, el
círculo o la línea en un paso son el resultado de esa búsqueda, no una regla:

- En campo abierto frente a un rival que viene de un lado, ponerse hombro con
  hombro es lo que menos expone: cada uno cubre el costado del otro. Sale un
  frente.
- Rodeados, lo que menos expone es cerrarse: sale un círculo.
- Junto a un paso, ocupar el paso es lo que menos expone: sale la línea de
  Juntos.

### Exposición

La **exposición** de una disposición imaginada es cuánto la puede atacar el
rival. Se calcula sobre el mapa de peligro, con las casillas a las que el
bando piensa ir:

- Por cada actor propio, cuántos enemigos distintos pueden atacarlo dentro
  del horizonte. Los aliados al lado lo protegen, porque su zona de control
  frena al rival.
- Cada actor pesa según lo que vale protegerlo: el líder, un herido y un
  caído pesan más.
- Las brechas que dejan llegar al rival hasta lo protegido suman.

### Alerta: ver el peligro antes

Un bando entra en **alerta** cuando algún enemigo conocido puede llegar a
atacar a uno de los suyos dentro de un horizonte largo: más que lo que dura
una carga. Desde entonces, sus actores ya no caminan por la ruta más corta:

- **Avanzar en guardia:** cada pulso, cada actor elige entre quedarse o las
  casillas vecinas la que mejor combina acercarse al objetivo con no subir la
  exposición del bando. Así llegan desplegados.
- **Esperar en guardia:** quien no tiene apuro, como los defensores, se
  acomoda donde la exposición es menor y espera.

La alerta es un momento que se encuadra: «Ashur los ve venir».

### Contacto: nadie se queda atrás

Cuando un comportamiento busca el choque (Cargar, Por el jefe), reparte
**casillas de ataque**, no solo blancos:

- Las casillas de ataque son las libres en contacto con algún enemigo.
- Se reparten entre los actores según quién llega antes, sin repetir.
- Cada uno prefiere una casilla junto a su blanco. Si están todas ocupadas,
  toma otra junto a otro enemigo, aunque sea por el costado.
- Solo espera atrás quien no tiene ninguna casilla de ataque a su alcance.

### Episodios

El combustible da **duración** a cada comportamiento: es un episodio que el
jugador sigue de principio a fin.

- El combustible inicial cubre lo que el comportamiento necesita hacer. En
  Cargar, la llegada estimada al contacto más el choque. La carga no se agota
  caminando.
- Un episodio tiene tres tiempos:
  1. **Pensar:** el bando que decide queda en foco y se anuncia qué va a hacer.
  2. **Hacer:** los pulsos corren a ritmo parejo.
  3. **Respiro:** al terminar, una pausa breve antes del episodio siguiente.
- Si el rival responde, su respuesta es un episodio encadenado: se muestra
  inmediatamente después del anuncio del primero, con el mismo énfasis, y los
  dos se juegan juntos.

### Énfasis visual

En el tiempo de pensar:

- **Foco:** el mapa entero pasa a gris oscuro, salvo los actores que deciden y
  un poco del terreno alrededor. El color atrae la vista.
- **Rótulo:** junto a ellos, dentro del área que el jugador mira, aparece en
  un color llamativo el nombre del comportamiento: «¡Cargan!», «Al caído»,
  «Cierran el paso».
- **Indicación:** un símbolo de color dibuja cómo va a suceder:

| Comportamiento | Indicación |
|---|---|
| Cargar | Flechas rojas por donde se lanzan, hasta sus casillas de ataque. |
| Juntos | Las casillas de la línea marcadas en el color del bando. |
| Al caído | Una flecha hacia el caído y las casillas que cubren. |
| Por el jefe | Flechas hacia el jefe enemigo por el camino elegido. |
| Huir | Flechas hacia el borde. |
| Alerta | Un signo sobre quien ve venir al rival. |

- La respuesta del rival se muestra igual, a continuación, con su rótulo y su
  indicación.
- Mientras corre el episodio, el bando en foco conserva el color y el resto
  queda atenuado.

Las pausas solo ocurren al pensar y en el respiro, y siempre con este cambio
visual. Así la detención se lee como «están pensando», no como un tablero
congelado.

### Decisiones del 2026-12-06

- **El bando que no está en foco** sigue actuando en los mismos pulsos
  simultáneos. Queda atenuado mientras no interactúa con el comportamiento en
  foco. Si es objeto de ese comportamiento (el blanco de la carga, el jefe
  asaltado) y, sobre todo, si reacciona, conserva su color normal.
- **Juntos** se conserva como comportamiento, por su valor para el jugador:
  tiene su nombre, su anuncio y sus desenlaces. Su línea sale de la misma
  búsqueda de menor exposición que usan avanzar y esperar en guardia. No hay
  una evaluación aparte para los pasos.

### Ajustes al implementar la segunda iteración (2026-12-06)

- **Exposición como simultaneidad.** Con un horizonte de urgencia, alejarse
  siempre exponía menos y la disposición óptima era huir hacia una esquina.
  La exposición quedó medida como cuántos enemigos distintos pueden atacar a
  un actor **a la vez**: cuentan los ataques que llegan dentro de una
  ventana corta desde el primero. Alejarse corre todos los tiempos por igual
  y no cambia nada. Ocupar un paso sí, porque obliga al resto a rodear. Con
  eso, la línea frente al paso sale de la búsqueda.
- **El atacante siempre progresa.** Sumar exposición y distancia dejaba al
  grupo quieto frente al paso: acercarse lo exponía más de lo que valía
  avanzar, y el combate se bloqueaba. Ahora el atacante en guardia siempre
  da un paso hacia el contacto, y la exposición solo elige entre las
  casillas que progresan.
- **El frente sale de avanzar parejo.** Nadie se adelanta más de un paso al
  más rezagado que todavía puede avanzar. Los de adelante esperan o se
  corren de costado. El grupo deja de marchar en fila y avanza como una
  línea perpendicular a la marcha. Quien está trabado no frena al resto.
- **Rodeados en campo abierto.** Con tres o cuatro actores, cerrarse en
  campo abierto no baja la exposición: a cada uno le quedan más casillas
  libres que enemigos. El círculo solo aparece con espaldas cubiertas, como
  un barranco, un muro o una roca. Es una consecuencia del criterio, no una
  regla.

### Apoyo mutuo y empate (2026-12-06)

- **Los compañeros son pared.** Quien tiene compañeros al lado es más difícil
  de golpear. Cada compañero que también toca al atacante suma +1 a la
  defensa del blanco, sin máximo. El apoyo reduce los aciertos, pero no
  cambia si un acierto hiere. Un frente cerrado contra un borde o una roca
  deja menos lugares de ataque y peor acierto en cada uno. La exposición lo
  pondera, así que las líneas salen de la búsqueda.
- **Moverse en contacto es caro.** Cada rival pegado puede reaccionar. Las
  rutas lo cuentan como costo al salir de la casilla de partida.
- **El portador busca refugio.** Quien lleva a un caído se aleja hacia donde
  al rival más le cuesta llegar, por ejemplo detrás de los suyos.
- **Empate.** Si los dos bandos se miden a distancia y nadie la acorta, el
  juego se detiene y el jugador decide: retirarse, esperar o mandar la carga.
  Desde el 2026-12-09 se llama **inactividad** y no exige que se vean (ver
  abajo).
  La carga es una orden que la IA cumple, pero no se lanza desde demasiado
  lejos: primero se acerca hasta tener a alguien a alcance de carga.

### Duda sin estado y carga pareja (2026-12-06)

- **La duda no perdura.** Antes, quien fallaba un chequeo quedaba en duda
  hasta el comportamiento siguiente de su bando. En una pausa eso podía no
  llegar nunca, y el frente lo esperaba para siempre. Ahora la duda vive solo
  dentro de la cadena de un hecho grave.
- **La carga es una acción conjunta.** Quienes cargan se acompasan para
  golpear a la vez: nadie llega más de un pulso antes que el más lento. Es
  propio de la carga, no de todo movimiento. Por eso cargar es una conducta
  atípica y significativa. En el resto de las situaciones cada uno avanza a
  su gusto.
- **El empate es que nadie quiera combatir.** Un bando a la ofensiva (Cargar
  o Por el jefe) quiere combatir aunque aguarde a los suyos.
- **Idea para más adelante:** que el líder elija formaciones (línea, L) según
  lo que necesita el bando.

### Inactividad en lugar de empate (2026-12-09)

Pedido del usuario. El problema no es que los bandos queden parejos, sino que
**nadie toma la iniciativa**:

- Con la alarma dada, si ningún bando acorta la distancia ni sale a buscar al
  otro, el juego se detiene y el jugador decide: avanzar (la carga, que se
  acerca primero si están lejos), esperar o retirarse.
- **No hace falta que se vean.** Si el grupo se hace fuerte fuera de la vista y
  los defensores esperan en su sala, la situación es la misma: nadie da el
  primer paso. Antes no se ofrecía nada, porque se pedía que el grupo viera a
  los rivales.
- Si el grupo **no se anima** a entrar a un lugar, también es inactividad: le
  toca decidir al jugador.
- Si el grupo **quiere avanzar y no puede** (está trabado), no es inactividad:
  es un error del juego y se corrige.

### El intercambio de golpes (2026-12-06)

La postura ya no mide solo cuánto recibe el bando. Mide el **intercambio**
cuando el rival llega: los golpes que recibimos contra los que devolvemos.
Cada uno golpea una vez por pulso, y solo si toca a un atacante. Uno
adelantado que hace de pantalla recibe a varios y devuelve uno. En línea, cada
atacante queda tocando a más de los nuestros y cada uno tiene a quién
pegarle. La línea sale de ahí, sin programarla.

### El Juntos se reacomoda (2026-12-06)

La formación del Juntos no se fija al empezar. Cada pulso el grupo vuelve a
mirar dónde va a llegar la carga y corrige su línea. Llegar a la línea puede
implicar quedar en contacto: ese último paso no se castiga, porque es
justamente el que hay que dar. Con esto el rezagado camina hacia sus
compañeros en vez de quedarse quieto.

Próximo paso acordado: simplificar la IA del grupo en pasos explícitos.
1. Identificar de dónde viene el enemigo.
2. Elegir una formación; al principio, una línea.
3. Si hay un paso angosto cerca y alejado de la carga, apoyarse en él.

### La formación en pasos simples (2026-12-06)

El Juntos ya no busca la mejor de todas las disposiciones posibles. Sigue
tres pasos que se pueden leer en el tablero:

1. Mira de dónde viene el enemigo.
2. Forma una línea de cara a él. Quien no entra va a una segunda fila.
3. Elige dónde formar: donde está o contra un paso angosto al que llega
   antes que el rival. Gana el lugar donde pelean más de los nuestros por
   cada rival que puede pelear.

**El jefe** siempre está en la formación, en su lugar más seguro: la casilla
con menos lugares de ataque alrededor. En campo abierto suele ser el centro.
En la boca de un paso, la punta a la que llega una sola casilla del paso. Si
la línea se llena, va a la fila de atrás.

**Contracarga.** Cargar tiene una ventaja: el impulso. Si un rival se
adelanta y dos o más de los nuestros lo alcanzan antes que sus compañeros,
el grupo compara las dos opciones:

- recibir en formación vale lo mismo en el primer choque y en el siguiente;
- contracargar gana el primer choque con ventaja, y el siguiente se pelea en
  campo abierto.

Sin paso angosto, la contracarga suele ganar. Frente a un buen paso, solo si
llegan los tres sobre el adelantado.

**La línea no gira por poco.** Recuerda hacia dónde mira y solo gira si el
enemigo pasa a venir de otro lado.

### Carga y persecución (2026-12-06)

**La carga avanza en bloque.** Antes, cada uno corría a su casilla desde
donde estaba: el que estaba más cerca llegaba solo y lo bajaban. Ahora la
carga tiene tres momentos:

1. Se reúnen en línea de cara al enemigo.
2. Avanzan juntos, una casilla por vez. Por un vado pasan en columna y del
   otro lado se vuelven a formar.
3. A dos pasos, cada uno elige a quién golpear y entra con impulso.

Reunirse lleva tiempo, y ese tiempo es del defensor: puede formar su línea o
ganar un paso angosto. Por eso cargar es una decisión: acercarse
desordenado a un enemigo es peligroso.

**La persecución no se forma.** Cuando el rival huye (se quebró), o el
grupo se retira, se sale directo detrás de ellos. Es rápida y desordenada,
y si quien parecía huir resulta estar firme, los perseguidores llegan de a
uno y quedan solos. Es lo que les pasó a los persas en Platea.

Pendiente: un grupo en retirada todavía no puede darse vuelta y formar
contra sus perseguidores. Sin eso, el caso de Platea solo se da en parte.

## 15. Giros: lo que buscamos y lo que tenemos (notas para retomar)

Notas de una discusión del 2026-12-07 y 2026-12-08. No eligen un sistema:
juntan ideas y conceptos para cuando volvamos al tema.

### Lo que buscamos

Hoy el combate funciona como un balance estadístico: en muchos combates los
resultados se reparten de forma más o menos pareja y esperable. Lo que
buscamos es otra cosa. Como en Platea, en cada combate tiene que existir la
oportunidad de que todo se dé vuelta y cambie el curso de la historia.
Además, el giro tiene que poder leerse: si sale del azar, se siente como una
moneda al aire.

El giro tampoco ocurre una sola vez. César pierde en Dirraquio, Pompeyo
parece tener la guerra ganada, y en Farsalia se da vuelta. La ventaja va y
viene. Una variable que cruza un umbral explica un giro, pero no varios.

Lo que nos interesa es el porqué. No queremos identificar el elemento de una
batalla que produjo un giro e imitarlo con una mecánica. Queremos entender
el principio que gobierna esa dinámica, para poder armar muchos sistemas
distintos que lo sigan.

### Lo que muestra la historia

- **Platea combinó varias dinámicas legibles que se dispararon unas a
  otras.**
  1. El ejército persa, hecho de pueblos que no hablaban la misma lengua,
     estaba desorganizado.
  2. Los persas creyeron que los griegos habían huido, se confiaron y
     corrieron sin orden.
  3. Los espartanos fueron cabezas duras: no se retiraban sin antes
     consultar a sus compañeros, aun con el enemigo encima.
  4. La armadura pesada les permitía aguantar a muchos sin cansarse ni
     herirse.
  5. El pánico pasó en cascada de un grupo a otro.
  6. Los griegos persiguieron sin dar tiempo a reagruparse.
- **César en Farsalia logró el mismo efecto** con lanceros escondidos
  contra una caballería que no los esperaba.
- **En la mayoría de las batallas clásicas morían menos del 20% de los
  combatientes.** El desgaste casi nunca decidía. Un ejército que huía y
  lograba reagruparse podía volver a pelear muchas veces. Las batallas
  tenían más que ver con el posicionamiento que con la destrucción. Un juego
  de ejércitos masivos no necesitaría una mecánica para matar una unidad,
  sino una para que pierda cohesión, de golpe o en partes. Y la cohesión
  también se puede recuperar: los ejércitos se achican y se agrandan.
- **Para ganar hay que exponerse, y eso explica las esperas largas.** En
  Dirraquio, César y Pompeyo extendieron murallas por kilómetros para ganar
  posiciones desde donde tirar dardos. Respondían torre con torre más alta,
  y ninguno salía de su posición porque los dos temían al otro. Antes de
  Platea, griegos y persas esperaban, cada uno en el terreno donde era
  fuerte. Existe también la estrategia contraria: comprometerlo todo rápido
  y con fuerza, como la Blitzkrieg.
- **La tecnología cambia algunas dinámicas.** La Primera Guerra Mundial fue
  de desgaste, como dicen las leyes de Lanchester, y por eso las bajas
  superaron con creces el 20% histórico. Ya se anunciaba en las guerras
  napoleónicas y en la guerra civil estadounidense.

Con un puñado de combatientes no se dan las dinámicas de los ejércitos
masivos, pero hay dinámicas de pocos que se parecen. Hay que cuidarse de
tomar teorías que solo tengan una relación superficial con nuestro caso.

### Lo que producen las mecánicas actuales

Empezamos por el desgaste a propósito: era lo más rápido para ver el
combate funcionar.

- **El golpe es simétrico.** Las estadísticas son parecidas, así que cada
  intercambio vale casi lo mismo para los dos bandos, y el apoyo suma más
  número. Gana el que tiene más gente.
- **El temple amplifica al que va ganando.** Pierde puntos por heridas, por
  hechos graves acumulados y por la inferioridad numérica, que son medidas
  de "vas perdiendo". El quiebre confirma el resultado en vez de darlo
  vuelta. El único factor del momento es el líder (−4 si cae, +2 si está
  cerca), y por eso los combates del rescate se decidían por Ashur.
- **Nadie se equivoca.** La IA decide con el estado real, así que no hay
  creencias falsas, ni sorpresa, ni exceso de confianza.
- **No existe el orden como estado.** Correr, perseguir o cruzar un paso no
  desordena a nadie.
- **La cascada de duda no tiene estructura.** El bando es un solo bloque,
  la duda no deja rastro y el quiebre termina el combate: no hay fase de
  reagruparse o ser alcanzado.
- **Aprovechar la ventaja no cuesta nada.** Seguir golpeando no expone más
  que no golpear.

La contracarga mostró algo importante. Es casi la única mecánica de estado:
cuenta cómo estás parado en ese instante, no cuánto daño se juntó. Y fue lo
que dio vuelta los resultados del rescate, sobre todo cuando el choque
agarró a la banda cruzando el paso.

### Conceptos para considerar

Son candidatos, no decisiones.

- **Retroalimentación positiva y negativa** (Marc LeBlanc, GDC 1999; Salen y
  Zimmerman, *Rules of Play*).
  - Positiva: el que gana se escapa.
  - Negativa: la ventaja se gasta o se reinicia.
  - El tenis es un ejemplo: cada game empieza de cero y el deuce deja al
    borde de ganar.
- **Victoria por estado contra victoria por acumulación.** El jaque mate es
  un estado: se puede ganar con menos material.
- **Retroalimentación negativa con demora produce oscilación** (dinámica de
  sistemas; predadores y presas de Lotka-Volterra). Sin demora, el sistema
  se estabiliza. Con demora, se pasa de largo y vuelve. En la batalla, la
  demora puede ser la percepción: el que gana sigue actuando como si ganara
  cuando la situación ya cambió.
- **Aprovechar la ventaja expone.** La ventaja solo se cobra
  comprometiéndose: perseguir, extenderse, dejar la posición. Cada
  compromiso abre una oportunidad al otro.
- **Intransitividad** (piedra, papel o tijera; Shapley, 1964).
  - Cada postura tiene una respuesta, y comprometerse revela la propia.
  - Si cada uno responde a lo último del otro, la ventaja da vueltas.
  - Decide la vuelta siguiente quien todavía tiene una respuesta sin usar:
    la reserva.
  - La contracarga ya es un par así: la formación vence a la carga, y la
    carga vence a quien espera quieto.
- **Maniobra contra desgaste** (John Boyd, ciclo OODA). Se gana rompiendo la
  cohesión del otro con un desajuste entre lo que cree y lo que pasa, no
  destruyéndolo.
- **Fricción** (Clausewitz). Todo plan se degrada al ejecutarse, y más en
  grupos poco cohesionados.
- **Cohesión que se pierde y se recupera.** Es la variable que surge de la
  historia: se gasta al exponerse, se recupera al reagruparse, y la
  persecución decide si hay tiempo para recuperarla.

### Lecturas

- *Characteristics of Games* (Elias, Garfield y Gutschera): la ventaja que
  se acumula y los mecanismos de alcance desde la estructura del juego.
- *Rules of Play* (Salen y Zimmerman): sistemas y retroalimentación en
  juegos.
- David Sirlin, *Playing to Win*, y el concepto de "yomi": cómo la
  intransitividad y leer al rival hacen que una partida vaya y vuelva.
- Donella Meadows, *Thinking in Systems*: demoras, oscilación y bucles.
- Ardant du Picq, *Études sur le combat*: las batallas se deciden por efecto
  moral, y las bajas ocurren sobre todo en la huida.
- Juegos que modelan la cohesión: la serie *Great Battles of History* (GMT)
  y la huida en cadena de *Total War*.

### Cómo medirlo

En cada pulso de la simulación se mira qué bando va adelante, por número de
capaces y heridas. Después se cuenta cuántas veces cambia el bando que va
adelante a lo largo de un combate. Esperamos que hoy sea casi siempre cero o
uno. Un diseño con giros debería mostrar varios. Sirve como referencia para
comparar diseños, no como objetivo de balance.
