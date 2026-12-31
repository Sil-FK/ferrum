use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Instant;
use webview2_com::{
    Microsoft::Web::WebView2::Win32::{
        ICoreWebView2, ICoreWebView2DownloadOperation, ICoreWebView2Profile7,
        ICoreWebView2Settings8, ICoreWebView2_13, ICoreWebView2_3, ICoreWebView2_4,
        COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_JPEG,
        COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG,
        COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_USER_CANCELED,
        COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_USER_PAUSED,
        COREWEBVIEW2_DOWNLOAD_STATE_COMPLETED, COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED,
        COREWEBVIEW2_DOWNLOAD_STATE_IN_PROGRESS, COREWEBVIEW2_HOST_RESOURCE_ACCESS_KIND_ALLOW,
        COREWEBVIEW2_WEB_ERROR_STATUS_OPERATION_CANCELED,
        COREWEBVIEW2_WEB_ERROR_STATUS_UNKNOWN,
    },
    BrowserExtensionEnableCompletedHandler, BrowserExtensionRemoveCompletedHandler,
    BytesReceivedChangedEventHandler, CallDevToolsProtocolMethodCompletedHandler,
    CapturePreviewCompletedHandler, ContainsFullScreenElementChangedEventHandler,
    DownloadStartingEventHandler, NavigationCompletedEventHandler,
    ProfileAddBrowserExtensionCompletedHandler, ProfileGetBrowserExtensionsCompletedHandler,
    StateChangedEventHandler,
};
use windows::Win32::System::Com::{STATFLAG_NONAME, STATSTG, STREAM_SEEK_SET};
use windows::Win32::UI::Shell::SHCreateMemStream;
use windows_core::{Interface, HSTRING, PWSTR};
use wry::{WebView, WebViewExtWindows};

#[derive(Debug, Clone)]
pub struct NativeExtensionInfo {
    pub runtime_id: String,
    pub name: String,
    pub is_enabled: bool,
}

#[derive(Debug, Clone)]
pub enum NativeDownloadEvent {
    Started {
        id: String,
        url: String,
        path: PathBuf,
        total_bytes: u64,
    },
    Progress {
        id: String,
        bytes_received: u64,
        total_bytes: u64,
        speed_bps: u64,
    },
    StateChanged {
        id: String,
        status: String,
        bytes_received: u64,
        total_bytes: u64,
        can_resume: bool,
        final_path: Option<PathBuf>,
    },
}

static NEXT_DOWNLOAD_SEQ: AtomicU64 = AtomicU64::new(1);

thread_local! {
    static ACTIVE_DOWNLOAD_OPS: RefCell<HashMap<String, ICoreWebView2DownloadOperation>> =
        RefCell::new(HashMap::new());
}

unsafe fn take_pwstr(pw: PWSTR) -> String {
    if pw.is_null() {
        return String::new();
    }
    pw.to_string().unwrap_or_default()
}

fn get_profile7(webview: &WebView) -> Option<ICoreWebView2Profile7> {
    let controller = webview.controller();
    unsafe {
        let core = controller.CoreWebView2().ok()?;
        let core13 = core.cast::<ICoreWebView2_13>().ok()?;
        let profile = core13.Profile().ok()?;
        profile.cast::<ICoreWebView2Profile7>().ok()
    }
}

/// Maps a fast local SSD UI cache folder onto a real HTTPS virtual host (`https://ferrum.ui`)
/// so Chromium's native C++ file stream + V8 bytecode `Code Cache` load the Chrome shell in ~10ms
/// instead of re-parsing a 215KB `NavigateToString` payload on every cold start!
pub fn map_ui_virtual_host(webview: &WebView, host: &str, folder: &Path) -> bool {
    let controller = webview.controller();
    unsafe {
        let Ok(core) = controller.CoreWebView2() else {
            return false;
        };
        let Ok(core3) = core.cast::<ICoreWebView2_3>() else {
            return false;
        };
        let host_h = HSTRING::from(host);
        let folder_h = HSTRING::from(folder.to_string_lossy().as_ref());
        core3
            .SetVirtualHostNameToFolderMapping(
                &host_h,
                &folder_h,
                COREWEBVIEW2_HOST_RESOURCE_ACCESS_KIND_ALLOW,
            )
            .is_ok()
    }
}

/// Attaches Chromium WebView2's native `ContainsFullScreenElementChanged` event handler so
/// HTML5 fullscreen videos (YouTube, Twitch, Netflix, embedded iframes, games, etc.) automatically
/// expand to 100% true borderless fullscreen (hiding the Chrome header & bookmarks bar!) and restore on Esc.
pub fn attach_fullscreen_handler<F>(webview: &WebView, on_change: F)
where
    F: Fn(bool) + 'static,
{
    let controller = webview.controller();
    unsafe {
        let Ok(core) = controller.CoreWebView2() else {
            return;
        };
        let handler = ContainsFullScreenElementChangedEventHandler::create(Box::new(
            move |sender, _| {
                if let Some(wv) = sender {
                    let mut is_fs = windows_core::BOOL(0);
                    if wv.ContainsFullScreenElement(&mut is_fs).is_ok() {
                        on_change(is_fs.as_bool());
                    }
                }
                Ok(())
            },
        ));
        let mut token = 0i64;
        let _ = core.add_ContainsFullScreenElementChanged(&handler, &mut token);
    }
}

