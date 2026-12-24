# Equipamiento de combate

| Campo | Valor |
|---|---|
| Estado | Borrador, sexta vuelta con las respuestas del usuario (2026-12-23), sin código. Lo dicho por el usuario va como regla; lo que falta confirmar está marcado «propuesta» y juntado en el §14 |
| Rama | `feature/acrobatics-n-equipment` |
| Técnica | Pendiente: se escribe después de este documento |
| En paralelo | [Acciones acrobáticas](./acciones-acrobaticas.md), que desarrolla otra IA al mismo tiempo (§11) |

## 1. Qué se busca

Los objetos que aparecen en el mapa son únicos, como la espada del rey Arturo.
En los combates hacen falta, en cambio, cosas genéricas que el juego da por
sentado que cada personaje tiene: armas, escudos, cascos y armaduras.

El equipo pesa mucho. Que alguien bien armado salga herido tiene que ser raro,
y que alguien sin nada enfrente a un armado, una locura. Los combates se
vuelven idas y vueltas sin heridas, hasta que una herida cambia todo (§13.1).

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
- **La ventaja de la espada es que es liviana.** El hacha, la maza y la lanza
  no se mueven igual, y quien lleva armadura pesada y armas de guerra es
  lento. Todavía no hay reglas para eso (§13.2).
- **El escudo** es lo único que hace más difícil acertar, porque para el
  golpe. Al que lleva uno mediano o grande, se le puede pegar a él o al
  escudo (§6).
- **El casco y el escudo chico** dan una tirada para salvarse de una herida
  (§7).
- **La lanza** llega más lejos (§8).
- **Se pueden llevar dos armas,** una principal y una secundaria, y pegar con
  la que más convenga (§4).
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
| Cuerpo | sin armadura, coraza, malla, gambesón y malla, gambesón y escamas |
| Arma principal | sin arma, espada, hacha, maza, lanza |
| Arma secundaria | ninguna, espada, hacha, maza |
| Escudo | sin escudo, escudo chico, escudo mediano, escudo grande |

- **Casco y armadura**, y nada más: la armadura incluye todo el resto, botas,
  guantes o lo que haga falta.
- **La coraza** cubre solo el pecho.
- **El gambesón** es el acolchado que va debajo, y no se usa solo. La malla
  es liviana y se puede llevar sin él. Las escamas son pesadas, y en la
  antigüedad nadie las usaba sin gambesón: por eso solo existen con él. Las
  escamas solas, que estaban en la primera versión, quedan descartadas.
- **Dos armas.** Además de la principal, cada uno puede llevar una
  secundaria, y usar la que más le convenga. Muchos guerreros llevaban una
  lanza y una espada. La secundaria nunca es una lanza: a nadie le dan las
  manos para llevar dos.
- **Propuesta:** en cada golpe, el que pega elige con cuál de las dos pega,
  sin costo. Cómo elige la IA está en el §6.
- **Por ahora, todas las armas se usan con una mano**, así cualquiera se
  combina con cualquier escudo.

## 5. Arma contra armadura

- **La espada es el arma básica.** En las cuentas, los combates hasta hoy
  fueron siempre espada contra nadie con armadura.
- **La coraza** protege del golpe de lanza al pecho: con lanza, herir pide
  17. Contra todo lo demás no protege.
- **La malla** es liviana y está hecha contra la espada: con espada, herir
  pide 20. Contra las otras armas no protege: el hacha y la lanza la
  atraviesan, y contra la maza tampoco sirve.
- **El gambesón** protege de la maza: con gambesón, la maza pide 17. Contra
  las otras armas no le suma nada a lo que lleve encima.
- **El gambesón y escamas** es la mejor armadura. Las escamas resisten la
  espada, que pide 20, y el hacha y la lanza, que piden 18. Son débiles contra
  la maza, pero el gambesón de abajo le quita esa ventaja.
- **Quien no tiene arma** está indefenso contra quien la tiene: el armado
  tiene +5 a la tirada, que vale para acertar y para herir, y el desarmado
  pega con −5.

Número para herir entre dos personas sin rasgos. Acertar sigue pidiendo 10
contra cualquier armadura:

| Armadura | Espada (1 herida) | Hacha (2) | Maza (2) | Lanza (2) |
|---|---|---|---|---|
| Sin armadura | 15 | 15 | 15 | 15 |
| Coraza | 15 | 15 | 15 | 17 |
| Malla | 20 | 15 | 15 | 15 |
| Gambesón y malla | 20 | 15 | 17 | 15 |
| Gambesón y escamas | 20 | 18 | 17 | 18 |

- **20** quiere decir que hiere solo con el 20, y con 18 si el que pega es
  `fuerte`.

## 6. Los escudos

