# Plan: campamento según su jefe

| Campo | Valor |
|---|---|
| ID | PLAN-2026-074 |
| Estado | Completado |
| Creado | 2026-12-13 |
| Actualizado | 2026-12-13 |

## Resultado buscado

No todo campamento tiene un foso o un barranco. Si el jefe es `estratega`,
hizo cavar alrededor; si no, eligió un lugar elevado y acampó arriba de una
loma, a la que se sube por barrancas. El cerco macizo, que parecía una
muralla, desaparece.

## Referencias

- Diseño: [4.2, campamento](../../diseno/encuentros-generacion-de-escenarios.md).
- Contrato 15, 4.5.

## Pasos

1. [x] Diseño y contrato: la defensa según el jefe.
2. [x] `Defensa::{Cavada, Elevada}` en `Receta::Campamento`, deducida del
   responsable de la misión. Característica `estratega` en el vocabulario.
3. [x] Receta: `Barrera::Loma` en lugar del cerco; la barranca es una
   escalera de un nivel en cada carril de cada paso.
4. [x] Agua hundida: el río, el vado, el arroyo y el foso, con bajadas de
   un escalón; el arroyo sale del río más cercano.
5. [x] Sin lugar marcado, el cautivo o el tesoro quedan cerca del jefe,
   atados a algo si se puede, y no en la esquina más lejana.
6. [x] Prueba jugable del usuario, cambiando las características del jefe y
   del lugar.

## Verificación

- [x] `cargo test` en el core y la app sin fallas nuevas.
- [x] `cargo clippy` sin advertencias nuevas.
- [x] Prueba jugable del usuario.

## Riesgos y decisiones operativas

- Kazir no es `estratega`: su campamento en Lomas de Anir pasa del
  barranco a la loma.
- Los matorrales alrededor de la loma quedan para el plan 073 (muebles y
  plantas).

## Resultado de la implementación

Completado el 2026-12-13.

- `Receta::Campamento(Terreno, Defensa)`; la defensa sale del responsable
  de la misión (`estratega` → `Cavada`).
- La loma reemplaza al cerco. El río, el vado, el arroyo y el foso están
  hundidos un nivel, con bajadas de un escalón (`Fondo::bajadas`).
- Sin lugar marcado, lo valioso queda a 2 a 4 casillas del jefe, atado a
  algo si se puede (`junto_al_jefe`, contrato 15, 4.6).
- El usuario cambió los caracteres de la rompiente y de la corriente en
  `assets/terminal/agua.ron`.
- Fallas que no son del plan: las mismas que el 065.
