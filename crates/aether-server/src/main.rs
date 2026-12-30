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

fn health_json() -> String {
    format!("{{\"status\":\"ok\",\"sims\":{}}}", all_meta().len())
}

fn sims_json() -> String {
    list_meta_json()
}

fn json_route_body(route: &str) -> Option<(&'static str, String)> {
    match route {
        "api/sims" => Some(("no-cache", sims_json())),
        "health" => Some(("no-store", health_json())),
        _ => None,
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
    if let Some((cache_control, body)) = json_route_body(route) {
        write_json_response(&mut stream, method, &body, cache_control);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq)]
    enum Json {
        Null,
        Bool(bool),
        Number(f64),
        String(String),
        Array(Vec<Json>),
        Object(Vec<(String, Json)>),
    }

    struct Parser<'a> {
        bytes: &'a [u8],
        pos: usize,
    }

    impl<'a> Parser<'a> {
        fn new(input: &'a str) -> Self {
            Self {
                bytes: input.as_bytes(),
                pos: 0,
            }
        }

        fn parse(mut self) -> Result<Json, String> {
            self.skip_ws();
            let value = self.parse_value()?;
            self.skip_ws();
            if self.pos != self.bytes.len() {
                return Err(format!("trailing characters at byte {}", self.pos));
            }
            Ok(value)
        }

        fn skip_ws(&mut self) {
            while self.pos < self.bytes.len()
                && matches!(self.bytes[self.pos], b' ' | b'\n' | b'\r' | b'\t')
            {
                self.pos += 1;
            }
        }

        fn peek(&self) -> Option<u8> {
            self.bytes.get(self.pos).copied()
        }

        fn expect(&mut self, byte: u8) -> Result<(), String> {
            if self.peek() == Some(byte) {
                self.pos += 1;
                Ok(())
            } else {
                Err(format!("expected '{}' at byte {}", byte as char, self.pos))
            }
        }

        fn expect_literal(&mut self, lit: &str) -> Result<(), String> {
            if self.bytes[self.pos..].starts_with(lit.as_bytes()) {
                self.pos += lit.len();
                Ok(())
            } else {
                Err(format!("expected literal {} at byte {}", lit, self.pos))
            }
        }

        fn parse_value(&mut self) -> Result<Json, String> {
            self.skip_ws();
            match self.peek() {
                Some(b'{') => self.parse_object(),
                Some(b'[') => self.parse_array(),
                Some(b'"') => self.parse_string().map(Json::String),
                Some(b't') => {
                    self.expect_literal("true")?;
                    Ok(Json::Bool(true))
                }
                Some(b'f') => {
                    self.expect_literal("false")?;
                    Ok(Json::Bool(false))
                }
                Some(b'n') => {
                    self.expect_literal("null")?;
                    Ok(Json::Null)
                }
                Some(b'-') | Some(b'0'..=b'9') => self.parse_number(),
                Some(other) => Err(format!(
                    "unexpected byte '{}' at byte {}",
                    other as char, self.pos
                )),
                None => Err("unexpected end of input".to_string()),
            }
        }

        fn parse_object(&mut self) -> Result<Json, String> {
            self.expect(b'{')?;
            let mut entries = Vec::new();
            self.skip_ws();
            if self.peek() == Some(b'}') {
                self.pos += 1;
                return Ok(Json::Object(entries));
            }
            loop {
                self.skip_ws();
                let key = self.parse_string()?;
                self.skip_ws();
                self.expect(b':')?;
                let value = self.parse_value()?;
                entries.push((key, value));
                self.skip_ws();
                match self.peek() {
                    Some(b',') => self.pos += 1,
                    Some(b'}') => {
                        self.pos += 1;
                        break;
                    }
                    _ => {
                        return Err(format!("expected ',' or '}}' at byte {}", self.pos));
                    }
                }
            }
            Ok(Json::Object(entries))
        }

        fn parse_array(&mut self) -> Result<Json, String> {
            self.expect(b'[')?;
            let mut items = Vec::new();
            self.skip_ws();
            if self.peek() == Some(b']') {
                self.pos += 1;
                return Ok(Json::Array(items));
            }
            loop {
                let value = self.parse_value()?;
                items.push(value);
                self.skip_ws();
                match self.peek() {
                    Some(b',') => self.pos += 1,
                    Some(b']') => {
                        self.pos += 1;
                        break;
                    }
                    _ => {
                        return Err(format!("expected ',' or ']' at byte {}", self.pos));
                    }
                }
            }
            Ok(Json::Array(items))
        }

        fn parse_hex4(&mut self) -> Result<u32, String> {
            if self.pos + 4 > self.bytes.len() {
                return Err("incomplete unicode escape".to_string());
            }
            let hex = std::str::from_utf8(&self.bytes[self.pos..self.pos + 4])
                .map_err(|_| "invalid unicode escape".to_string())?;
            let code = u32::from_str_radix(hex, 16)
                .map_err(|_| "invalid unicode escape".to_string())?;
            self.pos += 4;
            Ok(code)
        }

        fn parse_string(&mut self) -> Result<String, String> {
            self.expect(b'"')?;
            let mut out = String::new();
            while let Some(byte) = self.peek() {
                let start = self.pos;
                self.pos += 1;
                match byte {
                    b'"' => return Ok(out),
                    b'\\' => {
                        let esc = self
                            .peek()
                            .ok_or_else(|| "unterminated escape".to_string())?;
                        self.pos += 1;
                        match esc {
                            b'"' => out.push('"'),
                            b'\\' => out.push('\\'),
                            b'/' => out.push('/'),
                            b'b' => out.push('\u{0008}'),
                            b'f' => out.push('\u{000c}'),
                            b'n' => out.push('\n'),
                            b'r' => out.push('\r'),
                            b't' => out.push('\t'),
                            b'u' => {
                                let code = self.parse_hex4()?;
                                if (0xD800..=0xDBFF).contains(&code) {
                                    if self.bytes.get(self.pos..self.pos + 2) != Some(b"\\u") {
                                        return Err("missing low surrogate".to_string());
                                    }
                                    self.pos += 2;
                                    let low = self.parse_hex4()?;
                                    if !(0xDC00..=0xDFFF).contains(&low) {
                                        return Err("invalid low surrogate".to_string());
                                    }
                                    let combined =
                                        0x10000 + ((code - 0xD800) << 10) + (low - 0xDC00);
                                    let ch = char::from_u32(combined)
                                        .ok_or_else(|| "invalid unicode scalar".to_string())?;
                                    out.push(ch);
                                } else {
                                    let ch = char::from_u32(code)
                                        .ok_or_else(|| "invalid unicode scalar".to_string())?;
                                    out.push(ch);
                                }
                            }
                            _ => {
                                return Err(format!("invalid escape '\\{}'", esc as char));
                            }
                        }
                    }
                    b if b < 0x20 => {
                        return Err(format!("unescaped control byte 0x{:02x}", b));
                    }
                    b if b < 0x80 => out.push(b as char),
                    b => {
                        let len = if b & 0xE0 == 0xC0 {
                            2
                        } else if b & 0xF0 == 0xE0 {
                            3
                        } else if b & 0xF8 == 0xF0 {
                            4
                        } else {
                            return Err("invalid utf-8".to_string());
                        };
                        let end = start + len;
                        if end > self.bytes.len() {
                            return Err("truncated utf-8".to_string());
                        }
                        let s = std::str::from_utf8(&self.bytes[start..end])
                            .map_err(|_| "invalid utf-8".to_string())?;
                        out.push_str(s);
                        self.pos = end;
                    }
                }
            }
            Err("unterminated string".to_string())
        }

        fn parse_number(&mut self) -> Result<Json, String> {
            let start = self.pos;
            if self.peek() == Some(b'-') {
                self.pos += 1;
            }
            match self.peek() {
                Some(b'0') => self.pos += 1,
                Some(b'1'..=b'9') => {
                    while matches!(self.peek(), Some(b'0'..=b'9')) {
                        self.pos += 1;
                    }
                }
                _ => return Err(format!("invalid number at byte {}", start)),
            }
            if self.peek() == Some(b'.') {
                self.pos += 1;
                if !matches!(self.peek(), Some(b'0'..=b'9')) {
                    return Err(format!("invalid fraction at byte {}", start));
                }
                while matches!(self.peek(), Some(b'0'..=b'9')) {
                    self.pos += 1;
                }
            }
            if matches!(self.peek(), Some(b'e') | Some(b'E')) {
                self.pos += 1;
                if matches!(self.peek(), Some(b'+') | Some(b'-')) {
                    self.pos += 1;
                }
                if !matches!(self.peek(), Some(b'0'..=b'9')) {
                    return Err(format!("invalid exponent at byte {}", start));
                }
                while matches!(self.peek(), Some(b'0'..=b'9')) {
                    self.pos += 1;
                }
            }
            let text = std::str::from_utf8(&self.bytes[start..self.pos])
                .map_err(|_| "invalid utf-8".to_string())?;
            let n = text
                .parse::<f64>()
                .map_err(|_| format!("invalid number '{}'", text))?;
            Ok(Json::Number(n))
        }
    }

    #[test]
    fn mime_for_maps_known_extensions() {
        assert_eq!(
            mime_for(Path::new("app.js")),
            "text/javascript; charset=utf-8"
        );
        assert_eq!(
            mime_for(Path::new("app.mjs")),
            "text/javascript; charset=utf-8"
        );
        assert_eq!(mime_for(Path::new("core.wasm")), "application/wasm");
        assert_eq!(mime_for(Path::new("icon.svg")), "image/svg+xml");
        assert_eq!(
            mime_for(Path::new("manifest.webmanifest")),
            "application/manifest+json; charset=utf-8"
        );
        assert_eq!(mime_for(Path::new("font.woff2")), "font/woff2");
        assert_eq!(
            mime_for(Path::new("data.json")),
            "application/json; charset=utf-8"
        );
        assert_eq!(
            mime_for(Path::new("mystery.unknown")),
            "application/octet-stream"
        );
        assert_eq!(mime_for(Path::new("README")), "application/octet-stream");
    }

    #[test]
    fn health_json_contains_status_ok() {
        let body = health_json();
        assert!(
            body.contains("\"status\":\"ok\""),
            "health body missing status ok: {}",
            body
        );
        match Parser::new(&body).parse().expect("health JSON should parse") {
            Json::Object(entries) => {
                let status = entries.iter().find(|(k, _)| k == "status").map(|(_, v)| v);
                assert_eq!(status, Some(&Json::String("ok".to_string())));
                let sims = entries.iter().find(|(k, _)| k == "sims").map(|(_, v)| v);
                assert!(matches!(sims, Some(Json::Number(n)) if *n >= 76.0));
            }
            other => panic!("expected JSON object, got {:?}", other),
        }
    }

    #[test]
    fn api_sims_json_parses_and_has_at_least_76_entries() {
        let body = sims_json();
        match Parser::new(&body)
            .parse()
            .expect("api/sims JSON should parse")
        {
            Json::Array(entries) => {
                assert!(
                    entries.len() >= 76,
                    "expected >= 76 sims, got {}",
                    entries.len()
                );
                for (i, entry) in entries.iter().enumerate() {
                    assert!(
                        matches!(entry, Json::Object(_)),
                        "entry {} should be an object",
                        i
                    );
                }
            }
            other => panic!("expected JSON array, got {:?}", other),
        }
    }

    #[test]
    fn json_route_body_handles_known_routes() {
        assert!(json_route_body("api/sims").is_some());
        assert!(json_route_body("health").is_some());
        assert!(json_route_body("missing").is_none());
    }
}
