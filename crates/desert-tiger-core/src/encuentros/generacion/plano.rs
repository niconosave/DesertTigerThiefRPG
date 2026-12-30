//! El plano: todo lo que el escenario sabe antes de tener participantes, y
//! las herramientas de dibujo con que lo escribe una receta (contrato 15,
//! sección 4.4).
use super::super::*;

/// Rectángulo de la planta, con los extremos incluidos.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Zona {
    pub x0: u16,
    pub y0: u16,
    pub x1: u16,
    pub y1: u16,
}
impl Zona {
    pub(crate) fn nueva(x0: u16, y0: u16, x1: u16, y1: u16) -> Self {
        Self { x0, y0, x1, y1 }
    }
    pub(crate) fn casilla(x: u16, y: u16) -> Self {
        Self::nueva(x, y, x, y)
    }
    pub(crate) fn contiene(self, x: u16, y: u16) -> bool {
        (self.x0..=self.x1).contains(&x) && (self.y0..=self.y1).contains(&y)
    }
}

/// Lugares con significado que deja la receta.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub(crate) enum Punto {
    Honor,
    /// Donde se guarda un tesoro.
    Tesoro,
    /// Donde se tiene a los prisioneros.
    Cautiverio,
}

/// Alto de la columna que escribe `rellenar` sobre el nivel del suelo: la
/// losa y dos celdas de aire para pararse, o tres de muro.
const ALTO_COLUMNA: u16 = 3;
/// Lo que hay debajo de la losa cuando hay subsuelo.
const ROCA: Celda = Celda::Solido(MaterialLocal::Piedra);

#[derive(Clone, Debug)]
pub(crate) struct Plano {
    pub ancho: u16,
    pub alto: u16,
    pub altura: u16,
    pub celdas: Vec<Celda>,
    /// z de la losa de la planta baja; 0 si no hay nada debajo. Lo de abajo
    /// es tierra maciza hasta que se excava.
    pub nivel: u16,
    pub elementos: Vec<ElementoLocal>,
    /// Espacios y conexiones; los pasos los completa el análisis.
    pub contexto: ContextoLocal,
    pub puntos: BTreeMap<Punto, Posicion>,
    /// Salida del grupo, en un borde.
    pub entrada: Posicion,
    /// Espacio donde está la entrada: lo único que el grupo conoce al llegar.
    pub espacio_entrada: IdEspacio,
    /// Espacio donde están el jefe y el blanco.
    pub espacio_blanco: IdEspacio,
    /// Los espacios del asentamiento (el palacio, el campamento): donde
    /// están las entradas que se vigilan. Vacío si no hay asentamiento
    /// (contrato 15, 4.14).
    pub asentamiento: BTreeSet<IdEspacio>,
    /// Los lugares con nombre que se exponen a Lua (`entrada`, `objetivo`).
    pub referencias: Vec<(String, Posicion)>,
    /// Los adornos (contrato 15, 4.15).
    pub adornos: Vec<(Posicion, Adorno)>,
    /// Adornos que van después de amueblar, si su casilla sigue libre.
    pub al_final: Vec<(Posicion, Adorno)>,
    /// Para qué es cada espacio: decide sus adornos.
    pub usos: Vec<(IdEspacio, super::Uso)>,
    /// Los puestos del mercado, a la altura de quien se para junto a ellos
    /// (contrato 15, 4.16).
    pub puestos_de_mercado: Vec<Posicion>,
}

impl Plano {
    /// Plano vacío: todo aire.
    pub(crate) fn nuevo(ancho: u16, alto: u16, altura: u16) -> Result<Self, ErrorEncuentro> {
        if !(1..=MAX_ANCHO).contains(&ancho)
            || !(1..=MAX_PROFUNDIDAD).contains(&alto)
            || !(ALTO_COLUMNA..=MAX_ALTURA).contains(&altura)
        {
            return Err("plano fuera de los límites".into());
        }
        Ok(Self {
            ancho,
            alto,
            altura,
            celdas: vec![Celda::Aire; usize::from(ancho) * usize::from(alto) * usize::from(altura)],
            nivel: 0,
            elementos: vec![],
            contexto: ContextoLocal::default(),
            puntos: BTreeMap::new(),
            entrada: Posicion { x: 0, y: 0, z: 1 },
            espacio_entrada: IdEspacio(0),
            espacio_blanco: IdEspacio(0),
            asentamiento: BTreeSet::new(),
            referencias: vec![],
            adornos: vec![],
            al_final: vec![],
            usos: vec![],
            puestos_de_mercado: vec![],
        })
    }

    fn indice(&self, p: Posicion) -> Option<usize> {
        (p.x < self.ancho && p.y < self.alto && p.z < self.altura).then(|| {
            (usize::from(p.z) * usize::from(self.alto) + usize::from(p.y)) * usize::from(self.ancho)
                + usize::from(p.x)
        })
    }

    pub(crate) fn celda(&self, p: Posicion) -> Option<Celda> {
        self.indice(p).map(|i| self.celdas[i])
    }
    #[cfg(test)]
    pub(crate) fn celdas_en(&self, x: u16, y: u16, z: u16) -> Option<Celda> {
        self.celda(Posicion { x, y, z })
    }

    /// Escribe una sola celda; fuera del plano no hace nada.
    pub(crate) fn poner(&mut self, p: Posicion, celda: Celda) {
        if let Some(i) = self.indice(p) {
            self.celdas[i] = celda;
        }
    }

