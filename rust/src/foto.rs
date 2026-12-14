//! La foto para el visor (como angri/foto.py) y el panel de la terminal (como
//! angri/panel.py). La foto es el mismo JSON que escribe Python, byte a byte,
//! así `visor.py` puede mirar una vida de Rust sin saber de qué lenguaje viene.
use crate::config::Config;
use crate::guardar::escribir_archivo;
use crate::mundo::*;
use crate::vida::{Angri, Evento};

pub const NOMBRES: [&str; 7] = ["energia", "cansancio", "curiosidad", "estres", "integridad", "agua", "calor"];
const CELDAS: [&str; 7] = ["·", "*", "~", "?", "X", "#", "≈"];
const ESTACIONES: [&str; 4] = ["primavera", "verano", "otoño", "invierno"];
const TIPOS: [&str; 4] = ["fruta", "baya", "nuez", "raiz"];

pub fn evento_texto(e: Evento) -> &'static str {
    use Evento::*;
    match e {
        Nada => "",
        Come => "come",
        Descubre => "descubre algo nuevo",
        Lastima => "se lastima",
        Muerde => "lo muerde el predador",
        Enferma => "se enferma",
        Bebe => "bebe",
        Desmaya => "se desmaya",
        Otro => "",
        Trabaja => "trabaja la comida",
        Duerme => "se duerme",
        Despierta => "se despierta",
        Nace => "nace",
        Apagado => "despierta del apagado",
        Hace => "hace algo con un objeto",
        Prende => "prende fuego",
        Quema => "se quema",
    }
}

/// round(x, n) de Python y su repr (el formato de Rust redondea el valor
/// binario exacto al par, igual que Python).
fn redondo(x: f64, n: usize) -> String {
    let r: f64 = format!("{:.n$}", x).parse().unwrap();
    format!("{:?}", r)
}

fn texto(s: &str) -> String {
    let mut o = String::from("\"");
    for ch in s.chars() {
        match ch {
            '"' => o += "\\\"",
            '\\' => o += "\\\\",
            c if (c as u32) < 0x20 => o += &format!("\\u{:04x}", c as u32),
            c => o.push(c),
        }
    }
    o + "\""
}

fn filas(celdas: &[u8], w: i64, f: impl Fn(u8) -> String) -> Vec<String> {
    celdas.chunks(w as usize).map(|fila| fila.iter().map(|&c| f(c)).collect()).collect()
}

fn lista(xs: &[String]) -> String {
    format!("[{}]", xs.join(","))
}

