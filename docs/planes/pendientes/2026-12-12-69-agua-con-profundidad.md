# Plan: agua con profundidad

| Campo | Valor |
|---|---|
| ID | PLAN-2026-069 |
| Estado | Pendiente: se empieza después del PLAN-2026-066 |
| Creado | 2026-12-12 |
| Actualizado | 2026-12-12 |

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
- Agua en las calles del puerto, salvo que salga gratis con la misma regla.

## Precondiciones

- PLAN-2026-066 completado.

## Pasos

1. [ ] Diseño: profundidad del agua, qué se pisa y qué no (4.1).
2. [ ] Contrato 15: casilla de agua en el plano, recetas que la usan y
   dibujo en la terminal (4.4, 4.5, 4.12).
3. [ ] Plano, movimiento y análisis con agua baja y honda.
4. [ ] Recetas: vado, franjas del pantano y barreras de agua.
5. [ ] Terminal: patrones del mapa y segundo patrón de olas y corriente.
6. [ ] Prueba jugable del usuario, cambiando las características de la
   Costa Ámbar.

## Verificación

- [ ] `cargo test` en el core y la app sin fallas nuevas.
- [ ] `cargo clippy` sin advertencias nuevas.
- [ ] Prueba jugable del usuario.
- [ ] Se cumplieron los controles y la definición de terminado de
      `docs/metodologia-desarrollo.md`.

## Riesgos y decisiones operativas

- Para que la IA no se trabe, alcanza con que el agua honda funcione igual
  que el hueco de ahora. Revisar la IA en agua baja queda para cuando se
  juegue.

Esta sección no puede crear reglas de juego ni decisiones técnicas. Si durante
la ejecución aparece una, se actualiza y aprueba primero su documento canónico;
el plan solo registra el enlace y el efecto sobre el trabajo.

## Resultado de la implementación

> Completar antes de mover a `completados/`.
