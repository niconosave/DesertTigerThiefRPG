# Planes completados

Aquí se archivan los planes cuya implementación y verificación terminaron. Cada
archivo debe conservar sus pasos originales y añadir el resultado real, la fecha,
las verificaciones y cualquier desviación encontrada.

Mover un plan aquí no sustituye actualizar la documentación técnica cuando la
implementación cambia una decisión o un contrato.

## Generación de escenarios por tipo

| Fecha | Plan | Resultado |
|---|---|---|
| 2026-12-09 | [PLAN-2026-059](./2026-12-09-59-separar-receta-del-encuentro.md) | La receta deja un `Plano` y la colocación y el armado lo usan sin saber qué receta lo hizo; los ocho escenarios salen idénticos. |
| 2026-12-09 | [PLAN-2026-060](./2026-12-09-60-tipo-y-semilla-del-lugar.md) | El escenario se deduce del lugar y la misión, con una semilla por lugar; Zarabad es un palacio y los descampados tienen receta. |
| 2026-12-09 | [PLAN-2026-061](./2026-12-09-61-vigilancia-sacada-del-terreno.md) | Puestos, rondas, pasos y lugar resguardado salen del análisis del terreno; los ataques empiezan sin alarma; decisión «sin paso oculto». |
| 2026-12-09 | [PLAN-2026-062](./2026-12-09-62-participantes-deducidos.md) | Defensores y misiones salen del mundo; se borra `encounters.ron`; los guardias sin disciplina se distraen. |
| 2026-12-12 | [PLAN-2026-063](./2026-12-09-63-calles-y-palacio.md) | Nuris y Zarabad con calles y un palacio de patio, tres entradas y tres niveles. |
| 2026-12-12 | [PLAN-2026-068](./2026-12-09-68-guardia-segun-la-fortuna.md) | La guardia se reparte por roles; el tesoro del jefe paga guardias y sirvientes genéricos; los sirvientes ven, dan la alarma y huyen. |
| 2026-12-12 | [PLAN-2026-064](./2026-12-12-64-ladera-y-campamento.md) | Ladera de dos o tres alturas con rampas, y el campamento de Kazir en su centro, con barranco y pasos; en la terminal, un color de piso por altura. |
| 2026-12-12 | [PLAN-2026-065](./2026-12-12-65-bosque-costa-ribera-pantano.md) | Bosque, costa, ribera y pantano sobre un fondo común, y el campamento sobre cualquier terreno con hueco y puentes o cerco y aberturas. |
| 2026-12-12 | [PLAN-2026-066](./2026-12-12-66-retiro-de-los-escenarios-viejos.md) | Las recetas viejas salen del código y quedan como referencia; las pruebas usan cuatro mapas fijos dibujados en texto. |
| 2026-12-13 | [PLAN-2026-069](./2026-12-12-69-agua-con-profundidad.md) | El agua baja se camina y la honda no; costa en pendiente, vado, pantano y foso con arroyo; la terminal dibuja el agua sobre su fondo con olas y corriente, y la sombra con trama. |
| 2026-12-13 | [PLAN-2026-074](./2026-12-13-74-campamento-segun-su-jefe.md) | Foso o barranco solo con jefe estratega, si no una loma; agua de río hundida con bajadas; el cautivo sin lugar marcado queda cerca del jefe. |
| 2026-12-13 | [PLAN-2026-070](./2026-12-13-70-ciudad.md) | Ciudad con barrio viejo o ordenado según el responsable, casas con interior y puertas; muelle o puerto con espigones y barcos según el tamaño; la gente del mar espera junto al agua; el menú de desarrollo elige el escenario de los ataques. |
| 2026-12-13 | [PLAN-2026-071](./2026-12-13-71-gran-puerto.md) | Gran puerto en Naram, Til Azur, Talassia y Dar Nazir cuando el blanco trabaja en el puerto: barrio viejo, muro con portón, aduana con despacho arriba, depósitos, alcantarilla, malecón elevado, muelles con barcos y astillero con varadero. |
| 2026-12-14 | [PLAN-2026-072](./2026-12-13-72-fuerte.md) | Fuerte en los lugares con `fortaleza`: muralla con camino de ronda y torres, puerta con pasillo, poterna, barracas, cocina, armería y establo, y una ciudadela defendible con antetorre, galería de tiro, torres de flanqueo y torre del homenaje con escalera escondida. La IA del grupo ya busca subiendo escaleras. |
| 2026-12-14 | [PLAN-2026-073](./2026-12-14-73-adornos.md) | Adornos: muebles, plantas, ventanas, fogatas y puertas según su pared, con catálogo en `adornos.ron` y dibujos de varias filas del editor (mástil con vela, puertas). |
| 2026-12-15 | [PLAN-2026-075](./2026-12-14-75-ciudad-con-relieve.md) | Ciudad con relieve: barrio viejo en mesetas con calles chuecas, casas pegadas y terrazas; barrio nuevo de manzanas con casas sueltas, jardines y plaza con fuente; orillas quebrada y pareja; el amarre según el lugar. |
| 2026-12-15 | [PLAN-2026-077](./2026-12-14-77-gente-en-la-calle-y-vigilar-con-razon.md) | Gente en la calle y vigilar con razón: gente con oficio, guardia de la ciudad de a dos, trabajadores del gran puerto, soldados fuera de guardia en el fuerte, y alarma solo con razón (desconfianza o lugar privado). |
| 2026-12-15 | [PLAN-2026-076](./2026-12-15-76-rio-en-la-ciudad.md) | Río en la ciudad: cruza las calles con puentes y desemboca en el mar. |
| 2026-12-15 | [PLAN-2026-079](./2026-12-15-79-criminales-por-lugar.md) | Criminales por lugar: un crimen visto vuelve al grupo enemigo de quien gobierna el lugar. |
| 2026-12-15 | [PLAN-2026-080](./2026-12-15-80-hora-del-dia.md) | La hora del día: quiénes están y quiénes duermen por franja, dormir en camas, turnos de guardia, la franja en el combate y cuartos de dormir en el palacio. |

