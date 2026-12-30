#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use serde_json::Value;
use std::fs;
#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn hidden_cmd(program: &str) -> Command {
    let mut c = Command::new(program);
    #[cfg(target_os = "windows")]
    {
        c.creation_flags(CREATE_NO_WINDOW);
    }
    c
}
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy},
    window::{Icon, Window, WindowBuilder},
};
#[cfg(target_os = "windows")]
use tao::platform::windows::{WindowBuilderExtWindows, WindowExtWindows};
use wry::{
    dpi::{LogicalPosition as WryLogicalPosition, LogicalSize as WryLogicalSize, Position, Size},
    Rect, WebContext, WebViewBuilder, WebViewBuilderExtWindows,
};

#[cfg(target_os = "windows")]
fn enable_dark_titlebar(window: &Window) {
    #[link(name = "dwmapi")]
    extern "system" {
        fn DwmSetWindowAttribute(
            hwnd: isize,
            attr: u32,
            val: *const std::ffi::c_void,
            cb: u32,
        ) -> i32;
    }
    let hwnd = window.hwnd();
    let dark: u32 = 1;
    unsafe {
        // DWMWA_USE_IMMERSIVE_DARK_MODE (20 on Win10 2004+/Win11, 19 on older Win10)
        let _ = DwmSetWindowAttribute(hwnd, 20, (&dark as *const u32).cast(), 4);
        let _ = DwmSetWindowAttribute(hwnd, 19, (&dark as *const u32).cast(), 4);
    }
}

#[cfg(not(target_os = "windows"))]
fn enable_dark_titlebar(_window: &Window) {}

fn full_window_rect(window: &Window) -> Rect {
    let scale = window.scale_factor();
    let size = window.inner_size().to_logical::<f64>(scale);
    Rect {
        position: Position::Logical(WryLogicalPosition::new(0.0, 0.0)),
        size: Size::Logical(WryLogicalSize::new(size.width.max(100.0), size.height.max(100.0))),
    }
}

const INSTALLER_HTML: &str = include_str!("../ui/installer.html");
const FERRUM_EXE_BYTES: &[u8] = include_bytes!("../target/release/ferrum-browser.exe");
const WEBVIEW2_DLL_BYTES: &[u8] = include_bytes!("../target/release/WebView2Loader.dll");
const FERRUM_ICO_BYTES: &[u8] = include_bytes!("../ferrum-icon.ico");
const FERRUM_LOGO_PNG: &[u8] = include_bytes!("../assets/ferrum-logo-128.png");
const FERRUM_ICON_RGBA: &[u8] = include_bytes!("../assets/ferrum-icon-32.rgba");
const FERRUM_TASKBAR_RGBA: &[u8] = include_bytes!("../assets/ferrum-icon-48.rgba");

enum InstEvent {
    Ipc(String),
    Progress(u32, String, String),
    Done(String),
    Error(String),
}

fn default_install_dir() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("C:\\Program Files"))
        .join("Programs")
        .join("Ferrum")
}

fn build_icon() -> Option<Icon> {
    Icon::from_rgba(FERRUM_ICON_RGBA.to_vec(), 32, 32).ok()
}

fn build_taskbar_icon() -> Option<Icon> {
    Icon::from_rgba(FERRUM_TASKBAR_RGBA.to_vec(), 48, 48).ok()
}

fn ps_escape(s: &str) -> String {
    s.replace('\'', "''")
}

fn create_windows_shortcut(lnk_path: &Path, target_exe: &Path, work_dir: &Path, icon_path: &Path) {
    if let Some(parent) = lnk_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let script = format!(
        "$ws = New-Object -ComObject WScript.Shell; \
         $sc = $ws.CreateShortcut('{lnk}'); \
         $sc.TargetPath = '{exe}'; \
         $sc.WorkingDirectory = '{wd}'; \
         $sc.IconLocation = '{ico},0'; \
         $sc.Description = 'Ferrum — Navigateur ultra-rapide en Rust par Sil-FK'; \
         $sc.Save()",
        lnk = ps_escape(&lnk_path.to_string_lossy()),
        exe = ps_escape(&target_exe.to_string_lossy()),
        wd = ps_escape(&work_dir.to_string_lossy()),
        ico = ps_escape(&icon_path.to_string_lossy()),
    );
    let _ = hidden_cmd("powershell")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script])
        .status();
}

