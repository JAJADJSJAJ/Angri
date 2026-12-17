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
use crate::guardar::Pieza;
use crate::vida::{Angri, Evento};

pub const PALABRAS: [&str; 97] = [
    "fruta", "baya", "nuez", "raiz", "agua", "rio", "espina", "piedra", "cueva", "bosque", "claro", "llano",
    "lobo", "fuego", "techo", "palo", "noche", "dia", "lluvia", "primavera", "verano", "otono", "invierno",
    "frio", "hambre", "sed", "cansada", "dolor", "come", "bebe",
    // (etapa 26) lo que le pasa, cómo está, para dónde va, cómo es lo que lleva, dónde y cuándo
    "despierta", "lastima", "muerde", "enferma", "descubre", "hace", "prende", "quema",
    "llena", "calor", "herida", "descansada", "mal", "bien", "fresca",
    "norte", "sur", "oeste", "este", "quieta",
    "largo", "pesado", "duro", "flota", "arde", "flexible",
    "orilla", "borde", "manana", "tarde",
    // (etapa 38, MAS_PALABRAS) números, tipos de objeto y más cosas que hoy no tienen nombre
    "ninguna", "una", "dos", "muchas",
    "rama", "liana", "hoja", "pasto", "canto", "pila",
    "mojada", "abrigada", "crecida", "mediodia", "medianoche",
    "sola", "vacia", "novedad", "lejos", "cerca",
    // (etapa 41, CLASE) acciones, lugares y animales que solo le enseña la clase
    "camina", "huye", "acerca", "arriba", "abajo", "izquierda", "derecha", "centro", "lobos",
    // (etapa 47, MUNDO_NUEVO) lo nuevo del bosque, de lo que hablan los cuentos
    "raton", "rana", "abeja", "miel",
    // (etapa 48, PALABRAS_CUENTO) cosas del bosque nuevo que solo nombran los cuentos
    "colmena", "picadura", "salta",
    "nada",
];
const N: usize = PALABRAS.len() - 1; // "nada" no se usa: queda para que la lista sea fácil de leer
const MUESTRAS: usize = 2000; // momentos por palabra para medir el anclaje, repartidos en la segunda mitad
pub const AUC_ANCLA: f64 = 0.8;

/// qué palabras son verdad ahora (solo en el bosque; en la grilla no hay casi nada que nombrar)
pub fn verdades(a: &Angri, c: &Config) -> [bool; N] {
    verdades_con(a, c, false)
}

/// (etapa 41) lo que ve el maestro de la clase: también las palabras que el nombrador no dice
pub fn verdades_todas(a: &Angri, c: &Config) -> [bool; N] {
    verdades_con(a, c, true)
}

/// la primera de la clase (las de antes las dice el nombrador)
pub const DE_CLASE: usize = 60;

/// (CLASE_LIBRO) las palabras de la clase que no se dicen: solo se leen
pub fn solo_leida(i: usize, c: &Config) -> bool {
    (c.clase_libro && (DE_CLASE..DE_CUENTO).contains(&i) && i % 2 == 1) || solo_cuento(i, c)
}

/// (etapa 48) la primera de las que solo nombran los cuentos
pub const DE_CUENTO: usize = 93;

/// (PALABRAS_CUENTO) no se dicen ni las escribe el maestro: solo se leen en el texto
pub fn solo_cuento(i: usize, c: &Config) -> bool {
    c.palabras_cuento && i >= DE_CUENTO
}

fn verdades_con(a: &Angri, c: &Config, todas: bool) -> [bool; N] {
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
    let lobo = |(px, py): (i64, i64)| (px - x).abs() + (py - y).abs() <= c.lobo_dist;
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
    // (etapa 26) lo que le pasa
    let ev = [Evento::Despierta, Evento::Lastima, Evento::Muerde, Evento::Enferma, Evento::Descubre, Evento::Hace, Evento::Prende, Evento::Quema];
    for (k, e) in ev.iter().enumerate() {
        v[30 + k] = a.evento == *e;
    }
    // cómo está
    v[38] = cu[0] > 0.8;
    v[39] = cu[6] > c.equilibrio[6] + 0.15;
    v[40] = cu[4] < 0.5;
    v[41] = cu[1] < 0.2;
    v[42] = a.malestar > 0.4;
    v[43] = a.malestar < 0.15;
    v[44] = cu[5] > 0.85;
    // para dónde fue (la última vez que se movió o se quedó)
    v[45 + a.mira.min(4)] = true;
    // cómo es lo que lleva en la mano
    if let Some(o) = &a.lleva {
        v[50] = o.largo >= 2;
        v[51] = o.peso > 0.3;
        v[52] = o.dureza > 0.5;
        v[53] = o.flota;
        v[54] = o.arde;
        v[55] = o.flexible;
    }
    // dónde y cuándo
    v[56] = !v[4] && cerca(3).iter().any(|&(cx, cy)| a.mundo.en(cx, cy) == AGUA);
    v[57] = x < 3 || y < 3 || x >= w - 3 || y >= h - 3;
    let hora = b.tiempo.rem_euclid(c.dia) as f64 / c.dia as f64;
    v[58] = hora < 0.25;
    v[59] = (0.5..0.75).contains(&hora) && !noche;
    if c.mas_palabras || todas {
        // (etapa 38) cuántas comidas hay a 2 o menos: ninguna, una, dos, muchas (3 o más)
        let n = b.comida.iter().filter(|e| (e.0 .0 - x).abs() + (e.0 .1 - y).abs() <= 2).count();
        v[60 + n.min(3)] = true;
        // qué es lo de arriba de la pila de acá (el mundo no sabe nombres: se nombra por cómo es)
        let i = (y * w + x) as usize;
        if b.objetos {
            if let Some(o) = b.pilas[i].last() {
                if !o.flota { v[68] = true; } // canto: piedra suelta
                else if !o.flexible { v[64] = true; } // rama
                else if o.largo >= 2 && o.dureza >= 0.08 { v[65] = true; } // liana
                else if o.dureza >= 0.04 { v[66] = true; } // hoja
                else { v[67] = true; } // pasto
            }
            v[69] = b.pilas[i].len() >= 2;
        }
        let tapada = b.objetos && b.techo[i] > 0;
        v[70] = b.lluvia != 0 && !tapada && b.zona_en(x, y) != b'q';
        v[71] = (tapada || b.zona_en(x, y) == b'q') && (noche || b.lluvia != 0);
        v[72] = b.crecida > 0;
        v[73] = (0.3..0.45).contains(&hora) && !noche;
        v[74] = noche && (hora < 0.05 || hora > 0.95);
        // sola: ni lobo ni comida ni agua a 4 o menos
        let lejos4 = |p: (i64, i64)| (p.0 - x).abs() + (p.1 - y).abs() > 4;
        v[75] = lejos4(b.predador) && b.otros.iter().all(|o| lejos4(o.0)) && b.comida.iter().all(|e| lejos4(e.0))
            && !cerca(4).iter().any(|&(cx, cy)| a.mundo.en(cx, cy) == AGUA);
        v[76] = a.lleva.is_none(); // vacía: no lleva nada en la mano
        v[77] = al_lado.iter().any(|&(cx, cy)| a.mundo.en(cx, cy) == NOVEDAD);
        // comida: lejos (la más cercana a 5..8) o cerca (a 2..4)
        let dmin = b.comida.iter().map(|e| (e.0 .0 - x).abs() + (e.0 .1 - y).abs()).min().unwrap_or(99);
        v[78] = (5..=8).contains(&dmin);
        v[79] = (2..=4).contains(&dmin);
    }
    if todas {
        // (etapa 41) acciones: camina (se movió), huye (se alejó del lobo, a 8 o menos), acerca (se acercó a comida)
        let d1 = |p: (i64, i64), q: (i64, i64)| (p.0 - q.0).abs() + (p.1 - q.1).abs();
        let m = crate::mente::MOVIMIENTOS[a.mira.min(4)];
        let antes = (x - m.0, y - m.1);
        v[80] = a.mira < 4;
        let dl = d1(b.predador, (x, y));
        v[81] = a.mira < 4 && dl <= 8 && dl > d1(b.predador, antes);
        let dc = |q: (i64, i64)| b.comida.iter().map(|e| d1(e.0, q)).min().unwrap_or(99);
        v[82] = a.mira < 4 && dc((x, y)) <= 8 && dc((x, y)) < dc(antes);
        // lugares: en qué parte del mundo está
        v[83] = y < h / 3;
        v[84] = y >= 2 * h / 3;
        v[85] = x < w / 3;
        v[86] = x >= 2 * w / 3;
        v[87] = !v[83] && !v[84] && !v[85] && !v[86];
        // animales: dos lobos o más a 10 o menos
        let n = (dl <= 10) as usize + b.otros.iter().filter(|o| d1(o.0, (x, y)) <= 10).count();
        v[88] = n >= 2;
    }
    if let (true, Some(nu)) = (todas, &b.nuevo) {
        // (etapa 47) ve un ratón / una rana; abejas: una colmena con miel a 2 o menos (o la picaron hace poco);
        // miel: ve una colmena con miel
        let radio = if b.noche(c) { c.vista_noche } else { c.vista_dia };
        let ve = |p: (i64, i64)| (p.0 - x).abs() <= radio && (p.1 - y).abs() <= radio;
        v[89] = nu.bichos.iter().any(|&(p, t)| t == 0 && ve(p));
        v[90] = nu.bichos.iter().any(|&(p, t)| t == 1 && ve(p));
        v[91] = nu.colmenas.iter().any(|&(p, f)| f == 0 && (p.0 - x).abs() + (p.1 - y).abs() <= 2) || b.tiempo - nu.picada < 20;
        v[92] = nu.colmenas.iter().any(|&(p, f)| f == 0 && ve(p));
        if c.palabras_cuento {
            // (etapa 48) colmena: ve una (con miel o sin); picadura: la picaron hace poco; salta: una rana a 2 o
            // menos (se le escapa a los saltos)
            v[93] = nu.colmenas.iter().any(|&(p, _)| ve(p));
            v[94] = b.tiempo - nu.picada < 20;
            v[95] = nu.bichos.iter().any(|&(p, t)| t == 1 && (p.0 - x).abs() + (p.1 - y).abs() <= 2);
        }
    }
    v
}

