# Armas a distancia

| Campo | Valor |
|---|---|
| Estado | Aprobado (2026-12-29), con las respuestas del §11; sin código |
| Diseño técnico | [Contrato 23](../tecnica/acciones/23-armas-a-distancia.md), para revisar |
| Rama | `feature/acrobatics-n-equipment` |
| Parte de | [Equipamiento de combate](./equipamiento-de-combate.md), que las dejó afuera (§10) |
| Relacionados | [Carga y formación](./combate-carga-y-formacion.md), [comportamientos, peligro y temple](./combate-comportamientos-peligro-y-temple.md), [preparación antes del combate](./preparacion-antes-del-combate.md), [caminos de infiltración](./caminos-de-infiltracion.md) (la aspillera), [equipo sobre el retrato](./equipo-sobre-el-retrato.md) |

Lo marcado *(agregado mío)* no lo pidió el usuario: es lo que hace falta para
poder hacerlo, o una consecuencia que conviene mirar. Los números son todos
propuestas para arrancar (pregunta 9). El usuario los aceptó para empezar, y
se ajustan jugando (§11).

## 1. Qué se busca

Que se pueda pelear de lejos, con jabalinas, arco corto y arco largo, y los
ladrones con cuchillos arrojadizos. Va en tres etapas, en el orden que pidió el
usuario:

1. **Tirar.** El arma, la munición y la regla del tiro (§4).
2. **La IA que tira.** Que quien lleva un arma a distancia sepa pelear con ella
   (§5).
3. **La IA frente a quien tira.** Que los dos bandos entiendan un campo con
   gente que tira, y que el cálculo del peligro lo cuente (§6).

Cada etapa se prueba antes de empezar la siguiente *(agregado mío)*.

## 2. Lo que dijo el usuario

### 2.1. Las armas y el equipo (2026-12-29)

- «jabalinas, arco corto, arco largo, y hagamos cuchillos arrojadizos para los
  ladrones.»
- «Básicamente tenemos que crear la capacidad para atacar con proyectiles. El
  armamento, la munición, que lo puedan tener equipado los personajes.»
- «en el equipamiento vamos a agregar una categoría de arma a distancia.
  Entonces va a tener arma principal, secundaria y una distancia.»

### 2.2. Las tres etapas

> «lo primero va a ser que simplemente puedan atacar de esa forma. Lo segundo
> va a ser la inteligencia artificial que sepa combatir con eso. Y lo tercero
> va a ser la inteligencia artificial que sepa entender el campo de batalla
> cuando ahora van a ver personas armadas con armas a distancia. Cuando se está
> calculando el peligro, hay que tener en cuenta eso.»

### 2.3. Aguantársela

> «Muchas veces cuando se está combatiendo, hay momentos en que, por más que se
> esté en rango de arqueros, hay que aguantársela y combatir igual y
> arriesgarse a que le peguen un flechazo. Esto debido a que en muchos
> conflictos, en muchos combates, sucede que los guerreros con armas cuerpo a
> cuerpo son apoyados por guerreros con armas a distancia. Y aunque al guerrero
> cuerpo a cuerpo no le guste, tiene que continuar combatiendo de esa forma
> porque no tiene manera de detener al arquero hasta que se le pueda acercar. Y
> huir muchas veces no es una buena idea, porque si le das la espalda a un
> arquero te puede seguir tirando. Así que huir no soluciona nada.»

Y armar la IA para que entienda esto «va a requerir una forma distinta de
pensar el conflicto».

### 2.4. El miedo a herir a un compañero

> «muchas veces los arqueros evitan disparar contra enemigos que están al lado
> de un compañero porque podrían herir al compañero por accidente. Así que
> tampoco es la situación que un arquero puede pararse detrás de un compañero y
> disparar flechazos impunemente. No, en muchas situaciones no es buena idea
> disparar, y la gran mayoría de los arqueros van a evitar hacer eso por miedo
> a herir a un compañero.»

### 2.5. Lo que ya estaba dicho

- **Tirar por una aspillera** (mejoras futuras, 2026-12-27). La aspillera es
  «un nuevo tipo de ventana [...] que le permite a alguien disparar flechas a
  través de él. Pero es demasiado angosto para que entre una persona»
  (caminos de infiltración, regla 22). Ya existe: se ve a través y no se pasa.
  Falta tirar.
- **El escudo grande** «protege más que el mediano contra las flechas, que
  todavía no existen» (equipamiento, §6).
- **El hostigador**: «El que se adelanta al ejército lleva poca carga y
  jabalinas» (preparación, §12.1).
- **La clase del monte** caza, «tiene arco y flechas, no usa casco ni
  armadura» (preparación, §11.1). Sigue sin decidir.
- **El bono por compañeros al lado** vale «contra cualquier ataque» (carga y
  formación, §2). Vale también contra los tiros.
- **Cuándo**: después de la preparación antes del combate, porque «suma muchas
  variables al combate» (mejoras futuras). La preparación ya está hecha.

## 3. Lo que hay hoy

Todo el código que decide algo sobre el ataque, el alcance, el equipo, la
vista, el peligro y los planes, en el orden del pulso y para los dos bandos. La
columna de la derecha dice qué le pasa a cada pieza y en qué etapa. Las rutas
del núcleo son relativas a `crates/desert-tiger-core/src/encuentros/`.

### 3.1. Antes del combate

