# Deuda técnica

Cosas que ya existen y andan mal o podrían andar mejor. Ordenadas por tema.
Revisión completa de la documentación: 2026-12-27.

## Planes sigilosos (infiltrarse, emboscar, salir en silencio)

- **El avance no cuenta un rodeo** (2026-12-27). Si para llegar al camino hay
  que rodear algo, la distancia no baja unos pulsos, vence la espera y se
  ofrece «sin paso oculto» aunque el grupo se mueva. Pasó en 1 de 10
  campamentos. No se arregla contando como avance el solo moverse, porque el
  grupo podría ir y venir para siempre. Hay que ver qué distancia se mide.
  Detalle: [contrato 20, §8.11](../tecnica/acciones/20-caminos-de-infiltracion.md).
- **El grupo se traba explorando la ciudad** antes de llegar al recinto
  (2026-12-26, se repitió el 2026-12-27). Va y viene entre calles hasta que
  aparece «sin paso oculto». Detalle:
  [contrato 14, §9](../tecnica/acciones/14-planes-con-logica-propia-y-decisiones.md).
- **Esconderse de quienes no pelean** (2026-12-15). El grupo espera mucho
  escondido de vecinos o sirvientes. Hay que repensar juntos cuándo esconderse,
  qué amenaza es un civil que avisa y cuánto se espera antes de cambiar de idea.
  Detalle: [contrato 15](../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md),
  «Deuda técnica registrada: esconderse sin que nadie que pelee pueda verlos».
- **El grupo no se entera de lo que no ve** (2026-12-27). Si algo le cierra
  un paso que cree libre, puede quedar quieto. El caso del mueble detrás de
  la ventana ya está arreglado. Detalle: [contrato 20, §8.9](../tecnica/acciones/20-caminos-de-infiltracion.md).
- **Empate a ciegas** (2026-12-09). En un robo con guardias sin disciplina, a
  veces el grupo se hace fuerte, los guardias defienden fuera de su vista,
  nadie da el primer paso y no se ofrece el empate. Salió en 2 de 54 casos.
  Hay que decidirlo con el usuario. Detalle:
  [PLAN-2026-062](../planes/completados/2026-12-09-62-participantes-deducidos.md).

- **Encerrados por una puerta que nadie pudo abrir** (2026-12-27). Si a
  todos se les acabaron los intentos con una puerta con llave, para el grupo
  vuelve a ser una pared. Si era la única salida, quedan atrapados. No hay una
  solución obvia; el usuario lo va a pensar. Detalle:
  [puertas de calle, §8](../diseno/puertas-de-calle-de-noche.md).

## Tiempo

- ~~**Dejar pasar los días no se corta con un evento** (usuario, 2026-12-31)~~.
  Resuelto el mismo día: al que espera libre, o preso, le vuelve el control cuando
  termina el evento. ~~El que espera órdenes de otro sigue esperando.~~ También al que
  espera órdenes: detrás del capítulo «El banco» pasaban doce días en tres segundos.

## Momentos de los eventos narrativos

Encontrados el 2026-12-31. Los demás límites de los momentos están en
[eventos en el mundo, §8](../diseno/eventos-en-el-mundo.md).

- ~~**Un evento que cambia el grupo en medio de un viaje termina el juego con un error.**~~
  Resuelto el mismo día: el viaje se corta ahí. Se
  ve con `Cuando: viaja entre dos lugares` y `> Nadin deja el grupo`. Tendría que avisar al
  cargar el archivo. Ningún evento de hoy lo hace.
- ~~**En «termina una acción», la fecha del mundo todavía es la del comienzo.**~~ Resuelto
  el mismo día. Un viaje del 31
  de enero al 5 de febrero mira sus condiciones de fecha con el 31 de enero.
- **Un evento que mata al jugador al empezar a acampar** terminaría el juego con un error.
  Visto al leer el código, sin probar. Ningún evento de hoy lo hace.

## Combate

- **Los defensores no salen a buscar al grupo** (2026-12-23). En los pasos
  angostos los rivales no atacaron. En la escalera se quedaron arriba. En el
  robo en el vacío nunca llegaron. Detalle:
  [PLAN-2026-094](../planes/completados/2026-12-23-94-combates-de-prueba.md), 4.3 y 6.
