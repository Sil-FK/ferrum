#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod adblock;
mod config;
mod ext_bridge;
mod extensions;
mod favicons;
mod google_search;
mod importer;
mod inject;
mod native_ext;
mod storage;
mod translate;
mod updater;
mod vault;
mod window_hub;

use adblock::AdBlocker;
use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use chrono::Utc;
use config::{
    detect_windows_language, local_data_dir, sync_windows_startup_boost_registry, BrowserConfig,
    ProfileStore,
};
use ext_bridge::{BridgeTab, ExtBridge, ExtBridgeCmd};
use extensions::ExtensionManager;
use google_search::{
    build_google_search_url, extract_domain, fetch_google_suggestions, resolve_omnibox_input,
    OmniboxSuggestion,
};
use inject::build_core_tab_script;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
use storage::BrowserStorage;
use tao::{
    dpi::{LogicalPosition, LogicalSize, PhysicalPosition},
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy, EventLoopWindowTarget},
    window::{Fullscreen, Icon, ResizeDirection, Window, WindowBuilder},
};
#[cfg(target_os = "windows")]
use tao::platform::windows::WindowBuilderExtWindows;
use vault::PasswordVault;
use wry::{
    dpi::{LogicalPosition as WryLogicalPosition, LogicalSize as WryLogicalSize, Position, Size},
    MemoryUsageLevel, PageLoadEvent, Rect, WebContext, WebView, WebViewBuilder,
    WebViewBuilderExtWindows, WebViewExtWindows,
};

// Ultra-fast & ultra-lean Chromium flags (Microsoft WebView2 cold-start + 100% Chrome Extension compatibility):
// - --no-first-run --no-default-browser-check + strips ALL Edge telemetry/shopping/tracking/workspaces bloat
// - HTTP/3 QUIC, DNS prefetch/preconnect, BFCache (0ms Back/Forward), Parallel Downloads, 100MB snappy SSD Cache
// - V8 bytecode caching (--v8-cache-options=code) + compact 256MB V8 heap ceiling + GPU rasterization (2 threads)
// - Intentionally omits --no-proxy-server & --disable-background-networking so VPN extensions (chrome.proxy.settings)
//   and MV3 Service Worker fetch() calls work 100% identically to Google Chrome!
const BASE_BROWSER_ARGS: &str = "--no-first-run --no-default-browser-check --disable-default-apps --disable-client-side-phishing-detection --safebrowsing-disable-download-protection --disable-component-update --disable-domain-reliability --disable-sync --disable-breakpad --disable-crash-reporter --disable-metrics --disable-metrics-reporting --disable-speech-api --no-pings --enable-quic --enable-gpu-rasterization --enable-smooth-scrolling --num-raster-threads=2 --v8-cache-options=code --renderer-process-limit=12 --disk-cache-size=104857600 --enable-features=BackForwardCache,ParallelDownloading,IntensiveWakeUpThrottling,QuickIntensiveTimerThrottlingAfterLoading,MemoryPurgeOnFreeze --js-flags=--max-old-space-size=256,--optimize-for-size --disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,msEdgeSidebarV2,msWebView2EnableTrackingPrevention,msWebView2EnableShoppingFeatures,msWebView2EnableFamilySafety,msEdgeCollections,msEdgeVisualSearch,msEdgeWorkspaces,msEdgeSplitScreen,msEdgeDiscover,OptimizationGuideModelDownloading,OptimizationHints,MediaRouter,Translate,CalculateNativeWinOcclusion,InterestFeedContentSuggestions,AutofillServerCommunication";

const BASE_BROWSER_ARGS_NO_MEM_LIMITS: &str = "--no-first-run --no-default-browser-check --disable-default-apps --disable-client-side-phishing-detection --safebrowsing-disable-download-protection --disable-component-update --disable-domain-reliability --disable-sync --disable-breakpad --disable-crash-reporter --disable-metrics --disable-metrics-reporting --disable-speech-api --no-pings --enable-quic --enable-gpu-rasterization --enable-smooth-scrolling --num-raster-threads=2 --v8-cache-options=code --disk-cache-size=104857600 --enable-features=BackForwardCache,ParallelDownloading,IntensiveWakeUpThrottling,QuickIntensiveTimerThrottlingAfterLoading,MemoryPurgeOnFreeze --disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,msEdgeSidebarV2,msWebView2EnableTrackingPrevention,msWebView2EnableShoppingFeatures,msWebView2EnableFamilySafety,msEdgeCollections,msEdgeVisualSearch,msEdgeWorkspaces,msEdgeSplitScreen,msEdgeDiscover,OptimizationGuideModelDownloading,OptimizationHints,MediaRouter,Translate,CalculateNativeWinOcclusion,InterestFeedContentSuggestions,AutofillServerCommunication";

fn browser_args() -> &'static str {
    if std::env::var("FERRUM_NO_MEM_LIMITS").ok().as_deref() == Some("1") {
        BASE_BROWSER_ARGS_NO_MEM_LIMITS
    } else {
        BASE_BROWSER_ARGS
    }
}

/// Extracts the extension host/runtime_id from a `chrome-extension://<host>/...` or
/// `extension://<host>/...` URL; returns `None` for any non-extension URL.
fn extract_extension_host(url: &str) -> Option<String> {
    let trimmed = url.trim();
    let lower = trimmed.to_ascii_lowercase();
    let rest = if lower.starts_with("chrome-extension://") {
        &trimmed["chrome-extension://".len()..]
    } else if lower.starts_with("extension://") {
        &trimmed["extension://".len()..]
    } else {
        return None;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or("").trim();
    if host.is_empty() {
        None
    } else {
        Some(host.to_string())
    }
}

/// Cleans non-essential WebView2 crashpad/telemetry/diagnostic logs lazily in background
/// (never touches cookies, logins, extensions, or V8 Code Cache!).
fn prune_udf_bloat_async(profile_dir: PathBuf) {
    std::thread::spawn(move || {
        let eb = profile_dir.join("EBWebView");
        let _ = std::fs::remove_dir_all(eb.join("Crashpad").join("reports"));
        let _ = std::fs::remove_dir_all(eb.join("Local Traces"));
        let _ = std::fs::remove_file(eb.join("BrowserMetrics-spare.pma"));
        let def = eb.join("Default");
        let _ = std::fs::remove_file(def.join("favorites_diagnostic.log"));
        let _ = std::fs::remove_file(def.join("settings_diagnostic.log"));
        let _ = std::fs::remove_file(def.join("settings_diagnostic.log.old"));
    });
}

/// Applies Gaming Eco Mode (priority + optional working-set RAM trim) to BOTH the Rust shell
/// AND every child `msedgewebview2.exe` process spawned by this Ferrum instance!
#[cfg(target_os = "windows")]
fn apply_gaming_eco_to_process_tree(eco: bool, trim_ram: bool) {
    const NORMAL_PRIORITY_CLASS: u32 = 0x0000_0020;
    const BELOW_NORMAL_PRIORITY_CLASS: u32 = 0x0000_4000;
    const TH32CS_SNAPPROCESS: u32 = 0x0000_0002;
    const PROCESS_SET_INFORMATION: u32 = 0x0200;
    const PROCESS_SET_QUOTA: u32 = 0x0100;

    #[repr(C)]
    struct ProcessEntry32W {
        dw_size: u32,
        cnt_usage: u32,
        th32_process_id: u32,
        th32_default_heap_id: usize,
        th32_module_id: u32,
        cnt_threads: u32,
        th32_parent_process_id: u32,
        pc_pri_class_base: i32,
        dw_flags: u32,
        sz_exe_file: [u16; 260],
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcess() -> isize;
        fn GetCurrentProcessId() -> u32;
        fn SetPriorityClass(h_process: isize, dw_priority_class: u32) -> i32;
        fn SetProcessWorkingSetSize(h_process: isize, min: usize, max: usize) -> i32;
        fn CreateToolhelp32Snapshot(dw_flags: u32, th32_process_id: u32) -> isize;
        fn Process32FirstW(h_snapshot: isize, lppe: *mut ProcessEntry32W) -> i32;
        fn Process32NextW(h_snapshot: isize, lppe: *mut ProcessEntry32W) -> i32;
        fn OpenProcess(dw_desired_access: u32, b_inherit_handle: i32, dw_process_id: u32) -> isize;
        fn CloseHandle(h_object: isize) -> i32;
    }

    let prio = if eco {
        BELOW_NORMAL_PRIORITY_CLASS
    } else {
        NORMAL_PRIORITY_CLASS
    };

    unsafe {
        let cur = GetCurrentProcess();
        let _ = SetPriorityClass(cur, prio);
        if trim_ram {
            let _ = SetProcessWorkingSetSize(cur, usize::MAX, usize::MAX);
        }

        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == 0 || snap == -1 {
            return;
        }
        let my_pid = GetCurrentProcessId();
        let mut all_procs: Vec<(u32, u32)> = Vec::new();
        let mut entry = ProcessEntry32W {
            dw_size: core::mem::size_of::<ProcessEntry32W>() as u32,
            cnt_usage: 0,
            th32_process_id: 0,
            th32_default_heap_id: 0,
            th32_module_id: 0,
            cnt_threads: 0,
            th32_parent_process_id: 0,
            pc_pri_class_base: 0,
            dw_flags: 0,
            sz_exe_file: [0; 260],
        };
        if Process32FirstW(snap, &mut entry) != 0 {
            loop {
                all_procs.push((entry.th32_process_id, entry.th32_parent_process_id));
                if Process32NextW(snap, &mut entry) == 0 {
                    break;
                }
            }
        }
        let _ = CloseHandle(snap);

        // Collect all descendant PIDs (Rust -> msedgewebview2 browser -> renderers, GPU, extensions)
        let mut tree = vec![my_pid];
        let mut idx = 0;
        while idx < tree.len() {
            let parent = tree[idx];
            idx += 1;
            for &(pid, ppid) in &all_procs {
                if ppid == parent && !tree.contains(&pid) {
                    tree.push(pid);
                }
            }
        }

        let access = PROCESS_SET_INFORMATION | if trim_ram { PROCESS_SET_QUOTA } else { 0 };
        for &pid in tree.iter().skip(1) {
            let h = OpenProcess(access, 0, pid);
            if h != 0 {
                let _ = SetPriorityClass(h, prio);
                if trim_ram {
                    let _ = SetProcessWorkingSetSize(h, usize::MAX, usize::MAX);
                }
                let _ = CloseHandle(h);
            }
        }
    }
}

#[cfg(not(target_os = "windows"))]
fn apply_gaming_eco_to_process_tree(_eco: bool, _trim_ram: bool) {}

#[cfg(target_os = "windows")]
fn style_floating_popup_window(popup: &Window, theme: &str) {
    use tao::platform::windows::WindowExtWindows;
    #[link(name = "dwmapi")]
    extern "system" {
        fn DwmSetWindowAttribute(hwnd: isize, attr: u32, val: *const u32, size: u32) -> i32;
    }
    let hwnd = popup.hwnd();
    if hwnd == 0 {
        return;
    }
    const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;
    const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
    const DWMWCP_ROUND: u32 = 2;
    const DWMWA_BORDER_COLOR: u32 = 34;
    // COLORREF = 0x00BBGGRR
    let border_color: u32 = match theme {
        "light" => 0x00E0_DCDA,    // #dadce0 (Chrome light card contour)
        "midnight" => 0x003D_2B26, // #262b3d
        "ocean" => 0x007D_5126,    // #26517d
        _ => 0x004B_4946,          // #46494b (Chrome dark card contour)
    };
    let dark_mode: u32 = if theme == "light" { 0 } else { 1 };
    unsafe {
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE, &dark_mode, 4);
        let pref = DWMWCP_ROUND;
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, &pref, 4);
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_BORDER_COLOR, &border_color, 4);
    }
}

#[cfg(not(target_os = "windows"))]
fn style_floating_popup_window(_popup: &Window, _theme: &str) {}

#[cfg(target_os = "windows")]
fn invisible_shadow_frame_x(scale: f64) -> i32 {
    #[link(name = "user32")]
    extern "system" {
        fn GetSystemMetrics(idx: i32) -> i32;
    }
    // SM_CXSIZEFRAME (32) + SM_CXPADDEDBORDER (92) scaled cleanly (~7-8px at 100% DPI)
    let base = unsafe { GetSystemMetrics(32) + GetSystemMetrics(92) };
    if base > 0 {
        base
    } else {
        (7.0 * scale).round() as i32
    }
}

#[cfg(not(target_os = "windows"))]
fn invisible_shadow_frame_x(_scale: f64) -> i32 {
    0
}

#[cfg(target_os = "windows")]
fn window_client_origin_px(window: &Window) -> (i32, i32) {
    use tao::platform::windows::WindowExtWindows;
    #[repr(C)]
    struct PointW {
        x: i32,
        y: i32,
    }
    #[link(name = "user32")]
    extern "system" {
        fn ClientToScreen(hwnd: isize, pt: *mut PointW) -> i32;
    }
    let hwnd = window.hwnd();
    if hwnd != 0 {
        let mut pt = PointW { x: 0, y: 0 };
        if unsafe { ClientToScreen(hwnd, &mut pt) } != 0 {
            return (pt.x, pt.y);
        }
    }
    window.inner_position().map(|p| (p.x, p.y)).unwrap_or((0, 0))
}

#[cfg(not(target_os = "windows"))]
fn window_client_origin_px(window: &Window) -> (i32, i32) {
    window.inner_position().map(|p| (p.x, p.y)).unwrap_or((0, 0))
}

fn theme_bg_rgba(theme: &str) -> (u8, u8, u8, u8) {
    match theme {
        "light" => (255, 255, 255, 255),
        "midnight" => (10, 12, 18, 255),
        "ocean" => (15, 35, 56, 255),
        _ => (32, 33, 36, 255),
    }
}

/// Synchronous lockstep resize for child WebView2 HWNDs during interactive window resize:
/// avoids wry's `SWP_ASYNCWINDOWPOS` lag so the child WebView tracks the dragged window edge 1:1
/// without exposing empty parent-window strips!
#[cfg(target_os = "windows")]
fn resize_webview_sync(wv: &WebView, bounds: Rect, scale: f64) {
    #[link(name = "user32")]
    extern "system" {
        fn SetWindowPos(
            hwnd: isize,
            hwnd_after: isize,
            x: i32,
            y: i32,
            cx: i32,
            cy: i32,
            flags: u32,
        ) -> i32;
    }
    let pos = bounds.position.to_physical::<i32>(scale);
    let sz = bounds.size.to_physical::<i32>(scale);
    let w = sz.width.max(1);
    let h = sz.height.max(1);
    let controller = wv.controller();
    unsafe {
        let mut parent_hwnd = Default::default();
        if controller.ParentWindow(&mut parent_hwnd).is_ok() {
            let hwnd = parent_hwnd.0 as isize;
            if hwnd != 0 {
                // SWP_NOZORDER (0x0004) | SWP_NOACTIVATE (0x0010) — synchronous, ZERO async lag!
                SetWindowPos(hwnd, 0, pos.x, pos.y, w, h, 0x0004 | 0x0010);
            }
        }
        let mut rc = Default::default();
        if controller.Bounds(&mut rc).is_ok() {
            rc.left = 0;
            rc.top = 0;
            rc.right = w;
            rc.bottom = h;
            let _ = controller.SetBounds(rc);
            return;
        }
    }
    let _ = wv.set_bounds(bounds);
}

#[cfg(not(target_os = "windows"))]
fn resize_webview_sync(wv: &WebView, bounds: Rect, _scale: f64) {
    let _ = wv.set_bounds(bounds);
}

#[cfg(target_os = "windows")]
fn bring_webview_to_top(wv: &WebView, with_border: bool) {
    #[link(name = "user32")]
    extern "system" {
        fn SetWindowPos(
            hwnd: isize,
            hwnd_after: isize,
            x: i32,
            y: i32,
            cx: i32,
            cy: i32,
            flags: u32,
        ) -> i32;
        fn GetWindowLongW(hwnd: isize, idx: i32) -> i32;
        fn SetWindowLongW(hwnd: isize, idx: i32, val: i32) -> i32;
    }
    #[link(name = "dwmapi")]
    extern "system" {
        fn DwmSetWindowAttribute(hwnd: isize, attr: u32, val: *const u32, size: u32) -> i32;
    }
    let controller = wv.controller();
    unsafe {
        let mut parent_hwnd = Default::default();
        if controller.ParentWindow(&mut parent_hwnd).is_ok() {
            let hwnd = parent_hwnd.0 as isize;
            if hwnd != 0 {
                let mut swp_flags: u32 = 0x0001 | 0x0002 | 0x0010; // SWP_NOSIZE | SWP_NOMOVE | SWP_NOACTIVATE
                if with_border {
                    const GWL_STYLE: i32 = -16;
                    const WS_BORDER: i32 = 0x0080_0000;
                    const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
                    const DWMWCP_ROUND: u32 = 2;
                    let cur = GetWindowLongW(hwnd, GWL_STYLE);
                    if (cur & WS_BORDER) == 0 {
                        SetWindowLongW(hwnd, GWL_STYLE, cur | WS_BORDER);
                        swp_flags |= 0x0020; // SWP_FRAMECHANGED only when style actually changed
                    }
                    let pref = DWMWCP_ROUND;
                    let _ = DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, &pref, 4);
                }
                // HWND_TOP = 0
                SetWindowPos(hwnd, 0, 0, 0, 0, 0, swp_flags);
            }
        }
    }
}

#[cfg(not(target_os = "windows"))]
fn bring_webview_to_top(_wv: &WebView, _with_border: bool) {}

/// Cloaks the frameless top-level window natively via `DWMWA_CLOAK` (NO `WS_EX_LAYERED`!)
/// so Windows DWM & Chromium DirectComposition render BOTH the UI shell AND the startup web tab
/// into the REAL hardware swapchain at 60+ FPS while 100% invisible on screen — completely eliminating
/// both visible page loading AND the Windows 11 `WS_EX_LAYERED` black-window / white-bar race!
#[cfg(target_os = "windows")]
fn prepare_window_hidden_render(window: &Window) {
    use tao::platform::windows::WindowExtWindows;
    const DWMWA_CLOAK: u32 = 13;
    const SW_SHOWNOACTIVATE: i32 = 4;
    #[link(name = "dwmapi")]
    extern "system" {
        fn DwmSetWindowAttribute(hwnd: isize, attr: u32, val: *const u32, size: u32) -> i32;
    }
    #[link(name = "user32")]
    extern "system" {
        fn ShowWindow(hwnd: isize, cmd: i32) -> i32;
    }
    let hwnd = window.hwnd();
    if hwnd != 0 {
        unsafe {
            let cloak: u32 = 1;
            if DwmSetWindowAttribute(hwnd, DWMWA_CLOAK, &cloak, 4) == 0 {
                ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            }
        }
    }
}

#[cfg(not(target_os = "windows"))]
fn prepare_window_hidden_render(_window: &Window) {}

/// Atomically uncloaks and reveals the top-level Ferrum window on the next VSync once BOTH UI shell
/// and startup page are 100% painted on GPU — zero `WS_EX_LAYERED` swapchain disruption, zero black/white flash!
#[cfg(target_os = "windows")]
fn reveal_window_smooth(window: &Window) {
    use tao::platform::windows::WindowExtWindows;
    const DWMWA_CLOAK: u32 = 13;
    #[link(name = "dwmapi")]
    extern "system" {
        fn DwmSetWindowAttribute(hwnd: isize, attr: u32, val: *const u32, size: u32) -> i32;
    }
    let hwnd = window.hwnd();
    if hwnd != 0 {
        unsafe {
            let cloak: u32 = 0;
            let _ = DwmSetWindowAttribute(hwnd, DWMWA_CLOAK, &cloak, 4);
        }
    }
    window.set_visible(true);
    window.set_focus();
}

fn kick_chrome_gpu_repaint(chrome_webview: &WebView) {
    let _ = chrome_webview.set_memory_usage_level(MemoryUsageLevel::Normal);
    let _ = chrome_webview.evaluate_script(
        "if(document.body){document.body.style.opacity='0.999';requestAnimationFrame(()=>{document.body.style.opacity='';});}",
    );
}

#[cfg(not(target_os = "windows"))]
fn reveal_window_smooth(window: &Window) {
    window.set_visible(true);
    window.set_focus();
}

#[cfg(target_os = "windows")]
fn trim_rust_memory() {
    std::thread::spawn(|| {
        #[link(name = "kernel32")]
        extern "system" {
            fn GetCurrentProcess() -> isize;
            fn SetProcessWorkingSetSize(h_process: isize, min: usize, max: usize) -> i32;
        }
        unsafe {
            let _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
        }
    });
}

#[cfg(not(target_os = "windows"))]
fn trim_rust_memory() {}

fn set_process_eco_mode(eco: bool) {
    std::thread::spawn(move || {
        apply_gaming_eco_to_process_tree(eco, eco);
    });
}

const CHROME_HTML: &str = include_str!("../ui/chrome.html");
const CHROME_CSS: &str = include_str!("../ui/chrome.css");
const CHROME_JS: &str = include_str!("../ui/chrome.js");
const TAB_SEARCH_HTML: &str = include_str!("../ui/tab_search.html");
const FERRUM_LOGO_PNG: &[u8] = include_bytes!("../assets/ferrum-logo-128.png");
const FERRUM_ICON_RGBA: &[u8] = include_bytes!("../assets/ferrum-icon-32.rgba");
const FERRUM_TASKBAR_RGBA: &[u8] = include_bytes!("../assets/ferrum-icon-48.rgba");

struct LaunchArgs {
    url: Option<String>,
    incognito: bool,
    welcome: bool,
    background_prewarm: bool,
    profile_id: String,
    pos_x: Option<f64>,
    pos_y: Option<f64>,
}

impl LaunchArgs {
    fn parse() -> Self {
        let mut args = std::env::args().skip(1);
        let mut out = Self {
            url: None,
            incognito: false,
            welcome: false,
            background_prewarm: false,
            profile_id: "default".to_string(),
            pos_x: None,
            pos_y: None,
        };
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--url" => out.url = args.next(),
                "--incognito" => out.incognito = true,
                "--welcome" => out.welcome = true,
                "--background-prewarm" => out.background_prewarm = true,
                "--profile" => {
                    if let Some(pid) = args.next() {
                        if !pid.trim().is_empty() {
                            out.profile_id = pid;
                        }
                    }
                }
                "--x" => out.pos_x = args.next().and_then(|s| s.parse().ok()),
                "--y" => out.pos_y = args.next().and_then(|s| s.parse().ok()),
                other if !other.starts_with('-') && out.url.is_none() => {
                    out.url = Some(other.to_string());
                }
                _ => {}
            }
        }
        out
    }
}

enum BrowserEvent {
    ChromeIpc(String),
    TabIpc(String),
    TabSearchIpc(String),
    TabTitleChanged(u64, String),
    TabPageLoad(u64, PageLoadEvent, String),
    TabFullscreenChanged(u64, bool),
    TabNewWindow(u64, String),
    TabAdBlocked(u64),
    NativeDownload(native_ext::NativeDownloadEvent),
    SuggestionsReady(Vec<OmniboxSuggestion>),
    TranslationChunk(u64, u64, Vec<(usize, String)>),
    TranslationDone(u64, u64),
    ExtensionDownloadFinished(Option<u64>, String, Result<(String, PathBuf), String>),
    NativeExtensionsSynced(Vec<native_ext::NativeExtensionInfo>),
    NativeExtensionReady(String, Result<native_ext::NativeExtensionInfo, String>),
    NativeExtensionLoaded(String, Option<u64>, String, Result<native_ext::NativeExtensionInfo, String>),
    ExtBridgeCommand(ExtBridgeCmd),
    HubMessage(window_hub::HubIncoming),
    TabDragFinished {
        tab_id: u64,
        merged_into_other: bool,
        self_redock_local_x: Option<i32>,
        detach_pos: Option<(i32, i32)>,
    },
    InitStartupTabs,
    StartupRevealFailsafe,
    StartupWebRevealFailsafe,
    HydrateFullState,
    StandbyTrimRam,
    PostStartupOptimize,
    CloseExtensionPopup,
    CloseExtensionPopupAuto,
    ResizeExtensionPopup(f64, f64),
    ExtensionPopupNavFailed(String),
    UpdateCheckResult {
        manual: bool,
        result: Result<Option<updater::UpdateInfo>, String>,
    },
    UpdateDownloadProgress {
        bytes: u64,
        total: u64,
        speed_bps: u64,
    },
    UpdateDownloadFinished(Result<(PathBuf, bool), String>),
    PeriodicUpdateCheck,
    FaviconCached(String, String),
    TabCdpTargetId(u64, String),
    SleepRelayWebView,
}

#[derive(Debug, Clone, Serialize)]
struct ClosedTab {
    title: String,
    url: String,
    closed_at: String,
}

#[derive(Debug, Clone, Serialize)]
struct TabInfo {
    id: u64,
    title: String,
    url: String,
    is_loading: bool,
    is_pinned: bool,
    is_incognito: bool,
    is_sleeping: bool,
    zoom: f64,
}

struct Tab {
    id: u64,
    title: String,
    url: String,
    is_loading: bool,
    is_pinned: bool,
    is_incognito: bool,
    is_sleeping: bool,
    last_active: Instant,
    zoom: f64,
    ads_blocked: u64,
    dnr_blocked_count: u64,
    prev_web_url: Option<String>,
    prev_web_title: Option<String>,
    forward_internal_url: Option<String>,
    cdp_target_id: String,
    webview: Option<WebView>,
}

impl Tab {
    fn info(&self) -> TabInfo {
        TabInfo {
            id: self.id,
            title: self.title.clone(),
            url: self.url.clone(),
            is_loading: self.is_loading,
            is_pinned: self.is_pinned,
            is_incognito: self.is_incognito,
            is_sleeping: self.is_sleeping,
            zoom: self.zoom,
        }
    }
}

#[derive(Debug, Deserialize)]
struct TabIpcMessage {
    #[serde(rename = "type")]
    kind: String,
    tab_id: u64,
    #[serde(default)]
    payload: Value,
}

struct PendingPopupOpen {
    ext_id: String,
    rect: Option<(f64, f64, f64, f64)>,
    anchor: Option<(f64, f64)>,
    floating: bool,
}

struct BrowserState {
    config: BrowserConfig,
    profiles: ProfileStore,
    active_profile_id: String,
    window_focused: bool,
    storage: BrowserStorage,
    vault: PasswordVault,
    extensions: ExtensionManager,
    ext_bridge: ExtBridge,
    adblocker: Arc<AdBlocker>,
    adblock_flag: Arc<RwLock<bool>>,
    block_popups_flag: Arc<RwLock<bool>>,
    download_dir_shared: Arc<RwLock<PathBuf>>,
    tabs: Vec<Tab>,
    active_tab_id: u64,
    next_tab_id: u64,
    closed_tabs: Vec<ClosedTab>,
    top_offset: f64,
    side_width: f64,
    is_fullscreen: bool,
    was_maximized_before_fs: bool,
    page_fullscreen_tab_id: Option<u64>,
    modal_open: bool,
    startup_window_revealed: bool,
    startup_ui_painted: bool,
    startup_web_painted: bool,
    in_standby: bool,
    extensions_dirty: bool,
    popup_webview: Option<WebView>,
    relay_webview: Option<WebView>,
    popup_ext_id: Option<String>,
    popup_rect_override: Option<(f64, f64, f64, f64)>,
    popup_anchor: Option<(f64, f64)>,
    popup_floating: bool,
    popup_opened_at: Option<Instant>,
    tab_search_window: Option<Window>,
    tab_search_webview: Option<WebView>,
    tab_search_open: bool,
    tab_search_height: f64,
    tab_search_opened_at: Option<Instant>,
    tab_search_last_blur_close: Option<Instant>,
    active_native_runtime_ids: HashSet<String>,
    popup_heal_attempted: HashSet<String>,
    pending_popup_open: Option<PendingPopupOpen>,
    detected_browsers: Vec<importer::DetectedBrowser>,
    window_hub: Option<window_hub::WindowHub>,
    update_state: updater::UpdateState,
    last_update_check: Option<Instant>,
    favicon_cache: HashMap<String, String>,
    tab_drag_active: bool,
    was_minimized: bool,
    web_context: WebContext,
    incognito_context: Option<WebContext>,
}

impl BrowserState {
    fn new(profile_id: String, proxy: EventLoopProxy<BrowserEvent>) -> Self {
        // Load independent local stores in parallel across CPU cores (~3x faster Rust init!)
        let (config, storage, vault, adblocker, mut extensions, favicon_cache) =
            std::thread::scope(|s| {
                let t_storage = s.spawn(BrowserStorage::load);
                let t_vault = s.spawn(PasswordVault::load);
                let t_adblock = s.spawn(|| Arc::new(AdBlocker::new()));
                let t_exts = s.spawn(ExtensionManager::load);
                let t_favs = s.spawn(favicons::load_cached_map);
                let cfg = BrowserConfig::load();
                (
                    cfg,
                    t_storage.join().unwrap_or_else(|_| BrowserStorage::load()),
                    t_vault.join().unwrap_or_else(|_| PasswordVault::load()),
                    t_adblock.join().unwrap_or_else(|_| Arc::new(AdBlocker::new())),
                    t_exts.join().unwrap_or_else(|_| ExtensionManager::load()),
                    t_favs.join().unwrap_or_default(),
                )
            });
        let profiles = ProfileStore::load(&config);
        let active_profile_id = if profiles.get(&profile_id).is_some() {
            profile_id
        } else {
            "default".to_string()
        };
        let ext_bridge = ExtBridge::start(move |cmd| {
            let _ = proxy.send_event(BrowserEvent::ExtBridgeCommand(cmd));
        });
        let mut config = config;
        // One-time automatic multi-adblocker conflict resolution (keeps the best modern blocker, e.g. uBlock Origin Lite,
        // and disables conflicting duplicates like obsolete youBlock Lite / stacked Adblock Plus that break YouTube!).
        let dedup_marker = config::data_dir().join(".adblock_dedup_v1");
        if !dedup_marker.exists() {
            let disabled = extensions.resolve_adblock_conflicts();
            if disabled.iter().any(|(id, _, _)| id == "ferrum-adblock") {
                config.adblock_enabled = false;
                config.save();
            }
            let _ = std::fs::write(&dedup_marker, "1");
        }
        // Patch all active extensions in extensions_active/ with this session's live Chrome API bridge
        // BEFORE WebView2 initializes and loads extensions_active/!
        extensions.apply_bridge_to_all_active(&ext_bridge);
        let adblock_flag = Arc::new(RwLock::new(config.adblock_enabled));
        let block_popups_flag = Arc::new(RwLock::new(config.block_popups));
        let download_dir_shared = Arc::new(RwLock::new(PathBuf::from(&config.download_dir)));

        let webview_profile = ProfileStore::webview_dir_for(&active_profile_id);
        let sw_reset = ExtensionManager::invalidate_stale_sw_cache_if_needed(&webview_profile);
        if sw_reset {
            for ext in &extensions.extensions {
                if !ext.builtin
                    && ext.enabled
                    && !extensions.freshly_rebuilt_ids.iter().any(|x| x == &ext.id)
                {
                    extensions.freshly_rebuilt_ids.push(ext.id.clone());
                }
            }
        }
        let web_context = WebContext::new(Some(webview_profile));

        let init_top_offset = if config.show_bookmarks_bar { 115.0 } else { 85.0 };

        Self {
            config,
            profiles,
            active_profile_id,
            window_focused: true,
            was_minimized: false,
            storage,
            vault,
            extensions,
            ext_bridge,
            adblocker,
            adblock_flag,
            block_popups_flag,
            download_dir_shared,
            tabs: Vec::new(),
            active_tab_id: 0,
            next_tab_id: 1,
            closed_tabs: Vec::new(),
            top_offset: init_top_offset,
            side_width: 0.0,
            is_fullscreen: false,
            was_maximized_before_fs: false,
            page_fullscreen_tab_id: None,
            modal_open: false,
            startup_window_revealed: false,
            startup_ui_painted: false,
            startup_web_painted: false,
            in_standby: false,
            extensions_dirty: false,
            popup_webview: None,
            relay_webview: None,
            popup_ext_id: None,
            popup_rect_override: None,
            popup_anchor: None,
            popup_floating: false,
            popup_opened_at: None,
            tab_search_window: None,
            tab_search_webview: None,
            tab_search_open: false,
            tab_search_height: 360.0,
            tab_search_opened_at: None,
            tab_search_last_blur_close: None,
            active_native_runtime_ids: HashSet::new(),
            popup_heal_attempted: HashSet::new(),
            pending_popup_open: None,
            // Lazy-detect installed browsers on demand (Settings / Import) so cold startup does ZERO extra disk scans!
            detected_browsers: Vec::new(),
            window_hub: None,
            update_state: updater::UpdateState::default(),
            last_update_check: None,
            favicon_cache,
            tab_drag_active: false,
            web_context,
            incognito_context: None,
        }
    }

    fn try_reveal_startup_window(
        &mut self,
        window: &Window,
        chrome_webview: &WebView,
        force: bool,
    ) -> bool {
        if self.startup_window_revealed {
            return false;
        }
        if !force && !(self.startup_ui_painted && self.startup_web_painted) {
            return false;
        }
        self.startup_window_revealed = true;
        kick_chrome_gpu_repaint(chrome_webview);
        reveal_window_smooth(window);
        self.focus_omnibox_if_newtab(chrome_webview);
        true
    }

