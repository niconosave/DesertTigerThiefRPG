//! Aplicar lo elegido sobre el encuentro ya generado (contrato 21, §6).
use super::*;

impl Encuentro {
    /// El equipo de una ficha con lo elegido (§6.1): cada clase se acomoda
    /// con lo suyo, lo que lleva y lo opcional de su clase.
    pub fn equipo_elegido(&self, f: &Ficha, e: &Eleccion) -> Equipo {
        let mut q = f.equipo;
        let opcional: &[PiezaEquipo] = f
            .clase_personaje
            .map(|c| self.clases.opcional(c))
            .unwrap_or(&[]);
        let tiene = |p: PiezaEquipo| opcional.contains(&p);
        let pesada = |a: Armadura| NivelArmadura::de(Some(a)) == NivelArmadura::Pesada;
        match e.armadura {
            OpcionArmadura::ComoSiempre => {}
            OpcionArmadura::Pesada => {
                if !q.armadura.is_some_and(pesada) {
                    let otra = opcional.iter().find_map(|p| match p {
                        PiezaEquipo::Armadura(a) if pesada(*a) => Some(*a),
                        _ => None,
                    });
                    q.armadura = otra.or(q.armadura);
                }
                if tiene(PiezaEquipo::Casco(Casco::Cerrado)) {
                    q.casco = Some(Casco::Cerrado);
                }
            }
            OpcionArmadura::Ligera => {
                let coraza = q.armadura == Some(Armadura::Coraza)
                    || tiene(PiezaEquipo::Armadura(Armadura::Coraza));
                q.armadura = coraza.then_some(Armadura::Coraza);
            }
            OpcionArmadura::Ninguna => q.armadura = None,
        }
        match e.armas {
            OpcionArmas::ComoSiempre => {}
            OpcionArmas::Livianas => {
                if q.principal == Some(Arma::Lanza) {
                    q.principal = q.secundaria.take();
                }
                if matches!(q.escudo, Some(Escudo::Mediano | Escudo::Grande)) {
                    q.escudo = tiene(PiezaEquipo::Escudo(Escudo::Chico)).then_some(Escudo::Chico);
                }
                // El arco largo es grande, como la lanza (contrato 23, §2.4).
                if q.distancia.is_some_and(|a| a.grande()) {
                    q.distancia = None;
                }
            }
            OpcionArmas::Grandes => {
                if tiene(PiezaEquipo::Arma(Arma::Lanza)) && q.principal != Some(Arma::Lanza) {
                    if q.secundaria.is_none() {
                        q.secundaria = q.principal;
                    }
                    q.principal = Some(Arma::Lanza);
                }
                let mayor = opcional
                    .iter()
                    .filter_map(|p| match p {
                        PiezaEquipo::Escudo(s) => Some(*s),
                        _ => None,
                    })
                    .max();
                if mayor > q.escudo {
                    q.escudo = mayor;
                }
            }
        }
        // Las armas a distancia opcionales, si no lleva una (contrato 23,
        // §11.2). Con armas livianas, el arco largo no.
        if e.distancia == OpcionDistancia::Con && q.distancia.is_none() {
            q.distancia = opcional.iter().find_map(|p| match p {
                PiezaEquipo::Distancia(a) if !(e.armas == OpcionArmas::Livianas && a.grande()) => {
                    Some(*a)
                }
                _ => None,
            });
        }
        let arma = match e.mazas {
            OpcionMazas::DeSiempre => None,
            OpcionMazas::Mazas => Some(Arma::Maza),
            OpcionMazas::Hachas => Some(Arma::Hacha),
        };
        if let Some(a) = arma.filter(|a| tiene(PiezaEquipo::Arma(*a)))
            && !q.armas().any(|x| x == a)
        {
            if q.principal.is_none() {
                q.principal = Some(a);
            } else if q.secundaria.is_none() {
                q.secundaria = Some(a);
            } else if q.principal == Some(Arma::Espada) {
                q.principal = Some(a);
            } else {
                q.secundaria = Some(a);
            }
        }
        q
    }

    /// Pasa el plan del grupo a ir escondido: emboscando, si vinieron a
    /// matar; infiltrándose, si no. Los defensores ya vigilan.
    pub fn ir_escondido(&mut self) {
        for plan in &mut self.direccion.planes {
            plan.tipo = match plan.tipo {
                TipoPlan::Asaltar if plan.proposito == PropositoPlan::Atacar => TipoPlan::Emboscar,
                TipoPlan::Asaltar => TipoPlan::Infiltrarse,
                otro => otro,
            };
        }
    }

    /// Aplica lo elegido, en el orden de §6, y dice por qué empieza con la
    /// alarma o sin ella. Retirarse no se aplica: lo resuelve la sesión.
    pub fn aplicar_preparacion(
        &mut self,
        azar: &mut dyn FuenteAzar,
        sin_alarma: Option<NivelArmadura>,
        e: &Eleccion,
    ) -> Result<Option<Llegada>, ErrorEncuentro> {
        if e.como == Como::Retirarse {
            return Ok(None);
        }
        // 1. El equipo.
        let nuevos: Vec<(usize, Equipo)> = self
            .fichas
            .iter()
            .enumerate()
            .filter(|(_, f)| f.aliado)
            .map(|(i, f)| (i, self.equipo_elegido(f, e)))
            .collect();
        for (i, q) in nuevos {
            self.fichas[i].equipo = q;
        }
        // 2. La alarma (§15.2): la carga, la ciudad, el bono del espía o el
        // vigía.
        let cumple = sin_alarma.is_some_and(|n| self.nivel_armadura(&Eleccion::default()) <= n);
        let llegada = if e.como == Como::Carga {
            Llegada::Carga
        } else if self.civilizado {
            Llegada::Ciudad
        } else if cumple {
            Llegada::ConElEspia
        } else {
            match self.chequeo_del_vigia(azar)? {
                Some(v) => Llegada::Vigia(v),
                None => Llegada::SinVigias,
            }
        };
        if llegada.con_alarma() {
            self.abrir_combate();
            return Ok(Some(llegada));
        }
        // 3 y 4. El plan y el camino elegido.
        if e.como == Como::Escondido {
            self.ir_escondido();
            self.camino_preferido = e.camino;
        }
        Ok(Some(llegada))
    }
}
