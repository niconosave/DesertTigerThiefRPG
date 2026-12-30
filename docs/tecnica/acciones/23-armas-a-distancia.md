# 23. Armas a distancia: el tiro en el código

| Campo | Valor |
|---|---|
| Estado | Aprobado (2026-12-29); las tres etapas hechas (PLAN-2026-106, 107 y 108) |
| Versión | 0.1 |
| Fecha | 2026-12-29 |
| Diseño | [Armas a distancia](../../diseno/armas-a-distancia.md), aprobado el 2026-12-29 (respuestas en su §11) |
| Desarrollo | Un plan por etapa; el de la etapa 1, al aprobarse este documento (§15) |
| Sigue a | [Contrato 18](./18-equipamiento-de-combate.md) (la cuenta del golpe) y [contrato 22](./22-equipo-sobre-el-retrato.md) (el retrato) |

## 1. Para qué es este documento

Dice cómo se hace en el código lo que aprobó el diseño: las cuatro armas a
distancia, el tiro, y la IA que tira y que entiende un campo con gente que
tira. Las reglas son las del diseño; acá se dice dónde vive cada cosa y qué
piezas del código quedan, cambian o se suman. Cuando el diseño y este
documento no coinciden, vale el diseño hasta que el usuario apruebe este.

**Alcance.** La etapa 1 queda decidida entera: al aprobarse, se puede armar su
plan sin completar nada. De las etapas 2 y 3 queda fijado el mecanismo, es
decir, qué parte del código cambia y cómo. Los pesos y el detalle se completan
en una revisión de este contrato antes de empezar cada etapa, con lo que
mostró la anterior. Así se hizo con la IA del equipamiento (contrato 18,
§6.1).

Revisé todo el código que decide algo sobre el ataque, el alcance, el equipo,
la vista, el peligro, los planes y lo que se muestra (§2). Cuatro ideas
ordenan el documento, para que nada sea un parche:

1. **Una sola cuenta para los golpes y los tiros.** La cuenta del golpe
   (`equipo.rs`) recibe hoy con qué arma se pega. Pasa a recibir «con qué se
   ataca», que puede ser un tiro (§3.1). Cada diferencia del tiro vive en la
   función que ya contesta esa pregunta: la armadura en la de la protección,
   el escudo grande en la del escudo, la cobertura en la de la defensa. Nadie
   repite la fórmula, y con un arma de mano todo da lo mismo que hoy.
2. **Una sola regla dice si se puede tirar** (`puede_tirar`, §5), como hoy
   `alcanza` dice si se llega a pegar. La usan la IA para elegir y la
   validación para frenar lo imposible. En la etapa 3 la usa también la
   lectura de los tiros.
3. **Tirar es una acción propia del pulso** (`Intento::Tirar`). Se resuelve en
   la fase de los golpes, desde la misma instantánea, y suma sus heridas en la
   misma cuenta: la muerte mutua sigue siendo posible. Cada parte del código
   que hoy mira los golpes decide, a la vista, si un tiro le cuenta. Así lo
   hizo el contrato 18 con los golpes al escudo.
4. **Los tiros no entran en el peligro de hoy.** En la etapa 3 son una lectura
   aparte (diseño §6.2), calculada una vez por pulso y por bando, como el mapa
   de peligro.

## 2. Inventario: lo que decide hoy y qué le pasa

Las rutas del núcleo son relativas a `crates/desert-tiger-core/src/encuentros/`.
Entre paréntesis, la etapa. Nada desaparece.

### 2.1. El equipo y la cuenta

| Pieza | Hoy | Con las armas a distancia |
|---|---|---|
| `Arma` (`equipo.rs`) | Espada, hacha, maza y lanza | **Queda.** Las armas a distancia van en un tipo propio (§3.1): así nada que pega de cerca puede recibir un arco por error. |
| `Equipo` | Principal, secundaria, escudo, casco, armadura y el daño del escudo | **Cambia (1):** suma el arma a distancia y la munición gastada. |
| `Equipo::armas`, `armado` | Las armas de mano; si tiene alguna | **Quedan.** Siguen siendo las de mano: con un arco no se pega ni se para un golpe. |
| `FormaDeGolpe` | El arma (o la mano vacía) y si va al escudo | **Cambia (1):** el arma pasa a ser «con qué» (`Medio`), que puede ser un tiro. |
| `PiezaEquipo` | Arma, escudo, casco, armadura | **Cambia (1):** suma el arma a distancia, para el retrato y el montaje. |
| `ClasesPersonaje::nuevas` | Valida los índices y que la lanza no vaya de secundaria | **Queda.** El tipo propio ya impide un arco de principal. |
| `Lado`, `Encaro` | Los dos lados, los compañeros, el desprevenido | **Cambian (1):** el lado suma si tiene el arco en las manos; el encaro, la cobertura. |
| `proteccion`, `heridas`, `bono_escudo`, `dano_escudo`, `salvaciones`, `escudo_en_juego`, `suma_atacante`, `umbral_acierto`, `umbral_herida`, `acierta`, `hiere`, `dana_escudo`, `caras_*`, `golpes_para_*` | La única cuenta del golpe | **Cambian (1):** reciben «con qué» en vez del arma, y cada una suma lo suyo del tiro (§4). |
| `alcance(Arma)`; `espacio.rs` (`llega`, `alcance_golpe`); `mundo/terreno.rs` (`contacto`, `a_alcance_golpe`, `deja_pasar_golpe`) | Hasta dónde llega un arma de mano | **Quedan.** El alcance del tiro es otra pregunta (§5). |

### 2.2. El pulso

| Pieza | Hoy | Con las armas a distancia |
|---|---|---|
| `Intento` (`mod.rs`) | Entre otros, `Atacar(j, forma)` | **Se suma (1)** `Tirar(j, forma)`. |
| `validar_intentos` (`reglas/mod.rs`) | Sin ubicar al blanco se espera; un paso imposible se espera | **Cambia (1):** el tiro sin ubicar, igual que el golpe; el que no cumple la regla, espera (§6.1). |
| `fase_golpes` (`reglas/golpear.rs`) | Junta los ataques y una reacción por defensor; la carrera frena los golpes | **Cambia (1):** junta los tiros aparte, para que una reacción no pise un tiro; quien tira con arco no reacciona; la carrera no frena los tiros (§6.2). |
| `encaro` | El encaro desde la instantánea | **Queda.** La resolución le pone encima la cobertura y el arco en las manos (§6.3). |
| `resolver_golpes`, `salvar` | Dados, escudo, acierto justo, herida, salvaciones, ceder, acorralado | **Cambian (1):** resuelven también los tiros, con lo suyo: no empujan, el desvío al compañero, la munición (§6.3). |
| `bono_por_companeros` (`mod.rs`) | +1 por compañero al lado que ubicó al que pega, hasta 2 | **Queda.** Vale contra los tiros (diseño §2.5). |
| `invulnerable` (`mod.rs`) | Para las pruebas: el grupo no recibe heridas | **Queda.** Protege también del desvío. |
| `Suceso::Golpe` | Atacante, blanco, reacción, forma y resultado | **Queda.** La forma ya dice si fue un tiro. Sigue siendo siempre entre rivales. |
| `Suceso::Salvado` | Ficha, quien pegó y la pieza | **Cambia (1):** suma «con qué», para la frase. |
| `Suceso::Desvio` | — | **Se suma (1):** el tiro que falló y le dio a un compañero del que tira (§6.3). |
| `Suceso::es_progreso` y el bloqueo sin progreso (`pulso.rs`) | Es progreso un golpe que llega, o que cambie una ficha | **Queda.** Gastar munición cambia la ficha: es progreso, y se acaba. |
| `Traza::Golpe`, `describir_intento` (`traza.rs`) | Dado, margen, compañeros, protección | **Cambian (1):** la distancia del tiro, el desvío y el texto del intento. |
| La carrera (`direccion/carrera.rs`: `en_carrera`, `Carrera.corren`) | Nadie golpea a los que participan, ni ellos golpean | **Se suma (1)** `corriendo`, para la regla del tiro. `en_carrera` queda para los golpes de mano. |
| `peleando`, `grupo_en_silencio` (`vigilancia.rs`) | Quién ya pelea | **Quedan.** En silencio no se tira. |
| `linea`, `linea_libre`, `linea_libre_3d`, `opaca` (`vigilancia.rs`) | Qué tapa la vista, también entre alturas | **Quedan.** El tiro usa la misma línea. |
| `ubicado` (`ubicacion.rs`) | Nadie golpea a quien no ubicó | **Queda.** Igual para el tiro. |
| `actos` y la alarma (`vigilancia.rs`) | Un golpe entre bandos se ve en las dos puntas; quien recibe un golpe se entera | **Quedan.** Le sirven igual al tiro. El desvío no es un golpe entre bandos, pero su herida se ve, como toda herida. |
| El temple (`direccion/temple.rs`) | Una herida hace chequear | **Queda.** |
| El movimiento (`reglas/mover.rs`, `reglas/desplazarse.rs`) | Mueve según el intento | **Queda.** Quien tira no camina. |

