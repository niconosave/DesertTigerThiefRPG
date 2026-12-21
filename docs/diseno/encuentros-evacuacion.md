# Encuentros: la evacuación

| Campo | Valor |
|---|---|
| Estado | Propuesta, sin código (2026-12-21) |
| Plan | [PLAN-2026-093](../planes/pendientes/2026-12-21-93-combate-carga-formacion-y-evacuacion.md), etapa 3 |

## 1. El problema

Tres lugares del código deciden por separado quién carga a quién, y se pueden
bloquear entre sí. En la prueba de la copa, el grupo quedó unos 300 pulsos
parado en la salida:

1. Nadin llegó con la copa, pero no podía irse porque Ashur seguía caído adentro.
2. Tampoco podía volver: quien lleva el tesoro «no vuelve por nadie».
3. Ocupaba la única casilla de salida, así que Rashak no podía sacar a Tamin.
4. Con Ashur caído, el juego elegía «Auxiliar» en cada pulso, aunque nadie
   tuviera las manos libres.

## 2. Reglas

1. **Cada uno lleva una sola cosa:** una persona o el tesoro.
2. **Primero las personas, después el tesoro.** Quien lleva el tesoro puede
   soltarlo para levantar a alguien.
3. **A una persona no se la suelta**, aunque estén por alcanzar a quien la lleva.
   Solo queda en el suelo si cae quien la carga.
4. **Las manos se reparten en un solo lugar.** El plan mira qué hay para llevar y
   quién está libre, y le da a cada uno lo más cercano. El reparto se mantiene
   mientras se pueda cumplir.
5. **La salida no se ocupa para esperar.** Quien no puede irse deja libre la
   casilla.
6. **En plena pelea no se levanta a nadie.** Esto rige al salir y al retirarse.

## 3. Al llegar al borde

Quien llega deja afuera lo que lleva, sea una persona o el tesoro. Si adentro no
queda nadie ni nada, sale. Si queda, mira **si los persiguen de cerca**:

| | Qué hacen |
|---|---|
| **No los persiguen de cerca** | Vuelve por lo siguiente, sin preguntar. |
| **Los persiguen de cerca y queda un compañero** | Decidís vos: volver por él o irse. |
| **… y tu personaje está caído** | Se van solos. |
| **Los persiguen de cerca y solo queda el tesoro** | Se van. |

Es un solo modo para salir tranquilos y para escapar: lo único que cambia es esa
respuesta.

### Qué es «de cerca»

> Hay un enemigo que los persigue a 10 casilleros o menos de la salida.

- Se cuentan pasos caminando: un guardia detrás de una pared no está cerca.
- «Los persigue» es que sabe de ellos y va a buscarlos. No cuenta el que sigue
  en su puesto sin enterarse.

Es una cuenta simple a propósito. Casi siempre los enemigos les pisan los
talones o no hay nadie, así que no vale la pena calcular cuánto tardaría cada
uno.

### Si decidís volver

Va quien tenga las manos libres y llegue antes. No se vuelve a preguntar por el
mismo compañero hasta que lo saquen o ya no se pueda llegar a él. «Volver» solo
se ofrece si alguien libre puede llegar.

### Si el que queda adentro es tu personaje

**Toman la misma decisión que con cualquiera:** si los persiguen de cerca, lo
abandonan. Si un enemigo lo alcanza, queda cautivo.

**Para después:** que la partida se adapte a eso. Hoy el mundo ya registra quién
te capturó, pero desde el mapa solo podés acampar.

## 4. El caso de la copa, con estas reglas

1. Nadin llega y deja la copa afuera. Libera la salida.
2. Rashak llega y deja a Tamin afuera.
3. Ashur sigue adentro. Si no los persiguen de cerca, vuelve el más cercano de
   los dos. Si los persiguen, y como Ashur es el personaje del jugador, se van.

## 5. Lo que se conserva

- La escolta que rodea al rescatado o a quien lleva el tesoro.
- No ir a buscar a un caído por un camino donde alcanzan varios enemigos.
- El rescatado que puede caminar va solo a la salida.

## 6. Dónde toca el código

En `crates/desert-tiger-core/src/encuentros/`:

| Parte | Hoy | Cambio |
|---|---|---|
| Quién carga a quién | `direccion/planes.rs`, `decidir_generico`; `maniobras/escoltar.rs`, `decidir_escolta`; `reparto.rs`, `encargo_evacuar` | Un solo reparto de manos, en el plan. |
| Dejar afuera y volver | `reglas/mover.rs`, `Intento::Salir` | También para el tesoro. |
| Tesoro afuera | `resultado.rs`: el bien extraído exige un portador que haya salido | Aceptar que lo dejaron afuera. |
| Soltar el tesoro | No existe | Regla nueva junto a `reglas/soltar.rs`. |
| Preguntar | `salida_retenida`, `auxilio_posible` y `responder_evacuacion`; `planes/oportunidades.rs` | La pregunta de la sección 3, solo con manos libres. |

## 7. Cómo se comprueba

- La partida de la copa termina, y ninguna queda parada en la salida.
- Casos con dos cargas y dos libres, con un rescatado y dos caídos, y con la
  copa y un caído; cada uno, perseguidos y sin perseguir.
- Las pruebas de rescate que ya existen y el banco, antes y después.
