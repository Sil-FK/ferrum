use crate::extensions::ExtensionManager;
use crate::storage::{Bookmark, BrowserStorage, HistoryEntry};
use chrono::Utc;
use serde::Serialize;
use serde_json::Value;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize)]
pub struct DetectedBrowser {
    pub id: String,
    pub name: String,
    pub profile_dir: String,
    pub bookmarks_count: usize,
    pub has_history: bool,
    pub extensions_count: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct ImportSummary {
    pub browser_name: String,
    pub bookmarks_added: usize,
    pub history_added: usize,
    pub extensions_added: usize,
}

struct BrowserCandidate {
    id: &'static str,
    name: &'static str,
    base_dir: PathBuf,
    multi_profile: bool,
}

fn browser_candidates() -> Vec<BrowserCandidate> {
    let mut out = Vec::new();
    if let Some(local) = dirs::data_local_dir() {
        out.push(BrowserCandidate {
            id: "chrome",
            name: "Google Chrome",
            base_dir: local.join("Google").join("Chrome").join("User Data"),
            multi_profile: true,
        });
        out.push(BrowserCandidate {
            id: "edge",
            name: "Microsoft Edge",
            base_dir: local.join("Microsoft").join("Edge").join("User Data"),
            multi_profile: true,
        });
        out.push(BrowserCandidate {
            id: "brave",
            name: "Brave Browser",
            base_dir: local
                .join("BraveSoftware")
                .join("Brave-Browser")
                .join("User Data"),
            multi_profile: true,
        });
        out.push(BrowserCandidate {
            id: "vivaldi",
            name: "Vivaldi",
            base_dir: local.join("Vivaldi").join("User Data"),
            multi_profile: true,
        });
    }
    if let Some(roaming) = dirs::config_dir() {
        out.push(BrowserCandidate {
            id: "opera",
            name: "Opera",
            base_dir: roaming.join("Opera Software").join("Opera Stable"),
            multi_profile: false,
        });
        out.push(BrowserCandidate {
            id: "operagx",
            name: "Opera GX",
            base_dir: roaming.join("Opera Software").join("Opera GX Stable"),
            multi_profile: false,
        });
    }
    out
}

/// Finds the best populated profile folder (`Default`, `Profile 1`..`Profile 5`) for a Chromium browser.
fn find_best_profile(base: &Path, multi_profile: bool) -> Option<PathBuf> {
    if !base.exists() {
        return None;
    }
    if !multi_profile {
        return Some(base.to_path_buf());
    }
    let candidates = [
        "Default",
        "Profile 1",
        "Profile 2",
        "Profile 3",
        "Profile 4",
        "Profile 5",
    ];
    let mut best: Option<(usize, PathBuf)> = None;
    for name in candidates {
        let p = base.join(name);
        if !p.is_dir() {
            continue;
        }
        let mut score = 0usize;
        let bm_cnt = count_bookmarks_in_profile(&p);
        if bm_cnt > 0 {
            score += 4 + bm_cnt.min(100);
        }
        if p.join("History").exists() {
            score += 2;
        }
        if p.join("Extensions").is_dir() {
            score += 2 + count_extensions_dir(&p.join("Extensions")).min(20);
        }
        if score > 0 && best.as_ref().map(|(s, _)| score > *s).unwrap_or(true) {
            best = Some((score, p));
        }
    }
    best.map(|(_, p)| p)
}

pub fn detect_browsers() -> Vec<DetectedBrowser> {
    let mut found = Vec::new();
    for c in browser_candidates() {
        if let Some(prof) = find_best_profile(&c.base_dir, c.multi_profile) {
            let bm_count = count_bookmarks_in_profile(&prof);
            let has_history = prof.join("History").exists();
            let ext_count = count_extensions_dir(&prof.join("Extensions"));
            if bm_count > 0 || has_history || ext_count > 0 {
                found.push(DetectedBrowser {
                    id: c.id.to_string(),
                    name: c.name.to_string(),
                    profile_dir: prof.to_string_lossy().to_string(),
                    bookmarks_count: bm_count,
                    has_history,
                    extensions_count: ext_count,
                });
            }
        }
    }
    found
}

/// Reads BOTH local `Bookmarks` AND Google-Account-synced `AccountBookmarks` (Chrome 126+ / 2025-2026!),
/// plus `.bak` fallbacks if primary files are absent or empty.
fn collect_profile_bookmarks(profile_dir: &Path) -> Vec<RawBookmark> {
    let mut all = Vec::new();
    let mut seen_urls = HashSet::new();

    for (primary, backup) in [
        ("AccountBookmarks", "AccountBookmarks.bak"),
        ("Bookmarks", "Bookmarks.bak"),
    ] {
        let primary_path = profile_dir.join(primary);
        let chosen = if fs::metadata(&primary_path).map(|m| m.len() > 20).unwrap_or(false) {
            primary_path
        } else {
            profile_dir.join(backup)
        };
        if let Ok(raw) = fs::read_to_string(&chosen) {
            if let Ok(json) = serde_json::from_str::<Value>(raw.trim_start_matches('\u{feff}')) {
                let mut items = Vec::new();
                collect_chromium_bookmarks(&json, &mut items);
                for it in items {
                    let key = it.url.to_lowercase();
                    if seen_urls.insert(key) {
                        all.push(it);
                    }
                }
            }
        }
    }
    all
}

fn count_bookmarks_in_profile(profile_dir: &Path) -> usize {
    collect_profile_bookmarks(profile_dir).len()
}

fn count_extensions_dir(ext_root: &Path) -> usize {
    let Ok(entries) = fs::read_dir(ext_root) else {
        return 0;
    };
    let mut count = 0usize;
    for e in entries.flatten() {
        let p = e.path();
        if !p.is_dir() {
            continue;
        }
        if let Ok(vers) = fs::read_dir(&p) {
            if vers
                .flatten()
                .any(|v| v.path().is_dir() && v.path().join("manifest.json").exists())
            {
                count += 1;
            }
        }
    }
    count
}

#[derive(Debug, Clone)]
struct RawBookmark {
    title: String,
    url: String,
    folder: String,
    on_bar: bool,
}

fn walk_bm_node(node: &Value, folder: &str, on_bar: bool, out: &mut Vec<RawBookmark>) {
    let kind = node.get("type").and_then(|v| v.as_str()).unwrap_or("");
    if kind == "url" {
        if let Some(url) = node.get("url").and_then(|v| v.as_str()) {
            if url.starts_with("http://") || url.starts_with("https://") {
                let title = node
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or(url)
                    .trim()
                    .to_string();
                out.push(RawBookmark {
                    title: if title.is_empty() {
                        url.to_string()
                    } else {
                        title
                    },
                    url: url.to_string(),
                    folder: folder.to_string(),
                    on_bar,
                });
            }
        }
    } else if let Some(children) = node.get("children").and_then(|v| v.as_array()) {
        let next_folder = node
            .get("name")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or(folder);
        for child in children {
            walk_bm_node(child, next_folder, on_bar, out);
        }
    }
}

fn collect_chromium_bookmarks(json: &Value, out: &mut Vec<RawBookmark>) {
    let Some(roots) = json.get("roots").and_then(|v| v.as_object()) else {
        return;
    };
    if let Some(bar) = roots.get("bookmark_bar") {
        walk_bm_node(bar, "Barre", true, out);
    }
    if let Some(other) = roots.get("other") {
        walk_bm_node(other, "Autres favoris", false, out);
    }
    if let Some(synced) = roots.get("synced") {
        walk_bm_node(synced, "Mobile", false, out);
    }
}

pub fn import_bookmarks_from_profile(profile_dir: &Path, storage: &mut BrowserStorage) -> usize {
    let parsed = collect_profile_bookmarks(profile_dir);
    if parsed.is_empty() {
        return 0;
    }

    let mut existing: HashSet<String> = storage
        .bookmarks
        .iter()
        .map(|b| b.url.to_lowercase())
        .collect();

    let mut added = 0usize;
    let now = Utc::now().to_rfc3339();

    for item in parsed {
        let key = item.url.to_lowercase();
        if existing.contains(&key) {
            continue;
        }
        existing.insert(key);
        storage.bookmarks.push(Bookmark {
            id: Uuid::new_v4().to_string(),
            title: item.title,
            url: item.url,
            folder: item.folder,
            on_bar: item.on_bar,
            created_at: now.clone(),
        });
        added += 1;
    }

    if added > 0 {
        storage.save();
    }
    added
}

/// Imports bookmarks from any standard Netscape HTML bookmarks export (`bookmarks.html` from Chrome/Edge/Firefox/DuckDuckGo/Safari).
pub fn import_bookmarks_html(html: &str, storage: &mut BrowserStorage) -> usize {
    let mut existing: HashSet<String> = storage
        .bookmarks
        .iter()
        .map(|b| b.url.to_lowercase())
        .collect();
    let now = Utc::now().to_rfc3339();
    let mut added = 0usize;

    let lower = html.to_lowercase();
    let mut pos = 0usize;
    while let Some(a_rel) = lower[pos..].find("<a ") {
        let a_start = pos + a_rel;
        let Some(tag_end_rel) = lower[a_start..].find('>') else {
            break;
        };
        let tag_end = a_start + tag_end_rel;
        let tag_str = &html[a_start..tag_end];
        let tag_lower = &lower[a_start..tag_end];

        let mut url_found = String::new();
        if let Some(h_idx) = tag_lower.find("href=\"") {
            let u_start = h_idx + 6;
            if let Some(u_end) = tag_str[u_start..].find('"') {
                url_found = tag_str[u_start..u_start + u_end].trim().to_string();
            }
        }

        let Some(close_rel) = lower[tag_end + 1..].find("</a>") else {
            pos = tag_end + 1;
            continue;
        };
        let title_raw = html[tag_end + 1..tag_end + 1 + close_rel].trim();
        let title = title_raw
            .replace("&amp;", "&")
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&#39;", "'");

        if (url_found.starts_with("http://") || url_found.starts_with("https://"))
            && existing.insert(url_found.to_lowercase())
        {
            storage.bookmarks.push(Bookmark {
                id: Uuid::new_v4().to_string(),
                title: if title.is_empty() {
                    url_found.clone()
                } else {
                    title
                },
                url: url_found,
                folder: "Importés".to_string(),
                on_bar: added < 40,
                created_at: now.clone(),
            });
            added += 1;
        }
        pos = tag_end + 1 + close_rel + 4;
    }

    if added > 0 {
        storage.save();
    }
    added
}

/// Pure-Rust SQLite varint reader (big-endian 7-bit continuation bytes, max 9 bytes).
fn read_sqlite_varint(buf: &[u8], offset: usize) -> Option<(u64, usize)> {
    let mut val = 0u64;
    for i in 0..9 {
        let b = *buf.get(offset + i)?;
        if i == 8 {
            val = (val << 8) | (b as u64);
            return Some((val, 9));
        }
        val = (val << 7) | ((b & 0x7F) as u64);
        if (b & 0x80) == 0 {
            return Some((val, i + 1));
        }
    }
    None
}

fn sqlite_serial_len(st: u64) -> usize {
    match st {
        0 | 8 | 9 => 0,
        1 => 1,
        2 => 2,
        3 => 3,
        4 => 4,
        5 => 6,
        6 | 7 => 8,
        n if n >= 12 && n % 2 == 0 => ((n - 12) / 2) as usize,
        n if n >= 13 && n % 2 == 1 => ((n - 13) / 2) as usize,
        _ => 0,
    }
}

/// Extracts `(url, title)` entries directly from a Chromium `History` SQLite database in pure Rust
/// (zero C `libsqlite3` dependency, copies DB first so it works even while Chrome/Edge is open!).
pub fn import_history_from_profile(profile_dir: &Path, storage: &mut BrowserStorage) -> usize {
    let hist_path = profile_dir.join("History");
    if !hist_path.exists() {
        return 0;
    }

    // Copy to temp file so Windows file locks from a running Chrome/Edge never block us
    let tmp = std::env::temp_dir().join(format!("ferrum_hist_{}.db", Uuid::new_v4()));
    if fs::copy(&hist_path, &tmp).is_err() {
        return 0;
    }
    let bytes = fs::read(&tmp).unwrap_or_default();
    let _ = fs::remove_file(&tmp);

    if bytes.len() < 100 || !bytes.starts_with(b"SQLite format 3\0") {
        return 0;
    }

    let raw_ps = u16::from_be_bytes([bytes[16], bytes[17]]) as usize;
    let page_size = if raw_ps == 1 { 65536 } else { raw_ps };
    if !(512..=65536).contains(&page_size) {
        return 0;
    }

    let mut extracted: Vec<(String, String)> = Vec::new();
    let mut seen: HashSet<String> = storage
        .history
        .iter()
        .map(|h| h.url.to_lowercase())
        .collect();

    let total_pages = bytes.len() / page_size;
    // Walk leaf table B-tree pages (type 0x0D) from newest pages backward to get recent browsing history fast
    for page_idx in (1..total_pages).rev() {
        if extracted.len() >= 200 {
            break;
        }
        let page_start = page_idx * page_size;
        let page = &bytes[page_start..page_start + page_size];
        if page[0] != 0x0D {
            continue;
        }
        let cell_count = u16::from_be_bytes([page[3], page[4]]) as usize;
        let ptr_area_start = 8;
        for c in 0..cell_count {
            if extracted.len() >= 200 {
                break;
            }
            let ptr_off = ptr_area_start + c * 2;
            if ptr_off + 2 > page.len() {
                break;
            }
            let cell_off = u16::from_be_bytes([page[ptr_off], page[ptr_off + 1]]) as usize;
            if cell_off >= page.len() {
                continue;
            }
            let Some((_payload_size, n1)) = read_sqlite_varint(page, cell_off) else {
                continue;
            };
            let Some((_rowid, n2)) = read_sqlite_varint(page, cell_off + n1) else {
                continue;
            };
            let rec_start = cell_off + n1 + n2;
            let Some((hdr_len, n3)) = read_sqlite_varint(page, rec_start) else {
                continue;
            };
            let hdr_len = hdr_len as usize;
            if hdr_len < n3 || rec_start + hdr_len > page.len() {
                continue;
            }

            // Read serial types for the first 4 columns of Chromium `urls` table: (id, url, title, visit_count, ...)
            let mut serials = Vec::with_capacity(6);
            let mut hpos = rec_start + n3;
            let hdr_end = rec_start + hdr_len;
            while hpos < hdr_end && serials.len() < 6 {
                if let Some((st, used)) = read_sqlite_varint(page, hpos) {
                    serials.push(st);
                    hpos += used;
                } else {
                    break;
                }
            }
            if serials.len() < 3 {
                continue;
            }

            let mut vpos = hdr_end;
            let mut col_strings: Vec<Option<String>> = Vec::with_capacity(3);
            for &st in serials.iter().take(3) {
                let len = sqlite_serial_len(st);
                if vpos + len > page.len() {
                    break;
                }
                if st >= 13 && st % 2 == 1 {
                    let s = String::from_utf8_lossy(&page[vpos..vpos + len]).to_string();
                    col_strings.push(Some(s));
                } else {
                    col_strings.push(None);
                }
                vpos += len;
            }

            if col_strings.len() >= 3 {
                if let Some(Some(url)) = col_strings.get(1) {
                    if (url.starts_with("http://") || url.starts_with("https://"))
                        && url.len() < 400
                        && !url.contains("accounts.google.")
                    {
                        let key = url.to_lowercase();
                        if !seen.contains(&key) {
                            seen.insert(key);
                            let title = col_strings
                                .get(2)
                                .and_then(|o| o.clone())
                                .filter(|t| !t.trim().is_empty())
                                .unwrap_or_else(|| url.clone());
                            extracted.push((url.clone(), title));
                        }
                    }
                }
            }
        }
    }

    let added = extracted.len();
    let now = Utc::now().to_rfc3339();
    for (url, title) in extracted {
        storage.history.push(HistoryEntry {
            id: Uuid::new_v4().to_string(),
            title,
            url,
            visited_at: now.clone(),
            visit_count: 1,
        });
    }
    if storage.history.len() > 2000 {
        storage.history.truncate(2000);
    }
    if added > 0 {
        storage.save();
    }
    added
}

pub fn import_extensions_from_profile(
    profile_dir: &Path,
    extensions: &mut ExtensionManager,
) -> usize {
    let ext_root = profile_dir.join("Extensions");
    let Ok(ext_ids) = fs::read_dir(&ext_root) else {
        return 0;
    };
    let mut imported = 0usize;
    for ext_entry in ext_ids.flatten() {
        let id_path = ext_entry.path();
        if !id_path.is_dir() {
            continue;
        }
        let mut versions: Vec<PathBuf> = fs::read_dir(&id_path)
            .ok()
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_dir() && p.join("manifest.json").exists())
            .collect();
        versions.sort();
        if let Some(latest) = versions.pop() {
            if extensions.install_from_folder(&latest).is_ok() {
                imported += 1;
            }
        }
    }
    imported
}

