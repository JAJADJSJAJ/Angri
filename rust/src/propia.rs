//! Etapa 14: una mente que arma sus propios rasgos.
//!
//! En vez de la lista hecha a mano (`rasgos_de`: "me acerco a X", "lo que alivia la
//! necesidad del foco está para allá"), la mente ve **átomos** crudos de dos clases:
//!
//! - **del estado**: franjas del cuerpo, el foco, noche, lluvia, qué hay acá, qué lleva,
//!   qué toca. Tienen un peso por acción.
//! - **de cada movimiento** (egocéntricos, como tener un frente para cada paso posible):
//!   qué hay en la celda a la que lleva, qué ve o huele en esa dirección y a qué
//!   distancia, qué altura tiene, si está tapada o hay fuego, si es hacia donde le
//!   dijeron o hacia donde recuerda algo. Tienen un solo peso, el mismo para los cinco
//!   movimientos (lo que aprende de "comida adelante" vale para cualquier lado).
//!
//! Con eso arma **unidades**: cada átomo solo y un banco de conjunciones de 2 o 3 átomos
//! (pueden mezclar las dos clases: "con hambre" y "comida adelante") que nacen de lo que
//! está viviendo, prefiriendo los átomos raros. Solo se tocan las activas.
//!
//! Plasticidad (generate-and-test; Dohare et al. 2024): cada tanto, las unidades
//! maduras que menos sirven (poco peso, casi nunca activas, o activas casi siempre: no
//! distinguen nada) se reinician con átomos de lo que acaba de pasar. Las de un átomo
//! nunca se reinician.
use crate::azar::Azar;
use crate::config::Config;
use crate::mente::{MOVIMIENTOS, NACC};
use crate::mundo::*;

/// átomos del estado: 0..N_ESTADO; de un movimiento: N_ESTADO..N_ATOMOS
pub const N_ESTADO: usize = 68;
/// (44 de siempre + 49 de DISTANCIA_PROPIA='fina': 42 de "me acerco" y 7 de "me alejo")
pub const N_MOVER: usize = 93;
pub const N_ATOMOS: usize = N_ESTADO + N_MOVER;
const SIN_ATOMO: u16 = u16::MAX;
/// marca de una unidad del estado en la lista de activas (las de movimiento llevan
/// en esos bits para qué movimientos está activa)
const DEL_ESTADO: u8 = 0x80;

#[derive(Clone, Copy)]
pub struct Unidad {
    pub atomos: [u16; 3],
    pub k: u8,      // cuántos átomos (0 = vacía, todavía no nació)
    pub clave: u16, // su átomo más raro al nacer: la unidad se busca solo cuando está ese
    pub mover: bool, // tiene algún átomo de movimiento: un solo peso (w[0]) para los 5
    pub v: f64,
    pub w: [f64; NACC],
    pub util: f64,  // promedio de cuánto pesa cuando está activa
    pub veces: i64, // cuántas veces estuvo activa
    pub nace: i64,  // paso en que nació
    pub q: [f64; NPRED], // (PREDICE_PROPIO) lo que predice de los cambios del cuerpo
}

/// lo que predicen las unidades: suba y baja de cada necesidad. Las primeras 3 (energía, integridad,
/// calor) siempre; (PREDICE_TODAS, paso 5) 1 suma el agua, 2 suma todas. Las que no se usan quedan en 0
/// y los bucles van solo hasta `np`, así con PREDICE_TODAS = 0 la cuenta es la misma de antes.
pub const NPRED: usize = 14;
const PREDICE: [usize; 7] = [crate::mente::ENERGIA, crate::mente::INTEGRIDAD, crate::mente::CALOR, crate::mente::AGUA_N, crate::mente::CANSANCIO, crate::mente::CURIOSIDAD, crate::mente::ESTRES];
fn npred(c: &Config) -> usize {
    match c.predice_todas { 0 => 3, 1 => 4, _ => 7 }
}
const GAMMA_PRED: f64 = 0.9;
/// (paso 6) casillero de `q` donde las unidades de movimiento guardan la salida a la que llevan
const SL: usize = NPRED - 1;
#[inline]
fn lejos_activo(c: &Config) -> bool {
    c.salida_lejos > 0 && c.salida_propia > 0 && c.predice_actor > 0.0 && c.predice_todas < 2
}

impl Unidad {
    fn vacia() -> Unidad {
        Unidad { atomos: [SIN_ATOMO; 3], k: 0, clave: SIN_ATOMO, mover: false, v: 0.0, w: [0.0; NACC], util: 0.0, veces: 0, nace: 0, q: [0.0; NPRED] }
    }
}

/// Lo justo para saber si una unidad está activa, aparte y compacto (8 bytes): así la
/// búsqueda de activas no lee la unidad entera. No se guarda: sale de `unidades`.
#[derive(Clone, Copy)]
struct Forma {
    atomos: [u16; 3],
    k: u8,
    mover: bool,
}

impl Forma {
    fn de(u: &Unidad) -> Forma {
        Forma { atomos: u.atomos, k: u.k, mover: u.mover }
    }
}

/// Lo que siente en un momento, en átomos.
#[derive(Clone, Default, PartialEq)]
pub struct Sentir {
    pub estado: Vec<u16>,     // ordenados
    pub mover: [Vec<u16>; 5], // por movimiento (índices >= N_ESTADO), ordenados
}

pub struct Propia {
    rng: Azar,
    pub unidades: Vec<Unidad>, // las primeras N_ATOMOS son los átomos solos
    indice: Vec<Vec<u32>>,     // átomo -> unidades del banco cuyo primer átomo es ese
    forma: Vec<Forma>,         // copia compacta de la forma de cada unidad
    // lo que sintió en s2 y sus activas: si al elegir siente lo mismo (y no nació nadie), se reusan
    previa: Option<(Sentir, Vec<(u32, u8)>)>,
    // huellas densas por unidad; `huella` lista las que no están en cero
    ev: Vec<f64>,
    ew: Vec<[f64; NACC]>,
    marca: Vec<bool>,
    huella: Vec<u32>,
    cuenta: Vec<i64>, // cuántas veces estuvo cada átomo (su frecuencia = cuenta / t)
    ahora: Sentir,     // lo de s (al elegir)
    activas: Vec<(u32, u8)>,
    elegida: usize,
    pub vs: f64, // V propio de s
    pub salida: u32, // (paso 4) franja de "hay salida a la vista" del último sentir mirado (no se guarda: se recalcula)
    pub t: i64,
    pub nacidas: i64,
    pub reiniciadas: i64,
    // (NACER_SORPRESA) el momento más sorpresivo desde el último reinicio: de ahí nacen las nuevas
    molde: Sentir,
    molde_a: usize,
    molde_d: f64,
    // (PREDICE_PROPIO) las activas de s2 y el cuerpo del paso anterior
    activas2: Vec<(u32, u8)>,
    cuerpo_antes: [f64; 7],
    /// (DUDA_PROPIA) último paso en que cada unidad de movimiento estuvo activa para el movimiento hecho
    probada: Vec<i64>,
    /// (VALE_LA_PENA) qué pasos hacia una espina valen la pena por lo de detrás (no se guarda: se recalcula al elegir)
    pub vale: [bool; 5],
    pub costo: [f64; 5],
    pub choco: bool,
    pub choco_ev: bool,
    /// (COSTO_VENTANA) si este paso no cambió de lugar (quedarse o chocar); lo pone la mente antes de aprender
    pub sin_mover: bool,
    /// (COSTO_VENTANA) cambio del cuerpo acumulado mientras repite la misma acción sin cambiar de lugar, y esa acción
    ventana_acc: [f64; NPRED],
    ventana_a: usize,
    /// (MOVIL_PROPIA) lo que vio al elegir en el paso anterior (x, y, celda en coordenadas del mundo), en qué paso, y lo de este paso
    pub visto: Vec<i64>,
    pub visto_t: i64,
    pub visto_nuevo: Vec<i64>,
    /// (SUENO_CUENTA) el último paso despierto (candidato), el de cuando se durmió, y lo que le va pasando dormida
    pub sueno_cand: Option<(crate::mente::Momento, Sentir, Sentir)>,
    pub sueno: Option<(crate::mente::Momento, Sentir, Sentir)>,
    pub sueno_r: f64,
    pub sueno_n: i64,
    pub sueno_dolor: f64,
    /// (CRITICO_VECINDARIO) pesos y huellas del crítico para lo que hay alrededor, y los rasgos de s
    pub vec_w: Vec<f64>,
    pub vec_e: Vec<f64>,
    pub vec_s: Vec<usize>,
    /// (dg pred, no se guarda) n, y por canal: Σobjetivo, Σobjetivo², Σerror² solo estado, Σerror² con la acción
    pub dg_pred: [f64; 1 + 4 * 6],
    /// (MODELO_MUNDO, etapa 19) por unidad, N_ESTADO pesos: qué átomos del estado va a sentir en el paso
    /// siguiente si esta unidad está activa (las de movimiento, para el movimiento hecho). Vacío si está apagado.
    pub modelo: Vec<f64>,
    /// (dg modelo, no se guarda) n, átomos que cambiaron, de esos acertados, errores del modelo, errores de "sigue igual"
    pub dg_modelo: [f64; 5],
    /// (dg, no se guarda) errores en lo de alrededor: del modelo, de "sigue igual"
    pub dg_alrededor: [f64; 2],
    /// (IMAGINA_CORRE, etapa 19 paso d) por movimiento, cuánto coincidió el paisaje nuevo con el viejo corrido en
    /// cada uno de los 25 corrimientos (−2..2)²: el corrimiento se aprende una sola vez para todo el paisaje
    pub corre: Vec<f64>,
    /// (IMAGINA_CORRE, no se guarda: se pisa en cada elección) la vista con que eligió
    pub vista_ant: Option<Vista>,
    /// (IMAGINA_CONFIA) cuánto le cree a lo imaginado: aprende sola, empieza en 0
    pub confia: f64,
    /// (IMAGINA_CONFIA, no se guarda: se pisa en cada elección) lo imaginado de cada movimiento − el promedio
    pub imag_d: [f64; 5],
}

