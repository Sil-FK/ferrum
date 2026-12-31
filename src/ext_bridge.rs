use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::{
    atomic::{AtomicU64, Ordering},
    Arc, Condvar, Mutex, RwLock,
};
use std::time::Duration;
use uuid::Uuid;

/// Bump this version whenever `ferrum-chrome-shim.js` changes so Ferrum automatically clears
/// Chromium's cached MV3 Service Worker `ScriptCache` on startup before WebView2 boots.
pub const SHIM_VERSION: &str = "v16-real-apis-bm-hist-dl-notif-ctx-2026-12";

/// Live Chrome toolbar badge state (supports text, background color & text color).
#[derive(Debug, Clone, Default, Serialize)]
pub struct BadgeState {
    pub text: String,
    pub bg_color: String,
    pub text_color: String,
}

/// Chrome-compatible Tab snapshot shared lock-free between Rust main thread and the loopback RPC server.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BridgeTab {
    pub id: u64,
    pub index: usize,
    #[serde(rename = "windowId")]
    pub window_id: u64,
    pub active: bool,
    pub highlighted: bool,
    pub pinned: bool,
    pub incognito: bool,
    pub url: String,
    pub title: String,
    pub status: String, // "loading" | "complete"
    #[serde(rename = "favIconUrl")]
    pub fav_icon_url: String,
    #[serde(rename = "cdpTargetId", default)]
    pub cdp_target_id: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct BridgeTabEvent {
    pub seq: u64,
    pub kind: String, // "updated" | "removed" | "activated" | "created" | "action_clicked"
    pub tab_id: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_ext_id: Option<String>,
    pub tab: Option<BridgeTab>,
    pub change_info: Value,
}

/// Commands dispatched from Chrome extensions (popup or MV3 service worker) to the live Ferrum main thread.
#[derive(Debug, Clone)]
pub enum ExtBridgeCmd {
    ReloadTab {
        tab_id: Option<u64>,
        bypass_cache: bool,
    },
    UpdateTab {
        tab_id: Option<u64>,
        url: Option<String>,
        active: Option<bool>,
        pinned: Option<bool>,
    },
    CreateTab {
        url: String,
        active: bool,
        reply: std::sync::mpsc::SyncSender<Option<BridgeTab>>,
    },
    RemoveTabs {
        tab_ids: Vec<u64>,
    },
    ExecuteScript {
        tab_id: Option<u64>,
        world_name: String,
        code: String,
        reply: std::sync::mpsc::SyncSender<Result<Value, String>>,
    },
    InsertCss {
        tab_id: Option<u64>,
        css: String,
    },
    CaptureVisibleTab {
        jpeg: bool,
        reply: std::sync::mpsc::SyncSender<String>,
    },
    DownloadUrl {
        url: String,
        filename: String,
    },
    OpenDownloadsFolder,
    DownloadsSearch {
        query: String,
        limit: usize,
        reply: std::sync::mpsc::SyncSender<Vec<Value>>,
    },
    DownloadControl {
        action: String, // "pause" | "resume" | "cancel"
        id: String,
        reply: std::sync::mpsc::SyncSender<Result<(), String>>,
    },
    ShowNotification {
        title: String,
        message: String,
    },
    BookmarksOp {
        op: String,
        params: Value,
        reply: std::sync::mpsc::SyncSender<Result<Value, String>>,
    },
    HistoryOp {
        op: String,
        params: Value,
        reply: std::sync::mpsc::SyncSender<Result<Value, String>>,
    },
    SetActionBadge {
        ext_id: String,
        tab_id: Option<u64>,
        text: Option<String>,
        color: Option<String>,
        text_color: Option<String>,
    },
    SetDnrBadgeMode,
}

pub struct ExtBridge {
    pub port: u16,
    persist_tokens_to_disk: bool,
    ext_to_token: Arc<RwLock<HashMap<String, String>>>,
    token_to_ext: Arc<RwLock<HashMap<String, String>>>,
    tabs: Arc<RwLock<Vec<BridgeTab>>>,
    events: Arc<RwLock<Vec<BridgeTabEvent>>>,
    event_seq: Arc<AtomicU64>,
    event_notify: Arc<(Mutex<u64>, Condvar)>,
    pub badges: Arc<RwLock<HashMap<String, BadgeState>>>,
    pub tab_badges: Arc<RwLock<HashMap<(String, u64), BadgeState>>>,
    pub dnr_badge_exts: Arc<RwLock<HashSet<String>>>,
    #[allow(dead_code)]
    pub context_menus: Arc<RwLock<HashMap<String, Vec<Value>>>>,
    #[allow(dead_code)]
    pub notifications: Arc<RwLock<HashMap<String, HashMap<String, Value>>>>,
    #[allow(dead_code)]
    pub unsupported_calls: Arc<RwLock<Vec<String>>>,
}

impl ExtBridge {
    fn tokens_store_path() -> std::path::PathBuf {
        crate::config::data_dir().join(".ext_bridge_tokens.json")
    }

