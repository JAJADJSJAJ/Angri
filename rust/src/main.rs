//! Angri: una simulación de un agente con cerebro bioinspirado. Todo en Rust,
//! sin dependencias. La config está en rust/config.txt (metida en el binario).
//!
//!   angri vivir [--carpeta DIR] ...             -> vida continua (ver vivir.rs)
//!   angri visor [--carpeta DIR] [--puerto P]    -> mirarla desde el navegador (visor.rs)
//!   angri medir [TICKS] [N] [CLAVE=VALOR ...]   -> métricas de N vidas (medir.rs)
//!   angri comparar TICKS N "A" "B" [-j J]       -> pares A/B con la misma semilla
//!   angri juntar CRUDO...                       -> junta porciones de comparar --crudo
//!   angri vida SEMILLA TICKS      [CLAVE=VALOR ...] -> métricas de una vida en JSON
//!   angri traza SEMILLA TICKS     ...              -> una línea por tick (bits exactos)
//!   angri foto SEMILLA TICKS [CADA] ...            -> la foto del visor (o una cada CADA ticks)
//!   angri velocidad SEMILLA TICKS ...              -> ticks/s
//!   angri retomar SEMILLA TICKS   ...              -> cortar, guardar, cargar y seguir da IDÉNTICO
//! En todos, `--config ARCHIVO` usa otra config en vez de la de adentro.
mod azar;
mod config;
mod extra;
mod foto;
mod guardar;
mod lenguaje;
mod mate;
mod medir;
mod mente;
mod mundo;
mod nombrar;
mod propia;
#[cfg(test)]
mod pruebas;
mod vida;
mod visor;
mod vivir;

use config::Config;
use mente::*;
use mundo::*;
use std::io::Write;
use vida::{Angri, Evento};

fn num(x: f64) -> String {
    if x.is_finite() { format!("{:?}", x) } else { "null".into() }
}

fn media_bool(xs: &[bool]) -> f64 {
    xs.iter().filter(|&&b| b).count() as f64 / xs.len() as f64
}

fn media_int(xs: &[i64]) -> f64 {
    xs.iter().sum::<i64>() as f64 / xs.len() as f64
}

/// Celdas a las que llega desde (x, y) sin pisar PELIGRO (con `pasa_peligro`, pisándolo), hasta `tope`.
fn region(b: &Bosque, x: i64, y: i64, pasa_peligro: bool, tope: usize) -> Vec<(i64, i64)> {
    let mut r = vec![(x, y)];
    let mut i = 0;
    while i < r.len() && r.len() <= tope {
        let (cx, cy) = r[i];
        i += 1;
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (nx, ny) = (cx + dx, cy + dy);
            if b.transitable(nx, ny) && (pasa_peligro || b.en(nx, ny) != PELIGRO) && !r.contains(&(nx, ny)) {
                r.push((nx, ny));
            }
        }
    }
    r
}

/// Bolsillo: sin pisar espinas llega a 3 celdas o menos, pero pisándolas sale (la espina es la puerta).
/// Devuelve las celdas del bolsillo.
fn bolsillo(b: &Bosque, x: i64, y: i64) -> Option<Vec<(i64, i64)>> {
    if b.en(x, y) == PELIGRO {
        return None;
    }
    let r = region(b, x, y, false, 3);
    if r.len() > 3 || region(b, x, y, true, 3).len() <= 3 {
        return None;
    }
    Some(r)
}

