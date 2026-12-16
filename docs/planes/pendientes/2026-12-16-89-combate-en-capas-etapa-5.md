# Plan: combate en capas, etapa 5 — banco de capacidad, la puerta y el contexto táctico

| Campo | Valor |
|---|---|
| ID | PLAN-2026-089 |
| Estado | En curso (visto bueno del 2026-12-16) |
| Creado | 2026-12-16 |
| Actualizado | 2026-12-16 |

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

1. [ ] Consultas de diagnóstico de solo lectura: objetivo alcanzado y en qué
       pulso, alerta del lugar y grupo a la vista.
2. [ ] Prueba `capacidad_combate`: casos, métricas, informe y comparación.
3. [ ] Comprobar que los 8 casos se arman; ajustar y anotar los que no.
4. [ ] Grabar la referencia de la etapa 4 y correrla dos veces: tiene que
       coincidir consigo misma (determinismo).
5. [ ] Anotar en este plan la línea base: la distribución de desenlaces y las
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

8. [ ] Con el diagnóstico de esperas y el banco, encontrar por qué una espera
       dura más que su plazo: en el Descampado, plazo de 4 pulsos y espera de
       20. La hipótesis del diseño (el plazo de `plazo_de_espera`) no lo
       explica, según la medición de la etapa 0.
9. [ ] Proponer la corrección en este plan, con la causa medida, y esperar el
       visto bueno antes de implementarla.
10. [ ] Implementar y correr el banco.

### 5.4 Orden de las familias

11. [ ] Con la línea base y lo aprendido en 5.2 y 5.3, proponer el orden de las
        familias: la que más mejore las métricas más flojas va primero.

### 5.5 Las familias del contexto

Cada una con el ciclo de «Cómo se agrega cada familia».

12. [ ] **Moverse**: `Lugares`, `CampoDistancias`, `Salida`, `RutaDeHuida`.
        Rutas largas y búsquedas acotadas; por dónde se sale y por dónde se
        huye.
13. [ ] **El tiempo de los guardias**: `CalendarioVigilancia` y
        `VentanaDePaso`. Cuándo pasa cada ronda y cuándo hay una ventana para
        cruzar. Debería reemplazar a buena parte de `prever_vigilancia`, que hoy
        es lo más caro del pulso (17 ms en el barrio viejo).
14. [ ] **El lugar como fortaleza**: `Umbrales`, `PasoAngosto`, `LadoDePaso`.
        Pasos angostos, de qué lado queda cada uno y dónde se defiende el
        lugar.

### 5.6 Cierre

15. [ ] Presupuesto 5: ≤ 10 ms de pulso (mediana del peor caso pesado) y
        ≤ 25 ms de máximo, con `medicion_pulsos`.
16. [ ] Banco completo dentro de tolerancia contra la referencia de la
        etapa 4.
17. [ ] Prueba jugable del usuario.
18. [ ] Actualizar el diseño y el contrato 16 con lo que cambió respecto de lo
        escrito.

## Verificación

- [ ] `capacidad_combate` dentro de tolerancia en los 8 casos.
- [ ] La referencia coincide consigo misma en una segunda corrida.
- [ ] `medicion_pulsos` dentro del presupuesto 5.
- [ ] `cargo test --release` en el core y la app: sin fallas nuevas (hoy
      fallan 7 del core y 1 de la app desde antes del refactor). Las pruebas
      que fijaban la conducta vieja de la IA se adaptan con cambios mínimos, y
      se anota cuáles.
- [ ] Binarios de release y debug rearmados.
- [ ] Prueba jugable del usuario.
- [ ] Se cumplieron los controles y la definición de terminado de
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
