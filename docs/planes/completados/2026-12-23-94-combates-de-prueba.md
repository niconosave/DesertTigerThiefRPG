# Plan: combates de prueba desde la terminal

| Campo | Valor |
|---|---|
| ID | PLAN-2026-094 |
| Estado | Completado (2026-12-23) |
| Creado | 2026-12-23 |
| Actualizado | 2026-12-23 |

## Resultado buscado

Con `desert-tiger-terminal --combates` se juegan, uno tras otro, unos pocos
combates armados de antemano, con la pantalla de siempre. Al final se ve una
pantalla con lo que pasó en cada uno. Sirven para mirar cómo pelea la IA en
situaciones concretas, sobre todo en un espacio vacío, sin buscarlas en el
mundo.

## Referencias

- Diseño: [combates de prueba](../../diseno/combates-de-prueba.md), segunda
  versión.
- Recetas y plano: [generación de escenarios por
  tipo](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md).
- Combate: [combate en capas](../../tecnica/acciones/16-combate-refactor-en-capas.md),
  4.12 (ajustes del PLAN-2026-093).
- Viene del cierre del
  [PLAN-2026-093](../completados/2026-12-21-93-combate-carga-formacion-y-evacuacion.md).

## Alcance

### Incluido

- Una lista de combates en el core, cada uno con su lugar, cuántos hay de cada
  lado, si empiezan en alerta o en silencio, dónde empiezan y la misión.
- Un mundo falso con genéricos iguales para los dos bandos.
- La receta vacía, con muros y huecos como obstáculos: pasos angostos y una
  escalera grande.
- El palacio generado como siempre, con el mundo falso.
- La sesión de combates de prueba en la app y la pantalla de resultados.
- `--combates` y `--combates <parte del nombre>` en la terminal.
- Los 10 combates de la serie del diseño (sección 3.4).

### No incluido

- Rescatar, y otros robos aparte del de la evacuación.
- Resultados esperados: que cada combate diga qué debería pasar.
- Otras recetas (ribera, fuerte, campamento).
- Correr la serie sin pantalla.
- Tocar el descampado o cualquier receta de la partida.

## Precondiciones

- El diseño está aceptado (2026-12-23).
- `refactor/combate` está unida a `feature/attack-n-rescue-actions`.

## Pasos

Cada etapa se commitea al cerrarla. Al final de la etapa 3 ya se pueden jugar
los combates 1 a 6.

1. [x] **El combate de prueba y el mundo falso** (core, `generacion/`).
   1. [x] El tipo del combate: nombre, lugar, cantidad por bando, alerta o
      silencio, junto o disperso, cerca o lejos, misión. La lista vive en un
      módulo nuevo junto a `forzado.rs`.
   2. [x] El mundo falso: genéricos iguales, el jefe de cada bando marcado a
      mano.
2. [x] **La receta vacía, sin obstáculos** (core, `recetas/`).
   1. [x] Un solo espacio del tamaño que pide el combate, con la salida del
      grupo en un borde. Pasa por el mismo análisis que las demás recetas.
   2. [x] `Encuentro::de_prueba`: arma el encuentro desde el combate. Coloca
      a cada bando junto o disperso, cerca o lejos. En alerta: los dos bandos
      saben del otro. En silencio: los rivales son vigías fijos mirando hacia
      el grupo.
   3. [x] Prueba crítica: cada combate de la lista se arma y juega unos pulsos
      sin error.

   **Hecho (2026-12-23).** El tipo es `CombateDePrueba`, en
   `generacion/de_prueba.rs`, con `combates_de_prueba()` (por ahora del 1 al 6)
   y `encuentro()` en vez de `Encuentro::de_prueba`: el combate arma su propio
   mundo falso (`mundo()`) y el encuentro sale de ese mundo. El grupo y el
   jefe rival son actores sin rasgos; los demás rivales, guardias genéricos,
   todos con ataque y defensa 0. La misión es matar al jefe rival. La receta es
   `Receta::Vacia` (`recetas/vacia.rs`): suelo pleno partido en dos espacios,
   como el descampado, con la salida en el borde oeste. El encuentro pasa por
   el `construir` de siempre y después se ubica a cada bando: el grupo junto,
   con el frente en la columna 4; los rivales juntos 16 columnas más allá, o
   dispersos al azar por su mitad, a 5 casillas o más entre ellos. En alerta,
   `abrir_combate()` (deja de ser solo de pruebas); en silencio, el
   `vigilar_hacia` nuevo de `vigilancia.rs` vuelve vigía fijo a cada rival,
   mirando a la entrada, y el grupo emboscando. «Lejos» queda para los
   combates 7 y 10. Prueba: `cada_combate_se_arma_y_juega`; el core sigue con
   las 3 fallas de siempre.
