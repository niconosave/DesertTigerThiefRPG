# 24. Los comentarios de los personajes: personalidades por colores, frases con condiciones y la economía de comentarios

| Campo | Valor |
|---|---|
| Estado | Implementado (2026-12-30): las cuatro etapas |
| Versión | 0.2 |
| Fecha | 2026-12-29 |
| Diseño | [Los comentarios de los personajes](../../diseno/comentarios-de-los-personajes.md), §1 a §10 |
| Desarrolla | Más personalidades ([mejoras futuras](../../pendientes/mejoras-futuras.md)); los comentarios entre oficios ([preparación, §27.7](../../diseno/preparacion-antes-del-combate.md)) |
| Cambia | Las frases de la reunión ([contrato 21, §9](./21-preparacion-antes-del-combate.md)); las personalidades (contrato 21, §12); quién propone qué en la reunión (contrato 21, §15) |

## 1. Para qué es este documento

Los personajes comentan lo que pasa según su personalidad, su clase, su raza y
sus relaciones. No sirve para el combate: es sabor. Este documento dice cómo se
hace en el código y en el contenido. Cuando el diseño y este documento no
coinciden, vale el diseño hasta que el usuario apruebe este documento.

Lo que se hace:

1. Las personalidades pasan a ser **colores** (§2).
2. Tres **relaciones nuevas** (§3).
3. Todas las frases se escriben **con condiciones en los archivos** del
   contenido, en uno o en varios (§4).
4. **Tablas de términos**: cómo llama uno a otro, y si le habla de usted o de
   vos (§5).
5. Los **comentarios**: dónde pueden ir en la reunión y la **economía de
   comentarios** de todo el juego (§6 y §7).
6. La **primera tanda** de comentarios (§8).

## 2. Las personalidades

### 2.1. La tabla

Un archivo nuevo, `content/base/personalidades.ron`. Cada personalidad es una
característica (su nombre y su descripción para el jugador siguen en
`caracteristicas.ron`) con sus colores:

```ron
(
    personalidades: [
        (clave: "recto", colores: [Blanco]),
        (clave: "impulsivo", colores: [Rojo]),
        (clave: "valiente", colores: [Rojo, Blanco]),
        (clave: "cauto", colores: [Azul, Negro]),
    ],
)
```

Al cargar se revisa:

- que cada clave exista en `caracteristicas.ron`;
- que **no haya dos personalidades con los mismos colores**: las
  personalidades no se repiten (usuario).

### 2.2. Más de una personalidad

Un personaje tiene **una o más** personalidades. Sus colores son los de todas
juntas. Así no hace falta nombrar todas las combinaciones: un rojo, verde y
azul puede ser «impulsivo» más una personalidad verde y azul, sin un nombre
para las tres.

Al cargar se revisa *(agregado mío)*:

- que **no repita colores**: «valiente» y «recto» juntos repiten el blanco;
- que si la combinación entera tiene nombre, **use ese nombre**: rojo y blanco
  es «valiente», no «impulsivo» y «recto».

### 2.3. Los nombres de ahora

Solo las que tiene alguien. Las demás se crean cuando alguien las necesite.

| Personalidad | Colores | Reemplaza a | Quién |
|---|---|---|---|
| recto | blanco | ordenado | Ashur, Dahran, Zulema |
| impulsivo | rojo | agresivo | Samir, Gorun |
| valiente | rojo y blanco | agresivo (Nadin) | Nadin |
| ~~astuto~~ cauto | azul y negro | ~~cauto~~ (sigue) | Rashak, Hazek, el cazador, Kazir, Miraz, Neshra, Sahmun, Zahrim |

~~Agresivo, cauto y ordenado **desaparecen** de `caracteristicas.ron`. Cauto pasa
entero a astuto porque su descripción ya era azul y negro: «sopesa los
riesgos» (azul), «busca oportunidades» (negro) *(agregado mío)*.~~
Agresivo y ordenado **desaparecen** de `caracteristicas.ron`. **Cauto queda**,
con azul y negro (usuario): no quiere correr riesgos, y menos sin buena
información; no tiene por qué ser inteligente. **Astuto es otra cosa**: el
inteligente, que entiende lo complicado y ve los detalles que a otros se les
pasan. Es **azul solo**, y se crea cuando alguien lo tenga. Orgulloso no es
una personalidad y queda como está.

Las descripciones *(agregado mío; el usuario las cambia)*. La de cauto cambia para que diga lo que dijo el usuario:

