# Plan: equipamiento de combate

| Campo | Valor |
|---|---|
| ID | PLAN-2026-096 |
| Estado | Completado (2026-12-24) |
| Creado | 2026-12-24 |
| Actualizado | 2026-12-24 |

## Resultado buscado

Cada combatiente pelea con el equipo de su clase. El arma, el escudo, el
casco y la armadura cambian el golpe como dice el diseño:
- la armadura sube el número para herir;
- las armas de guerra hacen dos heridas;
- el escudo se puede romper;
- el casco salva.

La IA elige con qué arma pega y si va a la persona o al escudo, contando qué
camino la lleva antes a dejar al rival fuera de combate. La lanza pega a dos
casillas y el mapa de peligro lo sabe. En el tablero cada clase se ve con su
letra, y el texto del combate cuenta el escudo y las salvaciones. Un
diseñador puede renombrar las piezas y armar clases nuevas en el contenido.

## Referencias

- Diseño: [equipamiento de combate](../../diseno/equipamiento-de-combate.md),
  acordado.
- Diseño técnico: [contrato 18](../../tecnica/acciones/18-equipamiento-de-combate.md),
  versión 0.7. Las etapas son las del §10.
- Cubo de golpe: [contrato 17](../../tecnica/acciones/17-acciones-acrobaticas.md);
  el [PLAN-2026-095](./2026-12-23-95-trepar.md), de trepar, sigue en
  preparación.
- Combate en capas: [contrato 16](../../tecnica/acciones/16-combate-refactor-en-capas.md).
- Combates de prueba: [PLAN-2026-094](../completados/2026-12-23-94-combates-de-prueba.md).

## Alcance

### Incluido

- Las piezas, sus tablas y los umbrales del golpe en `encuentros/equipo.rs`.
- `equipamiento.ron` y `clases.ron`, con su carga y sus seguridades; el
  catálogo de características unido con las clases y la descripción
  optativa.
- La clase y el equipo de cada ficha, asignados al armar el encuentro, y la
  clase en la sincronía de los eventos.
- El golpe con equipo: protección, heridas por arma, escudo, salvaciones,
  +10 al incapacitado, desarmado y desprevenido.
- Las preguntas de las reglas y la decisión de la IA de cómo golpear, en los
  ataques y en las reacciones.
- El alcance de la lanza en los ataques, las reacciones, el mapa de peligro y
  la postura.
- La estimación de la carga con el equipo.
- `ResultadoGolpe`, `Suceso::Salvado`, trazas, textos, efectos del encuadre,
  registro y la letra de la clase en el tablero.
- Los combates de prueba con una clase por bando, y combates nuevos con
  clases distintas.

### No incluido

- Arcos y flechas.
- La lentitud del equipo pesado (diseño §13.2).
- La lucha cuerpo a cuerpo (diseño §13.3).
- Inventario, compras, recoger o cambiar de equipo.
- La lanza dentro de la carga.
- Que la IA busque a propósito la distancia de la lanza.
- Efectos de los objetos únicos.
- Que la lanza llame la atención en la calle.
- El sonido del escudo y las salvaciones.
- El equipo en trepar, saltar o nadar.
- Clases para culturas y reinos, o una clase que lleve hacha.

## Precondiciones

- Diseño acordado con el usuario (2026-12-23 y 2026-12-24).
- Contrato 18, versión 0.6: el usuario aprobó las decisiones 1 a 16 del §11
  y este plan (2026-12-24).
- En el código la clase se llama `ClasePersonaje`; el archivo sigue siendo
  `clases.ron` (contrato 18, §3.5).
- Rama `feature/acrobatics-n-equipment`.

## Pasos

Cada etapa y sub-etapa se commitea al cerrarla, con este plan actualizado.
Antes de la etapa 1 se corren las tres suites para anotar los fallos
conocidos de partida.

