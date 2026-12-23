# Plan: combate en capas, etapa 5 — banco de capacidad, la puerta y el contexto táctico

| Campo | Valor |
|---|---|
| ID | PLAN-2026-089 |
| Estado | Completado |
| Creado | 2026-12-16 |
| Actualizado | 2026-12-17 |

## Resultado buscado

La IA del combate decide mejor con lo que ya sabe del lugar:

- cuenta que abrir una puerta y pasar son dos pulsos;
- deja de esperar de más escondida;
- usa el contexto táctico: cómo moverse por el lugar, cuándo pasan los
  guardias y dónde el lugar es una fortaleza.

Como esta etapa cambia conductas a propósito, ya no sirven las huellas
idénticas. Se reemplazan por un **banco de capacidad**: muchas partidas
corridas solas, con la IA de la etapa 4 y con la nueva, comparadas en números.
El banco es lo primero de la etapa, antes de tocar la IA.

## Referencias

- Diseño: [combate en capas](../../diseno/combate-refactor-en-capas.md),
  secciones 5 (el contexto) y 15 (decisiones confirmadas).
- Contrato: [16](../../tecnica/acciones/16-combate-refactor-en-capas.md),
  secciones 4.6 (contexto táctico, corrección de la puerta, cotas), 8.5
  (capacidad), 9 (puntos de control) y 12 (tolerancias).
- Planes anteriores: PLAN-2026-084 a PLAN-2026-088 (etapas 0 a 4). En el 084
  está la medición de las esperas: en el Descampado, plazo de 4 pulsos y
  espera de 20.
- Memorias de diseño que aplican: el combate es emergente (el contexto da
  hechos, no órdenes); cada combate puede darse vuelta (no buscar resultados
  esperables); correcciones sin parches.

## Alcance

### Incluido

- El banco de capacidad: escenarios, métricas, referencia de la etapa 4 y
  comparación.
- Las consultas de diagnóstico de solo lectura que el banco necesita.
- La corrección de la puerta (contrato 4.6.4).
- El estudio de las esperas largas, con el banco y el diagnóstico de esperas.
- El contexto táctico por familias (contrato 4.6.3): moverse, el tiempo de los
  guardias y el lugar como fortaleza, en el orden que indique la medición.
- El presupuesto 5 de rendimiento (≤ 10 ms de pulso, ≤ 25 ms de máximo).

### No incluido

- Sacar las capas T y D de la terminal: van en la etapa 6.
- Reemplazar `Ficha::aliado` por `Bando`: después de la etapa 6.
- Mecánicas nuevas (saltar, trepar, nadar, disparar, armaduras).
- Cambios de reglas físicas. Lo que cambia es cómo decide la IA, no lo que
  pasa cuando actúa. Abrir y pasar sigue costando dos pulsos (decisión del
  2026-12-16).

## Precondiciones

- Etapa 4 cerrada (`ff11ddb`).
- Visto bueno del usuario a este plan.
- Antes de cada familia del contexto (paso 5), visto bueno del usuario a su
  propuesta de consumidores (ver «Cómo se agrega cada familia»).

## El banco de capacidad

### Escenarios

Se usan los escenarios de desarrollo (`escenarios_de_desarrollo()`) con la
gente real de la misión, como en `medicion_pulsos`. Cada combinación de
escenario y misión se llama **caso**:

| Caso | Escenario | Misión | Qué ejercita |
|---|---|---|---|
| 1 | Calles, barrio ordenado, sin agua | Matar | Sigilo por calles, puertas, el escenario más grande |
| 2 | Calles, barrio viejo, río y mar, puerto | Matar | Sigilo con agua y muchas rondas |
| 3 | Palacio, barrio ordenado, puerto | Robar | Puertas, guardias de ronda, salir con el botín |
| 4 | Palacio, barrio viejo, sin agua | Rescatar | Liberar, escoltar y salir |
| 5 | Gran puerto, blanco en la aduana | Matar | Muelles, agua, espacios abiertos |
| 6 | Campamento elevado en ladera | Matar | El lugar como fortaleza en altura |
| 7 | Fuerte en descampado | Matar | Murallas, entradas angostas |
| 8 | Descampado | Matar | Pelea abierta, control y las esperas largas medidas en la etapa 0 |

Cada caso se corre con **20 semillas**, desde el inicio hasta el desenlace o
hasta un tope de **200 pulsos**. Las decisiones del jugador se responden con la
opción por defecto (como en las huellas). Una partida que llega al tope cuenta
como «sin desenlace».

Si un caso no se puede armar con el contenido actual (por ejemplo, un rescate
sin cautivo posible en ese lugar), se usa la misma preparación que las pruebas
de rescate de la app o se modifica el contenido (ver «Riesgos y decisiones
operativas»), y se anota.

### Métricas por partida

| Métrica | Cómo se mide | Mejor si |
|---|---|---|
| Desenlace | Éxito, retirada, captura, derrota o sin desenlace | Solo se informa (ver abajo) |
| Objetivo sin alarma | El grupo alcanzó el objetivo (contacto con el blanco, botín tomado o cautivo liberado) antes de que el lugar entrara en alerta | Más |
| Rescate o retirada cumplidos | En los casos de rescate, el cautivo salió; en toda partida con retirada, el grupo salió | Más |
| Pulsos hasta el objetivo | Desde el inicio hasta alcanzar el objetivo, si lo alcanzó | Menos |
| Pulsos sin progreso | Suma de los pulsos con `sin_progreso > 0` | Menos |
| Pulsos esperando | Pulsos en que `espera_del_grupo()` da un plazo | Menos |
| Esperas sin paso oculto | Esperas que terminan con la oportunidad «sin paso oculto» | Menos |
| Pulsos a la vista | Pulsos en que algún guardia ve a un miembro del grupo | Menos |
| Tiempo por pulso | Mediana y máximo, como en `medicion_pulsos` | Menos |

Lo que el banco necesita y el motor no expone se agrega como **consultas de
diagnóstico de solo lectura**, como `espera_del_grupo` en la etapa 0: si el
objetivo se alcanzó y en qué pulso, si el lugar está en alerta, y si algún
guardia ve al grupo. No cambian nada del motor.

### Cómo se compara

- La **referencia** se graba una sola vez con el motor de la etapa 4, antes de
  cualquier cambio de la IA, en
  `crates/desert-tiger-app/tests/datos/capacidad-etapa-4.txt`: una línea por
  caso y semilla con todas las métricas. Se versiona mientras dure la etapa y
  se borra en la etapa 6.
- La prueba `capacidad_combate` (app, `#[ignore]`) corre los casos con el motor
  actual y los compara con la referencia, semilla por semilla.
- **Tolerancias** (contrato 12, confirmadas el 2026-12-16; ajustables): en cada
  métrica con «mejor si», como mucho **2 semillas peores de 20** por caso. Los
  pulsos hasta el objetivo pueden empeorar como mucho un **10 %** en la mediana
  del caso.
- El **desenlace** no se juzga como mejor o peor: una retirada a tiempo puede
  ser la decisión correcta, y cada combate tiene que poder darse vuelta. Se
  informa la distribución por caso (cuántos éxitos, retiradas, capturas,
  derrotas y sin desenlace) y su cambio respecto de la referencia. Si un caso
  pasa a tener siempre el mismo desenlace en las 20 semillas cuando antes no lo
  tenía, se marca para revisarlo con el usuario: puede ser una IA que se volvió
  predecible.
- El informe muestra también las mejoras, no solo las caídas, para ver si cada
  cambio rindió.
- Variables de entorno, como en las otras pruebas: `CASOS`, `SEMILLAS` (20) y
  `PULSOS` (200), para correr un subconjunto mientras se trabaja.

### Costo

Estimado con la medición de la etapa 4: 8 casos × 20 semillas × hasta 200
pulsos, a entre 5 y 20 ms por pulso, da entre 3 y 12 minutos. Se corre en
segundo plano. Si tarda demasiado, primero se baja el tope de pulsos y después
la cantidad de casos, y se anota.

## Cómo se agrega cada familia

Cada familia del contexto (paso 5) sigue el mismo ciclo, para que el código
llegue con visto bueno (proponer antes de implementar):

1. **Propuesta corta en este plan**: qué objetos del contrato 4.6.3 se
   calculan, quién los consulta y qué decisión cambia. Los objetos dan hechos;
   las conductas salen de evaluarlos, no de órdenes del contexto.
2. **Visto bueno del usuario.**
3. Implementación: los objetos, al menos un consumidor (lo que nadie consulta
   no se calcula) y su costo medido al generar (contrato 4.6.5: todo el
   contexto del escenario más grande en 100 ms o menos y 4 MB o menos).
4. Banco dentro de tolerancia. Si una métrica empeora más de lo tolerado, se
   rediseña el consumidor, no se emparcha.

## Pasos

### 5.1 El banco (sin cambios de IA)

1. [x] Consultas de diagnóstico de solo lectura: objetivo alcanzado y en qué
       pulso, alerta del lugar y grupo a la vista.
2. [x] Prueba `capacidad_combate`: casos, métricas, informe y comparación.
3. [x] Comprobar que los 8 casos se arman; ajustar y anotar los que no.
4. [x] Grabar la referencia de la etapa 4 y correrla dos veces: tiene que
       coincidir consigo misma (determinismo).
5. [x] Anotar en este plan la línea base: la distribución de desenlaces y las
       medianas de cada métrica por caso.

### 5.2 La puerta (contrato 4.6.4)

6. [x] El costo de cada paso en un solo lugar: `ClasePaso::pulsos`. Una puerta
       cerrada cuesta dos pulsos en todas las búsquedas:
       - rutas físicas (ya cobran 2);
       - rutas sigilosas: dos capas de tiempo, no una, más el costo de ser
         oído;
       - peligro y postura (`vecinos_caminables` y `transitable`), que hoy
         tratan la puerta cerrada como pared.
7. [x] Banco dentro de tolerancia; anotar qué cambió.

