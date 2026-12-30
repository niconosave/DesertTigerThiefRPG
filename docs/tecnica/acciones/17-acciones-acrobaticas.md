# Diseño técnico: acciones acrobáticas en encuentros

| Campo | Valor |
|---|---|
| Estado | Aprobado por el usuario (2026-12-24) |
| Versión | 0.10 |
| Fecha | 2026-12-23 |
| Diseño general | [Acciones acrobáticas en encuentros](../../diseno/acciones-acrobaticas.md) |
| Plan inicial | [PLAN-2026-095: Trepar](../../planes/pendientes/2026-12-23-95-trepar.md) |

## 1. Propósito

Registrar el impacto completo que tendría agregar `Trepar` y su consecuencia
`Caer` al combate local. El documento enumera los módulos que deben revisarse,
los contratos entre capas y los lugares donde deben agregarse pruebas.

No se debe implementar una rama aislada en `resolver()`. La acción debe
encajar en la cadena existente tras el refactor mergeado:

```text
mundo/terreno + mundo/grafo + perspectiva
  → mapa de rutas / peligro / postura
    → dirección: planes → maniobras → reparto (encargos)
      → Intento
        → pulso/reglas: golpes → interacciones → movimiento
          → Suceso → app → VistaEncuentro → terminal
```

## 2. Situación técnica actual (post-refactor)

- `Encuentro` conserva el tablero volumétrico, las fichas, los elementos, los
  adornos y los sucesos; el estado de dirección vive agrupado en
  `direccion::Direccion` (`direccion/mod.rs`).
- `Posicion` ya tiene `x`, `y` y `z`; `Celda` distingue aire, suelo, muro,
  sólido, vacío y agua, y el agua sigue siendo visual salvo el vadeo somero.
- Las reglas geométricas ya **no** viven en `espacio.rs`: `suelo()`,
  `vecinos()`, `contacto()` y `transicion_vertical()` son funciones genéricas
  sobre el trait `Terreno` en `mundo/terreno.rs`. `espacio.rs` es una
  fachada que delega y cachea.
- `GrafoPasos` (`mundo/grafo.rs`) cachea los pasos solo desde casillas
  con suelo; una posición apoyada de pared o superficie no tiene pasos
  guardados y hoy recae en las reglas genéricas vía `Perspectiva`.
- `Perspectiva` (`mundo/perspectiva.rs`) reemplazó a las copias de
  escena: el grupo consulta su memoria/terreno recordado, pero las
  **conexiones se devuelven siempre reales** (`conexiones_en`).
  Esto importa si trepar se modelara como conexión.
- `contacto()` ya no es solo mismo `z`: con `z` distinto delega en
  `transicion_vertical()` y una escalera pone en contacto
  (`mundo/terreno.rs`).
- `ClasePaso` (`mundo/terreno.rs`) ya tipa el costo de un paso
  (`Libre`/`Puerta`, 1 o 2 pulsos), pero `Pasos` solo transporta
  `(Posicion, pulsos)` y `GrafoPasos::pasos()` interpreta todo lo no caminable
  como puerta. Una arista acrobática necesita clase propia, no solo pulsos.
- `Intento` sigue siendo privado y con único movimiento `Mover(Posicion)`
  (`mod.rs`); todavía no hay acciones acrobáticas en el código.
- El pulso se ordenó en fases (`pulso.rs`): apertura → planes →
  decisión por reparto → validación/registro → golpes → interacciones →
  movimiento → cierre físico → percepción → conclusión. Ya no hay un único
  `resolver()` monolítico en `mod.rs`.
- La traducción papel→intento ya no vive en `comportamientos.rs`: pasa por
  `repartir()`/`encargo()`/`decidir()` en `direccion/reparto.rs`.
- `Ficha` conserva posición, heridas, ataque, defensa, cautiverio, transporte
  y dormido (`mod.rs`), sin campo de apoyo; las posiciones apoyadas
  de pared/superficie deben derivarse de la geometría si no se agrega estado.

## 3. Zonas del código afectadas

### 3.1. Core: modelo espacial

Archivos principales:
`crates/desert-tiger-core/src/encuentros/mundo/terreno.rs` (reglas genéricas
sobre `Terreno`), `mundo/grafo.rs` (caché CSR de pasos),
`mundo/perspectiva.rs` (memoria del grupo) y `espacio.rs` (fachada, rutas y
validación).

Debe revisarse `suelo()`, `transitable()`, `vecinos()`,
`vecinos_caminables()`, `transicion_vertical()` y `puede_ocupar()` en
`mundo/terreno.rs`, más su proyección en `GrafoPasos`. Hoy la diagonal
horizontal ya cuenta como un paso y la distancia usa Chebyshev en `x/y`, pero
`transicion_vertical()` solo admite cambios de nivel a una casilla cardinal.
El diseño pide unificar el criterio: trepar, caer y saltar en diagonal
—también cambiando de nivel— miden un paso por casilla igual que los
movimientos rectos. Unificar no significa reutilizar tal cual
`transicion_vertical()`; significa revisar juntos el conjunto de vecinas 3D,
las casillas que no pueden cortarse en una esquina y la validez de la posición
intermedia pegada a una pared.

Ojo con dos detalles del refactor:

- `GrafoPasos::construir` solo guarda pasos desde casillas con suelo
  (`mundo/grafo.rs`). Un origen apoyado en pared/superficie recae hoy en
  las reglas genéricas. Hay que decidir si la caché se extiende a apoyados o
  si se acepta ese fallback solo para orígenes acrobáticos.
- `Perspectiva::conexiones_en` devuelve siempre las conexiones reales. Si
  trepar se modelara con `ConexionLocal`, el grupo podría ver rutas de trepada
  sobre terreno no conocido. Derivar apoyos desde las celdas conocidas de la
  perspectiva evita esa filtración.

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

Archivos principales: `crates/desert-tiger-core/src/encuentros/mod.rs`
(`Intento`, `Suceso`), `direccion/reparto.rs` (traducción encargo→intento),
`pulso.rs` (fases), `reglas/mod.rs` (validación e interacciones),
`reglas/golpear.rs` (golpes/reacciones), `reglas/mover.rs` (reparto de
destinos) y `traza.rs`.

