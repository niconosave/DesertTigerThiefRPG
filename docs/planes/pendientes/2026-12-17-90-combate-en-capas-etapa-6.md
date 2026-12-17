# Plan: combate en capas, etapa 6 — la dirección nueva

| Campo | Valor |
|---|---|
| ID | PLAN-2026-090 |
| Estado | Pendiente (propuesta 2, sin visto bueno) |
| Creado | 2026-12-17 |
| Actualizado | 2026-12-17 |

## Resultado buscado

Una capa de dirección nueva (planes, maniobras y papeles) reemplaza a la
actual. Hace todo lo que hoy sabe hacer la IA, o más, y está ordenada en una
jerarquía donde **la coordinación sale del plan**:

- el plan elige qué hace el grupo;
- la maniobra reparte el trabajo entre todos;
- un reparto del bando garantiza que los lugares y los pasos no choquen.

Ningún actor elige por su cuenta adónde ir. Se espera que sea más estable: sin
idas y vueltas, sin compañeros que se tapan el paso y sin elecciones que
cambian de un pulso a otro sin motivo.

## Criterio del refactor (aclaración del usuario, 2026-12-17)

- Se conservan los **resultados**: todo lo que la IA sabe hacer hoy (ver
  «Capacidades que se conservan»).
- Los algoritmos y la estructura **no** tienen que ser los mismos: se eligen
  los que mejor sirvan.
- Las huellas idénticas de las etapas 1 a 4 fueron una herramienta para
  verificar sin jugar, no un pedido del usuario. En esta etapa se usan solo
  donde sirven: en el paso que reordena el código sin cambiar decisiones
  (6.2).

## Referencias

- Diseño: [combate en capas](../../diseno/combate-refactor-en-capas.md),
  secciones 4 (la capa 6, dirección), 11 (etapas) y 16 (lo que cambió en la
  etapa 5).
- Contrato: [16](../../tecnica/acciones/16-combate-refactor-en-capas.md),
  secciones 4.6 (contexto), 6.1 (capas y módulos) y 9 (puntos de control).
- Plan anterior: [PLAN-2026-089](../completados/2026-12-16-89-combate-en-capas-etapa-5.md),
  en especial «Rediseño del combate abierto: cierre y pendientes», «Pendiente:
  la escolta le tapa el paso a Rima en la escalera» y «Para la etapa 6 y
  después».

## Diagnóstico de la dirección actual

La dirección suma unas 7.300 líneas sin contar pruebas, en 19 archivos:

| Archivos | Líneas |
|---|---|
| `combate.rs` | 2.000 |
| `planes.rs` y `planes/` | 1.950 |
| `postura.rs` y `postura/formacion.rs` | 1.660 |
| `temple.rs`, `lectura.rs` y `seguimiento.rs` | 1.070 |
| `comportamientos.rs` | 630 |

A eso se suma la decisión de los guardias, que está dentro de `vigilancia.rs`.

Funciona, pero tiene seis problemas de diseño. Los arreglos de la etapa 5 (la
carga que iba y venía, la frontera que se conserva, la línea que no se pisa)
fueron parches sobre ellos.

**D1. Adónde va cada uno se decide en cuatro lugares, cada uno con
información distinta.**

1. **El plan** asigna papeles (`coordinar_planes` → `decidir_*`). Algunos
   traen casilla (`Linea(q)`, `Carga { casilla }`) y otros no (`Explorador`,
   `Combatiente`, `Escolta`).
2. **`planificar_movimientos`** (`postura.rs`) reescribe papeles
   (`reacomodar_juntos`, `conducir_carga`) y calcula rutas para algunos de
   ellos, con su propia lista de casillas tomadas.
3. **Cada actor**, en `elegir_con` (`comportamientos.rs`), elige lo que su
   papel no fija y busca su propia ruta (`siguiente`), sin saber qué eligieron
   los demás:
   - el rival más cercano (`comportamiento_combatir`);
   - la frontera (`frontera_exploracion`);
   - su casilla junto al rescatado (`escoltar`).
4. **Las reglas** (`reglas/mover.rs`) resuelven lo que choca: gana el de más
   prioridad y el otro no se mueve. Si dos compañeros quieren cada uno la
   casilla del otro, se cruzan.

Caso real, la escolta de Rima:

