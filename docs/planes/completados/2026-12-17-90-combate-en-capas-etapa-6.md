# Plan: combate en capas, etapa 6 — la dirección nueva

| Campo | Valor |
|---|---|
| ID | PLAN-2026-090 |
| Estado | Completado (2026-12-20) |
| Creado | 2026-12-17 |
| Actualizado | 2026-12-20 |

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
  donde sirven: en los pasos que reordenan el código sin cambiar decisiones
  (6.2).
- El balance no se juzga: que el grupo gane o pierda en los escenarios
  llenos de guardias no importa. Importan las trabas de la IA y el
  rendimiento (memoria del usuario, 2026-12-17).

## Referencias

- Diseño: [combate en capas](../../diseno/combate-refactor-en-capas.md),
  secciones 4 (la capa 6, dirección), 11 (etapas) y 16 (lo que cambió en la
  etapa 5).
- Contrato: [16](../../tecnica/acciones/16-combate-refactor-en-capas.md),
  secciones 3 (capas y módulos: 3.1 dependencias, 3.2 árbol de módulos), 4.4
  (la pizarra), 4.6 (el contexto), 8 (pruebas y aceptación) y 9 (puntos de
  control).
- Plan anterior: [PLAN-2026-089](../completados/2026-12-16-89-combate-en-capas-etapa-5.md),
  en especial «Cómo se compara» (las tolerancias del banco), «Rediseño del
  combate abierto: cierre y pendientes», «Pendiente: la escolta le tapa el
  paso a Rima en la escalera» y «Para la etapa 6 y después».

## Diagnóstico de la dirección actual

La dirección suma unas 7.300 líneas sin contar pruebas, en 19 archivos:

| Archivos | Líneas |
|---|---|
| `combate.rs` | 2.013 (3.665 con pruebas) |
| `planes.rs` y `planes/` | 1.950 |
| `postura.rs` y `postura/formacion.rs` | 1.660 |
| `temple.rs`, `lectura.rs` y `seguimiento.rs` | 1.075 |
| `comportamientos.rs` | 634 |

A eso se suma la decisión de los guardias, que está dentro de `vigilancia.rs`.
Cada archivo se cuenta hasta su primer `#[cfg(test)]`:

```
cd crates/desert-tiger-core/src/encuentros
for f in combate.rs comportamientos.rs planes.rs planes/*.rs postura.rs \
  postura/formacion.rs temple.rs lectura.rs seguimiento.rs; do
  awk '/^#\[cfg\(test\)\]/{exit} {n++} END{print FILENAME, n}' "$f"; done
```

Funciona, pero tiene seis problemas de diseño. Los arreglos de la etapa 5 (la
carga que iba y venía, la frontera que se conserva, la línea que no se pisa)
fueron parches sobre ellos.

**D1. Adónde va cada uno se decide en cuatro lugares, cada uno con
información distinta.**

1. **El plan** asigna papeles (`coordinar_planes`, `planes.rs:150`, que llama
   a `decidir_*`). Algunos traen casilla (`Linea(q)`, `Carga { casilla }`) y
   otros no (`Explorador`, `Combatiente`, `Escolta`).
2. **`planificar_movimientos`** (`postura.rs:978`) reescribe papeles
   (`reacomodar_juntos`, `conducir_carga`) y calcula rutas para algunos de
   ellos, con su propia lista de casillas tomadas.
3. **Cada actor**, en `elegir_con` (`comportamientos.rs:226`), elige lo que su
   papel no fija y busca su propia ruta (`siguiente`), sin saber qué eligieron
   los demás:
   - el rival más cercano (`comportamiento_combatir`);
   - la frontera (`frontera_exploracion`);
   - su casilla junto al rescatado (`escoltar`).
4. **Las reglas** (`reglas/mover.rs`) resuelven lo que choca: gana el de más
   prioridad y el otro no se mueve. Si dos compañeros quieren cada uno la
   casilla del otro, se cruzan. La decisión nunca se entera de que tapó a
   alguien.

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

- `decidir_combate` (`combate.rs:281`) prueba seis comportamientos en orden y
  toma el primero que encuentra motivo.
- Cuándo se vuelve a decidir depende de cinco condiciones (`momento`,
  `respuesta_pendiente`, `urgencia`, la orden y la caída).
- El orden de la lista y la función `urgencia` no coinciden: la lista prueba
  Pelear antes que Juntos y Cargar, pero `urgencia` le da a Pelear la menor
  prioridad.
- Cada comportamiento pregunta por su cuenta por las consignas del jugador:
  `self.consigna(...)` aparece 12 veces dentro de `combate.rs`.

Por eso, agregar un comportamiento obliga a revisar todos los demás.

**D5. El estado de la dirección no tiene un lugar propio.**

- Son unos 20 campos sueltos de `Encuentro`: planes, direcciones,
  comportamientos, movimientos, alerta, temple, lectura, caída reciente,
  oportunidad, entre otros.
- Varias decisiones cambian el estado mientras deciden (`&mut self`): la
  traza, el mirador, las consignas. Por eso no se pueden probar ni comparar
  por separado.
- Lo que ya terminó no se descarta. Los comportamientos terminados quedan en
  `comportamientos` y el historial (`historial_direccion`) solo crece. Las dos
  cosas se copian enteras en cada avance, junto con el resto del encuentro
  (`avanzar`, `mod.rs:1375`).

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
| Maniobra | Una acción conjunta: cargar, formar en un paso, escoltar, explorar… | El encargo de cada participante | No calcula rutas ni resuelve choques |
| Encargo | Lo que le toca a cada actor: adónde tiene que llegar (casillas aceptables, con preferencia), qué hace al llegar o si se le presenta (golpear, devolver un golpe, recoger, liberar, abrir, salir) y su clase de prioridad | — | — |
| Reparto del bando | Un paso por pulso, para todo el bando | La casilla de cada uno (sin repetir lugar), si la conserva, y sus próximos pasos reservados | No decide qué hacer |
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
4. **Un archivo por maniobra y por plan**, siempre con la misma forma (ver
   «La forma de las maniobras»).
5. **El estado de la dirección se agrupa en una estructura propia**,
   `Direccion`, que es un campo de `Encuentro` (ver «Dónde vive el estado»).
6. **Lo terminado no se copia en cada pulso.** Las maniobras terminadas y el
   historial salen del estado que se copia al avanzar: se acotan o se
   comparten.
7. **Sin conocimiento indebido.** Cada bando decide con lo que sabe, salvo
   donde ya se aprobó mirar el estado interno del rival.
8. **Determinista.** Los empates se desempatan por identidad y las
   colecciones son ordenadas, como hoy.
9. **Se conserva el vocabulario que leen la app y los registros:** tipos de
   comportamiento y de papel, motivos, desenlaces, traza y sucesos. Así siguen
   andando los momentos que ve el jugador, los registros y las pruebas.

### Dónde vive el estado

`avanzar` (`mod.rs:1375`) hace una copia del encuentro, resuelve el pulso
sobre ella y, si el presupuesto de dirección se agota, descarta la copia. Esa
transacción no cambia: `Direccion` es **un campo de `Encuentro`**, así que se
copia y se descarta con él, y `resolver` no cambia de forma.

| Parte | Qué guarda | De dónde sale |
|---|---|---|
| `Direccion::bandos[b]` | Alerta, temple, lectura del rival, notas de amenaza, memoria de vigilancia y su respaldo, caída reciente | Los campos `alerta`, `temple`, `lectura`, `notas_amenaza`, `memoria_vigilancia`, `respaldo_vigilancia` y `caida_reciente` |
| `Direccion::planes` | Los planes, con sus consignas, su avance, lo respondido y la maniobra vigente de cada uno (también la de un plan suspendido, para reanudarlo sin reiniciar) | `planes`, `comportamientos` (las vigentes) y `direcciones` |
| `Direccion::reparto[b]` | La casilla asignada a cada actor y sus pasos reservados, para sostenerlos al pulso siguiente | Nuevo. Reemplaza a `movimientos` y a los `destinos` de cada comportamiento |
| `Direccion::decision` | La oportunidad pendiente, la evacuación por decidir y el contador de transiciones | `oportunidad`, `decision_evacuacion` y `transiciones_direccion` |
| `Direccion::registro` | El historial y las maniobras terminadas | `historial_direccion` y `comportamientos` (las terminadas). Se acota o se comparte (regla 6) |

Lo que no es dirección no se mueve: las puertas en curso
(`interacciones_puerta`), las fichas, el mundo y la pizarra.

**Los productos de la etapa 5** siguen calculándose donde y cuando hoy. Lo
único que cambia es dónde se guarda su estado:

| Producto | Lo calcula | Fase del pulso | Se guarda en | Lo leen |
|---|---|---|---|---|
| Lectura del rival (`lectura.rs`) | `registrar_observaciones` | Percepción | El bando | Planes (Asaltar: avance, resistir), maniobras |
| Notas de amenaza (`amenaza.rs`) | `anotar_amenaza` | Conclusión | El bando | El campo de salida |
| Campo de salida (`amenaza.rs`) | `campo_salida` | A pedido | La pizarra (`campos_salida`, por versión de las notas) | Huida |
| Mapa de peligro y sus puntas (`peligro.rs`, `frente()`) | `MapaPeligro::calcular` | A pedido | Un cálculo por bando y pulso | Formar, Cargar, AlCaido, Escoltar, Huida |
| Memoria de vigilancia (`memoria_vigilancia.rs`) | `prever_vigilancia` | Planes | El bando (el grupo) | Las rutas sigilosas de la pizarra; Infiltrarse (sin paso oculto) |
| Evaluador táctico (`postura.rs`) | `Evaluador::nuevo`, con su esqueleto en la pizarra | A pedido | La pizarra (el esqueleto, por grafo) | Las maniobras de combate y el reparto (llegadas) |