/// Las métricas de una vida (las de medir.py), como (nombre, número en texto).
fn metricas(semilla: u64, ticks: i64, c: &Config) -> Vec<(String, String)> {
    let mut a = Angri::new(semilla, c);
    let corte = (ticks as f64 * 0.8) as i64;
    let (mut fin_hambre, mut fin_comidas) = (0i64, 0i64); // (MAYOR_HASTA) el último 20 %, para ver qué queda
    let (mut malestar, mut fin) = (0.0f64, 0.0f64);
    let (mut heridas, mut comidas, mut novedades, mut hambre, mut alto) = (0i64, 0i64, 0i64, 0i64, 0i64);
    let bosque = c.bosque;
    let (mut sed, mut frio, mut mordidas, mut enfermo, mut bebidas, mut dormido, mut refugio) = (0i64, 0i64, 0i64, 0i64, 0i64, 0i64, 0i64);
    let (mut racha, mut racha_max) = (0i64, 0i64);
    let (mut techo_dormido, mut lleva, mut pila_max, mut refugio_propio, mut refugio_armado) = (0i64, 0i64, 0i64, 0i64, 0i64);
    let mut plantada = 0i64;
    // Paso 0 (métricas que no mienten): ventana de hambre, racha, despierta/dormida, crudas, estación, tope
    const VENT: usize = 10_000;
    let mut anillo = vec![false; VENT];
    let (mut en_vent, mut peor_vent, mut racha_h, mut racha_h_max) = (0i64, 0i64, 0i64, 0i64);
    let (mut desp, mut h_desp, mut h_dorm, mut cruda, mut tope) = (0i64, 0i64, 0i64, 0i64, 0i64);
    let (mut h_est, mut t_est) = ([0i64; 4], [0i64; 4]);
    let (mut cerca_pred, mut huye) = (0i64, 0i64);
    // Exposición vs evitación: cuánto estuvo al lado del peligro y cuánto se lastimó estando ahí
    let (mut expuesta, mut heridas_exp, mut pred2, mut mordidas_p2, mut recorrido) = (0i64, 0i64, 0i64, 0i64, 0i64);
    let mut anio = 0.0f64;
    let mut por_anio: Vec<f64> = vec![];
    let (mut desm_anio, mut desm_antes): (Vec<i64>, i64) = (vec![], 0); // desmayos en cada año (diagnóstico)
    let largo_anio = 4 * c.estacion_bosque;
    let (mut tardanzas, mut rondas): (Vec<i64>, Vec<i64>) = (vec![], vec![]);
    // [nueva, vieja, ticks desde el cambio, ticks cerca de la vieja]
    let mut pendiente: Option<((i64, i64), (i64, i64), i64, i64)> = None;
    let ventana = if c.estacion != 0 { c.estacion / 2 } else { 0 };
    let r = c.radio_fuente;
    // Diagnóstico (dg): solo miran, no tocan el azar ni el estado. [toda la vida, último 20 %]
    let (mut dg_ent, mut dg_ent_n) = ([0.0f64; 2], [0i64; 2]);
    let (mut dg_quieta, mut dg_desp) = ([0i64; 2], [0i64; 2]);
    // (PENSAR_CANSA) cuántas unidades propias activas por tick despierta: cuánto "piensa"
    let mut dg_activas = [0.0f64; 2];
    // (sueño) cada tramo despierta: largo y activas medias; y activas en los últimos 100 ticks antes de dormirse
    let (mut tr_len, mut tr_act, mut tr_ult, mut tr_prev) = (0i64, 0.0f64, std::collections::VecDeque::new(), true);
    let mut tr = [0.0f64; 7]; // n, Σlargo, Σlargo², Σact, Σact², Σlargo·act, Σact últimos 100
    let (mut dg_v, mut dg_v_n) = ([0.0f64; 2], [0i64; 2]);
    let (mut dg_dist, mut dg_dist_n) = ([0.0f64; 2], [0i64; 2]);
    // Bolsillo con espina por puerta: ticks adentro, entradas, aperturas (la espina se corre sola y queda salida
    // sin espina), salidas por esa apertura, cruces pisando la espina, comida a la vista adentro, racha máxima
    let mut bol_prev: Option<Vec<(i64, i64)>> = None;
    let mut abierto: Option<(Vec<(i64, i64)>, i64)> = None; // (celdas del bolsillo que se abrió, tick)
    let (mut bol_t, mut bol_entra, mut bol_abre, mut bol_sale_abre, mut bol_cruza) = (0i64, 0i64, 0i64, 0i64, 0i64);
    let mut enc15_t = 0i64;
    let (mut bol_racha, mut bol_racha_max, mut bol_comida_vista, mut bol_hambre) = (0i64, 0i64, 0i64, 0i64);
    let (mut bol_espera_abre, mut bol_desm) = (0i64, 0i64);
    // Con hambre fuera del bolsillo (cada 10 ticks): tamaño del encierro sin pisar espinas (≤3 / 4–15 / 16–60 /
    // >60 celdas) y si las espinas son la puerta; dormida, quieta despierta, comida pegada, en cueva; y cada
    // 1.000 ticks mayormente con hambre, el lado de la caja que recorrió
    let (mut hh_n, mut hh_enc, mut hh_puerta) = (0i64, [0i64; 4], 0i64);
    let (mut hh_dorm, mut hh_quieta, mut hh_pegada, mut hh_cueva, mut hh_come) = (0i64, 0i64, 0i64, 0i64, 0i64);
    let (mut caja, mut caja_h) = ((i64::MAX, i64::MAX, i64::MIN, i64::MIN), 0i64);
    let (mut hh_lado, mut hh_lado_n) = (0f64, 0i64);
    // quieta despierta con hambre afuera: probabilidad media de moverse a celda libre, de chocar (a roca, borde o
    // pila), de pisar espina, de quedarse y de hacer algo (agarrar, golpear...); y la entropía
    let (mut hq_n, mut hq_p) = (0i64, [0f64; 5]);
    // el error TD: el más grande en valor absoluto, cuándo pasó 100 por primera vez, y ticks despierta con una
    // acción a p >= 0,999 (congelada)
    let (mut td_max, mut td_100, mut p1) = (0f64, -1i64, 0i64);
    // (dg mord) cada mordida mirada desde el paso anterior: dónde estaba al elegir, dónde estaba el predador
    // que vio al elegir, si el predador estaba sin hartar, si era de noche y si estaba despierta
    let mut mord_prev: Option<((i64, i64), (i64, i64), bool, bool, bool)> = None;
    let (mut mord_n, mut mord_dorm, mut mord_noche, mut mord_desp) = (0i64, 0i64, 0i64, 0i64);
    let (mut mord_visto, mut mord_olido, mut mord_escape, mut mord_visto_escape, mut mord_d) = (0i64, 0i64, 0i64, 0i64, 0i64);
    let (mut mord_acerca, mut mord_igual, mut mord_aleja) = (0i64, 0i64, 0i64);
    let mut mord_acc = [0i64; 12]; // 0-3 moverse (11 = chocó), 4 quedarse, 5.. manos
    let mut acc_prev = 4usize;
    let mut vg = [0i64; 8];
    let (mut techos, mut tc): (Vec<(i64, i64)>, [i64; 12]) = (vec![], [0; 12]);
    // (dg lado) despierta con el predador al lado al elegir: p(quedarse), p(pasos que alejan), en cada mitad de la vida
    let (mut lado_n, mut lado_q, mut lado_h) = ([0i64; 2], [0f64; 2], [0f64; 2]);
    // (diagnóstico del crítico, etapa 15) sorpresa al comer: δ del tick en que come y del siguiente,
    // [con el mayor (t < MAYOR_HASTA), ya sola (último 20 %)]
    let (mut sorpresa, mut sorpresa_n, mut comio_antes) = ([0f64; 2], [0i64; 2], false);
    let mut dg_mayor_antes: Option<[f64; 5]> = None; // (MAYOR_HASTA) foto de las unidades del mayor cuando se va
    for t in 0..ticks {
        if c.mayor_hasta > 0 && t == c.mayor_hasta {
            if let Some(p) = &mut a.mente.propia {
                dg_mayor_antes = Some(dg_mayor(p));
                if c.mayor_recicla {
                    p.reciclar_con(&[(propia::N_ESTADO + 33) as u16, (propia::N_ESTADO + 34) as u16], c);
                }
            }
        }
        a.evento = Evento::Nada;
        let cambios = match &a.mundo { Mundo::G(g) => g.cambios, _ => 0 };
        let mut d0 = 99;
        if let Mundo::B(b) = &a.mundo {
            let (px, py) = b.predador;
            d0 = if b.harto == 0 { (px - a.x).abs() + (py - a.y).abs() } else { 99 };
        }
        let (x0, y0) = (a.x, a.y);
        let (mw, mh) = a.mundo.ancho_alto();
        let junto = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dy)| {
            let (x, y) = (x0 + dx, y0 + dy);
            x >= 0 && y >= 0 && x < mw && y < mh && a.mundo.en(x, y) == PELIGRO
        });
        a.tick(c);
        if let Mundo::B(b) = &a.mundo {
            if a.evento == Evento::Muerde {
                mord_n += 1;
                mord_noche += b.noche(c) as i64;
                if let Some((p0, pr, libre, _noche, desp)) = mord_prev {
                    if !desp {
                        mord_dorm += 1;
                    } else {
                        mord_desp += 1;
                        let dm = (pr.0 - p0.0).abs() + (pr.1 - p0.1).abs();
                        let dc = (pr.0 - p0.0).abs().max((pr.1 - p0.1).abs());
                        let radio = if _noche { c.vista_noche } else { c.vista_dia };
                        let visto = libre && dc <= radio;
                        let olido = libre && (dm <= c.olor_predador || (_noche && dm <= c.oido_predador));
                        mord_visto += visto as i64;
                        mord_olido += (olido && !visto) as i64;
                        mord_d += dm;
                        // ¿había un paso (o quedarse) que la dejara a 2 o más del predador, o en refugio?
                        let escape = MOVIMIENTOS.iter().any(|&(dx, dy)| {
                            let (nx, ny) = (p0.0 + dx, p0.1 + dy);
                            let (nx, ny) = if b.transitable(nx, ny) { (nx, ny) } else { p0 };
                            (nx - pr.0).abs() + (ny - pr.1).abs() >= 2 || b.refugio(nx, ny)
                        });
                        mord_escape += escape as i64;
                        // qué hizo: x0, y0 es donde quedó después de su paso
                        let da = (pr.0 - x0).abs() + (pr.1 - y0).abs();
                        if da < dm { mord_acerca += 1 } else if da == dm { mord_igual += 1 } else { mord_aleja += 1 }
                        mord_acc[if acc_prev < 4 && (x0, y0) == p0 { 11 } else { acc_prev.min(10) }] += 1;
                        mord_visto_escape += (escape && (visto || olido)) as i64;
                    }
                }
            }
            // (dg viga) la cadena del techo: lleva algo largo, mira a algo alto, la punta también apoya, intenta
            if c.objetos && a.despierto {
                if let Some(o) = a.lleva.filter(|o| o.largo >= 3) {
                    vg[0] += 1;
                    let (dx, dy) = MOVIMIENTOS[a.mira];
                    let (fx, fy) = (a.x + dx, a.y + dy);
                    let l = o.largo as i64;
                    let frente = b.altura(fx, fy) >= 2 && b.altura(fx, fy) < 9;
                    let punta = b.altura(fx + dx * (l - 1), fy + dy * (l - 1)) >= 2;
                    vg[1] += frente as i64;
                    vg[2] += (frente && punta) as i64;
                    vg[3] += (a.mente.a == crate::mente::APILAR) as i64;
                    // ¿en alguna de las 4 direcciones se podría (girando)?
                    vg[4] += MOVIMIENTOS[..4].iter().any(|&(dx, dy)| {
                        let (fx, fy) = (a.x + dx, a.y + dy);
                        let h = b.altura(fx, fy);
                        h >= 2 && h < 9 && b.altura(fx + dx * (l - 1), fy + dy * (l - 1)) >= 2
                    }) as i64;
                }
                if t % 1000 == 0 {
                    // en el mundo: objetos largos tirados, y pilas de 2+ con otro soporte alto a 2 celdas en línea
                    let (w, h) = a.mundo.ancho_alto();
                    for y in 0..h {
                        for x in 0..w {
                            let i = (y * w + x) as usize;
                            vg[5] += b.pilas[i].iter().filter(|o| o.largo >= 3 && o.eje == 0).count() as i64;
                            if b.pilas[i].len() >= 2 {
                                vg[6] += [(2i64, 0i64), (0, 2)].iter()
                                    .any(|&(dx, dy)| { let hh = b.altura(x + dx, y + dy); hh >= 2 && hh < 9 }) as i64;
                            }
                        }
                    }
                    vg[7] += 1;
                }
            }
            // (dg techo) ¿le sirve su techo? celdas con techo (se refrescan cada 50 ticks)
            if c.objetos {
                if t % 50 == 0 {
                    techos.clear();
                    let (w, h) = a.mundo.ancho_alto();
                    for y in 0..h {
                        for x in 0..w {
                            if b.cubierto(x, y) { techos.push((x, y)); }
                        }
                    }
                }
                let dist = techos.iter().map(|&(x, y)| (x - a.x).abs() + (y - a.y).abs()).min();
                let llueve = b.lluvia != 0;
                if llueve {
                    tc[0] += 1;
                    tc[1] += b.cubierto(a.x, a.y) as i64;
                    tc[2] += dist.map_or(false, |d| d <= 3) as i64;
                    tc[3] += (a.cuerpo.v[CALOR] < 0.4) as i64;
                    tc[4] += dist.is_some() as i64;
                }
                if a.evento == Evento::Duerme {
                    tc[5] += 1;
                    if let Some(d) = dist {
                        tc[6] += 1;
                        tc[7] += d;
                        tc[8] += (d <= 3) as i64;
                    }
                }
                if a.despierto && b.cubierto(a.x, a.y) {
                    tc[9] += 1;
                    tc[10] += (a.mente.a == 4) as i64;
                }
                tc[11] += (!a.despierto && a.evento == Evento::Muerde) as i64;
            }
            mord_prev = Some(((x0, y0), b.predador, b.harto == 0, b.noche(c), a.despierto));
            acc_prev = a.mente.a;
            let (px, py) = b.predador;
            if b.harto == 0 && a.despierto && (px - x0).abs() + (py - y0).abs() == 1 {
                let pr = a.mente.probs_ahora();
                let k = (2 * t / ticks.max(1)).min(1) as usize;
                lado_n[k] += 1;
                lado_q[k] += pr[4];
                for (i, &(dx, dy)) in MOVIMIENTOS[..4].iter().enumerate() {
                    let (nx, ny) = (x0 + dx, y0 + dy);
                    if b.transitable(nx, ny) && (nx - px).abs() + (ny - py).abs() >= 2 { lado_h[k] += pr[i]; }
                }
            }
        }
        {
            let d = a.mente.dopamina.abs();
            if d.is_finite() { td_max = td_max.max(d); }
            if td_100 < 0 && d > 100.0 { td_100 = t; }
            if a.despierto && a.mente.probs_ahora().iter().any(|&p| p >= 0.999) { p1 += 1; }
        }
        recorrido += (a.x - x0).abs() + (a.y - y0).abs();
        {
            let tramos: &[usize] = if t >= corte { &[0, 1] } else { &[0] };
            for &j in tramos {
                if a.despierto {
                    dg_desp[j] += 1;
                    dg_quieta[j] += (a.x == x0 && a.y == y0) as i64;
                    if let Some(p) = &a.mente.propia {
                        dg_activas[j] += p.activas_ahora().len() as f64;
                    }
                    let pr = a.mente.probs_ahora();
                    let na = pr.len();
                    let h: f64 = pr.iter().filter(|&&p| p > 0.0).map(|&p| -p * p.ln()).sum();
                    if na > 1 && h.is_finite() {
                        dg_ent[j] += h / (na as f64).ln();
                        dg_ent_n[j] += 1;
                    }
                }
                if let Some(p) = &a.mente.propia {
                    if p.vs.is_finite() {
                        dg_v[j] += p.vs;
                        dg_v_n[j] += 1;
                    }
                }
                if let (0, Mundo::B(b)) = (t % 100, &a.mundo) {
                    if let Some(d) = b.comida.iter().map(|e| (e.0 .0 - a.x).abs() + (e.0 .1 - a.y).abs()).min() {
                        dg_dist[j] += d as f64;
                        dg_dist_n[j] += 1;
                    }
                }
            }
        }
        {
            let act = a.mente.propia.as_ref().map_or(0.0, |p| p.activas_ahora().len() as f64);
            if a.despierto {
                tr_len += 1;
                tr_act += act;
                tr_ult.push_back(act);
                if tr_ult.len() > 100 { tr_ult.pop_front(); }
            } else if tr_prev && tr_len >= 100 {
                let (l, m) = (tr_len as f64, tr_act / tr_len as f64);
                let u = tr_ult.iter().sum::<f64>() / tr_ult.len() as f64;
                for (k, v) in [1.0, l, l * l, m, m * m, l * m, u].into_iter().enumerate() { tr[k] += v; }
            }
            if !a.despierto { tr_len = 0; tr_act = 0.0; tr_ult.clear(); }
            tr_prev = a.despierto;
        }
        if let Mundo::B(b) = &a.mundo {
            let ahora = bolsillo(b, a.x, a.y);
            // encierro de hasta 15 celdas cuya salida es pisar una espina (bolsillo grande incluido)
            if b.en(a.x, a.y) != PELIGRO && region(b, a.x, a.y, false, 15).len() <= 15 && region(b, a.x, a.y, true, 15).len() > 15 {
                enc15_t += 1;
            }
            match (&bol_prev, &ahora) {
                (None, Some(_)) => bol_entra += 1,
                (Some(p), None) => {
                    if b.en(a.x, a.y) == PELIGRO {
                        bol_cruza += 1;
                    } else if p.contains(&(a.x, a.y)) {
                        // sigue donde estaba pero ya no es bolsillo: la espina se corrió (o se fue la pila)
                        bol_abre += 1;
                        abierto = Some((p.clone(), t));
                    }
                }
                _ => {}
            }
            if let Some(cel) = &ahora {
                bol_t += 1;
                bol_racha += 1;
                bol_racha_max = bol_racha_max.max(bol_racha);
                bol_hambre += (a.cuerpo.v[ENERGIA] < 0.3) as i64;
                bol_desm += (a.evento == Evento::Desmaya) as i64;
                if t % 10 == 0 {
                    let vista = (a.x - 3..=a.x + 3).any(|x| (a.y - 3..=a.y + 3).any(|y| {
                        x >= 0 && y >= 0 && x < mw && y < mh && b.en(x, y) == COMIDA && !cel.contains(&(x, y))
                    }));
                    bol_comida_vista += vista as i64;
                }
                abierto = None; // se volvió a cerrar (o entró a otro) antes de salir
            } else {
                bol_racha = 0;
                if let Some((cel, t0)) = &abierto {
                    if cel.iter().all(|&(x, y)| (x - a.x).abs() + (y - a.y).abs() > 3) {
                        bol_sale_abre += 1;
                        bol_espera_abre += t - t0;
                        abierto = None;
                    }
                }
            }
            let hambrienta = a.cuerpo.v[ENERGIA] < 0.3;
            caja = (caja.0.min(a.x), caja.1.min(a.y), caja.2.max(a.x), caja.3.max(a.y));
            caja_h += hambrienta as i64;
            if (t + 1) % 1000 == 0 {
                if caja_h > 500 {
                    hh_lado += ((caja.2 - caja.0).max(caja.3 - caja.1) + 1) as f64;
                    hh_lado_n += 1;
                }
                caja = (i64::MAX, i64::MAX, i64::MIN, i64::MIN);
                caja_h = 0;
            }
            if hambrienta && ahora.is_none() {
                hh_come += (a.evento == Evento::Come) as i64;
                if t % 10 == 0 {
                    hh_n += 1;
                    let sin = region(b, a.x, a.y, false, 60).len();
                    hh_enc[if sin <= 3 { 0 } else if sin <= 15 { 1 } else if sin <= 60 { 2 } else { 3 }] += 1;
                    if sin <= 60 && region(b, a.x, a.y, true, 60).len() > 60 {
                        hh_puerta += 1;
                    }
                    hh_dorm += (!a.despierto) as i64;
                    hh_quieta += (a.despierto && a.x == x0 && a.y == y0) as i64;
                    if a.despierto && a.x == x0 && a.y == y0 {
                        let pr = a.mente.probs_ahora();
                        hq_n += 1;
                        for (k, &p) in pr.iter().enumerate() {
                            let j = if k < 4 {
                                let (dx, dy) = MOVIMIENTOS[k];
                                let (nx, ny) = (a.x + dx, a.y + dy);
                                if !b.transitable(nx, ny) { 1 } else if b.en(nx, ny) == PELIGRO { 2 } else { 0 }
                            } else if k == 4 { 3 } else { 4 };
                            hq_p[j] += p;
                        }
                    }
                    hh_pegada += [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)].iter()
                        .any(|&(dx, dy)| { let (x, y) = (a.x + dx, a.y + dy); x >= 0 && y >= 0 && x < mw && y < mh && b.en(x, y) == COMIDA }) as i64;
                    hh_cueva += (b.zona_en(a.x, a.y) == Z_CUEVA) as i64;
                }
            }
            bol_prev = ahora;
        }
        if junto {
            expuesta += 1;
            heridas_exp += (a.evento == Evento::Lastima) as i64;
        }
        if d0 <= 2 {
            pred2 += 1;
            mordidas_p2 += (a.evento == Evento::Muerde) as i64;
        }
        let cerca = |a: &Angri, p: (i64, i64)| (a.x - p.0).abs() <= r && (a.y - p.1).abs() <= r;
        if let Mundo::G(g) = &a.mundo {
            if g.cambios != cambios {
                if let Some(p) = pendiente {
                    tardanzas.push(ventana);
                    rondas.push(p.3);
                }
                let (vieja, nueva) = g.cambio.unwrap();
                pendiente = Some((nueva, vieja, 0, 0));
            }
        }
        if let Some(mut p) = pendiente {
            p.2 += 1;
            p.3 += (cerca(&a, p.1) && a.despierto) as i64;
            pendiente = Some(p);
            if a.evento == Evento::Come && cerca(&a, p.0) {
                tardanzas.push(p.2);
                rondas.push(p.3);
                pendiente = None;
            } else if p.2 >= ventana {
                tardanzas.push(ventana);
                rondas.push(p.3);
                pendiente = None;
            }
        }
        let m = a.malestar(c);
        malestar += m;
        if c.mayor_hasta > 0 {
            let tramo = if t < c.mayor_hasta { Some(0) } else if t >= corte { Some(1) } else { None };
            let come = a.evento == Evento::Come;
            if let Some(j) = tramo {
                if come || comio_antes {
                    sorpresa[j] += a.mente.dopamina;
                }
                if come {
                    sorpresa_n[j] += 1;
                }
            }
            comio_antes = come;
        }
        if t >= corte {
            fin += m;
            fin_hambre += (a.cuerpo.v[ENERGIA] < 0.3) as i64;
            fin_comidas += (a.evento == Evento::Come) as i64;
        }
        heridas += (a.evento == Evento::Lastima) as i64;
        comidas += (a.evento == Evento::Come) as i64;
        novedades += (a.evento == Evento::Descubre) as i64;
        let con_hambre = a.cuerpo.v[ENERGIA] < 0.3;
        hambre += con_hambre as i64;
        let i = (t as usize) % VENT;
        en_vent += con_hambre as i64 - anillo[i] as i64;
        anillo[i] = con_hambre;
        if t as usize + 1 >= VENT.min(ticks as usize) {
            peor_vent = peor_vent.max(en_vent);
        }
        racha_h = if con_hambre { racha_h + 1 } else { 0 };
        racha_h_max = racha_h_max.max(racha_h);
        if a.despierto {
            desp += 1;
            h_desp += con_hambre as i64;
        } else {
            h_dorm += con_hambre as i64;
        }
        // necesidades "de más es mejor" (equilibrio alto): energía, integridad, agua, calor
        let v = &a.cuerpo.v;
        cruda += (0..a.cuerpo.n).any(|k| c.equilibrio[k] >= 0.5 && v[k] < 0.15) as i64;
        tope += (m >= c.malestar_maximo - 1e-9) as i64;
        alto += (m > c.malestar_alto) as i64;
        racha = if m > c.malestar_alto { racha + 1 } else { 0 };
        racha_max = racha_max.max(racha);
        if let Mundo::B(b) = &a.mundo {
            let v = &a.cuerpo.v;
            anio += m;
            let e = b.estacion(c) as usize;
            t_est[e] += 1;
            h_est[e] += con_hambre as i64;
            if (t + 1) % largo_anio == 0 {
                por_anio.push(anio / largo_anio as f64);
                desm_anio.push(a.desmayos - desm_antes);
                desm_antes = a.desmayos;
                anio = 0.0;
            }
            if a.despierto && b.en(a.x, a.y) == AGUA && v[AGUA_N] > 0.9 {
                plantada += 1;
            }
            if d0 <= 5 && a.despierto && a.evento != Evento::Desmaya {
                let (px, py) = b.predador;
                cerca_pred += 1;
                huye += ((px - a.x).abs() + (py - a.y).abs() > d0) as i64;
            }
            sed += (v[AGUA_N] < 0.3) as i64;
            frio += (v[CALOR] < 0.4) as i64;
            mordidas += (a.evento == Evento::Muerde) as i64;
            enfermo += (a.evento == Evento::Enferma) as i64;
            bebidas += (a.evento == Evento::Bebe) as i64;
            if !a.despierto {
                dormido += 1;
                refugio += (b.zona_en(a.x, a.y) == Z_CUEVA) as i64;
            }
            if c.objetos {
                if !a.despierto {
                    techo_dormido += b.cubierto(a.x, a.y) as i64;
                    refugio_propio += (b.refugio(a.x, a.y) && b.zona_en(a.x, a.y) != Z_CUEVA) as i64;
                    refugio_armado += b.refugio_armado(a.x, a.y) as i64;
                }
                lleva += a.lleva.is_some() as i64;
                if t % 100 == 0 {
                    pila_max = pila_max.max(b.pilas.iter().map(|p| p.len() as i64).max().unwrap_or(0));
                }
            }
        }
    }
    let tk = ticks as f64;
    let mut o: Vec<(String, String)> = vec![];
    let mut f = |k: &str, v: String| o.push((k.to_string(), v));
    f("malestar", num(malestar / tk));
    f("mal. final", num(fin / (ticks - corte) as f64));
    if c.mayor_hasta > 0 {
        f("% hambre final", num((100 * fin_hambre) as f64 / (ticks - corte) as f64));
        f("comidas final", fin_comidas.to_string());
        f("dg sorpresa al comer con mayor", num(sorpresa[0] / sorpresa_n[0].max(1) as f64));
        f("dg sorpresa al comer final", num(sorpresa[1] / sorpresa_n[1].max(1) as f64));
    }
    f("heridas", heridas.to_string());
    f("comidas", comidas.to_string());
    f("novedades", novedades.to_string());
    f("suenos", a.suenos.to_string());
    f("% hambre", num((100 * hambre) as f64 / tk));
    f("% trabadas", num(100.0 * if hambre as f64 / tk > 0.6 { 1.0 } else { 0.0 }));
    f("peor 10k hambre", num((100 * peor_vent) as f64 / VENT.min(ticks as usize) as f64));
    f("racha hambre", racha_h_max.to_string());
    f("% hambre desp", num((100 * h_desp) as f64 / desp.max(1) as f64));
    f("% hambre dorm", num((100 * h_dorm) as f64 / (ticks - desp).max(1) as f64));
    f("% mal alto", num((100 * alto) as f64 / tk));
    f("% cruda<0.15", num((100 * cruda) as f64 / tk));
    f("% mal tope", num((100 * tope) as f64 / tk));
    f("racha alta", racha_max.to_string());
    f("% expuesta", num((100 * expuesta) as f64 / tk));
    f("heridas/1k exp", num(1000.0 * heridas_exp as f64 / expuesta.max(1) as f64));
    f("recorrido", recorrido.to_string());
    if bosque {
        f("% sed", num((100 * sed) as f64 / tk));
        f("% frío", num((100 * frio) as f64 / tk));
        f("mordidas", mordidas.to_string());
        f("% pred<=2", num((100 * pred2) as f64 / tk));
        f("mordidas/1k pred<=2", num(1000.0 * mordidas_p2 as f64 / pred2.max(1) as f64));
        f("enfermó", enfermo.to_string());
        f("bebe", bebidas.to_string());
        f("% duerme cueva", num((100 * refugio) as f64 / dormido.max(1) as f64));
        f("desmayos", a.desmayos.to_string());
        for (i, k) in ["hambre", "sed", "frio", "heridas"].iter().enumerate() {
            f(&format!("desm. {k}"), a.causas[i].to_string());
        }
        f("% plantada", num((100 * plantada) as f64 / tk));
        for (e, k) in ["prim", "ver", "oto", "inv"].iter().enumerate() {
            if t_est[e] > 0 {
                f(&format!("% hambre {k}"), num((100 * h_est[e]) as f64 / t_est[e] as f64));
            }
        }
        f("% huye", num(if cerca_pred != 0 { (100 * huye) as f64 / cerca_pred as f64 } else { 0.0 }));
        for (i, x) in por_anio.iter().enumerate() {
            f(&format!("mal. año {}", i + 1), num(*x));
        }
        if let Some(n) = a.nombra.as_ref() {
            f("dg % sigue dicha", num(100.0 * n.seguidas as f64 / n.dadas.max(1) as f64));
            f("dg dichas", n.dadas.to_string());
            f("dg metas", n.metas.to_string());
            f("dg % llega a la meta", num(100.0 * n.llegadas as f64 / n.metas.max(1) as f64));
            for k in 0..8 {
                let w = crate::nombrar::PALABRAS[crate::nombrar::CON_LUGAR[k]];
                f(&format!("dg pide {w}"), n.pedidas[k].to_string());
                f(&format!("dg atendida {w}"), n.atendidas[k].to_string());
            }
        }
        for (i, x) in desm_anio.iter().enumerate() {
            f(&format!("dg desm. año {}", i + 1), x.to_string());
        }
        if let (true, Mundo::B(b)) = (c.objetos, &a.mundo) {
            for (i, k) in vida::HECHOS.iter().enumerate() {
                f(k, a.hechos[i].to_string());
            }
            f("% lleva", num((100 * lleva) as f64 / tk));
            f("pila max", pila_max.to_string());
            f("techo final", b.techo.iter().filter(|&&t| t > 0).count().to_string());
            f("% duerme techo", num((100 * techo_dormido) as f64 / dormido.max(1) as f64));
            f("% duerme refugio propio", num((100 * refugio_propio) as f64 / dormido.max(1) as f64));
            f("% duerme refugio armado", num((100 * refugio_armado) as f64 / dormido.max(1) as f64));
        }
    } else {
        f("encuentra", num(if tardanzas.is_empty() { 0.0 } else { media_int(&tardanzas) }));
        f("ronda vieja", num(if rondas.is_empty() { 0.0 } else { media_int(&rondas) }));
    }
    {
        let m = |s: f64, n: i64| if n > 0 { s / n as f64 } else { f64::NAN };
        for (j, suf) in ["", " final"].iter().enumerate() {
            f(&format!("dg entropía{suf}"), num(m(dg_ent[j], dg_ent_n[j])));
            f(&format!("dg quieta %{suf}"), num(100.0 * m(dg_quieta[j] as f64, dg_desp[j])));
            f(&format!("dg activas{suf}"), num(m(dg_activas[j], dg_desp[j])));
            if a.mente.propia.is_some() {
                f(&format!("dg V{suf}"), num(m(dg_v[j], dg_v_n[j])));
            }
            if bosque {
                f(&format!("dg dist comida{suf}"), num(m(dg_dist[j], dg_dist_n[j])));
            }
        }
        if bosque {
            let pm = |x: i64, n: i64| num(100.0 * x as f64 / n.max(1) as f64);
        f("dg mord n", mord_n.to_string());
        if let (Some(p), true) = (&a.mente.propia, c.modelo_mundo > 0.0) {
            // (MODELO_MUNDO) de los átomos del estado que cambian de un paso al otro, cuántos acierta;
            // y errores por paso del modelo contra "todo sigue igual"
            let d = &p.dg_modelo;
            let n = d[0].max(1.0);
            f("dg modelo acierta cambios %", num(100.0 * d[2] / d[1].max(1.0)));
            f("dg modelo errores/paso", num(d[3] / n));
            f("dg sigue igual errores/paso", num(d[4] / n));
            if c.imagina_alrededor {
                f("dg alrededor errores/paso", num(p.dg_alrededor[0] / n));
                f("dg alrededor sigue igual", num(p.dg_alrededor[1] / n));
            }
        }
        if let (Some(p), true) = (&a.mente.propia, c.imagina_corre) {
            // (IMAGINA_CORRE) de los 4 pasos y quedarse, en cuántos el corrimiento aprendido es el de verdad,
            // y qué tan claro (coincidencia media del elegido)
            let (mut bien, mut claro) = (0, 0.0);
            if !p.corre.is_empty() {
                for a in 0..5 {
                    let t = &p.corre[a * 26..(a + 1) * 26];
                    let i = (0..25).fold(12, |m, i| if t[i] > t[m] { i } else { m });
                    let (mx, my) = crate::mente::MOVIMIENTOS[a];
                    bien += ((i as i64 % 5 - 2, i as i64 / 5 - 2) == (mx, my)) as i64;
                    claro += t[i] / t[25].max(1.0) / 5.0;
                }
            }
            f("dg corre bien de 5", bien.to_string());
            f("dg corre coincide %", num(100.0 * claro));
            f("dg confia", num(p.confia));
        }
        if let Some(p) = &a.mente.propia {
            // qué tan bien predice cómo le cambia el cuerpo (R², 1 = perfecto, 0 = como adivinar el promedio)
            let d = &p.dg_pred;
            let n = d[0].max(1.0);
            for (i, nom) in ["energía+", "energía−", "integridad+", "integridad−", "calor+", "calor−"].iter().enumerate() {
                let b = 1 + 4 * i;
                let var = d[b + 1] / n - (d[b] / n).powi(2);
                f(&format!("dg R2 {nom} estado"), num(1.0 - d[b + 2] / n / var.max(1e-12)));
                f(&format!("dg R2 {nom} acción"), num(1.0 - d[b + 3] / n / var.max(1e-12)));
            }
        }
        {
            let n = tr[0].max(1.0);
            let (ml, ma) = (tr[1] / n, tr[3] / n);
            let (vl, va) = (tr[2] / n - ml * ml, tr[4] / n - ma * ma);
            f("dg vigilia", num(ml));
            f("dg vigilia cv", num(vl.max(0.0).sqrt() / ml.max(1e-9)));
            f("dg corr vigilia-activas", num((tr[5] / n - ml * ma) / (vl * va).max(1e-18).sqrt()));
            f("dg activas pre-sueño/tramo", num(tr[6] / n / ma.max(1e-9)));
        }
        f("dg mord % noche", pm(mord_noche, mord_n));
        f("dg mord % dormida", pm(mord_dorm, mord_n));
        f("dg mord desp % vio", pm(mord_visto, mord_desp));
        f("dg mord desp % solo olio", pm(mord_olido, mord_desp));
        f("dg mord desp % no lo sintio", pm(mord_desp - mord_visto - mord_olido, mord_desp));
        f("dg mord desp % tenia escape", pm(mord_escape, mord_desp));
        f("dg mord desp % lo sintio y tenia escape", pm(mord_visto_escape, mord_desp));
        f("dg mord desp % se acerco", pm(mord_acerca, mord_desp));
        f("dg mord desp % misma dist", pm(mord_igual, mord_desp));
        f("dg mord desp % se alejo", pm(mord_aleja, mord_desp));
        for (i, k) in ["mov", "mov", "mov", "mov", "quedarse", "manos", "manos", "manos", "manos", "manos", "manos", "choca"].iter().enumerate() {
            if i == 0 || (i >= 4 && i != 6 && i != 7 && i != 8 && i != 9 && i != 10) {
                let x: i64 = match i { 0 => mord_acc[..4].iter().sum(), 5 => mord_acc[5..11].iter().sum(), _ => mord_acc[i] };
                f(&format!("dg mord desp % {k}"), pm(x, mord_desp));
            }
        }
        for k in 0..2 {
            f(&format!("dg lado{} ticks", k + 1), lado_n[k].to_string());
            f(&format!("dg lado{} p quedarse", k + 1), num(lado_q[k] / lado_n[k].max(1) as f64));
            f(&format!("dg lado{} p alejarse", k + 1), num(lado_h[k] / lado_n[k].max(1) as f64));
        }
        f("dg viga ticks lleva largo", vg[0].to_string());
        f("dg viga % mira alto", pm(vg[1], vg[0]));
        f("dg viga % se podia", pm(vg[2], vg[0]));
        f("dg viga % se podia girando", pm(vg[4], vg[0]));
        f("dg viga % apila con largo", pm(vg[3], vg[0]));
        f("dg viga largos tirados", num(vg[5] as f64 / vg[7].max(1) as f64));
        f("dg viga pares de soportes", num(vg[6] as f64 / vg[7].max(1) as f64));
        f("dg techo % lluvia", pm(tc[0], ticks));
        f("dg techo lluvia % bajo techo", pm(tc[1], tc[0]));
        f("dg techo lluvia % hay techo", pm(tc[4], tc[0]));
        f("dg techo lluvia % techo a <=3", pm(tc[2], tc[0]));
        f("dg techo lluvia % frio", pm(tc[3], tc[0]));
        f("dg techo duerme % hay techo", pm(tc[6], tc[5]));
        f("dg techo duerme dist", num(tc[7] as f64 / tc[6].max(1) as f64));
        f("dg techo duerme % techo a <=3", pm(tc[8], tc[5]));
        f("dg techo ticks bajo techo", tc[9].to_string());
        f("dg techo bajo techo % quedarse", pm(tc[10], tc[9]));
        f("dg mordidas dormida", tc[11].to_string());
        f("dg mord desp dist", num(mord_d as f64 / mord_desp.max(1) as f64));
        f("dg % bolsillo", num((100 * bol_t) as f64 / tk));
            f("dg % encierro espina", num((100 * enc15_t) as f64 / tk));
            f("dg bols entra", bol_entra.to_string());
            f("dg bols abre", bol_abre.to_string());
            f("dg bols sale abre", bol_sale_abre.to_string());
            f("dg bols espera sale", num(m(bol_espera_abre as f64, bol_sale_abre)));
            f("dg bols cruza", bol_cruza.to_string());
            f("dg bols racha", bol_racha_max.to_string());
            f("dg bols % hambre", num(100.0 * m(bol_hambre as f64, bol_t)));
            f("dg bols % comida vista", num(100.0 * m(bol_comida_vista as f64, (bol_t + 9) / 10)));
            f("dg bols desmayos", bol_desm.to_string());
            f("dg td max", num(td_max));
            f("dg td >100 tick", td_100.to_string());
            f("dg % p>=0.999", num((100 * p1) as f64 / tk));
            let p = |x: i64| num(100.0 * m(x as f64, hh_n));
            f("dg hh ticks", (10 * hh_n).to_string());
            for (i, k) in ["<=3", "4-15", "16-60", ">60"].iter().enumerate() {
                f(&format!("dg hh % encierro {k}"), p(hh_enc[i]));
            }
            f("dg hh % puerta espina", p(hh_puerta));
            f("dg hh % dormida", p(hh_dorm));
            f("dg hh % quieta", p(hh_quieta));
            f("dg hh % comida pegada", p(hh_pegada));
            f("dg hh % cueva", p(hh_cueva));
            f("dg hh come/1k", num(1000.0 * m(hh_come as f64, 10 * hh_n)));
            f("dg hh lado 1k", num(m(hh_lado, hh_lado_n)));
            for (j, k) in ["libre", "choca", "espina", "queda", "hace"].iter().enumerate() {
                f(&format!("dg hq p {k}"), num(m(hq_p[j], hq_n)));
            }
        }
    }
    if let Some(p) = &a.mente.propia {
        // al final de la vida: el banco (no-átomos) y los átomos solos
        let (atomos, banco) = p.unidades.split_at(propia::N_ATOMOS);
        let vivas: Vec<&propia::Unidad> = banco.iter().filter(|u| u.k > 0).collect();
        let wabs = |u: &propia::Unidad| if u.mover { u.w[0].abs() } else { u.w.iter().map(|x| x.abs()).sum::<f64>() / NACC as f64 };
        let mm = |xs: Vec<f64>| if xs.is_empty() { f64::NAN } else { xs.iter().sum::<f64>() / xs.len() as f64 };
        f("dg unidades", vivas.len().to_string());
        f("dg util", num(mm(vivas.iter().map(|u| u.util).collect())));
        f("dg |w| átomos", num(mm(atomos.iter().map(|u| wabs(u)).collect())));
        f("dg |w| banco", num(mm(vivas.iter().map(|u| wabs(u)).collect())));
        // q[0] = suba de energía predicha, q[1] = baja (PREDICE[0] = ENERGIA): neto = q[0] - q[1]
        let qe: Vec<f64> = p.activas_ahora().iter().filter(|&&(_, mk)| !propia::Propia::es_del_estado(mk))
            .map(|&(u, _)| { let q = &p.unidades[u as usize].q; q[0] - q[1] }).collect();
        // si en el último tick no hay unidades de movimiento activas, se promedian todas las de movimiento vivas
        let qe = if qe.is_empty() {
            p.unidades.iter().filter(|u| u.mover && u.k > 0).map(|u| u.q[0] - u.q[1]).collect()
        } else { qe };
        f("dg q energía", num(mm(qe)));
        if c.mayor_hasta > 0 {
            let ahora = dg_mayor(p);
            let antes = dg_mayor_antes.unwrap_or([f64::NAN; 5]);
            for (k, nombre) in ["n", "% |w| banco", "|w| acerco", "|w| fue", "|w| comida"].iter().enumerate() {
                f(&format!("dg mayor {nombre} al irse"), num(antes[k]));
                f(&format!("dg mayor {nombre} final"), num(ahora[k]));
            }
        }
        let (vivas, mezclan) = p.resumen();
        f("unidades", vivas.to_string());
        f("mezclan", mezclan.to_string());
        f("reiniciadas", p.reiniciadas.to_string());
    }
    let ac = &a.oido.aciertos;
    if !ac.is_empty() {
        let n = ac.len();
        let tramo: Vec<bool> = ac[(n as f64 * 0.8) as usize..].iter().map(|x| x.0).collect();
        let nuevas: Vec<bool> = ac[n / 5..].iter().filter(|x| x.1).map(|x| x.0).collect();
        if let Some(h) = &a.habla {
            if !h.pedidos.is_empty() {
                let ped = &h.pedidos;
                let mut tramo_p: Vec<bool> = ped.iter().filter(|p| p.1 as f64 >= tk * 0.8).map(|p| p.0).collect();
                if tramo_p.is_empty() {
                    tramo_p = ped.iter().map(|p| p.0).collect();
                }
                f("pide bien %", num(100.0 * media_bool(&tramo_p)));
                f("pedidos", ped.len().to_string());
            }
        }
        f("entiende %", num(100.0 * media_bool(&tramo)));
        f("confianza", num(a.oido.confianza));
        if !nuevas.is_empty() {
            f("frase nueva %", num(100.0 * media_bool(&nuevas)));
        }
        if c.composicion != 0 {
            if let Some(ic) = a.oido.indice_composicion {
                let nuevas: Vec<bool> = ac[ic..].iter().filter(|x| x.1).map(|x| x.0).take(20).collect();
                f("examen %", num(100.0 * media_bool(&a.oido.examen)));
                f("compone n", nuevas.len().to_string());
                f("compone ok", nuevas.iter().filter(|&&b| b).count().to_string());
            }
        }
        if c.cambio_significado != 0 {
            if let Some(i) = a.oido.indice_cambio {
                let tramo: Vec<bool> = ac[i.min(n)..(i + 100).min(n)].iter().map(|x| x.0).collect();
                f("reaprende %", num(if tramo.is_empty() { 0.0 } else { 100.0 * media_bool(&tramo) }));
            }
        }
    }
    o
}

