# Plan: armas a distancia, etapa 2 (la IA que tira)

| Campo | Valor |
|---|---|
| ID | PLAN-2026-107 |
| Estado | Completado (2026-12-29) |
| Contrato | [23, §9.1](../../tecnica/acciones/23-armas-a-distancia.md) |

## Hecho

- `se_queda_tirando`: tirar o ir a pelear, en la ventana de una carrera.
- La formación: los que tiran eligen después del jefe, de la casilla más segura.
- No corren en la carga (`acometen`) ni buscan puesto (`puestos_de_ataque`).
- Pruebas de la decisión y de la carga. En «Tiros», cinco semillas: los arqueros se quedan tirando
  hasta vaciar el carcaj, a unos 3 ms por pulso.