    /// Sube el nivel del suelo a `nivel` y llena de roca todo lo que queda
    /// debajo de la losa, para excavarlo después. La roca tapa la vista.
    pub(crate) fn con_subsuelo(&mut self, nivel: u16) -> Result<(), ErrorEncuentro> {
        self.nivelar(nivel)?;
        let zona = Zona::nueva(0, 0, self.ancho - 1, self.alto - 1);
        self.subsuelo_macizo(zona);
        self.columnas(zona, nivel, nivel, Celda::Suelo);
        Ok(())
    }

    /// Pone el nivel del suelo en `nivel` sin escribir celdas: lo que se
    /// dibuja después con `rellenar`, `levantar` o `muro_con_aberturas` va
    /// sobre esa losa. Un asentamiento sobre una ladera lo usa con la altura
    /// de su recinto.
    pub(crate) fn nivelar(&mut self, nivel: u16) -> Result<(), ErrorEncuentro> {
        if nivel + ALTO_COLUMNA > self.altura {
            return Err("nivel más alto que el plano".into());
        }
        self.nivel = nivel;
        Ok(())
    }

    /// Roca debajo de la losa del nivel.
    fn subsuelo_macizo(&mut self, zona: Zona) {
        self.roca_bajo(zona, self.nivel);
    }

    /// Roca debajo de la losa en `piso`.
    fn roca_bajo(&mut self, zona: Zona, piso: u16) {
        if piso > 0 {
            self.columnas(zona, 0, piso - 1, ROCA);
        }
    }

    /// Agua de `profundidad` casillas sobre la losa en `fondo`, con roca
    /// debajo y aire encima hasta el tope de la tierra (contrato 15, 4.4).
    pub(crate) fn inundar(&mut self, zona: Zona, fondo: u16, profundidad: u16, agua: Agua) {
        let tope = (fondo + ALTO_COLUMNA - 1).max(fondo + profundidad + 2);
        self.roca_bajo(zona, fondo);
        self.columnas(zona, fondo, fondo, Celda::Suelo);
        self.columnas(zona, fondo + 1, fondo + profundidad, Celda::Agua(agua));
        self.columnas(zona, fondo + profundidad + 1, tope, Celda::Aire);
    }

    /// Cambia el rumbo de todos los ríos.
    fn cambiar_rumbos(&mut self, cambio: fn(Rumbo) -> Rumbo) {
        for c in &mut self.celdas {
            if let Celda::Agua(Agua::Rio(r)) = c {
                *r = cambio(*r);
            }
        }
    }

    /// Escribe `celda` de `z0` a `z1` (incluidos) en cada casilla de la zona.
    fn columnas(&mut self, zona: Zona, z0: u16, z1: u16, celda: Celda) {
        for y in zona.y0..=zona.y1.min(self.alto.saturating_sub(1)) {
            for x in zona.x0..=zona.x1.min(self.ancho.saturating_sub(1)) {
                for z in z0..=z1 {
                    self.poner(Posicion { x, y, z }, celda);
                }
            }
        }
    }

    /// Escribe la columna de cada casilla de la zona, desde z 0 hasta dos
    /// por encima del nivel: `Suelo` es roca debajo, la losa en el nivel y
    /// aire encima; `Muro` (o un sólido) llena toda la columna; `Vacio` o
    /// `Aire` la deja vacía. Con `nivel` 0 es la losa en z 0 y el muro de z 0
    /// a 2.
    pub(crate) fn rellenar(&mut self, zona: Zona, celda: Celda) {
        self.rellenar_sobre(zona, celda, self.nivel);
    }

    /// Como `rellenar`, con la losa en `piso` en vez de en el nivel: las
    /// terrazas de una ladera.
    pub(crate) fn rellenar_sobre(&mut self, zona: Zona, celda: Celda, piso: u16) {
        let tope = piso + ALTO_COLUMNA - 1;
        match celda {
            Celda::Suelo => {
                self.roca_bajo(zona, piso);
                self.columnas(zona, piso, piso, Celda::Suelo);
                self.columnas(zona, piso + 1, tope, Celda::Aire);
            }
            Celda::Muro | Celda::Solido(_) => self.columnas(zona, 0, tope, Celda::Muro),
            _ => self.columnas(zona, 0, tope, Celda::Aire),
        }
    }

    /// Vacía la tierra entre `piso` y el nivel del suelo: deja la losa en
    /// `piso`, aire encima y la losa del nivel como techo. Para caminar
    /// adentro, `piso + 3` no puede pasar del nivel.
    pub(crate) fn excavar(&mut self, zona: Zona, piso: u16) {
        self.columnas(zona, piso, piso, Celda::Suelo);
        if piso + 1 < self.nivel {
            self.columnas(zona, piso + 1, self.nivel - 1, Celda::Aire);
        }
    }

    /// Muro desde la losa del nivel hasta `hasta`, para las paredes de más de
    /// un piso. Lo que haya debajo del nivel no se toca.
    pub(crate) fn levantar(&mut self, zona: Zona, hasta: u16) {
        self.columnas(zona, self.nivel, hasta, Celda::Muro);
    }

