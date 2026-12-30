# Comportamientos como unidad de decisión, mapa de peligro y temple

| Campo | Valor |
|---|---|
| Estado | Implementado en código (PLAN-2026-058, bloques 1 a 6); pendiente de la prueba jugable |
| Versión | 0.3 |
| Fecha | 2026-12-06 |
| Mecánicas | [Combate: comportamientos, mapa de peligro y temple](../../diseno/combate-comportamientos-peligro-y-temple.md), versión 0.2 |
| Ejecución | [PLAN-2026-058](../../planes/pendientes/2026-12-05-58-combate-comportamientos-peligro-y-temple.md) |


> **Aviso (2026-12-19).** La etapa 6 del refactor en capas
> ([contrato 16](./16-combate-refactor-en-capas.md), sección 4.9) cambió cómo
> los comportamientos proponen acciones. Ahora dan encargos, y un reparto
> por bando decide el movimiento de cada uno. Lo que este contrato dice sobre
> cómo cada participante elige su casilla ya no está vigente. La
> actualización completa se hace en la etapa 7.

## 1. Autoridad y alcance

Este contrato traduce el diseño de mecánicas a código. Modifica el
[contrato 12](./12-base-espacial-y-planes-encuentros.md) en dos partes:

- **Sustituye** el modelo de comportamientos de su sección 8 y del
  complemento 053. El comportamiento pasa a ser la unidad de decisión que el
  plan elige y que propone las acciones de sus participantes. Esta sustitución
  se aplica a **todos** los encuentros.
- **Agrega** el perfil táctico: comportamientos de combate, mapa de peligro,
  notas tácticas, resultados de golpe con ceder, temple y encuadres. El perfil
  se activa al iniciar **Atacar** con escenario `Campamento` y queda fijo
  durante el encuentro.

Se conservan el espacio XYZ, la generación, los tipos de plan, las
prioridades, el pulso simultáneo con confirmación atómica, el presupuesto de
dirección, las puertas, la evacuación y el cierre causal.

Fuera del perfil, los encuentros (Gorun, el rescate de Tamin, la copa, el
palacio y los demás escenarios) deben comportarse exactamente igual que hoy.
La sustitución del modelo de comportamientos es un cambio de estructura, no
de reglas, para ellos.

No se agregan crates ni dependencias. No cambian el formato RON ni la API de
Lua. No hace falta contenido nuevo: la Característica existente `orgulloso`
se usa como modificador opcional del temple.

### Punto de partida

El código parte del commit `070cec1`. El prototipo de amenaza, cobertura y
apertura del 2026-12-04 se descartó sin integrarse. Su respaldo completo está
en la carpeta local ignorada por git
`ignorethisverylonglynamedfolderpleasebecauseithasthingsthatshouldnotbepushtogit/respaldo-prototipo-combate-posicional-2026-12-05/`.

De ese prototipo se recupera una sola idea, reescrita aquí: separar de
`mapa_rutas` la construcción de la escena conocida por un participante
(`escena_conocida_por`), para que el mapa de peligro respete el mismo
conocimiento que la navegación.

### Cómo funcionan hoy los comportamientos

Conviene dejarlo escrito, porque es lo que cambia:

1. `coordinar_planes` asigna a cada ficha un `RolEncuentro` (Actuante,
   Auxiliador, Evacuado, Oponente) y un `Cometido`.
2. `elegir(i)` decide la acción de cada ficha con funciones fijas según el
   propósito del plan: evacuar, explorar, recuperar o combatir.
3. `resolver` sobrescribe el `Cometido` según la acción elegida.
4. `preparar_comportamientos` crea o reutiliza un `ComportamientoActivo` **de
   una sola ficha**, deduciendo su destino y referencias a partir de la
   acción ya elegida.
5. `registrar_direccion` actualiza estados, pulsos y resultados.

Es decir: hoy el comportamiento **registra** lo que la ficha ya decidió. Con
este contrato el comportamiento **decide**.

## 2. Módulos y responsabilidades

| Ubicación | Responsabilidad |
|---|---|
| `core::encuentros::planes` | Cada plan elige su comportamiento y asigna papeles. Reemplaza la asignación de roles y cometidos. |
| `core::encuentros::comportamientos` | Repertorio, tipos de papel y propuesta de acciones por papel. Los genéricos se traducen desde las funciones actuales sin cambiar su lógica. |
| `core::encuentros::combate` (nuevo) | Los cuatro comportamientos de combate: imaginar, fases, combustible, ejecución y desenlaces. |
| `core::encuentros::seguimiento` | Ciclo de vida de las instancias, estados, pulsos, resultados y sucesos de dirección. Pierde la deducción posterior de destinos. |
| `core::encuentros::notas` (nuevo) | Notas tácticas `Paso` y `Rodeo`: tipos, generación y validación. |
| `core::encuentros::peligro` (nuevo) | Mapa de peligro de un bando. Funciones puras sobre una instantánea. |
| `core::encuentros::temple` (nuevo) | Chequeos, cadena de dudas y quiebre. |
| `core::encuentros::espacio` | Se agrega `escena_conocida_por`. Sin cambios de reglas. |
| `core::encuentros::generacion` | Corrige los espacios del campamento y emite sus notas. |
| `core::encuentros` (`mod.rs`) | Estado del perfil, resultados de golpe del perfil, aplicación de `Cede` y sucesos nuevos. |
| `core::encuentros::resultado` | Marca `rival_disperso` en el resultado. |
| `app::sesion::ataque` | Activa el perfil, redacta encuadres y textos, mapea el cierre. |
| `app::encuentro` | Tipos públicos del encuadre, la postura y los comportamientos visibles. |
| `terminal::encuentro` y `terminal::interfaz` | Pausas por importancia, foco, línea de comportamientos, postura y capa de desarrollo del peligro. |

Ningún tipo de dirección (`Cometido`, `RolEncuentro`, `ComportamientoActivo`,
`DireccionFicha`) se usa fuera del núcleo. El cambio de modelo no afecta la
fachada de la app ni la terminal.

## 3. Modelo de comportamientos

### Repertorio

```rust
pub enum TipoComportamiento {
    // Genéricos, traducidos desde las funciones actuales.
    Explorar,
    Combatir,
    ActuarSobreObjetivo,
    Evacuar,
    Esperar,
    // De combate, solo en el perfil táctico.
    Juntos,
    Cargar,
    AlCaido,
    PorElJefe,
    // Forzado por el quiebre de los defensores.
    Huir,
}
```

| Tipo | Origen | Qué hace cada participante |
|---|---|---|
| `Explorar` | `comportamiento_explorar` y `frontera_exploracion` | Va a la frontera conocida más cercana, conservando su destino hasta descubrirla o perder la ruta. |
| `Combatir` | `comportamiento_combatir` | Ataca al rival observable más cercano en contacto, o se acerca a él. |
| `ActuarSobreObjetivo` | `comportamiento_recuperar` | Se acerca al cautivo o al botín, libera o toma, y ataca a un rival en contacto si lo traba. |
| `Evacuar` | `comportamiento_evacuar` y la asignación de auxiliadores | Los portadores recogen a su herido asignado; todos van a la salida y salen. |
| `Esperar` | Sin propósito activo | Espera. |
| `Juntos`, `Cargar`, `AlCaido`, `PorElJefe` | Nuevos | Ver sección 6. |
| `Huir` | Nuevo | Va al borde del escenario con mayor llegada rival y lo abandona. |

### Papeles

```rust
pub enum Papel {
    Explorador,
    Combatiente,
    Recuperador,
    Portador(IdFicha),   // reemplaza RolEncuentro::Auxiliador
    Evacuado,
    Espera,
    Linea(Posicion),
    Apoyo(Posicion),
    Carga { blanco: IdFicha, impulso: bool },
    Cubridor(Posicion),
    Asalto { jefe: IdFicha },
    Huida,
}
```

`Papel` reemplaza a `RolEncuentro` y a `Cometido`, que se eliminan.

### Instancia

```rust
pub struct ComportamientoActivo {
    pub id: IdComportamiento,
    pub plan: IdPlan,
    pub tipo: TipoComportamiento,
    pub participantes: Vec<IdFicha>,
    pub papeles: BTreeMap<IdFicha, Papel>,
    pub motivo: Option<MotivoComportamiento>,
    pub fase: FaseComportamiento,          // Unica | Tension | Choque
    pub combustible: Option<u8>,           // None en los genéricos
    pub desenlace: Option<DesenlaceComportamiento>,
    pub destinos: BTreeMap<IdFicha, Posicion>,
    pub referencias: BTreeMap<IdFicha, Vec<IdFicha>>,
    pub estado: EstadoComportamiento,
    pub bloqueo: Option<MotivoBloqueo>,
    pub pulsos: u64,
    pub ultimo_pulso: Option<u64>,
    pub pulsos_sin_progreso: u8,
    pub resultados: Vec<Suceso>,
    pub medir: u8,                          // pulsos de medición restantes de Cargar
    pub respondida: Option<IdComportamiento>,
}

pub struct DireccionFicha {
    pub id: IdComportamiento,
    pub plan: IdPlan,
    pub papel: Papel,
    pub bloqueo: Option<MotivoBloqueo>,
    /// Clase de la última acción propuesta. Reemplaza la sobrescritura del cometido.
    pub accion: Option<ClaseAccion>,
}

pub enum ClaseAccion { Moverse, Atacar, ActuarSobreObjetivo, Recoger, Salir, Puerta, Esperar }
```

`EstadoComportamiento` conserva sus seis valores: Activo, Suspendido,
Bloqueado, Cumplido, Interrumpido y Cancelado.

### Secuencia del pulso

1. **Decidir** (`planes`). En orden de prioridad, cada plan con participantes
   disponibles conserva su comportamiento o elige otro (ver reglas abajo).
   Asigna papeles y escribe `DireccionFicha`.
2. **Proponer** (`comportamientos` y `combate`). `elegir(i)` toma el papel de
   la ficha y devuelve su `Intento`. Una interacción con puerta solicitada se
   sigue ejecutando antes que el papel, como hoy. Se escribe
   `DireccionFicha::accion`.
3. **Resolver.** Sin cambios fuera del perfil. En el perfil, con los
   resultados de golpe de la sección 7. Cada casilla la toma un solo
   aspirante: el primero en prioridad que la quiere; si ese no puede moverse
   (la casilla a la que va no se libera), la toma el siguiente que la quiere y
   sí puede. Así un cruce posible entre compañeros no se pierde porque un
   tercero de más prioridad quería la misma casilla (2026-12-09, etapa 4 de
   la generación por tipo: guardias que se apartan y vuelven quedaban
   trabados para siempre).
4. **Registrar** (`seguimiento`). Estados, pulsos, resultados, fases,
   combustible, desenlaces y sucesos de dirección.

`preparar_comportamientos` desaparece: la instancia ya existe desde el paso 1
y conoce sus destinos porque los asignó.

### Reglas de decisión del plan

| Situación del plan | Comportamiento |
|---|---|
| Plan de retirada, o misión en condición de salida (objetivo muerto, botín tomado, cautivo liberado) | `Evacuar`, con la misma asignación de portadores de hoy. |
| Plan de oposición con su bando quebrado | `Huir`. |
| Perfil táctico, rivales observados y sin condición de salida | El elegido por la sección 6. Si ninguno se ofrece, `Combatir`. |
| Incursión con el objetivo todavía desconocido | `Explorar`. |
| Incursión para rescatar o recuperar | `ActuarSobreObjetivo`. |
| Incursión para atacar, u oposición | `Combatir`. |
| Sin propósito activo | `Esperar`. |

