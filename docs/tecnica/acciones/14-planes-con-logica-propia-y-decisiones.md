# Planes con lógica propia y decisiones del jugador

| Campo | Valor |
|---|---|
| Estado | En implementación (etapas 1 a 4) |
| Versión | 0.1 |
| Fecha | 2026-12-08 |
| Mecánicas | [Espacio, planes y sistemas](../../diseno/encuentros-espacio-planes-y-sistemas.md) (sección 9) y [Combate](../../diseno/combate-comportamientos-peligro-y-temple.md) |
| Modifica | [Contrato 12](./12-base-espacial-y-planes-encuentros.md) (planes) y [contrato 13](./13-combate-comportamientos-peligro-y-temple.md) (decisión de combate) |

## 1. Problema

El diseño original dice que **un plan es una lógica de decisiones**. Cada plan
elige qué comportamiento usar y cuándo. Además, con sus propios criterios,
decide cuándo hay que pasar a otro plan. Por ejemplo, un grupo que se
infiltra y es descubierto pasa a combatir. Cada plan razona distinto.

Hoy eso no ocurre. Los planes existen como datos (`PlanLocal`: tipo,
propósito, participantes, prioridad, estado), pero no tienen código propio:

- `IncursionAtacar`, `IncursionRescatar` e `IncursionRobar` se asignan al crear
  el encuentro y casi nunca se leen para decidir algo.
- `coordinar_planes` ([planes.rs](../../../crates/desert-tiger-core/src/encuentros/planes.rs))
  llama siempre a la misma cadena para todos los planes: primero
  `decidir_combate` y, si no devuelve nada, `decidir_generico`.
- Esa cadena decide según condiciones globales del encuentro, no según el plan
  en curso:

| Condición global | Qué decide hoy | Dónde se lee |
|---|---|---|
| `infiltrandose()` | rutas sigilosas, rutina de guardias, alerta, qué se observa | conocimiento, espacio, planes, postura, vigilancia, comportamientos |
| `perfil` | comportamientos tácticos o genéricos | planes, combate, temple, mod |
| `en_alerta(bando)` | si hay combate que decidir | combate, mod, vigilancia |
| `plan_en_salida(plan)` | escoltar en vez de combatir; quién carga a quién | combate, comportamientos, planes, postura |
| `retirando` | empate, persecución, evacuación | mod, combate |
| `orden_carga`, `abrirse_paso` | órdenes del jugador | combate, comportamientos |
| `bloqueado`, `decision_evacuacion` | únicas pausas en que el jugador elige | mod, resultado, app |

En la práctica hay **un solo plan enorme**, repartido entre módulos. Cada
situación nueva se resuelve agregando otro flag que todos tienen que consultar.
La única excepción es la retirada: al ordenarla se crea un plan `Retirada` y
los demás quedan suspendidos. Ese es el modelo al que hay que volver.

Lo mismo pasa con las decisiones del jugador. Solo pueden ofrecerse cuando la
simulación se traba (`bloqueado`), y cada una agrega campos y métodos en el
motor, la app y la terminal.

## 2. Principios

1. **Hechos y decisiones se separan.** Los sistemas calculan hechos del
   encuentro: alarma, alerta, temple, quién ve a quién, condición de salida. Los
   planes leen esos hechos y deciden. Ningún sistema decide comportamientos y
   ningún plan calcula percepción.
2. **Cada tipo de plan tiene su lógica en un solo lugar:**
   - qué comportamientos usa y con qué papeles;
   - con qué criterios pasa a otro plan;
   - qué oportunidades de decisión le ofrece al jugador.
3. **El cambio de plan es explícito.** El plan viejo se suspende, se cumple o
   se cancela, y el nuevo se crea con su motivo. Queda un suceso de transición
   en el registro.
4. **El jugador decide solo cuando un plan se lo ofrece.** No hay órdenes
   libres en cualquier momento. Una oportunidad puede surgir **en una
   transición** (descubiertos: ¿cargar o retirarse?) o **dentro de un plan**
   (infiltrándose: ¿derribar a este guardia o pasar detrás de él?).
5. **Lo que elige el jugador pertenece al plan.** Si la elección es una
   transición, crea el plan nuevo. Si es un detalle interno, queda como
   **consigna** del plan y muere con él. Así cada orden tiene un vencimiento
   natural, sin flags globales con reglas propias para borrarse.
6. **Mismo pulso, mismo reglamento.** No cambian el pulso simultáneo, la
   confirmación atómica, el presupuesto de dirección, los golpes ni el temple.

## 3. Modelo

### 3.1 Tipos de plan

`TipoPlan` deja de nombrar la acción de la que viene el encuentro
(`IncursionRobar`) y pasa a nombrar la **manera de actuar**. El propósito de la
misión (Atacar, Rescatar, Recuperar) se conserva aparte en `PropositoPlan`, y
cada plan del grupo lo hereda.

