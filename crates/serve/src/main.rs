//! Serves the built game on this computer only. Standard library, nothing else.
//!
//! `otherwake-serve [folder] [--port N] [--no-open]`

use std::fs;
use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::time::Duration;

fn mime(p: &Path) -> &'static str {
    match p.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "wasm" => "application/wasm",
        "json" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "mp3" => "audio/mpeg",
        _ => "application/octet-stream",
    }
}

/// Maps a request path to a file inside `root`, or nothing if it points elsewhere.
fn resolve(root: &Path, url: &str) -> Option<PathBuf> {
    let path = url.split(['?', '#']).next().unwrap_or("/").trim_start_matches('/');
    let rel = Path::new(if path.is_empty() { "index.html" } else { path });
    rel.components().all(|c| matches!(c, Component::Normal(_))).then(|| root.join(rel))
}

fn answer(mut s: TcpStream, root: &Path) -> std::io::Result<()> {
    let mut first = String::new();
    let mut r = BufReader::new(s.try_clone()?.take(16 * 1024));
    r.read_line(&mut first)?;
    loop {
        let mut line = String::new();
        if r.read_line(&mut line)? == 0 || line == "\r\n" || line == "\n" {
            break;
        }
    }
    let mut parts = first.split_whitespace();
    let (method, url) = (parts.next().unwrap_or(""), parts.next().unwrap_or("/"));
    let (status, kind, body) = match (method, resolve(root, url)) {
        ("GET" | "HEAD", Some(p)) => match fs::read(&p) {
            Ok(b) => ("200 OK", mime(&p), b),
            Err(_) => ("404 Not Found", "text/plain", b"Not found".to_vec()),
        },
        ("GET" | "HEAD", None) => ("403 Forbidden", "text/plain", b"Forbidden".to_vec()),
        _ => ("405 Method Not Allowed", "text/plain", b"Only GET".to_vec()),
    };
    write!(s, "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n", body.len())?;
    if method != "HEAD" {
        s.write_all(&body)?;
    }
    // Says goodbye first and hangs up when the other side has, so that nothing gets lost on the way.
    s.shutdown(Shutdown::Write)?;
    s.set_read_timeout(Some(Duration::from_secs(2)))?;
    std::io::copy(&mut r, &mut std::io::sink())?;
    Ok(())
}

/// Listens at `port`, for this computer only. Browsers try `localhost` with IPv6 first, so both kinds answer.
fn listen(port: u16) -> Option<Vec<TcpListener>> {
    let mut all = vec![TcpListener::bind(("127.0.0.1", port)).ok()?];
    match TcpListener::bind(("::1", port)) {
        Ok(l) => all.push(l),
        // Somebody else lives there, and the browser would go to them.
        Err(e) if e.kind() == ErrorKind::AddrInUse => return None,
        Err(_) => {}
    }
    Some(all)
}

fn open_browser(url: &str) {
    let _ = if cfg!(windows) {
        Command::new("cmd").args(["/C", "start", "", url]).spawn()
    } else if cfg!(target_os = "macos") {
        Command::new("open").arg(url).spawn()
    } else {
        Command::new("xdg-open").arg(url).spawn()
    };
}

/// Whether this very game answers at `port`.
fn already_there(port: u16) -> bool {
    let wait = Duration::from_millis(400);
    let Ok(mut s) = TcpStream::connect_timeout(&SocketAddr::from(([127, 0, 0, 1], port)), wait) else { return false };
    let _ = s.set_read_timeout(Some(wait));
    let mut page = String::new();
    let asked = s.write_all(b"GET / HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n");
    let _ = s.take(64 * 1024).read_to_string(&mut page);
    asked.is_ok() && page.contains("<title>Otherwake")
}

fn main() {
    let mut root = PathBuf::from("dist");
    let (mut port, mut open) = (8717u16, true);
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--port" => port = args.next().and_then(|v| v.parse().ok()).expect("--port needs a number"),
            "--no-open" => open = false,
            _ => root = PathBuf::from(a),
        }
    }
    if !root.join("index.html").exists() {
        eprintln!("There is no game in '{}'. Build it first: README.md says how.", root.display());
        std::process::exit(1);
    }
    // Started twice? Then the game is there already, along with the saves of that address.
    if already_there(port) {
        let url = format!("http://localhost:{port}/");
        println!("Otherwake is already running at {url}");
        if open {
            open_browser(&url);
        }
        return;
    }
    let (port, doors) = (port..port.saturating_add(20)).find_map(|p| Some((p, listen(p)?))).expect("no free port");
    let url = format!("http://localhost:{port}/");
    println!("Otherwake is running at {url}\nPress Ctrl+C here to stop it.");
    if open {
        open_browser(&url);
    }
    let waiting: Vec<_> = doors
        .into_iter()
        .map(|door| {
            let root = root.clone();
            std::thread::spawn(move || {
                for s in door.incoming().flatten() {
                    let root = root.clone();
                    std::thread::spawn(move || {
                        let _ = answer(s, &root);
                    });
                }
            })
        })
        .collect();
    waiting.into_iter().for_each(|t| {
        let _ = t.join();
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A whole file arrives, over IPv4 and over IPv6.
    #[test]
    fn hands_over_whole_files() {
        let dir = std::env::temp_dir().join(format!("otherwake-serve-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let body: Vec<u8> = (0..3_000_000u32).map(|i| i as u8).collect();
        fs::write(dir.join("big.wasm"), &body).unwrap();
        let doors = (20_000..20_200).find_map(listen).expect("a free port");
        let many = doors.len();
        for door in doors {
            let (at, root) = (door.local_addr().unwrap(), dir.clone());
            std::thread::spawn(move || door.incoming().flatten().take(20).for_each(|s| drop(answer(s, &root))));
            for _ in 0..20 {
                let mut s = TcpStream::connect(at).unwrap();
                s.write_all(b"GET /big.wasm HTTP/1.1\r\nHost: localhost\r\n\r\n").unwrap();
                let mut all = Vec::new();
                s.read_to_end(&mut all).unwrap();
                assert!(all.starts_with(b"HTTP/1.1 200 OK") && all.ends_with(&body[body.len() - 1000..]), "{at}");
                assert!(all.len() > body.len());
            }
        }
        assert!(many >= 1);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn stays_inside_the_folder() {
        let r = Path::new("dist");
        assert_eq!(resolve(r, "/"), Some(r.join("index.html")));
        assert_eq!(resolve(r, "/a/b.js?x=1"), Some(r.join("a/b.js")));
        for bad in ["/../Cargo.toml", "/a/../../x", "/C:/Windows/win.ini", "//server/share"] {
            let p = resolve(r, bad);
            assert!(p.is_none() || p.unwrap().starts_with(r), "{bad}");
        }
        assert_eq!(resolve(r, "/../Cargo.toml"), None);
    }
}
