# Documentación del proyecto

Este directorio reúne la documentación de producto, arquitectura y ejecución del
proyecto. La fuente principal de intención es el [diseño general](./diseno-general.md).

## Estructura

| Ruta | Propósito |
|---|---|
| [`diseno-general.md`](./diseno-general.md) | Define qué juego se quiere construir, sus conceptos y sus restricciones. |
| [`piezas-del-juego.md`](./piezas-del-juego.md) | **Leer antes de diseñar o programar una mecánica.** Resumen corto de las piezas del juego (elementos, acciones, procesos, simulaciones, eventos), las reglas que las unen y los atajos que hay que reemplazar. |
| [`diseno/eventos-en-el-mundo.md`](./diseno/eventos-en-el-mundo.md) | En curso (2026-12-31), hechos los momentos de los eventos y el evento en el mundo: el evento en el mundo como elemento (la guerra, un asedio), los motivos de los NPC y el sitio de Nuris visto por cinco personajes. |
| [`diseno/acampar.md`](./diseno/acampar.md) | Diseño revisado de Acampar: fichas, características, relaciones y navegación. |
| [`diseno/ficha-por-categorias.md`](./diseno/ficha-por-categorias.md) | Diseño propuesto: la ficha del campamento como carpetas temáticas desplegables, con estética por categoría. |
| [`diseno/encuentros-y-atacar.md`](./diseno/encuentros-y-atacar.md) | Mecánicas implementadas de encuentros, Atacar, Rescatar y recuperación de tesoros; historial y ampliaciones. |
| [`diseno/encuentros-espacio-planes-y-sistemas.md`](./diseno/encuentros-espacio-planes-y-sistemas.md) | Nuevo diseño de mecánicas: volumen, corte visual, elementos, contexto, planes y cierre causal; alcance inicial y sistemas futuros. |
| [`tecnica/acciones/10-encuentros-y-atacar.md`](./tecnica/acciones/10-encuentros-y-atacar.md) | Diseño técnico del subsistema de encuentros y Atacar, con contratos de integración y reglas mecánicas pendientes. |
| [`tecnica/acciones/12-base-espacial-y-planes-encuentros.md`](./tecnica/acciones/12-base-espacial-y-planes-encuentros.md) | Base implementada de encuentros: espacio 3D, planes, eventos adaptados y corte; revisión jugable pendiente. |
| [`diseno/combate-comportamientos-peligro-y-temple.md`](./diseno/combate-comportamientos-peligro-y-temple.md) | Diseño propuesto: comportamientos como unidad de decisión; combate con mapa de peligro, notas tácticas, temple y encuadres. |
| [`tecnica/acciones/13-combate-comportamientos-peligro-y-temple.md`](./tecnica/acciones/13-combate-comportamientos-peligro-y-temple.md) | Contrato técnico propuesto: nuevo modelo de comportamientos y combate en el campamento. |
| [`planes/pendientes/2026-12-05-58-combate-comportamientos-peligro-y-temple.md`](./planes/pendientes/2026-12-05-58-combate-comportamientos-peligro-y-temple.md) | Bloques y verificación de los comportamientos y el combate. |
| [`planes/base-espacial-y-planes-encuentros.md`](./planes/base-espacial-y-planes-encuentros.md) | Bloques 052 a 057 de sustitución directa y revisión jugable integrada. |
| [`diseno/encuentros-generacion-de-escenarios.md`](./diseno/encuentros-generacion-de-escenarios.md) | Diseño acordado: escenarios por tipo deducidos del mundo, semilla por lugar, vigilancia sacada del terreno y participantes por relaciones. |
| [`tecnica/acciones/15-generacion-de-escenarios-por-tipo.md`](./tecnica/acciones/15-generacion-de-escenarios-por-tipo.md) | Contrato técnico aprobado de la generación por tipo. |
| [`planes/generacion-de-escenarios.md`](./planes/generacion-de-escenarios.md) | Hoja de ruta en seis etapas de la generación por tipo. |
| [`diseno/combate-carga-y-formacion.md`](./diseno/combate-carga-y-formacion.md) | Diseño propuesto: el bono por compañeros al lado, una sola forma de elegir casilla y la carga como carrera y choque. |
| [`diseno/encuentros-evacuacion.md`](./diseno/encuentros-evacuacion.md) | Diseño propuesto: quién lleva a quién al salir, y cuándo volver por un compañero si los persiguen. |
| [`diseno/combate-refactor-en-capas.md`](./diseno/combate-refactor-en-capas.md) | Diseño propuesto: el motor de encuentros en seis capas (mundo, reglas, contexto, mentes, pizarra y dirección) para que el combate sea rápido y pueda crecer. |
| [`diseno/preparacion-antes-del-combate.md`](./diseno/preparacion-antes-del-combate.md) | ~~En discusión~~ Diseño completo (2026-12-28): la viñeta antes del combate donde el grupo espía, discute, elige el equipo y el jugador arma el plan. |
| [`tecnica/acciones/21-preparacion-antes-del-combate.md`](./tecnica/acciones/21-preparacion-antes-del-combate.md) | Contrato técnico, implementado, de la preparación antes del combate: el espía, lo que sabe el grupo, las opciones, el equipo y la pantalla. |
| [`planes/completados/2026-12-28-103-preparacion-antes-del-combate.md`](./planes/completados/2026-12-28-103-preparacion-antes-del-combate.md) | Etapas de la preparación antes del combate (PLAN-2026-103). |
| [`diseno/equipo-sobre-el-retrato.md`](./diseno/equipo-sobre-el-retrato.md) | Implementado (2026-12-29): el equipo puesto sobre el busto del retrato; el mapa del cuerpo que marca el usuario, la armadura, el casco, el escudo y la lanza. |
| [`tecnica/acciones/22-equipo-sobre-el-retrato.md`](./tecnica/acciones/22-equipo-sobre-el-retrato.md) | Contrato técnico, implementado, del equipo sobre el retrato: píxeles de medio carácter, partes de cada pieza, materiales y montaje. |
| [`planes/completados/2026-12-29-105-equipo-sobre-el-retrato.md`](./planes/completados/2026-12-29-105-equipo-sobre-el-retrato.md) | Etapas del equipo sobre el retrato (PLAN-2026-105). |
| [`diseno/armas-a-distancia.md`](./diseno/armas-a-distancia.md) | Aprobado (2026-12-29), sin código: jabalinas, arcos y cuchillos arrojadizos, en tres etapas: tirar, la IA que tira y la IA frente a quien tira. |
| [`tecnica/acciones/23-armas-a-distancia.md`](./tecnica/acciones/23-armas-a-distancia.md) | Contrato técnico, propuesto, de las armas a distancia: la cuenta, la regla y la resolución del tiro, la IA, lo que se ve y el retrato. |
| [`diseno/del-simulador-al-juego.md`](./diseno/del-simulador-al-juego.md) | En discusión (2026-12-30), sin código: qué falta para que sea un juego, con el ejemplo de César y Pompeyo; inventario, placeholders y un primer camino por la guerra de los dos puertos. |
| [`diseno/eventos-para-un-mundo-que-anda-solo.md`](./diseno/eventos-para-un-mundo-que-anda-solo.md) | Etapas aprobadas (2026-12-30), sin código: reglas de los eventos, escenas en bloque (asedios, diálogos), un formato legible para diseñadores, doble función (jugador o NPC), la guerra por fechas fijas, fin y crónica. |
| [`diseno/fichas-que-valen.md`](./diseno/fichas-que-valen.md) | Implementado (2026-12-30): etapa 1 de los eventos; grupos para todos, el prisionero retenido de verdad y efectos para cambiar objetos, lugares y relaciones. |
| [`diseno/formato-de-los-eventos.md`](./diseno/formato-de-los-eventos.md) | Aprobado (2026-12-30), en curso: etapa 2 de los eventos; un formato de texto que se lee como un cuento, con escenas, opciones, dado en palabras, NPC que eligen y el bloque del cautiverio como muestra. |
| [`guia-para-escribir-eventos.md`](./guia-para-escribir-eventos.md) | Guía para diseñadores y mods, sin código: todas las frases que se pueden usar en un archivo `.evento`. |
| [`tecnica/acciones/16-combate-refactor-en-capas.md`](./tecnica/acciones/16-combate-refactor-en-capas.md) | Contrato técnico propuesto del refactor en capas: índice por casilla, perspectivas sin copias, pizarra del pulso, fases y contexto táctico. |
| [`metodologia-desarrollo.md`](./metodologia-desarrollo.md) | Define cómo se diseñan, implementan y verifican los incrementos. |
| [`contenido/`](./contenido/) | Contiene briefs creativos del mundo sin duplicar los datos RON concretos. |
| [`tecnica/`](./tecnica/) | Contiene la arquitectura general y los diseños técnicos específicos. |
| [`pendientes/`](./pendientes/) | Lo anotado para después, en dos listas: deuda técnica y mejoras futuras. |
| [`planes/pendientes/`](./planes/pendientes/) | Contiene planes de implementación todavía no terminados. |
| [`planes/completados/`](./planes/completados/) | Conserva los planes ya implementados y su resultado real. |
| [`planes/PLANTILLA.md`](./planes/PLANTILLA.md) | Punto de partida obligatorio para un nuevo plan. |

