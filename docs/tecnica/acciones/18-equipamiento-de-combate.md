# Diseño técnico: equipamiento de combate

| Campo | Valor |
|---|---|
| Versión | 0.10 |
| Estado | Borrador para revisión (2026-12-24), sin código |
| Diseño | [Equipamiento de combate](../../diseno/equipamiento-de-combate.md), acordado |
| Plan | [PLAN-2026-096](../../planes/completados/2026-12-24-96-equipamiento-de-combate.md) |
| Rama | `feature/acrobatics-n-equipment` |
| En paralelo | [Contrato 17, acciones acrobáticas](./17-acciones-acrobaticas.md) (§8) |

## 1. Propósito

Este contrato lleva al código el diseño acordado: cada ficha recibe al
empezar el encuentro el equipo de su clase, y el golpe lo usa. Las reglas se
toman del diseño; acá se dice dónde vive cada cosa, en qué orden se resuelve
y qué piezas del código quedan, cambian o desaparecen.

Tres ideas ordenan todo el contrato:

- **Una sola fuente para la cuenta del golpe.** Los umbrales para acertar,
  herir y dañar el escudo se calculan en un solo lugar. De ahí salen la
  resolución del golpe, las preguntas que usa la IA y la estimación de la
  carga. Nadie repite la fórmula.
- **Las reglas responden y la IA decide.** Las reglas dicen qué tan probable
  es cada cosa. La IA elige con eso el arma y si va a la persona o al
  escudo, y lo pone en el intento.
- **El equipo es un dato de la ficha.** Se asigna al armar el encuentro y
  las reglas solo miran la ficha. Las clases y los nombres vienen del
  contenido; las reglas y los números quedan en el código (diseño §9.2).

## 2. Inventario: qué decide hoy sobre el golpe

| Pieza | Qué hace hoy | Con el equipo |
|---|---|---|
| `Ficha.ataque`, `Ficha.defensa` (`mod.rs`) | `fuerte` +2 y `agil` +2, puestos en `generacion/colocacion.rs` | **Quedan.** El equipo va en un campo aparte |
| `Ficha.golpes` | 0 a 3: sano, herido, incapacitado, muerto | **Queda.** Un arma de guerra suma 2 de una vez |
| `reglas/golpear.rs`, `fase_golpes` | Junta ataques intencionales y una reacción por defensor; la reacción mira `contacto()` | **Cambia:** la reacción mira el cubo de golpe (§5) y elige su forma con la IA (§4.1) |
| `reglas/golpear.rs`, `resolver_golpes` | d20 + ataque − penalidad contra 10 + defensa + compañeros; hiere con margen 5, con 20 o contra un incapacitado; acierto justo empuja o frena; acorralado hiere | **Cambia:** usa los umbrales de `equipo.rs` (§4.2) y el golpe al escudo (§4.3) |
| `reglas/mod.rs`, quien no ubicó no golpea | Mira `Intento::Atacar(j)` | **Cambia** solo la forma del intento |
| `bono_por_companeros` (`mod.rs`) | +1 por compañero en contacto, hasta 2 | **Queda.** Sigue usando el contacto, no el alcance |
| `invulnerable` (`mod.rs`) | Pruebas: los aliados no reciben heridas | **Queda.** También protege el escudo de la ficha |
| `direccion/maniobras/pelear.rs`, `comportamientos.rs` (`atacar_en_contacto`), `direccion/reparto.rs` (cuatro lugares) | Emiten `Intento::Atacar(j)` cuando el rival está en `contacto()` | **Cambian:** preguntan por el cubo de golpe (§5) y ponen en el intento la forma que elige la IA (§4.1) |
| `reparto.rs`, ir por el objetivo de una misión de matar | Si está en contacto con el lugar del objetivo, toma el objeto, libera o ataca | **Cambia:** atacar mira el alcance; tomar y liberar siguen con el contacto |
| `comportamientos.rs`, el tipo de intento y su blanco | Leen `Intento::Atacar(j)` para el foco y el seguimiento | **Cambian** solo la forma del intento |
| `direccion/postura/choque.rs`, `Combatiente::hiere` | Estima las heridas de un golpe con `15 + defensa + bono − ataque` para juzgar una carga | **Cambia:** usa las mismas preguntas que la IA y el mismo camino que elegiría (§6) |
| `direccion/postura.rs`, `acierto_relativo` | Peso relativo del golpe que se recibe o se devuelve: 11 sobre 20, menos los compañeros; hoy ya no mira los rasgos | **Queda** (§6 y decisión 13) |
| `peligro.rs`, `amenaza.rs` | Dónde llega a pegar un rival, por contacto | **Cambia** en la etapa 5: cuenta el alcance de la lanza (§6). La IA no busca a propósito esa distancia (diseño §8) |
| `Suceso::Golpe`, `Suceso::Herida` | Golpe con `acierto: bool` y reacción; herida por golpe | **Cambia** `Golpe`: `acierto` pasa a ser un resultado con el escudo, y la forma del golpe va en el suceso. **Se suma** `Suceso::Salvado` (§7) |
| `Suceso::es_progreso` y el bloqueo a los 8 pulsos sin progreso (`seguimiento.rs`) | Un golpe que acierta es progreso | **Cambia:** dañar el escudo también es progreso (§7) |
| Consumidores de `Suceso::Golpe` (`direccion/combate.rs`, `seguimiento.rs`, `vigilancia.rs`, app) | Leen `acierto` o cualquier golpe | **Cambian:** cada uno decide si un golpe al escudo cuenta (§7) |
| `Traza::Golpe` (`traza.rs`) | Dado, margen, compañeros, desprevenido y resultado | **Cambia:** suma la forma, la protección y las salvaciones (§7) |
| `Encuentro::generar`, `generar_forzado` | Reciben el mundo, la situación, la semilla y el azar | **Cambian:** reciben también las clases (§3.3) |
| `Encuentro` | El estado del encuentro | **Cambia:** guarda las clases con que se armó (§3.3) |
| `generacion/colocacion.rs` | Arma las fichas de actores (por características) y de genéricos (por `ClaseGenerico`) | **Cambia:** asigna la clase y su equipo (§3.3) |
| `generacion/de_prueba.rs` | Grupo de actores del mundo falso contra guardias genéricos | **Cambia:** cada combate fija la clase de cada bando (§9) |
| `Encuentro::aplicar_comandos` (`mod.rs`), la ficha y su actor en sincronía | Un evento no puede dejar distintos las heridas, el ataque y la defensa de la ficha y del actor | **Cambia:** compara también la clase (§3.3) |
| `vigilancia.rs`, `Rol` y `ClaseRol` | Para qué está cada guardia: entradas, guardaespaldas, tesoro, calabozo | **Queda.** No se junta con la clase (§3.5) |
| App, `contenido.rs` | Lee `caracteristicas.ron`, con descripción obligatoria | **Cambia:** lee `equipamiento.ron` y `clases.ron`, suma las clases al catálogo de características y la descripción pasa a ser optativa (§3.4) |
| App, `fichas.rs` | La ficha del actor muestra nombre y descripción de cada característica, o la clave si no está en el catálogo | **Queda.** Las clases llegan por el mismo catálogo |
| App, `sesion/ataque.rs` (vista, registro de texto), `sesion/encuadre.rs`, `registro_combate.rs` | La vista de cada ficha y la marca del golpe; «alcanza / no alcanza»; el efecto de herida sale de la suba de `golpes` | **Cambian:** la vista suma la letra de la clase; los textos y efectos cuentan el escudo y la salvación (§7) |
| App, `sesion/serie_prueba.rs` | Arma la serie de combates de prueba con el contenido | **Cambia:** les pasa las clases (§9) |
| App, persistencia de heridas | `herido`, `incapacitado` y `muerto` pasan al Mundo | **Queda.** El equipo y el daño del escudo no pasan al Mundo |
| Terminal, `letra_de` (`encuentro.rs`) | Grupo A, B, C…; `g` la gente; `s` quien no pelea; `E` el resto | **Cambia:** la `E` pasa a ser la letra de la clase (§7) |
| Contenido, actores | Sin clases | **Cambia:** el príncipe y su sirviente son caballeros |

