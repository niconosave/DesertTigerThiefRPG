# Plan: combate, rehacer sin parches tres arreglos del plan 091

| Campo | Valor |
|---|---|
| ID | PLAN-2026-092 |
| Estado | Completado (2026-12-21) |
| Creado | 2026-12-20 |
| Actualizado | 2026-12-21 |

## Resultado buscado

Tres arreglos del plan 091 dejan de ser parches: la decisión sale bien desde
el principio en vez de corregirse después. Se suma un cuarto caso que
mostró la prueba jugable del 2026-12-20: la persecución que se reinicia.
Rendimiento y éxitos se miden antes y después, con los mismos comandos.

## Referencias

- Plan anterior: [PLAN-2026-091](./2026-12-20-91-combate-errores-prueba-jugable.md),
  pasos 2, 4 y 6 (lo que se rehace).
- Diseño: [combate en capas](../../diseno/combate-refactor-en-capas.md),
  secciones 17 (la dirección) y 18 (el plan 091).
- Contrato: [16](../../tecnica/acciones/16-combate-refactor-en-capas.md),
  secciones 4.9 y 4.10.
- Registros de la prueba jugable del 2026-12-20, en `target/registros-combate`:
  - campamento: `1797815911-6`, `1797815964-8` (los 2 de un lado y 1 del
    otro);
  - campamento con «esperar»: `1797815758-6`, `1797816169-5`;
  - palacio: `1797816583-13` (la persecución que se reinicia).

## Criterio

- **Sin parches.** Un parche es dejar que el algoritmo decida mal y agregar
  después una condición que deshaga la decisión, o atar un síntoma con una
  memoria o un número fijo. Un criterio nuevo dentro de la decisión sí vale.
- **El código prolijo pesa más que los resultados.** Si un diseño nuevo da
  resultados claramente peores, se rediseña (otro refactor), no se vuelve
  al parche ni se le agrega otro.
- **Medir antes y después** (ver «Medición»): los éxitos tienen que quedar
  parecidos a los de hoy y el rendimiento, dentro del ruido.
- Se juzgan las decisiones de la IA, con bandos iguales, no el balance.

## Medición

### Rendimiento

- Comando (todos los escenarios, 120 pulsos):
  `ESCENARIOS=todos PULSOS=120 cargo test --release -p desert-tiger-app
  --features perfil medicion_pulsos -- --ignored --nocapture`.
- Lo que se compara por escenario:
  - la media y el máximo por pulso;
  - las llamadas por pulso a `mapa_rutas` y a `Evaluador::nuevo`.
- Tolerancia: la media no sube fuera del ruido (unos 10 %) y el máximo no
  pasa de 25 ms.
- Los pulsos lentos: con `PICOS=16` la medición ya detalla, por etiqueta,
  cada pulso de más de 16 ms. No hizo falta agregar nada.

**Base del paso 0 (2026-12-20)**, con `PICOS=16`:

- Las medias van de 0,9 a 8,4 ms. Las más altas son las calles ordenadas
  con río y mar (8,4), el fuerte en descampado (8,2), el fuerte en ladera
  (8,0) y el fuerte en ribera (7,9).
- El máximo es de 27,4 ms (calles ordenadas, río).
- Hay 33 pulsos de más de 16 ms, todos en las calles ordenadas, el fuerte
  y una calle del barrio viejo. Salen de tres causas:
  - `GrafoPasos::construir` dentro de la percepción, que se arma dos veces
    en el pulso (8 a 15 ms);
  - `conviene_juntos` al decidir el combate (5 a 12 ms);
  - `mapa_rutas`, de 5 a 8 veces en el pulso (3 a 6 ms).
- Ninguna de las tres es parte de este plan. Van al plan de rendimiento de
  fondo, salvo que el cambio A sume a la tercera.

### Éxitos

- Banco de capacidad: `cargo test --release -p desert-tiger-app
  capacidad_combate -- --ignored --nocapture`, 20 semillas por escenario.
  La referencia está en `crates/desert-tiger-app/tests/datos/capacidad.txt`.
- Se comparan los desenlaces (éxito, captura, retirada, sin desenlace,
  bloqueado), las trabas y la mediana de pulsos hasta el objetivo.
- Dos puntos de comparación:
  - **091**, la referencia regrabada en el paso 0 (2026-12-20), que es la
    que manda;
  - **6.7**, la referencia anterior (`git show
    1e35b49:crates/desert-tiger-app/tests/datos/capacidad.txt`), solo para
    ver si se recupera lo que perdió el 091.
