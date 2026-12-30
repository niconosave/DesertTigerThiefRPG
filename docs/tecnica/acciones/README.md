# Diseños técnicos de acciones

Esta carpeta contiene la fuente normativa de las reglas concretas de cada acción
general. El [motor común](../componentes/05-motor-acciones.md) define cómo se
ejecutan acciones, decisiones y resultados; estos documentos definen qué hace
cada acción.

| Documento | Alcance |
|---|---|
| [`01-viajar.md`](./01-viajar.md) | Contrato histórico obsoleto de la primera versión. |
| [`02-viajar-expediciones.md`](./02-viajar-expediciones.md) | Antecedente obsoleto de expedición física: etapas, preparación, supervivencia y medios. |
| [`03-cronologia-causal-viaje.md`](./03-cronologia-causal-viaje.md) | Antecedente obsoleto para componer situaciones dramáticas de viaje, preservar cada momento causal y presentar el progreso. |
| [`04-proyecto-humano-viajar.md`](./04-proyecto-humano-viajar.md) | Antecedente obsoleto de propósito, deliberación, plan, subobjetivos, procedencia de medios, interpretación y replanteamiento. |
| [`06-implementacion-viajar.md`](./06-implementacion-viajar.md) | Contrato implementado del refactor: módulos, cálculos, ejecución por escenas e integración. |
| [`07-acampar.md`](./07-acampar.md) | Contrato implementado: acampada, fichas, navegación, contenido y vista terminal. |
| [`08-planificacion-rutas.md`](./08-planificacion-rutas.md) | Implementado: viaje directo sin planificación, propuestas según los Actores y previsualización del recorrido en el mapa. |
| [`09-cruce-pasos-montanosos.md`](./09-cruce-pasos-montanosos.md) | Implementado: un episodio para pasos consecutivos, cuatro obstáculos, tiempo de travesía y campamento central en secuencias impares. |
| [`10-encuentros-y-atacar.md`](./10-encuentros-y-atacar.md) | Base de encuentros implementada y propuestas anteriores; la próxima etapa se rige por el contrato 12. |
| [`12-base-espacial-y-planes-encuentros.md`](./12-base-espacial-y-planes-encuentros.md) | Contrato de sustitución: volumen 3D, elementos/contexto, planes, puerta, efectos atómicos y corte visual en terminal. No implementado. |
| [`13-combate-comportamientos-peligro-y-temple.md`](./13-combate-comportamientos-peligro-y-temple.md) | Propuesto: comportamientos como unidad de decisión de los planes; combate con mapa de peligro, notas tácticas, temple y encuadres en el ataque al campamento. |
| [`14-planes-con-logica-propia-y-decisiones.md`](./14-planes-con-logica-propia-y-decisiones.md) | Propuesto: cada plan con su lógica de comportamientos y transiciones; oportunidades de decisión del jugador en transiciones y dentro de los planes. |
| [`15-generacion-de-escenarios-por-tipo.md`](./15-generacion-de-escenarios-por-tipo.md) | Aprobado: contrato técnico de la generación de escenarios por tipo (módulos, tipos, API, semillas, invariantes y pruebas). Su diseño está en [`diseno/encuentros-generacion-de-escenarios.md`](../../diseno/encuentros-generacion-de-escenarios.md). |
| [`16-combate-refactor-en-capas.md`](./16-combate-refactor-en-capas.md) | Propuesto: refactor del motor de encuentros en capas (índice por casilla, trait `Terreno`, mentes y perspectivas, pizarra del pulso, fases por acción y contexto táctico), con huellas por pulso para verificar la equivalencia. Su diseño está en [`diseno/combate-refactor-en-capas.md`](../../diseno/combate-refactor-en-capas.md). |
| [`21-preparacion-antes-del-combate.md`](./21-preparacion-antes-del-combate.md) | Implementado (2026-12-28): la viñeta antes del combate; el espía, lo que sabe el grupo, las opciones y el plan del jugador, el equipo opcional por clase y la pantalla. Su diseño está en [`diseno/preparacion-antes-del-combate.md`](../../diseno/preparacion-antes-del-combate.md). |
| [`22-equipo-sobre-el-retrato.md`](./22-equipo-sobre-el-retrato.md) | Implementado (2026-12-29): el equipo puesto sobre el busto del retrato, con el mapa del cuerpo de cada personaje; la armadura, el casco, el escudo, la lanza y el montaje. Su diseño está en [`diseno/equipo-sobre-el-retrato.md`](../../diseno/equipo-sobre-el-retrato.md). |
| [`23-armas-a-distancia.md`](./23-armas-a-distancia.md) | Propuesto (2026-12-29), sin código: las armas a distancia en el código; la cuenta con «con qué», la regla y la resolución del tiro, la IA mínima, lo que se ve y el retrato (etapa 1), y el mecanismo de las etapas 2 y 3. Su diseño está en [`diseno/armas-a-distancia.md`](../../diseno/armas-a-distancia.md). |
| [`borradores/05-viajar-redisenio.md`](./borradores/05-viajar-redisenio.md) | Reglamento aprobado de `Viajar`, conservado en su ruta para mantener referencias. |
| [`borradores/CONTEXTO-viajar-redisenio.md`](./borradores/CONTEXTO-viajar-redisenio.md) | Traspaso histórico de la etapa anterior al motor actual. |
| [`borradores/CONTEXTO-viajar-territorio-segunda-iteracion.md`](./borradores/CONTEXTO-viajar-territorio-segunda-iteracion.md) | Traspaso activo para diseñar una segunda iteración de Viajar y Lugares, centrada en territorio y planificación. |
| [`borradores/INVESTIGACION-viajes-territorio-relatos-miticos.md`](./borradores/INVESTIGACION-viajes-territorio-relatos-miticos.md) | Borrador independiente sobre territorio, paisaje y viajes largos en cuatro relatos míticos; no define reglas del juego. |
| [`particulares/`](./particulares/README.md) | Índice vigente de las cinco pruebas y archivos históricos sustituidos. |

Para el motor implementado, las mecánicas pertenecen al reglamento de
`borradores/05-viajar-redisenio.md` y su traducción a código al contrato `06`.
La planificación vigente se define en el contrato `08`, que sustituye únicamente
las secciones que enumera y conserva el resto del reglamento y del contrato `06`.
Los documentos `01` a `04` describen alcances anteriores: no deben utilizarse
para completar reglas del refactor. La sección 16 del contrato `06` delimita los
cambios sobre componentes compartidos. Ambos documentos describen el motor actual; el informe de
[verificación](./verificacion-viajar-reglamento.md) registra el cierre técnico. El nombre histórico de la carpeta `borradores` no cambia su estado.

Una acción nueva requiere su diseño aprobado antes de incorporarse a un plan de
implementación. Los documentos no repiten los contratos del motor, el Mundo o la
fachada: los enlazan y solamente definen sus reglas particulares.

Una acción particular que solo sea una operación interna trivial puede quedar
descrita dentro de su acción general mientras tenga un único consumidor. En el
momento en que posea reglas propias o se reutilice, requiere un documento en
`particulares/`; ese documento pasa a ser su única fuente normativa.


## Rescatar personas

[11 — Rescatar personas](./11-rescatar-personas.md) documenta el primer rescate
implementado: liberación y extracción de Tamin, cooperación, cautiverio y cierre.
Comparte el motor del contrato 10; no añade todavía recuperación de tesoros.