/// Las métricas en JSON, una línea (el formato de siempre: lo usa la referencia).
/// (diagnóstico de la etapa 15) cuánto de la mente propia está armado alrededor del mayor: unidades del banco
/// con "me acerco al mayor" o "voy para donde fue", qué % del |w| del banco se llevan, y el peso de los dos
/// átomos solos
fn dg_mayor(p: &propia::Propia) -> [f64; 5] {
    let (a1, a2) = ((propia::N_ESTADO + 33) as u16, (propia::N_ESTADO + 34) as u16);
    let banco = &p.unidades[propia::N_ATOMOS..];
    let wabs = |u: &propia::Unidad| if u.mover { u.w[0].abs() } else { u.w.iter().map(|x| x.abs()).sum::<f64>() / NACC as f64 };
    let (mut n, mut wm, mut wt) = (0.0, 0.0, 0.0);
    for u in banco.iter().filter(|u| u.k > 0) {
        let w = wabs(u);
        wt += w;
        if u.atomos[..u.k as usize].iter().any(|&x| x == a1 || x == a2) {
            n += 1.0;
            wm += w;
        }
    }
    // |w| de los átomos de comida: "comida en el destino" y "me acerco a comida a distancia d" (d = 1..6)
    let m = propia::N_ESTADO + COMIDA as usize;
    let comida: f64 = std::iter::once(m).chain((0..6).map(|d| propia::N_ESTADO + 44 + COMIDA as usize * 6 + d))
        .map(|u| p.unidades[u].w[0].abs()).sum::<f64>() / 7.0;
    [n, 100.0 * wm / wt.max(1e-12), p.unidades[a1 as usize].w[0].abs(), p.unidades[a2 as usize].w[0].abs(), comida]
}

