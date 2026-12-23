# Plan: criminales por lugar

| Campo | Valor |
|---|---|
| ID | PLAN-2026-079 |
| Estado | Completado |
| Creado | 2026-12-15 |
| Actualizado | 2026-12-15 |

## Resultado buscado

Si el grupo comete un crimen en un lugar y queda alguien que lo vio, quien
gobierna ese lugar pasa a tenerlo por enemigo. Desde entonces, en ese lugar
la guardia de la ciudad da la alarma apenas ve al grupo, también en la
calle, y el grupo lo sabe, así que se esconde de ella. En otro lugar, con
otro gobernante, no pasa nada: ser criminal no es universal.

## Referencias

- Diseño: [3.5 sexies](../../diseno/encuentros-generacion-de-escenarios.md),
  «Criminales por lugar», y 3.5 quater, «Vigilar con razón» (las razones).
- Hoja de ruta: [etapa 16](../generacion-de-escenarios.md#16-criminales-por-lugar).
- Contrato 15, 4.16.2 (las razones y los actos), que este plan amplía con
  una sección 4.18 (ya escrita).
- Depende del [PLAN-2026-077](../completados/2026-12-14-77-gente-en-la-calle-y-vigilar-con-razon.md).

## Decisiones del usuario (2026-12-15)

- **Simple y para tirar.** Más adelante habrá distintas moralidades según
  las culturas, y reinos y otras organizaciones políticas más complejas que
  las de hoy. Lo de este plan seguramente se descarte entonces con un
  refactor: tiene que hacer su trabajo y nada más.
- **Lo único que hay para trabajar** es que alguien se vuelva enemigo de
  quien gobierna un lugar.
- **Documentación primero;** el código, cuando la apruebe.

## Propuesta

### La idea: ser buscado es ser enemigo de quien gobierna

No hace falta una razón 4 nueva para vigilar. Ser buscado en un lugar es
ser `EnemigoDe` quien lo gobierna, y eso ya es la razón 3 (diseño, 3.5
quater). Lo nuevo es solo cómo se llega a esa enemistad: cometiendo un
crimen que alguien vio.

### Qué es un crimen

- **Los mismos actos que ya alarman:** un golpe o una herida entre el grupo
  y los otros, recoger lo que el grupo vino a buscar y liberar a un
  cautivo.
- **No importa contra quién.** Todavía no hay una moral que distinga
  víctimas: eso llega con las culturas.
- **Que vean al grupo donde no debería estar** no es crimen si no hizo
  nada.

### Quién lo vio

- **Un testigo** es alguien que no es del grupo, se enteró del grupo
  durante el encuentro (lo vio, recibió un golpe u oyó un grito) y terminó
  vivo, aunque esté herido o se haya ido corriendo.
- **El crimen se sabe** si hubo un acto y queda al menos un testigo.
- Si nadie se enteró, o el grupo mató a todos los que se enteraron, el
  crimen no se sabe.

### Quién lo busca

- **Quien gobierna el lugar del encuentro,** o, si nadie lo gobierna, quien
  gobierna el lugar más cercano que lo abarca. Es el mismo en cuyo nombre
  ya captura la guardia de la ciudad.
- **Si nadie gobierna, no pasa nada.** Hoy solo gobiernan Zahrim (Zarabad)
  y Miraz (Nuris).
- **Si quien gobierna muere en ese mismo encuentro,** nadie busca al grupo.

### Qué cambia en el mundo

- **Cada integrante del grupo que entró al encuentro y sigue vivo** pasa a
  ser `EnemigoDe` quien gobierna, con una relación como las del contenido.
  También los que quedaron cautivos. El rescatado no, porque no entró con
  el grupo.
- Es todo el grupo, no solo quien dio el golpe: los testigos vieron a la
  banda entera.
- Si ya eran enemigos, nada cambia.
- **No se olvida.** Por ahora no se paga ni se perdona. Para volver a
  probar sin la enemistad, se empieza otra partida.

### Qué ve el jugador

- **Al cerrar el encuentro,** si hay alguna enemistad nueva, el texto lo
  dice: «Hubo testigos: desde ahora, Zahrim los tiene por enemigos.»
- **En la ficha** de cada uno aparece «Enemigo de: Zahrim». La ficha ya
  muestra esa relación; no hace falta nada nuevo.

### Qué cambia en el próximo encuentro

Nada nuevo en la vigilancia: es la razón 3.

- **En el lugar del crimen,** y en los que gobierna el mismo, la guardia de
  la ciudad da la alarma al ver al grupo, también en la calle. El grupo lo
  sabe: no entra abiertamente y se esconde de ella.
- **Si quien gobierna es el jefe del encuentro** (atacar su palacio), su
  gente también reconoce al grupo, incluidos los centinelas que lo ven
  pasar por la calle.
- **La gente de la calle sigue igual:** no reconoce a nadie.

### Cómo se haría

- **Core, el encuentro.**
  - La lista de actos que hoy arma `vigilar` se saca a una función, y la
    usan los dos lados.
  - `Encuentro::hubo_acto` se marca en el pulso en que hay un acto. Se
    marca aparte de `vigilar`, que no corre si no hay vigías.
  - `Encuentro::quien_los_busca() -> Option<IdActor>` devuelve el
    `gobernante` que el encuentro ya guarda, si `hubo_acto`, si alguno de
    `enterados` no es del grupo y no murió, y si ese gobernante no murió en
    el encuentro. Si no, devuelve `None`.
- **Core, el mundo.** Hay una operación nueva,
  `OperacionMundo::RegistrarEnemistad { actor, enemigo }`, que se arma como
  `RegistrarEsclavitud`:
  - crea `EnemigoDe` si no hay ya una entre los dos, en cualquier sentido;
  - rechaza a alguien que sea enemigo de sí mismo y a los actores
    desconocidos;
  - avisa con `CambioConfirmado::EnemistadRegistrada`.
- **App.**
  - Al cerrar el encuentro, en el mismo bloque que registra los
    cautiverios, si hay a quién: una `RegistrarEnemistad` por cada
    integrante del grupo vivo, sin el rescatado.
  - El ataque recuerda a quien los busca para la línea del texto de cierre.
- **Terminal:** nada.

## Alcance

### Incluido

- El crimen visto, calculado en el encuentro.
- La operación del mundo que registra la enemistad.
- Aplicarla al cerrar el encuentro y decirlo en el texto de cierre.

### No incluido

- Moral según la cultura: qué es crimen, para quién y contra quién.
- Reinos y otras organizaciones políticas.
- Gobernantes nuevos: siguen siendo Zahrim y Miraz.
- Que la gente de la calle reconozca a los buscados.
- Disfraces y apariencias.
- Que la enemistad se olvide, se pague o se perdone.
- Que cada testigo recuerde a quién vio.
- El resto del juego (eventos, conversaciones) no mira todavía esta
  enemistad.

## Precondiciones

- [x] La propuesta, aprobada por el usuario (2026-12-15).

## Pasos

1. [x] El crimen visto en el encuentro: la lista de actos compartida,
   `hubo_acto` y `quien_los_busca`.
2. [x] `RegistrarEnemistad` en el mundo.
3. [x] Aplicarla al cerrar el encuentro y agregar la línea al texto de
   cierre.
4. [x] Pruebas críticas, chicas:
   - un golpe con un testigo vivo hace que alguien busque al grupo; si el
     único que se enteró muere, nadie lo busca;
   - `RegistrarEnemistad` crea la relación una sola vez.
5. [x] Prueba jugable del usuario:
   - en Zarabad, atacar a alguien en la calle con gente cerca;
   - al cerrar, el texto dice que hubo testigos, y la ficha del jugador
     dice «Enemigo de: Zahrim»;
   - otro ataque en Zarabad: la guardia de la ciudad da la alarma al ver al
     grupo, y el grupo se esconde de ella;
   - en Nuris no cambia nada.
6. [x] Cierre: contrato 15, 4.18; la razón 4 del contrato y del diseño;
   la hoja de ruta; el plan a `completados/`.

## Verificación

- [x] `cargo test --release` en el core y la app sin fallas nuevas (hoy
      fallan 7 en el core y 1 en la app, de antes).
- [x] `cargo clippy` sin advertencias nuevas.
- [x] Los dos binarios rearmados.
- [x] La prueba jugable, hecha por el usuario.
- [x] Se cumplieron los controles y la definición de terminado de
      `docs/metodologia-desarrollo.md`.

## Riesgos y decisiones operativas

- **Una partida con un crimen cambia las pruebas siguientes** en ese lugar:
  el grupo pasa a esconderse. Para probar sin el crimen, se empieza otra
  partida.
- **El testigo es amplio:** cuenta también quien solo oyó un grito.
  Alcanza para esta versión.
- **Pruebas de la app que miran el texto de cierre** pueden necesitar un
  ajuste mínimo.

Esta sección no puede crear reglas de juego ni decisiones técnicas. Si durante
la ejecución aparece una, se actualiza y aprueba primero su documento canónico;
el plan solo registra el enlace y el efecto sobre el trabajo.

## Resultado de la implementación

- Fecha de finalización: 2026-12-15
- Resultado: un crimen visto vuelve al grupo enemigo de quien gobierna el
  lugar; el texto de cierre lo dice y la razón 3 hace el resto.
- Verificaciones ejecutadas: `cargo test --release` en el core (las 7 de
  antes fallan) y en la app (solo la de acampar, de antes); `cargo clippy`
  sin avisos nuevos; binarios rearmados; prueba jugable del usuario.
- Desviaciones respecto del plan: ninguna.
- Trabajo posterior: sigue el PLAN-2026-076.
