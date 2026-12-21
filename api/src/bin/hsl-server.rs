//! Server lokal untuk GUI (hanya 127.0.0.1).  hsl-server [--port P] [--ui DIR] [--saves DIR]
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let opt = |k: &str, d: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).cloned().unwrap_or_else(|| d.into());
    let port = opt("--port", "8787");
    let ui = opt("--ui", "desktop/ui");
    let api = hsl_api::start_host(opt("--saves", "saves"));
    let listener = TcpListener::bind(format!("127.0.0.1:{port}")).unwrap_or_else(|e| { eprintln!("port {port}: {e}"); std::process::exit(1) });
    println!("Human Society Simulator Lab: http://127.0.0.1:{port}");
    for stream in listener.incoming().flatten() {
        let (api, ui, port) = (api.clone(), ui.clone(), port.clone());
        std::thread::spawn(move || { let _ = serve(stream, &api, &ui, &port); });
    }
}

fn serve(mut s: TcpStream, api: &Arc<Mutex<hsl_api::Api>>, ui: &str, port: &str) -> std::io::Result<()> {
    s.set_read_timeout(Some(std::time::Duration::from_secs(10)))?;
    let mut r = BufReader::new(s.try_clone()?);
    let mut line = String::new();
    r.read_line(&mut line)?;
    let mut parts = line.split_whitespace();
    let (method, path) = (parts.next().unwrap_or("").to_string(), parts.next().unwrap_or("").to_string());
    let (mut len, mut host, mut ctype) = (0usize, String::new(), String::new());
    for _ in 0..100 {
        let mut h = String::new();
        if r.read_line(&mut h)? == 0 || h.trim().is_empty() { break; }
        if let Some((k, v)) = h.split_once(':') {
            match k.to_ascii_lowercase().as_str() {
                "content-length" => len = v.trim().parse().unwrap_or(0),
                "host" => host = v.trim().to_string(),
                "content-type" => ctype = v.trim().to_ascii_lowercase(),
                _ => {}
            }
        }
    }
    // cegah DNS rebinding dan permintaan lintas-situs
    if host != format!("127.0.0.1:{port}") && host != format!("localhost:{port}") { return reply(&mut s, "403 Forbidden", "text/plain", b"host ditolak"); }
    match (method.as_str(), path.as_str()) {
        ("POST", "/api") => {
            if !ctype.starts_with("application/json") { return reply(&mut s, "415 Unsupported Media Type", "text/plain", b"butuh application/json"); }
            if len > 64 << 20 { return reply(&mut s, "413 Payload Too Large", "text/plain", b"terlalu besar"); }
            let mut body = vec![0; len];
            r.read_exact(&mut body)?;
            let out = api.lock().unwrap_or_else(|p| p.into_inner()).call(&String::from_utf8_lossy(&body));
            reply(&mut s, "200 OK", "application/json; charset=utf-8", out.as_bytes())
        }
        ("GET", p) => {
            // daftar tetap: tidak ada path dari klien yang menyentuh sistem berkas
            let (file, mime) = match p {
                "/" | "/index.html" => ("index.html", "text/html; charset=utf-8"),
                "/style.css" => ("style.css", "text/css"),
                "/dist/app.js" => ("dist/app.js", "text/javascript"),
                "/help-data.js" => ("help-data.js", "text/javascript; charset=utf-8"),
                _ => return reply(&mut s, "404 Not Found", "text/plain", b"tidak ada"),
            };
            match std::fs::read(format!("{ui}/{file}")) {
                Ok(b) => reply(&mut s, "200 OK", mime, &b),
                Err(_) => reply(&mut s, "404 Not Found", "text/plain", b"berkas UI tidak ditemukan"),
            }
        }
        _ => reply(&mut s, "405 Method Not Allowed", "text/plain", b""),
    }
}

fn reply(s: &mut TcpStream, status: &str, mime: &str, body: &[u8]) -> std::io::Result<()> {
    write!(s, "HTTP/1.1 {status}\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n", body.len())?;
    s.write_all(body)
}