1. Ashur y Tamin eligen cada uno su casilla junto a ella, sin saber del otro.
2. Cada uno elige la casilla del otro, y las reglas los cruzan.
3. Al pulso siguiente se repite, y Rima no puede pasar.

**D2. El papel mezcla qué hacer y adónde ir**, y no siempre de la misma
manera (ver D1).

**D3. Nada se sostiene.** En cada pulso se vuelve a elegir todo desde cero.
Donde eso trajo problemas, se agregó memoria suelta:

- la frontera, guardada en `destinos`;
- `en_su_lugar`, para la línea;
- `tomadas`, para las casillas de ataque;
- `acompasar_carga` y `abre_camino`, para la carga.

**D4. La elección del comportamiento es una lista en orden con excepciones
cruzadas.**

- `decidir_combate` prueba seis comportamientos en orden y toma el primero
  que encuentra motivo.
- Cuándo se vuelve a decidir depende de cinco condiciones (`momento`,
  `respuesta_pendiente`, `urgencia`, la orden y la caída).
- Cada comportamiento pregunta por su cuenta por las consignas del jugador
  (`Resistir`, `Cargar`, `PorElJefe`).

Por eso, agregar un comportamiento obliga a revisar todos los demás.

**D5. El estado de la dirección no tiene un lugar propio.**

- Son unos 20 campos sueltos de `Encuentro`: planes, direcciones,
  comportamientos, movimientos, alerta, temple, lectura, caída reciente,
  oportunidad, entre otros.
- Varias decisiones cambian el estado mientras deciden (`&mut self`): la
  traza, el mirador, las consignas. Por eso no se pueden probar ni comparar
  por separado.

**D6. Hay archivos que mezclan capas.**

- `combate.rs` elige, ejecuta, registra fases y desenlaces y arma lo que
  dibuja la app.
- `vigilancia.rs` prepara a los guardias, percibe, propaga ruidos, calcula la
  vigilancia prevista y decide qué hace cada guardia.

## La dirección nueva

### Jerarquía

| Nivel | Qué es | Qué decide | Qué no hace |
|---|---|---|---|
| Bando | Lo que el bando sabe y siente: alerta, temple, lectura del rival, notas de amenaza y memoria de vigilancia | Nada: es información | — |
| Plan | La estrategia del bando para su propósito (Infiltrarse, Asaltar, Salir, Vigilar, Defender…) | Qué maniobra usa, cuándo pasa a otro plan y qué le ofrece al jugador. Las consignas del jugador le cambian el repertorio | No asigna casillas |
| Maniobra | Una acción conjunta con motivo, fases, duración y desenlace: cargar, formar en un paso, escoltar, explorar… | El encargo de cada participante | No calcula rutas ni resuelve choques |
| Encargo | Lo que le toca a cada actor: adónde tiene que llegar (casillas aceptables, con preferencia), qué hace al llegar o si se le presenta (golpear a su blanco, devolver un golpe, recoger, liberar, abrir, salir) y su prioridad | — | — |
| Reparto del bando | Un paso por pulso, para todo el bando | La casilla de cada uno (sin repetir columna), si la conserva, y sus próximos pasos, reservados en el tiempo | No decide qué hacer |
| Ejecución | El encargo y el paso reservado se vuelven el intento del pulso | Solo lo que no afecta a los demás: a cuál de los rivales a mano golpear | No busca rutas |
| Reglas | Como hoy | Resuelven lo que igual choque: son la red de seguridad | — |

### Reglas de diseño

1. **Decidir sin modificar.** El plan, la maniobra y el reparto leen una vista
   de solo lectura del bando (contexto, pizarra, su mente y su estado) y
   devuelven datos. Un solo lugar aplica los cambios y escribe los sucesos y
   la traza. Así, cada decisión se puede probar sola.
2. **Una sola fuente por decisión.** El destino lo fijan la maniobra y el
   reparto; nadie más.
3. **Compromiso explícito.** Toda elección (maniobra, blanco, casilla) se
   mantiene mientras sirva. Se cambia si deja de servir o si aparece una
   claramente mejor, por encima de un margen; nunca por un empate que se dio
   vuelta.
4. **Un archivo por maniobra y por plan**, siempre con las mismas partes:
   cuándo conviene y por qué (el motivo), qué encarga, cómo pasa de fase y
   cómo termina. Agregar una maniobra es escribir un archivo y sumar una línea
   en el repertorio de los planes que la usan.
