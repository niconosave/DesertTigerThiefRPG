//! Dónde ataca cada uno: la única cuenta que elige casillas para atacar, en
//! una carga, una persecución, la pelea suelta o yendo por el jefe.
//!
//! Juzga al grupo entero, no a cada persona. Para una ubicación posible,
//!
//! > valor = heridas que esperamos hacer − heridas que esperamos recibir
//!
//! en el choque y en la ronda siguiente, con las reglas reales (el bono por
//! tener compañeros al lado incluido). Se calcula dos veces, si los rivales
//! se quedan donde están y si vienen, y vale el peor de los dos. De ahí sale
//! todo lo demás: ir varios contra uno, no separarse, no quedar expuesto.
//!
//! Caminar también cuesta: `COSTO_PASO` por pulso. Quien no gana nada
//! atacando puede quedarse cubriendo, a un paso del contacto; alguien tiene
//! que atacar siempre.
//!
//! La búsqueda parte de dos ubicaciones: lo que venían haciendo (o la casilla
//! más cercana de cada uno) y la mejor de «todos contra este», una por rival.
//! Cada una mejora de a un cambio: mover a uno o cambiar a dos entre sí. Solo
//! cambia por algo que rinda más que `MEJORA_MINIMA`, para no ir y venir entre
//! lugares parecidos.
use super::*;
use crate::encuentros::direccion::golpe;
use crate::encuentros::equipo::{self, Encaro, Lado};

/// Las cuentas son en milésimos de herida.
const HERIDA: i64 = 1000;
/// Rondas que se miran: el choque y la siguiente.
const RONDAS: u8 = 2;
/// Lo que vale empujar a alguien para atrás, en milésimos: lo que agrega
/// el impulso a una herida en el primer choque (ver `resolver_golpes`).
const EMPUJE: i64 = 500;
/// Lo que cuesta cada pulso de camino: medio golpe parejo.
const COSTO_PASO: i64 = 150;
/// Dos ubicaciones que rinden parecido difieren en menos que esto.
pub(in crate::encuentros) const MEJORA_MINIMA: i64 = 50;
/// Pasos que pueden dar los rivales cuando vienen.
const PASOS_DE_RESPUESTA: u8 = 4;
/// Lo que corre cada uno en una carga desde un lugar escondido, en pulsos.
pub(in crate::encuentros) const CARRERA: u8 = 6;
/// Vueltas de mejora, como mucho.
const VUELTAS: u8 = 4;

/// Lo que pesa de alguien en la cuenta de los golpes.
#[derive(Clone, Copy)]
pub(super) struct Combatiente {
    /// Sus valores para el golpe: rasgos, heridas y equipo (contrato 18,
    /// §6). La IA puede leer el equipo del rival.
    lado: Lado,
    /// El alcance de su golpe, anotado al armarse (contrato 18, §6.2).
    alcance: u8,
    /// Si ya pelea; un guardia desprevenido no golpea en el choque ni viene.
    atento: bool,
    /// Si llega corriendo al choque: su primera herida también empuja.
    impulso: bool,
}

