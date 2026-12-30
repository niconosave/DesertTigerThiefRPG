# Puertas de calle, cerradas de noche

| Campo | Valor |
|---|---|
| Estado | ~~Propuesta; espera el visto bueno del usuario~~ Aprobado por el usuario (2026-12-27), con los cambios de §3.2 y §3.5 |
| Fecha | 2026-12-27 |
| Relacionado | [Caminos de infiltración](./caminos-de-infiltracion.md), [contrato 20](../tecnica/acciones/20-caminos-de-infiltracion.md) §5.4 y §8.13 |

## 1. Lo que pidió el usuario

Pedido del 2026-12-27:

- **De noche se cierran con llave las puertas que dan a la calle.** No todas
  las puertas: las de adentro quedan como están.
- **Las recetas arman distintos tipos de puerta**, aunque se vean igual: de
  calle, de adentro, y reforzadas para los fuertes.
- **Los guardias tienen llave.**
- **Rashak pasa a ser ladrón.**
- Para qué: poder ver en el juego cómo se fuerza una cerradura y cómo se
  derriba una puerta (contrato 20, §8.13). Hoy casi no pasa nunca.

## 2. Cómo está hoy

- **Solo hay dos puertas con llave:** las rejas de la alcantarilla del
  palacio y del gran puerto. Las demás puertas nunca tienen llave.
- **Los del lugar ya tienen la llave.** Las reglas solo le prohíben al grupo
  abrir una puerta con la llave echada (`reglas/abrir.rs`). Los guardias, los
  sirvientes y la gente ya la abren como cualquier puerta. Esta parte ya
  existe.
- **El grupo solo sabe abrir una puerta con llave si está en el camino de
  infiltración que eligió.** Ahí uno va al pie y la fuerza o la derriba,
  mientras los demás esperan (§11.10). En cualquier otro lugar, para el
  grupo una puerta con llave es una pared. Esto vale también al asaltar, al
  huir o al buscar al objetivo.
- **Quien es cerrajero y fuerte prueba primero con la ganzúa.** Después de
  3 fallos, pasa a derribar.
- **En el contenido nadie es cerrajero, y nadie tiene la clase ladrón.**
  Rashak es fuerte y no tiene clase: pelea como «persona».

## 3. Propuesta

### 3.1 Tipos de puerta

Cada puerta lleva su tipo, que pone la receta al armarla:

- **De calle:** da de afuera hacia adentro. Por ejemplo, la puerta de una
  casa a la calle, la principal y la de servicio del palacio, o la del
  zaguán del gran puerto.
- **De adentro:** entre dos lugares de adentro.
- **Reforzada:** la de la muralla del fuerte y su poterna.

Se ven igual que hoy.

### 3.2 ~~De noche~~ Mientras la gente duerme

- ~~**Con la franja «noche» o «madrugada»,** las puertas de calle y las
  reforzadas empiezan con la llave echada.~~
- ~~**De día** quedan como hoy, sin llave.~~
- ~~*(Agregado mío)* «Anochecer» todavía cuenta como día: hay gente en la
  calle.~~
- **Corrección del usuario (2026-12-27):** las puertas se cierran en
  cualquier franja en la que la gente duerme. Sale de la tabla de horarios
  (`generacion/horario.rs`): una franja en la que duerme alguien de la gente
  de las casas. Hoy son la noche y la madrugada. Si la tabla cambia, la regla
  la sigue sola.
- En esas franjas, las puertas de calle y las reforzadas empiezan con la
  llave echada. En las demás quedan como hoy, sin llave.
- **Para después:** en un barrio pobre, muchas casas no tendrían cerradura,
  y su gente trabaría la puerta de otra forma. Va a
  [mejoras futuras](../pendientes/mejoras-futuras.md).

### 3.3 Cuánto cuesta abrirlas

- **Puerta de calle:** igual que la reja de hoy. La misma cerradura y lo
  mismo para derribarla.
- **Reforzada:** *(agregado mío)* cuesta más derribarla. La ganzúa cuesta lo
  mismo.

### 3.4 El grupo abre cualquier puerta con llave que le cierre el paso

Es la parte grande del trabajo, y la que más cambia la IA.

- **Hoy** solo se sabe hacer en el camino de infiltración elegido.
- **Con esta propuesta** valdría para cualquier ruta del grupo: entrar a una
  casa, asaltar, buscar al objetivo o salir.
- **Cómo:** la puerta con llave deja de ser una pared para el grupo. Pasa a
  ser un paso más lento, si alguien del grupo todavía puede intentarlo.
  Cuando la ruta de uno llega a una puerta así, ese va al pie y la fuerza o
  la derriba, igual que hoy en el camino elegido, y los demás esperan detrás.
- **Por qué hace falta:** sin esto, de noche el grupo no podría entrar a una
  casa cuya única entrada es una puerta de calle con llave, y se trabaría.
- **Lo que sigue igual:** derribar se oye, como hoy. La ganzúa no.

### 3.5 Rashak

- **Recibe la clase ladrón.** Va a pelear con espada y escudo chico, y deja
  ver los caminos para ojos de ladrón.
- ~~**Pregunta:** ¿también le damos «cerrajero»?~~ **Sí** (usuario,
  2026-12-27). Con las dos características se ven la ganzúa y, si falla 3
  veces, el golpe.

## 4. Cómo se prueba

- **Ganzúa:** en el menú de desarrollador, «Hora de los ataques: noche» o «madrugada».
  Atacar una casa en las calles, con Rashak en el grupo.
- **Derribar:** lo mismo, pero sin «cerrajero», o cuando la ganzúa falla 3
  veces.