| Bando | Plan | Para qué |
|---|---|---|
| Grupo | `Infiltrarse` | llegar al objetivo y actuar sin ser visto |
| Grupo | `Asaltar` | llegar al objetivo abiertamente, combatiendo a quien se interponga |
| Grupo | `Salir` | sacar lo que vinieron a buscar (cautivo, botín) por la salida |
| Grupo | `Retirada` | irse sin cumplir el propósito, con los caídos |
| Defensores | `Vigilar` | sostener puestos y rondas, investigar ruidos |
| Defensores | `Defender` | combatir a los intrusos y proteger al jefe o al cautivo |
| Defensores | `Huir` | escapar tras el quiebre |

`Asaltar` absorbe al combate táctico actual del grupo, y `Defender` al de los
defensores (el repertorio de `decidir_combate`). El perfil genérico desaparece:
el plan elegido determina si hay repertorio táctico. Esto cubre el tema ya
acordado de extender el sistema táctico a todos los combates (ver sección 7).

### 3.2 Estado propio de cada plan

`PlanLocal` agrega el estado que necesita su lógica:

```rust
pub struct PlanLocal {
    pub id: IdPlan,
    pub tipo: TipoPlan,
    pub proposito: PropositoPlan,
    pub prioridad: u8,
    pub participantes: Vec<IdFicha>,
    pub estado: EstadoPlan,
    pub bloqueo: Option<MotivoBloqueo>,
    /// Por qué existe este plan: el inicial o la transición que lo creó.
    pub origen: OrigenPlan,
    /// Lo que el jugador decidió dentro de este plan; muere con él.
    pub consignas: Vec<Consigna>,
    /// Oportunidades que el jugador ya respondió y no se repiten.
    pub respondidas: BTreeSet<ClaveOportunidad>,
}

pub enum OrigenPlan {
    Inicial,
    Transicion { desde: IdPlan, motivo: MotivoTransicion },
    Eleccion { oportunidad: ClaveOportunidad, opcion: Opcion },
}
```

Se usa un `enum` con `match`, no `dyn Trait`. Así se mantiene `Clone` y el
determinismo del encuentro (`avanzar` clona el estado como candidato), y se
sigue el estilo del resto del núcleo.

### 3.3 Lógica de un plan

Cada tipo de plan vive en su propio módulo, bajo `encuentros/planes/`:
`infiltrarse.rs`, `asaltar.rs`, `salir.rs`, `retirada.rs`, `vigilar.rs`,
`defender.rs` y `huir.rs`. Todos exponen las mismas tres funciones:

```rust
impl Encuentro {
    /// Qué comportamiento usa el plan este pulso y con qué papeles.
    fn decidir_<plan>(&mut self, plan: &PlanLocal, disponibles: &[IdFicha], rutas: &Rutas)
        -> Result<Decision, ErrorEncuentro>;
    /// Si según sus criterios hay que pasar a otro plan.
    fn transicion_<plan>(&self, plan: &PlanLocal) -> Option<Transicion>;
    /// Si hay algo que ofrecerle al jugador ahora (solo planes del grupo).
    fn oportunidad_<plan>(&self, plan: &PlanLocal) -> Option<Oportunidad>;
}

pub struct Decision {
    pub tipo: TipoComportamiento,
    pub papeles: BTreeMap<IdFicha, Papel>,
    pub inicio: Option<InicioCombate>,
}

pub struct Transicion {
    pub hacia: TipoPlan,
    pub motivo: MotivoTransicion,
    /// Si la transición se le ofrece al jugador en vez de tomarse sola.
    pub ofrecida: Option<Oportunidad>,
}
```

Se conservan los métodos `&mut self` de hoy, porque `decidir_combate` escribe
trazas y comportamientos. Separar «calcular» de «aplicar» queda para más
adelante si hace falta; no es necesario para este refactor.

`coordinar_planes` queda como un despachador:

```text
para cada plan activo, por prioridad:
    si transicion_<tipo>(plan) da Some(t):
        si t.ofrecida: registrar la oportunidad (ver 4) y no transicionar todavía
        si no: aplicar_transicion(plan, t)   // suspende o cumple el viejo, crea el nuevo
    decision = decidir_<tipo>(plan, disponibles, rutas)
    instanciar el comportamiento y asignar las direcciones (igual que hoy)
```

Los comportamientos (Juntos, Cargar, Escoltar, Perseguir, AlCaido, PorElJefe,
Explorar, ActuarSobreObjetivo, Evacuar) **no cambian**: son el repertorio que
los planes usan. Lo que cambia es quién decide cuándo usar cada uno.

### 3.4 Criterios de transición

Estos son los criterios iniciales: traducen el comportamiento de hoy. Cada uno
es un hecho que el plan lee.

