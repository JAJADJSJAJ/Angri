//! Vida continua: vive sin fin, guarda la mente cada
//! tanto con respaldos rotativos y termina bien con Ctrl-C o SIGTERM.
//!
//!   angri vivir [--carpeta DIR] [--ticks N] [--semilla S] [--ventana W] [--guardar G]
//!               [--fran] [--maestro] [--ritmo N]
//!               [--panel] [--foto S] [--estado] [--mundo grilla|bosque]
//!               [--config ARCHIVO] [CLAVE=VALOR ...]
//!
//! --panel: dibuja el panel en la terminal a TICKS_POR_SEGUNDO.
//! --foto S: cada S segundos (1 por defecto; 0 = nunca) escribe DIR/foto.json, que lee
//!   `angri visor --carpeta DIR`.
//! --estado: cómo anda (edad al guardar, respaldos, últimas ventanas) y sale.
//! --fran: el avatar de Fran (lo maneja `angri visor`, por DIR/entrada.txt). --ritmo N: N ticks por segundo.
//! --fran-invisible: con --fran, ella no ve a Fran (solo lo oye), para comparar.
//! --maestro: con --fran, el maestro automático sigue hablando de fondo (si no, se calla).
//!
//! La config: DIR/config.txt. Si no existe (la vida nace), se arma con la de
//! adentro del binario (o --config) más --mundo y los CLAVE=VALOR, y se guarda
//! ahí: la vida sigue siempre con la misma config aunque cambie la de por defecto.
//! Si existe DIR/mente.txt la retoma exactamente donde estaba; si no carga, retoma
//! del respaldo válido más reciente (DIR/respaldos/: los últimos 5 y uno por día, 30 días).
//! Log liviano en DIR/vida.csv, un renglón por ventana.
use crate::config::{armar, Config};
use crate::foto;
use crate::guardar::escribir_archivo;
use crate::mente::ENERGIA;
use crate::vida::{Angri, Evento};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

static PARAR: AtomicBool = AtomicBool::new(false);

extern "C" fn al_recibir(_: i32) {
    PARAR.store(true, Ordering::SeqCst);
}

extern "C" {
    // signal() de la biblioteca de C (está en Windows y en Linux)
    fn signal(sig: i32, handler: extern "C" fn(i32)) -> usize;
}

fn escuchar_senales() {
    unsafe {
        signal(2, al_recibir); // SIGINT (Ctrl-C)
        signal(15, al_recibir); // SIGTERM (systemd)
        #[cfg(windows)]
        signal(21, al_recibir); // SIGBREAK (Ctrl-Break en Windows)
    }
}

const ULTIMOS: usize = 5;
const DIAS: usize = 30;

/// Fecha de hoy (UTC) como AAAA-MM-DD, sin bibliotecas.
fn hoy() -> String {
    let s = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() as i64;
    let z = s.div_euclid(86400) + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!("{y:04}-{m:02}-{d:02}")
}

fn respaldar(carpeta: &Path, texto: &str, edad: i64) -> std::io::Result<()> {
    let r = carpeta.join("respaldos");
    std::fs::create_dir_all(&r)?;
    escribir_archivo(&r.join(format!("mente-{edad:012}.txt")), texto)?;
    escribir_archivo(&r.join(format!("dia-{}.txt", hoy())), texto)?;
    for (prefijo, quedan) in [("mente-", ULTIMOS), ("dia-", DIAS)] {
        let mut v: Vec<PathBuf> = std::fs::read_dir(&r)?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.file_name().unwrap().to_string_lossy().starts_with(prefijo)
                && p.extension().map_or(false, |x| x == "txt"))
            .collect();
        v.sort();
        if v.len() > quedan {
            for p in &v[..v.len() - quedan] {
                std::fs::remove_file(p)?;
            }
        }
    }
    Ok(())
}

pub fn cargar(ruta: &Path) -> Option<Angri> {
    let texto = std::fs::read_to_string(ruta).ok()?;
    std::panic::catch_unwind(|| Angri::desde_texto(&texto)).ok()
}

