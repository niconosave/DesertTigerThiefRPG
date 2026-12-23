# Diseño técnico: acciones acrobáticas en encuentros

| Campo | Valor |
|---|---|
| Estado | Borrador técnico para revisión; no autoriza implementación todavía |
| Versión | 0.5 |
| Fecha | 2026-12-23 |
| Diseño general | [Acciones acrobáticas en encuentros](../../diseno/acciones-acrobaticas.md) |
| Plan inicial | [PLAN-2026-076: Trepar](../../planes/pendientes/2026-12-23-76-trepar.md) |

## 1. Propósito

Registrar el impacto completo que tendría agregar `Trepar` y su consecuencia
`Caer` al combate local. El documento enumera los módulos que deben revisarse,
los contratos entre capas y los lugares donde deben agregarse pruebas.

No se debe implementar una rama aislada en `resolver()`. La acción debe
encajar en la cadena existente:

```text
geometría → rutas/peligro → comportamiento → Intento → resolución del pulso
→ Suceso → app → VistaEncuentro → terminal
```

## 2. Situación técnica actual

- `Encuentro` conserva el tablero volumétrico, las fichas, los elementos y los
  sucesos.
- `Posicion` ya tiene `x`, `y` y `z`.
- `Celda` distingue aire, suelo, muro, sólido, vacío y agua.
- `suelo()` y `transitable()` deciden si una ficha puede pararse.
- `vecinos()` combina vecindad horizontal y conexiones verticales explícitas.
- `transicion_vertical()` valida conexiones entre niveles cuando ambas
  posiciones son transitables.
- `Intento` es privado y actualmente no tiene acciones acrobáticas.
- `resolver()` procesa intenciones, golpes, puertas, recogidas y movimientos.
- `Ficha` conserva posición, heridas, ataque, defensa, cautiverio y transporte,
  pero no necesita necesariamente nuevos campos para la primera versión.

## 3. Zonas del código afectadas

### 3.1. Core: modelo espacial

Archivo principal: `crates/desert-tiger-core/src/encuentros/espacio.rs`.

Debe revisarse `suelo()`, `transitable()`, `vecinos()`,
`vecinos_caminables()`, `transicion_vertical()` y `puede_ocupar()`. Hoy la
diagonal horizontal ya cuenta como un paso y la distancia usa el criterio de
Chebyshev, pero `transicion_vertical()` solo admite cambios de nivel a una
casilla cardinal. El diseño pide unificar el criterio: trepar, caer y saltar
en diagonal —también cambiando de nivel— miden un paso por casilla igual que
los movimientos rectos. Unificar no significa reutilizar tal cual
`transicion_vertical()`; significa revisar juntos el conjunto de vecinas
3D, las casillas que no pueden cortarse en una esquina y la validez de la
posición intermedia pegada a una pared.

No se cambia el significado global de `suelo()`. Junto a él se agregan
predicados derivados —`en_pared`, `en_superficie` y un `apoyado` común— que
solo gobiernan ocupación durante el encuentro y aristas de ruta. Entrada,
botín, pasos tácticos, colocación y comandos de autor siguen exigiendo suelo
firme. `validar_geometria` debe aceptar fichas en posiciones apoyadas, pero
no relajar la entrada ni el botín.

Las consultas deben devolver una arista tipada, no solo una `Posicion`
destino:

- trepar: pared escalable, posición apoyada superior y piso de caída;
- saltar: origen, trayectoria sobre el hueco, destino intentado y pared
  agarrable junto al punto de fallo;
- nadar: superficie, entradas y salidas según la profundidad real y el fondo.

`vecinos()` permanece como la proyección de caminar. Meter las acrobacias
dentro de `vecinos()` sin tipar contaminaría contacto, cesión por golpe,
acústica, descubrimiento y rutinas, que hoy consumen ese grafo sin conocer
clases de transición.

### 3.2. Core: intención y sucesos

Archivo principal: `crates/desert-tiger-core/src/encuentros/mod.rs`.

Puntos a revisar:

- enum privado `Intento`;
- `ClaseAccion` en `encuentros/comportamientos.rs`;
- `Traza` en `encuentros/traza.rs`;
- `Suceso` y `Suceso::es_progreso()`;
- `resolver()` y el orden entre golpes, movimientos y caída;
- validación de ocupación y resolución simultánea;
- los fallos de desplazamiento deben excluirse de `es_progreso`, para no
  ocultar el bloqueo existente;
- las reacciones deben reconocer las intenciones acrobáticas como salida
  desde el contacto si esa es la regla aprobada, sin consumir el chequeo de
  una ficha detenida.

Una forma orientativa sería `Intento::Trepar { destino: Posicion }`. La caída
no debería ser una intención elegible por el jugador, sino una consecuencia de
resolver un intento fallido, posiblemente registrada como
`Suceso::Caida { ficha, desde, hasta, causa }`. Los nombres son propuestas, no
una API aprobada.

Saltar y nadar van a necesitar sus propias variantes —y probablemente datos
de trayectoria o de entrada/salida del agua— sin reutilizar `Mover` como
disfraz. El agarre de pared tras un salto fallido necesita además una
representación de estado: la ficha no queda en el destino ni en el origen, y
el resolver tiene que saber dónde queda ocupando espacio antes de que el
siguiente pulso pueda trepar, soltarse o caer.

Trepar y saltar usan la forma simple de las demás acciones: **un d20 contra
una dificultad**, sin modificadores por características por ahora.

- **Trepar:** un chequeo por cada nivel ascendido, con dificultad **3**
  (tirada de 3 o más: 90 % por nivel; tres niveles seguidos: 72,9 %, el
  valor de d20 más cercano al 75 % buscado). Al completar el último nivel, la
  ficha llega a la parte superior de la pared.
- **Saltar:** un solo chequeo por intento, con la dificultad según la
  distancia elegida. La referencia fijada es distancia 3 con dificultad
  **6** (tirada de 6 o más: 75 % exacto). El resto de la escala queda por
  cerrar alrededor de esa referencia.

El chequeo debe tomarse del azar del encuentro al resolver el pulso. No debe
reutilizarse sin más el chequeo de acciones particulares del mundo
(`crates/desert-tiger-core/src/acciones/particulares/chequeos.rs`): aquel
trabaja con un `IdActor` del Mundo y modificadores por características,
mientras que una ficha del encuentro puede ser genérica y el fallo de un
salto necesita conservar el margen para convertirlo en alcance. Hace falta un
chequeo local —o una pieza común que no obligue a tener Mundo— cuyo resultado
registre como mínimo tirada, dificultad, margen y, en saltar, la casilla
hasta donde llegó la ficha. Nadar no consume sorteo: es una transición
válida o no según la geometría.

En `resolver()`, el chequeo se ubica después de `resolver_golpes()` y antes
de formar aspirantes: las reacciones ya se calcularon desde la instantánea y
una ficha detenida, cedida o incapacitada no tira. El resultado entra como
destino aspirante o reservado en el reparto simultáneo; no se asigna una
posición fuera de ese mecanismo.

### 3.3. Core: rutas, peligro y planes — la IA de movimiento

Esta es la parte que convierte una acción ejecutable en una acción que los
actores realmente usan. Deben revisarse, como mínimo:

- `espacio.rs`: `vecinos()` y `vecinos_caminables()` (el grafo del que salen
  casi todas las rutas), `mapa_rutas()`, `mapa_rutas_fisicas()` y
  `mapa_rutas_sigilosas()`;
- `peligro.rs`: `MapaPeligro::calcular()`, que supone que cada paso a una
  casilla vecina cuesta lo mismo;
- `postura.rs` y `postura/formacion.rs`: rutas de movimiento, cobertura y
  llegada al rival (`Evaluador::rutas()`, `camino()`);
- `vigilancia.rs`: `camino_de_guardia()` y las rutas sigilosas sobre el
  terreno conocido;
- `comportamientos.rs`: traducción de papel a intención;
- `combate.rs` y `planes/` (asaltar, defender, infiltrarse, emboscar,
  salir, huir, vigilar, sigilo): cualquier decisión que elija destinos por
  ruta.

