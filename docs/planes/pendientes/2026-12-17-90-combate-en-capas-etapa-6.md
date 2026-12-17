# Plan: combate en capas, etapa 6 — la dirección: que los actores no se traben

| Campo | Valor |
|---|---|
| ID | PLAN-2026-090 |
| Estado | Pendiente (propuesta, sin visto bueno) |
| Creado | 2026-12-17 |
| Actualizado | 2026-12-17 |

## Resultado buscado

La capa de dirección (planes, comportamientos y papeles) deja de producir
trabas: nadie se queda yendo y viniendo, nadie le tapa el paso a un
compañero, ningún plan queda estancado sin decidir, y el combate sigue
dentro del presupuesto de rendimiento de la etapa 5.

No se busca que el grupo gane más. Lo que importa son las trabas de la IA
(quedarse atascado en un pensamiento) y el rendimiento. Que un grupo chico
fracase ante un lugar lleno de guardias es natural (memoria del usuario,
2026-12-17).

## Referencias

- Diseño: [combate en capas](../../diseno/combate-refactor-en-capas.md),
  secciones 4 (la capa 6, dirección), 11 (etapas) y 16 (lo que cambió en la
  etapa 5).
- Contrato: [16](../../tecnica/acciones/16-combate-refactor-en-capas.md),
  secciones 4.6 (contexto), 6.1 (capas y módulos), 9 (puntos de control).
- Plan anterior: [PLAN-2026-089](../completados/2026-12-16-89-combate-en-capas-etapa-5.md),
  en especial «Rediseño del combate abierto: cierre y pendientes», «Pendiente:
  la escolta le tapa el paso a Rima en la escalera» y «Para la etapa 6 y
  después».
- Contrato 13 (comportamientos, temple) y contrato 12 (planes): los toca la
  etapa de limpieza, no esta.

## Decisión previa: separar la dirección de la limpieza

El contrato 16 (sección 9) define la etapa 6 como **limpieza**: retirar lo
temporal, reubicar módulos y actualizar contratos, con resultados idénticos a
la etapa 5. Durante la etapa 5 se fueron asignando a la «etapa 6» los
arreglos de la dirección, que **cambian conducta a propósito**.

Las dos cosas no se verifican igual: la limpieza se comprueba con huellas
idénticas; la dirección, con el banco y la prueba jugable. Además, la
limpieza retira el banco y el diagnóstico, que son justo las herramientas
que necesita la dirección.

**Propuesta:** etapa 6 = la dirección (este plan); etapa 7 = la limpieza
(plan aparte, después). Si se aprueba, se actualizan la tabla de etapas del
diseño (sección 11) y la del contrato 16 (sección 9) antes de empezar.

## Diagnóstico: qué falla hoy en la dirección

Lo visto en la etapa 5 y en la prueba jugable apunta a un mismo error de
diseño, además de pendientes sueltos de los planes.

**Cada actor elige su lugar solo, y de nuevo en cada pulso.**

- Los comportamientos le dan a cada actor un papel y un destino
  (`comportamientos.rs`, `combate.rs`; las rutas en `postura.rs`,
  `planificar_movimientos`). Cada uno elige mirando el mapa y a los demás
  *como están ahora*, no como van a quedar.
- El reparto es parcial: `repartir_casillas` (`combate.rs`) reparte sin
  repetir las casillas de ataque junto a los rivales (la carga, «por el
  jefe»), pero solo entre esos actores y para ese uso. La escolta
  (`escoltar`, `comportamientos.rs`), los cubridores y el resto eligen cada
  uno por su cuenta, y nadie cuenta las casillas por columna (con niveles).
- La elección no se sostiene: en el pulso siguiente se vuelve a elegir
  desde cero. Si al moverse uno cambia la mejor casilla del otro, los dos se
  cruzan, y en el pulso siguiente se vuelven a cruzar.