Nada desaparece: el golpe de hoy es el caso «espada, sin armadura», y una
ficha con la clase persona lo sigue jugando igual.

## 3. Modelo de datos

### 3.1 Tipos del núcleo

Un módulo nuevo, `encuentros/equipo.rs`, con los tipos, las tablas y los
umbrales. Las piezas son fijas, porque cada una tiene sus reglas; las clases
se leen del contenido. Todo lo de la ficha es `Copy` y chico, porque las
fichas se copian en cada pulso.

```rust
enum Arma { Espada, Hacha, Maza, Lanza }
enum Escudo { Chico, Mediano, Grande }
enum Casco { Abierto, Cerrado }
enum Armadura { Coraza, Malla, GambesonMalla, GambesonEscamas }

struct Equipo {
    principal: Option<Arma>,     // None: desarmado
    secundaria: Option<Arma>,    // nunca Lanza
    escudo: Option<Escudo>,
    casco: Option<Casco>,
    armadura: Option<Armadura>,
    heridas_escudo: u8,          // 0 sano, 1 dañado, 2 destruido
}

struct IdClasePersonaje(u8);

/// Una clase de personaje del contenido: su clave y su equipo.
struct ClasePersonaje { clave: Caracteristica, equipo: Equipo }

/// Las clases del contenido, como las usa el encuentro.
struct ClasesPersonaje {
    clases: Vec<ClasePersonaje>,          // el índice es el IdClasePersonaje
    sin_clase: IdClasePersonaje,          // persona, en el contenido base
    guardia: IdClasePersonaje,
    guardia_ciudad: IdClasePersonaje,
    soldado: IdClasePersonaje,
}

/// Un lado del golpe, sin posiciones.
struct Lado { ataque: i16, defensa: i16, golpes: u8, equipo: Equipo }

/// Un golpe posible: quién pega, a quién y con qué ayuda de los compañeros.
struct Encaro { atacante: Lado, defensor: Lado, companeros: i16, desprevenido: bool }
```

- Cada pieza tiene una clave fija (`clave()`: `espada`, `escudoMediano`,
  `cascoAbierto`, `gambesonMalla`…), con la que la nombran los archivos.
- `Ficha` suma `equipo: Equipo` y `clase_personaje: Option<IdClasePersonaje>`.
  La clase sirve para la presentación (la letra) y para la sincronía con el
  actor (§3.3); las reglas solo miran el equipo. Los dos entran en la
  igualdad de fichas, así que el certificado de cierre ya los cubre.
- `Lado` y `Encaro` salen de una ficha y su rival con
  `Encuentro::encaro(antes, i, j)`, o de un `Combatiente` en la estimación
  de la carga (§6). Así la cuenta del golpe no depende de posiciones y la
  usan igual las reglas, la IA y la carga.
- `Ficha` se construye en dos lugares, los dos en `generacion/colocacion.rs`
  (actor y genérico); las pruebas la sacan de ahí.
- **Invariante:** la secundaria nunca es una lanza. Se comprueba al cargar
  las clases (§3.4).

### 3.2 Tablas y umbrales

Funciones puras en `equipo.rs`:

- `proteccion(arma, armadura) -> i16`: lo que la armadura suma al número para
  herir. Sale de la tabla del diseño §5 restando 15: espada contra malla, 5;
  maza contra gambesón, 2; lanza contra coraza, 2; y así.
- `heridas(arma) -> u8`: 1 la espada, 2 las armas de guerra. El golpe
  desarmado hace 1.
- `bono_escudo(escudo) -> i16`: 3 el mediano, 4 el grande, 0 el chico.
- `dano_escudo(arma) -> (i16, u8)`: número para dañarlo y heridas que le
  hace (espada 20 y 1, hacha 14 y 2, maza 15 y 1, lanza 18 y 1).
- `salvaciones(&Encaro) -> impl Iterator<Item = (Pieza, i16)>`: casco
  abierto 15, casco cerrado 11, escudo chico 15, en ese orden. Ninguna si el
  defensor está desprevenido; el escudo chico, tampoco si está incapacitado.
- `alcance(arma) -> u8`: 2 la lanza, 1 el resto.
- **Umbrales**, el número que tiene que sacar el d20:
  - `umbral_acierto(&Encaro, arma) -> i16`: 10 + defensa del defensor +
    compañeros − lo que suma el atacante (§4.2);
  - `umbral_herida(&Encaro, arma, con_escudo) -> i16`: el de acierto, más 5,
    más la protección;
  - el 20 siempre llega y el 1 nunca, en los dos.

### 3.3 Asignación

`Encuentro::generar` y `generar_forzado` reciben `&Arc<ClasesPersonaje>`; la
app pasa las que leyó del contenido y el encuentro las guarda. En
`generacion/colocacion.rs`, al armar las fichas:

- **Actores:** la clase es la característica del actor que está en
  `ClasesPersonaje`. Sin ninguna, `sin_clase`. La clase por defecto no se
  escribe en el actor: solo decide su equipo y su letra.
- **Genéricos:** `ClaseGenerico::Guardia`, `GuardiaCiudad` y `Soldado` usan
  la clase que `ClasesPersonaje` les da. `Sirviente` y `Gente` van sin clase
  y sin arma (no pelean).
- **Dos clases:** los actores del contenido se revisan al cargar (§3.4). Si
  al armar el encuentro un actor tiene dos, porque un evento le sumó una, el
  encuentro da error de contenido.
- **Durante el encuentro:** `aplicar_comandos` ya revisa que un evento no
  deje distintos la ficha y su actor (heridas, `fuerte`, `agil`). Suma la
  clase a esa misma revisión: si un evento le cambia la clase a un actor que
  está peleando, es el mismo error de sincronía. Así el equipo no puede
  quedar viejo sin que nadie lo note.
- El equipo vive solo en el encuentro: no se escribe en el Mundo, y el daño
  del escudo se olvida al terminar.

### 3.4 Contenido

Dos archivos nuevos en `content/base/`, al lado de `caracteristicas.ron`:

```ron
// equipamiento.ron: el nombre de cada pieza.
(
    armas:     [(clave: "espada", nombre: "Espada"), (clave: "hacha", nombre: "Hacha"), ...],
    escudos:   [(clave: "escudoChico", nombre: "Escudo chico"), ...],
    cascos:    [(clave: "cascoAbierto", nombre: "Casco abierto"), ...],
    armaduras: [(clave: "coraza", nombre: "Coraza"), ...],
)
```

```ron
// clases.ron: las clases, quién usa cada una y qué llevan.
(
    clases: [
        (
            clave: "caballero", nombre: "Caballero", descripcion: "...", letra: "C",
            principal: "lanza", secundaria: "espada", escudo: "escudoMediano",
            cabeza: "cascoAbierto", cuerpo: "gambesonMalla",
        ),
        (clave: "persona", nombre: "Persona", descripcion: "...", letra: "E", principal: "espada"),
        ...
    ],
    sin_clase: "persona",
    participantes: (guardia: "guardiaDeCiudad", guardiaCiudad: "guardiaDeCiudad", soldado: "guerreroPesado"),
)
```

- **Carga:** en `contenido.rs`, como `gente.ron`. La app arma dos cosas en
  el mismo orden: `ClasesPersonaje` para el núcleo, y el nombre, la
  descripción y la letra de cada clase para la presentación, que se buscan
  por `IdClasePersonaje`.
- **Todas las piezas son optativas en una clase,** también la principal: sin
  ella, la clase pelea desarmada (diseño §4).
- **Un solo catálogo de características:** las entradas de `clases.ron` se
  suman a las de `caracteristicas.ron`. La ficha del actor y el resto del
  código siguen viendo un solo catálogo.
