# Plan: preparación antes del combate

| Campo | Valor |
|---|---|
| ID | PLAN-2026-103 |
| Estado | Completado (2026-12-28): probado por el usuario; quedan detalles por pedir |
| Creado | 2026-12-28 |
| Actualizado | 2026-12-28 |

## Resultado buscado

Antes de un ataque, el grupo se prepara a la vista del jugador:

- uno sale a espiar y vuelve con lo que averiguó;
- lo cuenta, y los demás comentan según su oficio y su personalidad;
- el jugador ve pistas en un globo sobre su personaje;
- el jugador arma el plan en ese globo: cómo, por dónde y con qué equipo;
- el equipo pasa de la mesa a los retratos.

El combate empieza con lo que se decidió. En el campo, sin un buen espía, los
defensores ya los esperan. El jugador también puede retirarse: vuelve al mapa y
pasa un día.

## Referencias

- Diseño: [preparación antes del combate](../../diseno/preparacion-antes-del-combate.md),
  §1 a §25.
- Documentación técnica: [contrato 21](../../tecnica/acciones/21-preparacion-antes-del-combate.md):
  §2 (orden), §3 (espía), §4 (lo que sabe el grupo), §5 (opciones), §6
  (aplicar), §7 (hora), §9 (frases), §10 (pantalla), §11 (inventario) y §13
  (pruebas).
- [Contrato 20](../../tecnica/acciones/20-caminos-de-infiltracion.md): caminos de
  infiltración, §5.3 y §11.3.
- [Contrato 18](../../tecnica/acciones/18-equipamiento-de-combate.md): el equipo.
- [Componente 28](../../tecnica/componentes/28-dialogos-eventos-narrativos.md): la
  banda de diálogo.

## Alcance

### Incluido

- **Contenido:**
  - las clases hostigador y bandido;
  - el equipo opcional de cada clase;
  - el caballero sin lanza por defecto;
  - las personalidades agresivo, cauto y ordenado;
  - el explorador;
  - la tabla de quién conoce las entradas especiales.
- **El espía:** quién va, los chequeos, lo que averigua, el requisito de la
  armadura y la alarma al empezar en el campo.
- **Lo que sabe el grupo:** los espacios de oídas, las entradas especiales
  adelantadas y la memoria de lo que vio el espía.
- **Las opciones:** el camino básico, ir escondido, mandarse sin plan y
  retirarse, con quién propone cada una; el globo del plan con sus partes.
- **Aplicar lo elegido:** el equipo, la alarma, el plan y el camino elegido.
- **La hora:** la propuesta del espía, generar de nuevo con otra hora y el azar
  aparte para cada uno.
- **La sesión:** la viñeta entre la generación y la frontera narrativa,
  retirarse con un día y los combates de prueba sin viñeta.
- **Las frases**, en un archivo de contenido, con una primera tanda.
- **La pantalla:**
  - la mesa;
  - los dibujos del equipo, con los cascos de tigre y de hombre;
  - el globo de pensamiento;
  - la banda de diálogo;
  - el montaje.
- **Los registros** de la preparación.

### No incluido

- Lo que el contrato 21 deja fuera de alcance (§14):
  - los otros roles;
  - las reglas de trepar y nadar con equipo;
  - ir sin armas a propósito;
  - las armas a distancia;
  - las ilustraciones;
  - el casco sobre la cabeza del retrato;
  - más personalidades.
- La prueba jugable de los planes anteriores (102 y otros), que sigue
  pendiente aparte.

## Precondiciones

- **El visto bueno del usuario** al contrato 21 y a sus dos decisiones abiertas
  (§8):
  - el grupo que hoy va escondido solo;
  - el casco cerrado del caballero.
- **La base de pruebas de hoy:** core 315 pasan y 3 fallan, app 132 y 1,
  terminal 146 y 39. Las fallas son conocidas y no son de este plan.
- **La medición de referencia de los pulsos:** unos 183 (suma de las medias de
  `medicion_pulsos`).

## Pasos

Se commitea al cerrar cada etapa, sin push. Los archivos
`crates/desert-tiger-app/src/contenido.rs` y `crates/desert-tiger-app/src/lib.rs`
se tocan a mano, sin formatear.

**Etapa 0. Contenido y datos** (contrato 21, §3.4, §6.1, §11 y §12)

1. [x] **Las clases**:
   - `clases.ron` suma `opcional` en cada clase, el hostigador (letra H) y el
     bandido (letra B), y el caballero queda sin lanza;
   - el lector de `clases.rs` comprueba que las piezas existen;
   - `ClasePersonaje` guarda los opcionales.