- **Fuerte:** de noche, ver que la puerta de la muralla cuesta más.
- **Pruebas automáticas, solo las críticas:**
  - de noche, la puerta de calle de la casa tiene llave y la de adentro no;
  - el grupo entra a la casa forzando o derribando;
  - un guardia pasa por una puerta con llave.

## 5. Riesgos

- **Más trabas:** abrir puertas fuera del camino es lógica nueva en las
  rutas del grupo. Se mide con el banco y con `errores_prueba_jugable`.
- **Velocidad:** el paso por una puerta con llave suma un caso en las rutas.
  Se mide con `medicion_pulsos`.
- **El banco puede cambiar** si algún escenario del banco pasa de noche. Hoy
  todos pasan de tarde, así que no debería cambiar.

## 6. Preguntas para el usuario

~~1. ¿Rashak también es cerrajero (§3.5)?~~ Sí.
~~2. ¿Está bien que la reforzada solo cueste más de derribar, y que «anochecer»
   cuente como día (§3.2 y §3.3)?~~ Aprobada la reforzada; las franjas, como
   dice §3.2.
~~3. ¿Está bien que el grupo aprenda a abrir puertas con llave en cualquier
   ruta (§3.4)?~~ Aprobado.

## 7. Implementación (2026-12-27)

- **Rashak:** `ladron` y `cerrajero` en `bandido.ron`.
- **Tipos de puerta:** `TipoPuerta` (`Adentro`, `Calle`, `Reforzada`) en la
  puerta, y `Plano::puerta_de` en las recetas:
  - **de calle:** las de las casas (calles y casa), la principal y la de
    servicio del palacio, y las del recinto del gran puerto que dan a las
    calles;
  - **reforzadas:** la puerta de la muralla del fuerte y su poterna;
  - **de adentro:** todas las demás.
- **Mientras la gente duerme:** `horario::duerme_la_gente` mira la tabla de
  horarios y `Plano::echar_llaves` cierra con llave las de calle y las
  reforzadas.
- **Reforzada:** *(agregado mío)* se derriba con 19 o más, en vez de 17.
- **El grupo abre cualquier puerta con llave:**
  - **Las reglas.** Ir hacia una puerta con llave es forzarla, si es
    cerrajero y le quedan intentos, o si no derribarla. Lo intenta uno solo
    por puerta en cada pulso, y los demás esperan.
  - **La ruta.** Para el grupo, la puerta con llave es un paso propio
    (`ClasePaso::ConLlave`), mientras alguien todavía pueda intentarlo. Lleva
    4 pulsos *(agregado mío)*. En la ruta cuesta como dar la vuelta a una
    manzana (`COSTO_RUTA_CON_LLAVE`, 40) *(agregado mío)*, para que forzar
    una casa no sea un atajo.
- **Al explorar,** el grupo deja para después lo que solo se alcanza por una
  puerta con llave. Si una casa tiene otra entrada sin llave, entra por esa.
  Se encontró en la prueba: el grupo forzaba casas para cruzarlas y salir
  por una ventana.
- **Prueba:** `de_noche_las_puertas_de_calle_tienen_llave_y_el_grupo_las_abre`.
- **Velocidad:** 219 contra 216 en la suma de las medias, medidos uno tras
  otro el mismo día. Es ruido.
- **Banco:** no cambió.
- **Pruebas:** las mismas fallas de antes, más la nueva, que pasa.

## 8. Prueba jugable (2026-12-27)

- **Anduvo bien**, según el usuario.
- **Una traba: quien agotó sus intentos tapaba la puerta.** Pasó en la
  retirada (registro `encuentro-1798388814-15.log`):
  - Ashur llegó primero a la puerta de calle, la golpeó 3 veces sin éxito y
    se quedó al pie esperando.
  - Nadin y Rashak quedaron en fila detrás. Rashak podía abrirla, pero no
    llegaba.
  - **Arreglado, como trepar:** quien ya no tiene intentos deja de pasar por
    esa puerta en sus rutas (`Ficha::abre_con_llave`). Se corre, la abre otro
    y después pasa.
- **Sigue abierto,** y el usuario lo va a pensar: si nadie del grupo puede
  abrirla, la puerta vuelve a ser una pared. Si era la única salida, el
  grupo queda encerrado. Va a la [deuda técnica](../pendientes/deuda-tecnica.md).

## 9. La puerta que no cede: decide el jugador

Cuando uno del grupo agota sus intentos con una puerta con llave, se le pregunta
al jugador **solo si ya hay otro camino** a donde iba sin pasar por puertas con
llave. Si no hay otro camino, no se pregunta: siguen intentando los que todavía
pueden, como hasta ahora.

Opciones:

- **Seguir intentando:** el que falló recupera sus intentos.
- **Buscar otro camino:** para el grupo esa puerta pasa a ser una pared. Nadie
  vuelve a intentar con ella en lo que queda del encuentro.
- **Retirarse:** solo aparece si no se estaban retirando ya.

## 10. Lo mismo al trepar y al saltar

Pedido del usuario: la lógica es la misma. Cuando uno del grupo cae (o queda
agarrado) con su último intento de trepar o de saltar, y llega a donde iba por
otro camino sin trepadas ni saltos, se le pregunta al jugador:

- **Seguir intentando:** recupera sus intentos de trepar y de saltar.
- **Buscar otro camino:** sigue por el camino sin trepadas, como ya hacía.
- **Retirarse:** solo si no se estaban retirando.

Sin otro camino no se pregunta. A diferencia de la puerta, no queda ninguna
pared descartada: al moverse sin fallar recupera los intentos (regla del
contrato 17) y podría volver a probar más adelante; si vuelve a agotarlos, se
pregunta de nuevo.