- **En una batalla, los dos bandos pueden quedarse esperando** (2026-12-30): el
  grupo prepara la carga una y otra vez y no carga, y enfrente nadie sale. Pasó en
  una de 37 batallas de prueba, y en una de las 20 de Nadin contra el Ahogado. El
  jugador puede retirarse; si no tiene por dónde, pierde (2026-12-31). En un combate
  común, si el grupo se retira y queda encerrado, la única opción es «Reintentar».
  También pasa en un rescate con la retirada ya pedida, y ahí el jugador no tiene
  salida (2026-12-31): `--cronica 53` y `101`, dos de 120 partidas. Después del asedio, el mismo día: 50, 73, 101 y 111 de las primeras 120; la 50, la 101 y la 111 ya se trababan justo antes de agregarlo, y la 53 ya no. Después de las órdenes, solo la 101; después de los motivos, la 57, la 70, la 101 y la 120; con la guerra por motivos, la 101 y la 116 (cambian los dados, no el combate). En la 53, Nadin está en el suelo, en la misma casilla que
  Dahran, y nadie hace nada más.
- **La batalla se corta de golpe** (usuario, 2026-12-31): termina apenas cae el que
  manda enfrente. Le falta un cierre. Por ahora no importa.
- ~~**Un rescate que no termina nunca** (2026-12-31): el grupo se retira, queda
  parado en un lugar alto y no baja.~~ Resuelto el mismo día. Eran dos causas: tres
  fallos seguidos al trepar también prohibían bajar, y al retirarse en silencio solo
  se podía trepar por el camino de infiltración. Ahora bajar siempre se puede
  intentar, y si no hay salida escondida, se van sin esconderse. Las 60 primeras
  partidas de `--cronica` terminan sin trabarse.
- **Una carga bien formada se arruinó a mitad de camino** (2026-12-23); quizá
  se quedaron sin distancia. Detalle: PLAN-2026-094, 4.3.
- **La retirada que no termina** (2026-12-23). En «8 contra 8, sin alerta»,
  con la semilla 6, el grupo queda quieto junto a la salida, con un caído
  sobre la casilla de salida. El contador de pulsos sin avance no lo detecta.
  Detalle: PLAN-2026-094, 3.4.
- **La escolta le tapa el paso a Rima en la escalera** (2026-12-17), en el
  rescate en las calles con palacio. Detalle:
  [PLAN-2026-089](../planes/completados/2026-12-16-89-combate-en-capas-etapa-5.md),
  «Pendiente: la escolta le tapa el paso a Rima».
- **Dos compañeros se quedan en el umbral** después de vencer, en el robo
  (revisión jugable de la base de encuentros). No se diagnosticó. Detalle:
  [PLAN-2026-057](../planes/pendientes/2026-11-24-57-verificar-base-de-encuentros.md).
- **Trabas que quedaron de la carga y la evacuación** (2026-12-22):
  - el grupo en «Asaltar» que explora sin moverse junto a los rivales caídos;
  - pulsos sin progreso al defenderse o resistir (campamento, semillas 4 y 20);
  - las trabas del palacio al emboscar y cargar (semillas 18 y 20);
  - la traba al salir de las calles (semillas 11 y 17 del banco);
  - las cargas que quedan solas cuando el terreno parte al grupo.

  Detalle: [PLAN-2026-093](../planes/completados/2026-12-21-93-combate-carga-formacion-y-evacuacion.md)
  y [PLAN-2026-091](../planes/completados/2026-12-20-91-combate-errores-prueba-jugable.md).
- **En la carrera, las llegadas se cruzan** porque los puestos se reacomodan
  en cada pulso. En el arrime silencioso, los del costado quedan a una casilla
  de la suya. Detalle: PLAN-2026-093.
- **El incapacitado junto a una pared «se cae» en cada pulso** sin moverse
  (2026-12-26). La regla de descolgar confunde «al lado de un muro» con
  «colgado». El usuario pidió el arreglo por escrito antes del código.
  Detalle: [revisión de acrobacias, hallazgo 11](../tecnica/acciones/revision-acrobacias-2026-12-26.md).
- **Un derribado no se levanta** si alguien de su bando se queda parado
  encima. Detalle: [PLAN-2026-095](../planes/pendientes/2026-12-23-95-trepar.md).
