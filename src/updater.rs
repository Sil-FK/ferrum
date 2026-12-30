use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

pub const GITHUB_REPO: &str = "Sil-FK/ferrum";
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateInfo {
    pub version: String,
    pub tag_name: String,
    pub name: String,
    pub notes: String,
    pub html_url: String,
    pub download_url: String,
    pub asset_name: String,
    pub asset_size: u64,
    pub is_installer: bool,
    pub sha256_url: Option<String>,
    pub published_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateState {
    pub current_version: String,
    pub repo_url: String,
    /// "idle" | "checking" | "up_to_date" | "available" | "downloading" | "installing" | "error"
    pub status: String,
    pub available: Option<UpdateInfo>,
    pub bytes_downloaded: u64,
    pub total_bytes: u64,
    pub speed_bps: u64,
    pub error: String,
    pub dismissed_version: String,
}

impl Default for UpdateState {
    fn default() -> Self {
        Self {
            current_version: CURRENT_VERSION.to_string(),
            repo_url: format!("https://github.com/{}", GITHUB_REPO),
            status: "idle".to_string(),
            available: None,
            bytes_downloaded: 0,
            total_bytes: 0,
            speed_bps: 0,
            error: String::new(),
            dismissed_version: String::new(),
        }
    }
}

#[derive(Debug, Deserialize)]
struct GhRelease {
    tag_name: String,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    html_url: String,
    #[serde(default)]
    published_at: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<GhAsset>,
}

#[derive(Debug, Deserialize)]
struct GhAsset {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    size: u64,
}

/// Parses a semantic version string (e.g. `"v2.2.0"`, `"2.1.10-beta"`) into `(major, minor, patch)`.
pub fn parse_semver(raw: &str) -> (u64, u64, u64) {
    let clean = raw
        .trim()
        .trim_start_matches('v')
        .trim_start_matches('V')
        .split(['-', '+'])
        .next()
        .unwrap_or("");
    let mut parts = clean.split('.').map(|p| p.parse::<u64>().unwrap_or(0));
    (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
}

/// Returns true strictly when `latest` represents a newer SemVer release than `current`.
pub fn is_newer_version(current: &str, latest: &str) -> bool {
    parse_semver(latest) > parse_semver(current)
}

fn build_http_agent(read_timeout_secs: u64) -> ureq::Agent {
    let mut builder = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(8))
        .timeout_read(Duration::from_secs(read_timeout_secs))
        .redirects(10);
    if let Ok(connector) = native_tls::TlsConnector::new() {
        builder = builder.tls_connector(std::sync::Arc::new(connector));
    }
    builder.build()
}

/// Picks the best Windows release binary (`Ferrum-Setup*.exe` preferred, else `*-Portable*.zip`).
fn select_release_asset(assets: &[GhAsset]) -> Option<(&GhAsset, bool)> {
    let is_win_exe = |a: &&GhAsset| {
        let n = a.name.to_ascii_lowercase();
        n.ends_with(".exe") && n.contains("setup")
    };
    if let Some(exe) = assets.iter().find(is_win_exe) {
        return Some((exe, true));
    }
    if let Some(exe) = assets
        .iter()
        .find(|a| a.name.to_ascii_lowercase().ends_with(".exe"))
    {
        return Some((exe, true));
    }
    if let Some(zip) = assets.iter().find(|a| {
        let n = a.name.to_ascii_lowercase();
        n.ends_with(".zip") && n.contains("portable")
    }) {
        return Some((zip, false));
    }
    None
}

/// Parses a `SHA256SUMS.txt` file and returns the lowercase hex digest matching `filename`.
pub fn parse_sha256sums_for(content: &str, filename: &str) -> Option<String> {
    let target = filename.trim().to_ascii_lowercase();
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.split_whitespace();
        let Some(hash) = parts.next() else {
            continue;
        };
        let Some(file) = parts.next() else {
            continue;
        };
        let clean_file = file.trim_start_matches('*').to_ascii_lowercase();
        if clean_file == target && hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit()) {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

/// Queries GitHub Releases API for the latest published release of `Sil-FK/ferrum`.
/// Returns `Ok(Some(info))` if a newer version with a Windows download asset exists,
/// `Ok(None)` if already up to date (or no release published yet), or `Err` on network failure.
pub fn check_latest_release() -> Result<Option<UpdateInfo>, String> {
    let url = format!(
        "https://api.github.com/repos/{}/releases/latest",
        GITHUB_REPO
    );
    let agent = build_http_agent(12);
    let resp = match agent
        .get(&url)
        .set("User-Agent", &format!("Ferrum-Browser/{}", CURRENT_VERSION))
        .set("Accept", "application/vnd.github+json")
        .call()
    {
        Ok(r) => r,
        Err(ureq::Error::Status(404, _)) => {
            // Repository has no published Release yet — treat cleanly as up to date.
            return Ok(None);
        }
        Err(e) => {
            return Err(format!("Impossible de contacter GitHub : {}", e));
        }
    };

    let rel: GhRelease = resp
        .into_json()
        .map_err(|e| format!("Réponse GitHub invalide : {}", e))?;

    if rel.draft || rel.prerelease {
        return Ok(None);
    }

    let clean_ver = rel
        .tag_name
        .trim()
        .trim_start_matches('v')
        .trim_start_matches('V')
        .to_string();

    if !is_newer_version(CURRENT_VERSION, &clean_ver) {
        return Ok(None);
    }

    let Some((asset, is_installer)) = select_release_asset(&rel.assets) else {
        return Ok(None);
    };

    let sha256_url = rel
        .assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case("SHA256SUMS.txt"))
        .map(|a| a.browser_download_url.clone());

    let raw_notes = rel.body.unwrap_or_default();
    let notes: String = raw_notes.trim().chars().take(1200).collect();

    Ok(Some(UpdateInfo {
        version: clean_ver,
        tag_name: rel.tag_name,
        name: rel
            .name
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "Nouvelle version de Ferrum".to_string()),
        notes,
        html_url: if rel.html_url.is_empty() {
            format!("https://github.com/{}/releases", GITHUB_REPO)
        } else {
            rel.html_url
        },
        download_url: asset.browser_download_url.clone(),
        asset_name: asset.name.clone(),
        asset_size: asset.size,
        is_installer,
        sha256_url,
        published_at: rel.published_at.unwrap_or_default(),
    }))
}