- Reproducción de los errores de la prueba jugable: `errores_prueba_jugable`
  en `ataque.rs`. Sus detectores no pueden volver a subir.

**Éxitos por escenario (de 20)**, en la referencia de la 6.7 y en la regrabada en el paso 0:

| Escenario | 6.7 | 091 |
|---|---|---|
| Calles, barrio ordenado, sin agua | 14 | 9 |
| Calles, barrio viejo, río y mar, puerto | 4 | 4 |
| Campamento elevado en ladera | 11 | 7 |
| Descampado | 10 | 11 |
| Fuerte en descampado | 5 | 2 |
| Gran puerto, blanco en la aduana | 3 | 0 |
| Palacio, barrio ordenado, puerto | 1 | 1 |
| Palacio, barrio viejo, sin agua | 12 | 12 |

El 091 bajó los éxitos en cuatro escenarios. En el campamento, las capturas
pasaron de 4 a 9. Es probable que sea en parte el grupo más cuidadoso del
paso 2 (no se para donde lo alcanzan varios); el cambio A lo vuelve a medir.

## Los cuatro cambios

### A. El peligro dentro del camino (rehace el paso 2 del 091)

**Hoy hay dos medidas del peligro, y una se usa como veto.**

- El evaluador tiene la amenaza: para cada casilla, cuándo llega el primer
  rival a su contacto (`Evaluador::amenaza`, `direccion/postura.rs:633`).
  Sus rutas le suman a cada casilla el `riesgo` del encargo si el rival
  llega a tiempo (`postura.rs:651`). Esto es un criterio dentro del camino.
- El reparto tiene aparte la `Exposicion`: cuántos rivales alcanzan una
  casilla contra cuántos compañeros tiene al lado (`reparto.rs:222`). Se
  usa de dos formas:
  - para elegir el lugar final (`reparto.rs:850`). Esto es un criterio de
    elección y está bien;
  - para vetar el primer paso de una ruta que se calculó sin conocerla:
    `reparto.rs:594`, `608`, `799`, `850` (el primer paso) y `1342`. Esto es
    el patrón «decide y se arrepiente».
- Quién se cuida es un booleano aparte (`acepta_exponerse`, `reparto.rs:268`),
  mientras el encargo táctico ya trae su propio `riesgo`.

**Diseño.**

1. **Una sola capa de peligro inmediato por bando y pulso.** Va en la
   `Tactica` (`reparto.rs:126`), que ya se arma una vez por bando y pulso.
   Para cada casilla guarda cuántos rivales llegan a golpearla a tiempo,
   sacado de las mismas llegadas que usa hoy la amenaza. La `Exposicion`
   pasa a leerse de esa capa en vez de calcularse aparte.
2. **Cada encargo dice cuánto peligro acepta.** Es el `riesgo` que ya tiene
   el encargo táctico, extendido a `Ir` y a `Paso`. Lo fija la maniobra o la
   clase:
   - quien acomete, pelea o va por un caído, cero;
   - la línea, la escolta y quien busca, alto.

   Reemplaza a `acepta_exponerse`.
3. **El camino se busca con ese peso.** Con rivales enterados cerca, las
   rutas de `Ir` y las de las maniobras que arman un `Paso` se buscan con el
   costo de peligro: las rutas del evaluador con la capa nueva. El primer
   paso ya sale bueno. Sin rivales cerca, todo sigue por el mapa físico
   guardado, como hoy.
4. **Lo que se borra:** `paso_expuesto` y los cinco vetos. Elegir el lugar
   final que no quede expuesto se queda, porque es un criterio de elección.

**Riesgos.**

- Las rutas con costo no se guardan como el mapa físico. Si se buscan
  demasiadas veces por pulso, sube el tiempo. Se mide `mapa_rutas` y el
  tiempo del reparto en cada escenario.
- Un costo alto en vez de una prohibición deja pasar por una casilla
  expuesta cuando no hay otra salida. Es lo que hacía a mano la regla «salvo
  que mejore» de `paso_expuesto`.

### B. El lugar para arrimarse, atado al blanco (rehace el paso 4 del 091)

**Hoy** (`planes/sigilo.rs:291–455`):

- El plan elige el lugar a dos casillas del rival a la vista más cercano en
  ese momento.