/// El JSON de angri/foto.py: foto(angri), con separadores "," y ":".
pub fn foto(a: &Angri, c: &Config) -> String {
    let (w, h) = a.mundo.ancho_alto();
    let celda = |x: u8| CELDAS[x as usize].to_string();
    let grilla = lista(&filas(a.mundo.celdas(), w, celda).iter().map(|s| texto(s)).collect::<Vec<_>>());
    let (mundo, terreno) = match &a.mundo {
        Mundo::B(b) => {
            let hora = b.tiempo.rem_euclid(c.dia) as f64 / c.dia as f64;
            let comida: Vec<String> = b.comida.iter()
                .map(|((x, y), t, _)| format!("[{x},{y},{}]", texto(TIPOS[*t as usize]))).collect();
            let m = format!(
                "{{\"ancho\":{w},\"alto\":{h},\"tiempo\":{},\"hora\":{},\"noche\":{},\"estacion\":{},\
                 \"lluvia\":{},\"crecida\":{},\"predador\":[{},{}],\"harto\":{},\"grilla\":{grilla},\"comida\":{}}}",
                b.tiempo, redondo(hora, 3), b.noche(c), texto(ESTACIONES[b.estacion(c) as usize]),
                b.lluvia != 0, b.crecida != 0, b.predador.0, b.predador.1, b.harto > 0, lista(&comida));
            // (etapa 13b) solo con objetos, así las fotos de antes no cambian
            let m = if b.objetos {
                let mut pilas = vec![];
                for y in 0..h {
                    for x in 0..w {
                        let i = (y * w + x) as usize;
                        let p = &b.pilas[i];
                        if !p.is_empty() || b.techo[i] > 0 {
                            // [x, y, altura, techo, lo de arriba: largo y si es flexible/duro/arde]
                            let (l, fl, du, ar) = p.last().map_or((0, false, false, false),
                                |o| (o.largo, o.flexible, o.dureza > 0.6, o.arde));
                            pilas.push(format!("[{x},{y},{},{},{l},{},{},{}]", p.len(), b.techo[i] > 0,
                                               fl as u8, du as u8, ar as u8));
                        }
                    }
                }
                let fuegos: Vec<String> = b.fuegos.iter().map(|f| format!("[{},{}]", f.0 .0, f.0 .1)).collect();
                let lleva = match a.lleva {
                    None => "null".to_string(),
                    Some(o) => format!("{{\"largo\":{},\"peso\":{},\"duro\":{},\"flota\":{},\"arde\":{},\"flexible\":{}}}",
                                       o.largo, redondo(o.peso, 2), o.dureza > 0.6, o.flota, o.arde, o.flexible),
                };
                format!("{},\"pilas\":{},\"fuegos\":{},\"lleva\":{lleva}}}", &m[..m.len() - 1], lista(&pilas), lista(&fuegos))
            } else {
                m
            };
            // (mundo grande) los otros predadores: [x, y, harto]; solo si hay, así las fotos de antes no cambian
            let m = if b.otros.is_empty() { m } else {
                let o: Vec<String> = b.otros.iter().map(|((x, y), h, _)| format!("[{x},{y},{}]", (*h > 0) as u8)).collect();
                format!("{},\"otros\":{}}}", &m[..m.len() - 1], lista(&o))
            };
            let t = filas(&b.zona, w, |z| (z as char).to_string());
            (m, lista(&t.iter().map(|s| texto(s)).collect::<Vec<_>>()))
        }
        Mundo::G(g) => {
            let m = format!(
                "{{\"ancho\":{w},\"alto\":{h},\"tiempo\":{},\"hora\":0.25,\"noche\":false,\"estacion\":\"-\",\
                 \"lluvia\":false,\"crecida\":false,\"predador\":null,\"harto\":false,\"grilla\":{grilla},\"comida\":[]}}",
                g.tiempo);
            let fila = texto(&"l".repeat(w as usize));
            (m, lista(&vec![fila; h as usize]))
        }
    };
    let cu = &a.cuerpo;
    let cuerpo: Vec<String> = (0..cu.n).map(|k| format!("\"{}\":{}", NOMBRES[k], redondo(cu.v[k], 3))).collect();
    let q = &a.quimica;
    let quimica = format!("{{\"adenosina\":{},\"cortisol\":{},\"dopamina\":{},\"noradrenalina\":{}}}",
                          redondo(q.adenosina, 3), redondo(q.cortisol, 3), redondo(q.dopamina, 3),
                          redondo(q.noradrenalina, 3));
    let (td, lugares) = if a.vieja.is_some() {
        (0.0, String::new())
    } else {
        let l: Vec<String> = a.mente.lugares.iter().enumerate()
            .map(|(k, l)| format!("\"{}\":{}", NOMBRES[k], l.v.len())).collect();
        (a.mente.dopamina, l.join(","))
    };
    format!(
        "{{\"edad\":{},\"suenos\":{},\"despierto\":{},\"evento\":{},\"pos\":[{},{}],\"malestar\":{},\
         \"foco\":{},\"cuerpo\":{{{}}},\"quimica\":{quimica},\"dopamina_td\":{},\"lugares\":{{{lugares}}},\
         \"mundo\":{mundo},\"terreno\":{terreno}{}}}",
        a.edad, a.suenos, a.despierto, texto(evento_texto(a.evento)), a.x, a.y, redondo(cu.malestar(c), 4),
        texto(NOMBRES[cu.necesidad_urgente(c)]), cuerpo.join(","), redondo(td, 3), match dice(a).as_str() { "null" => String::new(), d => format!(",\"frase\":{d}") })
}

