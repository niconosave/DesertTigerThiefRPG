# Componer retratos por receta

Ejecutá estos comandos desde la raíz del repositorio. El modo por lotes usa
las mismas piezas, colores y sombras que la interfaz de terminal.

| Comando después de `cargo run -q -p ascii-art-editor --` | Resultado |
| --- | --- |
| `--listar-formas` | Lista pincel, identificador, tamaño nativo y nombre visible. |
| `--componer RECETA.json PROYECTO.ascii.ron` | Crea un proyecto editable. Elegí un nombre de salida nuevo para cada iteración. |
| `--exportar PROYECTO.ascii.ron VISTA.ansi` | Genera una vista con los colores finales. Podés verla con `cat VISTA.ansi` en una terminal UTF-8 o abrirla con el editor. |
| `PROYECTO.ascii.ron` | Abre el proyecto editable en la terminal. |
| `--exportar-actor PROYECTO.ascii.ron ACTOR.ron` | Actualiza el retrato base del actor existente y conserva su ficha, expresiones y parpadeo. |

Usá `--listar-formas` para elegir identificadores en la instalación actual.
Un identificador es el nombre de la plantilla sin carpeta ni extensión.
Las coordenadas empiezan en cero en la esquina superior izquierda.
Cada pieza se dibuja encima de las anteriores. Para comprobar encastres,
exportá una vista ANSI antes de modificar el actor. Los retratos base
del juego están en `content/base/actors/`. Si la tarea es retratar a alguien
que carece de retrato, buscá `retrato: None` y leé su ficha antes de componer.

Al exportar al actor, el editor arma también sus partes del cuerpo con las
marcas de cada busto y cada cabeza
([partes del cuerpo](partes-del-cuerpo.md)).

## Campos

- `ancho` y `alto` definen el lienzo, entre 1 y 200 celdas por eje.
- `piezas` contiene al menos una pieza, en orden de atrás hacia adelante.
  Cada pieza requiere `pincel`, `forma`, `x` e `y`. Los pinceles del
  catálogo son `Busto`, `Cabeza`, `Pelo` y `Sombrero`.
- `ancho` y `alto` en una pieza son opcionales. Se usa el tamaño nativo
  por eje cuando se omite. La caja debe caber en el lienzo.
- `color` cambia el color principal y `cuello` cambia el de la piel del
  cuello del busto. Admiten RGB hexadecimal, por ejemplo `#bc8a67`, o
  nombres ANSI de la terminal, como `magentaClaro`. Los 16 nombres son
  `negro`, `rojo`, `verde`, `amarillo`, `azul`, `magenta`, `cian`,
  `gris`, `grisOscuro`, `rojoClaro`, `verdeClaro`, `amarilloClaro`,
  `azulClaro`, `magentaClaro`, `cianClaro` y `blanco`.
- `sombras` es opcional. Cada entrada requiere `x`, `y` e `intensidad`
  de 0 a 100. Las coordenadas son relativas a la pieza ya redimensionada.
  `ancho` y `alto` valen 1 por defecto. La última entrada gana donde se
  superponen. El proyecto conserva las sombras como retoques editables.

## Ejemplo del Cazador Amigable

```json
{
  "ancho": 24,
  "alto": 14,
  "piezas": [
    {"pincel":"Busto","forma":"capa-de-piel","x":3,"y":8,"color":"#65503a","cuello":"#bc8a67",
     "sombras":[{"x":0,"y":5,"ancho":4,"intensidad":20},{"x":14,"y":5,"ancho":4,"intensidad":18}]},
    {"pincel":"Cabeza","forma":"humano","x":6,"y":2,"color":"#bc8a67"},
    {"pincel":"Pelo","forma":"recogido-con-cinta","x":6,"y":1,"color":"#54392c",
     "sombras":[{"x":1,"y":6,"alto":2,"intensidad":18}]}
  ]
}
```