    /// Registra un espacio que ocupa la zona en toda la altura.
    pub(crate) fn espacio(&mut self, nombre: &str, zona: Zona) -> IdEspacio {
        let id = IdEspacio(self.contexto.espacios.len() as u16);
        self.contexto.espacios.push(EspacioLocal {
            id,
            nombre: nombre.into(),
            min: Posicion {
                x: zona.x0,
                y: zona.y0,
                z: 0,
            },
            max: Posicion {
                x: zona.x1,
                y: zona.y1,
                z: self.altura - 1,
            },
        });
        id
    }

    /// El espacio de una posición: el primero registrado que la contiene.
    pub(crate) fn espacio_en(&self, p: Posicion) -> Option<IdEspacio> {
        self.contexto
            .espacios
            .iter()
            .find(|e| {
                (e.min.x..=e.max.x).contains(&p.x)
                    && (e.min.y..=e.max.y).contains(&p.y)
                    && (e.min.z..=e.max.z).contains(&p.z)
            })
            .map(|e| e.id)
    }

    /// Dónde se puede parar una ficha: aire en la casilla y encima, y algo
    /// firme debajo.
    pub(crate) fn pisable(&self, p: Posicion) -> bool {
        p.z > 0
            && self.celda(p) == Some(Celda::Aire)
            && self.celda(Posicion { z: p.z + 1, ..p }) == Some(Celda::Aire)
            && matches!(
                self.celda(Posicion { z: p.z - 1, ..p }),
                Some(Celda::Suelo | Celda::Muro | Celda::Solido(_))
            )
    }

    /// Registra un espacio que ocupa la zona solo entre `z0` y `z1`
    /// (incluidos), para espacios apilados: un ala y su primer piso, o el
    /// calabozo debajo.
    pub(crate) fn espacio_entre(
        &mut self,
        nombre: &str,
        zona: Zona,
        z0: u16,
        z1: u16,
    ) -> IdEspacio {
        let id = self.espacio(nombre, zona);
        let e = &mut self.contexto.espacios[usize::from(id.0)];
        e.min.z = z0;
        e.max.z = z1;
        id
    }

    /// Un adorno que pone la receta misma (el mástil de un barco, la
    /// fogata): donde se para una ficha, o en el aire si es de arriba.
    pub(crate) fn adorno(&mut self, posicion: Posicion, adorno: Adorno) {
        self.adornos.retain(|(q, _)| *q != posicion);
        self.adornos.push((posicion, adorno));
    }

    /// Un adorno que se pone después de amueblar, solo si su casilla sigue
    /// libre (el cordón, plan 075).
    pub(crate) fn adorno_si_libre(&mut self, posicion: Posicion, adorno: Adorno) {
        self.al_final.push((posicion, adorno));
    }

    /// Para qué es un espacio.
    pub(crate) fn uso(&mut self, espacio: IdEspacio, uso: super::Uso) {
        self.usos.push((espacio, uso));
    }

    /// Una ventana en la casilla de una pared a la altura del pie: aire
    /// para ver y tirar, con muro encima, y el adorno que no deja pasar.
    pub(crate) fn ventana(&mut self, posicion: Posicion) {
        self.poner(posicion, Celda::Aire);
        self.poner(
            Posicion {
                z: posicion.z + 1,
                ..posicion
            },
            Celda::Muro,
        );
        self.adorno(posicion, Adorno::Ventana);
    }

    /// Una aspillera: como la ventana, pero no se pasa (contrato 20, §5.2).
    pub(crate) fn aspillera(&mut self, posicion: Posicion) {
        self.ventana(posicion);
        self.adorno(posicion, Adorno::Aspillera);
    }

    /// Le pone a una puerta una cerradura de este tipo, con la llave echada
    /// (contrato 20, §11.1).
    pub(crate) fn cerradura(
        &mut self,
        puerta: IdElementoLocal,
        tipo: TipoCerradura,
    ) -> Result<(), ErrorEncuentro> {
        match self.elementos.iter_mut().find(|e| e.id == puerta) {
            Some(ElementoLocal {
                clase: ClaseElemento::PuertaManual { cerradura, .. },
                ..
            }) => {
                *cerradura = Some(Cerradura { tipo, echada: true });
                Ok(())
            }
            _ => Err("cerradura sin puerta".into()),
        }
    }

    /// Mientras la gente duerme, las puertas de calle y las reforzadas
    /// tienen la llave echada (diseño de las puertas de calle, §3.2). Las
    /// que ya tenían cerradura la conservan.
    pub(crate) fn echar_llaves(&mut self) {
        for e in &mut self.elementos {
            if let ClaseElemento::PuertaManual {
                tipo: TipoPuerta::Calle | TipoPuerta::Reforzada,
                cerradura: cerradura @ None,
                ..
            } = &mut e.clase
            {
                *cerradura = Some(Cerradura {
                    tipo: TipoCerradura::DeGuardas,
                    echada: true,
                });
            }
        }
    }

    /// Registra una conexión con el número siguiente.
    pub(crate) fn conexion(
        &mut self,
        desde: IdEspacio,
        hasta: IdEspacio,
        recorrido: Vec<Posicion>,
    ) -> IdConexion {
        let id = IdConexion(self.contexto.conexiones.len() as u16);
        self.contexto.conexiones.push(ConexionLocal {
            id,
            desde,
            hasta,
            recorrido,
            control: None,
            salida: false,
        });
        id
    }