/// (etapa 27) lo que está diciendo Angri (las dos palabras que más se le notan), o null
fn dice(a: &Angri) -> String {
    match a.nombra.as_ref().and_then(|n| n.dice.frase) {
        Some([p, q]) if a.despierto => {
            let mut t = crate::nombrar::PALABRAS[p].to_string();
            if q != usize::MAX {
                t += " ";
                t += crate::nombrar::PALABRAS[q];
            }
            texto(&t.replace("manana", "mañana").replace("otono", "otoño").replace("raiz", "raíz").replace("rio", "río"))
        }
        _ => "null".to_string(),
    }
}

pub fn escribir(a: &Angri, c: &Config, archivo: &std::path::Path) -> std::io::Result<()> {
    escribir_archivo(archivo, &foto(a, c))
}

fn barra(valor: f64) -> String {
    let llenos = (valor.clamp(0.0, 1.0) * 20.0).round_ties_even() as usize;
    "█".repeat(llenos) + &"░".repeat(20 - llenos)
}

/// El panel de angri/panel.py (sin "dice"/"oye": Rust no guarda las palabras).
pub fn panel(a: &Angri, c: &Config) -> String {
    let (w, h) = a.mundo.ancho_alto();
    let mut l: Vec<String> = vec![];
    let estado = if a.despierto { "DESPIERTO" } else { "DURMIENDO" };
    l.push(format!("ANGRI · edad {} ticks · {estado} · sueños: {}", a.edad, a.suenos));
    l.push(format!("último evento: {}", evento_texto(a.evento)));
    l.push(String::new());
    for y in 0..h {
        let mut fila = String::new();
        for x in 0..w {
            if (x, y) == (a.x, a.y) {
                fila += if a.despierto { "A" } else { "z" };
            } else {
                fila += CELDAS[a.mundo.en(x, y) as usize];
            }
        }
        l.push(fila);
    }
    l.push(String::new());
    l.push("CUERPO".into());
    for k in 0..a.cuerpo.n {
        let v = a.cuerpo.v[k];
        l.push(format!("  {:<11}{} {:.2}", NOMBRES[k], barra(v), v));
    }
    let q = &a.quimica;
    l.push("QUÍMICA".into());
    l.push(format!("  {:<11}{} {:.2}  (dormir ≥ {:?})", "adenosina", barra(q.adenosina), q.adenosina, c.umbral_dormir));
    l.push(format!("  {:<11}{} {:.2}", "cortisol", barra(q.cortisol), q.cortisol));
    l.push(format!("  {:<11}{} {:.2}", "noradren.", barra(q.noradrenalina), q.noradrenalina));
    l.push(format!("  {:<11}{:+.2}", "dopamina", q.dopamina));
    l.push(String::new());
    let m = a.cuerpo.malestar(c);
    let mut s = format!("malestar: {} {:.2} · necesidad urgente: {}", barra(m), m, NOMBRES[a.cuerpo.necesidad_urgente(c)]);
    if let Some(t) = &a.talamo {
        s += &format!(" · foco: {}", t.foco.map_or("None", |f| NOMBRES[f]));
    }
    l.push(s);
    if a.maestro.is_some() {
        l.push(format!("confianza en el maestro: {:.2}", a.oido.confianza));
    }
    l.push(String::new());
    l.push("Ctrl+C para pausar (guarda su estado y sigue desde ahí la próxima vez)".into());
    // borrar la pantalla con ANSI (Windows 10+ y Linux)
    format!("\x1b[2J\x1b[H{}", l.join("\n"))
}