### 5.3 Las esperas largas

8. [x] Con el diagnóstico de esperas y el banco, encontrar por qué una espera
       dura más que su plazo: en el Descampado, plazo de 4 pulsos y espera de
       20. La hipótesis del diseño (el plazo de `plazo_de_espera`) no lo
       explica, según la medición de la etapa 0.
9. [x] Proponer la corrección en este plan, con la causa medida, y esperar el
       visto bueno antes de implementarla.
10. [x] Implementar y correr el banco.

### 5.4 Orden de las familias

11. [x] Con la línea base y lo aprendido en 5.2 y 5.3, proponer el orden de las
        familias: la que más mejore las métricas más flojas va primero.

### 5.5 Las familias del contexto

Cada una con el ciclo de «Cómo se agrega cada familia».

12. [x] **Moverse**: `Lugares`, `CampoDistancias`, `Salida`, `RutaDeHuida`.
        Hecho con búsquedas acotadas y rutas en la pizarra; `Lugares` no hizo
        falta; el campo de salida llegó con la amenaza entre grupos.
        Rutas largas y búsquedas acotadas; por dónde se sale y por dónde se
        huye.
13. [x] **El tiempo de los guardias**: `CalendarioVigilancia` y
        `VentanaDePaso`. Cuándo pasa cada ronda y cuándo hay una ventana para
        cruzar. Debería reemplazar a buena parte de `prever_vigilancia`, que hoy
        es lo más caro del pulso (17 ms en el barrio viejo). Hecho de otra forma:
        la memoria de vigilancia por casilla, con la simulación de respaldo.
14. [-] **El lugar como fortaleza**: `Umbrales`, `PasoAngosto`, `LadoDePaso`.
        Pasos angostos, de qué lado queda cada uno y dónde se defiende el
        lugar. Postergado a la etapa 6, con su consumidor (aprobado).
        Además, fuera de la lista: la amenaza entre grupos reemplazó al
        mapa de peligro.

### 5.6 Cierre

15. [x] Presupuesto 5: ≤ 10 ms de pulso (mediana del peor caso pesado) y
        ≤ 25 ms de máximo, con `medicion_pulsos`.
16. [x] Banco completo dentro de tolerancia contra la referencia de la
        etapa 4. Quedó fuera en 6 escenarios por los cambios de conducta
        buscados; referencia regrabada con visto bueno.
17. [x] Prueba jugable del usuario (salió bien; la escolta de la escalera
        quedó anotada para la etapa 6).
18. [x] Actualizar el diseño y el contrato 16 con lo que cambió respecto de lo
        escrito.

## Verificación

- [x] `capacidad_combate` dentro de tolerancia en los 8 casos (contra la
      referencia regrabada con visto bueno; ver 5.6).
- [x] La referencia coincide consigo misma en una segunda corrida.
- [x] `medicion_pulsos` dentro del presupuesto 5.
- [x] `cargo test --release` en el core y la app: sin fallas nuevas (al
      cierre fallan 4 del core y 1 de la app, todas de antes) (hoy
      fallan 7 del core y 1 de la app desde antes del refactor). Las pruebas
      que fijaban la conducta vieja de la IA se adaptan con cambios mínimos, y
      se anota cuáles.
- [x] Binarios de release y debug rearmados.
- [x] Prueba jugable del usuario.
- [x] Se cumplieron los controles y la definición de terminado de
      `docs/metodologia-desarrollo.md`.

## Riesgos y decisiones operativas

- **Las huellas dejan de servir** desde el paso 6. Siguen siendo útiles para
  comprobar que los pasos 1 a 5 no tocan la IA: hasta grabar la referencia,
  las huellas tienen que coincidir.
- **Una métrica puede mejorar por una razón equivocada** (por ejemplo, menos
  pulsos a la vista porque el grupo no se mueve). Por eso se miran juntas y
  con la distribución de desenlaces, y cada familia se prueba en el juego al
  cerrar la etapa.
- **Una IA que gana siempre no es una mejora** para este juego: la
  distribución de desenlaces se vigila (ver «Cómo se compara»).
- **Las pruebas existentes que fijan conductas de la IA** pueden fallar con
  los cambios. Se adaptan con cambios mínimos; las caras y no críticas se
  pueden borrar (regla del proyecto).
- **Commits:** al cerrar cada etapa, como hasta ahora. Esta etapa es larga.
  Se commitea también al cerrar cada sub-etapa (5.1 a 5.6), con el banco
  dentro de tolerancia (confirmado por el usuario el 2026-12-16).
- **Contenido para armar casos:** si un caso no se puede armar, se pueden
  modificar los `.ron` de lugares o actores del contenido para conseguir la
  situación (autorizado por el usuario el 2026-12-16). Se anota qué se cambió,
  para volver los archivos a como estaban al terminar.
- **Revisión externa del contrato:** el usuario decidió avanzar sin esperarla
  (PLAN-2026-084).

## Resultado de la implementación

> Completar antes de mover a `completados/`.

## Línea base de la etapa 4 (5.1 cerrada)

Referencia: `crates/desert-tiger-app/tests/datos/capacidad-etapa-4.txt` (20 semillas, 200 pulsos; dos pasadas idénticas). El rescate se arma con `preparar_rescate` (guardias vivos). Sin cambios de contenido `.ron`.

| Caso | Desenlaces | Objetivo (sin alarma) | Mediana pulsos al objetivo | Mediana esperando | Mediana a la vista |
|---|---|---|---|---|---|
| Calles ordenadas | captura 14, bloqueado 4, retirada 1, derrota 1 | 4 (0) | 75,5 | 0 | 12 |
| Calles viejas | captura 7, sin desenlace 7, bloqueado 5, retirada 1 | 1 (0) | 99 | 0 | 11 |
| Palacio, robar | captura 14, sin desenlace 3, bloqueado 2, derrota 1 | 0 | — | 78,5 | 15,5 |
| Palacio, rescatar | éxito 10, sin desenlace 8, captura 1, bloqueado 1 | 17 (11) | 126 | 172 | 8,5 |
| Gran puerto | sin desenlace 18, captura 2 | 0 | — | 200 | 20 |
| Campamento en ladera | captura 11, retirada 6, sin desenlace 2, derrota 1 | 0 | — | 28 | 7 |
| Fuerte | captura 14, retirada 4, derrota 2 | 0 | — | 6 | 38 |
| Descampado | captura 13, retirada 6, derrota 1 | 3 (0) | 58 | 38,5 | 6,5 |

Tiempo por pulso: mediana 6,1 ms, máximo 129,1 ms (picos de generación o de planificación; se miran en 5.6).

Lectura: la IA casi nunca alcanza el objetivo fuera del rescate; el gran puerto espera los 200 pulsos; hay partidas `bloqueado` (la sesión pide una decisión que el banco no responde, a revisar en 5.2 o 5.3).

## Resultado de la 5.2 (la puerta)

- `ClasePaso { Libre, Puerta }` y `pulsos()` en `mundo/terreno.rs`; `terreno::pasos`
  y `transitable_abriendo`, con su caché en `GrafoPasos` (bit `abriendo`).
- Rutas sigilosas: la puerta avanza dos capas y cuenta si lo ven abriendo.
- Peligro (`inundar`, colas por pulso) y postura (`Evaluador`, pasos con
  pulsos; casillas `transitable_abriendo`) cruzan la puerta en 2 pulsos en
  vez de tratarla como pared.
- Tiempo (40 pulsos, semilla 7): barrio viejo 17,1 / 36 ms; palacio 16,3 / 27 ms.
- Banco: desenlaces casi iguales (±1 semilla en tres casos). «A la vista»
  empeora en algunas semillas y mejora en casi tantas (calles ordenadas 3/3,
  palacio robo 5/3): divergencia, no retroceso.
- Tolerancia ajustada con el visto bueno del usuario: falla si las peores
  superan a las mejores en más de 2, y la mediana de pulsos al objetivo solo
  se compara con al menos 5 semillas que lleguen en ambas pasadas.

## Propuesta de la 5.3 (esperas largas), pendiente de visto bueno

### Lo medido

Trazas temporales en `medir_avance` (Descampado, gran puerto y rescate en el
palacio, 3 semillas; 1050 mediciones):

- El contador de quietos se reinicia casi siempre por **avance real**: 783
  mejoras de la distancia y 88 cambios de frontera al explorar. Los
  reinicios tras quedarse sin camino fueron solo 4. El contador no se
  reinicia en falso.
- **La «espera de 20 con plazo de 4» del Descampado no es una espera.**
  `espera_del_grupo()` devuelve `Some` mientras el plan sigiloso mide su
  avance, aunque el grupo esté avanzando paso a paso. En el Descampado, con
  plazo 4, el grupo exploraba y se acercaba en cada pulso. Lo mismo infla la
  métrica «pulsos esperando» del banco (172 en el rescate, 200 en el gran
  puerto).
- **Las esperas reales son largas por el plazo, no por el contador.** El
  plazo es una vuelta de la ronda más larga entre los vigías que el grupo
  ve, o dos vueltas si alguno es indisciplinado. Valores medidos: de 56 a
  324 pulsos en el palacio y el gran puerto. Un caso típico: emboscada
  escondida a distancia 11, quieta 71 pulsos con plazo 72, hasta que se abre
  el paso. Si no se abre, recién después del plazo el jugador decide qué
  hacer.
- El plazo no mira **qué** bloquea el camino: cuenta la ronda más larga del
  lugar, aunque esa ronda nunca pase por la ruta.

### Corrección propuesta (aprobada e implementada)

1. **Medir lo que es esperar.** Una consulta de diagnóstico,
   `quietos_del_grupo()`, con los pulsos seguidos sin avance. El banco y
   `medicion_pulsos` cuentan como espera solo los pulsos con quietos > 0, e
   informan la espera más larga contra su plazo. Sin cambios de IA; se
   regraba la referencia de esta métrica.
