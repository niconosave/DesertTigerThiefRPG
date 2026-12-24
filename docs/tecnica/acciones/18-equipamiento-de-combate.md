# Diseño técnico: equipamiento de combate

| Campo | Valor |
|---|---|
| Versión | 0.5 |
| Estado | Borrador para revisión (2026-12-24), sin código |
| Diseño | [Equipamiento de combate](../../diseno/equipamiento-de-combate.md), acordado |
| Rama | `feature/acrobatics-n-equipment` |
| En paralelo | [Contrato 17, acciones acrobáticas](./17-acciones-acrobaticas.md) (§8) |

## 1. Propósito

Este contrato lleva al código el diseño acordado: cada ficha recibe al
empezar el encuentro el equipo de su clase, y el golpe lo usa. Las reglas se
toman del diseño; acá se dice dónde vive cada cosa, en qué orden se resuelve
y qué piezas del código quedan, cambian o desaparecen.

Las reglas y los números quedan en el código. En el contenido van los
nombres de las piezas y las clases (diseño §9.2).

## 2. Inventario: qué decide hoy sobre el golpe

| Pieza | Qué hace hoy | Con el equipo |
|---|---|---|
| `Ficha.ataque`, `Ficha.defensa` (`mod.rs`) | `fuerte` +2 y `agil` +2, puestos en `generacion/colocacion.rs` | **Quedan.** El equipo va en un campo aparte |
| `Ficha.golpes` | 0 a 3: sano, herido, incapacitado, muerto | **Queda.** Un arma de guerra suma 2 de una vez |
| `reglas/golpear.rs`, `fase_golpes` | Junta ataques intencionales y una reacción por defensor; la reacción mira `contacto()` | **Cambia:** la reacción mira el cubo de golpe (§5) |
| `reglas/golpear.rs`, `resolver_golpes` | d20 + ataque − penalidad contra 10 + defensa + compañeros; hiere con margen 5, con 20 o contra un incapacitado; acierto justo empuja o frena; acorralado hiere | **Cambia:** protección, heridas por arma, escudo, salvaciones, +10 al incapacitado (§4) |
| `bono_por_companeros` (`mod.rs`) | +1 por compañero en contacto, hasta 2 | **Queda.** Sigue usando el contacto, no el alcance |
| `invulnerable` (`mod.rs`) | Pruebas: los aliados no reciben heridas | **Queda.** También protege el escudo de la ficha |
| `direccion/maniobras/pelear.rs`, `comportamientos.rs` (`atacar_en_contacto`), `direccion/reparto.rs` (cuatro lugares) | Emiten `Intento::Atacar(j)` cuando el rival está en `contacto()` | **Cambian:** preguntan por el cubo de golpe (§5) y eligen cómo golpear con `como_golpear` (§4.1). `Intento::Atacar` suma esa elección |
| `direccion/postura/choque.rs`, `Combatiente::hiere` | Estima las heridas de un golpe con `15 + defensa + bono − ataque` para juzgar una carga | **Cambia:** usa la misma cuenta que el golpe, con el equipo (§6) |
| `peligro.rs`, `amenaza.rs` | Dónde llega a pegar un rival, por contacto | **Cambia** en la etapa 5: cuenta el alcance de la lanza (§6). La IA no busca a propósito esa distancia (diseño §8) |
| `Suceso::Golpe`, `Suceso::Herida` | Golpe con acierto y reacción; herida por golpe | **Cambia** `Golpe` (dice si fue al escudo) y **se suman** sucesos de escudo y salvación (§7) |
| `Traza::Golpe` (`traza.rs`) | Dado, margen, compañeros, desprevenido y resultado | **Cambia:** suma arma, blanco y salvaciones (§7) |
| `Encuentro::generar`, `generar_forzado` | Reciben el mundo, la situación, la semilla y el azar | **Cambian:** reciben también las clases (§3.3) |
| `generacion/colocacion.rs` | Arma las fichas de actores (por características) y de genéricos (por `ClaseGenerico`) | **Cambia:** asigna la clase y su equipo (§3.3) |
| `generacion/de_prueba.rs` | Grupo de actores del mundo falso contra guardias genéricos | **Cambia:** fija la clase de cada bando (§9) |
| `vigilancia.rs`, `Rol` y `ClaseRol` | Para qué está cada guardia: entradas, guardaespaldas, tesoro, calabozo | **Queda.** No se junta con la clase (§3.5) |
| App, `contenido.rs` | Lee `caracteristicas.ron`, con descripción obligatoria | **Cambia:** lee `equipamiento.ron` y `clases.ron`, suma las clases al catálogo de características y la descripción pasa a ser optativa (§3.4) |
| App, `fichas.rs` | La ficha del actor muestra nombre y descripción de cada característica, o la clave si no está en el catálogo | **Queda.** Las clases llegan por el mismo catálogo |
| App, `FichaEncuentro` y `sesion/encuadre.rs` | La vista de cada ficha; el efecto de herida sale de la suba de `golpes` | **Cambia:** la vista suma la letra de la clase; **se suman** los efectos de escudo y salvación (§7) |
| App, persistencia de heridas | `herido`, `incapacitado` y `muerto` pasan al Mundo | **Queda.** El equipo y el daño del escudo no pasan al Mundo |
| Validación de eventos (`mod.rs`, ataque y defensa contra rasgos) | Un evento no puede desincronizar ficha y actor | **Queda.** El equipo no se compara: se asigna al empezar y no cambia con eventos |
| Terminal, `letra_de` (`encuentro.rs`) | Grupo A, B, C…; `g` la gente; `s` quien no pelea; `E` el resto | **Cambia:** la `E` pasa a ser la letra de la clase (§7) |
| Contenido, actores | Sin clases | **Cambia:** el príncipe y su sirviente son caballeros |

