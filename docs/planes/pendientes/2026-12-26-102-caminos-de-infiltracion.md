# Plan: caminos de infiltración por ventanas, muros, fosos y alcantarillas

| Campo | Valor |
|---|---|
| ID | PLAN-2026-102 |
| Estado | En curso: aprobado por el usuario (2026-12-26), código autorizado hasta terminar la primera entrega |
| Creado | 2026-12-26 |
| Actualizado | 2026-12-26 |

## Resultado buscado

Que una infiltración pueda entrar por un camino de infiltración: trepar la
fachada del palacio y meterse por una ventana, bajar por la alcantarilla con
un ladrón y forzar su reja con un cerrajero o derribarla a golpes, trepar la
muralla del fuerte,
cruzar el foso del campamento nadando o llegar al rehén por detrás del
corral. Que el grupo elija por dónde con lo que sabe del lugar y con lo que
saben hacer sus personajes, que explore primero lo que importa sin entrar a
las casas, que se pueda trepar hasta un techo y que los guardias vean a quien
trepa o nada, en varios niveles si no pesa.

## Referencias

- Diseño: [caminos de infiltración](../../diseno/caminos-de-infiltracion.md),
  con el catálogo (§10) y las propuestas a aprobar (§13).
- Documentación técnica: [contrato 20](../../tecnica/acciones/20-caminos-de-infiltracion.md),
  §11 (diseño técnico), §6 (inventario) y §10 (pruebas).
- [Contrato 17, acrobacias](../../tecnica/acciones/17-acciones-acrobaticas.md) y
  [contrato 19, un solo criterio para los pasos](../../tecnica/acciones/19-grafo-de-pasos-velocidad-y-criterio.md).
- [Revisión de acrobacias](../../tecnica/acciones/revision-acrobacias-2026-12-26.md),
  hallazgo 11: el incapacitado que «se cae».
- [PLAN-2026-101](./2026-12-26-101-lentitud-de-las-acrobacias.md): la medición
  de referencia de la lentitud.

## Alcance

### Incluido