### La forma de las maniobras

Toda maniobra tiene dos partes obligatorias y dos opcionales:

| Parte | Obligatoria | Qué es |
|---|---|---|
| `conviene` | Sí | Si conviene ahora: no, o sí con su urgencia, su valor y su motivo |
| `encargar` | Sí | Los encargos de sus participantes, a partir de su propio estado (lo que eligió y sostiene) |
| `seguir` y `desenlace` | No | Si sigue y cómo terminó. Sin ellas, la maniobra sigue hasta que el plan la cambie |
| `fase` | No | Tensión y choque, para las de combate |

Los tres casos que menos encajan:

- **Rutina** (guardias que no saben del grupo).
  - La rutina sigue en `vigilancia.rs` como hoy: la ronda, las pausas, las
    distracciones y el ruido avanzan en la percepción. Es la vida propia de
    cada guardia, no una decisión del bando.
  - La maniobra solo convierte el próximo paso de cada uno en su encargo, con
    la prioridad más baja.
  - No tiene desenlace: termina cuando el plan Vigilar le saca a ese guardia
    (porque se enteró).
- **Explorar.**
  - Encarga a cada uno las casillas de la frontera; la que ya tenía asignada
    la sostiene el reparto, como sostiene cualquier otra. Eso reemplaza la
    memoria suelta de `destinos`.
  - Al suspenderse el plan, la maniobra queda guardada con él y se reanuda
    con lo que había elegido (prueba
    `planes_locales_comportamiento_estable_y_reanudacion_sin_reinicio`).
  - No tiene desenlace: termina cuando el objetivo es conocido.
- **Pelear.**
  - Quien está trabado tiene como encargo quedarse donde está, golpeando. A
    cuál de los rivales a mano golpea lo decide la ejecución, con el criterio
    de hoy (`golpe_de_pelea`: el más herido; entre iguales, el que tiene más
    de los nuestros encima y menos de los suyos al lado). Se decide al último
    momento porque solo depende de las posiciones del pulso y no afecta
    adónde va nadie.
  - Quien está libre recibe las casillas de ataque, cada una con su costo
    (`casilla_de_pelea`: la llegada, más los rivales de más que la tienen
    encima, menos las ventajas). El reparto evita que dos elijan la misma.
  - El desenlace es el de hoy: termina cuando nadie está trabado ni a un paso.

**Escoltar**, el caso que motivó todo, queda así: el protegido recibe como
encargo ir a la salida, con la prioridad más alta entre los que se mueven. Cada escolta recibe las
casillas junto al próximo paso del protegido, del lado del rival, y
«devolver el golpe si me golpearon» como reacción.

### Cómo se elige la maniobra

Cada maniobra del repertorio del plan responde `conviene`. Con esas
respuestas, el plan:

- **sigue con la vigente** mientras ella diga que sigue;
- **la cambia** si terminó o si aparece una más urgente (por ejemplo, un caído
  en peligro interrumpe una carga);
- **elige**, entre las que convienen, la más urgente y, a igual urgencia, la
  de más valor.

La urgencia copia el orden en que hoy se prueban:

1. Escoltar y AlCaido;
2. PorElJefe;
3. Perseguir;
4. Pelear;
5. Juntos;
6. Cargar.

Así, la misma situación da la misma maniobra y el mismo momento que hoy. La
contradicción que hoy tiene Pelear (D4) se resuelve a favor del orden de la
lista, que es lo que de hecho decide.

Responder a la maniobra del rival (contracargar, cerrarse ante una carga) es
un motivo más, no un caso aparte.

### Las consignas

Las consignas del jugador son de tres clases. En vez de que cada maniobra
pregunte por ellas, actúan sobre el plan:

| Consigna | La da | Qué hace hoy | Deja de regir | En la dirección nueva |
|---|---|---|---|---|
| Resistir | Descubiertos → Defenderse; Liberado → Defenderse | Combatiente en guardia (no explora ni va al objetivo); Juntos aunque sean más y aunque nadie cargue; prohíbe Cargar y PorElJefe | Al quebrarse el rival (`combate.rs:312`); 6 pulsos sin que nadie venga (`asaltar.rs`); al responder la inactividad | **Repertorio**: AlCaido, Pelear y Formar (sin pedir inferioridad); el resto, en guardia en el lugar. Se cumple igual que hoy |
| Cargar | Inactividad → Cargar; Rodeados → Abrirse paso; al terminar de arrimarse | Carga con motivo Orden si alguien llega al contacto en 8 pulsos; prohíbe PorElJefe y Juntos | Al lanzarse la carga o al quedar en contacto sin cargar | **Repertorio forzado**: Cargar (Orden), con la urgencia de una orden. Mismo fin |
| PorElJefe | Por el objetivo, en una misión de matar; Escabullirse con la alarma | PorElJefe con motivo Orden; los trabados se sueltan; prohíbe Juntos | Al lanzarse o al quedar en contacto | **Repertorio forzado**: PorElJefe (Orden). Mismo fin |
| AlObjetivo | Por el objetivo, en un robo o un rescate | Asaltar sin repertorio de combate: van por lo suyo y pelean solo con quien queda pegado | Muere con el plan | **Repertorio**: solo IrAlObjetivo (golpear en contacto es una reacción del encargo) |
| Escabullirse | En posición → Escabullirse | Emboscar usa el acecho; con la alarma pasa a Asaltar con PorElJefe | Muere con el plan | **Repertorio**: solo Acecho. El cambio con la alarma sigue en el plan |
| Arrimarse | En posición → Cargar; Sin paso oculto → Cargar | La línea se arrima sin ser vista y, al llegar, pasa a Asaltar con Cargar | Muere con el plan | **Repertorio**: solo Arrimarse. El cambio sigue en el plan |
| AbrirsePaso | Liberado → Defenderse; Rodeados → Abrirse paso | Asaltar no pasa a Salir mientras alguien les cierre el camino | Muere con el plan | **Condición de cambio de plan**, como hoy; no toca el repertorio |
| ALaCarrera | Sin paso oculto → Seguir saliendo | El plan deja de ser sigiloso | Muere con el plan | **Forma de moverse**: el reparto usa rutas físicas en vez de sigilosas |

### Las decisiones del jugador

Son decisiones de juego visibles y no cambian. Las ofrecen los mismos planes,
con las mismas opciones y los mismos efectos (`planes/oportunidades.rs`). Si
el jugador no puede decidir (su personaje está caído), se toma la opción que
deja seguir al plan (`Oportunidad::por_defecto`).

| Situación | La ofrece | Opciones | Efecto |
|---|---|---|---|
| Descubiertos | Infiltrarse y Emboscar, con la alarma | Defenderse, Por el objetivo, Retirarse | Asaltar con Resistir; Asaltar con PorElJefe o AlObjetivo; Retirada |
| En posición | Emboscar, en el mirador | Escabullirse, Cargar | Emboscar con Escabullirse; Emboscar con Arrimarse |
| Sin paso oculto | Infiltrarse y Emboscar (y Salir en silencio, con sus propias opciones) | Cargar, Por el objetivo, Retirarse (al salir: Seguir saliendo, Esperar) | Arrimarse; Asaltar con PorElJefe o AlObjetivo; Retirada (A la carrera; esperar otra vuelta) |
| Liberado | Salir, con la alarma | Defenderse, Seguir saliendo | Asaltar con Resistir y AbrirsePaso; seguir |
| Rodeados | Salir | Abrirse paso, Seguir saliendo | Asaltar con AbrirsePaso y Cargar; seguir |
| Inactividad | Asaltar | Cargar, Retirarse, Esperar (una sola vez) | Cargar; Retirada; nuevo plazo |
| Sin avance | Cualquiera (bloqueo general) | Reintentar, Retirarse | Reabrir; Retirada |
| Evacuación incompleta | Cualquiera, al salir | Auxiliar (si alguien llega), Abandonar | Volver por los caídos; irse |

### El reparto

**Prioridad.** El reparto atiende a los actores por clase, de mayor a menor
prioridad:

1. **Quietos a propósito.** Quien su encargo deja en el lugar: el trabado, la
   línea ya formada o quien espera. No se planifican: su casilla queda
   reservada para todos los pulsos de la ventana.
2. **Lo que hay que sacar.** El protegido (el rescatado o quien lleva el
   botín) y quien lleva a un caído.
3. **Quien acomete:** la carga, el asalto al jefe, la persecución.
4. **La línea que se forma y los que cubren.**
5. **La escolta.**
6. **Quien va a buscar algo:** explorar, ir al objetivo, ir al mirador,
   avisar.
7. **La rutina.**

Dentro de una clase va primero quien tiene menos casillas aceptables, y
después se desempata por identidad. Es una propuesta de partida: se ajusta
jugando.