Fallos de partida (2026-12-24, `--release`): núcleo 3 (`recorrer_todos_los_
medios_sin_desfase`, `ciclo2_comandos_locales_…`, `diagonales_sin_cortar_
esquinas_…`), app 1 (`acampar_consulta_estado_actual_…`), terminal 39 (las de
campamento, interfaz y música de siempre).

1. [x] **Modelo, contenido y asignación.** Nadie usa el equipo todavía, y el
   juego no cambia (contrato 18, §3).
   1. [x] `equipo.rs`: piezas, `Equipo`, `ClasePersonaje`,
      `ClasesPersonaje`, `IdClasePersonaje`, `Lado`, `Encaro`, tablas y
      umbrales. `Ficha` suma `equipo` y `clase_personaje`.
      Hecho: las fichas salen con equipo vacío y sin clase hasta la 1.3. El
      módulo lleva `allow(dead_code)` hasta la etapa 2. Dos pruebas: la tabla
      de armaduras del diseño, y escudo, incapacitado, desprevenido y
      desarmado.
   2. [x] Contenido: `equipamiento.ron` y `clases.ron` con las seis clases y
      sus descripciones, y `caballero` en el príncipe y su sirviente. Carga
      en `contenido.rs` con las seguridades del §3.4. El catálogo de
      características se une con las clases y la descripción pasa a ser
      optativa.
      Hecho: la carga vive en `crates/desert-tiger-app/src/clases.rs`, como
      `gente.rs`. Sin `clases.ron`, todos son personas con espada; con él,
      `equipamiento.ron` es obligatorio. Las descripciones de las clases solo
      dicen su equipo (redacción provisoria). `clases.ron` acepta los campos
      optativos sin `Some(...)`, y en `caracteristicas.ron` la descripción
      optativa también se escribe suelta. Una prueba: el contenido base carga
      y las seguridades rechazan. Las suites dan los fallos de partida.
   3. [x] `generar` y `generar_forzado` reciben las clases y el `Encuentro`
      las guarda. La colocación asigna clase y equipo, y dos clases dan error.
      La serie de prueba de la app pasa las clases. `CombateDePrueba` fija la
      clase de cada bando, persona por defecto. Las pruebas del núcleo usan
      clases de prueba con todo en persona.
      Hecho: `generar` y `generar_forzado` reciben `&Arc<ClasesPersonaje>`
      después del mundo, y `Encuentro::clases()` las devuelve. Los
      participantes que no pelean (sirviente, gente) salen sin clase y sin
      equipo. `CombateDePrueba` tiene `clase_grupo` y `clase_rivales`
      (persona si faltan) y las aplica al final, también en el palacio. Las
      suites dan los fallos de partida.
   4. [x] `aplicar_comandos` compara también la clase.
   5. [x] Pruebas críticas:
      - las tablas;
      - las seguridades de carga;
      - que el contenido base cargue;
      - la sincronía con el actor.

      Las suites dan los mismos fallos de partida y la serie `--combates` no
      cambia.
      Hecho (2026-12-24): las tablas y los umbrales (`equipo.rs`), la carga y
      sus seguridades con el contenido base (`clases.rs` de la app) y la
      sincronía (`la_clase_de_la_ficha_sigue_al_actor`). Las suites dan los
      fallos de partida. La serie se comparó jugándola entera con la semilla
      1 en este commit y en `5eef69c`: los resultados de los diez combates
      salen idénticos.