| Pieza | Dónde | Qué hace hoy | Con las armas a distancia |
|---|---|---|---|
| Nombres del equipo | `content/base/equipamiento.ron` | La clave y el nombre de cada pieza. | **Cambia (1).** Suma las cuatro armas, con el nombre de su munición. |
| Clases | `content/base/clases.ron` | El equipo por defecto y el opcional de cada clase. | **Cambia (1).** El lugar nuevo~~; el hostigador con jabalinas y el ladrón con cuchillos (§4.8)~~. Qué clases llevan armas a distancia lo decide el usuario después (§4.8). |
| Carga de las clases | app, `clases.rs` (`ClaseDto`, `EquipamientoDto`, `de_textos`) | Lee los dos archivos; si algo está mal, el juego no arranca y dice qué. | **Cambia (1).** Lee el lugar nuevo, con sus seguridades: ahí va solo un arma a distancia, y un arma a distancia no va en otro lugar. |
| El equipo de la ficha | `equipo.rs` (`Arma`, `Equipo`, `PiezaEquipo`, `ClasesPersonaje::nuevas`) | Lo que lleva cada uno; se arma al empezar el encuentro y se olvida al terminar. | **Cambia (1).** El lugar nuevo y la munición que queda. |
| Participantes sin nombre | `generacion/participantes.rs`; `clases.ron`, `participantes` | El guardia es guardia de ciudad; el soldado, guerrero pesado. | **Queda**~~, salvo que haya arqueros entre ellos (pregunta 1)~~. Quién lleva qué lo decide el usuario (§4.8). |
| La reunión antes del combate | `preparacion/aplicar.rs` (`equipo_elegido`), `preparacion/opciones.rs` | Armadura, armas livianas o grandes, mazas o hachas. | **Queda** (pregunta 6). ~~Las armas livianas o grandes no tocan el arma a distancia *(agregado mío)*.~~ Cambia una sola cosa: el arco largo es un arma grande, como la lanza, y con armas livianas se deja (§4.1). |
| El retrato vestido | app, `retrato_vestido.rs` (`EquipoPuesto`, `vestir`, `al_hablar`), `adornos.rs` (`DIBUJOS_EQUIPO`) | La armadura, el casco, el escudo y el arma en la mano, sobre el busto. | **Cambia (1)**~~, según la pregunta 7~~: §4.10. |

### 3.2. El pulso, en orden

