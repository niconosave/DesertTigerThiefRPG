# Combates de prueba

| Campo | Valor |
|---|---|
| Estado | Segunda versión, aceptada por el usuario (2026-12-23), sin código: los escenarios salen de las recetas y el abierto, de una receta vacía nueva. La primera versión (mapas dibujados a mano) queda descartada, al final |
| Rama | `feature/attack-n-rescue-actions`, con `refactor/combate` ya unida |
| Plan | [PLAN-2026-094](../planes/pendientes/2026-12-23-94-combates-de-prueba.md) |

## 1. Qué se busca

Unos pocos combates armados de antemano que se juegan uno tras otro desde la
terminal, con un parámetro. Al final, una pantalla con lo que pasó en cada uno.

Lo que se prueba es **el combate**, no los escenarios: cómo se mueven, cargan,
rodean, resisten y persiguen. Los escenarios son el lugar donde eso pasa. Lo
principal es el **espacio vacío**, donde se ve bien cómo se mueve cada uno sin
que nada les estorbe. Después, unos pocos lugares difíciles: un paso angosto,
una escalera, el palacio y una evacuación.

## 2. Lo que hay hoy

| Pieza | Dónde | Qué hace | Para esto |
|---|---|---|---|
| Recetas | `generacion/recetas/` | Arman el plano de cada tipo de escenario (descampado, palacio, fuerte, campamento…) a partir del tipo del lugar y de su ambiente. | **Queda.** El palacio sale de acá tal cual. |
| Descampado | `recetas/descampado.rs` | Campo de 31 × 17, con rocas sueltas (4 cada cien casillas) y la franja del medio libre. | **Queda.** No alcanza para esto: es chico para 8 contra 8 y siempre tiene rocas. |
| Herramientas del plano | `generacion/plano.rs`: `Plano::nuevo`, `rellenar`, `dispersar`, `espacio`, `conexion`, `escalera` | Con estas arman su plano todas las recetas. Hasta 64 × 64 casillas y 16 de alto. | **Queda.** La receta vacía se arma con ellas. |
| Muros y huecos | `Celda::Muro`; `Celda::Vacio` (el `Casilla::Hueco` del barranco del campamento); `vigilancia.rs`, `opaca` | El muro no se pisa y tapa la vista. El hueco no se pisa pero deja ver: la vista solo la tapan muros, sólidos, puertas cerradas y muebles altos. | **Queda.** Son los obstáculos de la receta vacía. |
| Colocación | `generacion/colocacion.rs`, `colocar_por_papel` | Pone a cada uno según su papel: el grupo en la entrada, los guardias en su ronda, el jefe en su lugar. | **Queda** para el palacio. En la receta vacía, la posición la dice el combate. |
| Participantes | `generacion/participantes.rs` | Salen de las relaciones del mundo; los genéricos, de la fortuna del jefe (2, 5 u 8 guardias, con otros tantos sirvientes). | **Queda.** No sirve para elegir la cantidad: un 8 contra 8 traería además 8 sirvientes. El combate de prueba dice cuántos hay de cada lado. |
| Mundo falso | pruebas del core: `datos(n, grupo)` y `Mundo::nuevo` | Arma un mundo con actores inventados, sin el contenido. | **Queda.** Los combates de prueba usan un mundo así. |
| Escenario forzado | menú de desarrollo; `generacion/forzado.rs` | Cambia el terreno del próximo ataque de la partida. | **Queda.** La lista de combates de prueba se escribe igual que esta lista. |
| Partidas automáticas | `errores_prueba_jugable` y `capacidad_combate` | Juegan muchas semillas sin pantalla y cuentan errores. | **Queda.** Es para medir, no para mirar. |
| Arranque de la terminal | `desert-tiger-terminal/src/lib.rs`, `analizar_argumentos` | Acepta `--content`, `--color-scheme`, `--graphics`, `-B` y `--no-audio`. | **Cambia:** suma `--combates`. |
| Pantalla del encuentro | terminal, `encuentro.rs`; app, `AtaqueActivo` | Muestra un ataque: pulsos, efectos y decisiones. | **Queda.** Los combates de prueba se ven con esta misma pantalla. |

## 3. La propuesta

### 3.1 Cómo se usa

```
desert-tiger-terminal --combates            # todos, en orden
desert-tiger-terminal --combates vacío      # solo los que tengan «vacío» en el nombre
```

Arranca directo en el primer combate, sin pasar por el mapa del mundo. Cada
combate se juega con la pantalla de siempre: podés mirarlo, cambiar la
velocidad y responder las decisiones que aparezcan. Al terminar uno, sigue el
siguiente. Al final, la pantalla de resultados; de ahí se sale del programa.

### 3.2 Qué dice cada combate

Cada combate es una entrada en una lista del core, como la de los escenarios
forzados. Dice cinco cosas:

1. **El lugar.** Una receta del juego (por ahora, el palacio) o la **receta
   vacía** (3.3).
2. **Cuántos hay de cada lado.** Todos genéricos, iguales, de un mundo falso:
   los dos bandos con la misma fuerza, para juzgar las decisiones y no el
   desbalance.