2. [x] **Golpe** (contrato 18, §4 y §7).
   1. [x] Las preguntas (`caras_*`, `golpes_para_*`), con una prueba de que
      coinciden con la resolución para el mismo dado.
      Hecho: `equipo.rs` define las tiradas (`acierta`, `hiere`,
      `dana_escudo`) y las caras las cuentan sobre los veinte dados; la
      resolución va a usar esas mismas tiradas, así que coinciden por
      construcción. `caras_salvacion` da las caras de cada tirada, en orden.
      Prueba: las caras del escudo y los golpes para romper e incapacitar.
   2. [x] `resolver_golpes` con los umbrales:
      - protección y heridas por arma;
      - +10 al incapacitado y desarmado;
      - el desprevenido sin equipo;
      - salvaciones, también para el acorralado.
      Hecho: `resolver_golpes` arma el `Encaro` (`Encuentro::encaro`) y usa
      `acierta`, `hiere` y `heridas` de `equipo.rs`. `FormaDeGolpe` vive en
      `equipo.rs`; hasta la 2.5 cada uno pega con su principal a la persona.
      `Suceso::Salvado` ya se emite (no es progreso; el seguimiento lo cuenta
      del que pega). **Agregado mío:** un golpe que hiere y se salva queda
      como acierto justo: el atacado cede (o se frena, si era reacción). Las
      pruebas que llaman a `resolver_golpes` usan `golpear::con_principal`.
      Las suites dan los fallos de partida.
   3. [x] El golpe al escudo: su tabla, sin empujón ni desborde, y la
      reacción que lo daña frena.
   4. [x] `ResultadoGolpe`, `Suceso::Salvado` y la traza. Cada consumidor de
      `Suceso::Golpe` se revisa uno por uno, según el §7.
      Hecho (2.3 y 2.4 juntas, porque el golpe al escudo necesita el
      resultado): el golpe al escudo tira el d20 contra la tabla; si el escudo
      ya no está en juego, va a la persona. Las heridas del escudo se aplican
      desde la instantánea, como las de la persona. `Traza::Golpe` suma la
      forma, la protección y las salvaciones, y el registro de combate las
      escribe. Consumidores: el encuadre de la herida y el que busca al caído
      miran solo `Acierto`; la marca del tablero, cualquier resultado que no
      sea `Fallo`; el texto dice «le daña el escudo» o «le rompe el escudo»
      (los nombres de `equipamiento.ron` llegan en la etapa 6). La
      vigilancia, la carga, el devolver golpes, los participantes y el
      detector de golpes a quien no pelea cuentan cualquier golpe, y quedan
      como estaban.
   5. [x] `elegir_golpe` y `como_golpear` en la dirección. La forma va en
      `Intento::Atacar` en los seis lugares, y la reacción la pide en
      `fase_golpes`.
      Hecho: `direccion/golpe.rs` tiene `elegir_golpe`, `como_golpear` y
      `atacar(i, j)`, que arma el intento con la forma; los seis lugares lo
      usan. La reacción de `fase_golpes` llama a `como_golpear` sobre la
      instantánea. Los costos se comparan como fracciones enteras.
      **Desviación:** sin escudo en juego, el contrato dice «el arma con más
      caras de herida»; uso el mismo costo del camino directo (golpes para
      incapacitar sobre caras), que también cuenta que la lanza deja fuera de
      combate de un golpe. Con una sola arma da lo mismo. Prueba: la tabla
      del diseño, el escudo grande, el incapacitado y el desarmado.
   6. [x] Pruebas críticas del golpe, el escudo y la elección (§9). Se
      adaptan las pruebas de la app que pelean contra guardias con equipo y
      las que le pegan a un incapacitado con un dado bajo.
      Hecho (2026-12-24): `golpe_con_equipo_a_la_persona` (espada contra
      malla, maza contra sano, el casco salva, el incapacitado con +10 y sin
      el escudo chico) y `golpe_al_escudo` (el hachazo lo rompe sin empujar
      ni pasar a la persona, la reacción que lo daña frena, roto ya no es
      blanco), en `direccion/combate.rs`; la elección suma el desprevenido.
      El desprevenido sin equipo queda en la prueba de umbrales de
      `equipo.rs`. Ninguna prueba de la app hizo falta adaptarla, y la serie
      de combates sigue terminando. Las suites dan los fallos de partida.