## Relación entre documentos

1. El diseño general enumera los elementos fundamentales del juego y sus
   relaciones conceptuales.
2. Los briefs de contenido particularizan la intención narrativa y visual de un
   conjunto de datos sin definir su serialización.
3. El diseño técnico general define la organización global del desarrollo y los
   documentos técnicos específicos diseñan cada parte del código y de los datos.
4. Cada plan pendiente convierte una parte de esa documentación técnica y del
   brief aplicable en pasos verificables y enlaza las secciones en las que se
   apoya. El plan no sustituye ni repite el diseño técnico o creativo.
5. Cuando la implementación y sus verificaciones terminan, el mismo archivo se
   completa con el resultado y se mueve a `planes/completados/`.

La [metodología de desarrollo](./metodologia-desarrollo.md) gobierna este flujo,
los estándares de implementación, las pruebas y la definición de terminado.

El [sistema de eventos narrativos](./tecnica/componentes/23-eventos-narrativos.md)
está implementado. Su versión inicial acota puntos, efectos y
sustituciones; las extensiones previstas se distinguen del funcionamiento actual.
La [demo aislada](../content/demos/eventos/README.md) permite probar decisiones,
interrupción, encadenamiento y sustitución sin cambiar el contenido base.

El [modelo común de eventos](./tecnica/componentes/24-agenda-eventos-mundo.md)
está diseñado y pendiente de implementación: autoría en Actores o archivos
externos, `this`, integración de las políticas existentes, fechas y observación
local o remota. Las ideas de historia y sus
[referencias míticas](./contenido/borradores/drama-y-mitos.md) se conservan en un
borrador separado, sin fijarlas todavía como contenido canónico.

