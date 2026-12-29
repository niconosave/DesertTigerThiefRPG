# El equipo puesto sobre el retrato

Estado: ~~**propuesto**~~ **implementado** (2026-12-29), con el [PLAN-2026-105](../planes/completados/2026-12-29-105-equipo-sobre-el-retrato.md).

Contrato técnico: [22. El equipo puesto sobre el retrato](../tecnica/acciones/22-equipo-sobre-el-retrato.md).
Desarrollo: [PLAN-2026-105](../planes/completados/2026-12-29-105-equipo-sobre-el-retrato.md).

## 1. Lo que dijo el usuario

**2026-12-28.** Los dibujos del equipo no eran íconos para mostrar arriba del
retrato, como quedó en la preparación antes del combate
([contrato 21, §10](../tecnica/acciones/21-preparacion-antes-del-combate.md#10-lo-que-se-ve)).
Son dibujos de cada pieza **puesta sobre la persona**, pisando el retrato. Los
retratos son bustos. El escudo, por ejemplo, queda casi todo fuera de lo que
se ve, pero como es grande asoma su parte de arriba y tapa parte del busto,
como si el personaje lo sostuviera con el brazo. Lo mismo para el resto del
equipo.

**2026-12-29.** No se puede hacer un casco distinto para cada cabeza, porque
cada personaje tiene un dibujo distinto. Su idea: dentro del retrato, una
grilla como la de los estilos que marca, carácter por carácter, **qué parte del
cuerpo es**. Una cuenta arma el casco y la armadura usando esa grilla. Las armas
y los escudos no la necesitan: no tienen que adaptarse a la forma del
personaje.

Cómo están dibujados los personajes: mirando a la derecha, de perfil, pero con
el pecho a 45 grados. El hombro izquierdo queda un poco tapado por el torso.

## 2. Lo que mostraron los bocetos

Antes de la idea de la grilla hice bocetos fuera del juego:

- **Los escudos y la lanza** le gustaron, hechos como un solo dibujo para
  todos: el escudo redondo y el grande asomando desde abajo, adelante del pecho,
  y la lanza parada atrás.
- **El casco pegado encima** quedó flotando arriba del turbante de Ashur.
- **El casco repintado** sobre la cabeza calzó en los humanos y no en el tigre.
- **La coraza repintada** sobre la ropa parecía un cajón.

## 3. El mapa del cuerpo

Cada retrato puede traer una grilla del tamaño de su dibujo
(`partes_del_cuerpo`), con una letra por carácter:

| Letra | Parte |
|---|---|
| `.` | ninguna |
| `A` | arriba de la cabeza |
| `O` | costado de la cabeza, donde está la oreja |
| `C` | cara |
| `M` | mejillas: las tapan los cascos con protección para los cachetes |
| `U` | cuello |
| `P` | pecho |
| `D` | brazo derecho con el hombro: el de adelante, a la izquierda de la imagen |
| `I` | brazo izquierdo con el hombro: el de atrás, a la derecha, medio tapado por el pecho |
| `V` | visera, arriba de los ojos |
| `N` | nuca: la parte de atrás de la cabeza que cubre el casco |
| `E` | extensión de arriba: lo alto de los cascos cónicos o altos |
| `R` | crin |
| `T` | lo que sobresale hacia atrás desde la nuca, como en el casco romano. La agregó el usuario: así un casco puede tener o no esa pieza |

Reglas del usuario:

- **Lo que no se marca no se dibuja, y no es un error.** Si un personaje no
  tiene ningún carácter de una parte, esa parte simplemente no se dibuja.
- **Lo que está encima del equipo no se marca.** Ashur lleva turbante, así que
  arriba de la cabeza no se marca nada. Si lleva casco, el turbante queda
  envuelto alrededor: el casco solo asoma por arriba. Ashur y Nadin llevan una
  túnica sobre la armadura: de la armadura solo se marca lo que se ve, el cuello
  y el costado de la cara; el torso queda sin marcar. En otro personaje se marca todo el torso.
- **Se marca hasta dónde llega el casco** arriba y atrás, y dónde va la crin,
  aunque ahí el dibujo esté vacío.
- **Cada pieza usa solo parte de lo marcado** (2026-12-29). Aunque esté
  marcada la extensión de arriba, un casco ligero puede no usarla y dejarla
  para uno pesado. Depende de cada pieza.
- El dibujo de base muestra a cada uno **sin equipo**. Ashur y Nadin tienen hoy
  la malla dibujada en el cuello; el usuario la va a redibujar.

## 4. La armadura

La armadura puede dibujar sobre el pecho, los dos brazos con el hombro, el
cuello, el costado de la cabeza y arriba de la cabeza. El gambesón tenía una
capucha muy ajustada, con un agujero para la cara, como el hábito de una monja.
Por eso, quien se pone una cota de malla queda cubierto en el pecho, los
brazos, el cuello y toda la cabeza menos la cara.

Qué partes cubre cada armadura del juego:

| Armadura | Partes |
|---|---|
| Malla | pecho, brazos, cuello, costado y arriba de la cabeza (dicho por el usuario); la nuca *(agregado mío)* |
| Gambesón y malla | lo mismo: la malla tapa al gambesón (dicho por el usuario) |
| Gambesón y escamas | ~~escamas en el pecho y los brazos; la capucha del gambesón en el cuello, la nuca, el costado y arriba de la cabeza *(agregado mío)*~~ escamas en todo lo que cubre la malla: también van sobre la capucha del gambesón (usuario, 2026-12-29) |
| Coraza | el pecho *(agregado mío)* |

Cómo se ve cada material:

- **La malla** es el patrón del usuario: medios bloques en tablero de ajedrez,
  con los dos grises que usó él (gris oscuro y gris muy oscuro). Donde esté
  marcado, se rellena con ese patrón.
- **La coraza** cuesta más. Los romanos la usaban con la forma de los músculos;
  los griegos, bastante cuadrada, de cuero muy duro. Empiezo por la griega
  *(agregado mío)*.
- **Las escamas y el gambesón** (tela acolchada) se ven por primera vez acá:
  los propongo en el contrato y los ajustamos mirándolos.

## 5. El casco

Lo que dijo el usuario sobre los cascos:

- **Todos** cubren arriba de la cabeza: es lo más importante.
- **Los abiertos** suelen proteger los cachetes.
- **Algunos tienen visera** arriba de los ojos, para que la lluvia no caiga en
  la cara.
- **Algunos tienen metal que sale de la nuca** hacia atrás, como el romano.
- **Algunos tapan la cara**: para eso se usa lo marcado como cara.
- **Algunos son cónicos y bien altos**, porque un casco alto intimida. Lo alto
  se marca aparte (extensión de arriba). Otros son redondos y no tienen nada
  arriba.
- **La crin** puede ser pelo de caballo parado o pelo que cae. Hay de todo tipo.
- Según la cultura, estas partes tienen formas distintas. La cuenta tiene que
  arreglarse con cualquier combinación, y con personajes a los que les falta
  alguna parte.

El usuario cree que el casco es lo más difícil.

## 6. Los escudos y las armas

No usan el mapa del cuerpo para su forma: son un dibujo por pieza.

- **El escudo** asoma desde abajo, adelante del pecho, del lado hacia donde
  mira la cara.
- **La lanza** va parada, ~~atrás del cuerpo, y se ve por encima del hombro~~
  adelante del cuerpo, en la mano derecha (usuario, 2026-12-29), con la punta
  arriba.
- **Los tres escudos van en la mano**, también el chico: se están preparando
  para pelear *(agregado mío)*.
- **Los dibujos son nuevos**, del tamaño del retrato: los de la mesa son
  chicos. Hago una primera versión con los de los bocetos, en archivos del
  editor, para que el usuario los pueda cambiar *(agregado mío)*.
- **Dónde van** sale del mapa del cuerpo, sin marcarles puntos *(agregado
  mío)*: el escudo, abajo, desde el medio del torso hacia la cara; la lanza,
  por el brazo de adelante.
- **La espada, el hacha y la maza** van al cinturón, fuera del busto. ~~En el
  montaje quedan arriba del retrato, como hoy~~ No se dibujan: en el montaje
  dejan la mesa y nada más (usuario, 2026-12-29).
- **El arma principal, si no es la lanza, va en la mano** (usuario,
  2026-12-29): la espada, el hacha o la maza, levantada en la mano derecha
  (a la izquierda del dibujo) y delante del busto, no detrás. Solo la otra
  arma va al cinturón y no se ve.

## 7. Dónde se ve

En la viñeta antes del combate. Al principio los retratos están como siempre,
sin equipo. En el montaje, cada pieza deja la mesa y queda puesta sobre su
dueño. Dejan la mesa **todas** las piezas que lleva cada uno, no solo las que
cambiaron con lo elegido: si no, el caballero nunca se pondría su casco ni su
malla, que son de siempre *(agregado mío; hoy dejan la mesa solo las que
cambian)*. Después empieza el combate.

Fuera de un encuentro el equipo no existe, así que en el campamento y en el
viaje los retratos siguen como siempre.

## 8. Los tres retratos de ejemplo

Los tres los repasó el usuario el 2026-12-29: `N` en la nuca, `T` para lo que
sobresale de ella, y el torso tapado por la ropa sin marcar.

- **Nadin**: casco cónico alto (`E`), crin que cae por atrás desde la punta
  (`R`), visera (`V`), arriba de la cabeza (`A`), costado (`O`), nuca (`N`),
  lo que sobresale (`T`), cara y mejillas (`C`, `M`), cuello (`U`), los dos
  brazos (`D`, `I`) y el pecho solo en los bordes del cuello de la túnica (`P`).
- **Ashur**: el turbante sin marcar, el cono asomando arriba del turbante, la
  crin que cae por atrás, la nuca y lo que sobresale por debajo del turbante,
  el costado, la cara con las mejillas, el cuello y los bordes de la túnica.
- **Rashak**: las orejas sin marcar, para que salgan por encima del casco; una
  crin parada arriba, sin extensión; arriba de la cabeza, visera, nuca, lo que
  sobresale, costado, cara y mejillas; el cuello, y el pecho y los dos brazos
  enteros, porque no tiene túnica.

## 9. Decisiones

1. ~~**La `N`.** ¿«Tapado por la ropa»?~~ **Resuelta:** la `N` es la nuca; el
   usuario la había leído «nunca». La `T` es lo que sobresale de la nuca, para
   que cada casco elija tenerlo o no.
2. **Qué partes tiene cada casco.** Al usuario le pareció bien que la forma la
   dé lo marcado, pero **cada pieza elige qué partes usa**: un casco ligero
   puede no usar la extensión de arriba, que queda para uno pesado. Propuesta
   para los dos de hoy *(agregado mío)*:
   - abierto (ligero): arriba, costado, nuca, lo que sobresale, mejillas,
     visera ~~y crin~~; sin extensión de arriba ni crin (al implementar: la
     crin quedaba flotando sin el cono);
   - cerrado (pesado): todo, también la extensión y la cara, con una ranura
     oscura a la altura del ojo, donde se ve el ojo y su parpadeo.

   Con culturas, cada una elegirá qué partes tienen sus cascos.
3. **El color de la crin:** el secundario del personaje (aprobado).
4. **Las armas del cinturón:** no se dibujan; en el montaje dejan la mesa y
   nada más (usuario).

## 10. Fuera de alcance

- Las formas de casco según la cultura (no hay culturas todavía).
- La coraza romana con músculos, si la griega alcanza.
- Los modos de gráficos alternativos (fuente y ASCII): sus retratos no traen la
  grilla, así que quedan sin casco ni armadura.
- Los retratos reflejados (los interlocutores mirando al grupo): el mapa del
  cuerpo se reflejaría con ellos.
