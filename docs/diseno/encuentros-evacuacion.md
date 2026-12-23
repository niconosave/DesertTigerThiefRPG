# Encuentros: la evacuación

| Campo | Valor |
|---|---|
| Estado | Repaso del código (2026-12-22); reparto, salir y tesoro hechos (5.2); falta «de cerca» y la pregunta (5.3) |
| Plan | [PLAN-2026-093](../planes/pendientes/2026-12-21-93-combate-carga-formacion-y-evacuacion.md), etapa 5 |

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

## 6. Lo que hoy decide la evacuación, pieza por pieza

Repaso del código (2026-12-22), en `crates/desert-tiger-core/src/encuentros/`.

### Qué pasa hoy en la traba de la copa

La prueba `evacuacion_la_copa_en_la_salida_no_traba_al_resto` arma el estado
del registro y se traba igual, pulso tras pulso:

1. Nadin, con la copa, está en la salida y pide «salir». La regla de salir
   (`reglas/mover.rs`) solo lo deja irse si no queda ningún caído adentro, así
   que se queda parado en la casilla.
2. Rashak, cargando a Tamin, va a la salida, pero la casilla está ocupada:
   espera.
3. `salida_retenida` ve al protegido en la salida y a Ashur sin nadie que vaya
   por él, y abre la pregunta. Hay alguien que llega (Rashak), así que se
   ofrece «Auxiliar»; como Ashur es el jugador y está caído, se elige solo.
4. «Auxiliar» suelta la escolta, pero nadie tiene las manos libres: Nadin es
   el protegido («no vuelve por nadie») y Rashak ya carga a Tamin. Nadie va, y
   en el pulso siguiente se repite todo.

Sin conocer el lugar donde cayó Ashur nadie ve un camino hasta él: se ofrece
solo «Abandonar», se elige solo y salen sin él.

### Las piezas

