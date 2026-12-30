# Editor ASCII

Desde la raíz del repositorio:

```sh
cargo run -p ascii-art-editor -- mi-escena.ascii.ron
```

Si el archivo existe, el editor lo abre. Si todavía no existe, empieza con
un lienzo de retrato vacío de 24 × 14 celdas. **F2** abre el diálogo para crear
un proyecto nuevo.
Con **← / →** elegís el tipo de lienzo y con **Tab** recorrés el ancho, el alto
y la ruta de guardado. **Enter** crea el lienzo y **Esc** vuelve al editor.
El tamaño sugerido para retratos es de 24 × 14 celdas, como el retrato de Ashur.

Al abrir el editor, los pinceles están a la izquierda y las capas encima del color, a la derecha.

Para componer un busto de perfil, colocá **Busto** con **3** y **Cabeza** con **4**, apretando **Espacio** después de cada elección. Asigná **Pelo** a una ranura desde el panel para agregarlo.

| Control | Acción |
|---|---|
| **N** | Mantené la tecla apretada para consultar la guía y soltala para volver al lienzo. Usá **↑ / ↓** para recorrerla. En terminales que solo informan pulsaciones, **N** abre y cierra la guía. |
| **1 / 2 / 3 / 4** | Elige una ranura de pincel. Al abrir el editor contienen Puntero, PincelColor, Busto y Cabeza. El número aparece al lado del nombre de cada pincel asignado. |
| **F3** | Abre o cierra el panel de pinceles. Hacé clic en un pincel para asignarlo a la ranura activa. Usá la rueda o la barra lateral para recorrer la lista. |
| **Espacio** | Coloca el pincel de la ranura activa. |
| **F** | Activa el gotero de glifo en los modos con color (no funciona con **PincelSombra** ni **PincelArrastre**). |
| **Tab / Mayús+Tab / clic** | Selecciona una pieza. |
| **WASD / flechas** | Con PincelGlifo o PincelColor y su panel abierto, recorren la cuadrícula de glifos o la paleta de color. Con los demás pinceles, mueven la pieza o el cursor. |
| **E** | Activa o cancela el último modo de gotero usado. |
| **R** | Selecciona **Sin fondo** con PincelColor o PincelGlifo. |
| **Arrastrar una esquina**, **− / +**, **[ / ]** | Cambia el ancho y el alto. En piezas chicas como los ojos, arrastrá una esquina con el botón derecho para cambiar el tamaño. El botón izquierdo las mueve. |
| **Arrastrar Forma** | Recorre las variantes de la pieza seleccionada. En la casa cambia el techo. **T** también avanza una variante. |
| **Nariz** | Hacé clic o arrastrá la etiqueta para recorrer los perfiles de partida y **Sin dibujo**. |
| **Arrastrar +** | El tirador amarillo junto a **Nariz** selecciona un glifo según la coordenada. En la nariz corta, bajar un paso cambia `▀` a `🭏`. Desde ahí, un paso a la derecha elige `█`. |
| **Arrastrar ↔** | Mueve la nariz o el bigote en ambos ejes. |
| **Bigote / Barba** | La etiqueta **Bigote** alterna entre sin bigote, mitad inferior y mitad superior. Arrastrá su **+** hacia la izquierda para alargar la punta y hacia arriba o abajo para curvarla. La etiqueta **Barba** alterna entre tres estilos y la opción sin barba. En la barba frondosa, arrastrá **+** hacia la derecha para extenderla hacia delante y hacia abajo para alargarla. |
| **Arrastrar Ojos** | Cambia el carácter de la pupila. Arrastrá el **+** de **Ojos** para mover el ojo dentro de la cara. El ojo conserva sus dos caracteres al redimensionar la cabeza. |
| **Clic en Malla** | Pone o quita la cofia de la cabeza humana seleccionada. Podés poner el pelo en una capa superior para cubrirla. |
| **B** | Alterna entre los dos colores predefinidos de la pieza y reemplaza su color personalizado. En la casa cambia el material del techo. |
| **C** | Abre o cierra el selector con una paleta de 128 muestras, deslizadores RGB y un campo para códigos como `#7B426F`. Podés usar el mouse o **Tab**, **WASD** o las flechas. Con **Espacio** o un clic podés alternar entre ropa y cuello en el busto, y entre piel y pupila en la cabeza. Los cambios se aplican al instante. **Enter** devuelve el foco al lienzo y **Esc** cierra el panel cuando tiene el foco. |
| **V** | Alterna el tamaño de las ventanas de la casa. |
| **X** | Abre o cierra el panel de capas. Las piezas del frente aparecen arriba. Hacé clic en una capa o usá la rueda para cambiar la selección. |
| **RePág / AvPág** | Adelanta o atrasa una capa. |
| **Ctrl+Z / Ctrl+Shift+Z** | Deshace o rehace cambios en el proyecto abierto. Cada arrastre cuenta como un solo cambio. |
| **Q / Supr** | Elimina la pieza seleccionada. |
| **Ctrl+G** | Abre el diálogo para guardar el proyecto editable. |
| **Ctrl+E** | Exporta el dibujo. Si abriste un actor, propone actualizar su retrato base. Con bustos y cabezas, arma también sus partes del cuerpo ([detalle](docs/partes-del-cuerpo.md)). |
| **Ctrl+Mayús+E** | Exporta un retrato a un archivo de actor RON nuevo o existente. |
| **Esc** | Sale. Pide confirmación si hay cambios sin guardar o un historial de edición. |

