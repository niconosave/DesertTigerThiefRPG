# Ficha por categorías: carpetas temáticas en el campamento

| Campo | Valor |
|---|---|
| Estado | Propuesto (2026-12-27) |
| Contexto | [Acampar](./acampar.md) §3–4: hoy la ficha es una lista plana |
| Alcance | Solo presentación en la terminal: sin cambios en el core ni en los datos, salvo una entrada de catálogo que falta (§3) |

## 1. El problema

La ficha de un elemento mezcla en una sola lista plana sus características y
todas sus relaciones, en orden de creación. Un actor puede conocer muchos
lugares (`Conoce` tiene 23 declaraciones en el contenido base) y un lugar
puede tener decenas de relaciones geográficas (`Conectado` 94, `Abarca` 63
en total): la lista se vuelve interminable y sin estructura, aunque toda la
información ya viene tipada.

## 2. La forma: carpetas temáticas en dos niveles, decididos por rama

La ficha se muestra como un árbol de carpetas:

```text
[-] ♥ Salud (2)
    [C] Herido
    [C] Cansado
[+] Personas conocidas · Lugares (12)
[-] Familia (2)
    [R] Padre: ...
    [R] Hermano/a de: ...
```

Reglas generales:

- **Nivel 1: temas.** Cada categoría temática es una carpeta con su nombre y
  su conteo. Las categorías vacías no se muestran.
- **Nivel 2: solo donde esta misma decisión lo indica** (§4 y §5, rama por
  rama). No hay una regla uniforme de anidamiento: algunas ramas se cortan
  por destino, otras no, según su volumen y su semántica reales.
- `Enter` sobre un encabezado plegado lo despliega **en el lugar**, sin
  cambiar de ficha ni perder el contexto. Al desplegarse, el encabezado
  **desaparece de la lista** y quedan sus ítems, tabulados un nivel a la
  derecha de donde estaba la categoría; para volver a plegarla está
  `Retroceso` (abajo). `Enter` sobre una relación sigue el salto actual a su
  referencia.
- `↑/↓` recorre solo filas visibles. El pie de la lista cuenta filas visibles.
- Adentro de cada carpeta, orden alfabético por la etiqueta visible (los
  prefijos iguales quedan juntos solos).
- Por defecto, una categoría con **4 o más ítems arranca plegada** y con
  menos, desplegada (`Salud` es la excepción: siempre desplegada). Si el
  jugador despliega o pliega alguna categoría **para un elemento** (personaje,
  lugar, lo que sea), eso se recuerda **para ese elemento solamente** —no para
  los demás— mientras dura la visita al campamento. Al abandonar el
  campamento, `EstadoCampamento` se descarta y la memoria se pierde: la
  próxima visita vuelve a los valores por defecto.

**Colapsar sin volver al título (retroceso).** `Retroceso` colapsa la
categoría que contiene al ítem enfocado, sin necesidad de navegar hasta el
encabezado: el foco queda en ese encabezado ya colapsado. Funciona de adentro
hacia afuera en las ramas con nivel 2: con el foco en un ítem de una
subcategoría, el primer retroceso colapsa la subcategoría; con el foco ya en
su encabezado colapsado, un segundo retroceso colapsa la categoría padre y el
foco sube a su encabezado. Si el foco está en un encabezado desplegado,
retroceso lo colapsa (a diferencia de `Enter`, nunca despliega). En el nivel
raíz y en el modo salir, retroceso no hace nada. `Enter` sigue alternando
desplegar/colapsar desde cualquier encabezado, como estaba definido.

Orden de las categorías en la ficha: `Salud`, los rasgos del elemento
(`Naturaleza`, `Personalidad`, `Capacidades`, o en su lugar
`Terreno y ambiente`, `Asentamiento`, `Obras y paso`, `Valor`), después las
categorías de relaciones en el orden de §4, y al final `Otras`.

## 3. Categorías de características

Las claves son vocabulario abierto (strings validados, sin enum), así que la
asignación clave → categoría vive en un único lugar de la presentación y
toda clave no listada cae en `Otras características` (nunca desaparece).

### Salud — siempre visible, fondo rojo, glifo ♥

`herido`*, `incapacitado`, `muerto`, `cansado`, `esguince`.