Los genéricos se revisan en cada pulso. Si el tipo elegido coincide con el
de la instancia vigente, se conserva la misma instancia y su identidad. Los
de combate se revisan solo en sus momentos de decisión (sección 6).

### Invariantes que se conservan

Las pruebas actuales de `planes_locales_*` y `base_pendiente_*` expresan
invariantes del seguimiento. Se conservan, adaptando solo cómo se consultan:

- **Estabilidad.** Coordinar dos veces sin cambios conserva la identidad del
  comportamiento. Retirarse asigna otro; reanudar vuelve al plan de misión.
- **Suspensión y reanudación.** Suspender el plan suspende su instancia.
  Reanudar reactiva la misma instancia, con sus pulsos, destinos y resultados,
  sin reiniciarla.
- **Resultados únicos.** Los pulsos y resultados se registran una vez por
  instancia; registrar de nuevo no los duplica.
- **Auxilio único.** Un herido tiene un solo `Portador(herido)`. Si el
  portador cae, se asigna otro.
- **Incapacidad.** Una ficha incapacitada sale de los participantes sin
  borrar los resultados ya registrados. La instancia queda `Interrumpido`
  solo si no le quedan participantes; si quedan, sigue `Activo`. La prueba
  `planes_locales_incapacidad_interrumpe_sin_borrar_progreso` se reescribe
  para afirmar esto.
- **Bloqueos.** `SinRuta`, `ParticipanteNoDisponible`, `SinParticipantes` y
  `PresupuestoAgotado` conservan su significado. Decidir comportamiento y
  asignar cada papel consumen presupuesto de dirección.
- **Fase del plan.** Se sigue derivando igual: `Objetivo` si algún
  participante propuso actuar sobre el objetivo, `Oposicion` si alguno propuso
  atacar, y `Aproximacion` en otro caso. Ahora se lee de
  `DireccionFicha::accion` en lugar del cometido sobrescrito.

## 4. Notas tácticas

### Tipos

```rust
pub struct IdPaso(pub u16);

pub struct PasoTactico {
    pub id: IdPaso,
    /// Casillas transitables que forman el paso, ordenadas por posición.
    pub casillas: Vec<Posicion>,
    /// Defensores necesarios para cerrarlo: casillas de entrada simultánea.
    pub ancho: u8,
    pub une: (IdEspacio, IdEspacio),
    /// Otros pasos que unen el mismo par de espacios.
    pub rodeos: Vec<IdPaso>,
}
```

`ContextoLocal` agrega `pub pasos: Vec<PasoTactico>`. Los rodeos se derivan al
generar: dos pasos son rodeo uno del otro si unen el mismo par de espacios.

### Campamento

La receta actual del campamento (31 × 17) traza un barranco en `x = 20` con
dos huecos de dos casillas, en `y ∈ {norte, norte+1}` y `y ∈ {sur, sur+1}`.
Sin embargo, sus espacios se dividen en `x = 15` y su única conexión está en
`(15, 8)`, que no coincide con el barranco. Se corrige:

- espacio 0, «orilla de entrada»: `x ∈ 0..=19`;
- espacio 1, «campamento»: `x ∈ 21..=30`;
- dos conexiones, una por paso, con su recorrido sobre `x = 20`;
- dos `PasoTactico` de ancho 2, cada uno rodeo del otro.

La salida (`(2, 8)`) no cambia. La prueba
`ciclo3_campamento_conectado_reproducible_con_dos_pasos` se actualiza para
afirmar los espacios, conexiones y pasos nuevos. El rescate de Tamin también
usa este escenario: se verifica que su exploración siga funcionando con las
conexiones corregidas.

### Validación y vigencia

`validar_geometria` rechaza pasos con casillas no transitables, ancho cero o
mayor que la cantidad de casillas, espacios inexistentes o rodeos que no
unan el mismo par. En esta versión las notas no se recalculan: un comando de
autor que cambie el terreno no las actualiza. Los comportamientos nunca
confían solo en una nota y verifican ocupación y peligro al usarla.

## 5. Mapa de peligro

> **Reemplazado en la etapa 5 del refactor (PLAN-2026-089, «la amenaza entre
> grupos»).** Las búsquedas ya no recorren el tablero entero: cada una para
> `MARGEN_AMENAZA` pulsos después de tocar el control del otro bando, o en
> el horizonte de exposición. Se quitaron la capacidad, las brechas y el
> desborde (solo los usaban las pruebas y la capa T); queda el frente (las
> puntas de las vías). La llegada para atacar se calcula al consultarla. La
> huida sigue el campo de salida (`amenaza.rs`). Lo que sigue describe el
> diseño original y queda como referencia.

### Entrada

```rust
pub(super) struct MapaPeligro { /* ver abajo */ }

impl MapaPeligro {
    pub(super) fn calcular(
        encuentro: &Encuentro,
        bando_aliado: bool,
        hipotesis: &BTreeMap<IdFicha, Posicion>,
    ) -> Self;
}
```

- **Bando lector**: el de `bando_aliado`.
- **Escena**: la unión de lo que conocen los miembros capaces del bando,
  construida con `escena_conocida_por`. Los defensores conocen su campamento
  entero.
- **Fuentes rivales**: las fichas rivales capaces que algún miembro capaz del
  bando observa (`participante_observable_por`). Las ocultas no proyectan.
- **Hipótesis**: posiciones alternativas de fichas propias, para imaginar una
  ejecución sin mover nada. Vacía para leer el tablero actual.

### Algoritmo

1. **Control propio.** Casillas transitables con las que alguna ficha propia
   capaz tiene `contacto`, anotando qué fichas las controlan.
2. **Inundación rival con freno.** Para cada fuente, un recorrido en anchura
   por `vecinos_caminables` con costo 1 por paso. No atraviesa casillas que
   `puede_ocupar` rechaza para esa fuente. Al entrar en una casilla de
   control registra la llegada, pero no sigue expandiendo desde ella.
3. **Llegada para atacar.** Para cada casilla `p`, la llegada de una fuente
   es el menor tiempo en que alcanza alguna casilla `q` con `contacto(q, p)`.
4. **Capacidad.** El **frente** son las casillas de control alcanzadas. Se
   empareja cada casilla del frente con una ficha propia distinta que la
   controle (emparejamiento bipartito por caminos de aumento), procesando las
   casillas por `(llegada más temprana, posición)`. Las casillas sin
   pareja son **brechas**.
5. **Desborde.** Se repite la expansión desde cada brecha, con su tiempo de
   llegada, sin freno en esa casilla. Lo que se alcanza así queda marcado
   como alcanzado por desborde.
6. **Inundación propia.** El mismo recorrido desde las fichas propias
   capaces, frenado por el control rival, sin el paso de capacidad. Da la
   llegada del apoyo.

Los tiempos se guardan como `u8` saturado. El tablero máximo es 64 × 64 × 16
y hay pocas fichas, por lo que el costo es despreciable. Todas las colecciones
son `BTreeMap` o `BTreeSet` y los empates se ordenan por posición e
identidad, para que el resultado sea determinista.

### Datos y consultas

```rust
struct CasillaPeligro {
    /// Llegada para atacar esta casilla, por fuente rival.
    rivales: BTreeMap<IdFicha, u8>,
    /// Llegada para apoyar esta casilla, por ficha propia.
    propios: BTreeMap<IdFicha, u8>,
    controlada_por: BTreeSet<IdFicha>,
    brecha: bool,
    desborde: bool,
}
```

| Consulta | Devuelve |
|---|---|
| `llegada_rival(p)` | La menor llegada rival a `p`. |
| `llegada_apoyo(p, excluir)` | La menor llegada propia a `p`, sin contar a `excluir`. |
| `atacantes_simultaneos(p, horizonte)` | Cantidad de vecinas `q` de `p`, con `contacto(q, p)` y transitables, que una fuente rival alcanza en `horizonte` pulsos o menos. Se limita a la cantidad de fuentes distintas que las alcanzan. |
| `brechas()` | Las casillas del frente sin defensor. |
| `alcanza_por_desborde(p)` | Si la inundación rival llega a `p` atravesando una brecha. |
| `apertura(ficha, blanco)` | La casilla en contacto con `blanco` a la que `ficha` llega antes que cualquier apoyo de `blanco`, si existe. |
| `ruta_con_riesgo(ficha, destino)` | El primer paso de una ruta que minimiza `pasos + 4 × casillas de control rival atravesadas`. |

### Vigencia

Se calcula en la fase de decisión del pulso, una vez por bando con
comportamiento de combate activo o por decidir. Vive solo durante ese pulso
y no se guarda en el `Encuentro`.

## 6. Comportamientos de combate

### Motivos y desenlaces

```rust
pub enum MotivoComportamiento {
    PasoCercano { paso: IdPaso, propios: u8, rivales: u8 },
    Apertura { blanco: IdFicha },
    Superioridad { propios: u8, rivales: u8 },
    CompaneroCaido { caido: IdFicha },
    JefeExpuesto { jefe: IdFicha },
    Desesperacion { jefe: IdFicha },
}

pub enum DesenlaceComportamiento {
    LineaAguanta, LineaRota, Rodeados,
    Rompen, SeEstrellan, QuedaSolo(IdFicha),
    Salvado, LleganTarde, CaeOtro(IdFicha),
    JefeCae, JefeAguanta, Expuestos,
    Agotado,
}
```

### Estado del perfil

El `Encuentro` agrega:

```rust
perfil: PerfilCombate,                    // Generico | Tactico
temple: BTreeMap<bool, EstadoTemple>,     // por bando (aliado = true)
dudas: BTreeSet<IdFicha>,
```

### Líder

`lider(bando)`: para los atacantes, la ficha del actor jugador, que es la
primera del grupo. Para los defensores, la ficha objetivo del ataque.

### Momentos de decisión

En el perfil, un plan con rivales observados decide comportamiento de
combate si:

1. su comportamiento vigente no es de combate;
2. su comportamiento de combate se agotó o llegó a su desenlace el pulso
   anterior;
3. el rival inició un comportamiento nuevo el pulso anterior y todavía no se
   respondió (ver respuesta);
4. el pulso anterior cayó un compañero (incapacitado o muerto).

En los demás pulsos conserva la instancia vigente.

### Elegir: imaginar en orden de urgencia

Cada comportamiento de combate implementa:

```rust
fn imaginar(enc: &Encuentro, plan: IdPlan, mapa: &MapaPeligro)
    -> Option<Propuesta>; // motivo + papeles + destinos
```

Devuelve `None` si no encuentra su motivo o no puede ejecutarse. El plan
recorre los comportamientos en este orden de urgencia y elige el primero que
se ofrece:

| Orden | Comportamiento | Se ofrece si |
|---:|---|---|
| 1 | **Al caído** | Hay un compañero con `golpes == 2`, no transportado, y la llegada propia a una casilla en contacto con él es ≤ llegada rival + 1. El bando tiene al menos dos capaces. |
| 2 | **Por el jefe** | `apertura(f, jefe)` existe para algún participante (`JefeExpuesto`), o el bando tiene menos capaces que el rival y acumula 2 o más hechos graves (`Desesperacion`). |
| 3 | **Juntos** | El bando tiene igual o menos capaces que el rival, existe un `PasoTactico` con su lado propio identificable y la mejor línea imaginada llega antes que el rival y no deja brechas. Para el plan atacante, además, el comportamiento rival vigente tiene que ser Cargar o Por el jefe. |
| 4 | **Cargar** | Existe una apertura sobre algún rival, o el bando tiene más capaces que el rival. |