#[inline]
fn franja4(x: f64) -> usize {
    ((x * 4.0) as usize).min(3)
}

#[inline]
fn dir_de(dx: i64, dy: i64) -> usize {
    if dy.abs() >= dx.abs() { if dy < 0 { 0 } else { 1 } } else if dx < 0 { 2 } else { 3 }
}

/// Los átomos de este momento (sin orden de importancia, sin "hacia dónde ir").
pub fn sentir(vista: &Vista, cuerpo: &[f64; 7], ncuerpo: usize, n: usize, dr: usize, dt: usize, dh: usize, dicha: usize,
              tacto: Option<&Tacto>, clima: u8, fina: bool, quedo: bool) -> Sentir {
    let mut s = Sentir::default();
    let e = &mut s.estado;
    e.push(0); // siempre (solo para el crítico)
    for k in 0..ncuerpo {
        e.push((1 + k * 4 + franja4(cuerpo[k])) as u16);
    }
    e.push((29 + n) as u16);
    if clima & 1 != 0 { e.push(36); }
    if clima & 2 != 0 { e.push(37); }
    if let Some(t) = tacto {
        if let Some(o) = t.lleva {
            e.push(38);
            for (p, &si) in o.props().iter().enumerate() {
                if si { e.push((39 + p) as u16); }
            }
        }
        if let Some(o) = t.aqui {
            for (p, &si) in o.props().iter().enumerate() {
                if si { e.push((45 + p) as u16); }
            }
        }
        e.push((51 + t.h_aqui.min(2)) as u16);
        e.push((54 + t.paredes.min(4)) as u16);
        if t.cubierto { e.push(59); }
        if t.dura { e.push(60); }
    }
    let m = N_ESTADO;
    for &((dx, dy), cod) in &vista.v {
        let cod = cod.min(6) as usize;
        if fina && vista.animal.contains(&(dx, dy)) { continue; }
        if (dx, dy) == (0, 0) {
            s.estado.push((61 + cod) as u16);
            s.mover[4].push((m + cod) as u16);
            continue;
        }
        if let Some(a) = MOVIMIENTOS[..4].iter().position(|&x| x == (dx, dy)) {
            s.mover[a].push((m + cod) as u16);
        }
        let d = dx.abs() + dy.abs();
        if quedo && d <= 2 {
            // (QUEDO_CERCA) a quedarse, "me quedo a distancia d de esto" (casilleros 15..28, libres con la distancia fina)
            s.mover[4].push((m + 15 + cod * 2 + (d as usize - 1)) as u16);
        }
        if fina {
            // (paso 4f) a cada movimiento que la acerca, "me acerco a esto a distancia d"; al que la aleja, "me alejo"
            for (a, &(mx, my)) in MOVIMIENTOS[..4].iter().enumerate() {
                let d2 = (dx - mx).abs() + (dy - my).abs();
                if d2 < d {
                    s.mover[a].push((m + 44 + cod * 6 + (d as usize - 1).min(5)) as u16);
                } else {
                    s.mover[a].push((m + 86 + cod) as u16);
                }
            }
        } else {
            let dist = match d { 1 => 0, 2 => 1, 3 | 4 => 2, _ => 3 };
            s.mover[dir_de(dx, dy)].push((m + 7 + cod * 4 + dist) as u16);
        }
    }
    if fina {
        // (LOBO_PROPIO, etapa 34) un ser que anda se siente aparte de lo quieto (casilleros 19..26, libres
        // sin QUEDO_CERCA): "lo tengo en el destino" (19), "me acerco a él a distancia d" (20..25), "me alejo" (26).
        // No dice que es malo: eso lo aprende de las mordidas, sin mezclarlo con las espinas. Con LOBO_OLOR
        // también lo siente de más lejos que lo que ve.
        for &(dx, dy) in &vista.animal {
            let d = dx.abs() + dy.abs();
            if d == 0 { s.mover[4].push((m + 19) as u16); continue; }
            if let Some(a) = MOVIMIENTOS[..4].iter().position(|&x| x == (dx, dy)) {
                s.mover[a].push((m + 19) as u16);
            }
            for (a, &(mx, my)) in MOVIMIENTOS[..4].iter().enumerate() {
                let d2 = (dx - mx).abs() + (dy - my).abs();
                s.mover[a].push((m + if d2 < d { 20 + (d as usize - 1).min(5) } else { 26 }) as u16);
            }
        }
        // (MOVIL_PROPIA) lo que se movió: "me acerco a algo que se movió a distancia d" / "me alejo"
        // (casilleros 7..14, libres con la distancia fina)
        for &(dx, dy) in &vista.movil {
            let d = dx.abs() + dy.abs();
            if d == 0 {
                continue;
            }
            if d <= 2 {
                // a quedarse: "me quedo a distancia d de algo que se movió" (casilleros 29, 30)
                s.mover[4].push((m + 29 + (d as usize - 1)) as u16);
            }
            for (a, &(mx, my)) in MOVIMIENTOS[..4].iter().enumerate() {
                let d2 = (dx - mx).abs() + (dy - my).abs();
                s.mover[a].push((m + if d2 < d { 7 + (d as usize - 1).min(5) } else { 13 }) as u16);
            }
        }
    }
    // (MUNDO_NUEVO, etapa 47) una colmena: "me acerco a una colmena" (casillero 31; a quedarse si está acá) y
    // "me alejo" (32). Casilleros libres sin TECHO_RECUERDO ni HOGAR. No dice si tiene miel ni si pica.
    for &((dx, dy), _) in &vista.colmena {
        let d = dx.abs() + dy.abs();
        if d == 0 { s.mover[4].push((m + 31) as u16); continue; }
        for (a, &(mx, my)) in MOVIMIENTOS[..4].iter().enumerate() {
            let d2 = (dx - mx).abs() + (dy - my).abs();
            s.mover[a].push((m + if d2 < d { 31 } else { 32 }) as u16);
        }
    }
    if let Some(((dx, dy), dm)) = vista.mayor {
        // (MAYOR, etapa 15) "me acerco al mayor" (casillero 33; a quedarse si está acá) y "voy para donde
        // fue el mayor" (casillero 34): imitar sin que nadie le diga que sirve
        let d = dx.abs() + dy.abs();
        if d == 0 {
            s.mover[4].push((m + 33) as u16);
        }
        for (a, &(mx, my)) in MOVIMIENTOS[..4].iter().enumerate() {
            if (dx - mx).abs() + (dy - my).abs() < d {
                s.mover[a].push((m + 33) as u16);
            }
        }
        s.mover[dm.min(4) as usize].push((m + 34) as u16);
    }
    // (ESTACION_SIENTE, etapa 33) "es tal estación" a los cinco movimientos (casilleros 15..18, libres sin QUEDO_CERCA):
    // solo no mueve nada (un peso para los cinco), pero se junta con lo de adelante ("invierno" y "nuez allá")
    if clima & 16 != 0 {
        let est = ((clima >> 2) & 3) as usize;
        for r in s.mover.iter_mut() { r.push((m + 15 + est) as u16); }
    }
    for a in 0..5 {
        if let Some(t) = tacto {
            s.mover[a].push((m + 35 + t.h_dest[a].clamp(0, 3) as usize) as u16);
            if t.techo_dest[a] { s.mover[a].push((m + 39) as u16); }
            // (TECHO_VE, etapa 34) "me acerco a un techo que veo" (27) / "me alejo" (28): casilleros libres sin QUEDO_CERCA
            if a < 4 && t.techo_rumbo[a] != 0 { s.mover[a].push((m + if t.techo_rumbo[a] > 0 { 27 } else { 28 }) as u16); }
            if t.fuego_dest[a] { s.mover[a].push((m + 40) as u16); }
            if a < 4 && t.lleva.is_some() { s.mover[a].push((m + 41) as u16); }
        }
        if dicha == a { s.mover[a].push((m + 42) as u16); }
        if dr == a { s.mover[a].push((m + 43) as u16); }
        // (TECHO_RECUERDO) "hacia el último techo donde estuve" (casillero 31, libre)
        if dt == a { s.mover[a].push((m + 31) as u16); }
        // (HOGAR) "hacia mi zona" (casillero 32, libre)
        if dh == a { s.mover[a].push((m + 32) as u16); }
    }
    s.estado.sort_unstable();
    s.estado.dedup();
    for r in s.mover.iter_mut() {
        r.sort_unstable();
        r.dedup();
    }
    s
}

/// (CRITICO_VECINDARIO) rasgos del crítico: hay algo de tipo k a distancia 1 o 2 (14), algo que se movió a 1 o 2 (2)
pub const N_VEC: usize = 16;

/// salen de las unidades de un átomo activas: "qué hay en el destino" de los 4 pasos (distancia 1), "me acerco
/// a esto a distancia 2" (distancia fina) y "me acerco a algo que se movió a 1 / 2" (MOVIL_PROPIA)
pub fn vec_de(act: &[(u32, u8)]) -> Vec<usize> {
    let mut f = vec![];
    for &(u, m) in act {
        let u = u as usize;
        if u < N_ESTADO || u >= N_ATOMOS || m == DEL_ESTADO {
            continue;
        }
        let k = u - N_ESTADO;
        if k < 7 && m & 0x0F != 0 {
            f.push(k * 2);
        } else if (44..86).contains(&k) && (k - 44) % 6 == 1 {
            f.push((k - 44) / 6 * 2 + 1);
        } else if k == 7 || k == 8 {
            f.push(14 + k - 7);
        }
    }
    f.sort_unstable();
    f.dedup();
    f
}

impl Propia {
    pub fn valor_vecindario(&self, f: &[usize]) -> f64 {
        f.iter().map(|&i| self.vec_w[i]).sum()
    }