- Los choques se resuelven tarde, en las reglas: `fase_movimiento`
  (`reglas/mover.rs`) mueve en orden de prioridad y el que llega segundo no
  se mueve. La decisión nunca se entera de que tapó a alguien.

Casos vistos:

- **La escolta de Rima** (registro `encuentro-1797542717-25.log`, pulsos 89
  a 96 y siguientes): Rima quiere ir a (33,17) en todos los pulsos. Ashur y
  Tamin se cambian cada pulso entre (33,17) y (34,17), entre niveles de una
  escalera, y le tapan el paso. La exclusión de la escolta compara la
  casilla con nivel incluido, pero una ficha en la misma columna, un nivel
  arriba o abajo, también bloquea.
- **La carga que iba y venía** (prueba `la_carga_no_va_y_viene_por_una_casilla_tapada`,
  ya corregida para ese caso puntual): el mismo patrón.

**Pendientes de los planes** (del plan 089):

1. Salidas que no llegan (fuerte): después de matar al objetivo, el grupo
   sigue peleando mientras sale y no llega a la salida en 200 pulsos (8 de 20
   semillas, medido en la etapa 5, antes de la amenaza entre grupos).
2. Defensores ante la alarma: guardias que la oyen y no hacen nada útil.
3. Otros planes estancados: ver si Salir o Retirada se atascan como lo hacía
   Asaltar.

## Alcance

### Incluido

- **Diagnóstico medido de las trabas** en el banco, antes de proponer
  arreglos (paso 6.1).
- **El reparto de lugares por bando** (paso 6.2): el arreglo de fondo.
- **Los pendientes de los planes** que el diagnóstico confirme como trabas
  (paso 6.3).
- **El lugar como fortaleza, mínimo, con su consumidor**: formar el frente
  en un paso angosto (paso 6.4), solo si el diagnóstico o la prueba jugable
  muestran que la defensa queda mal parada sin él.

### No incluido

- La limpieza (retirar las capas T y D, `diagnostico.rs`, `acierto_lectura`,
  `igualar_bandos`, las huellas; reubicar módulos; contratos 12, 13 y 15):
  etapa 7.
- Empujar o intercambiarse con civiles: mecánica nueva, después del
  refactor (plan 089, «Para la etapa 6 y después»).
- Amenazas no vistas en la lectura (una alarma sin saber quién la oyó,
  refuerzos nunca vistos): es capacidad nueva, no una traba.
- Pistas para encontrar al objetivo, el director dramático, y que el grupo
  gane más en los lugares grandes.

## Precondiciones

- Etapa 5 cerrada (plan 089 completado, `0dbb1f5`).
- Visto bueno de este documento y de la separación en etapas 6 y 7.

## Pasos

### 6.1 Diagnóstico (sin cambios de IA)

1. [ ] El registro de combate anota el nivel (z) de cada ficha: sin eso, los
       casos de escalera no se ven.
2. [ ] Detectores en el banco, por partida:
       - **idas y vueltas:** una ficha que vuelve a la casilla de dos pulsos
         antes tres o más veces seguidas;
       - **movimiento frustrado:** una ficha cuyo intento es moverse y no se
         mueve, tres o más pulsos seguidos;
       - **plan estancado:** un plan sin avance más allá de su plazo, sin
         decidir ni ofrecer nada;
       - las partidas bloqueadas, que ya se cuentan.
3. [ ] Correr el banco (escenarios y 3 contra 3) y anotar en este plan
       cuántas trabas hay de cada tipo, en qué escenarios, y un ejemplo de
       cada una con semilla y pulso.
4. [ ] Con eso, confirmar o descartar los pendientes de los planes (salidas
       del fuerte, defensores ante la alarma, Salir y Retirada).

### 6.2 El reparto de lugares por bando