/// Queries Chromium WebView2's live loaded extensions list (runtime_id, name, enabled).
pub fn query_native_extensions<F>(webview: &WebView, on_done: F)
where
    F: FnOnce(Vec<NativeExtensionInfo>) + 'static,
{
    let Some(profile) = get_profile7(webview) else {
        return;
    };
    let mut cb = Some(on_done);
    let handler = ProfileGetBrowserExtensionsCompletedHandler::create(Box::new(move |hr, list| {
        let mut results = Vec::new();
        if hr.is_ok() {
            if let Some(ext_list) = list {
                unsafe {
                    let mut count = 0u32;
                    if ext_list.Count(&mut count).is_ok() {
                        for i in 0..count {
                            if let Ok(ext) = ext_list.GetValueAtIndex(i) {
                                let mut id_pw = PWSTR::null();
                                let mut name_pw = PWSTR::null();
                                let mut enabled_b = windows_core::BOOL(0);
                                let _ = ext.Id(&mut id_pw);
                                let _ = ext.Name(&mut name_pw);
                                let _ = ext.IsEnabled(&mut enabled_b);
                                let runtime_id = take_pwstr(id_pw);
                                let name = take_pwstr(name_pw);
                                if !runtime_id.is_empty() {
                                    results.push(NativeExtensionInfo {
                                        runtime_id,
                                        name,
                                        is_enabled: enabled_b.as_bool(),
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }
        if let Some(f) = cb.take() {
            f(results);
        }
        Ok(())
    }));

    unsafe {
        let _ = profile.GetBrowserExtensions(&handler);
    }
}

/// Loads an unpacked Chrome extension folder directly into the live Chromium WebView2 profile!
pub fn add_native_extension<F>(webview: &WebView, folder: &Path, on_done: F)
where
    F: FnOnce(Result<NativeExtensionInfo, String>) + 'static,
{
    let Some(profile) = get_profile7(webview) else {
        on_done(Err("Profil WebView2 indisponible".to_string()));
        return;
    };
    let path_hs = HSTRING::from(folder);
    let mut cb = Some(on_done);
    let handler = ProfileAddBrowserExtensionCompletedHandler::create(Box::new(move |hr, ext_opt| {
        let res = if hr.is_ok() {
            if let Some(ext) = ext_opt {
                unsafe {
                    let mut id_pw = PWSTR::null();
                    let mut name_pw = PWSTR::null();
                    let mut enabled_b = windows_core::BOOL(1);
                    let _ = ext.Id(&mut id_pw);
                    let _ = ext.Name(&mut name_pw);
                    let _ = ext.IsEnabled(&mut enabled_b);
                    Ok(NativeExtensionInfo {
                        runtime_id: take_pwstr(id_pw),
                        name: take_pwstr(name_pw),
                        is_enabled: enabled_b.as_bool(),
                    })
                }
            } else {
                Err("Extension non chargée par Chromium".to_string())
            }
        } else {
            Err(format!("Erreur Chromium AddBrowserExtension ({:?})", hr))
        };
        if let Some(f) = cb.take() {
            f(res);
        }
        Ok(())
    }));

    unsafe {
        let _ = profile.AddBrowserExtension(&path_hs, &handler);
    }
}

/// Ensures an unpacked Chrome extension is BOTH loaded AND enabled in Chromium WebView2!
/// - If `runtime_id` is already present in the WebView2 profile, enables it if needed and calls `on_done`.
/// - If NOT present in the profile (e.g., it was disabled at startup and later toggled ON),
///   loads `folder` immediately via `AddBrowserExtension` so `chrome-extension://<id>/...` NEVER fails with `ERR_BLOCKED_BY_CLIENT`!
pub fn ensure_native_extension_enabled<F>(
    webview: &WebView,
    runtime_id: &str,
    folder: &Path,
    on_done: F,
) where
    F: FnOnce(Result<NativeExtensionInfo, String>) + 'static,
{
    let Some(profile) = get_profile7(webview) else {
        on_done(Err("Profil WebView2 indisponible".to_string()));
        return;
    };
    let target = runtime_id.to_string();
    let folder_buf = folder.to_path_buf();
    let profile_clone = profile.clone();
    let mut cb = Some(on_done);

    let handler = ProfileGetBrowserExtensionsCompletedHandler::create(Box::new(move |hr, list| {
        if hr.is_ok() {
            if let Some(ext_list) = list {
                unsafe {
                    let mut count = 0u32;
                    if ext_list.Count(&mut count).is_ok() && !target.is_empty() {
                        for i in 0..count {
                            if let Ok(ext) = ext_list.GetValueAtIndex(i) {
                                let mut id_pw = PWSTR::null();
                                let _ = ext.Id(&mut id_pw);
                                let id_str = take_pwstr(id_pw);
                                if id_str == target {
                                    let mut name_pw = PWSTR::null();
                                    let mut enabled_b = windows_core::BOOL(0);
                                    let _ = ext.Name(&mut name_pw);
                                    let _ = ext.IsEnabled(&mut enabled_b);
                                    let name_str = take_pwstr(name_pw);
                                    if enabled_b.as_bool() {
                                        if let Some(f) = cb.take() {
                                            f(Ok(NativeExtensionInfo {
                                                runtime_id: id_str,
                                                name: name_str,
                                                is_enabled: true,
                                            }));
                                        }
                                        return Ok(());
                                    }
                                    let mut cb_en = cb.take();
                                    let done = BrowserExtensionEnableCompletedHandler::create(
                                        Box::new(move |en_hr| {
                                            if let Some(f) = cb_en.take() {
                                                if en_hr.is_ok() {
                                                    f(Ok(NativeExtensionInfo {
                                                        runtime_id: id_str.clone(),
                                                        name: name_str.clone(),
                                                        is_enabled: true,
                                                    }));
                                                } else {
                                                    f(Err(format!(
                                                        "Erreur activation extension Chromium ({:?})",
                                                        en_hr
                                                    )));
                                                }
                                            }
                                            Ok(())
                                        }),
                                    );
                                    let _ = ext.Enable(true, &done);
                                    return Ok(());
                                }
                            }
                        }
                    }
                }
            }
        }

        // Not currently loaded in WebView2 -> load unpacked folder live right now!
        if !folder_buf.join("manifest.json").exists() {
            if let Some(f) = cb.take() {
                f(Err("Dossier de l'extension introuvable.".to_string()));
            }
            return Ok(());
        }
        let path_hs = HSTRING::from(folder_buf.as_path());
        let mut cb_add = cb.take();
        let add_handler =
            ProfileAddBrowserExtensionCompletedHandler::create(Box::new(move |add_hr, ext_opt| {
                let res = if add_hr.is_ok() {
                    if let Some(ext) = ext_opt {
                        unsafe {
                            let mut id_pw = PWSTR::null();
                            let mut name_pw = PWSTR::null();
                            let mut enabled_b = windows_core::BOOL(1);
                            let _ = ext.Id(&mut id_pw);
                            let _ = ext.Name(&mut name_pw);
                            let _ = ext.IsEnabled(&mut enabled_b);
                            Ok(NativeExtensionInfo {
                                runtime_id: take_pwstr(id_pw),
                                name: take_pwstr(name_pw),
                                is_enabled: enabled_b.as_bool(),
                            })
                        }
                    } else {
                        Err("Extension non chargée par Chromium".to_string())
                    }
                } else {
                    Err(format!("Erreur Chromium AddBrowserExtension ({:?})", add_hr))
                };
                if let Some(f) = cb_add.take() {
                    f(res);
                }
                Ok(())
            }));
        unsafe {
            let _ = profile_clone.AddBrowserExtension(&path_hs, &add_handler);
        }
        Ok(())
    }));

    unsafe {
        let _ = profile.GetBrowserExtensions(&handler);
    }
}

/// Forces a clean reload of an unpacked Chrome extension in WebView2: removes any stale/broken
/// registration matching `runtime_id` first, then loads `folder` fresh via `AddBrowserExtension`.
pub fn reload_native_extension<F>(
    webview: &WebView,
    runtime_id: &str,
    folder: &Path,
    on_done: F,
) where
    F: FnOnce(Result<NativeExtensionInfo, String>) + 'static,
{
    let Some(profile) = get_profile7(webview) else {
        on_done(Err("Profil WebView2 indisponible".to_string()));
        return;
    };
    if !folder.join("manifest.json").exists() {
        on_done(Err("Dossier de l'extension introuvable.".to_string()));
        return;
    }
    let target = runtime_id.to_string();
    let folder_buf = folder.to_path_buf();
    let profile_clone = profile.clone();
    let mut cb = Some(on_done);

    let do_add = move |prof: ICoreWebView2Profile7,
                       dir: PathBuf,
                       mut cb_add: Option<F>| {
        let path_hs = HSTRING::from(dir.as_path());
        let add_handler =
            ProfileAddBrowserExtensionCompletedHandler::create(Box::new(move |add_hr, ext_opt| {
                let res = if add_hr.is_ok() {
                    if let Some(ext) = ext_opt {
                        unsafe {
                            let mut id_pw = PWSTR::null();
                            let mut name_pw = PWSTR::null();
                            let mut enabled_b = windows_core::BOOL(1);
                            let _ = ext.Id(&mut id_pw);
                            let _ = ext.Name(&mut name_pw);
                            let _ = ext.IsEnabled(&mut enabled_b);
                            Ok(NativeExtensionInfo {
                                runtime_id: take_pwstr(id_pw),
                                name: take_pwstr(name_pw),
                                is_enabled: enabled_b.as_bool(),
                            })
                        }
                    } else {
                        Err("Extension non chargée par Chromium".to_string())
                    }
                } else {
                    Err(format!("Erreur Chromium AddBrowserExtension ({:?})", add_hr))
                };
                if let Some(f) = cb_add.take() {
                    f(res);
                }
                Ok(())
            }));
        unsafe {
            let _ = prof.AddBrowserExtension(&path_hs, &add_handler);
        }
    };

    if target.is_empty() {
        do_add(profile_clone, folder_buf, cb.take());
        return;
    }

    let handler = ProfileGetBrowserExtensionsCompletedHandler::create(Box::new(move |hr, list| {
        if hr.is_ok() {
            if let Some(ext_list) = list {
                unsafe {
                    let mut count = 0u32;
                    if ext_list.Count(&mut count).is_ok() {
                        for i in 0..count {
                            if let Ok(ext) = ext_list.GetValueAtIndex(i) {
                                let mut id_pw = PWSTR::null();
                                let _ = ext.Id(&mut id_pw);
                                if take_pwstr(id_pw) == target {
                                    let prof2 = profile_clone.clone();
                                    let dir2 = folder_buf.clone();
                                    let cb2 = cb.take();
                                    let rem_handler = BrowserExtensionRemoveCompletedHandler::create(
                                        Box::new(move |_| {
                                            do_add(prof2, dir2, cb2);
                                            Ok(())
                                        }),
                                    );
                                    let _ = ext.Remove(&rem_handler);
                                    return Ok(());
                                }
                            }
                        }
                    }
                }
            }
        }
        do_add(profile_clone, folder_buf, cb.take());
        Ok(())
    }));
    unsafe {
        let _ = profile.GetBrowserExtensions(&handler);
    }
}

/// Watches an extension popup WebView for navigation errors (such as `ERR_BLOCKED_BY_CLIENT`)
/// so Ferrum can automatically reload the extension and re-open the popup cleanly!
pub fn attach_navigation_error_handler<F>(webview: &WebView, on_error: F)
where
    F: Fn() + 'static,
{
    let controller = webview.controller();
    unsafe {
        let Ok(core) = controller.CoreWebView2() else {
            return;
        };
        let handler = NavigationCompletedEventHandler::create(Box::new(move |_, args| {
            if let Some(a) = args {
                let mut ok = windows_core::BOOL(1);
                let _ = a.IsSuccess(&mut ok);
                if !ok.as_bool() {
                    let mut err_status = COREWEBVIEW2_WEB_ERROR_STATUS_UNKNOWN;
                    let _ = a.WebErrorStatus(&mut err_status);
                    if err_status != COREWEBVIEW2_WEB_ERROR_STATUS_OPERATION_CANCELED {
                        on_error();
                    }
                }
            }
            Ok(())
        }));
        let mut tok = 0i64;
        let _ = core.add_NavigationCompleted(&handler, &mut tok);
    }
}

/// Natively enables or disables a loaded Chromium extension by its runtime_id (instant!).
pub fn set_native_extension_enabled(webview: &WebView, runtime_id: &str, enabled: bool) {
    let Some(profile) = get_profile7(webview) else {
        return;
    };
    let target = runtime_id.to_string();
    let handler = ProfileGetBrowserExtensionsCompletedHandler::create(Box::new(move |hr, list| {
        if hr.is_ok() {
            if let Some(ext_list) = list {
                unsafe {
                    let mut count = 0u32;
                    if ext_list.Count(&mut count).is_ok() {
                        for i in 0..count {
                            if let Ok(ext) = ext_list.GetValueAtIndex(i) {
                                let mut id_pw = PWSTR::null();
                                let _ = ext.Id(&mut id_pw);
                                if take_pwstr(id_pw) == target {
                                    let done = BrowserExtensionEnableCompletedHandler::create(
                                        Box::new(|_| Ok(())),
                                    );
                                    let _ = ext.Enable(enabled, &done);
                                    break;
                                }
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }));
    unsafe {
        let _ = profile.GetBrowserExtensions(&handler);
    }
}

/// Natively removes a loaded Chromium extension by its runtime_id.
pub fn remove_native_extension(webview: &WebView, runtime_id: &str) {
    let Some(profile) = get_profile7(webview) else {
        return;
    };
    let target = runtime_id.to_string();
    let handler = ProfileGetBrowserExtensionsCompletedHandler::create(Box::new(move |hr, list| {
        if hr.is_ok() {
            if let Some(ext_list) = list {
                unsafe {
                    let mut count = 0u32;
                    if ext_list.Count(&mut count).is_ok() {
                        for i in 0..count {
                            if let Ok(ext) = ext_list.GetValueAtIndex(i) {
                                let mut id_pw = PWSTR::null();
                                let _ = ext.Id(&mut id_pw);
                                if take_pwstr(id_pw) == target {
                                    let done = BrowserExtensionRemoveCompletedHandler::create(
                                        Box::new(|_| Ok(())),
                                    );
                                    let _ = ext.Remove(&done);
                                    break;
                                }
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }));
    unsafe {
        let _ = profile.GetBrowserExtensions(&handler);
    }
}

struct SpeedTracker {
    last_emit: Instant,
    last_sample_time: Instant,
    last_sample_bytes: u64,
    ema_bps: f64,
    emitted_any: bool,
}

impl SpeedTracker {
    fn new(initial_bytes: u64) -> Self {
        let now = Instant::now();
        Self {
            last_emit: now,
            last_sample_time: now,
            last_sample_bytes: initial_bytes,
            ema_bps: 0.0,
            emitted_any: false,
        }
    }

    fn reset(&mut self, current_bytes: u64) {
        let now = Instant::now();
        self.last_emit = now;
        self.last_sample_time = now;
        self.last_sample_bytes = current_bytes;
        self.ema_bps = 0.0;
        self.emitted_any = false;
    }

    fn sample(&mut self, bytes_received: u64, force: bool) -> Option<u64> {
        let now = Instant::now();
        if !force && self.emitted_any && now.duration_since(self.last_emit).as_millis() < 120 {
            return None;
        }
        let dt = now.duration_since(self.last_sample_time).as_secs_f64();
        if dt >= 0.05 {
            let delta = bytes_received.saturating_sub(self.last_sample_bytes) as f64;
            let inst_bps = delta / dt;
            self.ema_bps = if self.ema_bps <= 1.0 {
                inst_bps
            } else {
                self.ema_bps * 0.65 + inst_bps * 0.35
            };
            self.last_sample_time = now;
            self.last_sample_bytes = bytes_received;
        }
        self.last_emit = now;
        self.emitted_any = true;
        Some(self.ema_bps.max(0.0).round() as u64)
    }
}

fn read_op_counts(op: &ICoreWebView2DownloadOperation) -> (u64, u64) {
    let mut received_i64 = 0i64;
    let mut total_i64 = -1i64;
    unsafe {
        let _ = op.BytesReceived(&mut received_i64);
        let _ = op.TotalBytesToReceive(&mut total_i64);
    }
    let received = received_i64.max(0) as u64;
    let total = if total_i64 > 0 { total_i64 as u64 } else { 0 };
    (received, total)
}

fn extract_suggested_filename(default_path: &str, url: &str) -> String {
    if !default_path.is_empty() {
        if let Some(name) = Path::new(default_path).file_name().and_then(|n| n.to_str()) {
            let trimmed = name.trim();
            if !trimmed.is_empty() {
                return trimmed.to_string();
            }
        }
    }
    let without_query = url.split(['?', '#']).next().unwrap_or("");
    if let Some(seg) = without_query.rsplit('/').next() {
        let trimmed = seg.trim();
        if !trimmed.is_empty() && trimmed.len() <= 180 {
            return trimmed.to_string();
        }
    }
    "telechargement".to_string()
}

/// Attaches Chromium WebView2's native `ICoreWebView2_4::DownloadStarting` handler so Ferrum
/// gets real `TotalBytesToReceive` (exact GB/MB size even on authenticated CDNs), real-time
/// `BytesReceivedChanged` progress + network MB/s speed, and instant native `Pause()` / `Resume()` / `Cancel()`,
/// while hiding Edge's built-in download flyout (`SetHandled(true)`).
pub fn attach_download_handler<P, E>(webview: &WebView, make_dest: P, on_event: E)
where
    P: Fn(&str) -> PathBuf + 'static,
    E: Fn(NativeDownloadEvent) + 'static,
{
    let controller = webview.controller();
    unsafe {
        let Ok(core) = controller.CoreWebView2() else {
            return;
        };
        // CRITICAL: Disable WebView2's headless SmartScreen reputation stall so `.exe` / `.msi` downloads
        // NEVER hang indefinitely at 99.9% when `SetHandled(true)` suppresses Edge's default flyout!
        if let Ok(settings) = core.Settings() {
            if let Ok(settings8) = settings.cast::<ICoreWebView2Settings8>() {
                let _ = settings8.SetIsReputationCheckingRequired(false);
            }
        }
        let Ok(core4) = core.cast::<ICoreWebView2_4>() else {
            return;
        };
        let make_dest = Arc::new(make_dest);
        let on_event = Arc::new(on_event);

        let handler = DownloadStartingEventHandler::create(Box::new(move |_sender, args| {
            let Some(args) = args else {
                return Ok(());
            };
            let Ok(op) = args.DownloadOperation() else {
                return Ok(());
            };

            let mut uri_pw = PWSTR::null();
            let _ = op.Uri(&mut uri_pw);
            let url = take_pwstr(uri_pw);

            let mut default_path_pw = PWSTR::null();
            let _ = args.ResultFilePath(&mut default_path_pw);
            let default_path = take_pwstr(default_path_pw);
            let suggested = extract_suggested_filename(&default_path, &url);
            let dest_path = make_dest(&suggested);

            let dest_h = HSTRING::from(dest_path.to_string_lossy().as_ref());
            let _ = args.SetResultFilePath(&dest_h);
            // Suppress Chromium/WebView2's default bottom/top-right Edge flyout: Ferrum renders its own UI!
            let _ = args.SetHandled(true);

            let (initial_received, initial_total) = read_op_counts(&op);
            let seq = NEXT_DOWNLOAD_SEQ.fetch_add(1, Ordering::Relaxed);
            let now_ms = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis())
                .unwrap_or(0);
            let id = format!("dl_{}_{}", now_ms, seq);

            ACTIVE_DOWNLOAD_OPS.with(|map| {
                map.borrow_mut().insert(id.clone(), op.clone());
            });

            on_event(NativeDownloadEvent::Started {
                id: id.clone(),
                url,
                path: dest_path.clone(),
                total_bytes: initial_total,
            });

            let tracker = Rc::new(RefCell::new(SpeedTracker::new(initial_received)));

            // 1. Live byte progress + EMA network speed (MB/s)
            let id_prog = id.clone();
            let on_ev_prog = Arc::clone(&on_event);
            let tracker_prog = Rc::clone(&tracker);
            let bytes_handler = BytesReceivedChangedEventHandler::create(Box::new(move |sender, _| {
                let Some(op) = sender else {
                    return Ok(());
                };
                let (received, total) = read_op_counts(&op);
                let force = total > 0 && received >= total;
                if let Some(speed_bps) = tracker_prog.borrow_mut().sample(received, force) {
                    on_ev_prog(NativeDownloadEvent::Progress {
                        id: id_prog.clone(),
                        bytes_received: received,
                        total_bytes: total,
                        speed_bps,
                    });
                }
                if force {
                    let mut st = COREWEBVIEW2_DOWNLOAD_STATE_IN_PROGRESS;
                    if op.State(&mut st).is_ok() && st == COREWEBVIEW2_DOWNLOAD_STATE_COMPLETED {
                        let removed = ACTIVE_DOWNLOAD_OPS.with(|map| map.borrow_mut().remove(&id_prog).is_some());
                        if removed {
                            let mut fp_pw = PWSTR::null();
                            let _ = op.ResultFilePath(&mut fp_pw);
                            let fp_s = take_pwstr(fp_pw);
                            let final_path = if fp_s.is_empty() { None } else { Some(PathBuf::from(fp_s)) };
                            on_ev_prog(NativeDownloadEvent::StateChanged {
                                id: id_prog.clone(),
                                status: "completed".to_string(),
                                bytes_received: received,
                                total_bytes: total,
                                can_resume: false,
                                final_path,
                            });
                        }
                    }
                }
                Ok(())
            }));
            let mut bytes_tok = 0i64;
            let _ = op.add_BytesReceivedChanged(&bytes_handler, &mut bytes_tok);

            // 2. Live state transitions: InProgress (resumed) / Paused / Completed / Canceled / Failed
            let id_state = id.clone();
            let on_ev_state = Arc::clone(&on_event);
            let tracker_state = Rc::clone(&tracker);
            let state_handler = StateChangedEventHandler::create(Box::new(move |sender, _| {
                let Some(op) = sender else {
                    return Ok(());
                };
                let mut st = COREWEBVIEW2_DOWNLOAD_STATE_IN_PROGRESS;
                let _ = op.State(&mut st);
                let mut can_resume_b = windows_core::BOOL(0);
                let _ = op.CanResume(&mut can_resume_b);
                let can_resume = can_resume_b.as_bool();
                let (received, total) = read_op_counts(&op);

                let mut final_path_pw = PWSTR::null();
                let _ = op.ResultFilePath(&mut final_path_pw);
                let final_path_str = take_pwstr(final_path_pw);
                let final_path = if final_path_str.is_empty() {
                    None
                } else {
                    Some(PathBuf::from(final_path_str))
                };

                let status = if st == COREWEBVIEW2_DOWNLOAD_STATE_COMPLETED {
                    ACTIVE_DOWNLOAD_OPS.with(|map| {
                        map.borrow_mut().remove(&id_state);
                    });
                    "completed"
                } else if st == COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED {
                    let mut reason = COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_USER_CANCELED;
                    let _ = op.InterruptReason(&mut reason);
                    if reason == COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_USER_PAUSED {
                        "paused"
                    } else if reason == COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_USER_CANCELED {
                        ACTIVE_DOWNLOAD_OPS.with(|map| {
                            map.borrow_mut().remove(&id_state);
                        });
                        "canceled"
                    } else {
                        if !can_resume {
                            ACTIVE_DOWNLOAD_OPS.with(|map| {
                                map.borrow_mut().remove(&id_state);
                            });
                        }
                        "failed"
                    }
                } else {
                    // Resumed back into IN_PROGRESS: reset speed window so pause idle time doesn't skew MB/s
                    tracker_state.borrow_mut().reset(received);
                    "downloading"
                };

                on_ev_state(NativeDownloadEvent::StateChanged {
                    id: id_state.clone(),
                    status: status.to_string(),
                    bytes_received: received,
                    total_bytes: total,
                    can_resume: status == "paused" || (status == "failed" && can_resume),
                    final_path,
                });
                Ok(())
            }));
            let mut state_tok = 0i64;
            let _ = op.add_StateChanged(&state_handler, &mut state_tok);

            // Handle ultra-fast downloads that already completed before add_StateChanged finished registering!
            let mut cur_st = COREWEBVIEW2_DOWNLOAD_STATE_IN_PROGRESS;
            if op.State(&mut cur_st).is_ok() && cur_st == COREWEBVIEW2_DOWNLOAD_STATE_COMPLETED {
                let removed = ACTIVE_DOWNLOAD_OPS.with(|map| map.borrow_mut().remove(&id).is_some());
                if removed {
                    let (rec, tot) = read_op_counts(&op);
                    on_event(NativeDownloadEvent::StateChanged {
                        id,
                        status: "completed".to_string(),
                        bytes_received: rec.max(tot),
                        total_bytes: tot.max(rec),
                        can_resume: false,
                        final_path: Some(dest_path),
                    });
                }
            }

            Ok(())
        }));

        let mut dl_tok = 0i64;
        let _ = core4.add_DownloadStarting(&handler, &mut dl_tok);
    }
}

/// Immediately pauses an active Chromium download operation.
pub fn pause_download(id: &str) -> bool {
    ACTIVE_DOWNLOAD_OPS.with(|map| {
        let map = map.borrow();
        let Some(op) = map.get(id) else {
            return false;
        };
        unsafe {
            let mut st = COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED;
            if op.State(&mut st).is_ok() && st == COREWEBVIEW2_DOWNLOAD_STATE_IN_PROGRESS {
                op.Pause().is_ok()
            } else {
                false
            }
        }
    })
}

/// Immediately resumes a paused or resumable Chromium download operation without losing progress.
pub fn resume_download(id: &str) -> bool {
    ACTIVE_DOWNLOAD_OPS.with(|map| {
        let map = map.borrow();
        let Some(op) = map.get(id) else {
            return false;
        };
        unsafe {
            let mut can = windows_core::BOOL(0);
            if op.CanResume(&mut can).is_ok() && can.as_bool() {
                op.Resume().is_ok()
            } else {
                false
            }
        }
    })
}

/// Immediately cancels an active or paused Chromium download operation and cleans up its partial file.
pub fn cancel_download(id: &str) -> bool {
    let op_opt = ACTIVE_DOWNLOAD_OPS.with(|map| map.borrow_mut().remove(id));
    if let Some(op) = op_opt {
        unsafe { op.Cancel().is_ok() }
    } else {
        false
    }
}

/// Pauses every currently in-progress Chromium download.
pub fn pause_all_downloads() -> usize {
    let ops: Vec<ICoreWebView2DownloadOperation> =
        ACTIVE_DOWNLOAD_OPS.with(|map| map.borrow().values().cloned().collect());
    let mut paused = 0usize;
    for op in ops {
        unsafe {
            let mut st = COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED;
            if op.State(&mut st).is_ok()
                && st == COREWEBVIEW2_DOWNLOAD_STATE_IN_PROGRESS
                && op.Pause().is_ok()
            {
                paused += 1;
            }
        }
    }
    paused
}

/// Resumes every currently paused / resumable Chromium download.
pub fn resume_all_downloads() -> usize {
    let ops: Vec<ICoreWebView2DownloadOperation> =
        ACTIVE_DOWNLOAD_OPS.with(|map| map.borrow().values().cloned().collect());
    let mut resumed = 0usize;
    for op in ops {
        unsafe {
            let mut st = COREWEBVIEW2_DOWNLOAD_STATE_IN_PROGRESS;
            let mut can = windows_core::BOOL(0);
            if op.State(&mut st).is_ok()
                && st == COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED
                && op.CanResume(&mut can).is_ok()
                && can.as_bool()
                && op.Resume().is_ok()
            {
                resumed += 1;
            }
        }
    }
    resumed
}

/// Cancels all tracked Chromium downloads (used when clearing the entire download list or confirming quit).
pub fn cancel_all_downloads() {
    let ops: Vec<ICoreWebView2DownloadOperation> =
        ACTIVE_DOWNLOAD_OPS.with(|map| map.borrow_mut().drain().map(|(_, v)| v).collect());
    for op in ops {
        unsafe {
            let _ = op.Cancel();
        }
    }
}

/// Captures a real pixel-perfect PNG or JPEG screenshot of a live WebView2 tab via
/// `ICoreWebView2::CapturePreview` and returns it as a `data:image/...;base64,...` URL
/// for `chrome.tabs.captureVisibleTab` (makes Chrome Capture & screenshot extensions work natively!).
pub fn capture_tab_preview_data_url<F>(webview: &WebView, jpeg: bool, on_done: F)
where
    F: FnOnce(String) + 'static,
{
    let controller = webview.controller();
    let core = match unsafe { controller.CoreWebView2() } {
        Ok(c) => c,
        Err(_) => {
            on_done(String::new());
            return;
        }
    };
    let stream_opt = unsafe { SHCreateMemStream(None) };
    let Some(stream) = stream_opt else {
        on_done(String::new());
        return;
    };
    let stream_for_cb = stream.clone();
    let mime = if jpeg { "image/jpeg" } else { "image/png" };
    let fmt = if jpeg {
        COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_JPEG
    } else {
        COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG
    };
    let mut cb = Some(on_done);
    let handler = CapturePreviewCompletedHandler::create(Box::new(move |hr| {
        let mut data_url = String::new();
        if hr.is_ok() {
            unsafe {
                let mut stat = STATSTG::default();
                if stream_for_cb.Stat(&mut stat, STATFLAG_NONAME).is_ok() {
                    let size = (stat.cbSize as usize).min(24 * 1024 * 1024);
                    if size > 0 {
                        let _ = stream_for_cb.Seek(0, STREAM_SEEK_SET, None);
                        let mut buf = vec![0u8; size];
                        let mut total_read = 0usize;
                        while total_read < size {
                            let mut chunk = 0u32;
                            let rem = (size - total_read).min(u32::MAX as usize) as u32;
                            let r = stream_for_cb.Read(
                                buf[total_read..].as_mut_ptr() as *mut core::ffi::c_void,
                                rem,
                                Some(&mut chunk),
                            );
                            if r.is_err() || chunk == 0 {
                                break;
                            }
                            total_read += chunk as usize;
                        }
                        buf.truncate(total_read);
                        if !buf.is_empty() {
                            data_url = format!("data:{};base64,{}", mime, B64.encode(&buf));
                        }
                    }
                }
            }
        }
        if let Some(f) = cb.take() {
            f(data_url);
        }
        Ok(())
    }));
    if unsafe { core.CapturePreview(fmt, &stream, &handler) }.is_err() {
        // Handler won't fire on immediate COM error
    }
}

/// Calls a Chrome DevTools Protocol (CDP) method on `core` and delivers the parsed JSON response.
fn call_cdp_method<F>(core: &ICoreWebView2, method: &str, params_json: &str, on_done: F)
where
    F: FnOnce(Result<serde_json::Value, String>) + 'static,
{
    let method_h = HSTRING::from(method);
    let params_h = HSTRING::from(params_json);
    let method_name = method.to_string();
    let cb = Rc::new(RefCell::new(Some(on_done)));
    let cb_h = Rc::clone(&cb);
    let handler = CallDevToolsProtocolMethodCompletedHandler::create(Box::new(
        move |hr, raw| {
            let out = if hr.is_ok() {
                if raw.trim().is_empty() {
                    Ok(serde_json::Value::Object(serde_json::Map::new()))
                } else {
                    serde_json::from_str::<serde_json::Value>(&raw)
                        .map_err(|e| format!("CDP {} JSON invalide: {}", method_name, e))
                }
            } else {
                Err(format!("CDP {} a échoué ({:?})", method_name, hr))
            };
            if let Some(f) = cb_h.borrow_mut().take() {
                f(out);
            }
            Ok(())
        },
    ));
    if let Err(e) = unsafe { core.CallDevToolsProtocolMethod(&method_h, &params_h, &handler) } {
        if let Some(f) = cb.borrow_mut().take() {
            f(Err(format!("CDP {} COM error: {:?}", method, e)));
        }
    }
}

/// Queries the unique Chromium CDP `targetId` for a tab WebView (`Target.getTargetInfo`)
/// so Ferrum tab IDs can be matched deterministically against Chromium targets.
pub fn query_cdp_target_id<F>(webview: &WebView, on_done: F)
where
    F: FnOnce(String) + 'static,
{
    let controller = webview.controller();
    let Ok(core) = (unsafe { controller.CoreWebView2() }) else {
        return;
    };
    call_cdp_method(&core, "Target.getTargetInfo", "{}", move |res| {
        if let Ok(v) = res {
            if let Some(tid) = v
                .get("targetInfo")
                .and_then(|ti| ti.get("targetId"))
                .and_then(|s| s.as_str())
            {
                if !tid.is_empty() {
                    on_done(tid.to_string());
                }
            }
        }
    });
}

/// Executes extension script code inside a dedicated CDP isolated world (`Page.createIsolatedWorld`
/// and `Runtime.evaluate` with `returnByValue: true, awaitPromise: true`) and returns the real
/// serialized JS result (or a clear error if CDP or the script fails).
pub fn execute_script_in_isolated_world<F>(
    webview: &WebView,
    world_name: &str,
    code: &str,
    on_done: F,
) where
    F: FnOnce(Result<serde_json::Value, String>) + 'static,
{
    let controller = webview.controller();
    let core = match unsafe { controller.CoreWebView2() } {
        Ok(c) => c,
        Err(_) => {
            on_done(Err("CoreWebView2 indisponible pour cet onglet".to_string()));
            return;
        }
    };
    let core_step2 = core.clone();
    let world_name_owned = world_name.to_string();
    let code_owned = code.to_string();
    let cb = Rc::new(RefCell::new(Some(on_done)));
    let cb_step1 = Rc::clone(&cb);

    call_cdp_method(&core, "Page.getFrameTree", "{}", move |ft_res| {
        let frame_id = match ft_res {
            Ok(v) => v
                .get("frameTree")
                .and_then(|ft| ft.get("frame"))
                .and_then(|f| f.get("id"))
                .and_then(|id| id.as_str())
                .map(|s| s.to_string()),
            Err(e) => {
                if let Some(f) = cb_step1.borrow_mut().take() {
                    f(Err(e));
                }
                return;
            }
        };
        let Some(frame_id) = frame_id else {
            if let Some(f) = cb_step1.borrow_mut().take() {
                f(Err("CDP Page.getFrameTree: frameId principal introuvable".to_string()));
            }
            return;
        };

        let create_params = serde_json::json!({
            "frameId": frame_id,
            "worldName": world_name_owned,
            "grantUniveralAccess": false
        })
        .to_string();
        let core_step3 = core_step2.clone();
        let cb_step2 = Rc::clone(&cb_step1);
        call_cdp_method(
            &core_step2,
            "Page.createIsolatedWorld",
            &create_params,
            move |iw_res| {
                let ctx_id = match iw_res {
                    Ok(v) => v.get("executionContextId").and_then(|id| id.as_i64()),
                    Err(e) => {
                        if let Some(f) = cb_step2.borrow_mut().take() {
                            f(Err(e));
                        }
                        return;
                    }
                };
                let Some(ctx_id) = ctx_id else {
                    if let Some(f) = cb_step2.borrow_mut().take() {
                        f(Err(
                            "CDP Page.createIsolatedWorld: executionContextId manquant".to_string()
                        ));
                    }
                    return;
                };

                let eval_params = serde_json::json!({
                    "expression": code_owned,
                    "contextId": ctx_id,
                    "returnByValue": true,
                    "awaitPromise": true
                })
                .to_string();
                let cb_step3 = Rc::clone(&cb_step2);
                call_cdp_method(&core_step3, "Runtime.evaluate", &eval_params, move |ev_res| {
                    let final_res = match ev_res {
                        Ok(v) => {
                            if let Some(exc) = v.get("exceptionDetails") {
                                let msg = exc
                                    .get("exception")
                                    .and_then(|e| e.get("description"))
                                    .and_then(|d| d.as_str())
                                    .or_else(|| exc.get("text").and_then(|t| t.as_str()))
                                    .unwrap_or("Exception JavaScript dans le script injecté");
                                Err(msg.to_string())
                            } else {
                                let val = v
                                    .get("result")
                                    .and_then(|r| r.get("value"))
                                    .cloned()
                                    .unwrap_or(serde_json::Value::Null);
                                Ok(val)
                            }
                        }
                        Err(e) => Err(e),
                    };
                    if let Some(f) = cb_step3.borrow_mut().take() {
                        f(final_res);
                    }
                });
            },
        );
    });
}

/// Returns how many live Chromium download operations (in-progress or paused) are active in this process.
pub fn active_download_count() -> usize {
    ACTIVE_DOWNLOAD_OPS.with(|map| {
        let map = map.borrow();
        let mut count = 0usize;
        for op in map.values() {
            unsafe {
                let mut st = COREWEBVIEW2_DOWNLOAD_STATE_COMPLETED;
                if op.State(&mut st).is_ok()
                    && (st == COREWEBVIEW2_DOWNLOAD_STATE_IN_PROGRESS
                        || st == COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED)
                {
                    count += 1;
                }
            }
        }
        count
    })
}