La lista muestra el **Puntero** en cian, los pinceles que modifican piezas en amarillo y los que las crean en verde.

Asigná **Puntero** a una ranura para seleccionar piezas con un clic o deseleccionar
con un clic en un espacio vacío. Podés arrastrar la pieza seleccionada para moverla
y usar sus tiradores de tamaño y controles de edición. Podés reservar otra ranura para **PincelColor**
y alternar entre los dos con las teclas numéricas.

Elegí **PincelColor** en la lista de pinceles para pintar sobre una pieza. Seleccionala con
**Mayús+clic**, **Tab** o el panel de capas. En la paleta, usá clic izquierdo para
elegir el color del glifo y clic derecho para elegir el fondo. Pintá con clic
izquierdo o arrastrá sobre el dibujo. Hacé clic derecho o arrastrá con ese botón para borrar
los retoques de glifo y fondo. Solo se pintan los canales que elegiste.
La última fila de la paleta contiene los 16 colores de la terminal. Llegá
con **Fin**, las flechas o la rueda. Estos colores siguen el tema de la
terminal y se conservan como referencias en los archivos RON y ANSI.
Los retoques se guardan con la pieza, acompañan su tamaño y aparecen en la
exportación. Cada trazo se puede deshacer de una vez.

**PincelGlifo** cambia los glifos de una pieza. Elegí un símbolo en **Unicode**
o **ASCII** y pintá con clic izquierdo. La rueda recorre el catálogo. **␠** inserta
un espacio, que podés combinar con un fondo de color. Los dingbats están al final
de Unicode en rojo y su apariencia depende de la fuente de la terminal. En **Color**
podés preparar también un color de glifo con clic izquierdo y de fondo con clic
derecho. El botón **[−]** limpia los colores del pincel para seguir pintando
solo caracteres. Para pintar un espacio transparente, seleccioná **␠** y luego
**Sin fondo** en la pestaña **Color**. Un clic derecho sobre el lienzo restaura
el carácter de base.

**Glifos** usa el mismo selector para dibujar en una capa transparente sobre
todo el lienzo. Podés pintar con clic izquierdo o arrastrar incluso con el
lienzo vacío. El botón derecho borra el trazo de esta capa y descubre lo que
hay debajo. Para tapar un glifo existente con un espacio, elegí **␠** y
apretá **R** si también querés quitar el fondo. La capa se guarda con el
proyecto y aparece al exportar o guardar un ANSI.

En la fila **Gotero** del panel de color, **[A]** copia el color del glifo y
**[■]** el color del fondo al canal activo. **[▣]** copia cada color a su
canal. Elegí uno y hacé clic sobre el lienzo para tomar la muestra. **E**
activa el último modo usado y arranca con **[A]**; **F** activa directamente
**[A]** en los modos con color (con **PincelSombra** o **PincelArrastre** no
hace nada). Para cancelar, usá **E**, **Esc** o clic derecho sobre el lienzo.

Hacé clic en **[?]** o apretá **?** para activar la ayuda. El siguiente clic
explica el control en el pie del editor.

**PincelArrastre** copia el color de glifo y fondo visibles en el primer clic
sobre el lienzo. Mantené apretado el botón izquierdo y arrastrá para pintar
esos colores sobre la pieza seleccionada. El origen puede estar en otra pieza
o en una capa superior. El botón derecho borra retoques de color.