fn reg_add_sz(key: &str, value_name: Option<&str>, data: &str) {
    let mut cmd = hidden_cmd("reg");
    cmd.args(["add", key]);
    match value_name {
        Some(v) => {
            cmd.args(["/v", v]);
        }
        None => {
            cmd.arg("/ve");
        }
    }
    let _ = cmd.args(["/t", "REG_SZ", "/d", data, "/f"]).status();
}

fn reg_add_dword(key: &str, value_name: &str, data: u32) {
    let val_str = data.to_string();
    let _ = hidden_cmd("reg")
        .args([
            "add", key, "/v", value_name, "/t", "REG_DWORD", "/d", &val_str, "/f",
        ])
        .status();
}

fn register_windows_app(
    install_dir: &Path,
    exe_path: &Path,
    uninstall_bat: &Path,
    icon_path: &Path,
) {
    let exe_str = exe_path.to_string_lossy().to_string();
    let dir_str = install_dir.to_string_lossy().to_string();
    let ico_exe = format!("{},0", exe_str);
    let open_cmd = format!("\"{}\" \"%1\"", exe_str);
    let launch_cmd = format!("\"{}\"", exe_str);
    let uninst_cmd = format!("cmd /c \"{}\"", uninstall_bat.to_string_lossy());
    let est_kb = ((FERRUM_EXE_BYTES.len() + WEBVIEW2_DLL_BYTES.len() + FERRUM_ICO_BYTES.len()) / 1024) as u32;

    // Clean up legacy uninstall key so Windows Installed Apps shows a single clean "Ferrum" entry
    let _ = hidden_cmd("reg")
        .args([
            "delete",
            r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\FerrumBrowser",
            "/f",
        ])
        .status();

    // 1. Windows "Applications installées" (Uninstall entry)
    let uninst_key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\Ferrum";
    reg_add_sz(uninst_key, Some("DisplayName"), "Ferrum");
    reg_add_sz(uninst_key, Some("DisplayVersion"), env!("CARGO_PKG_VERSION"));
    reg_add_sz(uninst_key, Some("Publisher"), "Sil-FK");
    reg_add_sz(uninst_key, Some("InstallLocation"), &dir_str);
    reg_add_sz(uninst_key, Some("DisplayIcon"), &ico_exe);
    reg_add_sz(uninst_key, Some("UninstallString"), &uninst_cmd);
    reg_add_sz(uninst_key, Some("QuietUninstallString"), &uninst_cmd);
    reg_add_dword(uninst_key, "EstimatedSize", est_kb.max(1024));
    reg_add_dword(uninst_key, "NoModify", 1);
    reg_add_dword(uninst_key, "NoRepair", 1);

    // 2. App Paths so Windows Run / Shell knows ferrum-browser.exe
    let app_paths = r"HKCU\Software\Microsoft\Windows\CurrentVersion\App Paths\ferrum-browser.exe";
    reg_add_sz(app_paths, None, &exe_str);
    reg_add_sz(app_paths, Some("Path"), &dir_str);

    // 2b. Windows-login Startup Boost (~25ms first launch after reboot, 0% CPU/GPU standby!)
    let prewarm_cmd = format!("\"{}\" --background-prewarm", exe_str);
    reg_add_sz(
        r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
        Some("FerrumStartupBoost"),
        &prewarm_cmd,
    );

    // 3. ProgID for HTML documents & HTTP/HTTPS links
    let prog_id = r"HKCU\Software\Classes\FerrumHTML";
    reg_add_sz(prog_id, None, "Document HTML Ferrum");
    reg_add_sz(&format!(r"{}\DefaultIcon", prog_id), None, &ico_exe);
    reg_add_sz(&format!(r"{}\shell\open\command", prog_id), None, &open_cmd);

    // 4. Full Windows Default Browser registration (visible in Windows Settings -> Default Apps!)
    let client_key = r"HKCU\Software\Clients\StartMenuInternet\Ferrum";
    reg_add_sz(client_key, None, "Ferrum");
    reg_add_sz(&format!(r"{}\DefaultIcon", client_key), None, &ico_exe);
    reg_add_sz(
        &format!(r"{}\shell\open\command", client_key),
        None,
        &launch_cmd,
    );

    let caps_key = format!(r"{}\Capabilities", client_key);
    reg_add_sz(&caps_key, Some("ApplicationName"), "Ferrum");
    reg_add_sz(
        &caps_key,
        Some("ApplicationDescription"),
        "Ferrum — Navigateur Web ultra-rapide en Rust développé par Sil-FK",
    );
    reg_add_sz(
        &caps_key,
        Some("ApplicationIcon"),
        &icon_path.to_string_lossy(),
    );
    let url_assoc = format!(r"{}\URLAssociations", caps_key);
    reg_add_sz(&url_assoc, Some("http"), "FerrumHTML");
    reg_add_sz(&url_assoc, Some("https"), "FerrumHTML");

    let file_assoc = format!(r"{}\FileAssociations", caps_key);
    for ext in [".htm", ".html", ".shtml", ".webp", ".svg"] {
        reg_add_sz(&file_assoc, Some(ext), "FerrumHTML");
    }

    reg_add_sz(
        r"HKCU\Software\RegisteredApplications",
        Some("Ferrum"),
        r"Software\Clients\StartMenuInternet\Ferrum\Capabilities",
    );

    // Notify Windows Shell to refresh icons & registered apps cache
    let _ = hidden_cmd("ie4uinit.exe").arg("-show").status();
}