/// Streams the GitHub release asset to `%TEMP%\FerrumUpdate\`, verifies SHA-256 against
/// `SHA256SUMS.txt` when available, and reports live `(bytes_downloaded, total_bytes, speed_bps)`.
pub fn download_and_verify_update<F>(info: &UpdateInfo, mut on_progress: F) -> Result<PathBuf, String>
where
    F: FnMut(u64, u64, u64),
{
    let stage_dir = std::env::temp_dir().join("FerrumUpdate");
    fs::create_dir_all(&stage_dir)
        .map_err(|e| format!("Impossible de créer le dossier temporaire : {}", e))?;

    let agent = build_http_agent(120);

    // Optional SHA-256 expected checksum from GitHub release SHA256SUMS.txt
    let expected_sha = info.sha256_url.as_deref().and_then(|u| {
        agent
            .get(u)
            .set("User-Agent", &format!("Ferrum-Browser/{}", CURRENT_VERSION))
            .call()
            .ok()
            .and_then(|r| r.into_string().ok())
            .and_then(|txt| parse_sha256sums_for(&txt, &info.asset_name))
    });

    let safe_name: String = info
        .asset_name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let final_path = stage_dir.join(&safe_name);
    let part_path = stage_dir.join(format!("{}.part", safe_name));
    let _ = fs::remove_file(&part_path);

    let resp = agent
        .get(&info.download_url)
        .set("User-Agent", &format!("Ferrum-Browser/{}", CURRENT_VERSION))
        .call()
        .map_err(|e| format!("Échec téléchargement mise à jour : {}", e))?;

    let header_len = resp
        .header("Content-Length")
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(0);
    let total_bytes = header_len.max(info.asset_size);

    let mut reader = resp.into_reader();
    let mut out_file = fs::File::create(&part_path)
        .map_err(|e| format!("Impossible de créer le fichier temporaire : {}", e))?;

    let mut hasher = Sha256::new();
    let mut buf = [0u8; 65536];
    let mut received: u64 = 0;
    let mut last_emit = Instant::now();
    let mut last_bytes: u64 = 0;
    let mut ema_bps: f64 = 0.0;

    on_progress(0, total_bytes, 0);

    loop {
        let n = reader
            .read(&mut buf)
            .map_err(|e| format!("Erreur réseau pendant le téléchargement : {}", e))?;
        if n == 0 {
            break;
        }
        out_file
            .write_all(&buf[..n])
            .map_err(|e| format!("Erreur écriture disque : {}", e))?;
        hasher.update(&buf[..n]);
        received = received.saturating_add(n as u64);

        let dt = last_emit.elapsed().as_secs_f64();
        if dt >= 0.12 {
            let inst_bps = received.saturating_sub(last_bytes) as f64 / dt;
            ema_bps = if ema_bps <= 1.0 {
                inst_bps
            } else {
                ema_bps * 0.65 + inst_bps * 0.35
            };
            on_progress(received, total_bytes.max(received), ema_bps.round() as u64);
            last_emit = Instant::now();
            last_bytes = received;
        }
    }
    let _ = out_file.flush();
    drop(out_file);

    if received == 0 {
        let _ = fs::remove_file(&part_path);
        return Err("Le fichier téléchargé est vide.".to_string());
    }

    if let Some(expected) = expected_sha {
        let actual: String = hasher
            .finalize()
            .iter()
            .map(|b| format!("{:02x}", b))
            .collect();
        if actual != expected {
            let _ = fs::remove_file(&part_path);
            return Err("Vérification SHA-256 échouée : mise à jour annulée par sécurité.".to_string());
        }
    }

    let _ = fs::remove_file(&final_path);
    fs::rename(&part_path, &final_path)
        .map_err(|e| format!("Impossible de finaliser la mise à jour : {}", e))?;

    on_progress(received, total_bytes.max(received), ema_bps.round() as u64);
    Ok(final_path)
}