- El plan mismo reparte las casillas entre los miembros (`lugares_alrededor`),
  un trabajo que es del reparto.
- Dos memorias atan los síntomas:
  - el lugar se conserva en `PlanLocal::puesto` mientras quede un rival
    cerca;
  - cada uno conserva su casilla, leída de los papeles activos.

**Por qué es parche.** El lugar depende de algo que se mueve: quién está más
cerca en ese pulso. Las memorias frenan el cambio en vez de evitarlo. El
reparto de casillas está duplicado.

**Diseño.**

1. **El plan elige el lugar contra su blanco, no contra el más cercano.**
   El blanco es el objetivo de la misión, o el jefe cuando se viene a matar.
   Si no está a la vista, es el guardia que lo cubre. El lugar es el
   conjunto de casillas ocultas desde las que la carga llega al blanco a
   tiempo, valoradas con la previsión de vigilancia que ya se calcula una vez
   por pulso. Cambia solo si el blanco cambia o si el lugar deja de servir:
   lo vieron o ya no se llega a tiempo.
2. **El plan no reparte casillas.** La maniobra le da a cada miembro un
   `Ir` con esas casillas (preferidas por cercanía al blanco), y el reparto
   las distribuye con sus reglas de reservas.
3. **El compromiso vive en el reparto, para todos los `Ir`.** Quien ya iba a
   una casilla del conjunto y sigue siendo aceptable la conserva. Se usa la
   ruta que el reparto ya guarda por ficha (`Reparto::movimientos`,
   `reparto.rs:151`). Sirve también a la línea, la escolta y la búsqueda.
4. **Lo que se borra:**
   - `lugares_para_cargar` y su lugar vigente;
   - la casilla previa de `lugares_alrededor`;
   - el uso de `PlanLocal::puesto` para arrimarse.

   `lugares_alrededor` queda solo para el mirador y el acecho, si todavía lo
   necesitan, sin memoria propia.

**Nota.** En el 091 se probó y se descartó medir el mirador contra la ronda
conocida, porque en el caso reproducido Kazir es un guardia fijo. Esto es
distinto: el lugar se ata al blanco del plan, no a la ronda de un guardia.

**Riesgo.** Si el blanco está lejos de todo lugar oculto, puede no haber
conjunto. Entonces se forma donde están, como hoy con el último recurso.

### C. La búsqueda en equipos (rehace el paso 6 del 091)

**Hoy** (`encargo_explorar`, `reparto.rs:1234`):

- Cada explorador elige su frontera en el reparto y el grupo no tiene
  noción de búsqueda en común.
- El arreglo del 091 tiene tres piezas:
  - un líder implícito (el primer explorador);
  - una distancia fija (`CERCA_DEL_LIDER = 8`);
  - una excepción por tipo de plan (en sigilo no aplica).

**Por qué es parche.** Es una correa sobre una decisión individual. Además,
la prueba jugable mostró el caso que la excepción deja pasar: en el
campamento, en sigilo, el grupo se partió (2 de un lado y 1 del otro, a 15
casillas) antes de la alarma y quedó así para el combate (registros
`1797815911-6` y `1797815964-8`).

**Diseño.** La búsqueda la coordina el plan, como pide la dirección (la
coordinación sale del plan, no del reparto).

1. **El plan arma equipos.** Nadie busca solo salvo que sea el único que
   queda. En silencio, tantos equipos de dos o más como se pueda, porque
   cubren más terreno antes de que los vean. Yendo abiertamente, uno solo.
   Elegir cuántos equipos según el plan es una decisión legítima de plan, no
   una excepción.
2. **Cada equipo recibe una zona.** Las fronteras se agrupan por los
   espacios del contexto (los cuartos y patios que ya marca el generador) o
   por cercanía, y cada equipo toma la zona más cercana que nadie tiene.
3. **Dentro de la zona reparte el reparto.** Cada miembro recibe un `Ir` con
   las fronteras de su zona y las casillas junto a sus compañeros de equipo.
   El compromiso de B evita que se las intercambien.
4. **Las zonas se reparten de nuevo solo cuando cambian:** una zona quedó
   vista, apareció otra o un equipo perdió a uno. No se recalculan en cada
   pulso.
5. **Lo que se borra:** `CERCA_DEL_LIDER` (y el comentario de
   `ALCANCE_RIVAL` que quedó partido a su lado, `reparto.rs:196–200`), el
   líder implícito y la excepción por tipo de plan.

