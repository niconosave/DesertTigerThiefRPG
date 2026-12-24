# Diseño técnico: equipamiento de combate

| Campo | Valor |
|---|---|
| Versión | 0.1 |
| Estado | Borrador para revisión (2026-12-23), sin código |
| Diseño | [Equipamiento de combate](../../diseno/equipamiento-de-combate.md), acordado |
| Rama | `feature/acrobatics-n-equipment` |
| En paralelo | [Contrato 17, acciones acrobáticas](./17-acciones-acrobaticas.md) (§8) |

## 1. Propósito

Este contrato lleva al código el diseño acordado: cada ficha recibe al
empezar el encuentro el equipo de su clase, y el golpe lo usa. Las reglas se
toman del diseño; acá se dice dónde vive cada cosa, en qué orden se resuelve
y qué piezas del código quedan, cambian o desaparecen.

## 2. Inventario: qué decide hoy sobre el golpe

| Pieza | Qué hace hoy | Con el equipo |
|---|---|---|
| `Ficha.ataque`, `Ficha.defensa` (`mod.rs`) | `fuerte` +2 y `agil` +2, puestos en `generacion/colocacion.rs` | **Quedan.** El equipo va en un campo aparte |
| `Ficha.golpes` | 0 a 3: sano, herido, incapacitado, muerto | **Queda.** Un arma de guerra suma 2 de una vez |
| `reglas/golpear.rs`, `fase_golpes` | Junta ataques intencionales y una reacción por defensor; la reacción mira `contacto()` | **Cambia:** la reacción mira el cubo de golpe (§5) |
| `reglas/golpear.rs`, `resolver_golpes` | d20 + ataque − penalidad contra 10 + defensa + compañeros; hiere con margen 5, con 20 o contra un incapacitado; acierto justo empuja o frena; acorralado hiere | **Cambia:** protección, heridas por arma, escudo, salvaciones, +10 al incapacitado (§4) |
| `bono_por_companeros` (`mod.rs`) | +1 por compañero en contacto, hasta 2 | **Queda.** Sigue usando el contacto, no el alcance |
| `invulnerable` (`mod.rs`) | Pruebas: los aliados no reciben heridas | **Queda.** También protege el escudo de la ficha |
| `direccion/maniobras/pelear.rs`, `comportamientos.rs` (`atacar_en_contacto`), `direccion/reparto.rs` (cuatro lugares) | Emiten `Intento::Atacar(j)` cuando el rival está en `contacto()` | **Cambian:** preguntan por el cubo de golpe (§5). `Intento::Atacar(j)` no cambia |
| `direccion/postura/choque.rs`, `Combatiente::hiere` | Estima las heridas de un golpe con `15 + defensa + bono − ataque` para juzgar una carga | **Cambia:** usa la misma cuenta que el golpe, con el equipo (§6) |
| `peligro.rs`, `amenaza.rs` | Dónde llega a pegar un rival, por contacto | **Queda** en la primera versión: la IA no busca la distancia de la lanza (diseño §8) |
| `Suceso::Golpe`, `Suceso::Herida` | Golpe con acierto y reacción; herida por golpe | **Cambia** `Golpe` (dice si fue al escudo) y **se suman** sucesos de escudo y salvación (§7) |
| `Traza::Golpe` (`traza.rs`) | Dado, margen, compañeros, desprevenido y resultado | **Cambia:** suma arma, blanco y salvaciones (§7) |
| `generacion/colocacion.rs` | Arma las fichas de actores (por características) y de genéricos (por clase) | **Cambia:** asigna el equipo (§3.3) |
| `generacion/de_prueba.rs` | Grupo de actores del mundo falso contra guardias genéricos | **Cambia:** fija la misma clase a los dos bandos (§9) |
| App, `sesion/encuadre.rs` | Saca el efecto de herida de la suba de `golpes` | **Queda,** y se suman los efectos de escudo y salvación (§7) |
| App, persistencia de heridas | `herido`, `incapacitado` y `muerto` pasan al Mundo | **Queda.** El equipo y el daño del escudo no pasan al Mundo |
| Validación de eventos (`mod.rs`, ataque y defensa contra rasgos) | Un evento no puede desincronizar ficha y actor | **Queda.** El equipo no se compara: se asigna al empezar y no cambia con eventos |
| Contenido, `caracteristicas.ron` y actores | Sin clases de equipo | **Cambia:** cinco características nuevas; el príncipe y su sirviente son caballeros |

Nada desaparece: el golpe de hoy es el caso «espada, sin armadura», y una
ficha sin clase lo sigue jugando igual.

## 3. Modelo de datos

### 3.1 Tipos

Un módulo nuevo, `encuentros/equipo.rs`, con los tipos y las tablas. Todo es
`Copy` y chico, porque las fichas se copian en cada pulso.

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