fn perform_install(
    install_dir: PathBuf,
    desktop_shortcut: bool,
    start_menu_shortcut: bool,
    proxy: EventLoopProxy<InstEvent>,
) {
    let send = |pct: u32, lbl: &str, line: &str| {
        let _ = proxy.send_event(InstEvent::Progress(pct, lbl.to_string(), line.to_string()));
    };

    send(10, "Vérification des processus...", "Arrêt propre d'une ancienne instance si active");
    let _ = hidden_cmd("taskkill")
        .args(["/F", "/IM", "ferrum-browser.exe"])
        .status();
    std::thread::sleep(std::time::Duration::from_millis(450));

    send(28, "Création du dossier...", &format!("Dossier : {}", install_dir.display()));
    if let Err(e) = fs::create_dir_all(&install_dir) {
        let _ = proxy.send_event(InstEvent::Error(format!("Impossible de créer le dossier : {}", e)));
        return;
    }

    let exe_path = install_dir.join("ferrum-browser.exe");
    let dll_path = install_dir.join("WebView2Loader.dll");
    let ico_path = install_dir.join("ferrum-icon.ico");
    let uninstall_bat = install_dir.join("Uninstall-Ferrum.bat");

    send(52, "Installation du moteur Rust...", "Extraction de ferrum-browser.exe");
    if let Err(e) = fs::write(&exe_path, FERRUM_EXE_BYTES) {
        let _ = proxy.send_event(InstEvent::Error(format!("Échec écriture ferrum-browser.exe : {}", e)));
        return;
    }
    send(68, "Installation de WebView2Loader...", "Extraction de WebView2Loader.dll et ferrum-icon.ico");
    if let Err(e) = fs::write(&dll_path, WEBVIEW2_DLL_BYTES) {
        let _ = proxy.send_event(InstEvent::Error(format!("Échec écriture WebView2Loader.dll : {}", e)));
        return;
    }
    let _ = fs::write(&ico_path, FERRUM_ICO_BYTES);

    let uninstall_script = format!(
        "@echo off\r\ntaskkill /F /IM ferrum-browser.exe >nul 2>&1\r\n\
         del /F /Q \"%USERPROFILE%\\Desktop\\Ferrum.lnk\" >nul 2>&1\r\n\
         del /F /Q \"%USERPROFILE%\\Desktop\\Ferrum Browser.lnk\" >nul 2>&1\r\n\
         del /F /Q \"%APPDATA%\\Microsoft\\Windows\\Start Menu\\Programs\\Ferrum.lnk\" >nul 2>&1\r\n\
         reg delete \"HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ferrum\" /f >nul 2>&1\r\n\
         reg delete \"HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\FerrumBrowser\" /f >nul 2>&1\r\n\
         reg delete \"HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\App Paths\\ferrum-browser.exe\" /f >nul 2>&1\r\n\
         reg delete \"HKCU\\Software\\Clients\\StartMenuInternet\\Ferrum\" /f >nul 2>&1\r\n\
         reg delete \"HKCU\\Software\\Classes\\FerrumHTML\" /f >nul 2>&1\r\n\
         reg delete \"HKCU\\Software\\RegisteredApplications\" /v \"Ferrum\" /f >nul 2>&1\r\n\
         reg delete \"HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run\" /v \"FerrumStartupBoost\" /f >nul 2>&1\r\n\
         cd /d \"%TEMP%\"\r\n\
         rmdir /S /Q \"{dir}\"\r\n",
        dir = install_dir.to_string_lossy()
    );
    let _ = fs::write(&uninstall_bat, uninstall_script);

    send(82, "Enregistrement Windows...", "Inscription comme application & navigateur Windows (Éditeur : Sil-FK)");
    register_windows_app(&install_dir, &exe_path, &uninstall_bat, &ico_path);

    if desktop_shortcut {
        if let Some(desk) = dirs::desktop_dir() {
            create_windows_shortcut(&desk.join("Ferrum.lnk"), &exe_path, &install_dir, &ico_path);
            send(90, "Création des raccourcis...", "Raccourci Bureau « Ferrum » créé");
        }
    }
    if start_menu_shortcut {
        if let Some(roaming) = dirs::config_dir() {
            let sm = roaming
                .join("Microsoft")
                .join("Windows")
                .join("Start Menu")
                .join("Programs")
                .join("Ferrum.lnk");
            create_windows_shortcut(&sm, &exe_path, &install_dir, &ico_path);
            send(96, "Création des raccourcis...", "Raccourci Menu Démarrer « Ferrum » créé");
        }
    }

    send(
        100,
        "Installation terminée !",
        &format!("Ferrum v{} (par Sil-FK) prêt à être lancé", env!("CARGO_PKG_VERSION")),
    );
    std::thread::sleep(std::time::Duration::from_millis(450));
    let _ = proxy.send_event(InstEvent::Done(install_dir.to_string_lossy().to_string()));
}