3. [x] **Alcance** (contrato 18, §5).
   1. [x] `alcance_golpe` y `llega` por arma, con la lanza a dos casillas
      por las del medio.
   2. [x] Los seis lugares y la reacción usan el alcance. En la misión de
      matar, atacar mira el alcance, y tomar y liberar siguen con el
      contacto.
   3. [x] Pruebas:
      - la lanza llega por encima de una persona;
      - no llega por encima de una pared ni rodeándola;
      - la reacción del lancero frena a quien se acerca.

   Hecho (2026-12-24): `terreno::alcance_dos` mira las casillas del medio;
   `Encuentro::llega` (por arma), `alcance_golpe` (contrato 17) y `alcanza`
   (entre dos fichas, con alguna de sus armas). `como_golpear` solo ofrece
   las armas que llegan. `atacar_en_contacto` pasa a llamarse
   `atacar_al_alcance`. En la misión de matar, atacar al objetivo mira el
   alcance antes que el contacto con su lugar. **Agregado mío:** además de
   pared y sólido, cortan el golpe un obstáculo y una puerta cerrada en el
   medio, como cortan la diagonal del contacto. Una prueba cubre la persona
   en el medio, la pared, el rodeo y la reacción del lancero. Las suites dan
   los fallos de partida.
4. [x] **IA de la carga** (contrato 18, §6). `Combatiente` guarda el equipo,
   y `hiere()` usa las preguntas, el camino que elegiría y las salvaciones.
   Una prueba: con espada y sin armadura estima lo mismo que hoy. Se mide con
   el banco, sin regrabar.

   Hecho (2026-12-24): `Combatiente` guarda su `Lado`; `hiere()` arma el
   `Encaro`, toma el costo del camino de `golpe::elegir` (que ahora devuelve
   la forma y su costo) y lo multiplica por lo que no salvan las piezas.
   `golpes_para_incapacitar` da al menos 1: al incapacitado, el golpe que lo
   mata. Prueba: con espada y sin armadura, la estimación es la de antes.

   Banco (sin `GRABAR`, contra la referencia de antes de este plan; mide las
   etapas 2 a 4 juntas): fuera de tolerancia, como se esperaba. Tiempo por
   pulso: mediana 3,5 ms, máximo 130,8 ms. Lo que más cambia: desaparecen
   las capturas del grupo y casi todas sus retiradas (el príncipe y su
   sirviente ahora son caballeros); en Calles con río y Palacio ordenado
   suben los «sin desenlace», y en Palacio viejo los pulsos hasta el
   objetivo pasan de 145 a 160 y de 122 a 136 en Calles con río.