**La casilla.**

- Cada encargo trae sus casillas aceptables, con preferencia. Por ejemplo:
  - la línea: su lugar;
  - la carga: las casillas de ataque junto a su blanco;
  - la escolta: las casillas junto al próximo paso del protegido, del lado del
    rival;
  - explorar: la frontera.
- A cada uno se le asigna la de menor costo (la llegada, que ya da la
  pizarra, más la preferencia), sin repetir lugar.
- Para saber si un lugar está ocupado, el reparto usa la misma función que
  las reglas. Hoy las reglas comparan la posición completa, nivel incluido.
  Si el caso de la escalera muestra que una ficha también tapa la misma
  columna en otro nivel, la función cambia para los dos. Se confirma en 6.1,
  con la z en el registro.
- La casilla del pulso anterior se conserva si sigue siendo aceptable y si la
  mejor no la supera por más de un margen. El margen sale de los datos de 6.1.

**Los pasos.**

- Cada uno reserva sus próximos `V` pasos en el espacio y el tiempo. Evita
  las casillas y los cruces que ya reservaron los de más prioridad.
- **Se empieza con `V = 1`**, que es la alternativa sencilla de la propuesta
  1: destinos distintos, no meterse en el próximo paso de alguien de más
  prioridad y no cruzarse con un compañero.
- `V` sube solo si después de 6.4b los detectores muestran trabas que un paso
  no resuelve: colas en un pasillo o grupos que se cruzan de frente. Con `V`
  mayor, es la búsqueda cooperativa con ventana (WHCA*, D. Silver, 2005).
  Como guía usa la distancia desde la meta, calculada sobre el grafo del
  bando de la pizarra.

**Sin casilla o sin camino.** Nunca se resuelve en silencio:

- si ninguna casilla aceptable está libre, el actor recibe la libre más
  cercana desde la que se llega a una aceptable, y su encargo queda «en
  espera»;
- si no hay camino, se queda en el lugar y su encargo queda «sin ruta».

En los dos casos la maniobra y el plan lo saben y lo usan: lo cuentan como
falta de avance, y de ahí salen el cambio de maniobra o la decisión que se le
ofrece al jugador. Es lo contrario de hoy, donde el que no puede moverse lo
descubre recién en las reglas.

**Costo.**

- Los de la rutina (en el palacio, la mayoría de las fichas) solo reservan su
  próximo paso: es un costo fijo por ficha.
- Los que se planifican son los del grupo (unos 6) y los defensores en
  combate.
- La guía desde la meta es un cálculo acotado por meta distinta.
  - En una carga o una persecución la meta se mueve en cada pulso, así que
    ahí cuesta como hoy, donde cada actor que se mueve recalcula sus rutas
    en cada pulso.
  - Con metas quietas (la salida, la línea, la frontera) se reusa entre
    pulsos y entre fichas.
- Presupuesto del reparto: **2 ms de media o menos** en los escenarios
  pesados, medido con su propia marca de perfil, `reparto`. El pulso entero,
  como se dice en Verificación.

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

### Los momentos que ve el jugador

Las pausas con texto salen de los sucesos de la dirección: el inicio de una
maniobra con su motivo, la acometida, la alerta, el desenlace, la duda y el
quiebre. Como el vocabulario se conserva (regla 9), ninguno desaparece y
ninguno nuevo aparece solo: un momento nuevo necesita su texto en la app.

Lo que sí puede cambiar es cuántas veces aparecen:

- habrá menos inicios repetidos de la misma maniobra;
- habrá menos desenlaces por trabarse entre compañeros («la carga pierde el
  empuje», «queda solo», «llegan tarde»).

Se cuentan en el banco (6.1) para verlo en números.

### Qué no cambia

- Las capas 1 a 5: mundo, reglas, contexto, mentes y pizarra.
- La generación y el contenido.
- El temple y la lectura del rival, como cálculos.
- La vigilancia de los guardias (rutina, conos, ruido y alarma) y las rutas
  sigilosas.
- La app, salvo adaptar algunas lecturas.
- El determinismo y la transacción de `avanzar`.

### Cómo queda el código

```
encuentros/direccion/
  mod.rs         Direccion (el estado), la fase «decidir» del pulso, aplicar
  vista.rs       VistaBando: lo que la dirección puede leer
  bando.rs       alerta, temple, lectura y notas del bando
  planes/        un archivo por plan: repertorio, consignas, cambios de plan
                 y ofertas
  maniobras/     un archivo por maniobra: explorar, ir_al_objetivo, evacuar,
                 escoltar, mirador, acecho, arrimarse, rutina, avisar,
                 formar, cargar, perseguir, al_caido, por_el_jefe, pelear,
                 huida, combatir
  evaluador/     el evaluador táctico y la formación (hoy en postura/)
  reparto.rs     casillas, compromiso y reservas
  ejecucion.rs   del encargo al intento
  registro.rs    historial acotado, traza y lo que lee la app (etapa de la
                 carga, intención de ataque)
```

El estado se guarda por bando. Eso deja preparada la estructura para varias
facciones, aunque esta etapa no las implementa.

## Alcance

### Incluido

- El diagnóstico medido de las trabas, los momentos y el rendimiento (6.1).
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
- Las reacciones como decisión, los ataques de oportunidad según la
  dirección y empujar para zafarse: después del refactor (ver «Después del
  refactor: reacciones, oportunidad y empujar»).
- Las amenazas no vistas, las pistas para encontrar al objetivo, el director
  dramático y las varias facciones.
- El balance: que el grupo gane más en los lugares grandes.

## Precondiciones

- Etapa 5 cerrada (plan 089 completado, `0dbb1f5`).
- Visto bueno de este documento.
- **Puerta antes de 6.3:** con los datos de 6.1 se anotan en este plan el
  margen del compromiso, los umbrales de los detectores y las tolerancias.
  Se le muestran al usuario, y se sigue con su visto bueno.

## Pasos

### 6.0 Documentos

1. [x] Con el visto bueno, antes de cualquier código: la tabla de etapas del
       diseño (sección 11) y del contrato 16 (sección 9) pasan a decir que la
       etapa 6 es la dirección y la 7 la limpieza.

### 6.1 Diagnóstico (sin cambios de IA)

2. [x] El registro de combate anota el nivel (z) de cada ficha.
3. [x] Detectores en el banco, por partida. Solo cuentan los actores de un
       plan del grupo o en combate; la rutina de los guardias no cuenta.
       - **Idas y vueltas:** la ficha vuelve a la casilla de dos pulsos
         antes (z incluida) varias veces seguidas.
       - **Tapado:** el intento es moverse y no se mueve porque la casilla
         está ocupada. Se separa «por un compañero» de «por un rival». No
         cuenta el que frenó un golpe o una reacción, ni el que esperaba a
         propósito (su intento es esperar).
       - **Plan estancado:** sin avance más allá de su plazo, y no decide ni
         ofrece nada.
       - **Partidas bloqueadas** (ya se cuentan).
4. [x] Conteo de momentos por tipo: inicios por maniobra y motivo,
       acometidas, desenlaces y decisiones ofrecidas.
5. [x] Línea base, anotada en este plan:
       - la distribución de cada detector (cuántas rachas de 1, 2, 3… pulsos),
         con un ejemplo de cada traba (semilla y pulso);
       - el conteo de momentos;
       - `medicion_pulsos` por escenario.
6. [x] Puerta: umbrales, margen y tolerancias a partir de la distribución
       (ver Precondiciones).

### 6.2 La estructura nueva, sin cambiar decisiones

Cada sub-paso termina con huellas idénticas a la referencia del cierre de la
etapa 5, con `medicion_pulsos` y con un commit.

7. [x] 6.2a: los archivos se mueven a `direccion/` sin cambiar firmas ni
       lógica.
8. [x] 6.2b: el estado se agrupa en `Direccion`, campo de `Encuentro`, según
       la tabla de «Dónde vive el estado».
       Hecho: los 18 campos de la tabla pasan a `Direccion`
       (`direccion/mod.rs`). Por ahora la estructura es plana; las partes
       por bando, plan, reparto, decisión y registro se arman en 6.3, cuando
       cada una tenga su lógica. La app lee con `planes()`, `oportunidad()` y
       `decision_evacuacion()`; las pruebas de la app arman planes con
       `planes_mut()`. Huellas idénticas; rendimiento igual o mejor que la
       línea base.
9. [x] 6.2c: la vista de solo lectura. Las decisiones dejan de modificar el
       estado y devuelven lo que antes escribían (traza, mirador, consignas).
       Hecho: las `decidir_*` toman `&self` (la vista de solo lectura es por
       ahora el préstamo inmutable; `VistaBando` como tipo se arma en 6.3) y
       la `Decision` lleva `efectos` (traza, consigna cumplida, respuesta,
       interrupción, puesto), que `coordinar_planes` aplica en orden. Lo que
       el pulso consume antes de decidir (caída reciente, Resistir cumplido)
       queda en `preparar_combate`. Huellas idénticas; rendimiento dentro del
       ruido de la línea base (medias ±0,4 ms, máximos sin subas).

### 6.3 Maniobras y planes