El problema concreto: hay dos representaciones que deben converger sin
perder información. Las rutas de decisión guardan
`Posicion → (coste, primer paso)` (`combate.rs:140`,
`espacio.rs:463-503`, `vigilancia.rs:720-833`): alcanzan para caminar, pero
**no dicen qué hay que hacer para cruzar de una casilla a la siguiente**. La
postura (`postura.rs:90-181`) sí reconstruye caminos por predecesoras, pero
su grafo también es solo de posiciones caminables. Los dos productores del
primer paso —el closure de rutas en `comportamientos.rs:249-272` y
`Movimiento::siguiente()` en `postura.rs:104-110`— deben entregar destino
más clase de transición. Una ruta que pasa de un techo a otro a través de un
hueco, o de una orilla al medio de un río, necesita registrar el tipo de
transición —caminar, trepar, saltar, nadar, conexión vertical— para que:

1. el comportamiento proponga la `Intento` correcta en el primer paso;
2. el coste refleje pulsos y riesgo, no solo casillas;
3. el mapa de peligro no prometa llegadas imposibles ni ignore la exposición
   de las casillas intermedias de un salto o de una trepa;
4. las rutas sigilosas no usen transiciones sobre terreno que el grupo no
   conoce todavía como si fueran seguras;
5. al fallar una transición, la ruta se descarte y se replantee desde la
   posición real (caído, agarrado de una pared o en el agua).

No todo consumidor de `vecinos()` debe recibir las aristas nuevas:
`contactos()` sigue siendo contacto a igual `z`; la cesión por golpe solo
puede empujar caminando; el ruido y las rutinas de guardia se revisan por
separado y, en la primera integración, siguen caminando. Sí deben recibirlas
explícitamente el mapa de peligro, la postura para tiempos de llegada, las
rutas sigilosas y la medición de avance del sigilo (`pasos_a`), porque cada
uno decide con tiempos de llegada o distancias.

En saltar, además, una transición no es binaria «existe/no existe»: su
dificultad depende de la distancia entre el origen y el aterrizaje, medida de
casilla de origen a casilla de destino. Un agujero de 1 casillero es una
transición de distancia 2; el máximo común propuesto es 5. El planificador
tiene que conocer esa distancia y su riesgo, porque descubrir la ruta en el
grafo no garantiza que el chequeo la complete ni que el fallo sea aceptable
para el plan.

La forma exacta —aristas tipadas en el grafo, coste por tipo de paso o
reconstrucción de la acción desde la geometría del par origen/destino— es una
decisión de diseño técnico a cerrar antes de codificar trepar. Lo que no es
opcional es el resultado: ningún planificador puede seguir viendo solo
casillas caminables.

### 3.4. Core: generación de escenarios

Deben revisarse `generacion/plano.rs`, `analisis.rs`, `recetas/` y
`generacion/pruebas.rs`.

No hace falta modificar todas las recetas. Sí hace falta un mapa determinista
de prueba con piso inferior, pared vertical continua, piso superior, casilla
de llegada y posición de inicio. Los mapas equivalentes de salto (dos techos
separados por un hueco, con una pared agarrable en el recorrido) y de nado
(orilla, agua profunda y salida) se agregarán con sus planes; no deben
depender de que una receta aleatoria produzca la geometría por casualidad.

La colocación sigue usando suelo firme. La validación del armado debe usar
el mismo grafo tipado que usará el juego para confirmar que un escenario solo
alcanzable trepando, saltando o nadando es válido. Si las aristas se derivan
de toda pared o agua geométrica, las recetas que hoy tratan muros, fosos o
agua profunda como barreras absolutas necesitan revisión explícita de sus
pruebas y resultados.

### 3.5. Core: fichas y características

`generacion/colocacion.rs` deriva actualmente ataque y defensa de características
como `fuerte` y `agil`. Para las acciones acrobáticas no hay modificadores por
características por ahora: todas las fichas tiran el mismo d20 contra la misma
dificultad. La primera integración no debe inventar una característica
permanente ni alterar el modelo de actores sin aprobación.

