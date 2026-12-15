# Plan: el río en la ciudad

| Campo | Valor |
|---|---|
| ID | PLAN-2026-076 |
| Estado | Completado |
| Creado | 2026-12-15 |
| Actualizado | 2026-12-15 |

## Resultado buscado

En un lugar `fluvial`, el río ya no corre por un borde del tablero: cruza
el barrio de punta a punta, entre la entrada y la plaza, y para llegar al
blanco hay que pasar por un puente. Si el lugar además es `costero`, el río
desemboca en el mar. En el barrio viejo, el río zigzaguea y los puentes son
angostos y están donde la gente los necesitó. En el barrio nuevo, el río
corre derecho entre paseos de piedra, y los puentes son anchos y siguen a
las calles.

## Referencias

- Diseño: [4.1](../../diseno/encuentros-generacion-de-escenarios.md),
  «Río en la ciudad», y «Agua».
- Hoja de ruta: [etapa 13](../generacion-de-escenarios.md#13-río-en-la-ciudad).
- Contrato 15, 4.5 (las calles, la orilla y el agua agregada del plan 075),
  que este plan amplía.
- Depende del [PLAN-2026-075](../pendientes/2026-12-14-75-ciudad-con-relieve.md): usa
  sus barrios viejo y nuevo. Los pasos 10 y 11 del 075 (pruebas básicas y
  prueba jugable) siguen pendientes y no bloquean este plan.

## Decisiones del usuario

- **El pedido** (2026-12-14), mientras se hacía la ciudad con relieve: un
  río puede cruzar el barrio, con puentes; en un lugar `costero` y
  `fluvial` desemboca en el mar. En el barrio viejo, el río y los puentes
  son zigzagueantes y hechos así nomás; en el nuevo, prolijos.
- **El orden** (2026-12-14): 077, 080, 079 y 076.
- **Documentación primero;** el código, cuando la apruebe (2026-12-15).
- **La propuesta, aprobada** (2026-12-15): «Me gusta la propuesta,
  programala así».

## Propuesta

### Dónde hay río

- **En las calles,** barrio viejo y barrio nuevo, de un lugar `fluvial`.
- **Hoy, en el contenido:**
  - Nahal es una ciudadela `costero` y `fluvial`, con puerto: el río
    desemboca en el mar;
  - Nalume es una ciudadela `fluvial` con puerto: el río tiene amarre;
  - Tazar es una ciudadela `fluvial` sin amarre;
  - Esh Kadur y Ur Eshan son ciudades `fluvial` sin amarre, con barrio
    viejo y barrio nuevo.
- **El palacio, el gran puerto y el fuerte no cambian.** Hoy ninguno está
  en un lugar `fluvial`. Si algún día alguno lo está, su agua sigue en el
  borde, como ahora.
- **El bosque y la ribera tampoco:** ya tienen su río.

### El río

- **Cruza de sur a norte,** de un borde al otro, entre la entrada (al
  oeste) y la plaza (al este). Para llegar a la plaza hay que cruzarlo.
  Después, como todo el tablero, se gira al azar.
- **Es hondo y hundido,** como todo río: no se cruza a pie.
- **Mide de 3 a 4 casillas de ancho;** si el lugar es `caudaloso`, de 5 a
  7. También mide de 5 a 7 si tiene amarre y no da al mar, para que entren
  los barcos.
- **Corre hacia el mar** si lo hay; si no, hacia el norte o hacia el sur,
  al azar.
- **Sin mar,** el río entra por el borde sur y sale por el norte. Ya no hay
  agua en el borde norte.
- **Con mar,** el mar sigue al norte, con su orilla de siempre: quebrada en
  el barrio viejo y pareja en el nuevo. El río nace en el borde sur y
  desemboca en él; con la orilla en bahía, desemboca en la bahía.
- **Tamaño.** La tierra mide lo mismo que sin río, y el tablero suma el
  ancho del río y sus orillas: es la regla del agua agregada. Sin mar, el
  tablero ya no lleva las 12 a 16 filas de agua del norte, así que queda
  más chico que hoy.

### Barrio viejo

- **El río zigzaguea.** Cada 3 a 6 filas se corre 1 o 2 columnas, y su
  ancho cambia en una casilla de un tramo a otro: las orillas quedan
  desparejas.
- **Los puentes, primero.** Hay 2 o 3, angostos (de 1 o 2 casillas), en
  filas al azar, separados entre sí. No se alinean con las calles: las
  calles van hasta ellos.
  - La troncal va de la entrada a un puente, y de ese puente a la plaza.
  - De las dos cabeceras de cada puente sale una calle hasta la calle más
    cercana.
  - Las demás calles y callejones se trazan como hoy, y se cortan al
    llegar al agua.
- **Las casas llegan hasta el agua.** Muchas tienen la pared del fondo
  sobre el río, y algunos callejones terminan en la orilla.
- **Relieve.** El río corre siempre por lo más bajo, al nivel 1. Si cruza
  una meseta, la corta: queda un barranco de roca con el río al fondo. Un
  puente solo va donde las dos orillas están a la misma altura; sobre el
  barranco es un puente alto, a la altura de la meseta.
- **Con amarre y sin mar** (Nalume):
  - con `muelle`, una pasarela de tablas a lo largo de un tramo de la
    orilla, con barcos amarrados de costado;
  - con `puerto`, además, un malecón de piedra en otro tramo, con una grúa
    y barcos de costado.
- **Con mar,** el muelle o el puerto siguen en la costa, como hoy. En la
  boca del río, la pasarela de la costa lo cruza con un puente de tablas.

### Barrio nuevo

- **El río toma el lugar de una calle de norte a sur:** la más cercana al
  medio, entre la entrada y la plaza. Corre derecho.
- **Orillas prolijas:** a cada lado, un paseo de piedra de 1 o 2 casillas
  que es parte de la calle.
- **Los puentes siguen a las calles:** cada calle de este a oeste cruza el
  río por un puente recto, tan ancho como ella. Son 2 o 3.
- **Sin barranca.** Con río, el barrio nuevo queda llano: su barranca
  cruza todo el ancho, y el río tendría que bajarla.
- **Con amarre y sin mar:** barcos amarrados de costado contra un tramo
  del paseo, o un muelle chico de tablas. Hoy no hay ninguna ciudad así,
  pero sale de la misma regla.
- **Con mar,** el amarradero o el muelle chico siguen en la costa pareja.
  La calle de la costa cruza la boca del río por un puente ancho.

### La gente del mar y la gente junto al agua

- **El blanco que es gente del mar** (`navegante`, `pescador`) espera
  junto a su amarre. Si hay mar, como hoy. Si solo hay río, la plaza se
  abre sobre la orilla del río y el blanco espera en la pasarela o en el
  paseo.
- **La gente junto al agua** ya busca calles cerca de cualquier agua: con
  el río, anda también por sus orillas. No hace falta nada nuevo.

### Puentes y materiales

- Un puente es un piso sobre el agua, como las tablas del muelle, y se
  camina como una calle.
- Que sea de tablas o de piedra no se ve todavía: los materiales de piso
  llegan más adelante. Por ahora se distinguen por la forma: los del barrio
  viejo son angostos y están en cualquier lado; los del nuevo son anchos y
  siguen a las calles.

### Menú de desarrollo

Pedido por el usuario el 2026-12-15: el contenido no tiene una ciudad que
sea costera y fluvial a la vez, y probar desde el menú es más rápido. Estos
escenarios funcionan atacando en cualquier lugar.

- **El agua del escenario manda sobre la del lugar.** El escenario forzado
  pone y saca `costero`, `fluvial`, `puerto` y `muelle`, y el lugar ya no
  aporta los suyos.
  - Hoy solo pone `costero`. Desde el plan 075, el amarre sale de `puerto`
    y `muelle`, así que «muelle» puede salir como orilla pelada o como
    puerto, según dónde se ataque. Con este cambio, cada escenario es lo
    que dice en cualquier lugar.
- **Escenarios nuevos:**

  | Escenario | Agua |
  |---|---|
  | Calles, barrio viejo, río | `fluvial` |
  | Calles, barrio viejo, río con muelle | `fluvial`, `muelle` |
  | Calles, barrio viejo, río con puerto, blanco al agua | `fluvial`, `puerto` |
  | Calles, barrio viejo, río y mar, puerto | `costero`, `fluvial`, `puerto` |
  | Calles, barrio ordenado, río | `fluvial` |
  | Calles, barrio ordenado, río con muelle, blanco al agua | `fluvial`, `muelle` |
  | Calles, barrio ordenado, río y mar, puerto | `costero`, `fluvial`, `puerto` |

- **Los escenarios de ahora siguen,** con su agua completa:
  - «sin agua» no tiene nada;
  - «muelle» es `costero` y `muelle`;
  - «puerto» es `costero` y `puerto`.

## Alcance

### Incluido

- El río que cruza las calles, con mar o sin mar.
- Los puentes de cada barrio y las calles que llegan a ellos.
- El río que corta una meseta del barrio viejo.
- El amarre sobre el río cuando no hay mar, y la boca del río cuando lo
  hay.
- El blanco que espera junto al río.
- El menú de desarrollo: el agua forzada completa y los escenarios
  nuevos.

### No incluido

- **El gran puerto de río** (Esh Kadur, Ur Eshan): va en otro plan.
- **Nadar:** el río hondo sigue siendo una barrera.
- Vados en la ciudad.
- Casas sobre pilotes en el río: siguen solo en la costa.
- El material de los puentes y los barcos dibujados.
- El río en el palacio, el gran puerto y el fuerte.
- Dos ríos, o un río con islas.

## Precondiciones

- [x] La propuesta, aprobada por el usuario (2026-12-15).

## Pasos

1. [x] **El río en el plano de las calles:** su trazado sin mar y con mar,
   su ancho, el agua y el tamaño del tablero.
2. [x] **Barrio viejo:** el río como agua dentro de la tierra (como la
   bahía), los puentes, las calles que llegan a ellos y el barranco en la
   meseta.
3. [x] **Barrio nuevo:** la calle del río, sus paseos y los puentes, sin
   barranca.
4. [x] **El amarre y el agua:**
   - la pasarela, el malecón y los barcos sobre el río;
   - la boca del río en la costa;
   - el blanco junto al río.
5. [x] **El menú de desarrollo:** el agua forzada completa y los
   escenarios nuevos.
6. [x] **Pruebas básicas:**
   - las calles con río se generan sin fallar, en los dos barrios, con mar
     y sin mar;
   - la plaza se alcanza desde la entrada: las dos orillas quedan unidas;
   - el río llega de borde a borde, o hasta el mar.
7. [x] **Prueba jugable del usuario,** con los escenarios del menú de
   desarrollo; si hace falta, también en Nahal, Nalume o Tazar.
8. [x] **Cierre:** el contrato 15 (4.5), el diseño, la hoja de ruta y el
   plan a `completados/`.

## Verificación

- [x] `cargo test --release` en el core y la app sin fallas nuevas (hoy
      fallan 7 en el core y 1 en la app, de antes).
- [x] `cargo clippy` sin advertencias nuevas.
- [x] Los dos binarios rearmados.
- [x] La prueba jugable, hecha por el usuario.
- [x] Se cumplieron los controles y la definición de terminado de
      `docs/metodologia-desarrollo.md`.

## Riesgos y decisiones operativas

- **Los puentes son pasos obligados.** La IA del combate y las rondas de
  la guardia de la ciudad van a tener que pasar por ellos. Si aparecen
  trabas, se anotan y se ven después, como se hizo con las otras recetas.
- **Con mar, el tablero crece** por el río. No se recorta por la lentitud:
  primero que funcione.
- **Los lugares `fluvial` sin mar cambian mucho:** el agua pasa del borde
  norte al medio del tablero. Las pruebas que miran esos lugares pueden
  necesitar un ajuste mínimo.

Esta sección no puede crear reglas de juego ni decisiones técnicas. Si durante
la ejecución aparece una, se actualiza y aprueba primero su documento canónico;
el plan solo registra el enlace y el efecto sobre el trabajo.

## Resultado de la implementación

- Fecha de finalización: 2026-12-15
- Resultado: el río cruza las calles de los dos barrios, con puentes, y
  desemboca en el mar si lo hay; amarre en el río sin mar; menú de
  desarrollo con el agua forzada completa y siete escenarios con río.
- Verificaciones ejecutadas: `cargo test --release` en el core y la app
  (sin fallas nuevas: siguen las 7 y la 1 de antes), `cargo clippy` sin
  avisos nuevos, binarios rearmados y prueba jugable del usuario.
- Desviaciones respecto del plan: con la plaza sobre el río (sin mar), el
  umbral de la plaza pasa al oeste del río; así se entra por los puentes.
- Trabajo posterior: el gran puerto de río (Esh Kadur, Ur Eshan).