Puntos a revisar:

- enum privado `Intento` y su traducción en `reparto.rs`
  (`ir()`/`ir_tactico()`/`seguir_camino()` hoy producen `Mover(Posicion)`);
- `ClaseAccion` en `direccion/comportamientos.rs`, exhaustivo sobre
  `Intento`;
- `Traza` en `encuentros/traza.rs` y `describir_intento`;
- `Suceso` y `Suceso::es_progreso()` (`mod.rs`);
- el orden entre golpes, interacciones, chequeos de desplazamiento y
  movimiento en `pulso.rs`;
- validación de ocupación y resolución simultánea en `reglas/mover.rs`;
- los fallos de desplazamiento deben excluirse de `es_progreso`, para no
  ocultar el bloqueo existente;
- las reacciones deben reconocer las intenciones acrobáticas como salida
  desde el contacto si esa es la regla aprobada, sin consumir el chequeo de
  una ficha detenida. Hoy la reacción solo reconoce `Mover|Salir|Huir`
  (`reglas/golpear.rs`);
- `validar_intentos` (`reglas/mod.rs`) reescribe `Mover` a puerta
  cerrada y planta a quien está en carrera: una intención acrobática no debe
  pasar por esas conversiones como si fuera caminar.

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

En el pulso nuevo el chequeo se ubica al comienzo de la fase de movimiento:
después de `fase_golpes` y de `fase_interacciones`, antes de formar aspirantes
en `reglas/mover.rs`. Las reacciones ya se calcularon desde la instantánea y
una ficha detenida, cedida o incapacitada no tira. Ponerlo después de las
interacciones respeta una acción por pulso: abrir, recoger, liberar o soltar
ya consumió la oportunidad de esa ficha. El resultado entra como destino
aspirante o reservado en el reparto simultáneo; no se asigna una posición
fuera de ese mecanismo. La pieza natural es un módulo nuevo de `reglas/`
(por ejemplo `desplazarse.rs`) invocado desde `fase_movimiento`, no código
dentro de `reparto.rs` ni de la validación de intenciones.

### 3.3. Core: rutas, peligro y planes — la IA de movimiento

Esta es la parte que convierte una acción ejecutable en una acción que los
actores realmente usan. Deben revisarse, como mínimo:

- `mundo/terreno.rs` + `mundo/grafo.rs`: `ClasePaso`/`Pasos` y la caché de
  pasos de la que salen casi todas las rutas;
- `espacio.rs`: `mapa_rutas()` (con pizarra por `ClaveRutas`), `rutas_fisicas()`
  y `recorrer_fisicas()`, que hoy consumen `vista.pasos(a)` como
  `(destino, pulsos)`;
- `vigilancia.rs`: `rutas_sigilosas()` por capas temporales, que también
  consume `(destino, pulsos)`;
- `peligro.rs` y `amenaza.rs`: llegadas por pulso y campo de salida;
- `direccion/postura.rs` y `postura/formacion.rs`: `Evaluador` con su
  esqueleto cacheado por grafo y `Movimiento.ruta: Vec<Posicion>`;
- `direccion/reparto.rs`: la traducción papel→encargo→primer paso→intento
  vive en `encargo()`/`decidir()`/`ir()`/`ir_tactico()`/`seguir_camino()`;
- `direccion/combate.rs` y `direccion/maniobras/*.rs`: las maniobras
  devuelven papeles sin rutas; deben seguir así;
- `direccion/planes/*.rs`: los planes eligen destinos por papel y no deben
  aprender el medio de locomoción.

El problema concreto: hay dos representaciones que deben converger sin
perder información. `MapaRutas` guarda `Posicion → (coste, primer paso)`
(`espacio.rs`), y el costo fusiona pulsos, extra por exposición/riesgo y
civiles (`espacio.rs`). La postura (`direccion/postura.rs`) sí
reconstruye caminos por predecesoras y separa `costo` de `tiempo` en su
Dijkstra, pero su grafo también es solo de posiciones caminables. Los
productores del primer paso —`reparto.rs` (`ir()`, `ir_tactico()`,
`seguir_camino()`, `Encargo::Paso`) y `Movimiento::siguiente()`— deben
entregar destino más clase de transición. `ClasePaso` ya existe para
`Libre`/`Puerta`; hay que extenderla o reemplazar el tuple `(Posicion, pulsos)`
de `Pasos` por una arista tipada, porque hoy todo lo no caminable se interpreta
como puerta de 2 pulsos (`mundo/grafo.rs`). Una ruta que pasa de un
techo a otro a través de un hueco, o de una orilla al medio de un río, necesita
registrar el tipo de transición —caminar, trepar, saltar, nadar, conexión
vertical— para que:

1. el comportamiento proponga la `Intento` correcta en el primer paso;
2. el coste refleje pulsos y riesgo, no solo casillas;
3. el mapa de peligro no prometa llegadas imposibles ni ignore la exposición
   de las casillas intermedias de un salto o de una trepa;
4. las rutas sigilosas no usen transiciones sobre terreno que el grupo no
   conoce todavía como si fueran seguras;
5. al fallar una transición, la ruta se descarte y se replantee desde la
   posición real (en el suelo, agarrado de una pared o en el agua).

No todo consumidor de `vecinos()` debe recibir las aristas nuevas.
`contacto()` no cambia: sigue siendo la noción de vecindad física para
recoger, abrir, apoyo en defensa, formación y percepción. El cubo de golpe
(§6.1, 3) es una consulta distinta —`alcance_golpe(atacante)` contra la
posición del blanco— que solo usan la generación de ataques intencionales y
las reacciones; que un arma llegue a dos casilleros no convierte eso en
contacto para ningún otro sistema. La cesión por golpe solo puede empujar
caminando; el ruido y las rutinas de guardia se revisan por separado y, en la
primera integración, siguen caminando. Sí deben recibir las aristas
explícitamente el mapa de peligro, la amenaza y la lectura, porque deciden con tiempos de
llegada. En esta primera entrega quedan fuera dos consumidores: el esqueleto
de la postura (solo suelo firme y pasos caminables, para no cambiar la
formación ni los puestos de ataque) y las rutas sigilosas (sin trepadas hasta
resolver la visibilidad de quien está en la pared, §6.4; la medición de
avance del sigilo sigue caminando por el mismo motivo). Quien trepa se mueve
por las rutas de decisión; al llegar a suelo firme, la postura lo retoma.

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