impl Combatiente {
    pub(super) fn de(enc: &Encuentro, f: &Ficha) -> Self {
        Self {
            lado: Lado::de(f),
            alcance: Encuentro::alcance_golpe(f),
            atento: enc.peleando(f),
            impulso: false,
        }
    }
    /// Heridas que espera hacerle un golpe a `otro`, con `companeros` al lado
    /// (contrato 18, §6): lo que aguanta dividido por los intentos del camino
    /// que elegiría, con todas sus armas porque en el choque todos quedan en
    /// contacto, y contando las salvaciones. Con espada y sin armadura da lo
    /// de siempre: las caras de herida sobre 20.
    fn hiere(&self, otro: &Self, companeros: usize) -> i64 {
        let encaro = Encaro {
            atacante: self.lado,
            defensor: otro.lado,
            companeros: companeros.min(BONO_JUNTOS_MAXIMO) as i16,
            desprevenido: false,
            cobertura: Cobertura::Ninguna,
        };
        let armas: Vec<Arma> = self.lado.equipo.armas().collect();
        self.milesimos(&encaro, &golpe::a_mano(&armas))
    }
    /// Heridas que espera hacerle un tiro a `otro`, cubierto por `cobertura`
    /// (contrato 23, §10.8): la misma cuenta que el golpe, con su arma a
    /// distancia. 0 si no tiene con qué tirar.
    pub(super) fn hiere_tirando(&self, otro: &Self, cobertura: Cobertura) -> i64 {
        let Some(arma) = self.lado.equipo.distancia else {
            return 0;
        };
        let encaro = Encaro {
            atacante: self.lado,
            defensor: otro.lado,
            companeros: 0,
            desprevenido: false,
            cobertura,
        };
        self.milesimos(&encaro, &[equipo::Medio::Tiro(arma)])
    }
    /// Lo que deja un intento con `medios`, en milésimos de herida.
    fn milesimos(&self, encaro: &Encaro, medios: &[equipo::Medio]) -> i64 {
        let (forma, Some(costo)) = golpe::elegir(encaro, medios) else {
            return 0;
        };
        // Lo que no salvan las piezas, en veinteavos por tirada.
        let (mut pasa, mut de) = (1i64, 1i64);
        for caras in equipo::caras_salvacion(encaro, forma.medio) {
            pasa *= 20 - i64::from(caras);
            de *= 20;
        }
        // vidas / (20 · num / den) · pasa / de, en milésimos.
        HERIDA * self.vidas() * costo.den as i64 * pasa / (20 * costo.num.max(1) as i64 * de)
    }
    /// Cuántos tiros le quedan.
    pub(super) fn municion(&self) -> u8 {
        self.lado.equipo.municion()
    }
    /// El alcance de su arma a distancia, si tiene una.
    pub(super) fn alcance_tiro(&self) -> Option<u16> {
        self.lado.equipo.distancia.map(ArmaDistancia::alcance)
    }
    /// El alcance de su golpe: 2 con lanza (contrato 18, §5).
    pub(super) fn alcance(&self) -> u8 {
        self.alcance
    }
    /// Si ya pelea: puede cargar o salir al encuentro.
    pub(super) fn atento(&self) -> bool {
        self.atento
    }
    /// Heridas que aguanta en pie.
    fn vidas(&self) -> i64 {
        i64::from(2u8.saturating_sub(self.lado.golpes).max(1))
    }
}

/// Alguien parado en una casilla (índice del evaluador).
type Parado = (usize, Combatiente);

/// A dónde va cada uno a atacar.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::encuentros) struct Puesto {
    pub casilla: Posicion,
    /// El rival al que ataca desde ahí; si cubre, el más cercano.
    pub blanco: IdFicha,
}

/// Una casilla a la que puede ir alguien, y en cuántos pulsos.
type Opcion = (usize, u8);

/// La búsqueda de una ubicación.
struct Busqueda<'a> {
    ev: &'a Evaluador,
    rivales: Vec<Parado>,
    /// Los nuestros que no se mueven.
    fijos: Vec<Parado>,
    actores: Vec<Combatiente>,
    /// Las fichas de `actores`, en el mismo orden: para los tiros.
    ids: Vec<IdFicha>,
    /// Casillas desde las que alguien tiene que atacar.
    ataque: BTreeSet<usize>,
    /// Tiempos de la respuesta rival, para no pedir memoria en cada cuenta.
    tiempos: Vec<u8>,
}

impl Evaluador {
    /// La casilla de cada uno de los `actores` para atacar, elegida para
    /// todos a la vez; los demás del bando se quedan donde están, y también
    /// el actor que ya toca a un rival. Con `foco`, el ataque es contra ese
    /// rival, y quien no entra lo cubre. `previas` es a dónde iban.
    ///
    /// Quien no tiene lugar libre cerca va hacia la casilla de ataque más
    /// cercana y espera a que se libere. No figura quien no llega a ninguna.
    pub(in crate::encuentros) fn ubicar_ataque(
        &self,
        actores: &[IdFicha],
        foco: Option<IdFicha>,
        previas: impl Fn(IdFicha) -> Option<Posicion>,
    ) -> BTreeMap<IdFicha, Puesto> {
        self.ubicar(actores, foco, previas).0
    }

