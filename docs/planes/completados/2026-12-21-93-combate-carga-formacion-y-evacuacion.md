# Plan: la carga como un solo choque, el grupo junto y la evacuación

| Campo | Valor |
|---|---|
| ID | PLAN-2026-093 |
| Estado | Completado (2026-12-23) |
| Creado | 2026-12-21 |
| Actualizado | 2026-12-23 |

## Resultado buscado

El grupo carga junto, choca a la vez y se entiende si salió bien. Pelea cerca de
los suyos. Al salir, nadie queda trabado por quién lleva a quién.

## Referencias

- Diseño: [la carga y la formación](../../diseno/combate-carga-y-formacion.md) y
  [la evacuación](../../diseno/encuentros-evacuacion.md).
- Viene de la prueba jugable del 2026-12-21 sobre el
  [PLAN-2026-092](./2026-12-20-92-combate-sin-parches.md). Partidas en
  `target/registros-combate`: `1797861604-1`, `1797861699-6`, `1797861858-8`,
  `1797861926-5`, `1797861977-7` y `1797861992-13`.

## Alcance

### Incluido

- El bono por compañeros al lado, una sola forma de elegir casilla y el lugar
  para cargar en silencio.
- La carrera y el choque.
- La evacuación.
- «Por el objetivo».

### No incluido

- Rematar, llevarse o proteger a un caído (diseño de la carga, sección 6).
- Que la carrera valga también para «Por el jefe».
- Cambiar los motivos para cargar.
- Qué puede hacer desde el mapa el jugador capturado.
- Lo anotado para después en el 092: mandar a uno a colarse, la retirada en
  bloque y el rendimiento de fondo.

## Criterio

El del 092: sin parches, el código prolijo pesa más que los resultados y se
juzgan las decisiones de la IA, no el balance.

## Pasos

Cada paso lleva su commit, su banco y su medición de rendimiento.

0. [x] **Cerrar el 092.** Banco, rendimiento y documentos. Sus resultados son la
   base de este plan. (2026-12-21)
1. [x] **Las órdenes pasan a ser planes** (diseño de la carga, sección 7). Sin
   cambiar cómo se juega: las mismas partidas tienen que dar lo mismo.
   (2026-12-21)
   - «Resistir» y «Por el objetivo» son planes. Lo que comparten con Asaltar está
     en `planes/abiertos.rs`.
   - «Cargar» y «Por el jefe» siguen como órdenes pendientes de Asaltar: la
     maniobra puede tardar en lanzarse y alguien tiene que recordarla.
   - Pasar de un plan abierto a otro no corta la pelea: sigue la misma maniobra.
   - 84 partidas repetidas: 82 iguales línea por línea y 2 donde solo cambia, un
     pulso antes, el nombre del plan. El banco da los mismos resultados.
   - Lo único que cambia: con «Por el objetivo», elegir «Cargar» ahora carga.