No hace falta modificar todas las recetas. Tras el refactor ya existe el
carril determinista natural: `Receta::Vacia` con variantes de obstáculo,
`CombateDePrueba` con mundo falso y la serie jugable `--combates`
(`generacion/de_prueba.rs`, `recetas/vacia.rs`, `sesion/serie_prueba.rs`).
La geometría de trepar debería ser una variante nueva de `Vacia` (pared
continua con piso superior), no un plano suelto de test. Lo mismo aplica
después a salto (dos techos con hueco y pared agarrable) y nado (orilla, agua
profunda y salida). No deben depender de que una receta aleatoria produzca la
geometría por casualidad.

Precaución con la serie: `la_serie_llega_a_los_resultados` juega **todos**
los `COMBATES` hasta finalizar. Un combate acrobático nuevo solo entra en la
serie cuando el planificador ya propone la arista; antes de eso se prueba como
unitario de core y como banco visual por filtro, para que no quede como fila
«se trabó» ni rompa el test de la serie.

La colocación sigue usando suelo firme. La validación del armado
(`generacion/mod.rs`) debe usar el mismo grafo tipado que usará el
juego para confirmar que un escenario solo alcanzable trepando, saltando o
nadando es válido. Si las aristas se derivan de toda pared o agua geométrica,
las recetas que hoy tratan muros, fosos o agua profunda como barreras absolutas
necesitan revisión explícita de sus pruebas y resultados.

### 3.5. Core: fichas y características

`generacion/colocacion.rs` deriva actualmente ataque y defensa de características
como `fuerte` y `agil`. Para las acciones acrobáticas no hay modificadores por
características por ahora: todas las fichas tiran el mismo d20 contra la misma
dificultad. La primera integración no debe inventar una característica
permanente ni alterar el modelo de actores sin aprobación.

No hay capacidad diferenciada por ficha (ver §6.2): lo único que filtra una
transición es la condición general de la ficha —`puede_actuar`, estar
transportada, cautiva o cargando a otro según el papel vigente—, no una
habilidad de trepar, saltar o nadar.

La primera versión sí suma a `Ficha` dos datos que viven solo en el
encuentro: el estado derribado (§6.1, 9) y la cuenta de fallos de cada
acrobacia (§6.1, 5). Ninguno pasa al Mundo.

El derribado entra en `puede_actuar()` como una condición más que lo apaga
(no actúa, no pelea, no reacciona, no bloquea rutas ni ocupa su casilla),
pero **no** se lo suma a `golpes`: volver a actuar no depende de curarse sino
de que su casilla quede libre. Para el cierre hace falta un predicado aparte
(§6.1, 10) que lo cuente como todavía en pie, porque si el cierre solo mirara
`puede_actuar()` terminaría el encuentro con todos derribados. Al quedar
incapacitado o morir, el derribado se limpia y mandan los estados normales.
Ambos datos entran en la igualdad/certificado de cierre y en `ClaveRutas`:
las rutas de una ficha sin fallos pendientes y las de una agotada no son la
misma búsqueda.

### 3.6. App: ejecución y proyección

Deben revisarse:

- `crates/desert-tiger-app/src/sesion/ataque.rs`;
- `crates/desert-tiger-app/src/encuentro.rs`;
- `crates/desert-tiger-app/src/sesion/registro_combate.rs`;
- `crates/desert-tiger-app/src/sesion/encuadre.rs`.

La app no debe resolver si una trepa es válida. Debe proyectar la clase de
acción, traducir sucesos a detalles y efectos visibles, separar impacto y
movimiento cuando corresponda, y mostrar la caída aunque el pulso termine con
ella. La serie de combates de prueba (`sesion/serie_prueba.rs`) y el registro
de desarrollo son consumidores nuevos de esa proyección: un suceso o traza sin
brazo se pierde en silencio en el registro. `diagnostico.rs` es temporal y no
es lugar para instrumentación permanente.

Si una caída causa daño por `golpes`, la app lo persistirá sola, pero también
generará el efecto `Herida` por delta de golpes. Hay que coordinar ese efecto
con el propio de caída para no duplicarlo ni disparar dos veces la frontera
narrativa de herida.

### 3.7. Terminal

Deben revisarse `crates/desert-tiger-terminal/src/encuentro.rs`, la
reproducción de efectos y los sonidos o animaciones de pasos. El core y la app
deben funcionar aunque la primera vista de terminal sea mínima.

## 4. Orden técnico de resolución propuesto

El orden exacto debe aprobarse antes de codificar:

1. apertura del pulso y coordinación de planes;
2. tomar la instantánea previa y decidir intenciones por reparto, validando
   superficie y destino contra la perspectiva conocida;
3. validar y registrar intenciones (sin convertir las acrobáticas en puerta
   ni en caminar común);
4. calcular y resolver golpes y reacciones desde el origen, sobre la
   instantánea;
5. fase de interacciones (abrir, tomar, liberar, recoger, soltar), que
   consume la acción de quienes la ejecutan;
6. al comenzar `fase_movimiento`, para cada ficha no detenida, no cedida y
   capaz de actuar, tirar el chequeo de desplazamiento en orden de prioridad;
   solo esa tirada fallida cuenta para el tope de fallos;
7. si falla, determinar el destino real: caída válida, posición intermedia
   o agarre según la acción. La caída de más de 4 niveles aplica un golpe
   común (puede incapacitar o matar) antes de decidir ocupación;