Si ninguno se ofrece, el plan usa `Combatir`.

La condición del atacante en Juntos evita un empate eterno en el que los dos
bandos sostienen posiciones sin acercarse.

### Respuesta

Cuando el rival inicia un comportamiento nuevo, el plan vuelve a elegir una
vez. Cambia solo si el elegido es distinto del vigente y además el vigente
está en `Tension` o el elegido tiene más urgencia. Se registra `respondida`
para no volver a responder al mismo comportamiento.

### Combustible

| Comportamiento | Combustible inicial | Consumo |
|---|---:|---|
| Juntos | 12 | 1 por pulso; 2 si algún participante está en contacto con un rival |
| Cargar | 6 | Igual |
| Al caído | 8 | Igual |
| Por el jefe | 8 | Igual |

Los valores son iniciales y se ajustan en la prueba jugable. Al llegar a cero
el comportamiento termina con `DesenlaceComportamiento::Agotado`, salvo que en
ese pulso se cumpla otro desenlace. Al terminar, la instancia pasa a
`Cumplido` si su desenlace es bueno, o a `Interrumpido` si es malo o se agotó.

### Ejecución y desenlaces

Las fichas en duda solo atacan a un rival en contacto o esperan, cualquiera
sea su papel.

| Comportamiento | Imaginar | Tensión → Choque | Acción por papel | Desenlace |
|---|---|---|---|---|
| **Juntos** | Para cada paso candidato, dos líneas posibles: las casillas del paso o las casillas propias contiguas. Asignar fichas por costo de ruta y evaluar con `hipotesis`. Elegir por `(brechas, máximo de atacantes simultáneos con horizonte 6, costo total)`. Los sobrantes van a `Apoyo` detrás de un miembro de la línea. | Pasa a choque cuando todas las casillas de línea están ocupadas o hay contacto con un rival. | `Linea(p)`: ir a `p`; en `p`, atacar a un rival en contacto o esperar. Si cedió, volver a `p` si está libre. | `LineaRota`: un rival ocupa una casilla del lado propio más allá de la línea, o una casilla de línea queda vacía sin poder volver a ocuparse. `Rodeados`: `alcanza_por_desborde` de una casilla de apoyo con llegada ≤ 2, o un rival entra por un rodeo. `LineaAguanta`: se agota el combustible sin lo anterior. |
| **Cargar** | Asignar a cada participante un blanco: primero los que tienen apertura, después por llegada; equilibrando cuántos van a cada blanco. | Si el comportamiento rival es Juntos o Cargar, `medir = 2`: acercarse hasta casillas con llegada rival = 1 y esperar. Luego, choque. | `Carga`: ir por ruta hasta el contacto con el blanco y atacarlo. `impulso` vale hasta su primer ataque resuelto. | `Rompen`: algún blanco cedió, cayó o quedó con atacantes simultáneos ≥ 2 sin apoyo. `QuedaSolo(f)`: un participante queda con ≥ 2 rivales en contacto y sin un propio en contacto. `SeEstrellan`: todos usaron su impulso sin lo anterior. |
| **Al caído** | `Portador`: el capaz más cercano por ruta al caído. `Cubridor`: el resto, cada uno en una casilla contigua al caído con la llegada rival más temprana. | Pasa a choque cuando el portador está en contacto con el caído. | `Portador`: ir al contacto, `Intento::Recoger`, después alejarse hacia la casilla propia con mayor llegada rival. `Cubridor(p)`: ir a `p` y atacar a un rival en contacto. | `Salvado`: el portador lo carga y su llegada rival es ≥ 3. `LleganTarde`: el caído muere o un rival lo alcanza antes que el portador. `CaeOtro(f)`: el portador queda incapacitado. |
| **Por el jefe** | Cada participante, `ruta_con_riesgo` hacia una casilla en contacto con el jefe rival. | Pasa a choque cuando un participante entra en contacto con el jefe. | `Asalto`: seguir la ruta y atacar al jefe en contacto. Si un rival lo traba y no puede avanzar, atacar a ese rival. | `JefeCae`: el jefe rival queda incapacitado. `Expuestos`: la mitad o más de los participantes con ≥ 2 rivales en contacto. `JefeAguanta`: se agota el combustible. |

### Fin del combate y progreso

Los comportamientos no cuentan como progreso para `sin_progreso`. Moverse,
ceder y golpear sí. También esperar escondido la oportunidad: mientras el
plan sigiloso del grupo tiene meta y no venció su plazo, o venció y la
decisión «sin paso oculto» todavía no se respondió (contrato 14, 8), el plan
mide su propio avance y no hay atasco. El límite de 8 pulsos sin progreso sigue funcionando como
red de seguridad. Las reglas de Juntos para el atacante y el máximo de dos
pulsos de medición impiden los empates deliberados.

## 7. Resultados de un golpe en el perfil

Se conserva el dado: `d20 + ataque − penalidad por herida` contra
`10 + defensa`, con el 20 natural como acierto y el 1 natural como fallo.
Cambia lo que produce un acierto:

```text
margen = dado + ataque − penalidad − (10 + defensa)

herida  si  dado == 20  o  margen ≥ 5  o  el blanco ya está incapacitado
si no:
  reacción         → detiene el movimiento, sin herida
  golpe con impulso → cede
  golpe ordinario  → cede
  cede sin casilla posible → herida
golpe con impulso y herida → herida y cede
```

**Ceder.** La casilla de destino es una vecina transitable del blanco,
desocupada y no reservada, que maximiza la distancia de Chebyshev al
atacante. Los empates se resuelven por posición. Los ceses se aplican después
de los golpes y antes de los movimientos ordinarios. El blanco que cede pierde
su movimiento del pulso, y su casilla de destino queda reservada. Se registra
`Suceso::Cede { ficha, por, desde, hasta }`.

## 8. Temple

```rust
pub(super) struct EstadoTemple { pub hechos_graves: u8, pub quebrado: bool }
```

### Chequeo

Se tira `d20`. Se supera si el resultado es ≤ al umbral:

| Término | Valor |
|---|---:|
| Base | 17 |
| Herido (`golpes ≥ 1`) | −2 |
| Hechos graves acumulados por el bando | −1 cada uno, hasta −6 |
| Rivales capaces observados > propios capaces | −2 |
| Líder propio capaz a distancia ≤ 2 (sin contarse a sí mismo) | +2 |
| Líder propio incapacitado o muerto | −4 |
| Característica `orgulloso` | +1 |

El umbral se limita a `2..=19`. Con la base, un chequeo se supera el 85 % de
las veces. Los valores se ajustan en la prueba jugable.

### Hechos graves y cadena

Al final de `resolver`, después de golpes, ceses, comportamientos y
desenlaces, se recorren los hechos graves del pulso en orden de prioridad
física:

| Hecho | Quién chequea primero |
|---|---|
| Un compañero queda incapacitado o muere | El compañero capaz más cercano que lo observa |
| El líder del bando queda incapacitado o muere | Todos los capaces del bando, en orden de prioridad |
| El comportamiento de combate del bando termina en un desenlace malo (`LineaRota`, `Rodeados`, `SeEstrellan`, `QuedaSolo`, `LleganTarde`, `CaeOtro`, `Expuestos`) | El participante más expuesto |
| Una ficha recibe una herida | Esa ficha |

Cada hecho incrementa `hechos_graves` del bando. Si el primero falla, entra
en `dudas` y hace chequear a cada compañero capaz que lo observa; quienes
fallan propagan igual. Cada ficha chequea a lo sumo una vez por hecho. Se
registra `Suceso::Duda { ficha }` por cada fallo.

Si todos los capaces del bando están en `dudas`, el bando se quiebra:
`quebrado = true` y `Suceso::Quiebre { aliado }`.

Las dudas de un bando se borran cuando su plan inicia el comportamiento de
combate siguiente.

### Quiebre

- **Atacantes:** se llama a `reconsiderar(true)`, que activa la retirada,
  la evacuación de heridos y la decisión de abandono existentes.
- **Defensores:** su plan de oposición pasa a `Huir`. Cada participante va
  hacia la casilla del borde del escenario con la mayor llegada rival y, al
  estar en el borde, `salio = true`, con `Suceso::Huyo { ficha }`. Mientras
  huye sigue provocando reacciones. Cuando no queda ningún defensor capaz en
  el tablero y el objetivo no está muerto ni incapacitado, se llama a
  `reconsiderar(true)` para el grupo y el resultado lleva
  `rival_disperso = true`. El cierre es una `RetiradaResuelta` normal: el
  objetivo permanece en su Lugar y se conservan las heridas, muertes y
  capturas ocurridas. Si el objetivo quedó incapacitado en el tablero, el
  grupo lo sigue atacando con `Combatir` y el encuentro puede terminar con
  éxito.

## 9. Encuadres

### Sucesos nuevos del núcleo

```rust
Suceso::ComportamientoIniciado { aliado: bool, tipo: TipoComportamiento,
    motivo: MotivoComportamiento, participantes: Vec<IdFicha>, respuesta: bool },
Suceso::FaseComportamiento { aliado: bool, tipo: TipoComportamiento,
    fase: FaseComportamiento },
Suceso::DesenlaceComportamiento { aliado: bool, tipo: TipoComportamiento,
    desenlace: DesenlaceComportamiento },
Suceso::Cede { ficha: IdFicha, por: IdFicha, desde: Posicion, hasta: Posicion },
Suceso::Duda { ficha: IdFicha },
Suceso::Quiebre { aliado: bool },
Suceso::Huyo { ficha: IdFicha },
```

Solo los comportamientos de combate emiten los tres primeros. `es_progreso`
devuelve `true` para `Cede` y `Huyo`, y `false` para los demás sucesos
nuevos.

### Vista pública

```rust
pub enum ImportanciaEncuadre { Baja, Media, Alta, Remate }

pub enum TipoEncuadre {
    Situacion, Comportamiento, Respuesta, Tension, Choque,
    Desenlace, Duda, Caida, Quiebre,
}

pub struct EncuadreEncuentro {
    pub tipo: TipoEncuadre,
    pub importancia: ImportanciaEncuadre,
    /// Identidades de las fichas en foco, como en `FichaEncuentro::id`.
    pub foco: Vec<usize>,
    pub texto: String,
}

pub enum PosturaFicha { Firme, Duda, Huye }

pub struct ComportamientoVisible { pub aliado: bool, pub nombre: String, pub fase: String }
```

`VistaEncuentro` agrega `encuadre: Option<EncuadreEncuentro>` y
`comportamientos: Vec<ComportamientoVisible>`. `FichaEncuentro` agrega
`postura: PosturaFicha`. Fuera del perfil, `encuadre` es `None`,
`comportamientos` está vacía y la postura es `Firme`.

### Selección y redacción

La app recorre los sucesos del pulso y elige **un solo** encuadre, el de mayor
importancia. Ante un empate, gana el primero.

| Suceso | Tipo | Importancia |
|---|---|---|
| Primer pulso con rivales observados | `Situacion` | Alta |
| `ComportamientoIniciado` | `Comportamiento` o `Respuesta` | Alta |
| `FaseComportamiento` a `Tension` de Cargar con medición | `Tension` | Media |
| `Cede`, o `Golpe` con herida | `Choque` | Media |
| Una ficha queda incapacitada o muere | `Caida` | Alta |
| `DesenlaceComportamiento` | `Desenlace` | Remate |
| `Duda` | `Duda` | Media |
| `Quiebre` | `Quiebre` | Remate |