fn retomar(carpeta: &Path) -> Option<Angri> {
    let archivo = carpeta.join("mente.txt");
    if !archivo.exists() {
        return None;
    }
    if let Some(a) = cargar(&archivo) {
        return Some(a);
    }
    let mut copias: Vec<(std::time::SystemTime, PathBuf)> = std::fs::read_dir(carpeta.join("respaldos"))
        .map(|d| d.filter_map(|e| e.ok())
            .filter(|e| e.path().extension().map_or(false, |x| x == "txt"))
            .map(|e| (e.metadata().and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH), e.path()))
            .collect())
        .unwrap_or_default();
    copias.sort();
    for (_, c) in copias.iter().rev() {
        if let Some(a) = cargar(c) {
            println!("AVISO: {} no cargó; retoma del respaldo {} ({} ticks).", archivo.display(), c.display(), a.edad);
            return Some(a);
        }
    }
    eprintln!("{} no carga y no hay respaldo válido: no hago nacer otra Angri encima. Revisalo a mano.",
              archivo.display());
    std::process::exit(3);
}

pub fn vivir(args: &[String]) {
    let mut carpeta = PathBuf::from(std::env::var("ANGRI_DATOS").unwrap_or_else(|_| "datos-rust".into()));
    let (mut ticks, mut semilla, mut ventana, mut guardar_cada) = (None, None, 10_000i64, 50_000i64);
    let (mut panel, mut cada_foto, mut ver_estado) = (false, 1.0f64, false);
    let (mut con_fran, mut ritmo) = (false, 0.0f64);
    let mut fran_invisible = false;
    // (etapa 16) --maestro: con --fran, el maestro automático sigue hablando de fondo (enseñan los dos)
    let mut con_maestro = false;
    let (mut ajustes, mut archivo_base): (Vec<String>, Option<String>) = (vec![], None);
    let mut i = 0;
    while i < args.len() {
        let v = args.get(i + 1).cloned().unwrap_or_default();
        match args[i].as_str() {
            "--fran-invisible" => {
                fran_invisible = true;
                i += 1;
                continue;
            }
            "--maestro" => {
                con_maestro = true;
                i += 1;
                continue;
            }
            "--fran" => {
                con_fran = true;
                i += 1;
                continue;
            }
            "--ritmo" => ritmo = v.parse().expect("--ritmo"),
            "--panel" | "--estado" => {
                if args[i] == "--panel" { panel = true } else { ver_estado = true }
                i += 1;
                continue;
            }
            "--foto" => cada_foto = v.parse().expect("--foto"),
            "--carpeta" => carpeta = PathBuf::from(v),
            "--ticks" => ticks = Some(v.parse::<i64>().expect("--ticks")),
            "--semilla" => semilla = Some(v.parse::<u64>().expect("--semilla")),
            "--ventana" => ventana = v.parse().expect("--ventana"),
            "--guardar" => guardar_cada = v.parse().expect("--guardar"),
            "--mundo" => ajustes.push(format!("MUNDO={v}")),
            "--config" => archivo_base = Some(v),
            o if o.contains('=') => {
                ajustes.push(o.to_string());
                i += 1;
                continue;
            }
            o => {
                eprintln!("opción desconocida: {o}");
                std::process::exit(1);
            }
        }
        i += 2;
    }
    if ver_estado {
        return estado(&carpeta);
    }
    std::fs::create_dir_all(&carpeta).expect("no puedo crear la carpeta");
    let archivo_config = carpeta.join("config.txt");
    let mut c = match std::fs::read_to_string(&archivo_config) {
        Ok(t) => {
            if !ajustes.is_empty() || archivo_base.is_some() {
                eprintln!("AVISO: ya hay {} (la vida sigue con esa config); ignoro --mundo/--config/ajustes.",
                          archivo_config.display());
            }
            Config::leer(&t)
        }
        Err(_) => {
            let (t, c) = armar(archivo_base.as_deref(), &ajustes);
            escribir_archivo(&archivo_config, &t).expect("no puedo guardar config.txt");
            c
        }
    };
    escuchar_senales();
    let archivo = carpeta.join("mente.txt");
    let mut a = match retomar(&carpeta) {
        Some(mut a) => {
            println!("Retoma a Angri con {} ticks vividos.", a.edad);
            a.evento = Evento::Apagado;
            a
        }
        None => {
            let s = semilla.unwrap_or_else(|| {
                std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos() as u64
            });
            println!("Nace Angri (semilla {s}).");
            Angri::new(s, &c)
        }
    };
    let guardar = |a: &Angri| {
        let t = a.volcar();
        if let Err(e) = escribir_archivo(&archivo, &t) {
            eprintln!("AVISO: no pude guardar ({e})");
            return;
        }
        if let Err(e) = respaldar(&carpeta, &t, a.edad) {
            eprintln!("AVISO: no pude respaldar ({e})");
        }
    };
    let log = carpeta.join("vida.csv");
    let nuevo = !log.exists();
    // (los vida.csv de antes no tenían ram_mb: ahí no se agrega, para no romper las columnas)
    let con_ram = nuevo || std::fs::read_to_string(&log).map_or(false, |t| t.lines().next().unwrap_or("").ends_with(",ram_mb"));
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(&log).expect("vida.csv");
    if nuevo {
        writeln!(f, "edad,malestar,hambre_pct,heridas,comidas,suenos,ticks_seg,ram_mb").unwrap();
    }
    let (mut n, mut malestar, mut hambre, mut heridas, mut comidas) = (0i64, 0.0f64, 0i64, 0i64, 0i64);
    let mut t0 = std::time::Instant::now();
    let mut hechos = 0i64;
    let archivo_foto = carpeta.join("foto.json");
    let mut proxima_foto = std::time::Instant::now();
    let pausa = std::time::Duration::from_secs_f64(1.0 / c.ticks_por_segundo.max(1) as f64);
    // (avatar de Fran) arranca al lado de Angri; con --ritmo N la vida va a N ticks por segundo
    // (etapa 16) con Fran, el maestro automático se calla: lo que oye, lo oye de Fran
    // (salvo con --maestro: ahí hablan los dos, y el maestro también contesta lo que ella pide)
    if con_fran && !con_maestro {
        c.maestro_callado = true;
    }
    // (etapa 16, paso 2) con Fran, Angri tiene boca (`Habla`, etapas 7-8): nace sin saber qué decir y lo
    // aprende de lo que oye cuando siente algo. Si la vida venía sin boca, se la da ahora.
    if con_fran && a.habla.is_none() {
        if let Some(m) = &a.maestro {
            a.habla = Some(crate::lenguaje::Habla::new(a.edad as u64, m));
        }
    }
    let mut fran = if con_fran {
        let vistos = a.habla.as_ref().map_or(0, |h| h.pedidos.len());
        let archivo = carpeta.join("palabras.txt");
        let nuevas = crate::lenguaje::Nuevas::desde(&std::fs::read_to_string(&archivo).unwrap_or_default());
        Some(Fran { x: a.x, y: a.y, dichas: 0, dadas: 0, oidas: vec![], oidas_nueva: vec![], pedidos_vistos: vistos, maestro: con_maestro,
                    nuevas, archivo, dir: 4, visible: !fran_invisible , respuesta: String::new() })
    } else { None };
    let entrada = carpeta.join("entrada.txt");
    let ritmo_pausa = if ritmo > 0.0 { Some(std::time::Duration::from_secs_f64(1.0 / ritmo)) } else { None };
    let escribir_foto = |a: &Angri, fran: &Option<Fran>| {
        let f0 = con_mente(&foto::foto(a, &c), a);
        match fran {
            Some(f) => escribir_archivo(&archivo_foto, &f.en_foto(&f0, a, &c)),
            None => escribir_archivo(&archivo_foto, &f0),
        }
    };
    while ticks.map_or(true, |t| hechos < t) && !PARAR.load(Ordering::SeqCst) {
        a.evento = Evento::Nada;
        if let Some(f) = &mut fran {
            if a.edad % 10 == 0 { f.leer_ordenes(&entrada, &mut a, &c); }
        }
        a.tick(&c);
        if let Some(f) = &mut fran {
            f.mirar_si_hablo(&a, &c);
        }
        if let Some(p) = ritmo_pausa { std::thread::sleep(p); }
        hechos += 1;
        n += 1;
        malestar += a.malestar(&c);
        hambre += (a.cuerpo.v[ENERGIA] < 0.3) as i64;
        heridas += (a.evento == Evento::Lastima) as i64;
        comidas += (a.evento == Evento::Come) as i64;
        let cada = if ritmo_pausa.is_some() { 1 } else { 50 };
        if cada_foto > 0.0 && a.edad % cada == 0 && std::time::Instant::now() >= proxima_foto {
            proxima_foto = std::time::Instant::now() + std::time::Duration::from_secs_f64(cada_foto);
            if let Err(e) = escribir_foto(&a, &fran) {
                eprintln!("AVISO: no pude escribir la foto ({e})");
            }
        }
        if panel {
            println!("{}", foto::panel(&a, &c));
            std::thread::sleep(pausa);
        }
        if a.edad % ventana == 0 {
            let dt = t0.elapsed().as_secs_f64();
            let fila = format!("{},{:.4},{:.2},{},{},{},{:.0}", a.edad, malestar / n as f64,
                               100.0 * hambre as f64 / n as f64, heridas, comidas, a.suenos, n as f64 / dt);
            let ram = ram_mb();
            let fila = if con_ram { format!("{fila},{ram:.1}") } else { fila };
            writeln!(f, "{fila}").unwrap();
            f.flush().unwrap();
            if !panel {
                println!("edad={} malestar={:.4} hambre_pct={:.2} heridas={} comidas={} suenos={} ticks_seg={:.0}",
                     a.edad, malestar / n as f64, 100.0 * hambre as f64 / n as f64, heridas, comidas, a.suenos,
                     n as f64 / dt);
            }
            n = 0;
            malestar = 0.0;
            hambre = 0;
            heridas = 0;
            comidas = 0;
            t0 = std::time::Instant::now();
        }
        if a.edad % guardar_cada == 0 {
            guardar(&a);
        }
    }
    if PARAR.load(Ordering::SeqCst) {
        println!("Señal recibida: guarda y duerme.");
    }
    guardar(&a);
    if cada_foto > 0.0 {
        let _ = escribir_foto(&a, &fran); // la última, para el visor
    }
    println!("Guardado en {} ({} ticks vividos).", archivo.display(), a.edad);
}