## Herramientas de desarrollo

Desde el mapa o la selección de destino, `D` abre el menú de desarrollo.
Usá `↑/↓` para elegir una opción y `Enter` o `Espacio` para alternarla.
`C` alterna directamente las conexiones, `I` el inspector de coordenadas,
`M` la vista del mapa completo y `G` el grupo invulnerable.
`Esc` o `D` cierran el menú. Las cuatro opciones comienzan apagadas.

- **Mostrar mapa completo:** muestra el terreno actual y sus rótulos sin niebla.
  No cambia la exploración, los conocimientos ni los destinos disponibles; al
  desactivarlo vuelve la visibilidad real y la memoria anterior. No cambia el zoom.
- **Mostrar conexiones de lugares:** une los centros con puntos que recorren el
  arcoíris cada 250 ms, marca los centros con `O` y excluye las relaciones Abarca.
- **Grupo invulnerable en los encuentros:** los golpes no hieren a los
  integrantes del grupo. Un acierto contra ellos solo los hace ceder, también
  cuando están acorralados; a los rivales se los sigue hiriendo. Sirve para
  probar escenarios difíciles sin perder cada pelea. Vale para el encuentro en
  curso y los siguientes, y no se guarda con la partida. El menú se abre desde
  el mapa, así que conviene activarla antes de atacar.
