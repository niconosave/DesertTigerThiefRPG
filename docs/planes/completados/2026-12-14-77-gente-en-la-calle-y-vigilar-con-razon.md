# Plan: gente en la calle y vigilar con razón

| Campo | Valor |
|---|---|
| ID | PLAN-2026-077 |
| Estado | En curso: propuesta aprobada el 2026-12-14 |
| Creado | 2026-12-14 |
| Actualizado | 2026-12-14 |

## Resultado buscado

Las calles tienen gente: vecinos, vendedores, aguateros o pescadores, que
andan por ahí o se quedan en un lugar. La guardia de quien gobierna el
lugar patrulla de a dos. Nadie desconfía de alguien solo por verlo pasar:
al ver al grupo, solo da la alarma quien tiene una razón, sea porque el
grupo está donde no debería o porque lo conocen como enemigo. Lo que
siempre alarma son los actos: un golpe, alguien herido, un robo, abrir un
encierro.

La gente que ve violencia grita y huye, y su grito avisa a los guardias.
La guardia de la ciudad acude a la pelea. En la calle, sin razón, el grupo
entra como cualquiera que pasa y el ataque empieza con su primer golpe. En
el gran puerto hay trabajadores que dan la alarma, y en el fuerte, soldados
fuera de guardia que pelean cuando se enteran.

## Referencias

