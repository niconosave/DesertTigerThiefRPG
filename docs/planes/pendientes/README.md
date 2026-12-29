# Planes pendientes

Aquí viven los planes aprobados o en preparación cuya implementación todavía no
terminó. Deben crearse desde [`../PLANTILLA.md`](../PLANTILLA.md) y conservar
referencias precisas a la documentación técnica que define el trabajo.

## Generación de escenarios por tipo

Las etapas 1 a 11 de la [hoja de ruta](../generacion-de-escenarios.md) están
completadas, la última con los adornos (PLAN-2026-073). La [ciudad con
relieve](../completados/2026-12-14-75-ciudad-con-relieve.md) (PLAN-2026-075)
también está terminada. La [gente en la calle y vigilar con
razón](../completados/2026-12-14-77-gente-en-la-calle-y-vigilar-con-razon.md)
(PLAN-2026-077, que absorbió al 078) está terminada. La [hora del
día](../completados/2026-12-15-80-hora-del-dia.md) (PLAN-2026-080) también. Siguen, en el orden que
eligió el usuario: los [criminales por
lugar](../completados/2026-12-15-79-criminales-por-lugar.md) (PLAN-2026-079),
ya terminado, y el [río en la
ciudad](../completados/2026-12-15-76-rio-en-la-ciudad.md) (PLAN-2026-076),
también terminado.

## Combate con comportamientos, mapa de peligro y temple

[PLAN-2026-058](./2026-12-05-58-combate-comportamientos-peligro-y-temple.md) implementa
los comportamientos como unidad de decisión y el combate táctico en el ataque al campamento de Kazir. Los
bloques 1 a 6 están implementados (2026-12-06); falta la prueba jugable del usuario.

## Base espacial y planes de encuentros

Los [bloques 052 a 057](../base-espacial-y-planes-encuentros.md) están
implementados y verificados técnicamente. La
[revisión jugable del usuario](../revision-jugable-base-encuentros.md) está
pendiente. Los seis planes se archivan juntos después de registrar esa respuesta.

## Acciones acrobáticas

El [PLAN-2026-095](./2026-12-23-95-trepar.md) (trepar),
el [PLAN-2026-097](./2026-12-24-97-saltar.md) (saltar) y
el [PLAN-2026-098](../completados/2026-12-24-98-nadar.md) (nadar) están
implementados y verificados en el juego, con sus escenarios extra
reemplazados por un solo escenario combinado, el palacio de las tres
travesías del [PLAN-2026-099](./2026-12-26-99-palacio-tres-travesias.md),
seleccionable con `--combates "Tres travesías"`. El
[PLAN-2026-100](./2026-12-26-100-integrar-acrobacias-y-equipamiento.md) junta
las acrobacias con el equipamiento de combate. El
[PLAN-2026-101](./2026-12-26-101-lentitud-de-las-acrobacias.md) baja la
lentitud que trajeron las acrobacias y deja un solo criterio para los pasos
(implementado; falta la prueba jugable);
su diseño técnico es el
[contrato 19](../../tecnica/acciones/19-grafo-de-pasos-velocidad-y-criterio.md).

## Infiltración: caminos de infiltración

El [PLAN-2026-102](./2026-12-26-102-caminos-de-infiltracion.md) deja entrar a
una infiltración trepando y por ventanas, nadando o por la alcantarilla,
forzando su reja con un cerrajero o derribándola, con lo que el grupo sabe
del lugar: el
recinto, las calles principales y los caminos que conoce, para ojos de
aventurero o de ladrón. Su diseño es el de
[caminos de infiltración](../../diseno/caminos-de-infiltracion.md) y su diseño
técnico, el [contrato 20](../../tecnica/acciones/20-caminos-de-infiltracion.md).
~~Espera el visto bueno del usuario a los cambios de la última versión.~~ Primera entrega en código (2026-12-27): etapas 0 a 6;
falta la prueba jugable del usuario (paso 24).

## Antes del combate: el equipo sobre el retrato

El [PLAN-2026-105](./2026-12-29-105-equipo-sobre-el-retrato.md) pone el equipo
sobre el busto de cada retrato en el montaje de la viñeta: la armadura y el
casco con la forma de cada personaje, sacada de su mapa del cuerpo, el escudo
y la lanza. Su diseño es el del
[equipo sobre el retrato](../../diseno/equipo-sobre-el-retrato.md) y su diseño
técnico, el [contrato 22](../../tecnica/acciones/22-equipo-sobre-el-retrato.md).
Espera el visto bueno del usuario.

## Rescatar personas

[PLAN-2026-050](./2026-11-20-50-rescatar-personas.md) implementa la operación para
liberar y extraer a Tamin, con selector y consecuencias persistentes. Queda probar
su jugabilidad; no incluye tesoros ni todos los tipos de cautiverio.

