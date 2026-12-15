# Hoja de ruta: generación de escenarios por tipo

| Campo | Valor |
|---|---|
| Estado | Etapas 1 a 11 terminadas (la 5, con los PLAN-2026-063 a 066 y 068; la 7, con el 069 y el 074; la 8, con el 070; la 9, con el 071; la 10, con el 072; la 11, con el 073). El PLAN-2026-075 está implementado hasta su paso 9b; sus pruebas básicas y su prueba jugable quedan para después. Las etapas 14 y 17 están terminadas, con los PLAN-2026-077 y 080. La etapa 16 también, con el PLAN-2026-079. La etapa 13 también, con el PLAN-2026-076 |
| Fecha | 2026-12-09 |
| Diseño | [Encuentros: generación de escenarios por tipo](../diseno/encuentros-generacion-de-escenarios.md) |
| Contrato | [Contrato técnico 15](../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md) |

La generación pasa de recetas fijas por objetivo a escenarios por tipo,
deducidos del mundo. Se hace en seis etapas, más las etapas 7 a 17 que se pidieron después (agua, ciudad, gran puerto, fuerte, muebles, relieve, río, vigilancia, gente, crímenes y hora del día); la quinta, en cuatro planes. **Cada una deja el juego jugable**
y se puede probar antes de seguir.