    /// (MOVIL_PROPIA) marca en la vista lo que se movió desde lo visto al elegir el paso anterior: una celda
    /// que ahora tiene algo que antes estaba en una vecina (y ya no está ahí). Con `nuevo`, guarda lo de ahora.
    pub fn ver_movil(&mut self, vista: &Vista, pos: (i64, i64), noche: bool, nuevo: bool, c: &Config) -> Vista {
        let r = if noche { c.vista_noche } else { c.vista_dia };
        // solo lo que está a la vista (lo olido o sentido de lejos es un "hacia allá" que salta al caminar)
        let ahora: Vec<i64> = vista.v.iter().filter(|e| e.1 != VACIO && e.0 .0.abs() <= r && e.0 .1.abs() <= r)
            .flat_map(|&((dx, dy), k)| [pos.0 + dx, pos.1 + dy, k as i64]).collect();
        let tiene = |l: &[i64], x: i64, y: i64, k: i64| l.chunks(3).any(|e| e[0] == x && e[1] == y && e[2] == k);
        let mut v = vista.clone();
        v.movil.clear();
        if self.visto_t == self.t - 1 {
            for e in ahora.chunks(3) {
                let (x, y, k) = (e[0], e[1], e[2]);
                if tiene(&self.visto, x, y, k) {
                    continue;
                }
                let vino = [(0i64, -1i64), (0, 1), (-1, 0), (1, 0)].iter()
                    .any(|&(ox, oy)| tiene(&self.visto, x + ox, y + oy, k) && !tiene(&ahora, x + ox, y + oy, k));
                if vino {
                    v.movil.push((x - pos.0, y - pos.1));
                }
            }
        }
        if nuevo {
            self.visto_nuevo = ahora;
        }
        v
    }

    /// (MOVIL_PROPIA) después de aprender: lo visto al elegir pasa a ser "lo de antes"
    pub fn fijar_visto(&mut self) {
        self.visto = std::mem::take(&mut self.visto_nuevo);
        self.visto_t = self.t;
    }

    pub fn new(semilla: u64, c: &Config) -> Propia {
        let mut unidades = Vec::with_capacity(N_ATOMOS + c.propios as usize);
        for a in 0..N_ATOMOS {
            unidades.push(Unidad { atomos: [a as u16, SIN_ATOMO, SIN_ATOMO], k: 1, clave: a as u16, mover: a >= N_ESTADO,
                                   ..Unidad::vacia() });
        }
        for _ in 0..c.propios {
            unidades.push(Unidad::vacia());
        }
        let n = unidades.len();
        let forma = unidades.iter().map(Forma::de).collect();
        Propia {
            rng: Azar::new(semilla ^ 0x14_0b5e55), unidades, indice: vec![vec![]; N_ATOMOS], forma, previa: None,
            ev: vec![0.0; n], ew: vec![[0.0; NACC]; n], marca: vec![false; n], huella: vec![],
            cuenta: vec![0; N_ATOMOS], ahora: Sentir::default(), activas: vec![], elegida: 4, vs: 0.0, salida: 0,
            t: 0, nacidas: 0, reiniciadas: 0, molde: Sentir::default(), molde_a: 4, molde_d: 0.0,
            activas2: vec![], cuerpo_antes: [f64::NAN; 7], probada: vec![0; n], vale: [false; 5], costo: [0.0; 5], choco: false, choco_ev: false, sin_mover: false, ventana_acc: [0.0; NPRED], ventana_a: NACC, visto: vec![], visto_t: -2, visto_nuevo: vec![], sueno_cand: None, sueno: None, sueno_r: 0.0, sueno_n: 0, sueno_dolor: 0.0, vec_w: vec![0.0; N_VEC], vec_e: vec![0.0; N_VEC], vec_s: vec![], dg_pred: [0.0; 25], modelo: vec![], dg_modelo: [0.0; 5], dg_alrededor: [0.0; 2], corre: vec![], vista_ant: None, confia: 0.0, imag_d: [0.0; 5],
        }
    }

    /// las unidades activas: (unidad, DEL_ESTADO o los movimientos para los que está activa)
    pub fn activas_de(&self, s: &Sentir) -> Vec<(u32, u8)> {
        let mut presente = [false; N_ESTADO];
        for &a in &s.estado {
            presente[a as usize] = true;
        }
        let mut mascara = [0u8; N_MOVER];
        for (a, r) in s.mover.iter().enumerate() {
            for &x in r {
                mascara[x as usize - N_ESTADO] |= 1 << a;
            }
        }
        let mut act: Vec<(u32, u8)> = Vec::with_capacity(256);
        for &a in &s.estado {
            act.push((a as u32, DEL_ESTADO));
        }
        for (i, &m) in mascara.iter().enumerate() {
            if m != 0 {
                act.push(((N_ESTADO + i) as u32, m));
            }
        }
        let probar = |a: usize, act: &mut Vec<(u32, u8)>| {
            for &u in &self.indice[a] {
                let un = &self.forma[u as usize];
                let mut m: u8 = 0x1f;
                let mut ok = true;
                for &b in &un.atomos[..un.k as usize] {
                    let b = b as usize;
                    if b < N_ESTADO {
                        ok &= presente[b];
                    } else {
                        m &= mascara[b - N_ESTADO];
                    }
                }
                if ok {
                    if !un.mover {
                        act.push((u, DEL_ESTADO));
                    } else if m != 0 {
                        act.push((u, m));
                    }
                }
            }
        };
        for &a in &s.estado {
            probar(a as usize, &mut act);
        }
        for (i, &m) in mascara.iter().enumerate() {
            if m != 0 {
                probar(N_ESTADO + i, &mut act);
            }
        }
        act
    }

    pub fn valor(&self, act: &[(u32, u8)], c: &Config) -> f64 {
        let v: f64 = act.iter().filter(|x| x.1 == DEL_ESTADO).map(|&(u, _)| self.unidades[u as usize].v).sum();
        if c.critico_vecindario && c.critico_propio != 1 {
            v + self.valor_vecindario(&vec_de(act))
        } else {
            v
        }
    }

    /// al elegir: guarda s y suma a cada acción lo que dicen sus unidades
    pub fn preferencias(&mut self, s: Sentir, h: &mut [f64; NACC], na: usize, cuerpo: &[f64; 7], c: &Config) {
        let act = match self.previa.take() {
            Some((ps, pa)) if ps == s => pa,
            _ => self.activas_de(&s),
        };
        if c.duda_propia > 0.0 {
            // lo que no se prueba se pone en duda: el peso de cada unidad de movimiento pesa según su confianza
            for &(u, m) in &act {
                let un = &self.unidades[u as usize];
                if m == DEL_ESTADO {
                    if u != 0 {
                        for b in 0..na {
                            h[b] += un.w[b];
                        }
                    }
                } else {
                    let f = self.confianza(u as usize, c);
                    for a in 0..5 {
                        if m >> a & 1 == 1 {
                            h[a] += f * un.w[0];
                        }
                    }
                }
            }
        } else {
            self.sumar(&act, h, na);
        }
        if c.predice_actor > 0.0 {
            // cuánto vale cada suba/baja predicha: lo que acercaría esa necesidad a su equilibrio
            let mut gusto = [0.0; NPRED];
            for (j, &k) in PREDICE[..npred(c)].iter().enumerate() {
                let falta = c.peso[k] * gusto_lejos(c.equilibrio[k] - cuerpo[k], c);
                gusto[2 * j] = falta;
                gusto[2 * j + 1] = -falta;
            }
            let mut xa = [0.0f64; 5];
            for &(u, m) in &act {
                if m != DEL_ESTADO {
                    let un = &self.unidades[u as usize];
                    let x: f64 = (0..2 * npred(c)).map(|i| gusto[i] * un.q[i]).sum::<f64>() * c.predice_actor * self.confianza(u as usize, c);
                    for a in 0..5 {
                        if m >> a & 1 == 1 {
                            if c.tope_actor > 0.0 || c.tope_costo > 0.0 || c.temp_costo {
                                xa[a] += x;
                            } else {
                                h[a] += x;
                            }
                        }
                    }
                }
            }
            // (TOPE_ACTOR) lo que el alivio predicho suma o resta a cada movimiento no pasa de ±TOPE_ACTOR
            if c.tope_actor > 0.0 {
                for a in 0..5 {
                    h[a] += xa[a].clamp(-c.tope_actor, c.tope_actor);
                }
            } else if c.tope_costo > 0.0 {
                // (TOPE_COSTO) solo el costo predicho tiene tope; el alivio entra entero
                for a in 0..5 {
                    h[a] += xa[a].max(-c.tope_costo);
                }
            } else if c.temp_costo {
                // (TEMP_COSTO) entra entero, pero se anota el costo para que la elección lo entibie con el malestar
                for a in 0..5 {
                    h[a] += xa[a];
                    self.costo[a] = xa[a].min(0.0);
                }
            }
        }
        if lejos_activo(c) {
            // (paso 6) a qué franja de salida predice que lleva cada movimiento
            let p = Self::salida_mov(&self.unidades, &act);
            for a in 0..5 {
                h[a] += c.salida_lejos_peso * p[a];
            }
        }
        self.salida = if c.salida_propia > 0 { self.salida_de(&act, cuerpo, c) } else { 0 };
        self.vs = self.valor(&act, c);
        if c.imagina > 0.0 && !c.imagina_corre && !self.modelo.is_empty() && na >= 5 {
            // (IMAGINA, etapa 19) para cada movimiento se imagina lo que va a sentir con el modelo del mundo y se
            // valora: el crítico, y (IMAGINA_ALREDEDOR) lo mejor que predicen sus unidades de movimiento allá (el
            // cambio del cuerpo que esperaría del mejor paso siguiente). La diferencia con el promedio empuja.
            let mut gusto = [0.0; NPRED];
            for (j, &k) in PREDICE[..npred(c)].iter().enumerate() {
                let falta = c.peso[k] * gusto_lejos(c.equilibrio[k] - cuerpo[k], c);
                gusto[2 * j] = falta;
                gusto[2 * j + 1] = -falta;
            }
            let mut v = [0.0; 5];
            for a in 0..5 {
                let p = self.predecir_estado(&act, a);
                let im = Self::imaginar(&p);
                let act2 = self.activas_de(&im);
                v[a] = self.valor(&act2, c);
                if p.len() > N_ESTADO && c.predice_actor > 0.0 {
                    let mut xa = [0.0f64; 5];
                    for &(u, m) in &act2 {
                        if m != DEL_ESTADO {
                            let un = &self.unidades[u as usize];
                            let x: f64 = (0..2 * npred(c)).map(|i| gusto[i] * un.q[i]).sum::<f64>() * c.predice_actor;
                            for b in 0..5 { if m >> b & 1 == 1 { xa[b] += x; } }
                        }
                    }
                    v[a] += GAMMA_PRED * xa.iter().cloned().fold(f64::MIN, f64::max);
                }
            }
            let m = v.iter().sum::<f64>() / 5.0;
            for a in 0..5 {
                h[a] += c.imagina * (v[a] - m);
            }
        }
        self.ahora = s;
        self.activas = act;
    }