**Riesgo.** En el 091 se descartó explorar detrás de un guía: trababa y, en
silencio, tardaba tanto que los descubrían (el rescate del palacio bajó de
13 éxitos a 4). Los equipos se diferencian en dos cosas: cada equipo cubre
varias fronteras de su zona y no una sola, y con cuatro hay dos equipos. Con
tres (el rescate de Tamin) queda un solo equipo, y ese es el caso que más
hay que mirar en el banco.

### D. La persecución que se reinicia (nuevo)

**Hoy** (`maniobras/perseguir.rs:7`, `direccion/combate.rs:827`):

- Se persigue siempre que el rival huye, con un combustible fijo según la
  llegada.
- Al agotarse, la persecución se interrumpe, y en el pulso siguiente se
  vuelve a proponer igual.
- En el palacio (`1797816583-13`, pulsos 306 a 348) pasó cuatro veces
  seguidas: un guardia solo cruzó el mapa y derribó a los que cargaban a los
  caídos. No es absurdo, porque quien carga es más lento, pero «agotado» no
  significa nada si se reinicia en el acto.

**Diseño.**

- Perseguir conviene si se puede alcanzar al que huye: su llegada estimada
  entra en el alcance de la carga, o baja de un pulso a otro.
- La persecución termina cuando deja de ganar terreno. El mismo criterio
  impide que se vuelva a proponer mientras no cambie la situación.
- Si quien huye es más lento (carga a un caído), seguir persiguiendo sale
  solo, sin reinicios.

## Paso 1: el peligro dentro del camino (2026-12-20)

**Lo que quedó.**

- **La capa** es `PeligroInmediato` (`direccion/reparto.rs`). Se arma una
  vez por bando y pulso, a pedido, en `Mapas::inmediato`, junto al mapa de
  peligro.
  - Cuenta cuántos rivales pueden golpear cada casilla el próximo pulso
    (`MapaPeligro::alcanzan_pronto`, `peligro.rs`). Es el primer pulso de
    las llegadas de `inundar`, con sus mismas reglas: las paredes, las
    puertas y quien ocupa la casilla cuentan, y el rival que ya está pegado a
    uno de los nuestros queda trabado.
  - Del lado del grupo cuentan solo los guardias enterados, como antes.
  - `exceso` dice cuántos rivales de más alcanzan a una ficha en una casilla,
    contra los compañeros que tendría al lado. Es la misma cuenta del 091,
    ahora con caminos en vez de distancia en línea recta.
- **El costo en los caminos.**
  - Las rutas físicas (`recorrer_rutas_con`, `ruta_hacia_con`, `espacio.rs`)
    y las tácticas del evaluador (el parámetro `Exponerse` de `rutas`,
    `movimiento` y `refugio`, `postura.rs`) suman `PESO_EXPOSICION` (6, como
    un repliegue bajo amenaza) por cada rival de más.
  - En silencio mandan las rutas sigilosas, como antes.
- **Las elecciones de un paso suelto** (los `Pasos` del reparto y los pasos
  en guardia, `pasos_en_guardia`) ponen la exposición primero en su clave.
  Quedarse también es una opción: si todo lo que avanza expone más que
  donde está, no da el paso. Es un criterio de la elección, no un veto
  posterior.
- **Quien va por un caído** busca un camino que no pise ninguna casilla
  donde lo alcanzan varios. Si no lo hay, lo deja.
- **Lo que se borró:** `Exposicion`, `exposicion`, `paso_expuesto`,
  `ALCANCE_RIVAL` y los vetos al primer paso (`ir`, `ir_tactico`, el
  `Paso` en guardia y el veto doble de `encargo_evacuar`).

**Diferencias con la propuesta.**

- No hizo falta un campo de riesgo en cada encargo. Quién se cuida lo sigue
  diciendo `acepta_exponerse` (el papel y la maniobra, como antes), que
  ahora decide si hay costo y no si se veta.
- La capa no sale del mapa de peligro entero. Armarlo en cada pulso solo
  para esto subía la media un 9 %, así que se calcula su primer pulso con
  las mismas reglas.

**Detector.** El de «expuesto solo» de la reproducción ya no cuenta a quien
sale de donde lo alcanzaban más rivales. Ese es el escape, no el error: un
escolta que sigue al rescatado pasa de 3 rivales a 2.

**Resultados.**