| Clave | Descripción |
|---|---|
| recto | Hace lo que es correcto y cumple su deber; quiere un plan y que cada uno haga su parte. |
| impulsivo | Hace lo que siente en el momento: es directo y no le gustan las vueltas. |
| valiente | Va al frente con ganas, pero su deber lo frena; no deja solos a los suyos. |
| cauto | No corre riesgos sin necesidad, ni sin saber bien dónde se mete. |

### 2.4. Lo que hace cada color en la reunión

Lo mismo que hoy, con colores:

| Hoy | Con colores |
|---|---|
| La idea de espiar: cauto, o conoce el lugar | azul o negro, o conoce el lugar |
| Ir escondido: cauto, o conoce el lugar, y el espía pasó | lo mismo, con azul o negro |
| Mandarse sin plan: agresivo | rojo |

Con la tabla de §2.3 nadie cambia de comportamiento, salvo que Nadin suma el
blanco, que hoy no decide nada.

### 2.5. En el núcleo

- `Personalidad` (`encuentros/mod.rs`) deja de ser tres sí o no y pasa a ser
  **un conjunto de colores**.
- `colocacion.rs` arma los colores con las personalidades del actor.
- La tabla viaja con las clases (`ClasesPersonaje`), como las clases que
  vigilan y las de honor (contrato 21, §15). Es lo que el encuentro recibe del
  contenido, y así no cambia `Encuentro::generar`, que se llama en 38 lugares.
- `vocabulario.rs` deja de pedir agresivo, cauto y ordenado.

## 3. Las relaciones nuevas

Las tres van de un actor a otro, en un solo sentido.

| Relación | De quién a quién | Qué es | En la ficha, saliente | En la ficha, entrante |
|---|---|---|---|---|
| `HermanoDeLeche` | Nadin → Ashur | Se criaron juntos: el chico pobre que la casa noble crió con su hijo | Hermano de leche de: | Su hermano de leche: |
| `AyudaInteresada` | Rashak → Ashur | Le prometió ayuda, por su propio interés | Ayuda, por interés, a: | Lo ayuda por interés: |
| `DesconfiaDe` | Nadin → Rashak | No confía en él | Desconfía de: | Desconfían de él: |

Los textos de la ficha son míos; el usuario los cambia.

Dónde: el tipo (`modelo.rs`, `TipoRelacion` y `admite_extremos`), el lector
del contenido (`contenido.rs`), la ficha (`fichas.rs`) y los nombres para los
eventos (`eventos/lua.rs`). Las relaciones no cambian la generación de
escenarios: no están entre las que buscan participantes.

## 4. Las frases con condiciones

### 4.1. Una sola forma para todas

Las frases de la reunión (`preparacion.ron`) y los comentarios se escriben
igual: **líneas**, cada una con **quién la dice**, y **condiciones** que valen
para toda la entrada.

```ron
(
    momento: "meterAlGrupo.si",
    si: [Tiene("espia", "ladron"), Tiene("uno", "bandido"), EnLaCiudad],
    lineas: [
        ("uno", "Tanta vuelta para mirar una pared. En el campo ya estaríamos adentro."),
        ("espia", "En el campo no hay paredes. Por eso no sabés mirarlas."),
    ],
)
```

Las frases de siempre tienen una sola línea. Los comentarios, una o más.

### 4.2. Los papeles

| Papel | Quién es |
|---|---|
| `espia` | el espía, si hay |
| `lider` | el líder del grupo |
| `jugador` | el personaje del jugador |
| `uno`, `otro` | alguien del grupo que no es el espía, ni el líder, ni el jugador |

- El espía, el líder y el jugador son quienes son, y pueden coincidir: el
  jugador suele ser el líder. **`uno` y `otro` son personas distintas** entre
  sí y de todos los demás papeles.
- Son del grupo: aliados, no cautivos, con actor.
- **El personaje del jugador solo dice lo que está escrito para `jugador`**
  *(agregado mío)*: nunca le toca un papel libre.
- `uno` reemplaza al `otro` de hoy, que era «ni el espía ni el líder».

### 4.3. Las condiciones

**Se cumplen todas, a rajatabla** (usuario). Si una no se cumple, la entrada no
sale.