5. [x] **Mapa de peligro y postura con el alcance de la lanza** (contrato 18,
   §6).
   1. [x] Inventario de cada uso del contacto en `peligro.rs`, `amenaza.rs` y
      la postura: cuál pasa al alcance y cuál queda en contacto. Se escribe en
      el contrato 18 y se revisa con el usuario. No hay código hasta su visto
      bueno.
   2. [x] La implementación del inventario aprobado.
      Hecho: aprobado por el usuario el 2026-12-24 (contrato 18, §6.1).
      La implementación usa `terreno::a_dos` y, en la postura, `a_dos` del
      esqueleto (vacío si nadie lleva lanza) con `Evaluador::golpea`; el mapa
      de peligro guarda sus lanceros. Las suites dan los fallos de partida.
   3. [ ] Se mide con el banco, sin regrabar. Si la decisión se vuelve
      notablemente más lenta, se avisa antes de cerrar la etapa.
      Medido (2026-12-24): tiempo por pulso, mediana 3,5 → 4,0 ms y máximo
      130,8 → 150,8 ms frente a la etapa 4 (un 15 % más). Los desenlaces
      cambian poco. Se avisó al usuario antes de cerrar.
      El usuario pidió resolverlo antes de avanzar. La medición por
      etiquetas mostró que el diseño puso el alcance fuera del grafo de
      pasos (contrato 18, §6.2).
   4. [x] Rehacer la implementación con el diseño del §6.2: el alcance en el
      grafo de pasos, la perspectiva y el esqueleto como los contactos; el
      alcance de cada ficha anotado una vez; un solo mapa de lugares en el
      intercambio. Sin cambios de comportamiento.
      Hecho: compila sin avisos nuevos; las suites fallan solo en las pruebas
      que ya fallaban (núcleo 3, app 1, terminal 39).
   5. [x] Medir como dice el §6.2 y comparar con la etapa 4.
      Medido (2026-12-24, dos corridas por versión): el pulso quedó un 6,5 %
      arriba de la etapa 4, fuera del 3 %. El esqueleto volvió a costar casi
      lo de la etapa 4; el grafo pasó de 1,95 a 3,1 ms por armado. El usuario
      pidió revisar por qué: las casillas a dos en el grafo eran un trabajo
      sobre todo el mapa en cada armado, que casi nadie usaba (contrato 18,
      §6.3). También pidió analizar `perspectiva_de` (contrato 18, §6.4).
   6. [x] Rehacer con el diseño del §6.3, con el visto bueno del usuario: el
      grafo vuelve a ser el de la etapa 4; la regla del anillo con una tabla
      fija; el esqueleto arma sus casillas a dos al crearse, si alguien que
      pelea lleva lanza; el mapa de peligro usa la regla directa. Sin cambios
      de comportamiento.
      Hecho: aprobado por el usuario el 2026-12-24, con la tabla. Compila sin
      avisos nuevos; las suites fallan solo en las pruebas de partida.
   7. [x] Medir como dice el §6.3 y comparar con la etapa 4.
      Medido (2026-12-24, con la máquina sin otros programas; una corrida de
      la etapa 4 se descartó porque la carga subió mientras corría): pulso
      medio 4,68 ms en la etapa 4 y 4,66 / 4,83 ms ahora, dentro del 3 %. El
      grafo cuesta lo de la etapa 4 (1,90 → 1,94 / 2,04 ms por armado). El
      esqueleto pasa de 199 a 580 ms: armar las casillas a dos cuesta 1 ms por
      esqueleto, la mitad en preguntas al terreno (unas 1.850 por esqueleto)
      y la mitad en armar una lista por casilla (unas 1.700). Banco sin
      `GRABAR`: mediana 3,3 ms y máximo 131,0 ms por pulso (etapa 4: 3,5 y
      130,8); los desenlaces fuera de tolerancia son los de la etapa 4.
6. [x] **Presentación** (contrato 18, §7).
   1. [x] La letra de la clase en `FichaEncuentro` y en `letra_de`.
      Hecho: `FichaEncuentro::letra` sale de la presentación de la clase
      (`E` sin clase); `letra_de` la usa para quien pelea en el otro bando.
   2. [x] Los textos del golpe con el escudo y la salvación, con los nombres
      de `equipamiento.ron`.
      Hecho: «X le daña a Y su escudo mediano», «X le rompe a Y su escudo
      mediano» y «Y se salva del golpe de X gracias a su casco abierto». Va
      «su» en vez de «el» (agregado mío): los nombres se editan en el
      contenido y «su» sirve para cualquier género.
   3. [x] Los efectos del encuadre y el registro de combate.
      Hecho: dos efectos nuevos, `Escudo` (dañado o roto) y `Salvado`, con
      frases que nombran la pieza; el tablero muestra «¡Bloquea!», «¡Se
      rompe!» y «¡Salvado!» y todavía no suenan. El registro anota el golpe
      al escudo y la salvación. Sin prueba nueva: el combate contra Kazir no
      tiene escudos; lo cubren los combates de la etapa 7.