    /// La cuenta del choque sin camino (el peor de «se quedan» y «vienen»)
    /// con los nuestros y los rivales en las casillas dadas; quien no figura,
    /// donde está. Es el valor de una carga simulada (diseño 4.10).
    pub(super) fn valor_en(
        &self,
        nuestros: &BTreeMap<IdFicha, usize>,
        rivales: &BTreeMap<IdFicha, usize>,
        impulso: &BTreeSet<IdFicha>,
    ) -> i64 {
        let corre = |id: &IdFicha, c: &Combatiente| Combatiente {
            impulso: impulso.contains(id),
            ..*c
        };
        let propios: Vec<Parado> = self
            .actuales
            .keys()
            .filter(|id| self.movil(**id))
            .filter_map(|id| {
                let c = nuestros.get(id).copied().or_else(|| self.origen(*id))?;
                Some((c, corre(id, self.pelean.get(id)?)))
            })
            .collect();
        let busqueda = Busqueda {
            ev: self,
            rivales: self
                .fuentes
                .iter()
                .filter_map(|(id, s)| {
                    Some((
                        rivales.get(id).copied().unwrap_or(*s),
                        corre(id, self.pelean.get(id)?),
                    ))
                })
                .collect(),
            fijos: vec![],
            actores: vec![],
            ids: vec![],
            ataque: BTreeSet::new(),
            tiempos: vec![SIN_LLEGADA; self.base.posiciones.len()],
        };
        let mut busqueda = busqueda;
        let vienen = busqueda.vienen(&propios);
        busqueda
            .choque(&propios, &busqueda.rivales)
            .min(busqueda.choque(&propios, &vienen))
    }

    /// Las casillas desde las que se llega a atacar a quien está en `rival`
    /// en `CARRERA` pulsos o menos, con lo que se tarda en tocarlo.
    pub(in crate::encuentros) fn a_distancia_de_carrera(
        &self,
        rival: Posicion,
    ) -> BTreeMap<Posicion, u8> {
        let Some(&origen) = self.base.indice.get(&rival) else {
            return BTreeMap::new();
        };
        let otros: BTreeSet<usize> = self.ajenos().into_iter().filter(|s| *s != origen).collect();
        self.inundar(origen, &otros, &BTreeSet::new(), CARRERA + 1)
            .into_iter()
            .enumerate()
            .filter(|(c, t)| *c != origen && *t != SIN_LLEGADA)
            .map(|(c, t)| (self.base.posiciones[c], t))
            .collect()
    }