pub struct Nombrador {
    pub voc: Nuevas,
    cada: i64,
    /// momentos guardados: lo que asocia cada palabra y qué palabras eran verdad (un bit por palabra)
    muestras: Vec<(Vec<f64>, u128)>,
    /// (paso b) por palabra con lugar: veces que se probó, veces que la dirección que más asocia acercaba, y
    /// la suma de lo que daría el azar (fracción de direcciones que acercan)
    pub comp: [(u32, u32, f64); 8],
    /// (paso c) aciertos de la comprensión por dirección (mismos casos que comp)
    pub comp_dir: [u32; 8],
    /// (paso c) por palabra con lugar: pesos sobre lo que percibiría en una dirección (N_MOVER átomos + base)
    pub dir: Vec<Vec<f64>>,
    /// (paso d) la última palabra con lugar que señaló (índice en CON_LUGAR), para que la use
    pub senalada: Option<usize>,
    /// (etapa 22, PIDE_PALABRA) en vez de señalarle lo que el nombrador elige, ella pide la palabra de lo que
    /// le alivió la necesidad más urgente; el nombrador solo contesta si eso está cerca (a 2..8)
    pub pide: bool,
    /// (etapa 22) por necesidad y palabra con lugar: cuánto le bajó esa necesidad estando al lado de eso
    pub valor: Vec<[f64; 8]>,
    previa: [f64; 7],
    media: [f64; 7],
    pub pedidas: [i64; 8],
    pub atendidas: [i64; 8],
    /// (diagnóstico, no se guarda) la última dirección que le llegó y desde dónde; cuántas llegaron y cuántas siguió
    /// (etapa 23, NOMBRA_META) la palabra que tiene en la cabeza (índice en CON_LUGAR) y cuántos ticks le quedan;
    /// se borra al llegar (la cosa al lado) o al vencerse. En el control, pesos al azar en vez de los de la palabra.
    pub modo_meta: bool,
    /// (META_APARTE) la meta entra por su propio casillero (34) y se mantiene la señal de un tick (42)
    pub aparte: bool,
    /// (META_LUGAR) la palabra lleva a un lugar recordado: dónde estuvo al lado de cada cosa (los últimos 8) y
    /// el destino de la palabra que tiene en la cabeza
    pub lugar: bool,
    recuerdos: Vec<Vec<(i64, i64)>>,
    destino: (i64, i64),
    pub meta: Option<(usize, i64)>,
    azar_w: Vec<f64>,
    pub llegadas: i64,
    pub metas: i64,
    pub dada: Option<(usize, i64, i64)>,
    pub dadas: i64,
    pub seguidas: i64,
    /// (etapa 27) lo que dice ella
    pub dice: Dice,
    /// (etapa 32, PROPIO_DIR) dónde estaba la vez anterior que le habló: para sentir para dónde se movió
    pub antes: (i64, i64),
    /// (NOMBRA_CAMBIO, etapa 40) qué palabras eran verdad la vez anterior que le habló (0 si está apagada)
    pub previo: (u64, u64),
    pub dichas: [i64; N],
    /// (etapa 41, CLASE_LIBRO) el libro: cuántas veces cada palabra solo leída estuvo escrita junto a cada otra,
    /// cuántas veces fue verdad cada una, y en cuántas lecciones; y lo que entendió leyendo (como assoc)
    pub libro: Vec<Vec<f64>>,
    pub libro_n: Vec<f64>,
    pub lecciones: f64,
    pub leido: Vec<Vec<f64>>,
    pub clase_dichas: i64,
    /// (etapa 43, CLASE_VIVIDO) en cuántas lecciones fueron verdad juntas cada par de palabras que conoce
    pub juntas: Vec<Vec<f64>>,
    /// (etapa 46, CLASE_NUEVAS) lo que entendió de las palabras nuevas que encontró en el texto (no se guarda:
    /// se vuelve a leer cada día)
    pub nuevas: Vec<Vec<f64>>,
}

/// contra qué se compara cada palabra en la prueba "de a pares": las comidas contra las otras comidas
/// (¿distingue fruta de baya?), lobo contra espina (dos cosas que lastiman) y come contra estar al lado de
/// comida sin comer. 0 = sin contraste.
pub fn rivales(i: usize) -> u128 {
    match i {
        0..=3 => 0b1111 & !(1 << i),
        12 => 1 << 6,
        28 => 0b1111,
        _ => 0,
    }
}

/// (etapa 27) Angri dice: cada vez que le hablan, las dos palabras que más se le notan ahora (lo que asocia cada
/// una, comparado con lo que suele asociarla: media y varianza lentas). Nadie le dice qué decir. Solo habla: no
/// toca la mente ni el azar. Para medir (segunda mitad de la vida): cuántas veces lo que dice es verdad, contra
/// cuántas veces esa palabra es verdad en general.
pub struct Dice {
    media: Vec<f64>,
    var: Vec<f64>,
    /// lo último que dijo (para el visor)
    pub frase: Option<[usize; 3]>,
    /// por palabra: veces que la dijo, veces que era verdad al decirla, veces que era verdad en un toque cualquiera
    pub dichas: Vec<i64>,
    pub ciertas: Vec<i64>,
    pub verdad: Vec<i64>,
    pub toques: i64,
    /// frases de dos: cuántas, en cuántas las dos eran verdad, y lo que se esperaría al azar (suma de p1·p2)
    pub frases: i64,
    pub frases_ok: i64,
    /// (etapa 30) cuántas veces le contestó Fran (no se guarda)
    pub contestadas: i64,
}

/// (etapa 29) un diccionario chico: cada palabra difícil (la vive poco) definida con palabras que ya ancla.
/// Es texto, como el que le escribiría Fran: no le dice qué hacer.
pub const DICCIONARIO: [(&str, &[&str]); 12] = [
    ("lobo", &["dolor", "herida", "bosque"]),
    ("fuego", &["calor", "arde"]),
    ("techo", &["palo", "lluvia"]),
    ("cueva", &["piedra", "frio"]),
    ("lastima", &["espina", "dolor"]),
    ("muerde", &["lobo", "dolor"]),
    ("quema", &["fuego", "dolor"]),
    ("prende", &["fuego", "palo"]),
    ("enferma", &["mal", "dolor"]),
    ("come", &["hambre", "fruta"]),
    ("bebe", &["sed", "agua"]),
    ("descubre", &["bien", "claro"]),
];

pub const DICE_Z: f64 = 1.5; // dice una palabra si se le nota al menos esto por encima de lo normal

impl Dice {
    fn new() -> Dice {
        Dice { media: vec![0.0; N], var: vec![0.01; N], frase: None, dichas: vec![0; N], ciertas: vec![0; N], verdad: vec![0; N], toques: 0, frases: 0, frases_ok: 0, contestadas: 0 }
    }
    /// s: lo que asocia cada palabra ahora; v: qué es verdad (solo para medir, si mide)
    fn decir(&mut self, s: &[f64], v: &[bool; N], mide: bool, tres: bool) {
        let z: Vec<f64> = (0..N).map(|i| (s[i] - self.media[i]) / self.var[i].sqrt().max(1e-3)).collect();
        for i in 0..N {
            let d = s[i] - self.media[i];
            self.media[i] += 0.001 * d;
            self.var[i] += 0.001 * (d * d - self.var[i]);
        }
        let mut orden: Vec<usize> = (0..N).collect();
        orden.sort_by(|&a, &b| z[b].partial_cmp(&z[a]).unwrap_or(std::cmp::Ordering::Equal).then(a.cmp(&b)));
        let (p, q, r) = (orden[0], orden[1], orden[2]);
        let q = if z[q] >= DICE_Z { q } else { usize::MAX };
        // (etapa 32, DICE_TRES) una tercera palabra si también se le nota
        let r = if tres && q != usize::MAX && z[r] >= DICE_Z { r } else { usize::MAX };
        self.frase = if z[p] >= DICE_Z { Some([p, q, r]) } else { None };
        if !mide {
            return;
        }
        self.toques += 1;
        for i in 0..N {
            self.verdad[i] += v[i] as i64;
        }
        if let Some(f) = self.frase {
            let dichas: Vec<usize> = f.iter().copied().filter(|&i| i != usize::MAX).collect();
            for &i in &dichas {
                self.dichas[i] += 1;
                self.ciertas[i] += v[i] as i64;
            }
            if dichas.len() >= 2 {
                // frases de dos o más: en cuántas todas sus palabras eran verdad
                self.frases += 1;
                self.frases_ok += dichas.iter().all(|&i| v[i]) as i64;
            }
        }
    }
}

impl crate::guardar::Pieza for Dice {
    fn guardar(&self, e: &mut crate::guardar::Escritor) {
        ((self.media.clone(), self.var.clone()), ((self.dichas.clone(), self.ciertas.clone()), (self.verdad.clone(), (self.toques, (self.frases, self.frases_ok))))).guardar(e);
    }
    fn cargar(l: &mut crate::guardar::Lector) -> Self {
        let mut d = Dice::new();
        ((d.media, d.var), ((d.dichas, d.ciertas), (d.verdad, (d.toques, (d.frases, d.frases_ok))))) = crate::guardar::Pieza::cargar(l);
        d
    }
}