- **El golpe como acción particular** (2026-12-05). El golpe debería ser la
  acción `Atacar`, con las mismas reglas dentro y fuera del combate. Detalle:
  [contrato 13](../tecnica/acciones/13-combate-comportamientos-peligro-y-temple.md).
- **Seis escenarios del banco avanzan menos** (2026-12-26). Calles,
  Descampado, Fuerte, Palacio y Gran puerto tienen más pulsos sin progreso
  que antes de las acrobacias. Detalle: contrato 13, «Mejora futura
  registrada: seis escenarios del banco que empeoraron».
- **El campo de salida supone que todo paso tiene vuelta** (2026-12-27). Un
  salto es de ida sola, y puede marcar cerca de la salida un lugar desde el
  que no se vuelve. Hacerlo bien duplicaba el tiempo por pulso. Detalle:
  [contrato 20, §8.8](../tecnica/acciones/20-caminos-de-infiltracion.md).
- **La formación no se cuida de los lanceros** (2026-12-24). Cuenta los
  lugares pegados, no quién le puede pegar a dos casillas. Detalle:
  [contrato 18](../tecnica/acciones/18-equipamiento-de-combate.md).
- **Dos preguntas abiertas del PLAN-2026-100** (6 y 7): código de las
  acrobacias que nadie usa. Detalle:
  [PLAN-2026-100](../planes/pendientes/2026-12-26-100-integrar-acrobacias-y-equipamiento.md).

## Rendimiento

- **Revisar la postura** (2026-12-24). Es código anterior que funciona, con
  cálculos que no se usan y búsquedas lentas. Detalle:
  [PLAN-2026-096](../planes/completados/2026-12-24-96-equipamiento-de-combate.md),
  «Deuda técnica de la postura».
- **Rearmar solo la parte del mapa que cambió** (2026-12-26). Hoy, cada vez
  que el grupo recuerda algo nuevo, se rearma su idea del mapa entero (un 7 %
  del tiempo). Detalle: [contrato 18](../tecnica/acciones/18-equipamiento-de-combate.md), §6.
- **Rendimiento de fondo** (2026-12-20):
  - los mapas de rutas se rehacen en cada pulso;
  - la percepción se lleva un 25–30 % del pulso en los escenarios grandes;
  - el evaluador se arma de 2 a 4 veces por pulso.

  Detalle: [PLAN-2026-092](../planes/completados/2026-12-20-92-combate-sin-parches.md),
  «Anotado para después».
- **El gran puerto y el fuerte, el doble de lentos a la vista** (2026-12-28).
  Desde que el grupo entra por el camino básico en vez de escondido
  (PLAN-2026-103, etapa 2), cada pulso tarda el doble en el gran puerto y en
  el fuerte; en el palacio y los campamentos, menos. No hay alarma al empezar
  en un lugar civilizado: la alarma llega cuando ven al grupo. En el gran
  puerto casi todos son civiles, así que llama la atención que les cambie
  tanto. Sin averiguar todavía: el usuario lo quiere mirar al terminar el
  plan. Se reproduce con la medición de los pulsos, comparando la etapa 1
  (852e041) contra la etapa 2 (8d0de8f).

## Limpieza

- **La etapa 7 del refactor** (2026-12-19). Hay que:
  - retirar las capas T y D de la vista y el diagnóstico viejo;
  - revisar los cálculos que nadie lee;
  - reubicar lo que quedó fuera de su capa;
  - actualizar los contratos 12, 13 y 15.

  Detalle: [PLAN-2026-090](../planes/completados/2026-12-17-90-combate-en-capas-etapa-6.md),
  «Etapa 7: la limpieza».
- **Los criminales por lugar son descartables**. Es una versión simple para
  tirar cuando haya moralidades según culturas y reinos. Detalle:
  [PLAN-2026-079](../planes/completados/2026-12-15-79-criminales-por-lugar.md).

## Jugar como otro personaje

- **Los finales y la apertura están escritos para Ashur** (2026-12-31). Se puede empezar
  como Dahran, Zahrim, Miraz o Sira, pero no tienen historia propia: en las 80 partidas
  de prueba con Dahran, ninguna llegó a un final en tres años.
- **La orden de asediar Nuris espera a septiembre** y a que la flota esté en Zarabad. Si
  Dahran es el jugador y se va antes, Zahrim no lo manda a llamar.
