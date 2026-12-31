use super::{
    contenido::{Catalogo, Control, Definicion, Modo, Observacion, Paso},
    lua::{Respuesta, TipoPrograma},
    relato::{Bloque, Cuando, Estado, Memoria, Parada, Pelea},
};
use crate::contenido::CatalogoClaves;
use desert_tiger_core::acciones::intervenciones::{ClasePunto, ContextoIntervencion};
use desert_tiger_core::azar::FuenteAzar;
use desert_tiger_core::{Fecha, IdColectivo, IdLugar, InstanteAccion, Mundo};
use std::collections::{BTreeSet, VecDeque};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IdPresentacionEvento(u64);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpcionEvento {
    pub id: IdOpcionEvento,
    pub clave: String,
    pub texto: String,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IdOpcionEvento(usize);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VistaEvento {
    pub hablante: Option<desert_tiger_core::IdActor>,
    pub momento: usize,
    pub total_momentos: usize,
    pendientes: VecDeque<super::lua::Momento>,
    opciones_finales: Vec<OpcionEvento>,
    pub id: IdPresentacionEvento,
    pub evento: String,
    pub paso: String,
    pub titulo: String,
    pub texto: String,
    /// El fondo y la ropa de este momento.
    pub decorado: super::Decorado,
    pub detalle: Option<String>,
    pub ilustracion: Option<String>,
    pub expresion: Option<String>,
    pub opciones: Vec<OpcionEvento>,
    pub lugar: IdLugar,
    pub fecha: Fecha,
    pub fecha_suceso: Option<Fecha>,
}
impl VistaEvento {
    /// Una pregunta del juego, que no sale de ningún archivo.
    pub(crate) fn pregunta(
        id: IdPresentacionEvento,
        titulo: &str,
        texto: String,
        opciones: Vec<String>,
        (lugar, fecha): (IdLugar, Fecha),
    ) -> Self {
        Self {
            hablante: None,
            momento: 0,
            total_momentos: 1,
            pendientes: VecDeque::new(),
            opciones_finales: vec![],
            id,
            evento: String::new(),
            paso: titulo.to_owned(),
            titulo: titulo.to_owned(),
            texto,
            decorado: super::Decorado::default(),
            detalle: None,
            ilustracion: None,
            expresion: None,
            opciones: opciones
                .into_iter()
                .enumerate()
                .map(|(i, texto)| OpcionEvento {
                    id: IdOpcionEvento(i),
                    clave: i.to_string(),
                    texto,
                })
                .collect(),
            lugar,
            fecha,
            fecha_suceso: None,
        }
    }
}
impl IdOpcionEvento {
    pub(crate) fn numero(self) -> usize {
        self.0
    }
}
#[derive(Clone, Default)]
pub struct Coordinador {
    pub encuentro: Option<(desert_tiger_core::encuentros::Encuentro, String)>,
    terminados: BTreeSet<String>,
    activo: Option<(String, String)>,
    cola: VecDeque<String>,
    pub contexto: Option<ContextoIntervencion>,
    pub vista: Option<VistaEvento>,
    ordinal: u64,
    sustituir: bool,
    interrumpir: bool,
    agenda: bool,
    candidatos: VecDeque<String>,
    observado: bool,
    fecha_suceso: Option<Fecha>,
    pub actividades: BTreeSet<IdColectivo>,
    pub posiciones_observadas: Vec<IdLugar>,
    futuras: Vec<IdColectivo>,
    indice_punto: usize,
    /// Lo que recuerdan los eventos escritos como un cuento, y por dónde va el
    /// que está abierto.
    memoria: Memoria,
    relato: Option<Estado>,
    pub cronica: crate::cronica::Cronica,
    /// El combate que el relato espera.
    pelea: Option<Pelea>,
    /// Los que se repiten, una sola vez por momento.
    repetidos: BTreeSet<String>,
    /// La acción la hace otro: solo cuentan los eventos que esperan una acción.
    pub ajena: bool,
    /// Si en este momento ya se miró quién cayó herido o preso.
    mirado: bool,
}
pub enum Salida {
    Pendiente,
    Vista(Box<VistaEvento>),
    /// El evento sigue con `combate_terminado`.
    Combate(Pelea),
    Fin {
        omitir: bool,
        interrumpir: bool,
    },
}
fn observar(e: &Definicion, m: &Mundo, c: &CatalogoClaves) -> bool {
    match &e.observacion {
        Observacion::DelPunto | Observacion::Predeterminada => true,
        Observacion::Silenciosa => false,
        Observacion::Local { lugar } => c.lugar_por_clave(lugar) == Some(m.ubicacion_grupo()),
        Observacion::EnColectivo { colectivo } => {
            c.colectivo_por_clave(colectivo) == m.colectivo_de(m.actor_jugador())
        }
    }
}
fn sede(e: &Definicion, m: &Mundo, c: &CatalogoClaves) -> Option<IdLugar> {
    match &e.observacion {
        Observacion::Local { lugar } => c.lugar_por_clave(lugar),
        Observacion::EnColectivo { colectivo } => c
            .colectivo_por_clave(colectivo)
            .and_then(|id| m.colectivo(id))
            .map(|c| c.lugar()),
        _ => None,
    }
}
fn coincide(
    e: &Definicion,
    m: &Mundo,
    c: &CatalogoClaves,
    ctx: &ContextoIntervencion,
    fecha: Option<Fecha>,
    futuras: &[IdColectivo],
    local: Option<&(desert_tiger_core::encuentros::Encuentro, String)>,
) -> Result<bool, String> {
    if e.filtros
        .actor
        .as_ref()
        .is_some_and(|s| c.actor_por_clave(s) != Some(ctx.actor))
        || e.filtros
            .lugar
            .as_ref()
            .is_some_and(|s| c.lugar_por_clave(s) != Some(ctx.lugar))
    {
        return Ok(false);
    }
    if let Some(o) = &e.filtros.objetivo
        && Some(o.resolver(c)?) != ctx.objetivo
    {
        return Ok(false);
    }
    match e.condicion.ejecutar_en_encuentro(
        TipoPrograma::Condicion,
        m,
        c,
        ctx,
        (fecha, futuras, sede(e, m, c), observar(e, m, c)),
        local,
    )? {
        Respuesta::Condicion(b) => Ok(b),
        _ => Err("retorno condición inválido".into()),
    }
}
impl Coordinador {
    pub fn abrir(&mut self, ctx: ContextoIntervencion) -> Result<(), String> {
        if self.contexto.is_some() {
            return Err("punto narrativo ya abierto".into());
        }
        self.contexto = Some(ctx);
        self.agenda = false;
        self.indice_punto = 0;
        self.repetidos.clear();
        self.mirado = false;
        self.sustituir = false;
        self.interrumpir = false;
        Ok(())
    }
    /// Si ese día algún motivo está suelto. Sin ninguno, no hace falta abrir
    /// el momento.
    pub fn hay_motivos(&mut self, cat: &Catalogo, mundo: &Mundo, dia: Fecha) -> bool {
        self.memoria.dia = Some(dia);
        let hay = cat.indice.get(&ClasePunto::Motivos).is_some_and(|ids| {
            ids.iter().any(|k| {
                !self.terminados.contains(k)
                    && cat.eventos[k]
                        .relato
                        .as_ref()
                        .is_some_and(|b| b.soltar(k, mundo, &self.memoria, &cat.nombres).is_some())
            })
        });
        self.memoria.dia = None;
        hay
    }
    /// Si algún evento espera lo que otros hacen en ese momento.
    pub fn escucha(cat: &Catalogo, clase: ClasePunto) -> bool {
        cat.indice.get(&clase).is_some_and(|ids| {
            ids.iter().any(|k| {
                let e = &cat.eventos[k];
                matches!(&e.relato, Some(b) if matches!(b.cuando, Cuando::Accion(_)))
            })
        })
    }
    /// Las citas de un día.
    pub fn abrir_fecha(
        &mut self,
        ctx: ContextoIntervencion,
        dia: Fecha,
        cat: &Catalogo,
    ) -> Result<(), String> {
        self.abrir(ctx)?;
        self.agenda = true;
        self.candidatos = cat
            .fechas
            .get(&dia)
            .into_iter()
            .flat_map(|ids| ids.iter().cloned())
            .collect();
        self.candidatos.retain(|k| !self.terminados.contains(k));
        Ok(())
    }
    pub fn futuras(
        &self,
        cat: &Catalogo,
        c: &CatalogoClaves,
        ahora: InstanteAccion,
    ) -> Vec<IdColectivo> {
        cat.fechas
            .range((
                std::ops::Bound::Excluded(ahora.fecha),
                std::ops::Bound::Unbounded,
            ))
            .flat_map(|(_, ids)| ids)
            .filter(|k| !self.terminados.contains(*k))
            .filter_map(|k| match &cat.eventos[k].observacion {
                Observacion::EnColectivo { colectivo } => c.colectivo_por_clave(colectivo),
                _ => None,
            })
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    }
    pub fn responder(
        &mut self,
        id: IdPresentacionEvento,
        opcion: Option<IdOpcionEvento>,
        cat: &Catalogo,
    ) -> Result<(), String> {
        let v = self
            .vista
            .as_ref()
            .filter(|v| v.id == id)
            .ok_or("presentación de evento vencida")?;
        if !v.pendientes.is_empty() {
            if opcion.is_some() {
                return Err("opciones disponibles solo al final de la viñeta".into());
            }
            let mut vista = v.clone();
            let momento = vista.pendientes.pop_front().ok_or("momento ausente")?;
            let ordinal = self.ordinal.checked_add(1).ok_or("IDs agotados")?;
            vista.id = IdPresentacionEvento(ordinal);
            vista.momento += 1;
            vista.hablante = momento.actor;
            vista.texto = momento.texto;
            vista.decorado = momento.decorado;
            if vista.pendientes.is_empty() {
                vista.opciones = std::mem::take(&mut vista.opciones_finales);
            }
            self.ordinal = ordinal;
            self.vista = Some(vista);
            return Ok(());
        }
        let e = cat.eventos.get(&v.evento).ok_or("evento ausente")?;
        if let Some(bloque) = &e.relato {
            let estado = self.relato.as_mut().ok_or("relato ausente")?;
            match (opcion, v.opciones.is_empty()) {
                (None, true) => {}
                (Some(i), false) if v.opciones.iter().any(|o| o.id == i) => {
                    bloque.elegir(estado, i.0)?;
                }
                _ => return Err("opción de evento inválida".into()),
            }
            self.vista = None;
            return Ok(());
        }
        let Paso::Vigneta {
            opciones,
            siguiente,
            ..
        } = e.paso(&v.paso)?
        else {
            return Err("paso no es viñeta".into());
        };
        let siguiente = if opciones.is_empty() {
            if opcion.is_some() {
                return Err("viñeta sin opciones".into());
            }
            siguiente.clone().ok_or("destino ausente")?
        } else {
            opcion
                .and_then(|i| opciones.get(i.0))
                .ok_or("opción de evento inválida")?
                .siguiente
                .clone()
        };
        self.activo = Some((v.evento.clone(), siguiente));
        self.vista = None;
        Ok(())
    }
    fn preparar_vista(
        &self,
        e: &Definicion,
        paso: &str,
        m: &Mundo,
        c: &CatalogoClaves,
    ) -> Result<Option<VistaEvento>, String> {
        if !self.observado {
            return Ok(None);
        }
        let Paso::Vigneta {
            presentacion,
            opciones,
            ilustracion,
            expresion,
            ..
        } = e.paso(paso)?
        else {
            return Ok(None);
        };
        let ctx = self.contexto.as_ref().ok_or("contexto ausente")?;
        let Respuesta::Presentacion(p) = presentacion.ejecutar_en_encuentro(
            TipoPrograma::Presentacion,
            m,
            c,
            ctx,
            (
                self.fecha_suceso,
                &self.futuras,
                sede(e, m, c),
                self.observado,
            ),
            self.encuentro.as_ref(),
        )?
        else {
            return Err("presentación inválida".into());
        };
        let mut momentos: VecDeque<_> = p.momentos.into();
        let total_momentos = momentos.len();
        let primero = momentos.pop_front().ok_or("presentación vacía")?;
        let opciones_finales: Vec<_> = opciones
            .iter()
            .enumerate()
            .map(|(i, o)| OpcionEvento {
                id: IdOpcionEvento(i),
                clave: o.clave.clone(),
                texto: o.texto.clone(),
            })
            .collect();
        Ok(Some(VistaEvento {
            hablante: primero.actor,
            momento: 0,
            total_momentos,
            opciones: if momentos.is_empty() {
                opciones_finales.clone()
            } else {
                vec![]
            },
            pendientes: momentos,
            opciones_finales,
            id: IdPresentacionEvento(self.ordinal.checked_add(1).ok_or("IDs agotados")?),
            evento: e.clave.clone(),
            paso: paso.into(),
            titulo: p.titulo,
            texto: primero.texto,
            decorado: primero.decorado,
            detalle: p.detalle,
            ilustracion: ilustracion.clone(),
            expresion: expresion.clone(),
            lugar: m.ubicacion_grupo(),
            fecha: ctx.instante.fecha,
            fecha_suceso: self.fecha_suceso,
        }))
    }
    /// El número de una presentación nueva.
    pub(crate) fn nueva_presentacion(&mut self) -> Result<IdPresentacionEvento, String> {
        self.ordinal = self.ordinal.checked_add(1).ok_or("IDs agotados")?;
        Ok(IdPresentacionEvento(self.ordinal))
    }
    /// Cómo terminó la partida, si un evento la terminó.
    pub fn desenlace(&self) -> Option<&super::relato::Desenlace> {
        self.memoria.desenlace.as_ref()
    }
    /// El combate que esperaba el evento abierto ya se definió.
    pub fn combate_terminado(&mut self, gano: bool, cat: &Catalogo) -> Result<(), String> {
        self.pelea
            .take()
            .ok_or("ningún evento esperaba un combate")?;
        let (k, _) = self.activo.as_ref().ok_or("evento ausente")?;
        let bloque = cat
            .eventos
            .get(k)
            .and_then(|e| e.relato.as_ref())
            .ok_or("evento ausente")?;
        bloque.pelear(self.relato.as_mut().ok_or("relato ausente")?, gano)
    }
    pub fn conducir(
        &mut self,
        mundo: &mut Mundo,
        c: &CatalogoClaves,
        cat: &Catalogo,
        azar: &mut dyn FuenteAzar,
        validar: impl Fn(&Mundo, bool) -> Result<(), String>,
    ) -> Result<Salida, String> {
        self.futuras = self.futuras(
            cat,
            c,
            self.contexto.as_ref().ok_or("sin contexto")?.instante,
        );
        // La crónica no se copia en cada paso.
        let mut cronica = std::mem::take(&mut self.cronica);
        let salida = self.conducir_anotando(&mut cronica, mundo, c, cat, azar, validar);
        self.cronica = cronica;
        salida
    }
    fn conducir_anotando(
        &mut self,
        cronica: &mut crate::cronica::Cronica,
        mundo: &mut Mundo,
        c: &CatalogoClaves,
        cat: &Catalogo,
        azar: &mut dyn FuenteAzar,
        validar: impl Fn(&Mundo, bool) -> Result<(), String>,
    ) -> Result<Salida, String> {
        let ctx = self.contexto.as_ref().ok_or("sin contexto")?;
        let hoy = ctx.instante.fecha;
        let llego = matches!(
            ctx.clase,
            ClasePunto::AccionTerminada | ClasePunto::FaseNpcTerminada | ClasePunto::Disponible
        );
        cronica.observar(mundo, &cat.nombres, hoy, llego);
        for _ in 0..64 {
            // Cada paso confirma conjuntamente reserva, cola y efectos. Un fallo
            // posterior conserva los pasos ya confirmados, nunca medio paso.
            let mut siguiente = self.clone();
            let salida = siguiente.paso(mundo, c, cat, azar, &validar)?;
            *self = siguiente;
            // Una cita de la agenda pasó en su fecha, aunque se mire después.
            let fecha = self.fecha_suceso.filter(|_| self.agenda).unwrap_or(hoy);
            cronica.observar(mundo, &cat.nombres, fecha, llego);
            if let Some(salida) = salida {
                return Ok(salida);
            }
        }
        Ok(Salida::Pendiente)
    }
    fn paso(
        &mut self,
        mundo: &mut Mundo,
        c: &CatalogoClaves,
        cat: &Catalogo,
        azar: &mut dyn FuenteAzar,
        validar: &impl Fn(&Mundo, bool) -> Result<(), String>,
    ) -> Result<Option<Salida>, String> {
        if self.encuentro.is_none() {
            return self.paso_interno(mundo, c, cat, azar, validar);
        }
        let mut candidato = self.clone();
        let mut mundo_candidato = mundo.clone();
        let salida = candidato.paso_interno(&mut mundo_candidato, c, cat, azar, validar)?;
        *self = candidato;
        *mundo = mundo_candidato;
        Ok(salida)
    }

    /// Sigue el bloque abierto hasta la próxima viñeta o hasta el final. El
    /// mundo cambia solo si todo salió bien.
    fn seguir_relato(
        &mut self,
        k: String,
        bloque: &Bloque,
        mundo: &mut Mundo,
        cat: &Catalogo,
        azar: &mut dyn FuenteAzar,
        validar: &impl Fn(&Mundo, bool) -> Result<(), String>,
    ) -> Result<(), String> {
        let mut estado = self.relato.take().ok_or("relato ausente")?;
        let mut candidato = mundo.clone();
        let (mut posiciones, mut actividades) = (vec![], vec![]);
        let hoy = self
            .contexto
            .as_ref()
            .ok_or("contexto ausente")?
            .instante
            .fecha;
        let dia = self.fecha_suceso.filter(|_| self.agenda).unwrap_or(hoy);
        let mut cambio = false;
        let parada = bloque.seguir(
            &mut estado,
            &mut candidato,
            &mut self.memoria,
            &cat.nombres,
            azar,
            |m, mut operaciones| {
                for op in &mut operaciones {
                    // Lo que empieza, empieza ese día, aunque se mire después.
                    if let desert_tiger_core::OperacionMundo::EmprenderViaje { desde, .. }
                    | desert_tiger_core::OperacionMundo::Asediar { desde, .. }
                    | desert_tiger_core::OperacionMundo::Ordenar { desde, .. } = op
                    {
                        *desde = dia;
                    }
                    if let desert_tiger_core::OperacionMundo::TrasladarColectivo {
                        colectivo,
                        destino,
                    } = op
                        && m.colectivo(*colectivo)
                            .is_some_and(|c| c.lugar() != *destino)
                    {
                        actividades.push(*colectivo);
                    }
                }
                let antes = m.ubicacion_grupo();
                let preparado = m
                    .preparar_operaciones(operaciones)
                    .map_err(|e| e.to_string())?;
                preparado.confirmar(m);
                if m.ubicacion_grupo() != antes {
                    posiciones.push(m.ubicacion_grupo());
                }
                cambio = true;
                Ok(())
            },
        )?;
        self.interrumpir |= estado.impide;
        if cambio {
            // Lo que deja sin sentido un viaje a medio hacer, lo corta.
            let clase = self.contexto.as_ref().ok_or("contexto ausente")?.clase;
            if !self.interrumpir
                && !self.agenda
                && clase.permite_interrumpir()
                && validar(&candidato, false).is_err()
            {
                self.interrumpir = true;
            }
            validar(&candidato, self.interrumpir)?;
            *mundo = candidato;
        }
        self.posiciones_observadas.extend(posiciones);
        self.actividades.extend(actividades);
        match parada {
            Parada::Mostrar {
                titulo,
                momentos,
                opciones,
            } => {
                self.ordinal = self.ordinal.checked_add(1).ok_or("IDs agotados")?;
                let mut momentos: VecDeque<_> = momentos.into();
                let total_momentos = momentos.len();
                let primero = momentos.pop_front().ok_or("presentación vacía")?;
                let mut opciones: Vec<_> = opciones
                    .into_iter()
                    .map(|(i, texto)| OpcionEvento {
                        id: IdOpcionEvento(i),
                        clave: i.to_string(),
                        texto,
                    })
                    .collect();
                let opciones_finales = if momentos.is_empty() {
                    vec![]
                } else {
                    std::mem::take(&mut opciones)
                };
                self.vista = Some(VistaEvento {
                    hablante: primero.actor,
                    momento: 0,
                    total_momentos,
                    pendientes: momentos,
                    opciones_finales,
                    id: IdPresentacionEvento(self.ordinal),
                    evento: k,
                    paso: titulo.clone(),
                    titulo,
                    texto: primero.texto,
                    decorado: primero.decorado,
                    detalle: None,
                    ilustracion: None,
                    expresion: None,
                    opciones,
                    lugar: mundo.ubicacion_grupo(),
                    fecha: self
                        .contexto
                        .as_ref()
                        .ok_or("contexto ausente")?
                        .instante
                        .fecha,
                    fecha_suceso: self.fecha_suceso,
                });
                self.relato = Some(estado);
            }
            Parada::Combatir(pelea) => {
                self.pelea = Some(pelea);
                self.relato = Some(estado);
            }
            Parada::Esperar(..) | Parada::Fin => {
                if let Parada::Esperar(n, unidad) = parada {
                    self.memoria
                        .esperar(k.clone(), estado, mundo.fecha(), n, unidad);
                }
                if bloque.se_repite {
                    // Lo que le pasa a alguien puede pasarle también a otro.
                    if !matches!(bloque.cuando, Cuando::Hecho(_)) {
                        self.repetidos.insert(k);
                    }
                } else {
                    self.terminados.insert(k);
                }
                self.activo = None;
                if !self.agenda {
                    self.indice_punto = 0;
                }
            }
        }
        Ok(())
    }

    fn paso_interno(
        &mut self,
        mundo: &mut Mundo,
        c: &CatalogoClaves,
        cat: &Catalogo,
        azar: &mut dyn FuenteAzar,
        validar: &impl Fn(&Mundo, bool) -> Result<(), String>,
    ) -> Result<Option<Salida>, String> {
        if let Some(v) = &self.vista {
            return Ok(Some(Salida::Vista(Box::new(v.clone()))));
        }
        if let Some(p) = &self.pelea {
            return Ok(Some(Salida::Combate(p.clone())));
        }
        let ctx = self.contexto.as_ref().ok_or("sin punto narrativo")?;
        if self.activo.is_none() && self.memoria.desenlace.is_some() {
            // La partida terminó: no pasa nada más.
            self.contexto = None;
            return Ok(Some(Salida::Fin {
                omitir: false,
                interrumpir: false,
            }));
        }
        if self.activo.is_none() && !self.agenda {
            match ctx.clase {
                ClasePunto::AccionTerminada if !self.mirado && !self.ajena => {
                    self.memoria.mirar_hechos(mundo);
                    self.mirado = true;
                }
                // Los eventos que esperaban que pasara un tiempo.
                ClasePunto::FaseNpcTerminada => {
                    let bloque = |k: &str| cat.eventos.get(k)?.relato.as_ref();
                    if let Some((k, estado)) = self.memoria.despertar(mundo, bloque) {
                        self.fecha_suceso = None;
                        self.relato = Some(estado);
                        self.activo = Some((k, String::new()));
                        return Ok(None);
                    }
                }
                _ => {}
            }
        }
        if self.activo.is_none() {
            let solicitado = !self.agenda && !self.cola.is_empty();
            let candidato = if self.agenda {
                self.candidatos.pop_front()
            } else if let Some(k) = self.cola.pop_front() {
                Some(k)
            } else {
                let k = cat
                    .indice
                    .get(&ctx.clase)
                    .and_then(|ids| ids.get(self.indice_punto))
                    .cloned();
                self.indice_punto += usize::from(k.is_some());
                k
            };
            let Some(k) = candidato else {
                self.memoria.olvidar_curados(mundo);
                let salida = Salida::Fin {
                    omitir: self.sustituir,
                    interrumpir: self.interrumpir,
                };
                self.contexto = None;
                return Ok(Some(salida));
            };
            let e = &cat.eventos[&k];
            if self.terminados.contains(&k)
                || self.repetidos.contains(&k)
                || (self.sustituir && e.modo == Modo::SustituirRelato)
                || (!self.agenda && self.interrumpir && !solicitado)
            {
                return Ok(None);
            }
            if !self.agenda && !e.permite(ctx.clase) {
                return Err("control incompatible".into());
            }
            self.fecha_suceso = e.fecha;
            let de_accion = |b: &Bloque| matches!(b.cuando, Cuando::Accion(_));
            if self.ajena && !e.relato.as_ref().is_some_and(de_accion) {
                return Ok(None);
            }
            if let Some(bloque) = &e.relato {
                self.relato = if bloque.motivo.is_some() {
                    self.memoria.dia = Some(ctx.instante.fecha);
                    let suelto = bloque.soltar(&k, mundo, &self.memoria, &cat.nombres);
                    let anima = match &suelto {
                        Some(e) => bloque.se_anima(&k, e, mundo, &mut self.memoria, azar)?,
                        None => false,
                    };
                    self.memoria.dia = None;
                    suelto.filter(|_| anima)
                } else if de_accion(bloque) {
                    bloque.empezar_en(ctx, mundo, &self.memoria)
                } else {
                    bloque.empezar(&k, mundo, &mut self.memoria)
                };
                if self.relato.is_some() {
                    self.activo = Some((k, String::new()));
                } else if self.agenda {
                    self.terminados.insert(k);
                }
                return Ok(None);
            }
            if !coincide(
                e,
                mundo,
                c,
                ctx,
                e.fecha,
                &self.futuras,
                self.encuentro.as_ref(),
            )? {
                if self.agenda {
                    self.terminados.insert(k);
                }
                return Ok(None);
            }
            self.observado = observar(e, mundo, c);
            let e = &cat.eventos[&k];
            let vista = self.preparar_vista(e, &e.inicio, mundo, c)?;
            if e.modo == Modo::SustituirRelato {
                self.sustituir = true;
            }
            self.activo = Some((k, e.inicio.clone()));
            if let Some(v) = vista {
                self.ordinal += 1;
                self.vista = Some(v);
            }
            if self.vista.is_some() {
                return Ok(None);
            }
        }
        let (k, p) = self.activo.clone().ok_or("evento ausente")?;
        let e = &cat.eventos[&k];
        if let Some(bloque) = &e.relato {
            self.seguir_relato(k, bloque, mundo, cat, azar, validar)?;
            return Ok(None);
        }
        match e.paso(&p)? {
            Paso::Vigneta { siguiente, .. } if !self.observado => {
                self.activo = Some((
                    k,
                    siguiente
                        .clone()
                        .ok_or("evento remoto requiere siguiente")?,
                ));
            }
            Paso::Vigneta { .. } => {
                let v = self
                    .preparar_vista(e, &p, mundo, c)?
                    .ok_or("vista ausente")?;
                self.ordinal += 1;
                self.vista = Some(v);
            }
            Paso::Efectos {
                resolver, salidas, ..
            } => {
                let Respuesta::Efectos(r) = resolver.ejecutar_en_encuentro(
                    TipoPrograma::Efectos,
                    mundo,
                    c,
                    ctx,
                    (
                        self.fecha_suceso,
                        &self.futuras,
                        sede(e, mundo, c),
                        self.observado,
                    ),
                    self.encuentro.as_ref(),
                )?
                else {
                    return Err("efectos inválidos".into());
                };
                if !salidas.contains(&r.siguiente) {
                    return Err(format!("{}:{p}: salida no declarada", k));
                }
                for s in &r.solicitar {
                    if !e.encadena.contains(s) {
                        return Err(format!("solicitud no declarada {s}"));
                    }
                    if !cat.eventos[s].permite(ctx.clase) {
                        return Err(format!("evento {s} no permite punto {}", ctx.clase.clave()));
                    }
                }
                let cerrar = self.interrumpir
                    || matches!(
                        e.paso(&r.siguiente)?,
                        Paso::Fin {
                            control: Control::InterrumpirAccion,
                            ..
                        }
                    );
                let actividades_traslado = r
                    .operaciones
                    .iter()
                    .filter_map(|op| match op {
                        desert_tiger_core::OperacionMundo::TrasladarColectivo {
                            colectivo,
                            destino,
                        } if mundo
                            .colectivo(*colectivo)
                            .is_some_and(|x| x.lugar() != *destino) =>
                        {
                            Some(*colectivo)
                        }
                        _ => None,
                    })
                    .collect::<Vec<_>>();
                let preparado = mundo
                    .preparar_operaciones(r.operaciones)
                    .map_err(|err| format!("{}:{p}: {err}", e.archivo.display()))?;
                validar(preparado.mundo(), cerrar)?;
                if let Some((local, _)) = &mut self.encuentro {
                    local
                        .aplicar_comandos(&r.encuentro, preparado.mundo())
                        .map_err(|e| e.to_string())?;
                } else if !r.encuentro.is_empty() {
                    return Err("comandos de encuentro sin tablero".into());
                }
                let vista = self.preparar_vista(e, &r.siguiente, preparado.mundo(), c)?;
                let posicion_anterior = mundo.ubicacion_grupo();
                preparado.confirmar(mundo);
                if mundo.ubicacion_grupo() != posicion_anterior {
                    self.posiciones_observadas.push(mundo.ubicacion_grupo());
                }
                self.actividades.extend(actividades_traslado);
                self.actividades.extend(r.acciones_colectivas);
                self.activo = Some((k, r.siguiente));
                for s in r.solicitar {
                    if !self.terminados.contains(&s) && s != e.clave && !self.cola.contains(&s) {
                        self.cola.push_back(s);
                    }
                }
                if let Some(v) = vista {
                    self.ordinal += 1;
                    self.vista = Some(v);
                }
            }
            Paso::Fin { control, .. } => {
                self.interrumpir |= *control == Control::InterrumpirAccion;
                self.terminados.insert(k);
                self.activo = None;
                if !self.agenda {
                    self.indice_punto = 0;
                }
            }
        }
        Ok(None)
    }
}