| Desde | Hacia | Criterio | ¿Se ofrece al jugador? |
|---|---|---|---|
| `Infiltrarse` | `Asaltar` o `Retirada` | alarma: el grupo fue descubierto | **sí**: defenderse / ir por el objetivo / retirarse |
| `Infiltrarse` | `Salir` | lo buscado ya es suyo (sigue sin alarma: salida sigilosa) | no |
| `Emboscar` | `Asaltar` o `Retirada` | alarma: el grupo fue descubierto | **sí**: defenderse / ir por el objetivo / retirarse |
| `Emboscar` | `Asaltar` | reunidos en el mirador sin ser vistos | **sí**: escabullirse (sigue en `Emboscar`) / formar línea y cargar |
| `Emboscar` escabulléndose | `Asaltar` | alarma | no: van por el jefe (consigna heredada) |
| `Asaltar` | `Salir` | lo buscado ya es suyo y ningún rival le cierra el camino | no |
| `Salir` | `Asaltar` | rodeados: el rival cierra la salida | **sí**: abrirse paso / seguir saliendo |
| `Asaltar` | `Retirada` | el grupo se quiebra | no |
| cualquiera del grupo | `Retirada` | el jugador pide la retirada voluntaria (ver 8) | — |
| `Vigilar` | `Defender` | todos los guardias se enteraron (`TodosAvisados`) | no |
| `Defender` | `Huir` | quiebre de los defensores | no |

«Abrirse paso» deja de ser un flag: es estar en `Asaltar` con origen
`Eleccion`. El criterio `Asaltar → Salir` («ningún rival cierra el camino»)
reemplaza a `revisar_abrirse_paso`.

### 3.5 Qué pasa con cada flag

| Hoy | Después |
|---|---|
| `infiltrandose()` en rutas, rutina de guardias y elección de intentos | lo deciden `Infiltrarse` y `Vigilar`; los demás planes no lo consultan |
| `infiltrandose()` en percepción y alerta (conocimiento, vigilancia, postura) | se queda como **hecho**, renombrado a `alarma` (lo que el campamento sabe) |
| `perfil` | desaparece; cada plan sabe si usa el repertorio táctico |
| `plan_en_salida` | desaparece; existe el plan `Salir` |
| `retirando` | desaparece; existe el plan `Retirada` |
| `orden_carga` | consigna `Cargar` dentro de `Asaltar` |
| `abrirse_paso` | `Asaltar` con origen `Eleccion` |
| `bloqueado` por empate | el empate pasa a ser una oportunidad de `Asaltar`; `bloqueado` queda solo para fallas reales (sin progreso, presupuesto agotado) |
| `decision_evacuacion` | oportunidad de `Retirada` y `Salir` |
| `intento_vigia` antes que todo en `elegir_con` | papel `Vigia` que asigna `Vigilar`; `elegir_con` lo resuelve como cualquier papel |

## 4. Oportunidades de decisión

### 4.1 Modelo

```rust
pub struct Oportunidad {
    pub clave: ClaveOportunidad,      // situación + sujeto: no se repite si ya se respondió
    pub plan: IdPlan,
    pub situacion: Situacion,
    pub opciones: Vec<Opcion>,
}

pub enum Situacion {
    Descubiertos { por: IdFicha },
    Rodeados,
    Empate,                      // hoy `Inactividad` (contrato 13, §24)
    GuardiaAlPaso { guardia: IdFicha },
    EvacuacionIncompleta { caidos: Vec<IdFicha> },
}

pub enum Opcion {
    DejarDecidir,                // el plan sigue con su propio criterio
    Cargar,
    Retirarse,
    AbrirsePaso,
    SeguirSaliendo,
    Derribar { guardia: IdFicha },
    PasarDeLargo { guardia: IdFicha },
    Auxiliar,
    Abandonar,
}
```

- **Quién la emite.** Las oportunidades las emiten los planes del grupo: o la
  transición (`Transicion.ofrecida`) o `oportunidad_<plan>`. Se evalúan **al
  final del pulso**, con el estado ya confirmado.
- **Pausa.** Con una oportunidad pendiente (`Encuentro.oportunidad: Option<…>`),
  `avanzar` se niega, igual que hoy con `decision_evacuacion`. Hay una sola
  pendiente a la vez. Si en el mismo pulso surgen varias, se ofrece la del plan
  de mayor prioridad y las demás se vuelven a evaluar en el pulso siguiente.
- **Elegir.** `Encuentro::elegir(opcion)`:
  1. valida que la opción esté entre las ofrecidas;
  2. si la opción es una transición, la aplica (con origen `Eleccion`); si es
     un detalle interno, agrega la consigna al plan;
  3. marca la clave como respondida en el plan;
  4. emite `Suceso::Eleccion { situacion, opcion }`, que va al registro, al
     encuadre y a la crónica. Así queda resuelto lo de no saber qué tecla entró.
- **No repetir.** Cada plan guarda las claves que ya respondió y no vuelve a
  ofrecerlas. Por ejemplo, si el jugador eligió pasar de largo al guardia
  Qasim, no se le vuelve a preguntar por Qasim en ese plan. Si cambia el plan,
  la memoria cambia con él.
- **Dejar decidir.** Toda oportunidad incluye `DejarDecidir`, salvo las que no
  tienen un criterio automático (la evacuación incompleta). Elegirla deja la
  decisión al plan, sin consigna.

### 4.2 Ejemplo dentro de un plan: derribar a un guardia

`Infiltrarse` ofrece `GuardiaAlPaso { guardia }` cuando se cumplen dos cosas:

- la mejor ruta sigilosa hacia el objetivo cuesta demasiado por culpa de ese
  guardia (su cono domina el costo, `COSTO_VISTO`) o lo obliga a esperar
  muchos pulsos;
