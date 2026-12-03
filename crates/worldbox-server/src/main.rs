use std::env;
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};
use std::thread;
use std::time::Duration;

fn main() {
    let port: u16 = env::var("PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(8080);

    let llama_addr = env::var("LLAMA_ADDR").unwrap_or_else(|_| "127.0.0.1:8081".to_string());

    let root = env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("web"));

    let root = fs::canonicalize(&root).unwrap_or_else(|e| {
        eprintln!("Failed to locate static directory {:?}: {}", root, e);
        std::process::exit(1);
    });

    let addr = format!("0.0.0.0:{}", port);
    let listener = TcpListener::bind(&addr).unwrap_or_else(|e| {
        eprintln!("Failed to bind {}: {}", addr, e);
        std::process::exit(1);
    });

    println!(
        "WorldBox (Bevy WASM + Local LLM) Rust Server listening on http://0.0.0.0:{}",
        port
    );
    println!("Serving static directory: {}", root.display());
    println!("Proxying /api/chat -> local llama-server at {}", llama_addr);

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let root = root.clone();
                let llama_addr = llama_addr.clone();
                thread::spawn(move || handle_client(stream, &root, &llama_addr));
            }
            Err(err) => eprintln!("Connection error: {}", err),
        }
    }
}

fn handle_client(mut stream: TcpStream, root: &Path, llama_addr: &str) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let mut raw = Vec::with_capacity(4096);
    let mut buf = [0u8; 4096];

    // Read until HTTP headers end (\r\n\r\n)
    let header_end = loop {
        match stream.read(&mut buf) {
            Ok(0) | Err(_) => return,
            Ok(n) => {
                raw.extend_from_slice(&buf[..n]);
                if let Some(pos) = find_subslice(&raw, b"\r\n\r\n") {
                    break pos;
                }
                if raw.len() > 32_768 {
                    return;
                }
            }
        }
    };

    let header_str = String::from_utf8_lossy(&raw[..header_end]).into_owned();
    let mut lines = header_str.lines();
    let request_line = lines.next().unwrap_or("");
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let raw_target = parts.next().unwrap_or("/");
    let path_only = raw_target.split('?').next().unwrap_or("/");

    let mut accepts_gzip = false;
    let mut content_length: usize = 0;
    for line in lines {
        let lower = line.to_ascii_lowercase();
        if lower.starts_with("accept-encoding:") && lower.contains("gzip") {
            accepts_gzip = true;
        } else if let Some(rest) = lower.strip_prefix("content-length:") {
            content_length = rest.trim().parse().unwrap_or(0).min(16_384);
        }
    }

    // Handle POST /api/chat & /api/build_decision -> local llama-server (Qwen2.5-0.5B-Instruct)
    if method == "POST" && (path_only == "/api/chat" || path_only == "/api/build_decision") {
        let body_start = header_end + 4;
        while raw.len() < body_start + content_length {
            match stream.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => raw.extend_from_slice(&buf[..n]),
            }
        }
        let body_bytes = &raw[body_start..raw.len().min(body_start + content_length)];
        let req_json = String::from_utf8_lossy(body_bytes);
        let reply = if path_only == "/api/build_decision" {
            generate_build_decision(&req_json, llama_addr)
        } else {
            generate_civilian_sentence(&req_json, llama_addr)
        };
        write_response(
            &mut stream,
            "200 OK",
            "text/plain; charset=utf-8",
            None,
            reply.as_bytes(),
            false,
        );
        return;
    }

    if method != "GET" && method != "HEAD" {
        write_response(
            &mut stream,
            "405 Method Not Allowed",
            "text/plain",
            None,
            b"Method Not Allowed",
            method == "HEAD",
        );
        return;
    }

    let rel = if path_only == "/" {
        "index.html"
    } else {
        path_only.trim_start_matches('/')
    };

    let mut safe_path = root.to_path_buf();
    for comp in Path::new(rel).components() {
        match comp {
            Component::Normal(seg) => safe_path.push(seg),
            _ => {
                write_response(
                    &mut stream,
                    "403 Forbidden",
                    "text/plain",
                    None,
                    b"Forbidden",
                    method == "HEAD",
                );
                return;
            }
        }
    }

    let mime = content_type(&safe_path);

    if accepts_gzip {
        let mut gz_os = safe_path.as_os_str().to_os_string();
        gz_os.push(".gz");
        let gz_path = PathBuf::from(gz_os);
        if let Ok(body) = fs::read(&gz_path) {
            write_response(
                &mut stream,
                "200 OK",
                mime,
                Some("gzip"),
                &body,
                method == "HEAD",
            );
            return;
        }
    }

    match fs::read(&safe_path) {
        Ok(body) => {
            write_response(&mut stream, "200 OK", mime, None, &body, method == "HEAD");
        }
        Err(_) => {
            write_response(
                &mut stream,
                "404 Not Found",
                "text/plain",
                None,
                b"Not Found",
                method == "HEAD",
            );
        }
    }
}