    /// `ubicar_ataque` con el valor de lo elegido, si hubo que elegir.
    fn ubicar(
        &self,
        actores: &[IdFicha],
        foco: Option<IdFicha>,
        previas: impl Fn(IdFicha) -> Option<Posicion>,
    ) -> (BTreeMap<IdFicha, Puesto>, Option<i64>) {
        let _perfil = crate::perfil::medir("ubicar_ataque");
        let toca = |c: usize| {
            self.fuentes
                .iter()
                .any(|(_, s)| self.base.contactos[c].contains(s))
        };
        let mut resultado = BTreeMap::new();
        let mut moviles: Vec<IdFicha> = vec![];
        for &id in actores {
            match self.origen(id) {
                Some(c) if toca(c) => {
                    self.anotar(&mut resultado, id, c);
                }
                Some(_) => moviles.push(id),
                None => {}
            }
        }
        let ocupadas: BTreeSet<usize> = self
            .actuales
            .keys()
            .filter(|id| self.movil(**id) && !moviles.contains(id))
            .filter_map(|id| self.origen(*id))
            .collect();
        let ataque = |foco: Option<IdFicha>| -> BTreeSet<usize> {
            self.casillas_de_ataque()
                .into_iter()
                .filter(|(_, r)| foco.is_none_or(|j| *r == j))
                .map(|(q, _)| self.base.indice[&q])
                .collect()
        };
        let mut casillas = ataque(foco);
        let opciones = |casillas: &BTreeSet<usize>| -> Vec<(IdFicha, Vec<Opcion>, usize)> {
            moviles
                .iter()
                .filter_map(|&id| {
                    let (opciones, cercana) = self.opciones(id, casillas, &ocupadas)?;
                    Some((id, opciones, cercana))
                })
                .collect()
        };
        let mut candidatos = opciones(&casillas);
        let hay_lugar = |c: &[(IdFicha, Vec<Opcion>, usize)], casillas: &BTreeSet<usize>| {
            c.iter()
                .any(|(_, o, _)| o.iter().any(|(q, _)| casillas.contains(q)))
        };
        if foco.is_some() && !hay_lugar(&candidatos, &casillas) {
            casillas = ataque(None);
            candidatos = opciones(&casillas);
        }
        // Sin lugar libre a mano: a la cola de la casilla más cercana.
        let mut en_cola: Vec<IdFicha> = vec![];
        candidatos.retain(|(id, opciones, cercana)| {
            if opciones.is_empty() {
                self.anotar(&mut resultado, *id, *cercana);
                en_cola.push(*id);
            }
            !opciones.is_empty()
        });
        if candidatos.is_empty() {
            return (resultado, None);
        }
        let parado = |id: &IdFicha| Some((self.origen(*id)?, *self.pelean.get(id)?));
        let elegidos: BTreeSet<IdFicha> = candidatos.iter().map(|(id, ..)| *id).collect();
        let mut busqueda = Busqueda {
            ev: self,
            rivales: self
                .fuentes
                .iter()
                .filter_map(|(id, s)| Some((*s, *self.pelean.get(id)?)))
                .collect(),
            fijos: self
                .actuales
                .keys()
                .filter(|id| self.movil(**id) && !elegidos.contains(id))
                .filter_map(parado)
                .collect(),
            actores: candidatos
                .iter()
                .filter_map(|(id, ..)| self.pelean.get(id).copied())
                .collect(),
            ids: candidatos
                .iter()
                .map(|(id, ..)| *id)
                .filter(|id| self.pelean.contains_key(id))
                .collect(),
            ataque: casillas,
            tiempos: vec![SIN_LLEGADA; self.base.posiciones.len()],
        };
        let previas: Vec<Option<usize>> = candidatos
            .iter()
            .map(|(id, ..)| self.base.indice.get(&previas(*id)?).copied())
            .collect();
        let opciones: Vec<Vec<Opcion>> = candidatos.iter().map(|(_, o, _)| o.clone()).collect();
        let (mut elegidas, valor) = busqueda.mejor(&opciones, &previas);
        let ids: Vec<IdFicha> = candidatos.iter().map(|(id, ..)| *id).collect();
        self.abrir_paso(&ids, &opciones, &mut elegidas);
        for (id, (c, _)) in ids.iter().zip(elegidas) {
            self.anotar(&mut resultado, *id, c);
        }
        (resultado, Some(valor))
    }

    /// En un paso angosto, el de adelante toma el puesto más lejano: si
    /// alguien no puede llegar al suyo sin pasar por donde se queda un
    /// compañero que está más cerca, se cambian los puestos. Sin esto, uno
    /// esperaría lugar y el otro, ya en su puesto, no se movería.
    fn abrir_paso(&self, ids: &[IdFicha], opciones: &[Vec<Opcion>], elegidas: &mut [Opcion]) {
        let en = |k: usize, c: usize| opciones[k].iter().find(|o| o.0 == c).copied();
        let tapa = |atras: usize, puesto: Opcion, tapada: usize| {
            self.origen(ids[atras]).is_some_and(|origen| {
                let limite = puesto.1.saturating_add(RODEO_MAXIMO);
                let mut bloqueadas: BTreeSet<usize> = self.fuentes.iter().map(|f| f.1).collect();
                bloqueadas.insert(tapada);
                self.inundar(origen, &bloqueadas, &BTreeSet::new(), limite)[puesto.0] == SIN_LLEGADA
            })
        };
        // Cada cambio acorta el camino más largo de los dos: termina.
        while let Some((atras, adelante, a, b)) = (0..ids.len())
            .flat_map(|k| (0..ids.len()).map(move |j| (k, j)))
            .filter(|(k, j)| k != j)
            .find_map(|(k, j)| {
                let (a, b) = (en(k, elegidas[j].0)?, en(j, elegidas[k].0)?);
                let acorta = a.1.max(b.1) < elegidas[k].1 && elegidas[j].1 < elegidas[k].1;
                (acorta && tapa(k, elegidas[k], elegidas[j].0)).then_some((k, j, a, b))
            })
        {
            elegidas[atras] = a;
            elegidas[adelante] = b;
        }
    }