    /// (IMAGINA_CORRE) aprende cuánto se corrió el paisaje: de la vista con que eligió `a` vino `nueva`
    pub fn aprender_corre(&mut self, a: usize, nueva: &Vista) {
        let vieja = match self.vista_ant.take() { Some(v) => v, None => return };
        if a >= 5 { return; }
        if self.corre.is_empty() { self.corre = vec![0.0; 5 * 26]; }
        let (r, g) = grilla(&vieja);
        let ld = 2 * r + 1;
        // solo cuentan las celdas que se ven en las dos vistas (las que entran al borde no se pueden comparar)
        let mut ok = [0.0; 25];
        let mut n = [0.0f64; 25];
        for &((x, y), k) in &nueva.v {
            for i in 0..25 {
                let (sx, sy) = (i as i64 % 5 - 2, i as i64 / 5 - 2);
                let (px, py) = (x + sx + r, y + sy + r);
                if px >= 0 && py >= 0 && px < ld && py < ld {
                    let k0 = g[(py * ld + px) as usize];
                    if k0 != 255 {
                        n[i] += 1.0;
                        ok[i] += (k0 == k) as i64 as f64;
                    }
                }
            }
        }
        if n[12] == 0.0 { return; }
        let t = &mut self.corre[a * 26..(a + 1) * 26];
        for i in 0..25 { t[i] += ok[i] / n[i].max(1.0); }
        t[25] += 1.0;
    }

    /// (IMAGINA_CORRE) imagina lo que va a ver con cada movimiento (la vista corrida como aprendió) y lo valora
    /// como IMAGINA_ALREDEDOR: el crítico y lo mejor que predicen sus unidades de movimiento allá
    pub fn imaginar_corrido(&mut self, vista: &Vista, cuerpo: &[f64; 7], ncuerpo: usize, n: usize, clima: u8,
                            h: &mut [f64; NACC], c: &Config) {
        self.vista_ant = Some(vista.clone());
        if c.imagina <= 0.0 || self.corre.is_empty() { return; }
        let mut gusto = [0.0; NPRED];
        for (j, &k) in PREDICE[..npred(c)].iter().enumerate() {
            let falta = c.peso[k] * gusto_lejos(c.equilibrio[k] - cuerpo[k], c);
            gusto[2 * j] = falta;
            gusto[2 * j + 1] = -falta;
        }
        let act = self.activas.clone();
        let mut v = [0.0; 5];
        let pasos = c.imagina_pasos.max(1);
        for a in 0..5 {
            // (IMAGINA_PASOS) imagina `pasos` pasos seguidos: el primero es `a`; los siguientes, lo que ella
            // haría allá (lo que más le tiran sus unidades de movimiento imaginadas). Suma lo que vale cada lugar
            // imaginado, descontado como el crítico (serotonina), y al final lo mejor que predicen allá
            let (mut vis, mut ac, mut b, mut desc) = (vista.clone(), act.clone(), a, 1.0);
            for paso in 0..pasos {
                let t = &self.corre[b * 26..(b + 1) * 26];
                let mut mejor = 12;
                for i in 0..25 { if t[i] > t[mejor] { mejor = i; } }
                let (sx, sy) = (mejor as i64 % 5 - 2, mejor as i64 / 5 - 2);
                vis = Vista { v: vis.v.iter().map(|&((x, y), k)| ((x - sx, y - sy), k)).collect(),
                              movil: vis.movil.iter().map(|&(x, y)| (x - sx, y - sy)).collect(),
                              mayor: vis.mayor.map(|((x, y), d)| ((x - sx, y - sy), d)),
                              animal: vis.animal.iter().map(|&(x, y)| (x - sx, y - sy)).collect(),
                              colmena: vis.colmena.iter().map(|&((x, y), m)| ((x - sx, y - sy), m)).collect() };
                let mut s2 = sentir(&vis, cuerpo, ncuerpo, n, 99, 99, 99, 99, None, clima, c.distancia_fina, c.distancia_fina && c.quedo_cerca);
                // el cuerpo: lo que predice el modelo si lo hay; si no, el de ahora
                s2.estado = if !self.modelo.is_empty() { Self::imaginar(&self.predecir_estado(&ac, b)).estado } else { self.ahora.estado.clone() };
                let act2 = self.activas_de(&s2);
                v[a] += desc * self.valor(&act2, c);
                let mut xa = [0.0f64; 5];
                let mut pref = [0.0f64; 5];
                for &(u, m) in &act2 {
                    if m != DEL_ESTADO {
                        let un = &self.unidades[u as usize];
                        let x: f64 = if c.predice_actor > 0.0 { (0..2 * npred(c)).map(|i| gusto[i] * un.q[i]).sum::<f64>() * c.predice_actor } else { 0.0 };
                        for k in 0..5 { if m >> k & 1 == 1 { xa[k] += x; pref[k] += x + un.w[0]; } }
                    }
                }
                if paso + 1 == pasos {
                    if c.predice_actor > 0.0 {
                        v[a] += desc * GAMMA_PRED * xa.iter().cloned().fold(f64::MIN, f64::max);
                    }
                } else {
                    b = (0..5).fold(0, |m, k| if pref[k] > pref[m] { k } else { m });
                    ac = act2;
                    desc *= c.serotonina;
                }
            }
        }
        let m = v.iter().sum::<f64>() / 5.0;
        for a in 0..5 {
            self.imag_d[a] = v[a] - m;
            // (IMAGINA_CONFIA) le cree a lo imaginado solo lo que aprendió a creerle
            let k = if c.imagina_confia > 0.0 { self.confia } else { 1.0 };
            h[a] += c.imagina * k * (v[a] - m);
        }
    }

    /// (VALE_LA_PENA) mirar un paso más allá de cada espina vecina: lo que las unidades ya aprendidas dirían del
    /// mismo movimiento si estuviera parado en la espina (la vista corrida una celda, sin tacto: no sabe alturas
    /// de allá). Solo suma (el miedo ya lo pesa el paso normal) y marca en `vale` los pasos donde sumó.
    /// Se llama después de `preferencias`; no toca el azar ni nada que se guarde.
    pub fn mirar_detras(&mut self, vista: &Vista, cuerpo: &[f64; 7], ncuerpo: usize, n: usize, clima: u8,
                        h: &mut [f64; NACC], c: &Config) {
        self.vale = [false; 5];
        let mut gusto = [0.0; NPRED];
        if c.predice_actor > 0.0 {
            for (j, &k) in PREDICE[..npred(c)].iter().enumerate() {
                let falta = c.peso[k] * gusto_lejos(c.equilibrio[k] - cuerpo[k], c);
                gusto[2 * j] = falta;
                gusto[2 * j + 1] = -falta;
            }
        }
        for a in 0..4 {
            let (mx, my) = MOVIMIENTOS[a];
            if vista.get((mx, my)) != Some(PELIGRO) {
                continue;
            }
            let v2 = Vista { v: vista.v.iter().map(|&((x, y), k)| ((x - mx, y - my), k)).collect(),
                             movil: vista.movil.iter().map(|&(x, y)| (x - mx, y - my)).collect(),
                             mayor: vista.mayor.map(|((x, y), d)| ((x - mx, y - my), d)),
                             animal: vista.animal.iter().map(|&(x, y)| (x - mx, y - my)).collect(),
                             colmena: vista.colmena.iter().map(|&((x, y), m)| ((x - mx, y - my), m)).collect() };
            let mut s2 = sentir(&v2, cuerpo, ncuerpo, n, 99, 99, 99, 99, None, clima, c.distancia_fina, c.distancia_fina && c.quedo_cerca);
            // el estado es el de ahora (sigue con hambre); de los movimientos, solo el que sigue derecho
            s2.estado = self.ahora.estado.clone();
            for b in 0..5 {
                if b != a {
                    s2.mover[b].clear();
                }
            }
            let mut x = 0.0;
            for (u, m) in self.activas_de(&s2) {
                if m == DEL_ESTADO || m >> a & 1 == 0 {
                    continue;
                }
                let un = &self.unidades[u as usize];
                let f = self.confianza(u as usize, c);
                x += f * un.w[0];
                if c.predice_actor > 0.0 {
                    x += (0..2 * npred(c)).map(|i| gusto[i] * un.q[i]).sum::<f64>() * c.predice_actor * f;
                }
            }
            if x > 0.0 {
                h[a] += c.vale_la_pena * x;
                self.vale[a] = true;
            }
        }
    }

    /// el sentir de s (para que el hipocampo lo guarde)
    pub fn ahora(&self) -> &Sentir {
        &self.ahora
    }

    /// (DUDA_PROPIA) cuánto cree todavía lo que aprendió la unidad u: baja con el tiempo sin probarla
    pub fn confianza(&self, u: usize, c: &Config) -> f64 {
        if c.duda_propia <= 0.0 {
            return 1.0;
        }
        c.duda_propia / (c.duda_propia + (self.t - self.probada[u]).max(0) as f64)
    }

