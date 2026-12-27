# Revisión del código de acrobacias, con foco en nadar

Fecha: 2026-12-26. Rama revisada: `origin/feature/acrobatics-n-equipment`
hasta `5ed1fd0` (planes 095, 097, 098 y 099).

Método:
- Lectura del código.
- Una prueba temporal en una copia aparte, fuera del repo, sobre el escenario
  Tres travesías.
- Cada punto dice si está **confirmado** (lo vi correr), **por lectura** (no
  lo hice pasar) o es **teórico** (no pasa en Tres travesías).

Lo que es de juntar las dos ramas está en el
[PLAN-2026-100](../../planes/pendientes/2026-12-26-100-integrar-acrobacias-y-equipamiento.md).
Esta revisión trae lo que es de la rama de acrobacias.

## Hallazgos prioritarios

1. **Caer al agua manda al fondo, dentro del suelo. Confirmado.** **Resuelto
   el 2026-12-26:** el usuario decidió que quien cae al agua queda en la
   superficie, nadando, sin daño; prueba
   `caer_de_la_pared_al_foso_queda_nadando_sin_dano`.
   - `suelo_bajo` baja por la columna hasta encontrar suelo firme. Sobre agua
     profunda no lo encuentra y devuelve el nivel 0, que es la celda del
     suelo.
   - En Tres travesías, quien trepa el muro sur desde el foso y falla la
     tirada cae de (16,6,3) a (16,6,0): debajo de tres niveles de agua,
     metido en el suelo. Es la ruta principal del escenario: nadar el foso y
     trepar el muro.
   - Pasa lo mismo con el incapacitado que cae de una pared sobre el foso (en
     el escenario hay 135 casillas de pared con agua debajo) y con un salto
     fallido que cae sobre el agua.
   - **De diseño:** la caída no conoce el agua. Falta la regla de qué pasa al
     caer al agua: si queda en la superficie nadando y si se lastima. Es una
     regla de juego, así que la decide el usuario.

2. **Quien nada puede tomar el botín y quedarse atrapado en el agua. Por
   lectura.**
   - «El botín no flota» se cumple al moverse, en cuatro lugares:
     - `ClaveRutas`;
     - `recorrer_fisicas`;
     - `intento_hacia_ficha`, que cambia el paso por `Esperar`;
     - `resolver_desplazamientos`.
   - No se cumple al tomarlo. `tomar_objeto` no mira dónde está quien lo
     toma, y la IA pide `TomarObjeto` con `contacto`. El contacto vale desde
     la superficie a la orilla del mismo nivel: en Tres travesías el agua y la
     orilla están las dos en el nivel 3.
   - Una vez con el botín, todas las salidas del agua son nados, así que
     espera para siempre. En Tres travesías no pasa porque el tesoro está
     lejos del agua.
   - **De diseño:** es una regla de quién puede nadar, repetida en cuatro
     lugares y olvidada en el quinto. Iría en un solo lugar, una pregunta
     sobre la ficha que usen el grafo y la regla, y se miraría también al
     tomar.

3. **El incapacitado o muerto en el agua no se dibuja. Por lectura.**
   - En el agua, la terminal no dibuja la fila de abajo (`nadando`).
   - Arriba solo dibuja el torso de quien está en pie. Así la `x` y el `%`
     no aparecen nunca.
   - Además, el incapacitado se queda en la superficie: en la pared cae, en
     el agua no. Es coherente con «sin ahogarse» del plan 098, pero no se ve.

4. **El cubo de golpe se usaba en dos de los siete lugares que atacan. Por
   lectura.**
   - En la rama de acrobacias, `a_alcance` se usa en `atacar_en_contacto` y
     en la reacción.
   - La maniobra de pelear y los cuatro encargos del reparto siguieron con
     `contacto`. Así, quien pelea no le pega al que está en la pared un nivel
     más arriba, pero sí reacciona si se va.
   - Además el cubo está fijo en 1. No usa `alcance_golpe(atacante)`, como
     pide el contrato 17 §6.1.3.
   - **Se arregla con la integración:** en la unión los siete lugares pasan
     por `alcanza`.

5. **El peligro y la postura no ven lo mismo. Por lectura.**
   - `peligro::ataque` pregunta el cubo de 27 casillas, cada una al terreno.
   - La postura y el choque solo cuentan contactos, y su esqueleto saca a
     propósito las aristas de acrobacia (contrato 17 §6.3).
   - Como decisión por etapas está bien, pero la IA mide el peligro de una
     forma y se forma con otra. El cubo incluye también la casilla misma: con
     el rival parado ahí, la llegada da 0 en vez de 1.
   - Queda anotado en el plan 100.

6. **Una búsqueda lineal en el camino caliente de la postura. Por lectura;
   falta medir.**
   - `agotado_desde` busca el id de la ficha recorriendo `fuentes` y
     `actuales` antes de mirar la clase del paso. Se llama en cada arista de
     los recorridos de la postura.
   - Como el esqueleto ya no tiene aristas de acrobacia, siempre da falso,
     pero paga dos búsquedas por arista. Mirar primero la clase lo evita.
   - En el mapa de peligro, la búsqueda de lo que se alcanza sin saltar arma
     un `BTreeSet` por fuente. Es perezosa: solo cuando aparece un salto.