| Condición | Qué pide |
|---|---|
| `Tiene(papel, "clave")` | que tenga esa característica: clase, personalidad, raza (`hombreTigre`), oficio |
| `NoTiene(papel, "clave")` | que no la tenga (por ejemplo, que sea humano) |
| `Color(papel, Rojo)` | que su personalidad tenga ese color |
| `SinColor(papel, Azul)` | que no lo tenga (agregado el 2026-12-30, usuario): algunas cosas no van con ciertas combinaciones; un comentario medio tonto pide blanco y sin azul |
| `Relacion(papel, "Tipo", papel)` | que el primero tenga esa relación con el segundo |
| `ConHonor(papel)` | que su clase tenga honor (`clases.ron`) |
| `DeUsted(papel, papel)` | que el primero le hable de usted al segundo (§5.2) |
| `EnLaCiudad`, `EnElCampo` | dónde es el ataque |

Lo que pasó (si el espía encontró cómo llevarlos, qué plan se eligió) va en el
**momento** (§6), no en una condición.

Todo lo que se nombra se revisa al cargar: momentos, papeles, características,
colores y relaciones. Un error dice el archivo y la frase.

### 4.4. Cuál sale

1. Las entradas del momento cuyas condiciones **se cumplen todas**, con
   personas para todos sus papeles.
2. Entre esas, **las que piden más condiciones**.
3. Entre esas, **una al azar** (el azar de la viñeta, como hoy).
4. Los comentarios dichos hace poco no salen: el juego se acuerda de las
   **últimas 20 entradas** de comentarios *(agregado mío)*.

### 4.5. Los huecos

- `{nombre:papel}`: el nombre.
- `{trato:papel}`: cómo lo llama el que habla (§5.1).
- Los de hoy siguen: `{espia}`, `{mision}`, `{lugar}`, `{camino}`, `{cuantos}`.

### 4.6. Los archivos

- `preparacion.ron`: las frases de la reunión, **pasadas a la forma nueva**.
  Lo de hoy se traduce sin cambiar lo que dicen: `quien` pasa a ser el papel
  de la línea; `clase` y `personalidad`, condiciones `Tiene`; `quien: "honor"`,
  `ConHonor`.
- `comentarios/`: **una carpeta**, con todos los archivos `.ron` que el
  diseñador quiera, leídos en orden de nombre. Los cuatro comentarios de hoy
  pasan acá.
- `terminos.ron`: los tratos y los registros (§5).

## 5. Los términos

### 5.1. Cómo llama uno a otro

Tabla `tratos` en `terminos.ron`. Los papeles son `habla` y `a`. Sale el de
más condiciones; si no hay ninguno, el nombre.

```ron
tratos: [
    (si: [Relacion("habla", "Sirviente", "a")], texto: "señor"),
    (si: [Relacion("habla", "AyudaInteresada", "a")], texto: "príncipe"),
],
```

### 5.2. Usted o vos

Tabla `registros`, con la misma forma. Si ninguna entrada se cumple, **de
vos**, como habla el juego. La condición `DeUsted` la consulta.

```ron
registros: [
    (si: [Relacion("habla", "Sirviente", "a")], usted: true),
    (si: [Relacion("habla", "AyudaInteresada", "a")], usted: true),
],
```

Una línea escrita de usted lleva la condición `DeUsted`; si hace falta, se
escribe la misma entrada dos veces.

## 6. Dónde se comenta

**Después de cada frase de la reunión**, con el mismo momento que esa frase:
`planteo`, `vigias.si`, `meterAlGrupo.no`, `guardias.si`, `carga`, `sinPlan`,
y así con todas. Y en tres momentos más:

| Momento | Cuándo |
|---|---|
| `plan.directo`, `plan.escondido`, `plan.carga` | después de que el jugador dice el plan, antes del montaje |
| `anochece` | después de que se oscurece y se aclara la pantalla |

Los comentarios se eligen **cuando la viñeta llega a esa oportunidad**, no al
armarla. Así la economía usa el momento real (§7). En la cola de momentos de la
viñeta, cada oportunidad es un momento nuevo que, al llegar, se reemplaza por
las líneas del comentario elegido, o por nada.

## 7. La economía de comentarios

Para todo el juego (usuario). Va en la partida, no en la viñeta.

- **La cuenta**: cuántas líneas de comentarios escuchó el jugador hace poco.
- **Sube 1 por línea** de comentario dicha.
- **Baja 2 por minuto real**, hasta cero.
- ~~**Un comentario sale solo si**, sumando sus líneas, la cuenta **no pasa de
  4**. Si pasaría, no sale, aunque se cumplan sus condiciones.~~
- **Un límite alto, para que se acumule** (usuario): hay ratos de mucha charla
  y ratos de poca.