\* `herido` se asigna por código al cerrar encuentros pero **no existe en
`content/base/caracteristicas.ron`**: hoy se muestra con nombre = clave y
«Sin descripción disponible». Esta propuesta incluye agregarla al catálogo
 («Herido»: «Sufre un golpe; un día completo de campada lo deja sano»).

### Naturaleza — identidad permanente

`hombreTigre`, `ogro`.

### Personalidad

`orgulloso`, `calculador`, `severo`, `astuto`, `riguroso`.

### Capacidades — con nivel 2

Es la rama que más crece (un explorador llega a 6), así que se subdivide:

- **Saberes y oficios:** `administrador`, `expedicionario`, `herbalista`,
  `vagabundo`, `jinete`, `navegante`, `guerrero`, `disciplinado`,
  `estratega`, `adivino`, `carpintero`, `pescador`, `cazador`, `rastreador`,
  `superviviente`, `guia`, `camellero`, `conoceDesiertos`, `montaraz`,
  `musico`, `aduanero`, `estibador`.
- **Cuerpo:** `fuerte`, `agil`.
- **Disposición:** `conCamellos`.

### ~~Condición~~

Quitada el 2026-12-30: «prisionero» y «esclavo» son solo relaciones
([fichas que valen](./fichas-que-valen.md), §3.2).

~~`prisionero`, `esclavo`. (Son condición jurídica, no salud: el rescate se
decide por la relación `PrisioneroDe`, no por esta etiqueta.)~~

### Terreno y ambiente — solo lugares, con nivel 2

`Terreno y ambiente` tiene 27 claves en el catálogo y es la única rama de
lugares que supera con facilidad las 4 filas; por eso se subdivide:

- **Relieve:** `montanoso`, `elevado`, `empinado`, `rocoso`, `arenoso`,
  `arido`, `desierto`, `abierto`, `estrecho`, `pantanoso`, `sombreado`,
  `resguardado`, `viento`.
- **Agua:** `acuatico`, `fluvial`, `costero`, `maritimo`, `marAbierto`,
  `insular`, `aguaDulce`, `aguaSalada`, `aguaSalobre`, `aguasSomeras`,
  `corrienteRapida`, `caudaloso`, `canalNavegable`.
- **Recursos:** `fauna`, `faunaAbundante`, `peces`, `pecesAbundantes`,
  `fertil`, `vegetacionComestible`, `boscoso`.

### Obras y paso — sin nivel 2

`paso`, `riscoEstrecho`, `muroNatural`, `puente`, `vado`, `muelle`,
`calzada`, `terraplen`, `camino`, `sendero`. Nunca son muchas a la vez.

### Asentamiento — sin nivel 2

`civilizado`, `poblado`, `pueblo`, `villa`, `ciudadela`, `ciudad`,
`fortaleza`, `fortificado`, `mercado`, `posada`, `puerto`, `granPuerto`,
`oculto`, `region`.

### Valor — solo objetos, sin nivel 2

`tesoro`, `modesto`, `grande`, `enorme`.

## 4. Categorías de relaciones

Cada tipo registrado tiene exactamente una categoría. Varios tipos comparten
tema aunque sus destinos sean distintos; el nivel 2 se decide por rama:

| Categoría | Tipos | Nivel 2 |
|---|---|---|
| **Familia** | `Padre`, `Madre`, Hermandad (derivada) | Ninguno: son pocas y se leen juntas |
| **Enemigos y violencia** | `EnemigoDe`, `MatadoPor` | Ninguno |
| **Cautiverio y rescate** | `PrisioneroDe`, `ApresadoEn`, `LiberadoDe`, `SalvadoPor` | Ninguno |
| **Servicio y sometimiento** | `Sirviente`, `GuardiaDe`, `EsclavoDe` | Ninguno |
| **Trato, pactos y comercio** | `PactoCon`, `TratosCon`, `ComerciaCon`, `Vende` | Ninguno: la etiqueta ya trae la mercancía y el orden alfabético la agrupa |
| **Gobierno y territorio** | `Gobierna`, `Abarca` | Ninguno |
| **Geografía y rutas** | `Conectado`, `Bloquea`, `AfluenteDe`, `OrigenDe` | Ninguno: es la rama más poblada en fichas de lugar; le basta colapsar entera |
| **Lugares conocidos** | `Conoce` | Ninguno: colapsada por defecto si pasa de 4 |
| **Deseos y obligaciones** | `Desea`, `Debe`, `Necesita`, `EsLlamadoA` | **Sí, por destino:** `Conceptos` y `Objetos` — son los únicos tipos cuyo destino cambia de naturaleza, y mezclarlos oculta qué se desea de qué |
| **Ubicación y custodia** | `GuardadoEn`, `LlevadoPor`, `PerteneceA`, Incorporación a lugar (derivada) | Ninguno |
| **Colectivos y mando** | Incorporación a colectivo (derivada), Integrante (derivada), Liderazgo (derivada) | Ninguno |