8. entrar los destinos confirmados como aspirantes o reservados y repartir
   la ocupación simultánea. Si una caída forzosa aterriza sobre una ficha
   capaz, se intenta **un solo empuje** de esa ficha a una casilla vecina libre
   ya repartida como libre (sin cadena); si no hay hueco, nadie se mueve en
   ese empuje y el que cayó queda derribado;
9. aplicar posiciones, cerrar puertas, arrastrar cargados, levantar a los
   derribados cuya casilla quedó libre y registrar sucesos/trazas; después
   percepción, conclusión y replanteo.

Las reacciones se calculan en la fase de golpes, pero el dado de trepar o
saltar no se consume hasta el paso 6. Así, una reacción que detiene a la
ficha no gasta su tirada, y una interacción no se acumula con un desplazamiento
en el mismo pulso.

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
- una pared de tres niveles lleva tres pulsos: un nivel por pulso;
- una caída de 4 niveles o menos no hiere; una de más de 4 aplica un golpe
  común: sano → herido, herido → incapacitado, incapacitado → muerto;
- caer sobre una casilla ocupada intenta un solo empuje del ocupante a una
  vecina libre ya repartida como libre; sin hueco, nadie se mueve en ese
  empuje y el que cayó queda derribado (no hay cadena de empujones);
- el derribado no actúa, no ocupa y se levanta al cerrar el pulso en que su
  casilla queda libre; al quedar incapacitado o morir, deja de ser derribado;
- una caída que deja incapacitado o muerto al que cae no empuja a nadie;
- quien queda incapacitado en la pared cae;
- dejar el origen para trepar provoca las mismas reacciones que caminando;
- solo cuenta como fallo trepando una tirada efectivamente hecha y fallada:
  una reacción que detiene antes de tirar no consume chequeo ni suma al tope;
- después del ~~quinto~~ tercer fallo trepando ~~en el encuentro~~ seguido, la ficha ya
  no trepa y busca otro camino; la cuenta es solo de trepar y vuelve a cero
  al moverse sin fallar (2026-12-26);
- quien cae sobre agua queda en la superficie, nadando, sin daño
  (2026-12-26; antes bajaba al fondo, dentro del suelo);
- un derribado no termina el encuentro: con rivales, lo atacan en el piso y
  lo capturan cuando queda incapacitado; sin rivales, se levanta;
- un rival dentro del cubo de golpe de una casilla —también un nivel arriba o
  abajo, o en diagonal— puede pegarle al que está en la pared, y el que trepa
  puede pegarle a él; ese cubo no altera el contacto usado para recoger, abrir,
  apoyar o percibir;
- las capturas al cerrar no usan una trepada en ningún tramo del camino;
- muro y sólido se trepan; puertas, elementos y adornos, no;
- una ficha que carga a otra no trepa;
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
  él;
- la geometría de trepar vive como variante de `Receta::Vacia` y se juega vía
  `CombateDePrueba`; solo entra en `COMBATES` cuando el planificador ya
  propone la arista, para no trabar la serie completa;
- la escalera sigue poniendo en contacto entre niveles como hoy; el cubo de
  golpe es una consulta de alcance separada (`alcance_golpe` hoy 1, mañana el
  del arma equipada) y no redefine `contacto()`.

## 6. Decisiones

### 6.1. Decididas por el usuario (2026-12-23)

1. **Qué paredes se trepan.** El muro (`Celda::Muro`) y lo sólido
   (`Celda::Solido`), siempre que sean continuos. No se trepan las puertas ni
   los demás elementos locales, ni los adornos, aunque sean altos; los adornos
   podrán sumarse más adelante. Consecuencia aceptada: las barreras de muro de
   las recetas dejan de ser absolutas, y sus pruebas y resultados se revisan
   con ese conocimiento (§3.4).
2. **Un nivel por pulso.** Cada pulso sube un nivel y consume un chequeo; una
   pared de tres niveles lleva tres pulsos.
3. **Al que trepa se le puede pegar, y él también puede pegar**, mientras
   estén a distancia de golpe. Esa distancia es un **cubo**, no el cuadrado del
   mismo nivel: hoy vale una casilla en cada eje (`|dx|,|dy|,|dz| ≤ 1`),
   también en diagonal y sin cortar esquinas. Vale para cualquier pareja, no
   solo si una trepa: parado en un piso se puede golpear a quien está un nivel
   arriba a una casilla, y viceversa. La regla se implementa como consulta de
   alcance del atacante (`alcance_golpe`, hoy 1; con equipamiento, el del arma
   equipada) usada solo para ataques intencionales y reacciones. Con el
   equipamiento (PLAN-2026-100) es `Encuentro::llega`: contacto o cubo de 1
   para toda arma, y la lanza a dos en el mismo nivel. El `contacto()`
   de hoy no cambia: sigue gobernando recoger, abrir, apoyo en defensa,
   formación y percepción, así que un arma larga a dos casilleros no pone a su
   portador «en contacto» a dos casilleros para esos sistemas. Entre niveles,
   `contacto()` delega en `transicion_vertical()`, que exige suelo en las dos
   puntas y por eso no alcanza para quien está en la pared.
4. **El daño de la caída es un golpe común.** Con 4 niveles o menos, la ficha
   cae sin daño. Con más, recibe exactamente el mismo daño que un golpe
   acertado: suma un golpe por la vía normal de `golpes` (y lo persiste igual
   la app), con lo que sana → herida, herida → incapacitada e incapacitada →
   muerta. No hay tirada de ataque ni defensa para la caída. Un herido puede
   trepar; mientras carga a alguien, no.