- **El escudo chico** es de metal y no está hecho para detener sino para
  desviar. Solo tiene una tirada de salvación, como el casco (§7), que se
  logra con 15 o más. No hace más difícil acertar, no se le puede pegar y no
  recibe heridas: por ser de metal, el hacha no lo rompe.
- **Al que lleva escudo mediano o grande, el que ataca elige** si le pega a
  la persona o al escudo.
- **Si le pega a la persona,** el escudo suma a lo del que recibe: +3 el
  mediano y +4 el grande. Como para el golpe, sube los dos números. Contra la
  espada, sin armadura y con escudo mediano, acertar pide 13 y herir, 18; con
  malla, herir pide 23, o sea, solo el 20. La herida, si llega, es de la
  persona, y puede salvarla el casco.
- **El escudo siempre hace más difícil herir a la persona,** también contra
  el hacha. La ventaja del hacha es que lo rompe mucho más fácil que las
  otras armas (tabla de abajo).
- **Si le pega al escudo,** herir el escudo pide, entre dos personas sin
  rasgos:

| Arma | Para herir el escudo | Heridas que le hace |
|---|---|---|
| Espada | 20 | 1 |
| Hacha | 14 | 2 |
| Maza | 15 | 1 |
| Lanza | 18 | 1 |

- **Propuesta:** acertar al escudo pide lo mismo que acertar a la persona,
  sin el +3 o +4 del escudo. La tirada se arma igual que contra la persona,
  con los rasgos y los compañeros. El acierto que no hiere al escudo empuja o
  frena igual que hoy.
- **El escudo aguanta dos heridas:** la primera lo deja dañado y la segunda
  lo destruye. Mientras no se destruye conserva su ventaja. El hacha rompe un
  mediano o un grande de un golpe.
- **El golpe que recibe el escudo se queda en el escudo.** Si le queda una
  sola herida y le pegan un hachazo, se rompe el escudo y a la persona no le
  llega nada.
- **Contra la espada** el escudo es muy efectivo: romperlo pide dos veces el
  20, y pegarle a la persona pide 3 o 4 más.
- **La espada no debería poder romper un escudo.** Por ahora puede, aunque
  solo con el 20; se resuelve cuando exista la lucha cuerpo a cuerpo (§13.3).
- **El escudo grande** suma +4 en vez de +3 y protege más que el mediano
  contra las flechas, que todavía no existen.
- **El daño del escudo dura solo el encuentro,** porque todo el equipo
  genérico se asigna al empezar el encuentro y se olvida al terminar (§9).
- **Propuesta:** la reacción contra quien se mueve va siempre a la persona,
  porque lo que busca es frenarla.
- **Propuesta: cómo elige la IA.** En la primera versión, entre las armas que
  llegan, elige el blanco (persona o escudo) y el arma que piden el número
  más bajo para herir, con el tope de 20. Si empatan, prefiere la persona,
  después el arma que hace más heridas y después la principal.
- **Descartado:** en una versión anterior, el escudo recibía las heridas
  antes que la persona, y por eso no daba ventaja contra el hacha. Ahora el
  que ataca elige, y la ventaja del escudo cuenta contra todas las armas.

## 7. Casco y salvaciones

Cuando una herida de un oponente va a llegar a la persona, puede salvarse con
una tirada de d20:

| Equipo | Se salva con |
|---|---|
| Casco abierto | 15 o más (30 %) |
| Casco cerrado | 11 o más (50 %) |
| Escudo chico | 15 o más (30 %) |

- Cada uno tira por su lado: con casco cerrado y escudo chico, la persona
  tiene dos intentos de salvarse.
- **Una tirada salva el golpe entero,** aunque sea de un arma de guerra y
  valga dos heridas.
- **El incapacitado también se salva.** Para que siga siendo fácil de
  rematar, el golpe contra él deja de ser automático y tiene +10, que vale
  para acertar y para herir. Sin armadura, lo hiere con 5 o más; el 1 falla
  igual.
- **La salvación evita solo la herida.** Si el golpe era una reacción, igual
  frena el movimiento.
- **También se tira** contra el 20 y contra la herida de quien está
  acorralado.
- Solo vale contra heridas de un oponente. La herida de una caída no se
  salva (§11).

## 8. El alcance y la lanza

- **El alcance** es una casilla para todos, salvo la lanza, que llega a dos.
  Contra el que trepa vale la misma regla: «a distancia de golpe» es el
  alcance del que golpea.
- **La lanza pega por encima de otra persona,** compañero o enemigo. Así
  pelean las formaciones de varias filas de lanceros. No pega por encima de
  una pared ni cortando una esquina.
- **El ataque de oportunidad** ya existe: es la reacción contra quien se
  mueve estando en contacto. Con la lanza, el contacto llega a dos casillas.
  Si alguien está a dos casillas del lancero y se acerca a una para poder
  atacarlo, el lancero puede golpearlo. Si le acierta, el movimiento se
  cancela, como hoy.