- alguien del grupo puede llegar a su espalda sin entrar en ningún cono previsto.

Las opciones son `Derribar`, `PasarDeLargo` y `DejarDecidir`.

- **`Derribar`** agrega la consigna `Derribar { guardia }`. Mientras siga en
  pie, el plan asigna a quien llega antes sin ser visto un comportamiento nuevo,
  `Derribar`: acercarse por el ángulo muerto y golpear con sorpresa. El riesgo
  es real: el golpe hace ruido, otro guardia puede verlo, y si el derribado no
  cae, grita.
- **`PasarDeLargo`** deja la ruta sigilosa como está.

Esto requiere reglas que hoy no existen: el golpe sorpresa y que un golpe no
dé la alarma por sí solo, sino por ruido o por testigos (hoy cualquier golpe
entre bandos da la alarma). Esas reglas se diseñan aparte (etapa 5). El modelo
de oportunidades y consignas no depende de ellas.

### 4.3 App y terminal

- **Intenciones.** Un único `IntencionFrontend::ElegirEncuentro { id, paso, opcion: usize }`
  reemplaza a `RetirarEncuentro`, `OrdenarCargaEncuentro`,
  `ConfirmarAbandonoEncuentro` y `ReanudarEncuentro`. El "sin avance" también
  es una oportunidad, con la opción "Reintentar".
- **Vista.** `VistaEncuentro.decision: Option<DecisionVisible { texto, opciones: Vec<String>, por_defecto }>`
  reemplaza a `puede_retirar`, `pausa_decision`, `empate` y
  `evacuacion_pendiente`. El texto y los rótulos se arman en la app.
- **Terminal.** Muestra el texto y las opciones numeradas. Con los dígitos se
  elige una opción y con Enter, la opción por defecto. La terminal no sabe qué
  situación es, así que agregar una oportunidad nueva no la toca.

## 5. Trazas y registro

- **`Traza::Transicion { plan, desde, hacia, motivo }`.** El registro de
  combate muestra la transición y el plan activo de cada bando en la cabecera
  de cada pulso.
- **`Suceso::Oportunidad` y `Suceso::Eleccion`.** El registro dice qué se
  ofreció y qué se eligió.
- **Lo que se borra.** Las líneas de registro que hoy dependen de flags
  («El grupo se retira.», «El grupo se abre paso peleando.») se reemplazan por
  el nombre del plan activo.

## 6. Etapas de implementación

Cada etapa deja todos los tests pasando y se puede probar jugando.

1. **Despachador sin cambiar comportamiento.**
   - Crear `planes/` con un módulo por tipo y `match` en `coordinar_planes`.
   - Los tipos nuevos se asignan con las mismas condiciones de hoy: por ejemplo,
     `Infiltrarse` mientras no haya alarma y `Salir` en condición de salida.
     Cada `decidir_<plan>` llama a lo que hoy decide en ese caso.
   - Los tests actuales no cambian. Esta etapa solo mueve código.
2. **Transiciones explícitas.**
   - Los criterios de 3.4 crean y suspenden planes, en vez de recalcularse cada pulso.
   - Desaparecen `plan_en_salida`, `retirando`, `abrirse_paso` y `orden_carga`.
   - `infiltrandose()` queda solo como el hecho `alarma`.
   - Se agrega la traza de transición.
   - Los tests que fijan flags a mano se reescriben para crear el plan
     correspondiente.
3. **Oportunidades.**
   - Modelo de 4.1, `elegir`, suceso, vista y terminal.
   - Migrar el empate y la evacuación.
   - Agregar `Descubiertos` (transición ofrecida) y `Rodeados`.
4. **Sistema táctico por defecto.** `Asaltar` y `Defender` en todos los
   escenarios; se borra el perfil genérico. Es el tema ya acordado; con los
   planes armados consiste en elegir el plan inicial por escenario.
   - **Hecho (2026-12-08).** Se borró `PerfilCombate`: todo encuentro usa el
     repertorio, la ubicación, el temple y la resolución de golpes con apoyo e
     impulso. No queda rama genérica en `resolver_golpes`, `decidir_combate`,
     planes ni encuadre.
   - Al probar todos los escenarios con alturas apareció una diferencia entre
     el evaluador y las reglas: el evaluador contaba un paso de escalera como
     contacto, pero para golpear o recoger hay que estar al mismo nivel. Ahora
     el evaluador, el mapa de peligro y «al caído» usan `contactos` (vecinas
     en contacto real) y la carga cuya línea no entra adelante sigue en
     columna, como ya decía `adelantar`.
   - Quedan dos límites previos a esta etapa: en Palacio 3 contra 1, algunas
     semillas terminan en sin avance (bloqueo 6) y DosAlturas no genera con
     3 defensores (`PerfilNoCabe`).
5. **Primera oportunidad dentro de un plan.** `GuardiaAlPaso` con
   `Derribar`/`PasarDeLargo`, junto con el diseño de mecánicas del golpe
   sorpresa y de la alarma por ruido o testigos.