Nada desaparece: el golpe de hoy es el caso «espada, sin armadura», y una
ficha con la clase persona lo sigue jugando igual.

## 3. Modelo de datos

### 3.1 Tipos del núcleo

Un módulo nuevo, `encuentros/equipo.rs`, con los tipos y las tablas. Las
piezas son fijas, porque cada una tiene sus reglas; las clases se leen del
contenido. Todo lo de la ficha es `Copy` y chico, porque las fichas se copian
en cada pulso.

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

struct IdClase(u8);

/// Las clases del contenido, como las usa el encuentro.
struct Clases {
    clases: Vec<(Caracteristica, Equipo)>,  // clave y equipo; el índice es el IdClase
    sin_clase: IdClase,                     // persona, en el contenido base
    guardia: IdClase,
    guardia_ciudad: IdClase,
    soldado: IdClase,
}
```

- Cada pieza tiene una clave fija (`clave()`: `espada`, `escudoMediano`,
  `cascoAbierto`, `gambesonMalla`…), con la que la nombran los archivos.
- `Ficha` suma `equipo: Equipo` y `clase: Option<IdClase>`. La clase sirve
  para la presentación (la letra); las reglas solo miran el equipo. Los dos
  entran en la igualdad de fichas, así que el certificado de cierre ya los
  cubre.
- `Ficha` se construye en dos lugares, los dos en `generacion/colocacion.rs`
  (actor y genérico); las pruebas la sacan de ahí.
- **Invariante:** la secundaria nunca es una lanza. Se comprueba al cargar
  las clases (§3.4).

### 3.2 Tablas

Funciones puras en `equipo.rs`, con `match` sobre las piezas:

- `proteccion(arma, armadura) -> i16`: lo que la armadura suma al número para
  herir. Sale de la tabla del diseño §5 restando 15: espada contra malla, 5;
  maza contra gambesón, 2; lanza contra coraza, 2; y así.
- `heridas(arma) -> u8`: 1 la espada, 2 las armas de guerra.
- `bono_escudo(escudo) -> i16`: 3 el mediano, 4 el grande, 0 el chico.
- `dano_escudo(arma) -> (i16, u8)`: número para dañarlo y heridas que le
  hace (espada 20 y 1, hacha 14 y 2, maza 15 y 1, lanza 18 y 1).
- `salvaciones(&Ficha) -> impl Iterator<Item = (Pieza, i16)>`: casco
  abierto 15, casco cerrado 11, escudo chico 15, en ese orden. El escudo
  chico no salva al incapacitado (diseño §6).
- `alcance(arma) -> u8`: 2 la lanza, 1 el resto.

### 3.3 Asignación

`Encuentro::generar` y `generar_forzado` reciben `&Clases`; la app pasa las
que leyó del contenido. En `generacion/colocacion.rs`, al armar las fichas:

- **Actores:** la clase es la característica del actor que está en
  `Clases`. Sin ninguna, `sin_clase`. La clase por defecto no se escribe en
  el actor: solo decide su equipo y su letra.
- **Genéricos:** `ClaseGenerico::Guardia`, `GuardiaCiudad` y `Soldado` usan
  la clase que `Clases` les da. `Sirviente` y `Gente` van sin clase y sin
  arma (no pelean).
- **Dos clases:** los actores del contenido se revisan al cargar. Si un
  evento le suma a un actor una segunda clase, el encuentro da error de
  contenido. Hoy ningún evento suma clases.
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

- **Carga:** en `contenido.rs`, como `gente.ron`. La app arma dos cosas:
  `Clases` para el núcleo, y el nombre, la descripción y la letra de cada
  clase para la presentación.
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
  `principe_perdido.ron` y en `sirviente.ron`.

### 3.5 La clase y la tarea de vigilancia

`vigilancia.rs` tiene un `Rol`: para qué está cada guardia en un encuentro
(entradas, guardaespaldas, tesoro, calabozo). No se junta con la clase,
porque son cosas distintas: la clase dice quién es alguien, va con él y es
una característica; aquella tarea se reparte al armar cada encuentro, y un
guardia de ciudad puede tener cualquiera. `ClaseGenerico` tampoco cambia:
dice qué es un participante sin nombre, y `Clases` dice qué clase usa.

- **Descartado (2026-12-24):** cambiarle el nombre a la tarea de vigilancia.
  Hacía falta solo si lo nuevo se llamaba «rol»; como se llama «clase», queda
  como está.

## 4. Resolución del golpe

`resolver_golpes` sigue resolviendo todos los golpes del pulso desde la
instantánea `antes`, con muerte mutua posible. Cambia lo que pasa dentro de
cada golpe `(i, j)`.

### 4.1 Cómo golpear: arma, persona o escudo

A quién atacar lo sigue eligiendo la IA como hoy. Cómo golpearlo también lo
decide la IA (diseño §6), con preguntas que le responden las reglas.

**Las preguntas** (reglas, en `equipo.rs`): funciones puras, sin azar, que
responden en caras del d20 (de 0 a 20) para que las cuentas sean enteras:

- `caras_acierto(antes, i, j, arma)`: cuántas caras aciertan a la persona;
  en una reacción, cuántas la frenan.
- `caras_herida(antes, i, j, arma, con_escudo)`: cuántas la hieren, con el
  escudo puesto o ya destruido. Cuenta todo lo del §4.2 salvo las
  salvaciones.
- `caras_escudo(arma)`: cuántas dañan el escudo.
- `golpes_para_incapacitar(j, arma)` y `golpes_para_romper(j, arma)`.

**La decisión** (IA, en `direccion/`):
`como_golpear(antes, i, j) -> Option<FormaDeGolpe>` devuelve el arma y si va
a la persona o al escudo.

```rust
struct FormaDeGolpe { arma: Option<Arma>, al_escudo: bool }  // arma None: desarmado
enum Intento { ..., Atacar(usize, FormaDeGolpe), ... }
```

- **La cuenta:** los intentos promedio para dejar a `j` fuera de combate por
  cada camino.
  - Directo: `golpes_para_incapacitar / caras_herida(con escudo)`.
  - Por el escudo: `golpes_para_romper / caras_escudo`, más
    `golpes_para_incapacitar / caras_herida(sin escudo)`.
  - En cada tramo, el arma que mejor sirve para ese tramo, entre las que
    llegan a `j` (§5). La forma devuelta es la del primer golpe del camino.
  - Se compara con fracciones enteras, sin flotantes. Un camino con 0 caras
    no se toma.
- **Gana el camino más corto.** En empate, la persona; después, el arma con
  más heridas; después, la principal.
- **Sin escudo en juego:** si `j` no tiene escudo mediano o grande, si está
  destruido, o si `j` está incapacitado o desprevenido, va directo a la
  persona con el arma que más caras de herida tenga.
- **Ataques:** los seis lugares de la IA que hoy emiten `Intento::Atacar(j)`
  la llaman y ponen la forma en el intento. `resolver_golpes` usa la del
  intento.
- **Reacciones:** las dispara la regla, como hoy, y `fase_golpes` llama a la
  misma función. Las reglas ya le consultan cosas a la dirección (como
  `en_carrera`), así que no es una dependencia nueva.

### 4.2 Golpe a la persona

```
mod_atacante = ataque − penalidad_herido
             + (5 si i tiene arma y j no) − (5 si i no tiene arma)
             + (10 si j está incapacitado)