- **Descripción optativa:** en los dos archivos. `DescripcionCaracteristica`
  pasa a tener `descripcion: Option<String>`; sin ella, la ficha del
  campamento ya dice «Sin descripción disponible».
- **Seguridades:** si alguna falla, el contenido no carga y el error dice qué
  archivo y qué clave.
  - cada pieza del código tiene su nombre, y no hay claves que el código no
    conozca;
  - una clase solo nombra piezas que existen, en el lugar que les
    corresponde, y nunca lleva la lanza de secundaria;
  - `sin_clase` y los tres participantes nombran clases que existen;
  - una clave no está a la vez en `clases.ron` y en `caracteristicas.ron`;
  - un actor no tiene dos clases;
  - la letra es una letra de cualquier lengua, mayúscula o minúscula
    (`char::is_alphabetic`), que ocupa una columna (`unicode-width`, como los
    adornos), y no es `x`, `s` ni `g`, que ya dicen algo en el tablero.
- **Contenido base:** las seis clases del diseño §9.1, y `caballero` en
  `principe_perdido.ron` y en `sirviente.ron`. Ninguna clase lleva hacha
  todavía.

### 3.5 Los nombres en el código

Ya hay otras «clases» en el código, y el tipo nuevo no se confunde con
ellas:

- `ClaseGenerico` dice qué es un participante sin nombre (guardia, soldado,
  gente), y `ClasesPersonaje` dice qué clase usa cada uno.
- `vigilancia.rs` tiene un `Rol` con su `ClaseRol`: para qué está cada guardia
  en un encuentro (entradas, guardaespaldas, tesoro, calabozo). No se junta
  con la clase, porque son cosas distintas: la clase dice quién es alguien,
  va con él y es una característica; aquella tarea se reparte al armar cada
  encuentro, y un guardia de ciudad puede tener cualquiera.
- `reparto.rs` tiene un `Clase` para los tipos de encargo (buscar, acometer,
  línea).

- **Decidido (2026-12-24): en el código se llama `ClasePersonaje`,** «clase
  de personaje», como en los juegos de rol. En el código «clase» quiere decir
  «tipo de algo»: hay catorce tipos que empiezan con `Clase`, tres se llaman
  `Clase` a secas, y cada genérico ya lleva un campo `clase`
  (`Identidad::Generico { clase: ClaseGenerico }`). Si la ficha sumara otro
  campo `clase`, un guardia tendría dos «clases» distintas a la vez. Los tipos
  nuevos son `ClasePersonaje`, `ClasesPersonaje` e `IdClasePersonaje`, y el
  campo de la ficha es `clase_personaje`. En el juego sigue siendo «clase»,
  y el archivo sigue siendo `clases.ron`, para no alargar los nombres del
  contenido.
- **Descartado (2026-12-24):** cambiarle el nombre a la tarea de vigilancia.
  Hacía falta solo si lo nuevo se llamaba «rol»; como se llama «clase», queda
  como está.

## 4. Resolución del golpe

`resolver_golpes` sigue resolviendo todos los golpes del pulso desde la
instantánea `antes`, con muerte mutua posible. Cambia lo que pasa dentro de
cada golpe `(i, j)`.

### 4.1 Cómo golpear: las preguntas y la decisión

A quién atacar lo sigue eligiendo la IA como hoy. Cómo golpearlo también lo
decide la IA (diseño §6), con preguntas que le responden las reglas.

**Las preguntas** (reglas, en `equipo.rs`). Son funciones puras, sin azar,
sobre un `Encaro`. Responden en caras del d20, de 0 a 20, para que las
cuentas sean enteras. Salen de los umbrales del §3.2, así que dicen lo mismo
que la resolución:

- `caras_acierto(&Encaro, arma)`: cuántas caras aciertan a la persona; en una
  reacción, cuántas la frenan.
- `caras_herida(&Encaro, arma, con_escudo)`: cuántas la hieren, con el escudo
  puesto o ya destruido. No cuenta las salvaciones.
- `caras_escudo(arma)`: cuántas dañan el escudo.
- `caras_salvacion(&Encaro)`: cuántas lo salvan, con todas sus tiradas.
- `golpes_para_incapacitar(&Lado, arma)` y `golpes_para_romper(&Equipo, arma)`.

**La decisión** (IA, en `direccion/`):

- `elegir_golpe(&Encaro, armas) -> FormaDeGolpe`, sobre valores y sin
  posiciones, para que la use también la carga.
- `Encuentro::como_golpear(antes, i, j) -> Option<FormaDeGolpe>`, que arma el
  `Encaro` de la ficha y su rival y le pasa las armas que llegan a `j` (§5).

```rust
struct FormaDeGolpe { arma: Option<Arma>, al_escudo: bool }  // arma None: desarmado
enum Intento { ..., Atacar(usize, FormaDeGolpe), ... }
```

- **La cuenta** (diseño §6): los intentos promedio para dejar al rival fuera
  de combate por cada camino.
  - Directo: `golpes_para_incapacitar / caras_herida(con escudo)`.
  - Por el escudo: `golpes_para_romper / caras_escudo`, más
    `golpes_para_incapacitar / caras_herida(sin escudo)`.
  - En cada tramo, el arma que mejor sirve para ese tramo. La forma devuelta
    es la del primer golpe del camino.
  - Se compara con fracciones enteras, sin flotantes. Un camino con 0 caras
    no se toma. El casco no entra.
- **Gana el camino más corto.** En empate, la persona; después, el arma con
  más heridas; después, la principal.
- **Sin escudo en juego:** si el rival no tiene escudo mediano o grande, si
  está destruido, o si está incapacitado o desprevenido, va directo a la
  persona con el arma que más caras de herida tenga.
- **Ataques:** los seis lugares de la IA que hoy emiten `Intento::Atacar(j)`
  llaman a `como_golpear` y ponen la forma en el intento.
  `resolver_golpes` usa la del intento.
- **Reacciones:** las dispara la regla, como hoy, y `fase_golpes` llama a
  `como_golpear`. Las reglas ya le consultan cosas a la dirección (como
  `en_carrera`), así que no es una dependencia nueva.

### 4.2 Golpe a la persona

```
suma_atacante = ataque − penalidad_herido
              + (5 si i tiene arma y j no) − (5 si i no tiene arma)
              + (10 si j está incapacitado)
defensa_j     = 0 si desprevenido, si no: defensa + bono_escudo(si es mediano o grande,
                no está destruido y j no está incapacitado)
proteccion_j  = 0 si desprevenido, si no: proteccion(arma, armadura_j)
umbral_acierto = 10 + defensa_j + compañeros − suma_atacante
margen        = dado − umbral_acierto
acierto       = dado == 20 || (dado != 1 && margen >= 0 && !parado)
herida        = (dado == 20 || margen >= 5 + proteccion_j) && !invulnerable
```

- **Desaparece** el `golpes == 2` automático: el incapacitado tiene +10.
- **El incapacitado no usa el escudo:** ni el bono ni la salvación del chico
  (diseño §6). El casco lo salva igual.
- **El desprevenido no recibe nada del equipo:** ni la armadura, ni el
  escudo, ni las salvaciones (diseño §3). Conserva lo de los compañeros.
- `parado` no cambia: compara el margen con los compañeros.
- **Salvación:** si hay herida, se tira un d20 por cada pieza de
  `salvaciones`, en orden, hasta que una llegue. Si alguna llega, no hay
  herida (diseño §7). Se tira también contra el 20 y contra el incapacitado,
  pero no por el desprevenido. Solo se tira si la ficha tiene la pieza, así
  que sin casco ni escudo chico no se gasta azar.
- **La herida suma `heridas(arma)`** a `golpes`, con tope 3.
- **Acorralado:** sin casilla para ceder, el golpe hiere como hoy, con
  `heridas(arma)` y con salvación.
- Reacción que acierta: frena, como hoy, aunque la persona se salve.

