//! El pulso: las fases en orden fijo (contrato 16, 4.5).
use super::*;

/// Quienes quedaron detenidos o cedieron por los golpes, y las casillas
/// reservadas.
pub(super) type ResultadoGolpes = (BTreeSet<usize>, BTreeSet<usize>, BTreeSet<Posicion>);

impl Encuentro {
    /// La decisión del pulso: cada uno recibe su intento del reparto de su
    /// bando (PLAN-2026-090, 6.4). Guarda lo asignado (la ruta de cada uno y
    /// cómo quedó su encargo).
    pub(super) fn decidir_intentos(&mut self) -> Vec<Intento> {
        let mapas = combate::Mapas::nuevo(self);
        let mut reparto = self.repartir(&mapas);
        let intentos = (0..self.fichas.len())
            .map(|i| reparto.intentos.remove(&i).unwrap_or(Intento::Esperar))
            .collect();
        drop(mapas);
        self.direccion.reparto = reparto.estados;
        self.direccion.movimientos = reparto.movimientos;
        self.direccion.destinos = reparto.destinos;
        intentos
    }

    pub(super) fn resolver(&mut self, azar: &mut dyn FuenteAzar) -> Result<(), ErrorEncuentro> {
        let _perfil = crate::perfil::medir("resolver");
        // 1. Apertura.
        self.abrir_pulso()?;
        // 2. Planes.
        self.coordinar_planes()?;
        // 3. Decisión.
        let antes = self.fichas.clone();
        let mut intentos = self.decidir_intentos();
        // 4. Validación; la dirección registra lo propuesto.
        self.validar_intentos(&antes, &mut intentos);
        self.registrar_intentos(&antes, &intentos)?;
        // 5. Golpes.
        let golpes = self.fase_golpes(&antes, &intentos, azar)?;
        // 6. Interacciones.
        self.fase_interacciones(&antes, &intentos, azar)?;
        // 7. Movimiento.
        self.fase_movimiento(&antes, &intentos, &golpes, azar)?;
        // 8. Cierre físico.
        self.cerrar_puertas_del_pulso(&antes, &intentos);
        self.direccion.previas = antes.iter().map(|f| (f.id, f.posicion)).collect();
        self.arrastrar_cargados()?;
        // 9. Percepción.
        self.percibir(azar)?;
        // 10. Conclusión.
        self.concluir_pulso(&antes, azar)
    }

    fn abrir_pulso(&mut self) -> Result<(), ErrorEncuentro> {
        let _perfil = crate::perfil::medir("fase abrir_pulso");
        self.pulso = self.pulso.checked_add(1).ok_or("contador agotado")?;
        self.sucesos.clear();
        self.sucesos.append(&mut self.sucesos_pendientes);
        self.traza.clear();
        self.puertas_inicio = self
            .elementos
            .iter()
            .filter_map(|e| match e.clase {
                ClaseElemento::PuertaManual { estado, .. } => Some((e.id, estado)),
                _ => None,
            })
            .collect();
        Ok(())
    }

    /// Bloqueos, acción y traza de cada propuesta.
    fn registrar_intentos(
        &mut self,
        antes: &[Ficha],
        intentos: &[Intento],
    ) -> Result<(), ErrorEncuentro> {
        let _perfil = crate::perfil::medir("fase registrar_intentos");
        // Esperar escondido la oportunidad no bloquea: el plan sigiloso
        // sigue activo, mide su avance y, al vencer el plazo, ofrece qué
        // hacer (sin paso oculto).
        let esperando = self.esperando_oportunidad();
        let motivos: Vec<_> = antes
            .iter()
            .zip(intentos)
            .map(|(f, intento)| {
                if !matches!(intento, Intento::Esperar) || (f.aliado && esperando) {
                    return None;
                }
                // Quien espera porque su destino está tapado por ahora tiene
                // adónde ir: no está bloqueado (si se alarga, el pulso lo
                // cuenta como sin progreso).
                if self.direccion.reparto.get(&f.id)
                    == Some(&direccion::reparto::EstadoEncargo::EnEspera)
                {
                    return None;
                }
                if !f.puede_actuar() {
                    return Some(MotivoBloqueo::ParticipanteNoDisponible);
                }
                let oponente = !f.aliado
                    && self
                        .direccion
                        .direcciones
                        .get(&f.id)
                        .is_some_and(|d| d.papel == Papel::Combatiente);
                if oponente
                    && !antes.iter().any(|otro| {
                        otro.aliado != f.aliado
                            && otro.pelea()
                            && self.participante_observable_por(f, otro)
                    })
                {
                    Some(MotivoBloqueo::ParticipanteNoDisponible)
                } else {
                    Some(MotivoBloqueo::SinRuta)
                }
            })
            .collect();
        for ((ficha, intento), motivo) in antes.iter().zip(intentos).zip(motivos) {
            if let Some(d) = self.direccion.direcciones.get_mut(&ficha.id) {
                d.bloqueo = motivo;
                d.accion = Some(ClaseAccion::de(intento));
            }
        }
        for (ficha, intento) in antes.iter().zip(intentos) {
            if let Some(d) = self.direccion.direcciones.get(&ficha.id) {
                let traza = Traza::Propuesta {
                    ficha: ficha.id,
                    papel: d.papel,
                    intento: self.describir_intento(intento),
                };
                self.traza.push(traza);
            }
        }
        self.registrar_propuestas(intentos)?;
        Ok(())
    }

    fn percibir(&mut self, azar: &mut dyn FuenteAzar) -> Result<(), ErrorEncuentro> {
        let _perfil = crate::perfil::medir("fase percibir");
        self.asomarse();
        self.hubo_acto |= !self.actos().is_empty();
        self.vigilar(azar)?;
        self.actualizar_ubicacion();
        self.registrar_observaciones();
        self.recordar_terreno();
        Ok(())
    }