## Campamento abierto para la banda de Kazir

[PLAN-2026-049](./2026-11-19-49-campamento-bandidos.md) implementa el primer escenario
del ciclo 3, con rocas y dos pasos de barranco. Pendiente de probar su jugabilidad.
El usuario ya probó satisfactoriamente las escenas y la brecha de Gorun del ciclo 2.

## Eventos dentro del encuentro de Gorun

[PLAN-2026-048](./2026-11-19-48-eventos-encuentro-ogro.md) implementa el ciclo 2:
intervenciones Lua locales, brecha real y escenas originales. El usuario comprobó su funcionamiento en el juego; no incluye todavía el repertorio completo de comandos del diseño.

## Encuentros y primer Atacar

[PLAN-2026-047](./2026-11-19-47-atacar-episodio-minimo.md) tiene implementado el primer
episodio completo; queda la revisión de jugabilidad con el usuario. El reglamento
simultáneo quedó definido mediante su delegación explícita. La [hoja de ruta](../encuentros-atacar-rescatar.md)
distingue este ciclo de las ampliaciones posteriores.

## Eventos narrativos terminados

[PLAN-2026-046](../completados/2026-11-04-46-implementar-eventos-narrativos.md)
implementa la versión 1 del [contrato 23](../../tecnica/componentes/23-eventos-narrativos.md).
La implementación y sus verificaciones están terminadas; el plan está archivado.

## Música de los integrantes del campamento terminada

[PLAN-2026-043](../completados/2026-10-26-43-integrar-musicos-campamento.md)
está completado y aceptado por el usuario. El
[contrato 20](../../tecnica/componentes/20-musica-campamento.md) conserva sus
verificaciones y el retoque posterior de rostro musical. La futura banda no
forma parte del alcance actual.

## Paisajes sonoros terminados

[PLAN-2026-042](../completados/2026-10-26-42-incorporar-paisajes-sonoros.md) implementa el
[contrato 19](../../tecnica/componentes/19-paisajes-sonoros.md): viento, aves,
río, mar y bosque durante el mapa, Viajar y Acampar. El desarrollo y las
verificaciones están terminados; el usuario aceptó los ambientes al escucharlos
jugando. El plan está archivado y no quedan tareas de este incremento.

El [plan 041](../completados/2026-10-26-41-incorporar-audio-fogata.md) está
completado y aceptado por el usuario; su código constituye la base de audio.

## Paleta nativa y colores fijos terminados

