use crate::config::data_dir;
use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Extension {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub author: String,
    pub icon: String,
    #[serde(default)]
    pub icon_data_url: String,
    #[serde(default)]
    pub popup_path: String,
    /// Relative popup path inside the extension folder (e.g. "popup.html") for `chrome-extension://<runtime_id>/<popup_rel>`
    #[serde(default)]
    pub popup_rel: String,
    /// Real Chromium WebView2 runtime extension ID returned by `ICoreWebView2BrowserExtension::Id()`
    #[serde(default)]
    pub runtime_id: String,
    #[serde(default)]
    pub pinned: bool,
    pub enabled: bool,
    pub builtin: bool,
    #[serde(default)]
    pub source_dir: String,
    #[serde(default)]
    pub matches: Vec<String>,
    #[serde(default)]
    pub exclude_matches: Vec<String>,
    #[serde(default)]
    pub js_code: String,
    #[serde(default)]
    pub css_code: String,
    #[serde(default)]
    pub permissions: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ExtensionUiInfo {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub author: String,
    pub icon: String,
    pub icon_data_url: String,
    pub popup_path: String,
    pub popup_rel: String,
    pub runtime_id: String,
    pub pinned: bool,
    pub enabled: bool,
    pub builtin: bool,
}

impl Extension {
    pub fn ui_info(&self) -> ExtensionUiInfo {
        ExtensionUiInfo {
            id: self.id.clone(),
            name: self.name.clone(),
            version: self.version.clone(),
            description: self.description.clone(),
            author: self.author.clone(),
            icon: self.icon.clone(),
            icon_data_url: self.icon_data_url.clone(),
            popup_path: self.popup_path.clone(),
            popup_rel: self.popup_rel.clone(),
            runtime_id: self.runtime_id.clone(),
            pinned: self.pinned,
            enabled: self.enabled,
            builtin: self.builtin,
        }
    }
}

/// Chrome Manifest V2 & V3 compatible parser.
#[derive(Debug, Deserialize)]
struct ChromeManifest {
    name: String,
    #[serde(default = "default_version")]
    version: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    author: serde_json::Value,
    #[serde(default)]
    default_locale: String,
    #[serde(default)]
    icons: serde_json::Value,
    #[serde(default)]
    action: serde_json::Value,
    #[serde(default)]
    browser_action: serde_json::Value,
    #[serde(default)]
    side_panel: serde_json::Value,
    #[serde(default)]
    options_page: String,
    #[serde(default)]
    options_ui: serde_json::Value,
    #[serde(default)]
    permissions: Vec<serde_json::Value>,
    #[serde(default)]
    content_scripts: Vec<ManifestContentScript>,
}

#[derive(Debug, Deserialize)]
struct ManifestContentScript {
    #[serde(default)]
    matches: Vec<String>,
    #[serde(default)]
    exclude_matches: Vec<String>,
}

fn default_version() -> String {
    "1.0.0".to_string()
}

#[derive(Debug, Serialize, Deserialize, Default)]
struct ExtensionStateFile {
    extensions: Vec<Extension>,
}

pub struct ExtensionManager {
    pub extensions: Vec<Extension>,
    /// IDs of enabled custom extensions whose unpacked files were migrated or healed on boot
    /// and should be freshly reloaded into Chromium WebView2 once synced.
    pub freshly_rebuilt_ids: Vec<String>,
}

impl ExtensionManager {
    fn state_path() -> PathBuf {
        data_dir().join("extensions_state.json")
    }

    /// Permanent storage folder for all unpacked custom / Chrome Web Store extensions.
    pub fn extensions_dir() -> PathBuf {
        let dir = data_dir().join("extensions_store");
        let _ = fs::create_dir_all(&dir);
        dir
    }

    /// Active folder passed directly to WebView2's native Chromium `AddBrowserExtension` loader!
    /// Only ENABLED extensions live here so Chromium natively loads/runs them.
    pub fn active_extensions_dir() -> PathBuf {
        let dir = data_dir().join("extensions_active");
        let _ = fs::create_dir_all(&dir);
        dir
    }

    /// Picks the highest-version subfolder containing `manifest.json` (e.g. `4.56.2_0` > `4.56.1_0`,
    /// `2026.1228.1533_0` > `2026.1223.54_0`) so Chrome auto-updates NEVER break Ferrum extensions!
    fn latest_version_dir(parent: &Path) -> Option<PathBuf> {
        let mut versions: Vec<PathBuf> = fs::read_dir(parent)
            .ok()?
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_dir() && p.join("manifest.json").exists())
            .collect();
        versions.sort_by(|a, b| {
            let parse_ver = |p: &Path| -> Vec<u64> {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("")
                    .split(['.', '_', '-'])
                    .map(|seg| seg.parse::<u64>().unwrap_or(0))
                    .collect()
            };
            parse_ver(a).cmp(&parse_ver(b)).then_with(|| a.cmp(b))
        });
        versions.pop()
    }

    /// Finds a valid unpacked source folder for an extension even if Chrome deleted an old version folder.
    fn resolve_valid_source_folder(
        source_dir: &str,
        runtime_id: &str,
        ext_id: &str,
    ) -> Option<PathBuf> {
        if !source_dir.is_empty() {
            let p = PathBuf::from(source_dir);
            if p.join("manifest.json").exists() {
                return Some(p);
            }
            // If Chrome updated `<cws_id>/<old_version>` -> `<cws_id>/<new_version>`, check parent!
            if let Some(parent) = p.parent() {
                if let Some(latest) = Self::latest_version_dir(parent) {
                    return Some(latest);
                }
            }
        }
        let cws_id = Self::extract_chrome_webstore_id(source_dir)
            .or_else(|| Self::extract_chrome_webstore_id(runtime_id));
        if let Some(ref cid) = cws_id {
            let stored = Self::extensions_dir().join(cid);
            if stored.join("manifest.json").exists() {
                return Some(stored);
            }
            if let Some(local_app) = dirs::data_local_dir() {
                let chrome_ext = local_app
                    .join("Google")
                    .join("Chrome")
                    .join("User Data")
                    .join("Default")
                    .join("Extensions")
                    .join(cid);
                if let Some(latest) = Self::latest_version_dir(&chrome_ext) {
                    return Some(latest);
                }
            }
        }
        let active_fallback = Self::active_extensions_dir().join(sanitize_folder_name(ext_id));
        if active_fallback.join("manifest.json").exists() {
            return Some(active_fallback);
        }
        None
    }

    /// Copies external unpacked extension folders (e.g. from Chrome's ephemeral `User Data\Extensions`)
    /// into Ferrum's own permanent `%APPDATA%\FerrumBrowser\extensions_store\` so Chrome updates
    /// or uninstalls can NEVER break or delete Ferrum's extensions!
    fn ensure_stored_in_ferrum_store(
        src: &Path,
        cws_id_hint: Option<&str>,
        fallback_key: &str,
    ) -> PathBuf {
        let store_root = Self::extensions_dir();
        if src.starts_with(&store_root) && src.join("manifest.json").exists() {
            return src.to_path_buf();
        }
        let store_key = cws_id_hint
            .filter(|s| !s.is_empty())
            .map(sanitize_folder_name)
            .or_else(|| {
                Self::extract_chrome_webstore_id(&src.to_string_lossy()).map(|s| sanitize_folder_name(&s))
            })
            .unwrap_or_else(|| sanitize_folder_name(fallback_key));
        let dest = store_root.join(&store_key);
        let staging = store_root.join(format!(".tmp_{}", store_key));
        let _ = fs::remove_dir_all(&staging);
        if copy_dir_recursive(src, &staging).is_ok() && staging.join("manifest.json").exists() {
            let _ = fs::remove_dir_all(&dest);
            if fs::rename(&staging, &dest).is_ok() && dest.join("manifest.json").exists() {
                return dest;
            }
            if copy_dir_recursive(&staging, &dest).is_ok() && dest.join("manifest.json").exists() {
                let _ = fs::remove_dir_all(&staging);
                return dest;
            }
        }
        let _ = fs::remove_dir_all(&staging);
        src.to_path_buf()
    }

    pub fn load() -> Self {
        let mut builtins = Self::builtin_extensions();
        let mut custom = Vec::new();
        let mut freshly_rebuilt_ids = Vec::new();
        let store_root = Self::extensions_dir();

        let mut migrated_any = false;
        if let Ok(raw) = fs::read_to_string(Self::state_path()) {
            if let Ok(saved) = serde_json::from_str::<ExtensionStateFile>(&raw) {
                for mut ext in saved.extensions {
                    if ext.builtin {
                        if let Some(b) = builtins.iter_mut().find(|x| x.id == ext.id) {
                            b.enabled = ext.enabled;
                            b.pinned = ext.pinned;
                        }
                    } else {
                        // Strip bloated js_code/css_code from external Chrome extensions:
                        // Chromium WebView2 loads them natively from extensions_active/!
                        if !ext.js_code.is_empty() || !ext.css_code.is_empty() {
                            ext.js_code.clear();
                            ext.css_code.clear();
                            migrated_any = true;
                        }

                        // Self-heal missing Chrome version folders AND isolate into Ferrum's permanent store!
                        let cur_path = PathBuf::from(&ext.source_dir);
                        let src_missing =
                            ext.source_dir.is_empty() || !cur_path.join("manifest.json").exists();
                        let src_external =
                            !ext.source_dir.is_empty() && !cur_path.starts_with(&store_root);
                        if src_missing || src_external {
                            if let Some(valid_src) = Self::resolve_valid_source_folder(
                                &ext.source_dir,
                                &ext.runtime_id,
                                &ext.id,
                            ) {
                                let cws_hint = Self::extract_chrome_webstore_id(&ext.source_dir)
                                    .or_else(|| Self::extract_chrome_webstore_id(&ext.runtime_id));
                                let permanent = Self::ensure_stored_in_ferrum_store(
                                    &valid_src,
                                    cws_hint.as_deref(),
                                    &ext.id,
                                );
                                let perm_str = permanent.to_string_lossy().to_string();
                                if perm_str != ext.source_dir {
                                    ext.source_dir = perm_str;
                                    migrated_any = true;
                                    if ext.enabled {
                                        freshly_rebuilt_ids.push(ext.id.clone());
                                    }
                                }
                            }
                        }

                        // Refresh version, icon_data_url, popup_path & popup_rel from valid manifest
                        if !ext.source_dir.is_empty() {
                            let folder = PathBuf::from(&ext.source_dir);
                            let needs_meta = ext.icon_data_url.is_empty()
                                || ext.popup_rel.is_empty()
                                || freshly_rebuilt_ids.iter().any(|x| x == &ext.id);
                            if needs_meta {
                                if let Ok(m_raw) = fs::read_to_string(folder.join("manifest.json")) {
                                    if let Ok(m) = serde_json::from_str::<ChromeManifest>(
                                        m_raw.trim_start_matches('\u{feff}'),
                                    ) {
                                        if !m.version.is_empty() && ext.version != m.version {
                                            ext.version = m.version.clone();
                                            migrated_any = true;
                                        }
                                        if ext.icon_data_url.is_empty() {
                                            ext.icon_data_url =
                                                Self::extract_icon_data_url(&folder, &m);
                                            if !ext.icon_data_url.is_empty() {
                                                migrated_any = true;
                                            }
                                        }
                                        let (abs, rel) = Self::extract_popup_paths(&folder, &m);
                                        if !rel.is_empty()
                                            && (ext.popup_rel != rel || ext.popup_path != abs)
                                        {
                                            ext.popup_path = abs;
                                            ext.popup_rel = rel;
                                            migrated_any = true;
                                        }
                                    }
                                }
                            }
                        }
                        if !ext.pinned && ext.enabled {
                            ext.pinned = true;
                            migrated_any = true;
                        }
                        custom.push(ext);
                    }
                }
            }
        }

        builtins.extend(custom);
        let mgr = Self {
            extensions: builtins,
            freshly_rebuilt_ids,
        };
        if migrated_any || !Self::state_path().exists() {
            mgr.save();
        }
        mgr
    }

    pub fn save(&self) {
        let file = ExtensionStateFile {
            extensions: self.extensions.clone(),
        };
        if let Ok(json) = serde_json::to_string_pretty(&file) {
            let _ = fs::write(Self::state_path(), json);
        }
    }

    /// Keeps `%APPDATA%\FerrumBrowser\extensions_active\` in sync with enabled custom/Chrome extensions
    /// so Chromium WebView2 natively loads them via `AddBrowserExtension`!
    pub fn sync_active_dir(&self) {
        let active_root = Self::active_extensions_dir();
        let mut desired_folders: Vec<String> = Vec::new();

        for ext in &self.extensions {
            if ext.builtin || !ext.enabled {
                continue;
            }
            let folder_name = sanitize_folder_name(&ext.id);
            let dst = active_root.join(&folder_name);
            let src_opt = Self::resolve_valid_source_folder(&ext.source_dir, &ext.runtime_id, &ext.id);
            if let Some(src) = src_opt {
                desired_folders.push(folder_name.clone());
                if !Self::verify_unpacked_extension_integrity(&dst) && src != dst {
                    let stage = active_root.join(format!(".stage_{}", folder_name));
                    let _ = fs::remove_dir_all(&stage);
                    if copy_dir_recursive(&src, &stage).is_ok()
                        && Self::verify_unpacked_extension_integrity(&stage)
                        && (!dst.exists() || fs::remove_dir_all(&dst).is_ok())
                    {
                        let _ = fs::rename(&stage, &dst);
                    }
                    let _ = fs::remove_dir_all(&stage);
                }
            } else if Self::verify_unpacked_extension_integrity(&dst) {
                // Never delete an already-working active extension copy if its external source moved!
                desired_folders.push(folder_name.clone());
            }
        }

        // Remove disabled or deleted extensions from extensions_active/ (preserving active `_r*` runtime folders)
        if let Ok(entries) = fs::read_dir(&active_root) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if name.starts_with(".stage_") {
                    let _ = fs::remove_dir_all(entry.path());
                    continue;
                }
                let keep = desired_folders
                    .iter()
                    .any(|d| d == &name || name.starts_with(&format!("{}_r", d)));
                if !keep {
                    let _ = fs::remove_dir_all(entry.path());
                }
            }
        }
    }

    pub fn toggle(&mut self, id: &str) -> Option<bool> {
        if let Some(ext) = self.extensions.iter_mut().find(|e| e.id == id) {
            ext.enabled = !ext.enabled;
            let state = ext.enabled;
            // Do NOT delete extensions_active/<id> while WebView2 is alive (avoids Windows file-lock
            // corruption and preserves ferrum-chrome-shim.js when toggling OFF -> ON!).
            self.save();
            return Some(state);
        }
        None
    }

    pub fn toggle_pin(&mut self, id: &str) -> Option<bool> {
        if let Some(ext) = self.extensions.iter_mut().find(|e| e.id == id) {
            ext.pinned = !ext.pinned;
            let pinned = ext.pinned;
            self.save();
            return Some(pinned);
        }
        None
    }

    pub fn set_enabled(&mut self, id: &str, enabled: bool) {
        if let Some(ext) = self.extensions.iter_mut().find(|e| e.id == id) {
            ext.enabled = enabled;
            self.save();
        }
    }

    /// Returns `(is_adblocker, priority_score)` for conflict resolution (higher score = preferred modern blocker).
    fn adblock_priority(ext: &Extension) -> Option<u8> {
        let lower = ext.name.to_ascii_lowercase();
        let rid = ext.runtime_id.to_ascii_lowercase();
        if rid == "ddkjiahejlhfcafbddmgiahcphecmpfh" || lower.contains("ublock origin lite") {
            return Some(100);
        }
        if rid == "cjpalhdlnbpafiamejdnhcphjbkeiagm" || lower.contains("ublock origin") {
            return Some(95);
        }
        if rid == "cfhdojbkjhnklbpkdaibdccddilifddb" || lower.contains("adblock plus") {
            return Some(80);
        }
        if lower.contains("adguard") {
            return Some(75);
        }
        if lower.contains("adblock") && !lower.contains("youblock") {
            return Some(70);
        }
        if ext.id == "ferrum-adblock" {
            return Some(50);
        }
        if rid == "olnnbookgkbboidijlhpdanghngbfiko" || lower.contains("youblock") {
            return Some(20);
        }
        if lower.contains("ghostery") {
            return Some(40);
        }
        None
    }

    /// Automatically resolves multi-adblocker conflicts (which trigger YouTube's "Contenu indisponible")
    /// by keeping ONLY the single best modern adblocker enabled and disabling all conflicting duplicates.
    /// Returns `(ext_id, runtime_id, name)` for every disabled extension so the caller can sync WebView2 live.
    pub fn resolve_adblock_conflicts(&mut self) -> Vec<(String, String, String)> {
        let mut active_blockers: Vec<(usize, u8)> = self
            .extensions
            .iter()
            .enumerate()
            .filter_map(|(idx, ext)| {
                if ext.enabled {
                    Self::adblock_priority(ext).map(|prio| (idx, prio))
                } else {
                    None
                }
            })
            .collect();
        if active_blockers.len() <= 1 {
            return Vec::new();
        }
        active_blockers.sort_by_key(|a| std::cmp::Reverse(a.1));
        let keep_idx = active_blockers[0].0;
        let mut disabled = Vec::new();
        for (idx, _) in active_blockers {
            if idx != keep_idx {
                let ext = &mut self.extensions[idx];
                ext.enabled = false;
                disabled.push((ext.id.clone(), ext.runtime_id.clone(), ext.name.clone()));
            }
        }
        if !disabled.is_empty() {
            self.save();
        }
        disabled
    }

    pub fn remove(&mut self, id: &str) -> bool {
        let before = self.extensions.len();
        self.extensions.retain(|e| e.builtin || e.id != id);
        if self.extensions.len() != before {
            let folder_name = sanitize_folder_name(id);
            let _ = fs::remove_dir_all(Self::active_extensions_dir().join(&folder_name));
            self.save();
            return true;
        }
        false
    }

    fn resolve_i18n(folder: &Path, default_locale: &str, value: &str) -> String {
        if !value.starts_with("__MSG_") || !value.ends_with("__") {
            return value.to_string();
        }
        let key = &value[6..value.len() - 2];
        let locales_to_try = ["fr", "fr_FR", default_locale, "en", "en_US", "en_GB"];
        for loc in locales_to_try {
            if loc.is_empty() {
                continue;
            }
            let msg_path = folder.join("_locales").join(loc).join("messages.json");
            if let Ok(raw) = fs::read_to_string(&msg_path) {
                if let Ok(json) = serde_json::from_str::<serde_json::Value>(
                    raw.trim_start_matches('\u{feff}'),
                ) {
                    if let Some(obj) = json.as_object() {
                        for (k, v) in obj {
                            if k.eq_ignore_ascii_case(key) {
                                if let Some(m) = v.get("message").and_then(|x| x.as_str()) {
                                    return m.to_string();
                                }
                            }
                        }
                    }
                }
            }
        }
        value.to_string()
    }

    fn extract_icon_data_url(folder: &Path, manifest: &ChromeManifest) -> String {
        let mut candidates: Vec<String> = Vec::new();
        for source in [&manifest.icons, &manifest.action["default_icon"], &manifest.browser_action["default_icon"]] {
            if let Some(s) = source.as_str() {
                candidates.push(s.to_string());
            } else if let Some(map) = source.as_object() {
                for size in ["48", "64", "32", "128", "38", "19", "16"] {
                    if let Some(s) = map.get(size).and_then(|v| v.as_str()) {
                        candidates.push(s.to_string());
                    }
                }
                for v in map.values() {
                    if let Some(s) = v.as_str() {
                        candidates.push(s.to_string());
                    }
                }
            }
        }

        for rel in candidates {
            let clean = rel.trim_start_matches('/').trim_start_matches("./");
            let full = folder.join(clean);
            if let Ok(bytes) = fs::read(&full) {
                if bytes.len() > 20 && bytes.len() < 300_000 {
                    let mime = if clean.to_lowercase().ends_with(".svg") {
                        "image/svg+xml"
                    } else if clean.to_lowercase().ends_with(".jpg")
                        || clean.to_lowercase().ends_with(".jpeg")
                    {
                        "image/jpeg"
                    } else {
                        "image/png"
                    };
                    return format!("data:{};base64,{}", mime, B64.encode(&bytes));
                }
            }
        }
        String::new()
    }

    fn extract_popup_paths(folder: &Path, manifest: &ChromeManifest) -> (String, String) {
        let rel = manifest
            .action
            .get("default_popup")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .or_else(|| {
                manifest
                    .browser_action
                    .get("default_popup")
                    .and_then(|v| v.as_str())
                    .filter(|s| !s.is_empty())
            })
            .or_else(|| {
                manifest
                    .side_panel
                    .get("default_path")
                    .and_then(|v| v.as_str())
                    .filter(|s| !s.is_empty())
            })
            .or_else(|| {
                if !manifest.options_page.is_empty() {
                    Some(manifest.options_page.as_str())
                } else {
                    manifest
                        .options_ui
                        .get("page")
                        .and_then(|v| v.as_str())
                        .filter(|s| !s.is_empty())
                }
            })
            .unwrap_or("");
        if rel.is_empty() {
            return (String::new(), String::new());
        }
        let clean = rel.trim_start_matches('/').trim_start_matches("./");
        let full = folder.join(clean);
        if full.exists() {
            (
                full.to_string_lossy().to_string(),
                clean.replace('\\', "/"),
            )
        } else {
            (String::new(), String::new())
        }
    }

    /// Collects all possible localized names (fr, en, en_US, default_locale, raw) for an extension folder
    /// so Chromium's reported runtime name always matches reliably regardless of OS/browser locale.
    fn candidate_names_for_ext(ext: &Extension) -> Vec<String> {
        let mut names = vec![ext.name.clone()];
        if ext.source_dir.is_empty() {
            return names;
        }
        let folder = PathBuf::from(&ext.source_dir);
        if let Ok(raw) = fs::read_to_string(folder.join("manifest.json")) {
            if let Ok(m) =
                serde_json::from_str::<ChromeManifest>(raw.trim_start_matches('\u{feff}'))
            {
                if m.name.starts_with("__MSG_") && m.name.ends_with("__") {
                    let key = &m.name[6..m.name.len() - 2];
                    let locales_dir = folder.join("_locales");
                    if let Ok(entries) = fs::read_dir(&locales_dir) {
                        for entry in entries.flatten() {
                            let msg_path = entry.path().join("messages.json");
                            if let Ok(m_raw) = fs::read_to_string(&msg_path) {
                                if let Ok(json) = serde_json::from_str::<serde_json::Value>(
                                    m_raw.trim_start_matches('\u{feff}'),
                                ) {
                                    if let Some(obj) = json.as_object() {
                                        for (k, v) in obj {
                                            if k.eq_ignore_ascii_case(key) {
                                                if let Some(msg) =
                                                    v.get("message").and_then(|x| x.as_str())
                                                {
                                                    if !names.iter().any(|n| n.eq_ignore_ascii_case(msg)) {
                                                        names.push(msg.to_string());
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                } else if !names.iter().any(|n| n.eq_ignore_ascii_case(&m.name)) {
                    names.push(m.name);
                }
            }
        }
        names
    }

    /// Maps live Chromium `ICoreWebView2BrowserExtension` runtime IDs onto our stored extensions
    /// using exact runtime ID, Chrome Web Store ID from source path, and all localized manifest names.
    pub fn bind_native_runtime_ids(&mut self, natives: &[crate::native_ext::NativeExtensionInfo]) {
        if natives.is_empty() {
            return;
        }
        let normalize = |s: &str| -> String {
            s.chars()
                .filter(|c| c.is_alphanumeric())
                .flat_map(|c| c.to_lowercase())
                .collect()
        };

        for ext in &mut self.extensions {
            if ext.builtin {
                continue;
            }
            let cws_id = Self::extract_chrome_webstore_id(&ext.source_dir);
            let candidate_names = Self::candidate_names_for_ext(ext);
            let norm_candidates: Vec<String> = candidate_names.iter().map(|s| normalize(s)).collect();

            // Pass 1: exact runtime_id or exact Chrome Web Store ID
            let found = natives
                .iter()
                .find(|n| {
                    (!ext.runtime_id.is_empty() && n.runtime_id == ext.runtime_id)
                        || cws_id
                            .as_deref()
                            .map(|cid| cid.eq_ignore_ascii_case(&n.runtime_id))
                            .unwrap_or(false)
                })
                // Pass 2: exact match against ANY localized manifest name
                .or_else(|| {
                    natives.iter().find(|n| {
                        candidate_names
                            .iter()
                            .any(|cn| cn.eq_ignore_ascii_case(&n.name))
                    })
                })
                // Pass 3: normalized alphanumeric match (handles dash/punctuation differences)
                .or_else(|| {
                    natives.iter().find(|n| {
                        let nn = normalize(&n.name);
                        !nn.is_empty()
                            && norm_candidates.iter().any(|cn| {
                                cn == &nn
                                    || (cn.len() >= 6 && nn.len() >= 6 && (cn.starts_with(&nn) || nn.starts_with(cn)))
                            })
                    })
                });

            if let Some(f) = found {
                ext.runtime_id = f.runtime_id.clone();
                // NEVER overwrite `ext.enabled` with stale WebView2 state: Ferrum's extensions_state.json
                // is the single source of truth so user-enabled extensions NEVER vanish from the toolbar!
            }
        }
        self.save();
    }

    /// Returns the native `chrome-extension://<runtime_id>/<popup_rel>` URL when available!
    pub fn popup_url_for(&self, id: &str) -> Option<String> {
        let ext = self.extensions.iter().find(|e| e.id == id)?;
        if !ext.runtime_id.is_empty() && !ext.popup_rel.is_empty() {
            return Some(format!(
                "chrome-extension://{}/{}",
                ext.runtime_id, ext.popup_rel
            ));
        }
        if !ext.popup_path.is_empty() {
            return Some(format!("file:///{}", ext.popup_path.replace('\\', "/")));
        }
        None
    }

    /// Returns the unpacked active folder path for an extension in `extensions_active/`.
    pub fn active_folder_for(&self, id: &str) -> PathBuf {
        Self::active_extensions_dir().join(sanitize_folder_name(id))
    }

    /// Extracts a 32-character Chrome Web Store extension ID from a URL or raw ID string.
    pub fn extract_chrome_webstore_id(input: &str) -> Option<String> {
        let trimmed = input.trim();
        let is_valid_id = |s: &str| {
            s.len() == 32 && s.bytes().all(|b| (b'a'..=b'p').contains(&b))
        };
        if is_valid_id(trimmed) {
            return Some(trimmed.to_string());
        }
        // Check URL path segments & query params
        for seg in trimmed.split(['/', '?', '&', '=']) {
            if is_valid_id(seg) {
                return Some(seg.to_string());
            }
        }
        None
    }

    /// Direct exact binding of a Chromium WebView2 `runtime_id` onto an extension by its Ferrum `id`.
    pub fn set_runtime_id(&mut self, id: &str, runtime_id: String, enabled: bool) {
        if let Some(ext) = self.extensions.iter_mut().find(|e| e.id == id) {
            ext.runtime_id = runtime_id;
            ext.enabled = enabled;
            self.save();
        }
    }

    /// Parses the exact ZIP payload offset inside a CRX3 (`Cr24` v3), CRX2 (`Cr24` v2), or raw ZIP buffer.
    pub fn parse_crx_zip_offset(bytes: &[u8]) -> Option<usize> {
        if bytes.len() >= 12 && &bytes[0..4] == b"Cr24" {
            let ver = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);
            if ver == 3 {
                let hdr_len =
                    u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]) as usize;
                let offset = 12usize.checked_add(hdr_len)?;
                if offset + 4 <= bytes.len() && &bytes[offset..offset + 4] == b"PK\x03\x04" {
                    return Some(offset);
                }
            } else if ver == 2 && bytes.len() >= 16 {
                let pk_len =
                    u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]) as usize;
                let sig_len =
                    u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]) as usize;
                let offset = 16usize.checked_add(pk_len)?.checked_add(sig_len)?;
                if offset + 4 <= bytes.len() && &bytes[offset..offset + 4] == b"PK\x03\x04" {
                    return Some(offset);
                }
            }
        }
        bytes.windows(4).position(|w| w == b"PK\x03\x04")
    }

    /// Downloads & unpacks a real `.crx` extension from the Chrome Web Store into `extensions_store/<ext_id>/`
    /// WITHOUT mutating `extensions_state.json` from a background thread (zero race conditions!).
    pub fn download_and_unpack_cws(url_or_id: &str) -> Result<(String, PathBuf), String> {
        let ext_id = Self::extract_chrome_webstore_id(url_or_id).ok_or_else(|| {
            "Lien ou ID Chrome Web Store invalide (ouvre une page d'extension Chrome Web Store)."
                .to_string()
        })?;

        let endpoints = [
            format!(
                "https://clients2.google.com/service/update2/crx?response=redirect&os=win&arch=x64&os_arch=x86_64&nacl_arch=x86-64&prod=chromecrx&prodchannel=stable&prodversion=134.0.0.0&acceptformat=crx2,crx3&x=id%3D{}%26installsource%3Dondemand%26uc",
                ext_id
            ),
            format!(
                "https://clients2.google.com/service/update2/crx?response=redirect&prodversion=131.0.0.0&acceptformat=crx2,crx3&x=id%3D{}%26uc",
                ext_id
            ),
        ];

        let mut builder = ureq::AgentBuilder::new()
            .timeout_connect(std::time::Duration::from_secs(12))
            .timeout_read(std::time::Duration::from_secs(60))
            .redirects(10);
        if let Ok(connector) = native_tls::TlsConnector::new() {
            builder = builder.tls_connector(std::sync::Arc::new(connector));
        }
        let agent = builder.build();

        let mut crx_bytes = Vec::new();
        let mut last_err = String::new();
        for crx_url in &endpoints {
            match agent
                .get(crx_url)
                .set(
                    "User-Agent",
                    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/134.0.0.0 Safari/537.36",
                )
                .call()
            {
                Ok(resp) => {
                    crx_bytes.clear();
                    if let Err(e) = resp
                        .into_reader()
                        .take(80 * 1024 * 1024)
                        .read_to_end(&mut crx_bytes)
                    {
                        last_err = format!("Erreur lecture CRX : {}", e);
                        continue;
                    }
                    if Self::parse_crx_zip_offset(&crx_bytes).is_some() {
                        break;
                    }
                    last_err =
                        "Extension indisponible au téléchargement direct (CRX vide ou refusé)."
                            .to_string();
                }
                Err(e) => {
                    last_err = format!("Échec téléchargement Chrome Web Store : {}", e);
                }
            }
        }

        let zip_start = Self::parse_crx_zip_offset(&crx_bytes).ok_or_else(|| {
            if last_err.is_empty() {
                "Archive CRX invalide ou extension indisponible au téléchargement direct."
                    .to_string()
            } else {
                last_err
            }
        })?;

        let dest_dir = Self::extensions_dir().join(&ext_id);
        let _ = fs::remove_dir_all(&dest_dir);
        fs::create_dir_all(&dest_dir)
            .map_err(|e| format!("Impossible de créer le dossier d'extension : {}", e))?;

        let cursor = Cursor::new(&crx_bytes[zip_start..]);
        let mut archive = zip::ZipArchive::new(cursor)
            .map_err(|e| format!("Impossible d'ouvrir l'archive ZIP de l'extension : {}", e))?;

        for i in 0..archive.len() {
            let mut file = archive
                .by_index(i)
                .map_err(|e| format!("Erreur extraction fichier : {}", e))?;
            let Some(rel_path) = file.enclosed_name().map(|p| p.to_path_buf()) else {
                continue;
            };
            let out_path = dest_dir.join(rel_path);
            if file.is_dir() {
                let _ = fs::create_dir_all(&out_path);
            } else {
                if let Some(parent) = out_path.parent() {
                    let _ = fs::create_dir_all(parent);
                }
                let mut out_file = fs::File::create(&out_path)
                    .map_err(|e| format!("Impossible d'écrire {} : {}", out_path.display(), e))?;
                std::io::copy(&mut file, &mut out_file)
                    .map_err(|e| format!("Erreur copie fichier : {}", e))?;
            }
        }

        if !dest_dir.join("manifest.json").exists() {
            return Err("L'archive extraite ne contient pas de manifest.json valide.".to_string());
        }

        Ok((ext_id, dest_dir))
    }

    /// Force-copies an extension's unpacked folder into `extensions_active/<id>/` and patches it
    /// with Ferrum's live Chrome Extension API bridge (`chrome.tabs`, `chrome.scripting`, `chrome.alarms`, etc.).
    /// Verifies that an unpacked Chrome/WebExtension folder is 100% intact before Chromium loads it:
    /// checks valid `manifest.json`, `_locales` when `default_locale` is declared, service worker script,
    /// and declared popup HTML so WebView2 NEVER rejects a partially-copied folder!
    pub fn verify_unpacked_extension_integrity(folder: &Path) -> bool {
        let mf_path = folder.join("manifest.json");
        let Ok(raw) = fs::read_to_string(&mf_path) else {
            return false;
        };
        let Ok(mf) = serde_json::from_str::<serde_json::Value>(raw.trim_start_matches('\u{feff}')) else {
            return false;
        };
        if let Some(def_loc) = mf.get("default_locale").and_then(|v| v.as_str()) {
            let loc = def_loc.trim();
            if !loc.is_empty() {
                let exact = folder.join("_locales").join(loc).join("messages.json");
                let has_any_locale = exact.exists()
                    || fs::read_dir(folder.join("_locales"))
                        .ok()
                        .map(|mut rd| rd.next().is_some())
                        .unwrap_or(false);
                if !has_any_locale {
                    return false;
                }
            }
        }
        if let Some(sw) = mf
            .get("background")
            .and_then(|b| b.get("service_worker"))
            .and_then(|v| v.as_str())
        {
            let clean = sw.trim_start_matches('/').trim_start_matches("./");
            if !clean.is_empty() && !folder.join(clean).exists() {
                return false;
            }
        }
        for p in [
            mf.get("action").and_then(|a| a.get("default_popup")).and_then(|v| v.as_str()),
            mf.get("browser_action").and_then(|a| a.get("default_popup")).and_then(|v| v.as_str()),
            mf.get("side_panel").and_then(|a| a.get("default_path")).and_then(|v| v.as_str()),
        ]
        .into_iter()
        .flatten()
        {
            let clean = p.trim_start_matches('/').trim_start_matches("./");
            if !clean.is_empty() && !folder.join(clean).exists() {
                return false;
            }
        }
        true
    }

    /// Returns true if the active folder on disk is intact AND patched with the current `SHIM_VERSION`.
    pub fn is_active_folder_healthy(&self, id: &str) -> bool {
        let dst = self.active_folder_for(id);
        Self::verify_unpacked_extension_integrity(&dst)
            && !dst.join("__ferrum_chrome_shim.js").exists()
            && Self::has_current_shim_version(&dst)
    }

    fn has_current_shim_version(folder: &Path) -> bool {
        let marker = format!("FERRUM_SHIM_VERSION: {}", crate::ext_bridge::SHIM_VERSION);
        fs::read_to_string(folder.join("ferrum-chrome-shim.js"))
            .map(|s| s.lines().next().map(|l| l.contains(&marker)).unwrap_or(false))
            .unwrap_or(false)
    }

    /// Safely copies an extension into a brand-new unlocked runtime generation folder inside
    /// `extensions_active/<id>_r<ms>/` (NEVER calling `remove_dir_all` on a directory WebView2
    /// currently has open handles in!), patches it with `ferrum-chrome-shim.js`, and verifies integrity!
    pub fn prepare_runtime_folder_with_bridge(
        &self,
        id: &str,
        bridge: &crate::ext_bridge::ExtBridge,
        force_fresh: bool,
    ) -> Option<PathBuf> {
        let ext = self.extensions.iter().find(|e| e.id == id)?;
        if ext.builtin || !ext.enabled {
            return None;
        }
        if !force_fresh && self.is_active_folder_healthy(id) {
            return Some(self.active_folder_for(id));
        }
        // Only patch canonical active folder in-place if it ALREADY has the current shim version;
        // otherwise rebuild cleanly from `ext.source_dir` so old manifest patches are never preserved!
        let canonical = self.active_folder_for(id);
        if !force_fresh
            && Self::verify_unpacked_extension_integrity(&canonical)
            && Self::has_current_shim_version(&canonical)
        {
            let shim = bridge.build_shim_js(&ext.id);
            patch_active_extension_folder(&canonical, &shim);
            if self.is_active_folder_healthy(id) {
                return Some(canonical);
            }
        }
        let src = Self::resolve_valid_source_folder(&ext.source_dir, &ext.runtime_id, &ext.id)?;
        let active_root = Self::active_extensions_dir();
        let base_name = sanitize_folder_name(id);
        let now_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        let fresh_dir = active_root.join(format!("{}_r{}", base_name, now_ms));
        if copy_dir_recursive(&src, &fresh_dir).is_err() {
            let _ = fs::remove_dir_all(&fresh_dir);
            return None;
        }
        let shim = bridge.build_shim_js(&ext.id);
        patch_active_extension_folder(&fresh_dir, &shim);
        if Self::verify_unpacked_extension_integrity(&fresh_dir) {
            Some(fresh_dir)
        } else {
            let _ = fs::remove_dir_all(&fresh_dir);
            None
        }
    }

    /// Force-copies an extension's unpacked folder into `extensions_active/<id>/` via an atomic
    /// staging folder (used on cold boot BEFORE WebView2 starts, or delegates to fresh runtime folder).
    pub fn force_sync_active_folder_with_bridge(
        &self,
        id: &str,
        bridge: &crate::ext_bridge::ExtBridge,
    ) -> Option<PathBuf> {
        let ext = self.extensions.iter().find(|e| e.id == id)?;
        if ext.builtin || !ext.enabled {
            return None;
        }
        let src = Self::resolve_valid_source_folder(&ext.source_dir, &ext.runtime_id, &ext.id)?;
        let active_root = Self::active_extensions_dir();
        let base_name = sanitize_folder_name(id);
        let dst = active_root.join(&base_name);
        if src == dst {
            let shim = bridge.build_shim_js(&ext.id);
            patch_active_extension_folder(&dst, &shim);
            return Self::verify_unpacked_extension_integrity(&dst).then_some(dst);
        }
        let stage = active_root.join(format!(".stage_{}", base_name));
        let _ = fs::remove_dir_all(&stage);
        if copy_dir_recursive(&src, &stage).is_err() {
            let _ = fs::remove_dir_all(&stage);
            return self.prepare_runtime_folder_with_bridge(id, bridge, true);
        }
        let shim = bridge.build_shim_js(&ext.id);
        patch_active_extension_folder(&stage, &shim);
        if !Self::verify_unpacked_extension_integrity(&stage) {
            let _ = fs::remove_dir_all(&stage);
            return None;
        }
        // Try atomic swap into canonical `extensions_active/<id>/`; if WebView2 locks `dst`, fall back to unlocked `_r<ms>`!
        if (!dst.exists() || fs::remove_dir_all(&dst).is_ok())
            && fs::rename(&stage, &dst).is_ok()
            && Self::verify_unpacked_extension_integrity(&dst)
        {
            return Some(dst);
        }
        let now_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        let fallback = active_root.join(format!("{}_r{}", base_name, now_ms));
        if fs::rename(&stage, &fallback).is_ok() && Self::verify_unpacked_extension_integrity(&fallback) {
            Some(fallback)
        } else {
            let _ = fs::remove_dir_all(&stage);
            None
        }
    }

    /// Atomically resets WebView2's MV3 Service Worker storage (`Database` + `ScriptCache` + `CacheStorage`
    /// TOGETHER — NEVER deleting `ScriptCache` alone, which orphans `Database` entries and triggers
    /// `DidStartWorkerFail` across every MV3 extension!) whenever `SHIM_VERSION` changes.
    /// Returns `true` if the Service Worker store was reset so callers can force clean re-registration.
    pub fn invalidate_stale_sw_cache_if_needed(profile_dir: &Path) -> bool {
        let default_dir = profile_dir.join("EBWebView").join("Default");
        // Clean up any leftover renamed reset folders from previous boots
        if let Ok(entries) = fs::read_dir(&default_dir) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if name.starts_with("Service Worker._reset_") {
                    let _ = fs::remove_dir_all(entry.path());
                }
            }
        }

        let ver_path = crate::config::data_dir().join(".ext_shim_ver");
        let cur = fs::read_to_string(&ver_path).unwrap_or_default();
        if cur.trim() == crate::ext_bridge::SHIM_VERSION {
            return false;
        }

        let sw_dir = default_dir.join("Service Worker");
        if !sw_dir.exists() {
            let _ = fs::write(&ver_path, crate::ext_bridge::SHIM_VERSION);
            return true;
        }

        // Atomic rename first: on Windows NTFS, renaming the parent `Service Worker` folder either
        // moves Database + ScriptCache + CacheStorage ALL together or fails cleanly with zero damage!
        let now_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        let trash_dir = default_dir.join(format!("Service Worker._reset_{}", now_ms));
        let mut renamed = false;
        for attempt in 0..8 {
            if fs::rename(&sw_dir, &trash_dir).is_ok() {
                renamed = true;
                break;
            }
            if attempt < 7 {
                std::thread::sleep(std::time::Duration::from_millis(150));
            }
        }
        if renamed {
            let _ = fs::remove_dir_all(&trash_dir);
            let _ = fs::write(&ver_path, crate::ext_bridge::SHIM_VERSION);
            return true;
        }
        // Still locked by another live process — do NOT partially delete ScriptCache and do NOT advance .ext_shim_ver!
        false
    }

    /// Patches every active unpacked Chrome extension in `extensions_active/` with the current
    /// session's live `ExtBridge` loopback port & token BEFORE WebView2 loads them.
    /// Fast-path: skips multi-megabyte disk reads/writes when `.ext_patch_sig` AND full integrity match!
    pub fn apply_bridge_to_all_active(&mut self, bridge: &crate::ext_bridge::ExtBridge) {
        let sig_file = crate::config::data_dir().join(".ext_patch_sig");
        // If a secondary Ferrum window/process starts while the primary instance already holds
        // port 47891 and owns the live WebView2 profile, NEVER clobber extensions_active/ or
        // overwrite ferrum-chrome-shim.js with the secondary port (which dies when window #2 closes!).
        if bridge.port != 47891 {
            let primary_sig_ok = fs::read_to_string(&sig_file)
                .map(|s| {
                    let t = s.trim();
                    t.starts_with("47891:") && t.contains(crate::ext_bridge::SHIM_VERSION)
                })
                .unwrap_or(false);
            let all_healthy = self
                .extensions
                .iter()
                .filter(|e| !e.builtin && e.enabled)
                .all(|e| self.is_active_folder_healthy(&e.id));
            if primary_sig_ok && all_healthy {
                return;
            }
        }

        // Cold-boot cleanup (BEFORE WebView2 starts, zero file locks): prune old `_r*` runtime generation dirs
        if let Ok(entries) = fs::read_dir(Self::active_extensions_dir()) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if name.contains("_r") || name.starts_with(".stage_") {
                    let _ = fs::remove_dir_all(entry.path());
                }
            }
        }
        self.sync_active_dir();
        let active_ids: Vec<String> = self
            .extensions
            .iter()
            .filter(|e| !e.builtin && e.enabled)
            .map(|e| e.id.clone())
            .collect();
        let mut active_sigs: Vec<String> = self
            .extensions
            .iter()
            .filter(|e| !e.builtin && e.enabled)
            .map(|e| format!("{}@{}", e.id, e.version))
            .collect();
        active_sigs.sort_unstable();
        let tokens_fp = bridge.tokens_fingerprint(&active_ids);
        let expected_sig = format!(
            "{}:{}:{}:{}",
            bridge.port,
            tokens_fp,
            crate::ext_bridge::SHIM_VERSION,
            active_sigs.join(",")
        );
        let sig_matches = fs::read_to_string(&sig_file)
            .map(|s| s.trim() == expected_sig)
            .unwrap_or(false);

        // Verify FULL integrity (manifest + _locales + service worker + popup + shim) on every enabled extension!
        let mut broken_ids: Vec<String> = Vec::new();
        for ext in &self.extensions {
            if ext.builtin || !ext.enabled {
                continue;
            }
            if !self.is_active_folder_healthy(&ext.id) {
                broken_ids.push(ext.id.clone());
            }
        }
        for bid in &broken_ids {
            if !self.freshly_rebuilt_ids.iter().any(|x| x == bid) {
                self.freshly_rebuilt_ids.push(bid.clone());
            }
        }

        if sig_matches && self.freshly_rebuilt_ids.is_empty() && broken_ids.is_empty() {
            return;
        }

        let ids_to_process: Vec<String> = self
            .extensions
            .iter()
            .filter(|e| !e.builtin && e.enabled)
            .map(|e| e.id.clone())
            .collect();
        for eid in ids_to_process {
            let dst = self.active_folder_for(&eid);
            // Whenever signature/SHIM_VERSION changed (or integrity is broken), cleanly rebuild from
            // the untouched original source in `extensions_store/` so old manifest patches never stick!
            let must_rebuild = !sig_matches
                || self.freshly_rebuilt_ids.iter().any(|x| x == &eid)
                || dst.join("__ferrum_chrome_shim.js").exists()
                || !Self::verify_unpacked_extension_integrity(&dst);
            if must_rebuild {
                let _ = self.force_sync_active_folder_with_bridge(&eid, bridge);
            } else {
                let shim = bridge.build_shim_js(&eid);
                patch_active_extension_folder(&dst, &shim);
            }
        }
        let _ = fs::write(&sig_file, &expected_sig);
    }

    /// Loads an unpacked Chrome Manifest V2/V3 extension folder containing `manifest.json`.
    pub fn install_from_folder(&mut self, folder: &Path) -> Result<Extension, String> {
        let manifest_path = folder.join("manifest.json");
        if !manifest_path.exists() {
            return Err("Aucun fichier manifest.json trouvé dans ce dossier.".to_string());
        }
        let raw = fs::read_to_string(&manifest_path)
            .map_err(|e| format!("Impossible de lire manifest.json : {}", e))?;
        let clean_raw = raw.trim_start_matches('\u{feff}');
        let manifest: ChromeManifest = serde_json::from_str(clean_raw)
            .map_err(|e| format!("manifest.json invalide : {}", e))?;

        let name = Self::resolve_i18n(folder, &manifest.default_locale, &manifest.name);
        let desc_resolved =
            Self::resolve_i18n(folder, &manifest.default_locale, &manifest.description);
        let icon_data_url = Self::extract_icon_data_url(folder, &manifest);

        let mut all_matches = Vec::new();
        let mut all_excludes = Vec::new();
        for cs in &manifest.content_scripts {
            all_matches.extend(cs.matches.clone());
            all_excludes.extend(cs.exclude_matches.clone());
        }
        // External Chrome extensions run NATIVELY via WebView2 AddBrowserExtension (extensions_active/),
        // so we never bloat extensions_state.json or IPC with megabytes of raw js_code/css_code!
        let combined_js = String::new();
        let combined_css = String::new();

        if all_matches.is_empty() {
            all_matches.push("<all_urls>".to_string());
        }

        let author = match &manifest.author {
            serde_json::Value::String(s) if !s.is_empty() => s.clone(),
            _ => "Extension Chrome".to_string(),
        };
        let perms: Vec<String> = manifest
            .permissions
            .iter()
            .filter_map(|v| v.as_str().map(|s| s.to_string()))
            .take(5)
            .collect();

        // Isolate imported Chrome / external unpacked folders inside Ferrum's permanent store
        // so external browser auto-updates can NEVER delete or break our extension files!
        let cws_id = Self::extract_chrome_webstore_id(&folder.to_string_lossy());
        let fallback_store_key = format!("custom-{}", sanitize_folder_name(&name));
        let permanent_folder =
            Self::ensure_stored_in_ferrum_store(folder, cws_id.as_deref(), &fallback_store_key);
        let (popup_path, popup_rel) = Self::extract_popup_paths(&permanent_folder, &manifest);

        let src_str = permanent_folder.to_string_lossy().to_string();
        if let Some(existing) = self.extensions.iter_mut().find(|e| {
            !e.builtin
                && (e.source_dir == src_str
                    || cws_id.as_deref().is_some_and(|cid| {
                        Self::extract_chrome_webstore_id(&e.source_dir).as_deref() == Some(cid)
                            || e.runtime_id.eq_ignore_ascii_case(cid)
                    }))
        }) {
            existing.name = name;
            existing.version = manifest.version;
            existing.description = desc_resolved;
            existing.icon_data_url = icon_data_url;
            existing.popup_path = popup_path;
            existing.popup_rel = popup_rel;
            existing.source_dir = src_str;
            existing.matches = all_matches;
            existing.exclude_matches = all_excludes;
            existing.js_code = combined_js;
            existing.css_code = combined_css;
            existing.pinned = true;
            let cloned = existing.clone();
            self.sync_active_dir();
            self.save();
            return Ok(cloned);
        }

        let ext = Extension {
            id: format!("ext-{}", Uuid::new_v4()),
            name,
            version: manifest.version,
            description: if desc_resolved.is_empty() {
                "Extension Chrome".to_string()
            } else {
                desc_resolved
            },
            author,
            icon: "puzzle".to_string(),
            icon_data_url,
            popup_path,
            popup_rel,
            runtime_id: String::new(),
            pinned: true,
            enabled: true,
            builtin: false,
            source_dir: src_str,
            matches: all_matches,
            exclude_matches: all_excludes,
            js_code: combined_js,
            css_code: combined_css,
            permissions: perms,
        };

        self.extensions.push(ext.clone());
        self.sync_active_dir();
        self.save();
        Ok(ext)
    }

    /// Automatically imports installed extensions from Google Chrome on Windows.
    pub fn import_from_local_chrome(&mut self) -> Result<usize, String> {
        let local_app = dirs::data_local_dir()
            .ok_or_else(|| "Impossible de localiser AppData\\Local".to_string())?;
        let chrome_ext_root = local_app
            .join("Google")
            .join("Chrome")
            .join("User Data")
            .join("Default")
            .join("Extensions");

        if !chrome_ext_root.exists() {
            return Err("Aucun dossier d'extensions Google Chrome trouvé.".to_string());
        }

        let mut imported = 0usize;
        if let Ok(ext_ids) = fs::read_dir(&chrome_ext_root) {
            for ext_entry in ext_ids.flatten() {
                let id_path = ext_entry.path();
                if !id_path.is_dir() {
                    continue;
                }
                if let Some(latest) = Self::latest_version_dir(&id_path) {
                    if self.install_from_folder(&latest).is_ok() {
                        imported += 1;
                    }
                }
            }
        }

        if imported == 0 {
            Err("Aucune extension Chrome compatible trouvée à importer.".to_string())
        } else {
            Ok(imported)
        }
    }

    pub fn reload_custom(&mut self) {
        let dirs: Vec<PathBuf> = self
            .extensions
            .iter()
            .filter(|e| !e.builtin && !e.source_dir.is_empty())
            .map(|e| PathBuf::from(&e.source_dir))
            .collect();
        for d in dirs {
            let _ = self.install_from_folder(&d);
        }
        self.sync_active_dir();
    }

    pub fn build_live_toggle_script(&self, id: &str) -> Option<String> {
        let ext = self.extensions.iter().find(|e| e.id == id)?;
        let id_json = serde_json::to_string(&ext.id).ok()?;
        if !ext.enabled {
            return Some(format!(
                "(function(){{ const el = document.getElementById('ferrum-ext-css-' + {id}); if (el) el.remove(); }})();",
                id = id_json
            ));
        }
        let css_json = serde_json::to_string(&ext.css_code).ok()?;
        Some(format!(
            r#"(function(){{
  const css = {css};
  if (css && css.trim()) {{
    let el = document.getElementById('ferrum-ext-css-' + {id});
    if (!el) {{
      el = document.createElement('style');
      el.id = 'ferrum-ext-css-' + {id};
      (document.head || document.documentElement).appendChild(el);
    }}
    el.textContent = css;
  }}
  try {{ {js} }} catch(e) {{ console.warn('[Ferrum Ext]', {id}, e); }}
}})();"#,
            id = id_json,
            css = css_json,
            js = ext.js_code
        ))
    }

    /// Builds injection script for Ferrum's built-in extensions (custom Chrome extensions
    /// are ALSO loaded natively by Chromium WebView2 via `with_browser_extensions_enabled(true)`!).
    pub fn build_injection_script(&self) -> String {
        let mut out = String::from(
            r#"(function(){
if(window.__FERRUM_EXT_LOADED__) return;
window.__FERRUM_EXT_LOADED__ = true;
function ferrumMatchPattern(pattern, href){
  if(!pattern || pattern === '<all_urls>' || pattern === '*://*/*' || pattern === 'http://*/*' || pattern === 'https://*/*') return true;
  try {
    const escaped = pattern.replace(/[.+?^${}()|[\]\\]/g, '\\$&').replace(/\*/g, '.*');
    return new RegExp('^' + escaped + '$', 'i').test(href);
  } catch(e){ return true; }
}
function ferrumInjectCSS(id, css){
  if(!css || !css.trim()) return;
  const run = () => {
    let el = document.getElementById('ferrum-ext-css-' + id);
    if(!el){
      el = document.createElement('style');
      el.id = 'ferrum-ext-css-' + id;
      (document.head || document.documentElement).appendChild(el);
    }
    el.textContent = css;
  };
  if(document.head || document.documentElement) run();
  else document.addEventListener('DOMContentLoaded', run, {once:true});
}
"#,
        );

        // Inject built-in extensions (Chrome extensions in extensions_active/ run natively in Chromium!)
        for ext in &self.extensions {
            if !ext.enabled || !ext.builtin {
                continue;
            }
            let matches_json = serde_json::to_string(&ext.matches)
                .unwrap_or_else(|_| "[\"<all_urls>\"]".to_string());
            let excludes_json = serde_json::to_string(&ext.exclude_matches)
                .unwrap_or_else(|_| "[]".to_string());
            let id_json = serde_json::to_string(&ext.id).unwrap_or_else(|_| "\"ext\"".to_string());
            let css_json =
                serde_json::to_string(&ext.css_code).unwrap_or_else(|_| "\"\"".to_string());
            out.push_str(&format!(
                r#"
try {{
  const __matches = {matches_json};
  const __excludes = {excludes_json};
  const __href = window.location.href || '';
  const __isExcluded = __excludes.length > 0 && __excludes.some(p => ferrumMatchPattern(p, __href));
  if (!__isExcluded && (__matches.length === 0 || __matches.some(p => ferrumMatchPattern(p, __href)))) {{
    ferrumInjectCSS({id_json}, {css_json});
    (function(){{
      {js_code}
    }})();
  }}
}} catch(err) {{ console.warn('[Ferrum Ext]', {id_json}, err); }}
"#,
                matches_json = matches_json,
                excludes_json = excludes_json,
                id_json = id_json,
                css_json = css_json,
                js_code = ext.js_code
            ));
        }

        out.push_str("\n})();\n");
        out
    }

    fn builtin_extensions() -> Vec<Extension> {
        vec![
            Extension {
                id: "ferrum-translate".to_string(),
                name: "Ferrum Translate (Traduction Complète)".to_string(),
                version: "2.0.0".to_string(),
                description: "Traduit instantanément et complètement toutes les pages web (y compris YouTube, Reddit, GitHub et Shadow DOM) en 1 clic sans recharger la page.".to_string(),
                author: "Ferrum Team".to_string(),
                icon: "translate".to_string(),
                icon_data_url: String::new(),
                popup_path: String::new(),
                popup_rel: String::new(),
                runtime_id: String::new(),
                pinned: true,
                enabled: true,
                builtin: true,
                source_dir: String::new(),
                matches: vec!["<all_urls>".to_string()],
                exclude_matches: Vec::new(),
                css_code: String::new(),
                js_code: String::new(),
                permissions: vec!["activeTab".to_string(), "translate".to_string()],
            },
            Extension {
                id: "ferrum-adblock".to_string(),
                name: "Ferrum Shield (Anti-Pub & Trackers)".to_string(),
                version: "1.4.0".to_string(),
                description: "Bloque automatiquement les publicités, bannières intrusives et traqueurs sur tous les sites web.".to_string(),
                author: "Ferrum Team".to_string(),
                icon: "shield".to_string(),
                icon_data_url: String::new(),
                popup_path: String::new(),
                popup_rel: String::new(),
                runtime_id: String::new(),
                pinned: false,
                enabled: true,
                builtin: true,
                source_dir: String::new(),
                matches: vec!["<all_urls>".to_string()],
                exclude_matches: vec![
                    "*://*.youtube.com/*".to_string(),
                    "*://youtube.com/*".to_string(),
                    "*://youtu.be/*".to_string(),
                ],
                css_code: r#"
iframe[src*="doubleclick"], iframe[src*="googlesyndication"], iframe[id*="google_ads"],
ins.adsbygoogle, .adsbygoogle, [id^="div-gpt-ad"], [class*="ad-banner"], [class*="ad_banner"],
[id*="taboola"], [class*="taboola"], [class*="outbrain"], .sponsored-ad {
  display: none !important;
  visibility: hidden !important;
  height: 0 !important;
}
"#.to_string(),
                js_code: String::new(),
                permissions: vec!["webRequest".to_string(), "cosmeticFilter".to_string()],
            },
            Extension {
                id: "ferrum-cookie-dismiss".to_string(),
                name: "Cookie Auto-Dismiss".to_string(),
                version: "1.4.0".to_string(),
                description: "Masque automatiquement les bannières de cookies RGPD encombrantes pour une navigation fluide.".to_string(),
                author: "Ferrum Team".to_string(),
                icon: "cookie".to_string(),
                icon_data_url: String::new(),
                popup_path: String::new(),
                popup_rel: String::new(),
                runtime_id: String::new(),
                pinned: false,
                enabled: true,
                builtin: true,
                source_dir: String::new(),
                matches: vec!["<all_urls>".to_string()],
                exclude_matches: vec![
                    "*://*.youtube.com/*".to_string(),
                    "*://youtube.com/*".to_string(),
                    "*://youtu.be/*".to_string(),
                ],
                css_code: r#"
#onetrust-banner-sdk, #didomi-host, .didomi-popup-container, #CybotCookiebotDialog,
.fc-consent-root, .qc-cmp2-container, [id*="cookie-banner"], [class*="cookie-banner"],
[id*="cookieConsent"], .cc-window {
  display: none !important;
}
body.didomi-popup-open, html.didomi-popup-open {
  overflow: auto !important;
}
"#.to_string(),
                js_code: r#"
window.addEventListener('DOMContentLoaded', () => {
  setTimeout(() => {
    const rejectSelectors = [
      '#onetrust-reject-all-handler',
      '#didomi-notice-disagree-button',
      'button[id*="reject"]',
      'button[aria-label*="Refuser"]',
      'button[aria-label*="Reject"]'
    ];
    for (const sel of rejectSelectors) {
      const btn = document.querySelector(sel);
      if (btn && btn.offsetParent !== null) { btn.click(); break; }
    }
  }, 600);
});
"#.to_string(),
                permissions: vec!["activeTab".to_string()],
            },
            Extension {
                id: "ferrum-dark-reader".to_string(),
                name: "Dark Reader Universel".to_string(),
                version: "1.4.0".to_string(),
                description: "Force un mode sombre élégant et reposant sur les sites qui ne proposent qu'un thème clair (effet immédiat).".to_string(),
                author: "Ferrum Team".to_string(),
                icon: "moon".to_string(),
                icon_data_url: String::new(),
                popup_path: String::new(),
                popup_rel: String::new(),
                runtime_id: String::new(),
                pinned: true,
                enabled: false,
                builtin: true,
                source_dir: String::new(),
                matches: vec!["<all_urls>".to_string()],
                exclude_matches: Vec::new(),
                css_code: r#"
html {
  filter: invert(92%) hue-rotate(180deg) !important;
  background: #111 !important;
}
img, video, picture, canvas, svg, iframe, [style*="background-image"] {
  filter: invert(100%) hue-rotate(180deg) !important;
}
"#.to_string(),
                js_code: String::new(),
                permissions: vec!["activeTab".to_string()],
            },
            Extension {
                id: "ferrum-video-speed".to_string(),
                name: "Contrôleur Vidéo & PiP+".to_string(),
                version: "1.4.0".to_string(),
                description: "Raccourcis rapides sur toutes les vidéos HTML5 : Alt+V (vitesse 1x→2x) et Alt+I (Picture-in-Picture).".to_string(),
                author: "Ferrum Team".to_string(),
                icon: "video".to_string(),
                icon_data_url: String::new(),
                popup_path: String::new(),
                popup_rel: String::new(),
                runtime_id: String::new(),
                pinned: false,
                enabled: true,
                builtin: true,
                source_dir: String::new(),
                matches: vec!["<all_urls>".to_string()],
                exclude_matches: Vec::new(),
                css_code: String::new(),
                js_code: r#"
if (!window.__ferrumVidBound) {
  window.__ferrumVidBound = true;
  window.addEventListener('keydown', (e) => {
    if (!e.altKey) return;
    const video = document.querySelector('video');
    if (!video) return;
    if (e.key.toLowerCase() === 'v') {
      e.preventDefault();
      const speeds = [1, 1.25, 1.5, 2];
      const next = speeds[(speeds.indexOf(video.playbackRate) + 1) % speeds.length];
      video.playbackRate = next;
      const toast = document.createElement('div');
      toast.textContent = 'Vitesse vidéo : ' + next + 'x';
      Object.assign(toast.style, {
        position:'fixed', top:'20px', right:'20px', zIndex:'2147483647',
        background:'rgba(24,25,28,0.94)', color:'#fff', padding:'8px 14px',
        borderRadius:'10px', fontFamily:'"Segoe UI",system-ui,sans-serif', fontSize:'13px',
        boxShadow:'0 6px 20px rgba(0,0,0,0.4)'
      });
      document.body.appendChild(toast);
      setTimeout(() => toast.remove(), 1400);
    } else if (e.key.toLowerCase() === 'i' && document.pictureInPictureEnabled) {
      e.preventDefault();
      if (document.pictureInPictureElement) document.exitPictureInPicture().catch(()=>{});
      else video.requestPictureInPicture().catch(()=>{});
    }
  });
}
"#.to_string(),
                permissions: vec!["activeTab".to_string()],
            },
            Extension {
                id: "ferrum-quick-translate".to_string(),
                name: "Traduction Instantanée sur Place".to_string(),
                version: "1.4.0".to_string(),
                description: "Appuie sur Alt+T pour traduire instantanément le texte de la page sans recharger ni quitter le site.".to_string(),
                author: "Ferrum Team".to_string(),
                icon: "translate".to_string(),
                icon_data_url: String::new(),
                popup_path: String::new(),
                popup_rel: String::new(),
                runtime_id: String::new(),
                pinned: false,
                enabled: true,
                builtin: true,
                source_dir: String::new(),
                matches: vec!["<all_urls>".to_string()],
                exclude_matches: Vec::new(),
                css_code: String::new(),
                js_code: r#"
if (!window.__ferrumTransBound) {
  window.__ferrumTransBound = true;
  window.addEventListener('keydown', (e) => {
    if (e.altKey && e.key.toLowerCase() === 't') {
      e.preventDefault();
      if (window.__ferrumTranslatePage) window.__ferrumTranslatePage('fr');
    }
  });
}
"#.to_string(),
                permissions: vec!["activeTab".to_string()],
            },
        ]
    }
}