- Hoja de ruta, etapa 14: [generacion-de-escenarios.md](../generacion-de-escenarios.md#14-gente-en-la-calle-y-vigilar-con-razón).
- Diseño: 3.5 ter, «La gente de la calle», y 3.5 quater, «Vigilar con
  razón».
- Contrato 15, 4.16, «Gente en la calle y vigilar con razón».
- Contrato 14: «la alarma se da gritando» y «Sin paso oculto».
- Absorbe el PLAN-2026-078, que no se llega a crear.

## Decisiones del usuario (2026-12-14)

- **Orden de los planes:** 077, 080, 079 y 076. Los pasos 10 y 11 del 075
  y las pruebas que hoy fallan quedan para después.
- **El 077 y el 078 van juntos en este plan.** No se puede probar la
  vigilancia con razón sin gente en la calle ni guardia de la ciudad.
- **Primero la gente:** primero la gente y la guardia de la ciudad, que no
  dan la alarma por ver pasar al grupo. Después, la regla de las razones
  para todos.
- **Documentación primero;** el código, cuando la apruebe.

## Alcance

### Incluido

- **La gente de la calle:** genéricos con oficio en las calles de los dos
  barrios, también en las que están frente al palacio y al gran puerto.
  Se definen cuántos son, dónde están y qué hacen. Los oficios y sus nombres
  son contenido.
- **La guardia de la ciudad:** genéricos de quien gobierna el lugar o un
  lugar que lo abarca. Patrullan de a dos y capturan en nombre del
  gobernante.
- **Ver un acto alarma a cualquiera:** un golpe, una herida, un robo o una
  liberación.
- **Al enterarse:** la gente grita y huye, y la guardia de la ciudad va a
  la pelea.
- **Las razones 1 a 3 para todos.** Lo que el grupo sabe de ellas decide
  de quién se esconde y si entra abiertamente.
- **El gran puerto y el fuerte:** trabajadores en el gran puerto y
  soldados fuera de guardia en el fuerte.
- **App y terminal:** nombres, letra en el tablero y comentario.

### No incluido

- Criminales buscados, la razón 4: va en el PLAN-2026-079.
- La hora del día y los que duermen: van en el PLAN-2026-080. Hasta
  entonces, todo pasa a pleno día.
- Disfraces y apariencias, y sospechar por lo que se ve (un arma en la
  mano).
- La IA de la gente: quedarse mirando, hacer justicia por mano propia, ir a
  buscar a la guardia, reconocer al grupo después.
- Gente adentro de las casas.
- La lentitud del combate: se mide, pero no se arregla en este plan.

## Precondiciones

- El PLAN-2026-075 implementado hasta el paso 9b. Falta el commit; sus
  pasos 10 y 11 quedan postergados.
- El usuario aprobó la propuesta: el contrato 15, 4.16, y lo que el diseño
  marca «a confirmar».
- Para ver a la guardia de la ciudad en la prueba jugable, alguien tiene
  que gobernar el lugar o uno que lo abarque. Hoy solo gobiernan Zahrim en
  Zarabad y Miraz en Nuris.

## Pasos

1. [x] Documentación: diseño (3.5 ter y quater), contrato 15 (4.16), hoja de
   ruta, índice de pendientes y este plan.
2. [x] Revisión de la propuesta por el usuario: aprobada el 2026-12-14, sin
   cambios. No se agregan gobernantes: se prueba en Zarabad y Nuris; más
   adelante toda ciudad grande tendrá quien la gobierne.
3. [ ] **Paso 1, la gente y la guardia de la ciudad** (contrato, 4.16.1):
   - 3a. [x] Participantes: las clases nuevas, cuántos hay de cada una, el
     gobernante y el orden de descarte.
   - 3b. [x] Dónde: los espacios públicos, de dónde sale cada persona,
     cuáles caminan y cuáles se quedan, y las rondas de las parejas.
   - 3c. [x] Reacciones:
     - ver un acto alarma;
     - la gente no da la alarma por ver al grupo y huye cuando se entera;
     - la guardia de la ciudad acude;
     - quien no se enteró sigue su rutina;
     - se avisa solo a los que pelean por el jefe;
     - la captura se hace en nombre del gobernante.
   - 3d. [x] Nombres: el contenido `gente.ron`, la letra en el tablero y el
     comentario.
   - 3e. [x] Pruebas críticas (contrato, 4.16, «Estado tras el paso 1»).
   - 3f. [x] Prueba jugable del usuario (2026-12-14): funcionó, en la Costa
     Ámbar (gente) y en Nuris (guardia de la ciudad). Antes, la gente
     empezaba en los bordes del tablero y no se veía: se corrigió.
4. [x] **Paso 2, vigilar con razón** (contrato, 4.16.2):
   - 4a. [x] Las razones de identidad (2 y 3) y los lugares privados (razón
     1).
   - 4b. [x] Al ver al grupo, o al oír su pisada, da la alarma solo quien
     tiene razón. El grupo prevé solo esa vigilancia.
   - 4c. [x] El plan inicial: sin razón, el grupo entra abiertamente.
   - 4d. [x] Pruebas críticas (contrato, 4.16, «Estado tras el paso 2») y
     prueba jugable del usuario (2026-12-15): funcionó, robó la copa.
5. [x] **Paso 3, el gran puerto y el fuerte** (contrato, 4.16.3):
   trabajadores y soldados fuera de guardia.
   - 5a. [x] Trabajadores y soldados, con sus tareas (contrato, 4.16,
     «Estado tras el paso 3»).
   - 5b. [x] Prueba crítica: `trabajan_en_el_puerto_y_en_el_fuerte_y_ven_al_grupo`.
   - 5c. [x] Prueba jugable del usuario (2026-12-15): funcionó.
6. [x] Cierre:
   - el contrato pasa a describir lo implementado;
   - se actualiza la hoja de ruta;
   - el plan pasa a `completados/`.

## Verificación

- [x] `cargo test` en el core y la app sin fallas nuevas. Hoy fallan, desde
      antes de este plan, 7 pruebas en el core, 1 en la app y 39 en la
      terminal.
- [x] `cargo clippy` sin advertencias nuevas.
- [x] Los dos binarios rearmados.
- [x] La prueba jugable de cada paso, hecha por el usuario.
- [x] Se cumplieron los controles y la definición de terminado de
      `docs/metodologia-desarrollo.md`.

## Riesgos y decisiones operativas

- **Más fichas hacen más lento el combate** (ver la lentitud del combate,
  pendiente). La gente es poca y es la primera que se descarta. El tiempo
  por pulso se mide con el diagnóstico que ya existe.
- **La gente en las callejuelas puede trabar el paso.** El diseño lo busca
  («una calle con gente puede trabar el paso»), pero también puede trabar a
  la IA, como pasó con la escolta. Se mira en la prueba jugable.
- **Entrar abiertamente es nuevo para la IA del grupo:** `Asaltar` con
  guardias que todavía no se enteraron. Puede pedir ajustes. No se
  persiguen problemas de IA ajenos al plan.
- **Las parejas de la guardia de la ciudad** caminan juntas por calles
  angostas: el segundo cede su casilla, como hoy entre compañeros. Si se
  traban, se rediseña la pareja; no se emparcha.
- **Las pruebas que hoy fallan pueden tapar fallas nuevas:** se compara con
  la lista de antes.

Esta sección no puede crear reglas de juego ni decisiones técnicas. Si durante
la ejecución aparece una, se actualiza y aprueba primero su documento canónico;
el plan solo registra el enlace y el efecto sobre el trabajo.

- **Deuda técnica (2026-12-15).** El grupo se esconde de los civiles
  aunque no haya nadie que pelee. Queda registrada en el contrato 15,
  sección 9.

## Resultado de la implementación

- Fecha de finalización: 2026-12-15
- Resultado: gente en la calle con su oficio, la guardia de la ciudad de a
  dos cuando alguien gobierna, trabajadores en el gran puerto y soldados
  fuera de guardia en el fuerte. Vigilar con razón: en lo público solo
  alarma quien desconfía del grupo; en lo privado, todos. Los actos (un
  golpe, una herida) alarman a quien los ve.
- Verificaciones ejecutadas: `cargo test --release` en el core (254 pasan,
  las 7 de antes fallan) y en la app (solo falla la de acampar, de antes);
  `cargo clippy` sin avisos nuevos en el core; binarios rearmados; prueba
  jugable de los tres pasos, hecha por el usuario.
- Desviaciones respecto del plan: las registradas en el contrato 15, 4.16,
  «Estado tras el paso 1, 2 y 3». Se corrigió además que el plan `Vigilar`
  dejara quietos a los civiles cuando ninguno pelea.
- Trabajo posterior: la deuda técnica de esconderse de los civiles
  (contrato 15, sección 9). Siguen los PLAN-2026-080, 079 y 076.
