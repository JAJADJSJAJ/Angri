//! (etapa 20) Muchas palabras ancladas en lo vivido. Un "nombrador" (como el maestro: no es un modelo de
//! lenguaje, ve el mundo y nombra) le dice a Angri, cada tanto y despierta, el nombre de algo que es verdad
//! en ese momento: lo que tiene al lado (fruta, espina, agua…), dónde está (bosque, cueva…), el tiempo
//! (noche, lluvia, invierno), lo que le pasa al cuerpo (frío, hambre…) y lo que hace (come, bebe).
//! Ella no sabe qué es ninguna: cada palabra aprende, con la misma regla que las palabras de Fran
//! (`lenguaje::Nuevas`), cuánto se parece lo que siente y percibe a cuando la oyó.
//!
//! Por ahora **solo mira**: no cambia la vida (no toca el azar ni la mente). Se mide cuántas palabras ancla:
//! una palabra está anclada si lo que ella asocia separa bien los momentos en que es verdad de los que no
//! (AUC ≥ 0,8 sobre momentos tomados de la segunda mitad de la vida). Las que no se anclan muestran qué no
//! puede percibir (por ejemplo, fruta contra baya: para su mente las dos son "comida").
use crate::config::Config;
use crate::lenguaje::Nuevas;
use crate::mundo::*;
use crate::vida::{Angri, Evento};

pub const PALABRAS: [&str; 31] = [
    "fruta", "baya", "nuez", "raiz", "agua", "rio", "espina", "piedra", "cueva", "bosque", "claro", "llano",
    "lobo", "fuego", "techo", "palo", "noche", "dia", "lluvia", "primavera", "verano", "otono", "invierno",
    "frio", "hambre", "sed", "cansada", "dolor", "come", "bebe", "nada",
];
const N: usize = PALABRAS.len() - 1; // "nada" no se usa: queda para que la lista sea fácil de leer
const MUESTRAS: usize = 2000; // momentos por palabra para medir el anclaje, repartidos en la segunda mitad
pub const AUC_ANCLA: f64 = 0.8;

/// qué palabras son verdad ahora (solo en el bosque; en la grilla no hay casi nada que nombrar)
pub fn verdades(a: &Angri, c: &Config) -> [bool; N] {
    let mut v = [false; N];
    let b = match &a.mundo {
        Mundo::B(b) => b,
        Mundo::G(_) => return v,
    };
    let (w, h) = a.mundo.ancho_alto();
    let (x, y) = (a.x, a.y);
    let cerca = |d: i64| {
        let mut o = vec![];
        for dy in -d..=d {
            for dx in -d..=d {
                if dx.abs() + dy.abs() <= d {
                    let (cx, cy) = (x + dx, y + dy);
                    if cx >= 0 && cy >= 0 && cx < w && cy < h {
                        o.push((cx, cy));
                    }
                }
            }
        }
        o
    };
    let al_lado = cerca(1);
    for &((cx, cy), t, _) in &b.comida {
        if (cx - x).abs() + (cy - y).abs() <= 1 && (t as usize) < 4 {
            v[t as usize] = true;
        }
    }
    for &(cx, cy) in &al_lado {
        let g = a.mundo.en(cx, cy);
        let z = b.zona_en(cx, cy);
        if g == AGUA {
            v[4] = true;
        }
        if z == b'r' {
            v[5] = true;
        }
        if g == PELIGRO && z != b'r' {
            v[6] = true;
        }
        if g == ROCA {
            v[7] = true;
        }
    }
    match b.zona_en(x, y) {
        b'q' => v[8] = true,
        b'b' => v[9] = true,
        b'c' => v[10] = true,
        b'l' => v[11] = true,
        _ => {}
    }
    let lobo = |(px, py): (i64, i64)| (px - x).abs() + (py - y).abs() <= 3;
    v[12] = lobo(b.predador) || b.otros.iter().any(|&(p, _, _)| lobo(p));
    v[13] = b.fuegos.iter().any(|&((fx, fy), _)| (fx - x).abs() + (fy - y).abs() <= 2);
    v[14] = b.objetos && b.techo[(y * w + x) as usize] > 0;
    v[15] = a.lleva.is_some();
    let noche = b.noche(c);
    v[16] = noche;
    v[17] = !noche;
    v[18] = b.lluvia != 0;
    v[19 + (b.estacion(c).clamp(0, 3) as usize)] = true;
    let cu = &a.cuerpo.v;
    v[23] = cu[6] < c.equilibrio[6] - 0.15;
    v[24] = cu[0] < 0.4;
    v[25] = cu[5] < 0.5;
    v[26] = cu[1] > 0.6;
    v[27] = cu[4] < 0.8;
    v[28] = a.evento == Evento::Come;
    v[29] = a.evento == Evento::Bebe;
    v
}

