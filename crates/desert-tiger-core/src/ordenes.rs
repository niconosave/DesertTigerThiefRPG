//! Las órdenes: alguien le encarga algo a quien está a su servicio. Llegan en
//! el acto, y quien la recibe la cumple con las mismas acciones de siempre
//! (diseño «eventos en el mundo», §10).
use super::*;
use crate::LoteOperaciones;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Encargo {
    Viajar(IdLugar),
    /// Con el nombre que va a tener el asedio.
    Asediar(IdLugar, IdNombreEvento),
    /// Prenderle fuego.
    Incendiar(IdLugar),
    /// A donde esté el que ordena.
    Volver,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Orden {
    de: IdActor,
    a: IdActor,
    encargo: Encargo,
    desde: Fecha,
    estado: Estado,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Estado {
    /// Todavía no decidió si la cumple.
    Recibida,
    Aceptada,
    /// Ya salió hacia ese lugar.
    EnCamino(IdLugar),
    /// Ya se plantó frente a la ciudad: si no hay asedio, algo lo impidió.
    Asediando,
    /// Está ahí, por prender el fuego.
    PorIncendiar,
    Incendio,
}
impl Orden {
    pub fn de(&self) -> IdActor {
        self.de
    }
    pub fn a(&self) -> IdActor {
        self.a
    }
    pub fn encargo(&self) -> Encargo {
        self.encargo
    }
    pub fn desde(&self) -> Fecha {
        self.desde
    }
    pub fn recibida(&self) -> bool {
        self.estado == Estado::Recibida
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PasoOrden {
    /// Hay que esperar.
    Nada,
    Cambio,
    /// Está por incendiar ese lugar.
    PorIncendiar(IdLugar),
    /// Terminó: si la cumplió.
    Fin(bool),
}
impl Mundo {
    pub fn ordenes(&self) -> impl Iterator<Item = &Orden> {
        self.ordenes.values()
    }
    /// La que está cumpliendo, o por cumplir.
    pub fn orden_de(&self, a: IdActor) -> Option<&Orden> {
        self.ordenes.get(&a)
    }
    /// Los que están a su servicio: criados, guardias y esclavos, y los de
    /// ellos.
    pub fn a_su_servicio(&self, de: IdActor) -> Vec<IdActor> {
        let mut todos = vec![];
        let mut pendientes = vec![de];
        while let Some(jefe) = pendientes.pop() {
            for r in self.relaciones() {
                let sirve = matches!(
                    r.tipo(),
                    TipoRelacion::Sirviente | TipoRelacion::GuardiaDe | TipoRelacion::EsclavoDe
                );
                if let (ExtremoRelacion::Actor(a), ExtremoRelacion::Actor(d)) = r.extremos()
                    && sirve
                    && d == jefe
                    && a != de
                    && !todos.contains(&a)
                {
                    todos.push(a);
                    pendientes.push(a);
                }
            }
        }
        todos.sort_unstable();
        todos
    }
    /// La compañía que encabeza.
    pub fn compania_que_lleva(&self, a: IdActor) -> Option<IdColectivo> {
        self.colectivos()
            .iter()
            .find(|c| c.lider() == Some(a))
            .map(|c| c.id())
    }
    /// Si ahora le puede encargar algo. El que encabeza una compañía también
    /// se la manda a sí mismo. Si no: los dos vivos y libres, y el otro sin
    /// estar metido en una compañía ajena.
    pub fn puede_ordenar(&self, de: IdActor, a: IdActor) -> bool {
        self.en_condiciones(de)
            && self.en_condiciones(a)
            && self.ubicacion_actor(a).is_some()
            && self
                .colectivo_de(a)
                .is_none_or(|c| self.compania_que_lleva(a) == Some(c))
            && (de == a && self.puede_asediar(a) || self.a_su_servicio(de).contains(&a))
    }
    /// Para asediar hace falta encabezar una compañía.
    pub fn puede_asediar(&self, a: IdActor) -> bool {
        self.compania_que_lleva(a).is_some()
    }
    pub(super) fn orden_nueva(
        &self,
        de: IdActor,
        a: IdActor,
        encargo: Encargo,
        desde: Fecha,
    ) -> Result<Orden, ErrorOperacionMundo> {
        let sirve = match encargo {
            Encargo::Asediar(..) | Encargo::Incendiar(_) => self.puede_asediar(a),
            Encargo::Viajar(l) => self.lugar(l).is_some_and(|l| !l.es_region()),
            Encargo::Volver => de != a,
        };
        if !sirve || !self.puede_ordenar(de, a) {
            return Err(ErrorOperacionMundo::OrdenImposible { de, a });
        }
        Ok(Orden {
            de,
            a,
            encargo,
            desde,
            // Lo que decide él mismo no se lo tiene que decir nadie.
            estado: if de == a {
                Estado::Aceptada
            } else {
                Estado::Recibida
            },
        })
    }
    /// Decide cumplirla.
    pub fn aceptar_orden(&mut self, a: IdActor) {
        if let Some(o) = self.ordenes.get_mut(&a) {
            o.estado = Estado::Aceptada;
        }
    }
    pub fn olvidar_orden(&mut self, a: IdActor) {
        self.ordenes.remove(&a);
    }
    /// Lo próximo que hace para cumplirla. El jugador que no lleva una
    /// compañía viaja por su cuenta: solo se mira si llegó.
    pub fn seguir_orden(
        &mut self,
        a: IdActor,
        hoy: Fecha,
    ) -> Result<PasoOrden, ErrorOperacionMundo> {
        let Some(o) = self.ordenes.get(&a).cloned() else {
            return Ok(PasoOrden::Nada);
        };
        if o.estado == Estado::Recibida {
            return Ok(PasoOrden::Nada);
        }
        if !self.en_condiciones(a) || !self.vive(o.de) {
            return Ok(PasoOrden::Fin(false));
        }
        let compania = self.compania_que_lleva(a);
        let viajero = compania.map_or(ExtremoRelacion::Actor(a), ExtremoRelacion::Colectivo);
        let destino = match (o.encargo, o.estado) {
            (Encargo::Viajar(l) | Encargo::Asediar(l, _) | Encargo::Incendiar(l), _)
            | (_, Estado::EnCamino(l)) => l,
            _ => match self.ubicacion_actor(o.de) {
                Some(l) => l,
                None => return Ok(PasoOrden::Fin(false)),
            },
        };
        if self.ubicacion_actor(a) == Some(destino) && self.viaje(viajero).is_none() {
            return match o.encargo {
                Encargo::Viajar(_) => Ok(PasoOrden::Fin(true)),
                Encargo::Incendiar(l) => Ok(match o.estado {
                    Estado::Incendio => PasoOrden::Fin(true),
                    _ if self.ardio(l) => PasoOrden::Fin(false),
                    _ => {
                        self.anotar_paso(a, Estado::PorIncendiar);
                        PasoOrden::PorIncendiar(l)
                    }
                }),
                Encargo::Volver => {
                    self.reunir(a, o.de);
                    Ok(PasoOrden::Fin(true))
                }
                Encargo::Asediar(lugar, nombre) => {
                    if let Some(asedio) = self.asedio_de(ExtremoRelacion::Actor(a)) {
                        return Ok(if asedio.empezo() {
                            PasoOrden::Fin(true)
                        } else {
                            PasoOrden::Nada
                        });
                    }
                    if o.estado == Estado::Asediando {
                        return Ok(PasoOrden::Fin(false));
                    }
                    // Mientras viajaba, la ciudad pudo cambiar de dueño.
                    // Por su cuenta, lo hace para aquel a quien sirve.
                    let ordena = Some(o.de).filter(|de| *de != a);
                    let empieza =
                        self.aplicar_lote(LoteOperaciones::uno(OperacionMundo::Asediar {
                            quien: a,
                            lugar,
                            nombre,
                            ordena,
                            desde: hoy,
                        }));
                    Ok(match empieza {
                        Ok(_) => {
                            self.anotar_paso(a, Estado::Asediando);
                            PasoOrden::Cambio
                        }
                        Err(_) => PasoOrden::Fin(false),
                    })
                }
            };
        }
        let en_viaje = self.viaje(viajero).is_some_and(|v| v.destino() == destino);
        if en_viaje || (a == self.actor_jugador && compania.is_none()) {
            return Ok(PasoOrden::Nada);
        }
        if o.estado != Estado::Aceptada {
            // Salió, y algo lo cortó.
            return Ok(PasoOrden::Fin(false));
        }
        if compania.is_none() && self.lider_de(a).is_some() {
            let Some(lugar) = self.ubicacion_actor(a) else {
                return Ok(PasoOrden::Fin(false));
            };
            self.aplicar_lote(LoteOperaciones::uno(OperacionMundo::SepararCompanero {
                actor: a,
                lugar,
            }))?;
        }
        self.aplicar_lote(LoteOperaciones::uno(OperacionMundo::EmprenderViaje {
            viajero,
            destino,
            desde: hoy,
        }))?;
        self.anotar_paso(a, Estado::EnCamino(destino));
        Ok(PasoOrden::Cambio)
    }
    fn ardio(&self, l: IdLugar) -> bool {
        self.lugar(l)
            .is_none_or(|l| l.caracteristicas().any(|c| c.como_str() == "incendiado"))
    }
    /// El que tiene la orden prende el fuego, en nombre del que la dio.
    pub fn incendiar(&mut self, a: IdActor, lugar: IdLugar) -> Result<(), ErrorOperacionMundo> {
        let Some(de) = self.ordenes.get(&a).map(|o| o.de) else {
            return Ok(());
        };
        self.aplicar_lote(LoteOperaciones {
            operaciones: vec![
                asedios::marca(lugar, "incendiado", true)?,
                OperacionMundo::CrearRelacion {
                    tipo: TipoRelacion::IncendiadoPor,
                    origen: ExtremoRelacion::Lugar(lugar),
                    destino: ExtremoRelacion::Actor(de),
                    mercancia: None,
                },
            ],
        })?;
        self.anotar_paso(a, Estado::Incendio);
        Ok(())
    }
    fn anotar_paso(&mut self, a: IdActor, estado: Estado) {
        if let Some(o) = self.ordenes.get_mut(&a) {
            o.estado = estado;
        }
    }
    /// El que vuelve se suma al grupo del que lo llamó, si lo encuentra.
    fn reunir(&mut self, actor: IdActor, con: IdActor) {
        let lider = self.lider_de(con).unwrap_or(con);
        let puede = self.ubicacion_actor(actor) == self.ubicacion_actor(con)
            && self.lider_de(actor).is_none()
            && self.colectivo_de(actor).is_none()
            && self.colectivo_de(lider).is_none()
            && !self.preso(lider)
            && actor != lider;
        if puede {
            // Si no se puede, se queda ahí, que es lo que le pidieron.
            let _ = self.aplicar_lote(LoteOperaciones::uno(OperacionMundo::IncorporarCompanero {
                actor,
                lider,
            }));
        }
    }
}
