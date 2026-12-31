# Eventos que se leen como un cuento

Estado: **propuesta, sin código** (2026-12-30). Espera el visto bueno del
usuario. Es la etapa 2 de
[eventos para un mundo que anda solo](./eventos-para-un-mundo-que-anda-solo.md)
(§4). La forma de escribir es toda propuesta del asistente; lo que ya decidió el
usuario está en §1.

## 1. Lo que ya está decidido

- Una sola pieza, la **escena**. Un **bloque** es un conjunto de escenas
  conectadas: un evento suelto, un diálogo o un asedio.
- El archivo se lee como lenguaje humano, con ideas de *ink*, y lo puede editar
  alguien que no programa. Los eventos comunes no usan Lua.
- Lo que dice un evento tiene que estar respaldado por el mundo.
- El mismo evento sirve para el jugador y para un NPC. El NPC elige con un dado
  cargado.
- El jugador reconoce lo arriesgado leyendo el texto.
- Hay opciones que aparecen solo si se cumple algo: un objeto, una relación,
  alguien del grupo.
- Un bloque pasa de una sentada, como el viaje.
- Los cambios del mundo pasan por procesos armados por nosotros.
- El primer bloque es el del cautiverio: hoy un jugador preso no tiene salida.

## 2. Cómo se ve

Un pedazo del bloque del cautiverio. Los textos son de muestra.

```
# El cautiverio

Cuando: termina una acción
Protagonista: alguien preso
Papeles:
  captor: quien tiene preso al protagonista
Se repite: sí

== La primera noche ==
Dura: un día

Te atan las manos y te dejan contra una pared. {captor} te mira un rato
largo antes de hablar.

captor: No me servís muerto. Vivo, todavía no sé.

* Aflojar la soga despacio, cuando todos duerman.
  Dado: parejo
  Ayuda: el protagonista es ágil
  Ayuda: el protagonista es ladrón
  Complica: el protagonista está herido
  Sale bien -> La soga cede
  Sale mal -> Te oyen

* Tirarte encima del guardia a plena luz, con las manos atadas.
  Dado: desesperado
  Ayuda: el protagonista es fuerte
  Sale bien -> La soga cede
  Sale mal -> El golpe

* Ofrecer tu tesoro a cambio de la libertad.
  Si: el protagonista es dueño de un tesoro
  -> La oferta

* Bajar la cabeza y esperar.
  -> Los días pasan

== Te oyen ==
Una mano te agarra del pelo. Esta vez el nudo lo hace {captor}.

> anotar: ya intentó escapar
-> Los días pasan

== El golpe ==
Llegás a tocarlo. Después, el piso.

> el protagonista queda herido
> anotar: ya intentó escapar
-> Los días pasan

== La oferta ==
Elige: captor

captor: ¿Y dónde está ese tesoro?

* Aceptar el trato.
  Un NPC lo elige: casi siempre
  Menos: el captor es enemigo del protagonista
  -> El rescate
* Rechazarlo.
  Un NPC lo elige: a veces
  Más: anotado que ya intentó escapar
  -> Los días pasan

== La soga cede ==
Corrés sin mirar atrás hasta que dejás de oír los gritos.

> el protagonista se escapa
> el captor es enemigo del protagonista
-> Fin

== El rescate ==
{captor} corta la soga él mismo, sin apuro.

> el tesoro del protagonista pasa a ser del captor
> el protagonista queda libre
-> Fin

== Los días pasan ==
Dura: una semana

- Si: anotado que ya intentó escapar
  Ahora duermen dos guardias junto a tu puerta.
- Si no:
  Se acostumbran a verte. Vos también.
-> Fin
```

Es de muestra, no el bloque definitivo: falta, por ejemplo, que alguien del
grupo venga a buscarlo.

## 3. Las reglas de la escritura

| Se escribe | Quiere decir |
|---|---|
| `# Título` | El nombre del bloque. Un archivo, un bloque. |
| `Cuando:`, `Protagonista:`, `Papeles:`, `Si:` | Cuándo salta, a quién le pasa, quién más participa y qué tiene que cumplirse. |
| `== Nombre ==` | Empieza una escena. La primera es la del comienzo. |
| Texto común | Lo que se narra. |
| `Nadin: No confío en él.` | Alguien habla. Va su nombre o su papel. |
| `{captor}` | El nombre de quien ocupa ese papel. |
| `* Texto` | Una opción. Lo que va corrido debajo es de esa opción. |
| `-> Nombre` | Sigue en esa escena. `-> Fin` termina el bloque. |
| `- Si:` … `- Si no:` | Un camino que se elige solo, sin que el jugador lo vea. |
| `> frase` | Un cambio en el mundo. |
| `// nota` | Un comentario del que escribe. El juego lo ignora. |

