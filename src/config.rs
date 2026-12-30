use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use uuid::Uuid;

/// Supported Ferrum UI languages (top global languages + Turkish).
pub const SUPPORTED_UI_LANGS: &[&str] = &["fr", "en", "tr", "es", "de", "it", "pt", "nl", "ar", "ru"];

/// Normalizes a Windows / BCP-47 locale tag (e.g. `"tr-TR"`, `"fr_FR"`, `"pt-BR"`) into a supported 2-letter code.
pub fn normalize_os_locale(raw: &str) -> String {
    let primary = raw
        .trim()
        .split(['-', '_', '.'])
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    if SUPPORTED_UI_LANGS.contains(&primary.as_str()) {
        primary
    } else {
        "en".to_string()
    }
}

/// Detects the current Windows user's display/locale language in < 0.05 ms via Win32 `GetUserDefaultLocaleName`.
#[cfg(target_os = "windows")]
pub fn detect_windows_language() -> String {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetUserDefaultLocaleName(buf: *mut u16, len: i32) -> i32;
    }
    let mut buf = [0u16; 85];
    let n = unsafe { GetUserDefaultLocaleName(buf.as_mut_ptr(), buf.len() as i32) };
    if n > 1 {
        let len = (n as usize).saturating_sub(1).min(buf.len());
        let tag = String::from_utf16_lossy(&buf[..len]);
        return normalize_os_locale(&tag);
    }
    "en".to_string()
}

#[cfg(not(target_os = "windows"))]
pub fn detect_windows_language() -> String {
    if let Ok(lang) = std::env::var("LANG") {
        return normalize_os_locale(&lang);
    }
    "en".to_string()
}

/// Returns true when Windows has NO system HTTP proxy / PAC auto-config enabled,
/// allowing Chromium to pass `--no-proxy-server` and skip slow WPAD cold-start discovery!
#[cfg(target_os = "windows")]
#[allow(dead_code)]
pub fn is_windows_proxy_disabled() -> bool {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    const HKEY_CURRENT_USER: isize = -2147483647; // 0x80000001
    const KEY_READ: u32 = 0x20019;
    #[link(name = "advapi32")]
    extern "system" {
        fn RegOpenKeyExW(
            hkey: isize,
            subkey: *const u16,
            opts: u32,
            sam: u32,
            out: *mut isize,
        ) -> i32;
        fn RegQueryValueExW(
            hkey: isize,
            name: *const u16,
            reserved: *const u32,
            typ: *mut u32,
            data: *mut u8,
            cb: *mut u32,
        ) -> i32;
        fn RegCloseKey(hkey: isize) -> i32;
    }
    let sub: Vec<u16> = OsStr::new("Software\\Microsoft\\Windows\\CurrentVersion\\Internet Settings")
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let mut hkey: isize = 0;
    if unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, KEY_READ, &mut hkey) } != 0 {
        return false;
    }
    let val_enable: Vec<u16> = OsStr::new("ProxyEnable")
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let mut proxy_enable: u32 = 0;
    let mut cb: u32 = 4;
    let mut typ: u32 = 0;
    let rc_en = unsafe {
        RegQueryValueExW(
            hkey,
            val_enable.as_ptr(),
            std::ptr::null(),
            &mut typ,
            &mut proxy_enable as *mut u32 as *mut u8,
            &mut cb,
        )
    };
    let val_pac: Vec<u16> = OsStr::new("AutoConfigURL")
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let mut pac_cb: u32 = 0;
    let rc_pac = unsafe {
        RegQueryValueExW(
            hkey,
            val_pac.as_ptr(),
            std::ptr::null(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &mut pac_cb,
        )
    };
    unsafe {
        let _ = RegCloseKey(hkey);
    }
    let no_proxy = rc_en == 0 && proxy_enable == 0;
    let no_pac = rc_pac != 0 || pac_cb <= 2;
    no_proxy && no_pac
}

#[cfg(not(target_os = "windows"))]
#[allow(dead_code)]
pub fn is_windows_proxy_disabled() -> bool {
    false
}