## Eventos narrativos

| Fecha | Plan | Resultado |
|---|---|---|
| 2026-11-05 | [PLAN-2026-046](./2026-11-04-46-implementar-eventos-narrativos.md) | Eventos RON/Lua, puntos seguros, efectos atómicos, decisiones, encadenamiento, interrupción y sustitución del relato de llegada; demo aislada. |

## Incremento jugable de Relaciones y viaje contextual

| Fecha | Plan | Resultado |
|---|---|---|
| 2026-10-17 | [PLAN-2026-010](./2026-10-16-10-incorporar-relaciones-y-rutas.md) | Relaciones cargadas e indexadas, destinos alcanzables y rutas de varios tramos. |
| 2026-10-17 | [PLAN-2026-011](./2026-10-16-11-contextualizar-viajar.md) | Viajes tranquilos y contextuales con decisiones, duración y llegada final. |
| 2026-10-17 | [PLAN-2026-012](./2026-10-17-12-incorporar-atlas-regional.md) | Veinte Lugares y una red terrestre y marítima navegable. |
| 2026-10-18 | [PLAN-2026-013](./2026-10-17-13-establecer-resolucion-particular.md) | Resolución particular, `Escalar` y operaciones atómicas del Mundo. |
| 2026-10-18 | [PLAN-2026-014](./2026-10-17-14-recorrer-expediciones-por-lugares.md) | Expediciones por etapas y corredor de seis Lugares. |
| 2026-10-18 | [PLAN-2026-015](./2026-10-17-15-incorporar-conocimiento-lugares.md) | `Conoce`, unión del conocimiento y pronósticos limitados. |
| 2026-10-18 | [PLAN-2026-016](./2026-10-17-16-preparar-consumir-provisiones.md) | Preparación, ritmo, reservas y consumo por jornadas-grupo. |
| 2026-10-18 | [PLAN-2026-017](./2026-10-17-17-sobrevivir-acampar-ruta.md) | Supervivencia, recursos, campamento y recuperación durante la ruta. |
| 2026-10-18 | [PLAN-2026-018](./2026-10-17-18-viajar-camellos-caravanas.md) | Marcha, camellos y caravanas como medios alternativos por etapa. |
| 2026-10-18 | [PLAN-2026-019](./2026-10-17-19-incorporar-navegacion.md) | Bote, barco, maniobras y crisis náuticas progresivas. |

## Proyecto humano y cronología causal de Viajar

| Fecha | Plan | Resultado |
|---|---|---|
| 2026-10-20 | [PLAN-2026-021](./2026-10-19-21-conservar-trazas-causales.md) | Trazas regladas completas para todas las acciones particulares vigentes. |

## Refactor del reglamento de Viajar

Cierre técnico: 2026-10-24. La serie se integró como un incremento jugable;
los controles automáticos, recorridos manuales y ajustes están en el
[informe de verificación](../../tecnica/acciones/verificacion-viajar-reglamento.md).
El 2026-10-25 el usuario confirmó su prueba de viajes, navegación, interrupciones
y separación de un compañero, con resultado general satisfactorio. Los detalles
se corregirán en incrementos posteriores.