Solo se encuadran sucesos cuyas fichas son observables por el grupo. El
comportamiento rival se anuncia solo si alguno de sus participantes es
observable.

El texto se redacta en la app con los nombres de los Actores. Cada combinación
de comportamiento y motivo, y cada desenlace, tienen dos o tres variantes,
elegidas por `pulso % variantes` para que sea determinista. El texto sugiere
sin explicar la regla.

### Terminal

| Importancia | Pausa a velocidad normal |
|---|---:|
| Baja | 0 ms |
| Media | 900 ms |
| Alta | 1600 ms |
| Remate | 2600 ms |

- La pausa demora la próxima `AvanzarEncuentro`. No consume pulsos.
- Durante la pausa se resaltan las fichas en foco y se atenúan las demás.
- `+` y `−` escalan la pausa igual que el intervalo del encuentro. `S` omite
  las pausas.
- Una línea fija muestra el comportamiento y la fase de cada bando, por
  ejemplo `Grupo: Cargar (se miden) · Banda: Juntos (sostienen)`.
- La postura de duda se marca sobre la ficha con un color distinto.
- **Capa de desarrollo:** `VistaEncuentro` agrega
  `peligro: Vec<CasillaPeligroVisible>` con la llegada rival mínima y la
  marca de brecha para las casillas observables, calculadas para el bando
  del grupo. La tecla `T` alterna la capa, que muestra la llegada como un
  dígito y las brechas con un color. No consume pulsos.

## 10. Errores y límites

- Ninguna función nueva provoca `panic` en caminos normales. Las búsquedas
  de fichas por identidad devuelven `ErrorEncuentro` si fallan. Los `unwrap`
  actuales de `seguimiento` sobre instancias existentes se reemplazan por
  errores al reescribir el módulo.
- Decidir comportamiento y asignar papeles consumen presupuesto de
  dirección. Si se agota, se aplica el descarte existente antes de resolver o
  consumir azar.
- El azar del temple y de los golpes usa la `FuenteAzar` del encuentro, para
  que las pruebas sean reproducibles.
- La confirmación del pulso sigue siendo atómica: un error deja el
  `Encuentro` como estaba.

### Deuda técnica registrada: el golpe como acción particular

El diseño general entiende las acciones particulares como pruebas básicas al
estilo de D&D (atacar, saltar, nadar) con las mismas reglas en cualquier
contexto, para que el jugador pueda estimar sus probabilidades. Este contrato
define el golpe y sus resultados (herida, ceder, impulso, acorralado) como
reglas del encuentro. Queda como deuda acordada con el usuario el
2026-12-05: más adelante, el golpe se reformulará como la acción particular
`Atacar`, documentada en `particulares/`, y los resultados de la sección 7
pasarán a ser resultados de esa prueba. No forma parte del PLAN-2026-058.

### Mejora futura registrada: seis escenarios del banco que empeoraron

Registrada con el usuario el 2026-12-26, al cerrar el PLAN-2026-101. El banco
`capacidad_combate` (sin `GRABAR`) queda fuera de tolerancia contra su
referencia, que es de antes de las acrobacias: más pulsos sin progreso en las
Calles (barrio ordenado y barrio viejo con puerto), el Descampado, el Fuerte y
el Palacio, y más pulsos a la vista en el Gran puerto. El código de antes del
PLAN-2026-101 ya fallaba en los mismos escenarios con números parecidos.
Queda revisar por qué la IA avanza menos en esos escenarios y optimizarlo;
recién después se graba una referencia nueva.

### Deuda técnica registrada: buscar al enemigo en otro piso

Registrada con el usuario el 2026-12-13, al probar el gran puerto
(PLAN-2026-071). Cuando el blanco está en un primer piso (el despacho del
jefe de aduana), la IA del grupo no lo sabe buscar: no encuentra el camino
por las escaleras hasta el piso de arriba. Hay que revisar cómo la búsqueda
y la persecución eligen destino cuando el enemigo está en otra altura, para
que suban o bajen por las escaleras. Pasa también en cualquier escenario con
pisos (el palacio, los entrepisos de los depósitos). No forma parte del
PLAN-2026-071.

**Resuelta el 2026-12-13**, con el fuerte (PLAN-2026-072). Eran dos cosas:

- La escena conocida (`escena_conocida_por`) revela, junto a cada umbral
  de conexión, desde el apoyo hasta dos casillas arriba. Antes llegaba a
  una, y en una escalera entre espacios apilados la casilla de altura libre
  del escalón ya era del piso de arriba, sin descubrir: la IA creía que no
  se podía subir.
- Un aliado que pelea y no ve a ningún enemigo explora
  (`comportamiento_combatir`) en vez de esperar.

## 11. Verificación

| Contrato | Prueba |
|---|---|
| Sustitución del modelo | Todas las pruebas de encuentros del núcleo pasan, con las adaptaciones de consulta de la sección 3. Las pruebas de sesión de Gorun, rescate, copa y palacio dan los mismos resultados que antes del cambio. |
| Instancias de varios participantes | Un plan de grupo crea una sola instancia con un papel por ficha; una ficha incapacitada sale sin interrumpir a las demás. |
| Notas del campamento | Dos pasos de ancho 2, cada uno rodeo del otro; espacios y conexiones sobre el barranco; validación de pasos inválidos; el rescate de Tamin sigue explorando. |
| Peligro: freno | Pasillo de ancho 1 con un defensor: sin brechas, nada alcanzado detrás. |
| Peligro: capacidad | Pasillo de ancho 3 con un defensor: dos brechas y desborde detrás. |
| Peligro: campo abierto | Un defensor en campo abierto: atacantes simultáneos 8 y desborde. |
| Peligro: tiempos e hipótesis | Las llegadas coinciden con los pasos reales; una hipótesis no muta el encuentro. |
| Peligro: conocimiento | Una fuente rival oculta no proyecta. |
| Elección | Defensores en inferioridad con un paso: Juntos. Apertura: Cargar. Caído alcanzable: Al caído. Jefe con apertura: Por el jefe. Sin motivo: Combatir. |
| Ciclo | El combustible agota el comportamiento; la respuesta ocurre una vez por comportamiento rival; las dudas se borran con el siguiente. |
| Cargar | Se miden dos pulsos contra Juntos; el primer golpe con impulso hace ceder. |
| Golpes | Acierto justo: cede. Acorralado: herida. Margen ≥ 5: herida. Reacción: detiene sin herir. |
| Temple | Con azar controlado: el fallo propaga la cadena; todos fallan y el bando se quiebra; un éxito corta la cadena. |
| Quiebre | Los defensores huyen por el borde y el cierre marca `rival_disperso`; los atacantes inician la retirada existente. |
| Perfil | Fuera de Atacar en el campamento no hay comportamientos de combate, ceses ni temple. |
| Sesión | Atacar a Kazir en el campamento termina con consecuencias aplicadas una sola vez y encuadres sin fichas ocultas. |
| Terminal | La pausa por importancia demora el avance sin pedir pulsos; `S` la omite; `T` alterna la capa. |

La prueba jugable del usuario se registra aparte en el plan.

## 12. Resultado de la implementación

Implementado el 2026-12-06 en la rama `feature/attack-n-rescue-actions`. Esta
sección registra dónde el código se apartó del texto anterior y los valores
vigentes. Si algo de las secciones 3 a 9 la contradice, rige esta sección.

### Desviaciones

| Tema | Contrato original | Implementación | Motivo |
|---|---|---|---|
| Espacios del campamento | El barranco separa los espacios. | La columna `x = 20` (los pasos) pertenece al espacio 0, «orilla de entrada» (`x ≤ 20`); el espacio 1, «campamento», va de 21 a 30. | Las casillas de un paso necesitan un espacio. El de entrada evita que el grupo «vea» el campamento desde el paso antes de cruzar. |
| Inundación rival | Frenada por el control propio. | Además, las fichas del mismo bando de la fuente no bloquean su paso. | Sin esto, un rival detrás de otro rival no llegaba a ninguna parte. |
| Desborde | Las brechas dejan de frenar. | El freno final es el de las casillas emparejadas, más las controladas por un defensor que quedó libre. Un defensor ya ocupado con su casilla del frente no frena en ninguna otra. | Con la regla original, un defensor contaba dos veces. |
| Prueba de campo abierto | Atacantes simultáneos 8 y desborde. | Atacantes simultáneos 8 y 7 brechas en el anillo. | Con un solo defensor no hay desborde que medir más allá de las brechas. |
| `apertura` | Casilla a la que se llega antes que cualquier apoyo. | Casilla en contacto con el blanco a la que la ficha llega **estrictamente** antes que cualquier rival del blanco que no sea el blanco mismo (`llegada_rival_sin`). | Precisión de la definición. |
| Conocimiento del bando | Unión de lo que conocen los miembros. | Escena conocida por el primer miembro capaz (`escena_conocida_por`). | En los escenarios actuales todos comparten la escena; la unión real queda para cuando haya conocimiento individual. |
| Juntos: brechas | Brechas junto al paso. | Solo cuentan las brechas del lado rival. Las del lado propio solo se alcanzan por el rodeo, que vigila el desenlace `Rodeados`. | Con dos pasos, contar el rodeo impedía cerrar cualquiera. El diseño pide que los defensores cierren uno y que el grupo lea el rodeo. |
| Juntos: motivo | Inferioridad y un paso cercano. | Además, ningún rival observado puede estar ya en el lado propio. | Si no, la línea nacía rota en el mismo pulso. |
| Cargar: motivo | Apertura o superioridad. | Además, algún participante tiene que poder llegar al contacto dentro del combustible inicial (6). | Evita cargas que se agotan sin tocar a nadie. |
| Cargar: desenlace | `Rompen` o `SeEstrellan` al resolver el choque. | `QuedaSolo` puede ocurrir en cualquier momento; `Rompen` y `SeEstrellan` se deciden cuando ya no queda ningún impulso sin usar. | La carga se juzga entera, no por el primer golpe. |
| Al caído: motivo | Caído alcanzable antes que el rival. | Además, el caído no está muerto, y si un rival ya está en contacto con él, algún compañero también tiene que estarlo. | Evita iniciar y terminar en *Llegan tarde* en el mismo pulso. |
| Gracia del desenlace | No prevista. | Los desenlaces de situación (`Expuestos`, `LineaRota`, `Rodeados`, `LleganTarde`) no se juzgan en el pulso en que el comportamiento empieza. Las caídas, el agotamiento y los éxitos sí. | Lo que ya pasaba al empezar es el motivo, no el resultado. |
| Hechos graves | Las heridas suman al acumulado. | Las heridas obligan a chequear, pero no suman a `hechos_graves`. | Con heridas acumulando, los bandos se quebraban demasiado pronto. |
| Suceso de herida | No previsto. | `Suceso::Herida { atacante, blanco }`, con `es_progreso` falso. | El temple y los encuadres necesitan distinguir el golpe que hiere del que hace ceder. |
| Fase del plan de oposición | No prevista. | Un plan `Oposicion` registra fase `Oposicion` en su memoria. | Coherencia del seguimiento con los planes de los defensores. |
| Resolución de golpes | Dentro de `resolver`. | Extraída a `resolver_golpes(antes, golpes, azar)`, que devuelve fichas detenidas, fichas que cedieron y casillas reservadas. | Permite probar los resultados de golpe con dados controlados. |
| Dispersión | El objetivo huyó. | También cuando los suyos se lo llevaron fuera del tablero incapacitado (`salio`), si no queda ningún defensor capaz y el bando se quebró. | Antes el encuentro quedaba sin cierre. |
| Cierre | Sin cambios. | Un defensor que huyó queda `Permanece(lugar)`. Un evacuado que salió, pero cuyo portador volvió a entrar y no salió, cierra como `Salio` y no como `Transportado`: se corrigió un error previo de `resultado`. | La validación de la conclusión fallaba en esos casos. |
| `llegada_apoyo` | Consulta del mapa. | Implementada, pero ningún comportamiento la usa todavía. | Queda disponible para Yo los detengo y la cobertura. |

