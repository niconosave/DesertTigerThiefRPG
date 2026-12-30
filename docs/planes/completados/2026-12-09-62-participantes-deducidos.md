# Plan: participantes deducidos y disciplina

| Campo | Valor |
|---|---|
| ID | PLAN-2026-062 |
| Estado | Completado |
| Creado | 2026-12-09 |
| Actualizado | 2026-12-09 |

## Resultado buscado

Quién defiende un lugar sale del mundo: del responsable de la misión y de sus
relaciones (`GuardiaDe`, `Sirviente`). Desaparece `encounters.ron`. Lo que se
puede atacar, rescatar o robar sale de `misiones_posibles`, sin listas
escritas a mano. Los defensores sin disciplina se distraen y dejan huecos.
Es la etapa 4 de la [hoja de ruta](../generacion-de-escenarios.md).

Para el jugador:

- Se puede atacar a cualquiera que esté en el lugar, rescatar a cualquier
  prisionero o esclavo y robar cualquier tesoro, sin que el contenido lo
  anuncie aparte.
- Un sirviente que sabe pelear (`guerrero` o `navegante`) puede estar o no
  ese día: Dahran defiende a Zahrim una de cada dos veces.
- Los bandidos de Kazir miran para otro lado o se apartan de su puesto un
  buen rato (`~`): es la oportunidad de pasar. La guardia del palacio no.
- Cada uno empieza en el lugar de su papel: el jefe en el lugar de honor, el
  grupo junto a la entrada, los defensores en sus puestos.

## Referencias