**PincelSombra** aplica una intensidad de 0 a 100 a la pieza seleccionada.
Ajustala con la barra o con la rueda sobre el panel. En modo **Fijo**, el botón
izquierdo fija el nivel y el derecho borra la sombra. En **Incremental**,
el izquierdo suma y el derecho resta. Si dos partes del mismo trazo se
superponen, la celda recibe el aporte más fuerte de ese trazo.

Elegí **Punto** o **Círculo** en el panel. **Radio** determina el tamaño del
círculo en celdas del lienzo y **Borde** controla cuánta intensidad conservan
las celdas alejadas del centro. La vista previa muestra la huella con tramas.
La capa `sombras` se aplica
después de los retoques y acompaña el redimensionado de la pieza. Las
superficies sólidas usan tramas y los demás glifos se oscurecen conservando
su forma hasta llegar al bloque negro en 100.

El proyecto guarda los glifos retocados en `caracteres` y los colores en
`retoques`. Ambas capas usan las coordenadas originales de la pieza y se
aplican al exportarla.

El pincel **Sombrero** incluye el turbante, la corona de Zahrim y el casco con penacho. Usá **Forma**
para alternarlos y colocá la pieza en una capa encima de la cabeza o el pelo.
La cabeza y el busto de Zahrim están disponibles por separado en **Cabeza** y **Busto**.

Las etiquetas azules aparecen al seleccionar una pieza. Arrastralas hacia arriba
o abajo para probar variantes. Al soltar, la etiqueta vuelve a su lugar y la
variante elegida queda aplicada.

La ropa obtiene un acento complementario de su color base. La piel y el pelo
calculan luces y sombras a partir del tono elegido. La cabeza humana incluye
una pupila `o`, `O` o `)`. La variante **Tigre** usa `)` y fuerza
**Sin dibujo** para conservar el hocico de Bandido.

En un lienzo de 24 × 14, las piezas se colocan alineadas al agregarlas en el
orden **Busto**, **Cabeza**, **Pelo**, con **Espacio** después de seleccionar cada pincel. Con **Forma** elegí las variantes de cada referencia.

| Referencia | Torso | Cabeza | Pelo o tocado |
|---|---|---|---|
| Hombre (man.dur) | Remera | Rostro humano | Corto suelto |
| Príncipe (principe.dur) | Cuello de cota de malla | Rostro humano | Turbante |
| Mujer (woman.dur) | Busto de mujer | Rostro de mujer | Largo de mujer |

Para continuar la cofia por el cuello, seleccioná **Cuello de cota de malla**
en el torso. La cabeza y el pelo se pueden combinar con cualquier torso.

Al abrir un proyecto de la versión anterior, los ojos colocados sobre una
cabeza se incorporan a ella y conservan la forma de la pupila y el color.

Los lienzos de tipo **Retrato** exportan el campo `retrato: Some(...),` para
reemplazar el campo `retrato` del archivo RON de un actor. Los de tipo **Lugar**
exportan el campo `arte: Some(...),` para el RON de un lugar. El fragmento del
retrato contiene la imagen base. Las piezas individuales quedan en el proyecto
editable.

También se puede exportar un proyecto guardado sin abrir el editor:

```sh
cargo run -p ascii-art-editor -- --exportar mi-escena.ascii.ron salida.ron
```


## Editar y agregar formas

Las plantillas de `formas/` tienen archivos `.ansi` en UTF-8 con colores RGB
de 24 bits para glifo y fondo. Abrí uno con **Ctrl+A**, dibujá en cualquier
casilla con **Glifos** y guardalo con **Ctrl+G**. Los cambios
se incorporan a la plantilla al reiniciar el editor. La versión de DurDraw
usada para los `.dur` trabaja con paletas indexadas y su modo de 256 colores
usa un solo fondo. Usá este editor o uno compatible con ANSI RGB para ver y
editar ambos colores. Los `.dur` anteriores siguen disponibles como respaldo.

Para dibujar una forma nueva en un lienzo editable vacío desde la raíz del proyecto:

```sh
cargo run -p ascii-art-editor -- --nueva-forma 16 8 tools/ascii-art-editor/formas/sombreros/mi-sombrero.ansi
```