3. **Cómo empiezan.** En alerta (los dos bandos saben del otro y nadie se
   infiltra) o en silencio (el grupo entra sin que lo vean, como en una
   partida).
4. **Dónde empiezan.** En la receta vacía, cada bando en su lado. Salvo que el
   combate diga otra cosa, cada bando empieza **junto**, en una zona chica,
   cerca de los suyos. Puede pedir en cambio que un bando empiece
   **disperso**: repartido por su mitad, lejos unos de otros, sin formación.
   También dice a qué distancia están los dos bandos: cerca o lejos.
   En el palacio, cada uno donde lo pone la colocación de siempre.
5. **La misión.** Atacar, es decir, ganar la pelea; y un robo para la
   evacuación. Rescatar se puede sumar después (sección 4).

Sumar un combate es sumar una entrada a la lista.

### 3.3 La receta vacía

Una receta nueva, solo para estas pruebas. Es un solo espacio vacío, del
tamaño que pida el combate (hasta 64 × 64), sin rocas ni nada. La salida del
grupo queda en un borde. Si el combate necesita obstáculos, usa los de
siempre, que ya existen:

- **Muro:** no se pisa y tapa la vista.
- **Hueco en el piso:** no se pisa pero deja ver, como el barranco del
  campamento. Sirve para un obstáculo que corta el paso sin esconder a nadie.

Con eso salen los dos lugares difíciles:

- **Pasos angostos:** una barrera de lado a lado, de muro o de hueco, con dos o
  tres pasos de una o dos casillas. Del lado del grupo, el lugar para resistir.
- **Una escalera grande:** el espacio en dos alturas, unidas solo por una
  escalera larga en el medio. Un bando arriba y el otro abajo: para
  encontrarse tienen que pasar por la escalera.

### 3.4 La serie

Por orden de importancia. Los de la primera parte son los que más interesan.
Salvo que diga «disperso», cada bando empieza junto en su lado.

**Primera parte: el espacio vacío**

| # | Combate | Qué mira |
|---|---|---|
| 1 | Vacío, 3 contra 3, en alerta | El arrime, la carrera y el choque sin nada en el medio |
| 2 | Vacío, 3 contra 3, sin alerta | El grupo entra en silencio; cómo pasan a pelear cuando los descubren |
| 3 | Vacío, 8 contra 8, en alerta | Lo mismo que el 1, con muchos: la línea larga, si se amontonan o se estorban |
| 4 | Vacío, 8 contra 8, sin alerta | Lo mismo que el 2, con muchos |
| 5 | Vacío, 3 contra 3, rivales dispersos, en alerta | Sin formación de partida: si se juntan antes de pelear y cómo se mueve cada uno |
| 6 | Vacío, 3 contra 5, en alerta | Si el bando grande rodea al chico, y qué hace el chico |

**Segunda parte: el espacio vacío con obstáculos**

| # | Combate | Qué mira |
|---|---|---|
| 7 | Pasos angostos, 3 contra 7, en alerta, lejos | Si el bando chico ve el paso y se acomoda ahí antes de que lleguen |
| 8 | Escalera, 4 contra 4, en alerta | Pelear en la escalera: quién sube, quién espera, cómo se carga en desnivel |

**Tercera parte: el palacio y la evacuación**

| # | Combate | Qué mira |
|---|---|---|
| 9 | Palacio, 4 contra los suyos, sin alerta | El combate que empieza a mitad de la infiltración, entre pasillos, puertas y muebles |
| 10 | Evacuación: robo en el vacío, 4 contra 4, en alerta, lejos | Uno del grupo caído junto al tesoro y los enemigos lejos. Toman el tesoro, cargan al caído, dejan todo afuera y vuelven; los enemigos llegan mientras tanto, y con ellos «de cerca» |

Lo que no tiene combate propio:

- **El palacio en alerta.** Si empiezan sabiendo uno del otro, salen del
  palacio y pelean en la calle: eso ya lo mira el 7, el paso angosto.
- **La contracarga:** en el 1 y el 3 los dos bandos pueden lanzarse.
- **La persecución:** cuando un bando se quiebra y huye, en cualquiera.
- **Muchos contra pocos al revés:** los dos bandos usan la misma IA, así que el
  6 ya prueba los dos lados.
- **El fuerte:** tiene pasillos como el palacio; con uno alcanza por ahora.

### 3.5 La pantalla de resultados

Una fila por combate:

| Combate | Resultado | Pulsos | Caídos (grupo / rivales) | Cargas y choques | Persecuciones | Trabas |
|---|---|---|---|---|---|---|
| Vacío, 3 contra 3, en alerta | Victoria | 41 | 1 / 3 | 1 carga, 1 choque | 1 | — |
| Pasos angostos, 3 contra 7 | Retirada | 63 | 2 / 2 | 2 cargas, 1 choque | — | — |

«Trabas» dice si el combate quedó sin avance o si se trabó la salida. Cada
combate deja además su registro en `target/registros-combate`, como siempre,
para que lo revise.

## 4. Lo que no entra

- **Rescatar.** Se puede sumar después con la misma lista; de robar hay uno,
  el de la evacuación.