2. [x] **El grupo junto.** (2026-12-21)
   1. [x] El bono: al lado del atacado, hasta +2, contra cualquier ataque y
      también contra las heridas. (2026-12-21) En 84 partidas, los golpes con
      bono pasan del 21 % al 47 %. Hieren el 30 %, 26 % y 17 % con ninguno, uno y
      dos compañeros. El rendimiento no cambia. El banco sale de tolerancia en 4
      escenarios, porque las peleas duran más: 50 éxitos y 18 capturas de 160
      (antes, 58 y 19). La referencia no se regrabó.
   2. [x] Una sola forma de elegir casilla, para la carga y la pelea. Se borran
      las anteriores y la espera después de lanzarse. (2026-12-21)
      - La cuenta está en `direccion/postura/choque.rs`. La usan la carga, la
        persecución, la pelea suelta y «Por el jefe».
      - En un paso angosto ataca el de adelante. Sin esa regla, el de atrás
        esperaba lugar y el de adelante se quedaba cubriendo.
      - Banco: 51 éxitos, 14 capturas y 2 bloqueos de 160 (en 2.1: 50, 18 y 2).
        Sale de tolerancia en 3 escenarios, por pulsos sin progreso. La
        referencia no se regrabó.
      - Rendimiento: la media sube un 5 % sobre el cierre del 092. Los casos con
        un pulso de más de 25 ms son 5 o 6 (antes, 4 o 5), dentro de lo que
        varía entre corridas; se vuelve a mirar en la etapa 3.
      - Pruebas: ninguna falla nueva. La de llegar en bloque admite 3 casillas de
        diferencia en vez de 2 hasta que exista la carrera (3.2).
   3. [x] El lugar para cargar en silencio, elegido para todo el grupo.
      (2026-12-21)
      - Un solo lugar, a 4 pasos o menos del blanco, adonde llegan todos sin ser
        vistos. Entre los posibles, el de la mejor carga. El plan lo conserva
        mientras sirva. El mirador y este lugar son ahora el mismo concepto.
      - Qué casillas vigila cada guardia sale de su rutina; cuándo las vigila, de
        lo que el grupo observó.
      - En las partidas del palacio donde hay lugar, llegan juntos. La que tardaba
        49 pulsos tarda 16. Los descubren antes de cargar en 2 de 14 (antes, 5 de
        17).
      - Sin nadie a la vista o sin camino escondido, cargan desde donde están a
        los 8 pulsos, como antes.
      - Con 2 pasos en vez de 4 los descubren más (4 de 14): quedan 4.
      - Banco: 46 éxitos, 18 capturas y 2 bloqueos. La baja es azar: Descampado,
        el que más cambia, da 54 éxitos contra 58 en 120 semillas.
      - Rendimiento: igual que el cierre del 092.
   4. [x] Nadie levanta a un caído en plena pelea, en ningún bando. (2026-12-21)
      Se borra «Al caído» con todo lo que solo usaba ella: el papel de cubrir, el
      refugio, su motivo y un desenlace. En las 84 partidas quedan 15 recogidas,
      todas al salir. Banco: 50 éxitos, 19 capturas y 2 bloqueos; fuera de
      tolerancia en 4 escenarios, casi siempre por pulsos sin progreso.
      Rendimiento: sigue un 5 % sobre el cierre del 092.
