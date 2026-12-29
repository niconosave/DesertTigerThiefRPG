# Plan: los personajes mueven la boca, tienen voz y color propio

| Campo | Valor |
|---|---|
| ID | PLAN-2026-104 |
| Estado | Completado |
| Creado | 2026-12-28 |
| Actualizado | 2026-12-28 |

## Resultado buscado

Cuando alguien habla en un diálogo:

- su retrato mueve la boca mientras dura la frase;
- se oye un ruido de voz propio de ese personaje, para reconocer quién habla
  sin leer el nombre;
- el texto del subtítulo sale en el color de ese personaje.

## Referencias

- El pestañeo de los retratos (`parpadeo` en los `.ron` de
  `assets/terminal/alternativos/ascii/actors/`), que es el modelo de la boca.
- Los subtítulos del [PLAN-2026-103](./2026-12-28-103-preparacion-antes-del-combate.md)
  (contrato 21, §10.1).
- Los sonidos que ya se arman por código en la terminal (el combate).

## Alcance

### Incluido

**1. La boca.** Cada retrato puede tener, al lado de `parpadeo`, una entrada
`boca` con un lugar (`origen`, como el ojo) y tres dibujitos chicos, hechos
igual que `ojo_cerrado`:

- `abierta`;
- `dientes` (apretando los dientes);
- `u` (boca chica, como la letra U).

La boca cerrada es la del retrato de siempre: no hace falta dibujarla.

Mientras la frase «se dice», la boca recorre el texto letra por letra, sin
mostrarlo (el texto se ve entero desde el principio, como ahora), unas 12
letras por segundo. Cada cuarto de segundo elige un dibujo según la letra en
la que va, con algo de azar para que no sea un bucle:

- espacio, coma o punto: boca cerrada;
- a, e, o: casi siempre `abierta`, a veces `dientes`;
- u, o al final de palabra: casi siempre `u`;
- s, z, c, t, d, i: casi siempre `dientes`;
- otras letras: cualquiera de los tres, al azar;
- si la frase está en mayúsculas o tiene «¡!» (alguien que grita):
  `abierta` mucho más seguido.

Cuando termina de recorrer el texto, la boca queda cerrada hasta la frase
siguiente. Un retrato sin `boca` no se mueve, como uno sin `parpadeo` no
pestañea.

~~**2. La voz.** Cada vez que la boca se abre (cualquiera de los tres dibujos)
suena un ruidito corto, armado por código, sin grabaciones. Cada personaje
tiene su voz: un tono (más grave o más agudo), un timbre (la forma del
sonido) y un poco de variación entre ruidito y ruidito. La voz se calcula sola
a partir del personaje, para que sea siempre la misma y distinta de las
demás. Suena solo con el sonido activado.~~

**2. La voz** (cambiada por el usuario). Cada vez que la boca se abre suena un
ruidito corto, armado por código, sin grabaciones; la calidad no importa
mucho, se hace así nomás.

- Hay unas pocas voces de base con nombre, divididas por género y raza y,
  dentro de eso, por estereotipos simples (grave, aguda...). El nombre es lo
  que el diseñador escribe en el archivo del personaje, por ejemplo
  `voz: "tigreGrave"`, en vez de un número.
- Cada personaje modifica su voz de base con un número sacado de sus datos
  (su clave), así que aunque haya pocas voces de base cada uno suena distinto,
  y siempre igual.
- Si el archivo del personaje no dice `voz`, se elige sola: según su raza
  (gente tigre, ogro o humano) y su género, y entre las de ese grupo, con el
  mismo número del personaje.
- Los personajes no tenían anotado el género. Se suma la característica
  `mujer` y se pone en las que lo son (Rima, Zulema, la madre del príncipe y
  la abuela paterna); sin ella se toma como hombre. Neshra queda sin marcar
  porque su ficha no lo dice *(agregado mío)*.
- Suena solo con el sonido activado.

Las voces de base que quedaron, con el nombre para escribir en el archivo:

| Grupo | Voces |
|---|---|
| Hombre | `hombreGrave`, `hombreMedio`, `hombreAgudo` |
| Mujer | `mujerGrave`, `mujerAguda` |
| Gente tigre, hombre | `tigreGrave`, `tigreRonco` |
| Gente tigre, mujer | `tigresaGrave`, `tigresaAguda` |
| Ogro | `ogro` |
| Niño (solo a mano) | `nino` |

El Niño Ladrón tiene `voz: Some("nino")` escrita a mano, como ejemplo
*(agregado mío)*. Para escucharlas todas hay una herramienta que graba una
frase con cada voz: `DT_SONIDOS=carpeta cargo test --release -p
desert-tiger-terminal grabar_voces -- --ignored`.

**3. Los colores.** El color principal y el secundario de cada personaje se
calculan contando los colores de su retrato: el principal es el que más se
usa y el secundario el que le sigue. No se cuentan el negro, el blanco ni los
grises, para que el resultado no sea siempre el pelo o el contorno. En el
subtítulo, el texto de quien habla sale en su color principal.

Agregado del usuario: en el archivo del personaje se pueden escribir a mano,
`colores: Some((principal: "rojo", secundario: "azul"))`, con los mismos nombres de
color que la paleta de los retratos. Si están escritos, se usan esos y no se
calculan; sirve, por ejemplo, cuando el color de la piel termina ganando. El
nombre de quien habla sale en su color secundario; el secundario también
servirá más adelante para los dibujos del personaje en el combate.
Sobre el fondo negro del subtítulo, los colores oscuros (rojo, azul,
verde...) se muestran en su versión clara para que se lean *(agregado mío)*.

### No incluido

- Mostrar el texto letra por letra.
- Dibujar las bocas: las dibuja el usuario en durdraw. Yo dejo armado el
  formato y una boca de prueba en un retrato, para poder verlo andar
  *(agregado mío)*.
- Voces grabadas o parecidas a las de otro juego: los ruidos son propios.

## Precondiciones

- El visto bueno del usuario a este documento.

## Pasos

1. [x] La boca: el formato en el retrato, el recorrido del texto y el dibujo.
2. [x] Los colores: calculados o escritos a mano; texto y nombre del subtítulo en esos colores.
3. [x] La voz: las voces de base con nombre, la característica `mujer`, la elección sola o a mano y el ruidito al ritmo de la boca.
4. [x] Cierre: pruebas críticas y documentos.

## Verificación

- En la viñeta antes del combate, el que habla mueve la boca y suena su voz;
  los demás quedan quietos.
- Dos personajes distintos suenan distinto; el mismo suena igual cada vez.
- El texto de cada uno sale en su color.

## Cierre (2026-12-28)

Probado por el usuario: «salió muy bien». Cambios durante el cierre:

- La viñeta usa el fondo de la terminal (no negro fijo) y la mesa ya no
  lleva recuadro detrás.
- El usuario dibujó las bocas de Ashur, Rashak y Nadin (reemplazan la de
  prueba) y subió los tres retratos una fila para que el subtítulo no les
  tape la cara.
- Prueba crítica nueva: la boca sigue el texto y se cierra al terminar.
  Adaptada: el alto del retrato del príncipe.