No hay capacidad diferenciada por ficha (ver §7.4): lo único que filtra una
transición es la condición general de la ficha —`puede_actuar`, estar
transportada, cautiva o cargando a otro según el papel vigente—, no una
habilidad de trepar, saltar o nadar.

### 3.6. App: ejecución y proyección

Deben revisarse:

- `crates/desert-tiger-app/src/sesion/ataque.rs`;
- `crates/desert-tiger-app/src/encuentro.rs`;
- `crates/desert-tiger-app/src/sesion/registro_combate.rs`;
- `crates/desert-tiger-app/src/sesion/encuadre.rs`.

La app no debe resolver si una trepa es válida. Debe proyectar la clase de
acción, traducir sucesos a detalles y efectos visibles, separar impacto y
movimiento cuando corresponda, y mostrar la caída aunque el pulso termine con
ella.

### 3.7. Terminal

Deben revisarse `crates/desert-tiger-terminal/src/encuentro.rs`, la
reproducción de efectos y los sonidos o animaciones de pasos. El core y la app
deben funcionar aunque la primera vista de terminal sea mínima.

## 4. Orden técnico de resolución propuesto

El orden exacto debe aprobarse antes de codificar:

1. coordinar planes y tomar la instantánea previa;
2. proponer intenciones desde esa instantánea, validando superficie y
   destino contra la escena conocida;
3. calcular golpes intencionales y reacciones desde el origen;
4. resolver los golpes acumulados sobre la instantánea;
5. para cada ficha no detenida, no cedida y capaz de actuar, tirar el
   chequeo de desplazamiento en orden de prioridad;
6. si falla, determinar el destino real: caída válida, posición intermedia
   o agarre según la acción;
7. entrar los destinos confirmados como aspirantes o reservados y repartir
   la ocupación simultánea;
8. aplicar posiciones, registrar sucesos/trazas y actualizar conocimiento,
   planes y presentación.

Las reacciones se deciden al proponer, pero el dado de trepar o saltar no se
consume hasta el paso 5. Así, una reacción que detiene a la ficha no gasta su
tirada.

La posición no cambia durante la fase de propuesta. Las demás fichas no pueden
tratar al trepador como si ya estuviera en el piso superior.

## 5. Pruebas necesarias

- trepa válida hacia un piso superior;
- pared sin continuidad: no se ofrece trepar;
- una pared de tres niveles exige tres chequeos, uno por nivel, y el tercero
  deja a la ficha en la parte superior de la pared;
- en trepar, tirada 2 no sube el nivel y tirada 3 sí (dificultad 3);
- una transición diagonal que cambia de nivel cuenta como un solo paso, igual
  que una recta;
- llegada ocupada o sin apoyo;
- altura libre insuficiente;
- caída al piso inferior válido;
- éxito y fallo mueven exactamente una vez;
- no hay segunda acción después de caer en el mismo pulso;
- no hay doble reacción ni duplicación de casillas;
- una ficha en posición apoyada de pared o superficie pasa la validación del
  encuentro, pero entrada, botín y colocación siguen exigiendo suelo firme;
- una reacción que detiene una trepada o un salto no consume el chequeo de
  desplazamiento;
- un fallo de desplazamiento no cuenta como progreso para desbloquear el
  comportamiento;
- las rutinas de guardia siguen caminando y no usan aristas acrobáticas;
- la validación del armado acepta un acceso que solo funciona mediante la
  arista tipada correspondiente;
- un comportamiento puede proponer trepar;
- la vista y la terminal muestran éxito y caída;
- escenarios sin geometría trepable conservan sus rutas anteriores;
- una ruta cuyo único acceso al objetivo cruza una trepa, un salto entre
  techos o un tramo de agua es encontrada por el planificador y su primer
  paso se convierte en la intención correcta, no en un `Mover` ordinario;
- ninguna ruta sigilosa usa una transición acrobática sobre terreno no
  descubierto como si fuera conocida;