10. [x] La forma común de las maniobras. Cada comportamiento de hoy, de
        combate o genérico, pasa a su archivo. Por ahora siguen produciendo
        papeles para la ejecución de hoy.
        Hecho: `direccion/maniobras/` (módulo hijo de `combate`) con un
        archivo por maniobra de combate: al_caido, por_el_jefe, perseguir,
        pelear, juntos, cargar y escoltar. Los `imaginar_*` pasan a
        `conviene_*`, y la tabla `REPERTORIO` (tipo y `conviene`) reemplaza
        la lista armada dentro de `decidir_combate`. Las genéricas (explorar,
        recuperar, acecho, mirador, arrimarse, rutina) hoy son ejecución por
        ficha, no elección: pasan a su archivo en 6.4, al volverse encargos.
        Huellas idénticas.
11. [x] La elección uniforme en el plan, con la urgencia en el orden de hoy, y
        las consignas según su tabla. Se retiran `decidir_combate` y la lista
        en orden.
        Hecho: cada maniobra de `REPERTORIO` lleva su urgencia (D4 resuelta:
        Pelear antes que Juntos y Cargar) y la función `urgencia` aparte se
        retira. `repertorio(plan)` aplica las consignas: Cargar y PorElJefe
        fuerzan su maniobra con urgencia de orden; Resistir deja AlCaido,
        Pelear y Juntos. Las maniobras ya no preguntan por consignas para
        excluirse (solo las leen del plan como parámetro: Resistir en Juntos,
        la orden en Cargar y PorElJefe). `elegir_maniobra` es la elección
        uniforme. `decidir_combate` queda solo como el momento de decidir
        (vigente, respuesta, caída) hasta que 6.4 lo absorba en el plan.
        Banco: diferencias dentro de la tolerancia de 2 semillas; huellas
        idénticas (sus escenarios no pasan por los casos cambiados).
12. [x] Las maniobras terminadas y el historial salen del estado que se copia
        (regla 6).
        Hecho: `direccion/registro.rs` con `Lista`, una lista compartida que
        solo crece al final (copiarla cuesta una referencia). El historial y
        las maniobras terminadas (`terminadas`, archivadas al cierre de
        `registrar_direccion`) viven ahí; `comportamiento(id)` busca también
        en las terminadas y `sucesos_direccion()` devuelve una copia en orden.
        Huellas idénticas; rendimiento mejor que la línea base en todos los
        escenarios (por ejemplo, barrio ordenado sin agua 4,8 → 4,5 ms;
        fuerte en descampado 9,0 → 8,6 ms).
13. [x] Pruebas de capacidad, banco y conteo de momentos, contra las
        tolerancias. Banco tras el ítem 11 dentro de la tolerancia de 2
        semillas; el 12 no cambia comportamiento (huellas idénticas). Las
        trabas siguen en el nivel de la línea base: se juzgan al cerrar 6.4.

### 6.4 Encargos, reparto y ejecución, por partes

Cada bando usa una maniobra por plan y por pulso. Por eso se puede pasar de
una maniobra por vez: si la maniobra vigente del bando ya pasó, todo el bando
usa encargos y reparto; si no, sigue por el camino viejo. Si en un pulso
conviven las dos en un bando, los del camino viejo entran al reparto como
quietos.

14. [x] 6.4a: los encargos, el reparto (`V = 1`) y la ejecución única, con
        Escoltar y Evacuar (el caso de Rima). Detectores y pruebas.
        Hecho (2026-12-19), en `direccion/reparto.rs`:
        - `Encargo`: una acción en el lugar o «ir a» casillas con preferencia
          (se elige por preferencia y después por llegada). Clases: quieto,
          sacar, escolta, buscar.
        - `repartir`: atiende por clase; nadie toma un paso reservado por
          otro de más prioridad ni se cruza con él. La escolta usa el paso
          ya reservado del protegido. En espera y sin ruta quedan en
          `Direccion::reparto` (todavía no los lee ninguna maniobra: 6.4b).
        - En el pulso, el camino viejo decide primero y el reparto reserva
          el paso real de esos compañeros (no su lugar «como quietos»).
        - Ajustes al construirlo, medidos en el palacio: quien se queda no
          tapa (las reglas permiten intercambiarse); la meta tomada es solo
          el lugar de quien llegó y se queda, y la salida se comparte. El
          movimiento táctico planificado se adelanta a la evacuación, como
          en el camino viejo, hasta que 6.4b lo retire.
        - Maniobra Escoltar: devolver el golpe es una reacción de quien
          escolta, cualquiera sea su papel (`Direccion::por_devolver`); el
          escolta más cercano al protegido no se suelta para cargar a otro;
          con el protegido retenido en la salida por caídos que nadie lleva
          se ofrece la evacuación incompleta; si el jugador elige auxiliar,
          la escolta termina hasta que no queden caídos. Lo que el grupo vino
          a buscar no se elige como portador ni cuenta para el auxilio.
        - Pendiente señalado por el usuario: devolver el golpe tiene que
          poder hacerlo cualquiera que combate, no solo la escolta (6.4b);
          revisar golpes a civiles quietos al pasar (detector en 6.4b).
        Pruebas: pasa `la_escolta_rodea_al_rescatado_devuelve_golpes_y_lo_saca`
        (fallaba); core 3 fallidas de antes, app 1. Banco dentro de la
        tolerancia. Rendimiento dentro de la puerta salvo «calles, barrio
        viejo, río» (media 1,4 → 1,6 ms, ruido); en general +5 a +10 %
        sobre 6.3 por el reparto; se juzga al cerrar 6.4.
15. [x] 6.4b: las de combate (Formar, Cargar, Perseguir, PorElJefe, AlCaido,
        Pelear y Combatir). Se retiran `planificar_movimientos`,
        `reacomodar_juntos`, `conducir_carga` y `acompasar_carga`. Con los
        detectores se decide si `V` sube.
        Hecho (2026-12-19):
        - `reacomodar_juntos` y `conducir_carga` son el `seguir` de Juntos y
          Cargar (`seguir_juntos`, `seguir_carga`), al final de la decisión
          de los planes.
        - El reparto atiende, por bando, los papeles de combate (línea,
          cobertura, carga, asalto, pelea, portador) y los pasos en guardia.
          La ruta es la táctica del evaluador, con el riesgo de hoy; con
          `V = 1`, si el primer paso choca con uno reservado o es un cruce,
          se busca un desvío solo para ese paso. Las casillas de ataque no se
          repiten. Quien golpea a un rival a mano conserva su lugar y su
          ruta anotados.
        - La carga acompasada la coordina el reparto sobre sus rutas.
        - `movimientos` lo llena el reparto (lo leen la app y las pruebas);
          `decidir_intentos` es la decisión del pulso, y el ayudante
          `coordinar` de las pruebas la usa.
        - Devolver el golpe vale para cualquiera que combate (pedido del
          usuario).
        - Se retiran `planificar_movimientos`, el `acompasar_carga` viejo y
          la rama táctica de `elegir_con`; `proponer_combate` queda para la
          huida (6.4d).
        - Detector nuevo en el banco: «golpe a quien no pelea» (presentes):
          cero.
        Resultados: core 3 fallidas de antes, app 1. Trabas cortas por un
        compañero bajan (por ejemplo, ladera elevada 133 → 72 de un pulso);
        las largas no cambian: no vienen del combate. `V` queda en 1 y se
        revisa después de 6.4c. El banco marca «pulsos a la vista» en dos
        casos por cantidad de semillas, pero el total es igual en las calles
        (528 → 526) y en el palacio ordenado sube 5 % con otro reparto de
        desenlaces (menos sin desenlace, más capturas): divergencia y
        balance, no traba; se juzga al cerrar 6.4. Rendimiento: media un 9 %
        por debajo de la línea base, todo dentro de la puerta.
16. [x] 6.4c: las del grupo fuera de combate (Explorar, IrAlObjetivo, Mirador,
        Acecho y Arrimarse).
        Hecho (2026-12-19), en `reparto.rs`:
        - Explorar: la frontera elegida (la que sostiene, o la más cercana)
          con preferencia, y el resto de la frontera como alternativa: si un
          compañero tapa el camino, va a otra. Sin frontera, va por el
          objetivo o combate, como antes.
        - IrAlObjetivo: liberar o tomar al llegar, golpear a quien quede
          pegado y, si no, ir junto al objetivo.
        - Mirador y Arrimarse (`Apostado`) y Acecho: ir a su casilla y
          esperar; en el acecho, golpear al blanco a mano.
        - Combatir también pasa (el rival más cercano a la vista, o
          explorar sin nadie): `blanco_de_combate` sale de
          `comportamiento_combatir`.
        - El evaluador táctico solo se arma si hace falta (combate, guardia o
          quien lleva a un caído): fuera de combate el grupo va por sus rutas.
        - La escolta reconoce como protegido a quien lleva el botín (antes
          solo al rescatado): en un robo se iba sola a la salida y la tapaba
          (`el_robo_y_el_rescate_terminan_sin_bloquearse`).
        - Cruzarse: prohibido para quedarse en el lugar del otro (el caso de
          Rima), permitido para pasar, que es lo que las reglas hacen con dos
          compañeros. Sin eso, en una escalera angosta quien sube a buscar a
          un caído y quien baja a salir se esperaban 72 pulsos (fuerte,
          semilla 9).
        Resultados: core 3 fallidas de antes, app 1. Rendimiento: media 3 %
        por debajo de 6.4b (peor escenario +9 %, dentro de la puerta). Banco:
        solo «pulsos hasta el objetivo» en el fuerte (mediana 114 → 128):
        llegan más semillas que antes (éxitos 6 → 8) y, entre las que
        llegaban, la diferencia es de unos pulsos y viene de la divergencia
        (la exploración va al mismo ritmo hasta el combate). Trabas: en el
        fuerte ya no hay tapados de más de un pulso; siguen los largos de la
        aduana (82), el descampado (32) y las calles (25), para 6.4d y el
        cierre. `V` sigue en 1.