fn una_vida(semilla: u64, ticks: i64, c: &Config) -> String {
    // Las métricas del paso 0 (revisión del diseño) solo miran la vida: quedan fuera de la referencia
    // para que la huella de la vida siga siendo la misma.
    const PASO0: [&str; 16] = ["peor 10k hambre", "racha hambre", "% hambre desp", "% hambre dorm", "% cruda<0.15",
        "% mal tope", "% hambre prim", "% hambre ver", "% hambre oto", "% hambre inv",
        // exposición vs evitación (también solo miran)
        "% expuesta", "heridas/1k exp", "recorrido", "% pred<=2", "mordidas/1k pred<=2", "% duerme refugio armado"];
    // las de diagnóstico ("dg ...") también solo miran
    let partes: Vec<String> = metricas(semilla, ticks, c).iter().filter(|(k, _)| !PASO0.contains(&k.as_str()) && !k.starts_with("dg ")).map(|(k, v)| format!("\"{}\": {}", k, v)).collect();
    format!("{{{}}}", partes.join(", "))
}

/// El renglón de la traza de un tick (lo mismo que arma probar_rust.py en Python).
fn linea_traza(a: &Angri, c: &Config) -> String {
    let mut l = format!("{} {} {} {} {:016x}", a.edad, a.x, a.y, a.despierto as i32, a.malestar(c).to_bits());
    for k in 0..a.cuerpo.n {
        l += &format!(" {:016x}", a.cuerpo.v[k].to_bits());
    }
    l += &format!(" {:016x} {:016x}", a.quimica.adenosina.to_bits(), a.mente.dopamina.to_bits());
    l += &format!(" {:016x} {:016x}", a.quimica.noradrenalina.to_bits(), a.oido.confianza.to_bits());
    let foco = a.talamo.as_ref().and_then(|t| t.foco).map_or(-1, |f| f as i64);
    let pedidos = a.habla.as_ref().map_or(0, |h| h.pedidos.len());
    l += &format!(" {} {} {}", foco, pedidos, a.oido.aciertos.len());
    l
}