impl Nombrador {
    /// (etapas 28 y 30) le contestan si cada palabra de lo que dijo era verdad (`es`), y la corrige (regla delta,
    /// solo esas palabras). La usa el nombrador (sabe qué es verdad) y Fran desde el visor (sí / no).
    pub fn corregir(&mut self, frase: Option<[usize; 3]>, es: impl Fn(usize) -> bool, x: &[f64], c: &Config) {
        let Some(f) = frase else { return };
        let n2 = crate::mente::psum(x.iter().map(|u| u * u)).max(1.0);
        for i in f {
            if i == usize::MAX {
                continue;
            }
            let w = &mut self.voc.assoc[i];
            let err = if es(i) { 1.0 } else { 0.0 } - crate::mente::psum(x.iter().zip(w.iter()).map(|(u, w)| u * w));
            for (k, u) in x.iter().enumerate() {
                w[k] += c.aprende_escucha * u * err / n2;
            }
        }
    }

    /// (etapa 32, PROPIO_DIR) para dónde se movió desde la vez anterior que le habló (0..4, 4 = quieta). Entra a
    /// lo que asocian las palabras como "me moví para allá" (casilleros 15..19 de movimiento, libres sin QUEDO_CERCA;
    /// solo acá: la mente no lo ve) y decide si "norte", "sur", "oeste", "este" o "quieta" son verdad.
    fn propio(&self, a: &Angri, x: &mut [f64], v: Option<&mut [bool; N]>) {
        if self.antes.0 == i64::MIN {
            return;
        }
        let (dx, dy) = (a.x - self.antes.0, a.y - self.antes.1);
        let d = if dx == 0 && dy == 0 { 4 } else if dx.abs() >= dy.abs() { if dx > 0 { 3 } else { 2 } } else if dy > 0 { 1 } else { 0 };
        x[7 + crate::propia::N_ESTADO + 15 + d] = 1.0;
        if let Some(v) = v {
            for k in 0..5 {
                v[45 + k] = k == d;
            }
        }
    }

    /// (etapa 32) Fran le dice la palabra i (de las 60): la oye como cuando se la dice el nombrador
    pub fn fran_nombra(a: &mut Angri, i: usize, c: &Config) -> bool {
        if i >= N {
            return false;
        }
        let mut x = Nuevas::sentir(&a.cuerpo.v, a.mente.propia.as_ref().map(|p| p.ahora()), c);
        if c.propio_dir {
            if let Some(n) = a.nombra.as_ref() {
                n.propio(a, &mut x, None);
            }
        }
        match a.nombra.as_mut() {
            Some(n) => {
                n.voc.escuchar(Some(i), &x, 1.0, c);
                true
            }
            None => false,
        }
    }

    /// (etapa 30) Fran le contesta "sí" o "no" a lo que está diciendo ahora
    pub fn fran_contesta(a: &mut Angri, si: bool, c: &Config) -> bool {
        let mut x = Nuevas::sentir(&a.cuerpo.v, a.mente.propia.as_ref().map(|p| p.ahora()), c);
        if c.propio_dir {
            if let Some(n) = a.nombra.as_ref() {
                n.propio(a, &mut x, None);
            }
        }
        match a.nombra.as_mut() {
            Some(n) if n.dice.frase.is_some() => {
                let f = n.dice.frase;
                n.corregir(f, |_| si, &x, c);
                n.dice.contestadas += 1;
                true
            }
            _ => false,
        }
    }

    pub fn new(cada: i64) -> Nombrador {
        let voc = Nuevas { nombres: PALABRAS[..N].iter().map(|s| s.to_string()).collect(), assoc: vec![vec![0.0; crate::lenguaje::N_RASGOS]; N] };
        Nombrador { voc, cada: cada.max(1), muestras: vec![], dichas: [0; N], comp: [(0, 0, 0.0); 8], comp_dir: [0; 8], dir: vec![vec![0.0; crate::propia::N_MOVER + 1]; 8], senalada: None,
            pide: false, valor: vec![[0.0; 8]; 7], previa: [f64::NAN; 7], media: [0.0; 7], pedidas: [0; 8], atendidas: [0; 8], dada: None, dadas: 0, seguidas: 0,
            modo_meta: false, aparte: false, lugar: false, recuerdos: vec![vec![]; 8], destino: (0, 0), meta: None, azar_w: vec![], llegadas: 0, metas: 0, dice: Dice::new(), antes: (i64::MIN, 0), previo: (0, 0),
            libro: vec![], libro_n: vec![], lecciones: 0.0, leido: vec![], clase_dichas: 0, juntas: vec![], nuevas: vec![] }
    }

    /// un tick ya vivido: si está despierta y toca, le nombra una cosa que es verdad ahora (cuál, sin azar:
    /// va rotando con la edad, así no toca el azar de la vida). En la segunda mitad guarda momentos para medir.
    pub fn paso(&mut self, a: &Angri, c: &Config, ticks: i64) {
        if c.clase > 0 && c.clase_libro && a.edad % 1000 == 0 {
            self.leer(c);
        }
        if let Some((k, t)) = self.meta {
            let llego = donde(a, CON_LUGAR[k]).iter().any(|p| (p.0 - a.x).abs() + (p.1 - a.y).abs() <= 1);
            let llego = llego || (self.lugar && (self.destino.0 - a.x).abs() + (self.destino.1 - a.y).abs() <= 1);
            self.llegadas += llego as i64;
            self.meta = if llego || t <= 1 { None } else { Some((k, t - 1)) };
        }
        if let Some((d, x, y)) = self.dada.take() {
            self.dadas += 1;
            if (a.x - x, a.y - y) == crate::mente::MOVIMIENTOS[d] {
                self.seguidas += 1;
            }
        }
        if !a.despierto {
            return;
        }
        let toca = a.edad % self.cada == 0;
        let paso_m = (ticks / 2 / MUESTRAS as i64).max(1);
        let mide = ticks > 0 && a.edad > ticks / 2 && a.edad % paso_m == 0;
        if !toca && !mide {
            return;
        }
        let mut v = verdades(a, c);
        let mut x = Nuevas::sentir(&a.cuerpo.v, a.mente.propia.as_ref().map(|p| p.ahora()), c);
        if c.propio_dir {
            self.propio(a, &mut x, Some(&mut v));
        }
        // (etapa 41) lo que ve el maestro de la clase (para medir y para enseñar); el nombrador sigue con `v`
        let vt = if c.clase > 0 || c.clase_ve {
            let mut t = verdades_todas(a, c);
            t[45..50].copy_from_slice(&v[45..50]);
            t
        } else {
            v
        };
        if mide {
            let s = self.puntajes(&x);
            let mask = (0..N).fold(0u128, |m, i| if vt[i] { m | 1 << i } else { m });
            self.comprender(a);
            let k = (a.edad / paso_m) as usize;
            if self.muestras.len() < MUESTRAS {
                self.muestras.push((s, mask));
            } else {
                self.muestras[k % MUESTRAS] = (s, mask); // se va pisando: quedan los últimos
            }
        }
        if toca {
            if self.lugar {
                // (META_LUGAR) dónde estuvo al lado de cada cosa: ahí oyó su nombre
                for k in 0..8 {
                    if donde(a, CON_LUGAR[k]).iter().any(|p| (p.0 - a.x).abs() + (p.1 - a.y).abs() <= 1) {
                        let r = &mut self.recuerdos[k];
                        r.retain(|&p| p != (a.x, a.y));
                        r.push((a.x, a.y));
                        if r.len() > 8 {
                            r.remove(0);
                        }
                    }
                }
            }
            let mut verdad: Vec<usize> = (0..N).filter(|&i| v[i]).collect();
            if c.nombra_cambio {
                // (NOMBRA_CAMBIO, etapa 40) como a un chico: se nombra lo que se destaca, lo que recién pasó a ser
                // verdad (lo que apareció, lo que empezó); si nada cambió, cualquier cosa verdadera
                let prev = (self.previo.0 as u128) | (self.previo.1 as u128) << 64;
                let nuevas: Vec<usize> = verdad.iter().copied().filter(|&i| prev >> i & 1 == 0).collect();
                let mask = verdad.iter().fold(0u128, |m, &i| m | 1 << i);
                self.previo = (mask as u64, (mask >> 64) as u64);
                if !nuevas.is_empty() { verdad = nuevas; }
            }
            if !verdad.is_empty() {
                let h = ((a.edad / self.cada) as usize).wrapping_mul(2654435761);
                // (etapa 39, OYE_VARIAS) le dice hasta k palabras verdaderas por vez, no una: cada palabra se oye más
                for j in 0..(c.oye_varias.max(1) as usize).min(verdad.len()) {
                    let i = verdad[(h + j) % verdad.len()];
                    self.voc.escuchar(Some(i), &x, 1.0, c);
                    self.dichas[i] += 1;
                }
            }
            if c.diccionario > 0.0 {
                // (etapa 29) lee el diccionario: lo que asocia cada palabra definida se acerca a lo que asocian las de su definición
                let idx = |w: &str| PALABRAS.iter().position(|p| *p == w).unwrap();
                for (w, def) in DICCIONARIO.iter() {
                    let i = idx(w);
                    if c.dicc_previo > 0 && self.dichas[i] >= c.dicc_previo {
                        continue; // (etapa 31, DICC_PREVIO) ya la oyó bastante: manda lo vivido
                    }
                    let n = def.len() as f64;
                    let media: Vec<f64> = (0..self.voc.assoc[i].len())
                        .map(|k| if c.diccionario_y {
                            // (etapa 29b) combinar: solo lo que comparten todas las de la definición
                            def.iter().map(|d| self.voc.assoc[idx(d)][k]).fold(f64::INFINITY, f64::min)
                        } else {
                            crate::mente::psum(def.iter().map(|d| self.voc.assoc[idx(d)][k])) / n
                        }).collect();
                    for (a, m) in self.voc.assoc[i].iter_mut().zip(media) {
                        *a += c.diccionario * (m - *a);
                    }
                }
            }
            // (etapa 41, CLASE) la lección: el maestro ve lo que es verdad y le dice en frase una palabra que el
            // nombrador no dice, junto a una de las que ya sabe (la que toca, sin azar), y escribe el libro
            if c.clase > 0 && a.edad % c.clase == 0 {
                self.leccion(a, &vt, &x, c);
            }
            // (etapa 27) y ella dice lo que más se le nota
            let s = self.puntajes(&x);
            self.dice.decir(&s, &vt, ticks > 0 && a.edad > ticks / 2, c.dice_tres);
            if c.dice_contesta && self.dice.frase.is_some() {
                // (con clase, el maestro también le contesta las de la clase; las solo leídas no)
                let f = self.dice.frase;
                let ve = c.clase > 0;
                self.corregir(f, |i| if ve { vt[i] } else { v[i] }, &x, c);
            }
            self.antes = (a.x, a.y);
            if let Some(s) = a.mente.propia.as_ref().map(|p| p.ahora()) {
                let rot = self.senalar(a, s, c);
                let pedida = if self.pide { self.pedir(a, c) } else { None };
                self.senalada = if self.pide { pedida } else { rot };
                if let (true, Some(k)) = (self.modo_meta, self.senalada) {
                    if self.meta.is_none() {
                        self.meta = Some((k, c.meta_ticks));
                        self.metas += 1;
                        let mut h = (a.edad as u64).wrapping_mul(0x9E3779B97F4A7C15) | 1;
                        if self.lugar {
                            // el destino: el lugar recordado más cercano donde estuvo al lado de eso (en el control, uno al azar)
                            let (x, y) = (a.x, a.y);
                            let r = if c.meta_lejos > 8 {
                                donde_r(a, CON_LUGAR[k], c.meta_lejos) // (META_LEJOS) donde está de verdad, cerca o lejos
                            } else {
                                self.recuerdos[k].clone()
                            };
                            let r = &r;
                            self.destino = if c.nombra_azar || r.is_empty() {
                                let g = h.wrapping_mul(0xBF58476D1CE4E5B9);
                                (x + (g % 31) as i64 - 15, y + ((g >> 20) % 31) as i64 - 15)
                            } else {
                                *r.iter().min_by_key(|p| (p.0 - x).abs() + (p.1 - y).abs()).unwrap()
                            };
                            if !c.nombra_azar && r.is_empty() {
                                self.meta = None; // no recuerda dónde hay: la palabra no la lleva a ningún lado
                                self.metas -= 1;
                            }
                        }
                        self.azar_w = (0..=crate::propia::N_MOVER).map(|_| {
                            h ^= h << 13; h ^= h >> 7; h ^= h << 17;
                            (h >> 11) as f64 / (1u64 << 53) as f64 - 0.5
                        }).collect();
                    }
                    self.senalada = None;
                }
                if self.modo_meta && self.aparte {
                    self.senalada = rot; // (META_APARTE) además, la señal de un tick de lo que el nombrador ve cerca
                }
            }
        }
    }