- **Resultados esperados.** Que cada combate diga qué debería pasar y la
  pantalla marque si pasó. Se puede sumar después, cuando sepamos qué conviene
  medir.
- **Otras recetas** (ribera, fuerte, campamento). Se suman si hace falta.
- **El descampado** sigue como está: la receta vacía es aparte y no se usa en
  la partida.
- **Correr sin pantalla.** Las partidas automáticas ya existen para eso.

## 5. Dónde toca el código

| Parte | Dónde |
|---|---|
| La lista de combates, la receta vacía y el mundo falso | `desert-tiger-core`, `generacion/`: un módulo nuevo junto a `forzado.rs`, con `Encuentro::de_prueba(combate)` |
| La serie y los resultados | `desert-tiger-app/src/sesion/`: una sesión de combates de prueba que reemplaza a la partida |
| `--combates` y la pantalla final | `desert-tiger-terminal`, `lib.rs` y una vista nueva |

El combate de prueba no usa ni cambia la partida, y no se guarda.

## 6. Riesgos

- **Colocar a mano puede saltarse algo que la IA necesita**, como los espacios o
  los pasos tácticos. Por eso la receta vacía sale del mismo plano que las
  demás recetas y pasa por el mismo análisis, y en el palacio se usa la
  colocación de siempre.
- **Sin alerta en el vacío** (el 2 y el 4), los rivales tienen que vigilar para
  descubrir al grupo: se ponen como vigías fijos mirando hacia el grupo
  (aceptado, 2026-12-23). Sin
  nada que tape la vista los van a ver pronto; justamente eso es lo que se
  mira, cómo se pasa del silencio a la pelea.
- **El mundo falso no tiene relaciones**: nadie es guardia de nadie ni hay jefe
  por relaciones. El combate de prueba marca al jefe de cada bando a mano.
- **En silencio, el palacio necesita su vigilancia** (rondas, puestos). Sale de
  la generación de siempre si los rivales son guardias del responsable; si no
  sale bien con el mundo falso, el 9 queda para después.

---

## Primera versión: mapas dibujados a mano (descartada, 2026-12-23)

Se descartó por la idea del usuario: usar las recetas con datos falsos. Así los
lugares difíciles salen solos y no hay que dibujar mapas. Lo que decía:

### Cómo se escribía un combate

Un archivo `.ron` por combate, en `content/pruebas/combates/`. El mapa se dibuja
con texto, como en los registros:

```ron
(
    nombre: "Carga contra una línea en campo abierto",
    mision: Atacar,            // Atacar, Robar o Rescatar
    alerta: true,              // los dos bandos ya saben del otro
    mapa: r#"
##############################
#............................#
#..AB.....................e..#
#..CD.....................fg.#
#............................#
##############################
"#,
    grupo: [
        (letra: 'A', actor: "principe_perdido"),
        (letra: 'B', actor: "sirviente"),
        (letra: 'C', generico: Guerrero),
        (letra: 'D', generico: Guerrero, golpes: 2),   // caído desde el principio
    ],
    rivales: [
        (letra: 'e', actor: "jefe_bandido_kazir", jefe: true),
        (letra: 'f', actor: "bandido_nazur"),
        (letra: 'g', generico: Guerrero),
    ],
    salida: (x: 0, y: 2),
)
```

- **El mapa:** `#` muro, `.` suelo, `~` agua, `=` puerta o paso. Las letras
  ubican a cada uno. Mayúsculas el grupo, minúsculas los rivales.
- **Quiénes:** un actor del contenido (con su nombre y sus rasgos) o un genérico.
  Se puede poner `golpes` para empezar herido o caído.
- **La misión:** atacar (vencer o matar al jefe), robar (con una `$` para el
  tesoro en el mapa) o rescatar (con el cautivo marcado).
- **Alerta:** si los dos bandos empiezan sabiendo del otro, o si el grupo entra
  en silencio.

### La serie que tenía

| Nombre | Qué mira |
|---|---|
| Carga en campo abierto, 4 contra 4 | Arrime, carrera y choque parejos, sin nada en el medio |
| Carga en campo abierto, 8 contra 8 | Muchos a la vez: la línea, el choque y lo que sigue |
| Carga en campo abierto, 3 contra 7 | Si el bando chico carga o resiste, y que el grande no se amontone sobre uno |
| Paso angosto, 4 contra 4 | Quién ataca adelante en el paso |
| Contracarga en campo abierto | Los dos bandos se lanzan |
| Compañero caído al empezar | Nadie lo levanta en plena pelea; después sí |
| Persecución | Los que huyen y los que persiguen, hasta el final |
| Evacuación sin enemigos cerca | Vuelven por el caído |
| Evacuación con enemigos cerca | Se van, o te preguntan |
| Robo con el tesoro y un caído | Dejan el tesoro afuera y vuelven |
| Rescate con el cautivo caído | Lo cargan y lo sacan |
| Emboscada en silencio | El arrime escondido y la carga desde ahí |

En aquella versión, los combates se leían desde `desert-tiger-app`, junto a la
carga del contenido, y el encuentro se armaba desde el mapa de texto con un
`Encuentro::de_prueba`.