    fn generate_secret_token() -> String {
        format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple())
    }

    fn load_per_ext_tokens() -> (HashMap<String, String>, HashMap<String, String>) {
        // Retire and delete legacy shared token file so the old shared token can never be reused.
        let legacy_path = crate::config::data_dir().join(".ext_bridge_token");
        if legacy_path.exists() {
            let _ = std::fs::remove_file(&legacy_path);
        }

        let mut ext_to_token = HashMap::new();
        let mut token_to_ext = HashMap::new();
        let path = Self::tokens_store_path();
        if let Ok(raw) = std::fs::read_to_string(&path) {
            if let Ok(parsed) = serde_json::from_str::<HashMap<String, String>>(&raw) {
                for (eid, tok) in parsed {
                    let clean_eid = eid.trim();
                    let clean_tok = tok.trim();
                    if !clean_eid.is_empty()
                        && clean_tok.len() >= 32
                        && !token_to_ext.contains_key(clean_tok)
                    {
                        ext_to_token.insert(clean_eid.to_string(), clean_tok.to_string());
                        token_to_ext.insert(clean_tok.to_string(), clean_eid.to_string());
                    }
                }
            }
        }
        (ext_to_token, token_to_ext)
    }

    fn persist_tokens(map: &HashMap<String, String>) {
        let path = Self::tokens_store_path();
        if let Ok(json) = serde_json::to_string_pretty(map) {
            let tmp = path.with_extension("json.tmp");
            if std::fs::write(&tmp, &json).is_ok() {
                let _ = std::fs::remove_file(&path);
                if std::fs::rename(&tmp, &path).is_err() {
                    let _ = std::fs::write(&path, &json);
                    let _ = std::fs::remove_file(&tmp);
                }
            }
        }
    }

    /// Returns (or generates & persists) the unique 256-bit secret token bound server-side to `ext_id`.
    pub fn token_for_extension(&self, ext_id: &str) -> String {
        let clean = ext_id.trim();
        if let Some(existing) = self.ext_to_token.read().unwrap().get(clean).cloned() {
            return existing;
        }
        let mut e2t = self.ext_to_token.write().unwrap();
        let mut t2e = self.token_to_ext.write().unwrap();
        if let Some(existing) = e2t.get(clean).cloned() {
            return existing;
        }
        let tok = Self::generate_secret_token();
        e2t.insert(clean.to_string(), tok.clone());
        t2e.insert(tok.clone(), clean.to_string());
        if self.persist_tokens_to_disk {
            Self::persist_tokens(&e2t);
        }
        tok
    }

    /// Deterministic short fingerprint of the tokens for the active extensions (for `.ext_patch_sig`).
    pub fn tokens_fingerprint(&self, ext_ids: &[String]) -> String {
        let mut sorted = ext_ids.to_vec();
        sorted.sort_unstable();
        let mut hash: u64 = 0xcbf29ce484222325;
        for eid in sorted {
            let tok = self.token_for_extension(&eid);
            for b in eid.as_bytes().iter().chain(b":").chain(tok.as_bytes()).chain(b";") {
                hash ^= *b as u64;
                hash = hash.wrapping_mul(0x100000001b3);
            }
        }
        format!("{:016x}", hash)
    }

    pub fn start<F>(on_cmd: F) -> Self
    where
        F: Fn(ExtBridgeCmd) + Send + Sync + 'static,
    {
        Self::start_internal(on_cmd, true)
    }

    #[cfg(test)]
    fn start_ephemeral<F>(on_cmd: F) -> Self
    where
        F: Fn(ExtBridgeCmd) + Send + Sync + 'static,
    {
        Self::start_internal(on_cmd, false)
    }

    fn start_internal<F>(on_cmd: F, persist_tokens_to_disk: bool) -> Self
    where
        F: Fn(ExtBridgeCmd) + Send + Sync + 'static,
    {
        // Prefer deterministic local port 47891 so Chromium's cached MV3 Service Worker ScriptCache
        // always reaches the live bridge immediately across restarts; fall back to any free port!
        let listener = if persist_tokens_to_disk {
            (47891u16..47910u16)
                .find_map(|p| TcpListener::bind(("127.0.0.1", p)).ok())
                .or_else(|| TcpListener::bind("127.0.0.1:0").ok())
        } else {
            TcpListener::bind("127.0.0.1:0").ok()
        }
        .expect("Impossible d'ouvrir le pont local extensions");
        let port = listener.local_addr().map(|a| a.port()).unwrap_or(0);
        let (init_e2t, init_t2e) = if persist_tokens_to_disk {
            Self::load_per_ext_tokens()
        } else {
            (HashMap::new(), HashMap::new())
        };

        let ext_to_token = Arc::new(RwLock::new(init_e2t));
        let token_to_ext = Arc::new(RwLock::new(init_t2e));
        let tabs = Arc::new(RwLock::new(Vec::<BridgeTab>::new()));
        let events = Arc::new(RwLock::new(Vec::<BridgeTabEvent>::new()));
        let event_seq = Arc::new(AtomicU64::new(0));
        let event_notify = Arc::new((Mutex::new(0u64), Condvar::new()));
        let badges = Arc::new(RwLock::new(HashMap::<String, BadgeState>::new()));
        let tab_badges = Arc::new(RwLock::new(HashMap::<(String, u64), BadgeState>::new()));
        let dnr_badge_exts = Arc::new(RwLock::new(HashSet::<String>::new()));
        let context_menus = Arc::new(RwLock::new(HashMap::<String, Vec<Value>>::new()));
        let notifications = Arc::new(RwLock::new(HashMap::<String, HashMap<String, Value>>::new()));
        let unsupported_calls = Arc::new(RwLock::new(Vec::<String>::new()));

        let t2e_srv = Arc::clone(&token_to_ext);
        let tabs_srv = Arc::clone(&tabs);
        let events_srv = Arc::clone(&events);
        let notify_srv = Arc::clone(&event_notify);
        let badges_srv = Arc::clone(&badges);
        let tab_badges_srv = Arc::clone(&tab_badges);
        let dnr_srv = Arc::clone(&dnr_badge_exts);
        let cm_srv = Arc::clone(&context_menus);
        let notif_srv = Arc::clone(&notifications);
        let unsup_srv = Arc::clone(&unsupported_calls);
        let cb = Arc::new(on_cmd);

        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let _ = stream.set_read_timeout(Some(Duration::from_secs(20)));
                let _ = stream.set_write_timeout(Some(Duration::from_secs(20)));
                let t2e = Arc::clone(&t2e_srv);
                let t = Arc::clone(&tabs_srv);
                let ev = Arc::clone(&events_srv);
                let nf = Arc::clone(&notify_srv);
                let bg = Arc::clone(&badges_srv);
                let tbg = Arc::clone(&tab_badges_srv);
                let dnr = Arc::clone(&dnr_srv);
                let cm = Arc::clone(&cm_srv);
                let ntf = Arc::clone(&notif_srv);
                let unsup = Arc::clone(&unsup_srv);
                let cb_c = Arc::clone(&cb);
                std::thread::spawn(move || {
                    handle_http_conn(
                        stream, &t2e, &t, &ev, &nf, &bg, &tbg, &dnr, &cm, &ntf, &unsup, &*cb_c,
                    );
                });
            }
        });

        Self {
            port,
            persist_tokens_to_disk,
            ext_to_token,
            token_to_ext,
            tabs,
            events,
            event_seq,
            event_notify,
            badges,
            tab_badges,
            dnr_badge_exts,
            context_menus,
            notifications,
            unsupported_calls,
        }
    }

    pub fn base_url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    /// Dispatches a real `chrome.action.onClicked(tab)` event to a specific extension
    /// and immediately wakes any long-polling extension worker in < 0.1 ms!
    /// Returns the monotonic `seq` so the hidden `ferrum-relay.html` wake-up can deduplicate cleanly.
    pub fn trigger_action_click(&self, ext_id: &str, tab: BridgeTab) -> u64 {
        let seq = self.event_seq.fetch_add(1, Ordering::Relaxed) + 1;
        {
            let mut ev_list = self.events.write().unwrap();
            ev_list.push(BridgeTabEvent {
                seq,
                kind: "action_clicked".to_string(),
                tab_id: tab.id,
                target_ext_id: Some(ext_id.to_string()),
                tab: Some(tab),
                change_info: json!({}),
            });
            if ev_list.len() > 200 {
                let excess = ev_list.len() - 200;
                ev_list.drain(0..excess);
            }
        }
        let (lock, cvar) = &*self.event_notify;
        if let Ok(mut g) = lock.lock() {
            *g = seq;
            cvar.notify_all();
        }
        seq
    }

    /// Resolves effective toolbar badges `(text, bg_color, text_color)` for the active tab,
    /// combining per-tab badges, global badges, and live DNR blocked-count badges (uBlock Origin Lite, etc.).
    pub fn resolve_badges_for_tab(
        &self,
        active_tab_id: u64,
        dnr_blocked_count: u64,
    ) -> HashMap<String, (String, String, String)> {
        let mut out: HashMap<String, (String, String, String)> = HashMap::new();
        {
            let globals = self.badges.read().unwrap();
            for (eid, st) in globals.iter() {
                if !st.text.is_empty() {
                    out.insert(
                        eid.clone(),
                        (st.text.clone(), st.bg_color.clone(), st.text_color.clone()),
                    );
                }
            }
        }
        {
            let per_tab = self.tab_badges.read().unwrap();
            for ((eid, tid), st) in per_tab.iter() {
                if *tid == active_tab_id {
                    if st.text.is_empty() {
                        out.remove(eid);
                    } else {
                        out.insert(
                            eid.clone(),
                            (st.text.clone(), st.bg_color.clone(), st.text_color.clone()),
                        );
                    }
                }
            }
        }
        if dnr_blocked_count > 0 {
            let dnr_exts = self.dnr_badge_exts.read().unwrap();
            let count_txt = if dnr_blocked_count > 999 {
                "999+".to_string()
            } else {
                dnr_blocked_count.to_string()
            };
            for eid in dnr_exts.iter() {
                out.entry(eid.clone()).or_insert_with(|| {
                    (
                        count_txt.clone(),
                        "#f1f3f4".to_string(),
                        "#1f1f1f".to_string(),
                    )
                });
            }
        }
        out
    }

    pub fn update_tabs(&self, next: Vec<BridgeTab>) {
        let prev = self.tabs.read().unwrap().clone();
        *self.tabs.write().unwrap() = next.clone();

        let mut new_events = Vec::new();
        // Detect removed tabs
        for old in &prev {
            if !next.iter().any(|n| n.id == old.id) {
                let seq = self.event_seq.fetch_add(1, Ordering::Relaxed) + 1;
                new_events.push(BridgeTabEvent {
                    seq,
                    kind: "removed".to_string(),
                    tab_id: old.id,
                    target_ext_id: None,
                    tab: None,
                    change_info: json!({ "windowId": 1, "isWindowClosing": false }),
                });
            }
        }
        // Detect created / updated / activated tabs
        for cur in &next {
            match prev.iter().find(|o| o.id == cur.id) {
                None => {
                    let seq = self.event_seq.fetch_add(1, Ordering::Relaxed) + 1;
                    new_events.push(BridgeTabEvent {
                        seq,
                        kind: "created".to_string(),
                        tab_id: cur.id,
                        target_ext_id: None,
                        tab: Some(cur.clone()),
                        change_info: json!({}),
                    });
                }
                Some(old) => {
                    if cur.active && !old.active {
                        let seq = self.event_seq.fetch_add(1, Ordering::Relaxed) + 1;
                        new_events.push(BridgeTabEvent {
                            seq,
                            kind: "activated".to_string(),
                            tab_id: cur.id,
                            target_ext_id: None,
                            tab: Some(cur.clone()),
                            change_info: json!({ "tabId": cur.id, "windowId": 1 }),
                        });
                    }
                    if cur.url != old.url || cur.status != old.status || cur.title != old.title {
                        let mut ch = serde_json::Map::new();
                        if cur.status != old.status {
                            ch.insert("status".to_string(), json!(cur.status));
                        }
                        if cur.url != old.url {
                            ch.insert("url".to_string(), json!(cur.url));
                        }
                        if cur.title != old.title {
                            ch.insert("title".to_string(), json!(cur.title));
                        }
                        let seq = self.event_seq.fetch_add(1, Ordering::Relaxed) + 1;
                        new_events.push(BridgeTabEvent {
                            seq,
                            kind: "updated".to_string(),
                            tab_id: cur.id,
                            target_ext_id: None,
                            tab: Some(cur.clone()),
                            change_info: Value::Object(ch),
                        });
                    }
                }
            }
        }

        if !new_events.is_empty() {
            let last_seq = new_events.last().map(|e| e.seq).unwrap_or(0);
            {
                let mut ev_list = self.events.write().unwrap();
                ev_list.extend(new_events);
                if ev_list.len() > 200 {
                    let excess = ev_list.len() - 200;
                    ev_list.drain(0..excess);
                }
            }
            let (lock, cvar) = &*self.event_notify;
            if let Ok(mut g) = lock.lock() {
                *g = last_seq;
                cvar.notify_all();
            }
        }
    }

    /// Generates the self-contained `ferrum-chrome-shim.js` injected into both MV3 Service Workers
    /// and Extension Popups/Options pages so `chrome.tabs`, `chrome.scripting`, `chrome.alarms`,
    /// `chrome.windows`, and `chrome.action` work seamlessly in Ferrum!
    pub fn build_shim_js(&self, ferrum_ext_id: &str) -> String {
        let base_json = serde_json::to_string(&self.base_url()).unwrap_or_else(|_| "\"\"".into());
        let ext_token = self.token_for_extension(ferrum_ext_id);
        let token_json = serde_json::to_string(&ext_token).unwrap_or_else(|_| "\"\"".into());

        format!(
            r##"/* Ferrum Native Chrome Extension API Bridge (FERRUM_SHIM_VERSION: {shim_ver}) */
(function(G) {{
  // Strict origin guard: NEVER run on normal web pages or non-extension subframes
  // (e.g. if an extension tab navigates to https://... or embeds a third-party iframe).
  const __proto = (G.location && G.location.protocol) ? String(G.location.protocol).toLowerCase() : '';
  if (__proto !== 'chrome-extension:' && __proto !== 'extension:') return;

  if (G.__FERRUM_EXT_BRIDGE_READY__) return;
  G.__FERRUM_EXT_BRIDGE_READY__ = true;

  let activeBase = {base};
  const TOKEN = {token};
  let probePromise = null;

  async function probeLiveBase() {{
    if (probePromise) return probePromise;
    probePromise = (async () => {{
      const candidates = [activeBase];
      for (let p = 47891; p <= 47900; p++) {{
        const u = 'http://127.0.0.1:' + p;
        if (!candidates.includes(u)) candidates.push(u);
      }}
      for (const u of candidates) {{
        try {{
          const r = await fetch(u + '/rpc', {{
            method: 'POST',
            headers: {{ 'Content-Type': 'application/json', 'X-Ferrum-Token': TOKEN }},
            body: JSON.stringify({{ method: 'events.head', params: {{}} }})
          }});
          if (r && r.ok) {{
            activeBase = u;
            return u;
          }}
        }} catch(_) {{}}
      }}
      return activeBase;
    }})().finally(() => {{ probePromise = null; }});
    return probePromise;
  }}

  async function rpc(method, params) {{
    const body = JSON.stringify({{ method, params: params || {{}} }});
    const opts = {{
      method: 'POST',
      headers: {{ 'Content-Type': 'application/json', 'X-Ferrum-Token': TOKEN }},
      body
    }};
    const parseResp = async (res) => {{
      const d = await res.json();
      if (d && typeof d.error === 'string' && d.error) {{
        throw new Error(d.error);
      }}
      return (d && Object.prototype.hasOwnProperty.call(d, 'result')) ? d.result : d;
    }};
    try {{
      const r = await fetch(activeBase + '/rpc', opts);
      return await parseResp(r);
    }} catch(e) {{
      if (e && e.message && !/fetch|network|failed/i.test(e.message)) throw e;
      try {{
        const live = await probeLiveBase();
        if (live) {{
          const r2 = await fetch(live + '/rpc', opts);
          return await parseResp(r2);
        }}
      }} catch(e2) {{
        if (e2 && e2.message && !/fetch|network|failed/i.test(e2.message)) throw e2;
      }}
      return null;
    }}
  }}

  let syntheticLastError = null;

  function wrapAsync(promise, cb) {{
    if (typeof cb === 'function') {{
      promise.then(
        res => {{
          syntheticLastError = null;
          try {{ cb(res); }} catch(_) {{}}
        }},
        err => {{
          syntheticLastError = {{ message: String((err && err.message) || err || 'Unknown error') }};
          try {{ cb(undefined); }} catch(_) {{}} finally {{ syntheticLastError = null; }}
        }}
      );
      return undefined;
    }}
    return promise;
  }}

  function makeEvent() {{
    const listeners = new Set();
    return {{
      addListener(fn) {{ if (typeof fn === 'function') listeners.add(fn); }},
      removeListener(fn) {{ listeners.delete(fn); }},
      hasListener(fn) {{ return listeners.has(fn); }},
      hasListeners() {{ return listeners.size > 0; }},
      _emit(...args) {{
        listeners.forEach(fn => {{ try {{ fn(...args); }} catch(_) {{}} }});
      }}
    }};
  }}

  const rawChrome = G.chrome || {{}};
  const EXT_RUNTIME_ID = (rawChrome.runtime && rawChrome.runtime.id) || '';
  const EXT_DISPLAY_NAME = (() => {{
    try {{
      const mf = (rawChrome.runtime && typeof rawChrome.runtime.getManifest === 'function')
        ? (rawChrome.runtime.getManifest() || {{}})
        : {{}};
      return String(mf.name || EXT_RUNTIME_ID || 'unknown-extension');
    }} catch(_) {{ return EXT_RUNTIME_ID || 'unknown-extension'; }}
  }})();

  const loggedUnsupported = new Set();
  function unsupportedApi(apiName, methodName, cb) {{
    const full = 'chrome.' + apiName + '.' + methodName;
    const msg = 'Ferrum: ' + full + ' is not supported in WebView2 (extension: ' + EXT_DISPLAY_NAME + ')';
    try {{ console.warn('[Ferrum ExtBridge] ' + msg); }} catch(_) {{}}
    if (!loggedUnsupported.has(full)) {{
      loggedUnsupported.add(full);
      try {{
        rpc('bridge.logUnsupported', {{ api: full, extName: EXT_DISPLAY_NAME }}).catch(() => {{}});
      }} catch(_) {{}}
    }}
    return wrapAsync(Promise.reject(new Error(msg)), cb);
  }}

  // Deterministic bidirectional mapping between Chromium WebView2 native tab IDs and Ferrum tab IDs:
  // 1. Primary: match `chrome.debugger.getTargets()` target.id === bridgeTab.cdpTargetId (when debugger API is granted).
  // 2. Secondary: bind sender.tab.id ONLY when a single unambiguous Ferrum tab matches (url + title + active).
  //    NEVER blindly fall back to a stale native tab ID from a different tab!
  const ferrumTabIdByNative = new Map();
  const nativeTabIdByFerrum = new Map();
  const pendingSenderTabs = new Map(); // nativeTabId -> (url, title)
  let lastTabsSnapshot = [];

  function bindTabIds(nativeId, ferrumId) {{
    if (typeof nativeId !== 'number' || nativeId <= 0 || typeof ferrumId !== 'number' || ferrumId <= 0) return;
    const prevFerrum = ferrumTabIdByNative.get(nativeId);
    if (prevFerrum != null && prevFerrum !== ferrumId) nativeTabIdByFerrum.delete(prevFerrum);
    const prevNative = nativeTabIdByFerrum.get(ferrumId);
    if (prevNative != null && prevNative !== nativeId) ferrumTabIdByNative.delete(prevNative);
    ferrumTabIdByNative.set(nativeId, ferrumId);
    nativeTabIdByFerrum.set(ferrumId, nativeId);
  }}

  function unbindFerrumTab(ferrumId) {{
    const nid = nativeTabIdByFerrum.get(ferrumId);
    if (nid != null) {{
      nativeTabIdByFerrum.delete(ferrumId);
      ferrumTabIdByNative.delete(nid);
      pendingSenderTabs.delete(nid);
    }}
  }}

  function reconcileTabMappings(tabsArr) {{
    if (!Array.isArray(tabsArr)) return;
    lastTabsSnapshot = tabsArr;
    // Match pending sender.tab observations ONLY when unambiguous
    pendingSenderTabs.forEach((info, nid) => {{
      if (ferrumTabIdByNative.has(nid)) return;
      const byUrl = tabsArr.filter(t => t && t.url && t.url === info.url);
      if (byUrl.length === 1) {{
        bindTabIds(nid, byUrl[0].id);
      }} else if (byUrl.length > 1 && info.title) {{
        const byTitle = byUrl.filter(t => t.title === info.title);
        if (byTitle.length === 1) bindTabIds(nid, byTitle[0].id);
      }}
    }});
    // Primary deterministic CDP targetId mapping when chrome.debugger.getTargets is available
    try {{
      if (rawChrome.debugger && typeof rawChrome.debugger.getTargets === 'function') {{
        rawChrome.debugger.getTargets((targets) => {{
          if (!Array.isArray(targets)) return;
          for (const tgt of targets) {{
            if (!tgt || !tgt.id || typeof tgt.tabId !== 'number' || tgt.tabId <= 0) continue;
            const hit = lastTabsSnapshot.find(t => t && t.cdpTargetId && t.cdpTargetId === tgt.id);
            if (hit) bindTabIds(tgt.tabId, hit.id);
          }}
        }});
      }}
    }} catch(_) {{}}
  }}

  function recordSenderTab(sender) {{
    try {{
      if (sender && sender.tab && typeof sender.tab.id === 'number' && sender.tab.id > 0) {{
        pendingSenderTabs.set(sender.tab.id, {{
          url: sender.tab.url || '',
          title: sender.tab.title || ''
        }});
        if (lastTabsSnapshot.length) reconcileTabMappings(lastTabsSnapshot);
      }}
    }} catch(_) {{}}
  }}

  function toFerrumTabId(tid) {{
    if (tid == null) return null;
    const n = Number(tid);
    return ferrumTabIdByNative.has(n) ? ferrumTabIdByNative.get(n) : n;
  }}

  function toNativeTabId(tid) {{
    if (tid == null) return null;
    const n = Number(tid);
    if (ferrumTabIdByNative.has(n)) return n;
    if (nativeTabIdByFerrum.has(n)) return nativeTabIdByFerrum.get(n);
    return null;
  }}

  function parseBadgeColor(color) {{
    if (typeof color === 'string') return color;
    if (Array.isArray(color) && color.length >= 3) {{
      return 'rgb(' + color.slice(0, 3).map(v => Math.max(0, Math.min(255, Number(v) || 0))).join(',') + ')';
    }}
    return '';
  }}

  // ---------- 1. chrome.tabs (Full real-time bridge to Ferrum Rust tabs!) ----------
  const onUpdated = makeEvent();
  const onRemoved = makeEvent();
  const onActivated = makeEvent();
  const onCreated = makeEvent();
  const onActionClicked = makeEvent();

  const tabsApi = {{
    query(queryInfo, cb) {{
      if (typeof queryInfo === 'function') {{ cb = queryInfo; queryInfo = {{}}; }}
      return wrapAsync(rpc('tabs.query', queryInfo || {{}}).then(r => {{
        const arr = Array.isArray(r) ? r : [];
        reconcileTabMappings(arr);
        return arr;
      }}), cb);
    }},
    get(tabId, cb) {{
      return wrapAsync(rpc('tabs.get', {{ tabId: toFerrumTabId(tabId) }}), cb);
    }},
    getCurrent(cb) {{
      return wrapAsync(rpc('tabs.query', {{ active: true, currentWindow: true }}).then(a => (a && a[0]) || null), cb);
    }},
    reload(tabId, reloadProperties, cb) {{
      if (typeof tabId === 'function') {{ cb = tabId; tabId = null; reloadProperties = {{}}; }}
      else if (typeof tabId === 'object' && tabId !== null) {{ cb = reloadProperties; reloadProperties = tabId; tabId = null; }}
      else if (typeof reloadProperties === 'function') {{ cb = reloadProperties; reloadProperties = {{}}; }}
      const bypassCache = !!(reloadProperties && reloadProperties.bypassCache);
      return wrapAsync(rpc('tabs.reload', {{ tabId: toFerrumTabId(tabId), bypassCache }}), cb);
    }},
    update(tabId, updateProperties, cb) {{
      if (typeof tabId === 'object' && tabId !== null) {{ cb = updateProperties; updateProperties = tabId; tabId = null; }}
      if (typeof updateProperties === 'function') {{ cb = updateProperties; updateProperties = {{}}; }}
      return wrapAsync(rpc('tabs.update', {{ tabId: toFerrumTabId(tabId), ...(updateProperties || {{}}) }}), cb);
    }},
    create(createProperties, cb) {{
      if (typeof createProperties === 'function') {{ cb = createProperties; createProperties = {{}}; }}
      return wrapAsync(rpc('tabs.create', createProperties || {{}}), cb);
    }},
    remove(tabIds, cb) {{
      const ids = (Array.isArray(tabIds) ? tabIds : [tabIds]).map(toFerrumTabId).filter(x => x != null);
      ids.forEach(unbindFerrumTab);
      return wrapAsync(rpc('tabs.remove', {{ tabIds: ids }}), cb);
    }},
    sendMessage(tabId, message, options, cb) {{
      if (typeof options === 'function') {{ cb = options; options = undefined; }}
      const nativeId = toNativeTabId(tabId);
      const p = (async () => {{
        if (rawChrome.tabs && typeof rawChrome.tabs.sendMessage === 'function' && nativeId != null) {{
          return await new Promise((resolve, reject) => {{
            try {{
              const done = (r) => {{
                if (rawChrome.runtime && rawChrome.runtime.lastError) {{
                  reject(new Error(rawChrome.runtime.lastError.message || 'tabs.sendMessage failed'));
                }} else {{
                  resolve(r);
                }}
              }};
              if (options !== undefined) rawChrome.tabs.sendMessage(nativeId, message, options, done);
              else rawChrome.tabs.sendMessage(nativeId, message, done);
            }} catch(err) {{ reject(err); }}
          }});
        }}
        throw new Error('Could not establish connection. Receiving end does not exist.');
      }})();
      return wrapAsync(p, cb);
    }},
    connect(tabId, connectInfo) {{
      const nativeId = toNativeTabId(tabId);
      if (rawChrome.tabs && typeof rawChrome.tabs.connect === 'function' && nativeId != null) {{
        try {{
          return connectInfo !== undefined
            ? rawChrome.tabs.connect(nativeId, connectInfo)
            : rawChrome.tabs.connect(nativeId);
        }} catch(_) {{}}
      }}
      const onDisconnect = makeEvent();
      const port = {{
        name: (connectInfo && connectInfo.name) || '',
        onMessage: makeEvent(),
        onDisconnect,
        postMessage() {{ throw new Error('Attempting to use a disconnected port object'); }},
        disconnect() {{}}
      }};
      setTimeout(() => {{
        syntheticLastError = {{ message: 'Could not establish connection. Receiving end does not exist.' }};
        try {{ onDisconnect._emit(port); }} finally {{ syntheticLastError = null; }}
      }}, 0);
      return port;
    }},
    captureVisibleTab(winId, opts, cb) {{
      if (typeof winId === 'function') {{ cb = winId; opts = {{}}; }}
      else if (typeof winId === 'object' && winId !== null) {{ cb = opts; opts = winId; }}
      else if (typeof opts === 'function') {{ cb = opts; opts = {{}}; }}
      const fmt = (opts && opts.format === 'jpeg') ? 'jpeg' : 'png';
      return wrapAsync(rpc('tabs.captureVisibleTab', {{ format: fmt }}).then(u => {{
        if (typeof u === 'string' && u.length > 0) return u;
        throw new Error('Ferrum: captureVisibleTab failed');
      }}), cb);
    }},
    MAX_CAPTURE_VISIBLE_TAB_CALLS_PER_SECOND: 2,
    goBack(_tabId, cb) {{ if (typeof _tabId === 'function') cb = _tabId; return unsupportedApi('tabs', 'goBack', cb); }},
    goForward(_tabId, cb) {{ if (typeof _tabId === 'function') cb = _tabId; return unsupportedApi('tabs', 'goForward', cb); }},
    duplicate(_tabId, cb) {{ return unsupportedApi('tabs', 'duplicate', cb); }},
    move(_tabIds, _props, cb) {{ if (typeof _props === 'function') cb = _props; return unsupportedApi('tabs', 'move', cb); }},
    discard(_tabId, cb) {{ if (typeof _tabId === 'function') cb = _tabId; return unsupportedApi('tabs', 'discard', cb); }},
    highlight(_info, cb) {{ return unsupportedApi('tabs', 'highlight', cb); }},
    detectLanguage(_tabId, cb) {{ if (typeof _tabId === 'function') cb = _tabId; return unsupportedApi('tabs', 'detectLanguage', cb); }},
    getZoom(_tabId, cb) {{ if (typeof _tabId === 'function') cb = _tabId; return unsupportedApi('tabs', 'getZoom', cb); }},
    setZoom(_tabId, _factor, cb) {{ if (typeof _factor === 'function') cb = _factor; return unsupportedApi('tabs', 'setZoom', cb); }},
    group(_opts, cb) {{ if (typeof _opts === 'function') cb = _opts; return unsupportedApi('tabs', 'group', cb); }},
    ungroup(_tabIds, cb) {{ if (typeof _tabIds === 'function') cb = _tabIds; return unsupportedApi('tabs', 'ungroup', cb); }},
    onUpdated,
    onRemoved,
    onActivated,
    onCreated,
    onReplaced: makeEvent(),
    onMoved: makeEvent(),
    onAttached: makeEvent(),
    onDetached: makeEvent(),
    onHighlighted: makeEvent(),
    onZoomChange: makeEvent(),
    TAB_ID_NONE: -1
  }};

  // Deduplicate action.onClicked events delivered via both HTTP long-poll and hidden ferrum-relay.html SW wake-up
  const seenActionSeqs = new Set();
  function dispatchActionClicked(seq, rawTab) {{
    if (!rawTab) return;
    if (typeof seq === 'number' && seq > 0) {{
      if (seenActionSeqs.has(seq)) return;
      seenActionSeqs.add(seq);
      if (seenActionSeqs.size > 200) {{
        const first = seenActionSeqs.values().next().value;
        seenActionSeqs.delete(first);
      }}
    }}
    const tab = {{ ...rawTab }};
    const mappedNative = nativeTabIdByFerrum.get(tab.id);
    if (mappedNative != null) tab.id = mappedNative;
    onActionClicked._emit(tab);
  }}

  // Zero-CPU HTTP Long-Poll event pump (sleeps on Rust Condvar with 0.00% CPU when idle,
  // and wakes in < 0.1ms the instant an action click or tab event occurs!)
  let lastEventSeq = -1;
  let pumpRunning = false;
  function hasAnyEventListener() {{
    return onUpdated.hasListeners() || onRemoved.hasListeners() || onActivated.hasListeners() || onCreated.hasListeners() || onActionClicked.hasListeners();
  }}
  async function runEventPump() {{
    if (pumpRunning) return;
    pumpRunning = true;
    try {{
      while (hasAnyEventListener()) {{
        if (lastEventSeq < 0) {{
          const seq = await rpc('events.head', {{}});
          lastEventSeq = (typeof seq === 'number' && seq >= 0) ? seq : 0;
        }}
        const evs = await rpc('events.poll', {{ since: lastEventSeq, waitMs: 12000 }});
        if (Array.isArray(evs) && evs.length) {{
          for (const ev of evs) {{
            if (ev.seq > lastEventSeq) lastEventSeq = ev.seq;
            if (ev.kind === 'action_clicked' && ev.tab) {{
              dispatchActionClicked(ev.seq, ev.tab);
            }} else if (ev.kind === 'updated' && ev.tab) {{
              onUpdated._emit(ev.tab_id, ev.change_info || {{}}, ev.tab);
            }} else if (ev.kind === 'removed') {{
              unbindFerrumTab(ev.tab_id);
              onRemoved._emit(ev.tab_id, ev.change_info || {{}});
            }} else if (ev.kind === 'activated') {{
              onActivated._emit(ev.change_info || {{ tabId: ev.tab_id, windowId: 1 }});
            }} else if (ev.kind === 'created' && ev.tab) {{
              onCreated._emit(ev.tab);
            }}
          }}
        }} else if (evs === null) {{
          await new Promise(r => setTimeout(r, 1500));
        }}
      }}
    }} finally {{
      pumpRunning = false;
    }}
  }}
  // Hook addListener on all 5 bridged events so the long-poll pump ONLY starts if an extension actually subscribes!
  [onUpdated, onRemoved, onActivated, onCreated, onActionClicked].forEach(evObj => {{
    const origAdd = evObj.addListener;
    evObj.addListener = function(fn) {{
      origAdd.call(evObj, fn);
      if (!pumpRunning) runEventPump();
    }};
  }});

  // ---------- 2. chrome.scripting (Native first; CDP Page.createIsolatedWorld + real return value fallback!) ----------
  async function loadExtFiles(files) {{
    const chunks = [];
    for (const f of files) {{
      const clean = String(f || '').replace(/^\/+/, '');
      const u = (rawChrome.runtime && typeof rawChrome.runtime.getURL === 'function')
        ? rawChrome.runtime.getURL(clean)
        : ('/' + clean);
      const res = await fetch(u);
      if (!res || !res.ok) throw new Error('Ferrum: unable to load script file ' + clean);
      chunks.push(await res.text());
    }}
    return chunks.join('\n');
  }}

  const scriptingOverrides = {{
    executeScript(injection, cb) {{
      const target = (injection && injection.target) || {{}};
      const rawTid = target.tabId != null ? Number(target.tabId) : null;
      const tabId = toFerrumTabId(rawTid);
      const nativeTid = toNativeTabId(rawTid);

      const runBridge = async () => {{
        let code = '';
        if (injection && Array.isArray(injection.files) && injection.files.length) {{
          code = await loadExtFiles(injection.files);
        }} else if (injection && typeof injection.func === 'function') {{
          const argsJson = JSON.stringify(Array.isArray(injection.args) ? injection.args : []);
          code = '(' + injection.func.toString() + ').apply(null, ' + argsJson + ')';
        }} else if (injection && typeof injection.code === 'string') {{
          code = injection.code;
        }} else {{
          throw new Error('Ferrum: scripting.executeScript requires func, files, or code');
        }}
        const resVal = await rpc('scripting.executeScript', {{ tabId, code }});
        return [{{ frameId: 0, result: resVal }}];
      }};

      const p = (async () => {{
        if (rawChrome.scripting && typeof rawChrome.scripting.executeScript === 'function' && nativeTid != null) {{
          try {{
            const nativeInj = {{ ...injection, target: {{ ...target, tabId: nativeTid }} }};
            const nativeRes = await new Promise((resolve, reject) => {{
              try {{
                rawChrome.scripting.executeScript(nativeInj, (r) => {{
                  if (rawChrome.runtime && rawChrome.runtime.lastError) reject(rawChrome.runtime.lastError);
                  else resolve(r);
                }});
              }} catch(err) {{ reject(err); }}
            }});
            if (Array.isArray(nativeRes) && nativeRes.length > 0) return nativeRes;
          }} catch(_) {{}}
        }}
        return runBridge();
      }})();
      return wrapAsync(p, cb);
    }},
    insertCSS(injection, cb) {{
      const target = (injection && injection.target) || {{}};
      const tabId = toFerrumTabId(target.tabId);
      const p = (async () => {{
        let css = (injection && injection.css) || '';
        if (!css && injection && Array.isArray(injection.files) && injection.files.length) {{
          css = await loadExtFiles(injection.files);
        }}
        if (!css) throw new Error('Ferrum: scripting.insertCSS requires css or files');
        await rpc('scripting.insertCSS', {{ tabId, css }});
      }})();
      return wrapAsync(p, cb);
    }}
  }};

  const scriptingFallback = {{
    removeCSS(_injection, cb) {{ if (typeof _injection === 'function') cb = _injection; return unsupportedApi('scripting', 'removeCSS', cb); }},
    registerContentScripts(_s, cb) {{ if (typeof _s === 'function') cb = _s; return unsupportedApi('scripting', 'registerContentScripts', cb); }},
    unregisterContentScripts(f, cb) {{ if (typeof f === 'function') cb = f; return unsupportedApi('scripting', 'unregisterContentScripts', cb); }},
    getRegisteredContentScripts(f, cb) {{ if (typeof f === 'function') cb = f; return unsupportedApi('scripting', 'getRegisteredContentScripts', cb); }},
    updateContentScripts(_s, cb) {{ if (typeof _s === 'function') cb = _s; return unsupportedApi('scripting', 'updateContentScripts', cb); }}
  }};

  // ---------- 3. chrome.windows ----------
  const windowsApi = {{
    WINDOW_ID_CURRENT: -2,
    WINDOW_ID_NONE: -1,
    get(windowId, getInfo, cb) {{
      if (typeof getInfo === 'function') {{ cb = getInfo; }}
      return wrapAsync(rpc('windows.get', {{ windowId: Number(windowId) || 1 }}), cb);
    }},
    getCurrent(getInfo, cb) {{
      if (typeof getInfo === 'function') {{ cb = getInfo; }}
      return wrapAsync(rpc('windows.get', {{ windowId: 1 }}), cb);
    }},
    getLastFocused(getInfo, cb) {{
      if (typeof getInfo === 'function') {{ cb = getInfo; }}
      return wrapAsync(rpc('windows.get', {{ windowId: 1 }}), cb);
    }},
    getAll(getInfo, cb) {{
      if (typeof getInfo === 'function') {{ cb = getInfo; }}
      return wrapAsync(rpc('windows.get', {{ windowId: 1 }}).then(w => w ? [w] : []), cb);
    }},
    update(windowId, info, cb) {{
      if (typeof info === 'function') {{ cb = info; }}
      return wrapAsync(rpc('windows.get', {{ windowId: Number(windowId) || 1 }}), cb);
    }},
    create(createData, cb) {{
      if (typeof createData === 'function') {{ cb = createData; createData = {{}}; }}
      const u = (createData && typeof createData.url === 'string')
        ? createData.url
        : (Array.isArray(createData && createData.url) ? createData.url[0] : 'ferrum://newtab');
      const p = (async () => {{
        const createdTab = await rpc('tabs.create', {{ url: u || 'ferrum://newtab', active: true }});
        const win = await rpc('windows.get', {{ windowId: 1 }});
        if (win && createdTab && createdTab.id) {{
          const list = Array.isArray(win.tabs) ? win.tabs : [];
          if (!list.some(t => t && t.id === createdTab.id)) list.push(createdTab);
          win.tabs = list;
        }}
        return win;
      }})();
      return wrapAsync(p, cb);
    }},
    remove(_windowId, cb) {{ return unsupportedApi('windows', 'remove', cb); }},
    onFocusChanged: makeEvent(),
    onRemoved: makeEvent(),
    onCreated: makeEvent(),
    onBoundsChanged: makeEvent()
  }};

  // ---------- 4. chrome.action (Live per-tab toolbar badge + onClicked on Ferrum's extension icon!) ----------
  let badgeTextCache = '';
  let badgeColorCache = '#1a73e8';
  let badgeTextColorCache = '';
  let titleCache = '';
  let popupCache = '';
  const actionApi = {{
    setBadgeText(details, cb) {{
      if (typeof details === 'function') {{ cb = details; details = {{}}; }}
      const txt = (details && details.text != null) ? String(details.text) : '';
      const tid = details && details.tabId != null ? toFerrumTabId(details.tabId) : null;
      if (tid == null) badgeTextCache = txt;
      return wrapAsync(rpc('action.setBadge', {{ tabId: tid, text: txt }}), cb);
    }},
    getBadgeText(details, cb) {{ if (typeof details === 'function') cb = details; return wrapAsync(Promise.resolve(badgeTextCache), cb); }},
    setBadgeBackgroundColor(details, cb) {{
      if (typeof details === 'function') {{ cb = details; details = {{}}; }}
      const col = parseBadgeColor(details && details.color) || '#1a73e8';
      const tid = details && details.tabId != null ? toFerrumTabId(details.tabId) : null;
      if (tid == null) badgeColorCache = col;
      return wrapAsync(rpc('action.setBadge', {{ tabId: tid, color: col }}), cb);
    }},
    getBadgeBackgroundColor(d, cb) {{ if (typeof d === 'function') cb = d; return wrapAsync(Promise.resolve(badgeColorCache), cb); }},
    setBadgeTextColor(details, cb) {{
      if (typeof details === 'function') {{ cb = details; details = {{}}; }}
      const col = parseBadgeColor(details && details.color);
      const tid = details && details.tabId != null ? toFerrumTabId(details.tabId) : null;
      if (tid == null) badgeTextColorCache = col;
      return wrapAsync(rpc('action.setBadge', {{ tabId: tid, textColor: col }}), cb);
    }},
    getBadgeTextColor(d, cb) {{ if (typeof d === 'function') cb = d; return wrapAsync(Promise.resolve(badgeTextColorCache || [255, 255, 255, 255]), cb); }},
    setTitle(details, cb) {{ if (typeof details === 'function') cb = details; else if (details && details.title != null) titleCache = String(details.title); return wrapAsync(Promise.resolve(), cb); }},
    getTitle(d, cb) {{ if (typeof d === 'function') cb = d; return wrapAsync(Promise.resolve(titleCache), cb); }},
    setPopup(details, cb) {{ if (typeof details === 'function') cb = details; else if (details && details.popup != null) popupCache = String(details.popup); return wrapAsync(Promise.resolve(), cb); }},
    getPopup(d, cb) {{ if (typeof d === 'function') cb = d; return wrapAsync(Promise.resolve(popupCache), cb); }},
    setIcon(_d, cb) {{ if (typeof _d === 'function') cb = _d; return wrapAsync(Promise.resolve(), cb); }},
    enable(t, cb) {{ if (typeof t === 'function') cb = t; return wrapAsync(Promise.resolve(), cb); }},
    disable(t, cb) {{ if (typeof t === 'function') cb = t; return wrapAsync(Promise.resolve(), cb); }},
    isEnabled(t, cb) {{ if (typeof t === 'function') cb = t; return wrapAsync(Promise.resolve(true), cb); }},
    openPopup(o, cb) {{ if (typeof o === 'function') cb = o; return wrapAsync(Promise.resolve(), cb); }},
    onClicked: onActionClicked
  }};

  // ---------- 5. chrome.alarms (UNCONDITIONAL high-precision timer engine!) ----------
  // Supports sub-minute intervals (0.1s / 1s / 5s / 10s) reliably inside WebView2 Service Workers!
  const alarmMap = new Map();
  const timerMap = new Map();
  const onAlarm = makeEvent();

  function scheduleAlarm(alarm) {{
    if (timerMap.has(alarm.name)) {{
      clearTimeout(timerMap.get(alarm.name));
      timerMap.delete(alarm.name);
    }}
    const delayMs = Math.max(50, alarm.scheduledTime - Date.now());
    const tid = setTimeout(() => {{
      timerMap.delete(alarm.name);
      if (alarm.periodInMinutes && alarm.periodInMinutes > 0) {{
        alarm.scheduledTime = Date.now() + alarm.periodInMinutes * 60000;
        scheduleAlarm(alarm);
      }} else {{
        alarmMap.delete(alarm.name);
      }}
      onAlarm._emit({{ ...alarm }});
    }}, delayMs);
    timerMap.set(alarm.name, tid);
  }}

  const alarmsFallback = {{
    create(name, info, cb) {{
      if (typeof name === 'object' && name !== null) {{ cb = info; info = name; name = ''; }}
      info = info || {{}};
      let when = Date.now();
      if (typeof info.when === 'number') when = info.when;
      else if (typeof info.delayInMinutes === 'number') when = Date.now() + info.delayInMinutes * 60000;
      else if (typeof info.periodInMinutes === 'number') when = Date.now() + info.periodInMinutes * 60000;
      const alarm = {{
        name: String(name || ''),
        scheduledTime: when,
        periodInMinutes: typeof info.periodInMinutes === 'number' ? info.periodInMinutes : undefined
      }};
      alarmMap.set(alarm.name, alarm);
      scheduleAlarm(alarm);
      return wrapAsync(Promise.resolve(), cb);
    }},
    get(name, cb) {{
      if (typeof name === 'function') {{ cb = name; name = ''; }}
      return wrapAsync(Promise.resolve(alarmMap.get(String(name || ''))), cb);
    }},
    getAll(cb) {{ return wrapAsync(Promise.resolve(Array.from(alarmMap.values())), cb); }},
    clear(name, cb) {{
      if (typeof name === 'function') {{ cb = name; name = ''; }}
      const k = String(name || '');
      const existed = alarmMap.delete(k);
      if (timerMap.has(k)) {{ clearTimeout(timerMap.get(k)); timerMap.delete(k); }}
      return wrapAsync(Promise.resolve(existed), cb);
    }},
    clearAll(cb) {{
      timerMap.forEach(t => clearTimeout(t));
      timerMap.clear();
      alarmMap.clear();
      return wrapAsync(Promise.resolve(true), cb);
    }},
    onAlarm
  }};
  const alarmsApi = mergeNative(rawChrome.alarms, alarmsFallback);

  // ---------- 6. chrome.permissions (UNCONDITIONAL auto-grant — WebView2 has no Chrome permission modal!) ----------
  // ---------- 6. chrome.permissions (Native WebView2 API first; honest manifest-backed fallback!) ----------
  function readManifestGrantedPermissions() {{
    const perms = new Set();
    const origins = new Set();
    try {{
      const mf = (rawChrome.runtime && typeof rawChrome.runtime.getManifest === 'function')
        ? (rawChrome.runtime.getManifest() || {{}})
        : {{}};
      const addOrigin = (o) => {{
        if (typeof o !== 'string' || !o || o === 'http://127.0.0.1/*') return;
        origins.add(o);
      }};
      if (Array.isArray(mf.permissions)) {{
        for (const p of mf.permissions) {{
          if (typeof p !== 'string' || !p) continue;
          if (p === '<all_urls>' || p.includes('://')) addOrigin(p);
          else perms.add(p);
        }}
      }}
      if (Array.isArray(mf.host_permissions)) {{
        for (const h of mf.host_permissions) addOrigin(h);
      }}
    }} catch(_) {{}}
    return {{ permissions: Array.from(perms), origins: Array.from(origins) }};
  }}

  function originPatternCovers(grantedPattern, requestedOrigin) {{
    if (grantedPattern === requestedOrigin) return true;
    if (grantedPattern === '<all_urls>') {{
      return requestedOrigin === '<all_urls>' || /^(https?|file|ftp|\*):\/\//i.test(requestedOrigin);
    }}
    if (grantedPattern === '*://*/*') {{
      return /^(https?|\*):\/\//i.test(requestedOrigin);
    }}
    if (grantedPattern.endsWith('/*')) {{
      const prefix = grantedPattern.slice(0, -1);
      if (requestedOrigin.startsWith(prefix)) return true;
    }}
    return false;
  }}

  function checkManifestContains(query) {{
    const granted = readManifestGrantedPermissions();
    const reqPerms = Array.isArray(query && query.permissions) ? query.permissions : [];
    const reqOrigins = Array.isArray(query && query.origins) ? query.origins : [];
    for (const p of reqPerms) {{
      if (!granted.permissions.includes(p)) return false;
    }}
    for (const o of reqOrigins) {{
      if (!granted.origins.some(g => originPatternCovers(g, o))) return false;
    }}
    return true;
  }}

  const permOnAdded = makeEvent();
  const permOnRemoved = makeEvent();
  const permissionsFallback = {{
    contains(query, cb) {{
      return wrapAsync(Promise.resolve(checkManifestContains(query || {{}})), cb);
    }},
    request(query, cb) {{
      // Never lie and pretend an ungranted optional permission was granted when no native prompt exists.
      return wrapAsync(Promise.resolve(checkManifestContains(query || {{}})), cb);
    }},
    remove(_query, cb) {{
      // Static manifest permissions cannot be revoked without native Chromium chrome.permissions.remove.
      return wrapAsync(Promise.resolve(false), cb);
    }},
    getAll(cb) {{
      return wrapAsync(Promise.resolve(readManifestGrantedPermissions()), cb);
    }},
    onAdded: permOnAdded,
    onRemoved: permOnRemoved
  }};

  // ---------- 7. Fallback stubs (merged UNDER native Chromium APIs when present!) ----------
  function mergeNative(nativeObj, fallbackObj) {{
    if (!nativeObj || typeof nativeObj !== 'object') return fallbackObj;
    const target = {{}};
    return new Proxy(target, {{
      get(_t, prop) {{
        if (prop in nativeObj && nativeObj[prop] !== undefined) {{
          const v = nativeObj[prop];
          return typeof v === 'function' ? v.bind(nativeObj) : v;
        }}
        return fallbackObj[prop];
      }},
      has(_t, prop) {{
        return (prop in nativeObj) || (prop in fallbackObj);
      }},
      ownKeys() {{
        return Array.from(new Set([...Reflect.ownKeys(nativeObj), ...Reflect.ownKeys(fallbackObj)]));
      }},
      getOwnPropertyDescriptor(_t, prop) {{
        if ((prop in nativeObj) || (prop in fallbackObj)) {{
          const val = (prop in nativeObj && nativeObj[prop] !== undefined) ? nativeObj[prop] : fallbackObj[prop];
          return {{ value: val, writable: true, enumerable: true, configurable: true }};
        }}
        return undefined;
      }}
    }});
  }}

  // Override specific keys ABOVE native Chromium APIs (e.g. webNavigation.getAllFrames must use Ferrum tab IDs!)
  function overrideNative(nativeObj, topOverrides, fallbackObj) {{
    const target = {{}};
    return new Proxy(target, {{
      get(_t, prop) {{
        if (Object.prototype.hasOwnProperty.call(topOverrides, prop)) return topOverrides[prop];
        if (nativeObj && typeof nativeObj === 'object' && prop in nativeObj && nativeObj[prop] !== undefined) {{
          const v = nativeObj[prop];
          return typeof v === 'function' ? v.bind(nativeObj) : v;
        }}
        return fallbackObj[prop];
      }},
      has(_t, prop) {{
        return Object.prototype.hasOwnProperty.call(topOverrides, prop)
          || !!(nativeObj && typeof nativeObj === 'object' && (prop in nativeObj))
          || (prop in fallbackObj);
      }},
      ownKeys() {{
        const keys = [...Object.keys(topOverrides), ...Reflect.ownKeys(fallbackObj)];
        if (nativeObj && typeof nativeObj === 'object') keys.push(...Reflect.ownKeys(nativeObj));
        return Array.from(new Set(keys));
      }},
      getOwnPropertyDescriptor(_t, prop) {{
        if (Object.prototype.hasOwnProperty.call(topOverrides, prop)) {{
          return {{ value: topOverrides[prop], writable: true, enumerable: true, configurable: true }};
        }}
        if (nativeObj && typeof nativeObj === 'object' && (prop in nativeObj) && nativeObj[prop] !== undefined) {{
          return {{ value: nativeObj[prop], writable: true, enumerable: true, configurable: true }};
        }}
        if (prop in fallbackObj) {{
          return {{ value: fallbackObj[prop], writable: true, enumerable: true, configurable: true }};
        }}
        return undefined;
      }}
    }});
  }}

  const notificationsApi = mergeNative(rawChrome.notifications, {{
    create(id, opts, cb) {{
      if (typeof id === 'object' && id !== null) {{ cb = opts; opts = id; id = ''; }}
      opts = opts || {{}};
      return wrapAsync(rpc('notifications.create', {{
        id: String(id || ''),
        title: String(opts.title || ''),
        message: String(opts.message || '')
      }}), cb);
    }},
    clear(id, cb) {{
      if (typeof id === 'function') {{ cb = id; id = ''; }}
      return wrapAsync(rpc('notifications.clear', {{ id: String(id || '') }}), cb);
    }},
    getAll(cb) {{ return wrapAsync(rpc('notifications.getAll', {{}}), cb); }},
    onClicked: makeEvent(), onClosed: makeEvent(), onButtonClicked: makeEvent()
  }});
  const contextMenusApi = mergeNative(rawChrome.contextMenus, {{
    ACTION_MENU_TOP_LEVEL_LIMIT: 6,
    create(props, cb) {{
      const p = props || {{}};
      const id = (p.id != null && String(p.id).length) ? String(p.id) : ('cm_' + Date.now() + '_' + Math.floor(Math.random() * 10000));
      wrapAsync(rpc('contextMenus.create', {{ ...p, id }}), cb);
      return id;
    }},
    update(id, props, cb) {{
      return wrapAsync(rpc('contextMenus.update', {{ id: String(id || ''), props: props || {{}} }}), cb);
    }},
    remove(id, cb) {{
      return wrapAsync(rpc('contextMenus.remove', {{ id: String(id || '') }}), cb);
    }},
    removeAll(cb) {{
      return wrapAsync(rpc('contextMenus.removeAll', {{}}), cb);
    }},
    onClicked: makeEvent()
  }});
  const commandsApi = mergeNative(rawChrome.commands, {{
    getAll(cb) {{ return unsupportedApi('commands', 'getAll', cb); }},
    onCommand: makeEvent()
  }});
  const offscreenApi = mergeNative(rawChrome.offscreen, {{
    Reason: {{
      TESTING: 'TESTING',
      AUDIO_PLAYBACK: 'AUDIO_PLAYBACK',
      IFRAME_SCRIPTING: 'IFRAME_SCRIPTING',
      DOM_SCRAPING: 'DOM_SCRAPING',
      BLOBS: 'BLOBS',
      DOM_PARSER: 'DOM_PARSER',
      USER_MEDIA: 'USER_MEDIA',
      DISPLAY_MEDIA: 'DISPLAY_MEDIA',
      WEB_RTC: 'WEB_RTC',
      CLIPBOARD: 'CLIPBOARD',
      LOCAL_STORAGE: 'LOCAL_STORAGE',
      WORKERS: 'WORKERS',
      BATTERY_STATUS: 'BATTERY_STATUS',
      MATCH_MEDIA: 'MATCH_MEDIA',
      GEOLOCATION: 'GEOLOCATION'
    }},
    hasDocument(cb) {{ return unsupportedApi('offscreen', 'hasDocument', cb); }},
    createDocument(_p, cb) {{ if (typeof _p === 'function') cb = _p; return unsupportedApi('offscreen', 'createDocument', cb); }},
    closeDocument(cb) {{ return unsupportedApi('offscreen', 'closeDocument', cb); }}
  }});
  const webNavigationApi = overrideNative(
    rawChrome.webNavigation,
    {{
      getAllFrames(details, cb) {{
        if (typeof details === 'function') {{ cb = details; details = {{}}; }}
        const tid = details && details.tabId != null ? Number(details.tabId) : null;
        const p = (tid != null ? rpc('tabs.get', {{ tabId: tid }}) : rpc('tabs.query', {{ active: true, currentWindow: true }}).then(a => (a && a[0]) || null))
          .then(t => (t && t.url) ? [{{ frameId: 0, parentFrameId: -1, processId: 0, url: t.url, errorOccurred: false }}] : []);
        return wrapAsync(p, cb);
      }},
      getFrame(details, cb) {{
        if (typeof details === 'function') {{ cb = details; details = {{}}; }}
        const tid = details && details.tabId != null ? Number(details.tabId) : null;
        const p = (tid != null ? rpc('tabs.get', {{ tabId: tid }}) : rpc('tabs.query', {{ active: true, currentWindow: true }}).then(a => (a && a[0]) || null))
          .then(t => (t && t.url) ? {{ frameId: 0, parentFrameId: -1, processId: 0, url: t.url, errorOccurred: false }} : null);
        return wrapAsync(p, cb);
      }}
    }},
    {{
      onCommitted: makeEvent(),
      onCompleted: makeEvent(),
      onDOMContentLoaded: makeEvent(),
      onBeforeNavigate: makeEvent(),
      onHistoryStateUpdated: makeEvent(),
      onReferenceFragmentUpdated: makeEvent(),
      onCreatedNavigationTarget: makeEvent(),
      onErrorOccurred: makeEvent(),
      onTabReplaced: makeEvent()
    }}
  );
  const webRequestApi = mergeNative(rawChrome.webRequest, {{
    onBeforeRequest: makeEvent(),
    onBeforeSendHeaders: makeEvent(),
    onSendHeaders: makeEvent(),
    onHeadersReceived: makeEvent(),
    onAuthRequired: makeEvent(),
    onResponseStarted: makeEvent(),
    onBeforeRedirect: makeEvent(),
    onCompleted: makeEvent(),
    onErrorOccurred: makeEvent(),
    handlerBehaviorChanged(cb) {{ return unsupportedApi('webRequest', 'handlerBehaviorChanged', cb); }}
  }});
  const managementApi = mergeNative(rawChrome.management, {{
    getSelf(cb) {{
      const mf = (rawChrome.runtime && typeof rawChrome.runtime.getManifest === 'function') ? (rawChrome.runtime.getManifest() || {{}}) : {{}};
      const info = {{
        id: EXT_RUNTIME_ID,
        name: mf.name || 'Extension',
        shortName: mf.short_name || mf.name || 'Extension',
        version: mf.version || '1.0.0',
        description: mf.description || '',
        enabled: true,
        type: 'extension',
        installType: 'normal',
        mayDisable: true,
        isApp: false,
        permissions: Array.isArray(mf.permissions) ? mf.permissions : [],
        hostPermissions: Array.isArray(mf.host_permissions) ? mf.host_permissions : []
      }};
      return wrapAsync(Promise.resolve(info), cb);
    }},
    getAll(cb) {{ return unsupportedApi('management', 'getAll', cb); }},
    get(id, cb) {{ if (typeof id === 'function') cb = id; return unsupportedApi('management', 'get', cb); }},
    setEnabled(_id, _en, cb) {{ return unsupportedApi('management', 'setEnabled', cb); }},
    uninstallSelf(_opts, cb) {{ if (typeof _opts === 'function') cb = _opts; return unsupportedApi('management', 'uninstallSelf', cb); }},
    getPermissionWarningsById(_id, cb) {{ return unsupportedApi('management', 'getPermissionWarningsById', cb); }},
    onInstalled: makeEvent(), onUninstalled: makeEvent(), onEnabled: makeEvent(), onDisabled: makeEvent()
  }});
  const idleApi = mergeNative(rawChrome.idle, {{
    queryState(_secs, cb) {{ if (typeof _secs === 'function') cb = _secs; return unsupportedApi('idle', 'queryState', cb); }},
    setDetectionInterval(_secs) {{ unsupportedApi('idle', 'setDetectionInterval').catch(() => {{}}); }},
    getAutoLockDelay(cb) {{ return unsupportedApi('idle', 'getAutoLockDelay', cb); }},
    onStateChanged: makeEvent()
  }});
  const scriptingApi = overrideNative(rawChrome.scripting, scriptingOverrides, scriptingFallback);

  const declarativeNetRequestApi = overrideNative(
    rawChrome.declarativeNetRequest,
    {{
      setExtensionActionOptions(options, cb) {{
        if (typeof options === 'function') {{ cb = options; options = {{}}; }}
        const show = !!(options && options.displayActionCountAsBadgeText);
        if (options && typeof options.displayActionCountAsBadgeText === 'boolean') {{
          rpc('action.setDnrBadgeMode', {{ enabled: show }}).catch(() => {{}});
        }}
        if (rawChrome.declarativeNetRequest && typeof rawChrome.declarativeNetRequest.setExtensionActionOptions === 'function') {{
          try {{
            return rawChrome.declarativeNetRequest.setExtensionActionOptions(options, cb);
          }} catch(_) {{}}
        }}
        return wrapAsync(Promise.resolve(), cb);
      }}
    }},
    {{
      MAX_NUMBER_OF_ENABLED_STATIC_RULESETS: 50,
      MAX_NUMBER_OF_DYNAMIC_AND_SESSION_RULES: 30000,
      MAX_NUMBER_OF_REGEX_RULES: 1000,
      GUARANTEED_MINIMUM_STATIC_RULES: 30000,
      getEnabledRulesets(cb) {{ return unsupportedApi('declarativeNetRequest', 'getEnabledRulesets', cb); }},
      updateEnabledRulesets(_o, cb) {{ if (typeof _o === 'function') cb = _o; return unsupportedApi('declarativeNetRequest', 'updateEnabledRulesets', cb); }},
      getDynamicRules(_f, cb) {{ if (typeof _f === 'function') cb = _f; return unsupportedApi('declarativeNetRequest', 'getDynamicRules', cb); }},
      updateDynamicRules(_o, cb) {{ if (typeof _o === 'function') cb = _o; return unsupportedApi('declarativeNetRequest', 'updateDynamicRules', cb); }},
      getSessionRules(_f, cb) {{ if (typeof _f === 'function') cb = _f; return unsupportedApi('declarativeNetRequest', 'getSessionRules', cb); }},
      updateSessionRules(_o, cb) {{ if (typeof _o === 'function') cb = _o; return unsupportedApi('declarativeNetRequest', 'updateSessionRules', cb); }},
      getAvailableStaticRuleCount(cb) {{ return unsupportedApi('declarativeNetRequest', 'getAvailableStaticRuleCount', cb); }},
      isRegexSupported(_r, cb) {{ return unsupportedApi('declarativeNetRequest', 'isRegexSupported', cb); }}
    }}
  );
  const sidePanelApi = mergeNative(rawChrome.sidePanel, {{
    setOptions(_o, cb) {{ if (typeof _o === 'function') cb = _o; return unsupportedApi('sidePanel', 'setOptions', cb); }},
    setPanelBehavior(_o, cb) {{ if (typeof _o === 'function') cb = _o; return unsupportedApi('sidePanel', 'setPanelBehavior', cb); }},
    open(_o, cb) {{ if (typeof _o === 'function') cb = _o; return unsupportedApi('sidePanel', 'open', cb); }}
  }});
  function makeUnsupportedSetting(apiName, settingName) {{
    return {{
      get(_d, cb) {{ if (typeof _d === 'function') cb = _d; return unsupportedApi(apiName, settingName + '.get', cb); }},
      set(_d, cb) {{ if (typeof _d === 'function') cb = _d; return unsupportedApi(apiName, settingName + '.set', cb); }},
      clear(_d, cb) {{ if (typeof _d === 'function') cb = _d; return unsupportedApi(apiName, settingName + '.clear', cb); }},
      onChange: makeEvent()
    }};
  }}
  const proxyApi = mergeNative(rawChrome.proxy, {{
    settings: makeUnsupportedSetting('proxy', 'settings'),
    onProxyError: makeEvent()
  }});
  const privacyApi = mergeNative(rawChrome.privacy, {{
    network: {{
      networkPredictionEnabled: makeUnsupportedSetting('privacy.network', 'networkPredictionEnabled'),
      webRTCIPHandlingPolicy: makeUnsupportedSetting('privacy.network', 'webRTCIPHandlingPolicy')
    }},
    services: {{
      autofillEnabled: makeUnsupportedSetting('privacy.services', 'autofillEnabled'),
      passwordSavingEnabled: makeUnsupportedSetting('privacy.services', 'passwordSavingEnabled'),
      safeBrowsingEnabled: makeUnsupportedSetting('privacy.services', 'safeBrowsingEnabled')
    }},
    websites: {{
      thirdPartyCookiesAllowed: makeUnsupportedSetting('privacy.websites', 'thirdPartyCookiesAllowed'),
      hyperlinkAuditingEnabled: makeUnsupportedSetting('privacy.websites', 'hyperlinkAuditingEnabled'),
      referrersEnabled: makeUnsupportedSetting('privacy.websites', 'referrersEnabled'),
      doNotTrackEnabled: makeUnsupportedSetting('privacy.websites', 'doNotTrackEnabled')
    }}
  }});

  function makeStorageAreaStub(areaName, onChangedEvt) {{
    const store = new Map();
    return {{
      QUOTA_BYTES: 10485760,
      get(keys, cb) {{
        if (typeof keys === 'function') {{ cb = keys; keys = null; }}
        const out = {{}};
        if (keys == null) {{
          store.forEach((v, k) => {{ out[k] = v; }});
        }} else if (typeof keys === 'string') {{
          if (store.has(keys)) out[keys] = store.get(keys);
        }} else if (Array.isArray(keys)) {{
          for (const k of keys) {{ if (store.has(k)) out[k] = store.get(k); }}
        }} else if (typeof keys === 'object') {{
          for (const [k, defVal] of Object.entries(keys)) {{
            out[k] = store.has(k) ? store.get(k) : defVal;
          }}
        }}
        return wrapAsync(Promise.resolve(out), cb);
      }},
      set(items, cb) {{
        const changes = {{}};
        if (items && typeof items === 'object') {{
          for (const [k, v] of Object.entries(items)) {{
            const oldValue = store.has(k) ? store.get(k) : undefined;
            store.set(k, v);
            changes[k] = {{ oldValue, newValue: v }};
          }}
        }}
        if (Object.keys(changes).length) onChangedEvt._emit(changes, areaName);
        return wrapAsync(Promise.resolve(), cb);
      }},
      remove(keys, cb) {{
        const list = Array.isArray(keys) ? keys : [keys];
        const changes = {{}};
        for (const k of list) {{
          if (store.has(k)) {{
            changes[k] = {{ oldValue: store.get(k) }};
            store.delete(k);
          }}
        }}
        if (Object.keys(changes).length) onChangedEvt._emit(changes, areaName);
        return wrapAsync(Promise.resolve(), cb);
      }},
      clear(cb) {{
        store.clear();
        return wrapAsync(Promise.resolve(), cb);
      }},
      getBytesInUse(_keys, cb) {{
        if (typeof _keys === 'function') cb = _keys;
        return wrapAsync(Promise.resolve(0), cb);
      }},
      setAccessLevel(_opts, cb) {{
        if (typeof _opts === 'function') cb = _opts;
        return wrapAsync(Promise.resolve(), cb);
      }}
    }};
  }}
  const storageOnChanged = makeEvent();
  const rawStorage = rawChrome.storage || {{}};
  const storageApi = mergeNative(rawStorage, {{
    local: mergeNative(rawStorage.local, makeStorageAreaStub('local', storageOnChanged)),
    sync: mergeNative(rawStorage.sync, makeStorageAreaStub('sync', storageOnChanged)),
    session: mergeNative(rawStorage.session, makeStorageAreaStub('session', storageOnChanged)),
    managed: mergeNative(rawStorage.managed, makeStorageAreaStub('managed', storageOnChanged)),
    onChanged: rawStorage.onChanged || storageOnChanged
  }});

  const bookmarksApi = mergeNative(rawChrome.bookmarks, {{
    get(ids, cb) {{
      const list = Array.isArray(ids) ? ids.map(String) : [String(ids)];
      return wrapAsync(rpc('bookmarks.get', {{ ids: list }}), cb);
    }},
    getChildren(id, cb) {{ return wrapAsync(rpc('bookmarks.getChildren', {{ id: String(id || '0') }}), cb); }},
    getRecent(n, cb) {{ return wrapAsync(rpc('bookmarks.getRecent', {{ count: Number(n) || 20 }}), cb); }},
    getTree(cb) {{ return wrapAsync(rpc('bookmarks.getTree', {{}}), cb); }},
    getSubTree(id, cb) {{ return wrapAsync(rpc('bookmarks.getSubTree', {{ id: String(id || '0') }}), cb); }},
    search(q, cb) {{
      const payload = typeof q === 'string' ? {{ query: q }} : (q || {{}});
      return wrapAsync(rpc('bookmarks.search', payload), cb);
    }},
    create(bm, cb) {{ return wrapAsync(rpc('bookmarks.create', bm || {{}}), cb); }},
    move(_id, _dest, cb) {{ return unsupportedApi('bookmarks', 'move', cb); }},
    update(id, changes, cb) {{ return wrapAsync(rpc('bookmarks.update', {{ id: String(id || ''), ...(changes || {{}}) }}), cb); }},
    remove(id, cb) {{ return wrapAsync(rpc('bookmarks.remove', {{ id: String(id || '') }}), cb); }},
    removeTree(id, cb) {{ return wrapAsync(rpc('bookmarks.remove', {{ id: String(id || '') }}), cb); }},
    onCreated: makeEvent(),
    onRemoved: makeEvent(),
    onChanged: makeEvent(),
    onMoved: makeEvent(),
    onChildrenReordered: makeEvent(),
    onImportBegan: makeEvent(),
    onImportEnded: makeEvent()
  }});

  const declarativeContentApi = mergeNative(rawChrome.declarativeContent, {{
    PageStateMatcher: function PageStateMatcher(opts) {{ Object.assign(this, opts || {{}}); }},
    ShowAction: function ShowAction() {{}},
    ShowPageAction: function ShowPageAction() {{}},
    SetIcon: function SetIcon(opts) {{ Object.assign(this, opts || {{}}); }},
    RequestContentScript: function RequestContentScript(opts) {{ Object.assign(this, opts || {{}}); }},
    onPageChanged: {{
      addRules(_rules, cb) {{ return unsupportedApi('declarativeContent.onPageChanged', 'addRules', cb); }},
      removeRules(_ids, cb) {{ if (typeof _ids === 'function') cb = _ids; return unsupportedApi('declarativeContent.onPageChanged', 'removeRules', cb); }},
      getRules(_ids, cb) {{ if (typeof _ids === 'function') cb = _ids; return unsupportedApi('declarativeContent.onPageChanged', 'getRules', cb); }}
    }}
  }});

  const identityApi = mergeNative(rawChrome.identity, {{
    getAuthToken(_details, cb) {{ if (typeof _details === 'function') cb = _details; return unsupportedApi('identity', 'getAuthToken', cb); }},
    getProfileUserInfo(_details, cb) {{ if (typeof _details === 'function') cb = _details; return unsupportedApi('identity', 'getProfileUserInfo', cb); }},
    removeCachedAuthToken(_details, cb) {{ return unsupportedApi('identity', 'removeCachedAuthToken', cb); }},
    clearAllCachedAuthTokens(cb) {{ return unsupportedApi('identity', 'clearAllCachedAuthTokens', cb); }},
    launchWebAuthFlow(_details, cb) {{ return unsupportedApi('identity', 'launchWebAuthFlow', cb); }},
    getRedirectURL(path) {{
      return 'https://' + EXT_RUNTIME_ID + '.chromiumapp.org/' + String(path || '').replace(/^\/+/, '');
    }},
    onSignInChanged: makeEvent()
  }});

  const cookiesApi = mergeNative(rawChrome.cookies, {{
    get(_details, cb) {{ return unsupportedApi('cookies', 'get', cb); }},
    getAll(_details, cb) {{ if (typeof _details === 'function') cb = _details; return unsupportedApi('cookies', 'getAll', cb); }},
    set(_details, cb) {{ return unsupportedApi('cookies', 'set', cb); }},
    remove(_details, cb) {{ return unsupportedApi('cookies', 'remove', cb); }},
    getAllCookieStores(cb) {{ return unsupportedApi('cookies', 'getAllCookieStores', cb); }},
    onChanged: makeEvent()
  }});

  const tabCaptureApi = mergeNative(rawChrome.tabCapture, {{
    capture(_opts, cb) {{ return unsupportedApi('tabCapture', 'capture', cb); }},
    getCapturedTabs(cb) {{ return unsupportedApi('tabCapture', 'getCapturedTabs', cb); }},
    getMediaStreamId(_opts, cb) {{ if (typeof _opts === 'function') cb = _opts; return unsupportedApi('tabCapture', 'getMediaStreamId', cb); }},
    onStatusChanged: makeEvent()
  }});

  const desktopCaptureApi = mergeNative(rawChrome.desktopCapture, {{
    chooseDesktopMedia(_sources, _tab, cb) {{ if (typeof _tab === 'function') cb = _tab; unsupportedApi('desktopCapture', 'chooseDesktopMedia', cb); return -1; }},
    cancelChooseDesktopMedia(_id) {{ unsupportedApi('desktopCapture', 'cancelChooseDesktopMedia').catch(() => {{}}); }}
  }});

  const tabGroupsApi = mergeNative(rawChrome.tabGroups, {{
    TAB_GROUP_ID_NONE: -1,
    get(_id, cb) {{ return unsupportedApi('tabGroups', 'get', cb); }},
    query(_q, cb) {{ if (typeof _q === 'function') cb = _q; return unsupportedApi('tabGroups', 'query', cb); }},
    update(_id, _props, cb) {{ return unsupportedApi('tabGroups', 'update', cb); }},
    move(_id, _props, cb) {{ return unsupportedApi('tabGroups', 'move', cb); }},
    onCreated: makeEvent(),
    onUpdated: makeEvent(),
    onRemoved: makeEvent(),
    onMoved: makeEvent()
  }});

  const historyApi = mergeNative(rawChrome.history, {{
    search(q, cb) {{ return wrapAsync(rpc('history.search', q || {{}}), cb); }},
    getVisits(_d, cb) {{ return unsupportedApi('history', 'getVisits', cb); }},
    addUrl(d, cb) {{ return wrapAsync(rpc('history.addUrl', d || {{}}), cb); }},
    deleteUrl(d, cb) {{ return wrapAsync(rpc('history.deleteUrl', d || {{}}), cb); }},
    deleteAll(cb) {{ return wrapAsync(rpc('history.deleteAll', {{}}), cb); }},
    onVisited: makeEvent(),
    onVisitRemoved: makeEvent()
  }});

  const downloadsApi = mergeNative(rawChrome.downloads, {{
    download(opts, cb) {{
      const u = (opts && typeof opts.url === 'string') ? opts.url : '';
      const fn = (opts && typeof opts.filename === 'string') ? opts.filename : '';
      return wrapAsync(rpc('downloads.download', {{ url: u, filename: fn }}).then(id => Number(id) || 1), cb);
    }},
    search(q, cb) {{
      if (typeof q === 'function') {{ cb = q; q = {{}}; }}
      return wrapAsync(rpc('downloads.search', q || {{}}), cb);
    }},
    pause(id, cb) {{ return wrapAsync(rpc('downloads.pause', {{ id: String(id || '') }}), cb); }},
    resume(id, cb) {{ return wrapAsync(rpc('downloads.resume', {{ id: String(id || '') }}), cb); }},
    cancel(id, cb) {{ return wrapAsync(rpc('downloads.cancel', {{ id: String(id || '') }}), cb); }},
    show(_id) {{ rpc('downloads.showDefaultFolder', {{}}).catch(() => {{}}); }},
    showDefaultFolder() {{ rpc('downloads.showDefaultFolder', {{}}).catch(() => {{}}); }},
    onCreated: makeEvent(),
    onChanged: makeEvent(),
    onErased: makeEvent()
  }});

  const sessionsApi = mergeNative(rawChrome.sessions, {{
    MAX_SESSION_RESULTS: 25,
    getRecentlyClosed(_f, cb) {{ if (typeof _f === 'function') cb = _f; return unsupportedApi('sessions', 'getRecentlyClosed', cb); }},
    getDevices(_f, cb) {{ if (typeof _f === 'function') cb = _f; return unsupportedApi('sessions', 'getDevices', cb); }},
    restore(_id, cb) {{ if (typeof _id === 'function') cb = _id; return unsupportedApi('sessions', 'restore', cb); }},
    onChanged: makeEvent()
  }});

  const browsingDataApi = mergeNative(rawChrome.browsingData, {{
    settings(cb) {{ return unsupportedApi('browsingData', 'settings', cb); }},
    remove(_o, _d, cb) {{ return unsupportedApi('browsingData', 'remove', cb); }},
    removeCache(_o, cb) {{ return unsupportedApi('browsingData', 'removeCache', cb); }},
    removeCookies(_o, cb) {{ return unsupportedApi('browsingData', 'removeCookies', cb); }}
  }});

  const powerApi = mergeNative(rawChrome.power, {{
    requestKeepAwake(_level) {{ unsupportedApi('power', 'requestKeepAwake').catch(() => {{}}); }},
    releaseKeepAwake() {{ unsupportedApi('power', 'releaseKeepAwake').catch(() => {{}}); }}
  }});

  const fontSettingsApi = mergeNative(rawChrome.fontSettings, {{
    getFontList(cb) {{ return unsupportedApi('fontSettings', 'getFontList', cb); }},
    getFont(_d, cb) {{ return unsupportedApi('fontSettings', 'getFont', cb); }}
  }});

  // Spy on native runtime.onConnect / onMessage sender.tab.id AND handle internal MV3 Service Worker
  // wake-up relay messages from `ferrum-relay.html` WITHOUT ever exposing them to extension listeners!
  const filteredOnMessageMap = new WeakMap();
  const rawOnMessage = rawChrome.runtime && rawChrome.runtime.onMessage;
  try {{
    if (rawChrome.runtime && rawChrome.runtime.onConnect && typeof rawChrome.runtime.onConnect.addListener === 'function') {{
      rawChrome.runtime.onConnect.addListener(port => {{ if (port && port.sender) recordSenderTab(port.sender); }});
    }}
    if (rawOnMessage && typeof rawOnMessage.addListener === 'function') {{
      rawOnMessage.addListener((msg, sender, sendResponse) => {{
        if (msg && typeof msg === 'object' && msg.__ferrum_internal_relay === true) {{
          if (!sender || !sender.id || !EXT_RUNTIME_ID || sender.id === EXT_RUNTIME_ID) {{
            if (msg.kind === 'action_clicked' && msg.tab) {{
              dispatchActionClicked(msg.seq, msg.tab);
            }}
            if (hasAnyEventListener() && !pumpRunning) runEventPump();
            try {{ if (typeof sendResponse === 'function') sendResponse({{ __ferrum_ack: true }}); }} catch(_) {{}}
          }}
          return false;
        }}
        recordSenderTab(sender);
      }});
    }}
  }} catch(_) {{}}

  const filteredOnMessage = rawOnMessage ? {{
    addListener(fn) {{
      if (typeof fn !== 'function' || filteredOnMessageMap.has(fn)) return;
      const wrapped = function(msg, sender, sendResponse) {{
        if (msg && typeof msg === 'object' && msg.__ferrum_internal_relay === true) return undefined;
        return fn.call(this, msg, sender, sendResponse);
      }};
      filteredOnMessageMap.set(fn, wrapped);
      rawOnMessage.addListener(wrapped);
    }},
    removeListener(fn) {{
      const wrapped = filteredOnMessageMap.get(fn);
      if (wrapped) {{
        filteredOnMessageMap.delete(fn);
        rawOnMessage.removeListener(wrapped);
      }}
    }},
    hasListener(fn) {{
      const wrapped = filteredOnMessageMap.get(fn);
      return !!(wrapped && rawOnMessage.hasListener(wrapped));
    }},
    hasListeners() {{
      return typeof rawOnMessage.hasListeners === 'function' ? rawOnMessage.hasListeners() : false;
    }}
  }} : makeEvent();

  // Override runtime.openOptionsPage, filtered onMessage & expose syntheticLastError for callback callers
  const runtimeApi = overrideNative(
    rawChrome.runtime,
    {{
      onMessage: filteredOnMessage,
      get lastError() {{
        return syntheticLastError || (rawChrome.runtime && rawChrome.runtime.lastError) || undefined;
      }},
      openOptionsPage(cb) {{
        try {{
          const mf = (rawChrome.runtime && typeof rawChrome.runtime.getManifest === 'function')
            ? (rawChrome.runtime.getManifest() || {{}})
            : {{}};
          const page = (mf.options_ui && mf.options_ui.page) || mf.options_page || '';
          if (page && rawChrome.runtime && typeof rawChrome.runtime.getURL === 'function') {{
            const url = rawChrome.runtime.getURL(page.replace(/^\/+/, ''));
            return wrapAsync(rpc('tabs.create', {{ url, active: true }}).then(() => undefined), cb);
          }}
        }} catch(_) {{}}
        return unsupportedApi('runtime', 'openOptionsPage', cb);
      }}
    }},
    {{
      ContextType: {{
        TAB: 'TAB',
        POPUP: 'POPUP',
        BACKGROUND: 'BACKGROUND',
        OFFSCREEN_DOCUMENT: 'OFFSCREEN_DOCUMENT',
        SIDE_PANEL: 'SIDE_PANEL'
      }},
      getContexts(_filter, cb) {{
        if (typeof _filter === 'function') cb = _filter;
        return unsupportedApi('runtime', 'getContexts', cb);
      }},
      connectNative(appName) {{
        const onDisconnect = makeEvent();
        const port = {{
          name: String(appName || ''),
          onMessage: makeEvent(),
          onDisconnect,
          postMessage() {{ throw new Error('Ferrum: native messaging host is disconnected'); }},
          disconnect() {{}}
        }};
        setTimeout(() => {{
          syntheticLastError = {{ message: 'Specified native messaging host not found.' }};
          try {{ onDisconnect._emit(port); }} finally {{ syntheticLastError = null; }}
        }}, 0);
        return port;
      }},
      sendNativeMessage(_appName, _msg, cb) {{
        return unsupportedApi('runtime', 'sendNativeMessage', cb);
      }}
    }}
  );

  // ---------- 8. CLEAN SHADOW PROXY OVERLAY (Zero Proxy invariant violations & 100% webextension-polyfill safe!) ----------
  // IMPORTANT: Keep native Chromium C++ APIs (like chrome.storage, chrome.cookies, etc.) 100% untouched
  // whenever WebView2 already provides them natively — only install fallbacks for missing APIs!
  const OVERRIDES = {{
    runtime: runtimeApi,
    tabs: tabsApi,
    scripting: scriptingApi,
    windows: windowsApi,
    action: actionApi,
    browserAction: actionApi,
    pageAction: actionApi,
    alarms: alarmsApi,
    permissions: mergeNative(rawChrome.permissions, permissionsFallback),
    notifications: notificationsApi,
    contextMenus: contextMenusApi,
    commands: commandsApi,
    offscreen: offscreenApi,
    webNavigation: webNavigationApi,
    webRequest: webRequestApi,
    management: managementApi,
    idle: idleApi,
    declarativeNetRequest: declarativeNetRequestApi,
    sidePanel: sidePanelApi,
    proxy: proxyApi,
    privacy: privacyApi
  }};
  if (!rawChrome.storage || !rawChrome.storage.local) OVERRIDES.storage = storageApi;
  if (!rawChrome.bookmarks) OVERRIDES.bookmarks = bookmarksApi;
  if (!rawChrome.declarativeContent) OVERRIDES.declarativeContent = declarativeContentApi;
  if (!rawChrome.identity) OVERRIDES.identity = identityApi;
  if (!rawChrome.cookies) OVERRIDES.cookies = cookiesApi;
  if (!rawChrome.tabCapture) OVERRIDES.tabCapture = tabCaptureApi;
  if (!rawChrome.desktopCapture) OVERRIDES.desktopCapture = desktopCaptureApi;
  if (!rawChrome.tabGroups) OVERRIDES.tabGroups = tabGroupsApi;
  if (!rawChrome.history) OVERRIDES.history = historyApi;
  if (!rawChrome.downloads) OVERRIDES.downloads = downloadsApi;
  if (!rawChrome.sessions) OVERRIDES.sessions = sessionsApi;
  if (!rawChrome.browsingData) OVERRIDES.browsingData = browsingDataApi;
  if (!rawChrome.power) OVERRIDES.power = powerApi;
  if (!rawChrome.fontSettings) OVERRIDES.fontSettings = fontSettingsApi;

  const proxyTarget = {{}};
  const chromeProxy = new Proxy(proxyTarget, {{
    get(_target, prop) {{
      if (Object.prototype.hasOwnProperty.call(OVERRIDES, prop)) {{
        return OVERRIDES[prop];
      }}
      const v = rawChrome[prop];
      return typeof v === 'function' ? v.bind(rawChrome) : v;
    }},
    set(_target, prop, value) {{
      if (Object.prototype.hasOwnProperty.call(OVERRIDES, prop)) {{
        OVERRIDES[prop] = value;
        return true;
      }}
      try {{ rawChrome[prop] = value; }} catch(_) {{}}
      return true;
    }},
    has(_target, prop) {{
      return Object.prototype.hasOwnProperty.call(OVERRIDES, prop) || (prop in rawChrome);
    }},
    ownKeys() {{
      return Array.from(new Set([...Reflect.ownKeys(rawChrome), ...Object.keys(OVERRIDES)]));
    }},
    getOwnPropertyDescriptor(_target, prop) {{
      if (Object.prototype.hasOwnProperty.call(OVERRIDES, prop)) {{
        return {{ value: OVERRIDES[prop], writable: true, enumerable: true, configurable: true }};
      }}
      if (prop in rawChrome) {{
        return {{ value: rawChrome[prop], writable: true, enumerable: true, configurable: true }};
      }}
      return undefined;
    }}
  }});

  try {{ Object.defineProperty(G, 'chrome', {{ value: chromeProxy, configurable: true, writable: true }}); }} catch(_) {{}}
  // IMPORTANT: NEVER invent `globalThis.browser` on Chromium!
  // Extensions using Mozilla's `webextension-polyfill` (Adblock Plus, AdBlock, Dark Reader, etc.)
  // check `if (!globalThis.browser?.runtime?.id)` to wrap `chrome.*` into Promise-based `browser.*`.
  if (typeof G.browser !== 'undefined' && G.browser) {{
    try {{ Object.defineProperty(G, 'browser', {{ value: chromeProxy, configurable: true, writable: true }}); }} catch(_) {{}}
  }}
}})(typeof globalThis !== 'undefined' ? globalThis : self);
"##,
            shim_ver = SHIM_VERSION,
            base = base_json,
            token = token_json,
        )
    }
}