| Pieza | Dónde | Qué hace hoy | Con las armas a distancia |
|---|---|---|---|
| La carrera de una carga | `direccion/carrera.rs` (`avanzar_carrera`, `en_carrera`) | Mientras corren, nadie les pega a los que participan, ni ellos pegan. | **Cambia (1)**~~ si a quien corre se le puede tirar (pregunta 3)~~: a quien corre se le puede tirar, y el que corre no tira (§4.4). |
| Los planes | `direccion/planes/*` (`decidir_*`, `cambio_*`, `oportunidad_*`), `planes/cambios.rs` | Cada plan decide qué busca el bando y cuándo pasa a otro. | **Queda** en las etapas 1 y 2. **Cambia (3)** lo que mira Resistir: hoy espera hasta que nadie venga, y a tiro esperar cuesta (§6.3). |
| La inactividad | `direccion/combate.rs` (`inactividad`), `planes/abiertos.rs` (`medir_quietud`) | Si el grupo no se acerca ni ve venir a nadie, se le pregunta al jugador si cargar. | **Queda.** Tirarse de lejos sin que nadie se acerque sigue contando como inactividad *(agregado mío)*. |
| El repertorio | `maniobras/mod.rs` (`REPERTORIO`, `elegir_maniobra`) | Por el jefe, perseguir, pelear, juntos y cargar: se elige la más urgente que conviene. | **Queda.** Para empezar no hace falta una maniobra nueva: esperar en línea ya deja tirar *(agregado mío)*. |
| Juntos | `maniobras/juntos.rs` (`conviene_juntos`, `recibir_en_formacion`, `contracarga_conviene`, `seguir_juntos`), `postura/formacion.rs` (`formar`, `formacion`) | Una línea frente al rival, con otra fila detrás para quien no entra; el jefe va a la casilla más segura. | **Cambia (2):** dónde se para el que tira. **Cambia (3):** esperar en línea a tiro cuesta. |
| Cargar | `maniobras/cargar.rs` (`conviene_cargar`, `cuentas_de_carga`, `ARROJO`, `aperturas`, `blancos_del_arrime`) | Carga si la carga simulada rinde y esperar en un paso no rinde más. | **Cambia (2):** quién se queda tirando. **Cambia (3):** esperar a tiro cuesta, y llegar al que tira vale (§6.4). |
| Pelear | `maniobras/pelear.rs` (`conviene_pelear`, `golpe_de_pelea`) | El trabado le pega al rival que más rinde; el libre va a su puesto de ataque. | **Queda** para el cuerpo a cuerpo. **Cambia (2):** el libre que puede tirar no se mete en la pelea si rinde más tirando. |
| Perseguir, por el jefe, escoltar | `maniobras/perseguir.rs`, `por_el_jefe.rs`, `escoltar.rs` | Sus maniobras. | **Queda.** Al que huye se le tira como a cualquiera. |
| El intercambio | `direccion/postura.rs` (`Evaluador::intercambio`, `amenaza_mas_cercana`, `pasos_en_guardia`), `postura/simulacion.rs` (`recibir_carga`) | Cuánto rinde una disposición: los golpes que se reciben contra los que se devuelven cuando el rival llega. Lo de antes del choque no cuenta. | **Cambia (2 y 3):** suman los tiros que se dan y se reciben mientras tanto (§6.1). |
| El mapa de peligro | `peligro.rs` (`MapaPeligro`: `alcance_rival`, `ataque`, `llegada_rival`, `apertura`, `alcanzan_pronto`) | Cuándo puede llegar cada rival a pegar en cada casilla. | **Queda** para el cuerpo a cuerpo. **Se suma (3)** una lectura aparte: dónde se está a tiro y de quién (§6.2). |
| El peligro en el camino | `direccion/reparto.rs` (`PeligroInmediato`, `exceso`, `costo_de_exponerse`, `acepta_exponerse`) | Quien no busca pelea no se para donde lo alcanzan más rivales de los que reparte con sus compañeros. | **Queda** para el cuerpo a cuerpo; los tiros no entran en esa cuenta (§8). **Cambia (3):** los caminos prefieren ir cubiertos. |
| Los encargos | `direccion/reparto.rs` (`Encargo`: `Accion`, `Ir`, `Pasos`, `Tactico` con `a_mano`, `Paso`) | Lo que la maniobra le pide a cada uno; quien tiene un rival a mano le pega. | **Cambia (1):** quien queda en su lugar sin nadie a mano puede tirar (§4.9). |
| El golpe a mano | `direccion/comportamientos.rs` (`atacar_al_alcance`), `direccion/golpe.rs` (`como_golpear`, `alcanza`, `elegir`) | A quién le llega el arma y cómo conviene pegarle: a la persona o al escudo. | **Queda** para el cuerpo a cuerpo. **Se suma (1)** aparte la pregunta de a quién le llega un tiro; cómo tirarle se elige con la misma cuenta. |
| La lectura del rival | `direccion/lectura.rs` | Qué cree el grupo que hace cada rival, por lo que ve. | **Queda.** Quién tira se ve en su equipo; cuánta munición le queda, la IA lo puede mirar en su estado. |
| Validar | `reglas/mod.rs` (`validar_intentos`) | Lo que no se puede hacer se vuelve esperar: pegarle a quien no ubicó, un paso imposible. | **Cambia (1):** también un tiro sin línea, fuera de alcance o sin munición. |
| Los golpes del pulso | `reglas/golpear.rs` (`fase_golpes`, `encaro`, `salvar`, `resolver_golpes`) | Junta ataques y reacciones y los resuelve a la vez, desde cómo estaba todo al empezar el pulso: el escudo, el acierto justo que empuja, el acorralado que se hiere. | **Cambia (1):** el tiro, el compañero pegado al blanco y la munición. Las reacciones siguen siendo solo cuerpo a cuerpo. |
| La cuenta del golpe | `equipo.rs` (`proteccion`, `heridas`, `bono_escudo`, `dano_escudo`, `salvaciones`, `escudo_en_juego`, `umbral_acierto`, `umbral_herida`) | La única cuenta del golpe; la usan la resolución y la IA. | **Cambia (1):** las armas nuevas en las tablas, el escudo grande, el chico y la cobertura. Sigue siendo una sola cuenta. |
| El bono por compañeros | `mod.rs` (`bono_por_companeros`) | +1 por compañero al lado, hasta +2. | **Queda.** Vale también contra los tiros. |
| El alcance del golpe | `espacio.rs` (`llega`, `alcance_golpe`), `mundo/terreno.rs` (`contacto`, `deja_pasar_golpe`) | Hasta dónde llega un arma de mano: en contacto, y la lanza a dos. | **Queda.** El tiro tiene su alcance aparte (§4.4). |
| La línea de vista | `vigilancia.rs` (`linea_libre`, `linea_libre_3d`, `opaca`) | Qué tapa la vista: muros, sólidos, puertas cerradas y muebles altos, también entre alturas. | **Queda.** El tiro usa la misma línea. |
| Ubicar | `ubicacion.rs` (`ubicado`) | Nadie le pega a quien no ubicó, y nadie se defiende de quien no ubicó. | **Queda.** Vale igual para los tiros. |
| Los adornos | `adornos.rs` (`Porte`, `Aspillera`) | El mueble tapa el paso y no la vista; el alto tapa las dos. | **Queda.** La cobertura los lee (§4.7). |
| El movimiento | `reglas/mover.rs`, `reglas/desplazarse.rs` | Mueve a cada uno según su intento. | **Queda.** Tirar ocupa el pulso, como pegar: quien tira no camina. |
| La percepción | `vigilancia.rs` (`actos`), `ubicacion.rs` (`actualizar_ubicacion`) | Un golpe entre bandos es un acto que se ve en la casilla del que pega y en la del que recibe. | **Queda.** El tiro se ve en las dos puntas. |
| El temple | `direccion/temple.rs` | Una herida o un compañero caído hacen chequear. | **Queda.** Una herida de flecha es una herida. |

### 3.3. Lo que se ve