### 2.3. La dirección, que es la IA

| Pieza | Hoy | Con las armas a distancia |
|---|---|---|
| `ClaseAccion::de`, `destino_propuesto`, `registrar_propuestas` (`direccion/comportamientos.rs`) | Atacar es un ataque, con su blanco | **Cambian (1):** el tiro también. |
| `atacar_al_alcance`, `golpe_de_pelea`, `como_golpear`, `alcanza`, `atacar` | El golpe a mano | **Quedan.** |
| `golpe::elegir` (`direccion/golpe.rs`) | Cómo pegar: a la persona o al escudo, con qué arma | **Cambia (1)** solo lo que recibe: «con qué». Elige también cómo tirar. |
| `decidir`, `asentar` (`direccion/reparto.rs`) | El intento de cada encargo; quien se queda tapa un primer paso | **Cambia (1)** `decidir`: al final, quien queda en su lugar tira, si puede (§7). `asentar` queda: quien tira se queda, y tapa como quien espera. |
| El impulso de la carga (`direccion/combate.rs`) | Vale hasta el primer ataque resuelto | **Queda.** Un tiro es un ataque. |
| Devolver el golpe (`direccion/combate.rs`: `por_devolver`, la escolta) | Quien recibió un golpe sin devolverlo lo devuelve | **Cambia (1):** cuenta solo los golpes de mano *(agregado mío)*. Si no, un flechazo de lejos haría que el herido le pegue a otro que tiene al lado, que no le hizo nada, y la escolta se frenaría bajo las flechas. |
| Lo que tocó una carga (`direccion/combate.rs`, `tocados`) | A quiénes golpearon o quiénes los golpearon | **Cambia (1):** solo golpes de mano *(agregado mío)*. Que le tiren de lejos a uno que corre no quiere decir que la carga tocó al que tira. |
| Logrado (`direccion/seguimiento.rs`), cayó en la carga (`direccion/combate.rs`) | Un golpe que deja caído | **Quedan.** Un tiro que deja caído a un rival cuenta igual. |
| `Combatiente::hiere` (`direccion/postura/choque.rs`) | Las heridas que espera un golpe | **Cambia (1)** solo la llamada a `elegir`. **(2)** La misma cuenta da lo que vale un tiro (§9). |
| La formación, cargar, juntos, pelear y la búsqueda de puestos (`postura/formacion.rs`, `maniobras/cargar.rs`, `maniobras/juntos.rs`, `maniobras/pelear.rs`, `postura/choque.rs`) | Dónde se para cada uno y quién corre | **Cambian (2):** §9. |
| El intercambio y la carga simulada (`direccion/postura.rs`, `postura/simulacion.rs`, `postura/choque.rs` `valor_en`) | Lo que pasa antes del choque no cuenta | **Cambian (3):** el tiempo a tiro cuesta (§10). |
| El mapa de peligro y el peligro inmediato (`peligro.rs`; `PeligroInmediato` en `reparto.rs`) | Dónde llegan a pegar los rivales | **Quedan.** Los tiros van aparte (§10). |
| `Mapas` (`direccion/combate.rs`) | Los mapas del pulso, uno por bando, cuando hacen falta | **Se suma (3)** la lectura de los tiros. |
| Los planes y su repertorio (`maniobras/mod.rs`) | Qué maniobras usa cada plan: Resistir deja solo Pelear y Juntos | **Cambia (3):** §10.4. |
| La inactividad (`direccion/planes/abiertos.rs`, `medir_quietud`) | Si nadie se acerca, se le pregunta al jugador | **Queda.** |
| La lectura del rival (`direccion/lectura.rs`) | Qué cree el grupo que hace cada rival: si viene o se va | **Queda.** Quien se queda tirando se lee como quien espera. |

### 2.4. Antes del combate y el contenido

| Pieza | Hoy | Con las armas a distancia |
|---|---|---|
| `content/base/equipamiento.ron` | El nombre de cada pieza | **Cambia (1):** un grupo nuevo, con el tiro y la munición en palabras (§11). |
| `content/base/clases.ron` | El equipo de cada clase | **Cambia (1):** existe el lugar `distancia`. Ninguna clase lo usa todavía: lo elige el usuario. |
| App, `clases.rs` | Lee y valida los dos archivos | **Cambia (1):** §11. |
| `generacion/colocacion.rs`, los participantes sin nombre | El equipo sale de la clase | **Quedan.** |
| `preparacion/aplicar.rs` (`equipo_elegido`) | Con armas livianas se dejan la lanza y los escudos mediano y grande | **Cambia (1):** también el arco largo, que es grande (diseño §4.1). |
| `generacion/de_prueba.rs` (`CombateDePrueba`, `fijar_clases`) | Una clase por bando | **Cambia (1):** el combate de prueba da armas a distancia a algunos (§12). |

### 2.5. Lo que se ve