/// Registers or removes Ferrum's silent Windows-login Startup Boost (`--background-prewarm`)
/// under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\FerrumStartupBoost`,
/// matching Microsoft Edge's Startup Boost so even the FIRST launch after PC reboot takes ~25ms!
#[cfg(target_os = "windows")]
pub fn sync_windows_startup_boost_registry(enable: bool) {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    const HKEY_CURRENT_USER: isize = -2147483647;
    const KEY_SET_VALUE: u32 = 0x0002;
    const REG_SZ: u32 = 1;
    #[link(name = "advapi32")]
    extern "system" {
        fn RegOpenKeyExW(
            hkey: isize,
            subkey: *const u16,
            opts: u32,
            sam: u32,
            out: *mut isize,
        ) -> i32;
        fn RegSetValueExW(
            hkey: isize,
            name: *const u16,
            reserved: u32,
            typ: u32,
            data: *const u8,
            cb: u32,
        ) -> i32;
        fn RegDeleteValueW(hkey: isize, name: *const u16) -> i32;
        fn RegCloseKey(hkey: isize) -> i32;
    }
    let sub: Vec<u16> = OsStr::new("Software\\Microsoft\\Windows\\CurrentVersion\\Run")
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let val_name: Vec<u16> = OsStr::new("FerrumStartupBoost")
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let mut hkey: isize = 0;
    if unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, KEY_SET_VALUE, &mut hkey) } != 0 {
        return;
    }
    if enable {
        let installed = dirs::data_local_dir()
            .map(|d| d.join("Programs").join("Ferrum").join("ferrum-browser.exe"));
        let target_exe = match installed {
            Some(p) if p.exists() => Some(p),
            _ => std::env::current_exe().ok(),
        };
        if let Some(exe) = target_exe {
            let cmd = format!("\"{}\" --background-prewarm", exe.to_string_lossy());
            let wide: Vec<u16> = OsStr::new(&cmd)
                .encode_wide()
                .chain(std::iter::once(0))
                .collect();
            unsafe {
                let _ = RegSetValueExW(
                    hkey,
                    val_name.as_ptr(),
                    0,
                    REG_SZ,
                    wide.as_ptr() as *const u8,
                    (wide.len() * 2) as u32,
                );
            }
        }
    } else {
        unsafe {
            let _ = RegDeleteValueW(hkey, val_name.as_ptr());
        }
    }
    unsafe {
        let _ = RegCloseKey(hkey);
    }
}

#[cfg(not(target_os = "windows"))]
pub fn sync_windows_startup_boost_registry(_enable: bool) {}

/// Returns the persistent user data directory for Ferrum Browser:
/// `%APPDATA%\FerrumBrowser` on Windows.
pub fn data_dir() -> PathBuf {
    let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    let dir = base.join("FerrumBrowser");
    let _ = fs::create_dir_all(&dir);
    dir
}

/// Returns the local app data directory for WebView2 cache & machine vault key:
/// `%LOCALAPPDATA%\FerrumBrowser` on Windows.
pub fn local_data_dir() -> PathBuf {
    let base = dirs::data_local_dir().unwrap_or_else(data_dir);
    let dir = base.join("FerrumBrowser");
    let _ = fs::create_dir_all(&dir);
    dir
}