Las etapas 1 y 2 son el refactor en sí. La 3 cumple lo que motivó esta
revisión. La 4 y la 5 son contenido nuevo apoyado en esta base.

## 7. Riesgos

- **Presupuesto de dirección.** Las transiciones consumen transiciones de
  dirección (`consumir_transicion`). Hay que limitar a una transición por plan
  y por pulso para no entrar en ciclos (Salir → Asaltar → Salir en el mismo pulso).
- **Oscilación entre planes.** Salir ↔ Asaltar puede alternar si «rodeados» y
  «camino libre» se tocan. Los dos criterios necesitan histéresis: entrar a
  Asaltar exige que el rival cierre la salida; volver a Salir exige que ya no
  haya rival en contacto ni cerrando la ruta durante N pulsos.
- **Tests.** Muchos tests arman situaciones fijando flags (`alarma = true`,
  `alerta`, `cautivo = false`). En la etapa 2 hay que darles constructores que
  armen el plan correspondiente (por ejemplo, `rescatado_entre_guardias` ya en
  `Salir`).
- **Perfil genérico.** Resuelto en la etapa 4: ya no existe.

## 8. Decisiones tomadas (2026-12-08)

1. **No hay retirada en cualquier momento.** Se quita la tecla R siempre
   disponible. La retirada es una opción más de las oportunidades que la
   ofrecen (descubiertos, empate, sin avance).
2. **Toda oportunidad pausa el encuentro** hasta que el jugador elija.
3. **Entrar abiertamente o infiltrarse** se decidirá en una futura fase de
   planear el ataque, antes de acercarse al lugar. Hasta entonces, el plan
   inicial sale del escenario: `Infiltrarse` si hay guardias apostados y
   `Asaltar` si no.
4. **No toda decisión es un cambio de plan.** Derribar a un guardia es una
   consigna dentro de `Infiltrarse`: si lo bajan sin dar la alarma, siguen
   infiltrándose. Es el caso de la sección 4.2 y queda para la etapa 5.
5. **Atacar a alguien tiene su propio plan: `Emboscar`** (2026-12-08). Si la
   misión es matar a alguien y hay guardias, se entra en silencio, pero no
   directo al objetivo: primero a un mirador.
   - **Mirador.** Tiene que ser una casilla a la que el grupo llega sin ser
     visto, donde puede esperar sin que lo vean y con lugar para todos
     (radio 2). Entre esas se prefiere, en orden: ver al objetivo, quedar fuera
     del alcance de la vista de cada guardia, que el camino derecho hasta el
     objetivo cruce lo menos posible lo que vigilan (llegarle por la espalda o
     un costado) y estar más cerca del objetivo.
     Una vez elegido, el grupo sabe dónde está el objetivo aunque lo pierda de
     vista.
   - **En el mirador**, el plan ofrece dos caminos:
     - «Escabullirse hasta el objetivo»: es una consigna dentro de `Emboscar`,
       no un cambio de plan. Cada uno va sin ser visto a una casilla junto al
       objetivo y lo ataca al llegar. Si los descubren en el camino, quedan
       cerca y rodeados. Con la alarma pasan a `Asaltar` con la consigna
       `PorElJefe` y no se vuelve a preguntar. *PLAN-2026-093, 4.4:* la
       consigna `PorElJefe` se borró; la opción y la alarma pasan al plan
       `PorElObjetivo`.
     - «Formar línea y cargar»: consigna `Arrimarse` dentro de `Emboscar`.
       La línea se arrima sin ser vista a dos casillas del enemigo más
       cercano al que puede llegar sin quedar a la vista (si no hay, del más
       cercano); los que llegan esperan a los demás. Con todos en su lugar, o
       si los ven antes, pasa a `Asaltar` con la consigna `Cargar`. Marchar
       en bloque a cielo abierto desde el mirador (diez casillas) los hacía
       ver a seis u ocho casillas: perdían la sorpresa, se les agotaba la
       carga antes del choque y la banda contracargaba.
   - **Silencio según el plan.** El grupo esquiva los conos y evita entrar en
     alerta mientras su plan es sigiloso (`Infiltrarse`, `Emboscar`, `Salir` y
     `Retirada`) y nadie dio la alarma. Al lanzarse, va abiertamente. Los
     guardias se enteran cuando lo ven o con el primer golpe.
   - **Con una orden de cargar**, ir por el jefe cede, igual que «Juntos»:
     la orden del jugador se respeta aunque el jefe quede expuesto.
   - **Un cambio de plan puede dejar consignas** al plan nuevo (`Cambio::consignas`).
- **La alarma se da gritando, guardia por guardia.** `alarma` dice que algún
  guardia descubrió al grupo; `enterados` dice quiénes lo saben. El que
  descubre (por verlo o por recibir un golpe) se entera y grita en ese mismo
  pulso. El grito llega hasta `ALCANCE_GRITO` (8) casillas, como un ruido, y
  las puertas cerradas lo apagan. Los que lo oyen se enteran, pero recién
  gritan en el pulso siguiente: la alarma se propaga a un pulso por salto.
  Mientras haya guardias sin enterarse, `Vigilar` sigue: los que no saben
  siguen su rutina y mirando, y los que saben pelean. Un guardia que sabe y
  no tiene compañeros que lo oigan va a buscarlos (papel `Avisar`). Si el grupo
  baja a un guardia aislado antes de que llegue a avisar, el resto no se
  entera. Cuando saben todos, `Vigilar` pasa a `Defender`. Solo los
  enterados ven al grupo (conocimiento y percepción por guardia).