| Plan | Resultado |
|---|---|
| [PLAN-2026-025](./2026-10-24-25-preparar-tiempo-chequeos-reservas.md) | Preparar tiempo exacto, chequeos y reservas de Viajar. |
| [PLAN-2026-026](./2026-10-24-26-preparar-rutas-rumbos.md) | Preparar rutas y rumbo provisional de Viajar. |
| [PLAN-2026-027](./2026-10-24-27-preparar-carga-provisiones.md) | Preparar configuraciones de carga y provisiones de Viajar. |
| [PLAN-2026-028](./2026-10-24-28-ampliar-consecuencias-grupo-npc.md) | Preparar consecuencias del viaje y varios NPC independientes. |
| [PLAN-2026-029](./2026-10-24-29-construir-motor-viajar-tarjetas.md) | Construir el nuevo motor de Viajar y sus tarjetas. |
| [PLAN-2026-030](./2026-10-24-30-integrar-viajar-narracion-terminal.md) | Activar el nuevo Viajar y presentar sus escenas. |
| [PLAN-2026-031](./2026-10-24-31-validar-contenido-cerrar-refactor-viajar.md) | Validar contenido y cerrar el refactor de Viajar. |

## Ajustes del mapa

| Fecha | Plan | Resultado |
|---|---|---|
| 2026-10-25 | [PLAN-2026-032](./2026-10-25-32-ampliar-mapa.md) | Mapa al doble de ancho y alto; centros y rótulos de los 26 Lugares adaptados. |

## Pruebas de retratos de compañeros

| Fecha | Plan | Resultado |
|---|---|---|
| 2026-10-25 | [PLAN-2026-033](./2026-10-25-33-crear-tres-retratos-companeros.md) | Sirviente, Mercader y Niño ladrón con retratos animados e incorporados al Grupo inicial. |
| 2026-10-25 | [PLAN-2026-034](./2026-10-25-34-reinterpretar-retrato-mercader.md) | Retrato del Mercader reinterpretado desde la referencia visual, conservando ojos y parpadeo. |

## Ilustraciones de viñetas

| Fecha | Plan | Resultado |
|---|---|---|
| 2026-10-25 | [PLAN-2026-035](./2026-10-25-35-importar-ilustraciones-viaje.md) | Cuatro dibujos del usuario incorporados a `scenes.ron`, con bloques Unicode de una columna. |


## Acción general Acampar

| Fecha | Plan | Resultado |
|---|---|---|
| 2026-10-26 | [PLAN-2026-036](./2026-10-26-36-preparar-contenido-regla-acampar.md) | Regla core, nombres, biografías y catálogo editable de características. |
| 2026-10-26 | [PLAN-2026-037](./2026-10-26-37-integrar-acampar-fichas-terminal.md) | Fichas, navegación por relaciones, pantalla de campamento y cierre de un día con fase NPC. |