| Pieza | Dónde | Qué hace hoy | Queda, cambia o desaparece |
|---|---|---|---|
| Portadores en la escolta | `maniobras/escoltar.rs`, `decidir_escolta` | Con rivales a la vista, reparte a los caídos entre los libres, primero el rescatado, y guarda un custodio junto al protegido. | **Cambia.** El reparto sale de acá y pasa al reparto único; la escolta solo rodea. |
| Portadores sin rivales | `planes.rs`, `decidir_generico` | En Salir y Retirada, cada libre que no es el protegido ni carga a nadie toma al caído más cercano por ruta. | **Cambia.** Mismo paso al reparto único. |
| Elegir caído al evacuar | `reparto.rs`, `encargo_evacuar` | Quien evacúa busca el caído más cercano que le toca (o cualquiera, si no tiene papel), salvo que el camino pase donde alcanzan varios rivales; si no, va a la salida. | **Cambia.** Deja de elegir: cumple lo que le dio el reparto. Se conserva el veto del camino expuesto, ahora dentro del reparto. |
| El protegido no vuelve | `decidir_generico` y `auxilio_posible` | El rescatado o quien lleva el tesoro no busca a nadie. | **Cambia.** El rescatado sigue sin buscar a nadie; quien lleva el tesoro puede soltarlo para levantar a alguien (regla 2). |
| Custodio y `soltar_custodio` | `decidir_escolta`, `responder_evacuacion`, `pulso.rs` | «Auxiliar» suelta al custodio para que vaya por el caído; se vuelve a poner cuando no quedan caídos. | **Desaparece.** Con el reparto único no hace falta un permiso aparte: el reparto ya decide quién va. |
| Salir con un cargado | `reglas/mover.rs`, `Intento::Salir` | Deja afuera a quien carga; quien carga sale solo si no queda ningún caído adentro y, si no, se queda en la salida. | **Cambia.** Deja afuera lo que lleva (persona o tesoro) y, si tiene algo que buscar, vuelve; si no, sale. Nunca se queda en la casilla (regla 5). |
| Salir con el tesoro | `reglas/mover.rs` y `arrastrar_cargados` | El tesoro sale cuando sale su portador. | **Cambia.** Se puede dejar el tesoro afuera sin salir. |
| Tesoro afuera | `resultado.rs`, `extraccion_fuera` | Exige que el tesoro esté fuera (`botin.fuera`). | **Queda.** Ya mira el tesoro y no al portador; solo hay que marcarlo fuera al dejarlo. |
| Tomar el tesoro | `reglas/recoger.rs`, `tomar_objeto` | Lo toma quien llega si nadie lo tiene. | **Queda**, con la condición de tener las manos libres (regla 1). |
| Levantar a un caído | `reglas/recoger.rs`, `recoger` | Carga a uno solo por vez. | **Cambia.** Tampoco si lleva el tesoro (regla 1). |
| Soltar | `reglas/soltar.rs` | Suelta a la persona que carga. | **Cambia.** Suelta el tesoro, que queda en el suelo donde está. A una persona no se la suelta (regla 3); hoy no hay quien la suelte por decisión, solo el que cae. |
| Abrir la pregunta | `pulso.rs` y `salida_retenida`; `evaluar_conclusion` | Pregunta cuando el protegido está en la salida con caídos sin portador, o cuando el grupo se traba, o cuando todos los de adentro cayeron con alguien afuera. | **Cambia.** Se pregunta al llegar al borde, según «de cerca» (sección 3). `salida_retenida` desaparece. Lo de `evaluar_conclusion` (todos caídos adentro y alguien afuera) queda. |
| Opciones de la pregunta | `oportunidades.rs` con `auxilio_posible` | «Auxiliar» si alguien de adentro llega a un caído; si no, solo «Abandonar». | **Cambia.** «Volver» solo si alguien con las manos libres llega, contando a los que ya salieron y a quien deja el tesoro. |
| Elegir por el jugador caído | `ofrecer_oportunidad` y `por_defecto` | Elige «Auxiliar» si está. | **Cambia.** Sigue la tabla de la sección 3: sin persecución de cerca vuelven sin preguntar; con persecución y el jugador caído, se van. |
| Respuesta | `responder_evacuacion` | «Abandonar» deja a los caídos para siempre; «Auxiliar» suelta al custodio. | **Cambia.** «Irse» igual que «Abandonar»; «Volver» deja al compañero en el reparto y no se pregunta otra vez por él. |
| Los que salieron | `puede_actuar` (`!salio`) | Afuera ya no actúan ni vuelven. | **Cambia.** Quien dejó algo en el borde sigue adentro, parado en la salida un pulso; solo sale de verdad cuando se va. |
| Pendientes | `pendientes_evacuacion` | Caídos del grupo adentro, sin portador ni abandonados. | **Queda.** Es la lista que mira el reparto. |
| Nadie levanta en plena pelea | paso 2.4 del plan | En ningún bando se levanta a un caído mientras se pelea. | **Queda** (regla 6), también al salir y al retirarse. |
| Escolta alrededor del protegido | `encargo_escolta` | Rodea al rescatado o a quien lleva el tesoro, del lado de los rivales. | **Queda** (sección 5). |
| Rescatado que camina | `decidir_escolta`, `Papel::Evacuado` | Va solo a la salida. | **Queda.** |
| Planes que evacúan | `TipoPlan::evacua` (Salir y Retirada) | Los dos planes llevan a sus caídos. | **Queda.** El reparto único vale para los dos. |

### Lo nuevo

- **El reparto de manos**, una función del plan que corre al decidir Salir o
  Retirada: mira qué queda para llevar (caídos y tesoro, primero las
  personas) y quién tiene las manos libres, adentro o recién llegado al
  borde, y le da a cada uno lo más cercano por ruta, salvo un camino
  expuesto. Lo guarda en el plan, como el arrime, y lo conserva mientras se
  pueda cumplir.
- **«De cerca»**: un enemigo que sabe de ellos y va a buscarlos, a 10 pasos
  caminando o menos de la salida.
- **Dejar en el borde**: quien llega deja lo que lleva y queda libre para el
  reparto.

## 7. Cómo se comprueba

- La partida de la copa termina, y ninguna queda parada en la salida.
- Casos con dos cargas y dos libres, con un rescatado y dos caídos, y con la
  copa y un caído; cada uno, perseguidos y sin perseguir.
- Las pruebas de rescate que ya existen y el banco, antes y después.