    /// lo que asocia cada palabra con lo que siente ahora: lo oído y (CLASE_LIBRO) lo leído
    pub fn puntajes(&self, x: &[f64]) -> Vec<f64> {
        (0..N).map(|i| {
            let o = crate::mente::psum(x.iter().zip(&self.voc.assoc[i]).map(|(u, w)| u * w));
            match self.leido.get(i) {
                Some(l) if !l.is_empty() => o + crate::mente::psum(x.iter().zip(l).map(|(u, w)| u * w)),
                _ => o,
            }
        }).collect()
    }

    /// (etapa 41) una lección: frase de dos palabras verdaderas (una de la clase, otra de las que ya dice el
    /// nombrador). Las solo leídas no se dicen: van al libro con las verdaderas que las acompañan.
    fn leccion(&mut self, a: &Angri, vt: &[bool; N], x: &[f64], c: &Config) {
        let h = ((a.edad / c.clase) as usize).wrapping_mul(2654435761);
        let clase: Vec<usize> = (DE_CLASE..N).filter(|&i| vt[i] && !solo_leida(i, c)).collect();
        let sabe: Vec<usize> = (0..DE_CLASE).filter(|&i| vt[i]).collect();
        if !clase.is_empty() {
            let i = clase[h % clase.len()];
            self.dichas[i] += 1;
            self.clase_dichas += 1;
            let j = if sabe.is_empty() { None } else { Some(sabe[(h >> 7) % sabe.len()]) };
            if c.clase_frase {
                let f: Vec<usize> = std::iter::once(i).chain(j).collect();
                self.voc.escuchar_frase(&f, x, c);
            } else {
                self.voc.escuchar(Some(i), x, 1.0, c);
                if let Some(j) = j {
                    self.voc.escuchar(Some(j), x, 1.0, c);
                }
            }
        }
        if c.clase_libro {
            if self.libro.is_empty() {
                self.libro = vec![vec![0.0; N]; N];
                self.libro_n = vec![0.0; N];
                self.leido = vec![vec![]; N];
            }
            self.lecciones += 1.0;
            for w in (0..N).filter(|&w| vt[w]) {
                self.libro_n[w] += 1.0;
            }
            for l in (DE_CLASE..N).filter(|&l| vt[l] && solo_leida(l, c) && !solo_cuento(l, c)) {
                for w in (0..N).filter(|&w| vt[w] && !solo_leida(w, c)) {
                    self.libro[l][w] += 1.0;
                }
            }
            if c.clase_vivido {
                if self.juntas.is_empty() {
                    self.juntas = vec![vec![0.0; N]; N];
                }
                let ws: Vec<usize> = (0..N).filter(|&w| vt[w] && !solo_leida(w, c)).collect();
                for &a in &ws {
                    for &b in &ws {
                        self.juntas[a][b] += 1.0;
                    }
                }
            }
        }
    }

    /// (etapa 41, CLASE_LIBRO) lee el libro: lo que entiende de cada palabra solo leída es lo que asocian las
    /// palabras que conoce, pesadas por cuánto más de lo normal aparecen escritas con ella (PPMI). Es lo mismo
    /// que haría con un texto de verdad: no la vio nunca, la entiende por las que la acompañan.
    fn leer(&mut self, c: &Config) {
        let texto = if c.clase_texto.is_empty() { None } else { Some(texto_leido(&c.clase_texto, c)) };
        let v = texto.map_or(N, |t| t.1.len());
        if self.lecciones < 1.0 && texto.is_none() {
            return;
        }
        if self.leido.is_empty() {
            self.leido = vec![vec![]; N];
        }
        let ppmi = |pares: &Vec<Vec<f64>>, n: &Vec<f64>, tot: f64, l: usize, w: usize| -> f64 {
            if pares.is_empty() || tot < 1.0 || pares[l][w] <= 0.0 || n[w] <= 0.0 { return 0.0; }
            ((pares[l][w] / n[l].max(1.0)) / (n[w] / tot)).ln().max(0.0) // P(w | l) / P(w), por lección u oración
        };
        // (etapa 44, CLASE_SENTIDO) el texto recontado: cada oración pesa según se parezca a lo que vive
        let pesado = match (texto, c.clase_sentido) {
            (Some(_), true) => self.recontar(&c.clase_texto, c),
            _ => None,
        };
        let texto = match &pesado { Some(p) => Some(p), None => texto };
        let vivido = match (texto, c.clase_vivido) {
            (Some(t), true) => self.traducir(t, if pesado.is_none() { Some(lugar_texto(&c.clase_texto, c)) } else { None }, c),
            _ => None,
        };
        self.nuevas = vec![vec![]; v - N];
        for l in (DE_CLASE..v).filter(|&l| l >= N || solo_leida(l, c)) {
            let mut m = vec![0.0; crate::lenguaje::N_RASGOS];
            let mut z = 0.0;
            for w in 0..N {
                let mut g = if c.clase_texto_solo || l >= N || solo_cuento(l, c) { 0.0 } else { ppmi(&self.libro, &self.libro_n, self.lecciones, l, w) };
                if let (Some(t), false) = (texto, c.clase_vivido || solo_leida(w, c)) {
                    g += ppmi(&t.0, &t.1, t.2, l, w);
                }
                if let Some(p) = vivido.as_ref() {
                    g += p[l][w]; // (etapa 43) puede ser negativo: una contraria resta
                }
                if g != 0.0 && (g > 0.0 || vivido.is_some()) {
                    z += g.abs();
                    for (mk, aw) in m.iter_mut().zip(&self.voc.assoc[w]) {
                        *mk += g * aw;
                    }
                }
            }
            if z > 0.0 {
                let m: Vec<f64> = m.into_iter().map(|v| v / z).collect();
                if l < N { self.leido[l] = m } else { self.nuevas[l - N] = m }
            }
        }
    }

