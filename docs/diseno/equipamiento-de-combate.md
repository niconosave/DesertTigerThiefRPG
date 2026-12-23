# Equipamiento de combate

| Campo | Valor |
|---|---|
| Estado | Borrador para revisión (2026-12-23), sin código. Las reglas dichas por el usuario van como reglas; lo marcado «propuesta» falta confirmarlo |
| Rama | `feature/acrobatics-n-equipment` |
| Técnica | Pendiente: se escribe después de este documento |
| En paralelo | [Acciones acrobáticas](./acciones-acrobaticas.md), que desarrolla otra IA al mismo tiempo (§10) |

## 1. Qué se busca

Los objetos que aparecen en el mapa son únicos, como la espada del rey Arturo.
En los combates hacen falta, en cambio, cosas genéricas que el juego da por
sentado que cada personaje tiene: armas, escudos, cascos y armaduras.

El equipo pesa mucho en el combate. Cada combinación da ventajas o desventajas
enormes, no bonos chicos de +1 o +2: así una pelea se decide rápido y se nota
qué trajo cada uno.

## 2. Cómo se pelea hoy

Lo que el equipo modifica, tal como está en el código:

- **El golpe:** un d20 más el ataque del atacante, menos 2 si está herido,
  contra 10 más la defensa del atacado, más 1 por cada compañero de al lado,
  hasta +2. Si llega, acierta; si pasa por 5 o más, hiere. El 20 siempre
  acierta y hiere; el 1 siempre falla.
- **El acierto justo** no hiere: hace retroceder al atacado. Si no tiene
  adónde retroceder, lo hiere.
- **Las heridas:** herido, incapacitado y muerto.
- **La reacción:** quien pelea le pega a quien se mueve estando en contacto
  con él, y si le acierta, lo frena: ese movimiento se cancela.
- **El contacto:** casilla vecina, también en diagonal sin cortar esquinas, o
  un escalón de escalera.
- **Los rasgos:** `fuerte` da +2 al ataque y `agil` +2 a la defensa.

Todo eso queda. El equipo agrega cuatro cosas: un bono del arma según la
armadura del atacado (§4), la ventaja y la absorción del escudo (§5), las
tiradas de salvación contra una herida (§6) y el alcance (§7).

Para medir los bonos: con todo igual, acertar pide 10 o más (55 %) y herir, 15
o más (30 %). Cada 5 puntos mueven un 25 %.

| Bono al golpe | Acierta con | Hiere con |
|---|---|---|
| +5 | 5 o más (80 %) | 10 o más (55 %) |
| 0 | 10 o más (55 %) | 15 o más (30 %) |
| −5 | 15 o más (30 %) | 20 (5 %) |
| −10 | solo 20 (5 %) | 20 (5 %) |

**Propuesta:** una ventaja vale ±5 y una enorme, ±10. El bono se suma al
golpe, así cuenta para acertar y para herir.

## 3. El equipo

Cada personaje lleva, como mucho, una cosa de cada fila:

| Lugar | Opciones |
|---|---|
| Cabeza | sin casco, casco abierto, casco cerrado |
| Cuerpo | sin armadura, malla, malla acolchada, escamas, escamas acolchada |
| Mano | espada, hacha, maza, lanza |
| Escudo | sin escudo, escudo chico, escudo mediano, escudo grande |

- **Casco y armadura**, y nada más: la armadura incluye todo el resto, botas,
  guantes o lo que haga falta.
- **Acolchada** quiere decir con gambesón debajo. El gambesón no se usa solo.
- **Propuesta:** todas las armas se usan con una mano, así cualquiera se
  combina con cualquier escudo. Sin arma se pelea como hoy.

## 4. Arma contra armadura

- **La espada** está hecha para cortar. Contra la malla, los aros de hierro
  no se cortan: a quien la lleva es casi imposible herirlo con espada.
- **La lanza y el hacha** atraviesan la malla; el hacha, más todavía.
- **Las escamas** resisten la espada, el hacha y la lanza, y son débiles
  contra la maza.
- **El gambesón** está hecho para resistir la maza. No la vuelve inútil: le
  quita la ventaja.
- Por eso las escamas acolchadas son la mejor armadura.

Bono del atacante, con la escala propuesta (± 5 ventaja, ± 10 enorme). Lo
que no salió de lo dicho está marcado con «?»:

| Arma | Sin armadura | Malla | Escamas |
|---|---|---|---|
| Espada | 0 | −10 | −5 |
| Hacha | 0 | +5 ? | −5 |
| Maza | 0 | +5 ? | +5 |
| Lanza | 0 | 0 | −5 |

Con la armadura acolchada, la maza pierde su ventaja: su +5 pasa a 0. El
resto no cambia.

## 5. Los escudos

- **El escudo da ventaja contra todas las armas, menos contra el hacha.**
  **Propuesta:** +5 a la defensa para el mediano.
- **El escudo recibe las heridas antes que la persona.** Como una persona
  puede ser herida, el escudo puede ser dañado; como una persona puede morir,
  el escudo puede ser destruido. **Propuesta:** el escudo aguanta dos
  heridas, dañado y destruido, y mientras no se destruye conserva su ventaja.
  Recién con el escudo destruido las heridas llegan a la persona.
- **El hacha** no solo le quita la ventaja al escudo: lo destruye.
  **Propuesta:** una herida de hacha destruye de una vez un escudo mediano o
  grande.