fn sanitize_folder_name(id: &str) -> String {
    id.chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect()
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> std::io::Result<()> {
    copy_dir_recursive_inner(src, dst, true)
}

fn copy_dir_recursive_inner(src: &Path, dst: &Path, is_root: bool) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        // Chromium/WebView2 AddBrowserExtension rejects ANY root file/folder starting with `_`
        // except `_locales` (e.g. Chrome's `_metadata/` causes E_ACCESSDENIED!).
        if is_root && name_str.starts_with('_') && name_str != "_locales" {
            continue;
        }
        let ty = entry.file_type()?;
        let dst_path = dst.join(&name);
        if ty.is_dir() {
            copy_dir_recursive_inner(&entry.path(), &dst_path, false)?;
        } else if ty.is_file() {
            let mut copied = false;
            let mut last_err = None;
            for _ in 0..3 {
                match fs::copy(entry.path(), &dst_path) {
                    Ok(_) => {
                        copied = true;
                        break;
                    }
                    Err(e) => {
                        last_err = Some(e);
                        std::thread::sleep(std::time::Duration::from_millis(35));
                    }
                }
            }
            if !copied {
                return Err(last_err.unwrap_or_else(|| std::io::Error::other("copy failed")));
            }
        }
    }
    Ok(())
}