5. **El estado de la dirección en una estructura propia**, fuera de
   `Encuentro`.
6. **Sin conocimiento indebido.** Cada bando decide con lo que sabe, salvo
   donde ya se aprobó mirar el estado interno del rival.
7. **Determinista.** Los empates se desempatan por identidad y las
   colecciones son ordenadas, como hoy.
8. **Se conserva el vocabulario que leen la app y los registros:** tipos de
   comportamiento y de papel, motivos, desenlaces, traza y sucesos. Así siguen
   andando el comentario del combate y los registros.

### Cómo se elige la maniobra

Cada maniobra del repertorio del plan responde «¿convengo ahora?»: o no, o sí
con su urgencia, su valor y su motivo. Con esas respuestas, el plan:

- **sigue con la vigente** mientras ella diga que sigue: no terminó, le queda
  combustible y su condición vale;
- **la cambia** si terminó o si aparece una más urgente (por ejemplo, un caído
  en peligro interrumpe una carga);
- **elige**, entre las que convienen, la más urgente y, a igual urgencia, la
  de más valor.

Responder a la maniobra del rival (contracargar, cerrarse ante una carga) es
un motivo más, no un caso aparte.

Las consignas del jugador filtran o fuerzan el repertorio dentro del plan,
en vez de que cada maniobra pregunte por ellas. Por ejemplo, Resistir deja
solo cerrarse y pelear, y Cargar fuerza la carga.

### Cómo se reparten lugares y pasos

El reparto del bando corre una vez por pulso y atiende los encargos en orden
de prioridad:

1. **La casilla.**
   - Cada encargo trae sus casillas aceptables, con preferencia:
     - la línea: su lugar;
     - la carga: las casillas de ataque junto a su blanco;
     - la escolta: las casillas junto al próximo paso del protegido, del lado
       del rival;
     - explorar: la frontera.
   - A cada uno se le asigna la de menor costo (llegada más preferencia), sin
     repetir columna. Para decidir si una columna está ocupada, el reparto usa
     la misma función que las reglas, incluido el caso de la escalera.
   - La casilla asignada el pulso anterior se conserva si sigue siendo
     aceptable y si la mejor no la supera por más de un margen.
2. **Los pasos.**
   - Cada uno planifica sus próximos pulsos, en una ventana corta de unos 4,
     en el espacio y el tiempo. Evita las casillas y los cruces que ya
     reservaron los de más prioridad.
   - Quien llegó reserva su casilla. Si su paso está tomado, espera o rodea.
   - Es la búsqueda cooperativa con ventana (WHCA*, D. Silver, 2005), común
     en los juegos de estrategia.
   - Como guía, usa la distancia desde la meta, que se calcula una vez por
     meta sobre el grafo del bando de la pizarra:
     - varias fichas con la misma meta (la salida) comparten el cálculo;
     - como las metas cambian menos que las posiciones, el cálculo se reusa
       de un pulso a otro.
3. **El efecto.** La escolta no se cruza, la línea no se pisa y nadie se para
   en la ruta de otro. La carga llega pareja, porque acompasarla pasa a ser
   reservar la espera.

Los guardias que siguen su rutina entran al reparto de su bando, con su
próximo paso como meta. Hacerse a un lado ante el otro bando (`abrir_paso`)
sigue como hoy.

### Capacidades que se conservan

Cada capacidad se verifica con las pruebas que ya existen. Las expectativas de
las pruebas no se tocan; solo se adapta cómo se arman o qué nombre leen.

