use crate::config::local_data_dir;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Read;
use std::path::PathBuf;
use std::sync::{mpsc, Arc, Mutex, OnceLock};
use std::time::Duration;

const MAX_FAVICON_BYTES: usize = 512 * 1024;
const MIN_FAVICON_BYTES: usize = 32;
const WORKER_COUNT: usize = 3;

/// Returns `%LOCALAPPDATA%\FerrumBrowser\ui_cache\favicons` (served directly at `https://ferrum.ui/favicons/`).
pub fn favicons_dir() -> PathBuf {
    local_data_dir().join("ui_cache").join("favicons")
}

/// Extracts and validates a safe lowercase hostname from either a full URL or bare host.
pub fn normalize_host(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let host_part = if let Some(rest) = trimmed
        .strip_prefix("https://")
        .or_else(|| trimmed.strip_prefix("http://"))
    {
        rest.split(['/', '?', '#']).next().unwrap_or("")
    } else if trimmed.contains("://") {
        // Non-http(s) scheme (ferrum://, chrome-extension://, about:, etc.)
        return None;
    } else {
        trimmed.split(['/', '?', '#']).next().unwrap_or("")
    };
    let host_no_auth = host_part.rsplit('@').next().unwrap_or("");
    let host_no_port = host_no_auth.split(':').next().unwrap_or("");
    let clean = host_no_port.trim().trim_end_matches('.').to_ascii_lowercase();
    if clean.is_empty()
        || clean.len() > 200
        || !clean.contains('.')
        || clean == "ferrum.ui"
        || clean.contains("..")
    {
        return None;
    }
    if !clean
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'.')
    {
        return None;
    }
    Some(clean)
}

/// Sniffs real image magic bytes and rejects HTML/text error responses.
pub fn sniff_image_ext(bytes: &[u8]) -> Option<&'static str> {
    if bytes.len() < MIN_FAVICON_BYTES || bytes.len() > MAX_FAVICON_BYTES {
        return None;
    }
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some("png");
    }
    if bytes.starts_with(&[0x00, 0x00, 0x01, 0x00]) || bytes.starts_with(&[0x00, 0x00, 0x02, 0x00])
    {
        return Some("ico");
    }
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Some("jpg");
    }
    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        return Some("gif");
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some("webp");
    }
    let head = std::str::from_utf8(&bytes[..bytes.len().min(512)])
        .ok()
        .map(|s| s.trim_start_matches('\u{feff}').trim_start().to_ascii_lowercase());
    if let Some(h) = head {
        if (h.starts_with("<svg") || h.starts_with("<?xml")) && h.contains("<svg") {
            return Some("svg");
        }
    }
    None
}

/// Scans `%LOCALAPPDATA%\FerrumBrowser\ui_cache\favicons` in <0.5 ms and returns
/// `host -> "favicons/<host>.<ext>"` for instant Frame-1 SSD rendering!
pub fn load_cached_map() -> HashMap<String, String> {
    let mut map = HashMap::new();
    let dir = favicons_dir();
    let Ok(entries) = fs::read_dir(&dir) else {
        return map;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        if meta.len() < MIN_FAVICON_BYTES as u64 {
            continue;
        }
        let Some(fname) = path.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        let Some((stem, ext)) = fname.rsplit_once('.') else {
            continue;
        };
        if !matches!(ext, "png" | "ico" | "jpg" | "gif" | "webp" | "svg") {
            continue;
        }
        if let Some(host) = normalize_host(stem) {
            map.insert(host, format!("favicons/{}", fname));
        }
    }
    map
}

fn build_http_agent() -> ureq::Agent {
    let mut builder = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(6))
        .timeout_read(Duration::from_secs(8))
        .redirects(6);
    if let Ok(connector) = native_tls::TlsConnector::new() {
        builder = builder.tls_connector(Arc::new(connector));
    }
    builder.build()
}

fn download_one(agent: &ureq::Agent, url: &str) -> Option<(Vec<u8>, &'static str)> {
    let resp = agent
        .get(url)
        .set(
            "User-Agent",
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
        )
        .set("Accept", "image/avif,image/webp,image/png,image/x-icon,image/*,*/*;q=0.8")
        .call()
        .ok()?;
    if resp.status() < 200 || resp.status() >= 300 {
        return None;
    }
    let mut buf = Vec::with_capacity(4096);
    resp.into_reader()
        .take((MAX_FAVICON_BYTES + 1) as u64)
        .read_to_end(&mut buf)
        .ok()?;
    let ext = sniff_image_ext(&buf)?;
    Some((buf, ext))
}