fn traza(semilla: u64, ticks: i64, c: &Config) {
    let mut a = Angri::new(semilla, c);
    let out = std::io::stdout();
    let mut out = std::io::BufWriter::new(out.lock());
    for _ in 0..ticks {
        a.tick(c);
        writeln!(out, "{}", linea_traza(&a, c)).unwrap();
    }
}

/// Prueba de retomar (como probar_retomar.py): una vida de un tirón contra la
/// misma vida cortada a la mitad, guardada a disco, cargada y seguida.
fn retomar(semilla: u64, ticks: i64, c: &Config) -> bool {
    let mut a = Angri::new(semilla, c);
    for _ in 0..ticks {
        a.tick(c);
    }
    let mut b = Angri::new(semilla, c);
    for _ in 0..ticks / 2 {
        b.tick(c);
    }
    let ruta = std::env::temp_dir().join(format!("angri-retomar-{}-{semilla}.txt", std::process::id()));
    guardar::escribir_archivo(&ruta, &b.volcar()).expect("no pude guardar");
    drop(b);
    let texto = std::fs::read_to_string(&ruta).expect("no pude leer");
    let _ = std::fs::remove_file(&ruta);
    let mut cc = Angri::desde_texto(&texto);
    for _ in 0..ticks - ticks / 2 {
        cc.tick(c);
    }
    let (ja, jc) = (a.volcar(), cc.volcar());
    println!("{} ticks, semilla {}: edad {}/{}, malestar {:.6}/{:.6}, mente {} bytes",
             ticks, semilla, a.edad, cc.edad, a.malestar(c), cc.malestar(c), ja.len());
    let igual = ja == jc;
    println!("{}", if igual { "IDÉNTICO" } else { "DISTINTO" });
    igual
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let resto = if args.len() > 2 { &args[2..] } else { &[] };
    match args.get(1).map(|s| s.as_str()) {
        Some("vivir") => return vivir::vivir(resto),
        Some("medir") => return medir::medir(resto),
        Some("comparar") => return medir::comparar(resto),
        Some("juntar") => return medir::juntar(resto),
        Some("visor") => return visor::visor(resto),
        Some("examen") => return nombrar::examen(resto),
        Some("vida" | "traza" | "foto" | "palabras" | "grabar" | "velocidad" | "retomar") if args.len() >= 4 => {}
        _ => {
            eprintln!("{}", AYUDA);
            std::process::exit(1);
        }
    }
    let semilla: u64 = args[2].parse().expect("semilla");
    let ticks: i64 = args[3].parse().expect("ticks");
    // resto: [CADA] (solo foto), CLAVE=VALOR..., --config ARCHIVO
    let (mut ajustes, mut archivo, mut sueltos) = (vec![], None, vec![]);
    let mut i = 4;
    while i < args.len() {
        if args[i] == "--config" {
            archivo = args.get(i + 1).cloned();
            i += 1;
        } else if args[i].contains('=') {
            ajustes.push(args[i].clone());
        } else {
            sueltos.push(args[i].clone());
        }
        i += 1;
    }
    let (_, c) = config::armar(archivo.as_deref(), &ajustes);
    match args[1].as_str() {
        "vida" => println!("{}", una_vida(semilla, ticks, &c)),
        "traza" => traza(semilla, ticks, &c),
        "foto" => {
            // con CADA, una foto cada CADA ticks
            let cada: i64 = sueltos.first().map_or(ticks.max(1), |x| x.parse().expect("cada"));
            let mut a = Angri::new(semilla, &c);
            for t in 1..=ticks {
                a.evento = Evento::Nada;
                a.tick(&c);
                if t % cada == 0 {
                    println!("{}", foto::foto(&a, &c));
                }
            }
        }
        "palabras" => nombrar::tabla(semilla, ticks, &c),
        "grabar" => {
            // (visor) un cuadro por tick para mirarla fluida y exportar video; [DESDE]: vive antes sin grabar
            let desde: i64 = sueltos.first().map_or(0, |x| x.parse().expect("desde"));
            let mut a = Angri::new(semilla, &c);
            for _ in 0..desde {
                a.evento = Evento::Nada;
                a.tick(&c);
            }
            use std::io::Write;
            let mut sal = std::io::BufWriter::new(std::io::stdout().lock());
            let _ = writeln!(sal, "{}", foto::cabecera(&a, &c, semilla, desde));
            let mut previo = foto::Previo::default();
            let _ = writeln!(sal, "{}", foto::cuadro(&a, &c, &mut previo));
            for _ in 0..ticks {
                a.evento = Evento::Nada;
                a.tick(&c);
                let _ = writeln!(sal, "{}", foto::cuadro(&a, &c, &mut previo));
            }
        }
        "retomar" => {
            if !retomar(semilla, ticks, &c) {
                std::process::exit(1);
            }
        }
        _ => {
            let t0 = std::time::Instant::now();
            let mut a = Angri::new(semilla, &c);
            for _ in 0..ticks {
                a.tick(&c);
            }
            let s = t0.elapsed().as_secs_f64();
            println!("{} ticks en {:.3} s: {:.0} ticks/s (malestar final {:.6})", ticks, s, ticks as f64 / s, a.malestar(&c));
        }
    }
}

const AYUDA: &str = "uso: angri vivir [--carpeta DIR] [--ticks N] [--semilla S] [--ventana W] [--guardar G]
                   [--panel] [--foto S] [--estado] [CLAVE=VALOR ...]
     angri visor [--carpeta DIR] [--puerto P] [--host H] [--grabacion VIDA.jsonl]
     angri medir [TICKS] [N] [azar|reflejos] [CLAVE=VALOR ...] [-j J]
     angri comparar TICKS N \"AJUSTES A\" \"AJUSTES B\" [-j J] [--desde K] [--crudo SALIDA.tsv]
     angri juntar CRUDO.tsv ...
     angri vida|traza|foto|velocidad|retomar SEMILLA TICKS [CLAVE=VALOR ...]
     angri grabar SEMILLA TICKS [DESDE] [CLAVE=VALOR ...] > vida.jsonl  (mirarla con angri visor --grabacion)
  (todos aceptan --config ARCHIVO; la de por defecto es rust/config.txt)";