**Las condiciones y los cambios son frases de una lista cerrada.** No se puede
escribir cualquier cosa: el juego entiende «el protagonista está herido» porque
esa frase está en la lista. La lista va en un documento con un ejemplo de cada
una. Cada característica y cada relación del mundo tiene su frase, así que al
agregar una característica nueva ya se puede usar en los eventos.

## 4. Las condiciones

- **sobre alguien, un lugar o un objeto:** cómo es (herido, ágil, incendiada);
- **sobre dos:** cualquier relación (es enemigo de, sirve a, gobierna, es dueño
  de);
- **dónde está** alguien o algo, y **quién lo lleva**;
- **quién va en el grupo**;
- **la fecha**, o cuánto pasó desde una escena: «pasaron 14 días desde La venta»;
- **lo que ya pasó:** «ya pasó La venta». El juego recuerda solo por qué escenas
  se pasó, sin que el autor tenga que anotarlo;
- **lo anotado en el bloque:** «anotado que ya intentó escapar».

Varias líneas `Si:` seguidas tienen que cumplirse todas. Para «una cosa o la
otra» se escribe `Si alguna:`.

**Lo anotado** nace y muere con el bloque. Lo que tenga que durar más es una
característica, una relación o un objeto, y así se ve en las fichas.

## 5. El dado

Todo en palabras. Cuatro riesgos, de mejor a peor:

**seguro · parejo · arriesgado · desesperado**

- Cada `Ayuda:` que se cumple mejora un paso; cada `Complica:`, empeora uno.
- «Seguro» sale bien casi siempre, no siempre. Para que salga bien siempre, no
  se pone dado.
- El número detrás de cada palabra está en un solo lugar y vale para todos los
  eventos.
- **El jugador no ve la palabra.** El texto de la opción tiene que decirlo:
  «despacio, cuando todos duerman» contra «a plena luz, con las manos atadas».

## 6. El protagonista y los NPC

- **Si el protagonista es el jugador,** ve la escena y elige.
- **Si es un NPC,** el juego tira el dado y aplica los cambios sin mostrar nada.
  Cada opción puede decir `Un NPC lo elige: casi siempre / a veces / raro`, con
  `Más:` y `Menos:` que la mueven un paso. Si no dice nada, es «a veces».
- **`Elige:`** cambia quién decide en una escena. En «La oferta» decide el
  captor: si es un NPC, sale el dado; si algún día es el jugador, elige él.
- **Si el jugador está presente y no es el protagonista,** el texto escrito como
  «vos» no le sirve. La escena puede llevar una línea `Se ve:` contada desde
  afuera («{protagonista} corre hacia las dunas y nadie lo alcanza»). Sin esa
  línea, no se entera.

Nadie escribe «si el jugador es Ashur». Un evento que es solo de Ashur dice
`Protagonista: Ashur`, y si el jugador es otro, le pasa a Ashur igual.

## 7. El tiempo

Cada escena puede decir cuánto dura; si no lo dice, no pasa tiempo. Se suma lo de
las escenas por las que se pasó. Al terminar el bloque avanza la fecha y saltan
los eventos de esos días, igual que en el viaje.

## 8. Los cambios del mundo

Cada frase con `>` llama a un proceso. Con lo que ya existe se puede escribir:

- dar y quitar características, relaciones y objetos;
- mover a alguien o algo;
- apresar, liberar, esclavizar;
- sumar a un grupo y separar;
- entrar y salir de una compañía, y moverla.

**Hace falta uno nuevo: escaparse.** Hoy, el que deja de ser prisionero queda
«liberado por» su captor, y el que se escapó no fue liberado por nadie.

## 9. Los errores, en palabras

Al empezar, el juego revisa todos los archivos y, si algo está mal, lo dice así:

```
el_cautiverio.evento, línea 23, escena «La primera noche»:
  la opción sigue en «La soga sede», que no existe.
  ¿Quisiste decir «La soga cede»?
```

