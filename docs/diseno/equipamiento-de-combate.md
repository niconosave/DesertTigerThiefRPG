# Equipamiento de combate

| Campo | Valor |
|---|---|
| Estado | Borrador, tercera vuelta con las respuestas del usuario (2026-12-23), sin código. Lo dicho por el usuario va como regla; lo marcado «propuesta» falta confirmarlo |
| Rama | `feature/acrobatics-n-equipment` |
| Técnica | Pendiente: se escribe después de este documento |
| En paralelo | [Acciones acrobáticas](./acciones-acrobaticas.md), que desarrolla otra IA al mismo tiempo (§11) |

## 1. Qué se busca

Los objetos que aparecen en el mapa son únicos, como la espada del rey Arturo.
En los combates hacen falta, en cambio, cosas genéricas que el juego da por
sentado que cada personaje tiene: armas, escudos, cascos y armaduras.

El equipo pesa mucho. Que alguien bien armado salga herido tiene que ser raro,
y que alguien sin nada enfrente a un armado, una locura. Los combates se
vuelven idas y vueltas sin heridas, hasta que una herida cambia todo (§13).

## 2. Cómo se resuelve hoy un golpe

Un golpe es una sola tirada de d20 que se compara con dos números: uno para
acertar y otro, 5 más arriba, para herir.

- **Lo que suma el que pega:** +2 si es `fuerte`, −2 si está herido.
- **Lo que suma el que recibe:** +2 si es `agil`, y +1 por cada compañero que
  tiene al lado peleando, hasta +2. Si no vio venir al que pega
  (desprevenido), pierde lo suyo pero no lo de los compañeros.
- **Para acertar** hay que sacar 10, más lo que suma el que recibe, menos lo
  que suma el que pega. Entre dos personas sin rasgos: 10 o más.
- **Para herir** hay que pasar ese número por 5. Sin rasgos: 15 o más.
- **El 20** acierta y hiere siempre; **el 1** falla siempre.
- **Contra un incapacitado** el golpe acierta y hiere siempre.

| Tirada, sin rasgos | Si ataca | Si reacciona a un movimiento |
|---|---|---|
| 1 a 9 | falla | falla |
| 10 a 14 | lo empuja una casilla; si no tiene adónde, lo hiere | lo frena |
| 15 a 20 | lo hiere | lo frena y lo hiere |

Las heridas se cuentan así: la primera deja herido (pega con −2), la segunda
incapacitado y la tercera muerto.

Los rasgos y los compañeros mueven los dos números a la vez, porque es una
sola tirada.

## 3. Qué cambia con el equipo

- **La armadura no cambia el acertar, solo el herir.** El que sabe usar la
  espada acierta igual contra cualquiera; la armadura evita que el golpe
  lastime. Cada armadura tiene una protección contra cada arma, que se suma
  solo al número para herir: con espada contra la malla, herir pide 20 en vez
  de 15. El golpe que acierta y no hiere empuja o frena igual que hoy.
- **Una armadura nunca deja peor que no tener ninguna.**
- **Siempre se puede herir.** El 20 hiere con cualquier armadura, porque
  siempre hay partes que no cubre.
- **Las armas de guerra hacen dos heridas.** El hacha, la maza y la lanza
  hacen dos heridas por golpe; la espada, una. El hacha se hunde y deja un
  tajo enorme; la maza rompe huesos y deja un brazo inútil; la lanza
  atraviesa de lado a lado. Con un golpe así, quien estaba sano queda
  incapacitado, y quien estaba herido, muerto.
- **El escudo** es lo único que hace más difícil acertar, porque para el
  golpe (§6).
- **El casco y el escudo chico** dan una tirada para salvarse de una herida
  (§7).
- **La lanza** llega más lejos (§8).
- **Una sola tirada.** Se pensó separar el golpe en dos tiradas: una para ver
  si el que pega acierta y otra para ver si el arma atraviesa la armadura.
  Queda descartado: un buen espadachín sabe pegar donde la armadura no cubre,
  así que su habilidad tiene que contar también para herir. Además, una sola
  tirada es más rápida.

## 4. El equipo

Cada personaje lleva, como mucho, una cosa de cada fila:

| Lugar | Opciones |
|---|---|
| Cabeza | sin casco, casco abierto, casco cerrado |
| Cuerpo | sin armadura, malla, gambesón y malla, gambesón y escamas |
| Mano | sin arma, espada, hacha, maza, lanza |
| Escudo | sin escudo, escudo chico, escudo mediano, escudo grande |

- **Casco y armadura**, y nada más: la armadura incluye todo el resto, botas,
  guantes o lo que haga falta.
- **El gambesón** es el acolchado que va debajo, y no se usa solo. La malla
  es liviana y se puede llevar sin él. Las escamas son pesadas, y en la
  antigüedad nadie las usaba sin gambesón: por eso solo existen con él. Las
  escamas solas, que estaban en la primera versión, quedan descartadas.
