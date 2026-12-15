# Plan: ciudad con relieve

| Campo | Valor |
|---|---|
| ID | PLAN-2026-075 |
| Estado | Completado |
| Creado | 2026-12-14 |
| Actualizado | 2026-12-15 |

## Resultado buscado

La ciudad deja de ser plana y de casas chicas. El barrio viejo tiene
calles chuecas trazadas primero y casas más grandes, pegadas, con techos que
son terrazas por las que se camina. Puede estar en hasta 3 niveles, unidos
por escaleras con giros, y su orilla quebrada tiene un muelle que rodea casas
sobre pilotes. El barrio nuevo, a la manera de Atenas, tiene calles anchas
y empedradas entre manzanas de dos hileras de lotes: casas sueltas de todos
los tamaños, una al lado de la otra con un pasillo entre ellas, con el
jardín en el fondo (algunos con tapia y pileta), casonas que cruzan la
manzana, una plaza grande con fuente y casas con tienda, placitas entre las
casas, y un amarradero de piedra con varadero. Se puede pelear dentro de
las casas y por los techos.

## Referencias

- Hoja de ruta, etapa 12: [generacion-de-escenarios.md](../generacion-de-escenarios.md#12-ciudad-con-relieve).
- Diseño, 4.1, «Ciudad con relieve».
- Contrato 15, 4.5, bloque «Plan 075».
- Plan anterior de la ciudad: [PLAN-2026-070](../completados/2026-12-13-70-ciudad.md).

## Decisiones del usuario (2026-12-13)

- Pedido después de probar la ciudad: casas muy chicas para pelear adentro y
  una ciudad sin escaleras, pisos ni terrazas.
- El tablero se agranda solo lo necesario: simular uno grande cuesta.
- Las reglas del lugar siguen (puerto en una `ciudad`, muelle en lo demás).
  Si el combate pasa en el puerto, pasa en el barrio viejo.
- Trepar, saltar y los barcos dibujados quedan fuera.

## Decisiones del usuario (2026-12-14)

Aprobó las propuestas del contrato, con estos cambios:

- **Agua agregada:** cuando el lugar le suma agua a un escenario, el agua
  es de 8 a 10 casillas más ancha y el tablero crece para que la tierra no
  se achique. Vale para todas las recetas que agregan agua.
- **Orilla:** nunca siempre una franja recta. En el barrio viejo, construido
  en rocas y riscos, tiene más giros; en el barrio nuevo es más pareja. El
  tablero crece para que entre esa forma.
- **Techos:** un nivel de terreno mide lo mismo que un piso, pero los techos
  no quedan todos unidos. Las casas pegadas forman hileras cortas, y
  recorrer el barrio por los techos va a pedir trepar y saltar cuando
  existan.
- Siguen como se propusieron: las medidas de la tierra, toda casa del
  barrio viejo con terraza y 1 de cada 3 con un piso más, jardines
  abiertos, y el palacio y el gran puerto con el mismo método de calles
  primero, sin relieve ni pisos.

## Decisiones del usuario (2026-12-14, barrio nuevo)

Después de probar la primera versión del barrio nuevo (pasos 7 y 8):

- Funciona, pero no llega al nivel del barrio viejo: entre una casa y otra
  hay tanto lugar que parece que hay calles entre cada casa. Se pidió
  trazar primero las calles y llenar lo demás, como en el barrio viejo.
- Casas de todos los tamaños, desde chicas hasta bastante grandes; alguna
  puede tener una pileta, a veces honda y a veces baja.
- Jardines de distinto ancho, y algunos protegidos por una tapia.
- Obras públicas: una placita, una fuente, bancos.
- Comercio: la gente con dinero no va a comprar al barrio viejo.
- Lo trabajoso, para más adelante: se dejan el patio interior y la galería
  techada de la plaza.
- La gente que anda por la calle va en un plan aparte (PLAN-2026-078, a
  crear), con un comportamiento simple. Antes va otro (PLAN-2026-077, a
  crear): que nadie vigile al grupo sin una razón.
- Primero la documentación; el código, cuando la apruebe.

## Decisiones del usuario (2026-12-14, tercera vuelta del barrio nuevo)

Después de probar la segunda vuelta (pasos 7b y 7c):

- Mejoró bastante, pero sigue vacío: más que una ciudad, parece un espacio
  abierto con casas. El tablero es chico comparado con el del barrio viejo.
- No se ve dónde hay calle: el piso es todo del mismo color, y las casas no
  están tan cerca como para deducirlo, como en el barrio viejo. Propuso
  marcar las calles para que se vea su trazado, y que eso muestre que
  están pavimentadas.
- Referencia: un mapa de Atenas del siglo XIX. Atenas era muy
  desarrollada, casi todo barrio nuevo: había casas grandes, pero se usaba
  bien el lugar, con las casas una al lado de la otra, sin compartir
  paredes.
- Las casas le gustan como salieron y no quiere perderlas. El problema es
  el jardín alrededor, que ocupa mucho lugar. En muchas casas el jardín
  estaba en el fondo: el lote era mitad casa y mitad jardín.
- Las casonas tienen que seguir.
- Las plazas no tienen que ser muy raras: plazas grandes y plazas chicas.
  Con muchas casas en una manzana, lo que queda es un espacio chico entre
  las casas, y ahí va una plaza.
- Sobre el empedrado: el cuadriculado del piso es una técnica para que se
  entienda la altura, y tiene que quedar como está. Más adelante habría
  que tener materiales de piso; por ahora no quiere algo que cambie mucho
  lo que ya funciona. Propuso algo simple y fácil de poner, que no llame
  la atención: un carácter como una línea que marque los bordes de la
  calle.
- Se propuso una textura en cada casilla de calle, con una capa nueva del
  plano a la terminal, y una línea solo donde la calle toca un jardín. El
  usuario descartó la capa nueva, porque es mucho trabajo para algo que no
  se sabe si va a quedar, y pidió la línea en todo el límite de la calle,
  no solo junto a los jardines: un cordón.
- Primero la documentación; el código, cuando la apruebe.

## Decisiones del usuario (2026-12-14, después de la tercera vuelta)

- Mucho mejor: con el cordón se entiende dónde están las calles, está
  mejor distribuido y hacía falta el lugar extra.
- Hay demasiados jardines y eso confunde dónde empieza y termina cada
  terreno. Es una ciudad, densa, a menudo amurallada: más o menos la mitad
  de las casas con jardín. Las casonas, siempre con jardín.
- Se aceptó la propuesta: en los lotes sin jardín la casa se alarga hacia
  el fondo con una construcción baja (cuarto de servicio, depósito o
  taller) y queda, a lo sumo, un patio chico.
- Quedan para más adelante, sin urgencia: el fondo gris de los árboles (se
  dibujan como un obstáculo alto, igual que una pared), el dibujo de la
  puerta vertical (el usuario lo pensó para la puerta de pared
  horizontal) y distinguir a simple vista una tienda de una casa.

## Decisiones del usuario (2026-12-14, reglas del lugar)

- El escenario tiene que corresponder primero a lo que hay en el lugar:
  si no hay puerto, no aparece aunque el blanco sea marinero; un vecino
  rico en un pueblo no hace aparecer un barrio nuevo. Después, según a
  quién se ataca, se elige dónde pasa entre lo que hay.
- Los lugares muy chicos no tienen gobernante: la casa grande intermedia
  queda para más adelante.
- Un lugar costero sin puerto ni muelle muestra la orilla, sin amarre.

## Alcance

### Incluido

- Barrio viejo: relieve, calles primero, casas pegadas, pisos, terrazas,
  orilla quebrada, casas sobre pilotes, muelle que las rodea; el puerto
  sobre la orilla quebrada.
- Barrio nuevo: tierra más grande; calles anchas y empedradas; meseta
  opcional, con la barranca en el fondo de una manzana; manzanas de dos
  hileras de lotes espalda con espalda, y medias manzanas en los bordes;
  casas sueltas de tres tamaños, una al lado de la otra con un pasillo,
  con portón, puerta de servicio y el jardín en el fondo; cercos entre
  jardines, tapias y piletas; casonas que cruzan la manzana; plaza grande
  con fuente, bancos y casas con tienda; de 1 a 3 placitas entre las
  casas; árboles y faroles; amarradero, varadero o muelle chico.
- El adorno `Fuente` y el uso `Tienda`.
- La regla del barrio para la gente del mar en una ciudad con puerto.
- El agua agregada agranda el tablero en las calles, el palacio y el
  bosque con río.
- El uso `Jardin` y los muebles de las piezas nuevas (plan 073).

### No incluido

- Casas con patio interior y galería techada en la plaza del barrio nuevo.
- Vigilar con razón y la gente que anda por la calle: las dos van juntas en
  el PLAN-2026-077, que absorbió al 078.
- Trepar y saltar entre terrazas de distinta altura.
- Barcos a los que se pueda subir.
- La muralla de la ciudad (`fortificado`).
- Materiales de piso: el empedrado se marca con un cordón, un adorno de
  suelo, sin cambiar el piso.

## Precondiciones

- PLAN-2026-073 (adornos) completado.
- El usuario aprobó las propuestas del contrato.

## Pasos

1. [x] Contrato: bloque «Plan 075» en 4.5.
2. [x] Revisión del usuario de las propuestas (2026-12-14).
2b. [x] Agua agregada: el agua de las calles y del palacio, más ancha; el
   tablero crece con el agua en las calles, el palacio y el bosque con río.
3. [x] Barrio viejo: relieve en mesetas de borde quebrado y calles primero,
   con escaleras con giros en los bordes de las mesetas.
4. [x] Barrio viejo: casas en lo que queda, en hileras cortas que
   comparten paredes, con piezas y una o dos puertas.
5. [x] Pisos y terrazas: techos que se pisan, escaleras interiores y
   exteriores, terrazas unidas solo dentro de una hilera.
6. [x] Orilla quebrada del barrio viejo: L o zigzag, casas sobre pilotes,
   pasarela del muelle; el puerto sobre esa orilla.
6b. [x] Bahía: tercera forma de la orilla, con el barrio en L alrededor
   del agua (pedido del usuario, 2026-12-14).
7. [x] Barrio nuevo: calles anchas, meseta opcional, casas sueltas con
   jardín, portón y puerta de servicio.
7b. [x] Barrio nuevo, segunda vuelta (pedido del usuario, 2026-12-14):
   manzanas partidas en lotes, casas chica, mediana y casona al frente del
   lote, tapias y piletas.
7c. [x] Barrio nuevo: plaza con fuente y bancos, casas con tienda,
   placita, árboles y faroles; el adorno `Fuente` y el uso `Tienda`.
7d. [x] Barrio nuevo, tercera vuelta (pedido del usuario, 2026-12-14):
   tierra más grande, manzanas de dos hileras y medias manzanas, casas una
   al lado de la otra con pasillo y jardín en el fondo, cercos, casona que
   cruza la manzana, plaza grande, de 1 a 3 placitas, barranca en el fondo
   de una manzana.
7e. [x] Cordón: una línea en todo el límite de las calles, la plaza y las
   placitas del barrio nuevo, con dos adornos de suelo (horizontal y
   vertical) que dibuja el usuario y `adorno_si_libre`.
7f. [x] Barrio nuevo: más o menos la mitad de los lotes sin jardín, con
   la casa alargada hacia el fondo y, a lo sumo, un patio chico.
8. [x] Orilla pareja del barrio nuevo, con amarradero, varadero o muelle
   chico.
9. [x] Primero el lugar, después a quién se ataca: el amarre sale de
   `puerto` o `muelle` (sin ninguno, la orilla sola); la gente del mar
   queda en el barrio viejo junto al amarre, si lo hay (diseño, 4.1).
9b. [x] Palacio y gran puerto con el `levantar` nuevo (contrato, 4.15 ter).
10. [x] Pruebas básicas: cada barrio se genera con cualquier semilla, todo
    lo pisable se alcanza desde la entrada y se llega a una terraza.
11. [x] Prueba jugable del usuario, con el menú de desarrollo.

## Verificación

- [x] `cargo test` en el core y la app sin fallas nuevas.
- [x] `cargo clippy` sin advertencias nuevas.
- [x] Prueba jugable del usuario.
- [x] Se cumplieron los controles y la definición de terminado de
      `docs/metodologia-desarrollo.md`.

## Riesgos y decisiones operativas

- Tablero más grande y más alto, y más grande todavía con agua: hay que
  vigilar el tiempo de simulación (ver la lentitud del combate, pendiente).
  El agua honda no se recorre, pero sus casillas igual cuentan.
- Las terrazas y las casas con dos puertas abren caminos nuevos: el análisis
  puede poner puestos en sitios raros. Se mira en la prueba jugable.
- Con techos, la IA tiene que subir escaleras para buscar. Ya lo hace
  desde el plan 072, pero no se persiguen problemas de IA en este plan.
- Calles trazadas primero pueden dejar pedazos sin casas o casas sin calle
  al lado: esos pedazos quedan macizos, como en el plan 070.

Esta sección no puede crear reglas de juego ni decisiones técnicas. Si durante
la ejecución aparece una, se actualiza y aprueba primero su documento canónico;
el plan solo registra el enlace y el efecto sobre el trabajo.

## Resultado de la implementación

- Fecha de finalización: 2026-12-15.
- Resultado: el barrio viejo con mesetas, calles trazadas primero, casas
  pegadas con pisos y terrazas, y la orilla quebrada con casas sobre
  pilotes; el barrio nuevo con manzanas de lotes, casas sueltas con
  jardín, casonas, plaza con fuente, tiendas, placitas y la orilla pareja;
  el amarre según el lugar; el palacio y el gran puerto con los barrios
  nuevos.
- Verificaciones ejecutadas: `cargo test --release` en el core y la app,
  sin fallas nuevas (siguen las 7 del core y la 1 de la app, de antes);
  `cargo clippy` sin avisos nuevos; las pruebas jugables del usuario, con
  el menú de desarrollo, a lo largo de los planes 075 a 080 (confirmado el
  2026-12-15).
- Desviaciones respecto del plan: el paso 10 quedó en las pruebas que ya
  había, adaptadas: `las_calles_se_generan_con_cualquier_semilla` y
  `el_palacio_tiene_tres_entradas_y_tres_niveles` generan los dos barrios
  con 48 semillas por ambiente y comprueban la geometría, que se llega a
  la plaza (en el palacio, a la sala de honor, al tesoro y al cautiverio)
  y, en el barrio viejo, a algo en alto. No se comprueba que se alcance
  todo lo pisable, sino esos lugares (pruebas solo críticas).
- Trabajo posterior: el río en la ciudad
  ([PLAN-2026-076](./2026-12-15-76-rio-en-la-ciudad.md), terminado) y el
  gran puerto de río, sin plan todavía.
