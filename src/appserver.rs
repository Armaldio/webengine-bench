//! Serves the game (an `app/` folder with an index.html) to Servo over a loopback HTTP server.
//!
//! Why HTTP and not file://: web games need a real origin (fetch / XHR, ES modules, IndexedDB, service workers, media
//! range requests) and file:// breaks most of it. The server only listens on 127.0.0.1, on a random port.
//!
//! The content comes from, in order: `--app DIR`, an `app/` folder next to the executable or in the working directory,
//! or (cargo feature `embed`) the `app/` folder baked into the binary at build time.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[cfg(feature = "embed")]
#[derive(rust_embed::RustEmbed)]
#[folder = "app/"]
struct Embedded;

pub enum Source {
    Dir(PathBuf),
    #[cfg(feature = "embed")]
    Embedded,
}

impl Source {
    /// `--app DIR` if given, else `app/` next to the executable, else `./app`, else the embedded copy.
    pub fn locate(explicit: Option<PathBuf>) -> Option<Source> {
        if let Some(d) = explicit {
            return d.join("index.html").is_file().then_some(Source::Dir(d));
        }
        let mut cands = vec![];
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() { cands.push(dir.join("app")); }
        }
        cands.push(PathBuf::from("app"));
        if let Some(d) = cands.into_iter().find(|d| d.join("index.html").is_file()) {
            return Some(Source::Dir(d));
        }
        #[cfg(feature = "embed")]
        if Embedded::get("index.html").is_some() { return Some(Source::Embedded); }
        None
    }

    fn read(&self, rel: &str) -> Option<Vec<u8>> {
        match self {
            Source::Dir(root) => {
                let p = root.join(rel);
                // stay inside the app folder (no `..`, no symlink escape)
                let (rp, rr) = (p.canonicalize().ok()?, root.canonicalize().ok()?);
                if !rp.starts_with(&rr) || !rp.is_file() { return None; }
                std::fs::read(rp).ok()
            }
            #[cfg(feature = "embed")]
            Source::Embedded => Embedded::get(rel).map(|f| f.data.into_owned()),
        }
    }
}

fn mime(path: &str) -> &'static str {
    match Path::new(path).extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase().as_str() {
        "html" | "htm" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" | "map" => "application/json",
        "wasm" => "application/wasm",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "svg" => "image/svg+xml",
        "ico" => "image/x-icon",
        "mp3" => "audio/mpeg",
        "ogg" | "oga" => "audio/ogg",
        "wav" => "audio/wav",
        "m4a" | "aac" => "audio/mp4",
        "webm" => "video/webm",
        "mp4" => "video/mp4",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "txt" => "text/plain; charset=utf-8",
        "xml" => "application/xml",
        _ => "application/octet-stream",
    }
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) { out.push(v); i += 3; continue; }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn respond(mut s: TcpStream, src: &Source) {
    let _ = s.set_read_timeout(Some(std::time::Duration::from_secs(10)));
    let mut buf = Vec::new();
    let mut chunk = [0u8; 2048];
    while !buf.windows(4).any(|w| w == b"\r\n\r\n") && buf.len() < 16384 {
        match s.read(&mut chunk) { Ok(0) | Err(_) => break, Ok(n) => buf.extend_from_slice(&chunk[..n]) }
    }
    let head = String::from_utf8_lossy(&buf).into_owned();
    let mut lines = head.lines();
    let mut parts = lines.next().unwrap_or("").split_whitespace();
    let (method, target) = (parts.next().unwrap_or(""), parts.next().unwrap_or("/"));
    let range = lines.find_map(|l| l.to_ascii_lowercase().strip_prefix("range: bytes=").map(str::to_string));
    if method != "GET" && method != "HEAD" {
        let _ = s.write_all(b"HTTP/1.1 405 Method Not Allowed\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        return;
    }
    let path = percent_decode(target.split(['?', '#']).next().unwrap_or("/"));
    let mut rel = path.trim_start_matches('/').to_string();
    if rel.is_empty() || rel.ends_with('/') { rel.push_str("index.html"); }
    let Some(body) = src.read(&rel) else {
        let _ = s.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 9\r\nConnection: close\r\n\r\nNot found");
        return;
    };
    let total = body.len();
    let (status, slice, extra) = match range.as_deref().and_then(|r| r.split_once('-')) {
        Some((a, b)) => {
            let start: usize = a.trim().parse().unwrap_or(0);
            let end: usize = b.trim().parse().ok().map(|e: usize| e.min(total.saturating_sub(1))).unwrap_or(total.saturating_sub(1));
            if start <= end && start < total {
                ("206 Partial Content", &body[start..=end], format!("Content-Range: bytes {start}-{end}/{total}\r\n"))
            } else {
                ("200 OK", &body[..], String::new())
            }
        }
        None => ("200 OK", &body[..], String::new()),
    };
    let hdr = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {}\r\nContent-Length: {}\r\nAccept-Ranges: bytes\r\n{extra}Cache-Control: no-cache\r\nConnection: close\r\n\r\n",
        mime(&rel), slice.len()
    );
    let _ = s.write_all(hdr.as_bytes());
    if method == "GET" { let _ = s.write_all(slice); }
}

/// Start the server on a free loopback port; returns the game's URL.
pub fn serve(src: Source) -> std::io::Result<String> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let src = Arc::new(src);
    std::thread::Builder::new().name("app-server".into()).spawn(move || {
        for conn in listener.incoming().flatten() {
            let src = src.clone();
            std::thread::spawn(move || respond(conn, &src));
        }
    })?;
    Ok(format!("http://127.0.0.1:{port}/index.html"))
}