/// RAM actual del proceso en MB (Linux: VmRSS; Windows: working set). 0 si no se sabe.
fn ram_mb() -> f64 {
    if let Ok(t) = std::fs::read_to_string("/proc/self/status") {
        if let Some(l) = t.lines().find(|l| l.starts_with("VmRSS:")) {
            return l.split_whitespace().nth(1).and_then(|x| x.parse::<f64>().ok()).unwrap_or(0.0) / 1024.0;
        }
    }
    ram_windows()
}

#[cfg(windows)]
fn ram_windows() -> f64 {
    #[repr(C)]
    struct Pmc { cb: u32, fallos: u32, pico: usize, actual: usize, resto: [usize; 6] }
    extern "system" {
        fn GetCurrentProcess() -> isize;
        fn K32GetProcessMemoryInfo(p: isize, c: *mut Pmc, cb: u32) -> i32;
    }
    let mut c = Pmc { cb: std::mem::size_of::<Pmc>() as u32, fallos: 0, pico: 0, actual: 0, resto: [0; 6] };
    if unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut c, c.cb) } != 0 {
        c.actual as f64 / (1u64 << 20) as f64
    } else {
        0.0
    }
}

#[cfg(not(windows))]
fn ram_windows() -> f64 {
    0.0
}

fn dur(s: f64) -> String {
    let s = s.max(0.0) as i64;
    if s < 120 {
        format!("{s} s")
    } else if s < 7200 {
        format!("{} min", s / 60)
    } else if s < 172800 {
        format!("{:.1} h", s as f64 / 3600.0)
    } else {
        format!("{:.1} días", s as f64 / 86400.0)
    }
}