Notas:

- Los vínculos derivados no son filas del core: se clasifican por su variante
  y, en el caso de `Incorporacion`, por la clase del destino («Incorporado a»
  un colectivo va a Colectivos y mando; «Ubicación» en un lugar va a Ubicación
  y custodia). Es el único caso de la presentación que discrimina así.
- `EsclavoDe` (relación) convive con la característica `esclavo` (categoría
  Condición): son datos distintos y se muestran en sus dos lugares.
- Las categorías de relaciones cuyo tema no aplica a la ficha simplemente no
  aparecen (p. ej. `Conectado` solo existe entre lugares).

## 5. Estética por categoría

Cada categoría tiene un glifo y un color de acento. El encabezado plegado de
una categoría de relaciones se dibuja como una **etiqueta con flecha** (el
estilo de segmentos con punta que usa la terminal del usuario): el nombre +
conteo con el fondo del color del tema y el texto invertido para que se lea,
cerrados por una flecha `\u{e0b0}` en el mismo color, que recorta la etiqueta
contra el fondo de la pantalla. El de una categoría de características va
sin segmento sólido, como se describe abajo.
En modo ASCII, el glifo se reemplaza por la letra inicial de la categoría y
la flecha por `>`.

Los ítems ya no llevan el texto `[C]`/`[R]`. La tabulación llega hasta el
borde izquierdo de la línea. En los **encabezados de categorías de
relaciones** es una **cadena de segmentos encadenados** (el estilo de las
barras de prompts): cada nivel es un tramo de espacios de su color seguido de
la flecha «\u{e0b0}» pintada en ese color sobre el fondo del tramo siguiente.
Todos los tramos previos son blancos —en el segundo nivel de jerarquía hay
dos tramos blancos— y el último tramo es siempre el color de la categoría:
en el tabulado solo hay blanco y el color de la categoría. Sobre esa base:

- En las **relaciones** ya no hay cadena de colores: la tabulación es un solo
  bloque del color de la categoría (más ancho cuanto más profunda la
  jerarquía), cerrado por la flecha en ese color sobre el fondo común, y el
  texto de la etiqueta queda común, sin colorear ni siquiera la primera letra.
  Enfocada, el bloque lleva el mismo estilo de foco que el texto (negro sobre
  el fondo de foco) y la flecha queda negra sobre ese mismo fondo.
- Los **encabezados de categorías de relaciones** llevan la cadena hasta el
  tramo anterior a la categoría, y continúan con la etiqueta sólida (fondo de
  la categoría, texto invertido, flecha final en el mismo color).
- En las **características** no hay cadena ni segmento: la primera letra va
  coloreada con el color de su categoría y en negrita, sin fondo, y el resto
  del texto queda común.
- Los **encabezados de categorías de características** tienen un formato
  distinto, sin cadena ni segmento sólido: el glifo y las letras van del
  color de la categoría, con la primera letra del nombre en blanco.

En todos los casos se conserva la tabulación de la jerarquía: lo que está
dentro de una categoría aparece un nivel a la derecha de donde estaba su
encabezado.