    /// suma a cada acción lo que dicen estas unidades activas
    pub fn sumar(&self, act: &[(u32, u8)], h: &mut [f64; NACC], na: usize) {
        for &(u, m) in act {
            let un = &self.unidades[u as usize];
            if m == DEL_ESTADO {
                if u != 0 {
                    for b in 0..na {
                        h[b] += un.w[b];
                    }
                }
            } else {
                for a in 0..5 {
                    if m >> a & 1 == 1 {
                        h[a] += un.w[0];
                    }
                }
            }
        }
    }

    /// repaso al dormir: un paso sin huellas (`d` ya trae el error TD, la fracción y el peso)
    pub fn repasar(&mut self, act: &[(u32, u8)], d: f64, probs: &[f64; NACC], a: usize, na: usize, c: &Config) {
        if act.is_empty() {
            return;
        }
        let n = act.len() as f64;
        let ac = if c.critico_propio == 1 { 0.0 } else { c.aprende_propio_critico / n * d };
        if c.critico_vecindario && c.critico_propio != 1 {
            // (CRITICO_VECINDARIO) el repaso también entrena el término del vecindario, con el mismo V
            let f = vec_de(act);
            let k = c.aprende_propio_critico / (n + f.len() as f64) * d;
            for &i in &f { self.vec_w[i] += k; }
        }
        let aa = c.aprende_propio_actor / n * d;
        for &(u, m) in act {
            let un = &mut self.unidades[u as usize];
            if m == DEL_ESTADO {
                un.v += ac;
                if u != 0 {
                    let mut g = [0.0; NACC];
                    for b in 0..na {
                        g[b] = (b == a) as u8 as f64 - probs[b];
                    }
                    if c.estado_sin_rumbo && na >= 5 {
                        let m4 = (g[0] + g[1] + g[2] + g[3]) / 4.0;
                        for b in 0..4 { g[b] = m4; }
                    }
                    for b in 0..na {
                        un.w[b] += aa * g[b];
                    }
                }
            } else {
                let mut g = if a < 5 && m >> a & 1 == 1 { 1.0 } else { 0.0 };
                for b in 0..5 {
                    if m >> b & 1 == 1 {
                        g -= probs[b];
                    }
                }
                un.w[0] += aa * g;
            }
        }
    }

    /// V propio de s2 (para el error TD)
    /// (aprender las recetas, paso 4) "hay salida a la vista": el mejor alivio que predicen las unidades
    /// de movimiento entre los 5 movimientos de ahora, como fracción de lo lejos que está el cuerpo de su
    /// equilibrio, en SALIDA_PROPIA franjas (0 = ninguna salida). Nada dice qué es comida: es lo que predicen.
    pub fn salida_de(&self, act: &[(u32, u8)], cuerpo: &[f64; 7], c: &Config) -> u32 {
        let mut gusto = [0.0; NPRED];
        let mut lejos = 0.0;
        for (j, &k) in PREDICE[..npred(c)].iter().enumerate() {
            let d = c.equilibrio[k] - cuerpo[k];
            let falta = c.peso[k] * d;
            lejos += falta * d;
            gusto[2 * j] = falta;
            gusto[2 * j + 1] = -falta;
        }
        let mut al = [0.0f64; 5];
        for &(u, m) in act {
            if m != DEL_ESTADO {
                let un = &self.unidades[u as usize];
                let x: f64 = (0..2 * npred(c)).map(|i| gusto[i] * un.q[i]).sum::<f64>();
                for a in 0..5 {
                    if m >> a & 1 == 1 {
                        al[a] += x;
                    }
                }
            }
        }
        let mejor = al.iter().cloned().fold(f64::MIN, f64::max);
        if lejos < 1e-4 || mejor <= 0.0 {
            return 0;
        }
        let r = mejor / lejos;
        if c.salida_debug {
            eprintln!("salida {r:.5} {mejor:.6} {lejos:.6}");
        }
        let g = c.salida_propia as u32;
        let mut f = 0;
        let mut u = c.salida_umbral;
        while f + 1 < g && r >= u {
            f += 1;
            u *= 3.0;
        }
        f
    }

    /// (paso 6, SALIDA_LEJOS) la salida predicha para cada movimiento: suma del último casillero de `q`
    /// de las unidades de movimiento activas para él (ese casillero no lo usa PREDICE_TODAS < 2)
    fn salida_mov(unidades: &[Unidad], act: &[(u32, u8)]) -> [f64; 5] {
        let mut p = [0.0; 5];
        for &(u, m) in act {
            if m != DEL_ESTADO {
                let q = unidades[u as usize].q[SL];
                for a in 0..5 {
                    if m >> a & 1 == 1 {
                        p[a] += q;
                    }
                }
            }
        }
        p
    }

    /// (paso 6) aprende con TD a qué franja de salida lleva el movimiento elegido
    fn aprender_lejos(&mut self, c: &Config) {
        let a = self.elegida;
        let g = (c.salida_propia - 1).max(1) as f64;
        let mut y = self.salida as f64 / g; // la franja de s2 (la dejó valor_de)
        if c.salida_lejos == 2 {
            let p2 = Self::salida_mov(&self.unidades, &self.activas2);
            let mejor = p2.iter().cloned().fold(f64::MIN, f64::max);
            y = (1.0 - GAMMA_PRED) * y + GAMMA_PRED * mejor;
        }
        let pa = Self::salida_mov(&self.unidades, &self.activas)[a];
        let na = self.activas.iter().filter(|&&(_, m)| m != DEL_ESTADO && m >> a & 1 == 1).count();
        if na == 0 {
            return;
        }
        let e = c.aprende_propio_critico / na as f64 * (y - pa);
        for k in 0..self.activas.len() {
            let (u, m) = self.activas[k];
            if m != DEL_ESTADO && m >> a & 1 == 1 {
                self.unidades[u as usize].q[SL] += e;
            }
        }
    }

    pub fn valor_de(&mut self, s: &Sentir, cuerpo: &[f64; 7], c: &Config) -> f64 {
        let act = self.activas_de(s);
        let v = self.valor(&act, c);
        self.salida = if c.salida_propia > 0 { self.salida_de(&act, cuerpo, c) } else { 0 };
        if c.predice_propio > 0.0 || c.predice_actor > 0.0 {
            self.activas2 = act.clone();
        }
        self.previa = Some((s.clone(), act));
        v
    }

    fn predicho(&self, act: &[(u32, u8)], np: usize) -> [f64; NPRED] {
        let mut q = [0.0; NPRED];
        for &(u, m) in act {
            if m == DEL_ESTADO {
                let un = &self.unidades[u as usize];
                for i in 0..np {
                    q[i] += un.q[i];
                }
            }
        }
        q
    }

    /// las unidades aprenden a predecir los cambios del cuerpo (TD con sus propias huellas de estado)
    fn predecir(&mut self, cuerpo: &[f64; 7], n: f64, c: &Config) {
        let np = 2 * npred(c);
        let antes = self.cuerpo_antes;
        self.cuerpo_antes = *cuerpo;
        if antes[0].is_nan() {
            return;
        }
        let mut cum = [0.0; NPRED];
        for (j, &k) in PREDICE[..npred(c)].iter().enumerate() {
            let d = (cuerpo[k] - antes[k]) * 10.0;
            cum[2 * j] = d.max(0.0).min(1.0);
            cum[2 * j + 1] = (-d).max(0.0).min(1.0);
        }
        let q1 = self.predicho(&self.activas, np);
        let q2 = self.predicho(&self.activas2, np);
        let n = if c.pred_por_huella {
            let mut se = 0.0;
            for &u in &self.huella { se += self.ev[u as usize]; }
            n.max(se)
        } else { n };
        let mut d = [0.0; NPRED];
        for i in 0..np {
            d[i] = c.aprende_propio_critico / n * (cum[i] + GAMMA_PRED * q2[i] - q1[i]);
        }
        for &u in &self.huella {
            let u = u as usize;
            let e = self.ev[u];
            if e != 0.0 {
                let un = &mut self.unidades[u];
                for i in 0..np {
                    un.q[i] += d[i] * e;
                }
            }
        }
        if lejos_activo(c) && self.elegida < 5 {
            self.aprender_lejos(c);
        }
        if c.predice_actor > 0.0 && self.elegida < 5 {
            // (PREDICE_ACTOR) las de movimiento del elegido aprenden lo que ese movimiento agrega
            let a = self.elegida;
            // (COSTO_VENTANA) mientras repite la misma acción sin cambiar de lugar, lo que el cuerpo cambió en
            // toda esa racha (con memoria de ~W pasos) se le atribuye a la acción, no solo el cambio de este paso:
            // el estado no cambia y absorbe el goteo por paso, así que solo la racha distingue a la acción
            let cum = if c.costo_ventana > 0.0 {
                let f = 1.0 - 1.0 / c.costo_ventana;
                if self.sin_mover && self.ventana_a == a {
                    for i in 0..np { self.ventana_acc[i] = self.ventana_acc[i] * f + cum[i]; }
                } else {
                    self.ventana_acc = cum;
                }
                self.ventana_a = if self.sin_mover { a } else { NACC };
                self.ventana_acc
            } else { cum };
            let mut qa = q1;
            let mut na = 0.0;
            for &(u, m) in &self.activas {
                if m != DEL_ESTADO && m >> a & 1 == 1 {
                    na += 1.0;
                    for i in 0..np {
                        qa[i] += self.unidades[u as usize].q[i];
                    }
                }
            }
            if na > 0.0 {
                // (dg pred) objetivo TD y error con y sin las unidades de la acción, antes de aprender
                self.dg_pred[0] += 1.0;
                for i in 0..6.min(np) {
                    let obj = cum[i] + GAMMA_PRED * q2[i];
                    let b = 1 + 4 * i;
                    self.dg_pred[b] += obj;
                    self.dg_pred[b + 1] += obj * obj;
                    self.dg_pred[b + 2] += (obj - q1[i]).powi(2);
                    self.dg_pred[b + 3] += (obj - qa[i]).powi(2);
                }
                let r = c.aprende_propio_critico / na;
                let mut e = [0.0; NPRED];
                for i in 0..np {
                    e[i] = r * (cum[i] + GAMMA_PRED * q2[i] - qa[i]);
                }
                for k in 0..self.activas.len() {
                    let (u, m) = self.activas[k];
                    if m != DEL_ESTADO && m >> a & 1 == 1 {
                        let un = &mut self.unidades[u as usize];
                        for i in 0..np {
                            un.q[i] += e[i];
                        }
                    }
                }
            }
        }
    }