### Presentación

- **Situación:** la sesión recuerda si el grupo ya vio rivales
  (`rivales_vistos`), para encuadrar el primer avistamiento una sola vez.
- **Tensión:** como el inicio de un comportamiento no emite un cambio de fase
  a `Tension`, el encuadre `Tension` aparece en los pulsos siguientes
  mientras una carga se mide.
- **Texto:** el texto del encuadre precede al texto de situación en el pie
  de la terminal.
- **Línea fija:** muestra `Grupo: … · Banda: …`. Las fases visibles son:
  - Juntos: *forman* o *sostienen*.
  - Cargar: *se miden*, *avanzan* o *chocan*.
  - Al caído: *acuden* o *lo cubren*.
  - Por el jefe: *se abren paso* o *asaltan*.
- **Postura:** la duda se dibuja en magenta y la huida en gris. Durante la
  pausa, las fichas fuera de foco se atenúan.
- **Consultas públicas nuevas del núcleo:** `combate_vigente(aliado)`,
  `grupo_observa_rivales()`, `huyendo(ficha)` y `peligro_visible()`.

### Valores vigentes

| Valor | Vigente |
|---|---|
| Combustible | Juntos 12; Cargar 6; Al caído 8; Por el jefe 8. Consumo de 1 por pulso, o de 2 con contacto. |
| Medición de Cargar contra Juntos o Cargar | 2 pulsos |
| Horizonte de atacantes simultáneos de una línea | 6 pulsos |
| Herida | d20 natural 20, margen ≥ 5, o blanco incapacitado |
| Temple | Base 17. −2 si está herido. −1 por hecho grave acumulado (máximo −6). −2 en inferioridad observada. +2 con el líder capaz a 2 casillas o menos. −4 con el líder caído. +1 si es `orgulloso`. Rango 2 a 19. |

### Partidas de diagnóstico

La prueba ignorada `diagnostico_cronicas_del_campamento` juega 12 partidas
reproducibles con el perfil activo:

| Disposición | Desenlaces (semillas 0 a 5) | Duración |
|---|---|---|
| 3 atacantes contra 4 defensores | Derrota, Retirada (dispersos), Retirada (dispersos), Éxito, Retirada, Retirada (dispersos) | 26 a 45 pulsos |
| 4 atacantes contra 3 defensores | Retirada, Retirada, Éxito, Éxito, Éxito, Éxito | 56 a 72 pulsos |

En inferioridad, los defensores cierran un paso con Juntos desde el primer
pulso. La línea aguanta y, cuando el grupo da la vuelta por el otro paso,
termina en *Rodeados*. Hay cargas que se estrellan y otras que rompen, Al
caído, Por el jefe por desesperación, dudas y un quiebre en casi todas las
partidas.

El cálculo es costoso en compilación de depuración: las 12 partidas tardan
varios minutos, porque cada línea imaginada recalcula un mapa de peligro.
Conviene medir el ritmo en `release` durante la prueba jugable.

### Pendiente

- La prueba jugable del usuario (sección 11 del diseño).
- Ajustar los valores con lo que muestre esa prueba.


## 13. Segunda iteración: posición, contacto y episodios (2026-12-06)

Implementa la sección 14 del diseño, después de la primera prueba jugable.

### Núcleo

- `encuentros/postura.rs`: el `Evaluador` arma una vez el grafo de casillas
  transitables, las fuentes rivales observadas y el peso de cada actor. Desde
  ahí calcula, sin clonar el encuentro:
  - la exposición: ataques simultáneos dentro de `VENTANA_SIMULTANEA`, con un
    horizonte de 24 pulsos;
  - la amenaza más cercana, que da la alerta;
  - los pasos en guardia;
  - la disposición de menor exposición, que da la línea de Juntos;
  - las casillas de ataque y las llegadas de cada ficha.
- **Alerta:** `Encuentro::alerta`, actualizada al comenzar
  `coordinar_planes` en el perfil táctico, con `HORIZONTE_ALERTA = 12`.
  - Es persistente y emite `Suceso::Alerta { aliado, ficha, rival }`.
  - Sin alerta, `decidir_combate` no decide nada.
- **Pasos en guardia:** `Encuentro::pasos_guardia`, para los Combatientes y
  Exploradores.
  - El atacante progresa con `TOLERANCIA_FRENTE = 1`.
  - El defensor en alerta usa exposición + 2 × distancia.
  - El defensor sin alerta espera.
- **Juntos** usa `Evaluador::disposicion`. El motivo es `PasoCercano` si la
  línea queda a dos casillas o menos de un paso. Si no, es el nuevo
  `MotivoComportamiento::Cerrarse`. Se borró `evaluar_linea`. El grupo solo
  se cierra contra una carga o un asalto rival.
- **Contacto:**
  - `Papel::Carga { blanco, casilla, impulso }` y
    `Papel::Asalto { jefe, casilla }` llevan una casilla de ataque propia,
    asignada por `repartir_casillas`: sin repetir, por llegada, con
    preferencia por el blanco de la apertura.
  - Por el jefe llena primero las casillas junto al jefe.
  - Al ejecutar, si la casilla dejó de servir, `casilla_de_ataque` toma la
    libre más cercana junto a un rival.
  - Cargar exige que alguien llegue en `ALCANCE_CARGA = 8` pulsos.
- **Combustible por episodio** (`Propuesta::combustible`):
  - Cargar: llegada + 4.
  - Por el jefe: llegada + 6.
  - Al caído: llegada + 6.
  - Juntos: 12.

### Presentación

- `EncuadreEncuentro` suma `rotulos` (`RotuloVisible`) e `indicaciones`
  (`IndicacionVisible::Flecha` o `Casilla`, con `ClaseIndicacion`).
  `TipoEncuadre::Alerta` lleva el rótulo «¡Atentos!».
- Cierre, alerta, comportamiento y respuesta de un mismo pulso se unen en un
  solo encuadre.
- `VistaEncuentro::foco_episodio` incluye:
  - los participantes del último comportamiento iniciado;
  - su objeto: blancos, jefe asaltado o caído;
  - el comportamiento rival que le responde.
- Terminal:
  - Pausa de 1600 ms para pensar: comportamiento, respuesta, alerta y
    situación. Pausa de 900 ms para respirar: desenlace y quiebre. Sin pausa
    en choques, dudas, caídas y tensión.
  - Al pensar, el terreno lejos de los actores en foco (más de 2 casillas)
    pasa a gris oscuro.
  - Rótulo en negrita, con el color del bando, junto al actor que encabeza.
  - Flechas rojas de ataque, verdes de rescate y casillas de línea en azul.
  - Durante el episodio, las fichas ajenas a él se ven atenuadas.
- El registro de combate anota alertas, casillas de carga y asalto, rótulos e
  indicaciones.

### Verificación

- Núcleo: `cargo test -p desert-tiger-core encuentros`, 79 en verde. Pruebas
  nuevas:
  - `postura_alerta_cuando_el_rival_puede_atacar_pronto`;
  - `postura_el_frente_avanza_parejo`;
  - `postura_defensores_sin_alerta_esperan`;
  - el reparto de casillas distintas en
    `combate_eleccion_cargar_ante_una_apertura`.
- App: `cargo test -p desert-tiger-app sesion::ataque`, 19 en verde.
- Terminal: `cargo test -p desert-tiger-terminal encuentro`, 14 en verde,
  incluida `episodio_pausa_al_pensar_y_dibuja_rotulo_y_flecha`.
- Registros contra Kazir, 6 semillas, en `release`: 4,3 s en total y sin
  bloqueos.
  - El grupo avanza en frente desde la alerta.
  - La banda carga con cuatro casillas distintas.
  - El grupo responde con Juntos contra el barranco.
- Si un registro termina en un bloqueo sin evacuación pendiente,
  `registrar_combates_contra_kazir` lo anota como `BLOQUEO`.

### Pendiente

- Prueba jugable de esta iteración.
- Valores a mirar: `VENTANA_SIMULTANEA`, `TOLERANCIA_FRENTE`,
  `HORIZONTE_ALERTA` y el choque del combustible.

## 14. Correcciones tras la segunda prueba jugable (2026-12-06)

Cada corrección reemplaza el concepto deficiente en vez de agregar un caso
especial.

- **Cargar a alguien.**
  - Regla única: quien lleva a alguien a cuestas no golpea, ni por intención
    ni al reaccionar. Se aplica en la resolución y en `atacar_en_contacto`.
  - Se carga a uno solo por vez.
  - Nueva acción `Intento::Soltar` y `Suceso::Soltado`. Quien carga sin un
    papel que lo lleve (`Portador` o `Evacuado`) deja el cuerpo en el suelo.
- **Caído en peligro.**
  - El motivo de Al caído exige que un rival pueda alcanzar al caído en
    `PELIGRO_CAIDO = 4` pulsos.
  - `Salvado` es lo opuesto: el rival ya no llega en ese plazo.
  - Antes, un caído a salvo volvía a "rescatarse" en cuanto había otro
    momento de decidir.
- **Un solo planificador de movimientos.**
  - `Encuentro::movimientos` reemplaza a `pasos_guardia`.
  - `planificar_movimientos` corre al final de `coordinar_planes` y da a cada
    actor con destino una ruta (`Movimiento { desde, destino, ruta }`):
    - casilla de línea o de cobertura, con riesgo 6;
    - casilla de ataque de Cargar o Por el jefe, con riesgo 0 y sin repetir;
    - contacto con el caído a recoger, con riesgo 3.
  - La ruta (`Evaluador::rutas`, Dijkstra) suma 1 por paso, el riesgo si el
    rival puede estar en contacto con la casilla cuando el actor llega, y 2
    por pasar por la casilla de un aliado.
  - La ejecución de los papeles sigue esa ruta.
  - Las flechas de la presentación son la misma ruta
    (`Encuentro::ruta_planeada`), así que ya no cruzan terreno impasable.
  - Se borraron `casilla_de_ataque` en combate.rs y `ruta_con_riesgo` en el
    mapa de peligro.
- **Disposición (Juntos).**
  - Costo de una disposición: exposición + trayecto con riesgo.
  - Solo valen las casillas a las que se llega antes de que el rival pueda
    alcanzarlas.
  - Después de la ubicación inicial, hasta 3 pasadas en las que cada actor
    vuelve a elegir sabiendo dónde quedaron los demás.
  - La exposición suma urgencia a los ataques que llegan en
    `HORIZONTE_CHOQUE = 3` pulsos: quien queda primero en el camino de una
    carga está más expuesto.
- **Desenlace de Juntos sin pasos.**
  - Línea rota: un rival ocupa uno de sus lugares, o cae uno de los suyos,
    o ya no se puede formar desde donde están (plan 068).
  - Rodeados: alguien de la línea recibe por dos lados opuestos.
  - Se borró el papel `Apoyo`, que ya no se producía.

### Verificación

