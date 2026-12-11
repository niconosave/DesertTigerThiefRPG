# Propuestas de sombras para PincelSombra

El pincel guarda una intensidad de 0 a 100 por celda original de la pieza. El editor aplica la sombra después de los retoques de glifo y color. Las superficies sólidas usan `░▒▓`, los demás glifos conservan su forma y a 100 se dibuja un bloque negro. Las propuestas siguientes quedan para una prueba posterior.

## Borde con medios bloques y cuadrantes

En una superficie sólida, el glifo puede indicar qué parte de la celda toca la sombra. El color oscuro ocupa la parte dibujada del glifo y el fondo representa la parte más clara.

| La sombra entra por | Glifo de borde |
| --- | --- |
| Arriba | `▀` |
| Izquierda | `▌` |
| Esquina inferior izquierda | `▖` |
| Esquina inferior derecha | `▗` |

Este esquema muestra un borde que avanza hacia la derecha en las filas inferiores. Los puntos señalan material iluminado en el esquema. En el editor se vería ahí el color original de la superficie.

```text
▓ ▌ · · ·
▓ ▓ ▖ · ·
▓ ▓ ▓ ▌ ·
▓ ▓ ▓ ▓ ▖
```

En una celda de transición se pueden calcular ambos tonos a partir del color de la superficie, como en la trama de hoy. La proporción de la celda cubierta por el glifo permite aproximar la oscuridad solicitada. Conservar la trama `░▒▓` en el interior mantiene una textura continua. Sobre letras, ojos y otros glifos que definen un rasgo, conservar la forma y oscurecer sus colores.

## Cómo elegir la orientación

- **Dirección elegida en el pincel.** Un control indica por dónde entra la sombra. Es fácil repetir un borde con la misma orientación, por ejemplo debajo de un turbante. Habría que guardar esa dirección con la pincelada si se quieren combinar direcciones en una misma pieza.
- **Dirección inferida de las celdas vecinas.** El renderizador compara las intensidades alrededor de la celda original. Si encuentra más oscuridad a la izquierda, puede mostrar `▌`. Si el cambio es principalmente diagonal, puede elegir un cuadrante. Si las intensidades son similares, mantiene la trama actual. Esta opción reutiliza la capa `sombras` y permite probar el efecto con proyectos existentes.

Para una primera prueba de la opción automática, conviene leer las vecinas en las coordenadas originales de la pieza. Así, al ampliar el dibujo, todas las copias de una celda mantienen la orientación de su borde. Hay que mirar especialmente los bordes de la silueta. Una vecina fuera de la pieza debe poder distinguirse de una celda iluminada para evitar bordes falsos alrededor del retrato.

## Trama fina con braille

Los patrones braille ofrecen otra textura para el interior de la sombra. Como referencia visual, `⠂`, `⠒` y `⠶` muestran densidades distintas. Conviene evaluar esta opción aparte, porque la separación y el tamaño de los puntos dependen de la fuente. En algunos casos la textura puede distraer más que la trama actual.

## Primera prueba

Comparar el render actual con medios bloques y cuadrantes en los bordes usando la misma pincelada. Probar una diagonal sobre una cara o un torso y un borde horizontal debajo de un turbante. Mirar si el borde se entiende, si los ojos siguen legibles y si la sombra mantiene su forma al redimensionar la pieza. Los extremos siguen siendo 0 para el arte original y 100 para el bloque negro.