    /// aprende de un paso: `delta` es el error TD de toda la mente; `probs` las de s
    /// (MODELO_MUNDO) cuántas salidas tiene el modelo por unidad: el estado, y con IMAGINA_ALREDEDOR también lo que
    /// va a tener alrededor (los átomos de cada movimiento)
    fn ancho(&self) -> usize {
        if self.unidades.is_empty() { N_ESTADO } else { (self.modelo.len() / self.unidades.len()).max(N_ESTADO) }
    }

    /// (MODELO_MUNDO) qué átomos predice para el paso siguiente si hace `a`, desde las activas de s
    pub fn predecir_estado(&self, act: &[(u32, u8)], a: usize) -> Vec<f64> {
        let w_ = self.ancho();
        let mut z = vec![0.0; w_];
        if self.modelo.is_empty() {
            return z;
        }
        for &(u, m) in act {
            if m == DEL_ESTADO || m >> a & 1 == 1 {
                let w = &self.modelo[u as usize * w_..(u as usize + 1) * w_];
                for j in 0..w_ { z[j] += w[j]; }
            }
        }
        for x in z.iter_mut() { *x = 1.0 / (1.0 + (-*x).exp()); }
        z
    }

    /// (MODELO_MUNDO) de lo que predice, lo que imagina sentir: los átomos con p > 0,5
    fn imaginar(p: &[f64]) -> Sentir {
        let mut s = Sentir { estado: (0..N_ESTADO as u16).filter(|&j| j == 0 || p[j as usize] > 0.5).collect(), ..Sentir::default() };
        if p.len() > N_ESTADO {
            for b in 0..5 {
                let o = N_ESTADO + b * N_MOVER;
                s.mover[b] = (0..N_MOVER).filter(|&k| p[o + k] > 0.5).map(|k| (N_ESTADO + k) as u16).collect();
            }
        }
        s
    }

    /// (MODELO_MUNDO) aprende de lo que pasó: de s (activas) con el movimiento `a` vino s2 (previa)
    fn aprender_modelo(&mut self, a: usize, c: &Config) {
        let s2 = match &self.previa { Some((s, _)) => s.clone(), None => return };
        if self.modelo.is_empty() {
            let w_ = if c.imagina_alrededor { N_ESTADO + 5 * N_MOVER } else { N_ESTADO };
            self.modelo = vec![0.0; self.unidades.len() * w_];
        }
        let w_ = self.ancho();
        let p = self.predecir_estado(&self.activas, a);
        let mut y = vec![0.0; w_];
        for &j in &s2.estado { if (j as usize) < N_ESTADO { y[j as usize] = 1.0; } }
        if w_ > N_ESTADO {
            for b in 0..5 {
                for &j in &s2.mover[b] {
                    let k = j as usize - N_ESTADO;
                    if k < N_MOVER { y[N_ESTADO + b * N_MOVER + k] = 1.0; }
                }
            }
        }
        let mut antes = [0.0; N_ESTADO];
        for &j in &self.ahora.estado { if (j as usize) < N_ESTADO { antes[j as usize] = 1.0; } }
        let d = &mut self.dg_modelo;
        d[0] += 1.0;
        for j in 1..N_ESTADO {
            let pred = if p[j] > 0.5 { 1.0 } else { 0.0 };
            if antes[j] != y[j] {
                d[1] += 1.0;
                d[2] += (pred == y[j]) as i64 as f64;
            }
            d[3] += (pred != y[j]) as i64 as f64;
            d[4] += (antes[j] != y[j]) as i64 as f64;
        }
        if w_ > N_ESTADO {
            // (dg) lo de alrededor: errores por paso del modelo y de "sigue igual"
            let mut antes2 = vec![0.0; 5 * N_MOVER];
            for b in 0..5 { for &j in &self.ahora.mover[b] { let k = j as usize - N_ESTADO; if k < N_MOVER { antes2[b * N_MOVER + k] = 1.0; } } }
            for k in 0..5 * N_MOVER {
                let yy = y[N_ESTADO + k];
                self.dg_alrededor[0] += ((p[N_ESTADO + k] > 0.5) as i64 as f64 - yy).abs();
                self.dg_alrededor[1] += (antes2[k] - yy).abs();
            }
        }
        let n = self.activas.iter().filter(|&&(_, m)| m == DEL_ESTADO || m >> a & 1 == 1).count().max(1) as f64;
        let g: Vec<f64> = (0..w_).map(|j| c.modelo_mundo / n * (y[j] - p[j])).collect();
        for k in 0..self.activas.len() {
            let (u, m) = self.activas[k];
            if m == DEL_ESTADO || m >> a & 1 == 1 {
                let w = &mut self.modelo[u as usize * w_..(u as usize + 1) * w_];
                for j in 0..w_ { w[j] += g[j]; }
            }
        }
    }

    pub fn aprender(&mut self, delta: f64, probs: &[f64; NACC], a: usize, na: usize, cuerpo: &[f64; 7], c: &Config) {
        if self.activas.is_empty() {
            return;
        }
        self.t += 1;
        self.elegida = a;
        if c.modelo_mundo > 0.0 && a < 5 {
            self.aprender_modelo(a, c);
        }
        if c.imagina_confia > 0.0 && c.imagina_corre && a < 5 {
            // (IMAGINA_CONFIA) ¿lo que imaginó de este paso anunciaba lo que pasó? la sorpresa (δ) es lo que el
            // paso dio de más o de menos; se ajusta por regresión cuánto lo imaginado la predice (nunca negativo)
            let d = self.imag_d[a];
            self.confia = (self.confia + c.imagina_confia * (delta - self.confia * d) * d).clamp(0.0, 1.0);
        }
        if a < 5 && c.duda_propia > 0.0 {
            let t = self.t;
            for &(u, m) in &self.activas {
                if m != DEL_ESTADO && m >> a & 1 == 1 {
                    self.probada[u as usize] = t;
                }
            }
        }
        for &x in &self.ahora.estado {
            self.cuenta[x as usize] += 1;
        }
        if a < 5 {
            for &x in &self.ahora.mover[a] {
                self.cuenta[x as usize] += 1;
            }
        }
        if c.nacer_sorpresa && delta.abs() > self.molde_d {
            self.molde = self.ahora.clone();
            self.molde_a = a;
            self.molde_d = delta.abs();
        }
        let decae = c.serotonina * c.huella;
        let n = self.activas.len() as f64;
        // las huellas se desvanecen; las que quedan en casi cero se sueltan
        let (ev, ew, marca, forma) = (&mut self.ev, &mut self.ew, &mut self.marca, &self.forma);
        self.huella.retain(|&u| {
            let u = u as usize;
            ev[u] *= decae;
            let mut m = ev[u];
            // las de movimiento solo usan ew[0] (el resto queda siempre en cero)
            let usa = if forma[u].mover { 1 } else { NACC };
            for x in ew[u][..usa].iter_mut() {
                *x *= decae;
                m = m.max(x.abs());
            }
            if m < 0.01 {
                ev[u] = 0.0;
                ew[u] = [0.0; NACC];
                marca[u] = false;
                false
            } else {
                true
            }
        });
        for &(u, m) in &self.activas {
            let u = u as usize;
            let e = &mut self.ew[u];
            if m == DEL_ESTADO {
                self.ev[u] = 1.0;
                for b in 0..na {
                    e[b] -= probs[b];
                }
                e[a] += 1.0;
                if self.choco {
                    // (CHOQUE_COMPARTE) chocó: además de la elegida, se acredita lo que pasó (quedarse)
                    for b in 0..na {
                        e[b] -= probs[b];
                    }
                    e[4] += 1.0;
                }
                if self.choco_ev && a < 4 {
                    // (CHOQUE_EVENTO) chocó: se acredita el evento "no se movió", ∇log(p_a + p_quedarse)
                    let s = (probs[a] + probs[4]).max(1e-300);
                    e[a] += probs[a] / s - 1.0;
                    e[4] += probs[4] / s;
                }
                if c.estado_sin_rumbo && na >= 5 {
                    // (ESTADO_SIN_RUMBO) las unidades del estado no ven hacia dónde va cada movimiento:
                    // comparten un solo peso para los cuatro (moverse o no); el rumbo queda a las de movimiento
                    let m4 = (e[0] + e[1] + e[2] + e[3]) / 4.0;
                    for b in 0..4 { e[b] = m4; }
                }
            } else {
                // d log π(a) / d w: [a está entre los suyos] − Σ π de los suyos
                let mut g = if a < 5 && m >> a & 1 == 1 { 1.0 } else { 0.0 };
                if c.credito_propio {
                    // (CREDITO_PROPIO, etapa 15) cada unidad aprende como si eligiera sola: resta lo que ELLA
                    // sola haría (su peso en sus k movimientos, 0 en los demás), no lo que hizo la suma. Así una
                    // que ya predice bien (el mayor) no deja sin crédito a las otras (la comida): sin bloqueo.
                    let k = (m & 0x1F).count_ones() as f64;
                    let ew = self.unidades[u].w[0].exp();
                    g -= k * ew / (k * ew + (5.0 - k));
                } else {
                for b in 0..5 {
                    if m >> b & 1 == 1 {
                        g -= probs[b];
                    }
                }
                }
                if self.choco {
                    if m >> 4 & 1 == 1 {
                        g += 1.0;
                    }
                    for b in 0..5 {
                        if m >> b & 1 == 1 {
                            g -= probs[b];
                        }
                    }
                }
                if self.choco_ev && a < 4 {
                    // (CHOQUE_EVENTO) en vez de [a está entre los suyos]: su parte del evento "no se movió"
                    let s = (probs[a] + probs[4]).max(1e-300);
                    if m >> a & 1 == 1 {
                        g += probs[a] / s - 1.0;
                    }
                    if m >> 4 & 1 == 1 {
                        g += probs[4] / s;
                    }
                }
                e[0] += g;
            }
            if !self.marca[u] {
                self.marca[u] = true;
                self.huella.push(u as u32);
            }
        }
        let nc = if c.critico_por_huella {
            let mut se = 0.0;
            for &u in &self.huella { se += self.ev[u as usize]; }
            n.max(se)
        } else { n };
        let ac = if c.critico_propio == 1 { 0.0 } else { c.aprende_propio_critico / nc * delta };
        if c.critico_vecindario && c.critico_propio != 1 {
            // (CRITICO_VECINDARIO) el crítico de lo que hay alrededor aprende con el mismo TD y su propia huella
            let dv = c.serotonina * c.huella;
            for x in self.vec_e.iter_mut() { *x *= dv; }
            self.vec_s = vec_de(&self.activas);
            for &f in &self.vec_s { self.vec_e[f] = 1.0; }
            let k = c.aprende_propio_critico / (nc + self.vec_s.len() as f64) * delta;
            for f in 0..N_VEC { self.vec_w[f] += k * self.vec_e[f]; }
        }
        let aa = c.aprende_propio_actor / n * delta;
        let t = self.t;
        for &u in &self.huella {
            let u = u as usize;
            let un = &mut self.unidades[u];
            let e = &self.ew[u];
            // ritmo por unidad: las selectivas (raras) aprenden más rápido por vez, hasta RITMO_RARO veces
            let r = if c.ritmo_raro > 1.0 {
                let frec = (un.veces as f64 / (t - un.nace).max(1) as f64).max(1e-9);
                (c.tope_activa / frec).sqrt().clamp(1.0, c.ritmo_raro)
            } else {
                1.0
            };
            if un.mover {
                un.w[0] += r * aa * e[0];
            } else {
                un.v += r * ac * self.ev[u];
                if c.tope_v_propio > 0.0 {
                    un.v = un.v.clamp(-c.tope_v_propio, c.tope_v_propio);
                }
                if u != 0 {
                    for b in 0..na {
                        un.w[b] += r * aa * e[b];
                    }
                }
            }
        }
        if c.ancla_v > 0.0 {
            // la tabla y las unidades persiguen el mismo δ: sin esto el reparto entre las dos deriva sin freno
            let encoge = 1.0 - c.ancla_v;
            for &(u, m) in &self.activas {
                if m == DEL_ESTADO {
                    self.unidades[u as usize].v *= encoge;
                }
            }
        }
        if c.decae_propio > 0.0 {
            // olvidar por uso: solo las unidades activas este tick
            let encoge = 1.0 - c.decae_propio;
            for &(u, _) in &self.activas {
                let un = &mut self.unidades[u as usize];
                if un.mover {
                    un.w[0] *= encoge;
                } else {
                    for b in 0..na {
                        un.w[b] *= encoge;
                    }
                }
            }
        }
        if c.predice_propio > 0.0 || c.predice_actor > 0.0 {
            self.predecir(cuerpo, n, c);
        }
        // utilidad: cuánto pesan cuando están activas
        for &(u, _) in &self.activas {
            let un = &mut self.unidades[u as usize];
            let mut peso = if un.mover {
                un.w[0].abs()
            } else {
                un.v.abs() + un.w[..na].iter().map(|x| x.abs()).sum::<f64>() / na as f64
            };
            if c.predice_propio > 0.0 {
                peso += c.predice_propio * un.q.iter().map(|x| x.abs()).sum::<f64>();
            }
            un.util += 0.02 * (peso - un.util);
            un.veces += 1;
        }
        self.crecer(c);
    }

