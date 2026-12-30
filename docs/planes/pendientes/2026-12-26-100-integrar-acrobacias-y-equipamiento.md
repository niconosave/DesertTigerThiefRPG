# Plan: integrar las acrobacias con el equipamiento de combate

| Campo | Valor |
|---|---|
| ID | PLAN-2026-100 |
| Estado | Implementado (2026-12-26), pendiente de verificación jugable y de las preguntas 6 y 7 |
| Creado | 2026-12-26 |
| Actualizado | 2026-12-26 |

## Resultado buscado

Con las dos ramas juntas, quien pelea con su equipo también pelea trepando,
saltando, nadando o caído en el piso, con **una sola regla de alcance** para
todo: la IA, la reacción y el mapa de peligro preguntan lo mismo. El tablero
muestra bien al derribado y al que nada, con sus armas y su escudo.

## Referencias

- [Contrato 17, acciones acrobáticas](../../tecnica/acciones/17-acciones-acrobaticas.md),
  §6.1 (3: el cubo de golpe con `alcance_golpe(atacante)`; 9 y 10: el
  derribado).
- [Contrato 18, equipamiento de combate](../../tecnica/acciones/18-equipamiento-de-combate.md),
  §5 (alcance), §6 (inventario de peligro y postura) y §8 (coordinación con
  las acrobacias: ya fija la caída y el derribado).
- [PLAN-2026-096](../completados/2026-12-24-96-equipamiento-de-combate.md)
  (equipamiento, terminado) y [PLAN-2026-098](../completados/2026-12-24-98-nadar.md)
  (nadar, terminado; deja el equipamiento fuera). El
  [PLAN-2026-099](./2026-12-26-99-palacio-tres-travesias.md) remite el
  equipamiento al 096, que no lo trató: lo trata este plan.
- [Revisión del código de acrobacias](../../tecnica/acciones/revision-acrobacias-2026-12-26.md):
  lo que encontré en la otra rama y que no es de la integración.

## Estado de partida

- **La unión está a medias y sin commit.** Se unió `5ed1fd0` (acrobacias)
  sobre `7445a8d` (equipamiento). Los conflictos están resueltos y
  guardados; `rerere` anotó las resoluciones y la receta está en la memoria.
- **No compila por una sola cosa:** `Encuentro::alcance_golpe` está dos veces
  en `espacio.rs`. La nuestra da el alcance del arma; la de acrobacias es un
  marcador que da 1 y nadie usa.
- **Lo que verifiqué en una copia aparte, fuera del repo:**
  - Saqué el marcador y adapté cuatro pruebas del núcleo que no compilaban
    (lista en el paso 0).
  - Compila, y las suites dan solo las fallas de base: núcleo 3, app 1 y
    terminal 39. La rama de acrobacias sola da las mismas.
  - La prueba de terminal que fallaba en el primer intento de unión ahora
    pasa.
- **Los avisos que viste** salen de la rama de acrobacias, donde
  `Encuentro::apoyado`, el marcador `alcance_golpe` y `terreno::clase_entre`
  no se usan.
  - En la unión el marcador desaparece.
  - Se suma un aviso nuevo, `Encuentro::a_alcance` sin uso. Nuestro
    `alcanza` reemplazó los dos lugares donde la otra rama lo usaba, así que
    la unión sin integrar **perdió el golpe hacia arriba y hacia abajo**: hoy
    no se le pega al que trepa un nivel más arriba.

## Inventario: cada pieza queda, cambia o desaparece

### Alcance