| Pieza | Dónde | Qué hace hoy | Con las armas a distancia |
|---|---|---|---|
| Las fichas | app, `sesion/ataque.rs` (`FichaEncuentro`: `corta`, `lanza`, `escudo`); terminal, `encuentro.rs` (`pieza_al_lado`, `arma_lista`) | La lanza y el escudo al lado de la letra, según la guardia. | **Cambia (1):** el arma a distancia al tirar (§4.10). |
| Los efectos y las frases | app, `sesion/encuadre.rs`, `sesion/ataque.rs` | Cada golpe con su marca y su frase debajo de la acción. | **Cambia (1):** el vuelo del tiro y sus frases. |
| Lo que se anota | `traza.rs` (`Traza::Golpe`), `mod.rs` (`Suceso::Golpe`); app, `sesion/registro_combate.rs` | El registro de cada golpe: dado, margen, compañeros, protección. | **Cambia (1):** el tiro, con su distancia y si fue a parar a un compañero. |
| Los combates de prueba | `generacion/de_prueba.rs`; terminal, `--combates` | Diez combates armados de antemano. | **Cambia:** combates con gente que tira (§7). |

## 4. Etapa 1: tirar

### 4.1. La categoría nueva

- **Arma principal, secundaria y a distancia** (regla del usuario). Como en
  los otros lugares, una como mucho. *(Agregado mío: ahí va solo un arma a
  distancia, y un arma a distancia no va en otro lugar.)*
- **Cada arma trae su munición.** Los arcos, sus flechas; las jabalinas y los
  cuchillos son su propia munición. La cantidad es una regla del código, como
  los números de las tablas (equipamiento, §9.2). En `equipamiento.ron` va el
  nombre de cada arma y el de su munición, para las frases *(agregado mío)*.
- **En cada pulso se elige con qué atacar**, sin costo, como hoy con las dos
  armas de mano: tirar o pegar.
- **Cada combate empieza con la munición entera.** No es una regla nueva: el
  equipo se arma de nuevo en cada encuentro, igual que el escudo empieza sano.
- **El arco se usa con las dos manos** (regla del usuario). Quien tira con
  arco puede llevar escudo, pero no usarlo al mismo tiempo: el pulso en que
  tira con arco, el escudo no lo defiende (§4.3). *(Agregado mío: por lo
  mismo, ese pulso tampoco reacciona con un arma de mano, porque tiene las
  manos en el arco.)* Las jabalinas y los cuchillos se tiran con una mano.
- **El arco largo es grande, como la lanza** (regla del usuario): no se
  cuelga del cinturón. *(Agregado mío, como consecuencia: entra en las armas
  grandes de la preparación, §22.2, y con armas livianas se deja.)*

### 4.2. Las cuatro armas

*(Agregado mío: los números de la tabla.)*

| | Cuchillos arrojadizos | Jabalinas | Arco corto | Arco largo |
|---|---|---|---|---|
| Llega hasta | 4 casillas | 8 casillas | 16 casillas | 24 casillas |
| Munición | 3 cuchillos | 3 jabalinas | 12 flechas | 12 flechas |
| Heridas por tiro | 1 | 2 | 1 | 1 |
| Contra la armadura | como la espada | como la lanza | lo frena el gambesón | atraviesa casi todo |
| Al escudo | no | sí, como la lanza | no | no |
| Se usa con | una mano | una mano | dos manos~~ (pregunta 2)~~ | dos manos~~ (pregunta 2)~~, y es grande |

- **Los cuchillos** son del ladrón: de cerca, pocos, y la malla los frena como
  a la espada.
- **Las jabalinas** son lanzas que se tiran: dos heridas, como la lanza, pero
  pocas.
- **El arco corto** tira lejos y muchas veces, pero contra una buena armadura
  sirve poco.
- **El arco largo** tira más lejos y atraviesa mejor.
- **Alejarse no saca del alcance de un arco.** El descampado tiene 31 casillas
  de largo: el arco largo lo cruza casi entero, y el corto, más de la mitad.
  Para salir de su alcance hay que meterse donde no te vea. Coincide con lo de
  que huir no soluciona nada.

### 4.3. Cómo se resuelve un tiro

Con la misma tirada y la misma cuenta que un golpe (equipamiento, §2). Se
acierta con 10 y se hiere con 5 más; el 20 llega siempre y el 1 nunca. Lo de
ser fuerte, ágil o estar herido, los compañeros al lado, el desprevenido, el
desarmado y el incapacitado cuenta igual que hoy. Lo distinto:

1. **Un tiro solo cuenta si hiere** *(agregado mío)*. Si acierta y no hiere,
   no empuja ni frena: la flecha pega en el escudo o en la armadura, y nada
   más. Empujar es cosa del cuerpo a cuerpo.
2. **La armadura** protege según el arma (tabla de abajo).
3. **El escudo mediano** suma +3, como hoy. **El grande, +6** contra los
   tiros: el doble *(agregado mío: el número; que proteja más es regla del
   usuario)*. Al escudo solo se le tira con jabalina.
4. **El escudo chico no salva de un tiro** *(agregado mío)*. Sirve para parar
   golpes de cerca. El casco salva como siempre.
5. **La distancia no cambia nada** *(agregado mío)*. Dentro del alcance, tirar
   de cerca o de lejos es igual. Si al jugar hace falta, se suma.
6. **El desprevenido** no recibe nada del equipo, como hoy. Así, un tiro de
   alguien a quien no ubicaste es muy peligroso, aunque lleves armadura.
7. **Con el arco en las manos no hay escudo** (regla del usuario). El pulso
   en que tira con arco, si alguien le pega o le tira, ni el escudo mediano o
   grande suma ni el chico salva.

Número para herir entre dos personas sin rasgos, sin escudo
*(agregado mío)*:

| Armadura | Cuchillos | Jabalina | Arco corto | Arco largo |
|---|---|---|---|---|
| Ninguna | 15 | 15 | 15 | 15 |
| Coraza | 15 | 17 | 17 | 15 |
| Malla | 20 | 15 | 17 | 15 |
| Gambesón y malla | 20 | 15 | 20 | 17 |
| Gambesón y escamas | 20 | 18 | 20 | 18 |

- Los cuchillos hieren como la espada, y la jabalina, como la lanza.
- Contra el arco corto, el gambesón es lo mejor: el acolchado frena las
  flechas. La coraza y la malla frenan una parte.
- El arco largo pasa la coraza y la malla; el gambesón le quita un poco.

Lo que da cada tiro contra cada clase con su equipo por defecto, solo, sin
rasgos y viéndolo venir *(agregado mío: sale de los números de arriba, con la
salvación del casco)*:

| Clase | Cuchillos | Jabalina | Arco corto | Arco largo |
|---|---|---|---|---|
| Persona, ladrón | 30 % | 30 % | 30 % | 30 % |
| Guardia de ciudad | 21 % | 14 % | 14 % | 21 % |
| Guerrero ligero | 10,5 % | 3,5 % | 3,5 % | 10,5 % |
| Caballero | 3,5 % | 10,5 % | 3,5 % | 3,5 % |
| Guerrero pesado | 3,5 % | 3,5 % | 3,5 % | 3,5 % |

Contra los bien equipados, las flechas casi no hacen nada, y eso es lo que
busca el equipo: que herir a un bien armado sea raro. Las jabalinas son lo que
más le hace a un caballero, y con dos heridas lo saca del combate.

### 4.4. A quién se le puede tirar

- **A un rival que ubicó y que pelea**, como hoy con los golpes: no se le tira
  a la gente que no pelea. Tiene que estar dentro del alcance del arma.
- **Con la línea libre.** Lo que tapa la vista tapa el tiro: muros, sólidos,
  puertas cerradas, árboles y muebles altos. Se puede tirar de una altura a
  otra, con la misma línea que usa la vista.
- **La gente no tapa el tiro** *(agregado mío)*. Se tira por encima, como la
  lanza pega por encima de alguien. Lo que cuida al compañero es el §4.5.
- **Quien tiene un rival pegado no tira** *(agregado mío)*: pelea con lo que
  tenga en la mano.
- **El tiro es a propósito, nunca una reacción** *(agregado mío)*: nadie tira
  «al paso». Si el que tira lleva un arma de mano, reacciona con ella, como
  hoy, salvo el pulso en que tira con arco (§4.1).
- **Tirar ocupa el pulso**, como pegar: ese pulso no camina.
- **En silencio no se tira**, igual que hoy no se pega.
- **A quien corre en una carga se le puede tirar** (pregunta 3). La carrera
  frena los golpes de mano, no los tiros. El que corre no tira; quien espera
  la carga sin correr, sí.

### 4.5. El compañero pegado al blanco

El miedo a herir a un compañero es regla del usuario (§2.4). Para que el
miedo tenga sentido, el riesgo tiene que existir *(agregado mío)*:

- **Si el blanco tiene pegado a un compañero del que tira y el tiro no lo
  acierta,** el tiro puede herir al compañero. Se tira otra vez, y lo hiere con
  15 o más, como a alguien que no lo vio venir. Si tiene pegados a varios, va a
  uno de ellos, al azar.
- **Un ejemplo:** con arco corto, a un guardia de ciudad que pelea con uno de
  los tuyos, el tiro hiere al guardia el 14 % de las veces y a tu compañero, el
  13,5 %. Tirar a la pelea de los tuyos es tan peligroso para ellos como para
  el rival.
- **Casi todos evitan ese tiro** (regla del usuario), y la IA lo evita desde la
  etapa 1 (§4.9). ~~Quién no lo evita: pregunta 5.~~ Por ahora no lo hace
  nadie; la excepción vendrá con los caracteres que quedaron pendientes
  (pregunta 5).

### 4.6. La munición

- **Cada tiro gasta una.** Sin munición, el arma a distancia ya no sirve, y se
  pelea con las de mano.
- **No se recoge durante el combate**, como no se recoge ni se cambia equipo
  (equipamiento, §10).
- **El jugador lo ve en palabras:** una frase cuando a alguien se le acaba
  («Sufan se quedó sin flechas») *(agregado mío)*.

### 4.7. Cubrirse: la aspillera y los muebles

Con la regla de la línea (§4.4), por la aspillera ya se puede tirar: es un
mueble, que no tapa la vista. Lo que falta es que proteja a quien está detrás
*(agregado mío)*:

- **Quien está pegado a un mueble que queda en la línea del tiro,** entre él y
  el que tira, está cubierto: cuenta como un escudo mediano (+3). Detrás de una
  aspillera, como uno grande (+6).
- **No se suma al escudo:** cuenta lo que más cubre.
- **Sirve para los dos lados:** desde la galería de tiro del fuerte se tira al
  zaguán casi sin riesgo, y detrás de una mesa o de una ventana se está más a
  salvo.
- ~~Si entra ahora o después: pregunta 4.~~ **Entra ahora** (pregunta 4): no
  es complicado, porque alcanza con mirar una casilla, la de la línea pegada
  al blanco.
- **Qué cubre** *(agregado mío)*: lo que tapa el paso y no la vista. Los
  muebles, las ventanas, las aspilleras y también las rocas.