2. **El plazo sale de lo que bloquea.** En vez de la ronda más larga que el
   grupo ve, cuentan solo los vigías cuya vigilancia prevista corta el
   camino del grupo hacia su meta (los que hacen que la ruta sigilosa quede
   vista u oída). Se espera hasta que el que bloquea complete su vuelta: el
   doble si es indisciplinado, como hoy. Si ninguno bloquea y aun así no
   hay paso, se usa `ESPERA_MINIMA`.
3. Lo que queda para la familia «el tiempo de los guardias» (5.5): calcular
   la ventana exacta en la que se abre el paso (`VentanaDePaso`), en lugar de
   esperar una vuelta entera. La 5.3 deja el plazo atado a quien bloquea;
   la 5.5 lo afina con el calendario.

Efecto esperado: esperas más cortas donde la ronda larga no tiene que ver
con el camino, y la decisión del jugador antes. El resultado no queda
asegurado: el grupo puede salir antes y ser visto, así el combate sigue
pudiéndose dar vuelta.

## Resultado de la 5.3 y corrección del banco

- Implementados los puntos 1 y 2: `espera_del_grupo()` solo con quietos > 0;
  `Avance::bloquean` (vigías que alguna vez vigilan el camino más corto,
  `vigilancia_por_vigia`) y `plazo_de_espera(plan)` sale de ellos.
- **El banco estaba mal armado**: probaba al jugador solo contra 8 rivales.
  Ahora usa el grupo del juego (`grupo_de_ataque`, 3 miembros) y, por
  pedido del usuario, **bandos iguales** (`igualar_bandos`, temporal): se mira
  la IA, no el balance. La referencia pasa a `tests/datos/capacidad.txt`
  (5.2 + 5.3, 3 contra 3), verificada dos veces. La línea base de la etapa 4
  de arriba queda solo como historia.
- `escenarios_simples_conectados_distintos_y_jugables` falla desde la 5.3
  (Ladera): persecución sin fin entre Asaltar y un guardia que huye. Queda
  para el rediseño del combate abierto.

### Línea base 3 contra 3

| Caso | Desenlaces | Objetivo (sin alarma) |
|---|---|---|
| Calles ordenadas | éxito 10, bloqueado 4, retirada 2, captura 2, sin desenlace 2 | 13 (0) |
| Calles viejas | sin desenlace 10, éxito 5, captura 3, bloqueado 2 | 10 (0) |
| Palacio, robar | sin desenlace 10, retirada 4, bloqueado 3, éxito 2, captura 1 | 6 (0) |
| Palacio, rescatar | éxito 11, sin desenlace 7, bloqueado 2 | 17 (11) |
| Gran puerto | sin desenlace 14, éxito 4, retirada 2 | 7 (0) |
| Campamento en ladera | captura 9, éxito 6, retirada 5 | 9 (0) |
| Fuerte | bloqueado 9, sin desenlace 6, captura 3, retirada 2 | 4 (0) |
| Descampado | retirada 10, éxito 8, captura 2 | 12 (0) |

## Investigación: ¿problemas generales de diseño en la IA? (3 contra 3)

Trazas pulso a pulso de las 160 partidas del banco. 62 terminan bloqueadas o
sin desenlace a los 200 pulsos; casi todas caen en cinco patrones que se
repiten en varios escenarios, no en uno solo:

1. **Resistir sin nadie que venga** (fuerte 10/20, palacio robo 5/20). El
   grupo, en Asaltar[Resistir], queda pegado al objetivo (distancia 1) y no
   lo golpea; los defensores siguen en Vigilar aunque haya alarma. Resistir
   termina solo si el rival se quiebra o al responder la inactividad, y la
   inactividad pide que los dos bandos estén en alerta: no se ofrece y la
   partida se bloquea.
2. **Asaltar sin combate que se queda a mitad de camino** (calles 6/40):
   desde el pulso 1, sin alarma, se frena a 20–34 casillas del objetivo y la
   partida se bloquea hacia el pulso 30.
3. **Cargar que no se ejecuta** (gran puerto 3/20): Asaltar[Cargar] a
   distancia 6 del objetivo durante 150 pulsos, con los rivales en Vigilar.
   El repertorio de combate solo decide con el grupo en alerta y viendo
   rivales; la consigna queda colgada.
4. **Persecución sin fin** (calles viejas, gran puerto, palacio: 6 partidas,
   y la Ladera): el rival se quiebra y huye, el objetivo herido (1 o 2
   golpes) queda a 1–2 casillas y el grupo lo sigue sin rematarlo.
5. **Inactividad → Esperar repetida** (hasta 19 veces por partida): la
   respuesta no cambia nada y la pregunta vuelve.

Además, varias salidas no llegan a la salida en 200 pulsos (rescate con el
cautivo liberado al lado, Salir con los rivales huyendo); falta ver si es
lentitud o traba.

### Lectura

La causa común es de diseño: **las consignas (Resistir, Cargar, PorElJefe)
y el repertorio de combate dependen de estados del rival (alerta, en vista,
quebrado) que el rival puede no tomar nunca**, y fuera del sigilo ningún plan
mide si lo que hace lo acerca a su propósito. Cuando la condición esperada
no llega, el grupo no ataca ni desiste: espera, y el único corte es el
bloqueo global por falta de progreso.

## Propuesta: rediseño del combate abierto (pendiente de visto bueno)

Reemplaza a la 5.4 y la 5.5 hasta resolverse; las familias de contexto
quedan para después.

0. **Lectura del rival** (idea del usuario). El grupo interpreta qué está
   haciendo el bando rival a partir de lo que observa, no de su plan
   interno: *viene* (acortan distancia), *se atrinchera* (quietos en sus
   puestos, aunque saben del grupo), *huye* (se alejan o salen), *ronda*
   (siguen su rutina, no saben) o *desconocido* (no se los ve). Se recalcula
   cada pulso con las posiciones vistas en los últimos pulsos, puede
   equivocarse (un guardia que se aleja para dar la vuelta parece huir), y
   es un hecho del contexto, no una orden. Los puntos siguientes la usan en
   vez de los estados internos del rival (alerta, quebrado): Resistir se
   cumple si el rival *se atrinchera*; ante *huye*, se remata o se toma el
   objetivo en lugar de perseguir; la inactividad le dice al jugador qué
   cree el grupo que hace el rival. Se muestra en el comentario del
   combate.
1. **Todo plan del grupo mide su avance hacia su propósito**, como ya hace
   el sigilo: Asaltar hacia el objetivo (distancia y golpes al objetivo),
   Salir y Retirada hacia la salida, Resistir según si alguien se acerca.
   El avance es el criterio del plan, no un estado del rival.
2. **Las consignas terminan por sí mismas.** Resistir se cumple cuando en su
   plazo nadie se acerca y el plan vuelve a ir por el objetivo; Cargar y Por
   el jefe se ejecutan contra los rivales conocidos aunque no estén en
   alerta. El repertorio de combate decide con rivales conocidos, no solo
   con el grupo en alerta.
3. **El objetivo primero.** En Asaltar, el blanco por defecto es el
   objetivo: se pelea con quien estorba o está en contacto, y a un objetivo
   caído se lo remata antes de perseguir a nadie. Así se corta la
   persecución sin fin.
4. **Plan estancado → decide el plan o el jugador, con opciones que cambian
   algo.** Si el avance se frena más allá del plazo, el plan elige otra
   forma de seguir o le ofrece al jugador opciones que cambian el rumbo.
   «Esperar» da un plazo nuevo (no la misma pregunta al pulso siguiente).
   El bloqueo global queda como red de seguridad, no como desenlace.
5. **Defensores ante la alarma** (a confirmar): hoy siguen en Vigilar aunque
   suene la alarma. Propuesta: con la alarma, Defender, que puede ser
   sostener su puesto; lo que importa es que respondan a quien tienen al
   lado.

Se mide con el banco 3 contra 3: menos partidas bloqueadas y sin desenlace,
sin depender de quién gana. Cada punto se implementa y mide por separado.

## Plan del punto 0: leer las intenciones del rival desde el contexto

El usuario prefería que el grupo viera el estado interno del rival; la
alternativa es interpretarlo desde lo observable y **medir qué tan bien
acierta contra el estado real**, que el motor sí conoce. Si no acierta lo
suficiente, se vuelve a discutir.

### Qué observa el grupo (solo esto, nada oculto)

- Posiciones de cada rival en los pulsos en que se lo vio (memoria corta,
  8 pulsos) y hacia dónde mira.
- Si ese rival tuvo al grupo a la vista o lo pudo oír: en ese caso, el
  grupo supone que el rival sabe.
- Lo que se oye: la alarma, los golpes, puertas.
- El lugar: puestos fijos (dónde lo vieron quieto antes), la salida, el
  objetivo.

### Cómo interpreta: hipótesis de destino, no tendencias

Observación del usuario: una tendencia de distancia se equivoca con los
rodeos (para flanquear, un guardia se aleja un rato) y con los que vienen de
lejos. Por eso el intérprete no mira si la distancia baja, sino **hacia
dónde es coherente que vaya** cada rival:

- Destinos posibles: el grupo (o el miembro más cercano), la salida, su
  puesto o el tramo de su ronda que ya se le vio, el objetivo (para
  custodiarlo), o quedarse.
- Para cada destino, cada paso observado puntúa si lo acerca **por el
  camino** (distancia de recorrido con el grafo de pasos, no en línea
  recta) con holgura: un paso que lo deja hasta 2 pasos peor que el camino
  más corto sigue siendo coherente. Un rodeo para flanquear entra; ir en
  dirección contraria no.
- La lectura es el destino que mejor explica los últimos pasos, con su
  **seguridad** (qué tan por encima de la segunda queda). Viene = el
  grupo; huye = la salida; se atrinchera = quedarse o su puesto sabiendo
  del grupo; ronda = su ronda sin saber; pelea = en contacto.
- Cuando ninguna explica bien, la lectura es *dudosa*: los planes la tratan
  como «puede venir».