fn hace(p: &Path) -> f64 {
    std::fs::metadata(p).and_then(|m| m.modified()).ok()
        .and_then(|t| t.elapsed().ok()).map_or(0.0, |d| d.as_secs_f64())
}

/// Como `vivir.py --estado`: resumen para mirar por SSH (mismo formato).
fn estado(carpeta: &Path) {
    let archivo = carpeta.join("mente.txt");
    if archivo.exists() {
        let edad = cargar(&archivo).map_or("?".to_string(), |a| a.edad.to_string());
        if edad == "?" {
            println!("AVISO: mente.txt no se puede leer");
        }
        let kb = std::fs::metadata(&archivo).map_or(0, |m| m.len()) as f64 / 1024.0;
        println!("Mente: {} ({:.0} KB), edad {edad} al guardar, guardada hace {}",
                 archivo.display(), kb, dur(hace(&archivo)));
    } else {
        println!("No hay mente en {}.", archivo.display());
    }
    let mut resp: Vec<PathBuf> = std::fs::read_dir(carpeta.join("respaldos"))
        .map(|d| d.filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().map_or(false, |x| x == "txt")).collect())
        .unwrap_or_default();
    resp.sort_by(|a, b| hace(b).partial_cmp(&hace(a)).unwrap());
    match resp.last() {
        Some(u) => println!("Respaldos: {} (último {})", resp.len(), u.file_name().unwrap().to_string_lossy()),
        None => println!("Respaldos: 0"),
    }
    let log = carpeta.join("vida.csv");
    let Ok(texto) = std::fs::read_to_string(&log) else {
        println!("No hay vida.csv.");
        return;
    };
    let mut renglones = texto.lines();
    let cab: Vec<&str> = renglones.next().unwrap_or("").split(',').collect();
    let filas: Vec<Vec<&str>> = renglones.filter(|l| !l.is_empty()).map(|l| l.split(',').collect()).collect();
    let Some(u) = filas.last() else { return };
    let col = |f: &Vec<&str>, k: &str| cab.iter().position(|c| *c == k).and_then(|i| f.get(i).copied()).unwrap_or("?").to_string();
    println!("Última ventana anotada hace {}: edad {}, {} ticks/seg, RAM {} MB",
             dur(hace(&log)), col(u, "edad"), col(u, "ticks_seg"), col(u, "ram_mb"));
    let cols = ["edad", "malestar", "hambre_pct", "heridas", "comidas", "ticks_seg", "ram_mb"];
    println!("{}", cols.iter().map(|c| format!("{c:>10}")).collect::<Vec<_>>().join("  "));
    for f in &filas[filas.len().saturating_sub(10)..] {
        println!("{}", cols.iter().map(|c| format!("{:>10}", col(f, c))).collect::<Vec<_>>().join("  "));
    }
}