/// Non-destructively patches an active unpacked extension copy inside `extensions_active/<id>/`
/// (leaving `extensions_store/` untouched) so BOTH its MV3 Service Worker AND its Popup/Options
/// pages have full native `chrome.tabs`, `chrome.scripting`, `chrome.alarms`, `chrome.windows`,
/// and `chrome.action` bridged live to Ferrum!
/// IMPORTANT: Filename MUST NOT start with `_` (`ferrum-chrome-shim.js`) because WebView2's
/// `AddBrowserExtension` rejects underscore-prefixed root filenames with `E_ACCESSDENIED`!
fn patch_active_extension_folder(folder: &Path, shim_js: &str) {
    // Remove any legacy underscore-prefixed files/folders that would break AddBrowserExtension!
    let _ = fs::remove_file(folder.join("__ferrum_chrome_shim.js"));
    let _ = fs::remove_dir_all(folder.join("_metadata"));

    let shim_path = folder.join("ferrum-chrome-shim.js");
    let _ = fs::write(&shim_path, shim_js);

    // Stage hidden MV3 Service Worker wake-up relay page (CSP-compliant external script,
    // strictly excluded from web_accessible_resources!)
    let relay_html = "<!DOCTYPE html><html><head><meta charset=\"utf-8\"><script src=\"/ferrum-relay.js\"></script></head><body></body></html>\n";
    let relay_js = r##"(function () {
  function dispatchFromHash() {
    try {
      const raw = (window.location.hash || '').replace(/^#/, '');
      if (!raw) return;
      const msg = JSON.parse(decodeURIComponent(raw));
      if (!msg || msg.__ferrum_internal_relay !== true) return;
      if (typeof chrome !== 'undefined' && chrome.runtime && typeof chrome.runtime.sendMessage === 'function') {
        chrome.runtime.sendMessage(msg, function () { void chrome.runtime.lastError; });
      }
    } catch (_) {}
  }
  window.addEventListener('hashchange', dispatchFromHash);
  dispatchFromHash();
})();
"##;
    let _ = fs::write(folder.join("ferrum-relay.html"), relay_html);
    let _ = fs::write(folder.join("ferrum-relay.js"), relay_js);

    let manifest_path = folder.join("manifest.json");
    let Ok(raw_manifest) = fs::read_to_string(&manifest_path) else {
        return;
    };
    let Ok(mut mf) = serde_json::from_str::<serde_json::Value>(raw_manifest.trim_start_matches('\u{feff}')) else {
        return;
    };

    // 1. Grant ONLY the loopback bridge origin (`http://127.0.0.1/*`) — NEVER inject broad
    //    `http://*/*` or `https://*/*` permissions and NEVER auto-promote `optional_host_permissions`!
    let mv = mf.get("manifest_version").and_then(|v| v.as_u64()).unwrap_or(3);
    let perm_key = if mv >= 3 { "host_permissions" } else { "permissions" };
    if let Some(obj) = mf.as_object_mut() {
        obj.remove("browser_specific_settings");
        obj.remove("applications");
        let bridge_host = "http://127.0.0.1/*";
        let arr = obj
            .entry(perm_key.to_string())
            .or_insert_with(|| serde_json::Value::Array(Vec::new()));
        if let Some(list) = arr.as_array_mut() {
            if !list.iter().any(|v| v.as_str() == Some(bridge_host)) {
                list.push(serde_json::Value::String(bridge_host.to_string()));
            }
        }
        // For action.onClicked extensions without a default_popup or static content_scripts (e.g. Widilo!),
        // ensure their bundled `content-scripts/popup.js` runs natively in Chromium's isolated world
        // so clicking their toolbar icon opens their real in-page drawer immediately!
        let has_popup_or_panel = obj
            .get("action")
            .and_then(|a| a.get("default_popup"))
            .and_then(|v| v.as_str())
            .map(|s| !s.is_empty())
            .unwrap_or(false)
            || obj
                .get("browser_action")
                .and_then(|a| a.get("default_popup"))
                .and_then(|v| v.as_str())
                .map(|s| !s.is_empty())
                .unwrap_or(false)
            || obj
                .get("side_panel")
                .and_then(|a| a.get("default_path"))
                .and_then(|v| v.as_str())
                .map(|s| !s.is_empty())
                .unwrap_or(false);
        let has_static_cs = obj
            .get("content_scripts")
            .and_then(|v| v.as_array())
            .map(|a| !a.is_empty())
            .unwrap_or(false);
        if !has_popup_or_panel && !has_static_cs && folder.join("content-scripts").join("popup.js").exists() {
            obj.insert(
                "content_scripts".to_string(),
                serde_json::json!([{
                    "matches": ["http://*/*", "https://*/*"],
                    "js": ["content-scripts/popup.js"],
                    "run_at": "document_idle"
                }]),
            );
        }
    }
    sanitize_web_accessible_resources(folder, &mut mf);
    if let Ok(patched_mf) = serde_json::to_string_pretty(&mf) {
        let _ = fs::write(&manifest_path, patched_mf);
    }

    // 2. Prepend shim loader into MV3 Service Worker (or MV2 background scripts)
    if let Some(bg) = mf.get("background") {
        if let Some(sw) = bg.get("service_worker").and_then(|v| v.as_str()) {
            let sw_clean = sw.trim_start_matches('/').trim_start_matches("./");
            let sw_path = folder.join(sw_clean);
            if let Ok(sw_code) = fs::read_to_string(&sw_path) {
                let migrated = sw_code.replace("__ferrum_chrome_shim.js", "ferrum-chrome-shim.js");
                if !migrated.contains("ferrum-chrome-shim.js") {
                    let is_module = bg.get("type").and_then(|v| v.as_str()) == Some("module");
                    let prefix = if is_module {
                        "import \"/ferrum-chrome-shim.js\";\n"
                    } else {
                        "try{importScripts(\"/ferrum-chrome-shim.js\");}catch(_){}\n"
                    };
                    let _ = fs::write(&sw_path, format!("{}{}", prefix, migrated));
                } else if migrated != sw_code {
                    let _ = fs::write(&sw_path, migrated);
                }
            }
        }
        if let Some(scripts) = bg.get("scripts").and_then(|v| v.as_array()) {
            if let Some(first) = scripts.first().and_then(|v| v.as_str()) {
                let p = folder.join(first.trim_start_matches('/').trim_start_matches("./"));
                if let Ok(code) = fs::read_to_string(&p) {
                    if !code.contains("__FERRUM_EXT_BRIDGE_READY__") {
                        let _ = fs::write(&p, format!("{}\n{}", shim_js, code));
                    }
                }
            }
        }
    }

    // 3. Inject <script src="/ferrum-chrome-shim.js"></script> into popup & options HTML pages
    let mut html_targets: Vec<String> = Vec::new();
    for rel in [
        mf.get("action").and_then(|a| a.get("default_popup")).and_then(|v| v.as_str()),
        mf.get("browser_action").and_then(|a| a.get("default_popup")).and_then(|v| v.as_str()),
        mf.get("options_page").and_then(|v| v.as_str()),
        mf.get("options_ui").and_then(|a| a.get("page")).and_then(|v| v.as_str()),
        mf.get("background").and_then(|a| a.get("page")).and_then(|v| v.as_str()),
        mf.get("side_panel").and_then(|a| a.get("default_path")).and_then(|v| v.as_str()),
    ]
    .into_iter()
    .flatten()
    {
        if !rel.is_empty() && !html_targets.iter().any(|x| x == rel) {
            html_targets.push(rel.to_string());
        }
    }
    for rel in html_targets {
        let hp = folder.join(rel.trim_start_matches('/').trim_start_matches("./"));
        if let Ok(h) = fs::read_to_string(&hp) {
            let migrated = h.replace("__ferrum_chrome_shim.js", "ferrum-chrome-shim.js");
            if !migrated.contains("ferrum-chrome-shim.js") {
                let tag = "<script src=\"/ferrum-chrome-shim.js\"></script>";
                let patched = if let Some(pos) = migrated.to_lowercase().find("<head>") {
                    format!("{}{}{}", &migrated[..pos + 6], tag, &migrated[pos + 6..])
                } else if let Some(pos) = migrated.to_lowercase().find("<head ") {
                    if let Some(gt) = migrated[pos..].find('>') {
                        let ins = pos + gt + 1;
                        format!("{}{}{}", &migrated[..ins], tag, &migrated[ins..])
                    } else {
                        format!("{}{}", tag, migrated)
                    }
                } else {
                    format!("{}{}", tag, migrated)
                };
                let _ = fs::write(&hp, patched);
            } else if migrated != h {
                let _ = fs::write(&hp, migrated);
            }
        }
    }
}