    /// Pre-populates initial startup tab metadata in ~0.01ms (without blocking on WebView2 creation)
    /// so `window.__FERRUM_BOOT_STATE__` renders the COMPLETE tab bar, bookmarks & toolbar on Frame 1!
    fn seed_startup_tabs(&mut self, launch: &LaunchArgs) {
        let mut add_seed = |url: String, incog: bool| {
            let id = self.next_tab_id;
            self.next_tab_id += 1;
            let is_internal = url.starts_with("ferrum://");
            let title = if is_internal {
                Self::internal_title(&url)
            } else {
                let d = extract_domain(&url);
                if d.is_empty() {
                    url.clone()
                } else if d.eq_ignore_ascii_case("google.com") {
                    "Google".to_string()
                } else {
                    d
                }
            };
            self.tabs.push(Tab {
                id,
                title,
                url,
                is_loading: false,
                is_pinned: false,
                is_incognito: incog,
                is_sleeping: false,
                last_active: Instant::now(),
                zoom: self.config.default_zoom,
                ads_blocked: 0,
                dnr_blocked_count: 0,
                prev_web_url: None,
                prev_web_title: None,
                forward_internal_url: None,
                cdp_target_id: String::new(),
                webview: None,
            });
            self.active_tab_id = id;
        };

        if launch.welcome {
            add_seed("ferrum://welcome".to_string(), false);
        } else if let Some(ref cli_url) = launch.url {
            let resolved = resolve_omnibox_input(
                cli_url,
                &self.config.google_language,
                self.config.google_safe_search,
            );
            add_seed(resolved, launch.incognito);
        } else if launch.incognito {
            add_seed("ferrum://newtab".to_string(), true);
        } else if !self.config.onboarding_completed {
            add_seed("ferrum://welcome".to_string(), false);
        } else {
            match self.config.startup_mode.as_str() {
                "restore" if !self.storage.last_session_urls.is_empty() => {
                    let urls = self.storage.last_session_urls.clone();
                    for u in urls {
                        add_seed(u, false);
                    }
                }
                "custom" => {
                    let u = self.config.startup_url.clone();
                    add_seed(u, false);
                }
                _ => {
                    add_seed("ferrum://newtab".to_string(), false);
                }
            }
        }
    }

    /// Spawns a non-blocking background GitHub Release check (`Sil-FK/ferrum`).
    fn spawn_update_check(&mut self, proxy: &EventLoopProxy<BrowserEvent>, manual: bool) {
        if matches!(
            self.update_state.status.as_str(),
            "checking" | "downloading" | "installing"
        ) {
            return;
        }
        self.update_state.status = "checking".to_string();
        self.update_state.error.clear();
        self.last_update_check = Some(Instant::now());
        let p = proxy.clone();
        std::thread::spawn(move || {
            let result = updater::check_latest_release();
            let _ = p.send_event(BrowserEvent::UpdateCheckResult { manual, result });
        });
    }

    /// Returns true if any download is currently running or paused in this Ferrum process.
    fn has_active_downloads(&self) -> bool {
        #[cfg(target_os = "windows")]
        let native_active = native_ext::active_download_count() > 0;
        #[cfg(not(target_os = "windows"))]
        let native_active = false;
        native_active
            || self
                .storage
                .downloads
                .iter()
                .any(|d| d.status == "downloading" || d.status == "paused")
    }

    /// Snapshot of currently active/paused downloads to show in the quit confirmation alert.
    fn active_downloads_snapshot(&self) -> Vec<Value> {
        let mut out: Vec<Value> = self
            .storage
            .downloads
            .iter()
            .filter(|d| d.status == "downloading" || d.status == "paused")
            .map(|d| {
                json!({
                    "id": d.id,
                    "filename": d.filename,
                    "status": d.status,
                    "bytes_received": d.bytes_received,
                    "total_bytes": d.total_bytes,
                    "speed_bps": d.speed_bps,
                })
            })
            .collect();
        #[cfg(target_os = "windows")]
        if out.is_empty() && native_ext::active_download_count() > 0 {
            out.push(json!({
                "id": "active",
                "filename": "Téléchargement en cours",
                "status": "downloading",
                "bytes_received": 0,
                "total_bytes": 0,
                "speed_bps": 0,
            }));
        }
        out
    }

    /// If any download is active or paused, focuses the window and displays the Ferrum
    /// confirmation alert instead of closing. Returns `true` when closing was intercepted.
    fn prompt_quit_for_downloads_if_needed(
        &mut self,
        window: &Window,
        chrome_webview: &WebView,
    ) -> bool {
        let active = self.active_downloads_snapshot();
        if active.is_empty() {
            return false;
        }
        if window.is_minimized() {
            window.set_minimized(false);
        }
        window.set_visible(true);
        window.set_focus();
        self.close_extension_popup();
        self.close_tab_search();
        self.modal_open = true;
        self.sync_webview_bounds_and_visibility(window, chrome_webview);
        let _ = chrome_webview.focus();
        if let Ok(items_json) = serde_json::to_string(&active) {
            let _ = chrome_webview.evaluate_script(&format!(
                "window.__ferrumConfirmQuitDownloads && window.__ferrumConfirmQuitDownloads({});",
                items_json
            ));
        }
        true
    }

    /// Unified close handler: shows a quit confirmation alert if a download is in progress,
    /// otherwise enters instant standby or exits cleanly.
    fn request_close_browser(
        &mut self,
        window: &Window,
        chrome_webview: &WebView,
        proxy: &EventLoopProxy<BrowserEvent>,
        control_flow: &mut ControlFlow,
        allow_standby: bool,
    ) {
        if self.prompt_quit_for_downloads_if_needed(window, chrome_webview) {
            return;
        }
        if allow_standby {
            self.enter_standby_or_exit(window, chrome_webview, proxy, control_flow);
        } else {
            window.set_visible(false);
            self.save_session();
            if let Some(ref hub) = self.window_hub {
                hub.unregister();
            }
            *control_flow = ControlFlow::Exit;
            std::process::exit(0);
        }
    }

    /// Called after the user confirms quitting despite active downloads: cancels them cleanly and exits.
    fn force_quit_with_downloads(
        &mut self,
        window: &Window,
        control_flow: &mut ControlFlow,
    ) {
        #[cfg(target_os = "windows")]
        native_ext::cancel_all_downloads();
        let active_ids: Vec<String> = self
            .storage
            .downloads
            .iter()
            .filter(|d| d.status == "downloading" || d.status == "paused")
            .map(|d| d.id.clone())
            .collect();
        for id in active_ids {
            let _ = self.storage.mark_download_canceled(&id);
        }
        window.set_visible(false);
        self.save_session();
        if let Some(ref hub) = self.window_hub {
            hub.unregister();
        }
        *control_flow = ControlFlow::Exit;
        std::process::exit(0);
    }

