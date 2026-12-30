# Las partes del cuerpo desde las piezas

Estado: aprobado por el usuario (2026-12-30). Viene de mejoras futuras,
«Las partes del cuerpo desde las piezas».

## Para qué

El juego viste los retratos con el equipo (casco, armadura) usando la grilla
`partes_del_cuerpo` de cada actor: una letra por carácter del retrato. Hasta
ahora se marcaba a mano. Con esto, el editor la arma sola al exportar un
retrato hecho con piezas de busto y cabeza.

Las letras son las del juego: `A` arriba de la cabeza, `O` costado, `C` cara,
`M` mejillas, `U` cuello, `P` pecho, `D` brazo derecho (adelante, a la
izquierda), `I` brazo izquierdo (atrás, a la derecha), `V` visera, `N` nuca,
`T` lo que sale de la nuca, `E` extensión de arriba, `R` crin y `.` nada.

## Las marcas de cada forma

Al lado de cada forma de busto o de cabeza va un archivo con el mismo nombre y
la extensión `.partes`: por ejemplo `formas/bustos/remera.partes` junto a
`remera.ansi`. Es la grilla de letras de la forma, una fila por línea.

Las partes en el aire (la extensión de arriba, la visera, lo que sale de la
nuca y la crin) caen fuera del dibujo de la cabeza. Para eso la grilla puede
ser más grande que la forma: la primera línea dice dónde empieza la forma
dentro de la grilla.

```
origen 3 4
...EEE.........
...
```

Sin esa línea, la grilla empieza donde empieza la forma. Una forma sin
archivo `.partes` no marca nada.

Las marcas de las formas que ya hay las hice yo; el usuario las corrige.

## Cómo se arma la grilla del actor

Al exportar a un actor (Ctrl+E o `--exportar-actor`), de atrás hacia adelante,
como se dibujan las piezas:

1. **El busto y la cabeza** ponen sus marcas. Cada marca va donde cae en el
   lienzo, con el mismo tamaño que la pieza: si la pieza está agrandada o
   achicada, las marcas cambian igual que el dibujo. Donde la pieza dibuja y
   no tiene marca, borra lo de atrás: la cabeza tapa al busto.
2. **El sombrero** borra lo que tapa: lo que está encima del equipo no se
   marca (regla del usuario: con turbante, no se marca arriba de la cabeza).
3. **El pelo y los ojos** no cambian nada: el casco va encima del pelo, y los
   ojos son parte de la cara.

**Cuándo se escribe:** solo si el retrato tiene al menos un busto o una
cabeza con marcas. Si el actor ya tenía partes del cuerpo, se reemplazan.
La grilla va con un comentario que explica las letras. Los retratos ya hechos, que el editor abre como una
sola pieza, no cambian: conservan las partes marcadas a mano.

## Pruebas

- Una pieza agrandada lleva sus marcas agrandadas.
- El sombrero borra las marcas que tapa; el pelo no.
- Un retrato abierto de un actor conserva sus partes.

## Fuera de alcance

- Editar las marcas dentro del editor (mejoras futuras).