    /// Suelo elevado en `z` sobre la zona, sostenido por pilares de muro
    /// desde el suelo hasta debajo de la plataforma.
    pub(crate) fn plataforma(&mut self, zona: Zona, z: u16, apoyos: &[(u16, u16)]) {
        for y in zona.y0..=zona.y1 {
            for x in zona.x0..=zona.x1 {
                self.poner(Posicion { x, y, z }, Celda::Suelo);
            }
        }
        for &(x, y) in apoyos {
            for altura in 1..z {
                self.poner(Posicion { x, y, z: altura }, Celda::Muro);
            }
        }
    }

    /// Escalones: cada posición del recorrido es donde se para una ficha, y
    /// su apoyo es el suelo justo debajo. Deja libre el hueco: la casilla de
    /// cada escalón y las dos de encima, así se puede bajar a un subsuelo o
    /// subir atravesando una losa. Registra la conexión entre los dos
    /// espacios que separa.
    pub(crate) fn escalera(
        &mut self,
        recorrido: Vec<Posicion>,
        separa: (IdEspacio, IdEspacio),
    ) -> IdConexion {
        for p in &recorrido {
            for z in p.z..=p.z + 2 {
                self.poner(Posicion { z, ..*p }, Celda::Aire);
            }
            if let Some(z) = p.z.checked_sub(1) {
                self.poner(Posicion { z, ..*p }, Celda::Suelo);
            }
        }
        self.conexion(separa.0, separa.1, recorrido)
    }

    /// Muro de una casilla de grueso sobre `linea`, desde la losa del nivel
    /// hasta `hasta`, con huecos. Cada hueco (`aberturas`, dentro de la
    /// línea) deja la losa, dos celdas de aire para pasar y el muro encima,
    /// y es una conexión entre los dos espacios de `separa`.
    pub(crate) fn muro_con_aberturas(
        &mut self,
        linea: Zona,
        hasta: u16,
        aberturas: &[Zona],
        separa: (IdEspacio, IdEspacio),
    ) -> Vec<IdConexion> {
        self.levantar(linea, hasta);
        let piso = self.nivel;
        aberturas
            .iter()
            .map(|&hueco| {
                self.columnas(hueco, piso, piso, Celda::Suelo);
                self.columnas(hueco, piso + 1, piso + 2, Celda::Aire);
                let recorrido = (hueco.y0..=hueco.y1)
                    .flat_map(|y| {
                        (hueco.x0..=hueco.x1).map(move |x| Posicion { x, y, z: piso + 1 })
                    })
                    .collect();
                self.conexion(separa.0, separa.1, recorrido)
            })
            .collect()
    }

    /// Una `PuertaManual` cerrada en el hueco de una conexión de una sola
    /// casilla, que pasa a controlarla.
    pub(crate) fn puerta(
        &mut self,
        conexion: IdConexion,
    ) -> Result<IdElementoLocal, ErrorEncuentro> {
        self.puerta_de(conexion, TipoPuerta::Adentro)
    }

    /// Una puerta de este tipo (diseño de las puertas de calle, §3.1).
    pub(crate) fn puerta_de(
        &mut self,
        conexion: IdConexion,
        tipo: TipoPuerta,
    ) -> Result<IdElementoLocal, ErrorEncuentro> {
        let c = self
            .contexto
            .conexiones
            .get_mut(usize::from(conexion.0))
            .ok_or("puerta sobre una conexión que no existe")?;
        let [posicion] = c.recorrido[..] else {
            return Err("una puerta cierra un hueco de una casilla".into());
        };
        let id = IdElementoLocal(self.elementos.len() as u16);
        c.control = Some(id);
        self.elementos.push(ElementoLocal {
            id,
            clase: ClaseElemento::PuertaManual {
                conexion,
                tipo,
                estado: EstadoPuerta::Cerrada,
                cerradura: None,
                derribada: false,
            },
            posicion,
            alto: 2,
            definido: true,
        });
        Ok(id)
    }

    /// Pone `celda` en `porcentaje` de cada cien casillas de la zona,
    /// recorridas por filas, salteando las de `respetar`.
    pub(crate) fn dispersar(
        &mut self,
        celda: Celda,
        zona: Zona,
        porcentaje: usize,
        respetar: &[Zona],
        azar: &mut dyn FuenteAzar,
    ) -> Result<(), ErrorEncuentro> {
        for (x, y) in sembrar(zona, porcentaje, respetar, azar)? {
            self.rellenar(Zona::casilla(x, y), celda);
        }
        Ok(())
    }

    pub(crate) fn punto(&mut self, punto: Punto, posicion: Posicion) {
        self.puntos.insert(punto, posicion);
    }