    /// Handles window close: hides immediately (0ms), saves session, and either enters
    /// ultra-low-RAM 0%-CPU/GPU standby (for ~25ms instant next open!) or exits cleanly.
    fn enter_standby_or_exit(
        &mut self,
        window: &Window,
        chrome_webview: &WebView,
        proxy: &EventLoopProxy<BrowserEvent>,
        control_flow: &mut ControlFlow,
    ) {
        window.set_visible(false);
        self.save_session();

        #[cfg(target_os = "windows")]
        let self_hwnd = {
            use tao::platform::windows::WindowExtWindows;
            window.hwnd()
        };
        #[cfg(not(target_os = "windows"))]
        let self_hwnd = 0isize;

        let all_incog = !self.tabs.is_empty() && self.tabs.iter().all(|t| t.is_incognito);
        let can_standby = self.config.fast_startup_boost
            && self.active_profile_id == "default"
            && !all_incog
            && !window_hub::has_other_visible_window(self_hwnd);

        if !can_standby {
            if let Some(ref hub) = self.window_hub {
                hub.unregister();
            }
            *control_flow = ControlFlow::Exit;
            std::process::exit(0);
        }

        // Enter ultra-lean standby: destroy ALL previous tabs (stops audio/video & frees 90% RAM immediately!),
        // pre-warm 1 fresh clean startup tab silently while hidden, drop to Low memory + Eco priority!
        self.in_standby = true;
        self.modal_open = false;
        self.close_extension_popup();
        self.close_tab_search();
        self.tabs.clear();
        self.closed_tabs.clear();
        if let Some(ref hub) = self.window_hub {
            hub.set_standby(true);
        }

        let warm_url = match self.config.startup_mode.as_str() {
            "custom" if !self.config.startup_url.trim().is_empty() => {
                self.config.startup_url.clone()
            }
            _ => "ferrum://newtab".to_string(),
        };
        self.create_tab(window, proxy, Some(warm_url), false);
        self.sync_webview_bounds_and_visibility(window, chrome_webview);
        self.push_state(chrome_webview);

        let _ = chrome_webview.set_memory_usage_level(MemoryUsageLevel::Low);
        for tab in &self.tabs {
            if let Some(ref wv) = tab.webview {
                let _ = wv.set_memory_usage_level(MemoryUsageLevel::Low);
            }
        }
        set_process_eco_mode(true);

        let p_trim = proxy.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(2200));
            let _ = p_trim.send_event(BrowserEvent::StandbyTrimRam);
        });
    }

    fn internal_title(url: &str) -> String {
        match url.split('?').next().unwrap_or("") {
            "ferrum://newtab" => "Nouvel onglet".to_string(),
            "ferrum://welcome" => "Bienvenue sur Ferrum".to_string(),
            "ferrum://passwords" => "Mots de passe".to_string(),
            "ferrum://extensions" => "Extensions".to_string(),
            "ferrum://settings" => "Paramètres".to_string(),
            "ferrum://history" => "Historique".to_string(),
            "ferrum://bookmarks" => "Favoris".to_string(),
            "ferrum://downloads" => "Téléchargements".to_string(),
            "ferrum://about" => "À propos de Ferrum".to_string(),
            _ => "Ferrum".to_string(),
        }
    }

    fn active_tab(&self) -> Option<&Tab> {
        self.tabs.iter().find(|t| t.id == self.active_tab_id)
    }

    fn active_tab_mut(&mut self) -> Option<&mut Tab> {
        let id = self.active_tab_id;
        self.tabs.iter_mut().find(|t| t.id == id)
    }

    fn content_rect(&self, window: &Window) -> Rect {
        if self.is_fullscreen {
            return Self::full_window_rect(window);
        }
        let scale = window.scale_factor();
        let inner = window.inner_size().to_logical::<f64>(scale);
        let pad = if window.is_maximized() { 0.0 } else { 3.0 };
        let top = self.top_offset.max(84.0);
        let w = (inner.width - self.side_width - pad * 2.0).max(100.0);
        let h = (inner.height - top - pad).max(100.0);
        Rect {
            position: Position::Logical(WryLogicalPosition::new(pad, top)),
            size: Size::Logical(WryLogicalSize::new(w, h)),
        }
    }

    fn full_window_rect(window: &Window) -> Rect {
        let scale = window.scale_factor();
        let inner = window.inner_size().to_logical::<f64>(scale);
        Rect {
            position: Position::Logical(WryLogicalPosition::new(0.0, 0.0)),
            size: Size::Logical(WryLogicalSize::new(
                inner.width.max(100.0),
                inner.height.max(100.0),
            )),
        }
    }

    fn popup_rect(&self, window: &Window) -> Rect {
        let scale = window.scale_factor();
        let inner = window.inner_size().to_logical::<f64>(scale);
        let pad = if window.is_maximized() || self.is_fullscreen {
            0.0
        } else {
            3.0
        };
        if let Some((ox, oy, ow, oh)) = self.popup_rect_override {
            let x = ox.clamp(4.0, (inner.width - 180.0).max(4.0));
            let y = oy.clamp(40.0, (inner.height - 140.0).max(40.0));
            let w = ow.clamp(180.0, (inner.width - x - pad).max(180.0));
            let h = oh.clamp(140.0, (inner.height - y - pad).max(140.0));
            return Rect {
                position: Position::Logical(WryLogicalPosition::new(x, y)),
                size: Size::Logical(WryLogicalSize::new(w, h)),
            };
        }
        let top = self.top_offset.max(84.0) + 196.0;
        let panel_w = self.side_width.max(356.0);
        let x = (inner.width - panel_w + 8.0).max(10.0);
        let w = (panel_w - 16.0 - pad).max(200.0);
        let h = (inner.height - top - 12.0 - pad).max(160.0);
        Rect {
            position: Position::Logical(WryLogicalPosition::new(x, top)),
            size: Size::Logical(WryLogicalSize::new(w, h)),
        }
    }

    fn close_extension_popup(&mut self) {
        self.popup_webview = None;
        self.popup_ext_id = None;
        self.popup_rect_override = None;
        self.popup_anchor = None;
        self.popup_floating = false;
        self.popup_opened_at = None;
    }

    /// Wakes a dormant MV3 Service Worker via a hidden 1x1 extension relay WebView loading
    /// `extension://<runtime_id>/ferrum-relay.html#<payload>`, which calls `chrome.runtime.sendMessage`
    /// natively inside Chromium (starting the sleeping worker even after >30s idle!).
    fn wake_extension_sw_via_relay(
        &mut self,
        window: &Window,
        proxy: &EventLoopProxy<BrowserEvent>,
        runtime_id: &str,
        seq: u64,
        tab: &BridgeTab,
    ) {
        if runtime_id.trim().is_empty() {
            return;
        }
        let payload = json!({
            "__ferrum_internal_relay": true,
            "kind": "action_clicked",
            "seq": seq,
            "tab": tab,
        });
        let Ok(payload_str) = serde_json::to_string(&payload) else {
            return;
        };
        let mut encoded = String::with_capacity(payload_str.len() * 2);
        for &b in payload_str.as_bytes() {
            if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
                encoded.push(b as char);
            } else {
                encoded.push_str(&format!("%{:02X}", b));
            }
        }
        let relay_url = format!("extension://{}/ferrum-relay.html#{}", runtime_id, encoded);

        if let Some(ref rwv) = self.relay_webview {
            let _ = rwv.set_memory_usage_level(MemoryUsageLevel::Normal);
            let _ = rwv.load_url(&relay_url);
        } else {
            let bounds = Rect {
                position: Position::Logical(WryLogicalPosition::new(-20.0, -20.0)),
                size: Size::Logical(WryLogicalSize::new(2.0, 2.0)),
            };
            let wv = WebViewBuilder::with_web_context(&mut self.web_context)
                .with_additional_browser_args(browser_args())
                .with_browser_extensions_enabled(true)
                .with_bounds(bounds)
                .with_url(&relay_url)
                .with_devtools(false)
                .build_as_child(window)
                .ok();
            if let Some(ref w) = wv {
                let _ = w.set_visible(false);
            }
            self.relay_webview = wv;
        }

        let p_sleep = proxy.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(2000));
            let _ = p_sleep.send_event(BrowserEvent::SleepRelayWebView);
        });
    }

    fn tab_search_geometry(&self, window: &Window) -> (PhysicalPosition<i32>, LogicalSize<f64>) {
        let scale = window.scale_factor();
        let inner = window.inner_size().to_logical::<f64>(scale);
        let w = 360.0_f64.min((inner.width - 20.0).max(260.0));
        let h = self
            .tab_search_height
            .clamp(140.0, (inner.height - 52.0).clamp(140.0, 560.0));
        let (ox, oy) = window_client_origin_px(window);
        // Compensate for the invisible WS_SIZEBOX left DWM shadow frame so the visible card edge sits cleanly at x+6
        let px = ox + (6.0 * scale).round() as i32 - invisible_shadow_frame_x(scale);
        let py = oy + (38.0 * scale).round() as i32;
        (PhysicalPosition::new(px, py), LogicalSize::new(w, h))
    }

    fn position_tab_search_window(&self, window: &Window) {
        if let Some(ref ts_win) = self.tab_search_window {
            let (pos, size) = self.tab_search_geometry(window);
            ts_win.set_min_inner_size(None::<LogicalSize<f64>>);
            ts_win.set_max_inner_size(None::<LogicalSize<f64>>);
            ts_win.set_outer_position(pos);
            ts_win.set_inner_size(size);
            ts_win.set_min_inner_size(Some(size));
            ts_win.set_max_inner_size(Some(size));
        }
    }

    fn sync_tab_search_data(&self, reset_query: bool) {
        let Some(ref tswv) = self.tab_search_webview else {
            return;
        };
        let payload = json!({
            "tabs": self.tabs.iter().map(|t| t.info()).collect::<Vec<_>>(),
            "closed": self.closed_tabs,
            "active_tab_id": self.active_tab_id,
            "theme": self.config.theme,
            "lang": self.config.resolved_ui_language(),
        });
        if let Ok(pj) = serde_json::to_string(&payload) {
            let js = format!(
                "window.__setTabSearchData && window.__setTabSearchData({}, {});",
                pj,
                if reset_query { "true" } else { "false" }
            );
            let _ = tswv.evaluate_script(&js);
        }
    }

    fn close_tab_search(&mut self) {
        if self.tab_search_open {
            self.tab_search_open = false;
            self.tab_search_opened_at = None;
            if let Some(ref ts_win) = self.tab_search_window {
                ts_win.set_visible(false);
            }
        }
    }

    fn toggle_tab_search(
        &mut self,
        window: &Window,
        elwt: &EventLoopWindowTarget<BrowserEvent>,
        proxy: &EventLoopProxy<BrowserEvent>,
    ) {
        if self.tab_search_open {
            self.close_tab_search();
            return;
        }
        // If clicking #btn-tab-search just closed the popup via focus-loss 5-250ms ago, don't immediately reopen!
        if self
            .tab_search_last_blur_close
            .take()
            .is_some_and(|t| t.elapsed() < Duration::from_millis(260))
        {
            return;
        }
        self.close_extension_popup();
        self.tab_search_open = true;
        self.tab_search_opened_at = Some(Instant::now());

        if self.tab_search_window.is_none() {
            let (pos, size) = self.tab_search_geometry(window);
            // IMPORTANT: with_undecorated_shadow(true) REQUIRES with_resizable(true) (WS_SIZEBOX)
            // so Windows 11's invisible 8px DWM shadow border matches tao's WM_NCCALCSIZE insets
            // with ZERO black non-client gap! Min/max inner size locks the popup to its exact auto height.
            #[allow(unused_mut)]
            let mut wb = WindowBuilder::new()
                .with_title("Tab Search")
                .with_decorations(false)
                .with_resizable(true)
                .with_visible(false)
                .with_background_color(theme_bg_rgba(&self.config.theme))
                .with_inner_size(size)
                .with_min_inner_size(size)
                .with_max_inner_size(size)
                .with_position(pos);
            #[cfg(target_os = "windows")]
            {
                use tao::platform::windows::WindowExtWindows;
                wb = wb
                    .with_owner_window(window.hwnd())
                    .with_skip_taskbar(true)
                    .with_undecorated_shadow(true);
            }
            if let Ok(popup_win) = wb.build(elwt) {
                style_floating_popup_window(&popup_win, &self.config.theme);
                let p_ipc = proxy.clone();
                let ui_dir = ensure_ui_cache_dir(&self.config.theme);
                let bg_rgba = match self.config.theme.as_str() {
                    "light" => (255, 255, 255, 255),
                    "midnight" => (18, 20, 28, 255),
                    "ocean" => (19, 43, 69, 255),
                    _ => (41, 42, 45, 255),
                };
                let wv = WebViewBuilder::with_web_context(&mut self.web_context)
                    .with_additional_browser_args(browser_args())
                    .with_browser_extensions_enabled(true)
                    .with_default_context_menus(false)
                    .with_background_color(bg_rgba)
                    .with_devtools(false)
                    .with_new_window_req_handler(|_| false)
                    .with_ipc_handler(move |req| {
                        let _ =
                            p_ipc.send_event(BrowserEvent::TabSearchIpc(req.body().to_string()));
                    })
                    .build(&popup_win)
                    .ok();
                if let Some(ref w) = wv {
                    #[cfg(target_os = "windows")]
                    let mapped = native_ext::map_ui_virtual_host(w, "ferrum.ui", &ui_dir);
                    #[cfg(not(target_os = "windows"))]
                    let mapped = false;
                    if mapped {
                        let _ = w.load_url("https://ferrum.ui/tab_search.html");
                    } else {
                        let _ = w.load_html(TAB_SEARCH_HTML);
                    }
                    self.tab_search_webview = wv;
                    self.tab_search_window = Some(popup_win);
                }
            }
        }
        if let Some(ref ts_win) = self.tab_search_window {
            style_floating_popup_window(ts_win, &self.config.theme);
            self.position_tab_search_window(window);
            ts_win.set_visible(true);
            ts_win.set_focus();
            if let Some(ref tswv) = self.tab_search_webview {
                let _ = tswv.focus();
            }
            self.sync_tab_search_data(true);
        } else {
            self.tab_search_open = false;
            self.tab_search_opened_at = None;
        }
    }

    fn resize_floating_extension_popup(&mut self, window: &Window, req_w: f64, req_h: f64) {
        if !self.popup_floating {
            return;
        }
        let Some(ref pwv) = self.popup_webview else {
            return;
        };
        let scale = window.scale_factor();
        let inner = window.inner_size().to_logical::<f64>(scale);
        let (anchor_right, anchor_top) = self.popup_anchor.unwrap_or_else(|| {
            if let Some((ox, oy, ow, _)) = self.popup_rect_override {
                (ox + ow, oy)
            } else {
                ((inner.width - 16.0).max(200.0), self.top_offset.max(84.0) + 4.0)
            }
        });
        let max_w = 800.0_f64.min((inner.width - 24.0).max(220.0));
        let max_h = 720.0_f64.min((inner.height - anchor_top - 14.0).max(160.0));
        let w = req_w.ceil().clamp(180.0, max_w);
        let h = req_h.ceil().clamp(100.0, max_h);
        let x = (anchor_right - w).clamp(12.0, (inner.width - w - 12.0).max(12.0));
        let y = anchor_top.clamp(40.0, (inner.height - h - 8.0).max(40.0));
        if let Some((px, py, pw, ph)) = self.popup_rect_override {
            if (px - x).abs() < 4.0
                && (py - y).abs() < 4.0
                && (pw - w).abs() < 4.0
                && (ph - h).abs() < 4.0
            {
                return;
            }
        }
        self.popup_rect_override = Some((x, y, w, h));
        resize_webview_sync(pwv, self.popup_rect(window), scale);
        bring_webview_to_top(pwv, true);
    }

    fn open_extension_popup_in_panel(
        &mut self,
        window: &Window,
        proxy: &EventLoopProxy<BrowserEvent>,
        ext_id: &str,
        rect_override: Option<(f64, f64, f64, f64)>,
        anchor: Option<(f64, f64)>,
        floating: bool,
    ) -> bool {
        let Some(popup_url) = self.extensions.popup_url_for(ext_id) else {
            self.close_extension_popup();
            return false;
        };
        self.modal_open = false;
        self.popup_webview = None;
        self.popup_floating = floating;
        self.popup_anchor = if floating { anchor } else { None };
        if !floating {
            self.side_width = 356.0;
        }
        self.popup_rect_override = rect_override;
        let bounds = self.popup_rect(window);
        let autosize_js = if floating {
            r##"
(function(){
  if (window.__FERRUM_POPUP_AUTOSIZE__) return;
  window.__FERRUM_POPUP_AUTOSIZE__ = true;

  // Slim native-looking scrollbars only when an extension exceeds Chrome's 640px max popup height
  const injectStyle = () => {
    if (document.getElementById('__ferrum_popup_style')) return;
    const st = document.createElement('style');
    st.id = '__ferrum_popup_style';
    st.textContent = '::-webkit-scrollbar{width:6px;height:6px}::-webkit-scrollbar-thumb{background:rgba(128,128,128,0.38);border-radius:4px}::-webkit-scrollbar-track{background:transparent}';
    (document.head || document.documentElement).appendChild(st);
  };

  let lastW = 0, lastH = 0, rafId = 0, debounceTimer = 0, resizes = 0;
  let ignoreUntil = 0, locked = false;
  const recentSizes = new Map();

  function visibleChildrenMetrics(container) {
    let maxRight = 0, maxBottom = 0, count = 0;
    const skip = new Set(['SCRIPT','STYLE','LINK','META','NOSCRIPT','TEMPLATE','TITLE']);
    const kids = container.children || [];
    for (let i = 0; i < kids.length; i++) {
      const el = kids[i];
      if (!el || skip.has(el.tagName) || el.hidden) continue;
      const cs = getComputedStyle(el);
      if (cs.display === 'none' || cs.visibility === 'hidden') continue;
      const r = el.getBoundingClientRect();
      if (r.width < 1 && r.height < 1) continue;
      if ((cs.position === 'fixed' || cs.position === 'absolute') && (r.width > 900 || r.height > 900)) continue;
      count++;
      const mr = parseFloat(cs.marginRight) || 0;
      const mb = parseFloat(cs.marginBottom) || 0;
      const right = cs.overflowX === 'visible'
        ? Math.max(r.right + mr, r.left + (el.scrollWidth || 0))
        : (r.right + mr);
      const bottom = cs.overflowY === 'visible'
        ? Math.max(r.bottom + mb, r.top + (el.scrollHeight || 0))
        : (r.bottom + mb);
      if (right > maxRight) maxRight = right;
      if (bottom > maxBottom) maxBottom = bottom;
    }
    return { maxRight, maxBottom, count };
  }

  function measureAndSync() {
    rafId = 0;
    if (locked || resizes >= 12) return;
    const now = performance.now();
    if (resizes > 0 && now < ignoreUntil) return;

    const docEl = document.documentElement;
    const body = document.body;
    if (!docEl || !body) return;
    if (body.hidden) return;
    const bcs = getComputedStyle(body);
    if (bcs.display === 'none' || bcs.visibility === 'hidden') return;

    injectStyle();
    const padR = parseFloat(bcs.paddingRight) || 0;
    const padB = parseFloat(bcs.paddingBottom) || 0;
    const bodyRect = body.getBoundingClientRect();

    let m = visibleChildrenMetrics(body);
    // If body wraps a single block root (e.g. #root / #app / #wrapper) stretched to viewport,
    // also inspect its inner visible flow children so fixed-size or shrink-to-fit cards fit snugly!
    if (m.count === 1) {
      for (let i = 0; i < body.children.length; i++) {
        const el = body.children[i];
        if (!el || el.hidden) continue;
        const cs = getComputedStyle(el);
        if (cs.display === 'none' || cs.visibility === 'hidden') continue;
        const r = el.getBoundingClientRect();
        if (r.width >= 1 && r.height >= 1) {
          const inner = visibleChildrenMetrics(el);
          if (inner.count > 0) {
            const epR = parseFloat(cs.paddingRight) || 0;
            const epB = parseFloat(cs.paddingBottom) || 0;
            if (Math.abs(r.width - window.innerWidth) <= 4 && inner.maxRight + epR >= 160 && inner.maxRight + epR < r.width - 8) {
              m.maxRight = inner.maxRight + epR;
            }
            if (Math.abs(r.height - window.innerHeight) <= 4 && inner.maxBottom + epB >= 80 && inner.maxBottom + epB < r.height - 8) {
              m.maxBottom = inner.maxBottom + epB;
            }
          }
          break;
        }
      }
    }

    const childrenW = m.maxRight > 0 ? m.maxRight + padR : 0;
    const childrenH = m.maxBottom > 0 ? m.maxBottom + padB : 0;
    if (childrenW < 40 && childrenH < 40 && bodyRect.width < 40 && bodyRect.height < 40) return;

    const overflowW = Math.max(docEl.scrollWidth || 0, body.scrollWidth || 0);
    const overflowH = Math.max(docEl.scrollHeight || 0, body.scrollHeight || 0);

    let natW;
    if (overflowW > window.innerWidth + 2) {
      natW = overflowW;
    } else if (bodyRect.width >= 150 && bodyRect.width < window.innerWidth - 6) {
      natW = Math.max(bodyRect.width, childrenW);
    } else if (childrenW >= 150 && childrenW < window.innerWidth - 6) {
      natW = childrenW;
    } else {
      // Content already fills viewport width cleanly — keep current width instead of creeping +2px every frame!
      natW = window.innerWidth;
    }

    let natH;
    if (overflowH > window.innerHeight + 2) {
      natH = overflowH;
    } else if (bodyRect.height >= 80 && bodyRect.height < window.innerHeight - 6) {
      natH = Math.max(bodyRect.height, childrenH);
    } else if (childrenH >= 80 && childrenH < window.innerHeight - 6) {
      natH = childrenH;
    } else {
      natH = window.innerHeight;
    }

    // Account for 1px WS_BORDER on each side (+2px total) ONLY when sizing from real content, never compounding!
    const extraW = natH > 716 ? 8 : 2;
    const w = Math.ceil(Math.max(180, Math.min(800, natW + (natW === window.innerWidth ? 2 : extraW))));
    const h = Math.ceil(Math.max(100, Math.min(720, natH + 2)));

    // Deadzone: require >= 6px change after the initial fit so 1-4px DPI / scrollbar rounding NEVER oscillates!
    const minDelta = resizes === 0 ? 2 : 6;
    if (Math.abs(w - lastW) < minDelta && Math.abs(h - lastH) < minDelta) return;

    // Flip-flop oscillation breaker: if we're asked to bounce back to a size we just left, lock at the larger size!
    const key = w + 'x' + h;
    const prevAt = recentSizes.get(key);
    if (prevAt && (now - prevAt) < 2500) {
      locked = true;
      const safeW = Math.max(w, lastW);
      const safeH = Math.max(h, lastH);
      if (safeW !== lastW || safeH !== lastH) {
        lastW = safeW;
        lastH = safeH;
        try {
          window.ipc.postMessage(JSON.stringify({ cmd: 'resize_popup', w: safeW, h: safeH }));
        } catch(_) {}
      }
      return;
    }

    recentSizes.set(key, now);
    lastW = w;
    lastH = h;
    resizes++;
    ignoreUntil = now + 140;
    try {
      window.ipc.postMessage(JSON.stringify({ cmd: 'resize_popup', w, h }));
    } catch(_) {}
  }

  function schedule(immediate) {
    if (locked || resizes >= 12) return;
    if (immediate || resizes < 2) {
      if (!rafId) rafId = requestAnimationFrame(measureAndSync);
      return;
    }
    if (debounceTimer) clearTimeout(debounceTimer);
    debounceTimer = setTimeout(() => {
      debounceTimer = 0;
      if (!rafId) rafId = requestAnimationFrame(measureAndSync);
    }, 65);
  }

  function startObservers() {
    injectStyle();
    schedule(true);
    try {
      const ro = new ResizeObserver(() => schedule(false));
      if (document.body) {
        ro.observe(document.body);
        if (document.body.firstElementChild) ro.observe(document.body.firstElementChild);
      }
    } catch(_) {}
    try {
      const mo = new MutationObserver(() => schedule(false));
      if (document.body) {
        mo.observe(document.body, {
          attributes: true,
          attributeFilter: ['hidden'],
          childList: true,
          subtree: true
        });
      }
    } catch(_) {}
    if (document.fonts && document.fonts.ready) {
      document.fonts.ready.then(() => schedule(true)).catch(() => {});
    }
    setTimeout(() => schedule(true), 80);
    setTimeout(() => schedule(true), 240);
    setTimeout(() => schedule(false), 600);
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', startObservers, { once: true });
  } else {
    startObservers();
  }
  window.addEventListener('load', schedule, { once: true });
})();
"##
        } else {
            ""
        };
        let init_shim = format!(
            "{}\n{}\ntry{{window.close=function(){{try{{window.ipc.postMessage('close_popup_auto');}}catch(_){{}}}};}}catch(_){{}}\nwindow.addEventListener('keydown', e => {{ if (e.key === 'Escape') {{ try {{ window.ipc.postMessage('close_popup'); }} catch(_){{}} }} }}, true);",
            self.ext_bridge.build_shim_js(ext_id),
            autosize_js
        );
        let p_ipc = proxy.clone();
        let p_newwin = proxy.clone();
        let p_nav = proxy.clone();
        let active_tid = self.active_tab_id;
        let allowed_ext_host = extract_extension_host(&popup_url);
        let wv = WebViewBuilder::with_web_context(&mut self.web_context)
            .with_additional_browser_args(browser_args())
            .with_browser_extensions_enabled(true)
            .with_bounds(bounds)
            .with_initialization_script(&init_shim)
            .with_navigation_handler(move |nav_url| {
                // Strictly lock popup main-frame navigation to this extension's own pages.
                // Any external http(s) link opens cleanly in a Ferrum tab instead!
                let nav_host = extract_extension_host(&nav_url);
                let is_allowed_ext_page = match (&allowed_ext_host, &nav_host) {
                    (Some(expected), Some(actual)) => expected.eq_ignore_ascii_case(actual),
                    (None, Some(_)) => true,
                    _ => false,
                };
                if is_allowed_ext_page {
                    return true;
                }
                let lower = nav_url.to_ascii_lowercase();
                if lower.starts_with("http://") || lower.starts_with("https://") {
                    let _ = p_nav.send_event(BrowserEvent::TabNewWindow(active_tid, nav_url));
                    let _ = p_nav.send_event(BrowserEvent::CloseExtensionPopup);
                }
                false
            })
            .with_new_window_req_handler(move |req_url| {
                // NEVER allow an external Edge window to pop out of an extension popup!
                // Open dashboard / options / links cleanly inside a new Ferrum tab!
                let _ = p_newwin.send_event(BrowserEvent::TabNewWindow(active_tid, req_url));
                let _ = p_newwin.send_event(BrowserEvent::CloseExtensionPopup);
                false
            })
            .with_ipc_handler(move |req| {
                let body = req.body();
                if body == "close_popup" {
                    let _ = p_ipc.send_event(BrowserEvent::CloseExtensionPopup);
                } else if body == "close_popup_auto" {
                    let _ = p_ipc.send_event(BrowserEvent::CloseExtensionPopupAuto);
                } else if body.starts_with('{') {
                    if let Ok(v) = serde_json::from_str::<serde_json::Value>(body) {
                        if v.get("cmd").and_then(|c| c.as_str()) == Some("resize_popup") {
                            if let (Some(w), Some(h)) = (
                                v.get("w").and_then(|x| x.as_f64()),
                                v.get("h").and_then(|x| x.as_f64()),
                            ) {
                                let _ = p_ipc.send_event(BrowserEvent::ResizeExtensionPopup(w, h));
                            }
                        }
                    }
                }
            })
            .with_url(&popup_url)
            .with_devtools(true)
            .build_as_child(window)
            .ok();
        if let Some(ref w) = wv {
            #[cfg(target_os = "windows")]
            {
                let p_err = proxy.clone();
                let eid_err = ext_id.to_string();
                native_ext::attach_navigation_error_handler(w, move || {
                    let _ = p_err.send_event(BrowserEvent::ExtensionPopupNavFailed(eid_err.clone()));
                });
            }
            let _ = w.set_visible(true);
            bring_webview_to_top(w, floating);
            let _ = w.focus();
        }
        self.popup_webview = wv;
        self.popup_ext_id = Some(ext_id.to_string());
        self.popup_opened_at = Some(Instant::now());
        self.popup_webview.is_some()
    }

    /// Ultra-fast 240 Hz resize path called on `WindowEvent::Resized`: ONLY synchronously updates
    /// bounds of the visible UI shell + active web tab + popup (ZERO COM visibility/memory/Z-order storms!).
    fn resize_webviews_fast(&self, window: &Window, chrome_webview: &WebView) {
        if window.is_minimized() {
            return;
        }
        let scale = window.scale_factor();
        let active_is_web = self
            .active_tab()
            .map(|t| !t.url.starts_with("ferrum://"))
            .unwrap_or(false);
        let hide_chrome_for_fs = self.is_fullscreen && active_is_web && !self.modal_open;
        if !hide_chrome_for_fs {
            resize_webview_sync(chrome_webview, Self::full_window_rect(window), scale);
        }
        if !self.modal_open && active_is_web {
            if let Some(tab) = self.active_tab() {
                if let Some(ref wv) = tab.webview {
                    resize_webview_sync(wv, self.content_rect(window), scale);
                }
            }
        }
        if let Some(ref pwv) = self.popup_webview {
            if !self.modal_open
                && !self.is_fullscreen
                && (self.popup_floating || self.side_width > 0.0)
            {
                resize_webview_sync(pwv, self.popup_rect(window), scale);
            }
        }
    }

    fn sync_webview_bounds_and_visibility(&self, window: &Window, chrome_webview: &WebView) {
        let scale = window.scale_factor();
        let active_is_web = self
            .active_tab()
            .map(|t| !t.url.starts_with("ferrum://"))
            .unwrap_or(false);
        let hide_chrome_for_fs = self.is_fullscreen && active_is_web && !self.modal_open;
        if hide_chrome_for_fs {
            let _ = chrome_webview.set_visible(false);
        } else {
            resize_webview_sync(chrome_webview, Self::full_window_rect(window), scale);
            let _ = chrome_webview.set_visible(true);
        }
        let content = self.content_rect(window);
        for tab in &self.tabs {
            if let Some(ref wv) = tab.webview {
                let should_show = !self.modal_open
                    && tab.id == self.active_tab_id
                    && !tab.url.starts_with("ferrum://");
                if should_show {
                    let _ = wv.set_memory_usage_level(MemoryUsageLevel::Normal);
                    resize_webview_sync(wv, content, scale);
                    let _ = wv.set_visible(true);
                    bring_webview_to_top(wv, false);
                } else {
                    let _ = wv.set_visible(false);
                    // Immediately drop background tab memory footprint in WebView2
                    let _ = wv.set_memory_usage_level(MemoryUsageLevel::Low);
                }
            }
        }
        if let Some(ref pwv) = self.popup_webview {
            let show_popup = !self.modal_open
                && (!self.is_fullscreen || self.popup_floating)
                && (self.popup_floating || self.side_width > 0.0);
            if show_popup {
                resize_webview_sync(pwv, self.popup_rect(window), scale);
                let _ = pwv.set_visible(true);
                bring_webview_to_top(pwv, self.popup_floating);
            } else {
                let _ = pwv.set_visible(false);
            }
        }
        if let Some(ref ts_win) = self.tab_search_window {
            if self.tab_search_open && !self.modal_open && !self.is_fullscreen {
                self.position_tab_search_window(window);
            } else {
                ts_win.set_visible(false);
            }
        }
    }

    /// Automatically hibernates idle background tabs to keep RAM and CPU minimal (zero background polling!).
    fn sweep_idle_tabs(&mut self) -> usize {
        if self.config.memory_saver_minutes == 0 {
            return 0;
        }
        let threshold = Duration::from_secs(self.config.memory_saver_minutes * 60);
        let now = Instant::now();
        let active = self.active_tab_id;
        let mut slept = 0;

        // 1. Time-based sleep (tabs idle >= memory_saver_minutes)
        for tab in &mut self.tabs {
            if tab.id != active
                && !tab.is_pinned
                && !tab.is_sleeping
                && !tab.url.starts_with("ferrum://")
                && tab.webview.is_some()
                && now.duration_since(tab.last_active) >= threshold
            {
                tab.webview = None;
                tab.is_sleeping = true;
                tab.is_loading = false;
                slept += 1;
            }
        }

        // 2. Smart RAM/GPU cap: keep at most 6 live unpinned WebViews (active + 5 most recently used);
        //    older excess background tabs automatically hibernate to 0 MB RAM / 0% CPU-GPU!
        const MAX_LIVE_UNPINNED: usize = 6;
        let mut live_bg: Vec<(usize, Instant)> = self
            .tabs
            .iter()
            .enumerate()
            .filter(|(_, t)| {
                t.id != active
                    && !t.is_pinned
                    && !t.is_sleeping
                    && !t.url.starts_with("ferrum://")
                    && t.webview.is_some()
            })
            .map(|(idx, t)| (idx, t.last_active))
            .collect();
        if live_bg.len() >= MAX_LIVE_UNPINNED {
            live_bg.sort_by_key(|(_, ts)| *ts);
            let to_sleep = live_bg.len() - (MAX_LIVE_UNPINNED - 1);
            for (idx, _) in live_bg.into_iter().take(to_sleep) {
                self.tabs[idx].webview = None;
                self.tabs[idx].is_sleeping = true;
                self.tabs[idx].is_loading = false;
                slept += 1;
            }
        }
        slept
    }

    /// Manually puts a specific tab to sleep to free its WebView2 RAM immediately.
    fn hibernate_tab(&mut self, id: u64) -> bool {
        if id == self.active_tab_id {
            return false;
        }
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id) {
            if !tab.url.starts_with("ferrum://") && tab.webview.is_some() {
                tab.webview = None;
                tab.is_sleeping = true;
                tab.is_loading = false;
                return true;
            }
        }
        false
    }

    /// Sleeps all inactive non-pinned web tabs in 1 click (RAM Saver boost!).
    fn hibernate_all_inactive(&mut self) -> usize {
        let active = self.active_tab_id;
        let mut count = 0;
        for tab in &mut self.tabs {
            if tab.id != active
                && !tab.is_pinned
                && !tab.url.starts_with("ferrum://")
                && tab.webview.is_some()
            {
                tab.webview = None;
                tab.is_sleeping = true;
                tab.is_loading = false;
                count += 1;
            }
        }
        count
    }

    /// Wakes a sleeping tab when the user switches to it.
    fn switch_to_tab(
        &mut self,
        window: &Window,
        proxy: &EventLoopProxy<BrowserEvent>,
        id: u64,
    ) {
        let Some(pos) = self.tabs.iter().position(|t| t.id == id) else {
            return;
        };
        if self.page_fullscreen_tab_id.is_some() && self.page_fullscreen_tab_id != Some(id) {
            self.set_fullscreen(window, false, None);
        }
        if let Some(prev) = self.active_tab_mut() {
            prev.last_active = Instant::now();
        }
        self.modal_open = false;
        self.active_tab_id = id;
        self.tabs[pos].last_active = Instant::now();

        if self.tabs[pos].is_sleeping && !self.tabs[pos].url.starts_with("ferrum://") {
            let url = self.tabs[pos].url.clone();
            let incog = self.tabs[pos].is_incognito;
            let zoom = self.tabs[pos].zoom;
            let wv = self.spawn_tab_webview(window, proxy, id, &url, incog);
            if let Some(ref w) = wv {
                let _ = w.zoom(zoom);
            }
            self.tabs[pos].webview = wv;
            self.tabs[pos].is_sleeping = false;
            self.tabs[pos].is_loading = true;
        }
        self.sweep_idle_tabs();
    }

    fn create_tab(
        &mut self,
        window: &Window,
        proxy: &EventLoopProxy<BrowserEvent>,
        initial_url: Option<String>,
        incognito: bool,
    ) -> u64 {
        if let Some(prev) = self.active_tab_mut() {
            prev.last_active = Instant::now();
        }

        let id = self.next_tab_id;
        self.next_tab_id += 1;

        let url = initial_url.unwrap_or_else(|| "ferrum://newtab".to_string());
        let is_internal = url.starts_with("ferrum://");
        let title = if is_internal {
            Self::internal_title(&url)
        } else {
            let d = extract_domain(&url);
            if d.is_empty() {
                url.clone()
            } else {
                d
            }
        };

        let mut tab = Tab {
            id,
            title,
            url: url.clone(),
            is_loading: !is_internal,
            is_pinned: false,
            is_incognito: incognito,
            is_sleeping: false,
            last_active: Instant::now(),
            zoom: self.config.default_zoom,
            ads_blocked: 0,
            dnr_blocked_count: 0,
            prev_web_url: None,
            prev_web_title: None,
            forward_internal_url: None,
            cdp_target_id: String::new(),
            webview: None,
        };

        if !is_internal {
            tab.webview = self.spawn_tab_webview(window, proxy, id, &url, incognito);
            if let Some(ref wv) = tab.webview {
                let _ = wv.zoom(tab.zoom);
            }
        }

        self.modal_open = false;
        self.tabs.push(tab);
        self.active_tab_id = id;
        self.sweep_idle_tabs();
        id
    }

    fn spawn_tab_webview(
        &mut self,
        window: &Window,
        proxy: &EventLoopProxy<BrowserEvent>,
        tab_id: u64,
        url: &str,
        incognito: bool,
    ) -> Option<WebView> {
        let bounds = self.content_rect(window);
        let ui_lang = self.config.resolved_ui_language();
        let core_script = build_core_tab_script(
            tab_id,
            self.config.adblock_enabled,
            self.adblocker.blocked_domains_js_array(),
            self.config.offer_save_passwords && !incognito,
            self.config.auto_fill_passwords,
            &ui_lang,
        );
        let mut ext_script = self.extensions.build_injection_script();
        if let Some(ext_host) = extract_extension_host(url) {
            // Bind extension tab strictly to its real installed Ferrum extension ID & per-extension token.
            if let Some(ext_id) = self
                .extensions
                .extensions
                .iter()
                .find(|e| {
                    !e.builtin
                        && !e.runtime_id.is_empty()
                        && e.runtime_id.eq_ignore_ascii_case(&ext_host)
                })
                .map(|e| e.id.clone())
            {
                ext_script = format!("{}\n{}", self.ext_bridge.build_shim_js(&ext_id), ext_script);
            }
        }

        let p_ipc = proxy.clone();
        let p_title = proxy.clone();
        let p_load = proxy.clone();
        let p_newwin = proxy.clone();
        let p_nav = proxy.clone();

        let adblocker = Arc::clone(&self.adblocker);
        let adblock_flag = Arc::clone(&self.adblock_flag);
        let block_popups_flag = Arc::clone(&self.block_popups_flag);
        let dl_dir_ref = Arc::clone(&self.download_dir_shared);

        let ctx = if incognito {
            if self.incognito_context.is_none() {
                let incog_profile = local_data_dir().join("WebView2Incognito");
                let _ = std::fs::create_dir_all(&incog_profile);
                self.incognito_context = Some(WebContext::new(Some(incog_profile)));
            }
            self.incognito_context.as_mut().unwrap()
        } else {
            &mut self.web_context
        };

        let bg_rgba = match self.config.theme.as_str() {
            "light" => (255, 255, 255, 255),
            "midnight" => (10, 12, 18, 255),
            _ => (32, 33, 36, 255),
        };
        let combined_init_script = if ext_script.is_empty() {
            core_script
        } else {
            format!("{}\n{}", core_script, ext_script)
        };
        let builder = WebViewBuilder::with_web_context(ctx)
            .with_additional_browser_args(browser_args())
            .with_browser_extensions_enabled(!incognito)
            .with_default_context_menus(false)
            .with_background_color(bg_rgba)
            .with_bounds(bounds)
            .with_url(url)
            .with_incognito(incognito)
            .with_devtools(true)
            .with_initialization_script(&combined_init_script)
            .with_ipc_handler(move |req| {
                let _ = p_ipc.send_event(BrowserEvent::TabIpc(req.body().to_string()));
            })
            .with_document_title_changed_handler(move |title| {
                let _ = p_title.send_event(BrowserEvent::TabTitleChanged(tab_id, title));
            })
            .with_on_page_load_handler(move |ev, loaded_url| {
                let _ = p_load.send_event(BrowserEvent::TabPageLoad(tab_id, ev, loaded_url));
            })
            .with_navigation_handler(move |nav_url| {
                let lower = nav_url.to_ascii_lowercase();
                let is_media_host = lower.contains("youtube.com/")
                    || lower.contains("youtu.be/")
                    || lower.contains("googlevideo.com/")
                    || lower.contains("twitch.tv/");
                if !is_media_host && *adblock_flag.read().unwrap() && adblocker.should_block_url(&nav_url) {
                    let _ = p_nav.send_event(BrowserEvent::TabAdBlocked(tab_id));
                    return false;
                }
                true
            })
            .with_new_window_req_handler(move |req_url| {
                let is_ext_page = req_url.starts_with("chrome-extension://")
                    || req_url.starts_with("extension://");
                if !is_ext_page && *block_popups_flag.read().unwrap() {
                    return false;
                }
                let _ = p_newwin.send_event(BrowserEvent::TabNewWindow(tab_id, req_url));
                false
            });

        let wv = builder.build_as_child(window).ok();
        #[cfg(target_os = "windows")]
        if let Some(ref w) = wv {
            let p_fs = proxy.clone();
            native_ext::attach_fullscreen_handler(w, move |is_fs| {
                let _ = p_fs.send_event(BrowserEvent::TabFullscreenChanged(tab_id, is_fs));
            });
            let p_cdp = proxy.clone();
            native_ext::query_cdp_target_id(w, move |target_id| {
                let _ = p_cdp.send_event(BrowserEvent::TabCdpTargetId(tab_id, target_id));
            });
            let p_dl = proxy.clone();
            let dl_dir = Arc::clone(&dl_dir_ref);
            native_ext::attach_download_handler(
                w,
                move |filename| {
                    let dir = dl_dir.read().unwrap().clone();
                    let _ = std::fs::create_dir_all(&dir);
                    unique_download_path(&dir, filename)
                },
                move |ev| {
                    let _ = p_dl.send_event(BrowserEvent::NativeDownload(ev));
                },
            );
        }
        wv
    }

    fn navigate_active_tab(
        &mut self,
        window: &Window,
        proxy: &EventLoopProxy<BrowserEvent>,
        raw_input: &str,
    ) {
        let resolved = resolve_omnibox_input(
            raw_input,
            &self.config.google_language,
            self.config.google_safe_search,
        );
        let active_id = self.active_tab_id;
        let Some(pos) = self.tabs.iter().position(|t| t.id == active_id) else {
            return;
        };

        self.modal_open = false;
        self.tabs[pos].is_sleeping = false;
        self.tabs[pos].last_active = Instant::now();

        if resolved.starts_with("ferrum://") {
            let cur_url = self.tabs[pos].url.clone();
            let cur_title = self.tabs[pos].title.clone();
            if !cur_url.starts_with("ferrum://") && !cur_url.is_empty() {
                self.tabs[pos].prev_web_url = Some(cur_url);
                self.tabs[pos].prev_web_title = Some(cur_title);
            }
            self.tabs[pos].forward_internal_url = None;
            if let Some(ref wv) = self.tabs[pos].webview {
                let _ = wv.set_visible(false);
            }
            self.tabs[pos].url = resolved.clone();
            self.tabs[pos].title = Self::internal_title(&resolved);
            self.tabs[pos].is_loading = false;
            return;
        }

        let incognito = self.tabs[pos].is_incognito;
        let zoom = self.tabs[pos].zoom;
        self.tabs[pos].prev_web_url = None;
        self.tabs[pos].prev_web_title = None;
        self.tabs[pos].forward_internal_url = None;
        self.tabs[pos].url = resolved.clone();
        self.tabs[pos].is_loading = true;
        self.tabs[pos].ads_blocked = 0;
        self.tabs[pos].dnr_blocked_count = 0;

        if self.tabs[pos].webview.is_some() {
            if let Some(ref wv) = self.tabs[pos].webview {
                let _ = wv.load_url(&resolved);
                let _ = wv.set_visible(true);
            }
        } else {
            let wv = self.spawn_tab_webview(window, proxy, active_id, &resolved, incognito);
            if let Some(ref w) = wv {
                let _ = w.zoom(zoom);
            }
            self.tabs[pos].webview = wv;
        }
    }

    /// Spawns a fresh independent Ferrum window (supports Ctrl+N, Incognito, Tab Detaching & Multi-Profile switching!).
    fn spawn_new_window(
        url: Option<&str>,
        incognito: bool,
        profile_id: Option<&str>,
        x: Option<f64>,
        y: Option<f64>,
    ) {
        if let Ok(exe) = std::env::current_exe() {
            let mut cmd = Command::new(exe);
            if let Some(u) = url {
                cmd.arg("--url").arg(u);
            }
            if incognito {
                cmd.arg("--incognito");
            }
            if let Some(pid) = profile_id {
                cmd.arg("--profile").arg(pid);
            }
            if let Some(px) = x {
                cmd.arg("--x").arg(format!("{}", px.round() as i32));
            }
            if let Some(py) = y {
                cmd.arg("--y").arg(format!("{}", py.round() as i32));
            }
            let _ = cmd.spawn();
        }
    }

    /// Detaches a tab into its own independent window right at the dropped screen position!
    fn detach_tab(
        &mut self,
        window: &Window,
        proxy: &EventLoopProxy<BrowserEvent>,
        tab_id: u64,
        screen_x: Option<f64>,
        screen_y: Option<f64>,
    ) -> bool {
        let Some(pos) = self.tabs.iter().position(|t| t.id == tab_id) else {
            return false;
        };
        let url = self.tabs[pos].url.clone();
        let incog = self.tabs[pos].is_incognito;

        // Calculate sensible new window position
        let (wx, wy) = if let (Some(sx), Some(sy)) = (screen_x, screen_y) {
            (Some((sx - 180.0).max(20.0)), Some((sy - 20.0).max(20.0)))
        } else if let Ok(p) = window.outer_position() {
            let scale = window.scale_factor();
            let lp = p.to_logical::<f64>(scale);
            (Some(lp.x + 36.0), Some(lp.y + 36.0))
        } else {
            (None, None)
        };

        Self::spawn_new_window(Some(&url), incog, Some(&self.active_profile_id), wx, wy);

        if self.tabs.len() > 1 {
            self.tabs.remove(pos);
            if self.active_tab_id == tab_id {
                let next_idx = pos.min(self.tabs.len() - 1);
                let next_id = self.tabs[next_idx].id;
                self.switch_to_tab(window, proxy, next_id);
            }
            true
        } else {
            // If detaching the last tab, open a clean new tab in the original window
            self.tabs.remove(pos);
            self.create_tab(window, proxy, Some("ferrum://newtab".to_string()), false);
            true
        }
    }

    fn reorder_tab(&mut self, from_id: u64, to_id: u64) {
        if from_id == to_id {
            return;
        }
        let Some(from_idx) = self.tabs.iter().position(|t| t.id == from_id) else {
            return;
        };
        let Some(to_idx) = self.tabs.iter().position(|t| t.id == to_id) else {
            return;
        };
        let tab = self.tabs.remove(from_idx);
        self.tabs.insert(to_idx, tab);
    }

    fn apply_tab_order(&mut self, ordered_ids: &[u64]) {
        if ordered_ids.len() != self.tabs.len() {
            return;
        }
        let mut new_tabs = Vec::with_capacity(self.tabs.len());
        for &id in ordered_ids {
            if let Some(pos) = self.tabs.iter().position(|t| t.id == id) {
                new_tabs.push(self.tabs.remove(pos));
            }
        }
        new_tabs.append(&mut self.tabs);
        self.tabs = new_tabs;
    }

    /// Closes the given tab. Returns `true` if no tabs remain (so the browser should exit cleanly).
    fn close_tab(&mut self, window: &Window, proxy: &EventLoopProxy<BrowserEvent>, id: u64) -> bool {
        self.modal_open = false;
        if self.page_fullscreen_tab_id == Some(id) {
            self.set_fullscreen(window, false, None);
        }
        if let Some(pos) = self.tabs.iter().position(|t| t.id == id) {
            let removed = self.tabs.remove(pos);
            if !removed.is_incognito && !removed.url.starts_with("ferrum://") {
                self.closed_tabs.insert(
                    0,
                    ClosedTab {
                        title: removed.title,
                        url: removed.url,
                        closed_at: Utc::now().to_rfc3339(),
                    },
                );
                if self.closed_tabs.len() > 25 {
                    self.closed_tabs.truncate(25);
                }
            }
            if self.tabs.is_empty() {
                return true;
            } else if self.active_tab_id == id {
                let next_idx = pos.min(self.tabs.len() - 1);
                let next_id = self.tabs[next_idx].id;
                self.switch_to_tab(window, proxy, next_id);
            }
        }
        false
    }

    fn close_other_tabs(&mut self, keep_id: u64) {
        self.tabs.retain(|t| t.id == keep_id || t.is_pinned);
        self.active_tab_id = keep_id;
    }

    fn set_fullscreen(&mut self, window: &Window, enable: bool, page_tab_id: Option<u64>) {
        if enable {
            if !self.is_fullscreen {
                self.was_maximized_before_fs = window.is_maximized();
                self.is_fullscreen = true;
                self.close_extension_popup();
                self.close_tab_search();
                window.set_fullscreen(Some(Fullscreen::Borderless(None)));
            }
            if page_tab_id.is_some() {
                self.page_fullscreen_tab_id = page_tab_id;
            }
        } else {
            self.page_fullscreen_tab_id = None;
            if self.is_fullscreen {
                self.is_fullscreen = false;
                window.set_fullscreen(None);
                if self.was_maximized_before_fs {
                    window.set_maximized(true);
                }
            }
        }
    }

    fn toggle_fullscreen(&mut self, window: &Window) {
        if self.is_fullscreen {
            if let Some(tab) = self.active_tab() {
                if let Some(ref wv) = tab.webview {
                    let _ = wv.evaluate_script(
                        "if(document.fullscreenElement){document.exitFullscreen().catch(()=>{});}",
                    );
                }
            }
            self.set_fullscreen(window, false, None);
        } else {
            self.set_fullscreen(window, true, None);
        }
    }

    /// Ultra-fast lightweight tab-only push (~1 KB JSON instead of ~200 KB full state!)
    /// Used on frequent title & loading-start ticks for instant 60+ FPS responsiveness.
    fn push_tabs_fast(&self, chrome_webview: &WebView) {
        let bridge_tabs: Vec<BridgeTab> = self
            .tabs
            .iter()
            .enumerate()
            .map(|(idx, t)| BridgeTab {
                id: t.id,
                index: idx,
                window_id: 1,
                active: t.id == self.active_tab_id,
                highlighted: t.id == self.active_tab_id,
                pinned: t.is_pinned,
                incognito: t.is_incognito,
                url: t.url.clone(),
                title: t.title.clone(),
                status: if t.is_loading {
                    "loading".to_string()
                } else {
                    "complete".to_string()
                },
                fav_icon_url: String::new(),
                cdp_target_id: t.cdp_target_id.clone(),
            })
            .collect();
        self.ext_bridge.update_tabs(bridge_tabs);
        let infos: Vec<TabInfo> = self.tabs.iter().map(|t| t.info()).collect();
        if let Ok(tj) = serde_json::to_string(&infos) {
            let js = format!(
                "window.__ferrumTabsPatch && window.__ferrumTabsPatch({}, {});",
                tj, self.active_tab_id
            );
            let _ = chrome_webview.evaluate_script(&js);
        }
    }

    /// Ultra-slim ~3 KB Frame-1 boot state embedded in chrome.html (skips 250 history items,
    /// credentials & downloads on Frame 1 so cold HTML/JS parse is ~3x faster!).
    fn build_boot_state_json(&self) -> String {
        let ext_badges: HashMap<String, (String, String, String)> = self
            .ext_bridge
            .resolve_badges_for_tab(self.active_tab_id, 0);
        let bar_bookmarks: Vec<_> = self
            .storage
            .bookmarks
            .iter()
            .filter(|b| b.on_bar)
            .take(28)
            .collect();
        let pinned_exts: Vec<_> = self
            .extensions
            .extensions
            .iter()
            .filter(|e| e.enabled && e.pinned)
            .map(|e| e.ui_info())
            .collect();
        let detected_os_lang = detect_windows_language();
        let resolved_lang = self.config.resolved_ui_language();
        let payload = json!({
            "tabs": self.tabs.iter().map(|t| t.info()).collect::<Vec<_>>(),
            "active_tab_id": self.active_tab_id,
            "config": self.config,
            "detected_os_language": detected_os_lang,
            "resolved_ui_language": resolved_lang,
            "bookmarks": bar_bookmarks,
            "history": [],
            "downloads": [],
            "shortcuts": self.storage.shortcuts,
            "quick_notes": "",
            "extensions": pinned_exts,
            "ext_badges": ext_badges,
            "active_popup_ext_id": null,
            "credentials": [],
            "never_save": [],
            "current_site_creds": [],
            "vault_locked": self.vault.is_locked(),
            "vault_has_master": self.vault.has_master_password(),
            "ads_blocked_tab": 0,
            "closed_tabs": [],
            "closed_tabs_count": 0,
            "sleeping_tabs_count": 0,
            "is_fullscreen": false,
            "detected_browsers": [],
            "profiles": self.profiles.profiles,
            "active_profile_id": self.active_profile_id,
            "active_profile": self.profiles.get(&self.active_profile_id),
            "update": self.update_state,
            "favicon_cache": self.favicon_cache,
        });
        serde_json::to_string(&payload).unwrap_or_else(|_| "null".to_string())
    }

    fn build_state_json(&self) -> String {
        let active_url = self
            .active_tab()
            .map(|t| t.url.clone())
            .unwrap_or_default();
        let current_site_creds = self.vault.find_for_url(&active_url);
        let ads_blocked_tab = self.active_tab().map(|t| t.ads_blocked).unwrap_or(0);
        let dnr_blocked_tab = self
            .active_tab()
            .map(|t| t.dnr_blocked_count.max(t.ads_blocked))
            .unwrap_or(0);
        let sleeping_count = self.tabs.iter().filter(|t| t.is_sleeping).count();
        let ext_badges: HashMap<String, (String, String, String)> = self
            .ext_bridge
            .resolve_badges_for_tab(self.active_tab_id, dnr_blocked_tab);

        let detected_os_lang = detect_windows_language();
        let resolved_lang = self.config.resolved_ui_language();
        let payload = json!({
            "tabs": self.tabs.iter().map(|t| t.info()).collect::<Vec<_>>(),
            "active_tab_id": self.active_tab_id,
            "config": self.config,
            "detected_os_language": detected_os_lang,
            "resolved_ui_language": resolved_lang,
            "bookmarks": self.storage.bookmarks,
            "history": self.storage.history.iter().take(250).collect::<Vec<_>>(),
            "downloads": self.storage.downloads,
            "shortcuts": self.storage.shortcuts,
            "quick_notes": self.storage.quick_notes,
            "extensions": self.extensions.extensions.iter().map(|e| e.ui_info()).collect::<Vec<_>>(),
            "ext_badges": ext_badges,
            "active_popup_ext_id": self.popup_ext_id,
            "tab_search_open": self.tab_search_open,
            "credentials": self.vault.list_all(),
            "never_save": self.vault.never_save_list(),
            "current_site_creds": current_site_creds,
            "vault_locked": self.vault.is_locked(),
            "vault_has_master": self.vault.has_master_password(),
            "ads_blocked_tab": ads_blocked_tab,
            "closed_tabs": self.closed_tabs,
            "closed_tabs_count": self.closed_tabs.len(),
            "sleeping_tabs_count": sleeping_count,
            "is_fullscreen": self.is_fullscreen,
            "detected_browsers": self.detected_browsers,
            "profiles": self.profiles.profiles,
            "active_profile_id": self.active_profile_id,
            "active_profile": self.profiles.get(&self.active_profile_id),
            "update": self.update_state,
            "favicon_cache": self.favicon_cache,
        });

        serde_json::to_string(&payload).unwrap_or_else(|_| "null".to_string())
    }

    fn prefetch_favicons<I, S>(&self, urls: I, proxy: &EventLoopProxy<BrowserEvent>)
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let p = proxy.clone();
        favicons::enqueue_favicons(urls, &self.favicon_cache, move |host, rel| {
            let _ = p.send_event(BrowserEvent::FaviconCached(host, rel));
        });
    }

    fn push_state(&self, chrome_webview: &WebView) {
        // Sync live tabs snapshot into the loopback Chrome Extension API bridge (0.1ms lock-free reads!)
        let bridge_tabs: Vec<BridgeTab> = self
            .tabs
            .iter()
            .enumerate()
            .map(|(idx, t)| BridgeTab {
                id: t.id,
                index: idx,
                window_id: 1,
                active: t.id == self.active_tab_id,
                highlighted: t.id == self.active_tab_id,
                pinned: t.is_pinned,
                incognito: t.is_incognito,
                url: t.url.clone(),
                title: t.title.clone(),
                status: if t.is_loading {
                    "loading".to_string()
                } else {
                    "complete".to_string()
                },
                fav_icon_url: String::new(),
                cdp_target_id: t.cdp_target_id.clone(),
            })
            .collect();
        self.ext_bridge.update_tabs(bridge_tabs);

        let serialized = self.build_state_json();
        let js = format!("window.__ferrumState && window.__ferrumState({});", serialized);
        let _ = chrome_webview.evaluate_script(&js);
    }

    fn push_shield_count(&self, chrome_webview: &WebView) {
        let tab_ads = self.active_tab().map(|t| t.ads_blocked).unwrap_or(0);
        let total = self.config.total_ads_blocked;
        let _ = chrome_webview.evaluate_script(&format!(
            "window.__ferrumShieldCount && window.__ferrumShieldCount({}, {});",
            tab_ads, total
        ));
    }

    fn push_toast(&self, chrome_webview: &WebView, msg: &str) {
        if let Ok(m) = serde_json::to_string(msg) {
            let _ = chrome_webview
                .evaluate_script(&format!("window.__ferrumToast && window.__ferrumToast({});", m));
        }
    }

    fn push_ui_action(&self, chrome_webview: &WebView, action: &str) {
        if let Ok(a) = serde_json::to_string(action) {
            let _ = chrome_webview.evaluate_script(&format!(
                "window.__ferrumUiAction && window.__ferrumUiAction({});",
                a
            ));
        }
    }

    fn focus_omnibox_if_newtab(&self, chrome_webview: &WebView) {
        if self
            .active_tab()
            .map(|t| t.url == "ferrum://newtab")
            .unwrap_or(false)
        {
            let _ = chrome_webview.focus();
            self.push_ui_action(chrome_webview, "focus_omnibox");
        }
    }

    fn provide_credentials_to_tab(&self, tab_id: u64, url: &str) {
        let creds = self.vault.find_for_url(url);
        if creds.is_empty() {
            return;
        }
        if let Some(tab) = self.tabs.iter().find(|t| t.id == tab_id) {
            if let Some(ref wv) = tab.webview {
                if let Ok(json_creds) = serde_json::to_string(&creds) {
                    let js = format!(
                        "window.__ferrumProvideCredentials && window.__ferrumProvideCredentials({});",
                        json_creds
                    );
                    let _ = wv.evaluate_script(&js);
                }
            }
        }
    }

    fn save_session(&mut self) {
        let urls: Vec<String> = self
            .tabs
            .iter()
            .filter(|t| !t.is_incognito && !t.url.starts_with("ferrum://"))
            .map(|t| t.url.clone())
            .collect();
        self.storage.last_session_urls = urls;
        self.storage.save();
        self.config.save();
    }
}

/// Loads the official Ferrum swirl logo (32x32 RGBA) for the window small icon & preview.
fn build_window_icon() -> Option<Icon> {
    Icon::from_rgba(FERRUM_ICON_RGBA.to_vec(), 32, 32).ok()
}