/// Returns the default user Downloads directory.
pub fn default_downloads_dir() -> PathBuf {
    dirs::download_dir().unwrap_or_else(|| local_data_dir().join("Downloads"))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct BrowserConfig {
    /// Visual theme: "dark", "light", "midnight", "ocean"
    pub theme: String,
    /// Accent hex color (Chrome Material You style)
    pub accent_color: String,
    /// Show bookmarks bar below the address bar
    pub show_bookmarks_bar: bool,
    /// Compact toolbar mode
    pub compact_mode: bool,
    /// Search engine is exclusively Google
    pub google_safe_search: bool,
    /// UI Language: "auto" (follows Windows OS language) or "fr", "en", "tr", "es", "de", "it", "pt", "nl", "ar", "ru"
    pub ui_language: String,
    /// Google search interface language (e.g. "fr", "tr", "en")
    pub google_language: String,
    /// Fetch live Google autocomplete suggestions while typing in the Omnibox
    pub google_suggestions: bool,
    /// Startup behavior: "newtab", "restore", "custom"
    pub startup_mode: String,
    pub startup_url: String,
    /// Privacy & Performance
    pub adblock_enabled: bool,
    pub block_popups: bool,
    pub do_not_track: bool,
    /// Memory Saver: auto-hibernate inactive background tabs after N minutes (0 = disabled)
    pub memory_saver_minutes: u64,
    /// Gaming Eco Mode: drops CPU priority & WebView memory/GPU footprint when unfocused or minimized!
    pub gaming_eco_mode: bool,
    /// Instant Startup Boost: keeps a 0% CPU / 0% GPU trimmed standby shell when closed so reopening takes ~25ms!
    pub fast_startup_boost: bool,
    /// Auto-check GitHub Releases (`Sil-FK/ferrum`) in the background for new versions
    pub auto_check_updates: bool,
    /// Password Manager
    pub offer_save_passwords: bool,
    pub auto_fill_passwords: bool,
    /// Default page zoom (1.0 = 100%)
    pub default_zoom: f64,
    /// Download target directory
    pub download_dir: String,
    /// Ask where to save before downloading
    pub ask_download_location: bool,
    /// User profile (local only — never committed to Git)
    pub profile_name: String,
    pub profile_email: String,
    pub profile_avatar_data_url: String,
    /// First-run welcome / onboarding status
    pub onboarding_completed: bool,
    /// Global stats
    pub total_ads_blocked: u64,
}

impl Default for BrowserConfig {
    fn default() -> Self {
        let os_lang = detect_windows_language();
        Self {
            theme: "dark".to_string(),
            accent_color: "#8ab4f8".to_string(),
            show_bookmarks_bar: true,
            compact_mode: false,
            google_safe_search: false,
            ui_language: "auto".to_string(),
            google_language: os_lang,
            google_suggestions: true,
            startup_mode: "newtab".to_string(),
            startup_url: "https://www.google.com".to_string(),
            adblock_enabled: true,
            block_popups: false,
            do_not_track: true,
            memory_saver_minutes: 2,
            gaming_eco_mode: true,
            fast_startup_boost: true,
            auto_check_updates: true,
            offer_save_passwords: true,
            auto_fill_passwords: true,
            default_zoom: 1.0,
            download_dir: default_downloads_dir().to_string_lossy().to_string(),
            ask_download_location: false,
            profile_name: "Mon Profil".to_string(),
            profile_email: String::new(),
            profile_avatar_data_url: String::new(),
            onboarding_completed: false,
            total_ads_blocked: 0,
        }
    }
}

impl BrowserConfig {
    fn path() -> PathBuf {
        data_dir().join("settings.json")
    }

    pub fn load() -> Self {
        let p = Self::path();
        if let Ok(content) = fs::read_to_string(&p) {
            if let Ok(cfg) = serde_json::from_str::<Self>(&content) {
                return cfg;
            }
        }
        let cfg = Self::default();
        cfg.save();
        cfg
    }

    pub fn resolved_ui_language(&self) -> String {
        let raw = self.ui_language.trim().to_ascii_lowercase();
        if raw.is_empty() || raw == "auto" {
            detect_windows_language()
        } else {
            normalize_os_locale(&raw)
        }
    }

    pub fn save(&self) {
        let p = Self::path();
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(p, json);
        }
    }
}

/// Isolated Google Account browser profile (each profile has its own WebView2 cookies/Google login!).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserProfile {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub email: String,
    /// Real Google Account photo URL (`https://lh3.googleusercontent.com/...`) or custom data URL
    #[serde(default)]
    pub avatar_url: String,
    #[serde(default = "default_profile_color")]
    pub color: String,
    /// True if the user uploaded a custom local photo (prevents overwriting by Google auto-sync)
    #[serde(default)]
    pub custom_avatar: bool,
}