### Lo que no se ve: amenazas posibles

- **Alarma sin saber quién la oyó.** El grupo sabe que sonó y desde dónde.
  Todo rival que el grupo vio antes y que pudo oírla (por distancia de
  recorrido desde la alarma) pasa a *posible que venga*. Su llegada se
  estima desde su última posición conocida, y la estimación se hace más
  pesimista con el tiempo sin verlo (pudo moverse hacia el grupo).
- **Rivales nunca vistos.** Tras una alarma, las zonas sin explorar y las
  entradas del lugar cuentan como origen posible de refuerzos, con su
  llegada estimada. No se sabe cuántos son: solo por dónde y desde cuándo
  podrían aparecer.
- Esas llegadas posibles alimentan los planes igual que las de rivales
  vistos, pero marcadas como supuestas: sirven para decidir salir a tiempo
  o no quedarse en un lugar expuesto, sin ver lo que el juego oculta.

### Medición

El banco compara, además de la lectura de cada rival visto, las amenazas
posibles con la realidad: cuántos rivales no vistos venían de verdad y
cuántos de ellos estaban marcados como posibles (cobertura), y cuántas
marcas eran falsas.

### Pasos

1. **Observaciones**: la memoria corta de rivales vistos, junto a la
   memoria del terreno del grupo.
2. **Intérprete**: la tabla de arriba, una función pura sobre las
   observaciones; sin cambios de IA todavía.
3. **Medición de acierto** (diagnóstico temporal): en el banco, cada pulso
   se compara la lectura con el estado real del rival (Vigilar → ronda;
   Defender en contacto → pelea; Defender acercándose → viene; Defender
   quieto → se atrinchera; Huir → huye). Se informa la tabla de aciertos y
   cuántos pulsos tarda la lectura en cambiar cuando cambia el estado real.
   Meta: **80 % de acierto o más en rivales vistos, menos de 3 pulsos de
   demora, y 80 % o más de cobertura de los que venían sin ser vistos**. Se ajustan los umbrales con el banco hasta llegar, o se le
   lleva al usuario lo que no se puede deducir.
4. Recién con eso, los puntos 1 a 5 de la propuesta usan la lectura en vez
   de los estados internos del rival.
5. La lectura del bando aparece en el comentario del combate.

Commit por cada paso.

## Punto 0, pasos 1 a 3: hecho

- `encuentros/lectura.rs`: `Observado` (8 vistas por rival y si sabe del
  grupo), `Lectura`, `registrar_observaciones` al cierre del pulso (después
  de `actualizar_ubicacion`), `lectura_de` y `lectura_del_bando`. La alarma
  oída pasa de grito en grito entre los rivales recordados. Sin cambios de
  IA: huellas idénticas (y se regrabaron, estaban viejas desde la 5.2).
- Medición (`acierto_lectura`, 8 casos, 5 semillas, 3 contra 3). La verdad
  sale de lo que el rival hace en los 6 pulsos siguientes, mirando solo su
  propio movimiento.

| Verdad | Acierto |
|---|---|
| Ronda | 1810/1939 (93 %) |
| Pelea | 343/343 (100 %) |
| Se atrinchera | 812/1147 (71 %) |
| Huye | 69/149 (46 %) |
| Viene | 95/336 (28 %) |
| **Total** | **80 %**, demora mediana 2 pulsos |

- Lo flojo: *viene* se lee como *se atrinchera* (122) o *dudosa* (96).
  Parte es inevitable: la verdad mira hacia adelante y la lectura hacia
  atrás, así que un guardia quieto que está por arrancar se lee quieto hasta
  que da dos pasos. La demora lo refleja (mediana 2), pero el 20 % de los
  cambios nunca se alcanza antes de que cambie otra vez.
- Pendiente: amenazas no vistas (alarma sin saber quién la oyó, refuerzos
  nunca vistos) y su cobertura.

### Mejora: lo último pesa más

Si en los últimos 2 pulsos el rival se desplazó 2 casillas o más hacia el
grupo (o en contra), eso decide la lectura antes que la ventana larga.

| Verdad | Antes | Ahora |
|---|---|---|
| Ronda | 93 % | 93 % |
| Pelea | 100 % | 100 % |
| Se atrinchera | 71 % | 71 % |
| Huye | 46 % | 66 % |
| Viene | 28 % | 38 % |
| **Total** | 80 %, demora 2 | **81 %, demora mediana 1** |

Costo: 0,5 a 0,6 ms por pulso (`registrar_observaciones`), el 3 % del pulso.

Acuerdo con el usuario: se usa así en los planes; si en la práctica el grupo
se equivoca seguido, se le pasa el estado interno del rival.

### Lectura con contexto (idea del usuario)

- Con la alarma dada, un rival que sabe y se pone en movimiento (2 casillas
  o más en 2 pulsos) **viene**, salvo que se aleje claramente.
- Alejarse es **huir** solo si el grupo ya abatió a alguno de ellos en el
  combate (ahí se hacen las pruebas de miedo); si no, es un rodeo o va a
  avisar: *dudosa*.
- La verdad de *huye* pasó a ser la huida real (el bando quebrado), no
  «alejarse 3 casillas».
- Probado y descartado: «alarma reciente + quieto = viene» sube *viene* a
  56 % pero baja *se atrinchera* de 73 a 66 %; pierde más de lo que gana.

| Verdad | Acierto |
|---|---|
| Ronda | 93 % |
| Pelea | 100 % |
| Se atrinchera | 73 % |
| Huye | **76 %** |
| Viene | **47 %** (lo que falla es casi todo el guardia quieto que está por arrancar) |
| **Total** | **83 %**, demora mediana 0, p80 10 |

### Por qué el grupo esperaba para siempre (fuerte)

Sonó la alarma, pero la dio alguien cuyo grito no alcanzó a ningún guardia:
los 3 que quedaban siguieron en Vigilar sin enterarse, con el objetivo al
lado del grupo. El grupo oyó la alarma, se hizo fuerte (Resistir) y esperó
un ataque que no llega. Resistir solo termina si el rival se quiebra o al
responder la inactividad, y la inactividad pide que los dos bandos estén en
alerta: con los guardias sin saber, nunca se ofrece. No es algo que se haya
roto: el chequeo de inactividad es así desde el 2026-12-09. El otro
chequeo, el bloqueo por 8 pulsos sin progreso, sí existe y le ofrece al
jugador «sin avance» (reintentar o retirarse); el banco lo cuenta como
«bloqueado». Reintentar no cambia nada, así que la pregunta vuelve.
Ojo: igualar los bandos (3 contra 3) puede haber sacado a guardias que
habrían oído y pasado el grito; en el juego real este caso es más raro,
pero la falla de lógica es la misma.

### ¿Falla *viene* por falta de información?

Medido por cantidad de vistas (5 o más en 6 pulsos: 310 de 335 casos, 49 %)
y por distancia (cerca, a 5 o menos: 50 %; media: 42 %; lejos: 58 %): no.
Lo que falla es casi siempre el mismo caso, a cualquier distancia: un
guardia quieto (133 de los 176 errores se leyeron *se atrinchera*) que
después arranca. Es el caso ambiguo de verdad: aguanta o se manda.

### Actitud visible, lecturas ambiguas e información por contexto

- **Actitud visible**: al ver a un guardia, el grupo nota si está alarmado
  (no lo adivina por los pasos).
- **Ambiguas**: *quieto* (sabe, quieto hace menos de 6 pulsos: aguanta o
  está por venir; se asume que aguanta) y *se aleja* (sabe, se aleja sin
  que el grupo haya abatido a nadie: rodeo, va a avisar o huye; se asume
  que viene). `Lectura::posibles` y `Lectura::asumida`.
- **Información por contexto** (idea del usuario): poca si el rival está a
  más de 12 o la alarma sonó hace 2 pulsos o menos; mucha si está a 8 o
  menos, el grupo sabe que está alarmado y el camino es directo (no más de
  2 pasos sobre la distancia en línea recta); media, el resto.

| Verdad | Información | Asumida | Entre las posibles |
|---|---|---|---|
| Viene | poca | 39 % | 57 % |
| Viene | media | 60 % | 79 % |
| Viene | mucha | 55 % | 75 % |
| Se atrinchera | poca / media / mucha | 75 / 96 / 85 % | igual |
| Huye | poca / media / mucha | 97 / 93 / 68 % | igual |
| Ronda | poca / media | 98 / 99 % | igual |
| Pelea | todas | 100 % | igual |

(«Ronda con mucha información» no existe por definición: mucha pide que el
grupo crea que el rival está alarmado.)

## Arreglos en los planes

### Resistir termina por plazo (Asaltar)

`Encuentro::medir_resistir` (en `planes/asaltar.rs`, se llama al cierre del
pulso): con la consigna Resistir, Asaltar cuenta los pulsos en que el grupo
no lee a nadie *viene* ni *pelea* (`Avance::sin_venir`); a los 6 deja de
resistir y vuelve a ir por lo suyo. Banco: sin cambios en 6 de 8 casos; el
fuerte pasa de bloqueado 9 a 12, y «a la vista» empeora en algunas semillas
(el grupo ya no se queda escondido esperando). Referencia regrabada.

**El fuerte se bloquea por otra causa (reglas, no IA):** el objetivo se
para en un escalón de una escalera. Dos escalones seguidos comunican niveles
pero no ponen en contacto, y desde abajo no se lo ve: el grupo llega al
escalón de al lado, no puede golpearlo ni pasar, y la partida se bloquea.
Resuelto abajo.

### Pelear y ver en la escalera (reglas)