3. [ ] **La sesión y la terminal.**
   1. [x] La app: una sesión que juega la serie en orden con la pantalla del
      encuentro y guarda, por combate, el resultado, los pulsos, los caídos de
      cada bando, las cargas y los choques, las persecuciones y si se trabó.
      Cada combate deja su registro en `target/registros-combate`.
   2. [x] La terminal: `--combates [filtro]` arranca la serie sin pasar por el
      mapa del mundo; al final, la pantalla de resultados.
   3. [x] Los combates 1 a 6 (el espacio vacío).
   4. [x] Prueba jugable de los combates 1 a 6.

   **3.1 a 3.3 hechas (2026-12-23).** La serie es un modo de la partida:
   `Partida::combates_de_prueba(contenido, config, filtro)`
   (`sesion/serie_prueba.rs`). Cada combate se arma con su mundo falso, que
   reemplaza al de la partida mientras dura la serie; se juega con la vista del
   encuentro de siempre, sin relato (no se publican las fronteras de eventos), y
   al cerrarlo se anota su fila y empieza el siguiente. Las cuentas salen de los
   sucesos de cada pulso: cargas (`Acometida`), choques (`ChoqueDeCarga`),
   persecuciones (`ComportamientoIniciado` de `Perseguir`); trabas: «se trabó»
   si el motor se bloqueó, o los pulsos sin avance si llegaron a 30. Caídos:
   incapacitados o muertos. Al final, la vista nueva
   `VistaSesion::ResultadosCombates`; en la terminal, una ventana con una
   entrada por combate, y Enter o Q salen. `--combates [filtro]` en la
   terminal; el filtro no distingue mayúsculas. Los nombres del grupo y del
   jefe rival son los de los actores del contenido con esos números. Prueba:
   `la_serie_llega_a_los_resultados` (app). Con la semilla 1 y las opciones
   por defecto la serie dio: 1 retirada (46 pulsos), 2 victoria (57),
   3 retirada (296), 4 victoria (82), 5 captura (45), 6 captura (40); ninguna
   traba. Fallas de siempre: app 1, terminal 39.

   **Prueba jugable 3.4, primera vuelta (2026-12-23).** En general anduvo,
   con cosas raras en algunos combates, y se cortó con «no se pudo aplicar el
   lote del Mundo: EstadoGrupoInconsistente». Causa: con el jefe rival muerto,
   los guardias capturaban al grupo en su nombre, y el mundo no acepta un
   cautiverio con un captor muerto. También podía pasar en la partida. Ahora
   `captor_en_el_mundo` solo da actores vivos; sin ninguno, el combate termina
   en derrota y no se registra cautiverio. Encontrado al buscar el corte:
   «8 contra 8, sin alerta» con la semilla 6 no termina nunca. El grupo queda
   en retirada, quieto junto a la salida, con un caído sobre la casilla de
   salida y otros lejos, y el contador de pulsos sin avance no lo detecta.
   Queda para revisar con el usuario.
4. [x] **Los obstáculos** (core, receta vacía).
   1. [x] Muros y huecos en el piso; pasos angostos: una barrera de lado a lado
      con dos o tres pasos.
   2. [x] La escalera grande: dos alturas unidas solo por una escalera en el
      medio.
   3. [x] Los combates 7 y 8, y su prueba jugable.

   **4.1 y 4.2 hechas (2026-12-23).** La receta vacía lleva un `Obstaculo`:
   ninguno, pasos o escalera. Los pasos son un muro de lado a lado (con
   `muro_con_aberturas`) a los tres décimos del ancho, del lado del grupo, con
   tres pasos: dos de dos casillas y uno de una. El muro tapa la vista; el hueco
   en el piso no hizo falta todavía. La escalera: la mitad de los rivales
   tiene la losa en 4 y se sube solo por dos carriles de escalera en el medio,
   macizos por debajo. Dato del motor: la altura solo cambia entre posiciones
   seguidas del recorrido de una conexión, así que el pie y la punta van en el
   recorrido. El combate 7 es 3 contra 7 en 48 × 32, con los rivales a 38
   columnas; el 8, 4 contra 4 en 40 × 24, cada bando a unas ocho casillas de
   su punta de la escalera. Con las semillas 1 a 3, el 7 dio captura, retirada
   y captura; el 8, victoria, victoria y retirada (con hasta 10
   persecuciones). Ninguna traba. Las fallas siguen en los números de siempre.

   **Prueba jugable 4.3 (2026-12-23).** Lo que vio el usuario, para arreglar
   más adelante (no en este plan):
   - En los pasos angostos, los rivales no atacaron.
   - En la escalera, los rivales se quedaron arriba y no bajaron, así que no
     se peleó en la escalera.
   - En un combate el grupo armó una buena línea para cargar, pero la carga se
     arruinó a mitad de camino; quizá se quedaron sin distancia.
   Sigue además la traba de la evacuación de la 3.4 (8 contra 8, sin alerta,
   semilla 6). El usuario valoró la serie: en estos casos se ve mucho mejor
   cómo se dan los combates.
