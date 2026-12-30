use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=ferrum.rc");
    println!("cargo:rerun-if-changed=ferrum-icon.ico");

    #[cfg(target_os = "windows")]
    {
        // 1. Compile Windows .rc resource (embeds Ferrum swirl icon + Sil-FK VERSIONINFO into EXE!)
        if let Ok(out_dir) = env::var("OUT_DIR") {
            let out_path = PathBuf::from(&out_dir);
            let res_obj = out_path.join("ferrum_res.o");
            if Path::new("ferrum.rc").exists() && Path::new("ferrum-icon.ico").exists() {
                let status = Command::new("windres")
                    .args([
                        "-i",
                        "ferrum.rc",
                        "-o",
                        &res_obj.to_string_lossy(),
                        "-O",
                        "coff",
                    ])
                    .status();
                if let Ok(s) = status {
                    if s.success() && res_obj.exists() {
                        println!("cargo:rustc-link-arg={}", res_obj.display());
                    }
                }
            }

            // 2. Ensure WebView2Loader.dll is copied next to the built executable
            let target_profile_dir = out_path
                .ancestors()
                .find(|p| p.file_name().and_then(|n| n.to_str()) == Some("build"))
                .and_then(|p| p.parent());
            if let Some(profile_dir) = target_profile_dir {
                let dest_dll = profile_dir.join("WebView2Loader.dll");
                if !dest_dll.exists() {
                    if let Some(src_dll) = find_webview2_loader_dll() {
                        let _ = fs::copy(&src_dll, &dest_dll);
                        println!(
                            "cargo:warning=Copied WebView2Loader.dll from {} to {}",
                            src_dll.display(),
                            dest_dll.display()
                        );
                    }
                }
            }
        }
    }
}

#[cfg(target_os = "windows")]
fn find_webview2_loader_dll() -> Option<PathBuf> {
    let cargo_home = env::var("CARGO_HOME")
        .map(PathBuf::from)
        .ok()
        .or_else(|| env::var("USERPROFILE").ok().map(|p| PathBuf::from(p).join(".cargo")))?;

    let src_dir = cargo_home.join("registry").join("src");
    if let Ok(entries) = fs::read_dir(&src_dir) {
        for index_dir in entries.flatten() {
            if let Ok(crates) = fs::read_dir(index_dir.path()) {
                for krate in crates.flatten() {
                    let name = krate.file_name().to_string_lossy().to_string();
                    if name.starts_with("webview2-com-sys-") {
                        let candidate = krate.path().join("x64").join("WebView2Loader.dll");
                        if candidate.exists() {
                            return Some(candidate);
                        }
                        if let Some(found) = walk_for_dll(&krate.path()) {
                            return Some(found);
                        }
                    }
                }
            }
        }
    }

    if let Ok(out_dir) = env::var("OUT_DIR") {
        let out_path = PathBuf::from(&out_dir);
        if let Some(build_dir) = out_path.ancestors().nth(2) {
            if let Some(found) = walk_for_dll(build_dir) {
                return Some(found);
            }
        }
    }

    None
}

#[cfg(target_os = "windows")]
fn walk_for_dll(dir: &Path) -> Option<PathBuf> {
    let entries = fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if let Some(found) = walk_for_dll(&path) {
                return Some(found);
            }
        } else if path
            .file_name()
            .and_then(|n| n.to_str())
            .map(|n| n.eq_ignore_ascii_case("WebView2Loader.dll"))
            .unwrap_or(false)
        {
            let p_str = path.to_string_lossy().to_lowercase();
            if p_str.contains("x64") || p_str.contains("amd64") {
                return Some(path);
            }
        }
    }
    None
}