fn simple_glob_match(pattern: &str, text: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    let t: Vec<char> = text.chars().collect();
    let (mut pi, mut ti) = (0usize, 0usize);
    let (mut star_pi, mut star_ti) = (None, 0usize);
    while ti < t.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == t[ti]) {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star_pi = Some(pi);
            star_ti = ti;
            pi += 1;
        } else if let Some(sp) = star_pi {
            pi = sp + 1;
            star_ti += 1;
            ti = star_ti;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

/// Returns true if a `web_accessible_resources` pattern would expose any Ferrum internal
/// extension file (`ferrum-chrome-shim.js`, `ferrum-relay.html`, `ferrum-relay.js`) to websites.
fn war_pattern_matches_shim(raw_pat: &str) -> bool {
    let clean = raw_pat
        .trim()
        .trim_start_matches("./")
        .trim_start_matches('/')
        .to_ascii_lowercase();
    if clean.is_empty() {
        return false;
    }
    let collapsed = clean.replace("**/", "*");
    for internal in [
        "ferrum-chrome-shim.js",
        "ferrum-relay.html",
        "ferrum-relay.js",
    ] {
        if simple_glob_match(&clean, internal) || simple_glob_match(&collapsed, internal) {
            return true;
        }
    }
    false
}

/// Replaces any overly broad `web_accessible_resources` pattern that matches `ferrum-chrome-shim.js`
/// with explicit sibling files/subdirectories so legitimate extension resources remain accessible
/// while `ferrum-chrome-shim.js` (and `manifest.json`) can NEVER be fetched by websites!
fn expand_safe_war_pattern(folder: &Path, raw_pat: &str) -> Vec<String> {
    let clean = raw_pat
        .trim()
        .trim_start_matches("./")
        .trim_start_matches('/');
    if !clean.contains('*') && !clean.contains('?') {
        // Explicit reference to ferrum-chrome-shim.js -> drop completely.
        return Vec::new();
    }
    let pat_lower = clean.to_ascii_lowercase().replace("**/", "*");
    let suffix = pat_lower
        .rsplit_once('*')
        .map(|(_, s)| s)
        .filter(|s| !s.is_empty() && !s.contains('/'));
    let mut out = Vec::new();
    let Ok(entries) = fs::read_dir(folder) else {
        return out;
    };
    let mut names: Vec<(String, bool)> = entries
        .flatten()
        .map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            let is_dir = e.file_type().map(|ft| ft.is_dir()).unwrap_or(false);
            (name, is_dir)
        })
        .collect();
    names.sort_by(|a, b| a.0.cmp(&b.0));

    for (name, is_dir) in names {
        let lower = name.to_ascii_lowercase();
        if lower == "ferrum-chrome-shim.js"
            || lower == "__ferrum_chrome_shim.js"
            || lower == "ferrum-relay.html"
            || lower == "ferrum-relay.js"
            || lower == "manifest.json"
            || lower == "_metadata"
        {
            continue;
        }
        if is_dir {
            let sub = match suffix {
                Some(sfx) => format!("{}/*{}", name, sfx),
                None => format!("{}/*", name),
            };
            out.push(sub);
        } else if simple_glob_match(&pat_lower, &lower) {
            out.push(name);
        }
    }
    out
}