| Pieza | Rama | Qué hace hoy | Queda, cambia o desaparece |
|---|---|---|---|
| `terreno::contacto` | base | Pegados en el mismo nivel, o por una escalera | **Queda** para recoger, abrir, tomar, liberar, formarse, percibir y el bono de los compañeros (contrato 18 §5). Deja de ser el alcance 1 del golpe |
| `terreno::a_alcance_golpe(t, a, b, alcance)` | acrobacias | El cubo en los tres ejes, sin cortar esquinas | **Cambia**: es el alcance 1 del golpe para todas las armas. Solo se llama con 1 |
| `Encuentro::a_alcance` | acrobacias | El cubo de 1 | **Queda**; lo usa `llega` |
| `Encuentro::alcance_golpe(&self, _)` (marcador) | acrobacias | Da 1; nadie lo usa | **Desaparece** (paso 0) |
| `Encuentro::alcance_golpe(f)` | equipamiento | 2 si lleva lanza, 1 si no | **Queda** |
| `Encuentro::llega(a, b, arma)` | equipamiento | `contacto` o, con lanza, `alcance_dos` | **Cambia**: `a_alcance` en vez de `contacto`. La lanza sigue con `alcance_dos` |
| `alcanza(fichas, i, j)` | equipamiento | Si alguna de sus armas llega | **Queda**. En la unión ya pasan por acá los siete lugares que emiten `Atacar` y la reacción, así que el cambio de `llega` les llega a todos |
| `terreno::alcance_dos`, `medio`, `ANILLO`, `a_dos` | equipamiento | La lanza a dos, en el mismo nivel | **Queda** (ver la pregunta 1) |
| `terreno::clase_entre` | acrobacias | Clasifica un par de casillas; nadie la usa | **A decidir** (pregunta 6) |
| `Encuentro::apoyado` | acrobacias | Suelo, pared o superficie; nadie lo usa | **A decidir** (pregunta 6) |

### Mapa de peligro y postura

| Pieza | Qué hace hoy en la unión | Queda, cambia o desaparece |
|---|---|---|
| `peligro::ataque` | Junta las casillas a dos de la lanza (nuestro) con el cubo de 27 casillas, cada una preguntada al terreno (acrobacias) | **Queda si la medición da bien**; si no, **cambia** a una lista por casilla armada una vez, como hicimos con `a_dos` (propuesta mía). El cubo incluye la casilla misma: con un rival parado en `p` la llegada da 0 en vez de 1. Es un caso de borde y no lo cambiaría |
| `peligro::alcanzan_pronto` y el resto del inventario del contrato 18 §6 | Contacto más lanza | **Queda** |
| Postura: `EsqueletoEvaluador`, `Evaluador`, `choque`, `formacion`, `simulacion` | Contactos más `a_dos`; el esqueleto solo tiene suelo firme y saca a propósito las aristas de trepar, saltar y nadar (contrato 17 §6.3) | **Queda**. Como la postura no ve a nadie en una pared ni en el agua, el golpe vertical no le cambia nada. Se anota como límite conocido |
| `amenaza.rs` (`anotar_amenaza`) | Por dónde vino el rival trabado, por contacto | **Queda** (contrato 18 §6) |

### Golpe y estado de la ficha

| Pieza | Qué hace hoy | Queda, cambia o desaparece |
|---|---|---|
| `Ficha.derribado`, `fallos_trepando`, `fallos_saltando` | Estado de las acrobacias | **Queda** |
| `encaro`, `resolver_golpe`, `como_golpear`, `elegir_golpe` | No miran si el blanco está derribado | **Queda**: el contrato 18 §8 ya dice que al derribado se le pega con las mismas reglas, sin bono, y que usa su escudo. Así está hoy |
| `atacar_al_alcance` | Ataca a quien pelea o está derribado | **Queda** |
| `dano_de_caida` | Suma un golpe sin tirada, sin escudo ni salvación | **Queda**: es lo que dice el contrato 18 §8 |
| Equipo al nadar, trepar o saltar | No cambia nada: se nada con escudo grande y coraza | **A decidir** (preguntas 2 y 3) |

### Tablero

| Pieza | Qué hace hoy en la unión | Queda, cambia o desaparece |
|---|---|---|
| La `v` del derribado (terminal) | Siempre en la columna `+1` | **Cambia**: va en `columna_lado`. Si la ficha mira a la izquierda, la `v` hoy tapa la letra |
| `encuadre::guardia` | No mira si está derribado; «cerca» mide solo en el plano, así que un rival cuatro niveles más arriba en la pared cuenta como a dos | **Cambia**: «cerca» también mira el nivel (propuesta mía). Lo del derribado depende de la pregunta 4 |
| La pasada que dibuja en la casilla vecina | Dibuja escudo o arma también para el derribado | **Cambia** según la pregunta 4 |
| `pieza_al_lado` con el que nada | La fila de abajo no se dibuja (sumergida); arriba, el torso con la punta de la lanza | **Queda** (pregunta 5) |

### Pruebas y combates de prueba