17. [x] 6.4d: las de los defensores (Rutina, Avisar y Huida). Se retiran
        `elegir_con`, `proponer_combate`, `escoltar` y las búsquedas de ruta
        por actor.
        Hecho (2026-12-19):
        - Todos los que pueden actuar deciden por el reparto; no queda camino
          viejo. La puerta en curso y soltar a quien no corresponde son
          acciones en el lugar.
        - Encargo nuevo `Pasos`: un paso suelto entre unos al lado, en orden.
          La rutina (clase `Rutina`, la más baja) es el próximo paso del
          guardia; solo respeta los pasos de las clases de más prioridad: los
          choques entre los que siguen su ronda los resuelven las reglas,
          como antes (si no, guardias que se cruzan en un pasillo o giran en
          ronda quedaban trabados y el grupo esperaba de más: ladera).
        - Huida: los pasos que bajan por el campo de salida, en el orden de
          antes; tapada, el borde libre más cercano. Avisar: ir junto al
          compañero.
        - Sin ruta táctica, quien acomete combate como encargo (antes, con
          su propia búsqueda de ruta).
        - Se retiran `elegir_con`, `proponer_combate`, `escoltar`,
          `comportamiento_evacuar/explorar/recuperar/combatir` y
          `siguiente_de`. `intento_de` (pruebas) usa `decidir_intentos`.
        - Ajustes del reparto encontrados en el banco:
          - una casilla cuyo ocupante ya reservó irse no cuenta como ocupada
            (las reglas lo dejan seguir);
          - «no cruzarse para quedarse en el lugar del otro» vale entre los
            de la misma clase (el caso de Rima: dos escoltas); ocupar el
            lugar que deja el protegido sí se puede;
          - el escolta lejano va junto al próximo paso del protegido;
          - clase `AbrirPaso`: el escolta parado en el próximo paso del
            protegido se aparta antes de que los demás elijan. En una
            escalera angosta, la fila se reordena en vez de trabarse
            (palacio viejo, semilla 16: estaba bloqueado).
        - Pruebas adaptadas: la del cono (un guardia distraído contra una
          pared no ve nada: se exige que su cono esté dibujado) y la de la
          escolta, que ya no tiene golpes que devolver (los dos guardias
          forman línea y la escolta sale sin roce): queda el control de que
          quien debe devolver, devuelve. La reacción queda sin una prueba que
          la ejercite; pendiente para la sección de reacciones.
        Resultados: core 3 fallidas de antes, app 1. Rendimiento: media igual
        a 6.4b, todo dentro de la puerta. Banco: solo «pulsos hasta el
        objetivo» del fuerte (114 → 126), el mismo caso de 6.4c. Una partida
        «bloqueada» en la ladera (semilla 4): el último en pie carga a un
        caído y queda acorralado sin ruta a la salida; es un desenlace que ya
        existe en la referencia (calles). Trabas: sin cambios largos nuevos;
        siguen la aduana (82), el descampado (32) y las calles (25), para
        6.5. `V` sigue en 1.

Cada parte cierra con detectores, pruebas de capacidad, banco, rendimiento y
un commit.

### 6.5 Pendientes de los planes

18. [x] Por cada traba confirmada en 6.1 que siga después de 6.4: la causa,
        el arreglo en la estructura nueva y el banco.

    18a. [x] Primera tanda (2026-12-19). Causas y arreglos:
        - Descampado (tapado 32, semilla 15; 18, semilla 19): un paso
          reservado daba contra un compañero que, decidido después, se
          quedaba. Arreglo: el reparto lleva las reservas de la clase
          (`Reservas`: pasos, metas, quietos) y el lugar de quien se queda
          tapa; al cerrar cada clase, quien reservó un paso contra uno que se
          queda vuelve a decidir, hasta que no queda ninguno así.
        - Calles ordenado (idas y vueltas 99, semilla 7, aparecida con lo
          anterior): en una carga, el más lento esquivaba el paso de un
          compañero que el acompasado dejaba después esperando; al pulso
          siguiente volvía. Arreglo: si el acompasado deja a alguien
          aguardando, la clase se reparte de nuevo con esos quietos fijos.
        - Calles ordenado (tapado 25, semilla 4): el grupo no recordaba las
          puertas del umbral de un espacio sin descubrir; su ruta cruzaba en
          diagonal junto a una puerta cerrada que no veía y el explorador
          intentaba abrir otra sin contacto, para siempre. Arreglo: el grupo
          recuerda los elementos que tiene pegados («lo que está pegado se
          ve»), aunque sean de un espacio sin descubrir.
        - Calles viejo (idas y vueltas 28, semilla 4, aparecida con lo
          anterior): el objetivo caído se conocía solo mientras se lo veía;
          el papel alternaba combatiente y explorador. Arreglo: el caído,
          como el cautivo, no se mueve solo: se lo sigue ubicando donde se
          lo vio (`objetivo_ubicado`), también como blanco para rematar.
        - Palacio viejo (idas y vueltas 23, semilla 8): desapareció con lo
          anterior.
        Quedan, con la causa anotada:
        - Aduana (idas y vueltas 81, semilla 8): un explorador queda sin ser
          visto en el camino de la ronda; el guardia que quiere pisar su
          casilla queda tapado, la ronda se detiene, y los otros exploradores
          esperan para siempre a que la ronda pase. Es una pregunta de reglas
          (qué pasa cuando un guardia choca con quien no vio): se consulta.
          El tapado de 43 (semilla 14) es del mismo tipo y ya estaba.
        - Palacio ordenado (idas y vueltas 35, semilla 6, ya en la 6.1): la
          previsión de la vigilancia aprendida cambia de un pulso al otro y
          la ruta a escondidas va y vuelve; el respaldo (simular a los
          guardias) no se activa porque el resto del grupo avanza. Es de la
          previsión a escondidas, no del reparto.
        Resultados: core 3 fallidas de antes, app 1. Banco: calles ordenado
        pasa de 4 bloqueadas y 8 éxitos a 0 y 14; fuera de tolerancia el
        fuerte (114 → 126, como en 6.4c) y «pulsos esperando» del palacio
        ordenado (6 peores, 3 mejores). Rendimiento: medido alternando con
        6.4d, entre +0,7 % y +5 %; en partidas idénticas (mismas llamadas)
        también suben funciones no tocadas, así que es ruido de la máquina.
    18b. [x] La aduana (2026-12-19), con la regla que eligió el usuario: un
        guardia que no sabía del grupo y no puede pisar la casilla de un
        intruso choca con él y lo descubre (suceso `Choque`; da la alarma y
        grita como cuando lo golpean). Desaparece el 81 de la semilla 8. El
        tapado de 43 (semilla 14) no es esto: es un presente enterado sin plan
        en una escalera; queda para empujar (ver la sección de después del
        refactor). Resultados: core 3 fallidas de antes, app 1; banco igual
        que 18a salvo la aduana; rendimiento igual.

### 6.6 El lugar como fortaleza (condicional)

19. [ ] (2026-12-19: la prueba jugable lo pide; pasa a la lista «Errores de la prueba jugable», error 1.) Solo si el banco o la prueba jugable lo piden: la maniobra Formar
        elige dónde cerrarse usando las puntas de la amenaza
        (`MapaPeligro::frente()`, en la pizarra) y los pasos angostos del
        contexto.

### 6.7 Cierre

20. [x] Se borra el código viejo que quedó sin uso. (2026-12-19: el camino viejo ya se había retirado en 6.4; el compilador no avisa nada y la búsqueda de funciones públicas sin uso solo encontró `lectura_del_bando`, que se borra. Reubicar los archivos según «Cómo queda el código» queda para la etapa 7.)
21. [x] Banco con la referencia regrabada y binarios de release y debug. (2026-12-20, con el visto bueno del usuario.)
22. [x] Prueba jugable del usuario. (2026-12-19: el rendimiento se nota muy mejorado; los errores tácticos quedan en «Errores de la prueba jugable».)
23. [x] Documentos (2026-12-20: diseño sección 17, contrato 16 sección 4.9, aviso en el contrato 13): una sección nueva del diseño sobre la dirección, la
        capa 6 en el contrato 16 y un aviso en el contrato 13.

## Verificación

**Cuándo se juzga** (indicación del usuario, 2026-12-17): el sistema solo
tiene sentido terminado. En 6.3 y en las partes de 6.4, las mediciones
informan y no obligan a corregir: una falla que resuelve una parte que todavía
falta se anota y se sigue, sin parches. Se corrige en el momento solo lo que
de verdad no puede esperar. Las tolerancias se juzgan al cerrar 6.4; las
huellas idénticas de 6.2, en cada sub-paso.

