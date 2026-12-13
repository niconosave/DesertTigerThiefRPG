# Plan: agua con profundidad

| Campo | Valor |
|---|---|
| ID | PLAN-2026-069 |
| Estado | Completado |
| Creado | 2026-12-12 |
| Actualizado | 2026-12-13 |

## Resultado buscado

El agua de los escenarios deja de ser un agujero. Es agua sobre un piso, con
una profundidad: la cantidad de casillas de agua que hay sobre el piso.

- Con profundidad 1 se camina por el agua.
- Con profundidad 2 o más no se pasa, porque tapa la cabeza. Nadar queda
  para un plan posterior.

La terminal la dibuja con los mismos patrones del mapa del mundo, más un
segundo patrón que le da movimiento: olas en el mar y corriente en el río.

Es un pedido del usuario (2026-12-12), y va al final de la
[hoja de ruta](../generacion-de-escenarios.md) para no cortar la etapa 5.

## Referencias

- [Diseño, 4.1](../../diseno/encuentros-generacion-de-escenarios.md#41-terrenos):
  hoy dice que el agua no se cruza y que el vado es tierra.
- [Contrato 15](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md):
  4.4 (plano), 4.5 (recetas) y 4.12 (terminal).
- Patrones del mapa: los tiles `agua` y `aguaRio` que carga
  `crates/desert-tiger-terminal/src/recursos.rs`.
- Plan anterior: PLAN-2026-066.

## Alcance

### Incluido

- **Regla:** el agua tiene profundidad. Con 1 se camina, con 2 o más no.
  La regla va primero al diseño.
- **Plano:** la casilla de agua y su profundidad, y qué agua es: mar,
  río (con su sentido) o aguas estancadas.
- **Recetas:**
  - El vado de la ribera y las franjas de más del pantano (`aguasSomeras`)
    pasan a ser agua de profundidad 1.
  - El río, el mar y el agua que rodea los campamentos son hondos.
- **Movimiento y análisis:** el agua baja se pisa y el agua honda no.
- **Terminal:**
  - Profundidad 1: se ve el color del piso, con un carácter de agua o de
    dithering en tono cian o azulado encima.
  - Profundidad 2 o más: fondo negro y el carácter de agua, sin piso.
  - El primer patrón es el del mapa: `agua` para el mar y `aguaRio` para el
    río. Los patrones extra van en un lugar aparte.
  - Un segundo patrón se aplica en casillas que elige un algoritmo:
    - en el mar, olas que van y vienen;
    - en el río, un dithering que sigue el sentido de la corriente.

### No incluido

- Nadar.
- El puerto de las calles: queda como hueco hasta que la ciudad
  (PLAN-2026-070) lo rehaga.

## Precondiciones

- PLAN-2026-066 completado.

## Pasos

1. [x] Diseño: profundidad del agua, qué se pisa y qué no (4.1).
2. [x] Contrato 15: casilla de agua en el plano, recetas que la usan y
   dibujo en la terminal (4.4, 4.5, 4.12).
3. [x] Plano, movimiento y análisis con agua baja y honda.
4. [x] Recetas: vado, franjas del pantano y barreras de agua.
5. [x] Terminal: patrones del mapa y segundo patrón de olas y corriente.
6. [x] Prueba jugable del usuario, cambiando las características de la
   Costa Ámbar.

## Verificación

- [x] `cargo test` en el core y la app sin fallas nuevas.
- [x] `cargo clippy` sin advertencias nuevas.
- [x] Prueba jugable del usuario.
- [x] Se cumplieron los controles y la definición de terminado de
      `docs/metodologia-desarrollo.md`.

## Avance

- 2026-12-12: pasos 1 a 5 hechos.
  - `Celda::Agua(Agua)`, con `Agua::{Mar, Rio(Rumbo), Estancada}`. Una
    ficha se para con agua hasta la cintura, no hasta la cabeza.
  - El fondo de las recetas es tierra, agua o hueco. Con agua honda, la
    tierra se dibuja una casilla más arriba.
  - Agua baja: vado, franja junto a la orilla de la costa y franjas de más
    del pantano. Barreras de agua honda en los campamentos de costa,
    ribera y pantano, con puentes secos.
  - Terminal: `agua.rs` y `assets/terminal/agua.ron` (más su versión
    ASCII). El agua estancada se ve verdosa.
  - Pruebas ajustadas a la arena más alta de Gorun: las de los eventos de
    la app y la altura del corte en la terminal.

## Riesgos y decisiones operativas

- Para que la IA no se trabe, alcanza con que el agua honda funcione igual
  que el hueco de ahora. Revisar la IA en agua baja queda para cuando se
  juegue.

Esta sección no puede crear reglas de juego ni decisiones técnicas. Si durante
la ejecución aparece una, se actualiza y aprueba primero su documento canónico;
el plan solo registra el enlace y el efecto sobre el trabajo.

## Resultado de la implementación

> Completar antes de mover a `completados/`.

## Resultado de la implementación

Completado el 2026-12-13.

- La prueba jugable cambió varias cosas:
  - La costa es más grande y baja en pendiente, con playa de agua baja, una
    franja de profundidad 2 y después el agua honda. Las rocas tienen un
    solo nivel.
  - La ribera tiene menos árboles junto al río y algunos sueltos.
  - El campamento tiene foso solo si hay río, alimentado por un arroyo en
    zigzag. Su rediseño (foso solo con jefe estratega, recinto elevado en
    campo abierto) queda para un plan aparte.
  - El agua se anima con su propio reloj, que no avanza en la pausa del
    jugador.
- Dibujo en la terminal (contrato 15, 4.12):
  - El fondo del agua es un piso como cualquier otro, y el agua pone sus
    caracteres en la fila de su superficie.
  - El agua respeta el corte de altura. La honda solo oculta su propio
    fondo; no tapa lo que tiene detrás.
  - El borde de lo conocido se ve en corte, como el borde del mapa. Lo
    desconocido no tapa terreno ya visto.
  - La sombra es el fondo oscurecido con una trama `░`. Lo que cae encima
    reemplaza la trama.
- Fallas que no son del plan: las mismas que el 065.