- Pruebas: núcleo 81, app `sesion::ataque` 19, terminal `encuentro` 14, en
  verde. Pruebas nuevas:
  - `cargar_impide_atacar_y_sin_papel_de_rescate_se_suelta`;
  - `combate_eleccion_al_caido_sin_peligro_no_se_rescata`.
- Registros de 12 semillas en `release`, 10,6 s:
  - sin rescates en vaivén;
  - sin flechas que salten casillas;
  - repliegues cortos hacia atrás o hacia el costado.

### Pendiente

- **Dos modelos de peligro.** `MapaPeligro` sigue decidiendo aperturas,
  llegadas para elegir comportamientos y la capa `T`. `Evaluador` decide
  posiciones y rutas. Se unifican en un commit aparte.

## 15. Apoyo mutuo, contacto, portador y empate (2026-12-06)

Decisiones del usuario tras revisar tres derrotas: los compañeros forman
pared, moverse en contacto es peligroso, el portador debe salir del peligro y
un empate se le pregunta al jugador.

- **Apoyo en defensa (regla nueva del perfil táctico).**
  - `Encuentro::apoyo_en_defensa`: +1 a la defensa del blanco por cada
    compañero capaz, que no carga a nadie, en contacto con el blanco y con el
    atacante.
  - Sin máximo: armas de más alcance podrán sumar más compañeros.
  - Solo cambia si el golpe acierta. El margen para herir se calcula sin el
    apoyo.
  - El registro lo muestra como "apoyo del blanco +N".
- **Exposición con apoyo.** Cada lugar de ataque contra un actor pesa según
  el acierto relativo (`ACIERTO_BASE = 11` menos el apoyo que tendría). Un
  frente cerrado, o un borde y una roca, deja menos lugares y peor acierto.
- **Moverse en contacto.** En `Evaluador::rutas`, salir de la casilla de
  partida cuesta `RIESGO_REACCION = 10` por cada rival pegado. Las rutas y
  las disposiciones ya no sacan a nadie del contacto por poco.
- **Recoger a salvo.** Solo se recoge desde una casilla sin rivales encima.
- **Portador en el planificador.** Quien ya carga va al `refugio`: la casilla
  alcanzable más lejos del alcance rival (`amenaza` absoluta, que cuenta a
  los aliados como bloqueo), pesada contra la ruta con riesgo. El paso
  codicioso sobre `MapaPeligro` se borró.
  - El primer criterio medía el margen como `amenaza − llegada`. Huyendo de
    un perseguidor igual de rápido ese margen no mejora, y el portador se
    quedaba quieto.
- **Empate.**
  - `Encuentro::medicion` (`postura::Medicion`) guarda la menor separación
    entre bandos (pasos hasta el choque, `amenaza_mas_cercana`) y los pulsos
    sin acortarla.
  - Hay empate cuando ambos bandos están en alerta y a la vista, ninguno está
    quebrado ni en retirada, nadie del grupo está en contacto y pasan
    `PULSOS_EMPATE = 4` pulsos sin acercarse. Alejarse también cuenta como
    no acercarse.
  - En combate (perfil táctico, grupo en alerta, sin retirada) solo el empate
    detiene el encuentro por estancamiento. La ruta del plan
    (`grupo_sin_direccion_practicable`) rige fuera del combate. Antes, ese
    detector se adelantaba al empate.
  - El jugador elige:
    - retirarse (R);
    - esperar (Enter), que reinicia la cuenta;
    - mandar la carga (C → `IntencionFrontend::OrdenarCargaEncuentro` →
      `Encuentro::ordenar_carga`).
  - La orden (`orden_carga`) hace que el grupo decida cada pulso, descarta
    Juntos y da a Cargar el motivo `Orden`. Cargar mantiene su condición de
    alcance (`ALCANCE_CARGA`): desde lejos el grupo se acerca en guardia
    hasta poder cargar.
  - La orden se cumple al empezar la carga o al llegar al contacto.

### Verificación

- Pruebas: núcleo 87, app `sesion::ataque` 19, terminal `encuentro` 14, en
  verde. Pruebas nuevas:
  - `apoyo_cuenta_companeros_que_tocan_al_atacante`;
  - `empate_cuando_nadie_acorta_la_distancia`;
  - `empate_la_orden_de_cargar_lanza_al_grupo`;
  - `empate_la_orden_no_carga_desde_demasiado_lejos`;
  - `salir_del_contacto_cuesta_una_reaccion_por_rival`;
  - `refugio_aleja_al_portador_del_rival`.
- Registros de 12 semillas:
  - Resultados: 6 éxitos, 4 retiradas y 2 capturas, sin bloqueos.
  - Antes, 5 semillas terminaban en "sin ruta practicable".
  - Las pausas de Juntos frente a frente se resolvieron solas: el Juntos se
    quedó sin combustible y el grupo volvió a decidir.
  - Las reacciones que quedan ocurren durante la evacuación o la huida.

## 16. Duda sin estado, carga pareja y empate corregido (2026-12-06)

Correcciones tras la tercera prueba jugable. En un combate el grupo quedó 45
pulsos quieto sin que apareciera el empate.

- **La duda no perdura.** Se borraron `Encuentro::dudas`, `en_duda`,
  `borrar_dudas`, la rama de `elegir` que dejaba esperando a quien dudaba y
  la postura `PosturaFicha::Duda`. `procesar_temple` lleva un conjunto local
  por hecho grave: si todos los capaces dudan en esa cadena, el bando se
  quiebra; si no, no queda nada. `Suceso::Duda` sigue como momento visible.
  - Causa: Ashur quedó en duda sin que su bando empezara otro
    comportamiento. El ritmo del frente lo contaba como el rezagado que puede
    avanzar, así que Nadin y Rashak lo esperaban para siempre.
- **Medición del empate.**
  - El contacto reinicia la medición (`Medicion::default()`). Antes la menor
    separación quedaba en 0 después del primer choque y el empate no podía
    volver a saltar en todo el combate.
  - Cada decisión del jugador (`reconsiderar`) abre una medición nueva.
    Antes solo reiniciaba la cuenta, y una carga ordenada después de un
    repliegue no bajaba de la marca vieja.
  - Un bando a la ofensiva (`TipoComportamiento::es_ofensivo`: Cargar, Por
    el jefe) cuenta como acercarse. El empate es que ninguno quiera combatir.
  - Se borró la condición `menor > 0` de `empate`: la cubre
    `grupo_en_contacto`.
- **Carga pareja.**
  - `Movimiento::espera` y `Movimiento::siguiente`: un actor puede aguardar
    un pulso sin abandonar su ruta. Las flechas siguen mostrando la ruta.
  - `acompasar_carga` corre al final de la planificación de cada bando, solo
    para los papeles `Carga`. Nadie llega más de `LLEGADA_PAREJA = 1` pulso
    antes que el más lento. No aguarda quien está parado en la ruta de otro
    que carga, porque le abre el camino. Quien está trabado por alguien que
    no carga no marca el ritmo.
  - La primera versión se trababa en el paso de ancho 2: el adelantado
    aguardaba sobre la ruta del más lento.
- **Urgencia relativa.** En `exposicion`, lo inminente se mide desde el
  primer choque del bando (`valor_ataque(adelanto, retraso)`), no en tiempo
  absoluto. Con el tiempo absoluto, alejarse de una carga siempre exponía
  menos, y el Juntos retrocedía 4 o 5 casillas cuando la banda cargaba: la
  carga lo agarraba a mitad de camino. Prueba
  `juntos_ante_una_carga_forma_linea_sin_retroceder` (§17), que reproduce
  el pulso 26 de una prueba jugable.
- **Presentación.**
  - El frame de impacto también apaga `empate`. Antes la terminal ofrecía la
    carga mientras quedaba un frame pendiente y la intención se rechazaba.
  - El jugador simulado de las pruebas (`avanzar_o_abandonar`) responde el
    empate mandando la carga.

### Verificación

- Pruebas: núcleo 90, app `sesion::ataque` 19, terminal `encuentro` 14, en
  verde. Pruebas nuevas:
  - `juntos_ante_una_carga_forma_linea_sin_retroceder` (ver §17);
  - `temple_la_duda_no_perdura_despues_de_la_cadena`;
  - `empate_despues_de_un_choque_se_mide_de_nuevo`;
  - `carga_el_adelantado_aguarda_a_los_demas`.
- Registros de 12 semillas:
  - Resultados: 4 éxitos, 4 retiradas y 4 capturas, sin bloqueos ni
    empates.
  - Sin la urgencia relativa eran 9 capturas y 3 retiradas.
  - La carga inicial de la banda llega junta. "Queda solo" aparece en 3
    semillas, en cargas que empiezan con alguien ya en contacto.

### Pendiente

- **Respuesta a la carga.** El golpe es simultáneo, pero la carga concentra
  atacantes y su impulso hace que cada acierto hiera. La línea solo golpea a
  quien la toca. Queda a decidir con el usuario.
- **Rótulo de la carga en el registro.** Muestra la casilla asignada al
  inicio aunque el planificador ya haya elegido otra.

## 17. Intercambio de golpes en lugar de exposición (2026-12-06)

Cuarta prueba jugable: ante la carga, el Juntos dejaba a uno adelantado, dos
casillas hacia la carga y separado de los otros dos. La carga le caía a ese
solo, dos contra uno, y los otros no tocaban a nadie. Decisión del usuario:
el problema es la formación, no las reglas del golpe.

- **Causa.** `exposicion` medía solo lo que recibe cada uno de los nuestros.
  Con la zona de control frenando al rival, el adelantado funcionaba como
  pantalla: los otros dos quedaban "fuera de alcance". Era un actor muy
  expuesto y dos a salvo, y eso puntuaba mejor que tres en línea.
- **`Evaluador::intercambio`** reemplaza a `exposicion`. Calcula el costo
  del choque: lo que recibimos menos lo que devolvemos.
  - Cada rival toma el lugar de ataque libre que alcanza primero. Entre
    empates, toma el que menos de los nuestros toca.
  - Cada atacante golpea al más valioso de los que toca. Lo cubren los otros
    capaces que también tocan ese lugar.
  - Cada uno de los nuestros que toca a un atacante golpea una vez, al menos
    cubierto. Pesa `PESO_REPLICA = 2`, como un actor sano.
  - `valor_choque(adelanto)`: cuenta solo lo que llega dentro de
    `VENTANA_SIMULTANEA` desde el primer choque del bando. Lo inminente pesa
    más (`HORIZONTE_CHOQUE`).
  - El resultado es `i64`. `pasos_en_guardia` y `disposicion` comparan costos
    con signo.
- **Rótulos en la terminal.** En la primera fila del tablero no hay lugar
  encima del actor. Ahí el rótulo («¡Juntos!») se dibujaba sobre la misma
  fila y tapaba las casillas de la línea: de tres casillas marcadas se veía
  una. Ahora va debajo, y los rótulos que se pisan se apilan hacia abajo.

### Verificación

- Pruebas: núcleo 90, app `sesion::ataque` 19, terminal `encuentro` 15, en
  verde.
  - `juntos_ante_una_carga_forma_linea_sin_retroceder`: el pulso 26 de la
    prueba jugable. Ahora forma (14,0), (15,0), (16,0). Con la exposición,
    Rashak quedaba suelto en (18,1).
  - `rotulo_en_la_fila_de_arriba_no_tapa_las_casillas_de_la_linea`: con la
    ubicación anterior se ve 1 de 6 celdas marcadas.