- **Propuesta:** todas las armas se usan con una mano, así cualquiera se
  combina con cualquier escudo.

## 5. Arma contra armadura

- **La espada es el arma básica.** En las cuentas, los combates hasta hoy
  fueron siempre espada contra nadie con armadura.
- **La malla** es liviana y está hecha contra la espada: con espada, herir
  pide 20. Contra las otras armas no protege: el hacha y la lanza la
  atraviesan, y contra la maza tampoco sirve.
- **El gambesón** protege de la maza: con gambesón y malla, la maza pide 16.
  Contra la espada, el hacha y la lanza no le suma nada a la malla.
- **El gambesón y escamas** resisten la espada, el hacha y la lanza: herir
  pide 18. Las escamas son débiles contra la maza, pero el gambesón de abajo
  le quita esa ventaja. Es la mejor armadura contra las armas de guerra;
  contra la espada, la malla es mejor.
- **Quien no tiene arma** está indefenso contra quien la tiene. **Propuesta:**
  el armado tiene +5 a la tirada, que vale para acertar y para herir; el
  desarmado pega con −5.

Número para herir entre dos personas sin rasgos. Acertar sigue pidiendo 10
contra cualquier armadura. Lo marcado con «?» es propuesta:

| Armadura | Espada (1 herida) | Hacha (2) | Maza (2) | Lanza (2) |
|---|---|---|---|---|
| Sin armadura | 15 | 15 | 15 | 15 |
| Malla | 20 | 15 | 15 | 15 |
| Gambesón y malla | 20 | 15 | 16 | 15 |
| Gambesón y escamas | 18 | 18 | 16 ? | 18 |

- **20** quiere decir que hiere solo con el 20, y con 18 si el que pega es
  `fuerte`.

## 6. Los escudos

- **El escudo da ventaja contra todas las armas, menos contra el hacha.**
  **Propuesta:** +5, que se suma a lo del que recibe. Como para el golpe,
  sube los dos números: contra la espada y sin armadura, acertar pide 15 y
  herir, 20.
- **El escudo recibe las heridas antes que la persona.** Como una persona
  puede ser herida, el escudo puede ser dañado; como una persona puede morir,
  el escudo puede ser destruido. **Propuesta:** el escudo aguanta dos
  heridas, dañado y destruido, y mientras no se destruye conserva su ventaja.
  Recién con el escudo destruido las heridas llegan a la persona.
- **El hacha** le quita la ventaja al escudo y le hace dos heridas: un
  escudo mediano o grande se rompe de un golpe.
- **Propuesta:** la maza y la lanza le hacen al escudo una sola herida. Sus
  dos heridas son para el cuerpo.
- **Propuesta:** el golpe que recibe el escudo se queda en el escudo. Aunque
  le quede una sola herida y el golpe valga dos, a la persona no le llega
  nada.
- **Contra la espada** el escudo es muy efectivo: la espada no tiene ninguna
  ventaja contra él, y además tiene que destruirlo antes de herir a la
  persona.
- **El escudo chico** es de metal y no está hecho para detener sino para
  desviar. Solo tiene una tirada de salvación, como el casco (§7), que se
  logra con 15 o más. No hace más difícil acertar y no recibe heridas: por
  ser de metal, el hacha no lo rompe.
- **El escudo grande** protege más que el mediano contra las flechas. Como
  todavía no hay arcos, por ahora es igual al mediano.
- **Propuesta:** el daño del escudo dura solo el encuentro. Como el equipo es
  genérico, en el encuentro siguiente se da por sentado que tiene otro.

## 7. Casco y salvaciones

Cuando una herida de un oponente va a llegar a la persona (si tenía escudo,
después de que el escudo se rompió), puede salvarse con una tirada de d20:

| Equipo | Se salva con |
|---|---|
| Casco abierto | 15 o más (30 %) |
| Casco cerrado | 11 o más (50 %) |
| Escudo chico | 15 o más (30 %) |

- Cada uno tira por su lado: con casco cerrado y escudo chico, la persona
  tiene dos intentos de salvarse.
- **Propuesta:** una tirada salva el golpe entero, aunque valga dos heridas.
- **El incapacitado también se salva.** Para que siga siendo fácil de
  rematar, el golpe contra él deja de ser automático y pasa a tener un bono
  muy grande. **Propuesta:** +10, que vale para acertar y para herir. Sin
  armadura, lo hiere con 5 o más; el 1 falla igual.
- **Propuesta:** la salvación evita solo la herida. Si el golpe era una
  reacción, igual frena el movimiento.
- **Propuesta:** también se tira contra el 20 y contra la herida de quien
  está acorralado.
- Solo vale contra heridas de un oponente. La herida de una caída no se
  salva ni la recibe el escudo (§11).

## 8. El alcance y la lanza

- **El alcance** es una casilla para todos, salvo la lanza, que llega a dos.
  Contra el que trepa vale la misma regla: «a distancia de golpe» es el
  alcance del que golpea.