    /// Mueve cada casilla con `f`, que recibe `(x, y)` y devuelve su lugar
    /// nuevo en un plano de `ancho × alto`: celdas, elementos, espacios,
    /// conexiones, puntos y entrada.
    fn transformar(&mut self, ancho: u16, alto: u16, f: impl Fn(u16, u16) -> (u16, u16)) {
        let mover = |p: Posicion| {
            let (x, y) = f(p.x, p.y);
            Posicion { x, y, z: p.z }
        };
        let mut celdas = vec![Celda::Aire; self.celdas.len()];
        for z in 0..self.altura {
            for y in 0..self.alto {
                for x in 0..self.ancho {
                    let origen = Posicion { x, y, z };
                    let destino = mover(origen);
                    let i = (usize::from(z) * usize::from(alto) + usize::from(destino.y))
                        * usize::from(ancho)
                        + usize::from(destino.x);
                    celdas[i] = self.celdas[self.indice(origen).expect("dentro del plano")];
                }
            }
        }
        self.celdas = celdas;
        for e in &mut self.elementos {
            e.posicion = mover(e.posicion);
        }
        for e in &mut self.contexto.espacios {
            let (a, b) = (mover(e.min), mover(e.max));
            e.min = Posicion {
                x: a.x.min(b.x),
                y: a.y.min(b.y),
                z: e.min.z,
            };
            e.max = Posicion {
                x: a.x.max(b.x),
                y: a.y.max(b.y),
                z: e.max.z,
            };
        }
        for c in &mut self.contexto.conexiones {
            for q in &mut c.recorrido {
                *q = mover(*q);
            }
        }
        for c in &mut self.contexto.caminos {
            for q in &mut c.casillas {
                *q = mover(*q);
            }
        }
        for q in self.puntos.values_mut() {
            *q = mover(*q);
        }
        for (_, q) in &mut self.referencias {
            *q = mover(*q);
        }
        for q in &mut self.puestos_de_mercado {
            *q = mover(*q);
        }
        for (q, _) in self.adornos.iter_mut().chain(self.al_final.iter_mut()) {
            *q = mover(*q);
        }
        self.entrada = mover(self.entrada);
        self.ancho = ancho;
        self.alto = alto;
    }

    /// Gira el plano un cuarto de vuelta: lo que estaba al oeste queda al
    /// norte.
    pub(crate) fn girar(&mut self) {
        let alto = self.alto;
        self.transformar(self.alto, self.ancho, |x, y| (alto - 1 - y, x));
        self.cambiar_rumbos(Rumbo::girado);
        // El cordón horizontal pasa a vertical y al revés.
        for (_, a) in self.adornos.iter_mut().chain(self.al_final.iter_mut()) {
            *a = match *a {
                Adorno::CordonHorizontal => Adorno::CordonVertical,
                Adorno::CordonVertical => Adorno::CordonHorizontal,
                otro => otro,
            };
        }
    }

    /// Refleja el plano de norte a sur.
    pub(crate) fn reflejar(&mut self) {
        let alto = self.alto;
        self.transformar(self.ancho, self.alto, |x, y| (x, alto - 1 - y));
        self.cambiar_rumbos(Rumbo::reflejado);
    }

    /// Una de las ocho orientaciones, al azar. Las recetas se dibujan con la
    /// entrada al oeste; así la entrada puede quedar en cualquier borde.
    pub(crate) fn orientar(&mut self, azar: &mut dyn FuenteAzar) -> Result<(), ErrorEncuentro> {
        let orientacion = sortear(azar, 8)?;
        for _ in 0..orientacion % 4 {
            self.girar();
        }
        if orientacion >= 4 {
            self.reflejar();
        }
        Ok(())
    }
}