/// (avatar de Fran) dónde está Fran en el mapa. Lo maneja el visor: escribe órdenes en DIR/entrada.txt
/// ("mover dx dy", "comida", "decir p1 p2") y `vivir` las lee y borra cada 50 ticks. No se guarda con
/// la mente: es una persona, no parte de la vida de Angri.
pub struct Fran {
    pub x: i64,
    pub y: i64,
    pub dichas: i64,
    pub dadas: i64,
    /// (etapa 16, paso 2) lo último que dijo Angri: (edad, palabra de cosa, palabra de dirección, si fue
    /// respuesta), las más nuevas al final. NADA = no la dijo (sin cosa = "no sé").
    pub oidas: Vec<(i64, usize, usize, bool)>,
    /// (palabras nuevas) en cada frase de `oidas`, la palabra nueva que dijo en vez de la de cosa (NADA = ninguna)
    pub oidas_nueva: Vec<usize>,
    /// cuántos pedidos llevaba Angri la última vez que miré (para ver si dijo algo nuevo)
    pub pedidos_vistos: usize,
    /// (etapa 16) --maestro: el maestro automático también habla
    pub maestro: bool,
    /// (palabras nuevas) las que inventó Fran y lo que Angri asocia a cada una; se guardan en DIR/palabras.txt
    pub nuevas: crate::lenguaje::Nuevas,
    pub archivo: PathBuf,
    /// (ve a Fran) para dónde fue en su último paso (0 norte, 1 sur, 2 oeste, 3 este, 4 quieto) y si ella lo ve
    /// (con --fran-invisible no lo ve, para comparar)
    pub dir: u8,
    pub visible: bool,
    /// (etapa 32) lo que contestó la última vez que Fran le preguntó, con las 60 palabras del nombrador
    pub respuesta: String,
}

/// a qué distancia (pasos) Angri oye a Fran
pub const OYE_A: i64 = 6;
/// (comunicarse) palabra que falta en una frase de Angri
pub const NADA: usize = usize::MAX;
/// (palabras nuevas) cuánto enseña que Fran esté cerca y no diga ninguna (frente a 1 cuando la dice): pasa
/// mucho más seguido, así que pesa menos (con 1 "frío" quedaba debajo del umbral; sin esto, era "cansancio")
pub const SILENCIO: f64 = 0.1;
/// (palabras nuevas) la dice si cree más probable que sí que que no que Fran la diría ahora
pub const DECIR_NUEVA: f64 = 0.5;

/// (comunicarse) la dirección para la que más se inclina (0 norte, 1 sur, 2 oeste, 3 este) y la palabra que
/// tiene para ella, si tiene. Solo lee su mente y su diccionario: no cambia nada de su vida.
/// (palabras nuevas) lo que siente y percibe ahora, para las palabras que inventa Fran
fn percibe(a: &Angri, c: &Config) -> Vec<f64> {
    crate::lenguaje::Nuevas::sentir(&a.cuerpo.v, a.mente.propia.as_ref().map(|p| p.ahora()), c)
}