| Pieza | Qué pasa | Queda, cambia o desaparece |
|---|---|---|
| `de_prueba.rs`, `combate_tres()` | Le faltan `clase_grupo` y `clase_rivales` | **Cambia**: persona para los dos bandos, como el resto de la serie (contrato 18 §9) |
| `de_prueba.rs`, dos llamadas a `c.encuentro(&mundo, &mut azar)` | Les falta `&ClasesPersonaje::de_prueba()` | **Cambia** |
| `peligro.rs`, una prueba que desarma `alcance_rival` | Ahora es de tres elementos: `\|(_, t, _)\|` | **Cambia** |
| Combates con clases del contenido en Tres travesías | No existen | **A decidir** (pregunta 7) |

## Alcance

### Incluido

- Cerrar la unión (paso 0).
- La regla única de alcance: el cubo de 1 para todas las armas y la lanza a
  dos.
- Medir el mapa de peligro con el cubo y, si cuesta, la lista por casilla.
- Tablero: la `v` con el espejo, la guardia con el nivel y lo que se decida
  para el derribado.
- Las pruebas que no compilan, más una prueba crítica del alcance vertical.
- Actualizar los contratos 17 y 18 y el plan 099.

### No incluido

- Lo de la [revisión](../../tecnica/acciones/revision-acrobacias-2026-12-26.md)
  que es de la rama de acrobacias, salvo lo que se decida traer: caer al
  agua, el botín tomado desde el agua, el incapacitado en el agua que no se
  ve y las capacidades fijas.
- Que la postura trepe, salte o nade.
- Reglas nuevas de equipo en el agua o en la pared, si se decide que no van
  ahora.

## Precondiciones

- Tu visto bueno para cerrar la unión con un commit (paso 0).
- Tus respuestas a las preguntas de abajo.
- Saber si la otra copia sigue trabajando en la rama de acrobacias: después
  del commit de la unión, tiene que traerlo antes de seguir, o los arreglos
  de la revisión se hacen acá.

## Preguntas para decidir

1. **¿La lanza llega a dos niveles arriba o abajo?** Hoy la lanza llega a dos
   solo en el mismo nivel y el cubo da uno en vertical. Con la regla de las
   acrobacias para alcance 2, la lanza le pegaría al que trepa dos niveles
   más arriba. **Recomiendo** dejarla como está: el cubo de 1 para todos y la
   lanza a dos en el plano. Es la suma de los dos contratos sin regla nueva.
2. **¿El equipo pesa al nadar?** Hoy se nada con escudo grande, lanza y
   coraza, sin diferencia. El plan 098 lo dejó fuera. **Recomiendo** dejarlo
   así en esta integración y anotarlo como trabajo posterior.
3. **¿Y al trepar o saltar?** Igual que la anterior. Misma recomendación.
4. **¿Qué se ve del derribado?** Hoy se ve la letra y una `v` gris al lado.
   Con lo nuestro, además, el escudo o el arma en la casilla vecina si hay
   un rival cerca. **Mi propuesta:** el derribado no está en guardia, así que
   solo letra y `v`, sin piezas al lado.
5. **¿Qué se ve del que nada?** Hoy se ve el torso con la punta de la lanza,
   y el escudo o el arma en la vecina según la guardia. **Mi propuesta:**
   dejarlo así.
6. **¿Borro `Encuentro::apoyado` y `terreno::clase_entre`?** Son de la otra
   rama y nadie los usa. Si la otra copia sigue trabajando, puede que los
   necesite; por eso pregunto antes.
7. **¿Sumo combates con clases en Tres travesías?** Por ejemplo, caballeros
   contra guardias con lanza, para ver lanzas y escudos en el foso y en el
   muro. Si no, la serie solo los prueba con persona contra persona.

## Pasos

0. [x] **Cerrar la unión.** Hecho en `89f518c`. Sacar el marcador `alcance_golpe`, adaptar las
   cuatro pruebas de la tabla y hacer el commit de la unión. Antes, compilar
   con `cargo build --release` y `cargo build`, y correr las tres suites: las
   fallas tienen que ser las de base.
1. [x] **Una sola regla de alcance.** Hecho: `llega` usa el contacto **o**
   `a_alcance` (desviación: el cubo solo no alcanza, porque en una escalera
   lo corta el escalón y se perdían golpes que hoy existen); la lanza sigue con `alcance_dos`. Se resuelve lo que se decida
   en la pregunta 6. Prueba crítica: con espada se le pega desde el piso al
   que está en la pared un nivel más arriba, y la lanza no le llega a dos
   niveles (o sí, según la pregunta 1).