Decisión del usuario: dos escalones unidos por un paso de escalera
(`transicion_vertical`) ponen en contacto (`terreno::contacto`), así que se
golpea y se recoge de un escalón al otro. Y lo que está en contacto con
alguien se ve aunque sea otro espacio (`ficha_observable` para el grupo,
`participante_observable_por` para el rival). Banco: el fuerte pasa de
bloqueado 12 a 0 (captura 6, éxito 3, retirada 1, sin desenlace 10) y
«sin progreso» mejora en 13 semillas; «a la vista» empeora en el fuerte y
en el gran puerto, que es lo esperable: ahora se ve al de la escalera. La
prueba de la Ladera vuelve a pasar. La del sirviente que da la alarma se
adaptó: si el grupo cae antes de que el sirviente salga, basta con que se
haya alejado. Referencia regrabada.

### Inactividad medida por Asaltar (contrato 16, §4.3.4)

La inactividad ya no exige que los dos bandos estén en alerta: la mide el
plan Asaltar con lo que ve el grupo. Está quieto si nadie hace nada: el grupo
no se mueve ni se acerca al rival conocido más cercano, nadie viene y no hay
contacto. Si el jugador ya eligió esperar y nada cambió, la próxima vez solo
se ofrece cargar (por defecto) o retirarse, y cargar pone al grupo en alerta.

Lo que se probó en el camino:

- Medir solo la distancia al rival conocido daba inactividades falsas: el
  más cercano esperaba a otro que venía caminando (92 ofertas, casi todas
  «Esperar»). Contar el movimiento del grupo como actividad lo corrige (14
  ofertas en cuatro casos).
- Banco: desenlaces iguales a la referencia en 7 de 8 casos; en el palacio
  del barrio ordenado un bloqueo pasa a captura y «a la vista» empeora en 3
  semillas (una más que la tolerancia). Referencia regrabada. Las partidas sin
  desenlace no son empates quietos: el grupo se mueve sin cerrar. En una
  traza (calles ordenadas, semilla 6) la carga arranca, se acercan de 13 a 6
  pasos y la línea se disuelve: queda para el arreglo de Cargar.

### La carga que no llega (contrato 16, §4.3.5)

Pregunta del usuario: ¿la carga fallaba por el combustible o porque cambian
de opinión a mitad de camino? Se midió el ciclo de cada carga en el banco
(con qué motivo empieza, si choca y cómo termina).

| | Cargas del grupo | Chocan | Se reinician | Agotadas sin chocar |
|---|---|---|---|---|
| Antes | 205 | 47 % | 83 | 11 |
| Rivales conocidos | 133 | 61 % | 17 | 23 |
| Con los estorbos | 125 | 70 % | 15 | 14 |

El rival choca en el 82 % de sus cargas.

- **Cambio de opinión, no combustible.** Si el rival salía un momento de la
  vista, el grupo dejaba el combate y la línea quedaba sin ruta: la carga
  se interrumpía y empezaba otra, con otra línea. Ahora el grupo sigue a
  los rivales que conoce, hacia donde los vio por última vez.
- **Falla de lógica: gente que no pelea en el camino.** En el gran puerto
  una persona de la calle estaba parada en el único escalón de ataque de
  una escalera angosta. El planificador no la veía: asignaba esa casilla a
  los tres y nadie podía entrar. La carga se agotaba quieta, ocho veces
  seguidas. Ahora es un estorbo: se rodea y no sirve para atacar.
- **Reacción contra un sirviente.** El golpe de reacción alcanzaba a quien
  no pelea (un sirviente que huía); ahora no.
- Las 14 agotadas que quedan duran de 10 a 29 pulsos; la revisada perseguía
  a un guardia de ronda que se alejaba caminando. Entendible: el
  combustible pone un límite al intento.
- Desenlaces: cambian por balance (el grupo llega a pelear y a veces
  pierde). «A la vista» y «sin progreso» quedan fuera de tolerancia en el
  fuerte, el gran puerto y el palacio del barrio ordenado. Referencia
  regrabada.

## Rediseño del combate abierto: cierre y pendientes (2026-12-17)

Decisión del usuario: el rediseño termina acá y se retoma el plan (5.4).
La IA de dirección se rehace en la etapa 6 (planes, comportamientos y
papeles), así que lo que queda se revisa ahí, no ahora.

Decisiones:

- Que alguien huya tan rápido o más que quien lo persigue y se escape es
  válido: no es un error de IA.
- Que el grupo tarde en encontrar al objetivo (explora lejos de donde está)
  se resolverá más adelante con pistas sobre dónde puede estar.

Pendientes para la etapa 6 (o cuando aparezcan jugando):

1. **Salidas que no llegan (fuerte):** después de matar al objetivo, el
   grupo sigue peleando mientras sale y no llega a la salida en 200 pulsos
   (8 de 20 semillas). Ver si es lógico o si pelea cuando debería irse.
2. **Defensores ante la alarma:** guardias que la oyen y no hacen nada útil.
   Sin medir.
3. **Otros planes estancados:** revisar si Salir o Retirada se atascan como
   lo hacía Asaltar (ya resuelto con la inactividad nueva).
4. **Amenazas no vistas en la lectura:** una alarma sin saber quién la oyó y
   refuerzos nunca vistos. Planeado, no implementado.
5. **Banco fuera de tolerancia contra la etapa 4:** la referencia se
   regrabó con cada arreglo; el punto 16 de la 5.6 se compara contra la
   referencia actual.

## Propuesta de la 5.4: orden de las familias (pendiente de visto bueno)

Criterio: primero lo que destraba el cierre de la etapa (el presupuesto de
la 5.6) y después lo que más usa la IA. Como la dirección se rehace en la
etapa 6, cada familia llega con un consumidor mínimo: el que hoy hace ese
cálculo por su cuenta, para reemplazarlo, no conductas nuevas.

1. **El tiempo de los guardias** (`CalendarioVigilancia`, `VentanaDePaso`).
   Es la que más pesa en el presupuesto: hoy el pulso tiene mediana de
   ~9 ms pero máximos de 120 a 155 ms en el banco, y `prever_vigilancia` es
   lo más caro del pulso (17 ms en el barrio viejo, medido en la etapa 4).
   Precalcular cuándo pasa cada ronda saca ese costo del pulso. Consumidor:
   `prever_vigilancia` y el plazo de espera del sigilo (`plazo_de_espera`).
2. **Moverse** (`Lugares`, `CampoDistancias`, `Salida`, `RutaDeHuida`).
   Las búsquedas largas que hoy se hacen en cada pulso (distancias por
   camino de la lectura, rutas a la salida). Consumidor: la lectura del
   rival (`distancias_por_camino`) y el camino de Salir. También es la base
   para el pendiente de las salidas del fuerte.
3. **El lugar como fortaleza** (`Umbrales`, `PasoAngosto`, `LadoDePaso`).
   Dónde se defiende un lugar. Hoy lo usan poco Resistir y Juntos; su
   consumidor real llega con la etapa 6, así que va última y puede quedar
   mínima.

Antes de la primera familia se mide el pulso con `medicion_pulsos` para
confirmar que el máximo viene de la vigilancia y no de otra cosa (una
corrida, sin banco completo).

## Orden aprobado (5.4) y propuesta de «Moverse» (pendiente de visto bueno)

La medición con `medicion_pulsos` (120 pulsos, todos los escenarios)
contradijo el orden propuesto: el costo mayor no es la vigilancia sino el
mapa de rutas. En los fuertes el pulso medio está en 54–63 ms y el 70–75 %
es `mapa_rutas`. Orden aprobado por el usuario: **Moverse**, el tiempo de
los guardias, el lugar como fortaleza. Pedido del usuario: no optimizar a
ciegas, sino buscar el error de diseño que causa la lentitud.

### Diagnóstico: por qué cuesta lo que cuesta

1. **Una pregunta chica se responde con el mapa entero.** Cada ficha
   disponible de cada plan pide en cada pulso un `mapa_rutas`: un Dijkstra
   sobre todo el escenario, sin meta ni límite (5 a 9 por pulso). Lo que los
   consumidores quieren casi siempre es una sola cosa: el primer paso o la
   distancia hacia una meta (la entrada, el borde, una frontera, un caído).
2. **Varios sistemas de rutas en paralelo, cada uno con su grafo.**
   `rutas_fisicas` (vecinos y `clase_paso` en cada expansión),
   `rutas_sigilosas`, `Evaluador::rutas` (que rearma su grafo 1,5 veces por
   pulso), `distancias_por_camino` de la lectura y `inundar` del peligro. El
   grafo de pasos de la 5.2 ya tiene los pasos con su costo, pero
   `rutas_fisicas` no lo usa: por eso `puerta_cerrada_en` se llama entre 1 y
   6 millones de veces por partida.
3. **La ocupación se recalcula dentro del ciclo.** Para cada paso se recorren
   todas las fichas, y para los aliados, otra vez todas (si están trabados):
   cuadrático en fichas por cada arista, con la gente de la calle incluida.
4. **Mapas en `BTreeMap` que se clonan enteros** (`rutas_decision.cloned()`).

El error de diseño es el primero: no hay un lugar común donde se calculen
las distancias una vez y se compartan. Cada consumidor se arma la suya
desde cero. Optimizar `rutas_fisicas` sin cambiar eso dejaría el problema
en pie: cada consumidor nuevo sumaría otra búsqueda completa.

### Propuesta

Lo que el contrato 16 ya prevé (4.6.3 y 4.6.6): campos fijos en el
contexto, rutas por ficha en la pizarra, búsquedas acotadas.

1. **Un solo servicio de búsqueda sobre el grafo de pasos.** Arreglos densos
   por índice de casilla (no `BTreeMap`), pasos con su costo de la 5.2, y la
   ocupación como un conjunto de casillas armado una vez por pulso y bando
   (la regla de quién bloquea se evalúa una vez, no por arista). Lo usan
   todos: rutas físicas, sigilosas, lectura y evaluador.
2. **Las rutas de cada ficha en la pizarra:** se calculan una vez por pulso,
   solo si alguien las pide, y se prestan por referencia (sin clonar). Las
   consultas de una meta (primer paso, distancia) se cortan al llegar.
3. **`CampoDistancias` en el contexto** para los destinos fijos (salidas,
   entrada): reemplaza la huida de los defensores hacia el borde, el
   camino de la escolta y el de Salir, que hoy recorren un mapa entero para
   buscar una casilla.