defensa_j    = 0 si desprevenido, si no: defensa + bono_escudo(si no está destruido
               ni j incapacitado)
proteccion_j = 0 si desprevenido, si no: proteccion(arma, armadura_j)
margen       = dado + mod_atacante − (10 + defensa_j + compañeros)
acierto      = dado == 20 || (dado != 1 && margen >= 0 && !parado)
herida       = (dado == 20 || margen >= 5 + proteccion_j) && !invulnerable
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
  pero no por el desprevenido.
  Solo se tira si la ficha tiene la pieza, así que sin casco ni escudo chico
  no se gasta azar.
- **La herida suma `heridas(arma)`** a `golpes`, con tope 3. El golpe
  desarmado hace una herida.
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
contacto, que hoy da 1. El equipo solo cambia lo que devuelve:

- `alcance_golpe(f)` = el mayor `alcance` entre sus armas: 2 si lleva lanza.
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
- **Quién no:** `contacto()`, `bono_por_companeros`, recoger, abrir,
  formarse y percibir.
- **Costo:** el chequeo de dos casillas mira hasta cuatro casillas del medio,
  y solo para quien lleva lanza.

## 6. IA

- **Atacar:** la IA elige a quién como hoy, y cómo con `como_golpear`, que
  va en el intento (§4.1).