- Balance en 40 semillas:
  - Exposición con urgencia relativa: 22 capturas, 7 éxitos, 11 retiradas.
  - Intercambio: 21 capturas, 7 éxitos, 12 retiradas.
  - Las variaciones entre corridas de 12 semillas eran ruido de los dados.

## 18. El Juntos se reacomoda cada pulso (2026-12-06)

### Problema

En la tercera prueba jugable Rashak quedó separado y quieto varios pulsos
mientras la carga se comprometía. Hubo tres causas:

1. El Juntos elegía su disposición una sola vez, al empezar. Si la carga
   cambiaba de rumbo, la formación seguía apuntando al lugar viejo.
2. El evaluador desempataba entre rivales de una forma distinta de la que
   usa `repartir_casillas`. Imaginaba choques que no iban a ocurrir.
3. Una ruta era practicable solo si ninguna casilla quedaba al alcance del
   rival. Así, toda casilla de contacto quedaba prohibida. El último paso,
   además, pagaba `RIESGO_REPLIEGUE` aunque fuera justamente el paso de
   llegar a la línea.

### Cambios

- **`reacomodar_juntos`.** Al planificar cada bando, si hay un Juntos
  vigente se recalcula `Evaluador::disposicion` con los participantes
  capaces. El `Papel::Linea` nuevo se escribe en el comportamiento y en
  `direcciones[f].papel`.
- **Sin desempate propio.** `intercambio` ordena los pares
  `(tiempo, rival, casilla)` y cada rival toma su primera casilla, igual
  que el reparto real.
- **`sin_intercepcion`.** Recorre las casillas por tiempo de llegada.
  - Una casilla es segura si se llega antes que la amenaza y desde otra
    segura.
  - Es alcanzable si es segura o si su previa lo es: el último paso puede
    ser de contacto.
- **Último paso sin riesgo de repliegue.** Si la casilla de destino está
  amenazada al llegar y el paso viene de otra casilla, se descuenta
  `RIESGO_REPLIEGUE`.

### Verificación

- Pruebas: núcleo 91; app `sesion::ataque` 19; terminal 133 de 172.
  - Los 39 fallos de la terminal (campamento, música, audio, interfaz:
    `FaseIncompatible` al comenzar el campamento) ya están en `f324710`.
  - `juntos_se_reacomoda_cuando_la_carga_se_compromete`: la banda se
    reubica después de que empieza el Juntos. El destino de Rashak debe
    quedar en contacto con un rival.
- Balance en 40 semillas: 12 capturas, 12 éxitos, 16 retiradas.
  - Antes: 21 capturas, 7 éxitos, 12 retiradas.
  - 0 bloqueos, 1 empate, 38 desenlaces `LineaRota`, 7 `Rodeados`.
  - El grupo resiste mejor la carga: menos capturas.

## 19. La formación de Juntos en pasos simples (2026-12-06)

### Motivo

El evaluador buscaba la disposición con el mejor intercambio entre todas
las combinaciones de casillas. Funcionaba, pero era difícil de seguir. Tenía
además un efecto no buscado: el jefe pesaba más, así que la mejor disposición
lo dejaba fuera de alcance y el grupo peleaba 2 contra 4. Ahora la formación
sigue pasos explícitos (`postura/formacion.rs`).

### Pasos

1. **De dónde viene el enemigo.** `rumbo_rival`: el rumbo, en ocho
   direcciones, desde el ancla hacia el centro de los rivales a la vista.
2. **La línea.** `filas`: perpendicular al rumbo, centrada en el ancla.
   - Tiene lugar para `rivales + 1`.
   - Las paredes la cortan.
   - Quien no entra forma una fila detrás.
   - Si alguno no puede llegar a su casilla sin pasar por encima de otro, no
     hay formación (plan 068). Pasa con una línea en diagonal que atraviesa
     un hueco de una casilla: el que se para en el hueco tapa a los demás.
   - Quien ya está en su casilla de la línea no se corre: los demás lo
     rodean, no le pasan por encima (plan 068). Es la misma regla con que se
     calcula la llegada. Antes la ruta lo atravesaba como a cualquier
     compañero, y el de atrás se quedaba esperando a que se moviera.
   - Cada pulso la línea se vuelve a formar desde donde están todos. Si ya
     no se puede (uno quedó en un hueco que otro tiene que cruzar), en
     `Juntos` la línea está rota (`LineaRota`) y en `Cargar` sigue en
     columna, como cuando la línea no entra adelante (plan 068). Antes se
     conservaban los lugares viejos y el grupo quedaba quieto.
3. **Dónde.** `formacion` compara dos tipos de candidatos:
   - En el lugar del grupo: la casilla libre más cercana a su centro. Si no
     llegan a tiempo, retrocede hasta `RETROCESO_MAXIMO = 2` casillas.
   - Contra cada paso angosto, en su boca de este lado. Cuenta solo si se
     llega antes que el rival y en no más de `ALCANCE_DISPOSICION` pulsos.
   - Gana la mejor `proporcion`. A igualdad, la que se forma antes.

### Medidas

- **Lugares de ataque.** `lugares_de_ataque`: casillas junto a la formación
  que el rival alcanza dentro de `VENTANA_SIMULTANEA` desde su primer
  contacto, con nuestra zona de control frenándolo.
- **Proporción.** Los nuestros que tocan algún lugar de ataque por cada
  rival que cabe en ellos, en centésimos.
- **El jefe.** Va a la casilla con menos lugares de ataque alrededor; a
  igualdad, a la fila de atrás y luego al centro. Siempre está en la
  formación.
- **Los demás.** Reparto por llegada, con intercambios de a dos que acortan
  la llegada del último.

### Contracarga

`imaginar_juntos` compara recibir en formación con contracargar:

- Formación: `2 × proporcion`, por el primer choque y el siguiente.
- Contracarga: `100·k + 100·propios/rivales`.
  - `k`: cuántos de los nuestros llegan a un rival adelantado antes que sus
    compañeros (la apertura del mapa de peligro). Hacen falta al menos dos.
  - El primer choque es `k` contra uno, con impulso. El siguiente es en
    campo abierto.
- Si la contracarga vale más, Juntos se descarta con la razón y `Cargar` la
  toma como `Apertura`.

### El frente se recuerda

`ComportamientoActivo.frente` guarda el ancla y el rumbo (`Frente`).

- Cada pulso, `reacomodar_juntos` llama a `encarar` y luego a `formar` con
  la misma ancla: la línea no retrocede.
- Solo gira si el rival pasa a venir de un rumbo a 90° o más
  (`mantener_rumbo`). Sin esto, un rival en el borde entre dos rumbos hacía
  girar la línea cada pulso y todos cambiaban de casilla.

### Rodeados

`lados_opuestos`: dos atacantes están en lados opuestos si el producto
escalar de sus direcciones es negativo.

- La regla anterior comparaba cada eje por separado. Así contaba como
  rodeado al del medio de una línea atacado por las dos diagonales del
  frente.
- Con líneas bien orientadas eso pasaba seguido: 19 desenlaces `Rodeados`
  en 40 semillas. Con la regla nueva, 2.

### Quitado

`Evaluador::disposicion`, `sin_intercepcion` y `PASADAS_DISPOSICION`. El
intercambio sigue en uso para la guardia (`pasos_en_guardia`).

### Verificación

- Pruebas de encuentros: 96. Nuevas o reescritas:
  - `juntos_ante_una_carga_forma_linea_sin_retroceder`: el jefe va al medio.
  - `juntos_se_reacomoda_cuando_la_carga_se_compromete`: la línea gira
    sobre la misma ancla, sin nadie suelto y con el jefe al medio.
  - `juntos_cierra_el_paso_con_el_jefe_en_el_lugar_mas_seguro`: línea en
    x = 19 frente al vado, cada casilla del vado tocada por dos o más, el
    jefe donde lo alcanza una sola.
  - `contracarga_sobre_un_rival_adelantado`: 375 contra 150; el grupo carga.
  - `rodeado_solo_por_lados_opuestos`, `rumbo_en_ocho_direcciones`,
    `la_linea_gira_solo_si_el_rival_viene_de_otro_lado`.
- Fallos previos, presentes también en `0bd1cf4`:
  - `acciones::viajar::pruebas::recorrer_todos_los_medios_sin_desfase`.
  - 39 de la terminal.
- Balance en 40 semillas: 8 capturas, 17 éxitos, 15 retiradas.
  - Antes: 12, 12, 16.
  - Juntos del grupo: 41 aguantan, 18 se rompen, 2 rodeados. Antes la
    mayoría se rompía.
  - 0 bloqueos y 12 empates (antes 1). Casi todos son dos líneas que se
    esperan, o el grupo formado mientras la banda recoge a su caído.

## 20. Carga en bloque, persecución y casillas de ataque sin rodeos (2026-12-06)

### Vaivén por una casilla tapada

`casilla_de_ataque` se quedaba con la casilla preferida mientras siguiera
libre, sin importar cuánto costara llegar.

- **Caso:** la banda quebrada junto al vado norte. La casilla de Rashak, al
  costado de Sufan, solo se alcanzaba por el vado sur, unos 20 pasos.
  Cuando Sufan se corría una casilla, Rashak cambiaba al norte; al pulso
  siguiente, otra vez al sur.
- **Efecto:** el grupo, que lo esperaba para llegar parejo, repitió el
  ciclo 300 pulsos.
- **Ahora:**
  - Gana la casilla a la que se llega antes; la preferida solo desempata.
  - Una libre que obliga a un rodeo de más de `RODEO_MAXIMO = 3` pulsos
    sobre la casilla de ataque más cercana, libre o no, no sirve.
  - Sin casillas libres (`tomadas = None`), cada uno se encolumna hacia la
    más cercana y espera a que se libere.
- **Prueba:** `la_carga_no_va_y_viene_por_una_casilla_tapada`.

### La carga en pasos

`imaginar_cargar` mantiene sus motivos: orden, apertura o superioridad, y
que alguien llegue al contacto en `ALCANCE_CARGA`. Pero ya no lanza a cada
uno hacia su casilla: forma la línea con `formacion_en_el_lugar` y la guarda
en `frente`. Desde ahí, `conducir_carga` (en `planificar_movimientos`) la
lleva por tres etapas (`EtapaCarga`):

1. **Reunión.** Papeles `Linea`. Nadie avanza hasta que todos estén a un
   paso de su lugar.
2. **Avance.** Formados, `adelantar` mueve el ancla una casilla por el
   camino hacia el rival, de preferencia derecho.
   - En un vado la línea se corta y pasa en columna. Del otro lado se
     vuelve a formar.
   - `encarar` conserva el rumbo salvo un giro de 90° o más.
3. **Acometida.** Cuando alguien llega a una casilla de ataque en
   `ACOMETIDA = 2` pulsos, todos pasan a `Papel::Carga` con impulso
   (`acometida`). El ritmo parejo (`acompasar_carga`) sigue valiendo en este
   tramo.

Además:

- **Combustible:** reunión (`llegada`), más el camino del ancla al rival
  (`camino_al_rival`), más `CHOQUE_CARGA`.
- **Desenlaces:** los de siempre (`QuedaSolo`, `Rompen`, `SeEstrellan`).
  Los que dependen del impulso solo se resuelven en la acometida.
- **Quitado:** el «medirse» (`medir`, `PASOS_MEDICION` y su encuadre). El
  avance en bloque lo reemplaza.

### Reparto sin atravesar compañeros

`asignar` medía la llegada a cada lugar como si los compañeros no ocuparan
casillas.

