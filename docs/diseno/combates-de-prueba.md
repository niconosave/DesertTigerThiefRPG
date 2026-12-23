# Combates de prueba

| Campo | Valor |
|---|---|
| Estado | Aceptado por el usuario (2026-12-23), sin código. Se hace en una rama nueva, después de unir `refactor/combate` |
| Plan | Sin plan todavía: sale de este documento cuando se apruebe |

## 1. Qué se busca

Una serie de combates armados a mano que se juegan uno tras otro desde la
terminal, con un parámetro. Al final, una pantalla con lo que pasó en cada uno.

Sirven para mirar una situación concreta sin tener que buscarla en el mundo:

- muchos contra pocos, o pocos contra muchos;
- un compañero caído desde el principio;
- pelear por un paso angosto o en campo abierto;
- una carga contra una línea, una persecución, una evacuación con el tesoro.

## 2. Lo que hay hoy

| Pieza | Dónde | Qué hace | Para esto |
|---|---|---|---|
| Escenario forzado | menú de desarrollo; `generacion/forzado.rs`, `Encuentro::generar_forzado` | Cambia el terreno del próximo ataque. Los participantes siguen saliendo de la misión. | **Queda.** No alcanza: no elige quiénes pelean ni dónde están. |
| Mapas de prueba | `generacion/recetas/prueba.rs`, `MapaPrueba` | Cuatro mapas fijos (recinto, campamento, palacio, dos alturas) para las pruebas del core. | **Queda.** Se pueden usar de base, pero son pocos y están en código. |
| Partidas automáticas | `errores_prueba_jugable` y `capacidad_combate` (pruebas ignoradas de la app) | Juegan muchas semillas sin pantalla y cuentan errores. | **Queda.** Es para medir, no para mirar. |
| Arranque de la terminal | `desert-tiger-terminal/src/lib.rs`, `analizar_argumentos` | Acepta `--content`, `--color-scheme`, `--graphics`, `-B` y `--no-audio`. | **Cambia:** suma `--combates`. |
| Pantalla del encuentro | terminal, `encuentro.rs`; app, `AtaqueActivo` | Muestra un ataque de la partida: pulsos, efectos, decisiones. | **Queda.** Los combates de prueba se ven con esta misma pantalla. |

## 3. La propuesta

### 3.1 Cómo se usa

```
desert-tiger-terminal --combates            # todos, en orden
desert-tiger-terminal --combates carga      # solo los que tengan «carga» en el nombre
```

Arranca directo en el primer combate, sin pasar por el mapa del mundo. Cada
combate se juega con la pantalla de siempre: podés mirarlo, cambiar la
velocidad y responder las decisiones que aparezcan. Al terminar uno, sigue el
siguiente. Al final, la pantalla de resultados; de ahí se sale del programa.

### 3.2 Cómo se escribe un combate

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

Así un combate nuevo es un archivo nuevo: no hace falta tocar código.

### 3.3 La primera serie

Una docena para empezar, uno por situación. Varios son en campo abierto, sin
obstáculos, para ver cómo cargan cuando nada les molesta. Las diferencias de
número se prueban una sola vez: los dos bandos usan la misma IA, así que
probar muchos contra pocos y pocos contra muchos sería lo mismo dos veces.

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

Los mapas los dibujo yo y los ajustamos jugando.

### 3.4 La pantalla de resultados

Una fila por combate:

| Combate | Resultado | Pulsos | Caídos (grupo / rivales) | Cargas y choques | Trabas |
|---|---|---|---|---|---|
| Carga en campo abierto, 4 contra 4 | Victoria | 41 | 1 / 3 | 1 carga, 1 choque | — |
| Evacuación con enemigos cerca | Retirada | 63 | 1 / 0 | — | — |

«Trabas» dice si el combate quedó sin avance o si se trabó la salida. Cada
combate deja además su registro en `target/registros-combate`, como siempre,
para que lo revise.

## 4. Lo que no entra

- **Resultados esperados.** Que cada combate diga qué debería pasar y la
  pantalla marque si pasó. Se puede sumar después, cuando sepamos qué conviene
  medir.
- **Correr sin pantalla.** Las partidas automáticas ya existen para eso.
- **Editar el mapa desde el juego.**

## 5. Dónde toca el código

| Parte | Dónde |
|---|---|
| Leer los combates `.ron` y validar el mapa | `desert-tiger-app`, junto a la carga del contenido |
| Armar el encuentro desde el mapa de texto | `desert-tiger-core`, `generacion/`: un `Encuentro::de_prueba` que arma las casillas, las fichas y la salida |
| La serie y los resultados | `desert-tiger-app/src/sesion/`: una sesión de combates de prueba que reemplaza a la partida |
| `--combates` y la pantalla final | `desert-tiger-terminal`, `lib.rs` y una vista nueva |

El mundo es el del contenido de siempre: los actores salen de ahí. El combate de
prueba no cambia nada de la partida ni se guarda.

## 6. Riesgos

- **El encuentro armado a mano puede saltarse algo de la generación** que la IA
  necesita, como los espacios, la vigilancia o los pasos tácticos. Para no
  repetir eso, el mapa de texto pasa por las mismas funciones que analizan un
  escenario generado.
- **Los mapas chicos no se parecen a los del juego.** La primera serie usa
  mapas de tamaño parecido a los generados (30 a 50 casillas de ancho).