- **Estimación de la carga** (`Combatiente` en `postura/choque.rs`): guarda el
  equipo y `hiere()` elige el golpe con `como_golpear` y devuelve las
  heridas esperadas con las tablas del §4.2, para que la IA no cargue contra
  un caballero creyendo que lo hiere con 15. Puede leer el equipo del rival,
  porque la IA puede ver el estado interno.
- **Mapa de peligro y postura:** hasta la etapa 4 siguen con alcance 1, y un
  lancero puede pegarle a quien se acerque sin que el mapa lo prevea. En la
  etapa 5 pasan a `alcance_golpe`, para que el plan no termine sin contar el
  alcance de la lanza (diseño §8). La IA sigue sin buscar a propósito esa
  distancia.
- **Las clases no cambian la IA:** decide por el equipo, no por el nombre de
  la clase, así que una clase nueva del contenido no pide código.

## 7. Sucesos, trazas y presentación

- `Suceso::Golpe` suma `escudo: bool`. Con `escudo`, `acierto` quiere decir
  que lo dañó. Quien busca «quién hirió a quién» (el encuadre de la herida)
  filtra `escudo == false`.
- **Sucesos nuevos:**
  - `Suceso::EscudoDanado { ficha, por, destruido }`;
  - `Suceso::Salvado { ficha, por, pieza }`.
- `Traza::Golpe` suma `arma`, `escudo` (si fue al escudo), `proteccion` y las
  salvaciones tiradas.
- **App:** el encuadre suma dos efectos, «escudo dañado o roto» y «el casco lo
  salva», con su frase debajo de la acción, como los demás. Los nombres de
  las piezas salen de `equipamiento.ron`. El registro de combate los anota.
- **Letra de la clase:** `FichaEncuentro` suma la letra de la clase de la
  ficha, y `letra_de` la usa donde hoy pone la `E`. El grupo, la gente,
  quien no pelea y las marcas de herida siguen como hoy (diseño §9.1).
- **Color:** sigue diciendo el bando, como hoy (diseño §9.1).
- **Terminal:** en la primera versión, solo texto y la marca en el tablero. El
  sonido va después, como en las etapas de la presentación dramática.