### 4.3 Golpe al escudo

```
dado >= dano_escudo(arma).0  →  heridas_escudo += dano_escudo(arma).1  (tope 2)
```

- Sin rasgos, compañeros ni margen: el d20 contra el número de la tabla
  (diseño §6).
- Sin acierto justo ni empujón. El golpe que daña el escudo se queda ahí:
  nunca pasa a la persona.
- Una reacción que daña el escudo frena el movimiento.
- Con el escudo destruido, deja de sumar su bono y deja de ser un blanco.
- Un aliado `invulnerable` en pruebas tampoco pierde el escudo.

### 4.4 Orden de los dados

Por golpe, en el orden de `golpes` (el `BTreeMap` de hoy): primero el d20 del
golpe, después las salvaciones si hacen falta. Las heridas del acorralado se
salvan en la fase de ceses, con su propio d20, en el orden de `ceses`. Así
la misma semilla da siempre el mismo combate.

## 5. Alcance: el cubo de golpe

El contrato 17 define `alcance_golpe(atacante)` como una consulta aparte del
contacto, que hoy da 1. Todavía no está en el código: si este plan llega
antes, la crea con la misma firma (§8).

- `alcance_golpe(f)` = el mayor `alcance` entre sus armas: 2 si lleva lanza.
  `llega(a, b, arma)` dice si un arma en `a` llega a `b`.
- **Con las acrobacias** (PLAN-2026-100, 2026-12-26): el alcance 1 de toda
  arma es el contacto más el cubo de golpe del contrato 17 §6.1.3, que suma
  un nivel arriba o abajo. Se conserva el contacto porque por una escalera el
  cubo lo corta el escalón. La lanza llega a dos solo en el mismo nivel. El
  mapa de peligro usa el mismo cubo; la postura no, porque no ve a nadie en
  una pared ni en el agua.
- **Llegar a dos casillas:** `b` está a alcance 2 de `a` si está a alcance 1,
  o si ninguna de las casillas del medio es pared ni sólido. Las del medio
  son, en cada eje, la del centro si la diferencia es 2, o las dos puntas si
  es 1: una casilla cuando el golpe va recto o en diagonal, y dos o cuatro
  cuando va en otro ángulo. Así no rodea una pared por una diagonal. Una
  persona en el medio no corta el golpe (diseño §8).
- **Quién lo usa:** la generación de `Intento::Atacar` (los seis lugares del
  §2), la reacción de `fase_golpes` y, desde la etapa 5, el mapa de peligro
  y la postura (§6). `como_golpear` lo usa por arma: a dos casillas solo
  llega la lanza.
- **Quién no:** `contacto()`, `bono_por_companeros`, recoger, abrir, tomar,
  liberar, formarse y percibir.
- ~~**Costo:**~~ **Reemplazado por el §6.2** (2026-12-24): este punto solo
  miró el chequeo de un par de casillas, no las listas por casilla que piden
  el mapa de peligro y la postura. Decía: el chequeo de dos casillas mira hasta cuatro casillas del medio,
  y solo para quien lleva lanza.

## 6. IA

- **Atacar:** la IA elige a quién como hoy, y cómo con `como_golpear`, que
  va en el intento (§4.1).
- **Estimación de la carga** (`Combatiente` en `postura/choque.rs`): guarda
  el equipo, arma el `Encaro` con sus valores y elige el golpe con
  `elegir_golpe`, con todas las armas, porque en el choque todos quedan en
  contacto. `hiere()` devuelve las heridas que espera hacer por golpe: lo
  que aguanta el otro dividido por los intentos del camino elegido. Esta vez
  sí cuenta las salvaciones, porque estima daño y no elige camino. Con espada
  contra alguien sin armadura ni casco da lo mismo que hoy. Así la IA no
  carga contra un caballero creyendo que lo hiere con 15. Puede leer el
  equipo del rival, porque la IA puede ver el estado interno.
- **Pesos de la postura** (`acierto_relativo`): quedan. Es un peso relativo
  entre el golpe que se recibe y el que se devuelve, y hoy ya no mira los
  rasgos de nadie. Si las pruebas muestran que la postura juzga mal a los
  bien armados, pasa a las preguntas del §4.1 en un cambio aparte, no como
  parche.
- **Mapa de peligro y postura** (etapa 5): hasta la etapa 4 siguen con alcance
  1, y un lancero puede pegarle a quien se acerque sin que el mapa lo prevea.
  En la etapa 5 cuentan el alcance de cada rival. Antes de tocarlos se
  inventaría cada uso del contacto en `peligro.rs`, `amenaza.rs` y la
  postura, diciendo cuál pasa al alcance y cuál queda en contacto, por
  ejemplo dónde puede pegar un rival y dónde hay que pararse para atacar. Ese
  inventario se revisa con el usuario antes del código. La IA sigue sin
  buscar a propósito la distancia de la lanza.
- **Las clases no cambian la IA:** decide por el equipo, no por el nombre de
  la clase, así que una clase nueva del contenido no pide código.

### 6.1 Inventario de la etapa 5 (aprobado, 2026-12-24)

La regla para clasificar cada uso del contacto:

- **Pasa al alcance** lo que responde «desde dónde puede pegar alguien»:
  dónde llega un rival, cuándo puede pegar, quién recibe la reacción al
  salir y quién golpea a quién en el choque simulado.
- **Queda en contacto** lo que responde «dónde se para alguien»: los lugares
  para atacar, a dónde se acerca cada uno, el freno de quien queda trabado,
  los compañeros de al lado y las cadenas de una formación. Así la IA no
  busca a propósito la distancia de la lanza (diseño §8).

El alcance de cada ficha sale de `alcance_golpe` (§5). Quien no lleva lanza
sigue con el contacto, así que sin lanceros nada cambia.

| Lugar | Qué responde | Queda o cambia |
|---|---|---|
| `peligro.rs`, el control de cada bando | Las casillas pegadas a sus fichas: frenan al otro y son la meta de sus vías | Queda |
| `peligro.rs`, `alcanzan_pronto`, quién está trabado | Si un rival ya está pegado a uno de los suyos | Queda |
| `peligro.rs`, `alcanzan_pronto`, qué casillas golpea | Dónde puede pegar un rival el próximo pulso | **Cambia** |
| `peligro.rs`, `ataque` | Cuánto tarda un rival en poder pegar en una casilla | **Cambia** |
| `peligro.rs`, `apertura` | Dónde pararse para atacar a un blanco antes de que llegue su apoyo | Queda |
| `amenaza.rs`, `anotar_amenaza` | Por dónde vino el rival que se trabó con uno de los nuestros | Queda |
| `postura.rs`, el freno de `llegadas_rivales` | Las casillas pegadas a los nuestros frenan al rival | Queda |
| `postura.rs`, lugares de ataque del rival (en la exposición) | Desde dónde nos puede pegar un rival | **Cambia** |
| `postura.rs`, compañeros al lado en la exposición y la réplica | El bono de los compañeros, que es de contacto | Queda |
| `postura.rs`, la réplica (`devuelto`) | A quién le devuelven el golpe los nuestros | **Cambia** |
| `postura.rs`, la llegada de la alerta | Cuándo un rival puede pegar en una casilla nuestra | **Cambia** |
| `postura.rs`, `distancia_al_contacto` (`pasos_en_guardia`) | Hacia dónde avanza el frente | Queda |
| `postura.rs`, `amenaza()` | Cuándo puede un rival pegar en cada casilla | **Cambia** |
| `postura.rs`, `rutas`, reacciones al salir | Cuántos rivales reaccionan si me voy de esta casilla | **Cambia** |
| `postura.rs`, `casillas_de_ataque` | Dónde pararse para atacar | Queda |
| `choque.rs`, `toca`, la casilla de ataque, `contra`, `vienen` | Dónde se paran los nuestros y los rivales en la carga simulada | Queda |
| `choque.rs`, `choque`, quién golpea a quién | Quién le pega a quién en el choque simulado | **Cambia** |
| `formacion.rs`, cuándo llega el rival a la formación | Cuándo un rival puede pegarle a la formación | **Cambia** |
| `formacion.rs`, el freno | Las casillas pegadas a los rivales frenan | Queda |
| `formacion.rs`, la exposición de cada casilla | Cuántos lugares de ataque tocan a cada uno | Queda, ver la duda |
| `simulacion.rs`, ataques, cadenas, plantados y destinos | Dónde se paran y quién queda trabado en la carga simulada | Queda |