- **Pasado el límite, un chequeo al azar** (usuario): cuanto más se pasa, más
  difícil. Así los personajes se van callando de a poco, y no de golpe.
- Las frases de la reunión (el espía, las propuestas, las preguntas) **no
  suman** y salen siempre.

Cómo se calcula *(números míos; se ajustan jugando)*:

- **Límite: 8 líneas.** Si con las líneas del comentario la cuenta no pasa de
  8, sale.
- Si pasa, **el exceso** es cuántas líneas pasa. Sale con probabilidad
  **(8 − exceso) / 8**: pasarse por 1 es 7 de 8; por 4, la mitad; por 8 o más,
  nunca.
- Si no sale, la cuenta no cambia.

Con la cuenta vacía entran cuatro intercambios de dos seguidos; de ahí en más
cuesta cada vez más, y en cuatro minutos callados la cuenta vuelve a cero.

**El reloj** es el real. En las pruebas, un reloj fijo, para que den siempre
lo mismo.

## 8. La primera tanda

La escribo yo y el usuario la cambia. Sale del diseño (§6), con los colores y
las relaciones aprobados:

| Momento | Condiciones | Líneas |
|---|---|---|
| `meterAlGrupo.si` | espía ladrón, uno bandido, en la ciudad | Bandido: «Tanta vuelta para mirar una pared. En el campo ya estaríamos adentro.» Ladrón: «En el campo no hay paredes. Por eso no sabés mirarlas.» |
| `meterAlGrupo.si` | espía bandido, uno ladrón, en el campo | Ladrón: «Con tanto ruido, me extraña que hayas visto algo.» Bandido: «Vi lo que hacía falta. El resto lo veo con la espada.» |
| `guardias.si` | espía ladrón, uno hostigador, en la ciudad | Hostigador: «Sabés cómo es la puerta. Lo de adentro te lo estás imaginando.» Ladrón: «Me lo imagino bien. Por eso sigo vivo.» |
| `entradaEspecial.si` | espía ladrón, uno caballero, en la ciudad | Caballero: «¿Por las cloacas? ¿Como las ratas?» Ladrón: «Las ratas siempre salen vivas.» |
| `plan.escondido` | uno con honor | «Escondidos. Como ladrones.» |
| `plan.escondido` | uno con honor, otro ladrón | Uno: «Escondidos. Como ladrones.» Otro: «Como ladrones que vuelven vivos.» |
| `plan.carga` | uno hermano de leche y sirviente del líder, que es el jugador | Uno: «¡No hay nada como un día de batalla! ¿No es cierto, {nombre:jugador}...? Señor.» Jugador: «Como siempre, {nombre:uno}.» |
| `meterAlGrupo.si` | uno desconfía del espía, de usted con el líder | Uno: «Si {nombre:espia} dice que es seguro, yo miraría dos veces, {trato:lider}.» Espía: «Mirá todas las veces que quieras. Igual vas a entrar por donde te digo.» |
| `meterAlGrupo.si` | el espía da una ayuda interesada al líder, que es el jugador | Espía: «Le dije que conmigo no le iba a faltar nada, {trato:jugador}. Después hablamos de lo mío.» |
| `sinPlan` | uno blanco | «Sin plan, cada uno va a hacer lo que quiera.» |
| `objetivo.no` | uno azul | «¿Y no viste nada más? Así vamos medio a ciegas.» |
| `objetivo.si` | uno negro | «¿Y qué más hay para llevarse?» |
| `planteo` | uno rojo | «¿Para qué tanta charla? Ya quiero que empiece.» |

Más los cuatro comentarios de hoy (dos de las entradas especiales y dos de los
guardias), pasados a la forma nueva.

El ejemplo de la raza del diseño (§6.4) queda afuera: pide una condición sobre
la armadura del grupo, y no la sumo para un solo comentario.

## 9. Inventario del código