5. **Un tope de ~~cinco~~ tres fallos por acción.** ~~Cada ficha puede fallar hasta cinco
   veces trepando en todo el encuentro; después del quinto fallo ya no trepa
   en ese encuentro.~~ ~~Cada ficha puede fallar hasta cinco veces seguidas;
   después del quinto fallo seguido ya no trepa.~~ Cada ficha puede fallar
   hasta tres veces seguidas (`MAX_FALLOS`, el mismo tope para las reglas y
   las rutas); después del tercer fallo seguido ya no trepa. La cuenta de las dos
   acrobacias vuelve a cero en el pulso en que la ficha se mueve sin fallar
   (caminar, nadar, trepar o saltar bien); aterrizar tras una caída no cuenta
   (2026-12-26). Cada acrobacia tiene su propia cuenta —saltar tendrá la
   suya— y agotar una no gasta la otra. No depende de la pared ni del lugar: es
   un límite duro para que nadie se quede trepando y cayendo, o saltando,
   decenas de veces. Es la solución simple mientras la IA no sepa juzgar
   cuándo insistió demasiado, y reemplaza a la memoria de aristas fallidas.
   Un **fallo** cuenta solo si el chequeo se tiró efectivamente y la tirada dio
   menos que la dificultad; una reacción que detiene antes de tirar, una
   interacción que consume la acción, un destino ocupado al repartir o la
   ausencia de ruta no suman al tope.
6. **La validación del armado usa las trepadas; las capturas al cerrar, no.**
   Un escenario al que solo se llega trepando es válido. Quien es capturado
   siempre está incapacitado (`golpes == 2`; un derribado sin incapacitar no
   es capturable), y un incapacitado no puede estar en la pared: si lo dejan
   incapacitado mientras trepa, cae, con las reglas de la caída. Así el
   capturado siempre está en suelo firme. Lo que el captor no puede hacer es
   trepar para llegar a él: `capturas_posibles` usa rutas sin trepadas en
   ningún tramo —no solo en el primer paso, porque un camino puede empezar
   caminando y trepar después— y exige además que el objetivo esté
   incapacitado, no apenas derribado.
7. **Dejar el origen para trepar provoca las mismas reacciones que dejarlo
   caminando.**
8. **Caer sobre alguien lo empuja una sola vez, sin cadena.** Si el destino
   de la caída está ocupado por una ficha capaz de estar parada, se intenta
   empujarla a una casilla vecina libre donde pueda estar parada (suelo firme,
   sin otra ficha capaz ocupándola ni reservada en el mismo reparto), en el
   mismo orden de direcciones que la cesión por golpe. Si aparece un hueco, el
   ocupante se mueve ahí y el que cayó aterriza en su lugar. Si no aparece,
   **nadie se mueve en ese empuje** y el que cayó queda **derribado** (punto
   9). No hay segundo empujón en cadena. Si la caída deja incapacitado o muerto
   al que cae, no empuja a nadie: no ocupa la casilla.
9. **El estado derribado.** Es un estado del encuentro en `Ficha`, distinto de
   una herida: no cambia `golpes` y no pasa al Mundo. Mientras dura: no puede
   actuar ni reaccionar (`puede_actuar()` falso, luego tampoco `pelea()`), no
   bloquea rutas ni ocupa su casilla —otros pueden estar parados en ella— y sí
   puede ser atacado ahí como blanco válido aunque no pelea. Termina en dos
   casos: (a) queda incapacitado o muere, y mandan esos estados normales;
   (b) al cerrar un pulso ya no queda ninguna ficha ocupando su casilla, y
   entonces se levanta y actúa desde el siguiente. No es capturable por estar
   derribado: la captura exige incapacitado (§6.1, 6). Se llama «derribado»
   porque «caído» ya se usa en la evacuación para incapacitados y muertos.
10. **Un derribado no termina el encuentro**, aunque sea el último del grupo
    que podía actuar, porque todavía puede levantarse. Si hay rivales a
    alcance, lo atacan en el piso —el derribado es blanco válido aunque no
    pelea—, y cuando quede incapacitado lo pueden capturar como a cualquiera.
    Si no hay rivales, nadie lo ataca y se levanta. Para el cierre se usa un
    predicado separado de «sigue en pie» (vivo, no salido, no cautivo y —
    actuando o derribado— todavía a la espera de poder actuar), porque
    `evaluar_conclusion` y `validar_conclusion` miran hoy `puede_actuar()` y
    cerrarían con todos derribados. El derribado no entra en
    `pendientes_evacuacion` (eso sigue siendo solo incapacitados): si es lo
    único que queda adentro, el encuentro no concluye hasta que se levante,
    salga, muera o quede incapacitado y abandonado por decisión.

### 6.2. Ya resueltas antes

- Cómo se sube: un nivel por chequeo hasta la parte superior de la pared.
- El chequeo: d20 simple contra dificultad, sin modificadores (trepar: 3 por
  nivel; salto de distancia 3: 6).
- Sin diferencias de habilidad por ficha: alcance de salto común y nado sin
  chequeo para todas.
- Los NPC trepan por las mismas rutas que el grupo; las rutinas de guardia en
  puesto quedan fuera.
- La medición en pasos: la diagonal vale lo mismo que la recta, también al
  cambiar de nivel.

### 6.3. Técnicas, tomadas en la revisión

- **El chequeo va al comienzo de `fase_movimiento`**, después de los golpes y
  de las interacciones.
- **Las aristas se derivan de la geometría conocida de la `Perspectiva`**, no
  de `ConexionLocal`: las conexiones se devuelven siempre reales y el grupo
  vería trepadas sobre terreno que no conoce.
- **`GrafoPasos` no se extiende al principio**: los orígenes apoyados usan las
  reglas genéricas, y se los agrega a la caché solo si mide lento. Si aparece
  estado de apoyo en `Ficha`, entra en `ClaveRutas`.
- **La Carrera de una carga no trepa** en esta entrega.
- **La postura de formación y el sigilo quedan caminables** en esta entrega:
  el `EsqueletoEvaluador` solo incluye suelo firme y pasos caminables, y
  `rutas_sigilosas` no usa aristas de trepada hasta resolver la visibilidad
  (§6.4). El peligro, la amenaza y la lectura sí cuentan las trepadas.
- **Dos grafos de rutas:** el completo, con trepadas, para la validación del
  armado; uno sin trepadas para las capturas al cerrar.
