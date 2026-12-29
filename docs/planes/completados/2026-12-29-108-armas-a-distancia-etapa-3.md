# Plan: armas a distancia, etapa 3 (la IA frente a quien tira)

| Campo | Valor |
|---|---|
| ID | PLAN-2026-108 |
| Estado | Completado (2026-12-29) |
| Contrato | [23, §10.8 y §10.9](../../tecnica/acciones/23-armas-a-distancia.md) |

## Hecho

1. **La lectura de los tiros y el tiempo que cuesta.** Lo que se tiran los
   dos bandos por pulso, con la misma regla de la línea y de la cobertura.
   La suman la carga simulada y recibir la carga en formación.
2. **Dónde formar, la alerta, los caminos y el que tira.** Formar a tiro o
   a cubierto; tener a alguien a tiro pone en alerta; los caminos evitan
   los tiros; pegarse al que tira vale por lo que deja de tirar. La
   formación del pulso se guarda.
3. **Los combates de prueba:** arcos cortos desde lejos, una línea con
   arqueros contra una línea, una línea contra cuatro arqueros y
   hostigadores con jabalinas contra guardias.

Pruebas: la lectura de los tiros (`postura/tiros.rs`). Fallan las mismas de
antes: 3 del núcleo, 1 de la app y 39 de la terminal.

## Pendiente

- El fuerte con arqueros en la galería de tiro: falta un fuerte de prueba
  con guardias.
- Resistir bajo los tiros: no se vio en estos combates.