- **La cobertura es del lugar, no del equipo** *(agregado mío)*: vale aunque
  el blanco esté desprevenido o tenga el arco en las manos.

### 4.8. Quién lleva qué

| Clase | Arma a distancia |
|---|---|
| ~~Hostigador~~ | ~~jabalinas, por defecto (regla del usuario)~~ |
| ~~Ladrón~~ | ~~cuchillos arrojadizos, por defecto *(agregado mío: por defecto y no opcional)*~~ |
| ~~Los arcos~~ | ~~pregunta 1~~ |

**Las clases por defecto las elige el usuario, después** (pregunta 1). Para
las pruebas, cada combate de prueba da las armas a distancia que necesita,
sin tocar las clases del contenido *(agregado mío: así lo que elija el
usuario no se mezcla con lo de las pruebas)*.

Las descripciones de `clases.ron` dicen lo nuevo, por ejemplo: «Pelea con
espada, escudo chico y coraza, y tira jabalinas.»

### 4.9. Lo mínimo de la IA, para poder probar

*(Agregado mío.)* Para que se tire, alguien tiene que decidir tirar. En la
etapa 1 alcanza con lo más simple:

- **Quien queda en su lugar** (en la línea, esperando para cargar, en guardia)
  y no tiene a nadie a mano, tira si tiene a quién.
- **Le tira a quien más le conviene,** con la misma cuenta con que hoy elige
  cómo pegar.
- **Nunca le tira al que tiene pegado a un compañero** (regla del usuario).

Lo demás, como adónde ir para tirar y cuándo dejar de hacerlo, es de la etapa
2. Hasta entonces el que tira se va a ver torpe: va a ir a meterse en la pelea
como cualquiera. Es lo esperado, y no se emparcha: lo resuelve la etapa 2.

### 4.10. Lo que se ve

- **El tiro** es un efecto en el tablero. Lo que se tira vuela del que tira al
  blanco, y en el blanco queda la marca de siempre: llegó o falló. Lleva su
  frase debajo, como los demás efectos («Sufan le tira una jabalina a Nadin»).
- **El que tira** muestra su arma al lado de la letra, del lado del blanco,
  como la lanza que apunta al rival.
- **El compañero herido** por un tiro de los suyos y **la munición que se
  acaba** tienen su frase.
- **El registro del combate** anota cada tiro con la distancia, el dado y si
  fue a parar a un compañero.
- **Los dibujos** (el arma al lado de la letra, lo que vuela) los propongo
  antes de tocarlos, como pasó con la lanza y los escudos.
- **El retrato~~:~~** ~~pregunta 7.~~ (preguntas 7 y 2): el arco corto con su
  carcaj y las jabalinas van detrás del busto, y quedan puestos al hablar,
  porque van colgados. Los cuchillos no se ven. El arco largo va en la mano,
  como la lanza, y al hablar no se ve; su carcaj va detrás del busto.
  *(Agregado mío: en la mano va una sola arma grande; si alguien llevara
  lanza y arco largo, la lanza.)*

## 5. Etapa 2: la IA que tira

Lo que tiene que saber hacer quien lleva un arma a distancia. Cómo lo decide
se arma al hacer la etapa, sobre lo que ya decide hoy, sin plantillas:

1. **Pararse donde pueda tirar y donde al rival le cueste llegar:** que vea
   al rival y tenga a los suyos en el medio. La formación ya arma otra fila
   detrás para quien no entra en la línea, y ese es el lugar natural del que
   tira. El lugar sale del mismo mapa de peligro que hoy decide dónde pararse.
2. **Tirarle al que más le conviene,** nunca al que tiene pegado a un
   compañero.
3. **Dejar de tirar a tiempo.** Cuando el rival llega, pelea con su arma de
   mano. Antes, si le conviene, se corre detrás de los suyos. Si ya no tiene a
   quién tirar sin miedo, porque todos pelean pegados a los suyos, le sirve más
   pelear que quedarse mirando *(agregado mío)*.
4. **La carga** *(agregado mío)*. El de las jabalinas las tira mientras se
   arriman y después carga con los demás. El del arco, mientras tenga a quién
   tirar, rinde más tirando que corriendo. Quién carga y quién se queda sale de
   la cuenta de la carga, no de una regla por arma.
5. **La munición:** no hay regla para guardarla; se tira cuando conviene. Si
   al jugar hace falta, se ve *(agregado mío)*.

Lo pendiente de la formación, que se mantenga durante toda la pelea y no solo
al esperar, pesa más con gente que tira: la línea es lo que los cubre.

## 6. Etapa 3: la IA frente a quien tira

### 6.1. La forma distinta de pensar: el tiempo cuesta

*(Agregado mío: es mi lectura de lo que pidió el usuario.)*

Hoy la IA piensa el combate como un choque. Lo que importa es cómo queda
parado cada uno cuando el rival llega, y lo que pasa antes no cuesta nada.
Esperar es gratis, y por eso un bando puede quedarse quieto hasta que el otro
venga.

Con gente que tira, **el tiempo pasa a costar**: cada pulso a tiro es una
flecha que puede llegar. Esperar deja de ser gratis, y el camino hasta el
rival también cuenta. Las cuentas que comparan esperar, cargar o irse tienen
que sumar lo que se recibe mientras dura cada cosa.

### 6.2. El peligro de los tiros, aparte