fn hacia_donde(a: &Angri) -> usize {
    let p = a.mente.probs_ahora();
    if p.len() < 5 { return NADA; }
    let d = (0..4).fold(0, |m, d| if p[d] > p[m] { d } else { m });
    if p[d] <= p[4] { return NADA; }
    a.oido.palabra_para(d).unwrap_or(NADA)
}

impl Fran {
    pub fn leer_ordenes(&mut self, archivo: &Path, a: &mut Angri, c: &Config) {
        let texto = match std::fs::read_to_string(archivo) {
            Ok(t) if !t.is_empty() => t,
            _ => return,
        };
        let _ = std::fs::remove_file(archivo);
        let (w, h) = a.mundo.ancho_alto();
        // (palabras nuevas) si Fran está cerca, ella despierta, y esta vez no dijo ninguna palabra nueva, eso
        // también le enseña: lo que siente ahora no es "lobo" ni "frío" (si no, todo lo que se siente de noche
        // terminaba siendo "frío")
        let callo = !texto.lines().any(|l| l.starts_with("nueva ") || l.starts_with("decir "));
        for linea in texto.lines() {
            let p: Vec<&str> = linea.split_whitespace().collect();
            match p.as_slice() {
                ["mover", dx, dy] => {
                    let (dx, dy) = (dx.parse::<i64>().unwrap_or(0).clamp(-1, 1), dy.parse::<i64>().unwrap_or(0).clamp(-1, 1));
                    self.x = (self.x + dx).clamp(0, w - 1);
                    self.y = (self.y + dy).clamp(0, h - 1);
                    self.dir = match (dx, dy) { (0, -1) => 0, (0, 1) => 1, (-1, 0) => 2, (1, 0) => 3, _ => 4 };
                }
                ["ir", x, y] => {
                    self.x = x.parse::<i64>().unwrap_or(self.x).clamp(0, w - 1);
                    self.y = y.parse::<i64>().unwrap_or(self.y).clamp(0, h - 1);
                    self.dir = 4;
                }
                ["comida"] => {
                    if let crate::mundo::Mundo::B(b) = &mut a.mundo {
                        if b.dar_comida(self.x, self.y) { self.dadas += 1; }
                    }
                }
                ["decir", p1, p2] => {
                    let n = crate::lenguaje::N_PALABRAS;
                    if let (Ok(p1), Ok(p2)) = (p1.parse::<usize>(), p2.parse::<usize>()) {
                        let cerca = (self.x - a.x).abs() + (self.y - a.y).abs() <= OYE_A;
                        if p1 < n && p2 < n && cerca && a.despierto {
                            // de qué cosa habla (si dijo "comida", la comida): con eso el oído aprende dónde apareció
                            let objetivo = a.maestro.as_ref().map_or(255, |m| m.objetivo_de(&[p1, p2]));
                            a.oido.oir(Some([p1, p2]), (a.x, a.y), objetivo, c);
                            // (etapa 16, paso 2) asocia lo que siente ahora con las palabras de cosa que oyó:
                            // así aprende qué decir cuando vuelva a sentir eso (comprensión antes que producción)
                            let necesidad = a.cuerpo.necesidad_urgente(c);
                            if let Some(h) = &mut a.habla {
                                h.escuchar(Some([p1, p2]), &a.cuerpo.v, necesidad, None, c);
                            }
                            self.oir_nuevas(None, a, c);
                            self.dichas += 1;
                        }
                    }
                }
                // (palabras nuevas) Fran dice una palabra inventada; ella la asocia con lo que siente ahora
                ["nueva", w] => {
                    let cerca = (self.x - a.x).abs() + (self.y - a.y).abs() <= OYE_A;
                    if cerca && a.despierto {
                        self.oir_nuevas(Some(w), a, c);
                        self.dichas += 1;
                    }
                }
                // (etapa 30) Fran le contesta sí o no a lo que está diciendo (lo del globo); ella corrige esas palabras
                ["contestar", r] => {
                    let cerca = (self.x - a.x).abs() + (self.y - a.y).abs() <= OYE_A;
                    if cerca && a.despierto && crate::nombrar::Nombrador::fran_contesta(a, *r == "si", c) {
                        self.dichas += 1;
                    }
                }
                // (comunicarse) Fran le pregunta qué le pasa: contesta con la palabra que asocia a lo que siente
                // y, si tiene palabra para eso, para dónde va. Si está lejos o dormida no oye.
                ["preguntar"] => {
                    let cerca = (self.x - a.x).abs() + (self.y - a.y).abs() <= OYE_A;
                    if cerca && a.despierto {
                        let necesidad = a.cuerpo.necesidad_urgente(c);
                        let cosa = a.habla.as_ref().and_then(|h| h.responder(&a.cuerpo.v, necesidad, c)).unwrap_or(NADA);
                        self.anotar((a.edad, cosa, hacia_donde(a), true), a, c);
                        // (etapa 32) y con las 60 palabras: lo que más se le nota ahora (o "…" si nada)
                        self.respuesta = a.nombra.as_ref().and_then(|n| n.dice.frase).map_or("…".to_string(), |f| {
                            f.iter().filter(|&&i| i != usize::MAX).map(|&i| crate::nombrar::PALABRAS[i]).collect::<Vec<_>>().join(" ")
                        });
                    }
                }
                // (etapa 32) Fran le dice una de las 60 palabras del nombrador: la asocia con lo que siente ahora
                ["nombrar", i] => {
                    let cerca = (self.x - a.x).abs() + (self.y - a.y).abs() <= OYE_A;
                    if let Ok(i) = i.parse::<usize>() {
                        if cerca && a.despierto && crate::nombrar::Nombrador::fran_nombra(a, i, c) {
                            self.dichas += 1;
                        }
                    }
                }
                _ => {}
            }
        }
        if self.visible {
            *crate::mundo::FRAN.lock().unwrap() = Some(((self.x, self.y), self.dir));
        }
        if callo && (self.x - a.x).abs() + (self.y - a.y).abs() <= OYE_A && a.despierto && !self.nuevas.nombres.is_empty() {
            self.nuevas.escuchar(None, &percibe(a, c), SILENCIO, c);
        }
    }