/// (grabar) lo que no cambia de un cuadro al siguiente, para mandar solo las diferencias
#[derive(Default)]
pub struct Previo {
    grilla: Vec<u8>,
    comida: std::collections::BTreeSet<String>,
    pilas: Vec<String>,
    fuegos: String,
    lleva: String,
}

/// (grabar) cabecera de una grabación: el tamaño, el terreno, la grilla entera y el largo del día.
pub fn cabecera(a: &Angri, c: &Config, semilla: u64, desde: i64) -> String {
    let (w, _) = a.mundo.ancho_alto();
    let terreno: Vec<String> = match &a.mundo {
        Mundo::B(b) => filas(&b.zona, w, |z| (z as char).to_string()),
        Mundo::G(_) => filas(a.mundo.celdas(), w, |_| "l".to_string()),
    };
    let grilla = filas(a.mundo.celdas(), w, |x| CELDAS[x as usize].to_string());
    let (ancho, alto) = a.mundo.ancho_alto();
    format!("{{\"cab\":1,\"semilla\":{semilla},\"desde\":{desde},\"dia\":{},\"ancho\":{ancho},\"alto\":{alto},\"bosque\":{},\
             \"terreno\":{},\"grilla\":{}}}",
            c.dia, matches!(a.mundo, Mundo::B(_)), lista(&terreno.iter().map(|s| texto(s)).collect::<Vec<_>>()),
            lista(&grilla.iter().map(|s| texto(s)).collect::<Vec<_>>()))
}

