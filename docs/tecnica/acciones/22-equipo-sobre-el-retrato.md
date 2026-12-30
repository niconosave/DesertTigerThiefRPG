# 22. El equipo puesto sobre el retrato

| Campo | Valor |
|---|---|
| Estado | ~~Propuesto (2026-12-29)~~ Aprobado e implementado (2026-12-29); falta que el usuario lo mire en `--vestidor` |
| Versión | 0.1 |
| Fecha | 2026-12-29 |
| Diseño | [El equipo puesto sobre el retrato](../../diseno/equipo-sobre-el-retrato.md), §1 a §10 |
| Desarrollo | [PLAN-2026-105](../../planes/completados/2026-12-29-105-equipo-sobre-el-retrato.md) |
| Desarrolla | «El casco sobre la cabeza del retrato» ([contrato 21, §14](./21-preparacion-antes-del-combate.md#14-fuera-de-alcance); mejoras futuras, «Antes del combate») |
| Cambia | El montaje de la viñeta ([contrato 21, §10](./21-preparacion-antes-del-combate.md#10-lo-que-se-ve)): las piezas quedan puestas sobre el retrato y dejan la mesa todas las que lleva cada uno |

## 1. Para qué es este documento

En el montaje de la viñeta antes del combate, cada pieza deja la mesa y queda
puesta sobre el busto de su dueño: la armadura en el cuerpo, el casco en la
cabeza, el escudo asomando desde abajo y la lanza parada atrás. El casco y la
armadura toman la forma de cada personaje a partir de su mapa del cuerpo, una
grilla que marca el usuario en el retrato. El escudo y la lanza son un dibujo
fijo para todos.

Este documento dice cómo se hace en el código. Cuando el diseño y este
documento no coinciden, vale el diseño hasta que el usuario apruebe este
documento.

## 2. El mapa del cuerpo

La grilla `partes_del_cuerpo` del retrato ya existe: se lee, se valida y se
consulta por carácter (commit 78fb7f0). Tiene el mismo tamaño que la base, una
letra por carácter, y `.` es ninguna. Si falta, el retrato no tiene partes, y
no es un error.

Cambios:

- **Se suma la `T`**: lo que sobresale hacia atrás desde la nuca. Hoy una
  letra que el juego no conoce da error al cargar, y los tres retratos ya la
  usan: hasta sumarla, el juego no arranca.
- **La `N` sigue siendo la nuca**, la parte de atrás de la cabeza.
- La leyenda comentada en los tres `.ron` se actualiza.
- **Cada pieza elige qué partes usa**: lo marcado es lo máximo; un casco ligero
  puede dejar sin usar la extensión de arriba.

Ninguna pieza busca una parte por nombre de personaje: cada pieza dice qué
partes cubre (§4 y §5), y dibuja en lo que el retrato tenga marcado.

## 3. Cómo se pone una pieza

### 3.1. El equipo es una capa más

Hoy el retrato se dibuja en capas: la base, la expresión, el ojo cerrado y la
boca. El equipo es **la última capa**. Se arma cada vez que se dibuja, a partir
del retrato tal como se ve en ese momento, con la expresión, el parpadeo y la
boca. La cuenta es chica: un retrato tiene unas 360 celdas, y en la viñeta hay
tres o cuatro.

### 3.2. Píxeles de medio carácter

Cada celda tiene dos píxeles cuadrados, uno arriba y otro abajo, como en los
bocetos:

- `█`: los dos píxeles con el color de la letra;
- `▀`: el de arriba con el color de la letra, el de abajo con el del fondo;
- `▄`: al revés;
- un espacio: los dos con el color del fondo;
- un fondo que falta es un píxel vacío: ahí se ve lo de atrás.

Las otras letras (el ojo, los paréntesis, las diagonales, `▐`, `▌`) no se
pueden partir: si una pieza las cubre, las tapa enteras.

### 3.3. Qué píxeles pinta una pieza

En cada celda marcada con una parte que la pieza cubre:

- **en el cuerpo** (`A`, `O`, `N`, `C`, `M`, `U`, `P`, `D`, `I`), si el retrato
  tiene pintada una sola mitad de la celda, porque ahí está el borde del dibujo,
  la pieza pinta solo esa mitad. Una mitad con fondo «reset» (el de la
  terminal) cuenta como vacía: se ve vacía (2026-12-29, el hombro de Ashur). Así respeta la silueta que dibujó el usuario a
  medio carácter *(agregado mío)*. Si la celda está llena o vacía, la pinta
  entera;
- **afuera del cuerpo** (`V`, `E`, `T`, `R`), la pinta entera: ahí la forma la
  da la marca.

### 3.4. El orden

De atrás para adelante:

1. ~~**la lanza**, solo donde el retrato está vacío: queda detrás del cuerpo;~~
2. **el retrato**, con sus capas;
3. **la armadura**;
4. **el casco**, que tapa la capucha de la armadura donde se pisan;
5. **el escudo**;
6. **el arma en la mano** (2026-12-29), delante de todo: la lanza o el arma
   corta, en la mano derecha, la del brazo de adelante (usuario).

La forma de las piezas sale del retrato base solo, sin las capas de la cara:
así no cambia al pestañear ni al hablar (2026-12-29). En la ranura del casco
cerrado, con el ojo cerrado, la ranura queda toda negra: el ojo se apaga en la
oscuridad del casco, sin mostrar el párpado.

Las capas de la cara (la expresión, el ojo cerrado y la boca que habla) van
delante de la armadura: la quijada que baja sobre el cuello no queda tapada
por la malla (usuario, 2026-12-29). El casco sí las tapa.

### 3.5. Volver a caracteres

Cada celda que tocó alguna pieza se vuelve a escribir con sus dos píxeles:

- dos colores iguales: `█`;
- uno vacío: `▀` o `▄` sin fondo;
- dos colores distintos: `▀`, con el de arriba de letra y el de abajo de fondo.

El color «reset», el fondo de la terminal, solo puede ir de fondo: la cuenta
elige `▀` o `▄` para que quede en el fondo. Las celdas que ninguna pieza tocó
quedan como estaban.

## 4. La armadura

| Armadura | Partes | Material |
|---|---|---|
| Malla | `A`, `O`, `N`, `U`, `P`, `D`, `I` | malla |
| Gambesón y malla | `A`, `O`, `N`, `U`, `P`, `D`, `I` | malla |
| Gambesón y escamas | `A`, `O`, `N`, `U`, `P`, `D`, `I` | escamas (~~`A`, `O`, `N`, `U` con gambesón~~: el usuario, 2026-12-29, las escamas van también sobre la capucha) |
| Coraza | `P` | cuero |

Los materiales, píxel por píxel:

- **Malla**: tablero de ajedrez, como el que dibujó el usuario en el cuello de
  Ashur. Gris oscuro donde la columna más la fila del píxel da par; gris muy
  oscuro donde da impar. Con esa regla sale el mismo dibujo que hizo él.
- ~~**Gambesón**~~ (ya no se ve: lo tapan las escamas) *(agregado mío)*: tela acolchada, color lino, con una costura
  más oscura cada tres columnas.
- **Escamas** *(agregado mío)*: en bronce. Cada escama ocupa dos píxeles de
  ancho y dos de alto, clara arriba y oscura abajo, y cada fila está corrida un
  píxel.
- **Cuero** *(agregado mío)*: la coraza griega. Un marrón, más oscuro en el
  borde de lo marcado y más claro en la primera fila de arriba.

~~**Patrones de carácter** (usuario, 2026-12-29): `✳` y `◭`...~~
~~**Patrones de carácter** (segunda versión): `❣`, `❢` y `❡`...~~
**Patrones de carácter** (usuario, 2026-12-29, tercera versión, de
`assets/patron.ascii.ron`), repetidos como baldosas donde la pieza cubre la
celda entera:
- **malla**: ~~`∮` en azul, azul claro, magenta y gris oscuro sobre ~~negro~~ gris muy oscuro (la
  opción de la derecha)~~ `▞`, la opción de la izquierda, ~~con sus colores
  (negro, magenta, azul claro y gris oscuro sobre azul y cian)~~ siempre gris
  muy oscuro sobre azul: el color turnado molestaba;
- **escamas**: `⋏` ~~negro sobre azul~~ azul sobre cian, como de plata (para no confundirse con el azul de la ropa);
- **crin**: diagonales de pelo que cae (`🭆`, `🭄`, `🭃`, `🭚`, `🭠`, `🭝`),
  algunas más grandes que la celda, como pelo despeinado. Va en el color de
  la crin: lo claro del dibujo en ese color, lo oscuro y los fondos a la
  mitad. Los huecos de la baldosa quedan con el medio bloque. ~~En el
  contorno de la crin, `◢`...~~ Donde la crin toca el vacío (no el casco ni
  el retrato), van sin fondo y en el color de la crin glifos con la diagonal
  de abajo a la izquierda hacia arriba a la derecha (`🭃`, `🭄`, `🭆`, `🭅`,
  `🭂`, `🭊`), turnándose; en el resto, el patrón.

En el borde del dibujo, donde la pieza cubre media celda, queda un medio
bloque en azul y ~~negro~~ gris muy oscuro (malla) o cian (escamas).

Los colores van fijos en el código, como los de la mesa. Se ajustan mirándolos
(§9).

## 5. El casco

| Casco | Partes |
|---|---|
| Abierto (ligero) | `A`, `O`, `N`, `T`, `M`, `V`, ~~`R`~~ |
| Cerrado (pesado) | `A`, `O`, `N`, `T`, `M`, `V`, `R`, `E` y `C`, con la ranura |

Es la decisión 2 de §8: la forma la da lo marcado de cada personaje, y cada
casco elige qué partes usa.

- **El metal** *(agregado mío)*: tres grises, con la luz de arriba. El píxel
  que no tiene casco arriba es claro; el que no tiene casco abajo o atrás (a la
  izquierda) es oscuro; el resto, medio. Vale igual para arriba de la cabeza,
  la visera, la extensión y la nuca, así que cualquier forma queda con volumen.
- **La crin va solo con el casco cerrado** (cambio al implementar, 2026-12-29):
  en el abierto, que no usa la extensión de arriba, la crin marcada junto al
  cono quedaba flotando en el aire.
- **La crin**: pelo en columnas, una del color de la crin y otra más oscura.
  El color es el secundario del personaje.
- **La ranura del casco cerrado**: en las filas del ojo (las que ocupa el
  parpadeo), lo marcado como cara o mejillas queda negro, y el ojo no se pinta:
  se ve el ojo con su parpadeo. Un retrato sin parpadeo no tiene ranura.
- **La boca**: con casco cerrado queda tapada sola, porque está en la cara. Con
  el abierto se ve.

## 6. El escudo y la lanza

**Los dibujos** son cuatro archivos nuevos del editor, como los de la mesa:
`content/base/equipo/escudoChico-retrato.ascii.ron`, `escudoMediano-retrato`,
`escudoGrande-retrato` y `lanza-retrato`. La primera versión sale de los
bocetos: el redondo para el mediano, el grande, uno más chico para el chico y
la lanza. El usuario los puede cambiar.

**Dónde van** *(agregado mío)*:

- **El escudo**: su borde de abajo, en la última fila del retrato. Su borde
  izquierdo, en el medio del torso, es decir, de lo marcado como pecho o brazos
  en la última fila; desde ahí, hacia la cara. Si se pasa del ancho del retrato,
  se corre a la izquierda hasta entrar. Sin grilla, el medio del retrato.
- **La lanza**: parada, con la punta en la primera fila. Su columna, en el
  medio del brazo de adelante (`D`) en la última fila. Sin grilla, a un cuarto
  del ancho. ~~Se dibuja detrás del cuerpo (§3.4).~~ Se dibuja delante de todo,
  en la mano derecha (usuario, 2026-12-29).
- **El arma corta en la mano** (2026-12-29, pedido del usuario): la espada,
  el hacha o la maza, si es la principal y no lleva lanza. Va levantada, con
  ~~el mango en la última fila~~ la mano por debajo de lo que se ve: se ve
  solo la parte de arriba del arma, sin el mango (usuario, 2026-12-29). Su
  columna, el medio del brazo de adelante (`D`) en la última fila. Si se pasa
  del borde izquierdo, se corre a la derecha hasta entrar. Se dibuja delante
  de todo, no detrás del busto.
- **La mano** (2026-12-29, idea del usuario, sobre su
  `assets/ejemplo mano.ascii.ron`): el arma en la mano, lanza o corta, lleva
  la mano que la agarra. Es un dibujo editable, `mano-retrato`, pintado con
  dos colores de muestra: el magenta claro de la terminal es la piel y el
  magenta, su sombra. Va abajo de todo, delante del arma, ~~con el mango del
  arma por su columna del medio~~ ~~con su columna del medio sobre la primera
  columna del mango (la primera dibujada en la fila de abajo del arma)~~ con el
  medio de su hueco sobre el medio del mango (2026-12-29). El mango es lo
  dibujado en la fila de abajo del arma; el hueco, lo vacío entre lo pintado
  en la fila de abajo de la mano. Se cuenta en medias columnas y, si no da
  justo, la mano se corre a la izquierda: un borde fino a la derecha del
  mango no la mueve. Si no entra por el borde izquierdo, el arma
  se corre a la derecha. El arma vuelve a tener mango: la parte que tapa la
  mano.
- **El color de la piel**: `piel` en el retrato del actor (por ejemplo
  `piel: Some("amarilloClaro")`); si falta, el color más común de la cara y
  las mejillas, sin el negro. Sin grilla, un tono de piel. La sombra es el
  oscuro de los 16 de la terminal, o el RGB más oscuro *(agregado mío)*.
- **Al hablar** (usuario, 2026-12-29): en el mapa, fuera de un lugar
  civilizado, los del grupo llevan el equipo de su clase sobre el retrato. En
  un lugar civilizado, nada: van de civil (sin dibujo propio todavía). La
  vista del mundo lo trae en `equipo_al_hablar`.
- **El casco en la mano** (usuario, 2026-12-29): para hablar se sacan el
  casco, abierto o cerrado, y lo llevan en la mano derecha. Se ve su parte de
  arriba, hasta la fila de la visera (sin visera, hasta lo alto de la
  cabeza), con la crin si la tiene, abajo y delante del busto, centrada en el
  brazo de adelante. ~~Con el casco en la mano no se ve el arma *(agregado
  mío)*.~~ Al hablar están descansando: sin armas en la mano ni escudo en el
  brazo, con o sin casco (usuario, 2026-12-29).
- **El casco genérico** (usuario, 2026-12-29): si el casco del personaje
  tiene un agujero (el de Ashur, por el turbante), su recorte queda roto. Con
  `casco_generico: true` en el retrato, el casco en la mano es un dibujo
  editable, `cascoAbierto-mano` o `cascoCerrado-mano`, en vez del suyo
  recortado. La crin va con dos colores de muestra: el rojo claro de la
  terminal es la crin y el rojo, su parte oscura. Lo marca el diseñador: el
  juego no intenta adivinar si hay un agujero. La primera versión de los dos
  dibujos es el casco recortado de Nadin.
- **Sin `D` marcada** (usuario, 2026-12-29), la lanza y el arma suponen el
  brazo de adelante a la izquierda del cuerpo: el medio del tercio izquierdo
  de lo dibujado en la última fila. ~~Sin grilla, a un cuarto del ancho.~~ Sin
  nada dibujado ahí, a un cuarto del ancho. Los dibujos: `espada-retrato`, `hacha-retrato` y `maza-retrato`. La
  primera versión es mía, para que el usuario la cambie *(agregado mío)*.

## 7. El montaje

- **Dejan la mesa todas las piezas** que lleva cada uno, no solo las que
  cambiaron con lo elegido. Si no, el caballero no se pondría nunca su casco ni
  su malla, que son de siempre. Van en este orden: la armadura, el casco, el
  escudo, la lanza y las armas del cinturón. Como hoy, una cada medio segundo.
- **Cada pieza sabe qué es**: la pieza de la vista (`PiezaVista`) suma la
  pieza del encuentro (`PiezaEquipo`), así la pantalla no adivina por el
  nombre del dibujo.
- **Al dejar la mesa**, el casco, la armadura, el escudo y la lanza quedan
  puestos sobre el retrato. ~~La espada, el hacha y la maza van al cinturón,
  fuera del busto: dejan la mesa y no se dibujan.~~ La lanza va siempre en la
  mano; sin lanza, la principal también (§6). La otra arma va al cinturón: deja
  la mesa y no se dibuja. Ya no se apila nada arriba
  del retrato.
- **Antes del montaje**, los retratos están sin equipo.
- El avance del montaje, cuántas piezas ya se movieron, se calcula en un solo
  lugar: lo usan la mesa y los retratos.

## 8. Decisiones abiertas

Las del [diseño, §9](../../diseno/equipo-sobre-el-retrato.md#9-decisiones-abiertas):

1. ~~Qué significa la `N`~~ Resuelta: la nuca; la `T`, lo que sobresale.
2. Qué partes usa cada casco (§5): falta el visto bueno.
3. ~~El color de la crin~~ Resuelta: el secundario.
4. ~~Si alguna arma del cinturón se ve~~ Resuelta: no se dibujan. La principal
   sin lanza va en la mano y se ve (§6).

## 9. Para mirar y ajustar

Una vista de prueba, como la de los combates de prueba: `--vestidor` muestra
los tres retratos con cada armadura, cada casco, cada escudo y la lanza, para
mirar y ajustar los colores sin pasar por un combate *(agregado mío)*.

## 10. Inventario del código

| Pieza | Dónde | Qué pasa |
|---|---|---|
| La grilla | `desert-tiger-app/src/contenido.rs` (`ParteCuerpo`, `RetratoActor::parte_del_cuerpo`, `validar_retrato`) | **Cambia:** se suma la `T` |
| Las capas | `contenido.rs` (`RetratoActor::capas`) | **Queda;** el equipo se arma encima de lo que devuelve |
| Ponerse el equipo | `desert-tiger-app/src/retrato_vestido.rs` | **Nuevo:** los píxeles, las partes de cada pieza, los materiales, el orden y la vuelta a caracteres (§3 a §6). No sabe nada de la terminal |
| Los colores del personaje | `contenido.rs` (`ColoresActor`, `colores_calculados`) | **Queda;** la crin usa el secundario |
| Las piezas | `desert-tiger-core/src/encuentros/equipo.rs` (`Casco`, `Armadura`, `Escudo`, `Arma`, `PiezaEquipo`) | **Quedan** |
| Los dibujos | `desert-tiger-app/src/adornos.rs` (`CatalogoEquipo`, `DIBUJOS_EQUIPO`) | **Cambia:** suma los cuatro dibujos para el retrato |
| El montaje | `desert-tiger-app/src/sesion/preparacion.rs` (`piezas_del_montaje`, `PiezaVista`) | **Cambia:** todas las piezas, en orden; cada una con su `PiezaEquipo` |
| Los cascos de la mesa | `preparacion.rs` (`pieza_vista`, `es_tigre`) y los dibujos `-hombre` y `-tigre` | **Quedan,** solo para la mesa |
| Los retratos | `desert-tiger-terminal/src/interfaz.rs` (`dibujar_retratos_dialogo`) | **Cambia:** recibe lo que lleva puesto cada uno y dibuja la capa del equipo; el gris de quien no habla le llega igual |
| La viñeta | `interfaz.rs` (`dibujar_preparacion`, el retrato en la viñeta), `desert-tiger-terminal/src/preparacion.rs` (`dibujar_montaje`) | **Cambian:** el avance del montaje, en un solo lugar; `dibujar_montaje` desaparece: no se apila nada arriba |
| Los modos alternativos | `desert-tiger-terminal/src/graficos.rs` (`cargar_retratos`) | **Queda:** sus retratos no traen grilla, así que quedan sin casco ni armadura |
| La vista de prueba | `--vestidor`, junto a `--combates` | **Nuevo** (§9) |

## 11. Contenido que cambia

- **Las grillas** de los tres retratos (`content/base/actors/principe_perdido.ron`,
  `sirviente.ron` y `bandido.ron`), repasadas por el usuario. La leyenda suma
  la `T`.
- **Los cuatro dibujos nuevos** (§6).
- **El cuello de Ashur y de Nadin**: hoy tiene la malla dibujada. El usuario lo
  va a redibujar sin ella, para que el busto quede sin equipo.

## 12. Pruebas

Solo las críticas:

1. **La grilla**: la `T` se lee, y una letra desconocida sigue dando error.
2. **Ponerse una pieza**, en un retrato chico de prueba: el casco abierto cambia
   lo de arriba de la cabeza y deja la cara igual; el cerrado tapa la cara
   menos el ojo; un retrato sin marcas queda igual, sin error.
3. **El borde**: una celda con una sola mitad pintada queda con esa mitad del
   equipo y la otra como estaba.
4. **El montaje**: el caballero se pone todas sus piezas, también las de
   siempre.

## 13. Fuera de alcance

- Las formas de casco según la cultura.
- La coraza romana con músculos.
- El equipo puesto en los modos de gráficos alternativos.
- Los retratos reflejados.
- El equipo puesto fuera de la viñeta.