| Capacidad | Hoy | En la dirección nueva | Pruebas |
|---|---|---|---|
| Explorar lo desconocido sin perder el rumbo | Explorar | Maniobra Explorar | `planes_locales_exploracion_elige_frontera_mas_cercana`, `planes_locales_comportamiento_estable_y_reanudacion_sin_reinicio` |
| Infiltrarse por el borde de los conos, esperar la oportunidad y, sin paso oculto, ofrecer qué hacer | Infiltrarse, sigilo | Plan Infiltrarse; las rutas sigilosas de la pizarra no cambian | `sin_paso_oculto_esperan_una_vuelta_y_el_jugador_decide`, `con_indisciplinados_esperan_mas_a_que_se_distraigan`, `el_grupo_ve_el_hueco_que_deja_el_distraido`, `mientras_se_infiltran_nadie_entra_en_alerta` |
| Emboscar: mirador, escabullirse, formar línea y cargar | Emboscar | Maniobras Mirador, Acecho y Arrimarse | `emboscada_llega_al_mirador_sin_ser_vista_y_lejos_de_los_guardias`, `escabullirse_sigue_emboscando_y_sin_paso_oculto_van_por_el_jefe`, `formar_linea_y_cargar_desde_el_mirador_por_orden` |
| Asaltar: ir al objetivo, pelear con quien se interponga, resistir; cargar o ir por el jefe por orden; inactividad | Asaltar | Plan Asaltar y repertorio de combate | `inactividad_*` (4), `hacerse_fuertes_es_esperar_en_alerta_sin_explorar`, `descubiertos_eligen_defenderse_ir_por_el_botin_o_retirarse` |
| Rescatar y robar: liberar, tomar el botín y volver a recogerlo si cae el portador | ActuarSobreObjetivo | Maniobra IrAlObjetivo | `rescate_*`, `rescatar_a_un_esclavo_lo_libera_de_su_amo`, `objetos_encuentro_extrae_y_recoge_de_nuevo_si_cae_el_portador`, `el_robo_y_el_rescate_terminan_sin_bloquearse` |
| Salir y retirarse con los caídos a cuestas | Evacuar, Portador | Maniobra Evacuar | `generacion_reproducible_y_retirada_carga_a_los_incapacitados`, `quiebre_los_atacantes_inician_la_retirada` |
| Escoltar lo rescatado o el botín y devolver golpes; rodeados, abrirse paso o seguir | Escoltar | Maniobra Escoltar | `la_escolta_rodea_al_rescatado_devuelve_golpes_y_lo_saca` (hoy falla), `rodeados_*` (3), `liberado_con_la_alarma_se_hacen_fuertes_o_salen_corriendo` |
| Cerrarse en un paso angosto o entre ellos, con el jefe o lo rescatado en el lugar más seguro; la línea gira sin retroceder | Juntos | Maniobra Formar | `combate_eleccion_juntos_con_defensores_en_inferioridad_junto_a_un_paso`, `juntos_cierra_el_paso_con_el_jefe_en_el_lugar_mas_seguro`, `juntos_se_reacomoda_cuando_la_carga_se_compromete` |
| Cargar: reunirse, avanzar en bloque, seguir en columna si no entra y acometer con impulso | Cargar | Maniobra Cargar | `la_carga_se_reune_y_llega_en_bloque`, `la_carga_ante_un_rival_firme_se_forma`, `combate_eleccion_cargar_ante_una_apertura`, `la_carga_no_va_y_viene_por_una_casilla_tapada`, `postura_el_frente_avanza_parejo` |
| Contracargar | Cargar con motivo Contracarga | Igual | `ante_una_carga_en_campo_abierto_contracargan_en_linea_sin_retroceder`, `contracarga_sobre_un_rival_adelantado` |
| Perseguir a quien huye | Perseguir | Maniobra Perseguir | `el_grupo_persigue_a_la_banda_quebrada_sin_formarse`, `la_banda_persigue_al_grupo_que_se_retira` |
| Levantar a un caído en peligro | AlCaido | Maniobra AlCaido | `combate_eleccion_al_caido_*` (2), `planes_locales_auxilio_unico_y_sustitucion_por_incapacidad`, `auxiliar_solo_si_alguien_llega_y_al_elegirlo_siguen` |
| Ir por el jefe | PorElJefe | Maniobra PorElJefe | `combate_eleccion_por_el_jefe_con_apertura_sobre_el_jefe` |
| Pelear trabados | Pelear | Maniobra Pelear | `companeros_rodean_al_aliado_que_ya_combate`, `rodeado_solo_por_lados_opuestos` |
| Huir tras el quiebre | Huir | Maniobra Huida | `quiebre_los_defensores_huyen_y_el_rival_queda_disperso` |
| Rondas, puestos, distracciones, ruidos, sueño; avisar a quien no oye; defender juntos cuando todos saben | Vigilar, Defender | Planes Vigilar y Defender; maniobras Rutina y Avisar. La rutina y la percepción siguen en `vigilancia.rs` | Las pruebas de `vigilancia.rs` y las de gente y guardias de `generacion/pruebas.rs` |
| Temple, quiebre, dispersión, lectura del rival, ofertas al jugador y consignas | `temple.rs`, `lectura.rs`, `planes/` | Se conservan; pasan a la estructura del bando y de los planes | `temple_*` (4), `combate_ciclo_*` (2), las de las oportunidades |

