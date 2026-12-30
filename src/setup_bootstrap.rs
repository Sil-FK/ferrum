#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! True 100% Standalone Single-File Windows Installer Bootstrap for Ferrum (by Sil-FK).
//!
//! ZERO external DLL dependencies (does NOT import WebView2Loader.dll!).
//! Extracts the compressed graphical installer UI + WebView2Loader.dll into an isolated
//! temporary directory, runs it seamlessly, and cleans up on exit.

use std::fs;
use std::io::{self, Cursor};
use std::process::Command;

const PAYLOAD_ZIP: &[u8] = include_bytes!("../target/release/ferrum-setup-payload.zip");

#[cfg(target_os = "windows")]
fn show_error_dialog(msg: &str) {
    #[link(name = "user32")]
    extern "system" {
        fn MessageBoxW(hwnd: *mut std::ffi::c_void, text: *const u16, caption: *const u16, utype: u32) -> i32;
    }
    let mut text: Vec<u16> = msg.encode_utf16().collect();
    text.push(0);
    let mut cap: Vec<u16> = "Installation — Ferrum".encode_utf16().collect();
    cap.push(0);
    unsafe {
        MessageBoxW(std::ptr::null_mut(), text.as_ptr(), cap.as_ptr(), 0x10);
    }
}

#[cfg(not(target_os = "windows"))]
fn show_error_dialog(msg: &str) {
    eprintln!("{}", msg);
}

fn run() -> Result<(), String> {
    let stage = std::env::temp_dir().join(format!("FerrumSetup_{}", std::process::id()));
    let _ = fs::remove_dir_all(&stage);
    fs::create_dir_all(&stage).map_err(|e| format!("Impossible de créer le dossier temporaire : {}", e))?;

    let mut archive = zip::ZipArchive::new(Cursor::new(PAYLOAD_ZIP))
        .map_err(|e| format!("Archive d'installation corrompue : {}", e))?;

    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| format!("Erreur lecture archive : {}", e))?;
        let Some(name) = entry.enclosed_name().map(|p| p.to_path_buf()) else {
            continue;
        };
        let out_path = stage.join(name);
        if entry.is_dir() {
            let _ = fs::create_dir_all(&out_path);
        } else {
            if let Some(parent) = out_path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let mut out_file = fs::File::create(&out_path)
                .map_err(|e| format!("Impossible d'extraire {} : {}", out_path.display(), e))?;
            io::copy(&mut entry, &mut out_file)
                .map_err(|e| format!("Erreur extraction {} : {}", out_path.display(), e))?;
        }
    }

    let ui_exe = stage.join("Ferrum-Installer-UI.exe");
    let forward_args: Vec<String> = std::env::args().skip(1).collect();
    let status = Command::new(&ui_exe)
        .args(&forward_args)
        .current_dir(&stage)
        .status()
        .map_err(|e| format!("Impossible de démarrer l'assistant d'installation : {}", e))?;

    let _ = fs::remove_dir_all(&stage);

    if !status.success() {
        return Err(format!("L'assistant s'est fermé avec le code {:?}", status.code()));
    }
    Ok(())
}

fn main() {
    if let Err(err) = run() {
        show_error_dialog(&err);
    }
}