    fn concluir_pulso(
        &mut self,
        antes: &[Ficha],
        azar: &mut dyn FuenteAzar,
    ) -> Result<(), ErrorEncuentro> {
        let _perfil = crate::perfil::medir("fase concluir_pulso");
        self.evaluar_conclusion()?;
        if self.desenlace.is_none() {
            self.registrar_combate(antes);
            self.procesar_temple(antes, azar)?;
            self.comprobar_dispersion();
        }
        // Los dos bandos se liberan juntos al cerrar el último pulso de la
        // carga (4.11): el pulso siguiente empieza con todo libre.
        if self.direccion.carrera.as_ref().is_some_and(|c| c.choque) {
            let fichas = self.chocan(antes);
            if !fichas.is_empty() {
                self.sucesos.push(Suceso::ChoqueDeCarga { fichas });
            }
            self.direccion.carrera = None;
        }
        // Con los hechos del pulso, cada plan decide si cambia; los cambios
        // que puede decidir el jugador quedan ofrecidos.
        self.medir_avance();
        self.medir_quietud(antes);
        self.revisar_planes(true)?;
        self.actualizar_bloqueos_direccion();
        // Esperar escondido la oportunidad no es estar trabado: el plan
        // sigiloso mide su propio avance y decide al vencer el plazo.
        // Las rutinas (la ronda de un guardia, la gente que pasea) no son
        // progreso: solo lo que cambia el grupo o quien ya pelea.
        let en_la_pelea = |id: IdFicha| {
            self.ficha(id)
                .is_some_and(|f| f.aliado || (f.pelea() && self.enterado(id)))
        };
        let de_rutina = |s: &Suceso| match *s {
            Suceso::Distraccion { .. } => true,
            Suceso::Paso { ficha, .. } | Suceso::Cede { ficha, .. } => !en_la_pelea(ficha),
            _ => false,
        };
        let progreso = self
            .sucesos
            .iter()
            .any(|s| s.es_progreso() && !de_rutina(s))
            || antes
                .iter()
                .zip(&self.fichas)
                .any(|(a, b)| a != b && (b.aliado || (b.pelea() && self.enterado(b.id))))
            || self.esperando_oportunidad();
        if progreso {
            self.sin_progreso = 0;
        } else {
            self.sin_progreso = self.sin_progreso.saturating_add(1);
        }
        // En combate, el grupo no sigue la ruta de su plan sino a sus
        // comportamientos: si la pelea se estanca, el plan lo ofrece como
        // inactividad.
        let en_combate = self.en_alerta(true) && !self.retirandose();
        let estancado = !en_combate
            && self.desenlace.is_none()
            && !progreso
            && self.grupo_sin_direccion_practicable();
        self.bloqueado = self.sin_progreso >= 8 || estancado;
        if self.bloqueado
            && self.desenlace.is_none()
            && self.retirandose()
            && self.grupo_en_silencio()
            && (0..self.fichas.len()).any(|i| {
                let f = &self.fichas[i];
                f.aliado
                    && f.puede_actuar()
                    && f.posicion != self.entrada
                    && !self.mapa_rutas(i).contains_key(&self.entrada)
                    && self.mapa_rutas_fisicas(i).contains_key(&self.entrada)
            })
        {
            // Se retiran escondidos y no hay por dónde: se van sin esconderse.
            if let Some(id) = self.plan_activo(true).map(|p| p.id)
                && let Some(p) = self.direccion.planes.iter_mut().find(|p| p.id == id)
            {
                p.consignas.push(Consigna::ALaCarrera);
            }
            self.sin_progreso = 0;
            self.bloqueado = false;
        }
        if self.bloqueado && self.batalla.is_some() && self.desenlace.is_none() {
            // En una batalla, no tener por dónde retirarse es perder.
            self.evaluar_conclusion()?;
            self.bloqueado = self.desenlace.is_none();
        }
        if self.desenlace.is_none()
            && self.direccion.carrera.is_none()
            && self.bloqueado
            && (self.retirandose() || self.extraccion_fuera() || self.objetivo_muerto())
        {
            self.direccion.decision_evacuacion = self.pendientes_evacuacion();
        }
        if self.desenlace.is_none()
            && self.direccion.carrera.is_none()
            && self.direccion.decision_evacuacion.is_empty()
        {
            self.direccion.decision_evacuacion = self.pregunta_al_borde();
        }
        if self.bloqueado {
            for plan in self
                .direccion
                .planes
                .iter_mut()
                .filter(|p| p.estado == EstadoPlan::Activo)
            {
                plan.estado = EstadoPlan::Bloqueado;
                plan.bloqueo = Some(MotivoBloqueo::SinProgreso);
            }
        }
        if let Some(resultado) = self.desenlace {
            for plan in &mut self.direccion.planes {
                if plan.estado == EstadoPlan::Cancelado {
                    continue;
                }
                let oposicion = !plan.tipo.del_grupo();
                let cumplido = if oposicion {
                    matches!(resultado, Desenlace::Captura { .. } | Desenlace::Derrota)
                } else {
                    match plan.proposito {
                        PropositoPlan::Retirarse => {
                            matches!(resultado, Desenlace::Retirada | Desenlace::Exito)
                        }
                        _ => resultado == Desenlace::Exito,
                    }
                };
                plan.estado = if cumplido {
                    EstadoPlan::Cumplido
                } else {
                    EstadoPlan::Cancelado
                };
                plan.bloqueo = None;
            }
        }
        self.ofrecer_oportunidad();
        self.registrar_direccion(true);
        Ok(())
    }
}