/// Elige `porcentaje` de cada cien casillas de la zona, recorridas por
/// filas, salteando las de `respetar`.
pub(crate) fn sembrar(
    zona: Zona,
    porcentaje: usize,
    respetar: &[Zona],
    azar: &mut dyn FuenteAzar,
) -> Result<Vec<(u16, u16)>, ErrorEncuentro> {
    let mut v = vec![];
    for y in zona.y0..=zona.y1 {
        for x in zona.x0..=zona.x1 {
            if respetar.iter().any(|r| r.contiene(x, y)) {
                continue;
            }
            if sortear(azar, 100)? < porcentaje {
                v.push((x, y));
            }
        }
    }
    Ok(v)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn rellenar_escribe_columnas() {
        let mut p = Plano::nuevo(4, 3, 5).unwrap();
        p.rellenar(Zona::nueva(0, 0, 3, 2), Celda::Suelo);
        p.rellenar(Zona::casilla(1, 1), Celda::Muro);
        p.rellenar(Zona::casilla(2, 1), Celda::Vacio);
        let en = |p: &Plano, x, y, z| p.celda(Posicion { x, y, z }).unwrap();
        assert_eq!(en(&p, 0, 0, 0), Celda::Suelo);
        assert_eq!(en(&p, 0, 0, 1), Celda::Aire);
        assert!((0..3).all(|z| en(&p, 1, 1, z) == Celda::Muro));
        assert_eq!(en(&p, 1, 1, 3), Celda::Aire);
        assert!((0..5).all(|z| en(&p, 2, 1, z) == Celda::Aire));
        // Volver a rellenar con suelo limpia el muro de toda la columna.
        p.rellenar(Zona::casilla(1, 1), Celda::Suelo);
        assert_eq!(en(&p, 1, 1, 0), Celda::Suelo);
        assert!((1..3).all(|z| en(&p, 1, 1, z) == Celda::Aire));
    }

    #[test]
    fn dispersar_respeta_zonas_y_porcentaje() {
        struct Siempre(usize);
        impl FuenteAzar for Siempre {
            fn elegir_indice(
                &mut self,
                _: std::num::NonZeroUsize,
            ) -> Result<usize, crate::azar::ErrorFuenteAzar> {
                Ok(self.0)
            }
        }
        let mut p = Plano::nuevo(6, 4, 4).unwrap();
        p.rellenar(Zona::nueva(0, 0, 5, 3), Celda::Suelo);
        let libre = Zona::nueva(0, 1, 5, 1);
        p.dispersar(
            Celda::Muro,
            Zona::nueva(0, 0, 5, 3),
            10,
            &[libre],
            &mut Siempre(5),
        )
        .unwrap();
        let muro = |p: &Plano, x, y| p.celda(Posicion { x, y, z: 0 }) == Some(Celda::Muro);
        assert!(muro(&p, 0, 0) && muro(&p, 5, 3));
        assert!((0..6).all(|x| !muro(&p, x, 1)));
        // Con un sorteo por encima del porcentaje no pone nada.
        let mut q = Plano::nuevo(6, 4, 4).unwrap();
        q.rellenar(Zona::nueva(0, 0, 5, 3), Celda::Suelo);
        q.dispersar(
            Celda::Muro,
            Zona::nueva(0, 0, 5, 3),
            10,
            &[],
            &mut Siempre(10),
        )
        .unwrap();
        assert!(!muro(&q, 0, 0));
    }

    #[test]
    fn espacios_y_conexiones_se_numeran_en_orden() {
        let mut p = Plano::nuevo(10, 5, 4).unwrap();
        let a = p.espacio("a", Zona::nueva(0, 0, 4, 4));
        let b = p.espacio("b", Zona::nueva(5, 0, 9, 4));
        assert_eq!((a, b), (IdEspacio(0), IdEspacio(1)));
        assert_eq!(p.contexto.espacios[1].max, Posicion { x: 9, y: 4, z: 3 });
        let c = p.conexion(a, b, vec![Posicion { x: 5, y: 2, z: 1 }]);
        assert_eq!(c, IdConexion(0));
        assert_eq!(p.contexto.conexiones[0].desde, a);
    }

    #[test]
    fn plataforma_con_escalera_es_geometria_valida() {
        let mut p = Plano::nuevo(12, 7, 8).unwrap();
        p.rellenar(Zona::nueva(0, 0, 11, 6), Celda::Suelo);
        let abajo = p.espacio("abajo", Zona::nueva(0, 0, 5, 6));
        let arriba = p.espacio("arriba", Zona::nueva(6, 0, 11, 6));
        p.plataforma(
            Zona::nueva(6, 1, 10, 5),
            3,
            &[(6, 1), (10, 1), (6, 5), (10, 5)],
        );
        let escalera = p.escalera(
            vec![
                Posicion { x: 3, y: 3, z: 1 },
                Posicion { x: 4, y: 3, z: 2 },
                Posicion { x: 5, y: 3, z: 3 },
                Posicion { x: 6, y: 3, z: 4 },
            ],
            (abajo, arriba),
        );
        assert_eq!(p.celda(Posicion { x: 5, y: 3, z: 2 }), Some(Celda::Suelo));
        assert_eq!(p.celda(Posicion { x: 6, y: 1, z: 2 }), Some(Celda::Muro));
        assert_eq!(p.contexto.conexiones[0].id, escalera);
        let encuentro = Encuentro::desde_plano_de_prueba(p);
        assert_eq!(encuentro.validar_geometria(), Ok(()));
    }

    #[test]
    fn con_subsuelo_la_columna_sube_con_el_nivel() {
        let mut p = Plano::nuevo(3, 1, 8).unwrap();
        p.con_subsuelo(3).unwrap();
        p.rellenar(Zona::casilla(0, 0), Celda::Suelo);
        p.rellenar(Zona::casilla(1, 0), Celda::Muro);
        p.rellenar(Zona::casilla(2, 0), Celda::Vacio);
        let en = |p: &Plano, x, z| p.celda(Posicion { x, y: 0, z }).unwrap();
        assert!((0..3).all(|z| en(&p, 0, z) == ROCA));
        assert_eq!(en(&p, 0, 3), Celda::Suelo);
        assert!((4..8).all(|z| en(&p, 0, z) == Celda::Aire));
        assert!((0..=5).all(|z| en(&p, 1, z) == Celda::Muro));
        assert_eq!(en(&p, 1, 6), Celda::Aire);
        assert!((0..8).all(|z| en(&p, 2, z) == Celda::Aire));
        assert!(Plano::nuevo(3, 1, 5).unwrap().con_subsuelo(3).is_err());
    }

    #[test]
    fn a_una_terraza_se_sube_solo_por_su_rampa() {
        let mut p = Plano::nuevo(8, 3, 8).unwrap();
        p.rellenar(Zona::nueva(0, 0, 3, 2), Celda::Suelo);
        p.rellenar_sobre(Zona::nueva(4, 0, 7, 2), Celda::Suelo, 2);
        p.rellenar_sobre(Zona::casilla(6, 0), Celda::Muro, 2);
        let ladera = p.espacio("ladera", Zona::nueva(0, 0, 7, 2));
        let en = |x, y, z| Posicion { x, y, z };
        assert_eq!(p.celda(en(5, 1, 1)), Some(ROCA));
        assert_eq!(p.celda(en(5, 1, 2)), Some(Celda::Suelo));
        assert_eq!(
            p.celda(en(6, 0, 4)),
            Some(Celda::Muro),
            "roca sobre la terraza"
        );
        let mut sin_rampa = p.clone();
        sin_rampa.entrada = en(0, 1, 1);
        let alcanzadas = |p: Plano| {
            let e = Encuentro::desde_plano_de_prueba(p);
            assert_eq!(e.validar_geometria(), Ok(()));
            let mut vistos = BTreeSet::from([e.entrada]);
            let mut cola = vec![e.entrada];
            while let Some(q) = cola.pop() {
                for v in e.vecinos(q) {
                    if vistos.insert(v) {
                        cola.push(v);
                    }
                }
            }
            vistos
        };
        let arriba = en(7, 1, 3);
        assert!(!alcanzadas(sin_rampa).contains(&arriba));
        p.escalera(
            vec![en(2, 1, 1), en(3, 1, 2), en(4, 1, 3)],
            (ladera, ladera),
        );
        p.entrada = en(0, 1, 1);
        let vistos = alcanzadas(p);
        assert!(vistos.contains(&arriba));
        assert!(!vistos.contains(&en(6, 0, 3)), "la roca no se pisa");
    }

    #[test]
    fn una_sala_excavada_se_alcanza_bajando_una_escalera() {
        let mut p = Plano::nuevo(10, 5, 8).unwrap();
        p.con_subsuelo(3).unwrap();
        p.rellenar(Zona::nueva(0, 0, 9, 4), Celda::Suelo);
        let calle = p.espacio_entre("calle", Zona::nueva(0, 0, 9, 4), 4, 7);
        let sotano = p.espacio_entre("sótano", Zona::nueva(5, 1, 9, 3), 0, 3);
        p.excavar(Zona::nueva(5, 1, 9, 3), 0);
        p.levantar(Zona::nueva(0, 0, 9, 0), 5);
        p.escalera(
            vec![
                Posicion { x: 2, y: 2, z: 4 },
                Posicion { x: 3, y: 2, z: 3 },
                Posicion { x: 4, y: 2, z: 2 },
                Posicion { x: 5, y: 2, z: 1 },
            ],
            (calle, sotano),
        );
        p.entrada = Posicion { x: 0, y: 4, z: 4 };
        assert_eq!(
            p.celda(Posicion { x: 7, y: 2, z: 3 }),
            Some(Celda::Suelo),
            "techo"
        );
        assert_eq!(p.celda(Posicion { x: 4, y: 0, z: 5 }), Some(Celda::Muro));
        let e = Encuentro::desde_plano_de_prueba(p);
        assert_eq!(e.validar_geometria(), Ok(()));
        // Los dos espacios apilados no se confunden.
        assert_eq!(e.espacio_en(Posicion { x: 7, y: 2, z: 1 }), Some(sotano));
        assert_eq!(e.espacio_en(Posicion { x: 7, y: 2, z: 4 }), Some(calle));
        // Desde la calle se llega caminando al fondo del sótano.
        let inicio = Posicion { x: 0, y: 4, z: 4 };
        let fondo = Posicion { x: 9, y: 3, z: 1 };
        let mut vistos = BTreeSet::from([inicio]);
        let mut cola = vec![inicio];
        while let Some(q) = cola.pop() {
            for v in e.vecinos(q) {
                if vistos.insert(v) {
                    cola.push(v);
                }
            }
        }
        assert!(vistos.contains(&fondo));
        // Y en el sótano no se camina sobre la calle: el techo está entero
        // salvo el hueco de la escalera.
        assert!(!vistos.contains(&Posicion { x: 7, y: 2, z: 2 }));
    }

    #[test]
    fn un_muro_con_aberturas_conecta_y_su_puerta_lo_cierra() {
        let mut p = Plano::nuevo(9, 5, 6).unwrap();
        p.rellenar(Zona::nueva(0, 0, 8, 4), Celda::Suelo);
        let a = p.espacio("a", Zona::nueva(0, 0, 3, 4));
        let b = p.espacio("b", Zona::nueva(4, 0, 8, 4));
        let huecos = p.muro_con_aberturas(
            Zona::nueva(4, 0, 4, 4),
            4,
            &[Zona::casilla(4, 1), Zona::nueva(4, 3, 4, 4)],
            (a, b),
        );
        assert_eq!(huecos.len(), 2);
        let en = |p: &Plano, y, z| p.celda(Posicion { x: 4, y, z }).unwrap();
        assert!((0..=4).all(|z| en(&p, 0, z) == Celda::Muro));
        assert_eq!(en(&p, 1, 0), Celda::Suelo);
        assert_eq!((en(&p, 1, 1), en(&p, 1, 2)), (Celda::Aire, Celda::Aire));
        assert_eq!(en(&p, 1, 3), Celda::Muro, "dintel");
        let ancho = &p.contexto.conexiones[usize::from(huecos[1].0)];
        assert_eq!((ancho.desde, ancho.hasta, ancho.recorrido.len()), (a, b, 2));
        // La puerta solo cierra un hueco de una casilla.
        assert!(p.puerta(huecos[1]).is_err());
        let puerta = p.puerta(huecos[0]).unwrap();
        assert_eq!(
            p.contexto.conexiones[usize::from(huecos[0].0)].control,
            Some(puerta)
        );
        p.entrada = Posicion { x: 0, y: 2, z: 1 };
        let e = Encuentro::desde_plano_de_prueba(p);
        assert_eq!(e.validar_geometria(), Ok(()));
        assert_eq!(
            e.puerta_cerrada_en(Posicion { x: 4, y: 1, z: 1 }),
            Some(puerta)
        );
    }

    #[test]
    fn girar_y_reflejar_mueven_todo_junto() {
        let mut p = Plano::nuevo(6, 4, 4).unwrap();
        p.rellenar(Zona::nueva(0, 0, 5, 3), Celda::Suelo);
        p.rellenar(Zona::casilla(1, 0), Celda::Muro);
        let a = p.espacio("a", Zona::nueva(0, 0, 2, 3));
        let b = p.espacio("b", Zona::nueva(3, 0, 5, 3));
        p.conexion(a, b, vec![Posicion { x: 3, y: 2, z: 1 }]);
        p.punto(Punto::Honor, Posicion { x: 5, y: 3, z: 1 });
        p.entrada = Posicion { x: 0, y: 2, z: 1 };
        p.contexto.caminos.push(CaminoDeInfiltracion {
            id: IdCamino(0),
            nombre: "prueba".into(),
            casillas: vec![Posicion { x: 0, y: 2, z: 1 }, Posicion { x: 3, y: 2, z: 1 }],
            desde: a,
            hacia: b,
            para: ParaQue::Entrar,
            ojos: Ojos::Aventurero,
            vigilancia: Vigilancia::Poco,
        });
        let original = p.clone();
        p.girar();
        assert_eq!(
            p.contexto.caminos[0].casillas,
            vec![Posicion { x: 1, y: 0, z: 1 }, Posicion { x: 1, y: 3, z: 1 }]
        );
        assert_eq!((p.ancho, p.alto), (4, 6));
        // El oeste queda al norte: la entrada en el borde de arriba.
        assert_eq!(p.entrada, Posicion { x: 1, y: 0, z: 1 });
        assert_eq!(p.celda(Posicion { x: 3, y: 1, z: 0 }), Some(Celda::Muro));
        assert_eq!(p.contexto.espacios[1].min, Posicion { x: 0, y: 3, z: 0 });
        assert_eq!(
            p.contexto.conexiones[0].recorrido,
            vec![Posicion { x: 1, y: 3, z: 1 }]
        );
        for _ in 0..3 {
            p.girar();
        }
        p.reflejar();
        p.reflejar();
        assert_eq!(p.celdas, original.celdas);
        assert_eq!(p.contexto, original.contexto);
        assert_eq!(
            (p.entrada, p.puntos.clone()),
            (original.entrada, original.puntos)
        );
    }
}