También podés exportar un lienzo existente con **Ctrl+E** y escribir la
extensión `.ansi` o `.ans`. Guardá el archivo en `formas/bustos/`,
`formas/caras/`, `formas/pelos/` o `formas/sombreros/`, según el pincel.
Cuando vuelvas a abrir el editor, la forma aparecerá al final de **Forma**,
en orden alfabético y con el nombre tomado del archivo. Los proyectos
referencian las formas nuevas por ese nombre. Conservá el nombre y la
carpeta si ya usaste una forma en un proyecto.

Si hay archivos con el mismo nombre, se usa primero `.ansi`, después `.ans`
y, para las plantillas originales, el `.dur` de respaldo. Para usar otra
carpeta de plantillas, iniciá el editor con `ASCII_EDITOR_FORMAS` apuntando ahí.


Para componer retratos por comandos, consultá la [guía de recetas](docs/recetas-retrato.md).

## Guardar y exportar

### Retratos de actores RON

Abrí un archivo de `content/base/actors/` con **Ctrl+A** o pasá su ruta al
editor. El retrato base aparece como una pieza independiente llamada
**Retrato de actor**. Podés retocarla con **PincelGlifo** o dibujar sobre ella
con **Glifos**. El archivo editable `.ascii.ron` conserva el actor de origen
para usarlo al exportar una copia.

- **Ctrl+G** guarda en el formato del archivo abierto. Para seguir editando
  por capas, usá un nombre terminado en `.ascii.ron`.
- **Ctrl+E** propone el archivo de actor abierto. **Ctrl+Mayús+E** permite
  elegir cualquier actor `.ron` aunque el lienzo haya empezado en blanco.
- Si el actor de destino ya existe, el editor lee sus datos al guardar.
  Verifica el formato de actor al abrir y antes de escribir. Un lugar u
  otro documento RON ajeno al editor se rechaza como destino.
  Actualiza el retrato base y agrega las claves de color necesarias a la
  paleta. Conserva las expresiones, el parpadeo y los datos del actor. Si el
  nuevo dibujo es más chico, rellena la base con espacio transparente para
  conservar las coordenadas de las capas existentes.
- Si el destino es nuevo, se copia el actor de origen cuando está
  disponible. La copia conserva su clave original. Desde un lienzo sin
  actor de origen, un nombre como `guardia_del_puerto.ron` crea la ficha con
  esa clave, sin relaciones ni características y fuera del escenario.
  Para incorporarla al mundo, agregá la clave a la lista de actores del
  contenido y completá los datos que correspondan.

También podés exportar directamente desde un proyecto guardado.

```sh
cargo run -p ascii-art-editor -- --exportar-actor mi-retrato.ascii.ron content/base/actors/guardia_del_puerto.ron
```

### Proyectos y archivos ANSI

**Ctrl+A** abre el buscador de archivos. La lista muestra carpetas, archivos
`.ron` y formas ANSI. Seleccioná un archivo con un clic o con las flechas
y abrilo con **Enter**. También podés escribir
su nombre. Si el lienzo actual tiene cambios o historial, el editor pide
confirmación antes de reemplazarlo.

Al seleccionar un archivo compatible en el diálogo, la vista previa muestra
su arte a la derecha si hay espacio en la terminal. Esto también funciona al
elegir un archivo existente como destino.

**Ctrl+G** guarda el archivo abierto y **Ctrl+E** exporta el dibujo. En ambos
diálogos podés escribir el nombre y navegar por la lista de carpetas.
**Tab** alterna entre la lista y el nombre. En la lista, **↑ / ↓** eligen una
carpeta, **Enter** entra y **←** sube un nivel. En el nombre, **Enter**
confirma el destino. Con el mouse podés entrar a una carpeta o confirmar
con el botón del diálogo. **Esc** cancela.

Después de guardar o exportar, el editor muestra la ruta y recuerda la
carpeta para la próxima operación, incluso al reiniciar. Si ya existe un
archivo con el mismo nombre, pide confirmación antes de reemplazarlo.


Al iniciar sin indicar un archivo, el editor abre un lienzo vacío. Para abrir
un proyecto existente, pasá su ruta como argumento. En el campo **Nombre**
podés mover el cursor con las flechas o hacer clic donde querés editar. Si
omitís la extensión, se completa según el destino del archivo.


Al seleccionar una cabeza, el panel de color ofrece los canales de ojos,
bigote y barba, además de piel o pelaje. Si hay un peinado superpuesto a
la cabeza, también muestra **Pelo** para editar el color de esa pieza.


Los canales de color de la cabeza aparecen como iconos. El nombre de la
parte activa se muestra al lado de los botones.
