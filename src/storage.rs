use crate::config::data_dir;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bookmark {
    pub id: String,
    pub title: String,
    pub url: String,
    #[serde(default)]
    pub folder: String,
    #[serde(default = "default_true")]
    pub on_bar: bool,
    pub created_at: String,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: String,
    pub title: String,
    pub url: String,
    pub visited_at: String,
    pub visit_count: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadItem {
    pub id: String,
    pub filename: String,
    pub url: String,
    pub path: String,
    pub status: String, // "downloading", "paused", "completed", "canceled", "failed"
    pub started_at: String,
    #[serde(default)]
    pub bytes_received: u64,
    #[serde(default)]
    pub total_bytes: u64,
    #[serde(default)]
    pub speed_bps: u64,
    #[serde(default)]
    pub finished_at: String,
    #[serde(default)]
    pub can_resume: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuickShortcut {
    pub id: String,
    pub title: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BrowserStorage {
    pub bookmarks: Vec<Bookmark>,
    pub history: Vec<HistoryEntry>,
    pub downloads: Vec<DownloadItem>,
    pub shortcuts: Vec<QuickShortcut>,
    pub quick_notes: String,
    pub last_session_urls: Vec<String>,
}

impl BrowserStorage {
    fn path() -> PathBuf {
        data_dir().join("browser_data.json")
    }

    pub fn load() -> Self {
        let p = Self::path();
        if let Ok(raw) = fs::read_to_string(&p) {
            if let Ok(mut parsed) = serde_json::from_str::<Self>(&raw) {
                if parsed.shortcuts.is_empty() {
                    parsed.shortcuts = Self::default_shortcuts();
                }
                // Clean up any download left in "downloading" or "paused" from a previous closed session
                let mut fixed_dl = false;
                for dl in &mut parsed.downloads {
                    if dl.status == "downloading" || dl.status == "paused" {
                        fixed_dl = true;
                        dl.speed_bps = 0;
                        dl.can_resume = false;
                        if let Ok(meta) = fs::metadata(&dl.path) {
                            if meta.len() > 0 && (dl.total_bytes == 0 || meta.len() >= dl.total_bytes) {
                                dl.status = "completed".to_string();
                                dl.bytes_received = meta.len();
                                dl.total_bytes = meta.len();
                            } else {
                                dl.status = "canceled".to_string();
                            }
                        } else {
                            dl.status = "canceled".to_string();
                        }
                    }
                }
                if fixed_dl {
                    parsed.save();
                }
                return parsed;
            }
        }
        let s = Self::with_defaults();
        s.save();
        s
    }

    fn with_defaults() -> Self {
        let now = Utc::now().to_rfc3339();
        Self {
            bookmarks: vec![
                Bookmark {
                    id: Uuid::new_v4().to_string(),
                    title: "Google".to_string(),
                    url: "https://www.google.com".to_string(),
                    folder: "Barre".to_string(),
                    on_bar: true,
                    created_at: now.clone(),
                },
                Bookmark {
                    id: Uuid::new_v4().to_string(),
                    title: "YouTube".to_string(),
                    url: "https://www.youtube.com".to_string(),
                    folder: "Barre".to_string(),
                    on_bar: true,
                    created_at: now.clone(),
                },
                Bookmark {
                    id: Uuid::new_v4().to_string(),
                    title: "GitHub".to_string(),
                    url: "https://github.com".to_string(),
                    folder: "Barre".to_string(),
                    on_bar: true,
                    created_at: now.clone(),
                },
                Bookmark {
                    id: Uuid::new_v4().to_string(),
                    title: "Gmail".to_string(),
                    url: "https://mail.google.com".to_string(),
                    folder: "Barre".to_string(),
                    on_bar: true,
                    created_at: now.clone(),
                },
                Bookmark {
                    id: Uuid::new_v4().to_string(),
                    title: "Rust Lang".to_string(),
                    url: "https://www.rust-lang.org".to_string(),
                    folder: "Barre".to_string(),
                    on_bar: true,
                    created_at: now,
                },
            ],
            history: Vec::new(),
            downloads: Vec::new(),
            shortcuts: Self::default_shortcuts(),
            quick_notes: "Bienvenue dans tes Notes Rapides Ferrum !\n\nAstuce : Utilise Ctrl+L pour rechercher directement sur Google, et clique sur la clé pour tes mots de passe.".to_string(),
            last_session_urls: Vec::new(),
        }
    }

    fn default_shortcuts() -> Vec<QuickShortcut> {
        vec![
            QuickShortcut {
                id: Uuid::new_v4().to_string(),
                title: "Google".to_string(),
                url: "https://www.google.com".to_string(),
            },
            QuickShortcut {
                id: Uuid::new_v4().to_string(),
                title: "YouTube".to_string(),
                url: "https://www.youtube.com".to_string(),
            },
            QuickShortcut {
                id: Uuid::new_v4().to_string(),
                title: "GitHub".to_string(),
                url: "https://github.com".to_string(),
            },
            QuickShortcut {
                id: Uuid::new_v4().to_string(),
                title: "Gmail".to_string(),
                url: "https://mail.google.com".to_string(),
            },
            QuickShortcut {
                id: Uuid::new_v4().to_string(),
                title: "Google Drive".to_string(),
                url: "https://drive.google.com".to_string(),
            },
            QuickShortcut {
                id: Uuid::new_v4().to_string(),
                title: "Google Maps".to_string(),
                url: "https://maps.google.com".to_string(),
            },
            QuickShortcut {
                id: Uuid::new_v4().to_string(),
                title: "Wikipedia".to_string(),
                url: "https://fr.wikipedia.org".to_string(),
            },
            QuickShortcut {
                id: Uuid::new_v4().to_string(),
                title: "Rust Docs".to_string(),
                url: "https://docs.rs".to_string(),
            },
        ]
    }

    pub fn save(&self) {
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(Self::path(), json);
        }
    }

    /// Non-blocking background disk save for frequent history updates (0 ms main-thread latency!).
    pub fn save_async(&self) {
        if let Ok(json) = serde_json::to_string(self) {
            let path = Self::path();
            std::thread::spawn(move || {
                let _ = fs::write(path, json);
            });
        }
    }

    #[allow(dead_code)]
    pub fn is_bookmarked(&self, url: &str) -> bool {
        self.bookmarks.iter().any(|b| b.url == url)
    }

    pub fn toggle_bookmark(&mut self, title: String, url: String) -> bool {
        if url.starts_with("ferrum://") {
            return false;
        }
        if let Some(pos) = self.bookmarks.iter().position(|b| b.url == url) {
            self.bookmarks.remove(pos);
            self.save();
            false
        } else {
            let clean_title = if title.trim().is_empty() {
                url.clone()
            } else {
                title
            };
            self.bookmarks.push(Bookmark {
                id: Uuid::new_v4().to_string(),
                title: clean_title,
                url,
                folder: "Barre".to_string(),
                on_bar: true,
                created_at: Utc::now().to_rfc3339(),
            });
            self.save();
            true
        }
    }

    pub fn add_bookmark(&mut self, title: String, url: String, folder: String, on_bar: bool) {
        self.bookmarks.push(Bookmark {
            id: Uuid::new_v4().to_string(),
            title,
            url,
            folder,
            on_bar,
            created_at: Utc::now().to_rfc3339(),
        });
        self.save();
    }

    pub fn update_bookmark(
        &mut self,
        id: &str,
        title: String,
        url: String,
        on_bar: bool,
    ) -> bool {
        if let Some(b) = self.bookmarks.iter_mut().find(|x| x.id == id) {
            if !title.trim().is_empty() {
                b.title = title.trim().to_string();
            }
            if !url.trim().is_empty() {
                b.url = url.trim().to_string();
            }
            b.on_bar = on_bar;
            self.save();
            return true;
        }
        false
    }

    pub fn delete_bookmark(&mut self, id: &str) {
        self.bookmarks.retain(|b| b.id != id);
        self.save();
    }

    pub fn apply_bookmark_order(&mut self, ordered_ids: &[String]) {
        if ordered_ids.is_empty() {
            return;
        }
        let mut reordered = Vec::with_capacity(self.bookmarks.len());
        for id in ordered_ids {
            if let Some(pos) = self.bookmarks.iter().position(|b| &b.id == id) {
                reordered.push(self.bookmarks.remove(pos));
            }
        }
        reordered.append(&mut self.bookmarks);
        self.bookmarks = reordered;
        self.save();
    }

    pub fn record_visit_async(&mut self, url: &str, title: &str) {
        if url.is_empty() || url.starts_with("ferrum://") || url.starts_with("about:") {
            return;
        }
        let now = Utc::now().to_rfc3339();
        if let Some(pos) = self.history.iter().position(|h| h.url == url) {
            let mut entry = self.history.remove(pos);
            if !title.trim().is_empty() && title != url {
                entry.title = title.to_string();
            }
            entry.visited_at = now;
            entry.visit_count += 1;
            self.history.insert(0, entry);
        } else {
            self.history.insert(
                0,
                HistoryEntry {
                    id: Uuid::new_v4().to_string(),
                    title: if title.trim().is_empty() {
                        url.to_string()
                    } else {
                        title.to_string()
                    },
                    url: url.to_string(),
                    visited_at: now,
                    visit_count: 1,
                },
            );
            if self.history.len() > 2000 {
                self.history.truncate(2000);
            }
        }
        self.save_async();
    }

    #[allow(dead_code)]
    pub fn record_visit(&mut self, url: &str, title: &str) {
        if url.is_empty() || url.starts_with("ferrum://") || url.starts_with("about:") {
            return;
        }
        let now = Utc::now().to_rfc3339();
        if let Some(pos) = self.history.iter().position(|h| h.url == url) {
            let mut entry = self.history.remove(pos);
            if !title.trim().is_empty() && title != url {
                entry.title = title.to_string();
            }
            entry.visited_at = now;
            entry.visit_count += 1;
            self.history.insert(0, entry);
        } else {
            self.history.insert(
                0,
                HistoryEntry {
                    id: Uuid::new_v4().to_string(),
                    title: if title.trim().is_empty() {
                        url.to_string()
                    } else {
                        title.to_string()
                    },
                    url: url.to_string(),
                    visited_at: now,
                    visit_count: 1,
                },
            );
        }
        if self.history.len() > 2500 {
            self.history.truncate(2500);
        }
        self.save();
    }

    pub fn delete_history_item(&mut self, id: &str) {
        self.history.retain(|h| h.id != id);
        self.save();
    }

    pub fn clear_history(&mut self) {
        self.history.clear();
        self.save();
    }

    pub fn add_download_with_id(
        &mut self,
        id: String,
        filename: String,
        url: String,
        path: String,
        total_bytes: u64,
    ) {
        self.downloads.insert(
            0,
            DownloadItem {
                id,
                filename,
                url,
                path,
                status: "downloading".to_string(),
                started_at: Utc::now().to_rfc3339(),
                bytes_received: 0,
                total_bytes,
                speed_bps: 0,
                finished_at: String::new(),
                can_resume: false,
            },
        );
        if self.downloads.len() > 300 {
            self.downloads.truncate(300);
        }
        self.save();
    }

    pub fn update_download_progress(
        &mut self,
        id: &str,
        bytes_received: u64,
        total_bytes: u64,
        speed_bps: u64,
    ) -> bool {
        if let Some(item) = self
            .downloads
            .iter_mut()
            .find(|d| d.id == id && d.status == "downloading")
        {
            item.bytes_received = bytes_received.max(item.bytes_received);
            if total_bytes > 0 {
                item.total_bytes = total_bytes.max(item.bytes_received);
            }
            item.speed_bps = speed_bps;
            return true;
        }
        false
    }

    pub fn update_download_state(
        &mut self,
        id: &str,
        status: &str,
        bytes_received: u64,
        total_bytes: u64,
        can_resume: bool,
        final_path: Option<String>,
    ) -> Option<(String, String)> {
        let idx = self.downloads.iter().position(|d| d.id == id)?;
        let item = &mut self.downloads[idx];
        let prev_status = item.status.clone();
        item.status = status.to_string();
        item.can_resume = can_resume;
        if let Some(p) = final_path {
            if !p.is_empty() {
                item.path = p;
            }
        }
        if bytes_received > 0 {
            item.bytes_received = bytes_received.max(item.bytes_received);
        }
        if total_bytes > 0 {
            item.total_bytes = total_bytes.max(item.bytes_received);
        }
        if status != "downloading" {
            item.speed_bps = 0;
        }
        if status == "completed" {
            item.finished_at = Utc::now().to_rfc3339();
            if let Ok(meta) = fs::metadata(&item.path) {
                let sz = meta.len();
                if sz > 0 {
                    item.bytes_received = sz;
                    item.total_bytes = sz;
                }
            } else if item.total_bytes > 0 {
                item.bytes_received = item.total_bytes;
            }
        } else if status == "canceled" || status == "failed" {
            item.finished_at = Utc::now().to_rfc3339();
        }
        let out = (item.filename.clone(), prev_status);
        self.save();
        Some(out)
    }

    pub fn mark_download_canceled(&mut self, id: &str) -> Option<String> {
        let idx = self.downloads.iter().position(|d| d.id == id)?;
        let item = &mut self.downloads[idx];
        item.status = "canceled".to_string();
        item.speed_bps = 0;
        item.can_resume = false;
        item.finished_at = Utc::now().to_rfc3339();
        let fname = item.filename.clone();
        self.save();
        Some(fname)
    }

    pub fn remove_download(&mut self, id: &str) {
        self.downloads.retain(|d| d.id != id);
        self.save();
    }

    pub fn clear_finished_downloads(&mut self) {
        self.downloads
            .retain(|d| d.status == "downloading" || d.status == "paused");
        self.save();
    }

    pub fn clear_downloads(&mut self) {
        self.downloads.clear();
        self.save();
    }

    pub fn add_shortcut(&mut self, title: String, url: String) {
        self.shortcuts.push(QuickShortcut {
            id: Uuid::new_v4().to_string(),
            title,
            url,
        });
        self.save();
    }

    pub fn update_shortcut(&mut self, id: &str, title: String, url: String) -> bool {
        if let Some(s) = self.shortcuts.iter_mut().find(|x| x.id == id) {
            if !title.trim().is_empty() {
                s.title = title.trim().to_string();
            }
            if !url.trim().is_empty() {
                s.url = url.trim().to_string();
            }
            self.save();
            return true;
        }
        false
    }

    pub fn delete_shortcut(&mut self, id: &str) {
        self.shortcuts.retain(|s| s.id != id);
        self.save();
    }
}
