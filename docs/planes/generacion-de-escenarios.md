# Hoja de ruta: generación de escenarios por tipo

| Campo | Valor |
|---|---|
| Estado | Etapa 1 terminada; etapas 2 y 3 implementadas, falta la prueba manual del usuario (PLAN-2026-060 y 061) |
| Fecha | 2026-12-09 |
| Diseño | [Encuentros: generación de escenarios por tipo](../diseno/encuentros-generacion-de-escenarios.md) |
| Contrato | [Contrato técnico 15](../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md) |

La generación pasa de recetas fijas por objetivo a escenarios por tipo,
deducidos del mundo. Se hace en seis etapas. **Cada una deja el juego jugable**
y se puede probar antes de seguir.

Siguiendo la [metodología](../metodologia-desarrollo.md#4-ciclo-incremental),
cada plan se escribe con detalle cuando la etapa anterior está jugada. Hoy solo
los dos primeros tienen archivo.

## Etapas

| Plan | Etapa | Qué cambia para el jugador | Depende de |
|---|---|---|---|
| [PLAN-2026-059](./completados/2026-12-09-59-separar-receta-del-encuentro.md) (completado) | 1. Receta separada | Nada: el terreno sale idéntico. | — |
| [PLAN-2026-060](./pendientes/2026-12-09-60-tipo-y-semilla-del-lugar.md) | 2. Tipo y semilla del lugar | Zarabad pasa a ser un palacio, como Nuris. El mismo lugar se ve igual durante la partida. Los descampados estrenan su receta. Gorun pelea sin sus eventos. | 059 |
| [PLAN-2026-061](./pendientes/2026-12-09-61-vigilancia-sacada-del-terreno.md) | 3. Vigilancia sacada del terreno | Todo encuentro con guardias empieza sin alarma y con guardias en puestos; en Zarabad ya no te ven venir. | 060 |
| PLAN-2026-062 (a crear) | 4. Participantes deducidos | Se puede atacar, rescatar o robar a cualquiera; quién defiende sale de las relaciones. Desaparece `encounters.ron`. | 061 |
| PLAN-2026-063 (a crear) | 5. Recetas nuevas | Lugares variados por semilla: calles, bosques, laderas, costas, riberas, pantanos, palacios y campamentos nuevos. Los escenarios viejos dejan el juego. | 062 y la revisión del usuario de las recetas |
| PLAN-2026-064 (a crear) | 6. Presentes | Sirvientes que estaban ahí y no pelean. | 063 y el diseño del comportamiento de los presentes |

### 1. Receta separada

- La receta deja un `Plano` y el resto de la construcción lo usa, sin saber qué
  receta lo hizo.
- Las ocho recetas actuales se reescriben con las herramientas de dibujo,
  donde el resultado queda idéntico.
- La colocación actual se mueve a su módulo, sin cambios.
- Una prueba de huellas fija el resultado actual antes de mover código, y
  tiene que seguir pasando al final.

### 2. Tipo y semilla del lugar

- `TipoEscenario` reemplaza a `Escenario`, deducido con las tablas del
  contrato (4.2).
- La partida guarda su semilla, y la semilla del lugar sale de ella y de la
  clave del lugar (4.3).
- Hasta la etapa 5, cada tipo usa la receta actual más parecida (tabla de
  4.5). La ribera y el pantano usan la de la playa.
- El descampado no tiene ninguna parecida y estrena su receta nueva, la más
  simple: terreno abierto con obstáculos sueltos.
- El recinto y DosAlturas dejan de salir en el juego. Las pruebas los siguen
  usando hasta la etapa 5.
- `encounters.ron` pierde el campo `escenario`. Sus listas de objetivos y
  defensores siguen hasta la etapa 4.
- Gorun vive en la Costa Ámbar: deja de pelear en el recinto, y sus eventos
  pierden los puntos que piden. Los eventos pasan a `content/demos/gorun/`, y
  las pruebas que los usaban definen sus propios eventos de prueba.
- Las pruebas del combate pasan a usar escenarios fijos de prueba.

### 3. Vigilancia sacada del terreno

- El análisis (4.6) produce puestos, rondas, el lugar del jefe y el lugar
  resguardado. Se borra `puestos_de_guardia`.
- El grupo empieza conociendo solo lo que ve desde la entrada.
- Antes de cerrar, el barrido de escenarios compara los desenlaces con los de
  la etapa 2: con puestos en todos lados, los ataques van a empezar
  infiltrándose y eso puede cambiar mucho los resultados.

### 4. Participantes deducidos

- Misiones posibles, responsable y reglas de presencia (4.1, 4.7) y
  colocación por papel (4.8).
- Contenido: `GuardiaDe`, `guerrero` y los cambios de la sección 5.4 del
  contrato.
- Se borra `encounters.ron` y su carga.
- Disciplina (diseño 3.5): `disciplinado` en el contenido; los defensores sin
  disciplina deambulan, se distraen y miran para otro lado. La espera antes de
  «sin paso oculto» se ajusta a eso.
- Los presentes todavía no se agregan.

### 5. Recetas nuevas

- Una receta por terreno y por asentamiento, según la sección 4 del diseño,
  con las formas que el usuario apruebe. La del descampado ya existe y se
  ajusta si la revisión lo pide.
- Las recetas actuales salen del código, también de las pruebas, que pasan a
  usar planos dibujados en la propia prueba (contrato, 8.3).
- Antes de borrarlas, se guardan como referencia en
  `docs/referencia/escenarios-viejos/`: el archivo tal como quedó y un dibujo
  en texto de cada mapa. Fuera de los crates no se compilan.
- Campamento abierto, al que se llega desde varios lados, con la entrada
  variable y quizás un mapa más grande; palacio que no sea una fila de salas
  (diseño 4.2). Pedido del usuario después de probar la etapa 3.
- Se revisa en la terminal que los mapas más grandes se vean bien.

### 6. Presentes

- Requiere antes un diseño: qué hace en el encuentro alguien que no pelea, cómo
  lo trata la IA y cómo lo ve el jugador. Es el primer paso hacia los terceros
  y las facciones.

## Cierre

Cada plan se cierra con su prueba jugable y se archiva al terminar, según la
[definición de terminado](../metodologia-desarrollo.md#8-definición-de-terminado).
Al terminar la etapa 4, el contrato 15 pasa a describir el código real de las
etapas 1 a 4, y el contrato 12 (sección 6) queda reemplazado. Al terminar la
etapa 5, no queda en el código nada de los escenarios viejos: solo su copia de
referencia.