enum Clase { Caballero, GuerreroLigero, GuerreroPesado, GuardiaDeCiudad, Ladron }
```

- `Ficha` suma `equipo: Equipo`. Entra en la igualdad de fichas, así que el
  certificado de cierre ya lo cubre.
- `Equipo::default()` es «sin clase»: espada y nada más, como hoy. `Ficha`
  se construye en dos lugares, los dos en `generacion/colocacion.rs` (actor y
  genérico); las pruebas la sacan de ahí.
- **Invariante:** la secundaria nunca es una lanza. Se comprueba al armar el
  equipo de una clase.

### 3.2 Tablas

Funciones puras en `equipo.rs`, con `match` sobre los tipos; sin datos en
contenido mientras no haya culturas ni reinos.

- `proteccion(arma, armadura) -> i16`: lo que la armadura suma al número para
  herir. Sale de la tabla del diseño §5 restando 15: espada contra malla, 5;
  maza contra gambesón, 2; lanza contra coraza, 2; y así.
- `heridas(arma) -> u8`: 1 la espada, 2 las armas de guerra.
- `bono_escudo(escudo) -> i16`: 3 el mediano, 4 el grande, 0 el chico.
- `dano_escudo(arma) -> (i16, u8)`: número para dañarlo y heridas que le
  hace (espada 20 y 1, hacha 14 y 2, maza 15 y 1, lanza 18 y 1).
- `salvaciones(&Equipo) -> impl Iterator<Item = (Pieza, i16)>`: casco
  abierto 15, casco cerrado 11, escudo chico 15, en ese orden.
- `alcance(arma) -> u8`: 2 la lanza, 1 el resto.
- `Clase::equipo() -> Equipo`: la tabla del diseño §9.

### 3.3 Asignación

En `generacion/colocacion.rs`, al armar las fichas:

- **Actores:** la clase sale de una característica (`caballero`,
  `guerreroLigero`, `guerreroPesado`, `guardiaDeCiudad`, `ladron`). Sin
  ninguna, `Equipo::default()`. Con más de una, error de contenido.
- **Genéricos:** `ClaseGenerico::Guardia` y `GuardiaCiudad` son guardias de
  ciudad, `Soldado` es guerrero pesado, y `Sirviente` y `Gente` van sin arma
  (no pelean).
- El equipo vive solo en el encuentro: no se escribe en el Mundo, y el daño
  del escudo se olvida al terminar.

Contenido: las cinco características en `caracteristicas.ron`, y
`caballero` en `principe_perdido.ron` y en `sirviente.ron`.

## 4. Resolución del golpe

`resolver_golpes` sigue resolviendo todos los golpes del pulso desde la
instantánea `antes`, con muerte mutua posible. Cambia lo que pasa dentro de
cada golpe `(i, j)`.

### 4.1 Elegir arma y blanco

Antes de tirar, `mejor_golpe(antes, i, j, reaccion)` devuelve el arma y si va
a la persona o al escudo. Es la única pieza que «elige lo que más conviene»
(diseño §6), y la usan tanto los ataques como las reacciones:

- Solo cuentan las armas que llegan a `j` (§5). Sin arma, golpe desarmado.
- Al escudo solo se puede ir si es mediano o grande y no está destruido.
- **Ataque:** gana la opción con más probabilidad de hacer daño. A la
  persona, la de herirla y que no se salve; al escudo, la de dañarlo. En
  empate, la persona; después, el arma con más heridas; después, la
  principal.
- **Reacción:** gana la opción con más probabilidad de frenar. A la persona,
  la de acertarle; al escudo, la de dañarlo.

Las probabilidades salen de las mismas tablas, sin tirar dados, así que la
elección no gasta azar.

### 4.2 Golpe a la persona

```
mod_atacante = ataque − penalidad_herido
             + (5 si i tiene arma y j no) − (5 si i no tiene arma)
             + (10 si j está incapacitado)