pub fn import_from_browser(
    browser_id: &str,
    do_bookmarks: bool,
    do_history: bool,
    do_extensions: bool,
    storage: &mut BrowserStorage,
    extensions: &mut ExtensionManager,
) -> Result<ImportSummary, String> {
    let detected = detect_browsers();
    let Some(target) = detected.into_iter().find(|b| b.id == browser_id) else {
        return Err("Navigateur source introuvable sur cet ordinateur.".to_string());
    };
    let prof = PathBuf::from(&target.profile_dir);
    let bookmarks_added = if do_bookmarks {
        import_bookmarks_from_profile(&prof, storage)
    } else {
        0
    };
    let history_added = if do_history {
        import_history_from_profile(&prof, storage)
    } else {
        0
    };
    let extensions_added = if do_extensions {
        import_extensions_from_profile(&prof, extensions)
    } else {
        0
    };
    Ok(ImportSummary {
        browser_name: target.name,
        bookmarks_added,
        history_added,
        extensions_added,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chromium_bookmarks_json_parsing() {
        let sample: Value = serde_json::json!({
            "roots": {
                "bookmark_bar": {
                    "type": "folder",
                    "name": "Bookmarks bar",
                    "children": [
                        { "type": "url", "name": "GitHub", "url": "https://github.com" },
                        {
                            "type": "folder",
                            "name": "Dev",
                            "children": [
                                { "type": "url", "name": "Rust", "url": "https://www.rust-lang.org" }
                            ]
                        }
                    ]
                },
                "other": {
                    "type": "folder",
                    "name": "Other bookmarks",
                    "children": [
                        { "type": "url", "name": "Wikipedia", "url": "https://fr.wikipedia.org" }
                    ]
                }
            }
        });
        let mut out = Vec::new();
        collect_chromium_bookmarks(&sample, &mut out);
        assert_eq!(out.len(), 3);
        assert!(out[0].on_bar);
        assert_eq!(out[0].title, "GitHub");
        assert!(!out[2].on_bar);
    }
}