- **Inspeccionar coordenadas:** al pasar el mouse sobre el mapa, resalta el tile
  y muestra `Mapa: X=…, Y=…` en la barra contextual. Son las coordenadas de los
  RON: comienzan en cero, X aumenta hacia la derecha e Y hacia abajo.
  Un clic izquierdo fija el punto; otro elige uno nuevo. El clic derecho libera
  la coordenada y vuelve al seguimiento del mouse.

El inspector respeta la cámara y excluye márgenes, barras, retratos, ventanas y
lista de destinos. La captura del mouse se activa únicamente con el inspector
encendido y el mapa disponible; se suspende al viajar, acampar o confirmar la
salida. Se restaura al regresar al mapa. Durante las viñetas, `D` sigue mostrando
detalles. Estos ajustes no se guardan entre ejecuciones.

### Combates de prueba

Para mirar cómo pelea la IA sin buscar la situación en la partida:

```sh
cargo run --release --bin desert-tiger-terminal -- --combates          # los diez, en orden
cargo run --release --bin desert-tiger-terminal -- --combates escalera # solo los que digan «escalera»
```

Arranca directo en el primer combate, sin pasar por el mapa. Cada combate se
juega con la pantalla del encuentro de siempre; al cerrarlo sigue el siguiente.
Al final, una ventana con lo que pasó en cada uno: resultado, pulsos, caídos de
cada lado, cargas, choques, persecuciones y trabas. `Enter` o `Q` salen. Cada
combate deja su registro en `target/registros-combate`. Los combates no tocan la
partida ni se guardan. El filtro no distingue mayúsculas; si no coincide con
ninguno, el programa avisa y no arranca. El
[diseño](./diseno/combates-de-prueba.md) cuenta qué mira cada combate.

## Símbolos de lugares

En el RON de un Lugar podés añadir, por ejemplo:

```ron
simbolo: "⌂",
```

Se dibuja en el centro del Lugar con el mismo color que su nombre. Debe ser un
único carácter visible de una columna. Omitir el campo o usar `simbolo: ""`
no agrega ningún símbolo. El `@` del grupo y las `O` de desarrollo conservan
prioridad. Se carga al iniciar la partida, junto con los demás datos del Lugar.

## Exploración del mapa

El grupo ve hasta 32 tiles, con obstáculos según el relieve. Lo que nunca vio
queda vacío; el terreno observado anteriormente queda en gris y sin animación
cuando sale de su vista. La memoria se conserva durante la partida. Elegir un
destino o mover la cámara no descubre terreno.

Las alturas se editan en el bloque `alturas` de
[`mapa_inicial.ron`](../content/base/maps/mapa_inicial.ron), con caracteres y su
propia leyenda. Tiene las mismas 192 × 64 posiciones que la matriz de terreno.
En el bloque `vision` podés ajustar `radio` y `altura_observador`; los cambios
se cargan al iniciar una nueva partida. El [contrato de visibilidad](./tecnica/componentes/22-alturas-visibilidad-memoria.md)
describe el formato y las reglas del recuerdo.

## Descripciones y arte de lugares

Los archivos `content/base/places/*.ron` admiten una descripción opcional:

```ron
descripcion: "Ante vos se alza una pared de roca rojiza. Su borde corta el cielo muy por encima del camino.",
```

Escribila en segunda persona, con una o dos oraciones sobre lo que ve el jugador.
Se presenta antes del relato del desplazamiento para situarte en el paisaje
del lugar de partida, y en la viñeta final para describir el destino alcanzado.
También se conserva en el detalle. No se lleva registro de lugares ya descritos.
Omitir el campo conserva el relato actual. Los cambios se cargan al iniciar
una nueva partida.

