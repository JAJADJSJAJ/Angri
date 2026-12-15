//! Visor web (antes visor.py): mirar a Angri vivir desde el navegador.
//!
//!   angri visor [--carpeta DIR] [--puerto P] [--host H]   -> http://H:P (127.0.0.1:8080)
//!   angri visor --grabacion VIDA.jsonl                   -> reproduce lo que grabó `angri grabar`, fluido
//!
//! No toca la mente: solo lee DIR/foto.json, que `angri vivir` escribe cada
//! tanto. Con `angri vivir --fran`, el visor también maneja el avatar de Fran: las
//! órdenes (POST /orden) van a DIR/entrada.txt y `vivir` las lee. Si la vida está parada, muestra la última foto. El dibujo (pixel art)
//! lo hace el navegador con código (visor.html, metido en el binario): no se
//! baja nada de afuera. HTTP mínimo con la biblioteca estándar, un hilo por pedido.
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};

const PAGINA: &str = include_str!("visor.html");

fn responder(mut s: TcpStream, foto: &Path, entrada: &Path, grabacion: Option<&Path>) {
    let _ = s.set_read_timeout(Some(std::time::Duration::from_secs(5)));
    let mut buf = [0u8; 4096];
    let mut pedido = Vec::new();
    while !pedido.windows(4).any(|w| w == b"\r\n\r\n") && pedido.len() < 16384 {
        match s.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => pedido.extend_from_slice(&buf[..n]),
        }
    }
    let texto = String::from_utf8_lossy(&pedido).to_string();
    let mut partes = texto.split_whitespace();
    let (metodo, ruta) = (partes.next().unwrap_or(""), partes.next().unwrap_or(""));
    let ruta = ruta.split('?').next().unwrap_or("");
    let (estado, tipo, cuerpo): (&str, &str, Vec<u8>) = if metodo == "POST" && ruta == "/orden" {
        // (avatar de Fran) una orden por pedido: se agrega a DIR/entrada.txt, que lee `angri vivir --fran`
        let cab_fin = pedido.windows(4).position(|w| w == b"\r\n\r\n").map_or(pedido.len(), |i| i + 4);
        let largo: usize = texto.lines().find_map(|l| {
            let l = l.to_ascii_lowercase();
            l.strip_prefix("content-length:").map(|v| v.trim().parse().unwrap_or(0))
        }).unwrap_or(0).min(200);
        let mut cuerpo = pedido[cab_fin.min(pedido.len())..].to_vec();
        while cuerpo.len() < largo {
            match s.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => cuerpo.extend_from_slice(&buf[..n]),
            }
        }
        let orden = String::from_utf8_lossy(&cuerpo[..largo.min(cuerpo.len())]).trim().to_string();
        if orden_valida(&orden) {
            use std::io::Write as _;
            match std::fs::OpenOptions::new().create(true).append(true).open(entrada)
                .and_then(|mut f| writeln!(f, "{orden}")) {
                Ok(_) => ("200 OK", "text/plain; charset=utf-8", b"ok".to_vec()),
                Err(_) => ("500 Internal Server Error", "text/plain; charset=utf-8", b"no pude anotar".to_vec()),
            }
        } else {
            ("400 Bad Request", "text/plain; charset=utf-8", b"orden desconocida".to_vec())
        }
    } else if metodo != "GET" {
        ("405 Method Not Allowed", "text/plain; charset=utf-8", b"solo GET".to_vec())
    } else if ruta == "/" || ruta == "/index.html" {
        ("200 OK", "text/html; charset=utf-8", PAGINA.as_bytes().to_vec())
    } else if ruta == "/grabacion.jsonl" {
        match grabacion.map(std::fs::read) {
            Some(Ok(b)) => ("200 OK", "application/x-ndjson; charset=utf-8", b),
            _ => ("404 Not Found", "text/plain; charset=utf-8", b"sin grabacion".to_vec()),
        }
    } else if ruta == "/foto.json" {
        match std::fs::read(foto) {
            Ok(b) => ("200 OK", "application/json; charset=utf-8", b),
            Err(_) => ("404 Not Found", "text/plain; charset=utf-8", "todavía no hay foto".as_bytes().to_vec()),
        }
    } else {
        ("404 Not Found", "text/plain; charset=utf-8", b"no existe".to_vec())
    };
    let cab = format!("HTTP/1.1 {estado}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\n\
                       Cache-Control: no-store\r\nConnection: close\r\n\r\n", cuerpo.len());
    let _ = s.write_all(cab.as_bytes());
    let _ = s.write_all(&cuerpo);
}

/// solo las órdenes que entiende `vivir`: "mover dx dy", "ir x y", "comida", "decir p1 p2", "preguntar", "nueva palabra",
/// "contestar si|no", "nombrar i"
fn orden_valida(o: &str) -> bool {
    let p: Vec<&str> = o.split_whitespace().collect();
    let num = |x: &str| x.parse::<i64>().is_ok();
    match p.as_slice() {
        ["mover", a, b] | ["ir", a, b] | ["decir", a, b] => num(a) && num(b),
        ["comida"] | ["preguntar"] => true,
        ["nueva", w] => w.chars().all(|ch| ch.is_alphabetic()) && w.chars().count() <= 12,
        // (etapas 30 y 32) contestarle sí o no, y decirle una de sus palabras: faltaban y el visor las rechazaba
        ["contestar", "si" | "no"] => true,
        ["nombrar", i] => i.parse::<usize>().is_ok(),
        _ => false,
    }
}

pub fn visor(args: &[String]) {
    let mut carpeta = PathBuf::from(std::env::var("ANGRI_DATOS").unwrap_or_else(|_| "datos-rust".into()));
    let (mut puerto, mut host) = (8080u16, "127.0.0.1".to_string());
    let mut grabacion: Option<PathBuf> = None;
    let mut i = 0;
    while i < args.len() {
        let v = args.get(i + 1).cloned().unwrap_or_default();
        match args[i].as_str() {
            "--carpeta" => carpeta = PathBuf::from(v),
            "--puerto" => puerto = v.parse().expect("--puerto"),
            "--host" => host = v,
            "--grabacion" => grabacion = Some(PathBuf::from(v)),
            o => {
                eprintln!("opción desconocida: {o}");
                std::process::exit(1);
            }
        }
        i += 2;
    }
    let foto = carpeta.join("foto.json");
    let entrada = carpeta.join("entrada.txt");
    let l = TcpListener::bind((host.as_str(), puerto)).unwrap_or_else(|e| {
        eprintln!("no puedo escuchar en {host}:{puerto} ({e})");
        std::process::exit(1)
    });
    match &grabacion {
        Some(g) => println!("Visor en http://{host}:{puerto} reproduciendo {}", g.display()),
        None => println!("Visor en http://{host}:{puerto} leyendo {}", foto.display()),
    }
    for s in l.incoming().flatten() {
        let (f, e, gr) = (foto.clone(), entrada.clone(), grabacion.clone());
        std::thread::spawn(move || responder(s, &f, &e, gr.as_deref()));
    }
}