- **Caso:** en el vado, Sufan quedó detrás de compañeros ya quietos en su
  lugar y la línea lo esperó para siempre.
- **Ahora:** `llegadas_entre` cuenta a los demás actores como freno. Su
  casilla se puede ocupar, porque se van a correr, pero no se pasa por
  encima. El reparto los intercambia.

### Persecución

`TipoComportamiento::Perseguir` con motivo `EnFuga`.

- **Cuándo:** el rival se quebró, o es el grupo y se retira.
- **Orden en el repertorio:** después de `PorElJefe` y antes de Juntos y
  Cargar.
- **Cómo:** sin reunión. Cada uno sale directo a su casilla de ataque, con
  impulso, y nadie espera a nadie.
- **Desenlaces:** los de la carga. Si los perseguidores llegan desparejos
  a un rival firme, quedan solos: es la idea de Platea.

### Tecla C en un empate

El bloque del corte de altura (`[`, `]`, `C`) se comía la C antes de que
llegara a la orden de cargar, así que en el juego la orden nunca se
enviaba. Ahora, durante un empate, la C es la orden.

El test de interfaz `encuadre_pausa_por_importancia_omision_y_capa_de_peligro`
contesta los empates con C, como un jugador.

### Verificación

- Pruebas de encuentros: 99, todas en verde. Nuevas:
  - `la_carga_se_reune_y_llega_en_bloque`
  - `la_carga_ante_un_rival_firme_se_forma`
  - `el_grupo_persigue_a_la_banda_quebrada_sin_formarse`
  - `la_banda_persigue_al_grupo_que_se_retira`
  - `la_carga_no_va_y_viene_por_una_casilla_tapada`
- Pruebas reescritas:
  - `combate_eleccion_cargar_ante_una_apertura`: acepta lugares de línea
    o de acometida.
  - Quitada `combate_cargar_se_mide_dos_pulsos_y_luego_choca`.
- App `sesion::ataque`: 19 en verde. Terminal: 133; los 39 fallos previos
  siguen.
- Balance en 40 semillas: 15 capturas, 14 éxitos, 11 retiradas.
  - Cargas de la banda: 16 agotadas (antes 83), 19 rompen, 9 quedan solos.
  - 0 empates. El combate más largo duró 89 pulsos.

## 21. Flechas de intención en los anuncios de carga (2026-12-06)

Desde la carga en bloque, el anuncio «¡Carga!» llegaba con papeles de línea:
las flechas mostraban la reunión, no el ataque, y la acometida no tenía
cuadro propio. La intención de la carga no se veía nunca.

- `Encuentro::intencion_de_ataque(b)` devuelve, para cada participante de una
  carga o persecución, el camino hasta su casilla de ataque: la ruta
  planificada del pulso si ya acomete, o el camino que tomaría si acometiera
  ahora (mismo reparto que `acometida`, ruta de `movimiento`).
- `Suceso::Acometida { aliado, participantes }` se emite en `conducir_carga`
  cuando la línea deja de avanzar y acomete.
- En la presentación, el anuncio de Cargar o Perseguir dibuja flechas rojas
  (`ClaseIndicacion::Ataque`) para todos los participantes observables; las
  casillas de la línea se siguen marcando. La acometida tiene su cuadro
  («¡Acometen!»), que detiene la acción con las flechas de todos. Las flechas
  viven solo en esos cuadros.

## 22. Efectos en el tablero: sangre, empujes y quien levanta a un caído (2026-12-06)

Primera etapa de la presentación dramática del combate (después vienen los
sonidos y el texto sobre la acción).

- La app calcula los efectos de cada pulso (`encuadre::efectos`) a partir de
  la instantánea previa y los sucesos:
  - `EfectoVisible::Herida { en, sangre, gravedad }` para quien perdió
    aguante (herida, caída o muerte). La sangre salta en la dirección del
    golpe a la casilla vecina si se puede pisar (`vecinos_caminables`); si
    no, cae a los pies del herido.
  - `EfectoVisible::Empuje { desde, hasta }` por cada `Suceso::Cede`.
  - `EfectoVisible::Levanta { en, aliado }` por cada `Suceso::Recogido`.
- Los golpes se muestran en la vista de impacto (con las fichas donde estaban
  al golpear); los empujes y levantamientos, en la vista del movimiento.
- La sangre queda: `VistaEncuentro::manchas` acumula las gotas de pulsos
  anteriores (y de la vista de impacto, en la de movimiento). Una caída deja
  además una mancha bajo el cuerpo; una muerte, una mancha grande.
- Cada efecto tiene su propio momento de foco, separado del anuncio. El pulso
  se ve como una secuencia (`encuentro::momento`): primero el anuncio del
  encuadre (1,6 s, con rótulos y flechas, sin efectos) y después un foco por
  efecto, uno detrás del otro (1,4 s una herida, 1,1 s un empuje o un
  levantamiento; todo escalado con la velocidad). En cada foco se apaga el
  resto del tablero: solo se ven quien lo sufre y quien lo causa
  (`EfectoVisible::protagonistas`), este último resaltado en blanco.
- La animación dura 900 ms en tres fotogramas: el destello del golpe, la gota
  en el aire y la gota en el piso. El empuje deja una punta y polvo; quien
  levanta a un caído lleva el cartel «¡Arriba!». La sangre de los focos ya
  pasados queda en el piso.
- El anuncio ocurre una vez por pulso: la vista de movimiento que sigue a la
  de impacto lleva `anunciado` y va directo a sus efectos.

## 23. Sonidos del combate (2026-12-06)

Segunda etapa de la presentación dramática. Todo se sintetiza en el momento
(`terminal/src/audio/combate.rs`), sin archivos de sonido.

- **Voces.** Cada sonido es una suma de voces breves con su envolvente:
  ruido filtrado (con barrido para el silbido de la hoja), parciales
  inarmónicos de una barra libre (metal), un seno que baja de tono (golpes
  sordos) y una garganta (pulsos con aliento y temblor) por tres formantes de
  una vocal (quejidos). Las voces viven en un depósito de 128 lugares: el
  hilo de audio nunca reserva memoria.
- **Sonidos** (`SonidoCombate`): `Choque` (dos hojas, sin herida), `Herida`
  (corte y quejido), `Caida` (corte, gemido largo y cuerpo que cae),
  `Muerte` (corte, último aliento y cuerpo), `Empuje` (escudos, gruñido y pies
  que se arrastran), `Levanta` (esfuerzo y roce de ropa) y `Acometida` (el
  cuero se tensa y la tropa arranca: pisadas que se apuran, cada una sacudiendo
  el equipo).
- **Pasos** (`PasoCombate { marchan, corren }`): se oye a cada ficha que
  cambió de casilla desde la vista anterior, sea cual sea el motivo (carga,
  formación, huida, retirada o cualquier otro movimiento); no dependen de un
  comportamiento. Corre quien huye, quien avanzó más de una casilla y quien va
  en un bando que acomete o persigue (`ComportamientoVisible::paso`); el resto
  camina. Al que llevan en brazos no se lo oye: se oye a quien lo carga. Cada
  uno (`Caminante`, hasta 6, los que corren primero) lleva su compás, parecido
  pero no igual al de los otros (520–620 ms caminando, 290–340 ms corriendo).
  La pisada se arma con granos (`Fuente::Granos`, impulsos sueltos): el talón
  hunde la arena, la planta la hace crujir al rodar y el peso suena sordo;
  corriendo, hebillas y anillas rebotan tras el golpe. La primera versión, con
  pisadas sueltas a intervalos al azar y ruido de ataque seco, sonaba a un CD
  que salta.
- **Voces de la gente tigre.** `FichaEncuentro::voz` (`VozFicha`) sale de la
  característica `hombreTigre` del actor. Los sonidos con voz (`Herida`,
  `Caida`, `Muerte`, `Empuje`, `Levanta`) llevan el `Timbre` de quien se queja
  (el herido) o hace la fuerza (quien empuja o levanta). La `Laringe` del tigre
  es más grave (tono ×0,55), con formantes más bajos y abiertos, aspereza de
  gruñido (ciclos desparejos, uno de cada dos más débil, ronquido a 27 Hz) y
  más aire; herido o caído, bufa entre los colmillos antes del gruñido.
- **Cuándo suenan** (`Interfaz::marcar_sonidos`): la acometida, con la vista
  en la que un bando empieza a correr; los choques sin herida, al terminar el
  anuncio; cada efecto, al entrar en su foco. Los pasos se oyen solo mientras
  el tablero se mueve (no durante anuncios, focos ni pausas). Al omitir el
  combate (S) no suena nada.
- **Transporte.** La interfaz encola códigos en un `Mutex<Vec<u8>>`; el hilo
  de audio los toma con `try_lock` (si está ocupado, en el próximo bloque).
  Los pasos van en un atómico.
- Para escuchar cada sonido aparte:
  `DT_SONIDOS=carpeta cargo test -p desert-tiger-terminal grabar_sonidos_de_combate -- --ignored`
  graba un WAV por sonido (tres variantes seguidas) y los pasos.

## 24. Inactividad en lugar de empate (2026-12-09)

> Reemplazado por el contrato 16, §4.3.4 (etapa 5): la inactividad la mide
> el plan Asaltar con lo que ve el grupo.

Diseño: [inactividad en lugar de
empate](../../diseno/combate-comportamientos-peligro-y-temple.md#inactividad-en-lugar-de-empate-2026-12-09).

- `Situacion::Empate` pasa a ser `Situacion::Inactividad`, y
  `Encuentro::empate` pasa a ser `Encuentro::inactividad`. `PULSOS_EMPATE`
  pasa a ser `PULSOS_INACTIVIDAD`, con el mismo valor (4).
- La condición pierde `grupo_observa_rivales()`. Basta con que los dos bandos
  estén en alerta, sin contacto ni quiebre, con el plan `Asaltar` activo y
  sin acortar la distancia (`Medicion`) durante `PULSOS_INACTIVIDAD` pulsos.
  La medición ya usaba lo que el grupo conoce, así que no cambia.
- Las opciones y sus efectos no cambian: `Cargar` cumple `Resistir` y deja la
  orden, que primero acerca al grupo si está lejos; `Esperar` abre una
  medición nueva; `Retirarse` reconsidera.
- `SinAvance` queda para los atascos reales: el grupo quiere moverse y no
  puede. Que aparezca es un error que se corrige.
- Texto de la app: «Nadie da el primer paso: ni el grupo avanza ni los
  defensores salen a buscarlo. ¿Avanzan, esperan o se retiran?».
- Prueba nueva: `inactividad_sin_verse_tambien_se_ofrece`. Las cuatro pruebas
  `empate_*` se renombraron a `inactividad_*`.
- El barrido de infiltraciones termina en todos los casos.
- **Hacerse fuertes (plan 068, 2026-12-10).** Se ofrece siempre que los
  descubren, aunque haya sido un sirviente: tarde o temprano avisa a un
  guardia (decisión del usuario). Elegirlo:
  - pone al grupo en alerta aunque todavía no tenga a nadie cerca;
  - mientras dure `Resistir`, el grupo espera en su lugar (`Combatir`,
    `Combatiente`): no explora ni va por el objetivo.

  Antes, si nadie venía, el grupo seguía explorando (y en un pasillo los
  exploradores rotaban sin avanzar), o quedaba sin alerta y el bloqueo se
  daba como «no encuentra una ruta». Ahora llega la pregunta de la
  inactividad. Prueba: `hacerse_fuertes_es_esperar_en_alerta_sin_explorar`.