3. [x] **La carrera.** (2026-12-22)
   1. [x] Medir cuántos llegan con 3, 4, 5 y 6 pasos, y confirmar el límite.
      (2026-12-21) Desde la línea ya formada, en 462 cargas de las 84 partidas
      (1294 cargadores): 54 % llega con 3 pasos, 58 % con 4, 64 % con 5 y 71 %
      con 6. Casi todos están a 1 o 2 pasos; los de 8 o 9 son líneas formadas
      lejos, que ubicarse corrige. Cada paso de más gana poco: quedan 4.
   2. [x] Ubicarse, cuándo se lanzan, la carrera, la contracarga y el choque. Se
      borra la línea previa de la carga. (2026-12-21)
      - La carrera es un estado del encuentro (`direccion/carrera.rs`); los
        golpes y el movimiento la consultan.
      - Se lanzan cuando ninguno de los que faltan se acercó en el último pulso
        (también si todavía no hay nadie ubicado: nadie espera para siempre) o
        cuando el rival ya corre hacia ellos.
      - La carga ya no se agota: termina siempre en su choque. Quien no tiene
        desde dónde atacar entra a la pelea como libre.
      - En las 84 partidas: 98 cargas terminan en su choque (57 rompen, 21 se
        estrellan, 20 dan en el vacío) y ninguna se agota (antes, 18). Las 103
        cargas lanzadas anotan su valor.
      - Banco: 50 éxitos, 26 capturas y 1 bloqueo. Pulsos sin progreso fuera de
        tolerancia en 5 escenarios. El tramo parado más largo es la evacuación
        de caídos (etapa 5), no la carga.
      - Rendimiento: igual que la base.
   3. [x] Cómo se ve. (2026-12-21) La vista dice el ritmo del pulso (normal,
      carrera o choque). Los pulsos de la carrera pasan al doble de rápido; en
      el choque hay un instante quieto y después todos los golpes en un solo
      foco, con sus frases juntas. Al lanzarse, «¡Carga!»; al final, la frase
      del resultado (también «La carga da en el vacío»).
   4. [x] Prueba jugable. Primera prueba (2026-12-21): gustó el choque con
      todos heridos a la vez. Arreglos que salieron de ella:
      - Si los dos bandos se lanzan a la vez, el segundo sale como contracarga y
        no vuelve a decidir (antes podía pasarse a «Juntos» ya corriendo).
      - Quien corre puede golpear a un guardia que no se enteró: no participa de
        la carrera. Si se entera, se suma y espera el choque.
      - En las 84 partidas: 75 cargas y 16 contracargas; 45 rompen, 24 se
        estrellan y 20 dan en el vacío. Banco: 46 éxitos, 28 capturas y 1
        bloqueo. Los tramos parados largos son evacuaciones (etapa 5).
      - Pendiente para después: las llegadas se cruzan porque los puestos se
        reacomodan cada pulso de la carrera.
      - A considerar: alargar la carrera (hoy 4 pasos). Con 6 y 8 pasos se
        lanzan casi desde el mismo lugar: la IA decide cargar con el rival a 3
        casilleros. Propuesta en el diseño de la carga, 4.9 (decidir si cargar),
        sin código hasta el visto bueno. La segunda versión decide por si hace
        falta pelear y por el daño de la línea final, y compara con resistir en
        un paso angosto; usa la cuenta de rutas de la etapa 4, así que iría
        después de ella.
      - Segunda prueba (2026-12-21, 10 partidas, después de la 3.5): la línea
        se rompe al ubicarse, se arriman de más, todo se recalcula durante la
        carrera y hay tantos empujes como heridas. Ver la 3.6.
   5. [x] Decidir si cargar (diseño de la carga, 4.9). (2026-12-21) Si hace
      falta pelear, la línea final sin camino, el paso angosto y `ARROJO`. La
      carrera pasa a 6 pasos y las llegadas no cruzan a quien no es de los
      nuestros. En las 96 partidas: 98 cargas y 23 contracargas; se lanzan a 5
      o más el 39 % (antes, 27 %). Banco: 38 éxitos, 35 capturas, 18
      retiradas y 2 bloqueos (los de la referencia). Rendimiento dentro del
      10 %.
   6. [x] **La carga calculada una vez** (diseño de la carga, 4.10). Propuesta,
      sin código hasta el visto bueno.
      1. [x] El empuje: los compañeros de al lado lo bajan a 20 % y 15 %.
         (2026-12-22) Un acierto justo que no llega a los compañeros del
         atacado se para y cuenta como fallado. En las 96 partidas, los
         empujes bajan de 292 a 249 (por herida, de 0,62 a 0,54). Banco: 35
         éxitos, 37 capturas, 23 retiradas y 2 bloqueos (antes 38 / 35 / 18
         / 2). Sin costo de cálculo: es una comparación más por golpe.
      2. [x] Cambiar de lugar con un civil, para todos. (2026-12-22) Civil es
         quien no pelea: también los guardias de la ciudad y los soldados que
         no se enteraron. En los caminos cuesta un paso más (en los
         escondidos, como ser visto); al entrar a su casilla, el civil pasa a
         la que se deja y ve al que entró. En las 96 partidas hay 22 cambios,
         casi todos de exploradores en «Asaltar», y los civiles dan la primera
         alarma en 39 partidas (antes, 28). Banco: 45 éxitos, 35 capturas, 19
         retiradas, 1 derrota y ningún bloqueo (antes 35 / 37 / 23 / 0 / 2).
         Rendimiento igual en los 5 escenarios de `medicion_pulsos`.
      3. [x] La simulación de la carga (blanco, líder, caminos y formación) y
         su cuenta. La usan la decisión de la 4.9 y el que recibe, también
         para elegir dónde formar. (2026-12-22) Se borran la línea final sin
         camino, la cuenta «esperando», la proporción de la formación y el
         premio fijo de la contracarga. En su lugar, la cuenta del choque
         suma el empuje del impulso: la herida del primer choque de quien
         corrió vale media herida más (diseño 4.10, punto 5). En tres cuadros
         de prueba (8 semillas, 30 pulsos) el que elige sale igual o mejor que
         antes: en campo abierto el grupo recibe 41 heridas y hace 22 (antes
         45 y 19). Cambian cuatro pruebas: el grupo 3 contra 4 en campo
         abierto espera en línea; los defensores junto al paso forman en el
         lugar; ante Nazur adelantado carga el grupo y la banda forma; y en
         el vado el grupo, sin resistir, cruza cargando (rinde parecido: 36 y
         30 contra 38 y 31), así que la prueba del vado pasa a «Resistir».
         Banco: 47 éxitos, 27 capturas, 26 retiradas, ninguna derrota ni
         bloqueo. Las 96 partidas y el rendimiento no se midieron en este
         paso: se perdieron los scripts temporales; se miden en el 3.6.4.
      4. [x] La carrera recorre los caminos guardados al lanzarse; la línea del
         que recibe queda fija. (2026-12-22) Al lanzarse se guardan los
         caminos de la carga simulada (en una contracarga, los de los dos
         bandos, que se encuentran en el medio). Cada pulso solo se mira la
         casilla siguiente: con un civil se cambian; tapada por otro, espera
         un pulso y, si sigue tapada o quedó fuera del camino, busca uno
         nuevo, solo él. Mientras el rival corre, el Juntos no gira. Apareció
         un «decidir y arrepentirse» que el recálculo tapaba: el grupo se
         lanzaba, el rival contracargaba y el grupo volvía a decidir y se
         quedaba formando, con el rival corriendo hacia un lugar vacío. Ahora
         quien corre no vuelve a decidir hasta el choque. Cambian tres
         pruebas (campo abierto: el grupo carga con impulso; Juntos que se
         reacomoda: resiste; la carrera termina a tiempo y después puede
         lanzarse otra). En `errores_prueba_jugable` (6 casos, 20 semillas),
         frente al 3.6.3: expuesto solo 46 → 49, persecución que se reinicia
         29 → 24, igual el resto. Banco: 48 éxitos, 32 capturas, 24
         retiradas, 1 bloqueo. El bloqueo (fuerte en descampado, semilla 3,
         pulso 141) no es de la carrera: el grupo en «Asaltar» queda
         explorando sin moverse junto a los rivales ya caídos; queda para
         revisar. Rendimiento igual al del 3.6.3 en los 5 escenarios de
         `medicion_pulsos` (dos vueltas alternadas; las medias difieren en
         menos de lo que varían entre vueltas).
      5. [x] La carga en curso (diseño de la carga, 4.11). (2026-12-22) Desde
         que alguien se lanza hasta que los dos bandos se quedan sin nada que
         hacer (quien corre sin camino por delante, quien espera o huye sin
         moverse, o el límite de 6 pulsos), ningún plan de los dos vuelve a
         decidir ni cambia, no se ofrecen decisiones al jugador y ningún
         comportamiento termina; el que recibe contesta una sola vez. El
         quiebre solo cuenta al final. Los dos se liberan juntos al cerrar el
         último pulso. Una sola consulta, `plan_en_la_carga`; se borró la
         corrección del 3.6.4. Una prueba nueva (carga y contracarga en el
         mismo pulso: nadie cambia hasta el final) y una adaptada (quiebre del
         rival en plena carrera). Falla una nueva: vigilancia, palacio,
         semilla 1, sin desenlace en 600 pulsos; la partida toma otro rumbo y
         desde el pulso 94 queda trabada evacuando a un caído, sin carrera en
         curso (sin la pieza que toca la evacuación falla igual). Es de la
         etapa 5, no se emparcha. En `errores_prueba_jugable`, frente al
         3.6.4: expuesto solo 49 → 46, persecución que se reinicia 24 → 29,
         igual el resto. Banco: 46 éxitos, 35 capturas, 20 retiradas, sin
         bloqueos.
      6. [x] Un solo arrime, escondido o a la vista (diseño de la carga,
         4.12). (2026-12-22) Una sola cuenta (`maniobras/arrime.rs`): blanco,
         líder, destino del líder al borde de la carrera y la línea de
         «Juntos» alrededor; escondidos, cada uno llega a su casilla sin ser
         visto. Lo elegido se conserva y pasa del plan escondido a Asaltar.
         Se lanzan en posición o cuando ya nadie se mueve; la orden desde
         lejos también se arrima. Se borraron «Ubicarse», `ubicacion`,
         `lugar_para_cargar`, `ALCANCE_CARGA` en la orden y tres funciones que
         solo usaban ellos. Dos ajustes que salieron al probar: el avance
         escondido cuenta a quien va hacia su casilla (si no, con el líder ya
         en su lugar daba «sin paso oculto»), y «se arriman» es moverse, no
         acercarse en línea recta (el rodeo escondido contaba como quieto).
         Dos pruebas adaptadas (la orden desde lejos se arrima; en silencio
         forman su línea y se lanzan sin volver a acercarse). Pasa otra vez
         la de vigilancia del palacio que fallaba en el 3.6.5. En
         `errores_prueba_jugable`, frente al 3.6.5: persecución que se
         reinicia 29 → 25, expuesto solo 46 → 47, grupo partido 15 → 14, sin
         progreso 30 pulsos 1 → 4 (campamento, defenderse, semilla 20 pulso
         123; resistir, semillas 4 y 20; queda para revisar). Banco: 56
         éxitos, 22 capturas, 24 retiradas, sin bloqueos. Queda para revisar:
         en la prueba de silencio, los de los costados quedan a una casilla
         de la suya porque su camino cruza la casilla del líder.
      7. [x] Las flechas de la carga y la contracarga, en dos colores.
         (2026-12-22) En la carrera, cada uno muestra lo que le falta de su
         camino guardado: la carga en rojo y la contracarga en amarillo (la
         carrera anota quiénes salieron a contestar). En el arrime, el camino
         de cada uno hasta su casilla, en el color de la línea, y la casilla
         marcada como en «Juntos»; el que ya llegó muestra solo la casilla.
         Solo presentación: no cambia ninguna decisión, por eso no se corrió
         el banco. Una prueba adaptada (la intención en el arrime es de los
         que faltan) y una comprobación sumada a la de la carga en curso (cada
         bando de un color, uno solo contracarga).
      8. [x] Prueba jugable. (2026-12-22, cerrada) Funciona como se
         esperaba; se ven las flechas rojas y amarillas. Arreglos que salieron:
         las flechas llevan un carácter de flecha en cada casilla del camino
         (antes, puntos y una barra donde se esperaba un pulso); la costa casi
         sin rocas (hasta una por cada cien casillas de arena; antes hasta
         cuatro); y la chispa del choque (diseño, 4.13): en el pulso del
         choque, la casilla de cada uno que choca cambia de color por una
         paleta de 8 colores y se apaga. Visto en los registros: los golpes
         de la carga salen todos juntos en el último pulso; con pocos actores
         casi todos le pegan al mismo enemigo. Error encontrado: desde el
         3.6.5 la carrera se borra al cerrar el pulso del choque, y la
         pantalla, que reconocía el choque por la carrera, mostraba los golpes
         de a uno; ahora lo reconoce por el suceso del choque. La chispa iba
         en la vista del movimiento, después de los golpes; ahora va con el
         impacto, en las posiciones del momento del golpe. Probado: gustó; se
         puede mejorar más adelante, pero alcanza por ahora.