| Categoría | Glifo | Acento |
|---|---|---|
| Salud | ♥ | Fondo rojo, texto claro |
| Naturaleza | ♣ | Verde |
| Personalidad | ✦ | Magenta |
| Capacidades | ⚒ → en ASCII `C` | Ámbar |
| Condición | ⛓ → en ASCII `!` | Rojo apagado |
| Terreno y ambiente | ▲ | Verde azulado |
| Obras y paso | ═ | Gris piedra |
| Asentamiento | ⌂ | Celeste |
| Valor | ★ | Dorado |
| Familia | ♡ | Rosa |
| Enemigos y violencia | ⚔ → en ASCII `X` | Rojo oscuro |
| Cautiverio y rescate | ✕ | Naranja apagado |
| Servicio y sometimiento | ⚑ | Gris acero |
| Trato, pactos y comercio | ⇄ → en ASCII `T` | Dorado |
| Gobierno y territorio | ♜ → en ASCII `G` | Púrpura |
| Geografía y rutas | ✈ → en ASCII `R` | Azulado |
| Lugares conocidos | ⌖ → en ASCII `L` | Turquesa |
| Deseos y obligaciones | ✎ → en ASCII `D` | Violeta |
| Ubicación y custodia | ⚓ → en ASCII `U` | Marrón |
| Colectivos y mando | ☰ → en ASCII `M` | Cian |
| Otras | · | Gris |

El glifo `>` del cursor reemplaza un carácter de la propia línea en la
posición que marca su tabulación, como en las características: en una
relación ocupa la última celda del bloque de tabulación (inmediatamente
antes de la flecha) y en un encabezado de relaciones, el primer carácter de
la etiqueta. Así, al bajar entre niveles, el cursor se desplaza a la derecha
con la profundidad en lugar de quedarse fijo a la izquierda.

El foco se lee en toda la línea, no solo en el texto: en un encabezado de
relaciones enfocado, la etiqueta pasa a fondo blanco con letras negras y su
flecha final queda blanca sobre el fondo por defecto (`Reset`); las flechas
de la cadena del principio se vuelven blancas sobre fondo blanco
(desaparecen; solo queda visible la final), como el resto
de la línea; en una relación enfocada, el bloque de tabulación pasa al fondo
por defecto (`Reset`) con el selector en el color de foco y su flecha en negro puro (`Rgb(0, 0, 0)`, el mismo tono que se ve
como fondo `Reset`) sobre el fondo de foco,
continua con el texto invertido; en una característica enfocada, su primera
letra se invierte a chip blanco sobre el color de la categoría. Cuando el
diseño dice «negro» en este párrafo es `Color::Reset`, el fondo por defecto
de Ratatui.

## 6. Implementación (cuando se apruebe)

Todo en la terminal, en `crates/desert-tiger-terminal/src/campamento.rs`:

1. Clasificación pura y testeable: `categoria_de(clave)` para
   características (listas de §3; desconocida → `Otras características`) y
   `categoria_de(vinculo, clase_destino)` para relaciones (tabla de §4). Sin
   tocar core ni app: los datos tipados ya llegan en `VistaRelacionFicha`.
2. Estado de navegación por filas visibles: encabezados y entradas con su
   índice plano original; mapa de pliegues por `(elemento, categoría)` en
   `EstadoCampamento` (se descarta al abandonar el campamento); `↑/↓` solo sobre visibles; `Enter` bifurca
   encabezado (alterna) / relación (salta, como hoy); `Retroceso` colapsa la
   categoría del ítem enfocado y sube el foco a su encabezado (§2), hoy sin
   uso en esta pantalla.
3. Dibujo: encabezados como etiquetas de §5, hijos omitidos si la carpeta
   está colapsada, contadores sobre filas visibles, detalle de encabezado
   según §2. `reanudar()` remapea por identidad de entrada, no por índice
   plano.
4. Contenido: agregar `herido` a `content/base/caracteristicas.ron`.
5. Pruebas: navegación y despliegue/colapso (con `Enter` y con `Retroceso`
   desde un ítem y desde un encabezado colapsado, incluida la subida de nivel
   en una rama con subcategoría), persistencia por elemento (y no entre elementos), descarte al
   salir del campamento, salto de relación
   intacto, claves desconocidas en `Otras`, categorías vacías omitidas, y los
   recorridos actuales de referencias (ciclos lugar↔cazador, rey↔hermano) sin
   cambios de comportamiento.

Queda fuera: búsqueda por texto dentro de la ficha, una pila de «volver» al
saltar entre fichas, y tocar el orden o las etiquetas que ya produce la app.