7. [x] **Combates de prueba con clases distintas y prueba jugable.**
   - Se suman a la serie, por ejemplo, caballeros contra personas, guerreros
     ligeros contra pesados y guardias de ciudad contra ladrones.
     Hecho: tres combates de 4 contra 4 en alerta, en el vacío chico, con
     esas clases (el tamaño y la alerta los elegí yo). Con las semillas 1 a
     4 terminan los doce, sin trabas; hay golpes al escudo, escudos rotos y
     salvaciones por casco y por escudo.
     Al mirarlos apareció un error de la 6.3: el efecto del escudo y el de
     la salvación se veían en el cuadro del impacto y otra vez en el del
     movimiento. Ahora van solo al impacto, como las heridas.
     La prueba del núcleo que arma cada combate saltea los que piden clases
     del contenido (su catálogo de prueba solo tiene «persona»); esos los
     juega la prueba de la serie en la app.
   - El usuario juega la serie y el juego.
     Hecho (2026-12-24): el usuario jugó los tres combates acelerados y dio
     por bueno el resultado. Los registros muestran golpes al escudo (41
     fallidos, 4 que lo dañan y 3 que lo rompen), salvaciones por casco
     abierto y por escudo chico, y que tras romperse un escudo los golpes van
     a la persona. Contra las personas nadie apunta al escudo: con espada
     conviene el golpe directo, como pide el contrato.

## Verificación

- [x] `cargo build --release` y `cargo build` sin errores.
- [x] Las suites del núcleo, la app y la terminal con `--release`, sin
      fallos nuevos frente a los de partida.
- [x] `--combates`: hasta la etapa 6 se juega como hoy, salvo el golpe al
      incapacitado. Desde la etapa 7 incluye las clases distintas.
- [x] La prueba de elección cumple la tabla del diseño §6.
- [x] El contenido base carga, y cada seguridad del §3.4 rechaza su caso.
- [x] El banco se mide en las etapas 4 y 5 sin `GRABAR`.
- [x] Prueba jugable del usuario.
- [x] Se cumplieron los controles y la definición de terminado de
      `docs/metodologia-desarrollo.md`.

## Riesgos y decisiones operativas

- **Formato:** `rustfmt --edition 2024` archivo por archivo. Nunca
  `cargo fmt`, nunca sobre `contenido.rs` ni sobre `desert-tiger-app/src/lib.rs`.
- **Pruebas y banco:** las pruebas corren con `--release`, y las corridas
  largas, en segundo plano. El banco nunca se corre con `GRABAR`.
- **Rama:** los commits quedan en la rama, sin push.
- **Bloqueo por falta de progreso:** con equipo pesado hay más fallos
  seguidos. Si aparecen bloqueos falsos, se revisa qué es progreso, no se
  sube el número (contrato 18, §12).
- **Lanceros antes de la etapa 5:** la IA camina dentro del alcance de una
  lanza sin preverlo. Si eso arruina las cargas en las etapas 2 a 4, no se
  emparcha: lo resuelve la etapa 5.
- **Choque con las acrobacias:** `Ficha`, `generar` y los seis lugares que
  emiten ataques cambian en las dos ramas (contrato 18, §8).

Esta sección no puede crear reglas de juego ni decisiones técnicas. Si durante
la ejecución aparece una, se actualiza y aprueba primero su documento canónico;
el plan solo registra el enlace y el efecto sobre el trabajo.

## Resultado de la implementación

> Completar antes de mover a `completados/`.

- Fecha de finalización: 2026-12-24.
- Resultado: cada combatiente pelea con el equipo de su clase; las clases,
  su equipo y los nombres de las piezas se editan en el contenido. El golpe
  al escudo, la salvación por casco o escudo y el alcance de la lanza se ven
  en el tablero, en las frases y en el registro; la letra de quien pelea en
  el otro bando es la de su clase.