4. [x] **«Por el objetivo»** (diseño de la carga, 7.4).
   1. [x] Contar los ataques de oportunidad en toda la ruta. (2026-12-21) Uno por
      cada enemigo que pelea pegado a cada casilla que se deja, también la de
      partida. Es una cuenta propia del plan (`camino_al_objetivo`); el
      movimiento táctico común no la usa.
   2. [x] Va uno: el de menos riesgo, con un ataque como mucho. No se cambia en el
      camino. (2026-12-21) El plan guarda al elegido y al detenido (`Ida`).
      Detenido: tiene a alguien pegado y no avanzó en el último pulso; no vuelve
      a ir mientras tenga a alguien pegado. Solo va quien pelea (no el cautivo).
   3. [x] Los demás se pegan a los enemigos sueltos. (2026-12-21) Papeles
      «al objetivo» y «retener». En las 84 partidas casi no se usa: «Por el
      objetivo» se elige con los guardias sin enterarse, donde ya iban derecho.
      El elegido aparece en 6 de los 12 rescates y los resultados no cambian
      (7 terminados: 6 éxitos y 1 retirada). Banco igual.
   4. [x] Vale también para matar: la orden «Por el jefe» desaparece. La maniobra
      que el grupo decide solo queda y se llama «¡A la cabeza!». (2026-12-21)
      Se borró la consigna `PorElJefe`: la opción «Por el objetivo» y la
      alarma escabulléndose pasan al plan «Por el objetivo»; al llegar, quien
      fue golpea a quien vinieron a matar, y nadie se queda reteniéndolo. Las
      84 partidas no lo usan (cargan desde el mirador): salen iguales. Banco:
      44 éxitos, 31 capturas, 1 bloqueo (antes 46 / 28 / 1).
   5. [x] Medir cuántos llegan y cuántos caen en el camino. (2026-12-21) Caso
      nuevo en las partidas automáticas: «palacio, descubiertos, por el
      objetivo» (matar a Qasim; con la alarma sonando eligen ir por él). En 12
      semillas, 37 idas: 23 llegan, 3 detenidos por un guardia, 1 cae, 6 se
      cortan por la evacuación o por quedarse sin rastro, 2 sin terminar. En
      35 de las 37 idas no reciben ningún golpe en el camino. Qasim muere en 5
      partidas y queda incapacitado en 1. En 3 idas el elegido se vuelve
      «retener» uno o dos pulsos y después sigue: el camino pasa a costar más
      de un ataque cuando los guardias se mueven. No cambia de elegido, así
      que se deja.