/// Calls local llama-server (Qwen2.5-0.5B-Instruct) to generate ONE casual in-character sentence.
fn generate_civilian_sentence(req_json: &str, llama_addr: &str) -> String {
    let race = extract_json_str(req_json, "race").unwrap_or_else(|| "Human".into());
    let listener = extract_json_str(req_json, "listener").unwrap_or_else(|| "friend".into());
    let kingdom = extract_json_str(req_json, "kingdom").unwrap_or_else(|| "the village".into());
    let topic = extract_json_str(req_json, "topic").unwrap_or_else(|| "village life".into());
    let war = req_json.contains("\"war\":true");
    let fire = req_json.contains("\"fire\":true");

    let situation = if fire {
        "fire burning nearby"
    } else if war {
        "kingdom at war"
    } else {
        "peaceful day"
    };

    let sys = "Reply with ONLY one short casual sentence (5 to 10 words) spoken directly by a villager to their friend. First-person speech only, no quotes, no narration.";
    let user_prompt = format!(
        "Race: {}. Town: {}. Friend: {}. Topic: {}. Mood: {}.",
        race, kingdom, listener, topic, situation
    );

    let payload = format!(
        "{{\"model\":\"qwen\",\"max_tokens\":22,\"temperature\":0.85,\"stop\":[\"\\n\"],\"messages\":[\
         {{\"role\":\"system\",\"content\":\"{}\"}},\
         {{\"role\":\"user\",\"content\":\"Race: Human. Town: Valoria. Friend: Mira. Topic: the harvest and food. Mood: peaceful day.\"}},\
         {{\"role\":\"assistant\",\"content\":\"Hey Mira, the wheat harvest looks great today!\"}},\
         {{\"role\":\"user\",\"content\":\"Race: Orc. Town: Ironfang. Friend: Zug. Topic: war against rivals. Mood: kingdom at war.\"}},\
         {{\"role\":\"assistant\",\"content\":\"Grab your axe Zug, the enemy is close!\"}},\
         {{\"role\":\"user\",\"content\":\"Race: Elf. Town: Eldergrove. Friend: Faye. Topic: fire nearby. Mood: fire burning nearby.\"}},\
         {{\"role\":\"assistant\",\"content\":\"Quick Faye, fetch water before the woods burn!\"}},\
         {{\"role\":\"user\",\"content\":\"{}\"}}\
         ]}}",
        escape_json(sys),
        escape_json(&user_prompt)
    );

    if let Some(raw_reply) = call_llama_server(llama_addr, &payload) {
        let cleaned = sanitize_one_sentence(&raw_reply);
        if !cleaned.is_empty() {
            return cleaned;
        }
    }

    if fire {
        format!("Quick {}, grab water before the fire spreads!", listener)
    } else if war {
        format!("Stay sharp {}, our warriors march for {}!", listener, kingdom)
    } else {
        format!("Good day {}, {} looks peaceful today.", listener, kingdom)
    }
}