    /// anota lo que dijo; si alguna palabra nueva le pega más a lo que siente que la de cosa, dice esa
    fn anotar(&mut self, o: (i64, usize, usize, bool), a: &Angri, c: &Config) {
        let cosa = a.habla.as_ref().map_or(0.0, |h| h.puntaje(&a.cuerpo.v, a.cuerpo.necesidad_urgente(c), c).1);
        let nueva = match self.nuevas.mejor(&percibe(a, c)) {
            Some((i, v)) if v >= DECIR_NUEVA.max(c.umbral_escucha) && (v > cosa || o.1 == NADA) => i,
            _ => NADA,
        };
        self.oidas.push(o);
        self.oidas_nueva.push(nueva);
        if self.oidas.len() > 8 {
            self.oidas.remove(0);
            self.oidas_nueva.remove(0);
        }
    }

    /// Fran dijo algo: lo oyen también las palabras nuevas (la que dijo sube, las otras bajan)
    fn oir_nuevas(&mut self, w: Option<&str>, a: &Angri, c: &Config) {
        let i = w.and_then(|w| self.nuevas.indice(w));
        if w.is_some() && i.is_none() {
            return;
        }
        self.nuevas.escuchar(i, &percibe(a, c), 1.0, c);
        let _ = std::fs::write(&self.archivo, self.nuevas.texto());
    }

    /// (etapa 16, paso 2) si Angri dijo una palabra nueva este tick, la anota (se guardan las últimas 8)
    pub fn mirar_si_hablo(&mut self, a: &Angri, c: &Config) {
        let h = match &a.habla { Some(h) => h, None => return };
        if h.pedidos.len() > self.pedidos_vistos {
            self.pedidos_vistos = h.pedidos.len();
            if let Some(p) = h.huella.and_then(|(_, i, _)| h.opciones[i]) {
                // (comunicarse) a la palabra de cosa le suma para dónde va, si tiene palabra para eso
                self.anotar((a.edad, p, hacia_donde(a), false), a, c);
            }
        }
    }