| Pieza | Hoy | Con las armas a distancia |
|---|---|---|
| App, `FichaEncuentro` (`encuentro.rs`, se arma en `sesion/ataque.rs`) | La lanza, el arma corta, el escudo, la marca del golpe | **Cambia (1):** con qué tiró y hacia dónde (§8.1). |
| App, las frases debajo del tablero (`sesion/ataque.rs`) | Una por golpe y por salvación | **Cambian (1):** el tiro, el desvío, la munición y la salvación de un tiro (§8.3). |
| App, `ClaseEfecto` (`encuentro.rs`) | Los efectos del tablero | **Se suma (1)** el vuelo del tiro (§8.2). |
| App, `efectos` (`sesion/encuadre.rs`) | La herida con la sangre hacia el golpe, el escudo, la salvación | **Cambia (1):** el vuelo va antes de las heridas; la herida del desvío. |
| App, `sesion/registro_combate.rs` | Una línea por golpe | **Cambia (1):** §8.4. |
| App, `retrato_vestido.rs` (`EquipoPuesto`, `poner`, `al_hablar`, `vestir`) | La lanza o el arma corta en la mano | **Cambia (1):** una sola cosa en la mano, y lo que va en la espalda (§13). |
| App, `sesion/preparacion.rs` (`piezas_de`, `clave_pieza`, `equipo_al_hablar`) | Las piezas en el orden en que se las pone | **Cambia (1):** suma el arma a distancia. |
| App, `adornos.rs` (`DIBUJOS_EQUIPO`); `content/base/equipo/*.ascii.ron` | Los dibujos del equipo | **Se suman (1)** los nuevos, propuestos antes de dibujarlos. |
| Terminal, `encuentro.rs` (`pieza_al_lado`, `arma_lista`, `grupos`, `foco_efecto`) | Lo que se ve al lado de la letra; los focos | **Cambia (1):** el arma del que tira y el vuelo. |
| Terminal, `interfaz.rs` (los sonidos de cada efecto) | | **Cambia (1)**, a mano: el tiro todavía no suena (diseño §9). |
| Terminal, `vestidor.rs` | Las piezas para mirar en el retrato | **Cambia (1):** las nuevas. |

## 3. Modelo de datos

### 3.1. Los tipos

En `equipo.rs`:

```rust
/// Las armas a distancia (diseño §4.2): cada una trae su munición.
enum ArmaDistancia { Cuchillos, Jabalinas, ArcoCorto, ArcoLargo }

impl ArmaDistancia {
    fn clave(self) -> &'static str; // cuchillosArrojadizos, jabalinas, arcoCorto, arcoLargo
    fn alcance(self) -> u16;        // casillas
    fn municion(self) -> u8;        // la munición entera
    fn dos_manos(self) -> bool;     // los arcos
    fn grande(self) -> bool;        // el arco largo, como la lanza
}

/// Con qué se ataca: la mano vacía, un arma de mano o un tiro.
enum Medio { Desarmado, Arma(Arma), Tiro(ArmaDistancia) }

struct FormaDeGolpe { medio: Medio, al_escudo: bool }

struct Equipo {
    // ... lo de hoy ...
    distancia: Option<ArmaDistancia>,
    /// Lo que ya tiró en este encuentro: 0, la munición entera.
    municion_gastada: u8,
}
impl Equipo { fn municion(&self) -> u8 } // lo que le queda

enum PiezaEquipo { Arma(Arma), Distancia(ArmaDistancia), Escudo(..), Casco(..), Armadura(..) }

/// Lo que cubre al blanco de un tiro (diseño §4.7).
enum Cobertura { Ninguna, Mueble, Aspillera }

struct Lado {
    // ... lo de hoy ...
    /// Tira con arco este pulso: las dos manos en el arco.
    con_el_arco: bool,
}
struct Encaro {
    // ... lo de hoy ...
    cobertura: Cobertura,
}
```

- **La munición se guarda gastada, no la que queda.** Es como el daño del
  escudo, que empieza en 0. Así el equipo de una clase ya trae la munición
  entera, y no hay que acordarse de llenarla al armar el encuentro: cada
  combate empieza con lo de la clase (diseño §4.1).
- **El arco en las manos lo pone solo la resolución** (§6.3), porque solo ella
  sabe quién tira este pulso. La IA, que decide antes, arma el lado con
  `false`, y es lo que tiene sentido: no sabe si el rival va a tirar.
- **`Encuentro::encaro` deja la cobertura en `Ninguna`.** Solo el tiro la mira
  (§5.3).
- `Ficha` no cambia: el equipo ya es parte de la ficha, y su igualdad ya cubre
  el arma y la munición en el certificado de cierre.
- La munición no pasa al Mundo, como el daño del escudo.

### 3.2. Los números

Son los del diseño (§4.2 y §4.3), en el código como las demás tablas
(equipamiento, §9.2):

| | Cuchillos | Jabalinas | Arco corto | Arco largo |
|---|---|---|---|---|
| Alcance | 4 | 8 | 16 | 24 |
| Munición | 3 | 3 | 12 | 12 |
| Heridas | 1 | 2 | 1 | 1 |
| Al escudo | — | 18, 1 herida (como la lanza) | — | — |
| Dos manos | no | no | sí | sí |
| Grande | no | no | no | sí |

Lo que suma la armadura al número para herir (el diseño muestra el número,
15 más esto):

| Armadura | Cuchillos | Jabalinas | Arco corto | Arco largo |
|---|---|---|---|---|
| Coraza | 0 | 2 | 2 | 0 |
| Malla | 5 | 0 | 2 | 0 |
| Gambesón y malla | 5 | 0 | 5 | 2 |
| Gambesón y escamas | 5 | 3 | 5 | 3 |

Los cuchillos son la columna de la espada, y las jabalinas, la de la lanza.

**La distancia del tiro** se cuenta como el cubo de golpe, en los tres ejes:
la mayor de las diferencias de ancho, de largo y de altura.

## 4. La cuenta

Cada función de `equipo.rs` recibe `Medio` donde hoy recibe el arma. Con un
`Medio::Arma`, todas dan lo mismo que hoy; lo nuevo del tiro va así:

| Función | Lo que suma el tiro |
|---|---|
| `proteccion(medio, armadura)` | Las cuatro columnas nuevas (§3.2). |
| `heridas(medio)` | Las jabalinas, 2; los demás tiros, 1. |
| `dano_escudo(medio)` | Pasa a devolver `Option`: las armas de mano, lo de hoy; las jabalinas, 18 y una herida; los demás tiros y la mano vacía, ninguno, porque no pueden ir al escudo. |
| `bono_escudo(escudo, medio)` | El grande, 6 contra un tiro y 4 contra un golpe; el mediano, 3; el chico, 0. |
| `escudo_en_juego(encaro)` | Además de lo de hoy, que no tenga el arco en las manos. |
| `salvaciones(encaro, medio)` | El escudo chico no salva de un tiro, ni con el arco en las manos. El casco, como siempre. |
| `suma_atacante(encaro, medio)` | Quien ataca está armado si ataca con algo: un arma de mano o un tiro. Da lo mismo que hoy para el golpe, porque su forma sale de sus armas. El que recibe sigue contando como armado si tiene un arma de mano. |
| `umbral_acierto(encaro, medio, con_escudo)` | La defensa suma lo que más cubre: el escudo en juego o la cobertura (3 el mueble, 6 la aspillera), sin sumarlos. El desprevenido no se defiende ni recibe nada del equipo, como hoy, pero la cobertura sí le vale, porque es del lugar *(agregado mío, en el diseño §4.7)*. |
| `umbral_herida`, `acierta`, `hiere`, `dana_escudo`, `caras_*`, `golpes_para_incapacitar`, `golpes_para_romper` | Lo mismo de hoy, con `Medio`. |

Quedan sin cambio el 20 que siempre llega, el 1 que nunca, el bono por los
compañeros, el herido, el desarmado y el incapacitado (diseño §4.3).

## 5. La regla del tiro

Vive en un módulo nuevo de las reglas, `reglas/tirar.rs`, junto a
`reglas/golpear.rs`: las reglas del pulso van una pieza por acción.

### 5.1. Si se puede tirar

`Encuentro::puede_tirar(fichas, i, j) -> bool` contesta si `i` le puede tirar
a `j` con lo que hay en `fichas`. Es verdad si se cumple todo esto:

- **El que tira**:
  - pelea y ya está peleando (`peleando`): en silencio no se tira;
  - no carga a nadie;
  - no corre en una carga (`corriendo`). Quien espera una carga sin correr,
    sí tira;
  - lleva un arma a distancia y le queda munición;
  - no tiene pegado a un rival que pelea (`contacto`).
- **El blanco**:
  - es un rival que pelea, o que está derribado, como hoy en los golpes;
  - el que tira lo ubicó;
  - está dentro del alcance del arma;
  - la línea está libre (`linea_libre`, la misma que la vista). La gente no
    tapa el tiro.

La carrera no aparece como condición sobre el blanco: a quien corre se le
puede tirar (diseño §4.4).

### 5.2. Los compañeros pegados al blanco

`Encuentro::companeros_pegados(fichas, i, j) -> Vec<usize>` da los del bando
del que tira, salvo él, que están en contacto con el blanco: vivos y en el
tablero, también el que está en el piso y el cautivo que vinieron a buscar.
La usan dos partes, con el mismo sentido:

- **la regla**, para el desvío (§6.3);
- **la IA**, para el miedo: no tira si la lista no está vacía (§7).

### 5.3. La cobertura

`Encuentro::cobertura(desde, hasta) -> Cobertura` mira una sola casilla: la
última de la línea antes del blanco, a la altura del blanco.

- Si tiene una aspillera, es `Aspillera`.
- Si tiene otro mueble, o un obstáculo como una roca, es `Mueble`. Es lo que
  tapa el paso y no la vista. Lo que tapa la vista no llega acá, porque ya
  cortó la línea.
- Si no, `Ninguna`.

Sirve para los dos lados: quien está detrás de la aspillera tira por ella
(no tapa la vista) y está cubierto cuando le tiran desde afuera.

## 6. El tiro en el pulso

### 6.1. La validación

En `validar_intentos`, el tiro sigue el camino del golpe y suma su regla:

- Sin ubicar al blanco, espera y se orienta, igual que el golpe.
- Si no cumple `puede_tirar`, o la forma no es un tiro con su propia arma, o
  va al escudo con algo que no puede ir, espera.

La IA ya elige con la misma regla. La validación está para lo que cambie
entre que decide y se resuelve, y para que una falla de la IA no rompa las
reglas.

### 6.2. Juntar los golpes y los tiros

En `fase_golpes`:

- **Los tiros se juntan aparte** de los golpes, en el orden de las fichas.
  Así una reacción no pisa un tiro. Con jabalinas o cuchillos se puede tirar
  y además reaccionar con un arma de mano, como dice el diseño (§4.4).
- **Quienes tiran con arco este pulso** forman un conjunto, el de los que
  tienen el arco en las manos. No reaccionan *(agregado mío, en el diseño
  §4.1)*.
- **La carrera no frena los tiros.** El que corre no llega acá, porque la
  validación ya lo frenó.

### 6.3. Resolver

`resolver_golpes` resuelve primero los golpes, como hoy y con el mismo orden
de los dados, y después los tiros. Así, mientras nadie tire, los dados de
cada combate salen iguales. A quien está en el conjunto del arco se le pone
`con_el_arco` en el encaro, sea un golpe o un tiro lo que recibe.

Cada tiro, en orden:

1. **El dado**, un d20.
2. **El encaro del tiro:** el de siempre, más la cobertura (§5.3) y el arco en
   las manos del blanco, si tira con arco este pulso.
3. **Al escudo**, si la forma lo pide, el arma puede ir (las jabalinas) y el
   escudo está en juego. Se resuelve igual que un golpe al escudo: el dado
   solo contra la tabla. Si no lo daña, no se desvía, porque pegó en el
   escudo *(agregado mío)*.
4. **A la persona:** acierta o no. Si acierta y hiere, tira las salvaciones
   del tiro, y lo que no salva es herida. Si acierta y no hiere, nada más: no
   empuja, ni frena, ni hay acorralado (diseño §4.3).
5. **El desvío:** si no acierta y hay compañeros pegados al blanco (§5.2), se
   sortea uno y se tira otro dado. Lo hiere con la cuenta de siempre, como a
   un desprevenido, sin cobertura: sin rasgos, con 15 o más (diseño §4.5).
   Como todo desprevenido, no tira salvaciones: hoy ni el casco salva a quien
   no lo vio venir. Si lo hiere, quedan `Suceso::Desvio` y su
   `Suceso::Herida`.
6. **La munición:** se gasta una.

Al final se aplica todo junto: las heridas de los golpes y de los tiros en la
misma cuenta, el daño de los escudos y la munición gastada.

### 6.4. Lo que queda escrito

- **`Suceso::Golpe`** con la forma del tiro. Sigue siendo siempre entre
  rivales, que es lo que suponen todas las partes que hoy lo leen.
- **`Suceso::Salvado`** suma `medio`.
- **`Suceso::Desvio { tirador, blanco, companero }`**, solo si lo hiere, antes
  de su `Herida`. Va aparte, y no como un golpe entre compañeros, para no
  romper lo que suponen los que leen los golpes.
- **`Traza::Golpe`** suma `distancia: Option<u16>`, con la distancia de los
  tiros. El dado del desvío es otra traza, con el compañero de blanco y su
  resultado.
- **`describir_intento`**: «tirar a #j con arcoCorto», y «al escudo» si va.

## 7. La IA de la etapa 1: quien se queda, tira

Una función nueva en `direccion/golpe.rs`, junto a `atacar`:

`Encuentro::tiro_desde_el_lugar(i) -> Option<Intento>`.

- **Quién:** cualquiera que pelea, en cualquier plan, también el que se va.
  Quien carga a alguien no tira, por la regla (§5.1).
- **A quién:** a los rivales que cumplen `puede_tirar` y no tienen pegado a un
  compañero del que tira (§5.2).
- **Cómo:** para cada uno, el encaro del tiro y `golpe::elegir` con su arma.
  Da la forma, a la persona o al escudo, y el costo: cuántos tiros hacen
  falta, en promedio, para dejarlo fuera de combate.
- **El que más conviene:** el de menor costo. A igual costo, el más herido, y
  después el primero de la lista.

**Dónde se llama: un solo paso al final de `decidir`.** Si el intento decidido
deja a la ficha en su lugar (esperar, o moverse a su propia casilla), y
`tiro_desde_el_lugar` da un tiro, tira. Vale para cualquier encargo: la
línea en su lugar, el arrime que llegó a su casilla, los pasos en guardia,
quien está tapado y espera. No es un parche: es la regla «quedarse con un
arma a distancia es tirar», puesta en el único lugar donde se sabe que
alguien se queda. Lo que suma la etapa 2 es decidir quedarse para tirar, y
dónde (§9).

Quien tiene a alguien a mano ya decidió pegarle antes de llegar acá: el
golpe a mano va primero, como hoy.

## 8. Lo que se ve

### 8.1. Las fichas

`FichaEncuentro` suma `tiro: Option<(ArmaDistancia, (i8, i8))>`: si tiró este
pulso, con qué y hacia dónde, en pasos de −1 a 1 hacia el blanco. La terminal
dibuja el arma a distancia al lado de la letra, del lado del blanco, en lugar
de lo que hoy va ahí (`pieza_al_lado`). Los dibujos los propongo antes de
tocar la terminal.

### 8.2. El vuelo

`ClaseEfecto::Tiro { tirador, blanco, desde, hasta, arma }`. Se arma uno por
cada tiro que se ve. Lo que se tira vuela por la línea, de una punta a la
otra, y en el blanco queda la marca de siempre: llegó o falló.