5. [x] **La evacuación.** (2026-12-23)
   1. [x] Reproducir la traba de la copa en una prueba. (2026-12-22) El
      registro es `encuentro-1797861992-13.log` (palacio, 2026-12-21): Nadin
      en la salida, Rashak cargando a Tamin y Ashur caído adentro. La prueba
      `evacuacion_la_copa_en_la_salida_no_traba_al_resto` (campamento, sin
      enemigos, todo el lugar conocido) arma ese estado y se traba igual:
      Nadin repite «salir» y no sale porque Ashur sigue adentro; Rashak espera
      con Tamin porque la salida está ocupada; y como Ashur es el jugador, se
      elige «Auxiliar» en cada pulso sin que nadie vaya. Queda ignorada hasta
      la 5.2. (Sin conocer el lugar, nadie ve camino hasta Ashur: se ofrece
      solo «Abandonar» y salen sin él.)
   2. [x] Un solo reparto de manos, el tesoro que se suelta y la salida libre.
      (2026-12-22) `reparto_de_manos` (maniobras/manos.rs) decide quién carga
      a quién para la escolta y para Salir y Retirada; el encargo de evacuar
      solo cumple lo que le tocó. Se borraron el custodio, `soltar_custodio`
      y `salida_retenida`. Al llegar al borde se deja afuera la persona o el
      tesoro (el tesoro queda afuera a nombre de quien lo sacó), y quien
      queda libre vuelve por lo siguiente. Quien no tiene a quién llevar
      espera junto a la salida, sin ocuparla, solo si otro va por un caído;
      el rescatado sale aunque queden caídos. Cada uno lleva una sola cosa:
      con el tesoro no se levanta a nadie y cargando a alguien no se toma el
      tesoro. Soltar el tesoro adentro para levantar a alguien no se hizo:
      el plan Salir cambia de plan cuando el tesoro queda en el suelo; queda
      para después. La prueba de la copa pasa. Banco: 55 éxitos, 22
      capturas, 25 retiradas, 0 bloqueos (antes 56 / 22 / 24 / 0); los avisos
      de tolerancia son los mismos que antes; mediana 3.3 ms por pulso (antes
      3.5). En `errores_prueba_jugable`: expuesto 47→45, sin progreso 4→1;
      una traba nueva (palacio, emboscar a Kazir, semilla 2): Rashak deja a
      Nadin afuera y vuelve por Ashur con la banda cargándole encima. Es el
      caso «de cerca» de la 5.3, que lo resuelve; no se emparcha.
   3. [x] «De cerca» y la pregunta al jugador. (2026-12-23) «De cerca»: un
      enemigo enterado, con su bando en alerta, llega a la salida en 10 pasos
      o menos según el mapa de peligro (`de_cerca`). Cuando alguien del grupo
      está en el borde, quedan caídos adentro y hay enemigos de cerca, se
      pregunta «Volver por ellos» o «Irse sin ellos» (antes, «Seguir
      auxiliándolos» y «Dejarlos atrás»). Sin enemigos de cerca vuelven sin
      preguntar. «Volver» solo se ofrece si alguien con las manos libres
      llega, y no se vuelve a preguntar por los mismos (`vuelven_por`). Con
      el jugador caído y enemigos de cerca, se van. La prueba de la copa
      suma el caso perseguido: se van sin Ashur. En `errores_prueba_jugable`
      desaparece la traba nueva de la 5.2 (palacio, Kazir, semilla 2):
      quedan las tres de antes del plan; expuesto 45, sin progreso 1. Banco:
      55 éxitos, 22 capturas, 27 retiradas, 0 bloqueos; mediana 3.6 ms por
      pulso. Los avisos de tolerancia son los de antes y uno más (palacio,
      barrio viejo: pulsos a la vista, 7 peores y 3 mejores).
   4. [x] Prueba jugable de la evacuación. (2026-12-23, cerrada: en el juego no se
      llegó a dar el caso; queda cubierto por las pruebas automáticas y se
      revisará si aparece) El robo de
      la copa en el palacio es muy difícil: no se llegó a probar con el
      tesoro. Visto: con la banda encima y Ashur caído, los demás se van sin
      él (es lo esperado: de cerca y con el jugador caído). Error
      encontrado, de antes de este plan: la banda que perseguía decía «¡A
      por ellos!» en cada pulso. La persecución se daba por resuelta en el
      mismo pulso en que empezaba, porque contaba como «cubriendo» a todo
      el que todavía no estaba pegado a un rival; ahora cubre solo quien se
      queda quieto en su puesto. Después, la persecución se daba por agotada
      en cuanto el que huía se alejaba un casillero en un pulso, y se volvía
      a lanzar. Decisión del usuario: que alguien se aleje no termina la
      persecución (puede chocarse o meterse donde no tiene salida; las
      velocidades distintas vendrán después). Se borró `la_fuga_se_aleja`,
      también como condición para empezarla: termina cuando todos atacaron
      o cuando no queda a quién perseguir (cayeron, salieron o se perdieron
      de vista). Con el tesoro nuevo de Darun en Azraván (fortuna modesta: 2
      guardias), para probar la evacuación sin tocar Nuris. En
      `errores_prueba_jugable`: persecución que se reinicia 28→1; las trabas
      bajan de 3 a 2 (se va calles, Kazir, semilla 16). Banco: 57 éxitos, 24
      capturas, 26 retiradas, 0 bloqueos; los mismos avisos de tolerancia;
      mediana 3.6 ms por pulso, máximo 171 ms (antes 110).