    /// Anota a `id` en la casilla `c`, contra el rival al que ataca desde
    /// ahí (el más herido), o el más cercano si no toca a ninguno.
    fn anotar(&self, resultado: &mut BTreeMap<IdFicha, Puesto>, id: IdFicha, c: usize) {
        let casilla = self.base.posiciones[c];
        let golpes = |r: &IdFicha| self.pelean.get(r).map_or(0, |p| p.lado.golpes);
        let blanco = self
            .fuentes
            .iter()
            .min_by_key(|(r, s)| {
                (
                    !self.base.contactos[c].contains(s),
                    distancia(casilla, self.base.posiciones[*s]),
                    Reverse(golpes(r)),
                    *r,
                )
            })
            .map(|(r, _)| *r);
        if let Some(blanco) = blanco {
            resultado.insert(id, Puesto { casilla, blanco });
        }
    }

    /// Las casillas libres que le sirven a `id`: las de ataque y las de al
    /// lado (para cubrir), sin rodeos: a lo sumo `RODEO_MAXIMO` pulsos más
    /// que la de ataque más cercana, libre o no, que también se devuelve.
    /// `None` si no llega a ninguna de ataque.
    fn opciones(
        &self,
        id: IdFicha,
        ataque: &BTreeSet<usize>,
        ocupadas: &BTreeSet<usize>,
    ) -> Option<(Vec<Opcion>, usize)> {
        let llegadas = self.llegadas_de(id);
        let pulsos = |c: usize| llegadas.get(&self.base.posiciones[c]).copied();
        let (minimo, cercana) = ataque.iter().filter_map(|&c| Some((pulsos(c)?, c))).min()?;
        let limite = minimo.saturating_add(RODEO_MAXIMO);
        let rivales: BTreeSet<usize> = self.fuentes.iter().map(|(_, s)| *s).collect();
        let casillas: BTreeSet<usize> = ataque
            .iter()
            .flat_map(|&c| std::iter::once(c).chain(self.base.contactos[c].iter().copied()))
            .filter(|c| !rivales.contains(c) && !self.estorbos.contains(c) && !ocupadas.contains(c))
            .collect();
        let mut opciones: Vec<Opcion> = casillas
            .into_iter()
            .filter_map(|c| Some((c, pulsos(c)?)))
            .filter(|(_, t)| *t <= limite)
            .collect();
        opciones.sort_by_key(|(c, t)| (*t, *c));
        Some((opciones, cercana))
    }
}

