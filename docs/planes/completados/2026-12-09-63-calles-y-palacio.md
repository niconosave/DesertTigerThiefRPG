# Plan: calles y palacio

| Campo | Valor |
|---|---|
| ID | PLAN-2026-063 |
| Estado | Completado |
| Creado | 2026-12-09 |
| Actualizado | 2026-12-12 |

## Resultado buscado

Nuris y Zarabad dejan los escenarios viejos y estrenan dos recetas nuevas:
**calles** con manzanas, y un **palacio** con patio, tres entradas y tres
niveles. Es el primer plan de la etapa 5 de la
[hoja de ruta](../generacion-de-escenarios.md) (5a).

Para el jugador:

- Cada lugar de calles se ve distinto según su semilla, y siempre igual
  durante la partida.
- Al palacio se puede entrar por la **puerta principal**, por el **acceso de
  servicio** de un costado o bajando por la **alcantarilla** de la calle, que
  sale al subsuelo.
- El **patio** está a la vista de todos: cruzarlo es rápido y arriesgado.
  Rodearlo por las galerías de las alas, o subir al **primer piso**, es más
  lento y menos visto.
- Los prisioneros están en el **calabozo** del subsuelo, cerca de la salida
  de la alcantarilla. El tesoro está en una cámara apartada.
- La guardia sale sola de la geometría (análisis, contrato 15, 4.6): un
  centinela en cada entrada angosta y rondas entre ellas. Ninguna regla está
  escrita para este palacio.

## Referencias