### Qué no cambia

- Las capas 1 a 5: mundo, reglas, contexto, mentes y pizarra.
- La generación y el contenido.
- El temple y la lectura del rival, como cálculos.
- La vigilancia de los guardias (rutina, conos, ruido y alarma) y las rutas
  sigilosas.
- La app, salvo adaptar algunas lecturas.
- El determinismo.

El evaluador táctico (`postura.rs`: llegadas, casillas de ataque, formación,
intercambio) se conserva como herramienta de las maniobras y se mueve con
ellas.

### Cómo queda el código

```
encuentros/direccion/
  mod.rs         Direccion (el estado), la fase «decidir» del pulso, aplicar
  vista.rs       VistaBando: lo que la dirección puede leer
  bando.rs       alerta, temple, lectura y notas del bando
  planes/        un archivo por plan: repertorio, cambios de plan y ofertas
  maniobras/     un archivo por maniobra: explorar, ir_al_objetivo, evacuar,
                 escoltar, mirador, acecho, arrimarse, rutina, avisar,
                 formar, cargar, perseguir, al_caido, por_el_jefe, pelear,
                 huida, combatir
  evaluador/     el evaluador táctico y la formación (hoy en postura/)
  reparto.rs     casillas, compromiso y reservas
  ejecucion.rs   del encargo al intento
  registro.rs    historial, traza y lo que lee la app (etapa de la carga,
                 intención de ataque)
```

El estado se guarda por bando. Eso deja preparada la estructura para varias
facciones, aunque esta etapa no las implementa.

## Alcance

### Incluido

- El diagnóstico medido de las trabas (6.1).
- La dirección nueva completa, que reemplaza a la actual (6.2 a 6.4).
- Los pendientes de los planes que el diagnóstico confirme y que la
  dirección nueva no resuelva por sí sola (6.5): salidas del fuerte,
  defensores ante la alarma, Salir o Retirada atascados.
- El lugar como fortaleza, mínimo y solo si hace falta (6.6).

### No incluido

- La limpieza de lo temporal: capas T y D, `diagnostico.rs`,
  `acierto_lectura`, `igualar_bandos` y la referencia de huellas. Tampoco los
  contratos 12, 13 y 15. Todo eso va a la etapa 7 (ver abajo).
- Empujar o intercambiarse con civiles: es una mecánica nueva.
- Las amenazas no vistas, las pistas para encontrar al objetivo, el director
  dramático y las varias facciones.
- El balance: que el grupo gane más en los lugares grandes.

## Precondiciones

- Etapa 5 cerrada (plan 089 completado, `0dbb1f5`).
- Visto bueno de este documento. Con él, los pasos se implementan sin otra
  consulta, salvo que aparezca una decisión de juego o algo que contradiga lo
  escrito acá.

## Pasos

### 6.1 Diagnóstico (sin cambios de IA)

1. [ ] El registro de combate anota el nivel (z) de cada ficha.
2. [ ] Detectores en el banco, por partida:
       - idas y vueltas: una ficha vuelve a la casilla de dos pulsos antes,
         tres o más veces seguidas;
       - movimiento frustrado: el intento es moverse y no se mueve, tres o
         más pulsos seguidos;
       - plan estancado: un plan sin avance más allá de su plazo, que no
         decide ni ofrece nada;
       - partidas bloqueadas (ya se cuentan).
3. [ ] Línea base: cuántas trabas de cada tipo hay y en qué escenarios, con
       un ejemplo de cada una (semilla y pulso), anotados en este plan.

### 6.2 La estructura nueva, sin cambiar decisiones (huellas idénticas)

4. [ ] Módulo `direccion/`. El estado de la dirección pasa de `Encuentro` a
       `Direccion`, y los archivos se mueven sin cambiar su lógica.
5. [ ] La vista de solo lectura: las decisiones dejan de modificar el estado
       y devuelven lo que antes escribían (traza, mirador, consignas).
6. [ ] Huellas idénticas a la referencia del cierre de la etapa 5.

### 6.3 Maniobras y planes