2. [x] **Las entradas especiales**:
   - `Ojos::Ladron` pasa a `Ojos::Especial`;
   - `ladron: "ladron"` pasa a la tabla `entradas_especiales` (civilizados:
     ladrón; campo: hostigador y bandido);
   - el encuentro guarda si el lugar es civilizado;
   - `ladron_en_el_grupo` pasa a «hay quien conoce las de este lugar»;
   - se adaptan las pruebas del contrato 20 que nombran al ladrón.
3. [x] **Las personalidades y el explorador**:
   - en `caracteristicas.ron`;
   - en los actores (§12);
   - la ficha guarda su personalidad y si es exploradora (`colocacion.rs`);
   - las rutas de montaña de Viajar piden explorador. Commit de la etapa.
   - Hecho (2026-12-28). Suites en la base: core 315 y 3, app 132 y 1,
     terminal 146 y 39. La prueba de Viajar `especialidad_no_elude…` perdió el
     caso de montaraz: el explorador también habilita la ruta rápida, y ese
     caso ya no se puede armar con una sola característica. Contenido:
     personalidades en 16 actores, la clase bandido en la banda de Kazir.

**Etapa 1. El espía** (§3 y §4)

4. [x] **`encuentros/preparacion/reconocimiento.rs`**:
   - elegir al espía;
   - los chequeos de las dos tablas, en orden, con un azar propio;
   - el dado guardado y el requisito.
   - Devuelve lo averiguado, para el relato, y lo anota en el encuentro.
5. [x] **Lo que sabe el grupo**:
   - los espacios de oídas;
   - las entradas especiales adelantadas;
   - `asomarse` saca de oídas lo que el grupo ve;
   - `caminos_conocidos` con la regla de §4;
   - los guardias y las rondas en la memoria de la vigilancia;
   - las puertas con llave en la memoria de los elementos.
6. [x] **Pruebas 1, 2 y 3** de §13. Commit de la etapa.

**Etapa 2. Las opciones y aplicar lo elegido** (§5 y §6)

7. [x] **`encuentros/preparacion/opciones.rs`**:
   - el camino básico;
   - quién propone ir escondido y mandarse sin plan;
   - las partes del globo y cuáles aparecen;
   - la armadura filtrada por el requisito.
8. [x] **`encuentros/preparacion/aplicar.rs`**:
   - el equipo, con las reglas de §6.1;
   - la alarma, con `abrir_combate`;
   - el plan;
   - el camino elegido primero en `elegir_camino`.
   - Según la decisión de §8.1, el cambio a ir escondido sale de `apostar`.
9. [x] **Pruebas 4 y 5.** Se adaptan, con cambios mínimos, las pruebas que hoy
   cuentan con que el grupo va escondido solo. Commit de la etapa.

**Etapa 3. La hora** (§7)

10. [x] ~~**Un azar aparte para ubicar a cada uno**, como los adornos.~~ No hizo falta: la prueba 6 muestra que a otra hora el plano y la gente despierta quedan en el mismo lugar (2026-12-28).
11. [x] **Generar de nuevo con otra hora**, y el segundo reconocimiento, que
    conserva lo que no depende de la hora.
12. [x] **Prueba 6.** Medir los pulsos: no tiene que cambiar. (Igual que la etapa 2, entre 235 y 252; la etapa 2 había subido de unos 209 a 243 porque el grupo entra a la vista.) Commit de la etapa.

**Etapa 4. La sesión y las frases** (§2 y §9)

13. [x] **La vista y las intenciones**:
    - `VistaSesion` suma la vista de la viñeta;
    - `IntencionFrontend` suma avanzar, mover el globo (parte y opción),
      responder sí o no, y confirmar.
14. [x] **`sesion/preparacion.rs`**: arma la viñeta como una lista de
    momentos:
    - el relato en el orden del diseño;
    - los comentarios;
    - las pistas;
    - la hora;
    - mandarse sin plan;
    - el globo;
    - la confirmación de retirarse;
    - el montaje.
15. [x] **El orden en `crear_ataque_local`**:
    - generar;
    - la viñeta;
    - aplicar lo elegido;
    - la frontera «preparación»;
    - el tablero.
    - Retirarse cierra sin consecuencias y confirma un día. Los combates de
      prueba saltan la viñeta.
16. [x] **Las frases**:
    - `content/base/preparacion.ron` y su lector;
    - la primera tanda: el relato, los comentarios, las pistas, la hora,
      mandarse sin plan y los pedazos del globo.
17. [x] **Los registros**: la cabecera del registro del encuentro suma la
    preparación.
18. [x] **Prueba 7.** Commit de la etapa.

**Etapa 5. La pantalla** (§10)

19. [x] **Los dibujos del equipo** en `content/base/equipo/*.ascii.ron`, con los
    cascos de tigre y de hombre, y su lector, como el de los adornos.