fn write_file_with_retry(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut last_err = None;
    for _ in 0..8 {
        match fs::write(path, bytes) {
            Ok(()) => return Ok(()),
            Err(e) => {
                last_err = Some(e);
                std::thread::sleep(std::time::Duration::from_millis(300));
            }
        }
    }
    Err(last_err.unwrap_or_else(|| std::io::Error::other("write failed")))
}

fn run_silent_update(args: &[String]) {
    let target_dir = args
        .windows(2)
        .find(|w| w[0] == "--target-dir")
        .map(|w| PathBuf::from(&w[1]))
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(default_install_dir);
    let relaunch = args.iter().any(|a| a == "--relaunch");

    // Give the exiting Ferrum instance a brief grace period, then terminate the full process tree
    // (/T kills lingering child msedgewebview2.exe processes too so Service Worker locks release cleanly!)
    std::thread::sleep(std::time::Duration::from_millis(450));
    let _ = hidden_cmd("taskkill")
        .args(["/F", "/T", "/IM", "ferrum-browser.exe"])
        .status();
    std::thread::sleep(std::time::Duration::from_millis(550));

    if fs::create_dir_all(&target_dir).is_ok() {
        let exe_path = target_dir.join("ferrum-browser.exe");
        let dll_path = target_dir.join("WebView2Loader.dll");
        let ico_path = target_dir.join("ferrum-icon.ico");
        let _ = write_file_with_retry(&exe_path, FERRUM_EXE_BYTES);
        let _ = write_file_with_retry(&dll_path, WEBVIEW2_DLL_BYTES);
        let _ = write_file_with_retry(&ico_path, FERRUM_ICO_BYTES);

        // Also update the standard installed location & Desktop mirror if already present there
        let mut extra_dirs = vec![default_install_dir()];
        if let Some(desk) = dirs::desktop_dir() {
            extra_dirs.push(desk.join("Ferrum Browser"));
        }
        for extra in extra_dirs {
            if extra != target_dir && extra.join("ferrum-browser.exe").exists() {
                let _ = write_file_with_retry(&extra.join("ferrum-browser.exe"), FERRUM_EXE_BYTES);
                let _ = write_file_with_retry(&extra.join("WebView2Loader.dll"), WEBVIEW2_DLL_BYTES);
                let _ = write_file_with_retry(&extra.join("ferrum-icon.ico"), FERRUM_ICO_BYTES);
            }
        }

        // Keep Windows "Installed Apps" version metadata in sync
        let uninst_key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\Ferrum";
        reg_add_sz(uninst_key, Some("DisplayVersion"), env!("CARGO_PKG_VERSION"));

        if relaunch && exe_path.exists() {
            let _ = Command::new(&exe_path).current_dir(&target_dir).spawn();
        }
    }
}