/// Calls local llama-server (Qwen2.5-0.5B-Instruct) for a community building decision: "KEY\treason".
fn generate_build_decision(req_json: &str, llama_addr: &str) -> String {
    let kingdom = extract_json_str(req_json, "kingdom").unwrap_or_else(|| "Village".into());
    let race = extract_json_str(req_json, "race").unwrap_or_else(|| "Human".into());
    let war = req_json.contains("\"war\":true");
    let status = if war { "AT WAR" } else { "peaceful" };

    let sys = "You advise a fantasy kingdom what ONE building to construct next. Choose ONLY from: RANGERS_HIDEOUT, MUSKETEER_GARRISON, HOLY_ORDER, BARBARIAN_HALL, ARCANE_WIZARD, SORCERER_MAGE, BIG_BERTHA, TESLA_X104, ARCHER_TOWER, BARRACKS, WIZARD_TOWER, CANNON_TOWER, STONE_WALL, HEALING_SHRINE, FORGE, HOUSE. Reply strictly as KEY | 3-word reason.";
    let user_prompt = format!(
        "Town: {} ({}), Status: {}, Stats: {}",
        kingdom, race, status, req_json
    );

    let payload = format!(
        "{{\"model\":\"qwen\",\"max_tokens\":20,\"temperature\":0.75,\"stop\":[\"\\n\"],\"messages\":[\
         {{\"role\":\"system\",\"content\":\"{}\"}},\
         {{\"role\":\"user\",\"content\":\"Town: Valoria (Human), Status: AT WAR\"}},\
         {{\"role\":\"assistant\",\"content\":\"TESLA_X104 | shock incoming raiders\"}},\
         {{\"role\":\"user\",\"content\":\"{}\"}}\
         ]}}",
        escape_json(sys),
        escape_json(&user_prompt)
    );

    let keys = [
        "RANGERS_HIDEOUT",
        "MUSKETEER_GARRISON",
        "HOLY_ORDER",
        "BARBARIAN_HALL",
        "ARCANE_WIZARD",
        "SORCERER_MAGE",
        "BIG_BERTHA",
        "TESLA_X104",
        "ARCHER_TOWER",
        "BARRACKS",
        "WIZARD_TOWER",
        "CANNON_TOWER",
        "STONE_WALL",
        "HEALING_SHRINE",
        "FORGE",
        "HOUSE",
    ];

    if let Some(raw_reply) = call_llama_server(llama_addr, &payload) {
        let upper = raw_reply.to_ascii_uppercase().replace([' ', '-'], "_");
        if let Some(&chosen) = keys.iter().find(|&&k| upper.contains(k)) {
            let reason = raw_reply
                .split_once('|')
                .map(|(_, r)| r.replace(['\n', '\r', '\t', '"'], " ").trim().to_string())
                .filter(|r| r.len() >= 4)
                .unwrap_or_else(|| {
                    if war {
                        "bolster warfront".to_string()
                    } else {
                        "strengthen community".to_string()
                    }
                });
            return format!("{}\t{}", chosen, reason);
        }
    }

    if war {
        match race.as_str() {
            "Orc" => "BARBARIAN_HALL\thurl axes at foes".to_string(),
            "Elf" => "RANGERS_HIDEOUT\tsnare forest invaders".to_string(),
            "Dwarf" => "BIG_BERTHA\tblast enemy lines".to_string(),
            _ => "MUSKETEER_GARRISON\tsnipe advancing foes".to_string(),
        }
    } else {
        "HOLY_ORDER\ttrain town guardians".to_string()
    }
}