- tras un fallo —caída, agarre de pared o entrada al agua— la ruta anterior
  se descarta y la ficha se replantea el camino desde su posición real;
- el mapa de peligro no cuenta como llegada segura una casilla alcanzable
  solo mediante una transición que la ficha no puede hacer;
- un salto consume exactamente un sorteo del azar: cambiar su distancia
  elegida cambia la dificultad, y un fallo por distinto margen deja a la
  ficha en casillas intermedias distintas de su trayectoria;
- en un salto de distancia 3, tirada 5 no lo completa y tirada 6 sí
  (dificultad 6: 75 %);
- un agujero de una casilla se salva con una distancia de salto de 2 medida
  desde la casilla de origen hasta la de aterrizaje;
- nadar no consume sorteo ni chequeo en ningún recorrido, con éxito o sin
  él.

## 6. Decisiones que bloquean la implementación

1. qué significa exactamente que una pared sea escalable y si la capacidad
   se deriva de toda geometría continua o requiere una marca de receta;
2. ~~cómo se elige la casilla superior~~ — resuelto en forma general: un
   nivel por chequeo hasta la parte superior de la pared; falta la geometría
   exacta de los apoyos intermedios;
3. ~~qué regla determina el éxito~~ — resuelto: d20 simple contra dificultad,
   sin modificadores por ahora (trepar: 3 por nivel; salto de distancia 3: 6);
4. ~~si hay modificadores por actor~~ — resuelto: ninguno por ahora;
5. qué reacciones provoca abandonar el origen;
6. dónde cae una ficha cuando falla;
7. si el primer fallo causa daño;
8. si trepar consume un pulso por cada nivel ascendido;
9. ~~si los NPC pueden elegir trepar~~ — resuelto: sí, mediante las mismas
   rutas y comportamientos que el grupo; las rutinas de guardia en puesto
   quedan fuera;
10. cómo representa el mapa de rutas el tipo de transición de cada paso y su
    coste/riesgo, sin romper las rutas sigilosas ni el mapa de peligro;
11. qué capacidad por ficha habilita o impide cada acción acrobática;
    por ahora la respuesta acordada es ninguna diferencia de habilidad:
    alcance de salto común y nado sin chequeo para todas las fichas;
12. tabla que convierte la tirada y su margen en alcance efectivo del salto
    para las distancias distintas de 3, permitida diferencia de altura y
    casillas que una trayectoria diagonal no puede cortar. La medición en
    pasos —diagonal igual que recta, también al cambiar de nivel— ya está
    acordada;
13. memoria breve de aristas fallidas para evitar bucles de reintento, o
    aceptación explícita del bloqueo existente como respuesta;
14. si el grafo de capturas al cerrar comparte el grafo de planificación con
    aristas acrobáticas;
15. visibilidad de posiciones apoyadas de pared y superficie, hoy limitada
    por el cono de igual `z` y suelo.

Hasta resolverlas, cualquier código sería una decisión de diseño encubierta.

## 7. Auditoría de encaje con la jerarquía actual (2026-12-23)

Repaso del código completo de encuentros. La conclusión es positiva con una
condición: las acciones deben entrar por la frontera geométrica común y
propagarse por los grafos de rutas existentes, sin tocar la jerarquía
superior de planes y papeles.

### 7.1. Jerarquía que ya existe y se respeta

```text
PlanLocal (destino y papel)
  → ComportamientoActivo (qué intenta el bando)
    → Papel por ficha (a dónde va cada uno)
      → primer paso de una ruta
        → Intento
          → golpes y reacciones
            → chequeos de desplazamiento propuestos
              → ocupación simultánea
                → posición, sucesos y replanteo en el pulso siguiente
```

- Los planes asignan papeles y destinos, no movimientos: no necesitan saber
  que existe una travesía (`planes.rs` del core, `decidir_plan` en
  `planes.rs:252-269`), y la conversión papel→intento está en
  `elegir_con` (`comportamientos.rs:229-350`).
- El primer paso sale hoy de `Rutas = (coste, primera Posicion)` en
  `combate.rs:140` y de `Movimiento::siguiente()` en `postura.rs:104-110`.
  **Esos dos productores son el único lugar donde el tipo de transición
  tiene que aparecer**; todo lo demás recibe destinos ya elegidos.