/// El plano visto con las reglas del terreno: así la receta arma un camino
/// de infiltración con los mismos pasos que después valida el encuentro
/// (contrato 20, §11.2). Lo que todavía no está, como los muebles, no
/// cuenta: `amueblar` respeta las casillas de los caminos.
impl mundo::terreno::Terreno for Plano {
    fn dimensiones(&self) -> mundo::Dimensiones {
        mundo::Dimensiones {
            ancho: self.ancho,
            alto: self.alto,
            altura: self.altura,
        }
    }
    fn celda(&self, p: Posicion) -> Option<Celda> {
        Plano::celda(self, p)
    }
    fn obstaculo_en(&self, _p: Posicion) -> Option<IdElementoLocal> {
        None
    }
    fn puerta_cerrada_en(&self, p: Posicion) -> Option<IdElementoLocal> {
        self.elementos
            .iter()
            .find(|e| {
                e.posicion == p
                    && matches!(
                        e.clase,
                        ClaseElemento::PuertaManual {
                            estado: EstadoPuerta::Cerrada,
                            ..
                        }
                    )
            })
            .map(|e| e.id)
    }
    fn conexiones_en(&self, p: Posicion) -> impl Iterator<Item = (&ConexionLocal, usize)> {
        self.contexto
            .conexiones
            .iter()
            .filter_map(move |c| c.recorrido.iter().position(|q| *q == p).map(|k| (c, k)))
    }
    fn ventana_en(&self, p: Posicion) -> bool {
        self.adornos
            .iter()
            .any(|(q, a)| *q == p && *a == Adorno::Ventana)
    }
}

