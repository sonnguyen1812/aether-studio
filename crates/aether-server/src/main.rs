use aether_core::list_meta_json;
use aether_core::sims::all_meta;
use std::env;
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::thread;

fn mime_for(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "json" => "application/json; charset=utf-8",
        "webmanifest" => "application/manifest+json; charset=utf-8",
        "wasm" => "application/wasm",
        "woff2" => "font/woff2",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "ppm" => "image/x-portable-pixmap",
        "md" => "text/markdown; charset=utf-8",
        _ => "application/octet-stream",
    }
}

fn cache_control_for(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "html" | "css" | "js" | "mjs" | "wasm" => "no-cache",
        _ => "no-store",
    }
}

fn write_json_response(stream: &mut TcpStream, method: &str, body: &str, cache_control: &str) {
    let bytes = body.as_bytes();
    let _ = write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: {}\r\nConnection: close\r\n\r\n",
        bytes.len(),
        cache_control
    );
    if method == "GET" {
        let _ = stream.write_all(bytes);
    }
}

fn handle_client(mut stream: TcpStream, web_root: PathBuf, audit_credit: PathBuf) {
    let mut buf = [0u8; 4096];
    let n = match stream.read(&mut buf) {
        Ok(n) if n > 0 => n,
        _ => return,
    };
    let req = String::from_utf8_lossy(&buf[..n]);
    let first_line = req.lines().next().unwrap_or("");
    let mut parts = first_line.split_whitespace();
    let method = parts.next().unwrap_or("GET");
    let raw_path = parts.next().unwrap_or("/");
    if method != "GET" && method != "HEAD" {
        let _ = stream.write_all(b"HTTP/1.1 405 Method Not Allowed\r\nContent-Length: 0\r\n\r\n");
        return;
    }
    let path_only = raw_path.split('?').next().unwrap_or("/");
    let rel = if path_only == "/" { "/index.html" } else { path_only };
    let rel = rel.trim_start_matches('/');
    let route = rel.trim_end_matches('/');
    if route == "api/sims" {
        let body = list_meta_json();
        write_json_response(&mut stream, method, &body, "no-cache");
        return;
    }
    if route == "health" {
        let body = format!("{{\"status\":\"ok\",\"sims\":{}}}", all_meta().len());
        write_json_response(&mut stream, method, &body, "no-store");
        return;
    }
    let (file_path, content_type_override) = if rel == "credit.json" {
        (audit_credit.clone(), Some("application/json; charset=utf-8"))
    } else {
        (web_root.join(rel), None)
    };

    let canonical_root = fs::canonicalize(&web_root).unwrap_or(web_root.clone());
    let canonical_file = fs::canonicalize(&file_path).unwrap_or_else(|_| file_path.clone());
    let allowed = if rel == "credit.json" {
        true
    } else {
        canonical_file.starts_with(&canonical_root)
    };
    if !allowed || !canonical_file.is_file() {
        let body = b"Not found";
        let _ = write!(
            stream,
            "HTTP/1.1 404 Not Found\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        );
        if method == "GET" {
            let _ = stream.write_all(body);
        }
        return;
    }
    match fs::read(&canonical_file) {
        Ok(data) => {
            let ctype = content_type_override.unwrap_or_else(|| mime_for(&canonical_file));
            let cache_control = cache_control_for(&canonical_file);
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: {}\r\nConnection: close\r\n\r\n",
                ctype,
                data.len(),
                cache_control
            );
            if method == "GET" {
                let _ = stream.write_all(&data);
            }
        }
        Err(_) => {
            let _ = stream.write_all(b"HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\n\r\n");
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let port: u16 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(4173);
    let web_root = PathBuf::from(args.get(2).map(|s| s.as_str()).unwrap_or("web"));
    let audit_credit = PathBuf::from(".audit/credit_latest.json");
    let addr = format!("127.0.0.1:{port}");
    let listener = TcpListener::bind(&addr).expect("bind aether-server");
    println!("Aether Studio running at http://{addr}/ (serving {})", web_root.display());
    for incoming in listener.incoming() {
        if let Ok(stream) = incoming {
            let wr = web_root.clone();
            let ac = audit_credit.clone();
            thread::spawn(move || handle_client(stream, wr, ac));
        }
    }
}