6. [x] Cierre: actualizar los diseños que esto modifica y el contrato 16, y
   prueba jugable.
   1. [x] Diseños y contratos. (2026-12-23) El diseño de la carga queda
      «hecho» (4.10 a 4.13); el de la evacuación ya lo estaba. En el diseño
      del refactor en capas, la persecución dura mientras quede a quién
      perseguir. El contrato 14 apunta a `PorElObjetivo` donde decía la
      consigna `PorElJefe`. El contrato 16 suma la sección 4.12 (ajustes de
      este plan) y retira `la_fuga_se_aleja` de la 4.11.
   2. [x] Prueba jugable final. (2026-12-23) El usuario viene jugando combates
      a lo largo del plan: a veces las cargas llegan bien y a veces no, en
      escenarios con muchos obstáculos; en general, bien. Propone combates
      armados de antemano para probar situaciones fáciles de repetir.

La 1 va primero para que lo demás se construya sin marcas compartidas. La 3
necesita la 2, porque la carrera usa el reparto de casillas. La 5 no depende de
las demás y podría adelantarse.

## Verificación

### Lo que tiene que mejorar

En las mismas 84 partidas (7 casos, 12 semillas, 200 pulsos):

| Medida | Hoy | Después |
|---|---|---|
| El primero cae antes de que llegue otro | 6 de 46 cargas | 0 entre los que corren, desde la etapa 3 |
| Cargadores que nunca llegan | cerca de 10 % | Menos |
| Con un compañero al lado en la pelea suelta | 65 % | Más |
| Trabas (`error-s7-campamento__defenderse_y_esperar`) | 1 | 0 |
| Partidas paradas en la salida | La de la copa | Ninguna |