    /// agrega "fran" a la foto (sin tocar foto.rs, así las fotos de siempre no cambian)
    /// (etapa 16) también: el nombre de cada palabra y su "diccionario" (qué dirección cree Angri que dice,
    /// con qué probabilidad, cuántas veces la verificó)
    pub fn en_foto(&self, foto: &str, a: &Angri, c: &Config) -> String {
        let nombres: Vec<String> = match &a.maestro {
            Some(m) => m.nombres().iter().map(|n| format!("\"{n}\"")).collect(),
            None => vec![],
        };
        let dicc: Vec<String> = (0..crate::lenguaje::N_PALABRAS).map(|p| {
            let s = &a.oido.sentido[p];
            let d = crate::lenguaje::argmax4(s);
            format!("[{},{:.3},{}]", d, s[d], a.oido.veces[p])
        }).collect();
        // (etapa 16, paso 2) lo que dijo Angri ([edad, palabra]) y su boca: para cada palabra de cosa que
        // puede decir, la necesidad que más la asocia (0 energía, 1 cansancio, 2 curiosidad, 3 estrés,
        // 4 integridad) y cuánto (dice la palabra cuando eso pasa de UMBRAL_ESCUCHA)
        let n = |p: usize| if p == NADA { "-1".to_string() } else { p.to_string() };
        let dice: Vec<String> = self.oidas.iter().zip(&self.oidas_nueva)
            .map(|(&(e, p, d, r), &w)| format!("[{e},{},{},{},{}]", n(p), n(d), r as u8, n(w))).collect();
        // (palabras nuevas) cada una: [nombre, [[rasgo, peso] x3], cuánto la diría ahora]. Rasgo: 0..6 necesidad,
        // 7.. átomo (7 + índice de átomo)
        let x = percibe(a, c);
        // (ve a Fran) si ahora mismo te ve (estás dentro de lo que alcanza a ver, despierta)
        let te_ve = self.visible && a.despierto && match &a.mundo {
            crate::mundo::Mundo::B(b) => b.vecindad(a.x, a.y, c).mayor.is_some(),
            _ => false,
        };
        let nuevas: Vec<String> = self.nuevas.nombres.iter().enumerate().map(|(i, w)| {
            let r: Vec<String> = self.nuevas.rasgos(i, 3).iter().map(|(k, v)| format!("[{k},{v:.3}]")).collect();
            let ahora = crate::mente::psum(x.iter().zip(&self.nuevas.assoc[i]).map(|(u, w)| u * w));
            format!("[\"{w}\",[{}],{ahora:.3}]", r.join(","))
        }).collect();
        let boca: Vec<String> = match &a.habla {
            Some(h) => (0..3).map(|i| {
                let n = (0..5).fold(0, |m, k| if h.assoc[k][i] > h.assoc[m][i] { k } else { m });
                format!("[{},{},{:.3}]", h.opciones[i].unwrap_or(0), n, h.assoc[n][i])
            }).collect(),
            None => vec![],
        };
        match foto.rfind('}') {
            Some(i) => format!("{},\"fran\":[{},{}],\"fran_dichas\":{},\"fran_dadas\":{},\"palabras\":[{}],\"dicc\":[{}],\"confianza\":{:.3},\"edad_ahora\":{},\"dice\":[{}],\"boca\":[{}],\"maestro\":{},\"nuevas\":[{}],\"te_ve\":{},\"palabras60\":[{}],\"respuesta\":{:?}}}",
                               &foto[..i], self.x, self.y, self.dichas, self.dadas, nombres.join(","), dicc.join(","), a.oido.confianza,
                               a.edad, dice.join(","), boca.join(","), self.maestro, nuevas.join(","), te_ve,
                               crate::nombrar::PALABRAS[..crate::nombrar::PALABRAS.len() - 1].iter().map(|w| format!("{w:?}")).collect::<Vec<_>>().join(","), self.respuesta),
            None => foto.to_string(),
        }
    }
}

/// (leer lo que piensa) para el visor: lo que quiere hacer (probabilidad de cada acción), lo que espera de cada
/// movimiento (energía, integridad y calor: sube/baja), cuánto cree que vale cómo está (V), cuánto piensa (unidades
/// activas) y la sorpresa del último paso (error TD). Solo mira; no va en las fotos de las pruebas.
fn con_mente(foto: &str, a: &Angri) -> String {
    let m = &a.mente;
    let probs: Vec<String> = m.probs_ahora().iter().map(|p| format!("{:.3}", p)).collect();
    let (espera, v, activas) = match &m.propia {
        Some(p) => {
            let e: Vec<String> = p.espera().iter().map(|x| format!("[{}]", x.iter().map(|y| format!("{:.3}", y)).collect::<Vec<_>>().join(","))).collect();
            (e.join(","), p.vs, p.activas_ahora().len())
        }
        None => (String::new(), 0.0, 0),
    };
    let v = if v.is_finite() { v } else { 0.0 };
    match foto.rfind('}') {
        Some(i) => format!("{},\"mente\":{{\"probs\":[{}],\"espera\":[{}],\"v\":{:.3},\"activas\":{},\"td\":{:.3}}}}}",
                           &foto[..i], probs.join(","), espera, v, activas, m.dopamina),
        None => foto.to_string(),
    }
}