- **Sin vista alrededor.** El guardia solo ve dentro de su cono; ni siquiera
  ve la casilla pegada a su espalda. Se lo puede atacar por detrás.
- **Solo reacciona quien ya está peleando.** El golpe de reacción (al que
  se mueve en contacto) lo da un guardia que se enteró, o el grupo cuando
  ya no está en silencio. Un guardia desprevenido no ve venir a nadie, y el
  grupo que se infiltra no se delata pegándole al que pasa.
- **En el mirador** basta con que todos estén a no más de 2 casillas de él y
  donde nadie vigilará; no hace falta que cada uno llegue a su casilla (en un
  pasillo, el último no siempre puede pasar).
- **Auxiliar a los caídos** se ofrece solo si queda adentro alguien que pueda
  hacerlo. Con todos afuera, la única opción es dejarlos atrás: antes,
  auxiliar volvía a preguntar sin fin.
- **Descubiertos (2026-12-08, segunda prueba).** Al ser descubiertos el plan
  ofrece «hacerse fuertes y defenderse», «ir por el objetivo» y «retirarse»
  (ya no «cargar» ni «que decidan ellos»: la carga se iba contra el jefe en
  otra sala con los rivales pegados).
  - Defenderse: `Asaltar` con la consigna `Resistir`. El grupo se cierra en
    línea en el mejor lugar que tiene (`Juntos`, vengan o no a buscarlos y
    aunque sean más) y no carga ni va por el jefe. Termina cuando el rival se
    quiebra o cuando el jugador responde un empate.
  - Ir por el objetivo: en una misión de matar, `Asaltar` con `PorElJefe` (el
    jefe de la banda es el objetivo); en un robo o un rescate, `Asaltar` con
    `AlObjetivo`: van derecho por lo que vinieron a buscar. *PLAN-2026-093:*
    las dos son el plan `PorElObjetivo`.
- **Un desprevenido no se defiende.** El golpe a un guardia que no se enteró
  ignora su defensa y el apoyo de sus compañeros.
- **La pisada.** Quien da un paso y queda pegado a un guardia que no se enteró
  puede delatarse: un d20 de 18 o más (15 %) y el guardia los descubre. Se
  presenta en dos tiempos: el paso en silencio y, después de una pausa, si lo
  oyó.
- **Las órdenes de atacar ya no se cumplen solo por estar en contacto.** Se
  cumplen al lanzarse; si ya pelean cuerpo a cuerpo y la orden no puede
  lanzarse, recién entonces se da por cumplida.
- **Una carga va contra un blanco:** el rival al que la línea llega primero.
  Primero las casillas junto a él; quien no entra, contra otro.
- **El choque dura lo suyo.** Al chocar, una carga o un asalto tiene al menos
  el combustible del choque aunque la aproximación se haya alargado (antes
  se agotaba en el mismo pulso del choque).
- **Nadie se suelta de un rival para ir por el jefe, salvo por orden.** Con
  el jefe expuesto, van los que están libres; los trabados siguen peleando.
- **Quien no pelea no golpea al paso (2026-12-08, tercera prueba).** Una
  sola regla, `peleando`: el grupo pelea cuando dejó de esconderse; un
  defensor, cuando se enteró. Solo quien pelea reacciona y solo quien pelea
  ataca al rival que tiene al lado (`atacar_en_contacto`, que ahora usan
  también el recuperador y la evacuación). Antes, el recuperador infiltrado
  atacaba al guardia desprevenido junto al que pasaba.
- **Pelear.** Comportamiento de combate para cuando ya están trabados (pegados
  a un rival que pelea): formar o reunirse para cargar obligaría a soltarse y
  comerse las reacciones. Va en el repertorio después de *Perseguir* y antes
  de *Juntos* y *Cargar*.
  - El trabado no se mueve: golpea al rival a mano más herido; entre iguales,
    al que más de los nuestros tiene encima y menos de los suyos al lado.
  - El libre va a la casilla de ataque que más rinde: la que alcanza antes,
    descontando cada ventaja sobre ese rival (herido, o ya trabado con uno de
    los nuestros: sumarse cubre al compañero) y sumando cada rival de más que
    la tiene encima.
  - Mientras dura, el bando vuelve a decidir cada pulso: si aparece un caído
    que levantar, el jefe a mano o un rival que huye, lo toma. No se agota.
  - Sigue mientras el rival esté a un paso: un empujón que los separa no la
    termina. No interrumpe una carga o una línea que ya chocó: esas terminan
    con su desenlace.
- **Al caído lo levanta un libre.** El portador sale de los que no están
  trabados; antes podía ser uno que estaba peleando, que al soltarse se comía
  las reacciones.