4. **`Lugares` (la red de espacios) queda para después:** se agrega solo si,
   medido lo anterior, las búsquedas largas siguen pesando.

### Cómo se verifica

- Primero sin cambio de conducta: mismos costos y mismos desempates. Las
  huellas y el banco tienen que dar idéntico; si algo cambia, es un error
  del refactor, no una mejora.
- Medición con `medicion_pulsos` antes y después de cada paso; objetivo de
  la 5.6: ≤ 10 ms de media y ≤ 25 ms de máximo.

## Moverse: hecho (2026-12-17)

Pasos 1, 2, 2b y 3: un recorrido físico con tablas por casilla; las rutas
de cada ficha en la pizarra, prestadas y pedidas solo por quien las usa; y
consultas acotadas (`ruta_hacia`, `recorrer_rutas`) para el movimiento hacia
una meta y la huida al borde. `CampoDistancias` y `Lugares` no hicieron
falta (detalle en el contrato 16, 4.6.6). De paso, la inundación del mapa de
peligro agrupa las fichas por columna en vez de recorrerlas en cada paso.

Verificación: huellas idénticas a las del commit anterior a Moverse
(`f1e7e67`). La referencia de huellas estaba vieja desde el rediseño del
combate abierto y se regrabó con ese commit. Pruebas del core: las mismas 7
fallas de siempre.

Media por pulso (`medicion_pulsos`):

| Escenario | Antes | Después |
|---|---|---|
| Fuerte en descampado | 59 ms | 16 ms (máximo 29) |
| Fuerte en ladera | 63 ms | 18 ms |
| Calles, barrio ordenado, puerto | 24 ms | 17 ms |

Qué pesa ahora en el fuerte: el mapa de peligro (unos 5,5 ms por pulso,
con inundaciones completas por cada fuente y cada ficha propia, para los
dos bandos) y el evaluador (2 ms). En las calles ordenadas y el palacio
pesa la vigilancia, que es la familia siguiente. El mapa de peligro no
estaba en el orden de la 5.4: queda propuesto como familia nueva, después
del lugar como fortaleza.

## Propuesta de «el tiempo de los guardias» (descartada, 2026-12-17)

> Descartada por el usuario: el problema no es solo el costo. Con ver un
> instante a un guardia, el grupo conoce su rutina entera (adónde irá,
> cuándo y hacia dónde mirará): es conocimiento perfecto, y por eso se
> escabulle con una precisión que no es natural. Se reemplaza por la
> «memoria de vigilancia por casilla» (abajo). Se conserva el texto por si
> después conviene volver a esta idea; además, la simulación de hoy queda
> como respaldo para los lugares confusos.

### Diagnóstico

En las calles ordenadas y en el palacio, `prever_vigilancia` se lleva unos
14 de los 20 ms del pulso. Medido en el palacio del barrio ordenado con
puerto, en cada pulso:

- **134 pasos de simulación y 854 conos con línea de vista** (unos 15 µs
  cada uno). Se sigue a cada guardia hasta que vuelve a su rutina y después
  una vuelta entera de la ronda más larga.
- Las puertas que se oyen: 0,3 ms. Una propagación de ruido por cada puerta
  cerrada.

El error de diseño es que **todo se recalcula desde cero en cada pulso**.
Pero de un pulso al siguiente las rondas son las mismas, solo corridas un
paso, y el cono de un guardia depende únicamente de su casilla, de hacia
dónde mira y de la geometría. Además, de las 134 capas solo se guardan 17
(el horizonte de sigilo). Las demás se usan para dos resúmenes que no
dependen del pulso: «alguna vez vigilada» (la unión de toda la ronda) y,
por guardia, lo que vigila.

### Propuesta

1. **Conos recordados.** El cono de cada (casilla, mirada) se guarda en la
   pizarra con la revisión de geometría (las puertas cambian lo que se ve).
   Un guardia de ronda repite siempre las mismas casillas, así que después
   de la primera vuelta ningún cono se vuelve a calcular.
2. **El calendario de cada guardia.** Lo que vigila en una vuelta entera de
   su rutina es fijo: la unión de los conos de su ronda. Se guarda por
   guardia, con la rutina y la geometría como clave. En cada pulso solo se
   simulan el desvío (si lo hay) y el horizonte de 16 pulsos. Las dos cosas
   se resuelven con los conos recordados. «Alguna vez» y «por guardia» son la
   unión de lo simulado con el calendario de quien ya está en su rutina.
3. **Las puertas que se oyen.** El alcance del ruido de cada puerta se
   guarda con la revisión de geometría. En cada pulso solo se mira si un
   guardia está adentro.
4. **Sin `VentanaDePaso` por ahora.** `plazo_de_espera` no aparece en el
   perfil. El contrato la preveía, pero no hace falta mientras no pese.

### Cómo se verifica

Sin cambio de conducta: las huellas tienen que dar idéntico a las de `d95e0f4`.
Hay un caso a cuidar: el guardia que va atrasado respecto de su ronda (se
mueve solo si está a un paso). Para él, el calendario solo vale cuando está
parado en la casilla de su paso; si no, se lo simula como hoy. Objetivo:
que `prever_vigilancia` baje de unos 14 ms a menos de 2 ms por pulso.

## Propuesta: memoria de vigilancia por casilla (aprobada e implementada)

Idea del usuario: en vez de simular lo que harán los guardias, el grupo
anota lo que los ve vigilar, y deduce de eso cuándo cada casilla queda sin
vigilancia. Como una persona que se queda mirando antes de colarse.

### Registro

- Por bando que se infiltra, una tabla por casilla con los últimos tramos en
  que la vio vigilada (`desde`, `hasta`), unos 6 como mucho. Los tramos
  viejos pierden peso.
- En cada pulso se anotan los conos de los guardias que el grupo tiene a la
  vista (cono recordado por casilla y mirada, con la revisión de geometría).
  También se anota «observada sin vigilancia» para las casillas que el grupo
  ve: no ver a nadie mirándola también es información.
- Nada se simula: el costo es anotar unos pocos conos por pulso.

### Lectura del patrón

Por casilla, la lectura da una de estas respuestas:

- **Periódica:** los comienzos de los tramos se repiten con un período
  estable (tolerancia de ±1 pulso) y por lo menos dos vueltas vistas. De ahí
  sale cuándo vuelve a estar vigilada y cuánto dura el hueco.
- **Libre:** observada un buen rato y nunca vigilada (reemplaza a «a salvo»).
- **Sin patrón:** pocas observaciones, o tramos que no encajan. Es riesgosa.

Con esto se arma «vigilada en t» para el horizonte de sigilo, que es lo que
ya consumen las rutas sigilosas. Las casillas sin patrón se tratan como
vigiladas, con un costo alto pero no infinito, para que pasar sin
información sea un riesgo y no una prohibición.

### Adaptarse a lo irregular

- **Desvíos:** si una casilla periódica aparece vigilada fuera de lo
  esperado (o libre cuando se esperaba vigilada), su patrón queda en duda:
  baja a «sin patrón» hasta que vuelva a encajar una vuelta. El grupo nota
  que algo cambió y no confía a ciegas.
- **Varios guardias sobre la misma casilla:** si los tramos no tienen un
  solo período, se prueba con los dos períodos más frecuentes (dos guardias
  con rondas distintas). Si tampoco encaja, queda «sin patrón».
- **Margen:** el hueco que se usa es el deducido, menos un pulso de cada
  lado. Cuanto menos vueltas vistas, más margen.
- **Atraso del guardia:** un guardia que se demora corre el patrón. La
  tolerancia de ±1 lo absorbe; si se corre más, cae en «en duda».

### Esperar y decidir (plan Infiltrarse)

- Si el camino hasta el objetivo tiene casillas sin patrón, el grupo espera
  observando desde donde está, a salvo, hasta que se aclare o hasta un plazo.
- Al vencer el plazo, se arriesga por el camino con menos casillas sin
  patrón. Es una decisión simple a propósito: la versión fina va a la
  etapa 6 (dirección).

### Respaldo: el sistema de hoy en los lugares confusos

Si después de esperar el plazo el paso sigue confuso (muchas casillas en
duda o sin patrón en el único camino), se usa la simulación de hoy
(`prever_vigilancia`), solo para los guardias que el grupo ve cerca de ese
paso y solo durante el cruce. Así se usa pocas veces, y lo caro queda
acotado a donde hace falta. Se registra en el diagnóstico cada vez que se
usa, para saber cuán seguido pasa.

### Qué cambia y cómo se verifica

- Cambia la conducta: entrar cuesta más, hay esperas para observar y hay
  sorpresas. Las huellas se regraban y hace falta una prueba jugable.
- Pruebas mínimas: un guardia de ronda fija da un patrón periódico tras dos
  vueltas; un desvío lo pone en duda; dos rondas sobre la misma casilla.
- Costo: `prever_vigilancia` deja de correr en cada pulso; la memoria debería
  costar menos de 1 ms por pulso. Se mide con `medicion_pulsos`, contando
  aparte las veces que se usa el respaldo.

### Cómo quedó (2026-12-17)

- `memoria_vigilancia.rs`: los tramos por casilla (6 como mucho, 160
  pulsos de vida), la lectura (una serie, dos series alternadas o sin
  patrón; atrasada o con un tramo que no encaja queda en duda) y tres pruebas
  mínimas: ronda fija, desvío y dos rondas.
- `prever_vigilancia` anota los conos de los guardias a la vista y llena los
  mismos campos de antes (`vigilancia_prevista`, `siempre`, `alguna_vez`,
  `por_vigia`), así que las rutas sigilosas, la emboscada y el plazo no
  cambiaron. Una casilla sin patrón cuenta como vigilada en todo el
  horizonte (`COSTO_VISTO`: riesgo, no prohibición).