pub struct Nombrador {
    pub voc: Nuevas,
    cada: i64,
    muestras: Vec<Vec<(f64, bool)>>,
    pub dichas: [i64; N],
}

impl Nombrador {
    pub fn new(cada: i64) -> Nombrador {
        let voc = Nuevas { nombres: PALABRAS[..N].iter().map(|s| s.to_string()).collect(), assoc: vec![vec![0.0; crate::lenguaje::N_RASGOS]; N] };
        Nombrador { voc, cada: cada.max(1), muestras: vec![vec![]; N], dichas: [0; N] }
    }

    /// un tick ya vivido: si está despierta y toca, le nombra una cosa que es verdad ahora (cuál, sin azar:
    /// va rotando con la edad, así no toca el azar de la vida). En la segunda mitad guarda momentos para medir.
    pub fn paso(&mut self, a: &Angri, c: &Config, ticks: i64) {
        if !a.despierto {
            return;
        }
        let toca = a.edad % self.cada == 0;
        let paso_m = (ticks / 2 / MUESTRAS as i64).max(1);
        let mide = a.edad > ticks / 2 && a.edad % paso_m == 0;
        if !toca && !mide {
            return;
        }
        let v = verdades(a, c);
        let x = Nuevas::sentir(&a.cuerpo.v, a.mente.propia.as_ref().map(|p| p.ahora()), c);
        if mide {
            let k = (a.edad / paso_m) as usize;
            for i in 0..N {
                let s = crate::mente::psum(x.iter().zip(&self.voc.assoc[i]).map(|(u, w)| u * w));
                let m = &mut self.muestras[i];
                if m.len() < MUESTRAS {
                    m.push((s, v[i]));
                } else {
                    m[k % MUESTRAS] = (s, v[i]); // se va pisando: quedan los últimos
                }
            }
        }
        if toca {
            let verdad: Vec<usize> = (0..N).filter(|&i| v[i]).collect();
            if !verdad.is_empty() {
                let i = verdad[((a.edad / self.cada) as usize).wrapping_mul(2654435761) % verdad.len()];
                self.voc.escuchar(Some(i), &x, 1.0, c);
                self.dichas[i] += 1;
            }
        }
    }

    /// AUC de cada palabra (None si no hubo momentos de verdad y de mentira suficientes para medir)
    pub fn auc(&self) -> Vec<Option<f64>> {
        self.muestras.iter().map(|m| {
            let pos: Vec<f64> = m.iter().filter(|s| s.1).map(|s| s.0).collect();
            let neg: Vec<f64> = m.iter().filter(|s| !s.1).map(|s| s.0).collect();
            if pos.len() < 10 || neg.len() < 10 {
                return None;
            }
            let mut gana = 0.0;
            for p in &pos {
                for n in &neg {
                    gana += if p > n { 1.0 } else if p == n { 0.5 } else { 0.0 };
                }
            }
            Some(gana / (pos.len() * neg.len()) as f64)
        }).collect()
    }

    /// (ancladas, medibles)
    pub fn ancladas(&self) -> (usize, usize) {
        let a = self.auc();
        (a.iter().filter(|x| x.map_or(false, |v| v >= AUC_ANCLA)).count(), a.iter().filter(|x| x.is_some()).count())
    }
}

/// `angri palabras SEMILLA TICKS [CLAVE=VALOR...]`: una vida con el nombrador y la tabla de cada palabra
pub fn tabla(semilla: u64, ticks: i64, c: &Config) {
    let mut a = Angri::new(semilla, c);
    let mut n = Nombrador::new(4);
    for _ in 0..ticks {
        a.evento = Evento::Nada;
        a.tick(c);
        n.paso(&a, c, ticks);
    }
    let auc = n.auc();
    println!("{:<10} {:>7} {:>6}  {}", "palabra", "dichas", "AUC", "lo que más asocia");
    for i in 0..N {
        let r: Vec<String> = n.voc.rasgos(i, 3).iter().map(|(k, w)| format!("{} ({:.2})", rasgo(*k), w)).collect();
        println!("{:<10} {:>7} {:>6}  {}", PALABRAS[i], n.dichas[i], auc[i].map_or("-".into(), |v| format!("{v:.2}")), r.join(", "));
    }
    let (an, me) = n.ancladas();
    println!("ancladas (AUC >= {AUC_ANCLA}): {an} de {me} medibles ({N} palabras)");
}

/// nombre de un rasgo de `Nuevas::sentir` (como en el visor)
fn rasgo(k: usize) -> String {
    const NEC: [&str; 7] = ["hambre", "cansancio", "curiosidad", "estrés", "dolor", "sed", "frío/calor"];
    if k < 7 {
        return NEC[k].to_string();
    }
    format!("átomo {}", k - 7)
}