impl Busqueda<'_> {
    /// La mejor ubicación que encuentra, una opción para cada actor, y su
    /// valor.
    fn mejor(&mut self, opciones: &[Vec<Opcion>], previas: &[Option<usize>]) -> (Vec<Opcion>, i64) {
        let (actual, valor) = self.mejorar(opciones, self.partida(opciones, previas));
        let mut juntos = None;
        let mut piso = i64::MIN;
        for (rival, _) in self.rivales.clone() {
            let partida = self.contra(opciones, rival);
            if let Some(v) = self.puntaje(&partida, piso) {
                piso = v;
                juntos = Some(partida);
            }
        }
        match juntos.map(|partida| self.mejorar(opciones, partida)) {
            Some((otra, v)) if v > valor.saturating_add(MEJORA_MINIMA) => (otra, v),
            _ => (actual, valor),
        }
    }

    /// Mejora una ubicación de a un cambio. Devuelve también su puntaje.
    fn mejorar(&mut self, opciones: &[Vec<Opcion>], partida: Vec<Opcion>) -> (Vec<Opcion>, i64) {
        let mut actual = partida;
        let mut valor = self.puntaje(&actual, i64::MIN).unwrap_or(i64::MIN);
        for _ in 0..VUELTAS {
            let mut cambio = false;
            for k in 0..actual.len() {
                let mut mejor = None;
                let mut piso = valor.saturating_add(MEJORA_MINIMA);
                for &opcion in &opciones[k] {
                    if actual.iter().any(|(c, _)| *c == opcion.0) {
                        continue;
                    }
                    let previa = std::mem::replace(&mut actual[k], opcion);
                    if let Some(v) = self.puntaje(&actual, piso) {
                        piso = v;
                        mejor = Some(opcion);
                    }
                    actual[k] = previa;
                }
                if let Some(opcion) = mejor {
                    actual[k] = opcion;
                    valor = piso;
                    cambio = true;
                }
            }
            for a in 0..actual.len() {
                for b in a + 1..actual.len() {
                    let en = |k: usize, c: usize| opciones[k].iter().find(|o| o.0 == c).copied();
                    let (Some(oa), Some(ob)) = (en(a, actual[b].0), en(b, actual[a].0)) else {
                        continue;
                    };
                    let previas = (actual[a], actual[b]);
                    (actual[a], actual[b]) = (oa, ob);
                    match self.puntaje(&actual, valor.saturating_add(MEJORA_MINIMA)) {
                        Some(v) => {
                            valor = v;
                            cambio = true;
                        }
                        None => (actual[a], actual[b]) = previas,
                    }
                }
            }
            if !cambio {
                break;
            }
        }
        (actual, valor)
    }

    /// De dónde parte la búsqueda: cada uno a donde iba, si todavía sirve; si
    /// no, a la casilla de ataque libre más cercana, primero quien llega
    /// antes.
    fn partida(&self, opciones: &[Vec<Opcion>], previas: &[Option<usize>]) -> Vec<Opcion> {
        let mut elegidas: Vec<Option<Opcion>> = vec![None; opciones.len()];
        let mut tomadas = BTreeSet::new();
        for (k, previa) in previas.iter().enumerate() {
            let opcion = previa.and_then(|c| opciones[k].iter().find(|o| o.0 == c).copied());
            if let Some(o) = opcion
                && tomadas.insert(o.0)
            {
                elegidas[k] = Some(o);
            }
        }
        // Si donde iban ya no ataca nadie, se empieza de nuevo.
        if !self.ataca(elegidas.iter().flatten().map(|o| o.0)) {
            elegidas.fill(None);
        }
        self.completar(opciones, elegidas, |c| self.ataque.contains(&c))
    }

    /// Todos contra el rival parado en `rival`.
    fn contra(&self, opciones: &[Vec<Opcion>], rival: usize) -> Vec<Opcion> {
        self.completar(opciones, vec![None; opciones.len()], |c| {
            self.ataque.contains(&c) && self.ev.base.contactos[c].contains(&rival)
        })
    }

    /// Da una casilla a quien no tiene: la libre más cercana, primero las
    /// preferidas y quien llega antes. Quien se queda sin ninguna propia
    /// comparte la suya más cercana.
    fn completar(
        &self,
        opciones: &[Vec<Opcion>],
        mut elegidas: Vec<Option<Opcion>>,
        preferida: impl Fn(usize) -> bool,
    ) -> Vec<Opcion> {
        let mut tomadas: BTreeSet<usize> = elegidas.iter().flatten().map(|o| o.0).collect();
        let mut pares: Vec<(bool, u8, usize, usize)> = opciones
            .iter()
            .enumerate()
            .flat_map(|(k, o)| {
                let preferida = &preferida;
                o.iter().map(move |(c, t)| (!preferida(*c), *t, k, *c))
            })
            .collect();
        pares.sort();
        for (_, t, k, c) in pares {
            if elegidas[k].is_none() && tomadas.insert(c) {
                elegidas[k] = Some((c, t));
            }
        }
        elegidas
            .iter()
            .zip(opciones)
            .map(|(e, o)| e.unwrap_or(o[0]))
            .collect()
    }

    fn ataca(&self, mut casillas: impl Iterator<Item = usize>) -> bool {
        casillas.any(|c| self.ataque.contains(&c))
            || self.fijos.iter().any(|(c, _)| self.ataque.contains(c))
    }

    /// El puntaje de una ubicación, si supera `piso`: el valor del choque
    /// y de los tiros, menos el camino.
    fn puntaje(&mut self, ubicacion: &[Opcion], piso: i64) -> Option<i64> {
        if !self.ataca(ubicacion.iter().map(|o| o.0)) {
            return None;
        }
        let camino: i64 = ubicacion.iter().map(|(_, t)| i64::from(*t)).sum();
        let costo = COSTO_PASO * camino;
        let nuestros: Vec<Parado> = ubicacion
            .iter()
            .zip(&self.actores)
            .map(|((c, _), a)| (*c, *a))
            .chain(self.fijos.iter().copied())
            .collect();
        // Lo que se tiran mientras pelean: el que tira con uno de los
        // nuestros pegado deja de tirar (contrato 23, §10.8, punto 7).
        let tiros = if self.ev.hay_tiros() {
            let donde: BTreeMap<IdFicha, usize> = self
                .ids
                .iter()
                .zip(ubicacion)
                .map(|(id, (c, _))| (*id, *c))
                .collect();
            self.ev
                .tiros_durante(RONDAS, &BTreeSet::new(), |_| donde.clone())
        } else {
            0
        };
        let quietos = self.choque(&nuestros, &self.rivales) - costo + tiros;
        if quietos <= piso {
            return None;
        }
        let vienen = self.vienen(&nuestros);
        let puntaje = quietos.min(self.choque(&nuestros, &vienen) - costo + tiros);
        (puntaje > piso).then_some(puntaje)
    }

    /// Dónde quedan los rivales si vienen: quien ya toca a alguno se queda;
    /// los demás toman el lugar libre junto a los nuestros que alcanzan
    /// primero.
    fn vienen(&mut self, nuestros: &[Parado]) -> Vec<Parado> {
        let base = &self.ev.base;
        let ocupadas: Vec<usize> = nuestros.iter().map(|(c, _)| *c).collect();
        let junto = |c: usize| base.contactos[c].iter().any(|q| ocupadas.contains(q));
        let mut puestos = self.rivales.clone();
        let mut tomadas: Vec<usize> = vec![];
        let mut pares: Vec<(u8, usize, usize)> = vec![];
        for (j, (origen, r)) in self.rivales.iter().enumerate() {
            if !r.atento || junto(*origen) {
                tomadas.push(*origen);
                continue;
            }
            let mut vistas = vec![*origen];
            self.tiempos[*origen] = 0;
            let mut k = 0;
            while k < vistas.len() {
                let a = vistas[k];
                k += 1;
                // Junto a uno de los nuestros se queda: no lo pasa de largo.
                if a != *origen && junto(a) {
                    pares.push((self.tiempos[a], j, a));
                    continue;
                }
                for &(b, clase) in &base.pasos[a] {
                    let t = self.tiempos[a].saturating_add(clase.pulsos() + self.ev.civil(b));
                    if t > PASOS_DE_RESPUESTA || self.tiempos[b] <= t || ocupadas.contains(&b) {
                        continue;
                    }
                    self.tiempos[b] = t;
                    vistas.push(b);
                }
            }
            for c in vistas {
                self.tiempos[c] = SIN_LLEGADA;
            }
        }
        pares.sort();
        let mut ubicados = BTreeSet::new();
        for (_, j, c) in pares {
            if !ubicados.contains(&j) && !tomadas.contains(&c) {
                ubicados.insert(j);
                tomadas.push(c);
                puestos[j].0 = c;
            }
        }
        puestos
    }

    /// Heridas que esperamos hacer menos las que esperamos recibir, en
    /// `RONDAS` rondas. Quien va cayendo golpea cada vez menos. En el primer
    /// choque, la herida de quien llega corriendo también empuja: vale
    /// `EMPUJE` más.
    fn choque(&self, nuestros: &[Parado], rivales: &[Parado]) -> i64 {
        let toca = |a: &Parado, b: &Parado| self.ev.base.contactos[a.0].contains(&b.0);
        // A quién le llega el golpe: en contacto o, con lanza, a dos
        // (contrato 18, §6.1). Los compañeros de al lado siguen siendo los
        // pegados.
        let pega = |a: &Parado, b: &Parado| {
            toca(a, b) || (a.1.alcance() >= 2 && self.ev.base.a_dos(a.0).contains(&b.0))
        };
        let al_lado = |lista: &[Parado], k: usize| {
            lista
                .iter()
                .enumerate()
                .filter(|(j, o)| *j != k && toca(&lista[k], o))
                .count()
        };
        // A quién golpea cada uno: como `golpe_de_pelea`, al más herido; entre
        // iguales, al que más tienen encima y menos compañeros tiene al lado.
        let blancos = |quienes: &[Parado], otros: &[Parado]| -> Vec<Option<(usize, i64)>> {
            let lados: Vec<usize> = (0..otros.len()).map(|j| al_lado(otros, j)).collect();
            let encima: Vec<usize> = otros
                .iter()
                .map(|o| quienes.iter().filter(|q| pega(q, o)).count())
                .collect();
            quienes
                .iter()
                .map(|q| {
                    (0..otros.len())
                        .filter(|&j| pega(q, &otros[j]))
                        .min_by_key(|&j| {
                            (
                                Reverse(otros[j].1.lado.golpes),
                                Reverse(encima[j]),
                                lados[j],
                            )
                        })
                        .map(|j| (j, q.1.hiere(&otros[j].1, lados[j])))
                })
                .collect()
        };
        let golpes_nuestros = blancos(nuestros, rivales);
        let golpes_rivales = blancos(rivales, nuestros);
        let mut vivos_nuestros = vec![HERIDA; nuestros.len()];
        let mut vivos_rivales = vec![HERIDA; rivales.len()];
        let mut valor = 0;
        for ronda in 0..RONDAS {
            let mut hacemos = vec![0; rivales.len()];
            let mut recibimos = vec![0; nuestros.len()];
            for (k, golpe) in golpes_nuestros.iter().enumerate() {
                if let Some((j, dano)) = golpe {
                    hacemos[*j] += dano * vivos_nuestros[k] / HERIDA;
                    if ronda == 0 && nuestros[k].1.impulso {
                        valor += dano * vivos_nuestros[k] / HERIDA * EMPUJE / HERIDA;
                    }
                }
            }
            for (k, golpe) in golpes_rivales.iter().enumerate() {
                if let Some((j, dano)) = golpe
                    && (ronda > 0 || rivales[k].1.atento)
                {
                    recibimos[*j] += dano * vivos_rivales[k] / HERIDA;
                    if ronda == 0 && rivales[k].1.impulso {
                        valor -= dano * vivos_rivales[k] / HERIDA * EMPUJE / HERIDA;
                    }
                }
            }
            valor += hacemos.iter().sum::<i64>() - recibimos.iter().sum::<i64>();
            for (vivo, (dano, (_, c))) in vivos_rivales.iter_mut().zip(hacemos.iter().zip(rivales))
            {
                *vivo = (*vivo - dano / c.vidas()).max(0);
            }
            for (vivo, (dano, (_, c))) in vivos_nuestros
                .iter_mut()
                .zip(recibimos.iter().zip(nuestros))
            {
                *vivo = (*vivo - dano / c.vidas()).max(0);
            }
        }
        valor
    }
}