7bis. **El pulso es mucho más lento. Confirmado.** Con `medicion_pulsos`,
   la rama de acrobacias sola pasa la media por pulso de 4,0 a 23,2 ms en
   Calles ordenado y de 1,9 a 24,1 ms en Calles viejo, contra el
   equipamiento antes de unir. Los escenarios no tienen agua profunda ni
   paredes trepables a la vista, así que se paga en todos lados. Falta
   ubicar dónde: candidatos, el punto 6, el cubo de 27 casillas del peligro
   y las aristas de trepada en el grafo.

## Otros hallazgos

7. **Capacidades fijas. Teórico.**
   - `Vecinos` guarda 16 y entra en pánico si llegan más. `nadadas` puede
     proponer hasta 24 (8 direcciones por 3 niveles); en Tres travesías, el
     máximo es 11.
   - `Pasos` guarda 64 y descarta el resto sin avisar. En Tres travesías el
     máximo es 55, por la cantidad de saltos.

8. **El nado solo aceptaría salir a una pared sin tirar. Teórico.**
   - `transicion_nado` acepta cualquier destino apoyado a un nivel de
     distancia, también una casilla de pared.
   - Hoy no pasa: `pasos` y `intento_hacia` clasifican la trepada antes que
     el nado, así que ese paso sale como trepada. En el escenario no hay
     ninguna arista de nado a una pared.
   - Pero `es_nado`, que valida el intento, lo aceptaría: el resultado
     depende del orden de las preguntas, no de la regla.

9. **Código muerto.**
   - `Encuentro::apoyado`, `terreno::clase_entre` y el marcador
     `alcance_golpe`: son los avisos.
   - En `vigilancia.rs`, el filtro saca las aristas de trepar, saltar y
     nadar, y después hay ramas que las tratan y que nunca corren.
   - En la postura, los chequeos de fallos sobre aristas que el esqueleto ya
     no tiene.

10. **Diferencias chicas.**
    - La terminal llama «nadando» a estar en una celda de agua, lo que
      incluye vadear. El núcleo usa la superficie. Quien vadea también
      pierde las piernas en el tablero.
    - `recorrer_fisicas(con_trepadas)`: la bandera también apaga los
      saltos, y el nombre no lo dice.

11. **El incapacitado junto a una pared «se cae» en cada pulso sin moverse.
    Confirmado** en el registro del robo en el palacio (2026-12-26). Sin
    arreglar: el usuario pidió escribir el arreglo antes del código.
    - **Lo que se ve.** En el registro aparece «se cae (10,4,4) → (10,4,4)»
      en cada pulso: 116 veces con el Guardia 1 y 89 con el Guardia 2. Si el
      grupo tiene al guardia a la vista, la pantalla muestra «Guardia 1 se
      cae.» en cada pulso. No se mueve ni se lastima: cae al mismo lugar,
      desde cero niveles.
    - **La causa.** Al comienzo de la fase de movimiento,
      `resolver_desplazamientos` (`reglas/desplazarse.rs`) hace caer sin
      tirada a quien quedó incapacitado o muerto en la pared. Pregunta solo
      `terreno::en_pared(desde)`, y esa regla también es cierta para quien
      está parado en el piso al lado de un muro: `en_pared_regla` pide aire
      en la casilla, aire arriba y una pared al lado, pero no que falte el
      piso. Entonces, a cualquier guardia que cae incapacitado o muerto junto
      a una pared, la regla lo «descuelga» en cada pulso, a la misma casilla.
    - **El arreglo.** En esa rama, pedir además que la ficha no esté en el
      piso (`!suelo(desde)`), como ya hace el agarre del salto (`!suelo(pos_k)
      && en_pared(pos_k)`). No se cambia `en_pared_regla`, porque el grafo de
      pasos la usa para marcar dónde se puede estar agarrado
      (`M_PARED`), y tocarla cambiaría qué trepadas existen.
    - **La prueba.** Una sola: un incapacitado en el piso, junto a una pared,
      no produce `Suceso::Caida` en el pulso siguiente.

## Lo que está bien resuelto

- **`ClasePaso`** reemplazó el número de pulsos por la clase del paso. Las
  pulsaciones y el costo de ruta salen de un solo lugar.
- **`intento_hacia`** es el único lugar que convierte un paso en intento.
- **Los componentes del grafo** se arman una vez, con unión de conjuntos.
  La puerta del salto («solo si caminando no se llega») compara componentes
  en vez de buscar cada vez.
- **La caída como golpe común**, sin escudo ni salvación, y **el derribado
  como blanco válido** coinciden con lo que fijó el contrato 18 §8.
- **El derribado no termina el encuentro ni se lo captura:** la captura
  sigue pidiendo incapacitado.