/// Loads the high-DPI 48x48 RGBA Ferrum swirl logo explicitly for the Windows Taskbar (`ICON_BIG`)!
fn build_taskbar_icon() -> Option<Icon> {
    Icon::from_rgba(FERRUM_TASKBAR_RGBA.to_vec(), 48, 48).ok()
}

fn unique_download_path(dir: &std::path::Path, filename: &str) -> PathBuf {
    let candidate = dir.join(filename);
    if !candidate.exists() {
        return candidate;
    }
    let path = std::path::Path::new(filename);
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or(filename);
    let ext = path.extension().and_then(|s| s.to_str());
    for i in 1..1000 {
        let name = match ext {
            Some(e) => format!("{} ({}).{}", stem, i, e),
            None => format!("{} ({})", stem, i),
        };
        let next = dir.join(name);
        if !next.exists() {
            return next;
        }
    }
    candidate
}

fn build_embedded_chrome_html(theme: &str, boot_state_json: &str) -> String {
    let logo_data_uri = format!("data:image/png;base64,{}", B64.encode(FERRUM_LOGO_PNG));
    let theme_class = match theme {
        "light" => "theme-light",
        "midnight" => "theme-midnight",
        _ => "theme-dark",
    };
    let safe_boot = boot_state_json.replace("</", "<\\/");
    CHROME_HTML
        .replace("/*__FERRUM_THEME__*/", theme_class)
        .replace("/*__FERRUM_CSS__*/", CHROME_CSS)
        .replace("/*__FERRUM_BOOT_STATE__*/", &safe_boot)
        .replace("/*__FERRUM_JS__*/", CHROME_JS)
        .replace("/*__FERRUM_LOGO__*/", &logo_data_uri)
}

/// Stages static `chrome.html` (8 KB), `chrome.css`, `chrome.js`, and `logo.png` ONCE per binary
/// build into `%LOCALAPPDATA%\FerrumBrowser\ui_cache\` so Chromium serves them directly via
/// `https://ferrum.ui/` with full SSD V8 bytecode caching (skipping ~140ms JS re-parse on cold boot!).
fn ensure_ui_cache_dir(theme: &str) -> PathBuf {
    let dir = local_data_dir().join("ui_cache");
    let _ = std::fs::create_dir_all(&dir);
    let theme_class = match theme {
        "light" => "theme-light",
        "midnight" => "theme-midnight",
        "ocean" => "theme-ocean",
        _ => "theme-dark",
    };
    let mut hash: u64 = 0xcbf29ce484222325;
    for chunk in [
        CHROME_HTML.as_bytes(),
        CHROME_CSS.as_bytes(),
        CHROME_JS.as_bytes(),
        TAB_SEARCH_HTML.as_bytes(),
        FERRUM_LOGO_PNG,
        theme_class.as_bytes(),
    ] {
        for &b in chunk {
            hash ^= b as u64;
            hash = hash.wrapping_mul(0x100000001b3);
        }
    }
    let stamp = format!("{:016x}", hash);
    let ver_path = dir.join("ver.txt");
    let html_path = dir.join("chrome.html");
    let js_path = dir.join("chrome.js");
    let ts_path = dir.join("tab_search.html");
    if html_path.exists()
        && js_path.exists()
        && ts_path.exists()
        && std::fs::read_to_string(&ver_path).ok().as_deref() == Some(stamp.as_str())
    {
        return dir;
    }

    // Inline CSS directly into static chrome.html (0 render-blocking CSS round-trips!) while keeping
    // chrome.js external so Chromium's SSD V8 bytecode Code Cache stays 100% active on cold boot!
    let static_html = CHROME_HTML
        .replace("/*__FERRUM_THEME__*/", theme_class)
        .replace("/*__FERRUM_CSS__*/", CHROME_CSS)
        .replace("/*__FERRUM_LOGO__*/", "logo.png")
        .replace(
            "<script>window.__FERRUM_BOOT_STATE__ = /*__FERRUM_BOOT_STATE__*/;</script>",
            "",
        )
        .replace(
            "<script>/*__FERRUM_JS__*/</script>",
            "<script src=\"chrome.js\"></script>",
        );
    let _ = std::fs::write(&html_path, static_html);
    let _ = std::fs::write(&js_path, CHROME_JS);
    let _ = std::fs::write(&ts_path, TAB_SEARCH_HTML);
    let _ = std::fs::write(dir.join("logo.png"), FERRUM_LOGO_PNG);
    let _ = std::fs::write(&ver_path, stamp);
    dir
}