5. [ ] Proponer en este plan el diseño del reparto, con lo medido en 6.1. La
       idea de partida:
       - cada comportamiento expresa un **deseo** por actor (el destino que
         quiere y sus alternativas aceptables), en vez de fijar la casilla;
       - un **reparto por bando y por pulso** asigna destinos distintos
         (por columna, contando los niveles), en orden de prioridad del
         papel; es `repartir_casillas` generalizado a todos los papeles,
         no una pieza nueva al lado;
       - **la elección se sostiene:** si el destino del pulso anterior sigue
         siendo aceptable, se conserva, aunque haya otro apenas mejor;
       - **nadie se para en el paso de quien se mueve:** el reparto no da
         como destino la casilla del próximo paso de un actor de más
         prioridad.
6. [ ] Implementar con visto bueno y medir: idas y vueltas y movimientos
       frustrados en el banco, partidas bloqueadas, y presupuesto de
       rendimiento.

### 6.3 Pendientes de los planes

7. [ ] Para cada traba confirmada en 6.1 que el reparto no resuelva: causa
       medida, propuesta en este plan, visto bueno, implementación y banco.

### 6.4 El lugar como fortaleza, mínimo (condicional)

8. [ ] Solo si 6.1 o la prueba jugable lo piden: proponer cómo la defensa
       usa el frente de la amenaza (las puntas de las vías, ya calculadas) y
       los pasos angostos del contexto (`contexto.pasos`) para formar donde
       entra el ataque. Sin estructuras nuevas si no hacen falta.

### 6.5 Cierre

9. [ ] Banco: sin idas y vueltas ni movimientos frustrados prolongados; las
       partidas bloqueadas no aumentan. Regrabar la referencia con visto
       bueno.
10. [ ] Presupuesto 5 (≤ 10 ms de media, ≤ 25 ms de máximo) con
        `medicion_pulsos`.
11. [ ] Prueba jugable del usuario (si se puede, la del rescate de Rima).
12. [ ] Actualizar el diseño y el contrato 16 con lo que cambió.

## Verificación

- [ ] Detectores de 6.1 en el banco: idas y vueltas en cero, movimientos
      frustrados prolongados en cero o explicados uno por uno.
- [ ] Partidas bloqueadas: no más que en la referencia de la etapa 5.
- [ ] `medicion_pulsos` dentro del presupuesto 5.
- [ ] `cargo test --release` en el core y la app sin fallas nuevas (al
      empezar fallan 4 del core y 1 de la app, todas de antes). Las pruebas
      que fijaban la conducta vieja se adaptan con cambios mínimos y se
      anota cuáles.
- [ ] Binarios de release y debug rearmados.
- [ ] Prueba jugable del usuario.
- [ ] Se cumplieron los controles y la definición de terminado de
      `docs/metodologia-desarrollo.md`.

## Riesgos y decisiones operativas

- **El reparto toca a todos los comportamientos.** Para no romper todo a la
  vez, se puede introducir primero para la escolta y la formación (donde se
  vieron las trabas) y después extenderlo.
- **Sostener la elección puede volver a la IA más lenta en reaccionar.** La
  propuesta de 6.2 tiene que decir cuándo se abandona un destino (deja de
  ser aceptable, o aparece uno mucho mejor), y el banco lo mide.
- **Rendimiento:** el reparto es un paso más por bando y pulso. Debe usar lo
  que ya está en la pizarra (rutas, llegadas) y no buscar de nuevo.
- **Cada parte nueva se propone antes de implementarse** (6.2, 6.3, 6.4), con
  la causa medida, como en la etapa 5.

Esta sección no puede crear reglas de juego ni decisiones técnicas. Si durante
la ejecución aparece una, se actualiza y aprueba primero su documento canónico;
el plan solo registra el enlace y el efecto sobre el trabajo.

## Resultado de la implementación

> Completar antes de mover a `completados/`.

- Fecha de finalización:
- Resultado:
- Verificaciones ejecutadas:
- Desviaciones respecto del plan:
- Trabajo posterior: plan de la etapa 7 (limpieza).