fn call_llama_server(addr: &str, json_body: &str) -> Option<String> {
    let mut stream = TcpStream::connect(addr).ok()?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(12)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));

    let req = format!(
        "POST /v1/chat/completions HTTP/1.1\r\nHost: {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        addr,
        json_body.len(),
        json_body
    );
    stream.write_all(req.as_bytes()).ok()?;

    let mut resp = Vec::with_capacity(4096);
    let _ = stream.read_to_end(&mut resp);
    let body_start = find_subslice(&resp, b"\r\n\r\n")? + 4;
    let body_str = String::from_utf8_lossy(&resp[body_start..]);
    extract_json_str(&body_str, "content")
}

/// Enforces strictly ONE clean spoken sentence (no quotes, no markdown, max 88 chars).
fn sanitize_one_sentence(raw: &str) -> String {
    let mut s = raw
        .replace('\n', " ")
        .replace('\r', " ")
        .replace('"', "")
        .replace('*', "")
        .trim()
        .to_string();

    // Strip leading "Name: " if model echoed a speaker prefix
    if let Some(colon) = s.find(':') {
        if colon < 18 {
            s = s[colon + 1..].trim().to_string();
        }
    }

    // Keep strictly the first sentence ending in '.', '!', or '?'
    let mut end_idx = None;
    for (i, ch) in s.char_indices() {
        if matches!(ch, '.' | '!' | '?') && i >= 6 {
            end_idx = Some(i + ch.len_utf8());
            break;
        }
    }
    if let Some(end) = end_idx {
        s.truncate(end);
    }

    if s.len() > 88 {
        let cut = s[..85].rfind(' ').unwrap_or(85);
        s.truncate(cut);
        s.push('.');
    } else if !s.is_empty() && !s.ends_with(['.', '!', '?']) {
        s.push('.');
    }

    s
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => {}
            c => out.push(c),
        }
    }
    out
}

/// Minimal zero-dependency JSON string field extractor (handles escaped quotes & unicode).
fn extract_json_str(json: &str, key: &str) -> Option<String> {
    let pattern = format!("\"{}\"", key);
    let mut search_from = 0;
    while let Some(pos) = json[search_from..].find(&pattern) {
        let after_key = search_from + pos + pattern.len();
        let rest = json[after_key..].trim_start();
        if let Some(after_colon) = rest.strip_prefix(':') {
            let val_rest = after_colon.trim_start();
            if let Some(mut chars) = val_rest.strip_prefix('"').map(|s| s.chars()) {
                let mut out = String::new();
                while let Some(ch) = chars.next() {
                    if ch == '"' {
                        return Some(out);
                    }
                    if ch == '\\' {
                        match chars.next()? {
                            '"' => out.push('"'),
                            '\\' => out.push('\\'),
                            'n' => out.push(' '),
                            't' => out.push(' '),
                            'r' => {}
                            'u' => {
                                let hex: String = chars.by_ref().take(4).collect();
                                if let Ok(code) = u32::from_str_radix(&hex, 16) {
                                    if let Some(uc) = char::from_u32(code) {
                                        out.push(uc);
                                    }
                                }
                            }
                            other => out.push(other),
                        }
                    } else {
                        out.push(ch);
                    }
                }
            }
        }
        search_from = after_key;
    }
    None
}

fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" | "mjs" => "application/javascript; charset=utf-8",
        "wasm" => "application/wasm",
        "json" => "application/json; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "ico" => "image/x-icon",
        _ => "application/octet-stream",
    }
}

fn write_response(
    stream: &mut TcpStream,
    status: &str,
    mime: &str,
    encoding: Option<&str>,
    body: &[u8],
    head_only: bool,
) {
    let enc_header = match encoding {
        Some(enc) => format!("Content-Encoding: {}\r\nVary: Accept-Encoding\r\n", enc),
        None => String::new(),
    };
    let header = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\n{}Content-Length: {}\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n",
        status,
        mime,
        enc_header,
        body.len()
    );
    let _ = stream.write_all(header.as_bytes());
    if !head_only {
        let _ = stream.write_all(body);
    }
}