fn main() {
    let cli_args: Vec<String> = std::env::args().collect();
    if cli_args.iter().any(|a| a == "--silent-update") {
        run_silent_update(&cli_args);
        return;
    }
    if cli_args.iter().any(|a| a == "--silent") {
        let dir = default_install_dir();
        let _ = hidden_cmd("taskkill")
            .args(["/F", "/IM", "ferrum-browser.exe"])
            .status();
        std::thread::sleep(std::time::Duration::from_millis(450));
        if fs::create_dir_all(&dir).is_ok() {
            let exe_path = dir.join("ferrum-browser.exe");
            let dll_path = dir.join("WebView2Loader.dll");
            let ico_path = dir.join("ferrum-icon.ico");
            let uninstall_bat = dir.join("Uninstall-Ferrum.bat");
            let _ = fs::write(&exe_path, FERRUM_EXE_BYTES);
            let _ = fs::write(&dll_path, WEBVIEW2_DLL_BYTES);
            let _ = fs::write(&ico_path, FERRUM_ICO_BYTES);
            let uninstall_script = format!(
                "@echo off\r\ntaskkill /F /IM ferrum-browser.exe >nul 2>&1\r\n\
                 del /F /Q \"%USERPROFILE%\\Desktop\\Ferrum.lnk\" >nul 2>&1\r\n\
                 del /F /Q \"%USERPROFILE%\\Desktop\\Ferrum Browser.lnk\" >nul 2>&1\r\n\
                 del /F /Q \"%APPDATA%\\Microsoft\\Windows\\Start Menu\\Programs\\Ferrum.lnk\" >nul 2>&1\r\n\
                 reg delete \"HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ferrum\" /f >nul 2>&1\r\n\
                 reg delete \"HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\FerrumBrowser\" /f >nul 2>&1\r\n\
                 reg delete \"HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\App Paths\\ferrum-browser.exe\" /f >nul 2>&1\r\n\
                 reg delete \"HKCU\\Software\\Clients\\StartMenuInternet\\Ferrum\" /f >nul 2>&1\r\n\
                 reg delete \"HKCU\\Software\\Classes\\FerrumHTML\" /f >nul 2>&1\r\n\
                 reg delete \"HKCU\\Software\\RegisteredApplications\" /v \"Ferrum\" /f >nul 2>&1\r\n\
         reg delete \"HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run\" /v \"FerrumStartupBoost\" /f >nul 2>&1\r\n\
                 cd /d \"%TEMP%\"\r\n\
                 rmdir /S /Q \"{dir}\"\r\n",
                dir = dir.to_string_lossy()
            );
            let _ = fs::write(&uninstall_bat, uninstall_script);
            register_windows_app(&dir, &exe_path, &uninstall_bat, &ico_path);
            if let Some(desk) = dirs::desktop_dir() {
                create_windows_shortcut(&desk.join("Ferrum.lnk"), &exe_path, &dir, &ico_path);
            }
            if let Some(roaming) = dirs::config_dir() {
                let sm = roaming
                    .join("Microsoft")
                    .join("Windows")
                    .join("Start Menu")
                    .join("Programs")
                    .join("Ferrum.lnk");
                create_windows_shortcut(&sm, &exe_path, &dir, &ico_path);
            }
        }
        return;
    }

    let self_test = std::env::args().any(|a| a == "--self-test");
    let event_loop = EventLoopBuilder::<InstEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let mut wb = WindowBuilder::new()
        .with_title(format!("Installation — Ferrum v{} (par Sil-FK)", env!("CARGO_PKG_VERSION")))
        .with_decorations(true)
        .with_resizable(true)
        .with_inner_size(LogicalSize::new(820.0, 610.0))
        .with_min_inner_size(LogicalSize::new(720.0, 520.0));
    if let Some(ico) = build_icon() {
        wb = wb.with_window_icon(Some(ico));
    }
    #[cfg(target_os = "windows")]
    if let Some(tb) = build_taskbar_icon() {
        wb = wb.with_taskbar_icon(Some(tb));
    }
    let window = wb.build(&event_loop).expect("Fenêtre installeur");
    enable_dark_titlebar(&window);

    // Unique per-process profile dir so a previous killed session can NEVER lock or freeze WebView2!
    let profile = std::env::temp_dir().join(format!("FerrumInstWV2_{}", std::process::id()));
    let _ = fs::create_dir_all(&profile);
    let mut ctx = WebContext::new(Some(profile.clone()));

    let logo_uri = format!("data:image/png;base64,{}", B64.encode(FERRUM_LOGO_PNG));
    let html = INSTALLER_HTML.replace("/*__FERRUM_LOGO__*/", &logo_uri);

    let p_ipc = proxy.clone();
    let rect = full_window_rect(&window);
    let webview = WebViewBuilder::with_web_context(&mut ctx)
        .with_additional_browser_args(
            "--disable-background-networking --disable-sync --disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection",
        )
        .with_default_context_menus(false)
        .with_bounds(rect)
        .with_html(&html)
        .with_ipc_handler(move |req| {
            let _ = p_ipc.send_event(InstEvent::Ipc(req.body().to_string()));
        })
        .build_as_child(&window)
        .expect("WebView2 installeur");
    let _ = webview.focus();

    let default_dir = default_install_dir().to_string_lossy().to_string();

    event_loop.run(move |event, _, control_flow| {
        let _keep_ctx = &ctx;
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                let _ = fs::remove_dir_all(&profile);
                *control_flow = ControlFlow::Exit;
                std::process::exit(0);
            }
            Event::WindowEvent {
                event: WindowEvent::Resized(_),
                ..
            } => {
                let _ = webview.set_bounds(full_window_rect(&window));
            }
            Event::WindowEvent {
                event: WindowEvent::Focused(true),
                ..
            } => {
                let _ = webview.focus();
            }
            Event::UserEvent(ev) => match ev {
                InstEvent::Ipc(raw) => {
                    let Ok(msg) = serde_json::from_str::<Value>(&raw) else {
                        return;
                    };
                    match msg.get("cmd").and_then(|v| v.as_str()).unwrap_or("") {
                        "ready" => {
                            if let Ok(j) = serde_json::to_string(&default_dir) {
                                let _ = webview.evaluate_script(&format!(
                                    "window.__instInit && window.__instInit({});",
                                    j
                                ));
                            }
                            if self_test {
                                let _ = webview.evaluate_script(
                                    "setTimeout(() => { const b = document.getElementById('go-s1'); if (b) b.click(); const ok = document.getElementById('s1').classList.contains('active') && document.getElementById('install-dir').value.length > 3; window.ipc.postMessage(JSON.stringify({ cmd: ok ? 'selftest_ok' : 'selftest_fail' })); }, 150);",
                                );
                            }
                        }
                        "selftest_ok" => {
                            let _ = fs::remove_dir_all(&profile);
                            *control_flow = ControlFlow::Exit;
                            std::process::exit(0);
                        }
                        "selftest_fail" => {
                            let _ = fs::remove_dir_all(&profile);
                            *control_flow = ControlFlow::Exit;
                            std::process::exit(2);
                        }
                        "drag" => {
                            let _ = window.drag_window();
                        }
                        "min" => window.set_minimized(true),
                        "close" => {
                            let _ = fs::remove_dir_all(&profile);
                            *control_flow = ControlFlow::Exit;
                            std::process::exit(0);
                        }
                        "pick_dir" => {
                            if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                                let target = folder.join("Ferrum");
                                if let Ok(j) = serde_json::to_string(&target.to_string_lossy()) {
                                    let _ = webview.evaluate_script(&format!(
                                        "window.__instSetDir && window.__instSetDir({});",
                                        j
                                    ));
                                }
                            }
                        }
                        "run_install" => {
                            let dir = msg
                                .get("install_dir")
                                .and_then(|v| v.as_str())
                                .map(PathBuf::from)
                                .unwrap_or_else(default_install_dir);
                            let desk = msg
                                .get("desktop_shortcut")
                                .and_then(|v| v.as_bool())
                                .unwrap_or(true);
                            let sm = msg
                                .get("start_menu_shortcut")
                                .and_then(|v| v.as_bool())
                                .unwrap_or(true);
                            let p = proxy.clone();
                            std::thread::spawn(move || perform_install(dir, desk, sm, p));
                        }
                        "launch_and_close" => {
                            let dir = msg
                                .get("install_dir")
                                .and_then(|v| v.as_str())
                                .map(PathBuf::from)
                                .unwrap_or_else(default_install_dir);
                            let open_welcome = msg
                                .get("open_welcome")
                                .and_then(|v| v.as_bool())
                                .unwrap_or(true);
                            let exe = dir.join("ferrum-browser.exe");
                            let mut cmd = Command::new(&exe);
                            cmd.current_dir(&dir);
                            if open_welcome {
                                cmd.arg("--welcome");
                            }
                            let _ = cmd.spawn();
                            *control_flow = ControlFlow::Exit;
                            std::process::exit(0);
                        }
                        _ => {}
                    }
                }
                InstEvent::Progress(pct, label, line) => {
                    if let (Ok(lj), Ok(tj)) =
                        (serde_json::to_string(&label), serde_json::to_string(&line))
                    {
                        let _ = webview.evaluate_script(&format!(
                            "window.__instProgress && window.__instProgress({}, {}, {});",
                            pct, lj, tj
                        ));
                    }
                }
                InstEvent::Done(dir) => {
                    if let Ok(j) = serde_json::to_string(&dir) {
                        let _ = webview.evaluate_script(&format!(
                            "window.__instDone && window.__instDone({});",
                            j
                        ));
                    }
                }
                InstEvent::Error(err) => {
                    if let Ok(j) = serde_json::to_string(&err) {
                        let _ = webview.evaluate_script(&format!(
                            "window.__instError && window.__instError({});",
                            j
                        ));
                    }
                }
            },
            _ => {}
        }
    });
}