- **Ubicar a los rivales (2026-12-08, cuarta prueba).** Saber que hay
  enemigos no es saber dónde están (`encuentros/ubicacion.rs`). Cada ficha
  ubica a un rival después de verlo un pulso entero: lo que ve al cierre de
  un pulso y ya veía al cierre del anterior. Quien los ve venir de lejos ya
  los ubicó al llegar; a quien lo sorprenden, o se entera por un grito, le
  lleva un pulso. No es una bonificación de la emboscada: vale para
  cualquier ficha de cualquier bando que se encuentre a alguien de golpe.
  - Nadie golpea a un rival que no ubicó: ese pulso se le va en ubicarlo.
  - Nadie se defiende de un atacante que no ubicó (sin defensa ni apoyo).
    Reemplaza la regla del desprevenido: un guardia que no se enteró no
    ubicó a nadie.
  - Solo se reacciona contra quien se ubicó.
  - Moverse sí se puede. Se probó que el desorientado también perdiera el
    movimiento: la escolta del rescate se frenaba cada vez que aparecían sus
    perseguidores y los rescates exitosos bajaban de 10 a 4 de 20.
  - Quien busca a un rival se ve con un «?» amarillo.
- **La decisión espera a que se vea el pulso.** La terminal sigue
  presentando el pulso que trajo la decisión (la alarma, el golpe) y recién
  al terminar ofrece las opciones; Enter adelanta la presentación.
- **Con el jugador caído decide el plan.** Si el personaje del jugador (el
  líder del grupo) está incapacitado, la oportunidad se responde sola con la
  opción por defecto. Si salió a salvo sigue decidiendo por los de adentro.