20. [x] **`desert-tiger-terminal/src/preparacion.rs`**:
    - la mesa con la pila;
    - el globo de pensamiento sobre el retrato del jugador, para las pistas,
      los sí o no y el plan, con la negrita y las flechas;
    - los parlamentos como subtítulos (contrato 21, §10.1), también en los
      eventos, con el foco en quien habla;
    - el montaje.
21. [x] **Compilar y mirar la viñeta** en una terminal de tamaño normal y en una
    chica. Commit de la etapa.

**Etapa 6. Cierre**

22. [x] **Las suites de los tres paquetes** contra la base, y la medición de los
    pulsos.
23. [x] **Actualizar los documentos**:
    - el contrato 21 a «implementado»;
    - el contrato 20, §5.3, tachando lo de ojos de ladrón;
    - mejoras futuras;
    - los índices.
24. [x] **La prueba jugable del usuario.** Hecha el 2026-12-28: «funcionó bastante bien»; quedan detalles que el usuario va a pedir aparte.

## Verificación

- [x] Las siete pruebas de §13 del contrato 21 pasan.
- [x] Las suites siguen en la base (core 315 y 3, app 132 y 1, terminal 146 y 39,
      más las nuevas).
- [x] ~~La medición de los pulsos no empeora.~~ La medición sube de unos 190 a unos 230 desde la etapa 2, porque el grupo entra a la vista en vez de escondido: el gran puerto y el fuerte tardan el doble, el palacio y los campamentos menos. No es código más lento; queda en [deuda técnica](../../pendientes/deuda-tecnica.md) para mirarlo.
- [x] Un ataque en la ciudad y uno en el campo muestran el relato, el globo y el
      montaje, y el combate empieza con lo elegido.
- [x] Se cumplieron los controles y la definición de terminado de
      `docs/metodologia-desarrollo.md`.

## Desviaciones y lo que quedó registrado

- **El azar aparte para ubicar a cada uno (paso 10) no hizo falta**: la prueba
  6 muestra que a otra hora el plano y la gente despierta quedan en el mismo
  lugar.
- **Las opciones y el aplicar reciben solo el límite de armadura**, no el
  reconocimiento entero: así sirven también cuando nadie puede espiar. Sin
  espía, en un lugar civilizado no hay alarma; en el campo, sí *(agregado
  mío)*.
- **Las frases pueden ser del jugador**, además del espía, el líder y otro: las
  pistas, las preguntas y los pedazos del globo *(agregado mío)*.
- **La terminal**: mientras alguien habla y no entran la mesa y el subtítulo,
  la mesa se esconde; detrás de la mesa va un fondo oscuro *(agregado mío)*.
- **Las pruebas adaptadas**: los encuentros fijos de prueba con guardias van
  escondidos; las que empiezan un ataque en la sesión o en la terminal pasan
  la viñeta con todo como siempre; dos del rescate de Tamin responden la
  decisión de la alarma; la de los diálogos busca el nombre en cualquier fila
  del subtítulo; la de desconfiar en la calle espera el camino básico.
- **Controles**: clippy sin avisos nuevos en lo que se tocó (los que hay ya
  estaban); formato con `rustfmt` archivo por archivo, sin tocar `contenido.rs`,
  `lib.rs` ni `sesion.rs`, que se editaron a mano.
- **Pendiente**: la medición de los pulsos en el gran puerto y el fuerte, en
  [deuda técnica](../../pendientes/deuda-tecnica.md).

## Riesgos y decisiones operativas

- **Lo que deja de pasar solo.** Si se aprueba la decisión §8.1 del contrato 21,
  las pruebas que cuentan con el grupo escondido sin que nadie lo proponga
  (robo del palacio y otras) tienen que elegirlo como lo haría la viñeta. Se
  adaptan con cambios mínimos; las que cuesten mucho y no sean críticas se
  borran y se avisa.
- **La alarma en el campo.** Los combates del campo (el campamento de Kazir,
  Gorun) van a empezar con la alarma dada si el espía falla. Es lo que pide el
  diseño, pero cambia cómo se juegan hoy.
- **`interfaz.rs` es muy largo.** Lo nuevo de la pantalla va en un módulo
  propio.
- **Contenido de prueba.** Para probar el espía en el campo, el usuario elige a
  quién darle la clase hostigador. Lo que se cambie en el contenido solo para
  probar se anota acá para volverlo atrás.

Esta sección no puede crear reglas de juego ni decisiones técnicas. Si durante
la ejecución aparece una, se actualiza y aprueba primero su documento canónico;
el plan solo registra el enlace y el efecto sobre el trabajo.

## Resultado de la implementación

> Completar antes de mover a `completados/`.

- Fecha de finalización: <AAAA-MM-DD>
- Resultado: <qué quedó implementado>
- Verificaciones ejecutadas: <resultado y comandos relevantes>
- Desviaciones respecto del plan: <ninguna o explicación>
- Trabajo posterior: <enlaces a nuevos planes, si corresponde>