- Respaldo: al vencer el plazo de observar (`paso_confuso`), el plan pasa a
  simular a los guardias (`simular_vigilancia`) hasta que cambie de plan; se
  ofrece «sin paso oculto» recién al vencer un segundo plazo. Simplificación
  respecto de la propuesta: se simula a todos los guardias a la vista, no
  solo a los del paso. Se cuenta con `vigilancia_respaldo` en el perfil.
- Optimización del sistema viejo: los conos se guardan en la pizarra por
  (casilla, mirada) con la revisión de geometría. La simulación bajó de unos
  14 ms a unos 2,4 ms por pulso.
- Pruebas: la del hueco del distraído usa el respaldo. Las de «sin paso
  oculto» pasan a 4 guardias: con 3, el grupo ahora encuentra paso (espera
  más y observa desde más cerca). Pasan además 3 que fallaban de antes
  (emboscada al mirador, formar línea y cargar, escabullirse). Huellas
  regrabadas.

| Escenario | `prever_vigilancia` antes | ahora | media del pulso |
|---|---|---|---|
| Palacio, barrio ordenado, puerto | 15 ms | 1,5 ms (con respaldo en 49 de 109 pulsos) | 8,2 ms |
| Calles, barrio ordenado, puerto | 14 ms | 0,7 ms | 7,3 ms |

Pendiente: los máximos de las calles ordenadas (40 a 47 ms) vienen de otra
parte; se miran en la 5.6.

## El lugar como fortaleza: propuesta de postergarla (pendiente de visto bueno)

Medido antes de proponer (`medicion_pulsos` con marcas temporales):
la formación, que hoy prueba todos los pasos del escenario, cuesta menos
de 0,1 ms por pulso en el fuerte y en las calles ordenadas. Esta familia
no resuelve ningún problema de tiempo, y su consumidor real (dónde
defender, repliegue, rutas de huida) es la dirección de la etapa 6.

Propuesta: no hacerla ahora. Pasa a la etapa 6 junto con su consumidor,
cuando se sepa qué preguntas le hace la dirección, así no se arman
estructuras a ciegas. La 5.5 sigue con lo que sí pesa:

1. **El mapa de peligro** (fuerte: unos 5,5 de los 16 ms del pulso). Se
   recalcula entero para los dos bandos en cada pulso: una inundación por
   cada rival y otra por cada ficha propia, más una segunda pasada si hay
   brechas. Se diagnostica la estructura antes de proponer.
2. **Los picos de las calles ordenadas** (máximos de 40 a 47 ms con una
   media de 7): falta saber qué pulso y qué parte los produce.

## Diagnóstico del mapa de peligro y de los picos (2026-12-17)

Postergar «el lugar como fortaleza»: aprobado. Para ver los picos se agregó
`PICOS=<ms>` a `medicion_pulsos`: muestra, por cada pulso más lento que eso,
qué etiquetas se llevaron el tiempo.

**Los picos son el mapa de peligro.** En las calles ordenadas, los pulsos de
40 a 48 ms son los del combate abierto. `peligro::calcular` se llama de 3 a 5
veces por pulso, a unos 6 ms cada una, y se lleva más de la mitad del pulso.
En el fuerte pasa lo mismo, más parejo: unas 2,3 llamadas por pulso.

**No es cálculo repetido.** Entre una llamada y la siguiente del mismo bando,
la entrada es igual solo entre el 12 y el 15 % de las veces: las fichas se
mueven entre la decisión y la ejecución. Guardar el mapa en la pizarra
rendiría poco.

**El costo está adentro de cada mapa** (calles ordenadas, 191 ms en total):

| Parte | ms | Qué es |
|---|---|---|
| Inundaciones rivales | 74 | una por rival, y otra si hay brechas |
| Inundaciones propias | 39 | una por ficha propia |
| Llegada para atacar | 34 | por cada casilla alcanzada, sus contactos en un `BTreeMap` por casilla |
| Ordenar y anotar lo propio | 18 | |

El error de diseño es que **cada inundación recorre el tablero entero**:
unos 0,26 ms cada una en un mapa grande. Las decisiones, en cambio, miran lo
cercano: quién llega primero a la pelea, un borde para huir, una casilla
para formar. En un mapa chico no se nota; en las calles, la mayoría de lo
recorrido queda lejos de cualquier decisión.

**Además, fuera del pulso:** la app calcula `peligro_visible` en cada vista
(6 a 8 ms en las calles) para la capa T, que ya no se muestra (se decidió
dejarla como vestigio).

## Propuesta: el mapa de peligro (descartada, 2026-12-17)

> Descartada por el usuario: optimizaba un diseño que no era el pensado. La
> idea original no era que el peligro recorriera todo el mapa, sino que cada
> grupo atendiera la amenaza que el otro proyecta sobre él: los caminos por
> los que lo pueden atacar (como las flechas de la carga), para poder formar
> un frente. Se reemplaza por «la amenaza entre grupos» (abajo). Su paso 1
> (sacar la capa T de la vista) se conserva ahí.

1. **Sacar el cálculo de la vista.** La app deja de pedir `peligro_visible`
   en cada vista; la capa T queda vacía hasta que se retire en la etapa 6.
   No cambia la conducta.
2. **Tablas densas en lugar de `BTreeMap` por casilla.** Lo que cada rival
   tarda en llegar a atacar cada casilla y lo que tarda cada ficha propia se
   guardan en tablas por índice de casilla, como `Tiempos`. No cambia la
   conducta (las huellas tienen que dar idéntico).
3. **Inundaciones con horizonte.** Cada inundación para al llegar a
   `HORIZONTE_PELIGRO` pulsos (propuesta inicial: 30, ajustable midiendo).
   Más allá, la casilla cuenta como «no llega», que es lo que ya pasa con lo
   inalcanzable. Esto sí puede cambiar decisiones lejanas (por ejemplo, entre
   dos bordes para huir, los dos lejos de todo rival quedan empatados y se
   elige el más cercano). Se mide cuánto cambian las huellas antes de
   regrabarlas, y se revisan los consumidores que miran lejos (la huida al
   borde).

Orden: 1 y 2 primero, verificando huellas idénticas; después 3, con su
medición. Objetivo: que el pulso del combate abierto en las calles quede por
debajo de 25 ms.

## Propuesta: la amenaza entre grupos (aprobada)

### Cómo está hoy

Conviven dos sistemas que miden la amenaza:

- **El evaluador de postura** (`postura.rs`): las rutas por las que cada
  rival llegaría a atacarnos, con horizonte de 24 pulsos
  (`HORIZONTE_EXPOSICION`). De ahí salen el choque imaginado, el repliegue
  y las flechas que ve el jugador. Es lo más cercano a la idea original.
- **El mapa de peligro** (`peligro.rs`): inunda desde cada rival y desde
  cada ficha propia por todo el tablero, sin horizonte, y anota en cada
  casilla cuándo llega cada uno. Además arma el control, las brechas y el
  desborde, que hoy solo usan las pruebas y la capa T.

### Qué pregunta cada consumidor del mapa de peligro

| Consumidor | Pregunta | Qué tan lejos mira |
|---|---|---|
| Escolta (`combate.rs`, alrededor del protegido) | entre las casillas pegadas al protegido, ¿en cuál llega más tarde el rival? | al lado del grupo |
| Al caído (`imaginar_al_caido`) | ¿el rival llega al caído en 4 pulsos o menos? ¿quién de los nuestros llega antes a levantarlo? | 4 o 5 pulsos |
| Desenlace de Al caído (registro) | ¿el portador quedó a más de 4 pulsos del rival? | 4 pulsos |
| Aperturas (por el jefe, contracarga, blancos de la carga) | ¿a qué casilla pegada al rival llego antes que sus compañeros? | entre los dos grupos |
| Huida al borde | ¿a qué borde llega más tarde el rival, y de esos el más cercano? | todo el tablero |
| Capa T (la app, en cada vista) | dibujar el peligro | todo el tablero; ya no se muestra |

Todas las preguntas, salvo la huida, miran cerca de los grupos: entre ellos
o pegado a uno de ellos. Recorrer el tablero entero solo lo pide la huida.

### Propuesta

1. **Sacar la capa T de la vista.** La app deja de calcularla en cada vista.
   No cambia la conducta.
2. **Las vías de ataque.** Por cada rival, una búsqueda hacia nuestro grupo
   que se detiene al llegar a las casillas de contacto con alguno de los
   nuestros (o al horizonte de 24 pulsos, si no llega antes). Se frena en
   nuestra zona de control, como hoy. Da tres cosas:
   - **las vías**: el camino de cada rival hasta nosotros (las flechas);
   - **el frente**: las puntas de las vías, las casillas por donde entraría
     el ataque, con quién llega y cuándo; es lo que hace falta para formar
     una defensa;
   - **las llegadas en la zona de interés**: los tiempos de cada rival en
     las casillas que recorrió, que es justo la zona entre los grupos y
     alrededor del nuestro. Con eso se responden la escolta, al caído y las
     aperturas, sin cambiar sus preguntas.

   Lo propio es igual, a la inversa: de cada ficha nuestra hacia el rival,
   hasta el contacto o el horizonte. Las aperturas comparan las dos cosas.
3. **La huida con información del contexto: un campo de salida.** Se
   calcula una vez por revisión de geometría: por cada casilla, la
   distancia a la salida o el borde más cercano y hacia dónde queda (una
   sola búsqueda desde todas las salidas). Quien huye no busca bordes por
   el tablero: sigue el campo cuesta abajo, eligiendo entre los pasos que
   bajan el que se aleja de las vías de ataque. Así la huida tiene una
   dirección sin recorrer el mapa, y sirve también para Salir y la escolta.
4. **Una sola fuente para el evaluador.** El evaluador de postura toma las
   vías de ataque en lugar de calcular sus rutas aparte. Así el choque
   imaginado, las flechas y las decisiones de combate miran la misma
   amenaza. Se hace después de 2 y 3, solo si al medir sigue pesando.