    /// (etapa 43, CLASE_VIVIDO) lo vivido corrige al texto. Del texto saca, para cada par de palabras, cuánto van
    /// juntas (PPMI) y cuánto se usan en el mismo lugar (las mismas vecinas: coseno). De su vida, para los pares
    /// que conoce, cuánto son verdad juntas (PMI vivida: negativa si casi nunca). Ajusta cómo se pasa de lo
    /// primero a lo segundo (mínimos cuadrados con lo que vivió, nadie le dice la regla) y con eso predice, para
    /// cada palabra solo leída, qué tan juntas iría con cada una que conoce: el peso con que la lee.
    /// (etapa 44) vuelve a contar el texto pesando cada oración por cuánto sus palabras conocidas son verdad juntas
    /// en lo vivido (PMI vivida media de sus pares; 0 si no tiene dos conocidas o si no se parecen). Una palabra
    /// escrita con otro sentido ("una" artículo, "sola" = solamente) aparece en oraciones de otros temas, que no
    /// se parecen a nada de su vida, y casi no cuentan.
    fn recontar(&self, ruta: &str, c: &Config) -> Option<(Vec<Vec<f64>>, Vec<f64>, f64)> {
        if self.juntas.is_empty() || self.lecciones < 100.0 {
            return None;
        }
        let ln = self.lecciones;
        let conoce = |w: usize| !solo_leida(w, c) && self.libro_n[w] >= 20.0;
        let parecido = |ws: &Vec<usize>| -> f64 {
            let k: Vec<usize> = ws.iter().copied().filter(|&w| conoce(w)).collect();
            let (mut s, mut m) = (0.0, 0.0);
            for (i, &a) in k.iter().enumerate() {
                for &b in &k[i + 1..] {
                    s += ((self.juntas[a][b] + 1.0) * ln / ((self.libro_n[a] + 1.0) * (self.libro_n[b] + 1.0))).ln().clamp(-3.0, 3.0);
                    m += 1.0;
                }
            }
            if m > 0.0 { s / m } else { 0.0 }
        };
        let os = oraciones(ruta);
        let (mut pares, mut n, tot) = texto_leido(ruta, c).clone();
        for l in (DE_CLASE..N).filter(|&l| solo_leida(l, c)) {
            let ocs: Vec<&Vec<usize>> = os.iter().filter(|ws| ws.contains(&l)).collect();
            if ocs.len() < 10 {
                continue;
            }
            // dos sentidos: 2-medias sobre qué palabras conocidas tiene cada oración; arranca partiendo por lo
            // parecidas a su vida (mitad más, mitad menos), sin azar
            let par: Vec<f64> = ocs.iter().map(|ws| parecido(ws)).collect();
            let mut orden: Vec<usize> = (0..ocs.len()).collect();
            orden.sort_by(|&a, &b| par[b].partial_cmp(&par[a]).unwrap().then(a.cmp(&b)));
            let mut grupo = vec![1usize; ocs.len()];
            for &o in &orden[..ocs.len() / 2] {
                grupo[o] = 0;
            }
            for _ in 0..10 {
                let mut cen = [vec![0.0; n.len()], vec![0.0; n.len()]];
                let mut cant = [0.0f64; 2];
                for (o, ws) in ocs.iter().enumerate() {
                    cant[grupo[o]] += 1.0;
                    for &w in ws.iter().filter(|&&w| w != l) {
                        cen[grupo[o]][w] += 1.0;
                    }
                }
                for g in 0..2 {
                    let z = cen[g].iter().map(|v| v * v).sum::<f64>().sqrt().max(1e-9);
                    cen[g].iter_mut().for_each(|v| *v /= z);
                }
                let mut cambio = false;
                for (o, ws) in ocs.iter().enumerate() {
                    let p = |g: usize| ws.iter().filter(|&&w| w != l).map(|&w| cen[g][w]).sum::<f64>();
                    let g = if p(0) >= p(1) { 0 } else { 1 };
                    if g != grupo[o] && cant[grupo[o]] > 1.0 {
                        cant[grupo[o]] -= 1.0;
                        cant[g] += 1.0;
                        grupo[o] = g;
                        cambio = true;
                    }
                }
                if !cambio {
                    break;
                }
            }
            // el sentido que vive: el grupo cuyas oraciones se parecen más a su vida
            let media = |g: usize| {
                let v: Vec<f64> = (0..ocs.len()).filter(|&o| grupo[o] == g).map(|o| par[o]).collect();
                if v.is_empty() { f64::NEG_INFINITY } else { v.iter().sum::<f64>() / v.len() as f64 }
            };
            let elegido = if media(0) >= media(1) { 0 } else { 1 };
            n[l] = 0.0;
            for w in 0..n.len() {
                pares[l][w] = 0.0;
                pares[w][l] = 0.0;
            }
            for (o, ws) in ocs.iter().enumerate().filter(|(o, _)| grupo[*o] == elegido) {
                let _ = o;
                n[l] += 1.0;
                for &w in ws.iter() {
                    pares[l][w] += 1.0;
                    pares[w][l] += 1.0;
                }
            }
        }
        Some((pares, n, tot))
    }

    fn traducir(&self, t: &(Vec<Vec<f64>>, Vec<f64>, f64), hecho: Option<&Vec<Vec<f64>>>, c: &Config) -> Option<Vec<Vec<f64>>> {
        if self.juntas.is_empty() || self.lecciones < 100.0 {
            return None;
        }
        let (_, n, _) = t;
        let v = n.len();
        let calculado;
        let lug = match hecho {
            Some(h) => h,
            None => { calculado = lugares_de(t); &calculado }
        };
        let fila = |a: usize, b: usize| ppmi_texto(t, a, b);
        let lugar = |a: usize, b: usize| lug[a][b];
        let conoce: Vec<usize> = (0..N).filter(|&w| !solo_leida(w, c) && n[w] >= 5.0 && self.libro_n[w] >= 20.0).collect();
        // mínimos cuadrados: vivida ≈ b0 + b1·juntas_texto + b2·mismo_lugar
        let mut xtx = [[0.0f64; 3]; 3];
        let mut xty = [0.0f64; 3];
        let ln = self.lecciones;
        for (i, &a) in conoce.iter().enumerate() {
            for &b in &conoce[i + 1..] {
                let vivida = ((self.juntas[a][b] + 1.0) * ln / ((self.libro_n[a] + 1.0) * (self.libro_n[b] + 1.0))).ln().clamp(-3.0, 3.0);
                let f = [1.0, fila(a, b), lugar(a, b)];
                for p in 0..3 {
                    xty[p] += f[p] * vivida;
                    for q in 0..3 {
                        xtx[p][q] += f[p] * f[q];
                    }
                }
            }
        }
        let b = resolver3(xtx, xty)?;
        if std::env::var("DEPURA").is_ok() { eprintln!("traducir b={b:?}"); }
        let mut pred = vec![vec![0.0; N]; v];
        for l in (DE_CLASE..v).filter(|&l| (l >= N || solo_leida(l, c)) && n[l] >= 5.0) {
            for &w in &conoce {
                pred[l][w] = b[0] + b[1] * fila(l, w) + b[2] * lugar(l, w);
            }
            // lo que importa es cuál va más o menos junta que las demás: se le saca el promedio (sin la constante)
            let m = conoce.iter().map(|&w| pred[l][w]).sum::<f64>() / conoce.len().max(1) as f64;
            for &w in &conoce {
                pred[l][w] -= m;
            }
        }
        Some(pred)
    }

    /// AUC de la palabra i: momentos en que es verdad contra momentos en que no lo es y (si `contra` no es
    /// 0) es verdad alguna de las de `contra`. None si no hay al menos 10 de cada lado.
    fn auc_de(&self, i: usize, contra: u128) -> Option<f64> {
        let pos: Vec<f64> = self.muestras.iter().filter(|m| m.1 >> i & 1 == 1).map(|m| m.0[i]).collect();
        let neg: Vec<f64> = self.muestras.iter()
            .filter(|m| m.1 >> i & 1 == 0 && (contra == 0 || m.1 & contra != 0)).map(|m| m.0[i]).collect();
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
    }

    /// AUC de cada palabra contra cualquier otro momento
    pub fn auc(&self) -> Vec<Option<f64>> {
        (0..N).map(|i| self.auc_de(i, 0)).collect()
    }

    /// AUC de a pares (contra sus rivales); None si no tiene rivales o no alcanza
    pub fn auc_pares(&self) -> Vec<Option<f64>> {
        (0..N).map(|i| if rivales(i) == 0 { None } else { self.auc_de(i, rivales(i)) }).collect()
    }

    /// (ancladas, medibles)
    pub fn ancladas(&self) -> (usize, usize) {
        let a = self.auc();
        (a.iter().filter(|x| x.map_or(false, |v| v >= AUC_ANCLA)).count(), a.iter().filter(|x| x.is_some()).count())
    }
}

/// `angri palabras SEMILLA TICKS [CLAVE=VALOR...]`: una vida con el nombrador y la tabla de cada palabra.
/// Columnas: palabra, dichas, AUC (contra todo), AUC de a pares (contra sus rivales, ver `rivales`).
pub fn tabla(semilla: u64, ticks: i64, c: &Config) {
    let mut a = Angri::new(semilla, c);
    let mut n = Nombrador::new(4);
    n.pide = c.pide_palabra; // (solo mira: para ver qué pediría)
    for _ in 0..ticks {
        a.evento = Evento::Nada;
        a.tick(c);
        n.paso(&a, c, ticks);
    }
    let auc = n.auc();
    let par = n.auc_pares();
    let f = |x: Option<f64>| x.map_or("-".to_string(), |v| format!("{v:.2}"));
    println!("{:<10} {:>7} {:>6} {:>6}  {}", "palabra", "dichas", "AUC", "pares", "lo que más asocia");
    for i in 0..N {
        let r: Vec<String> = n.voc.rasgos(i, 3).iter().map(|(k, w)| format!("{} ({:.2})", rasgo(*k), w)).collect();
        println!("{:<10} {:>7} {:>6} {:>6}  {}", PALABRAS[i], n.dichas[i], f(auc[i]), f(par[i]), r.join(", "));
    }
    if n.pide {
        println!("valor (fila: necesidad urgente; columna: palabra) y pedidas:");
        for m in 0..7 {
            println!("nec {m}: {}", n.valor[m].iter().map(|v| format!("{v:+.5}")).collect::<Vec<_>>().join(" "));
        }
        println!("pedidas: {:?}", n.pedidas);
    }
    let d = &n.dice;
    println!("dice: palabra, veces que la dijo, % verdad al decirla, % verdad en general");
    for i in 0..N {
        if d.dichas[i] > 0 {
            println!("dice {:<10} {:>6} {:.3} {:.3}", PALABRAS[i], d.dichas[i], d.ciertas[i] as f64 / d.dichas[i] as f64, d.verdad[i] as f64 / d.toques.max(1) as f64);
        }
    }
    let (dn, dc): (i64, i64) = (d.dichas.iter().sum(), d.ciertas.iter().sum());
    let esp: f64 = (0..N).map(|i| d.dichas[i] as f64 * d.verdad[i] as f64 / d.toques.max(1) as f64).sum();
    println!("dice total {} acierta {:.3} azar {:.3} frases {} ambas {:.3} toques {}", dn, dc as f64 / dn.max(1) as f64, esp / dn.max(1) as f64, d.frases, d.frases_ok as f64 / d.frases.max(1) as f64, d.toques);
    mostrar_nuevas(&mut n, c);
    let (an, me) = n.ancladas();
    println!("ancladas (AUC >= {AUC_ANCLA}): {an} de {me} medibles ({N} palabras)");
    for (k, &i) in CON_LUGAR.iter().enumerate() {
        let (n_, ok, az) = n.comp[k];
        if n_ > 0 {
            println!("entiende {:<8} {:>5} {:.3} {:.3} {:.3}", PALABRAS[i], n_, ok as f64 / n_ as f64, az / n_ as f64, n.comp_dir[k] as f64 / n_ as f64);
        }
    }
}