- Diseño:
  - [4.1, terrenos (calles)](../../diseno/encuentros-generacion-de-escenarios.md#41-terrenos);
  - [4.2, asentamientos (palacio)](../../diseno/encuentros-generacion-de-escenarios.md#42-asentamientos),
    revisado por el usuario el 2026-12-09.
- [Contrato 15](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md):
  - [4.4, plano, herramientas y niveles](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md#44-plano-y-herramientas-de-dibujo);
  - [4.5, recetas y garantías](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md#45-recetas);
  - [4.6, análisis](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md#46-análisis);
  - [8, pruebas](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md#8-pruebas-y-aceptación).
- Plan anterior: [PLAN-2026-062](../completados/2026-12-09-62-participantes-deducidos.md).

## Alcance

### Incluido

- **Plano.** Se agregan:
  - el campo `nivel`;
  - las herramientas `con_subsuelo`, `excavar`, `levantar`,
    `espacio_entre`, `muro_con_aberturas` y `puerta` (contrato, 4.4);
  - los `Punto` `Tesoro` y `Cautiverio`.
- **Receta de calles** (`recetas/calles.rs`):
  - manzanas de casas (muro macizo) separadas por calles y callejones, con
    una plaza;
  - con `puerto` o `muelle`, un borde de agua con muelle; con `mercado`,
    puestos en la plaza;
  - la entrada del grupo puede quedar en cualquier borde;
  - sin asentamiento, deja `Honor` en la plaza o en un cruce del lado
    opuesto a la entrada.
- **Receta del palacio** (`recetas/palacio.rs`), dibujada sobre las calles,
  en el lado opuesto a la entrada:
  - muro exterior, patio central abierto y dos alas con galerías de columnas;
  - sala de honor frente a la puerta principal, del otro lado del patio;
  - puerta principal y acceso de servicio con `PuertaManual`;
  - reja de alcantarilla en la calle, canal por debajo y escalera al
    subsuelo;
  - subsuelo con calabozo bajo un ala, y escalera a la planta baja;
  - primer piso sobre un ala, con al menos dos escaleras en lugares
    distintos (por ejemplo, una desde el ala y otra hasta la sala de honor),
    para que subir no sea quedar encerrado;
  - cámara del tesoro;
  - los tres `Punto`.
- **Variación por semilla:**
  - el lado del servicio y de la alcantarilla;
  - cuántas salas tiene cada ala;
  - el tamaño del patio;
  - qué ala lleva el primer piso;
  - dónde queda la cámara del tesoro;
  - el trazado de las calles.
- `Receta` suma `Calles` y `Palacio`. Las filas «Calles + Ninguno» y
  «Calles + Palacio» de la tabla de 4.5 pasan a las recetas nuevas.
- **Terminal.** Que el corte en seguimiento muestre bien el canal, el
  calabozo y el primer piso cuando la ficha seguida está en ellos. Que el
  mapa del palacio entre en la vista con la cámara actual.
- **Diagnóstico.** El barrido de infiltraciones suma los palacios nuevos
  (matar, robar y rescatar) con muchas semillas.

### No incluido

- Ventanas, escalada y saltos: el muro exterior y las fachadas quedan
  preparados, pero sin reglas no se usan (diseño 4.2 y 6).
- Ver de un nivel a otro, por ejemplo desde una galería que mira hacia abajo
  (contrato, 4.4).
- Pisos y techos en las casas de las calles.
- Agua que se cruza nadando: el canal de la alcantarilla tiene orilla
  caminable.
- Borrar las recetas `Palacio` y `Ciudad` de `legado.rs`: las pruebas las
  siguen usando hasta el plan 066.
- Ladera, campamento y los demás terrenos (planes 064 y 065).

## Precondiciones

- Etapas 1 a 4 completadas y probadas por el usuario.
- Palacio revisado por el usuario el 2026-12-09.
- Diseño (4.2), contrato (4.4 y 4.5) y hoja de ruta actualizados con esa
  revisión.

## Pasos

1. [x] **Niveles en el plano.**
   - `nivel` y `con_subsuelo`, con `rellenar` relativo a `nivel`.
   - `excavar`, `levantar` y `espacio_entre`.
   - Pruebas unitarias:
     - con `nivel` 0, `rellenar` escribe lo mismo que hoy (la prueba de
       huellas sigue pasando);
     - una sala excavada bajo la calle se camina y se llega a ella por una
       escalera;
     - dos espacios apilados no se confunden en `espacio_en`.
2. [x] **Muros y puertas.**
   - `muro_con_aberturas` y `puerta`.
   - `Punto::Tesoro` y `Punto::Cautiverio`; el análisis ya los usa cuando
     están (4.6, paso 4).
   - Pruebas: cada abertura es una conexión entre los dos espacios, y la
     puerta queda cerrada sobre su conexión.
3. [x] **Receta de calles.**
   - Manzanas, calles, callejones y plaza, con la ambientación de 4.1.
   - Pruebas para muchas semillas:
     - el plano es válido;
     - `Honor` se alcanza desde la entrada;
     - hay más de un camino entre la entrada y `Honor`;
     - la entrada cae en distintos bordes según la semilla.
4. [x] **Receta del palacio.**
   - Muro exterior, patio, alas con galerías, sala de honor, las tres
     entradas, los tres niveles y la cámara del tesoro.
   - Pruebas para muchas semillas:
     - el plano es válido y los tres `Punto` se alcanzan;
     - quitando cualquiera de las tres entradas, sigue habiendo camino hasta
       `Honor` (son entradas distintas);
     - hay un camino hasta `Honor` que cruza el patio y otro que no lo pisa;
     - hay casillas caminables en los tres niveles, y `Cautiverio` está en
       el subsuelo;
     - quitando cualquiera de las escaleras del primer piso, se sigue
       pudiendo bajar (no es un callejón sin salida);
     - la misma semilla da el mismo plano.
5. [x] **Conectar.**
   - `Receta::de` usa las recetas nuevas.
   - Revisar con Nuris y Zarabad que el análisis deje centinelas en las
     entradas y la sala de honor, sin guardias en lugares absurdos (sobre
     muros, en el canal sin salida).
6. [x] **Combate y diagnóstico.**
   - El barrido de infiltraciones con palacios nuevos: matar a Miraz y a
     Zahrim, robar la copa, rescatar a Rima.
   - Muchas semillas por caso. Todos terminan y se cuentan los desenlaces.
   - Si un desenlace es absurdo, por ejemplo nadie usa nunca la
     alcantarilla o el grupo se traba en una escalera, se rediseña la forma
     o la regla, consultando si es ambiguo. No se agregan excepciones.
7. [x] **Terminal.** Revisar el corte en seguimiento en los tres niveles y
   que el mapa entre en la vista. Corregir lo que falte.
8. [x] **Documentación.**
   - Contrato 15: «Estado tras el plan 063» en 4.4 y 4.5, con las
     precisiones de la implementación.
   - Hoja de ruta: estado de la etapa.
   - Al cerrar, `pendientes/README.md` y `completados/README.md`.

## Verificación

- [x] `cargo test` en el core y en la app: pasa todo, salvo las fallas que ya
      existían (`recorrer_todos_los_medios_sin_desfase` en el core y las de la
      terminal).
- [x] `cargo clippy` sin advertencias nuevas.
- [x] La prueba de huellas de las recetas viejas sigue pasando.
- [x] El barrido de infiltraciones termina en todos los casos, con los
      desenlaces registrados en este plan.
- [x] Prueba jugable del usuario (2026-12-10: «los lugares están bien»):
  - atacar a Zahrim en Zarabad entrando por cada una de las tres entradas;
  - rescatar a Rima desde el calabozo;
  - robar la copa en Nuris;
  - mirar cómo se ven el patio, el primer piso y el subsuelo en la
    terminal.
- [x] Se cumplieron los controles y la definición de terminado de
      `docs/metodologia-desarrollo.md`.

## Riesgos y decisiones operativas

- **Mapa más grande.** El palacio dentro de las calles necesita más de
  31 × 17. Se apunta a entre 40 × 24 y 44 × 28. Si no entra en la vista
  actual, el paso 7 lo resuelve, sin esperar al plan 064.
- **El primer piso, ni refugio ni trampa.** Un guardia del primer piso no ve
  el patio (contrato, 4.4), y eso puede hacer el piso demasiado seguro. Con
  una sola escalera sería lo contrario, una trampa; por eso lleva dos. El
  barrido mide las dos cosas. Si hace falta ver entre niveles, se diseña
  aparte.
- **La IA y las escaleras.** DosAlturas mostró que una escalera mal puesta
  deja a la IA sin opciones. Las escaleras del palacio son cardinales y de
  dos casillas de ancho donde se pueda. El barrido cuenta los atascos.
- **Semillas que cambian.** Los lugares de calles cambian de forma al pasar
  a la receta nueva. Es el cambio esperado (contrato, 9).
- **Pruebas de la app que dependían del palacio viejo.** Las que usan Nuris
  o Zarabad con una geometría concreta se reescriben sobre lo que garantiza
  la receta nueva, no sobre coordenadas. Se listan en el resultado.

## Avance (2026-12-09)

Pasos 1 a 6 hechos; la documentación del paso 8 está escrita (contratos 12,
14 y 15, y una nota en el diseño). Falta el paso 7 (revisar la terminal) y
la prueba jugable.

**Trabas encontradas en el palacio y cómo se corrigieron.** El primer
barrido daba atascos en los 72 casos. Ninguna se arregló con una excepción:

1. Las puertas eran de la sala de adentro, y verlas descubría la sala.
   Ahora el muro es del espacio de afuera (contrato 15, 4.4).
2. El pie de una escalera estaba en el espacio de abajo, sin descubrir, y la
   ruta no lo conocía. Las conexiones conocidas publican su recorrido y su
   apoyo (contrato 12).
3. La frontera de exploración solo miraba la última casilla de cada
   conexión. Ahora mira todo el recorrido.
4. El cautivo se olvidaba al perderlo de vista. Ahora se conoce por el lugar
   donde está.
5. La tierra debajo de la losa era `Suelo` y dejaba ver a través. Ahora es
   roca.
6. Un espacio visto de lejos quedaba descubierto pero sin terreno recordado.
   Ahora su terreno se recuerda al descubrirlo, y después solo mientras se
   observa.
7. Con la copa en la mano, la única salida de la cámara pasaba por la vista
   de un guardia, y `Salir` en silencio esperaba para siempre. Ahora mide su
   avance y, al vencer el plazo, el jugador decide: salir a la carrera o
   esperar otra vuelta (contrato 14).

8. **Prueba jugable del usuario (2026-12-09).** Robando la copa en Nuris, el
   grupo se quedaba quieto en el patio y salía «Reintentar o retirarse»: la
   cámara solo se abre desde la sala de honor, con los guardias adentro, y
   explorando no se medía el avance. Ahora explorando se mide hacia la
   frontera elegida, por el terreno conocido, y decide el jugador
   (contrato 14, «Explorando también se mide»). El diagnóstico
   `diagnostico_palacio_real` (app) juega Zarabad y Nuris con el contenido
   real: los 24 casos terminan sin trabas.

**Barrido del palacio** (`barrido_palacio`, 8 semillas × 3 respuestas por
misión, en `--release`). Todos terminan, sin atascos:

| Misión | Éxito | Captura | Retirada |
|---|---|---|---|
| Matar a Zahrim | 2 | 19 | 3 |
| Robar la copa | 13 | 11 | 0 |
| Rescatar a Rima | 24 | 0 | 0 |

El rescate sale siempre: el calabozo no tiene guardia y la alcantarilla lleva
directo a él. Matar es muy difícil. Las dos cosas son de balance y quedan
para que las decida el usuario.

**Barrido de infiltraciones** (`diagnostico_barrido_infiltraciones`):
termina en todos los casos, sin bloqueos.

**Pruebas de la app reescritas.**
`consecuencias_locales_recuperar_copa_y_entregarla_al_lider` ponía a un
integrante en una coordenada del Nuris viejo. Ahora el grupo explora el
palacio solo, y la copa la sigue levantando otro integrante.

## Resultado de la implementación

- Fecha de finalización: 2026-12-12.
- Resultado: recetas `Calles` y `Palacio`, con los niveles del plano y las
  herramientas de muros, puertas y espacios apilados. Nuris y Zarabad las
  usan.
- Verificaciones ejecutadas: las de los pasos 1 a 6 (arriba) y la prueba
  jugable del usuario.
- Desviaciones respecto del plan: la guardia del palacio lleno pidió el
  PLAN-2026-068, que se hizo antes de cerrar este.
- Trabajo posterior: [PLAN-2026-064](./2026-12-12-64-ladera-y-campamento.md).

Notas de avance:

- **Cierre (2026-12-12).** El usuario jugó el palacio y lo dio por bueno; no
  hizo falta cambiar la terminal (el mapa entra y el corte sigue al
  grupo). La prueba pidió el PLAN-2026-068, que cerró al mismo tiempo. La
  lentitud que notó era del modo debug (una ronda tarda ~20 veces más que
  en release) y queda anotada para cuando se revise el combate.