Las tolerancias siguen el espíritu de la etapa 5 (plan 089, «Cómo se
compara»), sin juzgar el balance.

- [ ] **6.2:** huellas idénticas en cada sub-paso.
- [ ] **Capacidades:** pasan todas las pruebas de la tabla, con sus
      expectativas sin cambiar. De las cuatro que hoy fallan, la de la escolta
      tiene que pasar. Las otras tres (`recorrer_todos_los_medios_sin_desfase`,
      `ciclo2_comandos_locales…` y `diagonales_sin_cortar_esquinas…`) se
      revisan: si no tienen que ver con la dirección, quedan como están.
- [ ] **Trabas**, al cerrar 6.4:
      - idas y vueltas: cero;
      - tapado por un compañero durante más pulsos que el umbral: cero;
      - tapado por un rival y planes estancados: no más que en la línea base.
- [ ] **Banco**, en cada paso desde 6.3, por caso, con 20 semillas:
      - pulsos sin progreso y partidas bloqueadas: como mucho 2 semillas
        peores que la referencia;
      - pulsos hasta el objetivo: la mediana empeora como mucho un 10 %;
      - desenlaces: se informan, no se juzgan. Se marca para revisar con el
        usuario el caso que pase a tener siempre el mismo desenlace.
- [ ] **Rendimiento**, en cada sub-paso:
      - la media de cada escenario empeora como mucho un 10 % respecto de la
        línea base de 6.1;
      - nunca más de 10 ms de media ni de 25 ms de máximo;
      - el reparto, 2 ms de media o menos.
- [ ] **Momentos:** el conteo se informa en cada paso, sin tolerancia: sirve
      para ver qué cambió.
- [ ] **Prueba jugable:** el rescate de Rima (la escalera), una carga, resistir
      en un paso angosto, ir por el jefe y una infiltración.
- [ ] Se cumplieron los controles y la definición de terminado de
      `docs/metodologia-desarrollo.md`.

## Riesgos y decisiones operativas

- **El tamaño** (unas 7.300 líneas). Se mitiga con:
  - sub-pasos que dejan el juego andando, cada uno con su commit;
  - el paso de una maniobra por vez en 6.4;
  - el código viejo, que se borra al final de cada parte.
- **Pruebas que miran detalles internos.** Hay unas 130 referencias a papeles
  y comportamientos en las pruebas de `combate.rs`. Se conserva el vocabulario
  para que el cambio en las pruebas sea mínimo.
- **Sostener la elección puede volver lenta la reacción** (riesgo de la
  propuesta 1).
  - Una maniobra más urgente interrumpe siempre a la vigente.
  - Una casilla que deja de ser aceptable se cambia en el mismo pulso.
  - El margen solo frena los cambios por mejoras chicas.
  - El banco lo mide con los pulsos hasta el objetivo y sin progreso.
- **Conductas que cambian sin querer.** Se controlan con las pruebas de
  capacidad, el banco en cada paso, el conteo de momentos y la prueba
  jugable.
- **Rendimiento.** Hay presupuesto por sub-paso (ver Verificación) y una marca
  de perfil propia para el reparto.
- **Decisiones de juego que aparezcan** (por ejemplo, cambiar la tabla de
  prioridades del reparto o las decisiones del jugador): se le consultan al
  usuario.

Esta sección no puede crear reglas de juego ni decisiones técnicas. Si durante
la ejecución aparece una, se actualiza y aprueba primero su documento canónico;
el plan solo registra el enlace y el efecto sobre el trabajo.

## Línea base de la etapa 6 (6.1, 2026-12-17)

Sin cambios de IA: el banco da igual que la referencia (0 semillas peores y 0
mejores en todas las métricas) y las huellas siguen idénticas.

Herramientas agregadas:

- el registro de combate anota la z de cada ficha (`(x,y,z)`);
- el núcleo anota en cada pulso quién quiso moverse y quedó tapado por una
  casilla ocupada, y si fue por un compañero (`diag_tapados`, en el módulo
  temporal `diagnostico.rs`; no entra en la huella);
- el banco (`capacidad_combate`) informa, por caso, las rachas de cada
  detector y el conteo de momentos.

### Trabas (20 semillas por caso, 200 pulsos)

Formato `largo:cuántas`. «peor» da la racha más larga con su semilla, el
pulso en que empezó y la ficha.

```
== trabas Calles, barrio ordenado, sin agua
   idas y vueltas: [1:114 2:11 3:2 4:3 5:1] · peor 5 (semilla 5, pulso 90, ficha 2)
   tapado por un compañero: [1:198 2:25 3:1 7:5 8:1 10:2] · peor 10 (semilla 14, pulso 21, ficha 1)
   tapado por un rival: [1:32 93:1] · peor 93 (semilla 20, pulso 93, ficha 1)
   sin progreso: [1:4 2:11 3:1 4:10 7:4] · peor 7 (semilla 3, pulso 24, ficha 0)
== trabas Calles, barrio viejo, río y mar, puerto
   idas y vueltas: [1:240 2:25 3:7 5:2] · peor 5 (semilla 4, pulso 134, ficha 3)
   tapado por un compañero: [1:222 2:21 3:6 4:1] · peor 4 (semilla 13, pulso 1, ficha 2)
   tapado por un rival: [1:27 3:1] · peor 3 (semilla 8, pulso 82, ficha 0)
   sin progreso: [1:3 3:4 4:2 7:1] · peor 7 (semilla 11, pulso 174, ficha 0)
== trabas Campamento elevado en ladera
   idas y vueltas: [1:155 2:34 3:8 4:3 5:1 6:5 7:2 8:1 9:1 13:1] · peor 13 (semilla 17, pulso 62, ficha 2)
   tapado por un compañero: [1:135 2:25 3:7 4:2 5:3 6:3 7:1 9:3 10:1] · peor 10 (semilla 19, pulso 46, ficha 2)
   tapado por un rival: [1:42 2:1] · peor 2 (semilla 16, pulso 69, ficha 0)
   sin progreso: [1:6 2:1 4:3 5:1 7:1 8:3 9:1] · peor 9 (semilla 20, pulso 18, ficha 0)
== trabas Descampado
   idas y vueltas: [1:87 2:11 3:2 17:1 20:1] · peor 20 (semilla 19, pulso 29, ficha 1)
   tapado por un compañero: [1:98 2:10 5:2 6:2 12:1 17:1 34:1 43:1] · peor 43 (semilla 15, pulso 23, ficha 2)
   tapado por un rival: [1:11] · peor 1 (semilla 2, pulso 40, ficha 0)
   sin progreso: [1:4 4:1 5:1 7:2 8:1 9:1] · peor 9 (semilla 10, pulso 15, ficha 0)
== trabas Fuerte en descampado
   idas y vueltas: [1:203 2:14 3:3] · peor 3 (semilla 2, pulso 131, ficha 9)
   tapado por un compañero: [1:204 2:18 3:1] · peor 3 (semilla 7, pulso 3, ficha 2)
   tapado por un rival: [1:41 2:1] · peor 2 (semilla 15, pulso 9, ficha 1)
   sin progreso: [1:6 3:1 10:1] · peor 10 (semilla 18, pulso 143, ficha 0)
== trabas Gran puerto, blanco en la aduana
   idas y vueltas: [1:289 2:20 3:4 5:1 31:1] · peor 31 (semilla 16, pulso 75, ficha 1)
   tapado por un compañero: [1:162 2:28 3:4 4:1 6:1 8:1 15:1 42:1 44:2 63:1 83:1 115:1] · peor 115 (semilla 13, pulso 86, ficha 2)
   tapado por un rival: [1:50 2:3 44:1 115:1] · peor 115 (semilla 13, pulso 86, ficha 1)
   sin progreso: [1:2 6:2 7:1 37:1 115:1] · peor 115 (semilla 13, pulso 86, ficha 0)
== trabas Palacio, barrio ordenado, puerto
   idas y vueltas: [1:267 2:22 3:5 4:2 5:3 7:1 10:1 24:1 31:1 33:1 35:1] · peor 35 (semilla 6, pulso 51, ficha 1)
   tapado por un compañero: [1:187 2:18 3:5 9:2] · peor 9 (semilla 13, pulso 53, ficha 0)
   tapado por un rival: [1:59] · peor 1 (semilla 1, pulso 113, ficha 2)
   sin progreso: [1:14 2:2 3:1 6:1 9:2] · peor 9 (semilla 15, pulso 170, ficha 0)
== trabas Palacio, barrio viejo, sin agua
   idas y vueltas: [1:276 2:8 3:3 9:1 10:4 21:1 22:1 26:2] · peor 26 (semilla 8, pulso 128, ficha 0)
   tapado por un compañero: [1:142 2:9 3:6] · peor 3 (semilla 1, pulso 198, ficha 0)
   tapado por un rival: [1:16] · peor 1 (semilla 3, pulso 86, ficha 0)
   sin progreso: [1:8 2:1 3:1 5:1] · peor 5 (semilla 1, pulso 176, ficha 0)
```

Lectura:

- Las rachas de 1 y 2 pulsos son roce normal (alguien espera un pulso a que
  se corra otro). Las trabas son las de 3 o más.