- La primera entrega del catálogo
  ([diseño, §10.5](../../diseno/caminos-de-infiltracion.md#105-primera-entrega)).
- Las reglas: la ventana sin tirada, la aspillera, las puertas con llave
  (forzarlas con un cerrajero o derribarlas, con el ruido de cada golpe),
  trepar hasta arriba de un piso, ver a quien está colgado o
  nadando (en varios niveles, si la medición lo deja) y la alarma al verlo
  colgado.
- La información de contexto: el recinto, las calles principales, los caminos
  de infiltración, la clase del ladrón y la característica cerrajero.
- La IA: explorar en orden y sin casas; el plan Infiltrarse con caminos
  (elegir, primero los que se pasan en silencio; quién abre; pasar y
  descartar); las rutas sigilosas y
  el avance.
- Los registros y la narración.
- El arreglo del incapacitado que «se cae» (hallazgo 11).
- Verificar si el barranco del campamento deja trabado a quien cae, y
  anotarlo. El arreglo, si hace falta, va antes a su documento.

### No incluido

- La segunda entrega del catálogo: el techo de la casa de enfrente y el muro
  del ala de un piso en el palacio, la muralla con un edificio detrás en el
  fuerte y el tramo detrás de una tienda en el campamento. Van después de la
  prueba jugable.
- Saltar el barranco como camino.
- La reunión antes del combate.
- Emboscar y Salir en silencio por caminos de infiltración, y las rutas de
  escape.
- Los elementos escondidos y moverse por los techos al huir (ideas del
  usuario, para después).
- Tirar flechas por una aspillera.
- Los otros tipos de cerradura y los conocimientos del ladrón para
  enfrentarlos (idea del usuario, para después).
- Derribar fuera del camino elegido, por ejemplo al huir.
- Un sonido propio para la ventana, la cerradura o el golpe.
- El grupo trabado en la ciudad
  ([contrato 14, §9](../../tecnica/acciones/14-planes-con-logica-propia-y-decisiones.md#9-errores-registrados-para-mirar-después)):
  se mira después, salvo que este plan lo resuelva de paso.

## Precondiciones

- El visto bueno del usuario a las ocho propuestas nuevas del diseño (§13) y
  al contrato 20, versión 0.6. Lo de antes ya está aprobado.
- La base de pruebas de hoy: core 299 pasan y 3 fallan, app 132 y 1,
  terminal 146 y 39. Las fallas son conocidas y no son de este plan.
- Para probar los caminos de ladrón, alguien del grupo necesita la clase
  Ladrón, y para forzar la reja, alguien con la característica cerrajero; sin
  él, la derriban. En
  las pruebas automáticas, el grupo lo arma la prueba. Para la prueba
  jugable, el usuario elige a quién dárselas, sabiendo que la clase también le
  cambia el equipo.

## Pasos

Se commitea al cerrar cada etapa y cada subetapa marcada, sin push.

**Etapa 0. El arreglo previo**

1. [x] El incapacitado junto a una pared deja de «caerse»: en
   `resolver_desplazamientos` (`reglas/desplazarse.rs`), además de
   `en_pared`, que no tenga piso. Prueba: un incapacitado en el piso junto a
   una pared no produce `Suceso::Caida`. Commit.

**Etapa 1. La información de contexto** (contrato 20, §11.1 a §11.3)

2. [x] Los datos: `CaminoDeInfiltracion` en `notas.rs`; `recinto`,
   `calles_principales` y `caminos` en `ContextoLocal`; `caminos` y
   `calles_principales` en `Plano`, movidos por `transformar`. Se copian al
   armar el encuentro. Se extiende la prueba `girar_y_reflejar_mueven_todo_junto`.
3. [x] `validar_caminos`, dentro de `validar_geometria`.
4. [x] Amueblar respeta las casillas de los caminos.
5. [x] La clase del ladrón: `ladron: "ladron"` en `content/base/clases.ron`,
   leída por `desert-tiger-app/src/clases.rs`, y `ladron` en
   `ClasesPersonaje`. El encuentro calcula `ladron_en_el_grupo`.
6. [x] El cerrajero: la característica en `content/base/caracteristicas.ron`,
   y `cerrajero` y `fallos_forzando` en `Ficha`, llenados en `colocacion.rs`.
   Para derribar, `fuerte` y `fallos_derribando`, también en la comprobación
   de `mod.rs` que compara cada ficha con su personaje.
7. [x] `caminos_conocidos()` y `adonde_lleva()` en `conocimiento.rs`.
   `con_llave()` pasa al paso 9, junto con la cerradura que consulta. Las
   pruebas de los caminos válidos y de cuáles se conocen van con el palacio
   (paso 14), que es el primero que los anota. Commit de la etapa.

**Etapa 2. Las reglas** (§11.4 a §11.8)

8. [x] La ventana: `transicion_ventana`, `ventanas`, `ClasePaso::Ventana` en
   `terreno::pasos` y en el grafo, el intento, su resolución y
   `Suceso::Ventana`. La aspillera: `Adorno::Aspillera`, su línea en
   `content/base/adornos.ron`, `Plano::aspillera` y su uso en el fuerte.
   Prueba: la ventana deja pasar sin tirada y la aspillera no. Medir. Commit.
9. [x] Las puertas con llave: `Cerradura` con `TipoCerradura::DeGuardas` y
   `derribada` en `ClaseElemento::PuertaManual`, `Plano::cerradura`,
   `Intento::Forzar` e `Intento::Derribar`, la regla de moverse contra la
   puerta (`reglas/mod.rs`), la resolución (`puertas.rs`),
   `RechazoPuerta::ConLlave` y `RechazoPuerta::Derribada`, los tres sucesos,
   el ruido del golpe al alcance del grito (`vigilancia.rs`), el tope de
   fallos, la puerta con llave como pared en las rutas del grupo
   (`mundo/perspectiva.rs`) y el golpe en las rutas sigilosas. Prueba: la de
   la puerta con llave, en un plano chico, forzando y derribando. Medir.
   Commit.
10. [x] Trepar hasta arriba de un piso (`agarrable`). Prueba: se sube al techo
    de una casa de un piso. Medir contra el commit anterior; si empeora
    mucho, se vuelve al documento antes de seguir. Commit.
11. [x] La vista en varios niveles (forma A): `ve` sin la misma altura,
    `linea_libre_3d` y `cono` con las alturas donde alguien puede estar.
    Prueba: la de visibilidad de la forma A. Medir contra el commit anterior.
    Si el pulso medio sube menos de un 15 % en el palacio, el fuerte y el gran
    puerto, commit. Si no, se revierte, se hace la forma B (`ve_ficha` y las
    columnas vigiladas, con su prueba) y se le llevan los números al usuario.
12. [x] La alarma: verlo colgado de una pared da la alarma (`alarma_en`).
    Commit.

**Etapa 3. El palacio** (§11.12)

13. [x] Las ventanas en la fachada del primer piso, sus caminos, la
    alcantarilla de ladrón con la reja con llave y las calles principales.
14. [x] El análisis: ningún puesto fijo en el cruce de un camino de ladrón,
    salvo el carcelero. Prueba: en varias semillas el palacio tiene ventanas,
    la alcantarilla es de ladrón, su reja tiene llave y nadie queda fijo en la
    reja, salvo el carcelero en un rescate. Commit.
    *Hecho:* el recinto se guarda al construir cualquier receta, así lo ven
    también las pruebas que arman el plano directo. El canal de la cadena va
    por la fila de afuera: debajo de la escalera no se pasa. Las casillas de
    las ventanas no llevan muebles, y eso corre un poco el reparto: un
    sirviente puede trabajar en el calabozo sin prisioneros. Dos pruebas de
    reparto (`el_calabozo_se_vigila_solo_si_hay_prisioneros` y
    `el_reparto_no_depende_de_la_mision`) pasan a mirar solo a los guardias,
    que es de lo que hablan; donde empieza un sirviente depende de lo que se
    guarda, y eso sí cambia con la misión.

**Etapa 4. La IA** (§11.9 a §11.11)

15. [x] Explorar: el filtro y el orden en `busqueda` y en
    `frontera_exploracion`. Prueba: sabiendo el recinto, el grupo no entra a
    las casas y va primero a las calles principales. Commit.
16. [x] Infiltrarse: `ingreso` en `PlanLocal`; elegir entre los que puede
    pasar, descartar y terminar; `tipo_generico`; `encargo_camino`; las rutas
    sigilosas con el camino elegido, también su puerta con llave; quién abre;
    `ClaveRutas`, con su comentario corregido; `camino_a`, `metas_sigilosas` y
    `medir_avance`. Pruebas: con una semilla fija, el grupo entra al palacio
    por un camino de infiltración, sin alarma hasta estar adentro; sin ladrón
    no va a los de ladrón y con ladrón sí; ~~sin cerrajero no elige uno con
    llave~~ con cerrajero, fuerza la reja; sin él, la derriba el más apto, y
    un camino que se pasa en silencio va primero. Medir. Commit.
    *Hecho:* tres detalles que salieron al probar. Cuando la meta pasa de la
    primera casilla de la cadena a la última, el avance se mide de nuevo, como
    cuando cambia la frontera al explorar: si no, subir parecía no avanzar y
    el plan descartaba la ventana. Mientras la puerta siga cerrada, los demás
    se quedan antes del pie, que es del que abre: si no, uno lo tapaba. Y la
    cerradura cuenta para elegir cuando el grupo ya vio la reja (§11.3): antes,
    un ladrón sin cerrajero elige la alcantarilla y, al ver la reja, la
    derriba. Medido: +2 % en la media de los pulsos.
17. [x] Los registros y la narración: «X pasa por la ventana.», «X fuerza la
    cerradura.», «La cerradura no cede.», «X golpea la puerta.» y «X derriba
    la puerta.». Commit.
    *Hecho:* en el registro, cada pulso dice el camino («Camino: va a la
    ventana de los aposentos (poco vigilado) · abre Nadin · descartados:
    alcantarilla») y cada intento con su cuenta («fuerza la puerta (cerradura
    de guardas): no cede, 1 de 3»). Por qué se descartó un camino no queda
    escrito: el plan no lo guarda.
18. [ ] Prueba jugable del usuario en el palacio, con un cerrajero y sin él. Lo que haya que cambiar va
    primero a los documentos.

**Etapa 5. Las demás recetas** (§11.12)

19. [x] El gran puerto: la alcantarilla, fuera del recinto y de ladrón, con su
    reja con llave, y los dos muros. Commit.
20. [x] El fuerte: la poterna de ladrón y el tramo de muralla. Commit.
21. [x] El campamento: el foso, la loma y por detrás del corral. Una prueba
    que muestre qué pasa al caer al barranco, y su resultado anotado en el
    contrato 20, §8. Commit.
    *Hecho:* para armar las cadenas del campamento se usan las mismas reglas
    de los pasos del combate, dentro de una sola fila o columna. Por detrás
    del corral aparece en 9 de 16 semillas con foso y 5 de 16 con loma: en
    las demás hay un paso que lo ve. Caer al barranco deja atrapado (§8,
    punto 4), por eso ahí no hay caminos. En el puerto, la calle del malecón
    cuenta como calle principal (agregado mío).

**Etapa 6. El cierre**

22. [x] `medicion_pulsos` en los 33 escenarios y el banco de combate, con
    `env -u GRABAR`.
    *Hecho:* media 228 ms contra 248 del paso 14, sin empeorar. El banco
    difiere desde el pulso 0 en el primer escenario, como se esperaba (los
    mapas cambian, ver los riesgos); no se volvió a grabar sin el visto bueno
    del usuario.
23. [x] Los documentos, con tachado: el diseño de acrobacias (§4.2 y §8), el
    contrato 17 (§6.4), el contrato 15 (§4.15), el diseño de escenarios
    (§4.2, §4.4 y §6) y el README de pendientes.
24. [ ] Prueba jugable del usuario: el palacio, el gran puerto, la Fortaleza y
    un rescate en un campamento, con guerreros solos y con un ladrón.
    *Primera vuelta (2026-12-27):* con ladrón fue mejor; las ventanas del
    palacio y la huida por los techos funcionaron. Arreglado después: el
    palacio tiene techo (salvo el patio); el zanjón del campamento tiene piso
    y su camino; Emboscar usa los caminos; y el grupo recuerda las casillas
    de los caminos que conoce, lo que también arregla el tramo de muralla del
    fuerte. Falta otra vuelta.

## Verificación

- [ ] `cargo build --release` y `cargo build`.
- [ ] `cargo test --release`, sin fallas nuevas respecto de la base.
- [ ] Las pruebas de la [§10 del contrato 20](../../tecnica/acciones/20-caminos-de-infiltracion.md#10-pruebas-y-criterios-de-aceptación).
- [ ] La medición de pulsos y el banco no empeoran, cada etapa contra la
      anterior, salvo lo que se acepte para la vista.
- [ ] En el registro de una infiltración en el palacio, el grupo va a una
      ventana o a la alcantarilla, trepa, camina, fuerza o derriba la reja y
      entra sin alarma hasta estar adentro.
- [ ] Se cumplieron los controles y la definición de terminado de
      `docs/metodologia-desarrollo.md`.

## Riesgos y decisiones operativas

- **Lentitud.** Trepar hasta arriba de un piso agranda el grafo, y la vista
  en varios niveles suma trabajo a los conos. Se mide en cada etapa. Trepar
  hasta un techo pasa a la etapa de las reglas, antes del palacio, porque el
  usuario lo pidió; la vista se decide con su límite del 15 %.
- **Más difícil escabullirse.** Con la vista en varios niveles hay más
  casillas vigiladas, y puede llegar más seguido «sin paso oculto». Se mira
  en la prueba jugable.
- **Los mapas cambian.** Las ventanas del palacio, la aspillera, las rejas y
  trepar hasta un techo cambian los escenarios del banco, así que se compara
  cada etapa contra el commit anterior.
- **El grupo partido** puede dejar a alguien solo adentro. Si en la prueba
  jugable se ve mal, se vuelve al diseño.
- **Recetas sin lugar.** Si la semilla no da lugar para un camino, no se
  pone. La validación agarra las cadenas mal armadas.
- **El formato.** `rustfmt --edition 2024` archivo por archivo, nunca
  `cargo fmt`. No se formatean `desert-tiger-app/src/contenido.rs` ni
  `desert-tiger-app/src/lib.rs`, y se revierten los archivos que rustfmt
  toque sin querer.

Esta sección no puede crear reglas de juego ni decisiones técnicas. Si durante
la ejecución aparece una, se actualiza y aprueba primero su documento canónico;
el plan solo registra el enlace y el efecto sobre el trabajo.

## Resultado de la implementación

> Completar antes de mover a `completados/`.

- Fecha de finalización: <AAAA-MM-DD>
- Resultado: <qué quedó implementado>
- Verificaciones ejecutadas: <resultado y comandos relevantes>
- Desviaciones respecto del plan: <ninguna o explicación>
- Trabajo posterior: la segunda entrega del catálogo, en un plan nuevo.