/// nombre de un rasgo de `Nuevas::sentir` (como en el visor)
fn rasgo(k: usize) -> String {
    const NEC: [&str; 7] = ["hambre", "cansancio", "curiosidad", "estrés", "dolor", "sed", "frío/calor"];
    if k < 7 {
        return NEC[k].to_string();
    }
    format!("átomo {}", k - 7)
}

/// (paso b) palabras que nombran algo que está en un lugar: para la prueba de comprensión
pub const CON_LUGAR: [usize; 8] = [0, 1, 2, 3, 4, 6, 7, 12];

/// dónde está lo que nombra la palabra i, cerca (Manhattan ≤ 8): las posiciones, para ver si una dirección acerca
fn donde(a: &Angri, i: usize) -> Vec<(i64, i64)> {
    donde_r(a, i, 8)
}

/// (etapa 24) como `donde`, hasta r casillas
fn donde_r(a: &Angri, i: usize, r: i64) -> Vec<(i64, i64)> {
    let b = match &a.mundo {
        Mundo::B(b) => b,
        Mundo::G(_) => return vec![],
    };
    let (x, y) = (a.x, a.y);
    let cerca = |p: &(i64, i64)| (p.0 - x).abs() + (p.1 - y).abs() <= r;
    match i {
        0..=3 => b.comida.iter().filter(|c| c.1 as usize == i).map(|c| c.0).filter(cerca).collect(),
        12 => std::iter::once(b.predador).chain(b.otros.iter().map(|o| o.0)).filter(cerca).collect(),
        _ => {
            let (w, h) = a.mundo.ancho_alto();
            let mut o = vec![];
            for cy in (y - r).max(0)..=(y + r).min(h - 1) {
                for cx in (x - r).max(0)..=(x + r).min(w - 1) {
                    let g = a.mundo.en(cx, cy);
                    let es = match i {
                        4 => g == AGUA,
                        6 => g == PELIGRO && b.zona_en(cx, cy) != b'r',
                        7 => g == ROCA,
                        _ => false,
                    };
                    if es && cerca(&(cx, cy)) {
                        o.push((cx, cy));
                    }
                }
            }
            o
        }
    }
}

impl Nombrador {
    /// lo que percibiría yendo en la dirección d, como rasgos de `dir` (los átomos de movimiento, más la base)
    fn rasgos_dir(s: &crate::propia::Sentir, d: usize) -> Vec<usize> {
        let mut f: Vec<usize> = s.mover[d].iter().map(|&j| j as usize - crate::propia::N_ESTADO)
            .filter(|&k| k < crate::propia::N_MOVER && k != 42 && k != 34).collect();
        f.push(crate::propia::N_MOVER);
        f
    }

    /// cuánto se parece la dirección d a "por ahí está lo que nombra la palabra k" (k: índice en CON_LUGAR)
    pub fn hacia(&self, k: usize, s: &crate::propia::Sentir, d: usize) -> f64 {
        crate::mente::psum(Self::rasgos_dir(s, d).iter().map(|&j| self.dir[k][j]))
    }

    /// la dirección (0..4) a la que la lleva la palabra k, según lo que aprendió señalando
    pub fn direccion(&self, k: usize, s: &crate::propia::Sentir) -> usize {
        (0..4).fold(0, |m, d| if self.hacia(k, s, d) > self.hacia(k, s, m) { d } else { m })
    }

    /// para cada palabra con lugar: dónde está lo que nombra, si está a 2..8, y qué direcciones acercan
    fn lugares(a: &Angri) -> Vec<(usize, [bool; 4])> {
        let mut o = vec![];
        for (k, &i) in CON_LUGAR.iter().enumerate() {
            let t = donde(a, i);
            let dist = |x: i64, y: i64| t.iter().map(|p| (p.0 - x).abs() + (p.1 - y).abs()).min().unwrap_or(i64::MAX);
            let d0 = dist(a.x, a.y);
            if t.is_empty() || d0 < 2 {
                continue;
            }
            let mut acerca = [false; 4];
            for d in 0..4 {
                let (dx, dy) = crate::mente::MOVIMIENTOS[d];
                acerca[d] = dist(a.x + dx, a.y + dy) < d0;
            }
            o.push((k, acerca));
        }
        o
    }

    /// (paso c) señalar: "fruta, por allá". De lo que está cerca (a 2..8), el nombrador elige uno (rotando,
    /// sin azar) y por cada dirección le enseña si acerca o no (regla delta sobre lo que percibiría yendo ahí).
    /// Devuelve la palabra señalada (índice en CON_LUGAR).
    fn senalar(&mut self, a: &Angri, s: &crate::propia::Sentir, c: &Config) -> Option<usize> {
        let l = Self::lugares(a);
        if l.is_empty() {
            return None;
        }
        let (k, acerca) = l[((a.edad / self.cada) as usize).wrapping_mul(2246822519) % l.len()];
        for d in 0..4 {
            let f = Self::rasgos_dir(s, d);
            let y = if acerca[d] { 1.0 } else { 0.0 };
            let err = y - crate::mente::psum(f.iter().map(|&j| self.dir[k][j]));
            let paso = c.aprende_escucha * err / f.len() as f64;
            for &j in &f {
                self.dir[k][j] += paso;
            }
        }
        Some(k)
    }

    /// (paso b y c) ¿entiende? Para cada palabra con lugar, si lo que nombra está cerca pero no al lado: hacia
    /// qué dirección la lleva la palabra y si esa dirección la acerca. Dos maneras: con lo que asocia la palabra
    /// (todas las direcciones juntas, paso b) y con lo que aprendió señalando (cada dirección aparte, paso c).
    fn comprender(&mut self, a: &Angri) {
        let s = match a.mente.propia.as_ref() {
            Some(p) => p.ahora(),
            None => return,
        };
        for (k, acerca) in Self::lugares(a) {
            let w = &self.voc.assoc[CON_LUGAR[k]];
            let puntaje = |d: usize| crate::mente::psum(s.mover[d].iter().map(|&j| w[7 + j as usize]));
            let union = (0..4).fold(0, |m, d| if puntaje(d) > puntaje(m) { d } else { m });
            let por_dir = self.direccion(k, s);
            let azar = acerca.iter().filter(|&&v| v).count() as f64 / 4.0;
            let e = &mut self.comp[k];
            e.0 += 1;
            e.1 += acerca[union] as u32;
            e.2 += azar;
            self.comp_dir[k] += acerca[por_dir] as u32;
        }
    }
}

impl Nombrador {
    /// (paso d) la usa: si le acaban de señalar algo, hacia dónde la lleva esa palabra según lo que entiende
    /// (0..4), y se olvida (dura un tick). 4 = nada.
    pub fn usar(&mut self, s: &crate::propia::Sentir) -> usize {
        if self.modo_meta && !self.aparte {
            return 4; // (etapa 23) con la palabra en la cabeza no hay dirección de un tick
        }
        match self.senalada.take() {
            Some(k) => self.direccion(k, s),
            None => 4,
        }
    }
}