- **El mapa de peligro de hoy** dice cuándo puede llegar cada rival a pegar en
  cada casilla. Sigue igual.
- **Se suma otra lectura:** en qué casillas se está a tiro, y de cuántos. Una
  casilla está a tiro de un rival cuando está en su alcance, con la línea
  libre, y él no tiene motivo para no tirar: no está pegado a nadie, le queda
  munición, y la casilla no está pegada a uno de sus compañeros, porque ahí no
  tiraría por miedo.
- **Van separadas** porque contestan preguntas distintas: una sola parte
  contesta cada pregunta. Mezclarlas rompería lo de hoy, porque a tiro está
  casi todo el campo, y quien no busca pelea no encontraría dónde pararse
  (§8).

### 6.3. Aguantársela

Frente a gente que tira, quien pelea cuerpo a cuerpo puede hacer cuatro
cosas, y la IA las compara por lo que recibe mientras dura cada una:

- **Esperar a tiro:** recibe tiros cada pulso, sin fin. Hoy es gratis; deja de
  serlo.
- **Acercarse:** recibe tiros mientras llega, y después ya no, porque pelea
  pegado a los rivales (§6.5).
- **Cubrirse** *(agregado mío)*: ir adonde no lo vean, detrás de un muro o de
  una puerta. No es huir, porque sigue en el combate. Sirve si hay un lugar
  cerca y si desde ahí puede seguir con lo suyo.
- **Irse del combate:** recibe tiros mientras se va, y no detiene al que tira.
  Hoy la IA no se va por su cuenta: se va si su bando se quiebra, si ya no
  queda a quién enfrentar o si lo decide el jugador. Cuando exista la
  retirada voluntaria, que está pendiente, su cuenta tiene que sumar los
  tiros.

Aguantársela tiene que salir de esa comparación, no de una regla de «cargar
contra los arqueros». A veces va a convenir esperar (si los tiros no
lastiman, como contra el escudo grande) y a veces cubrirse. Vale para los dos
bandos: el que resiste en un lugar también deja de estar a salvo si le tiran.

### 6.4. Ir por el que tira

Como dijo el usuario, el guerrero «no tiene manera de detener al arquero hasta
que se le pueda acercar». Llegar al que tira vale: cada pulso que pelea
cuerpo a cuerpo es uno en que no tira. Cuando la carga elige alrededor de
quién arrimarse, el que tira pesa por lo que deja de hacer, no por ser
arquero.

### 6.5. Una consecuencia: pegarse a los suyos

*(Agregado mío.)* Las dos reglas del usuario juntas dan algo que no hay que
programar. Quien pelea con los compañeros del que tira queda a salvo de sus
flechas, porque él no le tira al que está pegado a los suyos. Lo más seguro,
entonces, es estar en la pelea. El blanco es el que espera afuera. Por eso
acercarse rinde y huir no. Hay que verlo en los combates de prueba: si no
aparece solo, a las cuentas les falta algo.

### 6.6. Giros

*(Agregado mío.)* El usuario pidió estar atento a lo que puede dar vuelta un
combate. Acá aparecen dos momentos así: cuando por fin se llega a los que
tiran, y cuando se quedan sin munición. Los dos se ven en el tablero y
cambian la pelea de golpe.

## 7. Cómo se prueba

- **Etapa 1.** Pruebas del tiro, solo las que importan: que no se tire sin
  línea ni fuera de alcance, que el tiro que falla pueda herir al compañero
  pegado, que la munición se acabe, que con un rival pegado no se tire, y la
  cobertura si entra. Además, un combate de prueba con gente que tira, para
  verlo.
- **Etapas 2 y 3.** Combates de prueba nuevos en `--combates`, con bandos del
  mismo número, iguales salvo las armas a distancia *(agregado mío: cuáles)*:
  - una línea con arqueros detrás contra una línea sin arqueros;
  - una línea contra arqueros solos;
  - hostigadores contra guardias;
  - el fuerte, con arqueros en la galería de tiro~~, si hay arqueros (pregunta
    1)~~, que los pone el combate de prueba.
- **Se juzgan las decisiones, no quién gana.** Que no tiren a la pelea de los
  suyos, que no se metan a pelear teniendo a quién tirar, que el bando sin
  arqueros no se quede esperando a tiro ni se vaya, y que busque llegar al que
  tira.
- **Que no se vuelva lento:** medir los milisegundos por pulso, porque la
  lectura de los tiros mira líneas desde cada uno que tira.

## 8. Riesgos

- **Que nadie pueda pararse en ningún lado.** Pasaría si los tiros entraran en
  la cuenta de hoy que evita pararse donde alcanzan varios rivales. Por eso van
  aparte (§6.2).
- **La lentitud.** Mirar líneas de cada uno que tira a cada casilla, en cada
  pulso, puede costar. Ayudan el límite del alcance y calcularlo una vez por
  bando y por pulso, como el peligro de hoy.
- **El que tira sin qué hacer.** Cuando todos pelean pegados, se queda mirando
  si nadie le dice otra cosa (§5, punto 3).
- **Arcos que no sirven.** Contra un caballero, el arco casi no hace nada
  (§4.3), y eso es parte de lo que busca el equipo. Si al jugar se ve que los
  arcos no sirven contra nadie, se revisan las tablas.

## 9. Lo que no entra

- Recoger munición o armas durante el combate (equipamiento, §10).
- Tirar en silencio: matar desde las sombras a un guardia que no se enteró, el
  rol del asesino (preparación, §11.3).