- **Duda:** la exposición de la formación cuenta los lugares para atacar
  pegados a cada uno, no quién le puede pegar. Si queda en contacto, una
  formación no se cuida más de un lancero que de un espadachín. En este
  plan queda en contacto; que la IA tenga en cuenta a los lanceros al
  formarse, y que busque a propósito la distancia de la lanza, quedan como
  trabajo posterior del PLAN-2026-096, para un plan propio.
- ~~**Cómo:**~~ **Reemplazado por el §6.2** (2026-12-24). Decía: `Base` suma, por casilla, las casillas a dos que no corta una
  pared (`alcance_dos`, §5), y cada consulta que cambia usa las de contacto o
  también esas según el alcance de la ficha. Se calcula una vez por
  lugar conocido, como los contactos, y solo se mira si hay algún lancero.

### 6.2 El alcance en las capas del código (reemplaza el «Costo» del §5 y el «Cómo» del §6.1)

**Qué estaba mal.** El §5 y el §6.1 trataron el alcance a dos como un
cálculo nuevo de la postura y del mapa de peligro, y no lo ubicaron en las
capas que ya tiene el código (contrato 16, §4.2). Implementado así:

- el esqueleto de la postura armaba, para cada casilla, sus casillas a dos
  preguntándole al terreno casilla por casilla (celda, obstáculo, puerta),
  cada vez que cambiaba el grafo, y solo «si hay algún lancero»;
- el mapa de peligro hacía lo mismo en cada consulta;
- la postura buscaba en un mapa si cada rival es lancero en cada vuelta de
  sus recorridos (13 millones de veces en la medición).

El banco y la medición por etiquetas lo mostraron: el pulso pasó de 5,2 a
5,8 ms; el 82 % era el esqueleto y el 22 % `amenaza()`. Armar las casillas a
dos le costaba al esqueleto 6,9 ms por vez, cuando el grafo de pasos entero
cuesta 1,9 ms.

**Cómo está armado hoy el contacto**, que es el modelo a seguir:

| Capa | Qué guarda o responde |
|---|---|
| `terreno.rs`, las reglas | `contacto(a, b)` y `contactos(p)`: la regla, sin caché |
| `GrafoPasos` | En una sola pasada por el terreno conocido, los pasos de cada casilla con suelo y si cada uno pone en contacto. Se guarda en la pizarra por memoria del grupo y por geometría real, y se comparte por `Arc` |
| `Perspectiva` y el mundo real | `contactos(p)` lee el grafo y, si no tiene el dato, cae en la regla |
| `Encuentro::contacto(a, b)` | Un par de casillas: la regla directa, que es barata |
| `EsqueletoEvaluador` | Copia los contactos del grafo a índices propios, una vez por grafo |
| `Evaluador`, `MapaPeligro` | Leen esas listas |

**El nuevo diseño** pone el alcance en las mismas capas que el contacto:

1. **La regla queda en `terreno.rs`.** `alcance_dos(a, b)` no cambia.
   `a_dos(p)` devuelve `Vecinos`, que ya tiene lugar para 16 casillas, las
   del anillo a dos: no reserva memoria. Es la regla sin caché.
2. ~~**El grafo de pasos guarda las casillas a dos**~~ **Reemplazado por el
   §6.3** (2026-12-24). Decía: el grafo guarda las casillas a dos de cada casilla con suelo,
   en la misma construcción que los contactos, con el mismo formato (un
   índice de inicio por casilla y una lista). Para no repetir preguntas al
   terreno, la construcción anota una vez por casilla si deja pasar el golpe
   (ni pared ni sólido en la casilla y la de arriba, ni obstáculo, ni puerta
   cerrada) y el anillo de cada casilla se resuelve con esas marcas. Solo
   entran casillas con suelo, como en los contactos, porque son las únicas
   donde alguien puede estar. Se arma siempre, haya lanceros o no: es un
   dato del terreno, no de quién pelea. Así se va el «si hay algún
   lancero». `GrafoPasos::a_dos(p)` dice «Igual que `terreno::a_dos`», como
   las demás consultas del grafo, y la verificación de la pizarra lo compara
   con lo demás.
3. ~~**`Perspectiva::a_dos(p)`**~~ **Reemplazado por el §6.3** (2026-12-24).
   Decía: `Perspectiva::a_dos(p)` lee el grafo y, si no tiene el dato, cae en la
   regla, igual que `contactos(p)`.
4. **Los pares siguen con la regla.** `Encuentro::llega` y `alcanza` miran un
   par de casillas, como `Encuentro::contacto`: hasta cuatro casillas del
   medio, sin caché.
5. ~~**El esqueleto copia las casillas a dos del grafo**~~ **Reemplazado por
   el §6.3** (2026-12-24). Decía: el esqueleto copia las casillas a dos del grafo a índices propios,
   como los contactos, pero recién la primera vez que alguien las pide
   (`OnceCell`). Sin lanceros nadie las pide y no se copian. La copia sale
   del grafo, así que no le pregunta nada al terreno.
6. **El alcance de cada ficha se anota una vez**, no se busca en los
   recorridos:
   - `Combatiente` guarda su `alcance` (de `alcance_golpe`) al armarse;
   - el `Evaluador` guarda el alcance de cada rival junto a `fuentes`, en el
     mismo orden, para los recorridos por rival (`amenaza`, la alerta, la
     llegada a la formación, el intercambio);
   - `MapaPeligro` guarda el alcance de cada rival junto a sus tiempos en
     `alcance_rival`, en vez de un conjunto de lanceros aparte.
7. **Un solo mapa de lugares en el intercambio.** Cada lugar de ataque dice a
   cuál de los nuestros toca y a qué distancia: 1 o 2. Los de distancia 2
   solo se arman si algún rival tiene alcance 2, y cada rival solo toma los
   lugares a su alcance. Reemplaza al segundo mapa de lugares para la lanza.
8. **Sin cambios de comportamiento.** Lo que pasa al alcance y lo que queda en
   contacto es lo aprobado en el §6.1. Cambia dónde se calcula, no qué se
   calcula: las suites y el banco tienen que dar lo mismo que la
   implementación anterior de la etapa 5.

**Qué se va del código actual de la etapa 5:** el `a_dos` del esqueleto
armado con las reglas y su «si hay algún lancero»; el `a_dos` del mapa de
peligro en cada consulta; `lanceros` de `MapaPeligro`; la búsqueda de
`Evaluador::lancero` en los recorridos; el segundo mapa de lugares del
intercambio; la lista que arma la llegada a la formación por rival y casilla.

~~**Costo esperado.**~~ **Reemplazado por el §6.3** (2026-12-24): la
construcción del grafo no creció un 10 % sino un 57 %. Decía: el grafo suma, por casilla con suelo, una marca y el
anillo de 16 casillas resuelto con marcas. Hoy ya hace, por casilla, unas
cien preguntas al terreno para los pasos y los contactos, así que calculo
que la construcción crece alrededor de un 10 %. Todo lo demás lee listas ya
hechas.

**Cómo se verifica:** la misma medición por etiquetas (`medicion_pulsos`,
todos los escenarios, 150 pulsos, semilla 7) contra la etapa 4. Se aceptan:
- el pulso dentro de un 3 % de la etapa 4;
- `EsqueletoEvaluador` y `amenaza` cerca de lo que costaban en la etapa 4;
- el crecimiento de `GrafoPasos::construir`, informado aparte.