- **La carga** no cambia todavía: en una carrera nadie golpea a quienes
  corren, tampoco la lanza. Se suma más adelante.
- **En la primera versión la IA no busca a propósito la distancia de la
  lanza;** el alcance se aprovecha cuando se da.

## 9. Quién tiene qué

- **El equipo sale de la clase.** Todo el equipo es genérico: al empezar el
  encuentro, a cada uno se le asigna el de su clase, y al terminar se olvida.
  No se guarda en el mundo y no hay inventario: en esta etapa no se compra,
  no se cambia y no se recoge del piso.
- **Las clases.** Lo que no está marcado «propuesta» lo decidió el usuario;
  se revisan cuando se armen las culturas y los reinos:

| Clase | Principal | Secundaria | Escudo | Cabeza | Cuerpo |
|---|---|---|---|---|---|
| Caballero | lanza | espada | mediano | abierto | gambesón y malla |
| Guerrero ligero | lanza | espada | mediano | abierto | coraza |
| Guerrero pesado | lanza | maza | grande | abierto | coraza |
| Guardia de ciudad | espada | — | chico | abierto | coraza |
| Ladrón (propuesta) | espada | — | chico | — | — |
| Sin clase | espada | — | — | — | — |

- **El príncipe y su sirviente** son caballeros.
- **Sin clase** se pelea con espada y nada más, como hasta hoy. Así los
  actores que todavía no tienen clase pelean igual que ahora.
- **Los actores con nombre** tienen su clase en el contenido. **Propuesta:**
  la clase es una característica nueva (`caballero`, `guerreroLigero`,
  `guerreroPesado`, `guardiaDeCiudad`, `ladron`). La característica
  `guerrero`, que ya existe, no cambia.
- **Los participantes sin nombre** que arma el encuentro tienen la clase
  según lo que son. El guardia de la ciudad es guardia de ciudad; el resto es
  **propuesta**:

| Participante | Clase |
|---|---|
| Guardia de la ciudad | guardia de ciudad |
| Guardia | guardia de ciudad |
| Soldado | guerrero pesado |
| Sirviente, gente | sin equipo: no pelean |

- **Los guardias llevan espada** porque no esperan pelear contra gente con
  armas de guerra. Además, el de la ciudad anda por la calle, y una lanza ahí
  haría pensar que pasa algo grave (§10).
- **Los objetos únicos** del mapa siguen como están. Más adelante, una
  espada única podría contar como espada para estas reglas.

## 10. Lo que no entra

- Arcos y flechas, y con ellos lo que distingue al escudo grande.
- La lentitud de las armas de guerra y de las armaduras pesadas (§13.2).
- La lucha cuerpo a cuerpo (§13.3).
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
- **Por ahora el equipo no afecta trepar, saltar ni nadar**, así los dos
  desarrollos no dependen uno del otro. Si más adelante la armadura pesa al
  nadar o el escudo grande impide trepar, se decide aparte; puede ir junto
  con la lentitud del §13.2.

## 12. Cómo se prueba

Con los combates de prueba: bandos iguales en todo salvo el equipo, por
ejemplo espada contra malla, hacha contra escudo mediano o lanza contra
espada. La serie de siempre sigue con equipo igual en los dos bandos, porque
ahí se juzga la IA y no el equilibrio.

## 13. Deudas registradas

### 13.1 El drama de las heridas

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

### 13.2 La lentitud del equipo pesado

- **La espada es liviana**, y esa es su ventaja. El hacha, la maza y la lanza
  no se mueven igual, y quien lleva armadura pesada y armas de guerra es
  lento.
- **Sin esa regla**, el gambesón y escamas y las armas de guerra no tienen
  contrapeso: en las tablas son mejores que la malla y la espada en todo. Es
  esperado mientras falte, y no se compensa tocando los números de las
  tablas.

### 13.3 La espada contra el escudo

- **Una espada no debería poder romper un escudo.** Se va a resolver con la
  lucha cuerpo a cuerpo (lo que en inglés se llama *wrestling*), que todavía
  no existe.
- **Hasta entonces**, la espada puede romperlo, pero solo con el 20 (§6).

## 14. Lo que falta confirmar

1. **El guerrero pesado con coraza:** lleva la misma armadura que el ligero,
   y así nadie usa el gambesón y escamas. ¿Es lo buscado?
2. La secundaria se elige en cada golpe, sin costo (§4).
3. Cómo elige la IA el blanco y el arma (§6).
4. Acertar al escudo pide lo mismo que acertar a la persona sin el bono del
   escudo, y el acierto que no lo hiere empuja o frena (§6).
5. La reacción va siempre a la persona (§6).
6. La clase ladrón (§9).
7. La clase de los actores con nombre es una característica nueva, y la de
   cada participante sin nombre sale de lo que es (§9).