- **Reproducción** (5 semillas, el mismo detector en los dos):
  - expuestos solos, de 10 a 15;
  - sin progreso 30 pulsos, de 1 a 2 (palacio, emboscar y cargar);
  - los demás, iguales.

  Las partidas se separan pronto, así que buena parte de la diferencia es
  que se juegan distinto. Hay un caso nuevo que es el riesgo anunciado: en
  las calles (semilla 2, pulso 69), el último en pie lleva a un caído hacia
  la salida y pasa junto a dos de los tres que lo persiguen, porque todos
  los caminos pasan por ahí. Antes el veto lo dejaba quieto hasta que lo
  alcanzaban.
- **Banco:** dentro de la tolerancia, sin bloqueos ni trabas nuevas.
  - Los éxitos suben de 46 a 48 en total: calles ordenadas 9 a 10, calles
    del barrio viejo 4 a 2, descampado 11 a 13, aduana 0 a 1, los demás
    iguales.
  - Las capturas del campamento bajan de 9 a 8.
- **Rendimiento,** medido uno tras otro contra la base para descontar el
  ruido (la base sola varió 7 % entre dos corridas):
  - la suma de las medias sube un 3 %;
  - la capa cuesta 0,3 ms en 120 pulsos;
  - las rutas con peligro se buscan pocas veces (hasta 0,4 por pulso, en
    las calles ordenadas).

  Los pulsos de más de 16 ms van de 40 a 49 y son de las mismas tres
  causas de la base. La partida cambia y con ella los picos. Las rutas con
  peligro aparecen en 3 de esos pulsos, con menos de 1 ms cada vez.
- **Pruebas:** las fallas de antes. Una de las cuatro del núcleo
  (`escenarios_simples_conectados`) ahora pasa.

## Paso 2: el lugar para arrimarse, atado al blanco (2026-12-21)

**Qué se hizo.**

- **El papel lleva el centro, no la casilla.** `Papel::Apostado` pasa a
  `{ centro, borde, a_salvo }` y `Papel::Acecho` a `{ blanco }`. Todos los
  miembros reciben el mismo papel; el encargo los convierte en un `Ir` con
  las casillas alrededor del centro (`casillas_apostado`,
  `casillas_alrededor`), preferidas por cercanía al centro. El plan ya no
  reparte casillas.
- **El blanco.** `blancos_para_cargar` ordena los rivales que el grupo ve
  por distancia al objetivo de la misión (el botín o el cautivo); sin
  objetivo conocido, por cercanía. `lugar_para_cargar` toma el primero
  alrededor del cual hay casillas ocultas para todos; si ninguno las tiene,
  el primero sin exigir que estén a salvo.
- **El compromiso vive en el reparto.** `Direccion::destinos` guarda la
  casilla que cada ficha eligió en el pulso anterior. En `ir`, a igual
  preferencia, se sostiene esa casilla mientras siga en el conjunto. Vale
  para todos los `Ir`.
- **Los lugares se reservan.** Una casilla donde alguien se queda (línea,
  puesto, los lados de quien acomete o escolta) no la elige nadie más en
  el pulso (`Reparto::tomados`, `Clase::toma_lugar`). Las metas de paso,
  como la frontera de la búsqueda o la salida, se comparten.
- **Se borró:** `lugares_para_cargar` y su lugar vigente,
  `lugares_alrededor` con su casilla previa, y `lugares_en_el_mirador`
  (queda `hay_lugar_en_el_mirador`, que solo pregunta).

**Desvíos del diseño.**

- Al venir a matar, el blanco es el objetivo mismo y no el guardia más
  cercano: se carga al que se vino a buscar.
- El blanco no se guarda: se recalcula por distancia al objetivo, que no
  depende de quién está más cerca en ese pulso. No hace falta memoria.
- No se valora el lugar con la previsión de vigilancia. Bastó con exigir
  casillas ocultas y a salvo; queda para cuando haga falta.
- El mirador y el acecho también pasan por el reparto.
- La primera versión reservaba toda casilla de un conjunto de más de una.
  Dos exploradores que iban a la misma frontera se trababan entre ellos:
  2 bloqueos en las calles, 1 en el rescate, y la prueba
  `escenarios_simples_conectados` volvía a fallar. La reserva quedó solo
  para los lugares donde quedarse.

**Resultados**, contra el paso 1:

- **Reproducción** (5 semillas): puesto de acecho que cambia, 0 (en el 091
  era el síntoma que se ataba con memorias); intercambios, 0; expuestos
  solos, de 15 a 12; los demás, iguales. Sin bloqueos.