5. [x] **El palacio** (combate 9): el palacio de siempre con el mundo falso,
   sin alerta. Si la vigilancia no sale bien con el mundo falso, el combate
   queda para después y se anota por qué.

   **Hecha (2026-12-23).** El combate 9 usa el escenario de siempre
   «Palacio, barrio viejo, sin agua» sobre el mundo falso, por el mismo
   `generar_forzado` del menú de desarrollo: los defensores y la vigilancia
   salen como en la partida y no se reubica a nadie. La vigilancia anduvo con
   el mundo falso: el grupo entra emboscando y hay guardias sin enterarse. Con
   el jefe falso, sin relaciones, «los suyos» son 3: el jefe y dos guardias.
   Con las semillas 1 a 3: victoria (253 pulsos), victoria (149) y retirada
   (203); ninguna traba.

6. [x] **La evacuación** (combate 10): un robo en el vacío, con uno del grupo
   caído junto al tesoro y los enemigos lejos.

   **Hecha (2026-12-23).** El combate 10 roba el tesoro en vez de matar al
   jefe. El mundo falso suma el tesoro, guardado en el lugar; el jefe va como
   un defensor más. El tesoro queda 16 casillas adelante del grupo, con el
   último del grupo incapacitado al lado, y los rivales a 38 columnas. Con
   las semillas 1 a 5, el grupo toma el tesoro, carga al caído y salen todos
   en 41 o 42 pulsos: victoria, sin pelea. Los rivales no llegan nunca,
   tampoco con el tesoro a 8 casillas (25 pulsos). Parece lo mismo que se vio
   en los pasos angostos (4.3): los defensores se quedan defendiendo y no
   salen a buscar al grupo. Así, «de cerca» no se prueba en este combate.
   Queda para después, con lo de la 4.3.
7. [x] **Cierre:** el diseño pasa a «hecho», se documenta `--combates` donde
   corresponda (contrato o componente de la terminal) y prueba jugable de la
   serie completa.

## Verificación

- [x] `desert-tiger-terminal --combates` juega los 10 combates en orden y
      termina en la pantalla de resultados.
- [x] `desert-tiger-terminal --combates vacío` juega solo los que tienen
      «vacío» en el nombre.
- [x] La prueba de la etapa 2.3 pasa para todos los combates de la lista.
- [x] Las pruebas de siempre fallan en los mismos números que antes del plan
      (core 3, app 1, terminal 39), y el banco no cambia: la receta vacía no se
      usa en la partida.
- [x] Se cumplieron los controles y la definición de terminado de
      `docs/metodologia-desarrollo.md`.

## Riesgos y decisiones operativas

- **La colocación a mano puede saltarse algo que la IA necesita** (espacios,
  pasos tácticos): la receta vacía sale del mismo plano y pasa por el mismo
  análisis que las demás.
- **El palacio en silencio depende de la vigilancia**, que hoy sale de que los
  rivales sean guardias del responsable. Mitigación: el mundo falso los marca
  así; si no alcanza, el combate 9 queda para después (etapa 5).
- **Sin alerta en el vacío los van a ver enseguida.** Es lo esperado: lo que
  se mira es el paso del silencio a la pelea.
- **Una sesión que no es la partida** puede necesitar cosas de la partida (la
  hora del ataque, el ordinal, el registro). Se toman de la partida solo las
  que pida la pantalla del encuentro.

Esta sección no puede crear reglas de juego ni decisiones técnicas. Si durante
la ejecución aparece una, se actualiza y aprueba primero su documento canónico;
el plan solo registra el enlace y el efecto sobre el trabajo.

## Resultado de la implementación

- Fecha de finalización: 2026-12-23
- Resultado: `desert-tiger-terminal --combates [filtro]` juega los diez
  combates del diseño en orden, con la pantalla del encuentro de siempre, y
  termina en la ventana de resultados. En el core quedan la receta vacía (con
  pasos angostos y escalera opcionales), el mundo falso de iguales y
  `CombateDePrueba`; en la app, la serie como modo de la partida.
- Verificaciones ejecutadas: `cada_combate_se_arma_y_juega` (core) y
  `la_serie_llega_a_los_resultados` (app). Las pruebas de siempre fallan en los
  mismos números (core 3, app 1, terminal 39). La receta vacía no se usa en la
  partida, así que el banco no cambia y no se corrió. Prueba jugable final del
  usuario: la serie salió bien. En los combates de grupos grandes se
  encontraron, cargaron y hubo contracargas.
- Desviaciones respecto del plan: `Encuentro::de_prueba` quedó como
  `CombateDePrueba::encuentro`, con el mundo falso armado por el propio
  combate. El palacio (9) usa el escenario forzado de siempre; con el mundo
  falso, «los suyos» son 3. Arreglo hallado en el camino: un muerto ya no toma
  prisioneros (`captor_en_el_mundo`), lo que cortaba la sesión y podía pasar en
  la partida.
- Trabajo posterior, sin plan todavía:
  - Los defensores no salen a buscar al grupo: no atacan por los pasos
    angostos (7), no bajan la escalera (8) y no llegan a la evacuación (10),
    así que «de cerca» no se prueba ahí.
  - Una carga con buena línea que se arruinó a mitad de camino.
  - La traba de la evacuación en «8 contra 8, sin alerta», semilla 6: el
    grupo queda quieto junto a la salida, con un caído sobre ella, y el
    contador de pulsos sin avance no la detecta.