- `resolver()` trabaja sobre una instantánea única (`mod.rs:1351-1355`),
  resuelve golpes/reacciones (`mod.rs:1457`) y recién después reparte
  destinos con `repartir_destinos`/`movimientos_permitidos`
  (`mod.rs:1577-1601`). Ese hueco —después de los golpes, antes del reparto—
  es donde deben resolverse los chequeos de trepar y saltar, igual que el
  temple consume su d20 al final del pulso (`temple.rs:80-96`): una ficha
  detenida o incapacitada por una reacción nunca llega a tirar por su
  desplazamiento.

### 7.2. El invariante central que no hay que romper

Toda posición ocupable hoy exige `suelo(p)`: apoyo sólido debajo, aire a la
altura de la cabeza (`espacio.rs:156-165`). De ese predicado único cuelgan
más de 40 usos: rutas, colocación, botín, pasos tácticos, puertas,
validación del encuentro y del armado. Ensanchar `suelo()` para que incluya
paredes o superficie de agua sería un parche con efectos colaterales en
todos esos sitios.

El encaje sin parche es separar dos nociones que hoy coinciden:

- **suelo firme** (el actual `suelo()`): sigue gobernando entrada, botín,
  pasos, colocación inicial y comandos de autor.
- **apoyado**: suelo firme, **pegado a una pared** (celda vecina sólida en
  los niveles del cuerpo) o **en superficie de agua** (última `Agua` de la
  columna con aire encima). Solo gobierna dónde puede estar una ficha y qué
  aristas existen; no habilita colocar a nadie ahí al generar.

Con esa separación:

- trepar por niveles son aristas entre posiciones apoyadas (suelo→pared,
  pared→pared con dz=1, pared→cima), y cada nivel consume su chequeo;
- nadar son aristas entre superficie↔superficie y superficie↔orilla, sin
  chequeo;
- saltar es una arista larga cuyo destino real lo fija el margen del chequeo
  al resolver, no al proponer.

### 7.3. Cambios por capa que la auditoría confirma

| Capa | Cambio requerido | Por qué |
|---|---|---|
| `espacio.rs:156-165` | Predicados `en_pared` / `en_superficie` / `apoyado` junto a `suelo()` | Sin romper los 40 usos autorales de `suelo()` |
| `espacio.rs:243-301` | Grafo de **aristas tipadas** `(destino, clase, coste)`; `vecinos()` queda como proyección de caminar | `vecinos()` alimenta contacto, cesión por golpe, acústica y rutinas: meter acrobacias ahí las haría gratuitas en todos esos sistemas |
| `espacio.rs:231-241` | Generalizar `transicion_vertical()` a apoyados y a diagonales con cambio de nivel | Hoy exige Manhattan=1: la diagonal con dz está excluida dos veces |
| `espacio.rs:400-503`, `vigilancia.rs:720-833` | Los dos Dijkstra consumen aristas tipadas y guardan el **primer paso tipado**, no solo su posición | Hoy el tipo del primer paso se pierde: el resolver no sabría qué maniobra ejecutar |
| `peligro.rs:194`, `postura.rs:165-181` | Inundar y el grafo del `Evaluador` recorren las aristas tipadas con su tiempo | Si no, los tiempos de llegada de rivales que trepan/nadan/saltan quedan falsos |
| `vigilancia.rs:568-608` | Decidir visibilidad de pared/superficie: el cono hoy exige mismo `z` y `suelo(q)` | Un trepador o nadador sería invisible aunque esté a la vista |
| `mod.rs:762-776` | `Intento` con la clase de desplazamiento (o variante propia para saltar, cuyo destino se conoce al resolver) | Actualizar reacciones (`mod.rs:1447-1452`), `ClaseAccion`, traza y `registrar_propuestas` |
| `mod.rs:1457-1601` | Fase nueva de chequeos entre golpes y reparto de destinos | Detenidos/incapacitados no tiran; el perdedor cae/garra como aspirante o reservado |
| `mod.rs:633-654` | Los fallos de desplazamiento **no cuentan como progreso** | Si contaran, ocultarían el bloqueo `SinRuta`/`SinAvance` existente |
| `espacio.rs:57-59` | `validar_geometria` acepta fichas en cualquier apoyado, pero entrada y botín siguen exigiendo suelo | Las posiciones intermedias de pared/superficie son estados válidos entre pulsos |
| App/terminal | `Suceso`/`Traza` nuevos, `ClaseEfecto` y `PosturaFicha` con sus brazos exhaustivos | La terminal no tiene reglas: solo reproduce efectos |