Si no se llega, se informa antes de cerrar la etapa.

**Resultado** (2026-12-24, dos corridas por versión en orden inverso, para
separar el ruido de la máquina, que llega al 4 %): el pulso quedó un 6,5 %
arriba de la etapa 4, fuera del criterio. `EsqueletoEvaluador` volvió a
costar casi lo de la etapa 4 (211 → 233 ms). `GrafoPasos::construir` pasó de
1,95 a 3,1 ms por vez. Se corrige en el §6.3.

### 6.3 Corrección del §6.2: las casillas a dos, solo donde se usan (reemplaza los puntos 2, 3 y 5 y el costo esperado del §6.2)

**Qué estaba mal.** El §6.2 trató las casillas a dos como un dato del
terreno, igual que los contactos, y las puso en el grafo de pasos. Esa
comparación no sirve:

- Los contactos salen gratis de los pasos: son los mismos vecinos que el
  grafo ya calcula para caminar, con una marca.
- Las casillas a dos son un trabajo nuevo: el anillo de 16 casillas de cada
  casilla y, para cada una, si el golpe pasa por las del medio.

Puestas en el grafo, se arman para todo el mapa cada vez que se arma el
grafo, es decir, cada vez que el grupo recuerda algo nuevo. Eso pasa aunque
nadie lleve lanza y esté donde esté el lancero. El alcance es del arma, no
del terreno.

**Medido** (2026-12-24, `medicion_pulsos`, todos los escenarios, 150 pulsos,
semilla 7, con etiquetas temporales que después se sacaron):

| Qué | Veces | Total | Por vez |
|---|---|---|---|
| El grafo arma las casillas a dos | 717 | 724 ms | 1,0 ms |
| El esqueleto las copia del grafo | 143 | 68 ms | 0,5 ms |
| El mapa de peligro pide el anillo de una casilla | 11.625 | lee el grafo | — |

- **El grafo hace trabajo que nadie usa.** Se arma 717 veces, pero el
  esqueleto pide las casillas a dos solo 143 veces. El mapa de peligro pide
  anillos sueltos, de pocas casillas.
- **Los 300 ms de más en `Evaluador::nuevo` no eran del evaluador.** Su
  trabajo propio cuesta 42 ms en toda la medición, unos 5 µs por vez. El resto
  es el grafo, que se vuelve a armar adentro (en `perspectiva_de`) cuando el
  grupo recordó algo nuevo, y el esqueleto.
- **Sin las casillas a dos del grafo,** el pulso quedaría un 1,5 % arriba de
  la etapa 4, dentro del ruido.

**Inventario: quién usa las casillas a dos y qué pregunta.**

| Lugar | Qué pregunta | Casillas | Queda, cambia o desaparece |
|---|---|---|---|
| `terreno::deja_pasar_golpe` | Si una casilla corta el golpe | Una | Queda |
| `terreno::medio` | Las casillas del medio de un golpe a dos | — | **Cambia**: tabla fija (punto 2) |
| `terreno::alcance_dos`, `Encuentro::llega` y `alcanza` | Si un arma en `a` llega a `b` | Un par | Queda |
| `terreno::a_dos_con` y `a_dos` | El anillo de una casilla | Una | Queda |
| `GrafoPasos`: `inicio_a_dos`, `a_dos`, `construir_a_dos` y `a_dos(p)` | Las casillas a dos de todo el mapa | Todo el mapa | **Desaparece** |
| `Perspectiva::a_dos` | El anillo de una casilla | Una | **Cambia**: la regla directa (punto 4) |
| `peligro.rs`, `ataque` (en `llegada_rival` y sus variantes) | Cuándo puede pegar un rival en una casilla | Pocas: las vecinas de una ficha, los contactos de un blanco, una entrada | Queda; lee `Perspectiva::a_dos` |
| `peligro.rs`, `alcanzan_pronto` | Dónde puede pegar un rival el próximo pulso | Pocas | Queda; lee `Perspectiva::a_dos` |
| `EsqueletoEvaluador`: `grafo` y `a_dos` (`OnceCell` copiada del grafo) | Las casillas a dos de cada casilla del esqueleto | Todo el mapa | **Cambia**: las arma el esqueleto (punto 3); el campo `grafo` desaparece |
| `Evaluador::amenaza` | Cuándo puede pegar un rival en cada casilla | Todo el mapa | Queda; lee el esqueleto. Es la única pregunta sobre todo el mapa |
| `amenaza_mas_cercana`, el intercambio (lugares y réplica), `rutas` (reacciones), `formacion.rs` (`primero`) y `choque.rs` (`pega`) | Alrededor de los nuestros o de la formación, o un par | Pocas | Quedan; leen el esqueleto |
| `Combatiente.alcance`, `alcance_fuentes` y `alcance_rival` | El alcance de cada ficha, anotado una vez | — | Quedan |

La idea que se habló antes de escribir esto («a dónde le pega cada lancero a
partir de las casillas a las que llega él») no alcanza tal cual: `amenaza` pregunta por
todo el mapa, porque las llegadas de cada rival cubren todo lo que puede
recorrer. Por eso hace falta tener armadas las casillas a dos de todo el
mapa, pero solo para la postura y solo cuando hay lanceros.

**El nuevo diseño:**

1. **El grafo de pasos vuelve a ser el de la etapa 4.** Desaparecen sus
   casillas a dos. Vuelve a ser un caché de `terreno::vecinos`: todo lo que
   guarda sale de los pasos.
2. **La regla recorre el anillo con una tabla fija** (propuesta mía, no
   pedida). Hoy `medio` devuelve siempre cuatro casillas aunque repita: en un
   golpe recto o en diagonal es una sola casilla, y en los otros ángulos son
   dos. Una tabla con los 16 desplazamientos del anillo y sus casillas del
   medio, sin repetir, da el mismo resultado mirando hasta 24 casillas por
   anillo en vez de 64. Es la misma regla, escrita de otra forma.
3. **El esqueleto arma sus casillas a dos al crearse**, con la regla. Para no
   repetir preguntas al terreno, anota una vez por casilla si deja pasar el
   golpe, como hacía el grafo.
   - **Cuándo:** solo si en el encuentro alguien que pelea lleva lanza. Si
     no, quedan vacías. La condición no cambia durante el encuentro, porque
     el equipo se reparte al empezar.
   - **Por qué al crearse y no la primera vez que alguien las pide:** el
     esqueleto se guarda en la pizarra y no tiene el terreno a mano cuando
     alguien las pide. Armarlas después obligaría a pasarle el terreno a cada
     consulta.
   - **Vuelve el «si alguien lleva lanza»** que el §6.2 había sacado. En la
     primera implementación (5.2) lo lento no era esa condición: el esqueleto
     no anotaba qué casillas dejan pasar el golpe y le preguntaba al terreno
     una y otra vez. Le costaba 6,9 ms por esqueleto. Con la marca, medido,
     cuesta 1,0 ms.
   - **Cuántas veces:** el esqueleto se arma solo cuando hay un combate que
     evaluar. En la medición fueron 372 veces, contra 717 armados del grafo.
4. **El mapa de peligro usa la regla directa**, como `Encuentro::contacto(a,
   b)`, porque pregunta por pocas casillas: 11.625 anillos en toda la
   medición, a 9 µs cada uno con la regla de hoy y menos con la tabla del
   punto 2.
5. **Sin cambios de comportamiento.** Se calcula lo mismo en otro lugar:
   las suites y el banco tienen que dar lo mismo que la 5.4.

**Costo esperado** (las cifras de hoy y las del nuevo diseño salen de la
medición con etiquetas temporales, sin la tabla del punto 2):

| Qué | Hoy (5.4) | Con el §6.3 |
|---|---|---|
| El grafo arma las casillas a dos | 724 ms (717 veces) | Nada |
| El esqueleto | 68 ms (copia, 143 veces) | 387 ms (las arma, 372 veces) |
| El mapa de peligro | Casi nada (lee el grafo) | 105 ms (regla, 11.625 veces) |
| **Total** | **792 ms** | **492 ms** |