- **El empuje único elige la casilla en el mismo orden de direcciones que la
  cesión por golpe** de `reglas/`. No hay cadena: si ese único hueco no existe,
  el que cayó queda derribado y nadie se mueve en ese empuje.
- **Las rutas de una ficha que agotó sus ~~cinco~~ tres fallos seguidos trepando no tienen
  trepadas**, y eso entra en `ClaveRutas` junto con el estado derribado.
- **La arista lleva su clase**: `ClasePaso` suma la trepada y `Pasos` deja de
  ser solo `(Posicion, pulsos)`. La forma exacta se fija al implementar el
  paso 3 del plan.

### 6.4. Todavía abiertas

- ~~Visibilidad de quien está en la pared o en la superficie del agua: se mira
  probando, con el combate de prueba de la pared.~~ Resuelta (PLAN-2026-102, 2026-12-27): se ve en
  varios niveles, y verlo colgado de una pared da la alarma
  ([contrato 20](./20-caminos-de-infiltracion.md), §5.1 y §11.8).
- Nado: las profundidades quedaron resueltas por el PLAN-2026-098 (la 1 se
  vadea; la 2 o más se nada en superficie, sin chequeo, sin pausa ni pisadas
  al presentarlo). Corriente y pelea en el agua quedan para un plan propio.

### 6.5. Salto (decisiones 2026-12-24)

1. **Tabla de dificultad por distancia elegida:** 2→3, 3→6, 4→9, 5→12 (d20
   simple, ~~sin modificadores~~ con la armadura de §6.6 como único modificador; éxito 90/75/60/45 %). Distancia 1 es caminar.
   Máximo común para todos: 5 casilleros de origen a aterrizaje.
2. **Alcance por margen:** si la tirada no llega, el alcance es
   `distancia − (dificultad − tirada)`, mínimo 0. Si llega, aterriza en el
   destino elegido sin pasarse.
3. **Trayectoria:** recta en una de las ocho direcciones horizontales, con
   `dz` total de −1, 0 o +1. Las intermedias van a la altura del origen; el
   último paso cambia de nivel. Sin trayectorias en L. La diagonal cuenta
   como un paso por casilla, con las esquinas libres como en trepar.
4. **Puerta de la arista:** solo existe salto si caminar no puede recorrer la
   trayectoria (alguna intermedia no es suelo caminable: hueco, agua profunda
   u otro vacío). En campo abierto no hay salto: saltar 5 por pulso en suelo
   llano rompería la economía de movimiento.
   **Ampliada (PLAN-2026-101, 2026-12-26):**
   - El origen no puede ser la superficie del agua; el destino sí. Se puede
     saltar desde una pared en la que uno está agarrado.
   - El salto solo existe si el destino está en otro **sector** que el origen.
     Un sector es el conjunto de casillas entre las que se va y se vuelve sin
     saltar: se arma solo con los pasos de caminar, trepar y nadar que tienen
     vuelta. Los pasos de un solo sentido siguen existiendo; solo no cuentan
     para armar sectores.
   - Las reglas del pulso validan la trayectoria, el hueco y el agua
     (`transicion_salto`). El sector lo aplica el grafo de pasos: decide qué
     saltos tiene la IA como opción (contrato 16 §4.2).
5. **Agarre:** si la casilla de alcance es una posición apoyada en pared
   (`en_pared` utilizable) y está libre, la ficha queda agarrada ahí sin
   segunda tirada. Desde ahí sale por las rutas normales (trepar, volver a
   suelo por un paso caminable si existe, o caer en un pulso siguiente solo si
   una regla futura lo mueve; en esta entrega no se suelta sola).
6. **Caída de salto:** mismo aterrizaje que trepar: `suelo_bajo` de la casilla
   de alcance, daño de golpe común si cae más de 4 niveles, empuje único sin
   cadena o derribado, sin empujar si queda incapacitada o muerta.
7. **Fallo para el tope:** solo la tirada hecha por debajo de la dificultad.
   Cuenta separada por ficha en el encuentro (`fallos_saltando`); al llegar a
   ~~cinco~~ tres seguidos, las rutas de esa ficha pierden los saltos y eso entra en
   `ClaveRutas`.
8. **Dónde entra:** clase `Saltar` en `ClasePaso`/`Pasos` y en el grafo, con
   costo de ruta 2 y tiempo 1; intención `Saltar(destino)` convertida en
   `reparto`; resolución en `reglas/desplazarse.rs` junto a trepar, después de
   golpes e interacciones y antes del reparto de destinos. Postura y sigilo
   quedan caminables en esta entrega, igual que con trepar; peligro, amenaza
   y lectura sí cuentan los saltos. La Carrera no salta.
   **Desde el PLAN-2026-101:** peligro, amenaza, lectura y rutas usan los
   saltos del grafo tal cual, sin controles propios de sector; solo quedan
   los de la ficha (~~cinco~~ tres fallos seguidos, el botín). La clase del primer paso sale
   del grafo de la ficha, y las reglas del pulso revisan en el mapa real que
   el paso se pueda dar (si no, la ficha espera).
9. **Reacciones:** dejar el origen para saltar provoca las mismas reacciones
   que caminar o trepar, con el cubo de golpe del defensor.

### 6.6. El equipo estorba (decisión 2026-12-30)

1. **No trepa** quien lleva en la mano un arma de guerra (la lanza o el arco
   largo) o un escudo grande: hacen falta las dos manos. Ni lo intenta ni lo
   planea: esas fichas no tienen pasos de trepar en sus rutas, en el sigilo
   ni al elegir un camino de infiltración (si alguien del grupo no trepa, el
   grupo no elige un camino que se trepa). Saltar y nadar no cambian.
2. **La armadura suma dificultad** a trepar y a saltar: la coraza (ligera)
   +2, la malla y las escamas (pesadas) +5. Trepar con malla pide 8 en el
   d20 en vez de 3; un salto de 2 casilleros, 8 en vez de 3. Los números son
   una primera versión, para ajustar probando.
3. **Después** (en [pendientes](../../pendientes/mejoras-futuras.md)): dejar
   el equipo en el piso y levantarlo, y que la IA lo use, por ejemplo dejar
   la lanza para trepar una pared.