#[cfg(test)]
mod pruebas_equipo {
    use super::*;

    /// Con espada y sin armadura, la carga estima lo de siempre: las caras
    /// de `15 + defensa + compañeros − ataque` sobre 20.
    #[test]
    fn con_espada_y_sin_armadura_estima_lo_de_siempre() {
        let espada = Equipo {
            principal: Some(Arma::Espada),
            ..Equipo::default()
        };
        let c = |ataque, defensa, golpes| Combatiente {
            lado: Lado {
                ataque,
                defensa,
                golpes,
                equipo: espada,
                con_el_arco: false,
            },
            alcance: 1,
            atento: true,
            impulso: false,
        };
        for (ataque, defensa) in [(0, 0), (2, 0), (0, 2), (2, 2)] {
            for golpes in [0, 1] {
                for companeros in 0..=3 {
                    let (yo, otro) = (c(ataque, 0, golpes), c(0, defensa, golpes));
                    let bono = companeros.min(BONO_JUNTOS_MAXIMO) as i64;
                    let penalidad = if golpes > 0 { 2 } else { 0 };
                    let necesita = 15 + i64::from(defensa) + bono - (i64::from(ataque) - penalidad);
                    let antes = (21 - necesita).clamp(1, 19) * HERIDA / 20;
                    assert_eq!(yo.hiere(&otro, companeros), antes);
                }
            }
        }
    }
}