### Otra información del contexto que puede ahorrar cálculos

- **Los pasos angostos** (`contexto.pasos`, que ya existen): si una vía de
  ataque cruza un paso angosto, ese paso es un buen lugar para el frente.
  Queda anotado para la etapa 6 (el lugar como fortaleza); por ahora solo
  se marca en el frente que la vía cruza un paso.
- **El lado de la amenaza:** la dirección promedio por la que llegan las
  vías. Orienta el frente y la huida («alejarse es ir para el otro lado»)
  sin más búsquedas.
- **Los espacios y conexiones** (`contexto.espacios`, `conexiones`, con la
  marca de salida): de ahí salen las salidas para el campo de salida.

### Notas que el grupo anota (aprobado, 2026-12-17)

Idea del usuario: que los grupos anoten lo que descubren para no volver a
calcularlo. Sirve para lo que se aprende observando (no se puede
recalcular), no para lo que cambia cada pulso ni para lo que depende solo
del mapa (eso ya se guarda por revisión de geometría). Se agregan dos, por
bando:

- **Por dónde vino el rival:** las puntas del frente que se vieron. Si el
  rival sale de la vista, el grupo sigue sabiendo de qué lado esperarlo
  (alimenta el lado de la amenaza).
- **Salida peligrosa:** el borde donde hirieron a alguien del bando. El
  campo de salida la evita mientras haya otra.

«Buen lugar para resistir» queda para la etapa 6, con el lugar como
fortaleza.

### Qué se elimina

El control, las brechas, el desborde y la capacidad del mapa de peligro
(hoy solo para pruebas y la capa T) y las inundaciones sin horizonte. Sus
pruebas se adaptan o se borran si no son críticas.

### Cómo se verifica

- Cambia la conducta: la huida cambia de criterio y las preguntas cercanas
  pueden cambiar en casos raros. Se mide cuánto cambian las huellas antes de
  regrabarlas, y hace falta una prueba jugable.
- Pruebas mínimas: las vías paran en el contacto; el frente tiene las puntas;
  el campo de salida baja hacia la salida más cercana.
- Objetivo: combate abierto en las calles por debajo de 25 ms en el peor
  pulso.

### Cómo quedó (pasos 1 a 3, 2026-12-17)

- Paso 1: la capa T dejó de calcularse en la vista.
- Paso 2 (`peligro.rs`): cada inundación para `MARGEN_AMENAZA` (5) pulsos
  después de tocar el control del otro bando, o en el horizonte de
  exposición (24). Se quitaron la capacidad, las brechas, el desborde y la
  segunda pasada; la llegada para atacar se calcula al consultarla; queda el
  frente (puntas), sin consumidor hasta la etapa 6.
- Paso 3 (`amenaza.rs`): el campo de salida por grafo, bando y versión de
  notas, guardado en la pizarra; la huida lo sigue cuesta abajo eligiendo el
  paso más lejos del rival (o de sus entradas anotadas); si no baja ninguno,
  va al borde libre más cercano. Las notas: entradas del rival (al trabarse)
  y salidas peligrosas (heridas cerca del borde).
- Pruebas: se borraron las de capacidad, brechas y desborde; se agregaron
  la vía que para tras el contacto y el campo de salida (con la salida
  peligrosa). En «la carga no va y viene», la banda quebrada ahora se escapa
  por el borde cercano: la prueba acepta esa salida. La de la sangre pasó a
  la semilla 1. Huellas regrabadas.
- El paso 4 (el evaluador con las vías) no hace falta por ahora.

| Escenario | Antes | Después |
|---|---|---|
| Calles, barrio ordenado, puerto | 7,4 ms (máximo 48) | 5,4 ms (máximo 29) |
| Calles, barrio ordenado, sin agua | 9,1 ms (máximo 48) | 6,0 ms (máximo 28) |
| Fuerte en descampado | 16 ms (máximo 29) | 10,3 ms (máximo 26) |

`peligro::calcular` pasó de unos 20 ms a 1,4 ms en los pulsos de combate de
las calles. Pendiente para la 5.6: en el pico que queda (31 ms en las calles
ordenadas con el blanco al agua) solo 8 ms tienen etiqueta; falta medir el
resto.

## Pendiente: la escolta le tapa el paso a Rima en la escalera (prueba jugable, 2026-12-17)

Registro: `target/registros-combate/encuentro-1797542717-25.log` (rescate
de Rima, calles con palacio). No se arregla ahora; queda para retomar.

Qué se ve en el registro, de los pulsos 89 a 96 en adelante: el grupo pasa
a Escoltar y Rima (evacuada, en (32,17)) quiere ir a (33,17) en todos los
pulsos, pero no se mueve. Ashur y Tamin se intercambian en cada pulso entre
(33,17) y (34,17): justo la casilla adonde va Rima y la de al lado. En la
fila 17 hay vacío y escalera (31 a 33): se mueven entre niveles, por eso el
jugador los ve subir y bajar y oye pasos, pero en el plano parecen quietos.

Hipótesis (sin verificar):

- La escolta (`combate.rs`, el arma de la escolta alrededor del protegido)
  excluye la casilla exacta adonde va el protegido (`q != destino`), pero
  esa comparación es con `Posicion` completa (con z). Un escolta en la misma
  columna, un nivel arriba o abajo, también ocupa la casilla para el
  movimiento (las fichas bloquean la columna con diferencia de nivel menor
  a 2), así que le tapa el paso igual.
- El intercambio: los dos escoltas eligen por llegada rival mínima entre
  las casillas pegadas al destino; al moverse uno, la mejor para el otro
  cambia, y se cruzan cada pulso.
- El registro no anota el nivel (z) de las fichas; conviene agregarlo para
  ver estos casos.

## Para la etapa 6 y después: que los actores no se bloqueen (pedido del usuario, 2026-12-17)

**Etapa 6 (dirección): planes contradictorios entre actores.** El caso de
la escolta de Rima es uno de varios posibles: dos actores quieren el mismo
lugar (estar primero en la formación, la casilla pegada al protegido) y se
cambian de lugar cada pulso, o uno le tapa el paso al otro. Hoy cada actor
elige su casilla por su cuenta. La dirección tiene que repartir los
lugares: reservar destinos y pasos por pulso (incluida la columna, por los
niveles), mantener la elección mientras siga valiendo en vez de volver a
elegir cada pulso, y no poner a nadie en el paso de quien se mueve. Como
prueba: detectar idas y vueltas en el registro (una ficha que vuelve a la
casilla de dos pulsos antes varias veces seguidas) en los escenarios del
banco.

**Después del refactor (mecánica nueva): empujar o intercambiarse con un
civil.** Quien corre durante el combate (huye, carga, escolta) y encuentra
un civil en el camino, por ejemplo en un pasillo, lo puede apartar de un
empujón o intercambiar lugares con él. Hace falta definir el costo (un pulso,
ruido), quién puede (¿también entre aliados?), qué pasa con el civil y cómo
se muestra y suena. Por ahora el civil bloquea el paso.

## 5.6: lo que quedaba en los picos, y el paso 4 de la amenaza (2026-12-17)

Se agregaron marcas de perfil permanentes por fase del pulso (`fase ...`) y
en las decisiones de combate (`decidir_plan`, `imaginar_*`,
`planificar_movimientos`). Sin la feature `perfil` no cuestan nada.

Con ellas, el pico de 31 ms de las calles ordenadas era sobre todo
`planificar_movimientos` (11 ms) y el evaluador de postura: el segundo
sistema de amenaza, con el mismo error de diseño (búsquedas hasta 254
pulsos y su propio grafo reconstruido en cada llamada). Se hizo el paso 4
aprobado («solo si sigue pesando»), por ahora sin cambiar la conducta:

- **Esqueleto del evaluador:** casillas, pasos y contactos se guardan en la
  pizarra por grafo y se comparten entre evaluadores.
- **Rutas hacia destinos acotadas:** la búsqueda de `movimiento` para cuando
  todos los destinos quedan fijos.
- **Llegadas de cada ficha recordadas** dentro de cada evaluador.

Huellas idénticas. Medido (media / máximo):

| Escenario | Antes | Después |
|---|---|---|
| Calles, barrio ordenado, puerto, blanco al agua | 9,1 / 32 ms | 6,6 / 22 ms |
| Calles, barrio ordenado, puerto | 5,4 / 29 ms | 5,3 / 24 ms |
| Fuerte en descampado | 10,3 / 26 ms | 8,7 / 22 ms |

Todos los escenarios quedan con máximo por debajo de 25 ms. Lo que sigue
cambiando conducta (la amenaza del evaluador acotada como las vías) no hace
falta por ahora.

## 5.6: banco de capacidad contra la referencia (2026-12-17)

La referencia del banco es de antes de la memoria de vigilancia y de la
amenaza entre grupos; quedó fuera de tolerancia en 6 escenarios. Se regrabó con visto bueno
del usuario: los éxitos en escenarios llenos de guardias no importan (3
personas contra un palacio); importan las trabas de la IA y el rendimiento.

- **Lo esperado por diseño:** más pulsos esperando en los escenarios con
  guardias (Palacio viejo 16 peores, Palacio ordenado 14, Gran puerto
  aduana 14) y más tiempo hasta el objetivo (Palacio ordenado 123 → 174,
  aduana 91 → 141). El grupo observa antes de colarse.
- **Mejoras:** Campamento elevado en ladera pasa de 3 a 10 éxitos;
  Descampado de 8 a 11.
- **A mirar:** más pulsos a la vista en Palacio ordenado (15 peores),
  Campamento elevado (11) y Fuerte en descampado (11); y en Palacio ordenado
  ningún éxito (antes 4) y 4 extracciones peores. Posibles causas: las
  casillas sin patrón cuestan `COSTO_VISTO` y no prohíben, así que a veces se
  arriesgan; o el respaldo, que en ese palacio entra en casi la mitad de los
  pulsos. Juzgar las decisiones (no el resultado) mirando registros de esas
  semillas.