7. [ ] La forma común de las maniobras (conviene, encarga, fase, desenlace).
       Cada comportamiento de hoy, de combate o genérico, pasa a su archivo.
8. [ ] Elección uniforme de la maniobra en el plan. Las consignas pasan a ser
       filtros del repertorio. Se retiran `decidir_combate` y la lista en
       orden.
9. [ ] Pruebas de capacidad y banco. La conducta puede cambiar poco; cada
       diferencia se mira y se anota.

### 6.4 Encargos, reparto y ejecución

10. [ ] Los papeles pasan a encargos. El papel queda como nombre, para la app
        y los registros.
11. [ ] El reparto del bando: casillas sin repetir columna, compromiso con
        margen y reservas de pasos en el tiempo.
12. [ ] La ejecución única. Se retiran `elegir_con`, `proponer_combate`,
        `planificar_movimientos`, `reacomodar_juntos`, `conducir_carga`,
        `acompasar_carga`, `escoltar` y las búsquedas de ruta por actor.
13. [ ] Detectores en cero (o cada caso explicado), pruebas de capacidad y
        presupuesto de rendimiento.

### 6.5 Pendientes de los planes

14. [ ] Por cada traba confirmada en 6.1 que siga después de 6.4: la causa,
        el arreglo en la estructura nueva y el banco.

### 6.6 El lugar como fortaleza (condicional)

15. [ ] Solo si el banco o la prueba jugable lo piden: la maniobra Formar
        elige dónde cerrarse usando el frente de la amenaza (las puntas de las
        vías, ya calculadas) y los pasos angostos del contexto.

### 6.7 Cierre

16. [ ] Se borra el código viejo que quedó sin uso.
17. [ ] Banco con la referencia regrabada, presupuesto 5 y binarios de
        release y debug.
18. [ ] Prueba jugable del usuario.
19. [ ] Documentos: una sección nueva del diseño sobre la dirección, la
        capa 6 en el contrato 16, la tabla de etapas (la 6 pasa a ser la
        dirección y la 7 la limpieza) y un aviso en el contrato 13.

Se commitea al cerrar cada paso.

## Verificación

- [ ] 6.2: huellas idénticas.
- [ ] Todas las pruebas de la tabla de capacidades pasan, con sus
      expectativas sin cambiar. De las que hoy fallan, la de la escolta tiene
      que pasar; las otras tres (`recorrer_todos_los_medios_sin_desfase`,
      `ciclo2_comandos_locales…` y `diagonales_sin_cortar_esquinas…`) se
      revisan.
- [ ] Detectores: idas y vueltas en cero; los movimientos frustrados de más
      de 3 pulsos, explicados uno por uno; partidas bloqueadas, no más que en
      la referencia.
- [ ] `medicion_pulsos` dentro del presupuesto 5: 10 ms de media y 25 ms de
      máximo, o menos.
- [ ] Prueba jugable: el rescate de Rima (la escalera), una carga, resistir
      en un paso angosto, ir por el jefe y una infiltración.
- [ ] Se cumplieron los controles y la definición de terminado de
      `docs/metodologia-desarrollo.md`.

## Riesgos y decisiones operativas

- **El tamaño** (unas 7.300 líneas). Cada paso deja el juego andando, se
  commitea por sub-paso y el código viejo se borra al final de cada paso.
- **Pruebas que miran detalles internos.** Hay unas 130 referencias a papeles
  y comportamientos en las pruebas de `combate.rs`. Se conserva el vocabulario
  para que el cambio en las pruebas sea mínimo.
- **Conductas que cambian sin querer.** Se controlan con las pruebas de
  capacidad, el banco en cada paso y la prueba jugable.
- **Rendimiento.**
  - Las reservas cubren pocas fichas durante pocos pulsos.
  - Los mapas desde la meta se reusan entre fichas y entre pulsos.
  - Se mide en cada paso.
- **Decisiones de juego que aparezcan** (por ejemplo, quién tiene prioridad de
  paso en una escalera): se le consultan al usuario.

Esta sección no puede crear reglas de juego ni decisiones técnicas. Si durante
la ejecución aparece una, se actualiza y aprueba primero su documento canónico;
el plan solo registra el enlace y el efecto sobre el trabajo.

## Etapa 7: la limpieza (plan aparte, después)

El contrato 16 llamaba «etapa 6» a la limpieza; pasa a ser la 7. Comprende:

- retirar las capas T y D de la vista, `diagnostico.rs`, `acierto_lectura`,
  `igualar_bandos` y la referencia de huellas;
- revisar los derivados que nadie lee (contrato 16, cerca de la línea 850);
- reubicar lo que quede fuera de su capa;
- actualizar los contratos 12, 13 y 15.

Va después de esta etapa porque la 6 todavía usa el banco, el diagnóstico y
las huellas.

## Resultado de la implementación

> Completar antes de mover a `completados/`.

- Fecha de finalización:
- Resultado:
- Verificaciones ejecutadas:
- Desviaciones respecto del plan:
- Trabajo posterior: plan de la etapa 7 (limpieza).

## Anexo: propuesta 1, arreglar la dirección actual (descartada, 2026-12-17)

Se descartó porque proponía arreglar la estructura actual (generalizar
`repartir_casillas` dentro de ella) en vez de reemplazarla. El usuario aclaró
que lo que se conserva son los resultados, no los algoritmos, y que la
coordinación del grupo tiene que salir del plan.

### Resultado buscado

La capa de dirección (planes, comportamientos y papeles) deja de producir
trabas: nadie se queda yendo y viniendo, nadie le tapa el paso a un
compañero, ningún plan queda estancado sin decidir, y el combate sigue
dentro del presupuesto de rendimiento de la etapa 5.

No se busca que el grupo gane más. Lo que importa son las trabas de la IA
(quedarse atascado en un pensamiento) y el rendimiento. Que un grupo chico
fracase ante un lugar lleno de guardias es natural (memoria del usuario,
2026-12-17).

### Referencias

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

### Decisión previa: separar la dirección de la limpieza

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

### Diagnóstico: qué falla hoy en la dirección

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

### Alcance

#### Incluido

- **Diagnóstico medido de las trabas** en el banco, antes de proponer
  arreglos (paso 6.1).
- **El reparto de lugares por bando** (paso 6.2): el arreglo de fondo.
- **Los pendientes de los planes** que el diagnóstico confirme como trabas
  (paso 6.3).
- **El lugar como fortaleza, mínimo, con su consumidor**: formar el frente
  en un paso angosto (paso 6.4), solo si el diagnóstico o la prueba jugable
  muestran que la defensa queda mal parada sin él.

#### No incluido

- La limpieza (retirar las capas T y D, `diagnostico.rs`, `acierto_lectura`,
  `igualar_bandos`, las huellas; reubicar módulos; contratos 12, 13 y 15):
  etapa 7.
- Empujar o intercambiarse con civiles: mecánica nueva, después del
  refactor (plan 089, «Para la etapa 6 y después»).
- Amenazas no vistas en la lectura (una alarma sin saber quién la oyó,
  refuerzos nunca vistos): es capacidad nueva, no una traba.
- Pistas para encontrar al objetivo, el director dramático, y que el grupo
  gane más en los lugares grandes.

### Precondiciones

- Etapa 5 cerrada (plan 089 completado, `0dbb1f5`).
- Visto bueno de este documento y de la separación en etapas 6 y 7.

### Pasos

#### 6.1 Diagnóstico (sin cambios de IA)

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

#### 6.2 El reparto de lugares por bando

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

#### 6.3 Pendientes de los planes

7. [ ] Para cada traba confirmada en 6.1 que el reparto no resuelva: causa
       medida, propuesta en este plan, visto bueno, implementación y banco.

#### 6.4 El lugar como fortaleza, mínimo (condicional)

8. [ ] Solo si 6.1 o la prueba jugable lo piden: proponer cómo la defensa
       usa el frente de la amenaza (las puntas de las vías, ya calculadas) y
       los pasos angostos del contexto (`contexto.pasos`) para formar donde
       entra el ataque. Sin estructuras nuevas si no hacen falta.

#### 6.5 Cierre

9. [ ] Banco: sin idas y vueltas ni movimientos frustrados prolongados; las
       partidas bloqueadas no aumentan. Regrabar la referencia con visto
       bueno.
10. [ ] Presupuesto 5 (≤ 10 ms de media, ≤ 25 ms de máximo) con
        `medicion_pulsos`.
11. [ ] Prueba jugable del usuario (si se puede, la del rescate de Rima).
12. [ ] Actualizar el diseño y el contrato 16 con lo que cambió.

### Verificación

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

### Riesgos y decisiones operativas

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