## 7. Re-auditoría post-merge: qué cambió en el encaje

El refactor no invalida el diseño de reglas (dificultades, medición de salto,
nado sin chequeo, suelo firme vs apoyado), pero sí su mapa de código. Los
cambios estructurales que obligan a redibujar la integración son:

1. **El terreno es una perspectiva, no una copia.** Las reglas viven en
   `mundo/terreno.rs` sobre el trait `Terreno`; `Perspectiva` responde memoria
   o terreno real según la mente. Los predicados de apoyo deben ser funciones
   genéricas sobre `Terreno`, para que el grupo no trepe/nade sobre celdas no
   conocidas. Las conexiones, en cambio, hoy se devuelven siempre reales:
   modelar trepar solo con `ConexionLocal` filtraría rutas sobre lo no visto.
2. **La caché `GrafoPasos` solo tiene pasos desde suelo.** Extenderla a
   orígenes apoyados o aceptar el fallback a reglas genéricas es una decisión
   explícita, junto con la clave de la pizarra (`ClaveRutas` guarda fichas por
   posición/bando/presente: cualquier estado nuevo de apoyo en `Ficha` debe
   entrar ahí o las rutas cacheadas quedan viejas).
3. **`ClasePaso` ya tipa costo, pero no clase de maniobra.** `Pasos` transporta
   `(Posicion, pulsos)` y `GrafoPasos::pasos()` trata lo no caminable como
   puerta. Hace falta una arista tipada de verdad: destino, clase, pulsos y,
   para salto, destino intentado.
4. **La decisión papel→intento se concentró en `reparto.rs`.** Los planes y
   las maniobras devuelven papeles/destinos sin rutas, como antes, pero el
   primer paso ahora lo producen `ir()`, `ir_tactico()`, `Encargo::Paso` y
   `seguir_camino()` (carrera). Esos cuatro son los puntos donde el tipo de
   arista se convierte en `Intento`. La Carrera congela caminos de posiciones:
   usar aristas con chequeo dentro de una carga exige una decisión aparte.
5. **El pulso tiene una fase de interacciones entre golpes y movimiento.**
   El chequeo acrobático va al comienzo de `fase_movimiento`/`reglas/mover.rs`
   (módulo nuevo de `reglas/`), no inmediatamente después de los golpes como
   decía el diseño viejo.
6. **`contacto()` entre niveles ya existe por escalera.** Un trepador
   intermedio podría quedar en contacto sin decisión expresa. Decidido
   (§6.1, 3): el golpe usa un cubo de alcance separado —hoy una casilla en cada
   eje, también con `dz` y en diagonal— y `contacto()` no cambia para recoger,
   apoyar, formarse ni percibir. Así un arma larga futura no convierte su
   alcance en contacto para otros sistemas.
7. **Existe el carril determinista de pruebas.** `Receta::Vacia` +
   `CombateDePrueba` + mundo falso + serie `--combates` reemplazan al mapa de
   prueba suelto. La geometría acrobática entra como variante de `Vacia`; la
   serie completa solo la incluye cuando la IA ya propone la arista.
8. **El costo ya fusiona pulsos y riesgo en rutas/postura.** El tiempo puro
   vive en peligro/amenaza y en `Nodo{tiempo}` de la postura, pero el orden de
   búsqueda usa un escalar. El riesgo de fallo de trepar/saltar debe entrar
   como costo de arista decidido, no como un pulso más ni como ignorado.
9. **La validación del armado y las capturas comparten `mapa_rutas`.**
   `validar_armado` (`generacion/mod.rs`) y `capturas_posibles`
   (`resultado.rs`) heredarán las aristas nuevas sin tocar una línea:
   hay que decidir si eso es lo deseado en ambos casos. Decidido (§6.1, 6):
   la validación sí usa las trepadas y las capturas no; `capturas_posibles`
   tiene que usar un grafo sin ellas.

## 8. Auditoría original pre-refactor (histórica)

> **Nota:** esta sección se hizo sobre la jerarquía anterior al merge del
> refactor de combate. Sus rutas y líneas (`espacio.rs`, `comportamientos.rs`,
> `mod.rs` como orquestador) ya no describen el código. Se conserva como
> antecedente del razonamiento; el diseño operativo es el de las secciones
> 2 a 7.

Repaso del código completo de encuentros previo al refactor. La conclusión
fue positiva con una condición: las acciones deben entrar por la frontera
geométrica común y propagarse por los grafos de rutas existentes, sin tocar
la jerarquía superior de planes y papeles.

### 8.1. Jerarquía que ya existe y se respeta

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
  `planes.rs`), y la conversión papel→intento está en
  `elegir_con` (`comportamientos.rs`).
- El primer paso sale hoy de `Rutas = (coste, primera Posicion)` en
  `combate.rs` y de `Movimiento::siguiente()` en `postura.rs`.
  **Esos dos productores son el único lugar donde el tipo de transición
  tiene que aparecer**; todo lo demás recibe destinos ya elegidos.
- `resolver()` trabaja sobre una instantánea única (`mod.rs`),
  resuelve golpes/reacciones (`mod.rs`) y recién después reparte
  destinos con `repartir_destinos`/`movimientos_permitidos`
  (`mod.rs`). Ese hueco —después de los golpes, antes del reparto—
  es donde deben resolverse los chequeos de trepar y saltar, igual que el
  temple consume su d20 al final del pulso (`temple.rs`): una ficha
  detenida o incapacitada por una reacción nunca llega a tirar por su
  desplazamiento.

### 8.2. El invariante central que no hay que romper

Toda posición ocupable hoy exige `suelo(p)`: apoyo sólido debajo, aire a la
altura de la cabeza (`espacio.rs`). De ese predicado único cuelgan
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

### 8.3. Cambios por capa que la auditoría confirma