[PLAN-2026-040](../completados/2026-10-26-40-resolver-paleta-terminal.md) está
implementado y archivado. Sus escenarios y verificaciones están en el
[contrato 16](../../tecnica/componentes/16-paleta-terminal.md#7-verificación-de-la-implementación--2026-10-26).
No quedan tareas de este incremento.

## Fogata procedural terminada

[PLAN-2026-039](../completados/2026-10-26-39-animar-iluminar-fogata.md) está
implementado, verificado y archivado. El
[contrato 15](../../tecnica/componentes/15-fogata-procedural.md#11-verificación-de-la-implementación--2026-10-26)
registra su cierre. No quedan tareas de este incremento.

## Parentesco y Actores de contexto terminado

PLAN-2026-038 está implementado, verificado y archivado en
[completados](../completados/README.md#parentesco-y-actores-de-contexto).
El [contrato 14](../../tecnica/componentes/14-parentesco-actores-contexto.md#12-verificación-de-la-implementación--2026-10-26)
registra las pruebas y el recorrido manual. No quedan tareas pendientes de este
alcance; los planes históricos conservan su estado anterior.

## Acampar terminado

PLAN-2026-036 y PLAN-2026-037 están implementados, verificados y archivados en
[completados](../completados/README.md#acción-general-acampar).
El [contrato de Acampar](../../tecnica/acciones/07-acampar.md#12-verificación-de-la-implementación--2026-10-26)
registra las pruebas y el recorrido manual del incremento. No quedan tareas de
esta secuencia; los alcances anteriores conservan sus propios estados.

## Refactor del reglamento de Viajar terminado

PLAN-2026-025 a PLAN-2026-031 están implementados, verificados y archivados en
[completados](../completados/README.md#refactor-del-reglamento-de-viajar).
El [informe de verificación](../../tecnica/acciones/verificacion-viajar-reglamento.md)
distingue el cierre funcional realizado de la valoración de jugabilidad que
hará el usuario al probarlo. No quedan tareas de desarrollo de esta secuencia.

## Pendientes de cierre del primer incremento jugable

Los siete planes forman juntos un único incremento jugable. Su implementación
es lineal: cada plan comienza cuando el alcance y las verificaciones acotadas del
anterior están resueltos y registrados. La capacidad principal ya está integrada,
pero los archivos permanecen aquí mientras falten verificaciones o cierres
documentales expresamente registrados en ellos. Ese trabajo pendiente no se
redefine ni se duplica en los planes del incremento siguiente.

| Orden | Plan | Dependencia directa | Resultado principal |
|---:|---|---|---|
| 1 | [PLAN-2026-001](./2026-10-15-01-preparar-workspace.md) | Ninguna | Workspace reproducible. |
| 2 | [PLAN-2026-002](./2026-10-15-02-implementar-modelo-mundo-calendario.md) | PLAN-2026-001 | Mundo y calendario probados. |
| 3 | [PLAN-2026-003](./2026-10-15-03-implementar-motor-viajar.md) | PLAN-2026-002 | Motor y `Viajar` ejecutables sin frontend. |
| 4 | [PLAN-2026-004](./2026-10-15-04-implementar-contenido-lua.md) | PLAN-2026-003 | Contenido editable, fixture y Lua validados. |
| 5 | [PLAN-2026-005](./2026-10-15-05-implementar-sesion-fase-npc.md) | PLAN-2026-004 | Recorrido completo mediante la fachada. |
| 6 | [PLAN-2026-006](./2026-10-15-06-implementar-frontend-terminal.md) | PLAN-2026-005 | Interfaz terminal comprobable. |
| 7 | [PLAN-2026-007](./2026-10-15-07-integrar-recorrido-jugable.md) | PLAN-2026-006 | Primera versión local jugable. |

Al cerrar PLAN-2026-007, los siete resultados se completan y los archivos se
mueven juntos a `../completados/`. En ese mismo cambio, esta tabla se retira o
actualiza para enlazar el historial sin dejar enlaces rotos.

### Refinamiento visual pendiente de cierre

| Plan | Estado operativo | Resultado principal |
|---|---|---|
| [PLAN-2026-008](./2026-10-15-08-importar-retrato-durdraw.md) | En verificación manual | Retratos coloreados importados desde Durdraw. |

Este plan se cierra conforme a sus propios criterios y no es una dependencia de
las Relaciones o de las reglas nuevas de `Viajar`.

## Trabajo aplazado sin diseño técnico aprobado

| Plan | Estado operativo | Motivo |
|---|---|---|
| [PLAN-2026-009](./2026-10-15-09-diagnosticar-compatibilidad-unicode.md) | No ejecutable | Requiere diseñar y aprobar primero el contrato del diagnóstico de terminal. |

PLAN-2026-009 no pertenece a la secuencia activa ni bloquea los planes nuevos.
Solo podrá implementarse después de resolver las precondiciones que registra y
sin convertir el propio plan en fuente de decisiones técnicas.

## Antecedentes sustituidos: Viajar por expediciones y proyecto humano

Los planes 016 a 019 y 021 están archivados en `../completados/`. La versión
posterior quedó conservada en los commits locales `2ad4e54` y `b4cc2e4` antes
de abrir `refactor/viajar-reglamento`. La prueba manual detectó diferencias de
tiempo y dificultades de navegación, y se decidió reemplazar ese diseño.

| Plan | Estado operativo | Tratamiento |
|---|---|---|
| [PLAN-2026-022](./2026-10-19-22-refactorizar-viajar-proyecto-humano.md) | Sustituido; implementación anterior conservada | Historial, sin nuevas tareas de corrección. |
| [PLAN-2026-023](./2026-10-19-23-emitir-cronologia-humana-viaje.md) | Sustituido; implementación anterior conservada | Historial, sin nuevas tareas de corrección. |
| [PLAN-2026-024](./2026-10-19-24-presentar-proyecto-viaje-terminal.md) | Sustituido; cierre manual anterior incompleto | No se declara completado por el refactor nuevo. |
| [PLAN-2026-020](./2026-10-17-20-equilibrar-viajar-expediciones.md) | Sustituido; cierre anterior incompleto | No bloquea la secuencia 025–031. |

Estos archivos permanecen aquí para conservar su implementación y verificaciones
reales. No se trasladan a `completados/` ni se completan sus casillas por haber
desarrollado el reglamento nuevo. Las tareas actuales pertenecen exclusivamente
a PLAN-2026-025 a PLAN-2026-031.

## Objetos y tesoro

[PLAN-2026-051](./2026-11-20-51-objetos-y-tesoro.md) implementa objetos con
ubicación compartida y recuperación de la Copa de las Dos Mareas. Pendiente
revisión de jugabilidad.

## Combate en capas

El refactor del combate (etapas 0 a 6 y los planes 091, 092 y 093) está en
[completados](../completados/README.md#combate-en-capas).