- Verificaciones ejecutadas: compilación release y de desarrollo; las suites
  con `--release`, con las fallas de partida (núcleo 3, app 1, terminal 39);
  la prueba de elección del golpe contra la tabla del diseño; la carga del
  contenido y sus seguridades; el banco sin `GRABAR` en las etapas 4 y 5
  (pulso dentro del 3 % de la etapa 4); la serie `--combates` con los tres
  combates de clases; la prueba jugable del usuario.
- Desviaciones respecto del plan: las casillas a dos de la lanza se sacaron
  del grafo de pasos y las arma el esqueleto solo si hay lanceros (contrato
  18, §6.3, que reemplaza parte del §6.2). En la etapa 7 apareció un error de
  la 6.3: el efecto del escudo y el de la salvación se veían dos veces; se
  arregló. La prueba del núcleo que arma cada combate saltea los que piden
  clases del contenido.
- Trabajo posterior (pedido por el usuario el 2026-12-24, sin plan
  todavía):
  - que la IA tenga en cuenta a los lanceros al formarse: la exposición de la
    formación cuenta hoy los lugares para atacar pegados, no quién le puede
    pegar (contrato 18, §6.1);
  - que la IA busque a propósito la distancia de la lanza (diseño §8);
  - el balance: el grupo con dos caballeros gana con demasiada facilidad
    (prueba jugable del rescate de Tamín); el usuario lo va a ajustar;
  - ver el equipo en el tablero: las fichas ocupan cuatro caracteres, y
    alguno podría mostrar el escudo o la lanza (idea del usuario, para más
    adelante);
  - la clase y el equipo de cada ficha en el encabezado del registro de
    combate (sugerencia mía, sin pedido del usuario).
- El equipo en el tablero (hecho después del cierre, del 2026-12-24 al
  2026-12-26, a pedido del usuario): piernas `Λ`; lanza, escudo y arma corta
  al lado de la ficha según su guardia (tranquila, en alerta, lista para
  pelear), del lado del rival, con la ficha dada vuelta si el rival está a
  la izquierda. Queda para después:
  - colores propios por personaje, junto con la letra;
  - una reunión antes del combate donde el grupo elige qué armas lleva y el
    jugador ve el equipo de cada uno;
  - los glifos siguen en prueba (el usuario los va cambiando); los que vienen
    de otra fuente no encajan del todo con la letra;
  - el hacha y la maza no se ven en ningún combate: ninguna clase las lleva
    sin lanza.
- Deuda técnica de la postura (anotada el 2026-12-24 por pedido del usuario:
  es código anterior a este plan y funciona; se revisa después, con cuidado
  de no romper lo que anda). Medido con `medicion_pulsos`, todos los
  escenarios, 150 pulsos, semilla 7, con etiquetas temporales:
  - `amenaza` se calcula sin usarse: el reparto la arma para todo el mapa en
    cada táctica (2.126 veces, 832 ms), pero solo cuenta en rutas con riesgo
    mayor que cero, que solo pide el encargo de línea (130 veces). En
    `combate.rs` se calcula y las rutas van con riesgo 0. Es además lo único
    que obliga al esqueleto a armar las casillas a dos de todo el mapa.
  - `inundar` pregunta en cada paso a tres `BTreeSet` (bloqueadas, freno,
    civiles): 34.057 veces, 2.484 ms. Con marcas densas, como
    `IndicePosiciones`, bajó un 28 % en una prueba, con los mismos
    resultados. `rutas` usa conjuntos parecidos.
  - El esqueleto guarda una lista por casilla (pasos, contactos y, desde este
    plan, las casillas a dos) en vez de una sola lista con un índice por
    casilla, como el grafo; y recorre los ~39.000 vóxeles para quedarse con
    ~1.700 casillas.
  - Los recorridos usan una cola de prioridad general aunque cada paso cuesta
    de 1 a 3 pulsos; una cola por baldes sería lineal. Sin medir.
  - `perspectiva_de` rearma la mente del grupo para todo el mapa cada vez que
    el grupo recuerda algo nuevo (contrato 18, §6.4).