- **Banco:** dentro de la tolerancia, sin bloqueos. Éxitos 46 (48 en el
  paso 1, 46 en la base): descampado vuelve de 13 a 11; las calles y la
  aduana conservan lo ganado.
- **Rendimiento,** uno tras otro contra el paso 1: la suma de las medias
  sube un 1 %, dentro del ruido. Los pulsos de más de 16 ms van de 48 a 53,
  de las mismas causas.
- **Pruebas:** quedan solo las tres fallas de antes del 092 en el núcleo y
  la de la app.

## Paso 3: la búsqueda en equipos (2026-12-21)

**Qué se hizo.**

- **La búsqueda la arma el plan** (`Encuentro::busqueda`, una vez por
  pulso en `Mapas`). Buscan los exploradores y los combatientes sin nadie a
  la vista.
  - **Equipos.** En silencio, tantos equipos de dos o más como se pueda (con
    tres, uno; con cuatro, dos); yendo abiertamente, uno. Cada equipo junta a
    los más cercanos entre sí.
  - **Zonas.** Una zona es un espacio sin descubrir al que lleva la
    frontera, con sus casillas libres. Cada equipo sigue con la zona adonde
    iba alguno de los suyos, si todavía llega, o toma la más cercana que
    nadie tiene. No hay memoria propia: el destino del pulso anterior es el
    compromiso del paso B.
  - **Entradas.** El equipo recibe todas las entradas de la zona, preferidas
    por lo que tarda en llegar el más cercano de los suyos: todos van a la
    misma y, si está tomada, a la siguiente.
- **El reparto solo reparte** (`encargo_explorar`): un `Ir` con esas
  casillas.
- **Quien espera no está bloqueado.** Un aliado que espera porque su
  destino está tapado por ahora (encargo `EnEspera`) no cuenta como «sin
  ruta». Antes, cualquier espera contaba, y un equipo que espera junto
  bloqueaba el plan en un pulso. Si la espera se alarga, el pulso igual la
  cuenta como sin progreso.
- **Se borró:** `CERCA_DEL_LIDER`, el líder implícito y la excepción por
  tipo de plan.
- **Detector 7:** ahora cuenta, también en sigilo, a quien busca sin un
  compañero a 8 casillas o menos.

**Desvíos y tropiezos.**

- Una primera versión mandaba al equipo por una sola entrada. El grupo ya no
  se partía, pero cubría menos terreno: en las calles ordenadas tardaba 109
  pulsos en llegar al objetivo, contra 66. Se cambió a todas las entradas,
  preferidas por cercanía al equipo.
- Medir la cercanía solo desde el primero del equipo fallaba cuando quedaba
  encerrado entre sus compañeros: el equipo se quedaba sin zona y el plan se
  bloqueaba (2 semillas del palacio ordenado).
- Faltaba descartar las casillas con alguien encima, y conservar la zona
  anterior solo si todavía se llega a ella: daba 4 bloqueos en las calles.
- No se agregaron las casillas junto a los compañeros (punto 3 del
  diseño): con un solo orden de entradas para todo el equipo no hizo falta.

**Resultados**, contra el paso 2:

- **Reproducción** (5 semillas): grupo partido buscando, de 10 a 2 (con el
  detector nuevo, que también cuenta en sigilo); expuestos solos, de 12 a
  11. Sin bloqueos. Los puestos que cambian (5) son un grupo que sigue a
  Kazir mientras se aparta de su puesto: el lugar sigue al blanco.
- **Banco:** los éxitos suben de 46 a 56 (calles ordenadas 10 a 16, aduana
  1 a 3, palacio ordenado 1 a 3). Sin bloqueos nuevos. **Queda fuera de la
  tolerancia:**
  - El palacio del barrio viejo (rescate en silencio, tres) baja de 12 a
    8 éxitos y tarda más (122 a 145 pulsos), con más esperas. Es el riesgo
    anunciado: con tres hay un solo equipo, que encuentra menos huecos para
    pasar oculto que tres por separado.
  - En las calles ordenadas se tarda más en llegar (66 a 86 pulsos), pero
    hay muchos más éxitos.
  - En la aduana, más pulsos sin progreso.

  La referencia no se regrabó: hace falta el visto bueno del usuario.