impl Plano {
    /// El camino más corto, con los pasos de las reglas, de `desde` a una
    /// casilla donde se puede estar parado que cumple `meta`, sin salir de
    /// las casillas que cumplen `dentro`. Para las cadenas de los caminos de
    /// infiltración que trepan o nadan.
    pub(crate) fn cadena(
        &self,
        desde: Posicion,
        meta: impl Fn(Posicion) -> bool,
        dentro: impl Fn(Posicion) -> bool,
    ) -> Option<Vec<Posicion>> {
        use mundo::terreno;
        if !terreno::suelo(self, desde) {
            return None;
        }
        let mut previa: BTreeMap<Posicion, Option<Posicion>> = BTreeMap::from([(desde, None)]);
        let mut cola = std::collections::VecDeque::from([desde]);
        while let Some(a) = cola.pop_front() {
            if a != desde && meta(a) && terreno::suelo(self, a) {
                let mut camino = vec![a];
                while let Some(Some(b)) = previa.get(camino.last()?) {
                    camino.push(*b);
                }
                camino.reverse();
                return Some(camino);
            }
            for (b, _) in terreno::pasos(self, a).iter() {
                if dentro(*b) && !previa.contains_key(b) {
                    previa.insert(*b, Some(a));
                    cola.push_back(*b);
                }
            }
        }
        None
    }
}