/// (grabar) un cuadro por tick. Solo mira: no toca la vida. La grilla va como cambios [índice, símbolo]
/// y la comida, las pilas, los fuegos y lo que lleva solo cuando cambian (si faltan, siguen como antes).
pub fn cuadro(a: &Angri, c: &Config, p: &mut Previo) -> String {
    let mut o = String::with_capacity(512);
    let cu = &a.cuerpo;
    let cuerpo: Vec<String> = (0..cu.n).map(|k| format!("\"{}\":{}", NOMBRES[k], redondo(cu.v[k], 3))).collect();
    let q = &a.quimica;
    let m = &a.mente;
    let probs: Vec<String> = m.probs_ahora().iter().map(|x| format!("{:.3}", x)).collect();
    let (v, activas) = match &m.propia {
        Some(pr) => (if pr.vs.is_finite() { pr.vs } else { 0.0 }, pr.activas_ahora().len()),
        None => (0.0, 0),
    };
    let lugares: Vec<String> = m.lugares.iter().map(|l| l.v.len().to_string()).collect();
    o += &format!(
        "{{\"t\":{},\"pos\":[{},{}],\"mira\":{},\"desp\":{},\"ev\":{},\"suenos\":{},\"mal\":{},\"foco\":{},\"cu\":{{{}}},\
         \"q\":[{},{},{},{}],\"td\":{},\"probs\":[{}],\"v\":{},\"activas\":{},\"lugares\":[{}]",
        a.edad, a.x, a.y, a.mira, a.despierto, texto(evento_texto(a.evento)), a.suenos, redondo(cu.malestar(c), 4),
        texto(NOMBRES[cu.necesidad_urgente(c)]), cuerpo.join(","), redondo(q.adenosina, 3), redondo(q.cortisol, 3),
        redondo(q.dopamina, 3), redondo(q.noradrenalina, 3), redondo(if a.vieja.is_some() { 0.0 } else { m.dopamina }, 3),
        probs.join(","), redondo(v, 3), activas, lugares.join(","));
    o += &format!(",\"frase\":{}", dice(a));
    let celdas = a.mundo.celdas();
    if p.grilla.len() != celdas.len() {
        p.grilla = celdas.to_vec();
    }
    let cambios: Vec<String> = celdas.iter().enumerate().filter(|(i, x)| p.grilla[*i] != **x)
        .map(|(i, x)| format!("[{i},{}]", texto(CELDAS[*x as usize]))).collect();
    if !cambios.is_empty() {
        o += &format!(",\"g\":{}", lista(&cambios));
        p.grilla.copy_from_slice(celdas);
    }
    let lleva = match a.lleva {
        None => "null".to_string(),
        Some(ob) => format!("[{},{},{},{}]", ob.largo, ob.flexible as u8, (ob.dureza > 0.6) as u8, ob.arde as u8),
    };
    if lleva != p.lleva {
        o += &format!(",\"lleva\":{lleva}");
        p.lleva = lleva;
    }
    match &a.mundo {
        Mundo::B(b) => {
            let (w, h) = a.mundo.ancho_alto();
            let hora = b.tiempo.rem_euclid(c.dia) as f64 / c.dia as f64;
            let mut preds = vec![format!("[{},{},{}]", b.predador.0, b.predador.1, (b.harto > 0) as u8)];
            preds.extend(b.otros.iter().map(|((x, y), hh, _)| format!("[{x},{y},{}]", (*hh > 0) as u8)));
            o += &format!(",\"hora\":{},\"noche\":{},\"est\":{},\"lluvia\":{},\"crecida\":{},\"pred\":{}",
                          redondo(hora, 4), b.noche(c), b.estacion(c), b.lluvia != 0, b.crecida != 0, lista(&preds));
            let comida: Vec<String> = b.comida.iter().map(|((x, y), t, _)| format!("[{x},{y},{t}]")).collect();
            // comida: la que aparece ("com+") y la que se va ("com-")
            let ahora: std::collections::BTreeSet<String> = comida.into_iter().collect();
            let mas: Vec<String> = ahora.difference(&p.comida).cloned().collect();
            let menos: Vec<String> = p.comida.difference(&ahora).cloned().collect();
            if !mas.is_empty() {
                o += &format!(",\"com+\":{}", lista(&mas));
            }
            if !menos.is_empty() {
                o += &format!(",\"com-\":{}", lista(&menos));
            }
            p.comida = ahora;
            if b.objetos {
                // pilas: solo las celdas que cambian (altura 0 y sin techo = ya no hay nada)
                if p.pilas.len() != (w * h) as usize {
                    p.pilas = vec![String::new(); (w * h) as usize];
                }
                let mut cambios = vec![];
                for y in 0..h {
                    for x in 0..w {
                        let i = (y * w + x) as usize;
                        let pl = &b.pilas[i];
                        let s = if !pl.is_empty() || b.techo[i] > 0 {
                            let (l, fl, du, ar) = pl.last().map_or((0, false, false, false),
                                |ob| (ob.largo, ob.flexible, ob.dureza > 0.6, ob.arde));
                            format!("[{x},{y},{},{},{l},{},{},{}]", pl.len(), (b.techo[i] > 0) as u8,
                                    fl as u8, du as u8, ar as u8)
                        } else {
                            String::new()
                        };
                        if s != p.pilas[i] {
                            cambios.push(if s.is_empty() { format!("[{x},{y},0,0,0,0,0,0]") } else { s.clone() });
                            p.pilas[i] = s;
                        }
                    }
                }
                if !cambios.is_empty() {
                    o += &format!(",\"pil\":{}", lista(&cambios));
                }
                let fuegos = lista(&b.fuegos.iter().map(|f| format!("[{},{}]", f.0 .0, f.0 .1)).collect::<Vec<_>>());
                if fuegos != p.fuegos {
                    o += &format!(",\"fue\":{fuegos}");
                    p.fuegos = fuegos;
                }
            }
        }
        Mundo::G(g) => {
            o += &format!(",\"hora\":{},\"noche\":false,\"est\":-1,\"lluvia\":false,\"crecida\":false,\"pred\":[]",
                          redondo(g.tiempo.rem_euclid(c.dia) as f64 / c.dia as f64, 4));
        }
    }
    o + "}"
}