| Pieza | Dónde | Qué pasa |
|---|---|---|
| Las personalidades | `content/base/caracteristicas.ron`, `personalidades.ron` | **Cambian:** salen agresivo, cauto y ordenado; entran recto, impulsivo y valiente; cauto queda; con su tabla de colores (nueva) |
| Los actores | `content/base/actors/*.ron` | **Cambian:** las personalidades nuevas (§2.3) y las relaciones nuevas (§3) |
| La personalidad de la ficha | `encuentros/mod.rs` (`Personalidad`), `generacion/colocacion.rs`, `generacion/vocabulario.rs` | **Cambian:** un conjunto de colores |
| La tabla en el núcleo | `encuentros/equipo.rs` (`ClasesPersonaje`), `desert-tiger-app/src/clases.rs` | **Cambian:** llevan la tabla de personalidades |
| Quién propone | `encuentros/preparacion/reconocimiento.rs`, `opciones.rs` | **Cambian:** azul o negro en vez de cauto; rojo en vez de agresivo |
| Las relaciones | `modelo.rs`, `desert-tiger-app/src/contenido.rs`, `fichas.rs`, `eventos/lua.rs` | **Cambian:** tres tipos nuevos |
| Las frases | `desert-tiger-app/src/frases.rs` | **Cambia:** las entradas con líneas, papeles y condiciones; leer la carpeta y los términos; revisar lo que se nombra |
| La viñeta | `desert-tiger-app/src/sesion/preparacion.rs` (`frase`, `quien_dice`, `texto_de`, la cola de momentos) | **Cambia:** elegir por condiciones; las oportunidades de comentario; los huecos nuevos |
| La economía | `desert-tiger-app/src/sesion.rs` (`Partida`) y un módulo nuevo `comentarios.rs` | **Nueva:** la cuenta, el reloj y las últimas entradas dichas |
| La carga del contenido | `desert-tiger-app/src/contenido.rs` | **Cambia:** leer `personalidades.ron`, `terminos.ron` y la carpeta `comentarios/` |
| La pantalla | `desert-tiger-terminal` | **Queda:** los comentarios son subtítulos como los de hoy |

`sesion.rs` y `contenido.rs` no se formatean: solo cambios chicos a mano.

## 10. Contenido que cambia

- `caracteristicas.ron`: las cuatro personalidades nuevas y sin las tres
  viejas.
- `personalidades.ron`, `terminos.ron` y `comentarios/`: nuevos.
- `preparacion.ron`: pasado a la forma nueva.
- Los actores con personalidad (§2.3) y las relaciones (§3). **Rashak, Nadin y
  Ashur** están en archivos que el usuario está editando: se tocan solo las
  líneas de características y de relaciones, y se pregunta antes.

## 11. Pruebas

Solo las que protegen algo importante:

1. **A rajatabla:** una entrada con una condición que no se cumple nunca sale.
2. **La más precisa:** entre dos que se cumplen, sale la de más condiciones.
3. **La economía:** con el reloj fijo, hasta el límite sale siempre;
   pasándose por 8, nunca; y con cuatro minutos más, vuelve a salir.
4. **El contenido se revisa:** dos personalidades con los mismos colores, un
   actor que repite un color y una condición con un nombre que no existe dan
   error.

Las pruebas de la reunión que ya hay se adaptan con cambios mínimos.

## 12. Etapas

Un commit por etapa:

1. **Las personalidades por colores**: contenido, núcleo y quién propone. El
   juego se comporta igual.
2. **Las relaciones nuevas**.
3. **Las frases con condiciones**: la forma nueva, `preparacion.ron` pasado, los
   términos y el registro.
4. **Los comentarios**: la carpeta, las oportunidades, la economía y la primera
   tanda.

## 13. Fuera de alcance

- Las marcas en los intercambios (mejoras futuras).
- La moralidad y la cultura.
- Comentarios fuera de la reunión: el campamento, los viajes, el combate. La
  economía ya queda lista para ellos.
- Que la venta en Zarabad cambie las relaciones con Rashak.
- Condiciones sobre el equipo, la hora o el estado de los personajes.

## 14. Cómo quedó (2026-12-30)

- **La carga** (`plan.carga`) la propone `uno` con honor: ya no el líder ni el
  espía (antes, cualquiera con honor que no fuera el jugador).
- **Las frases que pedían impulsivo** piden el color rojo, para que el
  valiente las siga diciendo.
- **El comentario del blanco** en `sinPlan` pide además que no sea valiente:
  si no, el valiente, que también es rojo, propone mandarse sin plan y se
  contesta a sí mismo. ~~Falta una condición «sin ese color»; por ahora
  alcanza con `NoTiene`.~~ Ahora pide `SinColor("uno", Rojo)`.
- **El jugador en un comentario** contesta en voz alta; en las frases de la
  reunión, sus líneas siguen yendo a su globo.
- **Los comentarios tienen su propio azar**: dependen de la hora real, y así
  no cambian el resto de la reunión ni el chequeo del vigía.
- **Los cuatro comentarios de antes** pasaron a `comentarios/reunion.ron`, con
  los momentos de las frases que comentan (`entradaEspecial.si`,
  `guardias.si`).