- **Tapado por un compañero** de 3 o más: hay en todos los casos; las peores
  son de 43 pulsos (descampado) y 115 (gran puerto, semilla 13, la partida
  entera trabada).
- **Idas y vueltas** de 3 o más: en todos los casos; las peores, de 20 a 35
  pulsos (descampado, gran puerto, los dos palacios, campamento).
- **Tapado por un rival**: casi siempre de un pulso; las rachas largas (93 y
  115) coinciden con partidas trabadas.

### Momentos (todos los casos juntos)

Inicios: Juntos por cerrarse 209 (banda 183), Pelear 247, PorElJefe por jefe
expuesto 161, Perseguir 149, Cargar por apertura 93, AlCaido 97, PorElJefe por
desesperación 40, Cargar por contracarga 44, Juntos en un paso 43, Cargar por
orden 24, PorElJefe por orden 10, Cargar por superioridad 12, Escoltar 5.
Acometidas: 98.

Desenlaces: la línea aguanta 169, el jefe aguanta 89, la persecución se agota
77, el caído a salvo 53, la carga se agota 50, la línea se rompe 48, cae el
jefe 39, expuestos 30, al caído se agota 29, queda solo 26, la carga rompe 20,
la persecución rompe 11, llegan tarde 6, cae otro 6, queda solo (persecución)
4, se estrellan 6, rodeados 3.

Decisiones ofrecidas: inactividad 70, descubiertos 61, sin paso oculto 33, en
posición 22, liberado 5.

### Rendimiento (`medicion_pulsos`, `ESCENARIOS=todos PULSOS=120`, con perfil)

```
Calles, barrio viejo, sin agua: generación 32 ms, 120 pulsos, media 2.2 ms, máximo 7.3 ms
Calles, barrio viejo, muelle: generación 48 ms, 120 pulsos, media 3.6 ms, máximo 12.4 ms
Calles, barrio viejo, muelle, blanco al agua: generación 67 ms, 92 pulsos, media 3.1 ms, máximo 13.1 ms
Calles, barrio viejo, puerto: generación 53 ms, 85 pulsos, media 3.7 ms, máximo 12.4 ms
Calles, barrio viejo, río: generación 27 ms, 70 pulsos, media 1.4 ms, máximo 5.2 ms
Calles, barrio viejo, río con muelle: generación 39 ms, 77 pulsos, media 1.5 ms, máximo 5.8 ms
Calles, barrio viejo, río con puerto, blanco al agua: generación 74 ms, 99 pulsos, media 2.4 ms, máximo 9.7 ms
Calles, barrio viejo, río y mar, puerto: generación 46 ms, 120 pulsos, media 2.3 ms, máximo 10.0 ms
Calles, barrio ordenado, sin agua: generación 87 ms, 99 pulsos, media 4.8 ms, máximo 21.0 ms
Calles, barrio ordenado, puerto: generación 100 ms, 75 pulsos, media 5.6 ms, máximo 19.0 ms
Calles, barrio ordenado, puerto, blanco al agua: generación 98 ms, 120 pulsos, media 6.7 ms, máximo 22.1 ms
Calles, barrio ordenado, río: generación 93 ms, 91 pulsos, media 5.5 ms, máximo 24.3 ms
Calles, barrio ordenado, río con muelle, blanco al agua: generación 102 ms, 71 pulsos, media 4.6 ms, máximo 19.4 ms
Calles, barrio ordenado, río y mar, puerto: generación 89 ms, 37 pulsos, media 4.5 ms, máximo 16.7 ms
Palacio, barrio viejo, sin agua: generación 35 ms, 120 pulsos, media 3.2 ms, máximo 9.0 ms
Palacio, barrio viejo, muelle: generación 34 ms, 120 pulsos, media 4.0 ms, máximo 11.0 ms
Palacio, barrio ordenado, puerto: generación 35 ms, 104 pulsos, media 6.9 ms, máximo 15.5 ms
Gran puerto, blanco en su barco: generación 74 ms, 120 pulsos, media 3.5 ms, máximo 9.6 ms
Gran puerto, blanco en la carga: generación 74 ms, 120 pulsos, media 3.6 ms, máximo 9.3 ms
Gran puerto, blanco en la aduana: generación 76 ms, 120 pulsos, media 3.5 ms, máximo 9.6 ms
Campamento cavado en ladera: generación 19 ms, 57 pulsos, media 4.3 ms, máximo 10.2 ms
Campamento elevado en ladera: generación 23 ms, 20 pulsos, media 4.2 ms, máximo 7.8 ms
Campamento cavado en descampado: generación 24 ms, 76 pulsos, media 6.2 ms, máximo 10.3 ms
Campamento elevado en bosque: generación 68 ms, 34 pulsos, media 4.5 ms, máximo 7.6 ms
Fuerte en descampado: generación 51 ms, 86 pulsos, media 9.0 ms, máximo 28.4 ms
Fuerte en ladera: generación 55 ms, 89 pulsos, media 8.7 ms, máximo 20.3 ms
Fuerte en ribera: generación 144 ms, 99 pulsos, media 8.8 ms, máximo 26.0 ms
Ladera: generación 11 ms, 31 pulsos, media 3.1 ms, máximo 7.2 ms
Bosque: generación 22 ms, 51 pulsos, media 4.3 ms, máximo 9.9 ms
Costa: generación 15 ms, 43 pulsos, media 4.0 ms, máximo 8.0 ms
Ribera: generación 23 ms, 29 pulsos, media 3.2 ms, máximo 6.6 ms
Pantano: generación 3 ms, 120 pulsos, media 0.9 ms, máximo 1.5 ms
Descampado: generación 6 ms, 27 pulsos, media 2.3 ms, máximo 6.4 ms
```

Los tres fuertes ya pasan los 25 ms de máximo en algún pulso (28,4, 20,3 y
26,0 ms), con medias de 8,7 a 9,0 ms.

### Valores de la puerta (aprobados el 2026-12-17)

- **Umbral de traba:** racha de 3 pulsos o más. Meta al cerrar 6.4: cero
  rachas de 3 o más de idas y vueltas y de tapado por un compañero.
- **Tapado por un rival y sin progreso:** no más rachas de 3 o más que en
  esta línea base, por caso (con la tolerancia del banco: 2 semillas).
- **Margen del compromiso:** se conserva la casilla salvo que otra llegue 2
  pulsos antes. No sale de estos datos (la dirección de hoy no sostiene
  nada); se revisa con los detectores en 6.4.
- **Tolerancias del banco:** las de Verificación, sin cambios.
- **Rendimiento:** la media de cada escenario, como mucho un 10 % sobre esta
  línea base. El máximo, 25 ms o la línea base más un 10 %, lo que sea mayor
  (por los fuertes).

## Revisión externa (2026-12-17)

El usuario hizo revisar la propuesta 2 por otra IA. De sus observaciones:

**Se tomaron:**

- Faltaba decir dónde vive el estado y cómo se copia en cada avance: ahora
  está en «Dónde vive el estado».
- Faltaban la tabla de prioridades del reparto, qué pasa sin casilla y el
  costo.
- La ventana de reservas no tiene que fijarse de antemano: se empieza con
  `V = 1` (la alternativa sencilla) y sube solo con datos.
- Rutina, Explorar y Pelear no encajaban en la forma común: ahora la forma
  tiene partes opcionales y se muestra cómo queda cada uno.
- Faltaban las tablas de consignas y de decisiones del jugador.
- Los detectores necesitaban excluir los frenos por golpes y tener umbrales
  salidos de los datos.
- Faltaban tolerancias numéricas y presupuesto por sub-paso.
- El paso 6.2 tenía que partirse en tres.
- El reparto tenía que entrar de a una maniobra, empezando por la escolta (la
  prudencia de la propuesta 1).
- Faltaba aclarar dónde se calculan y guardan los productos de la etapa 5.
- Lo terminado y el historial se copian en cada avance.
- Había que corregir la referencia al contrato, que es la sección 3 y no la
  6.1.
- Había que dejar auditable el conteo de líneas.
- La tabla de etapas se actualiza al empezar, no al cerrar.

**Con matices:**

- **El estado.** No hace falta reescribir `resolver`: `Direccion` es un campo
  de `Encuentro` y se copia con él.
- **Las puntas de la amenaza.** Las da `MapaPeligro::frente()`, de la pizarra,
  no el evaluador que se mueve.
- **Los falsos positivos.** El defensor que espera a propósito no cuenta como
  tapado, porque su intento es esperar. Los falsos positivos reales son los
  frenos por golpes y reacciones, que se excluyen.
- **El costo del reparto.** No replanifican todas las fichas: los de la
  rutina solo reservan su próximo paso.
- **La aprobación.** En vez de aprobar solo 6.1 y 6.2, se aprueba el plan
  entero con una puerta antes de 6.3. Lo que no depende de datos (tablas,
  prioridades, forma de las maniobras) ya está escrito acá; lo que depende de
  datos (margen, umbrales, tolerancias) se fija en esa puerta.

## Etapa 7: la limpieza (plan aparte, después)

El contrato 16 llamaba «etapa 6» a la limpieza; pasa a ser la 7. Comprende:

- retirar las capas T y D de la vista, `diagnostico.rs`, `acierto_lectura`,
  `igualar_bandos` y la referencia de huellas;