- **El orden:** después de la chispa del choque de una carga, y antes de las
  heridas.
- **Los tiros de un pulso vuelan juntos**, en un solo foco, como los golpes
  del choque, porque son a la vez. Cada uno con su frase debajo de los suyos,
  como ya muestra la terminal los focos de varios efectos. Así diez arqueros
  no hacen esperar diez veces.
- **La herida del desvío** es una herida más, y su sangre salta desde el que
  tiró.

### 8.3. Las frases

Las palabras salen del contenido (§11). Para empezar:

| Qué | Frase |
|---|---|
| Tiro que llega | «Sufan le tira una flecha a Nadin y le da.» |
| Tiro que falla | «Sufan le tira una flecha a Nadin, pero no le da.» |
| Jabalina al escudo | «Sufan le tira una jabalina a Nadin y le daña su escudo mediano.» Si lo rompe: «… y le rompe su escudo mediano.» Como las frases de hoy del golpe al escudo. |
| Salvado de un tiro | «Nadin se salva del tiro de Sufan gracias a su casco abierto.» |
| Desvío | «Sufan le tira una jabalina a Nadin y le da a Rashak.» |
| Munición | «Sufan se quedó sin flechas.» Sale de comparar la munición con la del pulso anterior, como hoy las heridas. |

Las frases no dicen «lo» ni «la», para no tener que saber quién es varón y
quién mujer, como las de hoy. Las del vuelo, en el tablero, son las mismas.
Las variantes, como las de hoy, se ajustan al jugar.

### 8.4. El registro del combate

La línea del golpe suma, para los tiros, la distancia y la cobertura: «Tiro
#3 → #7 con arcoCorto a 12 casillas: d20 14, margen +4, cubierto por un
mueble +3 · falla». El desvío lleva su propia línea: «Desvío #3 → #5 (desde
#7): d20 16 · hiere».

## 9. Etapa 2: la IA que tira

Lo que tiene que saber hacer quien tira (diseño §5), sobre lo que ya decide
hoy. No hay maniobra nueva ni papel nuevo.

1. **Dónde se para.** En la formación (`formacion.rs`, `asignar`), el jefe
   toma la casilla más segura: la que tiene menos lugares de ataque. Después
   del jefe, los que pueden tirar eligen las casillas que siguen en
   seguridad, que son las de la fila de atrás si la hay. El largo de la línea
   no cambia. Si la línea necesita a todos, el que tira queda en ella, y tira
   desde ahí (§7).
2. **A quién.** `tiro_desde_el_lugar`, como en la etapa 1.
3. **Tirar o ir a pelear.** La búsqueda de puestos de ataque (`choque.rs`,
   `ubicar_ataque`) es la única cuenta que elige dónde ataca cada uno. A quien
   puede tirar le suma una opción más: quedarse donde está, tirando. Vale lo
   que sus tiros hieren en las rondas que mira la búsqueda, con la cuenta de
   `Combatiente::hiere` para el tiro, menos lo que recibe ahí. Si es su mejor
   opción, su puesto es su casilla y tira. Si ya no tiene a quién tirar sin
   miedo, la opción vale cero y va a pelear.
4. **La carga.** Quién corre sale de la misma comparación (`acometen`,
   `valor_en`). El que rinde más tirando no corre: queda en su casilla y tira
   mientras los demás corren. El de las jabalinas tira durante el arrime, que
   ya pasa con la etapa 1, y la cuenta decide si después corre.
5. **La munición.** No se guarda: la opción de tirar vale cero cuando se acaba.

Lo que se ajusta al empezar la etapa: cuánto vale cada ronda de tiro frente a
un paso de camino. Para medirlo, los combates de prueba del diseño (§7).

### 9.1. Revisión antes de la etapa (2026-12-29)

Con el código revisado de nuevo, cambia el punto 3: en vez de meter el tiro
como una opción más dentro de la búsqueda de puestos, hay **una sola
decisión antes**, por persona, que usan las dos puertas por donde hoy se
decide quién ataca:

- **`acometen`** (`direccion/combate.rs`): quién corre en una carga. La usan
  la carga, la carrera y lo que la IA imagina del choque.
- **`puestos_de_ataque`** (`maniobras/cargar.rs`): adónde va a atacar cada
  uno. La usan pelear, ir por el jefe y la carga.

La búsqueda de puestos simula el choque entero, y meterle una opción que no
toca a nadie la desarmaba. Una decisión antes es más simple, se ve en el
registro y no repite la cuenta.

**`se_queda_tirando(i)`** (en `direccion/golpe.rs`, junto a
`tiro_desde_el_lugar`) compara dos cosas en la misma ventana de pulsos, la de
la carrera de hoy (`CARRERA`, 6):

- **Tirar:** lo que hiere por pulso tirándole al mejor blanco que tiene
  (la cuenta del tiro de la etapa 1, con la cobertura y las salvaciones, en
  milésimos de herida como `Combatiente::hiere`), por los pulsos de la
  ventana, y como mucho por la munición que le queda.
- **Ir a pelear:** lo que hiere por pulso a mano a ese mismo blanco
  (`Combatiente::hiere`), por los pulsos que le quedan de la ventana después
  de llegar: la distancia en pasos.

Se queda si tirar rinde igual o más. Sin blanco al que tirar sin miedo, o sin
munición, va a pelear. Así salen solas las reglas del diseño:

1. **Dónde se para.** En la formación (`asignar`), después del jefe, los que
   se quedarían tirando eligen primero entre las casillas que quedan, de la
   más segura a la menos. El largo de la línea no cambia.
2. **No corre.** `acometen` deja afuera a quien se queda tirando; si todos
   se quedarían, corren todos, como hoy cuando nadie queda. Su papel es
   `Linea` en su casilla, y la regla de la etapa 1 lo hace tirar.
3. **No va a buscar puesto.** `puestos_de_ataque` lo deja afuera: queda en su
   lugar y tira. Cuando se le acaba la munición o el blanco queda pegado a
   uno de los suyos, la decisión cambia y entra como cualquiera.
4. **Las jabalinas** (8 casillas, 2 heridas y 3 tiros) casi siempre rinden
   tirando mientras el rival se acerca, y después de los tres tiros van a
   pelear. El arco, con 12 flechas, se queda más.

Pruebas: una de `se_queda_tirando` (el arquero lejos se queda, el que tiene
el rival a un paso va a pelear, sin munición va a pelear) y una de que el
que se queda no figura entre los que corren. Se mide en `--combates
"Tiros"`. Va en el PLAN-2026-107.

## 10. Etapa 3: la IA frente a quien tira

### 10.1. La lectura de los tiros

Un módulo nuevo, `tiros.rs`, junto a `peligro.rs`, con `MapaTiros`: lo que le
pueden tirar a un bando en cada casilla.

- **Quién cuenta:** los rivales que se ven y podrían tirar: les queda
  munición y no tienen a nadie pegado.
- **Qué contesta:** cuánto espera recibir por pulso uno de los nuestros parado
  en una casilla, en milésimos de herida, que es la unidad de las cuentas de
  la carga. Suma lo de cada rival que le llega: en su alcance, con la línea
  libre, y sin uno de sus compañeros pegado a esa casilla, porque ahí no
  tiraría por miedo. Cada uno, con la cuenta del tiro, la cobertura incluida.
- **Cuándo se calcula:** se pide por casilla y se guarda por el resto del
  pulso, dentro de `Mapas`, como el mapa de peligro.
