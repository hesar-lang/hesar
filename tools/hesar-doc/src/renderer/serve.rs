use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};

pub fn run_serve(dir: &Path, port: u16) -> Result<(), String> {
    let root = fs::canonicalize(dir)
        .map_err(|e| format!("failed to open {}: {e}", dir.display()))?;
    let addr = format!("127.0.0.1:{port}");
    let listener = TcpListener::bind(&addr)
        .map_err(|e| format!("failed to bind {addr}: {e}"))?;

    println!("Serving Hesar docs at http://\{addr\}/ (Ctrl+C to stop)");
    for stream in listener.incoming().flatten() {
        let root_clone = root.clone();
        std::thread::spawn(move || handle_client(stream, &root_clone));
    }
    Ok(())
}

fn handle_client(mut stream: TcpStream, root: &Path) {
    let mut buf = [0u8; 4096];
    let Ok(n) = stream.read(&mut buf) else { return; };
    let req = String::from_utf8_lossy(&buf[..n]);
    let raw_target = req
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .unwrap_or("/");

    let clean_path = raw_target.split('?').next().unwrap_or("/").trim_start_matches('/');
    let rel = if clean_path.is_empty() { "index.html" } else { clean_path };

    let mut safe = PathBuf::from(root);
    for comp in Path::new(rel).components() {
        match comp {
            Component::Normal(seg) => safe.push(seg),
            _ => {
                let _ = write_resp(&mut stream, "400 Bad Request", "text/plain", b"Bad Request");
                return;
            }
        }
    }
    if safe.is_dir() {
        safe.push("index.html");
    }

    match fs::read(&safe) {
        Ok(bytes) => {
            let mime = content_type(&safe);
            let _ = write_resp(&mut stream, "200 OK", mime, &bytes);
        }
        Err(_) => {
            let _ = write_resp(&mut stream, "404 Not Found", "text/plain", b"Not Found");
        }
    }
}

fn write_resp(stream: &mut TcpStream, status: &str, mime: &str, body: &[u8]) -> std::io::Result<()> {
    let header = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(header.as_bytes())?;
    stream.write_all(body)
}

fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("js") => "application/javascript; charset=utf-8",
        Some("json") => "application/json; charset=utf-8",
        _ => "application/octet-stream",
    }
}