- [Contrato 15](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md):
  - [4.1, misión y responsable](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md#41-misión-y-situación)
    (`misiones_posibles`);
  - [4.7, participantes](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md#47-participantes);
  - [4.8, colocación](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md#48-colocación)
    (termina lo transitorio);
  - [4.9, `generar`](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md#49-encuentrogenerar)
    (sin el parámetro de defensores);
  - [4.10](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md#410-cambios-en-encuentro)
    (`lider_defensores` es el jefe);
  - [4.11, app](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md#411-integración-en-la-app);
  - [4.13, disciplina](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md#413-disciplina);
  - [5, contenido](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md#5-contenido);
  - [8.1, 8.2 y 8.4](../../tecnica/acciones/15-generacion-de-escenarios-por-tipo.md#8-pruebas-y-aceptación).
- [Contrato 14, sección 8, «Sin paso oculto»](../../tecnica/acciones/14-planes-con-logica-propia-y-decisiones.md):
  la espera depende de la disciplina.
- Diseño: [3.5 Participantes y disciplina](../../diseno/encuentros-generacion-de-escenarios.md#35-participantes),
  [3.6 Colocación](../../diseno/encuentros-generacion-de-escenarios.md#36-colocación).
- Plan anterior: [PLAN-2026-061](./2026-12-09-61-vigilancia-sacada-del-terreno.md).

## Alcance

### Incluido

- Core: `misiones_posibles` (4.1).
- Core: `generacion/participantes.rs` con `Papel`, `Participante`,
  `deducir_participantes` y las reglas `es_responsable`, `es_guardia` y
  `es_sirviente` (4.7).
- Core: `TipoRelacion::GuardiaDe`.
- Core: colocación por papel (4.8): el grupo junto a la entrada, el cautivo en
  el lugar resguardado, el jefe en el lugar de honor y los defensores cerca
  del jefe hasta que `apostar` los lleva a sus puestos.
- Core: `generar` sin el parámetro de defensores; los deduce.
- Core: disciplina (4.13): `Ficha::disciplinado`, distracciones en
  `vigilar`, previsión del grupo, `Suceso::Distraccion` y la espera de
  «sin paso oculto».
- App: `objetivos`, `objetivos_rescate` y `objetivos_objeto` salen de
  `misiones_posibles`; `crear_ataque_local` ya no busca defensores; se borran
  `encounters.ron`, `ConfigEncuentros` y su carga (4.11).
- App: `GuardiaDe` en el DTO, la conversión, el error de extremos y las
  etiquetas de la ficha (5.2).
- Contenido: 5.4 (`GuardiaDe`, `guerrero`, `disciplinado`).
- Terminal: la marca `~` del distraído.

### No incluido

- Los presentes: se deducen pero no se agregan al encuentro (etapa 6).
- Recetas nuevas, campamento abierto y palacio no lineal (etapa 5).
- Los textos de presentación por terreno y asentamiento y `VistaEncuentro`
  con `tipo` (4.11): siguen como están hasta que existan las recetas nuevas.

## Precondiciones

- Etapas 2 y 3 en el commit `9e40f8a`; su prueba manual sigue pendiente.
- Reglas de la disciplina acordadas con el usuario (2026-12-09): distracciones
  de 5 a 8 pulsos mirando a otro lado, o apartarse un buen rato y volver; con
  una marca en pantalla.

## Pasos

1. [x] `GuardiaDe` en el core y la app; `guerrero` y `disciplinado` en
       `caracteristicas.ron`; contenido de 5.4.
2. [x] `misiones_posibles` y sus pruebas (8.1).
3. [x] `deducir_participantes` con sus reglas, el sorteo y el límite de 32;
       pruebas de cada regla con una fuente fija (8.1).
4. [x] Colocación por papel; `generar` sin defensores; `lider_defensores`
       es el jefe. Pruebas de propiedades (8.2) con los participantes
       deducidos.
5. [x] App: misiones y ataque desde el mundo; borrar `encounters.ron` y su
       carga; las pruebas de la app que usaban la lista (8.4).
6. [x] Disciplina: ficha, distracciones, previsión, suceso, espera; marca en
       la terminal; pruebas de 4.13. El mundo de prueba de los combates da
       `disciplinado` a los defensores para no cambiar las pruebas exactas.
7. [x] Barrido de escenarios (8.5) y combates contra Kazir: comparar con la
       etapa 3.
8. [x] Documentos: estado tras la etapa 4 en el contrato, la hoja de ruta y
       los pendientes.

## Verificación

- [x] `cargo test -p desert-tiger-core`, `-p desert-tiger-app` y
      `-p desert-tiger-terminal` sin fallas nuevas.
- [x] Las misiones del contenido base de 8.4 (matar a Miraz, Zahrim, Kazir y
      Gorun; rescatar a Tamin; robar la copa) siguen disponibles.
- [x] Un contenido de prueba con un actor y un tesoro nuevos se puede atacar
      y robar sin tocar código.
- [x] `cargo clippy --all-targets` sin advertencias nuevas y `cargo fmt`.
- [x] Prueba manual del usuario (probada por el usuario el 2026-12-09 hasta donde da el reparto actual; no encontró problemas salvo el rescate de una esclava (Rima), corregido en PLAN-2026-062) (8.6): bandidos que se distraen en el
      campamento de Kazir; la guardia del palacio no.
- [x] Se cumplieron los controles y la definición de terminado de
      `docs/metodologia-desarrollo.md`.

## Riesgos y decisiones operativas

- **Más misiones de las que había.** `Matar` admite a cualquier actor del
  lugar (4.1). Es lo acordado en el contrato; si la lista del jugador queda
  larga, se revisa en la prueba manual.
- **Dahran ya no está siempre.** Sale una de cada dos veces (`Sirviente`
  `navegante`). Las pruebas que lo esperaban usan una fuente fija.
- **Azar de las pruebas.** Las distracciones sacan del azar; por eso los
  defensores de las pruebas exactas son disciplinados.

Esta sección no puede crear reglas de juego ni decisiones técnicas. Si durante
la ejecución aparece una, se actualiza y aprueba primero su documento canónico;
el plan solo registra el enlace y el efecto sobre el trabajo.

## Resultado de la implementación

- Fecha de finalización: 2026-12-09.
- Resultado: los defensores salen de las relaciones (`GuardiaDe`,
  `Sirviente`) con `deducir_participantes`; las misiones, de
  `misiones_posibles`; se borraron `encounters.ron`, `ConfigEncuentros` y su
  carga. Cada ficha empieza en el lugar de su papel. Los guardias sin
  disciplina miran a otro lado o se apartan hacia adentro y vuelven (`~` en la
  terminal); el grupo cuenta con lo mínimo de cada distracción y espera más
  (30 pulsos, o dos vueltas) si alguno de los que ve no tiene disciplina.
- Verificaciones ejecutadas:
  - `cargo test -p desert-tiger-core`: pasa todo salvo
    `recorrer_todos_los_medios_sin_desfase` (previa). Pruebas nuevas de la
    disciplina: mira a otro lado y vuelve, se aparta y vuelve, solo los
    indisciplinados sacan del azar, el grupo ve el hueco y cruza por él (y
    sin el hueco espera escondido), la espera con y sin indisciplinados; y
    del reparto de casillas en un cruce.
  - `cargo test -p desert-tiger-app`: pasa todo, con la prueba nueva del
    actor y el tesoro nuevos agregados solo como contenido.
  - `cargo test -p desert-tiger-terminal`: solo las 39 fallas previas.
  - `cargo clippy --all-targets`: sin advertencias nuevas; `cargo fmt`.
  - Barrido de infiltraciones (`diagnostico_barrido_infiltraciones`, prueba
    ignorada): robo, robo con cinco guardias y rescate, 6 semillas, eligiendo
    cargar, a la carrera o defenderse, con guardias disciplinados y sin
    disciplina: los 108 casos terminan. Con disciplina, los resultados son
    los mismos que antes de la disciplina.
  - Combates contra Kazir (8 semillas): todos terminan; 4 éxitos, 2
    retiradas y 2 capturas, como en la etapa 3. Los bandidos se distraen de 1
    a 9 veces por combate. En 5 el grupo llega al mirador sin ser visto; en
    3 lo descubre la ronda de Sufan, que todavía no conocía, mientras cambia
    de mirador porque Kazir se apartó.
- Problemas encontrados:
  - **El grupo cruzaba a la vista sin paso oculto.** Si todo camino pasaba
    por una mirada, la ruta sigilosa lo tomaba igual. **Resuelto:** el primer
    paso no entra en la vista ni abre una puerta que un guardia conocido
    oiría, si pueden quedarse escondidos (contrato 14, 8).
  - **«Siempre» borrado por un distraído.** Lo que se vigila más allá del
    horizonte se calculaba como lo vigilado en todo el horizonte; un
    distraído al empezar lo borraba. **Resuelto:** se mide de vuelta en la
    rutina; el mirador y la línea están a salvo si nadie los vigila en una
    vuelta entera (contrato 14, 8).
  - **Esperar contaba como atasco.** Con 30 pulsos de espera, la red de
    seguridad de 8 pulsos sin progreso cortaba antes. **Resuelto:** esperar la
    oportunidad es progreso (contratos 13, 6 y 14, 8).
  - **Guardias trabados entre ellos.** Dos que querían cruzarse perdían el
    cruce porque un tercero de más prioridad pedía la misma casilla.
    **Resuelto** en la resolución del movimiento (contrato 13, 3).
  - **Los que se apartaban salían al encuentro del grupo.** En Kazir, la
    distracción jugaba en contra: 0 éxitos de 8. **Resuelto:** se apartan
    hacia adentro (contrato 15, 4.13).
  - **La sangre del último pulso no quedaba en el piso** si el encuentro
    terminaba con una herida (fallaba la prueba de la sangre). **Resuelto:**
    el cuadro final va después del impacto, y el estado del ataque guarda la
    sangre al mostrarse el cuadro de movimiento.
  - **Rescatar a un esclavo rompía la sesión** (prueba del usuario, Rima en
    Zarabad): `misiones_posibles` ofrecía el rescate, pero `ConfirmarRescate`
    solo liberaba prisioneros y el lote del mundo fallaba con
    `EstadoGrupoInconsistente`. **Resuelto:** libera también de `EsclavoDe`
    (contrato 11); pruebas en el núcleo y de punta a punta con Rima.
  - **Empate a ciegas (abierto).** En el robo con cinco guardias sin
    disciplina, a veces el grupo «se hace fuerte» y los guardias defienden
    fuera de su vista: nadie da el primer paso y no se ofrece el empate
    porque el grupo no los ve. Salió en 2 de 54 casos en una medición
    intermedia y no en la final. Queda para decidir con el usuario.
- Desviaciones respecto del plan: las correcciones de arriba tocan los
  contratos 13 y 14 además del 15.
- Trabajo posterior: el empate a ciegas, para decidir con el usuario;
  etapa 5. La prueba manual tuvo poco que probar con los personajes que hay:
  más contenido ayudaría a probar las misiones nuevas.
