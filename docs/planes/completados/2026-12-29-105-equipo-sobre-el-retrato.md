# Plan: el equipo puesto sobre el retrato

| Campo | Valor |
|---|---|
| ID | PLAN-2026-105 |
| Estado | Completado; falta que el usuario lo mire |
| Creado | 2026-12-29 |
| Actualizado | 2026-12-29 |

## Resultado buscado

En el montaje de la viñeta antes del combate, cada pieza deja la mesa y queda
puesta sobre el busto de su dueño. La armadura y el casco toman la forma de
cada personaje a partir de su mapa del cuerpo. El escudo asoma desde abajo y
la lanza queda parada atrás.

## Referencias

- Diseño: [el equipo puesto sobre el retrato](../../diseno/equipo-sobre-el-retrato.md).
- Contrato técnico: [22. El equipo puesto sobre el retrato](../../tecnica/acciones/22-equipo-sobre-el-retrato.md).
- La viñeta y su montaje: [contrato 21, §10](../../tecnica/acciones/21-preparacion-antes-del-combate.md#10-lo-que-se-ve)
  y el [PLAN-2026-103](../completados/2026-12-28-103-preparacion-antes-del-combate.md).
- La grilla de partes del cuerpo, ya en el código: commit 78fb7f0.

## Alcance

### Incluido

- La `T` en la grilla (contrato 22, §2).
- Ponerse una pieza: píxeles de medio carácter, el borde, el orden y la vuelta
  a caracteres (contrato 22, §3).
- Las cuatro armaduras y sus materiales (§4).
- Los dos cascos, con la crin y la ranura del cerrado (§5).
- Los tres escudos y la lanza: dibujos nuevos y dónde van (§6).
- El montaje con todas las piezas (§7).
- La vista de prueba `--vestidor` (§9).

### No incluido

- Lo que el contrato 22 deja fuera de alcance (§13).
- Redibujar el cuello de Ashur y de Nadin sin la malla: lo hace el usuario.

## Precondiciones

- El visto bueno del usuario al contrato 22 y a sus decisiones abiertas (§8).
  Para la etapa 1 no hace falta ninguna: la `N` y la `T` ya están resueltas.

## Pasos

Un commit por etapa.

1. [x] **La grilla.** La `T` y la leyenda de los tres `.ron`; se suben
   las tres grillas. El juego vuelve a arrancar.
2. [x] **Ponerse una armadura.** Los píxeles, el borde, el orden y la vuelta a
   caracteres; la malla, el gambesón, las escamas y el cuero. La vista
   `--vestidor`, para que el usuario los mire y los ajustemos.
3. [x] **El casco.** El abierto y el cerrado: el metal, la crin y la ranura.
   Se miran en `--vestidor`.
4. [x] **El escudo y la lanza.** Los cuatro dibujos nuevos, sacados de los
   bocetos, y dónde van.
5. [x] **El montaje.** Todas las piezas, en orden; cada una sabe qué es; el
   avance, en un solo lugar; las armas del cinturón dejan la mesa sin dibujarse.
6. [x] **Cierre.** Las pruebas críticas (contrato 22, §12) y los documentos.

## Verificación

- [x] Las pruebas críticas del contrato 22, §12, pasan.
- [x] Las que ya fallaban siguen siendo las mismas: 3 en core, 1 en app y 39
      en la terminal.
- [ ] El usuario mira `--vestidor` y la viñeta, y da el visto bueno.
- [ ] Se cumplieron los controles y la definición de terminado de
      `docs/metodologia-desarrollo.md`.

## Riesgos y decisiones operativas

- **El casco es lo más difícil**, según el usuario. Por eso la armadura va
  primero (etapa 2) y el casco después, los dos con la vista de prueba para
  ajustar mirando.
- **Los colores de los materiales** son una primera versión: se ajustan con
  el usuario en las etapas 2 y 3.
- **Hasta que el usuario redibuje el cuello** de Ashur y de Nadin, con la
  coraza o sin armadura se sigue viendo la malla dibujada en el cuello. Con
  las otras armaduras queda tapada.

Esta sección no puede crear reglas de juego ni decisiones técnicas. Si durante
la ejecución aparece una, se actualiza y aprueba primero su documento canónico;
el plan solo registra el enlace y el efecto sobre el trabajo.

## Resultado de la implementación

- Fecha de finalización: 2026-12-29.
- Resultado: el equipo se arma sobre el retrato con píxeles de medio
  carácter (`desert-tiger-app/src/retrato_vestido.rs`), como la última capa.
  En el montaje dejan la mesa todas las piezas y quedan puestas sobre su
  dueño; las armas del cinturón no se dibujan. Vista de prueba:
  `--vestidor`, con todo el grupo y Rashak.
- Verificaciones ejecutadas: `cargo test --release` por paquete. Pasan las
  pruebas nuevas (la T, el casco abierto y el cerrado, sin marcas, el borde,
  la vuelta a caracteres y el orden del montaje). Las que fallaban son las
  mismas: 3 en core, 1 en app y 39 en la terminal.
- Desviaciones respecto del plan: las etapas 2 a 5 van en un solo commit
  (comparten el armado). La crin va solo con el casco cerrado: en el abierto
  quedaba flotando (contrato 22, §5).
- Trabajo posterior: ajustar colores y dibujos con el usuario mirando
  `--vestidor`; redibujar el cuello de Ashur y de Nadin sin la malla.