## 8. Coordinación con las acrobacias

- **`alcance_golpe` lo crea el primero que llegue.** Si al juntar las ramas
  ya existe, el equipo solo cambia su valor. Si no, este contrato lo crea con
  la misma firma y el cubo de 1 del contrato 17.
- **Los mismos lugares:** las dos ramas cambian los seis sitios que emiten
  `Intento::Atacar` y la reacción de `fase_golpes`. Al juntarlas, el cambio
  es el mismo: `contacto()` pasa a `alcance_golpe`.
- **La caída** suma un golpe común por la vía de `golpes`, sin pasar por
  `resolver_golpes`: no tira salvación ni toca el escudo.
- **El derribado** es blanco válido: se le pega con las mismas reglas, sin
  bono por estar en el piso.
- **`Ficha`** suma campos en las dos ramas (`equipo` y `clase` acá; derribado y
  fallos allá): las dos construcciones de `colocacion.rs` van a chocar al
  juntar, y se resuelven sumando los campos.
- **`Encuentro::generar`** suma el parámetro de clases: si las acrobacias
  tocan esas firmas, el choque se resuelve sumando los dos cambios.

## 9. Pruebas

Solo las críticas:

- **Tablas:** una por tabla, contra los números del diseño.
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
  de una pared; la reacción del lancero frena a quien se acerca.
- **Elección:** los seis casos de la tabla del diseño §6, más la lanza
  contra escudo grande sin armadura, que va a la persona. Contra un
  incapacitado o un desprevenido, nadie va al escudo.
- **Combates de prueba:** `CombateDePrueba` suma la clase de cada bando, por
  defecto persona para los dos, así la serie de hoy no cambia. Se suman
  combates de equipo distinto: espada contra malla, hacha contra escudo
  mediano, lanceros contra espadachines.
- **Pruebas que se adaptan:** las que fijan dados contra guardias genéricos
  pueden cambiar, porque ahora llevan coraza, casco y escudo chico. Se
  adaptan con cambios mínimos o dándoles a los genéricos la clase persona.
  Las pruebas del núcleo arman sus `Clases` en código, con lo mínimo que usan.
- **Banco:** los combates duran más, así que los números de referencia se
  van a mover. No se regraban sin preguntar.

## 10. Etapas

1. **Modelo, contenido y asignación:**
   - `equipo.rs`, `Ficha.equipo` y `Ficha.clase`;
   - `equipamiento.ron`, `clases.ron` y su carga, con las seguridades;
   - la descripción optativa de las características;
   - las clases en `generar` y en la colocación.

   Nadie usa el equipo todavía: el juego no cambia.
2. **Golpe:** protección, heridas por arma, salvaciones, +10 al
   incapacitado, desarmado y escudo, con sucesos y trazas; `como_golpear` y
   la elección en `Intento::Atacar`.
3. **Alcance:** `alcance_golpe` por arma y lanza a dos, en ataques y
   reacciones.
4. **IA:** `Combatiente::hiere` con el equipo.
5. **Mapa de peligro y postura** con `alcance_golpe`: el alcance de la
   lanza.
6. **Presentación:** la letra de la clase, y los efectos y el registro de
   escudo y salvación.
7. **Combates de prueba con equipo distinto,** y prueba jugable.

## 11. Decisiones técnicas para revisar

Las tomé al bajar el diseño al código. El usuario las revisó el
2026-12-24: cambió la 1, la 2 y la 3, y aprobó la 4 a la 11.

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
   serie de hoy no cambie (§9).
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

## 12. Riesgos

- **Combates más largos.** Es buscado (diseño §13.1), pero puede destapar
  trabas que hoy no aparecen porque todo termina rápido. El contador de
  pulsos sin avance de los combates de prueba ayuda a verlas.
- **Lanceros y mapa de peligro:** hasta la etapa 5, la IA va a caminar
  dentro del alcance de una lanza sin preverlo. Si en las pruebas de las
  etapas 2 a 4 eso arruina las cargas, no se emparcha: lo resuelve la etapa 5.
- **Choque al juntar las ramas** en `Ficha`, en `generar` y en los sitios que
  emiten ataques (§8).