- **Rendimiento:** +10 % en la suma de las medias, medido en los dos
  órdenes. Casi todo es que las partidas se juegan distinto (en la costa
  la partida dura el doble). El cómputo no aumenta: en el palacio ordenado
  se arman los mismos 313 mapas de rutas, que ahora se piden primero dentro
  de la búsqueda, y el reparto entero sube un 2 %.
- **Pruebas:** las mismas fallas de antes del 092.

## Paso 4: perseguir mientras se gana terreno (2026-12-21)

**Qué se hizo.**

- **Un solo criterio para proponer y para terminar:** si el que huye se
  aleja (`la_fuga_se_aleja`). Se mira la distancia más corta entre los
  perseguidores y los rivales a la vista, desde donde estaban al empezar el
  pulso anterior hasta ahora.
  - Se propone perseguir si no creció. Al quebrarse un rival todavía
    están pegados, así que se propone.
  - Termina (`Agotado`) cuando crece y nadie está en contacto.
  - Por eso no se vuelve a proponer mientras el que huye se siga alejando.
    A quien va más lento (carga a un caído) se lo sigue persiguiendo sin
    cortes.
- **Sin combustible fijo:** `COMBUSTIBLE_PERSECUCION`, como la escolta,
  dura lo que tarde.
- **`Direccion::previas`:** dónde estaba cada ficha al empezar el pulso
  anterior. Es lo que se vio moverse, no una memoria que ate un síntoma.
- **Detector 8** (reproducción): una persecución que empieza a menos de 3
  pulsos de agotarse otra del mismo bando.

**Desvío.** No se usa la llegada estimada «dentro del alcance de la carga»
del diseño: con un rival tan rápido como el perseguidor, la llegada estimada
contra un blanco quieto siempre entra, y la persecución se reiniciaba igual.
Basta con mirar si se gana terreno.

**Resultados**, contra el paso 3:

- **Reproducción:** persecuciones que se reinician, de 49 a 3 (10
  semillas). Los demás detectores, iguales (5 semillas).
- **Banco:** dentro de la tolerancia. Éxitos de 56 a 58; sin bloqueos
  nuevos.
- **Rendimiento:** +3 % en la suma de las medias, uno tras otro con la
  base.
- **Pruebas:** las mismas fallas de antes del 092.

## Anotado para después (no entra en este plan)

- **«Esperar» y la retirada en bloque.**
  - Hoy, ante la inactividad, cualquier respuesta le saca al grupo la orden
    de resistir y el plan vuelve a su criterio (`planes/oportunidades.rs:116`,
    una regla del 2026-12-09). Con superioridad, el plan carga a los pocos
    pulsos.
  - El usuario no quiere cambiarlo ahora.
  - Idea suya: cuando los dos bandos esperan, ofrecer retirarse despacio, en
    bloque, por un camino donde el grupo quede bien defendido.
- **Mandar a uno a colarse** (propuesta del usuario, 2026-12-21; plan
  propio después del 092, con documento antes del código).
  - Cuándo: el grupo en sigilo llega a un lugar donde no lo ven, pero si
    avanza corre riesgo de que lo descubran.
  - El plan le ofrece al jugador tres opciones:
    - ir todos juntos;
    - mandar a uno a colarse mientras los demás esperan escondidos, listos
      para ir corriendo a ayudarlo si lo descubren;
    - retirarse.
  - Por qué: tres que se infiltran juntos encuentran menos huecos, pero
    separarse por decisión de la IA deja a cada uno indefenso. Que lo
    decida el jugador evita ese riesgo.
  - El paso 3 se aceptó así (un equipo junto; con cuatro en silencio, dos
    de dos para buscar más rápido). La baja del palacio del barrio viejo
    son partidas que llegan al tope de 200 pulsos esperando, no capturas.
    Referencia del banco regrabada con el visto bueno del usuario.
- **Rendimiento de fondo, en un plan aparte:**
  - los mapas de rutas se rehacen todos los pulsos, porque su clave incluye
    la posición de todas las fichas (`espacio.rs:15`);
  - la percepción se lleva un 25–30 % del pulso en los escenarios grandes;
  - el evaluador se arma de 2 a 4 veces por pulso.

  La base del paso 0 (ver «Medición») ya dice qué pesa en los picos.
- **No es un error:** al rescatar a Tamin aparecen solo los bandidos que
  están en el campamento en ese momento (`mundo.ubicacion_actor`, ver
  `generacion/mision.rs`), entre 2 y 4.