defensa_j    = 0 si desprevenido, si no: defensa + bono_escudo(si no está destruido)
margen       = dado + mod_atacante − (10 + defensa_j + compañeros)
acierto      = dado == 20 || (dado != 1 && margen >= 0 && !parado)
herida       = (dado == 20 || margen >= 5 + proteccion(arma, armadura_j)) && !invulnerable
```

- **Desaparece** el `golpes == 2` automático: el incapacitado tiene +10.
- **El desprevenido no usa el escudo,** porque el escudo es «lo suyo» (diseño
  §2 y §6). La armadura y el casco valen igual.
- `parado` no cambia: compara el margen con los compañeros.
- **Salvación:** si hay herida, se tira un d20 por cada pieza de
  `salvaciones`, en orden, hasta que una llegue. Si alguna llega, no hay
  herida (diseño §7). Se tira también contra el 20 y contra el incapacitado.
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
  o si hay una casilla intermedia `m` a alcance 1 de las dos puntas que no es
  pared ni sólido. Una persona en `m` no corta el golpe (diseño §8). Así
  valen las mismas reglas de esquinas y de niveles que el cubo de 1.
- **Quién lo usa:** la generación de `Intento::Atacar` (los seis lugares del
  §2) y la reacción de `fase_golpes`. `mejor_golpe` lo usa por arma: a dos
  casillas solo llega la lanza.
- **Quién no:** `contacto()`, `bono_por_companeros`, recoger, abrir,
  formarse, percibir, el mapa de peligro y la postura.
- **Costo:** el chequeo de dos casillas mira hasta 26 intermedias, y solo para
  quien lleva lanza.

## 6. IA

- **Atacar** sigue siendo `Intento::Atacar(j)`: la IA elige a quién, y
  `mejor_golpe` elige cómo. Si más adelante la IA necesita elegir distinto
  (por ejemplo, romper un escudo para un compañero), la elección pasa al
  intento.
- **Estimación de la carga** (`Combatiente` en `postura/choque.rs`): guarda el
  equipo y `hiere()` devuelve las heridas esperadas con la misma cuenta del
  §4.1, para que la IA no cargue contra un caballero creyendo que lo hiere
  con 15. Puede leer el equipo del rival, porque la IA puede ver el estado
  interno.
- **Mapa de peligro y postura:** siguen con alcance 1. Un lancero puede pegarle
  a quien se acerque sin que el mapa lo prevea; es lo que dice el diseño §8
  para la primera versión.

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
  salva», con su frase debajo de la acción, como los demás. El registro de
  combate los anota.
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
- **`Ficha`** suma campos en las dos ramas (`equipo` acá; derribado y
  fallos allá): las dos construcciones de `colocacion.rs` van a chocar al
  juntar, y se resuelven sumando los tres campos.

## 9. Pruebas

Solo las críticas:

- **Tablas:** una por tabla, contra los números del diseño, incluida la
  secundaria que nunca es lanza.
- **Golpe:**
  - espada contra malla solo hiere con 20;
  - un arma de guerra deja incapacitado a un sano;
  - el casco salva el golpe entero;
  - el incapacitado se salva y tiene +10;
  - el desprevenido no usa el escudo.
- **Escudo:**
  - el hachazo rompe un escudo mediano de una vez;
  - el golpe al escudo no empuja;
  - el daño al escudo nunca pasa a la persona;
  - la reacción que daña el escudo frena.
- **Alcance:** la lanza llega a dos por encima de una persona y no por encima
  de una pared; la reacción del lancero frena a quien se acerca.
- **Elección:** el hacha va al escudo y la espada, a la persona, contra el
  mismo blanco.
- **Combates de prueba:** `CombateDePrueba` suma la clase de cada bando, por
  defecto «sin clase» para los dos, así la serie de hoy no cambia. Se suman
  combates de equipo distinto: espada contra malla, hacha contra escudo
  mediano, lanceros contra espadachines.
- **Pruebas que se adaptan:** las que fijan dados contra guardias genéricos
  pueden cambiar, porque ahora llevan coraza, casco y escudo chico. Se
  adaptan con cambios mínimos o armando el genérico sin clase.
- **Banco:** los combates duran más, así que los números de referencia se
  van a mover. No se regraban sin preguntar.

## 10. Etapas

1. **Modelo y asignación:** `equipo.rs`, `Ficha.equipo`, clases, colocación
   y contenido. Nadie usa el equipo todavía: el juego no cambia.
2. **Golpe:** protección, heridas por arma, salvaciones, +10 al
   incapacitado, desarmado, escudo y `mejor_golpe`, con sucesos y trazas.
3. **Alcance:** `alcance_golpe` por arma y lanza a dos, en ataques y
   reacciones.
4. **IA:** `Combatiente::hiere` con el equipo.
5. **Presentación:** efectos y registro de escudo y salvación.
6. **Combates de prueba con equipo distinto,** y prueba jugable.

## 11. Decisiones técnicas para revisar

Las tomé al bajar el diseño al código; ninguna cambia una regla acordada:

1. **La elección es una función de las reglas** (`mejor_golpe`) y
   `Intento::Atacar(j)` no cambia (§4.1 y §6).
2. **Qué es «lo que más conviene»:** en un ataque, más probabilidad de hacer
   daño; en una reacción, más probabilidad de frenar (§4.1).
3. **El desprevenido no usa el escudo,** ni el bono ni la salvación del chico,
   porque el escudo es «lo suyo» (§4.2).
4. **Alcance 2** por una casilla intermedia que no sea pared (§5).
5. **Mapa de peligro y postura con alcance 1** en la primera versión (§6).
6. **Combates de prueba sin clase por defecto,** para que la serie de hoy no
   cambie (§9).

## 12. Riesgos

- **Combates más largos.** Es buscado (diseño §13.1), pero puede destapar
  trabas que hoy no aparecen porque todo termina rápido. El contador de
  pulsos sin avance de los combates de prueba ayuda a verlas.
- **Lanceros y mapa de peligro:** con el mapa en alcance 1, la IA va a
  caminar dentro del alcance de una lanza sin preverlo. Si eso arruina las
  cargas, el mapa pasa a usar `alcance_golpe` antes de lo previsto.
- **Choque al juntar las ramas** en `Ficha` y en los sitios que emiten
  ataques (§8).