fn main() {
    let trace_on = std::env::var_os("FERRUM_TRACE_BOOT").is_some();
    let boot_t0 = Instant::now();
    let trace = move |lbl: &str| {
        if trace_on {
            let _ = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(std::env::temp_dir().join("ferrum_boot_trace.log"))
                .and_then(|mut f| {
                    use std::io::Write;
                    writeln!(f, "{:>6}ms  {}", boot_t0.elapsed().as_millis(), lbl)
                });
        }
    };
    if trace_on {
        let _ = std::fs::write(std::env::temp_dir().join("ferrum_boot_trace.log"), "");
    }
    let launch = LaunchArgs::parse();

    // Instant Startup Boost (~25ms open!): if a 0%-CPU/GPU standby Ferrum is waiting, wake it in <1ms & exit!
    if launch.background_prewarm {
        // Don't spawn a duplicate background prewarm if another Ferrum instance is already alive
        if window_hub::has_other_visible_window(0)
            || window_hub::try_wake_standby(&launch.profile_id, None, false, false)
        {
            std::process::exit(0);
        }
    } else if !launch.incognito
        && launch.pos_x.is_none()
        && launch.pos_y.is_none()
        && window_hub::try_wake_standby(
            &launch.profile_id,
            launch.url.clone(),
            launch.incognito,
            launch.welcome,
        )
    {
        std::process::exit(0);
    }

    // Parallel OS DNS + TCP socket pre-warm while WebView2 initializes (shaves ~100-250ms off first Google load!)
    std::thread::spawn(|| {
        use std::net::{TcpStream, ToSocketAddrs};
        if let Ok(mut addrs) = ("www.google.com", 443).to_socket_addrs() {
            if let Some(a) = addrs.next() {
                let _ = TcpStream::connect_timeout(&a, Duration::from_millis(600));
            }
        }
        let _ = ("www.youtube.com", 443).to_socket_addrs();
    });

    let event_loop = EventLoopBuilder::<BrowserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let mut wb = WindowBuilder::new()
        .with_title("Ferrum")
        .with_decorations(false)
        .with_visible(false)
        .with_background_color((255, 255, 255, 255))
        .with_inner_size(LogicalSize::new(1380.0, 860.0))
        .with_min_inner_size(LogicalSize::new(820.0, 560.0));

    if let Some(icon) = build_window_icon() {
        wb = wb.with_window_icon(Some(icon));
    }
    #[cfg(target_os = "windows")]
    if let Some(tb_icon) = build_taskbar_icon() {
        wb = wb.with_taskbar_icon(Some(tb_icon));
    }
    if let (Some(px), Some(py)) = (launch.pos_x, launch.pos_y) {
        wb = wb.with_position(LogicalPosition::new(px, py));
    }

    let window = wb
        .build(&event_loop)
        .expect("Impossible de créer la fenêtre Ferrum Browser");

    let mut state = BrowserState::new(launch.profile_id.clone(), proxy.clone());
    window.set_background_color(Some(theme_bg_rgba(&state.config.theme)));
    trace("BrowserState::new() done");
    if let Some(prof) = state.profiles.get(&state.active_profile_id) {
        if state.active_profile_id != "default" {
            window.set_title(&format!("Ferrum — {}", prof.name));
        }
    }

    // Pre-cloak & show HWND IMMEDIATELY BEFORE spawning WebView2 so BOTH the startup web tab AND
    // chrome_webview paint at full 60+ FPS GPU priority from millisecond 0 (eliminates ~60ms SW_HIDE stall!)
    if !launch.background_prewarm {
        prepare_window_hidden_render(&window);
    }

    // Pre-seed startup tab metadata (~0.01ms) and prepare slim Frame-1 boot state + SSD V8-cached UI dir!
    state.seed_startup_tabs(&launch);
    let boot_state_json = state.build_boot_state_json().replace("</", "<\\/");
    let ui_cache_dir = ensure_ui_cache_dir(&state.config.theme);

    // Sync Windows-login Startup Boost registry lazily in background so even 1st launch after reboot takes ~25ms!
    let want_startup_boost = state.config.fast_startup_boost;
    std::thread::spawn(move || {
        sync_windows_startup_boost_registry(want_startup_boost);
    });

    // NETWORK-FIRST COLD-BOOT TURBO:
    // If the active startup tab is an external website (e.g. https://www.google.com), create its WebView2
    // FIRST so HTTPS downloading begins ~100ms EARLIER — running 100% IN PARALLEL while chrome_webview builds!
    let mut active_web_pre_spawned = false;
    let active_id = state.active_tab_id;
    for i in 0..state.tabs.len() {
        let is_active = state.tabs[i].id == active_id;
        let is_internal = state.tabs[i].url.starts_with("ferrum://");
        if !is_internal && state.tabs[i].webview.is_none() {
            if is_active {
                let tid = state.tabs[i].id;
                let url = state.tabs[i].url.clone();
                let incog = state.tabs[i].is_incognito;
                let zoom = state.tabs[i].zoom;
                let wv = state.spawn_tab_webview(&window, &proxy, tid, &url, incog);
                if let Some(ref w) = wv {
                    let _ = w.zoom(zoom);
                }
                state.tabs[i].webview = wv;
                active_web_pre_spawned = true;
            } else {
                state.tabs[i].is_sleeping = true;
            }
        }
    }
    if active_web_pre_spawned {
        trace("network-first startup tab spawned (downloading Google in parallel!)");
    }

    // Build Chrome UI Shell WebView sharing the SAME single WebContext (eliminates duplicate processes & ~300 MB RAM!)
    let chrome_proxy = proxy.clone();
    let chrome_newwin = proxy.clone();
    let full_rect = BrowserState::full_window_rect(&window);
    let bg_rgba = match state.config.theme.as_str() {
        "light" => (255, 255, 255, 255),
        "midnight" => (10, 12, 18, 255),
        _ => (32, 33, 36, 255),
    };
    let boot_init_js = format!("window.__FERRUM_BOOT_STATE__ = {};", boot_state_json);
    let chrome_webview = WebViewBuilder::with_web_context(&mut state.web_context)
        .with_additional_browser_args(browser_args())
        .with_browser_extensions_enabled(true)
        .with_default_context_menus(false)
        .with_background_color(bg_rgba)
        .with_new_window_req_handler(move |req_url| {
            let _ = chrome_newwin.send_event(BrowserEvent::TabNewWindow(0, req_url));
            false
        })
        .with_bounds(full_rect)
        .with_initialization_script(&boot_init_js)
        .with_devtools(false)
        .with_ipc_handler(move |req| {
            let _ = chrome_proxy.send_event(BrowserEvent::ChromeIpc(req.body().to_string()));
        })
        .build_as_child(&window)
        .expect("Impossible de créer le shell UI WebView2");

    // Serve Chrome UI via Chromium C++ native virtual host (`https://ferrum.ui/chrome.html`)
    // so V8 bytecode caches chrome.js on SSD (~10ms cold JS startup instead of ~140ms re-parse!)
    #[cfg(target_os = "windows")]
    let mapped_vhost = native_ext::map_ui_virtual_host(&chrome_webview, "ferrum.ui", &ui_cache_dir);
    #[cfg(not(target_os = "windows"))]
    let mapped_vhost = false;
    if mapped_vhost {
        let _ = chrome_webview.load_url("https://ferrum.ui/chrome.html");
    } else {
        let fallback_html = build_embedded_chrome_html(&state.config.theme, &boot_state_json);
        let _ = chrome_webview.load_html(&fallback_html);
    }
    trace("chrome_webview built (V8-cached virtual host)");

    state.sync_webview_bounds_and_visibility(&window, &chrome_webview);

    // Start WindowHub AFTER both WebViews are already loading in parallel (saves ~5-10ms on cold WebView launch!)
    #[cfg(target_os = "windows")]
    {
        use tao::platform::windows::WindowExtWindows;
        let hub_proxy = proxy.clone();
        state.window_hub = window_hub::WindowHub::start(
            window.hwnd(),
            state.active_profile_id.clone(),
            move |msg| {
                let _ = hub_proxy.send_event(BrowserEvent::HubMessage(msg));
            },
        );
    }

    if launch.background_prewarm {
        // Silent Windows-login Startup Boost: stay hidden in 0%-CPU/GPU standby ready for ~25ms wake!
        state.in_standby = true;
        state.startup_window_revealed = true;
        if let Some(ref hub) = state.window_hub {
            hub.set_standby(true);
        }
        let _ = chrome_webview.set_memory_usage_level(MemoryUsageLevel::Low);
        for tab in &state.tabs {
            if let Some(ref wv) = tab.webview {
                let _ = wv.set_memory_usage_level(MemoryUsageLevel::Low);
            }
        }
        set_process_eco_mode(true);
        let p_trim = proxy.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(2500));
            let _ = p_trim.send_event(BrowserEvent::StandbyTrimRam);
        });
    } else {
        trace("window pre-cloaked (parallel UI + Google GPU render from ms 0, zero visible loading!)");
        let p_reveal_failsafe = proxy.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(1400));
            let _ = p_reveal_failsafe.send_event(BrowserEvent::StartupRevealFailsafe);
        });
    }
    let _ = proxy.send_event(BrowserEvent::InitStartupTabs);
    // Warm local SSD favicon cache in background (3 capped workers, bookmarks-bar first!)
    {
        let mut init_urls: Vec<String> = state
            .storage
            .bookmarks
            .iter()
            .filter(|b| b.on_bar)
            .map(|b| b.url.clone())
            .collect();
        for s in &state.storage.shortcuts {
            init_urls.push(s.url.clone());
        }
        for b in state.storage.bookmarks.iter().filter(|b| !b.on_bar) {
            init_urls.push(b.url.clone());
        }
        for t in &state.tabs {
            init_urls.push(t.url.clone());
        }
        state.prefetch_favicons(init_urls, &proxy);
    }
    let p_failsafe = proxy.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(4500));
        let _ = p_failsafe.send_event(BrowserEvent::PostStartupOptimize);
        // Periodic background GitHub update check every 30 minutes (0% CPU while sleeping!)
        loop {
            std::thread::sleep(Duration::from_secs(1800));
            if p_failsafe.send_event(BrowserEvent::PeriodicUpdateCheck).is_err() {
                break;
            }
        }
    });
    let _startup_launch = launch;

    event_loop.run(move |event, elwt, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent {
                window_id,
                event: WindowEvent::CloseRequested,
                ..
            } => {
                if window_id == window.id() {
                    state.request_close_browser(&window, &chrome_webview, &proxy, control_flow, true);
                } else if state
                    .tab_search_window
                    .as_ref()
                    .is_some_and(|w| w.id() == window_id)
                {
                    state.close_tab_search();
                    state.push_state(&chrome_webview);
                }
            }
            Event::WindowEvent {
                window_id,
                event: WindowEvent::Resized(_),
                ..
            } => {
                if window_id == window.id() {
                    let is_min = window.is_minimized();
                    let restored_from_min = state.was_minimized && !is_min;
                    state.was_minimized = is_min;
                    if state.tab_search_open
                        && state
                            .tab_search_opened_at
                            .is_some_and(|t| t.elapsed() > Duration::from_millis(220))
                    {
                        state.close_tab_search();
                        state.push_state(&chrome_webview);
                    }
                    if restored_from_min && !state.in_standby {
                        kick_chrome_gpu_repaint(&chrome_webview);
                        state.sync_webview_bounds_and_visibility(&window, &chrome_webview);
                    } else {
                        state.resize_webviews_fast(&window, &chrome_webview);
                    }
                }
            }
            Event::WindowEvent {
                window_id,
                event: WindowEvent::Moved(_),
                ..
            } => {
                if window_id == window.id()
                    && state.tab_search_open
                    && state
                        .tab_search_opened_at
                        .is_some_and(|t| t.elapsed() > Duration::from_millis(220))
                {
                    state.close_tab_search();
                    state.push_state(&chrome_webview);
                }
            }
            Event::WindowEvent {
                window_id,
                event: WindowEvent::Focused(focused),
                ..
            } => {
                if state
                    .tab_search_window
                    .as_ref()
                    .is_some_and(|w| w.id() == window_id)
                {
                    if !focused
                        && state.tab_search_open
                        && state
                            .tab_search_opened_at
                            .is_some_and(|t| t.elapsed() > Duration::from_millis(120))
                    {
                        state.tab_search_last_blur_close = Some(Instant::now());
                        state.close_tab_search();
                        state.push_state(&chrome_webview);
                    }
                } else if window_id == window.id() {
                    state.window_focused = focused;
                    if focused && !state.in_standby {
                        // ALWAYS guarantee foreground UI shell & active tab stay in Normal GPU memory
                        set_process_eco_mode(false);
                        let _ = chrome_webview.set_memory_usage_level(MemoryUsageLevel::Normal);
                        if let Some(tab) = state.active_tab() {
                            if let Some(ref wv) = tab.webview {
                                let _ = wv.set_memory_usage_level(MemoryUsageLevel::Normal);
                            }
                        }
                    } else if !focused
                        && state.config.gaming_eco_mode
                        && state.startup_window_revealed
                        && !state.in_standby
                        && !state.tab_search_open
                    {
                        // Gaming Eco Mode: lower OS priority & trim hidden tabs (NEVER drop a STILL-VISIBLE
                        // chrome_webview or active tab to Low, which causes WebView2 to evict GPU tiles to blank white!)
                        let minimized = window.is_minimized();
                        if minimized {
                            let _ = chrome_webview.set_memory_usage_level(MemoryUsageLevel::Low);
                        }
                        for tab in &state.tabs {
                            if minimized || tab.id != state.active_tab_id {
                                if let Some(ref wv) = tab.webview {
                                    let _ = wv.set_memory_usage_level(MemoryUsageLevel::Low);
                                }
                            }
                        }
                        if let Some(ref pwv) = state.popup_webview {
                            let _ = pwv.set_memory_usage_level(MemoryUsageLevel::Low);
                        }
                        set_process_eco_mode(true);
                    }
                }
            }
            Event::UserEvent(browser_event) => match browser_event {
                BrowserEvent::ChromeIpc(raw) => {
                    if raw.contains("\"ready\"") {
                        trace("UI IPC ready received!");
                    } else if raw.contains("\"ui_painted\"") {
                        trace("UI IPC ui_painted received!");
                    }
                    let Ok(msg) = serde_json::from_str::<Value>(&raw) else {
                        return;
                    };
                    let cmd = msg.get("cmd").and_then(|v| v.as_str()).unwrap_or("");
                    handle_chrome_ipc(
                        cmd,
                        &msg,
                        &mut state,
                        &window,
                        elwt,
                        &chrome_webview,
                        &proxy,
                        control_flow,
                    );
                    if cmd == "ui_painted" && state.startup_window_revealed {
                        trace("window revealed 100% CRISP & COMPLETE (via ui_painted)!");
                    }
                    if cmd == "ui_painted" {
                        let p_hyd = proxy.clone();
                        std::thread::spawn(move || {
                            std::thread::sleep(Duration::from_millis(180));
                            let _ = p_hyd.send_event(BrowserEvent::HydrateFullState);
                        });
                    }
                }

                BrowserEvent::TabIpc(raw) => {
                    let was_revealed = state.startup_window_revealed;
                    let Ok(msg) = serde_json::from_str::<TabIpcMessage>(&raw) else {
                        return;
                    };
                    handle_tab_ipc(msg, &mut state, &window, &chrome_webview, &proxy);
                    if !was_revealed && state.startup_window_revealed {
                        trace("window revealed 100% CRISP & COMPLETE (via page_painted)!");
                    }
                }

                BrowserEvent::TabSearchIpc(raw) => {
                    let Ok(msg) = serde_json::from_str::<Value>(&raw) else {
                        return;
                    };
                    let cmd = msg.get("cmd").and_then(|v| v.as_str()).unwrap_or("");
                    match cmd {
                        "ready" => {
                            if state.tab_search_open {
                                state.sync_tab_search_data(true);
                            }
                        }
                        "resize" => {
                            if let Some(h) = msg.get("h").and_then(|v| v.as_f64()) {
                                if (state.tab_search_height - h).abs() >= 2.0 {
                                    state.tab_search_height = h;
                                    if state.tab_search_open {
                                        state.position_tab_search_window(&window);
                                    }
                                }
                            }
                        }
                        "close" => {
                            state.close_tab_search();
                            window.set_focus();
                            state.push_state(&chrome_webview);
                        }
                        "switch_tab" => {
                            if let Some(id) = msg.get("id").and_then(|v| v.as_u64()) {
                                state.close_tab_search();
                                state.switch_to_tab(&window, &proxy, id);
                                state.sync_webview_bounds_and_visibility(&window, &chrome_webview);
                                window.set_focus();
                                state.push_state(&chrome_webview);
                            }
                        }
                        "close_tab" => {
                            if let Some(id) = msg.get("id").and_then(|v| v.as_u64()) {
                                if state.tabs.len() <= 1 && state.has_active_downloads() {
                                    state.close_tab_search();
                                    state.request_close_browser(
                                        &window,
                                        &chrome_webview,
                                        &proxy,
                                        control_flow,
                                        true,
                                    );
                                    return;
                                }
                                if state.close_tab(&window, &proxy, id) {
                                    state.close_tab_search();
                                    state.enter_standby_or_exit(
                                        &window,
                                        &chrome_webview,
                                        &proxy,
                                        control_flow,
                                    );
                                    return;
                                }
                                state.sync_webview_bounds_and_visibility(&window, &chrome_webview);
                                state.push_state(&chrome_webview);
                                state.sync_tab_search_data(false);
                            }
                        }
                        "reopen_closed" => {
                            if let Some(url) = msg.get("url").and_then(|v| v.as_str()) {
                                state.close_tab_search();
                                if let Some(pos) = state.closed_tabs.iter().position(|c| c.url == url)
                                {
                                    state.closed_tabs.remove(pos);
                                }
                                state.create_tab(&window, &proxy, Some(url.to_string()), false);
                                state.sync_webview_bounds_and_visibility(&window, &chrome_webview);
                                window.set_focus();
                                state.push_state(&chrome_webview);
                            }
                        }
                        _ => {}
                    }
                }

                BrowserEvent::TabTitleChanged(tab_id, title) => {
                    let mut changed = false;
                    if let Some(tab) = state.tabs.iter_mut().find(|t| t.id == tab_id) {
                        if !tab.url.starts_with("ferrum://") && !title.trim().is_empty() && tab.title != title {
                            tab.title = title;
                            changed = true;
                        }
                    }
                    if changed {
                        state.push_tabs_fast(&chrome_webview);
                    }
                }

                BrowserEvent::TabPageLoad(tab_id, ev, loaded_url) => {
                    let is_incog = state
                        .tabs
                        .iter()
                        .find(|t| t.id == tab_id)
                        .map(|t| t.is_incognito)
                        .unwrap_or(false);

                    if let Some(tab) = state.tabs.iter_mut().find(|t| t.id == tab_id) {
                        if !tab.url.starts_with("ferrum://") {
                            match ev {
                                PageLoadEvent::Started => {
                                    if state.startup_window_revealed {
                                        tab.is_loading = true;
                                    }
                                    if !loaded_url.is_empty() {
                                        tab.url = loaded_url.clone();
                                    }
                                }
                                PageLoadEvent::Finished => {
                                    tab.is_loading = false;
                                    if !loaded_url.is_empty() {
                                        tab.url = loaded_url.clone();
                                    }
                                    if !is_incog {
                                        state.storage.record_visit_async(&tab.url, &tab.title);
                                    }
                                }
                            }
                        }
                    }
                    if matches!(ev, PageLoadEvent::Started) {
                        state.push_tabs_fast(&chrome_webview);
                    } else {
                        if !loaded_url.is_empty() {
                            state.provide_credentials_to_tab(tab_id, &loaded_url);
                        }
                        state.push_state(&chrome_webview);
                        if tab_id == state.active_tab_id && !state.startup_window_revealed {
                            trace("startup tab PageLoadEvent::Finished");
                            let p_done = proxy.clone();
                            std::thread::spawn(move || {
                                std::thread::sleep(Duration::from_millis(40));
                                let _ = p_done.send_event(BrowserEvent::StartupWebRevealFailsafe);
                            });
                        }
                    }
                }

                BrowserEvent::TabFullscreenChanged(tab_id, is_fs) => {
                    if is_fs {
                        if tab_id == state.active_tab_id {
                            state.set_fullscreen(&window, true, Some(tab_id));
                            state.sync_webview_bounds_and_visibility(&window, &chrome_webview);
                            state.push_state(&chrome_webview);
                        }
                    } else if state.page_fullscreen_tab_id == Some(tab_id) {
                        state.set_fullscreen(&window, false, None);
                        state.sync_webview_bounds_and_visibility(&window, &chrome_webview);
                        state.push_state(&chrome_webview);
                    }
                }

                BrowserEvent::TabNewWindow(src_tab_id, url) => {
                    let incog = state
                        .tabs
                        .iter()
                        .find(|t| t.id == src_tab_id)
                        .map(|t| t.is_incognito)
                        .unwrap_or(false);
                    state.create_tab(&window, &proxy, Some(url), incog);
                    state.sync_webview_bounds_and_visibility(&window, &chrome_webview);
                    state.push_state(&chrome_webview);
                }

                BrowserEvent::TabAdBlocked(tab_id) => {
                    let mut dnr_total = 0u64;
                    if let Some(tab) = state.tabs.iter_mut().find(|t| t.id == tab_id) {
                        tab.ads_blocked += 1;
                        tab.dnr_blocked_count += 1;
                        dnr_total = tab.dnr_blocked_count;
                    }
                    state.config.total_ads_blocked += 1;
                    if state.config.total_ads_blocked % 25 == 0 {
                        state.config.save();
                    }
                    if tab_id == state.active_tab_id {
                        state.push_shield_count(&chrome_webview);
                        let resolved = state
                            .ext_bridge
                            .resolve_badges_for_tab(state.active_tab_id, dnr_total);
                        if let Ok(bj) = serde_json::to_string(&resolved) {
                            let _ = chrome_webview.evaluate_script(&format!(
                                "window.__ferrumSyncBadges && window.__ferrumSyncBadges({});",
                                bj
                            ));
                        }
                    }
                }

                BrowserEvent::NativeDownload(dl_ev) => match dl_ev {
                    native_ext::NativeDownloadEvent::Started {
                        id,
                        url,
                        path,
                        total_bytes,
                    } => {
                        let filename = path
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("fichier")
                            .to_string();
                        state.storage.add_download_with_id(
                            id.clone(),
                            filename.clone(),
                            url,
                            path.to_string_lossy().to_string(),
                            total_bytes,
                        );
                        state.push_state(&chrome_webview);
                        if let Ok(id_json) = serde_json::to_string(&id) {
                            let _ = chrome_webview.evaluate_script(&format!(
                                "window.__ferrumDownloadStarted && window.__ferrumDownloadStarted({});",
                                id_json
                            ));
                        }
                        state.push_toast(&chrome_webview, &format!("Téléchargement : {}", filename));
                    }
                    native_ext::NativeDownloadEvent::Progress {
                        id,
                        bytes_received,
                        total_bytes,
                        speed_bps,
                    } => {
                        if state.storage.update_download_progress(
                            &id,
                            bytes_received,
                            total_bytes,
                            speed_bps,
                        ) {
                            if let Ok(dl_json) = serde_json::to_string(&state.storage.downloads) {
                                let _ = chrome_webview.evaluate_script(&format!(
                                    "window.__ferrumDownloadsTick && window.__ferrumDownloadsTick({});",
                                    dl_json
                                ));
                            }
                        }
                    }
                    native_ext::NativeDownloadEvent::StateChanged {
                        id,
                        status,
                        bytes_received,
                        total_bytes,
                        can_resume,
                        final_path,
                    } => {
                        let path_str = final_path.map(|p| p.to_string_lossy().to_string());
                        if let Some((fname, prev_status)) = state.storage.update_download_state(
                            &id,
                            &status,
                            bytes_received,
                            total_bytes,
                            can_resume,
                            path_str,
                        ) {
                            state.push_state(&chrome_webview);
                            if status == "completed" && prev_status != "completed" {
                                if let Ok(id_json) = serde_json::to_string(&id) {
                                    let _ = chrome_webview.evaluate_script(&format!(
                                        "window.__ferrumDownloadCompleted && window.__ferrumDownloadCompleted({}, true);",
                                        id_json
                                    ));
                                }
                                state.push_toast(
                                    &chrome_webview,
                                    &format!("Téléchargement terminé : {}", fname),
                                );
                            } else if status == "failed" && prev_status != "failed" {
                                if let Ok(id_json) = serde_json::to_string(&id) {
                                    let _ = chrome_webview.evaluate_script(&format!(
                                        "window.__ferrumDownloadCompleted && window.__ferrumDownloadCompleted({}, false);",
                                        id_json
                                    ));
                                }
                                state.push_toast(
                                    &chrome_webview,
                                    &format!("Téléchargement interrompu : {}", fname),
                                );
                            }
                        }
                    }
                },

                BrowserEvent::SuggestionsReady(list) => {
                    if let Ok(json_list) = serde_json::to_string(&list) {
                        let js = format!(
                            "window.__ferrumSuggestions && window.__ferrumSuggestions({});",
                            json_list
                        );
                        let _ = chrome_webview.evaluate_script(&js);
                    }
                }

                BrowserEvent::TranslationChunk(tab_id, req_id, pairs) => {
                    if let Some(tab) = state.tabs.iter().find(|t| t.id == tab_id) {
                        if let Some(ref wv) = tab.webview {
                            if let Ok(json_pairs) = serde_json::to_string(&pairs) {
                                let js = format!(
                                    "window.__ferrumApplyTranslationChunk && window.__ferrumApplyTranslationChunk({}, {});",
                                    req_id, json_pairs
                                );
                                let _ = wv.evaluate_script(&js);
                            }
                        }
                    }
                }

                BrowserEvent::TranslationDone(tab_id, req_id) => {
                    if let Some(tab) = state.tabs.iter().find(|t| t.id == tab_id) {
                        if let Some(ref wv) = tab.webview {
                            let js = format!(
                                "window.__ferrumTranslationDone && window.__ferrumTranslationDone({});",
                                req_id
                            );
                            let _ = wv.evaluate_script(&js);
                        }
                    }
                }

                BrowserEvent::NativeExtensionsSynced(list) => {
                    for info in &list {
                        if info.is_enabled {
                            state.active_native_runtime_ids.insert(info.runtime_id.clone());
                        } else {
                            state.active_native_runtime_ids.remove(&info.runtime_id);
                        }
                    }
                    state.extensions.bind_native_runtime_ids(&list);

                    // Force-reload any extension whose unpacked source was healed/migrated on startup
                    // using a brand-new unlocked generation folder (NEVER deleting locked live dirs!).
                    let rebuilt_ids: Vec<String> =
                        std::mem::take(&mut state.extensions.freshly_rebuilt_ids);
                    for eid in &rebuilt_ids {
                        if let Some(ext) = state.extensions.extensions.iter().find(|e| &e.id == eid && e.enabled) {
                            let rt_id = ext.runtime_id.clone();
                            if let Some(dir) = state
                                .extensions
                                .prepare_runtime_folder_with_bridge(eid, &state.ext_bridge, true)
                            {
                                let p_ready = proxy.clone();
                                let eid_c = eid.clone();
                                native_ext::reload_native_extension(
                                    &chrome_webview,
                                    &rt_id,
                                    &dir,
                                    move |res| {
                                        let _ = p_ready.send_event(
                                            BrowserEvent::NativeExtensionReady(eid_c, res),
                                        );
                                    },
                                );
                            }
                        }
                    }

                    // Auto-heal ANY enabled custom extension that is missing or disabled in Chromium WebView2
                    // so clicking its toolbar icon NEVER fails or shows ERR_BLOCKED_BY_CLIENT!
                    let need_heal: Vec<(String, String)> = state
                        .extensions
                        .extensions
                        .iter()
                        .filter(|e| {
                            !e.builtin
                                && e.enabled
                                && !e.source_dir.is_empty()
                                && !rebuilt_ids.iter().any(|r| r == &e.id)
                                && (e.runtime_id.is_empty()
                                    || !state.active_native_runtime_ids.contains(&e.runtime_id))
                        })
                        .map(|e| (e.id.clone(), e.runtime_id.clone()))
                        .collect();
                    for (eid, rt_id) in need_heal {
                        if let Some(dir) = state
                            .extensions
                            .prepare_runtime_folder_with_bridge(&eid, &state.ext_bridge, false)
                        {
                            let p_ready = proxy.clone();
                            let eid_c = eid.clone();
                            native_ext::ensure_native_extension_enabled(
                                &chrome_webview,
                                &rt_id,
                                &dir,
                                move |res| {
                                    let _ = p_ready
                                        .send_event(BrowserEvent::NativeExtensionReady(eid_c, res));
                                },
                            );
                        }
                    }
                    // Also keep WebView2 disabled for extensions the user explicitly disabled in Ferrum
                    let need_disable: Vec<String> = state
                        .extensions
                        .extensions
                        .iter()
                        .filter(|e| {
                            !e.builtin
                                && !e.enabled
                                && !e.runtime_id.is_empty()
                                && state.active_native_runtime_ids.contains(&e.runtime_id)
                        })
                        .map(|e| e.runtime_id.clone())
                        .collect();
                    for rt_id in need_disable {
                        state.active_native_runtime_ids.remove(&rt_id);
                        native_ext::set_native_extension_enabled(&chrome_webview, &rt_id, false);
                    }
                    state.push_state(&chrome_webview);
                }

                BrowserEvent::NativeExtensionReady(ext_id, res) => {
                    match res {
                        Ok(info) => {
                            if info.is_enabled {
                                state.active_native_runtime_ids.insert(info.runtime_id.clone());
                            }
                            state.extensions.set_runtime_id(
                                &ext_id,
                                info.runtime_id.clone(),
                                info.is_enabled,
                            );
                            if let Some(pending) = state.pending_popup_open.take() {
                                if pending.ext_id == ext_id {
                                    state.open_extension_popup_in_panel(
                                        &window,
                                        &proxy,
                                        &pending.ext_id,
                                        pending.rect,
                                        pending.anchor,
                                        pending.floating,
                                    );
                                    state.sync_webview_bounds_and_visibility(
                                        &window,
                                        &chrome_webview,
                                    );
                                } else {
                                    state.pending_popup_open = Some(pending);
                                }
                            }
                            state.push_state(&chrome_webview);
                        }
                        Err(err) => {
                            // If first load failed (e.g. stale folder lock), auto-retry ONCE with a brand-new unlocked folder!
                            if state.popup_heal_attempted.insert(ext_id.clone()) {
                                let rt_id = state
                                    .extensions
                                    .extensions
                                    .iter()
                                    .find(|e| e.id == ext_id)
                                    .map(|e| e.runtime_id.clone())
                                    .unwrap_or_default();
                                if let Some(dir) = state
                                    .extensions
                                    .prepare_runtime_folder_with_bridge(&ext_id, &state.ext_bridge, true)
                                {
                                    let p_ready = proxy.clone();
                                    let eid_c = ext_id.clone();
                                    native_ext::reload_native_extension(
                                        &chrome_webview,
                                        &rt_id,
                                        &dir,
                                        move |r| {
                                            let _ = p_ready.send_event(
                                                BrowserEvent::NativeExtensionReady(eid_c, r),
                                            );
                                        },
                                    );
                                    return;
                                }
                            }
                            if state
                                .pending_popup_open
                                .as_ref()
                                .map(|p| p.ext_id == ext_id)
                                .unwrap_or(false)
                            {
                                state.pending_popup_open = None;
                                state.push_toast(
                                    &chrome_webview,
                                    &format!("Extension indisponible : {}", err),
                                );
                            }
                        }
                    }
                }

                BrowserEvent::NativeExtensionLoaded(ext_id, src_tab_id, cws_id, add_res) => {
                    match add_res {
                        Ok(info) => {
                            if info.is_enabled {
                                state.active_native_runtime_ids.insert(info.runtime_id.clone());
                            }
                            let ext_name = state
                                .extensions
                                .extensions
                                .iter()
                                .find(|e| e.id == ext_id)
                                .map(|e| e.name.clone())
                                .unwrap_or_else(|| info.name.clone());
                            state.extensions.set_runtime_id(
                                &ext_id,
                                info.runtime_id.clone(),
                                info.is_enabled,
                            );
                            state.push_state(&chrome_webview);
                            state.push_toast(
                                &chrome_webview,
                                &format!("Extension « {} » installée et active !", ext_name),
                            );
                            if let Some(tid) = src_tab_id {
                                if let Some(tab) = state.tabs.iter().find(|t| t.id == tid) {
                                    if let Some(ref wv) = tab.webview {
                                        if let (Ok(cid_j), Ok(msg_j)) = (
                                            serde_json::to_string(&cws_id),
                                            serde_json::to_string(&format!(
                                                "« {} » est activée et épinglée en haut !",
                                                ext_name
                                            )),
                                        ) {
                                            let _ = wv.evaluate_script(&format!(
                                                "window.__ferrumCwsStatus && window.__ferrumCwsStatus({}, 'done', {});",
                                                cid_j, msg_j
                                            ));
                                        }
                                    }
                                }
                            }
                        }
                        Err(err) => {
                            state.push_state(&chrome_webview);
                            state.push_toast(
                                &chrome_webview,
                                &format!("Extension téléchargée mais erreur Chromium : {}", err),
                            );
                            if let Some(tid) = src_tab_id {
                                if let Some(tab) = state.tabs.iter().find(|t| t.id == tid) {
                                    if let Some(ref wv) = tab.webview {
                                        if let (Ok(cid_j), Ok(err_j)) = (
                                            serde_json::to_string(&cws_id),
                                            serde_json::to_string(&err),
                                        ) {
                                            let _ = wv.evaluate_script(&format!(
                                                "window.__ferrumCwsStatus && window.__ferrumCwsStatus({}, 'error', {});",
                                                cid_j, err_j
                                            ));
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                BrowserEvent::ExtensionDownloadFinished(src_tab_id, cws_id, res) => match res {
                    Ok((resolved_cws_id, folder)) => {
                        match state.extensions.install_from_folder(&folder) {
                            Ok(ext) => {
                                state.extensions_dirty = true;
                                let active_folder = state
                                    .extensions
                                    .force_sync_active_folder_with_bridge(&ext.id, &state.ext_bridge)
                                    .unwrap_or_else(|| state.extensions.active_folder_for(&ext.id));
                                state.push_state(&chrome_webview);

                                let p_sync = proxy.clone();
                                let ext_id_owned = ext.id.clone();
                                let cid_owned = if resolved_cws_id.is_empty() {
                                    cws_id
                                } else {
                                    resolved_cws_id
                                };
                                native_ext::add_native_extension(
                                    &chrome_webview,
                                    &active_folder,
                                    move |add_res| {
                                        let _ = p_sync.send_event(
                                            BrowserEvent::NativeExtensionLoaded(
                                                ext_id_owned,
                                                src_tab_id,
                                                cid_owned,
                                                add_res,
                                            ),
                                        );
                                    },
                                );
                            }
                            Err(e) => {
                                state.push_toast(&chrome_webview, &e);
                                if let Some(tid) = src_tab_id {
                                    if let Some(tab) = state.tabs.iter().find(|t| t.id == tid) {
                                        if let Some(ref wv) = tab.webview {
                                            if let (Ok(cid_j), Ok(err_j)) = (
                                                serde_json::to_string(&cws_id),
                                                serde_json::to_string(&e),
                                            ) {
                                                let _ = wv.evaluate_script(&format!(
                                                    "window.__ferrumCwsStatus && window.__ferrumCwsStatus({}, 'error', {});",
                                                    cid_j, err_j
                                                ));
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    Err(e) => {
                        state.push_toast(&chrome_webview, &e);
                        if let Some(tid) = src_tab_id {
                            if let Some(tab) = state.tabs.iter().find(|t| t.id == tid) {
                                if let Some(ref wv) = tab.webview {
                                    if let (Ok(cid_j), Ok(err_j)) = (
                                        serde_json::to_string(&cws_id),
                                        serde_json::to_string(&e),
                                    ) {
                                        let _ = wv.evaluate_script(&format!(
                                            "window.__ferrumCwsStatus && window.__ferrumCwsStatus({}, 'error', {});",
                                            cid_j, err_j
                                        ));
                                    }
                                }
                            }
                        }
                    }
                },

                BrowserEvent::HubMessage(hub_msg) => match hub_msg {
                    window_hub::HubIncoming::DragHover {
                        active,
                        drop_local_x,
                        title,
                    } => {
                        let scale = window.scale_factor().max(1.0);
                        let logical_x = (drop_local_x as f64) / scale;
                        let title_json = serde_json::to_string(&title).unwrap_or_else(|_| "\"\"".to_string());
                        let _ = chrome_webview.evaluate_script(&format!(
                            "window.__ferrumSetDropHighlight && window.__ferrumSetDropHighlight({}, {:.1}, {});",
                            if active { "true" } else { "false" },
                            logical_x,
                            title_json
                        ));
                    }
                    window_hub::HubIncoming::MergeTabs { tabs, drop_local_x } => {
                        let _ = chrome_webview.evaluate_script(
                            "window.__ferrumSetDropHighlight && window.__ferrumSetDropHighlight(false, 0, '');",
                        );
                        let scale = window.scale_factor().max(1.0);
                        let logical_x = (drop_local_x as f64) / scale;
                        let inner_w = window.inner_size().to_logical::<f64>(scale).width;
                        let n = state.tabs.len().max(1);
                        let avail_w = (inner_w - 286.0).max(180.0);
                        let tab_w = (avail_w / (n as f64)).clamp(32.0, 240.0);
                        let rel_x = (logical_x - 80.0).max(0.0);
                        let mut insert_idx = ((rel_x / tab_w) + 0.5).floor() as usize;
                        insert_idx = insert_idx.min(state.tabs.len());

                        let mut last_new_id = None;
                        for t in tabs {
                            let new_id = state.create_tab(
                                &window,
                                &proxy,
                                Some(t.url),
                                t.incognito,
                            );
                            if !t.title.trim().is_empty() {
                                if let Some(tab) = state.tabs.iter_mut().find(|x| x.id == new_id) {
                                    tab.title = t.title;
                                }
                            }
                            if let Some(cur_pos) = state.tabs.iter().position(|x| x.id == new_id) {
                                if insert_idx < cur_pos {
                                    let tab = state.tabs.remove(cur_pos);
                                    state.tabs.insert(insert_idx, tab);
                                    insert_idx += 1;
                                }
                            }
                            last_new_id = Some(new_id);
                        }
                        if let Some(id) = last_new_id {
                            state.active_tab_id = id;
                        }
                        state.sync_webview_bounds_and_visibility(&window, &chrome_webview);
                        state.push_state(&chrome_webview);
                        #[cfg(target_os = "windows")]
                        {
                            use tao::platform::windows::WindowExtWindows;
                            window_hub::bring_hwnd_to_foreground(window.hwnd());
                        }
                        window.set_focus();
                    }
                    window_hub::HubIncoming::WakeStandby {
                        url,
                        incognito: _,
                        welcome,
                    } => {
                        state.in_standby = false;
                        if let Some(ref hub) = state.window_hub {
                            hub.set_standby(false);
                        }
                        set_process_eco_mode(false);
                        let _ = chrome_webview.set_memory_usage_level(MemoryUsageLevel::Normal);
                        // Re-check GitHub Releases on wake from standby if last check was > 5 min ago
                        if state.config.auto_check_updates
                            && state
                                .last_update_check
                                .map(|t| t.elapsed() >= Duration::from_secs(300))
                                .unwrap_or(true)
                        {
                            state.spawn_update_check(&proxy, false);
                        }

                        if welcome {
                            state.navigate_active_tab(&window, &proxy, "ferrum://welcome");
                        } else if let Some(cli_url) = url {
                            let resolved = resolve_omnibox_input(
                                &cli_url,
                                &state.config.google_language,
                                state.config.google_safe_search,
                            );
                            state.navigate_active_tab(&window, &proxy, &resolved);
                        } else if state.config.startup_mode == "restore"
                            && !state.storage.last_session_urls.is_empty()
                        {
                            state.tabs.clear();
                            let urls = state.storage.last_session_urls.clone();
                            for u in urls {
                                state.create_tab(&window, &proxy, Some(u), false);
                            }
                        } else if state.tabs.is_empty() {
                            let fallback = match state.config.startup_mode.as_str() {
                                "custom" if !state.config.startup_url.trim().is_empty() => {
                                    state.config.startup_url.clone()
                                }
                                _ => "ferrum://newtab".to_string(),
                            };
                            state.create_tab(&window, &proxy, Some(fallback), false);
                        }

                        if let Some(tab) = state.active_tab() {
                            if let Some(ref wv) = tab.webview {
                                let _ = wv.set_memory_usage_level(MemoryUsageLevel::Normal);
                            }
                        }
                        state.sync_webview_bounds_and_visibility(&window, &chrome_webview);
                        state.push_state(&chrome_webview);
                        kick_chrome_gpu_repaint(&chrome_webview);
                        reveal_window_smooth(&window);
                        #[cfg(target_os = "windows")]
                        {
                            use tao::platform::windows::WindowExtWindows;
                            window_hub::bring_hwnd_to_foreground(window.hwnd());
                        }
                        state.focus_omnibox_if_newtab(&chrome_webview);
                    }
                },

                BrowserEvent::TabDragFinished {
                    tab_id,
                    merged_into_other,
                    self_redock_local_x,
                    detach_pos,
                } => {
                    state.tab_drag_active = false;
                    let _ = chrome_webview.evaluate_script(
                        "window.__ferrumEndTabDrag && window.__ferrumEndTabDrag();",
                    );
                    if merged_into_other {
                        if state.close_tab(&window, &proxy, tab_id) {
                            window.set_visible(false);
                            if let Some(ref hub) = state.window_hub {
                                hub.unregister();
                            }
                            *control_flow = ControlFlow::Exit;
                            std::process::exit(0);
                        } else {
                            state.sync_webview_bounds_and_visibility(&window, &chrome_webview);
                            state.push_state(&chrome_webview);
                        }
                    } else if let Some(local_x) = self_redock_local_x {
                        // User dragged the torn-out tab right back into its own tab strip -> cancel detach & reorder!
                        let scale = window.scale_factor().max(1.0);
                        let logical_x = (local_x as f64) / scale;
                        let inner_w = window.inner_size().to_logical::<f64>(scale).width;
                        let n = state.tabs.len().max(1);
                        let avail_w = (inner_w - 286.0).max(180.0);
                        let tab_w = (avail_w / (n as f64)).clamp(32.0, 240.0);
                        let rel_x = (logical_x - 80.0).max(0.0);
                        let target_idx = (((rel_x / tab_w) + 0.5).floor() as usize)
                            .min(state.tabs.len().saturating_sub(1));
                        if let Some(cur_pos) = state.tabs.iter().position(|t| t.id == tab_id) {
                            let tab = state.tabs.remove(cur_pos);
                            let idx = target_idx.min(state.tabs.len());
                            state.tabs.insert(idx, tab);
                        }
                        state.push_state(&chrome_webview);
                    } else if let Some((px, py)) = detach_pos {
                        if state.tabs.len() > 1 {
                            let scale = window.scale_factor().max(1.0);
                            let lx = (px as f64) / scale;
                            let ly = (py as f64) / scale;
                            if state.detach_tab(&window, &proxy, tab_id, Some(lx), Some(ly)) {
                                state.sync_webview_bounds_and_visibility(&window, &chrome_webview);
                                state.push_state(&chrome_webview);
                            }
                        }
                    }
                }

                BrowserEvent::InitStartupTabs => {
                    // Any active web tab was ALREADY pre-spawned before chrome_webview for network-first parallelism!
                    let has_active_web = state
                        .active_tab()
                        .map(|t| !t.url.starts_with("ferrum://"))
                        .unwrap_or(false);
                    if !has_active_web {
                        state.startup_web_painted = true;
                        if state.try_reveal_startup_window(&window, &chrome_webview, false) {
                            trace("window revealed 100% CRISP (internal tab)!");
                        }
                    }

                    let ext_sync_proxy = proxy.clone();
                    native_ext::query_native_extensions(&chrome_webview, move |list| {
                        let _ = ext_sync_proxy.send_event(BrowserEvent::NativeExtensionsSynced(list));
                    });
                }

                BrowserEvent::StartupRevealFailsafe => {
                    if !state.startup_ui_painted {
                        // Auto-recover if https://ferrum.ui/chrome.html ever stalled so top bar NEVER stays blank white!
                        let boot_json = state.build_boot_state_json().replace("</", "<\\/");
                        let fallback_html =
                            build_embedded_chrome_html(&state.config.theme, &boot_json);
                        let _ = chrome_webview.set_memory_usage_level(MemoryUsageLevel::Normal);
                        let _ = chrome_webview.load_html(&fallback_html);
                        trace("chrome_webview auto-recovered via embedded HTML fallback!");
                    }
                    if state.try_reveal_startup_window(&window, &chrome_webview, true) {
                        kick_chrome_gpu_repaint(&chrome_webview);
                        trace("window revealed (via offline failsafe)!");
                    }
                }

                BrowserEvent::StartupWebRevealFailsafe => {
                    if !state.startup_web_painted {
                        state.startup_web_painted = true;
                        if state.try_reveal_startup_window(&window, &chrome_webview, false) {
                            trace("window revealed 100% CRISP (via PageLoadEvent::Finished)!");
                        }
                    }
                }

                BrowserEvent::HydrateFullState => {
                    if !state.in_standby {
                        state.push_state(&chrome_webview);
                    }
                }

                BrowserEvent::StandbyTrimRam => {
                    if state.in_standby {
                        let _ = chrome_webview.set_memory_usage_level(MemoryUsageLevel::Low);
                        for tab in &state.tabs {
                            if let Some(ref wv) = tab.webview {
                                let _ = wv.set_memory_usage_level(MemoryUsageLevel::Low);
                            }
                        }
                        set_process_eco_mode(true);
                    }
                }

                BrowserEvent::PostStartupOptimize => {
                    // Trim Rust heap & prune non-essential Crashpad/diagnostic logs asynchronously!
                    // NEVER drop visible chrome_webview to MemoryUsageLevel::Low (prevents WebView2 blank-white GPU eviction).
                    trim_rust_memory();
                    prune_udf_bloat_async(ProfileStore::webview_dir_for(&state.active_profile_id));
                    // Silent zero-cold-boot-cost GitHub update check (runs 4.5s after launch!)
                    if state.config.auto_check_updates {
                        state.spawn_update_check(&proxy, false);
                    }
                }

                BrowserEvent::PeriodicUpdateCheck => {
                    if !state.in_standby && state.config.auto_check_updates {
                        state.spawn_update_check(&proxy, false);
                    }
                }

                BrowserEvent::FaviconCached(host, rel) => {
                    state.favicon_cache.insert(host.clone(), rel.clone());
                    if let (Ok(h_json), Ok(r_json)) =
                        (serde_json::to_string(&host), serde_json::to_string(&rel))
                    {
                        let js = format!(
                            "window.__ferrumFaviconCached && window.__ferrumFaviconCached({}, {});",
                            h_json, r_json
                        );
                        let _ = chrome_webview.evaluate_script(&js);
                    }
                }

                BrowserEvent::TabCdpTargetId(tab_id, target_id) => {
                    if let Some(tab) = state.tabs.iter_mut().find(|t| t.id == tab_id) {
                        tab.cdp_target_id = target_id;
                        state.push_tabs_fast(&chrome_webview);
                    }
                }

                BrowserEvent::SleepRelayWebView => {
                    if let Some(ref rwv) = state.relay_webview {
                        let _ = rwv.load_url("about:blank");
                        let _ = rwv.set_memory_usage_level(MemoryUsageLevel::Low);
                    }
                }

                BrowserEvent::UpdateCheckResult { manual, result } => match result {
                    Ok(Some(info)) => {
                        let ver = info.version.clone();
                        state.update_state.status = "available".to_string();
                        state.update_state.available = Some(info);
                        state.update_state.error.clear();
                        state.update_state.bytes_downloaded = 0;
                        state.update_state.total_bytes = 0;
                        state.update_state.speed_bps = 0;
                        if manual {
                            state.update_state.dismissed_version.clear();
                        }
                        state.push_state(&chrome_webview);
                        state.push_toast(
                            &chrome_webview,
                            &format!("Mise à jour Ferrum v{} disponible — clique pour installer en 1 clic !", ver),
                        );
                    }
                    Ok(None) => {
                        state.update_state.status = "up_to_date".to_string();
                        state.update_state.available = None;
                        state.update_state.error.clear();
                        state.push_state(&chrome_webview);
                        if manual {
                            state.push_toast(
                                &chrome_webview,
                                &format!("Ferrum v{} est déjà à jour ✓", updater::CURRENT_VERSION),
                            );
                        }
                    }
                    Err(err) => {
                        if manual {
                            state.update_state.status = "error".to_string();
                            state.update_state.error = err.clone();
                            state.push_state(&chrome_webview);
                            state.push_toast(&chrome_webview, &err);
                        } else {
                            state.update_state.status = "idle".to_string();
                        }
                    }
                },

                BrowserEvent::UpdateDownloadProgress {
                    bytes,
                    total,
                    speed_bps,
                } => {
                    state.update_state.bytes_downloaded = bytes;
                    state.update_state.total_bytes = total;
                    state.update_state.speed_bps = speed_bps;
                    if let Ok(uj) = serde_json::to_string(&state.update_state) {
                        let _ = chrome_webview.evaluate_script(&format!(
                            "window.__ferrumUpdateTick && window.__ferrumUpdateTick({});",
                            uj
                        ));
                    }
                }

                BrowserEvent::UpdateDownloadFinished(res) => match res {
                    Ok((pkg_path, is_installer)) => {
                        state.update_state.status = "installing".to_string();
                        state.push_state(&chrome_webview);
                        state.push_toast(
                            &chrome_webview,
                            "Installation de la mise à jour et redémarrage automatique...",
                        );
                        state.save_session();
                        match updater::launch_downloaded_update(&pkg_path, is_installer) {
                            Ok(()) => {
                                window.set_visible(false);
                                if let Some(ref hub) = state.window_hub {
                                    hub.unregister();
                                }
                                *control_flow = ControlFlow::Exit;
                                std::process::exit(0);
                            }
                            Err(err) => {
                                state.update_state.status = "error".to_string();
                                state.update_state.error = err.clone();
                                state.push_state(&chrome_webview);
                                state.push_toast(&chrome_webview, &err);
                            }
                        }
                    }
                    Err(err) => {
                        state.update_state.status = "error".to_string();
                        state.update_state.error = err.clone();
                        state.push_state(&chrome_webview);
                        state.push_toast(&chrome_webview, &err);
                    }
                },

                BrowserEvent::CloseExtensionPopup => {
                    if state.popup_webview.is_some() {
                        state.close_extension_popup();
                        state.sync_webview_bounds_and_visibility(&window, &chrome_webview);
                        state.push_state(&chrome_webview);
                    }
                }
                BrowserEvent::CloseExtensionPopupAuto => {
                    // Guard against startup window.close() races inside extensions during the first 800ms
                    let recently_opened = state
                        .popup_opened_at
                        .map(|t| t.elapsed() < Duration::from_millis(800))
                        .unwrap_or(false);
                    if !recently_opened && state.popup_webview.is_some() {
                        state.close_extension_popup();
                        state.sync_webview_bounds_and_visibility(&window, &chrome_webview);
                        state.push_state(&chrome_webview);
                    }
                }
                BrowserEvent::ResizeExtensionPopup(w, h) => {
                    state.resize_floating_extension_popup(&window, w, h);
                }
                BrowserEvent::ExtensionPopupNavFailed(ext_id) => {
                    // Auto-recover from ERR_BLOCKED_BY_CLIENT once per extension: rebuild active folder
                    // and freshly reload the extension into WebView2, then re-open its popup!
                    if state.popup_ext_id.as_deref() == Some(ext_id.as_str())
                        && state.popup_heal_attempted.insert(ext_id.clone())
                    {
                        let rect = state.popup_rect_override;
                        let anchor = state.popup_anchor;
                        let floating = state.popup_floating;
                        let rt_id = state
                            .extensions
                            .extensions
                            .iter()
                            .find(|e| e.id == ext_id)
                            .map(|e| e.runtime_id.clone())
                            .unwrap_or_default();
                        state.close_extension_popup();
                        if let Some(dir) = state
                            .extensions
                            .prepare_runtime_folder_with_bridge(&ext_id, &state.ext_bridge, true)
                        {
                            state.pending_popup_open = Some(PendingPopupOpen {
                                ext_id: ext_id.clone(),
                                rect,
                                anchor,
                                floating,
                            });
                            let p_ready = proxy.clone();
                            let eid_c = ext_id.clone();
                            native_ext::reload_native_extension(
                                &chrome_webview,
                                &rt_id,
                                &dir,
                                move |res| {
                                    let _ = p_ready.send_event(
                                        BrowserEvent::NativeExtensionReady(eid_c, res),
                                    );
                                },
                            );
                        }
                        state.sync_webview_bounds_and_visibility(&window, &chrome_webview);
                        state.push_state(&chrome_webview);
                    }
                }

                BrowserEvent::ExtBridgeCommand(cmd) => match cmd {
                    ExtBridgeCmd::ReloadTab { tab_id, bypass_cache } => {
                        let target_id = tab_id.unwrap_or(state.active_tab_id);
                        if let Some(tab) = state.tabs.iter_mut().find(|t| t.id == target_id) {
                            if let Some(ref wv) = tab.webview {
                                let js = if bypass_cache {
                                    "window.location.reload(true);"
                                } else {
                                    "window.location.reload();"
                                };
                                let _ = wv.evaluate_script(js);
                            }
                        }
                    }
                    ExtBridgeCmd::UpdateTab {
                        tab_id,
                        url,
                        active,
                        pinned,
                    } => {
                        let target_id = tab_id.unwrap_or(state.active_tab_id);
                        if active == Some(true) && target_id != state.active_tab_id {
                            state.switch_to_tab(&window, &proxy, target_id);
                        }
                        if let Some(p) = pinned {
                            if let Some(tab) = state.tabs.iter_mut().find(|t| t.id == target_id) {
                                tab.is_pinned = p;
                            }
                        }
                        if let Some(u) = url {
                            if target_id == state.active_tab_id {
                                state.navigate_active_tab(&window, &proxy, &u);
                            } else if let Some(tab) =
                                state.tabs.iter_mut().find(|t| t.id == target_id)
                            {
                                tab.url = u.clone();
                                if let Some(ref wv) = tab.webview {
                                    let _ = wv.load_url(&u);
                                }
                            }
                        }
                        state.sync_webview_bounds_and_visibility(&window, &chrome_webview);
                        state.push_state(&chrome_webview);
                    }
                    ExtBridgeCmd::CreateTab { url, active, reply } => {
                        let prev_active = state.active_tab_id;
                        if active && state.popup_floating && state.popup_webview.is_some() {
                            state.close_extension_popup();
                        }
                        let new_id = state.create_tab(&window, &proxy, Some(url), false);
                        if !active && prev_active != 0 {
                            state.switch_to_tab(&window, &proxy, prev_active);
                        }
                        state.sync_webview_bounds_and_visibility(&window, &chrome_webview);
                        state.push_state(&chrome_webview);
                        let created = state
                            .tabs
                            .iter()
                            .enumerate()
                            .find(|(_, t)| t.id == new_id)
                            .map(|(idx, t)| BridgeTab {
                                id: t.id,
                                index: idx,
                                window_id: 1,
                                active: t.id == state.active_tab_id,
                                highlighted: t.id == state.active_tab_id,
                                pinned: t.is_pinned,
                                incognito: t.is_incognito,
                                url: t.url.clone(),
                                title: t.title.clone(),
                                status: if t.is_loading {
                                    "loading".to_string()
                                } else {
                                    "complete".to_string()
                                },
                                fav_icon_url: String::new(),
                                cdp_target_id: t.cdp_target_id.clone(),
                            });
                        let _ = reply.send(created);
                    }
                    ExtBridgeCmd::RemoveTabs { tab_ids } => {
                        let mut should_exit = false;
                        for id in tab_ids {
                            if state.close_tab(&window, &proxy, id) {
                                should_exit = true;
                                break;
                            }
                        }
                        if should_exit {
                            state.save_session();
                            *control_flow = ControlFlow::Exit;
                            std::process::exit(0);
                        }
                        state.sync_webview_bounds_and_visibility(&window, &chrome_webview);
                        state.push_state(&chrome_webview);
                    }
                    ExtBridgeCmd::ExecuteScript {
                        tab_id,
                        world_name,
                        code,
                        reply,
                    } => {
                        let target_id = tab_id.unwrap_or(state.active_tab_id);
                        if let Some(tab) = state.tabs.iter().find(|t| t.id == target_id) {
                            if let Some(ref wv) = tab.webview {
                                #[cfg(target_os = "windows")]
                                native_ext::execute_script_in_isolated_world(
                                    wv,
                                    &world_name,
                                    &code,
                                    move |res| {
                                        let _ = reply.send(res);
                                    },
                                );
                                #[cfg(not(target_os = "windows"))]
                                {
                                    let _ = (wv, world_name, code);
                                    let _ = reply.send(Err(
                                        "CDP isolated world non supporté sur cette plateforme"
                                            .to_string(),
                                    ));
                                }
                            } else {
                                let _ = reply.send(Err(
                                    "Impossible d'exécuter un script sur une page interne Ferrum"
                                        .to_string(),
                                ));
                            }
                        } else {
                            let _ = reply.send(Err(format!("Onglet {} introuvable", target_id)));
                        }
                    }
                    ExtBridgeCmd::InsertCss { tab_id, css } => {
                        let target_id = tab_id.unwrap_or(state.active_tab_id);
                        if let Some(tab) = state.tabs.iter().find(|t| t.id == target_id) {
                            if let Some(ref wv) = tab.webview {
                                if let Ok(css_j) = serde_json::to_string(&css) {
                                    let js = format!(
                                        "(function(){{ const s = document.createElement('style'); s.textContent = {}; (document.head || document.documentElement).appendChild(s); }})();",
                                        css_j
                                    );
                                    let _ = wv.evaluate_script(&js);
                                }
                            }
                        }
                    }
                    ExtBridgeCmd::CaptureVisibleTab { jpeg, reply } => {
                        if let Some(tab) = state.active_tab() {
                            if let Some(ref wv) = tab.webview {
                                native_ext::capture_tab_preview_data_url(wv, jpeg, move |data_url| {
                                    let _ = reply.send(data_url);
                                });
                            } else {
                                let _ = reply.send(String::new());
                            }
                        } else {
                            let _ = reply.send(String::new());
                        }
                    }
                    ExtBridgeCmd::DownloadUrl { url, filename } => {
                        let dl_dir = PathBuf::from(&state.config.download_dir);
                        let _ = std::fs::create_dir_all(&dl_dir);
                        let safe_name = if filename.trim().is_empty() {
                            let ext = if url.contains("image/jpeg") {
                                "jpg"
                            } else if url.contains("image/gif") {
                                "gif"
                            } else if url.contains("video/webm") {
                                "webm"
                            } else {
                                "png"
                            };
                            format!("capture-{}.{}", Utc::now().format("%Y%m%d-%H%M%S"), ext)
                        } else {
                            PathBuf::from(&filename)
                                .file_name()
                                .map(|n| n.to_string_lossy().to_string())
                                .unwrap_or_else(|| "extension-file.bin".to_string())
                        };
                        let dest = unique_download_path(&dl_dir, &safe_name);
                        if let Some(rest) = url.strip_prefix("data:") {
                            if let Some((_, b64_part)) = rest.split_once(";base64,") {
                                if let Ok(bytes) = B64.decode(b64_part.trim()) {
                                    if std::fs::write(&dest, &bytes).is_ok() {
                                        let fname = dest
                                            .file_name()
                                            .map(|n| n.to_string_lossy().to_string())
                                            .unwrap_or(safe_name);
                                        let dl_id = format!("ext-dl-{}", Utc::now().timestamp_millis());
                                        state.storage.add_download_with_id(
                                            dl_id.clone(),
                                            fname.clone(),
                                            "extension".to_string(),
                                            dest.to_string_lossy().to_string(),
                                            bytes.len() as u64,
                                        );
                                        state.storage.update_download_state(
                                            &dl_id,
                                            "completed",
                                            bytes.len() as u64,
                                            bytes.len() as u64,
                                            false,
                                            Some(dest.to_string_lossy().to_string()),
                                        );
                                        state.push_state(&chrome_webview);
                                        state.push_toast(
                                            &chrome_webview,
                                            &format!("Enregistré : {}", fname),
                                        );
                                    }
                                }
                            }
                        } else if url.starts_with("http://") || url.starts_with("https://") {
                            let p_dl = proxy.clone();
                            std::thread::spawn(move || {
                                let mut builder = ureq::AgentBuilder::new()
                                    .timeout_connect(Duration::from_secs(12))
                                    .timeout_read(Duration::from_secs(60));
                                if let Ok(c) = native_tls::TlsConnector::new() {
                                    builder = builder.tls_connector(Arc::new(c));
                                }
                                if let Ok(resp) = builder.build().get(&url).call() {
                                    let mut buf = Vec::new();
                                    if std::io::Read::read_to_end(&mut resp.into_reader(), &mut buf)
                                        .is_ok()
                                        && std::fs::write(&dest, &buf).is_ok()
                                    {
                                        let _ = p_dl.send_event(BrowserEvent::NativeDownload(
                                            native_ext::NativeDownloadEvent::StateChanged {
                                                id: format!("ext-dl-{}", Utc::now().timestamp_millis()),
                                                status: "completed".to_string(),
                                                bytes_received: buf.len() as u64,
                                                total_bytes: buf.len() as u64,
                                                can_resume: false,
                                                final_path: Some(dest),
                                            },
                                        ));
                                    }
                                }
                            });
                        }
                    }
                    ExtBridgeCmd::OpenDownloadsFolder => {
                        let dl_dir = PathBuf::from(&state.config.download_dir);
                        let _ = std::fs::create_dir_all(&dl_dir);
                        #[cfg(target_os = "windows")]
                        let _ = Command::new("explorer")
                            .arg(&dl_dir)
                            .creation_flags(CREATE_NO_WINDOW)
                            .spawn();
                    }
                    ExtBridgeCmd::DownloadsSearch {
                        query,
                        limit,
                        reply,
                    } => {
                        let ql = query.trim().to_ascii_lowercase();
                        let items: Vec<Value> = state
                            .storage
                            .downloads
                            .iter()
                            .filter(|d| {
                                ql.is_empty()
                                    || d.filename.to_ascii_lowercase().contains(&ql)
                                    || d.url.to_ascii_lowercase().contains(&ql)
                                    || d.path.to_ascii_lowercase().contains(&ql)
                            })
                            .take(limit)
                            .enumerate()
                            .map(|(idx, d)| {
                                let chrome_state = match d.status.as_str() {
                                    "completed" => "complete",
                                    "downloading" | "paused" => "in_progress",
                                    _ => "interrupted",
                                };
                                json!({
                                    "id": idx + 1,
                                    "ferrumId": d.id,
                                    "url": d.url,
                                    "filename": d.path,
                                    "state": chrome_state,
                                    "paused": d.status == "paused",
                                    "canResume": d.can_resume,
                                    "bytesReceived": d.bytes_received,
                                    "totalBytes": d.total_bytes,
                                    "startTime": d.started_at,
                                    "endTime": d.finished_at,
                                    "exists": std::path::Path::new(&d.path).exists(),
                                })
                            })
                            .collect();
                        let _ = reply.send(items);
                    }
                    ExtBridgeCmd::DownloadControl { action, id, reply } => {
                        let target_id = if let Ok(num) = id.parse::<usize>() {
                            num.checked_sub(1)
                                .and_then(|i| state.storage.downloads.get(i))
                                .map(|d| d.id.clone())
                                .unwrap_or(id)
                        } else {
                            id
                        };
                        #[cfg(target_os = "windows")]
                        let ok = match action.as_str() {
                            "pause" => native_ext::pause_download(&target_id),
                            "resume" => native_ext::resume_download(&target_id),
                            "cancel" => {
                                let c = native_ext::cancel_download(&target_id);
                                if c {
                                    state.storage.mark_download_canceled(&target_id);
                                    state.push_state(&chrome_webview);
                                }
                                c
                            }
                            _ => false,
                        };
                        #[cfg(not(target_os = "windows"))]
                        let ok = false;
                        if ok {
                            let _ = reply.send(Ok(()));
                        } else {
                            let _ = reply.send(Err(format!(
                                "Téléchargement '{}' introuvable ou non contrôlable ({})",
                                target_id, action
                            )));
                        }
                    }
                    ExtBridgeCmd::ShowNotification { title, message } => {
                        let text = match (title.trim(), message.trim()) {
                            ("", "") => "Notification d'extension".to_string(),
                            (t, "") => t.to_string(),
                            ("", m) => m.to_string(),
                            (t, m) => format!("{} — {}", t, m),
                        };
                        state.push_toast(&chrome_webview, &text);
                    }
                    ExtBridgeCmd::BookmarksOp { op, params, reply } => {
                        let to_node = |b: &storage::Bookmark, idx: usize| {
                            json!({
                                "id": b.id,
                                "parentId": if b.on_bar { "1" } else { "2" },
                                "index": idx,
                                "title": b.title,
                                "url": b.url,
                            })
                        };
                        let res: Result<Value, String> = match op.as_str() {
                            "getTree" | "getSubTree" => {
                                let bar: Vec<Value> = state
                                    .storage
                                    .bookmarks
                                    .iter()
                                    .filter(|b| b.on_bar)
                                    .enumerate()
                                    .map(|(i, b)| to_node(b, i))
                                    .collect();
                                let other: Vec<Value> = state
                                    .storage
                                    .bookmarks
                                    .iter()
                                    .filter(|b| !b.on_bar)
                                    .enumerate()
                                    .map(|(i, b)| to_node(b, i))
                                    .collect();
                                let root = json!({
                                    "id": "0",
                                    "title": "",
                                    "children": [
                                        { "id": "1", "parentId": "0", "index": 0, "title": "Barre de favoris", "children": bar },
                                        { "id": "2", "parentId": "0", "index": 1, "title": "Autres favoris", "children": other }
                                    ]
                                });
                                let want_id = params.get("id").and_then(|v| v.as_str()).unwrap_or("0");
                                if op == "getSubTree" && want_id == "1" {
                                    Ok(json!([root["children"][0]]))
                                } else if op == "getSubTree" && want_id == "2" {
                                    Ok(json!([root["children"][1]]))
                                } else {
                                    Ok(json!([root]))
                                }
                            }
                            "get" => {
                                let ids: Vec<String> = params
                                    .get("ids")
                                    .and_then(|v| v.as_array())
                                    .map(|a| {
                                        a.iter()
                                            .filter_map(|x| x.as_str().map(|s| s.to_string()))
                                            .collect()
                                    })
                                    .unwrap_or_default();
                                let found: Vec<Value> = state
                                    .storage
                                    .bookmarks
                                    .iter()
                                    .enumerate()
                                    .filter(|(_, b)| ids.iter().any(|id| id == &b.id))
                                    .map(|(i, b)| to_node(b, i))
                                    .collect();
                                Ok(json!(found))
                            }
                            "getChildren" => {
                                let pid = params.get("id").and_then(|v| v.as_str()).unwrap_or("0");
                                let items: Vec<Value> = match pid {
                                    "0" => vec![
                                        json!({ "id": "1", "parentId": "0", "index": 0, "title": "Barre de favoris" }),
                                        json!({ "id": "2", "parentId": "0", "index": 1, "title": "Autres favoris" }),
                                    ],
                                    "1" => state
                                        .storage
                                        .bookmarks
                                        .iter()
                                        .filter(|b| b.on_bar)
                                        .enumerate()
                                        .map(|(i, b)| to_node(b, i))
                                        .collect(),
                                    "2" => state
                                        .storage
                                        .bookmarks
                                        .iter()
                                        .filter(|b| !b.on_bar)
                                        .enumerate()
                                        .map(|(i, b)| to_node(b, i))
                                        .collect(),
                                    _ => Vec::new(),
                                };
                                Ok(json!(items))
                            }
                            "getRecent" => {
                                let n = params.get("count").and_then(|v| v.as_u64()).unwrap_or(20) as usize;
                                let items: Vec<Value> = state
                                    .storage
                                    .bookmarks
                                    .iter()
                                    .rev()
                                    .take(n)
                                    .enumerate()
                                    .map(|(i, b)| to_node(b, i))
                                    .collect();
                                Ok(json!(items))
                            }
                            "search" => {
                                let q = params
                                    .get("query")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("")
                                    .to_ascii_lowercase();
                                let url_f = params
                                    .get("url")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("")
                                    .to_ascii_lowercase();
                                let title_f = params
                                    .get("title")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("")
                                    .to_ascii_lowercase();
                                let items: Vec<Value> = state
                                    .storage
                                    .bookmarks
                                    .iter()
                                    .enumerate()
                                    .filter(|(_, b)| {
                                        let m_q = q.is_empty()
                                            || b.title.to_ascii_lowercase().contains(&q)
                                            || b.url.to_ascii_lowercase().contains(&q);
                                        let m_u = url_f.is_empty()
                                            || b.url.to_ascii_lowercase() == url_f;
                                        let m_t = title_f.is_empty()
                                            || b.title.to_ascii_lowercase() == title_f;
                                        m_q && m_u && m_t
                                    })
                                    .map(|(i, b)| to_node(b, i))
                                    .collect();
                                Ok(json!(items))
                            }
                            "create" => {
                                let title = params
                                    .get("title")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("Favori")
                                    .to_string();
                                let url = params
                                    .get("url")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("")
                                    .to_string();
                                if url.is_empty() {
                                    Err("Ferrum: bookmarks.create nécessite une URL".to_string())
                                } else {
                                    let on_bar = params
                                        .get("parentId")
                                        .and_then(|v| v.as_str())
                                        .map(|p| p != "2")
                                        .unwrap_or(true);
                                    state.storage.add_bookmark(title, url, String::new(), on_bar);
                                    state.push_state(&chrome_webview);
                                    let created = state
                                        .storage
                                        .bookmarks
                                        .last()
                                        .map(|b| to_node(b, state.storage.bookmarks.len().saturating_sub(1)))
                                        .unwrap_or(Value::Null);
                                    Ok(created)
                                }
                            }
                            "update" => {
                                let id = params.get("id").and_then(|v| v.as_str()).unwrap_or("");
                                if let Some(cur) = state.storage.bookmarks.iter().find(|b| b.id == id).cloned() {
                                    let new_title = params
                                        .get("title")
                                        .and_then(|v| v.as_str())
                                        .unwrap_or(&cur.title)
                                        .to_string();
                                    let new_url = params
                                        .get("url")
                                        .and_then(|v| v.as_str())
                                        .unwrap_or(&cur.url)
                                        .to_string();
                                    state.storage.update_bookmark(id, new_title, new_url, cur.on_bar);
                                    state.push_state(&chrome_webview);
                                    let updated = state
                                        .storage
                                        .bookmarks
                                        .iter()
                                        .enumerate()
                                        .find(|(_, b)| b.id == id)
                                        .map(|(i, b)| to_node(b, i))
                                        .unwrap_or(Value::Null);
                                    Ok(updated)
                                } else {
                                    Err(format!("Favori '{}' introuvable", id))
                                }
                            }
                            "remove" => {
                                let id = params.get("id").and_then(|v| v.as_str()).unwrap_or("");
                                if state.storage.bookmarks.iter().any(|b| b.id == id) {
                                    state.storage.delete_bookmark(id);
                                    state.push_state(&chrome_webview);
                                    Ok(Value::Null)
                                } else {
                                    Err(format!("Favori '{}' introuvable", id))
                                }
                            }
                            _ => Err(format!("Opération bookmarks.{} non supportée", op)),
                        };
                        let _ = reply.send(res);
                    }
                    ExtBridgeCmd::HistoryOp { op, params, reply } => {
                        let res: Result<Value, String> = match op.as_str() {
                            "search" => {
                                let text = params
                                    .get("text")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("")
                                    .to_ascii_lowercase();
                                let max = params
                                    .get("maxResults")
                                    .and_then(|v| v.as_u64())
                                    .unwrap_or(100)
                                    .min(500) as usize;
                                let items: Vec<Value> = state
                                    .storage
                                    .history
                                    .iter()
                                    .filter(|h| {
                                        text.is_empty()
                                            || h.title.to_ascii_lowercase().contains(&text)
                                            || h.url.to_ascii_lowercase().contains(&text)
                                    })
                                    .take(max)
                                    .map(|h| {
                                        let ts = chrono::DateTime::parse_from_rfc3339(&h.visited_at)
                                            .map(|dt| dt.timestamp_millis() as f64)
                                            .unwrap_or(0.0);
                                        json!({
                                            "id": h.id,
                                            "url": h.url,
                                            "title": h.title,
                                            "lastVisitTime": ts,
                                            "visitCount": h.visit_count,
                                            "typedCount": 0
                                        })
                                    })
                                    .collect();
                                Ok(json!(items))
                            }
                            "addUrl" => {
                                let url = params.get("url").and_then(|v| v.as_str()).unwrap_or("");
                                if url.is_empty() {
                                    Err("Ferrum: history.addUrl nécessite une URL".to_string())
                                } else {
                                    state.storage.record_visit(url, url);
                                    state.push_state(&chrome_webview);
                                    Ok(Value::Null)
                                }
                            }
                            "deleteUrl" => {
                                let url = params.get("url").and_then(|v| v.as_str()).unwrap_or("");
                                let ids: Vec<String> = state
                                    .storage
                                    .history
                                    .iter()
                                    .filter(|h| h.url == url)
                                    .map(|h| h.id.clone())
                                    .collect();
                                for id in ids {
                                    state.storage.delete_history_item(&id);
                                }
                                state.push_state(&chrome_webview);
                                Ok(Value::Null)
                            }
                            "deleteAll" => {
                                state.storage.clear_history();
                                state.push_state(&chrome_webview);
                                Ok(Value::Null)
                            }
                            _ => Err(format!("Opération history.{} non supportée", op)),
                        };
                        let _ = reply.send(res);
                    }
                    ExtBridgeCmd::SetActionBadge {
                        ext_id,
                        tab_id,
                        text,
                        color,
                        text_color,
                    } => {
                        if tab_id.is_none() || tab_id == Some(state.active_tab_id) {
                            if let (Ok(id_j), Ok(tx_j), Ok(cl_j), Ok(tc_j)) = (
                                serde_json::to_string(&ext_id),
                                serde_json::to_string(&text),
                                serde_json::to_string(&color),
                                serde_json::to_string(&text_color),
                            ) {
                                let _ = chrome_webview.evaluate_script(&format!(
                                    "window.__ferrumExtBadge && window.__ferrumExtBadge({}, {}, {}, {});",
                                    id_j, tx_j, cl_j, tc_j
                                ));
                            }
                        }
                    }
                    ExtBridgeCmd::SetDnrBadgeMode => {
                        let dnr_total = state
                            .active_tab()
                            .map(|t| t.dnr_blocked_count.max(t.ads_blocked))
                            .unwrap_or(0);
                        let resolved = state
                            .ext_bridge
                            .resolve_badges_for_tab(state.active_tab_id, dnr_total);
                        if let Ok(bj) = serde_json::to_string(&resolved) {
                            let _ = chrome_webview.evaluate_script(&format!(
                                "window.__ferrumSyncBadges && window.__ferrumSyncBadges({});",
                                bj
                            ));
                        }
                    }
                },
            },
            _ => {}
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn handle_chrome_ipc(
    cmd: &str,
    msg: &Value,
    state: &mut BrowserState,
    window: &Window,
    elwt: &EventLoopWindowTarget<BrowserEvent>,
    chrome_webview: &WebView,
    proxy: &EventLoopProxy<BrowserEvent>,
    control_flow: &mut ControlFlow,
) {
    match cmd {
        "ready" => {
            // Frame 1 ALREADY hydrated from __FERRUM_BOOT_STATE__ and bounds ALREADY synced at boot;
            // avoid redundant COM resize roundtrips before ui_painted!
            if state.startup_window_revealed {
                state.sync_webview_bounds_and_visibility(window, chrome_webview);
                state.focus_omnibox_if_newtab(chrome_webview);
            }
        }
        "ui_painted" => {
            state.startup_ui_painted = true;
            state.try_reveal_startup_window(window, chrome_webview, false);
        }
        "win_min" => {
            window.set_minimized(true);
            if state.config.gaming_eco_mode {
                let _ = state.hibernate_all_inactive();
                let _ = chrome_webview.set_memory_usage_level(MemoryUsageLevel::Low);
                if let Some(tab) = state.active_tab() {
                    if let Some(ref wv) = tab.webview {
                        let _ = wv.set_memory_usage_level(MemoryUsageLevel::Low);
                    }
                }
                set_process_eco_mode(true);
                state.push_state(chrome_webview);
            }
            trim_rust_memory();
        }
        "win_max" => window.set_maximized(!window.is_maximized()),
        "win_fullscreen" => {
            state.toggle_fullscreen(window);
            state.sync_webview_bounds_and_visibility(window, chrome_webview);
            state.push_state(chrome_webview);
        }
        "win_close" => {
            state.request_close_browser(window, chrome_webview, proxy, control_flow, true);
        }
        "confirm_quit_downloads" => {
            state.force_quit_with_downloads(window, control_flow);
        }
        "check_updates" => {
            state.spawn_update_check(proxy, true);
            state.push_state(chrome_webview);
        }
        "install_update_now" => {
            if state.update_state.status != "downloading" && state.update_state.status != "installing" {
                if let Some(info) = state.update_state.available.clone() {
                    state.update_state.status = "downloading".to_string();
                    state.update_state.bytes_downloaded = 0;
                    state.update_state.total_bytes = info.asset_size;
                    state.update_state.speed_bps = 0;
                    state.update_state.error.clear();
                    state.update_state.dismissed_version.clear();
                    state.push_state(chrome_webview);
                    let p_dl = proxy.clone();
                    let is_inst = info.is_installer;
                    std::thread::spawn(move || {
                        let p_prog = p_dl.clone();
                        let res = updater::download_and_verify_update(
                            &info,
                            move |bytes, total, speed_bps| {
                                let _ = p_prog.send_event(BrowserEvent::UpdateDownloadProgress {
                                    bytes,
                                    total,
                                    speed_bps,
                                });
                            },
                        )
                        .map(|path| (path, is_inst));
                        let _ = p_dl.send_event(BrowserEvent::UpdateDownloadFinished(res));
                    });
                } else {
                    state.spawn_update_check(proxy, true);
                    state.push_state(chrome_webview);
                }
            }
        }
        "dismiss_update_banner" => {
            if let Some(ref info) = state.update_state.available {
                state.update_state.dismissed_version = info.version.clone();
                state.push_state(chrome_webview);
            }
        }
        "win_drag" => {
            let _ = window.drag_window();
        }
        "win_resize" => {
            let dir = match msg.get("dir").and_then(|v| v.as_str()).unwrap_or("") {
                "North" => Some(ResizeDirection::North),
                "South" => Some(ResizeDirection::South),
                "East" => Some(ResizeDirection::East),
                "West" => Some(ResizeDirection::West),
                "NorthEast" => Some(ResizeDirection::NorthEast),
                "NorthWest" => Some(ResizeDirection::NorthWest),
                "SouthEast" => Some(ResizeDirection::SouthEast),
                "SouthWest" => Some(ResizeDirection::SouthWest),
                _ => None,
            };
            if let Some(d) = dir {
                let _ = window.drag_resize_window(d);
            }
        }
        "modal_state" => {
            state.modal_open = msg.get("open").and_then(|v| v.as_bool()).unwrap_or(false);
            state.sync_webview_bounds_and_visibility(window, chrome_webview);
        }
        "layout_update" => {
            let mut changed = false;
            if let Some(top) = msg.get("top_offset").and_then(|v| v.as_f64()) {
                if (state.top_offset - top).abs() >= 0.5 {
                    state.top_offset = top;
                    changed = true;
                }
            }
            if let Some(side) = msg.get("side_width").and_then(|v| v.as_f64()) {
                if (state.side_width - side).abs() >= 0.5 {
                    state.side_width = side;
                    changed = true;
                }
                if side <= 0.0 && !state.popup_floating {
                    state.close_extension_popup();
                }
            }
            if changed {
                state.sync_webview_bounds_and_visibility(window, chrome_webview);
            }
        }
        "trigger_extension_action" => {
            if let Some(id) = msg.get("id").and_then(|v| v.as_str()) {
                state.close_extension_popup();
                let ext_meta = state
                    .extensions
                    .extensions
                    .iter()
                    .find(|e| e.id == id)
                    .map(|e| (e.name.clone(), e.runtime_id.clone(), e.builtin, e.enabled));
                // Ensure extension is loaded/enabled in WebView2 before dispatching action click!
                if let Some((ref _name, ref rt_id, false, true)) = ext_meta {
                    if rt_id.is_empty() || !state.active_native_runtime_ids.contains(rt_id) {
                        if let Some(dir) = state
                            .extensions
                            .prepare_runtime_folder_with_bridge(id, &state.ext_bridge, false)
                        {
                            let p_ready = proxy.clone();
                            let id_c = id.to_string();
                            native_ext::ensure_native_extension_enabled(
                                chrome_webview,
                                rt_id,
                                &dir,
                                move |res| {
                                    let _ = p_ready
                                        .send_event(BrowserEvent::NativeExtensionReady(id_c, res));
                                },
                            );
                        }
                    }
                }
                let active_bridge_tab = state
                    .tabs
                    .iter()
                    .enumerate()
                    .find(|(_, t)| t.id == state.active_tab_id)
                    .map(|(idx, t)| BridgeTab {
                        id: t.id,
                        index: idx,
                        window_id: 1,
                        active: true,
                        highlighted: true,
                        pinned: t.is_pinned,
                        incognito: t.is_incognito,
                        url: t.url.clone(),
                        title: t.title.clone(),
                        status: if t.is_loading {
                            "loading".to_string()
                        } else {
                            "complete".to_string()
                        },
                        fav_icon_url: String::new(),
                        cdp_target_id: t.cdp_target_id.clone(),
                    });
                if let Some(tab) = active_bridge_tab {
                    let is_internal = tab.url.starts_with("ferrum://");
                    let seq = state.ext_bridge.trigger_action_click(id, tab.clone());
                    if let Some((_, ref rt_id, false, true)) = ext_meta {
                        if !rt_id.is_empty() {
                            state.wake_extension_sw_via_relay(window, proxy, rt_id, seq, &tab);
                        }
                    }
                    if is_internal {
                        if let Some((name, _, _, _)) = ext_meta {
                            state.push_toast(
                                chrome_webview,
                                &format!("Ouvre un site web pour utiliser « {} »", name),
                            );
                        }
                    }
                }
                state.sync_webview_bounds_and_visibility(window, chrome_webview);
                state.push_state(chrome_webview);
            }
        }
        "open_extension_popup_panel" => {
            if let Some(id) = msg.get("id").and_then(|v| v.as_str()) {
                let floating = msg.get("floating").and_then(|v| v.as_bool()).unwrap_or(false);
                let rect = match (
                    msg.get("x").and_then(|v| v.as_f64()),
                    msg.get("y").and_then(|v| v.as_f64()),
                    msg.get("w").and_then(|v| v.as_f64()),
                    msg.get("h").and_then(|v| v.as_f64()),
                ) {
                    (Some(x), Some(y), Some(w), Some(h)) if w >= 120.0 && h >= 100.0 => {
                        Some((x, y, w, h))
                    }
                    _ => None,
                };
                let anchor = match (
                    msg.get("anchor_x").and_then(|v| v.as_f64()),
                    msg.get("anchor_y").and_then(|v| v.as_f64()),
                ) {
                    (Some(ax), Some(ay)) => Some((ax, ay)),
                    _ => rect.map(|(x, y, w, _)| (x + w, y)),
                };
                // Verify the Chrome extension is LIVE & ENABLED in WebView2 before opening its popup
                // so WebView2 NEVER renders "est bloqué (ERR_BLOCKED_BY_CLIENT)"!
                let need_native_ready = state
                    .extensions
                    .extensions
                    .iter()
                    .find(|e| e.id == id)
                    .filter(|e| !e.builtin && e.enabled && !e.source_dir.is_empty())
                    .and_then(|e| {
                        if e.runtime_id.is_empty()
                            || !state.active_native_runtime_ids.contains(&e.runtime_id)
                        {
                            Some(e.runtime_id.clone())
                        } else {
                            None
                        }
                    });
                if let Some(rt_id) = need_native_ready {
                    state.close_extension_popup();
                    state.modal_open = false;
                    state.pending_popup_open = Some(PendingPopupOpen {
                        ext_id: id.to_string(),
                        rect,
                        anchor,
                        floating,
                    });
                    // Verify FULL integrity (manifest + _locales + scripts) — never reuse a broken folder!
                    let ready_dir = state
                        .extensions
                        .prepare_runtime_folder_with_bridge(id, &state.ext_bridge, false);
                    if let Some(dir) = ready_dir {
                        let p_ready = proxy.clone();
                        let id_c = id.to_string();
                        native_ext::ensure_native_extension_enabled(
                            chrome_webview,
                            &rt_id,
                            &dir,
                            move |res| {
                                let _ = p_ready
                                    .send_event(BrowserEvent::NativeExtensionReady(id_c, res));
                            },
                        );
                    } else {
                        state.pending_popup_open = None;
                        state.push_toast(
                            chrome_webview,
                            "Dossier d'extension introuvable — réimporte l'extension depuis Chrome ou le Chrome Web Store.",
                        );
                    }
                } else {
                    state.open_extension_popup_in_panel(window, proxy, id, rect, anchor, floating);
                }
                state.sync_webview_bounds_and_visibility(window, chrome_webview);
                state.push_state(chrome_webview);
            }
        }
        "popup_bounds_update" => {
            if let (Some(x), Some(y), Some(w), Some(h)) = (
                msg.get("x").and_then(|v| v.as_f64()),
                msg.get("y").and_then(|v| v.as_f64()),
                msg.get("w").and_then(|v| v.as_f64()),
                msg.get("h").and_then(|v| v.as_f64()),
            ) {
                if w >= 120.0 && h >= 100.0 {
                    state.popup_rect_override = Some((x, y, w, h));
                    state.sync_webview_bounds_and_visibility(window, chrome_webview);
                }
            }
        }
        "close_extension_popup_panel" => {
            state.close_extension_popup();
            state.sync_webview_bounds_and_visibility(window, chrome_webview);
            state.push_state(chrome_webview);
        }
        "toggle_tab_search" => {
            state.toggle_tab_search(window, elwt, proxy);
            state.sync_webview_bounds_and_visibility(window, chrome_webview);
            state.push_state(chrome_webview);
        }
        "close_tab_search" => {
            if state.tab_search_open {
                state.close_tab_search();
                state.push_state(chrome_webview);
            }
        }
        "new_window" => {
            let url = msg.get("url").and_then(|v| v.as_str());
            let incog = msg.get("incognito").and_then(|v| v.as_bool()).unwrap_or(false);
            let (wx, wy) = if let Ok(p) = window.outer_position() {
                let lp = p.to_logical::<f64>(window.scale_factor());
                (Some(lp.x + 32.0), Some(lp.y + 32.0))
            } else {
                (None, None)
            };
            BrowserState::spawn_new_window(url, incog, Some(&state.active_profile_id), wx, wy);
        }
        "start_tab_window_drag" => {
            if state.tab_drag_active {
                return;
            }
            let tab_id = msg
                .get("id")
                .and_then(|v| v.as_u64())
                .unwrap_or(state.active_tab_id);
            let Some(tab) = state.tabs.iter().find(|t| t.id == tab_id) else {
                return;
            };
            let transfer_tab = window_hub::TransferTab {
                url: tab.url.clone(),
                title: tab.title.clone(),
                incognito: tab.is_incognito,
            };
            let single_tab = state.tabs.len() <= 1;
            if single_tab && window.is_maximized() {
                window.set_maximized(false);
            }
            let profile_id = state.active_profile_id.clone();
            let theme = state.config.theme.clone();
            #[cfg(target_os = "windows")]
            let self_hwnd = {
                use tao::platform::windows::WindowExtWindows;
                window.hwnd()
            };
            #[cfg(not(target_os = "windows"))]
            let self_hwnd = 0isize;

            state.tab_drag_active = true;
            let p_drag = proxy.clone();
            std::thread::spawn(move || {
                let (start_cx, start_cy) = window_hub::get_cursor_pos();
                let start_rect = window_hub::get_window_rect(self_hwnd);
                // Pre-snapshot all peer Ferrum windows ONCE in Z-order (ZERO disk I/O during 240 Hz drag!)
                let cached_peers = window_hub::snapshot_dock_peers(self_hwnd, &profile_id);
                let hover_tx = window_hub::AsyncHoverDispatcher::spawn();

                // For multi-tab tear-out, show a native Windows 11 rounded floating tab card glued to the cursor!
                let ghost = if !single_tab {
                    window_hub::FloatingTabGhost::create(
                        &transfer_tab.title,
                        &theme,
                        start_cx,
                        start_cy,
                    )
                } else {
                    None
                };

                let mut hovered_port: Option<u16> = None;
                let mut last_hover_q: i32 = i32::MIN;
                let mut self_hovered = false;
                let mut last_self_q: i32 = i32::MIN;
                let mut last_self_local_x: Option<i32> = None;
                let mut last_target: Option<(window_hub::WindowHubRecord, i32)> = None;
                let mut prev_pos = (start_cx, start_cy);
                let mut last_pos = (start_cx, start_cy);
                let started = Instant::now();

                while window_hub::is_left_mouse_down()
                    && started.elapsed() < Duration::from_secs(60)
                {
                    let (cx, cy) = window_hub::get_cursor_pos();
                    let moved = cx != prev_pos.0 || cy != prev_pos.1;
                    if moved {
                        prev_pos = (cx, cy);
                        last_pos = (cx, cy);

                        if single_tab {
                            // 240 Hz butter-smooth native window glide (zero blocking TCP or disk I/O!)
                            if let Some(sr) = start_rect {
                                let nx = sr.left + (cx - start_cx);
                                let ny = sr.top + (cy - start_cy);
                                window_hub::move_hwnd_fast(self_hwnd, nx, ny);
                            }
                        } else if let Some(ref g) = ghost {
                            g.move_to_cursor(cx, cy);
                        }

                        // Instant O(N) in-memory Z-order hit test against peer Ferrum windows (< 0.001 ms!)
                        let target = window_hub::hit_test_cached_peers(&cached_peers, cx, cy);
                        match target {
                            Some((rec, local_x)) => {
                                if self_hovered {
                                    self_hovered = false;
                                    last_self_q = i32::MIN;
                                    last_self_local_x = None;
                                    let _ = p_drag.send_event(BrowserEvent::HubMessage(
                                        window_hub::HubIncoming::DragHover {
                                            active: false,
                                            drop_local_x: 0,
                                            title: String::new(),
                                        },
                                    ));
                                }
                                let q = local_x / 8;
                                if hovered_port != Some(rec.port) || q != last_hover_q {
                                    if let Some(prev_port) = hovered_port {
                                        if prev_port != rec.port {
                                            hover_tx.send(
                                                prev_port,
                                                window_hub::HubIncoming::DragHover {
                                                    active: false,
                                                    drop_local_x: 0,
                                                    title: String::new(),
                                                },
                                            );
                                        }
                                    }
                                    hover_tx.send(
                                        rec.port,
                                        window_hub::HubIncoming::DragHover {
                                            active: true,
                                            drop_local_x: local_x,
                                            title: transfer_tab.title.clone(),
                                        },
                                    );
                                    hovered_port = Some(rec.port);
                                    last_hover_q = q;
                                    if single_tab {
                                        window_hub::set_hwnd_drag_alpha(self_hwnd, Some(165));
                                    } else if let Some(ref g) = ghost {
                                        g.set_alpha(150);
                                    }
                                }
                                last_target = Some((rec, local_x));
                            }
                            None => {
                                if let Some(prev_port) = hovered_port.take() {
                                    last_hover_q = i32::MIN;
                                    hover_tx.send(
                                        prev_port,
                                        window_hub::HubIncoming::DragHover {
                                            active: false,
                                            drop_local_x: 0,
                                            title: String::new(),
                                        },
                                    );
                                    if single_tab {
                                        window_hub::set_hwnd_drag_alpha(self_hwnd, None);
                                    } else if let Some(ref g) = ghost {
                                        g.set_alpha(236);
                                    }
                                }
                                last_target = None;

                                // Multi-tab tear-out: if user pulls tab back into its OWN tab strip, show live re-dock slot!
                                if !single_tab {
                                    let in_self = start_rect.map(|sr| {
                                        cx >= sr.left
                                            && cx <= sr.right
                                            && cy >= sr.top - 16
                                            && cy <= sr.top + 56
                                    }).unwrap_or(false);
                                    if in_self {
                                        let sr = start_rect.unwrap();
                                        let lx = cx - sr.left;
                                        let q = lx / 8;
                                        last_self_local_x = Some(lx);
                                        if !self_hovered || q != last_self_q {
                                            self_hovered = true;
                                            last_self_q = q;
                                            if let Some(ref g) = ghost {
                                                g.set_alpha(135);
                                            }
                                            let _ = p_drag.send_event(BrowserEvent::HubMessage(
                                                window_hub::HubIncoming::DragHover {
                                                    active: true,
                                                    drop_local_x: lx,
                                                    title: transfer_tab.title.clone(),
                                                },
                                            ));
                                        }
                                    } else if self_hovered {
                                        self_hovered = false;
                                        last_self_q = i32::MIN;
                                        last_self_local_x = None;
                                        if let Some(ref g) = ghost {
                                            g.set_alpha(236);
                                        }
                                        let _ = p_drag.send_event(BrowserEvent::HubMessage(
                                            window_hub::HubIncoming::DragHover {
                                                active: false,
                                                drop_local_x: 0,
                                                title: String::new(),
                                            },
                                        ));
                                    }
                                }
                            }
                        }
                    }

                    if let Some(ref g) = ghost {
                        g.pump_messages();
                    }
                    std::thread::sleep(Duration::from_millis(4));
                }

                // Mouse released: instantly destroy ghost card, restore alpha & clear hover highlights
                drop(ghost);
                if single_tab {
                    window_hub::set_hwnd_drag_alpha(self_hwnd, None);
                }
                if self_hovered {
                    let _ = p_drag.send_event(BrowserEvent::HubMessage(
                        window_hub::HubIncoming::DragHover {
                            active: false,
                            drop_local_x: 0,
                            title: String::new(),
                        },
                    ));
                }
                if let Some(prev_port) = hovered_port.take() {
                    hover_tx.send(
                        prev_port,
                        window_hub::HubIncoming::DragHover {
                            active: false,
                            drop_local_x: 0,
                            title: String::new(),
                        },
                    );
                }
                hover_tx.shutdown();

                let mut merged = false;
                if let Some((rec, local_x)) = last_target {
                    merged = window_hub::send_hub_message(
                        rec.port,
                        &window_hub::HubIncoming::MergeTabs {
                            tabs: vec![transfer_tab],
                            drop_local_x: local_x,
                        },
                    );
                }

                let self_redock_local_x = if !merged && !single_tab {
                    last_self_local_x
                } else {
                    None
                };
                let detach_pos = if !merged && !single_tab && self_redock_local_x.is_none() {
                    Some(last_pos)
                } else {
                    None
                };
                let _ = p_drag.send_event(BrowserEvent::TabDragFinished {
                    tab_id,
                    merged_into_other: merged,
                    self_redock_local_x,
                    detach_pos,
                });
            });
        }
        "detach_tab" => {
            let id = msg
                .get("id")
                .and_then(|v| v.as_u64())
                .unwrap_or(state.active_tab_id);
            let sx = msg.get("screen_x").and_then(|v| v.as_f64());
            let sy = msg.get("screen_y").and_then(|v| v.as_f64());
            if state.detach_tab(window, proxy, id, sx, sy) {
                state.sync_webview_bounds_and_visibility(window, chrome_webview);
                state.push_state(chrome_webview);
                state.push_toast(chrome_webview, "Onglet détaché dans une nouvelle fenêtre");
            }
        }
        "reorder_tab" => {
            if let (Some(from_id), Some(to_id)) = (
                msg.get("from_id").and_then(|v| v.as_u64()),
                msg.get("to_id").and_then(|v| v.as_u64()),
            ) {
                state.reorder_tab(from_id, to_id);
                state.push_state(chrome_webview);
            }
        }
        "apply_tab_order" => {
            if let Some(arr) = msg.get("ids").and_then(|v| v.as_array()) {
                let ids: Vec<u64> = arr.iter().filter_map(|v| v.as_u64()).collect();
                state.apply_tab_order(&ids);
                state.push_state(chrome_webview);
            }
        }
        "reopen_closed_url" => {
            if let Some(url) = msg.get("url").and_then(|v| v.as_str()) {
                if let Some(pos) = state.closed_tabs.iter().position(|c| c.url == url) {
                    state.closed_tabs.remove(pos);
                }
                state.create_tab(window, proxy, Some(url.to_string()), false);
                state.sync_webview_bounds_and_visibility(window, chrome_webview);
                state.push_state(chrome_webview);
            }
        }
        "hibernate_tab" => {
            if let Some(id) = msg.get("id").and_then(|v| v.as_u64()) {
                if state.hibernate_tab(id) {
                    state.push_state(chrome_webview);
                    state.push_toast(chrome_webview, "Onglet mis en veille (RAM libérée)");
                }
            }
        }
        "hibernate_inactive" => {
            let count = state.hibernate_all_inactive();
            // Keep visible UI shell & active tab in Normal GPU memory so they NEVER flash blank white!
            for tab in &state.tabs {
                if tab.id != state.active_tab_id {
                    if let Some(ref wv) = tab.webview {
                        let _ = wv.set_memory_usage_level(MemoryUsageLevel::Low);
                    }
                }
            }
            trim_rust_memory();
            state.push_state(chrome_webview);
            if count > 0 {
                state.push_toast(
                    chrome_webview,
                    &format!("{} onglet(s) mis en veille + RAM compressée", count),
                );
            } else {
                state.push_toast(chrome_webview, "Mémoire compressée au minimum");
            }
        }
        "close_other_tabs" => {
            let id = msg
                .get("id")
                .and_then(|v| v.as_u64())
                .unwrap_or(state.active_tab_id);
            state.close_other_tabs(id);
            state.sync_webview_bounds_and_visibility(window, chrome_webview);
            state.push_state(chrome_webview);
        }
        "clear_browsing_data" => {
            state.storage.clear_history();
            state.storage.clear_downloads();
            state.storage.last_session_urls.clear();
            state.storage.save();
            state.closed_tabs.clear();
            let _ = chrome_webview.clear_all_browsing_data();
            state.push_state(chrome_webview);
            state.push_toast(
                chrome_webview,
                "Données de navigation, cache et cookies effacés",
            );
        }
        "open_default_apps" => {
            let mut cmd = Command::new("cmd");
            cmd.args(["/C", "start", "", "ms-settings:defaultapps"]);
            #[cfg(target_os = "windows")]
            cmd.creation_flags(CREATE_NO_WINDOW);
            let _ = cmd.spawn();
            state.push_toast(chrome_webview, "Paramètres Windows Applications par défaut ouverts");
        }
        "open_download_dir" => {
            let dir = state.config.download_dir.clone();
            let _ = std::fs::create_dir_all(&dir);
            let _ = Command::new("explorer").arg(&dir).spawn();
        }
        "complete_onboarding" => {
            state.config.onboarding_completed = true;
            state.config.save();
            state.navigate_active_tab(window, proxy, "ferrum://newtab");
            state.sync_webview_bounds_and_visibility(window, chrome_webview);
            state.push_state(chrome_webview);
            state.focus_omnibox_if_newtab(chrome_webview);
            state.push_toast(chrome_webview, "Bienvenue sur Ferrum !");
        }
        "detect_browsers" => {
            state.detected_browsers = importer::detect_browsers();
            state.push_state(chrome_webview);
            state.push_toast(
                chrome_webview,
                &format!("{} navigateur(s) détecté(s)", state.detected_browsers.len()),
            );
        }
        "import_bookmarks_html" => {
            if let Some(file) = rfd::FileDialog::new()
                .add_filter("Favoris HTML", &["html", "htm"])
                .pick_file()
            {
                if let Ok(content) = std::fs::read_to_string(&file) {
                    let count = importer::import_bookmarks_html(&content, &mut state.storage);
                    state.push_state(chrome_webview);
                    state.push_toast(
                        chrome_webview,
                        &format!("{} favori(s) importé(s) depuis le fichier HTML", count),
                    );
                }
            }
        }
        "import_browser_data" => {
            let browser_id = msg.get("browser_id").and_then(|v| v.as_str()).unwrap_or("");
            let do_bm = msg.get("bookmarks").and_then(|v| v.as_bool()).unwrap_or(true);
            let do_hist = msg.get("history").and_then(|v| v.as_bool()).unwrap_or(true);
            let do_ext = msg.get("extensions").and_then(|v| v.as_bool()).unwrap_or(true);

            match importer::import_from_browser(
                browser_id,
                do_bm,
                do_hist,
                do_ext,
                &mut state.storage,
                &mut state.extensions,
            ) {
                Ok(summary) => {
                    if summary.extensions_added > 0 {
                        state.extensions_dirty = true;
                        state.extensions.apply_bridge_to_all_active(&state.ext_bridge);
                        let p_sync = proxy.clone();
                        for ext in &state.extensions.extensions {
                            if !ext.builtin && ext.enabled && ext.runtime_id.is_empty() {
                                let folder = state.extensions.active_folder_for(&ext.id);
                                if folder.join("manifest.json").exists() {
                                    let p2 = p_sync.clone();
                                    native_ext::add_native_extension(
                                        chrome_webview,
                                        &folder,
                                        move |r| {
                                            if let Ok(info) = r {
                                                let _ = p2.send_event(
                                                    BrowserEvent::NativeExtensionsSynced(vec![info]),
                                                );
                                            }
                                        },
                                    );
                                }
                            }
                        }
                    }
                    state.push_state(chrome_webview);
                    if let Ok(sum_json) = serde_json::to_string(&summary) {
                        let _ = chrome_webview.evaluate_script(&format!(
                            "window.__ferrumImportResult && window.__ferrumImportResult({});",
                            sum_json
                        ));
                    }
                    state.push_toast(
                        chrome_webview,
                        &format!(
                            "Importé depuis {} : {} favori(s), {} historique, {} extension(s)",
                            summary.browser_name,
                            summary.bookmarks_added,
                            summary.history_added,
                            summary.extensions_added
                        ),
                    );
                }
                Err(e) => state.push_toast(chrome_webview, &e),
            }
        }
        "reset_settings" => {
            let keep_name = state.config.profile_name.clone();
            let keep_email = state.config.profile_email.clone();
            let keep_avatar = state.config.profile_avatar_data_url.clone();
            state.config = BrowserConfig::default();
            state.config.onboarding_completed = true;
            state.config.profile_name = keep_name;
            state.config.profile_email = keep_email;
            state.config.profile_avatar_data_url = keep_avatar;
            *state.adblock_flag.write().unwrap() = state.config.adblock_enabled;
            *state.block_popups_flag.write().unwrap() = state.config.block_popups;
            *state.download_dir_shared.write().unwrap() = PathBuf::from(&state.config.download_dir);
            state.extensions.set_enabled("ferrum-adblock", state.config.adblock_enabled);
            state.config.save();
            state.push_state(chrome_webview);
            state.push_toast(chrome_webview, "Paramètres réinitialisés par défaut");
        }
        "new_tab" => {
            let url = msg.get("url").and_then(|v| v.as_str()).map(|s| s.to_string());
            let incog = msg.get("incognito").and_then(|v| v.as_bool()).unwrap_or(false);
            state.create_tab(window, proxy, url, incog);
            state.sync_webview_bounds_and_visibility(window, chrome_webview);
            state.push_state(chrome_webview);
            state.focus_omnibox_if_newtab(chrome_webview);
        }
        "close_tab" => {
            if let Some(id) = msg.get("id").and_then(|v| v.as_u64()) {
                if state.tabs.len() <= 1 && state.has_active_downloads() {
                    state.request_close_browser(window, chrome_webview, proxy, control_flow, true);
                    return;
                }
                if state.close_tab(window, proxy, id) {
                    state.enter_standby_or_exit(window, chrome_webview, proxy, control_flow);
                    return;
                }
                state.sync_webview_bounds_and_visibility(window, chrome_webview);
                trim_rust_memory();
                state.push_state(chrome_webview);
                state.focus_omnibox_if_newtab(chrome_webview);
            }
        }
        "switch_tab" => {
            if let Some(id) = msg.get("id").and_then(|v| v.as_u64()) {
                state.switch_to_tab(window, proxy, id);
                state.sync_webview_bounds_and_visibility(window, chrome_webview);
                state.push_state(chrome_webview);
                state.focus_omnibox_if_newtab(chrome_webview);
            }
        }
        "pin_tab" => {
            if let Some(id) = msg.get("id").and_then(|v| v.as_u64()) {
                if let Some(tab) = state.tabs.iter_mut().find(|t| t.id == id) {
                    tab.is_pinned = !tab.is_pinned;
                }
                state.tabs.sort_by_key(|t| !t.is_pinned);
                state.push_state(chrome_webview);
            }
        }
        "duplicate_tab" => {
            if let Some(id) = msg.get("id").and_then(|v| v.as_u64()) {
                if let Some(tab) = state.tabs.iter().find(|t| t.id == id) {
                    let u = tab.url.clone();
                    let incog = tab.is_incognito;
                    state.create_tab(window, proxy, Some(u), incog);
                    state.sync_webview_bounds_and_visibility(window, chrome_webview);
                    state.push_state(chrome_webview);
                }
            }
        }
        "reopen_tab" => {
            if !state.closed_tabs.is_empty() {
                let closed = state.closed_tabs.remove(0);
                state.create_tab(window, proxy, Some(closed.url), false);
                state.sync_webview_bounds_and_visibility(window, chrome_webview);
                state.push_state(chrome_webview);
            }
        }
        "navigate" => {
            let input = msg.get("input").and_then(|v| v.as_str()).unwrap_or("");
            state.navigate_active_tab(window, proxy, input);
            state.sync_webview_bounds_and_visibility(window, chrome_webview);
            state.push_state(chrome_webview);
        }
        "back" => {
            let mut restored_from_internal = false;
            if let Some(tab) = state.active_tab_mut() {
                if tab.url.starts_with("ferrum://") {
                    if let Some(prev_url) = tab.prev_web_url.take() {
                        let prev_title = tab
                            .prev_web_title
                            .take()
                            .unwrap_or_else(|| prev_url.clone());
                        tab.forward_internal_url = Some(tab.url.clone());
                        tab.url = prev_url;
                        tab.title = prev_title;
                        tab.is_loading = false;
                        restored_from_internal = true;
                    }
                } else if let Some(ref wv) = tab.webview {
                    let _ = wv.evaluate_script("window.history.back();");
                }
            }
            if restored_from_internal {
                state.sync_webview_bounds_and_visibility(window, chrome_webview);
                state.push_state(chrome_webview);
            }
        }
        "forward" => {
            let mut restored_internal = false;
            if let Some(tab) = state.active_tab_mut() {
                if !tab.url.starts_with("ferrum://") {
                    if let Some(fwd_internal) = tab.forward_internal_url.take() {
                        tab.prev_web_url = Some(tab.url.clone());
                        tab.prev_web_title = Some(tab.title.clone());
                        tab.title = BrowserState::internal_title(&fwd_internal);
                        tab.url = fwd_internal;
                        tab.is_loading = false;
                        restored_internal = true;
                    } else if let Some(ref wv) = tab.webview {
                        let _ = wv.evaluate_script("window.history.forward();");
                    }
                }
            }
            if restored_internal {
                state.sync_webview_bounds_and_visibility(window, chrome_webview);
                state.push_state(chrome_webview);
            }
        }
        "reload" => {
            if let Some(tab) = state.active_tab_mut() {
                let loading = tab.is_loading;
                if let Some(ref wv) = tab.webview {
                    if loading {
                        let _ = wv.evaluate_script("window.stop();");
                        tab.is_loading = false;
                    } else {
                        let _ = wv.evaluate_script("window.location.reload();");
                    }
                }
            }
            state.push_state(chrome_webview);
        }
        "home" => {
            state.navigate_active_tab(window, proxy, "ferrum://newtab");
            state.sync_webview_bounds_and_visibility(window, chrome_webview);
            state.push_state(chrome_webview);
            state.focus_omnibox_if_newtab(chrome_webview);
        }
        "zoom" => {
            let delta = msg.get("delta").and_then(|v| v.as_f64()).unwrap_or(0.0);
            if let Some(tab) = state.active_tab_mut() {
                if delta == 0.0 {
                    tab.zoom = 1.0;
                } else {
                    tab.zoom = (tab.zoom + delta).clamp(0.5, 2.5);
                }
                if let Some(ref wv) = tab.webview {
                    let _ = wv.zoom(tab.zoom);
                }
            }
            state.push_state(chrome_webview);
        }
        "find_in_page" => {
            let query = msg.get("query").and_then(|v| v.as_str()).unwrap_or("");
            let backward = msg.get("backward").and_then(|v| v.as_bool()).unwrap_or(false);
            if let Some(tab) = state.active_tab() {
                if let Some(ref wv) = tab.webview {
                    if let Ok(q_json) = serde_json::to_string(query) {
                        let js = format!(
                            "window.__ferrumFind && window.__ferrumFind({}, {});",
                            q_json, backward
                        );
                        let _ = wv.evaluate_script(&js);
                    }
                }
            }
        }
        "toggle_reader" => {
            if let Some(tab) = state.active_tab() {
                if let Some(ref wv) = tab.webview {
                    let _ = wv.evaluate_script(
                        "window.__ferrumToggleReader && window.__ferrumToggleReader();",
                    );
                }
            }
        }
        "translate_page" => {
            let lang = msg.get("lang").and_then(|v| v.as_str()).unwrap_or("fr");
            if let Some(tab) = state.active_tab() {
                if let Some(ref wv) = tab.webview {
                    if let Ok(lang_json) = serde_json::to_string(lang) {
                        let js = format!(
                            "window.__ferrumTranslatePage && window.__ferrumTranslatePage({});",
                            lang_json
                        );
                        let _ = wv.evaluate_script(&js);
                    }
                }
            }
        }
        "restore_translation" => {
            if let Some(tab) = state.active_tab() {
                if let Some(ref wv) = tab.webview {
                    let _ = wv.evaluate_script(
                        "window.__ferrumRestoreOriginal && window.__ferrumRestoreOriginal();",
                    );
                }
            }
        }
        "open_devtools" => {
            // Open docked in-page inspector directly on the same page (never opens another window!)
            if let Some(tab) = state.active_tab() {
                if let Some(ref wv) = tab.webview {
                    let _ = wv.evaluate_script(
                        "window.__ferrumToggleInspector && window.__ferrumToggleInspector();",
                    );
                } else {
                    chrome_webview.open_devtools();
                }
            }
        }
        "switch_tab_index" => {
            if let Some(idx) = msg.get("index").and_then(|v| v.as_u64()) {
                let i = (idx as usize).saturating_sub(1);
                if let Some(target_id) = state.tabs.get(i).map(|t| t.id) {
                    state.switch_to_tab(window, proxy, target_id);
                    state.sync_webview_bounds_and_visibility(window, chrome_webview);
                    state.push_state(chrome_webview);
                    state.focus_omnibox_if_newtab(chrome_webview);
                }
            }
        }
        "cycle_tab" => {
            let back = msg.get("backward").and_then(|v| v.as_bool()).unwrap_or(false);
            if state.tabs.len() > 1 {
                if let Some(pos) = state.tabs.iter().position(|t| t.id == state.active_tab_id) {
                    let len = state.tabs.len();
                    let next_idx = if back { (pos + len - 1) % len } else { (pos + 1) % len };
                    let next_id = state.tabs[next_idx].id;
                    state.switch_to_tab(window, proxy, next_id);
                    state.sync_webview_bounds_and_visibility(window, chrome_webview);
                    state.push_state(chrome_webview);
                    state.focus_omnibox_if_newtab(chrome_webview);
                }
            }
        }
        "print_page" => {
            if let Some(tab) = state.active_tab() {
                if let Some(ref wv) = tab.webview {
                    let _ = wv.evaluate_script("window.print();");
                }
            }
        }
        "omnibox_query" => {
            let query = msg
                .get("query")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            if query.is_empty() {
                return;
            }
            let lang = state.config.google_language.clone();
            let safe = state.config.google_safe_search;
            let use_google = state.config.google_suggestions;
            let ql = query.to_lowercase();

            let mut local_matches: Vec<OmniboxSuggestion> = Vec::new();
            for bm in &state.storage.bookmarks {
                if bm.title.to_lowercase().contains(&ql) || bm.url.to_lowercase().contains(&ql) {
                    local_matches.push(OmniboxSuggestion {
                        kind: "bookmark".to_string(),
                        text: bm.title.clone(),
                        url: bm.url.clone(),
                        subtitle: bm.url.clone(),
                    });
                    if local_matches.len() >= 2 {
                        break;
                    }
                }
            }
            for h in &state.storage.history {
                if (h.title.to_lowercase().contains(&ql) || h.url.to_lowercase().contains(&ql))
                    && !local_matches.iter().any(|m| m.url == h.url)
                {
                    local_matches.push(OmniboxSuggestion {
                        kind: "history".to_string(),
                        text: h.title.clone(),
                        url: h.url.clone(),
                        subtitle: h.url.clone(),
                    });
                    if local_matches.len() >= 4 {
                        break;
                    }
                }
            }

            let p = proxy.clone();
            std::thread::spawn(move || {
                let mut combined = Vec::new();
                let resolved = resolve_omnibox_input(&query, &lang, safe);
                let is_direct_url = !resolved.starts_with("https://www.google.com/search?");
                combined.push(OmniboxSuggestion {
                    kind: if is_direct_url { "url" } else { "google" }.to_string(),
                    text: query.clone(),
                    url: resolved,
                    subtitle: if is_direct_url {
                        "Accéder directement".to_string()
                    } else {
                        "Rechercher sur Google".to_string()
                    },
                });
                combined.extend(local_matches);

                if use_google && !is_direct_url {
                    for s in fetch_google_suggestions(&query, &lang) {
                        if !s.eq_ignore_ascii_case(&query) {
                            combined.push(OmniboxSuggestion {
                                kind: "google".to_string(),
                                text: s.clone(),
                                url: build_google_search_url(&s, &lang, safe),
                                subtitle: "Suggestion Google".to_string(),
                            });
                        }
                    }
                }
                combined.truncate(8);
                let _ = p.send_event(BrowserEvent::SuggestionsReady(combined));
            });
        }
        "toggle_bookmark" => {
            if let Some(tab) = state.active_tab() {
                let title = tab.title.clone();
                let url = tab.url.clone();
                let added = state.storage.toggle_bookmark(title, url);
                state.push_state(chrome_webview);
                state.push_toast(
                    chrome_webview,
                    if added {
                        "Ajouté aux favoris"
                    } else {
                        "Retiré des favoris"
                    },
                );
            }
        }
        "add_bookmark" => {
            let title = msg.get("title").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let url = msg.get("url").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let folder = msg.get("folder").and_then(|v| v.as_str()).unwrap_or("Barre").to_string();
            let on_bar = msg.get("on_bar").and_then(|v| v.as_bool()).unwrap_or(true);
            state.storage.add_bookmark(title, url, folder, on_bar);
            state.push_state(chrome_webview);
            state.push_toast(chrome_webview, "Favori ajouté");
        }
        "update_bookmark" => {
            let id = msg.get("id").and_then(|v| v.as_str()).unwrap_or("");
            let title = msg.get("title").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let url = msg.get("url").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let on_bar = msg.get("on_bar").and_then(|v| v.as_bool()).unwrap_or(true);
            if state.storage.update_bookmark(id, title, url, on_bar) {
                state.push_state(chrome_webview);
                state.push_toast(chrome_webview, "Favori renommé / mis à jour");
            }
        }
        "delete_bookmark" => {
            if let Some(id) = msg.get("id").and_then(|v| v.as_str()) {
                state.storage.delete_bookmark(id);
                state.push_state(chrome_webview);
                state.push_toast(chrome_webview, "Favori supprimé");
            }
        }
        "apply_bookmark_order" => {
            if let Some(ensure_id) = msg.get("ensure_on_bar_id").and_then(|v| v.as_str()) {
                if let Some(bm) = state.storage.bookmarks.iter_mut().find(|b| b.id == ensure_id) {
                    bm.on_bar = true;
                }
            }
            if let Some(arr) = msg.get("ids").and_then(|v| v.as_array()) {
                let ids: Vec<String> = arr
                    .iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                    .collect();
                state.storage.apply_bookmark_order(&ids);
                state.push_state(chrome_webview);
            }
        }
        "delete_history" => {
            if let Some(id) = msg.get("id").and_then(|v| v.as_str()) {
                state.storage.delete_history_item(id);
                state.push_state(chrome_webview);
            }
        }
        "clear_history" => {
            state.storage.clear_history();
            state.push_state(chrome_webview);
        }
        "open_download" => {
            if let Some(p) = msg.get("path").and_then(|v| v.as_str()) {
                if std::path::Path::new(p).exists() {
                    let mut cmd = Command::new("cmd");
                    cmd.args(["/C", "start", "", p]);
                    #[cfg(target_os = "windows")]
                    cmd.creation_flags(CREATE_NO_WINDOW);
                    let _ = cmd.spawn();
                } else {
                    state.push_toast(chrome_webview, "Ce fichier a été déplacé ou supprimé");
                }
            }
        }
        "reveal_download" => {
            if let Some(p) = msg.get("path").and_then(|v| v.as_str()) {
                let target = std::path::Path::new(p);
                if target.exists() {
                    let _ = Command::new("explorer").arg(format!("/select,{}", p)).spawn();
                } else if let Some(parent) = target.parent() {
                    let _ = Command::new("explorer").arg(parent).spawn();
                }
            }
        }
        "retry_download" => {
            if let Some(url) = msg.get("url").and_then(|v| v.as_str()) {
                if url.starts_with("http://") || url.starts_with("https://") {
                    if let Some(tab) = state.active_tab() {
                        if let Some(ref wv) = tab.webview {
                            let _ = wv.load_url(url);
                        } else {
                            state.create_tab(window, proxy, Some(url.to_string()), false);
                            state.sync_webview_bounds_and_visibility(window, chrome_webview);
                        }
                    }
                    state.push_state(chrome_webview);
                }
            }
        }
        "pause_download" => {
            if let Some(id) = msg.get("id").and_then(|v| v.as_str()) {
                #[cfg(target_os = "windows")]
                if native_ext::pause_download(id) {
                    state.push_toast(chrome_webview, "Téléchargement mis en pause");
                }
            }
        }
        "resume_download" => {
            if let Some(id) = msg.get("id").and_then(|v| v.as_str()) {
                #[cfg(target_os = "windows")]
                let ok = native_ext::resume_download(id);
                #[cfg(not(target_os = "windows"))]
                let ok = false;
                if ok {
                    state.push_toast(chrome_webview, "Reprise du téléchargement...");
                } else if let Some(url) = state
                    .storage
                    .downloads
                    .iter()
                    .find(|d| d.id == id)
                    .map(|d| d.url.clone())
                {
                    if url.starts_with("http://") || url.starts_with("https://") {
                        state.create_tab(window, proxy, Some(url), false);
                        state.sync_webview_bounds_and_visibility(window, chrome_webview);
                        state.push_state(chrome_webview);
                    }
                }
            }
        }
        "cancel_download" => {
            if let Some(id) = msg.get("id").and_then(|v| v.as_str()) {
                #[cfg(target_os = "windows")]
                let _ = native_ext::cancel_download(id);
                if let Some(fname) = state.storage.mark_download_canceled(id) {
                    state.push_state(chrome_webview);
                    state.push_toast(chrome_webview, &format!("Annulé : {}", fname));
                }
            }
        }
        "pause_all_downloads" => {
            #[cfg(target_os = "windows")]
            {
                let n = native_ext::pause_all_downloads();
                if n > 0 {
                    state.push_toast(chrome_webview, &format!("{} téléchargement(s) en pause", n));
                }
            }
        }
        "resume_all_downloads" => {
            #[cfg(target_os = "windows")]
            {
                let n = native_ext::resume_all_downloads();
                if n > 0 {
                    state.push_toast(chrome_webview, &format!("{} téléchargement(s) repris", n));
                }
            }
        }
        "remove_download" => {
            if let Some(id) = msg.get("id").and_then(|v| v.as_str()) {
                #[cfg(target_os = "windows")]
                let _ = native_ext::cancel_download(id);
                state.storage.remove_download(id);
                state.push_state(chrome_webview);
            }
        }
        "clear_finished_downloads" => {
            state.storage.clear_finished_downloads();
            state.push_state(chrome_webview);
            state.push_toast(chrome_webview, "Téléchargements terminés effacés");
        }
        "clear_downloads" => {
            #[cfg(target_os = "windows")]
            native_ext::cancel_all_downloads();
            state.storage.clear_downloads();
            state.push_state(chrome_webview);
        }
        "add_shortcut" => {
            let title = msg.get("title").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let url = msg.get("url").and_then(|v| v.as_str()).unwrap_or("").to_string();
            state.storage.add_shortcut(title, url);
            state.push_state(chrome_webview);
            state.push_toast(chrome_webview, "Raccourci ajouté");
        }
        "update_shortcut" => {
            let id = msg.get("id").and_then(|v| v.as_str()).unwrap_or("");
            let title = msg.get("title").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let url = msg.get("url").and_then(|v| v.as_str()).unwrap_or("").to_string();
            if state.storage.update_shortcut(id, title, url) {
                state.push_state(chrome_webview);
                state.push_toast(chrome_webview, "Raccourci renommé / mis à jour");
            }
        }
        "delete_shortcut" => {
            if let Some(id) = msg.get("id").and_then(|v| v.as_str()) {
                state.storage.delete_shortcut(id);
                state.push_state(chrome_webview);
            }
        }
        "save_notes" => {
            if let Some(text) = msg.get("text").and_then(|v| v.as_str()) {
                state.storage.quick_notes = text.to_string();
                state.storage.save();
            }
        }
        // ================= PASSWORD VAULT =================
        "vault_unlock" => {
            let pass = msg.get("passphrase").and_then(|v| v.as_str()).unwrap_or("");
            match state.vault.unlock(pass) {
                Ok(_) => {
                    if let Some(tab) = state.active_tab() {
                        let tab_id = tab.id;
                        let url = tab.url.clone();
                        state.provide_credentials_to_tab(tab_id, &url);
                    }
                    state.push_state(chrome_webview);
                    state.push_toast(chrome_webview, "Coffre déverrouillé (AES-256-GCM)");
                }
                Err(e) => state.push_toast(chrome_webview, &e),
            }
        }
        "vault_lock" => {
            state.vault.lock();
            state.push_state(chrome_webview);
            state.push_toast(chrome_webview, "Coffre verrouillé — 0 mot de passe en mémoire");
        }
        "vault_set_master" => {
            let pass = msg.get("passphrase").and_then(|v| v.as_str()).unwrap_or("");
            match state.vault.set_master_password(pass) {
                Ok(_) => {
                    state.push_state(chrome_webview);
                    state.push_toast(
                        chrome_webview,
                        "Protection Anti-Piratage activée ! Clé disque supprimée.",
                    );
                }
                Err(e) => state.push_toast(chrome_webview, &e),
            }
        }
        "vault_remove_master" => match state.vault.remove_master_password() {
            Ok(_) => {
                state.push_state(chrome_webview);
                state.push_toast(
                    chrome_webview,
                    "Mot de passe maître désactivé (protection Windows DPAPI active)",
                );
            }
            Err(e) => state.push_toast(chrome_webview, &e),
        },
        "save_credential" => {
            if state.vault.is_locked() {
                state.push_toast(
                    chrome_webview,
                    "Déverrouille d'abord ton coffre dans Mots de passe pour sauvegarder",
                );
                return;
            }
            let url = msg.get("url").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let username = msg.get("username").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let password = msg.get("password").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let notes = msg.get("notes").and_then(|v| v.as_str()).unwrap_or("").to_string();
            if state.vault.upsert(url.clone(), username, password, notes).is_some() {
                let active_id = state.active_tab_id;
                state.provide_credentials_to_tab(active_id, &url);
                state.push_state(chrome_webview);
                state.push_toast(chrome_webview, "Identifiants enregistrés et chiffrés (AES-256)");
            }
        }
        "update_credential" => {
            let id = msg.get("id").and_then(|v| v.as_str()).unwrap_or("");
            let url = msg.get("url").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let username = msg.get("username").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let password = msg.get("password").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let notes = msg.get("notes").and_then(|v| v.as_str()).unwrap_or("").to_string();
            state.vault.update_by_id(id, url, username, password, notes);
            state.push_state(chrome_webview);
            state.push_toast(chrome_webview, "Identifiant mis à jour");
        }
        "delete_credential" => {
            if let Some(id) = msg.get("id").and_then(|v| v.as_str()) {
                state.vault.delete(id);
                state.push_state(chrome_webview);
                state.push_toast(chrome_webview, "Identifiant supprimé");
            }
        }
        "never_save_domain" => {
            if let Some(url) = msg.get("url").and_then(|v| v.as_str()) {
                state.vault.add_never_save(url);
                state.push_state(chrome_webview);
            }
        }
        "remove_never_save" => {
            if let Some(domain) = msg.get("domain").and_then(|v| v.as_str()) {
                state.vault.remove_never_save(domain);
                state.push_state(chrome_webview);
            }
        }
        "autofill_credential" => {
            if let Some(id) = msg.get("id").and_then(|v| v.as_str()) {
                if let Some(cred) = state.vault.list_all().iter().find(|c| c.id == id).cloned() {
                    if let Some(tab) = state.active_tab() {
                        if let Some(ref wv) = tab.webview {
                            let u = serde_json::to_string(&cred.username).unwrap_or_default();
                            let p = serde_json::to_string(&cred.password).unwrap_or_default();
                            let cid = serde_json::to_string(&cred.id).unwrap_or_default();
                            let js = format!(
                                "window.__ferrumFillCredential && window.__ferrumFillCredential({}, {}, {});",
                                u, p, cid
                            );
                            let _ = wv.evaluate_script(&js);
                        }
                    }
                    state.vault.mark_used(&cred.id);
                    state.push_state(chrome_webview);
                }
            }
        }
        "generate_password" => {
            let len = msg.get("length").and_then(|v| v.as_u64()).unwrap_or(18) as usize;
            let symbols = msg.get("symbols").and_then(|v| v.as_bool()).unwrap_or(true);
            let numbers = msg.get("numbers").and_then(|v| v.as_bool()).unwrap_or(true);
            let pw = PasswordVault::generate_password(len, symbols, numbers);
            if let Ok(pw_json) = serde_json::to_string(&pw) {
                let _ = chrome_webview.evaluate_script(&format!(
                    "window.__ferrumGeneratedPassword && window.__ferrumGeneratedPassword({});",
                    pw_json
                ));
            }
        }
        "import_passwords_csv" => {
            if let Some(file) = rfd::FileDialog::new()
                .add_filter("Fichier CSV Chrome", &["csv"])
                .pick_file()
            {
                if let Ok(content) = std::fs::read_to_string(&file) {
                    let count = state.vault.import_csv(&content);
                    state.push_state(chrome_webview);
                    state.push_toast(
                        chrome_webview,
                        &format!("{} mot(s) de passe importé(s) et chiffré(s)", count),
                    );
                }
            }
        }
        "export_passwords_csv" => {
            if let Some(file) = rfd::FileDialog::new()
                .set_file_name("ferrum-passwords.csv")
                .add_filter("CSV", &["csv"])
                .save_file()
            {
                let csv = state.vault.export_csv();
                if std::fs::write(&file, csv).is_ok() {
                    state.push_toast(chrome_webview, "Export CSV terminé");
                }
            }
        }
        // ================= EXTENSIONS =================
        "toggle_extension" => {
            if let Some(id) = msg.get("id").and_then(|v| v.as_str()) {
                let runtime_id_before = state
                    .extensions
                    .extensions
                    .iter()
                    .find(|e| e.id == id)
                    .map(|e| (e.builtin, e.runtime_id.clone()));

                if let Some(enabled) = state.extensions.toggle(id) {
                    if id == "ferrum-adblock" {
                        state.config.adblock_enabled = enabled;
                        *state.adblock_flag.write().unwrap() = enabled;
                        state.config.save();
                    }

                    if let Some((is_builtin, rt_id)) = runtime_id_before {
                        if is_builtin {
                            if let Some(script) = state.extensions.build_live_toggle_script(id) {
                                if let Some(tab) = state.active_tab() {
                                    if let Some(ref wv) = tab.webview {
                                        let _ = wv.evaluate_script(&script);
                                    }
                                }
                            }
                        } else if enabled {
                            // ALWAYS prepare an integrity-verified unlocked folder before enabling in WebView2!
                            if let Some(dir) = state
                                .extensions
                                .prepare_runtime_folder_with_bridge(id, &state.ext_bridge, false)
                            {
                                let p_ready = proxy.clone();
                                let id_c = id.to_string();
                                native_ext::ensure_native_extension_enabled(
                                    chrome_webview,
                                    &rt_id,
                                    &dir,
                                    move |res| {
                                        let _ = p_ready.send_event(
                                            BrowserEvent::NativeExtensionReady(id_c, res),
                                        );
                                    },
                                );
                            }
                        } else {
                            if !rt_id.is_empty() {
                                state.active_native_runtime_ids.remove(&rt_id);
                                native_ext::set_native_extension_enabled(
                                    chrome_webview,
                                    &rt_id,
                                    false,
                                );
                            }
                            if state.popup_ext_id.as_deref() == Some(id) {
                                state.close_extension_popup();
                            }
                        }
                    }

                    state.sync_webview_bounds_and_visibility(window, chrome_webview);
                    state.push_state(chrome_webview);
                    state.push_toast(
                        chrome_webview,
                        if enabled {
                            "Extension activée"
                        } else {
                            "Extension désactivée"
                        },
                    );
                }
            }
        }
        "repair_youtube_playback" => {
            let disabled = state.extensions.resolve_adblock_conflicts();
            for (eid, rt_id, _) in &disabled {
                if eid == "ferrum-adblock" {
                    state.config.adblock_enabled = false;
                    *state.adblock_flag.write().unwrap() = false;
                    state.config.save();
                } else if !rt_id.is_empty() {
                    state.active_native_runtime_ids.remove(rt_id);
                    native_ext::set_native_extension_enabled(chrome_webview, rt_id, false);
                }
                if state.popup_ext_id.as_deref() == Some(eid.as_str()) {
                    state.close_extension_popup();
                }
            }
            // Purge stale YouTube CacheStorage / ServiceWorker / SessionStorage on all open YouTube tabs & reload
            // (preserves Google login cookies and saved passwords!).
            let yt_reset_js = r#"(async()=>{try{if(navigator.serviceWorker&&navigator.serviceWorker.getRegistrations){const regs=await navigator.serviceWorker.getRegistrations();for(const r of regs){try{await r.unregister();}catch(_){}}}if(window.caches&&caches.keys){const ks=await caches.keys();for(const k of ks){try{await caches.delete(k);}catch(_){}}}try{sessionStorage.clear();}catch(_){}}catch(_){}setTimeout(()=>{try{location.reload();}catch(_){}},120);})();"#;
            let mut reloaded_yt = 0usize;
            for tab in &state.tabs {
                let u = tab.url.to_ascii_lowercase();
                if u.contains("youtube.com") || u.contains("youtu.be") {
                    if let Some(ref wv) = tab.webview {
                        let _ = wv.evaluate_script(yt_reset_js);
                        reloaded_yt += 1;
                    }
                }
            }
            state.sync_webview_bounds_and_visibility(window, chrome_webview);
            state.push_state(chrome_webview);
            let msg_toast = if !disabled.is_empty() {
                format!(
                    "YouTube réparé : {} bloqueur(s) en conflit désactivé(s) !",
                    disabled.len()
                )
            } else if reloaded_yt > 0 {
                "Cache YouTube nettoyé et page rechargée !".to_string()
            } else {
                "Aucun conflit de bloqueur détecté — prêt pour YouTube !".to_string()
            };
            state.push_toast(chrome_webview, &msg_toast);
        }
        "toggle_extension_pin" => {
            if let Some(id) = msg.get("id").and_then(|v| v.as_str()) {
                if let Some(pinned) = state.extensions.toggle_pin(id) {
                    state.push_state(chrome_webview);
                    state.push_toast(
                        chrome_webview,
                        if pinned {
                            "Extension épinglée dans la barre"
                        } else {
                            "Extension retirée de la barre"
                        },
                    );
                }
            }
        }
        "download_chrome_extension" => {
            let input = msg
                .get("url")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            if input.is_empty() {
                return;
            }
            let cws_id = ExtensionManager::extract_chrome_webstore_id(&input).unwrap_or_default();
            let active_tid = Some(state.active_tab_id);
            state.push_toast(chrome_webview, "Téléchargement de l'extension Chrome Web Store...");
            let p = proxy.clone();
            std::thread::spawn(move || {
                let res = ExtensionManager::download_and_unpack_cws(&input);
                let _ = p.send_event(BrowserEvent::ExtensionDownloadFinished(
                    active_tid, cws_id, res,
                ));
            });
        }
        "open_extension_popup" => {
            if let Some(id) = msg.get("id").and_then(|v| v.as_str()) {
                if let Some(popup_url) = state.extensions.popup_url_for(id) {
                    state.create_tab(window, proxy, Some(popup_url), false);
                    state.sync_webview_bounds_and_visibility(window, chrome_webview);
                    state.push_state(chrome_webview);
                }
            }
        }
        "import_chrome_extensions" => {
            match state.extensions.import_from_local_chrome() {
                Ok(count) => {
                    state.extensions_dirty = true;
                    state.extensions.apply_bridge_to_all_active(&state.ext_bridge);
                    // Load all imported active extensions LIVE into Chromium WebView2!
                    let p_sync = proxy.clone();
                    for ext in &state.extensions.extensions {
                        if !ext.builtin && ext.enabled && ext.runtime_id.is_empty() {
                            let folder = state.extensions.active_folder_for(&ext.id);
                            if folder.join("manifest.json").exists() {
                                let p2 = p_sync.clone();
                                native_ext::add_native_extension(chrome_webview, &folder, move |r| {
                                    if let Ok(info) = r {
                                        let _ = p2.send_event(BrowserEvent::NativeExtensionsSynced(vec![info]));
                                    }
                                });
                            }
                        }
                    }
                    state.push_state(chrome_webview);
                    state.push_toast(
                        chrome_webview,
                        &format!("{} extension(s) importée(s) et chargée(s) dans Chromium", count),
                    );
                }
                Err(e) => state.push_toast(chrome_webview, &e),
            }
        }
        "remove_extension" => {
            if let Some(id) = msg.get("id").and_then(|v| v.as_str()) {
                let rt_id = state
                    .extensions
                    .extensions
                    .iter()
                    .find(|e| e.id == id)
                    .map(|e| e.runtime_id.clone())
                    .unwrap_or_default();
                if state.popup_ext_id.as_deref() == Some(id) {
                    state.close_extension_popup();
                }
                if !rt_id.is_empty() {
                    native_ext::remove_native_extension(chrome_webview, &rt_id);
                }
                if state.extensions.remove(id) {
                    state.sync_webview_bounds_and_visibility(window, chrome_webview);
                    state.push_state(chrome_webview);
                    state.push_toast(chrome_webview, "Extension supprimée");
                }
            }
        }
        "install_extension_folder" => {
            let default_dir = ExtensionManager::extensions_dir();
            if let Some(folder) = rfd::FileDialog::new()
                .set_directory(default_dir)
                .pick_folder()
            {
                match state.extensions.install_from_folder(&folder) {
                    Ok(ext) => {
                        state.extensions_dirty = true;
                        let active_folder = state
                            .extensions
                            .force_sync_active_folder_with_bridge(&ext.id, &state.ext_bridge)
                            .unwrap_or_else(|| state.extensions.active_folder_for(&ext.id));
                        if active_folder.join("manifest.json").exists() {
                            let p_sync = proxy.clone();
                            native_ext::add_native_extension(
                                chrome_webview,
                                &active_folder,
                                move |r| {
                                    if let Ok(info) = r {
                                        let _ = p_sync.send_event(
                                            BrowserEvent::NativeExtensionsSynced(vec![info]),
                                        );
                                    }
                                },
                            );
                        }
                        state.push_state(chrome_webview);
                        state.push_toast(
                            chrome_webview,
                            &format!("Extension « {} » installée et chargée", ext.name),
                        );
                    }
                    Err(e) => state.push_toast(chrome_webview, &e),
                }
            }
        }
        "reload_extensions" => {
            state.extensions.reload_custom();
            let p_sync = proxy.clone();
            native_ext::query_native_extensions(chrome_webview, move |list| {
                let _ = p_sync.send_event(BrowserEvent::NativeExtensionsSynced(list));
            });
            state.push_state(chrome_webview);
            state.push_toast(chrome_webview, "Extensions rechargées");
        }
        // ================= SETTINGS =================
        "update_config" => {
            if let Some(patch) = msg.get("patch").and_then(|v| v.as_object()) {
                if let Some(v) = patch.get("theme").and_then(|v| v.as_str()) {
                    state.config.theme = v.to_string();
                    let bg = theme_bg_rgba(v);
                    window.set_background_color(Some(bg));
                    let _ = chrome_webview.set_background_color(bg);
                }
                if let Some(v) = patch.get("show_bookmarks_bar").and_then(|v| v.as_bool()) {
                    state.config.show_bookmarks_bar = v;
                }
                if let Some(v) = patch.get("adblock_enabled").and_then(|v| v.as_bool()) {
                    state.config.adblock_enabled = v;
                    *state.adblock_flag.write().unwrap() = v;
                    state.extensions.set_enabled("ferrum-adblock", v);
                    if let Some(script) = state.extensions.build_live_toggle_script("ferrum-adblock") {
                        if let Some(tab) = state.active_tab() {
                            if let Some(ref wv) = tab.webview {
                                let _ = wv.evaluate_script(&script);
                            }
                        }
                    }
                }
                if let Some(v) = patch.get("block_popups").and_then(|v| v.as_bool()) {
                    state.config.block_popups = v;
                    *state.block_popups_flag.write().unwrap() = v;
                }
                if let Some(v) = patch.get("memory_saver_minutes").and_then(|v| v.as_u64()) {
                    state.config.memory_saver_minutes = v;
                }
                if let Some(v) = patch.get("gaming_eco_mode").and_then(|v| v.as_bool()) {
                    state.config.gaming_eco_mode = v;
                    if !v {
                        set_process_eco_mode(false);
                    }
                }
                if let Some(v) = patch.get("fast_startup_boost").and_then(|v| v.as_bool()) {
                    state.config.fast_startup_boost = v;
                    sync_windows_startup_boost_registry(v);
                }
                if let Some(v) = patch.get("auto_check_updates").and_then(|v| v.as_bool()) {
                    state.config.auto_check_updates = v;
                }
                if let Some(v) = patch.get("google_safe_search").and_then(|v| v.as_bool()) {
                    state.config.google_safe_search = v;
                }
                if let Some(v) = patch.get("google_language").and_then(|v| v.as_str()) {
                    state.config.google_language = v.to_string();
                }
                if let Some(v) = patch.get("ui_language").and_then(|v| v.as_str()) {
                    state.config.ui_language = v.to_string();
                    let resolved = state.config.resolved_ui_language();
                    state.config.google_language = resolved;
                }
                if let Some(v) = patch.get("google_suggestions").and_then(|v| v.as_bool()) {
                    state.config.google_suggestions = v;
                }
                if let Some(v) = patch.get("offer_save_passwords").and_then(|v| v.as_bool()) {
                    state.config.offer_save_passwords = v;
                }
                if let Some(v) = patch.get("auto_fill_passwords").and_then(|v| v.as_bool()) {
                    state.config.auto_fill_passwords = v;
                }
                if let Some(v) = patch.get("startup_mode").and_then(|v| v.as_str()) {
                    state.config.startup_mode = v.to_string();
                }
                if let Some(v) = patch.get("startup_url").and_then(|v| v.as_str()) {
                    let trimmed = v.trim();
                    if !trimmed.is_empty() {
                        state.config.startup_url = if trimmed.starts_with("http://")
                            || trimmed.starts_with("https://")
                            || trimmed.starts_with("ferrum://")
                        {
                            trimmed.to_string()
                        } else {
                            format!("https://{}", trimmed)
                        };
                    }
                }
                if let Some(v) = patch.get("onboarding_completed").and_then(|v| v.as_bool()) {
                    state.config.onboarding_completed = v;
                }
                if let Some(v) = patch.get("default_zoom").and_then(|v| v.as_f64()) {
                    let clamped = v.clamp(0.5, 2.5);
                    state.config.default_zoom = clamped;
                    if let Some(tab) = state.active_tab_mut() {
                        tab.zoom = clamped;
                        if let Some(ref wv) = tab.webview {
                            let _ = wv.zoom(clamped);
                        }
                    }
                }
                if let Some(v) = patch.get("profile_name").and_then(|v| v.as_str()) {
                    state.config.profile_name = v.trim().to_string();
                }
                if let Some(v) = patch.get("profile_email").and_then(|v| v.as_str()) {
                    state.config.profile_email = v.trim().to_string();
                }
                if let Some(v) = patch.get("profile_avatar_data_url").and_then(|v| v.as_str()) {
                    state.config.profile_avatar_data_url = v.to_string();
                }
                let active_pid = state.active_profile_id.clone();
                if patch.contains_key("profile_name") || patch.contains_key("profile_email") {
                    let cur_name = patch
                        .get("profile_name")
                        .and_then(|v| v.as_str())
                        .unwrap_or(&state.config.profile_name)
                        .to_string();
                    let cur_email = patch
                        .get("profile_email")
                        .and_then(|v| v.as_str())
                        .unwrap_or(&state.config.profile_email)
                        .to_string();
                    let cur_color = patch
                        .get("profile_color")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string());
                    state
                        .profiles
                        .update_profile(&active_pid, cur_name, cur_email, cur_color);
                }
                state.config.save();
                state.push_state(chrome_webview);
            }
        }
        "create_profile" => {
            let name = msg
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let color = msg
                .get("color")
                .and_then(|v| v.as_str())
                .unwrap_or("#34a853")
                .to_string();
            let sign_in = msg
                .get("sign_in_google")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            let prof = state.profiles.create_profile(name, color);
            let target_url = if sign_in {
                Some("https://accounts.google.com/ServiceLogin?continue=https://www.google.com")
            } else {
                Some("ferrum://newtab")
            };
            BrowserState::spawn_new_window(target_url, false, Some(&prof.id), None, None);
            state.push_state(chrome_webview);
            state.push_toast(
                chrome_webview,
                &format!("Profil Google « {} » créé et ouvert !", prof.name),
            );
        }
        "switch_profile" => {
            if let Some(pid) = msg.get("id").and_then(|v| v.as_str()) {
                let close_current = msg
                    .get("close_current")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                if pid == state.active_profile_id {
                    state.push_toast(chrome_webview, "Tu es déjà sur ce profil");
                    return;
                }
                if state.profiles.get(pid).is_some() {
                    BrowserState::spawn_new_window(None, false, Some(pid), None, None);
                    if close_current {
                        state.save_session();
                        *control_flow = ControlFlow::Exit;
                        std::process::exit(0);
                    }
                }
            }
        }
        "delete_profile" => {
            if let Some(pid) = msg.get("id").and_then(|v| v.as_str()) {
                if pid == state.active_profile_id {
                    state.push_toast(
                        chrome_webview,
                        "Ferme d'abord la fenêtre de ce profil pour le supprimer",
                    );
                } else if state.profiles.delete_profile(pid) {
                    state.push_state(chrome_webview);
                    state.push_toast(chrome_webview, "Profil Google supprimé");
                }
            }
        }
        "pick_profile_avatar" => {
            if let Some(file) = rfd::FileDialog::new()
                .add_filter("Image", &["png", "jpg", "jpeg", "webp"])
                .pick_file()
            {
                if let Ok(bytes) = std::fs::read(&file) {
                    if bytes.len() <= 2 * 1024 * 1024 {
                        let ext = file
                            .extension()
                            .and_then(|s| s.to_str())
                            .unwrap_or("png")
                            .to_lowercase();
                        let mime = match ext.as_str() {
                            "jpg" | "jpeg" => "image/jpeg",
                            "webp" => "image/webp",
                            _ => "image/png",
                        };
                        let data_url = format!("data:{};base64,{}", mime, B64.encode(&bytes));
                        let active_pid = state.active_profile_id.clone();
                        state.profiles.set_custom_avatar(&active_pid, data_url.clone());
                        if active_pid == "default" {
                            state.config.profile_avatar_data_url = data_url;
                            state.config.save();
                        }
                        state.push_state(chrome_webview);
                        state.push_toast(chrome_webview, "Photo de profil mise à jour");
                    } else {
                        state.push_toast(chrome_webview, "Image trop lourde (max 2 Mo)");
                    }
                }
            }
        }
        "choose_download_dir" => {
            if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                state.config.download_dir = folder.to_string_lossy().to_string();
                *state.download_dir_shared.write().unwrap() = folder;
                state.config.save();
                state.push_state(chrome_webview);
                state.push_toast(chrome_webview, "Dossier de téléchargement mis à jour");
            }
        }
        "cache_favicon" => {
            if let Some(raw) = msg
                .get("host")
                .or_else(|| msg.get("url"))
                .and_then(|v| v.as_str())
            {
                state.prefetch_favicons([raw], proxy);
            }
        }
        _ => {}
    }
}

fn handle_tab_ipc(
    msg: TabIpcMessage,
    state: &mut BrowserState,
    window: &Window,
    chrome_webview: &WebView,
    proxy: &EventLoopProxy<BrowserEvent>,
) {
    match msg.kind.as_str() {
        "credential_detected" => {
            if !state.config.offer_save_passwords {
                return;
            }
            let is_incog = state
                .tabs
                .iter()
                .find(|t| t.id == msg.tab_id)
                .map(|t| t.is_incognito)
                .unwrap_or(false);
            if is_incog {
                return;
            }
            let url = msg.payload.get("url").and_then(|v| v.as_str()).unwrap_or("");
            let username = msg.payload.get("username").and_then(|v| v.as_str()).unwrap_or("");
            let password = msg.payload.get("password").and_then(|v| v.as_str()).unwrap_or("");

            if state.vault.should_prompt_save(url, username, password) {
                let prompt = json!({
                    "url": url,
                    "domain": extract_domain(url),
                    "username": username,
                    "password": password,
                });
                if let Ok(p_json) = serde_json::to_string(&prompt) {
                    let _ = chrome_webview.evaluate_script(&format!(
                        "window.__ferrumPromptSavePassword && window.__ferrumPromptSavePassword({});",
                        p_json
                    ));
                }
            }
        }
        "request_credentials" => {
            let url = msg.payload.get("url").and_then(|v| v.as_str()).unwrap_or("");
            state.provide_credentials_to_tab(msg.tab_id, url);
        }
        "credential_used" => {
            if let Some(id) = msg.payload.get("id").and_then(|v| v.as_str()) {
                state.vault.mark_used(id);
                state.push_state(chrome_webview);
            }
        }
        "ad_blocked" => {
            if let Some(tab) = state.tabs.iter_mut().find(|t| t.id == msg.tab_id) {
                tab.ads_blocked += 1;
            }
            state.config.total_ads_blocked += 1;
            if state.config.total_ads_blocked % 25 == 0 {
                state.config.save();
            }
            if msg.tab_id == state.active_tab_id {
                state.push_shield_count(chrome_webview);
            }
        }
        "page_ready" => {
            let url = msg.payload.get("url").and_then(|v| v.as_str()).unwrap_or("");
            let title = msg.payload.get("title").and_then(|v| v.as_str()).unwrap_or("");
            let mut changed = false;
            if let Some(tab) = state.tabs.iter_mut().find(|t| t.id == msg.tab_id) {
                if !tab.url.starts_with("ferrum://") {
                    if tab.is_loading {
                        tab.is_loading = false;
                        changed = true;
                    }
                    if !url.is_empty() && url.starts_with("http") && tab.url != url {
                        tab.url = url.to_string();
                        changed = true;
                    }
                    if !title.trim().is_empty() && tab.title != title {
                        tab.title = title.to_string();
                        changed = true;
                    }
                }
            }
            if changed {
                state.push_state(chrome_webview);
            }
        }
        "google_profile_detected" => {
            let is_incog = state
                .tabs
                .iter()
                .find(|t| t.id == msg.tab_id)
                .map(|t| t.is_incognito)
                .unwrap_or(false);
            if is_incog {
                return;
            }
            let name = msg.payload.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let email = msg.payload.get("email").and_then(|v| v.as_str()).unwrap_or("");
            let avatar_url = msg
                .payload
                .get("avatar_url")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let pid = state.active_profile_id.clone();
            if state
                .profiles
                .sync_google_account(&pid, name, email, avatar_url)
            {
                if pid == "default" {
                    if let Some(p) = state.profiles.get(&pid) {
                        state.config.profile_name = p.name.clone();
                        state.config.profile_email = p.email.clone();
                        if !p.avatar_url.is_empty() {
                            state.config.profile_avatar_data_url = p.avatar_url.clone();
                        }
                        state.config.save();
                    }
                }
                state.push_state(chrome_webview);
            }
        }
        "translate_batch" => {
            let req_id = msg.payload.get("req_id").and_then(|v| v.as_u64()).unwrap_or(0);
            let target_lang = msg
                .payload
                .get("target_lang")
                .and_then(|v| v.as_str())
                .unwrap_or("fr")
                .to_string();
            let texts: Vec<String> = msg
                .payload
                .get("texts")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|x| x.as_str().map(|s| s.to_string()))
                        .collect()
                })
                .unwrap_or_default();
            let tab_id = msg.tab_id;
            let p = proxy.clone();
            std::thread::spawn(move || {
                let p_chunk = p.clone();
                translate::translate_streaming(&texts, &target_lang, move |pairs| {
                    let _ = p_chunk.send_event(BrowserEvent::TranslationChunk(
                        tab_id, req_id, pairs,
                    ));
                });
                let _ = p.send_event(BrowserEvent::TranslationDone(tab_id, req_id));
            });
        }
        "dnr_blocked" => {
            let delta = msg
                .payload
                .get("delta")
                .and_then(|v| v.as_u64())
                .unwrap_or(1)
                .min(50);
            let mut dnr_total = 0u64;
            if let Some(tab) = state.tabs.iter_mut().find(|t| t.id == msg.tab_id) {
                tab.dnr_blocked_count = tab.dnr_blocked_count.saturating_add(delta);
                dnr_total = tab.dnr_blocked_count.max(tab.ads_blocked);
            }
            if msg.tab_id == state.active_tab_id {
                let resolved = state
                    .ext_bridge
                    .resolve_badges_for_tab(state.active_tab_id, dnr_total);
                if let Ok(bj) = serde_json::to_string(&resolved) {
                    let _ = chrome_webview.evaluate_script(&format!(
                        "window.__ferrumSyncBadges && window.__ferrumSyncBadges({});",
                        bj
                    ));
                }
            }
        }
        "page_pointerdown" => {
            let mut changed = false;
            let recently_opened = state
                .popup_opened_at
                .map(|t| t.elapsed() < Duration::from_millis(280))
                .unwrap_or(false);
            if !recently_opened && state.popup_floating && state.popup_webview.is_some() {
                state.close_extension_popup();
                changed = true;
            }
            if state.tab_search_open {
                state.close_tab_search();
                changed = true;
            }
            if changed {
                state.sync_webview_bounds_and_visibility(window, chrome_webview);
                state.push_state(chrome_webview);
            }
        }
        "install_cws_extension" => {
            let input = msg
                .payload
                .get("url")
                .and_then(|v| v.as_str())
                .or_else(|| msg.payload.get("ext_id").and_then(|v| v.as_str()))
                .unwrap_or("")
                .trim()
                .to_string();
            let cws_id = msg
                .payload
                .get("ext_id")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
                .or_else(|| ExtensionManager::extract_chrome_webstore_id(&input))
                .unwrap_or_default();
            if input.is_empty() && cws_id.is_empty() {
                return;
            }
            let query = if cws_id.is_empty() { input } else { cws_id.clone() };
            let tid = Some(msg.tab_id);
            state.push_toast(
                chrome_webview,
                "Téléchargement & installation de l'extension Chrome...",
            );
            let p = proxy.clone();
            std::thread::spawn(move || {
                let res = ExtensionManager::download_and_unpack_cws(&query);
                let _ = p.send_event(BrowserEvent::ExtensionDownloadFinished(
                    tid, cws_id, res,
                ));
            });
        }
        "page_painted" => {
            if msg.tab_id == state.active_tab_id && !state.startup_web_painted {
                state.startup_web_painted = true;
                state.try_reveal_startup_window(window, chrome_webview, false);
            }
        }
        "fullscreen_changed" => {
            let active = msg
                .payload
                .get("active")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            if active && msg.tab_id == state.active_tab_id {
                state.set_fullscreen(window, true, Some(msg.tab_id));
                state.sync_webview_bounds_and_visibility(window, chrome_webview);
                state.push_state(chrome_webview);
            } else if !active && state.page_fullscreen_tab_id == Some(msg.tab_id) {
                state.set_fullscreen(window, false, None);
                state.sync_webview_bounds_and_visibility(window, chrome_webview);
                state.push_state(chrome_webview);
            }
        }
        "open_in_new_tab" => {
            if let Some(u) = msg.payload.get("url").and_then(|v| v.as_str()) {
                let incog = state
                    .tabs
                    .iter()
                    .find(|t| t.id == msg.tab_id)
                    .map(|t| t.is_incognito)
                    .unwrap_or(false);
                state.create_tab(window, proxy, Some(u.to_string()), incog);
                state.sync_webview_bounds_and_visibility(window, chrome_webview);
                state.push_state(chrome_webview);
            }
        }
        "search_google" => {
            if let Some(q) = msg.payload.get("query").and_then(|v| v.as_str()) {
                let url = build_google_search_url(
                    q,
                    &state.config.google_language,
                    state.config.google_safe_search,
                );
                state.create_tab(window, proxy, Some(url), false);
                state.sync_webview_bounds_and_visibility(window, chrome_webview);
                state.push_state(chrome_webview);
            }
        }
        "save_page_html" => {
            let raw_title = msg
                .payload
                .get("title")
                .and_then(|v| v.as_str())
                .unwrap_or("page");
            let safe_name: String = raw_title
                .chars()
                .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' || c == ' ' { c } else { '_' })
                .take(48)
                .collect();
            let html = msg
                .payload
                .get("html")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            if let Some(file) = rfd::FileDialog::new()
                .set_file_name(format!("{}.html", safe_name.trim()))
                .add_filter("Page Web HTML", &["html", "htm"])
                .save_file()
            {
                if std::fs::write(&file, html).is_ok() {
                    state.push_toast(chrome_webview, "Page enregistrée en HTML");
                }
            }
        }
        "shortcut" => {
            let action = msg
                .payload
                .get("action")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            match action {
                "new_tab" => {
                    state.create_tab(window, proxy, None, false);
                    state.sync_webview_bounds_and_visibility(window, chrome_webview);
                    state.push_state(chrome_webview);
                    state.focus_omnibox_if_newtab(chrome_webview);
                }
                "new_window" => BrowserState::spawn_new_window(None, false, Some(&state.active_profile_id), None, None),
                "new_incognito_window" => BrowserState::spawn_new_window(None, true, Some(&state.active_profile_id), None, None),
                "detach_tab" => {
                    let id = state.active_tab_id;
                    if state.detach_tab(window, proxy, id, None, None) {
                        state.sync_webview_bounds_and_visibility(window, chrome_webview);
                        state.push_state(chrome_webview);
                    }
                }
                "fullscreen" => {
                    state.toggle_fullscreen(window);
                    state.sync_webview_bounds_and_visibility(window, chrome_webview);
                    state.push_state(chrome_webview);
                }
                "clear_data" => {
                    state.storage.clear_history();
                    state.storage.clear_downloads();
                    state.storage.last_session_urls.clear();
                    state.storage.save();
                    state.closed_tabs.clear();
                    let _ = chrome_webview.clear_all_browsing_data();
                    trim_rust_memory();
                    state.push_state(chrome_webview);
                    state.push_toast(chrome_webview, "Données de navigation, cache et cookies effacés");
                }
                "quit" => {
                    if state.prompt_quit_for_downloads_if_needed(window, chrome_webview) {
                        return;
                    }
                    window.set_visible(false);
                    state.save_session();
                    if let Some(ref hub) = state.window_hub {
                        hub.unregister();
                    }
                    std::process::exit(0);
                }
                "close_tab" => {
                    if state.tabs.len() <= 1
                        && state.prompt_quit_for_downloads_if_needed(window, chrome_webview)
                    {
                        return;
                    }
                    let id = state.active_tab_id;
                    if state.close_tab(window, proxy, id) {
                        window.set_visible(false);
                        state.save_session();
                        if let Some(ref hub) = state.window_hub {
                            hub.unregister();
                        }
                        std::process::exit(0);
                    }
                    state.sync_webview_bounds_and_visibility(window, chrome_webview);
                    trim_rust_memory();
                    state.push_state(chrome_webview);
                }
                "reopen_tab" => {
                    if !state.closed_tabs.is_empty() {
                        let closed = state.closed_tabs.remove(0);
                        state.create_tab(window, proxy, Some(closed.url), false);
                        state.sync_webview_bounds_and_visibility(window, chrome_webview);
                        state.push_state(chrome_webview);
                    }
                }
                "focus_omnibox" | "find" | "passwords_panel" | "qr_code" | "tab_search" => {
                    let _ = chrome_webview.focus();
                    state.push_ui_action(chrome_webview, action);
                }
                "view_source" => {
                    if let Some(tab) = state.active_tab() {
                        if !tab.url.starts_with("ferrum://") {
                            let src_url = format!("view-source:{}", tab.url);
                            state.create_tab(window, proxy, Some(src_url), tab.is_incognito);
                            state.sync_webview_bounds_and_visibility(window, chrome_webview);
                            state.push_state(chrome_webview);
                        }
                    }
                }
                "history" => {
                    state.create_tab(window, proxy, Some("ferrum://history".to_string()), false);
                    state.sync_webview_bounds_and_visibility(window, chrome_webview);
                    state.push_state(chrome_webview);
                }
                "downloads" => {
                    state.create_tab(window, proxy, Some("ferrum://downloads".to_string()), false);
                    state.sync_webview_bounds_and_visibility(window, chrome_webview);
                    state.push_state(chrome_webview);
                }
                "bookmark" => {
                    if let Some(tab) = state.active_tab() {
                        let added = state
                            .storage
                            .toggle_bookmark(tab.title.clone(), tab.url.clone());
                        state.push_state(chrome_webview);
                        state.push_toast(
                            chrome_webview,
                            if added {
                                "Ajouté aux favoris"
                            } else {
                                "Retiré des favoris"
                            },
                        );
                    }
                }
                "toggle_bookmarks_bar" => {
                    state.config.show_bookmarks_bar = !state.config.show_bookmarks_bar;
                    state.config.save();
                    state.push_state(chrome_webview);
                }
                "reload" => {
                    if let Some(tab) = state.active_tab() {
                        if let Some(ref wv) = tab.webview {
                            let _ = wv.evaluate_script("window.location.reload();");
                        }
                    }
                }
                "back" => {
                    if let Some(tab) = state.active_tab() {
                        if let Some(ref wv) = tab.webview {
                            let _ = wv.evaluate_script("window.history.back();");
                        }
                    }
                }
                "forward" => {
                    if let Some(tab) = state.active_tab() {
                        if let Some(ref wv) = tab.webview {
                            let _ = wv.evaluate_script("window.history.forward();");
                        }
                    }
                }
                "devtools" => {
                    if let Some(tab) = state.active_tab() {
                        if let Some(ref wv) = tab.webview {
                            let _ = wv.evaluate_script(
                                "window.__ferrumToggleInspector && window.__ferrumToggleInspector();",
                            );
                        }
                    }
                }
                "devtools_external" => {
                    if let Some(tab) = state.active_tab() {
                        if let Some(ref wv) = tab.webview {
                            wv.open_devtools();
                        }
                    }
                }
                "zoom_in" | "zoom_out" | "zoom_reset" => {
                    if let Some(tab) = state.active_tab_mut() {
                        tab.zoom = match action {
                            "zoom_in" => (tab.zoom + 0.1).clamp(0.5, 2.5),
                            "zoom_out" => (tab.zoom - 0.1).clamp(0.5, 2.5),
                            _ => 1.0,
                        };
                        if let Some(ref wv) = tab.webview {
                            let _ = wv.zoom(tab.zoom);
                        }
                    }
                    state.push_state(chrome_webview);
                }
                "next_tab" | "prev_tab" if state.tabs.len() > 1 => {
                    if let Some(pos) =
                        state.tabs.iter().position(|t| t.id == state.active_tab_id)
                    {
                        let len = state.tabs.len();
                        let next_idx = if action == "next_tab" {
                            (pos + 1) % len
                        } else {
                            (pos + len - 1) % len
                        };
                        let next_id = state.tabs[next_idx].id;
                        state.switch_to_tab(window, proxy, next_id);
                        state.sync_webview_bounds_and_visibility(window, chrome_webview);
                        state.push_state(chrome_webview);
                    }
                }
                _ => {}
            }
        }
        _ => {}
    }
}