## Pasos

0. [x] Cierre del 091 y punto de partida. (2026-12-20)
   - Prueba jugable hecha, sin errores graves.
   - Referencia del banco regrabada con el estado del 091, con el visto
     bueno del usuario. Los éxitos coinciden con la tabla de «Éxitos».
   - 091 movido a `completados/`.
   - Base de rendimiento en «Medición». Los pulsos lentos ya los lista
     `PICOS`.
1. [x] A: la capa de peligro inmediato y las rutas con costo; borrar los
   vetos. (2026-12-20, ver «Paso 1».)
2. [x] B: el compromiso del reparto para los `Ir`; el lugar para arrimarse
   atado al blanco y repartido por el reparto; borrar las memorias del
   sigilo. (2026-12-21, ver «Paso 2».)
3. [x] C: los equipos y las zonas de búsqueda del plan; borrar la correa.
   (2026-12-21, ver «Paso 3»; aceptado por el usuario, banco regrabado.)
4. [x] D: perseguir mientras se gana terreno. (2026-12-21, ver «Paso 4».)
5. [x] Cierre: banco, rendimiento, documentos (diseño sección 19, contrato
   4.11) y prueba jugable del usuario. (2026-12-21, ver «Resultado».)

Cada paso lleva su commit, su banco y su medición de rendimiento, comparados
con la base del paso 0. B va antes que C porque C usa su compromiso.

## Verificación

- Por cada cambio, en el código: el criterio entra en la decisión y no queda
  ningún veto ni memoria posterior. Lo que se borra está listado en cada
  cambio, así que un revisor puede comprobarlo leyendo el diff.
- Banco: sin trabas ni bloqueos nuevos y éxitos parecidos a los del 091 por
  escenario. Se mira también si se recupera algo de lo de la 6.7.
- Reproducción: los detectores del 091 no suben (expuestos solos, carga
  sola, lugar que cambia, intercambios, grupo partido).
- Rendimiento: como dice «Medición».
- Prueba jugable: rescate de Tamin en el campamento y en el palacio, y
  atacar a Kazir desde la emboscada.

## Riesgos

- **Los resultados pueden bajar.** Si un cambio da resultados claramente
  peores, se rediseña ese cambio (se anota qué falló y por qué), no se
  agrega un parche. Si no hay un diseño mejor a mano, se para y se consulta.
- **A puede costar tiempo** si las rutas con costo se buscan muchas veces
  por pulso. Se mide en el paso 1, antes de seguir.
- **C es el más grande y el más incierto** (ver su riesgo). Si crece, se
  parte en dos: primero los equipos, después las zonas.

## Resultado de la implementación

- **Fecha de finalización:** 2026-12-21.
- **Resultado:** los cuatro cambios están hechos y se borraron los vetos y las
  memorias que reemplazan.
- **Banco** (20 semillas por escenario): 58 éxitos sobre 160 partidas, contra 46
  en la base. Capturas, 19. Bloqueos, 2, los mismos de la referencia.
- **Rendimiento,** con la base y la versión final alternadas, dos corridas de
  cada una:
  - la suma de las medias sube un 7 %, dentro de la tolerancia. Más de un tercio
    es la costa, donde la partida dura el doble;
  - por escenario, varios suben más de un 10 %. Los que más, después de la
    costa: la ribera (de 3,0 a 4,0 ms) y las calles ordenadas sin agua (de 5,3 a
    6,3). Cambia el largo de las partidas, así que no son la misma partida;
  - **el máximo no cumple los 25 ms, y la base tampoco:** entre 28 y 32 ms la
    base, entre 29 y 43 la final. Queda para el plan de rendimiento de fondo.
- **Pruebas:** en el núcleo, 3 fallas y en la app, 1: las de antes. En la
  terminal fallan 39 y son las mismas en la base. Los pasos anteriores no las
  mencionaban. No se investigaron.
- **Prueba jugable del usuario** (2026-12-21): mostró que el grupo se separa al
  cargar, que llegan de a uno, que puede quedar trabado en la salida y que «Por
  el objetivo» no pelea como grupo.
- **Trabajo posterior:**
  [PLAN-2026-093](../pendientes/2026-12-21-93-combate-carga-formacion-y-evacuacion.md)
  para lo que mostró la prueba jugable. Siguen anotados aparte el rendimiento de
  fondo, mandar a uno a colarse y la retirada en bloque.