- **La línea es la real**, la misma función de la regla, y no la del
  recuerdo del bando. Las casillas que importan están cerca y a la vista, y
  cuando leer algo cuesta, la IA puede mirar lo que hay de verdad.

### 10.2. El tiempo cuesta

El `Evaluador` (`postura.rs`) recibe la lectura de los tiros de los dos
bandos. Las cuentas que comparan disposiciones suman lo que se recibe y lo que
se tira mientras se espera, por cada pulso hasta el choque, y como mucho
hasta el horizonte de hoy, de 24 pulsos:

- ~~el intercambio de la guardia (`intercambio`);~~
- la carga simulada contra una formación (`recibir_carga`);
- ~~el valor de una carga (`valor_en`).~~
- la carga simulada nuestra (`simular_carga`), según la revisión (§10.8).

Hoy esas cuentas no cambian si todos se alejan juntos, porque el tiempo es
relativo. Con tiros deja de ser así, a propósito.

### 10.3. Aguantársela

- **Esperar o cargar.** `CuentasCarga` compara la carga con esperar en la
  línea o en un paso angosto. Con los tiros sumados, esperar a tiro cuesta, y
  la carga paga los tiros que recibe mientras se arrima y corre. Aguantársela
  sale de esa comparación (diseño §6.3).
- **Cubrirse.** La formación elige dónde formar entre el lugar del grupo y
  los pasos angostos. Suma como candidatos los lugares cercanos donde no le
  pueden tirar, valorados con la misma carga simulada y con los tiros.
- **Irse.** Hoy la IA no se va por su cuenta. Cuando exista la retirada
  voluntaria, que está pendiente, su cuenta suma los tiros.

### 10.4. Resistir

Resistir hoy solo deja Pelear y Juntos (`repertorio`). A tiro, quedarse
cuesta. Su cambio de plan mira ese costo: si esperar le cuesta más que ir,
cambia. A qué plan pasa se decide con el inventario de los planes al empezar
la etapa.

### 10.5. Los caminos

`ir_tactico` suma a cada casilla de la ruta lo que le pueden tirar ahí, con
su propio peso, aparte del riesgo de repliegue y del peligro inmediato. Así
los caminos prefieren ir cubiertos.

### 10.6. Ir por el que tira

En la búsqueda de puestos de ataque, atacar a quien tira suma lo que deja de
tirar mientras pelea. Pesa por lo que deja de hacer, no por ser arquero
(diseño §6.4).

### 10.7. Lo que se mide

Los milisegundos por pulso en `--combates`, antes y después. Ayudan el
alcance de cada arma, que los que tiran son pocos y que se calcula por
casilla pedida.

### 10.8. Revisión antes de la etapa (2026-12-29)

Con lo que mostraron las etapas 1 y 2 y el código revisado de nuevo.

**Lo que se vio.** Desde lejos (38 columnas), los dos bandos forman la línea
(`Juntos`) a unas 24 casillas uno del otro, fuera del alcance del arco corto
(16), y se quedan ahí hasta que el juego le pregunta al jugador. El §10, tal
como está, no lo arregla: cobra el tiempo que se pasa a tiro, y fuera de
alcance no le tiran a nadie. Falta la otra mitad de «el tiempo cuesta»: lo
que deja de tirar quien espera fuera de alcance.

1. **La lectura (§10.1) queda**, pedida desde los dos bandos: lo que nos
   pueden tirar en cada casilla, y lo que nuestros tiradores les pueden tirar
   a ellos en la suya. Es el mismo `MapaTiros`, uno por bando, en `Mapas` y en
   el `Evaluador`.
2. **Una sola cuenta del tiempo**, en el `Evaluador`: dónde está cada uno, de
   los dos bandos, en cada pulso → lo que recibimos menos lo que tiramos, en
   milésimos de herida, como mucho 24 pulsos (`HORIZONTE_EXPOSICION`). Quien
   está pegado a un rival no tira ni recibe tiros: lo dice la lectura. La
   usan dos cuentas, que se suman al valor de su choque:
   - **la carga simulada** (`simular_carga`), con los caminos que ya guarda
     pulso por pulso (`CargaSimulada.caminos`), hasta el choque;
   - **recibir la carga en formación** (`recibir_carga`), por los pulsos
     hasta que llega la carga rival; si el rival no carga, los 24.

   Cambia respecto del §10.2: el intercambio de la guardia (`intercambio`)
   da otra unidad, golpes pesados por el valor de cada uno, y no milésimos;
   los tiros le llegan a la guardia por su camino (punto 6). El valor del
   choque (`valor_en`) es el choque sin camino: el tiempo ya lo cuentan las
   dos de arriba.
3. **Esperar o cargar (§10.3).** `CuentasCarga` queda como está: compara la
   carga con esperar, y las dos cuentas ya traen los tiros. Esperar a tiro
   cuesta; la carga paga lo que recibe mientras se arrima y corre.
4. **Dónde formar (§10.3, cubrirse).** La formación (`formacion`) elige hoy
   entre el lugar del grupo y los pasos angostos, con `recibir_carga`. Suma
   dos clases de lugares, valorados con la misma cuenta:
   - **a cubierto:** los lugares cercanos donde la lectura dice que no nos
     pueden tirar;
   - **a tiro** *(agregado mío)*: si tenemos quien tire, el lugar más
     cercano desde el que nuestros tiradores alcanzan a los rivales, con
     el mismo incentivo que la carga (`ARROJO`), porque sin él dos bandos
     iguales tampoco se acercan nunca. Es lo que arregla lo de lejos: quien
     tira forma a tiro, y entonces al rival le cuesta esperar y elige entre
     cargar, cubrirse o contestar los tiros.
5. **Resistir (§10.4).** Resistir forma en el mejor lugar que tiene, y con el
   punto 4 ese lugar ya cuenta los tiros y la cobertura. No cambia el plan.
   Si en los combates de prueba se queda recibiendo tiros sin moverse, el
   cambio de plan se propone aparte.
6. **Los caminos (§10.5).** `costo_de_exponerse` (`reparto.rs`), que ya
   carga el costo de pararse donde llegan varios rivales a pegar, suma lo que
   nos pueden tirar en cada casilla, con su propio peso. Lo usan las rutas de
   `ir_tactico` y la guardia paso a paso.
7. **Ir por el que tira (§10.6).** En la búsqueda de puestos de ataque, cada
   rival que tira lleva lo que hiere por pulso tirando, con la misma cuenta
   de `se_queda_tirando`. Si queda pegado a uno de los nuestros, deja de
   tirar, y eso vale a favor del puesto.

**Los combates de prueba** (diseño §7), con bandos iguales salvo las armas a
distancia:

- «Tiros: arcos cortos en el vacío, 4 contra 4, en alerta, lejos», el de la
  etapa 1 a 38 columnas, para ver que se acercan;
- una línea con dos arqueros detrás contra una línea sin arqueros;
- una línea contra cuatro arqueros solos;
- hostigadores con jabalinas contra guardias;
- el «Fuerte en descampado» (forzado, como el palacio), con arqueros en la
  galería de tiro y sus aspilleras.

Se juzga lo del diseño (§7): que el bando sin arqueros no se quede esperando
a tiro ni se vaya, y que busque llegar al que tira. Los pesos (cuánto vale un
pulso de tiro frente a un paso de camino) se ajustan con estos combates.

Pruebas: una de la lectura (no cuenta al que tiene un rival pegado ni la
casilla pegada a uno de sus compañeros, y el muro tapa) y una de la cuenta
del tiempo (esperar a tiro cuesta, fuera de alcance no). Se miden los
milisegundos por pulso. Va en el PLAN-2026-108.