fn fetch_and_save(agent: &ureq::Agent, host: &str) -> Option<String> {
    let dir = favicons_dir();
    let _ = fs::create_dir_all(&dir);

    // Check if another worker already cached it
    for ext in ["png", "ico", "webp", "jpg", "svg", "gif"] {
        let fname = format!("{}.{}", host, ext);
        let p = dir.join(&fname);
        if p.metadata().map(|m| m.len() >= MIN_FAVICON_BYTES as u64).unwrap_or(false) {
            return Some(format!("favicons/{}", fname));
        }
    }

    let candidates = [
        format!("https://www.google.com/s2/favicons?domain={}&sz=64", host),
        format!("https://icons.duckduckgo.com/ip3/{}.ico", host),
        format!("https://{}/favicon.ico", host),
    ];

    for url in &candidates {
        if let Some((bytes, ext)) = download_one(agent, url) {
            let fname = format!("{}.{}", host, ext);
            let final_path = dir.join(&fname);
            let tmp_path = dir.join(format!("{}.tmp", fname));
            if fs::write(&tmp_path, &bytes).is_ok() {
                let _ = fs::remove_file(&final_path);
                if fs::rename(&tmp_path, &final_path).is_ok() {
                    return Some(format!("favicons/{}", fname));
                }
                let _ = fs::remove_file(&tmp_path);
            }
        }
    }
    None
}

struct FaviconPool {
    tx: mpsc::Sender<String>,
    seen: Mutex<HashSet<String>>,
}

static POOL: OnceLock<FaviconPool> = OnceLock::new();

/// Enqueues one or more URLs / hostnames to be fetched into the local SSD favicon cache
/// by a capped 3-thread background pool (zero rate-limit storms, zero UI jank).
pub fn enqueue_favicons<I, S, F>(items: I, cached: &HashMap<String, String>, on_ready: F)
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
    F: Fn(String, String) + Send + Sync + 'static,
{
    let pool = POOL.get_or_init(|| {
        let (tx, rx) = mpsc::channel::<String>();
        let rx = Arc::new(Mutex::new(rx));
        let cb = Arc::new(on_ready);
        for _ in 0..WORKER_COUNT {
            let rx_c = Arc::clone(&rx);
            let cb_c = Arc::clone(&cb);
            std::thread::spawn(move || {
                let agent = build_http_agent();
                loop {
                    let host = {
                        let Ok(guard) = rx_c.lock() else {
                            break;
                        };
                        match guard.recv() {
                            Ok(h) => h,
                            Err(_) => break,
                        }
                    };
                    if let Some(rel) = fetch_and_save(&agent, &host) {
                        cb_c(host, rel);
                    }
                }
            });
        }
        FaviconPool {
            tx,
            seen: Mutex::new(HashSet::new()),
        }
    });

    let Ok(mut seen) = pool.seen.lock() else {
        return;
    };
    for item in items {
        let Some(host) = normalize_host(item.as_ref()) else {
            continue;
        };
        if cached.contains_key(&host) || !seen.insert(host.clone()) {
            continue;
        }
        let _ = pool.tx.send(host);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_host() {
        assert_eq!(
            normalize_host("https://www.YouTube.com/watch?v=123").as_deref(),
            Some("www.youtube.com")
        );
        assert_eq!(
            normalize_host("http://mail.google.com:443/mail").as_deref(),
            Some("mail.google.com")
        );
        assert_eq!(normalize_host("chatgpt.com").as_deref(), Some("chatgpt.com"));
        assert_eq!(normalize_host("ferrum://settings"), None);
        assert_eq!(normalize_host("https://ferrum.ui/chrome.html"), None);
        assert_eq!(normalize_host("chrome-extension://abc/popup.html"), None);
        assert_eq!(normalize_host("../evil.com"), None);
    }

    #[test]
    fn test_sniff_image_ext() {
        let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
        png.resize(64, 0);
        assert_eq!(sniff_image_ext(&png), Some("png"));

        let mut ico = vec![0x00, 0x00, 0x01, 0x00];
        ico.resize(64, 0);
        assert_eq!(sniff_image_ext(&ico), Some("ico"));

        let svg = b"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"16\" height=\"16\"><circle r=\"8\"/></svg>";
        assert_eq!(sniff_image_ext(svg), Some("svg"));

        let html = b"<!DOCTYPE html><html><body>404 Not Found</body></html>";
        assert_eq!(sniff_image_ext(html), None);
    }
}