Sin la tabla, el pulso quedaría entre un 4 y un 5 % arriba de la etapa 4.
Con la tabla calculo que el esqueleto y el mapa de peligro cuestan alrededor
de la mitad, y el pulso quedaría cerca del 3 %, quizás justo en el límite.
Es una estimación: se mide.

**Cómo se verifica:** la misma medición que el §6.2, contra la etapa 4. Se
aceptan:
- el pulso dentro de un 3 % de la etapa 4;
- `GrafoPasos::construir` como en la etapa 4;
- el costo del esqueleto y del mapa de peligro, informado aparte.

Si no se llega, se informa antes de cerrar la etapa.

### 6.4 Análisis aparte: `perspectiva_de` (no es del equipamiento)

**Qué hace.** Arma lo que conoce una mente:
- el terreno y los elementos que recuerda el grupo, o los reales para el
  lugar;
- el grafo de pasos de ese terreno;
- una copia de las fichas, con las que no conoce fuera del tablero (`salio`).

Reemplazó a la copia entera del encuentro (`escena_conocida_por`,
contrato 16).

**Cumple una función.** Es la forma en que la IA no ve lo que no sabe: las
rutas no esquivan a quien no conoce y el mapa de peligro no cuenta rivales
que no vio. Además, la hipótesis del mapa de peligro mueve fichas en esa
copia (`con_posiciones`).

**Corrección a lo que se informó.** Se dijo que `perspectiva_de` copiaba
todas las fichas en cada llamada y que eso costaba 930 ms. No es así. Medido en las
40.912 llamadas:

| Parte | Total | Por vez |
|---|---|---|
| Copiar las fichas | 6 ms | 0,1 µs |
| Marcar las que no conoce | 58 ms | 1,4 µs |
| La mente del grupo: buscarla en la pizarra y, si el grupo recordó algo nuevo, rearmarla | 1.380 ms | 34 µs |

Rearmar la mente es rearmar la vista (588 veces, 127 ms) y el grafo (588
veces). Casi todo el resto de esos 1.380 ms es el grafo.

**Quién la pide:**

| Lugar | Veces | Mira las fichas |
|---|---|---|
| `Evaluador::nuevo` | 8.114 | No: solo el terreno y el grafo |
| `mapa_rutas` | 6.567 | Sí: la clave de las rutas y quién bloquea |
| `campo_salida` | 5.416 | No |
| `reparto.rs`, el camino a la salida | 5.416 | No |
| `recorrer_rutas` | 4.642 | Sí |
| `leer_rivales` | 3.909 | No |
| `alcanzan_pronto` | 3.059 | Sí |
| `MapaPeligro::calcular` | 1.785 | Sí, y la hipótesis |
| `sigilo.rs`, `camino_a` | 1.206 | No |
| `recorrer_rutas_con` | 866 | Sí |

**Conclusión:**

- **La copia de las fichas no pesa.** Copiar y marcar cuesta 64 ms en toda la
  medición, un 0,3 % de los 19 s. Más de la mitad de las llamadas son de
  lugares que no miran las fichas. Si las fichas se armaran recién cuando
  alguien las pide, se ahorrarían unos 40 ms. No lo propongo ahora: no vale
  el cambio.
- **Lo que pesa es rearmar la mente** cuando el grupo recuerda algo nuevo:
  588 veces, cada una sobre el mapa entero. Cumple una función, porque lo
  que el grupo aprende cambia sus rutas. Con el §6.3 el grafo deja de armar
  las casillas a dos, así que cada rearmado vuelve a costar lo de la etapa 4,
  unos 2 ms.
- **Para más adelante, fuera de este plan:** rearmar solo la parte del mapa
  que cambió. Armar el grafo entero cuesta unos 1,4 s de los 19 s de la
  medición, un 7 %. Es un cambio del contrato 16 y le correspondería un plan
  propio, si el usuario lo quiere.
- **Un detalle:** `alcanzan_pronto` vuelve a preguntar si cada rival es
  visible (`participante_observable_por`), aunque la perspectiva ya marcó los
  que no conoce. Es una pregunta repetida y cuesta poco. Se puede sacar en el
  mismo cambio, si el usuario quiere.

## 7. Sucesos, trazas y presentación

```rust
enum ResultadoGolpe { Fallo, Acierto, EscudoDanado, EscudoRoto }
Suceso::Golpe { atacante, blanco, reaccion, forma: FormaDeGolpe, resultado: ResultadoGolpe }
Suceso::Salvado { ficha, por, pieza }
```

- **`acierto: bool` pasa a ser `resultado`.** Con un `bool` y un campo
  `escudo` aparte, cada consumidor que lee `acierto` tendría que acordarse de
  mirar `escudo`, y uno solo que se olvide lee un golpe al escudo como un
  golpe a la persona. Con el resultado, el compilador marca cada consumidor
  y cada uno decide:
  - **solo la persona** (`Acierto`): el encuadre de la herida, el que busca a
    quién dejaron fuera de combate en `seguimiento.rs`, y la cuenta de
    aciertos de las pruebas;
  - **cualquier golpe** (`..`): el ruido y la alarma de `vigilancia.rs`, y
    los participantes de un comportamiento;
  - **progreso** (`es_progreso`): todo menos `Fallo`, así dañar el escudo
    cuenta para no bloquear un comportamiento.
- **`Suceso::Salvado`** va después del golpe que acertó y no hirió por la
  salvación. `Suceso::Herida` no cambia.
- `Traza::Golpe` suma la forma, la protección y las salvaciones tiradas.
- **App:**
  - la marca del golpe en el tablero (`*` y `-`) mira si el resultado no es
    `Fallo`;
  - el texto del golpe cuenta el escudo («le daña el escudo», «le rompe el
    escudo») con los nombres de `equipamiento.ron`;
  - el encuadre suma dos efectos, «escudo dañado o roto» y «el casco lo
    salva», con su frase debajo de la acción, como los demás;
  - el registro de combate los anota.
- **Letra de la clase:** `FichaEncuentro` suma la letra de la clase de la
  ficha, buscada por `IdClasePersonaje`, y `letra_de` la usa donde hoy pone
  la `E`. El grupo, la gente, quien no pelea y las marcas de herida siguen
  como hoy (diseño §9.1).
- **Color:** sigue diciendo el bando, como hoy (diseño §9.1).
- **Terminal:** en la primera versión, solo texto y la marca en el tablero. El
  sonido va después, como en las etapas de la presentación dramática.

## 8. Coordinación con las acrobacias

- **`alcance_golpe` lo crea el primero que llegue.** Hoy no está en el código
  ni en esta rama: el PLAN-2026-095 todavía no se aprobó. Si al juntar ya
  existe, el equipo solo cambia su valor y suma `llega` por arma. Si no, este
  plan lo crea en la etapa 3, con la misma firma y el cubo de 1 del
  contrato 17.
- **Los mismos lugares:** las dos ramas cambian los seis sitios que emiten
  `Intento::Atacar` y la reacción de `fase_golpes`. Al juntarlas, el cambio
  es el mismo: `contacto()` pasa a `alcance_golpe`.
- **La caída** suma un golpe común por la vía de `golpes`, sin pasar por
  `resolver_golpes`: no tira salvación ni toca el escudo.
- **El derribado** es blanco válido: se le pega con las mismas reglas, sin
  bono por estar en el piso, y usa su escudo.
- **`Ficha`** suma campos en las dos ramas (`equipo` y `clase_personaje` acá;
  derribado y fallos allá): las dos construcciones de `colocacion.rs` van a
  chocar al juntar, y se resuelven sumando los campos.
- **`Encuentro::generar`** suma el parámetro de clases: si las acrobacias
  tocan esas firmas, el choque se resuelve sumando los dos cambios.