### Lo que no puede empeorar

- **Banco:** sin bloqueos nuevos. Los éxitos pueden moverse, porque cambia una
  regla de combate para los dos bandos. Si bajan mucho, se revisa por qué antes
  de seguir.
- **Rendimiento:** la media no sube más de un 10 % y el máximo no pasa de 25 ms
  donde hoy no pasa. Se compara con la versión del cierre del 092 (`cd65395`),
  alternando corridas: entre dos iguales hay hasta un 7 % de diferencia.
- **Pruebas:** ninguna falla nueva (hoy: núcleo 3, app 1, terminal 39). Se agregan solo las críticas: el bono, que
  nadie pegue en la carrera, que siempre termine, quién va al objetivo (la tabla
  de 7.4) y la copa. En la 3.6: el empuje con compañeros, el cambio con un
  civil y los caminos fijos de la carrera.
- Regrabar la referencia del banco necesita el visto bueno del usuario.

## Riesgos y decisiones operativas

- **El reparto de casillas puede ser caro.** Se mide en 2.2, antes de construir
  la carrera encima.
- **El bono cambia toda la pelea.** Va solo y antes que la carga, para saber qué efecto es
  suyo.
- **La etapa 3 toca las reglas del pulso.** Si crece, se separa la presentación.

## Resultado de la implementación

- La carga es un solo choque: arrime, carrera con caminos fijos,
  contracarga y choque; nadie re-decide mientras dura y se muestra todo junto,
  con flechas de dos colores y la chispa.
- El grupo pelea junto: bono por compañeros al lado y una sola forma de elegir
  casilla.
- «Por el objetivo» es un plan: va uno, el de menos riesgo.
- La evacuación no se traba: un solo reparto de manos, se deja afuera lo que se
  lleva y «de cerca» decide si se vuelve o se van.
- La persecución dura mientras quede a quién perseguir.
- Banco al cierre: 57 éxitos, 24 capturas, 26 retiradas, 0 bloqueos; mediana
  3.6 ms por pulso. En `errores_prueba_jugable` quedan 2 trabas (palacio,
  emboscar y cargar, semillas 18 y 20) y la persecución que se reinicia baja de
  25 a 1.
- Para después: soltar el tesoro adentro para levantar a alguien; los compañeros
  del costado que quedan a una casilla en el arrime silencioso; el pulso más
  lento (171 ms).