// para guardar y retomar la vida con NOMBRA: lo que cambia la vida (pesos, cada, la señalada). Las muestras
// y la comprensión son solo para medir y no se guardan.
impl crate::guardar::Pieza for Nombrador {
    fn guardar(&self, e: &mut crate::guardar::Escritor) {
        self.cada.guardar(e);
        self.voc.assoc.guardar(e);
        self.dir.guardar(e);
        self.dichas.guardar(e);
        self.senalada.guardar(e);
        if self.modo_meta {
            e.campo("meta");
            ((self.meta, self.aparte), (self.azar_w.clone(), (self.llegadas, self.metas))).guardar(e);
            if self.lugar {
                e.campo("lugar");
                (self.recuerdos.clone(), self.destino).guardar(e);
            }
        }
        e.campo("dice");
        self.antes.guardar(e);
        self.dice.guardar(e);
        if self.previo != (0, 0) {
            e.campo("cambio");
            self.previo.guardar(e);
        }
        if !self.libro.is_empty() || self.clase_dichas > 0 {
            e.campo("clase");
            ((self.libro.clone(), self.libro_n.clone()), ((self.lecciones, self.clase_dichas), self.leido.clone())).guardar(e);
        }
        if !self.juntas.is_empty() {
            e.campo("juntas");
            self.juntas.guardar(e);
        }
        if self.pide {
            e.campo("pide");
            (((self.valor.clone(), self.previa), self.media), (self.pedidas, self.atendidas)).guardar(e);
        }
    }
    fn cargar(l: &mut crate::guardar::Lector) -> Self {
        let cada = i64::cargar(l);
        let mut n = Nombrador::new(cada);
        n.voc.assoc = crate::guardar::Pieza::cargar(l);
        n.dir = crate::guardar::Pieza::cargar(l);
        // (etapa 41) una mente guardada con menos palabras (antes eran 80): las que faltan arrancan en cero
        let viejas = n.voc.assoc.len().min(N);
        for i in 0..viejas {
            n.dichas[i] = crate::guardar::Pieza::cargar(l);
        }
        n.voc.assoc.resize(N, vec![0.0; crate::lenguaje::N_RASGOS]);
        n.senalada = crate::guardar::Pieza::cargar(l);
        if l.campo_opcional("meta") {
            n.modo_meta = true;
            ((n.meta, n.aparte), (n.azar_w, (n.llegadas, n.metas))) = crate::guardar::Pieza::cargar(l);
            if l.campo_opcional("lugar") {
                n.lugar = true;
                (n.recuerdos, n.destino) = crate::guardar::Pieza::cargar(l);
            }
        }
        if l.campo_opcional("dice") {
            n.antes = crate::guardar::Pieza::cargar(l);
            n.dice = crate::guardar::Pieza::cargar(l);
            let d = &mut n.dice;
            d.media.resize(N, 0.0);
            d.var.resize(N, 0.01);
            d.dichas.resize(N, 0);
            d.ciertas.resize(N, 0);
            d.verdad.resize(N, 0);
        }
        if l.campo_opcional("cambio") {
            n.previo = crate::guardar::Pieza::cargar(l);
        }
        if l.campo_opcional("clase") {
            ((n.libro, n.libro_n), ((n.lecciones, n.clase_dichas), n.leido)) = crate::guardar::Pieza::cargar(l);
        }
        if l.campo_opcional("juntas") {
            n.juntas = crate::guardar::Pieza::cargar(l);
        }
        if l.campo_opcional("pide") {
            n.pide = true;
            (((n.valor, n.previa), n.media), (n.pedidas, n.atendidas)) = crate::guardar::Pieza::cargar(l);
        }
        n
    }
}

impl Nombrador {
    /// (etapa 22) lo que aprende sola: estando al lado de cada cosa con lugar, cuánto le baja cada necesidad
    /// (de un toque al siguiente). Y pide: la palabra de lo que más le alivió la necesidad más urgente. El
    /// nombrador contesta (queda "señalada", sin decir para dónde) solo si eso está a 2..8 casillas.
    fn pedir(&mut self, a: &Angri, c: &Config) -> Option<usize> {
        let n = a.cuerpo.n.min(7);
        let mut ahora = [f64::NAN; 7];
        for k in 0..n {
            ahora[k] = c.peso[k] * (a.cuerpo.v[k] - c.equilibrio[k]).abs();
        }
        let al_lado: Vec<usize> = (0..8).filter(|&k| {
            let (x, y) = (a.x, a.y);
            donde(a, CON_LUGAR[k]).iter().any(|p| (p.0 - x).abs() + (p.1 - y).abs() <= 1)
        }).collect();
        // alivio por encima de lo que le baja normalmente (media de todos los momentos): si no, cualquier cosa que
        // esté cerca mientras se recupera parece aliviar
        for m in 0..n {
            if self.previa[m].is_finite() {
                let alivio = self.previa[m] - ahora[m];
                self.media[m] += 0.001 * (alivio - self.media[m]);
                for k in &al_lado {
                    self.valor[m][*k] += 0.01 * (alivio - self.media[m] - self.valor[m][*k]);
                }
            }
        }
        self.previa = ahora;
        let urgente = a.cuerpo.necesidad_urgente(c);
        // lo que alivia la necesidad urgente, más lo que le hace al resto del cuerpo (lo que alivia una cosa
        // y lastima otra no conviene: sin esto pedía "lobo" cuando estaba cansada)
        let u = urgente.min(6);
        let v: Vec<f64> = (0..8).map(|k| self.valor[u][k] + (0..n).map(|m| self.valor[m][k]).sum::<f64>()).collect();
        let k = (0..8).fold(0, |m, k| if v[k] > v[m] { k } else { m });
        if v[k] <= 0.0 {
            return None; // nada le alivió eso todavía: no pide
        }
        self.pedidas[k] += 1;
        let cerca = Self::lugares(a).iter().any(|&(j, _)| j == k);
        if cerca {
            self.atendidas[k] += 1;
            Some(k)
        } else if c.meta_lejos > 8 && !donde_r(a, CON_LUGAR[k], c.meta_lejos).is_empty() {
            // (META_LEJOS) no está cerca, pero el nombrador sabe dónde hay: "agua, lejos, por allá"
            self.atendidas[k] += 1;
            Some(k)
        } else {
            None
        }
    }
}

/// (etapa 25, AVISA_LOBO) "lobo, por allá": si el lobo más cercano está a más de lo que huele (OLOR_PREDADOR)
/// y hasta r casillas, para qué lado está (0..4). No le dice qué hacer: lo que haga lo aprende sola.
pub fn aviso_lobo(a: &Angri, c: &Config) -> Option<usize> {
    let b = match &a.mundo {
        Mundo::B(b) => b,
        Mundo::G(_) => return None,
    };
    if c.avisa_lobo <= 0 || !a.despierto {
        return None;
    }
    let p = std::iter::once(b.predador).chain(b.otros.iter().map(|o| o.0))
        .min_by_key(|p| (p.0 - a.x).abs() + (p.1 - a.y).abs())?;
    let (dx, dy) = (p.0 - a.x, p.1 - a.y);
    let dist = dx.abs() + dy.abs();
    if dist <= c.olor_predador || dist > c.avisa_lobo {
        return None;
    }
    Some(if dx.abs() >= dy.abs() { if dx > 0 { 3 } else { 2 } } else if dy > 0 { 1 } else { 0 })
}

/// (AVISA_LOBO) suma el aviso del lobo (casillero 33, libre sin MAYOR) a la palabra que tiene en la cabeza
pub fn con_lobo(meta: Option<Vec<f64>>, lobo: Option<usize>) -> Option<Vec<f64>> {
    match (meta, lobo) {
        (m, None) => m,
        (None, Some(d)) => Some(vec![d as f64, 33.0]),
        (Some(mut m), Some(d)) if m.len() == 2 => { m.extend([d as f64, 33.0]); Some(m) }
        (m, Some(_)) => m, // con la palabra en forma de pesos (sin META_LUGAR) no va
    }
}

impl Nombrador {
    /// (etapa 23) los pesos de la palabra que tiene en la cabeza (o al azar, en el control)
    pub fn meta_pesos(&self, azar: bool, pos: (i64, i64)) -> Option<Vec<f64>> {
        if self.lugar {
            // (META_LUGAR) para dónde queda el destino desde acá: [dirección, casillero]
            return self.meta.map(|_| {
                let (dx, dy) = (self.destino.0 - pos.0, self.destino.1 - pos.1);
                let d = if dx.abs() >= dy.abs() { if dx > 0 { 3 } else { 2 } } else if dy > 0 { 1 } else { 0 };
                vec![d as f64, if self.aparte { 34.0 } else { 42.0 }]
            });
        }
        self.meta.map(|(k, _)| {
            let mut w = if azar { self.azar_w.clone() } else { self.dir[k].clone() };
            w.push(if self.aparte { 34.0 } else { 42.0 }); // por qué casillero entra
            w
        })
    }
}

/// `angri examen MENTE.txt TICKS [--config ARCHIVO] [CLAVE=VALOR...]`: carga una mente guardada, la deja vivir
/// TICKS ticks sola (sin Fran) y mide, con lo que cada palabra tenía asociado AL EMPEZAR (congelado: lo que
/// aprende durante el examen no cuenta), qué tan bien separa los momentos en que es verdad (AUC, como el
/// nombrador). Sirve para comparar la misma mente antes y después de una clase.
/// (etapa 46) qué entendió de las palabras nuevas del texto: a cuáles de su lista se parece lo que leyó
fn mostrar_nuevas(nb: &mut Nombrador, c: &Config) {
    if c.clase_nuevas > 0 && !c.clase_texto.is_empty() {
        nb.leer(c);
        let cos = |x: &[f64], y: &[f64]| {
            let (p, nx, ny) = x.iter().zip(y).fold((0.0, 0.0, 0.0), |(p, nx, ny), (u, w)| (p + u * w, nx + u * u, ny + w * w));
            if nx > 0.0 && ny > 0.0 { p / (nx * ny).sqrt() } else { 0.0 }
        };
        for (k, palabra) in nuevas(&c.clase_texto).iter().enumerate() {
            let Some(l) = nb.nuevas.get(k).filter(|l| !l.is_empty()) else { continue };
            let mut cerca: Vec<(f64, usize)> = (0..N).filter(|&w| !solo_leida(w, c)).map(|w| (cos(l, &nb.voc.assoc[w]), w)).collect();
            cerca.sort_by(|x, y| y.0.partial_cmp(&x.0).unwrap());
            let t: Vec<String> = cerca.iter().take(4).map(|(v, w)| format!("{} {v:.2}", PALABRAS[*w])).collect();
            println!("nueva {palabra:<12} ~ {}", t.join(", "));
        }
    }
}