fn match_url_pattern(url: &str, pattern: &str) -> bool {
    if pattern == "<all_urls>" || pattern == "*" || pattern == "*://*/*" {
        return url.starts_with("http://") || url.starts_with("https://");
    }
    let parts: Vec<&str> = pattern.split('*').collect();
    if parts.len() == 1 {
        return url == pattern;
    }
    let mut rest = url;
    for (i, part) in parts.iter().enumerate() {
        if part.is_empty() {
            continue;
        }
        if i == 0 {
            if !rest.starts_with(part) {
                return false;
            }
            rest = &rest[part.len()..];
        } else if i == parts.len() - 1 {
            if !rest.ends_with(part) {
                return false;
            }
        } else if let Some(pos) = rest.find(part) {
            rest = &rest[pos + part.len()..];
        } else {
            return false;
        }
    }
    true
}

fn filter_tabs(tabs: &[BridgeTab], q: &Value) -> Vec<BridgeTab> {
    let want_active = q.get("active").and_then(|v| v.as_bool());
    let want_pinned = q.get("pinned").and_then(|v| v.as_bool());
    let want_status = q.get("status").and_then(|v| v.as_str());
    let want_index = q.get("index").and_then(|v| v.as_u64()).map(|n| n as usize);
    let url_patterns: Vec<String> = match q.get("url") {
        Some(Value::String(s)) => vec![s.clone()],
        Some(Value::Array(arr)) => arr
            .iter()
            .filter_map(|v| v.as_str().map(|s| s.to_string()))
            .collect(),
        _ => Vec::new(),
    };

    tabs.iter()
        .filter(|t| {
            if let Some(a) = want_active {
                if t.active != a {
                    return false;
                }
            }
            if let Some(p) = want_pinned {
                if t.pinned != p {
                    return false;
                }
            }
            if let Some(st) = want_status {
                if t.status != st {
                    return false;
                }
            }
            if let Some(idx) = want_index {
                if t.index != idx {
                    return false;
                }
            }
            url_patterns.is_empty()
                || url_patterns.iter().any(|pat| match_url_pattern(&t.url, pat))
        })
        .cloned()
        .collect()
}