/// Spawns the silent 1-click updater for the downloaded package (Setup EXE or Portable ZIP)
/// targeting the exact folder where Ferrum is currently running, then relaunches Ferrum!
pub fn launch_downloaded_update(downloaded_path: &Path, is_installer: bool) -> Result<(), String> {
    let cur_exe = std::env::current_exe()
        .map_err(|e| format!("Impossible de localiser ferrum-browser.exe : {}", e))?;
    let target_dir = cur_exe
        .parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| "Dossier d'installation introuvable.".to_string())?;
    let pid_str = std::process::id().to_string();

    if is_installer {
        Command::new(downloaded_path)
            .args([
                "--silent-update",
                "--target-dir",
                &target_dir.to_string_lossy(),
                "--relaunch",
                "--wait-pid",
                &pid_str,
            ])
            .spawn()
            .map_err(|e| format!("Impossible de lancer l'installateur de mise à jour : {}", e))?;
        return Ok(());
    }

    // Fallback: Portable ZIP extraction + silent swap & relaunch batch script
    let stage_dir = std::env::temp_dir().join(format!("FerrumZipUpd_{}", pid_str));
    let _ = fs::remove_dir_all(&stage_dir);
    fs::create_dir_all(&stage_dir)
        .map_err(|e| format!("Impossible de préparer l'extraction : {}", e))?;

    let zip_file = fs::File::open(downloaded_path)
        .map_err(|e| format!("Impossible d'ouvrir l'archive ZIP : {}", e))?;
    let mut archive = zip::ZipArchive::new(zip_file)
        .map_err(|e| format!("Archive de mise à jour invalide : {}", e))?;
    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| format!("Erreur lecture archive : {}", e))?;
        let Some(rel) = entry.enclosed_name().map(|p| p.to_path_buf()) else {
            continue;
        };
        let out = stage_dir.join(rel);
        if entry.is_dir() {
            let _ = fs::create_dir_all(&out);
        } else {
            if let Some(p) = out.parent() {
                let _ = fs::create_dir_all(p);
            }
            if let Ok(mut f) = fs::File::create(&out) {
                let _ = std::io::copy(&mut entry, &mut f);
            }
        }
    }

    let script_path = std::env::temp_dir().join(format!("ferrum_apply_update_{}.cmd", pid_str));
    let bat = format!(
        "@echo off\r\n\
         ping 127.0.0.1 -n 2 >nul\r\n\
         taskkill /F /IM ferrum-browser.exe >nul 2>&1\r\n\
         ping 127.0.0.1 -n 2 >nul\r\n\
         copy /Y \"{stage}\\ferrum-browser.exe\" \"{target}\\ferrum-browser.exe\" >nul\r\n\
         if exist \"{stage}\\WebView2Loader.dll\" copy /Y \"{stage}\\WebView2Loader.dll\" \"{target}\\WebView2Loader.dll\" >nul\r\n\
         start \"\" \"{target}\\ferrum-browser.exe\"\r\n\
         rmdir /S /Q \"{stage}\" >nul 2>&1\r\n\
         del /F /Q \"%~f0\" >nul 2>&1\r\n",
        stage = stage_dir.to_string_lossy(),
        target = target_dir.to_string_lossy(),
    );
    fs::write(&script_path, bat)
        .map_err(|e| format!("Impossible d'écrire le script de mise à jour : {}", e))?;

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        Command::new("cmd")
            .args(["/C", &script_path.to_string_lossy()])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| format!("Impossible de démarrer la mise à jour : {}", e))?;
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = script_path;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_semver_comparison() {
        assert!(is_newer_version("2.1.0", "2.2.0"));
        assert!(is_newer_version("2.1.0", "v2.1.1"));
        assert!(is_newer_version("2.1.0", "3.0.0"));
        assert!(is_newer_version("2.1.9", "2.1.10"));
        assert!(!is_newer_version("2.1.0", "2.1.0"));
        assert!(!is_newer_version("2.1.0", "v2.1.0"));
        assert!(!is_newer_version("2.2.0", "2.1.9"));
        assert!(!is_newer_version("2.1.0", "1.9.9"));
    }

    #[test]
    fn test_sha256sums_parsing() {
        let sample = "\
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  Ferrum-Setup-v2.2.0-Windows-x64.exe
aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa  Ferrum-v2.2.0-Windows-x64-Portable.zip
";
        assert_eq!(
            parse_sha256sums_for(sample, "Ferrum-Setup-v2.2.0-Windows-x64.exe").as_deref(),
            Some("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855")
        );
        assert_eq!(parse_sha256sums_for(sample, "missing.exe"), None);
    }

    #[test]
    fn test_release_asset_selection() {
        let assets = vec![
            GhAsset {
                name: "Ferrum-v2.2.0-Source-GitHub.zip".to_string(),
                browser_download_url: "https://example.com/src.zip".to_string(),
                size: 100,
            },
            GhAsset {
                name: "Ferrum-v2.2.0-Windows-x64-Portable.zip".to_string(),
                browser_download_url: "https://example.com/portable.zip".to_string(),
                size: 200,
            },
            GhAsset {
                name: "Ferrum-Setup-v2.2.0-Windows-x64.exe".to_string(),
                browser_download_url: "https://example.com/setup.exe".to_string(),
                size: 300,
            },
        ];
        let (chosen, is_inst) = select_release_asset(&assets).expect("asset");
        assert!(is_inst);
        assert_eq!(chosen.name, "Ferrum-Setup-v2.2.0-Windows-x64.exe");
    }
}