pub fn examen(args: &[String]) {
    let (mut ajustes, mut archivo, mut sueltos) = (vec![], None, vec![]);
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--config" || args[i] == "--voc" { if args[i] == "--config" { archivo = args.get(i + 1).cloned(); } i += 1; }
        else if args[i].contains('=') { ajustes.push(args[i].clone()); }
        else { sueltos.push(args[i].clone()); }
        i += 1;
    }
    let (_, c) = crate::config::armar(archivo.as_deref(), &ajustes);
    let ruta = sueltos.first().expect("MENTE.txt");
    let ticks: i64 = sueltos.get(1).map_or(100_000, |t| t.parse().expect("ticks"));
    let mut a = crate::vivir::cargar(std::path::Path::new(ruta)).expect("no carga la mente");
    // con --voc OTRA.txt, las palabras (lo que asocia cada una) salen de otra mente: así dos mentes se examinan
    // en los mismos momentos de la misma vida
    let voc = args.iter().position(|x| x == "--voc").and_then(|i| args.get(i + 1));
    let assoc = match voc {
        Some(r) => crate::vivir::cargar(std::path::Path::new(r)).expect("no carga --voc").nombra.expect("sin nombrador").voc.assoc,
        None => a.nombra.as_ref().expect("sin nombrador").voc.assoc.clone(),
    };
    mostrar_nuevas(a.nombra.as_mut().expect("sin nombrador"), &c);
    let mut m: Vec<(Vec<f64>, u128)> = vec![];
    for t in 0..ticks {
        a.evento = Evento::Nada;
        a.tick(&c);
        if a.despierto && t % 25 == 0 {
            let mut v = verdades(&a, &c);
            let mut x = Nuevas::sentir(&a.cuerpo.v, a.mente.propia.as_ref().map(|p| p.ahora()), &c);
            if c.propio_dir {
                if let Some(n) = a.nombra.as_ref() { n.propio(&a, &mut x, Some(&mut v)); }
            }
            let s: Vec<f64> = (0..N).map(|i| crate::mente::psum(x.iter().zip(&assoc[i]).map(|(u, w)| u * w))).collect();
            m.push((s, (0..N).fold(0u128, |k, i| if v[i] { k | 1 << i } else { k })));
        }
    }
    let mut n = Nombrador::new(4);
    n.muestras = m;
    let auc = n.auc();
    for i in 0..N {
        let veces = n.muestras.iter().filter(|x| x.1 >> i & 1 == 1).count();
        println!("{:<10} {:>6} {}", PALABRAS[i], veces, auc[i].map_or("-".into(), |v| format!("{v:.3}")));
    }
    let (an, me) = n.ancladas();
    println!("ancladas {an} de {me} medibles ({} momentos)", n.muestras.len());
}

/// 3 ecuaciones con 3 incógnitas (Gauss con pivote); None si no tiene solución
fn resolver3(mut a: [[f64; 3]; 3], mut y: [f64; 3]) -> Option<[f64; 3]> {
    for k in 0..3 {
        let p = (k..3).max_by(|&i, &j| a[i][k].abs().partial_cmp(&a[j][k].abs()).unwrap())?;
        if a[p][k].abs() < 1e-12 { return None; }
        a.swap(k, p);
        y.swap(k, p);
        for i in k + 1..3 {
            let f = a[i][k] / a[k][k];
            for j in k..3 { a[i][j] -= f * a[k][j]; }
            y[i] -= f * y[k];
        }
    }
    let mut x = [0.0; 3];
    for k in (0..3).rev() {
        x[k] = (y[k] - (k + 1..3).map(|j| a[k][j] * x[j]).sum::<f64>()) / a[k][k];
    }
    Some(x)
}

/// (etapa 42, CLASE_TEXTO) una palabra del texto llevada a las de Angri: minúsculas, sin tildes, y si no está tal
/// cual, sin la "s" del plural o en femenino ("frutas" -> fruta, "mojado" -> mojada)
fn a_palabra(t: &str) -> Option<usize> {
    let esta = |w: &str| PALABRAS[..N].iter().position(|p| *p == w);
    if let Some(i) = esta(t) { return Some(i); }
    let sin_s = t.strip_suffix('s').unwrap_or(t);
    if let Some(i) = esta(sin_s) { return Some(i); }
    if let Some(i) = t.strip_suffix("es").and_then(esta) { return Some(i); } // (etapa 47) ratones -> raton
    if let Some(r) = sin_s.strip_suffix('o') { return esta(&format!("{r}a")); }
    None
}

/// (etapa 42/44) el texto en oraciones, cada una con las palabras suyas que tiene (sin repetir)
pub fn oraciones(ruta: &str) -> &'static Vec<Vec<usize>> {
    &oraciones_y_nuevas(ruta, 0).0
}

/// (etapa 46, CLASE_NUEVAS) las palabras nuevas que encontró en el texto, en el orden de su número (N, N+1...)
pub fn nuevas(ruta: &str) -> &'static Vec<String> {
    &oraciones_y_nuevas(ruta, 0).1
}

/// el texto en oraciones y (CLASE_NUEVAS = k) las k palabras nuevas que más aparecen sin ser de las más comunes:
/// las que están en muchísimas oraciones ("que", "como", "para") no dicen de qué se habla, así que no las toma.
/// Nadie le dice cuáles son: solo cuenta en cuántas oraciones está cada una. La primera llamada fija k.
fn oraciones_y_nuevas(ruta: &str, k: usize) -> &'static (Vec<Vec<usize>>, Vec<String>) {
    static O: std::sync::OnceLock<(Vec<Vec<usize>>, Vec<String>)> = std::sync::OnceLock::new();
    O.get_or_init(|| {
        // si no está el texto (otra carpeta), avisa y no lee: la vida sigue igual
        let crudo = std::fs::read_to_string(ruta).unwrap_or_else(|e| { eprintln!("AVISO: CLASE_TEXTO {ruta}: {e} (no lee)"); String::new() });
        let limpio: String = crudo.to_lowercase().chars().map(|ch| match ch {
            'á' | 'à' | 'ä' => 'a', 'é' | 'è' | 'ë' => 'e', 'í' | 'ì' | 'ï' => 'i', 'ó' | 'ò' | 'ö' => 'o',
            'ú' | 'ù' | 'ü' => 'u', 'ñ' => 'n', '.' | '!' | '?' | ';' | '\n' => '.', c if c.is_alphabetic() => c, _ => ' ',
        }).collect();
        let partes: Vec<&str> = limpio.split('.').collect();
        let mut nuevas: Vec<String> = vec![];
        if k > 0 {
            let mut df: std::collections::BTreeMap<&str, usize> = Default::default();
            let mut total = 0usize;
            for o in &partes {
                let mut ts: Vec<&str> = o.split_whitespace().filter(|t| t.chars().count() >= 4 && a_palabra(t).is_none()).collect();
                if ts.is_empty() && o.trim().is_empty() { continue; }
                total += 1;
                ts.sort();
                ts.dedup();
                for t in ts { *df.entry(t).or_default() += 1; }
            }
            let tope = (total as f64 * 0.01).max(30.0) as usize;
            let mut c: Vec<(&str, usize)> = df.into_iter().filter(|&(_, d)| d >= 15 && d <= tope).collect();
            c.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
            nuevas = c.into_iter().take(k).map(|(t, _)| t.to_string()).collect();
        }
        let os = partes.iter().map(|o| {
            let mut ws: Vec<usize> = o.split_whitespace().filter_map(|t| a_palabra(t).or_else(|| nuevas.iter().position(|x| x == t).map(|i| N + i))).collect();
            ws.sort();
            ws.dedup();
            ws
        }).filter(|ws| !ws.is_empty()).collect();
        (os, nuevas)
    })
}

/// PPMI de un par en el texto (0 en la diagonal)
fn ppmi_texto(t: &(Vec<Vec<f64>>, Vec<f64>, f64), a: usize, b: usize) -> f64 {
    let (pares, n, tot) = t;
    if a == b || pares[a][b] <= 0.0 || n[a] <= 0.0 || n[b] <= 0.0 { 0.0 } else { (pares[a][b] * tot / (n[a] * n[b])).ln().max(0.0) }
}

/// (etapa 43) "se usan en el mismo lugar": coseno entre las filas de PPMI de cada palabra (todas las del texto,
/// también las nuevas) con cada una de su lista
fn lugares_de(t: &(Vec<Vec<f64>>, Vec<f64>, f64)) -> Vec<Vec<f64>> {
    let v = t.1.len();
    let fila: Vec<Vec<f64>> = (0..v).map(|a| (0..v).map(|b| ppmi_texto(t, a, b)).collect()).collect();
    (0..v).map(|a| (0..N).map(|b| {
        let (mut ab, mut aa, mut bb) = (0.0, 0.0, 0.0);
        for k in (0..v).filter(|&k| k != a && k != b) {
            ab += fila[a][k] * fila[b][k];
            aa += fila[a][k] * fila[a][k];
            bb += fila[b][k] * fila[b][k];
        }
        if aa > 0.0 && bb > 0.0 { ab / (aa * bb).sqrt() } else { 0.0 }
    }).collect()).collect()
}

/// lo mismo, del texto tal cual, calculado una sola vez
fn lugar_texto(ruta: &str, c: &Config) -> &'static Vec<Vec<f64>> {
    static L: std::sync::OnceLock<Vec<Vec<f64>>> = std::sync::OnceLock::new();
    L.get_or_init(|| lugares_de(texto_leido(ruta, c)))
}

/// (etapa 42) lee el texto una vez: por oración, qué palabras aparecen juntas.
/// Devuelve (pares, oraciones con cada palabra, oraciones con alguna palabra)
pub fn texto_leido(ruta: &str, c: &Config) -> &'static (Vec<Vec<f64>>, Vec<f64>, f64) {
    static T: std::sync::OnceLock<(Vec<Vec<f64>>, Vec<f64>, f64)> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        let v = N + oraciones_y_nuevas(ruta, c.clase_nuevas).1.len();
        let (mut pares, mut n, mut tot) = (vec![vec![0.0; v]; v], vec![0.0; v], 0.0);
        for ws in oraciones(ruta) {
            tot += 1.0;
            for &w in ws { n[w] += 1.0; }
            for &l in ws {
                for &w in ws { pares[l][w] += 1.0; }
            }
        }
        (pares, n, tot)
    })
}
