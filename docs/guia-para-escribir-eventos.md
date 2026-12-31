# Guía para escribir eventos

Para diseñadores y para mods. No hace falta saber programar. Cada evento es un
archivo de texto terminado en `.evento`, dentro de `content/base/events/`. El
nombre del archivo va en minúsculas, sin espacios ni acentos:
`la_venta.evento`.

Si algo está mal escrito, el juego no arranca y dice en qué archivo, en qué línea
y qué quisiste decir.

## Un evento entero

```
# La carta

Cuando: termina una acción
Protagonista: Ashur
Papeles:
  mensajero: alguien que está en Zarabad y es navegante
Si: Ashur está en Zarabad

== Una carta sin firma ==
{mensajero} te espera en la puerta con un papel doblado.

mensajero: Me dijeron que se la diera a usted y a nadie más.

* Abrirla delante de él
  > anotar en el mundo: la carta fue leída
  -> Lo que decía
* Quemarla sin leer
  El papel tarda en prender.
  -> Fin

== Lo que decía ==
- Si: Nadin va en el grupo
  Nadin lee por encima de tu hombro y se queda callado.
- Si no:
  La leés dos veces.
-> Fin
```

## Antes de la primera escena

| Línea | Qué dice |
|---|---|
| `# Título` | El nombre del evento. Siempre es la primera línea. |
| `Cuando:` | Una fecha (`el 31 de enero de 2025`) o un momento (abajo). Obligatoria. |
| `Protagonista:` | A quién le pasa. Si falta, es el jugador. |
| `Papeles:` | Quién más participa, uno por línea y corridos. |
| `Si:` | Qué tiene que cumplirse. Puede haber varias; se cumplen todas. |
| `Primero: sí` | Va antes que los otros eventos del mismo momento. |
| `Se repite: sí` | Puede ocurrir más de una vez. |

**Momentos:** puede elegir qué hacer · empieza un viaje · empieza un ataque ·
empieza un rescate · empieza un robo · viaja entre dos lugares · llega a destino ·
acampa · termina una acción · termina el turno de los demás · pasa el tiempo (es lo
mismo que el anterior).

**Papeles y protagonista** se llenan así:
- con un nombre: `Zulema`. Si dos se llaman igual, o si el nombre puede cambiar,
  sirve la clave de su archivo: `principe_perdido`;
- `alguien que está en Nuris y es navegante`, `alguien preso` (solo vivos);
- `quien mató a Kazir`, `quien tiene preso a Tamin`;
- `el padre de Tamin`, `la madre de Ashur`, `el dueño de Cofre de Darun`;
- `un lugar que …`, `un objeto que …`;
- `el primero que haya entre`, y debajo, más corrida, una lista de las anteriores.

Si no hay nadie para un papel, el evento no ocurre. Si hay varios, va el primero.

## Dentro de una escena

| Se escribe | Quiere decir |
|---|---|
| `== Nombre ==` | Empieza una escena. |
| Texto | Narración. Una línea en blanco separa un momento del siguiente. |
| `Nadin: …` | Habla Nadin. Sirve también un papel. |
| `{captor}` | Escribe el nombre de ese papel. |
| `* …` | Una opción, en una sola línea. Lo que pasa va debajo, corrido. |
| `Si: …` debajo de una opción | La opción aparece solo si se cumple. |
| `-> Otra escena`, `-> Fin` | Cómo sigue. |
| `- Si: …`, `- Si no, pero: …`, `- Si no:` | Un camino u otro. Lo de cada uno va corrido. |
| `- Para cada persona que …:` | Lo de abajo le pasa a `esa persona`. También `lugar` y `objeto`. |
| `> …` | Un cambio. |
| `// …` | Una nota para vos; el juego no la lee. |

**Y, o, no.** `Nadin es ladrón o músico`, `Nadin no está herido y va en el
grupo`. Para mezclar «y» con «o» se usa una lista, más corrida que lo que pasa:

```
- Si todas:
    Nadin no está herido
    alguna:
      Nadin es ladrón
      Rashak va en el grupo
  Pasa esto.
```

También hay `Si alguna:` y `Si ninguna:`.

## Lo que se puede preguntar

Con el nombre de una persona, un lugar, un objeto o un papel adelante. Todas
aceptan «no».

- **Cómo es:** `es ladrón`, `está herido`. Cualquier característica de
  `caracteristicas.ron`.
- **Vida y libertad:** `está vivo`, `está muerto`, `está preso`, `está libre`.
- **Quién es:** `es el jugador`, `es Miraz`.
- **Dónde está:** `está en Zarabad`. Sirve con una región o una compañía.
- **El grupo:** `va en el grupo` (el del protagonista), `va en el grupo de Ashur`,
  `encabeza un grupo`.
- **Familia:** `es hijo de`, `es padre de`, `es madre de`, `es hermano de`,
  `es hermano de leche de`.
- **Trato:** `es enemigo de`, `tiene un pacto con`, `tiene tratos con`, `sirve a`,
  `es guardia de`, `desconfía de`, `ayuda por interés a`.
- **Cautiverio:** `es prisionero de`, `tiene preso a`, `es esclavo de`,
  `es amo de`, `fue liberado de`, `fue salvado por`, `salvó a`.
- **Muerte:** `mató a`, `fue matado por`.
- **Lugares y cosas:** `gobierna`, `conoce`, `comercia con`, `es dueño de`,
  `pertenece a`, `lleva a`, `es dueño de un tesoro`.
- **Entre lugares:** `le vende a`, `está conectado con`, `abarca`, `bloquea`,
  `es afluente de`, `es el origen de`.
- **Deseos y deberes:** `desea`, `debe`, `necesita`, `es llamado a`.

Sin nadie adelante:

- `ya pasó La venta`, `pasaron 14 días desde La venta` (días, semanas, meses,
  años). Vale para escenas de otros archivos; si hay dos con el mismo nombre,
  `Bloque / La venta`.
- `es antes del 3 de marzo de 2025`, `es después del 3 de marzo de 2025`.
- `anotado que mintió`, `sospecha es 3 o más`, `sospecha es 2 o menos`.

## Lo que se puede cambiar

- **Cómo es:** `> Nadin queda herido`, `> Nadin ya no está herido`,
  `> Zarabad deja de ser puerto`.
- **Relaciones:** `> Ashur pasa a ser enemigo de Zahrim`,
  `> Darun ya no gobierna Azraván`, `> Zarabad le vende cerveza a Nuris`.
- **Cautiverio:** `> Nadin queda preso de Zahrim`,
  `> Nadin pasa a ser esclavo de Zahrim`, `> Nadin queda libre`.
- **Muerte:** `> Samir mata a Kazir`.
- **Mover:** `> Tamin aparece en Nuris`, `> Zahrim se lleva a Tamin`,
  `> Ashur se lleva Copa de las Dos Mareas`.
- **Grupo:** `> Rashak se suma al grupo de Ashur`, `> Rashak deja el grupo`.
- **Compañías:** `> el grupo de Ashur entra en la Compañía de Dahran`, `sale de`,
  `> Nadin encabeza la Compañía de Dahran`.
- **Conocer un lugar:** `> Ashur conoce Nuris`.
- **Anotar:** `> anotar: mintió`, `> sumar 1 a sospecha`, `> restar 1 a sospecha`,
  `> borrar: mintió`. Se olvida al terminar el evento. Con `en el mundo` dura toda
  la partida: `> anotar en el mundo: mintió`, `> sumar 1 en el mundo a fama`.
- **Reusar:** `> hacer: Otra escena` pasa por esa escena y vuelve.

## Todavía no se puede

Dados, tablas, que un NPC elija, cuánto dura una escena y pedazos de Lua. Están
diseñados en [formato de los eventos](./diseno/formato-de-los-eventos.md).