- Que la emboscada empiece con una andanada desde el escondite.
- Una ventaja por tirar desde arriba. Se puede tirar de una altura a otra,
  pero sin ventaja.
- El sonido del tiro: va con los sonidos del combate, después.

## 10. Para decidir

Respondidas el 2026-12-29: §11.

1. **¿Quién lleva arcos?** Ninguna clase de hoy los tiene. Puede ser una clase
   nueva, la clase del monte (que sigue sin decidir) o el opcional de alguna
   clase que ya existe. También falta decir si aparecen entre los defensores
   sin nombre, por ejemplo en los puestos de tiro del fuerte. *Recomiendo:*
   una clase nueva, **arquero**, con arco largo, espada, casco abierto y
   coraza, para los defensores del fuerte; y el arco corto, para la clase del
   monte cuando la decidas.
2. **¿El arco se usa con las dos manos?** La lanza y los escudos mediano y
   grande van siempre en la mano (preparación, §22.2), así que quien tira con
   arco no podría llevarlos. *Recomiendo:* que sí. Una clase con arco no lleva
   lanza ni escudo mediano o grande, y el juego avisa si alguna los junta. Las
   jabalinas y los cuchillos, con una mano, como hoy todas las armas.
3. **¿Se le puede tirar a quien corre en una carga?** Hoy, mientras corren,
   nadie les pega a los que participan. Si eso sigue así con los tiros, cargar
   contra los arqueros sería gratis, y no habría que aguantársela.
   *Recomiendo:* que sí. La carrera frena los golpes de mano, no los tiros. Los
   que corren no tiran.
4. **¿Entra ya la cobertura (§4.7)?** Sin ella, por la aspillera se tira y no
   se pasa, pero no protege más que estar en la calle. *Recomiendo:* que entre
   ahora, con una sola regla para todos los muebles y más protección para la
   aspillera.
5. **¿Quién se arriesga a tirar igual?** Dijiste que «la gran mayoría» evita
   tirarle al que está pegado a un compañero. *Recomiendo:* que por ahora no
   tire nadie, y que la excepción venga con los caracteres que quedaron
   pendientes (el impetuoso, el leal, el orgulloso).
6. **¿La reunión antes del combate ofrece llevar o no las armas a
   distancia?** *Recomiendo:* que no, por ahora. Las lleva quien las tiene en
   su clase. Si después hace falta, se suma como otra categoría del equipo.
7. **¿Cómo se ven en el retrato?** Dijiste que las flechas van detrás del
   personaje (preparación, §3). *Recomiendo:* el carcaj y el arco detrás del
   busto, y las jabalinas también. Los cuchillos no se ven: van en el
   cinturón, como las armas que no se dibujan. Al hablar quedan puestos, porque
   van colgados y no en la mano.
8. **¿Darle la espalda al que tira cuesta algo más?** Dijiste «si le das la
   espalda a un arquero te puede seguir tirando». En el combate nadie tiene
   frente ni espalda: no se sabe hacia dónde mira cada uno. Se podría hacer,
   por ejemplo, que a quien se aleja del que tira no le sirva el escudo.
   *Recomiendo:* que no, por ahora. Que lo siga tirando ya hace que huir no
   sirva.
9. **Los números** (alcances, munición, armaduras, escudo grande y cobertura)
   son míos, para arrancar. *Recomiendo:* empezar con estos y ajustarlos
   jugando.

## 11. Respuestas (2026-12-29)

Con estas respuestas el usuario aprobó el diseño: «Si no queda nada más,
apruebo el diseño».

1. **Quién lleva arcos.** «después yo voy a asignar qué clases por defecto van
   a tener armas. Si necesitas que alguna clase tenga armas a distancia para
   tus pruebas, dales las que vos necesites.» Cambia el §4.8.
2. **El arco, con las dos manos.** «El arco sí se usa con las dos manos.
   Igual eso no quiere decir que no puedan llevar un escudo, solo quiere
   decir que no pueden usarlo al mismo tiempo que tienen el arco. Así que si
   alguien está disparando con arco y alguien lo ataca, no va a tener una
   defensa con el escudo. El arco largo es como la lanza, es tan grande que
   no se puede llevar en la cintura.» Cambian el §4.1, el §4.2, el §4.3 y el
   §4.10. Ya no hace falta el aviso de juntar arco y escudo que proponía.
3. **Tirarle a quien corre.** «¿Sí se le puede tirar a quien corre una
   carga?» Lo tomo como un sí, que era lo recomendado. Cambia el §4.4.
4. **La cobertura.** «¿Entra la cobertura si no es muy complicado de hacer?
   Si no, lo dejamos para después.» No es complicado: entra (§4.7).
5. **Quién se arriesga a tirar igual.** «Acepto tu recomendación»: por ahora,
   nadie.
6. **Las armas a distancia en la reunión.** «Acepto tu recomendación»: no se
   ofrecen. Lo único que toca la reunión es que el arco largo es un arma
   grande (§4.1).
7. **El retrato.** «Acepto tu recomendación», con lo de la pregunta 2: el arco
   largo va en la mano (§4.10).
8. **Darle la espalda.** «Acepto tu recomendación. Eso es algo que podremos
   agregar más adelante.» Por ahora, nada.
9. **Los números.** «Voy a confiar en que vos puedas armar los números. [...]
   Si hace falta ajustar los números, los ajustamos después.»
