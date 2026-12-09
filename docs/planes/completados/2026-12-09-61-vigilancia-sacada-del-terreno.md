# Plan: vigilancia sacada del terreno

| Campo | Valor |
|---|---|
| ID | PLAN-2026-061 |
| Estado | Completado |
| Creado | 2026-12-09 |
| Actualizado | 2026-12-09 |

## Resultado buscado

Los puestos de guardia, los pasos tácticos y el lugar donde se guarda el
tesoro o el cautivo salen de un análisis del escenario, no de una lista
escrita a mano por receta. Todo encuentro con guardias empieza sin alarma y
con los guardias en sus puestos. El grupo empieza conociendo solo lo que ve
desde la entrada. Es la etapa 3 de la [hoja de ruta](../generacion-de-escenarios.md).

Para el jugador:

- En cualquier escenario con defensores, el ataque empieza infiltrándose.
- El jefe espera en su lugar de honor, mirando hacia por donde se entra.
- En Zarabad ya no te ven venir.
- Lo que el grupo no ve desde la entrada empieza desconocido.

## Referencias

- [Contrato 15](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md):
  - [4.4, plano](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md#44-plano-y-herramientas-de-dibujo)
    (`espacio_entrada` y `espacio_blanco`; desaparece `conocidos`);
  - [4.6, análisis](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md#46-análisis);
  - [4.9, `generar`](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md#49-encuentrogenerar)
    (orden y conocimiento inicial);
  - [4.10](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md#410-cambios-en-encuentro)
    (`puestos_de_guardia` desaparece);
  - I7 y [8.2](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md#82-propiedades-core);
  - [9, riesgos](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md#9-riesgos).
- Plan anterior: [PLAN-2026-060](./2026-12-09-60-tipo-y-semilla-del-lugar.md).

## Alcance

### Incluido

- Core: `generacion/analisis.rs` con `Analisis` (puestos, lugar del jefe,
  lugar resguardado y pasos tácticos) según 4.6.
- Core: `Plano` gana `espacio_entrada` y `espacio_blanco`, que ponen las
  recetas; pierde `conocidos`.
- Core: se borran los puestos escritos a mano de `legado.rs` y los pasos
  tácticos escritos a mano del campamento.
- Core: el cautivo empieza en el lugar resguardado y el tesoro también.
- Core: el encuentro armado conoce solo el espacio de la entrada y se asoma.
- Core: la validación de recorridos se hace después de apostar, como pide 4.9.
- Pruebas: análisis por receta (el campamento da lo que dice 4.6), I7 con 64
  semillas, y las pruebas del combate que dependían de entrar sin guardias.

### No incluido

- `Punto::Tesoro` y `Punto::Cautiverio`: llegan con la primera receta que los
  deje (etapa 5). Hasta entonces vale la regla de reserva de 4.6.
- Los nombres de `encuentro:referencia` siguen como están: se van con las
  recetas actuales (4.10).
- Participantes deducidos y colocación por papel (etapa 4).

## Precondiciones

- PLAN-2026-060 implementado. Está sin comitear porque espera la prueba manual
  del usuario; este plan trabaja encima.

## Pasos

1. [x] **Plano.** `espacio_entrada` y `espacio_blanco` en `Plano`, puestos por
   las recetas actuales y el descampado. Fuera `conocidos`.
2. [x] **Análisis.** `analisis.rs`: espacios por distancia al blanco en el
   grafo de conexiones; accesos como componentes de casillas en contacto con
   un espacio más lejano; puestos, rondas, lugar del jefe, lugar resguardado y
   pasos tácticos con `derivar_rodeos`. El análisis no mira a los
   participantes.
3. [x] **`generar`.** Orden: receta, colocación transitoria, armado, análisis,
   cautivo y tesoro al lugar resguardado, ajuste a la misión, apostar,
   asomarse y validar (geometría y recorridos). Se borran `puestos()` de las
   recetas.
4. [x] **Conocimiento.** El armado conoce solo `espacio_entrada`;
   `asomarse` descubre el resto que se ve.
5. [x] **Pruebas del core.** Análisis del campamento: jefe en el lugar de
   honor, un centinela por paso del barranco y una ronda entre ellos. Palacio:
   puestos en las dos puertas de cada salón. I7 para cada tipo con receta,
   cada misión y 64 semillas. Ajustar las pruebas del combate que suponían
   entrar sin guardias.
6. [x] **App y terminal.** Ajustar las pruebas que dependían de los puestos o
   del conocimiento viejo.
7. [x] **Barrido.** Desenlaces contra Kazir (`registrar_combates_contra_kazir`)
   antes y después, para medir el cambio.
8. [x] **Documentación.** Contrato 15, hoja de ruta y resultado.

## Verificación

- [x] La prueba de huellas fija solo el terreno y da los valores de la etapa
      1, salvo DosAlturas con tres defensores (ver el resultado).
- [x] `cargo test` de core, app y terminal: solo las fallas previas.
      `escenarios_simples_conectados_distintos_y_jugables` pasa desde «sin
      paso oculto» (ver el resultado).
- [x] `cargo clippy --all-targets` sin advertencias nuevas y `cargo fmt`.
- [x] Prueba manual del usuario (probada por el usuario el 2026-12-09 hasta donde da el reparto actual; no encontró problemas salvo el rescate de una esclava (Rima), corregido en PLAN-2026-062) (8.6): Miraz y Zahrim en palacio con guardias
      en sus puestos y sin alarma; Kazir con centinelas en los pasos y una
      ronda; robar la copa y rescatar a Tamin; Gorun; una infiltración sin
      paso oculto (esperan la ronda y preguntan).

## Riesgos y decisiones operativas

- **Desenlaces.** Con puestos en todos lados, los ataques empiezan
  infiltrándose. Es el cambio buscado (contrato 15, 9); el barrido lo mide.
- **Accesos anchos en terrenos abiertos.** En las recetas sin muros, la
  frontera entre espacios es una columna entera y la cubre una ronda.
- **Análisis sobre el encuentro armado.** Las reglas de movimiento (suelo,
  vecinos, escaleras) son del `Encuentro`; el análisis corre sobre el
  encuentro recién armado y solo lee su geometría.

## Resultado de la implementación

- Fecha de finalización: 2026-12-09.
- Resultado: `generacion/analisis.rs` deduce los puestos, las rondas, los
  pasos tácticos y el lugar resguardado de la geometría. Se borraron los
  puestos y los pasos escritos a mano. El cautivo y el tesoro empiezan en el
  lugar resguardado. El grupo conoce al llegar el espacio de la entrada y lo
  que ve desde ahí. El campamento da lo que pide 4.6. El palacio vigila cada
  puerta de cada sala, con una ronda por sala.
- Verificaciones ejecutadas:
  - Huella del terreno comparada caso por caso con la etapa 1 (1152 casos):
    iguales salvo los 32 de DosAlturas con tres defensores al matar y al
    rescatar, que antes fallaban y ahora salen.
  - `cargo test -p desert-tiger-core`: pasa todo salvo
    `recorrer_todos_los_medios_sin_desfase` (previa). Con «sin paso oculto»
    pasa también `escenarios_simples_conectados_distintos_y_jugables`. Hay
    pruebas nuevas para la decisión (robo en el palacio, emboscada en el
    bosque), para Liberado, para auxiliar y para el cruce de compañeros.
    Barrido de robo, robo con cinco guardias y rescate (6 semillas, eligiendo
    cargar, a la carrera o defenderse): los 54 casos terminan.
  - `cargo test -p desert-tiger-app`: pasa todo. La prueba de la sangre, que
    fallaba antes, ahora pasa porque cambió la escena; el error del cuadro de
    impacto no se corrigió.
  - `cargo test -p desert-tiger-terminal`: solo las 39 fallas previas.
  - Combates contra Kazir (8 semillas, `registrar_combates_contra_kazir`):
    todos terminan; 4 éxitos, 2 retiradas y 2 capturas. En todos el grupo
    llega al mirador sin ser visto.
- Problemas encontrados:
  - **Emboscar sin paso oculto.** Si el grupo no podía avanzar sin entrar en
    la vista de un guardia, esperaba para siempre: sin alarma, sin decisión
    y sin bloqueo. Pasaba en el bosque y en el recinto, donde antes no había
    puestos. En el bosque, tres guardias forman una franja: la ruta sigilosa
    veía un hueco más allá de su horizonte que se cerraba al acercarse, y el
    grupo iba y venía al ritmo de la ronda. **Resuelto** con la decisión del
    usuario (contrato 14, sección 8, «Sin paso oculto»): `planes/sigilo.rs`
    mide el avance de `Infiltrarse` y `Emboscar` hacia su meta; si no avanzan
    en una vuelta de la ronda más larga (o 4 pulsos sin rondas), el jugador
    elige formar línea y cargar (`Arrimarse`, ahora también al infiltrarse),
    ir a la carrera (`PorElJefe` o `AlObjetivo`) o retirarse. Liberado el
    cautivo con la alarma dada, `Salir` pregunta si se hacen fuertes con él o
    salen corriendo.
  - **Auxiliar a un caído que no se mueve.** En un campamento (semilla 3),
    con el jefe muerto y un compañero caído del otro lado, la decisión
    «¿auxiliar o abandonar?» se repetía y nadie se movía. **Resuelto**, en
    dos partes. Auxiliar se ofrece solo si queda adentro alguien capaz que
    puede llegar hasta un caído (`auxilio_posible`), y responder reabre los
    planes. La causa del atasco era el movimiento: dos compañeros que querían
    cruzarse en un paso angosto se bloqueaban mutuamente. Ahora los
    compañeros que se cruzan o rotan se mueven juntos; entre rivales, no
    (`movimientos_permitidos`).
- Desviaciones respecto del plan:
  - El análisis corre después de la colocación transitoria, sobre el
    encuentro armado (contrato 15, 4.6).
  - Las casillas de los pasos tácticos son las del hueco, del lado de afuera
    (contrato 15, 4.6).
  - `nuevo_de_prueba` abre el combate con `abrir_combate`; las pruebas de
    vigilancia usan los puestos nuevos del palacio.
  - El paso 7 se hizo con los registros contra Kazir; no hay medición de
    antes porque la etapa 2 está sin comitear en el mismo árbol.
- Trabajo posterior: PLAN-2026-062, participantes deducidos, con la
  disciplina de los defensores (diseño 3.5); campamento abierto y palacio no
  lineal en la etapa 5.