### 7.4. Lo que deliberadamente no se toca

- **Ningún plan** (`planes/*.rs`) aprende a trepar, saltar o nadar: siguen
  asignando destinos por papel. La travesía es el *cómo*, igual que caminar.
- **`contacto()`** sigue siendo mismo `z`: subir un nivel no pone en
  contacto, como hoy con las escaleras (`espacio.rs:287-294`). Que un
  trepador o nadador pueda golpear es decisión de combate aparte.
- **Rutinas de guardia** (`intento_vigia`, `camino_de_guardia`) siguen
  caminando: un puesto fijo no se abandona trepando por iniciativa propia.
- **Colocación y generación** siguen poniendo fichas solo en suelo firme.
  Habilitar apoyos en rutas cambia qué barreras son absolutas (un foso de
  agua profunda deja de serlo si todos nadan): las recetas y sus pruebas
  deben revisarse con ese conocimiento, no por sorpresa.
- Sin diferencias de habilidad por ficha: todos tiran igual y nadar no lleva
  chequeo. La capacidad que filtra una arista es solo la condición general
  de la ficha (`puede_actuar`, estar cargando, etc.).

### 7.5. Riesgos concretos detectados

1. **Bucles de reintento.** Si una trepada falla y la ficha vuelve al piso,
   el replanteo del pulso siguiente propondrá la misma arista indefinidamente
   hasta agotar `sin_progreso`. Hace falta decidir una memoria breve de
   aristas fallidas por ficha, o aceptar que el bloqueo existente ofrece la
   decisión al jugador. Sin resolver esto, la IA parecerá trabada.
2. **Chequeo consumido por detenidos.** Si el chequeo se resolviera al
   proponer, una ficha detenida por reacción ya habría gastado su tirada.
   Por eso el chequeo vive después de `resolver_golpes`.
3. **Doble herida por caída.** La app genera el efecto `Herida` por delta de
   `golpes`; una caída con daño (`golpes += 1`) produciría además su efecto
   propio si no se coordina. El daño por caída, si existe, debe entrar por
   la instantánea como en `resolver_golpes` y su efecto no duplicarse.
4. **Capturas de cierre a través del agua/alturas.** `resultado.rs` usa
   `mapa_rutas` para decidir capturas: si el grafo gana aristas de nado o
   trepada, un defensor podría «capturar» cruzando lo que antes era barrera.
   Hay que decidir si captura comparte el grafo de planificación.
5. **Validez del armado.** `validar_armado` (`generacion/mod.rs:453-465`)
   confirma rutas con `mapa_rutas_fisicas`: cualquier escenario que solo sea
   alcanzable por una trepada debe pasar por ese mismo grafo, o la
   generación lo rechazará aunque el juego sí pueda jugarlo.

### 7.6. Orden de implementación que respeta la jerarquía

1. Predicados de apoyo y aristas tipadas en `espacio.rs`, con `vecinos()`
   como proyección de caminar sin cambios de comportamiento.
2. Primer paso tipado en los dos Dijkstra y en `Movimiento` de postura.
3. `Intento` con clase, reacciones y fase de chequeos en `resolver()`.
4. Peligro, sigilo y `pasos_a` consumiendo las mismas aristas.
5. Sucesos, traza, vista y terminal.
6. Recién entonces, trepar jugable de punta a punta; saltar y nadar reusan
   la misma plomería y solo agregan su generación de aristas y su resolución.