- revisar los derivados que nadie lee (contrato 16, cerca de la línea 850);
- reubicar lo que quede fuera de su capa;
- actualizar los contratos 12, 13 y 15.

Va después de esta etapa porque la 6 todavía usa el banco, el diagnóstico y
las huellas.

## Después del refactor: reacciones, oportunidad y empujar (pedido del usuario, 2026-12-19)

No entra en la etapa 6: cambia reglas y agrega una acción nueva, y conviene
hacerlo con la dirección nueva ya completa, que es donde cada actor recibe su
encargo y sus reacciones. Se propone en un documento propio antes de escribir
código.

**Lo que pidió el usuario.**

1. **Reaccionar es una decisión, no una obligación.** Atacar también lo es.
   Nadie debe terminar golpeando lo que no debe: un civil quieto al pasar, o
   en el futuro un león dormido (es «enemigo», pero despertarlo es mala idea).
2. **La oportunidad depende de la dirección.** Hay ataque de oportunidad
   cuando alguien intenta pasar al lado de un enemigo. Si dos están
   enfrentados y uno da un paso atrás, alejándose, eso no da la oportunidad.
3. **Empujar para zafarse.** Sobre todo para el rescatado y su escolta: si al
   huir se les pega un enemigo, seguir corriendo le daría varios ataques de
   oportunidad. En vez de pelear, pueden intentar empujarlo para sacárselo de
   encima y seguir escapando. Empujar puede salir bien o fallar.

**Cómo es hoy** (`reglas/golpear.rs`).

- La reacción es automática: quien está peleando golpea, una vez por pulso, a
  un rival en contacto que ubicó y que pelea, si ese rival se mueve, sale o
  huye. Cualquier movimiento cuenta, también alejarse.
- Ya excluye a la gente que no pelea (`pelea()`: los «presentes»). El usuario
  vio golpes a un civil quieto en la calle: hay que encontrar por qué (un
  detector en el banco en 6.4b; puede ser alguien no marcado como presente o
  un camino de ataque que no pasa por el filtro).
- «Devolver el golpe» (6.4a) es otra cosa: una decisión de la maniobra, hoy
  solo de la escolta. En 6.4b pasa a ser de cualquiera que combate.

**Por qué no es un parche si se hace así.**

- **Reaccionar como decisión.** Con la dirección nueva, cada actor tiene un
  encargo. La reacción pasa a ser parte del encargo («reacciono contra quien
  pase junto a mí», «no reacciono»), decidida por la maniobra con lo que el
  actor sabe. Las reglas solo resuelven las reacciones declaradas. La misma
  puerta sirve para no atacar lo que no conviene (el dormido, el civil): es
  la maniobra la que decide, no un filtro suelto en las reglas.
- **La dirección.** Es una regla de movimiento: hay oportunidad si el paso
  del que se mueve lo deja todavía en contacto (pasa al lado) o lo cruza por
  delante; no la hay si se aleja derecho. Va en las reglas, una sola vez, y
  vale para todos. Cambia el balance: se mide con el banco.
- **Empujar.** Es una acción nueva en las reglas (`Intento::Empujar`): una
  tirada enfrentada; si sale bien, el empujado retrocede una casilla (y quizá
  cede) y el que empuja sigue; si falla, queda trabado. Las maniobras la usan
  como un encargo más (el protegido o la escolta que se zafa), con el reparto
  decidiendo el paso. Necesita su texto en la app (un momento nuevo).
- **Empujar también abre paso entre quien no pelea** (visto en 6.5b, aduana
  semilla 14): un presente que ya se enteró queda sin plan (Defender
  bloqueado; los presentes enterados no cuentan como disponibles) y se
  queda clavado en una escalera, tapando al grupo 43 pulsos. Darles plan
  para huir se probó y empeora mucho (los que huyen llenan los pasillos: la
  aduana pasa de 3 éxitos a 0 y aparecen tapados de 128 pulsos). Empujar al
  que estorba es el arreglo natural.

**Orden propuesto.** Después de 6.7 (y antes o junto con la etapa 7):

1. el detector de golpes a quien no peleaba y su causa;
2. la reacción como parte del encargo;
3. la oportunidad según la dirección;
4. empujar, con sus pruebas y su texto.

Cada paso con banco y prueba jugable: cambia cómo se siente el combate.

## Errores de la prueba jugable (2026-12-19), para la etapa siguiente

Salen de los registros de `target/registros-combate` (campamento y palacio,
rescate de Tamin y ataque a Kazir). Se atienden en una etapa corta y acotada
después de cerrar la 6.7; cada uno se reproduce con su semilla antes de tocar
código.

1. **Dónde pararse y por dónde llegar.** Al «defenderse» el grupo resiste en un
   lugar al que llega pasando pegado al rival, y forma donde le toque. Es la
   6.6: elegir el lugar con las puntas de la amenaza y los pasos angostos, y
   que el camino hasta ahí no cruce el alcance del rival.
2. **Uno solo se adelanta contra una línea.** (Campamento, «esperar».) Al
   terminar «Juntos» por `LineaAguanta`, el grupo queda en `Combatir` sin
   comportamiento y cada uno va como `Combatiente` por su cuenta: C avanza dos
   veces hasta quedar al alcance de tres rivales y lo matan. «Esperar» tiene
   que dejar la línea quieta, y nadie debería meterse solo donde lo alcanzan
   varios.
3. **La escolta se mete en el alcance del rival.** (Campamento, «retirarse»
   con Tamin.) La salida queda del lado del rival (no hay otra), así que ir
   hacia allá es correcto; el error es el camino: la escolta se pone entre
   Tamin y la línea rival a una casilla de tres enemigos y cae. Al huir,
   rodear por el lado más lejano y no pararse donde alcanzan varios. Mismo
   criterio de exposición que el error 2.
4. **Cargar desde una fila.** (Palacio, Kazir.) Con la orden de cargar, el
   grupo se arrima en fila india por la pared y, al ser descubierto, carga
   desde la fila: la carga termina en el acto con `QuedaSolo` y A pelea solo.
   La carga tiene que formar la línea antes (fuera de la vista del rival si
   se puede) y acometer desde ahí.
5. **El puesto de acecho cambia cada pulso.** (Palacio, Kazir.) Kazir hace
   ronda y los puestos `Apostado` se recalculan contra su posición del
   momento: el grupo va y viene unos 60 pulsos entre (5,5) y (13,10). El
   puesto debería salir de la ronda (dónde va a pasar) y sostenerse.
6. **Explorar no abre puertas en silencio y dos se intercambian sin fin.**
   (Palacio, primer rescate.) Durante la infiltración A espera frente a una
   puerta cerrada sin abrirla mientras B y C se intercambian casillas durante
   8 pulsos; recién con la orden «por el objetivo» A la abre. Es una traba que
   el banco no detecta.
7. **«Por el objetivo» sigue explorando y el grupo se parte.** (Palacio,
   primer rescate.) Con el objetivo sin ubicar (Tamin en el sótano), el plan
   sigue repartiendo `Explorador`: C se va solo a la puerta del palacio y se
   queda 17 pulsos quieto mirando a un guardia, A y B dan vueltas en la casa
   de al lado, y nadie busca la escalera al sótano. Termina por inactividad.

Lo que anduvo bien: el segundo rescate en el palacio (sótano, sin que nadie los
viera) y las líneas enfrentadas del campamento.

## Resultado de la implementación

- Fecha de finalización: 2026-12-20.
- Resultado: la dirección nueva (plan, maniobra, encargo, reparto del bando,
  ejecución) reemplaza a la anterior; todos los que pueden actuar deciden por
  el reparto. Desaparecen las trabas largas de la línea base (aduana 82,
  calles 99, descampado 32); calles ordenado pasa de 4 bloqueadas y 8 éxitos
  a 0 y 14. El usuario nota el juego mucho más fluido.
- Verificaciones ejecutadas: core y app sin fallas nuevas (las 3 y la 1 de
  antes); banco de capacidad regrabado (160 partidas); rendimiento igual a la
  etapa 5, dentro del ruido; prueba jugable del usuario (2026-12-19).
- Desviaciones respecto del plan: la 6.6 no se hizo; la prueba jugable la
  pide y pasa a la etapa corta siguiente. Fuera de tolerancia quedaron el
  fuerte (pulsos hasta el objetivo 114 → 126) y los «pulsos esperando» del
  palacio ordenado; se aceptan por la prioridad de rendimiento y trabas.
  Quedan dos trabas con causa anotada (aduana semilla 14, palacio ordenado
  semilla 6). La reubicación de archivos pasa a la etapa 7.
- Trabajo posterior: la etapa corta con los siete errores de la prueba
  jugable (incluye la 6.6); la etapa 7 (limpieza); reacciones, oportunidad y
  empujar.

## Anexo: propuesta 1, arreglar la dirección actual (descartada, 2026-12-17)

Se descartó porque proponía arreglar la estructura actual (generalizar
`repartir_casillas` dentro de ella) en vez de reemplazarla. El usuario aclaró
que lo que se conserva son los resultados, no los algoritmos, y que la
coordinación del grupo tiene que salir del plan. Dos de sus ideas se
recuperaron en la propuesta 2: el reparto sencillo, como punto de partida
(`V = 1`), y el paso gradual, empezando por la escolta.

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