## 9. Pruebas

Solo las críticas:

- **Umbrales y tablas:** una prueba por tabla, contra los números del diseño,
  y una que compruebe que las preguntas y la resolución dan lo mismo con el
  mismo dado.
- **Contenido:** una prueba que pase por las seguridades de carga del §3.4,
  y que el contenido base cargue.
- **Golpe:**
  - espada contra malla solo hiere con 20;
  - un arma de guerra deja incapacitado a un sano;
  - el casco salva el golpe entero;
  - el incapacitado se salva con el casco, no con el escudo chico, y tiene
    +10;
  - el desprevenido no recibe armadura, escudo ni casco.
- **Escudo:**
  - el hachazo rompe un escudo mediano de una vez;
  - el golpe al escudo no empuja;
  - el daño al escudo nunca pasa a la persona;
  - la reacción que daña el escudo frena.
- **Alcance:** la lanza llega a dos por encima de una persona y no por encima
  de una pared, ni rodeándola; la reacción del lancero frena a quien se
  acerca.
- **Elección:** los seis casos de la tabla del diseño §6, más la lanza
  contra escudo grande sin armadura, que va a la persona. Contra un
  incapacitado o un desprevenido, nadie va al escudo. La carga con espada y
  sin armadura estima lo mismo que hoy.
- **Sincronía:** un evento que le cambia la clase a un actor que pelea da el
  error de sincronía.
- **Pruebas del núcleo:** arman sus `ClasesPersonaje` en código con todo en
  persona (espada y nada más), así las que fijan dados contra guardias
  genéricos no cambian. Solo cambian las que le pegan a un incapacitado con
  un dado bajo, porque ese golpe deja de ser automático para todos (diseño
  §7). Las de la app cargan el contenido real: donde los guardias ahora
  llevan coraza, casco y escudo chico, se adaptan con cambios mínimos.
- **Combates de prueba:** `CombateDePrueba` fija la clase de cada bando, una
  clave de `clases.ron`, por defecto persona para los dos. Así la serie de
  hoy solo cambia por el golpe al incapacitado, que cambia para todos. Se
  suman combates con las clases del contenido, por ejemplo
  caballeros contra personas, guerreros ligeros contra pesados y guardias de
  ciudad contra ladrones. El hacha, que hoy no lleva ninguna clase, queda
  cubierta por las pruebas del golpe.
- **Banco:** los combates duran más, así que los números de referencia se
  van a mover. Se mide en las etapas 4 y 5, que tocan la IA, sin regrabar.

## 10. Etapas

1. **Modelo, contenido y asignación:** nadie usa el equipo todavía, y el
   juego no cambia.
   - `equipo.rs`, `Ficha.equipo` y `Ficha.clase_personaje`;
   - `equipamiento.ron`, `clases.ron` y su carga, con las seguridades;
   - la descripción optativa de las características;
   - las clases en `generar`, en el `Encuentro` y en la colocación;
   - la clase en la sincronía de `aplicar_comandos`.
2. **Golpe:**
   - los umbrales y las preguntas;
   - protección, heridas por arma, salvaciones, +10 al incapacitado,
     desarmado y escudo;
   - `ResultadoGolpe`, `Suceso::Salvado` y trazas;
   - `como_golpear` y la forma en `Intento::Atacar`, con los consumidores
     revisados uno por uno.
3. **Alcance:** `alcance_golpe` y `llega` por arma, y la lanza a dos, en
   ataques y reacciones.
4. **IA de la carga:** `Combatiente` con el equipo y `hiere()` con las
   preguntas.
5. **Mapa de peligro y postura con el alcance de la lanza,** con su inventario
   revisado antes del código.
6. **Presentación:** la letra de la clase, y los textos, efectos y registro
   de escudo y salvación.
7. **Combates de prueba con clases distintas,** y prueba jugable.

## 11. Decisiones técnicas

Las tomé al bajar el diseño al código. El usuario revisó las once primeras
el 2026-12-24: cambió la 1, la 2 y la 3, y aprobó la 4 a la 11. De la 12 a la
16 salieron del repaso del código, y el usuario las aprobó el mismo día.

1. **Cambiada:** cómo golpear lo decide la IA y va en el intento; la
   reacción usa la misma función (§4.1). Antes era una función de las reglas
   y `Intento::Atacar(j)` no cambiaba.
2. **Cambiada:** se cuentan los intentos para dejar a la persona fuera de
   combate, directo o rompiendo antes el escudo, y gana el camino más corto;
   en empate, la persona. La reacción usa la misma cuenta. Las reglas
   responden preguntas y la IA decide con ellas (§4.1). Antes se comparaban
   probabilidades de un solo golpe y la reacción buscaba frenar; después, por
   un rato, solo los números para herir y para dañar el escudo.
3. **Cambiada:** el desprevenido no recibe nada del equipo, ni armadura, ni
   escudo, ni casco (§4.2). El incapacitado no usa el escudo.
4. **Alcance 2** si ninguna casilla del medio es pared ni sólido (§5).
5. **Mapa de peligro y postura con alcance 1** hasta la etapa 5, que les
   suma el de la lanza antes de cerrar el plan (§6).
6. **Combates de prueba con la clase persona por defecto,** para que la
   serie de hoy solo cambie por el golpe al incapacitado (§9).
7. **La letra de la clase reemplaza solo la `E`:** el grupo sigue con A, B, C…,
   y el sirviente y la gente, con `s` y `g`, sin clase (§7).
8. **La letra es una letra de cualquier lengua que ocupe una columna,** y no
   es `x`, `s` ni `g` (§3.4). Las del chino o el japonés ocupan dos y
   romperían el tablero.
9. **Descartada:** cambiarle el nombre a la tarea de vigilancia (§3.5).
10. **Una segunda clase sumada por un evento** da error de contenido en el
    encuentro (§3.3).
11. **La descripción de las clases también es optativa,** porque entran al
    mismo catálogo que las características (§3.4).
12. **Una sola cuenta del golpe sobre valores** (`Lado`, `Encaro`, umbrales):
    la usan la resolución, las preguntas y la carga, sin repetir la fórmula
    (§3.1 y §3.2).
13. **`acierto` pasa a ser un resultado** con el escudo, en vez de sumar un
    `bool`, para que el compilador obligue a revisar cada consumidor (§7).
14. **La clase entra en la sincronía de `aplicar_comandos`,** igual que
    `fuerte` y `agil` (§3.3).
15. **La carga cuenta las salvaciones** al estimar el daño, aunque la
    elección del camino no las cuente; y los pesos de la postura
    (`acierto_relativo`) quedan como están (§6).
16. **Las pruebas del núcleo usan clases de prueba con todo en persona,** para
    no cambiar las que fijan dados; las de la app usan el contenido real
    (§9).

## 12. Riesgos

- **Combates más largos.** Es buscado (diseño §13.1), pero puede destapar
  trabas que hoy no aparecen porque todo termina rápido. El contador de
  pulsos sin avance de los combates de prueba ayuda a verlas.
- **Bloqueo por falta de progreso:** un comportamiento se bloquea a los 8
  pulsos sin progreso. Con equipo pesado hay más fallos seguidos, aunque los
  aciertos que no hieren empujan y cuentan como progreso. Si las pruebas
  muestran bloqueos falsos, se revisa qué es progreso en una pelea pareja, no
  se sube el número.
- **Lanceros y mapa de peligro:** hasta la etapa 5, la IA va a caminar
  dentro del alcance de una lanza sin preverlo. Si en las pruebas de las
  etapas 2 a 4 eso arruina las cargas, no se emparcha: lo resuelve la etapa 5.
- **Rendimiento de la etapa 5:** el mapa de peligro es la parte más cara de
  la decisión. Contar el alcance por rival se mide con el banco antes de
  cerrar la etapa.
- **Choque al juntar las ramas** en `Ficha`, en `generar` y en los sitios que
  emiten ataques (§8).