### 10.9. Lo que cambió al programarla (2026-12-29)

- **La alerta** *(agregado al programar)*. Desde lejos ningún bando entraba
  en combate: la alerta salía solo de que un rival pudiera llegar a pegar en
  12 pulsos, y sin alerta no se decide ninguna maniobra. Ahora también pone
  en alerta, a los dos bandos, que un tirador tenga a un rival a tiro en 12
  pasos o menos (`amenaza_mas_cercana`, `tiro_mas_cercano`). Es el punto 8
  de la revisión.
- **A cubierto** es detrás de algo que tapa la línea: un rival tiene la
  casilla en su alcance, pero no la ve. La primera versión tomaba también
  las casillas fuera del alcance, y la línea se iba un paso para atrás en
  vez de tirar.
- **Los caminos** (punto 6): el costo de los tiros va en las rutas de
  `ir_tactico`. ~~Y la guardia paso a paso.~~ La guardia tiene su propia
  cuenta de exposición y no lo usa.
- **La lectura** vive en `direccion/postura/tiros.rs`, dentro del
  evaluador, y no en `Mapas`: los caminos la toman del evaluador del pulso.
  Lo que tapa y cubre cada casilla se guarda en la pizarra
  (`LineasDeTiro`), y la regla de la línea y la de la cobertura son las
  mismas funciones para la vista, el tiro y la IA.
- **La formación del pulso se guarda** (`ClaveFormacion`): esperar,
  cargar y la contracarga preguntaban lo mismo hasta tres veces por pulso.
- **El fuerte con arqueros** salió de los combates de prueba: el fuerte
  forzado de las pruebas tiene un solo guardia que pelea. Queda en
  pendientes.

**Lo medido**, cinco semillas por combate:

| Combate | Antes | Ahora |
|---|---|---|
| Arcos cortos, a tiro | tiran desde el primer pulso, ~3 ms | igual, 2 a 5 ms |
| Arcos cortos, lejos | forman a 24 casillas y esperan | se acercan, tiran desde el pulso 20 y pelean, 3 a 6 ms |
| Línea con dos arqueros contra una línea, lejos | — | el bando con arcos gana en cuatro de cinco, 4 ms |
| Una línea contra cuatro arqueros, lejos | — | la línea no espera: carga y va por los arqueros, pero cae antes de llegar; 5 a 7,5 ms |

La línea contra los cuatro arqueros pierde siempre: son cuatro arcos contra
gente sin escudo ni armadura. Se juzga la decisión, y la decisión es la del
diseño. Los hostigadores con jabalinas usan clases del contenido: se juegan
en la serie de `--combates`, no en las pruebas del núcleo.

## 11. El contenido

### 11.1. `equipamiento.ron`

Un grupo nuevo, `a_distancia`, con el nombre de cada arma, el tiro con su
artículo y la munición. Las cuatro armas, ni una de más ni de menos, como los
demás grupos:

```ron
a_distancia: [
    (clave: "cuchillosArrojadizos", nombre: "Cuchillos arrojadizos", proyectil: "un cuchillo", municion: "cuchillos"),
    (clave: "jabalinas", nombre: "Jabalinas", proyectil: "una jabalina", municion: "jabalinas"),
    (clave: "arcoCorto", nombre: "Arco corto", proyectil: "una flecha", municion: "flechas"),
    (clave: "arcoLargo", nombre: "Arco largo", proyectil: "una flecha", municion: "flechas"),
],
```

- El tiro va con su artículo («una flecha», «un cuchillo») para que las frases
  no tengan que saber si la palabra es femenina o masculina.
- Inválido, con el error que dice qué archivo y qué clave:
  - si falta un arma: «equipamiento.ron: a_distancia: falta «arcoLargo»»;
  - si sobra una clave: «… «ballesta» no es una pieza del juego»;
  - si falta el tiro o la munición, o uno está vacío.

### 11.2. `clases.ron`

Un lugar nuevo por clase, `distancia`, junto a `principal` y `secundaria`.
Por ejemplo, `distancia: "jabalinas"`. Ninguna clase lo usa todavía: lo elige
el usuario. Inválido:

- un arma a distancia en `principal` o `secundaria`: «… principal:
  «jabalinas» es un arma a distancia: va en distancia»;
- un arma de mano en `distancia`: «… distancia: «espada» no es un arma a
  distancia»;
- un arma a distancia en `opcional`: «… opcional: las armas a distancia
  todavía no son opcionales». La reunión no las ofrece (diseño, pregunta 6),
  y si estuvieran en la lista, nadie las usaría sin avisar.

### 11.3. En la app

`CatalogoClases` lee el grupo nuevo y guarda, además del nombre, el tiro y la
munición de cada arma, que se piden por la clave igual que hoy el nombre de
una pieza.

## 12. El combate de prueba

`CombateDePrueba` suma, para cada bando, quiénes tiran:

```rust
struct Tiradores { cuantos: u8, arma: ArmaDistancia }
// tiran_grupo: Option<Tiradores>, tiran_rivales: Option<Tiradores>
```

`fijar_clases` les da el arma a los primeros que pelean de cada bando, sobre
el equipo de su clase. Así las pruebas no tocan las clases del contenido, que
elige el usuario.

~~El de la etapa 1, para verlo: **«Tiros: arcos cortos en el vacío, 4 contra
4, en alerta, lejos»**. Va en el vacío grande, con dos de cada lado con arco
corto, y todos con la clase de quien no tiene clase (persona), como los
combates del vacío. Los bandos son iguales, para juzgar las decisiones y no
el balance. Lejos, a 38 casillas, porque desde ahí el arco corto no llega: se
ve cuándo empiezan a tirar.~~

**Cambiado al probarlo (2026-12-29):** «Tiros: arcos cortos en el vacío, 4
contra 4, en alerta, a tiro», a la distancia de siempre (16 columnas). Desde
lejos, los dos bandos forman a 24 casillas, fuera del alcance del arco corto,
y esperan: esperar todavía no cuesta nada, que es lo que arregla la etapa 3.
Con cinco semillas se tira desde el primer pulso, entre 14 y 35 tiros por
combate, a unos 3 ms por pulso. Los combates de las etapas 2 y 3 son los del
diseño (§7) y van en sus planes.

## 13. El retrato

`EquipoPuesto` deja de tener `lanza: bool` y `en_mano: Option<Arma>`, que hoy
se excluyen entre sí, y pasa a tener una sola cosa en la mano, más lo de la
espalda:

```rust
enum EnLaMano { Lanza, ArcoLargo, Corta(Arma) }

struct EquipoPuesto {
    armadura, casco, escudo, casco_en_la_mano, // como hoy
    en_la_mano: Option<EnLaMano>,
    /// Lo que cuelga detrás del busto.
    espalda: Option<ArmaDistancia>,
}
```

- **`poner`.** La lanza siempre va en la mano. El arco largo va en la mano si
  no hay lanza, y su carcaj en la espalda. Con lanza y arco largo, del arco se
  ve solo el carcaj. ~~El arco corto, con su carcaj, y las jabalinas van en la
  espalda.~~ Cambiado por el usuario (2026-12-29): en la espalda quedaban
  flotando. El arco corto y las jabalinas van en la mano como el arco largo,
  si no hay lanza; si no, no se ven. Los dos arcos llevan el carcaj en la
  espalda; las jabalinas, nada. Los cuchillos no se dibujan. El arma corta va
  en la mano si todavía no hay nada.