/// Validates that an HTTP `Origin` header is strictly a Chromium/WebView2 extension origin
/// (`chrome-extension://<id>` or `extension://<id>`), rejecting all web/null/missing origins.
pub fn is_allowed_extension_origin(origin: &str) -> bool {
    let trimmed = origin.trim();
    let rest = if let Some(r) = trimmed.strip_prefix("chrome-extension://") {
        r
    } else if let Some(r) = trimmed.strip_prefix("extension://") {
        r
    } else {
        return false;
    };
    !rest.is_empty()
        && rest.len() <= 128
        && rest
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn write_http_response(
    stream: &mut std::net::TcpStream,
    status: &str,
    allowed_origin: Option<&str>,
    body: &str,
) {
    let cors_headers = match allowed_origin {
        Some(origin) => format!(
            "Access-Control-Allow-Origin: {origin}\r\n\
             Vary: Origin\r\n\
             Access-Control-Allow-Headers: Content-Type, X-Ferrum-Token\r\n\
             Access-Control-Allow-Methods: POST, OPTIONS\r\n\
             Access-Control-Max-Age: 600\r\n"
        ),
        None => "Vary: Origin\r\n".to_string(),
    };
    let resp = format!(
        "HTTP/1.1 {status}\r\n\
         Content-Type: application/json; charset=utf-8\r\n\
         {cors_headers}\
         Content-Length: {len}\r\n\
         Connection: close\r\n\r\n\
         {body}",
        status = status,
        cors_headers = cors_headers,
        len = body.len(),
        body = body
    );
    let _ = stream.write_all(resp.as_bytes());
    let _ = stream.flush();
}

#[allow(clippy::too_many_arguments)]
fn handle_http_conn<F>(
    mut stream: std::net::TcpStream,
    token_to_ext: &Arc<RwLock<HashMap<String, String>>>,
    tabs: &Arc<RwLock<Vec<BridgeTab>>>,
    events: &Arc<RwLock<Vec<BridgeTabEvent>>>,
    event_notify: &Arc<(Mutex<u64>, Condvar)>,
    badges: &Arc<RwLock<HashMap<String, BadgeState>>>,
    tab_badges: &Arc<RwLock<HashMap<(String, u64), BadgeState>>>,
    dnr_badge_exts: &Arc<RwLock<HashSet<String>>>,
    context_menus: &Arc<RwLock<HashMap<String, Vec<Value>>>>,
    notifications: &Arc<RwLock<HashMap<String, HashMap<String, Value>>>>,
    unsupported_calls: &Arc<RwLock<Vec<String>>>,
    on_cmd: &F,
) where
    F: Fn(ExtBridgeCmd),
{
    let mut reader = BufReader::new(match stream.try_clone() {
        Ok(s) => s,
        Err(_) => return,
    });

    let mut request_line = String::new();
    if reader.read_line(&mut request_line).is_err() || request_line.is_empty() {
        return;
    }

    let mut content_len: usize = 0;
    let mut hdr_token = String::new();
    let mut hdr_origin = String::new();
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).is_err() || line == "\r\n" || line == "\n" || line.is_empty()
        {
            break;
        }
        if let Some((k, v)) = line.split_once(':') {
            let kl = k.trim().to_ascii_lowercase();
            let vt = v.trim();
            if kl == "content-length" {
                content_len = vt.parse::<usize>().unwrap_or(0).min(2 * 1024 * 1024);
            } else if kl == "x-ferrum-token" {
                hdr_token = vt.to_string();
            } else if kl == "origin" {
                hdr_origin = vt.to_string();
            }
        }
    }

    let valid_origin = is_allowed_extension_origin(&hdr_origin);
    if !valid_origin {
        write_http_response(&mut stream, "403 Forbidden", None, r#"{"error":"origin"}"#);
        return;
    }
    let origin_opt = Some(hdr_origin.as_str());

    if request_line.starts_with("OPTIONS ") {
        write_http_response(&mut stream, "204 No Content", origin_opt, "");
        return;
    }

    let mut body_buf = vec![0u8; content_len];
    if content_len > 0 && reader.read_exact(&mut body_buf).is_err() {
        write_http_response(&mut stream, "400 Bad Request", origin_opt, r#"{"error":"read"}"#);
        return;
    }

    let Ok(req) = serde_json::from_slice::<Value>(&body_buf) else {
        write_http_response(&mut stream, "400 Bad Request", origin_opt, r#"{"error":"json"}"#);
        return;
    };

    // Authenticate strictly via per-extension token bound server-side to ext_id
    // (NEVER trust any `ext_id` field supplied by the caller!).
    let supplied_token = if !hdr_token.is_empty() {
        hdr_token.as_str()
    } else {
        req.get("token").and_then(|v| v.as_str()).unwrap_or("")
    };
    let Some(ext_id) = token_to_ext.read().unwrap().get(supplied_token).cloned() else {
        write_http_response(&mut stream, "403 Forbidden", origin_opt, r#"{"error":"auth"}"#);
        return;
    };

    let method = req.get("method").and_then(|v| v.as_str()).unwrap_or("");
    let params = req.get("params").cloned().unwrap_or(Value::Null);

    let result: Value = match method {
        "tabs.query" => {
            let snapshot = tabs.read().unwrap();
            json!(filter_tabs(&snapshot, &params))
        }
        "tabs.get" => {
            let tid = params.get("tabId").and_then(|v| v.as_u64()).unwrap_or(0);
            let snapshot = tabs.read().unwrap();
            match snapshot.iter().find(|t| t.id == tid) {
                Some(t) => json!(t),
                None => Value::Null,
            }
        }
        "tabs.reload" => {
            let tab_id = params.get("tabId").and_then(|v| v.as_u64());
            let bypass_cache = params
                .get("bypassCache")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            on_cmd(ExtBridgeCmd::ReloadTab {
                tab_id,
                bypass_cache,
            });
            json!(true)
        }
        "tabs.update" => {
            let tab_id = params.get("tabId").and_then(|v| v.as_u64());
            let url = params
                .get("url")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            let active = params.get("active").and_then(|v| v.as_bool());
            let pinned = params.get("pinned").and_then(|v| v.as_bool());
            on_cmd(ExtBridgeCmd::UpdateTab {
                tab_id,
                url,
                active,
                pinned,
            });
            let snapshot = tabs.read().unwrap();
            let target = tab_id
                .and_then(|id| snapshot.iter().find(|t| t.id == id))
                .or_else(|| snapshot.iter().find(|t| t.active));
            target.map(|t| json!(t)).unwrap_or(Value::Null)
        }
        "tabs.create" => {
            let url = params
                .get("url")
                .and_then(|v| v.as_str())
                .unwrap_or("ferrum://newtab")
                .to_string();
            let active = params
                .get("active")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            let (tx, rx) = std::sync::mpsc::sync_channel::<Option<BridgeTab>>(1);
            on_cmd(ExtBridgeCmd::CreateTab {
                url,
                active,
                reply: tx,
            });
            match rx.recv_timeout(Duration::from_secs(4)) {
                Ok(Some(created)) => json!(created),
                _ => {
                    let body = serde_json::to_string(&json!({ "error": "Ferrum: tabs.create failed or timed out" }))
                        .unwrap_or_else(|_| r#"{"error":"tabs.create failed"}"#.into());
                    write_http_response(&mut stream, "200 OK", origin_opt, &body);
                    return;
                }
            }
        }
        "tabs.remove" => {
            let tab_ids: Vec<u64> = params
                .get("tabIds")
                .and_then(|v| v.as_array())
                .map(|a| a.iter().filter_map(|x| x.as_u64()).collect())
                .unwrap_or_default();
            on_cmd(ExtBridgeCmd::RemoveTabs { tab_ids });
            json!(true)
        }
        "tabs.captureVisibleTab" => {
            let jpeg = params
                .get("format")
                .and_then(|v| v.as_str())
                .map(|s| s.eq_ignore_ascii_case("jpeg"))
                .unwrap_or(false);
            let (tx, rx) = std::sync::mpsc::sync_channel::<String>(1);
            on_cmd(ExtBridgeCmd::CaptureVisibleTab { jpeg, reply: tx });
            let data_url = rx
                .recv_timeout(Duration::from_secs(4))
                .unwrap_or_default();
            json!(data_url)
        }
        "downloads.download" => {
            let url = params
                .get("url")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let filename = params
                .get("filename")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if !url.is_empty() {
                on_cmd(ExtBridgeCmd::DownloadUrl { url, filename });
            }
            json!(1)
        }
        "downloads.showDefaultFolder" => {
            on_cmd(ExtBridgeCmd::OpenDownloadsFolder);
            json!(true)
        }
        "downloads.search" => {
            let query = params
                .get("query")
                .and_then(|v| {
                    if let Some(s) = v.as_str() {
                        Some(s.to_string())
                    } else {
                        v.as_array().map(|a| {
                            a.iter()
                                .filter_map(|x| x.as_str())
                                .collect::<Vec<_>>()
                                .join(" ")
                        })
                    }
                })
                .unwrap_or_default();
            let limit = params
                .get("limit")
                .and_then(|v| v.as_u64())
                .unwrap_or(100)
                .min(500) as usize;
            let (tx, rx) = std::sync::mpsc::sync_channel::<Vec<Value>>(1);
            on_cmd(ExtBridgeCmd::DownloadsSearch {
                query,
                limit,
                reply: tx,
            });
            match rx.recv_timeout(Duration::from_secs(4)) {
                Ok(items) => json!(items),
                Err(_) => {
                    let body = r#"{"error":"Ferrum: downloads.search timed out"}"#;
                    write_http_response(&mut stream, "200 OK", origin_opt, body);
                    return;
                }
            }
        }
        "downloads.pause" | "downloads.resume" | "downloads.cancel" => {
            let action = method.strip_prefix("downloads.").unwrap_or("cancel").to_string();
            let id = params
                .get("id")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let (tx, rx) = std::sync::mpsc::sync_channel::<Result<(), String>>(1);
            on_cmd(ExtBridgeCmd::DownloadControl {
                action,
                id,
                reply: tx,
            });
            match rx.recv_timeout(Duration::from_secs(4)) {
                Ok(Ok(())) => Value::Null,
                Ok(Err(e)) => {
                    let body = serde_json::to_string(&json!({ "error": e }))
                        .unwrap_or_else(|_| r#"{"error":"download control failed"}"#.into());
                    write_http_response(&mut stream, "200 OK", origin_opt, &body);
                    return;
                }
                Err(_) => {
                    let body = r#"{"error":"Ferrum: download control timed out"}"#;
                    write_http_response(&mut stream, "200 OK", origin_opt, body);
                    return;
                }
            }
        }
        "notifications.create" => {
            let nid = params
                .get("id")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string())
                .unwrap_or_else(|| format!("notif_{}", Uuid::new_v4().simple()));
            let title = params
                .get("title")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let message = params
                .get("message")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            notifications
                .write()
                .unwrap()
                .entry(ext_id.clone())
                .or_default()
                .insert(nid.clone(), json!({ "title": title, "message": message }));
            on_cmd(ExtBridgeCmd::ShowNotification { title, message });
            json!(nid)
        }
        "notifications.clear" => {
            let nid = params.get("id").and_then(|v| v.as_str()).unwrap_or("");
            let removed = notifications
                .write()
                .unwrap()
                .get_mut(&ext_id)
                .map(|m| m.remove(nid).is_some())
                .unwrap_or(false);
            json!(removed)
        }
        "notifications.getAll" => {
            let mut out = serde_json::Map::new();
            if let Some(m) = notifications.read().unwrap().get(&ext_id) {
                for k in m.keys() {
                    out.insert(k.clone(), json!(true));
                }
            }
            Value::Object(out)
        }
        "contextMenus.create" => {
            let id = params
                .get("id")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string())
                .unwrap_or_else(|| format!("cm_{}", Uuid::new_v4().simple()));
            let mut map = context_menus.write().unwrap();
            let list = map.entry(ext_id.clone()).or_default();
            list.retain(|x| x.get("id").and_then(|v| v.as_str()) != Some(id.as_str()));
            list.push(params.clone());
            json!(id)
        }
        "contextMenus.update" => {
            let id = params.get("id").and_then(|v| v.as_str()).unwrap_or("");
            let props = params.get("props").cloned().unwrap_or(Value::Null);
            let mut map = context_menus.write().unwrap();
            if let Some(list) = map.get_mut(&ext_id) {
                if let Some(item) = list
                    .iter_mut()
                    .find(|x| x.get("id").and_then(|v| v.as_str()) == Some(id))
                {
                    if let (Some(dst), Some(src)) = (item.as_object_mut(), props.as_object()) {
                        for (k, v) in src {
                            dst.insert(k.clone(), v.clone());
                        }
                    }
                }
            }
            Value::Null
        }
        "contextMenus.remove" => {
            let id = params.get("id").and_then(|v| v.as_str()).unwrap_or("");
            if let Some(list) = context_menus.write().unwrap().get_mut(&ext_id) {
                list.retain(|x| x.get("id").and_then(|v| v.as_str()) != Some(id));
            }
            Value::Null
        }
        "contextMenus.removeAll" => {
            context_menus.write().unwrap().remove(&ext_id);
            Value::Null
        }
        m if m.starts_with("bookmarks.") => {
            let op = m.strip_prefix("bookmarks.").unwrap_or("").to_string();
            let (tx, rx) = std::sync::mpsc::sync_channel::<Result<Value, String>>(1);
            on_cmd(ExtBridgeCmd::BookmarksOp {
                op,
                params,
                reply: tx,
            });
            match rx.recv_timeout(Duration::from_secs(4)) {
                Ok(Ok(v)) => v,
                Ok(Err(e)) => {
                    let body = serde_json::to_string(&json!({ "error": e }))
                        .unwrap_or_else(|_| r#"{"error":"bookmarks op failed"}"#.into());
                    write_http_response(&mut stream, "200 OK", origin_opt, &body);
                    return;
                }
                Err(_) => {
                    let body = r#"{"error":"Ferrum: bookmarks op timed out"}"#;
                    write_http_response(&mut stream, "200 OK", origin_opt, body);
                    return;
                }
            }
        }
        m if m.starts_with("history.") => {
            let op = m.strip_prefix("history.").unwrap_or("").to_string();
            let (tx, rx) = std::sync::mpsc::sync_channel::<Result<Value, String>>(1);
            on_cmd(ExtBridgeCmd::HistoryOp {
                op,
                params,
                reply: tx,
            });
            match rx.recv_timeout(Duration::from_secs(4)) {
                Ok(Ok(v)) => v,
                Ok(Err(e)) => {
                    let body = serde_json::to_string(&json!({ "error": e }))
                        .unwrap_or_else(|_| r#"{"error":"history op failed"}"#.into());
                    write_http_response(&mut stream, "200 OK", origin_opt, &body);
                    return;
                }
                Err(_) => {
                    let body = r#"{"error":"Ferrum: history op timed out"}"#;
                    write_http_response(&mut stream, "200 OK", origin_opt, body);
                    return;
                }
            }
        }
        "scripting.executeScript" => {
            let tab_id = params.get("tabId").and_then(|v| v.as_u64());
            let code = params
                .get("code")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if code.is_empty() {
                let body = r#"{"error":"Ferrum: scripting.executeScript received empty code"}"#;
                write_http_response(&mut stream, "200 OK", origin_opt, body);
                return;
            }
            let world_name = format!("ferrum_ext_{}", ext_id);
            let (tx, rx) = std::sync::mpsc::sync_channel::<Result<Value, String>>(1);
            on_cmd(ExtBridgeCmd::ExecuteScript {
                tab_id,
                world_name,
                code,
                reply: tx,
            });
            match rx.recv_timeout(Duration::from_secs(6)) {
                Ok(Ok(val)) => val,
                Ok(Err(err_msg)) => {
                    let body = serde_json::to_string(&json!({ "error": err_msg }))
                        .unwrap_or_else(|_| r#"{"error":"executeScript failed"}"#.into());
                    write_http_response(&mut stream, "200 OK", origin_opt, &body);
                    return;
                }
                Err(_) => {
                    let body = r#"{"error":"Ferrum: scripting.executeScript timed out"}"#;
                    write_http_response(&mut stream, "200 OK", origin_opt, body);
                    return;
                }
            }
        }
        "bridge.logUnsupported" => {
            let api = params
                .get("api")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown");
            let ext_name = params
                .get("extName")
                .and_then(|v| v.as_str())
                .unwrap_or(&ext_id);
            let entry = format!("[ext:{} ({})] unsupported {}", ext_name, ext_id, api);
            eprintln!("[Ferrum ExtBridge] {}", entry);
            if let Ok(mut list) = unsupported_calls.write() {
                list.push(entry);
                if list.len() > 200 {
                    let excess = list.len() - 200;
                    list.drain(0..excess);
                }
            }
            json!(true)
        }
        "scripting.insertCSS" => {
            let tab_id = params.get("tabId").and_then(|v| v.as_u64());
            let css = params
                .get("css")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if !css.is_empty() {
                on_cmd(ExtBridgeCmd::InsertCss { tab_id, css });
            }
            json!(true)
        }
        "windows.get" => {
            let snapshot = tabs.read().unwrap().clone();
            json!({
                "id": 1,
                "focused": true,
                "incognito": false,
                "alwaysOnTop": false,
                "type": "normal",
                "state": "normal",
                "tabs": snapshot
            })
        }
        "action.setBadge" => {
            let tab_id = params.get("tabId").and_then(|v| v.as_u64());
            let text = params
                .get("text")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            let color = params
                .get("color")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            let text_color = params
                .get("textColor")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            if !ext_id.is_empty() {
                if let Some(tid) = tab_id {
                    let mut map = tab_badges.write().unwrap();
                    let entry = map.entry((ext_id.clone(), tid)).or_insert_with(|| {
                        badges
                            .read()
                            .unwrap()
                            .get(&ext_id)
                            .cloned()
                            .unwrap_or_else(|| BadgeState {
                                text: String::new(),
                                bg_color: "#555555".to_string(),
                                text_color: String::new(),
                            })
                    });
                    if let Some(ref t) = text {
                        entry.text = t.clone();
                    }
                    if let Some(ref c) = color {
                        entry.bg_color = c.clone();
                    }
                    if let Some(ref tc) = text_color {
                        entry.text_color = tc.clone();
                    }
                } else {
                    let mut map = badges.write().unwrap();
                    let entry = map.entry(ext_id.clone()).or_insert_with(|| BadgeState {
                        text: String::new(),
                        bg_color: "#1a73e8".to_string(),
                        text_color: String::new(),
                    });
                    if let Some(ref t) = text {
                        entry.text = t.clone();
                    }
                    if let Some(ref c) = color {
                        entry.bg_color = c.clone();
                    }
                    if let Some(ref tc) = text_color {
                        entry.text_color = tc.clone();
                    }
                }
            }
            on_cmd(ExtBridgeCmd::SetActionBadge {
                ext_id,
                tab_id,
                text,
                color,
                text_color,
            });
            json!(true)
        }
        "action.setDnrBadgeMode" => {
            let enabled = params
                .get("enabled")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            if !ext_id.is_empty() {
                let mut set = dnr_badge_exts.write().unwrap();
                if enabled {
                    set.insert(ext_id.clone());
                } else {
                    set.remove(&ext_id);
                }
            }
            on_cmd(ExtBridgeCmd::SetDnrBadgeMode);
            json!(true)
        }
        "events.head" => {
            let ev_list = events.read().unwrap();
            let head = ev_list.last().map(|e| e.seq).unwrap_or(0);
            json!(head)
        }
        "events.poll" => {
            let since = params.get("since").and_then(|v| v.as_u64()).unwrap_or(0);
            let wait_ms = params
                .get("waitMs")
                .and_then(|v| v.as_u64())
                .unwrap_or(0)
                .min(15_000);
            let collect_matching = || -> Vec<BridgeTabEvent> {
                let ev_list = events.read().unwrap();
                ev_list
                    .iter()
                    .filter(|e| {
                        e.seq > since
                            && match &e.target_ext_id {
                                Some(target) => target == &ext_id,
                                None => true,
                            }
                    })
                    .cloned()
                    .collect()
            };
            let mut matched = collect_matching();
            if matched.is_empty() && wait_ms > 0 {
                let deadline = std::time::Instant::now() + Duration::from_millis(wait_ms);
                let (lock, cvar) = &**event_notify;
                if let Ok(mut guard) = lock.lock() {
                    while matched.is_empty() {
                        let now = std::time::Instant::now();
                        if now >= deadline {
                            break;
                        }
                        let rem = deadline - now;
                        let Ok((next_guard, timeout_res)) = cvar.wait_timeout(guard, rem) else {
                            break;
                        };
                        guard = next_guard;
                        matched = collect_matching();
                        if timeout_res.timed_out() {
                            break;
                        }
                    }
                }
            }
            json!(matched)
        }
        _ => Value::Null,
    };

    let body = serde_json::to_string(&json!({ "result": result })).unwrap_or_else(|_| "{}".into());
    write_http_response(&mut stream, "200 OK", origin_opt, &body);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bridge_tab_query_filtering() {
        let tabs = vec![
            BridgeTab {
                id: 1,
                index: 0,
                window_id: 1,
                active: false,
                highlighted: false,
                pinned: false,
                incognito: false,
                url: "https://www.google.com/".into(),
                title: "Google".into(),
                status: "complete".into(),
                fav_icon_url: String::new(),
                cdp_target_id: "TGT-1".into(),
            },
            BridgeTab {
                id: 2,
                index: 1,
                window_id: 1,
                active: true,
                highlighted: true,
                pinned: false,
                incognito: false,
                url: "https://www.youtube.com/watch?v=123".into(),
                title: "YouTube".into(),
                status: "complete".into(),
                fav_icon_url: String::new(),
                cdp_target_id: "TGT-2".into(),
            },
        ];
        let active = filter_tabs(&tabs, &json!({ "active": true, "currentWindow": true }));
        assert_eq!(active.len(), 1);
        assert_eq!(active[0].id, 2);

        let yt = filter_tabs(&tabs, &json!({ "url": "*://*.youtube.com/*" }));
        assert_eq!(yt.len(), 1);
        assert_eq!(yt[0].id, 2);
    }

    #[test]
    fn test_live_ext_bridge_http_rpc_roundtrip() {
        let reloaded = Arc::new(AtomicU64::new(0));
        let rel_c = Arc::clone(&reloaded);
        let badge_ext = Arc::new(Mutex::new(String::new()));
        let badge_ext_c = Arc::clone(&badge_ext);
        let bridge = ExtBridge::start_ephemeral(move |cmd| match cmd {
            ExtBridgeCmd::ReloadTab { tab_id, .. } => {
                rel_c.store(tab_id.unwrap_or(999), Ordering::Relaxed);
            }
            ExtBridgeCmd::SetActionBadge { ext_id, .. } => {
                *badge_ext_c.lock().unwrap() = ext_id;
            }
            ExtBridgeCmd::CreateTab { url, active, reply } => {
                let _ = reply.send(Some(BridgeTab {
                    id: 77,
                    index: 1,
                    window_id: 1,
                    active,
                    highlighted: active,
                    pinned: false,
                    incognito: false,
                    url,
                    title: "New Tab".into(),
                    status: "loading".into(),
                    fav_icon_url: String::new(),
                    cdp_target_id: "TGT-77".into(),
                }));
            }
            ExtBridgeCmd::ExecuteScript { code, reply, .. } => {
                if code.contains("THROW") {
                    let _ = reply.send(Err("ReferenceError: boom".into()));
                } else {
                    let _ = reply.send(Ok(json!(12345)));
                }
            }
            ExtBridgeCmd::DownloadsSearch { reply, .. } => {
                let _ = reply.send(vec![json!({ "id": 1, "filename": "demo.pdf", "state": "complete" })]);
            }
            ExtBridgeCmd::BookmarksOp { op, reply, .. } => {
                let _ = reply.send(Ok(json!([{ "id": "bm1", "op": op, "title": "Google" }])));
            }
            ExtBridgeCmd::HistoryOp { op, reply, .. } => {
                let _ = reply.send(Ok(json!([{ "id": "h1", "op": op, "url": "https://www.google.com" }])));
            }
            _ => {}
        });
        bridge.update_tabs(vec![BridgeTab {
            id: 42,
            index: 0,
            window_id: 1,
            active: true,
            highlighted: true,
            pinned: false,
            incognito: false,
            url: "https://www.youtube.com/".into(),
            title: "YouTube".into(),
            status: "complete".into(),
            fav_icon_url: String::new(),
            cdp_target_id: "TGT-42".into(),
        }]);

        let tok_a = bridge.token_for_extension("test-ext-a");
        let tok_b = bridge.token_for_extension("test-ext-b");
        assert_ne!(tok_a, tok_b, "each extension must get a distinct token");
        assert!(tok_a.len() >= 32);

        let url = format!("{}/rpc", bridge.base_url());
        let valid_origin = "chrome-extension://abcdefghijklmnopabcdefghijklmnop";

        // 1. OPTIONS preflight with valid extension Origin succeeds with exact Origin echo (no '*')
        let opt_resp = ureq::request("OPTIONS", &url)
            .set("Origin", valid_origin)
            .call()
            .expect("OPTIONS preflight failed");
        assert_eq!(opt_resp.status(), 204);
        assert_eq!(opt_resp.header("Access-Control-Allow-Origin"), Some(valid_origin));
        assert_ne!(opt_resp.header("Access-Control-Allow-Origin"), Some("*"));

        // 2. Evil web origin & missing origin are rejected with 403 on both OPTIONS and POST
        let evil_opt = ureq::request("OPTIONS", &url)
            .set("Origin", "https://evil.example")
            .call();
        assert!(matches!(evil_opt, Err(ureq::Error::Status(403, _))));
        let evil_post = ureq::post(&url)
            .set("Origin", "https://evil.example")
            .set("X-Ferrum-Token", &tok_a)
            .send_json(json!({ "method": "tabs.query", "params": {} }));
        assert!(matches!(evil_post, Err(ureq::Error::Status(403, _))));
        let no_origin_post = ureq::post(&url)
            .set("X-Ferrum-Token", &tok_a)
            .send_json(json!({ "method": "tabs.query", "params": {} }));
        assert!(matches!(no_origin_post, Err(ureq::Error::Status(403, _))));

        // 3. Valid Origin + per-extension token succeeds and ignores spoofed client ext_id
        let q_http = ureq::post(&url)
            .set("Origin", valid_origin)
            .set("X-Ferrum-Token", &tok_a)
            .send_json(json!({
                "method": "tabs.query",
                "params": { "active": true, "currentWindow": true }
            }))
            .expect("RPC tabs.query failed");
        assert_eq!(q_http.header("Access-Control-Allow-Origin"), Some(valid_origin));
        let q_resp: Value = q_http.into_json().expect("JSON parse failed");
        assert_eq!(q_resp["result"][0]["id"], 42);

        let r_resp: Value = ureq::post(&url)
            .set("Origin", "extension://testruntimeid123")
            .set("X-Ferrum-Token", &tok_a)
            .send_json(json!({
                "method": "tabs.reload",
                "params": { "tabId": 42, "bypassCache": true }
            }))
            .expect("RPC tabs.reload failed")
            .into_json()
            .expect("JSON parse failed");
        assert_eq!(r_resp["result"], true);
        assert_eq!(reloaded.load(Ordering::Relaxed), 42);

        // Spoofing attempt: caller sends ext_id="test-ext-b" using test-ext-a's token -> attributed to test-ext-a!
        let _ = ureq::post(&url)
            .set("Origin", valid_origin)
            .set("X-Ferrum-Token", &tok_a)
            .send_json(json!({
                "ext_id": "test-ext-b",
                "method": "action.setBadge",
                "params": { "text": "9" }
            }))
            .expect("RPC action.setBadge failed");
        assert_eq!(badge_ext.lock().unwrap().as_str(), "test-ext-a");

        // 4. tabs.create returns REAL tab ID (77) from main thread (never fake 0!)
        let c_resp: Value = ureq::post(&url)
            .set("Origin", valid_origin)
            .set("X-Ferrum-Token", &tok_a)
            .send_json(json!({
                "method": "tabs.create",
                "params": { "url": "https://example.com", "active": true }
            }))
            .expect("RPC tabs.create failed")
            .into_json()
            .expect("JSON parse failed");
        assert_eq!(c_resp["result"]["id"], 77);
        assert_eq!(c_resp["result"]["cdpTargetId"], "TGT-77");

        // 5. scripting.executeScript returns REAL result or clear error
        let ex_ok: Value = ureq::post(&url)
            .set("Origin", valid_origin)
            .set("X-Ferrum-Token", &tok_a)
            .send_json(json!({
                "method": "scripting.executeScript",
                "params": { "tabId": 42, "code": "12345" }
            }))
            .expect("RPC executeScript ok failed")
            .into_json()
            .expect("JSON parse failed");
        assert_eq!(ex_ok["result"], 12345);

        let ex_err: Value = ureq::post(&url)
            .set("Origin", valid_origin)
            .set("X-Ferrum-Token", &tok_a)
            .send_json(json!({
                "method": "scripting.executeScript",
                "params": { "tabId": 42, "code": "THROW" }
            }))
            .expect("RPC executeScript err failed")
            .into_json()
            .expect("JSON parse failed");
        assert!(ex_err["error"].as_str().unwrap_or("").contains("boom"));

        // 6. bridge.logUnsupported records caller extension & API name
        let _ = ureq::post(&url)
            .set("Origin", valid_origin)
            .set("X-Ferrum-Token", &tok_a)
            .send_json(json!({
                "method": "bridge.logUnsupported",
                "params": { "api": "chrome.identity.getAuthToken", "extName": "DemoExt" }
            }))
            .expect("RPC logUnsupported failed");
        assert!(bridge
            .unsupported_calls
            .read()
            .unwrap()
            .iter()
            .any(|l| l.contains("DemoExt") && l.contains("test-ext-a") && l.contains("identity.getAuthToken")));

        // 7. Real-data APIs: contextMenus, notifications, downloads.search, bookmarks, history
        let cm_id: Value = ureq::post(&url)
            .set("Origin", valid_origin)
            .set("X-Ferrum-Token", &tok_a)
            .send_json(json!({ "method": "contextMenus.create", "params": { "id": "m1", "title": "Ferrum Action" } }))
            .expect("contextMenus.create failed")
            .into_json()
            .unwrap();
        assert_eq!(cm_id["result"], "m1");
        assert_eq!(bridge.context_menus.read().unwrap().get("test-ext-a").map(|v| v.len()), Some(1));
        let _ = ureq::post(&url)
            .set("Origin", valid_origin)
            .set("X-Ferrum-Token", &tok_a)
            .send_json(json!({ "method": "contextMenus.removeAll", "params": {} }))
            .expect("contextMenus.removeAll failed");
        assert!(bridge.context_menus.read().unwrap().get("test-ext-a").is_none());

        let n_id: Value = ureq::post(&url)
            .set("Origin", valid_origin)
            .set("X-Ferrum-Token", &tok_a)
            .send_json(json!({ "method": "notifications.create", "params": { "id": "n1", "title": "Hi", "message": "World" } }))
            .expect("notifications.create failed")
            .into_json()
            .unwrap();
        assert_eq!(n_id["result"], "n1");
        let n_all: Value = ureq::post(&url)
            .set("Origin", valid_origin)
            .set("X-Ferrum-Token", &tok_a)
            .send_json(json!({ "method": "notifications.getAll", "params": {} }))
            .expect("notifications.getAll failed")
            .into_json()
            .unwrap();
        assert_eq!(n_all["result"]["n1"], true);

        let dl_s: Value = ureq::post(&url)
            .set("Origin", valid_origin)
            .set("X-Ferrum-Token", &tok_a)
            .send_json(json!({ "method": "downloads.search", "params": { "query": "demo" } }))
            .expect("downloads.search failed")
            .into_json()
            .unwrap();
        assert_eq!(dl_s["result"][0]["filename"], "demo.pdf");

        let bm_s: Value = ureq::post(&url)
            .set("Origin", valid_origin)
            .set("X-Ferrum-Token", &tok_a)
            .send_json(json!({ "method": "bookmarks.getTree", "params": {} }))
            .expect("bookmarks.getTree failed")
            .into_json()
            .unwrap();
        assert_eq!(bm_s["result"][0]["op"], "getTree");

        let hi_s: Value = ureq::post(&url)
            .set("Origin", valid_origin)
            .set("X-Ferrum-Token", &tok_a)
            .send_json(json!({ "method": "history.search", "params": { "text": "google" } }))
            .expect("history.search failed")
            .into_json()
            .unwrap();
        assert_eq!(hi_s["result"][0]["op"], "search");

        // Verify origin validation helper
        assert!(is_allowed_extension_origin("chrome-extension://ddkjiahejlhfcafbddmgiahcphecmpfh"));
        assert!(is_allowed_extension_origin("extension://bojlpdpgpbbafihifjcfjbcdlhbpofhb"));
        assert!(!is_allowed_extension_origin("https://chrome-extension.evil.com"));
        assert!(!is_allowed_extension_origin("chrome-extension://abc/path"));
        assert!(!is_allowed_extension_origin("null"));
        assert!(!is_allowed_extension_origin(""));

        // Verify shim includes origin guard and preserves webextension-polyfill compatibility
        let shim = bridge.build_shim_js("test-ext-a");
        assert!(shim.contains(&format!("FERRUM_SHIM_VERSION: {}", SHIM_VERSION)));
        assert!(shim.contains("if (__proto !== 'chrome-extension:' && __proto !== 'extension:') return;"));
        assert!(shim.contains(&tok_a));
        assert!(!shim.contains(&tok_b));
        assert!(shim.contains("if (typeof G.browser !== 'undefined' && G.browser)"));
        assert!(shim.contains("rawChrome.tabs.sendMessage"));
        assert!(shim.contains("tabs.captureVisibleTab"));
        assert!(shim.contains("downloads.download"));
        assert!(shim.contains("overrideNative("));
        assert!(shim.contains("getAllFrames"));
        assert!(shim.contains("webRequest: webRequestApi"));
        assert!(shim.contains("management: managementApi"));
        assert!(shim.contains("const proxyTarget = {}"));
        assert!(shim.contains("action_clicked"));
        assert!(shim.contains("action.setDnrBadgeMode"));
        assert!(shim.contains("probeLiveBase"));
        assert!(shim.contains("if (!rawChrome.storage || !rawChrome.storage.local) OVERRIDES.storage = storageApi;"));
        assert!(shim.contains("permissions: mergeNative(rawChrome.permissions, permissionsFallback)"));
        assert!(shim.contains("const alarmsApi = mergeNative(rawChrome.alarms, alarmsFallback);"));
        assert!(shim.contains("Could not establish connection. Receiving end does not exist."));
        assert!(shim.contains("unsupportedApi('offscreen', 'createDocument'"));
        assert!(shim.contains("__ferrum_internal_relay"));
        assert!(shim.contains("dispatchActionClicked"));
        assert!(shim.contains("filteredOnMessage"));
        assert!(!shim.contains("FERRUM_EXT_ID"));
        assert!(!shim.contains("lastSeenNativeTabId"));
        assert!(!shim.contains("origins: ['http://*/*', 'https://*/*', '<all_urls>']"));
        assert!(!shim.contains("{{"));
        assert!(!shim.contains("}}"));
        assert!(!SHIM_VERSION.is_empty());

        // Verify live DNR badge resolution & action click queue
        bridge.dnr_badge_exts.write().unwrap().insert("ubol".to_string());
        let resolved = bridge.resolve_badges_for_tab(42, 31);
        assert_eq!(resolved.get("ubol").map(|b| b.0.as_str()), Some("31"));
    }
}