- **Contra la espada**, entonces, el escudo es muy efectivo: la espada no
  tiene ninguna ventaja contra él y además tiene que destruirlo antes de
  herir a la persona.
- **El escudo chico** es de metal y no está hecho para detener sino para
  desviar: tiene una tirada de salvación, como el casco (§6), que se logra con
  15 o más. **Propuesta:** no recibe heridas, así que el hacha no lo
  destruye, y no da ventaja a la defensa.
- **El escudo grande:** falta decir qué lo distingue del mediano (§12).
- **Propuesta:** el daño del escudo dura solo el encuentro. Como el equipo es
  genérico, en el encuentro siguiente se da por sentado que tiene otro.

## 6. Casco y salvaciones

Cuando una herida de un oponente va a llegar a la persona (si tenía escudo,
después de que el escudo se rompió), puede salvarse con una tirada de d20:

| Equipo | Se salva con |
|---|---|
| Casco abierto | 15 o más (30 %) |
| Casco cerrado | 11 o más (50 %) |
| Escudo chico | 15 o más (30 %) |

- Cada uno tira por su lado: con casco cerrado y escudo chico, la persona
  tiene dos intentos de salvarse.
- **Propuesta:** la salvación evita solo la herida. Si el golpe era una
  reacción, igual frena el movimiento.
- **Propuesta:** también se tira contra el 20 y contra la herida de quien
  está acorralado.
- Solo vale contra heridas de un oponente. La herida de una caída no se
  salva ni la recibe el escudo (§10).

## 7. El alcance y la lanza

- **El alcance** es una casilla para todos, salvo la lanza, que llega a dos.
  Contra el que trepa vale la misma regla: «a distancia de golpe» es el
  alcance del que golpea.
- **El ataque de oportunidad** ya existe: es la reacción contra quien se
  mueve estando en contacto. Con la lanza, el contacto llega a dos casillas.
  Si alguien está a dos casillas del lancero y se acerca a una para poder
  atacarlo, el lancero puede golpearlo. Si le acierta, el movimiento se
  cancela, como hoy.
- **La carga** no cambia todavía: en una carrera nadie golpea a quienes
  corren, tampoco la lanza. Se suma más adelante.
- **Propuesta:** en la primera versión la IA no busca a propósito la
  distancia de la lanza; el alcance se aprovecha cuando se da.

## 8. Quién tiene qué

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
| Soldado | lanza | mediano | abierto | escamas |
| Guardia de la ciudad | lanza | — | abierto | — |
| Sirviente, gente | — | — | — | — |

- **Sin equipo** se pelea como hoy.
- **Los objetos únicos** del mapa siguen como están. Más adelante, una
  espada única podría contar como espada para estas reglas.

## 9. Lo que no entra

- Armas a distancia.
- Inventario, compras, recoger o cambiar de equipo durante el combate.
- El alcance de la lanza dentro de la carga.
- Efectos propios de los objetos únicos.

## 10. Relación con las acrobacias

Otra IA desarrolla las acrobacias al mismo tiempo, y los dos sistemas se
juntan al final. Para que se preparen igual:

- **El alcance sale del arma.** La regla del trepador («a distancia de
  golpe») le pregunta su alcance al que golpea, sin fijar el uno.
- **El contacto lo tocan los dos sistemas:** el equipo le agrega alcance y las
  acrobacias, la posición en la pared. Conviene una sola consulta, del estilo
  «¿A llega a golpear a B?», que mire el alcance de A y la posición de los
  dos.
- **Las salvaciones y el escudo** son solo contra heridas de un oponente: el
  daño de una caída no se salva ni lo absorbe el escudo.
- **El derribado** no cambia con el equipo.
- **Propuesta:** por ahora el equipo no afecta trepar, saltar ni nadar, así
  los dos desarrollos no dependen uno del otro. Si más adelante la armadura
  pesa al nadar o el escudo grande impide trepar, se decide aparte.

## 11. Cómo se prueba

Con los combates de prueba: bandos iguales en todo salvo el equipo, por
ejemplo espada contra malla, hacha contra escudo mediano o lanza contra
espada. La serie de siempre sigue con equipo igual en los dos bandos, porque
ahí se juzga la IA y no el equilibrio.

## 12. Preguntas abiertas

1. ¿La maza tiene ventaja contra la malla? Si no la tiene, la malla
   acolchada es igual a la malla.
2. ¿El hacha tiene ventaja contra la malla, o solo no tiene desventaja?
3. La espada no tiene ventaja contra nada: ¿se le da alguna (por ejemplo,
   contra quien no tiene armadura) o se acepta que sea la más débil?
4. ¿Qué distingue al escudo grande del mediano?
5. ¿El escudo chico da también ventaja a la defensa, además de su salvación?
   ¿El hacha le hace algo?
6. La lanza, ¿puede golpear por encima de un compañero, desde la segunda
   fila?
7. Contra un incapacitado, el golpe hoy siempre acierta y hiere: ¿el casco
   también lo salva?

## 13. Riesgos

- **Los combates pueden alargarse.** Los bonos grandes deciden rápido cuando
  el equipo es dispar. Pero con equipo parejo, un escudo que aguanta dos
  heridas y un casco que salva la mitad de las veces hacen que haya que
  acertar el doble o el triple para voltear a alguien.
- **Los dos desarrollos en paralelo tocan el golpe y el contacto.** Al
  juntarlos hay que resolverlo con la consulta común del §10.