    /// (MAYOR_RECICLA, prueba de la etapa 15) reinicia ya todas las unidades del banco que tienen alguno de
    /// estos átomos; devuelve cuántas
    pub fn reciclar_con(&mut self, atomos: &[u16], c: &Config) -> usize {
        let us: Vec<usize> = (N_ATOMOS..self.unidades.len())
            .filter(|&u| { let un = &self.unidades[u]; un.atomos[..un.k as usize].iter().any(|x| atomos.contains(x)) })
            .collect();
        for &u in &us {
            self.nacer(u, c);
            self.reiniciadas += 1;
        }
        us.len()
    }

    /// nacen unidades nuevas (mientras haya lugar) y se reinician las que menos sirven
    fn crecer(&mut self, c: &Config) {
        if self.t < 500 {
            return;
        }
        if self.nacidas < c.propios {
            for _ in 0..c.nuevos_por_tick {
                if self.nacidas >= c.propios {
                    break;
                }
                let u = N_ATOMOS + self.nacidas as usize;
                self.nacer(u, c);
                self.nacidas += 1;
            }
            return;
        }
        if self.t % c.reemplazo_cada != 0 {
            return;
        }
        let t = self.t;
        let mut maduras: Vec<(f64, usize)> = (N_ATOMOS..self.unidades.len())
            .filter(|&u| t - self.unidades[u].nace >= c.madurez_propio)
            .map(|u| {
                let un = &self.unidades[u];
                let frec = un.veces as f64 / (t - un.nace).max(1) as f64;
                // una unidad casi siempre activa no distingue nada: es la primera en irse
                (if un.k == 0 || frec > c.tope_activa { -1.0 } else { un.util * frec }, u)
            })
            .collect();
        let k = (c.reemplazo_fraccion * c.propios as f64).ceil() as usize;
        if maduras.len() <= k {
            return;
        }
        maduras.select_nth_unstable_by(k, |a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let mut peores: Vec<usize> = maduras[..k].iter().map(|x| x.1).collect();
        peores.sort_unstable();
        let sorpresa = c.nacer_sorpresa && self.molde_d > 0.0;
        if sorpresa {
            std::mem::swap(&mut self.ahora, &mut self.molde);
            std::mem::swap(&mut self.elegida, &mut self.molde_a);
        }
        for u in peores {
            self.nacer(u, c);
            self.reiniciadas += 1;
        }
        if sorpresa {
            std::mem::swap(&mut self.ahora, &mut self.molde);
            std::mem::swap(&mut self.elegida, &mut self.molde_a);
            self.molde_d = 0.0;
        }
    }

    /// la unidad `u` (re)nace: 2 o 3 átomos de lo que acaba de pasar (el estado y el
    /// movimiento que hizo), prefiriendo los raros, hasta que sea selectiva
    fn nacer(&mut self, u: usize, c: &Config) {
        self.previa = None;
        let viejo = self.unidades[u];
        if viejo.k > 0 {
            let l = &mut self.indice[viejo.clave as usize];
            if let Some(i) = l.iter().position(|&x| x as usize == u) {
                l.swap_remove(i);
            }
        }
        self.ev[u] = 0.0;
        self.ew[u] = [0.0; NACC];
        if self.marca[u] {
            self.marca[u] = false;
            self.huella.retain(|&x| x as usize != u);
        }
        self.unidades[u] = Unidad { nace: self.t, ..Unidad::vacia() };
        if !self.modelo.is_empty() {
            let w_ = self.ancho();
            self.modelo[u * w_..(u + 1) * w_].fill(0.0);
        }
        self.forma[u] = Forma::de(&self.unidades[u]);
        let t = self.t.max(1) as f64;
        let mut pool: Vec<(u16, f64)> = self.ahora.estado.iter().copied().filter(|&a| a != 0)
            .map(|a| (a, self.cuenta[a as usize] as f64 / t)).collect();
        if self.elegida < 5 {
            pool.extend(self.ahora.mover[self.elegida].iter().map(|&a| (a, self.cuenta[a as usize] as f64 / t)));
        }
        if pool.len() < 2 {
            return;
        }
        let mut mejor: (f64, Vec<u16>) = (f64::INFINITY, vec![]);
        for _ in 0..8 {
            let mut quedan = pool.clone();
            let mut elegidos: Vec<u16> = vec![];
            let mut frec = 1.0;
            while elegidos.len() < 3 && !quedan.is_empty() {
                let pesos: Vec<f64> = quedan.iter().map(|x| (1.0 - x.1.min(1.0)).powi(2) + 1e-3).collect();
                let i = self.rng.choices_pesos(&pesos, 1)[0];
                let (a, f) = quedan.swap_remove(i);
                elegidos.push(a);
                frec *= f;
                if elegidos.len() >= 2 && frec <= c.tope_activa / 4.0 {
                    break;
                }
            }
            if elegidos.len() >= 2 && frec < mejor.0 {
                mejor = (frec, elegidos);
            }
            if mejor.0 <= c.tope_activa / 4.0 {
                break;
            }
        }
        let mut elegidos = mejor.1;
        let frec_de = |a: u16| pool.iter().find(|x| x.0 == a).map_or(1.0, |x| x.1);
        let clave = *elegidos.iter().min_by(|&&a, &&b| frec_de(a).total_cmp(&frec_de(b)).then(a.cmp(&b))).unwrap_or(&SIN_ATOMO);
        if elegidos.len() < 2 {
            return;
        }
        let k = elegidos.len();
        elegidos.sort_unstable();
        let mut atomos = [SIN_ATOMO; 3];
        atomos[..k].copy_from_slice(&elegidos);
        let mover = elegidos.iter().any(|&a| a as usize >= N_ESTADO);
        self.unidades[u] = Unidad { atomos, k: k as u8, clave, mover, nace: self.t, ..Unidad::vacia() };
        self.forma[u] = Forma::de(&self.unidades[u]);
        self.indice[clave as usize].push(u as u32);
    }

    pub fn olvidar_paso(&mut self) {
        for &u in &self.huella {
            let u = u as usize;
            self.ev[u] = 0.0;
            self.ew[u] = [0.0; NACC];
            self.marca[u] = false;
        }
        self.huella.clear();
        self.activas.clear();
        self.previa = None;
        self.activas2.clear();
        self.cuerpo_antes = [f64::NAN; 7];
        self.ventana_a = NACC;
        for x in self.vec_e.iter_mut() { *x = 0.0; }
    }

    /// cuántas unidades del banco viven y cuántas mezclan estado y movimiento
    /// (diagnóstico, solo mira) las activas de s: (unidad, DEL_ESTADO o los movimientos)
    pub fn activas_ahora(&self) -> &[(u32, u8)] {
        &self.activas
    }

    /// (visor, solo mira) lo que espera de cada movimiento: cuánto cree que le va a subir o bajar la energía,
    /// la integridad y el calor en los próximos pasos (lo que suman sus unidades del estado y las de ese movimiento)
    pub fn espera(&self) -> [[f64; 6]; 5] {
        let mut e = [[0.0; 6]; 5];
        for &(u, m) in &self.activas {
            let q = &self.unidades[u as usize].q;
            for a in 0..5 {
                if m == DEL_ESTADO || m >> a & 1 == 1 {
                    for i in 0..6 { e[a][i] += q[i]; }
                }
            }
        }
        e
    }

    /// (diagnóstico, solo mira) true si la marca es de una unidad del estado
    pub fn es_del_estado(m: u8) -> bool {
        m == DEL_ESTADO
    }

    pub fn resumen(&self) -> (i64, i64) {
        let banco = &self.unidades[N_ATOMOS..];
        let vivas = banco.iter().filter(|u| u.k > 0).count() as i64;
        let mezclan = banco.iter()
            .filter(|u| u.mover && u.atomos[..u.k as usize].iter().any(|&a| (a as usize) < N_ESTADO))
            .count() as i64;
        (vivas, mezclan)
    }
}

crate::pieza!(Unidad { atomos, k, clave, mover, v, w, util, veces, nace, q });
crate::pieza!(Sentir { estado, mover });
/// lo que se guarda de Propia (todo menos `forma`, que se rearma de `unidades` al cargar)
struct Guardada {
    rng: Azar, unidades: Vec<Unidad>, indice: Vec<Vec<u32>>, ev: Vec<f64>, ew: Vec<[f64; NACC]>, marca: Vec<bool>,
    huella: Vec<u32>, cuenta: Vec<i64>, ahora: Sentir, activas: Vec<(u32, u8)>, elegida: usize, vs: f64, t: i64,
    nacidas: i64, reiniciadas: i64, molde: Sentir, molde_a: usize, molde_d: f64, activas2: Vec<(u32, u8)>,
    cuerpo_antes: [f64; 7],
}

crate::pieza!(Guardada { rng, unidades, indice, ev, ew, marca, huella, cuenta, ahora, activas, elegida, vs, t,
                         nacidas, reiniciadas, molde, molde_a, molde_d, activas2, cuerpo_antes });

impl crate::guardar::Pieza for Propia {
    fn guardar(&self, e: &mut crate::guardar::Escritor) {
        let p = self;
        // mismos campos y en el mismo orden que antes: los archivos viejos siguen sirviendo
        macro_rules! g { ($($f:ident),*) => { $( e.campo(stringify!($f)); crate::guardar::Pieza::guardar(&p.$f, e); )* } }
        g!(rng, unidades, indice, ev, ew, marca, huella, cuenta, ahora, activas, elegida, vs, t,
           nacidas, reiniciadas, molde, molde_a, molde_d, activas2, cuerpo_antes);
        e.campo("probada");
        crate::guardar::Pieza::guardar(&p.probada, e);
        e.campo("ventana_acc");
        crate::guardar::Pieza::guardar(&p.ventana_acc, e);
        e.campo("ventana_a");
        crate::guardar::Pieza::guardar(&p.ventana_a, e);
        e.campo("visto");
        crate::guardar::Pieza::guardar(&p.visto, e);
        e.campo("visto_t");
        crate::guardar::Pieza::guardar(&p.visto_t, e);
        e.campo("sueno");
        crate::guardar::Pieza::guardar(&((p.sueno_cand.clone(), p.sueno.clone()), (p.sueno_r, p.sueno_n, p.sueno_dolor)), e);
        e.campo("vecindario");
        crate::guardar::Pieza::guardar(&(p.vec_w.clone(), p.vec_e.clone(), p.vec_s.clone()), e);
        if !p.modelo.is_empty() {
            e.campo("modelo");
            crate::guardar::Pieza::guardar(&p.modelo, e);
        }
        if p.confia != 0.0 {
            e.campo("confia");
            crate::guardar::Pieza::guardar(&p.confia, e);
        }
        if !p.corre.is_empty() {
            e.campo("corre");
            crate::guardar::Pieza::guardar(&p.corre, e);
        }
    }
    fn cargar(l: &mut crate::guardar::Lector) -> Self {
        let g = Guardada::cargar(l);
        let n = g.unidades.len();
        let probada = if l.campo_opcional("probada") { crate::guardar::Pieza::cargar(l) } else { vec![g.t; n] };
        let ventana_acc = if l.campo_opcional("ventana_acc") { crate::guardar::Pieza::cargar(l) } else { [0.0; NPRED] };
        let ventana_a = if l.campo_opcional("ventana_a") { crate::guardar::Pieza::cargar(l) } else { NACC };
        let visto = if l.campo_opcional("visto") { crate::guardar::Pieza::cargar(l) } else { vec![] };
        let visto_t = if l.campo_opcional("visto_t") { crate::guardar::Pieza::cargar(l) } else { -2 };
        let ((sueno_cand, sueno), (sueno_r, sueno_n, sueno_dolor)) = if l.campo_opcional("sueno") { crate::guardar::Pieza::cargar(l) } else { ((None, None), (0.0, 0, 0.0)) };
        let (vec_w, vec_e, vec_s) = if l.campo_opcional("vecindario") { crate::guardar::Pieza::cargar(l) } else { (vec![0.0; N_VEC], vec![0.0; N_VEC], vec![]) };
        let modelo = if l.campo_opcional("modelo") { crate::guardar::Pieza::cargar(l) } else { vec![] };
        let confia: f64 = if l.campo_opcional("confia") { crate::guardar::Pieza::cargar(l) } else { 0.0 };
        let corre: Vec<f64> = if l.campo_opcional("corre") { crate::guardar::Pieza::cargar(l) } else { vec![] };
        let forma = g.unidades.iter().map(Forma::de).collect();
        Propia {
            rng: g.rng, unidades: g.unidades, indice: g.indice, forma, previa: None, ev: g.ev, ew: g.ew, marca: g.marca,
            huella: g.huella, cuenta: g.cuenta, ahora: g.ahora, activas: g.activas, elegida: g.elegida, vs: g.vs, salida: 0,
            t: g.t, nacidas: g.nacidas, reiniciadas: g.reiniciadas, molde: g.molde, molde_a: g.molde_a,
            molde_d: g.molde_d, activas2: g.activas2, cuerpo_antes: g.cuerpo_antes, probada, vale: [false; 5], costo: [0.0; 5], choco: false, choco_ev: false, sin_mover: false, ventana_acc, ventana_a, visto, visto_t, visto_nuevo: vec![], sueno_cand, sueno, sueno_r, sueno_n, sueno_dolor, vec_w, vec_e, vec_s, dg_pred: [0.0; 25], modelo, dg_modelo: [0.0; 5], dg_alrededor: [0.0; 2], corre, vista_ant: None, confia, imag_d: [0.0; 5],
        }
    }
}

/// (GUSTO_TOPE) cuánto pesa la distancia de una necesidad a su equilibrio en el gusto del actor, con tope ±G
fn gusto_lejos(d: f64, c: &Config) -> f64 {
    if c.gusto_tope > 0.0 { d.clamp(-c.gusto_tope, c.gusto_tope) } else { d }
}

/// (IMAGINA_CORRE) la vista en una grilla (radio r + 2 de margen), 255 = no se ve
fn grilla(v: &Vista) -> (i64, Vec<u8>) {
    let r = v.v.iter().map(|&((x, y), _)| x.abs().max(y.abs())).max().unwrap_or(0) + 2;
    let ld = 2 * r + 1;
    let mut g = vec![255u8; (ld * ld) as usize];
    for &((x, y), k) in &v.v { g[((y + r) * ld + x + r) as usize] = k; }
    (r, g)
}

/// (etapa 23, NOMBRA_META) la palabra que tiene en la cabeza (sus pesos sobre lo que percibiría en cada dirección,
/// N_MOVER + base): la dirección que más se le parece recibe el átomo "me dijeron por acá" (el 42 de movimiento).
/// El 42 mismo no cuenta para elegir.
pub fn con_meta(s: &mut Sentir, w: &[f64]) {
    let puntaje = |r: &Vec<u16>| -> f64 {
        crate::mente::psum(r.iter().map(|&j| j as usize - N_ESTADO).filter(|&k| k < N_MOVER && k != 42 && k != 34).map(|k| w[k])) + w[N_MOVER]
    };
    if w.len() <= 4 {
        // (META_LUGAR) ya viene la dirección al destino recordado; (AVISA_LOBO) y/o la del lobo: pares [dirección, casillero]
        for par in w.chunks(2) {
            let d = par[0] as usize;
            s.mover[d].push((N_ESTADO + par[1] as usize) as u16);
            s.mover[d].sort_unstable();
            s.mover[d].dedup();
        }
        return;
    }
    let casillero = w.get(N_MOVER + 1).map_or(42, |&x| x as usize);
    let d = (0..4).fold(0, |m, d| if puntaje(&s.mover[d]) > puntaje(&s.mover[m]) { d } else { m });
    s.mover[d].push((N_ESTADO + casillero) as u16);
    s.mover[d].sort_unstable();
    s.mover[d].dedup();
}