2. [x] **Medir el mapa de peligro.** Ver el resultado abajo. Banco sin `GRABAR` y `medicion_pulsos`,
   contra `7445a8d`. Los desenlaces cambian por las acrobacias, así que se
   comparan los tiempos por pulso y del esqueleto, y los desenlaces solo en
   los escenarios que están en las dos. Si `ataque` sube, la lista por casilla
   (propuesta mía) y volver a medir.
3. [x] **Tablero.** Hecho con las propuestas de las preguntas 4 y 5. La `v` en `columna_lado`; la guardia con el nivel; el
   derribado y el que nada según las preguntas 4 y 5. Captura para que lo
   veas.
4. [ ] **Combates de prueba**, según la pregunta 7 (sin responder).
5. [x] **Documentos.**
   - Contrato 17 §6.1.3: el alcance ya existe y es el del arma.
   - Contrato 18 §5 y §8: el cubo es el alcance 1 del golpe.
   - Plan 099: el equipamiento lo trata este plan.
   - Índice de pendientes.

## Verificación

- [ ] Compila sin avisos nuevos en `release` y en `debug`.
- [ ] Las tres suites dan solo las fallas de base (núcleo 3, app 1,
      terminal 39).
- [ ] La prueba crítica del alcance vertical pasa.
- [ ] El banco y `medicion_pulsos` quedan anotados, con el pulso cerca de
      `7445a8d`.
- [ ] Jugás Tres travesías y uno de los combates con clases, y ves bien al
      derribado y al que nada.
- [ ] Se cumplieron los controles y la definición de terminado de
      `docs/metodologia-desarrollo.md`.

## Riesgos y decisiones operativas

- **Dos ramas abiertas a la vez.** Si la otra copia sigue con las
  acrobacias, cada arreglo de un lado va a chocar con el otro. Conviene que,
  después del commit de la unión, la otra copia lo traiga antes de seguir.
- **Rendimiento.** El cubo de 27 casillas en `ataque` y una búsqueda lineal
  por arista en la postura (ver la revisión, punto 6) pueden subir el pulso.
  Se mide antes de tocar nada.
- **`rustfmt`** archivo por archivo, sin `contenido.rs` ni `lib.rs`.

Esta sección no puede crear reglas de juego ni decisiones técnicas. Si durante
la ejecución aparece una, se actualiza y aprueba primero su documento canónico;
el plan solo registra el enlace y el efecto sobre el trabajo.

## Resultado de la implementación

> Completar antes de mover a `completados/`.

- Fecha de finalización: 2026-12-26 (sin verificación jugable).
- Resultado:
  - Preguntas 1 a 5 resueltas con las recomendaciones del plan: la lanza a
    dos solo en el mismo nivel; el equipo no cambia al nadar, trepar ni
    saltar; el derribado sin piezas al lado y la `v` con el espejo; el que
    nada queda como estaba; la guardia mide también el nivel.
  - Preguntas 6 y 7 sin responder: `apoyado` y `clase_entre` siguen (dos
    avisos) y no hay combates con clases en Tres travesías.
- Verificaciones ejecutadas:
  - `cargo build --release` y `cargo build`: solo los dos avisos de la
    pregunta 6.
  - Suites: núcleo 3, app 1 y terminal 39 fallas, las de base.
  - Prueba crítica en `el_cubo_de_golpe_no_es_el_contacto`.
  - `medicion_pulsos` (media por pulso, Calles ordenado / Calles viejo /
    Palacio / Gran puerto / Descampado):
    - `7445a8d` (equipamiento, antes de unir): 4,0 / 1,9 / 5,3 / 3,1 / 2,6 ms;
    - `5ed1fd0` (acrobacias sola): 23,2 / 24,1 / 13,0 / 9,7 / 4,1 ms;
    - `89f518c` (unión): 25,2 / 25,0 / 13,0 / 9,8 / 4,3 ms;
    - este plan: 23,6 / 24,2 / 12,5 / 9,6 / 4,3 ms.
  - **El pulso es entre 2 y 12 veces más lento, y viene de la rama de
    acrobacias**, no de la integración. La generación también se duplica.
  - Banco (`capacidad_combate`, sin `GRABAR`): fuera de tolerancia, sobre
    todo en «pulsos sin progreso»; la referencia es anterior a las
    acrobacias, así que no se puede separar qué parte es de cada rama.
- Desviaciones respecto del plan: `llega` conserva el contacto (paso 1).
- Trabajo posterior: encontrar la lentitud de las acrobacias (punto 11 de la
  revisión) antes de grabar una referencia nueva del banco.