- **El orden en que se las pone** (`piezas_de`): la armadura, el casco, el
  escudo, el arma a distancia, la lanza y las del cinturón.
- **`al_hablar`.** Saca lo de la mano y el escudo, y se lleva el casco en la
  mano, como hoy. Lo de la espalda queda, porque va colgado (diseño §4.10).
- **`vestir`.** Lo de la espalda se pinta primero y solo donde el busto no
  tiene nada: queda detrás. El carcaj va a la izquierda de la imagen, apoyado
  en el hombro del brazo de adelante, y la mano con el arma, ~~cuatro~~ cinco
  columnas más a la derecha, para que se vea el hombro (usuario,
  2026-12-29).
- **Las armas de guerra** (usuario, 2026-12-29): la lanza y el arco largo, tan
  grandes que no van al cinturón. Al ponerse el equipo van la secundaria, el
  arma a distancia y la principal, y cada una toma la mano, salvo un arma de
  guerra: esa queda, y entre las dos, la lanza. Después, todo lo de hoy. El arco largo en la mano
  se pinta como la lanza, con la mano en el mango.
- **Los dibujos nuevos** (`content/base/equipo/`, y en `DIBUJOS_EQUIPO`):
  `arcoCorto-retrato` (el arco con su carcaj), `jabalinas-retrato`,
  `carcaj-retrato` y `arcoLargo-retrato`. Los propongo antes de dibujarlos,
  con su lugar en el busto, como la lanza.
- **El vestidor** suma las cuatro armas, solas y con el resto del equipo.

## 14. Pruebas

Solo las que importan, adaptando las de hoy con cambios mínimos:

| Prueba | Qué comprueba |
|---|---|
| La tabla de armaduras (`equipo.rs`, la de hoy) | Suma las cuatro columnas del diseño, las heridas, el alcance y la munición. Las columnas de hoy no cambian. |
| La cuenta del tiro (`equipo.rs`, nueva) | El escudo grande da 6 contra un tiro y 4 contra un golpe; el chico no salva de un tiro; la cobertura no se suma al escudo y le vale al desprevenido; con el arco en las manos no hay escudo. |
| La regla (`reglas/tirar.rs`) | No se tira con un muro en el medio, fuera de alcance, con un rival pegado, sin munición ni corriendo; a quien corre, sí. |
| La resolución | El tiro gasta munición y no empuja; con el dado fijo, el que falla le da al compañero pegado y deja el desvío y la herida. |
| La IA de la etapa 1 | Quien queda en la línea sin nadie a mano tira; no le tira al que tiene pegado a un compañero. |
| El contenido (app) | Se leen los dos archivos con lo nuevo, y fallan los tres casos inválidos de §11.2. |
| El retrato (app) | En la mano, la lanza antes que el arco largo y el arco largo antes que la espada; al hablar queda la espalda. |
| Los combates de prueba | La de hoy, que arma y juega cada combate, ya juega el nuevo. |

Se adaptan sin cambiar lo que comprueban las pruebas que arman a mano una
forma de golpe, un equipo o un equipo puesto. A mano: `--combates`, el combate
nuevo, mirando el vuelo, las frases y los milisegundos por pulso.

## 15. Etapas y planes

**Etapa 1**, el PLAN-2026-106, con un commit por parte:

1. **La cuenta.** Los tipos, `Medio`, las tablas, la cobertura y el arco en
   las manos. Con armas de mano todo da lo mismo, y las pruebas de hoy lo
   comprueban.
2. **La regla y la resolución.** `reglas/tirar.rs`, la validación, los golpes
   y los tiros, los sucesos, la traza, y devolver el golpe y lo que tocó la
   carga con solo los golpes de mano.
3. **El contenido y la app.** Los dos archivos, la reunión con el arco largo,
   y las piezas.
4. **La IA mínima.** `tiro_desde_el_lugar` al final de `decidir`.
5. **Lo que se ve.** Las fichas, el vuelo, las frases, el registro y la
   terminal. Antes, los dibujos propuestos.
6. **El retrato.** `EquipoPuesto`, los dibujos propuestos y el vestidor.
7. **El combate de prueba** y la medición.

**Etapas 2 y 3**, los PLAN-2026-107 y 108. Antes de cada una se revisan el §9
o el §10 con lo que mostró la anterior, y el usuario los aprueba.

## 16. Decisiones técnicas

1. **Las armas a distancia en un tipo propio, no en `Arma`.** Lo que pega de
   cerca no puede recibir un arco por error, y el contenido no puede poner un
   arco de principal.
2. **«Con qué» (`Medio`) en la cuenta**, en vez de funciones aparte para el
   tiro. Es una sola cuenta, como pide el contrato 18.
3. **`Intento::Tirar`, propio.** Cada parte que lee los intentos tiene que
   decidir qué hace con un tiro, y una reacción no lo pisa.
4. **La munición gastada, no la que queda.** Como el daño del escudo: el
   equipo de la clase ya viene lleno.
5. **El arco en las manos, un dato del pulso** que pone la resolución. La IA
   no sabe quién va a tirar.
6. **La cobertura en el encaro**, calculada por el encuentro. Dónde está cada
   cosa lo sabe el encuentro; cuánto vale, la cuenta.
7. **El desvío, un suceso propio.** `Suceso::Golpe` sigue siendo siempre entre
   rivales.
8. **Devolver el golpe y lo que tocó la carga, solo con golpes de mano.** Son
   cosas del cuerpo a cuerpo.
9. **La IA de la etapa 1, en un solo paso al final de `decidir`.**
10. **Los tiros, aparte del peligro de hoy** (diseño §6.2 y §8).
11. **La lectura de la etapa 3, con la línea real**, la misma función de la
    regla.
12. **Los combates de prueba dan las armas**, sin tocar las clases del
    contenido.
13. ~~**Las armas a distancia no van en el opcional, por ahora**, con un error
    claro, en vez de ignorarlas sin decir nada.~~ **Cambiado (2026-12-29):**
    van en el opcional, y la reunión ofrece la parte «A distancia»: «como
    siempre» o «con armas a distancia». Con armas livianas, el arco largo
    no.

## 17. Riesgos

- **Cambiar lo que recibe la cuenta toca muchos lugares.** Por eso va primero
  y solo: con armas de mano tiene que dar lo mismo, y las pruebas de hoy lo
  dicen.
- **El desvío casi no pasa al jugar**, porque la IA no tira cuando hay un
  compañero pegado. Lo cubre la prueba de la resolución, con el dado fijo.
- **Muchos tiros por pulso** podrían hacer lenta la presentación. Por eso
  vuelan juntos (§8.2).
- **El tirador que se queda mirando** cuando todos pelean pegados: se arregla
  en la etapa 2 (§9, punto 3). En la etapa 1 se ve torpe, y no se emparcha.
- **La lentitud de la lectura de la etapa 3** (§10.7).
- **Que nadie pueda pararse en ningún lado**, si los tiros entraran en el
  peligro de hoy. Por eso van aparte.

## 18. Lo que no entra

Lo del diseño (§9): recoger munición o armas, tirar en silencio, la andanada
desde la emboscada, la ventaja de tirar desde arriba y el sonido del tiro.
Además, por las respuestas del usuario: darle la espalda al que tira, ~~ofrecer
las armas a distancia en la reunión~~ (hecho el 2026-12-29), quién se arriesga a tirar a la pelea de
los suyos y qué clases las llevan por defecto.
