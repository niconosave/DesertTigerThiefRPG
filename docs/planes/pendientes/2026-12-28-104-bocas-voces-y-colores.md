# Plan: los personajes mueven la boca, tienen voz y color propio

| Campo | Valor |
|---|---|
| ID | PLAN-2026-104 |
| Estado | Propuesto, espera el visto bueno |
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
- Los subtítulos del [PLAN-2026-103](../completados/2026-12-28-103-preparacion-antes-del-combate.md)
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

**2. La voz.** Cada vez que la boca se abre (cualquiera de los tres dibujos)
suena un ruidito corto, armado por código, sin grabaciones. Cada personaje
tiene su voz: un tono (más grave o más agudo), un timbre (la forma del
sonido) y un poco de variación entre ruidito y ruidito. La voz se calcula sola
a partir del personaje, para que sea siempre la misma y distinta de las
demás. Suena solo con el sonido activado.

**3. Los colores.** El color principal y el secundario de cada personaje se
calculan contando los colores de su retrato: el principal es el que más se
usa y el secundario el que le sigue. No se cuentan el negro, el blanco ni los
grises, para que el resultado no sea siempre el pelo o el contorno. En el
subtítulo, el texto de quien habla sale en su color principal.

### No incluido

- Mostrar el texto letra por letra.
- Dibujar las bocas: las dibuja el usuario en durdraw. Yo dejo armado el
  formato y una boca de prueba en un retrato, para poder verlo andar
  *(agregado mío)*.
- Voces grabadas o parecidas a las de otro juego: los ruidos son propios.

## Precondiciones

- El visto bueno del usuario a este documento.

## Pasos

1. [ ] La boca: el formato en el retrato, el recorrido del texto y el dibujo.
2. [ ] Los colores calculados y el texto del subtítulo en ese color.
3. [ ] La voz: el ruidito por personaje, al ritmo de la boca.
4. [ ] Cierre: pruebas críticas y documentos.

## Verificación

- En la viñeta antes del combate, el que habla mueve la boca y suena su voz;
  los demás quedan quietos.
- Dos personajes distintos suenan distinto; el mismo suena igual cada vez.
- El texto de cada uno sale en su color.