Verificación conjunta: 96 pruebas, cinco controles generales satisfactorios y
recorrido manual del ejecutable release en PTY 80×24. El detalle está en la
[sección 12 del contrato](../../tecnica/acciones/07-acampar.md#12-verificación-de-la-implementación--2026-10-26).


## Parentesco y Actores de contexto

| Fecha | Plan | Resultado |
|---|---|---|
| 2026-10-26 | [PLAN-2026-038](./2026-10-26-38-incorporar-parentesco-actores-contexto.md) | Actores externos, filiación, MatadoPor, hermanos deducidos y familia del príncipe consultable desde Acampar. |

Verificación: 107 pruebas, controles generales y build release satisfactorios;
recorrido manual en PTY 80×24. La [sección 12 del contrato](../../tecnica/componentes/14-parentesco-actores-contexto.md#12-verificación-de-la-implementación--2026-10-26)
registra los resultados.

## Fogata procedural del campamento

| Fecha | Plan | Resultado |
|---|---|---|
| 2026-10-26 | [PLAN-2026-039](./2026-10-26-39-animar-iluminar-fogata.md) | Llama RGB, chispas, iluminación de retratos y reloj fino con compatibilidad temporal. |

El [contrato 15](../../tecnica/componentes/15-fogata-procedural.md#11-verificación-de-la-implementación--2026-10-26)
registra controles, pruebas y revisión del ejecutable.

## Paleta nativa y colores fijos

| Fecha | Plan | Resultado |
|---|---|---|
| 2026-10-26 | [PLAN-2026-040](./2026-10-26-40-resolver-paleta-terminal.md) | Consulta de paleta, nativos intactos, iluminación de colores conocidos y CLI de colores fijos. |

El [contrato 16](../../tecnica/componentes/16-paleta-terminal.md#7-verificación-de-la-implementación--2026-10-26)
registra pruebas, escenarios de terminal y revisión del ejecutable.

## Audio de la fogata

[PLAN-2026-041](./2026-10-26-41-incorporar-audio-fogata.md) está completado:
FunDSP, salida CPAL opcional y crepitar del campamento, aceptado por el usuario.

## Paisajes sonoros del entorno

[PLAN-2026-042](./2026-10-26-42-incorporar-paisajes-sonoros.md) está completado:
viento, aves, río y mar según los Lugares y sus conexiones, durante el mapa,
Viajar y Acampar. El usuario aceptó el resultado y confirmó combinaciones de
ambientes como bosque y río. El plan conserva las verificaciones históricas
de 154 pruebas con audio, 139 sin audio y nueve recorridos PTY.

## Músicos del campamento

[PLAN-2026-043](./2026-10-26-43-integrar-musicos-campamento.md) está completado:
reproducción ocasional, sirviente músico y notas coordinadas con el audio,
probados y aceptados por el usuario.

## Combate en capas

Refactor del combate según el [diseño](../../diseno/combate-refactor-en-capas.md)
y el [contrato 16](../../tecnica/acciones/16-combate-refactor-en-capas.md), con
huellas idénticas en todas las etapas:

- [PLAN-2026-084](./2026-12-16-84-combate-en-capas-etapa-0.md): medición,
  huellas de referencia y línea base.
- [PLAN-2026-085](./2026-12-16-85-combate-en-capas-etapa-1.md): índice del
  mundo y reglas de movimiento genéricas.
- [PLAN-2026-086](./2026-12-16-86-combate-en-capas-etapa-2.md): perspectivas en
  lugar de copias del encuentro.
- [PLAN-2026-087](./2026-12-16-87-combate-en-capas-etapa-3.md): pizarra con el
  grafo de pasos y tablas densas.
- [PLAN-2026-088](./2026-12-16-88-combate-en-capas-etapa-4.md): el pulso en
  fases y una pieza de reglas por acción.
- [PLAN-2026-089](./2026-12-16-89-combate-en-capas-etapa-5.md): banco de
  capacidad, la puerta, las esperas, Moverse, la memoria de vigilancia y la
  amenaza entre grupos; pendientes para la etapa 6.
- [PLAN-2026-090](./2026-12-17-90-combate-en-capas-etapa-6.md): la dirección de
  la IA (plan, maniobra, encargos y reparto del bando).
- [PLAN-2026-091](./2026-12-20-91-combate-errores-prueba-jugable.md): los siete
  errores de la prueba jugable de la etapa 6.
- [PLAN-2026-092](./2026-12-20-92-combate-sin-parches.md): tres de esos arreglos
  rehechos sin parches, y la persecución que se reiniciaba.
- [PLAN-2026-093](./2026-12-21-93-combate-carga-formacion-y-evacuacion.md): la
  carga como un solo choque, el grupo junto, «Por el objetivo» y la
  evacuación.
- [PLAN-2026-094](./2026-12-23-94-combates-de-prueba.md): los combates de
  prueba, diez combates armados de antemano que se juegan desde la terminal
  con `--combates`.
- [PLAN-2026-096](./2026-12-24-96-equipamiento-de-combate.md): el
  equipamiento de combate; armas, escudos, cascos y armaduras de cada clase,
  editables en el contenido.
- [PLAN-2026-098](./2026-12-24-98-nadar.md): nadar en encuentros (superficie
  de agua profunda, aristas tipadas, chapoteo sin pausa ni pisadas y
  escenario `Agua`), probado por el usuario el 2026-12-26.
- [PLAN-2026-103](./2026-12-28-103-preparacion-antes-del-combate.md): la
  preparación antes del combate; el espía, el relato, el globo del plan, el
  equipo opcional y el montaje, probada por el usuario el 2026-12-28.
- [PLAN-2026-104](./2026-12-28-104-bocas-voces-y-colores.md): el que habla
  mueve la boca, suena con su voz y su subtítulo sale en sus colores.

- [PLAN-2026-105](./2026-12-29-105-equipo-sobre-el-retrato.md): el
  equipo puesto sobre el busto de cada retrato en el montaje de la viñeta.