Revisa que:
- existan las escenas, los personajes, los lugares y los papeles que se nombran;
- cada frase de condición o de cambio esté en la lista;
- a toda escena se llegue desde alguna otra;
- siempre quede al menos una opción sin requisitos, para que nadie se trabe.

No puede revisar que el texto y los cambios digan lo mismo: si la prosa cuenta un
incendio y falta el `>`, eso lo tiene que ver quien escribe.

## 10. La apertura, reescrita

La escena de Zarabad, con los textos de hoy recortados:

```
# Ante las puertas de Zahrim

Cuando: termina una acción
Protagonista: Ashur
Si: Ashur está en Zarabad
Si: Rashak va en el grupo de Ashur

== La advertencia ==
Rashak se adelanta hacia las puertas del palacio. Nadin te retiene un
instante, antes de que lo sigas.

Nadin: No confío en él, señor. Sería mejor irnos y dejarlo aquí.

* Seguir a Rashak hasta el rey.
  Un NPC lo elige: casi siempre
  -> La venta
* Rechazar la audiencia y alejarte.
  Un NPC lo elige: raro
  -> Por tu cuenta

== La venta ==
Rashak recibe una bolsa de manos del tesorero.

Zahrim: Yo ya he pagado.

> Rashak deja el grupo
> Ashur pasa a ser esclavo de Zahrim
> Nadin pasa a ser esclavo de Zahrim
> el grupo de Ashur entra en la compañía de Dahran
-> Fin
```

Las cuatro marcas que hoy guarda la apertura desaparecen: alcanza con mirar quién
va en el grupo, quién es esclavo de quién y cuánto pasó desde «La venta».

**Lo que cambia si el jugador no es Ashur:** hoy la apertura no ocurre. Con esto,
Rashak se suma a Ashur igual, y la venta ocurre si Ashur llega a Zarabad. Pero
todavía no hay nada que haga viajar a un NPC, así que por ahora se queda en la
costa. Eso llega con la etapa 3.

## 11. Qué pasa con lo que hay

| Pieza de hoy | Qué hace | Queda, cambia o desaparece |
|---|---|---|
| Pasos: viñeta, efectos, fin | Un evento es una cadena de pasos. | **Cambia:** pasan a ser escenas. |
| Puntos de activación | Trece momentos de las acciones del jugador. | **Queda,** con frases: «termina una acción», «el grupo llega a…». |
| Fecha fija | El evento salta ese día. | **Queda:** `Cuando: el 31 de enero de 2025`. |
| Quién lo ve (observación) | Se declara aparte. | **Cambia:** sale del protagonista y de `Se ve:`. |
| Prioridad | Ordena los que saltan juntos. | **Queda,** en palabras: `Primero: sí`. |
| Una vez por partida | Ningún evento se repite. | **Cambia:** sigue siendo lo normal, y `Se repite: sí` lo permite. |
| Variables del mundo | Marcas que comparten todos los eventos. | **Desaparece** de los eventos comunes (§4). |
| La pantalla de los eventos | Retratos, texto y opciones. | **Queda** igual. |
| Lua en los eventos | Escribe el texto, las condiciones y los cambios. | **Queda** para las demostraciones y lo muy raro. Los eventos nuevos no lo usan. |

## 12. Las partes

Cada una con su commit:

1. **Leer el formato**, revisar los errores y reescribir la apertura. Si el
   jugador es Ashur, tiene que verse igual que hoy.
2. **El dado, las opciones con requisitos y los NPC que eligen.** La apertura
   funciona con otro protagonista.
3. **Los bloques:** lo anotado, los caminos que se eligen solos, el tiempo, los
   que se repiten y escaparse. Con eso se escribe el cautiverio entero.

## 13. Para decidir

1. **¿El riesgo se muestra?** Propongo que no (§5), como dijiste. Si al probar
   resulta injusto, mostrar la palabra es un cambio chico.
2. **¿Se dice por qué aparece una opción especial?** Propongo que sí, con una
   aclaración corta al lado: «(porque sos ladrón)», «(Nadin)». El jugador ve que lo
   que juntó le abrió una puerta.
3. **¿Qué salidas tiene el cautiverio?** En la muestra hay dos, escaparse y pagar.
   Propongo sumar que alguien del grupo venga a buscarlo y que el captor lo
   venda como esclavo.