Siguiendo la [metodología](../metodologia-desarrollo.md#4-ciclo-incremental),
cada plan se escribe con detalle cuando la etapa anterior está jugada.

## Etapas

| Plan | Etapa | Qué cambia para el jugador | Depende de |
|---|---|---|---|
| [PLAN-2026-059](./completados/2026-12-09-59-separar-receta-del-encuentro.md) (completado) | 1. Receta separada | Nada: el terreno sale idéntico. | — |
| [PLAN-2026-060](./completados/2026-12-09-60-tipo-y-semilla-del-lugar.md) (completado) | 2. Tipo y semilla del lugar | Zarabad pasa a ser un palacio, como Nuris. El mismo lugar se ve igual durante la partida. Los descampados estrenan su receta. Gorun pelea sin sus eventos. | 059 |
| [PLAN-2026-061](./completados/2026-12-09-61-vigilancia-sacada-del-terreno.md) (completado) | 3. Vigilancia sacada del terreno | Todo encuentro con guardias empieza sin alarma y con guardias en puestos; en Zarabad ya no te ven venir. | 060 |
| [PLAN-2026-062](./completados/2026-12-09-62-participantes-deducidos.md) (completado) | 4. Participantes deducidos | Se puede atacar, rescatar o robar a cualquiera; quién defiende sale de las relaciones. Desaparece `encounters.ron`. | 061 |
| [PLAN-2026-063](./completados/2026-12-09-63-calles-y-palacio.md) (completado) | 5a. Calles y palacio | Nuris y Zarabad estrenan calles con manzanas y un palacio con patio, tres entradas (principal, servicio y alcantarilla), primer piso y subsuelo. | 062 |
| [PLAN-2026-068](./completados/2026-12-09-68-guardia-segun-la-fortuna.md) (completado) | 5a bis. La guardia según la fortuna | Los defensores se reparten por roles (entradas, junto al jefe, tesoro, calabozo). Un jefe con tesoro suma guardias y sirvientes genéricos. Los sirvientes ven y dan la alarma. Absorbe la etapa 6 (presentes). | 063 |
| [PLAN-2026-064](./completados/2026-12-12-64-ladera-y-campamento.md) (completado) | 5b. Ladera y campamento | Kazir y Tamin están en un campamento en el centro de una ladera, al que se llega desde cualquier borde. La terminal muestra mapas grandes. | 063 |
| [PLAN-2026-065](./completados/2026-12-12-65-bosque-costa-ribera-pantano.md) (completado) | 5c. Bosque, costa, ribera y pantano | Cada uno con su receta y su campamento. | 064 |
| [PLAN-2026-066](./completados/2026-12-12-66-retiro-de-los-escenarios-viejos.md) (completado) | 5d. Retiro de los escenarios viejos | Nada en el juego: las recetas viejas pasan a `docs/referencia/` y las pruebas usan cuatro mapas fijos dibujados en texto. | 065 |
| [PLAN-2026-069](./completados/2026-12-12-69-agua-con-profundidad.md) (completado) | 7. Agua con profundidad | El agua baja se camina y la honda no. La terminal dibuja el agua con los patrones del mapa, con olas en el mar y corriente en el río. | 066 |
| [PLAN-2026-074](./completados/2026-12-13-74-campamento-segun-su-jefe.md) (completado) | 7b. Campamento según su jefe | Foso o barranco solo si el jefe es `estratega`; si no, el campamento está sobre una loma a la que se sube por barrancas. Sin cerco. | 069 |
| [PLAN-2026-070](./completados/2026-12-13-70-ciudad.md) (completado) | 8. Ciudad | Las calles pasan a ser una ciudad con barrio viejo (callejuelas que forman un laberinto) o barrio ordenado. Las casas tienen interior. Junto al agua hay un muelle de madera o, en una ciudad, un puerto con espigones y barcos; la gente del mar espera junto al agua. El menú de desarrollo elige el escenario de los ataques. | 069 |
| [PLAN-2026-071](./completados/2026-12-13-71-gran-puerto.md) (completado) | 9. Gran puerto | Un asentamiento nuevo, como el palacio, en Naram, Til Azur, Talassia y Dar Nazir: un recinto con muro, portón y aduana, depósitos, malecón y dársenas con barcos grandes. Se pelea adentro si el blanco trabaja en el puerto. | 070 |
| [PLAN-2026-072](./completados/2026-12-13-72-fuerte.md) (completado) | 10. Fuerte | Un asentamiento nuevo, preparado para resistir un ejército, sobre el terreno del lugar: muralla con camino de ronda y torres, una puerta defendida, una poterna y una ciudadela defendible. | 070 |
| [PLAN-2026-073](./completados/2026-12-14-73-adornos.md) (completado) | 11. Muebles y plantas | Las casas, el palacio y los demás interiores tienen muebles; afuera, plantas y matorrales (los del campamento elevado). Elementos dibujados con un carácter. | 070 a 072 |
| [PLAN-2026-075](./pendientes/2026-12-14-75-ciudad-con-relieve.md) | 12. Ciudad con relieve | El barrio viejo tiene calles chuecas trazadas primero, casas más grandes que comparten paredes, pisos, terrazas por las que se camina y hasta 3 niveles unidos por escaleras; su muelle rodea casas sobre pilotes en una orilla quebrada. El barrio nuevo tiene manzanas llenas de lotes, con casas sueltas de todos los tamaños, jardines (algunos con tapia y pileta) y dos entradas; una plaza con fuente, casas con tienda y un amarradero de piedra con varadero. | 073 |
| [PLAN-2026-076](./completados/2026-12-15-76-rio-en-la-ciudad.md) (terminado) | 13. Río en la ciudad | Un río puede cruzar el barrio, con puentes; en un lugar `costero` y `fluvial` desemboca en el mar. En el barrio viejo, río y puentes zigzagueantes y hechos así nomás; en el barrio nuevo, prolijos. Después, el gran puerto de río (Esh Kadur, Ur Eshan). | 075 |
| [PLAN-2026-077](./completados/2026-12-14-77-gente-en-la-calle-y-vigilar-con-razon.md) | 14. Gente en la calle y vigilar con razón | Las calles tienen gente que anda por ahí, con su oficio, y la guardia de la ciudad patrulla de a dos. El gran puerto tiene trabajadores, y el fuerte, soldados fuera de guardia. Nadie da la alarma por ver al grupo sin una razón: en la calle, el grupo entra como cualquiera que pasa y el ataque empieza con su primer golpe. Alarman los actos y ser enemigo conocido. Quien ve violencia grita y huye, y la guardia acude. En el palacio, el fuerte y el campamento, todo sigue igual. Absorbe la etapa 15. | 075 |
| ~~PLAN-2026-078~~ | 15. Gente en la calle | Absorbido por el PLAN-2026-077: no se puede probar vigilar con razón sin gente en la calle ni guardia de la ciudad (usuario, 2026-12-14). | — |
| [PLAN-2026-080](./completados/2026-12-15-80-hora-del-dia.md) | 17. Hora del día | El encuentro pasa a una hora. Cada receta dice cuánta gente está y cuánta duerme en cada franja del día; los que duermen están en sus camas, y los guardias se turnan. | 077 |
| [PLAN-2026-079](./completados/2026-12-15-79-criminales-por-lugar.md) (completado) | 16. Criminales por lugar | Quien comete un crimen en un lugar y lo ven pasa a ser enemigo de quien lo gobierna: ahí, la guardia de la ciudad lo reconoce y da la alarma al verlo. | 077 |
| ~~PLAN-2026-067~~ | 6. Presentes | Absorbido por el PLAN-2026-068: los sirvientes, con nombre o genéricos, van a sus tareas, ven, dan la alarma y huyen. | — |

### 1. Receta separada

- La receta deja un `Plano` y el resto de la construcción lo usa, sin saber qué
  receta lo hizo.
- Las ocho recetas actuales se reescriben con las herramientas de dibujo,
  donde el resultado queda idéntico.
- La colocación actual se mueve a su módulo, sin cambios.
- Una prueba de huellas fija el resultado actual antes de mover código, y
  tiene que seguir pasando al final.

### 2. Tipo y semilla del lugar

- `TipoEscenario` reemplaza a `Escenario`, deducido con las tablas del
  contrato (4.2).
- La partida guarda su semilla, y la semilla del lugar sale de ella y de la
  clave del lugar (4.3).
- Hasta la etapa 5, cada tipo usa la receta actual más parecida (tabla de
  4.5). La ribera y el pantano usan la de la playa.
- El descampado no tiene ninguna parecida y estrena su receta nueva, la más
  simple: terreno abierto con obstáculos sueltos.
- El recinto y DosAlturas dejan de salir en el juego. Las pruebas los siguen
  usando hasta la etapa 5.
- `encounters.ron` pierde el campo `escenario`. Sus listas de objetivos y
  defensores siguen hasta la etapa 4.
- Gorun vive en la Costa Ámbar: deja de pelear en el recinto, y sus eventos
  pierden los puntos que piden. Los eventos pasan a `content/demos/gorun/`, y
  las pruebas que los usaban definen sus propios eventos de prueba.
- Las pruebas del combate pasan a usar escenarios fijos de prueba.

### 3. Vigilancia sacada del terreno

- El análisis (4.6) produce puestos, rondas, el lugar del jefe y el lugar
  resguardado. Se borra `puestos_de_guardia`.
- El grupo empieza conociendo solo lo que ve desde la entrada.
- Antes de cerrar, el barrido de escenarios compara los desenlaces con los de
  la etapa 2: con puestos en todos lados, los ataques van a empezar
  infiltrándose y eso puede cambiar mucho los resultados.

### 4. Participantes deducidos

- Misiones posibles, responsable y reglas de presencia (4.1, 4.7) y
  colocación por papel (4.8).
- Contenido: `GuardiaDe`, `guerrero` y los cambios de la sección 5.4 del
  contrato.
- Se borra `encounters.ron` y su carga.
- Disciplina (diseño 3.5): `disciplinado` en el contenido; los defensores sin
  disciplina deambulan, se distraen y miran para otro lado. La espera antes de
  «sin paso oculto» se ajusta a eso.
- Los presentes todavía no se agregan.

### 5. Recetas nuevas

Se hace en cuatro planes, por lo que se juega (contrato 15, 4.5). Cada uno deja
jugables los lugares que cambia. Las formas son las de la sección 4 del
diseño, con el palacio y el campamento que revisó el usuario.

- **5a. Calles y palacio.**
  - Calles con manzanas, calles, callejones y una plaza.
  - El palacio tiene un patio expuesto, alas con galerías y una sala de
    honor a la que se llega por varios caminos.
  - Tres entradas: principal, servicio y alcantarilla.
  - Tres niveles: primer piso, planta baja y subsuelo con calabozo.
  - Estrena los niveles del plano y las herramientas de muros, puertas y
    espacios apilados.
- **5b. Ladera y campamento.**
  - El campamento queda en el centro de un mapa más grande, con una barrera
    y dos o tres pasos.
  - La entrada del grupo puede quedar en cualquier borde.
  - Se revisa en la terminal que los mapas grandes se vean y se recorran
    bien.
- **5c. Bosque, costa, ribera y pantano.** Cada terreno tiene su receta, y
  el campamento se apoya en cada uno con la barrera que le corresponde.
- **5d. Retiro.**
  - Las recetas actuales salen del código, también de las pruebas, que pasan
    a usar planos dibujados en la propia prueba (contrato, 8.3).
  - Antes de borrarlas, se guardan como referencia en
    `docs/referencia/escenarios-viejos/`: el archivo tal como quedó y un
    dibujo en texto de cada mapa. Fuera de los crates no se compilan.
- La receta del descampado ya existe y se ajusta si la revisión lo pide.

### 6. Presentes

- Requiere antes un diseño: qué hace en el encuentro alguien que no pelea, cómo
  lo trata la IA y cómo lo ve el jugador. Es el primer paso hacia los terceros
  y las facciones.

### 7. Agua con profundidad

Detallada en el [PLAN-2026-069](./completados/2026-12-12-69-agua-con-profundidad.md).

### 8. Ciudad

Pedida por el usuario el 2026-12-12. Rehace la receta de calles.

- **Escala:** ciudades chicas o medianas, como las primeras polis griegas o
  Roma en sus comienzos, del orden de treinta manzanas y no todas iguales.
  Pueden ser lujosas, pero no se planificaron desde el principio, así que
  muchas calles no están alineadas. Las metrópolis con bulevares y edificios
  de departamentos quedan para un plan futuro.
- **Barrios** (decidido el 2026-12-13): el tamaño del lugar es una
  característica (`pueblo`, `villa`, `ciudadela`, `ciudad`). Todos tienen
  barrio viejo; solo una ciudad tiene además barrio ordenado, y cuál toca lo
  decide el contexto (un responsable con dinero, el ordenado).
  - **Barrio viejo:** se arman primero las casas, y las calles son el espacio
    que queda entre ellas. Quedan callejuelas intrincadas, como un
    laberinto.
  - **Barrio ordenado:** calles anchas por donde pasan los carros.
- **Casas con interior:** la mayoría de las puertas están cerradas, pero
  dentro de una casa también puede pasar algo.
- **Agua:** junto al mar o a un río, un pueblo, una villa o una ciudadela
  tienen un muelle de madera puesto donde se pudo; una ciudad, un puerto de
  piedra con una entrada ancha para la carga.
- **Muralla** (`fortificado`): una ciudad fortificada tiene muralla, pero
  por ahora no aparece en el tablero, porque el grupo no actúa sobre ella.
  Entra el día que el grupo, enemigo de la ciudad, tenga que escalarla.

### 9. Gran puerto

- Es un asentamiento propio, como el palacio, y ocupa la mayor parte del
  tablero.
- Es un puerto bien hecho, de ladrillo o adoquín: malecón amplio, dársenas,
  grúas grandes y lugares de carga y descarga.
- Pegados a él hay edificios de aduana, depósitos de mercadería y una calle
  muy ancha para los carros cargados, todo prolijo y recto. Alrededor hay
  barrio viejo: la gente con dinero no quiere el gran puerto al lado
  (decidido el 2026-12-13).
- Lo usa un lugar con la característica nueva `granPuerto` (Naram, Til
  Azur, Talassia y Dar Nazir) cuando el blanco o su custodio trabaja en el
  puerto: `navegante`, `pescador`, `aduanero` o `estibador` (decidido el
  2026-12-13).
- El recinto está cerrado por un muro con portón; se entra también por un
  depósito o por una alcantarilla. El navegante espera en el muelle, junto a
  su barco. El detalle está en el diseño, 4.2.

### 10. Fuerte

- Es un asentamiento nuevo, que se marca con una característica propia y no
  con `fortificado`, que solo dice que el lugar tiene muralla. Como `fuerte`
  ya es una característica de actor, se propone `fortaleza`.
- Tiene la forma de un lugar preparado para resistir un ejército:
  - muralla gruesa con camino de ronda y torres salientes;
  - una sola puerta entre torres, con su pasillo;
  - patio, cuarteles y depósitos;
  - una ciudadela en lo alto, con terrazas al estilo zigurat.
- El estilo es sumerio o asirio, aunque comparte rasgos con el castillo
  medieval.
- Un fuerte que además es `fortificado` es más grande y más complejo, con
  murallas más anchas.
- Los asedios y la IA de la defensa quedan fuera: el plan arma el tablero.
- Decidido el 2026-12-13: se pelea adentro si el blanco o su custodio
  gobierna el lugar o tiene gente propia en él; el fuerte va sobre el
  terreno del lugar, como el campamento; además de la puerta hay una
  poterna. Todavía no hay lugares con `fortaleza`: el usuario los va a
  agregar en lugares de importancia geopolítica. El detalle está en el
  diseño, 4.2.

### 11. Muebles y plantas

- Los interiores dejan de estar vacíos: las casas, el palacio y también el
  gran puerto y el fuerte.
- Los muebles se dibujan con caracteres y símbolos Unicode: jarrones con
  plantas, cortinas, estanterías, cocinas, fogatas, camas y ventanas.
- Afuera, plantas y matorrales con su carácter, en vez de bloques macizos.
  El campamento elevado suma matorrales alrededor de la loma, como una
  muralla baja.
- Son elementos del tablero (`ElementoLocal`), como las puertas: el plan
  decide cuáles tapan el paso o la vista y cuáles solo se ven.

### 12. Ciudad con relieve

Pedida por el usuario el 2026-12-13, después de probar la ciudad; va al final
del proceso, con los muebles ya hechos. El detalle está en el diseño, en
«Ciudad con relieve», y las medidas en el contrato 15, 4.5 («Plan 075»).

- **Barrio viejo:** primero las calles y los callejones, chuecos y a veces en
  diagonal; después, las casas en lo que queda. Hay menos casas, más grandes
  y con paredes compartidas, con un par de habitaciones y a veces más de una
  entrada. Algunas tienen pisos, y muchas tienen una escalera a la terraza;
  las terrazas vecinas se caminan de corrido. El barrio puede estar en hasta
  3 niveles, unidos por escaleras chuecas. Su muelle ocupa casi toda una
  orilla quebrada (en L o en zigzag) y rodea casas sobre pilotes.
- **Barrio nuevo:** calles más anchas y empedradas, sin llegar a ser una
  cuadrícula. Como en el viejo, primero las calles y después todo se llena,
  a la manera de Atenas: cada manzana tiene dos hileras de lotes, espalda
  con espalda, y cada lote es mitad casa y mitad jardín, con la casa sobre
  la calle y el jardín en el fondo. Las casas son chicas, medianas o
  casonas, una al lado de la otra pero sin paredes compartidas, con un
  pasillo entre ellas, una entrada de dos puertas y otra de servicio;
  algunos jardines tienen tapia o pileta, y las casonas cruzan la manzana.
  La plaza grande tiene una fuente y bancos, y casas con tienda alrededor;
  entre las casas quedan de 1 a 3 placitas, y las calles anchas tienen
  árboles y faroles. Hay pocos cambios de nivel. En vez de puerto, tiene un
  amarradero de piedra con barcos en fila y un varadero, o un muelle chico
  y recto. (Segunda vuelta pedida por el usuario el 2026-12-14, después de
  probar la primera; tercera vuelta, el mismo día, después de probar la
  segunda.)
- **Tablero:** se agranda solo lo necesario para que quepan casas donde se
  pueda pelear adentro. El barrio nuevo necesita más: la mitad de cada lote
  es jardín.
- **Fuera del plan:** trepar y saltar, y los barcos dibujados.
- **Qué entra en el tablero** (decidido el 2026-12-13): las reglas del
  lugar siguen (puerto en una ciudad, muelle en lo demás). Lo nuevo es
  decidir qué parte del asentamiento entra en el tablero: si el combate pasa
  en el puerto, pasa en el barrio viejo, donde está el puerto.

### 13. Río en la ciudad

Pedida por el usuario el 2026-12-14, mientras se hacía la ciudad con relieve.
El detalle está en el diseño, en «Río en la ciudad», y la propuesta, en el
[plan](./completados/2026-12-15-76-rio-en-la-ciudad.md).

- Un lugar `fluvial` tiene un río que cruza el barrio en vez de correr por un
  borde. Si además es `costero`, el río desemboca en el mar, que sigue con
  su orilla (quebrada en el barrio viejo).
- Las calles cruzan el río por puentes; las dos orillas tienen que quedar
  unidas.
- El río y los puentes son distintos según el barrio: en el viejo,
  zigzagueantes y hechos así nomás; en el nuevo, prolijos.
- Sobre este plan va después el gran puerto de río (Esh Kadur, Ur Eshan),
  pendiente desde el PLAN-2026-071.

### 14. Gente en la calle y vigilar con razón

Pedidas por el usuario el 2026-12-14. Al principio eran dos etapas, la 14
y la 15. El usuario las juntó ese mismo día, porque no se puede probar la
vigilancia con razón sin gente en la calle ni guardia de la ciudad. El
detalle está en el diseño, en 3.5 ter y 3.5 quater, y en el contrato 15,
4.16.

- **Primero, la gente y la guardia de la ciudad.**
  - Gente genérica, sin nombre, con un oficio según el barrio y el lugar.
    Camina por la calle y la plaza o se queda en un lugar.
  - Son pocos, por el costo del combate, y son los primeros que se
    descartan si no entran todas las fichas.
  - La guardia de la ciudad patrulla de a dos: pocos en el barrio viejo y
    más en el nuevo. Solo existe si alguien gobierna el lugar.
  - La gente no da la alarma por ver al grupo. Si ve violencia, grita y
    huye, y su grito alerta a los guardias. La guardia de la ciudad acude
    a la pelea.
- **Después, la regla de las razones para todos.**
  - Ver al grupo da la alarma solo a quien tiene una razón: que el grupo
    esté donde no debería (un palacio, un fuerte, un campamento, una casa
    ajena), o que alguien del grupo sea enemigo del jefe o de quien
    gobierna el lugar.
  - Los actos siempre alarman: un golpe, una herida, un robo, abrir el
    encierro de un prisionero.
  - En la calle, sin razón, el grupo entra sin esconderse y el ataque
    empieza por sorpresa con su primer golpe.
  - El palacio, el fuerte y el campamento siguen como están.
- **Por último, el gran puerto y el fuerte:** trabajadores en el gran
  puerto y soldados fuera de guardia en el fuerte.
- **Hasta la etapa 17, todo pasa a pleno día.**
- **Queda para más adelante:** una IA de la gente más rica (mirar, hacer
  justicia por mano propia, buscar a la guardia, reconocer al grupo
  después) y los criminales buscados (etapa 16).

### 15. Gente en la calle

Absorbida por la etapa 14 (PLAN-2026-077), por pedido del usuario el
2026-12-14.

### 16. Criminales por lugar

Pedida por el usuario el 2026-12-14. La propuesta está en el
[plan](./completados/2026-12-15-79-criminales-por-lugar.md) y en el diseño,
3.5 sexies. Es una versión simple, para tirar cuando haya moralidades según
las culturas y reinos (usuario, 2026-12-15).

- En una época antigua, ser criminal no es universal: quien comete un
  crimen en un lugar, y lo ven, pasa a ser buscado en ese lugar.
- Ser buscado es ser enemigo de quien gobierna el lugar, la razón 3 para
  vigilar (etapa 14): su guardia desconfía del grupo apenas lo ve.
- Más adelante, disfraces y apariencias para pasar desapercibido.

### 17. Hora del día

Pedida por el usuario el 2026-12-14. El detalle está en el diseño, en
3.5 quinquies.

- El encuentro tiene una hora. Cada receta dice, por franja del día,
  cuántos genéricos están y cuántos duermen.
- Los que duermen están en una cama de su lugar, no ven y se despiertan
  con gritos o ruido. Los que no están, no se ponen.
- Los guardias se turnan: siempre hay alguno despierto, también la guardia
  de la ciudad.
- Después: la luz y elegir la hora del ataque.

## Cierre

Cada plan se cierra con su prueba jugable y se archiva al terminar, según la
[definición de terminado](../metodologia-desarrollo.md#8-definición-de-terminado).
Al terminar la etapa 4, el contrato 15 pasa a describir el código real de las
etapas 1 a 4, y el contrato 12 (sección 6) queda reemplazado. Al terminar la
etapa 5 (plan 066), no queda en el código nada de los escenarios viejos: solo
su copia de referencia.