También se admite `arte: Some((paleta: {...}, base: (...)))`, con la misma
estructura de dibujo y estilos usada por la base de los retratos. Se dibuja
centrado y apoyado encima de las barras, sobre el mapa y detrás de los actores
y las ventanas. Los espacios dejan ver el mapa. El [formato completo y un ejemplo](./tecnica/componentes/03-contenido.md#descripción-e-ilustración-de-lugar--2026-11-02)
explican cómo escribirlo. Ambos campos son independientes y opcionales.
Durante un desplazamiento muestra el paisaje del lugar de partida que relata
la escena; al llegar, el del destino. El inspector de coordenadas y las
conexiones de desarrollo ocultan esta capa mientras están activos.

## Elegir los colores al jugar

El modo predeterminado conserva la paleta de la terminal. Si puede consultarla,
la fogata utiliza esos tonos como base de su luz; los colores que no puede
consultar conservan su apariencia nativa.

```sh
cargo run --release --bin desert-tiger-terminal
```

Para usar la paleta RGB fija del juego, incluida la iluminación:

```sh
cargo run --release --bin desert-tiger-terminal -- --color-scheme fixed
```

También se admite `--color-scheme terminal` explícito. Estas opciones pueden
combinarse con `--content RUTA`. El negro puro y los otros RGB explícitos se
conservan en ambos modos. El [contrato 16](./tecnica/componentes/16-paleta-terminal.md)
define el comportamiento y la compatibilidad.

El fondo general usa por defecto el de tu terminal. Para forzar únicamente
negro puro, conservando los colores nativos:

```sh
cargo run --release --bin desert-tiger-terminal -- -B
```

`-B` se puede combinar con las otras opciones. Los fondos coloreados del mapa
y la interfaz, y los fondos explícitos de los retratos, se conservan.

## Gráficos alternativos

Para cargar tus dibujos con caracteres de una fuente propia:

```sh
cargo run --release --bin desert-tiger-terminal -- --graphics custom-font
```

`--graphics ascii` selecciona la carpeta de dibujos ASCII y `--graphics default`
usa los habituales. Omitir la opción equivale a `default`. Cada gráfico sin
alternativa conserva su versión habitual; las carpetas están preparadas para
que puedas ir agregando archivos. El juego supone que configuraste la fuente
en tu terminal.

La [guía de gráficos alternativos](../assets/terminal/alternativos/README.md)
explica dónde poner retratos, tiles y escenas, e incluye un ejemplo de RON.
El modo ASCII valida los dibujos alternativos, pero no convierte el resto de
la interfaz ni el respaldo Unicode.

## Música del campamento

La melodía de prueba “Hilo del camino” y las instrucciones para generar su
previsualización están en [música](../assets/audio/musica/README.md).
Usa cuerdas pulsadas sintetizadas con FunDSP y notas editables en RON. Al
acampar, un integrante vivo con `musico` puede tocar la versión grave aceptada;
el sirviente inicial tiene esa característica. Aparecen notas animadas junto a
su retrato mientras toca.

Solo interpreta un músico a la vez. Mientras suena, todos los integrantes con
la expresión `music` la muestran, también quienes escuchan, y recuperan sus
caras anteriores al terminar. El grupo inicial incluye esa variante. Las
notas animadas salen únicamente del intérprete. La banda queda aplazada.

El repertorio incluye la versión grave de “Hilo del camino” y la nueva
“Recuerdo del hogar”, de alrededor de un minuto. Se alternan para evitar que
suene siempre la misma; la lista `partituras` en `campamento.ron` permite
añadir otras piezas. El primer archivo de la lista suena primero.

La primera pieza espera entre 60 y 120 segundos. Entre interpretaciones hay
pausas de 20–180 segundos. El volumen y esos intervalos se editan en
[`campamento.ron`](../assets/audio/musica/campamento.ron) y se cargan al reiniciar.
Cambiar de ficha no reinicia la música. `--no-audio` también deshabilita sus
notas animadas. El [contrato 20](./tecnica/componentes/20-musica-campamento.md)
define su integración con los retratos y el resto del audio.

Las canciones se sintetizan en segundo plano después de mostrar el juego.
Si acampás antes de que estén listas, la fogata y los ambientes suenan normalmente;
la espera inicial de música comienza cuando termina la preparación.

## Sonido de la fogata

El juego también genera viento suave y un ave lejana ocasional. En lugares
fluviales o conectados a ellos se escucha corriente; en costas y mares, oleaje;
en bosques, dos cantos de aves distintos. Los sonidos siguen el lugar confirmado
del grupo durante Viajar y continúan al acampar, junto con la fogata.

Los volúmenes se ajustan en
[`assets/audio/ambientes.ron`](../assets/audio/ambientes.ron) y se cargan al
reiniciar. `volumen` controla el conjunto ambiental; los demás campos controlan
cada sonido. El [contrato 19](./tecnica/componentes/19-paisajes-sonoros.md) define
las condiciones y el formato. `--no-audio` silencia todos los efectos.

En ese mismo archivo, `tipo_rio: Riachuelo` prueba agua entre piedras, con
pequeños chapoteos y borboteos. `tipo_rio: Corriente` recupera el río original.
Si se omite el campo se utiliza `Corriente`. Hay que reiniciar para cambiarlo.

El sonido está habilitado por defecto y se escucha al acampar. Para desactivarlo:

```sh
cargo run --release --bin desert-tiger-terminal -- --no-audio
```

Se combina con `--content`, `--color-scheme` y `-B`. Si no hay una salida de
audio compatible, el juego muestra un aviso y continúa en silencio.

El volumen y la densidad del crepitar se editan en
[`assets/audio/fogata.ron`](../assets/audio/fogata.ron); los cambios se cargan al
reiniciar. El [contrato del sonido](./tecnica/componentes/18-crepitar-fogata.md#2-recurso-editable)
explica los campos y sus límites.

También se puede compilar sin FunDSP, CPAL ni sus requisitos de sistema:

```sh
cargo run --release --no-default-features --bin desert-tiger-terminal
```

En Linux, compilar con audio requiere los archivos de desarrollo de ALSA y
`pkg-config`. El juego sintetiza el sonido; no requiere grabaciones ni un
sintetizador MIDI instalado.

## Comparar caminos al viajar

Los vecinos directos omiten la deliberación. En viajes más largos aparece una
viñeta que narra la deliberación. Al terminar de leerla con Enter, las opciones
se recorren con `←/→` en las barras inferiores, sobre el mapa completo. `Enter`
adopta la opción, `D` consulta detalles y `Esc` enfoca cancelar. Los puntos muestran el
recorrido considerado; improvisar mantiene el camino oculto. `Shift + flechas`
desplaza la cámara y `Home` recupera el encuadre.

El [contrato de planificación](./tecnica/acciones/08-planificacion-rutas.md)
define los perfiles, tiempos y límites.

Los lugares pueden conservar su nombre en las listas sin rotularse sobre el mapa:
`coordenadas_rotulo: []` omite el rótulo. Si la lista no está vacía, debe tener
una coordenada por carácter. Los caminos y puentes nuevos usan esta opción;
su trazado visual se edita con `:` en `mapa_inicial.ron`, y sus conexiones de
viaje se declaran en los RON de los lugares.

Las ciudades pueden declarar comercio con `(tipo: Vende, destino:
Lugar("otra_ciudad"), mercancia: "cerveza")`, o `Compra` desde el comprador.
La lectura inversa se genera automáticamente; no se declara dos veces el mismo
vínculo. `mercancia` es obligatoria en esas dos formas y no se admite en las demás
relaciones. Las cuatro ciudades exteriores usan `fuera_del_mapa: true`, sin
coordenadas; se consultan desde las relaciones de las fichas en el campamento.
Los contratos están en [Relaciones](./tecnica/componentes/10-relaciones.md#14-comercio-dirigido-con-mercancía)
y [Contenido](./tecnica/componentes/03-contenido.md#lugares-fuera-del-mapa).

El tráfico decorativo del mapa usa las apariencias `barcoDecorativo` y
`caravanaDecorativa` de `assets/terminal/tiles.ron`. Sus variantes están en
`assets/terminal/alternativos/ascii/tiles.ron` y
`assets/terminal/alternativos/fuente/tiles.ron`. Se pueden cambiar el glifo y el
estilo con el mismo formato que los tiles; no se añaden a la leyenda del terreno.
La caravana usa `🬌` por animal y `h` en modo ASCII.

Los barcos navegan sobre mar; las caravanas siguen los tiles de camino entre
poblados. Se ven hasta tres caravanas de tres animales, avanzando cada 1,5
segundos del reloj visual. Ambos efectos aparecen por encima de los nombres y
solo en terreno actualmente visible. No representan actores reales ni modifican
el comercio, las conexiones o los tiempos de Viajar.