fn default_profile_color() -> String {
    "#1a73e8".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProfileStore {
    pub profiles: Vec<BrowserProfile>,
}

impl ProfileStore {
    fn path() -> PathBuf {
        data_dir().join("profiles.json")
    }

    /// Returns the isolated WebView2 user-data directory for a profile.
    /// `"default"` uses the original `WebView2Profile` folder so existing logins are 100% preserved!
    pub fn webview_dir_for(profile_id: &str) -> PathBuf {
        let dir = if profile_id.is_empty() || profile_id == "default" {
            local_data_dir().join("WebView2Profile")
        } else {
            let clean: String = profile_id
                .chars()
                .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
                .collect();
            local_data_dir()
                .join("WebView2Profiles")
                .join(if clean.is_empty() { "extra" } else { &clean })
        };
        let _ = fs::create_dir_all(&dir);
        dir
    }

    pub fn load(fallback_cfg: &BrowserConfig) -> Self {
        let p = Self::path();
        if let Ok(raw) = fs::read_to_string(&p) {
            if let Ok(mut parsed) = serde_json::from_str::<Self>(&raw) {
                if !parsed.profiles.is_empty() {
                    if !parsed.profiles.iter().any(|x| x.id == "default") {
                        parsed.profiles.insert(0, Self::default_profile(fallback_cfg));
                        parsed.save();
                    }
                    return parsed;
                }
            }
        }
        let store = Self {
            profiles: vec![Self::default_profile(fallback_cfg)],
        };
        store.save();
        store
    }

    fn default_profile(cfg: &BrowserConfig) -> BrowserProfile {
        BrowserProfile {
            id: "default".to_string(),
            name: if cfg.profile_name.trim().is_empty() {
                "Profil Principal".to_string()
            } else {
                cfg.profile_name.clone()
            },
            email: cfg.profile_email.clone(),
            avatar_url: cfg.profile_avatar_data_url.clone(),
            color: "#1a73e8".to_string(),
            custom_avatar: cfg.profile_avatar_data_url.starts_with("data:"),
        }
    }

    pub fn save(&self) {
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(Self::path(), json);
        }
    }

    pub fn get(&self, id: &str) -> Option<&BrowserProfile> {
        self.profiles.iter().find(|p| p.id == id)
    }

    pub fn create_profile(&mut self, name: String, color: String) -> BrowserProfile {
        let clean_name = if name.trim().is_empty() {
            format!("Profil Google {}", self.profiles.len() + 1)
        } else {
            name.trim().to_string()
        };
        let prof = BrowserProfile {
            id: format!("prof-{}", Uuid::new_v4().simple()),
            name: clean_name,
            email: String::new(),
            avatar_url: String::new(),
            color: if color.starts_with('#') {
                color
            } else {
                "#34a853".to_string()
            },
            custom_avatar: false,
        };
        self.profiles.push(prof.clone());
        self.save();
        prof
    }

    pub fn update_profile(&mut self, id: &str, name: String, email: String, color: Option<String>) {
        if let Some(p) = self.profiles.iter_mut().find(|x| x.id == id) {
            if !name.trim().is_empty() {
                p.name = name.trim().to_string();
            }
            p.email = email.trim().to_string();
            if let Some(c) = color {
                if c.starts_with('#') {
                    p.color = c;
                }
            }
            self.save();
        }
    }

    pub fn set_custom_avatar(&mut self, id: &str, data_url: String) {
        if let Some(p) = self.profiles.iter_mut().find(|x| x.id == id) {
            p.avatar_url = data_url;
            p.custom_avatar = true;
            self.save();
        }
    }

    /// Auto-syncs real Google Account name, email & avatar URL detected while browsing Google/YouTube/Gmail.
    pub fn sync_google_account(
        &mut self,
        id: &str,
        name: &str,
        email: &str,
        avatar_url: &str,
    ) -> bool {
        let Some(p) = self.profiles.iter_mut().find(|x| x.id == id) else {
            return false;
        };
        let mut changed = false;
        let clean_name = name.trim();
        let clean_email = email.trim();
        let clean_avatar = avatar_url.trim();

        if !clean_name.is_empty()
            && (p.name == "Mon Profil"
                || p.name == "Profil Principal"
                || p.name.starts_with("Profil Google")
                || (!clean_email.is_empty() && p.email.eq_ignore_ascii_case(clean_email)))
            && p.name != clean_name
        {
            p.name = clean_name.to_string();
            changed = true;
        }
        if !clean_email.is_empty() && p.email != clean_email {
            p.email = clean_email.to_string();
            changed = true;
        }
        if !clean_avatar.is_empty() && !p.custom_avatar && p.avatar_url != clean_avatar {
            p.avatar_url = clean_avatar.to_string();
            changed = true;
        }
        if changed {
            self.save();
        }
        changed
    }

    pub fn delete_profile(&mut self, id: &str) -> bool {
        if id == "default" {
            return false;
        }
        let before = self.profiles.len();
        self.profiles.retain(|p| p.id != id);
        if self.profiles.len() != before {
            let dir = Self::webview_dir_for(id);
            let _ = fs::remove_dir_all(dir);
            self.save();
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_os_locale_normalization_and_detection() {
        assert_eq!(normalize_os_locale("tr-TR"), "tr");
        assert_eq!(normalize_os_locale("fr-FR"), "fr");
        assert_eq!(normalize_os_locale("en-US"), "en");
        assert_eq!(normalize_os_locale("pt_BR.UTF-8"), "pt");
        assert_eq!(normalize_os_locale("ar-SA"), "ar");
        assert_eq!(normalize_os_locale("xx-ZZ"), "en");
        let detected = detect_windows_language();
        assert!(SUPPORTED_UI_LANGS.contains(&detected.as_str()));
    }
}