- **La lanza pega por encima de un compañero.** Así pelean las formaciones
  de varias filas de lanceros. **Propuesta:** también por encima de un
  enemigo, pero no por encima de una pared ni cortando una esquina.
- **El ataque de oportunidad** ya existe: es la reacción contra quien se
  mueve estando en contacto. Con la lanza, el contacto llega a dos casillas.
  Si alguien está a dos casillas del lancero y se acerca a una para poder
  atacarlo, el lancero puede golpearlo. Si le acierta, el movimiento se
  cancela, como hoy.
- **La carga** no cambia todavía: en una carrera nadie golpea a quienes
  corren, tampoco la lanza. Se suma más adelante.
- **Propuesta:** en la primera versión la IA no busca a propósito la
  distancia de la lanza; el alcance se aprovecha cuando se da.

## 9. Quién tiene qué

- **Cada actor con nombre** (el príncipe, sus compañeros, Idris, Qasim)
  tiene su equipo en el contenido del mundo, y lo conserva. No hay
  inventario: en esta etapa no se compra, no se cambia y no se recoge del
  piso.
- **Los participantes sin nombre** que arma el encuentro llevan el equipo de
  su clase. **Propuesta inicial**, para revisar cuando se armen las culturas y
  los reinos:

| Clase | Mano | Escudo | Cabeza | Cuerpo |
|---|---|---|---|---|
| Guardia | espada | mediano | abierto | malla |
| Soldado | lanza | mediano | abierto | gambesón y escamas |
| Guardia de la ciudad | espada | — | abierto | — |
| Sirviente, gente | — | — | — | — |

- **El guardia de la ciudad** lleva espada y no lanza, porque anda por la
  calle, y una lanza ahí haría pensar que pasa algo grave (§10).
- **Los objetos únicos** del mapa siguen como están. Más adelante, una
  espada única podría contar como espada para estas reglas.

## 10. Lo que no entra

- Arcos y flechas, y con ellos lo que distingue al escudo grande.
- Inventario, compras, recoger o cambiar de equipo durante el combate.
- El alcance de la lanza dentro de la carga.
- Efectos propios de los objetos únicos.
- Que la lanza llame la atención. Es un arma de guerra: verla en la calle
  hace pensar que pasa algo grave. Sirve para el sigilo, más adelante.

## 11. Relación con las acrobacias

Otra IA desarrolla las acrobacias al mismo tiempo, y los dos sistemas se
juntan al final. Para que se preparen igual:

- **El alcance sale del arma.** La regla del trepador («a distancia de
  golpe») le pregunta su alcance al que golpea, sin fijar el uno.
- **El contacto lo tocan los dos sistemas:** el equipo le agrega alcance y las
  acrobacias, la posición en la pared. **Pendiente:** revisarlo contra la
  última versión del documento de acrobacias, que trae el usuario.
- **Las salvaciones, el escudo y la armadura** son solo contra golpes de un
  oponente: el daño de una caída no se salva ni lo absorben.
- **El derribado** no cambia con el equipo.
- **Propuesta:** por ahora el equipo no afecta trepar, saltar ni nadar, así
  los dos desarrollos no dependen uno del otro. Si más adelante la armadura
  pesa al nadar o el escudo grande impide trepar, se decide aparte.

## 12. Cómo se prueba

Con los combates de prueba: bandos iguales en todo salvo el equipo, por
ejemplo espada contra malla, hacha contra escudo mediano o lanza contra
espada. La serie de siempre sigue con equipo igual en los dos bandos, porque
ahí se juzga la IA y no el equilibrio.

## 13. Deuda registrada: el drama de las heridas

- **Hoy** los combates se destrozan: casi nadie sale bien, y nadie en su sano
  juicio entraría en uno.
- **Con el equipo**, las heridas se vuelven raras y los combates, más largos.
  Eso es buscado. La idea es una serie de idas y vueltas en la que no se sabe
  quién va a ganar, hasta que alguien logra un daño importante y eso cambia
  todo. Las armas de guerra ya dan uno de esos momentos: una sola herida saca
  a alguien del combate.
- **Lo que falta:**
  - que los momentos sin heridas pasen rápido;
  - que las pausas sean solo para las heridas y las muertes, no para todo
    como ahora;
  - elementos que les den drama y consecuencias enormes a esas pocas
    heridas.
- **Mientras falten**, un combate entre bien equipados va a ser largo y
  chato. No se arregla bajando los números del equipo.
- **Qué hacer:** al diseñar o revisar el combate, anotar lo que podría hacer
  de una herida un punto de giro. Ver las notas sobre Platea en el §15 de
  [comportamientos, peligro y temple](./combate-comportamientos-peligro-y-temple.md).

## 14. Preguntas abiertas

1. **El gambesón y escamas contra la espada:** ¿18, como contra las otras
   armas, o 20, como la malla? Y contra la maza, ¿16, como el gambesón y
   malla?
2. **La maza y la lanza contra el escudo:** ¿le hacen una sola herida, y solo
   el hacha le hace dos?