| Capa | Cambio requerido | Por qué |
|---|---|---|
| `espacio.rs` | Predicados `en_pared` / `en_superficie` / `apoyado` junto a `suelo()` | Sin romper los 40 usos autorales de `suelo()` |
| `espacio.rs` | Grafo de **aristas tipadas** `(destino, clase, coste)`; `vecinos()` queda como proyección de caminar | `vecinos()` alimenta contacto, cesión por golpe, acústica y rutinas: meter acrobacias ahí las haría gratuitas en todos esos sistemas |
| `espacio.rs` | Generalizar `transicion_vertical()` a apoyados y a diagonales con cambio de nivel | Hoy exige Manhattan=1: la diagonal con dz está excluida dos veces |
| `espacio.rs`, `vigilancia.rs` | Los dos Dijkstra consumen aristas tipadas y guardan el **primer paso tipado**, no solo su posición | Hoy el tipo del primer paso se pierde: el resolver no sabría qué maniobra ejecutar |
| `peligro.rs`, `postura.rs` | Inundar y el grafo del `Evaluador` recorren las aristas tipadas con su tiempo | Si no, los tiempos de llegada de rivales que trepan/nadan/saltan quedan falsos |
| `vigilancia.rs` | Decidir visibilidad de pared/superficie: el cono hoy exige mismo `z` y `suelo(q)` | Un trepador o nadador sería invisible aunque esté a la vista |
| `mod.rs` | `Intento` con la clase de desplazamiento (o variante propia para saltar, cuyo destino se conoce al resolver) | Actualizar reacciones (`mod.rs`), `ClaseAccion`, traza y `registrar_propuestas` |
| `mod.rs` | Fase nueva de chequeos entre golpes y reparto de destinos | Detenidos/incapacitados no tiran; el perdedor cae/garra como aspirante o reservado |
| `mod.rs` | Los fallos de desplazamiento **no cuentan como progreso** | Si contaran, ocultarían el bloqueo `SinRuta`/`SinAvance` existente |
| `espacio.rs` | `validar_geometria` acepta fichas en cualquier apoyado, pero entrada y botín siguen exigiendo suelo | Las posiciones intermedias de pared/superficie son estados válidos entre pulsos |
| App/terminal | `Suceso`/`Traza` nuevos, `ClaseEfecto` y `PosturaFicha` con sus brazos exhaustivos | La terminal no tiene reglas: solo reproduce efectos |

### 8.4. Lo que deliberadamente no se toca

- **Ningún plan** (`planes/*.rs`) aprende a trepar, saltar o nadar: siguen
  asignando destinos por papel. La travesía es el *cómo*, igual que caminar.
- **`contacto()`** sigue siendo mismo `z`: subir un nivel no pone en
  contacto, como hoy con las escaleras (`espacio.rs`). Que un
  trepador o nadador pueda golpear es decisión de combate aparte.
- **Rutinas de guardia** (`intento_vigia`, `camino_de_guardia`) siguen
  caminando: un puesto fijo no se abandona trepando por iniciativa propia.
- **Colocación y generación** siguen poniendo fichas solo en suelo firme.
  Habilitar apoyos en rutas cambia qué barreras son absolutas (un foso de
  agua profunda deja de serlo si todos nadan): las recetas y sus pruebas
  deben revisarse con ese conocimiento, no por sorpresa.
- Sin diferencias de habilidad por ficha: todos tiran igual y nadar no lleva
  chequeo. Una ficha viva puede nadar transportando a otra ficha viva, pero no
  puede transportar el botín: la capacidad que filtra una arista sigue siendo
  la condición general de la ficha (`puede_actuar`, cautiverio, etc.) más esa
  regla específica del botín.

### 8.5. Riesgos concretos detectados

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
5. **Validez del armado.** `validar_armado` (`generacion/mod.rs`)
   confirma rutas con `mapa_rutas_fisicas`: cualquier escenario que solo sea
   alcanzable por una trepada debe pasar por ese mismo grafo, o la
   generación lo rechazará aunque el juego sí pueda jugarlo.

### 8.6. Orden de implementación que respeta la jerarquía

1. Predicados de apoyo y aristas tipadas en `espacio.rs`, con `vecinos()`
   como proyección de caminar sin cambios de comportamiento.
2. Primer paso tipado en los dos Dijkstra y en `Movimiento` de postura.
3. `Intento` con clase, reacciones y fase de chequeos en `resolver()`.
4. Peligro, sigilo y `pasos_a` consumiendo las mismas aristas.
5. Sucesos, traza, vista y terminal.
6. Recién entonces, trepar jugable de punta a punta; saltar y nadar reusan
   la misma plomería y solo agregan su generación de aristas y su resolución.

## 9. Recordatorios posteriores

- La terminal ya representa `Salto` con un foco propio: oculta la ficha en el
  destino y desplaza su letra por una trayectoria interpolada con arco. Falta,
  ~~si se desea más adelante, un sonido de salto dedicado; no se reutiliza el
  sonido de empuje para no mezclar acciones distintas.~~ Hecho el 2026-12-26:
  el salto suena con su foco (impulso, el aire que corta, un «¡epa!» y la
  caída, o un chapuzón si cae al agua). Trepar llega a la pantalla como un
  efecto que no es foco, igual que nadar, y suena una vez por pulso (manos en
  la pared, sin voz; garras en la gente tigre). El chapoteo de nadar es una brazada por pulso, medida contra
  una grabación de referencia que trajo el usuario: casi sin graves, fuerte
  entre 500 y 2000 Hz, crece cada vez más rápido durante la mayor parte del
  pulso, cae rápido y deja una cola larga y despareja, con repuntes, que
  llega hasta la brazada siguiente (el agua sigue moviéndose); por dentro, muchos pedacitos de ruido con
  tono y volumen propios. Versiones anteriores sonaban a sierra (ruido parejo
  que subía y se cortaba) o a golpe que explota (entrada seca). Se probaron y quitaron las burbujas
  (gotas en un vaso), los graves con ataque seco (golpe en madera hueca) y la
  voz al trepar (sonaba a quejarse de golpes).
  Quien salta, trepa o nada no se cuenta entre los que marchan o corren.