- **Sin paso oculto (2026-12-09, pedido del usuario).** Con los puestos
  sacados del terreno (etapa 3 de la
  [generación por tipo](./15-generacion-de-escenarios-por-tipo.md)), a veces
  no hay forma de llegar sin ser visto. En el bosque, tres guardias forman
  una franja; la ruta sigilosa encontraba un hueco «más allá del horizonte»
  (donde se supone que nadie vigila) que se cerraba al acercarse, y el grupo
  iba y venía al ritmo de la ronda sin terminar nunca.
  - **Avance.** `Infiltrarse` y `Emboscar` miden si se acercan a su meta: lo
    que vinieron a buscar (`Infiltrarse`), el mirador (`Emboscar`), el
    objetivo (escabulléndose) o el enemigo más cercano (arrimándose).
    Avanzan si el más cercano de ellos queda a menos pasos de la meta que
    nunca antes en el plan. Los pasos se cuentan por el terreno que el grupo
    conoce, el mismo de sus rutas.
  - **Explorando también se mide (2026-12-09, plan 063).** Mientras no
    saben dónde está lo buscado, la meta es la frontera hacia donde va cada
    explorador, que la conserva hasta descubrirla. Cambiar de frontera
    (porque descubrieron la anterior) es avanzar, y se vuelve a medir desde
    ahí. Antes no se medía: en el palacio, la cámara del tesoro solo se abría
    desde la sala de honor, donde estaban los guardias, y el grupo se quedaba
    quieto en el patio hasta caer en «no consigue avanzar».
  - **Esperar la oportunidad.** Mientras no avanzan siguen sus rutas
    sigilosas, que ya esperan a que pase una ronda. El plazo es una vuelta
    de la ronda más larga que ven: las rutinas se repiten, así que una
    segunda vuelta no trae nada nuevo. Con guardias sin disciplina a la
    vista, la espera es más larga (contrato 15, 4.13).
    Sin rondas, el plazo mínimo (`ESPERA_MINIMA`): el grupo se arrima lo más
    que puede sin ser visto y ahí decide. El escenario empieza igual, sin
    alarma: el jugador primero ve el lugar.
  - **La decisión** (`Situacion::SinPasoOculto`), una vez por plan:
    - «Formar línea y cargar» (`Cargar`): la consigna `Arrimarse`, ahora
      también de `Infiltrarse`. La línea se pone fuera de la vista a dos
      casillas del enemigo más cercano y carga desde ahí; si los ven antes, o
      si no pueden arrimarse más sin ser vistos, cargan desde donde estén.
    - «A la carrera» (`PorElObjetivo`): matar es correr al jefe y matarlo
      antes de que lo protejan (`PorElJefe`); robar o rescatar es ir derecho
      a lo buscado (`AlObjetivo`) y salir lo más rápido posible.
      *PLAN-2026-093:* las dos son el plan `PorElObjetivo`; va uno solo, el de
      menos riesgo, y los demás retienen a los enemigos sueltos.
    - «Retirarse».
  - **Arrimándose ya decidieron:** si no avanzan en el plazo, cargan desde
    donde están, sin volver a preguntar.
  - **No se exponen (2026-12-09, etapa 4).** La ruta sigilosa sigue
    eligiendo el camino más barato, pero su primer paso no entra en la vista
    de un guardia que conocen ni abre una puerta que alguno de ellos oiría
    (`RUIDO_PUERTA`), si pueden quedarse escondidos donde están. Sin paso
    oculto esperan escondidos, y al vencer el plazo decide el jugador; antes
    cruzaban igual cuando todo camino pasaba por una mirada.
  - **Lo que vigilan siempre y lo que no vigilan nunca.** La previsión sigue
    a los guardias hasta que todos vuelven a su rutina (un distraído, uno
    que fue a ver un ruido) y una vuelta más de la ronda más larga. Más allá
    del horizonte cuenta lo que vigilan durante todo un horizonte ya de
    vuelta en su rutina; un distraído al empezar la previsión no borra lo que
    vigila siempre. El mirador y los lugares de la línea están a salvo si
    nadie los vigila nunca en ese recorrido, no solo en el horizonte.
  - **Esperar no es atascarse.** Mientras esperan la oportunidad (con meta,
    dentro del plazo, o vencido sin decisión todavía) no corre la cuenta de
    pulsos sin progreso (contrato 13, 6).
  - **La escolta no se le para delante al evacuado (2026-12-14).** La
    escolta se pone al lado del protegido, fuera de la casilla adonde él va.
    Esa casilla salía de las rutas que el plan calcula al decidir, pero el
    evacuado no decide con el plan: calcula su ruta él mismo. Sin esas
    rutas, la escolta lo creía quieto y se quedaba donde estaba, aunque
    fuera justo su próximo paso. En un pasillo de dos casillas del palacio
    de Zahrim, Rima esperó así a Nadin 90 pulsos. Ahora, si el protegido no
    tiene rutas del plan, la escolta usa las que él mismo calcula.
  - **Sin camino oculto también es esperar (2026-12-14, pedido del
    usuario).** El algoritmo no puede saber si se va a abrir un hueco: lo
    que puede es esperar un tiempo limitado y después decidir. Dos cosas
    detenían ese reloj, y el grupo esperaba para siempre (el rescate de
    Rima en el palacio de Zahrim, con el barrio viejo nuevo del plan 075):
    - Si no hay ningún camino oculto hasta la meta, el avance ya no se
      reinicia: el plazo sigue corriendo, igual que cuando el camino existe
      pero no se acorta. Esperar la oportunidad ya no pide tener meta.
    - Quien espera escondido su oportunidad no queda bloqueado por «sin
      ruta»: el plan sigue activo y mide su avance. Antes, al quedar
      bloqueado, dejaba de medir y el plazo no vencía nunca.
    - Al vencer el plazo, la decisión es la de siempre: cargar, a la
      carrera o retirarse.
  - **Liberado el cautivo con la alarma dada** (`Situacion::Liberado`),
    `Salir` pregunta una vez: «hacerse fuertes con él» (`Defenderse`:
    `Asaltar` con `Resistir` y `AbrirsePaso`; se cierran en el mejor lugar
    que tengan, como un paso angosto, y salen cuando nadie les cierra el
    camino) o «salir corriendo» (`SeguirSaliendo`).
  - **Los sirvientes también gritan (plan 068).** Un presente (un sirviente
    que no pelea) que ve al grupo se entera y grita como un guardia, y los
    que lo oyen se enteran. Él no pelea: huye y sale del lugar
    ([contrato 15, 4.14](./15-generacion-de-escenarios-por-tipo.md)).
  - **Salir en silencio (2026-12-09, plan 063).** Con lo buscado en la mano
    y sin alarma, `Salir` también mide su avance, con la entrada como meta, y
    espera la oportunidad igual que al entrar. Si vence el plazo sin paso
    oculto, pregunta (`SinPasoOculto`) una vez:
    - «Salir a la carrera» (`SeguirSaliendo`): la consigna `ALaCarrera`
      termina el silencio y van derecho a la salida;
    - «Esperar otra vuelta» (`Esperar`): vuelve a medir desde cero y, si
      tampoco hay paso, se pregunta de nuevo.
    En el palacio, el grupo que robaba la copa quedaba encerrado en la
    cámara: la única salida pasaba por la vista de un guardia, y la ruta
    sigilosa esperaba para siempre.

## 9. Errores registrados para mirar después

- **El grupo se traba en la ciudad antes de llegar al recinto (registrado el
  2026-12-26).** Al usuario le pasó varias veces; no es grave.
  - En el robo del palacio del 2026-12-26 (registro
    `encuentro-1798325915-16.log`), el grupo entró por el este de la ciudad.
    Recorrió casas y un callejón cerca de (36,11–14), y esperó entre los
    pulsos 13 y 20, a unas 16 columnas del palacio. En el pulso 20 llegó
    «sin paso oculto» y el jugador tuvo que decidir.
  - La hipótesis del usuario: «simplemente no encontraron un buen camino y se
    hartaron de esperar. Entonces me pidieron que decida».
  - Lo que se vio en el registro: cerca había un vecino que caminaba hacia
    ellos, y gente en los techos. No está confirmado que sea la causa.
  - Por dónde empezar: en la calle, verlos no da la alarma, salvo que los
    guardias desconfíen del grupo (`alarma_en`). Hay que ver si en esa
    partida desconfiaban, o si las rutas sigilosas igual evitan las miradas
    en la calle.