fn sanitize_war_resource_list(folder: &Path, arr: &mut Vec<serde_json::Value>) {
    let needs_fix = arr
        .iter()
        .filter_map(|v| v.as_str())
        .any(war_pattern_matches_shim);
    if !needs_fix {
        return;
    }
    let mut rebuilt: Vec<serde_json::Value> = Vec::new();
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    for item in arr.iter() {
        let Some(pat) = item.as_str() else {
            rebuilt.push(item.clone());
            continue;
        };
        if war_pattern_matches_shim(pat) {
            for safe in expand_safe_war_pattern(folder, pat) {
                if !war_pattern_matches_shim(&safe) && seen.insert(safe.clone()) {
                    rebuilt.push(serde_json::Value::String(safe));
                }
            }
        } else if seen.insert(pat.to_string()) {
            rebuilt.push(serde_json::Value::String(pat.to_string()));
        }
    }
    *arr = rebuilt;
}

/// Ensures `web_accessible_resources` (both MV2 string arrays and MV3 object arrays)
/// never exposes `ferrum-chrome-shim.js` to web origins.
fn sanitize_web_accessible_resources(folder: &Path, mf: &mut serde_json::Value) {
    let Some(war) = mf.get_mut("web_accessible_resources") else {
        return;
    };
    match war {
        serde_json::Value::Array(items) => {
            let is_mv2_strings = items.iter().all(|v| v.is_string());
            if is_mv2_strings {
                sanitize_war_resource_list(folder, items);
            } else {
                for entry in items.iter_mut() {
                    if let Some(res_arr) = entry.get_mut("resources").and_then(|r| r.as_array_mut())
                    {
                        sanitize_war_resource_list(folder, res_arr);
                    }
                }
            }
        }
        serde_json::Value::Object(obj) => {
            if let Some(res_arr) = obj.get_mut("resources").and_then(|r| r.as_array_mut()) {
                sanitize_war_resource_list(folder, res_arr);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_crx3_and_crx2_header_offset_parsing() {
        // Synthetic CRX3 buffer: "Cr24" + version=3 + header_size=6 + 6 fake bytes + "PK\x03\x04"
        let mut crx3 = Vec::new();
        crx3.extend_from_slice(b"Cr24");
        crx3.extend_from_slice(&3u32.to_le_bytes());
        crx3.extend_from_slice(&6u32.to_le_bytes());
        crx3.extend_from_slice(b"PK\x03\x04xx"); // decoy PK inside header!
        crx3.extend_from_slice(b"PK\x03\x04realzip");
        assert_eq!(ExtensionManager::parse_crx_zip_offset(&crx3), Some(18));

        // Synthetic CRX2 buffer: "Cr24" + version=2 + pk_len=4 + sig_len=3 + 7 bytes + "PK\x03\x04"
        let mut crx2 = Vec::new();
        crx2.extend_from_slice(b"Cr24");
        crx2.extend_from_slice(&2u32.to_le_bytes());
        crx2.extend_from_slice(&4u32.to_le_bytes());
        crx2.extend_from_slice(&3u32.to_le_bytes());
        crx2.extend_from_slice(b"1234567");
        crx2.extend_from_slice(b"PK\x03\x04zip2");
        assert_eq!(ExtensionManager::parse_crx_zip_offset(&crx2), Some(23));

        // Chrome Web Store ID extraction
        assert_eq!(
            ExtensionManager::extract_chrome_webstore_id(
                "https://chromewebstore.google.com/detail/dark-reader/eimadpbcbfnmbkopoojfekhnkhdbieeh?hl=fr"
            ),
            Some("eimadpbcbfnmbkopoojfekhnkhdbieeh".to_string())
        );
    }

    #[test]
    fn test_extension_integrity_catches_missing_locales_and_preserves_enabled() {
        let tmp = std::env::temp_dir().join(format!("ferrum_ext_int_{}", Uuid::new_v4()));
        let _ = fs::create_dir_all(&tmp);
        fs::write(
            tmp.join("manifest.json"),
            r#"{"manifest_version":3,"name":"__MSG_extName__","version":"1.0","default_locale":"en","action":{"default_popup":"popup.html"}}"#,
        )
        .unwrap();
        fs::write(tmp.join("popup.html"), "<html></html>").unwrap();
        // Missing _locales MUST fail integrity check!
        assert!(!ExtensionManager::verify_unpacked_extension_integrity(&tmp));
        // Adding _locales/en/messages.json MUST pass integrity check!
        fs::create_dir_all(tmp.join("_locales").join("en")).unwrap();
        fs::write(
            tmp.join("_locales").join("en").join("messages.json"),
            r#"{"extName":{"message":"Demo"}}"#,
        )
        .unwrap();
        assert!(ExtensionManager::verify_unpacked_extension_integrity(&tmp));
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_sanitize_web_accessible_resources_blocks_shim_exposure() {
        assert!(war_pattern_matches_shim("*"));
        assert!(war_pattern_matches_shim("/*"));
        assert!(war_pattern_matches_shim("*.js"));
        assert!(war_pattern_matches_shim("**/*.js"));
        assert!(war_pattern_matches_shim("ferrum-chrome-shim.js"));
        assert!(war_pattern_matches_shim("/ferrum-chrome-shim.js"));
        assert!(war_pattern_matches_shim("ferrum-relay.html"));
        assert!(war_pattern_matches_shim("ferrum-relay.js"));
        assert!(war_pattern_matches_shim("*.html"));
        assert!(!war_pattern_matches_shim("images/*"));
        assert!(!war_pattern_matches_shim("web_accessible_resources/noop.js"));
        assert!(!war_pattern_matches_shim("/strictblock.html"));

        let tmp = std::env::temp_dir().join(format!("ferrum_war_sec_{}", Uuid::new_v4()));
        let _ = fs::create_dir_all(tmp.join("assets"));
        fs::write(tmp.join("ferrum-chrome-shim.js"), "// secret").unwrap();
        fs::write(tmp.join("manifest.json"), "{}").unwrap();
        fs::write(tmp.join("content.js"), "// ok").unwrap();
        fs::write(tmp.join("style.css"), "body{}").unwrap();

        // MV3 wildcard `["*.js"]` -> expands to `content.js` + `assets/*.js`, NEVER `ferrum-chrome-shim.js`
        let mut mf_mv3 = serde_json::json!({
            "manifest_version": 3,
            "web_accessible_resources": [{
                "matches": ["<all_urls>"],
                "resources": ["*.js", "/ferrum-chrome-shim.js"]
            }]
        });
        sanitize_web_accessible_resources(&tmp, &mut mf_mv3);
        let res: Vec<&str> = mf_mv3["web_accessible_resources"][0]["resources"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|v| v.as_str())
            .collect();
        assert!(res.contains(&"content.js"));
        assert!(res.contains(&"assets/*.js"));
        assert!(!res.iter().any(|p| war_pattern_matches_shim(p)));
        assert!(!res.contains(&"manifest.json"));

        // MV2 wildcard `["*"]` -> expands safely without shim or manifest.json
        let mut mf_mv2 = serde_json::json!({
            "manifest_version": 2,
            "web_accessible_resources": ["*"]
        });
        sanitize_web_accessible_resources(&tmp, &mut mf_mv2);
        let res2: Vec<&str> = mf_mv2["web_accessible_resources"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|v| v.as_str())
            .collect();
        assert!(res2.contains(&"content.js"));
        assert!(res2.contains(&"style.css"));
        assert!(res2.contains(&"assets/*"));
        assert!(!res2.iter().any(|p| war_pattern_matches_shim(p)));
        assert!(!res2.contains(&"manifest.json"));

        // Verify patch_active_extension_folder writes the new shim and sanitizes manifest.json on disk
        fs::write(
            tmp.join("manifest.json"),
            r#"{"manifest_version":3,"name":"Demo","version":"1.0","web_accessible_resources":[{"matches":["<all_urls>"],"resources":["*.js"]}]}"#,
        )
        .unwrap();
        let fake_shim = "/* v12 */\n(function(G){const __proto='';})();";
        patch_active_extension_folder(&tmp, fake_shim);
        let written_shim = fs::read_to_string(tmp.join("ferrum-chrome-shim.js")).unwrap();
        assert_eq!(written_shim, fake_shim);
        let written_mf: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(tmp.join("manifest.json")).unwrap()).unwrap();
        let disk_res: Vec<&str> = written_mf["web_accessible_resources"][0]["resources"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|v| v.as_str())
            .collect();
        assert!(disk_res.contains(&"content.js"));
        assert!(!disk_res.iter().any(|p| war_pattern_matches_shim(p)));

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_patch_manifest_adds_only_loopback_and_preserves_optional_hosts() {
        let tmp = std::env::temp_dir().join(format!("ferrum_perm_min_{}", Uuid::new_v4()));
        let _ = fs::create_dir_all(&tmp);
        fs::write(
            tmp.join("manifest.json"),
            r#"{
                "manifest_version": 3,
                "name": "MinimalPermExt",
                "version": "1.0",
                "permissions": ["tabs", "storage"],
                "optional_host_permissions": ["http://*/*", "https://*/*", "https://example.org/*"]
            }"#,
        )
        .unwrap();

        patch_active_extension_folder(&tmp, "/* shim */");
        let mf: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(tmp.join("manifest.json")).unwrap()).unwrap();
        let hosts: Vec<&str> = mf["host_permissions"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|v| v.as_str())
            .collect();
        assert_eq!(hosts, vec!["http://127.0.0.1/*"]);
        assert!(!hosts.contains(&"http://*/*"));
        assert!(!hosts.contains(&"https://*/*"));
        assert!(!hosts.contains(&"https://example.org/*"));
        let opt_hosts: Vec<&str> = mf["optional_host_permissions"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|v| v.as_str())
            .collect();
        assert_eq!(
            opt_hosts,
            vec!["http://*/*", "https://*/*", "https://example.org/*"]
        );

        // Verify stale shim version detection triggers clean rebuild
        assert!(!ExtensionManager::has_current_shim_version(&tmp));
        let fresh_shim = format!(
            "/* Ferrum Native Chrome Extension API Bridge (FERRUM_SHIM_VERSION: {}) */\n(function(){{}})();",
            crate::ext_bridge::SHIM_VERSION
        );
        patch_active_extension_folder(&tmp, &fresh_shim);
        assert!(ExtensionManager::has_current_shim_version(&tmp));

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    #[ignore]
    fn test_live_cws_download_dark_reader() {
        let (ext_id, dir) =
            ExtensionManager::download_and_unpack_cws("eimadpbcbfnmbkopoojfekhnkhdbieeh")
                .expect("Live CWS download failed");
        assert_eq!(ext_id, "eimadpbcbfnmbkopoojfekhnkhdbieeh");
        assert!(dir.join("manifest.json").exists());
    }
}
